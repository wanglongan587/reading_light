# 阅读软件可访问性与认知友好验收基线（WCAG 2.2 / EN 301 549 / Apple / Windows）

> 语境：`reading_light`（GPUI 桌面阅读器）。本文区分三类信息：**【直接证据】**＝来源原文明确陈述；**【来源解读】**＝我对原文的转述；**【推断】**＝无直接来源、由我基于前两者推导，需自行验证。

## 一、标准基线与版本（先对齐版本，否则测试无意义）

| 标准 | 当前应采用的版本 | 关键点 |
|---|---|---|
| WCAG 2.2 | W3C Recommendation，TR 页面版本日期 **2024-12-12** | AA 是事实上的采购/合规基线；2.2 新增 2.4.11 焦点不被遮挡、2.5.8 目标尺寸、3.2.6 一致性帮助、3.3.7 冗余输入 |
| EN 301 549 | **V4.1.1（2026-09）**，2026-08-24 采纳为协调标准 | 前言明确第 9/10/11 章「已全部对齐 WCAG 2.2」；规范性引用为 W3C REC (12 Dec 2024) / ISO/IEC 40500:2025。**第 11 章 = 非 Web 软件**，即桌面阅读器的主战场 |
| EN 301 549 §11.7 | User preferences | 软件 UI 应遵循平台用户偏好（度量单位、颜色、对比度、字体、字号、焦点光标），除非用户覆盖。**这是 WCAG 完全不覆盖的一条** 【直接证据】 |
| Apple HIG | Accessibility（2025-03 大改版后） | 文本可放大 **≥200%**；macOS 正文默认 13pt / 最小 10pt；控件默认 28×28pt、最小 20×20pt；对比度 ≤17pt 用 4.5:1，18pt 或粗体用 3:1；必须响应 Reduce Motion / Increase Contrast / Dim Flashing Lights |
| Microsoft | Windows 应用无障碍检查表 + 无障碍测试指南 | 明确要求「自动化优先」：把 a11y 检查做成 CI 门禁，人工只补需要判断的场景；用 Accessibility Insights for Windows（Live Inspect / FastPass）+ Narrator 验证 UIA 树 |

**重要细节**：EN 301 549 §11.5.2 要求软件通过平台 accessibility service 与 AT 互通（Windows 上即 UIA）。GPUI 通过 AccessKit 提供 macOS / Windows UIA / Linux AT-SPI 三个适配器 【直接证据，GPUI 官方 docs】。

## 二、量化阈值速查

| 维度 | 阈值 | 条款 |
|---|---|---|
| 正文对比度 | **4.5:1**（AAA 7:1） | 1.4.3 / 1.4.6 |
| 大文本（≥18pt，或 ≥14pt 粗体） | **3:1** | 1.4.3 |
| 非文本对比（图标、边框、**焦点环**、选中/激活态） | **3:1** | 1.4.11 |
| 文本放大 | **200%** 不丢内容/功能 | 1.4.4 |
| 回流 | 320 CSS px 宽（≈1280 宽 400% 缩放）不需二维滚动 | 1.4.10 |
| 文本间距 | 行高 ≥1.5×、段距 ≥2×、字距 ≥0.12×、词距 ≥0.16× 时布局不破 | 1.4.12 |
| 指针目标 | **24×24 CSS px**（AA）；44×44（AAA）。Apple macOS 最小 20×20pt、默认 28×28pt | 2.5.8 / 2.5.5 / HIG |
| 焦点 | 可见（2.4.7）、不被作者内容完全遮挡（2.4.11 AA，2.2 新增）、AAA 要求完整不遮挡且指示器面积/对比达标（2.4.13） | — |
| 颜色 | 不得单独依赖颜色传达信息/状态/区分（1.4.1） | — |
| 动画 | 自动播放 >5s 可暂停/停止/隐藏（2.2.2 A）；交互触发动画可关闭（2.3.3 AAA） | — |

## 三、阅读类 App 的四个专项

**1）分页 ARIA 与进度语义。** EPUB Accessibility 1.1 §3.4.1 明确规定：阅读系统的默认分页**随视口尺寸与用户字号变化**，因此必须提供 page-list 导航与分页锚点，让非视觉读者能与纸质页码对齐 【直接证据】。由此推导【推断】：进度播报的正确语义单元是「章节名 + 百分比/剩余时间 + 静态页码（若出版物有）」，而非渲染页序号。页码控件是**导航**而非 widget（无 `role="pagination"`）：容器用 `<nav aria-label="分页">`，当前页用 `aria-current="page"`，不只是变色 【来源解读】。

