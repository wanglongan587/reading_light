# R10 · 阅读软件的无障碍与包容性设计（2026 标准与实践）

> 增量定位：一轮 `08-accessibility-qa.md` 已覆盖 WCAG 2.2 阈值表、EN 301 549、Playwright/axe 基础写法与人工清单。本轮只补**更新的标准状态、新的平台能力、可直接执行的命令与参数、以及对现有代码的逐条差距**；凡一轮已写且未变的结论不再重复。
> 证据分级：**官方文档**（标准/规范/厂商文档原文）｜**一手源码**（本仓库或上游仓库文件）｜**评测**（同行评议或官方用户研究）｜**社区反馈**｜**推断**（我的推导，需自行验证）。
> 本轮工具限制：只读、无 grep/shell。原生 Rust 侧（`crates/desktop/**`）无法逐文件检索，相关结论基于 `docs/CUA_E2E_TEST_REPORT_2026-12-17.md`、`docs/research/README.md`、`DESIGN.md` 与依赖清单，已逐条标注。

---

## 摘要（可执行结论）

1. **合规基线不要动，评估算法不要换。** WCAG 2.2 仍是唯一可引用的 Recommendation（2023-10-05 发布）；WCAG 3.0 截至 **2026-09-10 仍是 Working Draft**，其「Text contrast sufficient」要求原文写着 **“contrast measure to be determined”**，并明确 “The contrast algorithm used in WCAG 3 is yet to be determined”。**APCA 未被 WCAG 3 采纳**（我在 2026-09-10 草案全文检索 `APCA` 零命中）。→ 正文继续按 WCAG 2.2 相对亮度比 **≥7:1** 判定；APCA 只能当设计期的第二意见，不能进合规报告。

2. **WebView 阅读面的无障碍成熟度高于一轮判断，剩下的是「语义层」而不是「样式层」。** `web/src/reader.css` 已实现 `forced-colors` / `prefers-reduced-motion` / `prefers-contrast: more` / `pointer: coarse` 44px 命中区 / `:focus-visible` 2px 焦点环；`web/src/index.html` 已有 `role="toolbar"`、`role="status" aria-live="polite"`、`<progress aria-label>`、`popover`。真正待修的 P0 是：进度 `aria-valuetext` 未与视觉同帧（BUG-05）、`#margin-markers` 的 `aria-label` 落在 `role=generic` 的 div 上（ARIA 禁止命名，读屏拿不到）、`#footnote-btn` 有 `aria-expanded` 但缺 `aria-controls`、`popover="manual"` 不自带 Esc/焦点契约。

3. **`focusgroup` 已可用但有硬边界。** Chrome 150（2026-06-30）与 Edge 150（2026-07-02）已支持，Firefox / Safari 不支持（caniuse 全球使用率 69.26%）。项目里的 `focusgroup="toolbar wrap"` 写法**合法**（`toolbar` 默认修饰符是 `inline` 且**不** wrap，显式 `wrap` 覆盖默认）。必须保留 roving tabindex 回退，并在目标 WebView2 运行时版本上做一次冒烟；属性被忽略时工具栏会退化成「每个按钮一个 Tab 停靠点」，功能不坏但违反 `DESIGN.md`「工具条单 Tab 入口」。

4. **EPUB 侧本轮最大增量：`epub:type` 不被辅助技术识别。** EPUB Accessibility Techniques 1.2 原文：“the `epub:type` attribute is not recognized by these devices … it is advised to apply both attributes, although only the `role` attribute is strictly required”。→ 阅读面渲染 EPUB 时必须把 `epub:type` 映射为 ARIA role（页码断点用 `role="doc-pagebreak"` + `title`/`aria-label`，且**不得用 `<a>`**）；导入器应读取 package 的 `dc:language` 用于 TTS 预加载，并把 `accessModeSufficient` / `accessibilityFeature` / `accessibilityHazard`（MUST）与 `accessMode` / `accessibilitySummary`（SHOULD）呈现到书目详情。

5. **自动化链路本轮可补齐三段。** ① Web 面：`web/package.json` 当前**没有** `@axe-core/playwright`（只有 `@playwright/test@1.65.1`），需新增；Playwright 已提供 `expect(locator).toMatchAriaSnapshot()`（YAML 断言 + `.aria.yml` + `/children: deep-equal`），比 CDP `getFullAXTree` 快照更稳。② 原生面：微软官方仓库提供 **AxeWindowsCLI.exe**（Accessibility Insights 的命令行形态），可直接 `--processName glow-reading.exe --outputDirectory … --verbosity verbose` 扫 UIA 树并产出 `.a11ytest`。③ 读屏回归：**Guidepup + NVDA**（`npx @guidepup/setup setup` / `install`，`nvda.start()` → `nvda.perform(...)` → `expect(await nvda.lastSpokenPhrase())`）。

---

## 关键发现

### 1. WCAG 2.2 的 9 条新增准则（原文口径）与对阅读软件的落点

**结论：** WCAG 2.2 相对 2.1 新增 9 条成功准则，并**移除 4.1.1 Parsing**；新增准则一律追加在各 guideline 末尾，因此编号顺序不再按等级分组。

