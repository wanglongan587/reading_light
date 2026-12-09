# Design System: 微光阅读 · Glow Reading

> **Status**: Single Source of Truth (`v2.2` Redesign Baseline)  
> **Scope**: GPUI Native Desktop Shell (`crates/desktop/src/app/`) + Embedded WebView Reader (`web/src/`) + Core Theme Tokens (`crates/core/src/model.rs`)  
> **Languages**: Simplified Chinese (`zh-CN`, primary) & English (`en-US`, full parity)

---

## 1. Visual Theme & Atmosphere

**Design Philosophy**: *"When the window opens, the outside world goes quiet."*  
Glow Reading is a calm, tactile, local-first private reading study — not a flashy AI dashboard, not a noisy media portal, and not a gamified habit tracker. The visual craft draws from fine uncoated book paper, soft daylight shifting toward a warm desk lamp, architectural Japanese/Nordic stationery, and Swiss-editorial typographic restraint. Every pixel exists to protect reading flow; chrome retreats until invited.

### Taste Calibration Spectrum
- **Density — `4 / 10` (Calm Daily Study)**: Generous margins, scannable breathing room around books and notes, and uncluttered toolbars. Never "Cockpit Dense" and never marketing-site sparse.
- **Variance — `3 / 10` (Quietly Structured)**: Predictable, restful spatial anchors across Study, Reader, and Journal so long reading sessions require zero reorientation. Asymmetric emphasis is reserved only for editorial moments (e.g., Vinyl Turntable + Broadcast Note in Late-Night Radio, or Quote Cards / Completion Tickets).
- **Motion — `3 / 10` (Restrained Tactile Ease)**: Brisk, weighty state feedback (`140–200ms`) when the reader touches a control, opens a drawer, or turns a page. **Strictly `0 FPS` at rest.** Organic ambient motion is allowed only during active audio playback (visible turntable/level indicator) or active 4-7-8 breathing sessions.

---

## 2. Color Palette & Roles

### Core Color Laws
1. **Single Accent Discipline**: Each Glow Space exposes **at most 1 functional accent color** with **HSL saturation strictly below 80%** (calibrated between `29%` and `69%`).
2. **Zero Pure Black, Zero AI Neon**: Pure black (`#000000`), high-saturation neon purple/magenta (`#9B87FF`, `#A855F7`), iridescent rainbow borders, and neon outer-glow shadows are **permanently banned**.
3. **Guaranteed Contrast Floors (WCAG 2.1)**:
   - Reading & UI Primary Text (`text` on `paper`): **`>= 7.0:1` (WCAG AAA)** — calibrated `12.5:1 – 14.1:1` across all 9 built-in spaces.
   - Secondary / Muted Text (`muted` on `paper`): **`>= 4.5:1` (WCAG AA)** — calibrated `6.4:1 – 8.1:1`.
   - Accent Text & Primary Buttons (`accent` on `paper` AND `accent` on `background`): **`>= 4.5:1` (WCAG AA)**; text inside solid `accent` fills MUST always use `paper` (never hardcoded `#FFFFFF`).
   - Non-Text UI Boundaries (input borders, focus rings, scrollbar thumbs, active tracks): **`>= 3.0:1` (WCAG 1.4.11)**.
4. **Unified Luminance Detection**: Light vs. dark polarity MUST be computed identically across Rust (`glow-core` / GPUI) and TypeScript (`web/src/`) via WCAG relative luminance (`L < 0.179` ⇒ dark). Comparing packed RGB integers (`<= 0x606060` or `> 0x808080`) is banned.

### 2.1 Flagship Light Space — 晴空旧书房 (`forest` · Sunlit Study, Default)
- **Sky Wash Backdrop** (`#DCEBF8`) — Root app window canvas, subtle window framing behind surfaces
- **Porcelain Paper** (`#F8FCFF`) — Reading page, sidebar surface, book cards, modal sheets
- **Deep Ink Navy** (`#1A324C`) — Primary text and headlines (`12.69:1` on paper)
- **Slate Mist** (`#425F7D`) — Secondary descriptions, chapter metadata, form labels (`6.43:1` on paper)
- **Architectural Blue** (`#1F66A6`) — Singular accent for primary CTA, active nav bar, links, and focus rings (`5.80:1` on paper, `4.92:1` on backdrop, `68.5%` sat)
- **Whisper Structural Line** (`rgba(26, 50, 76, 0.12)`) — `1px` dividers and card hairlines
- **Input Field Border** (`#6B7F94`) — Resting text input/textarea border (`4.00:1` on paper, `3.40:1` on backdrop)

### 2.2 Redesigned Sanctuary Dark Space — 月夜星砂 (`prism` · Moonlit Slate)
> *Replaces the legacy dark-slate + neon-purple "Starlight Prism" aesthetic while retaining persisted theme `id: "prism"` for seamless backward compatibility. All cursor trails, spotlight beams, rainbow strips, and click ripples are removed.*

