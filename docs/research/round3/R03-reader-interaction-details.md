# R03 · 阅读器正文页的交互细节：人性化到像素与毫秒（第三轮增量）

> 轮次：Round 3（增量）｜专题：阅读器正文页交互细节｜口径：**只写旧报告（`round2/R12-ui-teardown.md`、`round2/R06-reader-engineering.md`、`DESIGN.md` v2.4）没覆盖的事实、更细的数字、没被覆盖的角度、可直接落地的规格**；旧结论不重述。
> 证据分级：**官方文档** ＞ **一手源码** ＞ **评测** ＞ **社区反馈** ＞ **推断**。凡「本项目建议值」一律显式标注，不冒充行业事实。
> **检索限制（如实记录）**：① Exa 搜索多次 429，本轮实际只跑成 4 次搜索，多数结论靠**直接抓取已知权威 URL** 取得；② `support.apple.com` 对未带版本号的路径连续 429，**带版本号的路径（`/27/ios/27`）可取**，本轮 Apple Books 的两条关键官方页即由此取得；③ `source_check` 未使用（配额），所有决策关键结论均已 `fetch_content` 回原始页面逐条核对；④ Thorium 官方支持站（Zendesk）403，改用其**归档文档仓库的 raw markdown**（同一官方内容）；⑤ Apple HIG、Material 3 时长页本轮未取到（JS 渲染 / 404），故本报告**不引用**其数值；⑥ Kobo 帮助页的**文章数字 ID 在本环境被遮蔽**，故该来源只给标题与站点，不给完整链接（见来源清单）。

---

## 摘要（5 条可执行）

1. **翻页动画必须是「三档可选 + 默认无位移」，且默认档要能过 0 FPS 与减动。** Apple 的公开教训可直接引用：iOS 16 移除拟物卷页后用户反弹，iOS 16.4 把 **Curl / Slide / None** 三档放回 Themes & Settings 并把 Curl 设为默认（9to5Mac，评测）。微光现状是**整面 opacity 降到 0.88 的 150ms 过渡**（`web/src/reader.css` 的 `#reader{transition:opacity 150ms}` + `.page-settling{opacity:.88}`），在减动下被 `transition:none!important` 打成**瞬时闪一下**——建议改为「默认无动画（仅页脚进度变化）+ 可选平移 200ms / 卷页」，减动时保留 ≤100ms 溶解而不是瞬时变暗。
2. **选区菜单的「位置」有官方锚点，但微光缺的是几何数值与消失时机。** Apple 官方截图说明文字写明「Highlight、Add Note、Translate 控件在**选中文本上方**」；微光 `web/src/index.html` 的 `#selection-pill` 已用 `popover="manual"` + `role="toolbar"` + `focusgroup`，但 `reader.css` 里没有任何定位常量（间距、视口安全边、选柄避让），也没有「何时消失」的规则。建议按本报告 §规格表补 6 个数值。
3. **「我在哪」播报是本轮最值得新增的一个人性化能力，且有官方格式可抄。** Thorium 官方文档给出 `Shift+Ctrl+K` 在左下角通知区输出并由读屏朗读，样例格式为「current page 103 - progress = 14/25 (barrel incident) [32%] H1 VII / H2 Barrel incident」；`Shift+Ctrl+N` 打开目录并**聚焦到离阅读位置最近的标题**。微光已有 15 秒跳转回退条（§3.5），但没有「我现在在哪一层」的即时播报。
4. **阅读器快捷键有一套跨产品共识（Thorium/Readium 系），微光只覆盖了其中约三分之一。** Thorium 官方快捷键表：`Ctrl+F10` 聚焦正文、`Ctrl+T` 工具栏、`Ctrl+N` 导航面板、`Shift+Ctrl+N` 目录（最近标题）、`Shift+Ctrl+P` 跳页、`Ctrl+S` 设置、`Ctrl+B` 书签（**并产生读屏通知**）、`Ctrl+PageUp/PageDown` 上下章、`Ctrl+Backspace / +Shift` 阅读历史后退/前进、`F3 / Shift+F3` 搜索下一处/上一处、`Ctrl+1/2/3/4` 朗读控制。微光现只有 `F6`/`Alt+Z`、`PageUp`/`PageDown`/`←`/`→`、`Ctrl+K`、`Ctrl+F`、`Esc` 栈。
5. **触控板与鼠标侧键在 Windows 上有两个必须先做实验的硬事实。** Chromium 源码：Windows 上触控板滚动事件**一律**被转成 `WebMouseWheelEvent`，且 `finger_count()` 在 Windows 恒为 0（源码注释直说），所以横向滑动翻页只能基于 `wheel` 的 `deltaX` + 阈值 + 冷却；`WM_XBUTTONDOWN/UP/DBLCLK` 在 `CanRendererHandleEvent()` 里返回 `true`（走「转发给渲染进程」分支），但同一段注释写「Renderer cannot handle WM_XBUTTON」，**注释与代码不一致**，且宿主层是否触发历史后退未核实 → 侧键翻页先做一次真机探测再写规格。

---

## 关键发现

### A. 翻页与滚动

