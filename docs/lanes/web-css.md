# Lane · web-css（第五轮，从被超时停止的 worktree 恢复）

提交 `54934bb`（`feat(web): lane/web-css`），父提交 `ca4245e`（DESIGN v2.6 就地修订）。改动 3 个文件：`web/src/reader.css`（+97 / −26）、`web/src/index.html`（+8 / −7）、`web/tests/reader-css.lane.spec.ts`（+411，新增）。**没有改任何 Rust、没有改 `web/src/reader.ts`、没有碰 `crates/core/src/bridge.rs`、`web/src/bridge.generated.ts` 与 `design/tokens/**`。** 该 lane 在提交前被工作流超时杀死，代码由主会话从 worktree 恢复并合并进 `main`；lane 自己没有写过报告，也没有跑完自测。下面的行号都是**当前 `main` 工作区**里的真实行号（用 `git show 54934bb` 逐条核对过）。

## 做了什么

1. **墨条四形统一外框与视觉等大**（评审 `docs/review/round4-visual-audit.md` §3 建议 1；R07 的「四色 + 四形状」前提）
   - `reader.css:151` `.hl-dot::before` 去掉 transition，只留 18px 墨点 + 2px 纸色描边 + 1px 墨色发丝外环；`reader.css:147` `.hl-dot` 的 transition 收敛为 `transform var(--dur-enter) var(--ease-out)`。
   - 三角（rose）与菱形（prism）改由两层**未裁剪**的层画外框：`reader.css:168` `.hl-dot .hl-ink`（2px 纸色描边，z-index 1）与 `reader.css:172` / `175` 的 `::after`（1px 墨色发丝，z-index 0），两者用「墨形按 2px / 3px 圆盘膨胀」写死的 `clip-path: polygon(...)`（`reader.css:171/172/174/175`）。宿主侧对应新增两个 `<span class="hl-ink" aria-hidden="true">`，**只加在 rose / prism 两颗上**（`index.html:65/66`）。
   - 视觉等大而非盒子等大：`reader.css:170` rose `::before` 20.88px、`reader.css:173` prism `::before` 19.98px（圆 / 方仍是 18px）。
   - 删掉原先给两颗裁剪形状兜底的 `filter: drop-shadow(0 0 1px …)`。
