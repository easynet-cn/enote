//! [`NoteStore`] 实现

use super::*;

// ============================================================================
// NoteStore 实现
// ============================================================================

#[async_trait::async_trait]
impl NoteStore for GitStore {
    // ======== 笔记 ========

    async fn find_note_by_id(&self, id: i64) -> Result<Option<Note>, AppError> {
        let Some(path) = self.get_note_path(id) else {
            return Ok(None);
        };
        self.read_note_file(&path).await.map(Some)
    }

    async fn create_note(&self, note: &Note) -> Result<Option<Note>, AppError> {
        let mut note = note.clone();
        if note.id == 0 {
            note.id = self.gen_id();
        }
        if note.uuid.is_none() {
            note.uuid = Some(Self::gen_uuid());
        }
        let now = Utc::now().naive_local();
        if note.create_time.is_none() {
            note.create_time = Some(now);
        }
        note.update_time = Some(now);

        let uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let uuid = if uuid.is_empty() {
            Self::gen_uuid()
        } else {
            uuid
        };
        note.uuid = Some(uuid.clone());

        let notebook_name = if note.notebook_name.is_empty() {
            self.get_notebook_name(note.notebook_id)
        } else {
            note.notebook_name.clone()
        };
        note.notebook_name = notebook_name;

        let path = self.note_file_path(&uuid, &note.notebook_name, false);
        self.write_note_file(&path, &note).await?;
        self.index_note(note.id, path);
        self.git_commit(&format!("Create note: {}", note.title));

        Ok(Some(note))
    }

