# R02 · 竞品功能矩阵（25 款 × 60 项）与微光可独占的差异化空白

> 第四轮研究 · 专题：竞品功能矩阵 + 差异化空白｜检索时间：2026-12（本轮与 round3 同月）
> 口径：只写 round3/R13 与 `docs/GLOW_FEATURE_COVERAGE.md` **没覆盖的事实、更细的数字、可直接落地的规格**；round3 已记录的墨园 / Readmate / BookTuning / Whichbook 结论只在矩阵里作为行出现，不重复论证。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 间歇性 429（前两批 8 条查询全失败，之后恢复），`tavily` 无 Key；`fetch_content` 对 `calm.com`、`support.calm.com`、`headspace.com/pricing`、`hardcover.app`、`literal.club`、`speechcentral.net` 返回 403，`kobo` 的 App Store 页 404。因此**矩阵中「已核实」格全部来自我实际抓取到的官方页面**；未抓到的产品只写「未核实」，不写 ❌。

## 摘要（5 条，可执行）

1. **微光最像的竞品是 Readest，而它已经把「防剧透人物图谱」做成了标配**：Readest 的 **X-Ray** 收集人物 / 地点 / 组织 / 物件 / 术语 / 事件 / 概念 **7 类实体 + 别名（Also known as）+ Mentions（首次与最近出现处，可回跳）+ 时间线**，且明写「只用你当前页之前的文本，往回翻时后面的内容重新隐藏」「条目必须带书中真实引文才保留」。微光能力 14 只有「人物」，且人物图谱需主动点击。**护城河不在「有没有防剧透」，而在「防剧透 + 本地优先 + 锁态 + E2EE 同步」四件套**——X-Ray 明确「只存本机、不参与同步」，且需要 Plus/Pro/Full Customization 与自带 AI key。
2. **「治愈向」赛道的绩效化是普遍现象，零绩效是真空白**：Apple Books（阅读目标 + 连续天数 + 提醒与教练）、Kindle（年度目标 + 每日/每周连续 + 季节挑战）、Bookly（计时 + 速度 + 报告）、Audible（listening challenges）、墨园（稀有度 + 图鉴）——**没有一家把「阶段回顾」做成零数字、零排名、可导出**。微光 §3.6 旅程页已经零绩效，但**导出已被放弃**（DESIGN §3.6「未落地：导出已放弃」），这是本轮最值得捡回的一项。
3. **「书摘卡 + 长图 + 完整出处」被两家独立验证为付费点，但微光的 API 还没接线**：Readest 的 Quote Card 有 **4 版式 × 4 配色 × 2 字体 × 4 形状 + 书籍信息 + 回链二维码**（默认不在选区工具栏，需手动加）；Readmate 把「全部分享卡模板 / 长图 / 全部小组件」放进 ¥18 买断。微光 DESIGN §4.4 自述「**当前只有 API，UI 未接线、无样张、对比度未人工复算，不得判为通过**」。
4. **听书赛道的 2026 年新基线是「免费 10 小时/月 + 4.0x + 睡眠定时 + 书签」**：ElevenReader 免费档明写「每月 10 小时文本转语音，约一本 400 页书」+ 1000+ 音色 / 90+ 语言；Ultra $11/月 或 $99/年（年付折 $8.25/月）才给离线下载、角色音色、跳页眉页脚与「cinematic soundscapes」。**声景已被 TTS 产品当作增值项打包**——微光的六轨程序化声景是差异化资产，但目前与听书只有布尔压低接口（DESIGN §8 明写 **600 ms 压低斜坡未落地**）。
5. **隐私是微光唯一没有对手的维度，且证据是可核对的商店声明**：掌阅 App Store 明写「以下数据可能会用于在其他公司的 App 和网站中追踪你：标识符、使用数据」；微信读书关联「购买项目 / 联系人 / 搜索历史记录 / 标识符 / 使用数据 / 诊断」；Kindle 与 Audible 关联 **位置**；潮汐关联 **健康与健身**。微光 `DESIGN.md` §8 的 35 项能力里**没有任何定价、账号或遥测项**——这既是差异，也意味着「定价与授权」在规格里是空白（见「矛盾与缺口」）。

## 关键发现

1. **Readest 的 X-Ray 是「防剧透共读」目前最完整的公开实现，参数可逐条对照。**
   - 原文要点：X-Ray 是 spoiler-free guide，收集 characters / places / organizations / objects / terms / events / concepts 及其关系与事件时间线，「all from the pages before your current position. Nothing past your page goes in, and if you go back in the book, what comes later is hidden again」；**条目必须带书中真实引文才保留**（「An item is kept only with a quote the book really contains」）；入口为 `Settings → Language → Manage Dictionaries` 打开 X-Ray（默认关）→ Notebook（`N`）的 X-Ray 页 → **Update X-Ray**（分批从上次结束处读到你当前页）；可开 **Update While Reading**（默认关，理由是「每次更新都花你自己的 API token」）；条目页含 **Also known as**、facts、相关条目链接、**Mentions**（首次与最近出现处，引文可跳回书中）；**The X-Ray is kept on this device and isn't synced**；需要 AI 自定义翻译器，因此需要 **Plus / Pro / Full Customization**。
   - 来源：<https://readest.com/docs/reading>（X-Ray 一节）
   - 证据类型：官方文档｜置信度：高（功能与边界为原文；X-Ray 的实际效果与准确率无公开评测，**待核实**）

2. **Readest 的选区工具与搜索语法，把「划线 / 检索」做成了可定制的工作台。**
   - 选区动作与快捷键：Copy `Ctrl+C`、Highlight `Ctrl+H`、Underline `Ctrl+U`、Annotate `Ctrl+N`、Search、Translate `Ctrl+T`、Dictionary `Ctrl+D`（Wiktionary / Wikipedia / 自带词典）、Read aloud `Ctrl+R`、Proofread `Ctrl+P`；**Customize Toolbar** 可把 Copy Link、Context Dictionary、X-Ray、Add to Vocabulary、**Share as QR Code**、**Quote Card** 拖进/拖出并排序。
   - **Copy with Citation**（默认关）：复制时自动追加出处行，形如 `— John A. List, The Voltage Effect (2022), Chapter 2 › From Selection Biases and WEIRD People, p. 41`，章节取自 TOC、页码取自书自身页表。
   - 书内搜索：**Contains / Whole Words / Regular Expression / Nearby Words（两词间距 Within 5 / 10 / 20 / 50 words）**，另有 Match Case、Match Diacritics，范围可选 **Book 或 Chapter**，结果按章分组。
   - 其他：Stable Page Numbers（页码跟随书长、跨设备一致）、Reference Pages（用书自身页表）、Progress Bar 带章节刻度、拖动进度条时预览落点页、**Go Back / Go Forward**（跳转后 15 秒内可回原处）、Auto Scroll（25%–500%，步进 5%，分页模式下用「边缘擦入」）、Webtoon Mode、对比度 50%–300%。
   - 来源：<https://readest.com/docs/reading>
   - 证据类型：官方文档｜置信度：高

3. **Readest 的授权结构是「免费 + 订阅 + 一次性买断」三轨，且免费档给得比预期多。**
   - Free（AGPL-3.0）：跨设备同步、**500 MB 云存储**、**每天 10,000 字符 AI 翻译**、AI 朗读、字体/版式/主题全部免费；**免费档限 3 台同步设备**。
   - Plus：5 GB、DeepL Pro **每天 100,000 字符**、解除 AI 朗读时长上限、解锁 Readest Voice；Pro：20 GB、**每天 500,000 字符**、Pro 专属音色、抢先体验与高级 AI 工具。
   - **Lifetime 买断拆成两个包**：存储包（可叠加）与 **Full Customization**（一次性解锁：用**自己的云** WebDAV / Google Drive / OneDrive / iCloud Drive / S3 同步书库、进度与划线；自带 AI 模型或 DeepL key，同时驱动 Context Dictionary 与 X-Ray；自带 OpenAI 兼容语音服务；**按章下载朗读音频离线听**；接入 **Audiobookshelf**；专属 Send-to-Readest 邮箱；**Anki 词表同步/导出**；Nearby BookDrop 免提示传输；并解除 3 设备上限）。
   - **价格数字未取到**：定价页正文只抓到 FAQ（价格卡片为 JS 渲染），具体美元金额**待核实**。
   - 来源：<https://readest.com/pricing>
   - 证据类型：官方页面｜置信度：高（额度与权益）；价格：低（未核实）

