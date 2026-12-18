# R06 · 阅读器工程：epub.js / WebView / 桌面混合架构的坑与最佳实践（2026 增量）

> 相对 `docs/research/04-reader-engineering.md`（2026-12-17）的增量：本轮只保留 **2026 年新出现或新闭合** 的证据（Chromium/WebView2 行为变化、epub.js 上游状态与两个 2026 分支、Custom Highlight API 的 Baseline 化、GPUI 独立仓库与 gpui-webview 平台限制、WebView2 IME 缺陷）。凡与 04 报告重复的结论（CFI 不能做唯一身份、Readium Locator、竖排/RTL 是独立渲染路径）不再展开。
> 检索时间：2026-12（本机）。自动化 `source_check` 因搜索配额（Exa 429）未返回证据，**所有关键结论均已直接抓取原始页面核对**（GitHub issue/PR、Chromium blink-dev 公告、Microsoft Learn、MDN、Chromium 源码）。

## 摘要（可执行结论）

1. **epub.js 上游已实质停更，2026 年出现两个可用分支；建议"不换引擎、按条移植补丁"。** 上游 `#1406 Is this project abandoned?`（2025-01 提，2026-02 仍有更新）仍 open，Jellyfin 在 2026-07-30 公开讨论"epub.js is abandoned"。两个分支：`intity/epub-js`（架构重写、**破坏 API 兼容**）与 `likecoin/epub.ts`（`@likecoin/epub-ts`，TypeScript 重写、**同名 API**、BSD-2、单一运行时依赖 jszip）。后者 CHANGELOG 里有 6 条与本项目症状（分页空白、重开丢划线、主题切换不生效、中文段内定位、晚到字体重排、内存泄漏）**一一对应**的修复，可作为补丁来源逐条移植到锁定的 `epubjs 0.3.93`。
2. **2026 年新增一个会"整章不显示"的 WebView2/Chromium 破坏性变更，必须现在就加防护。** Chromium 用 Rust XML 解析器替换 libxml2（blink-dev 公告，桌面/WebView 里程碑 **151**），它拒绝 `<!DOCTYPE html[]>`（根名与内部子集之间缺空格，XML 规范允许）。epub.js 的 `parse()` 用 `DOMParser` 以 `application/xhtml+xml` 解析每一章，因此整章变成 Chromium 解析错误页。上游 issue `#1420`（2026-11-10）+ PR `#1421`（**仍 open**）给出一行修复。**待核实**：本机 WebView2 Runtime 版本是否已 ≥151。
3. **位置恢复要加两条 2026 证据支撑的硬规则。** ① 浏览器 **CSS Scroll Anchoring** 会与 epub.js 的章节注入打架，表现为"向上快速滚动被弹回"（`#1416`，2026-02，附可用 workaround），必须在 `.epub-container` 与每个章节文档上设 `overflow-anchor: none`；② `epubjs 0.3.93` 的 `Mapping.splitTextNodeIntoRanges` 只按空格切分，**中文段落会整段塌成一个 range**，页首 CFI 回落到段首 `:0`（epub.ts 0.6.5 修复）——这对中文书的进度/听书锚点是实质错误。
4. **划线层可以从 SVG overlay 迁到 CSS Custom Highlight API（已 Baseline：Chrome/Edge 105+、Firefox 149、Safari 17.2，caniuse 全球覆盖 94.99%）。** 它用活动 `Range` 绘制，**重排后不需要重算几何**；但只支持 `color / background-color / text-decoration / text-shadow / -webkit-text-stroke-*`，**不进无障碍树**，且 `CSS.highlights` 注册表是**每个 document 一份**（必须逐章节 iframe 注入 `::highlight()` 样式并注册）。因此"墨痕"只能是半透明底色 + 可选波浪下划线，页边色标与命中区仍需独立元素。
5. **Windows 上 GPUI 浮层不能盖住 WebView，IME 有三类 2026 未修缺陷——这两条应写进架构约束与回归用例。** `gpui-webview` 官方文档：Windows 上"GPUI overlay cannot reliably appear on top of it"，示例还需 `GPUI_DISABLE_DIRECT_COMPOSITION=true`（示例特定）；WebView2 侧：宿主窗口 resize 后 IME 组合窗跑到屏幕 (0,0)（WebView2Feedback `#5675`，Runtime 151.0.4129.86）、同进程多窗口切换丢 IME 定位（wry `#1908`，修复 PR `#1924` 仍 open）、首次聚焦"已有文本"的输入框导致 TSF 冻结（tauri `#15436`，无修复）。→ 阅读面内所有浮层（微墨条、释义签）必须留在 WebView 内；原生抽屉与 WebView 分配互不相交矩形（与 `DESIGN.md §1.1` 一致）；把"resize 后中文输入""切窗口后中文输入"加入实机回归。

## 关键发现

### 1. epub.js 上游状态与 2026 分支

