# R03 · 真实用户口碑：他们为什么留下、为什么骂、为什么付费（第四轮增量）

> 专题：把「高级 / 优雅 / 治愈」翻译成用户自己说过的原话；按频次排 20 条抱怨；10 个付费点；民间用法。
> 基线：`docs/research/round2/R11-healing-psychology.md`（治愈的第一性原理）、`docs/research/round3/R18-ai-reading-what-users-want.md`（AI 差评结构）、`docs/research/round2/R02-reading-products-2026.md`（微信读书差评聚合、买断模式、Lector 一手数据）。本轮只写**旧报告没有的原话、更细的计数、没被覆盖的角度**；R02 已写过的「微信读书 AI 书评链」「365 天挑战是解脱不是开心」「Lector 广告 $0.11」不重复展开，只在有新证据时补。
>
> **方法与检索限制（如实记录）**
> 1. **一手评论流已回源**：用 Apple 官方 iTunes 客户评论 RSS（`itunes.apple.com/{cn|us}/rss/customerreviews/page=1/id={appId}/sortby=mostrecent/json`）与 iTunes Lookup API 取**原文、星级、日期、版本**。这是本轮唯一能逐条核对的「用户原话」来源。
> 2. **样本口径（必须随结论一起引用）**：每个 App 只取「最近一页」（约 50 条），且本轮只读到每页的前若干条。实读条数：潮汐 **43**（2026-10-12→12-20）、微信读书 **约 55**（2026-12-08→12-21）、小宇宙 **14**、flomo **13**、Day One **13**、Endel **13**、Calm **9**、Readwise Reader **8**。**这是「最近写评论的人」，不是「所有用户」**；Apple 侧还有系统性偏差（AppTrendKit 实测：写评论的人里 69% 是 1–3★，而这些 App 的中位评分是 4.7）。因此本报告所有百分比只用于**排序**，不用于估计总体满意度。
> 3. **未能回源**：豆瓣原帖（反爬验证页，只拿到搜索摘录）、Reddit（`reddit.com/*.json` 返回 HTML 而非 JSON）、Trustpilot（403）、V2EX / 知乎 / 小红书 / 微博 / B 站（未取原帖）。凡引自这些渠道的句子均标注「搜索摘录，未回源」。
> 4. **第三方聚合数字未独立核验**：appslupa（Speechify 27% 提及计费）、citatio.ai（Storytel 3.7/5、8,179 条）、appeye（Apple Books 79/100）、apptracker、qiaomu（微信读书 160 条缓存、差评 24%）——只作旁证，不作为决策依据。
> 5. 官方评分（iTunes Lookup，2026-12-22 取）：微信读书 **4.85998 / 1,716,838 条**（cn）；潮汐 **4.84504 / 153,381 条**（cn）；小宇宙 **4.8456**；flomo 53,647 条；Day One（us）119,433 条；Readwise Reader **4.6096**；Readwise Books **4.9596**（新品）。

---

## 摘要（≤5 条，可执行）

1. **「高级 / 治愈」在用户嘴里不是风格词，是四个可验收的否定句：没广告、没弹窗、没信息流、没引导。** 微信读书好评里最高频的词是「没有广告 / 良心 / 干净简洁 / ui 精美 / 质感不错」（样本 55 条里 ≥8 条直接夸无广告）；英文侧对应词是 **cozy**，且用户把广告直接判为不可接受：「I just want a simple, cozy place to enjoy the books… **Ads in a supposedly cozy place is unacceptable.**」→ 微光应把「不打扰清单」写成产品页与设置页的可见承诺，而不是内部风格指南。
2. **第一大抱怨不是功能缺失，是「钱被悄悄拿走」**：潮汐最近一页 43 条里有 **13 条（≈30%）** 在说自动扣费 198 元 / 试用到期无提醒 / 退款被拒；Endel 13 条里 4 条、Calm 9 条里 2 条同题；HN 用户点名「Both come with a Trial but don't tell you the price until you register」。**这不是「定价」问题，是「告知」问题**——微光若做付费，必须做到：试用结束前提醒、应用内显示下次扣费日与金额、取消入口一键可达、取消后显示「已取消，权益到 X 日」。
3. **用户对「阅读舒适度」的诉求与微光现行对比度策略正面冲突。** 微信读书 4★ 长评：「看长了时间很容易眼睛疼…字体与背景之间对比度太高了…字有时候太黑太密了看一会真的有点眼冒金星…希望可以设置一下能够把字体的饱和度调低的选项」。而 DESIGN §2.1 九套空间的 Ink/Paper 对比度是 **12.57–14.05:1**（WCAG AAA 只要求 7:1）。**建议加「墨色浓度」三档并把淡档定在 8.0–9.5:1**，仍过门禁。
4. **「默认不显示别人的痕迹」有强证据。** 豆瓣小组帖（2026-02-09）最高赞回复（311 赞）：「一边读一边看别人的评注…他人的评注也成了作品的一部分，可我认为这部分对我来说没什么价值，甚至有损原作。跟看影视剧开弹幕一样」；楼主二编：「感觉大家偏向不看划线的多，果然还是该关掉好些」。微信读书评论区同时是「最好的部分」（「有时书友的评论比书更精彩」）与「最坏的部分」（AI 长文、剧透、作者私信求改中评）。**微光没有社交，天然站在对的一侧——但任何未来的「共读 / 回响」必须默认私密、默认不显示他人内容。**
5. **听书的第一付费抱怨是「位置丢了」。** ElevenReader 评测（Kenning，2026）：「Paying users complain about **lost reading positions** and buggy updates」；微信读书用户则抱怨「听书阻止屏幕熄屏」「AI 的声音太单一…太偏向机器人了」。同时 HN 有人用本地 Kokoro 在 8GB M1 Air 上「make my own audiobooks now - for free」，最爱音色 `am_michael`——**微光的本地 TTS 路线被社区独立验证，验收项应加上「听书位置与 CFI 一起持久化、跨重启不丢」。**

---

## 关键发现

### 1. 「高级 / 优雅 / 治愈」在用户嘴里具体指什么（原话）

