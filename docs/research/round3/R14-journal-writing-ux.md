# R14 · 手账 / 情绪日记 / 表达性写作的界面与交互（2026 第三轮增量）

> 调研时间：2026-12-19（相对 `docs/research/round2/R11-healing-psychology.md` 的 2026-12-18 为增量）。
> 口径：只读代码与既有文档；本轮**不重复** R11 已给出的心理学证据（Frattaroli 调节变量、6 次/分呼吸、睡前屏幕、反打卡），只补**产品事实、界面细节、可落地规格**。
> 证据类型：`[官方文档]`（产品官方页面 / 官方更新日志 / App Store 页面 / 官方支持文档）、`[一手源码]`（本仓库代码）、`[评测]`、`[社区反馈]`（应用商店用户评价原文）、`[推断]`（研究者判断）。
> **检索限制（如实记录）**：Exa 免费额度多次 429，本轮多组 `web_search` 查询失败（Reflectly / Presently / Pixels / 情绪词表 / 书写面排版评测等）；`howwefeel.org`、`presently.app`、`thefiveminutejournal.com`、`help.obsidian.md`、`ia.net/topics/typography` 抓取失败（无法抽取正文 / 404）；`support.apple.com` 部分页面 429。关键结论均已回到官方页面原文核对，未核对的一律标「待核实」。

---

## 摘要（5 条可执行）

1. **书写区目前没有指定字体族**：`mood_journal.rs` 的 `writer_pane` 只给 `Textarea` 设了 `aria_label` 与 `w_full()`，没有 `font_family`；而时间线卡片正文用的是 `self.editorial_font()`。结果是「写的时候」和「回看的时候」不是同一种字。P0，改一行即可对齐 §2.3 的正文角色。
2. **草稿不落盘**：草稿只活在 `self.mood_input` 内存里，关闭窗口即丢。Day One 在 2026.24（2026-11-24）明确把「每隔几秒自动保存」当作新功能发布。这是手账最廉价也最被低估的「人性化」。P0。
3. **提示语要从「通用问题」转向「你手边的材料」**：Day One 在 2026.25（2026-12-07）把新建条目的起始面板从 **Prompts 改成 Journaling Suggestions**（由照片、地点、活动派生的具体建议），并保留 Prompt Packs 作为可整体关闭的独立层。微光的对应物不是 AI，而是**本地 FTS5 里你昨天划的那一句**——派生提示不需要模型、不出本机、不预写安慰。
4. **「治愈感」在用户评价里高度集中在两件事：被回应、被保密。** Rosebud 的商店评价大量出现「比我的治疗师好」「比看医生便宜」；Day One 的商店页引用 NYT「一个完全私密的数字空间，几乎是神圣的」。前者是微光**必须拒绝**的路线（伪治疗），后者是微光**已经具备但没有说出口**的资产。
5. **锁态泄露面比现有规格多一处**：Day One 2026.25 的修复项写明「开启 App Lock 后，On This Day 通知不再在锁屏显示条目详情与照片」。微光 §5 只覆盖「页面 / 命令面板 / 抽屉 / 导出」，**没有覆盖系统通知、桌面小组件与日历摘要**。P0 补规格。

---

## 关键发现

### A. 书写区形态：纸张、字体、计数、占位

**A1. Day One 在 2026 年下半年连续三次改动书写面本身，可作为「书写区该改什么」的官方路线图。**
- 2026.22（2026-10-23）：**「Add color to your writing with text and highlight colors」**（正文与高亮颜色）。
- 2026.21（2026-10-12）：**「Journal themes now color the banner above your entries」**（日记主题给条目上方的横幅上色）。
- 2026.19（2026-09-14）：**「Refreshed the entry editor header on iOS 26」**；2026.15（2026-07-20）新增 Journal Collections、Journal Themes、**重新设计的搜索（即输即显 + 改进筛选）**。
- 2026.24（2026-11-24）：**「Your writing now saves automatically every few seconds」**。
- 2026.23（2026-11-10）：标签选择器可按名称 / 最常用 / 最近使用排序。
- 来源：<https://dayoneapp.com/guides/release-notes/ios-release-notes/> `[官方文档]` 置信度：高
- 解读：Day One 把「写作体验」拆成**颜色（表达）→ 主题（归属）→ 自动保存（安全）→ 标签排序（回找）**四件事，没有一件是「加统计」。`[推断]` 置信度：中高

**A2. Day One 明确承认「空白页」是产品要解决的问题，但把解法分成三层，且都可整体关闭。**
- Prompt Packs（iOS 2025.17+ / Android 2025.19+ / Web 2026.7.9+）：按主题分组的提示集，**每月发布新包**；每包有进度条；可指定到某本日记（该包继承该日记的颜色）；**暂不支持用户自建提示包**；移动端仅英文，需在设置里手动开启；**可在设置里整体关掉 Prompts 标签页**。
- Go Deeper（Gold 订阅）：**根据你当前这一条已写内容动态生成提示**，空条目给起步提示；点一条即作为小标题插入到条目末尾；刷新会新增一页且保留旧页；Web 端快捷键 `Alt+D` 打开、`Alt+1/2/3` 直接选第 1/2/3 条；支持 Apple Intelligence 的机型可**完全在设备上生成**；Mac 版「即将支持」。
- Journaling Suggestions（iPhone 2023.25+ / iOS 17.2+）：接入 **Apple Suggestions API**，由照片、地点、联系人、健身、音乐与播客派生；Day One 声明第三方应用**在你选中某条建议并选择分享之前拿不到数据**；可在 iOS 设置里全局关闭。
- 来源：<https://dayoneapp.com/guides/tips-and-tutorials/prompt-packs/>、<https://dayoneapp.com/guides/ai-features/go-deeper/>、<https://dayoneapp.com/features/journaling-suggestions/> `[官方文档]` 置信度：高
- 解读：**「提示」在 2026 年的主流做法已经不是一句问句，而是一个可关闭的层 + 一条派生链**。微光目前只有 3 条静态提示、且「不再提示」是会话级（存在 `spoilers` 里，重启即恢复）。`[推断]` 置信度：高

