# R17 · 视觉资产：封面、插画、图标、纹理、字体——如何做到高级且版权干净（第三轮增量）

> 定位：在 `docs/research/round2/R01-calm-premium-visual-spec.md`（平静科技/高级感数字规格、Lucide 图标规范、字体许可）与 `docs/research/README.md`（三层材质、反 AI-slop）之上，只补**本专题未被覆盖的事实与可直接落地的规格**：图标/插画库的**当前许可条款（含 2026 年发生的变更）**、AI 生成物的版权立场、书籍封面设计史的可核对事实、10 个可程序化封面风格规格、纸纹/材质的 SVG 实现参数。
>
> **检索限制（如实记录）**：本轮 `web_search`（Exa）全程 HTTP 429 限流，4 组查询全部失败；`source_check` 未使用（无有效 provider）。因此**全部结论改为直接抓取原始页面/仓库 LICENSE/README/SVG 源码核对**，未能核实的一律标「待核实」。凡本报告写出的许可条款、数字、日期，均来自下方「来源清单」中已抓取的原文。
>
> 证据类型：**[官方文档]** 一手标准/厂商/作者官方页面；**[一手源码]** 仓库 LICENSE / README / SVG 源文件；**[评测]** 第三方/百科；**[社区反馈]** 博客、聚合站；**[推断]** 本报告推理。置信度：高/中/低。

## 摘要（5 条可执行）

1. **图标库不要再引入第二套**：桌面壳已通过 `gpui-kit` 使用 Lucide（ISC）图标集，Web 阅读面却是手写内联 SVG（`stroke-width="1.8"`），全站存在 **2px（Lucide 原生）/ 1.8px（Web 手写）/ 1.5px（Heroicons 惯例）三套线宽**。P0 动作是把 Web 侧图标换成 Lucide 同名路径并锁定「24 画布 + 2px 居中圆头描边，渲染 ≤16px 时用 1.5px 光学档」，全站只留一套。
2. **RemixIcon 已于 2026-01 换许可，不要新采用**：从 Apache-2.0 换成自撰的「Remix Icon License v1.0」，禁止把图标当 logo/商标、禁止据以制作竞品图标库、禁止独立售卖；CNCF（Backstage）已判定与 CNCF 许可白名单不兼容且拿不到例外，Debian/Fedora 侧指出其违反 DFSG。若仓库或依赖里已有 RemixIcon 资产，须立刻清点。
3. **免费插画库只有 3 个是真正「版权干净且可商用」的**：Open Peeps（CC0）、Open Doodles（CC0）、Humaaans（页面未写许可，**待核实**）。unDraw 与 Blush 虽可免费商用，但都**禁止再分发素材本体、禁止汇编成竞品服务**，unDraw 还**明文禁止用于任何 AI/ML 训练与评测**；Storyset/Freepik、ManyPixels 免费库本轮 403/改版，**许可待核实**。结论：治愈系插画应**自绘 SVG**（本项目已有 `online_window_scene` 的先例），不引入外部插画包。
4. **LottieFiles 的免费动画不是宽松许可**：其「Lottie Simple License (FL 9.13.21)」要求任何展示/分发都必须**附带相同条款**，修改件亦然——这与本仓库 `Cargo.toml` 声明的 `license = "MIT"` 直接冲突。动图一律不用 LottieFiles 素材；需要动效就用 CSS `transform/opacity`（≤200ms）并在减动下静止。
5. **AI 生成插画不进产品**：美国版权局 Part 2 报告（2025-01-29 发布）的结论是「以当前通用技术，**仅凭提示词不足以构成人类作者**」，但「把 AI 当工具、由人决定表达性元素」的产出可受保护。若未来要用，模型许可要逐个看：SDXL（CreativeML Open RAIL++-M）声明不主张输出权利；**FLUX.1 [dev] 是非商用许可**，其输出虽可商用，但模型本身不能用于「与终端用户直接交互」的生产环境。

## 关键发现

### A. 图标：许可与几何规范（决策关键）

1. **Lucide = ISC，且含 Feather 派生图标（需保留 Feather 的 MIT 署名）**。LICENSE 原文：「ISC License / Copyright (c) 2026 Lucide Icons and Contributors」，并附「The following Lucide icons are derived from the Feather project: airplay, alert-circle, …」的逐个清单。来源：<https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE>。**[一手源码] 高**
   - README 自述「2000+ vector (svg) files」「open-source project and a fork of Feather Icons」。来源：<https://raw.githubusercontent.com/lucide-icons/lucide/main/README.md>。**[一手源码] 高**
   - 官方设计规范（第二轮 R01 已引用，本轮复核仍成立）：24×24 画布、≥1px 安全边距、2px 居中描边、圆头圆角、元素间距 ≥2px。来源：<https://lucide.dev/guide/design/icon-design-guide>。**[官方文档] 高**

2. **RemixIcon 2026-01 换许可（新事实，旧报告未覆盖）**。仓库 README 现写「Remix Icon is licensed under the Remix Icon License v1.0 … Effective January 2026, we have updated our license agreement」。许可正文（Version 1.0 – January 2026）要点：§2.1 允许商用；§2.4 署名可选；**§3.1 禁止作为独立图标产品售卖**；**§3.2 禁止据以创建竞品图标库（即使只改颜色/线宽/圆角）**；**§3.3 禁止用作 logo、商标、品牌标识（含 app 图标）**；§9 声明与 MIT/BSD/Apache 项目可共存但图标本身仍受本许可约束；§10 违约自动终止。来源：<https://raw.githubusercontent.com/Remix-Design/remixicon/master/License>、<https://github.com/Remix-Design/RemixIcon>。**[一手源码] 高**
   - 变更公告 issue #1069（2026-01-25 开）：作者说明此前是「Apache-2.0 + 附加条款」，因条款与 Apache-2.0 冲突而重写；Backstage 维护者回复「新许可与 CNCF 预批准许可清单不兼容，且拿不到例外，我们目前停留在 4.8.0」；Debian 打包者回复逐条对照 DFSG，指出 §3.1/§3.2/§3.3 分别触犯 DFSG §1/§3/§6，并称「之前的 Apache-2.0 + 禁售条款同样不是 DFSG-free，只是此前没人发现」。来源：<https://github.com/Remix-Design/RemixIcon/issues/1069>。**[社区反馈/一手讨论] 高（引文逐字）**
   - **推断**：对本项目而言这不是「能不能用」的问题，而是**分发与合规风险**——若将来走 Debian/Fedora 打包或企业合规审查，自撰许可会成为阻塞项。结论：新代码不引入 RemixIcon；已存在的资产按 4.8.0（Apache-2.0 时代）处理或移除。

3. **其余线性图标库的许可与几何（全部已逐个读 LICENSE 原文）**：

