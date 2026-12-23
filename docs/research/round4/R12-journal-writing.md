# R12 · 手账 / 书写 / 情绪记录：视觉与交互（第四轮增量）

> 调研时间：2026-12-22。相对 `docs/research/round3/R14-journal-writing-ux.md`（2026-12-19）的增量。
> 口径：本轮**不重复** R14 已给出的结论（Day One 2026.15–2026.25 的自动保存 / 颜色 / 主题 / 起始面板改 Suggestions、Prompt Packs / Go Deeper 结构、Stoic 提示语写法、格志「千篇一律」教训、Rosebud 伪治疗风险、Day One 导出矩阵、How We Feel / Apple Journal 的打分路线之争）。R14 的 P0 有 3 条已在 v2.5 落地（字体族、草稿 800ms 落盘、本机划线派生提示），本轮只写**更新的事实、更细的数字、没被覆盖的角度、可直接落地的规格**。
> 证据类型：`[官方文档]`、`[一手源码]`（本仓库）、`[评测]`、`[社区反馈]`、`[推断]`。置信度：高 / 中 / 低。
> **检索限制（如实记录）**：Exa 免费额度多次 429（Obsidian / iA Writer / Apple Journal iOS 27 / Bear 打字机模式等多组查询失败）；`help.obsidian.md/plugins/daily-notes`、`ia.net/topics/ia-writer`（404）、`mhealth.jmir.org/2026/1/e73259`、`pmc.ncbi.nlm.nih.gov/articles/PMC13574331`、`preprints.jmir.org/preprint/73259`、`dayoneapp.com/guides/release-notes/android-release-notes/` 抓取失败（JS 渲染 / 抽取失败）。凡未回到原文核对的数字一律标注来源层级与「待核实」。

---

## 摘要（5 条可执行）

1. **派生提示目前每天都是同一句**：`schedule_journal_bootstrap` 调用 `pick_prompt_line(&candidates, &[])`，`seen` 恒为空，而 `pick_prompt_line` 取「时间上最近的一条合格划线」——结果是在读者划新线之前，**每次会话都显示同一句**。R14 §S2 的「连续两次不得重复」没有兑现。P0，改动只在调用方与一个 seen 文件。
2. **提示语库的正确形态是「模板 × 真实材料」，不是「通用问题」**：v2.5 已裁决「没有划线就不显示任何提示」。因此 30 条提示必须全部是**带槽位的模板**，槽位只能由本机真实记录填充（划线 / 票根 / 旧随笔 / 会话 / 书籍元数据）；本报告给出 30 条模板与 8 条设计原则，替换 R14 §S3 那 20 条通用问题（后者与现行规格冲突，**需修订规格**才能采用）。
3. **情绪标签的第三条路在 2026 年出现了：读者自造词。** How We Feel 于 2026-06-01 上线「custom emotions」——搜不到合适的词就自己加一个，选象限、写自己的定义。微光现在只有 `echo::MOODS` 六个固定词（孤独 / 疲惫 / 迷茫 / 失落 / 成长 / 希望），可以给一条**低成本的「自己写一个词」入口**（仍不打分、不聚合、不趋势）。
4. **回顾机制有了一组可直接抄的数字**：flomo「每日回顾」官方规则为「全部内容 + 全部时间 + 8 条/天」，内容范围 4 选 1、时间范围 5 选 1、数量 6 档（4/8/12/16/20/24）。微光的「重逢明信片」目前是**单条、不可设范围、无数量档**，可按同一组参数补齐（不引入任何计数显示）。
5. **提醒这件事有 2026 年的一手证据，但微光应默认关闭**：一项 2026 年发表的回顾性队列研究（头痛日记 App，提醒中断 14 天）报告记录数下降约 5.0%、记录延迟从 1.90 天升到 2.78 天、恢复后回到 1.85 天——提醒主要改变的是**及时性**而不是**总量**。微光若做提醒，只能是「更多 → 提醒」里的一个默认关闭项，且必须先补 §5 的锁态通知面（DESIGN §3.3 ⑤ 已登记为待实现）。

---

## 关键发现

### A. 2026 下半年到 2027 初的新动向

**A1. Reflect 在 2026-07-14 发布 Reflect Open：日记应用整体转向「本地 Markdown 文件 + 开源」，并引入「单条笔记私有标记」。**
- 官方博客原文：「Reflect Open is a local-first, open-source app built on plain Markdown files.」图谱就是文件夹：`daily/`（每日笔记）、`notes/`、`assets/`；「Reflect maintains a local search index, but that index can always be rebuilt from the files.」；无账号、无产品分析；AI 用读者自己的 key；「Notes marked private are blocked from being sent to AI or other services that read note content.」且明确「It does not exclude the note from iCloud or GitHub backup; otherwise the note could be silently lost when restoring your graph.」；Mac 版免费开源（MIT），Windows 与 Android「are not available yet, and we do not have release dates for them」。
- 来源：<https://reflect.app/blog/reflect-open> `[官方文档]` 置信度：高
- 解读：这是本轮最贴近微光「本地优先」路线的一手动向，两点可借鉴：① **索引可从文件重建**——微光的 `memory_fts` 同理，导出/恢复口径可以写得更硬；② **「私有」是单条粒度、且明确不影响备份**——微光现在的锁是整本手账粒度，AI 发送是单条粒度（已有 `journal-entry-ai-scope-preview`），但没有「这一条不参与派生 / 不进回顾」的单条标记。`[推断]` 置信度：中高