**A3. Apple Journal 的书写面强调「附件嵌在文字之间」与「手写」，并把提示放到锁屏小组件上。**
- 商店页原文：「Customize the layout by placing attachments seamlessly within the text you write」「Get creative and express yourself with lettering, sketches, and doodles using your finger, or Apple Pencil on iPad… entries in your own handwriting」「Record your voice directly into your journal and have it transcribed automatically」「Add a widget to your Home Screen or Lock Screen that shows your current streak at a glance or presents writing prompts that change throughout the day」。
- 评分 4.8 / 356K 评分；要求 iOS 17.2+；「Get inspired to keep writing by asking for prompts tailored to the contents of your entry」。
- 来源：<https://apps.apple.com/us/app/journal/id6447391597> `[官方文档]` 置信度：高
- 解读：Apple 也做「按你已写内容定制提示」，与 Day One Go Deeper 同向。微光若做派生提示，应**只用本地检索、不调用模型**，以保持与 §5「真实来源优先」「不上传」的边界。`[推断]` 置信度：中高

**A4. 中文日记产品的书写面：字体可选 + Markdown 双栏预览 + 贴纸，是被验证过的组合。**
- 爱范儿评测（2021-02-06）：格志在书写端加入**仓耳今楷**字体（「不论是阅读还是编辑，仓耳今楷都有着不错的体验」），编辑器为「左侧输入框、右侧预览框」的 Markdown 分栏；支持 iPadOS 14「随手写」；「写日记不是竞速比赛，更像是一场马拉松」。
- 来源：<https://www.ifanr.com/app/1399745> `[评测]` 置信度：中（2021 年评测，字体与分栏为当时事实；2026 年是否仍默认分栏**待核实**）
- 格志 App Store（版本 4.1.0，12 月 5 日）：「增强版 Markdown：简单但强大，所见即所得」「贴纸和标签」「多日记本」「日/周/月/年时间线」；4.7 / 5271 个评分；月费 ¥28、年费 ¥168；要求 iOS 26.0+。
- 来源：<https://apps.apple.com/cn/app/id1392523148> `[官方文档]` 置信度：高

**A5. 微光书写区当前实现（本次快照实读）。**
- `crates/desktop/src/app/mood_journal.rs` 的 `ReadingApp::journal` → `writer_pane`：`p_5()`、`rounded_lg()`、`bg(t.paper)`、`border_1(border_subtle)`；顶部**常驻**一行 `TEXT_SM` 机制说明（`writer_mechanism_note()`：「只保存在本机，不上传、不上交。研究里的做法是：一次写满 15 分钟，至少写三次。」）；空态时显示 `writer_prompt(self.store.state.journal.len())`（**按已有条目数轮换**，共 3 条）与「不再提示」；`Textarea::new(&self.mood_input).aria_label(...).w_full()`——**未设 `font_family`、未设 placeholder**；心情 chips 来自 `echo::MOODS` + 「不标记」，仅在编辑 / 已选 / 展开时出现；编辑态显示 `{input_count}/1000` 与「取消」；「保存随笔」在 `!is_editing` 时禁用；超 1000 字报错。
- 来源：本仓库源码 `[一手源码]` 置信度：高（行号以本次快照为准；`Textarea` 是否在其他文件被统一设置字体**待核实**）
- 解读：三条可直接改进的点——①字体族缺失；②**常驻的研究说明本身就是噪音**（把论文剂量写给用户看，等于把「一次 15 分钟」变成隐性目标，与 R11 §S3「不设时长目标」自相矛盾）；③`n/1000` 从第一个字就显示，是一条持续滚动的绩效数字。`[推断]` 置信度：高

### B. 提示语：写法、轮换、避免「预写鸡汤」

**B1. Stoic 的提示语是「一周一个主题 + 每天一个问题」，且问题写得具体、有对象、可拒绝。**
官方站点「Today in Stoic」当周（2026-12-21 至 12-27）主题为 *On It's Oh So Quiet*，导语一句：「This week, we'll make some room for quiet and find out what we need from it.」七个问题原文：
1. Where do you look for quiet at this time of year?
2. What does your favourite kind of quiet feel like?
3. What are you ready to let go quiet for a while?
4. What's your earliest memory of a truly peaceful moment?
5. What do you wish people would stop asking you at this time of year?
6. Is it easy for you to be quiet with other people?
7. What would the quietest version of you be like?
- 来源：<https://www.stoicroutine.com/> `[官方文档]` 置信度：高
- 解读：可复制的写法特征——**单句、≤ 15 词、指向具体时间或场景（「at this time of year」）、允许否定答案（第 5、6 条）、不承诺感受**。第 4 条涉及早期记忆，属 R11 提示的「不要引导回忆久远事件」边界，微光的提示库应排除此类。`[推断]` 置信度：中高

**B2. Stoic 把「内容由真人写、插画手绘、不用 AI 图」当作公开卖点。**
官网原文：「All content in the app is written or selected by a real person. Our illustrations are hand drawn on iPad… No stock art and no AI images.」同时官网写「Journaling is one of the most studied habits for the mind. Here is what researchers found.」——**但该段在抓取到的页面里没有任何引用或数据**（疑为脚本渲染）。
- 来源：<https://www.stoicroutine.com/> `[官方文档]` 置信度：高（表述）／**缺口**（研究引用未取到）
- 解读：「真人写」在 2026 年是可差异化的信任信号；微光若把提示语写成「人工撰写、每条都指向具体动作」，比「AI 生成提示」更符合定位。`[推断]` 置信度：中

**B3. 固定提示会导致「千篇一律」，这是有十年历史的产品教训。**
少数派 2016-07-21 记录格志 4.0 的更新动机原文：「因为格志固定的引导问题，时间一长，每天的感想多多少少可能变得『千篇一律』，甚至经常遇到自己不感兴趣、并没有什么好说的问题。」4.0 的解法是**多模板 + 自定义提示库**（可自己加「今天司考复习得怎么样」这类专属问题）+ 统计。
- 来源：<https://go-post.sspai.com/post/34881> `[评测]` 置信度：高（对动机表述）／中（对解法效果的推广）
- 解读：微光只有 3 条提示且按条目数轮换，等于把「千篇一律」的风险放大到 1/3 命中率。`[推断]` 置信度：高

