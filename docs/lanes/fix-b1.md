# Lane · fix-b1（阅读面视觉/代码评审修复）

分支 `lane/fix-b1`，worktree `E:/wt/fix-b1`。**只改动了本 lane 允许的 3 个文件**（`web/src/reader.ts`、`web/src/reader.css`、`web/tests/reader.spec.ts`）；`web/src/index.html` 本次无需改动。未触碰 `crates/core/src/bridge.rs` 与 `web/src/bridge.generated.ts`，未改任何 Rust 代码。

> 构建产物 `web/dist/reader.css` / `web/dist/reader.js` 已被 `npm run build` 重新生成（这两个文件在仓库里是**被跟踪**的），按「只允许修改任务列出的文件」**未提交**，见「需要主会话裁决的事项」。

## 做了什么

### F8　脉冲定位不准 + 无播报

- `findPulseRange(doc, needle, root = doc.body)` 现在接受查找根节点；`textNodes(doc, root = doc.body)` 同步支持任意子树。
- 新增 `locatePulseScope(content, cfi)`：把 locate 目标 CFI 解析成「CFI 起点所在节点」与「该节点最近的块级段落（`p,li,dd,dt,blockquote,h1..h6,div`）」。
- `applyLocatePulse(text, cfi)` 的查找顺序改为任务要求的三级：
  1. **目标 CFI 对应的节点内**查找脉冲文本（同词多次出现时不再落到章节第一处）；
  2. 找不到 → 退到**目标所在段落的整段**（`selectNodeContents(block)`）；
  3. 仍然没有目标（无 CFI / CFI 解析失败）才**整章**查找，再退回原有的 `pulseFallbackRange()`。
- 脉冲成功写入注册表后调用一次 `announceLive(t('已定位到这一句','Located this line'))`，走 `#live-feedback`（`role=status` `aria-live=polite`）；`pulse` 缺省时不播报。
- `next` / `prev` 两个命令分支新增 `clearLocatePulse()`（原来只有 `open` / `locate` 会清）。

### M1　阅读面默认持续取帧

- CSS：删除 `@keyframes ambient-drift`、`animation: … 54s infinite alternate`、常驻 `will-change:transform`，以及两条已失效的减动规则（`@media (prefers-reduced-motion)` 与永远命中不了的 `html[data-reduced-motion="true"]`，见 R01 差距表第 3 条）；渐变本身（角部色偏 ≤3%）**原样保留**。新增 `#ambient-light.is-breathing{will-change:transform}`——`will-change` 只在真正出帧时存在。
- `reader.ts` 新增有限呼吸控制器（WAAPI）：`AMBIENT_CYCLE_MS=54000`、`AMBIENT_CYCLES=3`（≈2.7 分钟）、关键帧与原 CSS 完全一致。
  - `wakeAmbientBreath()`：打开书（`open` 结束）、滚动（`.epub-container` 的 scroll 监听）、翻页/跳转（`next` / `prev` / `locate`）时唤醒；**正在呼吸时不会重置周期**，只有停住后才重新起一轮。
  - 周期跑完（`onfinish`）即 `cancel` 并移除 `is-breathing` → 静态渐变、无动画、无 `will-change`，直到下一次交互。
  - `ambientMotionAllowed()`：`theme.reduced_motion`、系统 `prefers-reduced-motion: reduce`、`document.hidden` 任一为真即**始终静态**；`applyTheme()` 与 `reflow()` 就地分支都会立刻停掉正在跑的呼吸；`visibilitychange` 隐藏时停止（恢复可见后不自动重启，等下一次交互）。

### M2　字体族缺失

- `html,body` 增加 `font-family:"Microsoft YaHei UI","PingFang SC","Noto Sans CJK SC",system-ui,sans-serif`。
- `#selection-pill` 补 `font:500 13px/1.2 "Microsoft YaHei UI","PingFang SC","Noto Sans CJK SC",system-ui,sans-serif`（与 `#zen-bar` / `#jump-back` 同一栈，不再落到 16px Times New Roman）。

