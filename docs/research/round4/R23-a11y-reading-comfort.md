# R23 · 无障碍与阅读舒适科学（第四轮增量）

> **增量定位**　`docs/research/round3/R19-accessibility-inclusive-ux.md`（WCAG 2.2 全 86 条适用版、EPUB `epub:type`→role 映射、NVDA 原生选区、axe 4.14、COGA、CDP AX 树）与 `docs/research/round2/R10-accessibility-2026.md`（WCAG 2.2 新增 9 条、WCAG 3/APCA、EPUB A11y 1.2、focusgroup、AccessKit、AxeWindowsCLI）已覆盖标准与工具面。本轮只补：**① 阅读舒适的实证参数（行长 / 字号 / 行距 / 对比 / 暗色 / 屏材 / 眨眼 / 疲劳）并给出与 clreq 的逐项对账；② 2025–2026 年把「阅读障碍字体」「仿生阅读」证伪的一手研究；③ WCAG 3.0 草案里与阅读器直接相关的三条新要求；④ EN 301 549 V4.1.1、Windows「对比度主题」、WebView2 渲染无障碍开关、AccessKit 口令泄露修复等平台事实；⑤ 现有源码的逐条差距（含 R19 清单的落地复核）。**
> **证据分级**　官方文档｜一手源码（本仓库或上游仓库文件）｜评测（同行评议研究）｜社区反馈｜推断（我的推导，需自行验证）。
> **检索限制（如实记录）**　本轮 `web_search` 的 Exa 通道**全程 429**（`tavily` 无密钥），DuckDuckGo 触发人机验证、Bing 返回无关结果。因此外部事实改为两条路径：**① NCBI E-utilities（`esearch`/`efetch`，PubMed 官方 API）做检索 + 取摘要原文；② 直接 fetch 权威 URL（w3.org / etsi.org / learn.microsoft.com / github.com / raw.githubusercontent.com / developer.mozilla.org / pmc.ncbi.nlm.nih.gov）。** 结论：**本轮无任何「社区反馈」类证据**；所有数字均来自摘要原文或规范正文，未取到全文的数字不写。PubMed 摘要页（`pubmed.ncbi.nlm.nih.gov/<pmid>/`）为 JS 渲染、fetch 失败，故一律用 `efetch` 取文本摘要；`etsi.org` 的 EN 301 549 PDF 用 answer 模式抽取，抽取范围有限（见「矛盾与缺口」）。

---

## 摘要（5 条，可执行）

1. **R19 的 P0 清单已全部落地（源码复核），本轮把重心移到「阅读舒适参数」本身。** 一手核对：`Alt+M` / `Shift+F10` 进微墨条与 `returnFocusToSelection()`（`web/src/reader.ts`）、`Alt+Shift+方向键` 选文（`extendSelectionByUnit`）、`#status` 失败改 `role="alert"` + `aria-live="assertive"`（`setStatus`）、`#jump-back-pin`「不再自动消失」+ 悬停/聚焦暂停倒计时、`web/tests/a11y.spec.ts` 的 `WCAG_TAGS` 已含 `wcag22aa` 且显式启用 `target-size`、四色墨痕形状（`.hl-dot[data-color]` / `.margin-mark[data-color]`）、`#fn-close` 32px。**仍未落地：EPUB `epub:type`→role 与内容文档 `lang`（R19 P0-5）。**
2. **不要做「阅读障碍字体」，也不要做「仿生阅读」；要做的是「字距」。** 2026 年元分析（15 项研究、91 个效应量、N=688）：OpenDyslexic / Dyslexie 类字体对阅读速度与准确率**无可靠效应**，g = −0.04，95% CI [−0.15, 0.07]，p = 0.5。三项 2025–2026 眼动研究（含一项预注册）一致否定仿生阅读，其中一项的结论是「相对不加粗反而有代价」。真正有证据的是**加大字距**：Zorzi 等 2012（PNAS）在 14pt 正文上把字距加 2.5pt，74 名阅读障碍儿童**错误减半、速度 +0.3 音节/秒**（相当于意大利阅读障碍儿童一学年的进步），且该效应**与行距无关**、对阅读水平匹配的正常儿童不显著。**我们的排版控制台目前没有字距 / 词距 / 段距任何一项。**
3. **暖光滤镜可以留，但文案里不能出现「助眠」。** 2026 年双盲 RCT（96 人、3 个月）：蓝光过滤镜片显著改善 CVS-Q（P=0.004）、Asthenopia（P=0.001）、OSDI（P=0.002）与泪膜破裂时间（P=0.002），但对**调节、双眼视与睡眠相关参数全部无显著影响**（均 P>0.05）。同时 2026 年 22 项研究（N=14,763）的元分析给出屏幕暴露与偏头痛/头痛 OR 1.60（95% CI 1.38–1.86），但 **GRADE 证据等级为低**。→ 暖光只按「缓解视疲劳症状」表述，不承诺睡眠。
4. **WCAG 3.0 草案里有一条与阅读器直接相关、而我们没做的要求：「Text customizations retained」——被导出 / 保存 / 打印的内容必须保留用户施加的文本外观定制。** 我们的票根 PNG、书摘卡、手账 / 单书 Markdown 导出都不继承字号 / 行距 / 版心 / 空间。同一节还有「Text size adjustable：可放大到平台默认正文字号的 200%」（我们 32px 上限 = Chromium 默认 16px 的 200%，**恰好压线**）与「Blocks of text adjustable：行宽 / 行高 / 对齐可调」（我们已满足行宽、行高、对齐，缺行内 / 块外边距与字词间距）。
5. **读屏自动化有一个前置条件，不注意会让测试「假绿」：WebView2 的渲染进程无障碍是「检测到读屏才按需开启」。** 官方 flag 文档写明 `force-renderer-accessibility` 的作用是「强制开启渲染进程无障碍，而不是在检测到读屏时按需开启」，且**该 flag 仅供开发期**。→ R19 建议的 CDP `Accessibility.getFullAXTree` 用例必须先开这个 flag（或真跑 NVDA），否则可能拿到空树并通过断言。

---

## 关键发现

### 1. 中文行长的硬数字（clreq，官方文档，高）

**结论：** W3C《中文排版需求》（clreq，Group Note Draft）给出可直接当验收阈值的数字：
- **正文行长**：多数书籍在 **17–40 字**；为避免频繁换行与串行，**正文行长不应少于 10 字**；**横排不应超过 48 字**、竖排不超过 55 字。
- **行长应为字号的整数倍**（汉字为正方形字框、密排，除段落末行外各行行首行尾对齐）。
- **最小字号**：内文最小用到**六号字（7.875pt ≈ 2.8mm）**，再小「由于汉字结构复杂，较难阅读」。
- **行距**：版心行距**多半介于字号的 50%–100%**；行长较短或字号较小时行距相对较小；**「行距一般不会超过字型大小，就算超过字型大小，也不会因而增加易读性」**。
**来源：** <https://www.w3.org/TR/clreq/>（本次 fetch 全文后用 `findText` 定位 §6.4/§7.1.1）
**证据类型：** 官方文档 ｜ **置信度：** 高（原文逐字取回）

**对项目的直接含义（推断）：** `DESIGN §2.4` 的 `max-width: min(var(--glow-width), 44em)` 已经把行长封在 44 字（≤48 ✅）；默认 680px / 19px ≈ **35.8 字**（落在 17–40 ✅）。两处越界：① **行距上限 2.2 超出 clreq 的「不超过字号」**（clreq 的上限对应 line-height 2.0）；② **字号 32px + 版心 540px 时行长只有 16.9 字**，掉到「多数书籍 17–40」的下缘（仍 ≥10，不违规但体验差）。

### 2. 字距是唯一有可靠证据的「阅读障碍友好」排版干预（评测，高）

**结论：** Zorzi 等（PNAS 2012；74 名 8–14 岁阅读障碍儿童，34 名意大利语 + 40 名法语；Times-Roman 14pt 黑白印刷）：把标准字距**加 2.5pt**（例：意大利语 `il` 中 i 与 l 的间距从 2.7pt 变为 5.2pt），词间距改为**三个空格**，行距加倍。结果：**错误数减半**（交叉设计，F(1,70)=35.16，P<0.0001），**速度提升约 0.3 音节/秒**（F(1,70)=27.96，P<0.0001）。实验 2（20 名意大利儿童，两篇严格匹配的文本、正常文本也加倍行距以剥离行距混淆）：错误 **6 vs 11.8**（t(19)=4.22，P<0.001）、速度 **1.87 vs 1.64 音节/秒**（P<0.05）；第二次会话 **4.95 vs 13.5** 错误、**2.07 vs 1.72** 音节/秒。**与阅读水平匹配的正常儿童对照组无显著获益**（准确率 P=0.1；速度 1.87→1.93，P>0.3）→ 效应是阅读障碍特异的。文中同时引述：**熟练成人读者的字距被加倍时阅读速度会下降**。
**来源：** <https://pmc.ncbi.nlm.nih.gov/articles/PMC3396504/>（全文 fetch）；摘要 <https://pubmed.ncbi.nlm.nih.gov/22665803/>
**证据类型：** 评测（同行评议，全文已读） ｜ **置信度：** 高（数字逐项取自正文）

