# R11 ·「治愈感」的第一性原理：阅读心理、情绪设计与不焦虑的留存（第二轮增量）

> 调研时间：2026-12-18（相对 `docs/research/01..09` 与 `README.md` 的 2026-12-17 一轮为增量）
> 口径：只读代码与既有文档；本轮新增证据以**同行评议原始研究、官方机构页面、产品官方站点**为主。
> 证据类型标记：`[官方文档]`（机构/产品官方页面）、`[一手研究]`（同行评议原始论文或元分析）、`[评测]`、`[社区反馈]`、`[推断]`（研究者判断）。
> 本轮 `source_check` 未使用（Exa 配额 429）；关键结论均通过 Europe PMC REST（`https://www.ebi.ac.uk/europepmc/webservices/rest/search?...`）取回**摘要原文**或直接抓取官方页面核对，个别仅取到检索摘要的已标注。

---

## 摘要（5 条可执行结论）

1. **不要把产品说成「阅读疗法」。** bibliotherapy 的有效证据指向「结构化认知行为自助书 + 治疗师支持」，且成人有效、青少年多为零结果；**随便读一本小说不会即时改善情绪**（指定/自选小说对照中性文本均无显著差异）。文案与功能都应放弃「读完更治愈」的承诺，把「治愈」重新定义为**低打扰的连续性 + 可回望的私人经验**。
2. **把「回忆与回响」当作唯一有机制支撑的治愈动作。** 表达性写作的元分析显示效果真实但很小（总体 r=.075），且**关键调节变量是可复制的工程参数**：单次 ≥15 分钟、≥3 次、事件越近越好、给出具体问题或例子、**不上交作品**（心理健康效应 r=.178 vs 上交 r=.050）。这些直接决定手账/回响/合上书的设计，而不是靠文案。
3. **呼吸室默认改为 6 次/分（4:6 或 5:5，约 10 秒/周期），把 4-7-8 降为可选项并标注证据较弱。** 唯一直接头对头研究（n=84）显示 6 bpm 提升 HRV 优于方箱与 4-7-8，且所有条件对血压与情绪都**没有**有意义改变——呼吸室不能宣称「降压/改善情绪」，只能说「帮助你把呼吸放慢」。
4. **睡前场景必须以「结束屏幕使用」为目标设计。** CDC 明确建议睡前至少 30 分钟关闭电子设备；LED 电子书对照纸质书的 RCT 显示入睡更慢、褪黑素减少、次日警觉下降；蓝光滤镜 App 与睡眠质量无显著关联（p=0.925）。因此：暖光/渐弱熄灯只做**体感**不做疗效宣称，并提供**纯听（熄屏）睡前路径**作为默认出口。
5. **「不打卡」有硬证据支撑，但「陪伴式留存」目前只有设计判断。** 习惯形成无魔法天数（健身需数月、洗手需数周；成功形成者达峰中位数 59 天），**线索绑定日常惯例与绑定时间同样有效**——所以提醒应绑在用户既有惯例上而不是固定钟点。Forest 官网明确使用 streaks / coins / leaderboard / 损失厌恶，潮汐官网首页未见此类表述：**反游戏化是可差异化点，但「反打卡提升留存」尚无直接研究证据，需自测。**

---

## 关键发现

### A. 阅读为什么「治愈」——证据到底支持什么

**A1. bibliotherapy 有效，但有效的是「结构化自助书 + 治疗师支持」，不是「读书」本身。**
- Gualano 等 2017 系统综述（*Clinical Psychology Review*）：306 条检索结果纳入 10 篇（8 项 RCT，1347 人），随访 3 个月至 3 年；**成人 6 项显示抑郁症状下降，青少年 4 项无显著结果**。
  来源：<https://doi.org/10.1016/j.cpr.2017.09.006> `[一手研究]` 置信度：高
- Gregory 等 2004 元分析（*Psychotherapy: Theory, Research, Practice, Training*）：29 项认知取向阅读疗法研究，其中 17 项设计较强者（前后测 + 等待名单对照）效应量约 **0.77**（数值取自检索摘要原文；**该刊未被 Europe PMC 收录，DOI `10.1037/0735-7028.35.3.275` 未独立核实，待核实**）。
  来源（检索摘要）：<https://doi.org/10.1037/0735-7028.35.3.275> `[一手研究]`（仅摘要） 置信度：中
- Cuijpers 1997 元分析原文：「bibliotherapy 通常采用认知行为取向……**新的只是呈现形式**……治疗师接触只是支持性或促进性的，不形成传统治疗关系」。
  来源：<https://doi.org/10.1016/s0005-7916(97)00005-0>（PMID 9194011） `[一手研究]` 置信度：高
- **对 Glow 的含义**：本产品不是治疗工具，任何「疗效/改善抑郁」类表述都是越界。`[推断]` 置信度：高

**A2. 读小说本身不会即时改善情绪；收益来自回忆、讨论与认知巩固。**
- 「五项评估回忆、阅读与讨论小说对心理健康与情绪影响的研究」（*PLoS ONE* 2022，PMID 35395034）：
  - 研究 2（指定小说 vs 8 篇中性维基条目，N=139）：**所有结局均无显著差异**；
  - 研究 3（自选 67 篇短篇、最长 2 万词 vs 中性条目，N=151）：TMD **t = −0.382, p = .703**；ERA **t = −1.04, p = .301**，均不显著；
  - 只有「回忆」（研究 1，无对照）与「讨论」（研究 4/5，Reddit 228,600 条 + Twitter 233,360 条，观察性）出现正向结果；作者明确**拒绝「文化药房」式的单纯暴露论**。
  来源：<https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0266323> `[一手研究]` 置信度：高
- **对 Glow 的含义**：「重逢明信片」「页边回响」「合上书」「久别重逢」这些**回忆/重读/书写**动作，是机制上最可能有效的部分；「打开就能被治愈」是伪命题，不应写进文案或首屏。`[推断]` 置信度：高

**A3. 「读文学提升共情」是效应很小且有复制争议的结论。**
- Kidd & Castano 2013（*Science*，5 项实验）报告文学小说即时提升 Reading-the-Mind-in-the-Eyes 表现。
  来源：<https://doi.org/10.1126/science.1239918>（PMID 24091705；Europe PMC 记录显示该文另有 1 篇 Comment：*JPSP* 2017, 10.1037/pspa0000079，本轮未读） `[一手研究]`
- Panero 等 2016（*JPSP*）由 3 个独立研究组、**792 人**复制：**文学小说相对通俗小说/非虚构/不阅读均无优势**；作者结论是「最可能的联系是 ToM 强的人更爱读小说，或长期阅读逐渐强化 ToM，言语能力等变量也可能起作用」。
  来源：<https://doi.org/10.1037/pspa0000064>（PMID 27656860；另有更正 <https://doi.org/10.1037/pspa0000067>） `[一手研究]`
- Dodell-Feder & Tamir 2018 元分析（*J Exp Psychol Gen*）：14 项研究 53 个效应量，**g = .15–.16**，稳健但很小。
  来源：<https://doi.org/10.1037/xge0000395>（PMID 29481102） `[一手研究]`
- 置信度：高。**不要写「提升共情」。**

**A4. 阅读量与心理健康相关，但「每天 20 分钟」不是治疗剂量。**
- 「Early-initiated childhood reading for pleasure」（*Psychological Medicine* 2024，PMID 37376848）：美国大队列中，童年早期开始并持续为乐趣阅读与更好的认知表现、更少心理健康问题及脑结构差异相关；**约 12 小时/周为认知最优**；含孟德尔随机化的部分因果证据。
  来源：<https://doi.org/10.1017/s0033291723001381> `[一手研究]` 置信度：中（相关为主，MR 为部分因果）
- 「Get into Reading」共享阅读干预（*Medical Humanities* 2012，PMID 22345586）：12 个月干预提示抑郁症状下降，但**样本小且无对照**。
  来源：<https://doi.org/10.1136/medhum-2011-010083> `[一手研究]` 置信度：低

