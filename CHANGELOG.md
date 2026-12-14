# Changelog

All notable changes to RustDrive are listed here, grouped by release version. The project follows feature-stage versions rather than strict semver.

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
- Revoke confirmation, loading skeletons and retry-on-error states.
