# 05　回响纸条、注脚与窄窗排版

**上游**　04 的稳定锚点、逐帧采样和双样本。依据 [D126、141–162、231–240](../../DESIGN.md) 与 [R36–39、58、182–208](../POST_DEV_AUDIT_REPORT.md)。在 1024×720、900×680、540×720 每档分别选首行、中段、末行、跨行，逐格验墨条、注脚和回响。补反向长选区、软键盘、明暗、英文及 200% 缩放。1280×820 另验宽窗与 125% 缩放。

## P1-01

- **原证据**　R36、`S/echo-panel.png`。1024 窗口只见右侧纸条。`mod.rs:2009–2017,2385–2396` 用 988−364 判窄并隐藏 WebView，`reader.rs:396–435` 未挂载正文，宽窗也缺间距。`tests.rs:4487–4493` 仅验宽度。
- **调整范围与验收**　按实际可用宽 W 分配，勿套普通抽屉阈值。W≥916 时正文至少 600、间距 16、纸条 300，W=988 时正文应有 672。更窄则下方靠右，宽不超过 300 且不越界，高不超过可用高度 40%，独立滚动。补 W=915、916 两侧，打开、调整和关闭都保留原 WebView、选句及焦点。正文与纸条矩形交集为空，长选区保住活动端所在行。

## P1-02

- **原证据**　R37、`A/night-foot-middle.png`、`A/narrow-foot-middle.png`。1024 和 540 暗色选“复行数十步，豁然开朗。”，选句 y=173.67–195.67，注脚 y=171.67–322.92。`web/src/reader.ts:618–634`、`web/src/reader.css:68` 仅避开工具条。
- **调整范围与验收**　在正文端将 iframe 内每行 Range 转到同一视口坐标，考虑缩放、滚动和裁剪。覆盖上下翻转、底部停靠与空间不足，检查墨条、词签、可见选句逐行两两无重叠，不能用移出屏幕消除交集。核对首行原本成功的对照与中段失败例。收起后原选区仍可用，`Esc` 先退词签。

## P1-04

- **原证据**　R39、`A/native-fresh/highlights.png`。1280×820、125% 下时间右端约 x=1596，卡片右缘约 1575，1024 全宽抽屉反而可容纳。`reader.rs:1240–1262,1284–1311`。
- **调整范围与验收**　划线行按实际宽度折行或分行。宽窗侧抽屉、窄窗全宽、切换临界点及英文长日期、暗色、大字号都测。时间、颜色、原文及操作完整留在卡片内，不挤压、截断或遮住末项，颜色名称可访问。

## P2-03

- **原证据**　R58、`A/night-pill.png`、`A/light-pill.png`。缺词时整组透明度 0.42，说明依赖标签。`web/src/reader.css:63–64`、`web/src/reader.ts:575–589`。
- **调整范围与验收**　命中词与未收录词“今天”对照。键盘、触控和读屏均能发现未收录原因，提示文字按 D §2 实测，不能只靠悬停。保留离线 112 词条、二阶主动请求与范围确认，不自动外发。墨条仍为三组，松开至可用 ≤140ms，点色至显影 ≤180ms。

**交接**　逐格保存真实原生窗口含子视图截图、GPUI 外壳图和 Playwright 图，注明各自覆盖层。附逻辑尺寸、物理像素、DPI、iframe 偏移、选区逐行及活动端、正文、纸条、词签、工具条和时间边界坐标与交集面积。仅外壳图不能证明正文可见。将矩形表与失败图路径交 06、07、09。

---

## 整改实施记录（2026-12-14 · 第 1 轮，已于 attempt-1-cont2 补齐独立复核阻断项）

- **证据根目录**：`target/remediation-evidence/20261214-004844/stage-05/attempt-1/`（`before/` 原样保留，未覆盖历史只读目录；隔离构建目录 `target/remediation-build-05`，隔离 `GLOW_ENV_FILE` 与端口 `4195–4199`，未读写 `.env.local` 或真实书库/密钥）。
- **改动文件**：`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/reader.rs`、`crates/desktop/src/app/tests.rs`、`web/src/index.html`、`web/src/reader.css`、`web/src/reader.ts`、`web/dist/index.html`、`web/dist/reader.css`、`web/dist/reader.js`（SHA-256 `B5B570F08D0342672F236D07E9D4054C832DF3E94B177FBFECD92276C5A7EC4D`）、`web/tests/reader.spec.ts`。未改动 `bridge.rs`、`model.rs`、`bridge.generated.ts`、`web/dist/radio.js`（SHA-256 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`）及 `docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）。

