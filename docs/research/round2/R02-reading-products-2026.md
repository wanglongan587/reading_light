# R02 · 2025–2026 阅读 App 产品功能与用户真实反馈（增量）

> 口径：本轮只做「比 2026-12-17 那轮更新、更深、可直接落地」的增量。凡第一轮（`docs/research/01-reading-products.md`、`09-chinese-reading-apps.md`）已写过的结论（微信读书会员价、掌阅/番茄广告、Readwise Reader 定价档位、蜗牛读书等）不再重复，仅在出现**新事实**时补记。检索时间 2026-12；所有日期均取自来源页面标注，未标注者写「待核实」。

## 摘要（可执行结论）

1. **2026 年最重的新变量是 Readwise Books（2026-10-28 公布、2026-12-16 全量开放）**：把「阅读会话（时间/字数/速度/进度）」做成一等数据，自称「阅读界的 Strava」，并附带 MCP server、免费 App + 可选会员。微光已有 `reading_sessions`（分钟级），**差距在「字数/速度/起止位置/来源」四类字段与「会话即叙事」的呈现**，不是缺功能，而是缺一个可回望的数据模型。
2. **AI 在阅读产品里已经分化成两条路**：Kindle/Readwise 走「带出处的防剧透助手 + 术语/词典快查」，并把「读到哪里」做成显式模式开关；微信读书走「AI 问书 + AI 代写书评」，直接引发 2026 年下半年的大规模差评（AI 书、AI 划线评论、AI-to-AI 书评链）。**微光应继续押注「默认关闭 + 已读边界硬约束 + 引用可回原文」，并补一个「上下文释义/术语」的低成本入口**，不要做代写、代评、总结流。
3. **「不打卡」在 2026 年已经是一条独立产品赛道**，且有可复制的留存语法：Kiveo（无连续天数/无信息流/无徽章，「床头七本」队列）、小书童 1.2（**把 AI 与云端朗读全部移除**、改本机系统语音、终身买断、每日「今日相逢」）、言外/墨卡/Refrain（每天一句、重逢、回响）。**共同点是：用「重逢」替代「打卡」，用「买断」替代「订阅」**。
4. **商业模式有一手数据支撑**：离线阅读器 Lector 首月实测——广告 28 天只赚 $0.11（占 2600 行代码 + GDPR 同意流），删广告后商店转化 49.48%→52.92%；3 天试用 9 人开通 **0 人付费**，而 7 笔真实付费全部来自无试用档（Lifetime $39.99 / 月付 $3.99）。**对本地优先桌面软件：不要广告 SDK、不要短试用，主推买断/按大版本解锁。**
5. **中国区新增一个真实迁移入口：微信读书官方 Skill（2026-05-18 开放 App 端 API Key）**，`npx skills add Tencent/WeChatReading -g` + `wrk-` 开头密钥即可导出书架/划线/想法/阅读统计。小书童、Readmate、EchoRead 等 2026 年新品都把它当主要数据源。**微光若要吃「从微信读书搬出来」这波人，需要一个「自带密钥、本机保存、不进备份」的导入入口。**

## 关键发现

### A. 2026 年新品与新功能（盘点）

1. **Readwise Reader 2026 年 8 月大更新（Global Ghostreader / Quick Lookup / MCP）**
   - 结论：Ghostreader 从「单文档对话」升级为**全库对话**（答案带引用并可跳回原文段落），且已 agent 化（可打标签、移动文档、改元数据，内置 Research a topic / Digest my reading / Triage my inbox / Find similar 四个 starter skills）；新增 **Quick Lookup**（长按词/短语给出**结合上下文**的词典释义、术语表式解释、任意语言翻译，用 LLM 而非本地词典，**因此只能联网**，官方对剧透风险写明「use at your own risk」）；新增 **Readwise MCP/CLI**（对全库与划线做语义+全文混合检索、移动/打标签/改元数据，可接 Claude、ChatGPT、Perplexity、Poke、OpenClaw）；搜索重建为**服务端索引**（官方明确旧搜索是 local-first，只能搜到已同步到本机的内容）；EPUB 改进（新书从正文起点打开、显示真实印刷页码、划线带章节名）；阅读进度可选「百分比 / 页码 / 本章剩余 / 全书剩余 / 隐藏」；移动端可选显示时钟；API 支持一次批量更新 50 篇与划线标签 webhook；BYOK 可选到 GPT-5.6 家族。
   - 来源：<https://readwise.io/reader/update-aug2026>（官方更新日志，2026-08-06）
   - 证据类型：官方文档｜置信度：高（原文逐条可读）

2. **Readwise Books：阅读会话成为一等公民**
   - 结论：2026-10-28 公布（自称「三步计划第三步」），2026-12-16 全量开放。定位「Kindle 与 Goodreads 的中间形态」；书店 100 万+ 电子书（**目前仅美国区**）；可导入 Kindle / Goodreads / StoryGraph / Audible 阅读史；核心概念是 **reading session（时间、字数、速度、进度自动记录）** 与 **reading stages**，并把会话发到「轻信息流」给关注者看（官方强调「不是社交媒体，也不是线上读书会，是第三种东西」）；支持上传无 DRM EPUB（**TTS 仅限上传的 EPUB**）；为 BOOX、Daylight 等 Android 电子墨水设备做了适配；**App 本身永久免费、不需要 Readwise 订阅**，另有可选会员 Books Plus（含听书与对上传电子书对话，Full Readwise 订阅内含）。
   - 来源：<https://readwise.io/books>、<https://blog.readwise.io/readwise-books-launched/>、<https://blog.readwise.io/readwise-books/>、<https://techcrunch.com/2026/12/17/readwise-books-launches-its-all-in-one-alternative-to-kindle-and-goodreads/>
   - 证据类型：官方文档 + 一手媒体报道｜置信度：高（功能与免费策略）；Books Plus 具体价格：待核实

3. **Readwise 定价未变（2026-12 核对）**
   - 结论：Full Readwise $9.99/月（年付）、Reader only $7.99/月、Highlights only $7.99/月、30 天试用、学生 5 折；Full 含 Books Plus。
   - 来源：<https://readwise.io/pricing/reader>
   - 证据类型：官方文档｜置信度：高
   - 补充：用户评论里反复出现「$12/month」的抱怨，对应的是**月付价**而非年付价——这是「用户觉得贵」的表达方式，不是价格矛盾（见「矛盾与缺口」）。