| 库 | 许可（原文核对） | 画布 / 描边 | 备注 |
|---|---|---|---|
| Phosphor | MIT，Copyright (c) 2023 Phosphor Icons | **按 16×16px 起稿**；6 种字重 Thin/Light/Regular/Bold/Fill/Duotone；保留原始描边信息 | 1,248 icons；`regular` 的 SVG 是 `viewBox="0 0 256 256" fill="currentColor"` 的**填充路径**（无线宽可调） |
| Iconoir | MIT，Copyright (c) 2021 Luca Burgio | 24×24 网格 | 1,383 个 + 288 个 solid 变体 = 1,671 SVG |
| Tabler | MIT，Copyright (c) 2020-2026 Paweł Kuna | 24×24，**2px 描边** | 7,027 个（outline 5,654 + filled 1,373） |
| Heroicons | MIT，Copyright (c) Tailwind Labs, Inc. | 24 outline = `stroke-width="1.5"` + round cap/join；另有 20/16 solid | 仓库内 `optimized/24/outline/*.svg` 逐个核对 |
| Feather | MIT | 24×24，`stroke-width="2"` round cap/join | Lucide 的上游；现已被 Lucide 取代 |
| Material Design Icons / Material Symbols | Apache-2.0（`google/material-design-icons` LICENSE 全文） | 24 网格（Symbols 为可变字体） | 与本项目圆润纸墨气质不匹配 |
| Material Design Icons（Pictogrammers） | LICENSE 自述「Icons: Apache 2.0」，但同时写「Some of the icons are redistributed under the Apache 2.0 license. All other icons are either redistributed under their respective licenses **or** are distributed under the Apache 2.0 license」 | 24 网格 | **条款自相矛盾**，逐图标许可不明 → 不采用 |
| SF Symbols | 许可条款本轮**未核实**（官方页面只有产品介绍） | 7,000+ 符号、9 种字重、3 种缩放、Draw On/Off 动画、Variable Rendering | 页面未给许可；Apple 平台限定使用是常识但**本轮无一手条款** → 标「待核实」，默认不用 |

来源：<https://raw.githubusercontent.com/phosphor-icons/core/main/LICENSE>、<https://raw.githubusercontent.com/phosphor-icons/homepage/master/README.md>、<https://raw.githubusercontent.com/phosphor-icons/core/main/assets/regular/book.svg>、<https://raw.githubusercontent.com/iconoir-icons/iconoir/main/LICENSE>、<https://raw.githubusercontent.com/iconoir-icons/iconoir/main/README.md>、<https://raw.githubusercontent.com/tabler/tabler-icons/main/LICENSE>、<https://raw.githubusercontent.com/tabler/tabler-icons/main/README.md>、<https://github.com/tailwindlabs/heroicons>（本地克隆后读 `LICENSE` 与 `optimized/24/outline/*.svg`）、<https://raw.githubusercontent.com/feathericons/feather/master/icons/book.svg>、<https://raw.githubusercontent.com/google/material-design-icons/master/LICENSE>、<https://raw.githubusercontent.com/Templarian/MaterialDesign/master/LICENSE>、<https://developer.apple.com/sf-symbols/>。**[一手源码/官方文档] 高（SF Symbols 许可：低）**

4. **Phosphor 的「16px 起稿 + Duotone」是与本项目最契合的两点**。官方 README：「Designed at 16 x 16px to read well small and scale up big」「Raw stroke information retained to fine-tune the style」，Duotone 依赖「叠加两层字形（背景层 + 前景层）」。来源：<https://raw.githubusercontent.com/phosphor-icons/homepage/master/README.md>、<https://raw.githubusercontent.com/phosphor-icons/core/main/README.md>。**[一手源码] 高**
   - **推断**：本项目桌面图标实际渲染在 14–16px（`Icon::new(...).size(px(15.))`、`px(16.)`），Web 侧 14px，正是 Phosphor 的设计目标尺寸；但 Phosphor 的 regular 是 256 网格填充路径，移植到 GPUI 需要额外资源管线，而 Lucide 已由 `gpui-kit` 免费提供。**结论：主系统保持 Lucide，只借鉴 Phosphor 的两条规则（≤16px 用 1.5px 光学档；需要「墨点/纸签」双层语义时用自绘双层图标而不是整库切换）。**

5. **Fluent Emoji 是 MIT，可作为「万一需要表情符号」的唯一干净来源**。LICENSE 原文：「MIT License / Copyright (c) Microsoft Corporation.」仓库按 `assets/<name>/{3D,Color,Flat,High Contrast}` 组织，每个表情含 `metadata.json`。来源：<https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/LICENSE>、<https://github.com/microsoft/fluentui-emoji>。**[一手源码] 高**
   - 注意：DESIGN §2.3 已禁「表情、宠物及其空位」作装饰，本条只在确有必要（例如系统级提示）时备用。Twemoji / Noto Emoji 的图形许可本轮**未核实**。

### B. 插画：许可与风格匹配度

6. **Open Peeps = CC0**。官网原文：「The library is in the public domain under the CC0 License. This means you can copy, modify, distribute, remix, burn, and use the work, even for commercial purposes, without asking permission.」由 Pablo Stanley 出品，宣称 584,688 种组合。来源：<https://www.openpeeps.com/>。**[官方文档] 高**
   - 风格匹配度（**推断**）：手绘黑白线稿 + 可换色，与「纸墨」气质接近，但人物感强、偏「产品插画」，与本项目「窗景/远山/暖灯」的静物取向不一致 → 建议只作**空态人物**的备选，不进主视觉。

7. **Open Doodles = CC0**。官网原文：「Free for Commercial and Personal Use. No need to credit, license, or anything.」并带 CC0 Public Domain 徽标；配套 `generator.opendoodles.com` 与 Blush 集合。来源：<https://www.opendoodles.com/>。**[官方文档] 高**

8. **unDraw = 自撰许可，可免费商用但禁止再分发与一切 AI 用途**。原文：「unDraw grants you a nonexclusive, worldwide copyright license to download, copy, modify, distribute, perform, and use the assets … including for commercial purposes, without permission from or attributing the creator or unDraw. This license does not include the right to compile assets … to replicate a similar or competing service … **Additionally, this license explicitly prohibits the use of unDraw assets, vectors, and images for training, fine-tuning, or developing artificial intelligence, machine learning models, or similar technologies**」（列了训练数据、ML 数据集、微调、训练/验证/测试 AI 系统四类）。页面版权行写「Copyright 2026 Katerina Limpitsouni」。来源：<https://undraw.co/license>。**[官方文档] 高**
   - **推断**：这条 AI 禁令对本项目有直接含义——**任何「把 unDraw 素材喂给模型」的内部实验都违约**；同时「不得汇编成竞品服务」也意味着不能把整套插画打包进产品。

9. **Blush = 自撰许可，禁止转售/再分发、禁止做周边、禁止声称所有权**。原文：「You can't re-sell, or re-distribute Blush Illustrations.」「You can't use Illustrations as the basis for merchandising.」「You can't compile Illustrations from Blush to replicate a similar or competing service.」「You can't claim ownership of an Illustration, even if modified. The Artist of each Illustration retains ownership.」并授予「irrevocable, nonexclusive, worldwide copyright license」。来源：<https://blush.design/license>。**[官方文档] 高**

10. **LottieFiles 免费动画 = 「Lottie Simple License (FL 9.13.21)」，带同条款传染性**。原文：「…provided that any display, publication, performance, or distribution of Files must contain (and be subject to) the same terms and conditions of this license. Modifications to Files are deemed derivative works and must also be expressly distributed under the same terms and conditions.」「This license does not include the right to collect or compile Files from LottieFiles to replicate or develop a similar or competing service.」署名可选但鼓励。来源：<https://lottiefiles.com/page/license>。**[官方文档] 高**
    - 运行时本身是宽松的：`rive-app/rive-runtime` = MIT（Copyright (c) 2020 Rive），`airbnb/lottie-web` = MIT（Copyright (c) 2015 Bodymovin）。来源：<https://raw.githubusercontent.com/rive-app/rive-runtime/main/LICENSE>、<https://raw.githubusercontent.com/airbnb/lottie-web/master/LICENSE.md>。**[一手源码] 高**
    - **推断（决策）**：运行时 MIT ≠ 素材 MIT。**结论：产品内不使用任何 LottieFiles 素材；如需图标动效，用 CSS `transform/opacity` 手写，且减动下完全静止。**

