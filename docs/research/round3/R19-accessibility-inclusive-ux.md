# R19 · 无障碍与包容性 UX：把「人性化」落到可验收（2026）

> 增量定位：`docs/research/round2/R10-accessibility-2026.md` 已覆盖 WCAG 2.2 新增 9 条、WCAG 3/APCA 状态、EPUB A11y 1.2、`focusgroup`、AxeWindowsCLI、Guidepup。本轮只补 **① WCAG 2.2 全部 86 条 SC 的阅读软件适用版逐条清单、② 一手源码复核后与 R10 不一致或已变化的结论、③ 键盘选文 / iframe 焦点 / 读屏原生选区这类未被覆盖的角度、④ 可测的验收清单 v2 与 10 项最可能不达标**。
> 证据分级：**官方文档**（规范/厂商原文）｜**一手源码**（本仓库或上游仓库文件）｜**评测**｜**社区反馈**｜**推断**（我的推导，需自行验证）。
> 检索限制（如实记录）：本轮 `web_search` 的 Exa 通道多次返回 429（rate limit），故绝大多数外部事实改为**直接 fetch 权威 URL**（w3.org / raw.githubusercontent.com / learn.microsoft.com / developer.chrome.com / dequeuniversity.com / nvaccess.org）。因此「社区反馈」类证据本轮几乎缺失；Orca 与 VoiceOver 的官方页面未取到正文（404 或仅目录页），相关结论标为待核实。

---

## 摘要（5 条以内、可执行）

1. **P0：选区微墨条对键盘用户不可达。** `web/src/reader.ts::openSelectionPill()` 只 `showManualPopover(pill)` + `syncToolbarTabstops(pill)`，**不移动焦点**；而选区产生在章节 iframe 内、微墨条在父文档，键盘用户选完句子后要 Tab 穿过整篇正文才能到墨条。修法：选区成立时提供 `Alt+M`（或 `Shift+F10`）把焦点送进墨条，`Esc`/关闭后把焦点还给选区起点元素（`tabindex="-1"` 临时锚）。
2. **P0：键盘选文在正文中没有起点。** 正文 iframe 的 `body` 不可聚焦、没有插入点，`onKey` 在分页模式下还会 `preventDefault()` 掉无修饰的 `←/→/PageUp/PageDown`。目前唯一可行的键盘选文路径是 **NVDA「原生选区模式」**（Chromium ≥ 134 才支持，`NVDA+Shift+F10`，默认关闭）。修法：给正文加显式「选区起点/扩展」键（`Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行），用 `Selection.setBaseAndExtent()` 驱动，**不要**拦截裸方向键。
3. **P0：axe 门禁不含 WCAG 2.2，且升级到 4.14 后新增一条默认开启的 CJK 敏感规则。** `web/tests/a11y.spec.ts` 的 `WCAG_TAGS` 只有 `wcag2a/2aa/21a/21aa`；一手核对 `axe-core/lib/rules/target-size.json` 为 `"enabled": false`（标签 `wcag22aa`/`wcag258`/`EN-301-549v4`），Deque University 4.14 规则表确认 **4.14 里带 `wcag22aa` 的只有 `target-size` 一条**、且无 2.4.11 / 2.5.7 的自动规则。同时 4.14.0（2026-10-05）把 `label-content-name-mismatch` **改为默认开启并支持 CJK 分词**，而 `#fn-close` / `#jump-back-close` 的可见文字是「×」、可访问名称是「收起注脚 / 关闭回退条」——需实跑确认是否被判 serious（门禁会红）。
4. **P1：认知与情绪侧有一处与 DESIGN 直接冲突的落差。** DESIGN §3.2 要求加载失败提供「读屏警报」，但 `web/src/index.html` 的 `#status` 是 `role="status" aria-live="polite"`（且未 `aria-atomic`），`reader.ts::failure()` 走的就是它——错误是**礼貌播报**而不是警报。另：跳转回退条 15 秒自动消失属于 2.2.1 的时间限制，目前只有「关闭 / Esc / 翻页」，没有「延长或关闭时限」。
5. **P1：把「更优雅」与「更可达」合成一件事做。** 四色墨痕目前**只有颜色**区分（`reader.css` 里四个 `.hl-dot::before` 同为圆形、四个 `.margin-mark::before` 同为 3×20px 竖条），DESIGN §2.2 明写「色标有名称及形状反馈」；强制颜色下 `forced-color-adjust: none` 会**保留主题墨色**（不是 R10 说的「四色变得完全相同」），在 Windows 高对比深色下反而可能对比不足。给四色各加一个形状/字形，是同时改善色觉缺陷、强制颜色与「高级感」的低成本动作。

---

## 关键发现

### 1. WCAG 2.2 的发布状态与完整 SC 集合（官方文档，高）