**补充（同一主题，成人）：** Sjoblom 等 2016（Br J Educ Psychol；24 名阅读障碍 + 24 名非阅读障碍大学生）：大字距**普遍**提升阅读速度，并在阅读障碍读者中提升准确率；彩色覆盖片（coloured overlays）证据矛盾。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/27629067/> ｜ **置信度：** 中（摘要；样本小）

### 3. 「阅读障碍字体」被 2026 年元分析证伪（评测，高）

**结论：** Azzarello 等（Ann Dyslexia 2026;76(3):635-657）：纳入 **15 项实证研究、91 个效应量、N=688**，随机效应模型下**阅读障碍友好字体（OpenDyslexic、Dyslexie 等）相对 Times New Roman / Arial 等常规字体，在速度与准确率上均无一致或可靠效应**，总体效应量 **g = −0.04，95% CI [−0.15, 0.07]，z = −0.67，p = 0.5**。作者结论：某些排版特征可能有助易读性，但专用字体不提供实质收益。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/42536336/> ｜ **证据类型：** 评测（元分析） ｜ **置信度：** 高

**交叉验证：** Machado 等 2025（Behav Anal Pract；成人）：Dyslexie 与其他字体在准确率与效率上**无显著差异**，但被试的满意度与偏好不同 → 「给选择，不承诺收益」。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/41523822/> ｜ **置信度：** 中

### 4. 拥挤效应（crowding）是机制，且 ADHD 儿童同样存在（评测，中）

**结论：** Liu 等（Ann Dyslexia 2025;75(1):96-109；北京师范大学 / 北大六院）：用 Pelli 字体数字刺激测**中央凹拥挤**，DD、DD+ADHD 与**单纯 ADHD** 三组均显著强于正常发育组；DD 组较慢的最大阅读速度与较高的阅读敏锐度可由更强的中央凹拥挤预测。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/39325273/> ｜ **置信度：** 中（摘要）
**推断：** 这为「加大字距」提供了机制解释（Zorzi 亦以此为假设），并说明该选项对 ADHD 读者同样可能有帮助——但**没有直接证据证明 ADHD 读者加大字距有效**，不得在文案中这样写。

### 5. 仿生阅读（Bionic Reading）被三项独立研究否定（评测，高）

**结论：**
- Zhang / Zhao / Wang（Acta Psychol 2026;270:107723，二语学术阅读眼动研究）：标准仿生格式（Bold Start）对阅读效率与理解准确率**均无可靠促进**；把加粗位置换到词尾同样无效；而**更强的词内显著性（Bold to Gray / Gray to Bold）反而降低阅读效率**且不提升理解。
- Beelders（J Eye Mov Res 2025;18(5):49）：仿生字体**不显著改变眼动**——注视时长、注视次数、阅读速度均无显著差异；注视点**分布在整个词上而非只落在首字母**，被试无法「自动补全」；对低频词无促进。
- Spear 等（Atten Percept Psychophys 2025;87(4):1270-1286，**预注册**）：加粗前半词**未促进**阅读（相对加粗中间或后半），且**相对不加粗的常规阅读有代价**；任何个体差异亚组都未发现收益。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/42685589/>、<https://pubmed.ncbi.nlm.nih.gov/41149951/>、<https://pubmed.ncbi.nlm.nih.gov/40240742/>
**证据类型：** 评测 ｜ **置信度：** 高（三项独立、方向一致）

### 6. ADHD： accommodations 证据薄，**朗读**是唯一有 RCT 支持的（评测，中高）

**结论：** Lovett & Nelson（JAACAP 2021;60(4):448-457，系统综述；检索 510 篇、纳入 68 篇）：**大多数教育 accommodations 都拿不出「对 ADHD 学生特异」的收益证据**，常见项（如延长考试时间）支持性实验研究很少；**例外是朗读（read-aloud） accommodations——有两项随机实验发现对低年级 ADHD 学生的特异收益**；学生与教职人员对 accommodations 流程普遍矛盾与不满。同期社论（Arnold）称之为「不方便的发现」，并提醒 accommodations 常被用来替代更贵但有证据的治疗。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/32745597/>、<https://pubmed.ncbi.nlm.nih.gov/33359026/>
**证据类型：** 评测 ｜ **置信度：** 中高（综述为定性综合，非元分析）
**推断：** 本项目的**听书（TTS）**正好落在这条唯一有证据的干预上，却藏在「工具 → 更多 → 听书」二级入口里；把它当成 ADHD / 阅读障碍读者的**一等入口**（例如在排版抽屉或命令面板里给一个「朗读这一章」）比再加排版开关更有依据。**注意：不构成医疗建议，文案不得暗示疗效。**

### 7. 屏幕与视疲劳：DES 50–90%，但「屏幕让眨眼变少」的说法要收紧（评测，中高）

**结论：** Ahmed Saleh（Cureus 2026;18(8):e114181，批判性叙述综述）：
- **数字视疲劳（DES）**在常规设备使用者中报告率 **50–90%**，而**干眼病（DED）**本身按诊断标准为 **5–50%**——两者不可混用。
- **屏幕阅读时眨眼率下降主要由认知任务需求驱动，而非屏幕本身**：一项「数字阅读 vs 纸质阅读严格匹配」的对照**未发现眨眼率差异**。
- **不完全眨眼（incomplete blinking）在数字设备上更高**，且与干眼体征/症状独立相关（但该数据为横断面，未测设备暴露，不能证明因果）。
- **20-20-20 法则与口服 omega-3 只有低确定性证据**；一项大型 RCT 发现 omega-3 对干眼整体无效。TFOS 2023 生活方式报告指出：尚无研究系统追踪「停止数字设备暴露后眼表指标如何随时间变化」。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/42708154/> ｜ **置信度：** 中高（叙述综述，逐条引证）

**支撑数据（两项 2026 年原始研究）：**
- Chen 等（Ocul Surf 2026;42:184-191；21 名健康成人、2 小时密集手机使用）：游戏任务中**眨眼频率持续降低、不完全眨眼率升至约 60%**；IBR 随时间上升并与角膜荧光素染色正相关（**OR = 1.19，P = 0.01**）；近距离观看与游戏任务症状更重（均 P<0.001）。<https://pubmed.ncbi.nlm.nih.gov/42603700/>
- Naghdi 等（Beyoglu Eye J 2026;11(2):127-132；58 名 CVS-Q ≥ 6 的学生、20 分钟连续阅读）：20 分钟近距离任务后出现近视性偏移；**远眺休息的屈光恢复绝大部分发生在最初 20 秒内**（球镜 P=0.007、等效球镜 P=0.005），20→60 秒与 60→120 秒的改善递减且多数不显著 → 客观上支持「20 秒远眺」，并提示**更频繁的短休息优于更长的偶发休息**。<https://pubmed.ncbi.nlm.nih.gov/42549129/>

### 8. 主动眨眼干预有效，但效应量不大（评测，中）

**结论：** Lin 等（Curr Eye Res 2026-12-08 在线，PROSPERO CRD420261446132，检索至 2026-03-31）：随机比较中，干预**延长非侵入性泪膜破裂时间 1.86 秒（95% CI 0.71–3.01）**、**降低 OSDI 3.65 分（95% CI −5.13 至 −2.16）**；单臂分析中不完全眨眼下降 **21.27 个百分点**（约每 10 次眨眼少 2 次不完全眨眼）。结论：完全闭合或「紧闭-再睁开」的眨眼训练可作为干眼与数字视疲劳的**低风险辅助手段**。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/43152986/> ｜ **置信度：** 中（元分析但异质性未在摘要中给出）

### 9. 暖光 / 蓝光过滤：改善症状，**不改善睡眠**（评测，中高）

**结论：** Sahihalnasab 等（Clin Optom 2026;18:655502；**前瞻、随机、双盲、平行组**，96 名健康青年，随机分到蓝光过滤 / 紫外过滤 / 清光镜片，随访 3 个月）：组×时间交互显著——**CVS-Q P=0.004、Asthenopia 问卷 P=0.001、OSDI P=0.002**，并伴**泪膜破裂时间延长（P=0.002）**；**调节、双眼视与睡眠相关参数均无显著纵向效应（全部 P>0.05）**。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/43121999/> ｜ **置信度：** 中高（RCT）
**推断：** `DESIGN §8 第 09 项`的「护眼暖光」可以保留，**但所有文案只能表述为「缓解视疲劳症状」，不得出现「助眠 / 改善睡眠 / 褪黑素」**；同理不得声称影响昼夜节律。

### 10. 屏幕暴露与偏头痛：OR 1.60，但证据等级低（评测，中）

**结论：** Gowda 等（J Neurol 2026;273(9):525；PROSPERO CRD420261404162；22 项研究、N=14,763；10 项可合并）：**较高屏幕暴露与偏头痛/头痛风险升高相关，合并 OR 1.60（95% CI 1.38–1.86，P<0.001）**，异质性中等（I²=60%，Q=22.3，P=0.008），**95% 预测区间 1.03–2.48**；成人亚组 OR 1.87、儿童青少年 OR 1.46；**证据确定性 GRADE 为低**（自报暴露、横断面、混杂与发表偏倚）。屏幕暴露与睡眠障碍相关（18/22 项），与眼部不适相关性不一致（14/22）。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/42603831/> ｜ **置信度：** 中（主要结局 GRADE 低）

### 11. 暗色界面：避免「黑底饱和蓝字」（评测，中）