4. **Kindle：防剧透 AI 的官方形态**
   - 结论：Amazon 官方页面（2025-04-02 发布，2026-07-02 更新）确认：Recaps 提供已读书的回顾；**Story So Far** 给出「读到哪里就回顾到哪里」的无剧透前情（Kindle 设备 + iOS App，美国区，数千本畅销英文书）；**Ask this Book** 选中段落即可提问，**默认只基于当前阅读位置回答，但用户也可以选择询问整本书**（即剧透由用户显式选择）。Ask this Book 当时仅 iOS，官方称「今年晚些时候扩展到设备与 Android」。
   - 来源：<https://www.aboutamazon.com/news/books-and-authors/kindle-recaps-feature-ebook-series-refreshers>
   - 证据类型：官方文档｜置信度：高
   - 落地节奏（媒体）：Story So Far 2026-06 开始向美国 Kindle 与 iPhone 推送（<https://9to5mac.com/2026/06/11/amazons-story-so-far-feature-rolling-out-to-us-kindles-and-iphone-app/>）；Ask this Book 随固件 5.20.2 在 2026-10/11 出现在部分 2026 款设备上，**Amazon 未发布官方 release notes，机型与地区限制未确认**（<https://www.techradar.com/tablets/ereaders/amazons-ask-this-book-feature-is-finally-rolling-out-to-kindles-but-certain-models-and-regions-may-be-excluded>）。
   - 证据类型：媒体/社区反馈｜置信度：中

5. **Readest（开源桌面/移动阅读器，Tauri）2026 Q4 的功能密度**
   - 结论：v0.12.26（2026-11-26）新增 **防剧透 X-Ray**（人物/地点/术语，只到当前页，可在词典弹窗里查名字）、PDF 与另一本书并排阅读、段落二维码分享、月度阅读日历与阅读速度、统计可跨设备合并/删除、TTS 音色收藏与按引擎筛选、词典可停靠在 Notebook、Anki 卡片带词条与音频、自定义字体可经 WebDAV/S3/Google Drive/OneDrive/iCloud 同步、**免费版同步 3 台设备**、扫码登录、礼物卡。v0.12.20（2026-11-05）新增生词表 + Anki 同步、阅读统计面板、纸张卷页、拖动进度条时的页面预览、直线阅读尺、纯键盘选文、忽略出版商字体、对话高亮、Grimmory/Obsidian/CrossPoint 划线同步、**「你的阅读数据去了哪里」视图**、自签证书开关、RSVP 速读（上限 2000 WPM）。v0.12.16（2026-10-13）新增 Readest Voice 付费音色、**可接入自己的 OpenAI 兼容语音服务**、手写/绘画批注、书摘卡图片、Audiobookshelf 播放。另有 PR #5039（2026-07-09）把 RSS/Atom/JSON 订阅做成「feed book」——一个只追加的选集，章节就是文章。
   - 来源：<https://github.com/readest/readest/releases>、<https://github.com/readest/readest/releases/tag/v0.12.26>、<https://github.com/readest/readest/releases/tag/v0.12.20>、<https://github.com/readest/readest/pull/5039>
   - 证据类型：一手源码/发布说明｜置信度：高
   - 推断：Readest 是**桌面本地优先赛道里最直接的对手**，它的「防剧透 X-Ray + 本地/自建同步 + 自带 TTS 端点」与微光的 §8 能力 13/14/15/17 高度重叠，但缺「治愈」叙事与手账/电台。

6. **Matter 仍活跃，且 2026 年的重心是「打磨」不是「扩张」**
   - 结论：官方 2026-11 发布「52 项体验改进」清单（文章打开快 0.3 秒、Queue 标签页从最多 0.5 秒延迟变为瞬时、Valkyrie 成为默认阅读字体等）；App Store 4.2.8（2026-12-09）更新说明仍是「恢复上次阅读位置不缩放、Notebook 划线改紧凑卡片、搜索显示作者与 Newsletter 来源」这类修复。Co-Reader 由 Perplexity 驱动、答案底部列出处。
   - 来源：<https://www.getmatter.com/quality-of-life/>、<https://apps.apple.com/us/app/matter-reading-app/id1501592184>、<https://gadgetbond.com/matter-reading-app/>
   - 证据类型：官方文档 + 媒体｜置信度：高（存活与打磨方向）；Premium 价格 $79.99/年 或 $7.99/月：第三方来源，**待核实**；「月收入 $24k」为第三方估算，**低置信**。

7. **The StoryGraph：从「反社交」缓慢转向「可选社交」**
   - 结论：2026-11-16 上线「评论与动态流评论」（**默认关闭，需用户主动开启**）；2026-10-04 上线「私密书籍」（他人看不到书名/作者/封面/书评，但仍计入自己的统计与目标）；2026-08 上线拉黑用户；2026-06 与 Kobo 打通进度同步（Kobo 官方新闻稿 + The Verge 报道）；2.5（2026-12）重写更多页面以提速。创始人开发日志标题即「Are We Community Enough Yet?」，明确是「非常缓慢地」做社区。
   - 来源：<https://roadmap.thestorygraph.com/changelog>、<https://www.theverge.com/tech/934813/kobo-e-readers-are-adding-support-for-amazon-free-goodreads-competitor-storygraph>、<https://buttondown.com/nodunayo/archive/the-one-woman-dev-team-diaries-237/>
   - 证据类型：官方 changelog + 一手媒体 + 开发者日志｜置信度：高

8. **Fable：读书会赛道的规模参照**
   - 结论：Google Play 4.7★ / 3.06 万评价 / 100 万+ 下载；App Store 4.8★ / 8.5 万评分、Editors' Choice；主打 book clubs、buddy read、章节房间（把剧透按章节隔离）与「Read in Social Mode」。第三方称其俱乐部约 20 万个（Everand 整合后快速增长）——**数字为第三方，待核实**。
   - 来源：<https://play.google.com/store/apps/details?id=co.fable.fable>、<https://apps.apple.com/us/app/fable-track-discuss-books/id1488170618>、<https://siftivo.com/blog/guides/best-book-app-for-book-clubs/>、<https://makeheadway.com/blog/fable-vs-goodreads/>
   - 证据类型：官方商店页 + 第三方评测｜置信度：中（商店评分为一手；俱乐部数量为二手）

9. **Apple Books 2026：苹果也在加「奖章」**
   - 结论：iOS 27 为 Apple Books 增加 AI 辅助有声书朗读、更「会教练」的阅读目标与新 Siri 集成；iOS 27.2 改版加入阅读进度条、菜单位置调整等；另有报道称将引入成就与奖章。
   - 来源：<https://goodereader.com/blog/e-book-news/apple-books-gets-a-few-new-features-in-ios-27>、<https://9to5mac.com/2026/10/06/ios-27-2-gives-apple-books-new-design-updates-as-iphone-duo-nears/>、<https://goodereader.com/blog/e-book-news/apple-books-will-soon-get-trophies-and-medals>
   - 证据类型：媒体（基于 beta 观察）｜置信度：中
   - 推断：连最克制的系统级阅读器都在加绩效化元素，**「不设奖章/不设连续天数」在 2026 年是稀缺的差异化，而不是落后**。

