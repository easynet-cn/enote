//! MCP 协议入口与设置开关测试

use super::*;

// ============================================================================
// ServerHandler 实现
// ============================================================================

impl ServerHandler for ENoteMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2024_11_05)
            .with_server_info(
                Implementation::new("enote-mcp", env!("CARGO_PKG_VERSION"))
                    .with_title("ENote MCP Server")
                    .with_description("笔记管理 MCP 服务器"),
            )
            .with_instructions(
                "ENote MCP Server - 笔记管理工具。\n\
                 支持的操作：\n\
                 - search_notes: 搜索笔记\n\
                 - get_note: 获取笔记详情\n\
                 - create_note: 创建笔记\n\
                 - update_note: 更新笔记\n\
                 - delete_note: 删除笔记（移入回收站）\n\
                 - list_notebooks: 列出笔记本\n\
                 - create_notebook: 创建笔记本\n\
                 - list_tags: 列出标签\n\
                 - create_tag: 创建标签\n\
                 - note_stats: 笔记统计\n\
                 - search_todos: 搜索待办\n\
                 - get_todo: 获取待办详情\n\
                 - create_todo: 创建待办\n\
                 - update_todo: 更新待办\n\
                 - complete_todo: 切换待办完成状态\n\
                 - delete_todo: 删除待办（移入回收站）\n\
                 - list_todo_lists: 列出待办清单\n\
                 - create_todo_list: 创建待办清单\n\
                 - todo_stats: 待办统计\n\
                 \n\
                 访问控制说明：\n\
                 笔记本、标签和笔记都有 mcp_access 权限设置：\n\
                 0=继承上层, 1=读写, 2=只读, 3=禁止。\n\
                 加密笔记始终禁止 AI 访问。\n\
                 待办访问控制：\n\
                 待办、待办清单、标签也都有 mcp_access 权限设置（取值同上）。\n\
                 若待办关联的笔记被禁止，则该待办连带禁止（安全优先）。"
                    .to_string(),
            )
    }

    async fn initialize(
        &self,
        _request: InitializeRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, McpError> {
        tracing::info!("MCP client connected");
        Ok(self.get_info())
    }

    /// 返回可用工具列表，根据设置动态过滤
    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let enabled = get_enabled_tools(&self.settings);
        let tools: Vec<Tool> = self
            .tool_router
            .list_all()
            .into_iter()
            .filter(|t| enabled.contains(t.name.as_ref()))
            .collect();
        Ok(ListToolsResult::with_all_items(tools))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tool_router.get(name).cloned()
    }

    /// 调用工具（委托给 tool_router）
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let ctx = ToolCallContext::new(self, request, context);
        self.tool_router.call(ctx).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(
        enabled: &str,
        tools: Option<&str>,
        known: Option<&str>,
    ) -> HashMap<String, String> {
        let mut s = HashMap::new();
        s.insert("mcpEnabled".to_string(), enabled.to_string());
        if let Some(v) = tools {
            s.insert("mcpEnabledTools".to_string(), v.to_string());
        }
        if let Some(v) = known {
            s.insert("mcpKnownTools".to_string(), v.to_string());
        }
        s
    }

    #[test]
    fn disabled_by_switch_returns_no_tools() {
        assert!(get_enabled_tools(&settings("0", None, None)).is_empty());
        assert!(get_enabled_tools(&settings("", Some("search_notes"), None)).is_empty());
    }

    #[test]
    fn no_saved_selection_enables_all_defaults() {
        let enabled = get_enabled_tools(&settings("1", None, None));
        assert_eq!(enabled.len(), DEFAULT_TOOLS.len());
        assert!(DEFAULT_TOOLS.iter().all(|t| enabled.contains(*t)));
    }

    #[test]
    fn upgrade_enables_new_tools_automatically() {
        // 模拟旧版本保存的设置：当时只有 5 个工具，且 known 也是那 5 个
        let old = "search_notes,get_note,create_note,update_note,delete_note";
        let enabled = get_enabled_tools(&settings("1", Some(old), Some(old)));
        // 旧工具保留，其余 14 个新增工具自动启用
        assert_eq!(enabled.len(), DEFAULT_TOOLS.len());
        assert!(DEFAULT_TOOLS.iter().all(|t| enabled.contains(*t)));
    }

    #[test]
    fn explicit_disable_survives_upgrade() {
        // known 含全部工具 → 没有"新增工具"，用户显式关闭的应保持关闭
        let all = DEFAULT_TOOLS.join(",");
        let selected = DEFAULT_TOOLS
            .iter()
            .filter(|t| **t != "create_note")
            .copied()
            .collect::<Vec<_>>()
            .join(",");
        let enabled = get_enabled_tools(&settings("1", Some(&selected), Some(&all)));
        assert!(!enabled.contains("create_note"));
        assert_eq!(enabled.len(), DEFAULT_TOOLS.len() - 1);
    }

    #[test]
    fn missing_known_tools_defaults_to_all_new() {
        // 老版本没写 mcpKnownTools → 全部视为新增，不能让老用户升级后无工具可用
        let enabled = get_enabled_tools(&settings("1", Some("search_notes"), None));
        assert_eq!(enabled.len(), DEFAULT_TOOLS.len());
    }
}