**结论：** Ramasubramanian 等（Br Ir Orthopt J 2026;22(1):73-83；30 名健康青年，iPad、观看距离 50cm）：不同颜色文字对**调节滞后**有显著主效应（P<.001）——**蓝光刺激的调节滞后最大（平均 0.61 D），红光最小（0.18 D）**；主观上**蓝色被认为最远、最难读（76.67% / 73.33%）**，**黄色最易读（53.33%）**。作者结论：这是暗色主题视觉人体工学的生理依据，**应避免用短波长、高饱和的文字承担阅读任务**。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/41797875/> ｜ **置信度：** 中（单中心、青年样本、摘要）
**对项目的直接含义（推断）：** 三套暗色空间的正文字色饱和度都很低（`night #E8EFEA`、`lantern #F5E9D6`、`prism #E7EDF5`）→ 风险低；但**正文链接用 `accent`**（`styles()` 的 `'a':{'color':'var(--glow-accent) !important'}`），`prism` 的 accent 是 `#7FA9CE`（饱和 44.6% 的蓝）落在暗纸 `#161F2B` 上 → 建议暗色空间的正文链接改用墨色 + 下划线，accent 只用于下划线 / 焦点环 / 短标签。**注意：这与 1.4.1（颜色不得是唯一提示）方向一致，是顺带收益。**

### 12. 中文可读性的视力换算：汉字需要比 ETDRS 视力表大 1.7–2.0 倍（评测，中）

**结论：** Wang 等（Taiwan J Ophthalmol 2022;12(1):68-73；1243 个常用繁体字按笔画分三组；42 只健康眼）：繁体汉字近用表的**最小可读字号（0.33 ± 0.09 logMAR）显著大于 ETDRS 近用表测得的近视力（0.06 ± 0.05 logMAR，P<0.001）**；**识别汉字需要比视力表 acuity 放大 0.22–0.30 logMAR（1.7–2.0 倍）**；**笔画 10–17 与 18–25 画两组的最小可读字号显著大于 2–9 画组（P<0.001）**。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/35399968/> ｜ **置信度：** 中（健康眼、非低视力人群、繁体字）
**推断：** 这给「中文正文不宜低于 16px」提供了比 clreq（六号字 ≈ 10.5px，印刷口径）更贴近屏幕的论证，也解释了为什么**高笔画密度汉字在 16px 下最先糊掉**。当前默认 19px 合理；16px 下限对密集笔画文本偏紧，建议要么把下限提到 18px，要么在 16–17px 档位给一行「笔画较多的字会变糊，可再大一号」的中性说明（不新增常驻控件）。

### 13. 字号 / 行长 / 行距对理解的影响：证据比直觉弱（评测，中）

**结论：** Katzir 等（PLoS One 2013;8(9):e74061；100 名二年级与五年级儿童）：二年级**减小字号与加长行长都显著降低理解成绩**，**行距无影响**；五年级**减小字号反而提高理解成绩**，行长与行距均无影响（作者用「desirable difficulty」解释）。Ganayim & Ibrahim（Hum Factors 2013;55(2):323-32；210 名阿拉伯语学生）：**单栏长行**的理解成绩优于多栏中短行；**行距无显著效应**。
**来源：** <https://pubmed.ncbi.nlm.nih.gov/24069266/>、<https://pubmed.ncbi.nlm.nih.gov/23691828/> ｜ **置信度：** 中
**推断：** 「行距调到 2.2 更护眼」这类说法**没有理解层面的证据**；行距的收益主要在**减少串行**（clreq 的表述是「避免频繁换行、串行」）与主观舒适。因此把行距上限从 2.2 收到 2.0 不会损失可验证的收益。

### 14. 屏材：e-ink 与 LCD 的证据**互相矛盾**（评测，中）——记录不静默解决

**结论：** Benedetto 等（PLoS One 2013;8(12):e83676；三种条件、间隔约 10 天的长时间阅读）：**LCD（Kindle Fire HD）的视觉疲劳显著高于 e-ink（Kindle Paperwhite）与纸质书**，e-ink 与纸之间**无差异**（客观指标为每秒眨眼次数，主观为 Visual Fatigue Scale）。<https://pubmed.ncbi.nlm.nih.gov/24386252/>
**反证：** Siegenthaler 等（Ophthalmic Physiol Opt 2012;32(5):367-74；长时间阅读 e-Ink vs LCD）：**两者的主观与客观指标都非常相似**；结论是「**决定阅读体验的不是技术本身，而是图像质量**」。<https://pubmed.ncbi.nlm.nih.gov/22762257/>
**证据类型：** 评测 ｜ **置信度：** 中（两项结论冲突；设备与年代不同）
**推断：** 不要在产品里宣称「e-ink 模式更护眼」。`GLOW_EINK=1` 目前的价值是**去材质**（`DESIGN §2.2 v2.5`），这一点没有争议；它**尚未覆盖 WebView**（见差距 §5）。

### 15. WCAG 3.0 仍是 2026-09-10 工作草案，但 §2.2.1 的形状已经可用（官方文档，高）

**结论：** `https://www.w3.org/TR/wcag-3.0/` 当前版本仍是 **Working Draft，10 September 2026**（与 R10 记录一致，无更新）。但「2.2.1 Text appearance」下的要求文本已经成形，且**数值全部留空**：
- **Blocks of text readable (minimum)**：默认呈现需满足 `@@[values to be determined]`，项为 **inline margin / block margin / line length / line height**；**编辑注专门征集「非拉丁文字」的研究**。
- **Text style readable (minimum)**：typeface / font size / font width…
- **Blocks of text adjustable**：呈现**可被调整**（不丢内容与功能）到上述数值，项含 **line length / line height / justification**；注：要求是「文本可被操作、样式属性可被覆盖」。
- **Text size adjustable**：文本可放大到**平台默认正文字号的至少 200%**。
- **Text color adjustable**：前景与背景色可调且不丢内容；注：可由**用户代理（含操作系统、浏览器、辅助技术）**或内容作者实现。
- **Text customizations retained**：**被导出、保存或打印的内容保留用户施加的文本外观定制**（Applies when the page/view can be exported, saved, or printed）。
- 术语表 **user-manipulable text**（Developing）：用户可调整的文本，列举项包含 **line/word/letter spacing、color、line length、typographic alignment、wrapping、columns、margins、下划线/斜体/粗体、font face/size/width、大小写、行尾连字符、链接**。
- 对比度要求仍是占位：`@@[contrast measure to be determined]`，编辑注写明 **The contrast algorithm used in WCAG 3 is yet to be determined**，并提示「若算法不覆盖红绿色觉缺陷（CVD），可能需要单独一条要求」。
**来源：** <https://www.w3.org/TR/wcag-3.0/>（fetch 全文后用 `findText` 定位）
**证据类型：** 官方文档（草案） ｜ **置信度：** 高（引文逐字）；**不适用**于合规判定

### 16. EN 301 549 V4.1.1 已发布并引用 WCAG 2.2（官方文档，中高）

**结论：** ETSI 目录 `301549/` 下最新版本目录为 **`04.01.01_60`（2026-09-02）**，文件 `en_301549v040101p.pdf`；PDF 首页信息为 **EN 301 549 V4.1.1**，**采用日期 2026-08-24**，标题「Accessibility requirements for ICT products and services」；**第 9 条引用 WCAG 2.2**（规范性引用写作「W3C Recommendation (12 December 2024)/ISO/IEC 40500:2025」）。
**来源：** <https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf>（answer 模式抽取）；目录 <https://www.etsi.org/deliver/etsi_en/301500_301599/301549/>
**证据类型：** 官方文档 ｜ **置信度：** 中高（版本号 / 日期 / WCAG 版本来自 PDF 抽取；**「电子书阅读器是否在适用产品范围内」在抽取内容中未明确出现，标待核实**）
**意义：** R10 的「EN 301 549 V4.1.1 待复核」已核实；欧盟采购/合规语境下引用 **WCAG 2.2** 而非 2.1。

### 17. Windows「对比度主题」现在是四套主题，不是「高对比」单一项（官方文档，高）

**结论：** Microsoft Learn《Contrast themes》（页面 `updated_at` 2026-08-29）：对比度主题使用受限调色板（**对比度通常 ≥ 7:1**），目标是提升易读性、**降低视觉疲劳**；设置路径 *Settings > Accessibility > Contrast themes*；快捷键 **Left Alt + Left Shift + PrtScn**；若此前未选过主题，默认套用 **Aquatic**。**四套内置主题：Aquatic / Desert / Dusk / Night sky**，且用户可逐项改色。检测方式：`Microsoft.UI.System.ThemeSettings.HighContrast`（WinUI）；WinUI 应用应把 `HighContrastAdjustment` 设为 `None` 以免被强制成「白字黑高亮」。最佳实践要点：**不要用 `SystemColorGrayTextColor` 做次级正文或提示文字（只留给禁用态）**；**不要用 `SystemColorHotlightColor` 做超链接以外的事**；浮层 / 对话框等瞬态表面建议 **2px 真实边框**；**用户会改主题色，不要为了好看选色**。
**来源：** <https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes>
**证据类型：** 官方文档 ｜ **置信度：** 高
**推断：** `DESIGN §2.2 v2.5` 已如实登记「原生侧没有强制颜色通道（`crates/**` 无 `forced_color` / `high_contrast`）」。Windows 侧可用的落点是 Win32 `SystemParametersInfo(SPI_GETHIGHCONTRAST)` 与 `WM_THEMECHANGED` / `WM_SYSCOLORCHANGE`（**这两个 API 的具体签名本轮未核，标待核实**）——但**这只是把「是否处于对比度主题」读出来**；GPUI 侧要真正跟随还需要一套系统色映射，工程量不小，建议先只做「检测 + 提示 + 允许一键切到纸面对比最稳的空间」。