**结论**：中文用户用「干净 / 简洁 / 精致 / 质感 / 纯粹 / 舒适 / 静心」；英文用户用 **sleek / delightful / cozy / simple / beautiful / impeccable**。全部指向**低噪音**，没有一条指向装饰。
**来源与原话**：
- 微信读书：「界面干净简洁」「ui 精美，同时支持导入书籍」「质感不错」「没有任何广告的APP…希望保留这份纯粹」「让阅读纯净一点吧好吗」（<https://itunes.apple.com/cn/rss/customerreviews/page=1/id=952059546/sortby=mostrecent/json>）
- 潮汐：「请保持简单！保持精致！」「首先是被设计的美术风格吸引进来的，很简洁又好看，看着就很舒适」「比较喜欢之前的极简风格，可用性高」（<https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1077776989/sortby=mostrecent/json>）
- flomo：「简练、清晰」（<https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1552314395/sortby=mostrecent/json>）
- 小宇宙：「简洁的界面」「没什么广告也有很多优质内容」（<https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1488894313/sortby=mostrecent/json>）
- Day One：「No ads, and a fantastic simple journal app」（<https://itunes.apple.com/us/rss/customerreviews/page=1/id=1044867788/sortby=mostrecent/json>）
- Readwise Reader：「impeccable interface. so easy to use, yet so many awesome features」「beautiful design… the process is seamless and beautiful」（<https://itunes.apple.com/us/rss/customerreviews/page=1/id=1567599761/sortby=mostrecent/json>）
- Apple Books（MPU Talk，2026-04-02，已回源）：「Every one of them feels rough and unpolished, compared to the sleek, delightful UI of Apple Books… I just want a simple, cozy place to enjoy the books… Ads in a supposedly cozy place is unacceptable.」（<https://talk.macpowerusers.com/t/apple-books-is-great-if-you-source-your-own-epubs/44946>）
- 桌面端的「高级」定义（少数派，2026-10-21，开发者自述，已回源）：「自带的 Apple Books 虽好，但它像一个庞大的内容商店。而像 calibre 这样的软件，用它来看电子书，我真的一点欲望也没有」「找不到一个像 macOS 预览一样轻快、双击即开又有原生质感的 EPUB 软件」「阅读最怕被繁杂的操作打断思绪」（<https://sspai.com/post/116838>）
**证据类型**：一手评论 + 官方商店评论流 + 社区帖（已回源）｜**置信度**：高（措辞）；中（外推到微光）

### 2. 最常见的 20 条抱怨（按「跨源复现度 × 样本内计数」排序，非总体频率）

> 排序方法：先按本轮实读样本内的出现次数，再按在几个不同产品 / 渠道复现。**没有总体频率数据**，不要当作市场份额。

| # | 抱怨 | 本轮证据（计数 / 原话） | 证据类型 | 置信度 |
|---|---|---|---|---|
| 1 | 试用 / 自动续费扣款且无提醒、退款难 | 潮汐 **13/43**；Endel 4/13（「I canceled my membership within 10 minutes…a week later I was charged $120」）；Calm 2/9（「$79.99 same day annual charge… bait and switch」）；消费保投诉（2026-08-13，潮汐退款被拒，<https://www.xfb365.com/tousu/102107626>） | 一手评论 + 投诉平台 | 高 |
| 2 | 付费墙 / 以前免费的功能被挪到会员后 | 微信读书「不开会员不能听导入的书籍了，以前的版本还可以」；潮汐「先斩后奏 睡一宿录了10多条录音 不开会员只能听一条」；Readwise「It's all or nothing」；AppTrendKit：Books 类目 1–3★ 中 paywall 占 17% | 一手评论 + 第三方聚合 | 高 |
| 3 | 广告（开屏 / 信息流 / 弹窗） | AppTrendKit（2026-10-26，773 个 App / 120,472 条评论）：Books 类目 **广告 23% 为第一**；Endel「ads are OBNOXIOUS」；反面：微信读书 / 潮汐 / 小宇宙 / Day One 好评高频夸「没广告」 | 第三方聚合 + 一手评论 | 中高 |
| 4 | 首启问卷 / 引导冗长且不可跳过 | 潮汐「又臭又长的引导还不能跳过」「进入APP罗里吧嗦…进入之前各种选项」；Endel「You have to answer a ton of personal questions before you can do anything」 | 一手评论 | 高 |
| 5 | 功能膨胀、界面变复杂，老用户出走 | Day One 1★（2018 年起）：「Developers have ruined the journaling experience by adding so many distracting "features"… Without any option to unclutter the interface, its time to move on」；潮汐「越更新越难用 还我简洁界面」「新的闹钟页面好难看…好想退回历史版本」 | 一手评论 | 高 |
| 6 | AI 生成内容污染（书评 / 划线 / 封面 / 朗读 / 插画） | 微信读书「别在我推荐页放你那雷霆 ai 图封面的书了行不…让阅读纯净一点吧好吗」；Calm 1★（10 年终身会员）：「To use ai art is such a slap in the face… What else is ai generated? So I can avoid it」；Storytel（Trustpilot，搜索摘录）：「AI böcker… AI uppläsare, AI kundtjänst」 | 一手评论 + 搜索摘录 | 高（个案） |
| 7 | 阅读进度 / 听书位置丢失或乱跳 | 微信读书聚合站「最近阅读总是进度乱跳」（未回源）；ElevenReader（Kenning，已回源）「2026 user reviews complaints about bugs and **lost reading positions**」；微信读书「看完之前的划线内容后默认当前页就是阅读进度了，想返回非常麻烦」 | 一手评论 + 评测 + 聚合站 | 中高 |
| 8 | 同步状态不透明 / 数据丢失 | flomo 1★：「之前的版本总有几个笔记是待同步状态…甚至不知道是哪几个笔记…这种同步的混乱…总担心笔记数据是不是错乱缺失」；另一条 1★「Loss of 1 year worth of memo content out of the blue!」 | 一手评论 | 高（个案） |
| 9 | 排版与眼睛疲劳（对比度过高、段距不足、字太黑太密） | 微信读书 4★：「内容排版上还可以再改改（例如段与段之间可以隔开一点）…字体与背景之间对比度太高了…字有时候太黑太密了看一会真的有点眼冒金星」 | 一手评论 | 中高（个案，但与 DESIGN §2.1 直接冲突） |
| 10 | TTS 声音机械 / 单一 / 小说对白平 | 微信读书：「AI 的声音太单一了…还是太偏向机器人了」「二三年二四年的都有点太假了，听着没有什么代入感」；ElevenReader（Kenning）：「a reviewer found fiction dialogue flat」 | 一手评论 + 评测 | 高 |
| 11 | 性能：卡顿 / 闪退 / 功耗 / 阻止熄屏 | 潮汐「iPad 版套壳，播放声音时能吃掉十几瓦的功耗」；微信读书「m4 的 pad 上看小说没图片的小说居然卡顿」「难绷，听书阻止屏幕熄屏」；flomo「ios 怎么打两个字就卡顿」；Day One「stuck at 75% loaded」 | 一手评论 | 高 |
| 12 | 客服不可达 / 退款慢 | Calm「it'll be several days to respond to emails」；Endel「I called to left a message and have not heard back」；潮汐消费保「未在处理时限内收到对方有效回复」 | 一手评论 + 投诉平台 | 高 |
| 13 | 桌面端缺失或功能不全 | 微信读书 1★「至今仍不支持鼠标控制上下滚动！几个月前就反馈过」；Endel「Mac app version finally updated!… Just wish you could resize the window」；潮汐「希望还是开发个正经的 MAC 版」 | 一手评论 | 高 |
| 14 | 睡眠定时 / 定时播放入口难找 | 小宇宙节目评论区：「这个没有定时功能吗」→ 回复「左下角有个小螺丝帽上面有 zzz 的 点开就有睡眠设置了」 | 一手评论（节目页，搜索摘录） | 中 |
| 15 | 试用不显示价格，注册后才看到 | HN（2026-11-28，已回源）：「Both come with a Trial but don't tell you the price until you register」；Day One：「I'm so tired of downloading app that say free just to find out later I have to pay to continue. Just say up front if there will be a cost please.」 | 一手评论 | 高 |
| 16 | 内容下架 / 库里没有 | 微信读书「书动不动就下架」「书评一堆，一看状态是待上架」「在小程序上面搜到一本书 让下载 app 看 结果 app 根本没上架这本书」 | 一手评论 | 高 |
| 17 | 社交压力与评论环境（剧透 / 骂战 / 作者私信求改评） | 微信读书 11-11 剧透吐槽（chatpicture，搜索摘录）；V2EX「微信读书现在打拳也太严重了吧」（搜索摘录）；什么值得买（2026-10-23，已回源）：读者打「一般」后收到作者三条私信要求改评，小红书帖 1700+ 赞 / 400+ 评论（<https://post.smzdm.com/p/a03xwvrw/>） | 媒体 + 社区（部分未回源） | 中高 |
| 18 | 可发现性差（功能藏在深处） | Readwise：「It doesn't tell you to make it just tells you to filter them… I've been trying to figure it out for days」；Apple Books 关闭书店的开关藏在「设置 > 屏幕使用时间 > 内容与隐私限制」里（MPU Talk，已回源） | 一手评论 + 社区 | 高 |
| 19 | 导出 / 自有内容受限 | flomo：「必须要把内容导出到本地」（换 App 的前提）；Readwise：「I'm unable to save any of my own content. There has to be a URL」；Readest（Google Play，搜索摘录）：「笔记导出建议…可以自定义各种导出内容」 | 一手评论 + 搜索摘录 | 中高 |
| 20 | 插图白底在有色纸面上突兀 / 原书字体被一刀切替换 | Readest（Google Play，搜索摘录）：「书中嵌入的白色背景的插图在有色阅读背景下比较突兀。这方面静读天下有个自动去除图片背景的功能就好一些」；Silverlinger（少数派，已回源）：「一刀切的结果，就是整本书被『熨平』成了索然无味的纯文本」 | 搜索摘录 + 开发者自述 | 中 |

