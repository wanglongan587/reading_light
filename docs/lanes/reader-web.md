# Lane · reader-web（阅读面 WebView）

分支 `lane/reader`，worktree `E:/wt/reader`，提交 `523b7b2`。只改动了本 lane 允许的 6 个文件（`web/src/reader.ts`、`web/src/reader.css`、`web/src/index.html`、`web/tests/reader.spec.ts`、`web/test-server.mjs`，以及构建产物 `web/dist/*`）。**没有改动任何 Rust 代码**，因此 `cargo fmt` / `cargo clippy` 不适用；未触碰 `crates/core/src/bridge.rs` 与 `web/src/bridge.generated.ts`。

## 做了什么

### 1. 书籍体例（book_style）

- `syncIframeCssVars()` 把 `theme.book_style` 同步到 iframe 根：`root.dataset.bookStyle = theme.book_style ? 'yes' : 'no'`（钩子 `html[data-book-style="yes"|"no"]`）。
- 注入 iframe 的 `styles()` 新增书籍体例规则（仅在 `data-book-style="yes"` 时生效）：
  - `html[data-book-style="yes"] p { margin:0 !important; text-indent:2em; text-align:justify; text-justify:inter-character }`
  - 标题 / 列表 / 块引用 / 表格 / pre：`text-indent:0`
  - `blockquote|li|dd|td|th` 内的 `p`：`text-indent:0`
  - 首段：`:is(p:first-of-type,p:first-child)`、标题后首段 `:is(h1..h6)+p`：`text-indent:0`
  - 居中 / 右对齐段落：`p[data-glow-align="center"|"end"]` 不缩进且保持原对齐
- 居中段落由 `markBookStyleAlignment(doc)` 在**注入我们自己的样式表之前**读取出版方 `getComputedStyle(p).textAlign`，写成 `data-glow-align` 属性（只在首次 `prepareContent` 时执行一次），避免书籍体例把居中段强行两端对齐。
- 缺省 / false 时保持现代体例（`p{margin-bottom:0.95em}`、无缩进），`configure` 可热切换（走既有 `applyTheme(true)` → `syncIframeCssVars`）。

### 2. 跳转命中脉冲（locate pulse）

- 只用 CSS Custom Highlight API，**不新增任何 DOM 节点**：`doc.defaultView.CSS.highlights.set('glow-locate-pulse', new Highlight(range))`。
- 钩子：注册表名 `glow-locate-pulse`；iframe 根属性 `html[data-glow-pulse="fade"|"static"]`；注入样式里的 `@property --glow-pulse-alpha` + `@keyframes glow-locate-pulse` + `::highlight(glow-locate-pulse){background-color:color-mix(in oklab,var(--glow-accent) calc(var(--glow-pulse-alpha)*32%),transparent)}`。
- 匹配：`findPulseRange()` 先做大小写不敏感的 `indexOf`，失败再用「每个字符之间允许 `\s*`」的正则（跨空白）；仍找不到则 `pulseFallbackRange()` 退化为整段（优先 `cmd.cfi` 所在块，其次章节第一个 `p`）。搜索范围限定在 locate 刚打开的那一章（`book.spine.get(currentCfi).index`），避免上一章残留 iframe 吞掉脉冲。
- 时序：正常 1500ms 动画（1400ms 保持 + 200ms 淡出），1560ms 删除注册表项与属性；`reduced_motion` 下 `data-glow-pulse="static"`（无动画）2000ms 后移除。`open` / 新的 `locate` 会先 `clearLocatePulse()`。

### 3. 选区「摘录」动作

- `index.html` 新增 `<button id="excerpt-btn" class="pill-action" aria-label="摘录这句为引文">`，**放在 `#echo` 之后、不新增分隔符**，微墨条仍是三组（墨点 / 注脚 / 回响+摘录）。既有断言 `#note-btn`、`#copy-btn` 数量为 0 仍成立。
- `requestExcerpt()` 走**现有** `copy` 事件（未改契约）：中文 `「<选中文本>」—— 《<书名>》`，英文 `“<text>” — <Book Title>`；`theme.book_title` 缺失时省略出处。发送后 `announceLive` + 收条。
- 命中区沿用 `.pill-action`（32×32，`pointer:coarse` 44×44），键盘可达（`initToolbarRoving(pill)` 的 roving tabindex / focusgroup）。

### 4. 本章剩余阅读时间

- `index.html` 在 `#zen-bottom-bar` 末尾新增 `<span id="zen-remaining" hidden>`；CSS `#zen-remaining{...font-variant-numeric:tabular-nums;pointer-events:none}`（与 `#zen-pct` 一样不拦截指针）。
- `estimateReadingMinutes()`：CJK 300 字/分钟（`[\u2E80-\u9FFF\uF900-\uFAFF\uFE30-\uFE4F\uFF00-\uFFEF\u3000-\u303F]`）+ 西文 220 词/分钟；`remainingChapterText()` 取当前章节 DOM 文本并按 `content.range(currentCfi)` 切掉已读部分。
- 文案：`<1` → 「不到 1 分钟」（EN `Under 1 min left`），否则 「本章约 N 分钟」（EN `About N min left`）。仅 `theme.focus_mode` 为真时写入并取消 `hidden`，离开专注即清空并隐藏；底栏本身是边缘唤起，不新增常驻项。`sendLocation()` / `applyTheme()` / `reflow()` 就地主题分支都会刷新。

### 5. 主会话追加的两条

