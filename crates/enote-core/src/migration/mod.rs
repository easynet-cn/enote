//! 数据库迁移模块
//!
//! 本模块包含所有数据库表的迁移定义。
//! 使用 sea-orm-migration 在应用启动时自动创建和更新数据库表结构。
//!
//! # 迁移列表
//! - m20251221_000001: 创建 notebook 表
//! - m20251221_000002: 创建 note 表
//! - m20251221_000003: 创建 tag 表
//! - m20251221_000004: 创建 note_tags 表
//! - m20251221_000005: 创建 note_history 表
//! - m20251230_000001: 创建 note_fts 全文搜索表（仅 SQLite）
//! - m20261224_000001: 修复 note_fts 表结构，移除不存在的 tags 列（仅 SQLite）

pub use sea_orm_migration::prelude::*;

mod m20251221_000001_create_notebook_table;
mod m20251221_000002_create_note_table;
mod m20251221_000003_create_tag_table;
mod m20251221_000004_create_note_tags_table;
mod m20251221_000005_create_note_history_table;
mod m20251230_000001_create_note_fts_table;
mod m20260306_000001_add_note_history_index;
mod m20260310_000001_create_settings_table;
mod m20260310_000002_add_note_is_pinned;
mod m20260310_000003_add_note_deleted_at;
mod m20260311_000001_upgrade_note_fts;
mod m20260311_000002_create_note_template_table;
mod m20260311_000003_create_note_link_table;
mod m20260315_000001_add_note_history_source;
mod m20260315_000002_add_note_template_content_type;
mod m20260315_000003_add_mcp_access;
mod m20260317_000001_upgrade_note_fts_tags;
mod m20260318_000001_add_performance_indexes;
mod m20260320_000001_create_sync_log_tables;
mod m20260320_000002_add_query_indexes;
mod m20260327_000001_create_app_log_table;
mod m20260328_000001_add_search_composite_indexes;
mod m20260329_000001_fix_app_log_id_type;
mod m20260330_000001_create_note_attachment_table;
mod m20260330_000002_add_note_starred;
mod m20260331_000001_fix_note_fts_triggers;
mod m20260401_000001_add_attachment_hash;
mod m20260916_000001_create_todo_table;
mod m20261224_000001_fix_note_fts_schema;