4. **微信读书 10.3.1 的商店页把「AI + 听书 + 社交 + 数据」四件事写成卖点，订阅价可核对。**
   - 原文：百万正版书籍 / 榜单 / 主题书单；**书中讨论交流**（浏览其他读者观点、参与讨论）；**全文朗读 + 书籍讲解 + 有声书**；**记录每日阅读数据**（查阅读历史与笔记）；**AI 导读**（快速了解书籍内容）与 **AI 问书**（概念解释）。
   - 价格（App Store 订阅说明原文）：连续包月 **19 元/月**、月卡 **30 元/月**、季卡 **60 元/季**、年卡 **228 元/年**；内购列表另见「付费会员年卡 ¥168.00」「30 天阅读挑战 ¥5.00」。
   - 数据声明：与身份关联——购买项目、**联系人**、搜索历史记录、标识符、使用数据、诊断。评分 **4.9 / 172 万**，版本 **10.3.1（12 月 9 日）**，236.5 MB。
   - 二手（未回源，**低置信**）：AI 大纲、划线提问、AI 翻译、本地导入 EPUB/TXT/PDF、多端同步、**读书排名**——来自导航站转述 <https://www.1920m.com/sites/weread.html>，与 round3 记录的「官方 Skill 只读六项」不冲突但**未逐条核实**。
   - 来源：<https://apps.apple.com/cn/app/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6/id952059546>
   - 证据类型：应用商店页（官方）｜置信度：高（功能与价格）；二手功能：低

5. **掌阅是本轮唯一在商店页声明「跨 App 追踪」的阅读器。**
   - 原文：「以下数据可能会用于在其他公司的 App 和网站中追踪你：标识符、使用数据」；关联数据含购买项目、财务信息、联系信息、用户内容、搜索历史记录、标识符、使用数据。
   - 功能原文：支持 **epub / txt / pdf 等本地书免费导入**与多设备同步、自定义封面 / 阅读背景 / 字体、**阅读全程纯净无广告**、**20 种音色**（舒适音色与方言音色）、书库含有声书与漫画、率先支持「断更赔付」。
   - 内购可见：1 个月自动续订会员 ¥25.00、包月套餐1 ¥18.00、畅读套餐17 ¥198.00。评分 **4.3 / 4.9 万**，版本 **8.6.3（11 月 22 日）**。
   - 来源：<https://apps.apple.com/cn/app/%E6%8E%8C%E9%98%85-%E5%BC%95%E9%A2%86%E5%93%81%E8%B4%A8%E9%98%85%E8%AF%BB/id463150061>
   - 证据类型：应用商店页（官方）｜置信度：高

6. **ElevenReader 把「免费 TTS 额度」做成了可对标的数字，并把声景挂进听书。**
   - Free：$0，**每月 10 小时文本转语音**（官方类比「约一本 400 页书」）、1000+ 音色、90+ 语言、**4.0x 语速 + 睡眠定时 + 书签**、Web 与移动端同步、数千本免费有声书。
   - Ultra：**$11/月 或 $99/年（年付折 $8.25/月）**；上传内容每天 24 小时不限量、**200,000+ 付费有声书（每月 20 小时）**、**离线下载**、**每个角色独立音色（Character Voices）**、自定义音色、**智能导入（跳过页眉 / 页脚 / 填充文本）**、优先支持；页面另列「Set the scene with cinematic soundscapes」。
   - 上传格式：PDF、DOCX、EPUB、Markdown、TXT。自述 **500 万+ 安装、4.7 分 / 7 万评分、Apple 奖项决赛**（自述，未第三方核）。
   - 来源：<https://elevenreader.io/>
   - 证据类型：官方页面｜置信度：高（额度与价格）；规模为自述

7. **Audible 的「听读同步」是三件套，不只是高亮。**
   - 原文：**WhisperSync for Voice**（Kindle 电子书与 Audible 有声书之间切换不丢位置）、**Immersion Reading**（朗读时文本实时高亮）、**Page Sync**（跳到正文任意页，音频自动跟随）；另有可调语速、离线下载、**睡眠定时**、CarPlay / Apple Watch / Alexa 免手播放、**Kids Profile**、书签、**Maven**（AI 发现助手，可问「8 小时以内的惊悚小说」）、**listening challenges**。
   - 数据声明关联身份含 **位置**。评分 4.9 / 570 万，版本 4.84.1。
   - 来源：<https://apps.apple.com/us/app/audible-audiobooks-podcasts/id379693831>
   - 证据类型：应用商店页（官方）｜置信度：高

8. **Kindle 与 Apple Books 都把「连续天数 / 目标 / 教练」写进商店页第一屏——绩效化是行业默认，不是微光的默认。**
   - Kindle：「Set a yearly reading goal and take on seasonal challenges」「Keep your daily and weekly reading streaks going」「See real page numbers, what percent of the book you've read, and **time left in the chapter or book, based on your reading speed**」「reading ruler」；数据关联含 **位置**；评分 4.9 / 590 万，版本 7.72（Dec 3）。
   - Apple Books：「Set a reading goal to encourage yourself to read daily」「Track reading streaks and how many books you've read this year」「Get reminders and coaching」；**无需订阅**；无障碍声明含 VoiceOver、Voice Control、Larger Text、Dark Interface、Differentiate Without Color Alone、Sufficient Contrast、Reduced Motion；数据关联含财务信息与搜索历史。
   - 来源：<https://apps.apple.com/us/app/amazon-kindle/id302584613>、<https://apps.apple.com/us/app/apple-books/id364709193>
   - 证据类型：应用商店页（官方）｜置信度：高

9. **The StoryGraph 的「防剧透」用在社交上，而不是 AI 上：评论按进度解锁。**
   - 原文：buddy read 的「live reactions」**对其他参与者锁定，直到他们读到那一点**（Comments are locked for other participants until they reach that point in their reading）；另有 **Content Warnings**、半星/四分之一星、**DNF & Owned** 一键标记、**Reading Journal**（私密笔记与进度）、**Up Next Queue（接下来 5 本）**、自定义标签与清单、阅读挑战、读书会投票、机器学习推荐、Goodreads 导入；免费 + Plus。
   - 来源：<https://www.thestorygraph.com/>
   - 证据类型：官方页面｜置信度：高（功能）；Plus 价格未取到（**待核实**）

10. **潮汐把「混音空间 + 呼吸法 + 分享卡 + 离线模式」做成了阅读场景可直接借用的四件套。**
    - 原文：**混音空间**（「创作你自己的专属声音」）、**离线模式**（为飞行 / 断网设计）、**音乐融合播放**（一边听歌一边听自然声）、**分享卡片**、呼吸法含 **平衡 / 减压 / 4-7-8 / 安睡 / 箱式**五种、**轻唤醒 Natural Wake-up**、**数字天气动态铃声**、番茄钟 / 倒计时 / 无限计时 + 专注白名单 + 翻转专注、睡眠监测与梦话鼾声记录、HRV；适配 iOS 27 / Liquid Glass / StandBy / 灵动岛 / 实时活动。
    - 价格：潮汐 Plus 连续包月 **¥18.00**、连续包年 **¥198.00**、连续包周 **¥9.90**、**声音卡 ¥8.00/月**。数据关联含 **健康与健身**；未关联含 **位置**。评分 4.8 / 15 万，版本 5.16.0。
    - 来源：<https://apps.apple.com/cn/app/%E6%BD%AE%E6%B1%90-.../id1077776989>
    - 证据类型：应用商店页（官方）｜置信度：高

11. **Noisli 的免费/付费分界是「声数 + 时长 + 高级计时器」，可作为声景产品的定价参照。**
    - Free：16 种声音、**每天 1.5 小时流式播放**、3 个精选歌单、5 个收藏、简单计时器、简单文本编辑器；Pro **$10/月（年付）**：28 种声音、无限播放、10 歌单、10 收藏、**高级计时器、Oscillation、Shuffle、自定义背景色**；Business $24/月（2 人）。仅面向桌面浏览器。
    - 来源：<https://www.noisli.com/pricing>
    - 证据类型：官方页面｜置信度：高

12. **Endel 的「自适应」输入里包含位置与心率——这正是微光不能照抄的部分。**
    - 原文：声景「reacts to inputs like time of day, weather, heart rate, and location」；Apple Watch 独立生成；Autoplay 全天候自动选场景；自述 400 万+ 下载、Apple Watch 年度应用 2020、Product Hunt Golden Kitty 2022、Microsoft Store 2024 Rising Star；效果数字（#1 专注、7x、3.6x 减压、95%）为**厂商自述**，其方法学注脚指向 Csikszentmihalyi 的经验取样法，**未第三方核**。
    - 来源：<https://endel.io/>
    - 证据类型：官方页面｜置信度：高（机制）；低（效果数字）

