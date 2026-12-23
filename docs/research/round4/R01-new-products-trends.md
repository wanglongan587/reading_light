# R01 · 2026 下半年—2027 初：阅读 / 平静 / 听书 / 手账类产品的新发布与新趋势（第四轮增量）

> 轮次：Round 4｜专题：竞品与趋势增量｜撰写：researcher subagent
> 口径：**只写 2026-06 之后的新事实、更细的数字、没被覆盖的角度**。不重复 `round2/R02`（Readwise Books 发布、微信读书 AI 差评、Readest 0.12.16/20/26、Lector 广告数据）与 `round3/R01`（Readest/foliate 视觉数值）。
> 检索时间：2026-12 下旬（证据链最新日期为 2026-12-23）。证据类型：**[官方文档]** 厂商支持页/官网/发布说明；**[一手源码]** 仓库发布页；**[评测]** 第三方测量；**[社区反馈]** 用户/媒体；**[推断]** 本报告推理。置信度：高/中/低。
> **检索限制（必须先读）**：本轮 `web_search` 多次被 Exa 限流（HTTP 429，8 次以上失败），Tavily/Parallel 无 key；`kobo.com/news`、`weread` 部分页、DuckDuckGo HTML 均被拦（403 / 人机验证）。因此**关键结论一律用 `fetch_content` 直取官方页面核对**（Readwise changelog / pricing、Amazon aboutamazon、Apple 支持、Storytel 投资者页、Portal 官方博客、Linear 设计博客、iA Writer 版本史、Obsidian changelog、Day One 发布说明、BookFusion 博客、Kobo 更新服务器 API、潮汐与微信读书 App Store 页）。未取到一手源的产品一律写「未核实」，不补全。

---

## 摘要（5 条可执行）

1. **2026 下半年最确定的一条趋势是「指标可关、速度不外泄」**：Readwise 在 2026-11 给 Books 加了「Advanced reading metrics」三个独立开关（周快照 / 字数 / 每分钟词数，默认全开、可逐项关），并在 2026-12-18 把「关闭阅读速度」修成对关注者也隐藏。微光的阅读记录与旅程页应照抄这套语义：**每个指标单独可关，关掉后任何分享、导出、PNG 都不含该项，速度默认不外泄**。
2. **「不剧透的短回顾」已被规模验证**：Storytel 2026 Q3 财报口径——Recaps（读到哪回顾到哪的 AI 前情）已进 10 个市场、**每月 40 万+ 用户使用**；Genie 伴读累计 80 万+ 对话。微光的「久别重逢」方向正确，缺的是**每条回顾句都能回到原句**与「范围硬截到当前 CFI」的可核验呈现。
3. **桌面阅读器正在打「免账号 + 多窗口 + 本地词典」**：BookFusion 2026-11-16 上线原生 Windows 版，2026-12-22 补齐标签页 / 多窗口 / 离线与自建 StarDict 词典 / 图片与区域划线，并明确写「不注册账号即可用全部本地阅读功能」。微光在「无账号」上已领先，**差距是缺一个「你的数据去了哪里」的静态清单页**。
4. **平静类产品的定价在 2026 年两极分化**：Portal 把月费 $12.99→$5.99、年费 $69.99→$29.99、终身 $299.99→$99.99 并按国家购买力调价；Endel 9 月把折扣回撤、11 月上试用墙、10 月又回滚；Calm 2 月涨价（美国年费 $79.99）。**微光若要定价，锚点应取「长尾买断」而非「头部订阅」**。
5. **界面层的共识从「加功能」转向「降噪」**：Linear 2026-03 的刷新把原则写成「不争夺你还没挣到的注意力」「结构应被感受而非被看见」（侧栏调暗、图标减少、分隔线减少、暖灰替代冷蓝）；Apple Books iOS 27.2 把书签从菜单里**拿出来**放到右上角，而不是加新入口。微光应跟「减法」，**明确拒绝卷曲翻页、连续天数、AI 代写、社交信息流、试用付费墙**五类。

---

## 关键发现

### A. 阅读器与阅读平台

1. **Readwise Reader / Books（2026-11-20 → 2026-12-18，四周内的一手更新）**
   - 结论（逐条来自官方 changelog）：**Page Curl**（横向分页 + 外观面板开关，iPhone/iPad）；**Quote Cards**（21 套模板，可复制文字 / 存图 / 分享 / 加入阅读会话，12-11 又加 16:9 横版）；**Log Past Sessions**（补记最多回溯 5 天，填时长与一句备注；有声书按播放器显示的进度换算）；**Advanced reading metrics**（周快照 / 字数 / WPM 三个开关，默认全开）；**Pages left in chapter**、**Paragraph Spacing**（1/4 行—1 行）、新字体 Libron / Alegreya / Atkinson Hyperlegible Next；**Footnote Previews**（原位弹出 + 「Go to footnote content」）；**Justified Text on Web**（`Shift+J`）+「More style options」（原始 EPUB 样式、LTR/RTL）；**Blend Images (Experimental)**（把图片白底融进纸色，服务暗色 / 棕褐主题）；**Image Gallery**（书内图片连续翻看、捏合缩放、BOOX 翻页键）；**Annual Reading Stats**（年度回顾：封面画廊或日历、评分、可设阅读目标、封面尺寸 Small–Huge、可看任意年份或 All time）；**More Accessible Reading Dates**（Started on / Finished on，点日期进 Timeline，可记重读）；**Books for Everyone**（12-18 取消邀请制）；**Books Plus**（12-11 上线，含在 Full Readwise 内）；**CarPlay**、Audible 睡眠定时、阅读速度隐私修复、账号删除拆成「只删 Books / 删整个 Readwise」。
   - 来源：<https://docs.readwise.io/changelog>（2026-12-04 / 12-11 / 12-18）、<https://wiseup.readwise.io/wiseup-vol-96/>（2026-12-03，含 11-20→11-27 全量）、<https://readwise.io/pricing>
   - 证据类型：官方文档｜置信度：高
   - 定价（2026-12 核对）：Full Readwise $9.99/月（年付）、Reader only $7.99、Highlights only $7.99、**Highlights Lite $5.59（新增档）**、**Books Plus $3.75/月（年付，约 $45/年）**；Reader / Highlights 30 天试用；Books 本体免费。

2. **Apple Books：iOS 27.2 的改法是「把高频动作从菜单里拿出来」**
   - 结论：iOS 27.2（beta 3 于 2026-10-06，10 月下旬推送）阅读页变化——**新增阅读进度条**；右下角菜单换成三点图标 + 标准 Liquid Glass 菜单；**书签从该菜单移出，成为右上角独立按钮**；关闭 `X` 移到左上；`Back` 移到左下并放大。
   - 来源：<https://9to5mac.com/2026/10/06/ios-27-2-gives-apple-books-new-design-updates-as-iphone-duo-nears/>
   - 证据类型：媒体（基于 beta 观察，作者为长期使用者）｜置信度：中
   - 补充：iOS 27 层面「扩展 AI 辅助有声书朗读、更会教练的阅读目标、Siri AI 深度集成」为媒体口径（<https://goodereader.com/blog/e-book-news/apple-books-gets-a-few-new-features-in-ios-27>，2026-06-10）；Apple 官方数字朗读页仍写明资格限制：**仅英文、必须可重排、非公版、须已在 Apple Books 在售**（<https://itunespartner.apple.com/books/support/46-digital-narration>）｜[官方文档] 高（资格条款）/ 中（iOS 27 扩展范围）。