1. **结论：上游处于"事实停更"，2026 年仍只有零星 issue、无维护者回应。** 仓库 issue 列表按创建时间倒序：2026 年新增 `#1415`（跨段下划线位置错，2026-01-23）、`#1416`（scrolled-doc 向上滚动回弹，2026-02-09）、`#1419`（每次事件重排/resize，2026-07-02）、`#1420`（DOCTYPE 解析失败，2026-11-10），评论区均无维护者回复；`#1406 Is this project abandoned?`（2025-01-24 创建）到 2026-02-15 仍有更新但仍 open。**来源**：[issue 列表](https://github.com/futurepress/epub.js/issues?q=is%3Aissue+sort%3Acreated-desc)、[#1406](https://github.com/futurepress/epub.js/issues/1406)、[Jellyfin 讨论 #8278（2026-07-30）](https://github.com/jellyfin/jellyfin-web/discussions/8278)。**证据类型**：一手源码仓库 issue + 社区反馈。**置信度**：高。

2. **结论：两个 2026 分支路线不同，只有 `likecoin/epub.ts` 是"同名 API + 持续修复"，`intity/epub-js` 明确破坏兼容。** intity 自述"发现 futurepress 版本在动态布局重建上的架构问题，因此**大幅重构并破坏 API 向后兼容**"；likecoin/epub.ts 自述是 epubjs v0.3.93 的完整 TypeScript 重写，"same API, zero migration cost"，BSD-2-Clause，970+ 测试、单一运行时依赖 jszip，并提供 UMD 构建（WebView 友好）。**来源**：[intity/epub-js README](https://github.com/intity/epub-js)、[likecoin/epub.ts README](https://github.com/likecoin/epub.ts)、[npm @likecoin/epub-ts](https://www.npmjs.com/package/@likecoin/epub-ts)、[npm @likecoin/epub-js](https://www.npmjs.com/package/@likecoin/epub-js)。**证据类型**：一手源码/README。**置信度**：高（分支定位）；中（"零迁移成本"为作者自述，未在本项目验证）。

3. **结论：epub.ts 自测的 `locations.generate()` 提升是数量级的，但属作者自测、单平台。** README 表格：gzip 包体 132.8 KB → 57.5 KB；Alice（185 KB）`locations.generate(1000)` 1760.3 ms → 10.4 ms；War and Peace（1.7 MB）42903.3 ms → 158.9 ms；`currentLocation()` 0.106 → 0.060 ms / 0.196 → 0.153 ms；环境为 Apple M4 Pro / macOS 26.4 / headless Chrome 146 / Node 20，10–15 次取中位数，输出条数一致（169 / 429）。**来源**：[epub.ts README Performance 节](https://github.com/likecoin/epub.ts)。**证据类型**：评测（作者自测，仓库内含 bench 可复跑）。**置信度**：中（数字可信但非独立复现；Windows/WebView2 下未测）。

4. **结论：epub.ts CHANGELOG 中有 6 类修复与本项目已知症状直接对应，可作为 0.3.93 的补丁清单（详见"规格建议 B"）。** 代表条目：0.7.0（2026-08-05）"display() 渲染失败时不再挂起，也不拖死后续队列；`Queue.clear()/stop()` 会 settle 被丢弃的任务；destroy 竞态下 rAF 回调不再访问已销毁 iframe"；0.7.1（2026-08-07）"**重新注册已应用的主题不再被忽略**——epubjs v0.3.93 有同样缺陷"；0.6.6（2026-05-27）"内容晚到重排后重新锚定 CFI"；0.6.5（2026-05-22）"CJK 无空格脚本按字符切分 range"；0.4.7（2026-02-26）"重新启用自 2016 年被注释的 `fontLoadListeners()`，字体加载触发 `resizeCheck()`"；0.4.8（2026-03-03）"`IframeView.destroy()` 调用 `section.unload()`、`Resources.destroy()` 撤销 blob URL"。**来源**：[CHANGELOG.md](https://github.com/likecoin/epub.ts/blob/master/CHANGELOG.md)。**证据类型**：一手源码变更记录。**置信度**：高（描述具体到私有字段与调用序列）；中（未在 0.3.93 上逐条复现）。

5. **结论：epub.ts 另有两类"数据/安全"修复值得移植：资源 URL 的 XML 转义匹配、链接协议过滤。** 0.7.3（2026-10-26）：清单 `href="image/5-1%265-2.png"` 在 XHTML 中写作 `image/5-1&amp;5-2.png`，两种形式都没匹配上 → 图片 404（**任何文件名含 `& < > " '` 的书都中招**）。0.7.2（2026-08-20）：`java\tscript:` 等 5 个 payload 绕过旧的 `trimStart()` 检查；并明确 `allowScriptedContent: true` 会在已有 `allow-same-origin` 旁加 `allow-scripts`，等于**去掉沙箱**（CFI/分页必须同源访问 DOM，因此该取舍不可消除，只能不开脚本）。**来源**：同上 CHANGELOG（0.7.3 / 0.7.2 条目）。**证据类型**：一手源码。**置信度**：高。

### 2. WebView2 / Chromium 2026 行为变化

6. **结论：Chromium 的 Rust XML 解析器会拒绝 `<!DOCTYPE html[]>`，epub.js 章节整章报错——这是本轮最应立即防护的变更。** blink-dev 公告（2026-06-09）说明为消除 libxml2 内存破坏风险，把 DOMParser、XHR `responseXML`、SVG 独立/外部图像切到 Rust 解析器，"Shipping on desktop 151 / Android 151 / **WebView 151**"，并自述"无功能变化"（但承认"very low risk of previously unforeseen compatibility issues"）。issue `#1420` 给出实测矩阵：`<!DOCTYPE html[]>` 与 `<!DOCTYPE html[<!ENTITY x "y">]>` → parsererror；`<!DOCTYPE html []>`、`<!DOCTYPE html>`、带 PUBLIC/SYSTEM id 的形式 → ok；Firefox/Safari/旧 Chromium（libxml2）正常。PR `#1421` 仍在 open，修复是在 `parse()` 交给 `DOMParser` 前补空格，且**只改 prolog 里的 DOCTYPE**（CDATA/注释里的同名文本不动）。**来源**：[blink-dev Intent to Ship](https://groups.google.com/a/chromium.org/g/blink-dev/c/A-EM4e-JrTA)、[epub.js #1420](https://github.com/futurepress/epub.js/issues/1420)、[PR #1421](https://github.com/futurepress/epub.js/pull/1421)。**证据类型**：官方公告 + 一手 issue/PR。**置信度**：高（机制与复现明确）；**待核实**：本机 WebView2 Runtime 版本、命中该 DOCTYPE 的中文书比例。

7. **结论：WebView2 官方性能实践给出了可直接照做的停帧/内存动作。** 官方文档要点：不要用 WebView2 画启动屏/简单对话框；UDF 放默认本地目录；**复用单个 WebView2 导航而不是销毁重建**；多个控件共享 `CoreWebView2Environment`；`MemoryUsageTargetLevel = Low` 用于"仍需跑脚本的非活动 WebView"；`TrySuspendAsync()` 挂起渲染进程、`Resume()` 恢复（best-effort）；不要用 `disable-gpu`；宿主与页面通信优先 Web 消息而非 host object，并**批量、异步**；长驻页面定期刷新回到干净基线。**来源**：[Performance best practices for WebView2 apps（更新 2026-11-02）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance)、[CoreWebView2Controller.IsVisible](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2controller.isvisible?view=webview2-dotnet-1.0.4022.49)、[TrySuspendAsync](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync?view=webview2-dotnet-1.0.2903.40)、[MemoryUsageTargetLevel 规范](https://github.com/MicrosoftEdge/WebView2Feedback/blob/main/specs/MemoryUsageTargetLevel.md)。**证据类型**：官方文档。**置信度**：高。

8. **结论：Edge 的 iframe 节流只覆盖 cross-origin，epub.js 的同源 blob 章节 iframe 不会被节流——隐藏章节仍在跑 rAF/ResizeObserver。** 官方说明："Cross-origin iframes that are `display: none` and non-visible are throttled when rendered cross-process, but not when they're rendered same-process"，并明确"被节流的 frame 失去 `requestAnimationFrame` 与 `ResizeObserver`"。epub.js 章节用同源 blob URL 渲染，**推断**落在"同源、不节流"一侧，因此"隐藏 WebView 章节即停帧"不能靠浏览器默认行为，必须显式暂停/销毁。**来源**：[Throttling for all cross-origin iframes that are display: none and non-visible（更新 2026-11-03）](https://learn.microsoft.com/en-us/deployedge/edge-learnmore-iframe-throttling-display)。**证据类型**：官方文档（节流规则为直证；"epub.js 章节同源故不节流"为**推断**）。**置信度**：中高。

9. **结论：WebView2 上 IME 有三类 2026 未修缺陷，且都不是"改 CSS/改 JS"能解决的。**
   - 宿主窗口 **resize 后**开始输入，组合窗出现在屏幕左上角 (0,0)，移动窗口或点别处才恢复；Edge/Chrome 浏览器不复现，仅 WebView2；报告者已排除子窗口几何、主线程阻塞、页面 caret 位置、`MoveFocus`、`NotifyParentWindowPositionChanged()`。**来源**：[WebView2Feedback #5675（2026-08-18，Runtime 151.0.4129.86）](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5675)。
   - **同进程多窗口**切换后 IME 组合窗跑到 (0,0)；复现实验显示"每窗口独立 user data folder（独立浏览器进程）→ 0 失败"、"去掉 `WM_SETFOCUS` 里的同步 `MoveFocus` → 0 失败但键盘不进页面"、"**延迟** `MoveFocus` 且仅在 `GetFocus()` 仍是父窗口时 → 0–1 失败"；微软 WinForms 控件同样复现。修复 PR 仍 open。**来源**：[wry #1908（2026-10-24）](https://github.com/tauri-apps/wry/issues/1908)、[wry PR #1924（2026-11-08，open）](https://github.com/tauri-apps/wry/pull/1924)。
   - **首次聚焦"已有文本"的输入框**导致 Windows TSF 冻结，CJK 输入法打不开组合窗；空输入框正常；报告者确认 `ImmAssociateContextEx`、`MoveFocus`、JS 侧 focus/blur dummy、清空再恢复均无效。**来源**：[tauri #15436（2026-05-24，tauri 2.11.2 / wry 0.55.1 / WebView2 148.0.3967.83）](https://github.com/tauri-apps/tauri/issues/15436)。
   **证据类型**：一手 issue（含复现矩阵与排除实验）。**置信度**：高（现象与触发条件）；中（根因归属未定，报告者自述为推测）。**对本项目**：本项目锁 `lb-wry =0.53.3`（longbridge fork），上述复现基于上游 wry 0.55/0.57，**是否同样命中待核实**。

### 3. 位置 / 进度持久化

10. **结论：浏览器 Scroll Anchoring 与章节注入冲突，是"向上滚动被弹回"的根因，规避方式明确。** `#1416` 报告 `scrolled-doc` + `continuous` 下快速向上滚动会反复被拉回，禁用滚动锚定后消失；给出的 CSS 是 `.epub-container { overflow-anchor: none !important; }`，并需对 `rendition.manager.container` 与每个 `hooks.content` 的 `documentElement/body` 设置。epub.ts 0.4.2 已把"在 epub 容器上关闭 scroll anchoring"作为移植修复。规范层面，`overflow-anchor: none` 会让该元素及其后代不参与 anchor node 选择（且**不能对后代重新打开**，除非后代自身是滚动容器）。**来源**：[epub.js #1416](https://github.com/futurepress/epub.js/issues/1416)、[CSS Scroll Anchoring Module Level 1（编辑草案）](https://drafts.csswg.org/css-scroll-anchoring/)、[epub.ts CHANGELOG 0.4.2](https://github.com/likecoin/epub.ts/blob/master/CHANGELOG.md)。**证据类型**：一手 issue + 官方规范 + 一手源码。**置信度**：高。

11. **结论：规范里的 anchor node 选择算法，正好可以当作"首个可见字符"的浏览器原生参照实现。** 规范定义：优先候选是"文档焦点锚点（可编辑）"与"查找当前匹配所在元素"；否则从滚动盒的 DOM 子节点开始做 candidate examination——**完全可见则选它，部分可见则先递归其子节点（更深优先），都不合适才选自己**；`display:none`、`position:fixed/sticky`、特定 `absolute`、`overflow-anchor:none` 的子树被排除；滚动位置变化、抑制触发、锚点被移除都会使锚点失效并重选。**推断**：把"首个可见字符"实现成"视口 block-start 侧第一个**完全可见**的块级元素内的第一个非空白文本节点"，与该规范语义一致，可同时用于滚动锚点与模式切换后的位置投影。**来源**：同上规范 §2.1。**证据类型**：官方规范（算法为直证；迁移到本项目为推断）。**置信度**：中高。

12. **结论：epubjs 0.3.93 的中文段内定位是坏的，且与 `text-indent` 耦合。** epub.ts 0.6.5：只按空格切分时，中文文本节点只产生一个 range，`findTextStartRange` 无法在长段落内定位列边界，**回退到字符偏移 `:0`**——"每页若从段中开始，都报告段首，破坏阅读位置与 TTS 锚点"；其 canvas 快路径本可处理 CJK，但中文书普遍存在的 `text-indent` 会触发"exotic CSS gate"从而禁用快路径。修复是按字符切分（UTF-16 code unit，astral 字符进 2）、并把切分位置对齐到前导空白之后；同时修掉"多词节点丢掉第二个词"的 bug。**来源**：[epub.ts CHANGELOG 0.6.5](https://github.com/likecoin/epub.ts/blob/master/CHANGELOG.md)。**证据类型**：一手源码变更记录。**置信度**：中高（描述精确，但未在本项目 0.3.93 上复现验证）。

13. **结论：晚到资源（字体/图片/宿主注入 CSS）会让深 CFI 恢复"落到更早的页"，需要短窗口重锚。** epub.ts 0.6.6：首次 `moveTo()` 会把目标夹到"欠测量布局"的最后一页，随后图片/字体/主题 CSS 载入使章节变长；做法是监听内容重排（`MANAGERS.RESIZE`）并在 display 后短窗口内**重新应用原始目标**再重报位置；在 `next/prev` 与真实用户滚动时解除，避免把正在读的用户拽回；用 in-flight 标志串行化。0.4.7 另把自 2016 年被注释的 `fontLoadListeners()` 重新启用，让字体 load 触发 `resizeCheck()`。**来源**：同上 CHANGELOG（0.6.6 / 0.4.7）。**证据类型**：一手源码。**置信度**：高（与本项目已有的"晚到资源稳定"实现同构，可对照补齐）。

14. **结论：空/纯图片章节会贡献 0 个 location，悄悄扭曲全书百分比。** epub.ts 0.6.6：只有跳过空文本节点后才创建起始 range，导致纯图片或全空白章节产生 0 个 location，`Locations.total` 与其后所有进度百分比偏移；修复为"先建起始 range 再跳过空节点"。**来源**：同上 CHANGELOG 0.6.6。**证据类型**：一手源码。**置信度**：高。

### 4. 划线 / 批注层

15. **结论：CSS Custom Highlight API 已可作为默认划线层，且不需要重排后重算几何。** 支持现状：Chrome/Edge 105+（2022-09）、Safari 17.2（2023-12）、Firefox 149（2026-03-24）；caniuse "Custom highlights" 全球使用率 94.99%；web-features 标注 "Newly Available（since 2026-03-24）"，预计 2028-09-24 Widely Available。API 四步：`Range` → `Highlight` → `CSS.highlights.set(name, highlight)` → `::highlight(name)`；重叠用 `Highlight.priority` 控制叠放。**来源**：[MDN CSS Custom Highlight API（2026-11-12 修订）](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API)、[caniuse wf-highlight](https://caniuse.com/wf-highlight)、[web-features explorer](https://web-platform-dx.github.io/web-features-explorer/features/highlight/)、[Chrome modern-web-guidance: Highlight Text Ranges](https://github.com/GoogleChrome/modern-web-guidance/blob/main/skills/modern-web-guidance/guides/ui-behaviors/highlight-text-ranges.md)。**证据类型**：官方文档。**置信度**：高（支持矩阵）；"重排后无需重算几何"为**推断**（`Highlight` 持有活动 `Range`，绘制由引擎跟随范围），置信度中高。

16. **结论：Custom Highlight 的三条硬限制决定它不能完全取代现有 overlay。** ① `::highlight()` 内只生效 `color`、`background-color`、`text-decoration` 及其长属性、`text-shadow`、`-webkit-text-stroke-color/-fill-color/-width`；`background-image`、`font-size`、`padding` 被忽略 → **不能做手绘墨迹纹理、渐变或圆角**。② 自定义高亮**纯粹是表现层，不进入无障碍树**（MDN 与 Chrome 指南均如此表述；MDN 提到 `Highlight.type` 可暴露语义但支持不一）→ 语义重要的划线仍需 `<mark>` 或额外可访问线索。③ `CSS.highlights` 是**每个 document 的注册表**，而 epub.js 每章一个 iframe → 必须在每个章节文档内单独注册并注入 `::highlight()` 规则，视图销毁时清理。**来源**：同上 MDN 与 Chrome 指南。**证据类型**：官方文档（①②直证；③为对 API 形态的直读 + 推断）。**置信度**：高（①②）、中高（③）。

17. **结论：epub.js 自带 marks-pane 的跨段下划线几何在 2026 仍被报告有误，且重排/resize 与批注的耦合是老问题。** `#1415`（2026-01-23）报告跨段落下划线位置错误（附图，无人回复）；`#1226`（旧）报告 `resize()` 使已有 highlight 抛异常。**推断**：若迁移到 Custom Highlight，跨段几何由引擎负责，可同时消掉这一类"我们自己算 rect"的问题。**来源**：[epub.js #1415](https://github.com/futurepress/epub.js/issues/1415)。**证据类型**：一手 issue（现象为直证，迁移收益为推断）。**置信度**：中。

### 5. 桌面混合架构选型（2026）

18. **结论：GPUI 已在 2026-12-09 独立成仓、Apache-2.0、上 crates.io，但仍是 pre-1.0 且破坏性变更频繁——需要按版本钉死并预留迁移预算。** 官方博客：GPUI 移出 Zed 仓库独立开发（Zed/Delta 与外部应用同样从该仓库引入），新文档站 gpui.rs，仓库含 `AGENTS.md` 与面向编码代理的 skills；版本策略文档明确"pre-1.0，release 可引入 breaking change，无 MSRV 保证、跟随最新 stable"。发布说明（Unreleased）里的破坏性变更举例：`accesskit` 0.24→0.25、`App` 接管菜单栏、`BackgroundExecutor::timer` 返回 `gpui::Timer`、移除 `BackgroundExecutor::scoped`、`WindowParams::bounds` → `window_bounds`、**`gpui` 声明 `links = "gpui"`，依赖图中出现多份 gpui 会被 Cargo 拒绝**、平台 crate 全面改名（`gpui_windows` → `gpui_platform_windows` 等）。同期"Added"里有 `aria_disabled`、`App::on_missing_glyphs`（macOS/Windows）、Windows 全窗口最小化/隐藏时降低 CPU。**来源**：[GPUI Has Its Own Repository（2026-12-09）](https://zed.dev/blog/gpui-own-repository)、[Versioning and Releases](https://github.com/zed-industries/gpui/blob/main/docs/src/reference/versioning.md)、[Release Notes](https://gpui.rs/docs/reference/release-notes/)、[Migration Guide](https://gpui.rs/docs/reference/migrations/)、[This Month in GPUI: November 2026（2026-12-17）](https://zed.dev/blog/this-month-in-gpui-2026-11)。**证据类型**：官方博客/文档。**置信度**：高。

19. **结论：`gpui-webview`（GPUI Kit 的 wry 集成）在 Windows 上有两条硬限制，直接约束 UI 架构。** 官方文档"Current limitations"：① **Overlay order**——原生 WebView 位于 GPUI 表面之上并覆盖同矩形内的 GPUI 内容（popover、对话框、菜单、tooltip），"On Windows, and on gpui-pre, a GPUI overlay cannot reliably appear on top of it"；② **Clipping**——Windows 与 gpui-pre 上被部分裁剪的原生视图会超出容器；③ **Windows renderer**——仓库示例在启动前设 `GPUI_DISABLE_DIRECT_COMPOSITION=true` 才能让子视图渲染（文档明确这是"示例特定要求，不是通用 GPUI 设置建议"）；④ Linux 必须跑 X11/XWayland，Wayland 不支持；⑤ 焦点：WebView 是**原生子视图**，不是 GPUI 绘制的 Element，`hide()` 会先把焦点还给父级。文档同时提示：`load_url` 丢弃错误、初始化脚本在 Windows 上也会注入子帧、IPC 请求 URL 在 Linux 上是主帧 URL（不能当 iframe 身份）。**来源**：[GPUI Kit WebView Guide](https://gpui-kit.com/docs/webview/)、[gpui-webview docs.rs](https://docs.rs/gpui-webview/latest/gpui_webview/)、[crates.io gpui-webview](https://crates.io/crates/gpui-webview)。**证据类型**：官方文档（对应 **gpui-kit/gpui-webview 1.0.0**）。**置信度**：中高——**本项目锁 `=0.9.0`，1.0.0 文档描述的细节是否逐条适用于 0.9.0 待核实**。

20. **结论：Tauri vs Electron 的 2026 实测显示"内存差一个数量级"是误传，但"WebKit 隐藏窗口可能长时间不出首帧"和"只序列化一次"是硬结论。** 同一页面、同一 MCP server、三档负载（1/10/50 MiB），Tauri 2.12.5 vs Electron 45.2.3（Chromium 156），macOS 27.2 / M1 Pro：空窗口全进程 footprint **59.5 MiB vs 86.0 MiB**；脚本执行 309 vs 321 ms，首帧 377 vs 326 ms；**Tauri 有 4/50 次启动首帧延迟 7.9–80.2 s**（窗口初始隐藏时 WebKit 20 s 内 0/5 出帧，而 Electron `paintWhenInitiallyHidden` 默认仍绘制）；包体 7.3 MiB vs 268.7 MiB；50 MiB JSON 最快路径 112 ms（Tauri `ipc::Response`）vs 108 ms（Electron 字符串），**慢路径来自"后端解析成对象再传"**（Tauri 279 ms、Electron 652 ms），`Vec<u8>`/`&[u8]` 在 Tauri 里会变成数字数组（1080 ms、页面进程峰值 2450 MiB）；Tauri `Channel` 的 `invoke()` 会**先于**数据到达 resolve。**来源**：[Tauri vs Electron: WebView IPC, Memory and Start-up Measured（2026-11-11）](https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html)（含[配套仓库](https://github.com/michalwolinski/tauri-vs-electron-ipc-memory)）。**证据类型**：评测（单机 macOS，非 Windows；作者公开了 harness 与 run 文件）。**置信度**：中（方向与量级可信；绝对值不可直接套到 Windows/WebView2）。

21. **结论：Readium 官方对"分页/iframe/注入/点击检测"的取舍，可直接作为本项目架构对照。** 设计文档要点：分页用 **CSS columns**（Readium 1.x 与 EP 的选择；`overflow: paged-x` 性能更好但不成熟、移动端才考虑）；Web 端用**单 iframe**、移动端用**每资源一个 webview 且原生层做阅读系统**；CSS/JS 注入"加载后注入"与"streamer 预注入"两条路都应可选（后者能规避时序/竞态）；**点击/手势检测必须让内容先拿到事件**（EPUB 交互元素普遍 `stopPropagation`，在父层先判手势会误翻页）。**来源**：[R2 Navigator Design Dilemmas](https://readium.org/technical/r2-navigator-design-dilemmas/)、[Readium2 Navigator Architecture](https://readium.org/technical/r2-navigator-architecture/)、[iframe vs. native webview（architecture#15）](https://github.com/readium/architecture/issues/15)。**证据类型**：官方文档。**置信度**：高（文档为历史设计讨论，2026 年 ts-toolkit 已落地为 `@readium/navigator` + `navigator-html-injectables`，最新 `shared/2.2.0` 2026-04-14；**其当前实现细节本轮未逐一核对**）。

### 6. 量化验收方法

22. **结论：`Performance.getMetrics` 的指标名与"必须先 enable"可用 Chromium 源码逐字确认，可直接写进验收脚本。** `inspector_performance_agent.cc` 的 `getMetrics()`：未 `enable` 时返回**空数组**；启用后依次返回 `Timestamp`、实例计数器（`Documents`/`Frames`/`JSEventListeners`/`Nodes` 等，渲染进程级）、`LayoutCount`、`RecalcStyleCount`、`LayoutDuration`、`RecalcStyleDuration`、`DevToolsCommandDuration`、`ScriptDuration`、`V8CompileDuration`、`TaskDuration`、`TaskOtherDuration`、`ThreadTime`、`ProcessTime`，以及（有 document 时）`JSHeapUsedSize`、`JSHeapTotalSize`、`FirstMeaningfulPaint`、`DomContentLoaded`、`NavigationStart`。`Performance.enable` 接受 `timeDomain: timeTicks | threadTicks`（**启用后不可更改**）。Playwright 侧用 `page.context().newCDPSession(page)` + `cdp.send(method, params)`。**来源**：[inspector_performance_agent.cc（Chromium main）](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/inspector/inspector_performance_agent.cc)、[Performance.pdl](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Performance.pdl)、[Playwright CDPSession](https://playwright.dev/docs/api/class-cdpsession)。**证据类型**：一手源码 + 官方文档。**置信度**：高（指标名与 enable 语义）；**待核实**：Playwright `newCDPSession` 是否接受 `Frame`（本轮文档只确认 `Page`），章节 iframe 需另想办法（Target auto-attach 或页面内自测）。

## 可直接落地的规格建议

### A. DOCTYPE 规整（最高优先级，纯防御性）

在**进入 `DOMParser` 之前**对章节 markup 做一次只作用于 prolog 的补空格（依据 epub.js `#1420` / PR `#1421` 的思路，改写为本项目可用的形式）：

```ts
// web/src/epubjs-patches/normalize-doctype.ts
// 仅修复 prolog 中的 DOCTYPE；CDATA / 注释里的同名文本不动（对齐 PR#1421 的 follow-up）
const PROLOG_DOCTYPE = /^((?:\s|<\?[\s\S]*?\?>|<!--[\s\S]*?-->)*<!DOCTYPE\s+[^\s\[>]+)\[/;
export function normalizeDoctype(markup: string): string {
  return markup.replace(PROLOG_DOCTYPE, (_m, head: string) => `${head} [`);
}
```

接入点二选一（**先核实本项目章节 markup 从哪里进入 DOMParser**）：
- 若 Rust 导入阶段已把每章 XHTML 规范化/重写 → 在 Rust 侧做同一正则（更早、不依赖 WebView 版本）；
- 否则在 vendored `epubjs` 的 `src/utils/core.js` `parse()` 前打补丁，并用 Playwright 断言"含 `<!DOCTYPE html[]>` 的章节不出现 `parsererror`"。

回归夹具：造一本 4 章 EPUB，第 1 章 `<!DOCTYPE html[]>`、第 2 章 `<!DOCTYPE html[<!ENTITY x "y">]>`、第 3 章 `<!DOCTYPE html []>`、第 4 章 `<!DOCTYPE html>`；断言四章正文均可见、且第 2 章实体正常展开。

### B. `epubjs 0.3.93` 补丁清单（按症状 → 补丁 → 出处）

| # | 症状（本项目对应） | 补丁要点 | 出处（epub.ts 版本） |
|---|---|---|---|
| B1 | 分页翻页整页空白且不可恢复（CUA BUG-01） | `Rendition.display()` 失败必须 settle；`DefaultViewManager.display()` 覆盖所有失败路径；`Queue.clear()/stop()` settle 被丢弃任务；`Queue.run()` 在中途 clear 后铸新 promise；视图 display promise 先 settle 再跑 listener；`destroy()` 结算 in-flight deferred | 0.7.0（2026-08-05） |
| B2 | 重开丢划线 / 关闭书时抛错 | `DefaultViewManager.destroy()` 以 container/stage 存在为前提而非 `rendered`；`pane.addMark()` 加 try/catch，**无效高亮不得阻断章节导航**；`registerCss()` 注册的主题要注入新视图 | 0.7.0 / 0.4.2 |
| B3 | 九套主题切换后正文不更新 | 重新注册"已应用"的主题必须更新已渲染章节（`_injected` 被当成 map 读的守卫 bug，**0.3.93 同样存在**）；`Contents.addStylesheetRules()` 同 key 覆盖而非追加；url 主题重注册替换 `<link>` 而非叠加 | 0.7.1（2026-08-07） |
| B4 | 中文书页首 CFI 落到段首 / 听书锚点错 | `Mapping.splitTextNodeIntoRanges` 对无空格脚本按字符切分（UTF-16 code unit）；切分位置对齐到前导空白之后；修掉"多词节点丢第二个词" | 0.6.5（2026-05-22） |
| B5 | 晚到字体/图片导致恢复位置偏早 | 监听内容重排（`MANAGERS.RESIZE`）在 display 后短窗口内重锚原始目标并重报；`next/prev` 与真实滚动时解除；重新启用 `fontLoadListeners()` | 0.6.6 / 0.4.7 |
| B6 | 滚动模式向上滚动被弹回 | `.epub-container` 与每个章节 `documentElement/body` 设 `overflow-anchor: none` | 0.4.2 / epub.js #1416 |
| B7 | 进度百分比偏移 | `Locations.parse()` 保证每章至少 1 个 location（先建起始 range 再跳过空文本节点） | 0.6.6 |
| B8 | 内存增长 / 章节 iframe 累积 | `IframeView.destroy()` 调 `section.unload()`；`Resources.destroy()` 撤销 blob URL；`Store.destroy()` 撤销 `urlCache` 的**值**；`Contents` 的 ResizeObserver / `fonts.ready` / `transitionend` / 250ms selection timer 在 destroy 后不再测量已脱离文档 | 0.4.8 / 0.7.1 |
| B9 | 快速翻页时白跑请求 | `request()`/`Section.load/render`/`IframeView` 接受 `AbortSignal`，视图在 `render()` 建 controller、`destroy()` abort；`AbortError` 原样透出 | 0.6.3（2026-04-14） |
| B10 | 图片 404（文件名含 `& < > " '`） | 资源 URL 替换同时匹配 XML 转义形式 | 0.7.3（2026-10-26） |
| B11 | 链接协议绕过 | 比较前剥除 ASCII 控制字符与空格（`java\tscript:`），并过滤 `vbscript:` | 0.7.2（2026-08-20） |
| B12 | 静止态多余重排 | `.epub-view { contain: layout paint }`（**不要**加 `size`，`expand()` 仍需读 `scrollWidth/scrollHeight`）；`Contents.width()/height()/scaler()` 去掉"写样式再读回"的强制 flush；无 marks 的视图跳过 mark 摆放的 rAF | 0.6.3 / 0.7.1 |
| B13 | 滚动监听阻塞合成线程 | default/continuous manager 与 `snap.ts` 的 scroll 监听加 `{ passive: true }`；有 `onscrollend` 时用原生 `scrollend` 取代 20ms/150ms 定时器 | 0.6.2 / 0.6.3 |

> 建议做法：把补丁集中在一个 `web/src/epubjs-patches/` 目录，每个补丁配一条"私有字段/调用序列契约测试"，并在 `web/package.json` 锁死 `epubjs 0.3.93`（当前已是精确版本）。**不要**直接整体换成 `@likecoin/epub-ts`——先做 2 周并行验证（同一本中文书、双模式、位置/划线/搜索对比），再决定。

### C. 位置与锚点（在 `BRIDGE_PROTOCOL_VERSION = 1` 冻结前提下）

`DESIGN.md §7.1` 明确 v1 冻结（11 命令 / 15 事件，`location(cfi, chapter, progress?)`）。因此**不改桥接**，把增强放在 Rust 侧与 Web 内部：

| 字段 | 位置 | 用途 | 建议值 |
|---|---|---|---|
| `cfi` | 现有 | 快路径 | ≤ 4096 字节（现有限制） |
| `href` + `spine_index` | Rust 侧新增列（不进桥接） | CFI 失败时的结构锚 | href ≤ 2048 字节、无冒号、不以 `/` 开头（沿用现有限制） |
| `quote_exact / prefix / suffix` | Rust 侧 | CFI 解析失败时的回退 | exact ≤ 1024 字节；prefix/suffix 各 ≤ 64 **字符**（按 Unicode 码点计，不按字节） |
| `sanitizer_version` / `book_hash` | Rust 侧 | 重净化或换书后判定锚点失效 | 整数版本 + 内容哈希 |
| `needs_reanchor` | Rust 侧 | 标记"已用 quote 回退，待下次成功解析后校正" | bool |

Web 内部规则（不改协议）：
1. 恢复顺序：`CFI → (href + quote 精确匹配) → (href + quote 模糊：prefix/suffix 命中) → 章节起点 + 明确提示`。
2. **首个可见字符**：取视口 block-start 侧第一个**完全可见**的块级元素（`display` 非 none、`position` 非 fixed/sticky），再取其内第一个非空白文本节点的首个码点；分页模式用当前栏的可见矩形，滚动模式用视口矩形；模式切换后以它为逻辑位置，页号与 `scrollTop` 只是投影（与 04 报告一致，此处只补实现口径）。
3. 晚到资源重锚：display 后 **600 ms** 窗口内监听内容重排并重放原始目标（对齐 epub.ts 0.6.6 的"短窗口"做法，具体时长为**本项目建议值**，需实测）；`next/prev`/真实滚动立即解除。
4. 滚动锚定：容器与每章文档 `overflow-anchor: none`（见 B6）。

### D. 划线层：Custom Highlight 迁移规格

每章 iframe 载入后（`rendition.hooks.content`）执行一次注册，视图销毁时 `CSS.highlights.clear()`：

```ts
type Ink = { color: 'amber'|'sage'|'rose'|'prism'; start: Node; startOffset: number; end: Node; endOffset: number };

export function paintInk(doc: Document, inks: Ink[]): boolean {
  const win = doc.defaultView as (Window & { CSS?: { highlights?: HighlightRegistry } }) | null;
  if (!win?.CSS?.highlights) return false;           // 回退：现有 SVG overlay
  const reg = win.CSS.highlights;
  const byColor = new Map<string, Range[]>();
  for (const ink of inks) {
    const r = doc.createRange();
    r.setStart(ink.start, ink.startOffset);
    r.setEnd(ink.end, ink.endOffset);
    const list = byColor.get(ink.color) ?? [];
    list.push(r); byColor.set(ink.color, list);
  }
  for (const [color, ranges] of byColor) {
    const h = new Highlight(...ranges);
    h.priority = 1;                                   // 重叠时后绘
    reg.set(`glow-${color}`, h);
  }
  return true;
}
```

注入到**每个章节文档**的样式（令牌取 `DESIGN.md §2.2`；亮/暗由 `BridgeTheme` 派生）：

```css
::highlight(glow-amber) { background-color: rgba(158, 94, 22, 0.24); }
::highlight(glow-sage)  { background-color: rgba(44, 115, 82, 0.24); }
::highlight(glow-rose)  { background-color: rgba(175, 69, 86, 0.24); }
::highlight(glow-prism) { background-color: rgba(77, 94, 145, 0.24); }
/* 暗色空间把 alpha 提到 0.30（DESIGN.md §2.2） */
```

约束与回退：
- **不可做**：墨迹纹理、渐变、圆角、`background-image`（引擎忽略）。若产品坚持"手绘墨痕"，只能保留 SVG overlay，或用 `text-decoration: underline wavy` + `text-shadow` 近似（对比度需重算）。
- **无障碍**：高亮不进 AX 树 → 划线抽屉（原生）必须继续作为唯一语义来源；正文内如需读屏可感知，用 `Highlight.type`（支持不一）或在 DOM 另加隐藏 `<mark>`（会改 DOM，仅在需要时）。
- **命中区/页边色标**：仍用独立元素（绝对定位 + `getClientRects()`），因为 `::highlight()` 不产生可点击盒。
- **性能**：只在章节 `rendered`/重排后重建该章 range 列表；文本节点列表用 `TreeWalker` 缓存，DOM 变化才重建（Chrome 指南建议）。
- **回退**：`if (!CSS.highlights)` → 现有 overlay 路径；WebView2 = Edge 105+ 必然支持，回退主要是为未来 Linux/WebKitGTK 与移动端。

### E. 性能 / 停帧 / 验收参数表

| 场景 | 动作 | 依据 |
|---|---|---|
| 离开书页、最小化、窗口被遮挡 | `CoreWebView2Controller.IsVisible = false`（不渲染）→ 空闲 ≥ 2 s 后 `TrySuspendAsync()`；回来先 `Resume()` 再 `IsVisible = true` | MS Learn（IsVisible / TrySuspend / 性能最佳实践） |
| 后台仍需脚本（电台音频在原生、页面只保持状态） | `MemoryUsageTargetLevel = Low`，回前台改回 `Normal` | MS Learn / MemoryUsageTargetLevel 规范 |
| 多个 WebView（正文 + 电台） | 共享同一 `CoreWebView2Environment`；**不要**销毁重建，改为导航 | MS Learn |
| 冷启动首屏 | 启动屏与简单对话框用 GPUI/Win32，不创建 WebView2；正文 WebView 延后到真正要显示正文 | MS Learn |
| 宿主 ↔ 页面消息 | 异步 + 批量；大负载"只序列化一次"（后端出字节/字符串，页面解析），**不要**让后端解析成对象再传 | MS Learn + wolinski 实测 |
| epub.js 章节 iframe | 隐藏章节不会自动被节流（同源），必须显式 `destroy()`/暂停；销毁时 `section.unload()` + 撤销 blob URL | Edge iframe 节流文档 + epub.ts 0.4.8 |
| 章节窗口 | 保留当前章 ±1 章（`continuous` 预载），其余销毁；上限 **3 个活动 iframe**（建议值，需实测内存） | 04 报告 + epub.ts 0.4.8 |
| 长驻会话 | 每 N 次章节跳转或堆增长超过阈值时重建正文 WebView（回到干净基线） | MS Learn「Periodically refresh」 |

**0 FPS 静止态验收脚本（Playwright + CDP）**——对齐 `DESIGN.md §6.3`「转场结束、无输入与可见值变化后连续观察 10 秒」：

```ts
const cdp = await page.context().newCDPSession(page);
await cdp.send('Performance.enable', { timeDomain: 'threadTicks' }); // 启用后不可改 timeDomain
const read = async () =>
  Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m => [m.name, m.value]));

const a = await read();
await page.waitForTimeout(10_000);
const b = await read();

expect(b.LayoutCount - a.LayoutCount).toBe(0);            // 无布局
expect(b.RecalcStyleCount - a.RecalcStyleCount).toBe(0);  // 无样式重算
expect(b.ScriptDuration - a.ScriptDuration).toBeLessThan(0.05); // 10s 内脚本 < 50ms（阈值待基线校准）
expect(b.JSHeapUsedSize - a.JSHeapUsedSize).toBeLessThan(2 * 1024 * 1024);
```

补充口径：
- `motion_frame_requests`（DESIGN.md 已命名）用页面内 rAF 计数补丁统计，10 s 增量必须为 0；**不能**用轮询频率代替帧率。
- `getMetrics` 的实例计数器（`Nodes`/`JSEventListeners`/`Documents`/`Frames`）是**渲染进程级**，可用于"章节 iframe 是否累积"的粗检；精确到 iframe 的指标需要单独 attach（**待核实** Playwright 是否支持 Frame 级 CDP session）。
- 基线建议（**本项目建议值，需实测校准**）：冷开首屏 ≤ 800 ms；模式切换 p95 ≤ 300 ms；300 次章节跳转后活动 iframe ≤ 3、JS 堆增长 ≤ 20%；1000 条批注重放 ≤ 200 ms。

### F. IME 与浮层架构约束

1. 阅读面内所有浮层（微墨条、释义签、页边色标命中区）**必须**由 WebView 内 HTML/CSS 绘制；原生 GPUI 抽屉/纸签与 WebView 分配互不相交矩形（`DESIGN.md §1.1` 已是此约束，本轮证据说明"Windows 上无法可靠穿透"）。
2. 中文输入相关的实机回归用例（真实窗口 + 真实 IME）：① 窗口 resize 后立即在批注/搜索框输入中文；② 书房 ↔ 书页切换（若为同一窗口多 WebView）后输入中文；③ 首次聚焦"已有文本"的输入框后切到中文输入法打字。任一出现"组合窗跑到屏幕原点 / 打不出字"即阻断发布。
3. 若确认命中 wry `#1908` 的多窗口问题，短期规避是**避免同一进程多 WebView 窗口**（或每窗口独立 user data folder），长期等待 PR `#1924`/上游 wry 升级；本项目用的是 `lb-wry =0.53.3`，**先复现再决定**。
4. `DESIGN.md §1.2` 已要求"输入法组合中不截键"——建议在 Web 侧对 `compositionstart/compositionend` 期间禁用 `Esc`/快捷键拦截（现状需核实）。

## 与现有实现的差距

| 现状（只读核对） | 本轮证据指向的差距 | 建议动作 |
|---|---|---|
| `web/package.json` 锁 `epubjs 0.3.93` | 上游事实停更；0.3.93 已知含 B3（主题重注册失效，epub.ts 明说"epubjs v0.3.93 carries the same defect"）、B4（CJK 段内定位）、B7（空章节 0 location）等 | 建立 `web/src/epubjs-patches/`，按 B1–B13 逐条移植 + 契约测试 |
| `docs/CUA_E2E_TEST_REPORT_2026-12-17.md` BUG-01（分页空白）、BUG-02（重开丢划线）、BUG-03（切模式丢位置） | README 记录已用"分页模式同步分派 append/prepend"绕过；但 epub.ts 0.7.0 揭示还有一整类**失败路径不 settle** 的空白/挂死（queue、destroy 竞态、rAF 泄漏），绕过单点不足以覆盖 | 补 B1/B2 的失败路径补丁；新增"display 失败后必须 settle""destroy 后不得再访问 iframe"两条 Playwright 用例 |
| README 记载"保留锚点快照、晚到资源稳定、底部 spacer" | 与 epub.ts 0.6.6 的重锚方案同构，但缺"窗口时长 + next/prev 解除 + in-flight 串行"三要素 | 按 C.3 明确 600 ms 窗口与解除条件，并加"用户正在滚动时不被拽回"的用例 |
| README 记载九套主题、`configure(theme)` 原地更新 CSS 变量 | B3 说明 0.3.93 的主题重注册守卫有缺陷，**主题切换后正文可能不更新** | 先复现（切主题 → 正文颜色是否变），命中则打 B3 补丁 |
| 阅读面划线为 overlay（README："批注与 DOM 解耦，重开/重排/切换模式只重放 overlay"） | Custom Highlight 已 Baseline，可省掉重排后的几何重算；但受 16 条的三项限制 | 按 D 做**双轨**：Custom Highlight 为主、SVG overlay 为回退；页边色标与命中区保持独立元素 |
| `crates/desktop/Cargo.toml`：`gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`、`wry = { package = "lb-wry", version = "=0.53.3" }` | ① 文档对应的 1.0.0 行为需对照 0.9.0；② GPUI 已独立成仓且 pre-1.0、`links = "gpui"` 禁止多版本、平台 crate 改名 → 升级路径要规划；③ 上游 wry 的 IME 修复在 0.55+/0.57，本项目锁 0.53.3 fork | 升级前先在 0.9.0 上复现"Windows 浮层/裁剪/DirectComposition"与 IME 三类问题；把 gpui/gpui-kit/gpui-webview/lb-wry 四者版本当作一组钉死 |
| DESIGN.md §6.3 要求静止态 0 FPS、验收用 `motion_frame_requests` | 目前无 CDP 量化脚本；Edge 文档说明同源 iframe 不会被节流，隐藏章节仍可能跑 rAF | 落地 E 表 + CDP 脚本；把"隐藏章节是否仍有 rAF"纳入验收 |
| DESIGN.md §7.1 桥接 v1 冻结 | Locator 增强不能走桥接 | 按 C 表把 quote/href/spine/sanitizer_version 放 Rust 侧；未来若要进桥接，按 §7.3 升版并成对发布 |
| 未见 DOCTYPE 规整 | 2026 年 WebView2/Chromium 新破坏点 | 立即加 A 的规整 + 4 章回归夹具 |

## 矛盾与缺口

**矛盾 / 分歧**
1. **Custom Highlight 的 Baseline 时间自相矛盾**：MDN 页面写 "Baseline 2025 · Newly available · Since June 2025"；web-features explorer 与 Chrome 官方指南写 "Newly Available since 2026-03-24"（对应 Firefox 149 发布）。两者不能同时成立，**待核实**（可能 MDN 指的是 Chrome/Safari 达成而未计入 Firefox，或页面未更新）。无论哪个日期，**WebView2（Edge 105+）早已支持**，不影响本项目结论。
2. **epub.js 是否"仍可用"**：社区一边说"abandoned"（#1406、Jellyfin 讨论），一边仍有 2026 年新 issue 与外部 PR（#1421）。事实是"无维护者响应，但可用且被广泛依赖"；本报告采信"停更"这一可核验事实，不采信"不可用"。
3. **分支选择分歧**：Jellyfin 讨论里社区倾向 `intity/epub-js`（drop-in）作为过渡、`foliate-js` 作为长期方案、Readium ts-toolkit "太重"；而 intity 自述其重构**破坏 API 兼容**，与"drop-in"说法存在张力（讨论者原话是"almost a drop-in replacement, but would have a little bit of work"）。**待核实**。
4. **Tauri 内存优势被夸大**：多篇 2026 二手文章给出 "Tauri 40–80 MB vs Electron 150–400 MB"（5×），而 wolinski 的实测是 59.5 vs 86.0 MiB（1.4×）。本报告只采信带 harness 的实测，二手汇总列为拒绝来源。

**缺口 / 未核实**
- 本机 WebView2 Runtime 版本与是否已含 Rust XML 解析器（里程碑 151）；命中 `<!DOCTYPE html[]>` 的中文书比例。
- `epubjs 0.3.93` 是否逐条复现 B1–B13 的缺陷（本轮只读代码与文档，未运行）。
- `gpui-kit / gpui-webview 0.9.0` 与 1.0.0 文档的差异；本项目是否已设 `GPUI_DISABLE_DIRECT_COMPOSITION`；Windows 上原生抽屉是否真的完全不与 WebView 相交。
- `lb-wry 0.53.3` 是否复现上游 wry 0.55/0.57 的 IME 问题。
- Playwright `newCDPSession` 是否支持 Frame 级会话（影响"逐章 iframe 指标"）。
- Readium ts-toolkit（`@readium/navigator` / `navigator-html-injectables`，最新 `shared/2.2.0` 2026-04-14）的当前实现细节本轮未核对；foliate-js 2026 年状态未单独检索。
- 自动化 `source_check` 因搜索配额未返回证据；所有结论均以直接抓取的原始页面为准。

## 来源清单

**保留（一手 / 官方）**
- [epub.js issues（按创建时间倒序）](https://github.com/futurepress/epub.js/issues?q=is%3Aissue+sort%3Acreated-desc) — 确认 2026 年新增 issue 与无维护者回应
- [epub.js #1406 Is this project abandoned?](https://github.com/futurepress/epub.js/issues/1406) — 上游维护状态
- [epub.js #1416 scrolled-doc 向上滚动回弹](https://github.com/futurepress/epub.js/issues/1416) — 滚动锚定冲突 + workaround
- [epub.js #1415 跨段下划线位置错误](https://github.com/futurepress/epub.js/issues/1415) — marks-pane 几何问题
- [epub.js #1419 每次事件重排/resize](https://github.com/futurepress/epub.js/issues/1419) — resize 与全屏视频
- [epub.js #1420 DOCTYPE 解析失败](https://github.com/futurepress/epub.js/issues/1420) + [PR #1421](https://github.com/futurepress/epub.js/pull/1421) — 2026 破坏性变更与修复
- [blink-dev：Intent to Ship Rust XML parser（2026-06-09）](https://groups.google.com/a/chromium.org/g/blink-dev/c/A-EM4e-JrTA) — 里程碑 151、影响范围、性能回退数据
- [likecoin/epub.ts README](https://github.com/likecoin/epub.ts) + [CHANGELOG](https://github.com/likecoin/epub.ts/blob/master/CHANGELOG.md) — 2026 分支、补丁清单、性能自测
- [intity/epub-js README](https://github.com/intity/epub-js) — 分支定位与 API 破坏说明
- [Jellyfin 讨论 #8278（2026-07-30）](https://github.com/jellyfin/jellyfin-web/discussions/8278) — 社区对替代方案的判断
- [WebView2 Performance best practices](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance)、[IsVisible](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2controller.isvisible?view=webview2-dotnet-1.0.4022.49)、[TrySuspendAsync](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync?view=webview2-dotnet-1.0.2903.40)、[MemoryUsageTargetLevel 规范](https://github.com/MicrosoftEdge/WebView2Feedback/blob/main/specs/MemoryUsageTargetLevel.md) — 停帧与内存
- [Edge：display:none / 不可见 iframe 节流](https://learn.microsoft.com/en-us/deployedge/edge-learnmore-iframe-throttling-display) — 节流范围与 rAF/ResizeObserver 行为
- [WebView2Feedback #5675](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5675)、[wry #1908](https://github.com/tauri-apps/wry/issues/1908)、[wry PR #1924](https://github.com/tauri-apps/wry/pull/1924)、[tauri #15436](https://github.com/tauri-apps/tauri/issues/15436) — IME 三类缺陷
- [MDN CSS Custom Highlight API](https://developer.mozilla.org/en-US/docs/Web/API/CSS_Custom_Highlight_API)、[caniuse Custom highlights](https://caniuse.com/wf-highlight)、[web-features explorer](https://web-platform-dx.github.io/web-features-explorer/features/highlight/)、[Chrome modern-web-guidance](https://github.com/GoogleChrome/modern-web-guidance/blob/main/skills/modern-web-guidance/guides/ui-behaviors/highlight-text-ranges.md) — 支持现状、允许属性、无障碍限制
- [CSS Scroll Anchoring Module Level 1](https://drafts.csswg.org/css-scroll-anchoring/) — anchor node 选择算法与 `overflow-anchor`
- [W3C Web Annotation Data Model](https://www.w3.org/TR/annotation-model/) — Text Quote Selector（prefix/suffix）语义参考（用于 C 表的 quote 回退）
- [GPUI Has Its Own Repository（2026-12-09）](https://zed.dev/blog/gpui-own-repository)、[GPUI Versioning](https://github.com/zed-industries/gpui/blob/main/docs/src/reference/versioning.md)、[Release Notes](https://gpui.rs/docs/reference/release-notes/)、[Migration Guide](https://gpui.rs/docs/reference/migrations/)、[This Month in GPUI 2026-11](https://zed.dev/blog/this-month-in-gpui-2026-11) — GPUI 现状与 API 稳定性
- [GPUI Kit WebView Guide](https://gpui-kit.com/docs/webview/)、[gpui-webview docs.rs](https://docs.rs/gpui-webview/latest/gpui_webview/)、[crates.io gpui-webview](https://crates.io/crates/gpui-webview) — Windows 浮层/裁剪/DirectComposition 限制
- [R2 Navigator Design Dilemmas](https://readium.org/technical/r2-navigator-design-dilemmas/)、[Readium2 Navigator Architecture](https://readium.org/technical/r2-navigator-architecture/)、[readium/architecture#15](https://github.com/readium/architecture/issues/15)、[Readium Web](https://readium.org/web/) — 分页/iframe/注入/点击检测取舍
- [Tauri vs Electron 实测（2026-11-11）](https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html) + [配套仓库](https://github.com/michalwolinski/tauri-vs-electron-ipc-memory) — 内存/首帧/IPC 量化
- [Chromium inspector_performance_agent.cc](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/inspector/inspector_performance_agent.cc)、[Performance.pdl](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/pdl/domains/Performance.pdl)、[Playwright CDPSession](https://playwright.dev/docs/api/class-cdpsession) — 量化验收指标

**拒绝 / 降级**
- 各类 "Electron vs Tauri 2026" 二手汇总（compyhra、pkgpulse、buildr.sh、rustify、betterstack 等）— 无可复跑 harness，内存倍数与本轮实测矛盾
- deepwiki 生成的 epub.js / Readium 页面 — 二手转述，仅用于发现线索，不作证据
- `@tianz/epubjs`（npm 周下载 4）— 规模过小、无可核验修复记录
- 旧 issue（#259、#616、#936、#983、#1226 等）— 已在 04 报告覆盖，本轮不重复
