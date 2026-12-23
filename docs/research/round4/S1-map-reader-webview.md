# 阅读面地图（web/src/reader.* + index.html）

只读侦察，未改任何文件。行号基于当前工作区。

## 0　一句话架构

`index.html`（静态骨架，93 行）+ `reader.css`（226 行，全部样式）+ `reader.ts`（3991 行，单文件、IIFE 之外的模块顶层脚本）= 一个 EPUB WebView。
正文由 **epub.js** 渲染进 `#reader` 内的 **iframe**（`mountRendition()` reader.ts:2818）；**宿主（Rust/GPUI）** 提供页眉/页脚/抽屉，web 侧只负责正文、选区浮层、专注栏、回退条、听书条、边标。
通信只有一条：`window.ipc.postMessage(JSON)` 发事件（`send()` reader.ts:228-232），`window.glowReceive(cmd)` 收命令（reader.ts:3705）。
`web/src/shared/i18n.ts` **是电台专用**（`RadioCopy` / `getCopy` / `applyLocale`），阅读面**没有**用它，阅读面自带 `t(zh,en)`（reader.ts:237-239）。
`web/src/bridge.generated.ts` 为生成物（勿手改）；阅读面只用其中 `BridgeCommandEnvelope` / `BridgeEvent` / `BridgeTheme` / `ZenAction` / `TtsControlAction` 等类型。

---

## 1　DOM 结构树与显隐机制

`index.html` 中全部节点（宿主文档，**不是** iframe 内）：

| 节点 | index.html | 位置 / z-index | 显隐机制 |
|---|---|---|---|
| `#paper-vignette` | :6 | fixed 全屏, z 26 | `opacity:0`；`html[data-theme="paper"|"lantern"]` 时 1（reader.css:41,56-57） |
| `#ambient-light` | :7 | fixed, z 25 | 常显；滚动驱动动画（reader.css:50-55） |
| `#zen-bar`（专注顶栏：书名 + 章节 + 目录/搜索/排版/退出专注） | :8-19 | fixed top:12px 居中, z 60 | `hidden inert` + `opacity:0`；`html[data-focus="yes"][data-zen-top="yes"]` 或 `:focus-within` 才显（css:78-79）；`applyTheme()` 里 `hidden/inert = !focus_mode`（ts:1663-1668） |
| `#reader`（正文容器，epub.js 挂 iframe） | :20 | 100%×100%, relative | `[data-boot="yes"] → visibility:hidden`（首绘遮罩，css:26，ts:2882/2938）；`.page-settling → opacity:.94`（css:39） |
| `#margin-markers`（页边色标容器） | :21 | fixed 全屏, z 40, `pointer-events:none` | 子按钮 `.margin-mark` 由 `syncMarginMarkers()` 每次 `replaceChildren` 重建（ts:1139-1192） |
| `#zen-bottom-bar`（上一页 / `#zen-pct` / 下一页 / `#zen-remaining`） | :22-27 | fixed bottom:14px 居中, z 60 | 同 zen-bar，条件为 `[data-zen-bottom="yes"]`（css:89-90）；`#zen-remaining` 自身 `hidden`（ts:1356-1368） |
| `#jump-back`（回到原处 / 不再自动消失 / ×） | :28-32 | fixed bottom:64px 居中, z 58 | `hidden` + `.is-visible`（下一帧加 class，ts:567）；15s 定时、hover/focus 暂停、可 pin（ts:511-608） |
| `#warm-filter` | :33 | fixed 全屏, z 38 | `html[data-warm-filter="yes"]`（css:58-60） |
| `#status`（状态区） | :34 | absolute 居中, z 46 | `:empty{display:none}`（css:96）；`setStatus(msg,isAlert)` 改 role/aria-live（ts:244-249） |
| `#tts-bar`（「正在读」条） | :37-57 | fixed bottom:16px 居中, z 57 | 缺省 `hidden`；`showTtsBar()` 先去 hidden、**下一帧**加 `.is-visible`（ts:3399-3408）；`hideTtsBar()` 去 class、100ms 后回 hidden（ts:3409-3418）；`html[data-focus="yes"] #tts-bar{display:none}`（css:207） |
| `#live-feedback`（sr-only 播报区） | :58 | `.sr-only` | `announceLive()` 清空→强制 reflow→写入（ts:250-255） |
| `#footnote-miss-desc`（sr-only 描述） | :59 | `.sr-only` | 未收录时给 `#footnote-btn` 做 `aria-describedby`（ts:1506-1517） |
| `#selection-pill`（选区微墨条：4 墨点 / 分隔 / 注脚 / 回响 / 摘录） | :60-80 | fixed, z 55 | `popover="manual"`；`:popover-open` 显示（css:112-116），不支持时 `data-popover-open="yes"` 兜底；开关走 `openSelectionPill()/closeSelectionPill()`（ts:302-308） |
| `#footnote-card`（注脚卡） | :81-91 | fixed, z 56, 宽 min(300px,100vw-24px) | 同上 popover 机制（css:139-143）；`data-state="hit"|"miss"` 换左边线色（css:150-151） |