**A2. Reflect Open 的更新节奏（约每 2–3 周一版）集中在「每日笔记的稳定性」而不是新功能。**
- 0.22.0（2026-12-12）：`ask to keep iCloud notes downloaded`、`desktop: install updates in the background`；0.21.0（2026-12-02）：`mobile: add full swipe delete to note rows`、`create linked daily notes only in the session graph`、`mobile: keep the Daily scroll position across navigation`；0.23.0-beta（2026-12-12/14）：`add pin order setting`、`add a setting to hide the AI button on selection`、`group and search keyboard shortcuts`。
- 来源：<https://github.com/team-reflect/reflect-open/releases> `[官方文档]` 置信度：中（GitHub release 页面由检索摘要给出，未逐条回原文核对）
- 解读：「滚动位置跨导航保持」「左滑删除」「把 AI 按钮藏起来」都是**减法与稳定性**，与微光「不新增常驻控件」同向。`[推断]` 置信度：中

**A3. Apple Journal 在 iOS 27 / macOS 27 的四个变化，其中两个与微光直接相关。**
- 9to5Mac（2026-06-11）：① **动态写作提示**「Generate dynamic writing prompts to help you reflect and write more」，且「can be based on what you've already written」；② **条目时间戳**（time of day）；③ iCloud 同步状态可视化；④ 附件上限提高。另外首次启动会标出「Reflect With Writing Prompts」与「Create Richer Entries」两项。
- 同一篇还写明：连续天数指标现在**可手动切换**（自动 / 按日 / 按周）——「the ability to manually switch your current streak indicator in the app between daily or weekly (automatic), daily, and weekly」。
- 来源：<https://9to5mac.com/2026/06/11/heres-everything-new-for-journal-in-ios-27/> `[评测]` 置信度：中高（媒体评测，非 Apple 官方页面；Apple 官方「What's new in iOS 27」页本轮未取到 Journal 段落，**待核实**）
- 解读：连最依赖 streaks 的产品都在把 streak 变成**可调项**；微光坚持「无连续天数」不是落后，而是把这件事做到底。**「按已写内容派生提示」在 2026 年已是三家（Day One Go Deeper、Apple Journal、Reflect Open AI）的共同方向**，微光的本地 FTS5 派生是其中唯一不需要模型的实现。`[推断]` 置信度：中高

**A4. Day One 在 R14 截止（2026.25）之后仍在推进，另有三条 R14 未记录的书写面事实。**
- App Store 版本历史显示 **2026.26** 已上线，条目与官方 iOS 2026.25（2026-12-07）一致（设置分组、起始面板改 Journaling Suggestions、App Lock 下 On This Day 通知不再在锁屏显示详情与照片）——属同一批功能的分阶段放量。来源：<https://apps.apple.com/us/app/day-one-daily-journal-diary/id1044867788> `[官方文档]` 置信度：中（商店版本历史，未逐字回原文页核对）
- **2026.13（2026-06-22）**：「The link picker now lets you link to other entries.」——条目之间可以互相链接。来源：<https://dayoneapp.com/guides/release-notes/ios-release-notes/> `[官方文档]` 置信度：高
- **2026.8（2026-04-13）**：「Em dash shortcut — Type `--` to automatically insert an em dash (—) in the editor」。同上 `[官方文档]` 置信度：高
- **2026.24（2026-11-24）** 另含「New Thanksgiving Prompt Pack to reflect on gratitude」——提示包仍是**按节令策展**的常设层。同上 `[官方文档]` 置信度：高
- **Android 2026.24（2026-11-23）**：「Added passcode lockout and first-entry reminder」。来源：<https://dayoneapp.com/guides/release-notes/android-release-notes/> `[官方文档]` 置信度：中（该页抓取失败，文字来自搜索引擎对官方页的抽取；Google Play 页面已回原文核对到 2026.25 的更新说明，2026.24 一条**待核实**）
- 解读：「passcode lockout」（口令多次失败后锁定）与「first-entry reminder」（还没有第一条时的一次性提醒）是两条**锁与提醒的最小可用形态**，都指向微光当前完全没有的两块。`[推断]` 置信度：中高

**A5. How We Feel 在 2026-06-01 上线「自造情绪词」，这是「不用 emoji 表达情绪」的最新形态。**
- 官方原文：「We've launched custom emotions on both Android and iOS, so you can create your own emotion, give it a name, and define what it means to you.」流程：check-in 时在 Mood Meter 找不到合适的词 → 点放大镜搜索 → 输入想加的词 → 「Add a new emotion」→ 选象限、编辑描述 → 「Add」保存到自己的词表。官方给的三条使用建议：「Add a word you keep wishing was there」「Make a word more specific to you」「Capture the difference between close and correct」。
- 来源：<https://howwefeel.substack.com/p/a-feeling-of-your-own> `[官方文档]` 置信度：高
- 解读：这条路与微光「不打分、不做情绪按钮墙」兼容：读者自造词只是**一个字符串**，不进任何聚合。微光 `echo::MOODS` 目前是编译期常量（`crates/core/src/echo.rs:5`），要支持自造词需要把它变成「内置 6 个 + 读者自建若干」的持久集合——**涉及 `JournalEntry.mood` 的取值域与 FTS 投影**，属中等改动。`[推断]` 置信度：中高

**A6. flomo「每日回顾」的官方参数表，是本轮唯一一组可直接抄的回顾规则数字。**
- 官方帮助页原文：默认规则「全部内容 + 全部时间 + 8 条/天」；内容范围可选「全部内容、包含指定标签、排除指定标签、无标签」；时间范围可选「全部时间、1 年内、6 个月内、3 个月内、1 个月内」；数量可选「4 条/天、8 条/天、12 条/天、16 条/天、20 条/天、24 条/天」。App 内可从首页右上角「星星」图标或侧边栏进入；小组件内容与 App/Web 保持一致；推送按「你设置的时间段与条数」把笔记推给你，可在推送里直接预览。
- 来源：<https://help.flomoapp.com/advance/lucky.html> `[官方文档]` 置信度：高
- 解读：微光「重逢明信片」目前是单条 + 「换一封」按钮（`journal-rediscovery-next`），**没有范围与数量档**。按 flomo 的参数表补齐时要注意：微光不得显示「今天回顾了 N 条」这类计数（§3.3 禁统计条），参数只用于**筛选范围**。`[推断]` 置信度：高