**A5. 载体与阅读方式会改变效果——纸质与听读优于电子文本与视频（低置信度，但方向可用）。**
- 「四种阅读方式对大学生心理健康与生活质量的影响」（*PLoS ONE* 2024，PMID 39196887）：上海 4 所高校筛查（发放 2915 份，有效 2860 份），8 周、每周一章《骆驼祥子》；**纸质文本与听读**在焦虑（SAS）、抑郁（SDS）与睡眠（PSQI）上组内下降最明显，**电子文本与视频最弱**；四组组间均显著优于对照。
  来源：<https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0308475> `[一手研究]` 置信度：**低—中**
  局限（必须随结论一起引用）：表格以图片呈现，**未取得均值、标准差、效应量与各组样本量**；正文内部自相矛盾（结果段称听读显著降低焦虑，讨论段一处称听读「未改善」焦虑）；作者自陈样本与设计细节不足。
- **对 Glow 的含义**：这为「睡前默认走听书」提供了弱但方向一致的支持，但**不足以宣称疗效**。`[推断]` 置信度：中

**A6. 慢读与深度阅读：可引用的机制与运动史。**
- Clinton-Lisell 2021 元分析（*Journal of Research in Reading*）：多任务显著降低阅读理解、延长阅读时间。
  来源：<https://doi.org/10.1111/1467-9817.12372> `[一手研究]` 置信度：高（仅取到检索摘要）
- Hakemulder & Mangen 2024（*Reading Research Quarterly*）：屏幕劣势在**信息类文本**成立，**叙事类不成立**；Shallowing Hypothesis 解释；阅读习惯与偏好与「体验到意义感」相关。
  来源：<https://doi.org/10.1002/rrq.527> `[一手研究]`（全文 403 未抓取，仅摘要） 置信度：中
- Niedermeyer 2017（*Asian EFL Journal*，ERIC 全文）：慢读运动的思想史与「速度—效率代价」论证。
  来源：<https://files.eric.ed.gov/fulltext/EJ1145520.pdf> `[一手研究]` 置信度：中
- **对 Glow 的含义**：单任务、不打断、允许停顿，是有证据的干预点；「慢」不是风格而是认知条件。`[推断]` 置信度：高

**A7. 自然/窗景：真实自然有证据，屏幕里的自然证据混杂。**
- Bratman 等 2015（*PNAS*）：健康被试 **90 分钟自然步行**降低自陈反刍与 sgPFC 神经活动，城市步行无此效应。
  来源：<https://doi.org/10.1073/pnas.1510459112>（PMID 26124129） `[一手研究]` 置信度：高（但外推到屏幕图像不成立）
- 虚拟自然：「Restorative effects of virtual nature settings」（*Cyberpsychol Behav Soc Netw* 2010，PMID 20950174）10 分钟虚拟森林提升正性情绪、降低压力；「Brief virtual nature exposure and acute stress」（*J Environ Psychol* 2026，PMID 42657391）报告**对压力反应、恢复、评价与反刍的即时效应不显著**，小到中等效应无法排除。
  来源：<https://doi.org/10.1016/j.jenvp.2026.103181> `[一手研究]` 置信度：中
- **对 Glow 的含义**：雨窗、点云舞台按「氛围与陪伴」定位，**不宣称减压或注意力恢复**。`[推断]` 置信度：高

### B. 情绪化设计 / 平静技术 / 数字极简的可操作原则

**B1. Calm Technology 八原则（一手文本，可直接当验收清单）。**
Amber Case（基于 Weiser & Seely Brown 1995 PARC 论文）整理的八条：①需要尽可能少的注意力；②应当告知并创造平静；③利用外周（可在注意力外周与中心之间来回）；④放大技术与人性中最好的一面（**「机器不该像人」**、人不该像机器）；⑤可以沟通但不必开口；⑥**失败时仍可工作**；⑦**技术的恰当数量是解决问题所需的最小值**；⑧尊重社会规范、缓慢引入、借助熟悉行为。
来源：<https://calmtech.com/>（原则正文）；原始论文 <https://calmtech.com/papers/designing-calm-technology> `[官方文档]` 置信度：高（原则文本）／中（有效性——原则本身无对照实验）

**B2. 数字极简主义的可操作内核（作者一手表述）。**
Cal Newport 官方写作页对 *Digital Minimalism*（2019）的定位：「在高科技世界里活得好，关键是用少得多的技术」；其技术与社会三部曲为 *Deep Work*（2016）→ *Digital Minimalism*（2019）→ *A World Without Email*（2021），2024 年 *Slow Productivity* 提出「做更少的事、按自然节奏工作、痴迷于质量」。
来源：<https://calnewport.com/writing/> `[官方文档]` 置信度：高（表述）／中（可操作化——本轮未取得「30 天数字断舍离」的官方细则页，**待核实**）

**B3. Center for Humane Technology 已转向 AI 议题，不再是「平静设计」的规范来源。**
其官网自述为「独立、技术扎实的非营利组织」，工作重心是 AI 生态的公众教育、决策者简报与跨部门协调。
来源：<https://www.humanetech.com/> `[官方文档]` 置信度：高
**对 Glow 的含义**：不要把 CHT 当作「humane tech 设计原则」的引用源；可引用的规范文本仍是 calmtech.com 八原则 + WCAG 2.2 + EN 301 549。`[推断]` 置信度：高

**B4. Don Norman《Emotional Design》的三层（本能/行为/反思）在本项目中的落点。**
本轮未取得可核验的一手引用页（出版方页面 404/未检索到），**待核实**。可安全使用的是间接表述：本能层 = 纸墨光感（已有对比度令牌）；行为层 = 低摩擦开始与不打断；反思层 = 回响、票根、重逢。`[推断]` 置信度：中（框架本身为通识，但本轮无一手来源）

### C. 不焦虑的留存与习惯设计

**C1. 习惯没有「魔法天数」。**
Buyalskaya 等 2023（*PNAS*）：用机器学习分析 1200 万条健身出勤与 4000 万条医院洗手记录；**与「多少天养成习惯」的流行说法相反，去健身房的习惯通常需要数月，医院洗手只需数周**；可预测性高的人对促进行为的干预更不敏感（与「习惯形成导致对奖励贬值不敏感」的实验一致）。
来源：<https://doi.org/10.1073/pnas.2216115120>（PMID 37068252；含勘误 <https://doi.org/10.1073/pnas.2312763120>） `[一手研究]` 置信度：高

**C2. 线索绑「既有惯例」与绑「固定时间」同样有效，重复执行才是关键。**
Keller 等 2021（含 Lally，*Br J Health Psychol*）：N=192，84 天每日问卷；**成功形成习惯者达到自动性峰值的中位数 59 天**；基于日常惯例的线索与基于时间的线索在自动性与计划执行上**无组间差异**；重复执行计划是自动性的关键预测因子。
来源：<https://doi.org/10.1111/bjhp.12504>（PMID 33405284） `[一手研究]` 置信度：高
**对 Glow 的含义**：温和提醒应绑在用户自己的惯例上（「刷完牙之后」「关灯前」），而不是系统默认的 22:00。`[推断]` 置信度：中高

**C3. 游戏化的证据是两面，而不是单边否定。**
- Sardi 等 2017（*J Biomed Inform*，46 项 e-Health 研究）：现有应用多靠**外在奖励带来短期参与**，实证有限，呼吁基于理论的设计。来源：<https://doi.org/10.1016/j.jbi.2017.05.011>（PMID 28536062）
- Johnson 等 2014（*Postgrad Med J*）：排行榜是**最强的参与动机**；非每日参与与更高流失相关。来源：<https://doi.org/10.1136/postgradmedj-2013-132486>（PMID 25352673）
- Looyestyn 等 2017（*PLoS ONE*，15 项实验、10,499 人）：游戏化对参与度多为中到大效应，12 项显著。来源：<https://doi.org/10.1371/journal.pone.0173403>（PMID 28362821）
- 置信度：中。**结论**：不做排行榜/连续天数是**价值选择 + 差异化**，不是「因为游戏化无效」；同时应保留**可选、可隐藏、无惩罚**的进度可见性，避免把用户推给竞品。

