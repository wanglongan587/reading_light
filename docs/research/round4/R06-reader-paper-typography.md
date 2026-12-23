# R06 · 阅读页的「纸感」与排版：数值与实现（第四轮增量）

> 轮次：Round 4｜专题：正文纸感材质、页眉页脚、版心、图文/脚注/表格/引用/代码、翻页与进度读数
> 口径：**只写本轮新取到的事实、更细的数字、没被覆盖的角度、可直接落地的规格**。不重复 `round3/R01-premium-reading-visual-teardown.md`（foliate 分页几何、Readest 默认值与主题 hex、封面阴影）与 `round3/R08-typography-font-engineering.md`（字体选型、clreq 禁则、`text-spacing-trim`、`chws` 缺陷、子集化流水线）。
> 证据类型：**[官方文档]** 厂商文档 / 标准组织；**[一手源码]** 仓库源码（本轮主力）；**[评测]** 第三方实测；**[社区反馈]** 个人技术文章；**[推断]** 本报告推理。置信度：高/中/低。
> **检索限制（必须先读）**：本轮 `web_search` 的 Exa provider 多次 HTTP 429（免费 MCP 限流），Tavily 未配置 key，`web_search` 仅成功返回 2 组结果。**因此本轮证据以「已知权威 URL 的直接抓取」为主**（MDN / MDN BCD 原始 JSON / Microsoft Learn / Chrome for Developers / WebKit 官方博客 / practicaltypography.com / GitHub raw 源码），外加 1 篇 2026-11-27 的独立实测长文。凡未取到一手源的产品一律写「未核实」，不做补全。**Apple Books、Kindle、多看、微信读书、Readwise Reader、KOReader、iA Writer、Bear、Kinfolk、Substack、Medium、The New Yorker 的「纸感 / 版式」数值本轮一律未取到**（原因见「矛盾与缺口」）。

---

## 摘要（5 条，可执行）

1. **纸纹必须注入 iframe，不能放在宿主层**：`web/src/reader.ts:1402` 把 iframe 内 `body` 的背景写死为不透明的 `var(--glow-paper) !important`，宿主文档里任何 `#paper-grain` 都会被 iframe 挡住。可行路径是「`html` 画纸色 + `body` 透明 + `body::before` 用 `mask` 画墨色颗粒」（Readest 源码注释与 uiCookies 的实现都指向同一结论：纹理层永远在文字之下）。DESIGN §6.3 已把「纸纹」列为**静态**元素（「加载骨架、纸纹、灯光、播放状态图标全部静态」），因此不与 0 FPS 冲突。
2. **`text-wrap: pretty` 在 Chromium 里比想象的窄**：只动段末 4 行，且只修「末行是单个词、且该词宽度 ≤ 栏宽 1/3」的情形；实测 732 个段落布局中 113 个单字末行全部修好，而**另外 610 个没有单字末行的布局里它一个词都没动**。微光正文已全局开启 `pretty`（DESIGN §2.4），但**中文段落末行几乎不可能是「单个词」**，推断它在中文书上基本不生效——需要实测后再决定是否保留或改为按语言分档。
3. **`text-wrap: balance` 在 Chromium 有 6 行悬崖**：第 7 行起**静默回退 greedy**（实测 2–6 行 6/6 生效、7–10 行 0/6），且平衡后 `fit-content` 盒子会留下大片空白（600px 栏宽下平均 190px）。→ 只给章节标题 / 图注用，**永远不要加到正文段落**（实测正文 rag 从 5.8% 恶化到 15.4%）。
4. **翻页动画可以走 View Transitions**：Chrome 111+ 支持，元素作用域 `transitionRoot` 147+ 已在 WebView2 159 基线内；Readest 源码注释**明确写着它的 `curl`（Apple Books 风格卷页）"needs View Transitions"**。这是本轮唯一有一手源码背书的「卷页」实现路线，但微光现行规格把翻页写死为「6% 溶解 ≤ 120ms」（DESIGN §6.3 v2.5 ④），**改它必须修订规格**。
5. **正文元素（图 / 图注 / 表格 / 引用 / 代码 / 脚注号）目前几乎零规格**：`styles()` 只有 `img{max-width:100%}`、`blockquote{1px+1em}`、`code/pre` 换字体三条；`figcaption` 只在书籍体例里被重置缩进。Butterick 给了可直接抄的数值（引用块 web 缩进 2–5em、脚注四条、表格先关边框 + 单元格内边距从 0.03″ 起），Readest 给了三条带 issue 编号的一手规则（表格 `overflow-wrap:break-word` 禁用 `anywhere`、宽表包滚动容器、链接非悬停不下划线）。

---

## 关键发现

### A. 引擎与能力基线（2026-12 复核）

