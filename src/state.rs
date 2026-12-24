use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool};

use crate::config::Config;
use crate::mail::Mailer;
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
    pub mailer: Arc<dyn Mailer>,
    /// Last network counters and timestamp, used to compute KB/s deltas.
    pub net_prev: Arc<Mutex<(u64, u64, i64)>>,
    /// Rolling ring buffer of system samples for admin charts (30s interval).
    pub sys_samples: Arc<Mutex<VecDeque<serde_json::Value>>>,
}

impl AppState {
    pub async fn new(data_dir: PathBuf) -> anyhow::Result<Self> {
        Self::with_config(data_dir, Config::from_env()).await
    }

    /// Build app state from explicit settings. Production uses [`Self::new`];
    /// tests use this to drive short timers such as the trash reaper.
    pub async fn with_config(data_dir: PathBuf, config: Config) -> anyhow::Result<Self> {
        let mailer = crate::mail::from_config(&config);
        Self::with_config_ext(data_dir, config, mailer).await
    }

    /// Build app state with an explicit mailer, used by integration tests to
    /// capture outbound verification codes without hitting Brevo.
    pub async fn with_config_ext(
        data_dir: PathBuf,
        config: Config,
        mailer: Arc<dyn Mailer>,
    ) -> anyhow::Result<Self> {
        let pool = init_pool(&data_dir).await?;
        let files_dir = data_dir.join("files");
        tokio::fs::create_dir_all(&files_dir).await?;
        tokio::fs::create_dir_all(data_dir.join("tmp")).await?;
        let avatars_dir = data_dir.join("avatars");
        tokio::fs::create_dir_all(&avatars_dir).await?;
        let versions_dir = data_dir.join("versions");
        tokio::fs::create_dir_all(&versions_dir).await?;
        let now = chrono::Utc::now().timestamp();
        let state = Self {
            config: Arc::new(config),
            pool,
            files_dir,
            avatars_dir,
            versions_dir,
            data_dir,
            limiter: Arc::new(RateLimiter::new()),
            mailer,
            net_prev: Arc::new(Mutex::new((0, 0, now))),
            sys_samples: Arc::new(Mutex::new(VecDeque::with_capacity(288))),
        };
        start_sampler(state.clone());
        start_trash_reaper(state.clone());
        Ok(state)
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

/// Sample CPU, memory, disk and network usage every 30 seconds and keep the
/// last 288 samples (24 hours). The admin system page reads this buffer.
fn start_sampler(state: AppState) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            let cpu = crate::admin::system::cpu_percent();
            let (mem_used, mem_total) = crate::admin::system::mem_info();
            let (disk_used, disk_total) = crate::admin::system::disk_info(&state.data_dir);
            let (rx, tx) = crate::admin::system::net_bytes();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let mut prev = state.net_prev.lock().unwrap();
            let span = (now - prev.2).max(1) as f64;
            let rx_kbps = ((rx.saturating_sub(prev.0)) as f64 / span / 1024.0).max(0.0);
            let tx_kbps = ((tx.saturating_sub(prev.1)) as f64 / span / 1024.0).max(0.0);
            *prev = (rx, tx, now);
            let sample = serde_json::json!({
                "ts": now,
                "cpu": (cpu * 10.0).round() / 10.0,
                "mem_percent": (mem_used as f64 / mem_total.max(1) as f64 * 100.0 * 10.0).round() / 10.0,
                "disk_percent": (disk_used as f64 / disk_total.max(1) as f64 * 100.0 * 10.0).round() / 10.0,
                "rx_kbps": (rx_kbps * 10.0).round() / 10.0,
                "tx_kbps": (tx_kbps * 10.0).round() / 10.0,
            });
            drop(prev);
            let mut q = state.sys_samples.lock().unwrap();
            q.push_back(sample);
            while q.len() > 288 {
                q.pop_front();
            }
        }
    });
}

/// Sweep expired trash on a fixed interval so abandoned files are reclaimed
/// even when nobody opens the trash view. The first pass is delayed by one
/// interval so a fresh boot does not immediately scan storage.
fn start_trash_reaper(state: AppState) {
    let interval_secs = state.config.reap_interval_secs.max(1);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval_at(
            tokio::time::Instant::now() + Duration::from_secs(interval_secs),
            Duration::from_secs(interval_secs),
        );
        loop {
            interval.tick().await;
            let now = chrono::Utc::now().timestamp();
            if let Err(err) = crate::library::purge_expired(&state, now).await {
                tracing::warn!("trash reaper sweep failed: {err:?}");
            }
        }
    });
}