### M4　注脚卡关闭钮

- `#fn-close` 的 `min-inline-size/min-block-size` 从 28px 改为 **32px**（与 `#jump-back-close` 一致；`pointer:coarse` 下仍是 44px）。

### A3　微墨条盖住上一行

- 新增 `nearestTextLineAbove()`：遍历正文文本节点的实际行盒，取「严格在选区上沿之上、且最靠近」的那一行（同一行的多个矩形合并成一个盒），并裁剪到可见区域。
- `SelectionGeometry` 增加 `lineAbove`；`positionSelectionPill()` 的 `fitsClean()` 现在同时避让**选区所在行 + 上一行**，因此「上方」候选只有在段间空隙足够大时才会落在那里，否则按既有顺序翻到下方 / 侧边。
- `__glowLayoutProbe()` 增加 `lineAbove` 与 `overlapPillVsLineAbove`，供断言使用。

### A4　页边色标离正文 174px

- `.margin-mark` 改为 `right:max(2px, calc((100vw - var(--glow-width)) / 2 - 40px))`。
- 宿主文档此前**没有** `--glow-width`（只在 iframe 里设过），因此在 `applyTheme()` 与 `reflow()` 就地分支把 `--glow-width` 写到宿主 `documentElement`（与 `--width` 同源）。窄窗下 `max()` 仍保证贴边 2px。

### A5　blockquote 无视觉标识

- 注入样式 `blockquote` 增加 `border-inline-start:1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent); padding-inline-start:1em`（§2.2 的 12% 结构线，**不加背景**，既有「blockquote 背景保留」断言仍成立）。

### A6　选区底色与四色墨痕不是一套语言

- `::selection` 由 `color-mix(in oklab, var(--glow-accent) 28%, transparent)` 改为 `color-mix(in oklab, var(--glow-ink) 12%, transparent)`，页面上唯一的彩色标记只剩四色墨。

### A11　派生 muted 比主题 muted 更淡

- 新增 `THEME_MUTED`（九套内置空间的 muted，抄自 `crates/core/src/model.rs::themes()`；桥接契约没有 `muted` 字段，只能在阅读面镜像）。
- `mutedInkColor(paper, text, themeId)`：主题 id 已知 → 直接用主题 muted；自定义主题（`custom-<uuid>` 等）才派生。
- 保护：已知 muted 若相对**实际** paper 达不到 4.5:1（保留了内置 id 却改过颜色的历史状态），仍回退派生，避免出现对比度回归。

### 测试（`web/tests/reader.spec.ts`，新增 5 条）

1. `a locate pulse marks the occurrence at the locate target, announces once, and clears on page turns`（F8）：用 `search` 拿真实 CFI，定位到第 21 次出现，断言脉冲落在目标段落而非章节首处；断言 `#live-feedback` 播报；断言目标段落内找不到文本时退化为**该段整段**；断言 `next` / `prev` 立即清掉脉冲。
2. `the ambient light breathes for a bounded number of cycles, then rests static until the next interaction`（M1）：`iterations===3`、`duration===54000`、`animation-name:none`；`finish()` 后 0 个动画、`will-change:auto`、`transform:none`、渐变不变；翻页唤醒；减动静态；`document.hidden` 停止。
3. `reading chrome uses the UI font stack, a 32px footnote close button, and page-margin highlight markers`（M2 / M4 / A4）。
4. `quoted text carries a 12% structural ink line, selection uses ink, and known themes keep their muted tone`（A5 / A6 / A11）：用计算样式断言 1px 实线、`oklab(... / 0.12)`、`padding-inline-start === 1em`、无背景；`::selection` 与结构线同色；`--muted-ink` 对 forest/night 取主题值、自定义 id 派生且 ≥5:1。
5. `the micro-ink bar never covers the text line above the selection`（A3）：`overlapPillVsLineAbove <= 0.01`。

## 验证命令与结果