**2）读屏进度播报。** 翻页/滚动后应有一次 `aria-live="polite"` 的状态更新，**必须去抖**（停止滚动 ≥500ms 才播报）；持续朗读时不要每帧更新 live region，否则会把正文朗读冲掉 【推断，但方向确定】。焦点管理：翻页后把焦点移到新页起始标题（`tabindex="-1"`），而不是丢失到 body 重读全文。

**3）阅读障碍与认知友好。** British Dyslexia Association《Dyslexia Style Guide 2023》给出可直接落地的数值：正文 **16–19px 无衬线**、行距 1.5、**每行 60–70 字符**、**左对齐、禁止两端对齐**、避免多栏、米白而非纯白底背景 【直接证据】。WCAG 1.4.8(AAA) 给的上限是 ≤80 字符。W3C《Making Content Usable for People with Cognitive and Learning Disabilities》(COGA) 补充 WCAG 之外的模式：一致且熟悉的图标、避免按时消失的 UI、一次一个交互 【直接证据】。

**4）多语言/长文本溢出。** 必须准备的样本：德语/俄语（显著更长）、阿拉伯语/希伯来语（RTL 镜像）、日语（无空格断行）、泰语（无词边界）。测试组合是「最大字号 × 最长书名 × 最长译文 × 最窄窗口」。要覆盖 `hyphens`/`overflow-wrap`/`line-clamp` 的降级路径：宁可换行增高，不可 clip。

## 四、自动化清单

**先说清边界**：Playwright 是浏览器自动化，只能覆盖 GPUI 应用的 **Web 渲染面**（内嵌 WebView、EPUB XHTML 渲染文档、设置/帮助页）。原生 GPUI 面板的焦点与无障碍树，Playwright 无法触及 —— 必须用 GPUI 自带测试能力 + 平台 UIA/AT-SPI 工具 【推断，基于两者能力边界】。

### A. Playwright（Web 面，CI 必跑）

1. `@axe-core/playwright`，`withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa','wcag22aa'])`；用 `violationFingerprints()`（只保留 `rule.id` + `node.target`）做 snapshot，**不要**快照整个 `violations` 数组（Playwright 官方明确警告其脆弱）。
2. 每种主题/字号档位跑一遍：`for (const scheme of ['light','dark']) { await page.emulateMedia({ colorScheme: scheme }) ... }`。
3. reduced motion：`emulateMedia({ reducedMotion: 'reduce' })`，断言所有翻页动画元素 `animation-duration`/`transition-duration` 为 0 或 ≤1ms。
4. 强制颜色/高对比：`emulateMedia({ forcedColors: 'active' })` + 截图回归，断言文字仍可读、边框不消失。
5. 回流：`setViewportSize({width:320,height:256})`，断言 `document.documentElement.scrollWidth <= clientWidth + 1`。
6. 文本间距：向 `<html>` 注入 1.4.12 的四个属性，重跑第 5 条断言 + 「无元素 `scrollHeight > clientHeight` 且 `overflow:hidden`」（= 被裁切）。
7. 触控目标：遍历候选元素 `getBoundingClientRect()`，断言 `w>=24 && h>=24`（或满足 24px 圆不相交的间距例外）。
8. 焦点顺序：循环 `Tab` 直到回到起点，记录 `document.activeElement` 序列，断言与 DOM/视觉顺序一致、无死循环、焦点环 `outline-width>0` 或 `box-shadow` 变化。
9. 读屏语义快照：CDP `Accessibility.getFullAXTree`，断言关键节点 `role`/`name`/`aria-current`/`aria-valuenow`，做 fingerprint diff。
10. 对比度：axe 的 `color-contrast` 规则覆盖不到伪元素与渐变背景 —— 补一个自定义脚本对每个文本节点采样实际渲染色 【推断，工程经验】。

### B. GPUI 原生面