2. **禁用态去虚线**（评审 §3 建议 2）— `reader.css:185` `.pill-action[aria-disabled="true"]` 只留 `color: var(--muted-ink)`，删掉 `border: 1px dashed color-mix(… --muted-ink 45% …)`；`reader.css:186` 图标同色。
3. **当前墨色环**（评审 §3 建议 3）— `reader.css:223` `.hl-dot[aria-pressed="true"]::before{box-shadow:0 0 0 2px var(--accent)}`；rose / prism 用 `::after` 换成 `--accent` 并换更大的多边形（`reader.css:224–226`）。`aria-pressed` 由 web-ts lane 写入（`web/src/reader.ts:223`），本 lane 只提供样式，并把规则放在 hover 规则**之后**，保证「悬停且当前」仍显示当前环。
4. **margin-mark 死 transition 修复**（R17 摘要 1）— `reader.css:89` / `93` 把 `inline-size` 与 `ease` 换成 `transform` / `opacity` + v2.5 令牌。hover 早已改成 `transform: scaleX(1.4)`，原来的 `inline-size` transition 从不触发。
5. **hover / active 收敛到令牌**（R17 摘要 1、R18 摘要 5）— `.zen-btn`（`reader.css:114`）、`.pill-action`（`reader.css:181`）、`.hl-dot`（`reader.css:147`）的 transition 只留 `transform var(--dur-enter) var(--ease-out)`；hover 的 `background` / `border-color` / `box-shadow` 改为**瞬时**（不再过渡绘制属性）；`reader.css:211` `.hl-dot:hover{transform:scale(1.16)}` 取代原来的 `::before` 缩放；`reader.css:176` `.hl-dot:active{transform:scale(.94)}`。
6. **warm-filter 拆进出**（R17 摘要 1、R18 摘要 5）— `reader.css:84` 基础态 `transition: opacity var(--dur-exit) var(--ease-exit)`，`reader.css:85` / `86` 开启态 `var(--dur-enter) var(--ease-out)`（原来是单条 180ms，既不是 140ms 进入也不是 100ms 退出）。
7. **静态纸纹层**（R06 摘要 1）— `index.html:6` 新增 `<div id="paper-grain" aria-hidden="true">`；`reader.css:77` `:root{--glow-grain:url("data:image/svg+xml,…feTurbulence…")}`（本项目自写，无第三方代码、无图片请求、无动画）；`reader.css:78` `#paper-grain`（`display:none`、`background-color: var(--ink)`、`opacity:.035`、mask = 颗粒 tile ∩ 正文列遮罩、`mask-composite: intersect`）；`reader.css:79` `html[data-grain="yes"]` 才 `display:block`；`reader.css:80` `data-grain="no"` / `data-reduced-motion="yes"` / `data-eink="yes"` 关闭；`reader.css:245` forced-colors 下隐藏。
8. **图标 2px**（DESIGN §2.3 v2.6「图标几何」；评审 §4「图标视觉重量」最接近）— `index.html:41/48/70/74/78` 五处内联 SVG 的 `stroke-width` 由 1.8 改为 2（听书条上一首 / 下一首、注脚、回响、摘录）。
9. **muted-ink 对齐令牌**（R18 摘要 5）— `reader.css:12` `:root` 的 `--muted-ink` 由 `#4a627a` 改为 `#425f7d`（= `design/tokens/glow.tokens.json` 的 forest muted）；`reader.css:16–20` **删除** `html[data-dark="yes"]` 里的 `--muted-ink:#b4c2bc`（该块现在只剩四个 `--hl-*`），并留注释说明三套暗色空间各有自己的 muted。
10. **ambient-light 不覆盖正文栏**（R18 摘要 5）— `reader.css:63` 给 `#ambient-light` 加 `mask-image` / `-webkit-mask-image`：正文列左右各 32px 内 alpha 0，再向外 48px 羽化；列宽取 `--glow-width`（`reader.ts:1798` / `3545` 写入的 `theme.width`），兜底 680px。
11. **forced-colors 与减动分支同步** — `reader.css:242–260` 用 `.hl-ink` / `::after` 重写强制颜色下的描边（`.hl-ink` 取 `CanvasText`、`::after` 透明、`aria-pressed` 取 `Highlight`），只给 `.margin-mark` 保留 `drop-shadow`；`reader.css:267` / `268` 减动分支改为取消 `.hl-dot:hover` / `.hl-dot:active` 的 transform。
12. **新增 `web/tests/reader-css.lane.spec.ts`**（411 行、7 条用例，跑在既有 `lane` project：`web/playwright.config.ts:78` 的 `testMatch: /\.lane\.spec\.ts$/`）：四形同框同视觉尺寸（4× CDP 截图像素测量，不是读声明）、当前墨色环不移动任何东西、禁用态无虚线、hover / press / margin-mark 只过渡可合成属性且用 v2.5 令牌、warm-filter 进出时长（0.1s / 0.14s + 两条曲线）、纸纹静态且不入正文列、ambient-light 遮罩。

### 任务点名核查的两项

- **`--muted-ink` 是否真的由 `reader.ts` 按空间写入：是的，而且不是本轮新增的。** `web/src/reader.ts:653` `THEME_MUTED`（forest `#425F7D` / paper `#5C554D` / night `#9FB8AF` / prism `#9BA9BC` / totoro / spirited / howl / kiki / lantern 九个）、`reader.ts:664` `mutedInkColor()`、`reader.ts:1790–1793`（`applyTheme()`）与 `reader.ts:3535–3538`（就地重排分支）都执行 `document.documentElement.style.setProperty('--muted-ink', mutedInk)`；`--paper` / `--ink` 的写入点只有这两处，muted 与它们同处一块，不存在漏写路径。`git log -S THEME_MUTED -- web/src/reader.ts` 只有一条 `f231d03`（远早于本轮），`git show ca4245e:web/src/reader.ts` 里这段代码已存在。**因此 `54934bb` 提交信息里「web-ts 未实现该写入，集成阶段必须补上」这条「已知缺口」是过期的**——它写于 worktree 里的旧基线，代码本身没有缺口。（我未运行浏览器；这是读码结论。）
- **纸纹层在宿主层做了什么、iframe 内有没有对应注入：宿主层只有 `index.html:6` 的一个 `aria-hidden` 空 `div` + `reader.css:77–80` 的样式，iframe 内没有任何注入。** 全仓库搜索 `data-grain` / `paper-grain` / `glow-grain` 只命中 `web/src/index.html`、`web/src/reader.css`、`web/tests/reader-css.lane.spec.ts`（用例自己 `page.evaluate` 写 `document.documentElement.dataset.grain = 'yes'`）与研究文档；`web/src/reader.ts` 里**没有** `data-grain` 写入，注入 iframe 的 `styles()`（`reader.ts:1496–1497`）也没有纸纹规则，且 `html` 与 `body` 的背景仍被写死为不透明的 `var(--glow-paper) !important`。这正是 R06 摘要 1 明确反对的形态（「纸纹必须注入 iframe，不能放在宿主层」）。见「需要别人配合」与「未完成与风险」。