> 第 21 条「打卡 / 排行榜压力」已由 round2/R02 覆盖（微信读书 365 天挑战「不是开心，是解脱」），本轮无新证据，不重复。

### 3. 愿意付费的 10 个点（每条附原话或一手数字）

1. **无广告 / 纯净**——「很少有 app 是让我心甘情愿去开会员的…音频质量非常高，而且没有广告」（潮汐 5★）；「没广告就很好」（潮汐 5★）；「No ads, and a fantastic simple journal app」（Day One 5★）。
2. **买断**——flomo 4★：「能不能一次性买断，如果后续乱收费怎么办…如果乱收费的话，我会粉转黑」；「这个软件后面收费高的话我也会换的，必须要把内容导出到本地」。
3. **导出到本地 / 数据可带走**——同上；Readwise 用户把「save my own content」列为是否值得订阅的前提。
4. **跨设备与桌面端**——微信读书 5★：「Mac 也能用太棒了…用电脑看微信读书和订阅的公众号确实太方便了」；「可以多个电子设备一起看书啦」。
5. **声音质量与音色数量**——微信读书 5★：「AI 的声音什么时候更新？需要新声音！」；HN：「$10 isn't awful and you don't end up with narrators you dislike or abridged versions of old books」。
6. **长期记录的可回望**——flomo 5★：「拜托一直做下去呀，承载了我几年的记录呢」；Day One 5★：「save all of some journal entries as a pdf, look back over the years at today's date」。
7. **低摩擦开始写 / 写**——flomo 5★：「这款笔记软件治好了我的完美主义」；「让我每天都写感恩日记 很多回看都已经实现」。
8. **被当人对待的客服与试用弹性**——Readwise 5★：「when my (already generous) free trial ended, they extended it by three more months for me + were highly responsive to emails. I did not feel like a random user」（同条：「this is the only app I've found worth paying a yearly subscription for」）。
9. **免费层足够用、且不施压**——Day One 5★：「Have used the free version for many years. No pressure ever to pay」；潮汐 5★：「免费内容就够我用了」「免费而且非常好用…姑且没有发现比这个应用更好用的免费 APP」。
10. **助眠 / 专注 / 睡眠定时等「场景能力」**——潮汐 5★：「潮汐的『再次入睡』和 yoga 系列能够帮助我再次进入睡眠状态…午休也能让人一下午都精神饱满」；Endel 5★：「I love that it doesn't have a set "end" time by default per sound」。

**证据类型**：一手评论（App Store 官方评论流，已回源）+ HN（已回源）｜**置信度**：高（个案原话）；**「愿意付费」的因果与金额分布无数据**。

### 4. 用户自己发明的「民间用法 / 仪式」