- **Midnight Harbor** (`#0F151E`) — Root dark window canvas (never `#000000`)
- **Deep Slate Paper** (`#161F2B`) — Reading page, sidebar surface, card and modal fill
- **Moonlight Ivory** (`#E7EDF5`) — Primary text (`14.09:1` on paper)
- **Silver Ash** (`#9BA9BC`) — Secondary copy and metadata (`6.95:1` on paper)
- **Moonlit Steel Blue** (`#7FA9CE`) — Singular calm accent for CTAs, active tabs, and focus rings (`6.69:1` on paper, `7.39:1` on backdrop, `44.6%` sat)
- **Night Structural Line** (`rgba(231, 237, 245, 0.12)`) — `1px` structural hairline
- **Dark Input Border** (`#64788E`) — Resting input/textarea border (`3.65:1` on paper)

### 2.3 Complete Calibrated 9-Space Matrix (`crates/core/src/model.rs`)
Every built-in space stays within one cohesive temperature family (no warm/cool gray drift) and passes all WCAG AA/AAA & `< 80%` saturation checks:

| Theme `id` | Display Name (ZH / EN) | Backdrop | Paper | Primary Ink | Muted Text | Accent (Sat `< 80%`) | Ink/Paper CR | Accent/Bg CR |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `forest` | 晴空旧书房 · Sunlit Study | `#DCEBF8` | `#F8FCFF` | `#1A324C` | `#425F7D` | `#1F66A6` (68.5%) | `12.69:1` | `4.92:1` |
| `paper` | 素纸晨光 · Morning Paper | `#ECEAE4` | `#FFFCF6` | `#2E2B27` | `#5C554D` | `#8A5E3B` (40.1%) | `13.75:1` | `4.66:1` |
| `totoro` | 夏风樟树下 · Camphor Shade | `#E1ECDF` | `#F9FCF6` | `#1F3626` | `#405C48` | `#336E47` (36.6%) | `12.57:1` | `4.99:1` |
| `spirited` | 浅海晚风号 · Evening Tide | `#F3E4DE` | `#FFF9F5` | `#3B2427` | `#634549` | `#A8443C` (47.4%) | `13.71:1` | `4.77:1` |
| `howl` | 山谷秘密花园 · Meadow Breeze | `#EAE6F5` | `#FCFBF7` | `#2B2740` | `#514B6D` | `#5F5196` (29.9%) | `13.83:1` | `5.52:1` |
| `kiki` | 海港烘焙屋 · Harbor Bakery | `#F4E9D8` | `#FFFDF7` | `#3B2A1E` | `#634C3A` | `#9F5027` (60.6%) | `13.44:1` | `4.79:1` |
| `night` | 静夜台灯 · Night Lamp | `#111C1A` | `#192825` | `#E8EFEA` | `#9FB8AF` | `#6BC29E` (41.6%) | `13.10:1` | `8.16:1` |
| `lantern` | 雨夜灯笼巷 · Lantern Alley | `#15121D` | `#201B26` | `#F5E9D6` | `#C4B09D` | `#D99852` (64.0%) | `14.05:1` | `7.54:1` |
| `prism` | 月夜星砂 · Moonlit Slate | `#0F151E` | `#161F2B` | `#E7EDF5` | `#9BA9BC` | `#7FA9CE` (44.6%) | `14.09:1` | `7.39:1` |

*Late-Night Radio Sanctuary Mode* uses a dedicated warm-dark walnut surface (`#16110E`) with **Warm Lamp Amber** (`#D9944E`, `7.40:1` contrast, `64.7%` sat) and off-white parchment copy (`#F4EBDD`).

### 2.4 Semantic, Status & Highlight Ink Tokens (Polarity-Aware)
Never reuse a single light-mode hex across light and dark spaces.

| Semantic Role | Light Space Token | Dark Space Token | Functional Role |
| :--- | :--- | :--- | :--- |
| **Danger / Destructive** | **Brick Terracotta** (`#B43D2C`, `5.59:1`) | **Soft Coral Clay** (`#E68A82`, `6.07–6.68:1`) | Delete confirmations, validation errors, failed states |
| **Success / Verified** | **Moss Pine** (`#2B6B4A`, `6.16:1`) | **Celadon Leaf** (`#78C29B`, `7.28–8.02:1`) | WCAG pass, sync healthy, backup completed |
| **Warning / Caution** | **Ochre Umber** (`#8D551A`, `5.91:1`) | **Warm Honey** (`#DFAC60`, `7.44–8.19:1`) | Unsaved changes, approaching character limit, non-fatal alerts |
| **Input Field Border** | Cool `#6B7F94` / Warm `#7B736A` (`>= 3.4:1`) | Slate `#64788E` (`>= 3.37:1`) | Visible resting boundaries for inputs, textareas, switches |
| **Highlight · Amber** (`amber`) | **Warm Ochre** (`#9E5E16`, `5.01:1`) | **Candle Gold** (`#E0A854`, `7.22:1+`) | Warm literary annotation ink (`fill-opacity: 0.24` light / `0.30` dark) |
| **Highlight · Sage** (`sage`) | **Forest Sage** (`#2C7352`, `5.53:1`) | **Dew Mint** (`#6CC096`, `7.01:1+`) | Calm insight / nature reflection ink |
| **Highlight · Rose** (`rose`) | **Dried Rose** (`#AF4556`, `5.35:1`) | **Blush Clay** (`#DF8A97`, `5.99:1+`) | Emotional resonance ink |
| **Highlight · Dusk** (`prism` key) | **Indigo Slate** (`#4D5E91`, `6.12:1`) | **Periwinkle Mist** (`#92A8D6`, `6.41:1+`) | Replaces neon purple `#A855F7` while preserving persisted highlight key |