1. `#[gpui::test]` + `TestApp` / `VisualTestContext` + `simulate_keystrokes("tab tab enter")`，断言 focus handle 序列 = 预期 tab 序。所有可交互元素显式 `.tab_stop(true)`。
2. **AccessKit 树稳定性测试**：GPUI 文档明确「若 ID 随标签或数值变化，AT 看到的是删除 + 新增，而不是更新」。因此对翻页、进度更新、字号切换写测试，断言元素 ID 前后不变 【直接证据 + 由此推出的测试项】。
3. 每个控件断言 `.role()` / `.aria_label()` / `.aria_toggled()` / `.aria_numeric_value()` 齐全。GPUI 文档原话：「role 不会替你添加键盘行为或管理焦点」——这两件事必须单独测。
4. 平台 AT 冒烟：Windows → Accessibility Insights for Windows（Live Inspect）、UIA Verify、AccChecker；macOS → Accessibility Inspector + VoiceOver；Linux → Orca + Accerciser。Microsoft 建议把「自动化检查」当 PR 门禁、把「读屏验证」排进迭代。

## 五、人工验收清单（每版必做，约 90 分钟）

- [ ] 只用键盘完成：开书 → 翻 3 页 → 跳章 → 调字号 → 调行距 → 加书签 → 搜索 → 返回目录。全程无鼠标。
- [ ] 关掉显示器，只用 VoiceOver / Narrator / NVDA 完成「读到第 3 章第 2 节」，并确认能听出当前位置与剩余进度。
- [ ] 字号拉到最大档 × 最长书名 × 德语/阿拉伯语样本：无截断、无重叠、无横向滚动、工具栏不遮正文。
- [ ] 系统级 200% DPI + 400% 文本缩放。
- [ ] 高对比度主题 / Increase Contrast / forced-colors 下逐屏检查。
- [ ] Reduce Motion 开启后翻页无位移/缩放动画（应为淡入）。
- [ ] 三色弱模拟（protan/deutan/tritan）下检查：高亮、批注、生词标记、进度条、链接。
- [ ] 焦点环在所有浮动层（目录抽屉、搜索浮层）之上不被遮挡。
- [ ] 翻页/滚动时读屏播报不刷屏、不打断正文朗读；停止滚动后有一次完整播报。
- [ ] 至少 3 名真实用户测试（1 名读屏用户、1 名低视力、1 名阅读障碍）。

## 六、阅读类 App 最容易犯的 10 个错误

1. **正文对比度不足**。WebAIM Million 2026（100 万首页实测）显示 **83.9% 的页面存在低对比度文本，连续 7 年位列第一**；出版/阅读类偏爱的「浅灰正文 + 米色底」正是重灾区 【直接证据】。
2. **翻页按钮是 `‹ ›` 图标且无无障碍名称**，或干脆是 `div`，键盘不可达。WebAIM 同期数据：46.3% 页面有「空链接」、30.6% 有「空按钮」。
3. **当前页只靠颜色/加粗表示**，缺 `aria-current="page"`，读屏用户不知道「我在第几页」。
4. **翻页后焦点丢到 body**，读屏从文档开头重读；或反过来，整章正文放进 live region 导致全文重播。
5. **进度播报两极化**：要么完全不播报，要么每个滚动帧都播报，把正文朗读冲断。
6. **`outline: none` 去掉焦点环**，或焦点环被 sticky 工具栏/浮动目录完全遮挡（直接命中 2.4.7 与 2.2 新增的 2.4.11）。
7. **正文字号/行高写死为 px 并 `!important`**，系统字号、浏览器最小字号、1.4.12 文本间距一改就破版；Apple 要求支持 ≥200% 放大，macOS 最小正文 10pt。
8. **分页/双栏用绝对定位 + 固定高度**，长译文或 CJK 长段溢出被 `overflow:hidden` 静默裁掉 —— 内容直接丢失，属 1.4.4/1.4.10 失败。
9. **只靠颜色区分链接、高亮、批注、生词**（1.4.1）。色弱用户看到的是一片同色块。
10. **以为加了 `role` 就完事**。GPUI 官方文档直说 role 不提供键盘行为与焦点管理；WebAIM 数据也显示「有 ARIA 的页面平均多 17 个可检测障碍」。ARIA 是补丁，不是功能。

## 七、矛盾与未验证项