1. **WebView2 Evergreen 稳定版仍是 159.0.4402.55（2026-12-15）**，页面 `updated_at` 为 2026-12-18；上一版 158.0.4370.33（11-21）、157.0.4341.42（11-06）；节奏 2 周；可加载 WebView2 的最低版本仍是 86.0.616.0。**第四轮未出现新稳定版**，因此第三轮 R08 记录的「159 基线」继续有效。来源：[WebView2 Runtime Release Notes](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/)。**[官方文档] 高**
2. **`initial-letter`（首字下沉）Chrome/Edge 110+ 无前缀**，Firefox **不支持**（bug 1223880），Safari 9+ 需 `-webkit-`（iOS 不支持小数值）。语法 `initial-letter: <number> [<integer>]`（占几行 / 下沉几行），作用于 `::first-letter`。来源：[MDN initial-letter](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/initial-letter)（页面最后修改 2026-09-16）、[BCD initial-letter.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/initial-letter.json)。**[官方文档 + 一手数据] 高**
3. **`text-combine-upright`（纵中横）Chrome 48+**（`all` / `none` 均 48+），Firefox 48+、Safari 15.4+。`ruby-position`：Chrome 84+ 支持 `over` / `under`，**`alternate`（88+ 仅 Firefox）与 `inter-character`（仅 Safari 18.2 部分）Chrome 均不支持**。来源：[BCD text-combine-upright.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-combine-upright.json)、[BCD ruby-position.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/ruby-position.json)。**[一手数据] 高**
4. **`orphans` / `widows` Chrome 25+ / Edge 12+，但 Firefox 不支持 `orphans`**；MDN 的示例明确演示的是**多栏（`columns: 3`）片段化**场景——即它们只在分页 / 多栏片段化时生效，滚动连续媒体下无意义。来源：[MDN orphans](https://developer.mozilla.org/en-US/docs/Web/CSS/orphans)（最后修改 2026-09-11）、[BCD orphans.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/orphans.json)。**[官方文档 + 一手数据] 高** —— 微光分页模式若走 CSS 多栏，可用 `orphans:2; widows:2` 抑制段首/段尾孤行；滚动模式不要指望它。
5. **View Transitions API 的一手支持矩阵**：`ViewTransition` / `finished` / `ready` / `skipTransition` / `updateCallbackDone` = **Chrome 111+**、Firefox 144+、Safari 18+；`types` = Chrome 125+ / Firefox 147+ / Safari 18.2+；`waitUntil` = Chrome 144+（实验）；**`transitionRoot`（元素作用域视图过渡）= Chrome 147+**，Firefox / Safari 未支持。来源：[BCD ViewTransition.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/ViewTransition.json)。**[一手数据] 高** —— 159 基线已包含 147，因此「只给正文容器做过渡、不整页快照」在 WebView2 上可行。

### B. `text-wrap` 的真实边界（本轮最硬的一组数字）

6. **Chromium 的 `pretty` 只动段末 4 行**：WebKit 官方博客（2025-04-08）写明「Chromium 只对段落最后四行做调整，专注于避免短末行；并在段末出现连续断词行时调整断词」，而 WebKit 自己的实现是**整段评估 + 改善 rag**。来源：[Better typography with text-wrap pretty（WebKit）](https://webkit.org/blog/16547/better-typography-with-text-wrap-pretty/)。**[官方博客] 高**
7. **Chrome 官方指南（2026-07-24）给出的实现口径**：`balance` 用于标题 / 表头等短块，「算法上限 6–10 行」；`pretty` 用于 `p` / `blockquote` / `li` 等长块，「评估段末若干行（通常是最后四行）」；性能表把 `balance` 标为 **High（二分搜索）**、`pretty` 标为 **Medium（回看）**、默认 `wrap` 标为 Low；并写明 **Chromium 的 `balance` 上限通常是 6 行、Firefox 10 行**，超出即回退标准 `wrap`；`balance` 不改变容器 `inline-size`，会在容器尾部留下空白。来源：[Improve Text Layout and Legibility（Chrome Modern Web Guidance）](https://developer.chrome.com/docs/modern-web-guidance/guides/visual-design/improve-text-layout-and-legibility)。**[官方文档] 高**
8. **独立实测（2026-11-27，Chrome 158 / Edge 158 / Firefox 161，Windows 10 LTSC，i9-13900HX，headless）**：
   - 24 条标题 × 61 个栏宽（240–720px，步进 8px）= 1464 个布局，其中 1144 个多行。greedy 下 **339 个（29.6%）末行只有一个词**；`balance` 降到 **0**；Chrome 的 `pretty` 只修掉 305 个、**留下 34 个**——**被修掉的全部满足「末行宽度 ≤ 栏宽 1/3」（最宽 0.333），留下的全部 > 1/3**（唯一例外是一个两行标题：把词下移会让首行只剩一个词）。
   - 12 段正文 × 61 栏宽 = 732 个布局（723 个多行）。greedy 下 113 个（15.6%）单字末行；Chrome 的 `pretty` **全部修好，且只改了正好这 113 个布局**（rag 从 5.8% 变 6.2%）；在 610 个没有单字末行的布局里**从未移动过任何一个词**。`pretty` 的改动分布在末 2 行（32 个）、末 3 行（37 个）、末 4 行（44 个），末行上一行平均保持栏宽的 89.6%。
   - `balance` 加在正文段落上：rag 从 5.8% 恶化到 **15.4%**，且仍留下 40 个单字末行。
   - **6 行悬崖**：`balance` 在 2–6 行时 6/6 生效，**7–10 行 0/6**，11–16 行 0/6；超出上限后是**整块回退 greedy**，不是「只平衡前六行」。
   - `fit-content` 盒子 + `balance`：600px 栏宽下盒子内沿与最长行之间平均留 **190.1px** 空白（greedy 是 43.3px）；作者试了 `fit-content` / `inline-block` / `display:table` / float / `inline-grid` / `max-content+max-width` 六种写法，**没有一种能让盒子收缩到平衡后的行宽**。
   - 重排成本（1000 个元素改宽度，21 次取中位数）：Chrome 158 段落 greedy **9.095ms** / `pretty` **12.04ms** / `balance` **17.75ms**；Edge 158 为 11.195 / 12.995 / 19.69；Firefox 161 不支持 `pretty`，`balance` 段落 98.68ms。
   - Firefox 161 的 `CSS.supports('text-wrap','pretty')` 为 false，声明被直接丢弃。
   来源：[Balance Stops at Six Lines（Sparelight Studio，2026-11-27）](https://sparelightstudio.com/posts/text-wrap/)。**[评测] 高（方法与数字逐项公开，含可复跑脚本）**
9. **推断（需实测）**：中文段落末行通常有 2–6 个汉字加标点，**不满足 Chromium `pretty` 的「单个词且 ≤ 1/3 栏宽」触发条件**，因此微光中文正文开 `pretty` 很可能**零效果**（只是白付 33% 的重排成本）。验证方法：取 20 个中文段落，用 `Range.getClientRects()` 逐词分行，比较开 / 关 `pretty` 的每行词序列是否完全一致。

### C. 纸感材质：实现位置与一手数值

10. **纹理必须画在内容之下**：uiCookies 的纸纹实现把 feTurbulence 作为 **mask** 画在 `::before` 上（`z-index:-1` + 父元素 `isolation:isolate`），并把理由写进注释——「图案画在 `::before`、内容之下，所以 `--bp-opacity` 只淡化图案、**绝不淡化上面的文字**」。三档实测参数：**paper** = 底色 `radial-gradient(130% 100% at 50% 0%, #fdfaf3 50%, #efe4cf)`、纹理色 `#6b4f1d`、tile **160px**、opacity **.32**；**noise** = tile 140px / opacity .22；**grain** = tile 120px / opacity .3。纹理是内联 data URI 的 SVG feTurbulence，**无图片请求**。来源：[Subtle UI Background Textures in CSS（uiCookies，2026-10-16）](https://uicookies.com/snippets/subtle-ui-background-textures/)。**[社区反馈] 中** —— 注意 .22–.32 是给 hero 卡片用的强度，**正文阅读面不能照抄**（本报告给 3–5% 的建议值属推断）。
11. **Readest 的同款判断（一手源码注释）**：深色模式下它把 `body.theme-dark` 强制 `background-color: transparent !important`，注释解释「深色页面填充由分页容器 / 阅读器栅格单元提供，而**不透明的 body 会盖住宿主背景纹理**；且 foliate 每节只捕获一次 `docBackground`，所以 body 必须保持透明」。来源：[readest · style.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/style.ts)。**[一手源码] 高** —— 这正是微光需要的结构（`html` 画纸 + `body` 透明），也说明「宿主层纹理」这条路的正确接法。
12. **feTurbulence 的可用参数面**（用于自研纸纹）：`type` / `baseFrequency` / `numOctaves` / `seed` / `stitchTiles`；`stitchTiles` 是让 tile **无缝平铺**的关键。来源：[MDN feTurbulence](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence)（最后修改 2026-12-01）。**[官方文档] 高** —— 具体频率 / 八度取值属本报告推断（见规格表），必须实拍验收。
13. **DESIGN 已经给纸纹留了位置**：§6.3「加载骨架、**纸纹**、灯光、播放状态图标全部静态」；§2.2「仅装订侧一条浅阴影，外侧页角静态暖晕，均在文字区外、强度 ≤ 4%，强制颜色下移除」；§2.2 v2.5「去材质总开关」目前**只覆盖原生封面**（`shelf.rs::cover_materials()`），**没有覆盖正文 WebView 的 `#paper-vignette` / `#ambient-light`**（`web/src/reader.css:41` / `:50`）。来源：本轮只读复核 `DESIGN.md` §2.2 / §6.3 与 `web/src/reader.css`。**[一手源码] 高**

### D. 排版数值（Butterick，本轮逐页抓取）

14. **行宽 45–90 字符（含空格）**，或「一行能放下 2–3 个字母表」（作者给的 `abcdefghijklmnopqrstuvwxyz` ×2.31 判据）。来源：[Line length](https://practicaltypography.com/line-length.html)。**[官方文档] 高**
15. **行距 120–145%**（作者自评：110% 太紧、135% 合适、170% 太松）；CSS 用无单位 `line-height`。来源：[Line spacing](https://practicaltypography.com/line-spacing.html)。**[官方文档] 高**
16. **页边**：12pt 时左右 1.5–2.0″ 才能得到舒适行宽；**底边比顶边大约 0.25″，否则版心看起来在下垂**；不对称版式左右差至少 1″ 才显得是有意为之；8.5″×11″ 上四边 2.23″ 可让版心接近黄金比例 1.618:1。**作者的核心主张是「先定行宽，页边会自己变大」**。来源：[Page margins](https://practicaltypography.com/page-margins.html)。**[官方文档] 高**
17. **引用块**：略减字号与行距；左缩进半英寸到一英寸（**web 上约 2–5em**），右侧可选同量；缩进要「大到能被注意到，但不能大到让行宽过短」；**段末不要加引号（冗余）**。来源：[Block quotations](https://practicaltypography.com/block-quotations.html)。**[官方文档] 高**
18. **脚注四条**（作者明说默认排版有四个缺陷）：① **删掉脚注分隔线，改用额外留白**（续页分隔线可保留）；② 正文里的引用号虽然小而高，但要**足够显眼**——不够就加粗或换无衬线；③ **脚注自己的编号不必缩小**，与脚注正文同号即可；④ 脚注用**负首行缩进**，让编号挂到版心左缘，其余各行统一缩进。来源：[Footnotes](https://practicaltypography.com/footnotes.html)。**[官方文档] 高**
19. **表格**：先**关掉所有单元格边框**再按需加回（文字本身会形成隐含栅格，边框只会显脏）；**单元格内边距从 0.03″ 起、每次 +0.01″**（默认太紧），且上下可以比左右大；CSS 用 `td{padding}`；也可用 CSS Grid 替代 table 标记。来源：[Tables](https://practicaltypography.com/tables.html)。**[官方文档] 高**

### E. Readest 的一手规则（本轮新抓到的三条 + 翻页 / 竖排类型）

20. **翻页风格枚举与实现依赖**：`export type PageTurnStyle = 'push' | 'slide' | 'curl' | 'flip'`，源码注释逐字写着：「`'push'` 平移整条；`'slide'` 与 `'curl'` 把旧页叠在仍在进入的新页之上（**Apple Books 风格，需要 View Transitions**）；`'flip'` 把整张纸沿书脊掀起」。默认 `pageTurnStyle: 'push'`、`animated: false`。来源：[readest · types/book.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/types/book.ts)、[constants.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/services/constants.ts)。**[一手源码] 高**
21. **竖排是既有能力**：`export type WritingMode = 'auto' | 'horizontal-tb' | 'horizontal-rl' | 'vertical-rl'`（**没有 `vertical-lr`**），`BookLayout` 另有 `vertical: boolean` 与 `rtl: boolean`；`style.ts` 在 `html, body` 上写 `writing-mode: ${writingMode} !important`（`auto` 时不写）。来源：同上两个文件。**[一手源码] 高** —— 微光若做竖排，方向只能是 `vertical-rl`，且要重做翻页方向、页边色标、选区几何与版心定义。
22. **深色主题图片的三条滤镜（一手数值）**（`utils/imageBackground.ts`）：
   - **白底透明化**：`<feComponentTransfer>` 三个通道都用 `type="linear" slope="255" intercept="-244"`，配合 `feColorMatrix` 把 alpha 设为 `R+G+B-2`，再用 `feComposite operator="out"` —— 只有**三通道都 ≥ 245** 的像素变透明，其余颜色与既有 alpha 保留。
   - **单色图「墨色化」**（外字 / 行内字形 / 线条图）：墨量 = `1 − min(R,G,B)`，系数 **1.0418**（即 ≥245 的通道视作纸）；着色矩阵保留像素自身色度（`0.7010 −0.5870 −0.1140` 一行），再把墨色合成进 alpha。
   - **反色后文字发虚**：反色页面的白字抗锯齿比原生白字弱，用 `x ** 0.83` 的 gamma 表提亮（`x ≤ 0.1` 保持原值，`0.1–0.25` 线性过渡），使反色文字与原生白字相差在几个色阶内。
   - 另有 `filter: grayscale(100%) contrast(1.2) brightness(1.2)`（深色 + 覆盖书籍颜色 + 不反色时）与 `mix-blend-mode: multiply` / `screen` 的组合。
   来源：[readest · imageBackground.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/imageBackground.ts)、[style.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/style.ts)。**[一手源码] 高** —— 微光目前对深色主题图片**零处理**。
23. **表格 / 链接 / 代码的三条一手规则**（`style.ts`）：`td, th { overflow-wrap: break-word }`（注释：**禁用 `anywhere`**，因为它把每个单元格的 min-content 压到单字符，自动表格布局会把最宽列吃掉并把短标签列撕成字母堆，issue #5681）；`table:has(> colgroup) { table-layout: fixed }`；过宽的表包进 `overflow:auto; max-width:100%; touch-action: pan-x pan-y` 的滚动容器（issue #4029 / #4391）；`a:any-link:where(:not(:hover)) { text-decoration: none }`（e-ink 下才 `underline`）；深色下 `code` 用 `color-mix(in srgb, bg 90%, #000)` 作底。来源：[style.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/style.ts)。**[一手源码] 高**
24. **进度 / 页眉页脚的可选维度**：`progressStyle: 'percentage' | 'fraction' | 'reference'`（`reference` 配 `referencePageCount`）、`stablePageNumbers`、`showRemainingTime` / `showRemainingPages` / `showCurrentTime` / `showCurrentBatteryStatus`、`solidScrolledFooter`（滚动模式也保留页脚带）、`headerFooterFontSize: 12` / `headerFooterBgOpacity: 0.85`。另有**阅读标尺**：`readingRulerStyle: 'band' | 'line'`、`readingRulerLines: 2`、`readingRulerPosition: 33`（%）、`readingRulerOpacity: 0.5`、`readingRulerLineThickness: 2`。来源：[constants.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/services/constants.ts)、[types/book.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/types/book.ts)。**[一手源码] 高**
25. **阅读速度常数无外部来源**：`web/src/reader.ts:1319-1320` 写死 `CJK_CHARS_PER_MINUTE=300` / `LATIN_WORDS_PER_MINUTE=220`，用于「本章约 N 分钟」。Readest 侧有 `SIZE_PER_LOC = 1500` / `SIZE_PER_TIME_UNIT = 1600` 两个常量（**用途本轮未核实**）。来源：本轮只读复核 + constants.ts。**[一手源码 + 推断] 中**

---

## 可直接落地的规格

### A. 纸感与排版规格表 v2

> 标注 ★ = 高杠杆（成本低、立刻可见）。所有数值都落在 DESIGN 硬约束内：圆角 6–8px、结构线 = `text` 12% / 1px、每套空间只有一个强调色、材质强度 ≤ 4%、静止态 0 FPS、动效只动 `transform` / `opacity` / `clip-path`。

#### A1. 纸张材质（四层，全部静态）

| 层 | 落点 | 参数 | 强度 / 上限 | 默认 |
|---|---|---|---|---|
| ★ 纸色 | iframe `html` 背景 | `background-color: var(--glow-paper)`；`body` 改 `transparent` | — | 开 |
| ★ 颗粒 | iframe `body::before`（`position:fixed; inset:0; z-index:-1`） | 自研 SVG data URI：`feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" stitchTiles="stitch" seed="7"` → `feColorMatrix` 把 RGB 归零、alpha 取灰度；用 **mask** 画 `background-color: var(--glow-ink)`；tile `180px` | 亮色 `opacity .035`、暗色 `.05`（**≤ 4% 材质口径的延伸，推断，需实拍**） | 开 |
| 纤维（可选） | 同上，第二条 mask | `baseFrequency="0.012 0.85"`（横向各向异性）、`numOctaves="1"`、tile `320px 120px` | `opacity .02`；**默认关**（脏的风险高于收益） | 关 |
| 装订侧浅阴影 | 宿主 `#gutter`（仅分页双页） | 居中 48px 宽的对称渐变带，峰值 `color-mix(in oklab, var(--ink) 4%, transparent)` | **≤ 4%**（DESIGN §2.2 明文）；必须落在栏间距内、在文字区外 | 分页双页时开 |
| 既有暖晕 / 台灯 | 宿主 `#paper-vignette` / `#ambient-light`（`reader.css:41` / `:50`） | 维持现状；**建议纳入「去材质总开关」**（`data-reduced-motion="yes"` 或 `GLOW_EINK` 时整层 `display:none`） | 现状 `rgba(138,94,59,.035)` / `inset 0 0 42px rgba(8,6,14,.14)` | 维持 |

**禁则（纸感）**：纹理层**不得**位于文字之上（否则改对比度）；不得用 `mix-blend-mode` 把纹理叠在文字上；不得在 1x DPR 下产生单像素闪点（`baseFrequency ≤ 0.9`、tile ≥ 160px）；不得出现可见的 tile 重复图案（验收：200% 放大截图看不出周期）；暗色主题不得因此变成「纯黑底」；纹理**不得**参与任何动画（0 FPS）。

#### A2. 页眉 / 页脚带（宿主层，不进 iframe，不占 CFI）

| 项 | 规格 | 依据 |
|---|---|---|
| 带高 | 上 `44px`、下 `52px`（**下带上边距比上带多 8px**，屏幕折算 Butterick 的「底边比顶边大 0.25″」，推断） | 发现 16 |
| 文字 | `font-size: .75em`（跟随 `theme.font_size`，宿主层需自己算）、`opacity .6`、居中、`white-space:nowrap; text-overflow:ellipsis` | R01 已记 foliate 数值，本轮补充「宿主层需自算字号」 |
| 章节首页 | 页眉隐藏（页序号 = 1 时 `visibility:hidden`） | R01 已记 |
| 页脚内容 | **只有一处进度**（DESIGN §3.2）：默认「页码 fraction」+ `tabular-nums`；可选「当前时间」；**不显示百分比第二处** | DESIGN §3.2 / §5.2 |
| 剩余时间 | 只在边缘唤出的专注底栏（现状 `#zen-remaining`），不进页脚带 | DESIGN §3.2 |
| 与既有浮层的避让 | 页脚带必须让开 `#tts-bar`（bottom 16px）、`#jump-back`（bottom 64px）、`#zen-bottom-bar`（bottom 14px） | `reader.css` 现状 |
| 首屏预算 | 页眉章节名 + 页脚一处进度**已计入** §1.2「书页 4 项」的正文项，**不新增项** | DESIGN §1.2 |

#### A3. 版心、页边与行宽

| 项 | 现状 | v2 建议 | 依据 |
|---|---|---|---|
| 正文 `padding` | `28px 36px`（`reader.ts:1402`） | 上 `32px` / 下 `40px` / 左右 `36px`（**下 > 上 8px**） | 发现 16 |
| 版心 | `max-width: min(var(--glow-width), 44em)` | 维持。**新算式**：44em ≈ 44 个汉字；按 Newsreader 平均步进 ≈ 0.48em 估算，44em ≈ **88–92 个拉丁字符**，恰好同时是 Butterick 的 90 字符上限与 clreq 的 48 字上限之内 → **44em 这个上限对两种语言都成立**（推断，需用 `Range` 实测步进） | 发现 14 + R08 |
| 行距 | 1.85（DESIGN §2.3，范围 1.5–2.2） | 维持。注：Butterick 的 120–145% 是**西文**口径，1.85 = 185% 属「太松」区；中文 1.85 是既有品牌决定，**不改**，但需在规范里写明「1.85 是中文口径，西文书可由读者调到 1.5–1.6」 | 发现 15 |
| 断行 | `overflow-wrap:break-word` + `text-wrap:pretty` | 维持 `break-word`；**`pretty` 需实测中文是否生效**（发现 9），若零效果则按语言分档：`html[lang^="en"]` 开、中文关 | 发现 6–9 |
| 标题 | `h1 1.35em/500`、`h2 1.2em` | 加 `text-wrap: balance`（**仅标题 / 图注**，正文禁用）+ `text-box: trim-both cap alphabetic`（R08 已记 Chrome 133+ 限制） | 发现 7、8 |
| 孤行 / 寡行 | 无 | 分页（多栏）模式下 `p{orphans:2; widows:2}`；滚动模式无效，不写 | 发现 4 |

#### A4. 正文元素（当前几乎空白）

| 元素 | v2 规格 | 依据 |
|---|---|---|
| `figure` | `margin-block: 1.6em`；`break-inside: avoid`；分页模式下 `max-height: calc(100vh - 2 * var(--glow-pad-y))`、`object-fit: contain` | R01 已记 foliate 图片约束 |
| `img` | 维持 `max-width:100%; height:auto`；加 `break-inside: avoid`；深色主题见 A6 | 现状 + R01 |
| `figcaption` | `font-size: .82em`、`line-height: 1.5`、`color: color-mix(in oklab, var(--glow-ink) 68%, transparent)`、`margin-block-start: .5em`、`text-align: center`、`text-wrap: balance`、`max-inline-size: 34em`（**建议值，推断**） | 推断（Butterick 的「辅助信息略减字号与行距」口径 + §2.2 的 12% 结构线体系） |
| `blockquote` | 左缩进 **`2em`**（现 1em）、`border-inline-start: 1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent)` 维持、`margin-block: 1.2em`、**字号不动**（避免与 §2.4「不改字号」冲突）、段末引号由出版商决定不干预 | 发现 17 |
| `pre` | `overflow-x: auto`、`padding: 12px 14px`、`border-radius: 6px`、`background: color-mix(in oklab, var(--glow-ink) 4%, transparent)`、`font-size: .86em`、`line-height: 1.55`、`tab-size: 2`、`-webkit-overflow-scrolling: touch` | §7.2「保留 pre/code/blockquote 的可读背景」+ 推断 |
| `code`（行内） | `font-size: .9em`、`padding: 0 .2em`、`border-radius: 4px`（**注意：圆角下限 6px 是「纸面/容器」口径，行内 4px 属例外，需在 §2.2 记一笔**） | 推断 |
| `table` | `border-collapse: collapse; width: 100%; margin-block: 1.4em`；`td, th { padding: 6px 10px; overflow-wrap: break-word }`；**只画横向结构线**（`border-block-end: 1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent)`），`thead` 下缘同样 1px；`table:has(> colgroup){ table-layout: fixed }`；过宽时包滚动容器 | 发现 19、23 |
| 数字单元格 | `td { font-variant-numeric: tabular-nums }`（仅数字列需要时加类） | DESIGN §2.3 |
| `a` | 非悬停时 `text-decoration: none`，悬停 / 聚焦时 `underline` + `text-underline-offset: .18em`；EPUB 脚注锚点（`a[href^="#"]`）用 `color: var(--glow-ink)` + 上标样式，不占用强调色 | 发现 23 |
| `sup` / 脚注引用号 | `font-size: .72em`、`line-height: 0`、`vertical-align: baseline`、`position: relative; top: -.45em`、`font-weight: 500`（Butterick：不够显眼就加粗）；**脚注正文里的编号不缩小** | 发现 18 |
| `hr` | `border: 0; border-block-start: 1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent); margin-block: 2em` | §2.2 |
| `ruby` / `rt` | `ruby-position: over`（Chrome 84+）；`rt { font-size: .5em; color: color-mix(in oklab, var(--glow-ink) 68%, transparent) }` | 发现 3 |
| 首字下沉 | `html[lang^="en"] .chapter-first::first-letter { initial-letter: 3 3; }`（**仅英文书章节首段**，中文不开） | 发现 2 + 推断 |

#### A5. 翻页动画与帧预算

| 档 | 现状 | v2 建议 | 需修订 |
|---|---|---|---|
| 默认（分页） | `#reader.page-settling{opacity:.94}` + 60ms 释放，整段 ≤ 120ms（`reader.css:36-39`） | **P1 实验**：`document.startViewTransition()` 只包正文容器；`::view-transition-old(root)` / `-new(root)` 用 `translateX(±24px)` + `opacity`，进入 `140ms var(--ease-move)`、退出 `100ms var(--ease-exit)`；失败或不支持时**回落到现有 6% 溶解** | **是**：DESIGN §6.3 v2.5 ④ 写死「6% 溶解 ≤ 120ms」 |
| 减动 | ≤ 100ms 溶解 | VT 关闭，只留 ≤ 100ms 淡入；位移与缩放全部取消 | 否 |
| 帧预算 | 未定义 | 单帧 ≤ 16.7ms；VT 快照阶段（`ready` 之前）**必须实测**，超过 8ms 就回落；过渡结束后必须注销，静止态 0 FPS 断言不变 | 需在 §6.3 补一条验收 |
| 滚动模式 | 无翻页 | 不做 VT | 否 |

#### A6. 深色主题图片

| 场景 | v2 建议 | 依据 |
|---|---|---|
| 照片 / 彩色插图 | `html[data-dark="yes"] img { filter: brightness(.88) contrast(1.04) }`（**只降亮，不反色**；反色会破坏插图语义） | 推断 + 发现 22 |
| 线条图 / 外字（单色） | 走「墨色化」：alpha = `1 − min(R,G,B)`（系数 1.0418），前景取 `var(--glow-ink)`；成本中，作为 P2 | 发现 22 |
| 白底插图 | 可选「白底透明化」（三通道 ≥ 245 才透明），默认关 | 发现 22 |
| 强制颜色 | 全部滤镜关闭 | §2.2 |

---

### B. 可直接粘贴的 CSS

#### B1. 注入 iframe 的增量（加进 `web/src/reader.ts` 的 `styles()`，约 1399–1428 行）

```css
/* —— 纸感：html 画纸、body 透明、颗粒画在文字之下 —— */
html{
  background-color:var(--glow-paper) !important;   /* 原为 background 简写，会重置 image */
}
body{ background:transparent !important; }         /* 原为 var(--glow-paper) !important */
body::before{
  content:"";position:fixed;inset:0;z-index:-1;pointer-events:none;
  background-color:var(--glow-ink);
  opacity:.035;                                     /* 暗色由 html[data-dark="yes"] 提到 .05 */
  -webkit-mask:var(--glow-grain) 0 0/180px 180px repeat;
          mask:var(--glow-grain) 0 0/180px 180px repeat;
}
html[data-dark="yes"] body::before{opacity:.05}
html[data-grain="off"] body::before{content:none}
/* 自研纸纹（无第三方素材；stitchTiles 保证无缝平铺） */
html{
  --glow-grain:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='g' x='0' y='0' width='100%25' height='100%25'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.8' numOctaves='2' stitchTiles='stitch' seed='7'/%3E%3CfeColorMatrix type='matrix' values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0.33 0.33 0.33 0 0'/%3E%3C/filter%3E%3Crect width='180' height='180' filter='url(%23g)'/%3E%3C/svg%3E");
}

/* —— 断行与孤行 —— */
body{ word-break:normal; }
html[data-glow-mode="paginated"] p{ orphans:2; widows:2; }   /* 仅分页/多栏生效 */
html[lang^="en"] p{ hyphens:auto; hyphenate-limit-chars:8 4 4; }  /* R08 已给 */

/* —— 标题与图注：平衡断行（正文禁用） —— */
h1,h2,h3,h4,figcaption{ text-wrap:balance; }

/* —— 图与图注 —— */
figure{ margin-block:1.6em; break-inside:avoid; }
img{ break-inside:avoid; }
figcaption{
  font-size:.82em; line-height:1.5; text-align:center;
  color:color-mix(in oklab, var(--glow-ink) 68%, transparent);
  margin-block-start:.5em; max-inline-size:34em; margin-inline:auto;
}

/* —— 引用块：缩进 2em（Butterick web 口径 2–5em），字号不动 —— */
blockquote{ margin-block:1.2em; padding-inline-start:2em; }

/* —— 代码 —— */
pre{
  overflow-x:auto; padding:12px 14px; border-radius:6px;
  background:color-mix(in oklab, var(--glow-ink) 4%, transparent);
  font-size:.86em; line-height:1.55; tab-size:2;
}
code{ font-size:.9em; padding:0 .2em; border-radius:4px; }

/* —— 表格：先关边框，只留 1px / 12% 横向结构线 —— */
table{ border-collapse:collapse; width:100%; margin-block:1.4em; }
table:has(> colgroup){ table-layout:fixed; }
td,th{ padding:6px 10px; overflow-wrap:break-word; }
th,td{ border-block-end:1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent); }
thead th{ border-block-end:1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent); }
td{ font-variant-numeric:tabular-nums; }

/* —— 链接与脚注引用号 —— */
a:any-link:where(:not(:hover)){ text-decoration:none; }
a:any-link:hover,a:any-link:focus-visible{ text-decoration:underline; text-underline-offset:.18em; }
sup{
  font-size:.72em; line-height:0; vertical-align:baseline;
  position:relative; top:-.45em; font-weight:500;
}

/* —— 分隔线 —— */
hr{ border:0; border-block-start:1px solid color-mix(in oklab, var(--glow-ink) 12%, transparent); margin-block:2em; }

/* —— 拼音 / 注释 —— */
ruby-position:over;
rt{ font-size:.5em; color:color-mix(in oklab, var(--glow-ink) 68%, transparent); }

/* —— 首字下沉：仅英文书 —— */
html[lang^="en"] .chapter-first::first-letter{ initial-letter:3 3; }

/* —— 深色主题图片：只降亮，不反色 —— */
html[data-dark="yes"] img{ filter:brightness(.88) contrast(1.04); }
```

> **注入顺序与特异性**：出版商 CSS 常带 `!important`；Readest 的做法是用 `:where()` 把自己的规则降到零特异性、让书籍样式赢，只在用户显式「覆盖」时才加 `!important`。微光现有 `styles()` 全量 `!important`（`reader.ts:1401-1425`），新增规则**建议同样保持**（现状即「微光覆盖书籍」），但要在规范里写明这是有意的单向覆盖。

#### B2. 宿主 `web/src/reader.css` 的增量

```css
/* 装订侧浅阴影（仅分页双页；≤ 4%，落在栏间距内、文字区外） */
#gutter{position:fixed;inset-block:0;inset-inline-start:50%;inline-size:48px;
  margin-inline-start:-24px;pointer-events:none;z-index:24;opacity:0}
html[data-spread="two"] #gutter{opacity:1;
  background:linear-gradient(to right,transparent,
    color-mix(in oklab,var(--ink) 4%,transparent) 46%,
    color-mix(in oklab,var(--ink) 4%,transparent) 54%,transparent)}

/* 去材质总开关：把正文面的纸感层也纳入（现状只覆盖原生封面） */
html[data-reduced-motion="yes"] #paper-vignette,
html[data-reduced-motion="yes"] #ambient-light,
html[data-eink="yes"] #paper-vignette,
html[data-eink="yes"] #ambient-light,
html[data-grain="off"] #gutter{display:none}

/* 页眉 / 页脚带（宿主层，不进 iframe，不影响 CFI） */
#running-head,#running-foot{position:fixed;inset-inline:0;z-index:27;
  display:flex;align-items:center;justify-content:center;pointer-events:none;
  font-size:calc(var(--size) * .75);color:var(--ink);opacity:.6;
  white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#running-head{inset-block-start:0;block-size:44px}
#running-foot{inset-block-end:0;block-size:52px;font-variant-numeric:tabular-nums}
#running-head[data-first-page="yes"]{visibility:hidden}
```

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 ★ | **墨色纸纹层** | `html` 画纸 + `body` 透明 + `body::before` 用自研 feTurbulence mask 画 3.5% 墨色颗粒，纹理永远在文字之下 | `web/src/reader.ts` `styles()`（约 1399–1428）+ `syncIframeCssVars()`（1384）；宿主 `reader.css` 加 `data-grain` 开关 | 小 | ① mask 层在窗口缩放时重栅格（需实测）；② 200% 放大可能出现 tile 周期；③ 暗色下提亮颗粒可能显脏 | **否**（§6.3 已写「纸纹全部静态」）；但「去材质总开关覆盖正文纸感层」建议补进 §2.2 v2.5 | 中（结构有一手源码背书，强度值属推断） |
| 2 ★ | **页眉 / 页脚带几何** | 把现在靠浮层的章节名 / 进度改成 44/52px 的独立带，页眉在章节首页隐藏，页脚只有一处进度且用 `tabular-nums` | 宿主 `web/src/reader.css` + `reader.ts`（新增两个节点与页序号判断） | 中 | 与 `#tts-bar`（bottom 16px）、`#jump-back`（bottom 64px）、`#zen-bottom-bar`（bottom 14px）争位；宿主层字号要自己跟随 `theme.font_size` | **否**（§1.2 已把「正文含页眉章节名、单处页脚章节进度」计入书页 4 项） | 高（几何数值来自 R01 已核的 foliate 源码，本轮补 Butterick 的下 > 上与避让清单） |
| 3 ★ | **正文元素规格包** | 给 `figure/figcaption/table/pre/code/blockquote/sup/hr/ruby` 一套带数值的规则，表格只留 1px 12% 横线、引用块缩进 2em、脚注引用号加粗上标 | `web/src/reader.ts` `styles()` | 小 | ① 与出版商 CSS 的 `!important` 冲突（保持现有单向覆盖策略）；② `code` 行内圆角 4px 低于「6–8px」下限，需在 §2.2 记例外；③ 表格加 `padding` 会改变分页断点 → 需重跑 CFI 回归 | **部分**：行内 `code` 4px 圆角需 §2.2 记一笔；其余不需 | 高（Butterick 逐页 + Readest 三条带 issue 编号的一手规则） |
| 4 | **View Transitions 翻页** | 分页模式用 `document.startViewTransition()` 做 ≤ 24px 位移 + 淡入（140ms / 100ms），失败回落现有 6% 溶解 | `web/src/reader.ts` `triggerPageTransition()` + `reader.css` | 中 | ① 快照阶段成本未知（正文容器含 1–2 个 iframe）；② 与 epub.js 内部列位移的时序；③ 减动回落路径必须先写好；④ 0 FPS 断言要重新验收 | **是**：DESIGN §6.3 v2.5 ④「翻页 settle 默认档 6% 溶解 ≤ 120ms」必须改写，并补一条帧预算验收 | 中（Readest 源码注释证明 `curl` 依赖 View Transitions；微光自身未实测） |
| 5 | **读数与图像可读性补丁** | 剩余时间改用**读者自己的历史速度**自校准（复用已有「静读计时」，本地计算不外发）；深色主题图片只降亮不反色 | `web/src/reader.ts`（`estimateReadingMinutes` 1319–1330）+ `styles()` | 小 | ① 自校准需要可靠的在读时长信号（静读计时是否含离开时间需核）；② `brightness(.88)` 对已偏暗的插图会过暗，需按亮度分档或只对亮图生效 | **否** | 中（图片滤镜数值有一手源码；自校准方案属推断） |

---

## 与现有实现的差距

> 「现状」列为本轮**实际读到**的代码。`reader.css` 为「一规则一行」的压缩风格，行号按本轮读取顺序；`reader.ts` 行号按本轮读取（`styles()` 在 1399–1428，`syncIframeCssVars()` 在 1384–1396，`syncIframeFont()` 在 1751）。

| # | 现状（已核实） | 本轮证据 | 差距 / 建议 |
|---|---|---|---|
| 1 | `reader.ts:1402` `body` 写 `background: var(--glow-paper) !important`；宿主层任何纸纹都会被 iframe 挡住 | Readest `style.ts` 注释「不透明 body 会盖住宿主背景纹理」+ uiCookies「图案画在内容之下」 | **纸纹无法在宿主层实现**；必须改成 `html` 画纸 + `body` 透明（候选 1） |
| 2 | 无任何纸纹 / 纤维层 | DESIGN §6.3 已把「纸纹」列为静态元素 | 纸感完全缺失（候选 1） |
| 3 | 无页眉 / 页脚带几何；章节名与进度靠 `#zen-bar` / `#zen-bottom-bar`（`position:fixed`，仅专注态）+ `#reading-progress` | foliate 48px 带（R01）+ Butterick 下 > 上 | 缺「带」的概念（候选 2） |
| 4 | `styles()` 只有 `img{max-width:100%;height:auto}`（`reader.ts:1411`） | foliate 图片约束（R01） | 缺 `break-inside: avoid`、分页下的 `max-height`、`object-fit` |
| 5 | `figcaption` 只在书籍体例里被重置缩进（`reader.ts:1422`），无字号 / 颜色 / 对齐 | Butterick 辅助信息口径 | 图注零规格（候选 3） |
| 6 | `blockquote` 只有 `1px 12%` 左边线 + `padding-inline-start: 1em`（`reader.ts:1414`） | Butterick：web 上 2–5em | 缩进不足 1/2（候选 3） |
| 7 | `code, pre, kbd, samp` 只换字体（`reader.ts:1413`），无背景 / 内边距 / 圆角 / 横向滚动 | DESIGN §7.2「保留 pre/code/blockquote 的可读背景」 | `pre` 溢出时无滚动容器（候选 3） |
| 8 | 无任何 `table` / `td` / `th` 规则 | Butterick 表格三条 + Readest 三条一手规则 | 表格零规格；出版商表格会带满边框（候选 3） |
| 9 | `a` 只有 `color: var(--glow-accent)`（`reader.ts:1412`），未处理下划线 | Readest `a:any-link:where(:not(:hover)){text-decoration:none}` | EPUB 链接默认全下划线，视觉噪声大（候选 3） |
| 10 | 无 `sup` / 脚注引用号规则 | Butterick 脚注四条 | 引用号不显眼、脚注卡 `#fn-note` 仍带 `border-top` 分隔线（Butterick 建议改留白） |
| 11 | 无 `h1..h6` 的 `text-wrap: balance` / `text-box` | 发现 7、8（balance 6 行悬崖）+ R08 | 标题断行与垂直光学居中未做（候选 3） |
| 12 | 正文全局 `text-wrap: pretty`（`reader.ts:1402`） | 发现 6–9 | **对中文可能零效果**，白付 33% 重排成本；需实测后按语言分档 |
| 13 | 无 `orphans` / `widows` | 发现 4 | 分页模式下段首 / 段尾孤行未抑制 |
| 14 | 无 `ruby` / `rt` 规则 | 发现 3 | 拼音 / 注释类 EPUB 无样式 |
| 15 | 无 `initial-letter` | 发现 2 | 英文书章节首字下沉缺失（低优先） |
| 16 | 深色主题图片零处理 | 发现 22（Readest 三条滤镜的一手数值） | 深色下白底插图刺眼（候选 5） |
| 17 | 翻页 = `#reader.page-settling{opacity:.94}`（`reader.css:39`），无位移 | 发现 5、20 | 缺「翻页」这一档动效；改它需修订 §6.3 ④（候选 4） |
| 18 | 剩余时间用写死常数 `300` 字/分、`220` 词/分（`reader.ts:1319-1320`） | 无外部来源；Readest 侧 `SIZE_PER_LOC=1500` 用途未核实 | 常数无出处；建议自校准（候选 5） |
| 19 | 「去材质总开关」只覆盖原生封面（DESIGN §2.2 v2.5） | `reader.css:41` / `:50` 的 `#paper-vignette` / `#ambient-light` 不受 `data-reduced-motion` 影响 | 正文纸感层没有总开关（候选 1 附带） |
| 20 | 无装订侧阴影 / 双页判断 | DESIGN §2.2「仅装订侧一条浅阴影 ≤ 4%」 | 纸感缺「书」的一半；但需要先核实 epub.js 双页与栏间距 |

---

## 矛盾与缺口

### 矛盾 / 张力

1. **`pretty` 的价值分歧**：Chromium 只修「单字末行且 ≤ 1/3 栏宽」（实测），WebKit 是整段评估 + 改善 rag（官方博客）。同一句 CSS 在两个引擎里效果完全不同——微光锁定 WebView2，因此**只能按 Chromium 的窄语义来评估收益**。
2. **`balance` 的 6 行上限有三处口径**：MDN 写「Chromium 6 / Firefox 10」，Chrome 官方指南写「typically 6 / 10」但表格里写「up to 6–10 lines」，独立实测在 Chrome 158 上是「7 行起完全失效」。**以实测为准：Chromium = 6 行，且超限是整块静默回退**。
3. **`balance` 与盒子的矛盾**：`balance` 会让文本块明显窄于容器（实测 600px 下留 190px），且**没有任何纯 CSS 写法能让盒子收缩到平衡后的行宽**。若图注 / 票根标题带背景或边框，必须额外用脚本量最长行再设宽（作者给了 `fitToLines()`）。
4. **行距口径冲突**：Butterick 的 120–145% 是西文口径；微光 1.85（DESIGN §2.3）是中文口径且属「太松」区。两者不能同时满足，需在规范里写明「1.85 为中文默认，西文可调至 1.5–1.6」，而不是继续用单一默认。
5. **纸纹强度**：uiCookies 的 .22–.32 是 hero 卡片强度；阅读面若照抄会显脏。本报告给的 3.5% / 5% 是推断值，**必须实拍验收**，且要保证文字对比度不变（纹理在文字之下即可保证）。
6. **行内 `code` 圆角 4px** 低于 DESIGN §2.2 的「纸面圆角 6–8px」下限——属例外，需显式登记而不是默默写。
7. **深色图片**：Readest 默认 `invertImgColorInDark: false`，只在用户开启时才反色；微光无此开关，建议同样**默认不反色**。

### 缺口（本轮明确未取到证据）

- **检索能力受限**：`web_search` 的 Exa 全程 429（仅 2 组查询成功返回），Tavily 无 key。**没有任何「搜索发现」型证据**，全部来自已知权威 URL 的直接抓取 + 1 篇独立实测长文。
- **完全未核实（无数值级证据）**：**Apple Books**（纸 / 安静 / 原始三主题的色值与页边、卷页动画参数）、**Kindle**、**多看**、**微信读书阅读页**（仅第三方油猴脚本提到「白天三色 × 五种纸张背景」，未取到官方 CSS）、**Readwise Reader**、**KOReader**（R01 已取档位，本轮未补）、**iA Writer**、**Bear**、**Kinfolk / Substack / Medium / The New Yorker** 的版心与行宽数值、**Butterick 的「Page numbers」「Drop caps」章节**（`practicaltypography.com/page-numbers.html` 与 `/drop-caps.html` 均 404，章节名未定位）。
- **未核实**：Readest `SIZE_PER_LOC = 1500` / `SIZE_PER_TIME_UNIT = 1600` 的用途（未定位到引用点）；`web/src/reader.ts` 的 300 字/分、220 词/分常数的出处。
- **未实测（必须由本项目自测）**：① `text-wrap: pretty` 在中文段落上是否零效果；② Newsreader 的平均步进（用于验证「44em ≈ 90 拉丁字符」）；③ 纸纹 mask 层的栅格化成本与 200% 放大下的 tile 周期；④ View Transitions 对含 iframe 容器的快照耗时；⑤ `initial-letter` 在 CJK 首字上的表现（预期不适合，故只对英文开启）；⑥ epub.js 分页双页的判定方式与栏间距（装订侧阴影的前提）。
- **未做**：任何真机截图测量；本轮全部数值来自源码常量、CSS 声明、官方文档与第三方实测，**未在微光自己的窗口上验证渲染结果**。

---

## 来源清单

**一手源码（本轮实际抓取并逐字核对）**

- [readest · style.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/style.ts) — 深色模式 body 透明的理由、`writing-mode` 注入、表格 `break-word` 禁用 `anywhere`（#5681）、宽表滚动容器、链接非悬停不下划线、深色 `code` 底色、阅读标尺 / 页眉页脚相关样式。
- [readest · imageBackground.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/utils/imageBackground.ts) — 白底透明化（≥245 / slope 255 / intercept −244）、单色图墨色化（1.0418）、反色文字 gamma 0.83。
- [readest · types/book.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/types/book.ts) — `PageTurnStyle`（含「curl 需要 View Transitions」注释）、`WritingMode`、`progressStyle`、`headerFooter*`、`readingRuler*`、`BookProgress.timeinfo`。
- [readest · constants.ts](https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/services/constants.ts) — `pageTurnStyle: 'push'` / `animated: false`、`writingMode: 'auto'`、`SIZE_PER_LOC` / `SIZE_PER_TIME_UNIT`、页眉页脚与阅读标尺默认值。
- [MDN browser-compat-data 原始 JSON](https://github.com/mdn/browser-compat-data) — `initial-letter`、`text-combine-upright`、`ruby-position`、`orphans`、`widows`、`ViewTransition`（含 `transitionRoot` 147+）。
- 本项目只读复核：`web/src/reader.css`（1–56 行逐行确认）、`web/src/reader.ts`（`syncIframeCssVars` 1384、`styles()` 1399–1428、`syncIframeFont` 1751、阅读速度常数 1319–1320）、`DESIGN.md` §1.2 / §2.1–§2.4 / §3.2 / §3.5 / §6.3 / §7.1–§7.2。

**官方文档 / 官方博客**

- [WebView2 Runtime Release Notes](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/) — 159.0.4402.55（2026-12-15）、2 周节奏、最低 86.0.616.0。
- [MDN · initial-letter](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/initial-letter)、[MDN · orphans](https://developer.mozilla.org/en-US/docs/Web/CSS/orphans)、[MDN · feTurbulence](https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence)。
- [Chrome for Developers · Improve Text Layout and Legibility（2026-07-24）](https://developer.chrome.com/docs/modern-web-guidance/guides/visual-design/improve-text-layout-and-legibility) — `balance` / `pretty` 的适用元素、6–10 行上限、最后四行、性能分级、容器宽度不变。
- [WebKit · Better typography with text-wrap pretty（2025-04-08）](https://webkit.org/blog/16547/better-typography-with-text-wrap-pretty/) — Chromium 只调末四行、WebKit 整段评估、`avoid-short-last-lines` 的来由、`balance` 在 Chromium 限四行 / WebKit 不限。
- [Butterick's Practical Typography](https://practicaltypography.com/) — [Page margins](https://practicaltypography.com/page-margins.html)、[Line length](https://practicaltypography.com/line-length.html)、[Line spacing](https://practicaltypography.com/line-spacing.html)、[Block quotations](https://practicaltypography.com/block-quotations.html)、[Footnotes](https://practicaltypography.com/footnotes.html)、[Tables](https://practicaltypography.com/tables.html)。

**评测 / 社区**

- [Balance Stops at Six Lines（Sparelight Studio，2026-11-27）](https://sparelightstudio.com/posts/text-wrap/) — Chrome 158 / Edge 158 / Firefox 161 实测：`pretty` 的 1/3 栏宽触发条件、末四行、6 行悬崖、`fit-content` 空白、重排毫秒数、正文 rag 5.8%→15.4%。
- [Subtle UI Background Textures in CSS（uiCookies，2026-10-16）](https://uicookies.com/snippets/subtle-ui-background-textures/) — 纸纹 / 噪声 / 颗粒三档的 tile 与 opacity、mask + `z-index:-1` 的「纹理在内容之下」结构。

**弃用 / 未能取到**

- `practicaltypography.com/page-numbers.html`、`/drop-caps.html`、`/widows-orphans.html` — 404，章节名未定位。
- `readest` 的 `utils/headerFooterStyle.ts`、`utils/pageTurn.ts`、`app/reader/hooks/usePageTurn.ts`、`app/reader/components/PageTurn.tsx` — 4 个猜测路径均 404，**翻页动画的具体时长 / 曲线 / clip-path 参数未取到**（只取到类型注释里的实现依赖）。
- Apple Books / Kindle / 多看 / 微信读书阅读页 / Readwise Reader / KOReader / iA Writer / Bear / Kinfolk / Substack / Medium / The New Yorker — 本轮无一手数值（Exa 429 + 多数为 JS 渲染或需登录）。
- Exa MCP（429 限流）、Tavily（无 key）—— 检索能力受限，已在文首如实标注。