/// 数据库迁移器
///
/// 包含所有迁移的集合，按顺序执行
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251221_000001_create_notebook_table::Migration),
            Box::new(m20251221_000002_create_note_table::Migration),
            Box::new(m20251221_000003_create_tag_table::Migration),
            Box::new(m20251221_000004_create_note_tags_table::Migration),
            Box::new(m20251221_000005_create_note_history_table::Migration),
            Box::new(m20251230_000001_create_note_fts_table::Migration),
            Box::new(m20260306_000001_add_note_history_index::Migration),
            Box::new(m20260310_000001_create_settings_table::Migration),
            Box::new(m20260310_000002_add_note_is_pinned::Migration),
            Box::new(m20260310_000003_add_note_deleted_at::Migration),
            Box::new(m20260311_000001_upgrade_note_fts::Migration),
            Box::new(m20260311_000002_create_note_template_table::Migration),
            Box::new(m20260311_000003_create_note_link_table::Migration),
            Box::new(m20260315_000001_add_note_history_source::Migration),
            Box::new(m20260315_000002_add_note_template_content_type::Migration),
            Box::new(m20260315_000003_add_mcp_access::Migration),
            Box::new(m20260317_000001_upgrade_note_fts_tags::Migration),
            Box::new(m20260318_000001_add_performance_indexes::Migration),
            Box::new(m20260320_000001_create_sync_log_tables::Migration),
            Box::new(m20260320_000002_add_query_indexes::Migration),
            Box::new(m20260327_000001_create_app_log_table::Migration),
            Box::new(m20260328_000001_add_search_composite_indexes::Migration),
            Box::new(m20260329_000001_fix_app_log_id_type::Migration),
            Box::new(m20260330_000001_create_note_attachment_table::Migration),
            Box::new(m20260330_000002_add_note_starred::Migration),
            Box::new(m20260331_000001_fix_note_fts_triggers::Migration),
            Box::new(m20260401_000001_add_attachment_hash::Migration),
            Box::new(m20260916_000001_create_todo_table::Migration),
            Box::new(m20261224_000001_fix_note_fts_schema::Migration),
        ]
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use sea_orm::{ConnectionTrait, Database};
    use sea_orm_migration::MigratorTrait;

    use crate::{
        model::NoteSearchPageParam,
        service::note::search_page,
        store::{DatabaseStore, NoteStore},
    };

    use super::Migrator;

    async fn count_by_keyword(db: &sea_orm::DatabaseConnection, keyword: &str) -> i64 {
        let param = NoteSearchPageParam {
            keyword: keyword.to_string(),
            ..Default::default()
        };
        search_page(db, &param).await.unwrap().total
    }

    #[tokio::test]
    async fn sqlite_migrations_keep_fts_consistent_through_note_and_tag_lifecycle() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        Migrator::up(&db, None).await.unwrap();

        db.execute_unprepared(
            "INSERT INTO note(id, title, content, create_time, update_time) \
             VALUES (1, 'Alpha title', '<p>Hello world</p>', '2026-01-01 00:00:00', '2026-01-01 00:00:00')",
        )
        .await
        .unwrap();
        db.execute_unprepared(
            "INSERT INTO tag(id, name, create_time, update_time) \
             VALUES (1, 'unique-tag-name', '2026-01-01 00:00:00', '2026-01-01 00:00:00')",
        )
        .await
        .unwrap();
        db.execute_unprepared(
            "INSERT INTO note_tags(note_id, tag_id, create_time, update_time) \
             VALUES (1, 1, '2026-01-01 00:00:00', '2026-01-01 00:00:00')",
        )
        .await
        .unwrap();

        assert_eq!(count_by_keyword(&db, "Hello").await, 1);
        assert_eq!(count_by_keyword(&db, "unique-tag-name").await, 1);

        // 内容更新：旧 token 移除，新 token 写入
        db.execute_unprepared("UPDATE note SET content = '<p>Changed body</p>' WHERE id = 1")
            .await
            .unwrap();
        assert_eq!(count_by_keyword(&db, "Hello").await, 0);
        assert_eq!(count_by_keyword(&db, "Changed").await, 1);

        // 软删除、软删除状态下其他字段更新、恢复
        db.execute_unprepared("UPDATE note SET deleted_at = '2026-01-02 00:00:00' WHERE id = 1")
            .await
            .unwrap();
        assert_eq!(count_by_keyword(&db, "Changed").await, 0);
        db.execute_unprepared("UPDATE note SET is_starred = 1 WHERE id = 1")
            .await
            .unwrap();
        db.execute_unprepared("UPDATE note SET deleted_at = NULL WHERE id = 1")
            .await
            .unwrap();
        assert_eq!(count_by_keyword(&db, "Changed").await, 1);

        // 标签关联移除后物理删除笔记
        db.execute_unprepared("DELETE FROM note_tags WHERE note_id = 1 AND tag_id = 1")
            .await
            .unwrap();
        db.execute_unprepared("DELETE FROM note WHERE id = 1")
            .await
            .unwrap();
        assert_eq!(count_by_keyword(&db, "Changed").await, 0);

        db.execute_unprepared("INSERT INTO note_fts(note_fts) VALUES('integrity-check')")
            .await
            .unwrap();

        // NoteStats 使用默认参数（page_index 必须为 1）
        let store = DatabaseStore::new(db.clone(), None, PathBuf::from("."));
        let stats = store
            .note_stats(&NoteSearchPageParam::default())
            .await
            .unwrap();
        assert_eq!(stats.total, 0);
    }
}