**C4. 「反打卡提升留存」目前没有直接研究证据。**
本轮在 Europe PMC 以 `streak` + `app` 检索，命中全部为生物医学含义（动脉粥样硬化脂肪条纹、胚胎原条、视网膜 visual streak），**无一项研究 App 连续天数机制**。这是缺口，不是结论。
来源（检索式，可复现）：<https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=%28ABSTRACT%3A%22streak%22%20AND%20ABSTRACT%3A%22app%22%29%20OR%20%28TITLE%3A%22streak%22%29&format=json&resultType=core&pageSize=15&sort=CITED%20desc> `[官方文档]`（数据库检索） 置信度：高（对「查不到」这一事实）

**C5. 通知与角标是可测量的注意力税。**
- 「Call Me Maybe: Effects of Notification Modality on Visual Sustained Attention」（*Multisensory Research* 2025，PMID 40432618）：通知损害 SART 表现，**视觉弹窗比听觉通知产生更多错误**。来源：<https://doi.org/10.1163/22134808-bja10147>
- 「The hidden cost of a smartphone」（*PLoS ONE* 2022，PMID 36395335）：通知声减慢 Navon 字母任务反应并改变认知控制相关 ERP。来源：<https://doi.org/10.1371/journal.pone.0277220>
- 「Driven by notifications — 角标实验」（*PLoS ONE* 2022，PMID 35771855，>1000 名用户）：角标**显著增加** App 点击。来源：<https://doi.org/10.1371/journal.pone.0270888>
- 置信度：中高。**对 Glow 的含义**：阅读中零通知、零角标、零弹窗；若必须有提醒，只能是听觉/触觉且在阅读结束后。

**C6. 产品对照（官方站点可核实）：Forest 用损失厌恶与社交比较，潮汐未在首页使用这类语言。**
- Forest 官网：明确「Lose focus, and you lose the tree」「The only way out is to give up — and let the tree die」；功能表列出 **Focus Analytics / streaks / Earn coins from focus / Friends & Leaderboard / Focus Challenge**；已种 2,102,946 棵真树（与 Trees for the Future 合作）。
  来源：<https://www.forestapp.cc/> `[官方文档]` 置信度：高
- 潮汐官网：定位「睡眠 · 专注 · 冥想 · 呼吸」「和大自然一起，平静身心」，模块为助眠声音/轻唤醒闹钟、冥想课程、专注计时器（自然声音 + 番茄工作法）、自然声音、每日灵感格言；**首页未见连续天数、排行榜、货币或损失惩罚表述**（未见 ≠ 不存在，仅为首页文案证据）。
  来源：<https://tide.fm/> `[官方文档]` 置信度：中
- **对 Glow 的含义**：反游戏化在同类里是可辨识的差异点；Forest 证明「惩罚式专注」在商业上可行，因此 Glow 的克制必须靠**质感与回访质量**而不是道德优越感来赢。`[推断]` 置信度：中

### D. 手账/写作、呼吸与睡前场景

**D1. 表达性写作：效果真实但小；调节变量可直接工程化。**
Frattaroli 2006 元分析（*Psychological Bulletin*，**146 项随机研究**）：
- 总体平均 **r = .075（d = .151）**；心理健康 r = .056；自陈健康 r = .072；主观影响 r = .159；剔除低质量研究后为 .064 / .039 / .056 / .163，仍显著。
- **显著调节变量**：≥3 次书写（总体 r .082 vs <3 次 .040）；单次 ≥15 分钟（总体 r .080 vs <15 分钟 −.007；自陈健康 r .078 vs −.132）；事件越近越好（距事件月数 r = .283, p = .013）；给出**具体问题或例子**（心理健康 r = .257, p = .0035）；**不上交作品**（心理健康：不上交 r = .178 vs 上交 r = .050，p = .075 边缘）；随访 <1 个月效应更大（总体 r .111 vs .064）；高压力被试获益更多（r = .102）、悲观者获益更多（心理健康 r = .340）。
- **不显著**：手写 vs 打字 vs 口述、每日 vs 每周、话题正负、年龄/族裔/教育、预先警告。
- 原文引用 King (2002)：「关于写作的益处有两个强结论：第一，表达性写作有健康益处；第二，没人真正知道为什么。」
- 来源：<https://bpb-us-e2.wpmucdn.com/faculty.sites.uci.edu/dist/c/602/files/2019/08/Frattaroli-psych-bulletin-2006.pdf>（DOI <https://doi.org/10.1037/0033-2909.132.6.823>） `[一手研究]` 置信度：高

**D2. 表达性写作的伤害与零效应证据（决定伦理边界）。**
- Frattaroli 综述内：Gidron 等 2002——**PTSD 治疗中的男性小样本，写后因病就医增加**；Kovac & Range 2002——**自杀倾向者零效应**；Stroebe 等 2002——丧偶社区成员零效应；哮喘结果复制失败（Harris 等 2005）。
- 线上版本：
  - 疫情期间 RCT（*Frontiers in Psychology* 2020，PMID 33240180）：5 次线上表达性写作**升高压力**、结果更不利，作者提醒「在疫情期可能有害」。来源：<https://doi.org/10.3389/fpsyg.2020.587282>
  - 飓风 Harvey 研究（*Psychological Medicine* 2022，PMID 33706830）：围产期女性，线上表达性写作**未降低 PTSD 或情感症状，且可能加重部分参与者症状**。来源：<https://doi.org/10.1017/S003329172100074X>
  - 开放/隐蔽实施 RCT（*PLoS ONE* 2017，PMID 29176768）：**隐蔽实施降低长期获益**。来源：<https://doi.org/10.1371/journal.pone.0187400>
  - 退伍军人线上 RCT（*J Trauma Stress* 2015，PMID 26467326，1292 人）：小幅改善多项指标但**生活满意度无改善**。来源：<https://doi.org/10.1002/jts.22047>
- 置信度：高。**对 Glow 的含义**：不得引导用户「写下创伤」；不得对内容做评估/解读/回应式安慰；默认私密、不上传、不入任何「作品集」；必须可随时停止；明示这不是治疗。

**D3. 呼吸：6 次/分证据强于 4-7-8；所有条件都不改变情绪与血压。**
- Marchant 等 2025（*Applied Psychophysiology and Biofeedback*，PMID 39864026）：**84 名大学生**（60% 女性），3 导联心电 + 潮气末 CO2 + SPANE；四种条件：方箱、4-7-8、6 bpm（4:6）、6 bpm（5:5）。结果：**6 bpm 提升 HRV 优于方箱与 4-7-8（小到中等效应）；所有条件对血压与情绪均无有意义改变；6 bpm 出现轻度过度换气**。
  来源：<https://doi.org/10.1007/s10484-025-09688-z>（预注册 <https://osf.io/vyt5c/overview>） `[一手研究]` 置信度：中高（单次、窄样本、仪器缺失数据；作者自陈局限）
- Laborde 等 2022 元分析（*Neurosci Biobehav Rev*，PMID 35623448）：1842 摘要 → **223 项研究**（172 练习中 / 16 练后即刻 / 49 多周干预）；自愿慢呼吸在三个时点均提升迷走介导 HRV；可作为低成本、低技术、副作用少的预防与辅助手段。
  来源：<https://doi.org/10.1016/j.neubiorev.2022.104711> `[一手研究]` 置信度：高
- Zaccaro 等 2018 系统综述（*Front Hum Neurosci*，PMC6137615）：2461 摘要 → 15 项；慢呼吸通常定义为 **<10 次/分**；**5.5–6 次/分**的证据最集中（5.5 b/min 相对 10 b/min 激活更多皮层与皮层下区域；6 b/min 提升 SDNN/LF 且与「最舒适」相关）。
  来源：<https://pmc.ncbi.nlm.nih.gov/articles/PMC6137615/> `[一手研究]` 置信度：中高
- Vierra 等 2022（*Physiol Rep*，PMID 35822447）：43 名 19–25 岁健康被试，睡眠剥夺 + 4-7-8 呼吸对 HRV、血压、血糖与内皮功能的急性效应。来源：<https://doi.org/10.14814/phy2.15389> `[一手研究]` 置信度：中
- **对 Glow 的含义**：呼吸室默认 6 次/分；**不得**宣称降压、稳定情绪或治疗焦虑；需有「如有头晕请停止」的出口（6 bpm 有轻度过度换气证据）。`[推断]` 置信度：高

