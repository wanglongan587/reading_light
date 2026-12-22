# R01 · 「高级优雅」的阅读界面到底长什么样：逐屏视觉拆解 + 可复制数值（第三轮增量）

> 轮次：Round 3｜专题：视觉层逐屏拆解与数值级规则｜撰写：researcher subagent
> 口径：**只写本轮新取到的一手数值与新角度**，不重复 `round2/R01-calm-premium-visual-spec.md`（排版/令牌/反 AI-slop）与 `round2/R12-ui-teardown.md`（交互结构与控件清单）。
> 证据类型：**[官方文档]** 厂商支持页/官网；**[一手源码]** 仓库源码文件（本轮主力）；**[评测]** 第三方测量；**[社区反馈]** 个人技术博客；**[推断]** 本报告推理。置信度：高/中/低。
> **检索限制（必须先读）**：本轮 `web_search` 全程失败——Exa MCP 持续 HTTP 429（4 次重试、跨 6 组查询均失败），Parallel / Tavily 未配置 key；GitHub REST API 对本机 IP 限流（403），`hardcover.app` / `literal.club` / `fable.co` 返回 403，Apple iPhone 版指南 429，Apple HIG 页面为 JS 渲染无法抓取。**因此本轮全部证据来自「已知权威 URL 的直接抓取」**，且以**开源阅读器源码**（可逐字核对）为主。凡未取到一手源的产品一律写「未核实」，不做补全。

---

## 摘要（5 条可执行）

1. **阅读页的「高级感」在几何而不在装饰**：Readest 底层的 foliate-js 分页器把整页定义为五列三行栅格——两侧 `minmax(gap/2,1fr)` 弹性留白、**页眉/页脚各占 48px 高的独立带**、正文列 `max-inline-size:720px`、最多 2 栏、栏间距 7%。页眉页脚文字 `0.75em / opacity .6 / 居中 / nowrap+ellipsis`，且**页眉在章节首页被隐藏**（`visibility` 仅当 `page > 1`）。微光当前**没有页眉页脚带几何**，只有固定浮层。
2. **中文有专属排版默认值，这是本轮最高杠杆的发现**：Readest 对 CJK 书单独覆盖默认——`lineHeight 1.6 / textIndent 2 / paragraphMargin 1 / fullJustification true`（西文默认是 `1.4 / 0 / 0.6`）。微光现在只有 `book_style` 一个布尔开关，没有「中文默认体例」这一层。
3. **「高级」= 零深度 + 零噪点 + 一套形状令牌**：Readest 主题令牌写死 `--radius-field 0.5rem(8px) / --radius-box 1rem(16px) / --radius-selector 1.9rem(30px) / --border 1px / --depth 0 / --noise 0`。零 depth、零 noise 是「扁平但有层级」的关键；控件 8px、容器 16px、选择器 30px（近胶囊）三档即可覆盖全部界面。
4. **封面阴影有可抄的两级数值**：Readest 书架封面静止阴影 `0 1px 3px rgb(0 0 0 / .12)`；拖拽提起时 `scale(1.04)` + `0 14px 32px rgb(0 0 0 / .22), 0 3px 8px rgb(0 0 0 / .12)`，200ms `cubic-bezier(.2,0,0,1)`；空位槽 = `base-content 7%`、圆角 `0.25rem`、插入线 `opacity .8`。Apple Books 书架的「硬壳书脊」被社区还原成**一条 15 色标线性渐变**（Readest 已抄入 `.book-spine`，默认关闭）。
5. **材质必须能被一个属性整体关掉**：Readest 用 `html[data-eink="true"]` 一条属性把**所有** `shadow-*` 置 `none`、关闭过渡、把加载器改成 `steps(8)` 步进。微光已有「减少动态 / 低配」概念，但缺少这样一条「去材质」总开关。

---

## 关键发现

### A. foliate-js 分页几何（Readest / 多数 Web 阅读器的共同底座）