### 18. WebView2 渲染无障碍是按需开启的（官方文档，高）

**结论：** Microsoft Learn《WebView2 browser flags》（`updated_at` 2026-10-13）明确：
- `force-renderer-accessibility`：**强制开启渲染进程无障碍，而不是「检测到读屏时才按需开启」**；`disable-renderer-accessibility` 若存在则覆盖它。
- `msEnhancedTextContrast`：**改善文字对比度增强与 gamma 校正，使其与其他原生 Windows 应用的质量与清晰度一致**；启用后字体渲染**尊重用户的 ClearType Tuner 设置**。
- 另有 `force-color-profile`（srgb / generic-rgb）、`force-device-scale-factor` 等。
- 文档两次警告：**生产应用不要使用这些 flag**（可能被随时移除或改变行为）。
**来源：** <https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags>
**证据类型：** 官方文档 ｜ **置信度：** 高
**推断：** ① R19 建议的 CDP AX 树 / 色觉缺陷自动化用例，**必须在开发构建里加 `force-renderer-accessibility`（或真跑 NVDA）**，否则树可能为空而断言「通过」；② `msEnhancedTextContrast` 值得在开发期**评估**一次（我们把正文字色/纸色当最终合成色验对比度，但渲染层的文字对比增强与 gamma 未纳入考虑），若确有改善，应向 Microsoft 反馈寻求受支持路径，**不要直接带进生产**。

### 19. axe-core 最新仍是 4.14.1，且 4.14.1 改了固定定位元素的遮挡判定（官方文档 + 一手源码，高）

**结论：** GitHub releases 页最新为 **4.14.1**（项目 `web/package.json` 为 `^4.14.1`，一致）。4.14.1 明确写着：**「`position: absolute` 与 `fixed` 的元素现在会被正确归入 grid，这会**双向改变** `color-contrast` 与 `target-size` 的结果」**；另新增 `meta-viewport-scale` 对非法 `user-scalable` / `maximum-scale` 报违规。
**来源：** <https://github.com/dequelabs/axe-core/releases>
**证据类型：** 官方文档 ｜ **置信度：** 高
**推断：** 阅读面几乎全是 `position: fixed` 的浮层（`#zen-bar` z-60、`#zen-bottom-bar` z-60、`#jump-back` z-58、`#tts-bar` z-57、`#footnote-card` z-56、`#selection-pill` z-55、`#margin-markers` z-40、`#warm-filter` z-38、`body::before/after` z-30、`#paper-vignette` z-26、`#ambient-light` z-25），升级 4.14.1 后**对比度与目标尺寸的结论可能翻转**，必须重跑基线而不是沿用旧结论。

### 20. axei 的 `avoid-inline-spacing` 只看 `style` 属性，1.4.12 必须另测（一手源码，高）

**结论：** `lib/rules/avoid-inline-spacing.json`：`selector: "[style]"`，`impact: "serious"`，标签 `cat.structure / wcag21aa / wcag1412 / EN-301-549 / EN-9.1.4.12 / ACT`，`all: [important-letter-spacing, important-word-spacing, important-line-height]`，描述为「Ensure that text spacing set through style attributes can be adjusted with custom stylesheets」。
**来源：** <https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/avoid-inline-spacing.json>
**证据类型：** 一手源码 ｜ **置信度：** 高
**推断：** 我们的间距是通过**注入的 `<style>` 样式表**（`reader.ts::styles()`，且大量 `!important`）施加的，**不在 `[style]` 选择器范围内**，因此 **axe 永远不会报 1.4.12**。1.4.12 的真实敞口在「用户能否把这四个值调到规范值且不丢内容」，而我们的排版控制台**没有字距 / 词距 / 段距**（见差距 §2）。→ 1.4.12 必须用手工注入回归测，不能靠 axe 门禁。

### 21. AccessKit：口令内容泄露已在 0.35.2 修复（上游一手源码，中）

