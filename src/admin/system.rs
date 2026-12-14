//! System health, live metrics, security overview and notifications.
//!
//! CPU, memory, disk and network numbers are read from /proc and libc, so
//! what the dashboard shows is the real operating system state of the VPS.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::error::ApiResult;
use crate::state::AppState;

use super::{query_ip, query_ua, require_admin};

pub fn cpu_percent() -> f64 {
    fn read() -> Option<(u64, u64)> {
        let text = std::fs::read_to_string("/proc/stat").ok()?;
        let line = text.lines().next()?;
        let mut it = line.split_whitespace();
        it.next()?;
        let mut idle = 0u64;
        let mut total = 0u64;
        for (i, part) in it.enumerate() {
            let v: u64 = part.parse().ok()?;
            total += v;
            if i == 3 || i == 4 {
                idle += v;
            }
        }
        Some((idle, total))
    }
    let (i1, t1) = read().unwrap_or((0, 0));
    std::thread::sleep(std::time::Duration::from_millis(180));
    let (i2, t2) = read().unwrap_or((0, 0));
    let dt = t2.saturating_sub(t1);
    if dt == 0 {
        return 0.0;
    }
    ((dt - i2.saturating_sub(i1)) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0)
}

pub fn mem_info() -> (u64, u64) {
    let text = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0u64;
    let mut avail = 0u64;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest
                .trim()
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
                * 1024;
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest
                .trim()
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
                * 1024;
        }
    }
    (total.saturating_sub(avail), total)
}

pub fn disk_info(path: &std::path::Path) -> (u64, u64) {
    let c = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).ok();
    let Some(c) = c else {
        return (0, 0);
    };
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
        return (0, 0);
    }
    let total = st.f_blocks as u64 * st.f_frsize as u64;
    let free = st.f_bavail as u64 * st.f_frsize as u64;
    (total - free, total)
}

pub fn net_bytes() -> (u64, u64) {
    let text = std::fs::read_to_string("/proc/net/dev").unwrap_or_default();
    let mut rx = 0u64;
    let mut tx = 0u64;
    for line in text.lines().skip(2) {
        let mut parts = line.split(':');
        let iface = parts.next().unwrap_or("").trim();
        if iface == "lo" || iface.is_empty() {
            continue;
        }
        let stats = parts.next().unwrap_or("");
        let mut nums = stats.split_whitespace();
        if let Some(v) = nums.next().and_then(|s| s.parse::<u64>().ok()) {
            rx += v;
        }
        let mut c = 0u32;
        for v in nums {
            c += 1;
            if c == 8 {
                tx += v.parse::<u64>().unwrap_or(0);
                break;
            }
        }
    }
    (rx, tx)
}

pub fn uptime_secs() -> u64 {
    std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|v| v.to_string()))
        .and_then(|s| s.parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

fn pct(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    }
}