## 验证证据

**已合并但未完成 lane 自测。** 该 lane 在提交前被工作流超时杀死：没有写过 lane 报告，也没有跑过自己新增的 `web/tests/reader-css.lane.spec.ts`（7 条用例**从未执行过**）。合并后由主会话跑的门禁（不是本 lane 的自测）：

| 门禁 | 结果 | 备注 |
|---|---|---|
| `npx tsc --noEmit` + `npm run build`（`cd web`） | 通过 | 主会话合并后执行 |
| `cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过 | 4 条既有 `tests.rs` 告警，非本 lane 引入（本 lane 未改 Rust） |
| `node scripts/tokens-build.mjs --check` / `check-contrast.mjs` / `check-token-drift.mjs` / `check-shader-origin.mjs` / `verify-skills.mjs` / `scan-skill-ioc.mjs` | 全绿 | 本 lane 未改令牌与着色器 |
| `node scripts/check-css-audit.mjs` | 重新基线化后 0 违规 0 腐烂 | `design/slop-exemptions.json` 的改动目前是**主会话工作区里未提交的改动**：`reader.css` 手写颜色 21 → 28、硬编码时长 7 → 3、`hardcoded-easing`（reader.css）整条删除、`radio.css` 手写颜色 86 → 87、`reader.ts` `!important` 32 → 34 |
| Playwright `reader` / `a11y` project、`cargo test -p glow-core` / `-p glow-reading` | **未跑** | 结果以主会话后续门禁为准，见 `docs/lanes/GATES.md` |

本报告里所有「我核对过」的话都只来自 `git show` / `git diff` / `grep` 只读检查，**没有跑过任何浏览器、构建或测试**。

## 需要修订 DESIGN.md 的条目

1. **§2.3 v2.6「图标几何 · 全应用只留一档线宽 2px」→ 需要登记完成度。** `web/src/index.html` 的 5 处内联 SVG 已改 2px，但 `web/src/radio/index.html` 仍有 **23 处** `stroke-width="1.8"`（例如第 22 / 26 / 30 / 39 / 47 / 51 / 64 / 81 / 94 / 97 / 100 / 103 / 111 / 114 / 117 / 124 / 138 / 150 / 401 / 413 行）。建议条文补一句「web 侧阅读面已完成、电台侧未完成」，不要写成全应用已达标。
2. **§2.2 / §6.3「纸纹」→ 需要写明落点。** 现在纸纹只存在于宿主层且默认关闭（无任何代码写 `data-grain`），与 R06 摘要 1 的结论相反。建议在 §6.3「加载骨架、纸纹、灯光…全部静态」后补一句实现状态：「纸纹层已实现但**未接线**：开关 `html[data-grain]` 无写入方，且未注入章节 iframe（iframe 的 `html` / `body` 仍为不透明纸色），因此当前渲染结果里看不到纸纹」。
3. **§6.3 v2.5 令牌表 → 建议补一句「hover / active 的绘制属性变化为瞬时，不参与过渡」。** 本 lane 把 `.zen-btn` / `.pill-action` / `.hl-dot` 的 `background` / `border-color` / `box-shadow` 过渡全部删掉（只留 `transform`），这是对「只动 transform / opacity / clip-path」的严格化，值得写进条文，避免下一轮又把它们加回来。
4. **§2.2 四色墨痕 → 建议登记「四形外框统一 + 视觉等大」的口径**（三角 18×1.16、菱形 18×1.11；描边 2px 纸色 + 1px 墨色发丝；裁剪形状由两层未裁剪层画框）。评审 §3 建议的是 1.18 / 1.12，实现取 1.16 / 1.11，两者需要有一处成为条文。

## 需要别人配合

1. **web-ts / 主会话：纸纹注入章节 iframe。** 按 R06 摘要 1 的路径改 `web/src/reader.ts` 的 `styles()`（约 1496–1497 行）：`html` 画纸色、`body` 改透明、`body::before` 用 `--glow-grain` 做 mask 画墨色颗粒；同时由 `applyTheme()`（`reader.ts:1790` 附近）按主题写 `document.documentElement.dataset.grain`，并决定 `data-eink` 由谁写（现在也没有任何代码写它）。
2. **web-ts：给 `data-grain` 一个真实的开关来源。** 目前只有 CSS 与测试用例知道这个属性；要么接进既有「去材质」设置，要么把整层删掉，避免留一段永远不显示的 CSS。
3. **docs lane：决定 `--muted-ink` 的真源。** 现在是「CSS `:root` 兜底 + `reader.ts` 的 `THEME_MUTED` 内联写入」双轨；`reader.css` 仍未消费 `web/src/tokens.generated.css`（`design/slop-exemptions.json` 的 `deleteWhen` 已写明）。三套暗色空间的 muted 数值需要与 `design/tokens/glow.tokens.json` 逐条对齐后才能把 CSS 里那行删除彻底变成安全操作。
4. **主会话：跑 `web/tests/reader-css.lane.spec.ts`（`lane` project）。** 7 条用例全部未执行；其中「四形同框同视觉尺寸」是 4× 截图像素测量，对 `clip-path` 多边形与 `mask-composite` 的实际渲染敏感，最可能先红。

## 未完成与风险

1. **lane 被超时杀死、未写报告、未完成自测**；7 条新用例从未跑过，`git show 54934bb` 的提交信息里也自陈「该 lane 未及提交」。
2. **提交信息与代码不一致（已核实为过期信息，但需要更正记录）**：提交信息称「CSS 已删除 `html[data-dark]` 的 `--muted-ink` 并假定 `reader.ts` 会按空间写入 `THEME_MUTED`，但 web-ts 未实现该写入」——实际 `reader.ts` 早在 `f231d03` 就实现了（见上文核查）。若按提交信息去「补写」会重复实现。
3. **纸纹层是死代码**：没有任何代码写 `html[data-grain]`，`#paper-grain` 恒为 `display:none`；`html[data-eink="yes"]` 这条关闭条件同样没有写入方。`data-eink` 分支是本 lane 新加的，属于新增但未接线的条件。
4. **纸纹层即使打开也基本不可见**：`reader.css:78` 的注释自陈「the EPUB iframe is opaque today, so the host copy only shows where host paper is visible」，而 `reader.ts:1496–1497` 确认 iframe 的 `html` 与 `body` 都是不透明纸色。注释里「The same tile is meant to be injected into the chapter iframe by reader.ts `styles()`」是**计划，不是实现**。
5. **注释与实现的细微不一致（不影响渲染）**：`reader.css` 在 `.hl-dot` 段写「18px x 1.17 for the triangle and 18px x 1.11 for the diamond」，代码是 20.88px（= 18 × 1.16）与 19.98px（= 18 × 1.11）；`reader.css:63` 的注释称 `--glow-width` 是「§2.4 upper bound of the column」，实际 `reader.ts:1798` 写入的是 `theme.width`（当前配置值，不是上界）。
6. **`.hl-ink` 只加在 rose / prism 两颗墨点上**（`index.html:65/66`）。若将来有人用脚本重建调色板 DOM（现在 `reader.ts:209` 是一次性 `querySelectorAll`），两颗裁剪形状的外框会静默消失。
7. **未处理的评审项**：评审 §2 的「第二条进度」在 `0ba1916`（更早的 lane）已删；评审 §3 建议 4「原生侧操作也收墨条」与 §4 建议 1/2（工具行不重排正文、「更多」补图标）**本 lane 未做**，不在其范围内。

## 规格增量登记

- **桥接**：无。未改 `crates/core/src/bridge.rs`，未重新生成 `web/src/bridge.generated.ts`。
- **颜色令牌**：未改 `design/tokens/**`，未新增令牌。新增的 CSS 自定义属性只有一个 `--glow-grain`（一个 `data:` URL，不是颜色）；`--muted-ink` 的 `:root` 值改为与 forest 令牌同值（`#425f7d`），并删掉 `html[data-dark="yes"]` 里那个不在令牌里的 `#b4c2bc`。手写颜色与时长的豁免计数变化见 `design/slop-exemptions.json`（主会话重新基线化）。
- **着色器**：无。未触碰 `web/src/radio/shaders/**`，`check-shader-origin` 仍绿。
- **新增门禁**：无。新增的 `web/tests/reader-css.lane.spec.ts` 挂在既有的 Playwright `lane` project 下，没有新增脚本或 CI 步骤。