3. **Kindle：硬件全线重做 + Scribe 软件大更新（均为 Amazon 官方）**
   - 结论（2026-10-01 发布）：6 英寸 Kindle $149.99（16GB、最多 6 周续航、开书快 30%）、铝背版 $189.99（32GB）；Paperwhite $199.99 / Signature $249.99；Colorsoft $289.99 / Signature $319.99；Kids 版 $179.99 起。配件：**Kindle Click 蓝牙翻页遥控 $34.99**、Page-Turn Cover $79.99、Charging Dock $59.99。官方口径：「2025 年阅读超过 **7200 亿页**」「全球连续三年双位数增长」「无干扰阅读没有放缓，反而在加速」。
   - 结论（2026-12-02，Scribe 5.20.3）：左侧导航栏（Home / Library / Workspace / Store / Search / 云盘）、Task Switcher（上滑长按看缩略图网格）、手势退出、**auto-refine 手写规整**（四种字体，仅美国）、**语音搜索**（美国 / 英国，可对笔记提 AI 问题）、PDF 捏合缩放留白 + 标注自动拉直 + 便签；**语音听写 2027 年初**。
   - 来源：<https://www.aboutamazon.com/news/devices/new-kindle-lineup-2026>、<https://www.aboutamazon.com/news/devices/kindle-scribe-update-new-features>
   - 证据类型：官方文档｜置信度：高

4. **Kobo：2026 下半年只有一次固件更新，内容是「商店支付修复 + StoryGraph 打通」**
   - 结论：固件 4.46.23852（Libra Colour / Clara BW / Clara Colour，2026-10）与 4.38.23852（旧机型）更新说明仅两条：① 设备上直接买书的支付校验问题修复 + 安全更新；② **The StoryGraph 打通**（「Connect your Kobo account to sync your reading activity directly to StoryGraph」）。2026 下半年**未见新硬件**（Libra Colour 仍是 2024-04 机型，12 月促销 $229.99）。
   - 来源：<https://api.kobobooks.com/1.0/ReleaseNotes/190>、<https://www.ereadersforum.com/blog/e-reader-firmware-tracker/>（2026-12-23 核对）
   - 证据类型：官方更新服务器 / 聚合核对｜置信度：高（更新说明）/ 中（无新硬件为「未检索到」而非官方否认）

5. **Readest：截至本轮仍停在 v0.12.26（2026-11-26），无更新**
   - 结论：`releases.atom` 的 `<updated>` 为 2026-11-26T18:29:53Z，最新条目仍是 v0.12.26。round2 对 0.12.16 / 0.12.20 / 0.12.26 的记录**仍然是最新的**，本轮无增量。
   - 来源：<https://github.com/readest/readest/releases.atom>
   - 证据类型：一手源码/发布说明｜置信度：高

6. **BookFusion：桌面端从「有」到「像桌面软件」，并把「免账号」写成承诺**
   - 结论：2026-11-16 上线原生 Windows 版；2026-12-22 大更新——**标签页 + 多窗口**（拖出标签 / 右键 Move to New Window，重开应用恢复全部标签与窗口）、**TTS 跨标签续播**（扬声器图标指示正在播的书）、**内置 / 可离线 / 自建 StarDict 词典**（本地存储、每本词典独立标签、记住上次用的词典）、**图片查看器**、**EPUB 图片划线 + 漫画区域划线**、**Curl 卷页动画**、Auto-hide Controls、**竖排（中日文）**、MathML / LaTeX、PDF / 漫画的阅读预设、列表视图与快速筛选。结尾明确：「不创建 BookFusion 账号也能读自己的书，**全部本地阅读功能免费解锁**」。
   - 结论（移动端）：iOS 1.44.1（2026-10-17）行内划线 / 目录 / 搜索并排面板 + **无需账号即可加无限本书**；iOS 1.43.7（2026-09-23）可重排 EPUB 的设备页码 + 音频睡眠模式；Android 2.25.1（2026-12-08）Smart Queries / Smart Shelves / 随机排序。
   - 来源：<https://www.blog.bookfusion.com/bookfusion-for-windows-tabs-multi-window-reading-dictionaries-image-highlights-more/>、<https://www.blog.bookfusion.com/introducing-bookfusion-for-windows-a-native-reading-experience-built-from-the-ground-up/>、<https://www.blog.bookfusion.com/bookfusion-for-ios-1-44-1-inline-highlights-toc-search-more-customization-no-sign-up-required/>
   - 证据类型：官方博客｜置信度：高

7. **阅读记录类 App 的 2026 年价格与功能横评（价格核对日 2026-11-15）**
   - 结论：Bookends 免费 + $3.99/月 / $29.99/年 / **$49.99 终身**（仅 iPhone，内置 EPUB 阅读器自动计时）；The StoryGraph Plus $4.99/月 或 $49.99/年；Hardcover $4.99/月；**Fable 免费含广告、Plus $5.99/月 或 $49.99/年**（2025 年并入 Scribd/Everand，Plus 已含在 Everand 订阅内；免费版有每日连胜小组件；阅读器只能开 Fable 商店的书）；Bookmory $3.49/月 或 $30.99/年；Literal 免费无广告，**2026-08 重新上线**（Goodreads 导入 + 免费公版书），但 **2026-05 起把 Clubs 逐步下线**；Goodreads 2026 年补上 DNF 书架、半星 / 四分之一星评分与深色模式；Basmo 2026-10 重做并把 AI 放进 Premium。
   - 来源：<https://bookends.app/blog/best-book-tracking-apps/>（自述「我们做 Bookends」，竞品横向对比，价格与功能逐项对照商店页）、<https://literal.club/changelog>、<https://literal.club/changelog/clubs-are-being-reworked>
   - 证据类型：评测（竞品自述，需打折）+ 官方 changelog｜置信度：中（横评）/ 高（Literal 官方）

### B. 平静 / 助眠 / 声音

8. **Portal v4（2026-09-14）：把「时间感」做进界面，并把价格砍到三分之一**
   - 结论：核心是 **Circadian Flow**——按当地时刻同步，播放与外界光线节律一致的场景（从日出到入夜）；**Environment Control** 把画面、声音、智能灯光收进同一处，并可在**动态画面与静态画面之间切换**；100+ 场景、Playable Collections（串成连续旅程）、新的计时器与闹钟、锁屏 / 桌面 / 控制中心小组件、**离线播放**。商业上同步推出 **7 天 Guest Pass：无需支付信息、无自动订阅、无需取消**，试用后回到免费的 Open Access；另设 Community Fund。
   - 定价（同日公告）：月 $12.99→**$5.99**、年 $69.99→**$29.99**、终身 $299.99→**$99.99**，并按各国购买力重新定价。
   - 来源：<https://portal.app/campfire/portal-v4>、<https://portal.app/campfire/pricing-realigned>
   - 证据类型：官方博客｜置信度：高

9. **潮汐 Tide：iOS 5.16.0 上线「节律曲线」，并全面适配 iOS 27**
   - 结论：5.16.0（2026-12 中下旬）更新说明为「节律曲线上线——基于你的睡眠、运动、压力等个人数据，呈现你在一天中的清醒与困倦相对趋势，为全天作息节律作参考，Apple Watch 可同步使用」；商店描述写明适配 iOS 27 / Liquid Glass / StandBy / 灵动岛 / 实时活动。App Store 中国区内购：**潮汐 Plus 连续包月 ¥18、连续包年 ¥198、声音卡 ¥8/月、连续包周 ¥9.90**（另有 ¥20/月档）；评分 4.8 / 15 万。
   - 来源：<https://apps.apple.com/cn/app/id1077776989>
   - 证据类型：官方商店页｜置信度：高（版本与内购价）/ 中（「节律曲线」算法细节未披露）

