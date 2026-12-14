use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool};

const SCHEMA: [&str; 9] = [
    "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        username TEXT NOT NULL UNIQUE COLLATE NOCASE,
        email TEXT NOT NULL UNIQUE COLLATE NOCASE,
        password_hash TEXT NOT NULL,
        quota_bytes INTEGER NOT NULL DEFAULT 5368709120,
        quota_used INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS sessions (
        token_hash TEXT PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        csrf_token TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        expires_at INTEGER NOT NULL
    )",
    "CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id)",
    "CREATE TABLE IF NOT EXISTS nodes (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        parent_id INTEGER REFERENCES nodes(id) ON DELETE CASCADE,
        kind TEXT NOT NULL CHECK (kind IN ('file','folder')),
        name TEXT NOT NULL,
        stored_name TEXT,
        size_bytes INTEGER NOT NULL DEFAULT 0,
        mime_type TEXT,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    )",
    "CREATE INDEX IF NOT EXISTS idx_nodes_user_parent ON nodes(user_id, parent_id)",
    "CREATE TABLE IF NOT EXISTS shares (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
        token TEXT NOT NULL UNIQUE,
        max_downloads INTEGER,
        download_count INTEGER NOT NULL DEFAULT 0,
        expires_at INTEGER,
        created_at INTEGER NOT NULL,
        password_hash TEXT,
        allow_download INTEGER NOT NULL DEFAULT 1
    )",
    "CREATE TABLE IF NOT EXISTS favorites (
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
        created_at INTEGER NOT NULL,
        PRIMARY KEY (user_id, node_id)
    )",
    "CREATE TABLE IF NOT EXISTS recent (
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
        opened_at INTEGER NOT NULL,
        PRIMARY KEY (user_id, node_id)
    )",
    "CREATE TABLE IF NOT EXISTS versions (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,
        version_number INTEGER NOT NULL,
        stored_name TEXT NOT NULL,
        size_bytes INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        UNIQUE (node_id, version_number)
    )",
    "CREATE INDEX IF NOT EXISTS idx_versions_node ON versions(node_id)",
];

pub async fn init_pool(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    tokio::fs::create_dir_all(data_dir).await?;
    let opts = SqliteConnectOptions::new()
        .filename(data_dir.join("app.db"))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePool::connect_with(opts).await?;
    for stmt in SCHEMA {
        sqlx::query(stmt).execute(&pool).await?;
    }
    // Idempotent migrations for databases created before these features.
    for stmt in [
        "ALTER TABLE users ADD COLUMN avatar TEXT",
        "ALTER TABLE nodes ADD COLUMN deleted_at INTEGER",
        "ALTER TABLE shares ADD COLUMN password_hash TEXT",
        "ALTER TABLE shares ADD COLUMN allow_download INTEGER NOT NULL DEFAULT 1",
    ] {
        let _ = sqlx::query(stmt).execute(&pool).await;
    }
    // Create after migrations, so pre-existing databases that lack the column
    // still get the index created successfully.
    let _ = sqlx::query("CREATE INDEX IF NOT EXISTS idx_nodes_deleted ON nodes(user_id, deleted_at)")
        .execute(&pool)
        .await;
    Ok(pool)
}
