use std::env;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub data_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub max_upload_bytes: u64,
    pub cookie_secure: bool,
    pub session_ttl_hours: i64,
    pub trash_retention_days: i64,
    pub reap_interval_secs: u64,
    pub email_verification_enabled: bool,
    pub brevo_api_key: Option<String>,
    pub mail_from_name: String,
    pub mail_from_email: String,
}

impl Config {
    pub fn from_env() -> Self {
        let port = env::var("RUSTDRIVE_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(6767);
        let data_dir = env::var("RUSTDRIVE_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("data"));
        let max_upload_mb: u64 = env::var("RUSTDRIVE_MAX_UPLOAD_MB")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(200);
        let assets_dir = env::var("RUSTDRIVE_ASSETS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("static"));
        let cookie_secure = env::var("RUSTDRIVE_COOKIE_SECURE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let session_ttl_hours: i64 = env::var("RUSTDRIVE_SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(24 * 30);
        let trash_retention_days: i64 = env::var("RUSTDRIVE_TRASH_RETENTION_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let reap_interval_secs: u64 = env::var("RUSTDRIVE_TRASH_REAP_INTERVAL_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3600);
        let email_verification_enabled = env::var("RUSTDRIVE_EMAIL_VERIFICATION_ENABLED")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let brevo_api_key = env::var("RUSTDRIVE_BREVO_API_KEY")
            .ok()
            .filter(|v| !v.is_empty());
        let mail_from_name =
            env::var("RUSTDRIVE_MAIL_FROM_NAME").unwrap_or_else(|_| "RustDrive".to_string());
        let mail_from_email = env::var("RUSTDRIVE_MAIL_FROM_EMAIL")
            .unwrap_or_else(|_| "noreply@example.com".to_string());
        Self {
            port,
            data_dir,
            assets_dir,
            max_upload_bytes: max_upload_mb * 1024 * 1024,
            cookie_secure,
            session_ttl_hours,
            trash_retention_days,
            reap_interval_secs,
            email_verification_enabled,
            brevo_api_key,
            mail_from_name,
            mail_from_email,
        }
    }
}
