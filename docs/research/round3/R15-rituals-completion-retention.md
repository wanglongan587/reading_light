# R15 · 仪式感与不焦虑的留存：开卷、合书、完读、阶段回顾（第三轮增量）

> 调研时间：2026-12-19。相对 `round2/R11-healing-psychology.md`（习惯/通知/表达性写作）与 `round2/R02-reading-products-2026.md`（不打卡赛道、微信读书差评）的增量。
> 本轮新增证据以**产品官方文档 / 官方仓库原文 / 同行评议原始研究 / 操作系统官方文档**为主；已实读项目内 `DESIGN.md` v2.4、`docs/UI_TRIAGE_CONTRACT.md`、`crates/desktop/src/quotecard.rs`（前 210 行）、`crates/desktop/src/app/modals.rs`（前 60 行）。
> 证据类型：`[官方文档]` `[一手源码]` `[一手研究]` `[评测]` `[社区反馈]` `[推断]`。
> **检索限制（如实记录）**：`web_search` 的 Exa 配额本轮持续 429（多数查询直接失败），`source_check` 无法使用；因此**每条关键结论都改为直接 fetch 原始页面/仓库文件核对**。未能核实的条目一律标「待核实」，不做推断性补全。

---

## 摘要（5 条可执行）

1. **「反打卡」需要重新表述：用户不是讨厌连续记录，而是被「断裂的呈现」伤害。** 消费者研究（7 项研究）证明：完整 streak 提高后续参与、断裂 streak 降低后续参与，**且该效应与实际行为无关，只取决于日志如何呈现**；断裂归因于自己时伤害放大，可「修复」时伤害减弱。因此微光的正确动作不是「不做统计」，而是**任何回顾视图都不呈现缺口、不呈现连续性、不呈现归因**——月历留白、河流只画密度、绝不出现「你已经 N 天没读」。
2. **完读判定要向最严格的一档对齐。** 微信读书官方接口文档写明：`progress` 是 0–100 整数，**只有 100 且存在 `finishTime` 才代表读完**，`markedStatus`（手动标记）不能单独认定读完。微光 §4.3「百分数四舍五入到 100% 不能触发」方向正确，但还缺两件事：**落库 `started_at` / `finished_at` 两个真实日期**（微信读书有 `readingBookDate` / `finishedDate`），以及「手动标记完读」与「真实读完」在数据上必须可区分。
3. **完读信默认必须是「读者自己的字」。** 唯一可核的用户态度研究（87 人评 AI vs 人写教练消息）显示：AI 消息被欣赏共情与个性化，但被形容为**更公式化、更不真诚、太数据导向**；且第一版 AI 消息显著低于人写。微光现有 `GenerateAiCompletionLetter` 必须是**显式按钮 + 二次确认范围 + 生成后可编辑/可整段删除/可退回离线信**，离线信只能由「书名 + 读者所选句 + 读者手写句 + 真实日期」拼装，不得含任何预写第一人称。
4. **阶段回顾页面应做成「旅程」而非「成绩单」：五段、单列、零绩效数字。** 结构 = 一句话开头（由读者的句子构成）+ 书脊墙（按读完日期，不按数量）+ 时间河流（只画密度档位，不画连续与断签）+ 句子卡片墙（≤12 张真实划线，可回原文）+ 一句可关闭的「写给明年」。全程不出现本数排名、百分比、目标进度条、徽章、编号。
5. **提醒在 Windows 上有精确的「不打扰」实现路径，且开机自启有硬边界。** 官方 UX 指引明确提供「抑制通知 = 直接进通知中心、不弹窗」；UWP `ToastNotification.SuppressPopup = true` 即静默投递，`ToastAudio.Silent = true` 静音；`Scenario = Reminder/Alarm` 会预展开并停留到被关闭（**必须禁用**）。`FocusSessionManager.IsFocusActive` 可只读检测专注会话（`TryStartFocusSession` / `DeactivateFocus` 属受限功能，需解锁令牌，**不得调用**）。开机自启只能走打包应用的 `StartupTask`（用户可随时在 设置 > 启动 / 任务管理器 关闭，`RequestEnableAsync` **不能覆盖**用户禁用）→ 微光应**默认不开机自启**，若提供则开机只进托盘、不弹任何窗口。

---

## 关键发现

### A. 完读与年度回顾：各产品到底怎么定义与呈现

**A1. 微信读书的「读完」是硬判定，且与手动标记分离（官方接口文档）。**
- `/book/getprogress`：`book.progress` 为 0–100 整数（**1 表示 1%**），「只有 100 才代表读完」；`book.finishTime`「仅 progress=100 时存在」；文档输出规范再次强调「只有 progress=100 且有 finishTime 时才表示已读完」。
- `/book/readinfo`：`markedStatus`「不要仅凭它认定已读完，应结合 `finishedDate`」；`finishedDate` 缺失「不代表当前一定未读完」；同时提供 `readingBookDate`（起读）、`finishedBookCount` / `finishedBookIndex`（**读完序号**）、`readDetail.continueReadDays`（该书最长连续阅读天数及起止）、`longestReadingDate` / `longestReadingTime`、`avgReadingTime`、`totalReadDay`、逐日 `data[]`（「可能只覆盖 2018 年以来的数据」）。
- 来源：<https://github.com/Tencent/WeChatReading/blob/main/skills/book.md>（仓库 README 标注当前版本 **1.0.7**，许可证 Apache-2.0）`[官方文档]` 置信度：高
- **对微光的含义**：`finishedBookIndex`（第几本读完）正是微光 §2.3 明令禁止的「完读编号」的官方对应物——**保留底层字段、界面永不显示**（与契约 §3「保留 `completion_ticket_no`、去号」的做法完全同构）。`started_at` / `finished_at` 则是票根与回顾页真正缺的数据。`[推断]` 置信度：高