13. **Readwise Reader 的「回顾 + 导出」是微光手账最直接的对照物，且它把导出做成了生态。**
    - 原文：Daily Review（间隔重复重访划线，邮件或 App）、导出到 **Obsidian / Notion / Roam / Evernote / Logseq**、**公开 API（API-first）**、RSS / 邮件通讯 / YouTube 字幕 / 推特长文 / PDF / EPUB 统一收件箱、**离线全文搜索**、键盘流、Ghostreader（AI 问答 / 定义术语 / 简化语言）、TTS；「local-first web app + iOS + Android」；价格 **$9.99/月（年付）或 $12.99/月（月付）**，30 天试用，学生 / 教育 / 非营利 / 军人 / 急救人员及「美元定价不合理地区」五折。
    - 来源：<https://readwise.io/reader>
    - 证据类型：官方页面｜置信度：高

14. **KOReader 与 Freda 证明「无账号 + 本地文件 + 自带书源」的桌面/墨水屏路线仍然活着。**
    - KOReader（AGPL）：PDF / DjVu / CBT / CBZ / EPUB / FB2 / Mobi / DOC / RTF / HTML / CHM / TXT；扫描件可用内置 **K2pdfopt** 重排；StarDict 词典、Wikipedia、Google Translate、**自建 OPDS 与 RSS**、Wallabag、calibre 集成；**自定义 UI 无动画**（"custom UI without animation, with paginated menus"）；插件扩展；仅接受 Liberapay 捐赠。
    - Freda（Windows / Android，免费 + 内购扩展）：EPUB / MOBI / FB2 / HTML / TXT；划线、书签、批注；接入 Gutenberg / Internet Archive 等在线目录；**OneDrive / DropBox / Synology NAS** 取书；可同步书架。
    - 来源：<https://github.com/koreader/koreader>、<https://turnipsoft.com/freda/>（后者为检索摘要，未回源）
    - 证据类型：一手源码 README｜置信度：高（KOReader）／中（Freda）

15. **BookFusion 把「社交共读」做成了默认私密、逐条授权。**
    - 原文：「Read alone, or invite friends into a book, an article, or a PDF and talk about it in context. You decide who sees what, **down to a single highlight. Nothing is public by default**」；支持书籍 / EPUB / PDF / 漫画 / 网页文章；Calibre 导入；Web / iOS / Android / e-ink 同步、离线；划线、笔记、标签；**自然语音朗读 + 语速 + 跨设备同步**；机构侧提供 DRM 与按人撤销访问。自述 120 万用户（**未第三方核**）。免费档云端 15 本的说法来自**用户评论**，非官方条款（低置信）。
    - 来源：<https://www.bookfusion.com/>
    - 证据类型：官方页面｜置信度：高（功能）；低（规模与免费额度）

16. **Literal 把「阅读日志」拆成可复制的四个字段，并开放 GraphQL API。**
    - 原文（检索摘要，站点 403 未回源）：日志含 **Reviews（不限长、真实排版）**、**Ratings（1–5 星，可选）**、**Moments（引文与页码）**、**Reading dates（起止日期 + 日历视图）**、自定义书架；支持 Goodreads 与 StoryGraph 导入、条码扫描；2026-06 更新「每本书页新增 Similar books 书架」与「读者头像堆叠 + 大数字缩写」；**公开 GraphQL API**（读操作多数免认证，写操作与个人数据需 Bearer token）；免费。
    - 来源：<https://literal.club/reading-journal>、<https://literal.club/changelog>、<https://literal.club/developers>
    - 证据类型：官方页面（检索摘要，未回源）｜置信度：中

17. **Calm 与 Headspace 的价格 / 内容规模可核对，但两者对阅读场景都不可迁移。**
    - Calm（`calm.com` 403，取自其订阅页检索摘要）：年付 **$79.99**、7 天试用、**Calm for Life 一次性 $499.99**；自述 500+ Sleep Stories、soundscapes、guided sleep meditations、60 秒 Breathe Bubble。Help Center 另有一篇 2026-02-10 的「Calm App Pricing Update」说明**年度订阅正在涨价**（具体涨幅未取到，**待核实**）。
    - Headspace（首页可抓）：订阅含 **1,000+ 专家主导练习**、wind downs、**soundscapes**、sleepcasts、心理健康教练；另有学生 / 家庭 / 礼物方案；**价格未在首页**（`/pricing` 404，**待核实**）。
    - 来源：<https://www.calm.com/freetrial/plans>（摘要）、<https://www.headspace.com/>
    - 证据类型：官方页面（部分为摘要）｜置信度：中

18. **Speechify / Speech Central / Storytel 的关键数字来自第三方对比与帮助中心，未逐条回源。**
    - Speechify：Premium **$139/年**、逐词高亮、最高 **4.5x**、免费档 10 个标准音色 / 1.5x / 5 个文件（来自其自家博客与第三方对比）。
    - Speech Central：一次性买断约 **$9.99（iOS）/ $8.99（Android）/ $7.99（Windows）**；支持 PDF / EPUB / Word / PPT / HTML / RTF / Markdown / TXT；可选清理页眉 / 脚注 / 引文 / 链接；扫描件与双栏 PDF；iPhone / iPad / Mac 位置与播放列表同步；离线 Apple 系统音色 + 可选 Kokoro 包。
    - Storytel（帮助中心）：睡眠定时、离线下载（第三方称最多 100 本、每 30 天需联网一次）、语速 **0.5x–2.0x**、带笔记的书签、**Voice Switcher**、Kids Mode、Listening Goal、同一本书「读 / 听」切换。
    - 来源：<https://speechify.com/blog/speechify-vs-elevenreader/>、<https://www.murmurtts.com/compare/speechify-alternatives>、<https://support.storytel.com/hc/en-001/articles/360010485739-Audiobook-Player>
    - 证据类型：官方博客 / 官方帮助中心 / 第三方评测（均为检索摘要）｜置信度：中

19. **微光自身的规格已经写明多处「未落地 / 已放弃」，这些是最便宜的差异化修复点。**
    - §4.4 书摘卡：「**当前只有 API，UI 未接线、无样张、对比度未人工复算，不得判为通过**」；单卡 300 字上限仍走「缩字号后截断为『……』」，R13 建议的「超出续页、不做省略号截断」**未实现**。
    - §3.6 旅程页：「**未落地：导出已放弃**」；书脊竖排书名用 `v_flex` 逐字堆叠，长外文书名观感未眼验。
    - §8 第 18 项：听书时声景压低目标 −12 dB、停止后 1.2 s 恢复，但「**600 ms 压低斜坡未落地**（声景侧只有布尔压低接口）」。
    - §2.2：原生侧**没有强制颜色通道**（`crates/**` 无 `forced_color` / `high_contrast`），「强制颜色下移除」只能由减少动效 / `GLOW_EINK` 近似。
    - §7.1：`Locate.pulse` 正文已消费（`web/src/reader.ts:3046`），桌面三处仍固定 `pulse: None`（`crates/desktop/src/app/actions.rs:1831` / `1837` / `2907`），**尚未接线**。
    - §8 第 23 项：4-7-8 呼吸法被标注「**证据较弱**」，默认 6 次/分。
    - 来源：`DESIGN.md`（本仓，v2.4 首行 + v2.5 就地修订）
    - 证据类型：一手规格文档｜置信度：高

20. **本轮新核实的一条 round3「待核实」：盲盒书 / 书内地图 / AI 插画仍无可用一手数据；Apple Design Awards 页面仍为 JS 渲染。** 本轮两次尝试（Exa 429、页面 403/JS）均未取得一手来源，**维持「待核实」，不写结论**。

## 矩阵 A · 25 款产品 × 13 个功能组

图例：✅ 官方页面明确具备｜⚠️ 部分 / 有条件 / 付费档｜❌ 官方页面明确不提供｜— 未核实（本轮未抓到官方页面，**不等于没有**）。
来源编号见「来源清单」。