10. **Endel 与 Calm：2026 下半年都在反复改付费墙**
    - 结论（Endel）：2026-09 把上月降下的折扣回撤（年付 5 折 $39.99→$59.99、7 折 $55.99→$83.99）；2026-11 上线以试用为中心的付费墙改版；**2026-10 又回滚**回原深色付费墙。第三方在 2026-12-10 记录 App Store 内购档为 $19.99/月、$119.99/年、终身 $124.99；另推硬件 **Endel Candle（$199，2027 春发货）**。
    - 结论（Calm）：2026-02 官方公告上调年费；美国 Premium 年费 $79.99、家庭版 2026-10 升至 $119.99；2026-11 推出 **Shift by Calm**（EMDR 启发的双侧交替音频，Focus / Release / Uplift / Sleep 四模式、7 天计划、20+ 曲目）；2026-10 把多步问卷引导**退回**单屏目标选择；2026-11 改为两步前置付费墙。
    - 来源：<https://growapp.now/endel/changes/2026-10>、<https://growapp.now/endel/changes/2026-09>、<https://muzer.ai/company/endel>、<https://us.candle.endel.io/>、<https://support.calm.com/hc/en-us/articles/37467219653915-Calm-App-Pricing-Update>、<https://growapp.now/calm/changes>
    - 证据类型：官方文档（Calm 涨价、Endel Candle）+ 第三方逐月追踪（付费墙变动）｜置信度：中（付费墙时序为第三方截图追踪）/ 高（Calm 官方涨价公告、Endel Candle 官方页）

11. **小宇宙：2026 年度词「真实」，并把「记录的控制权」交回用户**
    - 结论：3.7.x（2026-12）更新含运动电台迭代、视频播客入口优化、Apple Watch 扬声器外放；近期更新里最值得注意的三条是**「语音动态默认持久可见，可选 48 小时后消失」「可关闭下载单集完播后自动删除」「视频播客可在播放页直接展示特定时点的评论」**。2026-12-19 发布年度词「真实」：相关内容收听量超 **1.27 亿次、同比 +105.6%**；12-22 上线个人年度收听总结；12-16 至 2027-01-05 在上海、北京设 13 处线下装置。
    - 来源：<https://mergeek.com/show_v2/latest/eg5j9nPQvxAKwdDE/versions>、<https://jg-static.eeo.com.cn/article/info?id=f531a2ef111a2bf0353861f9683d0463>（经济观察网转载，2026-12-19）
    - 证据类型：版本记录聚合 + 媒体｜置信度：中（版本说明）/ 中（年度词数据为官方口径经媒体转述）

### C. 手账 / 写作 / 知识工具

12. **Day One：MCP 从「只读实验」变成「按日记本授权的写入口」**
    - 结论：Mac 2025.22（2025-11-10）以 Labs 形式推出 **Mac CLI MCP Server**（Premium）；**2026.25（2026-12-07）`dayone mcp` 改为「只能编辑你在 设置 › MCP 中允许的日记本」**——即把写权限做成按本授权。同期：2026.10（2026-05-11）**Apple Journal 导入**；2026.8（2026-04-13）推出 **Day One Gold**（Daily Chat 对话式成文、条目摘要、智能标题），Premium 更名 Silver 且价格不变；2026.22（2026-10-23）文字与高亮颜色；2026.18（2026-08-31）`Command-K` 快速访问；iOS 2026.25（2026-12-07）把新建条目的起始面板从「Prompts」换成「Journaling Suggestions」。
    - 来源：<https://dayoneapp.com/guides/release-notes/mac-release-notes/>、<https://dayoneapp.com/guides/release-notes/ios-release-notes/>、<https://dayoneapp.com/releases/2026-7/>
    - 证据类型：官方发布说明｜置信度：高

13. **Apple Journal（iOS 27）：把提示做成「基于你已写内容」，且一个开关可关**
    - 结论：iOS 27 为 Journal 加入**动态写作提示**（可基于你已写的文字与所加照片 / 绘画生成，单条最多加 3 条，由 Apple Intelligence 驱动，**一个开关 `设置 > App > Journal > Get Writing Prompts` 即可整体关闭**）、更直观的**连续天数**（可在自动 / 每日 / 每周之间手动切换）、iCloud 同步状态可视化、附件上限提高、条目时间戳。
    - 来源：<https://9to5mac.com/2026/06/11/heres-everything-new-for-journal-in-ios-27/>、<https://www.macobserver.com/tips/round-ups/ios-27-journal-writing-prompts-how-to-use-turn-off/>
    - 证据类型：媒体（beta 观察 + 使用说明）｜置信度：中

14. **iA Writer 8.3（2026-12-12）：把「全本地语言引擎」当成卖点**
    - 结论：8.3 的 Style Check 标出被动语态（波浪线）、陈词滥调、**常见 AI 措辞**、冗余与填充词，并显示词性；**全部在本机运行、离线可用**；自研引擎比上一代少犯 3–5 倍错误；支持 20 种语言同文混排，**含简体中文与繁体中文**。此前 8.0（2026-06-16）已把界面换成 Liquid Glass 并加入 Document Outline / Command Palette；7.x 的「AI in Technicolor」把 AI 粘贴内容直接染成显眼的颜色。
    - 来源：<https://ia.net/writer/support/help/version-history/apple>
    - 证据类型：官方文档｜置信度：高

15. **Obsidian 1.16（2026-12-22）：移动端全面原生 + 「先记下来」**
    - 结论：iOS 与 Android 12+ 改用原生按钮 / 菜单 / 弹层 / 搜索框（可关）；格式化键盘与 Markdown Gamepad；**内置扫描与手绘**（`#invert` 让透明底黑字在暗色下可读）；Android 上线 **Quick Capture**（桌面小组件 + 快捷设置磁贴）与 **Voice Capture**（Android 13+ 实时转写），iOS 补锁屏 / 控制中心小组件并新增 22 种转写语言；支持 iPhone Duo。桌面 1.16 同期：日期时间选择器、新建笔记默认模板、标签重命名、启动更快、**查找忽略重音**、搜索结果默认按相关度排序、CLI 的 `search` / `base:views` 提速。
    - 来源：<https://obsidian.md/changelog/>、<https://obsidian.md/changelog/2026-12-22-desktop-v1.16.2/>
    - 证据类型：官方 changelog｜置信度：高

16. **Linear（2026-03-12）：把「减法」写成两条可执行原则**
    - 结论：官方设计长文《A calmer interface for a product in motion》给出两条原则——① **「不争夺你还没挣到的注意力」**：侧栏调暗几档让主内容优先、顶部标签更紧凑、图标整体减少并缩小、去掉团队图标的彩色底；② **「结构应被感受而非被看见」**：减少分隔线、圆化边缘、降低对比。调色从偏冷的蓝灰改为**更暖、更低饱和的灰**（并自建取色工具在真实界面里试）。文末自评：「如果大多数人没立刻看出改了什么，那大概是好迹象。」
    - 来源：<https://linear.app/now/behind-the-latest-design-refresh>、<https://linear.app/changelog/2026-03-12-ui-refresh>
    - 证据类型：官方设计博客｜置信度：高

