# R14 · 治愈感的科学：2026 证据与设计原则（第四轮增量）

> 调研时间：2026 年 12 月（第四轮）。相对 `round2/R11-healing-psychology.md`（阅读疗法 / 表达性写作 / 呼吸 / 睡前屏幕 / 习惯）与 `round3/R15-rituals-completion-retention.md`（仪式 / 断裂呈现 / 提醒）的增量。
> 证据类型标记：`[官方文档]`（机构 / 标准 / 产品官方页面）、`[一手源码]`（代码或预印本原文）、`[一手研究]`（同行评议原始研究或系统综述 / 元分析）、`[评测]`、`[社区反馈]`、`[推断]`（研究者判断）。任务给定的证据枚举里没有「同行评议研究」一项，本报告用 `[一手研究]` 表示，请按此映射阅读。
> **检索限制（如实记录）**：`web_search` 的 Exa provider 在本轮多次 429（间歇可用）；Tavily 未配置 API key。关键结论一律改为**直接抓取原始页面 / 官方 REST API 核对**：Europe PMC REST（摘要原文）、OpenAlex / Crossref / Semantic Scholar API（补齐非 MEDLINE 收录期刊的摘要）、arXiv API、期刊全文页。`source_check` 本轮**未使用**（provider 配额限制）。未能核实的条目一律标「待核实」，不补全。
> **工具限制（如实记录）**：本轮运行环境**没有 shell / grep 工具**，只有 `read`。因此「与现有实现的差距」一节只能引用 `DESIGN.md` 的**章节号与行号**（已用 `read` 精确定位），**无法给出 `crates/**`、`web/src/**` 的 file:line**；凡涉及代码现状的判断一律标「未读实现，待核实」。

---

## 摘要（5 条可执行）

1. **把「恢复注意力」从产品词汇里删掉。** 迄今最大的元分析（80 项研究、273 个结局）结论是：自然暴露对认知的平均效应**很小、异质性很大**，只有**工作记忆与注意控制**两个域有可靠收益，且**最大差异出现在约 30 分钟暴露之后**。微光的电台 / 窗景 / 呼吸室都是**分钟级**体验，结构上不可能落在证据窗口里。文案与验收必须写「陪你待一会儿」，不写「恢复注意力 / 减压 / 放松大脑」。
2. **「低饱和 = 更治愈」是伪科学，「亮 = 正性 / 灰 = 负性」才有强联想证据。** 310 人对照实验发现粉彩（pastel）与高饱和两组在六种基本情绪上**完全没有差异**（MANOVA p = .906，36 项比较仅 4 项显著）。而 132 篇文献、42,266 人的色彩—情绪综述显示最稳健的方向是**明度**（亮→正性、暗→负性）与**灰→负性低唤醒**。动作：保留低饱和作为品牌纪律（不为其编造情绪理由），但**禁止大面积中性灰做纸面**、**暗色三套空间不作默认**。
3. **声景要按「方向」而不是按「好不好听」设计，且必须非语义。** 2026 年 EEG 研究显示三种自然声方向不同：鸟鸣→降压力增放松，虫鸣→降定向注意，**雨声→降参与度**。同时 125 名五年级学生的实验证明**语义性背景噪声显著损害阅读理解，非语义噪声不损害**。动作：六轨程序化声景加一条硬约束「无任何可辨人声 / 语音成分」；电台默认场景标注用途（「想静下来」vs「想醒一点」），不要把「雨」当万能治愈。
4. **「护眼暖光」的「护眼」两个字必须删。** Cochrane 综述（17 项 RCT）结论是防蓝光镜片**可能不减轻视疲劳**、对视力**很可能无效应**、对睡眠**不确定**，并记录了包括**抑郁症状增加、情绪低落**在内的不良事件；2026 年眼科综述进一步指出常规观看条件下屏幕光**远低于**实验模型中的光化学视网膜损伤阈值。2026 年一项 96 人双盲 RCT 报告症状改善，但其机制是**泪膜稳定性**（镜片），**不可迁移到软件滤镜**。
5. **「读得越多越治愈」在 2026 年被一项大样本纵向研究直接证伪。** 瑞士 Zurich 队列（13–20 岁）用倾向得分加权与随机截距交叉滞后两种方法都得到：阅读频率对焦虑、抑郁、精神病样症状**无显著效应**；作者结论是「不考虑动机、内容与阅读方式而单纯增加阅读频率，不是有希望的保护因素」。动作：微光的「治愈」只能落在**阅读方式**（不被打断、可回望、可书写）上，绝不能落在**阅读量**上——这也是「不做打卡 / 不做时长目标」最硬的证据。

---

## 关键发现

### A. 自然与注意力恢复（ART）：证据边界被显著收紧

**A1. 80 项研究、273 个结局：效应小、只有两个域可靠、最大差异约在 30 分钟。**
Bell CN, St George R, Honan C, Bell LJ, Jolly ATW, Matthews A. *The relationship between nature exposures and attention restoration, as moderated by exposure duration: A systematic review and meta-analysis.* Journal of Environmental Psychology 104:102632（2025-05-21 在线，CC BY）。摘要原文（经 OpenAlex `abstract_inverted_index` 重建）：
- 「In total, **273 individual outcomes from 80 studies** were included in correlated hierarchical effects (CHE) multilevel meta-analyses.」
- 「Of **11 cognitive domains** identified in the literature, only **Working Memory and Attentional Control** show reliable nature benefits.」
- 「Meta-regressions indicated that **exposure duration significantly moderated** the natural/non-natural difference … in a **non-linear** relationship, though the shape and significance of this relationship **within each cognitive domain was not consistent**.」
- 「Nature benefits were **generally larger for participants who underwent cognitive fatigue**, but other experimental design variations did not produce meaningful differences in effect sizes between studies.」
- 「Overall, CHE effect sizes were **small** and heterogeneity was **substantial**. The largest difference in cognitive restoration appears to occur after **approximately 30 min** of environmental exposure.」
来源：<https://doi.org/10.1016/j.jenvp.2025.102632>（摘要经 <https://api.openalex.org/works/doi:10.1016/j.jenvp.2025.102632?select=abstract_inverted_index> 核对；Crossref 记录确认 CC BY、2025-05-21 created、vol 104、page 102632；ScienceDirect 页面本轮 403）`[一手研究]` 置信度：**高**（摘要原文逐句核对）
**对微光的含义**：电台舞台、雨窗、书房窗景一律定位为**氛围与陪伴**，不写任何恢复性宣称；产品里没有任何一个场景是 30 分钟连续自然暴露，不构成 ART 的适用条件。`[推断]` 置信度：高

**A2. 「35% 零结果率」这一数字本轮未能核实。**
Frontiers in Psychology 2026-03-12 观点文章（Mangan BE, *Operational drift: why validated fatigue induction is the missing link in nature restoration research*, DOI 10.3389/fpsyg.2026.1780136）称该领域最大综述「analyzed 80 experiments and reported only small average cognitive benefits, a 35% null result rate, and substantial heterogeneity」。本轮 Frontiers 页面与 Europe PMC 均抓取失败，**仅取到检索摘要**。`[一手研究·仅检索摘要]` 置信度：**低**（数字待核实；不要在规格或对外材料中引用 35%）

**A3. 日本庭园：远景（借景）与水平分布的兴趣点决定心率方向；主观心情改善 ≠ 生理放松。**
Goto S, Takase H, Yamaguchi K, et al. *Eye movement patterns drive stress reduction during Japanese garden viewing.* Frontiers in Neuroscience 19:1581080（2025-05-15，PMC12119466）。**n = 16**（京都大学 7 人 + 京都艺术大学 9 人，21–24 岁），2023-01-17 至 19，每处庭园观看 **7 分钟**，前有 3 分钟背对庭园休息；眼动（EMR-10）+ 指尖脉搏 + POMS2 简版。
- **心率**：休息基线 KUG 74.2 bpm / 无邻庵 79.5 bpm；7 分钟观看期间 **KUG 平均心率上升 5%，无邻庵持续下降**。重复测量 ANOVA：**place F(1,15) = 14.43, p = 0.01, η = 0.49, 1−β = 0.94**；period F(7,105) = 3.48, p = 0.01, η = 0.19；**交互 F(7,105) = 5.93, p = 0.01, η = 0.28**。
- **眼动**：无邻庵视线移动距离显著更远（t(15) = −4.30, p = 0.01, **Cohen's d = 1.05**）、移动更快（t(15) = −4.03, p = 0.01, **d = 0.98**）；注视点数差异不显著（t(30) = 0.85, p = 0.40）。无邻庵的注视点**散布在整个视野（含边缘）**，KUG 的兴趣点**聚在中心**。
- **关键分离**：KUG 组「心率无显著下降，**但 POMS2 显示多数心情指标改善**」。作者并指出无邻庵对**初次到访者**更有效。
来源：<https://pmc.ncbi.nlm.nih.gov/articles/PMC12119466/> `[一手研究]` 置信度：**中**（n = 16、单日、冬季无花叶、作者自陈统计效力受限）
**对微光的含义**：① 舞台/窗景必须有**远景层**（借景）与**水平分布**的兴趣点，不能只有中心主体；被遮挡的远景会让心率反向上升。② **用户自评「看着舒服」不能当作生理有效证据**——这直接否决「治愈感问卷」类验收。`[推断]` 置信度：中高