- **scrollable-region-focusable**：改的选择器是 epub.js 滚动容器 **`.epub-container`（运行时 id 为 `#epubjs-container-<uuid>`）**——`syncReaderContainerA11y()` 给它 `tabindex="0"`、`role="region"`、`aria-label`（复用 `applyLocale` 里 `#reader` 的双语文案「电子书正文」/「Book content」，随 locale 更新；章节级标题仍由 `syncFrameTitle` 写在 iframe 上）。在 `attached` / `rendered` / `applyLocale` 三处调用。CSS 新增 `.epub-container:focus-visible{outline:2px solid var(--accent);outline-offset:-2px}`。键盘契约未变：容器聚焦时方向键仍由 `onKey` 翻页（`isToolbarFocused` 不含容器），F6 / Ctrl+F / Ctrl+K 照旧。
- **跳转回退条双语与命中区**：`applyLocale()` 里 `#jump-back` 的 `aria-label`（跳转回退 / Jump back）与 `#jump-back-close` 的 `aria-label`+`title`（关闭回退条 / Close jump back bar）改为双语；CSS `#jump-back-close` 由 28×28 提到 `min-inline-size:32px;min-block-size:32px`（`pointer:coarse` 仍 44×44）。

### 新增 Playwright 用例（6 条）

1. `book style indents and justifies body paragraphs, keeps headings, centred, quoted, listed and opening paragraphs flush, and hot-switches`
2. `a locate pulse marks the target line once, fades out, and leaves no DOM or highlight-registry residue`
3. `a locate pulse under reduced motion stays static and is removed after two seconds`
4. `selection excerpt action returns a formatted quote through the existing copy event`
5. `focus mode bottom bar estimates the remaining chapter time and hides it outside focus mode`
6. `the scrollable EPUB region is keyboard focusable, named, and still pages with arrow keys`

新增夹具路由 `GET /style-sample.epub`（`web/test-server.mjs`，内存生成）：第 1 章覆盖标题 / 首段 / 行内居中 / 样式表居中 / 块引用 / 列表；第 2 章为 30 段共 930 个 CJK 字符（≈3.1 分钟 → 「本章约 3 分钟」）。

## 验证命令与结果

```
cd web && npm run build                 # tsc --noEmit + esbuild，干净
GLOW_E2E_PORT=4201 npx playwright test --project=reader
```

- 基线（改动前）：`40 passed (1.8m)`。
- 最终全量：**`46 passed (2.4m)`**（既有 40 条 + 新增 6 条，全绿）。
- 中途修过两处：① 我的 pulse 用例一度在上一章的残留 iframe 上命中（已把搜索范围限定到 locate 目标章节）；② 既有 `stage05 P2-03` 断言 `#selection-pill .pill-action` 计数为 2，新增摘录动作后应为 3 —— 已把该断言改为 `toHaveCount(3)` 并补一条 `.pill-sep` 计数为 1 的断言，用来继续锁住「三组结构」。这是唯一被修改的既有断言。

## 与 DESIGN.md 的关系

- **§2.3 / clreq**：书籍体例（2em 缩进、两端对齐、段距 0）作为可开关体例实现，默认仍是无缩进 + 0.95em 段距的现代体例，两种体例不再混用（对应 R05 差距表第 4 条）。
- **§4.1 第一阶仅三组**：摘录并入既有动作组，未新增第四组、未新增分隔符；复制仍走 `copy` 事件，未扩契约。
- **§3.2 / 留存契约「阅读 ≤4、专注 ≤2」**：章节剩余时间只出现在边缘唤起的专注底栏内，非专注模式清空并 `hidden`，不新增常驻项。
- **§6 动效**：脉冲淡出只改高亮墨色的 alpha（注册自定义属性驱动），不触发布局；`reduced_motion` 下改为静态 2 秒后移除。
- **§8 第 29 项 / §2.3 命中区**：回退条标签双语、关闭钮 32×32。
- **WCAG 2.1.1**：滚动容器可聚焦 + `role=region` + 可访问名称。

## 风险与未完成项

1. **脉冲淡出是「颜色/自定义属性」动画**，不是 `transform/opacity/clip-path`——高亮伪元素无法用 `opacity` 淡出，这是唯一可行的方式；淡出段 200ms，符合时长上限。
2. **`::highlight()` 依赖 Chromium 105+ / WebView2 Evergreen**；不支持时 `applyLocatePulse` 直接静默跳过（不报错、不降级为包裹 span，避免改 iframe DOM 造成 CFI 漂移）。
3. **脉冲不滚动**：只在 locate 已定位的章节内标记；若命中位置在视口外不会自动滚动（保持 locate 既有定位行为）。
4. **居中段落识别**依赖阅读时读取一次 `getComputedStyle`；出版方若在阅读过程中用脚本改变对齐，不会重新标记。
5. **`.epub-container` 在分页模式下也带 `tabindex=0`**（分页时容器不可滚动，多一个 Tab 停靠点）；为保证任何模式下 axe 规则都通过而未按模式切换。
6. **剩余时间按 DOM 文本估算**，含图片/表格章节会略微高估；未做缓存，长章节每次位置变化会重算一次文本。
7. 未在真实 WebView2 运行时上冒烟（仅 Playwright Chromium）。

## 需要主会话裁决的事项

1. 既有断言 `#selection-pill .pill-action` 由 2 改为 3（stage05 P2-03）——这是新增摘录动作的直接后果，请确认 docs lane 的 N-04 记录与之一致。
2. `BridgeTheme.book_style` / `BridgeCommand::Locate.pulse` 仍是可选字段；原生侧（`crates/desktop`）是否已把书籍体例开关与 pulse 文本接上，本次未在允许文件范围内，未做核验。
3. 章节剩余时间的英文文案我定为 `About N min left` / `Under 1 min left`（DESIGN 未规定），如需统一措辞请指示。