| 用法 | 原话 | 出处 |
|---|---|---|
| 把 App 当**读书时的背景声** | 「我只是读书学习时使用，可以让我更静心，更专心」（潮汐 5★）；「the other sounds help keep me reading at night」（Endel 5★） | App Store 评论流 |
| **每晚伴眠 = 老朋友** | 「用潮汐八年了…从简单听白噪到现在每晚伴眠，如同老朋友般」 | 潮汐 5★ |
| **独处时听播客 = 与自己对话** | 「独处时经常听，算是自己与自己心灵的交流」 | 小宇宙 5★ |
| **深夜电台 / 挂睡 FM** | 节目自述「希望可以成为陪伴你入睡的伙伴」；另一档「一个挂睡 FM」听友回帖「我会一直听着这期，直到调完作息！」 | 小宇宙节目页（搜索摘录） |
| **做家务 / 遛狗时听书** | 「手上做活，耳朵听书，齐头并进！」（微信读书 5★）；「现在大部分时候是听书，做家务，遛狗时间听」（华人论坛，搜索摘录） | App Store + 论坛 |
| **用 AI 朗读替代 Audible** | 「the Eleven Reader app… has fully replaced it for me. I prefer using the same AI voice for all my books, without the hassle of even the minimal steps that buying Audible books requires. It supports offline reading too.」 | HN 2026-11-28（已回源） |
| **本地自己造有声书** | 「I'm personally using this locally: pdf-narrator (Python frontend for Kokoro) on my M1 Macbook Air (2020, 8GB RAM) and it's incredible. I make my own audiobooks now - for free! My favorite voice is am_michael」 | HN 2026-11-29（已回源） |
| **感恩日记 + 回看「已实现」** | 「自从用了这个软件 我学会了写日记…让我每天都写感恩日记 很多回看都已经实现」 | flomo 5★ |
| **每年同一天回看** | 「look back over the years at today's date」 | Day One 5★ |
| **把阅读 App 当纸质书替代** | 「为此还闲置了 kindle，买了国产阅读器」；「两个月的时间读了 260 个小时…买纸质书籍很难买得到」 | 微信读书 5★ |
| **把日贴当书翻** | 「更喜欢左右翻页的感觉，有种书本的感觉，而且上下翻动和刷短视频的设计很像」 | 潮汐 5★（6 年用户） |

**证据类型**：一手评论 + HN（已回源）+ 节目页（搜索摘录）｜**置信度**：中高（个案）

### 5. 【用户原话证据表】（可直接进 DESIGN 评审与文案评审）

| # | 原话（逐字） | 产品 / 星级 | 日期 | 来源 | 类型 |
|---|---|---|---|---|---|
| 1 | 「请保持简单！保持精致！」 | 潮汐 5★ | 2026-12-16 | App Store cn RSS | 一手 |
| 2 | 「首先是被设计的美术风格吸引进来的，很简洁又好看，看着就很舒适。」 | 潮汐 5★ | 2026-11-04 | 同上 | 一手 |
| 3 | 「还我简洁界面」 | 潮汐 1★ | 2026-12-04 | 同上 | 一手 |
| 4 | 「更喜欢左右翻页的感觉，有种书本的感觉，而且上下翻动和刷短视频的设计很像…设计成书本的形式感觉舒服一些」「比较喜欢之前的极简风格，可用性高…现在一些地方改成圆形了，还是比较喜欢之前方框的样子」 | 潮汐 5★ | 2026-12-08 | 同上 | 一手 |
| 5 | 「用都没好好用过直接扣我 198 还怎么退都退不了！」 | 潮汐 1★ | 2026-12-18 | 同上 | 一手 |
| 6 | 「不开会员无法试用 但试用一天不好用已经卸载了 结果翻看账单发现自动扣款年费 重点是期间没有任何短信或者信息提示」 | 潮汐 1★ | 2026-12-04 | 同上 | 一手 |
| 7 | 「又臭又长的引导还不能跳过」 | 潮汐 1★ | 2026-12-07 | 同上 | 一手 |
| 8 | 「用潮汐八年了…从简单听白噪到现在每晚伴眠，如同老朋友般」 | 潮汐 5★ | 2026-11-08 | 同上 | 一手 |
| 9 | 「终于找到背景音的软件了…我只是读书学习时使用，可以让我更静心，更专心」 | 潮汐 5★ | 2026-11-05 | 同上 | 一手 |
| 10 | 「很少有 app 是让我心甘情愿去开会员的…音频质量非常高，而且没有广告」 | 潮汐 5★ | 2026-10-16 | 同上 | 一手 |
| 11 | 「界面干净简洁」 | 微信读书 5★ | 2026-12-14 | App Store cn RSS | 一手 |
| 12 | 「ui 精美，同时支持导入书籍。」 | 微信读书 5★ | 2026-12-09 | 同上 | 一手 |
| 13 | 「没有任何广告的 APP…希望保留这份纯粹」 | 微信读书 5★ | 2026-12-14 | 同上 | 一手 |
| 14 | 「有时书友的评论比书更精彩，读书不再是一个人的独舞了」 | 微信读书 5★ | 2026-12-19 | 同上 | 一手 |
| 15 | 「别在我推荐页放你那雷霆 ai 图封面的书了行不…让阅读纯净一点吧好吗，这种图看得人恶心。」 | 微信读书 4★ | 2026-12-13 | 同上 | 一手 |
| 16 | 「不开会员不能听导入的书籍了，以前的版本还可以」 | 微信读书 2★ | 2026-12-16 | 同上 | 一手 |
| 17 | 「看长了时间很容易眼睛疼…（例如段与段之间可以隔开一点）再就是字体与背景之间对比度太高了…希望可以设置一下能够把字体的饱和度调低的选项」 | 微信读书 4★ | 2026-12-08 | 同上 | 一手 |
| 18 | 「比较喜欢听书，但是感觉这个 AI 的声音太单一了…还是太偏向机器人了」 | 微信读书 5★ | 2026-12-16 | 同上 | 一手 |
| 19 | 「手上做活，耳朵听书，齐头并进！」 | 微信读书 5★ | 2026-12-08 | 同上 | 一手 |
| 20 | 「至今仍不支持鼠标控制上下滚动！几个月前就反馈过」 | 微信读书 1★ | 2026-12-15 | 同上 | 一手 |
| 21 | 「看完之前的划线内容后默认当前页就是阅读进度了，想返回非常麻烦」 | 微信读书 5★ | 2026-12-15 | 同上 | 一手 |
| 22 | 「Mac 也能用太棒了…用电脑看微信读书和订阅的公众号确实太方便了」 | 微信读书 5★ | 2026-12-10 | 同上 | 一手 |
| 23 | 「独处时经常听，算是自己与自己心灵的交流。」 | 小宇宙 5★ | 2026-12-18 | App Store cn RSS | 一手 |
| 24 | 「简练、清晰」 | flomo 5★ | 2026-12-07 | 同上 | 一手 |
| 25 | 「这款笔记软件治好了我的完美主义」 | flomo 5★ | 2026-12-03 | 同上 | 一手 |
| 26 | 「能不能一次性买断，如果后续乱收费怎么办…我会粉转黑」 | flomo 4★ | 2026-12-08 | 同上 | 一手 |
| 27 | 「这种同步的混乱，即让人无法快速引用新笔记，还总担心笔记数据是不是错乱缺失。需求：1. 能知道哪些笔记同步有问题…2. 确保新笔记的同步最优先」 | flomo 1★ | 2026-11-17 | 同上 | 一手 |
| 28 | 「No ads, and a fantastic simple journal app… look back over the years at today's date」 | Day One 5★ | 2026-12-18 | App Store us RSS | 一手 |
| 29 | 「Option bloat creates clutter and confusion… Developers have ruined the journaling experience by adding so many distracting "features"… Without any option to unclutter the interface, its time to move on.」 | Day One 1★ | 2026-12-01 | 同上 | 一手 |
| 30 | 「I'm so tired of downloading app that say free just to find out later I have to pay to continue. Just say up front if there will be a cost please.」 | Day One 5★ | 2026-12-06 | 同上 | 一手 |
| 31 | 「I am a lifetime member and have used calm for over a decade… To use ai art is such a slap in the face of what you are trying to do… What else is ai generated? So I can avoid it.」 | Calm 1★ | 2026-12-20 | 同上 | 一手 |
| 32 | 「I love that it doesn't have a set "end" time by default per sound… I use the sleep one the most.」 | Endel 5★ | 2026-12-13 | 同上 | 一手 |
| 33 | 「You have to answer a ton of personal questions before you can do anything… they are constantly pushing you to subscribe. This is the opposite of useful for focus」 | Endel 1★ | 2026-12-12 | 同上 | 一手 |
| 34 | 「$12 for this? I just want an app that will take a book I already have and send excerpts as notifications. That's it… It's all or nothing.」 | Readwise Reader 1★ | 2026-11-12 | 同上 | 一手 |
| 35 | 「impeccable interface. so easy to use, yet so many awesome features… this is the only app I've found worth paying a yearly subscription for」 | Readwise Reader 5★ | 2026-06-30 | 同上 | 一手 |
| 36 | 「I just want a simple, cozy place to enjoy the books… Ads in a supposedly cozy place is unacceptable.」 | Apple Books（MPU Talk） | 2026-04-02 | <https://talk.macpowerusers.com/t/apple-books-is-great-if-you-source-your-own-epubs/44946> | 社区（已回源） |
| 37 | 「一边读一边看别人的评注，很显然这时候他人的评注也成了作品的一部分，可我认为这部分对我来说没什么价值，甚至有损原作。跟看影视剧开弹幕一样」（311 赞） | 微信读书（豆瓣小组） | 2026-02-09 | <https://www.douban.com/group/topic/475641461/> | 搜索摘录，**未回源** |
| 38 | 「受不了有些在微信读书评论区发一大堆 AI 科普的…连格式都不改一堆乱码和双引号直接扔出来…真实人类那些愚蠢登味发言都顺眼些了」 | 微信读书（微博） | 2026-09-09 | <https://www.sina.cn/news/detail/5341321066714651.html> | 搜索摘录，**未回源** |
| 39 | 「现在的微信读书，划线区密密麻麻全是狗屁不通的字」 | 微信读书（小红书转引） | 2026-09-27 | <https://post.smzdm.com/p/a03xwvrw/> | 媒体转述（已回源文章，未回源原帖） |
| 40 | 「自带的 Apple Books 虽好，但它像一个庞大的内容商店。而像 calibre 这样的软件，用它来看电子书，我真的一点欲望也没有。」 | Silverlinger（少数派） | 2026-10-21 | <https://sspai.com/post/116838> | 开发者自述（已回源） |
| 41 | 「You couldn't pay me to listen to AI voices on end… part of the joy of a good audiobook is the humanity of the reader.」 | Audible / ElevenReader（HN） | 2026-11-28 | <https://news.ycombinator.com/item?id=50680204> | 社区（已回源） |
| 42 | 「Both come with a Trial but don't tell you the price until you register.」 | ElevenReader / Speechify（HN） | 2026-11-28 | 同上 | 社区（已回源） |

