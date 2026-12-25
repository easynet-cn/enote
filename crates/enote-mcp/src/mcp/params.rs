//! MCP 工具参数与返回 DTO

use enote_core::model::Note;
use serde::Serialize;

// ============================================================================
// Tool 参数定义
// ============================================================================

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "搜索笔记参数")]
pub(super) struct SearchNotesParams {
    #[schemars(description = "搜索关键词（匹配标题和内容）")]
    pub(super) keyword: Option<String>,
    #[schemars(description = "按笔记本 ID 过滤（0 或不传表示不过滤）")]
    pub(super) notebook_id: Option<i64>,
    #[schemars(description = "按标签 ID 过滤（0 或不传表示不过滤）")]
    pub(super) tag_id: Option<i64>,
    #[schemars(description = "页码，从 1 开始（默认 1）")]
    pub(super) page: Option<i64>,
    #[schemars(description = "每页数量（默认 20，最大 50）")]
    pub(super) page_size: Option<i64>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "获取笔记参数")]
pub(super) struct GetNoteParams {
    #[schemars(description = "笔记 ID")]
    pub(super) note_id: i64,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "创建笔记参数")]
pub(super) struct CreateNoteParams {
    #[schemars(description = "笔记标题")]
    pub(super) title: String,
    #[schemars(description = "笔记内容（HTML 格式）")]
    pub(super) content: Option<String>,
    #[schemars(description = "笔记本 ID（0 表示不归属任何笔记本）")]
    pub(super) notebook_id: Option<i64>,
    #[schemars(description = "标签 ID 列表")]
    pub(super) tag_ids: Option<Vec<i64>>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "更新笔记参数")]
pub(super) struct UpdateNoteParams {
    #[schemars(description = "笔记 ID")]
    pub(super) note_id: i64,
    #[schemars(description = "新标题（不传则不修改）")]
    pub(super) title: Option<String>,
    #[schemars(description = "新内容（HTML 格式，不传则不修改）")]
    pub(super) content: Option<String>,
    #[schemars(description = "新笔记本 ID（不传则不修改）")]
    pub(super) notebook_id: Option<i64>,
    #[schemars(description = "新标签 ID 列表（不传则不修改）")]
    pub(super) tag_ids: Option<Vec<i64>>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "删除笔记参数")]
pub(super) struct DeleteNoteParams {
    #[schemars(description = "笔记 ID")]
    pub(super) note_id: i64,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "创建笔记本参数")]
pub(super) struct CreateNotebookParams {
    #[schemars(description = "笔记本名称")]
    pub(super) name: String,
    #[schemars(description = "笔记本描述")]
    pub(super) description: Option<String>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "创建标签参数")]
pub(super) struct CreateTagParams {
    #[schemars(description = "标签名称")]
    pub(super) name: String,
}

// ============================================================================
// 待办 Tool 参数定义
// ============================================================================

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "搜索待办参数")]
pub(super) struct SearchTodosParams {
    #[schemars(description = "搜索关键词（匹配标题和备注）")]
    pub(super) keyword: Option<String>,
    #[schemars(description = "按清单 ID 过滤")]
    pub(super) list_id: Option<i64>,
    #[schemars(description = "按标签 ID 过滤")]
    pub(super) tag_id: Option<i64>,
    #[schemars(description = "完成状态过滤：true=已完成，false=未完成，不传=全部")]
    pub(super) completed: Option<bool>,
    #[schemars(description = "视图：all / today / planned / overdue，默认 all")]
    pub(super) view: Option<String>,
    #[schemars(description = "页码，从 1 开始（默认 1）")]
    pub(super) page: Option<i64>,
    #[schemars(description = "每页数量（默认 20，最大 50）")]
    pub(super) page_size: Option<i64>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "获取待办参数")]
pub(super) struct GetTodoParams {
    #[schemars(description = "待办 ID")]
    pub(super) todo_id: i64,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "创建待办参数")]