pub async fn health(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    let (mem_used, mem_total) = mem_info();
    let (disk_used, disk_total) = disk_info(&state.data_dir);
    let (rx, tx) = net_bytes();
    let (rx_prev, tx_prev, ts_prev) = *state.net_prev.lock().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let span = (now - ts_prev).max(1) as f64;
    let rx_kbps = ((rx.saturating_sub(rx_prev)) as f64 / span / 1024.0).max(0.0);
    let tx_kbps = ((tx.saturating_sub(tx_prev)) as f64 / span / 1024.0).max(0.0);
    {
        let mut prev = state.net_prev.lock().unwrap();
        *prev = (rx, tx, now);
    }
    let storage_healthy = {
        let tmp = state.data_dir.join(".health-probe");
        tokio::fs::write(&tmp, b"ok").await.is_ok()
            && tokio::fs::remove_file(&tmp).await.is_ok()
    };
    let cpu = cpu_percent();
    let disk_pct = pct(disk_used, disk_total);
    let mem_pct = pct(mem_used, mem_total);
    let overall = if disk_pct > 92.0 || mem_pct > 95.0 {
        "critical"
    } else if disk_pct > 80.0 || mem_pct > 85.0 || cpu > 90.0 {
        "warning"
    } else {
        "healthy"
    };
    Ok(Json(json!({
        "status": overall,
        "cpu_percent": (cpu * 10.0).round() / 10.0,
        "memory": {
            "used_mb": mem_used / 1024 / 1024,
            "total_mb": mem_total / 1024 / 1024,
            "percent": (mem_pct * 10.0).round() / 10.0
        },
        "disk": {
            "used_mb": disk_used / 1024 / 1024,
            "total_mb": disk_total / 1024 / 1024,
            "percent": (disk_pct * 10.0).round() / 10.0
        },
        "network": {
            "rx_kbps": (rx_kbps * 10.0).round() / 10.0,
            "tx_kbps": (tx_kbps * 10.0).round() / 10.0
        },
        "uptime_secs": uptime_secs(),
        "database": {
            "status": "ok",
            "connections": state.pool.size()
        },
        "storage_health": if storage_healthy { "ok" } else { "warning" },
    }))
    .into_response())
}

pub async fn metrics(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let samples: Vec<_> = state.sys_samples.lock().unwrap().iter().cloned().collect();
    Ok(Json(json!({ "samples": samples })).into_response())
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    token_hash: String,
    user_id: i64,
    created_at: i64,
    expires_at: i64,
    ip: Option<String>,
    user_agent: Option<String>,
    device: Option<String>,
    browser: Option<String>,
    last_activity_at: Option<i64>,
    username: String,
    role: String,
}

/// Sessions considered suspicious: either unused for over fourteen days or
/// coming from an IP address that differs from the user's usual one.
async fn suspicious_sessions(state: &AppState) -> ApiResult<Vec<SessionRow>> {
    let now = chrono::Utc::now().timestamp();
    let rows: Vec<SessionRow> = sqlx::query_as(
        "SELECT s.token_hash, s.user_id, s.created_at, s.expires_at, s.ip, s.user_agent, \
         s.device, s.browser, s.last_activity_at, u.username, u.role \
         FROM sessions s JOIN users u ON u.id = s.user_id \
         WHERE s.expires_at > ?",
    )
    .bind(now)
    .fetch_all(&state.pool)
    .await?;
    // Dominant IP per user for comparison.
    let mut by_user: std::collections::HashMap<i64, std::collections::HashMap<String, i64>> =
        std::collections::HashMap::new();
    for r in &rows {
        if let Some(ip) = &r.ip {
            *by_user.entry(r.user_id).or_default().entry(ip.clone()).or_insert(0) += 1;
        }
    }
    Ok(rows
        .into_iter()
        .filter(|r| {
            let stale = r
                .last_activity_at
                .map(|t| now - t > 14 * 86400)
                .unwrap_or(false);
            let foreign = if let Some(ip) = &r.ip {
                by_user
                    .get(&r.user_id)
                    .map(|m| m.get(ip).copied().unwrap_or(0) < 2)
                    .unwrap_or(false)
            } else {
                false
            };
            stale || foreign
        })
        .collect())
}