iframe 内部（每章一个文档，`prepareContent()` ts:1779 注入）：
- `content.addStylesheetCss(styleText(),'glow-theme')` 注入主题样式（ts:1785-1788），CSS 变量写在 `doc.documentElement.style`（`syncIframeCssVars()` ts:1384-1398）。
- epub.js 注解层：划线 `glow-highlight`、听书句 `glow-tts-active`、定位脉冲走 **CSS Custom Highlight API**（`::highlight(glow-locate-pulse)`，ts:1440-1443），不建 DOM 节点。
- 词签：阅读面**没有**独立「词签」组件，词条内容在 `#footnote-card` 内（`#fn-headword` / `#fn-reading` / `#fn-brief` / `#fn-note`）。
- 页眉 / 页脚进度：**不在 web 侧**，由宿主的原生页眉/页脚提供；web 只把百分比写进 `--progress` 与 `#zen-pct`（ts:1309-1318，注释明确「只有一处进度，在宿主页脚」）。

---

## 2　交互清单

### 2.1 键盘（`onKey()` ts:1869-1932，同时挂在宿主 `document` 与每个 iframe `doc`，ts:1826/2044）

| 触发 | 处理 | 反馈 |
|---|---|---|
| `Ctrl/⌘+Shift+K` | `announceWhereAmI()`（ts:472-482，Thorium 风格） | `#live-feedback` 一行礼貌播报，无可见控件 |
| `Ctrl/⌘+K` | `send({kind:'palette'})` | 宿主打开命令面板 |
| `Ctrl/⌘+F` | `send({kind:'zen_action',action:'search'})` | 宿主搜索 |
| `Ctrl/⌘+Enter`（有选区） | `requestEcho()`（ts:1939） | 发 `echo` 事件，收起墨条，焦点回选区 |
| `Esc` | 优先级：① `#tts-bar` 可见 → `tts_control:close` + 隐藏（不叠加宿主 escape）；② 注脚卡开 → 关卡并把焦点还给 `#footnote-btn`；③ 否则 `dismissSelectionForKeyboard()` + `hideEcho()` + `hideJumpBack()` + `send({kind:'escape'})`，墨条曾开则 `returnFocusToSelection()` | 逐层退栈 |
| `Alt+M` / `Shift+F10` | `focusSelectionPill()`（ts:380-395） | 把焦点从 iframe 选区交到墨条（APG 上下文快捷键） |
| `Alt+Shift+←/→` | `extendSelectionByUnit(doc,±1,'word')`（ts:434-448） | 逐词扩/缩选区；裸方向键**不拦截** |
| `Alt+Shift+↑/↓` | 同上，`'line'` | 逐行 |
| `F6` 或 `Alt+Z`（仅 `theme.focus_mode`） | 聚焦 zen-bar 第一个按钮 | 专注栏可达 |
| 分页模式裸 `←/→/PageUp/PageDown`（无修饰） | `triggerPageTransition()` → `rendition.prev()/next()` → `captureLocation()`，串行 `queue` | 6% 溶解 60ms（减动 50ms），ts:1036-1047 |
| 工具栏内裸 `←/→/↑/↓/Home/End` | `initToolbarRoving()`（ts:1980-2015） | roving tabindex；浏览器支持 `focusgroup` 时直接跳过（ts:1981） |

**IME：全文没有 `isComposing` / `compositionstart` / `compositionend` 处理**（已 grep 确认）。`onKey` 不看 `e.isComposing`，`keyup` 选区调度（ts:1859-1864）也不看。阅读面无输入框，但 EPUB 内若含可编辑/输入法场景，`Ctrl+K`/`Esc`/方向键可能与输入法冲突——列为已知缺口。