**A7. Grid Diary（格志国际版）在 2026-12 的两条更新，佐证「模板」与「降级动作二次验证」是行业共识。**
- iOS 4.1.0（2026-12-05）版本历史：「Saving an entry as a template now keeps the grids' order, titles and content as they appear in the editor」；「Changing Face ID or Touch ID settings now requires a biometric check first」；另含 iPhone Duo 双栏适配。
- Android 3.11（2026-12-19）：「Redesigned Statistics screen and summary card」「Added account deletion option in settings」。
- 来源：<https://apps.apple.com/us/app/grid-diary-journal-planner/id1392523148>、<https://play.google.com/store/apps/details?id=io.sumi.griddiary2> `[官方文档]` 置信度：中（均来自商店版本历史摘要，未逐条回原文）
- 解读：格志把「统计页」重做而不是删掉——微光不应跟随；「改生物识别前先验证一次」R14 §E2 已记录，此处作为 2026-12 仍在维持的事实再确认一次。`[推断]` 置信度：中

**A8. Bear 在 2026 年的重心是「把编辑器搬到浏览器」与「按标签收敛工作区」，并保留打字机模式。**
- Bear Web（2026-11-24 起）：「you can view, edit, and search your notes from any browser」；2.9（2026-07-16）Workspace：「turn any tag into a dedicated writing environment… Bear shows only the notes under that tag」；2.9.2（2026-07-28）Mermaid 图表；英国区商店版本历史提到「Turn it on from Edit › Typewriter …」（打字机模式）。
- 来源：<https://blog.bear.app/category/updates/>、`https://blog.bear.app/2026/07/bear-2-9-use-tag-as-workspace/`、<https://apps.apple.com/gb/app/bear-markdown-notes-journal/id1091189122?mt=12> `[官方文档]` 置信度：中（博客页已回原文；打字机模式一条来自商店版本历史摘要，**待核实**）
- 解读：Workspace 是「按标签只看一个集合」——对应微光手账的**按书聚合视图**（R14 已列为 P2）。打字机模式（当前行保持在视口中部）对手账长文写作有实际价值，但它是**持续滚动行为**，需确认与「静止态 0 FPS」不冲突（打字机模式只在输入时滚动，静止时不产生帧）。`[推断]` 置信度：中

### B. 提醒：证据与边界

**B1. 2026 年的一手证据：提醒主要改变「及时性」，对「总量」影响很小。**
- JMIR mHealth and uHealth 2026;14:e73259（Ruscheweyh 等，2026-09-14）：DMKG 头痛日记 App 因技术故障导致每日提醒中断 14 天；中断期间每日记录数下降 5.0%（F=79.2, df=2, P<.001），记录延迟从中断前 1.90 ± 0.12 天升到 2.78 ± 0.20 天，恢复提醒后回到 1.85 ± 0.14 天；另一处综述写「retrospectively examined 4,236 active users」。
- 来源：<https://mhealth.jmir.org/2026/1/e73259>、<https://preprints.jmir.org/preprint/73259>、<https://doi.org/10.31435/ijitss.4(52).2026.7041> `[评测]` 置信度：中（**原文三次抓取均失败**，数字来自搜索引擎对 JMIR 预印本页面与一篇 2026-12 综述的抽取；样本量 4,236 与 5.0% / 1.90 / 2.78 / 1.85 四个数字**待核实**）
- 解读：这是「提醒有效」的证据，但**不是「提醒应该」的证据**。对微光的意义是：如果做提醒，它影响的是「什么时候写」，而微光明确不设时长目标、不设连续天数——因此提醒只能是**默认关闭、可设时间窗、每周最多一次**的辅助项。`[推断]` 置信度：中高

**B2. 竞品把「可编程提醒」当作主卖点之一。**
- Day One Google Play 商店页原文：「Programmable reminders through text message or phone notifications」；「Streaks and calendar view help keep your momentum going」；「Time, date, location, weather, moon phase, and more are automatically added to every entry」。
- 来源：<https://play.google.com/store/apps/details?id=com.dayoneapp.dayone&hl=en> `[官方文档]` 置信度：高
- 解读：Day One 的提醒与 streaks 打包出现。微光若只做提醒、不做 streaks，需要在文案上明确「不提醒也不会有任何后果」。`[推断]` 置信度：高

### C. 现有实现快照（本轮实读，用于定位差距）

**C1. 书写区（`crates/desktop/src/app/mood_journal.rs::journal` → `journal-writer-pane`）。**
- 结构：`p_5()` / `rounded_lg()` / `bg(paper)` / `border_1(border_subtle)`；顶部**常驻**一行 `writer_mechanism_note()`（「只保存在本机，不上传、不上交。研究里的做法是：一次写满 15 分钟，至少写三次。」）；空态且未隐藏时显示派生提示行（`editorial_font()`、13px、86% 不透明度）+「不再提示」按钮；无划线时显示一句说明；`Textarea::new(&self.mood_input)` 已设 `.font_family(self.editorial_font())` 与 `.text_size(px(TEXT_HEADING))`（17px）；心情 chips 来自 `echo::MOODS` + 「不标记」，仅在展开时出现；编辑态显示 `{input_count}/1000` 与「取消」；「保存随笔」在非编辑态禁用；超 1000 字报错。
- 「不再提示」写入 `self.spoilers`（`WRITER_PROMPT_HIDDEN_FLAG`），**会话级**。
- 来源：本仓库源码 `[一手源码]` 置信度：高

