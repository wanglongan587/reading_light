# lane/reader-a11y · 阅读面可达性与墨痕形状

分支 `pi-subagents/reader-a11y-e685090-6e5e-s0-t0`。只改了本 lane 拥有的文件：
`web/src/reader.ts`、`web/src/reader.css`、`web/src/index.html`、`web/tests/a11y.spec.ts`、
`web/tests/reader-a11y.lane.spec.ts`（新建）。**没有 Rust 改动，没有 bridge 改动，没有原生改动。**

状态图例：【已验证通过】= 本 lane 跑过并通过；【已实现未验证】= 代码在位但缺端到端证据；
【已放弃】= 明确不做并写明原因。

## 做了什么

1. **选区微墨条键盘可达** —【已验证通过】
   - `reader.ts::onKey()`（L1831）：选区成立时 `Alt+M` 或 `Shift+F10` 调用 `focusSelectionPill()`（L398），
     把焦点送进墨条第一个墨点（只 `showPopover`、不抢焦点的旧行为保持不变，出现时不抢焦点）。
   - `Esc`（`onKey`）、点墨点（`requestHighlight()` L1920）、摘录（`requestExcerpt`）、回响（`requestEcho`）
     之后调用 `returnFocusToSelection()`（L359）：焦点回到选区起点元素，必要时临时 `tabindex="-1"`，
     `blur` 时移除，不新增常驻 tab 停靠点。
   - `dismissSelectionForKeyboard()`（L343）+ `isDismissedSelection()`：记录被键盘关闭的那一次选区，
     使「还焦」触发的 `selectionchange` 不会立刻把墨条重新打开；任何**新的**选区照常打开。
   - `syncSelectionFromDoc(doc, content, explicit=false)`（L1524）：新增 `explicit` 通道供 `Alt+M` 重新打开。

2. **正文键盘选文** —【已验证通过】
   - `extendSelectionByUnit()`（L452）：`Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行，
     用 `Selection.setBaseAndExtent()` 落插入点 + `Selection.modify('extend', …)` 扩展；
     **只有文档完全没有 range 时**才用 `firstVisibleTextPoint()` 播种插入点，已有插入点（点击/上一步）不覆盖。
   - 裸方向键一律不拦截（分页模式仍由原有分支 `preventDefault` 翻页，语义未改）；
     `initToolbarRoving()`（L1935）新增修饰键守卫，工具条内 `Alt+Shift+方向键` 不再触发 roving。

3. **「我在哪」播报** —【已验证通过】
   - `announceWhereAmI()`（L490）+ `currentSectionHeading()`（L469）：`Shift+Ctrl+K` 往 `#live-feedback`
     （`.sr-only`、`role=status`、`aria-live=polite`、`aria-atomic=true`）写一行
     「章节：X · 小节：H2 Y · 进度：约 N%」（Thorium 格式）；不新增任何可见控件、不抢焦点。
   - `onKey` 里 `Shift+Ctrl+K` 排在 `Ctrl+K`（命令面板）之前，两者互不干扰。

4. **四色墨痕形状反馈** —【已验证通过】
   - `reader.css`：`.hl-dot::before` 与 `.margin-mark::before` 四色各一种几何 ——
     amber 圆/胶囊（`border-radius:999px`）、sage 方（`3px`）、rose 三角（`clip-path`）、dusk 菱形（`clip-path`）。
   - 被 `clip-path` 切掉描边的两个形状改由按钮上的 `filter:drop-shadow(…)` 提供发丝描边；
     强制颜色下用 `CanvasText` 描边，形状在 `forced-colors` 与色觉缺陷下仍可区分。
   - 页边色标 hover 由 `inline-size:5px` 改为 `transform:scaleX(1.4)`（否则会覆盖各色宽度），
     两个减动分支同步加 `.margin-mark:hover::before`。

5. **错误播报改警报** —【已验证通过】
   - `setStatus()`（L232）：`role` 与 `aria-live` 一起切换（`alert`/`assertive` 或 `status`/`polite`），
     并写 `aria-atomic="true"`；`index.html` 的 `#status` 补 `aria-atomic="true"`。
     信息类（打开中、定位中）仍是礼貌播报。

6. **跳转回退条的时间限制** —【已验证通过】
   - `syncJumpBackTimer()`（L552）：鼠标悬停或键盘聚焦在条上时暂停倒计时并保留剩余时间，移开后继续；
   - 新增 `#jump-back-pin`（`aria-pressed` 开关「不再自动消失」）；`syncJumpBackPin()`（L539）
     在 `prefers-reduced-motion: reduce` 或 `theme.reduced_motion` 时默认开启；开关状态有礼貌播报。