**A2. 微信读书的统计口径里藏着三个可抄的工程参数。**
- `readDays`（有效阅读天数）：「服务端按有效阅读规则计算，**当前规则为单日阅读满 1 分钟**」。
- `dayAverageReadTime`：分母是**已过去的自然日数**，不是 `readDays`（文档专门警告口径）。
- `preferTime`（24 小时阅读时段分布）：「**输出顺序从 6 点开始，依次到次日 5 点**，不是从 0 点开始」。
- `readRate`（文字阅读占比）≈ `wrReadTime / (wrReadTime + wrListenTime)`，**总时长不足 1 小时或文字占比过高时不返回**；`medals`「可展示勋章不少于 3 个时返回」；`rank`（好友排行）「仅当前周且未隐藏排行时返回」；`compare` 为与上一周期日均对比。
- 来源：<https://github.com/Tencent/WeChatReading/blob/main/skills/readdata.md> `[官方文档]` 置信度：高
- **对微光的含义**：①「阅读日」的切分点应取 **06:00 → 次日 05:59**，否则深夜阅读会被算到错误的一天（微光现有 `reading_minutes_date` 的切分点**待核实**）；②「有效阅读日」的最低门槛取 **1 分钟**（不是 5/10 分钟），避免把「翻开两页」判为无效；③听书与文字阅读必须分账（对齐 `wrReadTime` / `wrListenTime`），否则「听书算不算读书」的争议会直接落到微光头上（见 A3）。`[推断]` 置信度：中高

**A3. 微信读书年度报告的用户真实反应：数字被当作人生曲线，而不是绩效。**
- 什么值得买（2026-12-12）转述：有人翻出 9 年报告，「读过」371 本、真正「读完」178 本（读完率约 48%）；有人看到「407 小时里 265.9 小时是听书」，开始追问「听书到底算不算读书」；小红书「微信读书时长可以记录人生轨迹」672 赞，评论区「失业的那几年读得最多」「住院的那一年根本没时间读」「上班看不进去一点书」。文章结论句：「**年报是用来回看路的，不是用来给明年下指标的**」「阅读本身，就是奖励」。
- 来源：<https://post.smzdm.com/p/a26q429d/> `[社区反馈/媒体转述]` 置信度：中（转述小红书原帖，未逐条核原帖；数字为用户自述）
- 另一条用户自述（掘金 2025-12-30）：读完的统计口径是「读到了最后一页 / 出现『读完了』页面 / 手动点『读完了』」——与 A1 官方文档的严格口径**不完全一致**（见「矛盾」）。来源：<https://juejin.cn/post/7589171972446289962> `[社区反馈]` 置信度：中
- **对微光的含义**：回顾页最打动人的不是「读了多少本」，而是**把时间与句子还给人**——「那一年你精力好不好」是用户自己说出来的，微光只需把句子和日期摆出来，不要替用户解释。`[推断]` 置信度：中高

**A4. 微信读书「热门划线」是唯一有官方人数口径的群体高亮（对标 Kindle Popular Highlights）。**
- `/book/bestbookmarks`：返回全书或指定章节的热门划线，**含划线原文与划线人数**（`items[].totalCount`），按热度排序，**服务端固定前 20 条、不支持分页**；笔记统计口径为 `reviewCount + noteCount + bookmarkCount`，书签只计数、不导出内容。
- 来源：<https://github.com/Tencent/WeChatReading/blob/main/skills/notes.md> `[官方文档]` 置信度：高
- **对微光的含义**：本地优先没有群体数据，**不做热门划线**；但可以在句子卡片墙里做「**你自己反复回到的句子**」（同一划线被回看/被引用次数），这是同一种「共振」动机的本地版。`[推断]` 置信度：中

**A5. Kindle：统计只在手机 App 里，且没有个人年度回顾。**
- Amazon 官方论坛员工答复：Reading Insights「available only on the Kindle App for iOS and Android」，提供每月阅读天数、**当前周与日 streak**、自 2018 年 8 月起的阅读活动日历；Reading Challenge 需 Fire 或 iOS/Android 设备（网页端只有 insights 页面）。来源：<https://amazonforum.my.site.com/s/question/0D56Q0000A7cdOySQI/reading-insights>（2022-10-12）、<https://www.amazonforum.com/s/question/0D5at00000UmxXbCAJ/ms>（2025-10-26）`[官方文档（厂商员工答复）]` 置信度：中高
- 第三方（OHFB，2026-11-28）称「截至 2026 年末 Amazon 不提供 Kindle 个人 year-in-review」——**未取得 Amazon 官方页面核实，标待核实**。来源：<https://ohfb.com/guides/kindle-reading-stats-and-year-in-review/>（该页 403，仅取到搜索摘要）置信度：低
- 社区反馈：2025-04 有用户抱怨 Reading Insights 改版后「只能看周、看不到天数」（<https://uk.amazonforum.com/s/question/0D5Kf00003PJYDtKAP/reading-insights-vs-reading-challenges>）`[社区反馈]` 置信度：中——**改版把「天数」藏起来会直接招致不满**，说明「可回望的细节」本身就是用户价值。

**A6. Apple Books：默认目标极小、通知分开关、可整体关闭、可清空数据。**
- 官方支持页（iPhone）：默认每日目标 **5 分钟/天**；默认年度目标 **3 本/年**；读完的书封面显示在「Books Read This Year」下；可开「Include PDFs」计入目标；「Mark as Finished」可手动标记。
- 通知是两个独立开关：**Coaching**（鼓励与督促）与 **Goal Completion**（达成目标或创下 streak 时通知）；Mac 版还会在破纪录时通知，并可把成就分享给朋友。
- **可整体关闭**：设置 > Apps > Books > 关闭 Reading Goals → 「主页中的阅读指示器会隐藏，并且你不会收到通知」；另有「Clear Reading Goals Data」可清除阅读时长、目标与 streak。
- Mac 版补充：年度阅读目标「读完第一本书后」才出现。
- 来源：<https://support.apple.com/guide/iphone/set-reading-goals-iph6013e96f4/ios>、<https://support.apple.com/guide/books/set-reading-goals-ibks7c41beea/mac> `[官方文档]` 置信度：高
- **对微光的含义**：这是「可关闭的进度可见性」的最干净范式——**一个总开关 + 通知分开关 + 一键清空数据**。微光若坚持不做 streak，至少应提供同级的「阅读记录总开关 + 清除阅读数据」，否则「看不到数据」会变成离开理由。`[推断]` 置信度：中高