pub async fn security_overview(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let now = chrono::Utc::now().timestamp();
    let day_ago = now - 86400;
    let failed_total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'login_failed' AND created_at >= ?",
    )
    .bind(day_ago)
    .fetch_one(&state.pool)
    .await?;
    let failed_rows: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT COALESCE(actor_name, 'unknown'), created_at, COALESCE(ip, '') \
         FROM audit_logs WHERE action = 'login_failed' AND created_at >= ? \
         ORDER BY created_at DESC LIMIT 50",
    )
    .bind(day_ago)
    .fetch_all(&state.pool)
    .await?;
    let max_attempts = super::settings::get_i64(&state.pool, super::settings::KEY_MAX_LOGIN_ATTEMPTS, 10).await;
    let window_start = now - 900;
    let lockouts: Vec<(String, i64)> = sqlx::query_as(
        "SELECT COALESCE(actor_name, 'unknown') AS actor, COUNT(*) AS c \
         FROM audit_logs WHERE action = 'login_failed' AND created_at >= ? \
         GROUP BY actor ORDER BY c DESC",
    )
    .bind(window_start)
    .fetch_all(&state.pool)
    .await?;
    let lockouts: Vec<(String, i64)> = lockouts.into_iter().filter(|(_, c)| *c >= max_attempts).collect();
    let suspicious = suspicious_sessions(&state).await?;
    let suspicious: Vec<_> = suspicious
        .iter()
        .map(|r| {
            json!({
                "token_hash": r.token_hash,
                "user_id": r.user_id,
                "username": r.username,
                "ip": r.ip,
                "device": r.device,
                "browser": r.browser,
                "last_activity_at": r.last_activity_at,
            })
        })
        .collect();
    let policies = json!({
        "max_login_attempts": max_attempts,
        "password_min_length": super::settings::get_i64(&state.pool, super::settings::KEY_PASSWORD_MIN_LENGTH, 8).await,
        "twofa_policy": super::settings::get(&state.pool, super::settings::KEY_TWOFA_POLICY).await,
    });
    Ok(Json(json!({
        "failed_total": failed_total,
        "failed_recent": failed_rows,
        "lockouts": lockouts,
        "suspicious_sessions": suspicious,
        "policies": policies,
    }))
    .into_response())
}

pub async fn revoke_suspicious(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let session = require_admin(&state, &headers).await?;
    let suspicious = suspicious_sessions(&state).await?;
    let mut count = 0u32;
    for s in &suspicious {
        let res = sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(&s.token_hash)
            .execute(&state.pool)
            .await?;
        count += res.rows_affected() as u32;
    }
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_SESSION_REVOKED,
        Some("session"),
        None,
        Some("suspicious"),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "revoked": count })),
    )
    .await?;
    Ok(Json(json!({ "revoked": count })).into_response())
}

const CRITICAL_ACTIONS: [&str; 12] = [
    "account_suspended",
    "account_deleted",
    "role_changed",
    "password_reset",
    "login_failed",
    "settings_changed",
    "share_revoked",
    "admin_action",
    "session_revoked",
    "twofa_enabled",
    "twofa_disabled",
    "account_activated",
];

pub async fn notifications(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let rows: Vec<(String, String, Option<String>, i64, String, Option<String>)> = sqlx::query_as(
        "SELECT COALESCE(actor_name, 'system'), action, COALESCE(target_name, ''), created_at, \
         COALESCE(status, 'success'), COALESCE(ip, '') \
         FROM audit_logs WHERE action IN (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
         ORDER BY created_at DESC, id DESC LIMIT 40",
    )
    .bind(CRITICAL_ACTIONS[0])
    .bind(CRITICAL_ACTIONS[1])
    .bind(CRITICAL_ACTIONS[2])
    .bind(CRITICAL_ACTIONS[3])
    .bind(CRITICAL_ACTIONS[4])
    .bind(CRITICAL_ACTIONS[5])
    .bind(CRITICAL_ACTIONS[6])
    .bind(CRITICAL_ACTIONS[7])
    .bind(CRITICAL_ACTIONS[8])
    .bind(CRITICAL_ACTIONS[9])
    .bind(CRITICAL_ACTIONS[10])
    .bind(CRITICAL_ACTIONS[11])
    .fetch_all(&state.pool)
    .await?;
    let items: Vec<_> = rows
        .into_iter()
        .map(|(actor, action, target, ts, status, ip)| {
            json!({
                "actor": actor,
                "action": action,
                "target": target,
                "created_at": ts,
                "status": status,
                "ip": ip,
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })).into_response())
}