17. **Arc 关停（2026-12-22）：设计驱动的独立产品被 AI 优先产品收编**
    - 结论：The Browser Company 于 2026-10-22 宣布 Arc 于 **2026-12-22 停止工作**（macOS / Windows 均不可再登录），理由是 AI 时代维持浏览器安全的成本；用户被引导迁移到 Dia（可导入 Spaces / 收藏 / 固定标签 / 文件夹 / 历史 / 密码 / 扩展）。媒体记录社区反应以失望为主，并反复要求把 Arc 开源。Dia 同期（12-15）上线 Splits 与 Autopilot。
    - 来源：<https://arc.net/>、<https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions>、<https://techcrunch.com/2026/10/22/arc-browser-sunsets-december-22-as-the-browser-company-doubles-down-on-dia/>
    - 证据类型：官方页面 + 媒体｜置信度：高（关停日期与迁移）/ 中（社区情绪为媒体转述）

### D. 听书与 AI 声音

18. **Storytel 2026 Q3：AI 前情与伴读已有规模，且不靠「总结全书」**
    - 结论（2026-10-27 报告）：净销售 SEK 1,179m（+16.5% CER）、付费订阅 283 万（季度净增 8 万，+7.6%，为 2023 年以来最大增幅）、ARPU SEK 119.6、调整后 EBITDA 利润率 22.7%。产品侧：**Genie 伴读已累计 80 万+ 次对话**（集中于奇幻、童书、非虚构）；**Recaps（AI 驱动的「故事到目前为止」短回顾）已在 10 个市场上线，每月 40 万+ 用户使用**；个性化主题推荐提高了加书架数。季末后上线实体书网店 Storytel Books；作者服务 Storytel Pulse 的使用作者中**近一半每周登录**查看读者与听众数据。
    - 来源：<https://www.storytelgroup.com/en/investor-relations/ceo-letter/>、<https://www.storytelgroup.com/en/storytel-group-reports-accelerating-growth-the-largest-subscriber-increase-since-2023-and-continued-expansion-of-the-adjusted-ebitda-margin-on-a-rolling-twelve-month-basis-full-year-guidanc/>
    - 证据类型：官方投资者材料｜置信度：高

19. **Gemini Notebook（原 NotebookLM）：音频回顾进入「可定制」阶段**
    - 结论：2026-12-16 上线 **Immersive Audio Overviews（beta）**——可自定义音乐、音效、多个说话人、语言与口音；官方称用户已创建 **2.5 亿+ 个 Audio Overviews**；经典 Deep Dive 与 Brief 保留。2026-12-09 换用 Gemini 4 推理模型，官方称**幻觉减少 93%**、新增「关闭网页搜索」开关；2026-12-08 在 Studio 面板加入 Comic 输出（Nano Banana 3）。
    - 来源：<https://blog.google/innovation-and-ai/products/gemini-notebook/immersive-audio-overviews-gemini-notebook/>、<https://blog.google/innovation-and-ai/products/gemini-notebook/better-quality-speed-gemini-notebook/>、<https://workspaceupdates.googleblog.com/2026/12/more-ways-to-learn-with-immersive-audio-Overviews-and-comics-in-Gemini-Notebook.html>
    - 证据类型：官方博客｜置信度：高（功能与 2.5 亿口径）/ 中（93% 为厂商自测口径）

20. **ElevenReader：免费额度按「小时」给，音色跨设备跟随**
    - 结论：2026-10-02 发布基于 Eleven v4 的全新版本，支持 90+ 语言；2026-05-21 上线 20 万+ 付费有声书与电子书。定价页：免费档**每月 10 小时 TTS**（约一本 400 页书）、1000+ 音色、4.0x 倍速、睡眠定时、书签；Ultra $11/月（年付 $8.25/月）。iOS 1.11.48（2026-12 中旬）修复包含「**Kindle 不再把脚注字母念出来**」「默认音色跟随到其他设备」「断网恢复后继续播放」。
    - 来源：<https://elevenreader.io/pricing>、<https://elevenreader.io/blog/introducing-elevenreader-v4>、<https://elevenlabs.io/blog/elevenreader-launches-premium-audiobooks>、<https://apps.apple.com/us/app/elevenreader-read-books-aloud/id6479373050>
    - 证据类型：官方页面 + 商店版本记录｜置信度：高

### E. 中文市场

21. **微信读书：AI 问书完成合规化，版本节奏稳定但功能表述收敛**
    - 结论：《微信读书 AI 问书服务条款》**2026-12-02 更新并同日生效**（明确「利用大语言模型引用、整理书中相关观点生成答案」并指向算法备案说明）。iOS 版本记录：10.2.3（2026-10-26）「导入书籍支持仅对本书调节字体大小」+「**选中文字，可反馈疑似 AI 生成内容**」；10.3.0（2026-11-27）适配 iPhone Duo 折叠屏与 Liquid Glass；10.3.1（2026-12-09）仅「问题修复与体验优化」。商店描述把「AI 导读 / AI 问书」写成主卖点。App Store 中国区内购：连续包月 ¥19、月卡 ¥30、季卡 ¥60、年卡 ¥228（描述口径），IAP 列表另见「付费会员年卡 ¥168」「30 天阅读挑战 ¥5」；评分 4.9 / 172 万。
    - 来源：<https://weread.qq.com/policy?type=ai_book>、<https://apps.apple.com/hk/app/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6/id952059546>、<https://apps.apple.com/cn/app/id952059546>
    - 证据类型：官方条款 + 商店页｜置信度：高（条款日期、版本说明、内购价）/ 中（¥168 与 ¥228 的关系未在页面解释）

22. **中国数字阅读行业大盘（2026-04-20 第十二届数字阅读年会，《2025 年度中国数字阅读报告》）**
    - 结论：2025 年数字阅读总体营收 **789.37 亿元（+19.35%）**；作品总量 +11.87%；出海作品总量 +17.42%；用户规模 **6.89 亿（+2.95%）**。2026 年是《全民阅读促进条例》正式施行第一年、也是「全民阅读活动周」设立元年。官方口径强调「坚决避免碎片化、低俗化倾向」「深化 AI 等技术合规应用」。抖音集团披露番茄小说在做「读、听、看」一体化，并联合国家图书馆通过「识典古籍」免费开放 **5.4 万+ 部古籍**。
    - 来源：<https://www.cbbr.com.cn/contents/499/108275.html>（中国出版传媒商报，2026-04-21）
    - 证据类型：官方会议报道（行业协会发布）｜置信度：高

23. **网易蜗牛读书 / 豆瓣阅读：2026 下半年基本处于维护态**
    - 结论：蜗牛读书 iOS 版本 1.9.90，第三方版本追踪记录其最近一次变动为 2026-09-24；应用宝侧版本 1.9.78 更新于 2026-01-03；产品主张仍是「每天畅读一小时」。豆瓣阅读 Android 6.12.10（2026-12-04）更新说明为「问题修复和体验优化」，站点重心在网文 IP 的影视 / 短剧改编与「网文打卡攀登赛」。
    - 来源：<https://appinsider.io/app/wang-yi-wo-niu-du-shu-1127249355>、<https://sj.qq.com/appdetail/com.netease.snailread>、<https://www.appchina.com/app/com.douban.book.reader>、<https://read.douban.com/>
    - 证据类型：第三方版本追踪 + 官方站点｜置信度：中

### F. 手写 / 墨水屏

24. **reMarkable 3.29（2026-10-22）与 Supernote Chauvet 3.32.46（2026-12-03）**
    - 结论：reMarkable 3.29——会议笔记工具的日历事件显示窗口从 1 天扩到 3 天；**可在 PDF 与 EPUB 中选中文字复制**；Connect 订阅者可在新笔记本中粘贴；网页端可搜索文件。Supernote 3.32.46——PDF 导出支持封面、**导出的 PDF 目录可点击**、文档实时双指缩放、第三方应用返回手势。
    - 来源：<https://support.remarkable.com/articles/Knowledge/Software-Release-3-29>、<https://support.supernote.com/changelog-for-manta-and-nomad>
    - 证据类型：官方支持页｜置信度：高