### B. 声音：方向、语义性与「静音不是最优」

**B1. 34 项研究的范围综述：自然声「有潜力但研究不足」，且部分干预产生不良效应。**
*Effects of Sound Interventions on the Mental Stress Response in Adults: Scoping Review.* JMIR Mental Health（2025），DOI 10.2196/69120。纳入 **1990–2024 年 34 项研究**；音乐（尤其古典与自选曲目）可能降低皮质醇、HRV 与血压等压力指标；自然声与安抚性人声有潜力但研究不足；效果随偏好、交付方式与文化背景而变；**部分干预产生不良效应**。来源：<https://doi.org/10.2196/69120> `[一手研究]` 置信度：**中**

**B2. 三种自然声的作用方向不同（EEG，n = 40）。**
*Electrophysiological evidence for the emotional benefits of auditory nature therapy among psychiatric healthcare workers.* Frontiers in Public Health（2026），DOI 10.3389/fpubh.2026.1833630。**40 名参与者**，暴露于鸟鸣 / 虫鸣 / 雨声三种刺激，采集前后 EEG：
- **鸟鸣**：降低压力、增加放松；
- **虫鸣**：降低定向注意（directional attention）；
- **雨声**：降低参与度（engagement）；
- **虫鸣与雨声的 Engagement 与 Interest 显著高于鸟鸣**。
来源：<https://doi.org/10.3389/fpubh.2026.1833630> `[一手研究]` 置信度：**中**（单组前后设计、EEG 情绪指标、n = 40；摘要未给效应量）
**对微光的含义**：雨声不是「治愈万能键」——它降的是参与度，适合睡前收束；鸟鸣适合「想静下来但不想睡着」。`[推断]` 置信度：中

**B3. 语义性背景噪声损害阅读理解，非语义噪声不损害（n = 125 五年级学生）。**
*Language Comprehension in Background Noise — Effects of Noise Type and Task Modality.* Journal of Cognition（2026），DOI 10.5334/joc.478。**125 名五年级学生**；**语义性背景噪声**下的听力与阅读理解表现显著低于静音，**非语义噪声无此损害**；任务模态 × 噪声类型无显著交互。来源：<https://doi.org/10.5334/joc.478> `[一手研究]` 置信度：**中**（儿童样本，外推到成人需谨慎）
**对微光的含义**：六轨程序化声景（细雨 / 壁炉 / 微风 / 星穹 / 海轨 / 琴韵）必须写死一条验收：**任何轨道在任何配方下都不得含可辨人声、语音或类语音共振峰结构**。`[推断]` 置信度：中高

**B4. 自选音乐不损害阅读理解，且能维持情绪正性；纯静音反而让人「没劲」（n = 279）。**
*From Mozart to Fleetwood Mac: music listening is not detrimental to reading comprehension in university students.* Cognition & Emotion（2026），DOI 10.1080/02699931.2025.2517810。**279 名「经常边学习边听音乐」的大学生**，随机分到自选音乐 / 背景噪声 / 静音三组：
- **阅读理解分数三组无差异**；
- 噪声组与静音组阅读后**情绪正性下降**，音乐组**维持正性**；
- 音乐组与噪声组能量无变化，**静音组阅读后感觉更没劲**；
- 自选音乐的音频特征与阅读分数**无相关**。
来源：<https://doi.org/10.1080/02699931.2025.2517810> `[一手研究]` 置信度：**中—高**（对摘要原文）
**对微光的含义**：声景的价值主张应写成「维持情绪正性 / 不那么空」，不是「提升理解力」；同时「默认完全静音」在情绪上并非最优解。`[推断]` 置信度：中

**B5. 数字阅读中的注意干扰：32 项研究元分析，g = −0.6411。**
*Distractions in digital reading: a meta-analysis of attentional interference effects.* Frontiers in Psychology（2025），DOI 10.3389/fpsyg.2025.1671214。纳入 **32 项实证研究**；**Hedges' g = −0.6411**（网络环境中的注意干扰对阅读理解的负效应）；调节分析显示研究设计、干扰类型与教育水平影响效应，**被试间设计 + 电视 / 音乐干扰、年龄较大的读者下降更大**。作者建议尽量减少背景音乐与视频等干扰。来源：<https://doi.org/10.3389/fpsyg.2025.1671214> `[一手研究]` 置信度：**高**（对 g 值与研究数；总样本量摘要未给）
**与 B4 的关系**：见「矛盾与缺口」第 1 条。

### C. 光、暖光与昼夜

**C1. Cochrane 综述（17 项 RCT）：防蓝光镜片可能不减轻视疲劳、对视力很可能无效应、对睡眠不确定，并记录了情绪类不良事件。**
Singh S, Keller PR, Busija L, McMillan P, Makrai E, Lawrenson JG, Hull CC, Downie LE. *Blue-light filtering spectacle lenses for visual performance, sleep, and macular health in adults.* Cochrane Database Syst Rev 2023;8:CD013244（2023-08-18），DOI 10.1002/14651858.cd013244.pub2。检索至 2022-03-22；纳入 **17 项 RCT**，单研究样本 **5–156 人**，随访 **<1 天至 5 周**；**未做任何元分析**（缺定量数据、人群异质、随访不一）；65% 研究在「结果评估者未盲」上高偏倚风险，59% 在「实施偏倚」上高风险，35% 预注册。
- 视觉疲劳：**可能无差异**（低确定性；一项 RCT MD 9.76, 95% CI −33.95 至 53.47, 120 人，方向为更差）；
- CFF：**无临床意义差异**（低确定性；MD −1.13 Hz, 95% CI −3.00 至 0.74, 120 人）；
- BCVA：**很可能无效应**（MD 0.00 logMAR, 95% CI −0.02 至 0.02, 1 项研究 156 人，中确定性）；
- 睡眠质量：**不确定**（极低确定性；6 项 RCT 共 148 人，**3 项显著改善、3 项无差异**）；
- 不良事件（低确定性，9 项 RCT 333 人）：**抑郁症状增加、头痛、佩戴不适、情绪低落**。
来源：<https://doi.org/10.1002/14651858.cd013244.pub2>（摘要原文经 Europe PMC 核对）`[官方文档]`（Cochrane 系统综述）置信度：**高**

**C2. 2026 年双盲 RCT（96 人，3 个月）：蓝光过滤镜片改善数字视疲劳症状并提高泪膜稳定性，但对调节 / 双眼视 / 睡眠无影响。**
Sahihalnasab SS, Ghassemi-Broumand M, Rahmani S, et al. *Three-Month Effects of Blue-Light Filtering Spectacle Lenses on Digital Eye Strain Symptoms and Visual Function: A Randomized Double-Blind Clinical Trial.* Clin Optom (Auckl) 18:655502（2026-11-27），DOI 10.2147/opto.s655502。**96 名健康青年**，随机分到蓝光过滤 / 紫外过滤 / 透明镜片三组，随访 **3 个月**，广义估计方程 + Bonferroni 事后比较：
- 组别 × 时间交互显著：**CVS-Q P = 0.004、Asthenopia P = 0.001、OSDI P = 0.002**；蓝光过滤组症状评分显著下降，**1 个月即出现并维持到 3 个月**；
- 伴随 **TBUT（泪膜破裂时间）提高（P = 0.002）**；
- **调节、双眼视与睡眠相关参数均无显著纵向效应（all P > 0.05）**。
来源：<https://doi.org/10.2147/opto.s655502> `[一手研究]` 置信度：**中**（单中心、主观量表为主、摘要未给效应量与分组人数）
**对微光的含义**：这是**镜片**通过**泪膜稳定性**起效，**与屏幕上的软件暖光滤镜不是同一机制**，不可迁移。`[推断]` 置信度：中高

**C3. 2026 年眼科综述：常规使用防蓝光眼镜无证据支持；屏幕光远低于视网膜光化学损伤阈值。**
Campo-Beamud C, Roig-Ferreruela G. *Blue light and melatonin: A critical review of scientific evidence and biohacker myths in ophthalmology.* Archivos de la Sociedad Española de Oftalmología (Engl Ed) 101(10):502590（2026-10），DOI 10.1016/j.oftale.2026.502590。叙述性综述（2009–2025 文献）：
- 「**There is no evidence supporting the routine use of blue-blocking glasses for preventive or therapeutic purposes.**」
- 过滤镜片对视力与数字视疲劳症状**无临床意义改善**，对睡眠相关结局效应**小且不一致**；
- 「**Under typical viewing conditions, screen light exposure remains well below levels associated with photochemical retinal damage in experimental models.**」
- 最有效策略是**光卫生、减少夜间暴露与患者教育**。
来源：<https://doi.org/10.1016/j.oftale.2026.502590> `[一手研究]`（叙述性综述）置信度：**中**
**对微光的含义**：微光的「护眼暖光」在命名与文案上必须去掉「护眼」「防蓝光」「助眠」，只描述体感（「夜里更柔和」「让屏幕不那么亮」）；睡前场景的默认出口是**结束屏幕使用**。`[推断]` 置信度：高

### D. 色彩心理学：方向可靠，强度不可靠