### 2.2 鼠标 / 触摸

- 宿主 `document`：`mousemove`（passive）→ `reportEdge(clientY)`，驱动 `data-zen-top/bottom` 并发 `edge` 事件（ts:1450-1467）；`mouseleave` → `resetZenEdge()`；`mouseup` → `draggingSelection=false`（ts:2045）。
- iframe `doc`（ts:1820-1868）：`click` 捕获拦截外链（`^[a-z]+:|^\/\/`）；`mousemove` 折算 frame 偏移后 `reportEdge`；`mousedown` → `draggingSelection=true` + `hideEcho()`；`scroll`（passive）→ `hideEcho()` + `scheduleMarginMarkersSync()`；`mouseup`/`touchend` → 16ms 后 `syncSelectionFromDoc`；`keyup`（Shift/方向键/非折叠选区）→ 60ms 后同步；`selectionchange` → 90ms 后同步。
- 选区同步 `syncSelectionFromDoc()`（ts:1518-1546）：>4000 字丢弃；算几何 → `openSelectionPill()` + `positionSelectionPill()` + `send({kind:'selection'})`；顺带 `lookupOfflineFootnote()` 决定注脚可用性、`updateStableAnchor()`。
- 墨条：`mousedown` preventDefault（防失焦，ts:2018）；`.hl-dot` click → `requestHighlight(color,false)`（ts:2035）；`#footnote-btn` → 命中开 `openOfflineFootnoteCard()`，未命中开 `openFootnoteMissCard()`（ts:2022-2029）；`#echo` → `requestEcho()`；`#excerpt-btn` → `requestExcerpt()`（发 `copy` 事件 + 播报，ts:1956-1964）；`#fn-close` → 关卡 + 焦点回注脚按钮。
- 边标 `.margin-mark` click → `openEchoForHighlight(item)`（发 `echo`，ts:1185-1188）；已有划线 click（epub.js 注解回调，ts:1211-1223）→ 同样开回响。
- 回退条：go / close / pin 三个 click；`mouseenter/leave`、`focusin/out` 暂停/恢复 15s 倒计时（ts:592-608）。
- 听书条 6 个按钮 → `sendTtsControl(action)`：`play_pause` / `prev` / `next` / `rate_up` / `rate_down` / `close`（ts:3460-3465）。
- zen 按钮 click → `send({kind:'zen_action',action})`（ts:2038-2043，仅 `focus_mode` 下生效）。
- 朗读跟随：iframe `wheel` / `touchstart`（passive）→ `pauseTtsFollow()`，4s 内只换高亮不滚动（ts:3353-3358）；有活动选区时也不跟随（`ttsHasLiveSelection()` ts:3362-3372）。
- `visualViewport.resize` → 重定位墨条/注脚卡（ts:3980-3989）；`visibilitychange` → 补 `reflow` 或 `captureLocation`（ts:3970-3979）。

---

## 3　桥接消息清单

**发（web → 宿主）**，`send()` 统一包信封 `{version:1, session, request_id:++counter, ...event}`（ts:228-232）。类型见 `bridge.generated.ts` 的 `BridgeEvent`：

| kind | 字段 | 触发点 |
|---|---|---|
| `ready` | — | 脚本末尾（ts:3991） |
| `opened` | — | `open()` 完成（ts:2938） |
| `selection` | `text, cfi` | 选区稳定（ts:1545） |
| `echo` | `text, cfi` | 回响按钮 / Ctrl+Enter / 边标 / 划线点击 |
| `footnote` | `text, cfi?` | 类型里有，**当前 reader.ts 未发送**（只有注脚卡本地渲染） |
| `highlight` | `text, cfi, color?, open_note` | `requestHighlight()`（ts:1965-1979） |
| `copy` | `text, cfi?` | 摘录（ts:1958） |
| `edge` | `text:'top'|'bottom'|'none'` | `reportEdge()` |
| `palette` | — | Ctrl+K |
| `location` | `cfi, chapter, progress?` | `sendLocation()`（ts:1370-1383） |
| `toc` | `entries:[{label,href}]` | `open()`（ts:2916） |
| `search` | `text?, results:[{cfi,excerpt,chapter}], search_id?, cancelled` | `searchBook()`（ts:3007-3055） |
| `error` | `text` | `failure()`（ts:1018-1028） |
| `zen_action` | `action: ZenAction` | zen 按钮 / Ctrl+F |
| `escape` | — | Esc 末层 |
| `tts_control` | `action: TtsControlAction` | 听书条 6 按钮 + Esc |

