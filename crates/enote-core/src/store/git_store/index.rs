//! 索引重建、元数据与标签加载

use super::*;

impl GitStore {
    // ========= 索引操作 =========

    pub(super) fn index_note(&self, id: i64, path: PathBuf) {
        self.note_index.write().unwrap().insert(id, path);
    }

    pub(super) fn unindex_note(&self, id: i64) {
        self.note_index.write().unwrap().remove(&id);
    }

    pub(super) fn get_note_path(&self, id: i64) -> Option<PathBuf> {
        self.note_index.read().unwrap().get(&id).cloned()
    }

    pub(super) fn index_todo(&self, id: i64, path: PathBuf) {
        self.todo_index.write().unwrap().insert(id, path);
    }

    pub(super) fn unindex_todo(&self, id: i64) {
        self.todo_index.write().unwrap().remove(&id);
    }

    pub(super) fn get_todo_path(&self, id: i64) -> Option<PathBuf> {
        self.todo_index.read().unwrap().get(&id).cloned()
    }

    pub(super) fn index_template(&self, id: i64, path: PathBuf) {
        self.template_index.write().unwrap().insert(id, path);
    }

    pub(super) fn unindex_template(&self, id: i64) {
        self.template_index.write().unwrap().remove(&id);
    }

    pub(super) fn get_template_path(&self, id: i64) -> Option<PathBuf> {
        self.template_index.read().unwrap().get(&id).cloned()
    }

    // ========= 重建索引 =========

    /// 重建所有索引（初始化时调用）
    pub(super) fn rebuild_indexes(&self) {
        // 笔记本
        let notebooks = self.load_notebooks_sync();
        {
            let mut idx = self.notebook_index.write().unwrap();
            idx.clear();
            for (id, meta) in notebooks {
                idx.insert(id, meta);
            }
        }

        // 待办清单
        let todo_lists = self.load_todo_lists_sync();
        {
            let mut idx = self.todo_list_index.write().unwrap();
            idx.clear();
            for (id, meta) in todo_lists {
                idx.insert(id, meta);
            }
        }

        // 标签
        let tags = self.load_tags_sync();
        {
            let mut t = self.tags.write().unwrap();
            *t = tags;
        }

        // 笔记索引
        let note_index = self.scan_note_index();
        {
            let mut idx = self.note_index.write().unwrap();
            idx.clear();
            idx.extend(note_index);
        }

        // 待办索引
        let todo_index = self.scan_todo_index();
        {
            let mut idx = self.todo_index.write().unwrap();
            idx.clear();
            idx.extend(todo_index);
        }

        // 模板索引
        let template_index = self.scan_template_index();
        {
            let mut idx = self.template_index.write().unwrap();
            idx.clear();
            idx.extend(template_index);
        }

        // 更新 ID 计数器
        let max_id = {
            let notes = self.note_index.read().unwrap();
            let todos = self.todo_index.read().unwrap();
            let templates = self.template_index.read().unwrap();
            let notebooks = self.notebook_index.read().unwrap();
            let todo_lists = self.todo_list_index.read().unwrap();
            let tags = self.tags.read().unwrap();

            let mut max_id = 0i64;
            for &id in notes.keys() {
                max_id = max_id.max(id);
            }
            for &id in todos.keys() {
                max_id = max_id.max(id);
            }
            for &id in templates.keys() {
                max_id = max_id.max(id);
            }
            for &id in notebooks.keys() {
                max_id = max_id.max(id);
            }
            for &id in todo_lists.keys() {
                max_id = max_id.max(id);
            }
            for tag in tags.iter() {
                max_id = max_id.max(tag.id);
            }
            max_id
        };
        {
            let mut counter = self.next_id.write().unwrap();
            *counter = max_id;
        }

        // 链接 ID 计数器
        let max_link_id = self.compute_max_link_id();
        {
            let mut counter = self.next_link_id.write().unwrap();
            *counter = max_link_id;
        }

        // 附件 ID 计数器
        let max_attachment_id = self.compute_max_attachment_id();
        {
            let mut counter = self.next_attachment_id.write().unwrap();
            *counter = max_attachment_id;
        }
    }