1. **Apple Books 现在的翻页规则（官方）**：点右边缘或右→左滑动翻页；「回到上一页」点左边缘或左→右滑动；**设置 → Apps → Books → Both Margins Advance** 打开后左右边缘**都**前进（即牺牲「左边缘后退」换「两侧都能前进」）。**来源**：<https://support.apple.com/guide/iphone/read-books-iphc1af7c57/ios>｜**官方文档**｜**高**。
2. **Apple Books 的跳转历史是双向的，且入口在左下角**：「Go back to previous reading location：点页面，然后点**左下角**的圆角箭头；再点一次回到当前位置」。**来源**：同上｜**官方文档**｜**高**。**推断**：Thorium 的历史按钮也在**左下角**（见 A5），两家具同；微光 §3.5 的回退条在**底部居中**（`#jump-back{left:50%;bottom:64px}`）——微光左下角已被氛围胶囊/电台键占用（§1.2），居中是合理取舍，但应在 DESIGN.md 里写明这条取舍，否则会被反复当成「位置错了」。
3. **Apple Books 提供底部可拖动进度滑块**（「To quickly move through a book, drag the slider at the bottom of the page」）。**来源**：同 A1｜**官方文档**｜**高**。**对照微光**：`#reading-progress` 是 2px、`pointer-events:none`、固定在顶部的 `<progress>`，**不可拖动**，且 CSS 中没有任何默认隐藏规则 → 与 §1.2「书页 4 项静止可见项」和 §3.2「页脚仅一处章节进度」存在张力（**是否由 reader.ts 隐藏待核**）。
4. **翻页动画三档的官方命名与默认值**：Themes & Settings → 折角页图标 → **Curl / Slide / None**；iOS 16.4 beta 2 起 **Curl 为默认**；iOS 16 曾整体移除该动画。**来源**：<https://9to5mac.com/2023/03/01/curl-page-turn-effect-apple-books-is-back/>｜**评测**｜**中高**（路径与三档名称来自截图说明；默认档为作者实测描述）。
5. **Thorium（Readium 系，官方归档文档）**：翻页用键盘 ←/→ 或**右下角**箭头按钮；跨章 `Ctrl+PageUp/PageDown` 或 `Ctrl+Shift+Alt+←/→`（文档明确提示「两套组合里可能只有一套在你的配置/读屏下生效」）；`Ctrl+Shift+P` 跳页；阅读历史 `Ctrl+Backspace` / `Ctrl+Shift+Backspace`，按钮在**左下角**，历史**记录**目录/书签/landmarks/「我在哪」标题/跳页/底部时间轴点击，**不记录**搜索上一处/下一处与列表链接。**来源**：<https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/211_moving.md>｜**官方文档（归档仓库）**｜**高**。
6. **Thorium 的手势表（官方，标注为 draft）**：单指水平滑动在**分页**布局下翻页、在**滚动**布局下滚动；双指捏合仅用于图片缩放；长按＝更多命令（等同右键）。**来源**：<https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/400_ressources/403_gesture.md>｜**官方文档**｜**中**（自述「limited onscreen touch gesture control」，draft: true）。
7. **Windows 上触控板 ≠ 手势事件**：Chromium `OnScrollEvent()` 中 `#if !BUILDFLAG(IS_WIN)` 才检查 `finger_count()!=2`，并注明「On Windows, ui::ScrollEvent created from WM_VSCROLL/WM_HSCROLL leaves finger_count() at 0」；所有滚动最终转成 `WebMouseWheelEvent` 交给页面。**来源**：<https://raw.githubusercontent.com/chromium/chromium/main/content/browser/renderer_host/render_widget_host_view_event_handler.cc>｜**一手源码**｜**高**。**推断**：页面侧无法区分「鼠标滚轮」与「触控板双指」，横向滑动翻页只能靠 `wheel.deltaX` 累积 + 阈值 + 冷却。
8. **鼠标侧键在 Chromium/Windows 的分发路径**：`CanRendererHandleEvent()` 对 `WM_XBUTTONDOWN / WM_XBUTTONUP / WM_XBUTTONDBLCLK` 返回 `true`（→ 转发给渲染进程），对 `WM_NCXBUTTON*`（非客户区）返回 `false`；同函数上方注释却写「Renderer cannot handle WM_XBUTTON or NC events」。另 `ShouldGenerateAppCommand()` 对 `WM_NCXBUTTONUP` **不**标记已处理，使其回落到 `DefWindowProc` 生成 `WM_APPCOMMAND`。**来源**：同上｜**一手源码**｜**中高**（代码路径为直证；注释与代码不一致、宿主是否触发历史后退 → **待实测**）。DOM 侧按钮编号：`3`＝第四键（通常映射浏览器后退）、`4`＝第五键（前进）。**来源**：<https://developer.mozilla.org/en-US/docs/Web/API/MouseEvent/button>｜**官方文档**｜**高**。Win32 侧 `WM_XBUTTONDOWN` 高位字区分 `XBUTTON1/XBUTTON2`，文档称其「常被映射为前进/后退」。**来源**：<https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-xbuttondown>｜**官方文档**｜**高**。
9. **鼠标按下会打断输入法组合**：Chromium 在 `kMousePressed` 时调用 `FinishImeCompositionSession()`（confirm + cancel）。**来源**：同 A7 源码｜**一手源码**｜**高**。**推断**：微光 §1.2 已要求「输入法组合中不截键」，但「用鼠标点一下就提交/取消组合」是浏览器层行为，批注输入框的回归用例应显式覆盖。

### B. 选区菜单与划线

10. **Apple Books 选区菜单：位置与动作（官方）**：页面截图的替代文本写明「The Highlight, Add Note, and Translate controls are **above the selected text**」；正文写「You can highlight, underline, and take notes… You can also **translate, copy, and share** selected text」。**来源**：<https://support.apple.com/guide/iphone/annotate-books-iph17bf340c1/27/ios/27>｜**官方文档**｜**高**。
11. **Apple Books 划线的完整生命周期（官方）**：长按词 → 拖 grab points → Highlight → 选**颜色或下划线**；改色/改成下划线＝点该文本 → Highlight → 选另一项；删除＝点文本 → **Remove**；全部划线在 Menu → Contents → **Highlights**，点一条即跳到该位置。**来源**：同上｜**官方文档**｜**高**。**二手线索（未取到正文，置信度低）**：社区文章称颜色为「五种 + 最右是下划线图标」——**不作为规格依据**。
12. **删除有两档作用域（官方）**：点批注 → Remove → 选 **Remove Note** 或 **Remove Highlight & Note**；批量删除/分享走 Contents → Highlights → 清单按钮 → 勾选 → Share。**来源**：同上｜**官方文档**｜**高**。**对照微光**：§4.2「批注保存与重开」已有「单独删除批注 / 确认删除划线和关联批注」，语义等价，但**没有批量选择**入口。
13. **Thorium 的选区能力（官方快捷键表 + 支持站摘要）**：支持站摘要提到高亮可「样式化、写笔记、加标签、选颜色」，并有高亮专属快捷键（`Ctrl+Shift+A` 管理高亮列表）。**来源**：Thorium 支持站「Highlights (Desktop)」页（**本轮 403，仅搜索摘要**）、<https://github.com/edrlab/thorium-reader/wiki/Keyboard-shortcuts>｜**官方文档（部分未取到）**｜**中/低**。
14. **工具条键盘约定（ARIA APG，官方）**：`role="toolbar"` + 单一 Tab 停靠点 + 方向键在控件间移动（roving tabindex），`Home`/`End` 可选；「**只有 3 个以上控件才用 toolbar**」；「在编辑器等场景，建议为『从相关上下文把焦点移到工具条』提供一个**有文档的快捷键**」。菜单模式：`Escape` 关闭并把焦点还给打开它的元素/上下文；若菜单由上下文动作打开，`Escape` 或 `Enter` 都应把焦点还给调用上下文。**来源**：<https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/>、<https://www.w3.org/WAI/ARIA/apg/patterns/menu/>｜**官方文档**｜**高**。**对照微光**：`#selection-pill` 与 `#zen-bar` 已是 `role="toolbar"` + `focusgroup="toolbar wrap"`，符合；但**没有**「从正文把焦点移进微墨条」的快捷键（§4.1 只有 `Ctrl/Cmd+Enter` 激活回响）。
15. **WebView2 右键菜单是宿主可控的**：官方 API `CoreWebView2Settings.AreDefaultContextMenusEnabled`，**默认 `true`**。**来源**：<https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2settings.aredefaultcontextmenusenabled?view=webview2-dotnet-1.0.4022.49>｜**官方文档**｜**高**（属性与默认值；**默认菜单项清单本轮未核**）。**推断**：微光 §4.1「复制走系统选区菜单」依赖的正是这个默认菜单；一旦自绘右键菜单就会同时失去原生复制/搜索，需重新实现。
16. **触控下的原生选区控件不可忽视**：Chromium 有 `TouchSelectionController` 与「touch selection quick menu」，`OnTouchEvent()` 里先问 `selection_controller()->WillHandleTouchEvent()`。**来源**：同 A7 源码｜**一手源码**｜**高**。**缺口**：WebView2 是否允许宿主关闭该 quick menu，**待核实**；触控设备上微墨条可能与原生 quick menu 同时出现。

