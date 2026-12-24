//! 修复 FTS5 外部内容表结构：移除 note 表不存在的 tags 列
//!
//! ## 问题
//! `m20260317_000001` 将 `note_fts` 建为 `content='note'` 的外部内容表，
//! 但声明了 `note` 表并不存在的 `tags` 列，并添加 `note_tags` 同步触发器。
//! FTS5 外部内容表无法索引内容表以外的列：标签变更时 `'delete'` 命令会从
//! `note` 表读取列值并报 `no such column: T.tags`，进而触发
//! `SQLITE_CORRUPT(267) database disk image is malformed`。
//!
//! ## 修复
//! 1. `note_fts` 只保留与 `note` 表一致的 `title`、`content` 两列
//! 2. 移除 `note_tags` 相关 FTS 触发器；标签名关键词搜索改为 SQL 子查询
//! 3. 按 `deleted_at` 状态拆分触发器，避免对软删除/已恢复的笔记重复执行 `'delete'`
//! 4. 重建 FTS 索引以修复已损坏的数据
//!
//! 仅适用于 SQLite；其他数据库后端直接跳过。

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 构建去除 HTML 标签的 content 表达式（跳过加密内容）
const CLEAN_CONTENT_EXPR: &str = r#"
    CASE WHEN {content} LIKE 'ENOTE_ENC_V1:%' OR {content} LIKE 'ENOTE_ENC_V2:%' THEN ''
    ELSE replace(replace(replace(replace(replace(replace(
        {content},
        '<br>', ' '), '<br/>', ' '), '<br />', ' '),
        '</p>', ' '), '</div>', ' '), '</li>', ' ')
    END
"#;

fn clean_content(content_ref: &str) -> String {
    CLEAN_CONTENT_EXPR.replace("{content}", content_ref)
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        let backend = db.get_database_backend();

        if backend != sea_orm::DatabaseBackend::Sqlite {
            tracing::info!("跳过 FTS 表结构修复：当前数据库不是 SQLite");
            return Ok(());
        }

        // 删除旧的触发器（包括 m20260317 引入的 note_tags 触发器）
        for trigger in [
            "note_fts_insert",
            "note_fts_update",
            "note_fts_restore",
            "note_fts_delete",
            "note_tags_fts_insert",
            "note_tags_fts_delete",
        ] {
            db.execute_unprepared(&format!("DROP TRIGGER IF EXISTS {};", trigger))
                .await?;
        }

        // 删除旧的 FTS 表并重建（修复已损坏的索引）
        db.execute_unprepared("DROP TABLE IF EXISTS note_fts;")
            .await?;

        db.execute_unprepared(
            r#"
            CREATE VIRTUAL TABLE IF NOT EXISTS note_fts USING fts5(
                title,
                content,
                content='note',
                content_rowid='id',
                tokenize='trigram'
            );
            "#,
        )
        .await?;

        // 重新同步有效笔记到 FTS 表
        let init_sql = format!(
            r#"
            INSERT INTO note_fts(rowid, title, content)
            SELECT n.id, n.title, {}
            FROM note n WHERE n.deleted_at IS NULL;
            "#,
            clean_content("n.content"),
        );
        db.execute_unprepared(&init_sql).await?;

        // 新增未删除笔记
        let insert_trigger = format!(
            r#"
            CREATE TRIGGER IF NOT EXISTS note_fts_insert AFTER INSERT ON note
            WHEN new.deleted_at IS NULL
            BEGIN
                INSERT INTO note_fts(rowid, title, content)
                VALUES (new.id, new.title, {});
            END;
            "#,
            clean_content("new.content"),
        );
        db.execute_unprepared(&insert_trigger).await?;

        // 更新/软删除原本有效的笔记：先删除旧索引，未软删除时再写入新索引
        let update_trigger = format!(
            r#"
            CREATE TRIGGER IF NOT EXISTS note_fts_update AFTER UPDATE ON note
            WHEN old.deleted_at IS NULL
            BEGIN
                INSERT INTO note_fts(note_fts, rowid, title, content)
                VALUES ('delete', old.id, old.title, {});
                INSERT OR IGNORE INTO note_fts(rowid, title, content)
                SELECT new.id, new.title, {}
                WHERE new.deleted_at IS NULL;
            END;
            "#,
            clean_content("old.content"),
            clean_content("new.content"),
        );
        db.execute_unprepared(&update_trigger).await?;

        // 从回收站恢复笔记：此前没有索引，只插入
        let restore_trigger = format!(
            r#"
            CREATE TRIGGER IF NOT EXISTS note_fts_restore AFTER UPDATE ON note
            WHEN old.deleted_at IS NOT NULL AND new.deleted_at IS NULL
            BEGIN
                INSERT OR IGNORE INTO note_fts(rowid, title, content)
                VALUES (new.id, new.title, {});
            END;
            "#,
            clean_content("new.content"),
        );
        db.execute_unprepared(&restore_trigger).await?;

        // 物理删除原本有效的笔记
        let delete_trigger = format!(
            r#"
            CREATE TRIGGER IF NOT EXISTS note_fts_delete AFTER DELETE ON note
            WHEN old.deleted_at IS NULL
            BEGIN
                INSERT INTO note_fts(note_fts, rowid, title, content)
                VALUES ('delete', old.id, old.title, {});
            END;
            "#,
            clean_content("old.content"),
        );
        db.execute_unprepared(&delete_trigger).await?;

        tracing::info!("FTS5 表结构修复完成：仅索引 title/content，按 deleted_at 状态同步");
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        if db.get_database_backend() != sea_orm::DatabaseBackend::Sqlite {
            return Ok(());
        }

        for trigger in [
            "note_fts_insert",
            "note_fts_update",
            "note_fts_restore",
            "note_fts_delete",
        ] {
            db.execute_unprepared(&format!("DROP TRIGGER IF EXISTS {};", trigger))
                .await?;
        }

        db.execute_unprepared("DROP TABLE IF EXISTS note_fts;")
            .await?;

        Ok(())
    }
}