**D1. 132 篇文献、42,266 人、64 国：最稳健的方向是明度，不是饱和度。**
Jonauskaitė D, Möhr C. *Do we feel colours? A systematic review of 128 years of psychological research linking colours and emotions.* Psychonomic Bulletin & Review（2025-01-13），DOI 10.3758/s13423-024-02615-z（PMC12325498）。纳入 **1895–2022 年间 132 篇同行评议英文文献**，覆盖 **42,266 名参与者、64 个国家**。摘要原文结论：
- 所有基本颜色类别都与效价、唤醒、权力三个维度以及离散情绪词有系统对应，但**多数是「多对多」**；
- 方向：**亮色→正性情绪、暗色→负性情绪**；红→赋能 + 高唤醒（正负皆有）；黄 / 橙→正性高唤醒；**蓝 / 绿 / 蓝绿 / 白→正性低唤醒**；粉→正性；紫→赋能；**灰→负性低唤醒**；黑→负性高唤醒；
- 关键限制（作者原话）：「As most colour-emotion correspondences were tested on an **abstract level (i.e., associations)**, it remains to be seen whether such correspondences **translate to the impact of colour on experienced emotions and specific contexts**.」
来源：<https://doi.org/10.3758/s13423-024-02615-z>（摘要原文经 Europe PMC 核对；PMC 全文页本轮 JS 渲染失败）`[一手研究]` 置信度：**高**（联想层面）/ **低**（对真实体验情绪）

**D2. 粉彩（低饱和）本身不改变观众情绪强度（n = 310）。**
Leonard HJ, Andreu-Sánchez C, et al. *Pastel color does not modulate viewers' emotions in audiovisual projects.* Humanities and Social Sciences Communications（2025-12-04），DOI 10.1038/s41599-025-06336-z。**310 名参与者**（205 女 / 95 男 / 10 不愿透露；183 人为 18–24 岁），随机分到粉彩组（155）或高饱和组（155）；12 支 30 秒视频（6 个叙事 × 2 种配色，叙事 / 角色 / 场景 / 时长恒定），每人只看 6 支；每支看完对六种基本情绪各评 1–5 分。
- **总体 MANOVA 无显著颜色条件效应：Wilks' Λ = .998, F(1,1375) = 0.906, p = .906**；
- 六种情绪分别 ANOVA 全部不显著（厌恶 p = .890、愤怒 p = .544、恐惧 p = .841、快乐 p = .232、悲伤 p = .575、惊讶 p = .660）；
- **36 项比较中仅 4 项显著（11.11%）**，其中 3 项粉彩组反应更弱；
- 作者结论：「pastel color in audiovisual project does **not significantly influence, on its own, viewers' emotional perception**」；
- 局限：自制未验证刺激、快乐诱发偏弱（均值仅 2.8/5）、未做多重比较校正（作者自陈增加假阳性风险）、仅自陈量表。
来源：<https://www.nature.com/articles/s41599-025-06336-z> `[一手研究]` 置信度：**中**
**对微光的含义**：低饱和是**审美与品牌识别纪律**，不是情绪干预；不要在设计评审或对外材料里用「低饱和所以更治愈」作为理由。`[推断]` 置信度：高

**D3. 饱和度 / 明度与生理唤醒（仅检索摘要，未核原文）。**
Zieliński P. *An Arousal Effect of Colors Saturation.* Journal of Psychophysiology（2015），DOI 10.1027/0269-8803/a000149（16 种色背景 × 64 名被试，记录皮肤电反应）；Weijs ML, Jonauskaitė D, Reutimann R, et al. *Effects of environmental colours in virtual reality: Physiological arousal affected by lightness and hue.* Royal Society Open Science（2023），DOI 10.1098/rsos.230432（60 名参与者）。本轮仅取到检索摘要，**待核实**，不用于任何规格数字。`[一手研究·仅摘要]` 置信度：**低**

### E. 阅读与心理健康：2026 年的直接证伪

**E1. 阅读频率对青少年心理健康无显著效应（大样本纵向 + 两种因果推断方法）。**
*A counterfactual and random intercept cross-lagged panel analysis of the effects of reading frequency on adolescent mental health in a large longitudinal study.* JCPP Advances（2026），DOI 10.1002/jcv2.70075。基于 Zurich Project on Social Development from Childhood to Adulthood；结局为 **13–20 岁的焦虑与抑郁**，以及 **20 岁的精神病样症状**；方法为**协变量平衡倾向得分加权**与**随机截距交叉滞后面板模型**两种互补路径。摘要原文：
- 「After accounting for potential confounding there were **no significant effects of reading frequency on adolescent mental health across either approach**.」
- 「**Increasing reading frequency without considering motivation, content and style of reading engagement is not a promising protective factor in adolescent mental health.**」
来源：<https://doi.org/10.1002/jcv2.70075>（摘要原文经 Europe PMC 核对）`[一手研究]` 置信度：**高**（对摘要结论；**样本量摘要未给出，待核实**）
**对微光的含义**：这是「不做打卡 / 不做时长目标 / 不做阅读量绩效」最直接的外部证据；同时也意味着微光若要谈「治愈」，只能谈**阅读方式**（不被打断、可回望、可书写、动机与内容由读者自选）。`[推断]` 置信度：高

**E2. 把阅读医疗化会引发社会学批评（质性研究）。**
*Reading as therapy: medicalising books in an era of mental health austerity.* Health Sociology Review（2025），DOI 10.1080/14461242.2025.2509941。英国某地区 Creative Bibliotherapy（为治疗目的阅读并讨论小说）参与者的质性资料，揭示参与者如何在**阅读的内在价值与工具价值、普遍疗效宣称、社会区分与医疗化**之间协商。来源：<https://doi.org/10.1080/14461242.2025.2509941> `[一手研究]`（质性）置信度：**中**（样本量未在摘要给出）

**E3. 四种阅读方式的另一项同类研究（与 R11 A5 方向一致，置信度同样低）。**
*A study on the effects of four reading methods on college students' cognitive abilities and mental health based on positive psychology: taking Lao She's works as an example.* Frontiers in Psychology（2025），DOI 10.3389/fpsyg.2025.1437790。筛查 **2,860 名学生**，随机分到纸质 / 电子 / 听读 / 视频 / 对照，8 周；**纸质与听读**在认知功能、焦虑、抑郁上改善最大，电子次之，视频最小。摘要**未给各组样本量与效应量**。来源：<https://doi.org/10.3389/fpsyg.2025.1437790> `[一手研究]` 置信度：**低—中**（与 R11 报告的 PLoS ONE 2024 研究结论一致，但设计细节同样不足）
**注意**：R11 A5 引用的 PLoS ONE 2024（PMID 39196887）与本条是**不同论文**（同一类设计、同为 2860 人筛查），请勿合并计数。

### F. 正念 App 与冥想：收益小、偏倚高、不良效应普遍

**F1. 23 项 RCT 的系统综述：小到中等改善、总体偏倚风险高、无一项研究攻击性结局。**
Véliz-Montoya FA, Nieto-González S, Salinas-Layana A, Pizarro-Ruiz JP. *Mindfulness on the Palm of Your Hand: A Systematic Review of Mobile Mindfulness Apps and Their Effects on Well-Being, Compassion, and Aggression in Non-Clinical Adults.* Healthcare (Basel) 14(11):1512（2026-05），DOI 10.3390/healthcare14111512（PMC13256837）。六个数据库、2014 年起、PRISMA 2020、**23 项 RCT**、Cochrane RoB-2：
- 幸福感结局（正性情感、生活满意度、心理福祉）**小到中等改善**；
- 慈悲证据**有限且混杂**；**无一项研究涉及攻击性**；
- **依从率差异大，总体偏倚风险高**；
- 结论：可能是可及的工具，但对更广的社会情绪功能影响不明；需要**主动对照与行为结局**。
来源：<https://doi.org/10.3390/healthcare14111512> `[一手研究]` 置信度：**中**

**F2. 冥想不良效应：25–87% 报告不良效应，3–37% 出现功能受损。**
Matko K, Van Dam NT. *Beyond serenity: Adverse effects of meditation and mindfulness in clinical practice.* Current Opinion in Psychology（2026），DOI 10.1016/j.copsyc.2025.102197。摘要原文：
- 「Recent studies reveal that **25-87 % of those who engage in meditation report adverse effects (AEs), with 3-37 % experiencing functional impairment (e.g., inability to work)**.」
- 常见不良效应：**焦虑、抑郁、创伤再体验**；
- 闭关参与与既有心理健康问题可能提高风险，**因果未明**；
- 建议：**充分筛查、知情同意、持续监测**，设定清晰预期、提供心理教育支持、必要时调整干预。
来源：<https://doi.org/10.1016/j.copsyc.2025.102197> `[一手研究]` 置信度：**中—高**（数字为摘要原文；范围极宽反映测量不一致）

**F3. RESPOND 试验：MBCT 组治疗归因的不良效应 70.3%，症状加重 12.7%。**
*An evaluation of negative effects of mindfulness-based cognitive therapy in difficult-to-treat depression: Deteriorations, symptom exacerbations, and unwanted effects in the RESPOND trial.* Psychological Medicine（2026），DOI 10.1017/s0033291726106850。**234 名难治性抑郁成人**；两组临床显著恶化均 **≤2%**；**症状加重 12.7%**（MBCT 组）；**治疗归因的不良效应 70.3%**（多为轻到中度影响）；累计负面影响越大，随访抑郁结局越差；**绝望相关效应预测基线有自杀意念者更强的自杀意念**。来源：<https://doi.org/10.1017/s0033291726106850> `[一手研究]` 置信度：**中—高**