### 6. 跨品类的一手量化基线（可作微光自查的外部参照）

**结论**：AppTrendKit（2026-10-26）分析 2026-10-19→10-26 期间 773 个美区畅销 iPhone App 的 **120,472 条**最近评论，把 1–3★ 归入主题：**付费墙与订阅推送 14%（308 个 App 的第一抱怨）> 广告 11% > Bug 10% > 计费/退款/取消 7% > 崩溃 5% > 太贵 5% > 缺功能 5% > 客服 4%**；**Books 类目（18 个 App）：广告 23% > 付费墙 17% > 太贵 17%**。同文提醒：写评论的人 69% 是 1–3★，而这些 App 的中位评分是 4.7。
**来源**：<https://www.apptrendkit.com/blog/what-app-store-users-complain-about>
**证据类型**：第三方对一手评论的统计（口径自述，未独立核验）｜**置信度**：中（方法透明但样本与分类由该站定义）

---

## 可直接落地的规格

### S1. 墨色浓度三档 + 段距（书页，最高优先）

| 档位 | 目标 Ink/Paper CR | 实现 | 说明 |
|---|---:|---|---|
| 浓（默认，保持现状） | 12.5–14.1:1 | 现行 DESIGN §2.1 令牌 | 不动 |
| 中 | 10.0–11.5:1 | 正文 `color` 用 `color-mix(in oklab, var(--ink) 88%, var(--paper))` | 仍远高于 AAA 7:1 |
| 淡 | 8.0–9.5:1 | `color-mix(in oklab, var(--ink) 74%, var(--paper))` | **下限硬约束 ≥ 7.5:1**，由 `scripts/check-contrast.mjs` 复算 |

- 段距：把正文段间距从当前值上调一档（**待核对 DESIGN §2.4 的现行体例值**），并允许「紧凑 / 标准 / 疏朗」三档；用户原话依据见证据表 #17。
- 入口：书页 → 排版抽屉（既有）内，与字号 / 行高同级；**不新增首屏项**（DESIGN §1.2 书页仍为 4，听书期间 5）。
- 验收：三档在九套空间下都过 `check-contrast.mjs`；墨色档位写入阅读空间偏好，随书库同步（不进导出图）。
- **需修订规格**：DESIGN §2.1 的 Ink/Paper CR 列应从「单值」改为「浓档基线 + 允许下限」；§2.4 增补段距三档。

### S2. 付费与试用的「告知契约」（若微光引入付费）

| 项 | 规格 | 依据 |
|---|---|---|
| 试用 | 不做「自动续订型试用」；若做，试用页必须同屏显示**试用结束后的价格、周期、下次扣费日** | 抱怨 #1、#15；HN「don't tell you the price until you register」 |
| 提醒 | 试用结束前 **72 小时**与**当天上午**各一次系统通知（阅读中不触发，遵守零打扰） | 潮汐 13/43 条「没有任何短信或者信息提示」 |
| 取消 | 应用内一键跳系统订阅页；取消后应用内显示状态位「已取消 · 权益至 YYYY-MM-DD」 | 抱怨 #1、#12；flomo 同步状态位同构 |
| 退款 | 应用内提交入口 + 承诺响应时限（写明「几个工作日」） | Calm「several days to respond」、潮汐消费保 |
| 权益变更 | 任何「以前免费现在收费」的功能变更，必须在更新说明首行写明 | 微信读书「以前的版本还可以」、潮汐「先斩后奏」 |