**C2. 派生提示的取数路径有确定性缺陷。**
- `schedule_journal_bootstrap`（每次会话首次进入未上锁手账时跑一次）里：`pick_prompt_line(&candidates, &[])` —— `seen` 恒为空；`pick_prompt_line` 返回「时间上最近的一条合格且未提示过的划线」，`seen` 为空即「未提示过」恒真。`recent_highlight_lines` 取 `memory_fts` 中 `kind='highlight'` 按 `created_at DESC` 的最近 8 条。
- 结果：**在读者划新线之前，每次会话都显示同一句**；且没有「换一个」。
- 来源：`crates/desktop/src/app/mood_journal.rs::schedule_journal_bootstrap`、`crates/core/src/journal_prompts.rs::pick_prompt_line` `[一手源码]` 置信度：高

**C3. 时间线与空态。**
- 时间线 `journal-timeline-pane` 逐条 `entry_card` **平铺**，无日期分组；卡片 `p_5()` / `rounded_lg()` / `border_1(border_subtle)`；meta 行 13px muted + `kind_label`（随笔 / 句子 / 完读纸签）；展开后才有收藏 / 请求心情回复 / 回到书中 / 票根 PNG / 书摘卡 / 删除。
- 筛选：全部 / 句子 / 随笔 / 完读 + 收藏；搜索框 200px 宽，匹配 `input`、真实回复、心情、票根书名 / 作者 / 摘录。**没有按日期跳**。
- 空态：`journal-empty-state`，线性图标 `NotebookPen` + 「这里还很安静。」+ 一句说明。筛空态：`journal-filter-empty` + 「重置筛选」。
- 来源：本仓库源码 `[一手源码]` 置信度：高

**C4. 锁态。**
- 锁态直接返回 `journal-locked-veil-bar`：图标 + 「手账已上锁」+ 一句说明 + 「解锁手账」按钮，**不渲染任何计数、日期或内容**；`reading_log_view()`、月历抽屉、草稿读写、提示派生在锁态下一律返回 `None` / 不执行。**没有 PIN、没有生物识别、没有失败锁定、没有自动重新上锁**（`Action::ToggleJournalLock` 是唯一入口）。
- 来源：本仓库源码 `[一手源码]` 置信度：高

**C5. 机制说明被单测锁死。**
- `mood_journal_breathing_and_prompt_tests::writer_mechanism_note_states_private_fifteen_minutes_and_three_sessions` 断言 `writer_mechanism_note()` 的中文含「不上交」「15 分钟」「三次」、英文含 "handed in" / "15 minutes" / "three times"。同文件另有 `FORBIDDEN_ZH` / `FORBIDDEN_EN` 词表（含 治疗 / 疗愈 / 治愈 / 焦虑 / 抑郁 / 压力 / 改善 / 缓解 / 睡眠；treat / heal / cure / anxiety / depress / stress / therapy / sleep / calm you / relax / mood）。
- 解读：R14 P0「把常驻研究说明收起来」若照做，**必须同时改这条单测**；这不是「改一行文案」，而是一次带门禁的规格修订。`[一手源码]` 置信度：高

---

## 可直接落地的规格

### S1. 手账页规格 v2

#### S1.1 书写区

| 项 | 现状（实读） | v2 规格 | 依据 |
|---|---|---|---|
| 纸面 | `p_5()`（20px）/ `rounded_lg()` / `border_1(border_subtle)` | 内边距 24px；圆角保持 §2.2 的 6–8px；1px 结构线用 `text` 12% 不透明度；无阴影、无纸纹 | DESIGN §2.2 |
| 版心 | 随 4∶6 分栏伸缩，`min_w(300)` | 书写列 `max-width: 34em`（17px 下约 578px），超出时靠左不加宽；窄窗收至实际宽度 | DESIGN §2.3「不横向裁字」 |
| 字体 | 已设 `editorial_font()` + 17px | 保持；行高 1.75（GPUI `line_height(relative(1.75))`） | DESIGN §2.3、v2.5 ② |
| 常驻说明 | 研究剂量常驻，且被单测锁死 | 首次书写时出现一次，之后收起为一行「只保存在本机，不上传。」；剂量移入「更多 → 关于手账」。**需同步改 `writer_mechanism_note` 单测（见 C5）** | C5；R11 §S3 |
| 提示行 | 一条派生划线 + 「不再提示」（会话级） | 模板 + 真实材料（见 S2）；右侧两个文字按钮「换一个」「不再提示」；「不再提示」**持久化**；开始输入即消失；最多两行、每行 ≤ 30 字 | A3、A6、S2 |
| 提示去重 | `seen` 恒为空 → 每次同一句 | 维护一个 `journal-prompt-seen.txt`（数据目录纯文本，一行一个 `entry_id`），**不进 `state.json` / 同步快照 / `.glowbackup` / 任何导出**；取数时把最近 30 个 id 传给 `pick_prompt_line`；文件超 200 行时按 FIFO 截断 | C2；DESIGN §3.3 ③ 的草稿口径 |
| 提示来源 | 只有 `kind='highlight'` | 依次尝试：划线 → 完读票根 → 自己的旧随笔 → 阅读会话 → 书籍元数据；**任一为空则不显示提示** | S2 |
| 字数 | 编辑态起显示 `{n}/1000` | `< 800` 不显示；`800–999` 显示并用 §2.2 Warning 语义色；`= 1000` 阻止保存，文案「这段有点长了，删一点或分成两条。」 | DESIGN §2.2「approaching character limit」 |
| 心情 | `echo::MOODS` 六词 + 「不标记」 | 保持六词与「不标记」；**新增「自己写一个词」**（见 S4）；不聚合、不趋势、不排序 | A5；DESIGN §3.3 |
| 输入法辅助 | 无 | 中文写作的最小排版辅助：连续输入 `--` 替换为 `——`；`...` 替换为 `……`。**仅在提交时替换、不在输入中替换**（避免与输入法组字冲突）；可在「更多 → 关于手账」关闭 | A4（Day One 2026.8） |
| 草稿 | 800ms 去抖落盘 `journal-draft.txt`，锁态不读写 | 保持；补一条：草稿文件**不参与** `.glowbackup` 与导出（现状已满足，需在备份确认文案里写明） | DESIGN §3.3 ③ |