**A7. StoryGraph：streak 是开关，暂停期不进平均，月度 wrap-up 需要「至少一本已读」才出现。**
- Streaks 2023-03 上线，入口是 **Preferences 里的一个开关**（<https://roadmap.thestorygraph.com/changelog>）`[官方文档]` 置信度：高
- **Paused 状态**（2024-12-20）：暂停期「excluded when it comes to calculating your average reading time stats」，可回溯补记暂停并写私密备注；官方原话是「reducing the pressure of having too many active books」。这是本轮最值得抄的一条**不焦虑统计规则**：**搁置期不计入平均值**。`[官方文档]` 置信度：高
- 月度 wrap-up 图形（2024-09）：竖版摘要（IG stories）、两页方版、封面拼贴与带评分的拼贴、当月每日阅读日历；入口「从任一月份的 stats 页面可见，**前提是该月至少标记了一本已读**」。年度 wrap-up 文案示例：「You finished reading 78 books, across 27510 pages」+ First book / Last book + 「A mood map of your reading」。Plus 提供自定义饼/柱图与任意两段对比。
- 私密书（2026-10）：不出现在 stats 与 wrap-ups，但**计入**本数、页数、分钟、streak 与目标。
- 通知降噪（buddy read）：三档 Everything / Replies and host updates / Off；默认「≤15 人用 Everything，更大的群只推 Replies」；**同一 buddy read 的新评论合并为一条通知**。Community Reads：开始一本书时询问是否愿意与同期读者共读，7 天内开始的人都受邀；固定三个论坛「Introductions & Opening Thoughts / Halfway / Finished the book」；**评分与书评在读完前全局隐藏**。
- **对微光的含义**：①「回顾只在有内容时出现」应写成硬规则（零数据时不显示空回顾、不显示 0）；②「合并通知」与「默认更安静」是可复用的通知默认值；③「读完前隐藏评价」与微光防剧透同构。`[推断]` 置信度：中高

**A8. Readwise：每日回顾的概率模型与一个会误伤中文的过滤器。**
- Daily Review 的出现概率按「文档高亮数 / 全库高亮数」计算（官方举例：500 条中某书 100 条 → 该书 20%）；每次出现后再次出现的概率「显著降低」。
- **Highlight Quality Filter 默认开启**，会把「句子片段」判为低质量并挡在 Daily Review 之外；官方明确警告：对**汉字、假名、阿拉伯文等字符数少的书写系统**，过滤器会把短句误判为片段，导致「Daily Review 变空」并报错。来源：<https://docs.readwise.io/highlights/docs/faqs/reviewing-highlights> `[官方文档]` 置信度：高
- Mastery 半衰期：`soon` 7 天 / `later` 14 天 / `someday` 28 天；回忆概率衰减到 ≤50% 才成为候选，且优先 resurfacing 概率最低者。
- Themed Review：默认 **5 条**（可调 1–15），频率可选每日 / 仅工作日 / 每月等，邮件独立开关；Themed Connections 在库 ≥100 条高亮后自动开启，**默认每周六一条、5 条**，AI 生成，关闭 AI 即关闭；邮件频率可设「Never」；**Themed Review 计入 Readwise Highlights streak**。来源：<https://docs.readwise.io/highlights/guides/themed-reviews> `[官方文档]` 置信度：高
- **对微光的含义**：微光的「重逢明信片」（能力 25）与「句子卡片墙」若加质量过滤，**必须对中文短句豁免**（按标点完整性与最小字数双判，而非按字符数阈值），否则会把中文划线系统性过滤掉——这是有官方前车之鉴的具体坑。`[推断]` 置信度：高

### B. 连续记录与提醒：证据到底支持什么

**B1. 决定性证据：断裂的「呈现」本身就会降低后续参与（7 项研究）。**
Silverman & Barasch，《On or Off Track: How (Broken) Streaks Affect Consumer Decisions》，*Journal of Consumer Research*（DOI 10.1093/jcr/ucac029，接受稿 64 页）：
- 完整 streak（相对断裂 streak）提高后续参与；**该效应与实际过去行为无关，只取决于行为在日志中如何被呈现**；机制是「维持记录下来的 streak 本身成为目标」。
- 断裂归因于**自己**时效应放大；**可修复**（repair）时效应减弱。
- streak 定义为「至少 3 次连续行为」；被试对「连续 3 次且近期无缺」的图案评分为显著高于中点（p < .001）。
- 试点（100 名 MTurk）：共点名 101 个不同 App；**59%** 曾「特意」维持或避免打断 streak；**27%** 曾为了维持 streak 在 App 之外做事；喜欢 App 突出 streak（M = 5.10, SD = 1.86, d = 0.59）；**不认为自己被淹没、被打扰或被分散注意力（Ms < 2.60）**。
- 来源：<https://udspace.udel.edu/server/api/core/bitstreams/7e3e3b64-8bf2-4527-ac93-94a160358165/content> `[一手研究]` 置信度：高
- **对微光的含义（与 R11 的修正）**：R11 结论「不做连续天数」应升级为更精确的规则——**不呈现断裂、不呈现归因、不呈现「可修复/已断」的语义**。用户总体上并不讨厌看到自己的连续性（试点数据），讨厌的是断裂后的挫败与自我归因。`[推断]` 置信度：中高

**B2. 反面证据：游戏化滥用确实会伤到人（质性研究，Duolingo）。**
Mogavi 等，L@S '22（arXiv:2203.16175）：Duolingo 论坛 9 年数据（357 帖、30,618 条评论、12,252 名用户）+ 15 名用户半结构访谈（κ = 0.87 / 0.89）。
- 后果分类：学习下降、**心理健康（失望、忧虑、自我谴责）**、**身体健康问题**、**打乱日常作息**、不公平与伦理风险。
- 被动原因包含 **dark nudges（sludge）**、强迫（compulsion）、从众（herding）；抱怨最集中的是联赛与排行榜（惩罚已达成本的用户）。
- 原话：「It is very difficult to not get stressed over the leagues… instead of focusing on what's the purpose of Duolingo」；「another [chore] that you have to worry about!」；「I felt guilty about my abuse… paralyzed for weeks, eating me up from within」。
- 来源：<https://arxiv.org/pdf/2203.16175> `[一手研究]` 置信度：高
- 补充（仅摘要级）：ACM SIGDOC 2026《Designing Engagement: Visual Rhetoric and Agency in Duolingo》指出 streak freeze「同时服务学习者的焦虑与平台的（收益）」——**未读全文，标中**。<https://dl.acm.org/doi/full/10.1145/3772063.3841650>

**B3. 仪式的心理机制：恢复控制感，且不依赖相信仪式。**
Norton & Gino 2014，《Rituals alleviate grieving for loved ones, lovers, and lotteries》，*J Exp Psychol Gen* 143(1):266–272（DOI 10.1037/a0031772）：三项实验；被要求**回忆过去的仪式**或**完成一个新仪式**的被试，哀伤水平都更低；**仪式后控制感的提升中介了「使用仪式 → 哀伤降低」**；**即使自称不相信仪式有效的人也同样获益**。
- 来源（Europe PMC 摘要原文）：<https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=TITLE%3A%22rituals%20alleviate%20grieving%22&format=json&resultType=core> `[一手研究]` 置信度：高（摘要级；全文 PDF 在 Harvard DASH，未读）
- **对微光的含义**：完读仪式的价值不在「庆祝」，而在**给读者一个可完成的、有明确终点的动作**（选一句、写一句、盖一枚章、合上）。因此仪式必须**可被完整做完**、**不被跳过成半成品**、**不做评判**。`[推断]` 置信度：中高（机制外推到「读完一本书」属推论）