1. **页眉页脚是独立栅格带，不是浮层**：`:host #top` 定义 `grid-template-rows: minmax(var(--_margin),1fr) minmax(0,var(--_max-height)) minmax(var(--_margin),1fr)`，`--_margin: 48px`；`#header{grid-column:3/4;grid-row:1}`、`#footer{grid-column:3/4;grid-row:3;align-self:end}`，`#header,#footer{height:var(--_margin)}`。来源：[foliate-js paginator.js](https://raw.githubusercontent.com/johnfactotum/foliate-js/main/paginator.js)。**[一手源码] 高**
2. **页眉页脚文字规格**：`width:100%; overflow:hidden; white-space:nowrap; text-overflow:ellipsis; text-align:center; font-size:.75em; opacity:.6`。即「0.75 倍字号、60% 不透明度、居中、单行省略」。同上来源。**[一手源码] 高**
3. **页眉在章节首页隐藏**：`this.#header.style.visibility = page > 1 ? 'visible' : 'hidden'`（分页模式，页序号从缓冲页起算）。同上来源。**[一手源码] 高**
4. **版心与栏数**：`--_max-inline-size:720px; --_max-block-size:1440px; --_max-column-count:2; --_max-column-count-portrait:1; --_gap:7%`；实际栏数 `divisor = min(maxColumnCount, ceil(size / maxInlineSize))`，`columnWidth = size/divisor - gap`。同上来源。**[一手源码] 高**
5. **外留白与栏间距等距的数学**：`gap = -g/(g-1) * size`（`g` 为 7%），注释给出推导：外边距占比 `a` 时真实栏间距为 `(1-a)·a`，令 `x = a/(1+a)` 收敛，取反函数 `-x/(x-1)` 放大栏间距；容器 `padding = gap/2`，`column-gap = gap px`。同上来源。**[一手源码] 高**
6. **翻页动效**：`animate(from, to, 300, easeOutQuad, …)`，仅当元素带 `animated` 属性且原因为 `snap` 或显式 smooth；翻页结束 `await wait(100)` 再解锁；进度 `fraction = (page-1)/(pages-2)`（前后各一页缓冲页）。同上来源。**[一手源码] 高**
7. **图片约束**：`max-height = height - margin*2`、`object-fit:contain`、`break-inside:avoid`；正文 `overflow-wrap:break-word`（注释明确拒绝 `anywhere`）。同上来源。**[一手源码] 高**

### B. Readest 应用层默认数值（可直接对照）

8. **页面留白默认**：`DEFAULT_BOOK_LAYOUT` = `marginTopPx 44 / marginBottomPx 44 / marginLeftPx 16 / marginRightPx 16`，紧凑模式四边 `16`，`gapPercent 5`，`maxColumnCount 2`，`scrolled false`，`maxInlineSize 720`（竖屏取 `max(screenWidth,720)`），`maxBlockSize 1440`。来源：[constants.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/services/constants.ts)、[config.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/config.ts)。**[一手源码] 高**
9. **近方屏自动收窄**：折叠屏/平板/分屏（宽高比 0.77–1.3 且宽 >600）把 `maxInlineSize` 乘 **0.8**；桌面窗口按用户设定值不缩。来源：config.ts。**[一手源码] 高**
10. **西文排版默认**：`defaultFontSize 16`（移动端 ×1.25）、`minimumFontSize 8`、`fontWeight 400`、`lineHeight 1.4`、`paragraphMargin 0.6`、`wordSpacing 0`、`letterSpacing 0`、`textIndent 0`、`fullJustification true`、`hyphenation true`。来源：constants.ts。**[一手源码] 高**
11. **CJK 专属默认覆盖**：`DEFAULT_CJK_VIEW_SETTINGS = { fullJustification: true, textIndent: 2, paragraphMargin: 1, lineHeight: 1.6 }`。来源：constants.ts。**[一手源码] 高** —— 这是本轮最值得抄的一条：中文书默认「首行缩进 2em + 段距 1em + 行高 1.6 + 两端对齐」。
12. **11 套主题的实测 hex**（`fg` / `bg` / `primary`，亮 → 暗），来源：[themes.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/styles/themes.ts)。**[一手源码] 高**

| 主题 | 亮 fg / bg / primary | 暗 fg / bg / primary |
|---|---|---|
| default | `#171717` / `#ffffff` / `#0066cc` | `#e0e0e0` / `#222222` / `#77bbee` |
| gray | `#222222` / `#e0e0e0` / `#4488cc` | `#c6c6c6` / `#444444` / `#88ccee` |
| sepia | `#5b4636` / `#f1e8d0` / `#008b8b` | `#ffd595` / `#342e25` / `#48d1cc` |
| grass | `#232c16` / `#d7dbbd` / `#177b4d` | `#d8deba` / `#333627` / `#a6d608` |
| cherry | `#4e1609` / `#f0d1d5` / `#de3838` | `#e5c4c8` / `#462f32` / `#ff646e` |
| sky | `#262d48` / `#cedef5` / `#2d53e5` | `#babee1` / `#282e47` / `#ff646e` |
| solarized | `#586e75` / `#fdf6e3` / `#268bd2` | `#93a1a1` / `#002b36` / `#268bd2` |
| gruvbox | `#3c3836` / `#fbf1c7` / `#076678` | `#ebdbb2` / `#282828` / `#83a598` |
| nord | `#2e3440` / `#eceff4` / `#5e81ac` | `#d8dee9` / `#2e3440` / `#88c0d0` |
| contrast | `#000000` / `#ffffff` / `#4488cc` | `#ffffff` / `#000000` / `#88ccee` |
| sunset | `#423126` / `#fff7f0` / `#fe6b64` | `#f6e1d7` / `#3c2b25` / `#ff9c94` |

13. **形状令牌（零深度、零噪点）**：`--radius-selector 1.9rem`、`--radius-field 0.5rem`、`--radius-box 1rem`、`--size-field 0.25rem`、`--border 1px`、`--depth 0`、`--noise 0`；`*-content` 色由 `tinycolor.mix(color, 黑白, 80)` 派生。来源：themes.ts。**[一手源码] 高**
14. **墨色与纹理**：默认高亮色 `red #f87171 / yellow #facc15 / green #4ade80 / blue #60a5fa / violet #a78bfa`，`highlightOpacity 0.4`；背景纹理 `backgroundOpacity 0.6`、`backgroundSize cover`；TTS 高亮默认 `#808080`。来源：constants.ts。**[一手源码] 高**
15. **页眉页脚与进度**：`headerFooterFontSize 12`、`headerFooterBgOpacity 0.85`、`progressStyle 'fraction'`、`stablePageNumbers true`、`showRemainingTime/Pages false`、`showStickyProgressBar false`、`pageTurnStyle 'push'`、`animated false`（默认**不开**翻页动画）。来源：constants.ts。**[一手源码] 高**
16. **书架与侧栏**：`libraryColumns 6`（移动 3）、`libraryCoverFit 'crop'`、`librarySkeuomorphicCovers false`（拟物封面**默认关**）、`libraryBookDetailsWidth 480`、`sideBarWidth '15%'`（移动 25%）、`notebookWidth '25%'`。来源：constants.ts。**[一手源码] 高**
17. **封面阴影两级 + 拖拽规格**（globals.css）：静止 `box-shadow: 0 1px 3px rgb(0 0 0 / .12)`；提起 `transform: scale(1.04)` + `0 14px 32px rgb(0 0 0 / .22), 0 3px 8px rgb(0 0 0 / .12)`，200ms `cubic-bezier(0.2,0,0,1)`；空位槽 `background: color-mix(in srgb, base-content 7%)`、`border-radius .25rem`；插入线 `opacity .8`；组目标 `base-content 3%` 底 + `20%` 边线，悬停 `70%/7%`。来源：[globals.css](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/styles/globals.css)。**[一手源码] 高**
18. **硬壳书脊渐变（`.book-spine`）**：`linear-gradient(to right, rgba(0,0,0,.02) 0%, rgba(0,0,0,.05) .75%, rgba(255,255,255,.5) 1%, rgba(255,255,255,.6) 1.3%, rgba(255,255,255,.5) 1.4%, rgba(255,255,255,.3) 1.5%, rgba(255,255,255,.3) 2.4%, rgba(0,0,0,.05) 2.7%, rgba(0,0,0,.05) 3.5%, rgba(255,255,255,.3) 4%, rgba(255,255,255,.3) 4.5%, rgba(244,244,244,.1) 5.4%, rgba(244,244,244,.1) 99%, rgba(144,144,144,.2) 100%)`。来源：globals.css（注释注明取自 [varundhawan.com](https://varundhawan.com/blog/2022/01/18/skeuomorphic-book-cover-css)）。**[一手源码 + 社区反馈] 高（数值）/ 中（归属）**
19. **控件与浮层数值**：窗口圆角 `10px`；下拉 `border-radius 14px`、`padding 10px`、`box-shadow 0 2px 5px rgba(0,0,0,.15)`；按钮高度 `--size-field × 12 = 3rem(48px)`、`btn-sm` 字号 `.875rem`；开关宽 `3rem`；菜单 `line-height 1.25rem`；窗口按钮 `24×24` 圆形 + `hover:scale(1.05)` / 200ms；触控命中 `max(100%,44px)`；焦点环 `inset 0 0 0 2px transparent, inset 0 0 0 3px #6396e7`。来源：globals.css。**[一手源码] 高**
20. **导航转场**：`::view-transition` 时长 `0.3s`、`cubic-bezier(0.4,0,0.2,1)`，前进/后退为 `translateX(±30px)` + 淡入淡出；`prefers-reduced-motion` 下降为 `0.15s` 纯淡。来源：globals.css。**[一手源码] 高**
21. **「去材质」总开关**：`[data-eink='true'] [class*='shadow-']{box-shadow:none!important}`、`.no-transitions *{transition:none!important}`、加载器改 `steps(8)` 步进、弹层改 1px 实边、开关改空心旋钮 + 虚线轨道。来源：globals.css。**[一手源码] 高**
22. **数字与滑块**：显式重复 `.tabular-nums{font-variant-numeric:tabular-nums}`（注释：Chromium <119 上 Tailwind 的 `@property` var() 链会使该声明整体失效）；TTS 进度条轨道高 `4px`、圆钮 `12px`。来源：globals.css。**[一手源码] 高**

### C. KOReader（e-ink 侧的档位化参数）

23. **字号档位**：`{12,16,20,22,24,26,28,30,34,38,44}`，默认 **22**；范围 12–44。来源：[defaults.lua](https://raw.githubusercontent.com/koreader/koreader/master/defaults.lua)。**[一手源码] 高**
24. **页边档位**（相对像素）：左右成对 `{5,5}/{10,10}/{15,15}/{20,20}/{30,30}/{50,50}/{70,70}/{100,100}/{140,140}`；上、下各同值单列。来源：defaults.lua。**[一手源码] 高**
25. **行距档位**（百分比）：`70/75/80/85/90/95/100/105/110/115/120/125/130`，默认 **100**；词距档 `{75,50}/{95,75}/{100,90}`；两端对齐时词扩展上限 `0 / 5 / 15%`。来源：defaults.lua。**[一手源码] 高**
26. **点按分区**：菜单 = 顶部 `1/8` 高全宽；设置 = 底部 `1/8`；前进 = 右 `3/4`；后退 = 左 `1/4`；四角各 `1/8 × 1/8`；mini 进度条容器高 `14`。来源：defaults.lua。**[一手源码] 高**

### D. Apple Books（macOS）

27. **外观面板的官方项（Books 8.0 / macOS Tahoe 26）**：进入书后「将指针移到图书顶部」出现**外观按钮**；可调 ①字号（顶部「大」「小」，Control-点按可「还原文本大小」）②页面主题（示例：**原始 / 安静 / 纸张**）③自定义主题（点主题拼贴 → 自定义 → 完成后可「还原主题」）④页面背景（**浅色 / 深色 / 自动**）⑤字体 ⑥粗体文本 ⑦「拖移滑块以调整间距」⑧两端对齐开关 ⑨「允许多栏」开关。来源：[Apple 支持 · 在 Mac 上的「图书」中更改图书的外观](https://support.apple.com/guide/books/ibks8923126d/mac)（页面元数据 `product_version: books, 8.0`、`os_version: macOS Tahoe 26`、`publish_date: 10102025`）。**[官方文档] 高**
28. **书库结构（同一手册）**：侧栏「书库」下有「图书」及其他藏书，**连按**一本书进入阅读。来源同上。**[官方文档] 高**
29. **书架「硬壳」效果的实现方式**：社区作者明确写「受 Apple Books 书架启发……它把每本书变成硬壳精装，是在封面之上叠加一层样式完成的」，并给出上文的 15 色标渐变。来源：[Skeuomorphic book cover in CSS](https://varundhawan.com/blog/2022/01/18/skeuomorphic-book-cover-css)。**[社区反馈] 中** —— **推断**：Apple Books 书架并非 3D 变换，而是「平面封面 + 一条极窄的左书脊高光/压暗带」；右侧 99%→100% 的 `rgba(144,144,144,.2)` 是唯一的边缘压暗。

### E. 微信读书（网页版）

30. **首页信息结构（抓取到的页面文本）**：①「最近热搜」4 条纯文字书名链接；②「大家都在看」= 封面 + 书名 + 作者 + 一行「大家都在读」，带「换一批」；③三个榜单模块（近期热读 / 最近 90 天出版 / 最喜爱），每榜 **1–6 名带序号**，条目为「封面 + 书名 + 作者 + **推荐值 xx.x%**（一位小数）」，末尾「查看全部」；④「传书到手机」「登录」。封面取 CDN 的 `t6_` 缩略图变体。来源：[weread.qq.com](https://weread.qq.com/)。**[官方页面] 中（结构可信，尺寸未取）** —— **推断**：榜单序号 + 推荐值百分比是「不社交的排序表达」，微光明确禁止虚构热度，故只可借「序号化列表」的秩序感，不可借百分比。

### F. 写作类与长尾产品

31. **iA Writer 官方主张**：「Nothing distracts, nothing decorates」；「0.25 seconds — Ready to type」（自述：MacBook Air M2/16GB、macOS 27.2、5 次中位数、Keystroke-Level Model、对比 20 款应用）；AI 改动着色、用户自己的字保持黑白。来源：[ia.net/writer](https://ia.net/writer)。**[官方文档] 高（引述）/ 中（测试方法自述，未复核）**
32. **Panels（iOS/macOS 漫画）**：官网描述的阅读设置面板含 **page layout / brightness / reading direction** 三项；阅读模式为竖向滚动、单页/双页（横屏）、**page curl 翻页动画**、图像滤镜（锐化/去白边）、单指缩放、逐格导航；自述 1.1M+ 下载、4.8/5、30,000+ 评论、20M+ 本。来源：[panels.app](https://panels.app/)。**[官方文档] 中（自述数据）** —— 视觉数值未取到。
33. **Readwise Reader**：官网强调 keyboard-based reading、distraction-free reading、local-first web app；**未取到任何色值/尺寸/主题清单**。来源：[readwise.io/reader](https://readwise.io/reader)。**[官方文档] 低（仅定位）**
34. **BookFusion**：官网强调「clean look」「pages customisation options」「different reading themes」，用户评价中反复出现「clean look regardless of what I'm reading on」；**无具体数值**。来源：[bookfusion.com](https://www.bookfusion.com/)。**[官方文档] 低**
35. **Zotero 7 阅读器**：官方文档仅覆盖批注（解锁/锁定高亮模式、颜色选择器、Show on Page、Show Annotation Colors、隐藏引文）；**阅读外观（字体/行距/页边）官方规格本轮未取到**。来源：[Zotero PDF Reader and Note Editor](https://www.zotero.org/support/pdf_reader)。**[官方文档] 中（范围）/ 未核实（外观）**

---

## 可直接落地的规格：微光可抄的 20 条数值级规则

> 标注 ★ = 高杠杆（成本低、收益高、看起来立刻「高级」）。

### 阅读页几何（依据 foliate-js / Readest）

| # | 规则 | 数值 |
|---|---|---|
| 1 ★ | 页眉/页脚做成**独立栅格带**，不与正文重叠 | 带高 `48px`（可随字号放大为 `2.5em`），正文列居中 |
| 2 ★ | 页眉页脚文字 | `font-size: .75em`、`opacity: .6`、`text-align:center`、`white-space:nowrap`、`text-overflow:ellipsis` |
| 3 ★ | 页眉在**章节首页隐藏**（第 1 页不显示章节名） | `visibility` 由页序号驱动 |
| 4 | 正文列宽上限 | `max-inline-size: 720px`（微光现状 680px，落在其内） |
| 5 | 最多 2 栏、竖屏 1 栏 | `divisor = min(2, ceil(width / 720))` |
| 6 | 栏间距 / 外留白 | `gap = 7% × 容器宽`，容器左右 `padding = gap/2` |
| 7 | 上下最小留白 | `minmax(48px, 1fr)` |
| 8 | 默认页边（Readest） | 上下 `44px`、左右 `16px`；紧凑模式四边 `16px` |
| 9 | 近方屏自动收窄 | 宽高比 0.77–1.3 且宽 >600 时，列宽 × `0.8` |
| 10 | 翻页动画 | `300ms` + `easeOutQuad`（`1-(1-t)²`），非 spring；默认**关闭**，开关开启 |
| 11 | 图片 | `max-height = 列高 - 2×页边`、`object-fit: contain`、`break-inside: avoid` |
| 12 | 断行 | `overflow-wrap: break-word`，**禁用** `anywhere` / `break-all` |

### 排版体例（依据 Readest CJK 覆盖）

| # | 规则 | 数值 |
|---|---|---|
| 13 ★ | 中文默认体例 | `line-height 1.6`、`text-indent 2em`、`段落间距 1em`、`text-align: justify` |
| 14 | 西文默认 | `line-height 1.4`、`text-indent 0`、`段落间距 0.6em`、`hyphens: auto` |
| 15 | 最小字号保护 | `min-font-size 8px`（正文 `max(1rem, 8px)`），防出版商内联字号塌缩 |

### 形状、材质、封面（依据 Readest 主题令牌与 globals.css）

| # | 规则 | 数值 |
|---|---|---|
| 16 ★ | 形状三档 | 控件 `8px`、容器 `16px`、选择器/胶囊 `30px`；`border 1px`；**`depth 0`、`noise 0`** |
| 17 ★ | 封面静止阴影 | `0 1px 3px rgb(0 0 0 / .12)`（唯一允许的封面阴影） |
| 18 | 封面提起（拖拽/聚焦） | `scale(1.04)` + `0 14px 32px rgb(0 0 0/.22), 0 3px 8px rgb(0 0 0/.12)`，200ms `cubic-bezier(.2,0,0,1)` |
| 19 | 拖拽占位与插入线 | 槽底 `base-content 7%`、圆角 `4px`；插入线 `opacity .8` |
| 20 ★ | 可选硬壳书脊（默认关） | 15 色标线性渐变（见发现 18），仅覆盖左侧 ≤5.4% 宽度 |

### 补充（来自 KOReader / Readest 浮层）

- 页边档位化：`5 / 10 / 15 / 20 / 30 / 50 / 70 / 100 / 140`（左右成对、上下单列），用档位而非连续滑块。
- 行距档位化：`70%–130%` 步进 5%。
- 浮层（下拉/命令面板）：圆角 `14px`、`padding 10px`、`box-shadow 0 2px 5px rgba(0,0,0,.15)`——**注意这是「浅而近」的阴影**，与微光现有 `0 8px 24px / 0 10px 28px` 的「远而重」阴影是两种语言；建议菜单类用浅阴影、抽屉类用远阴影。
- 导航转场：`300ms cubic-bezier(.4,0,.2,1)`，位移 `≤30px`；减动时 `150ms` 纯淡。
- 数字：全站显式重复一次 `font-variant-numeric: tabular-nums`（防旧 Chromium 的 var() 失效）。
- 「去材质」总开关：一个属性同时置 `box-shadow:none`、`transition:none`、加载器步进。

---

## 对微光阅读的建议

### P0 立刻做

1. **给阅读面加页眉/页脚带几何**（`web/src/reader.css` + `web/src/reader.ts`）：把现在「固定浮层式」的章节名/进度改为 `48px` 栅格带，文字 `0.75em / opacity .6 / 居中 / ellipsis`，并实现「章节首页不显示页眉」。这同时解决 DESIGN §3.2「页眉用合格 muted 显示章节名」的落点问题——现在它是浮层，带几何后不会与正文争位。
2. **中文默认体例层**（`web/src/reader.ts::syncIframeCssVars` + `crates/desktop/src/app/mod.rs::bridge_theme`）：在既有 `book_style` 布尔之外，按书籍主语言自动给 `line-height 1.6 / text-indent 2em / 段距 1em / justify`，`book_style` 保持为用户显式开关。依据 Readest `DEFAULT_CJK_VIEW_SETTINGS`。
3. **把常驻顶栏进度条改为唤出式**（`web/src/reader.css` 的 `#reading-progress`）：现状是 `position:fixed; block-size:2px` 常驻。Readest 默认 `showStickyProgressBar: false`、进度写在页脚带里。建议默认隐藏，仅在上下缘工具唤出时显示；或降为 `1px` + `ink 6%`，与 DESIGN §3.2「零常驻 chrome」对齐。
4. **形状令牌写入 DESIGN.md §2.2**：控件 `8px` / 容器 `16px` / 胶囊 `30px` / `border 1px` / `depth 0` / `noise 0`，并显式写「纸面 6–8px 不变，容器上限 16px，禁止 >16px」。避免后续被「更圆更柔」带偏。

### P1 值得做

5. **封面阴影两级 + 拖拽反馈**（`crates/desktop/src/app/shelf.rs`）：静止 `0 1px 3px rgb(0 0 0/.12)`；提起 `scale(1.04)` + 双层阴影 + 200ms `cubic-bezier(.2,0,0,1)`；空位槽 `base-content 7%` / 圆角 `4px` / 插入线 `opacity .8`。（shelf.rs 本轮仅读到前 90 行，封面渲染实现位置**未核验**。）
6. **可选「硬壳书脊」开关**（书房主题下，默认关）：直接采用发现 18 的 15 色标渐变，作为「书房」气质的高杠杆细节；DESIGN §3.1「封面无覆盖物」不受影响（渐变是叠加层而非信息覆盖物，但需在规范里写明它是装饰层、可关）。
7. **翻页与转场参数对齐**（`web/src/reader.css` / 导航层）：翻页 `300ms easeOutQuad`（默认关）；页间转场 `300ms cubic-bezier(.4,0,.2,1)`、位移 ≤30px、减动 `150ms` 纯淡。
8. **页边/行距档位化**（排版调音台）：页边 5/10/15/20/30/50，行距 70%–130% 步进 5%（KOReader 档位），替代连续滑块；默认仍取 Readest 的 `44/16`。
9. **浮层阴影分两族**：菜单/命令面板用 `0 2px 5px rgba(0,0,0,.15)`（浅近），抽屉/纸条用现有 `0 8px 24px ink10%`（远）。写进 DESIGN §2.2，避免全站只有一种阴影。
10. **「去材质」总开关**（应用内「低配/墨水屏」档）：一个属性同时关阴影、关过渡、加载器步进（Readest `data-eink` 规则）。可直接复用微光已有的减动通路。

### P2 观察

11. 微信读书的**序号化榜单**（1–6 名 + 封面 + 书名 + 作者）可作为「公版馆分类页」的秩序参考，但**不引入推荐值百分比**（微光禁虚构热度）。
12. Apple Books 的「主题拼贴 + 自定义 + 还原主题」三段式（选主题 → 自定义 → 还原）可作为九套空间画廊的交互参考；微光已有 16:10 预览，缺「还原主题」这一条退路。
13. Readest 的 `librarySkeuomorphicCovers` 默认 **false**——即便开源阅读器也把拟物封面当可选而非默认，说明「平面 + 一条书脊高光」是更稳的默认值。
14. KOReader 的「点按分区」对桌面无意义，但其**档位化**思路对触屏/平板形态的微光仍适用。

---

## 与现有实现的差距

> 「现状」列为本轮**实际读到的代码**（`web/src/reader.css` 前 120 行全文）；书架实现未核验。

| # | 现状（已核实） | 本轮证据 | 差距 / 建议 |
|---|---|---|---|
| 1 | `web/src/reader.css` 无页眉/页脚带几何；章节名与进度靠固定浮层（`#zen-bar` / `#zen-bottom-bar` / `#jump-back` 均为 `position:fixed`） | foliate-js 页眉页脚 = 48px 栅格带、0.75em、opacity .6、居中省略、首页隐藏 | 阅读面缺「带」的概念；建议 P0-1 |
| 2 | `#reading-progress{position:fixed;inset-block-start:0;block-size:2px}`，**常驻** | Readest `showStickyProgressBar:false`，进度在页脚带 | 与 DESIGN §3.2「零常驻 chrome」张力；建议 P0-3 |
| 3 | `--size:19px; --leading:1.85; --width:680px`；`book_style` 为唯一体例开关 | Readest CJK 默认 `1.6 / 2em / 1em / justify` | 缺「中文默认体例」层；建议 P0-2 |
| 4 | 圆角：纸面/按钮 `6–8px`、回退条 `999px`、墨条 `8px` | Readest `--radius-field 8px / --radius-box 16px / --radius-selector 30px / depth 0 / noise 0` | 缺「容器 16px」与「胶囊 30px」两档的显式规定；建议 P0-4 |
| 5 | 阴影两级：`0 8px 24px ink10%`、`0 10px 28px ink14% + 0 1px 4px ink8%`（`#selection-pill` / `#footnote-card` / `#jump-back`） | Readest 菜单 `0 2px 5px rgba(0,0,0,.15)`、封面 `0 1px 3px rgb(0 0 0/.12)` | 现有全是「远而重」；缺「浅近」族与封面专用档；建议 P1-9 |
| 6 | `.pill-action svg{width:14px;height:14px}` | （第二轮已给 Lucide 规范） | 本轮无新证据，维持第二轮结论 |
| 7 | 图标/文字色用 `color-mix(in oklab, var(--ink) N%, transparent)` 表达层级（12%/14%/68%/96%/97%） | Readest 用 `base-content 7%/20%/70%` 表达拖拽态；foliate 页眉用 `opacity .6` | 两种层级语言混用（color-mix vs opacity）；建议在 DESIGN 明确「静态层级用 color-mix、动态/带内文字用 opacity」 |
| 8 | 翻页/转场曲线统一 `cubic-bezier(.22,1,.36,1)`，时长 100–180ms | foliate 翻页 `300ms easeOutQuad`；Readest 导航 `300ms cubic-bezier(.4,0,.2,1)`、位移 30px | 微光缺「翻页」与「导航」两档的独立参数；建议 P1-7 |
| 9 | `#ambient-light` 已改为「有限呼吸」并静止（v2.4 修订），`#paper-vignette` 仅 paper/lantern | Readest `atmosphere-overlay`：`mix-blend-mode:multiply`、`opacity .5`、`transition 700ms` | 方向一致；可借「氛围层只做 multiply、只做 700ms 淡入」这一条写进规范 |
| 10 | 数字：`#zen-pct` / `#zen-remaining` 已用 `tabular-nums` | Readest 显式重复声明以防旧 Chromium var() 失效 | 建议全站加一条未分层的 `.tabular-nums` 兜底（P2） |
| 11 | 书架封面渲染（圆角/阴影/是否拟物）**未核验**（`shelf.rs` 仅读前 90 行） | Readest 封面两级阴影 + `.book-spine` | 落地前需先读 `shelf.rs` 的封面绘制代码 |
| 12 | 未见「去材质」总开关 | Readest `data-eink` 一属性关阴影/过渡/动画 | 建议 P1-10 |

---

## 矛盾与缺口

### 矛盾 / 张力

1. **默认行高**：Readest 西文 `1.4` / CJK `1.6` vs 微光全局 `1.85`（DESIGN §2.3 允许 1.5–2.2）。微光的 1.85 对中文偏松、对西文偏紧；建议按语言分档，而不是继续用单一默认。
2. **页眉显隐**：foliate-js 在章节首页**隐藏**页眉，微光 DESIGN §3.2 要求页眉常显章节名。二者不必然冲突（微光可只在「章节首页」这一页隐藏），但需要显式决策。
3. **圆角上限**：微光「纸面 6–8px、禁 >16px」vs Readest `--radius-box 16px`、下拉 `14px`、窗口 `10px`。取「容器 ≤16px」即可兼容；**但 `--radius-selector 1.9rem(30px)` 的胶囊选择器与微光克制取向冲突**，微光不采用。
4. **封面拟物**：Apple Books 书架用硬壳书脊（社区还原），而 Readest 把同类效果**默认关闭**。说明它是「可选的高级感」而非「高级感的必要条件」。
5. **阴影语言**：Readest 菜单用 `0 2px 5px`（浅近），微光浮层用 `0 8–10px 24–28px`（远重）。两者都对，但**混用会显脏**；必须分族。
6. **微信读书的「推荐值 xx.x%」**：是官方页面上真实存在的表达，但它同时是「热度」的变体；微光禁虚构热度，故只借序号不借百分比。

### 缺口（本轮明确未取到证据）

- **检索能力整体失效**：`web_search` 四次重试全部 Exa 429；无 Parallel/Tavily key；因此**没有任何「搜索发现」型证据**，全部为直接抓取。GitHub REST API 403（改用 `raw.githubusercontent.com` 与 HTML 树回退成功）。
- **完全未核实（无数值级证据）**：Readwise Reader、BookFusion、Zotero 7 阅读器外观、Calibre 7/8 封面墙（`cover_grid.py` 路径 404）、多看阅读、豆瓣阅读、Yomu、Bookwise、Book Track、Shelfie、Oku（JS 渲染）、Fable（403）、Literal（403）、Hardcover（403）、Kinfolk/Substack Reader、Panels 的具体尺寸与色值。
- **Apple Books**：仅取到 macOS 外观面板的**功能项清单**（官方）；iPhone/iPad 版 429；**无任何色值、字号、页边数值**；主题「原始/安静/纸张」的英文原名与色值未核实。
- **微信读书**：只取到网页版首页的**文本结构**；阅读页与书架页的 CSS/尺寸未取到。
- **未做**：任何真机截图测量；本轮数值全部来自源码常量与 CSS 声明，**未在真实窗口上验证渲染结果**。
- **未核验**：微光 `shelf.rs` 封面绘制实现；`web/src/reader.css` 121 行之后的剩余规则。

---

## 来源清单

**一手源码（本轮主力，全部逐字核对）**

- [foliate-js · paginator.js](https://raw.githubusercontent.com/johnfactotum/foliate-js/main/paginator.js) — 页眉页脚 48px 带、0.75em/.6 opacity、首页隐藏页眉、720/1440/2 栏/7% gap、gap 等距数学、300ms easeOutQuad、fraction 公式。
- [Readest · constants.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/services/constants.ts) — 版式/页边/主题/高亮/页眉页脚/书架列数等全部默认值，含 `DEFAULT_CJK_VIEW_SETTINGS`。
- [Readest · config.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/config.ts) — `maxInlineSize 720` / `maxBlockSize 1440` / 近方屏 ×0.8。
- [Readest · themes.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/styles/themes.ts) — 11 套主题 hex、形状令牌（radius/depth/noise/border）、content 色派生规则。
- [Readest · globals.css](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/styles/globals.css) — 封面两级阴影与拖拽、`.book-spine` 渐变、浮层/按钮/开关/焦点环数值、view-transition、e-ink 去材质规则、tabular-nums 兜底。
- [Readest · code-layout.md](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/docs/code-layout.md) — 目录职责（用于定位文件，未引数值）。
- [KOReader · defaults.lua](https://raw.githubusercontent.com/koreader/koreader/master/defaults.lua) — 字号/页边/行距/词距档位、点按分区、mini 进度条高度。

**官方文档 / 官方页面**

- [Apple 支持 · 在 Mac 上的「图书」中更改图书的外观](https://support.apple.com/guide/books/ibks8923126d/mac) — Books 8.0 / macOS Tahoe 26 的外观面板全部项与书库结构。
- [微信读书网页版首页](https://weread.qq.com/) — 热搜/大家都在看/三榜单（序号 + 推荐值一位小数）结构。
- [iA Writer 官网](https://ia.net/writer) — 「nothing decorates」、0.25 秒可打字（自述测试方法）、AI 着色主张。
- [Panels 官网](https://panels.app/) — 阅读设置面板三项、阅读模式与 page curl、自述下载/评分数据。
- [Readwise Reader 官网](https://readwise.io/reader) — 定位与主张（无数值）。
- [BookFusion 官网](https://www.bookfusion.com/) — 定位与用户评价中的「clean look」（无数值）。
- [Zotero · PDF Reader and Note Editor](https://www.zotero.org/support/pdf_reader) — 批注模式与颜色；外观规格未覆盖。

**社区 / 二手**

- [Skeuomorphic book cover in CSS（varundhawan.com）](https://varundhawan.com/blog/2022/01/18/skeuomorphic-book-cover-css) — Apple Books 书架硬壳效果的还原与 15 色标渐变；Readest `.book-spine` 的出处。

**弃用 / 未能取到**

- `https://raw.githubusercontent.com/zotero/zotero/main/scss/_reader.scss`、`scss/reader.scss`、`chrome/skin/default/reader.css` — 均 404，Zotero 阅读器样式路径未定位。
- `https://raw.githubusercontent.com/kovidgoyal/calibre/master/src/calibre/gui2/cover_grid.py` — 404，Calibre 封面墙未核实。
- `hardcover.app` / `literal.club` / `fable.co` — HTTP 403；`oku.club` — JS 渲染；`support.apple.com/guide/books/welcome/iphone` — 429；Apple HIG（materials / layout）— JS 渲染无法抓取。
- `uiskillbook.com` 系列社区 DESIGN.md — 第二轮已用且自述 approximate，本轮不重复引用。
