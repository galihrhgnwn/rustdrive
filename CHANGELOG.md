# Changelog

All notable changes to RustDrive are listed here, grouped by release version. The project follows feature-stage versions rather than strict semver.

## [Unreleased]

Changes merged after v0.9.0 that are pending the next release.

- Password recovery with single-use reset tokens, IP rate limiting, and
  session revocation on reset (2026-12-21).
- Unique sibling names enforced on create, rename, upload, copy, and restore.
- Background trash reaper that purges expired trashed items on a fixed interval
  (configurable via `RUSTDRIVE_TRASH_REAP_INTERVAL_SECS`).
- Folder download as a single ZIP archive, streamed from a temporary file.
- Share links: plain files redirect straight to the download, and audio/video
  shares render an inline player with HTTP range support for seeking.
- Email verification on signup: a one-time code is sent via Brevo and the
  account stays pending until verified; logging in while pending re-sends.
- Docker packaging: multi-stage Dockerfile plus docker-compose, default port
  6767, data volume, and a healthcheck.
- CI workflow building and testing on stable.

## [v0.1.0] - 2026-12-14

Multi-user file storage foundation.

- Secure registration and login with session cookies and CSRF protection.
- Upload and download files with a per-user storage quota.
- Token-based share links for public access to files.

## [v0.2.0] - 2026-12-14

UI hardening.

- Fix dropdown clipping on narrow screens.
- Rework the profile menu.
- Improve mobile responsiveness.

## [v0.3.0] - 2026-12-14

Account area.

- Profile customization with avatar upload.
- Account settings: change password, update username and email.

## [v0.4.0] - 2026-12-14

Built-in code editor.

- Syntax-highlighted code editor with line numbers.
- Folding and autocomplete addons included in the bundle.

## [v0.5.0] - 2026-12-14

Data features and richer sharing.

- Trash with restore and permanent purge.
- Favorites and recent lists.
- Version history for files.
- Storage usage overview.
- Share options: max downloads, expiry, optional password, download toggle.
- Automated tests for all new flows.

## [v0.6.0] - 2026-12-14

File manager UI expansion.

- Sidebar navigation and mobile bottom tabs.
- Grid/list view switcher and file info panel.
- Upload manager with live progress.
- Version history and protected share creation UI.

## [v0.7.0] - 2026-12-14

Create files and upload into folders.

- Create empty files from the web UI.
- Upload files directly into the open folder.
- Tests covering both flows.

## [v0.8.0] - 2026-12-14

Navigation redesign and polished interactions.

- URL-based routing with real URLs for every view and folder.
- Browser back/forward and deep-link support.
- Floating Action Button replacing the fixed new-folder and upload buttons.
- Consistent animations and reduced-motion support.
- Shared Links redesigned as compact cards.
- Copy link builds from the active origin with a clipboard fallback.
## [v0.9.0] - 2026-12-14

Admin console and user management.

- One-time initial administrator setup with Argon2id password hashing.
- Role-based access control: super_admin, admin and user, enforced in backend middleware.
- Clean migration removes legacy accounts and their physical blobs during first-time setup.
- Admin dashboard with live statistics and interactive time-range charts.
- User management: search, filter, sort, pagination, detail pages, edit, role change, password reset, suspend, activate, force logout and delete.
- Session monitoring with online/idle/offline status and per-session revocation.
- Storage overview: global usage, per-user usage, largest files and recent uploads.
- Shared links administration: search, copy and revoke.
- Append-only audit log with CSV export.
- System health page with CPU, memory, disk and network metrics.
- Security center listing failed logins and suspicious sessions.
- Application settings: registration toggle, maintenance mode, upload limits, quotas, allowed extensions, session TTL, password policy and sharing options.
- Administrators are redirected to the admin console automatically after login.