**B4. AI 生成的私人化文字：被欣赏，但被判定为「更不真诚」。**
Huang 等 2025，《Comparing Large Language Model AI and Human-Generated Coaching Messages for Behavioral Weight Loss》，*J Technol Behav Sci* 10(4):749–760（DOI 10.1007/s41347-025-00491-5，PMC12816013）：87 名成人对 10 条消息（5 条人写 / 5 条 ChatGPT）评有用性（5 点量表）。第一阶段 AI 消息有用性低于人写（66% 得 ≥3 分）；第二阶段（修订后）与人类持平（82% ≥3）；**50% 的 AI 消息被误认为人写**；定性反馈：欣赏 AI 的共情与个性化建议，但认为**更公式化（formulaic）、更不真诚（less authentic）、过于数据导向**。
- 来源：<https://europepmc.org/articles/PMC12816013> `[一手研究]` 置信度：中高（领域为减重教练，非阅读；样本 87）
- **对微光的含义**：完读信是「写给自己的纪念物」，正是最怕「不真诚」的文体。结论不是「禁用 AI」，而是**默认不用、显式才用、用了必须可改可删可退回**，并且 AI 只能重写读者已写的内容，不得替读者产生新意思。`[推断]` 置信度：中高

### C. 桌面提醒与启动：Windows 官方边界

**C1. 静默投递与静音有精确 API，且「打断过多」被官方点名为风险。**
- 官方 UX 指引：通知「应当有信息价值、不该制造更多工作」；「过多打断会让用户关掉这个关键通道」；提供的解法是**抑制通知（直接进 Notification Center，不弹 alert）**，并可用 `FocusSessionManager` 检测用户是否处于专注会话以调整行为。
- `ToastNotification.SuppressPopup = true`：「把 toast 静默放进操作中心，使应用可以在不打断用户的情况下沟通」。
- 内容 schema：`ToastAudio.Silent = true` 可静音；`Scenario` 只有 Default / Reminder / Alarm / IncomingCall，**Reminder 与 Alarm 会预展开并一直停留到被用户关闭**（微光必须禁用）；顶层最多 3 个文本元素；最多 5 个按钮；可用 `Header` 分组；`DisplayTimestamp` 可覆盖时间戳。
- 限制：**以管理员权限运行的应用无法发送或接收通知**。
- 来源：<https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance>（2026-04-21）、<https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.suppresspopup>（2026-08-23）、<https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema>（2026-04-21）、<https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/>（2026-10-14）`[官方文档]` 置信度：高
- **缺口**：Windows App SDK（`AppNotificationBuilder`）是否有等价的 suppress-popup 入口，本轮**未核实**（其 custom-audio 页只给了 `SetAudioUri`）。若走 App SDK，需先确认；否则用 UWP `ToastNotification` + `SuppressPopup`。`待核实`

**C2. 专注会话：只读检测可用，启动/结束属受限功能。**
`FocusSessionManager` 提供 `IsFocusActive`、`IsSupported` 与 `IsFocusActiveChanged` 事件（可读）；`TryStartFocusSession` 与 `DeactivateFocus` 属 **Limited Access Feature**，需申请解锁令牌。来源：<https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager>（2025-11-21）`[官方文档]` 置信度：高
- **对微光的含义**：只读 `IsFocusActive`，**绝不替用户开关专注**；专注激活时把提醒直接降级为「只进通知中心」。`[推断]` 置信度：高

**C3. 开机自启：只能走打包应用，且用户随时可关、不可覆盖。**
`StartupTask` 仅支持 UWP 或**打包的桌面应用**（需 `windows.startupTask` 扩展）；「用户必须至少启动一次应用，或在 设置 > 启动 中启用」；**用户可随时在 设置 > 启动 或 任务管理器 > 启动 更改状态**；`RequestEnableAsync`「若用户已在任务管理器禁用，不会覆盖用户的选择」；UWP 自启后以最小化启动。来源：<https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask>（2021-05-18）`[官方文档]` 置信度：高
- **缺口**：微光若为未打包的 Rust 桌面程序，`StartupTask` 不可用，需走注册表 Run 键（本轮**未取得可引用的官方文档页，标待核实**）。
- **对微光的含义**：默认**不开机自启**；若提供，开机只允许「进托盘、无窗口、无通知、无声音」。`[推断]` 置信度：高

---

## 可直接落地的规格

### S1. 完读仪式 v2 脚本（合书 20 秒）

前置（对齐 DESIGN §4.3 与 A1）：只在**全书最后一个可读章节的末尾真实进入视口**、且宿主以同会话末章位置交叉核对后触发；跳到末章开头、百分数四舍五入到 100%、手动把状态改成「完读」都**不**自动触发（手动完读走「工具 → 更多 → 完读仪式」，写入时 `finish_reason = manual`，与 `finish_reason = reached_end` 分开存）。