**D4. 睡前屏幕：危害有 RCT 支持，暖光滤镜无效。**
- Chang 等 2015（*PNAS*，PMID 25535358）：LED 电子书对照纸质书，睡前阅读后**入睡更慢、晚间困倦减少、褪黑素分泌减少、昼夜时钟延迟、次日早晨警觉下降**；文中引述美国代表性调查（1508 名成人）中 **90% 在睡前 1 小时内使用电子设备**。
  来源：<https://doi.org/10.1073/pnas.1418490112>（全文 <https://pmc.ncbi.nlm.nih.gov/articles/PMC4313820/>） `[一手研究]` 置信度：高（该文在 PNAS 有三篇 Comment，见「矛盾与缺口」）
- CDC 睡眠卫生建议：**睡前至少 30 分钟关闭电子设备**；固定作息、安静凉爽的卧室、避免睡前大餐与酒精、下午后避免咖啡因。
  来源：<https://www.cdc.gov/sleep/about/index.html>（页面标注 2024-05-15） `[官方文档]` 置信度：高
- Rabiei 等 2024（*Electromagn Biol Med*，PMID 38461462）：问卷 + PSQI；蓝光滤镜 App 使用与睡眠质量**无显著关联（ANOVA p = 0.925）**；仅在 31–40 岁组观察到与习惯性睡眠效率的关联；作者称滤镜 App 的影响「仍不清楚且有争议」。
  来源：<https://doi.org/10.1080/15368378.2024.2327432> `[一手研究]` 置信度：中（观察性、自我报告）
- **对 Glow 的含义**：暖光滤镜是**体感与尊重**的设计，不是睡眠干预；睡前场景的默认收束必须是「把屏幕关掉」而不是「多看一会儿」。`[推断]` 置信度：高

### E. 目标用户与场景（证据基础与边界）

**E1. 可核实的求助人群画像（可作为目标用户的间接证据）。**
新华社探访北京 12356 热线：来电者以 **19–30 岁与 31–45 岁**为主；来电原因包括家庭关系紧张、情感问题、职业发展、孩子教育；情绪问题以焦虑、恐惧、紧张与抑郁情绪占比高；上海热线求助人群以 **18–45 岁**为主。
来源：<https://www.news.cn/politics/20250107/cd7d265f2b4e46409e5b3b290e6840b4/c.html> `[官方文档]`（权威媒体实地报道） 置信度：高（对「谁在求助」）／中（外推到「谁会用治愈系阅读软件」）

**E2. 权威机构给出的「何时该求助」阈值（可直接用作帮助卡文案依据）。**
北京安定医院临床心理中心主任沙莎：焦虑持续**一个月以上**要重视；抑郁情绪低落、觉得生活没意思，**每天出现并持续两周以上**要考虑是否为病态抑郁；再加上是否**影响正常学习生活**的严重程度标准。
来源：同上新华网报道 `[官方文档]` 置信度：高（该表述为临床专家口述，非诊疗指南）

**E3. 安定医院给出的自助呼吸法（可作呼吸室的中文依据）。**
同一报道：「最简便的就是腹式呼吸……吸气鼓肚子……**憋气屏住气 4—5 秒钟**之后再充分地吐气……反复 10—20 次」；极度惊恐时用「蝴蝶拍」（双手交叉放肩胛外侧交替拍打，10–12 次一组）；另有渐进式肌肉放松（13 个部位）。
来源：同上 `[官方文档]` 置信度：高
**注意**：这与 4-7-8 的 4/7/8 比例不同，且是**临床情境下的应对技术**，不是产品功能依据；可作为「屏气 4–5 秒 + 反复 10–20 次」的本土化参考，但不得包装成治疗。`[推断]` 置信度：中

**E4. 场景与「理想 3 分钟旅程」——设计判断，非研究结论。**
本轮**未做任何用户访谈或评论抓取**（无一手用户研究）。以下旅程为基于 A–D 证据的设计推论，标注 `[推断]`，须由 5–8 位目标读者任务测试验证（与 `README.md` 末尾建议一致）。

| 场景 | 情绪诉求（推断） | 理想 3 分钟旅程 | 依据 |
|---|---|---|---|
| 睡前 20 分钟 | 不想再被信息推着走，想安静下来 | 0–10s 打开即回到上次那句话（无问候、无统计）；10–120s 读 1–2 段，边缘工具不出现；120–180s 静读计时到点 → 声景渐弱 + 屏幕暖光渐暗 → **提示「把屏幕放下」并提供纯听续播** | D4（CDC 30 分钟、Chang 2015）、A5（听读不劣于纸感）、C5（零通知） |
| 通勤 | 时间碎、怕被打断 | 0–5s 书房续读切片直接可读；5–60s 单手/键盘翻页；60–180s 划一句 → 墨条 140ms 内出现 → 页边色标，不弹窗不 Toast | C5、A6（单任务）、DESIGN §4.1 |
| 焦虑时 | 想要「被接住」而不是被分析 | 0–10s `Ctrl+K` 搜「呼吸」→ 呼吸室；10–120s 6 次/分节拍（文字节拍可减动）；120–180s 结束时**不追问原因、不打分**，只留一句「需要时可以打 12356」的可关闭帮助入口 | D3（6 bpm）、D2（不引导写创伤）、F3（危机资源） |
| 雨夜 | 想要陪伴感与氛围 | 0–10s 左下角电台键一键进电台（不自动外放）；10–120s 雨窗 + 轻动效；120–180s 睡眠定时 → 结束前 2–5 分钟渐弱并停在静态封面 | A7（虚拟自然证据混杂）、03 报告 |
| 周末慢读 | 想要可回望的私人经验 | 0–10s 续读卡显示**本章开头真实原文**；10–120s 读并划线；120–180s 合上书/重逢明信片：只有书名、你选的那句、日期 | A2（回忆/讨论才是机制）、D1（不上交、私密、≥15 分钟） |

### F. 风险与伦理

**F1. AI 心理健康聊天机器人的安全机制普遍不足。**
- 「Safety Mechanisms and Risk Mitigation in Generative AI Mental Health Chatbots: A Systematic Scoping Review」（*Healthcare* 2026，PMID 42194487）：21 项研究；**人为监督与不良事件监测有限、危机协议不成熟、失败案例包括漏判自杀意念与给出错误临床信息**。来源：<https://doi.org/10.3390/healthcare14101395>
- 「Public Health Risk Management, Policy, and Ethical Imperatives in the Use of AI Tools for Mental Health Therapy」（*Healthcare* 2025，PMID 41228088）：LLM 在治疗角色中出现**污名化**，并对自杀、精神病、妄想、自伤、性侵类提问给出不当回应；建议隐私保护、专业标准、透明度与临床监督，而非自主替代。来源：<https://doi.org/10.3390/healthcare13212721>
- 「Expert and Interdisciplinary Analysis of AI-Driven Chatbots for Mental Health Support」（*JMIR* 2025，PMID 40279575）：专业人员认为回复**可能有害、泛化，并可能助长依赖或操纵**；两个聊天机器人信任度中低。来源：<https://doi.org/10.2196/67114>
- 「Debate: Conversational AI and young people's mental health」（*Child Adolesc Ment Health* 2026，PMID 42389998）：未经检验的对话代理可能**强化依赖、风险与有害信念**；主张有界、经过实证检验、并把青少年**连接到**循证照护而非替代治疗。来源：<https://doi.org/10.1111/camh.70105>
- 「Current themes of AI in mental health: Actionable evidence and guardrails」（*J Mood Anxiety Disord* 2026，PMID 42211738）：结构化聊天机器人有小幅症状收益，但**不具备自主治疗能力**；风险包括有害背书、青少年风险评估薄弱、危机处理不一致、**焦虑/OCD 的反复保证循环**。来源：<https://doi.org/10.1016/j.xjmad.2026.100181>
- 置信度：高。**对 Glow 的含义**：AI 不得扮演咨询师、不得诊断、不得对危机信号做「安抚式回应」。