11. **Storyset/Freepik、ManyPixels、Humaaans、Streamline 许可本轮未能核实**。`https://www.freepik.com/license` 与 `https://storyset.com/license` 均 403；`https://www.manypixels.co/license` 404，官网首页已改为付费设计订阅服务（原文「Every design is 100% yours, with full commercial rights included」指付费定制，**不是**免费插画库的许可）；`humaaans.com` 页面正文未含许可段落；`streamlinehq/streamline-icons` 的 LICENSE 路径 404。**一律标「待核实」，在核实前不得进入产品。** **[官方文档] 低（未取得）**

### C. AI 生成插画：版权立场与模型许可

12. **美国版权局 Part 2（可版权性）报告的核心结论（逐字）**：「The Office concludes that, given current generally available technology, **prompts alone do not provide sufficient human control** to make users of an AI system the authors of the output.」「…in many circumstances these outputs will be copyrightable in whole or in part — **where AI is used as a tool, and where a human has been able to determine the expressive elements they contain**. Prompts alone, however, at this stage are unlikely to satisfy those requirements.」「Unlike prompts alone, these tools can enable the user to control the selection and placement of individual creative elements. Whether such modifications rise to the minimum standard of originality required under Feist will depend on a case-by-case determination.」报告于 2025-01-29 发布（版权局 newsnet 公告）。来源：<https://www.copyright.gov/ai/Copyright-and-Artificial-Intelligence-Part-2-Copyrightability-Report.pdf>、<https://www.copyright.gov/ai/>。**[官方文档] 高**
    - **推断**：这意味着「用提示词批量生成 10 套封面」得到的图**很可能不受版权保护**——别人可以照抄。这对「封面/插画作为产品资产」是结构性风险：既无法用版权阻止他人复制，也无法阻止他人用你的图训练模型。**结论：产品内的视觉资产要么自绘（可主张著作权），要么用 CC0/明确授权的素材。**
    - 版权局 AI 专页当前「Announcements」只列到 2025-01-29 的 Part 2；**Part 3（生成式 AI 训练）本轮未取得**（两个候选 URL 均 404），标「待核实」。

13. **模型许可（决定「能不能在产品里跑」与「输出归谁」）**：
    - **SDXL base 1.0**：CreativeML Open RAIL++-M（2023-07-26）。「The Output You Generate. Except as set forth herein, **Licensor claims no rights in the Output you generate using the Model.** You are accountable for the Output you generate and its subsequent uses.」并附 Attachment A 的使用限制（不得违法、不得伤害未成年人、不得生成可验证的虚假信息、不得用于全自动决策等）。来源：<https://huggingface.co/stabilityai/stable-diffusion-xl-base-1.0/blob/main/LICENSE.md>。**[一手源码] 高**
    - **FLUX.1 [dev]**：FLUX.1 [dev] Non-Commercial License v1.1.1。「Non-Commercial Purpose」定义明确排除「(a) for revenue-generating activity, (b) **in direct interactions with or that has impact on end users**, or (c) to train, fine tune or distill other models for commercial use」；同时「Outputs … We claim no ownership rights in and to the Outputs. You may use Output for any purpose (including for commercial purposes), except as expressly prohibited herein.」来源：<https://huggingface.co/black-forest-labs/FLUX.1-dev/blob/main/LICENSE.md>。**[一手源码] 高**
      - **推断**：输出可商用 ≠ 模型可商用。**在客户端内跑 FLUX.1 [dev] 生成插画属于「与终端用户直接交互」，不在非商用范围内 → 禁止。**
    - **FLUX.1 [schnell]**：仓库需授权访问（HTTP 401），许可**待核实**。
    - **Midjourney**：`docs.midjourney.com` 与 `midjourney.com/terms-of-service` 均 403，条款**待核实**。

### D. 书籍封面设计史：可核对的事实（用于风格规格的出处）