**收（宿主 → web）**，`window.glowReceive(cmd)`（ts:3705-3745）：校验 `version===1`、`session` 匹配、`request_id` 严格递增（否则丢弃）；全部串行在 `queue` promise 链上；`configure` 在 relocating 期间合并为 `queuedConfigure`。

| kind | 字段 | 处理 |
|---|---|---|
| `open` | `url, cfi?, highlights?, theme, mode?` | `open()`：fetch → `ePub()` → 目录 → `mountRendition()` → `displayChapter()` → `opened`；75s watchdog |
| `configure` | `theme?, mode?` | `reflow()`（ts:3129） |
| `locate` | `cfi? / href?, pulse?` | `displayChapter()` → `showJumpBack()` → `applyLocatePulse()` |
| `prev` / `next` | — | `rendition.prev()/next()` + `captureLocation()` |
| `restore` | — | `reflow()` |
| `search` | `query, search_id?` | `searchBook()`（代数取消 `searchGeneration`） |
| `highlight` / `unhighlight` | `highlight:{id,cfi,text?,color?}` / `cfi` | 增删 `bookHighlights` + epub.js 注解 + 边标 |
| `tts_highlight` | `text, chapter?, index?, total?, state?, rate?, hint?, sleep_remaining_secs?` | 句子未变且高亮仍在 → **只刷状态条**（early-return，ts:3805-3808）；否则 `highlightTtsSentence()` + `updateTtsBar()` |
| `tts_clear` | — | 清高亮 + 隐藏条 |

`BridgeTheme` 字段：`id, paper, text, accent, font, font_size, line_height, width, font_url?, reduced_motion, warm_filter?, locale?, focus_mode?, book_title?, book_style?`。
调试探针（非桥接）：`__glowDebug()` / `__glowCheckRestore()` / `__glowLayoutProbe()`（ts:3900-3948）。

---

## 4　排版与主题

- **宿主题色**：`applyTheme()`（ts:1646-1696）把 `theme.paper/text/accent` 写成 `--paper / --ink / --accent`，`--muted-ink` 由 `mutedInkColor()` 给出（内置 9 套空间表 `THEME_MUTED` ts:633-660，未知主题按对比度推导）。
- **其它根变量**：`--font`(bodyFontStack) / `--size` / `--leading` / `--width` / `--glow-width` / `--progress`；`data-theme / data-dark / data-reduced-motion / data-warm-filter / data-focus / data-glow-mode`（ts:1650-1683）。`data-dark` 只改 4 个墨色 + `--muted-ink`（css:16）。
- **iframe 内**：`syncIframeCssVars()` 写 `--glow-paper/ink/accent/font/font-size/line-height/width` 与 `color-scheme`（ts:1384-1398）；`styles()`（ts:1399-1428）是注入的规则表（`line-break:strict`、`text-spacing-trim:space-all`、`font-synthesis:none`、`font-feature-settings:"chws" 0` 规避 LXGW 1.53x chws bug、book_style 2em 缩进 + 两端对齐）。
- **切主题路径**：`configure` → `reflow()` → `applyTheme(inPlaceOnly)`；已 styled 的文档只改变量 + `syncIframeFont()`，不重排（ts:1684-1695）。
- **字体**：`reader.css:6-11` 6 条 `@font-face`（LXGW WenKai Lite Regular/Medium + Newsreader 16pt，`font-display:swap`，unicode-range 分 CJK/Latin）；`embeddedFontCss()` / `bodyFontStack()` / `syncIframeFont()`（ts:1712-1778）把同样的 face 注入 iframe；`theme.font_url` 导入字体优先且不与内嵌族重名（`embeddedKaiAllowed()` ts:1727）。`doc.fonts.ready` + `loadingdone` → `stabilizeAfterLateAsset()`（ts:1793-1806）。
- **减动**：`html[data-reduced-motion="yes"]`（来自 `theme.reduced_motion`）与 `@media (prefers-reduced-motion:reduce)` 两套块（css:195-202、219-220）；翻页 settle 50ms、环境光 `animation:none`、JS 侧 `PAGE_SETTLE_REDUCED_MS=50`、脉冲改 `static` 2s（ts:1037、3678）。
- **强制颜色**：`@media (forced-colors:active)`（css:179-194、222-225）——去纸色/暖滤镜/上下渐隐、面板改 `Canvas/CanvasText`、按钮改 `ButtonFace/ButtonText`、焦点环 `Highlight`、三角/菱形用 `drop-shadow(CanvasText)` 保住形状辨识。iframe 侧另有一份（ts:1436-1437）。
- **令牌**：`web/src/tokens.generated.css` **尚未被阅读面引用**（文件头自述「Not imported by the reader yet」，等 `docs/lanes/web-quality.md` 的迁移）。当前 `reader.css` 自带 `--ease-out/-move/-exit`、`--dur-enter:140ms`、`--dur-exit:100ms`（css:12-15）。