| # | 产品 | 导入格式 | 书架整理 | 阅读排版 | 划线批注 | 听书 TTS | 声景/电台 | AI 共读 | 手账回顾 | 同步备份 | 导出分享 | 无障碍 | 隐私离线 | 定价 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Readest | ✅ S1 | ✅ S1 | ✅ S1 | ✅ S1 | ✅ S1 | — | ⚠️ S1/S2 | — | ✅ S2 | ✅ S1/S2 | ⚠️ S1 | ⚠️ S1/S2 | ✅ S2 |
| 2 | KOReader | ✅ S3 | ⚠️ S3 | ✅ S3 | ⚠️ S3 | ⚠️ S3 | — | ❌ S3 | — | ⚠️ S3 | ⚠️ S3 | ⚠️ S3 | ✅ S3 | ✅ S3 |
| 3 | BookFusion | ✅ S4 | ✅ S4 | ✅ S4 | ✅ S4 | ✅ S4 | — | — | — | ✅ S4 | ⚠️ S4 | — | ⚠️ S4 | ⚠️ S4 |
| 4 | Readwise Reader | ✅ S5 | ✅ S5 | ✅ S5 | ✅ S5 | ✅ S5 | — | ✅ S5 | ✅ S5 | ✅ S5 | ✅ S5 | — | ⚠️ S5 | ✅ S5 |
| 5 | Apple Books | ⚠️ S6 | ✅ S6 | ✅ S6 | ⚠️ S6 | ✅ S6 | — | — | ✅ S6 | ✅ S6 | ⚠️ S6 | ✅ S6 | ⚠️ S6 | ✅ S6 |
| 6 | Kindle | ✅ S7 | ✅ S7 | ✅ S7 | ✅ S7 | ✅ S7 | — | — | ✅ S7 | ✅ S7 | ⚠️ S7 | ✅ S7 | ⚠️ S7 | ✅ S7 |
| 7 | Audible | ❌ S8 | ✅ S8 | ❌ S8 | ⚠️ S8 | ✅ S8 | ⚠️ S8 | ⚠️ S8 | ✅ S8 | ✅ S8 | ⚠️ S8 | ✅ S8 | ⚠️ S8 | ✅ S8 |
| 8 | 微信读书 | ⚠️ S9 | ✅ S9 | ✅ S9 | ✅ S9 | ✅ S9 | — | ✅ S9 | ✅ S9 | ✅ S9 | ⚠️ S9 | — | ⚠️ S9 | ✅ S9 |
| 9 | 掌阅 | ✅ S10 | ✅ S10 | ✅ S10 | ⚠️ S10 | ✅ S10 | — | — | — | ✅ S10 | ⚠️ S10 | — | ❌ S10 | ✅ S10 |
| 10 | 豆瓣阅读 | ❌ S11 | ✅ S11 | ⚠️ S11 | ✅ S11 | ⚠️ S11 | — | — | — | ⚠️ S11 | ✅ S11 | — | — | ⚠️ S11 |
| 11 | Freda | ✅ S12 | ⚠️ S12 | ✅ S12 | ✅ S12 | ⚠️ S12 | — | — | — | ⚠️ S12 | ⚠️ S12 | — | ✅ S12 | ✅ S12 |
| 12 | Literal | — | ✅ S13 | — | ✅ S13 | — | — | — | ✅ S13 | ✅ S13 | ✅ S13 | — | ⚠️ S13 | ✅ S13 |
| 13 | The StoryGraph | — | ✅ S14 | — | — | — | — | ⚠️ S14 | ✅ S14 | ✅ S14 | ⚠️ S14 | — | ⚠️ S14 | ✅ S14 |
| 14 | Bookly | — | ✅ S15 | — | — | — | — | — | ✅ S15 | ⚠️ S15 | ⚠️ S15 | — | — | ⚠️ S15 |
| 15 | ElevenReader | ✅ S16 | ⚠️ S16 | ❌ S16 | ⚠️ S16 | ✅ S16 | ⚠️ S16 | ⚠️ S16 | — | ✅ S16 | ⚠️ S16 | — | ⚠️ S16 | ✅ S16 |
| 16 | Speechify | ✅ S17 | ⚠️ S17 | ❌ S17 | ⚠️ S17 | ✅ S17 | — | ⚠️ S17 | — | ✅ S17 | ⚠️ S17 | ✅ S17 | ⚠️ S17 | ✅ S17 |
| 17 | Speech Central | ✅ S18 | ⚠️ S18 | ❌ S18 | ⚠️ S18 | ✅ S18 | — | — | — | ✅ S18 | ⚠️ S18 | ✅ S18 | ✅ S18 | ✅ S18 |
| 18 | Storytel | ⚠️ S19 | ✅ S19 | ⚠️ S19 | ✅ S19 | ✅ S19 | — | — | ✅ S19 | ✅ S19 | — | — | ⚠️ S19 | ✅ S19 |
| 19 | Calm | — | — | — | — | ⚠️ S20 | ✅ S20 | — | — | ✅ S20 | — | — | ⚠️ S20 | ✅ S20 |
| 20 | Headspace | — | — | — | — | ⚠️ S21 | ✅ S21 | — | — | ✅ S21 | — | — | ⚠️ S21 | ⚠️ S21 |
| 21 | Endel | — | — | — | — | — | ✅ S22 | — | — | ✅ S22 | — | — | ❌ S22 | ⚠️ S22 |
| 22 | Noisli | — | — | — | — | — | ✅ S23 | — | — | ✅ S23 | — | — | ✅ S23 | ✅ S23 |
| 23 | 潮汐 | — | — | — | — | — | ✅ S24 | — | ✅ S24 | ✅ S24 | ✅ S24 | — | ⚠️ S24 | ✅ S24 |
| 24 | 墨园 | — | ⚠️ S25 | — | — | — | ⚠️ S25 | — | ✅ S25 | ⚠️ S25 | — | — | ⚠️ S25 | ⚠️ S25 |
| 25 | Readmate | ✅ S26 | ✅ S26 | ⚠️ S26 | ✅ S26 | — | — | — | ✅ S26 | ⚠️ S26 | ✅ S26 | — | ✅ S26 | ✅ S26 |

**矩阵 A 的读法（研究者推断，非来源原话）**：13 组里，**没有任何一格是「25 款全部 ✅」**；「手账回顾」组只有 8 款具备，其中**只有微光把回顾做成零绩效**（见发现 8 与 §3.6）；「隐私离线」组里能拿到「本地优先 + 无账号 + 开源」三项的只有 KOReader / Freda / Noisli / Readmate，**没有一家同时具备 AI 共读**。

## 矩阵 B · 60 项功能 × 谁做了（只写我核实过的）

格式：`✅ 产品（来源）`＝官方页面明确具备；`⚠️`＝有条件 / 付费档 / 部分；「空白」＝**在我抓取到的官方页面中未见**（不等于不存在）。

**A 导入与格式（5）**
1. EPUB / MOBI / AZW3：✅ Readest、KOReader、BookFusion、Readwise、Kindle、掌阅、Freda、ElevenReader、Speech Central、Readmate｜⚠️ 微信读书（二手称支持本地导入）
2. PDF（文本型；KOReader 另有 K2pdfopt 重排、Speech Central 支持扫描件与双栏）：✅ KOReader、Readest、Readwise、掌阅、ElevenReader、Speech Central｜⚠️ BookFusion
3. TXT 与编码切换：✅ KOReader、Readest、掌阅、Freda｜空白：微信读书 / 豆瓣阅读（商店页未提）
4. 网页剪藏 / RSS：✅ Readwise（RSS / 通讯 / YouTube 字幕 / 推特长文）、KOReader（RSS）、BookFusion（文章）、Readest（Send-to-Readest 邮箱，付费包）｜**空白：其余 21 款**
5. 自建 OPDS / 书源：✅ KOReader、Readest（Audiobookshelf）、BookFusion（Calibre）｜**空白：其余 22 款**（微光能力 04 已有）

**B 书架与整理（3）**
6. 阅读状态（在读 / 想读 / 完读 / 搁置 / DNF）：✅ StoryGraph（含 DNF & Owned）、Readwise、BookFusion、微信读书、Kindle（Wish List）｜**空白：KOReader / Freda / 掌阅（商店页未提）**
7. 标签 / 自定义集合：✅ StoryGraph、Literal、BookFusion、Readwise、Kindle（collections）、Bookly｜**空白：KOReader（商店页未提）**
8. 元数据编辑 / 换封面：✅ 掌阅（自定义封面）、Readest、BookFusion｜**空白：微信读书 / Kindle / Apple Books（商店页未提）**

**C 阅读排版（6）**
9. 字体 / 字号 / 行距 / 版心 / 边距：✅ 全部阅读器（Readest、KOReader、Kindle、Apple Books、BookFusion、掌阅、Freda）
10. 多主题 / 背景色：✅ Readest（内置 + 自定义主题）、Kindle、Apple Books、掌阅、BookFusion｜**空白：KOReader（只有对比度与字体控制）**
11. 分页 / 滚动（含双页、多栏）：✅ Readest（分页 1–4 栏、滚动、双页跨页）、Kindle、Apple Books（纵向滚动）、BookFusion｜**空白：ElevenReader / Speechify / Speech Central（纯听）**
12. 自动滚动（提词器式）：✅ Readest（25%–500%，步进 5%，分页模式用边缘擦入）｜**空白：其余 24 款**
13. 并排对照阅读（parallel read）：✅ Readest（两本书同步滚动、可拖分隔条）｜**空白：其余 24 款**
14. 逐段翻译 / 双语对照：✅ Readest（DeepL / Google / Azure / Yandex / 自带 AI，逐段下方对照）｜⚠️ KOReader（Google Translate 查词）｜**空白：其余 23 款**

