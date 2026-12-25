use super::*;

// ======== 测试辅助 ========

/// 为每个测试创建独立的临时仓库目录
fn temp_repo(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "enote-git-store-test-{}-{}-{n}",
        std::process::id(),
        name
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// 构造测试用搜索条件（使用较大的页大小以覆盖全部测试数据）
fn search_param() -> NoteSearchPageParam {
    NoteSearchPageParam {
        page_param: PageParam {
            page_index: 1,
            page_size: 100,
        },
        ..Default::default()
    }
}

/// 递归收集目录下所有 .md 文件
fn collect_md_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_md_files(&p, out);
            } else if p.extension().map(|x| x == "md").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

async fn make_notebook(store: &GitStore, name: &str) -> Notebook {
    store
        .create_notebook(&Notebook {
            name: name.to_string(),
            ..Default::default()
        })
        .await
        .unwrap()
        .unwrap()
}

async fn make_note(store: &GitStore, nb_id: i64, title: &str, content: &str) -> Note {
    store
        .create_note(&Note {
            notebook_id: nb_id,
            title: title.to_string(),
            content: content.to_string(),
            content_type: 1,
            ..Default::default()
        })
        .await
        .unwrap()
        .unwrap()
}

async fn make_todo(store: &GitStore, title: &str) -> Todo {
    store
        .create_todo(&Todo {
            title: title.to_string(),
            ..Default::default()
        })
        .await
        .unwrap()
}

// ======== 初始化 ========

#[tokio::test]
async fn init_creates_directory_structure() {
    let dir = temp_repo("init");
    let _store = GitStore::new(dir.clone(), None);

    for sub in [
        "notes",
        "notes/_unlisted",
        "notes/_trash",
        "todos",
        "todos/_unlisted",
        "todos/_trash",
        "templates",
        "attachments",
    ] {
        assert!(dir.join(sub).is_dir(), "missing dir: {sub}");
    }
    assert!(dir.join(".git").is_dir(), "git repo should be initialized");
    cleanup(&dir);
}

#[tokio::test]
async fn git_commits_are_created() {
    let dir = temp_repo("git-commit");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "G").await;
    make_note(&store, nb.id, "git", "body").await;
    drop(store);

    // git 不可用时跳过（git 操作在实现中静默失败，不影响功能）
    let out = match std::process::Command::new("git")
        .args(["rev-list", "--count", "HEAD"])
        .current_dir(&dir)
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            cleanup(&dir);
            return;
        }
    };
    let count = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .unwrap();
    assert!(count >= 2, "expect at least 2 commits, got {count}");
    cleanup(&dir);
}

#[tokio::test]
async fn index_rebuild_persists_across_reopen() {
    let dir = temp_repo("persist");
    {
        let store = GitStore::new(dir.clone(), None);
        let nb = make_notebook(&store, "持久").await;
        make_note(&store, nb.id, "持久笔记", "data").await;
        make_todo(&store, "持久待办").await;
        store
            .create_tag(&Tag {
                name: "tag1".to_string(),
                ..Default::default()
            })
            .await
            .unwrap();
        store
            .create_template(&NoteTemplate {
                name: "tpl".to_string(),
                content: "c".to_string(),
                ..Default::default()
            })
            .await
            .unwrap();
    }

    // 重新打开后索引重建，数据仍可读
    let store = GitStore::new(dir.clone(), None);
    assert_eq!(store.find_all_notebooks().await.unwrap().len(), 1);
    assert_eq!(
        store
            .search_page_notes(&search_param())
            .await
            .unwrap()
            .total,
        1
    );
    assert_eq!(
        store
            .search_todos(&TodoSearchParam::default())
            .await
            .unwrap()
            .len(),
        1
    );
    assert_eq!(store.find_all_tags().await.unwrap().len(), 1);
    assert_eq!(store.find_all_templates().await.unwrap().len(), 1);
    cleanup(&dir);
}

// ======== 笔记本 ========