**F2. 有效但有界的对照证据（避免只讲风险）。**
- 「Randomized Trial of a Generative AI Chatbot for Mental Health Treatment」（*NEJM AI* 2025，PMID 42932588）：210 名成人，Therabot 相对等待名单降低抑郁、焦虑与进食障碍风险症状，使用度高；作者要求更大样本确认。来源：<https://doi.org/10.1056/aioa2400802>
- 「Generative AI Mental Health Chatbots as Therapeutic Tools: Systematic Review and Meta-Analysis」（*JMIR* 2025，PMID 41401240）：14 项 RCT，负性症状平均小幅下降，证据有限、偏倚风险中等、伦理风险仍重要。来源：<https://doi.org/10.2196/78238>
- 置信度：中。**结论**：即使有效，也是在**结构化、有界、有监督**的形态下；Glow 的阅读共读不属此类。

**F3. 危机资源（可核实）。**
- 中国大陆 **12356** 全国统一心理援助热线：由国家卫生健康委协调工业和信息化部设置，提供心理咨询、心理疏导、心理危机干预；**2025 年 5 月 1 日起全国统一使用，31 个省份均已开通**，全国共设热线 500 余条、坐席 1000 余个、咨询员近 8000 名；上海热线已与公安建立联动并成功处置危机来电。新华社同时强调热线是「创可贴」而非「万能药」，且存在接通率不足的现实问题。
  来源：<https://news.cctv.com/2025/05/08/ARTINOrh2yYlMeGquuveEn0w250508.shtml>（新华社 2025-05-08）、<https://www.news.cn/politics/20250107/cd7d265f2b4e46409e5b3b290e6840b4/c.html>（新华网 2025-01-07） `[官方文档]` 置信度：高
  另有国家卫生健康委政策文件页（**本轮抓取失败，仅见于搜索结果标题与日期**）：<https://www.gov.cn/zhengce/zhengceku/202412/content_6994470.htm> `待核实`
- 国际：**Find A Helpline**（IASP 与 LifeLine International 合作，175+ 国家，免费、匿名、保密）。来源：<https://findahelpline.com/> `[官方文档]` 置信度：高
- 美国 988 Lifeline 官网存在但为动态页面，本轮未取到正文 `待核实`：<https://988lifeline.org/>

**F4. 「伪治愈」的四个具体形态（本轮归纳）。**
1. 预写安慰话术（见 G3，`echo.rs`）：无来源的第一人称共情句，本质是模板。
2. 单字硬配古诗：把「月」「海」「书」当作情绪标签命中。
3. 把「读完」当作疗效：与 A2 证据直接冲突。
4. 把数字当安慰剂：PSQI/情绪光谱/月度分钟数一旦常驻首屏即变成绩效。
`[推断]` 置信度：高（形态归纳），中（对用户感受的判断）

---

## 可直接落地的规格建议

### S1. 文案与宣称负面清单（可直接进 DESIGN.md 验收）

禁止出现（任何语言、任何页面、任何 PNG/导出）：
- 疗效词：治疗、缓解抑郁、缓解焦虑、降低压力、改善睡眠、提高共情、情绪管理、疗愈、治愈。
- 剂量词：每天 20 分钟、连续 N 天、21 天养成。
- 评估词：情绪评分、心理状态、压力指数、你的心情是。
- 拟人词：我在听、我会陪着你、我想你（对 AI 与电台主播一律禁止）。
允许出现：安静、陪伴、放松、放慢、回到这一页、你自己选的那一句。

### S2. 呼吸室参数表（替换现有 4-7-8 默认）

| 参数 | 默认（6 次/分） | 可选 A | 可选 B | 说明 |
|---|---|---|---|---|
| 吸气 | 4.0 s | 5.0 s | 4.0 s | 可选 B = 现有 4-7-8 保留 |
| 屏气 | 0 s | 0 s | 7.0 s | 默认不屏气，降低过度换气风险 |
| 呼气 | 6.0 s | 5.0 s | 8.0 s | |
| 周期 | 10.0 s | 10.0 s | 19.0 s | |
| 频率 | 6 次/分 | 6 次/分 | 3.2 次/分 | |
| 单次时长 | 60 s（6 个周期） | 60 s | 60 s | 保持现有 60 秒即止 |
| 结束文案 | 「呼吸放慢了。要不要把屏幕放下？」 | 同 | 同 | 不追问原因、不打分 |

代码片段（Rust，替换现有 `prism::breathing_phase_for` 的相位表；接口名与文件路径**待核实**，本轮未读到该实现）：

```rust
/// 呼吸节拍表。`inhale_hold_exhale` 以毫秒计，单周期 = 三者之和。
/// 默认 6 次/分（4:6），依据 Marchant 等 2025（PMID 39864026）与
/// Zaccaro 等 2018（PMC6137615）；4-7-8 保留为可选项并标注证据较弱。
pub struct BreathPattern {
    pub id: &'static str,
    pub label_zh: &'static str,
    pub label_en: &'static str,
    pub inhale_ms: u32,
    pub hold_ms: u32,
    pub exhale_ms: u32,
    pub evidence_note_zh: &'static str,
    pub evidence_note_en: &'static str,
}

pub const BREATH_PATTERNS: &[BreathPattern] = &[
    BreathPattern {
        id: "six_bpm_4_6",
        label_zh: "放慢呼吸",
        label_en: "Slow breathing",
        inhale_ms: 4_000,
        hold_ms: 0,
        exhale_ms: 6_000,
        evidence_note_zh: "研究中最常被验证的频率（约每分钟 6 次）",
        evidence_note_en: "The most-studied rate in the research (about 6 breaths per minute)",
    },
    BreathPattern {
        id: "six_bpm_5_5",
        label_zh: "等长呼吸",
        label_en: "Even breathing",
        inhale_ms: 5_000,
        hold_ms: 0,
        exhale_ms: 5_000,
        evidence_note_zh: "约每分钟 6 次，吸呼等长",
        evidence_note_en: "About 6 breaths per minute, equal inhale and exhale",
    },
    BreathPattern {
        id: "four_seven_eight",
        label_zh: "4-7-8",
        label_en: "4-7-8",
        inhale_ms: 4_000,
        hold_ms: 7_000,
        exhale_ms: 8_000,
        evidence_note_zh: "流传很广，但对照研究中的效果弱于每分钟 6 次",
        evidence_note_en: "Widely circulated; in comparative studies it worked less well than 6 breaths per minute",
    },
];

/// 相位：`phase` ∈ {Inhale, Hold, Exhale}，`elapsed_in_phase_ms` 为该相位内已过毫秒。
/// 减动模式下只输出文字节拍，不驱动任何帧；退出即注销定时器（对齐 DESIGN §6.3 静止态 0 FPS）。
pub fn breathing_phase_for(pattern: &BreathPattern, t_ms: u64) -> (Phase, u32, u32) {
    let cycle = (pattern.inhale_ms + pattern.hold_ms + pattern.exhale_ms) as u64;
    let t = t_ms % cycle;
    if t < pattern.inhale_ms as u64 {
        (Phase::Inhale, t as u32, pattern.inhale_ms)
    } else if t < (pattern.inhale_ms + pattern.hold_ms) as u64 {
        (Phase::Hold, (t - pattern.inhale_ms as u64) as u32, pattern.hold_ms)
    } else {
        (Phase::Exhale,
         (t - (pattern.inhale_ms + pattern.hold_ms) as u64) as u32,
         pattern.exhale_ms)
    }
}
```

安全出口（必须）：呼吸室底部固定一行小字「如果头晕或不舒服，请停下来，正常呼吸。」（英文：*If you feel dizzy or unwell, stop and breathe normally.*）——依据 D3 中 6 bpm 的轻度过度换气发现。

### S3. 手账/回响写作规格（把 Frattaroli 的调节变量变成产品参数）

| 研究调节变量 | 效应（心理健康 r） | 产品落点 |
|---|---|---|
| 单次 ≥15 分钟 | 总体 r .080 vs −.007 | 不设时长目标，但**不打断**；编辑态不显示倒计时 |
| ≥3 次 | 总体 r .082 vs .040 | 不做次数统计；靠「续写草稿」自然累积 |
| 事件越近越好 | r = .283 | 不引导回忆童年；不提供「写一件很久以前的事」类提示 |
| 给出具体问题或例子 | r = .257 (p=.0035) | 空态给**可选**的轻提示（如「今天哪一句话让你停了一下？」），一次一个，可关闭；**禁止**创伤/负面引导语 |
| 不上交作品 | .178 vs .050 | 手账默认私密、默认不上传、默认不进任何统计；导出由用户主动触发 |
| 随访 <1 月效应更大 | 总体 .111 vs .064 | 允许「回看最近写的东西」，但不做月度回顾推送 |
| 手写 vs 打字无差异 | 不显著 | 不做「手写感」营销 |

