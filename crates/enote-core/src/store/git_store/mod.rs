//! Git 仓库后端实现
//!
//! 基于 Git 仓库的 [`NoteStore`] / [`TodoStore`] 实现，
//! 使用 YAML frontmatter + Markdown body 格式存储笔记和待办。
//! 每次写操作后自动 `git add` + `git commit`。
//!
//! # 文件格式
//! ```text
//! ---
//! id: 1700000000000
//! uuid: "f4a3b2c1-..."
//! title: "笔记标题"
//! ---
//! 笔记正文...
//! ```
//!
//! # 目录结构
//! ```text
//! 仓库根/
//! ├── notes/           # 笔记按笔记本分目录
//! │   ├── {notebook}/
//! │   │   ├── {uuid}.md
//! │   │   └── .notebook.yml
//! │   ├── _unlisted/    # 无笔记本的笔记
//! │   └── _trash/       # 软删除的笔记
//! ├── todos/           # 待办按清单分目录
//! │   ├── {list}/
//! │   │   ├── {uuid}.md
//! │   │   └── .todo-list.yml
//! │   ├── _unlisted/
//! │   └── _trash/
//! ├── templates/       # 模板
//! │   └── {uuid}.md
//! ├── attachments/     # 附件（sha256 去重）
//! │   └── {sha256}.ext
//! └── tags.yml         # 标签元数据索引
//! ```
//!
//! # 模块划分
//! - [`frontmatter`]：frontmatter 数据结构、加解密与文件读写
//! - [`index`]：索引重建、元数据与标签加载
//! - [`note_store`] / [`todo_store`]：两个存储 trait 的后端实现

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, RwLock as StdRwLock};
use std::time::Duration;