**B4. 中文提示库的可参考形态（社区整理，非官方）**：格志提示库按年 / 月 / 周 / 日四档组织，日维度例句如「今天我最有感触的是谁的什么行为/话语？」「今天让我幸福/感动/痛苦/恐惧的人/事/物是什么？」「从更广的层面来看，什么事情并非真的那么重要？」。
- 来源：<https://www.ixiqin.com/2022/11/23/tzu-chis-prompt-library/> `[社区反馈]` 置信度：中（作者自述为摘录，2022 年内容，未与格志当前版本核对）
- 解读：这类问题**预设了情绪分类**（「幸福/感动/痛苦/恐惧」四选一），正是 R11 反对的准评估。微光提示语应避免在问题里预置情绪词。`[推断]` 置信度：中高

**B5. 对话式日记（AI 追问）已是主流形态，且明确以「你的话仍是你的话」为卖点。**
Day One Daily Chat（2026-03-30 发布，Gold）：以对话代替空白页，追问示例「How did that make you feel?」「What stood out about that moment?」；生成条目「reflects your words, your tone, and your mood」；含 Voice Mode；**Memory 系统**会抽取人物、地点、兴趣并用于后续对话，声明与条目同样端到端加密；**默认完全 opt-in**，声明内容仅临时处理、不存储、不用于训练。
- 来源：<https://dayoneapp.com/blog/introducing-daily-chat/> `[官方文档]` 置信度：高
- 解读：这是微光**明确不做**的方向（§5「不得代读者发言」），但它的追问句式值得注意：**追问具体瞬间，而不是追问原因**。`[推断]` 置信度：中高

### C. 情绪记录如何不变成「打分」

**C1. 两个官方做法方向相反，且都自称有科学依据。**
- **Apple Journal（打分 + 词）**：三步——①「Drag the slider to indicate how you're feeling」②「Tap any words that describe how you're feeling, swipe up to see more words」③「Tap any words that describe what's having the biggest impact on you」；可写入健康（State of Mind + Mindful Minutes）。
  来源：<https://support.apple.com/guide/iphone/journal-for-your-wellbeing-iph7b79617d5/ios> `[官方文档]` 置信度：高
- **How We Feel（先找词）**：免费、非营利、与耶鲁大学情绪智力中心及 Marc Brackett 的工作相关；「help people find the right word to describe how they feel」；策略为 1 分钟视频（Change Your Thinking / Move Your Body / Be Mindful / Reach Out）；**数据默认只在本机**，除非用户 opt-in 发送匿名 check-in 用于研究；4.9 / 31K 评分；版本 1.17.18（12 月 8 日）；仅 iPhone，iOS 17+。
  来源：<https://apps.apple.com/us/app/how-we-feel/id1562706384> `[官方文档]` 置信度：高（**其情绪词表的具体结构本轮未取到，待核实**）
- 解读：微光已选「不打分」（§3.3 禁情绪按钮墙、光谱平铺），与 How We Feel 同侧；但微光仍是**固定 6 个心情标签**（`echo::MOODS`），比「找词」更粗。**不建议扩到 100 词**（会变成词表测验），建议改为「不选也可以、选了只用于检索」。`[推断]` 置信度：中

**C2. 贴纸 / 天气 / 物件是「非打分」情绪载体的三种成熟做法。**
- 格志：「用贴纸表达你的心情」（App Store 原文），并有天气与心情统计（4.0 起）。
- Grid Diary（国际版）：Stickers「Express your mood with stickers」；Markdown 编辑器；深色主题；密码锁；导出 PDF / MD / JPG；$2.99/月、$22.99/年（3 天 / 14 天试用）。
  来源：<https://griddiaryapp.com/> `[官方文档]` 置信度：高
- Day One：每条自动附加时间、日期、天气、月相（App Store 原文「Time, date, weather, moon phase, and more are automatically added to every entry」）。
  来源：<https://apps.apple.com/us/app/day-one-journal-private-diary/id1044867788> `[官方文档]` 置信度：高
- 解读：微光的一条手账目前只有 `created_at` 与可选心情，**没有天气、没有月相**。天气是最轻的「不打分情绪载体」，且不需要用户输入；但需要定位或联网，与本地优先冲突。**建议只做「月相」（可离线计算）**，且仅作为条目抬头的一枚静态小字，不做统计。`[推断]` 置信度：中（月相算法未核实，属可离线计算的常识性判断）

**C3. Stoic 把呼吸练习与心情 check-in 都写进时间线，并在条目上显示「02:00 · 8 breaths」。**
官网示例时间线：`Evening Reflection 9:12 PM`（问题 + 回答 + 标签 grateful / rested +2）、`Feeling good 6:40 PM · Mood check in`、`Box Breathing 2:15 PM · 02:00 8 breaths`；另有 `DECEMBER INSIGHTS · Calmer evenings, better sleep · 24 entries · Good mood · 7h 40m` 与 `7 day streak`。
- 来源：<https://www.stoicroutine.com/> `[官方文档]` 置信度：高
- 解读：这是「把练习变成可回望的记录」的路线，与微光「呼吸室不留痕」相反。微光应保持不留痕（避免把呼吸变成打卡），但**可以借用它的呈现语法**：一行问题 + 一段回答 + 少量标签。`[推断]` 置信度：中高

### D. 时间线与回顾

**D1. 主流时间线都做「按日分组 + 分组标题」，微光目前是纯倒序平铺。**
- Stoic：`TODAY, 21.12 ›` / `YESTERDAY, 20.12 ›` 作为分组行。
- Day One：2026.16（2026-08-04）「Search by a specific date is back, alongside the Years filter」「Search results show photo, video, and PDF previews again」——即**按年 / 按日期检索**是被恢复的能力；On This Day 回顾。
- Apple Journal：「Browse, search, and sort your journal」「Easily find past entries using the calendar」「find entries you made nearby in the new Places view」「View each entry and its attachments in a beautiful fullscreen view」。
- 来源：<https://www.stoicroutine.com/>、<https://dayoneapp.com/guides/release-notes/ios-release-notes/>、<https://apps.apple.com/us/app/journal/id6447391597> `[官方文档]` 置信度：高

