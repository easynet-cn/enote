//! Frontmatter 结构、加解密与文件读写

use super::*;

// ============================================================================
// Frontmatter 辅助结构
// ============================================================================

/// 笔记 frontmatter（YAML 部分）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct NoteFrontmatter {
    pub(super) id: i64,
    #[serde(default)]
    pub(super) uuid: Option<String>,
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) content_type: i32,
    #[serde(default)]
    pub(super) notebook_id: i64,
    #[serde(default)]
    pub(super) notebook: String,
    #[serde(default)]
    pub(super) tags: Vec<String>,
    #[serde(default)]
    pub(super) is_pinned: i32,
    #[serde(default)]
    pub(super) is_starred: i32,
    #[serde(default)]
    pub(super) mcp_access: i32,
    #[serde(default)]
    pub(super) created_at: Option<String>,
    #[serde(default)]
    pub(super) updated_at: Option<String>,
    #[serde(default)]
    pub(super) deleted_at: Option<String>,
    #[serde(default)]
    pub(super) links: Vec<LinkEntry>,
    #[serde(default)]
    pub(super) attachments: Vec<AttachmentEntry>,
}

/// 链接条目（存储在笔记 frontmatter 中）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct LinkEntry {
    #[serde(default)]
    pub(super) id: i64,
    #[serde(default)]
    pub(super) note_id: i64,
    #[serde(default)]
    pub(super) note_title: String,
    #[serde(default)]
    pub(super) create_time: Option<String>,
}

/// 附件条目（存储在笔记 frontmatter 中）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct AttachmentEntry {
    #[serde(default)]
    pub(super) id: i64,
    #[serde(default)]
    pub(super) note_id: i64,
    #[serde(default)]
    pub(super) file_name: String,
    #[serde(default)]
    pub(super) file_path: String,
    #[serde(default)]
    pub(super) file_size: i64,
    #[serde(default)]
    pub(super) mime_type: String,
    #[serde(default)]
    pub(super) file_hash: String,
    #[serde(default)]
    pub(super) ref_count: i32,
    #[serde(default)]
    pub(super) create_time: Option<String>,
}

/// 待办 frontmatter（YAML 部分）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct TodoFrontmatter {
    pub(super) id: i64,
    #[serde(default)]
    pub(super) uuid: Option<String>,
    #[serde(default)]
    pub(super) title: String,
    // description 存在 body 中
    #[serde(default)]
    pub(super) is_completed: i32,
    #[serde(default)]
    pub(super) priority: i32,
    #[serde(default)]
    pub(super) due_date: Option<String>,
    #[serde(default)]
    pub(super) completed_at: Option<String>,
    #[serde(default)]
    pub(super) list_id: Option<i64>,
    #[serde(default)]
    pub(super) list_name: String,
    #[serde(default)]
    pub(super) sort_order: i32,
    #[serde(default)]
    pub(super) created_at: Option<String>,
    #[serde(default)]
    pub(super) updated_at: Option<String>,
    #[serde(default)]
    pub(super) deleted_at: Option<String>,
    #[serde(default)]
    pub(super) start_date: Option<String>,
    #[serde(default)]
    pub(super) remind_at: Option<String>,
    #[serde(default)]
    pub(super) is_reminded: i32,
    #[serde(default)]
    pub(super) parent_id: i64,
    #[serde(default)]
    pub(super) note_id: Option<i64>,
    #[serde(default)]
    pub(super) recurrence_type: i32,
    #[serde(default)]
    pub(super) recurrence_interval: i32,
    #[serde(default)]
    pub(super) recurrence_end_date: Option<String>,
    #[serde(default)]
    pub(super) mcp_access: i32,
    #[serde(default)]
    pub(super) tags: Vec<i64>,
}

/// 模板 frontmatter
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct TemplateFrontmatter {
    pub(super) id: i64,
    #[serde(default)]
    pub(super) uuid: Option<String>,
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) content_type: i32,
    #[serde(default)]
    pub(super) sort_order: i32,
    #[serde(default)]
    pub(super) created_at: Option<String>,
    #[serde(default)]
    pub(super) updated_at: Option<String>,
}