pub(super) struct CreateTodoParams {
    #[schemars(description = "待办标题")]
    pub(super) title: String,
    #[schemars(description = "备注")]
    pub(super) description: Option<String>,
    #[schemars(description = "优先级：0=无, 1=低, 2=中, 3=高（默认 0）")]
    pub(super) priority: Option<i32>,
    #[schemars(description = "截止日期，格式 YYYY-MM-DD HH:MM:SS")]
    pub(super) due_date: Option<String>,
    #[schemars(description = "所属清单 ID（不传表示未归类）")]
    pub(super) list_id: Option<i64>,
    #[schemars(description = "标签 ID 列表")]
    pub(super) tag_ids: Option<Vec<i64>>,
    #[schemars(description = "关联笔记 ID")]
    pub(super) note_id: Option<i64>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "更新待办参数")]
pub(super) struct UpdateTodoParams {
    #[schemars(description = "待办 ID")]
    pub(super) todo_id: i64,
    #[schemars(description = "新标题（不传则不修改）")]
    pub(super) title: Option<String>,
    #[schemars(description = "新备注（不传则不修改）")]
    pub(super) description: Option<String>,
    #[schemars(description = "优先级：0=无, 1=低, 2=中, 3=高（不传则不修改）")]
    pub(super) priority: Option<i32>,
    #[schemars(description = "截止日期，格式 YYYY-MM-DD HH:MM:SS（不传则不修改）")]
    pub(super) due_date: Option<String>,
    #[schemars(description = "所属清单 ID（不传则不修改）")]
    pub(super) list_id: Option<i64>,
    #[schemars(description = "标签 ID 列表（不传则不修改）")]
    pub(super) tag_ids: Option<Vec<i64>>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "切换待办完成状态参数")]
pub(super) struct CompleteTodoParams {
    #[schemars(description = "待办 ID")]
    pub(super) todo_id: i64,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "删除待办参数")]
pub(super) struct DeleteTodoParams {
    #[schemars(description = "待办 ID")]
    pub(super) todo_id: i64,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[schemars(description = "创建待办清单参数")]
pub(super) struct CreateTodoListParams {
    #[schemars(description = "清单名称")]
    pub(super) name: String,
    #[schemars(description = "图标标识")]
    pub(super) icon: Option<String>,
    #[schemars(description = "主题色")]
    pub(super) color: Option<String>,
}

// ============================================================================
// Tool 实现
// ============================================================================

/// 去除 HTML 标签，生成纯文本摘要
pub(super) fn strip_html(html: &str, max_len: usize) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let text = text.trim().to_string();
    if text.len() > max_len {
        format!("{}...", &text[..max_len])
    } else {
        text
    }
}

/// 笔记摘要（搜索结果用）
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NoteSummary {
    pub(super) id: i64,
    pub(super) title: String,
    pub(super) snippet: String,
    pub(super) notebook_name: String,
    pub(super) tags: Vec<String>,
    pub(super) update_time: Option<String>,
}

impl From<Note> for NoteSummary {
    fn from(note: Note) -> Self {
        Self {
            id: note.id,
            title: note.title,
            snippet: strip_html(&note.content, 200),
            notebook_name: note.notebook_name,
            tags: note.tags.iter().map(|t| t.name.clone()).collect(),
            update_time: note
                .update_time
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
        }
    }
}

/// 搜索结果
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SearchResult {
    pub(super) total: i64,
    pub(super) total_pages: i64,
    pub(super) notes: Vec<NoteSummary>,
}

/// 笔记详情
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NoteDetail {
    pub(super) id: i64,
    pub(super) title: String,
    pub(super) content: String,
    pub(super) notebook_id: i64,
    pub(super) notebook_name: String,
    pub(super) content_type: i32,
    pub(super) is_pinned: i32,
    pub(super) tags: Vec<TagInfo>,
    pub(super) create_time: Option<String>,
    pub(super) update_time: Option<String>,
}

#[derive(Serialize)]
pub(super) struct TagInfo {
    pub(super) id: i64,
    pub(super) name: String,
}

impl From<Note> for NoteDetail {
    fn from(note: Note) -> Self {
        Self {
            id: note.id,
            title: note.title,
            content: note.content,
            notebook_id: note.notebook_id,
            notebook_name: note.notebook_name,
            content_type: note.content_type,
            is_pinned: note.is_pinned,
            tags: note
                .tags
                .iter()
                .map(|t| TagInfo {
                    id: t.id,
                    name: t.name.clone(),
                })
                .collect(),
            create_time: note
                .create_time
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
            update_time: note
                .update_time
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string()),
        }
    }
}
