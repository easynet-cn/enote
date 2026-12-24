//! 数据传输对象（DTO）模块
//!
//! 本模块定义了前后端交互使用的数据结构，包括：
//! - 分页参数和结果
//! - 笔记本、笔记、标签等业务对象
//! - 搜索参数
//! - 日期时间序列化/反序列化工具函数
//!
//! 所有结构体都实现了 Serialize 和 Deserialize，
//! 使用 camelCase 命名约定与前端 JavaScript 保持一致。

use std::collections::HashMap;

use chrono::NaiveDateTime;
use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};
use serde_with::{DefaultOnNull, serde_as};
use tracing::warn;

use crate::entity;
use crate::i18n::{t, t_simple};

// ============================================================================
// 操作类型枚举
// ============================================================================

/// 笔记历史操作类型
///
/// 用于记录笔记的创建、更新、删除等操作
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum OperationType {
    /// 创建操作
    Create = 1,
    /// 更新操作
    Update = 2,
    /// 删除操作
    Delete = 3,
}

impl OperationType {
    /// 转换为 i32 值（用于数据库存储）
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

impl From<OperationType> for i32 {
    fn from(op: OperationType) -> Self {
        op as i32
    }
}

/// 笔记历史操作来源
///
/// 用于记录操作是通过何种方式触发的
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum OperateSource {
    /// 用户通过 Tauri UI 操作
    User = 0,
    /// AI 工具通过 MCP 操作
    Mcp = 1,
    /// 跨 Profile 同步操作
    Sync = 2,
}

impl OperateSource {
    /// 转换为 i32 值（用于数据库存储）
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

impl From<OperateSource> for i32 {
    fn from(source: OperateSource) -> Self {
        source as i32
    }
}

// ============================================================================
// MCP 访问控制枚举
// ============================================================================

/// MCP 访问控制级别
///
/// 控制 AI 工具通过 MCP 协议对笔记数据的访问权限
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum McpAccess {
    /// 从上层继承（默认值）
    #[default]
    Inherit = 0,
    /// AI 可读可写
    ReadWrite = 1,
    /// AI 只能读取
    ReadOnly = 2,
    /// AI 完全不可访问
    Deny = 3,
}

impl From<i32> for McpAccess {
    fn from(value: i32) -> Self {
        match value {
            1 => McpAccess::ReadWrite,
            2 => McpAccess::ReadOnly,
            3 => McpAccess::Deny,
            _ => McpAccess::Inherit,
        }
    }
}

impl From<McpAccess> for i32 {
    fn from(value: McpAccess) -> Self {
        value as i32
    }
}

/// 解析后的有效 MCP 权限（不含 Inherit）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpPermission {
    ReadWrite,
    ReadOnly,
    Deny,
}

impl McpPermission {
    /// 检查是否允许读取
    pub fn can_read(&self) -> bool {
        matches!(self, McpPermission::ReadWrite | McpPermission::ReadOnly)
    }

    /// 检查是否允许写入
    pub fn can_write(&self) -> bool {
        matches!(self, McpPermission::ReadWrite)
    }

    /// 取两个权限中更严格的一个
    pub fn stricter(self, other: McpPermission) -> McpPermission {
        use McpPermission::*;
        match (self, other) {
            (Deny, _) | (_, Deny) => Deny,
            (ReadOnly, _) | (_, ReadOnly) => ReadOnly,
            _ => ReadWrite,
        }
    }
}

// ============================================================================
// 分页相关结构体
// ============================================================================

/// 分页查询参数
///
/// 用于接收前端传入的分页信息
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageParam {
    /// 页码，从 1 开始（默认: 1）
    #[serde(default = "PageParam::default_page_index")]
    pub page_index: i64,
    /// 每页数量（默认: 50）
    #[serde(default = "PageParam::default_page_size")]
    pub page_size: i64,
}

impl Default for PageParam {
    fn default() -> Self {
        Self {
            page_index: Self::default_page_index(),
            page_size: Self::default_page_size(),
        }
    }
}

impl PageParam {
    /// 最大每页数量限制
    const MAX_PAGE_SIZE: i64 = 1000;