**F4. 状态正念：只有主效应、没有缓冲效应；与负性情绪无关联（N = 200，16 天经验取样）。**
*The role of mindfulness in attenuating the adverse effects of daily negative events: An experience sampling study.* Emotion（2026），DOI 10.1037/emo0001628。**预注册**；**100 对同居伴侣（N = 200）**，2021–2024 年间取样；**每天 5 次问卷 × 16 天**，佩戴 Fitbit 监测心率。
- 注册分析显示**主效应存在但无缓冲效应**：状态正念预测**女性**更高的正性情绪与更低心率；
- **与负性情绪无关联**；**不调节压力源与压力反应（情绪与心率）的关系**；
- 换用条目更多的状态正念量表后，二次注册分析才出现缓冲效应。
来源：<https://doi.org/10.1037/emo0001628> `[一手研究]` 置信度：**中—高**
**对微光的含义**：呼吸室**不得**承诺「减少负面情绪」「缓解焦虑」——即便正念有效，证据也主要落在**正性情绪**一侧，且存在性别差异与量表敏感性。`[推断]` 置信度：中高

### G. 屏幕时间：效应真实但小，且 6 周回弹

**G1. 随机对照试验：3 周限制智能手机使用 ≤2 小时/天，效应小到中等，6 周后回弹。**
*Smartphone screen time reduction improves mental health: a randomized controlled trial.* BMC Medicine（2025），DOI 10.1186/s12916-025-03944-z。**125 名学生随机（分析 111 人；70 女；平均 22.68 ± 2.6 岁；基线屏幕时间 276 ± 115.1 分钟/天）**，干预组（n = 58）≤2 小时/天 × 3 周，对照（n = 53）：
- 幸福感 **η² = .053**；抑郁症状 **η² = .109**；睡眠质量 **η² = .048**；压力 **η² = .085**；
- 干预后组间均值差分别为 −1.54、2.11、2.59、6.91；
- **6 周随访时屏幕时间回弹至接近基线**。
来源：<https://doi.org/10.1186/s12916-025-03944-z> `[一手研究]` 置信度：**高**（对数字）
**对微光的含义**：「少看屏幕」有真实但小的短期效应且**不可持续**——所以微光不该做「屏幕时间目标」，而应提供**结束屏幕使用的摩擦与出口**（把屏幕放下、纯听续播）。`[推断]` 置信度：中高

### H. 平静技术、慢软件、日本美学：规范文本可靠，疗效证据缺失

**H1. Calm Technology 八原则现状（2026-12 抓取 calmtech.com）。**
原则原文与子条目：①需要尽可能少的注意力（可沟通但不必开口 / 用不同感官创造环境觉知 / 不把用户带离任务）②告知并创造平静（人的首要任务不是计算而是做人 / 只给解决问题所需）③利用外周（可在外周与中心之间来回 / 外周是「告知而不超载」）④放大技术与 humanity 中最好的部分（为人设计 / **机器不该像人** / **人不该像机器**）⑤可沟通但不必开口 ⑥**失败时仍可工作**（失败时是否退到可用状态）⑦**恰当的数量是解决问题所需的最小值** ⑧尊重社会规范（缓慢引入、借助熟悉行为）。
页面另注：Calm Tech Institute 网站 **2024 年 5 月上线**；页面含「Amber Case at FutureSpaces in May 2024」；参考文献最早为 2011 年、最近为 2023 年。**页面自身存在重复**：原则 ⑤ 与原则 ① 的第一条子项文字相同（"Technology can communicate, but doesn't need to speak"）。
来源：<https://calmtech.com/> `[官方文档]` 置信度：**高**（文本）/ **不适用**（有效性——八原则本身没有任何对照实验）

**H2. 2026 年 HCI 领域的 calm technology 动向（均为 arXiv 预印本，未经同行评议）。**
- *CalmAR: Principles for Calm and Intelligent Everyday AR Experiences*（arXiv:2612.33539v1，2026-12-20）：为支持心理福祉的上下文感知 AR 界面提出初步原则（不突兀、不分心、不压倒、安全，同时保留效用与生产力）。
- *Equanimity in HRI: Applying Calm Technology Principles to Human-Robot Interaction*（arXiv:2606.09836v1，2026-04-20）：把平静技术原则改写为家用辅助机器人指南。
- *Ambient Analytics: Calm Technology for Immersive Visualization and Sensemaking*（arXiv:2602.19809v1，2026-02-23）：把可视化放进注意外周以降低认知超载。
- *Non-urgent Messages Do Not Jump into My Headset Suddenly! Adaptive Notification Design in Mixed Reality*（arXiv:2603.05893v1，2026-03-06）：按紧急度在**外周 / 手部锚定 / 中心**之间移动消息，**降低心理与时间负荷与挫败感，同时感知水平与集中式通知相当**。
来源：<http://export.arxiv.org/api/query?search_query=all:%22calm%20technology%22&sortBy=submittedDate&sortOrder=descending> `[一手源码]`（预印本）置信度：**中**（未经同行评议）
**对微光的含义**：最后一条给出了「通知分级到外周」的具体机制，可作为「提醒只在阅读结束后、且只进通知中心」的机制性依据。`[推断]` 置信度：中

**H3. 「slow software」没有学术正典，只有实践者文章。**
本轮检索到的均为博客 / 实践者期刊：NZWE Journal《Calm software》（2025-09-15）、Mayank Tomar《The Quiet Revolution of Slow Software》（2025-11-14）、Julie Good《Slow Interfaces: Designing for Reflection in a Fast Web》（2026-02-11）。后者把 slow interfaces 与 seamful design（Chalmers & Galani）联系到「刻意延迟、可见接缝、有意识的过渡」。**本轮未取得任何同行评议的 slow software 定义、测量或效果研究**。来源：<https://nzwe.com/journal/calm-software>、<https://mayanktomar.com/blog/the-quiet-revolution-of-slow-software>、<https://juliegood.com/2026/02/11/slow-interfaces-designing-for-reflection-in-a-fast-web-2/> `[社区反馈]`（实践者）置信度：**低**
**结论**：slow software 只能作为**设计立场**引用，不能作为效果依据；引用时应写「实践者共识」而非「研究表明」。

**H4. 侘寂可以表达在 UI 里，但感知依赖文化素养。**
杉本美貴・城川真実「Industrial Product and UI Design that Expresses the 'Wabi' Aesthetic」, *Advances in Data and Design Research Symposium* 28(1):46（2023-07-31，J-STAGE）。以智能手机屏幕 UI 设计验证先前导出的「侘び」造型手法，方法为**专家访谈 + 用户问卷**（样本量摘要未给）。结论：手法可表达于工业产品与 UI；**受试者对「侘び」的感知随其对侘び的理解程度而变，而设计的「日本性」无论理解与否都被感知到**。来源：<https://www.jstage.jst.go.jp/article/adrjssd/28/1/28_1_46/_article/-char/en> `[一手研究]`（设计研究）置信度：**中**
**对微光的含义**：侘寂 / 留白 / 間 可以作为**视觉语言**，但**不能作为普适的治愈机制**；对不了解侘寂的用户，它只会读成「很日式」。`[推断]` 置信度：中高

**H5. 「侘び」造型手法清单（仅检索摘要，未取到全文）。**
杉本美貴・城川真実・大久保爽一郎「『侘び』を表現するための造形手法に関する研究」, 日本デザイン学会誌 66(2):49（2019-09-30）。从千利休茶事 **144 件逸话**中把「作為」目的分为 **5 类**，并与 **54 件茶道具**的造型特征对照，导出 10 项造型手法：実用の作為（使用性への配慮、適材適所）／未完の作為（簡潔な表現、余地を残す、ネガティブをポジティブに転換）／調和の作為（形や素材のリズム感、物・人・時間・空間への配慮と取り合わせ、端正で安定感のある表現）／隠伏の作為（技巧を隠す、最小限の変化量）／婉曲の作為（間接的な表現、見立て）。来源：<https://www.jstage.jst.go.jp/article/jssdj/66/2/66_2_49/_article/-char/ja>（本轮 fetch 失败，仅取到检索摘要）`[一手研究·仅摘要]` 置信度：**低—中**
**可用之处**：「余地を残す（留余地）」「最小限の変化量（最小变化量）」「技巧を隠す（藏技巧）」「間接的な表現（间接表达）」四条与微光的「不新增常驻控件 / 工具默认隐去 / 动效只解释因果」高度同构，可作为**设计评审的词汇表**（不是疗效依据）。

**H6. iyashikei / hygge：无任何 RCT。**
- iyashikei：现有证据为游戏设计研究与质性分析（2021 年台湾硕士论文以《旅行青蛙》《企鹅岛》《深海水族馆》三款为样本，发现情绪设计的**行为层与反思层**对自我接纳显著相关，白帽游戏设计元素与三层情绪设计对疗愈感受均为正向关联）；另有 2024 年学术博客与 2026 年会议论文（日本治愈小说中的咖啡 / 书 / 猫母题）。`[一手研究]`（设计 / 质性）置信度：**低**
- hygge：15 名囊性纤维化成人的现象学研究（2024，*J Holist Nurs* 系）、2025 年符号学论文（把 hygge 解析为与特定光线品质相关的「情感结构」）、2026 年哈萨克斯坦大学生横断面研究。**无干预研究**。`[一手研究]`（质性 / 横断面）置信度：**低**
**结论**：这两条不能进入任何「证据支撑的治愈机制」清单；只能作为文化语汇与命名参考。

