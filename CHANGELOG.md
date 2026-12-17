# Changelog

All notable changes to **微光阅读 · Glow Reading** are documented in this file.

## [Unreleased]

### Added & Improved (2026-12-17, healing radio + UI revamp)

- **Eight new WebGL2 healing scenes** (`web/src/radio/shaders/healing.ts`, `web/src/radio/scenes.ts`): `aurora_veil` 极光帷幕 · `firefly_glade` 萤火林间 · `mist_shafts` 晨雾光束 · `snowfall_hush` 落雪无声 (re-uses the rain pane's persistent wipe mask, so a finger wipes the frost) · `sakura_drift` 樱落 · `ink_wash_hills` 水墨远山 · `tide_lull` 潮汐 · `jellyfish_drift` 深海水母. Every scene is a single full-screen fragment program over the mipmapped backdrop (no new texture, framebuffer or uniform block), with a cheap path for software rasterisers (`lowSpecStage()`), a Canvas2D stand-in, reduced-motion stills that look complete on their own, and a 24 px feather around the lyric card so the text always wins.
- **The effect is the hero again**: the "media-first" doctrine that thinned every scene to a veil over a station picture is reversed. A real picture now yields (dimmed, slightly desaturated, softened by the `mist` slider) while rain drops, embers, fluted glass, point clouds and the new healing scenes render at full strength. This restores the look the rain pane had before the performance work and is the single biggest change in this release.
- **A paused radio keeps breathing**: pausing the audio no longer freezes the stage into a still. The window animates at 45 % time scale and repaints at ~20 fps (audio reactivity is off, the video backdrop stays paused); reduced motion, the freeze toggle, a parked stage and a hidden page still stop everything.
- **GPU back-pressure**: the renderer fences every frame (`fenceSync` + `clientWaitSync`) and never queues a new frame while the previous one is still in the pipeline, so a slow or software rasteriser can no longer accumulate a command backlog that stalls the WebView.
- **Console**: the scene list is grouped (治愈窗景 / 粒子与光) and scrolls on its own, so the sliders stay reachable with 24 presets.
- **Reader ambient light**: a slow window light drifts over the paper edges (`#ambient-light`); the reading column stays untouched and the animation is disabled under reduced motion.

### Fixed

- **Flat radio stage**: station artwork no longer suppresses the scene (see above); the rain pane carries its full drop field, fog and water relief again, `hearth_ember` keeps its plume and hearth wash, `moonlit_caustics` keeps its fluted glass, and the point cloud keeps 72 % of its points.
- **Scene ids** are registered in every place that matters (`RadioSceneKind`, `resolveRadioScene`, `valid_radio_scene`, the console, i18n and the Canvas2D fallback), and the renderer's point-cloud guard now routes any registered single-pass scene away from the dust preset.

### Added & Improved
- **Pure Glass Stage + Glass Chrome (Mineradio-inspired design language)**: The Radio stage is now pure by default — new `pure` backdrop (near-black pane, one soft lamp glow, slow diagonal glass sheen, sub-pixel grain) and the whole chrome (lyric card, right toolbar, FM ribbon, top pills, console, hint) shares one glass recipe with a per-surface inline SVG displacement filter that produces real RGB chromatic dispersion at the bevel (`web/src/radio/glass.ts`). Design/interaction analysis and the licence note live in `docs/MINERADIO_VISUAL_ANALYSIS.md`; no Mineradio code or assets were copied.
- **Point Cloud Stage with 11 Built-In Presets** (`web/src/radio/shaders/pointCloud.ts`, 36,864 instanced additive quads): `dust_particles` 星尘 (sparse field + one slow dust current) · `cover_mosaic` 封面粒子 (the backdrop rebuilt from points on a dimmed stage) · `star_river` 星河 (five crisp ribbons) · `eclipse_halo` 月蚀圣环 · `neon_drizzle` 雨幕霓虹 · `prism_flock` 折光蝶群 · `abyssal_bloom` 深海绽放 · `sonic_topography` 音域回响 · `vinyl_orbit` 唱片 · `tunnel_drum` 滚筒 · `planet` 星球, plus `pure_glass` 虚空. Switching presets morphs the same cloud (~0.9 s, wall-clock based), pointer movement adds parallax and a repulsion ripple, and everything is driven by the audio telemetry. The vinyl and planet presets park themselves left of the lyric card so their focal part is never hidden behind it.
- **Station "Auto" Mapping**: `随台自动` now picks `vinyl_orbit` for 本地磁带电台 (`local-tape-fm`) and `planet` for 深空助眠 (`deep-space-sleep`); custom stations hash across all nine non-media presets (Rust `station_default_scene` and the WebView `SCENE_POOL` stay in lock-step).
- **Preset Card Grid, Hotkeys & Density Tiers**: the console opens with a 2-column grid of 16 scene cards (`auto` + 15 presets, name + one-line description); `[` / `]` cycle scenes, `G` toggles glass dispersion, and particle density has three tiers (细腻 / 均衡 / 节能) persisted in `localStorage`.
- **Low-Spec Doctrine for the Glass**: software rasterisers (SwiftShader / llvmpipe), `prefers-reduced-motion`, a struggling render governor (`renderScale < 0.8`) and the user's own choice all fall back to the plain frosted filter; while the doctrine holds the dispersion toggle is disabled and the pressed state always shows the mode that is really on screen. `getDebugSnapshot().softwareGl` reports the detection.
- **Rain Glass Rewritten as a Faithful "Heartfelt" Port** (`web/src/radio/shaders/rainGlass.ts`): The Radio rain scene now reproduces the Shadertoy classic instead of the previous flat bokeh discs. Lingering beads (`40x40` hashed grid), two scrolling layers of drops that linger, gather and slide (`Saw` timing) with tapered wiped trails and leftover beads, a cheap finite-difference refraction normal, and mip-filtered drop interiors (no sawtooth aliasing at the rim). Fog is a continuous mip-LOD blur that drops, trails and finger wipes cut clean through; the milky veil, grey mist tint and micro-bead noise that made the pane look dirty are gone. Slider mapping: `intensity -> rain amount`, `mist -> fog`, `refraction -> distortion`, with audio only nudging the rain amount (WCAG 2.3.1 safe).
- **Dual-Tone Light Field** stays available as a backdrop, now as two low washes of light over the pure stage's near-black floor with a thin specular seam (light behind smoked glass) instead of two opaque fills; uploaded images / MP4 are shown as authored (no colour cast, no dimming veil). "Clear custom backdrop" and backdrop-load failures now fall back to the pure glass stage.
- **Canvas2D Fallback Parity**: The no-WebGL fallback draws the same pure stage / light field and a simplified point cloud for every preset.

### Fixed
- **Dirty Particle Look**: the old `dust_particles` scene painted the backdrop as 19,200 translucent discs plus large bokeh over the photo; `hearth_ember` and `moonlit_caustics` lost their brown haze, bokeh discs and grey flute bands. All three are now fine additive points / thin filaments on a clean stage, and the fluted-glass refraction of `moonlit_caustics` only engages when a real image or video sits behind the pane (on the pure stage it produced dirty vertical bands).
- **Muddy Fluid Backdrop**: the dual-tone fluid painted two opaque fills, so the glass chrome in front of it turned into a flat tinted slab; it is now a dark light field under the same near-black floor as the pure stage.
- **Console Overlap**: the fx console is vertically centred between the top bar and the FM ribbon instead of covering the top-right pills.
- **Slow-Machine Robustness**: the video backdrop readiness probe grew from 3s to 10s (a blocked main thread no longer discards a valid MP4), software rasterisers draw a thinned point cloud without dispersion (frame time on par with the other scenes), and the first-entry hint stays 5s so it can actually be read. The  Playwright project timeout is 300s for software-GL machines.
- **Black Frame After Governor Resize**: Changing the adaptive render scale cleared the WebGL drawing buffer without repainting; the frame is now redrawn immediately. Extremely slow frames (software GL) converge to a lower scale in a few frames instead of twenty.

### Fixed (2026-12-09, radio stage polish)

- **Upside-down backdrops**: every station / custom image backdrop was uploaded upside down. `UNPACK_FLIP_Y_WEBGL` is ignored for `ImageBitmap` sources, so the flip now happens at decode time (`createImageBitmap(blob, { imageOrientation: 'flipY' })`, with a flipped-canvas fallback). Covered by a new Playwright regression (`station artwork is drawn upright`) that renders a half-white / half-black probe and asserts the top of the stage shows the top of the picture.
- **Media-first stage**: when a real picture or video is the backdrop the artwork is now the hero. The stage is no longer dimmed to 20% behind point presets; the point cloud thins into a sparse veil; `hearth_ember` keeps a low, sparse plume and drops its brown wash; `moonlit_caustics` drops the blocky fluted-glass bands; `rain_glass` carries fewer drops and almost no steam. The lyric card is desaturated into smoked glass instead of a colour smear, and the top pills / FM ribbon stay legible on bright daytime artwork.
- **First click on 电台**: the radio WebView is pre-warmed ~0.9s after launch, and while it warms up the app shows a new-version boot stage instead of the legacy GPUI radio page. The WebView is parked off-screen (never hidden) so revealing it no longer flashes a black frame, and the stage assets are served with `Cache-Control: no-store` so an updated binary can never show a stale page.
- **Chrome harmony**: the FM ribbon is now a slim glass pill with a bare ruler dial, the idle top bar keeps its controls readable, and the pills / ribbon carry a smoked tint plus a soft text shadow.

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