**D2. 「回顾」在竞品里普遍与「连续天数 / 洞察」绑定，微光是明确的例外。**
Apple Journal：Insights 视图含 streaks、journaled days、stats，并有 streak 小组件；Stoic：7 day streak、badges、mood trend line。微光月历抽屉里已写「无连续打卡要求 · 空白的日子同样属于你。」（`mood_journal.rs` 实读），是差异点，应保持。
- 解读：不要因为竞品都有 Insights 就补一个；**但可以补「按日期回看」的检索能力**（不产生任何计数）。`[推断]` 置信度：中高

### E. 隐私锁与导出

**E1. Day One 2026.25 的锁屏修复，是本轮最直接可抄的一条。**
「With App Lock on, On This Day notifications no longer show entry details or photos on the Lock Screen.」
- 来源：<https://dayoneapp.com/guides/release-notes/ios-release-notes/> `[官方文档]` 置信度：高
- 解读：微光 §5「锁先于渲染和查询」列了页面、命令面板、电台、快捷键、已打开抽屉、搜索、收藏、删除、回书、明信片、书摘卡、票根、AI、历史命中、备份——**没有系统通知、桌面提醒、诊断报告与截图路径**。`[推断]` 置信度：高

**E2. 格志：修改生物识别设置前需先通过一次生物识别验证。**
App Store 更新说明（4.1.0）：「修改面容 ID 或触控 ID 设置前，需要先通过一次生物识别验证。」
- 来源：<https://apps.apple.com/cn/app/id1392523148> `[官方文档]` 置信度：高
- 解读：对应微光——**关闭私密锁 / 导出 / 清空**这类「降低保护」的动作应要求二次确认，而不是与「打开抽屉」同级的一次点击。`[推断]` 置信度：中高

**E3. Apple Journal 的备份口径值得照抄成文案：条目不进未加密备份。**
「By default, Journal entries aren't included in unencrypted iPhone backups」；必须创建**加密的本地备份**才会包含；导出为单个 ZIP `AppleJournalEntries`（含照片、地点等媒体）；iOS 18+ 可另存 PDF 或直接打印（支持「全部条目」或「日期范围」）。
- 来源：<https://support.apple.com/en-us/121822>（页面标注 Published Date: December 17, 2024）`[官方文档]` 置信度：高
- 解读：微光 `.glowbackup` 已有「明示包含手账并受锁保护」（§8 第 32 项），可再补一句**「未加密的备份不含手账正文」**的等价承诺（若实现如此；**当前实现待核实**）。`[推断]` 置信度：中

**E4. 导出的行业基线：桌面端反而最弱。**
Day One 官方导出可用性表：**Windows App 与 Web App 只支持 JSON（整本 + 单条），不支持 PDF / Markdown / CSV**；PDF 与 Markdown 仅 iOS / macOS / Android；CSV 仅 iOS / Android；日期范围导出仅 iOS / Android；已知限制包括「iOS PDF 不渲染表格」「Markdown 不含照片，也不含照片引用」「Web / Windows 的 JSON 导出可能失败或产出 0 字节 zip」。
- 来源：<https://dayoneapp.com/guides/day-one-web/exporting-entries/> `[官方文档]` 置信度：高
- 解读：微光在桌面端提供 Markdown / Obsidian Vault / Notion CSV，**在这条上已经领先 Day One 的 Windows 版**；缺的是 **PDF / 打印**与**日期范围**。`[推断]` 置信度：中高

**E5. Day One 的端到端加密是默认开启；微光的 E2EE 是同步的可选项。**
「end-to-end encryption is built into Day One and turned on by default. Only you have the key.」主密钥不离设备；对称 + 非对称混合。
- 来源：<https://dayoneapp.com/features/end-to-end-encryption/> `[官方文档]` 置信度：高
- 解读：不要在文案上暗示微光与 Day One 同级；微光的诚实表述是「本机存储；开启同步时可启用 E2EE」。`[推断]` 置信度：高

### F. 治愈感来自哪里（用户评价原文）

**F1. 「被回应」是日记 App 商店评价里最强的情绪词。** Rosebud 官网展示的用户评价（原文摘录）：
- 「This app is so much better than in person therapy with a human, which is astonishing… Very healing for feeling heard and seen and for working through even intense traumas.」（Jessie Moon，2025-05-09）
- 「The AI feedback is better than the therapists that I have paid for on BetterHelp.」（Daisy，2026-01-15）
- 「I prefer this over seeing my psychiatrist/therapist.」（Victoria King，2026-01-15）
- 「What an incredible experience… I feel like I've just added a family member ❤️」（Erica，2024-09-02）
- 「it remembers what I talked about the night before, and asks me follow up questions」（Sarah E. Holland，2024-03-14）
- 官网同时标注 4.7 / 35,311 ratings。
- 来源：<https://www.rosebud.app/> `[社区反馈]` 置信度：高（评价原文）／中（代表性——官网自选展示）
- 解读：**这正是 R11 §F1 所警告的依赖与伪治疗**。它同时说明用户为什么会主动写日记——为了被接住。微光的替代承诺只能是「不回应、不代写、只保存」，并把「被接住」的需求明确指向 12356 与专业帮助入口（R11 §S6）。`[推断]` 置信度：高

**F2. 「私密」本身被描述为近乎神圣。** Day One App Store 页引用《纽约时报》：「Day One creates something so rare it feels almost sacred: A completely private digital space.」同一页面写「over 15 million downloads and 200,000 5-star ratings」，而商店数据显示 **4.8 / 119K Ratings**（两个数字口径不一致，见「矛盾与缺口」）。
- 来源：<https://apps.apple.com/us/app/day-one-journal-private-diary/id1044867788> `[官方文档]` 置信度：高（引文）／中（数字口径）

**F3. 「结构化完成感」是另一条治愈路径，与微光的反打卡取向直接冲突。** 格志 App Store：「你不仅不会无从下笔，甚至还会爱上填格子写日记的充实和满足感」；「告别面对白纸不知从何下笔的难题」。爱范儿：「写日记不是竞速比赛，更像是一场马拉松，坚持才是日记的关键词」。
- 来源：<https://apps.apple.com/cn/app/id1392523148> `[官方文档]`、<https://www.ifanr.com/app/1399745> `[评测]` 置信度：中高
- 解读：微光放弃「填格子的满足感」是有代价的（部分用户会流向格志），换取的是「不填也可以」。这应作为**已知取舍**写进规格，而不是当作缺陷。`[推断]` 置信度：中