---

## 趋势清单（10 条，每条附证据）

| # | 趋势 | 证据 |
|---|---|---|
| T1 | **阅读会话与年度回顾成为一等公民，但都在往「可关、可回望、不比较」收敛** | Readwise Annual Reading Stats + Log Past Sessions + 三个指标开关（changelog 12-18 / WiseUp 96）；小宇宙 12-22 个人年度收听总结 |
| T2 | **指标从「越多越好」转为「逐项可关 + 默认不外泄」** | Readwise「Advanced reading metrics」三开关；12-18 把关闭 WPM 修成对关注者也隐藏；Apple Journal 提示一个开关整体关闭 |
| T3 | **「读到哪回顾到哪」的不剧透短回顾已被规模验证** | Storytel Recaps：10 市场、每月 40 万+ 用户；Genie 80 万+ 对话；Kindle Story So Far；Readest X-Ray（只到当前页） |
| T4 | **桌面阅读器打「标签 / 多窗口 / 本地词典 / 免账号」** | BookFusion Windows 11-16 上线、12-22 标签与多窗口、离线与自建 StarDict 词典、「不注册账号即可用全部本地功能」 |
| T5 | **「本地、离线、不外发」从口号变成可验证的功能承诺** | iA Writer 8.3 全本地语言引擎（含中文、离线）；BookFusion 免账号；Readest 自签证书开关 + 「你的阅读数据去了哪里」视图（round2 已记） |
| T6 | **平静类定价两极分化：头部订阅涨价，长尾买断大幅降价** | Portal $12.99→$5.99 / 终身 $299.99→$99.99；Calm 2026-02 涨价至 $79.99/年；Endel 9 月回撤折扣、11 月上试用墙、10 月回滚；潮汐 Plus ¥18/月 |
| T7 | **「时间感」成为平静产品的新界面语言** | Portal Circadian Flow（按当地时刻换景）；潮汐 5.16.0 节律曲线；小宇宙运动电台 |
| T8 | **界面共识从加法转向降噪：调暗次级层、减少图标与分隔线、把高频动作从菜单提到一级** | Linear 2026-03 两条原则；Apple Books iOS 27.2 书签移出菜单 |
| T9 | **设计驱动的独立产品被 AI 优先产品收编** | Arc 2026-12-22 关停 → Dia；社区要求开源未果 |
| T10 | **中文市场：AI 进入阅读入口的同时先做合规与治理，行业大盘仍在增长** | 微信读书 AI 问书条款 2026-12-02 生效、10.2.3 加「反馈疑似 AI 生成内容」；行业 789.37 亿元 / 6.89 亿用户 |

---

## 微光应该跟的 5 条 / 应该拒的 5 条

**应该跟（Follow）**

1. **按时刻换场的电台**（Portal Circadian Flow / 潮汐节律）——`auto` 场景按本地时段映射到不同场景与灯色，只在进入电台 / 恢复可见 / 跨整点后的首次交互时重算，不设秒级定时器。
2. **指标逐项可关 + 阅读速度默认不外泄**（Readwise Advanced reading metrics）——阅读记录与旅程页的每个数字都能单独关掉，关掉后不进入任何分享、导出、PNG。
3. **「你的数据去了哪里」静态清单**（Readest / BookFusion 免账号）——一页纯文本：本机文件位置、本次会话外发了什么（AI 共读请求条数 / 最后时间 / 字节数）、是否联网。
4. **前情回顾的每一条都带出处**（Storytel Recaps 的规模 + Readest X-Ray 的边界）——回顾句后带「回到原句」，范围硬截到当前 CFI，缓存按 5% 分桶失效。
5. **界面降噪与「把高频动作从菜单拿出来」**（Linear / Apple Books 27.2）——次级层再降一档、图标不填色底、分隔线只留结构必需；微光的「下缘留书签」已经是这个动作，不必再加。

**应该拒（Reject）**

1. **连续天数 / 打卡 / 奖章 / 每日连胜小组件**（Apple Books 与 Apple Journal 的 streaks、Fable 的每日连胜小组件）——与 DESIGN §2.3「禁统计徽章、读者排名」正面冲突；且 round2 已记录打卡体验是「解脱不是激励」。
2. **卷曲翻页 / 纸张卷页动画**（Readwise Page Curl、BookFusion Curl、Readest paper curl）——微光翻页是「6% 溶解 ≤ 120ms、减动 ≤ 100ms」，且动效只允许 `transform / opacity / clip-path`、几何一次提交、静止态严格 0 FPS；整页卷曲需要连续重绘整页几何。**若要采纳需修订 DESIGN §6.3**。
3. **AI 代写 / 自动成文进库**（微信读书 AI 书评、Day One Gold 的 Daily Chat 自动成条目）——与 DESIGN §5「真实来源优先」「不代读者发言」冲突。
4. **社交信息流、关注、kudos、推荐关注**（Readwise Books 的会话流 / kudos / Suggested follows）——与「禁读者排名、虚构热度」冲突；且 Literal 在 2026-05 下线 Clubs 说明读书会形态本身在退潮。
5. **试用诱导付费墙与频繁改价**（Endel 11 月试用墙 / 10 月回滚、Calm 两步前置付费墙）——微光不设试用墙；同时**拒绝「按国家购买力调价」**，因为它需要账号与区域判定，与本地优先 / 无账号冲突（Portal 的降价本身值得参考，机制不值得抄）。

---

## 可直接落地的规格

### S1 · 电台「昼夜节律」映射（对标 Portal Circadian Flow）

只改 `auto` 的**场景与灯色**，不碰用户选定的 `calm / balanced / expressive` 时间倍率（0.55 / 1 / 1.35），不新增控件、不新增常驻项。

| 本地时刻 | `auto` 落到的场景 | 灯色 | 理由 |
|---|---|---|---|
| 05:00–08:59 | `leaf_shadows`（叶影窗光） | `amber` | 清晨有光但不刺眼 |
| 09:00–16:59 | `tea_steam`（茶烟） | `starry` | 白天最安静的一档 |
| 17:00–20:59 | `candle_screen`（烛影屏风） | `ember` | 入夜过渡 |
| 21:00–04:59 | `rain_glass`（雨窗） | `amber` | 保持 v2.5 已定的默认（`glow-night-talk` 落 `rain_glass`） |

- **重算时机（0 FPS 硬约束）**：仅在 ①进入电台、②从隐藏 / 停放恢复可见、③跨整点后的**首次真实交互**（键鼠 / 触控 / 调频）时重算；**禁止** `setInterval` / 秒级轮询 / 后台预热。
- **用户覆盖**：一旦用户手动选过场景，`auto` 的时段映射本会话内失效，直到用户再次选 `auto`。
- **落点**：`web/src/radio/`（场景表与 `auto` 解析处）+ DESIGN §6.2 的 v2.5 修订 ②「默认舞台」条目追加一句。

### S2 · 阅读记录的三个开关 + 补记（对标 Readwise）

| 项 | 默认 | 关闭后 |
|---|---|---|
| 周快照（月度静读日历 / 时间河流） | 开 | 旅程页与手账抽屉不查询、不渲染该视图 |
| 字数指示 | 开 | 会话与旅程不显示字数；导出不含字数 |
| 阅读速度（字/分） | **关** | 不计算、不存储、不进入任何导出 / PNG / 分享 |