### S4. 睡前场景参数表

| 阶段 | 时间 | 行为 | 依据 |
|---|---|---|---|
| 进入 | 0 s | 无问候、无统计；直接回到上次句子 | C5、DESIGN §1.2 |
| 阅读 | 0–20 min | 边缘工具不出现；零通知零角标 | C5 |
| 收束提示 | 计时结束 | 屏幕暖光渐暗 + 声景渐弱（末 60 s） | 既有 §8 第 18 项；D4 |
| 出口 | 结束 | 主按钮「把屏幕放下」→ 熄屏仅保留音频；次级「再读一段」 | D4（CDC 30 分钟）、A5（听读不劣） |
| 宣称 | 全程 | **不出现**「改善睡眠」「助眠」；暖光只描述为「让屏幕不那么亮」 | D4（滤镜 p=0.925） |

### S5. 提醒与留存规格

| 项 | 规格 | 依据 |
|---|---|---|
| 默认提醒 | **关闭** | C5 |
| 提醒形式 | 仅系统通知栏，**无角标、无弹窗、无声音**；阅读中永不触发 | C5（视觉弹窗错误多于听觉；角标显著增加点击） |
| 提醒锚点 | 用户自选「绑在一件每天都会做的事之后」（如「刷完牙之后」），不默认固定钟点；可改时间 | C2（惯例线索与时间线索等效） |
| 连续天数 | **不实现**；月历只做私密回顾，无断签惩罚、无补签、无徽章 | C1、C3（价值选择）、README §2.2 |
| 排行榜 / 好友 | **不实现** | C3、C6 |
| 进度可见性 | 可选、可隐藏、无惩罚；默认不显示 | C3（保留部分游戏化的参与收益） |
| 措辞 | 「回到这一页」而非「你已经 N 天没读了」 | C1（无魔法天数） |

### S6. 危机与边界文案（可直接入 i18n）

简体中文（`zh-CN`），放入手账 → 更多 → 「需要帮助」与呼吸室结束页，**不进主路径、不自动弹出**：

```
标题：需要帮助的时候
正文：微光阅读不是心理治疗，也不能替代专业帮助。
如果焦虑持续一个月以上，或者低落、觉得没意思的状态每天出现、持续两周以上，并影响到你的学习或生活，请找专业的人聊一聊。
中国大陆：拨打 12356（全国统一心理援助热线）。
其他地区：findahelpline.com 可以按国家找到免费、匿名的热线。
[复制号码]  [知道了]
```

英文（`en-US`）：

```
Title: If you need support
Body: Glow Reading is not therapy and cannot replace professional care.
If anxiety lasts more than a month, or low mood has been there every day for two weeks and is affecting your work or study, please talk to a professional.
China mainland: call 12356 (national mental health support line).
Elsewhere: findahelpline.com lists free, anonymous helplines by country.
[Copy number]  [Close]
```

AI 共读固定页脚（每条 AI 回复下）：`AI 整理，可能出错；点引用可回原文。微光不是心理治疗。`

### S7. 场景 × 3 分钟旅程表

见 §E4 表格；实现时把「0–10s / 10–120s / 120–180s」三段做成可埋点的漏斗，用于后续用户测试。

---

## 与现有实现的差距

对照 `docs/research/README.md`（2026-12-17）、`DESIGN.md` v2.3（2026-12-13）、`docs/UI_TRIAGE_CONTRACT.md` 与 `crates/core/src/echo.rs`（本轮唯一实读的源码文件）。

### 已经做对、应保持的

| 现有设计 | 本轮证据支持 |
|---|---|
| 反 AI-slop 清单：禁打卡/排行/编号票根/彩带/每步 Toast（README §2.2） | C1、C3、C5、C6 |
| 「合上书」无成功弹窗、无编号、无庆祝动效（DESIGN §4.3） | A2（反思性动作才有意义）、C3 |
| 久别重逢以 **>72 小时**时间间隔触发，而非进度百分比（DESIGN §3.2） | A2（回忆/重读是机制）、C2（时间线索与惯例线索等效） |
| 选文墨条 140ms / 显影 180ms、零 Toast（DESIGN §4.1） | C5（打断有可测量代价） |
| 手账默认私密、锁先于渲染与查询（DESIGN §5） | D1（不上交作品 r=.178 vs .050）、F1 |
| 呼吸室「减动只用文字节拍、退出停帧」（DESIGN §3.3、§6.3） | 平静技术原则 ①③、C5 |
| `echo.rs` 已实现 `is_bundled_demo_quote` / `is_known_demo_template_reply` / `real_journal_reply` / `real_journal_quotes`，并在 `journal_fts_projection` 中剔除 demo 语料与票根编号 | F4（伪治愈形态 1、2） |

### 差距（按优先级）

**G1（P0，文案/合规）· 呼吸室参数与宣称与证据不符。**
`DESIGN.md` §8 第 23 项与 `UI_TRIAGE_CONTRACT.md` 第 23 行规定「4-7-8 呼吸室：吸 4 秒、停 7 秒、呼 8 秒，循环至 60 秒」。按 D3（Marchant 2025 头对头研究），6 次/分在 HRV 上优于 4-7-8，且所有条件对情绪与血压均无有意义改变。**建议**：默认改 6 次/分（4:6），4-7-8 降为可选项并附证据说明；删除任何「稳定情绪/降低焦虑」类描述；新增头晕出口文案。
证据类型：`[一手研究]` vs `[官方文档]`；置信度：中高。

**G2（P0，伦理）· 缺少危机资源入口与「不是心理治疗」的常驻声明。**
现有 `DESIGN.md` 全文与 `UI_TRIAGE_CONTRACT.md` 34 项中**未见**任何危机热线、求助阈值或「本产品不是心理治疗」的规格。鉴于 D2（表达性写作在特定人群可加重症状）与 F1（AI 心理支持安全机制普遍不足、漏判自杀意念），这是发布前必须补的缺口。
**建议**：新增第 35 项能力「帮助与边界」：手账 → 更多 →「需要帮助」二级抽屉（内容见 S6），呼吸室结束页同入口；AI 共读页脚固定声明。
证据类型：`[官方文档]` + `[一手研究]`；置信度：高。

**G3（P1，文案）· 现有预写安慰话术与古诗语料仍在生成路径上。**
`crates/core/src/echo.rs::respond(text, mood)` 在 `mood` 命中 `MOODS`（`["孤独","疲惫","迷茫","失落","成长","希望"]`）时，仍会返回 `quotes.json` 中最多 3 条古诗与 7 条硬编码第一人称安慰句（`DEMO_TEMPLATE_REPLIES`），并置 `demo: true`。`UI_TRIAGE_CONTRACT.md` 已要求界面不展示，但**生成路径仍在**——任何新增入口（新抽屉、导出、移动端、诊断）都可能再次泄露。
**建议**：把 `respond` 的 mood 分支收敛为「只返回真实来源」或直接返回 `passage_echo`；若必须保留兼容，`demo: true` 必须在**写入前**即拦截，而不只是展示前过滤。
证据类型：`[一手源码]` + `[官方文档]`（契约）；置信度：高。

**G4（P1，伦理）· 固定 6 项心情标签构成准评估。**
`MOODS` 是一个封闭情绪分类法，配合「心情回顾 → 近期情绪光谱」可能被读成情绪评估。F4 形态 4 与 A2 都反对把阅读体验绩效化。
**建议**：心情只作为**读者自选的检索标签**，不做聚合光谱、不做月度情绪曲线、不与阅读时长并列展示；「情绪光谱」改名为「我标过的心情」并默认折叠。
证据类型：`[推断]`（基于 F4 与 D1）；置信度：中。