**F4. Stoic 的商店评价集中在「终于写起来了」，而不是「被治愈」。**
- 「There is something about stoic. that makes me feel a sense of peace and motivation」（Daphne）
- 「I have tried so many apps and ways to journal. The way stoic has helped me interact and engage to write more was phenomenal.」（noodleMind）
- 官网标注 4.8 / 107K+ 评分、400 万+ 下载。
- 来源：<https://www.stoicroutine.com/> `[社区反馈]` 置信度：中（官网自选展示）

### G. 呼吸 / 冥想界面、手写

**G1. 呼吸练习的界面语法：时长 + 次数，写在时间线上。** Stoic 示例条目「Box Breathing · 02:00 · 8 breaths」，并归入 `Your practices`（「Meditation and breathing exercises, ready when you need a pause」）。
- 来源：<https://www.stoicroutine.com/> `[官方文档]` 置信度：高
- 微光现状（实读）：`breath_session_secs_left` / `breath_tick` / `breath_stage_cue` 已实现 60 秒会话、阶段文案与安全提示，**不写入手账**。保持。

**G2. 手写是被认真对待的输入方式，但对疗效没有额外好处。** Apple Journal 支持 Apple Pencil 手写条目与涂鸦；格志支持 iPadOS 随手写；Goodnotes 官网强调「Rest your hand, write quickly, cross out to erase, or convert to text」。
- 来源：<https://apps.apple.com/us/app/journal/id6447391597>、<https://www.ifanr.com/app/1399745>、<https://www.goodnotes.com/> `[官方文档]` 置信度：高
- R11 §D1 已确认「手写 vs 打字 vs 口述」在表达性写作研究里**不显著**。结论：**不做手写是站得住的**，不要把它当成缺口。`[推断]` 置信度：高

**G3. flomo 的对照：不写日记，只做「捕捉 + 回顾」。** 官网主张「Capture faster, Review better」：多入口快速记录、**每日回顾小组件**、相关笔记、标签与搜索、开放 API，并明确「Not all in one」与「Never sell data」。
- 来源：<https://flomoapp.com/> `[官方文档]` 置信度：高
- 解读：微光手账的「重逢明信片」已经是同类的回顾机制，但**只在更多抽屉里**；可考虑在时间线顶部给一个「一年前的今天」的内联入口（无计数、无红点）。`[推断]` 置信度：中

---

## 可直接落地的规格

### S1. 书写纸 v2（替换 `mood_journal.rs::writer_pane` 的现状）

| 项 | 现状（实读） | v2 规格 | 依据 |
|---|---|---|---|
| 字体族 | **未设置**（`Textarea::new(...).aria_label(...).w_full()`） | 显式 `font_family(self.editorial_font())`，与时间线卡片一致；字号 17px、行高 1.75 | A4、A5；DESIGN §2.3 正文角色 |
| 版心 | 随 4∶6 分栏伸缩，`min_w(300)` | 书写列 `max-width: 34em`（17px 下约 578px），超出时靠左不加宽；窄窗自动收至实际宽度 | DESIGN §2.3「不横向裁字」 |
| 内边距 / 圆角 | `p_5()` / `rounded_lg()` | 24px / 8px；1px 结构线用 `text` 12% 不透明度；无阴影、无纸纹 | DESIGN §2.2 |
| 占位提示 | 无 placeholder | **仍不放 placeholder**；空态提示单独一行在输入框上方，≤ 30 字，最多两行 | A2、A5（避免与提示语重复） |
| 常驻说明 | 机制说明（研究剂量）**常驻** | 首次书写时出现一次，之后收起为一行「只保存在本机，不上传。」；研究剂量移入「更多 → 关于手账」 | A5；R11 §S3「不设时长目标」 |
| 字数 | 编辑态起即显示 `{n}/1000` | `< 800` 不显示；`800–999` 显示并用 §2.2 Warning 语义色；`= 1000` 阻止保存并给可执行文案「这段有点长了，删一点或分成两条。」 | A5；DESIGN §2.2「approaching character limit」 |
| 心情 | 6 个固定标签 + 「不标记」，编辑态展开 | 不变；**不新增标签、不做聚合、不做趋势**；chips 关闭后只在抬头留一个已选词 | C1；DESIGN §3.3 |
| 草稿 | 仅内存，关闭即丢 | 输入停止 2 秒后写本机草稿；启动时原样恢复；草稿**不进同步快照、不进备份、不导出**；锁态下不渲染、不查询 | A1（Day One 2026.24）；DESIGN §5 |
| 提交 | 按钮释放时提交，成功清空、失败留稿 | 不变；新增「草稿已保存在本机」仅在草稿状态变化时刷新一次，不常驻 | DESIGN §3.3 |

草稿落盘口径（供主会话裁决）：**不改 SQLite 表、不改 Bridge**；建议放在 `state.json` 的一个可选字段或独立草稿文件，`#[serde(default, skip_serializing_if = "Option::is_none")]`，同步快照与 `.glowbackup` 明确排除。

### S2. 提示语引擎 v2

| 项 | 规格 |
|---|---|
| 数量 | 20 条（见 S3），分 4 组：A 与刚读的内容有关 / B 场景与身体 / C 物件与记录 / D 边界与留白 |
| 轮换 | `index = (day_of_year + 条目数) mod 20`；**连续两次不得重复**；同一自然日内不换组 |
| 交互 | 空态显示 1 条 + 「换一个」（每会话最多 3 次）+「不再提示」（**持久化**，不再用会话级 `spoilers`）；开始输入即消失 |
| 派生层（P1） | 若本机存在「昨天 / 最近一次」的划线或完读票根，优先显示派生提示：「昨天你划了这一句——它今天还在吗？」；派生**只用本地 FTS5**，不调用模型、不联网；锁态下不派生、不显示 |
| 禁止 | 提示语中不得出现情绪词（幸福 / 痛苦 / 焦虑 / 治愈）、不得追问原因、不得引导创伤或久远记忆、不得承诺感受、不得出现「你」+ 评价性形容词 |
| 关闭 | 「更多 → 提示语」提供：开 / 关、只显示书页派生、恢复默认；关闭后书写区空态只剩一行「写点什么，或者不写。」 |

### S3. 20 条写作提示语候选（具体、克制、不说教）