- 位置：设置 → 手账 / 阅读记录（复用既有设置分区，不新增首屏项、不新增常驻控件）。
- 补记（对标 Log Past Sessions）：允许补记**最多回溯 5 天**的阅读会话，只填时长 + 一句备注；**不补签连续天数**（微光本就没有连续天数），补记条目标记 `source = manual`，与 `read / listen` 分列。
- 落点：`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/journey.rs`、core 侧会话字段（round2 S1 已给字段表，本轮只加 `source = manual` 与开关语义）。

### S3 · 「你的数据去了哪里」静态清单（对标 Readest）

一页纯文本（不是仪表盘、不是统计条），设置 → 通用：

```text
本机数据位置：<数据目录路径>
  书库与划线：<path>/library.sqlite
  手账草稿：  <path>/journal-draft.txt      （不进同步与备份）
  旅程寄语：  <path>/journey-next-year.txt  （不进同步与备份）

本次运行外发记录
  AI 共读请求：N 次，最近一次 <本地时间>，累计发送 <字节数> 字节
  联网取书：   N 次（来源：中文维基文库 / Open Library 元数据 / 自建 OPDS）
  遥测 / 统计 SDK：无
```

- 纯静态文本，**0 FPS**；数字只在值变化时刷新；不新增常驻控件、不进首屏预算。
- 落点：`crates/desktop/src/app/features.rs`（设置分区）+ core 侧外发计数器。

### S4 · 免账号声明（对标 BookFusion）

- 安装后**无需登录 / 注册**即可：导入、阅读、划线、手账、导出、备份、电台、听书（本地语音）。
- 同步（若提供）是**唯一**需要额外配置的能力，且必须可完全关闭。
- 写进产品页与设置页一句话，不做营销横幅。

### S5 · 前情回顾带出处（对标 Storytel Recaps / Readest X-Ray）

- 前情纸签的每一条回顾句后跟一个「回到原句」动作，回到该句的真实 CFI；无位置则不显示该动作（不伪造跳转）。
- 生成范围硬截到当前 CFI（同 DESIGN §5「已读边界」），缓存键 `(book_id, chapter_index, floor(progress * 20))`，换书 / 回退 / 锁定即失效。
- 一次最多 3 条回顾句；**不做全书总结、不做代写**。

### S6 · 界面降噪清单（对标 Linear）

| 动作 | 现状 | 目标 |
|---|---|---|
| 侧栏空闲态 | 展开时与主区同权重 | 再降一档（`muted` 级），让主内容优先 |
| 次级图标 | 部分带底色 | 去掉彩色 / 填充底，只留线性图标 |
| 分隔线 | `text` 12% / 1px | 只保留结构性必需处；同一区域内不重复分隔 |
| 暖灰 | 九套空间各自定义 | 不改（微光的纸墨体系已是暖色，**不引入 Linear 的具体色值**） |

- 判定标准照抄 Linear 的自评：**「如果大多数人没立刻看出改了什么，那大概是好迹象」**——不为此新增任何可见元素。

### S7 · 竞品价格锚点（仅供定价参考，不构成决定）

| 产品 | 月 | 年 | 终身 / 买断 | 备注 |
|---|---|---|---|---|
| Readwise Full | $9.99（年付） | — | — | Books Plus $3.75/月（年付）单列 |
| Portal | $5.99 | $29.99 | $99.99 | 2026-09 降价后 |
| Endel | $19.99 | $119.99 | $124.99 | 第三方记录的内购档 |
| Calm Premium | — | $79.99 | — | 家庭版 $119.99 |
| Bookends | $3.99 | $29.99 | $49.99 | 仅 iPhone |
| StoryGraph Plus | $4.99 | $49.99 | — | |
| Fable Plus | $5.99 | $49.99 | — | 免费版含广告 |
| Bookmory | $3.49 | $30.99 | — | |
| 潮汐 Plus | ¥18 | ¥198 | — | 声音卡 ¥8/月 |
| 微信读书 | ¥19（连续包月） | ¥228（描述）/ ¥168（IAP 列表） | — | 30 天阅读挑战 ¥5 |

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | 电台昼夜节律 | `auto` 按本地时段换场景与灯色，重算只在进入 / 恢复可见 / 跨整点首次交互时发生 | `web/src/radio/`（`auto` 解析与场景表）、DESIGN §6.2 v2.5 ② | 小 | 若误用定时器会破坏 0 FPS；用户手动选过场景后必须失效 | **需**：§6.2 追加「`auto` 的时段映射」条目（不改场景总数、不改时间倍率） | 高（Portal 官方 + 潮汐官方） |
| 2 | 指标三开关 + 速度默认不外泄 | 周快照 / 字数 / 速度逐项可关，速度默认关且不进入任何导出与 PNG | `crates/desktop/src/app/mood_journal.rs`、`journey.rs`、设置分区 | 小 | 关闭后旅程页可能出现空视图，需要「已关闭」的中性说明而非空白 | **需**：§3.6 追加「指标可关与默认不外泄」条目 | 高（Readwise 官方 changelog 11-27 / 12-18） |
| 3 | 数据去了哪里 | 一页纯文本清单：本机路径 + 本次运行外发记录 + 无遥测声明 | `crates/desktop/src/app/features.rs`（设置 → 通用） | 小 | 数字必须真实（外发字节数要真计数），否则比不做更糟 | 否（属设置页内容，不新增首屏项 / 常驻控件） | 高（Readest / BookFusion 官方） |
| 4 | 前情带出处 | 前情纸签每条回顾句带「回到原句」，范围硬截当前 CFI，最多 3 条 | DESIGN §3.2 久别重逢、`crates/desktop/src/app/` 纸签渲染 | 中 | 位置缺失时不得伪造跳转；与 §5 已读边界必须同源 | **需**：§3.2「久别重逢」追加「回顾句带出处、最多 3 条」 | 高（Storytel 投资者材料 + Readest 官方） |
| 5 | 会话补记（≤5 天） | 允许补记最多回溯 5 天的会话，只填时长 + 一句备注，标 `source = manual` | core 会话表（round2 S1 字段）、手账 → 更多 → 阅读记录 | 中 | 容易被误读成「补签」；必须显式写「不补签、不连续、不惩罚」 | **需**：§3.3 / §3.6 追加补记语义（不引入连续天数语义） | 中（Readwise 官方有该功能；微光侧是否需要属推断） |

---

## 与现有实现的差距

> 「现状」列只写本轮**实际读到**的 DESIGN.md 条文与文件中出现的路径 / 行号（DESIGN.md v2.4 首行 + v2.5 就地修订，2026-12-22）。

