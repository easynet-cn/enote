//! [`TodoStore`] 实现

use super::*;

// ============================================================================
// TodoStore 实现
// ============================================================================

#[async_trait::async_trait]
impl TodoStore for GitStore {
    async fn search_todos(&self, param: &TodoSearchParam) -> Result<Vec<Todo>, AppError> {
        let mut todos = self.load_all_todos().await?;

        // 回收站过滤
        if param.deleted {
            todos.retain(|t| t.deleted_at.is_some());
        } else {
            todos.retain(|t| t.deleted_at.is_none());
        }

        // 关键词过滤
        if !param.keyword.is_empty() {
            let kw = param.keyword.to_lowercase();
            todos.retain(|t| {
                t.title.to_lowercase().contains(&kw) || t.description.to_lowercase().contains(&kw)
            });
        }

        // 清单过滤
        if let Some(list_id) = param.list_id {
            todos.retain(|t| t.list_id == Some(list_id));
        }

        // 标签过滤
        if let Some(tag_id) = param.tag_id {
            let paths: Vec<PathBuf> = {
                let idx = self.todo_index.read().unwrap();
                idx.values().cloned().collect()
            };
            // 获取有该标签的 todo id 集合
            let mut matching_ids = std::collections::HashSet::new();
            for path in &paths {
                if let Ok(content) = tokio::fs::read_to_string(path).await {
                    let (yaml, _) = Self::split_frontmatter(&content);
                    if let Some(y) = yaml
                        && let Ok(fm) = yaml_serde::from_str::<TodoFrontmatter>(&y)
                        && fm.tags.contains(&tag_id)
                    {
                        matching_ids.insert(fm.id);
                    }
                }
            }
            todos.retain(|t| matching_ids.contains(&t.id));
        }

        // 完成状态过滤
        if let Some(completed) = param.completed {
            todos.retain(|t| {
                if completed {
                    t.is_completed == 1
                } else {
                    t.is_completed == 0
                }
            });
        }

        // 优先级过滤
        if let Some(priority) = param.priority {
            todos.retain(|t| t.priority == priority);
        }

        // 视图过滤
        match param.view.as_str() {
            "today" => {
                todos.retain(|t| {
                    t.is_completed == 0 && t.due_date.map(|d| Self::is_today(&d)).unwrap_or(false)
                });
            }
            "planned" => {
                todos.retain(|t| t.due_date.is_some() && t.is_completed == 0);
            }
            "overdue" => {
                todos.retain(|t| {
                    t.is_completed == 0 && t.due_date.map(|d| Self::is_overdue(&d)).unwrap_or(false)
                });
            }
            _ => {}
        }

        // 排序
        let sort_field = if param.sort_field.is_empty() {
            "manual"
        } else {
            param.sort_field.as_str()
        };
        let sort_desc = param.sort_order != "asc";

        todos.sort_by(|a, b| {
            let ord = match sort_field {
                "dueDate" => a.due_date.cmp(&b.due_date),
                "priority" => a.priority.cmp(&b.priority),
                "createTime" => a.create_time.cmp(&b.create_time),
                _ => a.sort_order.cmp(&b.sort_order),
            };
            if sort_desc { ord.reverse() } else { ord }
        });

        Ok(todos)
    }

    async fn find_todo(&self, id: i64) -> Result<Option<Todo>, AppError> {
        let path = match self.get_todo_path(id) {
            Some(p) => p,
            None => return Ok(None),
        };
        let todo = self.read_todo_file(&path).await?;
        Ok(Some(todo))
    }

    async fn create_todo(&self, todo: &Todo) -> Result<Todo, AppError> {
        let mut todo = todo.clone();
        if todo.id == 0 {
            todo.id = self.gen_id();
        }
        if todo.uuid.is_none() || todo.uuid.as_ref().map(|u| u.is_empty()).unwrap_or(true) {
            todo.uuid = Some(Self::gen_uuid());
        }
        let now = Utc::now().naive_local();
        if todo.create_time.is_none() {
            todo.create_time = Some(now);
        }
        todo.update_time = Some(now);

        let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let list_name = self.get_todo_list_name(todo.list_id);
        let path = self.todo_file_path(&uuid, &list_name, false);
        self.write_todo_file(&path, &todo).await?;
        self.index_todo(todo.id, path);

        self.git_commit(&format!("Create todo: {}", todo.title));
        Ok(todo)
    }

    async fn update_todo(&self, todo: &Todo) -> Result<Option<Todo>, AppError> {
        let old_path = self
            .get_todo_path(todo.id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("待办不存在: id={}", todo.id)))?;