    /// 计算数据库查询的起始偏移量
    ///
    /// # 返回
    /// (page_index - 1) * page_size
    pub fn start(&self) -> i64 {
        (self.page_index - 1) * self.page_size
    }

    /// 验证分页参数
    ///
    /// # 返回
    /// - `Ok(())`: 参数有效
    /// - `Err`: 参数无效，包含错误信息
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.page_index < 1 {
            anyhow::bail!("{}", t_simple("validation.pageIndexMin"))
        }
        if self.page_size < 1 {
            anyhow::bail!("{}", t_simple("validation.pageSizeMin"))
        }
        if self.page_size > Self::MAX_PAGE_SIZE {
            anyhow::bail!(
                "{}",
                t(
                    "validation.pageSizeMax",
                    &[&Self::MAX_PAGE_SIZE.to_string()]
                )
            )
        }
        Ok(())
    }

    /// 规范化分页参数（自动修正无效值）
    pub fn normalize(&mut self) {
        if self.page_index < 1 {
            self.page_index = 1;
        }
        if self.page_size < 1 {
            self.page_size = Self::default_page_size();
        }
        if self.page_size > Self::MAX_PAGE_SIZE {
            self.page_size = Self::MAX_PAGE_SIZE;
        }
    }

    fn default_page_index() -> i64 {
        1
    }

    fn default_page_size() -> i64 {
        50
    }
}

/// 分页查询结果
///
/// 通用的分页结果包装器，可用于任何类型的数据列表
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResult<T> {
    /// 总记录数
    #[serde(default = "PageResult::<T>::default_total")]
    pub total: i64,
    /// 总页数
    #[serde(default = "PageResult::<T>::default_total_pages")]
    pub total_pages: i64,
    /// 当前页数据列表
    #[serde(default = "PageResult::<T>::default_data")]
    pub data: Vec<T>,
}

impl<T> PageResult<T> {
    /// 使用总数和数据创建分页结果（总页数稍后计算）
    pub fn with_data(total: i64, data: Vec<T>) -> Self {
        Self {
            total,
            total_pages: 0,
            data,
        }
    }

    /// 根据每页数量计算总页数
    pub fn total_pages(&mut self, page_size: i64) {
        if self.total > 0 && page_size > 0 {
            self.total_pages = ((self.total as f64) / (page_size as f64)).ceil() as i64
        }
    }

    fn default_total() -> i64 {
        0
    }

    fn default_total_pages() -> i64 {
        0
    }

    fn default_data() -> Vec<T> {
        vec![]
    }
}

impl<T> Default for PageResult<T> {
    fn default() -> Self {
        Self {
            total: 0,
            total_pages: 0,
            data: vec![],
        }
    }
}

// ============================================================================
// 业务对象
// ============================================================================

/// 笔记本数据传输对象
///
/// 用于前后端交互的笔记本数据结构
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Notebook {
    /// 笔记本 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// 父笔记本 ID（用于层级结构，0 表示顶级）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub parent_id: i64,
    /// 笔记本名称
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub name: String,
    /// 笔记本描述
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub description: String,
    /// 图标（Lucide 图标名称）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub icon: String,
    /// CSS 类名（用于自定义样式）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub cls: String,
    /// 排序顺序
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: i32,
    /// MCP 访问控制：0=继承, 1=读写, 2=只读, 3=禁止
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub mcp_access: i32,
    /// 创建时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    /// 更新时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
}

impl Notebook {
    /// 最大名称长度
    const MAX_NAME_LENGTH: usize = 255;

    /// 验证笔记本数据
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.name.trim().is_empty() {
            anyhow::bail!("{}", t_simple("validation.nameRequired"))
        }
        if self.name.len() > Self::MAX_NAME_LENGTH {
            anyhow::bail!(
                "{}",
                t(
                    "validation.nameTooLong",
                    &[&Self::MAX_NAME_LENGTH.to_string()]
                )
            )
        }
        Ok(())
    }
}