- **矛盾**：EN 301 549 §11.7 要求软件遵循平台字号/对比度偏好；Apple HIG 同时说 **macOS 不支持 Dynamic Type**（HIG Typography › macOS 明确写 "macOS doesn't support Dynamic Type"）。→ 结论：macOS 上必须**自建字号设置并 ≥200%**，不能指望系统级动态字号 【直接证据 + 推断】。
- **未验证**：WCAG 2.2 在 axe-core 中的 `wcag22aa` 规则覆盖并不完整（2.4.11、2.5.8 基本无法自动判定）；「自动化只能发现约 30% 问题」这类比例我**未能取得一手来源**，仅能确认 W3C/Playwright/Microsoft 三方一致声明「自动化无法证明合规，必须人工评估」。请勿在报告中引用具体百分比。
- **未验证**：GPUI AccessKit 在 Windows 上对长文档虚拟化列表（十万级段落）的表现。有公开 issue 记录 GPUI 早期版本 Windows 读屏完全不可用（issue #85），以及 NVDA 交互的若干缺口（discussion #325）—— 建议在目标 GPUI 版本上先做一次 30 分钟冒烟再排期。

## 八、来源

- [WCAG 2.2 (W3C Recommendation)](https://www.w3.org/TR/WCAG22/) — 条款原文与阈值。
- [How to Meet WCAG 2.2 Quickref](https://www.w3.org/WAI/WCAG22/quickref/) — 逐条技术/失败案例索引。
- [Understanding SC 2.4.11 Focus Not Obscured](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html) — 浮动层遮挡焦点判定。
- [Understanding SC 1.4.12 Text Spacing](https://www.w3.org/WAI/WCAG22/Understanding/text-spacing.html) — 四个注入值。
- [Understanding SC 1.4.10 Reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow) — 320/256 px 口径。
- [EN 301 549 V4.1.1 (2026-09) 全文 PDF](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf) — 版本、WCAG 2.2 对齐、第 11 章结构、§11.7。
- [EN 301 549 §11 Software（加拿大无障碍标准署转载）](https://accessible.canada.ca/standards-and-technical-guides/standards-and-technical-guides-database/can-asc-en-301-5492024-accessibility-requirements-ict-products-and-services-en-301-5492021-idt/11-software) — §11.7 条文可读版。
- [Apple HIG — Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility) — 200% 放大、字号表、控件尺寸表、对比度表、Reduce Motion。
- [Microsoft — Accessibility testing (Windows apps)](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing) — 自动化门禁 + Narrator + UIA 检查流程。
- [Microsoft — Accessibility checklist (Windows apps)](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-checklist) — 设计/实现/测试三阶段清单。
- [Playwright — Accessibility testing](https://playwright.dev/docs/accessibility-testing) — axe 集成、fingerprint 快照写法、官方「自动化不足」免责声明。
- [GPUI Docs — Accessibility](https://github.com/zed-industries/gpui/blob/main/docs/src/app/accessibility.md) — AccessKit、稳定 ElementId、role 不提供键盘行为、三平台适配器。
- [GPUI Docs — Testing](https://gpui.rs/docs/concepts/testing/) — `#[gpui::test]` / `TestApp` / `VisualTestContext`。
- [GPUI issue #85 — Windows 读屏完全缺失](https://github.com/zed-industries/gpui/issues/85) — 历史风险，用于设定冒烟优先级。
- [W3C EPUB Accessibility 1.1](https://www.w3.org/TR/epub-a11y-11/) — §3.4.1 分页导航为必需项、分页随视口/字号变化。
- [W3C COGA — Making Content Usable](https://www.w3.org/TR/coga-usable/design_guide.html) — WCAG 之外的认知友好模式。
- [British Dyslexia Association — Dyslexia Style Guide 2023](https://cdn.bdadyslexia.org.uk/uploads/documents/Advice/style-guide/BDA-Style-Guide-2023.pdf) — 60–70 字符、1.5 行距、左对齐、16–19px。
- [WebAIM Million 2026](https://webaim.org/projects/million/) — 83.9% 低对比度、46.3% 空链接、ARIA 与错误正相关。
- [ARIA — Live regions (MDN)](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Guides/Live_regions) — polite/assertive 语义。
- *已降权*：accessibility.build / ngbracket / builderify 等 — 分页与 EN 301 549 解释来自第三方站点，仅作交叉印证，正文结论均已回到 W3C/ETSI 原文。
- *已降权*：SaglitzDesign、GitHub skills 仓库 — Apple 数值均已从 developer.apple.com 原文取得，第三方复述未采用。
