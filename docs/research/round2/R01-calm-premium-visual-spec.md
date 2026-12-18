# R01 · 平静科技与「高级优雅」视觉语言的硬规格（第二轮增量）

> 检索时间：2026-12（本轮）。定位：在 `docs/research/02-calm-visual-ia.md`（2026-12-17）已给出的「低噪音契约 / 15 条建议」之上，补齐**可复制的数字级规格**与**2025–2026 的新事实**（Calm Tech Certified、text-spacing-trim / text-autospace 落地、Material 3 令牌源码、第二代 AI-slop 清单、Apple Liquid Glass）。不重复 02 报告已论证的定性结论。
>
> 证据类型标注：**[官方文档]** 一手标准/厂商/作者官方页面；**[一手源码]** 仓库源码或生成令牌文件；**[评测]** 学术论文/第三方测量；**[社区反馈]** 设计师博客、风格指南站；**[推断]** 本报告推理，非来源原话。置信度：高/中/低。
>
> 校验说明：本轮 `source_check` 因 Exa 限流（HTTP 429）未能返回任何证据，**所有关键数字均改由一手源直接抓取核对**（MDN browser-compat-data JSON、AOSP `MotionTokens.kt`、material-web 令牌 SCSS、官方页面正文），未依赖搜索摘要。

## 摘要（可执行结论）

1. **中文排版有三条 2024–2025 才落地的 CSS 能力，现在就该接**：`text-spacing-trim`（Chrome 123+）、`text-autospace`（Chrome 140+，但只有 `normal`/`no-autospace`）、`text-wrap: pretty`（Chrome 117+）。它们把 clreq 的「标点挤压 / 中西文间距 / 孤字孤行」从手工 JS 变成一行 CSS；WebView2 是 Chromium，属于可用范围。`web/src/reader.css` 目前一条都没有。
2. **版心应改用 `em` 表达并加硬上限**：W3C clreq 规定横排正文行长 17–40 字为参考区间、**上限 48 字**、下限 10 字。现有 `540–820px` 在 16px 字号下等于 51.25 字，**已越界**；把规则写成 `17em–40em`，硬边界 `10em–48em`，即可在任何字号下自洽。
3. **「减少动态」目前是规范要求而非可选**：WCAG 2.2 SC 2.2.2 明确「自动启动、持续 >5 秒、与其他内容并行」的移动内容必须可暂停/停止/隐藏，且「仅在获得焦点时才停」不算机制。阅读面常驻的 54 秒 `#ambient-light` 动画正落在这条上，必须有显式开关（应用内「减少动态」开关是否真正作用于它，需验收）。
4. **反 AI-slop 的战场已经换了**：2023–2025 的「紫蓝渐变 / 玻璃拟态」已被点名并被主流厂商（Apple Liquid Glass，WWDC25）变成官方默认；2025–26 的新模板是**「奶油纸 + 赤陶强调色 + 一个斜体衬线词 + 等宽大写眉题 + 装饰性 01/02/03 + 到处细线」**——本项目的暖纸 + 细线 + 楷体恰好在这条线上。防御手段只能是**与产品绑定的具体决策**（纸墨三层材质、九套命名空间、单一强调色），不能只靠禁用清单。
5. **字体与图标给出可直接抄的数值**：Newsreader（OFL，opsz 6–72 / wght 200–800，默认 opsz 16）、Geist（OFL 1.1）、LXGW WenKai（OFL 1.1，保留名「霞鹜 / LXGW」，禁止单独售卖字体文件）、Noto Serif CJK（OFL 1.1）；图标按 Lucide 官方规范锁定「24×24 画布、1px 安全区、2px 居中描边、圆头圆角、元素间距 ≥2px、90° 角 2px 半径」。

## 关键发现

### A. 平静科技：从原则到可验收标准