### I. 室内自然与多感官

**I1. 多感官亲自然刺激优于单一视觉（LF/HF 下降 19.88–29.74%）。**
張楠・蔡鋼偉・張涛ら「回復性室内環境デザイン：多感覚バイオフィリック刺激の心理・生理的効果」, 日本建築学会環境系論文集 91(846):428（2026-08-01，J-STAGE）。三种条件：视觉 / 视觉+嗅觉 / 视觉+嗅觉+听觉；主观评价 + 心电 + EEG（含 EEG 微状态）。
- 三种亲自然环境**都**促进压力恢复，**多感官优于单一感官**；
- **视觉+嗅觉+听觉**显著提升副交感活动，**LF/HF 下降 19.88–29.74%**；
- **视觉+嗅觉**更好地抑制警觉相关微状态、增加放松相关微状态；
- MS-F 与恢复性感知正相关；CatBoost 预测舒适与偏好**准确率 > 87%**。
来源：<https://www.jstage.jst.go.jp/article/aije/91/846/91_428/_article/-char/ja> `[一手研究]` 置信度：**中**（**样本量未取得，待核实**；嗅觉通道在桌面软件中不可用）
**对微光的含义**：声景与视觉同时提供优于只给画面——这支持「电台舞台 + 声景绑定」而非「只做静态封面」。`[推断]` 置信度：中

---

## 可直接落地的规格

### S1. 12 条可落地的治愈设计原则（每条含证据与具体做法）

| # | 原则 | 证据 | 具体做法（可验收） |
|---|---|---|---|
| P1 | **零打断优先于一切氛围** | B5（g = −0.6411）；H1 原则 ①③ | 阅读面静止可见项不超过 §1.2 预算；氛围层永不覆盖正文；任何氛围元素在无输入时 0 FPS；禁止在阅读中触发任何视觉提示 |
| P2 | **声景必须非语义** | B3（语义噪声损害理解，非语义不损害） | 六轨（Rain / Fireplace / Breeze / Cosmos / Train / Piano）与电台环境声写死验收：**不含可辨人声、语音、类语音共振峰结构**；新增轨道须过此检查并写进 §8 第 19 项验收 |
| P3 | **声景的价值是「维持情绪正性」，不是「提升理解力」**；默认不追求纯静音 | B4（理解无差异；音乐维持正性；静音组能量下降） | 文案只写「不那么空」「陪你待着」；不写「提高专注 / 提升理解」；声景默认保留一个极低电平底噪而非绝对静音（可关） |
| P4 | **不承诺注意力恢复** | A1（效应小、异质大、最大差异约 30 分钟）；A2 待核实 | 全产品删除「恢复注意力 / 减压 / 放松大脑 / 缓解疲劳」；电台与窗景文案统一为「陪你待一会儿」；设计评审中若出现「有研究证明」必须附本表出处 |
| P5 | **舞台要有远景层与水平分布的兴趣点** | A3（借景 + 水平分布；远景被遮挡的对照组心率上升 5%） | 电台场景与书房窗景验收：① 至少三层深度（前景 / 中景 / 远景），远景不得被前景实体遮挡超过 1/3；② 兴趣点沿水平方向分布，不得全部聚在画面中心 1/3；③ 26 个场景逐个标注「有无远景层」 |
| P6 | **声景按方向标注用途，不把「雨」当万能** | B2（鸟鸣=降压力增放松；虫鸣=降定向注意；雨=降参与度） | 电台/声景预设卡加一行**用途标签**（不是疗效宣称）：「想静下来」/「想醒一点」/「睡前收束」；睡眠定时场景默认落到「降参与度」类；不得出现「雨 = 治愈」的隐含排序 |
| P7 | **主观好评 ≠ 生理有效** | A3（KUG 组心情改善但心率 +5%）；F4（状态正念只对正性情绪有效、且有性别差异） | 禁止用「用户自评变好了」作为治愈性验收证据；产品内**不做**「你现在感觉好些了吗」式问询、不做情绪打分 |
| P8 | **低饱和是审美纪律；明度方向才有联想证据** | D1（亮→正性、暗→负性、灰→负性低唤醒）；D2（粉彩无情绪效应） | ① 保留 HSL < 80% 约束，但**理由写成品牌识别与对比度可控**，不写「更治愈」；② **禁止用中性灰做纸面/大面积表面**（纸面必须是暖白或当前空间 paper 令牌）；③ **暗色三套（`night` / `lantern` / `prism`）不作默认**，默认保持 `forest` |
| P9 | **暖光只做体感，不做「护眼 / 防蓝光 / 助眠」** | C1（Cochrane 17 RCT）；C3（2026 综述）；C2（正向结果仅对镜片与泪膜成立） | 「护眼暖光」改名为「夜间暖光」；界面与文档删除「护眼」「防蓝光」「助眠」「改善睡眠」；说明文案只写「让屏幕不那么亮」；不提供「蓝光强度百分比」这类暗示生理效应的参数 |
| P10 | **睡前出口是「结束屏幕使用」，不是「再读一会儿」** | G1（3 周限制效应小到中等，6 周回弹）；R11 D4（CDC 30 分钟、Chang 2015） | 静读计时归零时，主按钮是「把屏幕放下」（熄屏仅保留音频），次级才是「再读一段」；**不做屏幕时间目标 / 每日上限 / 屏幕时长统计** |
| P11 | **呼吸 / 正念类功能必须带停止出口、不引导创伤、不做情绪评估** | F2（25–87% 不良效应、3–37% 功能受损）；F3（70.3% 治疗归因不良效应）；F4（与负性情绪无关联） | ① 呼吸室底部固定一行「如果头晕或不舒服，请停下来，正常呼吸」（R11 S2 已给，本轮未见落地证据）；② 结束文案不追问原因、不打分；③ 6 次/分默认与 4-7-8「证据较弱」标注保持（§8 第 23 项已落地）；④ 手账不提供创伤 / 负面引导语 |
| P12 | **侘寂 / 留白 / 間 是文化编码的视觉语言，不是普适治愈机制** | H4（感知随对侘び的理解而变；「日本性」恒被感知）；H6（iyashikei / hygge 无 RCT） | 视觉语言可继续用（留白、最小变化量、藏技巧、间接表达）；但**任何文案、命名、对外材料都不得把「留白 / 侘寂 / 治愈系」写成机制或效果**；设计评审中把它们归入「风格」而非「证据」 |

### S2. 8 条伪科学 / 反例（不要做）

| # | 不要做 | 反证 |
|---|---|---|
| X1 | 「读得越多越治愈」「每天读 N 分钟」 | E1（阅读频率对焦虑 / 抑郁 / 精神病样症状无显著效应）；R11 A2（读小说本身不即时改善情绪） |
| X2 | 「低饱和 / 粉彩色让人更平静」 | D2（n = 310，MANOVA p = .906，36 项比较仅 4 项显著） |
| X3 | 「看 40 秒自然画面就能恢复注意力」 | A1（最大差异约在 30 分钟；效应小、异质性大；仅工作记忆与注意控制可靠） |
| X4 | 「防蓝光 / 暖光滤镜护眼、助眠」 | C1（Cochrane：可能不减轻视疲劳、很可能无视力效应、睡眠不确定、记录抑郁症状增加等不良事件）；C3（屏幕光远低于视网膜光化学损伤阈值）；R11 D4（蓝光滤镜 App 与 PSQI 无关联 p = 0.925） |
| X5 | 「正念 App 能减少焦虑 / 抑郁」 | F1（小到中等、偏倚风险高、需主动对照）；F2（25–87% 不良效应、3–37% 功能受损）；F3（70.3% 治疗归因不良效应） |
| X6 | 「呼吸能降压 / 稳定情绪 / 减少负面情绪」 | R11 D3（所有呼吸条件对血压与情绪均无有意义改变）；F4（状态正念与负性情绪无关联） |
| X7 | 「背景音乐能提升阅读理解」 | B4（自选音乐 / 噪声 / 静音三组理解分数无差异）；B5（元分析 g = −0.6411，音乐类干扰在部分设计中下降更大） |
| X8 | 「侘寂 / iyashikei / hygge 是普适的治愈机制」 | H4（感知依赖文化素养）；H6（无任何 RCT，仅设计 / 质性 / 横断面） |

### S3. 治愈性宣称的负面清单（在 R11 S1 基础上扩充）

禁止出现（任何语言、任何页面、任何 PNG / 导出 / 命令描述 / 帮助文档）：
- R11 已有：治疗、缓解抑郁、缓解焦虑、降低压力、改善睡眠、提高共情、情绪管理、疗愈、治愈、每天 20 分钟、连续 N 天、21 天养成、情绪评分、心理状态、压力指数、我在听、我会陪着你、我想你。
- **本轮新增**：恢复注意力、注意力恢复、放松大脑、缓解疲劳、护眼、防蓝光、抗蓝光、助眠、屏幕时间目标、减少屏幕时间、静心、正念、冥想疗效、情绪更稳定、心率变异性、HRV、褪黑素、昼夜节律、45% 的人、87% 的用户、「研究表明」「研究证明」「科学验证」。
- 允许出现：安静、陪伴、放松、放慢、回到这一页、你自己选的那一句、陪你待一会儿、让屏幕不那么亮、今晚想被怎样对待。