### C. 抽屉、进度与「我在哪」

17. **Thorium「我在哪」的官方格式与位置**：`Shift+Ctrl+K` → 左下角通知区 + 读屏朗读；样例「current page 103 - progress = 14/25 (barrel incident) [32%] H1 VII / H2 Barrel incident」；`Shift+Ctrl+N` 打开目录并聚焦最近标题；`Ctrl+Shift+I` 打开信息面板（章节序号/总数、章节名、章节百分比、当前页、标题层级），`Esc` 关闭并回到正文；文档自陈「读屏报出的页码是估算，可能差几句」。**来源**：<https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/212_whereAmI.md>｜**官方文档**｜**高**。
18. **Thorium 阅读设置的可调项（官方）**：主题 Neutral/Sepia/Night；字号滑块；字体含 Readable (Dyslexia)/Dualspace/Monospace，并可**直接输入系统里已安装字体的确切名称**；显示＝滚动或分页、对齐（自动/两端）、**1 或 2 栏**；间距＝页边、词距、字距、段距、行距；朗读＝clean view、skippability、**Split TTS**（按句切分以获得更精确高亮）；设置可 Save / Reset。**来源**：<https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/215_ReadingParameters.md>｜**官方文档**｜**高**。**对照微光**：§2.3 只有字号/行距/版心；§2.4 补了体例；**缺**词距/字距/段距、双栏、字体「输入任意已装字体名」。
19. **微光现有的剩余时间估算是固定常数**：`web/src/reader.ts` 里 `CJK_CHARS_PER_MINUTE=300`、`LATIN_WORDS_PER_MINUTE=220`；`updateProgressBar()` 会把显示百分比在未真正到结尾时**封顶 99%**，并写 `aria-valuenow/valuetext`。**来源**：本仓库只读核对（`web/src/reader.ts` 约 1085–1110 行）｜**一手源码**｜**高**。**缺口**：300 字/分与 220 词/分**本轮未找到权威出处**（待核实），且不随读者实际速度校准。

### D. 排版面板、专注与护眼

20. **Apple Books 的排版面板结构（官方）**：Themes & Settings 内＝大小 A、**翻页方式/垂直滚动**、**背景模式**、亮度条、页面主题、Customize（字体、粗体、Accessibility & Layout Options → 行距/字距/词距/页边滑块 + Justify Text）、Reset Theme。**来源**：同 A1｜**官方文档**｜**高**。
21. **Apple Books 的 Line Guide（官方，本轮新发现）**：开启后**其余页面变暗、当前行更亮**；点行的上方/下方移动；**点左右/右页边也能上下移动行导引（垂直滚动模式下不可用）**；长按拖动；底部按钮可调**背景变暗程度**或关闭。**来源**：同 A1｜**官方文档**｜**高**。**推断**：这是「专注模式」的低成本高价值形态，且天然兼容微光「零常驻 chrome」（不新增控件，只在需要时出现一条行高亮）。
22. **Kobo ComfortLight PRO 的护眼控件模型（官方）**：亮度滑块 + **Auto** 开关 + **Natural light** 滑块（太阳↔月亮）+ **Bedtime** 就寝时间；手动调整后自动随时间变化即失效。**来源**：Kobo 官方帮助「Adjust ComfortLight PRO on your Kobo eReader」（help.kobo.com，**文章数字 ID 在本环境被遮蔽，链接待补**）｜**官方文档**｜**高**。**对照微光**：`#warm-filter` 是**固定强度**的整屏叠色（亮 `rgba(255,196,118,.12)` + `mix-blend-mode:multiply`；暗 `rgba(255,184,96,.06)` + `screen`），**没有强度/色温维度，也没有自动随时间**。
23. **Windows 侧已有系统级色温与色调（官方）**：Night light 有 **Strength** 滑块 + Schedule（日落到日出 / 自定义时段），且「DisplayLink 或 Basic Display 驱动下不可用」；Windows 11 另有 Screen Tint。**来源**：<https://support.microsoft.com/en-us/windows/hardware/display-graphics/change-display-brightness-and-color-in-windows>｜**官方文档**｜**高**。**推断**：微光不应重复实现「整屏色温」，应做「纸面暖光（只染阅读面）+ 一句指路到系统 Night light」，并把「驱动不支持时 Night light 不可用」写进文案分支。

### E. 可访问性与动效的硬门槛

24. **命中区**：WCAG 2.2 AA 的 **2.5.8 Target Size (Minimum) = 24×24 CSS px**（例外：间距、等价控件、行内、用户代理控制、essential）；AAA 的 2.5.5 = 44×44。**来源**：<https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html>｜**官方文档**｜**高**。**对照微光**：§2.3「桌面 ≥32×32、触控 ≥44×44」已**严于** AA；`reader.css` 的 `@media (pointer:coarse)` 把 `.hl-dot/.margin-mark/.pill-action/#fn-close/#jump-back-*` 提到 44px，与规格一致。
25. **自动滚动/自动翻页属于 2.2.2 的管辖范围**：自动开始、持续 >5 秒、与其他内容并行的移动/滚动内容，必须提供 pause/stop/hide 机制（F16 为典型失败）。**来源**：<https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html>｜**官方文档**｜**高**。**推断**：微光的「听书逐句跟随 + 自动翻页」与 `#ambient-light` 的有限呼吸都落在这条里；`reader.css` 注释已自陈 `#ambient-light` 按 2.2.2 处理（有限周期后静止），**自动翻页尚无对应规格**。
26. **焦点不得被完全遮挡**：2.4.11（AA）要求获得焦点的组件不被作者内容**完全**遮住；充分技术 **C43 = 用 `scroll-padding` 让内容不被吸顶/吸底层盖住**；失败案例 F110（sticky 头/尾完全盖住焦点）。文档还提醒：半透明/模糊遮罩即使不违反 2.4.11，也可能另违反 1.4.11 非文本对比。**来源**：<https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html>｜**官方文档**｜**高**。**对照微光**：`reader.css` 中**没有** `scroll-padding` / `scroll-margin`，而 `#zen-bar`（top:12px）、`#zen-bottom-bar`（bottom:14px）、`#jump-back`（bottom:64px）、`#selection-pill` 都是 fixed 浮层。
27. **顶层级转场用「快速淡入」而不是滑动（Microsoft Fluent 2 官方）**：「Since the elements at the top level are large… use a quick fade transition instead of moving or sliding UI elements」；另要求「提供 no-motion 设置」「时长短、运动自然」「避免闪烁与突兀运动」「把运动约束在当前焦点元素内」。**来源**：<https://fluent2.microsoft.design/motion>｜**官方文档**｜**高**（原则为直证；该页未给出数值时长，故本报告的时长均为建议值）。
28. **减动偏好的来源在 Windows 11 是「设置 → 辅助功能 → 视觉效果 → 动画效果」**。**来源**：<https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion>｜**官方文档**｜**高**。**对照微光**：`reader.css` 同时实现了 `html[data-reduced-motion="yes"]`（应用内开关）与 `@media (prefers-reduced-motion:reduce)`（系统），两者都把 transition/animation 置空——**副作用**：减动下 `#reader` 的 `.page-settling{opacity:.88}` 变成瞬时变暗（等于一次闪动），与 Fluent「避免闪烁」相悖。
29. **章节 iframe 的滚动链必须逐文档设置**：`overscroll-behavior` 只作用于滚动容器，**iframe 本身不是滚动容器**，要阻断 iframe 内的滚动链必须在**该 iframe 文档的 `html` 与 `body` 上**设置。**来源**：<https://developer.mozilla.org/en-US/docs/Web/CSS/overscroll-behavior>｜**官方文档**｜**高**。**对照微光**：`.epub-container` 只设了 `overflow-x:hidden!important;overscroll-behavior-x:none`，**Y 轴未 contain**，且章节 iframe 文档内是否设置**待核**。
30. **三个可用于阅读面动效/定位的 Web 能力支持度（caniuse，2026-12 抓取）**：View Transitions（单文档）Chrome/Edge **111+** 全支持；`scrollend` 事件 Chrome/Edge **114+**；CSS Anchor Positioning 在 Chrome/Edge **125–156 为 partial、157+ 才完整**（Safari 27+、Firefox 162+）。**来源**：<https://caniuse.com/view-transitions>、<https://caniuse.com/mdn-api_document_scrollend_event>、<https://caniuse.com/css-anchor-positioning>｜**官方数据（caniuse）**｜**中高**（caniuse 未单列 WebView2；WebView2 ≈ 同版本 Chromium，**本机 Runtime 版本待核**）。**推断**：选区微墨条定位**不要**把 CSS Anchor Positioning 作为唯一路径（partial 语义未逐条核），用 JS 矩形计算 + 可选渐进增强。