**D 划线批注（5）**
15. 多色划线：✅ Readest、Readwise、KOReader、BookFusion、微信读书、Kindle、Freda
16. 批注（Readest 支持 Markdown）：✅ Readest、Readwise、BookFusion、微信读书、Kindle、StoryGraph（Reading Journal）、Literal、豆瓣阅读
17. 复制带出处（citation）：✅ Readest（Copy with Citation，可带章节与页码，默认关）｜**空白：其余 24 款**
18. 划线分享卡（模板 / 长图）：✅ Readest（4 版式 × 4 配色 × 2 字体 × 4 形状 + 书籍信息 + 回链二维码）、Readmate（全模板 + 长图，¥18 买断）｜⚠️ 潮汐（分享卡，非划线）｜**空白：其余 22 款**
19. 划线回顾（每日重逢 / 间隔重复）：✅ Readwise（Daily Review）、Readmate（每天带回一句）｜⚠️ StoryGraph（Reading Journal，非自动）｜**空白：其余 21 款**

**E 听书 TTS（6）**
20. 内置朗读：✅ Readest、Readwise、BookFusion、微信读书、掌阅（20 音色）、ElevenReader、Speechify、Speech Central、Storytel、Audible、Kindle（Immersion Reading）
21. 逐词 / 逐句高亮同步：✅ Readest（逐词）、Speechify（逐词）、Audible（Immersion Reading 实时高亮）｜⚠️ 微光（逐句）
22. 语速调节：✅ 全部听书产品；可核对数字：ElevenReader 4.0x（免费）/ Speechify 4.5x（付费）/ Storytel 0.5–2.0x
23. 睡眠定时：✅ Audible、Storytel、ElevenReader、Readest｜**空白：微信读书 / 掌阅（商店页未提）**
24. 离线 / 本地语音：✅ Readest（自带 OpenAI 兼容语音 + 按章下载音频）、Speech Central（离线 Apple 音色 + Kokoro 包）、KOReader｜⚠️ ElevenReader（离线为 Ultra）
25. 多音色 / 角色音色：✅ ElevenReader（1000+ 音色 / 90+ 语言 / Ultra 角色音色 + 自定义音色）、掌阅（20 种含方言）、Speechify｜**空白：微信读书（商店页只写「全文朗读」）**

**F 氛围声景 / 电台（6）**
26. 自然声景混音：✅ 潮汐（混音空间）、Noisli（28 声）、Calm、Headspace｜**空白：全部阅读器**（微光六轨是例外）
27. 实时生成式 / 程序化声景：✅ Endel（实时生成，随时间 / 天气 / 心率 / 位置）、Noisli（Oscillation / Shuffle）、BookTuning（浏览器实时合成 5 声景）｜**空白：其余 21 款**
28. 睡眠渐弱 / 定时：✅ Audible、Storytel、ElevenReader、Noisli（高级计时器）、潮汐｜⚠️ 微光（末 60 秒渐弱，DESIGN §8 第 18 项）
29. 视觉舞台（着色器 / 生成式视觉）：✅ Endel（每个声景配生成式视觉）、潮汐（沉浸声音场景）｜**空白：全部阅读器**
30. 呼吸练习：✅ 潮汐（平衡 / 减压 / 4-7-8 / 安睡 / 箱式）、Calm（60 秒 Breathe Bubble）、Headspace｜**空白：其余 22 款**（微光呼吸室是例外）
31. 专注 / 番茄计时：✅ 潮汐（番茄 / 倒计时 / 无限 + 白名单 + 翻转专注）、Noisli、BookTuning（15/25/45/60 或 5–120 分钟，1–4 轮）｜**空白：其余 22 款**

**G AI 共读（6）**
32. 段落问答：✅ Readwise（Ghostreader）、Readest（Notebook 的 AI 页）、微信读书（AI 问书 / 划线提问，二手）｜**空白：其余 21 款**
33. 人物图谱：✅ Readest（X-Ray，7 类实体）｜**空白：其余 24 款**（微光能力 14 是例外）
34. 防剧透边界（仅已读）：✅ Readest（X-Ray 只用当前页之前，往回翻重新隐藏）、StoryGraph（buddy read 评论按进度解锁）｜**空白：其余 23 款**
35. AI 摘要 / 大纲：✅ 微信读书（AI 导读；AI 大纲为二手）、Readwise（Ghostreader 简化语言）｜**空白：其余 23 款**
36. AI 翻译：✅ Readest（AI 翻译器）、微信读书（AI 翻译，二手）｜**空白：其余 23 款**
37. AI 选书 / 推荐：✅ Audible（Maven）、StoryGraph（机器学习推荐）、微信读书（AI 导读含推荐？）｜**空白：其余 22 款**

**H 手账与回顾（6）**
38. 阅读记录 / 统计：✅ Apple Books、Kindle、微信读书、Bookly、StoryGraph、Literal、BookFusion｜**空白：KOReader / Freda / 掌阅（商店页未提）**
39. 阶段 / 年度回顾：✅ 微信读书（阅读数据）、Bookly（周 / 月 / 年报告）、Readmate（2026 上线年度回顾）、墨园（图鉴）｜**空白：其余 21 款**（微光 §3.6 旅程页是例外）
40. 心情 / 情绪记录：✅ StoryGraph（mood 筛选与统计）、潮汐（情绪场景）｜**空白：其余 23 款**
41. 目标与连续天数：✅ Apple Books（目标 + 连续 + 提醒教练）、Kindle（年度目标 + 每日 / 每周连续 + 季节挑战）、Bookly、Audible（listening challenges）、StoryGraph（阅读挑战）｜**空白：其余 20 款**
42. 完读仪式 / 票根：✅ 墨园（稀有度图鉴，**与微光禁令冲突**）｜**空白：其余 24 款**（微光完读票根是例外）
43. 写给未来 / 明信片：✅ FutureMe（round3）｜**空白：25 款全部**

**I 同步与备份（5）**
44. 账号云同步：✅ Readest、Readwise、BookFusion、微信读书、掌阅、Kindle、Apple Books、Audible、ElevenReader、Speechify、Speech Central、Storytel、Literal、StoryGraph、Bookly、潮汐、Calm、Headspace、Endel
45. 自有云 / 自建同步：✅ Readest（WebDAV / Google Drive / OneDrive / iCloud Drive / S3，付费包）、Freda（OneDrive / DropBox / Synology NAS）、KOReader（OPDS / Wallabag / FTP / SSH）｜**空白：其余 22 款**
46. 端到端加密：✅ 微光（GitHub 私有仓库 + 本地同步盘 E2EE）｜**空白：25 款竞品官方页面均未声明 E2EE**
47. 备份包导出 / 恢复：✅ 微光（`.glowbackup`）｜**空白：25 款竞品官方页面均未提备份包**
48. 离线可用：✅ KOReader、Readest、Freda、BookFusion、Kindle、Apple Books、Audible、Storytel、ElevenReader（Ultra）、Speech Central、潮汐（离线模式）、Noisli（网页）｜⚠️ 微信读书 / 掌阅（未明确）

**J 导出与分享（3）**
49. Markdown / Obsidian / Notion / CSV：✅ Readwise（Obsidian / Notion / Roam / Evernote / Logseq）、Readest（Markdown 复制 + Readwise / Notion / Obsidian 同步 + Anki 词表）、Bookly（CSV，第三方称能力有限）｜**空白：其余 22 款**
50. 图片卡导出：✅ Readest（Quote Card）、Readmate、潮汐（分享卡）｜**空白：其余 22 款**
51. 公开 API / 只读接口：✅ Readwise（API-first）、Literal（GraphQL）｜**空白：其余 23 款**（微信读书官方 Skill 为只读六项，round3 已记录）

**K 无障碍（3）**
52. 读屏支持：✅ Apple Books（VoiceOver + Voice Control）、Kindle（VoiceOver + 屏幕阅读器）、Audible（自述面向视障 / 阅读障碍）、Speechify（自述面向阅读障碍）｜⚠️ 微光（原生面无强制颜色通道，§2.2 平台落差）
53. 减少动态 / 减动：✅ Apple Books（Reduced Motion）｜**空白：其余 24 款官方页面未声明**（微光 §6.3 严格 0 FPS 是例外）
54. 高对比 / 强制颜色 / 大字：✅ Apple Books（Differentiate Without Color Alone、Sufficient Contrast、Larger Text）、Kindle（Sufficient Contrast、Larger Text、Differentiate Without Color Alone）｜⚠️ KOReader（可调文本对比度）