### 修复要点

1. **P1-01（窄窗回响隐藏正文）**
   - `mod.rs` 新增 `reader_available_width()` 与 `echo_side_by_side()`（独立阈值 `W ≥ 916`，不套普通抽屉 `is_narrow_reader`），并在 `render()` 中将 `self.drawer == "echo"` 纳入 WebView 持续可见条件，打开、调整和关闭均不隐藏或销毁原 WebView。
   - `reader.rs`：`W ≥ 916` 走横向 `gap(px(16.))` 布局（正文 ≥ 600、间距 16、纸条 300，`W=988` 时正文实测 `672px`）；`W < 916` 切纵向布局，正文在上方占据剩余高度，纸条在下方靠右对齐（`w(px(300.)).max_w_full()`、`h(relative(0.40))`、内部 `.overflow_y_scroll()` 独立滚动）。顶底栏退让不透明度调为 `0.84` 以保证辅助文字对比度。
   - `web/src/reader.ts`：`ResizeObserver` 在 `scrolled` 模式高度收缩且存在选区/浮层时不再提前返回，debounce 由 `90ms` 收敛至 `24ms`（由 `relocating`/`pendingResizeAfterReflow` 合并防抖，消除真机 1024/1280 刚开回响时正文右缘残余裁切）；`captureLiveSelection(true)` 与 `restoreAnchorPosition` 夹紧 `desiredRelTop` 保证底部回响或软键盘缩高后反向长选区活动端仍在可视区内。
2. **P1-02（离线注脚遮住原句）**
   - `web/src/reader.ts` 新增 `getVisibleSelectionGeometry()`、`positionSelectionPill()`、`positionFootnoteCard()` 与只读探针 `__glowLayoutProbe()`，将 iframe 内 `range.getClientRects()` 经缩放（`scaleX`/`scaleY`）、`iframe` 偏移与 `visualViewport`/`reader` 裁剪盒统一到顶层视口坐标。
   - 词签按「同时避开选区逐行与微墨条」的顺序求解（下方 → 翻上方 → 侧边 → 限高可滚停靠 → 滚动留白），并监听 `visualViewport.resize`。`Esc` 先收词签、焦回 `#footnote-btn` 且保留原选区与墨条。
3. **P1-04（划线时间越界）**
   - `reader.rs` `drawer_highlights()` 将卡片头部改为双行折排：首行 `h_flex().flex_wrap().justify_between()` 放色名胶囊与四色圆点（每点补 `Tooltip` 可访问颜色名），次行 `w_full().min_w_0()` 独立呈现可换行时间；摘要与操作按钮行同步加 `min_w_0()` / `flex_wrap()`，并补 `highlight-excerpt-{idx}`、`highlight-actions-{idx}` 调试边界。
4. **P2-03（缺词提示难发现）**
   - `web/src/reader.css` / `web/src/reader.ts` 移除 `.pill-action[aria-disabled="true"]` 的 `opacity: .42`，新增基于当前主题纸/墨动态求得的 `--muted-ink`（保证与 `--paper` 对比度 ≥ 5.0:1，兼顾虚线弱态区分），并同步应用于 `#fn-note` 与缺词态 `#fn-reading`。
   - `web/src/index.html` 新增 `#footnote-miss-desc`，未收录时以 `aria-describedby` 关联读屏描述；点击、触控或键盘 `Enter`/`Space` 激活未收录 `#footnote-btn` 时原位展开不遮句的说明词签（`data-state="miss"`）并播报 `#live-feedback`，零外发 IPC；补 `touchend` 16ms 选区响应。

### 修复前后对照与矩形/对比度实测表

#### 1) P1-01 原生布局矩形（GPUI 布局实测，来源 `before/repro-rust-before.log` → `after` 见 `repro-rust-after.log`）

- **修复前反例**：`before/repro-rust-before.log` 在 `1280×820 (W=1244)` 缺 16px 间距（`stage=944` 期望 `928`）且 `1024×720` 触发 `narrow` 隐藏 WebView、未挂载 `reader-stage-wrap`。
- **修复后全档（`repro-rust-after.log`，`overlap` 均为 `0.00`）**：