---

## 可直接落地的规格

### S1 交互规格表（场景 → 触发 → 反馈 → 时长/曲线 → 可访问性 → 反例）

> 表中「建议值」= 本项目建议（非行业事实）；「官方」= 有上表来源支撑。时长从触发事件起算。

| # | 场景 | 触发 | 反馈 | 时长/曲线 | 可访问性要求 | 反例（禁止） |
|---|---|---|---|---|---|---|
| 1 | 分页翻页（键盘） | `←`/`→`、`PageUp`/`PageDown`（非编辑焦点） | 立即换页；页脚章节进度同帧更新；无位移 | 默认档 0ms；平移档 200ms `cubic-bezier(.22,1,.36,1)` | 焦点留在正文容器；换页后 polite 播报新页码（可选，默认关） | 动画期间吞掉下一次按键；换页后焦点跑到页脚 |
| 2 | 分页翻页（点击边缘） | 点右边缘＝前进、点左边缘＝后退；命中带宽 = `clamp(48px, 12%W, 120px)`（建议值） | 同 #1 | 同 #1 | 边缘命中区不进入 Tab 序（鼠标/触控专用）；键盘等价已由 #1 提供 | 两侧都前进却仍保留「左边缘后退」；命中区随字号缩放导致误触正文链接 |
| 3 | 分页翻页（触控板/滚轮横向） | `wheel` 且 `\|deltaX\| > \|deltaY\|`，单次累积 ≥ 60px（建议值） | 翻一页 | 冷却 320ms（建议值），冷却内丢弃累积 | 无（指针输入） | 用 `finger_count`/手势事件判断（Windows 上不可用）；一次滑动连翻 3 页 |
| 4 | 分页翻页（鼠标侧键） | `mousedown` 且 `button===3/4`（**先做真机探测**） | 4＝前进、3＝后退 | 同 #1 | 无 | 未验证宿主是否同时触发历史后退就上线（可能跳出书页） |
| 5 | 跨章过渡 | 翻页跨越 spine 边界 | **交叉溶解**，不滑动 | 160–200ms `cubic-bezier(.22,1,.36,1)`；减动 ≤100ms 淡入或立即呈现 | 过渡期间不播报中间态；`Esc` 栈不变 | 整章横向滑动（违反 Fluent 2「top level 用淡入」）；过渡中允许再次翻页造成叠帧 |
| 6 | 翻页时的进度显示 | 每次 `location` 稳定后 | 仅页脚一处更新（章名 · 百分比 · 本章约剩 N 分钟），`tabular-nums` | 与翻页同帧 | 页脚不进 Tab 序；`aria-valuetext` 同步 | 顶部再加一条常驻进度条；翻页时进度数字滚动动画 |
| 7 | 顶部 2px 进度条 | 现状：`#reading-progress` 固定显示 | **建议改为默认隐藏**，仅在唤起工具时出现，或改为底部可拖动滑块 | 显隐 140ms | 隐藏时 `hidden`/`display:none`（不进无障碍树） | 2px 常驻条 + 页脚进度＝两处进度（违反 §3.2） |
| 8 | 预加载 | 章节切换后 | 保留当前章 ±1 章，其余销毁（与 R06 一致） | 无感 | 预渲染章不进入 Tab 序、不播报 | 预渲染章触发 `location` 事件写存档 |
| 9 | 滚动模式 | 滚轮/触控板/`↑↓`/空格 | 原生滚动；`.epub-container` 与**每个章节文档的 `html,body`** 设 `overscroll-behavior: contain` | 原生 | 容器可聚焦（已有 `:focus-visible` 2px 内描边） | 只在容器上设 `overscroll-behavior`（iframe 无效）；滚动链把抽屉/浮层带着一起滚 |
| 10 | 滚动到章节边界 | 滚到底/顶 | 继续滚动**不**自动翻章（保持滚动语义）；给出页脚章节变化的轻微提示 | 0ms | — | 滚动到边界自动跳章（阅读位置意外跳变） |
| 11 | 微墨条出现 | 指针松开 / 触控选柄结束 / 键盘选定，**非空有效选区** | 出现于选区**上方**（Apple 官方同侧）；空间不足翻到下方 | **140ms 内**可见（§4.1 已有），`opacity`+`transform` | `role="toolbar"` + 单一 Tab 停靠 + 方向键循环（已具备）；出现时**不抢焦点** | 等 IPC/词典返回才出现；出现即抢焦点导致 `Ctrl+C` 失效 |
| 12 | 微墨条几何 | 同上 | 与选区首行上沿间距 **10px**（建议值）；距视口四边安全边 **8px**；与选柄/活动端最小间距 **24px**；宽度上限 `min(92vw, 520px)` | — | 夹紧后仍需完整可见（不裁切按钮） | 遮挡选区首行；贴边被窗口圆角/阴影裁掉 |
| 13 | 微墨条消失 | 失选、重新选文、换书、退出、`Esc`、点正文空白 | 立即隐藏并注销计时；未保存批注先保留 | 100ms 淡出（建议值） | 焦点回到原句或边标（§4.1 已有） | 靠定时器 5 秒后自动消失（阅读中会误失操作） |
| 14 | 微墨条键盘进入 | 键盘选文后按 `Ctrl/Cmd+Enter`（激活回响，§4.1 已有）；**新增** `Alt+F10`（或 `Ctrl+.`）把焦点移入微墨条（APG 建议「有文档的快捷键」） | 焦点落在第一个墨点；`←/→` 循环；`Home/End` 可选 | 0ms | `Esc` 关闭并把焦点还给正文（APG 菜单约定） | 只能靠鼠标点墨点（键盘用户无法划线） |
| 15 | 键盘选文 | WebView2 无浏览器光标浏览（**待核**）→ 需自建「选字模式」：`Shift+←/→` 逐字、`Ctrl/Alt+Shift+←/→` 逐词（Readest 官方做法，R12 已记） | 选区扩展时微墨条跟随重定位；分页模式下越过页边自动翻页 | 选区稳定后 140ms | 选字模式进出有播报 | 假设 `F7` 光标浏览可用（WebView2 无浏览器 UI） |
| 16 | 划线显影 | 点墨点 | 文字底层填色 180ms 内完成 + 页边出现一枚 3×20px 色标 | 180ms（§4.1 已有） | 零 Toast、零抢焦点；色标有名称与形状反馈（§2.2 已有） | 划线用「颜色」作为唯一区分（1.4.1） |
| 17 | 划线样式 | 现状：仅半透明底色（0.24/0.30） | **建议加第二样式：下划线**（`text-decoration: underline 2px`），与 Apple「颜色或下划线」同构；波浪线留作 P2 | 180ms | 样式与颜色都不作为唯一提示（抽屉里有文字标签） | 一次给 3 样式 × 5 色 = 15 组合（Readest 的密度，不适合治愈定位） |
| 18 | 跨页/跨章划线 | 选区跨页或跨章 | 每章各自渲染；跨章时在抽屉里显示「跨 2 章」标记；回到原文跳到起点章 | — | 抽屉条目写明章名 | 跨章划线只画一半；重排后几何漂移（R06 的 Custom Highlight 方案可解） |
| 19 | 划线/批注删除 | 抽屉内删除 | **两档作用域**（Apple 官方同）：「只删批注」/「删划线与批注」；批量删除走多选 | 确认后 5 秒撤销（与手账一致） | 确认框焦点陷阱；`Esc` 取消 | 一个「删除」同时毁掉划线与批注且不可撤销 |
| 20 | 目录抽屉 | 工具 → 目录 | 当前章高亮 + 其下追加一行「当前位置 · 第 N 页」（Readest 官方做法，R12 已记）；`Shift+Ctrl+N` 直接聚焦最近标题（Thorium 官方） | 抽屉 240ms | 目录内 `↑↓/Home/End`、`→` 展开、`←` 折叠、`Enter` 跳转（Readest 官方） | 目录打开后焦点停在第一个条目而不是当前章 |
| 21 | 全书搜索 | `Ctrl+F` | 结果跳转后 §3.5 回退条出现；`F3`/`Shift+F3` 下一处/上一处（Thorium 官方） | 回退条 160ms | 命中处 `Locate.pulse` 脉冲（已接线到正文，宿主仍 `None`，见 §7.1） | 搜索「上一处/下一处」被写进跳转历史（Thorium 明确不记录） |
| 22 | 书签 | 下缘工具 / `Ctrl+B`（Thorium 官方） | 页角 ribbon；**状态变化产生一次读屏通知**（Thorium 明确） | 140ms | `aria-pressed` 或 polite 播报 | 书签切换无任何播报（读屏用户不知是否成功） |
| 23 | 「我在哪」 | `Shift+Ctrl+K`（Thorium 官方） | 左下角（或页脚）一行文本 + polite 播报：`第 103 页 · 第 14/25 章（章名）· 32% · H1 七 / H2 桶事件` | 出现 140ms，4 秒后淡出（建议值） | 文本进 `#live-feedback`；不弹层、不抢焦点 | 做成弹窗或常驻信息条 |
| 24 | 排版调音台拖动 | 拖字号/行距/版心滑块 | 原地 CSS 变量更新、零闪白（§7.2 已有）；**建议**：拖动中页脚进度与「本章约剩」**不刷新**，松手后才提交 | 拖动即时；提交后 1 帧 | 滑块支持点按/拖动/方向键步进（§2.3 已有），14px 可见滑块 | 拖动时逐帧改写进度百分比造成数字乱跳 |
| 25 | 专注模式 + 行导引 | 专注态下按 `L`（建议值）或工具 → 专注 → 行导引 | 当前行 100%，其余行降到 **40% 不透明度**（建议值）；点行的上/下方移动；点左右页边上下移动（Apple 官方，垂直滚动下禁用） | 变暗 200ms | 行导引不进入 Tab 序；`Esc` 依次退（先退行导引） | 变暗到 40% 造成正文对比度 < 4.5:1（需按 §2.2 复算） |
| 26 | 暖光 | 工具 → 排版 → 护眼暖光（已有开关） | **建议加强度**：3 档（弱 0.06 / 中 0.12 / 强 0.20 的 multiply 叠色，建议值）+ 一句「系统 Night light 可调色温」指路 | 180ms（现有） | 开关有名称；强度档位用 radio 而非颜色块 | 重复实现整屏色温；驱动不支持 Night light 时仍提示「去系统设置开」 |
| 27 | 听书跟随自动翻页 | 听书播放中 | 当前句高亮；跨页时自动翻页；**任意键/滚轮/点击立即暂停跟随**，出现「回到当前句」 | 翻页同 #1 | 必须有 pause/stop（WCAG 2.2.2）；暂停状态可恢复 | 无暂停机制的自动翻页；手动滚动后仍强行拽回 |
| 28 | 双栏 | 宽窗（W ≥ 1400px，建议值）时在排版面板提供「单栏/双栏」 | 分页模式下两栏；栏间距 = 2×版心边距 | 240ms | 双栏下 Tab 序仍按文档顺序；200% 缩放自动回退单栏 | 窄窗强制双栏导致每行 < 12 字 |