**L 隐私与离线（4）**
55. 本地优先 / 无账号：✅ KOReader、Freda、Noisli（网页）、Readmate（数据与凭证存本机）、墨园（自述无开发者服务器）｜⚠️ Readest（本地优先 Web 应用，但同步走账号）
56. 数据收集声明（App Store）：**可核对的负面清单**——掌阅（**跨 App 追踪**：标识符 + 使用数据）、微信读书（联系人 + 搜索历史 + 标识符）、Kindle 与 Audible（**位置**）、Apple Books（财务信息 + 搜索历史）、潮汐（**健康与健身**）｜**空白：KOReader / Freda / Noisli 无商店数据声明**
57. 隐私锁（内容级）：**空白：25 款竞品官方页面均未提「手账 / 笔记隐私锁」**（微光能力 27 是唯一实现）
58. 开源可审计：✅ KOReader（AGPL）、Readest（AGPL-3.0）、KOReader 插件生态｜**空白：其余 23 款**

**M 定价（3）**
59. 免费可用（无需付费即可读完一本书）：✅ KOReader、Readest（Free）、Freda、Apple Books（无订阅）、Kindle（数千本免费书 + 图书馆借阅）、微信读书（免费 + 无限卡）、ElevenReader（10 小时/月）、Speech Central（每日免费额度）、Noisli（16 声 / 1.5 小时/天）、StoryGraph、Literal、Bookly
60. 订阅 / 买断价格（已核实的数字）：微信读书 19/30/60/228 元；掌阅 ¥25/月、¥198；潮汐 Plus ¥18/月、¥198/年、声音卡 ¥8/月；Readwise $9.99/月（年付）/ $12.99/月；ElevenReader Ultra $11/月 或 $99/年；Calm $79.99/年 + 终身 $499.99；Noisli Pro $10/月（年付）、Business $24/月；Speechify Premium $139/年；Speech Central 一次性 $9.99 / $8.99 / $7.99；Readmate ¥18 一次性买断；Readest 订阅 + Lifetime 双包（**金额待核实**）

## ① 治愈向阅读产品的「必备 / 加分 / 禁忌」三档

**必备（缺一项就会被当成「不能读」）**
- EPUB / TXT 导入 + 编码不乱码；分页与滚动双模式；字体 / 字号 / 行距 / 版心可调；至少 3 套主题含夜间；目录、全书搜索、书签、阅读位置（CFI 级可恢复）；多色划线 + 批注 + 回到原文；离线可读；跨设备进度同步（或明确说明不提供）。
  - 证据：Readest / Kindle / Apple Books / BookFusion / 掌阅 / KOReader 的官方页面均把这几项写在首屏；反证是 ElevenReader / Speechify / Speech Central 明确不做排版（纯听），因此它们**不构成阅读器竞品**。
- 睡眠定时与语速调节（听书）；睡前渐弱（治愈向的隐性必备，BookTuning 把它做成了用户请求出来的功能）。
  - 证据：Audible / Storytel / ElevenReader 官方页面；BookTuning 睡前模式（round3）。

**加分（决定「高级 / 优雅 / 有趣」）**
- 划线分享卡与长图（Readest、Readmate 各自验证）；复制带出处（仅 Readest）；划线每日重逢（Readwise、Readmate）；逐段双语对照与并排阅读（仅 Readest）；防剧透人物图谱（仅 Readest）；零绩效的阶段回顾（仅微光）；程序化声景 + 视觉舞台（Endel / 潮汐 / 微光）；呼吸练习（潮汐 / Calm / 微光）；本地优先 + E2EE + 隐私锁（仅微光）。

**禁忌（治愈向产品做了就掉档，且多数竞品已经踩了）**
- 连续天数 / 断签 / 排行榜 / 百分比对比（Apple Books、Kindle、微信读书、Bookly、Audible 全部踩）；稀有度与图鉴解锁（墨园）；跨 App 追踪（掌阅）；位置与健康数据采集（Kindle / Audible / 潮汐）；把「AI 总结」当作阅读的替代品（微信读书 AI 导读 / AI 大纲的方向）；奖励型庆祝动效与成功 Toast（微光 DESIGN §2.3 已禁）。
  - 证据：各产品 App Store / 官网原文；微光禁令见 `DESIGN.md` §2.3。

## ② 微光可独占的 5 个差异化位（每条都有竞品空白证据）

1. **「防剧透 × 本地优先 × 锁态 × E2EE」四件套**
   - 空白证据：Readest X-Ray 是唯一同类功能，但**需 Plus/Pro/Full Customization + 自带 AI key**，且「kept on this device and isn't synced」；微信读书 / 掌阅有 AI 但账号 + 身份关联数据；KOReader / Freda 本地但无 AI。
   - 微光落点：能力 14 + 15（BYOK / 本地模型）+ 16（按进度截断）+ 27（隐私锁）+ 30（E2EE）。
2. **零绩效的阶段回顾 + 可导出**
   - 空白证据：Apple Books / Kindle / Bookly / Audible / 墨园全部带连续天数、目标或稀有度；25 款里**没有一款**提供「零数字、零排名、可导出 PNG 的阶段回顾」。
   - 微光落点：§3.6 旅程页（已零绩效，**导出已放弃 → 建议捡回**）。
3. **「这本书 / 这一章」作为声景与舞台的输入**
   - 空白证据：Endel 的输入是时间 / 天气 / 心率 / **位置**；潮汐与 Noisli 是固定内容库 + 计时器；ElevenReader 把 soundscapes 挂在 Ultra 档 TTS 上。**没有一款把「正在读的书」当作声音或舞台的输入**。
   - 微光落点：能力 19（六轨程序化声景）+ 20（电台 26 场景）+ 17（听书）；不联网、不取位置。
4. **「划线 → 长图 + 完整出处 + 零编号」默认免费**
   - 空白证据：Readest 的 Quote Card 与 Readmate 的模板 / 长图都被放进付费或需手动开启；其余 22 款无分享卡。
   - 微光落点：§4.4（**当前 API 未接线**）+ `crates/desktop/src/quotecard.rs`。
5. **私有手账：锁 + 本地导出 + 零社交**
   - 空白证据：StoryGraph / Literal / Bookly / 微信读书的想法与日志都是**云端社交档案**；Readwise 能导出到 Obsidian / Notion，但内容先过云；25 款里**没有一款提供内容级隐私锁**（矩阵 B 第 57 项）。
   - 微光落点：能力 22 / 27 / 28 / 32。

## ③ 现有实现里「做了但没做透」的功能清单