14. **企鹅 1935 三横带版式**。维基百科「Penguin Books」条目原文：「The first Penguin paperbacks were published in 1935」（公司启动日 1935-07-30）；「Avoiding the illustrated gaudiness of other paperback publishers, Penguin opted for the simple appearance of **three horizontal bands**, the upper and lower of which were **colour-coded according to the series**…this is sometimes referred to as the **horizontal grid**.」「In the central white panel, the author and title were printed in **Gill Sans**, and in the upper band was a cartouche with the legend 'Penguin Books'.」配色编码：橙（一般小说）、绿（犯罪）、樱桃红（旅行冒险）、深蓝（传记）、黄（杂项）、红（戏剧）、紫（随笔/纯文学）、灰（世界事务）。初始设计出自「the 21-year-old office junior **Edward Young**」。来源：<https://en.wikipedia.org/wiki/Penguin_Books>。**[评测/百科] 中**（条目级证据，未取得企鹅官方史料）
    - **Tschichold**：「Between **1947 and 1949**, the German typographer Jan Tschichold redesigned 500 Penguin books, and left Penguin with a set of influential rules of design brought together as the **Penguin Composition Rules**, a four-page booklet of typographic instructions for editors and compositors.」并与 Hans Schmoller 一起做出「the **vertical grid** covers that became the standard for Penguin fiction throughout the 1950s」；1938 年 Illustrated Classics 已用「a vertical grid (anticipating Tschichold's innovation of 1951) and albertus typeface」。
    - **Marber grid**：「It was Marber's suggestion of what came to be called the **Marber grid** along with the retention of traditional Penguin colour-coding that was to replace the previous three horizontal bars design and set the pattern for the design of the company's paperbacks for the next twenty years.」（条目未给出 1963 这一年份，**不要写年份**）。
    - **版权注意（推断）**：三横带 + 上带徽标 + 特定色编码是企鹅的**商业外观（trade dress）**；本项目只能取「横向分带 + 颜色编码」这个**通用手法**，不得复刻其版式比例、徽标形状、Gill Sans 排印与具体色值。

15. **鹈鹕 1937 满版蓝**。「Pelican Books was established in **1937** as a non-fiction imprint for low-cost intellectual paperbacks.」原版「prized for their iconic **bright blue covers**」；1938–1940 部分 Penguin Specials「were given blue covers and labelled as Pelican Specials」。条目未描述网格或字体规则；其尺寸记作「11.2×18.1 mm / 13×20 mm」**单位明显有误（应为 cm），本报告不引用尺寸**。来源：<https://en.wikipedia.org/wiki/Pelican_Books>。**[评测/百科] 中**

16. **日本文库本 = A6（105×148 mm）+ 并制本 + 封面（カバー）**。日文维基原文：「文庫本の標準的な判型はA6判で、寸法は**105×148ミリメートル**である。」「文庫本は、一般の単行本などと比べて小型で、携帯や保管に適した書籍の形態である。標準的な判型はA6判であり、**並製本（ソフトカバー）**を採用するものが多い。」「文庫本は一般に並製本で刊行され、**表紙にカバーを付ける形式**が広く用いられている。」「文庫本の装幀には、各レーベルの特徴が表れる。」沿革：1903 冨山房「袖珍名著文庫」、1914-09 新潮文庫、**1927-07-10 岩波文庫**（仿德国 Reclam）、1947-07 新潮文庫复刊（川端康成《雪国》）、**1949 角川文庫創刊（B6 判）→ 1950 改为 A6 判**。新潮文庫用「本文用紙に赤系統の紙」且「カバーにも独自の表面加工」，但条目明确这是**该社特征、非共通**。条目**未涉及腰封（帯）惯例**。来源：<https://ja.wikipedia.org/wiki/文庫本>。**[评测/百科] 中**
    - **可用数字**：A6 宽高比 105/148 = **0.709**；本项目现有封面缩略图 38×52 = 0.731、40×56 = 0.714、书海书脊签 44×62 = 0.710 —— 已经在 A6 附近，无需改比例。**（推断）**

17. **中国线装书：深蓝书衣 + 右上题签 + 四眼订**。中文维基「線裝書」条目原文（英译段）：封面「usually of tougher paper, **dyed dark blue**」或「yellow silk」（御制/官修）；「The cover is then backed by normal xuan paper to give it more strength.」题签位置：「The right side front board has the **title tag pasted on the top right-hand side**.」书函「usually made of wood or bookboard, covered with cloth or silk and the inside is covered in paper」，传统布函由一列相连的板组成，右端有唇边与象牙/骨制别子。订线：「punch holes at the spine edge, around **1 cm** from the spine. **Four holes are the standard.**」重要书籍可用六孔；丝线「almost always white」。来源：<https://zh.wikipedia.org/wiki/線裝書>。**[评测/百科] 中**
    - **版权注意**：题签、函套、四眼订是**公有领域的传统工艺形态**，可自由取用；不得复刻任何现存古籍影印本的版框、牌记或藏书印图形。

### E. 纹理与材质（SVG/CSS 可实现的部分）

18. **feTurbulence 的可用属性集（用于程序化纸纹/水彩边缘）**：`baseFrequency`、`numOctaves`、`seed`、`stitchTiles`、`type`（`fractalNoise` / `turbulence`），并实现 `SVGFETurbulenceElement`；规范为 Filter Effects Module Level 1。官方示例即 `feTurbulence` + `feDisplacementMap`（`xChannelSelector="R"` / `yChannelSelector="G"`、`scale`）组合做置换。来源：<https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence>、<https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feDisplacementMap>。**[官方文档] 高**
    - `stitchTiles="stitch"` 是让噪声**可平铺**的关键（做纸纹平铺贴图必须开）。**（推断，基于属性语义）**

19. **DESIGN.md 已经在规格里写了「纸纹」，但实现里没有**。DESIGN §6.3：「加载骨架、**纸纹**、灯光、播放状态图标全部静态。」而 `web/src/reader.css` 中与材质相关的只有 `#paper-vignette`（仅 `paper` / `lantern` 两个主题的径向渐变 / inset 阴影）与 `#ambient-light`（径向渐变光晕），**没有任何噪点/纸纹层**。来源：`E:/reading_light/DESIGN.md` §6.3、`E:/reading_light/web/src/reader.css`。**[一手源码] 高**
    - **推断**：这是「规格已承诺、代码未实现」的缺口，且纸纹必须**静态**（不得作为持续动画，否则触犯 DESIGN §6.3 的 0 FPS 与 WCAG 2.2.2）。

## 可直接落地的规格

### 1. 视觉资产决策表（类别 → 方案 → 许可证 → 落地方式 → 风险）

| 类别 | 方案 | 许可证 | 落地方式 | 风险 |
|---|---|---|---|---|
| 封面兜底（无 EPUB 封面） | **自绘程序化封面**，10 风格选 1（见下节） | 自有（可主张著作权） | Rust 端 `canvas`/`paint_quad` 或生成 PNG（`image` crate 已带 `png` feature）；配色只取 `theme_cover_palette()` + `paper/text/muted/accent` | 低；需防「像某出版社的版式」 |
| 封面（EPUB 自带） | 原样显示，不改不裁比例（`object-fit: cover` 已有） | 第三方（用户自备） | `img(store.root/books/<id>/<cover>)` | 低；**不得**把用户封面外发或入库到模型 |
| 插画（窗景/空态） | **自绘 SVG / GPUI quad**（沿用 `online_window_scene` 模式） | 自有 | 纯色块 + 圆角 + 透明度；`aria-hidden`、不进 Tab 序 | 低；须遵守「不新增强调色」 |
| 人物插画（如确需） | Open Peeps 或 Open Doodles | **CC0** | 一次性下载 SVG，着色后内联 | 中：风格与静物取向不一致 |
| 插画库（unDraw / Blush） | **不采用** | 自撰许可 | — | 高：禁再分发/禁竞品汇编；unDraw 禁一切 AI 用途 |
| 插画库（Storyset / ManyPixels / Humaaans / Streamline） | **不采用（待核实）** | 未取得 | — | 高：许可未知 |
| 图标（主系统） | **Lucide（保持现状）** | ISC（含 Feather MIT 派生清单） | 桌面 `gpui-kit::assets::IconName`；Web 换成 Lucide 同名 path | 低；须保留 LICENSE 与 Feather 清单 |
| 图标（自绘补充） | 「墨点/纸签」双层图标，Lucide 几何兼容 | 自有 | 24 画布、2px 圆头描边；第二层用 `fill` + 24% 不透明度 | 低 |
| 图标（RemixIcon） | **禁止新采用** | Remix Icon License v1.0（2026-01） | — | 高：非 DFSG-free、禁 logo、禁竞品库 |
| 图标（MDI / SF Symbols / Material） | 不采用 | Apache-2.0（条款矛盾）/ 未核实 / Apache-2.0 | — | 中：MDI 许可自相矛盾；SF Symbols 无一手条款 |
| 表情符号（万一需要） | Fluent Emoji | **MIT** | 取 `assets/<name>/Flat/*.svg` | 低；DESIGN §2.3 已禁装饰性表情 |
| 纹理（纸纹/颗粒） | **自绘 SVG feTurbulence 平铺** | 自有 | Web：内联 `<svg>` data-URI 背景；原生：启动时用 `image` 生成 256×256 PNG 平铺 | 低；**必须静态**、不进入正文列 |
| 动图 | **不使用 LottieFiles 素材** | Lottie Simple License（同条款传染） | 需要动效时用 CSS `transform/opacity` ≤200ms | 高：与仓库 MIT 声明冲突 |
| 动效运行时（若必须） | `lottie-web` / `rive-runtime` | MIT | 仅加载**自有** .json/.riv | 中：素材许可仍需逐个确认 |
| AI 生成插画 | **不进产品** | — | 仅可用于内部探索，且不得把 unDraw 素材喂给模型 | 高：版权归属不确定、训练数据争议 |
| 字体（封面/标题/印章/题词） | 只用 DESIGN §2.3 已定的两套角色 | 霞鹜文楷 OFL 1.1 / 思源宋体（待核实）/ Newsreader OFL / Geist OFL 1.1 | 封面标题用「正文/标题」角色（楷或宋 + Newsreader），不引入第三套展示字体 | 低；**封面不得成为第三套字体的入口** |

### 2. 十个可程序化生成的封面风格规格

**通用约束（对所有 10 个风格生效）**
- 画布：生成尺寸 **480×672**（比例 0.714，对齐 A6 的 0.709 与现有 40×56 缩略图）；大图（书目更多、票根、导出）用 960×1344。显示尺寸不变（38×52 / 40×56 / 44×62）。
- 配色：**只用** `theme_cover_palette()` 的 4 个色 + 主题 `paper` / `text` / `muted` / `accent`；不得硬编码单主题色（DESIGN §2.2）。底色 = palette[slot]；文字 = `paper`（不透明度 0.92，与现有实现一致）。
- 字体：只用两套角色。书名 = 正文/标题角色（霞鹜文楷或思源宋体 + Newsreader）；作者/系列 = UI 角色。**禁止**引入 Gill Sans、Albertus 等历史字体。
- 稳定性：slot = `hash(book.id) % 4`（**替换现有的 `i % 4`**，否则书列顺序一变颜色就变）。
- 无障碍：封面是 `img` 或装饰容器；文字若重复出现在书名行，则封面内文字 `aria-hidden`（避免读屏读两遍书名）。
- 版权：所有风格**禁止**复刻具体出版品牌的徽标、版式比例、系列色编码与字体。

| # | 风格 | 绘制思路（SVG / Canvas） | 配色与排印 | 版权注意 |
|---|---|---|---|---|
| 1 | **横带（horizontal bands）** | 三条水平矩形：上带 22%、中带 56%、下带 22%；中带留白；上带右对齐一枚 6px 圆点作系列标记（**不是徽标**） | 上下带 = palette[slot]；中带 = `paper`；书名居中于中带，24–28px（@480 宽）；作者 14px 置于上带 | 手法通用；**不得**做「上带 + 徽标框 + Gill Sans」的企鹅式组合 |
| 2 | **竖栅格（vertical grid）** | 纵向三栏：左栏 18%（系列色实底）、中栏 64%（书名块）、右栏 18%（`paper`）；书名块左对齐，行首留 8% 内边距 | 左栏 = palette[slot]，中栏 = `paper`，右栏 = `muted@16%`；书名最多 3 行，行高 1.25 | 「竖栅格」是 1950s 起的通用版式；不得复刻 Marber 栅格的具体比例与栏线位置 |
| 3 | **满版单色（full-bleed）** | 整幅底色 + 顶部 12% 处一条 2px 水平细线 + 底部 10% 处一条同宽细线 | 底 = palette[slot]；线 = `paper@40%`；书名居中偏上，字号占画布宽 62%；作者小字置于底线之上 | 满版单色封面是公共手法；**不得**使用「亮蓝 + 白字 + 顶部作者带」的鹈鹕式组合 |
| 4 | **瑞士现代主义（非对称栅格）** | 12 列栅格（列宽 = 画布宽/12，间距 0）；一个 5×5 列的实心方块 + 一个直径 = 3 列的圆，错位 1 列；文字贴左下基线 | 方块 = palette[slot]，圆 = `accent@60%`；底 = `paper`；书名左对齐、下对齐，2 行 | 国际主义风格本身无版权；不得复制任何具体作品（如 Müller-Brockmann 的具体构图） |
| 5 | **文库判（A6 + 封面带）** | 按 A6 比例留 4% 白边；主区满色；底部 18% 为一条「封面带」承载作者与一句短评（可为空则省略） | 主区 = palette[slot]；带 = `paper@92%`；书名竖排（中文）或横排（西文），竖排时每行 ≤6 字 | 「带」是通用促销条；不得使用具体文库品牌的装帧、标识与腰封文案样式 |
| 6 | **线装书衣 + 题签** | 满版深色书衣；右侧 14% 宽、上下留 8% 的竖长题签（`paper` 底、1px `text@22%` 边框）；书脊侧距边 1cm 处画 4 个 3px 圆点作「四眼」 | 书衣 = palette[slot]；题签 = `paper`；题签内竖排书名，字距 1.0em；作者小字置于题签下端 | 传统工艺形态属公有领域；不得复刻具体古籍的版框、牌记、藏书印 |
| 7 | **剪纸叠层（paper cut）** | 3–4 层圆角矩形（半径 = 层宽 6%），每层向左上偏移 4% 并加 `text@8%` 的 1px 投影；最上层承载文字 | 由浅到深取 palette 的 4 个 slot；文字层 = `paper` | 「叠层剪纸」为通用手法；注意投影必须是**暖色/墨色**而非纯黑（DESIGN §2.2） |
| 8 | **水彩晕染（watercolor wash）** | 底 `paper`；2–3 个 `radial-gradient` 色团（各自不透明度 0.35–0.55），整体套 `feTurbulence(fractalNoise, baseFrequency=0.012, numOctaves=3)` + `feDisplacementMap(scale=14)` 做毛边；文字区留 30% 空白 | 色团取 palette[slot] 与 `accent@40%`；书名用 `text`（不是 `paper`，因为底是浅色） | 滤镜是标准 SVG；**注意**滤镜是 CPU 密集，**只在生成 PNG 时跑一次**，不在运行时逐帧跑 |
| 9 | **木刻/版画（woodcut）** | 满版 `text`（深墨）底；图案用 3–5 组 2px 平行斜线（hatch，间距 6px，角度 30°/−30°）填充的圆或方；再叠一层 `feTurbulence(baseFrequency=0.9, numOctaves=2)` 的颗粒，opacity 0.10 | 底 = `text`；图形 = `paper`；书名反白，置于图形下方 | 手法通用；不得复刻任何现存版画作品的具体图像 |
| 10 | **构成主义几何** | 一个 45° 旋转的正方形 + 一条贯穿对角的 6px 粗线 + 一枚半圆；全部贴 12 列栅格；文字沿左边缘竖排或贴底 | 形状取 palette[slot] / `accent` / `paper`；文字用 `paper`，字号占画布宽 70% | 构成主义是公共风格；不得复刻 Rodchenko / El Lissitzky 的具体作品构图 |

**实现建议（Rust 端）**：把封面生成为一次性 PNG（`image` crate，480×672，sRGB），缓存在 `store.root/covers/<book_id>-<theme_id>-<style>.png`；切主题时按 `theme_id` 失效重算。**风格默认由 `hash(book.id) % 10` 决定**，用户可在「书目更多 → 更换封面」里手动改风格（该入口 DESIGN §8-05 已存在，不新增首屏项）。

### 3. 纸纹与材质（Web CSS 片段，可直接进 `web/src/reader.css`）

```css
/* 静态纸纹：仅在纸面外缘与留白处可见，绝不进入正文列。
   - 单一 256×256 可平铺 SVG（stitchTiles="stitch" 保证无缝）
   - 亮色 multiply / 暗色 screen，强度 ≤ 3%
   - 静态：无 animation、无 will-change（DESIGN §6.3「纸纹全部静态」） */
#paper-grain{
  position:fixed; inset:0; pointer-events:none; z-index:24; opacity:0;
  /* 用 mask 把正文列挖空：中间 transparent，两侧 grain */
  -webkit-mask-image:linear-gradient(90deg,#000 0,#000 calc(50% - var(--glow-width)/2 - 24px),transparent calc(50% - var(--glow-width)/2),transparent calc(50% + var(--glow-width)/2),#000 calc(50% + var(--glow-width)/2 + 24px),#000 100%);
          mask-image:linear-gradient(90deg,#000 0,#000 calc(50% - var(--glow-width)/2 - 24px),transparent calc(50% - var(--glow-width)/2),transparent calc(50% + var(--glow-width)/2),#000 calc(50% + var(--glow-width)/2 + 24px),#000 100%);
}
html[data-grain="yes"] #paper-grain{opacity:1}
html[data-grain="yes"] #paper-grain::before{
  content:""; position:absolute; inset:0;
  background-image:url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='256' height='256'><filter id='n' x='0' y='0' width='100%' height='100%'><feTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' seed='7' stitchTiles='stitch'/><feColorMatrix type='matrix' values='0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0.9 0.9 0.9 0 -0.35'/></filter><rect width='256' height='256' filter='url(%23n)'/></svg>");
  background-size:256px 256px;
  mix-blend-mode:multiply; opacity:.030;      /* 亮色：≤3% */
}
html[data-dark="yes"][data-grain="yes"] #paper-grain::before{mix-blend-mode:screen;opacity:.022} /* 暗色：更低，避免"浑浊" */
@media (forced-colors:active){#paper-grain{display:none}}
```

参数表（**推断，需在真实窗口截图上验证对比度**）：

| 参数 | 亮色 | 暗色 | 依据 |
|---|---|---|---|
| 混合模式 | `multiply` | `screen` | 暗色直接反转会浑浊（R01 已引 Curio 警告） |
| 不透明度 | ≤ 0.030 | ≤ 0.022 | R01 建议「纸纹 opacity ≤3% 且不进入正文列」 |
| `baseFrequency` | 0.85 | 0.85 | 细颗粒；纤维感可加第二层 0.02 |
| `numOctaves` | 3 | 3 | >4 视觉无增益但渲染成本上升 |
| `seed` | 固定 7 | 固定 7 | 固定种子 = 每次启动纹理一致（不闪） |
| 平铺 | `stitchTiles="stitch"` + `background-size:256px` | 同 | 无缝 |
| 正文列 | `mask-image` 挖空 | 同 | 「正文区域不叠纹理」（README §2.2） |
| 动画 | **无** | **无** | DESIGN §6.3 |

**原生侧（GPUI 无 CSS 滤镜）**：启动时用 `image` crate（`png` feature 已在 `crates/desktop/Cargo.toml`）按同一参数离线生成一张 256×256 灰度 PNG 平铺，`img()` 铺在 `backdrop` 与 `paper` 之间，`opacity` 0.03/0.022；**不做逐帧**。

### 4. 图标系统选型建议（可直接抄的数值）

| 项 | 规格 | 说明 |
|---|---|---|
| 主系统 | **Lucide（ISC）**，不换 | 桌面已由 `gpui-kit` 提供；Web 侧统一改用 Lucide 同名 path |
| 画布 | 24×24，`viewBox="0 0 24 24"` | Lucide 官方 |
| 描边 | **2px 居中、圆头圆角**（`stroke-linecap/linejoin="round"`） | Lucide 官方；禁止混用线宽 |
| 安全区 / 间距 | ≥1px 边距；元素间距 ≥2px | Lucide 官方 |
| 光学档 | 渲染 ≤16px 时改用 **1.5px** 描边（Phosphor 的 16px 起稿逻辑） | 现状：Web `.pill-action svg{14px}` 配 1.8px，偏重 |
| 颜色 | `currentColor`；**颜色不作唯一提示**（DESIGN §2.3） | 强制颜色下用 `ButtonText` |
| 命中区 | 桌面 ≥32×32、触控 ≥44×44（现有 CSS 已满足） | 不改 |
| 禁用 | RemixIcon（2026 新许可）、MDI（条款矛盾）、SF Symbols（无一手条款） | 见关键发现 2/3 |
| 自绘补充 | 「墨点 / 纸签」双层图标：外层 2px 描边 + 内层 `fill` 24% 不透明度；几何贴 24 网格；圆角 2px（≥8px 的 90° 角） | 与 Lucide 混排不突兀 |
| 动画 | **默认无**；仅状态变化时 ≤200ms `transform/opacity`，减动下完全静止；**不用 Lottie/Rive 素材** | DESIGN §6.3 + Lottie 许可 |

### 5. 字体作为视觉资产（封面/印章/题签/题词）

| 用途 | 字体角色 | 规格 | 约束 |
|---|---|---|---|
| 封面书名 | 正文/标题角色（霞鹜文楷或思源宋体；拉丁 Newsreader） | @480 宽画布 24–32px，行高 1.25，最多 3 行，超出截断为 `……` | 不得引入第三套展示字体；不得用 Gill Sans/Albertus 复刻历史版式 |
| 封面作者/系列 | UI 角色（系统无衬线 + Geist） | 12–14px，`paper@80%` | 不做装饰性双语眉题（DESIGN §2.3） |
| 印章（票根） | 已有实现：`quotecard.rs` 的 `TICKET_SEAL_SIZE = 102`、`TICKET_SEAL_ALPHA = 0.92`、`GRAPHIC_CONTRAST_MIN = 3.0` | 保持；印章是**必要图形**，须 ≥3:1 | **不得**出现编号（DESIGN §5 禁完读编号） |
| 题签（线装风格封面） | 正文角色竖排 | 字距 1.0em，每列 ≤6 字 | 竖排仅在封面生成时使用，不进入正文 |
| 题词（扉页/票根） | 正文角色 | ≤2 行，≤65ch | 不加引号装饰、不加英文副题 |

## 对微光阅读的建议

### P0 立刻做

1. **统一图标线宽**（`web/src/index.html` + `web/src/reader.css`）：把 `#footnote-btn` / `#echo` / `#excerpt-btn` 三个内联 SVG 的 `stroke-width="1.8"` 改为 `2`（或按 14px 渲染改用 `1.5`），并在 `reader.css` 把 `.pill-action svg{width:14px}` 提到 16px；桌面侧 `Icon::new(...).size(px(15.))` 统一到 16px。全站只留「24 画布 + 2px（≤16px 渲染时 1.5px）」一套。
2. **清点 RemixIcon 资产**（全仓 + 依赖树）：确认 `web/`、`crates/`、`assets/` 中没有 RemixIcon 的 SVG/字体。若有，替换为 Lucide 同名图标并保留 `LICENSE` 记录。
3. **把封面配色从「按列表序号」改成「按书籍 ID 哈希」**（`crates/desktop/src/app/shelf.rs` 两处 `cover_colors[i % 4]` / `cover_colors[orig_idx % 4]`）：现在书列顺序变化（搜索、筛选、删除）会让同一本书的封面换色。改成 `hash(book.id) % 4`。
4. **补一条「第三方视觉资产登记」**：在仓库里新建（或并入现有 `docs/`）一份资产清单，逐条写来源 URL、许可、取得日期、是否可再分发。当前 `Cargo.toml` 声明 `license = "MIT"`，**任何非 MIT/CC0 的视觉素材都必须显式登记**，否则会与仓库许可声明冲突（LottieFiles 的同条款要求是最典型的例子）。

### P1 值得做

5. **实现 DESIGN §6.3 已承诺的静态纸纹**（`web/src/reader.css` 加 `#paper-grain`，参数见上节；原生侧用 `image` 生成平铺 PNG）。这一步同时补上「规格写了但没实现」的缺口。
6. **落地 3 个封面风格**（建议先做 #1 横带、#6 线装题签、#3 满版单色——它们在 38×52 的缩略尺寸下仍可辨认），生成一次性 PNG 并缓存；风格默认由 `hash(book.id) % N` 决定，沿用已有的「书目更多 → 更换封面」入口，**不新增首屏项**。
7. **给 `online_window_scene` 的暖灯色去硬编码**（`crates/desktop/src/app/shelf.rs` 的 `rgb(0xd8a65a)`）：DESIGN §3.4.2 写「暖灯色仅作光源」，但仍建议把它改成由 `accent` 与 `paper` 混合派生，避免九套空间里出现同一个固定橙。
8. **把「自绘插画优先」写成 DESIGN 的一条显式决策**：理由是外部插画库的许可（unDraw/Blush 禁再分发与竞品汇编、unDraw 禁 AI、LottieFiles 同条款传染）都不满足「可自由再分发的桌面产品」这一前提。

### P2 观察

9. **Phosphor Duotone 的「墨点/纸签」双层图标**：先只在 2–3 个关键位置试做（墨点、回响、票根印章），若与 Lucide 混排不突兀再扩展；不整库切换。
10. **封面风格的「风格锁定」偏好**：等用户反馈后再决定是否把风格写进 `state.json`（会触及状态版本，需走 §7.3 升版流程）。
11. **Open Peeps / Open Doodles（CC0）**：仅在确实需要「人物空态」时引入，且只取单个 SVG 内联，不打包整库。

## 与现有实现的差距

| # | 现状（已核实，路径见括号） | 规范 / 研究依据 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | Web 图标为手写内联 SVG，`stroke-width="1.8"`、`viewBox="0 0 24 24"`、round cap（`web/src/index.html`）；桌面用 `gpui-kit::assets::IconName`（Lucide 2px），尺寸 14–16px（`shelf.rs` / `themes_view.rs`） | Lucide 官方 24×24 + 2px 圆头；Phosphor 16px 起稿 | **三套线宽并存**（2 / 1.8 / 1.5），且 14px 下 2px 偏重 | 统一到「24 画布 + 2px，≤16px 渲染用 1.5px」 |
| 2 | 封面兜底：38×52 / 40×56 圆角 4px，`bg(cover_colors[i % 4])` + 5px 书脊阴影（`spine_shadow_color`，亮 0.24 / 暗 0.34）+ 1px 高光（`spine_highlight_color`，亮 0.24 / 暗 0.16）+ 书名首字（15–16px，正文角色字体，`paper@0.92`）（`crates/desktop/src/app/shelf.rs`） | 本报告 10 风格规格；A6 比例 0.709 | 兜底封面**只有一种样式**（色块 + 首字），且颜色随列表序号漂移 | 引入风格层；slot 改哈希；保留现有书脊/高光（它们已符合「仅装订侧一条浅阴影」） |
| 3 | `theme_cover_palette()` 为九套空间各硬编码 4 个 hex，自定义主题走 `blend_over` 派生（`crates/desktop/src/app/theme_meta.rs`） | DESIGN §2.2「组件禁止硬编码单主题色」 | 官方九套的封面色是硬编码表（可接受，属设计资产），但**没有与 10 风格的语义绑定** | 保留色表，新增「风格 × 色位」的绘制层 |
| 4 | 书海行用「中性纸墨书脊签」：44×62，`paper` 底 + 3px `accent@0.55` 书脊线 + 竖排书名（最多 5 字）或 10px 横排（`shelf.rs::online_spine_tag`） | DESIGN §3.4.3「无彩色封面、竖排书名」 | 与书房封面兜底是**两套不同的视觉语言**（一个是色块 + 首字，一个是纸签 + 竖排） | 让两者共用同一套「书衣 + 题签」绘制层，避免两个体系 |
| 5 | 窗景用 GPUI `canvas` + `paint_quad` 画远山/积云/海平线/暖灯小屋/飞鸟，暖灯色硬编码 `#D8A65A`，高度 148/96px（`shelf.rs::online_window_scene`） | DESIGN §3.4.2「原创静态水粉窗景带 … 不新增强调色」 | 已是自绘插画的正确范式；暖灯色硬编码 | 暖灯色改派生；把这套 quad 绘制抽成可复用的插画原语 |
| 6 | 阅读面材质只有 `#paper-vignette`（`paper` / `lantern` 两主题）与 `#ambient-light`（径向渐变），**无纸纹**（`web/src/reader.css`） | DESIGN §6.3「加载骨架、**纸纹**、灯光、播放状态图标全部静态」 | **规格承诺了纸纹，实现没有** | 按上节 CSS 片段补 `#paper-grain`（静态、挖空正文列、≤3%） |
| 7 | `.pill-action svg{width:14px;height:14px}`（`web/src/reader.css`） | Lucide 24/2px；Phosphor 16px 起稿 | 14px 渲染下 2px 描边偏重 | 提到 16px 或改 1.5px 档 |
| 8 | 票根/书摘卡已实现出版级版式：960×1240（短摘录 960 高）、安全边距 72px、每行 ≤26 全角字、1/4 字宽中西间隙、行首/行尾禁则、印章 102px @0.92、必要图形 ≥3:1（`crates/desktop/src/quotecard.rs`） | 本报告字体规格 | **已达标**；印章与题词可直接作为封面风格的字体参照 | 无需改；仅在新增封面风格时复用同一套排版纪律 |
| 9 | `DESIGN.md` §2.3 只允许两套字体角色，且明令禁 Inter / SimSun / Times New Roman / Georgia / Garamond / Palatino | 本报告封面字体约束 | 封面是**最容易破这条规矩的地方**（历史风格常要求特定字体） | 在 DESIGN 里补一句「封面亦只用这两套角色」 |

## 矛盾与缺口

**矛盾 / 张力**

1. **线宽三选一**：Lucide 官方 2px（24 画布）↔ Heroicons 24 outline 实际 1.5px ↔ 本项目 Web 现用 1.8px。三者不能同时成立；本报告选「2px + ≤16px 渲染用 1.5px 光学档」，理由是桌面已锁定 Lucide。
2. **Phosphor 的 16px 起稿 vs Lucide 的 24px 起稿**：Phosphor 在小尺寸更清晰，Lucide 在大尺寸更舒展。本项目 95% 的图标在 14–16px → 理论上 Phosphor 更优；但 Phosphor regular 是 256 网格填充路径、需自建资源管线，且 `gpui-kit` 已提供 Lucide。**取舍：保持 Lucide，借鉴其光学档规则。**
3. **仓库 MIT 声明 vs LottieFiles 同条款要求**：Lottie Simple License 要求分发的文件「must contain (and be subject to) the same terms and conditions of this license」。若把 LottieFiles 动画打进产品，该文件就不能再按 MIT 声明。**结论：不用。**
4. **unDraw 可免费商用 vs 禁一切 AI 用途**：本项目有 AI 共读功能与本地模型；若内部流程把任何 unDraw 素材用于模型训练/评测/微调即违约。**结论：不用，且内部流程也要禁。**
5. **「高级感要材质」vs「正文不叠纹理」**：R01 与 README 都要求正文区零纹理；本报告的纸纹方案用 `mask-image` 把正文列挖空来同时满足两者——但这需要实测验证 mask 在 WebView2 下的渲染与重排成本（**未实测**）。
6. **企鹅式版式的诱惑**：横带/竖栅格/满版蓝都很好看，但都是具体出版社的商业外观。本报告只取「通用手法」，并在规格里逐条写明禁止复刻的组合。

**缺口 / 未核实（本轮无法取得一手来源）**

- `web_search` 全程 429；`source_check` 未使用。**所有结论均来自直接抓取**，无第三方交叉验证。
- **Midjourney 条款**（`docs.midjourney.com` / `midjourney.com/terms-of-service` 均 403）→ 待核实。
- **Storyset / Freepik 许可**（403）、**ManyPixels 免费插画库许可**（`/license` 404，官网已改付费服务）、**Humaaans 许可**（页面无许可段落）、**Streamline Icons 许可**（LICENSE 路径 404）→ 全部待核实，**核实前不得使用**。
- **SF Symbols 许可条款**（官方页面只有产品介绍）→ 待核实；默认不用。
- **FLUX.1 [schnell] 许可**（仓库 401）→ 待核实。
- **美国版权局 Part 3（生成式 AI 训练）报告**：两个候选 URL 均 404，版权局 AI 专页的公告列表只到 2025-01-29 → 待核实。
- **Iconoir 的描边宽度**（`icons/book.svg` 路径返回空内容，仓库结构与预期不符）→ 待核实。
- **Twemoji / Noto Emoji 图形许可** → 待核实（本报告只核实了 Fluent Emoji = MIT）。
- **企鹅/鹈鹕/文库本/线装的史料**均为维基百科条目级证据，未取得出版社官方史料或设计史一手文献；其中鹈鹕条目的尺寸单位明显有误（mm），本报告不引用。
- **未实测**：纸纹 3% / 2.2% 不透明度在九套空间下的实际对比度与观感；`mask-image` 在 WebView2 中的重排成本；10 个封面风格在 38×52 缩略尺寸下的可辨认度；GPUI 侧平铺 PNG 的绘制成本。
- **未核实**：`gpui-kit` 0.9.0 的 `IconName` 是否 100% 来自 Lucide（本报告按图标命名 `CircleAlert` / `Sparkles` / `Volume2` / `ListTree` / `LibraryBig` 与 Lucide 命名一致推断，**未读 gpui-kit 源码**）。

## 来源清单

**保留（一手 / 权威，已逐个抓取核对）**

- <https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE> — ISC + Feather 派生图标清单（决策关键）。
- <https://raw.githubusercontent.com/lucide-icons/lucide/main/README.md> — 2000+ 图标、Feather fork 关系。
- <https://lucide.dev/guide/design/icon-design-guide> — 24×24 / 2px / 圆头 / 间距规范（R01 已引，本轮复核）。
- <https://raw.githubusercontent.com/Remix-Design/remixicon/master/License> — Remix Icon License v1.0 全文（2026-01，决策关键）。
- <https://github.com/Remix-Design/RemixIcon/issues/1069> — 许可变更公告 + Backstage/CNCF 与 Debian/FSF 的合规反馈。
- <https://raw.githubusercontent.com/phosphor-icons/core/main/LICENSE>、<https://raw.githubusercontent.com/phosphor-icons/homepage/master/README.md>、<https://raw.githubusercontent.com/phosphor-icons/core/main/assets/regular/book.svg> — MIT、6 字重、16px 起稿、256 网格填充路径。
- <https://raw.githubusercontent.com/iconoir-icons/iconoir/main/LICENSE>、<https://raw.githubusercontent.com/iconoir-icons/iconoir/main/README.md> — MIT、24×24、1,671 SVG。
- <https://raw.githubusercontent.com/tabler/tabler-icons/main/LICENSE>、<https://raw.githubusercontent.com/tabler/tabler-icons/main/README.md> — MIT、24×24、2px、7,027 图标。
- <https://github.com/tailwindlabs/heroicons>（本地克隆后读 `LICENSE` 与 `optimized/24/outline/*.svg`）— MIT、24 outline = 1.5px round cap/join。
- <https://raw.githubusercontent.com/feathericons/feather/master/icons/book.svg> — 24×24、stroke-width 2。
- <https://raw.githubusercontent.com/google/material-design-icons/master/LICENSE> — Apache-2.0 全文。
- <https://raw.githubusercontent.com/Templarian/MaterialDesign/master/LICENSE> — MDI 的自相矛盾条款。
- <https://developer.apple.com/sf-symbols/> — 7,000+ 符号、9 字重、Draw On/Off、Variable Rendering（**无许可条款**）。
- <https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/LICENSE>、<https://github.com/microsoft/fluentui-emoji> — MIT + 资产目录结构。
- <https://www.openpeeps.com/> — CC0 官方声明。
- <https://www.opendoodles.com/> — CC0 官方声明。
- <https://undraw.co/license> — 可商用 + 禁再分发/竞品汇编 + **禁一切 AI/ML 用途**（决策关键）。
- <https://blush.design/license> — 可商用 + 禁转售/再分发/周边/声称所有权。
- <https://lottiefiles.com/page/license> — Lottie Simple License (FL 9.13.21) 同条款要求（决策关键）。
- <https://raw.githubusercontent.com/rive-app/rive-runtime/main/LICENSE>、<https://raw.githubusercontent.com/airbnb/lottie-web/master/LICENSE.md> — 运行时 MIT。
- <https://huggingface.co/stabilityai/stable-diffusion-xl-base-1.0/blob/main/LICENSE.md> — CreativeML Open RAIL++-M，输出权利声明。
- <https://huggingface.co/black-forest-labs/FLUX.1-dev/blob/main/LICENSE.md> — FLUX.1 [dev] Non-Commercial License v1.1.1（决策关键）。
- <https://www.copyright.gov/ai/Copyright-and-Artificial-Intelligence-Part-2-Copyrightability-Report.pdf>、<https://www.copyright.gov/ai/> — Part 2 结论逐字引用；Part 2 发布日 2025-01-29。
- <https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feTurbulence>、<https://developer.mozilla.org/en-US/docs/Web/SVG/Reference/Element/feDisplacementMap> — 属性集与官方示例。
- <https://en.wikipedia.org/wiki/Penguin_Books>、<https://en.wikipedia.org/wiki/Pelican_Books>、<https://ja.wikipedia.org/wiki/文庫本>、<https://zh.wikipedia.org/wiki/線裝書> — 封面设计史事实（条目级证据）。

**弃用 / 未采用**

- `https://www.freepik.com/license`、`https://storyset.com/license`、`https://docs.midjourney.com/...`、`https://www.midjourney.com/terms-of-service` — 403，未取得。
- `https://www.manypixels.co/license` — 404；`https://www.manypixels.co/illustrations` 已改为付费设计服务页，免费库许可未取得。
- `https://www.humaaans.com/` — 页面无许可段落。
- `https://raw.githubusercontent.com/streamlinehq/streamline-icons/master/LICENSE` — 404。
- `https://huggingface.co/black-forest-labs/FLUX.1-schnell/...` — 401（需授权）。
- `https://www.copyright.gov/ai/Copyright-and-Artificial-Intelligence-Part-3-...`（两个候选 URL）— 404。
- `https://raw.githubusercontent.com/iconoir-icons/iconoir/main/icons/book.svg` — 返回空内容，描边宽度未核实。

**本仓内已核对的实现文件（只读）**

- `DESIGN.md`（v2.4，§2.2 / §2.3 / §3.1 / §3.4.2 / §3.4.3 / §6.3 / §8-05）
- `crates/desktop/src/app/theme_meta.rs`（`theme_cover_palette` / `spine_shadow_color` / `spine_highlight_color` / `scene_asset_for`）
- `crates/desktop/src/app/shelf.rs`（封面兜底、`online_spine_tag`、`online_window_scene`）
- `crates/desktop/src/app/themes_view.rs`（主题卡与画廊图、IconName 用法）
- `crates/desktop/src/quotecard.rs`（票根印章与排版纪律常量）
- `crates/desktop/Cargo.toml`（`gpui-kit = "=0.9.0"`、`image` 带 `png` feature、仓库 `license = "MIT"`）
- `web/src/reader.css`、`web/src/index.html`（图标线宽、`#paper-vignette`、`#ambient-light`、无纸纹）
- `docs/research/round2/R01-calm-premium-visual-spec.md`、`docs/research/README.md`、`docs/research/round2/README.md`（旧结论，已读，避免重复）