7. **关闭按钮名称含可见文字** —【已验证通过（按 WCAG 2.5.3 口径）；axe 仍报 incomplete】
   - `#fn-close` / `#jump-back-close` 的可访问名称改为「× 收起注脚」/「× 关闭回退条」
     （`index.html` 与 `applyLocale()` 中英文同步）。**注意**：axe 4.14 仍把它判为 *incomplete*
     （见下表），不是 violation。

8. **a11y 门禁升级** —【已验证通过】
   - `WCAG_TAGS` 增加 `wcag22aa`；改用 `options({runOnly, rules})` 显式启用 `target-size`
     （`options()` 会覆盖 `withTags()`），并断言 `target-size` 确实出现在结果规则集中。
   - 新增状态驱动用例：依次激活 **微墨条 → 页边色标 → 注脚卡 → 跳转回退条 → 专注工具栏**，
     每个状态对父文档**和**章节 iframe 各跑一次 axe。
   - 章节 iframe 由父文档驱动扫描（`scanChapterFrame()`）：epub.js 的章节 iframe 是
     `sandbox="allow-same-origin"`（无 `allow-scripts`），axe 无法注入，父文档用
     `axe.run({include:[contentDocument.body]})` 补上，并断言扫描节点数 > 0。
   - `incomplete` 单独成表打印（`| rule | impact | target | why |`），永不计入通过。

9. **lane 测试** —【已验证通过】
   - `web/tests/reader-a11y.lane.spec.ts`（7 条）：Alt+M 进墨条 / Esc 还焦 / Shift+F10、
     Alt+Shift 选文（逐词、逐行、裸方向键不劫持）、Shift+Ctrl+K 播报、四色形状（含强制颜色）、
     错误 alert vs 礼貌 status、回退条暂停与固定、关闭按钮名称含 ×。

## 为什么

- R19 摘要 1/2（P0：墨条键盘不可达、键盘选文无起点）→ 第 1、2 项。
- R19 摘要 3 + R12 发现 2/3（axe 门禁不含 2.2、4.14 新规则、隐藏层零覆盖）→ 第 7、8 项。
- R19 摘要 4（DESIGN §3.2 要求「读屏警报」但实现是礼貌播报；回退条 15 秒无延长）→ 第 5、6 项。
- R19 摘要 5 + §B-5（DESIGN §2.2 明写「色标有名称及形状反馈」，四色目前只有颜色）→ 第 4 项。
- R03 摘要 3 / S1 #14 #15 #23（Thorium `Shift+Ctrl+K` 格式、APG「有文档的快捷键」、键盘选字模式）→ 第 1、2、3 项。

## 验证证据

命令（全部在本 worktree 内）：

```
cd web && npm run build
# tsc --noEmit && node build.mjs → 通过（无输出）

GLOW_E2E_PORT=4211 npx playwright test --project=lane tests/reader-a11y.lane.spec.ts
# 7 passed (6.3m)

GLOW_E2E_PORT=4199 npx playwright test --project=a11y
# 3 passed (1.2m)   ← 收尾前的完整一次（超时中断后未重跑）
```

lane 结果（最终一次，全绿）：

```
✓ Alt+M moves focus into the micro-ink bar and Esc hands it back to the selection start (13.7s)
✓ Alt+Shift+arrows grow the selection by word and by line without touching bare arrows (26.4s)
✓ Shift+Ctrl+K announces chapter, section and progress in the polite live region (36.1s)
✓ the four inks differ by shape, not only by colour (1.2m)
✓ a failed open is announced as an alert while informational status stays polite (2.6m)
✓ the jump-back bar pauses while hovered or focused and can be pinned open (27.9s)
✓ close buttons expose their visible glyph in the accessible name (41.7s)
```

a11y 门禁（`--project=a11y`）真实输出摘要：

```
reading surface: 0 violation(s), 19 passing rule checks
chapter iframe: 0 violation(s), 19 passing rule checks
state selection-pill / margin-markers / footnote-card / jump-back / zen-bars: 各 0 violation(s)
radio page: 0 violation(s), 23 passing rule checks
3 passed
```

### 状态驱动扫描的 incomplete 表（单独成表，不算通过）

| 状态 | rule | impact | target | why |
|---|---|---|---|---|
| footnote-card | label-content-name-mismatch | serious | `#fn-close` | Unable to determine if the visible text is part of the accessible name |
| jump-back | label-content-name-mismatch | serious | `#jump-back-close` | 同上 |
| jump-back | frame-title-unique | serious | `#epubjs-view-…`（两枚章节 iframe） | Frames must have a unique title attribute |
| zen-bars | frame-title-unique | serious | 同上两枚章节 iframe | Frames must have a unique title attribute |
| zen-bars | label-content-name-mismatch | serious | `#jump-back-close` | 同上 |
| radio page | color-contrast | serious | `#fm-readout` / `#volume-readout` | 渐变背景无法判定（既有项，非本 lane） |