/// 笔记本元数据（.notebook.yml）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct NotebookMeta {
    pub(super) id: i64,
    #[serde(default)]
    pub(super) parent_id: i64,
    pub(super) name: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) icon: String,
    #[serde(default)]
    pub(super) cls: String,
    #[serde(default)]
    pub(super) sort_order: i32,
    #[serde(default)]
    pub(super) mcp_access: i32,
    #[serde(default)]
    pub(super) create_time: Option<String>,
    #[serde(default)]
    pub(super) update_time: Option<String>,
    /// 笔记本目录名（用于定位目录）
    #[serde(default)]
    pub(super) dir_name: String,
}

/// 待办清单元数据（.todo-list.yml）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct TodoListMeta {
    pub(super) id: i64,
    pub(super) name: String,
    #[serde(default)]
    pub(super) icon: String,
    #[serde(default)]
    pub(super) color: String,
    #[serde(default)]
    pub(super) sort_order: i32,
    #[serde(default)]
    pub(super) mcp_access: i32,
    #[serde(default)]
    pub(super) create_time: Option<String>,
    #[serde(default)]
    pub(super) update_time: Option<String>,
    #[serde(default)]
    pub(super) dir_name: String,
}

/// tags.yml 文件结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct TagsFile {
    #[serde(default)]
    pub(super) tags: Vec<TagEntry>,
}

/// 标签条目
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(super) struct TagEntry {
    pub(super) id: i64,
    pub(super) name: String,
    #[serde(default)]
    pub(super) icon: String,
    #[serde(default)]
    pub(super) cls: String,
    #[serde(default)]
    pub(super) sort_order: i32,
    #[serde(default)]
    pub(super) mcp_access: i32,
    #[serde(default)]
    pub(super) create_time: Option<String>,
    #[serde(default)]
    pub(super) update_time: Option<String>,
}

impl GitStore {
    // ========= 日期时间转换 =========

    /// NaiveDateTime → "yyyy-MM-dd HH:mm:ss"
    pub(super) fn dt_to_string(dt: &NaiveDateTime) -> String {
        dt.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// "yyyy-MM-dd HH:mm:ss" → NaiveDateTime
    pub(super) fn string_to_dt(s: &str) -> Option<NaiveDateTime> {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").ok()
    }

    /// Option<NaiveDateTime> → Option<String>
    pub(super) fn opt_dt_to_string(dt: &Option<NaiveDateTime>) -> Option<String> {
        dt.map(|d| Self::dt_to_string(&d))
    }

    /// Option<String> → Option<NaiveDateTime>
    pub(super) fn string_to_opt_dt(s: &Option<String>) -> Option<NaiveDateTime> {
        s.as_ref().and_then(|s| Self::string_to_dt(s))
    }

    // ========= 加密 =========

    /// 加密内容（如果密钥存在且内容未加密）
    pub(super) fn encrypt_content(&self, content: &str) -> String {
        if let Some(ref key) = self.enc_key
            && !crypto::is_encrypted(content)
            && let Ok(encrypted) = crypto::encrypt(content, key)
        {
            return encrypted;
        }
        content.to_string()
    }

    /// 解密内容（如果已加密），用于搜索匹配
    pub(super) fn decrypt_content(&self, content: &str) -> String {
        if let Some(ref key) = self.enc_key
            && crypto::is_encrypted(content)
            && let Ok(decrypted) = crypto::decrypt(content, key)
        {
            return decrypted;
        }
        content.to_string()
    }

    // ========= Frontmatter 解析 =========

    /// 将内容拆分为 (YAML 部分, body)
    ///
    /// 基于原始字符串切片定位分隔符，body 原样保留（包括末尾换行），确保写读往返无损。
    pub(super) fn split_frontmatter(content: &str) -> (Option<String>, String) {
        let rest = content.trim_start();

        // 首行必须是 ---
        let Some(first_line_end) = rest.find('\n') else {
            return (None, rest.to_string());
        };
        if rest[..first_line_end].trim_end_matches('\r') != "---" {
            return (None, rest.to_string());
        }

        // 逐行查找结束分隔符 ---
        let yaml_start = first_line_end + 1;
        let mut line_start = yaml_start;
        while line_start < rest.len() {
            let line_end = rest[line_start..]
                .find('\n')
                .map_or(rest.len(), |p| line_start + p);
            if rest[line_start..line_end].trim_end_matches('\r') == "---" {
                let yaml = rest[yaml_start..line_start].to_string();
                let body = rest[(line_end + 1).min(rest.len())..].to_string();
                return (Some(yaml), body);
            }
            line_start = line_end + 1;
        }

        (None, rest.to_string())
    }

    /// 将 YAML 和 body 合并为文件内容
    pub(super) fn join_frontmatter(yaml: &str, body: &str) -> String {
        // 去掉 yaml_serde 可能添加的前导 ---
        let yaml = yaml
            .trim_start_matches("---\n")
            .trim_start_matches("---\r\n")
            .trim();
        format!("---\n{}\n---\n{}", yaml, body)
    }

    // ========= 文件读写（异步） =========

    /// 读取笔记文件
    pub(super) async fn read_note_file(&self, path: &Path) -> Result<Note, AppError> {
        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取笔记文件失败: {}", e)))?;

        let (yaml, body) = Self::split_frontmatter(&content);

        let fm: NoteFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).map_err(|e| {
                AppError::Internal(anyhow::anyhow!("解析笔记 frontmatter 失败: {}", e))
            })?
        } else {
            NoteFrontmatter::default()
        };