10. **Zotero 8（2026-01-22）与 Miniflux 2.3.x：阅读器之外的「阅读基础设施」在往安全与自托管走**
    - 结论：Zotero 8 统一了引用对话框（List / Library 两种模式）；Zotero 7.0.31/7.0.32（2026-01）新增字段与 DOI/PMID/PMCID 等。Miniflux 2.3.5（2026-11-02）加入 OpenID Connect 管理员角色映射、WebAuthn-only 登录、IP 欺骗防护；2.3.4（2026-10-20）加入 Gotify 支持。
    - 来源：<https://www.zotero.org/blog/category/news/page/2/>、<https://www.zotero.org/support/7.0_changelog>、<https://winterflow.io/catalog/miniflux/releases/>
    - 证据类型：官方 changelog（经聚合站转述）｜置信度：中

### B. 用户真实评价：夸什么、骂什么

11. **Readwise Reader 的好评与差评结构（162 条评价的结构化分析）**
    - 结论：好评 Top5 = 标签/文件夹/合集（26 条提及）、PDF 支持（21）、AI 功能（19）、易用（14）、导出与集成（12）；差评第一是**付费墙位置**（16/37 条低分评价，且标注为「上升」），典型原话是「$12 for this? Why is this $12/month? 我只想要一个能把我已有的书摘推成通知的 App」；另有「TTS 又坏了，发版前没有 QA」「付费产品却每天遇到 bug 且 App 内没有反馈入口」「付费墙藏得深，很晚才发现没有免费版」。Android 侧 4.3★/584 评价，但最近 100 条只有 3.49★。
    - 来源：<https://productivity-apps.com/apps/readwise-reader/advisor>
    - 证据类型：第三方对一手评论的结构化分析｜置信度：中（样本与打分口径由该站定义）

12. **微信读书 2026 年的差评核心：AI 内容 + 进度 bug + 收费复杂**
    - 结论：评价聚合站（160 条缓存评论，均分 3.74，差评占比 24%）列出的核心痛点为「买了会员还要书币买章节、书币有效期短且不互通」「阅读进度频繁乱跳」「AI 生成内容泛滥」；媒体侧 2026-08 报道「AI 书 + AI 划线评论两头渗入」（半年 3 起事件，含 AI 洗稿译作上架），2026-10 报道「划线区密密麻麻全是狗屁不通的字」「神作标签可疑」「作者私信求改中评」；另有观察指出 2026 年初上线的「AI 代写书评」两个月后演化成 AI 回复 AI 的讨论链。
    - 来源：<https://appreview.qiaomu.ai/apps/cn/952059546/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6>、<https://post.smzdm.com/p/axkl94k4/>、<https://post.smzdm.com/p/a03xwvrw/>、<https://observai.cn/ai-wechat-reading-book-review/>、<https://www.sina.cn/news/detail/5341321066714651.html>
    - 证据类型：评论聚合 + 媒体报道 + 社交平台原帖转述｜置信度：中（聚合站为模型提炼；媒体引用小红书/微博帖，未逐条核原帖）

13. **打卡/挑战的用户真实感受：不是「激励」，是「解脱」**
    - 结论：微信读书 365 天挑战的用户自述：「为了完成打卡而打卡」「很多天的打卡时间只有几分钟，特别水」「用 AI 听书完成时长打卡」「坚持一年终于完成，不是开心，是解脱」「以后再也不打算参加」。另一条 V2EX 帖抱怨「阅读一分钟不再算完成每日任务」，跟帖调侃「像极了每晚 11 点在多邻国练第一阶段第一小节」。
    - 来源：<https://linux.do/t/topic/260698?tl=zh_CN>、<https://www.v2ex.com/t/1126035>
    - 证据类型：社区反馈（用户原帖）｜置信度：高（个体样本，不代表总体）
    - 补充背景：微信读书排行榜每周日 24 时结算、Goodreads 2024 年度挑战一周内超 400 万人参与（<https://mp.weixin.qq.com/s/5qtk2CVLAuLKO5DgPxHcQQ>，媒体评论文章）。

14. **广告与「看视频换时长」是最稳定的一星来源**
    - 结论：QQ 阅读用户帖「看了几次视频都说我没完成，或者再转一个链接再看 30 秒还是不算」；起点用户帖描述广告从「直接看 15/30 秒」变成「停顿 3–4 次、必须点击才能继续倒计时、点击就跳 App」；半月谈引述学生「打卡时反复弹看书软件广告，返回桌面发现莫名下载了四个软件」。老年用户研究中「超过 60% 的受访者对广告弹窗持负面态度」，并指出关闭按钮隐蔽、诱导误触下载。
    - 来源：<https://ubook.reader.qq.com/book-shortage-post/r000002LKlWS1wWIuZ0000fB>、<https://www.pttweb.cc/bbs/CFantasy/M.1758759271.A.1EF>、<https://user.guancha.cn/main/content?id=1547102>、<https://www.sciopen.com/local/article_pdf/10.16510/j.cnki.kjycb.20250819.011.pdf>
    - 证据类型：社区反馈 + 媒体 + 学术调研｜置信度：中

15. **Readwise 之外的「安静阅读」新品正在成群出现（2026）**
    - 结论：Kiveo 明确列出「我们选择不做的东西」——无连续天数、无社交信息流、无积分徽章、无用户画像；替代物是「不需要交作业的阅读记录」「床头七本（Nightstand）」队列与书摘。Garden Reads 宣称「无账号、无追踪、无订阅」，用 **Gemma + LiteRT 在设备端**跑 AI，配 Zen 模式与 Audiobookshelf。SReader、Velo Reader、leaf 等 2026 年也以「无广告/无账号/无信息流」为卖点。
    - 来源：<https://kiveo.app/why-kiveo/>、<https://gardenreads.app/>、<https://sreader.thoughtbubble.dev/blog/minimal-reading-apps-outperform-feature-packed-alternatives>、<https://veloreader.com/guides/focus-reading-app-no-distractions.html>、<https://readleaf.co/brand-facts>
    - 证据类型：官方自述（营销页，需打折看待）+ 部分第三方｜置信度：中
    - 推断：**「安静」已经从审美主张变成可枚举的功能承诺**（不打卡/不排行/不推送/不追踪），微光可以把这份清单直接写进产品页与设置页。