**A 组 · 与刚读的内容有关**
1. 今天读到的哪一句，你读了两遍？
2. 那句话出现在什么场景里？谁在场，在做什么？
3. 书里有没有一个细节，让你想起了某个具体的人？
4. 今天读到哪一页开始走神？当时在想什么？
5. 如果要把今天读的这一段讲给别人听，你会怎么开头？

**B 组 · 场景与身体**
6. 你现在坐在哪里？视线边缘能看到什么？
7. 此刻身体上哪一处是放松的？
8. 今天有没有哪个瞬间，你希望它慢一点？
9. 今天走过的哪一段路，路面或光线是什么样的？
10. 今天吃到的哪一口，是有味道的？

**C 组 · 物件与记录**
11. 今天桌上多出来的、或少了的一样东西是什么？
12. 今天拍下或截下的第一张图是什么？为什么是它？
13. 今天收到的哪一句话，原样写下来。
14. 今天做完的最小的一件事是什么？
15. 今天的天气，用一句不带形容词的话写出来。

**D 组 · 边界与留白**
16. 今天有没有一件事，你不想写？那就先空着。
17. 今天有什么是你决定不做的？
18. 今天哪一段时间你没看屏幕？用来做了什么？
19. 今天有哪件事你还没想明白？不用现在想明白。
20. 如果今天只留一句话给一个月后的自己，写哪一句？

### S4. 5 条反例（禁止进提示库）

| 反例 | 为什么禁 |
|---|---|
| 「今天你感恩什么？」 | 预置情绪结论，暗示「必须有正确答案」；与感恩包路线同质 |
| 「写下你童年最痛的记忆。」 | 创伤 + 久远事件引导，直接违反 R11 §D1 / §D2 |
| 「你今天为什么难过？说出来会好受一点。」 | 追问原因 + 疗效承诺（「会好受一点」） |
| 「你已经 3 天没写了，回来吧。」 | 连续天数 + 愧疚唤起，违反 R11 §C1 / §C5 |
| 「今天也要成为更好的自己！」 | 鸡汤 + 绩效化，无具体对象 |

### S5. 时间线 v2

| 项 | 规格 |
|---|---|
| 分组 | 按自然日分组，分组行文案「今天 / 昨天 / 2026 年 12 月 17 日」，**不含任何计数**；分组行 13px muted，与卡片间距 16px |
| 卡片 | `p_5`（20px）、圆角 8px、1px 结构线；正文 `editorial_font()` 16px / 1.7；meta 行 13px muted + `tnum` |
| 三类卡的区分 | 句子卡：左侧 2px `accent` 竖线 + 「《书名》 · 时间」；票根卡：书名 17/600 + 引号摘录；随笔卡：无竖线、无引号 |
| 展开动作 | 收藏 / 回到书中 / 书摘卡 / 票根 PNG / 删除（现状保留）；删除后 5 秒撤销（现状保留） |
| 筛选 | 全部 / 句子 / 随笔 / 完读 + 收藏（现状保留）；**新增「按日期跳」**（日期输入，不做日历热力图） |
| 不做 | 连续天数、情绪曲线、月度情绪光谱常驻、字数排行榜、完读编号 |

### S6. 二级入口 v2（保持手账首屏 ≤ 5）

「更多」第一行仍只放两个带名称线性图标：**阅读记录**（月度静读日历）、**呼吸室**（互斥二级抽屉，关闭还原时间线）。其下顺序：
搜索与筛选 → 心情回顾 → 重逢明信片 → **提示语**（新增）→ 私密锁 → 导出 → 管理。
**导出**条目下直接列出三种格式（Markdown / Obsidian Vault / Notion CSV），不需再展开一层。

### S7. 隐私锁 v2（在 §5 之上追加）

| 项 | 规格 | 依据 |
|---|---|---|
| 通知面 | 锁态下**不得**产生任何含手账正文、摘要、照片、条数、日期的系统通知、桌面提醒或小组件内容；锁态下触发的通知只显示「手账有一条新记录」 | E1（Day One 2026.25 修复项） |
| 降级动作 | 关闭私密锁、导出、清空全部手账、关闭 E2EE 同步，均需**二次确认**（明确动词 + 单独确认框），不与「打开抽屉」同级 | E2（格志 4.1.0） |
| 解锁方式 | 现状只有「解锁手账」按钮（本轮实读未见 PIN / 生物识别设置项，**待核实**）；若确认无，建议至少加「离开手账页 N 分钟后自动重新上锁」 | A5；E2 |
| 备份口径 | `.glowbackup` 导出确认文案须写明「包含手账正文」；若实现支持加密，须写明未加密备份不含手账正文 | E3 |
| 文案 | 不写「军用级加密」「不可破解」一类表述；只写「本机存储」「只有你能读到」 | E5 |

### S8. 导出 v2

| 格式 | 现状 | v2 | 备注 |
|---|---|---|---|
| 手账 Markdown | 已有 | 保留；文件头注明「不含图片；票根图片需在条目内单独另存」 | E4（Day One 同款限制，写明比沉默好） |
| Obsidian Vault | 已有 | 保留；补 YAML front-matter：`created` / `kind` / `book` / `mood`（无 mood 则省略字段） | 便于用户自建检索 |
| Notion 书单 CSV | 已有 | 保留 | |
| **手账 PDF / 打印** | 无 | **新增**：按日期范围导出 A4 PDF，页边 24mm，正文 `editorial_font()` 17px / 1.75，页脚只放页码与导出日期 | E3、E4；桌面端可行 |
| 日期范围 | 待核实 | 三种文本格式与 PDF 均支持「全部 / 日期范围」 | E4 |
| 锁态 | 已阻断手账与 Vault | 保留；PDF 同受阻断 | DESIGN §5 |

---

## 对微光阅读的建议

### P0 立刻做

1. **书写区指定字体族**：`crates/desktop/src/app/mood_journal.rs` 的 `writer_pane` 中 `Textarea::new(&self.mood_input)` 增加 `.font_family(self.editorial_font())`，字号 17px、行高 1.75。依据 A4 / A5。
2. **草稿自动保存**：输入停止 2 秒写本机草稿、启动恢复、不进同步与备份。依据 A1（Day One 2026.24）。落点：`mood_journal.rs` + `crates/core` 的 state 可选字段（**需主会话裁决存储位置**）。
3. **锁态通知面**：在 `DESIGN.md` §5 与 `docs/UI_TRIAGE_CONTRACT.md` 第 27 项补「锁态下零通知泄露」。依据 E1。
4. **把常驻的研究机制说明收起来**：`writer_mechanism_note()` 不再常驻书写区，改为首次出现一次 + 「更多 → 关于手账」。依据 A5 与 R11 §S3 的自相矛盾。