### S2 关键参数表（可直接进 DESIGN.md）

| 参数 | 建议值 | 依据 |
|---|---|---|
| 微墨条出现上限 | 140ms | DESIGN §4.1（已有） |
| 微墨条淡出 | 100ms | 本项目建议值 |
| 微墨条与选区间距 / 视口安全边 / 选柄避让 | 10px / 8px / 24px | 本项目建议值（位置方向依据 Apple 官方「在选区上方」） |
| 划线显影 | 180ms | DESIGN §4.1（已有） |
| 翻页平移档 / 跨章溶解 | 200ms / 160–200ms | 本项目建议值；跨章「淡入而非滑动」依据 Fluent 2 |
| 触控板横向翻页阈值 / 冷却 | 60px / 320ms | 本项目建议值（Windows 上只能靠 `wheel.deltaX`，见发现 7） |
| 边缘点击命中带宽 | `clamp(48px, 12%W, 120px)` | 本项目建议值 |
| 行导引其余行不透明度 | 40% | 本项目建议值（需按 §2.2 复算对比度） |
| 命中区 | 桌面 ≥32×32、触控 ≥44×44 | DESIGN §2.3（严于 WCAG 2.5.8 的 24×24） |
| 「我在哪」文本停留 | 4s | 本项目建议值（与 §3.5 的 15s 回退条区分：一个是瞬时信息、一个是退路） |
| 阅读速度初值 | 中文 300 字/分、拉丁 220 词/分（现状） | `web/src/reader.ts` 现状；**出处待核实**，建议改为按读者实际速度 EMA 自适应 |

### S3 可直接粘的代码片段