1. **Calm Technology 八原则的现行官方表述（2026 页面）**：① 索取尽可能少的注意力 ② 告知并创造平静 ③ 利用边缘感知 ④ 放大科技与人性中最好的一面 ⑤ 不说话也能沟通 ⑥ 失效时仍可用 ⑦ 解决问题的最小技术量 ⑧ 尊重社会规范。来源：[Calm Tech Institute — Principles](https://www.calmtech.institute/calm-tech-principles)。**[官方文档] 高**
   - 官方细化版给出可判定的子条款，例如「一个人的主要任务不应是操作计算机，而是做人」「给人解决问题所需的东西，仅此而已」「边缘是告知而非过载」。来源：[Creating Calm Tech Experiences](https://www.calmtech.institute/post/creating-a-calm-tech-experience)。**[官方文档] 高**
2. **2024 年起的 Calm Tech Certified™ 是一套 81 点框架、六项 CT 判据**（页面自述）：CT1 Attention（是否索取不必要的注意/提醒）、CT2 Periphery（如何降低认知负荷）、CT3 Durability（脱离 App 是否仍可用）、CT4 Light（是否用暖光而非亮蓝 LED）、CT5 Sound（是否有静音模式）、CT6 Materials（来源与构造）。来源：[Calm Tech Institute — Certification](https://www.calmtech.institute/calm-tech-certification)。**[官方文档] 高**
   - **推断**：CT3/CT4/CT5 可直接映射为本项目验收项——「无账号、无网络仍可读」（本地优先）、「夜间主题不用纯蓝白」（九套空间的暗色三套）、「电台/声景有静音与静帧」（DESIGN §6）。认证本身面向硬件/服务产品，软件不适用，但六项判据是可借用的检查表。
3. **Humane by Design 的四原则与可执行 best practice**：Respectful（Align Delivery with Urgency、Allow for Personalization、Include Full Text）、Empowering（In Control、Privacy and Anonymity、**Invisible Until Needed**、Promote Awareness）、Intentional（Manual Speed Bumps、Algorithmic Speed Bumps）、Transparent（Right to Know、Data Transparency、Access to Data）。来源：[Respectful](https://humanebydesign.com/principles/respectful)、[Empowering](https://humanebydesign.com/principles/empowering)、[Intentional](https://humanebydesign.com/principles/intentional)、[Transparent](https://humanebydesign.com/principles/transparent)。**[官方文档]（作者站点，一手）中高**
   - 「Invisible Until Needed」与本项目「工具按需出现、失焦即退」是同一命题的两种表述，可作为 DESIGN §3.2 唤起/滞回规则的外部依据。

### B. 治愈系 / Cozy 界面：可用的是「系统一致性」，不是粉彩

4. **学术侧对 cozy 的定义收敛到「庇护所 + 低紧急度 + 低事件密度」**：Krzywinska 等（2025）称 cozy 的核心功能是「作为复杂高压世界的避难所，通过低调的玩法机制与温柔的氛围促进自我照护」；Waszkiewicz & Bakun（2020）把 cozy 的应用分为 coherent / dissonant / situational 三类；Boudreau、Consalvo、Phelps（2025, HICSS）指出「cozy game」的定义本身是玩家、开发者、营销方协商的结果。来源：[Coziness in Games (SAGE, 2025)](https://doi.org/10.1177/15554120241310920)、[Towards the aesthetics of cozy video games (2020)](https://doi.org/10.1386/jgvw_00017_1)、[Whose Vibe is it Anyway? (HICSS 2025)](https://doi.org/10.24251/hicss.2025.320)。**[评测] 中**（摘要级证据，未通读全文）
   - **推断**：既然定义是协商的、且「soft colors on high-contrast layout 会产生相反效果」，本项目不应把「治愈」外包给配色，而应外包给**紧急度信号密度**（无红点、无倒计时、无排行、无庆祝动效）。
5. **Animal Crossing 风格的可迁移部分与明确禁区**（二手风格指南）：desaturated light-valued 调色板、**极端圆角是结构性价值而非细节**、warm-tinted shadows（阴影带色而非灰黑）、highlight 用奶油色而非纯白、**低层级压力**（刻意压平层级、信任用户自己看）、季节性 accent 层；并明确警告：① 只换调色板不换结构会产生紧张感；② 暗色模式直接反转会「浑浊」而非温暖；③ 该风格不适用于需要紧急感、权威感或高信息密度的界面。来源：[What is Animal Crossing — New Horizons? Design style guide | Curio](https://designbycurio.com/learn/animal-crossing-horizons)。**[社区反馈] 中低**（无具体色值，结论为定性归纳）
   - **推断**：本项目已有意取「低层级压力 + 暖调阴影 + 季节/时段 accent」三项，而**明确拒绝极端圆角**（纸面 6–8px）——这是正确的取舍，应在 DESIGN.md 写成显式决策，避免后续被「cozy 就该更圆」带偏。

### C. 「高级感」的可测量来源

6. **Material 3 令牌（v0.192 生成文件）给出可直接对表的字阶/圆角/动效数值**：
   - 字阶（rem / 行高 / tracking）：display-large 3.5625/4/-0.015625；display-medium 2.8125/3.25/0；display-small 2.25/2.75/0；headline-large 2/2.5/0；headline-medium 1.75/2.25/0；headline-small 1.5/2/0；title-large 1.375/1.75/0；title-medium 1/1.5/+0.009375；title-small 0.875/1.25/+0.00625；body-large 1/1.5/+0.03125；body-medium 0.875/1.25/+0.015625；body-small 0.75/1/+0.025；label-large 0.875/1.25/+0.00625（medium 字重）；label-medium 0.75/1/+0.03125；label-small 0.6875/1/+0.03125。来源：[material-web `_md-sys-typescale.scss` v0.192](https://raw.githubusercontent.com/material-components/material-web/main/tokens/versions/v0_192/_md-sys-typescale.scss)。**[一手源码] 高**
   - 圆角：none 0 / extra-small 4 / small 8 / medium 12 / large 16 / extra-large 28 / full 9999。来源：[material-web `_md-sys-shape.scss` v0.192](https://raw.githubusercontent.com/material-components/material-web/main/tokens/versions/v0_192/_md-sys-shape.scss)。**[一手源码] 高**
   - 动效曲线：emphasized / standard = `cubic-bezier(0.2, 0, 0, 1)`；emphasized-decelerate = `(0.05, 0.7, 0.1, 1)`；emphasized-accelerate = `(0.3, 0, 0.8, 0.15)`；standard-accelerate `(0.3, 0, 1, 1)`；standard-decelerate `(0, 0, 0, 1)`；legacy `(0.4, 0, 0.2, 1)`。时长：short 50/100/150/200ms，medium 250/300/350/400ms，long 450/500/550/600ms，extra-long 700/800/900/1000ms。来源：[AOSP `MotionTokens.kt`（androidx compose material3）](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MotionTokens.kt)。**[一手源码] 高**
   - **推断**：本项目现用 `cubic-bezier(.22,1,.36,1)` 属「强减速」族，接近 M3 emphasized-decelerate `(0.05,0.7,0.1,1)` 的观感但起始更陡；建议在 DESIGN.md 明确「进入用 .22,1,.36,1、退出用 (0.3,0,0.8,0.15)」，避免全站只有一条曲线。
7. **行长与行距的两个权威口径**：
   - 西文：目标 **45–90 字符/行**（含空格），或「2–3 个字母表」；行距 **120%–145%** 字号。来源：[Butterick's Practical Typography — Line length](https://practicaltypography.com/line-length.html)、[Line spacing](https://practicaltypography.com/line-spacing.html)。**[官方文档]（权威从业者）高**
   - 中文（W3C clreq）：正文行长参考区间 **17–40 字**，**横排上限 48 字、竖排 55 字**，最小不宜少于 **10 字**；**行距多为字号的 50%–100%**，一般不超过字号（超过不提升易读性）；`行高 = 字号 + 行距`；正文字号参考五号 10.5pt（报纸杂志新五号 9pt），内文最小六号 7.875pt；行内中西文间距默认约 **1/4 字宽**，最大可拉伸到 **1/2 字宽**；行首行尾禁则前应先做标点挤压（「先挤进，后推出」）。来源：[W3C — Requirements for Chinese Text Layout (clreq)](https://www.w3.org/TR/clreq/)。**[官方文档] 高**
   - **口径调和（推断）**：Butterick 的 120–145% 是 CSS `line-height` 口径，clreq 的 50–100% 是「行距（line gap）」口径，二者换算后 clreq 对应 `line-height ≈ 1.5–2.0`，与 Butterick 并不冲突——**西文段落用 1.2–1.45，中文正文用 1.5–2.0**。
   - **对现有参数的验证**：19px / 680px → 35.8 字/行，落在 clreq 17–40 参考区间内；1.85 行高 → 行距 85% 字号，落在 50–100% 内偏上。**但 16px / 820px = 51.25 字，超过横排 48 字上限**。
8. **标点与中西文间距的 CSS 化（2024–2025 落地，WebView2 可用）**：
   - `text-spacing-trim`：`normal` / `space-all` / `space-first` / `trim-start`（规范中的 `trim-both`、`trim-all`、`auto` 尚无浏览器实现）。**Chrome 123 起支持，Edge 镜像；Firefox、Safari 均未实现**。来源：[MDN text-spacing-trim](https://developer.mozilla.org/en-US/docs/Web/CSS/text-spacing-trim)、[MDN BCD `text-spacing-trim.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-spacing-trim.json)。**[官方文档 + 一手源码] 高**
   - `text-autospace`：`normal` / `no-autospace` 在 **Chrome 140**、Firefox 145、Safari 18.4 支持；`ideograph-alpha`、`ideograph-numeric`、`auto` 在 Chrome **尚未实现**（BCD 指向 crbug 429178779），Firefox 145 / Safari 18.4 已实现；且三家初始值均为 `no-autospace` 而非 `normal`。来源：[MDN text-autospace](https://developer.mozilla.org/en-US/docs/Web/CSS/text-autospace)、[BCD `text-autospace.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-autospace.json)。**[官方文档 + 一手源码] 高**
   - `text-wrap`：`balance` Chrome 114+ / Firefox 121+ / Safari 17.5+；`pretty` **Chrome 117+**、Firefox 未实现、Safari 26；`stable`、`auto` 关键字 Chrome 130+。来源：[MDN text-wrap](https://developer.mozilla.org/en-US/docs/Web/CSS/text-wrap)、[BCD `text-wrap.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-wrap.json)。**[官方文档 + 一手源码] 高**
   - **推断/建议**：`text-autospace` 必须显式写 `normal`（因为初始值是 `no-autospace`），否则中西文之间不会自动留 1/4 字宽间距；这条对「中文里夹英文书名/数字」的阅读观感影响最大。
9. **字体与许可（全部开源可商用）**：
   - **Newsreader**（Production Type）：Google Fonts 元数据 `license: "OFL"`，可变轴 **opsz 6–72**、**wght 200–800**，注册默认 opsz 16，含 Italic。来源：[google/fonts `ofl/newsreader/METADATA.pb`](https://raw.githubusercontent.com/google/fonts/main/ofl/newsreader/METADATA.pb)。**[一手源码] 高**
   - **Geist**（Vercel）：README 明示 "licensed under the SIL Open Font License, Version 1.1"。来源：[vercel/geist-font](https://github.com/vercel/geist-font)。**[一手源码] 高**
   - **LXGW WenKai 霞鹜文楷**：基于 Fontworks Klee 衍生，**SIL OFL 1.1**；可商用、可嵌入软件/APP、可与软件捆绑再分发（须随附 `OFL.txt`）；**禁止单独出售字体文件**；保留名称为「霞鹜 / 落霞孤鹜 / LXGW」，衍生字体未经书面授权不得使用保留名；仅做 Web Font 子集化/格式转换且不作为桌面字体公开下载时可继续使用保留名。来源：[lxgw/LxgwWenKai README](https://github.com/lxgw/LxgwWenKai)。**[一手源码] 高**
   - **Noto Serif CJK**：`Serif/LICENSE` 全文为 SIL Open Font License 1.1；仓库提供 OTF / OTC / 可变字体（`Serif/Variable`）。来源：[notofonts/noto-cjk](https://github.com/notofonts/noto-cjk)、[Serif/LICENSE](https://raw.githubusercontent.com/notofonts/noto-cjk/main/Serif/LICENSE)。**[一手源码] 高**
   - **Source Han Serif（思源宋体）**：仓库 `LICENSE.txt` 已抓取但本轮未逐字核对许可正文，**标「待核实」**（同族 Noto Serif CJK 为 OFL 1.1）。来源：[adobe-fonts/source-han-serif](https://github.com/adobe-fonts/source-han-serif)。
   - **光学尺寸**：`font-optical-sizing` 初始值 `auto`，对含 `opsz` 轴的字体自动按字号调整字形（小字号笔画更粗、衬线更大；大字号对比更强）。来源：[MDN font-optical-sizing](https://developer.mozilla.org/en-US/docs/Web/CSS/font-optical-sizing)。**[官方文档] 高**
   - **推断**：Newsreader 注册默认 opsz=16，若正文 19px、标题 28–34px，应显式 `font-variation-settings: "opsz" 19`（标题用更高值），否则标题会沿用 16pt 光学尺寸的粗衬线。
10. **图标线性与圆角规范（Lucide 官方设计规范，可直接抄）**：24×24 画布；**至少 1px 安全边距**；**描边固定 2px、居中、圆头圆角（round cap/join）**，禁止混用线宽；元素之间 **≥2px 间距**；90° 角 ≥8px 的形状用 **2px 圆角**、<8px 用 1px；斜线相交用 **2.41px（1+√2）** 半径以贴网格；几何尽量贴像素网格；密度保持低、视觉重量与 circle/square 对齐。来源：[Lucide — Icon design guide](https://lucide.dev/guide/design/icon-design-guide)。**[官方文档] 高**
    - **推断**：本项目 `web/src/reader.css` 中 `.pill-action svg{width:14px;height:14px}`，14px 下 2px 描边会偏重，建议统一「20px 画布 1.5px 描边」或「24px 画布 2px 描边，缩放后仍 ≥1.25px」，全站只选一套。
11. **间距尺度（多家设计系统一致）**：8px 基准 + 4px 细分是主流（Atlassian：组件 8px 步进、图标可落 4px、排版可落 4px；PIE：全局 spacing 2/4/8/12/16… 并要求用别名令牌而非原始令牌）。来源：[Atlassian Design — Spacing](https://atlassian.design/foundations/spacing)、[PIE Design System — Spacing tokens](https://www.pie.design/foundations/spacing/tokens/global/)。**[官方文档] 中高**

### D. 2025–2026 趋势与反例

12. **第一代 AI-slop（2023–2025）清单已成文**：Inter 用在所有位置、indigo→violet 渐变 hero、渐变标题文字、玻璃卡浮在模糊色块上、彩色发光阴影、永久暗色 + 灰字（不过 WCAG AA）、全部居中、H1 上的胶囊徽标、三个相同图标卡、卡片侧边彩色条、1-2-3 编号步骤、数据横幅（"10K+ users"）、emoji 当图标、未改的 shadcn 令牌、**无事发生的脉冲动画**、✨ 出现在每个 AI 功能上、**800/900 字重标题**、手写零散间距（`mt-[13px]`）。来源：[Undefault — The AI look: a catalogue of tells](https://undefaultstudio.com/tells)（其中 7 条改编自 [unslop](https://github.com/heydamir/unslop)，CC BY 4.0）。**[社区反馈] 中**
13. **第二代「有品味的默认」（2025–26）才是本项目的真实风险**：禁掉紫色和 Inter 之后，模型转向——**奶油纸 + 赤陶/橙红强调色**、近黑 + 单一荧光信号色、**标题里一个斜体衬线词（常配强调色）**、**2025-26 字体三件套（Space Grotesk / Instrument Serif or Sans / Geist / Fraunces）**、等宽大写宽字距眉题（常带间隔号）、**装饰性 01/02/03**、**每一行都加细线（报纸风）**、大写宽字距标签。来源同上。**[社区反馈] 中**
    - **推断**：本项目的「暖纸 + 单一低饱和强调色 + 1px 12% 结构细线 + 楷体/宋体」与该模板有相当重叠。区分点必须来自**产品特有决策**而非风格：九套命名空间的色彩与语义、四色墨痕（琥珀/苔绿/干玫/暮蓝）与形状反馈、纸墨光三层材质、目录/纸条/票根等具体载体。
14. **主流厂商已把「玻璃」变成官方默认（反例边界）**：Apple 在 WWDC25 宣布 Liquid Glass，称其「半透明、反射并折射周围内容、实时渲染、随运动产生高光」，覆盖按钮、开关、滑块、文本、媒体控件，直至标签栏与侧栏，并作为「位于 App 之上的独立功能层」，滚动时标签栏收缩以聚焦内容。来源：[Apple Newsroom — Apple introduces a delightful and elegant new software design](https://www.apple.com/newsroom/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/)（URL 与正文均指向 2025 年 6 月 WWDC25；页面具体日期行未在抓取文本中逐字确认，**待核实**）。**[官方文档] 高（事实）/ 推断（对本项目的适用）**
    - **推断**：Apple 的做法恰好给出「材质分层」的合法用法——玻璃只出现在**控件层**且「让位给内容」。本项目可借用这条边界：玻璃/色散只允许在电台舞台与浮层控件，**纸面、正文、书摘卡、票根一律实底**。

### E. 光影/氛围与动效预算

15. **WCAG 2.2 对持续动效的硬性要求**：SC 2.2.2 —— 自动启动、持续 **超过 5 秒**、且与其他内容并行呈现的移动/闪烁/滚动内容，必须提供暂停、停止或隐藏的机制；并且「仅在用户获得焦点时才暂停」**不算**合格机制。SC 2.3.3 —— 由交互触发的 motion animation 必须可关闭，除非该动画对功能或信息是 essential。来源：[Understanding SC 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)、[Understanding SC 2.3.3](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)。**[官方文档] 高**
16. **`prefers-reduced-motion` 的取值与系统入口**：`no-preference`（false）与 `reduce`（true，`@media (prefers-reduced-motion)` 等价于 `: reduce`）；Windows 11 入口为「设置 > 辅助功能 > 视觉效果 > 动画效果」，macOS 26 起为「系统设置 > 辅助功能 > 动态效果 > 减少动态」。来源：[MDN prefers-reduced-motion](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion)。**[官方文档] 高**
17. **氛围背景的 GPU 预算（厂商文档给出的示例值，非保证值）**：
    - Unicorn Studio：背景「在文字后方几乎总是与 `scale=0.75`、`dpi=1`、`fps=30` 观感一致」，相比全视网膜 60fps **减少 75% 以上的 GPU 像素工作**；reduced-motion 时**暂停在首帧**并监听 `change`；WebGL2 不可用时用 CSS 渐变即时兜底；正文必须是真实 HTML 而非画在画布上。来源：[Unicorn Studio — Interactive WebGL Backgrounds](https://www.unicorn.studio/docs/webgl-backgrounds/)。**[官方文档] 中**
    - Striktly：`background.update({ maxPixels: 700000, maxFPS: 30 })` 作为起点，并明确「这些示例限制不保证特定帧率」；要求 IntersectionObserver + `visibilitychange` 暂停离屏/隐藏画布；**不得自动恢复用户手动暂停的动画**；保留可键盘使用的暂停按钮；WebGL 不可用时用 CSS 颜色或海报帧兜底；卸载时 `destroy()`。来源：[Striktly — Performance & accessibility](https://striktly.com/docs/performance/)。**[官方文档] 中**
    - **推断（落地）**：把这两条合并成本项目的氛围层预算表（见下节），并保留「阅读面默认静态」的档位。

## 可直接落地的规格建议

### 1. 令牌表（建议写入 DESIGN.md §2，作为 Web CSS 与 Rust GPUI 的共同真源）

| 类别 | 令牌 | 值 | 依据 |
|---|---|---|---|
| 间距（4px 基数） | `space-1/2/3/4/6/8/12/16` | 4 / 8 / 12 / 16 / 24 / 32 / 48 / 64 px | Atlassian、PIE（8px 主节奏 + 4px 细分） |
| 页面留白 | 常规 / 窄窗 | 28px / 16px（现状） | DESIGN §3.1，保持 |
| 圆角 | `radius-xs/sm/md/lg` | 4 / 6 / 8 / 12 px；**上限 12px，禁止 >16px** | M3 shape 4/8/12/16；cozy 极端圆角为有意拒绝项 |
| 描边 | 结构线 / 浮层边框 / 焦点环 | 1px `ink@12%` / 1px `ink@14%` / 2px `accent` + `outline-offset:2px` | 现状 `reader.css` 已符合 |
| 阴影（最多两级） | 浮层 / 浮层加强 | `0 8px 24px ink@10%`、`0 10px 28px ink@14% + 0 1px 4px ink@8%`；**纸面零阴影（仅装订侧）** | 现状 `reader.css`；禁止彩色阴影与 >2 层叠加 |
| 强调色饱和度 | 硬上限 | HSL `S < 80%`（现状 29.9%–68.5%） | DESIGN §2.1；建议追加 OKLCH `C ≤ 0.12`（**推断，待实测**） |
| 墨痕填充 | 亮 / 暗 | `fill-opacity` 0.24 / 0.30（现状），TTS 临时层 0.24 / 0.34 | DESIGN §2.2；`reader.ts` 已用 |
| 动效时长 | micro / standard / long | 100–140ms / 140–200ms / 240–320ms | M3 short/medium；现状 140/150/160/180ms |
| 动效曲线 | 进入 / 退出 / 强调 | `cubic-bezier(.22,1,.36,1)`（现状）/ `cubic-bezier(.3,0,.8,.15)`（M3 emphasized-accelerate）/ 禁止 spring、bounce | AOSP MotionTokens |
| 动效幅度 | 位移 / 缩放 | ≤12px / scale ∈ [0.97, 1.0]（现状 `.97`、`.98`、hover `1.16` 需复核） | 现状 `reader.css` + 反 slop「hover scale」 |
| 图标 | 画布 / 描边 | 24×24 + 1px 安全区 + 2px 居中圆头描边；缩到 ≤16px 时改用 1.5px | Lucide 官方规范 |
| 正文排版 | 字号 / 行高 / 版心 | 19px / 1.85 / `clamp(17em, 36em, 40em)`，硬边界 `10em–48em` | clreq 行长 17–40 字、上限 48；现状 680px ≈ 35.8 字 |
| 西文段落 | 行高 | 1.2–1.45（不要用 Word 的 1.5/2.0） | Butterick |
| 数字 | 数字特性 | `font-variant-numeric: tabular-nums`（现状已用于进度） | DESIGN §2.3 |

### 2. 中文排版 CSS 片段（可直接加入 `web/src/reader.css` 与注入正文的样式）

```css
/* 中文正文排版：标点挤压 + 中西文间距 + 断行质量（渐进增强） */
html[lang^="zh"] body,
.epub-container body {
  /* Chrome 123+：行首开括号压成半宽；Firefox/Safari 未实现时自动退回全角 */
  text-spacing-trim: trim-start;
  /* Chrome 140+：必须显式声明，初始值是 no-autospace */
  text-autospace: normal;
  /* Chrome 117+：改善末行孤字（Firefox 未实现） */
  text-wrap: pretty;
  /* 含 opsz 轴的字体自动按字号调整字形（默认值即 auto，此处显式化） */
  font-optical-sizing: auto;
  /* 光学尺寸显式对齐正文字号（Newsreader 注册默认 opsz=16） */
  font-variation-settings: "opsz" 19;
}
/* 标题使用更大的光学尺寸，避免沿用 16pt 的粗衬线 */
h1, h2, h3 { font-variation-settings: "opsz" 32; text-wrap: balance; }
```

> 注意：`text-autospace` 目前在 Chrome 只有 `normal` / `no-autospace` 可用，`ideograph-alpha` 等细粒度值不可用（BCD 指向未实现的 crbug）；`hanging-punctuation` 与 CJK `palt` 特性的浏览器/字体支持本轮**未核实**，接入前需实测。

### 3. 氛围层预算表（阅读面 / 书房 / 电台三档）

| 档位 | 位置 | 不透明度 / 混合 | 动画周期 | 像素与帧预算 | 降级 |
|---|---|---|---|---|---|
| L0 阅读面（默认） | 纸边光晕，不进入正文列 | 亮 `≤0.08`、暗 `≤0.06`；`multiply`（亮）/ `screen`（暗） | **默认静态**；仅当「氛围光」开关开启时 48–60s `alternate`，位移 ≤2% 视口、scale 1.00–1.08 | 纯 CSS 渐变，无 canvas；`will-change` 仅在动画启用时设置 | `prefers-reduced-motion` / 应用内减少动态 → 取首帧并停止；隐藏/最小化 → 停止 |
| L1 书房窗景 | backdrop 层，纸卡不透明 | 亮 0.20 / 暗 0.13（现状） | 静态或 ≥60s 极慢 | 静态图，无 GPU 动画 | 低配 → 关闭 |
| L2 电台舞台 | 全屏独占 | 纯黑底 + 点云 | 实时 | 画布像素 ≤700k、帧率 ≤30fps；离屏/隐藏/`document.hidden` 立即暂停 | 减动 → 首帧静止；WebGL2 不可用 → Canvas2D → 原生静态电台 |

### 4. 减动与无障碍的验收清单（新增）

- 阅读面任何持续 >5 秒的自动动画，必须能在**设置里显式关闭**，且关闭后 10 秒内 `motion_frame_requests` 增量为 0（现状只有 CSS `animation:none`，需验证 `data-reduced-motion` 是否真的命中该元素）。
- 「仅在获得焦点时暂停」不满足 SC 2.2.2；不得用焦点切换实现「自动降级」。
- 交互触发的位移/缩放（SC 2.3.3）在减动下必须整体移除，只保留 ≤100ms 淡入或立即呈现。

## 与现有实现的差距

对照 `docs/research/README.md`、`DESIGN.md` v2.3 与代码路径（只读浏览 `web/src/reader.css`、`web/src/reader.ts`）：

| # | 现状（已核实） | 规范/研究依据 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | `web/src/reader.css` 无 `text-spacing-trim` / `text-autospace` / `text-wrap` / `font-optical-sizing` / `font-variation-settings`，仅有 `-webkit-font-smoothing:antialiased` | clreq 标点挤压与中西间距；BCD 显示 Chrome 123/140/117 已支持 | **中文排版三项现代能力全部未接入** | 按上节 CSS 片段接入，并在 Playwright 加「行首开括号半宽」「中西文间距」的像素断言 |
| 2 | 版心 `--width:680px`，DESIGN 允许 540–820px | clreq 横排行长上限 48 字 | 16px 时 820px = 51.25 字，**越界** | 版心改 `em` 表达：`clamp(17em,36em,40em)`，硬边界 10em–48em |
| 3 | `html[data-reduced-motion="true"] #ambient-light{animation:none}`，而 `reader.ts` 写入的是 `dataset.reducedMotion = 'yes'/'no'` | 代码实读 | 该规则**永不命中**（当前靠 `="yes"` 的全局 `*{animation:none!important}` 兜住） | 删除死规则或统一取值；补一条针对 `#ambient-light` 的显式测试 |
| 4 | `#ambient-light`：`animation:ambient-drift 54s ease-in-out infinite alternate` + `will-change:transform`，常驻 | WCAG 2.2.2（>5s 自动动画需可暂停）；DESIGN §6.3「静止态严格 0 FPS」 | 规范冲突（README 已承认） | 默认静态 + 显式开关；或改为一次性 30–60s 渐入后停止 |
| 5 | 动效曲线全站只有 `cubic-bezier(.22,1,.36,1)`（140/150/160/180ms） | M3 提供进入/退出/强调三族曲线 | 缺「退出」曲线；缺与 M3 的对应说明 | 增加退出曲线 `(0.3,0,0.8,0.15)`，在 DESIGN.md 写明与 M3 的映射 |
| 6 | `.zen-btn:active{transform:scale(.97)}`、`.hl-dot:hover::before{transform:scale(1.16)}` | 反 slop「everything bounces on hover」 | hover 放大属被点名的 tell（轻度） | 保留按压反馈，hover 改为不透明度/描边变化 |
| 7 | `--font:"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif`（reader.css 默认值；实际字体来自 `BridgeTheme.font`） | DESIGN §2.3 要求「拉丁 Newsreader」 | **默认栈里没有拉丁衬线**；Rust 端 `BridgeTheme.font` 默认栈本轮未定位到（**待核实**） | 核实并补 `Newsreader`（opsz 6–72，OFL）到西文回退链 |
| 8 | 浮层阴影 `0 8px 24px` / `0 10px 28px`（ink 10–14%） | DESIGN §2.2「仅装订侧一条浅阴影」 | 浮层阴影未在规范中量化 | 把「浮层两级阴影上限」写进 DESIGN.md §2.2，避免后续叠加发光 |
| 9 | 图标 `.pill-action svg{width:14px;height:14px}`，无线宽规范 | Lucide 24px/2px 规范 | 14px 下 2px 描边偏重；全站线宽未统一 | 锁定一套（20px/1.5px 或 24px/2px），写入规范 |
| 10 | `#paper-vignette` 仅 `paper` / `lantern` 主题，径向 3.5% / inset 42px 14% | 「纸/墨/光」三层材质 | 无纸纹（噪点）层；未验证是否进入文字区（**待核实**） | 如加纸纹，限 SVG 噪点 opacity ≤3% 且不进入正文列（**推断，需实测对比度**） |
| 11 | 段落间距 16px、无首行缩进（DESIGN §2.2） | clreq：中文书籍排版段落间原则上不加间距，用首行缩进区分 | 传统排版与屏幕阅读的取舍未在规范中说明；`text-indent` 是否使用**待核实** | 在 DESIGN.md 显式记录「屏幕阅读采用段间距而非首行缩进」的理由 |

## 矛盾与缺口

**矛盾 / 张力**

1. **行距口径**：Butterick 120–145%（`line-height` 口径）vs clreq 行距 50–100%（`line gap` 口径）。换算后 clreq ≈ `line-height 1.5–2.0`，与西文 1.2–1.45 不冲突，但**必须区分中西文**，不能用同一套行高覆盖混排。
2. **圆角**：cozy 风格要求「极端圆角是结构性价值」vs 本项目纸面 6–8px、M3 small=8/medium=12。建议按第 5 条的取舍记录为显式决策，而非沉默偏离。
3. **材质**：Apple 官方把半透明折射材质铺到控件层 vs AI-slop 批评把「玻璃卡浮在色块上」列为 tell。二者并不真矛盾——区别在于**是否让位给内容、是否用于正文面**；本项目应明确「玻璃只进电台与浮层控件」。
4. **「高级感」与密度**：02 报告已指出 Linear 反而提高导航密度；本轮 Undefault 亦把「到处细线（报纸风）」列为新 tell。本项目 12% 墨色细线 + 纸卡的组合需谨慎扩张到每一行。
5. **治愈的定义**：学术侧强调 cozy 是「协商出来的定义」且强调整体一致性；本项目若只取配色不取结构，会得到相反效果（Curio 明确警告）。

**缺口 / 未核实**

- `source_check` 因 Exa 限流失败，**本轮未做第三方交叉验证**；所有关键数字来自一手源（MDN BCD、AOSP/Google 令牌源码、官方页面）。
- 未核实：Rust 端 `BridgeTheme.font` 默认字体栈是否包含 Newsreader；`hanging-punctuation` 与 CJK `palt` 的浏览器/字体支持；Source Han Serif `LICENSE.txt` 正文（本轮只抓取未逐字读）；LXGW WenKai 是否提供屏幕优化版本；`#paper-vignette` 是否覆盖文字区；阅读正文是否使用 `text-indent`。
- 学术论文（cozy 定义、SAGE 2025、HICSS 2025、Intellect 2020）仅取得摘要级证据，未通读全文，结论按「评测·中」使用。
- 未做像素级实测：OKLCH chroma 上限、纸纹 3% 不透明度、浮层阴影上限均属**推断**，需在真实窗口截图上验证对比度与观感。
- 氛围层 GPU 预算（700k 像素 / 30fps / scale 0.75）来自厂商文档示例值，**不保证帧率**，需在目标硬件实测。
- Apple 新闻稿的具体发布日期行未在抓取文本中确认（URL 与正文均指向 2025 年 6 月 WWDC25）。

## 来源清单

**保留（一手 / 权威）**

- [Calm Tech Institute — Principles](https://www.calmtech.institute/calm-tech-principles) — 八原则现行官方表述与时间线。
- [Calm Tech Institute — Creating Calm Tech Experiences](https://www.calmtech.institute/post/creating-a-calm-tech-experience) — 原则的可判定子条款。
- [Calm Tech Institute — Certification](https://www.calmtech.institute/calm-tech-certification) — Calm Tech Certified™ 81 点框架与 CT1–CT6。
- [Humane by Design — Respectful / Empowering / Intentional / Transparent](https://humanebydesign.com/principles/respectful)、[Empowering](https://humanebydesign.com/principles/empowering)、[Intentional](https://humanebydesign.com/principles/intentional)、[Transparent](https://humanebydesign.com/principles/transparent) — 四原则与 best practice。
- [W3C — Requirements for Chinese Text Layout (clreq)](https://www.w3.org/TR/clreq/) — 行长 17–40 字、上限 48、行距 50–100%、中西间距 1/4–1/2 字宽、标点挤压与禁则。
- [W3C — Understanding SC 2.2.2 Pause, Stop, Hide](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)、[SC 2.3.3 Animation from Interactions](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html) — 5 秒规则、焦点暂停不算机制、交互动画可关闭。
- [MDN — prefers-reduced-motion](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion) — 取值与各系统入口。
- [MDN — text-spacing-trim](https://developer.mozilla.org/en-US/docs/Web/CSS/text-spacing-trim) / [text-autospace](https://developer.mozilla.org/en-US/docs/Web/CSS/text-autospace) / [text-wrap](https://developer.mozilla.org/en-US/docs/Web/CSS/text-wrap) / [font-optical-sizing](https://developer.mozilla.org/en-US/docs/Web/CSS/font-optical-sizing) — 语义与取值。
- [MDN BCD — text-spacing-trim.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-spacing-trim.json)、[text-autospace.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-autospace.json)、[text-wrap.json](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/text-wrap.json) — 浏览器版本的一手数据。
- [AOSP — MotionTokens.kt](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/MotionTokens.kt) — M3 动效曲线与时长数值。
- [material-web — _md-sys-typescale.scss v0.192](https://raw.githubusercontent.com/material-components/material-web/main/tokens/versions/v0_192/_md-sys-typescale.scss)、[_md-sys-shape.scss v0.192](https://raw.githubusercontent.com/material-components/material-web/main/tokens/versions/v0_192/_md-sys-shape.scss) — 字阶与圆角令牌。
- [Butterick's Practical Typography — Line length](https://practicaltypography.com/line-length.html)、[Line spacing](https://practicaltypography.com/line-spacing.html) — 45–90 字符、120–145% 行距。
- [Lucide — Icon design guide](https://lucide.dev/guide/design/icon-design-guide) — 24px 画布、2px 描边、圆角与间距规范。
- [google/fonts — ofl/newsreader METADATA.pb](https://raw.githubusercontent.com/google/fonts/main/ofl/newsreader/METADATA.pb) — OFL、opsz 6–72、wght 200–800。
- [vercel/geist-font](https://github.com/vercel/geist-font) — OFL 1.1 声明。
- [lxgw/LxgwWenKai](https://github.com/lxgw/LxgwWenKai) — OFL 1.1、保留名、禁止单独售卖、捆绑分发条件。
- [notofonts/noto-cjk](https://github.com/notofonts/noto-cjk) + [Serif/LICENSE](https://raw.githubusercontent.com/notofonts/noto-cjk/main/Serif/LICENSE) — OFL 1.1 全文。
- [Apple Newsroom — Apple introduces a delightful and elegant new software design](https://www.apple.com/newsroom/2025/06/apple-introduces-a-delightful-and-elegant-new-software-design/) — Liquid Glass 的官方定位与覆盖范围。
- [Atlassian Design — Spacing](https://atlassian.design/foundations/spacing)、[PIE Design System — Spacing tokens](https://www.pie.design/foundations/spacing/tokens/global/) — 8px/4px 间距尺度。
- [Unicorn Studio — Interactive WebGL Backgrounds](https://www.unicorn.studio/docs/webgl-backgrounds/)、[Striktly — Performance & accessibility](https://striktly.com/docs/performance/) — 氛围背景的 scale/dpi/fps 与 maxPixels/maxFPS 预算、减动与离屏暂停模式。

**社区 / 二手（定性使用，标注置信度）**

- [Undefault — The AI look: a catalogue of tells](https://undefaultstudio.com/tells)（含 [unslop](https://github.com/heydamir/unslop) CC BY 4.0 改编声明）— 第一代与第二代 AI-slop 清单。
- [Curio — Animal Crossing: New Horizons design style guide](https://designbycurio.com/learn/animal-crossing-horizons) — cozy 风格的构成要素与禁区。
- [Coziness in Games (SAGE, 2025)](https://doi.org/10.1177/15554120241310920)、[Towards the aesthetics of cozy video games (2020)](https://doi.org/10.1386/jgvw_00017_1)、[Whose Vibe is it Anyway? (HICSS 2025)](https://doi.org/10.24251/hicss.2025.320) — cozy 的学术定义（摘要级）。
- [sloppatterns.com](https://sloppatterns.com/) — JS 渲染，本轮未能抓取正文，未采用。

**弃用 / 未采用**

- `adobe-fonts/source-han-serif` — 仅作许可线索，`LICENSE.txt` 未逐字核对，标「待核实」。
- `design.google/library/expressive-material-design` — 返回 HTTP 404，未取得 Material 3 Expressive 的官方页面，故本报告不引用其具体数值。
- `humanebydesign.com/principles`（索引页）— JS 渲染，改抓四个子页。
- 各类「2026 UI 趋势」聚合文章 — SEO 性强、无一手数据，未采用。