#[tokio::test]
async fn notebook_crud_and_rename() {
    let dir = temp_repo("notebook");
    let store = GitStore::new(dir.clone(), None);

    let nb = make_notebook(&store, "工作").await;
    assert!(nb.id > 0);

    let all = store.find_all_notebooks().await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name, "工作");

    // 重命名
    store
        .update_notebook(&Notebook {
            id: nb.id,
            name: "工作台".to_string(),
            ..Default::default()
        })
        .await
        .unwrap();
    let all = store.find_all_notebooks().await.unwrap();
    assert_eq!(all[0].name, "工作台");

    // 删除
    store.delete_notebook_by_id(nb.id).await.unwrap();
    assert!(store.find_all_notebooks().await.unwrap().is_empty());
    cleanup(&dir);
}

// ======== 笔记 ========

#[tokio::test]
async fn note_crud_roundtrip() {
    let dir = temp_repo("note");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "笔记").await;

    let note = make_note(&store, nb.id, "Hello", "# 正文\n内容").await;
    assert!(note.id > 0);
    assert!(note.uuid.is_some());
    assert!(note.create_time.is_some());
    assert_eq!(note.notebook_name, "笔记");

    let page = store.search_page_notes(&search_param()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].id, note.id);
    assert_eq!(page.data[0].title, "Hello");
    assert_eq!(page.data[0].content, "# 正文\n内容");

    // 富文本（HTML）内容原样保存
    let html = make_note(&store, nb.id, "HTML", "<p>富文本 <b>加粗</b></p>").await;
    assert_eq!(html.content_type, 1);
    let page = store.search_page_notes(&search_param()).await.unwrap();
    let loaded = page.data.iter().find(|n| n.id == html.id).unwrap();
    assert_eq!(loaded.content, "<p>富文本 <b>加粗</b></p>");

    // 更新
    let mut updated = note.clone();
    updated.title = "Hello2".to_string();
    updated.content = "new body".to_string();
    store.update_note(&updated).await.unwrap();
    let page = store.search_page_notes(&search_param()).await.unwrap();
    let loaded = page.data.iter().find(|n| n.id == note.id).unwrap();
    assert_eq!(loaded.title, "Hello2");
    assert_eq!(loaded.content, "new body");
    cleanup(&dir);
}

#[tokio::test]
async fn note_file_format_uses_frontmatter() {
    let dir = temp_repo("format");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "默认").await;
    let note = make_note(&store, nb.id, "格式", "body").await;

    let mut files = Vec::new();
    collect_md_files(&dir.join("notes"), &mut files);
    assert_eq!(files.len(), 1);

    let raw = std::fs::read_to_string(&files[0]).unwrap();
    assert!(raw.starts_with("---\n"), "file should use YAML frontmatter");
    assert!(
        raw.contains(note.uuid.as_deref().unwrap()),
        "frontmatter should contain uuid"
    );
    assert!(raw.contains("title:"));
    assert!(raw.trim_end().ends_with("body"), "body should be preserved");
    cleanup(&dir);
}

#[tokio::test]
async fn note_search_keyword_filter_pagination() {
    let dir = temp_repo("search");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "全部").await;
    make_note(&store, nb.id, "Rust 入门", "学习 rust").await;
    make_note(&store, nb.id, "Java 指南", "学习 java").await;
    make_note(&store, nb.id, "随想", "今天天气不错").await;

    // 关键词匹配标题（大小写不敏感）
    let param = NoteSearchPageParam {
        keyword: "rust".to_string(),
        ..search_param()
    };
    let page = store.search_page_notes(&param).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].title, "Rust 入门");

    // 关键词匹配内容
    let param = NoteSearchPageParam {
        keyword: "JAVA".to_string(),
        ..search_param()
    };
    assert_eq!(store.search_page_notes(&param).await.unwrap().total, 1);

    // 按笔记本过滤
    let nb2 = make_notebook(&store, "其他").await;
    make_note(&store, nb2.id, "别的", "x").await;
    let param = NoteSearchPageParam {
        notebook_id: nb2.id,
        ..search_param()
    };
    let page = store.search_page_notes(&param).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].notebook_id, nb2.id);

    // 分页
    let param = NoteSearchPageParam {
        page_param: PageParam {
            page_index: 1,
            page_size: 2,
        },
        ..Default::default()
    };
    let page = store.search_page_notes(&param).await.unwrap();
    assert_eq!(page.total, 4);
    assert_eq!(page.data.len(), 2);
    cleanup(&dir);
}