| # | 2026 下半年市场事实 | 微光现状（已核实） | 差距 / 建议 |
|---|---|---|---|
| 1 | Portal Circadian Flow 按时刻换景；潮汐 5.16.0 节律曲线 | DESIGN §6.2 v2.5 ② 只规定「首次进入且无保存偏好时 `auto` 在 `glow-night-talk` 落到 `rain_glass`」；场景共 26 + `auto` | **缺时段维度**；建议 Top5-1（需修订 §6.2） |
| 2 | Readwise 三个指标开关 + 速度对关注者隐藏 | DESIGN §3.6 旅程页「零绩效数字、零排名、零打卡语义」；时间河流 0 档只画 1px 12% 结构线（§3.6 v2.5 裁决） | 方向已领先，但**没有「逐项可关」与「速度默认不外泄」的规格**；建议 Top5-2 |
| 3 | Readest「数据去了哪里」视图；BookFusion「不注册账号即可用全部本地功能」 | 微光本身无账号、本地优先（§3.4 书海 provenance、§3.3 草稿不进同步与备份） | **已领先**；缺一个可核验的清单页；建议 Top5-3 |
| 4 | Storytel Recaps 每月 40 万+；Readest X-Ray 只到当前页 | DESIGN §3.2「久别重逢」：> 72 小时、显示上一章位 / 已读关键句 / 可证人物状态，「点『前情唤醒』查看本地预览」 | 方向一致，**缺「每条回顾句可回到原句」的硬要求与条数上限**；建议 Top5-4 |
| 5 | Readwise / BookFusion / Readest 都上了卷页动画 | DESIGN §6.3 v2.5 ④「翻页 settle：默认档 6% 溶解 ≤ 120ms、减动 ≤ 100ms」；动效只动 `transform / opacity / clip-path` | **明确拒**（见「应该拒」第 2 条）；若要采纳需修订 §6.3 |
| 6 | Apple Books iOS 27.2 把书签从菜单移到一级 | DESIGN §3.2 下缘已提供「前后页和留书签」 | **已满足**，无需改动 |
| 7 | Linear：侧栏调暗、图标减少、分隔线减少 | DESIGN §1.2 侧栏 184px、默认收在菜单内；§2.2 分隔线 `text` 12% / 1px | 侧栏已默认收起（优于 Linear 的调暗）；**图标底色与重复分隔线未在规格中约束**；建议 S6 |
| 8 | Readwise Books API / MCP 支持 lists（12-11）；Day One MCP 按日记本授权写（12-07）；Obsidian CLI | DESIGN §8 能力清单中无 Agent / MCP 出口（round2 已记录） | 本轮**新增两条可参照的授权粒度**（按日记本授权写、lists 可 CRUD）；仍建议 round2 S3 的「本地只读 MCP + 写操作单独开关」 |
| 9 | iA Writer 8.3 全本地语言引擎（含中文），可标出「常见 AI 措辞」 | DESIGN §4.1 纸边注脚：112 词条离线命中；§4.2 第 3 点有「请求 AI 释义」与范围确认 | 词典侧已本地优先；**「标出 AI 措辞」属写作工具，不在阅读器职责内，不建议引入** |
| 10 | 微信读书 10.2.3「选中文字，可反馈疑似 AI 生成内容」；AI 问书条款 2026-12-02 生效 | DESIGN §4.2 第 4 点：第一次点击只开本地范围预览，第二次明确点击才发送 | **已领先**；可选补一条「标记本条回复有误」的轻量反馈（不进首屏、不做评分） |
| 11 | 潮汐 / 小宇宙 / 微信读书 / Obsidian / Readwise 全部适配 iPhone Duo 与 Liquid Glass | 微光是 Windows 桌面 GPUI 壳，无 iOS 形态 | **不适用**；仅记录趋势 |
| 12 | 网易蜗牛读书、豆瓣阅读 2026 下半年基本维护态 | — | 中文「安静阅读」供给在收缩，**微光的差异化窗口仍在** |

**本轮引用到的实现锚点（均出自 DESIGN.md 条文自述，未逐行复验源码）**：`web/src/reader.ts:1040`（`syncIframeCssVars` 写 `html[data-book-style]`）、`web/src/reader.ts:1058-1064`（体例规则）、`web/src/reader.ts:1225-1227`（回退条可访问名称随语言切换）、`web/src/reader.css:64` / `:117`（回退条关闭钮 32×32 / 触控 44×44）、`crates/desktop/src/app/mod.rs:2703`（`bridge_theme` 发送 `book_style`）、`crates/desktop/src/app/shelf.rs::cover_craft()` / `cover_materials()` / `tonight_pick`、`crates/desktop/src/app/journey.rs::open_journey()` / `return_from_journey()`、`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/features.rs::settings_reading_card`、`crates/desktop/src/app/themes_view.rs`（`SettingsTab::Spaces`）、`crates/desktop/src/app/modals.rs`（`first-run-privacy-note`）、`crates/core/src/journal_prompts.rs`、`crates/core/src/online.rs`（`DESIGN_SSOT_VERSION`）、`web/src/radio/engine.ts`（`isAmbientIdle()` / `AMBIENT_IDLE_TIME_SCALE = 0.45` / `AMBIENT_IDLE_MIN_INTERVAL_MS = 50`）、`web/src/radio/fallback2d.ts::isPausedIdle()`、`web/src/radio/ui.ts::requiredCardMaskAlpha()` / `applyCardGlassFloor()` / `renderFmDial`、`web/src/index.html`（`#jump-back` / `#status`）。

---

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「无干扰阅读在加速」vs「打卡与指标在增加」**：Amazon 官方称 2025 年 Kindle 阅读 7200 亿页、连续三年双位数增长，并把增长归因于「无通知、无应用、无消息」；同一时期 Apple Books 与 Apple Journal 都在强化连续天数与目标教练。两者都是事实，**没有公开数据能判定「无指标」是否损害留存**。
2. **平静类产品的定价方向相反**：Portal 大幅降价并推终身 $99.99；Calm 2026-02 涨价、Endel 2026-09 回撤折扣。**不存在统一的「平静产品应该更便宜」的规律**。
3. **Readwise 的「指标可关」与「指标即卖点」并存**：同一产品既把 Annual Reading Stats、阅读目标、封面画廊做成首页卖点，又提供三个关闭开关并把速度默认对他人隐藏。**这是产品内部的张力，不是外部矛盾**。
4. **BookFusion 的「免账号全功能」与「同步 / 商店 / 订阅」并存**：官方同时强调本地免账号与其云端书库。微光取其「免账号」一面即可。
5. **微信读书年卡两个数字**：商店描述写「年卡 228 元/年」，IAP 列表出现「付费会员年卡 ¥168.00」。**页面未解释二者关系**（可能是不同档位或促销），不做推断。
6. **Loóna 的状态**：第三方（竞品 Moonvale，2026-11-08）称其 App Store 最后更新为 2.56.2（2025-03-21），并称近期评论在要新内容；**未取到 Loóna 官方页面确认**，仅记为线索。

**缺口（本轮明确未取到证据）**

- **检索能力受限**：`web_search` 全程被 Exa 限流（多次 429），无 Tavily / Parallel key；`kobo.com/news` 403、DuckDuckGo HTML 触发人机验证、`jg-static.eeo.com.cn` 抓取失败（改用聚合站转述）。本轮**没有任何「搜索发现」型证据**，全部为已知权威 URL 的直接抓取。
- **完全未核实**：Speechify、Boox、Daylight Computer、Bear、Things 3、掌阅、多看、抖音读书独立 App、Oku（2026 状态）、Fable 2026 下半年的具体功能更新、Portal 降价公告的确切日期（页面未标日期，只知与 v4 同日发布）、Kobo Plus 现状、Apple Books macOS 侧变化、Calm / Endel 付费墙变动的原始截图。
- **仅有第三方口径**：Endel 内购价格档（Muzer 2026-12-10）、Calm 家庭版价格与 Shift 细节（评测站）、潮汐「节律曲线」算法、Loóna 更新状态、小宇宙年度词数据（媒体转述官方）。
- **未做**：任何真机截图或实测；本轮所有界面判断均来自官方文字说明与发布说明，**未在真实窗口验证渲染结果**。
- **未复验源码**：本轮只读了 DESIGN.md 与两份旧报告，**未逐行读取 `web/src/radio/`、`crates/desktop/src/app/` 源码**；「差距」表中的实现锚点均取自 DESIGN.md 的自述。