**来源：** [What's New in WCAG 2.2（WAI）](https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/)、[WCAG 2.2 规范全文](https://www.w3.org/TR/WCAG22/)
**证据类型：** 官方文档 ｜ **置信度：** 高（准则原文与等级逐条核对）

| SC | 等级 | 规范要点（原文压缩） | 阅读软件落点（我的推导） |
|---|---|---|---|
| 2.4.11 Focus Not Obscured (Minimum) | AA | 组件获得键盘焦点时，不得因作者创建的内容而**完全**隐藏 | 顶部 2px `<progress>`、zen 上下浮条（`z-index:60`）、右侧页边色标不得完全盖住焦点。注：用户自己打开的浮层若能在不移动焦点的前提下揭示被遮组件，则不算失败 |
| 2.4.12 Focus Not Obscured (Enhanced) | AAA | 焦点组件**任何部分**都不得被遮挡 | 目标档；阅读面浮条与正文焦点区建议互斥 |
| 2.4.13 Focus Appearance | AAA | 焦点指示器面积 ≥ 组件未聚焦周界的 2 CSS px 厚带，且聚焦/未聚焦同像素对比 ≥ 3:1 | 现有 `outline:2px solid var(--accent)` 满足厚度；`accent/paper` ≥ 4.5:1 满足对比 |
| 2.5.7 Dragging Movements | AA | 任何用拖拽实现的功能，必须能用**单指针不拖拽**达成（除非 essential 或由 UA 决定） | 电台 FM 刻度盘「支持拖动、滚轮与键盘」——必须同时有**点按定位**与键盘步进；正文拖选划线需保留键盘选文 + `Ctrl/Cmd+Enter` 路径（`DESIGN.md §4.1` 已有） |
| 2.5.8 Target Size (Minimum) | AA | 指针目标 ≥ **24×24 CSS px**，或满足 Spacing / Equivalent / Inline / UA control / Essential 五条例外 | 见「规格建议」尺寸表；`#fn-close` 28px 达标但低于 `DESIGN.md` 的 32px 桌面下限 |
| 3.2.6 Consistent Help | A | 若多页面重复提供帮助机制（人工联系方式、自助选项、全自动联系机制），其相对顺序必须一致 | 「快捷键速查 `F1` / `Ctrl+/`」「命令面板 `Ctrl+K`」在书房/书页/手账/设置四处必须同序同位 |
| 3.3.7 Redundant Entry | A | 同一流程内已输入的信息必须自动填充或可选中，除非 essential / 安全需要 / 已失效 | 导入向导、OPDS 添加源、AI 配置里不得让用户重复填 URL/密钥；主题包导入的路径应可复用 |
| 3.3.8 Accessible Authentication (Minimum) | AA | 认证任一步不得要求认知功能测试（记忆口令、解谜），除非提供替代方法 / 辅助机制 / 物体识别 / 个人内容例外 | **手账私密锁**：解锁不得要求记忆口令；若用口令，必须支持粘贴与密码管理器（规范 Note 明确列出这两条满足方式） |
| 3.3.9 Accessible Authentication (Enhanced) | AAA | 连「物体识别」「个人内容」也不得作为唯一手段 | 同上，目标档 |

**补充（同一来源）：** 2.2 新增了 §5.6 Privacy Considerations 与 §5.7 Security Considerations；W3C 建议把 WCAG 2.2 作为新的 conformance target，即使政策仍引用 2.0/2.1。

### 2. WCAG 3.0 现状：结构已定，对比度算法未定

**结论：** WCAG 3.0 最新公开版本是 **Working Draft，2026-09-10**。它采用 guideline → requirement → assertion → method 四层结构，并把 conformance 改为「reporting tiers」（含 Core requirement tags / Supplemental requirements / Assertion tags / Tiers of reporting），并新增「Functional performance statements (expanded)」。**其正文对比度要求仍是占位状态。**

**来源：** [W3C Accessibility Guidelines (WCAG) 3.0（WD 2026-09-10）](https://www.w3.org/TR/wcag-3.0/)、[WCAG 3.0 publication history](https://www.w3.org/standards/history/wcag-3.0/)、[For Review: WCAG 3 Working Draft – September 2026](https://www.w3.org/WAI/news/2026-09-10/wcag3/)、[WCAG 3 Introduction](https://www.w3.org/WAI/standards-guidelines/wcag/wcag3-intro/)
**证据类型：** 官方文档（草案原文） ｜ **置信度：** 高（版本号、日期、结构与占位文字均为原文）

可直接引用的原文（我在草案正文检索得到）：

> `Text contrast sufficient (enhanced)`：The default visual presentation of text meets @@[contrast measure to be determined, at a higher level than the core requirement for Text contrast sufficient (minimum)].
> Editor's note: **The contrast algorithm used in WCAG 3 is yet to be determined.** For this draft, the requirement assumes the algorithm will include a size/weight factor.

**APCA 状态：** 我对 2026-09-10 草案全文做大小写不敏感检索 `APCA`，**零命中**；草案中与对比度相关的术语是「contrast measure / algorithm」，未指名任何算法。多个二手来源（2026-09 至 2026-12）一致表述「APCA 尚未被 WCAG 3 采纳，仍是候选/beta 验证阶段」。
**证据类型：** 官方文档（检索结果）＋社区反馈（多源一致） ｜ **置信度：** 「未被采纳」高；「APCA 处于 beta 验证」中（仅二手来源）

**对阅读软件的直接含义（推断）：** 现在把 APCA 的 `Lc` 值写进合规报告或主题包预检会产生不可防御的声明。`DESIGN.md §2.2` 的 WCAG 实时读数与主题包导入预检应继续只输出 WCAG 2.2 ratio；如需 APCA，单独作为「设计参考」字段，不参与放行判定。

### 3. EPUB 无障碍：1.2 已成为 CR Draft，`epub:type` 必须配 `role`

**结论：**
- **EPUB Accessibility 1.2** 现为 **Candidate Recommendation Draft**（Publishing Maintenance WG）；配套 **EPUB Accessibility Techniques 1.2** 为 **Group Note**。一轮报告引用的 1.1 已被 1.2 取代。
- 1.2 的基线要求是「至少 WCAG 2.0 Level A，强烈建议最新 WCAG 2 的 Level AA」，并明确「WCAG 3 稳定并被广泛认可后再处理其一致性要求」。
- **必须**包含的 package 无障碍元数据：`accessModeSufficient`、`accessibilityFeature`、`accessibilityHazard`；**应该**包含：`accessMode`、`accessibilitySummary`。
- **页码断点**：`epub:type` **不被辅助技术识别**，只有 `role` 会被处理；建议两者都写，且**只有 `role` 是无障碍一致性所必需**。元素上必须有 `title` 或 `aria-label`。**不要用 `<a>` 标记页码断点**（HTML 中 `a` 的语义已改为仅作链接）。页码数字可作为文本内容，但 AT 可能无法关闭播报；建议在 media overlay 的 `par` 上加 `epub:type="pagebreak"` 以便朗读时自动跳过。
- **语言**：package 根元素建议加 `xml:lang`；**package 里的语言对单个内容文档无效**，每个内容文档必须自带语言声明。阅读系统会用 `dc:language` 优化体验（例如**预加载 TTS 引擎**）。
- **地标**：EPUB landmarks 与 ARIA landmarks 互补，AT 只能看到当前已加载文档的 ARIA landmarks，因此**两者都要提供**。

**来源：** [EPUB Accessibility 1.2（CR Draft）](https://www.w3.org/TR/epub-a11y-12/)、[EPUB Accessibility Techniques 1.2（Group Note）](https://www.w3.org/TR/epub-a11y-tech-12/)、[EPUB Type to ARIA Role Authoring Guide 1.1](https://www.w3.org/TR/epub-aria-authoring)
**证据类型：** 官方文档 ｜ **置信度：** 高（上述每条均为规范/技术文档原文表述）；1.2 的具体发布日期未在页面正文取得 → **待核实**

### 4. GPUI / AccessKit：现行 API 表面比一轮报告记录的多出一批

**结论：** GPUI 现行 accessibility 文档（zed-industries/gpui main）除一轮已记录的 `.role()` / `.aria_label()` / `.aria_toggled()` / 稳定 `GlobalElementId` 外，还包含：

- `.aria_numeric_value()` 与 `.aria_min_numeric_value()`（spin button 类控件的值与下限）
- `.on_a11y_action()` 注册 `AccessibleAction::Increment` / `AccessibleAction::Decrement` —— **这是 AT 主动请求动作的通道，与 GPUI `Action`/键绑定不是同一条路径**
- `Element::a11y_synthetic_children` + `A11ySubtreeBuilder`：一个自定义 `Element` 暴露多个无障碍节点（例如把文本输入的 text run 暴露为子节点并设置文本选区），**必须在 prepaint 之后、布局信息可用时添加**
- `Text::new_inaccessible`：父控件已提供可访问名称时，画文字但不进无障碍树
- `text!(id = item_id, label)`：循环里 `text!` 必须给显式 ID，否则同一调用点的默认 ID 会碰撞
- 仓库根提供可运行示例：`cargo run --manifest-path crates/gpui/Cargo.toml --example a11y`
- 平台适配器：macOS 原生、Windows UI Automation、Linux AT-SPI（**已接入 Wayland 与 X11 两个后端**）
- 文档原话：role **不会**替你添加键盘行为或管理焦点；必须自己 `.tab_stop(true)` 并处理 Tab/Shift-Tab；`cx.notify()` 让下一帧上报新值

**来源：** [GPUI docs — Accessibility（main 分支原文）](https://raw.githubusercontent.com/zed-industries/gpui/main/docs/src/app/accessibility.md)、[GPUI a11y 示例](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/a11y.rs)
**证据类型：** 一手源码（上游仓库文档） ｜ **置信度：** 高（对上游 main）；**对项目实际可用性为中**（见下）

**项目侧关键事实：** `crates/desktop/Cargo.toml` 依赖的是 `gpui-kit = "=0.9.0"` 与 `gpui-webview = "=0.9.0"`，不是直接依赖 zed-industries/gpui。crates.io 上 `gpui-kit` 0.9.0 由 `longbridge/gpui-kit` 发布（2026-11-02），其 release notes 写明该版本包含「many accessibility, menu, table and text-rendering fixes」，默认后端为 `gpui-pre 0.3.11`，并有独立的 [Accessibility Guide](https://gpui-kit.com/docs/accessibility/)。
**证据类型：** 官方发布说明 + 推断 ｜ **置信度：** 中 —— **待核实**：`gpui-kit 0.9.0` 是否已暴露 `on_a11y_action` / `a11y_synthetic_children` / `aria_numeric_value`；这决定 BUG-05/06 的修法（是补属性，还是必须升级到 0.9.1+）。

### 5. `focusgroup`：合法、可落地，但必须留回退

**结论：**
- 语法：`<div focusgroup="<behavior> [inline|block] [wrap|nowrap] [nomemory]">`；`none` 为独立 token（退出祖先 focusgroup）；`focusgroupstart` 是**布尔结构属性**，不是 token。
- 六个行为 token 与默认修饰符：`toolbar`（默认 `inline`，**不** wrap）、`tablist`（`inline wrap`）、`radiogroup`（`wrap`）、`listbox`（`block`）、`menu`（`block wrap`）、`menubar`（`inline wrap`）。
- **UA 只在容器是 generic（纯 `div`/`span`）且作者未给显式 role 时才套用最小角色**；已有显式 role 或原生语义（`ul`/`nav`/`table`）时**不覆盖**。项目里三处都写了显式 `role="toolbar"`，因此不会被改写，行为仍然生效。
- 浏览器支持：Chrome 150（2026-06-30）、Edge 150（2026-07-02）支持；**Firefox、Safari 不支持**；caniuse 全球使用率 69.26%。
- 未知 token 被忽略（V2 explainer 明确 “unknown tokens are ignored”）。

**来源：** [Focusgroup (Explainer) · Open UI（最后更新 2026-07-28）](https://open-ui.org/components/scoped-focusgroup.explainer/)、[Focusgroup V2 (Explainer)](https://open-ui.org/components/focusgroup-v2.explainer/)、[web features explorer — focusgroup](https://web-platform-dx.github.io/web-features-explorer/features/focusgroup/)、[caniuse — focusgroup](https://caniuse.com/mdn-html_global_attributes_focusgroup)、[Chrome for Developers — Request for developer feedback: focusgroup](https://developer.chrome.com/blog/focusgroup-rfc)
**证据类型：** 官方文档（规范解释性文档 + 浏览器支持数据） ｜ **置信度：** 高（token 语义与默认修饰符）；**中**（项目所用 WebView2 运行时是否 ≥150 —— **待核实**）

**对本项目：** `focusgroup="toolbar wrap"` 合法且语义正确（显式 `wrap` 覆盖 `toolbar` 的「不 wrap」默认）。但 `hidden inert` 的 `#zen-bar` 在未进入专注时整体 inert，回退路径不受影响；真正风险是运行时不支持时**四个 zen 按钮各占一个 Tab 停靠点**。

### 6. `aria-label` 不能放在无 role 的 div 上（`#margin-markers` 的实际缺陷）

**结论：** `web/src/index.html` 中 `<div id="margin-markers" aria-label="页边色标"></div>` 是 `role=generic`。ARIA 规定 generic 角色**不可命名**：`aria-label` / `aria-labelledby` 在该角色上被禁止，辅助技术取不到这个名称。MDN 原文：“Because the generic role is nameless, the `aria-labelledby` and `aria-label` attributes are prohibited.” 另有社区实测指出部分浏览器会把带 `aria-label` 的 generic 元素隐式提升为 `region` landmark —— 两种结果都不是「一组页边色标」的语义。

**来源：** [MDN — ARIA: generic role](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/generic_role)、[ARIA in HTML（W3C）](https://www.w3.org/TR/html-aria/)、[APG — Providing Accessible Names and Descriptions](https://www.w3.org/WAI/ARIA/apg/practices/names-and-descriptions/)、[Manuel Matuzović — Don't put aria-label on generic elements like divs（2026-05-22）](https://www.matuzo.at/blog/2026/aria-label-generic-elements)
**证据类型：** 官方文档（MDN / W3C）＋社区反馈（实测差异） ｜ **置信度：** 高（禁止命名）；中（各浏览器/读屏实际表现差异）

**修法：** 改成 `role="list"` + 每个 `.margin-mark` 为 `role="listitem"` 且自带可访问名称（当前 `.margin-mark` 是 `<button>`，需确认是否有 `aria-label`；从 `index.html` 与 `reader.css` 看，标记由 JS 生成，**待核实**）。

### 7. 进度语义：`aria-valuetext` 会**取代** `aria-valuenow` 的播报

**结论：** APG 明确 “Only use `aria-valuetext` when `aria-valuenow` is not sufficiently meaningful for users because using `aria-valuetext` will prevent assistive technologies from communicating `aria-valuenow`”。对 `progressbar`，`aria-valuemin/max` 仅在非 0/100 时需要；`aria-valuenow` 在值已知时必须给。原生 `<progress max="100" value="33">` 与 `role="progressbar"` 等价。

**来源：** [APG — Communicating Value and Limits for Range Widgets](https://www.w3.org/WAI/ARIA/apg/practices/range-related-properties/)、[MDN — aria-valuetext](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-valuetext)
**证据类型：** 官方文档 ｜ **置信度：** 高

**对 BUG-05 的直接含义：** 进度条应该给 `aria-valuetext`（如「第二章 · 约 40%」），并且**它必须与视觉进度在同一帧更新**。BUG-05 的现象（视觉 40% 时语义值报 0、视觉 20% 时报 40）说明语义值是在**上一次位置事件**里写的，而不是与渲染同步；单加属性不够，要改写入时机与单一数据源。

### 8. axe-core 的 WCAG 2.2 覆盖边界（避免写出不存在的 tag）

**结论：**
- Playwright 官方无障碍文档的示例**仍只到 WCAG 2.1**（`wcag2a, wcag2aa, wcag21a, wcag21aa`），并附免责声明「自动化无法发现全部 WCAG 违规」。
- axe-core 的 tag 表里**有 `wcag22aa`，没有 `wcag22a`**；社区 issue 中 Deque 维护者确认「加 `wcag22` 不够，必须把累积 tag 一起加」。
- Deque University 的规则表把 WCAG 2.2 Level A & AA 规则单列，并注明**这些规则默认关闭**（示例为 `target-size`）。
- 官方建议：不要快照整个 `violations` 数组，用 `violationFingerprints()`（只保留 `rule.id` + `node.target`）。

**来源：** [Playwright — Accessibility testing](https://playwright.dev/docs/accessibility-testing)、[axe-core API — Tags](https://www.deque.com/axe/core-documentation/api-documentation/)、[Deque University — List of Axe rules](https://dequeuniversity.com/rules/axe/4.11)、[axe-core-npm issue #1147](https://github.com/dequelabs/axe-core-npm/issues/1147)
**证据类型：** 官方文档 ＋ 社区反馈（issue 中维护者答复） ｜ **置信度：** 高（tag 存在性、fingerprint 建议）；中（具体 axe-core 版本号与「2.2 规则默认关闭」在最新版本是否仍成立 —— **待核实**，需在项目锁定版本上跑一次 `axe.getRules(['wcag22aa'])` 确认）

### 9. Playwright aria snapshot：比 CDP AX 树快照更合适的回归手段

**结论：** Playwright 提供 `expect(page|locator).toMatchAriaSnapshot(template)`，模板是 YAML 树（`- role "name" [attr=value]`），支持：部分匹配（省略 name/属性）、正则（`/Issues \d+/`）、`/url:`、`[level=1]`、`[pressed=true]`、`[invalid=grammar]`、`[required]`、以及 `/children: contain | equal | deep-equal`（可在 `playwright.config.ts` 里全局设 `expect.toMatchAriaSnapshot.children`）。可落盘为 `.aria.yml`（`{ name: 'main.aria.yml' }`），用 `npx playwright test --update-snapshots` 更新；空模板 `toMatchAriaSnapshot('')` 会现场生成。**默认模式是「缺失的快照会生成但测试失败」**，不会静默通过。

**来源：** [Playwright — Aria snapshots](https://playwright.dev/docs/aria-snapshots)、[Playwright — Accessibility testing](https://playwright.dev/docs/accessibility-testing)
**证据类型：** 官方文档 ｜ **置信度：** 高

### 10. 原生 Windows 面的官方命令行扫描器：AxeWindowsCLI

**结论：** 微软 `microsoft/axe-windows` 仓库提供 `AxeWindowsCLI.exe`（安装包 `AxeWindowsCLI-X.Y.Z.msi`，默认装到 `C:\Program Files (x86)\AxeWindowsCLI\<version>\`，可用 `msiexec.exe /i … /quiet` 静默安装）。参数：`--processid` / `--processname`（二选一；processname 要求该名字只有一个进程在跑）、`--outputdirectory`（默认 `.\AxeWindowsOutputFiles`）、`--scanid`、`--scanrootwindowhandle`、`--verbosity quiet|default|verbose`、`--delayinseconds`（0–60，用于等菜单/下拉等瞬态控件出现）、`--customuia`、`--alwayssavetestfile`、`--testallchromiumcontent`（**扫描 Chromium HTML 内容必须显式加，官方注明「主要给浏览器开发团队，其他场景不建议」**）。有错误或指定 `alwayssavetestfile` 时产出 `.a11ytest`，可用 Accessibility Insights for Windows 打开；多顶层窗口会每个窗口产出一个文件。要求 .NET Core 3.0+ 运行时；被扫进程与扫描进程需同权限级别（不能一个 elevated 一个不是）。

**来源：** [microsoft/axe-windows — src/CLI/README.MD](https://github.com/microsoft/axe-windows/blob/main/src/CLI/README.MD)、[microsoft/axe-windows](https://github.com/microsoft/axe-windows)、[Accessibility Insights for Windows（Engineering@Microsoft）](https://devblogs.microsoft.com/engineering-at-microsoft/accessibility-insights-for-windows/)
**证据类型：** 一手源码（官方仓库 README） ｜ **置信度：** 高

**对本项目：** `--testallchromiumcontent` 正好对应 WebView2 阅读面 —— 但官方明确不建议非浏览器团队使用，因此原生面用它扫 GPUI 树、WebView 面继续用 Playwright + axe，是更稳的分工（推断）。

### 11. NVDA 自动化：Guidepup

**结论：** `@guidepup/guidepup` 提供对 NVDA 的程序化控制：机器配置 `npx @guidepup/setup setup`、安装所需 NVDA 资源 `npx @guidepup/setup install`；`await nvda.start()` / `try { … } finally { await nvda.stop() }`；导航用 `nvda.perform(nvda.keyboardCommands.moveToNextGraphic)`（按标题/链接/地标/表单控件/表格等），断言用 `expect(await nvda.lastSpokenPhrase()).toContain("…")`，需要看序列时用 `spokenPhraseLog()`。`@guidepup/playwright` 会在每个测试里自动启停 NVDA，并提供 `nvda.navigateToWebContent()`。同一套 API 形状可跨 NVDA / Orca / VoiceOver。

**来源：** [Guidepup — Testing NVDA](https://www.guidepup.dev/docs/screen-reader-testing/testing-nvda)、[Guidepup — NVDA API](https://www.guidepup.dev/docs/api/class-nvda)、[NVDA Controller Client API 3.0](https://github.com/nvaccess/nvda/blob/master/extras/controllerClient/readme.md)
**证据类型：** 官方文档（工具文档） ｜ **置信度：** 高（API 与命令）；**中/待核实**（对**原生 GPUI 窗口**是否可用 —— 文档面向浏览器场景；NVDA 通过 UIA 读原生窗口，理论上 `nvda.start()` + `perform()` + `lastSpokenPhrase()` 可用，但需实机验证）

### 12. 暗色主题：字重不是可靠杠杆，grade 轴才是

**结论：**
- CHI 2023 研究（两项研究，共 **459 名**参与者）用可变字体 grade 轴做实验：grade 能在**不改变字宽、不引起重排**的前提下改变粗细；结论是亮底暗字（Light Mode）阅读**可靠地更快**。
- Material Design 的可读性研究把暗底亮字下「同样的字看起来更重」的现象归因于 **halation（光晕）**，并据此提出按极性调整 grade。
- 一项针对**中文**智能手机暗色模式的研究（40 名受试者）发现：字体类型、底色、字色对可读性有显著影响，**字重的影响不显著**。

**来源：** [Palmén, Gilbert, Crossland — How bold can we be?（CHI 2023）](https://dl.acm.org/doi/fullHtml/10.1145/3544548.3581552)、[Rashid et al. — Light or Bold?（Journal of Vision, 2024）](https://doi.org/10.1167/jov.24.10.1032)、[Material Design — Adjusting Grade for Mode](https://m3.material.io/blog/readability-research)、[Chen et al. — Text Readability of Smartphone in Dark Mode（2023）](https://dl.acm.org/doi/abs/10.1007/978-3-031-34866-2_2)
**证据类型：** 评测 ｜ **置信度：** 中（样本与任务设置各异；中文研究样本仅 40）

**对本项目（推断）：** `DESIGN.md` 九套主题里三套暗色（`night` / `lantern` / `prism`）正文用霞鹜文楷 / 思源宋体，这两款**都不是可变字体**，没有 grade 轴可调。→ 暗色下不要靠降字重补偿（中文证据显示无效，且会破坏 1.4.12 间距与视觉一致性）；应改为**降低底色与字色的亮度差梯度**（暗底不要纯黑、亮字不要纯白），这与 `DESIGN.md` 现有取值方向一致（`#111C1A` / `#E8EFEA` 等）。

### 13. 现有 WebView 样式层的无障碍覆盖（逐条实测自 `web/src/reader.css`）

**结论：** 已实现且正确：`forced-colors: active` 完整分支（Canvas/CanvasText/Highlight/ButtonFace、`forced-color-adjust`、`#paper-vignette`/`#warm-filter` 移除、焦点环改 `Highlight`）；`prefers-reduced-motion: reduce` 与 `html[data-reduced-motion]` 双路关闭动画与 transform；`prefers-contrast: more`（仅重置滚动条）；`pointer: coarse` 把 `.hl-dot` / `.margin-mark` / `.zen-btn` / `.pill-action` / `#fn-close` 提到 44px；`:focus-visible` 统一 2px `var(--accent)` + `outline-offset`；`@supports not selector(:popover-open)` 与 `data-popover-open` 回退；`[hidden]:not([popover])`。

**缺口（一手源码核对）：**
1. `prefers-contrast: more` **只重置滚动条**，没有关闭 `#warm-filter`（`mix-blend-mode: multiply` 12% / `screen` 6%）与 `#paper-vignette` —— 提高对比度时这两层仍在压低正文对比度。
2. 强制颜色下 `.hl-dot::before` 用 `forced-color-adjust: none` + `border-color: CanvasText`，**四个墨色点视觉上完全相同**，只能靠 `aria-label` 区分 → 强制颜色下的**有视力**用户无法选色（1.4.1 风险）。
3. `#fn-close` 为 28×28px，低于 `DESIGN.md §2.3`「桌面命中区 ≥ 32×32px」。
4. 没有 `prefers-reduced-transparency` 处理；`#ambient-light` 保留 `will-change: transform`（减动时动画停了但合成层仍在）。
5. 没有针对 1.4.12 文本间距（行高 1.5×、段距 2×、字距 0.12×、词距 0.16×）的注入回归。

**来源：** `web/src/reader.css`（本仓库）、`web/src/index.html`（本仓库）
**证据类型：** 一手源码 ｜ **置信度：** 高

### 14. 一轮报告需要更正的四处

**结论：**
1. 一轮 `08` 引用的 **EPUB Accessibility 1.1** 已被 **1.2（CR Draft）** 取代。
2. 一轮 `08` 的 GPUI 章节缺少 `on_a11y_action` / `AccessibleAction` / `a11y_synthetic_children` / `A11ySubtreeBuilder` / `aria_numeric_value` / `Text::new_inaccessible` / `text!(id=)`；且**项目的实际依赖是 `gpui-kit 0.9.0`**，不是上游 gpui main。
3. 一轮 `08` 提到「GPUI 早期版本 Windows 读屏完全不可用（issue #85）」—— 该历史风险在项目当前依赖（gpui-kit 0.9.0，2026-11 发布，release notes 明列 accessibility 修复）下需要重新评估，**不能直接沿用**。
4. 一轮 `08` 明确标注「自动化只能发现约 30% 问题」未取得一手来源 —— 本轮同样**未找到一手来源**，继续不要引用该百分比。

**证据类型：** 官方文档 + 一手源码 + 推断 ｜ **置信度：** 1/2/4 高；3 中（**待核实**）

---

## 可直接落地的规格建议

### A. WCAG 2.2 新增 9 条 → 阅读软件验收表

| SC | 项目内具体动作 | 验收方式 |
|---|---|---|
| 2.4.11 (AA) | 顶部 `<progress>`（z-index 42）、`#zen-bar`/`#zen-bottom-bar`（z-index 60）、`.margin-mark`（z-index 40）不得完全遮住焦点元素 | 键盘 Tab 全程截图：焦点矩形与三层浮层的交集面积 > 0 |
| 2.4.13 (AAA) | 保持 `outline: 2px solid var(--accent)` + `outline-offset: 2px`；`accent/paper` 已 ≥ 4.5:1 | 断言 `getComputedStyle(el).outlineWidth >= 2px` 且 outline 色与 paper 的 ratio ≥ 3:1 |
| 2.5.7 (AA) | 电台 FM 刻度盘：拖动 + 滚轮 + 键盘 + **点按定位**四路；正文划线：键盘选文 + `Ctrl/Cmd+Enter` | 只用单指针点击（不拖动）完成换台与划线 |
| 2.5.8 (AA) | 见 C 表；`#fn-close` 28 → 32px | 遍历可交互元素断言 `w>=24 && h>=24` |
| 3.2.6 (A) | `F1`/`Ctrl+/` 帮助与 `Ctrl+K` 命令面板在四个宿主页同序同位 | aria snapshot 断言帮助入口相对顺序一致 |
| 3.3.7 (A) | OPDS 源、AI 配置、主题包导入不重复要求输入 | 流程回归：同一 URL/密钥只输入一次 |
| 3.3.8 (AA) | 手账私密锁：不得要求记忆口令；若用口令必须可粘贴、支持密码管理器 | 关闭「记忆」路径后仍可解锁 |

### B. 阅读进度语义（修 BUG-05 的规格）

```html
<!-- 现状（web/src/index.html） -->
<progress id="reading-progress" max="100" value="0" aria-label="阅读进度"></progress>
```

```ts
// 建议：与视觉同帧写入，且用 valuetext 表达「章节 + 百分比」
function syncProgress(pct: number, chapter: string) {
  const el = document.getElementById('reading-progress') as HTMLProgressElement;
  const clamped = Math.max(0, Math.min(100, Math.round(pct)));
  el.value = clamped;                       // 原生 progress 已隐含 role=progressbar + valuenow
  el.setAttribute('aria-valuemin', '0');
  el.setAttribute('aria-valuemax', '100');
  el.setAttribute('aria-valuenow', String(clamped));
  el.setAttribute('aria-valuetext', `${chapter} · 约 ${clamped}%`);
  const zenPct = document.getElementById('zen-pct');
  if (zenPct) zenPct.textContent = `${clamped}%`;
}
```

要点：
1. **单一数据源**：视觉进度、`aria-valuenow`、`aria-valuetext`、`#zen-pct`、原生 AX 值必须由同一个 `pct` 在同一次调用里写完（BUG-05 的根因是语义值滞后一个位置事件）。
2. `aria-valuetext` 一旦设置，AT **不再播报** `aria-valuenow`；所以 valuetext 必须自带百分比，不要只写章节名。
3. 滚动/翻页过程中**不要**每帧写 live region；停止 ≥500ms 后用 `#live-feedback`（`role="status" aria-live="polite" aria-atomic="true"`，已存在）播报一次。
4. 翻页后把焦点移到新页起始标题（`tabindex="-1"`），不要让焦点掉回 `body`。
5. 原生侧：GPUI 的进度控件同时设 `.aria_numeric_value()` / `.aria_min_numeric_value()`，并保证 `ElementId` 在数值变化时**保持不变**（否则 AT 看到的是「删除 + 新增」而不是「更新」）。

### C. 指针目标尺寸（实测值 vs 门槛）

| 元素 | 现状 | 2.5.8 AA (24px) | DESIGN §2.3 桌面 (32px) | 建议 |
|---|---|---|---|---|
| `.hl-dot` | 32×32（coarse: 44×44） | ✅ | ✅ | 保持 |
| `.zen-btn` | `min-inline-size:32px; min-block-size:32px`（coarse: 44） | ✅ | ✅ | 保持 |
| `.pill-action` | 32×32（coarse: 44） | ✅ | ✅ | 保持 |
| `.margin-mark` | 32×32（coarse: 44） | ✅ | ✅ | 保持 |
| `#fn-close` | **28×28**（coarse: 44） | ✅ | ❌ | 提到 32×32 |

### D. 浮层 / 抽屉的焦点与 Esc 层级（补 `popover="manual"` 的空缺）

`popover="manual"` **不提供** light-dismiss、不自动响应 Esc、不做焦点陷阱。当前 `#selection-pill` 与 `#footnote-card` 都是 `manual`，因此必须由 JS 明确实现：

```ts
// 建议契约（Web 侧）
// 1) 打开浮层：记录 trigger，浮层内首个可聚焦元素取焦（或用 focusgroup 的 focusgroupstart）
// 2) Esc：先关最上层浮层（footnote-card → selection-pill），焦点回到 trigger；不得一次性退到宿主
// 3) 关闭后：把焦点还给原句/边标（DESIGN §4.1「失选…原句仍有效时回焦原句或边标」）
// 4) 只有一个阻塞层：不得叠确认框（DESIGN §1.2）
```

ARIA 补齐：
- `#footnote-btn` 增 `aria-controls="footnote-card"`（当前只有 `aria-expanded`）。
- `#footnote-card` 已有 `role="dialog" aria-label`；它是非阻塞原位卡片，**不要**加 `aria-modal="true"`（会与「不抢焦点」冲突），但要保证 Esc 可关且焦点不逃逸到背景。
- `#margin-markers` 从 `aria-label` 改为 `role="list"`，每个 `.margin-mark` 补可访问名称（含颜色名 + 原文片段）。

### E. `focusgroup` 回退（运行时 < Chrome 150 时）

```ts
// 特性检测：focusgroup 没有 IDL 反射属性时用属性存在性 + 行为探测
const supportsFocusgroup = 'focusGroup' in HTMLElement.prototype; // 待核实：IDL 属性名
if (!supportsFocusgroup) {
  for (const bar of document.querySelectorAll('[focusgroup]')) {
    const items = Array.from(bar.querySelectorAll<HTMLElement>('button:not([disabled])'));
    items.forEach((el, i) => el.tabIndex = i === 0 ? 0 : -1);   // roving tabindex
    bar.addEventListener('keydown', (e) => {
      const i = items.indexOf(document.activeElement as HTMLElement);
      if (i < 0) return;
      const horizontal = getComputedStyle(bar).flexDirection.includes('row');
      const next = horizontal ? 'ArrowRight' : 'ArrowDown';
      const prev = horizontal ? 'ArrowLeft' : 'ArrowUp';
      let j = -1;
      if (e.key === next) j = (i + 1) % items.length;             // wrap
      else if (e.key === prev) j = (i - 1 + items.length) % items.length;
      else if (e.key === 'Home') j = 0;
      else if (e.key === 'End') j = items.length - 1;
      if (j < 0) return;
      e.preventDefault();
      items.forEach((el, k) => el.tabIndex = k === j ? 0 : -1);
      items[j].focus();
    });
  }
}
```
> `focusgroup` 的 IDL 反射属性名（`focusGroup` / `focusGroupStart`）**待核实**；若不可靠，用「按一次 ArrowRight 看 `document.activeElement` 是否变化」的行为探测更稳。

### F. EPUB 渲染注入规格（阅读面）

| EPUB 标记 | 注入/映射 | 理由 |
|---|---|---|
| `epub:type="pagebreak"` | 同时保留 `epub:type`，**加** `role="doc-pagebreak"` + `title`/`aria-label`（页码） | `epub:type` 不被 AT 识别；只有 `role` 是无障碍一致性必需 |
| 页码断点位置 | **不要**用 `<a>` | HTML 中 `a` 已改为仅作链接 |
| `epub:type` 地标（`bodymatter`/`toc`/`landmarks` 等） | 按 [EPUB Type → ARIA Role Authoring Guide 1.1](https://www.w3.org/TR/epub-aria-authoring) 映射 role；**同时**保留 EPUB landmarks | AT 只能看到当前文档的 ARIA landmarks，两者互补 |
| 内容文档 `<html>` | 保留/补齐 `lang`（`xml:lang` → `lang`） | package 的语言对内容文档无效 |
| package `dc:language` | 导入时读入，用于**预加载 TTS 引擎**与朗读音色默认值 | 规范明确阅读系统以此优化体验 |
| `accessModeSufficient` / `accessibilityFeature` / `accessibilityHazard` | 导入器解析并在书目详情页展示（MUST） | 1.2 的 discoverability 要求 |
| `accessMode` / `accessibilitySummary` | 展示（SHOULD），缺项留空不伪造 | 同上 |
| 图片 | 保留 `alt`；缺 `alt` 的插图在导入报告里计数 | 1.2 起图片类内容必须满足 WCAG 的 alt + 扩展描述要求 |

### G. 视觉与认知包容参数表（与 `DESIGN.md` 对齐后的增量）

| 维度 | 现有值 | 本轮建议 |
|---|---|---|
| 正文对比度 | ≥ 7.0:1（AAA），九套主题实测 12.57–14.09:1 | 保持；**不要**引入 APCA 作为放行条件（WCAG 3 算法未定） |
| 暗色字重补偿 | 未做 | **不做**（中文暗色研究显示字重影响不显著；且字体无可变 grade 轴）；改为控制底色/字色亮度梯度 |
| `prefers-contrast: more` | 仅重置滚动条 | 追加：`#warm-filter, #paper-vignette, #ambient-light { display: none }`；边框与焦点环提到 `CanvasText`/`Highlight` |
| 强制颜色下的墨色点 | 四色同形同色 | 给四色加**不同形状/字形**（如 ● ▲ ■ ◆ 或首字「琥/苔/玫/暮」），颜色不再是唯一区分 |
| 文本间距 1.4.12 | 未验 | CI 注入 `line-height:1.5; letter-spacing:.12em; word-spacing:.16em;` + `p{margin-bottom:2em}` 后断言无裁切、无横向滚动 |
| 减少动态 | CSS + `data-reduced-motion` 双路 | 追加 `prefers-reduced-transparency`；减动时移除 `#ambient-light` 的 `will-change` |
| 200% 缩放 / 最小窗 | 1024×720 已验 | 追加 320px 宽回流（仅 Web 面）与「最大字号 × 最长书名 × 最长译文 × 最窄窗」组合 |

### H. CI 可执行命令

```bash
# 1) Web 面：安装 axe（当前 web/package.json 缺这一项）
cd web && npm i -D @axe-core/playwright

# 2) axe 扫描（WCAG 2.2 AA 累积 tag；注意没有 wcag22a）
npx playwright test tests/a11y.spec.ts --project=reader
```

```ts
// web/tests/a11y.spec.ts
import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const fingerprint = (r: any) =>
  JSON.stringify(r.violations.map((v: any) => ({ rule: v.id, targets: v.nodes.map((n: any) => n.target) })), null, 2);

for (const scheme of ['light', 'dark'] as const) {
  test(`a11y ${scheme}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await page.goto('http://127.0.0.1:4178/index.html');
    const results = await new AxeBuilder({ page }).withTags(TAGS).analyze();
    await test.info().attach(`axe-${scheme}`, { body: JSON.stringify(results, null, 2), contentType: 'application/json' });
    expect(fingerprint(results)).toMatchSnapshot();
  });
}

test('reduced motion kills animation', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('http://127.0.0.1:4178/index.html');
  const durs = await page.evaluate(() =>
    [...document.querySelectorAll('*')].map(el => getComputedStyle(el).animationDuration + '|' + getComputedStyle(el).transitionDuration));
  expect(durs.every(d => /^(0s|0ms)\|(0s|0ms)$/.test(d))).toBe(true);
});

test('forced colors keeps text readable', async ({ page }) => {
  await page.emulateMedia({ forcedColors: 'active' });
  await page.goto('http://127.0.0.1:4178/index.html');
  await expect(page.locator('#reader')).toBeVisible();
  // 四色墨点必须仍可区分（形状/字形），见 G 表
});

test('reader surface aria snapshot', async ({ page }) => {
  await page.goto('http://127.0.0.1:4178/index.html');
  await expect(page.locator('body')).toMatchAriaSnapshot({ name: 'reader-body.aria.yml' });
});
```

```ts
// playwright.config.ts —— 全局严格化 aria snapshot
export default defineConfig({
  expect: { toMatchAriaSnapshot: { children: 'deep-equal' } },
});
```

```powershell
# 3) 原生 Windows 面：官方 UIA 扫描（需 .NET Core 3.0+；被扫进程与扫描进程同权限级别）
msiexec.exe /i AxeWindowsCLI-X.Y.Z.msi /quiet
& "C:\Program Files (x86)\AxeWindowsCLI\<version>\AxeWindowsCLI.exe" `
  --processName glow-reading.exe `
  --outputDirectory target\a11y `
  --scanId glow-reading-1217 `
  --delayInSeconds 5 `
  --verbosity verbose `
  --alwayssavetestfile
# 产出 .a11ytest，用 Accessibility Insights for Windows 打开复核
# 注意：--testallchromiumcontent 官方标注「主要给浏览器开发团队」，本项目默认不加，WebView 面交给 Playwright+axe
```

```bash
# 4) 读屏回归（NVDA）
npx @guidepup/setup setup
npx @guidepup/setup install
```

```ts
import { test, expect } from '@playwright/test';
import { nvda } from '@guidepup/guidepup';

test('进度播报', async ({ page }) => {
  await nvda.start();
  try {
    await page.goto('http://127.0.0.1:4178/index.html');
    await nvda.perform(nvda.keyboardCommands.moveToNextFormField);
    expect(await nvda.lastSpokenPhrase()).toContain('阅读进度');
  } finally { await nvda.stop(); }
});
```

---

## 与现有实现的差距

> 优先级按「对读屏/低视力用户的实际阻断程度」排序，而不是按修复成本。

### P0（发布前必修）

| # | 差距 | 依据 | 建议 |
|---|---|---|---|
| 1 | **进度语义值滞后一个位置**（BUG-05：视觉 40% 报 0、视觉 20% 报 40） | `docs/CUA_E2E_TEST_REPORT_2026-12-17.md` BUG-05；`web/src/index.html` 的 `<progress>`；APG valuetext 规则 | 见 §B：单一数据源 + 同帧写 `value`/`aria-valuenow`/`aria-valuetext`/`#zen-pct` |
| 2 | **阅读工具箱卡片对读屏不可见**（BUG-06：8 张卡只有「收起」可读） | CUA 报告 BUG-06；一轮 README 称已补 `Role::Button` 与名称，但 CUA 报告日期早于该修复 —— **需复验** | 用 AxeWindowsCLI + AX 树复验；若仍缺，按 GPUI 文档补 `.id()` + `.role(Role::Button)` + `.aria_label()`，并确认 `ElementId` 稳定 |
| 3 | **`#margin-markers` 的 `aria-label` 落在 `role=generic` 上** | `web/src/index.html`；MDN generic role；ARIA in HTML | 改 `role="list"`，每个 `.margin-mark` 补名称 |
| 4 | **`popover="manual"` 无 Esc / 焦点契约** | `web/src/index.html`（`#selection-pill`、`#footnote-card`） | 见 §D；`#footnote-btn` 补 `aria-controls` |

### P1

| # | 差距 | 依据 | 建议 |
|---|---|---|---|
| 5 | 强制颜色下四色墨点视觉不可区分 | `web/src/reader.css`（`forced-color-adjust: none` + 统一 `CanvasText` 边框） | 加形状/字形区分（§G） |
| 6 | `prefers-contrast: more` 未关闭暖光滤镜/纸纹/环境光 | `web/src/reader.css` | 追加隐藏规则（§G） |
| 7 | `focusgroup` 无回退，且未验证 WebView2 运行时版本 | `web/src/index.html`；caniuse / web-features（Chrome 150+） | 加 roving tabindex 回退（§E）+ 运行时版本冒烟 |
| 8 | EPUB 渲染未把 `epub:type` 映射为 `role`（尤其 `doc-pagebreak`） | EPUB A11y Techniques 1.2 原文 | 见 §F 映射表 |
| 9 | 导入器未呈现 EPUB 无障碍元数据、未用 `dc:language` 预加载 TTS | EPUB A11y 1.2 §2 / Techniques §3.5 | 见 §F |
| 10 | 无 axe（`web/package.json` 缺 `@axe-core/playwright`） | `web/package.json` 一手核对 | 安装 + §H 用例 |
| 11 | 原生面无 UIA 自动化门禁 | 无相关脚本；CUA 报告全靠人工 AX 抽样 | AxeWindowsCLI 进 CI（§H） |

### P2

| # | 差距 | 依据 |
|---|---|---|
| 12 | `#fn-close` 28px 低于 DESIGN 的 32px 桌面下限 | `web/src/reader.css` vs `DESIGN.md §2.3` |
| 13 | 无 1.4.12 文本间距注入回归 | 一轮 `08` 已列，本轮确认 CSS/测试均无 |
| 14 | 无 `prefers-reduced-transparency` 处理；减动时 `#ambient-light` 仍留 `will-change` | `web/src/reader.css` |
| 15 | 手账私密锁的解锁方式未按 3.3.8 审查（是否要求记忆口令、是否可粘贴） | `DESIGN.md §5` 只写「解锁按钮」；**待核实**实际实现 |
| 16 | 电台 FM 刻度盘是否有点按定位（2.5.7） | `DESIGN.md §6.2` 写「支持拖动、滚轮与键盘」，未提点按 —— **待核实** |

### 与一轮 README 的对照

`docs/research/README.md` 记录的已落地项（进度 `<progress>` 同步显式 `aria-valuemin/max/now/valuetext`、工具卡补 `Role::Button`、共读抽屉 `min_w_0` 修复、专注模式单次 Esc）在**方向上与本轮结论一致**；但：
- CUA 报告（2026-12-17）中的 BUG-05/06 是**同一批问题的原始记录**，README 的「已修复」条目需要用本轮建议的自动化手段**复验**而不是引用结论。
- README 未覆盖：EPUB 1.2 与 `epub:type`→`role`、`focusgroup` 支持边界、AxeWindowsCLI、Guidepup、`prefers-contrast: more` 缺口。

---

## 矛盾与缺口

### 矛盾（记录，不静默解决）

1. **`focusgroup` 记忆 token 的拼写**：Open UI 现行 explainer（最后更新 2026-07-28）写 **`nomemory`**（一个词）；Chrome for Developers 的 RFC 博客表格里写 **`no-memory`**，并给出 CSS `focus-group-memory: none`。→ 以 Open UI explainer 为准，但**项目当前未使用该 token，无影响**；若将来使用，需在目标运行时上实测。
2. **是否存在 `grid` 行为 token**：Open UI 现行 explainer 把 grid / item-controls / feed 明确移到 [Focusgroup V2 explainer](https://open-ui.org/components/focusgroup-v2.explainer/)（"now proposed separately"）；另有二手博客称「没有 grid」。→ 结论：V1（Chrome 150 落地版）**不含** grid；V2 仍在提案阶段。项目只用 `toolbar`，不受影响。
3. **aria-label 在 generic 元素上的实际表现**：规范层「禁止命名 / 被忽略」（MDN、ARIA in HTML）vs 社区实测「部分浏览器会把它提升为 `region` landmark」（Matuzović 2026-05-22）。→ 两种结果都不是期望语义，统一按「改用 `role="list"`」处理。
4. **axe-core 的 WCAG 2.2 规则是否默认关闭**：Deque University 规则页（示例为 4.11 版）写「These rules are disabled by default, until WCAG 2.2 is more widely adopted」；另有二手来源提到 4.13 的 tag 表。→ **需在项目锁定版本上实跑 `axe.getRules(['wcag22aa'])` 确认**，本报告不引用具体版本号。
5. **Chrome DevTools 是否已显示 APCA `Lc`**：仅见于二手来源（coolcolor.space，2026-11-10），未在 Chrome 官方文档核实 → **待核实**，不要写进设计规范。
6. **APCA 在 WCAG 3 中的状态**：官方草案全文零命中（我实测）vs 多个二手来源称「APCA 是 WCAG 3 的候选/beta」。→ 不矛盾（草案未定算法，APCA 是候选之一），但**都不能作为合规依据**。

### 缺口（本轮未能核实）

1. **`gpui-kit 0.9.0` 的无障碍 API 表面**：是否已暴露 `on_a11y_action` / `AccessibleAction` / `a11y_synthetic_children` / `A11ySubtreeBuilder` / `aria_numeric_value` / `Text::new_inaccessible`。需查 `gpui-kit.com/docs/accessibility/` 或 0.9.0 源码。**这决定 P0-2 的修法。**
2. **项目所用 WebView2 运行时版本**是否 ≥ Chromium 150（决定 `focusgroup` 是否生效）。
3. **EPUB Accessibility 1.2 CR Draft 的具体发布日期**（页面正文未取到）。
4. **EN 301 549 V4.1.1（2026-09）** 的版本与日期本轮未复核，沿用一轮 `08` 报告的记载 → **待复核**。
5. **Guidepup 对原生 GPUI 窗口（非浏览器）是否可用** —— 文档只讲浏览器场景。
6. **原生 Rust 侧代码**（`crates/desktop/**`）本轮无法逐文件核对（只读、无检索工具）：`aria_label` / `Role::` / `tab_stop` / `ElementId` 稳定性 / 抽屉 Esc 栈 / 手账锁实现均**待核实**。
7. **`.margin-mark` 是否有可访问名称**（由 JS 生成，`index.html` 与 `reader.css` 中不可见）。
8. **「自动化只能发现约 30% 无障碍问题」** —— 一轮与本轮均未找到一手来源，**继续不要引用**。

---

## 来源清单

### 保留（关键）

**标准与规范**
- [What's New in WCAG 2.2（WAI）](https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/) — 9 条新增 SC 的原文与等级、4.1.1 移除、REC 发布日期 2023-10-05。
- [WCAG 2.2 规范全文](https://www.w3.org/TR/WCAG22/) — 条款原文、§5.6/§5.7 新增章节、向后兼容说明。
- [W3C Accessibility Guidelines (WCAG) 3.0（WD 2026-09-10）](https://www.w3.org/TR/wcag-3.0/) — 版本状态、四层结构、reporting tiers、对比度「to be determined」原文、APCA 零命中。
- [WCAG 3.0 publication history](https://www.w3.org/standards/history/wcag-3.0/) — 历次 WD 日期。
- [For Review: WCAG 3 Working Draft – September 2026（WAI）](https://www.w3.org/WAI/news/2026-09-10/wcag3/) — 官方评审入口。
- [WCAG 3 Introduction（WAI）](https://www.w3.org/WAI/standards-guidelines/wcag/wcag3-intro/) — 「WCAG 3 不取代 WCAG 2」与成熟度声明。
- [EPUB Accessibility 1.2（CR Draft）](https://www.w3.org/TR/epub-a11y-12/) — 状态、WCAG 基线、无障碍元数据 MUST/SHOULD、页码导航与同步朗读要求。
- [EPUB Accessibility Techniques 1.2（Group Note）](https://www.w3.org/TR/epub-a11y-tech-12/) — `epub:type` 不被 AT 识别 / 必须配 `role`、页码断点不用 `<a>`、package `xml:lang` 与 `dc:language` 用于 TTS、landmarks 互补、media overlay 的 `pagebreak` 跳过。
- [EPUB Type to ARIA Role Authoring Guide 1.1](https://www.w3.org/TR/epub-aria-authoring) — `epub:type` → ARIA role 映射表（阅读面注入用）。

**平台与组件**
- [GPUI docs — Accessibility（上游 main）](https://raw.githubusercontent.com/zed-industries/gpui/main/docs/src/app/accessibility.md) — 现行 AccessKit API 全表面、稳定 ID、`on_a11y_action`、synthetic children、Linux 双后端。
- [GPUI a11y 示例](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/a11y.rs) — 可运行参照实现。
- [longbridge/gpui-kit v0.9.0 release](https://github.com/longbridge/gpui-kit/releases/tag/v0.9.0) — 项目实际依赖的版本与 accessibility 修复声明。
- [GPUI Kit — Accessibility Guide](https://gpui-kit.com/docs/accessibility/) — 0.9.x 的角色/名称/状态/动作说明（待逐条比对）。
- [Focusgroup (Explainer) · Open UI](https://open-ui.org/components/scoped-focusgroup.explainer/) — token 集合、默认修饰符、行为→角色映射与优先级、`focusgroupstart`。
- [Focusgroup V2 (Explainer)](https://open-ui.org/components/focusgroup-v2.explainer/) — V2 token（grid/feed/itemcontrols）与「未知 token 被忽略」。
- [web features explorer — focusgroup](https://web-platform-dx.github.io/web-features-explorer/features/focusgroup/) — Chrome 150（2026-06-30）/ Edge 150（2026-07-02）落地日期。
- [caniuse — focusgroup](https://caniuse.com/mdn-html_global_attributes_focusgroup) — 浏览器支持矩阵与 69.26% 全球使用率。

**ARIA 实践**
- [APG — Communicating Value and Limits for Range Widgets](https://www.w3.org/WAI/ARIA/apg/practices/range-related-properties/) — progressbar 的 valuenow/valuetext 规则（BUG-05 修法依据）。
- [APG — Providing Accessible Names and Descriptions](https://www.w3.org/WAI/ARIA/apg/practices/names-and-descriptions/) — aria-label 会遮蔽后代内容。
- [MDN — ARIA: generic role](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/generic_role) — generic 角色禁止命名。
- [ARIA in HTML（W3C）](https://www.w3.org/TR/html-aria/) — 「Naming prohibited」定义。

**自动化工具**
- [Playwright — Accessibility testing](https://playwright.dev/docs/accessibility-testing) — axe 集成、WCAG tag 现状、`violationFingerprints()`、自动化免责。
- [Playwright — Aria snapshots](https://playwright.dev/docs/aria-snapshots) — `toMatchAriaSnapshot`、YAML 语法、`/children` 模式、`.aria.yml`、`--update-snapshots`。
- [axe-core API — Tags](https://www.deque.com/axe/core-documentation/api-documentation/) — `wcag22aa` 存在、`wcag22a` 不存在。
- [Deque University — List of Axe rules](https://dequeuniversity.com/rules/axe/4.11) — WCAG 2.2 规则单列与默认关闭说明（版本待核实）。
- [microsoft/axe-windows — CLI README](https://github.com/microsoft/axe-windows/blob/main/src/CLI/README.MD) — AxeWindowsCLI 全部参数、输出、.NET 依赖与权限要求。
- [microsoft/axe-windows](https://github.com/microsoft/axe-windows) — NuGet 与自动化引擎。
- [Guidepup — Testing NVDA](https://www.guidepup.dev/docs/screen-reader-testing/testing-nvda) — 安装、启停、导航、断言。
- [Guidepup — NVDA API](https://www.guidepup.dev/docs/api/class-nvda) — `perform` / `lastSpokenPhrase` / `spokenPhraseLog` / `keyboardCommands`。
- [NVDA Controller Client API 3.0](https://github.com/nvaccess/nvda/blob/master/extras/controllerClient/readme.md) — 底层 DLL 接口（备选方案）。

**评测**
- [Palmén, Gilbert, Crossland — How bold can we be?（CHI 2023）](https://dl.acm.org/doi/fullHtml/10.1145/3544548.3581552) — grade 轴、459 名受试者、亮/暗极性。
- [Rashid et al. — Light or Bold?（Journal of Vision, 2024）](https://doi.org/10.1167/jov.24.10.1032) — weight vs grade 的可读性对比。
- [Chen et al. — Text Readability of Smartphone in Dark Mode（2023）](https://dl.acm.org/doi/abs/10.1007/978-3-031-34866-2_2) — 中文暗色模式：字重影响不显著。

**本仓库一手文件**
- `web/src/index.html`、`web/src/reader.css`、`web/package.json`、`crates/desktop/Cargo.toml`、`DESIGN.md`、`docs/CUA_E2E_TEST_REPORT_2026-12-17.md`、`docs/research/README.md`、`docs/research/08-accessibility-qa.md`

### 降权 / 未采用

- `useuix.com`、`accessibility.build`、`otherwise.solutions`、`colourwise.app`、`coolcolor.space`、`qodex.ai`、`emit-solution.com`、`lawsyoucanfeel.com`、`agenticdevelopercookbook.com`、`deepwiki.com` — 二手汇编或 SEO 向内容；仅用于交叉印证（APCA 状态、focusgroup token 争议、axe tag 争议），正文结论均已回到 W3C / 官方仓库 / 同行评议原文。
- `lauraesteves.com` — 二手转述；其核心结论已由 MDN generic role 与 ARIA in HTML 原文支撑。
- `matuzo.at`（Matuzović 2026-05-22）— 保留为**社区实测**证据（aria-label on generic 的浏览器差异），不作为规范依据。
- `html.spec.whatwg.org/multipage/interactive-elements.html` — 本轮抓取只落到 `details`/`summary`/commands 章节，未取到 focusgroup 规范正文；focusgroup 结论改用 Open UI explainer + 浏览器支持数据。
- `m3.material.io/blog/readability-research` — 页面为 JS 渲染，未能取得原文；仅通过搜索摘要与 CHI 论文交叉使用，**不单独引用其数值**。
- `w3.org/WAI/ARIA/apg/patterns/progressbar/` — 404；改用 APG 的 range-related-properties 页面。
- 一轮 `08` 中的 `accessibility.build` / `ngbracket` / `builderify` 等第三方解释 — 继续降权。