#[tokio::test]
async fn note_trash_flow() {
    let dir = temp_repo("trash");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "工作").await;
    let n1 = make_note(&store, nb.id, "A", "a").await;
    let n2 = make_note(&store, nb.id, "B", "b").await;

    // 软删除后不在列表中
    store.delete_note_by_id(n1.id).await.unwrap();
    let page = store.search_page_notes(&search_param()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].title, "B");

    // 回收站可见
    let trash = store
        .find_deleted_notes(&PageParam {
            page_index: 1,
            page_size: 100,
        })
        .await
        .unwrap();
    assert_eq!(trash.total, 1);
    assert!(trash.data[0].deleted_at.is_some());

    // 恢复
    store.restore_note(n1.id).await.unwrap();
    assert_eq!(
        store
            .search_page_notes(&search_param())
            .await
            .unwrap()
            .total,
        2
    );

    // 彻底删除
    store.delete_note_by_id(n1.id).await.unwrap();
    store.permanent_delete_note(n1.id).await.unwrap();
    assert_eq!(
        store
            .find_deleted_notes(&PageParam {
                page_index: 1,
                page_size: 100,
            })
            .await
            .unwrap()
            .total,
        0
    );

    // 清空回收站
    store.delete_note_by_id(n2.id).await.unwrap();
    store.empty_trash().await.unwrap();
    assert_eq!(
        store
            .find_deleted_notes(&PageParam {
                page_index: 1,
                page_size: 100,
            })
            .await
            .unwrap()
            .total,
        0
    );
    cleanup(&dir);
}

#[tokio::test]
async fn note_toggle_pin_star_and_stats() {
    let dir = temp_repo("toggle");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "T").await;
    let n1 = make_note(&store, nb.id, "1", "a").await;
    let n2 = make_note(&store, nb.id, "2", "b").await;
    make_note(&store, nb.id, "3", "c").await;

    let starred = store.toggle_note_star(n1.id).await.unwrap().unwrap();
    assert_eq!(starred.is_starred, 1);
    let pinned = store.toggle_note_pin(n2.id).await.unwrap().unwrap();
    assert_eq!(pinned.is_pinned, 1);

    // 再 toggle 回来
    let unstarred = store.toggle_note_star(n1.id).await.unwrap().unwrap();
    assert_eq!(unstarred.is_starred, 0);

    // 统计
    let stats = store
        .note_stats(&NoteSearchPageParam::default())
        .await
        .unwrap();
    assert_eq!(stats.total, 3);
    assert_eq!(stats.notebook_counts.get(&nb.id), Some(&3));
    cleanup(&dir);
}

#[tokio::test]
async fn note_batch_move_and_delete() {
    let dir = temp_repo("batch");
    let store = GitStore::new(dir.clone(), None);
    let nb1 = make_notebook(&store, "甲").await;
    let nb2 = make_notebook(&store, "乙").await;
    let n1 = make_note(&store, nb1.id, "1", "x").await;
    let n2 = make_note(&store, nb1.id, "2", "y").await;
    let n3 = make_note(&store, nb1.id, "3", "z").await;

    store
        .batch_move_notes(&[n1.id, n2.id], nb2.id)
        .await
        .unwrap();
    let param = NoteSearchPageParam {
        notebook_id: nb2.id,
        ..search_param()
    };
    assert_eq!(store.search_page_notes(&param).await.unwrap().total, 2);

    store.batch_delete_notes(&[n1.id, n3.id]).await.unwrap();
    let page = store.search_page_notes(&search_param()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].id, n2.id);
    cleanup(&dir);
}

// ======== 标签 ========