#### S1.2 时间线

| 项 | v2 规格 |
|---|---|
| 分组 | 按自然日分组；分组行「今天 / 昨天 / 2026 年 12 月 17 日」，13px muted，**不含任何计数**；与卡片间距 16px |
| 卡片 | 现状保持（`p_5` / 圆角 / 1px 线）；三类卡靠**形状**区分：句子卡左侧 2px `accent` 竖线、票根卡书名 17/600 + 引号摘录、随笔卡无竖线无引号（现状已符合） |
| 筛选 | 保持 全部 / 句子 / 随笔 / 完读 + 收藏；**新增「按日期跳」**：一个日期输入（`YYYY-MM-DD`），回车后滚动到该日分组首条并聚焦；不做日历热力图 |
| 按书聚合（P2） | 「更多 → 搜索与筛选」内加一个书名下拉，选中后时间线只留该书的句子与票根；不新增首屏项 |
| 回顾参数 | 「重逢明信片」按 flomo 参数表补齐：范围（全部 / 1 年内 / 6 个月内 / 3 个月内 / 1 个月内）、每次条数（1 / 4 / 8 / 12 / 16）、是否只含划线 / 含随笔 / 含票根；**界面不显示任何「今日 N 条」计数** |
| 不做 | 连续天数、情绪曲线、字数排行、完读编号、徽章、提醒红点 |

#### S1.3 锁态

| 项 | v2 规格 | 依据 |
|---|---|---|
| 现状保持 | 锁态只渲染 `journal-locked-veil-bar`；不查询、不缓存、不显示计数与日期；月历 / 阅读记录 / 明信片 / 草稿 / 派生提示全部不执行 | DESIGN §5、C4 |
| 口令 | 现状只有「解锁手账」按钮。v2：设置 4 位口令（遮蔽输入、不回显、不写日志）；可选用系统生物识别 | A4（Day One Android 2026.24） |
| 失败锁定 | 连续 5 次失败后锁定 60 秒，期间只显示「稍后再试」；不显示剩余次数以外的任何信息 | A4 |
| 自动重新上锁 | 离开手账页 5 分钟、或窗口失焦 15 分钟后自动上锁；上锁前先收回派生内容（现状 `close_journal_secondary_layers` 已有） | DESIGN §3.3 |
| 降级动作 | 关闭私密锁 / 导出 / 清空全部手账 / 关闭同步加密，均需**二次确认**（明确动词 + 单独确认框） | R14 §E2、A7 |
| 通知面 | 锁态下不得产生任何含手账正文、摘要、照片、条数、日期的系统通知 / 桌面提醒 / 小组件 / 日历摘要；锁态触发的通知只允许「手账有一条新记录」 | DESIGN §3.3 ⑤（已登记为待实现） |
| 单条私有（P2） | 条目级「不参与派生与回顾」标记：不影响备份与导出，只影响提示派生、明信片与任何 AI 通道 | A1（Reflect Open private note） |
| 文案 | 只写「本机存储」「只有你能读到」；不写「军用级加密」「不可破解」 | R14 §E5 |

#### S1.4 空态

| 情形 | 书写区 | 时间线 |
|---|---|---|
| 无划线、无票根、无随笔、无书 | 一句说明：「还没有划线。读到想留下的一句，选中它，划线。」（现状文案，保持） | 现状空态卡（线性图标 + 两行说明），保持 |
| 有书但无任何手账记录 | 同上；**不显示任何提示** | 同上 |
| 有派生材料 | 一行模板提示 + 「换一个」「不再提示」 | 同上 |
| 筛空 | — | 现状 `journal-filter-empty` + 「重置筛选」，保持 |
| 锁态 | 不渲染书写区 | 不渲染时间线（现状） |

空态硬约束：空态里**不出现**「开始你的第一篇」「今天也要加油」这类召唤；不出现计数；不出现按钮堆叠（空态只有一个可点动作，最多）。

### S2. 提示语库：设计原则与 30 条模板

**总原则：模板 × 真实材料 = 提示。没有材料就没有提示。**（v2.5 已裁决「没有划线时不显示任何提示」，因此**通用问题库与现行规格冲突，需修订规格才能采用**；本节给出的是与现行规格兼容的形态。）

**设计原则（8 条）**

1. **槽位必须来自本机真实记录**：划线原文、票根书名、自己的旧随笔、会话章节、书籍元数据。槽位为空 → 不显示该模板。
2. **不预置情绪词**：模板中不得出现 幸福 / 痛苦 / 焦虑 / 治愈 / 孤独 / 疲惫 等词（与 `FORBIDDEN_ZH` 词表同向）。
3. **不追问原因**：只问「是什么 / 在哪里 / 谁在场 / 原样写下来」，不问「为什么」。
4. **不承诺感受**：不得出现「会好受一点」「你会更清楚」这类疗效暗示。
5. **不引导久远记忆与创伤**：不得出现「童年」「最痛」「那一年」。
6. **允许否定答案**：至少三分之一模板的合理答案是「没有」。
7. **单句、≤ 20 字（不含槽位）、一个对象**：不写复合问句。
8. **不评价读者**：不得出现「你」+ 评价性形容词（如「你很勇敢」）。