```css
/* ① 章节 iframe 内阻断滚动链（MDN：iframe 本身不是滚动容器，必须设在文档的 html/body 上） */
html, body { overscroll-behavior: contain; }   /* 注入到每个章节文档 */
/* 宿主侧补 Y 轴（现状只有 overscroll-behavior-x:none） */
.epub-container { overscroll-behavior: contain; }

/* ② 焦点不被浮层遮住（WCAG 2.4.11 / 技术 C43） */
.epub-container { scroll-padding-block: 56px 88px; }  /* 上缘工具 / 下缘操作 + 回退条 */
.epub-container :focus-visible { scroll-margin-block: 56px 88px; }

/* ③ 翻页反馈：默认无动画；平移档与跨章溶解 */
#reader { transition: opacity 150ms cubic-bezier(.22,1,.36,1); }      /* 现状 */
#reader.page-settling { opacity: .88; }                                /* 现状：减动下会变成瞬时闪动 */
/* 建议：减动时不要瞬时变暗，改为不透明度不变 + 仅页脚进度更新 */
@media (prefers-reduced-motion: reduce) { #reader.page-settling { opacity: 1; } }
html[data-reduced-motion="yes"] #reader.page-settling { opacity: 1; }

/* ④ 行导引（Line Guide） */
.glow-line-guide-active .epub-container { --guide-dim: .4; }
.glow-line-guide-active .epub-container > * { opacity: var(--guide-dim); transition: opacity 200ms cubic-bezier(.22,1,.36,1); }
.glow-line-guide-active .glow-guide-line { opacity: 1; }
```

```ts
// ⑤ 触控板/滚轮横向翻页（Windows 上 finger_count 恒为 0，只能用 wheel）
let acc = 0, lockedUntil = 0;
addEventListener('wheel', (e: WheelEvent) => {
  if (mode !== 'paginated') return;
  if (Math.abs(e.deltaX) <= Math.abs(e.deltaY)) { acc = 0; return; }   // 纵向滚动不参与
  const now = performance.now();
  if (now < lockedUntil) { acc = 0; return; }                          // 冷却，防连翻
  acc += e.deltaX;
  if (Math.abs(acc) >= 60) { turn(acc > 0 ? 'next' : 'prev'); acc = 0; lockedUntil = now + 320; }
}, { passive: true });

// ⑥ 跨章溶解（View Transitions，Edge/WebView2 111+；不支持时直接切换）
async function crossChapter(next: () => void) {
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches
    || document.documentElement.dataset.reducedMotion === 'yes';
  if (reduce || !('startViewTransition' in document)) return next();
  await (document as any).startViewTransition(next);
}
// ::view-transition-old(root), ::view-transition-new(root) { animation-duration: 180ms; }
```

```ts
// ⑦ 微墨条定位（JS 矩形；CSS Anchor Positioning 仅作渐进增强，Chrome 125–156 为 partial）
function placePill(rect: DOMRect, pill: HTMLElement) {
  const GAP = 10, SAFE = 8, HANDLE = 24;
  const w = pill.offsetWidth, h = pill.offsetHeight;
  const above = rect.top - GAP - h;
  const below = rect.bottom + GAP + HANDLE;          // 下方需避开选柄
  const top = above >= SAFE ? above : Math.min(below, innerHeight - SAFE - h);
  const left = Math.min(Math.max(SAFE, rect.left + rect.width / 2 - w / 2), innerWidth - SAFE - w);
  pill.style.insetBlockStart = `${Math.round(top)}px`;
  pill.style.insetInlineStart = `${Math.round(left)}px`;
}
```

### S4 组件清单（新增/改动）

- 新增：`#where-am-i`（sr-only + 可见一行文本，polite live region 复用 `#live-feedback`）
- 新增：行导引层（`.glow-guide-line` + 章节文档内 dim 规则）
- 新增：选字模式（caret）控制器 + 其状态播报
- 改动：`#selection-pill`（定位常量、淡出时长、`Alt+F10` 进入）
- 改动：`#reading-progress`（默认隐藏或改可拖动）
- 改动：`.epub-container` 与章节文档（`overscroll-behavior`、`scroll-padding`）
- 改动：`#warm-filter`（强度变量 `--warm-alpha`）
- 改动：原生侧快捷键路由（`Ctrl+B` / `Ctrl+PageUp` / `Ctrl+PageDown` / `F3` / `Shift+Ctrl+K` / `Shift+Ctrl+N`）

---

## 对微光阅读的建议

### P0 立刻做（成本低、风险明确、缺口已确认）

1. **滚动链与焦点遮挡**（`web/src/reader.css` + 章节文档注入处）：给每个章节文档的 `html,body` 加 `overscroll-behavior: contain`，`.epub-container` 补 Y 轴；加 `scroll-padding-block` / `scroll-margin-block`（WCAG 2.4.11 C43）。**理由**：MDN 明确 iframe 上设置无效；浮层已存在但无遮挡保护。
2. **减动下翻页不再瞬时变暗**（`web/src/reader.css`）：`prefers-reduced-motion` 与 `html[data-reduced-motion="yes"]` 下把 `.page-settling` 的 opacity 固定为 1，改由页脚进度变化提供反馈。**理由**：现状是「transition:none + opacity .88」＝一次闪动，与 Fluent 2「避免闪烁」冲突。
3. **顶部 2px 进度条与「单处页脚进度」对齐**（`web/src/reader.css` / `web/src/reader.ts`）：确认是否常驻；若常驻，改为唤起工具时才显示（或改底部可拖动滑块）。**理由**：§1.2 书页 4 项预算 + §3.2「页脚仅一处」；Apple/Readest 的进度条都是**可拖动**的。
4. **微墨条几何与消失时机写进规格**（`web/src/reader.ts` 定位函数 + `reader.css`）：补 S1 #12/#13 的 6 个数值，并新增 `Alt+F10` 把焦点移入微墨条（APG 建议的「有文档的快捷键」）。**理由**：现在只有「140ms 内出现、上方/下方/夹紧」的方向性描述，没有可验收的数字。
5. **「我在哪」播报**（`web/src/index.html` 新增节点 + `web/src/reader.ts` + 原生快捷键路由）：`Shift+Ctrl+K`，格式抄 Thorium。**理由**：跳转回退条解决「怎么回去」，「我在哪」解决「我被带到哪」，两者互补且都不占常驻预算。

### P1 值得做

6. **快捷键族补齐**（原生快捷键路由 + 设置 → 通用与快捷键 → 快捷键速查）：`Ctrl+B` 书签（带读屏通知）、`Ctrl+PageUp/PageDown` 上下章、`F3/Shift+F3` 搜索上下处、`Shift+Ctrl+N` 目录聚焦最近标题、`Ctrl+S` 排版面板。**理由**：与 Thorium/Readium 系对齐，键盘用户不必记微光私有约定。
7. **键盘选字模式**（`web/src/reader.ts`）：`Shift+←/→` 逐字、`Ctrl/Alt+Shift+←/→` 逐词，分页下越页自动翻页。**理由**：WebView2 无浏览器光标浏览（**待核**），不补这一条则键盘用户无法划线。
8. **行导引（Line Guide）作为专注模式的第二形态**（`reader.css` + `reader.ts`）：**理由**：Apple 官方形态，零新增常驻控件，直接提升「专注」的人性化。
9. **暖光强度三档 + 系统 Night light 指路**（`reader.css` 的 `--warm-alpha` + 排版面板）：**理由**：Kobo 官方模型是「亮度 + 自动 + 色温 + 就寝时间」，微光只有开关。
10. **划线第二样式（下划线）与两档删除作用域**（`reader.ts` + 划线抽屉）：**理由**：Apple 官方同构；两档删除避免误删。
11. **触控板横向翻页**（`reader.ts`，S3⑤）：**理由**：Windows 上没有手势事件可用，`wheel.deltaX` 是唯一路径。
12. **目录「当前位置」行 + 目录键盘导航**（原生目录抽屉）：**理由**：Readest/Thorium 双方都做了。