16. **「重逢」类产品在中文市场已成型（2026）**
    - 结论：小书童 1.2 的做法最值得注意：**移除了「问书童」「书童洞见」与云端朗读，明确「不再把笔记发送给 AI 或我们的服务器」**，听读改用系统语音在本机朗读且免费；保留「今日相逢」每天把旧句子带回眼前；Kindle `My Clippings.txt` 本机导入；微信读书 Skill 密钥**只存本机钥匙串、不进备份与 iCloud**；终身买断解锁的是 iCloud 跨设备同步。同类还有墨卡 Moka（拾页/回响/心迹）、Refrain（把彼此呼应的句子连成「呼应」）、言外（每天一句，批量导入的句子**默认不打扰**）、金句易（每天一则 + 变成行动）、拾墨（多格式 + 局域网传书 + 每天翻几张 + 手记配照片/天气/心情 + 同步到自己的云盘或导出）、Seekquel（单条笔记上限 10,000 字符 + 每日卡片）。
    - 来源：<https://xiaoshutong.app/support>、<https://apps.apple.com/tw/app/%E5%A2%A8%E5%8D%A1-moka/id6775122875>、<https://apps.apple.com/cn/app/refrain-%E8%AF%AD%E5%BD%95%E4%B8%8E%E6%83%B3%E6%B3%95/id6805014758>、<https://apps.apple.com/hr/app/%E8%A8%80%E5%A4%96-%E5%A5%BD%E8%AF%8D%E5%A5%BD%E5%8F%A5/id6820106604>、<https://quoteeasy.app/zh-hans/>、<https://maxch.cc/>、<https://seekquel.app/reading-notes>
    - 证据类型：官方帮助页/商店页/官网｜置信度：高（功能描述）；留存效果：无公开数据，待核实

17. **AI 伴读在中文市场分成「儿童教育」与「成人本地」两支**
    - 结论：成人侧代表是「阅粒读伴」——**12 个读伴人格**（导读、认知维生素、夜读伴、原文精读、洞察、反思、拆书、研究员、行动教练、本质、辩思、战略），按书型推荐；宣称本地优先（书、书架、笔记、共读记录留在本机）、最小必要联网（共读只发聊书所需上下文）、可备份到本机 `YueliLibrary` 目录；支持 HarmonyOS NEXT / iOS / Android；阅读器里选中难段可一键带去追问、每本书独立会话不串线、长按回答加笔记、语音输入、流式回应、朗读回复。**同一页面也写明「各端会使用友盟做统计与性能分析」**。
    - 来源：<https://yueli.com/special/yuelilibrary.html>
    - 证据类型：官方页面｜置信度：高（功能）；「本地私有」与友盟统计并存，见矛盾章节
    - 儿童侧（猿辅导 AI 大阅读、糖糖 AI 伴读、图书馆 AI 伴读）与微光目标人群不符，仅作趋势记录：<http://www.news.cn/tech/20260702/dd6496613b0942f790b91636e0dc3bc8/c.html>

18. **「播客化阅读」在 2026 年有真实收入但口碑分裂**
    - 结论：媒体实测对比称 Befreed 近 30 天 10.3 万下载 / 约 1 万美元月流水，Aibrary 约 1.5 万下载；产品分层为 Quick（5 分钟要点）/ Deep（20–30 分钟带案例），并有自动记录知识点与闪卡的 Mindspace；同文也直言「AI 摘要无法还原书籍完整思考过程，效果介于有声书与原书之间」。国内还有书尖 AI（双人对话式播客）、EchoRead（微信读书/Kindle/PDF 笔记同步 + 思维导图 + 费曼 + 读书播客，App Store 4.9/29 评价）、Auditure、VibeGist 等。
    - 来源：<https://www.huxiu.com/article/4825085.html>、<https://apps.apple.com/cn/app/echoread-%E4%B8%93%E6%B3%A8%E4%BA%8E%E6%B7%B1%E5%BA%A6%E9%98%85%E8%AF%BB%E7%9A%84-ai-%E7%AC%94%E8%AE%B0%E5%B7%A5%E5%85%B7/id6740475635>、<https://vibegist.app/>、<https://play.google.com/store/apps/details?id=com.auditure.app>
    - 证据类型：媒体报道 + 商店页｜置信度：中（收入数字为媒体口径，未核原始后台）
    - 推断：播客化是「把书变成可以通勤听的东西」，与微光「听书 = 阅读位置的延续」路线不同；微光若跟进，应限定为「把**你自己的划线/手账**生成一段可听的回顾」，而不是把整本书压成双人聊天。

### C. 商业模式与留存（不打卡怎么活）

19. **一手数据：广告与短试用对阅读类 App 是负资产**
    - 结论：离线阅读器 Lector（Android，EPUB/PDF/FB2/DOCX/TXT + OPDS，本机 TTS 逐词高亮）首月复盘：广告 SDK 28 天收入 **$0.11**，却带来 2600 行广告逻辑、GDPR 同意流与 AD_ID 权限，且「在慢读应用里广告几分钟就毁掉书的感觉」，Play 商店「含广告」标还会劝退付费能力最强的欧美用户；2026-12-08 删掉全部广告并把商店状态改为「无广告」后，商店→安装转化 49.48%→52.92%，直接搜索转化 57.65%。3 天试用两周内 9 人开通、**0 人转付费**（用户要么两分钟内取消自动续费，要么导出所需章节音频后次日取消）；7 笔真实付费全部来自**无试用**档：Lifetime $39.99（€36.99）与月付 $3.99。免费层设计为「不按天数限制」：眼睛阅读、292 本公版书、OPDS、任意系统语音 + 每天 15 分钟内置音色。留存：德国 57.1%、美国 53.3%、巴西 45.5%、俄罗斯 14.3%（俄区主因是无法用俄卡付费）。
    - 来源：<https://vc.ru/life/3326171-opyt-zapuska-oflayn-chitalki-lector-v-google-play-bez-reklamy>
    - 证据类型：一手开发者复盘（含后台数字）｜置信度：高（数字为作者自述，未第三方核验）
    - 工程细节（同源，值得抄）：客户端 53.5 MB，29 个本地音色按需下载（10 个精细 + 19 个轻量）；超大章节（4 万+ 字符）同时开两端对齐/断词/首字高亮会卡死 37 秒，改为只对当前页做断词稳定；PDF 朗读前先过滤重复页眉页脚并把多栏重排成单栏。