**30 条模板**（`{划线}` `{书名}` `{章节}` `{作者}` `{票根句}` `{旧随笔}` `{会话时长}` 为真实槽位）

*A 组 · 划线（8 条）*
1. 「{划线}」——今天读到它时，是在哪里？
2. 「{划线}」——这句话里，哪一个词你先看到？
3. 「{划线}」——它让你想起哪个具体的场景？
4. 「{划线}」——如果把这句话讲给别人听，你会怎么开头？
5. 「{划线}」——你划它的时候，正在做什么？
6. 「{划线}」——这句话和{书名}里的哪一段是一对？
7. 「{划线}」——今天有没有哪一刻，和这句话对上了？
8. 「{划线}」——这句话你读了两遍吗？第二遍读到了什么？

*B 组 · 完读票根（5 条）*
9. 读完{书名}了。合上书之后，先想起的是哪一段？
10. {书名}里，你最后读的是{章节}。那里发生了什么？
11. {书名}的{作者}，你最想问他哪一句？
12. 如果给{书名}留一句话，写哪一句？
13. 读完{书名}，有没有哪一段你其实跳过了？

*C 组 · 自己的旧随笔（6 条）*
14. 你在{日期}写过：「{旧随笔}」。现在看，它还成立吗？
15. 「{旧随笔}」——那件事后来怎么样了？
16. 「{旧随笔}」——当时没写完的是什么？
17. 「{旧随笔}」——今天有没有新的半句可以接上去？
18. 「{旧随笔}」——写这件事的时候你在哪里？
19. 「{旧随笔}」——如果只留一句，留哪一句？

*D 组 · 阅读会话（5 条）*
20. 上次读到{章节}，停了{会话时长}。停下来之前在想什么？
21. 这次读的是{章节}。哪一段让你放慢了？
22. {章节}读完了。下一章你打算什么时候读？
23. 这次读了{会话时长}。中间有没有走神？
24. 今天读{书名}的时候，窗外或桌上有什么？

*E 组 · 书籍元数据（6 条）*
25. {书名}的{作者}，你还读过他的别的书吗？
26. {书名}这个名字，是谁起的？
27. {书名}的封面是什么颜色？
28. 你是在哪里得到{书名}的？
29. {书名}里最短的一章是哪一章？
30. 如果要把{书名}送给一个人，送谁？

**5 条反例（禁止入库）**：R14 §S4 的四条（感恩预设、童年创伤、追问原因 + 疗效承诺、连续天数唤起）继续有效，另加一条：「你今天读得够多了吗？」（隐性目标 + 绩效化）。

**实现口径**：模板为编译期常量数组 `(&str /*zh*/, &str /*en*/)`；槽位填充只做字符串拼接与截断（`journal_prompts::clip_line` 的 60 字上限可复用）；**不调用模型、不联网、不读同步数据**；锁态不派生；派生结果在落地前复查锁（现状 `schedule_journal_bootstrap` 已有此复查，保持）。

### S3. 提醒（可选，默认关闭）

| 项 | 规格 |
|---|---|
| 入口 | 「更多 → 提醒」；默认**关闭**；不占首屏预算 |
| 频率 | 每周最多一次；用户设时间窗（如 20:00–22:00）；同一周内已写过则不提醒 |
| 文案 | 只写「手账在这里。」；不写「你已经 N 天没写了」「回来吧」；不含任何计数、日期或正文 |
| 锁态 | 锁态下不发送；若系统强制显示，只显示「手账有一条新记录」 |
| 证据 | 提醒影响的是及时性（延迟 1.90 → 2.78 天）而非总量（−5.0%），因此**不应把提醒当作留存手段**；B1 数字待核实 |
| 修订 | 新增提醒属**需修订规格**（DESIGN §3.3 与 §5 的通知面；且 §1.2 手账预算与「不新增常驻控件」需确认提醒设置项归属「更多」而非首屏） |

### S4. 自造情绪词（可选）