*Public Domain Catalog book cards* MUST derive their card accent from the active space's palette or use polarity-adapted dark-safe tints (never rendering hardcoded light-mode hexes directly on dark paper).

---

## 3. Typography Rules

### 3.1 Font Family Architecture (Maximum 2 Families)
- **UI Sans (`ui_font`)** — Navigation, buttons, form controls, drawers, tables, settings, and metadata:
  - macOS: `"PingFang SC"`, `"Geist"`, `system-ui, sans-serif`
  - Windows: `"Microsoft YaHei UI"`, `"Geist"`, `system-ui, sans-serif`
  - Linux: `"Noto Sans CJK SC"`, `"Geist"`, `sans-serif`
- **Editorial & Reading Serif (`editorial_font`)** — Book body prose (WebView), quote excerpts, Quote Cards, Completion Tickets, and major Study/Journal page titles:
  - Preferred bundled open-source CJK literary face: **`LXGW WenKai` (霞鹜文楷)** or **`Source Han Serif SC` / `Noto Serif SC`** paired with **`Newsreader` / `Instrument Serif`** for Latin scripts.
  - Platform fallback: macOS `"Songti SC"`, Linux `"Noto Serif CJK SC"`, Windows `"STZhongsong"` / `"FangSong"` — **never `SimSun`**.
- **Numeric Alignment**: Do **not** add a 3rd UI monospace font for timers, progress percentages, or typography readouts. Apply `font-variant-numeric: tabular-nums` (or fixed-width digit alignment in GPUI). Reserve monospace (`"Cascadia Mono"`, `"JetBrains Mono"`, `ui-monospace`) strictly for `<code>`/`<pre>` inside EPUB books and raw API URL / E2EE passphrase inputs.
- **Banned Typefaces**: `Inter`, `SimSun` (1995 Windows bitmap Songti), `Times New Roman`, `Georgia`, `Garamond`, `Palatino`. Serif fonts are **banned** inside dense settings forms, toolbar chrome, and diagnostic tables.

### 3.2 Strict 3-Step Body Scale (+ 1 Exempt Page Title)
Eliminate all fractional `.5px` steps and all `< 12px` text across the entire application. Differentiate subheadings, labels, and active states through **weight (`400` / `500` / `600`) and text color (`text` / `muted` / `accent`)** rather than inventing intermediate sizes.

| Token | Size | Weight | Line Height | Tracking | Usage |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **`--text-display`** *(exempt)* | `24px` (`1.5rem`) | `600` SemiBold | `1.28` | `-0.02em` | Top-level view title (`书房`, `手账`, `偏好设置`), onboarding & modal hero title |
| **`--text-heading`** *(Step 1)* | `17px` (`1.0625rem`) | `600` SemiBold | `1.35` | `-0.01em` | Section headers, drawer headers, dialog headers, featured card titles |
| **`--text-body`** *(Step 2)* | `14px` (`0.875rem`) | `400` / `500` | `1.60` | `0` | Body prose, list items, navigation rows, buttons, inputs, book card titles (`500`–`600`) |
| **`--text-sm`** *(Step 3)* | `12.5px` (`0.78125rem`) | `500` Medium | `1.50` | `0` | Form labels above inputs, card author/chapter metadata, helper text, shortcuts, captions *(absolute floor: `12px`; zero `< 13px` text above the fold in Study/Reader hero zones)* |

- **Reading Canvas Scale (WebView EPUB Body)**: Default `19px` (adjustable `16px–32px`), default line-height `1.85` (adjustable `1.5–2.2`), default measure `680px` (`~34–38` CJK chars / `~62–65` Latin chars per line; range `540px–820px`).
- **Case & Measure Discipline**: Use **sentence case** for all English UI labels, tabs, and headers (zero `ALL CAPS` micro-labels). Constrain explanatory/helper prose paragraphs to `max-width: 65ch` (`<= 640px`).

---

## 4. Information Architecture & Layout Principles