20. **买断/按大版本的 2026 实践**
    - 结论：Stiva 明确「保存、阅读、整理书库免费，高级能力按大版本一次性解锁，Stiva 2 出了新高级能力再由用户决定是否解锁，不强迫升级」；Fluence 用「€14.99 一次买断 vs €2.99/4.99/9.99 月付」做对比页；Garden Reads「Buy once. Own it forever.」；小书童「终身版一次买断、不会自动续费」，且**买断解锁的是同步**。反面样本：SlowRead（书架装饰 + 分享到 TikTok/Instagram）走年付 + 周付 + 终身三档，关闭付费墙给一次性 5 折，第三方估算月收入 $10k–$23k（估算，误差 2–3 倍）。
    - 来源：<https://www.stiva.app/blog/why-stiva-has-no-subscription/>、<https://fluencereader.com/paid-once/>、<https://gardenreads.app/>、<https://xiaoshutong.app/support>、<https://stringers.io/en/apps/play_com.adriamatz.slowread.html>、<https://onbo-hub.com/apps/slowread>
    - 证据类型：官方自述 + 第三方收入估算｜置信度：中（模式为高；收入数字低）

21. **不打卡也能留存的语法（归纳）**
    - 结论（研究者归纳，非单一来源原话）：2026 年「安静系」产品共同用四件事替代连续天数：①**重逢**（每天/每次打开把旧句子带回眼前，小书童「今日相逢」、言外「每天一句」、Glow 的重逢明信片）；②**队列而非目标**（Kiveo 床头七本、Readwise 的 Queue/Inbox/Archive）；③**不追问的记录**（Kiveo「sessions without homework」，不问你为什么缺席）；④**可回望但不比较的统计**（Readest 月历 + 阅读速度、Readwise Books 会话，Glow 月度静读日历）。反面：Readwise 2.0 的新首页仍把「completion screen worthy of your streak」作为卖点，说明**streak 在留存数据上有效、在口碑上讨嫌**——建议做成默认关闭的可选项，而不是产品主张。
    - 来源：见第 2、15、16 条
    - 证据类型：推断（跨来源归纳）｜置信度：中

### D. 新形态：AI 伴读、社交、导出、桌面差异化

22. **阅读数据正在被「Agent 化」：MCP / Skill 成为 2026 年的标准出口**
    - 结论：Readwise 上线 MCP + CLI（对全库与划线的混合检索、移动/打标签/改元数据），官方称用户反馈为「game-changer」，并提供 `readwise-skills` 仓库给 Claude Code / Codex / OpenClaw；微信读书上线官方 Skill（`npx skills add Tencent/WeChatReading -g`，App 内「我 → 设置 → 微信读书 Skill」取 `wrk-` 开头 API Key，SKILL.md 版本 1.0.6，能力含搜书、书架管理、笔记导出、阅读统计、书评、推荐），2026-05-18 开放 App 端 Key 入口；社区已有把微信读书数据同步进 Obsidian / Notion 的完整教程，以及第三方「按章节树导出 Markdown、增量同步」的导出 Skill（v1.4.4，2026-08-15）。Readwise Books 也自带 MCP server。
    - 来源：<https://readwise.io/reader/update-aug2026>、<https://weread.qq.com/r/weread-skills>、<https://github.com/Tencent/WeChatReading>、<https://github.com/Tencent/WeChatReading/blob/main/skills/SKILL.md>、<https://www.vance.xin/2026/05/18/202605181500/>、<https://sspai.com/post/109894>、<https://costalong.com/2026/06/08/weread-sync-obsidian-notion/>、<https://github.com/dongwei6688/weread-notes-export-skill>、<https://sspai.com/post/114288>
    - 证据类型：官方文档 + 一手源码 + 少数派/个人实测｜置信度：高（能力清单）；「game-changer」为官方转述用户评价

23. **笔记导出链路的一手事实（Readwise → Obsidian）**
    - 结论：官方 Obsidian 插件为**单向**导出：新增划线会同步，但「在 Readwise 里编辑已导出的划线或补笔记/标签，不会回传到笔记软件」，官方理由是避免覆盖用户笔记；分类文件夹默认 Books / Articles / Tweets / Podcasts，可改名或关闭。社区实践是「不要在 Readwise 侧改已导出的内容，另建笔记用 highlight ID + wikilink 引用」。
    - 来源：<https://docs.readwise.io/highlights/docs/exporting-highlights/obsidian>、<https://docs.readwise.io/highlights/docs/exporting-highlights>、<https://forum.obsidian.md/t/readwise-sync-best-practices/46992>
    - 证据类型：官方文档 + 社区反馈｜置信度：高
    - 推断：微光 §8 能力 28（Obsidian Vault / 单书 Markdown / Notion CSV）应明确写清**单向语义与冲突处理**（用户改了 Markdown 怎么办），这是导出功能最容易被骂的点。

24. **桌面端的差异化机会在 2026 年更清晰**
    - 结论：Amazon 停止支持 2012 年及更早的 Kindle 机型，媒体直接以「开源替代品给你更多控制权」为题推荐 KOReader 等；KOReader 被反复强调的点是「无账号、无云同步、无遥测、完全离线本地优先」，同步走 WebDAV / SSH / Dropbox。中文侧，少数派 2026-11 的重度用户自述（微信读书 3024 天、1761 小时、285 本、7257 条笔记）最终选择「越狱 Kindle + 微信读书插件」，理由是网页版卡、外出要开热点、常断线；另一篇把「PC」称为最佳电子书阅读设备。Cubox 在 2026-02 推出桌面 Web 版（多栏布局 + AI 辅助阅读 + Command+方向键切上下篇的沉浸模式）。
    - 来源：<https://www.howtogeek.com/open-source-kindle-alternatives-that-give-more-control-over-books/>、<https://eshraqism.com/blog/why-koreader-is-the-ultimate-e-reader-hack>、<https://sspai.com/post/119198>、<https://sspai.com/post/118149>、<https://sspai.com/post/95477>、<https://sspai.com/post/106250>
    - 证据类型：媒体 + 社区反馈｜置信度：中

## 可直接落地的规格建议

### S1. 阅读会话（session）升级为可回望的一等数据

对标 Readwise Books「time / words / pace / progress」。微光已有 `reading_sessions`（分钟）与 `reading_minutes_today`，建议**只加字段、不改语义**：

| 字段 | 类型 | 说明 | 约束 |
|---|---|---|---|
| `session_id` | TEXT PK | 稳定 ID | 不复用、不对外展示编号 |
| `book_id` | TEXT | 关联书 | 必填 |
| `started_at` / `ended_at` | INTEGER (unix s) | 起止 | 结束由失焦/离开/退出触发 |
| `chars_read` | INTEGER | 本次可证已读字符数 | 由起止 Locator 的字符区间差计算，**不得估算** |
| `words_read` | INTEGER | 英文按词、中文按字折算 | 中文直接用 `chars_read`，不另算词 |
| `start_locator` / `end_locator` | TEXT | href+progression+锚点 | 与 04 报告的 Locator 方向一致，CFI 只做快路径 |
| `source` | ENUM | `read` / `listen` / `manual` | 听书会话与阅读会话分开计 |
| `interrupted_count` | INTEGER | 中途失焦次数 | 仅用于「是否需要重逢」的判断，不展示 |