        // 构建标签列表
        let tags = self.tags_from_names(&fm.tags);

        Ok(Note {
            id: fm.id,
            uuid: fm.uuid,
            notebook_id: fm.notebook_id,
            notebook_name: fm.notebook,
            title: fm.title,
            content: body,
            content_type: fm.content_type,
            is_pinned: fm.is_pinned,
            is_starred: fm.is_starred,
            mcp_access: fm.mcp_access,
            create_time: Self::string_to_opt_dt(&fm.created_at),
            update_time: Self::string_to_opt_dt(&fm.updated_at),
            deleted_at: Self::string_to_opt_dt(&fm.deleted_at),
            tags,
        })
    }

    /// 写入笔记文件
    pub(super) async fn write_note_file(&self, path: &Path, note: &Note) -> Result<(), AppError> {
        // 读取已有文件以保留 links 和 attachments
        let existing_links_attachments = if path.exists() {
            let content = tokio::fs::read_to_string(path)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("读取已有笔记文件失败: {}", e)))?;
            let (yaml, _) = Self::split_frontmatter(&content);
            if let Some(y) = yaml {
                yaml_serde::from_str::<NoteFrontmatter>(&y)
                    .map(|fm| (fm.links, fm.attachments))
                    .unwrap_or((Vec::new(), Vec::new()))
            } else {
                (Vec::new(), Vec::new())
            }
        } else {
            (Vec::new(), Vec::new())
        };

        let fm = NoteFrontmatter {
            id: note.id,
            uuid: note.uuid.clone(),
            title: note.title.clone(),
            content_type: note.content_type,
            notebook_id: note.notebook_id,
            notebook: note.notebook_name.clone(),
            tags: note.tags.iter().map(|t| t.name.clone()).collect(),
            is_pinned: note.is_pinned,
            is_starred: note.is_starred,
            mcp_access: note.mcp_access,
            created_at: Self::opt_dt_to_string(&note.create_time),
            updated_at: Self::opt_dt_to_string(&note.update_time),
            deleted_at: Self::opt_dt_to_string(&note.deleted_at),
            links: existing_links_attachments.0,
            attachments: existing_links_attachments.1,
        };

        // 加密内容
        let body = self.encrypt_content(&note.content);

        let yaml = yaml_serde::to_string(&fm).map_err(|e| {
            AppError::Internal(anyhow::anyhow!("序列化笔记 frontmatter 失败: {}", e))
        })?;
        let file_content = Self::join_frontmatter(&yaml, &body);

        // 确保目录存在
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
        }

        tokio::fs::write(path, file_content)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入笔记文件失败: {}", e)))?;

        Ok(())
    }

    /// 读取待办文件
    pub(super) async fn read_todo_file(&self, path: &Path) -> Result<Todo, AppError> {
        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取待办文件失败: {}", e)))?;

        let (yaml, body) = Self::split_frontmatter(&content);

        let fm: TodoFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).map_err(|e| {
                AppError::Internal(anyhow::anyhow!("解析待办 frontmatter 失败: {}", e))
            })?
        } else {
            TodoFrontmatter::default()
        };

        Ok(Todo {
            id: fm.id,
            uuid: fm.uuid,
            title: fm.title,
            description: body,
            is_completed: fm.is_completed,
            priority: fm.priority,
            due_date: Self::string_to_opt_dt(&fm.due_date),
            completed_at: Self::string_to_opt_dt(&fm.completed_at),
            list_id: fm.list_id,
            sort_order: fm.sort_order,
            create_time: Self::string_to_opt_dt(&fm.created_at),
            update_time: Self::string_to_opt_dt(&fm.updated_at),
            deleted_at: Self::string_to_opt_dt(&fm.deleted_at),
            start_date: Self::string_to_opt_dt(&fm.start_date),
            remind_at: Self::string_to_opt_dt(&fm.remind_at),
            is_reminded: fm.is_reminded,
            parent_id: fm.parent_id,
            note_id: fm.note_id,
            recurrence_type: fm.recurrence_type,
            recurrence_interval: fm.recurrence_interval,
            recurrence_end_date: Self::string_to_opt_dt(&fm.recurrence_end_date),
            mcp_access: fm.mcp_access,
        })
    }

    /// 写入待办文件
    pub(super) async fn write_todo_file(&self, path: &Path, todo: &Todo) -> Result<(), AppError> {
        // 读取已有文件以保留 tags
        let existing_tags = if path.exists() {
            let content = tokio::fs::read_to_string(path)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("读取已有待办文件失败: {}", e)))?;
            let (yaml, _) = Self::split_frontmatter(&content);
            if let Some(y) = yaml {
                yaml_serde::from_str::<TodoFrontmatter>(&y)
                    .map(|fm| fm.tags)
                    .unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        let fm = TodoFrontmatter {
            id: todo.id,
            uuid: todo.uuid.clone(),
            title: todo.title.clone(),
            is_completed: todo.is_completed,
            priority: todo.priority,
            due_date: Self::opt_dt_to_string(&todo.due_date),
            completed_at: Self::opt_dt_to_string(&todo.completed_at),
            list_id: todo.list_id,
            list_name: self.get_todo_list_name(todo.list_id),
            sort_order: todo.sort_order,
            created_at: Self::opt_dt_to_string(&todo.create_time),
            updated_at: Self::opt_dt_to_string(&todo.update_time),
            deleted_at: Self::opt_dt_to_string(&todo.deleted_at),
            start_date: Self::opt_dt_to_string(&todo.start_date),
            remind_at: Self::opt_dt_to_string(&todo.remind_at),
            is_reminded: todo.is_reminded,
            parent_id: todo.parent_id,
            note_id: todo.note_id,
            recurrence_type: todo.recurrence_type,
            recurrence_interval: todo.recurrence_interval,
            recurrence_end_date: Self::opt_dt_to_string(&todo.recurrence_end_date),
            mcp_access: todo.mcp_access,
            tags: existing_tags,
        };

        let yaml = yaml_serde::to_string(&fm).map_err(|e| {
            AppError::Internal(anyhow::anyhow!("序列化待办 frontmatter 失败: {}", e))
        })?;
        let file_content = Self::join_frontmatter(&yaml, &todo.description);

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
        }

        tokio::fs::write(path, file_content)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入待办文件失败: {}", e)))?;

        Ok(())
    }

    /// 读取模板文件
    pub(super) async fn read_template_file(&self, path: &Path) -> Result<NoteTemplate, AppError> {
        let content = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取模板文件失败: {}", e)))?;

        let (yaml, body) = Self::split_frontmatter(&content);

        let fm: TemplateFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).map_err(|e| {
                AppError::Internal(anyhow::anyhow!("解析模板 frontmatter 失败: {}", e))
            })?
        } else {
            TemplateFrontmatter::default()
        };

        Ok(NoteTemplate {
            id: fm.id,
            uuid: fm.uuid,
            name: fm.name,
            content: body,
            content_type: fm.content_type,
            sort_order: fm.sort_order,
            create_time: Self::string_to_opt_dt(&fm.created_at),
            update_time: Self::string_to_opt_dt(&fm.updated_at),
        })
    }

    /// 写入模板文件
    pub(super) async fn write_template_file(
        &self,
        path: &Path,
        template: &NoteTemplate,
    ) -> Result<(), AppError> {
        let fm = TemplateFrontmatter {
            id: template.id,
            uuid: template.uuid.clone(),
            name: template.name.clone(),
            content_type: template.content_type,
            sort_order: template.sort_order,
            created_at: Self::opt_dt_to_string(&template.create_time),
            updated_at: Self::opt_dt_to_string(&template.update_time),
        };

        let yaml = yaml_serde::to_string(&fm).map_err(|e| {
            AppError::Internal(anyhow::anyhow!("序列化模板 frontmatter 失败: {}", e))
        })?;
        let file_content = Self::join_frontmatter(&yaml, &template.content);

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
        }

        tokio::fs::write(path, file_content)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入模板文件失败: {}", e)))?;

        Ok(())
    }
}