---

## 5　0 FPS 风险点

| 位置 | 机制 | 静止态是否产生帧 |
|---|---|---|
| reader.css:52-55 `#ambient-light` | `animation-timeline:--glow-scroll` + `timeline-scope` | **否**（滚动驱动，无滚动即无帧；减动/不支持时为静态渐变）。JS 只记录 `data-ambient`（ts:260-263） |
| reader.css:22,39 `#reader` | `transition:opacity 60ms`，`.page-settling` 0.94 | 否；由 `setTimeout` 释放（ts:1039-1047），不用 rAF 防止帧时钟冻结 |
| reader.css:58 `#warm-filter` | `transition:opacity 180ms`（**硬编码 180ms，未走令牌表**） | 否 |
| css:64-67 `.margin-mark` / `::before` | `transition: transform/opacity/inline-size 140ms` | 否；`inline-size` 过渡违反「只动 transform/opacity」（round4 P2-4 未修） |
| css:78-106,112-152,205-206 | 面板 opacity/transform 进出过渡 | 否 |
| css:154-163 `@media (hover:hover)` | hover 态 `:has()` | 否 |
| ts:1134 `scheduleMarginMarkersSync()` | `requestAnimationFrame` 合并，**仅在 scroll / relocated / sendLocation / applyLocale 时触发** | 否 |
| ts:567 / 3407 | 回退条、听书条加 `.is-visible` 的一次性 rAF | 否 |
| ts:3698-3700 定位脉冲 | rAF tick 循环 1500ms + 4 级离散 alpha 台阶 + 100ms 轮询 watchdog | 仅脉冲期间（一次性）；减动改 2s `setTimeout` |
| ts:2047 `nextFrame()` | 布局稳定化用的一次性 rAF | 按需 |
| ts:3950-3968 `ResizeObserver(#reader)` | 24ms 去抖 → `reflow()` | 仅尺寸变化 |
| ts:1465 / 1831 `mousemove`（passive） | 边缘触发专注栏 | **指针移动时每事件执行 `reportEdge`**（只写 dataset + 比较，未强制同步布局）；非指针移动时无帧 |
| ts:1847 / 2845 `scroll`（passive） | 边标 rAF + 滚动稳定后 `captureLocation`（`scheduleScrollSettleCapture` ts:487-493） | 滚动期间有帧 |
| ts:3357-3358 `wheel`/`touchstart`（passive） | 只写时间戳 | 否 |
| 无 `setInterval` | 全文 0 处 | — |

---

## 6　已知弱点

**代码内注释里的降级 / 未实现**
- `footnote` 事件在 `BridgeEvent` 里存在，但 reader.ts **从不发送**（注脚卡纯本地渲染）。
- 不支持 Popover / `focusgroup` 的兜底分支（ts:277-301、1981）；不支持 `scrollbar-color` 的 WebKit 兜底（css:169-175）。
- `syncIframeFont()` 有 2500ms 超时后静默继续（ts:1804）。
- `open()` 失败重试链：换章节重挂载（ts:2920-2933），再失败才 `failure()`。
- 脉冲 `::highlight()` 无法做动画（Chromium 159），改 4 级台阶（ts:125-132）；watchdog 仅为帧时钟停摆兜底。
- `tts_follow` 只在当前章 + 后 3 章内搜句（ts:3528-3552），找不到就静默不高亮。