| 时间 | 读者看到 / 做什么 | 系统做什么 | 硬约束 |
|---|---|---|---|
| 0.0 s | 正文末尾自然接出「合上书」纸签（原生，位于正文视口之后） | 写入 `finished_at`；`finish_reason = reached_end`；同时补写 `started_at`（若为空则取该书最早一条 `reading_sessions.started_at`） | 静止可见项 = 正文 + 进度 + 合上书 = **3 项**（专注态暂缓）；零弹窗、零 Toast、零编号、零彩带、零庆祝帧 |
| 0–1.5 s | 纸签内出现两件事：一句邀请 + 一行可选项 | 若当前有声景在播，保留既有「完读提示音」**一次**（≤ −18 dB，不循环）；若开启减动或静音则完全静默 | 不出现「恭喜」「第 N 本」「读完率」「你超过了…」；不出现表情与徽章 |
| 1.5–6 s | 从本书真实划线里选一句（时间倒序，首屏 ≤6 条 + 「换一批」；最近一条仅作**候选**需显式确认）；或直接手写一句告别（≤120 字） | 列表来自本地 `highlights`（同书、真实 CFI）；零命中时整段替换为「写一句给这本书」输入框 | 空选择且无手写**不能提交**；不得从其他书或模板取句；不得自动替读者选 |
| 6–12 s | 完读信区：默认显示**离线信** | 离线信 = 模板仅由读者输入拼装：`{书名}` + `{所选句或手写句}` + `{起读日} – {读完日}`，**零预写第一人称**、零古诗硬配 | AI 润色是**显式按钮**；点击先展示本地范围预览（只发：书名 + 所选句 + 手写句，不发全书正文），第二次点击才发送；生成结果**可编辑、可整段删除、可一键退回离线信**；AI 版本在手账条目里记 `letter_source = ai`，票根图面不写「AI」字样（待裁决） |
| 12–16 s | 预览票根：撕线 + 印章 | 沿用 `quotecard.rs` 既有几何：`TICKET_TEAR_GAP 48`、`TICKET_STUB_OFFSET 42`、`TICKET_SEAL_SIZE 102`、`TICKET_STUB_H 150`、`TICKET_SEAL_ALPHA 0.92`、`TICKET_OUTER_MARGIN 92`、`TICKET_MIN_TEAR_OFFSET 300`；印章内容 = 读完日期 `YYYY.MM.DD`（不含序号、不含「No.」） | 印章对纸面对比度 ≥ `GRAPHIC_CONTRAST_MIN 3.0`；正文 ≥ 7.0、辅助 ≥ 4.5；不新增第二枚章 |
| 16–20 s | 点「珍藏」 | 生成 PNG（960×1240；短内容 960×960）+ 归档到手账 + 提供「另存 PNG」；成功只用一次 polite live region 播报「已收进手账」 | **无成功弹窗**；失败保留草稿可重试；已珍藏改为「更新」，旧票可重开重导；锁态先解锁 |

**收束（20 秒之后，不属于仪式）**：书页不自动跳转、不推荐下一本、不弹「再看一本」；读者自己按 `Esc` 或菜单回书房。书房书列把该书状态置为「完读」，**不加常驻徽章**（P2 可加一枚极小印章标记，需评审）。

**为什么是 20 秒**：B3 的机制是「可完整做完的确定性动作恢复控制感」，因此总时长必须短到不成为负担、长到能完成三个真实选择（选句 / 写信 / 盖章）；超过 30 秒会从仪式退化为任务。`[推断]` 置信度：中

**可选扩展（P1）· 写给未来的自己**：完读信下方一行可关闭输入「给一年后的自己留一句（≤200 字）」，本机封存；到期时在书房续读切片位置以纸签呈现一次；书被移出书架或手账被清空则**静默作废、不提示**。不做「写给下一位读者」（需跨设备/跨人传递，与本地优先冲突；无产品先例证据）。

### S2. 阶段回顾页面规格（不叫「年度报告」）

**入口**：手账 → 更多 → 阅读记录（既有二级抽屉）内新增第 2 个标签「回望」。**不新增首屏项、不新增侧栏项、不新增常驻胶囊**；`Ctrl+K` 搜「回望」直达。区间可选：默认「这一年」，另可选「这三个月」「从某本书到某本书」；**不提供年度目标**。

**结构（单列，纵向，≤5 段；每段 ≤1 组交互控件）**

| 段 | 内容 | 规则 |
|---|---|---|
| ① 一句话开头 | 由**读者的句子**构成，例：「这一年，你停在这 37 句话上。」 | 零划线时改用「这一年，你翻开了 3 本书。」；全空时整页替换为留白说明，**不显示 0、不显示空图表**（对齐 A7「至少一本已读才出现」） |
| ② 书脊墙 | 完读书按 `finished_at` 排成一行书脊：宽 36px（窄窗 24px），高 96–140px，竖排书名 ≤12 字（超出用 `……`） | 颜色取该书阅读时的空间 `accent`（饱和度 <80%）；**不按数量排序、不显示本数、不显示评分**；未完读的书单独一栏「读到一半」，可整栏隐藏 |
| ③ 时间河流 | 横轴为日期（只标 12 个月份短名，不标刻度数字）；纵轴为当日阅读分钟的四档墨色：0 / <15 / 15–45 / >45 | **只画密度**：不画连续天数、不画断签、不画「最长连续」；深夜（22:00–06:00）会话用另一色标，可关；阅读日切分点 **06:00**（对齐 A2）；搁置期不计入平均（对齐 A7） |
| ④ 句子卡片墙 | ≤12 张真实划线（按时间均匀抽样，**不按数量最多**），每张含原文、书名、日期 | 点击回原文（复用 `Locate` + `pulse`）；可「另存 PNG」单张句子卡，**卡片上不带任何统计数字**；中文短句**不得**被质量过滤器误判（对齐 A8） |
| ⑤ 写给明年 | 一行输入（≤200 字），可关闭 | 存手账；**不设目标、不设「明年读 N 本」**、不追问、不提醒 |

**硬约束**：宽窗最大宽 1160px（对齐 §3.1），左右各 28px；整页 **0 FPS**（无呼吸骨架、无持续帧）；动效仅 `opacity/transform` ≤200ms；减动时立即呈现；正文 ≥7:1、辅助 ≥4.5:1、图形 ≥3:1；强制颜色下装饰 `display:none`；桌面命中区 ≥32px、触控 ≥44px。

**数据字段（需 core 侧提供，勿改桥接契约）**：`books.started_at` / `books.finished_at` / `books.finish_reason`；`reading_sessions`（core-data lane 正在补字数/速度/起止 CFI/来源）；`highlights(book_id, cfi, text, created_at, color)`；`reading_minutes`（按 06:00 切日）。

**明确禁止出现在此页**：本数排名、读完率、百分比排名、「你超过了 X% 的读者」、年度目标进度条、连续天数、徽章、完读编号、可分享的整页长图。

### S3. 提醒文案 10 条

**通用规则**：默认**全部关闭**；仅系统通知栏**静默投递**（`SuppressPopup = true` + `ToastAudio.Silent = true` + `Scenario = Default`）；顶层 ≤3 个文本元素、0–1 个按钮；阅读中永不触发；锚点绑用户自选惯例（R11 C2）；每条中文 ≤40 字、无感叹号、无表情、无数字惩罚。