| 逻辑窗口 | 可用宽 W | 布局形态 | 正文 `reader-stage-wrap` (x,y,w×h) | 纸条 `echo-margin-slip` (x,y,w×h) | 间距 / 占高比 | 交集面积 |
|---|---:|---|---|---|---|---:|
| 1280×820 | 1244 | 左右并排 | `(36.0, 40.0, 928.0×742.0)` | `(980.0, 40.0, 300.0×742.0)` | gap `16.0px` | 0.00 |
| 1024×720 | 988 | 左右并排 | `(36.0, 40.0, 672.0×642.0)` | `(724.0, 40.0, 300.0×642.0)` | gap `16.0px` | 0.00 |
| 952×720 | 916 | 左右并排临界 | `(36.0, 40.0, 600.0×642.0)` | `(652.0, 40.0, 300.0×642.0)` | gap `16.0px` | 0.00 |
| 951×720 | 915 | 下方靠右临界 | `(36.0, 40.0, 915.0×385.0)` | `(651.0, 425.0, 300.0×257.0)` | 40.0% (`257/642`) | 0.00 |
| 900×680 | 864 | 下方靠右 | `(36.0, 40.0, 864.0×361.0)` | `(600.0, 401.0, 300.0×241.0)` | 40.0% (`241/602`) | 0.00 |
| 540×720 | 504 | 下方靠右 | `(36.0, 40.0, 504.0×385.0)` | `(240.0, 425.0, 300.0×257.0)` | 40.0% (`257/642`) | 0.00 |
| 540×420 | 504 | 软键盘缩高 | `(36.0, 40.0, 504.0×205.0)` | `(240.0, 245.0, 300.0×137.0)` | 40.1% (`137/342`) | 0.00 |
| 320×720 | 284 | 极窄夹紧 | `(36.0, 40.0, 284.0×385.0)` | `(36.0, 425.0, 284.0×257.0)` | 宽≤W, 40.0% | 0.00 |

#### 2) P1-02 Web 选区/墨条/注脚逐行矩形（来源 `before/repro-web-before.json` → `after/repro-web-after.json`）

- **修复前反例**：`1024×720` 与 `540×720` 暗色中段选句 `overlapCardVsLines = 4389`（见 `before/before-p1-02-{1024x720,540x720}-night-middle.png`）。
- **修复后全档（所有交集面积 `pill∩lines`、`card∩lines`、`card∩pill` 均为 `0`）**：

| 场景 | 逻辑 / 物理 / DPI | iframe 偏移 | 选区可见行 & 活动端 | 墨条 `pillRect` | 词签 `footnoteRect` | 三两交集 |
|---|---|---|---|---|---|---:|
| 1024×720 暗色首行（对照） | `1024×720` / `1024×720` / 96 | `(0, -52)` | `(208, 0..24, r=417)` | `(163.5, 34..76, r=461)` | `(162.25, 84..235.25, r=462.25)` | 0 / 0 / 0 |
| 1024×720 暗色中段（原失败例） | `1024×720` / `1024×720` / 96 | `(0, -5)` | `(208, 209.42..233.42, r=417)` | `(163.5, 157.41..199.41, r=461)` | `(162.25, 241.41..392.66, r=462.25)` | 0 / 0 / 0 |
| 1024×720 暗色末行（上翻） | `1024×720` / `1024×720` / 96 | `(0, -246)` | `(208, 672.25..696.25, r=493)` | `(201.5, 620.25..662.25, r=499)` | `(200.25, 461.25..612.5, r=500.25)` | 0 / 0 / 0 |
| 1024×720 暗色反向跨行 | `1024×720` / `1024×720` / 96 | `(0, 0)` | 2 行 `268.56..292.56`（活动端）& `322.70..346.70` | `(315.5, 216.55..258.55, r=613)` | `(314.25, 354.69..505.94, r=614.25)` | 0 / 0 / 0 |
| 900×680 亮色中段 | `900×680` / `900×680` / 96 | `(0, -5)` | `(146, 209.42..233.42, r=355)` | `(101.5, 157.41..199.41, r=399)` | `(100.25, 241.41..392.66, r=400.25)` | 0 / 0 / 0 |
| 540×720 暗色中段（原失败例） | `540×720` / `540×720` / 96 | `(0, 0)` | `(36, 284.70..308.70, r=245)` | `(10, 232.69..274.69, r=307.5)` | `(10, 316.69..467.94, r=310)` | 0 / 0 / 0 |
| 540×420 软键盘暗色中段 | `540×420` / `540×420` / 96 | `(0, -87)` | `(36, 197.70..221.70, r=245)` | `(10, 145.69..187.69, r=307.5)` | `(10, 229.69..380.94, r=310)` | 0 / 0 / 0 |
| 1280×820 125% 英文中段 | `1280×820` / `1600×1025` / 120 | `(0, -5)` | `(336, 263.56..287.56, r=801.59)` | `(402.80, 211.55..253.55, r=734.59)` | `(418.69, 295.55..426.27, r=718.69)` | 0 / 0 / 0 |
| 1280×820 200% 暗色中段 | `1280×820` / `2560×1640` / 192 | `(0, -128)` | `(336, 386.97..432.97, r=732)` | `(385, 334.97..376.97, r=682.5)` | `(383.75, 440.97..592.22, r=683.75)` | 0 / 0 / 0 |
| 900×408 底部回响缩高反向长选区 | `900×408` / `900×408` / 96 | `(0, -635)` | 7 段可见，活动端 `131.25..155.25` 在视口内 | —（已进二阶） | — | 0 |