    async fn update_note(&self, note: &Note) -> Result<Option<Note>, AppError> {
        // 查找现有文件
        let old_path = self
            .get_note_path(note.id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", note.id)))?;

        // 读取旧文件获取 uuid 和 links
        let old_content = tokio::fs::read_to_string(&old_path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取旧笔记失败: {}", e)))?;
        let (old_yaml, _) = Self::split_frontmatter(&old_content);
        let old_fm: NoteFrontmatter = if let Some(y) = old_yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            NoteFrontmatter::default()
        };

        let mut note = note.clone();
        note.uuid = old_fm.uuid.clone().or_else(|| Some(Self::gen_uuid()));
        note.update_time = Some(Utc::now().naive_local());

        // 如果笔记本名称变化，需要移动文件
        let new_notebook_name = if note.notebook_name.is_empty() {
            self.get_notebook_name(note.notebook_id)
        } else {
            note.notebook_name.clone()
        };
        note.notebook_name = new_notebook_name;

        let deleted = old_fm.deleted_at.is_some();
        let uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let new_path = self.note_file_path(&uuid, &note.notebook_name, deleted);

        // 写入新位置
        self.write_note_file(&new_path, &note).await?;

        // 如果路径变化，删除旧文件
        if new_path != old_path {
            let _ = tokio::fs::remove_file(&old_path).await;
            self.index_note(note.id, new_path.clone());
        }

        self.git_commit(&format!("Update note: {}", note.title));
        Ok(Some(note))
    }

    async fn delete_note_by_id(&self, id: i64) -> Result<(), AppError> {
        let path = self
            .get_note_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", id)))?;

        let mut note = self.read_note_file(&path).await?;
        note.deleted_at = Some(Utc::now().naive_local());

        let uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let new_path = self.note_file_path(&uuid, &note.notebook_name, true);

        // 写入回收站
        self.write_note_file(&new_path, &note).await?;

        // 删除旧位置文件
        if new_path != path {
            let _ = tokio::fs::remove_file(&path).await;
            self.index_note(id, new_path);
        }

        self.git_commit(&format!("Delete note: {}", note.title));
        Ok(())
    }

    async fn search_page_notes(
        &self,
        param: &NoteSearchPageParam,
    ) -> Result<PageResult<Note>, AppError> {
        let mut notes = self.load_all_notes().await?;

        // 过滤：只显示未删除的
        notes.retain(|n| n.deleted_at.is_none());

        // 按笔记本过滤
        if param.notebook_id > 0 {
            notes.retain(|n| n.notebook_id == param.notebook_id);
        }

        // 按标签过滤
        if param.tag_id > 0 {
            let tag_name = {
                let tags = self.tags.read().unwrap();
                tags.iter()
                    .find(|t| t.id == param.tag_id)
                    .map(|t| t.name.clone())
            }
            .unwrap_or_default();
            if !tag_name.is_empty() {
                notes.retain(|n| n.tags.iter().any(|t| t.name == tag_name));
            }
        }

        // 按关键词过滤（搜索标题和内容）
        if !param.keyword.is_empty() {
            let kw = param.keyword.to_lowercase();
            notes.retain(|n| {
                let title_match = n.title.to_lowercase().contains(&kw);
                let content_match = if crypto::is_encrypted(&n.content) {
                    let decrypted = self.decrypt_content(&n.content);
                    decrypted.to_lowercase().contains(&kw)
                } else {
                    n.content.to_lowercase().contains(&kw)
                };
                title_match || content_match
            });
        }

        // 按星标过滤
        if param.is_starred {
            notes.retain(|n| n.is_starred == 1);
        }

        // 排序
        let sort_field = if param.sort_field.is_empty() {
            "update_time"
        } else {
            param.sort_field.as_str()
        };
        let sort_desc = param.sort_order != "asc";

        notes.sort_by(|a, b| {
            let ord = match sort_field {
                "title" => a.title.cmp(&b.title),
                "create_time" => a.create_time.cmp(&b.create_time),
                _ => a.update_time.cmp(&b.update_time),
            };
            if sort_desc { ord.reverse() } else { ord }
        });

        // 分页
        let total = notes.len() as i64;
        let start = param.page_param.start() as usize;
        let page_size = param.page_param.page_size as usize;
        if start < notes.len() {
            notes.truncate((start + page_size).min(notes.len()));
            notes.drain(..start);
        } else {
            notes.clear();
        }

        let mut result = PageResult::with_data(total, notes);
        result.total_pages(param.page_param.page_size);
        Ok(result)
    }

    async fn note_stats(&self, param: &NoteSearchPageParam) -> Result<NoteStatsResult, AppError> {
        let notes = self.load_all_notes().await?;

        let mut filtered: Vec<&Note> = notes.iter().filter(|n| n.deleted_at.is_none()).collect();

        if param.notebook_id > 0 {
            filtered.retain(|n| n.notebook_id == param.notebook_id);
        }
        if param.is_starred {
            filtered.retain(|n| n.is_starred == 1);
        }
        if !param.keyword.is_empty() {
            let kw = param.keyword.to_lowercase();
            filtered.retain(|n| {
                n.title.to_lowercase().contains(&kw)
                    || (!crypto::is_encrypted(&n.content) && n.content.to_lowercase().contains(&kw))
            });
        }

        let total = filtered.len() as i64;
        let mut notebook_counts = HashMap::new();
        for n in &filtered {
            *notebook_counts.entry(n.notebook_id).or_insert(0) += 1;
        }

        Ok(NoteStatsResult {
            total,
            notebook_counts,
        })
    }

    async fn batch_move_notes(&self, note_ids: &[i64], notebook_id: i64) -> Result<(), AppError> {
        let notebook_name = self.get_notebook_name(notebook_id);

        for &id in note_ids {
            if let Some(path) = self.get_note_path(id) {
                let mut note = self.read_note_file(&path).await?;
                let old_uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
                note.notebook_id = notebook_id;
                note.notebook_name = notebook_name.clone();
                note.update_time = Some(Utc::now().naive_local());

                let new_path = self.note_file_path(&old_uuid, &notebook_name, false);
                self.write_note_file(&new_path, &note).await?;
                if new_path != path {
                    let _ = tokio::fs::remove_file(&path).await;
                    self.index_note(id, new_path);
                }
            }
        }

        self.git_commit(&format!(
            "Move {} notes to notebook {}",
            note_ids.len(),
            notebook_name
        ));
        Ok(())
    }

    async fn batch_delete_notes(&self, note_ids: &[i64]) -> Result<(), AppError> {
        for &id in note_ids {
            let _ = self.delete_note_by_id(id).await;
        }
        Ok(())
    }

    async fn toggle_note_star(&self, id: i64) -> Result<Option<Note>, AppError> {
        let path = self
            .get_note_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", id)))?;

        let mut note = self.read_note_file(&path).await?;
        note.is_starred = if note.is_starred == 1 { 0 } else { 1 };
        note.update_time = Some(Utc::now().naive_local());

        self.write_note_file(&path, &note).await?;
        self.git_commit(&format!("Toggle star: {}", note.title));
        Ok(Some(note))
    }

    async fn toggle_note_pin(&self, id: i64) -> Result<Option<Note>, AppError> {
        let path = self
            .get_note_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", id)))?;

        let mut note = self.read_note_file(&path).await?;
        note.is_pinned = if note.is_pinned == 1 { 0 } else { 1 };
        note.update_time = Some(Utc::now().naive_local());

        self.write_note_file(&path, &note).await?;
        self.git_commit(&format!("Toggle pin: {}", note.title));
        Ok(Some(note))
    }

    async fn restore_note(&self, id: i64) -> Result<(), AppError> {
        let path = self
            .get_note_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", id)))?;

        let mut note = self.read_note_file(&path).await?;
        note.deleted_at = None;
        note.update_time = Some(Utc::now().naive_local());

        let uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let new_path = self.note_file_path(&uuid, &note.notebook_name, false);

        self.write_note_file(&new_path, &note).await?;
        if new_path != path {
            let _ = tokio::fs::remove_file(&path).await;
            self.index_note(id, new_path);
        }

        self.git_commit(&format!("Restore note: {}", note.title));
        Ok(())
    }

    async fn permanent_delete_note(&self, id: i64) -> Result<(), AppError> {
        let path = self
            .get_note_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记不存在: id={}", id)))?;

        let _ = tokio::fs::remove_file(&path).await;
        self.unindex_note(id);
        self.git_commit(&format!("Permanently delete note: {}", id));
        Ok(())
    }

    async fn empty_trash(&self) -> Result<(), AppError> {
        let trash_dir = self.notes_dir().join("_trash");
        if let Ok(mut entries) = tokio::fs::read_dir(&trash_dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false) {
                    // 解析 ID 并从索引中移除
                    if let Ok(content) = tokio::fs::read_to_string(&path).await {
                        let (yaml, _) = Self::split_frontmatter(&content);
                        if let Some(y) = yaml
                            && let Ok(fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
                        {
                            self.unindex_note(fm.id);
                        }
                    }
                    let _ = tokio::fs::remove_file(&path).await;
                }
            }
        }
        self.git_commit("Empty trash");
        Ok(())
    }