| # | 触发 | 文案（zh-CN） |
|---|---|---|
| 1 | 久别重逢（>72h 未开，绑在用户自选惯例后） | 《{书名}》还停在第 {章名}。要接着读吗？ |
| 2 | 惯例锚点（用户自填，如「刷完牙之后」） | {惯例}之后，读两页《{书名}》？ |
| 3 | 用户设定的夜晚时刻且当日未读 | 今天还没翻开书。读一段就够。 |
| 4 | 完读后 24 小时内，仅一次 | 《{书名}》读完了。写给明年的一句话，现在写吗？ |
| 5 | 读者自己设的「回看」提醒 | 你在 {日期} 写下一句话。要不要回去看看？ |
| 6 | 重逢明信片（能力 25，内容不剧透） | 有一句旧划线想见你。 |
| 7 | 阶段回顾（一年一次，仅用户开启时） | 这一年你读过的句子，都收在一处了。 |
| 8 | 封存信到期（写给未来的自己） | 一年前你给今天留了一句话。 |
| 9 | 电台/声景被系统打断后恢复（应用内提示，非系统通知） | 雨还在下。要接着听吗？ |
| 10 | 用户主动点「到时提醒我」 | {时间} 我再叫你。 |

**禁用文案（写进验收）**：「你已经 N 天没读书了」「连续 N 天！」「再读 5 分钟就达成今日目标」「你的朋友读得比你多」「限时」「最后机会」「别忘了」。

### S4. 不做清单（可直接进 DESIGN.md §2.3 与产品页）

1. 不做连续天数、断签提示、补签、streak 冻结、徽章、奖章、积分、排行榜、好友对比、「你超过了 X% 的读者」。
2. 不做年度阅读目标与进度条（Apple/Goodreads 有，微光不做；可提供「整体关闭 + 清除阅读数据」的同级退出能力）。
3. 不做完读编号（保留 `completion_ticket_no` 底层字段，界面、命令描述、默认文件名、PNG 一律不显示）。
4. 不做读完率、阅读速度的常驻展示与任何绩效胶囊。
5. 不做 AI 自动生成完读信；不做 AI 替读者产生新意思；不做代写书评/代写笔记/自动总结流。
6. 不做完读后的「下一本推荐」与任何运营位。
7. 不做系统通知的弹窗、声音、角标；不用 `Scenario = Reminder/Alarm`；不替用户开关专注会话。
8. 不做默认开机自启；开机即弹窗、开机即提醒一律禁止。
9. 不做整页可分享的年度长图；单张句子卡可另存，但不得含统计数字。
10. 不做「写给下一位读者」（跨设备/跨人，与本地优先冲突）。
11. 不做「空回顾页」：零数据时不显示 0、不显示空图表。
12. 不做回顾页的推送（除用户显式开启第 7 条）。

---

## 对微光阅读的建议

### P0（立刻做）

1. **完读数据补齐 + 判定分离**：`crates/core`（完读写入路径，具体文件待核实）中新增/确认 `started_at`、`finished_at`、`finish_reason ∈ {reached_end, manual}`；界面判定严格对齐 A1（只有真实末章可见 + 宿主核对才写 `reached_end`）。票根与回顾页都依赖这两个日期。
2. **完读信默认离线 + AI 显式且可退回**：`crates/desktop/src/app/modals.rs::completion_ceremony_modal` 与 `features.rs::GenerateAiCompletionLetter`。离线信只用读者输入拼装；AI 按钮 → 本地范围预览 → 第二次点击发送 → 结果可编辑/可删除/可退回离线信；手账条目记 `letter_source`。
3. **阅读日切分点改 06:00 + 有效阅读日门槛 1 分钟**：`mood_journal.rs::monthly_reading_summary` / `daily_minutes`（切分点现状**待核实**）。同时把听书与文字阅读分账（对齐 `wrReadTime` / `wrListenTime`）。
4. **回顾视图不呈现断裂**：月历与新「回望」页只画密度；不显示连续天数、不显示断签、不显示「最长连续」；搁置期不计入平均。
5. **提醒模块（新建，位置建议 `crates/desktop/src/app/remind.rs`，待裁决）**：默认全关；`SuppressPopup = true` + `ToastAudio.Silent = true` + `Scenario = Default`；`IsFocusActive` 为真时降级为只进通知中心；文案取 S3；提供一个「阅读记录总开关」与「清除阅读数据」（对齐 A6）。
6. **中文短句豁免**：若「重逢明信片」（能力 25，`daily_rediscovery`）或句子墙引入质量过滤，规则必须按「标点完整性 + 最小字数」双判，不得按字符数阈值（对齐 A8 的官方误判教训）。

### P1（值得做）

1. **阶段回顾页「回望」**（S2 全规格），作为能力 24 的第 2 个标签，不新增首屏项。
2. **完读仪式 20 秒脚本**（S1）落地，印章内容改为读完日期（`quotecard.rs` 印章绘制内容**待核实**）。
3. **「写给未来的自己」封存信**（S1 可选扩展）：本机封存、到期在书房呈现一次、书被移出则静默作废。
4. **「你自己反复回到的句子」**：用本地 FTS 命中/回看次数替代「热门划线」，作为句子墙的排序选项之一。
5. **完读提示音规格化**：仅在有声景播放且未开启减动/静音时播放一次，≤ −18 dB，不循环（现有提示音实现位置**待核实**）。
6. **通知默认值向 StoryGraph 看齐**：多来源合并成一条、默认取更安静的一档（对齐 A7）。

### P2（观察）

1. 书房书列的完读印章小标记（需评审是否触碰 §2.3「禁统计徽章」）。
2. 印章配色两档（当前空间色 / 素墨）。
3. 回顾页的区间扩展（从某本书到某本书）与单张句子卡另存 PNG 的版式（走 `quotecard.rs` 出版级版式）。
4. 「写给下一位读者」——先解决本地优先与传递方式的冲突，再谈。

---

## 与现有实现的差距