**结论：** WCAG 2.2 是 W3C Recommendation，**2023-10-05 首次发布，2024-12-12 带勘误重发**；正文明确「conforms to WCAG 2.2 也符合 2.0 与 2.1」，并建议把 2.2 作为新的 conformance target。共 86 条 SC（4.1.1 Parsing 已移除并标为 Obsolete）。等级分布按 guideline 逐条核对如下（见「可直接落地的规格 §A」全表）。
**来源：** [WCAG 2.2](https://www.w3.org/TR/WCAG22/)、[WCAG 2.2 编辑版（含等级表）](https://w3c.github.io/wcag/guidelines/22/)
**证据类型：** 官方文档 ｜ **置信度：** 高（等级表逐条来自编辑版页面；发布/重发日期来自规范正文 Status 段）

### 2. 规范原文（本轮逐条取回，供验收引用）

- **1.4.12 Text Spacing（AA）**：行高 ≥ 1.5×字号、段后距 ≥ 2×字号、字距 ≥ 0.12×字号、词距 ≥ 0.16×字号，**同时设置且不改其它属性时不得丢失内容或功能**；Note 1 明确「内容不必使用这些值，要求是用户覆盖后不丢内容」。→ 本项目正文样式全部带 `!important`（`reader.ts::styles()`），需实跑注入回归。
- **1.4.10 Reflow（AA）**：纵向滚动内容在 **320 CSS px 宽**（= 1280px @400%）下不得需要二维滚动；例外含「必须保持工具栏可见的界面」。
- **2.5.8 Target Size (Minimum)（AA）**：≥ **24×24 CSS px**，五条例外（Spacing / Equivalent / Inline / User Agent Control / Essential）；Note 1 明确滑块、色板、可定位光标的编辑区**算作一个目标**。
- **2.3.1（AA 级 A）**：任何 1 秒内闪烁不超过 3 次，或低于一般闪烁与红闪阈值。**2.3.3（AAA）**：交互触发的动效可关闭，除非必要。
- **2.2.2（AA 级 A）**：自动开始、持续 > 5 秒、且与其它内容并行的移动/闪烁/滚动信息必须有暂停/停止/隐藏机制；自动更新信息同理。
- **2.1.4（AA 级 A）**：仅用字母/数字/标点实现的快捷键必须可关闭、可改键（含非打印键）、或仅在组件聚焦时生效。
- **2.4.11（AA）**：组件获得键盘焦点时不得因作者创建的内容而**完全**隐藏。
- **2.5.7（AA）**：所有用拖拽实现的功能必须能由**单指针不拖拽**达成。
- **3.3.8（AA）**：认证任一步不得要求认知功能测试（记忆口令、解谜），除非提供 Alternative / Mechanism / Object Recognition / Personal Content 之一。
- **4.1.3（AA）**：状态消息可通过 role 或属性被程序化确定，从而**不需获得焦点**即可由 AT 呈现。
**来源：** [WCAG 2.2 规范全文](https://www.w3.org/TR/WCAG22/)（本轮以 answer 模式逐条取回原文）
**证据类型：** 官方文档 ｜ **置信度：** 高

### 3. EPUB `epub:type` → ARIA role 映射表（官方文档，高）——R10 之外的新增量

**结论：** 官方映射表比 R10 描述更细，且有三条**新增/变化**：`doc-endnote` **已弃用**（尾注语义改由 `doc-endnotes` 段内的列表项隐含）；`landmarks` 映射到 `directory`（不是无角色）；`cover` **无角色**而 `cover-image` → `doc-cover`（且 `doc-cover` 只能用于图片，用于 section 会让 AT 把整段当图片）。

| `epub:type` | role | 允许的元素 |
|---|---|---|
| `pagebreak` | `doc-pagebreak` | `hr` |
| `toc` | `doc-toc` | `nav`, `section` |
| `landmarks` | `directory` | `ol`, `ul` |
| `footnote` | `doc-footnote` | `aside`, `footer`, `header` |
| `noteref` / `biblioref` / `glossref` / `backlink` | `doc-noteref` / `doc-biblioref` / `doc-glossref` / `doc-backlink` | `a` |
| `glossary` / `chapter` / `part` | `doc-glossary` / `doc-chapter` / `doc-part` | `section` |
| `bodymatter` / `frontmatter` / `backmatter` / `titlepage` / `cover` | **无角色** | — |
| `cover-image` | `doc-cover` | `img` |

配套规则：每个 `role` 只能有**一个** DPUB 角色（第二个只能是 WAI-ARIA fallback，且不能是 Abstract role）；地标类角色必须 `aria-labelledby` 或 `aria-label`，重复地标需唯一标签；**不要覆盖 `body` 的角色**（其隐含角色是 `document`）；不要因为内容拆成多个文件就重复语义。
**来源：** [EPUB Type to ARIA Role Authoring Guide 1.1](https://www.w3.org/TR/epub-aria-authoring/)
**证据类型：** 官方文档 ｜ **置信度：** 高

**一手源码复核：** `web/src/reader.ts::prepareContent()` 只做 `addStylesheetCss` / 字体 / 事件绑定，**没有任何 `epub:type` → `role` 映射，也没有给内容文档补 `lang`**（`syncIframeCssVars()` 只写 `colorScheme` 与 CSS 变量）。→ R10 的 P1-8 至今**未实现**（本轮由源码确认），且新增一条 3.1.1 风险。
**证据类型：** 一手源码 ｜ **置信度：** 高

### 4. NVDA：浏览模式 / 焦点模式 / iframe / 原生选区（官方文档，高）

**结论（用户指南原文，版本标注 NVDA 2026.3.3）：**
- 浏览模式把网页呈现为「a flat representation that can be navigated with the cursor keys as if it were a normal text document」；焦点模式下「almost all keys are passed to the control」；`NVDA+Space` 切换；`Esc` 回到浏览模式（自动进入时）。
- frame 是浏览模式元素：`m` / `Shift+M` 跳下一个/上一个 frame；嵌入对象用 `o` / `Shift+O`，`Enter` 进入，**`NVDA+Control+Space` 回到包含它的浏览模式文档**。
- 自动焦点模式：「NVDA will automatically switch to focus mode if you tab to or click on a particular control that requires it」，反向亦然；「Automatic focus mode for caret movement」可让方向键进出焦点模式。
- **原生选区模式（本轮关键增量）**：默认情况下在浏览模式用 `Shift+方向键` 选区**只存在于 NVDA 的浏览模式表示里**，屏幕上看不到、`Ctrl+C` 只复制纯文本；开启 Native Selection Mode 后文档原生选区跟随 NVDA 选区，可复制富内容。**目前支持：Firefox、Thunderbird、Chrome / Edge / 任何基于 Chromium 134 及更新的浏览器**、Word / Outlook（后者不可关闭）。切换键 `NVDA+Shift+F10`；设置项默认 **Disabled**，对新建文档生效。
**来源：** [NVDA User Guide](https://www.nvaccess.org/files/nvda/documentation/userGuide.html)
**证据类型：** 官方文档 ｜ **置信度：** 高

**对本项目的直接含义（推断）：** WebView2 是 Chromium 内核，因此「原生选区模式」在 WebView2 运行时 ≥ Chromium 134 时可用——但它**只解决「已有插入点之后扩展选区」**，不解决「正文没有插入点」；而且它默认关闭、需用户手动开启。→ 应用必须自带键盘选文起点，不能把可达性押在读屏的默认关闭选项上。

### 5. 键盘接口规范：APG 的硬规则（官方文档，高）

**结论：** roving tabindex 要求复合控件内**只有一个** `tabindex="0"`、其余 `-1`，移动时把当前置 `-1`、新目标置 `0` 并 `focus()`；`aria-activedescendant` 要求容器角色支持、且被引用元素是后代或被 `aria-owns`。冲突规避：**避免「任何修饰键 + Tab / Enter / Space / Escape」**、避免 `Meta+单键`、避免 `Alt+功能键`；AT 侧避免 Caps Lock / Insert / Scroll Lock，macOS 避免 Control+Option；浏览器侧特别注意地址栏、刷新、书签/历史、**查找**。原文另有一句可直接引用：「Do not use keyboard shortcuts as a substitute for access via navigation.」
**来源：** [APG — Developing a Keyboard Interface](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
**证据类型：** 官方文档 ｜ **置信度：** 高

**对照本项目（一手源码）：** `onKey` 里 `Ctrl+F`（转发为搜索）与浏览器/读屏「查找」冲突（APG 点名要避开的类别）；`F6` 在 Windows 上是「在窗格间移动焦点」的系统约定，被用作「聚焦上栏」需要复核；`Alt+Z` 属「Alt+字母」，APG 只禁「Alt+功能键」，可接受但需确认与输入法/菜单助记键不冲突。`initToolbarRoving()` 已实现 roving tabindex 回退（`supportsFocusgroup` 为假时），符合 APG。
**证据类型：** 一手源码 + 推断 ｜ **置信度：** 中（`supportsFocusgroup` 的判定实现未读到，标待核实）

### 6. CDP Accessibility 域：命令与忽略原因枚举（官方文档，高）

**结论：** `Accessibility` 域标为 **experimental**，依赖 `DOM`；命令：`enable`（使 `AXNodeId` 在多次调用间保持一致，并**会打开无障碍、影响性能**）、`disable`、`getPartialAXTree`（`nodeId` / `backendNodeId` / `objectId`，`fetchRelatives` 默认 true）、`getFullAXTree`（可带 `depth` 与 **`frameId`**）、`getRootAXNode`、`getAXNodeAndAncestors`、`getChildAXNodes`、`queryAXTree`（按 `accessibleName` / `role` 查，含被忽略节点）；事件：`loadComplete`、`nodesUpdated`。`AXNode` 带 `ignored` + `ignoredReasons`，枚举包含 `inertSubtree`、`ariaHiddenElement`、`ariaHiddenSubtree`、`notRendered`、`notVisible`、`emptyAlt`、`emptyText`、`labelContainer`、`labelFor`、`presentationalRole`、`activeModalDialog` 等——**这正是自动化定位「为什么读屏看不到这个元素」的最直接证据**。
**来源：** [devtools-protocol `domains/Accessibility.pdl`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Accessibility.pdl)
**证据类型：** 官方文档（一手协议定义） ｜ **置信度：** 高

### 7. 色觉缺陷与文本缩放的 CDP 能力（官方文档，高）

**结论：** `Emulation.setEmulatedVisionDeficiency`（**未标 experimental**）枚举：`none`、`blurredVision`、`reducedContrast`、`achromatopsia`、`deuteranopia`、`protanopia`、`tritanopia`——与 DevTools「Rendering → Emulate vision deficiencies」下拉一致（另有 Blurred vision / Reduced contrast 两项非色觉项）。另有 **`Emulation.setEmulatedOSTextScale`**（`scale`）与 `Emulation.setEmulatedMedia`（`media` + `MediaFeature[]`，可一次注入 `prefers-color-scheme` / `prefers-reduced-motion` / `forced-colors` / `prefers-contrast`）。
**来源：** [`domains/Emulation.pdl`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Emulation.pdl)、[Chrome DevTools — Apply other useful effects](https://developer.chrome.com/docs/devtools/rendering/apply-effects.md.txt)
**证据类型：** 官方文档 ｜ **置信度：** 高

### 8. axe-core 4.14 的规则状态（官方文档 + 一手源码，高）

**结论：**
- **4.14.0（2026-10-05）**：`target-size` 增加 `EN-301-549v4` 标签、同目标重叠链接被忽略；**`label-content-name-mismatch` 改为默认开启**，按词比较可见标签与名称、**支持 CJK 分词与全角归一化**、忽略括号内容；`aria-prohibited-attr` 改进；`scrollable-region-focusable` 对负 `tabindex` 内容改为「需复核」而非直接失败；`meta-viewport-scale`（4.14.1，2026-11-12）会对非法 `user-scalable` / `maximum-scale` 报违规。
- **`target-size` 规则定义**：`"enabled": false`、`impact: serious`、标签 `wcag22aa` / `wcag258` / `EN-301-549v4` / `EN-9.2.5.8`。
- **`label-content-name-mismatch` 规则定义**：`impact: serious`、标签 `cat.semantics` / `wcag21a` / `wcag253` / `EN-301-549` / `EN-9.2.5.3` / `RGAAv4` / `RGAA-6.1.5`、`actIds: ["2ee8b8"]`。
- Deque University 4.14 规则表：**带 `wcag22aa` 的只有 `target-size`**，且默认关闭；**没有** 2.4.11（焦点不被遮挡）与 2.5.7（拖拽替代）的自动规则。
**来源：** [axe-core CHANGELOG](https://raw.githubusercontent.com/dequelabs/axe-core/develop/CHANGELOG.md)、[`lib/rules/target-size.json`](https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/target-size.json)、[`lib/rules/label-content-name-mismatch.json`](https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/label-content-name-mismatch.json)、[Deque University — axe 4.14 规则表](https://dequeuniversity.com/rules/axe/4.14)
**证据类型：** 官方文档 + 一手源码 ｜ **置信度：** 高

**对照本项目（一手源码）：** `web/package.json` 已装 `@axe-core/playwright: ^4.14.1`；`web/tests/a11y.spec.ts` 的 `WCAG_TAGS = ['wcag2a','wcag2aa','wcag21a','wcag21aa']`，注释「axe-core ships `wcag22aa` only, and the 2.2 rules are off by default」——**前半句不准确**（`wcag22aa` 是标签，规则是 `target-size`），后半句正确。`BLOCKING_IMPACTS = ['critical','serious']`、`ACCEPTED_NON_BLOCKING = []`（任何 moderate/minor 都会让套件失败）、`DISABLED_RULES = []`（两条曾被关掉的规则已恢复）。
**证据类型：** 一手源码 ｜ **置信度：** 高

### 9. APCA 的现状与阈值（官方文档，高）——补 R10 未取到的数字

**结论：** `SAPC-APCA` 仓库 README 自述为 **「Beta Non-Com」许可**、APCA Readability Criterion 是 **draft / work in progress**，其 WCAG 3 相关白皮书被称为「a very early white-paper draft … included for historical reasons」。`APCA-W3` README 给出可用规则：查表面向「fluent readability」；**正文（body text）在表值低于 Lc 75 时要加 Lc 15**；sub-fluent 文本可降 Lc 15 但**不得低于 Lc 30**；non-fluent 文本（版权声明、禁用态、占位符）可降 Lc 25 但**不得低于 Lc 30**；字号 > 24px 且字重 ≥ 300 的字体对比上限为 **Lc 90**。
**来源：** [Myndex/SAPC-APCA README](https://raw.githubusercontent.com/Myndex/SAPC-APCA/master/README.md)、[Myndex/APCA-W3 README](https://raw.githubusercontent.com/Myndex/APCA-W3/master/README.md)
**证据类型：** 官方文档（作者仓库自述） ｜ **置信度：** 高（引文与数字）；**不适用**于合规判定（与 R10 结论一致）

### 10. 认知与情绪：COGA 的可执行条款（官方文档，高）

**结论：** W3C《Making Content Usable for People with Cognitive and Learning Disabilities》给出 8 个目标（理解控件、找到信息、清晰内容、避免并纠正错误、保持专注、减轻记忆负担、提供帮助、支持个性化），并明确它是 **WCAG 的补充、草案，不构成 WCAG 一致性要求**。可直接落地的条款：
- §4.6.2 建议**每屏主要选择不超过 5 项**，无关链接移入「更多」；
- §4.6.1 避免不必要的打断、移动内容、弹窗与背景噪声，并让用户能**暂停/关闭/限制/选择提醒的时机与形式**；提醒只在用户主动请求时设置；
- §4.5.9 尽量避免超时，允许边做边存、休息不丢数据；必须超时则提前告知时长与是否会丢数据；
- §4.5.10 每个操作都要有**快速且可辨认**的成功/失败反馈；
- §3.7.4「认知压力」：内容简单一致、减少错误、让用户感到安全可控；§4.5.11 用友好易懂的语言解释风险。
**来源：** [COGA — Making Content Usable](https://www.w3.org/TR/coga-usable/)
**证据类型：** 官方文档 ｜ **置信度：** 高

**对照本项目（推断）：** DESIGN §1.2 的首屏预算（书房 6 / 书页 4 / 专注 2 / 手账 5 / 锁态 3）已经**优于或等于** COGA 的「≤ 5 项主要选择」；真正缺的是 §4.6.1 的「提醒时机与形式可控」与 §4.5.9 的「不丢数据」——对应本项目的跳转回退条 15 秒、手账删除确认后无撤销（留存契约 §4 第 22 项已记为缺口）、以及 `#status` 的礼貌播报。

### 11. WebView2 缩放的宿主语义（官方文档，高）

**结论：** `ICoreWebView2Controller::ZoomFactor`：宿主设置的缩放**成为 WebView 的新默认值、跨导航生效，并可由 `Ctrl+0` 恢复**；用户缩放只作用于当前页、导航后重置；WebView 会**按站点记住上次缩放**；取值必须 > 0，超出内部支持范围会被归一化（归一化期间 `ZoomFactor` 暂时返回旧值，直到 `ZoomFactorChanged` 报告实际值）；通过属性改缩放通常不触发事件，归一化时才会触发。
**来源：** [ICoreWebView2Controller（Win32 参考）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller?view=webview2-1.0.3537.50)
**证据类型：** 官方文档 ｜ **置信度：** 高

**含义（推断）：** 1.4.4/1.4.10 的 200%/400% 验收必须在**真实 WebView2 宿主**里做，不能只在 Playwright 里 `deviceScaleFactor` 模拟；同时「按站点记住缩放」在本地 `blob:` / `file:` 内容上可能产生意外继承，需在验收里显式 `put_ZoomFactor(1.0)` 归零后再测。

### 12. 一手源码复核：与 R10 不一致或已变化的事实（高）

| R10 的说法 | 本轮源码复核结果 | 证据 |
|---|---|---|
| `#margin-markers` 的 `aria-label` 落在 `role=generic` 上（不可命名） | **已改**：`web/src/index.html` 现为 `role="group" aria-label="页边色标"`（group 可命名）；`applyLocale()` 同步中英文 | index.html、reader.ts |
| `.margin-mark` 是否有可访问名称「待核实」 | **已确认有**：`syncMarginMarkers()` 逐个 `createElement('button')` 并写 `title` + `aria-label` = `「琥珀暖黄」页边色标：<原文前 28 字>`，中英各一套 | reader.ts |
| `#fn-close` 28×28px，低于 DESIGN 的 32px | **已改**：`#fn-close` 现为 `min-inline-size:32px; min-block-size:32px`（触控 44） | reader.css |
| 项目没有 `@axe-core/playwright` | **已装**：`^4.14.1`，且已有 `web/tests/a11y.spec.ts` 双面门禁 | package.json、a11y.spec.ts |
| 进度条语义值滞后（BUG-05） | **已修**：`updateProgressBar()` 同一次调用里写 `value` / `aria-valuemin` / `aria-valuemax` / `aria-valuenow` / `aria-valuetext` / `#zen-pct`。但 `aria-valuetext` **只有百分比**（无章节名），且 `aria-valuenow` 保留两位小数（`40.37`）与视觉 `40%` 不同值 | reader.ts |
| 强制颜色下四色墨点「视觉上完全相同，只能靠 aria-label」 | **不成立**：`forced-color-adjust: none` 会**保留作者颜色**，四个 `.hl-dot::before` / `.margin-mark::before` 仍各用 `--hl-amber/sage/rose/prism`。真正的风险是**浅色主题墨色（`#9E5E16` 等）落在 Windows 高对比深色画布上**时对比不足 | reader.css |
| 工具条无 `focusgroup` 回退 | **已有回退**：`initToolbarRoving()` 在 `!supportsFocusgroup` 时装 roving tabindex + 方向键/Home/End 循环 | reader.ts |

**证据类型：** 一手源码 ｜ **置信度：** 高

### 13. 划线高亮本身对读屏与键盘不可见（一手源码，高）

**结论：** 已有划线通过 `rendition.annotations.highlight(cfi, {...}, onClick, 'glow-highlight', {fill, 'fill-opacity', 'mix-blend-mode', cursor:'pointer'})` 渲染——**可点击、有指针样式，但没有 role、没有可访问名称、不可聚焦**。等效替代是页边色标（可聚焦、有名称），因此 2.5.8 的 Equivalent 例外成立；但 4.1.2 / 2.1.1 意义上「正文里的墨痕」对 AT 完全隐形，读屏用户只能靠「已留下划线」的一次性播报（`announceLive`）与页边色标。
**来源：** `web/src/reader.ts::addHighlight()`、`syncMarginMarkers()`
**证据类型：** 一手源码 ｜ **置信度：** 高

### 14. 状态消息：实现与 DESIGN 的措辞冲突（一手源码，高）

**结论：** DESIGN §3.2 写「失败提供重试、返回和**读屏警报**」；实现里 `#status` 是 `role="status" aria-live="polite"`（**无 `aria-atomic`**），`reader.ts::failure()` 用 `setStatus(message,true)` 走同一元素，另有 `#live-feedback`（`.sr-only`，`role="status" aria-live="polite" aria-atomic="true"`）承载 `announceLive()`。→ 失败是**礼貌播报**而非警报；`#status` 未 `aria-atomic` 时长句可能被分段播报。另：翻页/进度变化**没有任何播报**（`announceLive` 只覆盖划线、摘录、注脚未收录、跳转与回退、定位脉冲）。
**来源：** `web/src/index.html`、`web/src/reader.ts`
**证据类型：** 一手源码 ｜ **置信度：** 高

### 15. 2.2.2 的真实敞口：环境光呼吸与电台舞台（一手源码 + 推断，中）

**结论：** `reader.css` 注释声明 `#ambient-light` 的漂移是「a finite breath … runs a bounded number of cycles … then the layer rests static」，由 `reader.ts` 的 `wakeAmbientBreath()` / `stopAmbientBreath()` / `ambientMotionAllowed()` 驱动，且在 `prefers-reduced-motion` / `data-reduced-motion` 下停止。**但 2.2.2 的判定只看「自动开始 + 持续 > 5 秒 + 与其它内容并行」**——只要「有限周期」的总时长超过 5 秒，就必须有用户可用的暂停/停止/隐藏机制（目前只有「减少动态」这一间接开关）。电台 WebGL2 舞台同理（留存契约要求静止态 0 FPS，但进入电台后的持续帧属于「与其它内容并行」）。
**来源：** `web/src/reader.css` 注释、`web/src/reader.ts`；2.2.2 原文见 [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
**证据类型：** 一手源码 + 推断 ｜ **置信度：** 中（`wakeAmbientBreath` 的周期数与总时长未读到，标待核实）

### 16. 跳转回退条 = 时间限制（一手源码 + 推断，中）

**结论：** `#jump-back` 出现后 `JUMP_BACK_MS`（契约记 15 秒）到期自动消失，提供「回到原处」「关闭」「Esc」「翻页」四条出路，但**没有「延长 / 关闭时限」的机制**。2.2.1（A）对「内容呈现的时间限制」要求关闭、调整或延长（除非 essential / 实时 / 20 小时以上）。可辩护的路径是「用户可随时重新触发同一功能」，但当前重新触发需要再走一次目录/搜索/书签跳转。
**来源：** `web/src/reader.ts::showJumpBack()`、`hideJumpBack()`；[WCAG 2.2 2.2.1](https://www.w3.org/TR/WCAG22/)
**证据类型：** 一手源码 + 推断 ｜ **置信度：** 中（是否构成「时间限制」存在解释空间，标为待裁决而非确定违规）

---

## 可直接落地的规格

### A. WCAG 2.2「阅读软件适用版」逐条清单（86 条）

等级来自 [WCAG 2.2 编辑版等级表](https://w3c.github.io/wcag/guidelines/22/)；「适用」与「风险/要点」为**推断**（阅读软件语境），需项目裁决。
图例：适用 = ●；部分 = ◐；不适用 = ○。

**1.1 文本替代**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 1.1.1 非文本内容 | A | ● | 图标按钮、封面图、EPUB 插图缺 `alt` | 图标按钮保留 `aria-label`；导入时统计缺 `alt` 插图并计数 |

**1.2 基于时间的媒体**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 1.2.1 纯音频（预录） | A | ◐ | 电台「夜话段落 / 主播语音」是音频-only | 提供台词文本（`RadioSaveLineToJournal` 已有文本线，需确认可导出全文） |
| 1.2.2 字幕（预录） | A | ○ | 无视频 | — |
| 1.2.3 音频描述或媒体替代 | A | ○ | 同上 | — |
| 1.2.4 字幕（直播） | AA | ○ | 无直播 | — |
| 1.2.5 音频描述 | AA | ○ | 同上 | — |
| 1.2.6–1.2.9（AAA） | AAA | ○ | — | — |

**1.3 可适应**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 1.3.1 信息与关系 | A | ● | **EPUB `epub:type` 未映射 role；内容文档未补 `lang`** | 按 §3 映射表注入；标题层级不跳级 |
| 1.3.2 有意义的顺序 | A | ● | 分页模式的列序由 epub.js 决定 | 断言 DOM 顺序 = 视觉阅读顺序 |
| 1.3.3 感官特征 | A | ● | DESIGN 用「上缘 / 下缘 / 左上角」等方位语 | 每处方位语同时给文字或图标线索 |
| 1.3.4 方向 | AA | ● | 桌面窗口可自由缩放；移动宿主不锁方向 | 断言任意宽高比下正文可读 |
| 1.3.5 识别输入目的 | AA | ● | OPDS 地址、联系邮箱、密钥输入 | `autocomplete="url|email|current-password"` |
| 1.3.6 识别目的 | AAA | ○ | — | — |

**1.4 可辨别**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 1.4.1 颜色使用 | A | ● | **四色墨痕仅靠颜色；形状反馈未实现** | 四色各加形状/字形（见 §B） |
| 1.4.2 音频控制 | A | ◐ | 声景由用户开启（低风险）；完读提示音、电台自动接续需核 | 任何自动播放音频 ≥ 3 秒提供停止或独立音量 |
| 1.4.3 对比度（最低） | AA | ● | 暖光滤镜 / 纸纹 / 环境光是合成层 | 按最终合成色验，不只验令牌 |
| 1.4.4 调整文本大小 | AA | ● | 宿主缩放语义（WebView2 跨导航保留） | 200% 下正文不裁字、不出现横向滚动 |
| 1.4.5 文本图像 | AA | ◐ | 票根 PNG 是「文本图像」 | PNG 导出同时给出等价文本（书名/摘录/日期） |
| 1.4.6 对比度（增强） | AAA | ● | 正文已 ≥ 7:1 | 保持；不引入 APCA 作为放行条件 |
| 1.4.7 低或无背景音频 | AAA | ● | TTS + 声景同时播放 | 「智能压低」即实现；量化压低幅度 |
| 1.4.8 视觉呈现 | AAA | ◐ | **`book_style` 开启时两端对齐 + 段间距归零**，与本条冲突 | 默认关闭即可；开启时在开关旁注明「体例优先于 AAA 1.4.8」 |
| 1.4.9 文本图像（无例外） | AAA | ○ | — | — |
| 1.4.10 重排 | AA | ● | 未验 320 CSS px；分页模式由 epub.js 定高 | 见 §C 的 320px / 512px / 1024×720 三档 |
| 1.4.11 非文本对比 | AA | ● | 焦点环、输入边界、色标、滑块 | 逐项 ≥ 3:1，含最终合成色 |
| 1.4.12 文本间距 | AA | ● | 正文样式全 `!important`；分页模式高度由布局器算 | 注入四参数后断言无裁切、无横向滚动 |
| 1.4.13 悬停或聚焦内容 | AA | ● | `#zen-bar` 悬停/聚焦出现；色标 hover 变宽 | 可移开、可关闭、不遮挡焦点 |

**2.1 键盘可达**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 2.1.1 键盘 | A | ● | **墨条不可达；键盘选文无起点；划线高亮不可聚焦** | 见 §B-1/§B-2 |
| 2.1.2 无键盘陷阱 | A | ● | WebView ↔ 原生之间的焦点往返 | `Esc` 栈；`NVDA+Control+Space` 等价路径 |
| 2.1.3 键盘（无例外） | AAA | ● | 拖拽类操作 | 全部提供键盘等价 |
| 2.1.4 字符键快捷键 | A | ◐ | 未见单字符键（需核实电台/正文） | 若有，必须可关闭/改键/仅聚焦时生效 |

**2.2 足够时间**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 2.2.1 时间可调 | A | ◐ | **跳转回退条 15 秒自动消失** | 提供「再留 15 秒」或「不自动消失」开关 |
| 2.2.2 暂停、停止、隐藏 | A | ● | **环境光呼吸、电台舞台** | 显式「停止动效」入口，与「减少动态」并列 |
| 2.2.3 无时间限制 | AAA | ◐ | 同 2.2.1 | — |
| 2.2.4 打断 | AAA | ● | 通知 / Toast | 用户可关；错误通道不可关 |
| 2.2.5 重新认证 | AAA | ◐ | 同步会话 | 不因超时丢草稿 |
| 2.2.6 超时 | AAA | ◐ | 长任务（导入、同步） | 超时前告知并保留输入 |

**2.3 癫痫与身体反应**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 2.3.1 三次闪烁或低于阈值 | A | ● | 电台舞台、转场、电台进入 | 1 秒内亮度翻转 ≤ 3 次；用 CDP 采样验证 |
| 2.3.2 三次闪烁 | AAA | ● | 同上 | 目标：无任何闪烁 |
| 2.3.3 交互触发的动画 | AAA | ● | 翻页 `page-settling`、定位脉冲 | 减动时全部静态（已实现脉冲静态分支） |

**2.4 可导航**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 2.4.1 绕过区块 | A | ● | 无「跳到正文」 | 提供跳到正文 / 跳到工具条 |
| 2.4.2 页面标题 | A | ● | 窗口标题与 iframe `title` | `syncFrameTitle()` 已做；窗口标题需含书名+章节 |
| 2.4.3 焦点顺序 | A | ● | 页边色标在 DOM 中位于 `<main>` 之后但视觉在右缘 | 焦点顺序与视觉一致或提供跳转 |
| 2.4.4 链接目的（上下文） | A | ● | EPUB 内链、目录条目 | 目录项名称含章节名 |
| 2.4.5 多种途径 | AA | ● | 搜索 / 目录 / 命令面板 / 书架 | 已满足，保持 |
| 2.4.6 标题与标签 | AA | ● | 抽屉与原生卡片标题 | 每个区域有可见标题且与可访问名称一致 |
| 2.4.7 焦点可见 | AA | ● | 2px accent 焦点环 | 保持；强制颜色用 `Highlight` |
| 2.4.8 位置 | AAA | ● | 章节名 + 单处进度 | 保持 |
| 2.4.9 链接目的（仅链接） | AAA | ◐ | 目录/搜索结果 | 结果行含章节上下文 |
| 2.4.10 章节标题 | AAA | ● | EPUB 标题层级由出版方决定 | 导入时检测跳级并提示 |
| 2.4.11 焦点不被遮挡（最低） | AA | ● | `#zen-bar`/`#zen-bottom-bar` z-index 60、`#jump-back` 58、页边色标 40 | Tab 全程断言焦点矩形与浮层交集 ≠ 全覆盖 |
| 2.4.12 焦点不被遮挡（增强） | AAA | ● | 同上 | 浮层与正文焦点区互斥 |
| 2.4.13 焦点外观 | AAA | ● | 2px + accent/paper ≥ 4.5:1 | 保持 |

**2.5 输入方式**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 2.5.1 指针手势 | A | ◐ | 缩放、选区拖选 | 单指针替代已由键盘/点按覆盖 |
| 2.5.2 指针取消 | A | ● | 「按钮释放时提交，移出取消」 | 已实现；确认框同样适用 |
| 2.5.3 名称含标签 | A | ● | **`#fn-close` / `#jump-back-close` 可见「×」** | 名称含可见字符或改为 `aria-hidden` 图标 + 文本 |
| 2.5.4 运动触发 | A | ○ | 无摇一摇 | — |
| 2.5.5 目标尺寸（增强） | AAA | ● | 触控 44px 已做 | 保持 |
| 2.5.6 并发输入 | AAA | ● | 键盘+指针同时可用 | 保持 |
| 2.5.7 拖拽动作 | AA | ● | **调频盘是否有点按定位待核实；正文拖选依赖键盘选文** | 调频盘点按定位；正文见 §B-2 |
| 2.5.8 目标尺寸（最低） | AA | ● | 现值均 ≥ 32px | 遍历断言 `w,h ≥ 24` |

**3.1 可读**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 3.1.1 页面语言 | A | ● | **内容文档未补 `lang`** | 导入读 `dc:language`，缺省回退宿主语言 |
| 3.1.2 局部语言 | AA | ● | 中英混排、外语引文 | 保留出版方 `lang`；不覆盖 |
| 3.1.3 生僻词 | AAA | ● | 112 词条离线词典即实现 | 保持；未收录时明确说明 |
| 3.1.4 缩写 | AAA | ◐ | 设置项缩写（OPDS、E2EE） | 首次出现给全称 |
| 3.1.5 阅读水平 | AAA | ◐ | 界面文案 | 短句、主动语态 |
| 3.1.6 发音 | AAA | ● | TTS 读音、词典拼音 | 保留 `fn-reading` |

**3.2 可预测**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 3.2.1 聚焦时 | A | ● | 聚焦 `#zen-bar` 会显示工具栏（不换上下文） | 保持 |
| 3.2.2 输入时 | A | ● | 开关/滑块不自动跳转 | 保持 |
| 3.2.3 一致导航 | AA | ● | 三页菜单结构 | 保持 |
| 3.2.4 一致标识 | AA | ● | 同名功能图标一致 | 保持 |
| 3.2.5 按请求变化 | AAA | ● | 减动时无自动转场 | 保持 |
| 3.2.6 一致帮助 | A | ● | `F1` / `Ctrl+/` / `Ctrl+K` 位置 | 四处同序同位 |

**3.3 输入辅助**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 3.3.1 错误识别 | A | ● | **失败用 `role=status`（礼貌）而非警报** | 失败改 `role="alert"`（或双通道） |
| 3.3.2 标签或说明 | A | ● | 设置项、OPDS、AI 配置 | 标签常在输入框上方 |
| 3.3.3 错误建议 | AA | ● | URL/密钥格式错误 | 给可执行建议 |
| 3.3.4 错误预防（法律/财务/数据） | AA | ● | 删除、清空、覆盖同步 | 确认 + 可撤销 |
| 3.3.5 帮助 | AAA | ◐ | 快捷键速查 | 上下文帮助 |
| 3.3.6 错误预防（全部） | AAA | ● | 手账删除后无撤销（契约 §4-22） | 5 秒内撤销 |
| 3.3.7 冗余输入 | A | ● | OPDS / AI / 主题包流程 | 同一 URL/密钥只输一次 |
| 3.3.8 无障碍认证（最低） | AA | ● | **手账私密锁、E2EE 口令、同步令牌（待核实）** | 支持粘贴与密码管理器；提供非记忆替代 |
| 3.3.9 无障碍认证（增强） | AAA | ● | 同上 | 目标档 |

**4.1 兼容**

| SC | 级 | 适用 | 当前风险 | 实现要点 |
|---|---|:--:|---|---|
| 4.1.2 名称、角色、值 | A | ● | **划线高亮无角色无名称**；`aria-valuetext` 缺章节 | 见 §B-3 |
| 4.1.3 状态消息 | AA | ● | `#status` 未 `aria-atomic`；翻页/进度无播报 | 见 §B-4 |

### B. 组件规格（可直接粘贴）

**B-1 选区墨条的键盘契约（修 P0）**

```ts
// web/src/reader.ts —— 在 syncSelectionFromDoc() 成功、openSelectionPill() 之后
function focusPillFromSelection() {
  const first = pill.querySelector<HTMLElement>('.hl-dot, .pill-action:not([hidden])');
  first?.focus();
}
// 1) 选区成立时：Alt+M（或 Shift+F10）把焦点送进墨条（onKey 里加一条，不 preventDefault 裸方向键）
// 2) 墨条内：roving tabindex 已由 initToolbarRoving / focusgroup 提供
// 3) Esc / 选色后：焦点回到选区起点 —— 给起点元素临时 tabindex=-1 并 focus()
function returnFocusToSelection() {
  const sel = activeSelectionDoc?.getSelection();
  const node = sel?.focusNode ?? sel?.anchorNode;
  const el = node?.nodeType === Node.ELEMENT_NODE ? node as HTMLElement : node?.parentElement;
  if (!el) return;
  if (!el.hasAttribute('tabindex')) { el.setAttribute('tabindex', '-1'); el.dataset.glowTempTab = '1'; }
  el.focus({ preventScroll: true });
  // 失焦后清理：el.addEventListener('blur', () => { el.removeAttribute('tabindex'); }, { once: true });
}
```

**B-2 键盘选文（修 P0）**

```ts
// 在 iframe 文档的 keydown 里（prepareContent 已绑定 doc.addEventListener('keydown', onKey)）
// 规则：只在 Alt+Shift+方向键 时接管；裸方向键一律放行给读屏/浏览器
function extendSelectionByWord(doc: Document, dir: 1 | -1, unit: 'word' | 'line') {
  const sel = doc.getSelection();
  if (!sel || !sel.rangeCount) return;
  const range = sel.getRangeAt(0);
  if (sel.isCollapsed) {                       // 没有插入点时：从当前视口首行起选
    const start = firstVisibleTextAnchor(doc); // 复用 firstVisibleTextAnchorInView 的思路
    if (!start) return;
    sel.setBaseAndExtent(start.node, start.offset, start.node, start.offset);
  }
  const probe = doc.createRange();
  // 逐词/逐行扩展：用 modify 不可用时退化为按字符步进
  (sel as any).modify?.('extend', dir > 0 ? 'forward' : 'backward', unit === 'word' ? 'word' : 'line');
  void probe;
}
```
验收：无指针介入，仅用 `Alt+Shift+→` 能在任意章节选中一句话；`#selection-pill` 出现；`Alt+M` 进墨条；选色后 `announceLive` 播报一次；焦点回到选区。

**B-3 划线高亮的可访问替代**

```ts
// syncMarginMarkers() 已有 aria-label；补一条：色标按颜色分组到 role="list"
marginMarkers.setAttribute('role', 'list');
btn.setAttribute('role', 'listitem');   // 或把 button 包在 <li> 里，保持 button 语义
// 高亮本体：不做 role（避免 over-announcement），但在 addHighlight() 成功后播报
announceLive(`${colorDisplayName(color)}划线：${text.slice(0, 24)}`);
```

**B-4 状态与错误双通道**

```html
<!-- 现状 -->
<div id="status" role="status" aria-live="polite">正在铺开这一页…</div>
<!-- 建议：拆成两条 -->
<div id="status" role="status" aria-live="polite" aria-atomic="true">正在铺开这一页…</div>
<div id="status-alert" role="alert" aria-atomic="true" hidden></div>
```
`setStatus(msg, true)` 时写入 `#status-alert` 并 `hidden=false`；成功路径只写 `#status`。进度播报：停止滚动 ≥ 500ms 后用 `#live-feedback` 播一次「第三章 · 约 40%」。

**B-5 四色墨痕的形状反馈（1.4.1 + 强制颜色 + 高级感）**

```css
/* 现状：四个 .hl-dot::before 同为圆形；四个 .margin-mark::before 同为 3×20px 竖条 */
.hl-dot[data-color="amber"]::before{border-radius:999px}                 /* 圆 */
.hl-dot[data-color="sage"]::before{border-radius:3px}                    /* 方 */
.hl-dot[data-color="rose"]::before{clip-path:polygon(50% 0,100% 100%,0 100%)} /* 三角 */
.hl-dot[data-color="prism"]::before{clip-path:polygon(50% 0,100% 50%,50% 100%,0 50%)} /* 菱形 */
.margin-mark[data-color="sage"]::before{block-size:14px}
.margin-mark[data-color="rose"]::before{inline-size:5px}
.margin-mark[data-color="prism"]::before{block-size:20px;inline-size:5px;border-radius:0}
/* 强制颜色：不要 forced-color-adjust:none 保留浅色主题墨色；改为跟随系统并靠形状区分 */
@media (forced-colors:active){
  .hl-dot::before,.margin-mark::before{forced-color-adjust:auto;background:Highlight;border:1px solid CanvasText}
}
```

**B-6 `prefers-contrast: more` 与 `prefers-reduced-transparency` 补齐**

```css
@media (prefers-contrast:more){
  #warm-filter,#paper-vignette,#ambient-light{display:none}
  .zen-btn,.pill-action,#fn-close,#jump-back-go,#jump-back-close,.hl-dot,.margin-mark{border:1px solid CanvasText}
}
@media (prefers-reduced-transparency:reduce){
  #paper-vignette,#ambient-light,#warm-filter{display:none}
  #zen-bar,#zen-bottom-bar,#selection-pill,#footnote-card,#jump-back{background:var(--paper);box-shadow:none}
}
```

**B-7 `epub:type` → role 注入（prepareContent 内）**

```ts
const EPUB_ROLE: Record<string, string> = {
  pagebreak:'doc-pagebreak', toc:'doc-toc', landmarks:'directory', footnote:'doc-footnote',
  noteref:'doc-noteref', biblioref:'doc-biblioref', glossref:'doc-glossref', backlink:'doc-backlink',
  glossary:'doc-glossary', chapter:'doc-chapter', part:'doc-part',
};
function applyEpubSemantics(doc: Document, bookLang?: string) {
  for (const el of doc.querySelectorAll('[epub\\:type]')) {
    const types = (el.getAttribute('epub:type') || '').split(/\s+/);
    for (const t of types) {
      const role = EPUB_ROLE[t];
      if (!role || el.hasAttribute('role')) continue;
      el.setAttribute('role', role);
      if (t === 'pagebreak' && !el.getAttribute('aria-label')) {
        const label = (el.textContent || el.getAttribute('title') || '').trim();
        if (label) el.setAttribute('aria-label', label);
      }
      if (['doc-chapter','doc-part','doc-glossary'].includes(role) && !el.getAttribute('aria-label') && !el.getAttribute('aria-labelledby')) {
        const h = el.querySelector('h1,h2,h3,h4,h5,h6');
        if (h?.id) el.setAttribute('aria-labelledby', h.id);
      }
    }
  }
  if (bookLang && !doc.documentElement.lang) doc.documentElement.lang = bookLang;
}
```
注意：`doc-endnote` 已弃用，不要映射；`bodymatter/frontmatter/backmatter/titlepage/cover` 不映射；不要覆盖 `body` 的角色。

### C. 无障碍验收清单 v2（每条可测）

| # | 验收项 | 方法 | 阈值 |
|---|---|---|---|
| 1 | axe 阻断项 | `npx playwright test web/tests/a11y.spec.ts` | critical/serious = 0；moderate/minor 必须在 `ACCEPTED_NON_BLOCKING` 有理由 |
| 2 | axe 覆盖 WCAG 2.2 | 同上，追加 `.options({rules:{'target-size':{enabled:true}}})` 与 `withTags([...,'wcag22aa'])` | `target-size` 违规 = 0 |
| 3 | 2.4.11 焦点不被遮挡 | Playwright：Tab 走完全部停靠点，取 `getBoundingClientRect()` 与 `#zen-bar`/`#zen-bottom-bar`/`#jump-back`/`#reading-progress` 求交 | 交集面积 < 焦点矩形面积（即未完全遮挡） |
| 4 | 2.5.8 目标尺寸 | 遍历可见可交互元素 | `w ≥ 24 && h ≥ 24`（桌面目标 ≥ 32） |
| 5 | 2.5.7 拖拽替代 | 只用单指针点击完成：换台、混音、划线 | 全部可完成 |
| 6 | 2.1.1 键盘全流程 | 纯键盘：打开书 → 选句 → 划线 → 注脚 → 回响 → 翻页 → 退出 | 每步可达且焦点可见 |
| 7 | 2.1.2 无陷阱 | 纯键盘进出 WebView 与每个抽屉/弹层 | `Esc` 逐层退出，焦点回到触发处 |
| 8 | 2.1.4 字符键 | 枚举全部绑定 | 单字符键可关闭/改键/仅聚焦生效 |
| 9 | 1.4.12 文本间距 | 注入 `line-height:1.5;letter-spacing:.12em;word-spacing:.16em;p{margin-bottom:2em}` | 无裁切、无横向滚动、进度仍可更新 |
| 10 | 1.4.10 重排 | WebView2 宿主 `put_ZoomFactor` 至 400%，窗口 1280 → 等效 320 CSS px | 无二维滚动 |
| 11 | 1.4.4 200% | 宿主 200% + 1024×720 最小窗 | 末项可达、正文不裁字 |
| 12 | 1.4.1 颜色 | CDP `Emulation.setEmulatedVisionDeficiency` 逐项截图 + 形状断言 | 四色在 achromatopsia 下仍可区分 |
| 13 | 1.4.11 非文本对比 | 对最终合成色算比值 | ≥ 3:1 |
| 14 | 强制颜色 | `Emulation.setEmulatedMedia({features:[{name:'forced-colors',value:'active'}]})` + Windows 高对比实机 | 文字可读、四色可区分 |
| 15 | 减少动态 | `prefers-reduced-motion: reduce` | 所有 `animationDuration`/`transitionDuration` = 0s |
| 16 | 减少透明 | `prefers-reduced-transparency: reduce` | 滤镜/纸纹/环境光隐藏 |
| 17 | 2.3.1 闪烁 | CDP screencast 采样 1 秒窗口亮度翻转 | ≤ 3 次/秒 |
| 18 | 2.2.2 暂停 | 环境光呼吸、电台舞台 | 有显式停止入口；周期总时长 > 5s 时必须可停 |
| 19 | 4.1.2 名称角色值 | CDP `Accessibility.getFullAXTree({frameId})` | 关键控件均有 name + role；无 `ignored` 的可交互节点 |
| 20 | 忽略原因诊断 | 读 `ignoredReasons` | 交互元素不得为 `inertSubtree` / `ariaHiddenElement` / `notVisible` |
| 21 | 4.1.3 状态消息 | 触发划线/摘录/跳转/失败 | 各播报一次；失败为 `alert` |
| 22 | 3.1.1 语言 | `document.documentElement.lang` + 每个 iframe 文档 | 均有非空 `lang` |
| 23 | 2.4.2 标题 | 窗口标题 + `syncFrameTitle` | 含书名与章节 |
| 24 | 3.3.8 认证 | 关闭「记忆」路径解锁手账 / 填 E2EE 口令 | 可粘贴、密码管理器可用 |
| 25 | 2.2.1 时间限制 | 触发跳转回退条 | 可延长或可关闭时限 |
| 26 | EPUB 语义 | 打开含 `epub:type` 的书，查 AX 树 | `doc-pagebreak` / `doc-toc` / `doc-footnote` 出现 |
| 27 | 读屏回归 | Guidepup + NVDA（`nvda.perform` / `lastSpokenPhrase`） | 进度、划线、跳转、失败各一次播报 |
| 28 | 原生 UIA | AxeWindowsCLI `--processName glow-reading.exe --alwayssavetestfile` | 阻断项 = 0 |

### D. 自动化命令（补 R10 未覆盖的部分）

```ts
// web/tests/a11y-cdp.spec.ts —— CDP 域用法（Playwright 自带 CDP session）
import { test, expect } from '@playwright/test';

test('AX tree has no ignored interactive node', async ({ page }) => {
  await page.goto('/index.html?session=ax');
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Accessibility.enable');
  const { nodes } = await cdp.send('Accessibility.getFullAXTree', { depth: -1 });
  const interactive = nodes.filter((n: any) =>
    ['button', 'link', 'textbox', 'slider', 'progressbar', 'toolbar', 'dialog'].includes(n.role?.value));
  const bad = interactive.filter((n: any) => n.ignored || !n.name?.value);
  expect(bad, JSON.stringify(bad.map((n: any) => ({ role: n.role?.value, why: n.ignoredReasons })), null, 2)).toEqual([]);
  await cdp.send('Accessibility.disable');
});

test('vision deficiency + text scale matrix', async ({ page }) => {
  const cdp = await page.context().newCDPSession(page);
  for (const type of ['achromatopsia', 'deuteranopia', 'protanopia', 'tritanopia', 'reducedContrast', 'blurredVision'] as const) {
    await cdp.send('Emulation.setEmulatedVisionDeficiency', { type });
    await page.screenshot({ path: `test-results/vision-${type}.png` });
  }
  await cdp.send('Emulation.setEmulatedVisionDeficiency', { type: 'none' });
  for (const scale of [1, 1.5, 2]) {
    await cdp.send('Emulation.setEmulatedOSTextScale', { scale });
    // 断言正文 font-size 实际变化且无横向滚动
  }
});
```

```bash
# 门禁（现状 + 建议增量）
cd web && npx playwright test tests/a11y.spec.ts --reporter=list
# 建议：把 wcag22aa 与 target-size 打开（见 §C-2），并把 axe 版本锁到 4.14.x 精确版本
```

```powershell
# 原生面（沿用 R10 的 AxeWindowsCLI），本轮补充：先归零 WebView2 缩放再扫
& "C:\Program Files (x86)\AxeWindowsCLI\<version>\AxeWindowsCLI.exe" `
  --processName glow-reading.exe --outputDirectory target\a11y `
  --delayInSeconds 5 --verbosity verbose --alwayssavetestfile
```

---

## 对微光阅读的建议

### P0（立刻做）

1. **墨条键盘可达**（`web/src/reader.ts::syncSelectionFromDoc` / `openSelectionPill` / `onKey`）：加 `Alt+M` 聚焦墨条、关闭后焦点回选区。§B-1。
2. **键盘选文起点**（`web/src/reader.ts::onKey` + iframe 文档）：加 `Alt+Shift+方向键` 选区扩展；**停止在分页模式 `preventDefault()` 裸方向键**（改为只在非读屏/非选区时翻页，或改用 `PageUp/PageDown` 之外的显式键）。§B-2。
3. **axe 门禁补 WCAG 2.2 + 复核 4.14 新规则**（`web/tests/a11y.spec.ts`）：加 `wcag22aa` 与 `target-size` 显式启用；实跑确认 `label-content-name-mismatch`（CJK 分词）对 `#fn-close` / `#jump-back-close` 的判定；把 axe 版本从 `^4.14.1` 改为精确锁定，避免 4.15 静默改变门禁。
4. **失败播报改警报**（`web/src/index.html` + `reader.ts::failure`/`setStatus`）：拆出 `role="alert"`，`#status` 补 `aria-atomic`。§B-4。
5. **EPUB 语义与语言注入**（`web/src/reader.ts::prepareContent`）：按 §B-7 映射 `epub:type` → role，并给内容文档补 `lang`（导入器读 `dc:language`）。

### P1（值得做）

6. **四色墨痕的形状反馈 + 强制颜色修正**（`web/src/reader.css`）：§B-5；同时把 `forced-color-adjust: none` 改为 `auto` + 形状区分。
7. **`prefers-contrast: more` / `prefers-reduced-transparency`**（`web/src/reader.css`）：§B-6。
8. **跳转回退条的时间限制**（`web/src/reader.ts::showJumpBack`）：加「再留 15 秒」或设置项「回退条不自动消失」。
9. **进度语义补章节名**（`web/src/reader.ts::updateProgressBar`）：`aria-valuetext` 写成「第三章 · 约 40%」；`aria-valuenow` 与视觉取整一致（不要 `40.37`）。
10. **环境光呼吸的显式停止入口**（`web/src/reader.ts` + 原生设置）：与「减少动态」并列，满足 2.2.2。
11. **划线高亮的可访问替代**（`web/src/reader.ts::addHighlight` / `syncMarginMarkers`）：播报含颜色名与片段；色标容器改 `role="list"`。§B-3。
12. **手账私密锁 / E2EE 口令按 3.3.8 审查**（`crates/desktop/src/app/mood_journal.rs`、`features.rs` 的同步卡）：确认可粘贴、密码管理器可用、有非记忆替代。

### P2（观察）

13. **文本图像等价物**：票根 PNG 导出同时给出文本（1.4.5）。
14. **1.4.8 与 `book_style` 的冲突**：在开关旁注明体例优先（AAA 条款，用户可选）。
15. **APCA 作为设计参考字段**：`DESIGN.md §2.2` 的 WCAG 读数保持唯一放行依据；APCA 的 Lc 只在设计评审里出现（依据见关键发现 9）。
16. **Orca / VoiceOver**：当前是 Windows 优先产品（Rust GPUI + WebView2），本轮未取到 Orca / VoiceOver 的官方正文；只有 macOS / Linux 宿主真正发布时再补。

---

## 与现有实现的差距（对照 DESIGN.md 与代码路径）

| # | 差距 | 依据 | 优先级 |
|---|---|---|---|
| 1 | 墨条在父文档、选区在 iframe，且打开时不移焦 → 键盘不可达 | `reader.ts::openSelectionPill`、`onKey`；DESIGN §1.2「用键盘能从任一页进入目标并原路返回」 | P0 |
| 2 | 键盘选文无起点；分页模式劫持裸方向键 | `reader.ts::onKey`；DESIGN §4.1 承诺键盘选文 | P0 |
| 3 | axe 门禁不含 2.2；4.14 新规则未复核 | `web/tests/a11y.spec.ts`、`package.json` | P0 |
| 4 | 失败是 `role=status` 而 DESIGN 要求「读屏警报」 | `index.html` `#status`；DESIGN §3.2 | P0 |
| 5 | 无 `epub:type` → role；内容文档无 `lang` 兜底 | `reader.ts::prepareContent` / `syncIframeCssVars` | P0 |
| 6 | 四色墨痕无形状反馈（DESIGN §2.2 明写「名称及形状反馈」） | `reader.css` `.hl-dot::before` / `.margin-mark::before` | P1 |
| 7 | 强制颜色下 `forced-color-adjust:none` 保留浅色主题墨色 | `reader.css` forced-colors 块 | P1 |
| 8 | `prefers-contrast: more` 只重置滚动条；无 `prefers-reduced-transparency` | `reader.css` | P1 |
| 9 | 回退条 15 秒无延长/关闭时限 | `reader.ts::showJumpBack` | P1 |
| 10 | `aria-valuetext` 只有百分比；`aria-valuenow` 两位小数 | `reader.ts::updateProgressBar`；DESIGN §3.2「语义进度提供可读值」 | P1 |
| 11 | 环境光呼吸无显式停止入口（2.2.2） | `reader.css` 注释、`reader.ts` `wakeAmbientBreath` | P1 |
| 12 | 划线高亮无角色/名称/焦点 | `reader.ts::addHighlight` | P1 |
| 13 | `#status` 未 `aria-atomic`；翻页/进度无播报 | `index.html`、`reader.ts` | P1 |
| 14 | 3.3.8 未审查（手账锁 / E2EE 口令） | DESIGN §5、留存契约 §4-27/30 | P1 |
| 15 | 未验 1.4.12 / 1.4.10（320px、400%） | 无相关测试 | P1 |
| 16 | 调频盘是否有点按定位（2.5.7）待核实 | `web/src/radio/ui.ts`（未读） | P2 |
| 17 | 无 CDP AX 树 / 色觉缺陷 / 文本缩放的自动化用例 | 无相关测试 | P2 |

---

## 矛盾与缺口

### 矛盾（记录，不静默解决）

1. **R10 vs 本轮（强制颜色）**：R10 称强制颜色下四色墨点「视觉上完全相同」；本轮读 `reader.css` 后认为 `forced-color-adjust: none` 会保留作者墨色，真正风险是浅色主题墨色落在深色系统画布上。→ 需实机（Windows 高对比）截图裁决。
2. **R10 vs 本轮（`#margin-markers` / `#fn-close` / axe 依赖）**：R10 记为缺陷或缺失的三项，源码显示已改/已装。→ 后续报告应以本轮为准。
3. **`label-content-name-mismatch` 对「×」的判定**：规则定义 `impact: serious` 且 4.14 默认开启；可见文字「×」是否被当作「标签」未在文档中说明。→ 必须实跑，不能推断。
4. **2.2.1 是否适用于回退条**：规范针对「内容呈现的时间限制」，回退条是「临时出口」；存在解释空间。→ 标为待裁决。
5. **`focusgroup` 与 roving 回退的关系**：`initToolbarRoving()` 在 `!supportsFocusgroup` 时接管；`supportsFocusgroup` 的实现未读到。→ 若判定有误会出现「两套焦点管理同时生效」或「都不生效」，需实机验证。

### 缺口（本轮未能核实）

1. `web/src/radio/ui.ts` 的调频盘是否支持点按定位（2.5.7）。
2. `wakeAmbientBreath()` 的周期数与总时长（决定 2.2.2 是否触发）。
3. `supportsFocusgroup` 的判定实现与目标 WebView2 运行时版本。
4. `announceLive()` 的具体实现（是否写 `#live-feedback`、是否去重）。
5. 原生 Rust 侧（`crates/desktop/**`）的 `aria_label` / `Role::` / `tab_stop` / `ElementId` 稳定性 / 手账锁实现（本轮未读）。
6. `prefers-reduced-transparency` 的浏览器支持矩阵（MDN 兼容性表未取到）。
7. Orca 与 VoiceOver 的官方正文（页面 404 或仅目录），相关读屏要点本轮未覆盖。
8.  dyslexia 友好排版的权威数值（BDA 风格指南页面 404；OpenDyslexic 相关研究未取到）→ 本轮不引用任何具体数值。
9. WCAG 3.0 的最新状态本轮未复核，沿用 R10 的记载。

---

## 来源清单

### 保留（关键）

- [WCAG 2.2 规范全文](https://www.w3.org/TR/WCAG22/) — 状态与日期、SC 原文（1.4.10/1.4.12/2.2.2/2.3.1/2.3.3/2.4.11/2.5.7/2.5.8/2.1.4/3.3.8/4.1.3）。
- [WCAG 2.2 编辑版（等级表）](https://w3c.github.io/wcag/guidelines/22/) — 86 条 SC 的等级。
- [EPUB Type to ARIA Role Authoring Guide 1.1](https://www.w3.org/TR/epub-aria-authoring/) — 映射表、`doc-endnote` 弃用、`cover` 无角色、单一 DPUB 角色规则。
- [NVDA User Guide（2026.3.3）](https://www.nvaccess.org/files/nvda/documentation/userGuide.html) — 浏览/焦点模式、frame 与嵌入对象、原生选区模式（Chromium 134+、`NVDA+Shift+F10`、默认关闭）。
- [APG — Developing a Keyboard Interface](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/) — roving tabindex 规则、快捷键冲突规避清单。
- [devtools-protocol `Accessibility.pdl`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Accessibility.pdl) — 命令、AXNode、`ignoredReasons`。
- [devtools-protocol `Emulation.pdl`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Emulation.pdl) — `setEmulatedVisionDeficiency`、`setEmulatedOSTextScale`、`setEmulatedMedia`。
- [Chrome DevTools — Apply other useful effects](https://developer.chrome.com/docs/devtools/rendering/apply-effects.md.txt) — 视觉缺陷模拟的 UI 入口与选项。
- [axe-core CHANGELOG](https://raw.githubusercontent.com/dequelabs/axe-core/develop/CHANGELOG.md) — 4.14.0/4.14.1/4.13.0 的规则变化与日期。
- [axe-core `target-size.json`](https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/target-size.json)、[`label-content-name-mismatch.json`](https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/label-content-name-mismatch.json) — `enabled`、标签、impact。
- [Deque University — axe 4.14 规则表](https://dequeuniversity.com/rules/axe/4.14) — `wcag22aa` 只有 `target-size` 且默认关闭；无 2.4.11 / 2.5.7 自动规则。
- [COGA — Making Content Usable](https://www.w3.org/TR/coga-usable/) — 8 目标、§4.6.1/§4.6.2/§4.5.9/§4.5.10/§3.7.4。
- [Myndex/SAPC-APCA README](https://raw.githubusercontent.com/Myndex/SAPC-APCA/master/README.md)、[Myndex/APCA-W3 README](https://raw.githubusercontent.com/Myndex/APCA-W3/master/README.md) — 状态（Beta / draft）与 Lc 规则。
- [ICoreWebView2Controller（Win32 参考）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller?view=webview2-1.0.3537.50) — ZoomFactor 语义。
- 本仓库一手源码：`web/src/index.html`、`web/src/reader.css`、`web/src/reader.ts`、`web/package.json`、`web/tests/a11y.spec.ts`、`DESIGN.md`（§1.2/§2.2/§2.3/§2.4/§3.2）、`docs/UI_TRIAGE_CONTRACT.md`（§6 N-01/N-04/N-05/N-06）。

### 拒绝 / 降权

- 各类「WCAG 2.2 检查表」聚合站（getwcag、equalweb 等）— 二手转述，数值以 W3C 原文为准。
- `dequeuniversity.com/rules/axe/4.11`（R10 引用）— 本轮改用 4.14 页，与项目锁定版本一致。
- `myndex.com/APCA/` — 本轮 fetch 失败，改用其 GitHub README（同一作者）。
- BDA 风格指南与 OpenDyslexic 相关页面 — 404 / 未取到，本轮不引用。
- Orca / VoiceOver 官方页面 — 未取到正文，标为缺口。

---

## 附：本轮对旧报告的更正清单

1. `docs/research/round2/R10-accessibility-2026.md` §13 缺口 1（`#margin-markers` generic 角色）→ 已改为 `role="group"`。
2. R10 §13 缺口 3（`#fn-close` 28px）→ 已改为 32px。
3. R10 §9/§H-1（缺 `@axe-core/playwright`）→ 已安装并已有 `web/tests/a11y.spec.ts` 门禁。
4. R10 §13 缺口 2（强制颜色下四色不可区分）→ 结论需修正（`forced-color-adjust:none` 保留作者色）。
5. R10 §13 缺口 7（`focusgroup` 无回退）→ 已有 roving tabindex 回退。
6. R10 §B（进度语义）→ 已实现同帧写入，但 `aria-valuetext` 缺章节名、`aria-valuenow` 精度与视觉不一致。
7. R10 §3（`epub:type` → role）→ 本轮确认仍未实现，并补充官方映射表细节与 `doc-endnote` 弃用。