**G5（P1，睡前场景）· 缺少「以结束屏幕使用为目标」的出口。**
`DESIGN.md` §8 第 18 项只有「睡前 60 秒渐弱熄灯」。按 D4（CDC 建议睡前 30 分钟关闭电子设备；LED 电子书 RCT 显示入睡延迟、褪黑素减少、次日警觉下降；蓝光滤镜 App 与 PSQI 无关联 p=0.925），渐弱熄灯方向正确但**不够**：需要显式的「把屏幕放下」主按钮与熄屏仅留音频的续播路径，并删除一切「助眠/改善睡眠」表述。
证据类型：`[官方文档]` + `[一手研究]`；置信度：高。

**G6（P2，留存）· 提醒机制尚无规格，且没有证据支撑「反打卡提升留存」。**
`DESIGN.md` 与契约均未定义提醒。按 C2，提醒应绑在用户既有惯例而非固定钟点；按 C5，提醒必须无角标、无弹窗、无声音且阅读中不触发。同时 C4 显示「反打卡提升留存」无直接研究证据——应作为**待验证假设**进入用户测试，而不是写成既定结论。
证据类型：`[一手研究]` + 缺口；置信度：中。

**G7（P2，舞台/氛围）· 虚拟自然的疗效宣称需降级。**
`README.md` §2.2 把氛围视觉归入电台/呼吸室是合理的；但按 A7（真实自然 90 分钟步行有证据，短暂虚拟自然对压力反应/恢复的即时效应不显著），电台与窗景的文案与验收应明确为**氛围与陪伴**，不出现「减压」「恢复注意力」。
证据类型：`[一手研究]`；置信度：中。

**G8（P2，共读 AI）· 缺少「不做心理回应」的显式边界。**
`05-ai-reading-privacy.md` 已把 AI 约束在已读范围与引用可核对上，但没有针对**情绪/心理类提问**的行为规格。按 F1（治疗角色中的污名化与不当回应、依赖与操纵、焦虑/OCD 反复保证循环），需要明确：用户在手账或共读中表达自伤/绝望/持续失眠等内容时，AI **不生成安慰性回复**，只返回边界说明与帮助入口。
证据类型：`[一手研究]`；置信度：高。

---

## 矛盾与缺口

### 矛盾（保留，不强行调和）

1. **共情效应**：Kidd & Castano 2013（5 项实验，正向）vs Panero 等 2016（792 人复制失败）vs Dodell-Feder & Tamir 2018 元分析（g = .15–.16，小但稳健）。三者并存，最稳妥的表述是「效应存在但很小，且机制未明」。
2. **屏幕 vs 纸质**：Chang 2015（LED 电子书睡前有害）vs Hakemulder & Mangen 2024（屏幕劣势在信息类文本成立、叙事类不成立）vs PLoS ONE 2024（电子文本在焦虑/睡眠上弱于纸质与听读）。差异可能来自**时段**（睡前 vs 白天）、**文本类型**（信息 vs 叙事）与**结局指标**不同，不能互相推翻。
3. **游戏化**：Sardi 2017（外在奖励、短期参与、证据有限）vs Looyestyn 2017（中到大效应）vs Johnson 2014（排行榜是最强动机）。**「游戏化无效」不成立**；Glow 的反游戏化是价值与差异化选择。
4. **蓝光滤镜**：厂商宣称助眠 vs Rabiei 2024（p = 0.925 无关联）。同时 Chang 2015 支持「光本身有害」。可能的调和：滤镜强度不足以改变生理效应，或睡眠受多因素支配。**本轮无法判定**，两种说法都保留。
5. **Chang 2015 的方法学争议**：Europe PMC 记录显示该文在 PNAS 有**三篇 Comment**（<https://doi.org/10.1073/pnas.1423498112>、<https://doi.org/10.1073/pnas.1501544112>、<https://doi.org/10.1073/pnas.1500713112>），无 Correction。本轮**未读这些评论正文**，因此不据此削弱或加强结论，仅标记存在争议。
6. **PLoS ONE 2024 四种阅读方式**：正文内部自相矛盾（结果段称听读显著降低焦虑，讨论段一处称未改善），且缺数值表格。**低置信度使用**。
7. **Marchant 2025 的方向与产品直觉相反**：6 bpm 提升 HRV 更强但伴随轻度过度换气；4-7-8 流传广却证据更弱。**不要把「更流行」当作「更有效」**。
8. **Kidd & Castano 2013 亦有 Comment**（*JPSP* 2017, 10.1037/pspa0000079），本轮未读；与 Panero 2016 的复制失败共同构成对原始结论的制约。

### 缺口（本轮未能核实）

1. **「反打卡 / 不连续天数」对留存的因果影响**：无任何同行评议研究（Europe PMC 检索命中全部为生物医学含义）。当前只能作为设计假设。
2. **Calm / Headspace / 微信读书在「克制」上的可核实官方表态**：本轮未取得官方页面证据（搜索配额受限）。`09-chinese-reading-apps.md` 的用户评论结论仍为**自选择样本**。
3. **Don Norman《Emotional Design》三层的一手引用**：本轮未取得可核验页面，`待核实`。
4. **Cal Newport「30 天数字断舍离」的官方细则页**：`待核实`（仅取得其写作页对书籍定位的表述）。
5. **国家卫生健康委 12356 政策文件正文**：<https://www.gov.cn/zhengce/zhengceku/202412/content_6994470.htm> 抓取失败（仅见于搜索结果标题与日期 2024-12-06），`待核实`。本报告的 12356 事实以新华社/新华网两篇报道为准。
6. **988 Lifeline 官网正文**：动态页面未取到正文，`待核实`。
7. **Gregory 2004 元分析效应量 0.77**：仅取到检索摘要，该刊未被 Europe PMC 收录，DOI 未独立核实，`待核实`（数值本身为摘要原文）。
8. **Hakemulder & Mangen 2024、Clinton-Lisell 2021**：仅取到摘要级证据，全文未抓取（403/订阅）。
9. **中国目标用户的情感诉求**：本轮未做任何用户访谈或评论抓取。§E4 的「理想 3 分钟旅程」是设计推论，不是研究结论。`README.md` 建议的 5–8 位目标读者任务测试仍待执行。
10. **睡眠渐弱曲线、暖光强度、呼吸室实际使用时长**等实现数值：本轮无实测数据；S2 的代码片段中 `prism::breathing_phase_for` 的实际签名与文件位置**未读到实现**，属规格建议而非可直接编译的补丁。
11. **A5（听读优于电子文本）是否可外推到桌面应用**：研究对象为纸质/电子/音频/视频四种媒介在**干预式**阅读中的差异，与本产品的「同一 EPUB 的两种呈现」不完全同构。
12. **APA 关于 AI 健康应用的健康公告**：抓取失败（HTML 结构无法解析），本轮**未引用**。

---

## 来源清单

### 保留（一手研究 / 官方文档 / 产品官方站点）

**阅读心理与阅读疗法**
1. Gualano 等 2017，*Clinical Psychology Review*，bibliotherapy 长期效果系统综述 — <https://doi.org/10.1016/j.cpr.2017.09.006>
2. Gregory 等 2004，*Psychotherapy: Theory, Research, Practice, Training*，认知阅读疗法元分析 — <https://doi.org/10.1037/0735-7028.35.3.275>（仅摘要；DOI 待核实）
3. Cuijpers 1997，*J Behav Ther Exp Psychiatry*，单相抑郁阅读疗法元分析 — <https://doi.org/10.1016/s0005-7916(97)00005-0>
4. Kidd & Castano 2013，*Science* — <https://doi.org/10.1126/science.1239918>
5. Panero 等 2016，*JPSP*，复制尝试 — <https://doi.org/10.1037/pspa0000064>（更正 <https://doi.org/10.1037/pspa0000067>）
6. Dodell-Feder & Tamir 2018，*J Exp Psychol Gen*，小说阅读与社会认知元分析 — <https://doi.org/10.1037/xge0000395>
7. *PLoS ONE* 2022，五项研究：回忆、阅读、讨论小说 — <https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0266323>
8. *PLoS ONE* 2024，四种阅读方式与心理健康 — <https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0308475>
9. *Psychological Medicine* 2024，童年为乐趣阅读 — <https://doi.org/10.1017/s0033291723001381>
10. *Medical Humanities* 2012，Get into Reading — <https://doi.org/10.1136/medhum-2011-010083>
11. Clinton-Lisell 2021，*Journal of Research in Reading*，多任务元分析 — <https://doi.org/10.1111/1467-9817.12372>（仅摘要）
12. Hakemulder & Mangen 2024，*Reading Research Quarterly* — <https://doi.org/10.1002/rrq.527>（仅摘要）
13. Niedermeyer 2017，慢读运动史（ERIC 全文）— <https://files.eric.ed.gov/fulltext/EJ1145520.pdf>
14. Bratman 等 2015，*PNAS*，自然体验与反刍 — <https://doi.org/10.1073/pnas.1510459112>
15. *J Environ Psychol* 2026，短暂虚拟自然与急性压力 — <https://doi.org/10.1016/j.jenvp.2026.103181>
16. *Cyberpsychol Behav Soc Netw* 2010，虚拟自然场景的恢复效应 — <https://doi.org/10.1089/cyber.2009.0308>