### S3. 「不打扰清单」对外承诺（产品页 + 设置 → 关于）

固定 7 条，逐条可验证：**无开屏广告、无信息流、无弹窗催付费、无推送（默认全关）、无排行榜与连续天数、无虚构热度与完读编号、无 AI 生成的书评 / 插画 / 封面**。每条后面给一个「怎么看」的验证入口（例如「设置 → 诊断 → 本次会话外发了什么」）。依据：证据表 #1/#2/#3/#10/#13/#28/#31/#36。

### S4. 听书位置与进度（付费用户第一抱怨）

- 持久化：`tts_position = (book_id, chapter_href, paragraph_index, char_offset, cfi)` 与 `reading_position` 分开存；**每段开播前落盘**，不只在退出时落盘。
- 「正在读」条（DESIGN §1.2 v2.5 已存在）必须显示 **章节名 + 第 N 段 / 本章 x%**，并在任何中断（关闭、崩溃、切书）后重开即回到同一段。
- 验收：播 3 段 → 强杀进程 → 重开 → 继续第 3 段，且 `locate(cfi)` 指向同一段。
- 约束：只允许新增可选字段，登记 DESIGN §7.1。

### S5. 首启与可发现性

- 首启 **零问卷**：不问睡眠质量、不问阅读偏好、不问情绪（Endel / 潮汐反例）；需要偏好时放进「阅读空间」后续可选项。
- 任何「定时 / 睡眠 / 导出 / 同步」类功能，入口必须在**它所属的控件上直接可见**，不得藏进小图标或二级菜单（证据表 #18、抱怨 #14、#18）。
- 试用 / 付费 / 价格信息在**下载后第一屏内可查**（Day One 5★ 的直接诉求）。

### S6. 插图与原书字体（书页质感）

- 有色纸面上的插图：给 `img` 加 `1px` 12% 墨色描边 + 与正文一致的 6px 圆角；白底插图可选「纸色衬底」模式（把纯白底映射到当前 paper 色，仅背景、不改内容）。依据：Readest Google Play 评论（搜索摘录）。
- 「保留原书特殊字体」开关：换正文字体时只作用于普通段落，引文 / 诗词 / 题记保留原字体（Silverlinger 做法）。**注意与 DESIGN §2.3 的禁用字体清单并存**：禁用清单管的是「用户自选字体与 UI 字体」，原书内嵌字体按原样渲染。

### S7. 民间用法的产品化（不新增常驻控件）

| 民间用法 | 微光落点 | 约束 |
|---|---|---|
| 读书时的背景声 | 书房氛围胶囊已有六轨声景；把「读书时听」写成声景预设名（例如「夜读」），不改结构 | 不新增首屏项 |
| 每晚伴眠 / 深夜电台 | 电台睡眠定时结束前 2–5 分钟渐弱（已有）；**结束态停在静态封面，不自动续播** | 静止态 0 FPS |
| 做家务时听书 | 听书「正在读」条 + 熄屏续播（已有）；补一条「熄屏后继续朗读」的显式说明 | 不新增第二处进度 |
| 每年同一天回看 | 手账「往年今日」只在用户主动打开时出现，不推送 | 不做推送、不做计数 |
| 本地自己造有声书 | 本地 TTS 路线保持；把 `am_michael`（HN 用户自述最爱）列入英文候选音色并做中文对等评测 | **中文音色质量待核实** |

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **墨色浓度三档 + 段距三档** | 把「看得清」变成「看得久」，并给高对比度一个可退的档位 | `web/src/reader.css`（正文色与段距）+ 排版抽屉（原生） | 小 | 中：九套空间 × 三档 = 27 次对比度复算；`check-contrast.mjs` 需支持档位 | **是**：§2.1 的 Ink/Paper CR 改为「基线 + 下限」，§2.4 增补段距 | 中高（一手 4★ 长评 + WCAG AAA 7:1 仍达标 + Readest 排版好评） |
| 2 | **付费告知契约 + 不打扰清单** | 把用户最恨的「悄悄扣费」与最爱的「没广告」写进可见承诺 | 设置 → 关于 / 订阅页（原生）+ 产品文案 | 小 | 低（微光目前无付费；但承诺一旦写下就不能违反） | **否**（§2.3 已禁大部分；仅需新增「订阅状态位」条目） | 高（跨 6 个产品复现，潮汐 13/43） |
| 3 | **听书位置不丢** | 付费用户的第一抱怨是「lost reading positions」 | `crates/core` 听书状态 + 「正在读」条（已存在） | 中 | 中：桥接只允许新增可选字段；崩溃恢复需实测 | **是**：§7.1 登记可选字段；§1.2 听书条补「显示章节 + 段号」 | 中高（Kenning 评测已回源 + 微信读书进度抱怨） |
| 4 | **首启零问卷 + 价格/权益前置** | 删掉一切「先回答一堆问题」和「注册后才看到价格」 | 首启（`crates/desktop/src/app/modals.rs` 已有 `first-run-privacy-note`）+ 未来付费页 | 小 | 低 | **否**（§1.2 v2.5 已是「首启零遮罩」；本条只补「零问卷」与价格前置的验收点） | 高（Endel / 潮汐 / Day One / HN） |
| 5 | **「打开即读」可选路径 + 插图白底处理** | 桌面用户要的是「像预览一样双击即开」，不是又一个书库 | 导入入口旁新增「打开单个文件（不加入书房）」+ `reader.css` 插图描边 | 中 | **高**：与 DESIGN §3.1 书房模型（导入书库）冲突，可能引出两套状态模型 | **是**：§3.1 需新增「临时打开、不入库」的例外，并明确它不计入书房首屏预算 | 中（少数派开发者自述 + Readest 评论为搜索摘录） |

---

## 与现有实现的差距（对照 DESIGN.md v2.4 + v2.5 就地修订）