### P2 观察 / 先做实验

13. **鼠标侧键翻页**：先做真机探测（页面是否收到 `button 3/4`、宿主是否同时触发历史后退），再决定是否写规格。
14. **仿真卷页（Curl）作为可选第三档**：Apple 的反弹说明有人要，但它是纯装饰、且与「静止 0 FPS / 反 AI-slop」张力最大；建议只做「平移 / 无」两档。
15. **双栏**：仅在 W ≥ 1400px 时提供，200% 缩放回退单栏。
16. **阅读速度自适应**：把 300 字/分、220 词/分改为读者实际速度的 EMA（并先核实这两个常数的出处）。
17. **CSS Anchor Positioning**：等本机 WebView2 ≥ Chromium 157（caniuse 标 157+ 才完整）再考虑替换 JS 定位。

---

## 与现有实现的差距

> 「现状」列均为本轮**只读核对**所得（`web/src/reader.css` 全文、`web/src/index.html` 全文、`web/src/reader.ts` 约 1000–1120 行）；未读到的部分标「待核」。

| # | 现状（代码 / DESIGN.md） | 本轮证据指向 | 差距与动作 |
|---|---|---|---|
| 1 | `reader.css`：`#reader{transition:opacity 150ms}` + `.page-settling{opacity:.88}`；减动下 `transition:none!important` | Fluent 2「避免闪烁」「top level 用淡入而非滑动」；Apple 三档可选 | 减动下翻页变成瞬时变暗 → P0-2；翻页动画档位在 DESIGN.md 里**完全没有规格**（§6.3 只管一般转场） |
| 2 | `reader.css`：`#reading-progress` 2px 固定顶部、`pointer-events:none`、无默认隐藏规则 | §1.2 书页 4 项；§3.2 页脚仅一处；Apple 底部滑块可拖动 | 可能是第二处常驻进度 → P0-3（**是否由 JS 隐藏待核**） |
| 3 | `.epub-container{overflow-x:hidden!important;overscroll-behavior-x:none}` | MDN：iframe 非滚动容器，需在 iframe 文档 `html/body` 设 | Y 轴未 contain；章节文档内设置情况**待核** → P0-1 |
| 4 | `reader.css` 无 `scroll-padding` / `scroll-margin`；`#zen-bar`/`#zen-bottom-bar`/`#jump-back`/`#selection-pill` 均为 fixed 浮层 | WCAG 2.4.11 + C43 | 焦点可能被浮层完全遮住 → P0-1 |
| 5 | `#selection-pill`：`popover="manual"` + `role="toolbar"` + `focusgroup="toolbar wrap"`；`.hl-dot` 32px 命中/18px 圆点；`.pill-action` 32px；`@media (pointer:coarse)` → 44px；140ms 过渡 + `@starting-style` | Apple「控件在选区上方」；APG toolbar；WCAG 2.5.8 | 结构与命中区**已达标**；缺定位常量、淡出时长、键盘进入方式 → P0-4 |
| 6 | `#margin-mark{right:max(2px, calc((100vw - var(--glow-width)) / 2 - 40px))}`，但 `:root` 只定义了 `--width:680px`，**未见 `--glow-width`** | — | 若 JS 未在宿主文档注入 `--glow-width`，该 `right` 声明在计算值阶段失效（回落 `auto`），页边色标失去定位基准 → **待核（建议在 reader.ts 搜 `--glow-width`）** |
| 7 | `reader.ts`：`CJK_CHARS_PER_MINUTE=300`、`LATIN_WORDS_PER_MINUTE=220`；`updateProgressBar()` 未到结尾封顶 99% 并写 `aria-valuenow/valuetext` | 无权威出处（本轮未找到） | 常数出处**待核实**；建议改自适应（P2-16）；封顶 99% 与 `aria-valuetext` 的做法值得保留 |
| 8 | `#warm-filter`：固定 `rgba(255,196,118,.12)` + `multiply`（暗色 `.06` + `screen`），180ms | Kobo：亮度 + 自动 + 色温 + 就寝时间；Windows：Night light Strength + Schedule | 只有开关，没有强度/色温/自动 → P1-9 |
| 9 | DESIGN §3.2 专注：只隐藏工具 + 六个 ZenAction | Apple Line Guide（官方） | 缺句级/行级聚焦 → P1-8 |
| 10 | DESIGN §1.2 / §8-33 快捷键：`F6`/`Alt+Z`、`PageUp`/`PageDown`/`←→`、`Ctrl+K`、`Ctrl+F`、`Ctrl+O`、`Ctrl+/`、`F1`、`Esc` 栈 | Thorium 官方快捷键表 | 缺书签、上下章、搜索上下处、目录聚焦、我在哪、朗读控制 → P1-6 |
| 11 | DESIGN §3.5 跳转回退条：底部居中、`bottom:64px`、15s | Apple 与 Thorium 的历史入口都在**左下角** | 位置不同但有理由（左下角被电台键占用）→ 建议在 §3.5 补一句取舍说明，避免后续被当缺陷 |
| 12 | DESIGN §2.3/§2.4 排版：字号 16–32、行距 1.5–2.2、版心 540–820、书籍体例 | Thorium：词距/字距/段距、双栏、任意已装字体名；Apple：行距/字距/词距/页边四项滑块 | 缺词距/字距/段距、双栏、任意字体名（P1/P2）；**注意** §2.4 已如实记录「体例开关实际在设置里而非排版调音台」，与本轮建议的「面板分区」不要冲突 |
| 13 | `reader.css` 已有 `forced-colors` 与 `prefers-contrast:more` 分支；减动双通道（属性 + 媒体查询） | WCAG / Fluent | 这部分**已领先**，只需修 #1 的减动副作用 |

---

## 矛盾与缺口

**矛盾 / 分歧**

1. **Apple 自己前后矛盾**：iOS 16 移除卷页动画（默认无动画）→ 用户反弹 → iOS 16.4 把 Curl 加回并设为默认。**两种取向都有市场**，本报告不替微光裁决，只要求「必须可选」。
2. **Chromium 源码注释与代码不一致**：`CanRendererHandleEvent()` 注释写「Renderer cannot handle WM_XBUTTON or NC events」，代码却对 `WM_XBUTTONDOWN/UP/DBLCLK` 返回 `true`（转发给渲染进程）。**以代码为准但需实测**。
3. **回退入口位置**：Apple/Thorium 都在左下角，微光居中。**不是错误，是取舍**（左下角已有电台键），但需要写进规格。
4. **「跳转历史」是否记录搜索**：Thorium 明确**不记录**搜索上一处/下一处；Readest 的 15 秒回退条在「连续浏览搜索结果」时仍指向**最初阅读位置**。两者方向一致（搜索不污染历史），微光 §3.5 未写这条边界 → 建议补。