/// Full schema for a fresh database. Older databases converge through the
/// idempotent ALTER block below, so every deployment ends up with the same
/// columns and tables.
const SCHEMA: [&str; 16] = [
    "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        username TEXT NOT NULL UNIQUE COLLATE NOCASE,
        email TEXT NOT NULL UNIQUE COLLATE NOCASE,
        password_hash TEXT NOT NULL,
        avatar TEXT,
        quota_bytes INTEGER NOT NULL DEFAULT 5368709120,
        quota_used INTEGER NOT NULL DEFAULT 0,
        role TEXT NOT NULL DEFAULT 'user',
        status TEXT NOT NULL DEFAULT 'active',
        created_at INTEGER NOT NULL,
        last_login_at INTEGER,
        last_activity_at INTEGER,
        must_change_password INTEGER NOT NULL DEFAULT 0,
        twofa_secret TEXT,
        twofa_enabled INTEGER NOT NULL DEFAULT 0,
        reset_token_hash TEXT,
        reset_expires_at INTEGER,
        email_verified INTEGER NOT NULL DEFAULT 1,
        verify_token_hash TEXT,
        verify_code_hash TEXT,
        verify_expires_at INTEGER
    )",
    "CREATE TABLE IF NOT EXISTS sessions (
        token_hash TEXT PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        csrf_token TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        expires_at INTEGER NOT NULL,
        ip TEXT,
        user_agent TEXT,
        device TEXT,
        browser TEXT,
        last_activity_at INTEGER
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
    "CREATE TABLE IF NOT EXISTS app_settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL,
        updated_at INTEGER NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS audit_logs (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        actor_user_id INTEGER,
        actor_name TEXT,
        action TEXT NOT NULL,
        target_type TEXT,
        target_id TEXT,
        target_name TEXT,
        status TEXT NOT NULL DEFAULT 'success',
        ip TEXT,
        user_agent TEXT,
        metadata TEXT,
        created_at INTEGER NOT NULL
    )",
    "CREATE INDEX IF NOT EXISTS idx_audit_created ON audit_logs(created_at)",
    "CREATE INDEX IF NOT EXISTS idx_audit_actor ON audit_logs(actor_user_id)",
    "CREATE INDEX IF NOT EXISTS idx_audit_action ON audit_logs(action)",
    "CREATE TABLE IF NOT EXISTS storage_snapshots (
        day TEXT PRIMARY KEY,
        total_bytes INTEGER NOT NULL,
        created_at INTEGER NOT NULL
    )",
];

/// Default application settings seeded for fresh and existing databases. Values
/// are read at request time so runtime changes apply without a restart.
const DEFAULT_SETTINGS: [(&str, &str); 16] = [
    ("app_name", "RustDrive"),
    ("app_logo", ""),
    ("registration_enabled", "1"),
    ("maintenance_mode", "0"),
    ("max_upload_mb", "200"),
    ("default_quota_bytes", "5368709120"),
    ("allowed_extensions", ""),
    ("max_storage_quota_bytes", "0"),
    ("session_ttl_hours", "720"),
    ("max_login_attempts", "10"),
    ("password_min_length", "8"),
    ("twofa_policy", "optional"),
    ("default_user_role", "user"),
    ("public_sharing_enabled", "1"),
    ("max_share_expiration_days", "365"),
    ("timezone", "UTC"),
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

    // Idempotent migrations for databases created before these features. Each
    // statement is attempted individually and a duplicate-column error is
    // swallowed so fresh and existing databases converge.
    for stmt in [
        "ALTER TABLE users ADD COLUMN avatar TEXT",
        "ALTER TABLE nodes ADD COLUMN deleted_at INTEGER",
        "ALTER TABLE shares ADD COLUMN password_hash TEXT",
        "ALTER TABLE shares ADD COLUMN allow_download INTEGER NOT NULL DEFAULT 1",
        "ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user'",
        "ALTER TABLE users ADD COLUMN status TEXT NOT NULL DEFAULT 'active'",
        "ALTER TABLE users ADD COLUMN last_login_at INTEGER",
        "ALTER TABLE users ADD COLUMN last_activity_at INTEGER",
        "ALTER TABLE users ADD COLUMN must_change_password INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE users ADD COLUMN twofa_secret TEXT",
        "ALTER TABLE users ADD COLUMN twofa_enabled INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE users ADD COLUMN reset_token_hash TEXT",
        "ALTER TABLE users ADD COLUMN reset_expires_at INTEGER",
        "ALTER TABLE users ADD COLUMN email_verified INTEGER NOT NULL DEFAULT 1",
        "ALTER TABLE users ADD COLUMN verify_token_hash TEXT",
        "ALTER TABLE users ADD COLUMN verify_code_hash TEXT",
        "ALTER TABLE users ADD COLUMN verify_expires_at INTEGER",
        "ALTER TABLE sessions ADD COLUMN ip TEXT",
        "ALTER TABLE sessions ADD COLUMN user_agent TEXT",
        "ALTER TABLE sessions ADD COLUMN device TEXT",
        "ALTER TABLE sessions ADD COLUMN browser TEXT",
        "ALTER TABLE sessions ADD COLUMN last_activity_at INTEGER",
    ] {
        let _ = sqlx::query(stmt).execute(&pool).await;
    }

    // Backfill timestamps for rows created before session tracking existed.
    let _ = sqlx::query(
        "UPDATE sessions SET last_activity_at = COALESCE(last_activity_at, created_at)",
    )
    .execute(&pool)
    .await;
    let _ = sqlx::query(
        "UPDATE users SET last_login_at = COALESCE(last_login_at, created_at), \
         last_activity_at = COALESCE(last_activity_at, created_at)",
    )
    .execute(&pool)
    .await;

    // Indexes referencing migrated columns are created after the ALTER loop.
    let _ =
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_nodes_deleted ON nodes(user_id, deleted_at)")
            .execute(&pool)
            .await;
    let _ = sqlx::query("CREATE INDEX IF NOT EXISTS idx_users_status ON users(status)")
        .execute(&pool)
        .await;
    let _ = sqlx::query("CREATE INDEX IF NOT EXISTS idx_users_role ON users(role)")
        .execute(&pool)
        .await;

    // Seed default settings.
    let now = chrono::Utc::now().timestamp();
    for (k, v) in DEFAULT_SETTINGS {
        let _ = sqlx::query(
            "INSERT OR IGNORE INTO app_settings (key, value, updated_at) VALUES (?, ?, ?)",
        )
        .bind(k)
        .bind(v)
        .bind(now)
        .execute(&pool)
        .await;
    }

    Ok(pool)
}