- `cd web && npm run build`（`tsc --noEmit` + esbuild）→ 干净，无错误。
- `cd web && GLOW_E2E_PORT=4212 npx playwright test --project=reader` → **51 passed**（既有 46 条 + 新增 5 条，全绿，1.7m）。
- 反向验证（临时改回旧实现后重跑，确认新断言真的会失败）：
  - 把 `locatePulseScope()` 短路成整章查找 → F8 用例失败（`Expected: "p21" / Received: "p1"`）；
  - 把 `lineAbove` 从避让集合里去掉 → A3 用例失败。
  - 两次临时改动均已还原并重新 build。
- `cargo fmt --all -- --check` → 干净（本次未改 Rust，`cargo clippy` / `cargo test` 不适用，未跑）。
- 未执行 `npm install` / `npm ci`；未修改 `E:/reading_light`。

## 与 DESIGN.md 的关系

- §6.3「静止态严格 0 FPS」/ WCAG 2.2 SC 2.2.2：M1 把常驻无限动画改成有界呼吸，跑完即注销；减动、隐藏窗口一律静态（符合 R01「氛围层预算表」L0 档的降级要求）。
- §2.2「12% 结构线 / 页面唯一的彩色标记只有四色墨」：A5 的 blockquote 结构线、A6 的 12% 墨色选区。
- §2.3「禁用 Times New Roman、桌面命中区 ≥32×32」：M2 字体栈、M4 关闭钮。
- §4.1 微墨条优先落在选区上方：A3 在此基础上增加「不盖住上一行」，优先落在段间空隙。
- §3.5 / 留存契约 N-03「读屏播报一次跳转结果」：F8 的 `#live-feedback` 播报。

## 风险与未完成项

1. **宿主目前不会触发脉冲**：`crates/desktop/src/app/actions.rs` 三处仍是 `pulse: None`（1831 / 1837 / 2907），所以 F8 的作用域定位与播报在真实应用里要等宿主接线后才会生效；本 lane 不含 Rust 文件，未改。
2. **A11 的主题 muted 是硬编码表**：桥接契约 `BridgeTheme` 没有 `muted`，阅读面只能镜像九套内置值。若用户把内置主题复制成自定义主题（`duplicate_theme` 会改成 `custom-<uuid>`），会走派生分支——这是预期行为；但如果历史状态保留了内置 id 却改过颜色，会命中 4.5:1 保护并回退派生（与原生外壳的 muted 可能不一致）。
3. **A3 会让微墨条更常翻到选区下方**：条高约 44px，行距约 38px、段间距约 19px，上方候选多数时候放不下；因此「优先落在段间空隙」只在空隙确实够大时成立。既有 P1-02（卡片 / 条 / 选区行两两不相交）全绿，但真实观感建议合并后看一次截图。
4. **A4 依赖宿主 `--glow-width`**：由 `applyTheme()` / `reflow()` 写入；首次 open 之前 `#margin-markers` 为空，不会出现未定义变量的中间态。
5. 视觉基线会变（选区底色、blockquote、页边色标、条的位置），主会话合并后需统一 `--update-snapshots`。
6. `web/src/index.html` 未改动（不需要）。

## 需要主会话裁决的事项

1. **`web/dist/*` 是否随本 lane 提交**：`web/dist/reader.css` 与 `web/dist/reader.js` 是被跟踪的构建产物，`npm run build` 后已变更；本 lane 的允许文件清单不含它们，故**未提交**（工作区保留改动）。合并后请先 `cd web && npm run build` 再跑任何测试 / 打包；若希望与上一条 reader lane 一样把产物一起入库，请另行指示。
2. **宿主 `pulse` 接线**（`actions.rs` 三处 `pulse: None`）属于 desktop lane；是否在本轮一并接上，请裁决。
3. **A11 的长期方案**：若希望阅读面与原生外壳严格同色，建议按 DESIGN §7.3 走升版流程给 `BridgeTheme` 增加可选 `muted` 字段（当前只能硬编码镜像）。