**a11y 缺口**
- 无 IME / `isComposing` 处理（见 §2.1）。
- EPUB 内容文档**未注入 `lang`**（round4 P2-17 未修）。
- 两枚章节 iframe 标题可能相同 → `frame-title-unique`（round4 P2-16 未修）；`syncFrameTitle()` 只写 `title`（ts:1481-1494）。
- a11y 门禁只跑 `zh-CN`，且默认不扫描 `hidden` 的 `#tts-bar`（round4 P2-18，仅契约侧登记）。
- 墨点无「当前墨色」指示（无 `aria-pressed` / `data-current`）。
- `#jump-back-pin` 按下态只有颜色变化（round4 P2-15 未修）。
- 回退条英文播报仍含 "you can"（ts:572-573，round4 P2-19）。

**round4 评审中「书页 / 微墨条」相关、当前仍未修的项**
- `docs/review/round4-visual-audit.md` §3：四颗墨点外框不统一（三角/菱形小 20%，`border:0;box-shadow:none` 只留 drop-shadow，css:129-131）；注脚禁用态用虚线框（css:126）；墨条在原生 UI 操作（开工具/切侧栏）后不收。
- `round4-code-review.md` P2-10 的一半已修（`#tts-bar-sleep` 现为 `role="timer"`，提示行改 `min(44ch,40%)` 可换行），其余已修：P1-1（专注态 `#tts-bar{display:none}` css:207）、P1-2（标签走 `t()`，`syncTtsBarLabels()` ts:3381-3398）、P1-3（`tts_highlight` early-return ts:3805）、P2-7（听书条走 v2.5 令牌）。
- 仍未修：`.margin-mark::before` 的 `transition: inline-size`（P2-4，css:66）；`.hl-dot` / `.margin-mark` 硬编码曲线与时长（P2-5，css:64-67,121-125）；`#warm-filter` 180ms 硬编码；round4 §2「首次首绘标题被页眉切掉」仅以 `data-boot` 遮罩缓解（css:26），未做真机复验。
- 宿主侧（非本范围）遗留：P0-2 锁态读盘、P1-4 13.8MB 字体未子集化、P1-6 TTS 控件分发无测试。

---

## 7　新增一个「书页内组件」的最短路径

假设新增一个常驻于宿主文档（不进 iframe）的浮层组件 X：

1. `web/src/index.html` —— 加节点（放在 `#jump-back` 之后、`#warm-filter` 之前；带 `hidden` 缺省、`role`/`aria-label` 先写中文占位）。
2. `web/src/reader.css` —— 加选择器：基础态写**退出**参数（`--dur-exit` / `--ease-exit`），打开态写**进入**参数；补 `@media (pointer:coarse)` 44px、`forced-colors`、两处减动块。
3. `web/src/reader.ts` ——
   - 顶部加 `const xEl=document.querySelector<HTMLElement>('#x')!`（ts:193-223 区块）；
   - 加 `showX()/hideX()`（照 `showTtsBar()/hideTtsBar()` ts:3399-3418：先去 `hidden`、**下一帧**加 class；退出等 `TTS_BAR_EXIT_MS` 再回 `hidden`）；
   - 在 `applyLocale()`（ts:1579-1645）里写 `aria-label` / `title` / 可见文字（禁双语）；
   - 若受专注模式影响，在 `applyTheme()`（ts:1646-1696）里加 `data-focus` 分支；
   - 事件绑定放在 `initToolbarRoving` 之后（ts:2018-2045 区块）；若是工具栏，接 `initToolbarRoving(xEl)`；
   - 若需宿主驱动，在 `window.glowReceive` 的 `switch`（ts:3726-3745）加 case；字段需先在 `crates/core/src/bridge.rs` 追加**可选**字段并重新生成 `bridge.generated.ts`（AGENTS §0.2 三条件）。
4. 门禁（AGENTS §6）：`cd web && npm run build`、`task test:web`、`task test:a11y`；动颜色则加跑 tokens 三脚本。
5. 若要进 iframe 内（正文里）：改 `styles()`（ts:1399-1428）而不是 reader.css，并注意 `syncIframeCssVars()` 注入时机与 `prepareContent()` 的 `dataset.glowStyled` 一次性注入。