### P1 值得做

5. **提示语扩到 20 条 + 轮换规则 + 持久化「不再提示」**：落点 `mood_journal.rs` 的 `WRITER_PROMPTS` / `writer_prompt()`；内容见 S3 / S4。
6. **字数计数改为 800 字以上才出现**，用 §2.2 Warning 语义色。落点 `writer_pane` 的 `{input_count}/1000`。
7. **书页派生提示（本地 FTS5，无模型）**：优先显示基于最近划线 / 票根的问题；锁态不派生。落点 `mood_journal.rs` + `crates/core` 检索接口；**不得调用 AI 共读通道**。
8. **时间线按日分组**（今天 / 昨天 / 日期，无计数）。落点 `journal_timeline_pane`。
9. **导出一行三格式 + 新增 PDF / 打印 + 日期范围**。落点 `mood_journal.rs::render_journal_more_menu` 与 `features.rs::perform_feature`。
10. **降级动作二次确认**：关闭私密锁 / 导出 / 清空 / 关闭 E2EE。落点 `modals.rs::render_confirm`。

### P2 观察

11. **月相作为条目抬头的静态小字**（可离线计算，不做统计、不做趋势）。依据 C2。**算法与天文精度待核实**。
12. **「一年前的今天」内联入口**（无计数、无红点），与重逢明信片共用同一真实历史数据源。依据 G3。
13. **按书聚合视图**（一本书的所有句子与票根）。依据 D1。
14. **手写**：不做。R11 §D1 显示手写与打字无显著差异（A 组 G2）。

---

## 与现有实现的差距

| 差距 | 现状（实读） | 规格位置 | 优先级 |
|---|---|---|---|
| 书写区字体族未指定 | `mood_journal.rs` `writer_pane`：`Textarea::new(&self.mood_input).aria_label(...).w_full()` | DESIGN §2.3 正文角色 | P0 |
| 草稿不落盘 | 草稿仅在 `self.mood_input`；无持久化代码 | DESIGN §3.3「已有草稿原样续写」——**规格已承诺，代码未兑现** | P0 |
| 锁态未覆盖通知面 | §5 列举项无「系统通知 / 提醒 / 小组件」 | DESIGN §5、契约第 27 项 | P0 |
| 研究剂量说明常驻 | `writer_mechanism_note()` 常驻书写区顶部 | 与 R11 §S3「不设时长目标」冲突 | P0 |
| 提示语仅 3 条、按条目数轮换、「不再提示」为会话级 | `WRITER_PROMPTS: [(&str,&str); 3]`、`writer_prompt(self.store.state.journal.len())`、`WRITER_PROMPT_HIDDEN_FLAG` 存 `spoilers` | DESIGN §3.3 未规定提示语数量与轮换 | P1 |
| 字数从第一个字起显示 | 编辑态显示 `{input_count}/1000` | DESIGN §2.2 Warning 语义「approaching character limit」未被使用 | P1 |
| 时间线无日期分组 | `timeline_pane` 逐条 `entry_card` 平铺 | DESIGN §3.3 只规定「按发生时间倒序混排」 | P1 |
| 导出无 PDF / 日期范围 | 「更多 → 导出」三项文本格式（契约第 28 项） | DESIGN §8 第 28 项 | P1 |
| 降级动作无二次确认分层 | 契约第 27 / 28 / 22 项的入口同级 | DESIGN §3.3「删除」已有确认分层，锁与导出没有 | P1 |
| 心情仍为固定 6 项 | `echo::MOODS` | DESIGN §3.3 禁「情绪按钮墙」——现状是**可展开的 chips**，未违规，但需明确「不聚合、不趋势」 | P2（观察） |
| 手账条目无天气 / 月相 | 条目只有 `created_at` + 可选 mood | 竞品基线（C2） | P2 |

**已做对、应保持**：锁先于渲染与查询（§5）；删除 5 秒撤销且按条目隔离（`JOURNAL_UNDO_WINDOW`、`PendingJournalDelete`）；呼吸 6 次/分且标注 4-7-8 证据较弱（`BREATH_PATTERN_SIX_BPM` / `BREATH_PATTERN_FOUR_SEVEN_EIGHT`）；月历写明「无连续打卡要求 · 空白的日子同样属于你」；AI 心情回复需显式确认发送范围（`journal-entry-ai-scope-preview`）；`echo.rs` 的 demo 语料拦截。

---

## 矛盾与缺口

### 矛盾（保留，不强行调和）

1. **情绪记录的两条官方路线**：Apple Journal 用**滑块打分 + 选词 + 影响因素词**（三步），How We Feel 用**先找词、不打分**。两者都由权威机构背书，方向相反。微光已选后者。
2. **「完成感」vs「不打卡」**：格志官方文案承诺「爱上填格子写日记的充实和满足感」，Stoic / Apple Journal 用 streaks 与 badges；微光明确放弃。这是**取舍**而非缺陷，但会流失一部分用户。
3. **提示语的方向**：Day One 2026.25 把起始面板从 Prompts 换成 Journaling Suggestions（材料派生），同时保留并扩充 Prompt Packs（人工策展）；Stoic 坚持「真人写」；格志 4.0 的教训是固定问题会「千篇一律」。三条路线不冲突，但优先级不同：微光应先做**派生**（唯一性最高），再做**数量**。
4. **数字口径不一致（原文如此）**：Day One 商店页写「over 15 million downloads and 200,000 5-star ratings」，同页商店数据为「4.8 / 119K Ratings」；Rosebud 首页写「Trusted by 100K+ people」，评价区写「Trusted by 150K+ users」。**引用时不要取其中一个当作事实**。
5. **Stoic 官网的「研究者发现了什么」段落为空**：页面写「Here is what researchers found.」但抓取内容中无任何引用或数据。**不能据此引用任何研究结论**。
6. **AI 日记的疗效宣称 vs 证据**：Rosebud 用户评价大量声称「比治疗师好」，而 R11 §F1 的系统综述指出 AI 心理健康聊天机器人的安全机制普遍不足、存在漏判自杀意念与不当回应。**用户主观感受与安全证据方向相反**，两者都保留。

