//! Admin dashboard: headline statistics and time-series analytics.
//!
//! Every number comes from the live database. The `range` query parameter
//! selects the chart window (24h, 7d, 30d, 90d or all time).

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiResult;
use crate::state::AppState;

use super::require_admin;

#[derive(Deserialize, Default)]
pub struct DashboardParams {
    range: Option<String>,
}

struct SeriesBucket {
    ts: i64,
    value: f64,
}

/// Divide a time range into aligned buckets and return (start, seconds per
/// bucket, count). Unknown ranges fall back to 12 monthly buckets.
fn bucket_plan(range: &str, now: i64) -> (i64, i64, usize) {
    match range {
        "24h" => (now - 24 * 3600, 3600, 24),
        "7d" => (now - 7 * 86400, 86400, 7),
        "30d" => (now - 30 * 86400, 86400, 30),
        "90d" => (now - 90 * 86400, 86400, 90),
        _ => (now - 12 * 30 * 86400, 30 * 86400, 12),
    }
}

fn fill_series(
    buckets: usize,
    start: i64,
    step: i64,
    rows: &[(i64, f64)],
) -> Vec<SeriesBucket> {
    let mut out: Vec<SeriesBucket> = (0..buckets)
        .map(|i| SeriesBucket {
            ts: start + (i as i64) * step,
            value: 0.0,
        })
        .collect();
    for (b, v) in rows {
        if *b >= 0 && (*b as usize) < buckets {
            out[*b as usize].value = *v;
        }
    }
    out
}

fn cumulative(series: Vec<SeriesBucket>) -> Vec<SeriesBucket> {
    let mut acc = 0.0;
    let mut out = series;
    for s in out.iter_mut() {
        acc += s.value;
        s.value = acc;
    }
    out
}

pub async fn overview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<DashboardParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let now = chrono::Utc::now().timestamp();
    let range = params.range.as_deref().unwrap_or("7d");
    let (start, step, buckets) = bucket_plan(range, now);

    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await?;
    let active_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE status='active'")
        .fetch_one(&state.pool)
        .await?;
    let total_files: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM nodes WHERE kind='file' AND deleted_at IS NULL",
    )
    .fetch_one(&state.pool)
    .await?;
    let total_folders: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM nodes WHERE kind='folder' AND deleted_at IS NULL",
    )
    .fetch_one(&state.pool)
    .await?;
    let total_storage_used: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(quota_used), 0) FROM users",
    )
    .fetch_one(&state.pool)
    .await?;
    let total_shared_links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM shares")
        .fetch_one(&state.pool)
        .await?;
    let total_downloads: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(download_count), 0) FROM shares",
    )
    .fetch_one(&state.pool)
    .await?;
    let total_uploads: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'file_upload'",
    )
    .fetch_one(&state.pool)
    .await?;

    // Registrations per bucket.
    let reg_rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT ((created_at - ?) / ?) AS b, COUNT(*) FROM users \
         WHERE created_at >= ? GROUP BY b",
    )
    .bind(start)
    .bind(step)
    .bind(start)
    .fetch_all(&state.pool)
    .await?;
    let reg_rows: Vec<(i64, f64)> = reg_rows
        .iter()
        .map(|(b, c)| (*b, *c as f64))
        .collect();
    let registrations = fill_series(buckets, start, step, &reg_rows);

    // Storage added per bucket, then made cumulative.
    let storage_rows: Vec<(i64, Option<i64>)> = sqlx::query_as(
        "SELECT ((created_at - ?) / ?) AS b, SUM(size_bytes) FROM nodes \
         WHERE kind='file' AND deleted_at IS NULL AND created_at >= ? GROUP BY b",
    )
    .bind(start)
    .bind(step)
    .bind(start)
    .fetch_all(&state.pool)
    .await?;
    let storage_rows: Vec<(i64, f64)> = storage_rows
        .iter()
        .map(|(b, s)| (*b, s.unwrap_or(0) as f64))
        .collect();
    let storage_used = cumulative(fill_series(buckets, start, step, &storage_rows));

    // Upload and download activity per bucket from audit logs.
    let act_rows: Vec<(i64, String, i64)> = sqlx::query_as(
        "SELECT ((created_at - ?) / ?) AS b, action, COUNT(*) FROM audit_logs \
         WHERE created_at >= ? AND action IN ('file_upload', 'file_download') \
         GROUP BY b, action",
    )
    .bind(start)
    .bind(step)
    .bind(start)
    .fetch_all(&state.pool)
    .await?;
    let mut uploads = fill_series(buckets, start, step, &[]);
    let mut downloads = fill_series(buckets, start, step, &[]);
    for (b, action, count) in &act_rows {
        let v = *count as f64;
        if *b >= 0 && (*b as usize) < buckets {
            if action == "file_upload" {
                uploads[*b as usize].value = v;
            } else {
                downloads[*b as usize].value = v;
            }
        }
    }

    // Daily active users: distinct actors with activity per bucket.
    let daily_rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT ((created_at - ?) / ?) AS b, COUNT(DISTINCT actor_user_id) FROM audit_logs \
         WHERE created_at >= ? AND actor_user_id IS NOT NULL GROUP BY b",
    )
    .bind(start)
    .bind(step)
    .bind(start)
    .fetch_all(&state.pool)
    .await?;
    let daily_rows: Vec<(i64, f64)> = daily_rows
        .iter()
        .map(|(b, c)| (*b, *c as f64))
        .collect();
    let daily_active = fill_series(buckets, start, step, &daily_rows);

    // Storage distribution per user.
    let dist: Vec<(String, i64)> = sqlx::query_as(
        "SELECT username, quota_used FROM users ORDER BY quota_used DESC LIMIT 10",
    )
    .fetch_all(&state.pool)
    .await?;
    let distribution: Vec<_> = dist
        .iter()
        .map(|(u, b)| json!({ "username": u, "bytes": b }))
        .collect();

    let to_json = |s: &[SeriesBucket]| -> Vec<serde_json::Value> {
        s.iter()
            .map(|b| json!({ "ts": b.ts, "value": b.value }))
            .collect()
    };

    Ok(Json(json!({
        "stats": {
            "total_users": total_users,
            "active_users": active_users,
            "inactive_users": total_users.saturating_sub(active_users),
            "total_files": total_files,
            "total_folders": total_folders,
            "total_storage_used": total_storage_used,
            "total_shared_links": total_shared_links,
            "total_downloads": total_downloads,
            "total_uploads": total_uploads,
        },
        "series": {
            "registrations": to_json(&registrations),
            "storage_used": to_json(&storage_used),
            "uploads": to_json(&uploads),
            "downloads": to_json(&downloads),
            "daily_active": to_json(&daily_active),
            "distribution": distribution,
        },
        "range": range,
    }))
    .into_response())
}