| 能力（DESIGN §8） | 现状（规格自述） | 竞品对照 | 差距一句话 |
|---|---|---|---|
| 12 · 112 词条离线词典 | 离线 112 词条 + 纸边注脚；未收录可请求 AI | Readest：Wiktionary + Wikipedia + 自带词典 + Context Dictionary；KOReader：StarDict | 词条量级差 2 个数量级，且无「自定义词典」入口 |
| 14 · 防剧透人物图谱 | 只有人物；需主动点击；AI 关闭时无替代 | Readest X-Ray：7 类实体 + 别名 + Mentions + 时间线 + 逐条引文回跳 + 手动/自动更新 | 缺「地点 / 组织 / 物件 / 术语 / 事件」与「别名、提及处、时间线」；缺手动版（round3 S6 已提） |
| 17 / 18 · 听书与声景联动 | 双轨 TTS、分段缓存、逐句高亮；**600 ms 压低斜坡未落地**（声景侧只有布尔接口） | ElevenReader：4.0x / 睡眠定时 / 书签 / 离线 / 角色音色；Audible：Page Sync + Immersion Reading | 无「听读位置互跳（Page Sync）」；无角色音色；压低曲线缺失 |
| 10 · 全书搜索 | FTS5 全文检索（面向普通读者不暴露术语） | Readest：整词 / 正则 / **邻近词 5–50 词** / 区分变音符 / 范围 书或章 | 缺检索语法与「范围 = 章」 |
| 06 · 慢读箱 | 网页剪藏、RSS / Atom、离线慢读流、周末小报 | Readwise：RSS + 通讯 + YouTube 字幕 + 推特长文 + PDF | 缺视频字幕与社交长文两类来源 |
| 19 · 六轨声景 | 细雨 / 壁炉 / 微风 / 星穹 / 海轨 / 琴韵；44.1 kHz 固定 + rodio 重采样；**听感待人工试听** | Noisli：28 声 + Oscillation + Shuffle + 自定义背景色；潮汐：混音空间 + 杜比全景声 + 离线模式 | 轨数与「用户自建混音 / 预设分享」缺失；设备采样率未接 |
| 23 · 呼吸室 | 默认 6 次/分；4-7-8 标注「证据较弱」 | 潮汐：平衡 / 减压 / 4-7-8 / 安睡 / 箱式 五种 + HRV | 只有 1.5 种呼吸法，且未给「证据较弱」的依据来源 |
| 24 / 35 · 阅读记录与旅程 | 月度静读日历；旅程页五段单列；**导出已放弃** | 需求侧：round3 记录的小红书年报与 93 个 GitHub 仓库；供给侧：微信读书 / Bookly / Readmate 均有年度回顾 | 微光有零绩效版本但**不能导出**，等于放弃了唯一传播窗口 |
| 26 / §4.4 · 书摘卡与票根 | 六条规格增量；**UI 未接线、无样张、对比度未人工复算**；超长仍截断为「……」 | Readest：4×4×2×4 组合 + 二维码回链；Readmate：全模板 + 长图 | 未接线 + 无「续页 / 长图不截断」 |
| 30 · 同步 | GitHub 私有仓库 + 本地同步盘 E2EE | Readest：WebDAV / Google Drive / OneDrive / iCloud Drive / S3（付费包）；Freda：OneDrive / DropBox / Synology | 缺通用云盘（WebDAV / S3）通道 |
| 33 · 快捷命令 | `Ctrl+K` 命令面板 + 快捷键速查 | Readest：全键盘化 + 自定义键位（每动作可绑两个键，跨窗口同步） | 缺「自定义键位」 |
| 无障碍 | 正文有 `role` / live region / 2px 焦点环；**原生面无强制颜色通道** | Apple Books / Kindle 声明 7 项无障碍特性 | 原生面强制色与高对比缺位（§2.2 已如实登记） |
| 定价 / 授权 | **§8 的 35 项能力里没有定价、账号或遥测项** | 全部 25 款都有明确的免费 / 订阅 / 买断结构 | 规格层缺「授权与定价」章节（是否需要，**需主会话裁决**） |

## 可直接落地的规格

### S1 · X-Ray 对齐：把「人物图谱」升级为「已读索引」（P0，不新增首屏项）

在能力 14 的同一入口（工具 → 更多 → 伴读）内扩展，**不新增首屏项、不进第一阶**（§4.1）：

| 项 | 建议值 | 依据 |
|---|---|---|
| 实体类型 | 人物 / 地点 / 组织 / 物件 / 术语 / 事件 / 概念（7 类） | Readest X-Ray 原文分类 |
| 保留条件 | **每条必须带书中真实引文**（可回跳 CFI），无引文丢弃 | Readest「An item is kept only with a quote the book really contains」 |
| 边界 | 只取当前 CFI 之前；**往回翻时后面的条目重新隐藏** | Readest 原文 |
| 触发 | 手动「更新分析」为默认；「边读边更新」为可选项且默认关（消耗用户自己的 token） | Readest 默认关 + 理由 |
| 条目字段 | 名称、**别名（Also known as）**、事实、相关条目、**Mentions（首次 + 最近出现处）** | Readest 条目页 |
| 额外 | **时间线**（事件按书中顺序） | Readest Timeline |
| 同步 | 明确写「本机保存、是否进 E2EE 快照」——**建议进快照**（这是微光对 Readest 的差异） | Readest 不同步 |
| 手动版 | AI 关闭时提供手动条目（round3 S6 已给 SQLite 结构） | 微光能力 15 可关闭 |

### S2 · 书摘卡接线 + 长图不截断（P0）

- 接线 `crates/desktop/src/quotecard.rs` 的三模板 + 长图（§4.4 已有规格），补 UI 与样张；
- **把「超长截断为『……』」改为「续页 / 长图」**：单卡 > 300 字时默认走长图，长图条数硬约束 3–8 条（§4.4 已有），**不做省略号截断**（round3 S3 建议，§4.4 记为未实现）；
- 对标 Readest 的可选要素，只加**一项**且默认开：**出处完整**（书名 / 作者 / 章节名），**不加二维码回链**（微光无云端书页，回链无处可指）；
- 模板组合建议收敛为 **3 版式 × 2 配色（纸 / 夜色）× 1 字体角色**，避免 4×4×2×4 的组合爆炸与对比度复算成本。

### S3 · 检索语法（P1，零新增控件）

在既有全书搜索框内加「搜索选项」（与 Readest 同名同位）：`包含 / 整词 / 正则 / 邻近词（5 / 10 / 20 / 50 词）` + `区分大小写` + `范围：全书 / 本章`。FTS5 可直接支撑整词与邻近词（`NEAR`），正则需自建过滤层（**成本：中**）。

### S4 · 听读位置互跳（P1）

对齐 Audible Page Sync：听书时记录**句级 CFI ↔ 音频段序号**映射，工具 → 听书提供「跳到正在读的这一段」与「从这一句开始听」。不新增常驻控件，落在既有听书面板内。**Bridge 不新增必需字段**（§7.1）。

### S5 · 零绩效回顾导出（P1，12 月窗口）

把 §3.6「导出已放弃」改为「导出 PNG（本地生成）」，字段只用本地真实数据，禁令沿用 round3 S4（无排名、无百分比对比、无连续天数、无徽章、无编号）。文案必须能说清「这份回顾只包含你在微光里读的书」。

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | 已读索引（X-Ray 对齐） | 把人物图谱扩到 7 类实体 + 别名 + 提及处 + 时间线，逐条带真实引文 | 工具 → 更多 → 伴读；`crates/desktop/src/app/`（伴读面板）+ core 聚合 | 中 | 实体抽取质量；token 消耗（默认手动更新） | 需在 §8 第 14 项补「实体类型 / 引文保留 / 往回翻隐藏」三条验收；不改 §1.2 预算 | 强（Readest 官方文档逐条可对） |
| 2 | 书摘卡接线 + 长图不截断 | 把已有 API 接上 UI，长图代替省略号 | `crates/desktop/src/quotecard.rs` + §4.4 | 小 | 版权（强制短引用 + 出处）；对比度需人工复算 | 需改 §4.4「单卡字数」条（把截断改为续页 / 长图） | 强（§4.4 自述未接线 + Readest / Readmate 双验证） |
| 3 | 零绩效回顾导出 | 旅程页加「导出 PNG」，只用本地真实数据 | §3.6 旅程页 + `quotecard.rs` 导出路径 | 小 | 12 月窗口；不得出现任何绩效词 | 需改 §3.6「未落地：导出已放弃」 | 中（需求侧证据来自 round3；供给侧空白已核实） |
| 4 | 检索语法 | 全书搜索加「整词 / 正则 / 邻近词 / 范围」 | 书页 → 工具 → 全书搜索（`web/src/reader.ts`） | 中 | 正则需自建过滤；不得暴露实现术语（留存契约 §5） | 不需改（§8 第 10 项「全书搜索」已含结果跳转） | 强（Readest 官方文档） |
| 5 | 听读位置互跳 | 听书与正文按句互跳，对齐 Page Sync | 工具 → 更多 → 听书；`tts.rs` + 正文 | 中 | 句级映射精度；不得伪造逐词同步（round1 警示） | 需在 §8 第 17 项补一条验收；Bridge 只用可选字段 | 中（Audible 官方页面；实现细节无公开文档） |

## 与现有实现的差距（file:line / 符号）

- `DESIGN.md` §4.4：书摘卡「当前只有 API，UI 未接线、无样张、对比度未人工复算，不得判为通过」；单卡 300 字仍截断为「……」。
- `DESIGN.md` §3.6：旅程页「未落地：导出**已放弃**」；书脊竖排书名用 `v_flex` 逐字堆叠，长外文书名观感未眼验。
- `DESIGN.md` §8 第 18 项：「**600 ms 压低斜坡未落地**（声景侧只有布尔压低接口）」；第 19 项「当前宿主固定 44.1 kHz 并由 rodio 重采样……不得声称产品已按设备采样率合成」。
- `DESIGN.md` §8 第 23 项：4-7-8 标注「证据较弱」。
- `DESIGN.md` §2.2：原生侧无 `forced_color` / `high_contrast`，「强制颜色下移除」只能由减少动效 / `GLOW_EINK` 近似。
- `DESIGN.md` §7.1：`Locate.pulse` 正文已消费（`web/src/reader.ts:3046`），桌面 `crates/desktop/src/app/actions.rs:1831` / `1837` / `2907` 三处仍固定 `pulse: None`，**尚未接线**。
- `DESIGN.md` §1.2：公版馆已有「今晚想被怎样对待」**四个**情绪入口（`shelf.rs::tonight_pick`）——round3 S5 建议的六个入口**已部分落地**，本轮不重复建议。
- `docs/GLOW_FEATURE_COVERAGE.md` §3：能力 12（112 词条）、14（人物图谱）、17（TTS）、19（声景）在原型中「未演示」，生产必须接回；本轮矩阵显示这四项正是竞品拉开差距的地方。
- `DESIGN.md` §8：35 项能力中**没有定价 / 授权 / 遥测项**（我通读 §8 表格确认），与 25 款竞品全部具备明确授权结构形成对照。