| 事实 / 规格 | 微光现状（本轮实读） | 差距 |
|---|---|---|
| WeRead：`progress=100` 且有 `finishTime` 才算读完；`markedStatus` 不单独认定 | `DESIGN.md` §4.3：末章末尾真实进入视口才触发；「百分数四舍五入到 100% 不能触发」；§7.2 要求宿主交叉核对 | 方向一致；**缺 `finish_reason` 区分**（手动完读与真实读完在数据上不可分），**缺 `started_at` / `finished_at` 落库** |
| WeRead：有起读日、读完日、读完序号、最长连续天数 | 契约 §3 保留 `completion_ticket_no` / `next_ticket_no`；能力 24 只有 `monthly_reading_summary` + `daily_minutes` | **完读票根目前没有「起读日」**；票根/回顾无法呈现「读了多少天」这类旅程信息（也不应呈现连续天数） |
| Apple Books：默认 5 分钟/天、3 本/年；通知两个独立开关；可整体关闭 + 清空数据 | 契约与 DESIGN 均**未定义任何提醒/通知模块**；也没有「阅读记录总开关」与「清除阅读数据」 | **提醒完全空白**；缺「可整体关闭 + 可清空」的退出能力 |
| StoryGraph：streak 是 Preferences 开关；暂停期不计入平均；wrap-up 需「至少一本已读」 | 有「搁置」状态（能力 05）；月历（能力 24） | **搁置期是否计入平均未定义**；零数据月的呈现未定义 |
| Readwise：质量过滤器对 CJK 短句误判（官方承认） | 能力 25 `daily_rediscovery`；`echo.rs` 已有 demo 语料剔除 | 未见针对中文短句的质量过滤规则；**若新增过滤必须 CJK 感知** |
| Silverman & Barasch：断裂呈现本身降低参与 | DESIGN §2.3 禁统计徽章/排名/完读编号；月历「断签日留白不提示」（R11 S5） | 已有「不提示」；但**留白本身仍呈现缺口**——应改为只画密度（河流/热力），不画日历网格的空格子 |
| Windows：SuppressPopup / Silent / Scenario / FocusSessionManager / StartupTask | 无提醒实现（未见）；契约未提通知 | 全部待建，见 P0-5 |
| 完读仪式 20 秒脚本 | `DESIGN.md` §4.3 已有纸签、选句、离线信、印章、PNG、另存、无成功弹窗 | **缺时间预算、缺声音规格、缺 AI 润色的撤销/退回路径、缺印章内容规格**（`quotecard.rs` 印章绘制内容未读） |

**已做对、应保持**：无成功弹窗/无编号/无庆祝动效（§4.3）；`quotecard.rs` 的版式纪律（960 宽、安全边距 72、26 字行长、行首行尾禁则、`……` 统一省略、对比度门槛 7.0/4.5/3.0、票根撕线与印章几何常量）；契约 §3「保留底层字段、只隐藏编号」的兼容做法；手账锁先于渲染与查询（§5）。

---

## 矛盾与缺口

### 矛盾（保留，不强行调和）

1. **用户到底喜不喜欢 streak**：Silverman & Barasch 试点显示用户喜欢 App 突出 streak（M = 5.10）且不觉得被打扰（Ms < 2.60）；Mogavi 等与微信读书 365 天挑战自述（「不是开心，是解脱」「为了打卡而打卡」）显示伤害真实存在。**调和方式不是折中，而是分清条件**：伤害集中在断裂期与自我归因；因此规则是「不呈现断裂」，而不是「用户讨厌连续性」。
2. **R11 的「反打卡是差异化」需要收窄**：Apple Books（可关可清）、StoryGraph（开关）、Readwise（Themed Review 计入 streak）都保留 streak。2026 年「完全不做」是少数派；微光可以坚持，但必须提供**同级的退出能力**（总开关 + 清数据），否则「看不到自己的数据」会成为离开理由。
3. **微信读书「读完」口径**：官方文档严格（progress=100 + finishTime，`markedStatus` 不单独认定）vs 用户观察（「出现『读完了』页面或手动点『读完了』也算」）。二者可能对应不同入口（自动 vs 手动），**本轮无法判定**；微光需在规格里明确选一种并写死。
4. **AI 私人化文字**：Huang 等显示 AI 消息在修订后可与人写持平、50% 被误认为人写，但定性评价仍是「更公式化、更不真诚」。**「可接受」与「更真诚」是两回事**，不能互相推翻。
5. **Kindle 统计的可见性**：官方把 Reading Insights 限定在手机 App，用户却抱怨改版后看不到天数——「把细节藏起来」会招致不满，与「克制」不是同一件事。

### 缺口（本轮未能核实）

1. **Spotify Wrapped 的批评证据**：本轮多次检索均 429，未取得任何可引用来源；「年度回顾引发焦虑/比较」目前**只有微信读书年报的间接证据**。`待核实`
2. **Kindle Popular Highlights 的官方文档**：未取得 Amazon 官方页面（仅知其存在与可开关，参数与人数口径未知）。`待核实`
3. **Hardcover、Literal 的年度回顾形态**：官网 403，未取得一手信息。`待核实`
4. **微信读书年度报告的官方页面与官方口径**（读完率定义、勋章体系、是否可关闭）：只有 Skill 接口文档 + 媒体转述 + 第三方工具（读迹、weRead-to-html）。`待核实`
5. **Windows App SDK 是否有等价 SuppressPopup 入口**；未打包桌面应用的开机自启官方文档（Run 键）。`待核实`
6. **项目内**：`completion_ceremony_modal` 的实际渲染与「完读提示音」实现位置；`quotecard.rs` 印章绘制内容；`reading_minutes_date` 的日切分点；提醒模块是否已存在任何雏形。均**未读到实现**（本轮只读了 `quotecard.rs` 前 210 行与 `modals.rs` 前 60 行）。
7. **「写给下一位读者」**：无任何产品先例或用户研究证据，仅为设想。
8. **Norton & Gino 2014 全文**：仅取到 Europe PMC 摘要原文（全文 PDF 在 Harvard DASH，未读）；仪式机制外推到「读完一本书」属研究者推论。
9. **Silverman & Barasch**：读的是接受稿（64 页）的前 16 页与摘要，Study 1–7 的具体效应量未取。

---

## 来源清单

### 保留（一手 / 官方 / 直接相关）

**微信读书官方 Skill（Tencent/WeChatReading，v1.0.7，Apache-2.0）**
1. `skills/readdata.md` — <https://github.com/Tencent/WeChatReading/blob/main/skills/readdata.md> — 有效阅读日 = 1 分钟、日均分母、06:00 起算的时段分布、readRate、medals、rank、compare
2. `skills/book.md` — <https://github.com/Tencent/WeChatReading/blob/main/skills/book.md> — progress/finishTime 严格读完判定、起读/读完日期、读完序号、最长连续天数、单书逐日明细
3. `skills/notes.md` — <https://github.com/Tencent/WeChatReading/blob/main/skills/notes.md> — 热门划线含划线人数（固定前 20 条）、笔记统计口径、书签不导出
4. 仓库 README — <https://raw.githubusercontent.com/Tencent/WeChatReading/main/README.md> — 版本 1.0.7 与能力清单