#[tokio::test]
async fn tag_crud_and_note_tag_roundtrip() {
    let dir = temp_repo("tag");
    let store = GitStore::new(dir.clone(), None);

    let tag = store
        .create_tag(&Tag {
            name: "rust".to_string(),
            ..Default::default()
        })
        .await
        .unwrap()
        .unwrap();
    assert!(tag.id > 0);
    assert_eq!(store.find_all_tags().await.unwrap().len(), 1);

    // 笔记带标签 → 往返保留
    let nb = make_notebook(&store, "N").await;
    let mut note = Note {
        notebook_id: nb.id,
        title: "t".to_string(),
        content: "c".to_string(),
        content_type: 1,
        ..Default::default()
    };
    note.tags.push(Tag {
        id: tag.id,
        name: "rust".to_string(),
        ..Default::default()
    });
    store.create_note(&note).await.unwrap();

    let page = store.search_page_notes(&search_param()).await.unwrap();
    assert_eq!(page.data[0].tags.len(), 1);
    assert_eq!(page.data[0].tags[0].name, "rust");

    // 按标签过滤
    let param = NoteSearchPageParam {
        tag_id: tag.id,
        ..search_param()
    };
    assert_eq!(store.search_page_notes(&param).await.unwrap().total, 1);

    // 删除标签（同时从笔记中移除）
    store.delete_tag_by_id(tag.id).await.unwrap();
    assert!(store.find_all_tags().await.unwrap().is_empty());
    let page = store.search_page_notes(&search_param()).await.unwrap();
    assert!(page.data[0].tags.is_empty());
    cleanup(&dir);
}

// ======== 模板 ========

#[tokio::test]
async fn template_crud() {
    let dir = temp_repo("template");
    let store = GitStore::new(dir.clone(), None);

    let t = store
        .create_template(&NoteTemplate {
            name: "日记模板".to_string(),
            content: "# 日记\n".to_string(),
            content_type: 1,
            ..Default::default()
        })
        .await
        .unwrap()
        .unwrap();
    assert!(t.id > 0);
    assert!(t.uuid.is_some());

    let all = store.find_all_templates().await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name, "日记模板");
    assert_eq!(all[0].content, "# 日记\n");
    assert_eq!(all[0].content_type, 1);

    store
        .update_template(&NoteTemplate {
            id: t.id,
            uuid: t.uuid.clone(),
            name: "周报模板".to_string(),
            content: "## 本周".to_string(),
            ..Default::default()
        })
        .await
        .unwrap();
    let all = store.find_all_templates().await.unwrap();
    assert_eq!(all[0].name, "周报模板");
    assert_eq!(all[0].content, "## 本周");

    store.delete_template_by_id(t.id).await.unwrap();
    assert!(store.find_all_templates().await.unwrap().is_empty());
    cleanup(&dir);
}

// ======== 笔记链接 ========

#[tokio::test]
async fn note_link_flow() {
    let dir = temp_repo("link");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "L").await;
    let n1 = make_note(&store, nb.id, "源笔记", "source").await;
    let n2 = make_note(&store, nb.id, "目标笔记", "target").await;
    make_note(&store, nb.id, "无关笔记", "other").await;

    store.create_note_link(n1.id, n2.id).await.unwrap();

    let links = store.find_note_links(n1.id).await.unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].note_id, n2.id);
    assert_eq!(links[0].note_title, "目标笔记");

    // 可链接笔记搜索：排除自己，按关键词过滤
    let result = store.search_linkable_notes(n1.id, "").await.unwrap();
    assert_eq!(result.len(), 2);
    assert!(!result.iter().any(|l| l.note_id == n1.id));
    let result = store.search_linkable_notes(n1.id, "目标").await.unwrap();
    assert!(result.iter().any(|l| l.note_id == n2.id));

    // 删除链接
    store.delete_note_link(links[0].id).await.unwrap();
    assert!(store.find_note_links(n1.id).await.unwrap().is_empty());
    cleanup(&dir);
}

// ======== 附件 ========