| # | 本轮用户事实 | 微光现状 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | 用户要「把字体饱和度调低」的选项（证据表 #17） | DESIGN §2.1 九套空间 Ink/Paper CR 为 **12.57–14.05:1**（`DESIGN.md` §2.1 表格，约 L74–L88），只有单值 | **无任何「降低墨色」的档位**；对比度策略与用户舒适诉求相反 | S1（需修订 §2.1 / §2.4） |
| 2 | 抱怨 #14 / #18：定时、导出、同步等入口难找 | DESIGN §1.2 已有 `Ctrl+K` 命令面板与氛围胶囊；但「睡眠定时」在电台内的位置未见规格 | 可发现性无验收项 | S5 |
| 3 | 抱怨 #7：听书位置丢失 | DESIGN §1.2 v2.5 已有「正在读」条（可关闭 / 停止 / `Esc` 即退，睡眠余量是其子项） | **条上未规定显示章节 + 段号**；位置持久化时机未规定 | S4（需修订 §1.2 与 §7.1） |
| 4 | 抱怨 #5：功能膨胀导致老用户出走 | DESIGN §2.3 与 `docs/UI_TRIAGE_CONTRACT.md` 已有反 slop 清单；首屏预算 §1.2 硬上限 | **已领先**；缺的是「新增功能必须可关闭」的验收原则 | 在 §2.3 增一条：「任何新增常驻或二级控件必须可关闭且默认状态可回退」 |
| 5 | 抱怨 #6 / 证据 #31：AI 资产引发 10 年老用户 1★ | 微光着色器自研、声景程序化、无 AI 生成视觉资产（DESIGN §1、§6.2、AGENTS.md §3） | **已领先**；但对外文案没有把「无 AI 生成资产」写成承诺 | S3 第 7 条 |
| 6 | 证据 #36 / #40：桌面用户要「轻快、双击即开」 | 书房模型为导入书库 + SQLite 索引（DESIGN §3.1、§1.1 组件树） | 无「打开单个文件不入库」路径 | Top 5 第 5 条（需修订 §3.1） |
| 7 | 抱怨 #8：同步状态不透明 | 第三轮 R20 已指出「已同步」应是可点开的状态位（round3 README §1.7） | **已知缺口，本轮有用户原话佐证** | 沿用 R20 规格 |
| 8 | 证据 #37：多数人不想看别人的划线 | 微光无社交层，天然满足 | 无差距；**未来任何共读 / 回响分享必须默认私密** | 写进 §2.3 的「不做」清单 |
| 9 | 抱怨 #1：扣费告知 | 微光当前无付费 | 若引入付费，S2 是发布前置条件 | S2 |
| 10 | 证据 #19 / 民间用法：做家务听书 | 已有听书与熄屏续播路径 | 缺「熄屏后继续朗读」的显式说明 | S7 |

---

## 矛盾与缺口

**矛盾（记录，不调和）**

1. **「没广告」是最高频好评，而「付费墙」是最高频差评。** 微信读书、潮汐、小宇宙、Day One 的好评都在夸无广告；同一批产品的差评在骂订阅。用户要的是「干净且免费」，商业模式只能二选一。微光的本地优先 + 买断是第三条路，但**没有公开数据能证明它留存更好**（R02 已记录同一缺口）。
2. **微信读书评论区同时是「最好的部分」和「最坏的部分」。** 「有时书友的评论比书更精彩，读书不再是一个人的独舞」vs 豆瓣 311 赞「他人的评注…有损原作」+ AI 长文 + 剧透 + 作者私信求改评。**同一功能两极，不可调和**；微光选「默认无他人痕迹」。
3. **高对比度 ≠ 舒适。** DESIGN §2.1 的 12.6–14:1 与用户「太黑太密眼冒金星」直接冲突；WCAG AAA 只要求 7:1。**不是「谁错了」，是「缺一个档位」。**
4. **「功能多」是好评也是差评。** Readwise 5★「so many awesome features」vs Day One 1★「Option bloat creates clutter and confusion」（8 年用户出走）vs 微信读书 5★「希望可以在此基础上，更多的进行功能升级」vs 潮汐 1★「还我简洁界面」。**决定因素不是功能数量，是「能不能关掉 / 能不能不看见」。**
5. **AI 朗读两极。** HN：「the Eleven Reader app… has fully replaced it for me」vs「You couldn't pay me to listen to AI voices on end… the humanity of the reader」；微信读书用户同时要「更接近真人的声音」并骂 AI 书评。**朗读可以要，生成文字不可以要。**
6. **本地优先阵营内部也有分歧。** Silverlinger 主张「书留在原处、不导入、不建私有书库」；微光是「导入 + SQLite + FTS5」。两者都能自洽，**但用户只会选一个**。
7. **潮汐 43 条里 1★ 占 19 条（≈44%），而官方评分是 4.845 / 15.3 万条。** 这不是矛盾，是**写评论的人自选择偏差**（AppTrendKit 实测 69% 写评论者是 1–3★）。**任何用评论占比推断满意度的做法都是错的。**

**缺口（本轮未能核实）**

- 豆瓣小组原帖（311 赞那条）被反爬拦截，**仅有搜索摘录**；引用前必须复核。
- Reddit（r/books / r/ereader）JSON 接口返回 HTML，**本轮零 Reddit 一手证据**；英文社区只有 HN 与 MPU Talk。
- V2EX、知乎、小红书、微博、B 站、即刻、豆瓣小组（除上条）**全部未回源**；smzdm 文章已回源但它引用的原帖未回源。
- Trustpilot（Storytel / ElevenLabs / Speechify）403；appslupa「Speechify 27% 提及计费」、citatio.ai「Storytel 3.7/5」**未独立核验**。
- **未取一手评论的产品**：Apple Books、Kindle、KOReader、Readest（仅 Google Play 搜索摘录）、掌阅、多看、蜗牛读书、句读、纸条、Storytel 中文区、Audible、Headspace、Speechify、ElevenReader 本体。
- 样本只取「最近一页」且部分只读前若干条；**没有总体频率、没有时间序列、没有版本对比**。抱怨 #1 的高占比可能与 2026-10→12 的某次计费变更有关，**未核实**。
- 「愿意付费的 10 个点」全部来自**已经付费或已留下评论的人**；**没有价格敏感度数据，也没有转化数据**。
- 中文 TTS 音色与 `am_michael` 的对等性、8GB 机器上 Kokoro 的实际中文 RTF：**待核实**（R05 已有树莓派数字）。
- 微信读书是否提供「关闭他人划线 / 评论」的开关：**待核实**（若没有，则 #37 的用户诉求无处安放）。
- 潮汐 198 元年费与「月付 18 元」的默认选项问题（用户建议把月付设为默认）：**只有评论与官方 FAQ，未核实产品是否已改**。

---

## 来源清单