**缺口（本轮未取到证据）**

- **待核（本仓库）**：`reader.ts` 是否注入 `--glow-width`；`#reading-progress` 是否在非唤起态隐藏；章节 iframe 文档是否已设 `overscroll-behavior`；减动下 `.page-settling` 的实际表现；WebView2 是否把鼠标侧键转成历史后退；本机 WebView2 Runtime 版本（决定 Anchor Positioning / View Transitions 的可用性）。
- **未取到正文**：Thorium 支持站 Highlights（403）、Apple HIG（JS 渲染）、Material 3 时长页（404）、Windows 触控板手势硬件文档（404）、Kobo Dark mode（404）、Apple Books 页内翻页动画的**官方**档位说明（只有评测）。
- **未核实**：中文阅读速度 300 字/分的权威出处；WebView2 默认右键菜单项清单；WebView2 能否关闭触控选区 quick menu；CSS Anchor Positioning 在 Chrome 125–156「partial」具体缺哪些能力；Kobo 帮助页的完整 URL（文章数字 ID 在本环境被遮蔽）。
- **未做**：任何真机走查、截图比对或性能测量；本报告全部为文档/源码层面结论 + 本项目建议值。

---

## 来源清单

**保留（官方文档 / 一手源码）**

- [Apple 支持：Read books in the Books app on iPhone](https://support.apple.com/guide/iphone/read-books-iphc1af7c57/ios) — 翻页手势、Both Margins Advance、左下角历史箭头、底部滑块、Themes & Settings 全部项、Line Guide、书签。
- [Apple 支持：Annotate books in the Books app on iPhone（iOS 27 版路径）](https://support.apple.com/guide/iphone/annotate-books-iph17bf340c1/27/ios/27) — 选区控件在选区上方、颜色或下划线、改色/删除、Contents → Highlights、两档删除作用域、批量分享。
- [Thorium Reader · Keyboard shortcuts（官方 wiki）](https://github.com/edrlab/thorium-reader/wiki/Keyboard-shortcuts) — 阅读器快捷键共识全表。
- [Thorium 归档文档 · Moving around in a book](https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/211_moving.md) — 阅读历史（Ctrl+Backspace）、历史记录范围、跨章快捷键、跳页、landmarks。
- [Thorium 归档文档 · Where am I?](https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/212_whereAmI.md) — 「我在哪」格式、目录聚焦最近标题、信息面板、读屏页码误差自陈。
- [Thorium 归档文档 · Tactile gestures](https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/400_ressources/403_gesture.md) — 手势表（draft）。
- [Thorium 归档文档 · Reading settings](https://raw.githubusercontent.com/edrlab/thorium-reader-doc/main/content/en/docs/210_reading/215_ReadingParameters.md) — 主题、字体（含可输入任意字体名）、滚动/分页、对齐、双栏、四类间距、Split TTS、Save/Reset。
- [WCAG 2.2 · 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)｜[2.2.2 Pause, Stop, Hide](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)｜[2.4.11 Focus Not Obscured (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html) — 命中区、自动滚动、焦点遮挡与 C43。
- [ARIA APG · Toolbar](https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/)｜[Menu and Menubar](https://www.w3.org/WAI/ARIA/apg/patterns/menu/) — 工具条/菜单键盘约定。
- [Windows apps · Keyboard interactions](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions) — F6 循环、PageUp/PageDown 语义、accelerator vs access key、通用快捷键表（含 Shift+Arrow 连续选择）。
- [Win32 · WM_XBUTTONDOWN](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-xbuttondown) — XBUTTON1/2 与「常映射为前进/后退」。
- [WebView2 · CoreWebView2Settings.AreDefaultContextMenusEnabled](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2settings.aredefaultcontextmenusenabled?view=webview2-dotnet-1.0.4022.49) — 默认 `true`。
- [MDN · MouseEvent.button](https://developer.mozilla.org/en-US/docs/Web/API/MouseEvent/button)｜[overscroll-behavior](https://developer.mozilla.org/en-US/docs/Web/CSS/overscroll-behavior)｜[prefers-reduced-motion](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion) — 侧键编号、iframe 滚动链、Windows 减动开关位置。
- [Chromium 源码 · render_widget_host_view_event_handler.cc](https://raw.githubusercontent.com/chromium/chromium/main/content/browser/renderer_host/render_widget_host_view_event_handler.cc) — X 按钮分发、触控板 `finger_count` 在 Windows 为 0、鼠标按下打断 IME、触控选区 quick menu。
- [caniuse · CSS Anchor Positioning](https://caniuse.com/css-anchor-positioning)｜[View Transitions](https://caniuse.com/view-transitions)｜[scrollend](https://caniuse.com/mdn-api_document_scrollend_event) — 支持矩阵。
- [Fluent 2 · Motion](https://fluent2.microsoft.design/motion) — 顶层级转场用淡入、no-motion 设置、避免闪烁、运动约束在焦点元素。
- Kobo 官方帮助 ·「Adjust ComfortLight PRO on your Kobo eReader」（站点 help.kobo.com；**文章数字 ID 在本环境被遮蔽，完整 URL 待补**）— 亮度/自动/色温/就寝时间四件套。
- [Microsoft 支持 · Change display brightness and color in Windows](https://support.microsoft.com/en-us/windows/hardware/display-graphics/change-display-brightness-and-color-in-windows) — Night light 强度与计划、驱动限制、Screen Tint。

**保留（评测）**

- [9to5Mac：Apple Books 经典翻页动画回归（2023-03-01）](https://9to5mac.com/2023/03/01/curl-page-turn-effect-apple-books-is-back/) — Curl/Slide/None 三档、默认档、设置路径。

**拒绝 / 降权**

- MacRumors、idownloadblog、makeuseof、spineshelf、geeksmodo 等：仅搜索摘要或二手描述（其中「五种颜色 + 下划线」未在官方页核实，**不作为规格依据**）。
- Thorium 支持站（Zendesk）Highlights 页：403，仅摘要。
- Apple HIG、Material 3 时长页、Windows 触控板硬件文档、Kobo Dark mode：本轮 404 / JS 渲染，**不引用其数值**。
- `docs/research/round2/R12-ui-teardown.md` 中的第三方逆向数值（UI Skillbook 等）：本轮未复核，**不引用**。

**内部引用**

- [DESIGN.md v2.4](../../../../DESIGN.md)（§1.2 / §2.2 / §2.3 / §2.4 / §3.2 / §3.5 / §4.1 / §4.2 / §6.3 / §7.1 / §7.2 / §8）
- [round2/R12-ui-teardown.md](../round2/R12-ui-teardown.md)｜[round2/R06-reader-engineering.md](../round2/R06-reader-engineering.md)
- 只读核对的代码：`web/src/reader.css`、`web/src/index.html`、`web/src/reader.ts`（约 1000–1120 行）
