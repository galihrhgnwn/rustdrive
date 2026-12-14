use std::path::PathBuf;
use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool};

use crate::config::Config;
use crate::ratelimit::RateLimiter;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub pool: SqlitePool,
    pub files_dir: PathBuf,
    pub avatars_dir: PathBuf,
    pub versions_dir: PathBuf,
    pub data_dir: PathBuf,
    pub limiter: Arc<RateLimiter>,
}

impl AppState {
    pub async fn new(data_dir: PathBuf) -> anyhow::Result<Self> {
        let config = Config::from_env();
        let pool = init_pool(&data_dir).await?;
        let files_dir = data_dir.join("files");
        tokio::fs::create_dir_all(&files_dir).await?;
        tokio::fs::create_dir_all(data_dir.join("tmp")).await?;
        let avatars_dir = data_dir.join("avatars");
        tokio::fs::create_dir_all(&avatars_dir).await?;
        let versions_dir = data_dir.join("versions");
        tokio::fs::create_dir_all(&versions_dir).await?;
        Ok(Self {
            config: Arc::new(config),
            pool,
            files_dir,
            avatars_dir,
            versions_dir,
            data_dir,
            limiter: Arc::new(RateLimiter::new()),
        })
    }

    pub fn file_path(&self, stored_name: &str) -> PathBuf {
        self.files_dir.join(stored_name)
    }

    pub fn avatar_path(&self, name: &str) -> PathBuf {
        self.avatars_dir.join(name)
    }

    pub fn version_path(&self, name: &str) -> PathBuf {
        self.versions_dir.join(name)
    }
}

const SCHEMA: [&str; 10] = [
    "CREATE TABLE IF NOT EXISTS users (\n        id INTEGER PRIMARY KEY AUTOINCREMENT,\n        username TEXT NOT NULL UNIQUE COLLATE NOCASE,\n        email TEXT NOT NULL UNIQUE COLLATE NOCASE,\n        password_hash TEXT NOT NULL,\n        avatar TEXT,\n        quota_bytes INTEGER NOT NULL DEFAULT 5368709120,\n        quota_used INTEGER NOT NULL DEFAULT 0,\n        created_at INTEGER NOT NULL\n    )",
    "CREATE TABLE IF NOT EXISTS sessions (\n        token_hash TEXT PRIMARY KEY,\n        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,\n        csrf_token TEXT NOT NULL,\n        created_at INTEGER NOT NULL,\n        expires_at INTEGER NOT NULL\n    )",
    "CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id)",
    "CREATE TABLE IF NOT EXISTS nodes (\n        id INTEGER PRIMARY KEY AUTOINCREMENT,\n        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,\n        parent_id INTEGER REFERENCES nodes(id) ON DELETE CASCADE,\n        kind TEXT NOT NULL CHECK (kind IN ('file','folder')),\n        name TEXT NOT NULL,\n        stored_name TEXT,\n        size_bytes INTEGER NOT NULL DEFAULT 0,\n        mime_type TEXT,\n        created_at INTEGER NOT NULL,\n        updated_at INTEGER NOT NULL,\n        deleted_at INTEGER\n    )",
    "CREATE INDEX IF NOT EXISTS idx_nodes_user_parent ON nodes(user_id, parent_id)",
    "CREATE TABLE IF NOT EXISTS shares (\n        id INTEGER PRIMARY KEY AUTOINCREMENT,\n        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,\n        token TEXT NOT NULL UNIQUE,\n        max_downloads INTEGER,\n        download_count INTEGER NOT NULL DEFAULT 0,\n        expires_at INTEGER,\n        created_at INTEGER NOT NULL,\n        password_hash TEXT,\n        allow_download INTEGER NOT NULL DEFAULT 1\n    )",
    "CREATE TABLE IF NOT EXISTS favorites (\n        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,\n        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,\n        created_at INTEGER NOT NULL,\n        PRIMARY KEY (user_id, node_id)\n    )",
    "CREATE TABLE IF NOT EXISTS recent (\n        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,\n        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,\n        opened_at INTEGER NOT NULL,\n        PRIMARY KEY (user_id, node_id)\n    )",
    "CREATE TABLE IF NOT EXISTS versions (\n        id INTEGER PRIMARY KEY AUTOINCREMENT,\n        node_id INTEGER NOT NULL REFERENCES nodes(id) ON DELETE CASCADE,\n        version_number INTEGER NOT NULL,\n        stored_name TEXT NOT NULL,\n        size_bytes INTEGER NOT NULL,\n        created_at INTEGER NOT NULL,\n        UNIQUE (node_id, version_number)\n    )",
    "CREATE INDEX IF NOT EXISTS idx_versions_node ON versions(node_id)",
];

pub async fn init_pool(data_dir: &std::path::Path) -> anyhow::Result<SqlitePool> {
    tokio::fs::create_dir_all(data_dir).await?;
    let opts = SqliteConnectOptions::new()
        .filename(data_dir.join("app.db"))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(5));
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