会话切分规则（建议值）：连续失焦 **> 90 秒** 或离开书页/切书/最小化即结束；单次会话 < 20 秒不入库（避免误触污染）；**不补签、不合并、不惩罚**。

展示规则：仅在「手账 → 更多 → 阅读记录」与单书详情内呈现「这次读了 N 字 · 用时 mm:ss · 速度」，**不出现目标、连续天数、排行榜、他人对比**；月历只标「有阅读的日子」，断签日留白不提示。

### S2. 伴读的「范围模式」与上下文释义（对齐 Kindle / Readwise / Readest）

```text
POST /ai/ask
{
  "book_id": "…",
  "anchor": { "href": "OEBPS/ch3.xhtml", "progression": 0.42, "cfi": "/6/14!/4/2/1:0" },
  "scope": "read_so_far",          // 默认；"full_book" 仅在已完读或用户显式开启时可用
  "selection": "…≤ 800 chars…",
  "context_before": "…≤ 2000 chars（严格截到当前 CFI）…",
  "max_output_tokens": 300
}
```

- `scope` 默认 `read_so_far`；`full_book` 需二次确认并在 UI 持续标记「本次回答可能含剧透」，且**仅在书籍状态为「完读」或用户在设置中显式允许时可用**（微光现有「已读边界硬约束」应保持为默认路径）。
- 上下文释义（对标 Quick Lookup）：本地 112 词条命中优先；未命中时提供「请求上下文释义」，预算：输入 ≤ 600 tokens、输出 ≤ 300 tokens、**单次会话最多 5 次**，超出改为「本次不再请求」。UI 必须标注「需要联网」与「由模型生成，可能有误」。
- 人物/术语图谱（对标 Readest X-Ray）：只索引到当前 CFI；缓存键 `(book_id, chapter_index, floor(progress*20))`（5% 分桶），回退/换书即失效。
- **明确不做**：代写书评、代写笔记、自动总结流、AI 播客式双人解读（微信读书与 AI 播客赛道的差评与质疑已足够）。

### S3. 本地只读 MCP 出口（对标 Readwise MCP/CLI、微信读书 Skill）

微光是本地优先，**这是我们的天然优势**：不需要账号体系即可提供 Agent 出口。

```jsonc
// tools（全部只读，默认关闭，设置 → 通用与快捷键 → 「允许本机 AI 助手读取」开启）
[
  { "name": "search_library",  "input": { "query": "string", "limit": 20 } },
  { "name": "list_books",      "input": { "status": "reading|want|finished|shelved" } },
  { "name": "get_highlights",  "input": { "book_id": "string", "since": "unix_s" } },
  { "name": "get_sessions",    "input": { "from": "unix_s", "to": "unix_s" } }
]
```

约束：stdio 本机传输、默认只读、写操作（改标签/移动）需单独开关；**手账锁态下所有工具返回空并说明原因**（对齐 DESIGN §5）；导出内容遵循 §5 的「真实来源优先」，模板/demo 不得出现；响应体 ≤ 256 KiB。

### S4. 迁移入口：微信读书 Skill / Kindle Clippings / 通用备份

| 来源 | 入口 | 密钥/文件处理 | 备注 |
|---|---|---|---|
| 微信读书 | 书房 → 导入 → 「从微信读书导入划线」 | 用户自带 `wrk-` Key，**只存本机 `secrets.json`**，不进备份/同步/导出 | 2026 年中文用户最真实的迁移路径（小书童/Readmate/EchoRead 均已验证） |
| Kindle | 导入 `My Clippings.txt` | 本机解析，无需 Amazon 账号 | 小书童同款做法 |
| KOReader / ReadEra | 导入其备份 | 本机解析 | Readest 已在做（`import ReadEra backups`） |
| Readwise / 通用 | Markdown / JSON / CSV | — | 已有（§8 能力 28） |

### S5. 商业模式参数（基于 Lector 一手数据 + 买断实践）

| 项 | 建议 | 依据 |
|---|---|---|
| 广告 | **永不接入** | Lector：$0.11/28 天 vs 2600 行代码 + 转化率提升 3.44pp |
| 试用 | **不做 3–7 天短试用**，改为「不按天数限制的免费版」 | Lector：9 人试用 0 付费；7 笔付费全来自无试用档 |
| 免费层 | 本地书库、全部格式导入、OPDS/慢读箱、导出、系统离线 TTS、每日 N 分钟高级音色（如 15 分钟/天）、手账、完读票根 | Lector / Garden Reads / 小书童的共同切法 |
| 付费点 | 买断解锁：**跨设备同步 + 高级音色无限 + 本机 AI/共读额度 + 电台全库** | 小书童把「同步」作为买断权益；Readwise 把 TTS/AI 放会员 |
| 定价锚点 | 一次性 ¥98–¥168 / $19.99–$39.99；大版本升级另付（Stiva 模式），旧版永久可用 | Lector Lifetime $39.99；Fluence €14.99；Stiva 按大版本 |
| 订阅 | 仅当提供持续服务器成本的能力（E2EE 同步托管、在线 TTS/AI 额度）时才设，且必须可随时导出全部数据 | Emrld Labs / Stiva 的判断框架 |

### S6. 反绩效化清单（写进产品页与设置页）

- 不设连续天数、不设断签提示、不补签、不设年度目标提醒（Kiveo 明确不做）。
- 不设徽章/奖章/积分（Apple Books 2026 反而在加，正好是差异点）。
- 不设公开时长、排行榜、他人对比；不生成「你超过了 X% 的读者」。
- 通知默认全关；「每天一句」类重逢只在用户主动开启后出现（StoryGraph 评论功能默认关闭的做法可借鉴）。
- 若保留 streak（Readwise 2.0 仍在用），必须默认关闭、仅本地可见、不参与任何分享图。

### S7. 慢读箱的「合订成书」（对标 Readest feed book）

把某个 RSS/Atom 源的 N 篇文章（或周末小报）生成一本本地 EPUB 归档，落到书库并可长期保存：

```text
feed_book = {
  feed_url, title, created_at,
  chapters: [{ guid, title, published_at, url, html_path }],  // 只追加，不覆盖
  retention: "keep_all" | "keep_last_50"
}
```

规则：只追加（append-only）；文章正文入库时净化；离线可读；不自动更新已归档章节（避免「书被悄悄改写」）。