#### 3) P1-04 划线卡片边界（来源 `before/repro-rust-before.log` → `repro-rust-after.log`）

- **修复前反例**：`zh-light-1280` `card=(945.0..1260.0)` 下 `time=(1162.0..1372.0)` 溢出右缘 `+112px`。
- **修复后全档（全部卡片 `label`/`dots`/`time`/`excerpt`/`actions` 严格位于卡片内且零重叠）**：
  - `zh-light-1280` & `zh-dark-1280`（大字号 28pt）：`card=(945.0..1260.0)`，`label=(962.0..1008.0)`，`dots=(1097.0..1243.0)`，`time=(962.0..1243.0)`，`excerpt/actions=(962.0..1243.0)`；
  - `en-dark-1280`（长英文日期 `September 24, 2026, 11:45 PM`，24pt）：`card=(945.0..1260.0)`，`label=(962.0..1091.0)`，`dots=(962.0..1108.0)`，`time/excerpt/actions=(962.0..1243.0)`；
  - 宽窄临界 `en-light-1040-wide-edge`（侧抽屉 `card=705..1020`，子项右缘 `≤1003`）与 `en-light-1039-narrow-edge`（全宽 `card=56..1019`，子项右缘 `≤1002`）、`zh-light-1024`（`card=56..1004`，子项右缘 `≤987`）、`en-dark-540`（`card=56..520`，子项右缘 `≤503`）全部零越界。

#### 4) P2-03 缺词与命中对照（来源 `before/repro-web-before.json` → `after/repro-web-after.json`）

| 场景 | 状态 | `opacity` | 按钮对比度（前 → 后） | 词签提示/出处对比度 | `aria-describedby` | 松开→墨条 / 点色→显影 |
|---|---|---:|---:|---:|---|---|
| `forest` 缺词「今天」 | `miss` | 0.42 → **1** | 2.37 → **5.33:1** | 5.33 / 5.33 | `footnote-miss-desc` | 101.4ms / 2.8ms |
| `night` 缺词「今天」 | `miss` | 0.42 → **1** | 3.53 → **7.20:1** | 7.20 / 7.20 | `footnote-miss-desc` | 112.7ms / 3.8ms |
| `night` 命中「豁然开朗」 | `hit` | 1 | **15.25:1** | 8.25 / 7.20 | `null` | 110.0ms / 2.4ms |
| `paper` EN 缺词 `today` | `miss` | 1 | **5.88:1** | 5.88 / 5.88 | `footnote-miss-desc` | 104.1ms / 3.4ms |

### 三层截图与覆盖层说明（均存 `target/remediation-evidence/20261214-004844/stage-05/attempt-1/`）

1. **真实原生窗口含 WebView2 子视图合成图**（Windows `CopyFromScreen` 桌面合成，覆盖 GPUI 外壳 + WebView2 实渲正文，`DPI=120 / 125%` 缩放，指标见 `after/native-window-metrics.json`）：
   - `after/native-composite-smoke-1024-echo-panel.png`（客户区逻辑 `1024×720` / 物理 `1280×900`，正文 672px 无裁切 + 16px 间距 + 300px 纸条并排）；
   - `after/native-composite-smoke-1280-echo-panel.png`（客户区逻辑 `1280×820` / 物理 `1600×1025`，正文 928px 无裁切 + 16px 间距 + 300px 纸条并排）；
   - `attempt-1/after/native-composite-smoke-1024-reader.png`（客户区逻辑 `1024×720` / 物理 `1280×900`，正文常态）；
   - （注：`attempt-1` 中 `native-composite-smoke-{1024,1280}-highlights.png` 因步进竞争误抓为搜索抽屉，且 `native-composite-smoke-1280-reader.png` 实为窗口缩至 `1024×720` 后所抓，已于本页下方 `attempt-1-cont2` 补录真实 `1280×820` 与 `1024×720` 的「划过的地方」与正文原生合成图及指标 JSON，详见 `attempt-1-cont2/after/native-composite-{1280,1024}-{highlights,reader}.png` 与 `attempt-1-cont2/after/native-window-metrics.json`。）