    /// 扫描笔记索引
    pub(super) fn scan_note_index(&self) -> HashMap<i64, PathBuf> {
        let mut index = HashMap::new();
        let notes_dir = self.notes_dir();
        Self::scan_md_files(&notes_dir, &mut index);
        index
    }

    /// 扫描待办索引
    pub(super) fn scan_todo_index(&self) -> HashMap<i64, PathBuf> {
        let mut index = HashMap::new();
        let todos_dir = self.todos_dir();
        Self::scan_md_files(&todos_dir, &mut index);
        index
    }

    /// 扫描模板索引
    pub(super) fn scan_template_index(&self) -> HashMap<i64, PathBuf> {
        let mut index = HashMap::new();
        let templates_dir = self.templates_dir();
        // 模板直接在该目录下
        if let Ok(entries) = std::fs::read_dir(&templates_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "md").unwrap_or(false)
                    && let Ok(content) = std::fs::read_to_string(&path)
                {
                    let (yaml, _) = Self::split_frontmatter(&content);
                    if let Some(y) = yaml
                        && let Ok(fm) = yaml_serde::from_str::<TemplateFrontmatter>(&y)
                    {
                        index.insert(fm.id, path);
                    }
                }
            }
        }
        index
    }

    /// 递归扫描 .md 文件，解析 frontmatter 中的 id 构建索引
    pub(super) fn scan_md_files(dir: &Path, index: &mut HashMap<i64, PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                Self::scan_md_files(&path, index);
            } else if path.extension().map(|e| e == "md").unwrap_or(false)
                && let Ok(content) = std::fs::read_to_string(&path)
            {
                let (yaml, _) = Self::split_frontmatter(&content);
                if let Some(y) = yaml {
                    // 尝试解析为 NoteFrontmatter
                    if let Ok(fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
                        && fm.id > 0
                    {
                        index.insert(fm.id, path);
                    }
                }
            }
        }
    }

    // ========= 笔记本/清单加载 =========

    /// 同步加载所有笔记本
    pub(super) fn load_notebooks_sync(&self) -> HashMap<i64, NotebookMeta> {
        let mut result = HashMap::new();
        let notes_dir = self.notes_dir();

        let Ok(entries) = std::fs::read_dir(&notes_dir) else {
            return result;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let dir_name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            // 跳过特殊目录
            if dir_name == "_trash" {
                continue;
            }

            let meta_path = path.join(".notebook.yml");
            if meta_path.exists() {
                if let Ok(content) = std::fs::read_to_string(&meta_path)
                    && let Ok(mut meta) = yaml_serde::from_str::<NotebookMeta>(&content)
                {
                    if meta.dir_name.is_empty() {
                        meta.dir_name = dir_name;
                    }
                    result.insert(meta.id, meta);
                }
            } else if dir_name != "_unlisted" {
                // 无元数据文件的目录，自动创建
                let id = self.gen_id();
                let now = Utc::now().naive_local();
                let meta = NotebookMeta {
                    id,
                    parent_id: 0,
                    name: dir_name.clone(),
                    description: String::new(),
                    icon: String::new(),
                    cls: String::new(),
                    sort_order: 0,
                    mcp_access: 0,
                    create_time: Some(Self::dt_to_string(&now)),
                    update_time: Some(Self::dt_to_string(&now)),
                    dir_name: dir_name.clone(),
                };
                let yaml = yaml_serde::to_string(&meta).unwrap_or_default();
                let _ = std::fs::write(&meta_path, yaml);
                result.insert(id, meta);
            }
        }

        result
    }

    /// 同步加载所有待办清单
    pub(super) fn load_todo_lists_sync(&self) -> HashMap<i64, TodoListMeta> {
        let mut result = HashMap::new();
        let todos_dir = self.todos_dir();

        let Ok(entries) = std::fs::read_dir(&todos_dir) else {
            return result;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let dir_name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            if dir_name == "_trash" || dir_name == "_unlisted" {
                continue;
            }

            let meta_path = path.join(".todo-list.yml");
            if meta_path.exists() {
                if let Ok(content) = std::fs::read_to_string(&meta_path)
                    && let Ok(mut meta) = yaml_serde::from_str::<TodoListMeta>(&content)
                {
                    if meta.dir_name.is_empty() {
                        meta.dir_name = dir_name;
                    }
                    result.insert(meta.id, meta);
                }
            } else {
                // 自动创建
                let id = self.gen_id();
                let now = Utc::now().naive_local();
                let meta = TodoListMeta {
                    id,
                    name: dir_name.clone(),
                    icon: String::new(),
                    color: String::new(),
                    sort_order: 0,
                    mcp_access: 0,
                    create_time: Some(Self::dt_to_string(&now)),
                    update_time: Some(Self::dt_to_string(&now)),
                    dir_name: dir_name.clone(),
                };
                let yaml = yaml_serde::to_string(&meta).unwrap_or_default();
                let _ = std::fs::write(&meta_path, yaml);
                result.insert(id, meta);
            }
        }

        result
    }

    // ========= 标签加载/保存 =========

    /// 同步加载标签
    pub(super) fn load_tags_sync(&self) -> Vec<TagEntry> {
        let path = self.tags_file_path();
        if !path.exists() {
            return Vec::new();
        }
        if let Ok(content) = std::fs::read_to_string(&path)
            && let Ok(tags_file) = yaml_serde::from_str::<TagsFile>(&content)
        {
            return tags_file.tags;
        }
        Vec::new()
    }

    /// 同步保存标签
    pub(super) fn save_tags_sync(&self, tags: &[TagEntry]) {
        let tags_file = TagsFile {
            tags: tags.to_vec(),
        };
        let yaml = yaml_serde::to_string(&tags_file).unwrap_or_default();
        let _ = std::fs::write(self.tags_file_path(), yaml);
    }

    // ========= 辅助：计算最大 ID =========

    /// 计算最大链接 ID
    pub(super) fn compute_max_link_id(&self) -> i64 {
        let note_index = self.note_index.read().unwrap();
        let mut max_id = 0i64;
        for path in note_index.values() {
            if let Ok(content) = std::fs::read_to_string(path) {
                let (yaml, _) = Self::split_frontmatter(&content);
                if let Some(y) = yaml
                    && let Ok(fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
                {
                    for link in &fm.links {
                        max_id = max_id.max(link.id);
                    }
                }
            }
        }
        max_id
    }

    /// 计算最大附件 ID
    pub(super) fn compute_max_attachment_id(&self) -> i64 {
        let note_index = self.note_index.read().unwrap();
        let mut max_id = 0i64;
        for path in note_index.values() {
            if let Ok(content) = std::fs::read_to_string(path) {
                let (yaml, _) = Self::split_frontmatter(&content);
                if let Some(y) = yaml
                    && let Ok(fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
                {
                    for att in &fm.attachments {
                        max_id = max_id.max(att.id);
                    }
                }
            }
        }
        max_id
    }

    // ========= 笔记本/清单名称查找 =========

    /// 根据 notebook_id 获取笔记本名称
    pub(super) fn get_notebook_name(&self, notebook_id: i64) -> String {
        if notebook_id == 0 {
            return String::new();
        }
        let idx = self.notebook_index.read().unwrap();
        idx.get(&notebook_id)
            .map(|m| m.name.clone())
            .unwrap_or_default()
    }

    /// 根据 list_id 获取清单名称
    pub(super) fn get_todo_list_name(&self, list_id: Option<i64>) -> String {
        match list_id {
            Some(id) => {
                let idx = self.todo_list_index.read().unwrap();
                idx.get(&id).map(|m| m.name.clone()).unwrap_or_default()
            }
            None => String::new(),
        }
    }

    // ========= 加载所有数据 =========

    /// 加载所有笔记
    pub(super) async fn load_all_notes(&self) -> Result<Vec<Note>, AppError> {
        let paths: Vec<PathBuf> = {
            let idx = self.note_index.read().unwrap();
            idx.values().cloned().collect()
        };

        let mut notes = Vec::with_capacity(paths.len());
        for path in paths {
            match self.read_note_file(&path).await {
                Ok(note) => notes.push(note),
                Err(e) => tracing::warn!("加载笔记失败 {:?}: {}", path, e),
            }
        }
        Ok(notes)
    }

    /// 加载所有待办
    pub(super) async fn load_all_todos(&self) -> Result<Vec<Todo>, AppError> {
        let paths: Vec<PathBuf> = {
            let idx = self.todo_index.read().unwrap();
            idx.values().cloned().collect()
        };

        let mut todos = Vec::with_capacity(paths.len());
        for path in paths {
            match self.read_todo_file(&path).await {
                Ok(todo) => todos.push(todo),
                Err(e) => tracing::warn!("加载待办失败 {:?}: {}", path, e),
            }
        }
        Ok(todos)
    }

    /// 加载所有模板
    pub(super) async fn load_all_templates(&self) -> Result<Vec<NoteTemplate>, AppError> {
        let paths: Vec<PathBuf> = {
            let idx = self.template_index.read().unwrap();
            idx.values().cloned().collect()
        };

        let mut templates = Vec::with_capacity(paths.len());
        for path in paths {
            match self.read_template_file(&path).await {
                Ok(template) => templates.push(template),
                Err(e) => tracing::warn!("加载模板失败 {:?}: {}", path, e),
            }
        }
        Ok(templates)
    }

    // ========= 标签辅助 =========

    /// 从标签名称列表构建 Tag 对象列表
    pub(super) fn tags_from_names(&self, names: &[String]) -> Vec<Tag> {
        let tags = self.tags.read().unwrap();
        names
            .iter()
            .map(|name| {
                tags.iter()
                    .find(|t| &t.name == name)
                    .map(|t| self.tag_entry_to_tag(t))
                    .unwrap_or(Tag {
                        name: name.clone(),
                        ..Default::default()
                    })
            })
            .collect()
    }

    /// TagEntry → Tag
    pub(super) fn tag_entry_to_tag(&self, entry: &TagEntry) -> Tag {
        Tag {
            id: entry.id,
            name: entry.name.clone(),
            icon: entry.icon.clone(),
            cls: entry.cls.clone(),
            sort_order: entry.sort_order,
            mcp_access: entry.mcp_access,
            create_time: Self::string_to_opt_dt(&entry.create_time),
            update_time: Self::string_to_opt_dt(&entry.update_time),
        }
    }

    // ========= 日期辅助 =========

    /// 判断给定日期时间是否为今天
    pub(super) fn is_today(dt: &NaiveDateTime) -> bool {
        let today = Local::now().date_naive();
        let dt_date = dt.date();
        today == dt_date
    }

    /// 判断给定日期时间是否已过期（早于今天）
    pub(super) fn is_overdue(dt: &NaiveDateTime) -> bool {
        let today = Local::now().date_naive();
        dt.date() < today
    }

    // ========= 附件辅助 =========

    /// 计算文件扩展名
    pub(super) fn ext_from_mime(mime_type: &str, file_name: &str) -> String {
        // 优先从文件名提取
        if let Some(ext) = Path::new(file_name).extension() {
            return ext.to_string_lossy().to_string();
        }
        // 从 MIME 类型推断
        match mime_type {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/gif" => "gif",
            "image/webp" => "webp",
            "image/svg+xml" => "svg",
            "application/pdf" => "pdf",
            "text/plain" => "txt",
            "text/markdown" => "md",
            "application/zip" => "zip",
            "application/x-tar" => "tar",
            "application/gzip" => "gz",
            _ => "bin",
        }
        .to_string()
    }

    /// 扫描所有笔记的附件记录
    pub(super) async fn scan_all_attachments(&self) -> Result<Vec<AttachmentEntry>, AppError> {
        let paths: Vec<PathBuf> = {
            let idx = self.note_index.read().unwrap();
            idx.values().cloned().collect()
        };

        let mut all = Vec::new();
        for path in &paths {
            let content = match tokio::fs::read_to_string(path).await {
                Ok(c) => c,
                Err(_) => continue,
            };
            let (yaml, _) = Self::split_frontmatter(&content);
            if let Some(y) = yaml
                && let Ok(fm) = yaml_serde::from_str::<NoteFrontmatter>(&y)
            {
                all.extend(fm.attachments);
            }
        }
        Ok(all)
    }
}
