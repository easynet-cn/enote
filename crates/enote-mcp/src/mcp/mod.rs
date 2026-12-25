//! ENote MCP Server 实现
//!
//! 通过 rmcp 提供笔记操作工具给 AI 客户端。
//! 所有数据操作统一走 [`AccessStore`] trait，因此 Database / Git / Server
//! 三种后端对 AI 工具呈现完全相同的行为。
//!
//! # 模块划分
//! - [`params`]：工具参数与返回 DTO
//! - [`tools_note`] / [`tools_todo`]：笔记与待办工具的业务实现
//! - [`server`]：`ServerHandler` 协议入口与开关测试

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::tool::{ToolCallContext, ToolRouter},
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        InitializeRequestParams, InitializeResult, ListToolsResult, PaginatedRequestParams,
        ProtocolVersion, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
    tool, tool_router,
};

use enote_core::store::AccessStore;

use params::*;

const DEFAULT_TOOLS: &[&str] = &[
    "search_notes",
    "get_note",
    "create_note",
    "update_note",
    "delete_note",
    "list_notebooks",
    "create_notebook",
    "list_tags",
    "create_tag",
    "note_stats",
    "search_todos",
    "get_todo",
    "create_todo",
    "update_todo",
    "complete_todo",
    "delete_todo",
    "list_todo_lists",
    "create_todo_list",
    "todo_stats",
];