use chrono::{Local, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::AppError;
use crate::model::*;
use crate::service::crypto;
use crate::store::git_remote::{self, EventSink, GitRemoteConfig};

use super::{NoteStore, TodoStore};
use frontmatter::*;

/// 去抖推送线程的等待时长（窗口内的多次提交合并为一次推送）
const PUSH_DEBOUNCE_SECS: u64 = 2;

/// 推送线程共享状态
struct PushState {
    /// 本地已有待推送提交
    dirty: bool,
    /// Store 已释放，线程应退出
    shutdown: bool,
}

/// Git 仓库后端
pub struct GitStore {
    /// 仓库根路径
    repo_path: PathBuf,
    /// 内容加密密钥
    enc_key: Option<String>,
    /// 笔记索引：id -> 文件路径
    note_index: StdRwLock<HashMap<i64, PathBuf>>,
    /// 待办索引：id -> 文件路径
    todo_index: StdRwLock<HashMap<i64, PathBuf>>,
    /// 模板索引：id -> 文件路径
    template_index: StdRwLock<HashMap<i64, PathBuf>>,
    /// 笔记本索引：id -> 元数据
    notebook_index: StdRwLock<HashMap<i64, NotebookMeta>>,
    /// 待办清单索引：id -> 元数据
    todo_list_index: StdRwLock<HashMap<i64, TodoListMeta>>,
    /// 标签列表
    tags: StdRwLock<Vec<TagEntry>>,
    /// ID 计数器（确保唯一）
    next_id: StdRwLock<i64>,
    /// 链接 ID 计数器
    next_link_id: StdRwLock<i64>,
    /// 附件 ID 计数器
    next_attachment_id: StdRwLock<i64>,
    /// 远程仓库配置（None 或 url 为空表示纯本地模式）
    remote: Option<GitRemoteConfig>,
    /// 事件发送器，用于向前端推送同步结果事件
    event_sink: Option<Arc<dyn EventSink>>,
    /// 去抖推送线程的共享状态（仅远程模式下存在）
    push_channel: Option<Arc<(Mutex<PushState>, Condvar)>>,
}

/// 后台去抖推送线程：被唤醒后等待一个去抖窗口，合并窗口内的多次提交
fn push_loop(
    repo_path: PathBuf,
    remote: GitRemoteConfig,
    event_sink: Option<Arc<dyn EventSink>>,
    channel: Arc<(Mutex<PushState>, Condvar)>,
) {
    let (lock, cvar) = &*channel;
    loop {
        let mut state = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // 等待脏标记或超时唤醒
        let (guard, _) = cvar
            .wait_timeout(state, Duration::from_secs(PUSH_DEBOUNCE_SECS))
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state = guard;
        if state.shutdown {
            return;
        }
        if !state.dirty {
            continue;
        }
        state.dirty = false;
        drop(state);

        // 实际同步在锁外执行（sync_after_commit 内部自行获取 git 操作锁）
        git_remote::sync_after_commit(&repo_path, &remote, event_sink.as_deref());
    }
}

impl GitStore {
    /// 创建 GitStore，初始化仓库并构建索引
    pub fn new(repo_path: PathBuf, enc_key: Option<String>) -> Self {
        let store = Self {
            repo_path: repo_path.clone(),
            enc_key,
            note_index: StdRwLock::new(HashMap::new()),
            todo_index: StdRwLock::new(HashMap::new()),
            template_index: StdRwLock::new(HashMap::new()),
            notebook_index: StdRwLock::new(HashMap::new()),
            todo_list_index: StdRwLock::new(HashMap::new()),
            tags: StdRwLock::new(Vec::new()),
            next_id: StdRwLock::new(0),
            next_link_id: StdRwLock::new(0),
            next_attachment_id: StdRwLock::new(0),
            remote: None,
            event_sink: None,
            push_channel: None,
        };

        // 创建目录结构
        store.ensure_directories();

        // 初始化 git 仓库
        store.git_init();

        // 构建索引
        store.rebuild_indexes();

        store
    }

    /// 注入远程仓库配置并启动后台去抖推送线程（builder 模式）。
    ///
    /// `remote.url` 为空时等价于纯本地模式，不启动线程。
    pub fn with_remote(
        mut self,
        remote: Option<GitRemoteConfig>,
        event_sink: Option<Arc<dyn EventSink>>,
    ) -> Self {
        self.event_sink = event_sink.clone();
        if let Some(config) = remote.filter(|c| !c.url.is_empty()) {
            let channel = Arc::new((
                Mutex::new(PushState {
                    dirty: false,
                    shutdown: false,
                }),
                Condvar::new(),
            ));
            let thread_channel = channel.clone();
            let repo_path = self.repo_path.clone();
            let thread_sink = event_sink;
            let thread_config = config.clone();
            std::thread::Builder::new()
                .name("git-push".to_string())
                .spawn(move || push_loop(repo_path, thread_config, thread_sink, thread_channel))
                .ok();
            self.remote = Some(config);
            self.push_channel = Some(channel);
        }
        self
    }

    // ========= 目录与路径 =========

    /// 确保目录结构存在
    fn ensure_directories(&self) {
        let dirs = [
            self.repo_path.join("notes"),
            self.repo_path.join("notes").join("_unlisted"),
            self.repo_path.join("notes").join("_trash"),
            self.repo_path.join("todos"),
            self.repo_path.join("todos").join("_unlisted"),
            self.repo_path.join("todos").join("_trash"),
            self.repo_path.join("templates"),
            self.repo_path.join("attachments"),
        ];
        for dir in &dirs {
            let _ = std::fs::create_dir_all(dir);
        }
    }

    /// notes 目录
    fn notes_dir(&self) -> PathBuf {
        self.repo_path.join("notes")
    }

    /// todos 目录
    fn todos_dir(&self) -> PathBuf {
        self.repo_path.join("todos")
    }

    /// templates 目录
    fn templates_dir(&self) -> PathBuf {
        self.repo_path.join("templates")
    }

    /// attachments 目录
    fn attachments_dir(&self) -> PathBuf {
        self.repo_path.join("attachments")
    }

    /// tags.yml 路径
    fn tags_file_path(&self) -> PathBuf {
        self.repo_path.join("tags.yml")
    }

    /// 笔记本目录名（用于文件系统安全）
    fn safe_dir_name(name: &str) -> String {
        if name.is_empty() {
            return "_unlisted".to_string();
        }
        // 替换文件系统不安全字符
        name.chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                _ => c,
            })
            .collect()
    }

    /// 笔记文件路径
    fn note_file_path(&self, uuid: &str, notebook_name: &str, deleted: bool) -> PathBuf {
        if deleted {
            self.notes_dir().join("_trash").join(format!("{}.md", uuid))
        } else {
            let dir_name = Self::safe_dir_name(notebook_name);
            self.notes_dir()
                .join(&dir_name)
                .join(format!("{}.md", uuid))
        }
    }

    /// 待办文件路径
    fn todo_file_path(&self, uuid: &str, list_name: &str, deleted: bool) -> PathBuf {
        if deleted {
            self.todos_dir().join("_trash").join(format!("{}.md", uuid))
        } else {
            let dir_name = if list_name.is_empty() {
                "_unlisted".to_string()
            } else {
                Self::safe_dir_name(list_name)
            };
            self.todos_dir()
                .join(&dir_name)
                .join(format!("{}.md", uuid))
        }
    }

    /// 模板文件路径
    fn template_file_path(&self, uuid: &str) -> PathBuf {
        self.templates_dir().join(format!("{}.md", uuid))
    }

    // ========= Git 操作 =========

    /// 初始化 git 仓库（失败静默忽略）
    fn git_init(&self) {
        let _ = super::git_sync::init_repo(&self.repo_path);
    }

    /// git add + commit（失败静默忽略；远程模式下提交成功后调度去抖推送）
    fn git_commit(&self, message: &str) {
        let remote_active = self.remote.as_ref().is_some_and(|r| !r.url.is_empty());
        // 远程模式下本地提交与网络同步共用 git 操作锁，避免 index.lock 竞争
        let _guard = if remote_active {
            Some(git_remote::lock_git_ops())
        } else {
            None
        };
        if super::git_sync::commit_all(&self.repo_path, message).is_ok() && remote_active {
            drop(_guard);
            self.schedule_push();
        }
    }

    /// 标记存在待推送提交并唤醒后台去抖线程
    fn schedule_push(&self) {
        if let Some(channel) = &self.push_channel
            && let Ok(mut state) = channel.0.lock()
        {
            state.dirty = true;
            channel.1.notify_one();
        }
    }

    // ========= ID 生成 =========

    /// 生成唯一 i64 ID
    fn gen_id(&self) -> i64 {
        let mut counter = self.next_id.write().unwrap();
        let now = Utc::now().timestamp_micros();
        let id = if *counter >= now { *counter + 1 } else { now };
        *counter = id;
        id
    }

    /// 生成 UUID 字符串
    fn gen_uuid() -> String {
        Uuid::new_v4().to_string()
    }
}

impl Drop for GitStore {
    fn drop(&mut self) {
        if let Some(channel) = &self.push_channel
            && let Ok(mut state) = channel.0.lock()
        {
            state.shutdown = true;
            channel.1.notify_one();
        }
    }
}

mod frontmatter;
mod index;
mod note_store;
mod todo_store;

#[cfg(test)]
mod tests;