2. **GPUI 原生外壳图**（`window.render_to_image()`，仅覆盖 GPUI 外壳、不含 WebView2 像素，不可单独证明正文可见）：
   - `after/smoke-1024/echo-panel.png`、`after/smoke-1280/highlights.png`（验证 1280×820 125% 下划线卡片时间居中换行、不越界）、`after/smoke-{1024,1280}/{stdout,stderr}.log`。
3. **Playwright Web 渲染层图**（覆盖 WebView 正文 iframe、选区逐行、`#selection-pill` 与 `#footnote-card`）：
   - 修复前失败图：`before/before-p1-02-{1024x720,540x720}-night-middle.png`、`before/before-p2-03-{forest,night}-miss.png`；
   - 修复后图：`after/after-p1-02-*.png`（9 张）、`after/after-p2-03-*.png`（4 张）、`after/after-p1-01-webview-900x408-bottom-shrink.png`。

### 命令与回归结果

- `npx tsc --noEmit` & reader-only `esbuild` → `EXIT=0`（`attempt-1-cont2/tsc-check.log`、`attempt-1/esbuild-reader.log`；注：`attempt-1` 目录漏存 `tsc-check.log`，已于 `attempt-1-cont2` 补录实测日志）
- `cargo test -p glow-reading --features ui-test --locked stage05_ -- --nocapture` → **2/2 passed**（`repro-rust-after.log`）
- `cargo test -p glow-reading --features ui-test --locked` → **92/92 passed**（`test-desktop-ui.log`）
- `cargo clippy -p glow-reading --features ui-test --tests --locked -- -D warnings` → **EXIT=0**（`clippy.log`）
- `cargo test -p glow-core --locked bridge` → **8/8 passed**（`test-bridge.log`）
- `npx playwright test tests/reader.spec.ts` → **37/37 passed**（`pw-reader-full.log`）
- 原生冒烟双起步（`1024×720` 与 `1280×820`）→ **双轮 `EXIT=0`、`GLOW_SMOKE_OK`**（`after/smoke-native-after.log`）

### 交接给 06 / 07 / 09 的注意点

- 矩形表与失败图路径均集中在 `target/remediation-evidence/20261214-004844/stage-05/attempt-1/{before,after}/`；Windows 真机原生窗口受 `main.rs:117` `window_min_size(1024×720)` 约束，`W < 916` 底部回响与 `540×420` 软键盘布局由 GPUI 布局测试 + Playwright 缩高实测交叉验证。
- 阶段 06 扩展划线删除确认（P0-13）与回响查看原条目（P0-09）时，请保持 `highlight-card-{idx}` 双行头部及 `echo-margin-slip` 的 `W ≥ 916` / `< 916` 分流布局。

---

## 复核阻断项补证记录（2026-12-14 · 第 1 轮补证 / `attempt-1-cont2`）

- **日期 / 现场**：`2026-12-14`，`E:\reading_light`，`main`，HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（未提交、未暂存；工作树保留阶段 01–06 既有有效修改，本轮未改动任何源码或前端产物）。`docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）、`web/dist/radio.js`（SHA-256 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`）、`web/dist/reader.js`（SHA-256 `B5B570F08D0342672F236D07E9D4054C832DF3E94B177FBFECD92276C5A7EC4D`）与 `web/src/bridge.generated.ts`（SHA-256 `A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`）均保持不变。
- **涉及缺陷**：P1-01、P1-02、P1-04、P2-03（重点闭环上一轮只读复核的两个阻断项：`[EVIDENCE-MISMATCH / P1-04]` 与 `[EVIDENCE-MISSING / P2-03]`）。
- **改动文件**：仅更新 `docs/remediation/05_READER_LAYOUT.md`、`docs/remediation/TRACKER.md`、`docs/remediation/HANDOFF.md`（无源码修改）。
- **独立取证目录**：`target/remediation-evidence/20261214-004844/stage-05/attempt-1-cont2/`（严格保留 `attempt-1/` 原样不覆盖）。
- **隔离样本与环境**：使用 `target/remediation-build-06/debug/glow-reading.exe`（当前工作树最新构建），独立 `GLOW_DATA_DIR=target/remediation-evidence/20261214-004844/stage-05/attempt-1-cont2/after/capture-data`（以 `attempt-1/after/smoke-1280-data` 的合成样书「在林间，慢慢来」与划线数据重建，主题设为默认亮色 `forest`「晴空旧书房」）、空 `GLOW_ENV_FILE=.../after/empty.env`、`GLOW_NO_DIALOG=1`，未读写 `.env.local` 或真实用户书库/密钥。
- **失败轮次与排障轨迹**：
  - 首次脚本尝试用 `mouse_event` / `PostMessage` 点击「接着读」未触发 GPUI 命中，二次尝试窗口被后台窗口遮挡；改用 `SetWindowPos(HWND_TOPMOST)` + `WindowFromPoint/GetAncestor` 无遮挡校验 + `SendInput` 真实鼠键输入并逐帧校验像素状态跃迁后，4 张原生合成图全部无遮挡一次命中并经逐张审图核实。