**保留（一手 / 已回源）**
- Apple 官方客户评论 RSS（cn）：微信读书 <https://itunes.apple.com/cn/rss/customerreviews/page=1/id=952059546/sortby=mostrecent/json>、page=2 同路径；潮汐 <https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1077776989/sortby=mostrecent/json>；小宇宙 <https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1488894313/sortby=mostrecent/json>；flomo <https://itunes.apple.com/cn/rss/customerreviews/page=1/id=1552314395/sortby=mostrecent/json>
- Apple 官方客户评论 RSS（us）：Day One <https://itunes.apple.com/us/rss/customerreviews/page=1/id=1044867788/sortby=mostrecent/json>；Calm <https://itunes.apple.com/us/rss/customerreviews/page=1/id=571800810/sortby=mostrecent/json>；Endel <https://itunes.apple.com/us/rss/customerreviews/page=1/id=1346247457/sortby=mostrecent/json>；Readwise Reader <https://itunes.apple.com/us/rss/customerreviews/page=1/id=1567599761/sortby=mostrecent/json>
- iTunes Lookup（官方评分与评分数）：<https://itunes.apple.com/lookup?id=952059546&country=cn>、<https://itunes.apple.com/lookup?id=1077776989&country=cn>
- 什么值得买（2026-10-23）<https://post.smzdm.com/p/a03xwvrw/> — 作者私信求改中评、划线区 AI 长文、「神作」标签（文章已回源，所引小红书原帖未回源）
- 少数派（2026-10-21）<https://sspai.com/post/116838> — 桌面阅读器「像预览一样轻快」的完整论证、脚注一步返回、保留原书字体、刻意不做的事
- MPU Talk（2026-04-02）<https://talk.macpowerusers.com/t/apple-books-is-great-if-you-source-your-own-epubs/44946> — 「simple, cozy place」「Ads in a supposedly cozy place is unacceptable」、关闭书店的开关位置
- Hacker News（2026-11-28/29）<https://news.ycombinator.com/item?id=50680204> — ElevenReader 替代 Audible、AI 朗读反对票、试用不显示价格、本地 Kokoro + `am_michael`
- Kenning 评测 <https://kenning.news/tools/elevenlabs/> — ElevenReader v4（2026-10）、付费用户抱怨「lost reading positions」、Trustpilot 3.1/1,180、默认用用户数据训练
- AppTrendKit（2026-10-26）<https://www.apptrendkit.com/blog/what-app-store-users-complain-about> — 773 App / 120,472 条评论的主题占比与 Books 类目排名、69% 写评论者为 1–3★ 的偏差说明
- 消费保（2026-08-13）<https://www.xfb365.com/tousu/102107626> — 潮汐会员退款被拒的投诉记录
- 潮汐官方 FAQ <https://tide.fm/pages/android/tideplus-faq/zh-hans.html> — 自动续订与取消路径的官方口径（对照用户抱怨）

**降权 / 未回源（仅作线索，标注「搜索摘录」）**
- 豆瓣小组「大家用微信读书的时候会看划线吗」<https://www.douban.com/group/topic/475641461/>（反爬，仅摘录）
- 微博「吐槽微信读书评论区 AI 科普格式问题」<https://www.sina.cn/news/detail/5341321066714651.html>、<https://www.sina.cn/news/detail/5314596384540395.html>
- V2EX「微信读书现在打拳也太严重了吧」<https://www.v2ex.com/t/1164166?p=2>；LINUX DO 小说管理器讨论 <https://linux.do/t/topic/2595192?page=4>
- chatpicture「微信读书和它的 AI 书评难题」<https://www.chatpicture.com/zh/blog/...>；observai.cn「AI 书评上线两个月」
- Google Play：Readest <https://play.google.com/store/apps/details?hl=zh&id=com.bilingify.readest>；潮汐 <https://play.google.com/store/apps/details?hl=zh&id=io.moreless.tide>
- 小宇宙节目页（助眠电台 / 挂睡 FM / 22:30 深夜电波）— 仅节目简介与评论摘录
- 华人论坛 huaren.us「说说你的阅读习惯」<https://huaren.us/showtopic.html?page=2&topicid=3106576>
- 第三方聚合：appslupa（Speechify）、citatio.ai（Storytel）、appeye（Apple Books）、apptracker、qiaomu（微信读书 160 条缓存）、trustmebro.reviews（Readest / ElevenReader 的 Reddit 摘要，**明确标注为 AI 摘要、非引用**）
- NeatReader「用了 3 个月」体验文 <https://www.neat-reader.cn/articles/neatreader-san-ge-yue-shiyong-tiyan> — **软文**，只借其措辞，不借其结论
- 搜狐「从潮汐看睡眠健康服务」<https://www.sohu.com/a/1079531901_122906970> — 媒体分析，价格区间与结论未核

---

## 微光可直接抄的 8 个口碑点

1. **「没广告」是用户唯一会主动写进好评的界面优点。** 抄法：把「无开屏广告 / 无信息流 / 无弹窗 / 无推送」写进产品页首屏与设置 → 关于，并各给一个验证入口。（证据表 #10/#13/#28/#36）
2. **「请保持简单！保持精致！」——用户把「简单」和「精致」并列。** 抄法：任何新增控件必须可关闭、默认不出现；功能变更要在更新说明首行写明。（#1、抱怨 #5）
3. **「书本感」= 左右翻页 + 方框，不是一切皆圆。** 用户明确反感「上下翻动和刷短视频的设计很像」，并怀念「之前方框的样子」。微光的 6–8px 圆角与「书页/纸签」隐喻站在对的一侧，**不要为了「现代感」加大圆角或改成竖向滑动**。（#4）
4. **「极简风格，可用性高」是老用户对旧版的评价。** 抄法：把「可用性」写进设计验收——每个控件在键盘、窄窗、英文下都可达。（#4、抱怨 #18）
5. **「每晚伴眠，如同老朋友般」是 8 年留存的语言。** 抄法：电台与声景的文案只写「陪伴 / 放慢 / 回到这一页」，不写疗效；睡眠定时结束停在静态封面。（#8、R11 结论）
6. **「我只是读书学习时使用，可以让我更静心，更专心」。** 抄法：把声景预设按**阅读场景**命名（夜读 / 午后 / 通勤），而不是按天气或情绪。（#9）
7. **「impeccable interface. so easy to use, yet so many awesome features」+「they extended my free trial by three more months… I did not feel like a random user」。** 抄法：付费产品的口碑来自**被当人对待**——试用弹性、客服响应、取消容易。（#35、抱怨 #1/#12）
8. **「我只想把字体调淡一点」「段与段之间隔开一点」。** 抄法：墨色三档 + 段距三档，这是本轮唯一**用户主动请求、且与现行规格冲突**的阅读体验项。（#17、S1）