**产品官方文档**
5. Apple Books（iPhone）— <https://support.apple.com/guide/iphone/set-reading-goals-iph6013e96f4/ios> — 默认 5 分钟/天、3 本/年、Coaching 与 Goal Completion 分开关、整体关闭、清空数据
6. Apple Books（Mac）— <https://support.apple.com/guide/books/set-reading-goals-ibks7c41beea/mac> — streak 破纪录通知、分享成就、年度目标在读完第一本后出现
7. The StoryGraph changelog — <https://roadmap.thestorygraph.com/changelog> — streak 开关、paused 不计入平均、月度 wrap-up 图形与出现条件、私密书、buddy read 通知三档与合并、Community Reads、读完前隐藏评分
8. Readwise Daily Review FAQ — <https://docs.readwise.io/highlights/docs/faqs/reviewing-highlights> — 频率调谐概率模型、Bonus Highlight、Highlight Quality Filter 对 CJK 的误判、Mastery 半衰期、邮件 Never
9. Readwise Themed Reviews — <https://docs.readwise.io/highlights/guides/themed-reviews> — 默认 5 条（1–15）、频率与邮件开关、Themed Connections（≥100 条自动开启、每周六 5 条）、计入 streak
10. Readwise 帮助中心首页 — <https://docs.readwise.io/> — 文档结构（用于定位上述两页）
11. Amazon 论坛（员工答复）— <https://amazonforum.my.site.com/s/question/0D56Q0000A7cdOySQI/reading-insights>、<https://www.amazonforum.com/s/question/0D5at00000UmxXbCAJ/ms>、<https://amazonforum.my.site.com/s/question/0D56Q0000O9Z2gCAF/how-to-view-reading-challenge-on-pc-kindle-app> — Reading Insights 仅手机 App、周/日 streak、2018-08 起的日历、Reading Challenge 设备限制、网页 insights 入口
12. Amazon 论坛（用户）— <https://uk.amazonforum.com/s/question/0D5Kf00003PJYDtKAP/reading-insights-vs-reading-challenges> — 改版后看不到天数的不满

**Windows 官方文档（learn.microsoft.com）**
13. Notifications design basics（2026-04-21）— <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance> — 抑制通知进通知中心、Focus Sessions、过多打断会被关通道、清理旧通知
14. App notifications overview（2026-10-14）— <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/> — 管理员权限应用无法收发通知
15. `ToastNotification.SuppressPopup`（2026-08-23）— <https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.suppresspopup> — 静默进操作中心
16. App notification content schema（2026-04-21）— <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema> — `ToastAudio.Silent`、Scenario 四值与预展开行为、3 个文本元素、5 个按钮、Header、DisplayTimestamp
17. `FocusSessionManager`（2025-11-21）— <https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager> — IsFocusActive 只读；启动/结束属受限功能
18. `StartupTask`（2021-05-18）— <https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask> — 仅 UWP/打包桌面、用户可随时关闭、RequestEnableAsync 不覆盖用户禁用、UWP 最小化启动

**一手研究**
19. Silverman & Barasch, *On or Off Track: How (Broken) Streaks Affect Consumer Decisions*, JCR（DOI 10.1093/jcr/ucac029）— <https://udspace.udel.edu/server/api/core/bitstreams/7e3e3b64-8bf2-4527-ac93-94a160358165/content> — 7 项研究、呈现决定效应、自我归因放大、可修复减弱、试点 59%/27%/M=5.10
20. Mogavi 等 2022, L@S '22 — <https://arxiv.org/pdf/2203.16175> — gamification misuse 的心理/身体/作息后果、dark nudges、用户原话
21. Norton & Gino 2014, *J Exp Psychol Gen* 143(1):266–272（DOI 10.1037/a0031772）— Europe PMC 摘要 <https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=TITLE%3A%22rituals%20alleviate%20grieving%22&format=json&resultType=core> — 仪式降低哀伤、控制感中介、不信仪式者同样获益
22. Huang 等 2025, *J Technol Behav Sci* 10(4):749–760（DOI 10.1007/s41347-025-00491-5）— <https://europepmc.org/articles/PMC12816013> — 87 人评 AI vs 人写消息、66%→82%、50% 误认、公式化/不真诚/数据导向

**社区反馈 / 媒体**
23. 什么值得买 2026-12-12 — <https://post.smzdm.com/p/a26q429d/> — 微信读书年报：读完率 48%、听书占比、小红书「阅读曲线就是人生曲线」672 赞、「年报不是给明年下指标」
24. 掘金 2025-12-30 — <https://juejin.cn/post/7589171972446289962> — 用户观察的「读完」口径（末页/读完了页面/手动）
25. 微信读书数据志（第三方个人报告）— <https://bingorun.cn/reading-report-2026/> — 五年 669 本翻开 / 232 本读完 / 34.7%（**个人自述，非官方口径**）

**本轮实读的项目内文件（只读）**
26. `DESIGN.md`（v2.4，含 2026-12-19 就地修订）、`docs/UI_TRIAGE_CONTRACT.md`、`docs/research/round2/README.md`、`docs/research/round2/R11-healing-psychology.md`、`docs/research/round2/R02-reading-products-2026.md`、`crates/desktop/src/quotecard.rs`（1–210 行）、`crates/desktop/src/app/modals.rs`（1–60 行）

### 降权 / 未采用

- **OHFB「Amazon 无个人 year-in-review」（2026-11-28）**：页面 403，仅见搜索摘要，未取得 Amazon 官方佐证 → 仅作「待核实」线索。
- **ACM SIGDOC 2026《Designing Engagement: Visual Rhetoric and Agency in Duolingo》**：仅摘要级（streak freeze 同时服务焦虑与平台收益），未读全文 → 中置信度引用。
- **Omniphile / justkindlebooks / wikiHow / idownloadblog / iphonelife / spineshelf**：二手教程或聚合站，未用于任何事实性结论。
- **读迹（weread.weiyexing.win）、weRead-to-html**：第三方工具页（JS 渲染，未取到正文）；仅证明「年度报告/年轮可视化」在中文社区有需求，不作为事实来源。
- **thestorygraph.com / hardcover.app**：403/抓取失败，改用 StoryGraph 官方 changelog。
- **Spotify Wrapped 相关**：本轮无任何可引用来源，未写入结论。

### 方法说明

- 检索工具：`web_search`（Exa 持续 429，多数查询失败）、`fetch_content`（直接抓取官方页面、仓库 raw 文件、PDF、Europe PMC REST、arXiv API）。
- `source_check`：**本轮未使用**（Exa 配额限制）；所有关键数字均来自直接抓取的官方页面 / 仓库原文 / 论文原文或摘要，个别仅取到摘要的已标注。
- 未编造任何日期、版本号或引用；无法核实的一律标「待核实」。