        // 读取旧文件获取 uuid
        let old_content = tokio::fs::read_to_string(&old_path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取旧待办失败: {}", e)))?;
        let (old_yaml, _) = Self::split_frontmatter(&old_content);
        let old_fm: TodoFrontmatter = if let Some(y) = old_yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            TodoFrontmatter::default()
        };

        let mut todo = todo.clone();
        todo.uuid = old_fm.uuid.clone().or_else(|| Some(Self::gen_uuid()));
        todo.update_time = Some(Utc::now().naive_local());

        let deleted = old_fm.deleted_at.is_some();
        let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let list_name = self.get_todo_list_name(todo.list_id);
        let new_path = self.todo_file_path(&uuid, &list_name, deleted);

        self.write_todo_file(&new_path, &todo).await?;
        if new_path != old_path {
            let _ = tokio::fs::remove_file(&old_path).await;
            self.index_todo(todo.id, new_path);
        }

        self.git_commit(&format!("Update todo: {}", todo.title));
        Ok(Some(todo))
    }

    async fn toggle_todo(&self, id: i64) -> Result<Option<Todo>, AppError> {
        let path = self
            .get_todo_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("待办不存在: id={}", id)))?;

        let mut todo = self.read_todo_file(&path).await?;
        todo.is_completed = if todo.is_completed == 1 { 0 } else { 1 };
        if todo.is_completed == 1 {
            todo.completed_at = Some(Utc::now().naive_local());
        } else {
            todo.completed_at = None;
        }
        todo.update_time = Some(Utc::now().naive_local());

        self.write_todo_file(&path, &todo).await?;
        self.git_commit(&format!("Toggle todo: {}", todo.title));
        Ok(Some(todo))
    }

    async fn delete_todo(&self, id: i64) -> Result<(), AppError> {
        let path = self
            .get_todo_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("待办不存在: id={}", id)))?;

        let mut todo = self.read_todo_file(&path).await?;
        todo.deleted_at = Some(Utc::now().naive_local());

        let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let list_name = self.get_todo_list_name(todo.list_id);
        let new_path = self.todo_file_path(&uuid, &list_name, true);

        self.write_todo_file(&new_path, &todo).await?;
        if new_path != path {
            let _ = tokio::fs::remove_file(&path).await;
            self.index_todo(id, new_path);
        }

        self.git_commit(&format!("Delete todo: {}", todo.title));
        Ok(())
    }

    async fn restore_todo(&self, id: i64) -> Result<(), AppError> {
        let path = self
            .get_todo_path(id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("待办不存在: id={}", id)))?;

        let mut todo = self.read_todo_file(&path).await?;
        todo.deleted_at = None;
        todo.update_time = Some(Utc::now().naive_local());

        let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
        let list_name = self.get_todo_list_name(todo.list_id);
        let new_path = self.todo_file_path(&uuid, &list_name, false);

        self.write_todo_file(&new_path, &todo).await?;
        if new_path != path {
            let _ = tokio::fs::remove_file(&path).await;
            self.index_todo(id, new_path);
        }

        self.git_commit(&format!("Restore todo: {}", todo.title));
        Ok(())
    }

    async fn permanent_delete_todo(&self, id: i64) -> Result<(), AppError> {
        if let Some(path) = self.get_todo_path(id) {
            let _ = tokio::fs::remove_file(&path).await;
            self.unindex_todo(id);
        }
        self.git_commit(&format!("Permanently delete todo: {}", id));
        Ok(())
    }

    async fn empty_todo_trash(&self) -> Result<u64, AppError> {
        let trash_dir = self.todos_dir().join("_trash");
        let mut count = 0u64;

        if let Ok(mut entries) = tokio::fs::read_dir(&trash_dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false) {
                    if let Ok(content) = tokio::fs::read_to_string(&path).await {
                        let (yaml, _) = Self::split_frontmatter(&content);
                        if let Some(y) = yaml
                            && let Ok(fm) = yaml_serde::from_str::<TodoFrontmatter>(&y)
                        {
                            self.unindex_todo(fm.id);
                        }
                    }
                    let _ = tokio::fs::remove_file(&path).await;
                    count += 1;
                }
            }
        }

        if count > 0 {
            self.git_commit(&format!("Empty todo trash: {} items", count));
        }
        Ok(count)
    }

    async fn find_all_todo_lists(&self) -> Result<Vec<TodoList>, AppError> {
        let idx = self.todo_list_index.read().unwrap();
        let mut lists: Vec<TodoList> = idx
            .values()
            .map(|m| TodoList {
                id: m.id,
                name: m.name.clone(),
                icon: m.icon.clone(),
                color: m.color.clone(),
                sort_order: m.sort_order,
                mcp_access: m.mcp_access,
                create_time: Self::string_to_opt_dt(&m.create_time),
                update_time: Self::string_to_opt_dt(&m.update_time),
            })
            .collect();
        lists.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then(a.id.cmp(&b.id)));
        Ok(lists)
    }

    async fn create_todo_list(&self, list: &TodoList) -> Result<TodoList, AppError> {
        let mut list = list.clone();
        if list.id == 0 {
            list.id = self.gen_id();
        }
        let now = Utc::now().naive_local();
        if list.create_time.is_none() {
            list.create_time = Some(now);
        }
        list.update_time = Some(now);

        let dir_name = Self::safe_dir_name(&list.name);
        let dir_path = self.todos_dir().join(&dir_name);
        tokio::fs::create_dir_all(&dir_path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("创建清单目录失败: {}", e)))?;

        let meta = TodoListMeta {
            id: list.id,
            name: list.name.clone(),
            icon: list.icon.clone(),
            color: list.color.clone(),
            sort_order: list.sort_order,
            mcp_access: list.mcp_access,
            create_time: Self::opt_dt_to_string(&list.create_time),
            update_time: Self::opt_dt_to_string(&list.update_time),
            dir_name,
        };

        let meta_path = dir_path.join(".todo-list.yml");
        let yaml = yaml_serde::to_string(&meta)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化清单元数据失败: {}", e)))?;
        tokio::fs::write(&meta_path, yaml)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入清单元数据失败: {}", e)))?;

        {
            let mut idx = self.todo_list_index.write().unwrap();
            idx.insert(list.id, meta);
        }

        self.git_commit(&format!("Create todo list: {}", list.name));
        Ok(list)
    }

    async fn update_todo_list(&self, list: &TodoList) -> Result<Option<TodoList>, AppError> {
        let mut list = list.clone();
        list.update_time = Some(Utc::now().naive_local());

        let old_meta = {
            let idx = self.todo_list_index.read().unwrap();
            idx.get(&list.id).cloned()
        }
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("清单不存在: id={}", list.id)))?;

        let new_dir_name = Self::safe_dir_name(&list.name);
        let old_dir_path = self.todos_dir().join(&old_meta.dir_name);
        let new_dir_path = self.todos_dir().join(&new_dir_name);

        // 如果目录名变化，重命名目录
        if old_meta.dir_name != new_dir_name {
            if old_dir_path.exists() {
                tokio::fs::rename(&old_dir_path, &new_dir_path)
                    .await
                    .map_err(|e| {
                        AppError::Internal(anyhow::anyhow!("重命名清单目录失败: {}", e))
                    })?;
            } else {
                tokio::fs::create_dir_all(&new_dir_path)
                    .await
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
            }

            // 更新 todo_index 路径
            {
                let mut idx = self.todo_index.write().unwrap();
                for path in idx.values_mut() {
                    if let Ok(rel) = path.strip_prefix(&old_dir_path) {
                        *path = new_dir_path.join(rel);
                    }
                }
            }
        }

        let meta = TodoListMeta {
            id: list.id,
            name: list.name.clone(),
            icon: list.icon.clone(),
            color: list.color.clone(),
            sort_order: list.sort_order,
            mcp_access: list.mcp_access,
            create_time: Self::opt_dt_to_string(&list.create_time),
            update_time: Self::opt_dt_to_string(&list.update_time),
            dir_name: new_dir_name,
        };

        let meta_path = new_dir_path.join(".todo-list.yml");
        let yaml = yaml_serde::to_string(&meta)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化清单元数据失败: {}", e)))?;
        tokio::fs::write(&meta_path, yaml)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入清单元数据失败: {}", e)))?;

        {
            let mut idx = self.todo_list_index.write().unwrap();
            idx.insert(list.id, meta);
        }

        self.git_commit(&format!("Update todo list: {}", list.name));
        Ok(Some(list))
    }

    async fn delete_todo_list(&self, id: i64) -> Result<(), AppError> {
        let meta = {
            let idx = self.todo_list_index.read().unwrap();
            idx.get(&id).cloned()
        }
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("清单不存在: id={}", id)))?;

        let dir_path = self.todos_dir().join(&meta.dir_name);

        // 将该目录下的待办移入回收站或 _unlisted
        if let Ok(mut entries) = tokio::fs::read_dir(&dir_path).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false)
                    && let Ok(mut todo) = self.read_todo_file(&path).await
                {
                    let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
                    // 移入 _unlisted
                    todo.list_id = None;
                    todo.update_time = Some(Utc::now().naive_local());
                    let new_path = self.todo_file_path(&uuid, "", false);
                    self.write_todo_file(&new_path, &todo).await?;
                    self.index_todo(todo.id, new_path);
                    let _ = tokio::fs::remove_file(&path).await;
                }
            }
        }

        // 删除目录
        let _ = tokio::fs::remove_dir_all(&dir_path).await;

        {
            let mut idx = self.todo_list_index.write().unwrap();
            idx.remove(&id);
        }

        self.git_commit(&format!("Delete todo list: {}", meta.name));
        Ok(())
    }

    async fn reorder_todos(&self, orders: Vec<(i64, i32)>) -> Result<(), AppError> {
        for (id, sort_order) in &orders {
            if let Some(path) = self.get_todo_path(*id) {
                let mut todo = self.read_todo_file(&path).await?;
                todo.sort_order = *sort_order;
                todo.update_time = Some(Utc::now().naive_local());
                self.write_todo_file(&path, &todo).await?;
            }
        }
        self.git_commit("Reorder todos");
        Ok(())
    }

    async fn find_todo_tags(&self, todo_id: i64) -> Result<Vec<i64>, AppError> {
        let path = match self.get_todo_path(todo_id) {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };

        let content = tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取待办失败: {}", e)))?;
        let (yaml, _) = Self::split_frontmatter(&content);
        let fm: TodoFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            TodoFrontmatter::default()
        };

        Ok(fm.tags)
    }

    async fn set_todo_tags(&self, todo_id: i64, tag_ids: Vec<i64>) -> Result<(), AppError> {
        let path = self
            .get_todo_path(todo_id)
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("待办不存在: id={}", todo_id)))?;

        let content = tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("读取待办失败: {}", e)))?;
        let (yaml, body) = Self::split_frontmatter(&content);
        let mut fm: TodoFrontmatter = if let Some(y) = yaml {
            yaml_serde::from_str(&y).unwrap_or_default()
        } else {
            TodoFrontmatter::default()
        };

        fm.tags = tag_ids;

        let new_yaml = yaml_serde::to_string(&fm)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("序列化失败: {}", e)))?;
        let new_content = Self::join_frontmatter(&new_yaml, &body);
        tokio::fs::write(&path, new_content)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("写入待办失败: {}", e)))?;

        self.git_commit(&format!("Set todo tags: {}", todo_id));
        Ok(())
    }

    async fn batch_toggle_todos(&self, ids: &[i64]) -> Result<u64, AppError> {
        let mut count = 0u64;
        for &id in ids {
            if self.toggle_todo(id).await?.is_some() {
                count += 1;
            }
        }
        Ok(count)
    }

    async fn batch_delete_todos(&self, ids: &[i64]) -> Result<u64, AppError> {
        let mut count = 0u64;
        for &id in ids {
            if self.delete_todo(id).await.is_ok() {
                count += 1;
            }
        }
        Ok(count)
    }

    async fn batch_move_todos(&self, ids: &[i64], list_id: Option<i64>) -> Result<u64, AppError> {
        let list_name = self.get_todo_list_name(list_id);
        let mut count = 0u64;

        for &id in ids {
            if let Some(path) = self.get_todo_path(id) {
                let mut todo = self.read_todo_file(&path).await?;
                let uuid = todo.uuid.clone().unwrap_or_else(Self::gen_uuid);
                todo.list_id = list_id;
                todo.update_time = Some(Utc::now().naive_local());

                let deleted = todo.deleted_at.is_some();
                let new_path = self.todo_file_path(&uuid, &list_name, deleted);
                self.write_todo_file(&new_path, &todo).await?;
                if new_path != path {
                    let _ = tokio::fs::remove_file(&path).await;
                    self.index_todo(id, new_path);
                }
                count += 1;
            }
        }

        if count > 0 {
            self.git_commit(&format!("Move {} todos", count));
        }
        Ok(count)
    }

    async fn todo_stats(&self) -> Result<TodoStats, AppError> {
        let todos = self.load_all_todos().await?;
        let active: Vec<&Todo> = todos.iter().filter(|t| t.deleted_at.is_none()).collect();

        let total = active.len() as u64;
        let completed = active.iter().filter(|t| t.is_completed == 1).count() as u64;
        let pending = total - completed;

        let today = Local::now().date_naive();
        let today_count = active
            .iter()
            .filter(|t| {
                t.is_completed == 0 && t.due_date.map(|d| d.date() == today).unwrap_or(false)
            })
            .count() as u64;

        let overdue_count = active
            .iter()
            .filter(|t| {
                t.is_completed == 0 && t.due_date.map(|d| d.date() < today).unwrap_or(false)
            })
            .count() as u64;

        let completion_rate = if total > 0 {
            (completed as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        Ok(TodoStats {
            total_count: total,
            completed_count: completed,
            pending_count: pending,
            today_count,
            overdue_count,
            completion_rate,
        })
    }
}