### S4. 舞台 / 窗景的「借景」验收清单（新增，可进 DESIGN §6.2）

对 `web/src/radio/` 的 26 个场景与书房窗景逐个填表（原生面无 HTML / CSS，验收方式为渲染截图 + 人工判读）：

| 项 | 判据 | 依据 |
|---|---|---|
| 深度层数 | ≥ 3（前景 / 中景 / 远景），远景层可被独立辨识 | A3（借景） |
| 远景遮挡 | 前景实体对远景的遮挡面积 ≤ 1/3 | A3（KUG 的大雪松挡住远景 → 心率 +5%） |
| 兴趣点分布 | 主要兴趣点在水平方向上分布，不得全部落在中心 1/3 | A3（无邻庵注视点散布全视野；KUG 聚在中心） |
| 首次到访友好 | 首次进入该场景时不需要「学会看」即可看到远景 | A3（初次到访者获益更大） |
| 情绪宣称 | 场景名与描述中不含任何恢复 / 减压 / 治愈词 | A1、P4、S3 |

### S5. 声景用途标签（新增，可进 DESIGN §8 第 19 / 20 项）

| 标签（zh-CN / en-US） | 允许的轨道 / 场景 | 依据 |
|---|---|---|
| 想静下来 / To settle | 鸟鸣类、虫鸣类；`leaf_shadows`、`tea_steam` | B2（鸟鸣降压力增放松；虫鸣降定向注意） |
| 想醒一点 / To stay awake | 高参与度类（虫鸣 / 雨声的 Engagement 与 Interest 显著高于鸟鸣） | B2 |
| 睡前收束 / To wind down | 雨声类（降参与度）；`rain_glass`、`candle_screen` | B2 |
| 只作氛围 / Ambience only | 其余全部 | A1、P4 |

**硬约束**：标签是**用途**不是**疗效**；标签文案不得含「治疗 / 助眠 / 减压」；一个轨道可以有多个标签；不得给轨道排「最治愈」名次。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件或页面 | 成本 | 风险 | 是否需要修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **宣称负面清单 v2（删除「护眼」+ 新增恢复 / 助眠 / 正念类词）** | 把「护眼暖光」改名「夜间暖光」，并把「恢复注意力 / 助眠 / 减压 / 正念疗效 / 研究表明」列入禁用词表 | `DESIGN.md` §8 第 09 项（`DESIGN.md:508`）与 §9 否决条件；`web/src/shared/i18n.ts` 与原生 i18n 词条（**未读实现，待核实**） | 小 | 低（纯文案） | **需要**：§8 第 09 项的「护眼暖光」措辞、§9 第 3 条新增宣称类否决项；不需要改 §2 令牌 | 强（C1 Cochrane + C3 + A1） |
| 2 | **舞台「借景」验收清单** | 给 26 个电台场景与书房窗景逐个标注深度层数、远景遮挡、兴趣点分布，未达标者不进默认轮换 | `DESIGN.md` §6.2（v2.5 修订段）+ `web/src/radio/` 场景元数据（**未读实现**） | 中 | 中（部分场景可能不达标，需重排默认顺序；可能触发「是否算改规格」的争议） | **需要**：§6.2 新增一条验收表；不改 §2 品牌识别、不改 §6.3 动效与 0 FPS | 中—强（A3，n = 16 单日研究；方向明确但样本小） |
| 3 | **声景「非语义 + 用途标签」双约束** | 六轨与电台环境声写死「无可辨人声 / 语音」，并给预设加用途标签（想静下来 / 想醒一点 / 睡前收束 / 只作氛围） | `DESIGN.md` §8 第 19 / 20 项（`DESIGN.md:514`–`515`）+ `crates/core` 声景合成与 `web/src/radio/` 预设（**未读实现**） | 小—中 | 低—中（非语义约束对「琴韵 Piano」需确认合成器不产生类语音共振峰；标签可能被视为新增常驻控件——必须放在预设卡内，不占首屏预算） | **需要**：§8 第 19 / 20 项各加一条验收项；**不得**新增首屏项（§1.2 预算不变） | 中（B3 儿童样本；B2 n = 40 EEG） |
| 4 | **睡前出口改为「把屏幕放下」为主按钮** | 静读计时归零时，主按钮是「把屏幕放下」（熄屏仅留音频），次级才是「再读一段」 | `DESIGN.md` §8 第 18 项（`DESIGN.md:513`）+ 静读计时结束页（**未读实现**） | 中 | 中（与「再读一会儿」的商业直觉冲突；需确认听书/声景在熄屏后的续播链路已存在） | **需要**：§8 第 18 项的验收指令补一句；不改 §1.2 预算（该按钮在计时结束态出现，属临时出口） | 中（G1 RCT 效应小且回弹；R11 D4 已给方向） |
| 5 | **色彩纪律改写理由 + 暗色不作默认 + 禁大面积灰** | 把「HSL < 80%」的官方理由从「更治愈」改为「品牌识别与对比度可控」，明确暗色三套不作默认、纸面禁中性灰 | `DESIGN.md` §2.1（`DESIGN.md:78`–`90`）与 §2.2 | 小 | 低—中（改动理由不改动数值；但「暗色不作默认」需确认当前默认确为 `forest`——§2.1 已写 `forest` 默认，**无冲突**） | **需要**：§2.1 表下补一句理由与默认口径；**不改动任何令牌数值**（AGENTS §1.1 不许改品牌识别，本条只改表述） | 中—强（D1 联想层面强；D2 证明饱和度无情绪效应） |

---

## 与现有实现的差距

> 本轮**只实读了 `DESIGN.md`（v2.4 首行 + v2.5 就地修订，全文 544 行）与两份旧报告**；`crates/**`、`web/src/**` 一律**未读**（无 shell / grep 工具）。以下 file:line 均为 `DESIGN.md` 行号。

### 已经做对、应保持（本轮证据支持）

| 现有规格 | 本轮证据 |
|---|---|
| 呼吸室默认 6 次/分（吸 4 / 呼 6，无屏息），4-7-8 为可选项并标注「证据较弱」，60 秒即止、可提前结束、减动只用文字节拍（§8 第 23 项，`DESIGN.md:518`） | F2 / F3 / F4（不做疗效宣称、有停止出口）；R11 D3（6 bpm 优于 4-7-8）。**R11 的 G1 差距已闭合** |
| 舞台亮度调制 ≤ 0.7Hz、振幅 ≤ 12%，瞬态提亮 ≤ 20% 且面积 < 25%（§6.2） | P1（零打断优先）、H1 原则 ①③（外周、不超载） |
| 静止态严格 0 FPS；电台前台暂停慢呼吸为唯一例外（§6.3，v2.5 修订） | H1 原则 ⑦（最小必要技术）、P1 |
| 书页预算 4（听书期间 5，其中 1 项是「正在读」条）、专注 2、零常驻 chrome（§1.2，`DESIGN.md:52`–`64`） | P1、B5（g = −0.6411） |
| 九套空间 accent 饱和度全部 < 80%（`forest` 68.5% … `howl` 29.9%，`DESIGN.md:82`–`90`） | P8（保留为品牌纪律，但**理由需改写**） |
| 「合上书」零成功弹窗 / 零编号 / 零庆祝动效（§4.3） | E1（阅读量不是保护因素）、R15 B3（仪式恢复控制感） |
| 「真实来源优先」、demo 模板与单字硬配古诗不得进入任何界面 / 导出 / PNG（§5） | F2（预写安慰话术 = 伪治愈形态）、P11 |

### 差距（按优先级）

**G1（P0，文案 / 合规）· 「护眼暖光」的「护眼」与一切恢复性宣称仍在规格里。**
`DESIGN.md:508`（§8 第 09 项）写「工具 → 排版 → 护眼暖光」。按 C1（Cochrane 17 项 RCT：可能不减轻视疲劳、很可能无视力效应、睡眠不确定、记录抑郁症状增加与情绪低落）与 C3（屏幕光远低于视网膜光化学损伤阈值），「护眼」是不被证据支持的宣称。**建议**：改名为「夜间暖光」，说明文案改为「让屏幕不那么亮」；同时把 S3 的新增禁用词写进 §9 否决条件。置信度：高（证据） / 中（落地位置，未读 i18n 实现）

**G2（P0，文案）· 规格里没有任何「宣称负面清单」。**
`DESIGN.md` 全文与 §9 的三条否决条件（`DESIGN.md:536`–`544`）都只否决实现缺陷（入口不可完成、隐私泄露、历史失真、原生越界、静止取帧、装饰噪音、桥接漂移），**没有一条否决疗效宣称**。R11 S1 建议过但未见落地。**建议**：§9 新增第 4 条「出现 S3 清单中任一词即拒绝放行」。置信度：高