#[tokio::test]
async fn attachment_dedup_and_stats() {
    let dir = temp_repo("attach");
    let store = GitStore::new(dir.clone(), None);
    let nb = make_notebook(&store, "A").await;
    let n1 = make_note(&store, nb.id, "有附件", "body").await;

    let a1 = store
        .save_attachment(n1.id, "a.txt", b"hello world", "text/plain")
        .await
        .unwrap();
    assert_eq!(a1.file_size, 11);

    // 相同内容 → sha256 去重，同一物理文件
    let a2 = store
        .save_attachment(n1.id, "a-copy.txt", b"hello world", "text/plain")
        .await
        .unwrap();
    assert_eq!(a1.file_hash, a2.file_hash);

    let list = store.find_attachments(n1.id).await.unwrap();
    assert_eq!(list.len(), 2);

    let stats = store.get_attachment_stats().await.unwrap();
    assert_eq!(stats.total_count, 2);
    assert_eq!(stats.unique_file_count, 1);

    store.delete_attachment(a1.id).await.unwrap();
    assert_eq!(store.find_attachments(n1.id).await.unwrap().len(), 1);
    cleanup(&dir);
}

// ======== 加密 ========

#[tokio::test]
async fn encrypted_content_stored_and_searchable() {
    let dir = temp_repo("enc");
    let store = GitStore::new(dir.clone(), Some("test-enc-key".to_string()));
    let nb = make_notebook(&store, "机密").await;
    let note = make_note(&store, nb.id, "秘密", "绝密内容 secret-plans").await;

    // 磁盘上的文件 body 是密文
    let mut files = Vec::new();
    collect_md_files(&dir.join("notes"), &mut files);
    assert_eq!(files.len(), 1);
    let raw = std::fs::read_to_string(&files[0]).unwrap();
    let (_, body) = GitStore::split_frontmatter(&raw);
    assert!(
        crypto::is_encrypted(&body),
        "stored body should be encrypted"
    );

    // 搜索时按明文匹配（解密后检索）
    let param = NoteSearchPageParam {
        keyword: "secret-plans".to_string(),
        ..search_param()
    };
    let page = store.search_page_notes(&param).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.data[0].id, note.id);
    cleanup(&dir);
}

// ======== 待办 ========

#[tokio::test]
async fn todo_crud_toggle_update_search() {
    let dir = temp_repo("todo");
    let store = GitStore::new(dir.clone(), None);

    let t1 = make_todo(&store, "买牛奶").await;
    assert!(t1.id > 0);
    assert!(t1.uuid.is_some());
    let t2 = make_todo(&store, "写周报").await;

    let found = store.find_todo(t1.id).await.unwrap().unwrap();
    assert_eq!(found.title, "买牛奶");

    // 关键字搜索
    let param = TodoSearchParam {
        keyword: "牛奶".to_string(),
        ..Default::default()
    };
    let todos = store.search_todos(&param).await.unwrap();
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].id, t1.id);

    // toggle 完成 / 取消
    let done = store.toggle_todo(t1.id).await.unwrap().unwrap();
    assert_eq!(done.is_completed, 1);
    assert!(done.completed_at.is_some());
    let undone = store.toggle_todo(t1.id).await.unwrap().unwrap();
    assert_eq!(undone.is_completed, 0);
    assert!(undone.completed_at.is_none());

    // 更新
    let mut t = t1.clone();
    t.title = "买两瓶牛奶".to_string();
    t.priority = 2;
    store.update_todo(&t).await.unwrap();
    let found = store.find_todo(t1.id).await.unwrap().unwrap();
    assert_eq!(found.title, "买两瓶牛奶");
    assert_eq!(found.priority, 2);
    let _ = t2;
    cleanup(&dir);
}