### 缺口（本轮未能核实）

1. **未覆盖的 App**：Reflectly、Presently、Pixels（心情像素）、Emolog、Diarly、MindDoc、Zenity、Moleskine Timepage、Paper by WeTransfer、Notability、Notion、Obsidian、Five Minute Journal、纸条——本轮因 Exa 429 与页面抽取失败**未能取得一手页面**。其中 Presently（开源、无账号）与 Obsidian（每日笔记）最可能影响「本地优先 + Markdown」路线，建议下一轮补。
2. **How We Feel 的情绪词表结构**（是否按能量 × 愉悦度四象限、词条数量）：`howwefeel.org` 无法抽取，`待核实`。
3. **微光手账是否已有 PIN / 生物识别**：本轮实读的 `mood_journal.rs` 锁分支只有「解锁手账」按钮，**未读到 PIN 设置代码**；`ToggleJournalLock` 的实现与是否调用系统生物识别 `待核实`。
4. **微光导出的日期范围支持**：`features.rs::perform_feature` 的导出一段本轮未读，`待核实`。
5. **`Textarea` 是否在其他文件被统一设置字体族**：`待核实`（本轮只读了 `mood_journal.rs` 的 composer 片段）。
6. **格志 2026 年是否仍默认 Markdown 双栏预览、是否仍提供仓耳今楷**：依据为 2021 年评测，`待核实`。
7. **Day One Windows 版自动保存的具体间隔**（仅知「every few seconds」），`待核实`。
8. **月相的离线计算精度**（若做 P2）：`待核实`。

---

## 来源清单

**保留（关键结论均回到原文核对）**
- Day One iOS Release Notes — <https://dayoneapp.com/guides/release-notes/ios-release-notes/> — 2026.15–2026.25 全部条目；自动保存、颜色、主题、锁屏修复、起始面板改 Suggestions 的唯一一手来源。
- Day One Prompt Packs — <https://dayoneapp.com/guides/tips-and-tutorials/prompt-packs/> — 提示层的结构、可关闭性、语言限制。
- Day One Go Deeper — <https://dayoneapp.com/guides/ai-features/go-deeper/> — 按已写内容派生提示的完整交互与快捷键。
- Day One Journaling Suggestions — <https://dayoneapp.com/features/journaling-suggestions/> — Apple Suggestions API 的隐私口径与关闭路径。
- Day One Daily Chat — <https://dayoneapp.com/blog/introducing-daily-chat/> — 对话式日记、追问句式、Memory、opt-in。
- Day One Exporting entries — <https://dayoneapp.com/guides/day-one-web/exporting-entries/> — 各平台导出格式矩阵与已知限制。
- Day One E2EE — <https://dayoneapp.com/features/end-to-end-encryption/> — 默认开启的加密口径。
- Day One App Store — <https://apps.apple.com/us/app/day-one-journal-private-diary/id1044867788> — 评分、IAP 价格、自动附加元数据、NYT 引文。
- Apple Journal App Store — <https://apps.apple.com/us/app/journal/id6447391597> — 书写面能力、streaks / Insights、评分。
- Apple Support · Journal for your wellbeing — <https://support.apple.com/guide/iphone/journal-for-your-wellbeing-iph7b79617d5/ios> — State of Mind 三步流程原文。
- Apple Support · Protect your journal entries — <https://support.apple.com/guide/iphone/protect-your-journal-entries-iph9c59b1557/ios> — 锁的三种入口与备份口径。
- Apple Support · Back up, export, and print — <https://support.apple.com/en-us/121822> — ZIP 导出、PDF / 打印、日期范围、未加密备份不含条目。
- Stoic 官网 — <https://www.stoicroutine.com/> — 当周七条提示原文、时间线语法、评分、真人撰写声明。
- Rosebud 官网 — <https://www.rosebud.app/> — 用户评价原文（伪治疗风险证据）。
- 格志 App Store（CN）— <https://apps.apple.com/cn/app/id1392523148> — 4.1.0 更新、生物识别二次验证、价格、评分。
- Grid Diary 官网 — <https://griddiaryapp.com/> — 贴纸、密码、导出格式、价格。
- How We Feel App Store — <https://apps.apple.com/us/app/how-we-feel/id1562706384> — 非营利、本机数据、1 分钟策略、评分与版本。
- flomo 官网 — <https://flomoapp.com/> — 捕捉 / 回顾 / 每日回顾小组件 / 开放 API。
- 少数派 · 格志 4.0 — <https://go-post.sspai.com/post/34881> — 「千篇一律」的产品教训与解法。
- 爱范儿 · 格志评测 — <https://www.ifanr.com/app/1399745> — 仓耳今楷、Markdown 分栏、Face ID、随手写、「不是竞速比赛」。
- 白宦成 · 格志的提示库 — <https://www.ixiqin.com/2022/11/23/tzu-chis-prompt-library/> — 中文提示库形态（社区整理）。

**弃用 / 降权**
- Goodnotes 官网 — <https://www.goodnotes.com/> — 仅用于佐证手写体验，无微光可落地的规格。
- Notability 官网 — 抓取内容过短（1677 字符），无有效信息。
- Reflectly 官网 — 抓取 979 字符且缓存过期，未取得实质内容。
- `howwefeel.org` / `presently.app` / `thefiveminutejournal.com` / `help.obsidian.md` / `ia.net/topics/typography` — 抽取失败或 404，未产生证据。
- Day One「Go Deeper / Daily Chat」的营销语气段落 — 仅取交互事实，不取效果宣称。

---

## 下一轮建议

1. 补 Presently（开源、无账号、极简）与 Obsidian 每日笔记的一手资料，验证「本地优先 + Markdown」路线的手账形态。
2. 核实微光手账锁是否已有 PIN / 生物识别，以及导出是否支持日期范围（读 `features.rs` 导出段与 `mod.rs` 的 `ToggleJournalLock`）。
3. 若要做「书页派生提示」，先做一次本地检索命中率评估（用真实划线样本跑 FTS5），命中率过低则不做的成本高于收益。