**G3（P1，舞台）· 舞台规格里没有「远景 / 兴趣点分布」维度。**
§6.2（v2.5 修订）登记了 26 场景 + `auto`、默认落到 `rain_glass`、玻璃祖先链约束、词卡遮罩、色散滤镜链，但**没有任何关于画面深度或兴趣点分布的验收项**。按 A3，被遮挡远景 + 中心聚簇兴趣点的场景会让心率反向上升（KUG +5%），而当前默认恰恰是 `rain_glass`（雨窗，天然是「近景玻璃 + 模糊远景」结构）。**建议**：按 S4 逐场景填表；未达标者不进默认轮换。置信度：中（n = 16 单日研究）

**G4（P1，声景）· 六轨声景没有「非语义」约束，也没有用途标签。**
§8 第 19 项（`DESIGN.md:514`）列出六轨名称与 v2.5 的四条数值验收（指数分布事件间隔、频率决定衰减、风铃 5 模态、采样率口径），但**没有一条约束声学内容是否可辨语义**。按 B3，语义性背景噪声显著损害阅读理解。**建议**：加「无可辨人声 / 语音 / 类语音共振峰」验收 + S5 用途标签。置信度：中（B3 为儿童样本）

**G5（P1，睡前）· 睡前场景仍缺「把屏幕放下」主出口。**
§8 第 18 项（`DESIGN.md:513`）只有「末 60 秒渐弱、归零停播熄灯」。按 G1（限制屏幕时间的效应小到中等且 6 周回弹）与 R11 G5，需要显式的「结束屏幕使用」出口（熄屏仅留音频）作为**主按钮**。置信度：中高

**G6（P2，色彩）· §2.1 没有写明「低饱和的理由」，也没有写明暗色不作默认。**
`DESIGN.md:78`–`90` 的表格只给数值与对比度；「每套只用一个功能强调色，HSL 饱和度 < 80%」（§2.2）没有理由说明。按 D2（粉彩无情绪效应）与 D1（明度方向才是最强联想），理由应改为「品牌识别 + 对比度可控 + 墨痕叠加不刺眼」，并显式写「暗色三套不作默认、纸面禁中性灰」。置信度：中

**G7（P2，伦理）· 呼吸室缺「头晕请停止」出口的规格条目。**
§8 第 23 项（`DESIGN.md:518`）写了「可提前结束」但**没有** R11 S2 要求的固定安全文案。R11 记录的 6 bpm 轻度过度换气证据 + F2（25–87% 不良效应）使这条成为必要项。**未读实现，无法确认是否已落地**。置信度：中

**G8（P2，验收方法）· §9 没有否决「用自评当疗效证据」。**
按 A3（心情改善但心率 +5%）与 F4（只对正性情绪有效、有性别差异），任何「用户说变好了所以有效」的验收都不成立。**建议**：§9 第 3 条补一句「不得以用户自评代替效果证据；本产品不做效果验收」。置信度：中高

---

## 矛盾与缺口

### 矛盾（保留，不强行调和）

1. **背景音乐到底伤不伤阅读理解**：B5 元分析（32 项研究，Hedges' g = −0.6411，TV / 音乐类干扰在被试间设计中下降更大）vs B4 单次 RCT（n = 279，自选音乐 / 噪声 / 静音三组理解分数**无差异**，且音频特征与分数无相关）。可能调和：**自选 vs 强制**、**被试间 vs 被试内**、**理解任务难度**；本轮无法判定。**对微光的保守读法**：声景默认低电平、非语义、可一键关闭，且**不做**「提升理解」的宣称。
2. **防蓝光到底有没有用**：C1 Cochrane 2023（17 项 RCT，可能不减轻视疲劳、很可能无视力效应、睡眠不确定）vs C2 2026 双盲 RCT（96 人 / 3 个月，CVS-Q P = 0.004、Asthenopia P = 0.001、OSDI P = 0.002，TBUT P = 0.002，**睡眠无变化**）。调和方向：C2 的效应走的是**泪膜稳定性**（镜片物理效应），与 Cochrane 关注的视觉功能 / 睡眠不是同一结局；**两者都不支持软件暖光滤镜的任何宣称**。
3. **「减少屏幕时间」的效应可持续性**：G1 显示 3 周干预有效但 6 周回弹；这既支持「提供结束屏幕使用的出口」，也反对「设屏幕时间目标」。
4. **正念的效果方向**：F1（小到中等改善、偏倚高）vs F2 / F3（不良效应普遍）vs F4（只有主效应、无缓冲效应、与负性情绪无关联）。三者并存，最稳妥表述是「有小幅正性情绪收益，同时不良效应普遍，且证据质量不足以支撑产品宣称」。
5. **自然暴露的「剂量」**：A1（最大差异约 30 分钟、非线性）vs 大量文献中的「40 秒绿屋顶」类短时范式（Lee 2015 等）。本轮未取到短时范式的原始研究全文，**不据此下结论**。
6. **色彩：联想可靠但体验不可靠**：D1（132 篇文献方向一致，但作者明确指出多为抽象联想）vs D2（n = 310 粉彩无情绪效应）。二者不冲突（一个测联想，一个测体验），但**产品设计只能依赖前者，且必须承认其外推限制**。

### 缺口（本轮未能核实）

1. **Bell 2025 的具体效应量数值**（各认知域 g 值、30 分钟峰值的回归系数）：摘要只给方向与「small / substantial」，本轮仅取到摘要原文（ScienceDirect 403、Europe PMC 未收录）。搜索摘要中出现的「工作记忆 g = 0.24、注意力控制 g = 0.16、30 分钟倒 U 型 β」来自一篇中文二手综述（ebiotrade.com），**未核原文，不予采用**。`待核实`
2. **Mangan 2026 观点文章的「35% 零结果率」**：仅检索摘要。`待核实`
3. **JCPP Advances 2026 的样本量**：摘要未给。`待核实`
4. **Zieliński 2015（饱和度与皮肤电）、Weijs 2023（VR 明度 / 色相与生理唤醒）**：仅检索摘要。`待核实`
5. **杉本等 2019「侘び」造型手法全文**（5 类作為 / 10 项手法）：J-STAGE 页面本轮 fetch 失败，仅取到检索摘要。`待核实`
6. **J-STAGE 2026 多感官亲自然研究的样本量**：摘要未给。`待核实`
7. **R11 遗留待核实项，本轮结果**：
   - **Don Norman《Emotional Design》三层**：**已核实层级名称**（visceral / behavioral / reflective；本能层 = 感官决定的即时无意识反应、行为层 = 使用 / 功能 / 可用性、反思层 = 经由文化 / 社会 / 个人影响随时间形成的意义与情感联结）。但**出版年份未核实**（Wikipedia 信息框写 2003，参考文献列 Basic Books 2005 与 2007 版）。来源：<https://en.wikipedia.org/wiki/Emotional_Design> `[二手]` 置信度：中（层级名称）/ 低（年份）
   - **Gregory 2004 元分析效应量 0.77**：本轮未核实。`待核实`
   - **国家卫健委 12356 政策文件正文**（<https://www.gov.cn/zhengce/zhengceku/202412/content_6994470.htm>）：本轮 fetch 报错（`Cannot read properties of null`），**仍未核实**；R11 的 12356 事实仍以新华社 / 新华网两篇报道为准。
   - **Cal Newport「30 天数字断舍离」官方细则页**：本轮未核实。`待核实`
8. **slow software 的同行评议定义与效果研究**：本轮**未找到任何一篇**（不是检索失败，是检索后确认不存在于主流学术索引）。这是一个真实的证据缺口。
9. **iyashikei / hygge 的干预研究**：本轮未找到任何 RCT。
10. **项目内实现现状**：`crates/**` 与 `web/src/**` 全部**未读**（无 shell / grep）。G1–G8 中所有「未落地」判断均基于 `DESIGN.md` 文本，**必须由后续 lane 读代码核实**；特别是：①「护眼暖光」在 i18n 词条中的实际字符串；② 呼吸室是否已有头晕安全文案；③ 六轨声景合成是否含类语音成分；④ `rain_glass` 场景是否有独立远景层；⑤ 静读计时结束页是否已有「把屏幕放下」入口。
11. **Chang 2015 的三篇 PNAS Comment**（R11 标为未读）：本轮未读，仍未核实。

---

## 来源清单

### 保留（一手 / 官方 / 直接相关）

**注意力恢复与自然**
1. Bell CN, St George R, Honan C, Bell LJ, Jolly ATW, Matthews A. *The relationship between nature exposures and attention restoration, as moderated by exposure duration: A systematic review and meta-analysis.* J Environ Psychol 104:102632 (2025) — <https://doi.org/10.1016/j.jenvp.2025.102632>；摘要原文 <https://api.openalex.org/works/doi:10.1016/j.jenvp.2025.102632?select=abstract_inverted_index> — 80 项研究 / 273 个结局 / 仅工作记忆与注意控制可靠 / 约 30 分钟 / 效应小、异质性大
2. Goto S, Takase H, Yamaguchi K, et al. *Eye movement patterns drive stress reduction during Japanese garden viewing.* Front Neurosci 19:1581080 (2025) — <https://pmc.ncbi.nlm.nih.gov/articles/PMC12119466/> — n = 16；KUG 心率 +5% vs 无邻庵持续下降；place F(1,15)=14.43；眼动 d = 1.05 / 0.98；心情改善与心率分离
3. Mangan BE. *Operational drift…* Front Psychol (2026-03-12) — <https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2026.1780136/full> — **仅检索摘要**（35% 零结果率待核实）

