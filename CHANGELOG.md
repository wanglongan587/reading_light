# Changelog

All notable changes to **微光阅读 · Glow Reading** are documented in this file.

## [2.1.0] - 2026-12-03

### Added & Improved
- **CJK Typography Clarity & WCAG AA Contrast**: Eliminated sub-11px UI text across the desktop GPUI shell, upgraded font weights/contrast on light themes, made custom theme switcher scrollable, and synchronized full ZH-CN / EN-US localization across theme descriptions, reading spaces, and WebView Zen bar `aria-label`s.
- **Native Micro-Interactions & Focus Ergonomics**: Refined GPUI modal backdrop occlusion (`.occlude()`), pointer tracking scope for companions, and WebView Zen mode focus bars (`inert`/`hidden` outside focus mode, button-only `pointer-events`, edge re-entry reset, `F6`/`Alt+Z` keyboard entry, and `reduced_motion` support).
- **Bridge Contract SSOT & Type Safety**: Single-source-of-truth Rust ↔ TypeScript bridge definitions (`ZenAction`, `search_id`, `cancelled`) generated via `ts-rs`.

### Fixed
- **WebView2 & Reflow Reliability**: Deferred reflows and iframe style injection when the reader WebView is hidden (`document.hidden` / `0x0`), remounted `epub.js` renditions cleanly across `paginated` ↔ `scrolled` mode switches, anchored `ContinuousViewManager` scroll positions on remount, and added transient srcdoc stall recovery.
- **Synchronous Search Cancellation**: Propagated whole-book search cancellation (`search_id` + `cancelled`) from both host commands and reader keyboard turns so the desktop search button re-enables immediately without closing the drawer.
- **CI, Packaging & Smoke Hardening**: Added Linux `.deb` + Windows NSIS installer packaging, deterministic `glow-e2e` loopback/restart integration tests, and dual-path (wide + narrow) Windows native smoke verification.

## [2.0.0] - 2026-11-28

Glow Reading 2.0 is a ground-up evolution into a complete **Local-First Healing Reading Sanctuary** across Windows, macOS, and Linux, backed by SQLite + FTS5, Zero-Knowledge E2EE Sync, multi-format eye-care reflow, and a shared mobile companion FFI core.

### Added

#### Architecture & Local-First Storage (Phase 0)
- **SQLite (WAL) + FTS5 Persistence (`glow.db`)**: Seamless automatic migration from legacy `state.json` (preserving `state.json.v1.bak`), storing books, colored highlights, bookmarks, mood/echo journal entries, reading sessions, and full-text memory index (CJK Bigram + BM25).
- **Strict Secret Isolation (`secrets.json`)**: AI API keys, GitHub sync tokens, and E2EE recovery passphrases stay strictly on-device and never enter `glow.db`, sync snapshots, backups, or diagnostic reports.
- **Compliance & Asset Hygiene**: Removed all third-party IP/brand names, unverified TTS endpoints, and third-party radio URLs in favor of 100% original / verified public-domain content and procedural audio synthesis.
- **Modular Desktop Architecture**: Refactored the desktop GPUI app into focused submodules (`crates/desktop/src/app/*`) and added cross-platform release pipelines (Windows ZIP/NSIS + Authenticode, macOS arm64/x86_64 DMG + Developer ID/Notarization, Linux x64 `.tar.gz`, and `latest.json` update manifest).

#### V1.0 Core Experience (Phase 1)
- **3-Axis Calm Information Architecture & 30s Onboarding**: Gentle first-run guide with theme/soundscape sampling and zero account wall.
- **10-Book Built-In Public Classics Shelf (微光公版馆) + OPDS 1.2**: Ready-to-read classical and original works with mood/category filters, plus OPDS 1.2 open catalog support (Calibre / Komga / Kavita).
- **Margin Footnotes & Cross-Book Memory Recall**: Offline literary/philosophical dictionary (expanded to **112 entries**) + local SQLite FTS5 cross-book memory resonance.
- **Anti-Anxiety Journal, Completion Ceremony & Theme Previews**: Monthly quiet reading calendar (no streak guilt), Cross-Time Rediscovery postcards, HD completion ticket PNG export, journal privacy lock, and safe `.glowtheme` pre-import preview with WCAG contrast check.

#### V1.5 Reading Ecosystem (Phase 2)
- **Pure-Rust Multi-Format Reflow Engine**: Native import for **EPUB, TXT (UTF-8 / GB18030), Markdown, HTML, Word (`.docx`), and PDF (`.pdf`)** with `FlateDecode`, `ToUnicode` CMap, UTF-16BE metadata, **academic two-column layout detection & natural reading-order reflow**, repeated running header/footer stripping, and heading-aware chapter splitting.
- **Slow-Read Inbox**: Distraction-free web article clipper, RSS 2.0 / Atom 1.0 subscriptions, offline curated demo feed, and selective **Weekend Slow-Read Digest** EPUB compiler.
- **Knowledge Export & Custom Covers**: One-click export to **Obsidian Vault**, single-book Markdown, and **Notion CSV**, plus custom book cover replacement.
- **Full ZH-CN / EN-US Bilingual UI**: Instant language switching across shelf, reader, drawers, journal, settings, modals, and WebView selection toolbar.

#### V2.0 Deep Privacy, Resilience & Mobile Core (Phase 3)
- **Zero-Knowledge E2EE Multi-Device Sync**: Lossless 3-way merge (with deletion tombstones) over **GitHub Private Repo** or **Local Sync Folder** (iCloud / OneDrive / Jianguoyun / Syncthing), encrypted locally via `PBKDF2-HMAC-SHA256` (150,000 iterations) + `AES-256-GCM` with 24-character recovery key (`GLOW-XXXX-XXXX-XXXX-XXXX`), sanitized commit messages, and downgrade protection.
- **Local Health Diagnostics & Encrypted Full Backup Center**: `PRAGMA quick_check`, FTS5 index rebuild, `VACUUM` + orphan folder cleanup, portable `.glowbackup` full archive export/lossless restore (auto-encrypted when recovery key is set), and zero-PII sanitized diagnostics `.json`.
- **Mobile Companion C-ABI FFI Bridge (`crates/mobile-ffi`)**: Zero-extra-dependency panic-safe C-ABI + JSON-Envelope library (`rlib` / `cdylib` / `staticlib`) with `include/glow_mobile.h` for iOS (Swift), Android (Kotlin/JNI), and Flutter (`dart:ffi`).
- **Pre-Release Polish**: On-demand quiet update checker (`latest.json`, HTTPS-verified, zero startup nag, zero telemetry), bilingual Keyboard Shortcuts Cheat-Sheet (`Ctrl+/` / `⌘+/` / `F1` / sidebar `?`), and strict `cargo clippy --workspace --all-targets -- -D warnings` CI enforcement.

### Upgrade Notes (from v0.1.5)
- Existing v0.1.5 users keep all books, highlights, and journal notes automatically on first launch (`state.json` is migrated into `glow.db` and backed up to `state.json.v1.bak`).
- Recommended: after upgrading, open **Settings → Local Health Diagnostics & Full Backup Center** to export a `.glowbackup` snapshot and optionally generate a Zero-Knowledge E2EE recovery key.

## [0.1.5] - Initial Desktop Preview
- Initial GPUI Kit + `epub.js` desktop reader prototype with local shelf, themes, ambient soundscapes, and JSON state storage.
