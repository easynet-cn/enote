//! 工具业务逻辑实现

use super::*;
use enote_core::model::*;

impl ENoteMcpServer {
    pub(super) async fn search_todos_impl(
        &self,
        params: SearchTodosParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "search_todos").await?;

        let search_param = TodoSearchParam {
            keyword: params.keyword.unwrap_or_default(),
            list_id: params.list_id,
            tag_id: params.tag_id,
            completed: params.completed,
            view: params.view.unwrap_or_else(|| "all".to_string()),
            priority: None,
            deleted: false,
            sort_field: "manual".to_string(),
            sort_order: "desc".to_string(),
            page_index: params.page.unwrap_or(1) as i32,
            page_size: params.page_size.unwrap_or(20).min(50) as i32,
        };

        let todos = self
            .store
            .search_todos(&search_param)
            .await
            .map_err(|e| McpError::internal_error(format!("搜索待办失败: {}", e), None))?;

        // 后置过滤：剔除 AI 禁止访问的待办
        let access_map = self
            .store
            .resolve_todos_access(&todos)
            .await
            .map_err(|e| McpError::internal_error(format!("权限解析失败: {}", e), None))?;

        let filtered: Vec<Todo> = todos
            .into_iter()
            .filter(|todo| {
                access_map
                    .get(&todo.id)
                    .map(|p| *p != McpPermission::Deny)
                    .unwrap_or(true)
            })
            .collect();

        let content = ContentBlock::json(filtered)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn get_todo_impl(
        &self,
        params: GetTodoParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "get_todo").await?;
        self.store
            .check_todo_read(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let todo = self
            .store
            .find_todo(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?
            .ok_or_else(|| McpError::invalid_request("待办不存在", None))?;

        let content = ContentBlock::json(todo)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn create_todo_impl(
        &self,
        params: CreateTodoParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "create_todo").await?;

        // 检查目标清单是否可写
        if let Some(list_id) = params.list_id {
            self.store
                .check_todo_list_write(Some(list_id))
                .await
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        }

        let todo = Todo {
            title: params.title,
            description: params.description.unwrap_or_default(),
            priority: params.priority.unwrap_or(0),
            due_date: params.due_date.as_deref().and_then(parse_dt_opt),
            list_id: params.list_id,
            note_id: params.note_id,
            ..Default::default()
        };

        let created = self
            .store
            .create_todo(&todo)
            .await
            .map_err(|e| McpError::internal_error(format!("创建失败: {}", e), None))?;

        // 关联标签
        if let Some(tag_ids) = params.tag_ids
            && !tag_ids.is_empty()
        {
            self.store
                .set_todo_tags(created.id, tag_ids)
                .await
                .map_err(|e| McpError::internal_error(format!("设置标签失败: {}", e), None))?;
        }

        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "待办创建成功，ID: {}，标题: {}",
            created.id, created.title
        ))]))
    }

    pub(super) async fn update_todo_impl(
        &self,
        params: UpdateTodoParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "update_todo").await?;
        self.store
            .check_todo_write(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let mut todo = self
            .store
            .find_todo(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?
            .ok_or_else(|| McpError::invalid_request("待办不存在", None))?;

        if let Some(title) = params.title {
            todo.title = title;
        }
        if let Some(description) = params.description {
            todo.description = description;
        }
        if let Some(priority) = params.priority {
            todo.priority = priority;
        }
        if let Some(due_date) = params.due_date {
            todo.due_date = parse_dt_opt(&due_date);
        }
        if let Some(list_id) = params.list_id {
            todo.list_id = Some(list_id);
        }

        let updated = self
            .store
            .update_todo(&todo)
            .await
            .map_err(|e| McpError::internal_error(format!("更新失败: {}", e), None))?;

        // 关联标签（传入则全量替换）
        if let Some(tag_ids) = params.tag_ids {
            self.store
                .set_todo_tags(params.todo_id, tag_ids)
                .await
                .map_err(|e| McpError::internal_error(format!("设置标签失败: {}", e), None))?;
        }

        match updated {
            Some(t) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "待办更新成功，ID: {}，标题: {}",
                t.id, t.title
            ))])),
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "更新后未找到待办",
            )])),
        }
    }

    pub(super) async fn complete_todo_impl(
        &self,
        params: CompleteTodoParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "complete_todo").await?;
        self.store
            .check_todo_write(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let updated = self
            .store
            .toggle_todo(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(format!("切换失败: {}", e), None))?;

        match updated {
            Some(t) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "待办 ID {} 当前状态：{}",
                t.id,
                if t.is_completed == 1 {
                    "已完成"
                } else {
                    "未完成"
                }
            ))])),
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "待办不存在",
            )])),
        }
    }

    pub(super) async fn delete_todo_impl(
        &self,
        params: DeleteTodoParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "delete_todo").await?;
        self.store
            .check_todo_write(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        self.store
            .delete_todo(params.todo_id)
            .await
            .map_err(|e| McpError::internal_error(format!("删除失败: {}", e), None))?;

        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "待办 ID {} 已移入回收站",
            params.todo_id
        ))]))
    }

    pub(super) async fn list_todo_lists_impl(&self) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "list_todo_lists").await?;

        let lists = self
            .store
            .find_all_todo_lists()
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?;

        let content = ContentBlock::json(lists)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn create_todo_list_impl(
        &self,
        params: CreateTodoListParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "create_todo_list").await?;

        let list = TodoList {
            name: params.name,
            icon: params.icon.unwrap_or_default(),
            color: params.color.unwrap_or_default(),
            ..Default::default()
        };

        let created = self
            .store
            .create_todo_list(&list)
            .await
            .map_err(|e| McpError::internal_error(format!("创建失败: {}", e), None))?;

        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "待办清单创建成功，ID: {}，名称: {}",
            created.id, created.name
        ))]))
    }

    pub(super) async fn todo_stats_impl(&self) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "todo_stats").await?;

        let stats = self
            .store
            .todo_stats()
            .await
            .map_err(|e| McpError::internal_error(format!("统计失败: {}", e), None))?;

        let content = ContentBlock::json(stats)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }
}