**声音**
4. *Effects of Sound Interventions on the Mental Stress Response in Adults: Scoping Review.* JMIR Ment Health (2025) — <https://doi.org/10.2196/69120> — 34 项研究；自然声研究不足；部分干预有不良效应
5. *Electrophysiological evidence for the emotional benefits of auditory nature therapy…* Front Public Health (2026) — <https://doi.org/10.3389/fpubh.2026.1833630> — n = 40 EEG；鸟鸣 / 虫鸣 / 雨声方向不同
6. *Language Comprehension in Background Noise — Effects of Noise Type and Task Modality.* J Cogn (2026) — <https://doi.org/10.5334/joc.478> — n = 125；语义噪声损害、非语义不损害
7. *From Mozart to Fleetwood Mac…* Cogn Emot (2026) — <https://doi.org/10.1080/02699931.2025.2517810> — n = 279；理解无差异；音乐维持正性；静音组能量下降
8. *Distractions in digital reading: a meta-analysis of attentional interference effects.* Front Psychol (2025) — <https://doi.org/10.3389/fpsyg.2025.1671214> — 32 项研究；Hedges' g = −0.6411

**光与昼夜**
9. Singh S, Keller PR, Busija L, McMillan P, Makrai E, Lawrenson JG, Hull CC, Downie LE. *Blue-light filtering spectacle lenses…* Cochrane Database Syst Rev 2023;8:CD013244 — <https://doi.org/10.1002/14651858.cd013244.pub2> — 17 项 RCT；可能不减轻视疲劳；很可能无视力效应；睡眠不确定；抑郁症状增加等不良事件
10. Sahihalnasab SS, et al. *Three-Month Effects of Blue-Light Filtering Spectacle Lenses…* Clin Optom (Auckl) 18:655502 (2026-11-27) — <https://doi.org/10.2147/opto.s655502> — n = 96 双盲 3 个月；CVS-Q P = 0.004；TBUT P = 0.002；睡眠无变化
11. Campo-Beamud C, Roig-Ferreruela G. *Blue light and melatonin: A critical review…* Arch Soc Esp Oftalmol (Engl Ed) 101(10):502590 (2026) — <https://doi.org/10.1016/j.oftale.2026.502590> — 常规使用防蓝光眼镜无证据；屏幕光远低于损伤阈值

**色彩**
12. Jonauskaitė D, Möhr C. *Do we feel colours? A systematic review of 128 years…* Psychon Bull Rev (2025) — <https://doi.org/10.3758/s13423-024-02615-z> — 132 篇 / 42,266 人 / 64 国；亮→正性、暗→负性、灰→负性低唤醒；多为抽象联想
13. Leonard HJ, Andreu-Sánchez C, et al. *Pastel color does not modulate viewers' emotions in audiovisual projects.* Humanit Soc Sci Commun (2025-12-04) — <https://www.nature.com/articles/s41599-025-06336-z> — n = 310；MANOVA Wilks' Λ = .998, p = .906；36 项比较仅 4 项显著

**阅读与心理健康**
14. *A counterfactual and random intercept cross-lagged panel analysis of the effects of reading frequency on adolescent mental health…* JCPP Advances (2026) — <https://doi.org/10.1002/jcv2.70075> — 阅读频率对焦虑 / 抑郁 / 精神病样症状无显著效应
15. *Reading as therapy: medicalising books in an era of mental health austerity.* Health Sociol Rev (2025) — <https://doi.org/10.1080/14461242.2025.2509941> — 医疗化与社会区分的质性张力
16. *A study on the effects of four reading methods… taking Lao She's works as an example.* Front Psychol (2025) — <https://doi.org/10.3389/fpsyg.2025.1437790> — 2860 人筛查；纸质与听读最优（低置信度）

**正念与冥想**
17. Véliz-Montoya FA, et al. *Mindfulness on the Palm of Your Hand…* Healthcare (Basel) 14(11):1512 (2026) — <https://doi.org/10.3390/healthcare14111512> — 23 项 RCT；小到中等；偏倚风险高
18. Matko K, Van Dam NT. *Beyond serenity: Adverse effects of meditation and mindfulness in clinical practice.* Curr Opin Psychol (2026) — <https://doi.org/10.1016/j.copsyc.2025.102197> — 25–87% 不良效应；3–37% 功能受损
19. *An evaluation of negative effects of MBCT… RESPOND trial.* Psychol Med (2026) — <https://doi.org/10.1017/s0033291726106850> — n = 234；70.3% 治疗归因不良效应；12.7% 症状加重
20. *The role of mindfulness in attenuating the adverse effects of daily negative events: An experience sampling study.* Emotion (2026) — <https://doi.org/10.1037/emo0001628> — N = 200 × 16 天；无缓冲效应；与负性情绪无关联

**屏幕时间**
21. *Smartphone screen time reduction improves mental health: a randomized controlled trial.* BMC Med (2025) — <https://doi.org/10.1186/s12916-025-03944-z> — n = 111；η² = .053 / .109 / .048 / .085；6 周回弹

**平静技术 / 慢软件 / 日本美学**
22. Calm Technology 原则页 — <https://calmtech.com/> — 八原则与子条目原文；Calm Tech Institute 2024-05 上线；页面自身存在 ①.1 与 ⑤ 重复
23. arXiv「calm technology」最新提交（预印本）— <http://export.arxiv.org/api/query?search_query=all:%22calm%20technology%22&sortBy=submittedDate&sortOrder=descending> — CalmAR 2612.33539 / Equanimity in HRI 2606.09836 / Ambient Analytics 2602.19809 / MR 自适应通知 2603.05893
24. 杉本美貴・城川真実「Industrial Product and UI Design that Expresses the 'Wabi' Aesthetic」 — <https://www.jstage.jst.go.jp/article/adrjssd/28/1/28_1_46/_article/-char/en> — wabi 可表达于 UI；感知随理解程度而变；「日本性」恒被感知
25. 杉本美貴・城川真実・大久保爽一郎「『侘び』を表現するための造形手法に関する研究」 — <https://www.jstage.jst.go.jp/article/jssdj/66/2/66_2_49/_article/-char/ja> — **仅检索摘要**（144 件逸话 / 54 件茶道具 / 5 类作為 / 10 项手法）

**室内自然与多感官**
26. 張楠・蔡鋼偉・張涛ら「回復性室内環境デザイン：多感覚バイオフィリック刺激の心理・生理的効果」 — <https://www.jstage.jst.go.jp/article/aije/91/846/91_428/_article/-char/ja> — LF/HF 下降 19.88–29.74%；多感官优于单感官；样本量待核实

**R11 待核实项**
27. *Emotional Design*（Don Norman 三层）— <https://en.wikipedia.org/wiki/Emotional_Design> — 层级名称已核实（visceral / behavioral / reflective）；年份不一致

### 降权 / 未采用

- **ebiotrade.com《综述：自然暴露时长对注意力恢复的调节作用》**（<https://n.ebiotrade.com/newsf/2025-6/20250606172515523.htm>）：中文二手综述，给出 g = 0.24 / 0.16 与 30 分钟倒 U 型回归系数，**未核原文，一律不采用其数字**。
- **Scribd 上的 Bell 2025 全文副本**（<https://www.scribd.com/document/974717947/Bell-C-N-et-al-2025>）：非授权转载，未采用。
- **NZWE Journal《Calm software》、Mayank Tomar《The Quiet Revolution of Slow Software》、Julie Good《Slow Interfaces》**：实践者文章，仅用于说明「slow software 无学术正典」这一事实，不作为效果依据。
- **iyashikei 相关（2021 台湾硕士论文、2024 学术博客、2026 会议论文）与 hygge 相关（2024 现象学、2025 符号学、2026 横断面）**：设计 / 质性 / 横断面，**无干预研究**，仅作「证据缺口」举证。
- **Frontiers 页面 / PMC 全文页 / ScienceDirect / gov.cn**：本轮多次 fetch 失败或 403，已在对应条目注明。
- **JAMA 2025《Beyond Screen Time—Addictive Screen Use Patterns and Adolescent Mental Health》**：检索摘要未含可用数据，未采用。

### 方法说明

- 检索工具：`web_search`（Exa 间歇 429；Tavily 未配置 key）、`fetch_content`（readable / raw / answer 三种模式；answer 模式用于压缩 Europe PMC 的大型 JSON）。
- 数据源：Europe PMC REST（`https://www.ebi.ac.uk/europepmc/webservices/rest/search?...`，`resultType=core` 取摘要原文）、OpenAlex API（`abstract_inverted_index` 重建非 MEDLINE 收录期刊的摘要）、Crossref API（出版元数据与许可）、Semantic Scholar API（补充）、arXiv API、期刊全文页。
- `source_check`：**本轮未使用**（provider 配额限制）。所有决策关键数字均来自直接抓取的摘要原文或官方页面原文；仅取到检索摘要的一律标注。
- 本轮**只读**项目文件：`DESIGN.md`（全文，行号已定位）、`docs/research/README.md`、`docs/research/round2/R11-healing-psychology.md`、`docs/research/round3/R15-rituals-completion-retention.md`。**未写任何项目文件**；本报告是唯一写入产物。
- 未编造任何日期、版本号、DOI 或引用；无法核实的一律标「待核实」。