**结论：** `accesskit_windows` **0.35.2（2026-10-25）** 的修复项为 **「Avoid disclosing the content of password inputs (#841)」**；2026-12-06 的 0.35.3 仅为依赖升级。同期最新：`accesskit_winit 0.34.3`、`accesskit 0.25.2`、`accesskit_consumer 0.39.3`、`accesskit_macos 0.27.3`、`accesskit_unix 0.24.2`。
**来源：** <https://github.com/AccessKit/accesskit/releases>
**证据类型：** 一手源码（上游 release notes） ｜ **置信度：** 中（对上游为高；**对项目实际生效版本未知**）
**待核实：** `crates/desktop/Cargo.toml` 钉的是 `gpui-kit = "=0.9.0"` / `gpui-webview = "=0.9.0"`（`lb-wry = "=0.53.3"`），**其传递依赖的 `accesskit_windows` 版本本轮未能核实**（未读 `Cargo.lock`）。若 < 0.35.2，则**手账私密锁与 E2EE 口令输入框的内容可能通过 UIA 泄露给读屏/自动化客户端**——这既是隐私问题（`DESIGN §5`「锁先于渲染和查询」）也是安全边界问题。**建议作为独立核查项。**

---

## 可直接落地的规格

### A. 阅读舒适参数表（证据 + 数值 + 现状）

| 维度 | 证据给出的数值 | 证据来源 / 强度 | 现状（`DESIGN §2.3/§2.4` + `reader.ts`） | 判定 |
|---|---|---|---|---|
| 中文行长（横排） | 多数书籍 **17–40 字**；**≥10 字**；**≤48 字**；应为字号整数倍 | clreq（官方，高） | `max-width: min(var(--glow-width), 44em)` → 上限 44 字 ✅；默认 680px/19px ≈ **35.8 字** ✅ | 合规；边界见下两行 |
| 行长下限（大字号端） | 少于 10 字「频繁换行、串行」 | clreq（高） | 字号 32px + 版心 540px → **16.9 字**（17–40 区间下缘） | **建议**：版心下限随字号抬到 `max(540px, 20em)`，即 32px 时 ≥ 640px（20 字） |
| 行距 | 版心行距 **50%–100% 字号**；**不超过字号**；超过不增易读性 | clreq（高） | 范围 **1.5–2.2**，默认 1.85 | **建议**：上限收到 **2.0**（`§2.3` 需修订）；或保留 2.2 但在滑块 2.0 以上加中性说明 |
| 最小字号 | 印刷内文最小六号字 **7.875pt ≈ 2.8mm**；屏幕汉字需比视力表 acuity 大 **1.7–2.0 倍**，高笔画字更大 | clreq（高）；Wang 2022（中） | 范围 16–32px，默认 19px | 19px 合理；**16px 对高笔画汉字偏紧**（建议下限 18px，或在 16–17px 档给一行中性说明） |
| 字距（阅读障碍） | 14pt 正文 **+2.5pt（≈ +0.18em）**；词间距改三空格；行距加倍 → 错误减半、速度 +0.3 音节/秒；对阅读水平匹配对照**无**获益；**熟练成人字距加倍会变慢** | Zorzi 2012（高）；Sjoblom 2016（中） | **无任何字距 / 词距 / 段距控制** | **缺**（见 B-1）；必须 **opt-in、默认 0**，且文案注明证据来自拉丁文字儿童 |
| 专用「阅读障碍字体」 | 元分析 g = **−0.04** [−0.15, 0.07]，p = 0.5（15 研究 / 91 ES / N=688） | Azzarello 2026（高） | 未做（字体只有 Newsreader + 霞鹜文楷两套角色） | **不要做** |
| 仿生阅读 / 词内加粗 | 无促进；强显著性反而**降低**效率；预注册研究结论为「有代价」 | Zhang 2026 / Beelders 2025 / Spear 2025（高） | 未做 | **不要做** |
| 段距 | WCAG 1.4.12 要求 **2×字号** 可达；clreq 用首行缩进代替段距 | WCAG 2.2（高） | 默认 `p{margin-bottom:0.95em}`；`book_style` 归零；**无控制** | **缺**（并入 B-1） |
| 正文对比度 | WCAG 2.2 AAA ≥7:1（正文）；九套空间实测 12.57–14.09:1 | DESIGN §2.1（高） | 已按最终合成色要求复算 | 保持；**暖光滤镜需逐套复算**（见 B-4 的算例） |
| 暗色主题字色 | 黑底**饱和蓝**字：调节滞后最大 0.61 D、主观最难读 73.33%；黄色最易读 | Ramasubramanian 2026（中） | 三套暗色正文字色饱和度极低 ✅；**正文链接用 accent**（`prism` 为 44.6% 饱和的蓝） | **建议**：暗色空间正文链接改「墨色 + 下划线」，accent 只做下划线 / 焦点环 |
| 暖光 / 色温 | 蓝光过滤镜片改善 CVS-Q / OSDI / TBUT；**对睡眠、调节、双眼视无效应** | Sahihalnasab 2026 RCT（中高） | 「护眼暖光」已存在（`#warm-filter` multiply 12% / screen 6%） | 保留；**文案只说「缓解视疲劳症状」，禁「助眠 / 褪黑素 / 昼夜节律」** |
| 眨眼 / 干眼 | DES 报告率 50–90%（DED 5–50%，勿混用）；眨眼率下降**主要由任务需求驱动**；**不完全眨眼在数字设备更高**；主动眨眼训练 NIBUT **+1.86s**、OSDI **−3.65 分**、不完全眨眼 **−21.27pp** | Ahmed Saleh 2026（中高）；Lin 2026（中） | 无相关功能（但有「呼吸室」二级抽屉） | 见 Top 5-5；**必须标注证据强度** |
| 休息节奏 | 20 分钟近任务后，**屈光恢复绝大部分发生在最初 20 秒远眺**（球镜 P=0.007）；20-20-20 与 omega-3 仅低确定性证据 | Naghdi 2026（中）；Ahmed Saleh 2026（中高） | 有「静读计时」（1–180 分钟），无远眺提示 | 见 Top 5-5 |
| 屏材 | LCD vs e-ink 证据**冲突**（一项 LCD 更疲劳，一项无差异、关键是图像质量） | Benedetto 2013 / Siegenthaler 2012（中） | `GLOW_EINK=1` 只去**原生封面材质** | **不要宣称 e-ink 更护眼**；`GLOW_EINK` 应扩展到 WebView（见 B-6） |
| 屏幕暴露与头痛 | 合并 OR **1.60**（1.38–1.86），I²=60%，预测区间 1.03–2.48，**GRADE 低** | Gowda 2026（中） | — | 只能作背景，不得进产品文案 |
| 工位人因 | CVS 患病率 59.7%（370 人）；**屏幕水平高度不当 aOR 2.27**、女性 aOR 2.05、戴矫正镜 aOR 1.84 | Sezali 2026（中） | 版心居中、页脚单处进度 | 无需改动（可作为「不新增需要眼球上下扫视的常驻项」的支持证据） |
| 色觉缺陷 | 50 项研究系统综述：**男性显著高于女性**；**60 岁以上更易患红绿色觉缺陷**；糖尿病/高血压等全身病亦为风险因素 | Fayaz 2026（中） | 四色墨痕**已加形状**（圆/方/三角/菱形）✅ | 保持；老年 + 后天 CVD 是形状反馈的额外理由 |
| ADHD | 多数 accommodations 无特异证据；**朗读有 2 项 RCT 支持（低年级）** | Lovett & Nelson 2021（中高） | 听书藏在「工具 → 更多 → 听书」 | **建议**：把「朗读这一章」提升为一等入口（不新增常驻控件：命令面板 + 排版抽屉各一处） |

### B. 无障碍改进清单（P0 / P1 / P2）

**P0（阻断读屏或隐私边界，先做）**

1. **核实 `accesskit_windows` 版本是否 ≥ 0.35.2**（`crates/desktop/Cargo.toml` 钉 `gpui-kit = "=0.9.0"`；需查 `Cargo.lock` 的传递依赖）。若低于 0.35.2，**手账私密锁与 E2EE 口令输入框的内容可能通过 UIA 泄露**（`DESIGN §5`「锁先于渲染和查询」被绕过）。核查方式：`cargo tree -p accesskit_windows`（只读，不改仓库）；若确实偏低，升级路径属 native lane。**本轮未能核实，列为最高优先的待核项。**
2. **内容文档补 `lang` + `epub:type` → ARIA role**（`web/src/reader.ts::prepareContent` / `syncIframeCssVars`，当前**完全没有**）。R19 §B-7 的映射表可直接用（`doc-endnote` 已弃用不映射；`bodymatter/frontmatter/backmatter/titlepage/cover` 不映射；地标类需 `aria-label`/`aria-labelledby`）。`lang` 来源：导入器读 package 的 `dc:language`，缺省回退宿主语言。**三个连带收益**：① 3.1.1；② `hyphens: auto` 只有在有 `lang` 时才生效；③ 听书音色 / TTS 语言判定。**注意**：epub.js 的章节 iframe 是 `sandbox="allow-same-origin"`（`web/tests/a11y.spec.ts` 注释确认），脚本不能在内跑，**必须从父文档写 DOM**（`prepareContent` 已经在写样式与事件，路径成立）。
3. **TTS 条关闭钮的可访问名称不含可见文字**（`web/src/index.html` 的 `#tts-bar-close` 可见「×」，`reader.ts::syncTtsBarLabels()` 写 `aria-label="停止朗读"`）。同文件里 `#jump-back-close` 与 `#fn-close` 都已按 2.5.3 / axe `label-content-name-mismatch` 改成「× 关闭回退条」「× 收起注脚」，**只有这一处漏了**。改为「× 停止朗读」（`applyLocale` 与 `syncTtsBarLabels` 两处同步）。

**P1（明显影响可用性或合规，成本低）**

4. **强制颜色 / 高对比下 `#ambient-light` 未移除**（`web/src/reader.css` 的 `@media (forced-colors:active)` 只 `display:none` 了 `#paper-vignette,#warm-filter`，`#ambient-light` 仍在，且带 7.5% alpha 的径向渐变）。同理 `@media (prefers-contrast:more)` 目前**只重置滚动条**。补：
   ```css
   @media (forced-colors:active){#ambient-light{display:none}}
   @media (prefers-contrast:more){
     #warm-filter,#paper-vignette,#ambient-light{display:none}
     .zen-btn,.pill-action,.hl-dot,.margin-mark,#fn-close,#jump-back-go,#jump-back-close,#jump-back-pin{border:1px solid CanvasText}
   }
   @media (prefers-reduced-transparency:reduce){
     #paper-vignette,#ambient-light,#warm-filter{display:none}
     #zen-bar,#zen-bottom-bar,#selection-pill,#footnote-card,#jump-back,#tts-bar{background:var(--paper);box-shadow:none}
   }
   ```
   `prefers-reduced-transparency` 在 Windows 上对应「设置 → 个性化 → 颜色 → 透明度效果」（MDN），**Chromium/WebView2 的支持矩阵本轮未取到，标待核实**；**不依赖它**——`DESIGN §2.2 v2.5` 已有应用级「去材质总开关」（减少动效 / `App::reduce_motion()` / `GLOW_EINK`），把 Web 侧也接到同一个开关上是更稳的做法。
5. **`#zen-pct` / `#zen-remaining` 没有可访问名称**（`web/src/index.html` 里是裸 `<span>`；`reader.ts::updateProgressBar()` / `updateChapterRemaining()` 只写 `textContent`）。读屏在专注底栏里会读出光秃秃的「40%」。补 `aria-label`（随语言）：`#zen-pct` → 「全书进度 40%」；`#zen-remaining` → 「本章约 12 分钟」。**注意**：`#zen-pct` 是页脚唯一进度的镜像，`DESIGN §1.2` 禁止第二处进度——加 `aria-label` 不新增可见项，也不新增 live region（不要设 `aria-live`，否则翻页时会被反复播报）。
6. **导出 / 保存的内容不继承排版定制**（WCAG 3 草案「Text customizations retained」）。票根 PNG（`DESIGN §4.3`）、书摘卡三模板与长图（`§4.4`）、手账 Markdown / Obsidian Vault / Notion CSV / 单书 Markdown（`§8 第 28 项`）都不读 `BridgeTheme` 的字号 / 行距 / 版心 / 空间。**最小可行版本**：PNG 类导出在生成时读当前 `theme` 的 `font_size` / `line_height` / `width` 与空间令牌做**等比缩放**（保持模板安全区与 300 字上限不变），并在导出确认里用一行普通文字说明「已按你当前的字号与行距排版」；Markdown 类无法承载排版，改为**在导出文件头写一行注释记录当时的字号 / 行距 / 版心 / 空间 id**，并提供一个「纯文本等价物」保证 1.4.5。**这属于规格增量（`§4.3` / `§4.4` / `§8-28`），需修订规格。**
7. **正文链接在暗色空间避免用 accent 承载长文本**（见关键发现 11）：`reader.ts::styles()` 的 `'a':{'color':'var(--glow-accent) !important'}` 在暗色空间改为墨色 + 保留出版方下划线（无下划线时补 `text-decoration: underline`），accent 只用于下划线颜色与焦点环。**注意 1.4.1**：链接与正文必须有不依赖颜色的区分（axe `link-in-text-block` 已在 `wcag2a` 标签内运行）。
8. **1.4.12 无法通过应用自身控件达成**（axe 永不报，见关键发现 20）：行高 ✅（1.5–2.2）、**字距 ≥0.12em ✗、词距 ≥0.16em ✗、段后距 ≥2em ✗**。→ 与 B-1 的三个滑块合并解决。

**P2（值得做，但不阻断）**

9. **中文行长下限随字号抬升**：`--glow-width` 的有效下限改为 `max(540px, 20em)`（在 `syncIframeCssVars` 里按 `theme.font_size` 计算，或把原生滑块下限改成 `max(540, 20×font_size)`）。**需修订 `DESIGN §2.3` 的 540–820px 范围表述**（改为「540–820px，且不小于 20em」）。
10. **行距上限收到 2.0**（clreq）。**需修订 `§2.3`**；若坚持保留 2.2，则在滑块 2.0–2.2 段加一句中性说明「超过 2.0 没有可读性收益证据」。
11. **拉丁文本开 `hyphens: auto`**（需先有 `lang`，即 P0-2）。`DESIGN §2.4` 只禁 `overflow-wrap: anywhere` 与 `word-break: break-all`，`hyphens` 未被禁；但**断行行需登记为规格增量**。中文不受影响（`line-break: strict` 优先）。
12. **`GLOW_EINK=1` 扩展到 WebView**：目前只去原生封面材质（`§2.2 v2.5`）。e-ink 上应：① `#warm-filter` / `#ambient-light` / `#paper-vignette` 全部 `display:none`（multiply 混合在 e-ink 上会变成灰阶抖动）；② 所有 transition **完全关闭**（当前减动档仍保留 `#reader{transition:opacity 50ms linear}`，在 e-ink 上等于一次整屏灰闪）；③ 正文与纸面用该空间的最锐利一档。**需修订 `§2.2 v2.5` 与 `§6.3`。**
13. **axe 版本从 `^4.14.1` 改为精确锁定 `4.14.1`**，并在升级时重跑基线（4.14.1 已改变固定定位元素的遮挡判定，见关键发现 19）。
14. **命令面板 / 排版抽屉给「朗读这一章」一个入口**（ADHD 唯一有 RCT 支持的 accommodation，见关键发现 6）。**不新增常驻控件、不占首屏预算**（命令面板与排版抽屉都是既有二级层）。文案不得暗示疗效。

### C. 测试方法（可执行）

**C-1 阅读舒适的客观断言（新增，建议进 `web/tests/`）**

```ts
// web/tests/reading-comfort.spec.ts
import { test, expect } from '@playwright/test';

const CASES = [
  { font: 19, width: 680 },  // 默认
  { font: 16, width: 820 },  // 小字宽版心
  { font: 32, width: 540 },  // 大字窄版心
  { font: 32, width: 820 },
];

for (const c of CASES) {
  test(`行长落在 clreq 10–48 字（${c.font}px / ${c.width}px）`, async ({ page }) => {
    await page.goto('/index.html?session=comfort');
    // …open book with theme {font_size:c.font, line_height:1.85, width:c.width}…
    const chars = await page.evaluate(() => {
      const frame = document.querySelector('#reader iframe') as HTMLIFrameElement;
      const p = frame.contentDocument!.querySelector('p')!;
      const cs = getComputedStyle(p);
      const contentWidth = p.clientWidth;                     // 已扣 padding
      const em = parseFloat(cs.fontSize);
      return { contentWidth, em, perLine: contentWidth / em };
    });
    // 汉字字框 = 1em，故 contentWidth / font-size 即每行字数（上限 44em 的封顶也在内）
    expect(chars.perLine).toBeGreaterThanOrEqual(17);        // clreq「多数书籍 17–40」
    expect(chars.perLine).toBeLessThanOrEqual(48);           // clreq 横排上限
  });
}
```

**C-2 最终合成色对比度（axe 做不到，必须像素采样）**
暖光滤镜是 `mix-blend-mode: multiply` 的全屏固定层（`#warm-filter` z-38），axe 的 `color-contrast` 无法计算混合层。手工算例（`forest`：paper `#F8FCFF`、ink `#1A324C`、滤镜 `rgba(255,196,118,.12)` multiply）：
`paper → (248,245,239)`、`ink → (26,49,71)` → 相对亮度 `0.9148` / `0.0287` → **CR ≈ 12.26:1**（未开滤镜为 12.69:1），仍 ≥7 ✅。
**其余八套空间（含三套暗色用 `screen` 混合）必须逐套复算**，并叠加 `#ambient-light`（径向渐变，中心透明）与 `#paper-vignette`。建议写一个 Playwright 截图 + 像素采样脚本，对「九套空间 × 暖光开/关 × 减动开/关」共 36 张图，采样正文笔画与纸面，算真实比值。

**C-3 1.4.12 手工注入回归（axe 永不报）**
在章节 iframe 里注入 `p,body{line-height:1.5!important;letter-spacing:.12em!important;word-spacing:.16em!important}p{margin-bottom:2em!important}`，断言：无裁切（`scrollWidth <= clientWidth`）、无横向滚动、进度仍可更新、页边色标仍定位到原文。**当前实现会在 `margin-bottom:2em` 上通过（我们的 `0.95em !important` 会被注入层的 `!important` 覆盖——注入层在文档顺序上更晚，胜出），但字距 / 词距会生效并改变行长**，这正是需要观察的。

**C-4 读屏与 AX 树（必须先开渲染无障碍）**
```bash
# 开发期：让 WebView2 渲染进程无障碍常开（仅开发构建，勿进生产）
set WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--force-renderer-accessibility
```
再跑 R19 §D 的 CDP 用例（`Accessibility.enable` → `getFullAXTree({frameId})` → 断言可交互节点非 `ignored` 且有 name）。**未开这个 flag 时不跑 AX 树断言**（可能拿到空树并「通过」）。原生面继续用 AxeWindowsCLI（`--processName glow-reading.exe --alwayssavetestfile`）；Guidepup + NVDA 做播报回归。

**C-5 对比度主题（四套都要跑）**
在 *Settings > Accessibility > Contrast themes* 下逐一套 **Aquatic / Desert / Dusk / Night sky**（可 `Left Alt + Left Shift + PrtScn` 快切），并**手动改一个前景色**（用户会改色）。断言：Web 面文字可读、四色墨痕靠形状仍可区分、`#ambient-light` / 纸纹 / 暖光不参与合成。原生面当前**无法跟随**（`DESIGN §2.2 v2.5` 已登记），本轮只要求「检测到对比度主题时给一条一次性提示 + 一键切到纸面对比最稳的空间」。

**C-6 主观舒适度（可选，做功能验证时用）**
用 **CVS-Q（Computer Vision Syndrome Questionnaire）** 作为主观结局：2026 年多项研究把它当主结局或入组门槛（例如 Naghdi 2026 用 **CVS-Q ≥ 6** 作为「有数字视疲劳症状」的入组标准）。小样本前后对照（同一批读者、同一本书、默认排版 vs 候选排版、每次 20 分钟），报告 CVS-Q 变化与「串行次数」自报。**样本与统计不足以支撑功效结论，只作方向性验证；不得写成疗效声明。**

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **「间距」三滑块 + 「宽松阅读」预设** | 在既有排版抽屉里加字距 / 词距 / 段距三个滑块（默认 `0 / 0 / 0.95em`），并给一个一键预设（字距 `0.18em`、词距 `+0.5em`、行距 `2.0`、段距 `1.5em`） | `web/src/reader.ts::styles()` / `syncIframeCssVars()`；`crates/core/src/bridge.rs` 的 `BridgeTheme` **可选字段**；`crates/desktop` 排版抽屉（`reader.rs` 的 `compact_typography_sheet` / 排版工具） | 中 | ① 桥接可选字段必须走 `§7.1 v2.5` 三条件（缺省不传 + 重生成 `bridge.generated.ts` + `task check:contracts` + 登记）；② 预设文案必须写「证据来自拉丁文字的阅读障碍儿童，中文无直接证据」；③ **必须默认 0**（熟练成人字距加倍会变慢） | **需修订**：`§2.3`（排版范围）、`§2.4`（排版纪律行 + 断行行）、`§7.1`（登记三个可选字段） | **强**（Zorzi 2012 全文 + Sjoblom 2016 + WCAG 3 草案的 user-manipulable text + 1.4.12） |
| 2 | **中文行长自适应下限 + 行距上限收到 2.0** | 版心下限改为 `max(540px, 20em)`，行距滑块上限 2.2 → 2.0 | `web/src/reader.ts::syncIframeCssVars()`；原生排版滑块 | 小 | 若已有读者依赖 2.2 行距，收窄会让设置「变窄」（需迁移说明：超出部分夹到 2.0 并在下次打开时说明一次） | **需修订**：`§2.3`（540–820px 与 1.5–2.2 两处范围） | **强**（clreq 原文） |
| 3 | **导出继承排版定制** | 票根 PNG / 书摘卡 / 长图按当前字号、行距、版心与空间等比缩放；Markdown 类在文件头记录排版参数并给纯文本等价物 | `crates/desktop` 的票根与书摘卡渲染（`§4.3` / `§4.4`）、导出路径（`§8 第 28 项`） | 中 | ① PNG 模板有安全区与 300 字上限，等比缩放必须保住 `ensure_safe_area_in`；② 单卡「缩字号后截断为……」的既有行为与「保留定制」冲突，需裁决 | **需修订**：`§4.3`、`§4.4`、`§8 第 28 项` | **中**（WCAG 3 **草案**要求，尚未成为 Recommendation；1.4.5 文本图像等价物是现行 AA） |
| 4 | **内容文档 `lang` + `epub:type`→role + 拉丁 `hyphens: auto`** | 打开章节时从父文档给内容文档补 `lang`、按 R19 §B-7 映射 DPUB 角色，并在有 `lang` 时开 `hyphens: auto` | `web/src/reader.ts::prepareContent()`（已有 DOM 写入路径；iframe 为 `sandbox="allow-same-origin"`，必须从父文档写） | 小 | ① 不要覆盖出版方已有的 `lang` / `role`；② `doc-endnote` 已弃用不映射；③ 地标类必须补 `aria-label`/`aria-labelledby` | **不需修订**（`§7.2` 已要求 iframe 有本地化标题、失败用 alert）；`hyphens` 建议在 `§2.4` 断行行登记一句 | **强**（W3C EPUB ARIA Authoring Guide + WCAG 3.1.1/1.3.1 + clreq 断行） |
| 5 | **「远眺 20 秒」作为呼吸室里的一个可选节拍** | 在既有「呼吸室」二级抽屉里加一个「远眺 20 秒」节拍（引导看向 ≥6m、20 秒后结束），不新增常驻控件、不占首屏预算 | `crates/desktop/src/app/mood_journal.rs` 的呼吸室卡片（`§8 第 23 项` 的既有入口） | 小 | ① 证据等级低：20-20-20 整体为低确定性；「20 秒恢复最快」来自一项 58 人横断面研究；② **必须沿用 `§8 第 23 项` 的写法标注「证据较弱」**；③ 不得做成提醒/通知（`§2.2` 禁止计时胶囊与打卡语义）；④ 减动时只用文字节拍 | **需修订**：`§8 第 23 项` 增加一个节拍类型（不新增首屏项、不新增常驻控件） | **中低**（Naghdi 2026 的 20 秒恢复动力学 + Ahmed Saleh 2026 的低确定性判定 + Lin 2026 的眨眼训练元分析） |

**另：三项「半小时内可做」的修补**（不进 Top 5 但应立刻排期）：`#tts-bar-close` 的 `aria-label` 补「×」（P0-3）；强制颜色与 `prefers-contrast: more` 下移除 `#ambient-light`（P1-4）；`#zen-pct` / `#zen-remaining` 补 `aria-label`（P1-5）。

---

## 与现有实现的差距（对照 DESIGN.md 与代码路径）

> **行号说明**：本轮只读工具不返回行号，故统一用「文件 :: 函数 / 选择器」定位；`DESIGN.md` 自己引用的行号（如 `reader.ts:1040`、`reader.css:64`）**与当前文件不一致**（`syncIframeCssVars` 按本次读取位置约在 1380 行附近，**未精确核对**），建议后续报告以符号名而非行号为准。

| # | 差距 | 依据（文件 :: 符号 / 选择器） | 优先级 |
|---|---|---|---|
| 1 | `accesskit_windows` 版本未核实；若 < 0.35.2，口令内容可能经 UIA 泄露 | `crates/desktop/Cargo.toml`（`gpui-kit = "=0.9.0"`）；上游 release notes（#841，2026-10-25） | **P0（待核）** |
| 2 | 内容文档无 `lang`、无 `epub:type`→role | `web/src/reader.ts::prepareContent` / `syncIframeCssVars`（只写 `colorScheme` + CSS 变量 + dataset） | **P0** |
| 3 | `#tts-bar-close` 可见「×」但 `aria-label` 为「停止朗读」（同模式另两处已修） | `web/src/index.html` `#tts-bar-close`；`reader.ts::syncTtsBarLabels`；对比 `applyLocale` 里 `#jump-back-close` / `#fn-close` 的写法 | **P0** |
| 4 | 强制颜色下 `#ambient-light` 未移除；`prefers-contrast: more` 只重置滚动条；无 `prefers-reduced-transparency` | `web/src/reader.css` 的 `@media (forced-colors:active)` / `@media (prefers-contrast:more)` | P1 |
| 5 | `#zen-pct` / `#zen-remaining` 无可访问名称 | `web/src/index.html`；`reader.ts::updateProgressBar` / `updateChapterRemaining` | P1 |
| 6 | 无字距 / 词距 / 段距控制（1.4.12 的三项不可达；也是阅读障碍唯一有证据的干预） | `web/src/reader.ts::styles()`（`body` / `p` 只有 `font-size` / `line-height` / `margin-bottom:0.95em`） | P1 |
| 7 | 导出 / 保存不继承排版定制（WCAG 3 草案「Text customizations retained」） | `DESIGN §4.3` 票根、`§4.4` 书摘卡、`§8 第 28 项` 导出 | P1 |
| 8 | 暗色空间正文链接用 accent 承载（`prism` 为饱和蓝） | `web/src/reader.ts::styles()` 的 `'a':{'color':'var(--glow-accent) !important'}` | P1 |
| 9 | 行距上限 2.2 超出 clreq 建议（≤2.0）；大字号 + 窄版心时行长掉到 ~17 字 | `DESIGN §2.3` 范围；`syncIframeCssVars` 的 `--glow-width` | P2 |
| 10 | 拉丁文本无 `hyphens: auto`（且因缺 `lang` 无法开） | `web/src/reader.ts::styles()` `body` | P2 |
| 11 | `GLOW_EINK` 只去原生封面材质，未覆盖 WebView（暖光混合层、50ms 溶解过渡在 e-ink 上会闪） | `DESIGN §2.2 v2.5`（`shelf.rs::cover_materials()`）；`web/src/reader.css` 的 `html[data-reduced-motion="yes"] #reader{transition:opacity 50ms linear!important}` | P2 |
| 12 | axe 版本用 `^4.14.1`（caret）；4.14.1 已改变固定定位元素的遮挡判定，升级需重跑基线 | `web/package.json`；axe-core releases | P2 |
| 13 | 听书（TTS）作为 ADHD 唯一有 RCT 支持的 accommodation，仍在二级入口 | `DESIGN §8 第 17 项`（工具 → 更多 → 听书） | P2 |
| 14 | 门禁无 `forced-colors` / `prefers-reduced-motion` / `prefers-contrast` / 视口 1024×720 / 200% 的媒体仿真用例（R19 §C-14/15/16 建议过） | `web/tests/a11y.spec.ts`（只有 axe 扫描 + incomplete 表） | P2 |
| 15 | `docs/UI_TRIAGE_CONTRACT.md` §2 记「`reader.ts::onKey` 未见显式转发 `Ctrl+F`」，但当前 `onKey` **已**转发 `Ctrl+F` → 契约条目已过期 | `web/src/reader.ts::onKey`；`docs/UI_TRIAGE_CONTRACT.md` §2「返回和焦点」段 | P2（文档） |
| 16 | `DESIGN §2.4` / §3.5 引用的源码行号与当前文件不符 | `DESIGN.md` §2.4（`reader.ts:1040`）、§3.5（`reader.css:64` / `:117`） | P2（文档） |

**已落地、不必再提的项（R19 / R10 清单复核）**：`Alt+M` / `Shift+F10` 进微墨条与焦点归还；`Alt+Shift+方向键` 键盘选文；`#status` 失败走 `role="alert"` + `assertive` + `aria-atomic`；回退条 15 秒倒计时在悬停 / 聚焦时暂停 + 「不再自动消失」开关（减动默认开启）；`#margin-markers` 已是 `role="group"` + 逐个 `aria-label`；`#fn-close` / `#jump-back-close` 已 32px 且名称含「×」；`#footnote-btn` 已有 `aria-controls`；四色墨痕已有形状；`#ambient-light` 改为滚动驱动（2.2.2 敞口关闭）；`#reading-progress` 顶部第二条进度已删（进度只在页脚一处）；`web/tests/a11y.spec.ts` 已含 `wcag22aa` + 显式启用 `target-size` + 六状态隐藏层扫描 + 章节 iframe 扫描 + incomplete 表；`.epub-container` 已有 `role="region"` + `tabindex="0"` + 本地化名称；`prefers-reduced-motion` 与 `html[data-reduced-motion]` 双路关闭。

---

## 矛盾与缺口

### 矛盾（记录，不静默解决）

1. **e-ink vs LCD**：Benedetto 2013（LCD 更疲劳，e-ink ≈ 纸）vs Siegenthaler 2012（两者无差异，关键是图像质量）。设备代际、指标与任务不同，**无法裁决**。→ 产品不得宣称 e-ink 更护眼。
2. **「屏幕让眨眼变少」**：Ahmed Saleh 2026 指出严格匹配的「数字 vs 纸质」对照**未见眨眼率差异**，眨眼率下降主要由**认知任务需求**驱动；但 Chen 2026（Ocul Surf）在 2 小时密集使用中确实测到眨眼频率持续降低与不完全眨眼率升至 ~60%。→ 两者不矛盾（任务类型不同：阅读 vs 游戏），但**不能笼统说「屏幕减少眨眼」**。
3. **WCAG 3 的 200% 文字**：草案要求「可放大到平台默认正文字号的至少 200%」。我们的 32px 上限 = Chromium 默认 16px 的 200%（压线）；但若按**操作系统文本大小**（Windows 文本缩放 150% → 平台默认 24px）计算，200% 需 48px，我们达不到。缓解：宿主 WebView2 缩放（`ZoomFactor`）可提供 200% 真实缩放，`DESIGN §2.3` 也已要求「200% 缩放检验末项可达」。→ 建议在验收里显式覆盖 **Windows 文本大小 100% / 150% / 200% 三档**，并明确「应用内字号滑块 + 宿主缩放」共同承担该要求。
4. **`DESIGN §2.4` 的 44em 上限 vs clreq 的 48 字上限**：44em 是「严于 clreq」的主动收窄（DESIGN 自述），与 clreq 不冲突；但 clreq 另有「行长应为字号整数倍」的要求，而 `--glow-width` 是任意 px 滑块值 → 两端对齐（`book_style`）时会出现非整数倍行长，靠 `text-justify: inter-character` 拉伸吸收。**是否把版心吸附到字号整数倍，属可裁决的取舍**（吸附会让滑块出现「跳格」，可能更像 bug 而非精致）。
5. **`prefers-reduced-transparency` 的可用性**：MDN 确认它对应 Windows「透明度效果」，但**浏览器兼容表本轮未取到**（页面为 JS 渲染）。→ 不依赖它，改走应用级「去材质总开关」。

### 缺口（本轮未能核实）

1. **`accesskit_windows` 的实际版本**（P0-1）——未读 `Cargo.lock`。
2. **EN 301 549 V4.1.1 是否把「电子书阅读器 / 阅读软件」列入适用产品**（answer 模式抽取范围内未出现）。
3. **原生面读取 Windows 对比度主题的具体 API 签名**（`SystemParametersInfo(SPI_GETHIGHCONTRAST)` / `WM_THEMECHANGED` 未核）。
4. **Chromium / WebView2 对 `prefers-reduced-transparency` 的支持**（MDN 兼容表未取到）。
5. **`msEnhancedTextContrast` 对我们阅读面的实际影响**（需开发期实测）。
6. **中文（简体/繁体）阅读障碍读者的字距证据**——Zorzi 与 Sjoblom 均为拉丁文字；中文只有拥挤效应的间接证据（Liu 2025 用 C-READ 测阅读敏锐度，但未做字距干预）。→ 「宽松阅读」预设对中文的效果**标为待核实**。
7. **WCAG 3.0 的 line length / line height / font size 具体数值**（草案留空，且编辑注正在征集非拉丁文字研究）。
8. **本项目所用的 WebView2 运行时版本**（决定 `focusgroup` 与 `focusGroup` IDL 反射是否生效；`reader.ts` 用 `'focusGroup' in HTMLElement.prototype` 判定，**该 IDL 属性名仍未核实**）。
9. **原生的文本缩放能力**：GPUI 侧是否有系统文本缩放 / 字号倍率入口，本轮未读 `crates/desktop/**`，标待核实。
10. **`reader.spec.ts` 是否已有 200% / 1024×720 / forced-colors 用例**（本轮未逐条读）。

---

## 来源清单

### 保留（关键）

**标准与规范**
- [W3C 中文排版需求 clreq](https://www.w3.org/TR/clreq/) — 行长 17–40 / ≥10 / 横排 ≤48、字号整数倍、六号字下限、行距 50%–100% 且不超过字号。
- [WCAG 3.0（WD 2026-09-10）](https://www.w3.org/TR/wcag-3.0/) — §2.2.1 Text appearance 的六条要求原文、Text customizations retained、Text size adjustable（200%）、user-manipulable text 术语、对比度算法未定、红绿色觉缺陷提示。
- [EN 301 549 V4.1.1（PDF）](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf) + [版本目录](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/) — 版本、采用日期 2026-08-24、引用 WCAG 2.2。

**平台与工具**
- [Contrast themes（Microsoft Learn，2026-08-29 更新）](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) — 四套主题、≥7:1、快捷键、SystemColor 配对、2px 瞬态边框、勿用 GrayText 做次级正文。
- [WebView2 browser flags（2026-10-13 更新）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags) — `force-renderer-accessibility`、`msEnhancedTextContrast`、「生产应用不要用这些 flag」。
- [axe-core releases](https://github.com/dequelabs/axe-core/releases) — 4.14.1 为最新；固定定位元素遮挡判定变更影响 color-contrast 与 target-size。
- [axe-core `avoid-inline-spacing.json`](https://raw.githubusercontent.com/dequelabs/axe-core/develop/lib/rules/avoid-inline-spacing.json) — `selector: "[style]"`、wcag1412、serious。
- [AccessKit releases](https://github.com/AccessKit/accesskit/releases) — `accesskit_windows` 0.35.2 修复口令内容泄露（#841）；2026-12-06 各 crate 版本。
- [MDN — prefers-reduced-transparency](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-transparency) — 对应 Windows「透明度效果」。

**阅读舒适与包容性研究（PubMed 摘要 / PMC 全文）**
- [Zorzi 等 2012, PNAS（全文）](https://pmc.ncbi.nlm.nih.gov/articles/PMC3396504/) — 字距 +2.5pt / 三空格 / 行距加倍；错误减半；速度 +0.3 音节/秒；对照组无获益；熟练成人字距加倍变慢。
- [Sjoblom 等 2016](https://pubmed.ncbi.nlm.nih.gov/27629067/) — 成人：大字距提升速度与阅读障碍者准确率。
- [Azzarello 等 2026, Ann Dyslexia](https://pubmed.ncbi.nlm.nih.gov/42536336/) — 阅读障碍字体元分析 g=−0.04。
- [Machado 等 2025](https://pubmed.ncbi.nlm.nih.gov/41523822/) — Dyslexie 成人无显著差异、偏好不同。
- [Liu 等 2025, Ann Dyslexia](https://pubmed.ncbi.nlm.nih.gov/39325273/) — 中央凹拥挤在 DD / DD+ADHD / ADHD 均更强。
- [Lovett & Nelson 2021, JAACAP](https://pubmed.ncbi.nlm.nih.gov/32745597/) + [Arnold 社论](https://pubmed.ncbi.nlm.nih.gov/33359026/) — ADHD accommodations 证据薄，朗读例外。
- [Zhang 等 2026](https://pubmed.ncbi.nlm.nih.gov/42685589/)、[Beelders 2025](https://pubmed.ncbi.nlm.nih.gov/41149951/)、[Spear 等 2025（预注册）](https://pubmed.ncbi.nlm.nih.gov/40240742/) — 仿生阅读无收益 / 有代价。
- [Ahmed Saleh 2026, Cureus](https://pubmed.ncbi.nlm.nih.gov/42708154/) — DES 50–90% vs DED 5–50%；眨眼率由任务需求驱动；不完全眨眼更高；20-20-20 低确定性。
- [Lin 等 2026, Curr Eye Res](https://pubmed.ncbi.nlm.nih.gov/43152986/) — 眨眼干预元分析（NIBUT +1.86s、OSDI −3.65、不完全眨眼 −21.27pp）。
- [Chen 等 2026, Ocul Surf](https://pubmed.ncbi.nlm.nih.gov/42603700/) — 2 小时密集使用、IBR ~60%、OR 1.19。
- [Naghdi 等 2026](https://pubmed.ncbi.nlm.nih.gov/42549129/) — 20 秒远眺恢复最快（CVS-Q ≥6 入组）。
- [Sahihalnasab 等 2026, Clin Optom](https://pubmed.ncbi.nlm.nih.gov/43121999/) — 蓝光过滤 RCT：改善症状与泪膜，对睡眠无效应。
- [Gowda 等 2026, J Neurol](https://pubmed.ncbi.nlm.nih.gov/42603831/) — 屏幕暴露与偏头痛 OR 1.60，GRADE 低。
- [Sezali 等 2026, J Occup Health](https://pubmed.ncbi.nlm.nih.gov/42476518/) — CVS 59.7%，屏幕高度 aOR 2.27。
- [Ramasubramanian 等 2026](https://pubmed.ncbi.nlm.nih.gov/41797875/) — 暗底蓝字调节滞后最大、最难读。
- [Wang 等 2022, Taiwan J Ophthalmol](https://pubmed.ncbi.nlm.nih.gov/35399968/) — 汉字需比视力表 acuity 大 1.7–2.0 倍；高笔画更大。
- [Fayaz 等 2026, Int J Ophthalmol](https://pubmed.ncbi.nlm.nih.gov/42382957/) — 色觉缺陷系统综述：男性更高、60 岁以上更易患红绿色觉缺陷。
- [Katzir 等 2013](https://pubmed.ncbi.nlm.nih.gov/24069266/)、[Ganayim & Ibrahim 2013](https://pubmed.ncbi.nlm.nih.gov/23691828/) — 字号 / 行长 / 行距对理解的影响（行距无显著效应）。
- [Benedetto 等 2013](https://pubmed.ncbi.nlm.nih.gov/24386252/)、[Siegenthaler 等 2012](https://pubmed.ncbi.nlm.nih.gov/22762257/) — e-ink vs LCD（结论冲突）。

**本仓库一手源码**：`DESIGN.md`（§1.2 / §2.1–§2.4 / §3.2 / §3.5 / §4.1 / §4.3 / §4.4 / §6.3 / §6.4 / §7.1 / §8）、`web/src/index.html`、`web/src/reader.css`、`web/src/reader.ts`（`styles()` / `styleText()` / `syncIframeCssVars()` / `prepareContent()` / `onKey()` / `setStatus()` / `announceLive()` / `showJumpBack()` / `syncTtsBarLabels()` / `updateProgressBar()` / `updateChapterRemaining()`）、`web/tests/a11y.spec.ts`、`web/package.json`、`crates/desktop/Cargo.toml`、`docs/UI_TRIAGE_CONTRACT.md`（§1–§4）。

### 拒绝 / 降权

- **`pubmed.ncbi.nlm.nih.gov/<pmid>/` 摘要页** — JS 渲染、fetch 只得到 129 字符；改用 E-utilities `efetch` 取文本摘要。
- **`www.pnas.org` 原文页** — 403；改用 PMC 全文（同一论文）。
- **DuckDuckGo / Bing 搜索页** — 人机验证 / 返回无关结果，未采用。
- **Exa / Tavily 检索通道** — 全程 429 / 无密钥，未产生任何证据。
- **未取到全文或数值不明的项一律不写数字**（例如色觉缺陷的具体患病率百分比、CVS-Q 的条目数与评分细节、TFOS 2023 报告原文）。