### 补录证据与实测结果

1. **`[EVIDENCE-MISMATCH / P1-04]` 原生窗口含 WebView2 合成图重采**（Windows `CopyFromScreen` 桌面合成，覆盖 GPUI 外壳 + WebView2 实渲正文，亮色默认主题 `forest`、简体中文、`DPI=120 / 125%` 缩放，指标见 `attempt-1-cont2/after/native-window-metrics.json`，步骤日志见 `attempt-1-cont2/after/capture-native-composites.log`）：

| 标签 | 文件路径（均位于 `attempt-1-cont2/after/`） | 逻辑客户区 | 物理客户区 / 窗口 | DPI / 缩放 | 实图审验内容与覆盖层 |
|---|---|---:|---:|---:|---|
| `native-1280-reader` | `native-composite-1280-reader.png` | `1280×820` | `1600×1025` / `1618×1072` | 120 / 1.25 | GPUI 外壳 + WebView2 实渲正文「四　慢慢长大的事」4 段完整无裁切、无抽屉、进度 60% |
| `native-1280-highlights` | `native-composite-1280-highlights.png` | `1280×820` | `1600×1025` / `1618×1072` | 120 / 1.25 | 左侧 WebView2 实渲正文完整可见 + 右侧真实「划过的地方」侧抽屉：首行「琥珀暖黄」+四色点、次行 `2026.12.14 11:52` 完整留在卡片内零越界、摘录与「回到原文/批注/书摘卡/删除」齐全 |
| `native-1024-highlights` | `native-composite-1024-highlights.png` | `1024×720` | `1280×900` / `1298×947` | 120 / 1.25 | 窄窗真实「划过的地方」全宽抽屉：色名+四色点、次行 `2026.12.14 11:52`、摘录与四操作均在卡片内零越界 |
| `native-1024-reader` | `native-composite-1024-reader.png` | `1024×720` | `1280×900` / `1298×947` | 120 / 1.25 | 按 `Esc` 收起划线抽屉后，GPUI 外壳 + WebView2 实渲正文恢复完整可见 |

2. **`[EVIDENCE-MISSING / P2-03]` 补录 `npx tsc --noEmit` 实测日志**：
   - 命令：`npx tsc --noEmit`（工作目录 `e:\reading_light\web`）→ **`EXIT=0`**（零错误、干净退出），完整落盘 `target/remediation-evidence/20261214-004844/stage-05/attempt-1-cont2/tsc-check.log`。
3. **现行工作树（含阶段 06 改动）阶段 05 专项回归复验**：
   - 命令：`CARGO_TARGET_DIR=e:\reading_light\target\remediation-build-06 cargo test -p glow-reading --features ui-test --locked stage05_ -- --nocapture` → **`EXIT=0`（2/2 passed）**，落盘 `target/remediation-evidence/20261214-004844/stage-05/attempt-1-cont2/repro-rust-cont2.log`，证实 P1-01 全档矩形（1280/1024/952/951/900/540/540×420/320，交集均 `0.00`）与 P1-04 全档划线卡片（含 1280 中英明暗大字号、1040/1039 临界、1024、540）在叠加阶段 06 变更后仍全部零越界通过。
- **未测范围**：与第 1 轮一致，Windows 原生窗口受 `main.rs:117` `window_min_size(1024×720)` 约束，`W < 916` 底部回响与 `540×420` 软键盘仍由 GPUI 布局单测 + Playwright 缩高实测交叉验证。