/// 从数据库实体引用转换为 DTO
impl From<&entity::notebook::Model> for Notebook {
    fn from(value: &entity::notebook::Model) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            name: value.name.clone(),
            description: value.description.clone(),
            icon: value.icon.clone(),
            cls: value.cls.clone(),
            sort_order: value.sort_order,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

/// 从数据库实体转换为 DTO（消耗所有权）
impl From<entity::notebook::Model> for Notebook {
    fn from(value: entity::notebook::Model) -> Self {
        Self {
            id: value.id,
            parent_id: value.parent_id,
            name: value.name,
            description: value.description,
            icon: value.icon,
            cls: value.cls,
            sort_order: value.sort_order,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

/// 笔记数据传输对象
///
/// 用于前后端交互的笔记数据结构，包含关联的标签信息
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Note {
    /// 笔记 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// UUID（GitStore 用作文件名，DB 后端为 None）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub uuid: Option<String>,
    /// 所属笔记本 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_id: i64,
    /// 所属笔记本名称（用于显示）
    pub notebook_name: String,
    /// 笔记标题
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub title: String,
    /// 笔记内容（HTML 或 Markdown 格式）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub content: String,
    /// 内容类型：0 = HTML（默认），1 = Markdown
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub content_type: i32,
    /// 是否置顶：0 = 否，1 = 是
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_pinned: i32,
    /// 是否收藏/星标：0 = 否，1 = 是
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_starred: i32,
    /// MCP 访问控制：0=继承, 1=读写, 2=只读, 3=禁止
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub mcp_access: i32,
    /// 创建时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    /// 更新时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
    /// 软删除时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub deleted_at: Option<NaiveDateTime>,
    /// 关联的标签列表
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub tags: Vec<Tag>,
}

impl Note {
    /// 最大标题长度
    const MAX_TITLE_LENGTH: usize = 500;

    /// 验证笔记数据
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.title.len() > Self::MAX_TITLE_LENGTH {
            anyhow::bail!(
                "{}",
                t(
                    "validation.titleTooLong",
                    &[&Self::MAX_TITLE_LENGTH.to_string()]
                )
            )
        }
        Ok(())
    }
}

/// 从数据库实体转换为 DTO（消耗所有权）
impl From<entity::note::Model> for Note {
    fn from(value: entity::note::Model) -> Self {
        Self {
            id: value.id,
            notebook_id: value.notebook_id,
            title: value.title,
            content: value.content,
            content_type: value.content_type,
            is_pinned: value.is_pinned,
            is_starred: value.is_starred,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
            deleted_at: value.deleted_at,
            ..Default::default()
        }
    }
}

/// 从数据库实体引用转换为 DTO
impl From<&entity::note::Model> for Note {
    fn from(value: &entity::note::Model) -> Self {
        Self {
            id: value.id,
            notebook_id: value.notebook_id,
            title: value.title.clone(),
            content: value.content.clone(),
            content_type: value.content_type,
            is_pinned: value.is_pinned,
            is_starred: value.is_starred,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
            deleted_at: value.deleted_at,
            ..Default::default()
        }
    }
}

/// 从 DTO 转换为数据库活动模型（用于插入/更新）
impl From<Note> for entity::note::ActiveModel {
    fn from(note: Note) -> Self {
        Self {
            id: Set(note.id),
            notebook_id: Set(note.notebook_id),
            title: Set(note.title),
            content: Set(note.content),
            content_type: Set(note.content_type),
            is_pinned: Set(note.is_pinned),
            is_starred: Set(note.is_starred),
            mcp_access: Set(note.mcp_access),
            create_time: Set(note.create_time.unwrap_or_default()),
            update_time: Set(note.update_time.unwrap_or_default()),
            deleted_at: Set(note.deleted_at),
        }
    }
}

/// 从 DTO 引用转换为数据库活动模型
impl From<&Note> for entity::note::ActiveModel {
    fn from(note: &Note) -> Self {
        Self {
            id: Set(note.id),
            notebook_id: Set(note.notebook_id),
            title: Set(note.title.clone()),
            content: Set(note.content.clone()),
            content_type: Set(note.content_type),
            is_pinned: Set(note.is_pinned),
            is_starred: Set(note.is_starred),
            mcp_access: Set(note.mcp_access),
            create_time: Set(note.create_time.unwrap_or_default()),
            update_time: Set(note.update_time.unwrap_or_default()),
            deleted_at: Set(note.deleted_at),
        }
    }
}

/// 笔记统计结果
///
/// 笔记本的笔记数量统计
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteStatsResult {
    pub total: i64,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_counts: HashMap<i64, i64>,
}

/// 标签数据传输对象
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tag {
    /// 标签 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// 标签名称
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub name: String,
    /// 图标（Lucide 图标名称）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub icon: String,
    /// CSS 类名（用于颜色等样式）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub cls: String,
    /// 排序顺序
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: i32,
    /// MCP 访问控制：0=继承, 1=读写, 2=只读, 3=禁止
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub mcp_access: i32,
    /// 创建时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    /// 更新时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
}

impl Tag {
    /// 最大名称长度
    const MAX_NAME_LENGTH: usize = 255;

    /// 验证标签数据
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.name.trim().is_empty() {
            anyhow::bail!("{}", t_simple("validation.nameRequired"))
        }
        if self.name.len() > Self::MAX_NAME_LENGTH {
            anyhow::bail!(
                "{}",
                t(
                    "validation.nameTooLong",
                    &[&Self::MAX_NAME_LENGTH.to_string()]
                )
            )
        }
        Ok(())
    }
}

impl From<entity::tag::Model> for Tag {
    fn from(value: entity::tag::Model) -> Self {
        Self {
            id: value.id,
            name: value.name,
            icon: value.icon,
            cls: value.cls,
            sort_order: value.sort_order,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

impl From<&entity::tag::Model> for Tag {
    fn from(value: &entity::tag::Model) -> Self {
        Self {
            id: value.id,
            name: value.name.clone(),
            icon: value.icon.clone(),
            cls: value.cls.clone(),
            sort_order: value.sort_order,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

// ============================================================================
// 搜索参数
// ============================================================================

/// 笔记搜索分页参数
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteSearchPageParam {
    /// 分页参数（展开到同一层级）
    #[serde(flatten)]
    pub page_param: PageParam,
    /// 筛选笔记本 ID（0 表示不筛选）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_id: i64,
    /// 筛选标签 ID（0 表示不筛选）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub tag_id: i64,
    /// 搜索关键词（搜索标题和内容）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub keyword: String,
    /// 排序字段：title, create_time, update_time（默认 update_time）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_field: String,
    /// 排序方向：asc, desc（默认 desc）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: String,
    /// 仅显示收藏/星标笔记
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_starred: bool,
}

impl NoteSearchPageParam {
    /// 最大关键词长度
    const MAX_KEYWORD_LENGTH: usize = 500;

    /// 验证搜索参数
    pub fn validate(&self) -> anyhow::Result<()> {
        self.page_param.validate()?;

        if self.keyword.len() > Self::MAX_KEYWORD_LENGTH {
            anyhow::bail!(
                "{}",
                t(
                    "validation.keywordTooLong",
                    &[&Self::MAX_KEYWORD_LENGTH.to_string()]
                )
            )
        }

        Ok(())
    }

    /// 规范化搜索参数
    pub fn normalize(&mut self) {
        self.page_param.normalize();

        // 截断过长的关键词
        if self.keyword.len() > Self::MAX_KEYWORD_LENGTH {
            self.keyword = self
                .keyword
                .chars()
                .take(Self::MAX_KEYWORD_LENGTH)
                .collect();
        }

        // 去除关键词首尾空格
        self.keyword = self.keyword.trim().to_string();
    }
}

/// 笔记历史记录额外信息
///
/// 存储在历史记录中的快照信息，用于恢复或查看历史状态
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteHistoryExtra {
    /// 当时的笔记本 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_id: i64,
    /// 当时的笔记本名称
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_name: String,
    /// 当时的笔记内容类型
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub content_type: i32,
    /// 当时的笔记标题
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub title: String,
    /// 当时的标签列表
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub tags: Vec<Tag>,
}

/// 笔记历史记录
///
/// 记录笔记的每次修改，用于版本追溯
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteHistory {
    /// 历史记录 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// 关联的笔记 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_id: i64,
    /// 修改前的内容
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub old_content: String,
    /// 修改后的内容
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub new_content: String,
    /// 额外信息（JSON 解析）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub extra: NoteHistoryExtra,
    /// 操作类型：1=创建, 2=更新, 3=删除
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub operate_type: i32,
    /// 操作来源：0=用户操作, 1=MCP操作
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub operate_source: i32,
    /// 操作时间
    #[serde(serialize_with = "serialize_dt", deserialize_with = "deserialize_dt")]
    pub operate_time: NaiveDateTime,
    /// 创建时间
    #[serde(serialize_with = "serialize_dt", deserialize_with = "deserialize_dt")]
    pub create_time: NaiveDateTime,
}

impl From<entity::note_history::Model> for NoteHistory {
    fn from(value: entity::note_history::Model) -> Self {
        Self {
            id: value.id,
            note_id: value.note_id,
            old_content: value.old_content,
            new_content: value.new_content,
            extra: serde_json::from_str(&value.extra).unwrap_or_else(|e| {
                warn!("Failed to deserialize note history extra: {}", e);
                NoteHistoryExtra::default()
            }),
            operate_type: value.operate_type,
            operate_source: value.operate_source,
            operate_time: value.operate_time,
            create_time: value.create_time,
        }
    }
}

impl From<&entity::note_history::Model> for NoteHistory {
    fn from(value: &entity::note_history::Model) -> Self {
        Self {
            id: value.id,
            note_id: value.note_id,
            old_content: value.old_content.clone(),
            new_content: value.new_content.clone(),
            extra: serde_json::from_str(&value.extra).unwrap_or_else(|e| {
                warn!("Failed to deserialize note history extra: {}", e);
                NoteHistoryExtra::default()
            }),
            operate_type: value.operate_type,
            operate_source: value.operate_source,
            operate_time: value.operate_time,
            create_time: value.create_time,
        }
    }
}

/// 笔记历史搜索分页参数
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteHistorySearchPageParam {
    /// 分页参数
    #[serde(flatten)]
    pub page_param: PageParam,
    /// 笔记 ID（必需）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_id: i64,
}

/// 笔记链接数据传输对象
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteLink {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// 链接的笔记 ID
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_id: i64,
    /// 链接的笔记标题
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_title: String,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
}

/// 笔记模板数据传输对象
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoteTemplate {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// UUID（GitStore 用作文件名，DB 后端为 None）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub uuid: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub name: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub content: String,
    /// 内容类型：0 = HTML（富文本），1 = Markdown
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub content_type: i32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
}

impl NoteTemplate {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.name.trim().is_empty() {
            anyhow::bail!("{}", t_simple("validation.nameRequired"))
        }
        Ok(())
    }
}

impl From<entity::note_template::Model> for NoteTemplate {
    fn from(value: entity::note_template::Model) -> Self {
        Self {
            id: value.id,
            uuid: None,
            name: value.name,
            content: value.content,
            content_type: value.content_type,
            sort_order: value.sort_order,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

// ============================================================================
// 笔记附件相关
// ============================================================================

/// 笔记附件数据传输对象
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteAttachment {
    pub id: i64,
    pub note_id: i64,
    pub file_name: String,
    pub file_path: String,
    pub file_size: i64,
    pub mime_type: String,
    pub file_hash: String,
    pub ref_count: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
}

impl From<entity::note_attachment::Model> for NoteAttachment {
    fn from(value: entity::note_attachment::Model) -> Self {
        Self {
            id: value.id,
            note_id: value.note_id,
            file_name: value.file_name,
            file_path: value.file_path,
            file_size: value.file_size,
            mime_type: value.mime_type,
            file_hash: value.file_hash,
            ref_count: value.ref_count,
            create_time: Some(value.create_time),
        }
    }
}

/// 附件统计信息
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentStats {
    /// 附件总数
    pub total_count: u64,
    /// 去重后的物理文件数
    pub unique_file_count: u64,
    /// 总存储大小（字节）
    pub total_size: i64,
    /// 孤立附件数（文件存在但无数据库记录）
    pub orphan_count: u64,
}

// ============================================================================
// 待办相关
// ============================================================================

/// 待办数据传输对象
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Todo {
    pub id: i64,
    /// UUID（GitStore 用作文件名，DB 后端为 None）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub uuid: Option<String>,
    pub title: String,
    /// 备注（text 列，MySQL 下无 DEFAULT，业务层保证赋值）
    pub description: String,
    /// 是否已完成：0 = 未完成，1 = 已完成
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_completed: i32,
    /// 优先级：0 = 无，1 = 低，2 = 中，3 = 高
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub priority: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub due_date: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub completed_at: Option<NaiveDateTime>,
    /// 所属清单 ID，NULL 表示未归类
    pub list_id: Option<i64>,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
    /// 软删除时间，NULL 表示未删除
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub deleted_at: Option<NaiveDateTime>,
    // ↓ P1 字段
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub start_date: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub remind_at: Option<NaiveDateTime>,
    /// 是否已提醒：0 = 未提醒，1 = 已提醒
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_reminded: i32,
    /// 父待办 ID，0 表示无父待办
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub parent_id: i64,
    pub note_id: Option<i64>,
    /// 重复类型：0 = 不重复，1 = 每天，2 = 每周，3 = 每月，4 = 每年
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub recurrence_type: i32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub recurrence_interval: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub recurrence_end_date: Option<NaiveDateTime>,
    /// MCP 访问控制：0=继承, 1=读写, 2=只读, 3=禁止
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub mcp_access: i32,
}

impl From<entity::todo::Model> for Todo {
    fn from(value: entity::todo::Model) -> Self {
        Self {
            id: value.id,
            uuid: None,
            title: value.title,
            description: value.description,
            is_completed: value.is_completed,
            priority: value.priority,
            due_date: value.due_date,
            completed_at: value.completed_at,
            list_id: value.list_id,
            sort_order: value.sort_order,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
            deleted_at: value.deleted_at,
            start_date: value.start_date,
            remind_at: value.remind_at,
            is_reminded: value.is_reminded,
            parent_id: value.parent_id,
            note_id: value.note_id,
            recurrence_type: value.recurrence_type,
            recurrence_interval: value.recurrence_interval,
            recurrence_end_date: value.recurrence_end_date,
            mcp_access: value.mcp_access,
        }
    }
}

/// 待办清单数据传输对象
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TodoList {
    pub id: i64,
    pub name: String,
    /// 图标标识
    pub icon: String,
    /// 主题色
    pub color: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sort_order: i32,
    /// MCP 访问控制：0=继承, 1=读写, 2=只读, 3=禁止
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub mcp_access: i32,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub update_time: Option<NaiveDateTime>,
}

impl From<entity::todo_list::Model> for TodoList {
    fn from(value: entity::todo_list::Model) -> Self {
        Self {
            id: value.id,
            name: value.name,
            icon: value.icon,
            color: value.color,
            sort_order: value.sort_order,
            mcp_access: value.mcp_access,
            create_time: Some(value.create_time),
            update_time: Some(value.update_time),
        }
    }
}

/// 待办查询参数
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TodoSearchParam {
    /// 关键字（匹配标题和备注）
    pub keyword: String,
    /// 清单 ID 过滤
    pub list_id: Option<i64>,
    /// 标签 ID 过滤（通过 todo_tags 关联表）
    pub tag_id: Option<i64>,
    /// 完成状态过滤：None = 全部，Some(true) = 已完成，Some(false) = 未完成
    pub completed: Option<bool>,
    /// 视图类型：all = 全部，today = 今天，planned = 计划，overdue = 已过期
    pub view: String,
    /// 优先级过滤
    pub priority: Option<i32>,
    /// 是否只查询回收站（已软删除）
    pub deleted: bool,
    /// 排序字段：manual = 手动，dueDate = 截止日期，priority = 优先级，createTime = 创建时间
    pub sort_field: String,
    /// 排序方向：asc / desc
    pub sort_order: String,
    /// 页码，从 1 开始（仅 search_page 使用，非法值回退为 1）
    pub page_index: i32,
    /// 每页数量（仅 search_page 使用，非法值回退为 20，上限 50）
    pub page_size: i32,
}

/// 待办统计信息
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoStats {
    /// 待办总数（不含回收站）
    pub total_count: u64,
    /// 已完成数
    pub completed_count: u64,
    /// 未完成数
    pub pending_count: u64,
    /// 今日到期（未完成）
    pub today_count: u64,
    /// 已过期（未完成）
    pub overdue_count: u64,
    /// 完成率（百分比 0-100）
    pub completion_rate: f64,
}

// ============================================================================
// 跨 Profile 同步相关
// ============================================================================

/// 同步模式
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SyncMode {
    /// 追加模式：只新增数据到目标
    Append,
    /// 覆盖模式：清空目标后全量写入
    Overwrite,
}

/// 同步范围
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncScope {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebooks: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub tags: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notes: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_histories: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub templates: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub todos: bool,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub settings: bool,
}

/// 同步请求参数
#[serde_as]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOptions {
    pub target_profile_id: String,
    pub mode: SyncMode,
    pub scope: SyncScope,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub auto_backup: bool,
    pub backup_format: Option<String>,
}

/// 同步日志 DTO（对应 sync_log 表）
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncLog {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub source_profile: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub target_profile: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub source_db_type: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub target_db_type: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sync_mode: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sync_scope: String,
    pub backup_format: Option<String>,
    pub source_backup: Option<String>,
    pub target_backup: Option<String>,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub status: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub total_count: i32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub success_count: i32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub failed_count: i32,
    pub error_message: Option<String>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub started_at: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub finished_at: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
}

impl From<entity::sync_log::Model> for SyncLog {
    fn from(value: entity::sync_log::Model) -> Self {
        Self {
            id: value.id,
            source_profile: value.source_profile,
            target_profile: value.target_profile,
            source_db_type: value.source_db_type,
            target_db_type: value.target_db_type,
            sync_mode: value.sync_mode,
            sync_scope: value.sync_scope,
            backup_format: value.backup_format,
            source_backup: value.source_backup,
            target_backup: value.target_backup,
            status: value.status,
            total_count: value.total_count,
            success_count: value.success_count,
            failed_count: value.failed_count,
            error_message: value.error_message,
            started_at: Some(value.started_at),
            finished_at: value.finished_at,
            create_time: Some(value.create_time),
        }
    }
}

/// 同步明细 DTO（对应 sync_log_detail 表）
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncLogDetail {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub sync_log_id: i64,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub table_name: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub source_id: i64,
    pub target_id: Option<i64>,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub record_name: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub status: String,
    pub error_message: Option<String>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub synced_at: Option<NaiveDateTime>,
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
}

impl From<entity::sync_log_detail::Model> for SyncLogDetail {
    fn from(value: entity::sync_log_detail::Model) -> Self {
        Self {
            id: value.id,
            sync_log_id: value.sync_log_id,
            table_name: value.table_name,
            source_id: value.source_id,
            target_id: value.target_id,
            record_name: value.record_name,
            status: value.status,
            error_message: value.error_message,
            synced_at: Some(value.synced_at),
            create_time: Some(value.create_time),
        }
    }
}

/// 同步预览
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncPreview {
    pub source: DataStats,
    pub target: DataStats,
}

/// 数据统计
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DataStats {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub profile_name: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub db_type: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub notebook_count: u32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub tag_count: u32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_count: u32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub note_history_count: u32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub template_count: u32,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub settings_count: u32,
}

/// 同步进度事件
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgress {
    pub sync_log_id: i64,
    pub stage: String,
    pub table_name: String,
    pub current: u32,
    pub total: u32,
    pub record_name: String,
}

// ============================================================================
// 应用日志相关
// ============================================================================

/// 应用日志 DTO
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppLog {
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub id: i64,
    /// 日志级别：INFO / WARN / ERROR
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub level: String,
    /// 模块：notebook / note / tag / backup / sync / encrypt / system / frontend
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub module: String,
    /// 操作：create / update / delete / export / import / encrypt / decrypt / error 等
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub action: String,
    /// 操作对象 ID（可选）
    pub target_id: Option<String>,
    /// 操作对象名称（可选，方便展示）
    pub target_name: Option<String>,
    /// 日志描述
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub message: String,
    /// 详细信息（JSON，可选）
    pub detail: Option<String>,
    /// 创建时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub create_time: Option<NaiveDateTime>,
}

impl From<entity::app_log::Model> for AppLog {
    fn from(value: entity::app_log::Model) -> Self {
        Self {
            id: value.id,
            level: value.level,
            module: value.module,
            action: value.action,
            target_id: value.target_id,
            target_name: value.target_name,
            message: value.message,
            detail: value.detail,
            create_time: Some(value.create_time),
        }
    }
}

/// 应用日志搜索参数
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppLogSearchParam {
    /// 分页参数
    #[serde(flatten)]
    pub page_param: PageParam,
    /// 按级别筛选
    pub level: Option<String>,
    /// 按模块筛选
    pub module: Option<String>,
    /// 按操作筛选
    pub action: Option<String>,
    /// 模糊搜索 message
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub keyword: String,
    /// 时间范围 - 开始
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub start_time: Option<NaiveDateTime>,
    /// 时间范围 - 结束
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub end_time: Option<NaiveDateTime>,
}

/// 日志文件信息
#[serde_as]
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LogFileInfo {
    /// 文件名
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub name: String,
    /// 文件大小（字节）
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub size: u64,
    /// 是否为 error 日志
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub is_error: bool,
    /// 修改时间
    #[serde(
        serialize_with = "serialize_option_dt",
        deserialize_with = "deserialize_option_dt"
    )]
    pub modified_time: Option<NaiveDateTime>,
}

// ============================================================================
// 云备份配置
// ============================================================================

/// 云存储提供商类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CloudProvider {
    S3,
    Oss,
    Cos,
    Webdav,
    Minio,
}

/// 云存储配置（前后端交互）
#[serde_as]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudStorageConfig {
    pub provider: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub endpoint: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub bucket: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub region: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub access_key_id: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub secret_access_key: String,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub prefix: String,
    /// WebDAV 用户名
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub username: String,
    /// WebDAV 密码
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub password: String,
}

/// 云端备份文件条目
#[serde_as]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudBackupEntry {
    pub name: String,
    pub size: u64,
    #[serde_as(deserialize_as = "DefaultOnNull")]
    pub last_modified: String,
}

// ============================================================================
// 日期时间序列化工具函数
// ============================================================================

/// 序列化日期时间为字符串
///
/// 格式：YYYY-MM-DD HH:mm:ss
pub fn serialize_dt<S>(dt: &NaiveDateTime, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&dt.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// 反序列化字符串为日期时间
///
/// 格式：YYYY-MM-DD HH:mm:ss
pub fn deserialize_dt<'de, D>(deserializer: D) -> Result<NaiveDateTime, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S").map_err(serde::de::Error::custom)
}

/// 序列化可选日期时间为字符串
///
/// None 序列化为 null，Some 序列化为格式化字符串
pub fn serialize_option_dt<S>(
    value: &Option<NaiveDateTime>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    match value {
        Some(dt) => serializer.serialize_some(&dt.format("%Y-%m-%d %H:%M:%S").to_string()),
        None => serializer.serialize_none(),
    }
}

/// 反序列化可选日期时间
///
/// null 反序列化为 None，字符串反序列化为 Some(NaiveDateTime)
pub fn deserialize_option_dt<'de, D>(deserializer: D) -> Result<Option<NaiveDateTime>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(str) => NaiveDateTime::parse_from_str(&str, "%Y-%m-%d %H:%M:%S")
            .map_err(serde::de::Error::custom)
            .map(Some),
        None => Ok(None),
    }
}