## 与现有实现的差距（对照 docs/research/README.md、DESIGN.md 与代码路径）

| 2026 市场事实 | 微光现状 | 差距 | 建议 |
|---|---|---|---|
| Readwise Books 把 session（时间/字数/速度/进度）做成一等数据 | README §5 记录已有 `reading_sessions`（60 秒进位、分钟级）与 `reading_minutes_today`；DESIGN §8 能力 24「月度静读日历」 | **缺字数、速度、起止 Locator、来源（读/听）**；统计只有分钟 | S1：扩字段，不改语义，不加目标 |
| Kindle Ask this Book 提供「读到此处 / 全书」显式模式；Readest X-Ray 只到当前页 | DESIGN §5「已读边界」为硬约束；能力 13/14（久别重逢、人物图谱、段落共读） | 方向一致，但**没有显式的用户可选模式**，也没有「术语/上下文释义」这一档低成本入口（现有只有 112 词条离线词典，能力 12） | S2：`scope` 字段 + 上下文释义预算 |
| Readwise MCP/CLI、微信读书 Skill、Readwise Books MCP | DESIGN §8 34 项能力中**没有 Agent/MCP 出口**；能力 15 是 BYOK（把模型接进来），不是把数据给出去 | **完全空白**，而这恰是本地优先的天然优势 | S3：本地只读 MCP |
| 微信读书 Skill 成为中文用户的数据出口（小书童/Readmate/EchoRead 均依赖） | 能力 01（导入）仅本地文件；能力 28（导出）只有 Obsidian/Markdown/Notion | **没有「从微信读书搬出来」的入口** | S4 |
| Readest：生词表 + Anki 同步、词典停靠、阅读尺、忽略出版商字体、对话高亮、RSVP | 能力 10/11/12 覆盖目录、搜索、划线、词典 | 缺生词本/Anki、缺「忽略出版商字体」、缺阅读尺等排版细项 | 视用户反馈排期，不作为 P0 |
| 小书童 1.2 **移除 AI 与云端朗读**、改本机系统语音、终身买断 | 能力 15/17 保留 BYOK 与双轨 TTS（本地 Kokoro + 云端） | 方向相反但**不冲突**：微光是「默认关闭 + 本地优先」，关键是要把「数据不外发」写成可见承诺（设置页一行说明 + 一键查看「本次会话外发了什么」） | 在 AI 共读设置里加「外发记录」视图 |
| Kiveo「床头七本」、Readwise Queue/Inbox/Archive | 书房为「续读纸页 + 单一书列」（DESIGN §3.1），有在读/想读/完读/搁置四态 | 缺一个「接下来读什么」的**短队列**（≤7 本），目前靠书列与筛选 | 可选：书列顶部加「床头」置顶区，仍遵守首屏 ≤6 项预算 |
| Readwise 官方 Obsidian 插件为单向、编辑不回传 | 能力 28 导出 Obsidian Vault / 单书 Markdown / Notion CSV | **未在规格中写明单向语义与冲突策略** | 在 §8 能力 28 增加「已导出文件被用户修改后如何处理」的验收点 |
| Lector：删广告、关试用、买断 | 微光无广告、无试用（符合）；商业模式尚未在 README/DESIGN 中定稿 | 缺定价与分层规格 | S5 |
| Apple Books 2026 加奖章；Readwise 2.0 首页强调 streak | DESIGN §2.3 明令「禁统计徽章、读者排名、完读编号」；§4.3 票根无编号 | **已领先**，建议把这条写进对外文案 | S6 |
| 微信读书 AI 书/AI 书评/AI 划线评论引发差评 | 微光 AI 默认需主动点击、范围预览二次确认（§4.2 第 4 点） | **已领先**；需补「外发记录」与「不生成内容进书库」的可见承诺 | S2/S6 |

## 矛盾与缺口

**矛盾（记录不调和）**

1. **微信读书的 AI 战略与用户感受冲突**：官方在鸿蒙 1.0.0（2026-06-26）上线「AI 问书」等 AI 与社交能力（<https://ex.chinadaily.com.cn/exchange/partners/82/rss/channel/cn/columns/sz8srm/stories/WS6a3de2fea310d709c2fba37e.html>），同期用户侧出现「AI 书 + AI 划线评论 + AI-to-AI 书评链」的集中差评（见发现 12）。二者都是事实，冲突在「AI 是提升还是稀释」。
2. **「本地私有」与第三方统计并存**：阅粒读伴在同一页面宣称本地优先，同时说明使用友盟做统计与性能分析。微光若对外宣称「无追踪」，需自查是否含任何 SDK/遥测。
3. **Readwise 的「local-first」退让**：官方更新明确把搜索从 local-first 改为服务端索引以获得跨设备一致性；这与本地优先阵营的口号相反，也说明「本地优先」在超大库与跨设备场景有真实代价。
4. **Readwise 价格口径**：官网年付 $9.99 / $7.99，用户评论反复抱怨「$12/month」（月付）。不是价格矛盾，但**用户对「阅读软件按月付费」的抵触是真实的**。
5. **Matter 存活**：第一轮记录「有第三方称 Matter 2024 年关闭」；本轮核实其 2026-11/12 仍有官方更新与商店版本，**以官方为准，第三方说法作废**。
6. **streak 的有效性 vs 讨厌度**：Readwise 2.0 把「completion screen worthy of your streak」当卖点，Kiveo/小书童把「无 streak」当卖点。**没有公开数据能判定哪一方留存更好**——不要据此断言。

**缺口（未能核实）**