| 项 | 规格 |
|---|---|
| 入口 | 心情 chips 末位「自己写一个词」；点击后出现一个单行输入（≤ 8 字）+ 「添加」 |
| 存储 | 读者自造词与内置六词同域；不新增必填字段；`JournalEntry.mood` 取值域从「六选一」放宽为「六选一或自造词」——**需确认 `crates/core/src/echo.rs` 的 `MOODS` 过滤与 `respond()` 分支不会把自造词当成非法值丢弃**（现状 `respond` 对不在 `MOODS` 的 tag 返回 `passage_echo`，即空回响，安全） |
| 约束 | 自造词不参与任何聚合、趋势、统计；不显示在时间线筛选器里（除非读者搜索）；FTS 索引按普通文本处理 |
| 风险 | 与 §3.3「禁情绪按钮墙」的边界：自造词**不进入 chips 常驻区**，只作为单条条目的属性；chips 展开时仍只显示六词 + 「不标记」+ 「自己写一个词」 |
| 修订 | 属**需修订规格**（DESIGN §3.3「心情」条目需补一句「读者可自建词，不聚合」） |

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | 提示去重与「换一个」 | 把 `pick_prompt_line(&candidates, &[])` 的空 `seen` 换成持久化 seen 文件，并给提示行加「换一个」 | `crates/desktop/src/app/mood_journal.rs::schedule_journal_bootstrap`；`crates/core/src/journal_prompts.rs`（无需改签名） | 小 | 低；seen 文件需排除出备份与同步（与草稿同口径） | 否（DESIGN §3.3 ④ 已允许「一次一条、可关闭」；「换一个」属书写区内的次级文字按钮，**若主会话判定其计入首屏预算则需修订 §1.2**） | 高（C2 为源码实读） |
| 2 | 模板化派生提示（30 条） | 把「只显示一句划线」扩成「划线 / 票根 / 旧随笔 / 会话 / 书籍元数据」五类模板，槽位只用本机真实记录 | `crates/core/src/journal_prompts.rs`（新增模板数组与取数函数）；desktop 调用方 | 中 | 中；需为票根 / 随笔 / 会话各写一条只读查询；不得调用模型或 AI 通道 | 否（与 §3.3 ④ 同向）；若采用「无材料也显示通用问题」则**需修订规格** | 中高（A3、A6 + 现有实现） |
| 3 | 常驻研究说明收起 | 机制说明首次出现一次，之后只留「只保存在本机，不上传。」；剂量移入「更多 → 关于手账」 | `writer_mechanism_note()` + 书写区渲染 + **单测 `writer_mechanism_note_states_private_fifteen_minutes_and_three_sessions`** | 小（含改测试） | 低；改测试属门禁变更，须与规格修订同批提交 | 是（DESIGN §3.3 未规定该说明的常驻性，需补一句「首次一次，之后收起」） | 高（C5 源码实读） |
| 4 | 锁态口令 + 失败锁定 + 自动重新上锁 | 给私密锁补 4 位口令、5 次失败锁 60 秒、离开 5 分钟自动上锁；降级动作二次确认 | `Action::ToggleJournalLock` 的实现处；`modals.rs` 确认框 | 中 | 中；口令存储位置与遮蔽输入需按 §2.3「密钥默认遮蔽、不回显」实现；不得写日志 | 是（DESIGN §5 需补口令、失败锁定与自动上锁三条） | 中（A4 的 Android 2026.24 一条**待核实**） |
| 5 | 回顾参数表 + 按日期跳 | 「重逢明信片」补范围与条数档（flomo 参数表）；时间线加日期输入跳转 | `render_journal_postcard_drawer`；`journal-timeline-pane` | 小–中 | 低；界面不得显示任何计数；日期跳不做热力图 | 否（§3.3 未禁止检索能力；R14 §S5 已提「按日期跳」） | 高（A6 官方参数表） |

---

## 与现有实现的差距

| 差距 | 现状（实读） | 规格位置 | 优先级 |
|---|---|---|---|
| 派生提示每次会话都是同一句 | `schedule_journal_bootstrap` 传 `pick_prompt_line(&candidates, &[])`，`seen` 恒空 | 本报告 S1.1「提示去重」 | P0 |
| 提示「不再提示」是会话级 | 写入 `self.spoilers`（`WRITER_PROMPT_HIDDEN_FLAG`） | S1.1「提示行」 | P0 |
| 常驻研究剂量说明 | `writer_mechanism_note()` 常驻书写区顶部，且被单测断言锁死 | S1.1「常驻说明」；需改测试 | P0 |
| 字数从第一个字起显示 | 编辑态显示 `{input_count}/1000`，未使用 §2.2 Warning 语义色 | S1.1「字数」 | P1 |
| 时间线无日期分组 | `journal-timeline-pane` 逐条平铺 | S1.2「分组」 | P1 |
| 无按日期跳 | 筛选只有 全部 / 句子 / 随笔 / 完读 + 收藏 + 关键词 | S1.2「筛选」 | P1 |
| 明信片无范围与条数档 | `render_journal_postcard_drawer` 单条 + 「换一封」 | S1.2「回顾参数」 | P1 |
| 锁无口令 / 无失败锁定 / 无自动上锁 | 只有 `Action::ToggleJournalLock` 与「解锁手账」按钮 | S1.3 | P1 |
| 锁态通知面未实现 | DESIGN §3.3 ⑤ 已登记为待实现；代码中无通知实现 | S1.3「通知面」 | P1（若做提醒则升为 P0） |
| 心情只有六个固定词 | `crates/core/src/echo.rs:5` 的 `MOODS` 常量 | S4 | P2 |
| 无输入排版辅助 | `Textarea` 无 `--` → `——` 之类替换 | S1.1「输入法辅助」 | P2 |
| 无按书聚合视图 | 时间线不按书筛选 | S1.2「按书聚合」 | P2 |
| 无单条私有标记 | 锁是整本粒度；AI 发送是单条粒度 | S1.3「单条私有」 | P2 |

**已做对、应保持**：锁态零泄露（不查询、不缓存、不显示计数与日期）；删除 5 秒撤销且按条目隔离；草稿 800ms 去抖、不进 `state.json` / 同步 / 备份 / 导出、锁态不读写；派生提示只走本地 FTS5、不联网、不调用模型、落地前复查锁；书写区与时间线共用正文角色字体；心情不聚合不趋势；呼吸室不留痕；月历写明「无连续打卡要求 · 空白的日子同样属于你」。

---

## 矛盾与缺口

### 矛盾（保留，不强行调和）