#[tokio::test]
async fn todo_list_crud_and_move() {
    let dir = temp_repo("todo-list");
    let store = GitStore::new(dir.clone(), None);

    let list = store
        .create_todo_list(&TodoList {
            name: "工作清单".to_string(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(list.id > 0);
    assert_eq!(store.find_all_todo_lists().await.unwrap().len(), 1);

    store
        .create_todo(&Todo {
            title: "任务A".to_string(),
            list_id: Some(list.id),
            ..Default::default()
        })
        .await
        .unwrap();
    let t2 = make_todo(&store, "任务B").await;

    // 按清单过滤
    let param = TodoSearchParam {
        list_id: Some(list.id),
        ..Default::default()
    };
    let todos = store.search_todos(&param).await.unwrap();
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].title, "任务A");

    // 批量移动到清单
    let moved = store
        .batch_move_todos(&[t2.id], Some(list.id))
        .await
        .unwrap();
    assert_eq!(moved, 1);
    assert_eq!(store.search_todos(&param).await.unwrap().len(), 2);

    // 清单重命名
    store
        .update_todo_list(&TodoList {
            id: list.id,
            name: "工作2".to_string(),
            ..Default::default()
        })
        .await
        .unwrap();
    let lists = store.find_all_todo_lists().await.unwrap();
    assert_eq!(lists[0].name, "工作2");

    // 移出待办后删除清单
    let ids: Vec<i64> = store
        .search_todos(&param)
        .await
        .unwrap()
        .iter()
        .map(|t| t.id)
        .collect();
    store.batch_move_todos(&ids, None).await.unwrap();
    store.delete_todo_list(list.id).await.unwrap();
    assert!(store.find_all_todo_lists().await.unwrap().is_empty());
    cleanup(&dir);
}

#[tokio::test]
async fn todo_tags_and_batch_ops_and_stats() {
    let dir = temp_repo("todo-batch");
    let store = GitStore::new(dir.clone(), None);
    let t1 = make_todo(&store, "A").await;
    let t2 = make_todo(&store, "B").await;
    let t3 = make_todo(&store, "C").await;

    // 待办标签（ID 列表全量替换）
    store.set_todo_tags(t1.id, vec![1, 2]).await.unwrap();
    assert_eq!(store.find_todo_tags(t1.id).await.unwrap(), vec![1, 2]);
    store.set_todo_tags(t1.id, vec![3]).await.unwrap();
    assert_eq!(store.find_todo_tags(t1.id).await.unwrap(), vec![3]);

    // 批量完成
    let n = store.batch_toggle_todos(&[t1.id, t2.id]).await.unwrap();
    assert_eq!(n, 2);
    assert_eq!(
        store.find_todo(t1.id).await.unwrap().unwrap().is_completed,
        1
    );
    assert_eq!(
        store.find_todo(t2.id).await.unwrap().unwrap().is_completed,
        1
    );

    // 统计
    let stats = store.todo_stats().await.unwrap();
    assert_eq!(stats.total_count, 3);
    assert_eq!(stats.completed_count, 2);
    assert_eq!(stats.pending_count, 1);

    // 批量删除
    let n = store.batch_delete_todos(&[t3.id]).await.unwrap();
    assert_eq!(n, 1);
    assert_eq!(store.todo_stats().await.unwrap().total_count, 2);
    cleanup(&dir);
}

#[tokio::test]
async fn todo_trash_flow() {
    let dir = temp_repo("todo-trash");
    let store = GitStore::new(dir.clone(), None);
    let t1 = make_todo(&store, "A").await;
    let t2 = make_todo(&store, "B").await;

    // 软删除
    store.delete_todo(t1.id).await.unwrap();
    assert_eq!(
        store
            .search_todos(&TodoSearchParam::default())
            .await
            .unwrap()
            .len(),
        1
    );

    // 回收站可见
    let param = TodoSearchParam {
        deleted: true,
        ..Default::default()
    };
    let trashed = store.search_todos(&param).await.unwrap();
    assert_eq!(trashed.len(), 1);
    assert!(trashed[0].deleted_at.is_some());

    // 恢复
    store.restore_todo(t1.id).await.unwrap();
    assert_eq!(
        store
            .search_todos(&TodoSearchParam::default())
            .await
            .unwrap()
            .len(),
        2
    );

    // 永久删除
    store.delete_todo(t1.id).await.unwrap();
    store.permanent_delete_todo(t1.id).await.unwrap();
    let param = TodoSearchParam {
        deleted: true,
        ..Default::default()
    };
    assert!(store.search_todos(&param).await.unwrap().is_empty());

    // 清空回收站
    store.delete_todo(t2.id).await.unwrap();
    assert_eq!(store.empty_todo_trash().await.unwrap(), 1);
    cleanup(&dir);
}