- Amazon 是否允许关闭 AI 摘要功能：有第三方（<https://www.banthebots.org/explainers/kobo-vs-kindle>）称「官方文档写明摘要功能无法关闭」，**未找到 Amazon 原文，待核实**。
- Reeder、Instapaper、Wallabag、Polar、Literal.club 在 2025–2026 的实质性更新：**本轮未取得一手更新**（仅在 Pocket 替代品盘点中被提及）。Oku 需区分：`oku.club`（书架伴侣）仍在，`oku.today` 是同名不同产品（儿童朗读练习）；`Oku: Book Tracker & Companion` iOS 版显示已于 2024-03-14 从 App Store 移除（<https://www.appbrain.com/appstore/oku-book-tracker-companion/ios-1604015977>）。
- Matter Premium 价格、Books Plus 价格、Readwise Books 收入、StoryGraph/Fable 留存：**均无一手数据**。
- 微信读书 AI 争议所引小红书/微博原帖：媒体转述，未逐条核原帖。
- 中国区 App Store / Google Play 最新评论：**本轮未直接抓取原始评论流**（依赖聚合站与媒体），差评占比类数字口径由第三方定义。
- 「安静系」产品（Kiveo、Garden Reads、小书童、言外等）的留存与收入：**无公开数据**。

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- Readwise Reader Update #14（2026-08-06）<https://readwise.io/reader/update-aug2026> — Global Ghostreader / Quick Lookup / MCP / 搜索与 EPUB 改进的一手说明
- Readwise 定价 <https://readwise.io/pricing/reader> — 2026-12 价格与 Books Plus 归属
- Readwise Books 官网 <https://readwise.io/books>、发布博文 <https://blog.readwise.io/readwise-books-launched/>、计划说明 <https://blog.readwise.io/readwise-books/> — 会话模型、免费策略、MCP、e-ink 适配
- TechCrunch <https://techcrunch.com/2026/12/17/readwise-books-launches-its-all-in-one-alternative-to-kindle-and-goodreads/> — 第三方对发布时间的确认
- Amazon 官方 <https://www.aboutamazon.com/news/books-and-authors/kindle-recaps-feature-ebook-series-refreshers> — Story So Far / Ask this Book 的官方口径与「可选全书」模式
- 9to5Mac <https://9to5mac.com/2026/06/11/amazons-story-so-far-feature-rolling-out-to-us-kindles-and-iphone-app/>、TechRadar <https://www.techradar.com/tablets/ereaders/amazons-ask-this-book-feature-is-finally-rolling-out-to-kindles-but-certain-models-and-regions-may-be-excluded/> — 推送节奏与固件版本
- Readest Releases <https://github.com/readest/readest/releases>、v0.12.26 <https://github.com/readest/readest/releases/tag/v0.12.26>、v0.12.20 <https://github.com/readest/readest/releases/tag/v0.12.20>、feed book PR <https://github.com/readest/readest/pull/5039> — 桌面本地优先竞品的功能清单
- Matter 官方 <https://www.getmatter.com/quality-of-life/> — 2026-11 的 52 项改进
- The StoryGraph changelog <https://roadmap.thestorygraph.com/changelog>、Kobo 集成报道 <https://www.theverge.com/tech/934813/kobo-e-readers-are-adding-support-for-amazon-free-goodreads-competitor-storygraph>、开发日志 <https://buttondown.com/nodunayo/archive/the-one-woman-dev-team-diaries-237/>
- 微信读书 Skill 官方 <https://weread.qq.com/r/weread-skills>、仓库 <https://github.com/Tencent/WeChatReading>、SKILL.md <https://github.com/Tencent/WeChatReading/blob/main/skills/SKILL.md>
- 少数派：微信读书 Skill <https://sspai.com/post/109894>、Readmate <https://sspai.com/post/114288>、Cubox 桌面版 <https://sspai.com/post/106250>、Kindle+微信读书 <https://sspai.com/post/119198>、越狱 Kindle <https://sspai.com/post/118149>
- 小书童帮助页 <https://xiaoshutong.app/support> — 移除 AI/云端朗读、终身版、密钥只存本机
- 阅粒读伴 <https://yueli.com/special/yuelilibrary.html> — 12 读伴人格与本地优先声明（含友盟说明）
- Kiveo <https://kiveo.app/why-kiveo/>、Garden Reads <https://gardenreads.app/> — 「不做什么」的显式清单
- Lector 首月复盘 <https://vc.ru/life/3326171-opyt-zapuska-oflayn-chitalki-lector-v-google-play-bez-reklamy> — 广告/试用/买断的一手数据
- Stiva <https://www.stiva.app/blog/why-stiva-has-no-subscription/>、Fluence <https://fluencereader.com/paid-once/> — 买断/按大版本
- Readwise → Obsidian 官方文档 <https://docs.readwise.io/highlights/docs/exporting-highlights/obsidian>、<https://docs.readwise.io/highlights/docs/exporting-highlights>
- V2EX <https://www.v2ex.com/t/1126035>、LINUX DO <https://linux.do/t/topic/260698?tl=zh_CN> — 打卡体验的用户原帖
- 微信读书评价聚合 <https://appreview.qiaomu.ai/apps/cn/952059546/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6>、什么值得买 <https://post.smzdm.com/p/axkl94k4/>、<https://post.smzdm.com/p/a03xwvrw/>、AI 瞭望 <https://observai.cn/ai-wechat-reading-book-review/>
- ProdApps Readwise 评价分析 <https://productivity-apps.com/apps/readwise-reader/advisor>
- 虎嗅 AI 播客 <https://www.huxiu.com/article/4825085.html>
- 墨卡 <https://apps.apple.com/tw/app/%E5%A2%A8%E5%8D%A1-moka/id6775122875>、Refrain <https://apps.apple.com/cn/app/refrain-%E8%AF%AD%E5%BD%95%E4%B8%8E%E6%83%B3%E6%B3%95/id6805014758>、言外 <https://apps.apple.com/hr/app/%E8%A8%80%E5%A4%96-%E5%A5%BD%E8%AF%8D%E5%A5%BD%E5%8F%A5/id6820106604>、金句易 <https://quoteeasy.app/zh-hans/>、拾墨 <https://maxch.cc/>、Seekquel <https://seekquel.app/reading-notes>、EchoRead <https://apps.apple.com/cn/app/echoread-%E4%B8%93%E6%B3%A8%E4%BA%8E%E6%B7%B1%E5%BA%A6%E9%98%85%E8%AF%BB%E7%9A%84-ai-%E7%AC%94%E8%AE%B0%E5%B7%A5%E5%85%B7/id6740475635>
- Fable 商店页 <https://play.google.com/store/apps/details?id=co.fable.fable>、<https://apps.apple.com/us/app/fable-track-discuss-books/id1488170618>
- How-To Geek <https://www.howtogeek.com/open-source-kindle-alternatives-that-give-more-control-over-books/>、Apple Books 2026 <https://9to5mac.com/2026/10/06/ios-27-2-gives-apple-books-new-design-updates-as-iphone-duo-nears/>

**降权 / 未采用**

- SReader、Velo Reader、leaf、Siftivo、makeheadway、bookwiseapp、toprankedapps、onbo-hub、stringers、peekly、theusefulmedia 等：营销页或聚合估算，无法溯源到一手数据；仅在无可替代时作为「趋势存在」的旁证。
- 书尖 AI 相关「实测」（阿里云社区、凤凰网）：软文性质，数字不可信。
- banthebots.org 关于「Kindle 摘要无法关闭」：未找到 Amazon 原文，仅记为待核实。
- 第一轮已覆盖且本轮无新事实的来源（微信读书会员价、掌阅/番茄价格、蜗牛读书等）：不重复引用。