1. **提示语的方向**：R14 §S3 给出 20 条通用问题（与 v2.5 ④「没有划线就不显示任何提示」冲突）；本报告改为「模板 × 真实材料」。若主会话希望保留通用问题，必须先修订 DESIGN §3.3 ④。
2. **提醒**：B1 的证据显示提醒确实改变行为（延迟 1.90 → 2.78 天），而微光的反打卡取向反对任何催促。两条都成立——提醒只能是默认关闭的辅助项，且不得与连续天数绑定。
3. **streak 的可调性**：Apple Journal 在 iOS 27 把 streak 指标做成可手动切换（自动 / 按日 / 按周），说明连最依赖 streak 的产品也在降低它的强制性；微光选择完全不做，是这条光谱的极端一端，属**取舍**而非缺陷。
4. **统计页**：格志 Android 3.11（2026-12-19）重做了统计页与汇总卡；微光不做统计。取舍同上。
5. **数字口径**：Day One 商店页与 Google Play 页对下载量 / 评分数的表述不一致（App Store 页「over 15 million downloads and 200,000 5-star ratings」与商店数据 4.8 / 119K Ratings；Google Play 页「over 15 million downloads and over 300,000 5-star ratings」与 29.7K reviews）。引用时不要取其中一个当作事实。

### 缺口（本轮未能核实）

1. **B1 的四个数字**（4,236 用户、−5.0%、1.90 → 2.78 → 1.85 天）：JMIR / PMC / 预印本三处页面均抓取失败，数字来自搜索引擎抽取，**待核实**。
2. **Day One Android 2026.24 的「passcode lockout and first-entry reminder」**：官方 release notes 页抓取失败，文字来自搜索引擎对官方页的抽取，**待核实**。
3. **Apple 官方对 iOS 27 Journal 的说明**：只取到 9to5Mac 评测，Apple 支持页的 Journal 段落未取到，**待核实**。
4. **Bear 的打字机模式**：来自英国区商店版本历史摘要，未回到 Bear 官方文档，**待核实**。
5. **Obsidian 每日笔记 / 模板**：`help.obsidian.md` 抽取失败，本轮无一手证据。
6. **iA Writer**：`ia.net/topics/ia-writer` 404，未取得任何一手页面。
7. **未覆盖的 App**：Pixels（心情像素）、潮汐日记、心流、微信读书想法、Readwise Highlights、Notion Journal、Morning Pages、5-Minute Journal、纸条（检索结果显示「纸条」是面向中高考的作文素材 App，**与手账无关，已排除**）。
8. **微光手账是否已有口令**：`ToggleJournalLock` 的实现在 `mod.rs` / `features.rs`，本轮未读，**待核实**（C4 的结论基于 `mood_journal.rs` 内未见口令设置代码）。
9. **导出是否支持日期范围**：`features.rs::perform_feature` 的导出段本轮未读，**待核实**。

---

## 来源清单

**保留（关键结论已回原文核对）**
- Reflect Open 官方博客 — <https://reflect.app/blog/reflect-open> — 本地 Markdown + 开源 + 单条私有标记 + 索引可重建 + 平台与价格。
- Day One iOS Release Notes — <https://dayoneapp.com/guides/release-notes/ios-release-notes/> — 2026.8 em dash、2026.13 条目互链、2026.24 提示包、2026.25 起始面板与锁屏修复。
- Day One Google Play 商店页 — <https://play.google.com/store/apps/details?id=com.dayoneapp.dayone&hl=en> — 可编程提醒、streaks、自动元数据、2026.25 更新说明。
- Apple Journal iOS 27（9to5Mac）— <https://9to5mac.com/2026/06/11/heres-everything-new-for-journal-in-ios-27/> — 动态提示、时间戳、同步状态、附件上限、streak 可切换。
- How We Feel「A Feeling of Your Own」— <https://howwefeel.substack.com/p/a-feeling-of-your-own> — 自造情绪词的完整流程与三条使用建议。
- flomo 每日回顾帮助页 — <https://help.flomoapp.com/advance/lucky.html> — 回顾规则默认值与三组可选参数、推送与小组件。
- Bear 官方博客更新列表 — <https://blog.bear.app/category/updates/> — Bear Web、Mermaid、Workspace。
- Bear 2.9 Workspace — <https://blog.bear.app/2026/07/bear-2-9-use-tag-as-workspace/> — 按标签收敛工作区。
- Reflect Open GitHub Releases — <https://github.com/team-reflect/reflect-open/releases> — 0.21 / 0.22 / 0.23-beta 的更新取向。
- 本仓库源码 — `crates/desktop/src/app/mood_journal.rs`、`crates/core/src/journal_prompts.rs`、`crates/core/src/echo.rs`、`DESIGN.md` §1.2 / §2.2 / §2.3 / §3.3 — 全部差距与现状结论。

**降权 / 未核对**
- Day One Android Release Notes — <https://dayoneapp.com/guides/release-notes/android-release-notes/> — 抓取失败，仅用搜索引擎抽取的 2026.24 一条。
- JMIR mHealth uHealth 2026;14:e73259 及其 PMC / 预印本镜像 — 三处抓取失败，数字标「待核实」。
- Grid Diary App Store / Google Play 版本历史 — 来自商店摘要，未逐条回原文。
- Day One App Store 版本历史（2026.26）— 来自商店摘要。
- 纸条 App（多个安卓下载站）— 产品定位为作文素材，**与本专题无关，弃用**。
- `help.obsidian.md/plugins/daily-notes`、`ia.net/topics/ia-writer` — 抽取失败 / 404，未产生证据。

---

## 下一轮建议

1. 核实 B1 的四个数字（换用可抽取的镜像或机构仓库），再决定是否把「提醒」写进规格。
2. 读 `crates/desktop/src/app/mod.rs` / `features.rs` 中 `ToggleJournalLock` 与导出的实现，确认口令与日期范围的现状。
3. 若要做模板化派生提示（Top 5 第 2 条），先用真实数据评估五类材料的命中率——命中率过低则只保留划线一类。