（其余状态 incomplete 为 0。`reading surface` / `chapter iframe` / `selection-pill` / `margin-markers` 的 incomplete 为 0。）

### 未跑 / 缺口

- **`--project=reader` 未跑**：lane 在跑它之前被时限中断。墨条、Esc、选区、回退条都在
  `web/tests/reader.spec.ts` 的覆盖范围内，**集成阶段必须补跑**（本 lane 无法证明未回归）。
- 未跑任何 `cargo` 命令（本 lane 无 Rust 改动）。
- 未做原生界面自检截图（无原生改动）。
- 四色形状与强制颜色只做了计算样式断言，**没有截图**；`#jump-back-pin` 的视觉未截图核对。

## 规格增量（需要写进 DESIGN.md 的条文）

1. §4.1 键盘契约：选区成立时 `Alt+M` / `Shift+F10` 把焦点送进微墨条第一个墨点；`Esc`、选墨色、
   摘录、回响之后焦点回到选区起点（临时 `tabindex="-1"`，失焦即移除）；墨条出现时仍不抢焦点。
2. §4.1 键盘选文：`Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行；裸方向键不得被选区逻辑拦截
   （分页模式的翻页语义不变）。
3. §3.2 新增「我在哪」：`Shift+Ctrl+K` 在礼貌播报区输出一行「章节 / 小节 / 进度」，不新增可见控件。
4. §2.2 墨痕身份：四色除颜色外各有形状（琥珀＝圆/胶囊、苔藓＝方、干玫＝三角、暮蓝＝菱形），
   墨点与页边色标同形；强制颜色下形状与系统描边必须保留。
5. §3.2 状态消息：失败走 `role="alert"` + `aria-live="assertive"` + `aria-atomic="true"`；
   信息类保持 `role="status"` + `polite`；`#status` 恒带 `aria-atomic="true"`。
6. §3.5 跳转回退条：倒计时在指针悬停或键盘聚焦时暂停；提供「不再自动消失」开关；
   `prefers-reduced-motion`（及应用内「减少动态」）默认开启该开关。
7. §2.5.3：关闭按钮的可访问名称必须包含其可见文字「×」。

## 风险与未完成

- 【已实现未验证】`--project=reader` 全量回归未跑（见上）。这是本 lane 最大的未验证面。
- 【已实现未验证】`#jump-back-pin` 的视觉与 32/44px 命中区只在 CSS 上按现有 `#jump-back-close`
  规则写，未做几何断言与截图。
- 【已实现未验证】`theme.reduced_motion`（应用内开关）也会把回退条默认设为不自动消失；
  该取舍未经主会话裁决（任务只点名 `prefers-reduced-motion`）。
- 【已放弃】把「×」改为 `aria-hidden` 图标 + 纯文字名称来消除 axe 的 incomplete：未做实验，
  保留「名称含可见文字」的最小改动（已满足 WCAG 2.5.3 口径）。
- 【已放弃】EPUB `epub:type` → role 映射、内容文档 `lang` 注入（R19 P0-5）：不在本 lane 的
  允许改动范围（`prepareContent` 属内容管线），未动。
- 环境噪声：本机多 lane 并行，lane 套件单次 6–11 分钟；曾出现 `page.goto` 30 秒超时与
  属性轮询超时的**负载型 flake**（同文件单跑通过）。已把 `ready`/`opened`/alert 断言的
  轮询超时放宽，未放宽任何判定阈值。
- `dismissSelectionForKeyboard()` 的判等基于 anchor/focus 节点与偏移；跨章节重排后
  若同一节点同一偏移被重新选中，仍会被当作「已关闭」而不再开墨条（低概率）。

## 需要别人配合

1. **reader / 内容管线 lane**：`locate` 之后两枚章节 iframe 标题相同，`frame-title-unique`
   报 serious incomplete —— 需在 `syncFrameTitle()` 侧给多视图唯一标题（本 lane 不拥有该区域）。
2. **主会话裁决**：章节 iframe 是否继续 `sandbox="allow-same-origin"`（无 `allow-scripts`）。
   现状导致任何页内自动化（axe 注入、读屏自动化）都进不去，本 lane 只能在测试侧用父文档驱动扫描绕过。
3. **主会话裁决**：关闭按钮是否改为 `aria-hidden` 图标 + 纯文字名称（可消除 axe incomplete，
   代价是改可见结构）。
4. **主会话裁决**：`theme.reduced_motion` 是否也作为「回退条不自动消失」的默认。
5. **集成阶段**：补跑 `--project=reader`（以及 `--project=a11y` 一次），确认本 lane 未弄红既有门禁。