### 4.1 Converged 3-Axis Navigation Shell
Directly implements the strategic convergence in [ROADMAP.md](file:///e:/reading_light/docs/ROADMAP.md#L104-L113) to eliminate top-level sprawl and duplicate pages:

1. **Left Navigation Rail (`228px` fixed on desktop, hidden in Reader Focus Mode & Radio Pure Sanctuary)**:
   - **Brand Wordmark**: `32px` rounded app mark + `17px` SemiBold `"微光阅读"` / `"Glow Reading"` (no sub-12px tagline clutter).
   - **3 Primary Axes Only**:
     1. **书房 · Study** — Bookshelf, Public Domain Catalog, Slow-Read Inbox, OPDS Feeds
     2. **书页 · Reader** — Active book WebView + collapsible Desk Companion drawers
     3. **手账 · Journal** — Unified mood composer (absorbing former `Page::Mood` with char counter, cancel, 4-7-8 breathing, and inline reply) + unified timeline of mood reflections, highlights, echoes, and completion tickets
   - **Quick Command Row**: Single clean `Ctrl+K` trigger (`14px` label + `12px` key hint).
   - **Bottom Persistent Ambient Capsule** (replaces cramped 2×2 truncated buttons):
     - **Row 1 — Soundscape & Late-Night Radio**: One-click play/pause + active soundscape/station summary + `调音` (Soundscape Mixer) and `电台` (expands full-window Late-Night Radio sanctuary).
     - **Row 2 — Full-Width Reading Space Switcher**: Color swatch dot + full untruncated space name (e.g., `晴空旧书房` / `雨夜灯笼巷` — never ellipsized to 4 characters) opening the quick switcher popover.
   - **Minimal Utility Footer** (`32px` min-height targets): Focus Timer (`静读` / live countdown), Daylight Auto toggle, Preferences (`设置`, opens categorized Settings view), and Shortcuts (`?`).

2. **Categorized Preferences View (`偏好设置`, replacing monolithic `Page::Themes`)**:
   - Organized into **5 clean top/side tabs** so no user ever scrolls past 3,000px to find Language or DIY Theme:
     - `阅读空间` (Glow Space Gallery + Import/Export + DIY Editor modal/drawer)
     - `AI 共读` (Provider selector, endpoint, model discovery, masked API key)
     - `听书语音` (Offline/Cloud TTS engine, voice, rate, audio cache)
     - `同步与备份` (GitHub / Sync Folder, masked E2EE passphrase, SQLite health & `.glowbackup`)
     - `通用与快捷键` (Language ZH/EN, Daylight Auto, Reduced Motion, Companions, Updates, Shortcuts)

### 4.2 Opening Screen Immediacy (No Marketing Hero Banner)
- **Study (`书房`) opens directly into live books**: Never push the library below a `168px+` poetic marketing banner.
- **When `books.len() >= 2`**: Render a single compact, border-separated **Continue Reading strip (`<= 76px` tall)** showing cover thumb, title, chapter, percentage, and one `"继续阅读"` button (plus optional gentle Daily Rediscovery quote line beside it on wide viewports `>= 1240px`).
- **When `books.len() == 1`**: Skip the redundant Continue Reading banner so the same book never appears twice on screen; show the book directly in the shelf grid.
- **When `books.is_empty()`**: Show one calm, composed Empty Study state with **exactly 1 primary CTA** (`导入书籍`) and 1 quiet text action (`浏览微光公版馆`). Never display 2 or 3 competing blue primary `"Import"` buttons on the same screen.
- **Tab vs. Filter Hierarchy**: Top sub-views (`我的书架` / `微光公版馆` / `慢读箱` / `OPDS`) use a **clean underline tab bar** separated by a `1px` bottom hairline. Shelf status filters (`全部 / 在读 / 想读 / 已完读 / 搁置`) use a **connected segmented control** beside a clearly bordered search input and one `+ 导入书籍` button.

### 4.3 Grid, Spatial Containment & Responsive Strategy (`1024×720` Min Window)
- **Grid-First Fluid Layouts**: Use responsive fluid track widths (never hardcoded fixed-width 3-column equal card rows that orphan 2+1 at `1024px`, and never Flexbox `calc()` percentage hacks). Contain ultra-wide views (`Journal`, `Preferences`, `Study`) to `max-width: 1160px` centered with `28px` horizontal gutters.
- **Zero Overlapping Zones**: Every text block, badge, and control occupies its own spatial zone. Do not place floating badges over book covers or theme illustrations, and do not float decorative companion sprites over active bottom toolbars.
- **Reader Responsive Breakpoints**:
  - **Wide (`>= 1200px`, main pane `>= 972px`)**: WebView (`flex-1`, `>= 600px`) beside `356px` docked right drawer.
  - **Compact (`1024px–1199px`, main pane `796px–971px`)**:
    - **Typography controls (`排版`)** open as a **compact bottom sheet (`<= 148px` tall)** over the lower chrome so the live EPUB page remains continuously visible while adjusting font size, line height, and measure.
    - **Reference drawers (`目录 / 搜索 / 划线 / 回响 / 伴读 / 听书`)** open as an anchored right overlay panel (`360px`–`400px`) with subtle scrim — keeping the book visible behind on wide-enough regions and cleanly hiding reader pagination buttons if full-sheet mode is triggered on ultra-narrow splits.
- **Viewport Safety**: In WebView/web contexts use `100dvh` (never `100vh`); in GPUI every modal and scrollable page MUST specify `.max_h_full().overflow_y_scroll()` on its body container so actions are never clipped at `720px` height.

---

## 5. Component Stylings & Interaction Contracts

### 5.1 Buttons & Selection Controls
- **Primary Button**: Solid `accent` fill, `paper` foreground (`>= 4.5:1`), `10px` radius, `36px` height (`px_4`), `14px` Medium, no outer glow. Hover darkens/brightens `accent` by `7%`; active presses subtly (`scale(0.98)` / `14%` tint shift). Maximum **1 primary CTA per view or modal**.
- **Secondary Button**: Transparent or subtle `paper` fill, `1px` visible border (`>= 3.0:1`), `text` foreground.
- **Ghost / Utility Button**: Borderless at rest, `10%` accent tint hover surface, `16%` active surface.
- **Selection Controls (No Button Walls)**:
  - Binary settings (Reduced Motion, Warm Filter, Daylight Auto, Sync Books, Duck Soundscape, Privacy Lock): **Native Toggle Switch** (`40×22px` track + `18px` thumb, `>= 3.0:1` border/track contrast) with clear concise label on the left — never text-mutating outline buttons like `"流光动效：已开启"`.
  - Mutually exclusive choices (Shelf Status, Journal Filter, Language ZH/EN, Reading Mode Scrolled/Paginated, TTS Speed, AI Provider): **Connected Segmented Control** or **Grouped Dropdown / Select** — never loose rows of 6–15 bordered pill buttons.

### 5.2 Cards & Elevation
- **Single-Level Elevation Rule**: Cards (`14px` radius, `paper` fill, `1px` whisper border, diffused hue-tinted shadow) represent discrete user objects (Books, Themes, Journal Entries). **Never nest a bordered card inside another bordered card.** Inside a card or drawer, separate sub-blocks with `16px` whitespace, subtle `4%` surface tint, or `1px` horizontal dividers.
- **Theme Cards (`阅读空间`)**: Clean `16:10` preview illustration with **zero overlaid corner badges or swatch pills**; below image: `17px` SemiBold space title, 1-line tactile description (`12.5px` muted), and 4 small palette dots aligned cleanly on the footer row. **The entire card is clickable (`on_click`)** to apply the space. Active state uses a crisp `2px` inner outline (via `outline` or constant `2px` border width with transparent resting state to avoid 2px layout jump) and a single `Check` icon — never both `"使用中"` + `"正在使用"` and never a repetitive `"使用此主题"` button wall.
- **Book Cards (`我的书架`)**: Clean cover (no `"NO. 01"` numbering, no floating dark percentage badge over artwork). Below cover: title (`14px` SemiBold, 1–2 line clamp), author (`12.5px` muted), thin `3px` relative-width progress bar + plain-text status/percentage (`80% · 在读`), and a `32×32px` overflow `···` button opening an anchored light context popover (not a full-screen dimmed modal).

### 5.3 Inputs, Forms & True Interactive Sliders
- **Form Field Anatomy**: Persistent `12.5px` Medium label **strictly above** input (`6px` gap) → `36px` tall input (`10px` radius, `paper` fill, `1px` `>= 3.0:1` border, `2px` `accent` focus ring) → optional inline helper or inline Danger error message below. **Never rely on placeholder text as a label.**
- **Secret Fields**: API keys, GitHub PATs, and E2EE recovery passphrases MUST render masked (`••••••`) with an explicit Show/Hide toggle button and Copy action, and MUST never be echoed verbatim into global toast notifications.
- **Real Interactive Sliders**: Every horizontal value track (Reader Typography font size / line height / measure, 6-Track Soundscape Mixer, Radio Volume) MUST support **direct pointer click-to-seek, smooth drag, and keyboard `← / →` stepping** with a visible `14px` draggable thumb (`>= 3.0:1` contrast). Non-interactive lookalike progress bars paired with `−/+` buttons are banned.
- **DIY Theme Editor**: Opens in a dedicated right drawer or modal (never appended silently 2,000px down the page); provides curated swatch pickers + validated hex input with adjacent live swatch, real sliders for numeric/opacity/volume parameters, a font dropdown, unsaved-change protection, and a **live reading preview that updates font family, size, line height, and measure in real time**.

### 5.4 Modals, Popovers, Toasts & Destructive Guardrails
- **Single Active Modal (`ActiveModal` Enum)**: At most one modal/popover exists at a time. Opening a new modal closes any prior modal atomically, applies `.occlude()` to block scroll/right-click bleed, locks the sidebar for blocking flows (Onboarding, Delete Confirmation), moves keyboard focus inside on open, and restores `&self.focus` on close.
- **Unified `Esc` Priority**: `ActiveModal` → Active Reader Drawer → Focus / Pure Sanctuary Mode → Radio Sidebar restore.
- **Floating Non-Shifting Toasts**: Rendered in an overlay layer (bottom-center or top-right, zero layout shift):
  - Informational notices (`notice`): subtle `paper` card with `accent` indicator, auto-dismisses after `3.5s`, dismissible via `×`.
  - Errors (`error`): Danger tint + icon + explicit `×` close (and optional `重试` action); never silently wiped by unrelated navigation clicks; modals render validation/action errors **inline inside the dialog** so backdrop dimmers never hide them.
- **Destructive Actions**: Deleting a journal entry, custom theme, custom station, book, or resetting a form MUST require confirmation (or offer a 5-second Undo toast for single-item deletes). Confirmation dialogs use a **Danger-colored explicit verb CTA** (`删除这篇手账`, `移出书架`, `清空全部日记`), never a neutral `"确认"` primary button.

### 5.5 Loading, Empty, Error & Privacy States
- **Loading States**: Render quiet surface-matched **skeletal shimmer placeholders** matching the real layout geometry (book reader skeleton paragraphs, card skeletons, search result rows). Never flash hardcoded Chinese demo prose while loading real books, and avoid generic circular spinners.
- **Empty States**: Every filterable list (Shelf search/filter, Bookmarks, Journal search, Radio Favorites, Radio Search, OPDS) MUST have a composed, actionable empty state explaining what is empty and offering 1 direct next action (e.g., `"重置筛选"`, `"添加书签"`).
- **Privacy Lock Integrity**: When Journal Privacy Lock is enabled, locked entries MUST be excluded from search filtering, blocked from Quote Card preview generation, and blocked from Markdown/Obsidian/Notion export until explicitly unlocked.

### 5.6 Hit Targets & Pointer/Keyboard Ergonomics
- **Minimum Hit Targets**: `>= 32×32px` on desktop (`>= 44×44px` on touch/coarse pointers). Compact visual dots (highlight colors, lamp swatches) keep an `18px` visual dot centered inside a `>= 28×28px` (desktop) / `44×44px` (touch) clickable button.
- **Event Hygiene**: All buttons, tabs, list rows, and chips activate on **`on_click` (mouse-up)** so accidental presses can be cancelled by dragging off — reserving `on_mouse_down` strictly for drag-start gestures (sliders, FM tuning dial) and menu dismissal.
- **Keyboard Parity**: Every interactive control supports `Tab` focusability, visible `2px` `accent` focus rings (`:focus-visible`), `Enter`/`Space` activation, and context-scoped shortcuts (`Ctrl/Cmd+F` focuses the active page's search bar; `PageUp/PageDown`/`←`/`→` paginate only in Reader; Command Palette list auto-scrolls with `↑`/`↓` via `ScrollHandle`).

---

## 6. Motion & WebView Platform Standards

### 6.1 Motion Engineering (GPUI & CSS)
- **Easing & Duration**: Standard UI transitions run `140ms–200ms` with smooth ease-out `cubic-bezier(0.22, 1, 0.36, 1)`. Never use `ease-in`, linear UI easing, or `transition: all`.
- **Compositor-Only Properties**: Animate exclusively `transform`, `opacity`, and `clip-path`. Never animate `width`, `height`, `top`, `left`, or `margin`.
- **Zero Idle GPU Drain**: `schedule_motion_frame` / continuous frame loops run ONLY when an actively animating visual element is on screen (playing Radio vinyl/meter, active 4-7-8 breathing orb, or a `160ms` drawer/page transition). Passive reading, background audio with no visible meter, and 1-second focus countdowns MUST NOT trigger 60–120fps continuous repaints.
- **Reduced Motion Parity**: Honor both OS `prefers-reduced-motion: reduce` and in-app `reduced_motion`: disable positional/scale motion and keep only subtle `<= 100ms` opacity fades where needed.

### 6.2 WebView Reader Platform Contract (`web/src/`, Modern Web Guidance)
- **Color Scheme & Scrollbars**:
  - Declare `<meta name="color-scheme" content="light dark">` in `index.html` and synchronize `:root` + EPUB `iframe` `color-scheme: light | dark` whenever the active space changes so native chrome never flashes white.
  - Style scrollbars with standard `scrollbar-color` and `scrollbar-width: thin` (`>= 3:1` thumb contrast); isolate legacy `::-webkit-scrollbar` fallback strictly inside `@supports not (scrollbar-color: auto)` with `scrollbar-width: auto`.
- **Toolbars & Selection Floating Pill**:
  - Every `role="toolbar"` (`#selection-pill`, `#zen-bar`, `#zen-bottom-bar`) uses `focusgroup="toolbar wrap"` paired with a guarded roving-tabindex fallback when `'focusGroup' in HTMLElement.prototype` is false, `role="separator" aria-orientation="vertical"` drawn with `border` (visible in Forced Colors Mode), and `@media (hover: hover)` hover guards.
  - Render `#selection-pill` using native Popover semantics (`popover="manual"`) animated with `@starting-style`, `transition-behavior: allow-discrete`, and `overlay` (plus graceful fallback), replacing `[hidden] { display: none !important }` which blocks CSS transitions.
  - Trigger `#selection-pill` from both pointer release (`mouseup`) AND debounced `selectionchange` / `keyup` so keyboard and touch readers can highlight, annotate, and lookup footnotes.
- **Semantic Progress, Accessibility & Perceptual Color**:
  - Replace non-semantic `#reading-progress` `width` transitions with a semantic `<progress>` element or GPU-composited `transform: scaleX()` indicator; apply `font-variant-numeric: tabular-nums` to `#zen-pct`.
  - Use `color-mix(in oklab, ...)` instead of `in srgb` for perceptually even surface tints; add `@media (forced-colors: active)` system-color fallbacks (`Canvas`, `CanvasText`, `ButtonText`, `Highlight`).
  - Provide a descriptive localized `title` on every `epub.js` `<iframe>`; keep a dedicated polite live region for copy/highlight confirmations and `role="alert"` for localized load errors (never hardcode Chinese error/loading copy in English mode); exclude `pre, code, blockquote` from blanket `background-color: transparent !important` overrides so technical/literary formatting stays legible.
  - Keep `web/tsconfig.json` (`ES2022`) compatibility in mind when adopting newer JS syntax; upgrade to `Promise.withResolvers()` only if/when target moves to `ES2024`.

### 6.3 Living Sanctuary Radio WebView Stage (`web/src/radio/`)
- **"Same Window, Same Lamp" Motif**: Every Radio stage scene shares one exterior window backdrop (`pure` glass stage, dual-tone `fluid` light field, `station` artwork, or local `custom` image / H.264 `.mp4` streamed via 2 MiB Range chunks) and one interior lamp palette (`amber`, `ember`, `starry`, `rose`) with `#16110E` warm walnut ground and `#F4EBDD` parchment ink. The **default** backdrop is `pure` — a near-black pane with one soft lamp glow, a slow diagonal glass sheen and sub-pixel grain (`common.ts::pureGlassStage`); station art and uploaded media are shown as authored. The `fluid` backdrop is a **dark** light field (`common.ts::dualToneFluid`): the same two tones as low, wide washes over the pure stage's near-black floor with a thin specular seam — light behind smoked glass, never two opaque fills that would muddy the chrome in front.
- **16 Shipped Scenes (design language analysed in `docs/MINERADIO_VISUAL_ANALYSIS.md`)**:
  1. `rain_glass`: Rain on glass ported from the Shadertoy classic *Heartfelt* (BigWings) — lingering bead grid, two sliding-drop layers with tapered wiped trails, finite-difference refraction normal, mip-filtered drop interiors, continuous mip-LOD fog cut clean by drops / trails / the persistent `RG8` ping-pong wipe mask, and a thin meniscus + lamp glint for relief. Console labels in this scene are `雨势 / 雾气 / 折射率`.
  2. **Point cloud stage** (`shaders/pointCloud.ts`, 36,864 instanced additive quads, 1-3px, preset morph on switch, pointer parallax + repulsion, driven by `uBass / uBeat / uMid / uTreble / uBands`): `dust_particles` 星尘 (sparse field + one slow dust current) · `cover_mosaic` 封面粒子 (backdrop rebuilt from points, stage dimmed to 7%) · `star_river` 星河 (five crisp ribbons) · `eclipse_halo` 月蚀圣环 · `neon_drizzle` 雨幕霓虹 · `prism_flock` 折光蝶群 · `abyssal_bloom` 深海绽放 · `sonic_topography` 音域回响 · `vinyl_orbit` 唱片 (grooves, bow-tie sheen, label, tonearm) · `tunnel_drum` 滚筒 (rings flying past) · `planet` 星球 (lamp-lit gas giant, gapped ring). Side-placed shapes (vinyl, planet) park themselves left of the lyric card (`uTextRect`) so their focal part is never hidden, and clamp to the frame. Console labels in these scenes are `星点亮度 / 光晕 / 色散`.
  3. `pure_glass` 虚空: stage only, no particles.
  4. `hearth_ember`: fine rising sparks with convective heat refraction, driven by native `uCracklePulse` / `uOnset` (no bokeh discs, glow confined to the lower quarter).
  5. `moonlit_caustics`: 8-slot ring-buffer ripple pool driven by `uPianoPulse` / `uOnset` and thin caustic filaments. The fluted / reeded glass refraction is applied **only when a media backdrop exists** (`uBreathDim.z`); on the pure glass stage there is nothing to refract and fluting the lamp glow alone would read as dirty vertical bands.
  - *Phase 3 Deferred*: `liquid_vinyl` (a GPUI-native turntable shell) is explicitly deferred; the point-cloud `vinyl_orbit` preset is the WebGL2 answer to the same motif. The GPUI fallback shell preserves the existing spinning vinyl turntable (`0.44 rad/s`) and damped tonearm.
- **Glass Chrome (`glass.ts` + `radio.css`)**: lyric card, right toolbar, FM ribbon, top pills, console and hint share one glass recipe — `rgba(0,0,0,.10)` + `backdrop-filter: blur(12px) saturate(1.8) brightness(1.16)` + inset white rim + layered soft shadows — and, when `backdrop-filter: url(#id)` is supported, a per-surface inline SVG displacement filter with R/G/B channel separation (chromatic dispersion at the bevel). **Low-spec doctrine**: software rasterisers, `prefers-reduced-motion`, a struggling render governor (`renderScale < 0.8`) and the user's own choice all fall back to the plain frosted filter; while the doctrine holds, the dispersion toggle is disabled and `aria-pressed` always shows the mode that is really on screen.
- **Shader Optical Glass Card (`uTextRect`)**: The central lyric card reports its normalized viewport bounds to `uTextRect` (zeroed in Pure Glow) so the WebGL2 composite pass renders a light warm tint, soft shadow and dispersion-aware bevel directly in shader space; the CSS glass above it supplies the refraction. Canvas2D fallback switches to a denser translucent card.
- **Canvas-First Chrome & Interactions**:
  - Auto-fading top bar (`4s` idle to `opacity: 0.16`, restores on hover/focus) with explicit **Freeze Frame** (WCAG 2.2.2) and **Pure Glow** toggles.
  - Right vertical toolbar (`role="toolbar" aria-orientation="vertical" focusgroup="toolbar wrap block"` + roving-tabindex fallback) opening native `[popover]` consoles (`@starting-style`, `transition-behavior: allow-discrete`, `overlay`, `data-closing` fallback).
  - Slim bottom FM ribbon (`88.0-108.0 MHz` pointer/wheel/keyboard dial committing `TuneMhz` on `pointerup`/`keyup`) paired with a native volume range slider.
  - **Preset Card Grid**: the console opens with a 2-column grid of 16 scene cards (`auto` + 15 presets; name + one-line description, active state in the lamp accent); `[` / `]` cycle scenes and `G` toggles glass dispersion; particle density has three tiers (细腻 / 均衡 / 节能) stored in `localStorage`.
  - **Time-Tension Presets**: `calm` (`uTimeScale 0.55`), `balanced` (`1.00`), and `expressive` (`1.35`).
  - **3 Visual Preset Slots**: Up to 3 static recipe snapshots (`<= 40` char names, single-level elevation rows with zero nested bordered cards) applied one-way to active Radio settings.
  - **First-Entry Ritual**: Once per session when `!reduced_motion`, `1.2s` ease-out FM needle sweep (`88.0 -> active`), `600ms` staggered toolbar entrance, and `3s` auto-dismiss bilingual hint.
- **Safety, Contrast & Zero-Drain Floors**:
  - **WCAG 2.3.1 Flash Limiter**: Global background/glow modulation is low-pass filtered (`<= 0.7 Hz`, `<= +-12%` amplitude), with transient pulses confined to `< 25%` viewport and `<= 20%` boost.
  - **Zero Idle Drain & CSP**: `reduced_motion` renders 1 static frame (`uTimeScale = 0`) and stops RAF; `SetActive(false)` halts rendering (`0 FPS`); GPUI fallback canvas pauses whenever the WebView stage is ready and visible. `web/src/radio/index.html` enforces strict CSP (zero `'unsafe-inline'`), and `radio.css` / `RadioBridgeState.font_family` forbid bare `serif` fallbacks.

---

## 7. Anti-Patterns (Strictly Banned — NEVER DO)

The following patterns are explicitly prohibited across GPUI Rust views, WebView HTML/CSS/TS, copywriting, and Stitch-generated screens:

- **No AI Eyebrow Chrome**: Never place `STUDIO · XXX` dotted capsules, `ALL CAPS` English kickers (`MAKE YOURSELF AT HOME`, `LIVE RESONANCE`, `GLOW SPACE GALLERY`), or `中文 · ENGLISH` technical label hybrids (`正文字号 · FONT SIZE`) above headings or fields.
- **No Emojis or Sparkle Spam**: Never use emojis anywhere in UI copy; never prefix badges with `✦`; never attach `Sparkles` / `WandSparkles` icons to non-AI utility actions (themes, database repair, motion toggles, toast icons); never use raw Unicode `✓` / `×` / `···` when Lucide vector icons exist.
- **No Banned Fonts or Micro-Text**: Never use `Inter`, `SimSun`, `Times New Roman`, `Georgia`, `Garamond`, or `Palatino`; never use `< 12px` font sizes anywhere or `< 13px` text above the fold; never invent fractional `.5px` sizes outside the 3-step scale.
- **No Pure Black or Neon Purple/Rainbow Aesthetics**: Never use `#000000`; never use high-saturation (`>= 80%`) accents, purple/cyan neon glows, rainbow border beams, custom mouse cursors, cursor stardust trails, or click ripple rings.
- **No Fake Telemetry or Fabricated Metrics**: Never generate synthetic reader counts (`ambient_presence_count()`), fake FM frequencies on reading themes, decorative `"NO. 01"` cover serials, fake `"LIVE"` status dots, or animated audio waveforms on silent text views.
- **No Decorative Capsules or Artwork Overlays**: Never float non-interactive pills/badges over book covers or theme illustrations; never place non-interactive count capsules (`1/1 本`, `共 2 篇`) inline beside interactive buttons.
- **No Button Walls, Nested Card Cages, or Rigid 3-Col Grids**: Never stack clusters of separate bordered pill buttons for tabs/filters/switches; never nest bordered cards inside bordered cards; never use rigid 3-equal-column card rows that orphan on `1024px`.
- **No Fake Sliders or Fragile Events**: Never draw non-interactive progress tracks that masquerade as sliders; never trigger button actions on `on_mouse_down`; never hardcode pixel fill widths (`280.0 * ratio`, `184.0 * progress`) inside fluid tracks.
- **No Unlabeled Inputs, Plaintext Secrets, or Unconfirmed Deletes**: Never omit persistent labels above inputs; never display API keys/tokens/passphrases unmasked or log secrets to banners; never permanently delete user data without confirmation or Undo.
- **No Layout-Shifting Banners or Hardcoded-Locale Leaks**: Never insert top error/notice bars in normal document flow; never show hardcoded Chinese demo prose as a book loader; never leave Chinese strings hardcoded in English mode (including Command Palette search keywords, Radio, Quote Cards, Timer modal, and WebView statuses); avoid em-dashes (`—` / `——`) and AI marketing clichés (*"seamless"*, *"elevate"*, *"reimagined"*, *"unleash"*) in generated UI copy.