/// 获取已启用的工具名称集合
///
/// 升级兼容：用户可能保存过不含新工具的 `mcpEnabledTools`。
/// 通过 `mcpKnownTools`（前端保存时写入的"当时已知工具全集"）识别新增工具并自动启用，
/// 避免升级后新工具默认不可见。此逻辑与 settings 存储位置无关，原样保留。
fn get_enabled_tools(settings: &HashMap<String, String>) -> HashSet<String> {
    // MCP 总开关关闭 → 无可用工具
    if settings.get("mcpEnabled").map(String::as_str) != Some("1") {
        return HashSet::new();
    }

    let default_tools: HashSet<String> = DEFAULT_TOOLS.iter().map(|s| s.to_string()).collect();

    let Some(enabled_tools) = settings.get("mcpEnabledTools") else {
        // 没有配置 → 默认全部启用
        return default_tools;
    };

    let enabled: HashSet<String> = enabled_tools
        .split(',')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();

    // 新增工具 = 默认全集 - 上次保存时已知的工具
    let known: HashSet<String> = settings
        .get("mcpKnownTools")
        .map(|v| {
            v.split(',')
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();

    let new_tools: HashSet<String> = default_tools.difference(&known).cloned().collect();

    enabled.union(&new_tools).cloned().collect()
}

/// 检查指定 MCP 工具是否已启用
async fn check_tool_enabled(
    settings: &HashMap<String, String>,
    tool_name: &str,
) -> Result<(), McpError> {
    let enabled = get_enabled_tools(settings);
    if !enabled.contains(tool_name) {
        return Err(McpError::invalid_request(
            format!("Tool '{}' is disabled. Enable it in Settings.", tool_name),
            None,
        ));
    }
    Ok(())
}

/// 解析 "YYYY-MM-DD HH:MM:SS" 格式的时间字符串，失败时返回 None
fn parse_dt_opt(value: &str) -> Option<chrono::NaiveDateTime> {
    chrono::NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %H:%M:%S").ok()
}

/// ENote MCP Server
#[derive(Clone)]
pub struct ENoteMcpServer {
    store: Arc<dyn AccessStore>,
    settings: Arc<HashMap<String, String>>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl ENoteMcpServer {
    pub fn new(store: Arc<dyn AccessStore>, settings: HashMap<String, String>) -> Self {
        Self {
            store,
            settings: Arc::new(settings),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "搜索笔记。支持关键词搜索、按笔记本或标签过滤，返回分页结果（标题+摘要）。注意：设置了 AI 访问禁止的笔记不会出现在结果中"
    )]
    async fn search_notes(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<SearchNotesParams>,
    ) -> Result<CallToolResult, McpError> {
        self.search_notes_impl(params).await
    }

    #[tool(description = "获取笔记详情，返回完整的笔记内容（包括 HTML 内容、标签、笔记本信息）")]
    async fn get_note(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<GetNoteParams>,
    ) -> Result<CallToolResult, McpError> {
        self.get_note_impl(params).await
    }

    #[tool(description = "创建新笔记。需要标题，可选内容（HTML）、笔记本 ID 和标签 ID 列表")]
    async fn create_note(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CreateNoteParams>,
    ) -> Result<CallToolResult, McpError> {
        self.create_note_impl(params).await
    }

    #[tool(description = "更新已有笔记的标题、内容、笔记本或标签。只需传入要修改的字段")]
    async fn update_note(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<UpdateNoteParams>,
    ) -> Result<CallToolResult, McpError> {
        self.update_note_impl(params).await
    }

    #[tool(description = "删除笔记（移入回收站，可恢复）")]
    async fn delete_note(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<DeleteNoteParams>,
    ) -> Result<CallToolResult, McpError> {
        self.delete_note_impl(params).await
    }

    #[tool(description = "列出所有笔记本（包含 AI 访问权限设置）")]
    async fn list_notebooks(&self) -> Result<CallToolResult, McpError> {
        self.list_notebooks_impl().await
    }

    #[tool(description = "创建新笔记本")]
    async fn create_notebook(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CreateNotebookParams>,
    ) -> Result<CallToolResult, McpError> {
        self.create_notebook_impl(params).await
    }

    #[tool(description = "列出所有标签（包含 AI 访问权限设置）")]
    async fn list_tags(&self) -> Result<CallToolResult, McpError> {
        self.list_tags_impl().await
    }

    #[tool(description = "创建新标签")]
    async fn create_tag(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CreateTagParams>,
    ) -> Result<CallToolResult, McpError> {
        self.create_tag_impl(params).await
    }

    #[tool(description = "获取笔记统计信息（总数和各笔记本的笔记数量）")]
    async fn note_stats(&self) -> Result<CallToolResult, McpError> {
        self.note_stats_impl().await
    }

    #[tool(
        description = "搜索待办。支持关键词、清单、标签、完成状态与视图（今天/计划/已过期）过滤，返回分页结果。注意：AI 访问被禁止的待办不会出现在结果中"
    )]
    async fn search_todos(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<SearchTodosParams>,
    ) -> Result<CallToolResult, McpError> {
        self.search_todos_impl(params).await
    }

    #[tool(description = "获取待办详情。注意：AI 访问被禁止的待办无法获取")]
    async fn get_todo(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<GetTodoParams>,
    ) -> Result<CallToolResult, McpError> {
        self.get_todo_impl(params).await
    }

    #[tool(description = "创建待办。可指定优先级、截止日期、清单、标签与关联笔记")]
    async fn create_todo(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CreateTodoParams>,
    ) -> Result<CallToolResult, McpError> {
        self.create_todo_impl(params).await
    }

    #[tool(description = "更新待办。仅更新传入的字段，未传字段保持不变")]
    async fn update_todo(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<UpdateTodoParams>,
    ) -> Result<CallToolResult, McpError> {
        self.update_todo_impl(params).await
    }

    #[tool(
        description = "切换待办完成状态。若待办设置了重复规则，完成时会顺延到下一个周期而非真正完成"
    )]
    async fn complete_todo(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CompleteTodoParams>,
    ) -> Result<CallToolResult, McpError> {
        self.complete_todo_impl(params).await
    }

    #[tool(description = "删除待办（移入回收站，可在应用内恢复）")]
    async fn delete_todo(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<DeleteTodoParams>,
    ) -> Result<CallToolResult, McpError> {
        self.delete_todo_impl(params).await
    }

    #[tool(description = "列出所有待办清单")]
    async fn list_todo_lists(&self) -> Result<CallToolResult, McpError> {
        self.list_todo_lists_impl().await
    }

    #[tool(description = "创建待办清单")]
    async fn create_todo_list(
        &self,
        rmcp::handler::server::wrapper::Parameters(params): rmcp::handler::server::wrapper::Parameters<CreateTodoListParams>,
    ) -> Result<CallToolResult, McpError> {
        self.create_todo_list_impl(params).await
    }

    #[tool(description = "待办统计（总数、已完成、未完成、今日到期、已过期、完成率）")]
    async fn todo_stats(&self) -> Result<CallToolResult, McpError> {
        self.todo_stats_impl().await
    }
}

mod params;
mod server;
mod tools_note;
mod tools_todo;