## 矛盾与缺口

**矛盾（记录不调和）**
1. **Readest X-Ray 的「不参与同步」既是优点也是限制**：它保证了防剧透数据的私密性，但也意味着换设备要重建；微光若把已读索引放进 E2EE 快照，会更强但也更难（需保证快照本身不带未读内容）。
2. **「零绩效」与「传播」的张力**：Apple Books / Kindle / 微信读书 / Bookly 都用连续天数与目标做留存；微光 §3.6 明确零数字。**没有公开数据能判定哪条路的留存更好**——round3 已记录同一矛盾（Forest 惩罚 vs 墨园不惩罚），本轮不新增证据。
3. **Calm 的价格证据来自检索摘要**（`calm.com` 403）：$79.99/年 与 $499.99 终身 未回源核对；其 2026-02-10 的「年度订阅涨价」公告未取到涨幅。
4. **掌阅「阅读全程纯净无广告」与「跨 App 追踪」并存**：商店页同时写这两句，不调和。
5. **BookFusion 的免费额度**：15 本云端来自用户评论，与官方条款不一致的可能存在，未核实。
6. **Endel 的效果数字**（#1 / 7x / 3.6x / 95%）为厂商自述，方法学注脚指向经验取样法，无第三方复核。

**缺口（本轮未能核实）**
- Readest 的具体美元价格（定价卡片为 JS 渲染）；Readest 各档的年付折扣。
- Kobo（App Store 页 404）、Moon+ Reader、PocketBook、Hardcover（403）、Fable 的任何功能细节。
- 微信读书的 AI 大纲 / 划线提问 / AI 翻译 / 本地导入 / 读书排名（二手转述，未回源）。
- 豆瓣阅读的听书与批注导出（仅见第三方教程与帮助中心摘要）；其 App Store 页未直接抓取。
- Speechify / Speech Central / Storytel 的全部数字（来自第三方对比与帮助中心摘要，官网 403）。
- Literal 的全部细节（站点 403，仅有检索摘要）；其 GraphQL API 的具体能力。
- StoryGraph Plus、Headspace、Endel、Calm 的完整价格表。
- 25 款竞品**均未在官方页面声明 E2EE、备份包与内容级隐私锁**——这是「未见」而非「确认没有」，尤其 Audible / Kindle 属 Amazon 生态，可能存在未在商店页披露的能力。
- round3 遗留仍待核实：盲盒书、书内地点地图、书中美食、AI 封面插画、Apple Design Awards 2026 阅读类获奖。

## 来源清单

**保留（一手 / 官方，本轮实际抓取）**
- Readest 文档「Reading」<https://readest.com/docs/reading> — X-Ray 全部参数、选区工具、Copy with Citation、检索语法、Auto Scroll、Quote Card
- Readest 定价 FAQ <https://readest.com/pricing> — Free/Plus/Pro 额度、Full Customization 权益、3 设备上限
- Readest 文档「Read Aloud」<https://readest.com/docs/read-aloud>（已抓取，本轮未逐条引用）
- KOReader README <https://github.com/koreader/koreader> — 格式、K2pdfopt、StarDict、OPDS/RSS、无动画 UI、AGPL
- BookFusion 首页 <https://www.bookfusion.com/> — 格式、同步、社交共读默认私密、朗读、DRM
- Readwise Reader <https://readwise.io/reader> — Daily Review、导出生态、API、来源类型、价格
- Apple Books App Store <https://apps.apple.com/us/app/apple-books/id364709193> — 目标 / 连续 / 教练、无障碍 7 项、数据声明
- Kindle App Store <https://apps.apple.com/us/app/amazon-kindle/id302584613> — 目标 / 连续 / 挑战、剩余时间、reading ruler、位置数据
- Audible App Store <https://apps.apple.com/us/app/audible-audiobooks-podcasts/id379693831> — WhisperSync / Immersion Reading / Page Sync / Maven / 睡眠定时
- 微信读书 App Store <https://apps.apple.com/cn/app/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6/id952059546> — 功能、订阅价、数据声明、版本 10.3.1
- 掌阅 App Store <https://apps.apple.com/cn/app/%E6%8E%8C%E9%98%85-.../id463150061> — 本地导入、20 音色、无广告、**跨 App 追踪**、内购价
- 潮汐 App Store <https://apps.apple.com/cn/app/%E6%BD%AE%E6%B1%90-.../id1077776989> — 混音空间、离线模式、呼吸法、分享卡、Plus 价格、健康数据
- ElevenReader <https://elevenreader.io/> — 免费 10 小时、Ultra 价格、角色音色、智能导入、soundscapes
- Noisli 定价 <https://www.noisli.com/pricing> — 免费 / Pro / Business 分界与价格
- Endel <https://endel.io/> — 自适应输入（含位置 / 心率）、平台覆盖、奖项
- Headspace <https://www.headspace.com/> — 订阅内容构成（价格未取到）
- The StoryGraph <https://www.thestorygraph.com/> — buddy read 防剧透锁定、Content Warnings、Reading Journal、Up Next
- 本仓 `DESIGN.md`（v2.4 首行 + v2.5 就地修订）、`docs/GLOW_FEATURE_COVERAGE.md`、`docs/research/round3/R13-delightful-features-ideas.md`

**保留（检索摘要，未回源；已在正文标注置信度）**
- Freda <https://turnipsoft.com/freda/>；豆瓣阅读 <https://read.douban.com/helpcenter/>、<https://apps.apple.com/cn/app/%E8%B1%86%E7%93%A3%E9%98%85%E8%AF%BB/id560068813>；Literal <https://literal.club/reading-journal>、<https://literal.club/changelog>、<https://literal.club/developers>；Bookly <https://getbookly.com/>、<https://apps.apple.com/us/app/bookly-book-tracker/id1085047737>；Speechify <https://speechify.com/blog/speechify-vs-elevenreader/>；Speech Central <https://www.murmurtts.com/compare/speechify-alternatives>、<https://speechlyapp.com/blog/best-text-to-speech-apps-for-long-documents/>；Storytel <https://support.storytel.com/hc/en-001/articles/360010485739-Audiobook-Player>、<https://support.storytel.com/hc/en-001/articles/360010374980-Download-books>；Calm <https://www.calm.com/freetrial/plans>、<https://support.calm.com/hc/en-us/articles/30958037515419-...>；墨园 / Readmate / BookTuning / Whichbook / FutureMe / Forest / BookCrossing / Silent Book Club（round3 已回源）

**降权 / 未采用**
- `calm.com` 主站、`support.calm.com`、`hardcover.app`、`literal.club`（均 403）；`headspace.com/pricing`（404）；Kobo App Store（404）
- 微信读书功能转述站 <https://www.1920m.com/sites/weread.html>、<https://www.jierimeishi.com/...>（无可溯源数据，仅作线索）
- 掌阅导出教程 <https://www.17golang.com/article/564180.html>（SEO 聚合，未回源）
- NotebookLM 相关（TechRepublic / felloai / toollist）：与阅读器矩阵不同类，未纳入 25 款
- 各「2026 最佳阅读 App」类 SEO 榜单：仅用于发现线索，不作结论依据

## 检索方法与限制（供下一轮复用）

- 有效路径：`fetch_content` 直接抓官方页面（App Store 页最可靠：功能 + 价格 + 数据声明 + 版本号四合一）；`web_search` 的 Exa 在首批 429 后间歇恢复，**每批 2–4 条查询、失败即改用直接抓取**。
- 无效路径：`tavily`（无 Key）；`calm.com` / `hardcover.app` / `literal.club` / `speechcentral.net`（403）；JS 渲染的定价卡片（Readest 价格、Calm 计划页）。
- 建议下一轮：优先补 Kobo / Moon+ Reader / PocketBook / Hardcover / Fable（用 App Store / Google Play / Microsoft Store 页），以及微信读书 AI 功能的官方帮助页。