    async fn find_deleted_notes(
        &self,
        page_param: &PageParam,
    ) -> Result<PageResult<Note>, AppError> {
        let trash_dir = self.notes_dir().join("_trash");
        let mut notes = Vec::new();

        if let Ok(mut entries) = tokio::fs::read_dir(&trash_dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false)
                    && let Ok(note) = self.read_note_file(&path).await
                {
                    notes.push(note);
                }
            }
        }

        // 按删除时间倒序
        notes.sort_by_key(|a| std::cmp::Reverse(a.deleted_at));

        let total = notes.len() as i64;
        let start = page_param.start() as usize;
        let page_size = page_param.page_size as usize;
        if start < notes.len() {
            notes.truncate((start + page_size).min(notes.len()));
            notes.drain(..start);
        } else {
            notes.clear();
        }

        let mut result = PageResult::with_data(total, notes);
        result.total_pages(page_param.page_size);
        Ok(result)
    }

    async fn search_page_note_histories(
        &self,
        _param: &NoteHistorySearchPageParam,
    ) -> Result<PageResult<NoteHistory>, AppError> {
        // GitStore 不支持结构化历史，用 git log 替代（未来实现）
        Ok(PageResult::default())
    }

    // ======== 笔记本 ========

    async fn find_all_notebooks(&self) -> Result<Vec<Notebook>, AppError> {
        let idx = self.notebook_index.read().unwrap();
        let mut notebooks: Vec<Notebook> = idx
            .values()
            .map(|m| Notebook {
                id: m.id,
                parent_id: m.parent_id,
                name: m.name.clone(),
                description: m.description.clone(),
                icon: m.icon.clone(),
                cls: m.cls.clone(),
                sort_order: m.sort_order,
                mcp_access: m.mcp_access,
                create_time: Self::string_to_opt_dt(&m.create_time),
                update_time: Self::string_to_opt_dt(&m.update_time),
            })
            .collect();
        notebooks.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.id.cmp(&b.id)));
        Ok(notebooks)
    }

    async fn create_notebook(&self, notebook: &Notebook) -> Result<Option<Notebook>, AppError> {
        let mut notebook = notebook.clone();
        if notebook.id == 0 {
            notebook.id = self.gen_id();
        }
        let now = Utc::now().naive_local();
        if notebook.create_time.is_none() {
            notebook.create_time = Some(now);
        }
        notebook.update_time = Some(now);

        let dir_name = Self::safe_dir_name(&notebook.name);
        let dir_path = self.notes_dir().join(&dir_name);
        tokio::fs::create_dir_all(&dir_path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("创建笔记本目录失败: {}", e)))?;

        let meta = NotebookMeta {
            id: notebook.id,
            parent_id: notebook.parent_id,
            name: notebook.name.clone(),
            description: notebook.description.clone(),
            icon: notebook.icon.clone(),
            cls: notebook.cls.clone(),
            sort_order: notebook.sort_order,
            mcp_access: notebook.mcp_access,
            create_time: Self::opt_dt_to_string(&notebook.create_time),
            update_time: Self::opt_dt_to_string(&notebook.update_time),
            dir_name,
        };

        let meta_path = dir_path.join(".notebook.yml");
        let yaml = yaml_serde::to_string(&meta)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化笔记本元数据失败: {}", e)))?;
        tokio::fs::write(&meta_path, yaml)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入笔记本元数据失败: {}", e)))?;

        {
            let mut idx = self.notebook_index.write().unwrap();
            idx.insert(notebook.id, meta);
        }

        self.git_commit(&format!("Create notebook: {}", notebook.name));
        Ok(Some(notebook))
    }

    async fn update_notebook(&self, notebook: &Notebook) -> Result<Option<Notebook>, AppError> {
        let mut notebook = notebook.clone();
        notebook.update_time = Some(Utc::now().naive_local());

        // 查找旧元数据
        let old_meta = {
            let idx = self.notebook_index.read().unwrap();
            idx.get(&notebook.id).cloned()
        }
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记本不存在: id={}", notebook.id)))?;

        let new_dir_name = Self::safe_dir_name(&notebook.name);
        let old_dir_path = self.notes_dir().join(&old_meta.dir_name);
        let new_dir_path = self.notes_dir().join(&new_dir_name);

        // 如果目录名变化，重命名目录
        if old_meta.dir_name != new_dir_name {
            if old_dir_path.exists() {
                tokio::fs::rename(&old_dir_path, &new_dir_path)
                    .await
                    .map_err(|e| {
                        AppError::Internal(anyhow::anyhow!("重命名笔记本目录失败: {}", e))
                    })?;
            } else {
                tokio::fs::create_dir_all(&new_dir_path)
                    .await
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
            }

            // 更新该目录下所有笔记的 notebook 字段
            if let Ok(mut entries) = tokio::fs::read_dir(&new_dir_path).await {
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    if path.extension().map(|e| e == "md").unwrap_or(false)
                        && let Ok(mut note) = self.read_note_file(&path).await
                    {
                        note.notebook_name = notebook.name.clone();
                        note.update_time = Some(Utc::now().naive_local());
                        let _ = self.write_note_file(&path, &note).await;
                    }
                }
            }

            // 更新 note_index 路径
            {
                let mut idx = self.note_index.write().unwrap();
                for path in idx.values_mut() {
                    if let Ok(rel) = path.strip_prefix(&old_dir_path) {
                        *path = new_dir_path.join(rel);
                    }
                }
            }
        }

        let meta = NotebookMeta {
            id: notebook.id,
            parent_id: notebook.parent_id,
            name: notebook.name.clone(),
            description: notebook.description.clone(),
            icon: notebook.icon.clone(),
            cls: notebook.cls.clone(),
            sort_order: notebook.sort_order,
            mcp_access: notebook.mcp_access,
            create_time: Self::opt_dt_to_string(&notebook.create_time),
            update_time: Self::opt_dt_to_string(&notebook.update_time),
            dir_name: new_dir_name,
        };

        let meta_path = new_dir_path.join(".notebook.yml");
        let yaml = yaml_serde::to_string(&meta)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化笔记本元数据失败: {}", e)))?;
        tokio::fs::write(&meta_path, yaml)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入笔记本元数据失败: {}", e)))?;

        {
            let mut idx = self.notebook_index.write().unwrap();
            idx.insert(notebook.id, meta);
        }

        self.git_commit(&format!("Update notebook: {}", notebook.name));
        Ok(Some(notebook))
    }

    async fn delete_notebook_by_id(&self, id: i64) -> Result<(), AppError> {
        let meta = {
            let idx = self.notebook_index.read().unwrap();
            idx.get(&id).cloned()
        }
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("笔记本不存在: id={}", id)))?;

        let dir_path = self.notes_dir().join(&meta.dir_name);

        // 将该目录下的笔记移入回收站
        if let Ok(mut entries) = tokio::fs::read_dir(&dir_path).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false)
                    && let Ok(mut note) = self.read_note_file(&path).await
                {
                    note.deleted_at = Some(Utc::now().naive_local());
                    note.notebook_name = meta.name.clone();
                    let uuid = note.uuid.clone().unwrap_or_else(Self::gen_uuid);
                    let trash_path = self.note_file_path(&uuid, &note.notebook_name, true);
                    self.write_note_file(&trash_path, &note).await?;
                    self.index_note(note.id, trash_path);
                    let _ = tokio::fs::remove_file(&path).await;
                }
            }
        }

        // 删除目录
        let _ = tokio::fs::remove_dir_all(&dir_path).await;

        {
            let mut idx = self.notebook_index.write().unwrap();
            idx.remove(&id);
        }

        self.git_commit(&format!("Delete notebook: {}", meta.name));
        Ok(())
    }

    async fn reorder_notebooks(&self, orders: Vec<(i64, i32)>) -> Result<(), AppError> {
        let mut idx = self.notebook_index.write().unwrap();
        for (id, sort_order) in orders {
            if let Some(meta) = idx.get_mut(&id) {
                meta.sort_order = sort_order;
                meta.update_time = Some(Self::dt_to_string(&Utc::now().naive_local()));

                // 写回元数据文件
                let dir_path = self.notes_dir().join(&meta.dir_name);
                let meta_path = dir_path.join(".notebook.yml");
                if let Ok(yaml) = yaml_serde::to_string(&*meta) {
                    let _ = std::fs::write(&meta_path, yaml);
                }
            }
        }
        drop(idx);

        self.git_commit("Reorder notebooks");
        Ok(())
    }

    // ======== 标签 ========

    async fn find_all_tags(&self) -> Result<Vec<Tag>, AppError> {
        let tags = self.tags.read().unwrap();
        let mut result: Vec<Tag> = tags.iter().map(|t| self.tag_entry_to_tag(t)).collect();
        result.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.id.cmp(&b.id)));
        Ok(result)
    }

    async fn create_tag(&self, tag: &Tag) -> Result<Option<Tag>, AppError> {
        let mut tag = tag.clone();
        if tag.id == 0 {
            tag.id = self.gen_id();
        }
        let now = Utc::now().naive_local();
        if tag.create_time.is_none() {
            tag.create_time = Some(now);
        }
        tag.update_time = Some(now);

        let entry = TagEntry {
            id: tag.id,
            name: tag.name.clone(),
            icon: tag.icon.clone(),
            cls: tag.cls.clone(),
            sort_order: tag.sort_order,
            mcp_access: tag.mcp_access,
            create_time: Self::opt_dt_to_string(&tag.create_time),
            update_time: Self::opt_dt_to_string(&tag.update_time),
        };

        {
            let mut tags = self.tags.write().unwrap();
            tags.push(entry);
            self.save_tags_sync(&tags);
        }

        self.git_commit(&format!("Create tag: {}", tag.name));
        Ok(Some(tag))
    }

    async fn update_tag(&self, tag: &Tag) -> Result<Option<Tag>, AppError> {
        let mut tag = tag.clone();
        tag.update_time = Some(Utc::now().naive_local());

        let entry = TagEntry {
            id: tag.id,
            name: tag.name.clone(),
            icon: tag.icon.clone(),
            cls: tag.cls.clone(),
            sort_order: tag.sort_order,
            mcp_access: tag.mcp_access,
            create_time: Self::opt_dt_to_string(&tag.create_time),
            update_time: Self::opt_dt_to_string(&tag.update_time),
        };

        {
            let mut tags = self.tags.write().unwrap();
            if let Some(existing) = tags.iter_mut().find(|t| t.id == tag.id) {
                *existing = entry;
            } else {
                tags.push(entry);
            }
            self.save_tags_sync(&tags);
        }

        self.git_commit(&format!("Update tag: {}", tag.name));
        Ok(Some(tag))
    }

    async fn delete_tag_by_id(&self, id: i64) -> Result<(), AppError> {
        // 先取出被删标签的名称（索引用于按名清理笔记 frontmatter，删除后查不到了）
        let removed_name: Option<String> = {
            let mut tags = self.tags.write().unwrap();
            let name = tags.iter().find(|t| t.id == id).map(|t| t.name.clone());
            tags.retain(|t| t.id != id);
            self.save_tags_sync(&tags);
            name
        };

        // 从所有笔记中移除该标签
        let note_paths: Vec<PathBuf> = {
            let idx = self.note_index.read().unwrap();
            idx.values().cloned().collect()
        };

        for path in note_paths {
            if let Ok(content) = tokio::fs::read_to_string(&path).await {
                let (yaml, body) = Self::split_frontmatter(&content);
                if let Some(y) = yaml
                    && let Ok(mut fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
                {
                    let before_len = fm.tags.len();
                    if let Some(rm) = &removed_name {
                        fm.tags.retain(|name| name != rm);
                    }
                    if fm.tags.len() != before_len {
                        let new_yaml = yaml_serde::to_string(&fm).unwrap_or_default();
                        let new_content = Self::join_frontmatter(&new_yaml, &body);
                        let _ = tokio::fs::write(&path, new_content).await;
                    }
                }
            }
        }

        self.git_commit(&format!("Delete tag: {}", id));
        Ok(())
    }

    async fn reorder_tags(&self, orders: Vec<(i64, i32)>) -> Result<(), AppError> {
        let mut tags = self.tags.write().unwrap();
        for (id, sort_order) in orders {
            if let Some(tag) = tags.iter_mut().find(|t| t.id == id) {
                tag.sort_order = sort_order;
                tag.update_time = Some(Self::dt_to_string(&Utc::now().naive_local()));
            }
        }
        self.save_tags_sync(&tags);
        drop(tags);

        self.git_commit("Reorder tags");
        Ok(())
    }

    // ======== 模板 ========

    async fn find_all_templates(&self) -> Result<Vec<NoteTemplate>, AppError> {
        let templates = self.load_all_templates().await?;
        let mut templates = templates;
        templates.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.id.cmp(&b.id)));
        Ok(templates)
    }

    async fn create_template(
        &self,
        template: &NoteTemplate,
    ) -> Result<Option<NoteTemplate>, AppError> {
        let mut template = template.clone();
        if template.id == 0 {
            template.id = self.gen_id();
        }
        if template.uuid.is_none() || template.uuid.as_ref().map(|u| u.is_empty()).unwrap_or(true) {
            template.uuid = Some(Self::gen_uuid());
        }
        let now = Utc::now().naive_local();
        if template.create_time.is_none() {
            template.create_time = Some(now);
        }
        template.update_time = Some(now);

        let uuid = template.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let path = self.template_file_path(&uuid);
        self.write_template_file(&path, &template).await?;
        self.index_template(template.id, path);

        self.git_commit(&format!("Create template: {}", template.name));
        Ok(Some(template))
    }

    async fn update_template(
        &self,
        template: &NoteTemplate,
    ) -> Result<Option<NoteTemplate>, AppError> {
        let mut template = template.clone();
        template.update_time = Some(Utc::now().naive_local());

        // 查找现有路径
        let path = self
            .get_template_path(template.id)
            .or_else(|| {
                // 尝试用 uuid 查找
                template.uuid.as_ref().and_then(|uuid| {
                    let p = self.template_file_path(uuid);
                    if p.exists() { Some(p) } else { None }
                })
            })
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("模板不存在: id={}", template.id)))?;

        if template.uuid.is_none() {
            template.uuid = Some(Self::gen_uuid());
        }

        let uuid = template.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let new_path = self.template_file_path(&uuid);

        self.write_template_file(&new_path, &template).await?;
        if new_path != path {
            let _ = tokio::fs::remove_file(&path).await;
            self.index_template(template.id, new_path);
        }

        self.git_commit(&format!("Update template: {}", template.name));
        Ok(Some(template))
    }

    async fn delete_template_by_id(&self, id: i64) -> Result<(), AppError> {
        if let Some(path) = self.get_template_path(id) {
            let _ = tokio::fs::remove_file(&path).await;
            self.unindex_template(id);
        }
        self.git_commit(&format!("Delete template: {}", id));
        Ok(())
    }

    // ======== 笔记链接 ========

    async fn find_note_links(&self, note_id: i64) -> Result<Vec<NoteLink>, AppError> {
        let path = match self.get_note_path(note_id) {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };

        let content = tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取笔记失败: {}", e)))?;
        let (yaml, _) = Self::split_frontmatter(&content);
        let fm: NoteFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            NoteFrontmatter::default()
        };

        Ok(fm
            .links
            .iter()
            .map(|l| NoteLink {
                id: l.id,
                note_id: l.note_id,
                note_title: l.note_title.clone(),
                create_time: Self::string_to_opt_dt(&l.create_time),
            })
            .collect())
    }

    async fn create_note_link(
        &self,
        source_note_id: i64,
        target_note_id: i64,
    ) -> Result<(), AppError> {
        let source_path = self.get_note_path(source_note_id).ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("源笔记不存在: id={}", source_note_id))
        })?;

        // 读取目标笔记标题
        let target_path = self.get_note_path(target_note_id);
        let target_title = if let Some(tp) = target_path {
            self.read_note_file(&tp)
                .await
                .map(|n| n.title)
                .unwrap_or_default()
        } else {
            String::new()
        };

        // 读取源笔记 frontmatter
        let content = tokio::fs::read_to_string(&source_path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取源笔记失败: {}", e)))?;
        let (yaml, body) = Self::split_frontmatter(&content);
        let mut fm: NoteFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            NoteFrontmatter::default()
        };

        let link_id = {
            let mut counter = self.next_link_id.write().unwrap();
            *counter += 1;
            *counter
        };

        fm.links.push(LinkEntry {
            id: link_id,
            note_id: target_note_id,
            note_title: target_title,
            create_time: Some(Self::dt_to_string(&Utc::now().naive_local())),
        });

        let new_yaml = yaml_serde::to_string(&fm)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化失败: {}", e)))?;
        let new_content = Self::join_frontmatter(&new_yaml, &body);
        tokio::fs::write(&source_path, new_content)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入笔记失败: {}", e)))?;

        self.git_commit(&format!(
            "Create note link: {} -> {}",
            source_note_id, target_note_id
        ));
        Ok(())
    }

    async fn delete_note_link(&self, link_id: i64) -> Result<(), AppError> {
        // 扫描所有笔记查找该链接
        let paths: Vec<PathBuf> = {
            let idx = self.note_index.read().unwrap();
            idx.values().cloned().collect()
        };

        for path in paths {
            let content = match tokio::fs::read_to_string(&path).await {
                Ok(c) => c,
                Err(_) => continue,
            };
            let (yaml, body) = Self::split_frontmatter(&content);
            let mut fm: NoteFrontmatter = if let Some(y) = yaml {
                yaml_serde::from_str(&y).unwrap_or_default()
            } else {
                continue;
            };

            let before_len = fm.links.len();
            fm.links.retain(|l| l.id != link_id);
            if fm.links.len() != before_len {
                let new_yaml = yaml_serde::to_string(&fm).unwrap_or_default();
                let new_content = Self::join_frontmatter(&new_yaml, &body);
                let _ = tokio::fs::write(&path, new_content).await;
                self.git_commit(&format!("Delete note link: {}", link_id));
                return Ok(());
            }
        }

        Ok(())
    }

    async fn search_linkable_notes(
        &self,
        note_id: i64,
        keyword: &str,
    ) -> Result<Vec<NoteLink>, AppError> {
        let notes = self.load_all_notes().await?;
        let kw = keyword.to_lowercase();

        let mut result: Vec<NoteLink> = notes
            .iter()
            .filter(|n| n.id != note_id && n.deleted_at.is_none())
            .filter(|n| {
                if kw.is_empty() {
                    true
                } else {
                    n.title.to_lowercase().contains(&kw)
                }
            })
            .map(|n| NoteLink {
                id: 0,
                note_id: n.id,
                note_title: n.title.clone(),
                create_time: None,
            })
            .collect();

        result.sort_by(|a, b| a.note_title.cmp(&b.note_title));
        Ok(result)
    }

    // ======== 附件 ========

    async fn save_attachment(
        &self,
        note_id: i64,
        file_name: &str,
        file_data: &[u8],
        mime_type: &str,
    ) -> Result<NoteAttachment, AppError> {
        // 计算 sha256
        let mut hasher = Sha256::new();
        hasher.update(file_data);
        let hash = hasher.finalize();
        let file_hash: String = hash.iter().map(|b| format!("{:02x}", b)).collect();

        let ext = Self::ext_from_mime(mime_type, file_name);
        let attach_filename = format!("{}.{}", file_hash, ext);
        let attach_path = self.attachments_dir().join(&attach_filename);

        // 如果文件不存在则写入（去重）
        if !attach_path.exists() {
            tokio::fs::create_dir_all(self.attachments_dir())
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("创建附件目录失败: {}", e)))?;
            tokio::fs::write(&attach_path, file_data)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("写入附件文件失败: {}", e)))?;
        }

        let att_id = {
            let mut counter = self.next_attachment_id.write().unwrap();
            *counter += 1;
            *counter
        };
        let now = Utc::now().naive_local();

        let entry = AttachmentEntry {
            id: att_id,
            note_id,
            file_name: file_name.to_string(),
            file_path: attach_filename,
            file_size: file_data.len() as i64,
            mime_type: mime_type.to_string(),
            file_hash: file_hash.clone(),
            ref_count: 1,
            create_time: Some(Self::dt_to_string(&now)),
        };

        // 添加到笔记 frontmatter
        if let Some(path) = self.get_note_path(note_id) {
            let content = tokio::fs::read_to_string(&path)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("读取笔记失败: {}", e)))?;
            let (yaml, body) = Self::split_frontmatter(&content);
            let mut fm: NoteFrontmatter = if let Some(y) = yaml {
                yaml_serde::from_str(&y).unwrap_or_default()
            } else {
                NoteFrontmatter::default()
            };
            fm.attachments.push(entry.clone());
            let new_yaml = yaml_serde::to_string(&fm)
                .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化失败: {}", e)))?;
            let new_content = Self::join_frontmatter(&new_yaml, &body);
            tokio::fs::write(&path, new_content)
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("写入笔记失败: {}", e)))?;
        }

        self.git_commit(&format!("Save attachment: {}", file_name));

        Ok(NoteAttachment {
            id: entry.id,
            note_id: entry.note_id,
            file_name: entry.file_name,
            file_path: entry.file_path,
            file_size: entry.file_size,
            mime_type: entry.mime_type,
            file_hash: entry.file_hash,
            ref_count: entry.ref_count,
            create_time: Some(now),
        })
    }

    async fn find_attachments(&self, note_id: i64) -> Result<Vec<NoteAttachment>, AppError> {
        let path = match self.get_note_path(note_id) {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };

        let content = tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取笔记失败: {}", e)))?;
        let (yaml, _) = Self::split_frontmatter(&content);
        let fm: NoteFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            NoteFrontmatter::default()
        };

        Ok(fm
            .attachments
            .iter()
            .map(|a| NoteAttachment {
                id: a.id,
                note_id: a.note_id,
                file_name: a.file_name.clone(),
                file_path: a.file_path.clone(),
                file_size: a.file_size,
                mime_type: a.mime_type.clone(),
                file_hash: a.file_hash.clone(),
                ref_count: a.ref_count,
                create_time: Self::string_to_opt_dt(&a.create_time),
            })
            .collect())
    }

    async fn delete_attachment(&self, id: i64) -> Result<(), AppError> {
        let paths: Vec<PathBuf> = {
            let idx = self.note_index.read().unwrap();
            idx.values().cloned().collect()
        };

        let mut file_hash_to_delete: Option<String> = None;
        let mut file_path_to_delete: Option<String> = None;

        for path in &paths {
            let content = match tokio::fs::read_to_string(path).await {
                Ok(c) => c,
                Err(_) => continue,
            };
            let (yaml, body) = Self::split_frontmatter(&content);
            let mut fm: NoteFrontmatter = if let Some(y) = yaml {
                yaml_serde::from_str(&y).unwrap_or_default()
            } else {
                continue;
            };

            let before_len = fm.attachments.len();
            if let Some(att) = fm.attachments.iter().find(|a| a.id == id) {
                file_hash_to_delete = Some(att.file_hash.clone());
                file_path_to_delete = Some(att.file_path.clone());
            }
            fm.attachments.retain(|a| a.id != id);

            if fm.attachments.len() != before_len {
                let new_yaml = yaml_serde::to_string(&fm).unwrap_or_default();
                let new_content = Self::join_frontmatter(&new_yaml, &body);
                let _ = tokio::fs::write(path, new_content).await;
                break;
            }
        }

        // 检查是否还有其他笔记引用该文件
        if let Some(ref hash) = file_hash_to_delete {
            let all_attachments = self.scan_all_attachments().await?;
            let still_referenced = all_attachments.iter().any(|a| &a.file_hash == hash);
            if !still_referenced && let Some(fp) = file_path_to_delete {
                let full_path = self.attachments_dir().join(&fp);
                let _ = tokio::fs::remove_file(&full_path).await;
            }
        }

        self.git_commit(&format!("Delete attachment: {}", id));
        Ok(())
    }

    async fn get_attachment_stats(&self) -> Result<AttachmentStats, AppError> {
        let all = self.scan_all_attachments().await?;
        let total_count = all.len() as u64;
        let total_size: i64 = all.iter().map(|a| a.file_size).sum();
        let unique_hashes: std::collections::HashSet<&str> =
            all.iter().map(|a| a.file_hash.as_str()).collect();
        let unique_file_count = unique_hashes.len() as u64;

        // 扫描 attachments 目录查找孤立文件
        let mut orphan_count = 0u64;
        if let Ok(mut entries) = tokio::fs::read_dir(self.attachments_dir()).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.is_file() {
                    let filename = match path.file_name().and_then(|n| n.to_str()) {
                        Some(n) => n.to_string(),
                        None => continue,
                    };
                    // 检查是否有笔记引用
                    let referenced = all.iter().any(|a| a.file_path == filename);
                    if !referenced {
                        orphan_count += 1;
                    }
                }
            }
        }

        Ok(AttachmentStats {
            total_count,
            unique_file_count,
            total_size,
            orphan_count,
        })
    }

    async fn cleanup_orphan_attachments(&self) -> Result<u32, AppError> {
        let all = self.scan_all_attachments().await?;
        let referenced_files: std::collections::HashSet<String> =
            all.iter().map(|a| a.file_path.clone()).collect();

        let mut cleaned = 0u32;
        if let Ok(mut entries) = tokio::fs::read_dir(self.attachments_dir()).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.is_file() {
                    let filename = match path.file_name().and_then(|n| n.to_str()) {
                        Some(n) => n.to_string(),
                        None => continue,
                    };
                    if !referenced_files.contains(&filename) {
                        let _ = tokio::fs::remove_file(&path).await;
                        cleaned += 1;
                    }
                }
            }
        }

        if cleaned > 0 {
            self.git_commit(&format!("Clean {} orphan attachments", cleaned));
        }
        Ok(cleaned)
    }
}
