//! 工具业务逻辑实现

use super::*;
use enote_core::model::*;
use serde::Serialize;

impl ENoteMcpServer {
    pub(super) async fn search_notes_impl(
        &self,
        params: SearchNotesParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "search_notes").await?;
        let mut search_param = NoteSearchPageParam {
            page_param: PageParam {
                page_index: params.page.unwrap_or(1),
                page_size: params.page_size.unwrap_or(20).min(50),
            },
            notebook_id: params.notebook_id.unwrap_or(0),
            tag_id: params.tag_id.unwrap_or(0),
            keyword: params.keyword.unwrap_or_default(),
            sort_field: String::new(),
            sort_order: String::new(),
            is_starred: false,
        };
        search_param.normalize();

        let result = self
            .store
            .search_page_notes(&search_param)
            .await
            .map_err(|e| McpError::internal_error(format!("搜索失败: {}", e), None))?;

        // 后置过滤：根据 MCP 访问控制过滤掉 Deny 的笔记
        let access_map = self
            .store
            .resolve_notes_access(&result.data)
            .await
            .map_err(|e| McpError::internal_error(format!("权限解析失败: {}", e), None))?;

        let filtered_notes: Vec<NoteSummary> = result
            .data
            .into_iter()
            .filter(|note| {
                access_map
                    .get(&note.id)
                    .map(|p| *p != McpPermission::Deny)
                    .unwrap_or(true)
            })
            .map(NoteSummary::from)
            .collect();

        let search_result = SearchResult {
            total: result.total,
            total_pages: result.total_pages,
            notes: filtered_notes,
        };

        let content = ContentBlock::json(search_result)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn get_note_impl(
        &self,
        params: GetNoteParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "get_note").await?;

        // 检查读取权限
        self.store
            .check_note_read(params.note_id)
            .await
            .map_err(|e| McpError::invalid_request(format!("{}", e), None))?;

        let note = self
            .store
            .find_note_by_id(params.note_id)
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?;