---

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- Readwise Changelog <https://docs.readwise.io/changelog> — 2026-12-04 / 12-11 / 12-18 全部条目（Footnote Previews、Justify、Books Plus、Annual Reading Stats、Blend Images、阅读速度隐私）。
- WiseUp! Vol. 96（2026-12-03）<https://wiseup.readwise.io/wiseup-vol-96/> — 11-20→11-27 更新（Page Curl、Quote Cards 21 模板、Log Past Sessions、三个指标开关、新字体、Paragraph Spacing、Pages left in chapter）。
- Readwise 定价 <https://readwise.io/pricing> — Full $9.99 / Reader $7.99 / Highlights $7.99 / Highlights Lite $5.59 / Books Plus $3.75（均年付）。
- Amazon · 全新 Kindle 家族（2026-10-01）<https://www.aboutamazon.com/news/devices/new-kindle-lineup-2026> — 全部机型价格、配件、7200 亿页口径。
- Amazon · Kindle Scribe 更新（2026-12-02）<https://www.aboutamazon.com/news/devices/kindle-scribe-update-new-features> — 侧栏、Task Switcher、auto-refine、语音搜索、PDF 工具、2027 语音听写。
- Kobo 更新服务器 Release Notes 190 <https://api.kobobooks.com/1.0/ReleaseNotes/190> — 商店支付修复 + StoryGraph 打通。
- E-Reader Firmware Tracker（2026-12-23 核对）<https://www.ereadersforum.com/blog/e-reader-firmware-tracker/> — Kindle / Kobo / Supernote / reMarkable 版本与日期交叉核对。
- Readest releases.atom <https://github.com/readest/readest/releases.atom> — 确认最新仍为 v0.12.26（2026-11-26）。
- BookFusion Windows 大更新（2026-12-22）<https://www.blog.bookfusion.com/bookfusion-for-windows-tabs-multi-window-reading-dictionaries-image-highlights-more/> — 标签 / 多窗口 / 词典 / 图片与区域划线 / 卷页 / 竖排 / 免账号。
- BookFusion Windows 上线（2026-11-16）<https://www.blog.bookfusion.com/introducing-bookfusion-for-windows-a-native-reading-experience-built-from-the-ground-up/>；iOS 1.44.1（2026-10-17）<https://www.blog.bookfusion.com/bookfusion-for-ios-1-44-1-inline-highlights-toc-search-more-customization-no-sign-up-required/>
- Storytel CEO Letter / Q3 2026 <https://www.storytelgroup.com/en/investor-relations/ceo-letter/> — 283 万订阅、ARPU 119.6、Recaps 40 万+/月、Genie 80 万+ 对话、Storytel Books、Pulse。
- Portal v4 <https://portal.app/campfire/portal-v4> — Circadian Flow、Environment Control、动态/静态画面、Guest Pass、Open Access、Community Fund。
- Portal 定价 <https://portal.app/campfire/pricing-realigned> — $5.99 / $29.99 / $99.99 与按国家调价。
- 潮汐 App Store（中国区）<https://apps.apple.com/cn/app/id1077776989> — 5.16.0 节律曲线、iOS 27 适配、Plus ¥18 / ¥198、声音卡 ¥8。
- 小宇宙版本记录 <https://mergeek.com/show_v2/latest/eg5j9nPQvxAKwdDE/versions> — 3.7.x 与近期更新条目。
- Day One Mac 发布说明 <https://dayoneapp.com/guides/release-notes/mac-release-notes/> — MCP 按日记本授权、Apple Journal 导入、Gold / Silver、Command-K。
- Day One iOS 发布说明 <https://dayoneapp.com/guides/release-notes/ios-release-notes/> — 2026.25 设置重组与 Journaling Suggestions。
- Apple Journal iOS 27（9to5Mac，2026-06-11）<https://9to5mac.com/2026/06/11/heres-everything-new-for-journal-in-ios-27/> — 动态写作提示、连续天数切换、同步状态、附件上限、时间戳。
- Apple Books iOS 27.2（9to5Mac，2026-10-06）<https://9to5mac.com/2026/10/06/ios-27-2-gives-apple-books-new-design-updates-as-iphone-duo-nears/> — 进度条、书签移出菜单、按钮位置。
- Apple Books 数字朗读（官方）<https://itunespartner.apple.com/books/support/46-digital-narration> — 仅英文 / 可重排 / 非公版 / 须在售。
- iA Writer 版本史 <https://ia.net/writer/support/help/version-history/apple> — 8.3 全本地 Style Check（含中文、AI 措辞）、8.2 / 8.0 / 7.x。
- Obsidian Changelog <https://obsidian.md/changelog/>、桌面 1.16 <https://obsidian.md/changelog/2026-12-22-desktop-v1.16.2/> — 原生移动界面、Quick / Voice Capture、扫描与手绘、日期选择器、标签重命名。
- Linear 设计长文（2026-03-12）<https://linear.app/now/behind-the-latest-design-refresh> — 两条降噪原则、暖灰、自评标准。
- Arc 告别页 <https://arc.net/>、Arc Sunset FAQ <https://resources.arc.net/hc/en-us/articles/44413577819159-Arc-Sunset-Frequently-Asked-Questions> — 2026-12-22 关停与迁移。
- Google · Immersive Audio Overviews（2026-12-16）<https://blog.google/innovation-and-ai/products/gemini-notebook/immersive-audio-overviews-gemini-notebook/>；质量升级（2026-12-09）<https://blog.google/innovation-and-ai/products/gemini-notebook/better-quality-speed-gemini-notebook/>
- ElevenReader 定价 <https://elevenreader.io/pricing>、v4 发布 <https://elevenreader.io/blog/introducing-elevenreader-v4>、20 万有声书 <https://elevenlabs.io/blog/elevenreader-launches-premium-audiobooks>
- 微信读书 AI 问书服务条款（2026-12-02 生效）<https://weread.qq.com/policy?type=ai_book>；App Store 版本记录 <https://apps.apple.com/hk/app/%E5%BE%AE%E4%BF%A1%E8%AF%BB%E4%B9%A6/id952059546>
- 中国出版传媒商报 · 第十二届数字阅读年会（2026-04-21）<https://www.cbbr.com.cn/contents/499/108275.html> — 789.37 亿元、6.89 亿用户、条例与活动周、番茄「读听看」与识典古籍。
- reMarkable 3.29 <https://support.remarkable.com/articles/Knowledge/Software-Release-3-29>；Supernote Manta & Nomad Changelog <https://support.supernote.com/changelog-for-manta-and-nomad>
- Calm 涨价公告（2026-02-10）<https://support.calm.com/hc/en-us/articles/37467219653915-Calm-App-Pricing-Update>；Endel Candle <https://us.candle.endel.io/>
- Literal Changelog <https://literal.club/changelog>、Clubs 下线 <https://literal.club/changelog/clubs-are-being-reworked>

**降权 / 未采用**

- GrowApp.Now（Endel / Calm 逐月付费墙追踪）：无一手截图，仅作「付费墙反复变动」的旁证，价格档不采信。
- Muzer、apppricer、subbuddy、fruitpunch、360-reader、templacity、ereadersforum 论坛帖、readerpilot、goodereader、geeky-gadgets、gotechtor、techbetweenthelines、macobserver、Medium 文章：二手转述；仅在无官方源时作为线索，且已在正文标注置信度。
- Moonvale（Loóna 替代品指南）：竞品自述，仅作线索。
- Bookends 横评：作者是竞品，但价格与功能均声明逐项对照商店页（核对日 2026-11-15），故保留为「中」置信度。
- AppInsider / Mergeek / 七麦 / 应用宝 / AppChina：版本与排名聚合，版本号可信、收入与下载量不可信。
- 野村 / Winter Research App 追踪、腾讯新闻「番茄系」、商擎科技：行业分析，与本专题弱相关，未引用数字。
- bbs.hk0.cc 的「潮汐 Tide 版本更新日志」：同名不同产品（自建社区应用），已排除。