**情绪设计 / 平静技术 / 数字极简**
17. Calm Technology 原则（Amber Case）— <https://calmtech.com/>
18. Weiser & Seely Brown 1995，Designing Calm Technology — <https://calmtech.com/papers/designing-calm-technology>
19. Calm Tech Institute 原则页 — <https://www.calmtech.institute/calm-tech-principles>
20. Cal Newport 官方写作页（Digital Minimalism / Slow Productivity 定位）— <https://calnewport.com/writing/>
21. Center for Humane Technology 官网（已转向 AI 议题）— <https://www.humanetech.com/>

**习惯 / 留存 / 通知 / 游戏化**
22. Buyalskaya 等 2023，*PNAS*，机器学习与习惯形成 — <https://doi.org/10.1073/pnas.2216115120>
23. Keller 等 2021，*Br J Health Psychol*，惯例线索 vs 时间线索 RCT — <https://doi.org/10.1111/bjhp.12504>
24. Sardi 等 2017，*J Biomed Inform*，e-Health 游戏化系统综述 — <https://doi.org/10.1016/j.jbi.2017.05.011>
25. Johnson 等 2014，*Postgrad Med J* — <https://doi.org/10.1136/postgradmedj-2013-132486>
26. Looyestyn 等 2017，*PLoS ONE* — <https://doi.org/10.1371/journal.pone.0173403>
27. *Multisensory Research* 2025，通知模态与持续性注意 — <https://doi.org/10.1163/22134808-bja10147>
28. *PLoS ONE* 2022，智能手机通知的隐性代价 — <https://doi.org/10.1371/journal.pone.0277220>
29. *PLoS ONE* 2022，角标通知实验 — <https://doi.org/10.1371/journal.pone.0270888>
30. Forest 官网 — <https://www.forestapp.cc/>
31. 潮汐官网 — <https://tide.fm/>

**表达性写作 / 呼吸 / 睡眠**
32. Frattaroli 2006，*Psychological Bulletin*，实验性表露元分析（全文 PDF）— <https://bpb-us-e2.wpmucdn.com/faculty.sites.uci.edu/dist/c/602/files/2019/08/Frattaroli-psych-bulletin-2006.pdf>
33. Smyth 1998，*J Pers Soc Psychol* — <https://doi.org/10.1037/0022-006x.66.1.174>（PMID 9489272）
34. Frisina 等 2004，临床人群书面表露元分析 — <https://doi.org/10.1097/01.nmd.0000138317.30764.63>（PMID 15348980）
35. *Frontiers in Psychology* 2020，疫情期间线上表达性写作 RCT — <https://doi.org/10.3389/fpsyg.2020.587282>
36. *Psychological Medicine* 2022，飓风 Harvey 围产期女性 — <https://doi.org/10.1017/S003329172100074X>
37. *PLoS ONE* 2017，开放/隐蔽实施 — <https://doi.org/10.1371/journal.pone.0187400>
38. *J Trauma Stress* 2015，退伍军人线上表达性写作 — <https://doi.org/10.1002/jts.22047>
39. Marchant 等 2025，*Applied Psychophysiology and Biofeedback*，方箱 / 4-7-8 / 6 bpm 头对头 — <https://doi.org/10.1007/s10484-025-09688-z>（预注册 <https://osf.io/vyt5c/overview>）
40. Laborde 等 2022，*Neurosci Biobehav Rev*，自愿慢呼吸元分析 — <https://doi.org/10.1016/j.neubiorev.2022.104711>
41. Zaccaro 等 2018，慢呼吸心理生理系统综述 — <https://pmc.ncbi.nlm.nih.gov/articles/PMC6137615/>
42. Vierra 等 2022，*Physiol Rep*，睡眠剥夺与 4-7-8 — <https://doi.org/10.14814/phy2.15389>
43. Chang 等 2015，*PNAS*，LED 电子书与睡眠 — <https://doi.org/10.1073/pnas.1418490112>
44. CDC 睡眠健康页 — <https://www.cdc.gov/sleep/about/index.html>
45. Rabiei 等 2024，蓝光滤镜 App 与睡眠质量 — <https://doi.org/10.1080/15368378.2024.2327432>

**AI 与心理健康 / 伦理 / 危机资源**
46. *Healthcare* 2026，生成式 AI 心理健康聊天机器人安全机制范围综述 — <https://doi.org/10.3390/healthcare14101395>
47. *Healthcare* 2025，AI 心理治疗工具的公共卫生风险与伦理 — <https://doi.org/10.3390/healthcare13212721>
48. *JMIR* 2025，AI 聊天机器人专家与跨学科分析 — <https://doi.org/10.2196/67114>
49. *Child Adolesc Ment Health* 2026，对话式 AI 与青少年心理健康辩论 — <https://doi.org/10.1111/camh.70105>
50. *J Mood Anxiety Disord* 2026，AI 心理健康可执行证据与护栏 — <https://doi.org/10.1016/j.xjmad.2026.100181>
51. *NEJM AI* 2025，Therabot RCT — <https://doi.org/10.1056/aioa2400802>
52. *JMIR* 2025，生成式 AI 心理健康聊天机器人元分析 — <https://doi.org/10.2196/78238>
53. 新华社（央视网转载）2025-05-08，12356 全国统一心理援助热线 — <https://news.cctv.com/2025/05/08/ARTINOrh2yYlMeGquuveEn0w250508.shtml>
54. 新华网 2025-01-07，12356 实地探访（含安定医院「何时该求助」阈值与腹式呼吸法）— <https://www.news.cn/politics/20250107/cd7d265f2b4e46409e5b3b290e6840b4/c.html>
55. Find A Helpline（IASP + LifeLine International）— <https://findahelpline.com/>

**本轮实读的项目内文件（只读）**
56. `docs/research/README.md`、`docs/research/01/02/03/05/08/09`、`DESIGN.md`（v2.3）、`docs/UI_TRIAGE_CONTRACT.md`、`crates/core/src/echo.rs`

### 拒绝 / 降级

- **二手与 SEO 摘要**（各类「XX 天养成习惯」「读书治抑郁」类文章）：无法溯源到原始研究，全部不采信。
- **DuckDuckGo HTML 抓取**：触发人机验证，未使用。
- **APA 健康 AI 应用健康公告页**：抓取失败（HTML 结构无法解析），本轮**未引用**；如需作为伦理依据，须另行核实。
- **RACGP bibliotherapy 临床指南页**：403，未引用。
- **Penguin Random House / New Yorker 的 Digital Minimalism 页面**：404，未引用。
- **`https://www.gov.cn/zhengce/zhengceku/202412/content_6994470.htm`**：抓取失败，仅作为「待核实」线索列出，不作为事实依据。
- **Europe PMC `streak` 检索命中结果**（15 条全部为生物医学含义）：作为「缺口」证据保留，不作为结论依据。
- **既有 `09-chinese-reading-apps.md` 的用户评论结论**：本轮未复核，仍按自选择样本对待。

### 方法说明

- 搜索工具：`web_search`（Exa，多次 429 限流，改用单查询 + 直接抓取）、`fetch_content`、Europe PMC REST API（`resultType=core`，可取回完整摘要）、Bing 搜索结果页抓取。
- `source_check`：**本轮未使用**（Exa 配额限制）。所有关键数值均来自 Europe PMC 返回的摘要原文或直接抓取的官方/PDF 页面；仅取到检索摘要的条目已在正文标注。
- 未编造任何日期、版本号或引用；无法核实的均标注「待核实」。