        match note {
            Some(note) => {
                let detail = NoteDetail::from(note);
                let content = ContentBlock::json(detail).map_err(|e| {
                    McpError::internal_error(format!("JSON 序列化失败: {}", e), None)
                })?;
                Ok(CallToolResult::success(vec![content]))
            }
            None => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "笔记 ID {} 不存在",
                params.note_id
            ))])),
        }
    }

    pub(super) async fn create_note_impl(
        &self,
        params: CreateNoteParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "create_note").await?;

        // 检查目标笔记本写入权限
        let notebook_id = params.notebook_id.unwrap_or(0);
        self.store
            .check_notebook_write(notebook_id)
            .await
            .map_err(|e| McpError::invalid_request(format!("{}", e), None))?;

        let tags: Vec<Tag> = params
            .tag_ids
            .unwrap_or_default()
            .into_iter()
            .map(|id| Tag {
                id,
                ..Default::default()
            })
            .collect();

        let note = Note {
            title: params.title,
            content: params.content.unwrap_or_default(),
            notebook_id,
            tags,
            ..Default::default()
        };

        // 通过带 source 的写方法记录 AI 操作来源（Database 后端写入历史）
        let result = self
            .store
            .create_note_with_source(&note, OperateSource::Mcp)
            .await
            .map_err(|e| McpError::internal_error(format!("创建失败: {}", e), None))?;

        match result {
            Some(note) => {
                let msg = format!("笔记创建成功，ID: {}，标题: {}", note.id, note.title);
                Ok(CallToolResult::success(vec![ContentBlock::text(msg)]))
            }
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "创建后未找到笔记",
            )])),
        }
    }

    pub(super) async fn update_note_impl(
        &self,
        params: UpdateNoteParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "update_note").await?;

        // 检查写入权限
        self.store
            .check_note_write(params.note_id)
            .await
            .map_err(|e| McpError::invalid_request(format!("{}", e), None))?;

        // 先获取现有笔记
        let existing = self
            .store
            .find_note_by_id(params.note_id)
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?;

        let Some(existing) = existing else {
            return Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "笔记 ID {} 不存在",
                params.note_id
            ))]));
        };

        let tags = if let Some(tag_ids) = params.tag_ids {
            tag_ids
                .into_iter()
                .map(|id| Tag {
                    id,
                    ..Default::default()
                })
                .collect()
        } else {
            existing.tags
        };

        let note = Note {
            id: params.note_id,
            title: params.title.unwrap_or(existing.title),
            content: params.content.unwrap_or(existing.content),
            notebook_id: params.notebook_id.unwrap_or(existing.notebook_id),
            content_type: existing.content_type,
            is_pinned: existing.is_pinned,
            tags,
            ..Default::default()
        };

        let result = self
            .store
            .update_note_with_source(&note, OperateSource::Mcp)
            .await
            .map_err(|e| McpError::internal_error(format!("更新失败: {}", e), None))?;

        match result {
            Some(note) => {
                let msg = format!("笔记更新成功，ID: {}，标题: {}", note.id, note.title);
                Ok(CallToolResult::success(vec![ContentBlock::text(msg)]))
            }
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "更新后未找到笔记",
            )])),
        }
    }

    pub(super) async fn delete_note_impl(
        &self,
        params: DeleteNoteParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "delete_note").await?;

        // 检查写入权限
        self.store
            .check_note_write(params.note_id)
            .await
            .map_err(|e| McpError::invalid_request(format!("{}", e), None))?;

        self.store
            .delete_note_by_id(params.note_id)
            .await
            .map_err(|e| McpError::internal_error(format!("删除失败: {}", e), None))?;

        Ok(CallToolResult::success(vec![ContentBlock::text(format!(
            "笔记 ID {} 已移入回收站",
            params.note_id
        ))]))
    }

    // ---- 笔记本操作 ----

    pub(super) async fn list_notebooks_impl(&self) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "list_notebooks").await?;
        let notebooks = self
            .store
            .find_all_notebooks()
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?;

        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct NotebookInfo {
            id: i64,
            name: String,
            description: String,
            mcp_access: i32,
        }

        let list: Vec<NotebookInfo> = notebooks
            .into_iter()
            .map(|n| NotebookInfo {
                id: n.id,
                name: n.name,
                description: n.description,
                mcp_access: n.mcp_access,
            })
            .collect();

        let content = ContentBlock::json(list)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn create_notebook_impl(
        &self,
        params: CreateNotebookParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "create_notebook").await?;
        let notebook = Notebook {
            name: params.name,
            description: params.description.unwrap_or_default(),
            ..Default::default()
        };

        let result = self
            .store
            .create_notebook(&notebook)
            .await
            .map_err(|e| McpError::internal_error(format!("创建失败: {}", e), None))?;

        match result {
            Some(nb) => {
                let msg = format!("笔记本创建成功，ID: {}，名称: {}", nb.id, nb.name);
                Ok(CallToolResult::success(vec![ContentBlock::text(msg)]))
            }
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "创建后未找到笔记本",
            )])),
        }
    }

    // ---- 标签操作 ----

    pub(super) async fn list_tags_impl(&self) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "list_tags").await?;
        let tags = self
            .store
            .find_all_tags()
            .await
            .map_err(|e| McpError::internal_error(format!("查询失败: {}", e), None))?;

        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct TagAccessInfo {
            id: i64,
            name: String,
            mcp_access: i32,
        }

        let list: Vec<TagAccessInfo> = tags
            .into_iter()
            .map(|t| TagAccessInfo {
                id: t.id,
                name: t.name,
                mcp_access: t.mcp_access,
            })
            .collect();

        let content = ContentBlock::json(list)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }

    pub(super) async fn create_tag_impl(
        &self,
        params: CreateTagParams,
    ) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "create_tag").await?;
        let tag = Tag {
            name: params.name,
            ..Default::default()
        };

        let result = self
            .store
            .create_tag(&tag)
            .await
            .map_err(|e| McpError::internal_error(format!("创建失败: {}", e), None))?;

        match result {
            Some(t) => {
                let msg = format!("标签创建成功，ID: {}，名称: {}", t.id, t.name);
                Ok(CallToolResult::success(vec![ContentBlock::text(msg)]))
            }
            None => Ok(CallToolResult::success(vec![ContentBlock::text(
                "创建后未找到标签",
            )])),
        }
    }

    // ---- 统计 ----

    pub(super) async fn note_stats_impl(&self) -> Result<CallToolResult, McpError> {
        check_tool_enabled(&self.settings, "note_stats").await?;
        let mut search_param = NoteSearchPageParam::default();
        search_param.normalize();
        let stats = self
            .store
            .note_stats(&search_param)
            .await
            .map_err(|e| McpError::internal_error(format!("统计失败: {}", e), None))?;

        let content = ContentBlock::json(stats)
            .map_err(|e| McpError::internal_error(format!("JSON 序列化失败: {}", e), None))?;
        Ok(CallToolResult::success(vec![content]))
    }
}
