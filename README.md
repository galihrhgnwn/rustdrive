# RustDrive

Self-hosted, Google Drive-like file storage built with Rust (Axum) + a lightweight vanilla JS frontend. Multi-user, secure, bilingual (EN/ID), dark/light mode.

## Features

- User accounts: register, login, logout (sessions are server-side and revocable)
- File upload/download with drag-and-drop, folders, rename, move, copy, delete
- Search across your files
- Unique sibling names enforced on create, rename, and upload; copies and restores auto-dedupe
- Trash with automatic background purge of expired items (retention configurable)
- Share links with optional download limit and expiry date
- Download a whole folder as a ZIP archive
- Email verification on signup with a one-time code via Brevo (optional)
- Per-user storage quota (default 5 GB, configurable per account)
- Dark/light/system theme toggle, English/Indonesian interface toggle
- Security: Argon2id password hashing, session cookies (HttpOnly + SameSite), CSRF tokens on every mutation, SQL parameter binding throughout, files stored under random UUID names, rate-limited auth endpoints

## Tech stack

| Layer | Choice |
|-------|--------|
| Backend | Rust + Axum 0.8 |
| Database | SQLite (WAL mode) via SQLx |
| Frontend | Vanilla JS SPA served as static files |
| Password hashing | Argon2id |
| File storage | `data/files/` on disk, random UUID blob names |

## Architecture

```mermaid
flowchart TD
    U[Browser SPA] -->|HTTP| R[Axum Router]
    A[Admin SPA] -->|HTTP| R
    R --> MW[Maintenance and policy middleware]
    MW --> H[API handlers<br/>auth, files, share, library, admin]
    H --> S[AppState]
    S --> DB[(SQLite<br/>metadata, sessions, settings)]
    S --> FS[(Disk blobs<br/>files, versions, avatars)]
    S --> LM[Rate limiter]
    S --> BG[Background tasks<br/>system sampler, trash reaper]
```

## Quick start

```bash
# Prerequisites: Rust toolchain (https://rustup.rs)
cargo build --release

# Run (data dir created automatically):
RUSTDRIVE_PORT=6767 RUSTDRIVE_DATA_DIR=./data ./target/release/rustdrive
```

Open http://localhost:6767 in a browser.

## Quick start with Docker

```bash
docker compose up -d --build
# open http://localhost:6767
```

Data persists in a named volume (`rustdrive-data`). To enable email OTP
verification, uncomment the `RUSTDRIVE_*` lines in `docker-compose.yml`.

## Configuration (environment variables)

| Variable | Default | Description |
|----------|---------|-------------|
| `RUSTDRIVE_PORT` | `6767` | HTTP listen port |
| `RUSTDRIVE_DATA_DIR` | `./data` | Directory for the SQLite DB and uploaded blobs |
| `RUSTDRIVE_ASSETS_DIR` | `./static` | Directory with `index.html`, `app.js`, `app.css` |
| `RUSTDRIVE_MAX_UPLOAD_MB` | `200` | Max single-upload size in MB |
| `RUSTDRIVE_COOKIE_SECURE` | `false` | Set `1`/`true` when serving behind HTTPS |
| `RUSTDRIVE_SESSION_TTL_HOURS` | `720` | Session lifetime in hours (default 30 days) |
| `RUSTDRIVE_TRASH_RETENTION_DAYS` | `30` | Days to keep trashed files before they are purged automatically |
| `RUSTDRIVE_TRASH_REAP_INTERVAL_SECS` | `3600` | Interval in seconds between background trash reaper sweeps |
| `RUSTDRIVE_EMAIL_VERIFICATION_ENABLED` | `false` | Require a one-time code sent to the email on signup |
| `RUSTDRIVE_BREVO_API_KEY` | (none) | Brevo transactional email API key used to deliver verification codes |
| `RUSTDRIVE_MAIL_FROM_NAME` | `RustDrive` | Sender name on verification emails |
| `RUSTDRIVE_MAIL_FROM_EMAIL` | `noreply@example.com` | Verified sender address on the Brevo account |

## Running behind a reverse proxy (recommended)

Run the server on a loopback port and terminate TLS at nginx/Caddy.
Set `RUSTDRIVE_COOKIE_SECURE=1` so session cookies only travel over HTTPS.

Example nginx snippet:

```nginx
server {
    listen 443 ssl;
    server_name drive.example.com;
    # ssl_certificate ...; ssl_certificate_key ...;

    client_max_body_size 210m;

    location / {
        proxy_pass http://127.0.0.1:6767;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

## Development

```bash
cargo test          # runs the full API test suite
cargo build         # debug build
```

The integration tests in `tests/api_test.rs` spin up a server against a temporary data directory and cover: auth flows, CSRF enforcement, SQL injection rejection, rate limiting, quota enforcement, folder cycles, sharing expiry/download limits.

## Project layout

```
src/
  main.rs        entry point
  lib.rs         router + server setup
  config.rs      env config
  auth.rs        register/login/logout/sessions/CSRF
  files.rs       upload/download/folders/rename/move/copy/delete/search
  share.rs       public share pages + download links
  models.rs      DB row structs + DTOs
  db.rs / state.rs  pool + schema + app state
  error.rs, http_util.rs, ratelimit.rs, security.rs  helpers
static/
  index.html, app.css, app.js   frontend SPA
tests/
  api_test.rs    integration tests
data/            created at runtime (DB + blobs)
```

## License

MIT
