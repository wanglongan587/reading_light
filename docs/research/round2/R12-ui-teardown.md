# R12 · 竞品与标杆的界面/交互逐屏拆解（阅读 / 治愈 / 电台 / 设计标杆）

> 轮次：Round 2（增量）｜专题：界面长什么样、交互是什么｜撰写：researcher subagent
> 口径：**本报告只做「界面结构与交互」层面的逐屏拆解**，不重复 `docs/research/01..09` 已有的定位、定价、功能清单结论。
> 证据分级：**官方文档**（产品方帮助页/支持页）＞ **一手源码**（开源仓库）＞ **评测**（媒体长文、设计拆解文章）＞ **第三方逆向整理**（社区 DESIGN.md，数值标注为 approximate）＞ **社区反馈** ＞ **推断**。
> ⚠️ 重要限制：本次大量结构化数值来自 UI Skillbook 的社区 DESIGN.md 库（含若干 MIT 仓库转录）。这些文件自述「independent summary / values are approximate / not affiliated」，**不是官方设计规范**，其中部分数值可能由自动抽取或模型重建得到。凡本报告引用其数值处，一律标「第三方逆向整理」并给「中」置信度；**落地前必须用真实截图或真机复测核对**。凡本轮未取到证据的，明确写「未核实」，不做补全。

---

## 摘要（5 条可执行结论）

1. **阅读器正文页的行业共识已经收敛为「零常驻控件 + 中心点按唤出 + 底部 Aa 面板」**，差异只在唤出后的信息量：Kindle/Apple Books/Kobo 把「字体·字号·行距·页边·主题色板·亮度」六项放在同一个底部面板里（Kobo 官方帮助页逐项列出）。微光 DESIGN.md 的「上缘工具 + 下缘操作 + 排版调音台」结构与之一致，**缺的是面板内部的分区规格与主题色板（swatch）选中态**——建议直接按本报告 §规格表补齐。
2. **「跳转后如何回到原处」是本轮最有价值、也是微光当前规格里的空白**：Readest 在 TOC/搜索/书签/进度条跳转后，在页面底部显示 **15 秒「Go Back（写明来自哪一章）」，点后变「Go Forward」，旁边 × 可关**；Apple Books 则用常驻的左上「返回上一页码」+ 右上「前进」双按钮（TidBITS 详述）。前者更克制，**建议采用 Readest 的 15 秒临时条**（零常驻 chrome，符合微光「静止可见项 ≤4」预算）。
3. **书架页的「进度可视化」有三种成熟形态，微光必须选一种而不是叠加**：Kindle 在每张封面底边压一条 3pt 橙色进度条；Goodreads/微信读书用行内百分比文字；Readest 用「章节进度 + 全书进度 + 剩余时间」双指示。**注意 DESIGN.md §3.1 明确写「封面无覆盖物」——Kindle 式封面进度条与现规格直接冲突**，建议改用「书脊色标 / 封面下方一行文字进度」。
4. **播放/电台页的差异化不在封面大小，而在「效果行（effect row）」**：Overcast 把 Smart Speed / Voice Boost / 倍速 / 收藏做成播放页第一等开关（并显示「已节省 X 小时」）；Pocket Casts 把 Up Next / 倍速 / Trim Silence / 收藏 / Effects 做成 chip 行；小宇宙用「后退 15s / 前进 30s」的不对称步长 + 时间戳点赞进度条。微光电台目前是「底部 FM 调频带 + 右侧控制台」，**建议补一条 4–6 个能力位 chip 行（含秒数标注的 ±15s）**，并保持「能力位驱动 UI」（直播不给 seek）。
5. **治愈类产品的「安静」是靠可量化的节奏参数实现的，不是靠滤镜**：Calm 用 20pt 边距 / 32pt 分区间距 / 1.55 正文行高 / 500–600ms 交叉溶解（不做滑动）/ 玻璃卡 `rgba(255,255,255,0.08)`+20pt blur；Headspace 用 **零阴影** + 32px pill 按钮 + 48px 按钮高 + 暖米色 `#f9f4f2` 打底 + 唯一蓝色 CTA。**微光禁止发光玻璃堆叠，因此只借「边距/分区间距/交叉溶解而非滑动/单一强调色」这四类节奏参数，不借材质。**

---

## 关键发现

### A. 阅读类

#### A1 Apple Books（iOS 16+ 阅读器 / macOS）
- **首屏布局**：阅读器进入后**没有任何常驻工具栏**；全部控件收进**右下角一个「阅读菜单」按钮**（可在 设置 > Books 里改到左侧）。唤出菜单后顶部出现「本章剩余页数」细进度，底部出现「第 X 页 / 共 Y 页」，**两者都压在正文上、置于灰底气泡里**。
- **关键控件与位置**：阅读菜单项为 Contents（显示当前进度，点开目录）、Search Book、Themes & Settings、Share、Lock Orientation、Bookmark、Position Indicator（滚动模式下右侧可拖动进度滑块）。右上角常驻 **X** 返回书库（iOS 15 的返回按钮已取消）。
- **核心交互**：默认**垂直滚动**（拟物翻页动画已移除，可在 Themes & Settings 里改回横向翻页）；**双击屏幕 = 加/删书签**（TidBITS 作者明确抱怨容易误触）；用目录/书签/进度条跳转后，左上出现「返回上一页码」按钮，回退后右侧出现「前进」按钮，等价于浏览器的后退/前进但显示页码。
- **配色与字体**：六套预设主题（字体+字号+底色+背景打包），**背景色只能靠主题改**；顶部小 A / 大 A 调字号；第二个按钮切换滚动/翻页；最右按钮手动切 Light/Dark，另有 Match Device 与 **Match Surroundings（用环境光传感器自动调亮暗）**；Options 里选字体、开粗体；Accessibility & Layout 打开 Customize 后可调**行距、字距、词距、两端对齐、多栏**。
- **值得抄**：主题打包（字体+字号+底色一起切）+ 环境光随动 + 行距/字距/词距三项独立调节。
- **不要抄**：进度指示压在正文上（可读性差）；双击加书签的误触；六个主题之外无法单独改背景色。
- **来源**：[TidBITS](https://tidbits.com/2022/10/03/apples-books-ios-16/) ｜ [MacStories iOS 16 Review](https://www.macstories.net/stories/ios-16-the-macstories-review/10/) ｜ [Apple 支持：Mac 上更改书籍外观](https://support.apple.com/guide/books/change-a-books-appearance-ibks8923126d/mac)（本轮 429 未取到正文，仅搜索摘要）｜ 证据类型：**评测（媒体长文，一手截图描述）** ｜ 置信度：**中高**（iOS 侧细节充分；macOS 侧本轮未核验）

#### A2 Kindle（iOS / 桌面）
- **首屏布局**：阅读页 = 纸。打开书时导航、状态栏、工具栏 **250ms 淡出**，只剩一栏正文 + 底部极淡的「38% · 本章剩余 14 分钟」；**点屏幕中心唤回 chrome（200ms 淡入），点左右边缘或滑动翻页**。
- **关键控件与位置**：唤出后顶部栏左侧返回、右侧书内搜索/书签/X-Ray/目录；底部拉起 **Aa 排版面板**（12pt 顶部圆角、随主题着色），行结构为 **字体 / 字号（− Aa +）/ 行距 / 页边距 / 方向**，加一行**五个 30pt 圆形主题色板**（White / Sepia / Green / Dark / Black），选中者 **2pt 橙色环 + 2pt 外偏移**；面板内还有亮度滑块与「跟随系统」开关。
- **核心交互**：翻页动效可选 slide 或 curl；划词浮层含 **4 个高亮色片 + Note / Lookup（词典·X-Ray·Wikipedia 分页）/ Translate / Search / Share**；同步提示用非模态横幅「你在 38%，同步到最远位置 62%？」。
- **配色与字体**：默认 Sepia 纸 `#FBF0D9` + 暖墨 `#5F4B32`；正文阅读衬线（Bookerly，第三方以 Bitter 类比）约 **15.5pt / 行高 1.72 / 两端对齐 + 连字符**；chrome 为近黑 `#1A1A1A` + Amazon Ember，**唯一强调色 Amazon Orange `#FF9900`**（CTA、进度填充、主题选中环、选中 tab）。
- **书架页**：3 列封面网格、14pt 间距；**每张封面底边压一条 3pt 橙色进度条**；封面下 11pt 显示百分比 + 作者；长按出快捷操作。
- **值得抄**：Aa 面板六分区 + 主题色板选中环；页脚「百分比 + 本章剩余时间」双信息；阅读面完全平面（无卡片/边框/阴影）。
- **不要抄**：封面压进度条（与微光「封面无覆盖物」冲突）；阅读主题与系统暗色解耦带来的两套外观（微光要求书架/纸张/面板/夜间同色温）。
- **来源**：[UI Skillbook · Kindle（社区 DESIGN.md，MIT 转录）](https://www.uiskillbook.com/design-md/kindle) ｜ [Amazon 官方：无障碍阅读选项（Aa 菜单位置）](https://www.amazon.com/gp/help/customer/display.html?nodeId=TABlJ4ot69emTO8jJG) ｜ [Ebook Friendly：Kindle iOS 菜单改版](https://ebookfriendly.com/amazon-kindle-ios-app-revamped-menu-february-2020/) ｜ 证据类型：**第三方逆向整理 + 官方帮助页 + 评测** ｜ 置信度：**中**（色值/字号为社区近似值，需真机复核）

#### A3 微信读书
- **首屏（阅读 tab）**：顶部「本周阅读数据看板」+「最近在读书籍」，下方是兴趣/好友在读推荐流；**页面头部下拉进入「二楼」促销页**。
- **书架页**：头部 = 搜索框（滚动播放热门书名）+「添加」（支持从电脑/iCloud/微信导入）；TAB 栏为 **默认 / 更新 / 进度 / 购买 / 分类**；「书单」与「书架」同权重；书可分组、移除、下载。
- **阅读器页**：进入后若「未加入书架」会强提醒；可切「听书模式」；工具含目录、笔记、划线、**可拖动进度**、自动阅读；背景与字体分免费/会员两档（特殊皮肤与字体为会员权益）；更多里还有私密阅读、隐藏想法。
- **尾页 / 结束页**：读完自动生成海报、推荐相似书、关联「小圈子」——把收束时刻导向社交与下一本书。
- **值得抄**：书架的多维度 TAB（更新/进度/购买/分类）在藏书多后是刚需；「私密阅读」「隐藏想法」的隐私开关。
- **不要抄**：首屏数据看板 + 推荐流 + 二楼促销；完读即社交传播；会员分层锁字体与皮肤（微光要求排版参数可迁移、不做变现侵入）。
- **来源**：[优设网：微信读书产品设计策略推导（80 页拆解）](https://www.uisdc.com/wechat-read-design) ｜ [优设网：书架取书翻书的拟物交互](https://www.uisdc.com/hunter/0221406473.html) ｜ [站酷：从视觉交互角度浅析微信读书](https://www.zcool.com.cn/article/ZOTczMTg4.html) ｜ 证据类型：**评测（设计拆解，含截图）** ｜ 置信度：**中高**（版本为 2022 年 V6.2.2，**当前版本布局未核实**）

#### A4 网易蜗牛读书 ｜ A5 豆瓣阅读 ｜ A6 多看阅读 ｜ A7 掌阅
- **本轮未新增界面级证据**。`docs/research/09-chinese-reading-apps.md` 已记录：豆瓣近期补上自动翻页、空行压缩、段距调节；多看以「编辑精排」为身份（方正字体、牛皮纸背景）；掌阅主打本地导入、自定义背景字体与 20 种音色。
- **可确认的界面结论（来自 09 报告转述，非本轮一手核验）**：这四家的阅读器都是「净页—点中部呼出—二级面板」结构；差异主要在**排版可调项的粒度**（豆瓣：空行压缩/段距；多看：字体与纸色；掌阅：背景+字体+音色）。
- **值得抄**：豆瓣的「空行压缩 / 段距」两项独立调节（中文电子书里极少见，但对古籍与网文都重要）；掌阅把「本地导入」当一等入口。
- **不要抄**：蜗牛分享书摘自动附个人二维码；掌阅「纯净无广告」宣称与开屏广告评论冲突；多看 5.9.2 删字体（排版参数必须是可迁移的身体记忆）。
- **来源**：[09 报告](E:/reading_light/docs/research/09-chinese-reading-apps.md) ｜ [豆瓣阅读 App Store](https://apps.apple.com/cn/app/id560068813) ｜ [多看 App Store](https://apps.apple.com/cn/app/id517850153) ｜ [掌阅 App Store](https://apps.apple.com/cn/app/id463150061) ｜ [网易蜗牛读书 App Store](https://apps.apple.com/cn/app/id1127249355) ｜ 证据类型：**二手转述 + 商店页（本轮未逐页核验）** ｜ 置信度：**低**；**具体控件位置/尺寸：未核实**

#### A8 Readwise Reader
- **结构**：阅读时把每条高亮落进文章旁的 **Notebook**，AI 助手是 Notebook 里与笔记并列的一个 tab（阅读与笔记同屏）。
- **已知交互**（来自评测与官方营销页描述）：长文视图隐藏动作栏；主题系统成体系；AI 回答附逐段出处并可跳回原文。
- **本轮未取到**：侧栏宽度、工具栏具体分区、主题色值、字号阶梯——**未核实**。
- **值得抄**：「出处可跳回原文」作为 AI 的默认形态；Notebook 与正文同屏而不是弹层。
- **不要抄**：功能密度默认铺开（评测普遍批评其界面比 Matter 拥挤：同屏文章数明显更少）。
- **来源**：[grayn 逐屏拆解（需登录才能看全）](https://www.grayn.app/products/readwise-reader) ｜ [The Sweet Setup：Matter vs Readwise Reader](https://thesweetsetup.com/is-matter-or-readwise-reader-the-read-later-app-for-you/) ｜ [Blake Crosley：Readwise Reader 设计语言](https://blakecrosley.com/guides/design/readwise-reader) ｜ 证据类型：**评测 + 第三方拆解（付费墙）** ｜ 置信度：**低-中**

#### A9 Matter
- **首屏**：打开即 **Queue（待读队列）**，不是发现流；底栏三 tab，其中一个专给个人主页。
- **队列行信息**：每条显示**预计阅读时长、已读百分比、批注数量**；可按文章长度/加入时间等排序；右滑归档。
- **阅读页**：极简——**作者在最上方，其后是标题**，一个播放按钮启动 AI 朗读；播放时**底部滑出 mini player**，点击展开为全屏播放器。
- **排版设置**：明暗主题、直接读取系统亮度、**8 档字号 / 6 种字体 / 3 档行距**（评测原话：选择不多但够用）；单栏版式贴合 iPhone 屏宽。
- **值得抄**：队列行「时长 + 百分比 + 批注数」三件套（比封面更能驱动「现在读哪篇」）；阅读页「作者在上、标题在下」的署名顺序。
- **不要抄**：把发现流做成与队列并列的一级 tab；iPad 版布局被评测点名不如 iPhone/Mac。
- **来源**：[MacStories：Matter 评测](https://www.macstories.net/reviews/matter-a-fresh-take-on-read-later-apps/) ｜ [The Sweet Setup：Apps We're Trying — Matter](https://thesweetsetup.com/apps-were-trying-matter/) ｜ [Fueled：Matter 交互拆解](https://fueled.com/blog/matter-goat-reader-apps/) ｜ 证据类型：**评测** ｜ 置信度：**中**

#### A10 Kobo（iOS / Android / eReader）
- **阅读菜单唤出方式**：**点屏幕中央唤出 Reading menu**，其中含 Back、屏幕方向锁、ComfortLight（亮度）、**Font 图标**等。
- **Reading Settings 分区（官方逐项）**：**Tone**（页面颜色 + 屏幕亮度）、**Font**（字号与字体）、**Margins**、**Line Spacing**、**Alignment**、**Page Transition**（翻页动画样式）、**Lock Orientation**；面板可向下滚动看更多项。
- **新版 iOS 4.0（2025-08 官方博客）**：官方描述为「全新设计，fresh、clean、把阅读放在第一位」，但**本轮未取到具体布局描述**。
- **值得抄**：把「页面颜色 + 亮度」合成一个 Tone 控件（减少一个滑块）；翻页动画样式作为可选项而不是默认拟物。
- **不要抄**：eReader 与手机 App 两套设置路径（微光应保持一套）。
- **来源**：[Kobo 官方帮助：Reading Settings 全部项](https://help.kobo.com/hc/en-us/articles/360017865293-Adjust-page-margins-line-spacing-and-more-on-the-Kobo-Books-app-iOS-Android) ｜ [Kobo 官方帮助：Reading Menu 图标说明](https://help.kobo.com/hc/en-us/articles/360020494854-About-the-Kobo-eReader-Reading-Menu) ｜ [Kobo 博客：2025 夏季更新（iOS 4.0）](https://www.kobo.com/blog/kobos-summer-2025-update-on-new-features-and-fixes) ｜ 证据类型：**官方文档** ｜ 置信度：**高**（设置项清单）；**新版首屏布局：未核实**

#### A11 Readest（开源，桌面三平台 + 移动 + Web）
- **阅读页结构（官方文档，最完整的一份）**：**点/单击页面中心切换工具栏**。上工具栏 = 侧栏按钮、书库按钮、书签、翻译开关、**快速高亮**、书名、**Instant Draw（页面手写）**、Notebook 开关、View 菜单。下工具栏 = **章节进度、页/时间信息、TTS 开关**。
- **侧栏（`S`）**：目录 / 书签 / 笔记 / 书内搜索四 tab；目录里当前章节高亮，并在其下显示一行 **Current position（当前页）**，每条目自带页码，长标题换行不截断；键盘可完整操作（Tab 落到当前章，↑↓ Home/End，→ 展开并进入，← 折叠并退出，Enter 跳转）。
- **Notebook（`N`）**：本书专属写作页（自动保存，显示 Saving…/Saved）+ Dictionary tab（保留最近一次查词）+ 开启后有 AI 与 **X-Ray** tab；桌面/平板可 **Pin Notebook** 常驻在正文右侧。
- **跳转回退**：从 TOC / 搜索结果 / 书签 / 笔记 / 脚注 / 页码框 / 进度条跳转后，**页面底部出现「Go Back」按钮并写明来自哪一章，持续 15 秒**；点击后变「Go Forward」；旁边 × 关闭。连续浏览搜索结果时，「回到原处」始终指向最初阅读位置。
- **进度显示**：默认页码；可在 设置 → Layout → Header & Footer 改为**百分比**或**Reference Pages（取自书自身页表）**；可开 **Progress Bar**（常驻进度条，每个章节边界一个刻度，e-ink 上自动加对比）；拖动进度滑块时旁边标签**预览目标页内容**。
- **稳定页码**：Stable Page Numbers 默认开——页码跟随书籍长度而非设备屏数，同一文本在不同设备页码一致（可能多屏同号）；关闭后按本设备屏数计。
- **选区工具条**：默认 8 个动作（复制/高亮/批注/搜索/词典/翻译/朗读/校对），下方一行是**三种样式（高亮/下划线/波浪线）× 五个默认色（可自定义）**；**工具条可自定义**（拖入拖出、重排，含 Copy Link、Context Dictionary、X-Ray、Add to Vocabulary、Share as QR Code、Quote Card）。键盘可扩展选区（Shift+←/→ 逐字，加 Ctrl/Opt 逐词），分页模式下选区越过页边会自动翻页。
- **书签**：页面右上出现 ribbon；触屏可**下拉页面加书签、再下拉移除**（有提示语，滚动手势从顶边开始时不拦截以免挡住系统通知栏）。
- **引用卡（Quote Card）**：四档布局（Classic / Centered / Cover / Page）× 四档配色（Paper / Night / Sepia / Reader Theme）× 两档字体（Serif / Sans，取自阅读设置）× 四档形状（Fit / 4:5 / 1:1 / 16:9）。
- **值得抄（本轮最高价值）**：15 秒 Go Back 条；目录里的 Current position 行；进度滑块拖动时预览目标页；Stable Page Numbers 的思路（与微光 Locator 演进同向）；引用卡的四维参数矩阵；Pin Notebook 与正文并排。
- **不要抄**：选区工具条可自定义（微光第一阶只允许三组，开放自定义会破坏「划词只给下一步」）；8 个默认选区动作对治愈定位过密。
- **来源**：[Readest 官方文档 · Reading](https://readest.com/docs/reading) ｜ [GitHub 仓库](https://github.com/readest/readest/) ｜ 证据类型：**官方文档 + 一手源码** ｜ 置信度：**高**（AGPL-3.0，**只可借鉴交互，不可复用代码**）

#### A12 Fable ｜ A13 Literal
- **Fable**：社交阅读/读书会；书架、阅读进度、club 空间、讨论串；引导含头像上传、阅读目标（预填 12 本，可跳过）、书籍搜索。**具体屏内布局：未核实**（仅截图索引站描述）。
- **Literal**：2026-05 官方 changelog 记录「书籍页重做」——**封面回到预期位置、好友阅读状态紧邻封面、新增 discovery chain（书如何在你的人际网络里传播：谁推荐、谁读过、谁在读），购买链接收拢为单一「Where to find this book」区块**；官方自述旧版「像一堆 widget」。
- **值得抄**：Literal 的 discovery chain 是一种**不制造排行榜**的社交表达（只呈现传播路径，不呈现名次）。
- **不要抄**：Fable 的阅读目标与徽章（微光明确禁打卡/排行/编号）。
- **来源**：[Literal 官方 changelog](https://literal.club/changelog/book-pages-redesigned) ｜ [Literal 官网](https://literal.club/) ｜ [Fable 截图索引](https://www.mobileappdesign.io/apps/fable-books-tv) ｜ 证据类型：**官方博客 + 第三方截图库** ｜ 置信度：**中**（Literal）/ **低**（Fable）

---

### B. 平静 / 治愈类

#### B1 Calm
- **首屏**：全屏纵向渐变（顶 `#2A6FD6` → 中 `#1A4A8F` → 底 `#0B1E3F`，「黄昏而非纯黑」）；顶部浮空栏（头像/问候、连续天数火苗、设置），内容从其下滚过；底部 5 tab（Home / Sleep / Meditate / Music / More）。
- **首屏锚点**：**Daily Calm hero 卡**（约 220pt 高，满宽，20pt 圆角，满版自然摄影 + `#091830` 自下而上渐变压暗），左下叠「DAILY CALM」12pt 大写标签 + 衬线标题 + 「Today · 10 min」，右侧 44pt 圆形玻璃播放钮。
- **卡片与行**：玻璃卡 `rgba(255,255,255,0.08)` + 20pt backdrop blur + 1pt `rgba(255,255,255,0.12)` 描边 + 20pt 圆角；横向货架 160pt 瓦片、14pt 间距、右侧露半张；Sleep Story 列表行 76pt（56pt 圆角缩略图 + 标题/朗读者 + 时长 + 下载图标）。
- **播放器**：满屏场景照 + 压暗；居中衬线标题 + 朗读者；**围绕 64pt 播放键的圆形进度弧**（轨道 `rgba(255,255,255,0.16)` 3pt，进度 `#2A6FD6` 3pt）；下方玻璃图标行（背景声、定时、收藏，图标间距 28pt）；「剩余 X 分钟」13pt。
- **排版**：标题 **Lora**（衬线，30pt 问候 / 26pt 屏题 / 24pt hero / 19pt 卡题），正文与 UI **Inter**（17pt/1.55 行高）；计时器用 Inter **300** 细体 44pt。
- **动效**：**交叉溶解 500–600ms，绝不硬滑**；卡片点按 scale 0.97（250ms）；呼吸泡 4-7-8 循环（120pt→220pt 4s 吸、停 7s、8s 呼）；hero 图随滚动 ~8pt 视差。
- **值得抄**：20pt 边距 + 32pt 分区间距 + 1.55 行高；转场用溶解而非滑动；「剩余 X 分钟」这种不带绩效感的进度文案；错误用低饱和玫瑰色而非红。
- **不要抄**：玻璃卡 + 发光（微光明令禁止）；连续天数火苗（绩效化激励）。
- **来源**：[UI Skillbook · Calm](https://www.uiskillbook.com/design-md/calm) ｜ [UI Lane：Calm 24 屏实机拆解](http://www.uilane.com/apps/calm/) ｜ [Botsi：Calm 引导流拆解](https://www.botsi.com/resources/flows/apps/calm) ｜ 证据类型：**第三方逆向整理 + 实机拆解** ｜ 置信度：**中**

#### B2 Headspace
- **基调**：暖米色 `#f9f4f2` 打底（拒绝「临床白」），标题暖炭黑 `#2d2c2b`、正文灰 `#4b4c4d`（**正文不用纯黑**）；**唯一饱和行动色 Headspace Blue `#0061ef` 只给主 CTA**；情绪色由橙色系（`#ff7300` / `#ffa500` / `#ffce00`）承担。
- **几何**：按钮 32px pill（高 48px，主 CTA hero 62px），卡片 24px 圆角，播放控件为 48px 圆；**全站无阴影**（实测 `box-shadow: none`），分组靠暖色 tint 与色块。
- **排版**：单一自研字体 Headspace Apercu（Colophon 定制），**所有标题 700**，负字距随字号收紧（64px → −1.92px；48px → −1.44px）；正文 16px/1.15、导语 18px/500。
- **动效**：140ms（悬停/按压）/ 240ms（卡片·面板）/ 360ms（页面级）；ease-enter `cubic-bezier(0.2,0.6,0.25,1)`、ease-gentle `cubic-bezier(0.4,0,0.2,1)`；呼吸泡慢周期；`prefers-reduced-motion` 下全部即时。
- **空态/错误**：空态 = 暖米色上一句友好文案 + 一个蓝色 CTA；错误 = 平实语言 + 下一步，**不写「Something went wrong」**；骨架屏用最终尺寸的米色块、平脉冲（无高光扫过）。
- **值得抄**：空态/错误/骨架的**文案与形态规范**（微光 DESIGN.md 只规定了空态内容，没规定语气与骨架形态）；零阴影的分组方式；「一个蓝色只做一件事」。
- **不要抄**：橙色标签 `#ff7300` 上的白字实测 **2.73:1，不达 AA**（该 DESIGN.md 自述为已知缺口）——微光必须守住 4.5:1 门槛。
- **来源**：[UI Skillbook · Headspace（社区文件，含 2026-06-17 实测标注）](https://www.iskillbook.com/design-md/headspace) → 实际地址 [https://www.uiskillbook.com/design-md/headspace](https://www.uiskillbook.com/design-md/headspace) ｜ [Headspace 品牌指南 · UI](https://live.standards.site/headspace/ui) ｜ [Italic Studio 2024 改版案例](https://italic-studio.com/projects/headspace-rebrand/) ｜ 证据类型：**第三方逆向整理（含实测）+ 官方品牌指南 + 设计工作室案例** ｜ 置信度：**中**

#### B3 Tide 潮汐
- **首屏（早期版本，2017 体验报告）**：极简——背景图 + 主题名 + 主题音乐 + 番茄时长设定 + 开始按钮；左上/右上为设置与统计图标，底部统计入口；**开始专注按钮居中**，点击后进入时长选择（5–120 分钟），**1 秒后自动确认**；五种主题共用同一张背景图、只换蒙板。
- **交互**：主要靠左右滑动切换主题；「沉浸模式」——退到后台几秒即判定本轮失败。
- **2025-09 iOS 26 适配（少数派，作者为利益相关方）**：首页空间与 Liquid Glass 按钮结合，声音空间（海浪、海洋）配通透按钮。
- **值得抄**：**时长选择后 1 秒自动确认**（零确认弹窗）；多主题共用一张背景、只换蒙板（低成本换肤）；首页只有一个主按钮。
- **不要抄**：退后台即失败的惩罚式机制。
- **来源**：[简书：潮汐产品体验报告](https://api3.jianshu.io/p/26169c9677f5) ｜ [人人都是产品经理：潮汐产品分析](https://www.woshipm.com/evaluating/4682231.html) ｜ [少数派：潮汐 × Liquid Glass](https://sspai.com/post/102464) ｜ 证据类型：**评测（较旧）+ 社区反馈** ｜ 置信度：**中低**（版本为 1.6.2/3.9.2，**当前首页未核实**）

#### B4 Forest
- **首屏**：**只有一个主操作**——中央圆形图标内放当前树苗，**圆环上有一个可拖动按钮，顺时针拖动设定时长**（10–120 分钟）；**拖动时中间的植物随时间变长而变大**（时间越长树越大越好看）。其余功能全在抽屉式二级菜单里。
- **结构**：首页 / 设置 / 开始种树 / 森林 / 时间历程 / 项目标签 / 好友 / 成就 / 商店 / 种植真树 / 消息，共 11 模块但只有一级抽屉。
- **核心交互**：切走 App 或停止计时 → 树苗枯萎且**永久留在个人森林里**；离开时不是立刻判死，而是先提醒「快回来」；成功则得树与金币，金币购买新植物或环境音。
- **值得抄**：**把「时长」做成一个可拖动的环形控件，并且让控件本身展示结果（树的大小）**——比滑块 + 数字更有仪式感；首页只有一个按钮、其余全收抽屉。
- **不要抄**：失败留痕（枯树永久留存）与金币/商店/成就体系——与微光「不制造负债」原则冲突。
- **来源**：[人人都是产品经理：Forest 产品分析](https://www.woshipm.com/evaluating/1053804.html) ｜ [人人都是产品经理：Forest 体验分析（v4.67）](https://www.woshipm.com/evaluating/5769925.html) ｜ [IXD@Pratt：Forest 设计评论](https://ixd.prattsi.org/2022/09/design-critique-forest-ios-app/) ｜ 证据类型：**评测** ｜ 置信度：**中**

#### B5 Loóna ｜ B6 Portal ｜ B9 小睡眠 ｜ B10 蜗牛睡眠
- **Loóna**：本轮检索未取到可核验的界面资料 → **未核实**（不编造）。
- **Portal**：03 报告已记录能力面（12K 动态自然影像、头动追踪空间音频、智能灯、可混入音乐/播客/有声书、Sleep timer、离线、Dynamic Type）；**具体屏内布局：未核实**。
- **小睡眠 / 蜗牛睡眠**：本轮搜索被限流未取回 → **未核实**。
- **来源**：[03 报告](E:/reading_light/docs/research/03-radio-audiobook-ux.md) ｜ [Portal 官网](https://www.portal.app/) ｜ 证据类型：**二手转述 + 官网** ｜ 置信度：**低**

#### B7 Endel
- **定位与界面气质**：极简、抽象、几乎无 chrome；生成式视觉随音频响应；模式选择极少（Focus / Relax / Sleep 等）；界面意图是「退到背景里」。
- **本轮未取到**：具体控件位置、尺寸、色值 → **未核实**（仅有第三方截图索引站的文字描述）。
- **值得抄（概念层）**：模式选择极少 + 视觉由音频驱动 + 界面主动退场。
- **来源**：[dezzayn：Endel 界面描述](https://dezzayn.com/apps/endel) ｜ [ScreensDesign：Endel 屏拆解](https://screensdesign.com/showcase/endel-focus-sleep-sounds) ｜ [Daily Design Challenge：Endel UI 视频拆解](https://dailydesignchallenge.com/breakdowns/endel/) ｜ 证据类型：**第三方截图库 + 视频拆解（未观看）** ｜ 置信度：**低**

#### B8 Calm 的定时/渐弱（与 03 报告交叉）
- 03 报告已核实：Calm 的 **Music timer 与 Scene timer 分开**；Sleep Story 本身无独立定时，靠「Play sounds outside the app」控制故事结束后的背景声时长。
- **值得抄**：把「内容定时」与「环境声定时」拆成两个计时器——微光的「静读计时 + 声景渐弱」可以采用同样分层。
- **来源**：[03 报告](E:/reading_light/docs/research/03-radio-audiobook-ux.md) ｜ 证据类型：**官方帮助页（经 03 报告转述）** ｜ 置信度：**中高**

---

### C. 电台 / 播客类

#### C1 小宇宙
- **首页结构**：顶部操作区（搜索框 + 登录；分类入口 19 类；右侧「小宇宙」图标点击只有动效反馈、点底部「发现」刷新时它会跟着转）→ 中间展示区（个性化推荐）→ 底部操作区（**底部播放器**，点击播放当前节目或展开过往收听列表）。
- **界面巧思**：顶部用透明度渐变外露用户获得的贴纸；「TA 们的喜欢」模块把精华留言做成卡片，右上角图标按内容类型变化（爱心/灯泡/书籍/拳头/星球/笑脸/五角星/胶片/音符/啤酒花），像素风；「TA 们开始创作的新播客」是**满屏 36 个节目可自由拖动**的探索页；「播客寻宝」每天 5 个、**一屏一个**、滑到底出现推荐时间轴；长按生词可应用内查词典。
- **播放页**：左上角「**N 人在听**」；右侧点赞按钮——**点赞即在进度条当前时间段留下可视化标记，柱子越高代表该片段点赞越多**（进度条 = 定位 + 热度可视化）；**同时显示一大一小两个封面**（大 = 单集封面，右下小 = 栏目封面，可点开）；**整个播放页按节目主色做色彩适配，而底部播放控件保持品牌蓝不变**；点击左下「感叹号」触发赞赏；节目公告可全屏动画展开并可拖拽消失。
- **评论**：时间点 + 文本的评论，**点击评论直接跳到该时间点播放**；底部悬浮「看看这个点的评论」筛选当前时间点评论；主播可语音回复；输入框右侧同步显示当前播放时间。
- **步长**：**后退 15s / 前进 30s**（文中给出的理由：快进用于跳过冗余、开场 3 分钟内高频；快退用于精准重听）——注意文中引用的「68%/79%/4%/32%」等数据未标注可核验出处，**按未核实处理**。
- **值得抄**：进度条承载第二信息（不新增控件）；「N 人在听」这种**弱陪伴**表达；播放页随节目取色但**控件保持品牌色**；一屏一个的「寻宝」浏览节奏。
- **不要抄**：贴纸/成就/赞赏/商务合作条；把「在听人数」做成社交压力。
- **来源**：[优设网：小宇宙设计体验拆解（2025-04）](https://www.uisdc.com/xiaoyuzhou) ｜ [优设网：进度条与点赞结合](https://www.uisdc.com/hunter/0221376869.html) ｜ [优设网：双封面](https://www.uisdc.com/hunter/0221400300.html) ｜ [少数派：小宇宙体验报告](https://sspai.com/post/59722) ｜ 证据类型：**评测（设计团队自述细节 + 截图）** ｜ 置信度：**中高**

#### C2 网易云音乐（播客/电台）
- **入口权重**：2020 年「电台」更名「播客」，入口在**底部第二个 tab**；8.0 版本底部导航加入播客/K歌/云村。
- **播客首页**：头部主推「**随心听**」——横滑卡片快速切换节目，下方指针式 tab 切主题，「不知道下一个节目是什么」，接近广播电台的心智；其下是猜你喜欢（带刷新）、高分与热门榜单。
- **搜索框位置不一致**（专栏文章批评）：首页因右侧有听歌识曲，搜索框居中；播客页因顶部被子 tab 与「+」占据，搜索框**吸附在 tab 下方**；我的页因滚动后要显示头像，搜索退化为按钮。
- **轻拟物**：播客模块保留轻拟物设计（唱片/指针等），与全站扁平形成对比。
- **值得抄**：「随心听」= 不需要决策的入口（微光电台的「继续听/上次的台」是同构）；**搜索框在每个页面位置一致**（微光应统一为命令面板 `Ctrl+K`）。
- **不要抄**：底部 5 tab 承载播客/K歌/云村；轻拟物与扁平混用。
- **来源**：[UICN：中文播客平台体验总结](https://m.ui.cn/details/574173) ｜ [网易云音乐专栏：搜索入口位置分析](http://music.163.com/m/topic/53217999?type=web) ｜ [界面新闻：网易云 8.0](https://www.jiemian.com/article/5336728.html) ｜ [Ke Lyu：云音乐播客设计案例](https://www.kelyu.com/cloud-music-podcast-fm/) ｜ 证据类型：**评测 + 官方专栏 + 设计师案例** ｜ 置信度：**中**

#### C3 喜马拉雅
- **本轮未新增界面证据**。09 报告结论：声音百货（电台、有声书、播客、助眠、AI 文稿），代价是开屏广告、会员层级、存储负担；「AI 文稿」是 ASR 转写而非 TTS 逐句高亮。
- **值得抄**：把「音频 → 可点读文字」作为无障碍与检索能力（但必须标注是转写、置信度可见）。
- **不要抄**：开屏广告与多级会员。
- **来源**：[09 报告](E:/reading_light/docs/research/09-chinese-reading-apps.md) ｜ [喜马拉雅 App Store](https://apps.apple.com/cn/app/id876336838) ｜ 证据类型：**二手转述** ｜ 置信度：**低**；**布局：未核实**

#### C4 Pocket Casts
- **首屏**：订阅节目的**方形封面网格**（3 列、8pt 间距、8pt 圆角），近黑画布 `#1A1A1A`（非纯黑）；未读角标是右上 18pt 红色圆。
- **播放页**：顶栏（收起箭头 / 「NOW PLAYING」大写眉题 / ⋯）→ 大封面（约屏宽 70%、8pt 圆角、带主题色辉光）→ 标题 22pt + 节目名 14pt（**节目名用主题色**）→ 进度条（4pt 轨道 `#2E2E2E`，填充为主题色，13pt 白色圆钮，拖动时放大到 18pt）→ 传输行（后退 15 / 上一集 / **68pt 圆形播放键** / 下一集 / 前进 30）→ **动作 chip 行：Up Next · 倍速(1.2×) · Trim Silence · 收藏 · Effects**。
- **主题色引擎**：打开某个播客时**从封面取主色**，染到进度条填充、圆形播放键、激活的 chip；取色对比度不足时回退品牌红 `#F43E37`；切换节目时 **250ms 交叉淡入**，不做硬切。
- **列表行**：约 80pt；日期眉题 12pt 大写（`SUN · OCT 13`）→ 52pt 缩略图 → 单行标题（截断）→ 元信息（时长 · 已下载）→ 30pt 圆形播放/入队钮；左滑入 Up Next、右滑归档/下载。
- **mini-player**：约 64pt 常驻在 tab 栏上方，点按 300ms 上滑展开为全屏，封面做共享元素过渡。
- **值得抄**：**能力位 chip 行 + 倍速直接显示数值**；从封面取色但**控件保持品牌色兜底**；列表行「日期眉题 + 单行标题 + 元信息」的密度。
- **不要抄**：暗色优先（微光默认 `forest` 亮色）；封面辉光阴影（微光禁发光）。
- **来源**：[UI Skillbook · Pocket Casts](https://www.uiskillbook.com/design-md/pocket-casts) ｜ [MacStories：Pocket Casts 7 评测](https://www.macstories.net/reviews/pocket-casts-7-a-host-of-improvements-make-the-app-feel-brand-new/) ｜ [9to5Google：2024 改版（Up Next 进底栏）](https://9to5google.com/2024/05/14/pocket-casts-redesign-android/) ｜ 证据类型：**第三方逆向整理 + 评测** ｜ 置信度：**中**

#### C5 Overcast
- **首屏**：**Playlists 是主页**（不是播客网格）：智能 + 手动播放列表，行高约 66pt，行首 38pt 圆角方形彩色图标（9pt 圆角），名称 15pt + 一行描述 12pt，行尾集数。
- **播放页**：顶栏（橙色返回箭头 / 「Now Playing」/ 队列图标）→ 方形封面（10pt 圆角 + **底部 4–6pt 橙色细线** + 柔和阴影）→ 标题 22pt + 节目名 14pt → 进度条（3pt 轨道、橙色填充、14pt 橙钮）→ 传输行（**跳过的秒数直接写在箭头下方**，如「30」）→ **效果行：倍速(1.3×) · Smart Speed · Voice Boost · 收藏**。
- **签名控件**：播放键是 **66pt 的橙色描边圆环（2.5pt 描边，绝不填充实心）**；Smart Speed（动态剪掉静音不改音高）与 Voice Boost（人声响度与 EQ）**是播放页第一等开关，不进设置**；并在界面展示「已用 Smart Speed 节省 X 小时」的累计值。
- **配色**：暖纸米色 `#FBFAF6` 画布 + `#F7F5EF` 表面（**不用纯白**）；暗色 `#121212`；唯一强调色 Overcast Orange `#FC7E0F`，明暗一致；chrome 无渐变。
- **值得抄**：**跳过按钮显示秒数**；效果开关一等公民；纸感米色而非纯白；「节省 X 小时」这类**只陈述不催促**的数据表达（微光若要做静读统计，只做回顾不做目标）。
- **不要抄**：把推荐做成社交层（好友推荐流）。
- **来源**：[UI Skillbook · Overcast](https://www.uiskillbook.com/design-md/overcast) ｜ 证据类型：**第三方逆向整理** ｜ 置信度：**中**

#### C6 Mineradio
- 03 报告已核实：WebGL 开场停在「点击进入」（Enter/Space 可进），失败回退 2D canvas；**控制台默认隐藏、热区唤出**；低配原则为能力检测、默认路径轻、后台停不可见渲染、质量分档。
- **值得抄**：控制台「默认隐藏 + 热区唤出 + 空闲 4s 收敛」正是微光电台顶栏的既有规格（本轮确认其行业合理性）。
- **来源**：[03 报告](E:/reading_light/docs/research/03-radio-audiobook-ux.md) ｜ [仓库](https://github.com/XxHuberrr/Mineradio-paused) ｜ 证据类型：**一手源码（经 03 报告）** ｜ 置信度：**中高**

#### C7 Poolsuite FM
- **整体形态**：把网页做成一个复古桌面——**居中一扇黑色描边的 Mac OS 风格窗口，浮在平涂的鲑鱼粉底色上；底部一排像素图标 dock；两个小 chip 分列上角**；**整页不滚动**（1440px 截图描述），像一个「你使用的物件」而不是「你阅读的页面」。
- **气质**：80/90 年代度假感、lo-fi 视频流 + 歌单；命名与文案本身承担情绪。
- **值得抄**：**电台页「不滚动、是一个物件」**的取向，与微光「电台全屏独占、Esc 原路返回」一致；一个窗口 + 极少控件。
- **不要抄**：完全复古拟物（与微光「反 AI-slop 但也反拟物」的克制质感不符）；不可访问的像素小控件。
- **来源**：[pageproofer：Poolsuite 版式与配色](https://pageproofer.com/inspiration/fun-funky/poolsuite/) ｜ [Dutch Digital Design 案例](https://dutchdigital.design/cases/poolside-fm) ｜ [Communication Arts](https://www.commarts.com/webpicks/poolside-fm) ｜ 证据类型：**评测/案例（截图描述）** ｜ 置信度：**中低**

---

### D. 设计标杆（借鉴克制与质感）

#### D1 iA Writer
- **Focus Mode（官方）**：把当前句或当前段以外的内容变暗，并**把光标保持在垂直居中（像机械打字机）**。三种模式：**Sentence**（只亮当前句）、**Paragraph**（只亮当前段）、**Typewriter**（只做垂直居中、不变暗）。
- **快捷键**：Mac `⌘D` 开关，标题栏 Focus 菜单里选模式；Windows `Ctrl+Shift+D` 为 Sentence，Typewriter Scrolling 独立开关；iPhone/iPad 在 `A A` 菜单里开，或加入命令面板。
- **官方明确的使用边界**：Focus Mode 是为**起草**设计的，**在选择与重组长段落时应关闭**，否则垂直重居中会让画面跳动 —— 这是一条被官方写进文档的「模式适用边界」。
- **其它（评测）**：界面极简、按钮极少、重快捷键；三栏布局（Library / 编辑器 / 预览）可各自折叠；隐藏式滚动条；有字数十阅读时间；**健康的页边距**。
- **值得抄**：**Sentence 级聚焦**（微光专注模式目前只隐藏工具，未做句级变暗）；**在文档里写清模式的适用边界**（微光 DESIGN.md 已有「专注时只提供六个 ZenAction」，可补一句「重排/选择时自动退出句级聚焦」）。
- **不要抄**：三栏常驻。
- **来源**：[iA Writer 官方 · Focus Mode](https://ia.net/writer/support/editor/focus-mode) ｜ [Rosser's Vault：iA Writer 5 评测](https://archive.chrisrosser.net/posts/2019/01/26/ia-writer-5-review/) ｜ [AppleInsider 上手](https://appleinsider.com/articles/18/07/31/hands-on-ia-writer-for-mac-and-ios-claims-to-be-a-calming-relaxing-text-editor) ｜ 证据类型：**官方文档 + 评测** ｜ 置信度：**高**（Focus Mode）/ **中**（其余）

#### D2 Bear
- **三栏结构**：tag 侧栏（280pt；顶部智能筛选 Notes/Untagged/Todo/Today/Locked/Archive/Trash 各 40pt 行；其下 hashtag 树，行高 36pt、嵌套缩进 18pt + 折叠箭头）→ 笔记列表（约 84pt 行：17pt 标题 + 14pt 两行预览 + 相对日期；选中行有 3pt 左侧色条）→ 编辑器（**无框、无卡片、无阴影的一栏文字**，22pt 侧边距、1.55 行高）。
- **编辑器顶栏**：44pt + 安全区，左侧返回箭头 + 「Notes」15pt，右侧 2–3 个 19pt 图标，**全部 Bear Orange `#FF8A65`**；**顶栏不放标题**（笔记自己的 `#` 标题就是标题）。
- **底部信息栏**：60pt + 安全区，`#282C34` 85% + 模糊，0.5pt 顶边线；左侧**实时「248 words · 1,492 chars」12pt**，右侧 4 个操作图标。
- **排版可调（官方 FAQ）**：Sidebar → Settings → Typography，可调**字体（任意系统字体）/ 字号 / 行高 / 行宽（iOS 上仅 iPad 可见效）/ 段落间距 / 段落缩进**。
- **配色**：亮色纯白画布 + `#2A2C33` 暖近黑文字（**不用纯黑**）；暗色 Charcoal `#21252B`（**不用纯黑**）；唯一品牌色是红→橙渐变 `#E0566F → #FF8A65`（图标、FAB、勾选框、选区）；语法标记**变暗而非隐藏**（`#6B7280`）。
- **值得抄**：**编辑器零容器**（一栏文字 + 22pt 侧边距 + 1.55 行高，与微光正文排印几乎同参）；**底部信息栏放实时字数**（微光手账已有字数，可统一到「书写面底部一行」）；语法标记变暗而非消失；用户可换字体家族且全局生效。
- **不要抄**：把 tag 当唯一组织方式（微光书库是书，不是笔记）。
- **来源**：[UI Skillbook · Bear](https://www.uiskillbook.com/design-md/bear) ｜ [Bear 官方 FAQ：Editor Typography Options](https://bear.app/faq/typography-options/) ｜ [Bear 官方：编辑器使用说明](https://bear.app/faq/how-to-use-bears-editor/) ｜ 证据类型：**官方文档 + 第三方逆向整理** ｜ 置信度：**中高**

#### D3 Things 3
- **画布与留白**：纯白 `#FFFFFF`；表面 `#F5F6F8`；分隔线 `#ECECEC`（发丝线）；**标准左右边距 20pt（比常见 16pt 更宽）**；4pt 基数、间距阶梯 4/8/12/16/20/24/32/44/56。
- **排版层级**：列表大标题 28pt/700（像章节标题，24pt 上间距 + 8pt 下间距，**无分隔线，靠留白分隔**）；任务行 17pt/400（1.35 行高）；备注 15pt/400 灰；元信息 13pt；小节标签 12pt/700 大写；**只用 400/600/700 三个字重**。
- **控件**：圆形勾选框 22pt（1.5pt 描边 `#C7C7CC`，命中区 44pt）；**Magic-Plus 悬浮钮 56pt**（蓝色 `#4F97FF`、24pt 加号、唯一阴影 `rgba(79,151,255,0.35) 0 8px 20px`），可**按住拖动插入到任意两行之间**（蓝色插入线跟随手指）；项目进度是 18–22pt 的饼环；项目内小标题 = 17pt 粗体 + 发丝线，可折叠。
- **层级与导航**：侧栏（Inbox/Today/Upcoming/Anytime/Someday/Logbook + Areas/Projects），**无底部 tab**；激活项 `rgba(79,151,255,0.10)` 底色 + 600 字重；遮罩只有 `rgba(0,0,0,0.2)`（刻意轻）。
- **动效**：勾选 = 圆从中心向外填充 ~180ms + 白色对勾弹簧（response 0.3 / damping 0.6）+ 轻触感，随后行淡出并收起 250ms；侧栏滑入 240ms 弹簧；折叠 200ms。
- **值得抄**：**「留白即产品」的具体数值**（20pt 边距、28pt 章节式标题、无分隔线）；**唯一阴影只给唯一的创建入口**；遮罩 0.2 的轻；「完成 = 变安静而不是消失」。
- **不要抄**：Today 星标黄色作为第二强调色（微光一空间一强调色）。
- **来源**：[UI Skillbook · Things 3](https://www.uiskillbook.com/design-md/things-3.md) ｜ [MacStories：Things 3 评测](https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/) ｜ [WIRED](https://www.wired.com/2017/05/things-might-prettiest-list-app-ever/) ｜ 证据类型：**第三方逆向整理 + 评测** ｜ 置信度：**中高**

#### D4 Linear
- **暗色优先**：画布 `#08090A`、面板 `#151516`、正文 `#F7F8F8`；唯一强调色靛蓝 `#5E6AD2`（选中与主操作）。
- **排版与密度**：UI 文字 **13–14px 中等字重**；列表行 **32–36px**；面板之间用 **1px 低对比边框而不是间距**；4px 基数。
- **组件**：命令面板（⌘K）是主要导航面；issue 行把状态图标、ID、标题、负责人放同一行；**菜单项旁边直接显示快捷键**。
- **动效**：**150ms 以内，只动 opacity 与 transform**；渐变与辉光只出现在营销页，**产品内不出现装饰色**。
- **值得抄**：**快捷键就写在菜单项旁边**（微光 DESIGN.md 已要求「快捷键速查」，可进一步做到就地显示）；产品内零装饰色；150ms 上限。
- **不要抄**：暗色优先与 13px 起步的密度（微光首屏不小于 13px，但阅读定位要求更疏）。
- **来源**：[UI Skillbook · Linear](https://www.uiskillbook.com/design-md/linear) ｜ 证据类型：**第三方整理（明确标注 approximate）** ｜ 置信度：**中**

#### D5 Arc
- **结构**：侧栏优先（240pt，可折叠到 0）；标签行 36pt、16px favicon + 13px 标题、8pt 圆角、hover `rgba(255,255,255,0.08)`、激活 `rgba(255,255,255,0.14)`；**URL 栏默认不显示完整 URL，只在聚焦时出现**；Space 用一个 10px 彩色圆点 + 12px/600 名称表示。
- **材质**：侧栏 `rgba(20,20,40,0.85)` + `blur(32px) saturate(1.5)`；背景是每个 Space 各自的深色渐变。
- **值得抄**：**「默认不显示 URL / 只在聚焦时出现」**这种「信息按需显形」；Space 用一个色点而不是一整行。
- **不要抄**：高饱和渐变背景 + 玻璃侧栏（微光明令禁止发光玻璃与紫蓝渐变）；**且该社区文件描述的是 Arc 早期形态，Arc 后续版本与 Arc Search/Dia 已大幅变化，本条时效性存疑**。
- **来源**：[UI Skillbook · Arc（社区 MIT 文件）](https://www.uiskillbook.com/design-md/arc) ｜ 证据类型：**第三方逆向整理** ｜ 置信度：**低**（时效性风险）

#### D6 Notion
- **画布**：白底 `#FFFFFF`、文字暖近黑 `#37352F`（**不用纯黑**）、hover `#F1F1EF`、链接/选中 `#2383E2`；正文 16px、舒适行高；窄居中页面 + 可选全宽。
- **核心机制**：**控件在 hover / focus 时才出现**（块的拖拽手柄与菜单），否则内容就是界面；`/` 命令菜单插入块；块间距很小，让文档连续可读。
- **值得抄**：**「hover/focus 才显形」作为通用规则**（与微光「边缘 44px 唤起、失焦即退」同源，但 Notion 把它推广到所有控件）。
- **不要抄**：Callout 的 emoji 图标（微光禁 emoji 标题）。
- **来源**：[UI Skillbook · Notion](https://www.uiskillbook.com/design-md/notion) ｜ 证据类型：**第三方整理（approximate）** ｜ 置信度：**中**

#### D7 Apple 天气 / Apple 时钟
- **本轮未取到任何可核验的界面资料 → 未核实**（不编造）。若后续需要，请专门检索 Apple 官方「天气」App 支持页与 iOS 26 天气改版评测。
- **来源**：无。**状态：缺口。**

#### D8 Apple Music（重点：歌词页）
- **歌词页结构**：从 Now Playing 的歌词按钮进入；纵向滚动的歌词流；背景是**从专辑封面取色的渐变（比 Now Playing 更重）**。
- **字号层级**：**当前行 28pt/700（从 22pt 放大并变亮）**；即将到来与已唱过的行 22pt/600，分别约 60% / 30% 不透明度；**逐词高亮**（词级时间戳）；自动滚动跟随播放，**点击某一行跳到该时间点**；点歌词区外返回 Now Playing。
- **Now Playing**：封面约 340pt 居中；标题 18pt/600 + 艺人 15pt；进度条 4pt 轨道、红色填充、16pt 白色圆钮（拖动时 1.2×）；传输行 64pt 红色圆形播放键，两侧上一首/下一首，间距 32pt；其下音量、AirPlay、歌词、分享。
- **mini-player**：64pt 常驻在 tab 栏上方，44pt 封面 + 标题/艺人 + 播放/前进；点击以**共享元素（matched geometry）0.35s 弹簧**展开为全屏。
- **值得抄**：**歌词/文本流的「当前行放大 + 邻近行降透明度」三级字号**——这正是微光听书「逐句高亮」可以借的视觉层级（当前句 100%、上下句 60%/30%），比单纯背景色高亮更稳；**点击某行 seek**；手动滚动后暂停自动跟随（03 报告已列为建议）。
- **不要抄**：从封面取色做整屏渐变（微光阅读面禁渐变；电台内可有限使用并过对比门槛）。
- **来源**：[UI Skillbook · Apple Music](https://www.uiskillbook.com/design-md/apple-music) ｜ 证据类型：**第三方逆向整理** ｜ 置信度：**中**

---

## 可直接落地的规格建议

### S1 四类页面的布局规格表（桌面 1024×720 基准，逻辑 px）

| 页面 | 区域 | 建议规格 | 来源依据 |
|---|---|---|---|
| **阅读器正文页** | 常驻可见项 | 正文 + 页眉章节名 + **单处**页脚进度（保持 DESIGN.md 现状） | 微光现状；Kindle/Readest/Apple Books 均零常驻 chrome |
| | 唤出触发 | 指针距上下缘 ≤44px 唤出、>84px 且失焦收起（保持现状） | 微光现状；Kindle 中心点按是移动端做法，桌面用边缘滞回更稳 |
| | 上缘工具 | 目录 · 全书搜索 · 排版 · 划线 · 专注 · 更多（保持现状） | 微光现状 |
| | **排版面板（Aa）分区** | ① 字体（≤6 个，横向可滚）② 字号（− / 数值 / +，步进 1px）③ 行距（3 档：1.6 / 1.85 / 2.1）④ 版心（540 / 680 / 820）⑤ **主题色板（swatch）** ⑥ 暖光/减少动态 | Kindle 六分区；Kobo 官方七项；Apple Books Customize 四项 |
| | **主题色板（swatch）** | 圆形，直径 **30px**（桌面可放大到 36px），间距 12px，命中区 ≥44px；**选中态 = 2px 强调色环 + 2px 外偏移**（不是填充、不是勾），选中时环做 1.0→1.15→1.0（200ms）；每格下方 12px 显示空间名（微光 16:10 预览要求保留完整名称） | Kindle swatch 规格（第三方整理，需复核）；微光 §8 要求「选中内描边与单个勾选图标」——**二选一，建议用环 + 名称，放弃勾选图标以减少噪音** |
| | **页脚进度文案** | 「第 7 章 · 38% · 本章约剩 14 分钟」三段，13px、`tabular-nums`、`muted`；**只允许一处**（DESIGN.md 禁止原生底栏重复显示） | Kindle 页脚 whisper；Readest 双指示（章节 + 全书） |
| | **进度条（可选）** | 默认关；开启后 2px 高、章节边界一个 1px 刻度、强调色填充；仅在唤出工具时显示，不常驻 | Readest Progress Bar（可设为常驻，微光建议改为唤出时显示） |
| | **跳转回退条** | 跳转（目录/搜索/书签/进度条/脚注）后，页面底部居中出现「回到《第七章》」文字按钮，**15 秒后自动消失**，点击后变为「前往《第七章》」再 15 秒；右侧 × 立即关闭；连续浏览搜索结果时目标始终是最初位置 | **Readest 官方文档（高置信）**；Apple Books 用常驻返回/前进（不采用） |
| | 目录面板 | 当前章节高亮，其下追加一行 **「当前位置 · 第 N 页」**；每条目带页码；长标题换行不截断；键盘 Tab 落到当前章、↑↓/Home/End、→ 展开并进入、← 折叠并退出 | Readest 官方文档 |
| | 书签 | 页内标记用**右上角 ribbon（8×20px，强调色）**，不用整页色块；触屏下拉手势不加（桌面不需要） | Readest 官方文档 |
| **书架/书房** | 续读切片 | 保持 DESIGN.md 现状（上 0.60H 原文 / 下 0.40H 书列） | 微光现状 |
| | **书列行的进度表达** | **不压封面**；封面下方一行 13px：`在读 · 38%`（`tabular-nums`），封面左侧书脊位置可加 2px 强调色竖条表示「在读」 | 与 DESIGN.md「封面无覆盖物」一致；替代 Kindle 的封面底边 3pt 进度条 |
| | 书列行信息 | 封面（2:3，3–4px 圆角，**唯一允许投影的元素**）+ 书名（≤2 行）+ 作者（≤1 行）+ 一行真实状态；行高 ≥88px | Goodreads 封面 3pt 圆角 + 暖色投影（第三方整理）；微光现状 |
| | 排序/筛选 | 单一筛选行：全部 / 在读 / 想读 / 完读 / 搁置（保持现状）；**不加「更新/购买」维度** | 微信读书五维 TAB（反面） |
| **播放/电台页** | 顶栏 | 默认隐藏，空闲 **4s 收敛**，焦点或悬停恢复（保持现状） | 微光现状；Mineradio 同构 |
| | **能力位 chip 行** | 位于传输行下方，4–6 个：±15s（**图标下标秒数**）· 倍速（显示 `1.2×`）· 定时 · 收藏 · 章节/节目单 · 舞台；每个 chip = 19px 线性图标 + 10–11px 标签的纵向堆叠，命中区 ≥44px；激活态用强调色 | Overcast 效果行；Pocket Casts chip 行 |
| | 进度条 | 轨道 3–4px、圆角 2px；圆钮 13–14px，拖动时放大到 18px（120ms）；两端时间码 12px `tabular-nums`（当前 / **剩余**） | Overcast + Pocket Casts |
| | 播放键 | 桌面 56–64px；**描边环 vs 实心**二选一并全应用统一（微光建议实心 + 强调色，描边环是 Overcast 的品牌资产，不宜照搬） | Overcast 66pt 环；Pocket Casts 68pt 实心 |
| | **取色** | 仅电台内允许从封面/台标取色染进度条与播放键；**必须过 4.5:1 门槛，取色失败回退电台令牌色**；控件（音量、chip 未激活态）保持令牌色不变 | Pocket Casts 取色 + 回退；小宇宙「页面取色但底部控件保持品牌蓝」 |
| | 文本流（歌词/朗读句） | 三级字号：**当前句 100%（+字号档）**、相邻句 60%、其余 30%；点击某句 seek；手动滚动后暂停自动跟随，恢复按钮出现 | Apple Music 歌词页三级字号（第三方整理）；03 报告建议 |
| **设置/主题页** | 分区 | 阅读空间 / AI 共读 / 听书语音 / 同步与备份 / 通用与快捷键（保持现状） | 微光现状 |
| | 主题画廊 | 16:10 预览；选中态见上（环 + 名称）；**不做「会员专属皮肤」分层** | 微信读书反面 |
| | 排版设置 | 字体 / 字号 / 行高 / 行宽 / 段落间距 / 段落缩进 六项（段落间距与缩进为新增建议） | Bear 官方 FAQ 五项 + 缩进 |
| | 开关行 | 标签 15px/600 + 一行说明 12px `muted` + 右侧 50×30 开关（命中 44px）；**说明文案必须写「它做什么」而不是「功能名」** | Overcast / Pocket Casts 开关行 |
| | 空态 | 一句平实说明 + 一个主按钮；**不写「暂无数据」，不写「Something went wrong」** | Headspace 空态/错误规范 |

### S2 动效与节奏参数（可直接写进 DESIGN.md §6.3 的补充）

```text
# 治愈类节奏（借 Calm / Headspace / Things，不借材质）
--space-margin: 20px            /* Calm 20pt、Things 20pt：比常见 16px 更宽 */
--space-section: 32px           /* Calm 分区间距 */
--body-leading: 1.55            /* Calm 正文 1.55；Bear 正文 1.55 */
--ease-calm: cubic-bezier(0.4, 0, 0.2, 1);   /* Headspace ease-gentle */
--ease-enter: cubic-bezier(0.2, 0.6, 0.25, 1);/* Headspace ease-enter */
--dur-fast: 140ms;   /* 悬停/按压（Headspace 140ms；Linear <150ms） */
--dur-std: 240ms;    /* 面板/卡片 */
--dur-slow: 360ms;   /* 页面级 */

# 页面切换：交叉溶解 240–360ms，禁止整页横向滑动（Calm 500–600ms 溶解，微光取更快值）
# 勾选/完成：填充 180ms + 对勾弹簧(response 0.3, damping 0.6) + 轻触感，随后行淡出 250ms（Things）
# 遮罩：rgba(0,0,0,0.20)（Things 的轻遮罩；微光不用重遮罩）
```

### S3 微光可直接抄的 6 个「具体控件」代码级描述

```text
1) 跳转回退条（Readest 模式）
   位置：正文容器底部居中，距底 24px；高度 36px；圆角 8px；背景 paper；1px text@12% 边线
   文案：「回到《第七章》」/ 点击后「前往《第七章》」；13px/500；右侧 × 命中 32×32
   生命周期：跳转完成后出现 → 15s 无操作淡出（160ms）→ 悬停/聚焦时暂停计时
   焦点：出现时不抢焦点（避免打断阅读），但可 Tab 到达；Esc 关闭

2) 主题色板行
   每格：30px 圆（桌面 36px），间距 12px，命中区 44×44
   选中：2px accent 环 + 2px 外偏移；切换时环 1.0→1.15→1.0（200ms），纸面与墨色 150ms 交叉过渡
   名称：格下方 12px，muted；选中项名称用 text 色

3) 能力位 chip（电台）
   纵向堆叠：19px 线性图标 + 10px/600 标签；未激活 muted，激活 accent
   倍速 chip 直接显示数值「1.2×」而不是图标
   ±15s chip 的图标下方标「15」

4) 朗读句三级字号
   当前句：font-size +2px、opacity 1；相邻句：opacity .6；其余：opacity .3
   过渡 300ms；手动滚动后暂停自动跟随并显示「回到当前句」

5) 目录「当前位置」行
   当前章节条目高亮（accent@10% 底色），其下追加一行 13px muted：
   「当前位置 · 第 128 页」，点击不跳转（已在该处）

6) 书列行进度
   封面下方 13px：「在读 · 38%」tabular-nums；不压封面；完读用「完读」文字而非 100%
```

### S4 明确「不要抄」清单（本轮新增）

| 反面做法 | 出处 | 微光对应约束 |
|---|---|---|
| 封面底边压进度条 | Kindle | DESIGN.md §3.1「封面无覆盖物」 |
| 首屏数据看板 / 推荐流 / 下拉二楼促销 | 微信读书 | 书房 6 项预算、无推荐墙 |
| 完读即生成社交海报、关联圈子 | 微信读书 | 完读票根无编号、无分享引导 |
| 会员分层锁字体与皮肤 | 微信读书 / 多看删字体 | 排版参数可迁移、不做变现侵入 |
| 连续天数火苗、金币、成就、枯树留痕 | Calm / Forest | 不打卡、不排行、不制造负债 |
| 玻璃卡 + 发光 + 紫蓝渐变背景 | Calm / Arc | DESIGN.md 反 AI-slop 清单 |
| 正文页进度气泡压在文字上 | Apple Books（iOS 16） | 页脚单处进度、不得遮挡正文 |
| 双击屏幕加书签 | Apple Books（iOS 16） | 误触源，桌面端不引入 |
| 选区工具条可自定义、默认 8 个动作 | Readest | 第一阶仅三组（墨点/注脚/回响） |
| 播放页整屏取色渐变 | Apple Music / Pocket Casts | 阅读面禁渐变；电台内取色需过 4.5:1 且控件保持令牌色 |
| 跳过按钮不标秒数 | 多数播放器 | 标秒数可显著降低误操作（Overcast） |

---

## 与现有实现的差距

> 路径依据 `DESIGN.md` §1.1 组件树与 `docs/research/README.md`；**本轮只读代码未逐文件核验实现细节**，以下「现状」均指 DESIGN.md 的**规格现状**，是否已实现以仓库为准（标注「未核验」）。

| # | 本轮发现 | 微光现状（DESIGN.md） | 差距 / 建议 |
|---|---|---|---|
| 1 | 排版面板的六分区 + 主题色板选中态（Kindle/Kobo/Apple Books） | §2.3 有字号/行距/版心范围；§8 要求主题画廊「选中内描边与单个勾选图标」 | **缺**：面板分区顺序、色板尺寸/选中环规格、面板内实时预览策略。建议按 S1 补齐，并把「勾选图标」改为「环 + 名称」 |
| 2 | 跳转回退条（Readest 15s / Apple Books 常驻） | 未规定 | **新增能力**：目录/搜索/书签/进度条跳转后的回退路径目前缺失，属可用性缺口。建议加入（不占静止可见项预算，因 15s 后自动消失） |
| 3 | 目录里的「当前位置」行、条目页码、键盘全操作（Readest） | §8-10 只要求目录/搜索跳转 | 建议补：当前章下追加「当前位置 · 第 N 页」；目录键盘交互规格 |
| 4 | 页脚进度文案的三段式（章名 · 百分比 · 本章剩余时间） | §3.2 规定「页脚仅一处章节进度」，禁止原生底栏重复 | **不冲突但需明确**：三段式仍是一处；建议固定为「章名 · 百分比 · 本章约剩 N 分钟」，并保持 `tabular-nums` |
| 5 | 书列封面进度条（Kindle） | §3.1「封面无覆盖物」 | **直接冲突**：不采用；改用封面下方文字进度 + 书脊色标 |
| 6 | 电台能力位 chip 行（Overcast/Pocket Casts） | §6.2 只描述顶栏、右侧控制台、底部 FM；§20 能力位驱动 UI | **缺**：chip 行的具体项、尺寸、激活态。建议 4–6 个，±15s 标秒数、倍速显数值 |
| 7 | 播放页取色（Pocket Casts / 小宇宙） | §6.2 电台有专属令牌（胡桃底 `#16110E`、灯琥珀 `#D9944E`） | 建议**只在电台内**允许从台标取色染进度条与播放键，强制过 4.5:1，失败回退令牌色；控件保持令牌色 |
| 8 | 朗读句三级字号（Apple Music 歌词页） | §17 只要求「逐句高亮」 | 建议把「高亮」升级为三级字号 + 透明度，并规定手动滚动后暂停跟随 |
| 9 | 空态/错误/骨架的文案与形态规范（Headspace） | §3.1 规定空书房内容；未规定错误与骨架语气 | 建议补：空态一句平实说明 + 一个主按钮；错误写「发生了什么 + 下一步」；骨架用最终尺寸、同色静态块（微光已要求静态骨架，补语气即可） |
| 10 | 句级聚焦（iA Writer Sentence/Paragraph/Typewriter）与模式适用边界 | §3.2 专注模式只隐藏工具、给六个 ZenAction | **可选增强**：专注态可加「句级变暗」（当前句 100%、其余 40%），并写明「选择/重排长段时自动退出句级聚焦」 |
| 11 | 开关行「标签 + 一行说明」形态（Overcast/Pocket Casts） | 未规定 | 建议全局统一：15px/600 标签 + 12px muted 说明 + 50×30 开关 |
| 12 | 段落间距 / 段落缩进可调（Bear 官方 FAQ） | §2.3 只有字号/行距/版心 | 建议补两项（中文书尤其需要段距与首行缩进） |
| 13 | 引用卡四维参数矩阵（Readest：布局×配色×字体×形状） | §4.3 票根/书摘卡已有版式要求 | 建议把可调维度显式化为参数表，便于测试矩阵与回归 |
| 14 | 稳定页码（Readest Stable Page Numbers，默认开） | 04 报告已提出 Locator 演进（CFI 只做快路径） | 方向一致；建议在规格里明确「页码是投影、不是身份」，与 §7.2 一致 |
| 15 | 「节省 X 小时」式非催促数据（Overcast） | §24 月度静读日历「只做私密回顾」 | 一致；建议**不引入**任何累计节省/连续天数表达 |

---

## 矛盾与缺口

### 矛盾 / 争议

1. **Apple Books 自身**：iOS 16 把全部控件收进一个按钮并默认滚动，MacStories 评价「shocking at first, but well done, maybe?」，TidBITS 则列出具体可用性代价（进度气泡压正文、双击误加书签、跳转后进度条不吸附导致难以回到原位）。**两种评价并存，不做调和**。
2. **社区 DESIGN.md 与官方口径**：Kindle / Calm / Bear / Things / Overcast / Pocket Casts / Apple Music 的具体数值均来自 UI Skillbook 社区库，文件自述「approximate / not affiliated」；**其中 Kindle 的阅读主题色与 Amazon 官方帮助页是否一致，本轮未能核对（Amazon 页面可取，但未逐值比对）**。落地前必须真机复核。
3. **Calm 是否「只有暗色」**：社区文件称 Calm「dark-only，没有浅色变体」；03 报告引用的 Calm 官方帮助页未涉及外观。**未核实，不作为结论**。
4. **Headspace 自述对比度缺口**：`#ffffff` on `#ff7300` = 2.73:1，不达 AA——该文件自己把它记为 known gap。**这是「治愈感配色」与可访问性冲突的实证反例**，微光必须以 4.5:1 为硬门槛。
5. **Arc 的时效性**：社区文件描述的是 Arc 早期侧栏形态；Arc 后续大改并衍生 Arc Search / Dia。**该条仅作历史参考，不建议作为当前标杆**。
6. **小宇宙的克制与增长**：09 报告记录近期评论出现「新页面过于杂乱」「一进门糊一脸小广告」；本轮 2025-04 的拆解文章仍在赞美其设计巧思。**同一产品的新旧评价冲突，保留两者**。
7. **微信读书版本时效**：本轮引用的详细拆解基于 2022 年 V6.2.2；当前版本布局**未核实**。

### 缺口（本轮明确未取到证据）

- **完全未核实**：Apple 天气、Apple 时钟、Loóna、小睡眠、蜗牛睡眠、Endel 屏内布局、Portal 屏内布局、喜马拉雅布局、掌阅/多看/豆瓣/网易蜗牛的控件位置与尺寸、Fable 屏内布局、Readwise Reader 的像素级规格、Kobo iOS 4.0 新版首屏布局。
- **未取到正文**：Apple 支持「Mac 上更改书籍外观」（429）、Readest 文档尾部（引用卡之后的章节未读全）、Amazon 无障碍阅读选项页正文（仅摘要）。
- **未观看**：Daily Design Challenge 的 Forest / Endel 视频拆解（仅标题与摘要）。
- **未做**：任何产品的真机走查或截图比对；本报告全部为二手资料。
- **未验证**：所有第三方 DESIGN.md 数值的真实性与版本时效。

---

## 来源清单

### 保留（官方 / 一手）

- [Readest 官方文档 · Reading](https://readest.com/docs/reading) — 本轮最高价值来源：工具栏分区、Go Back 15s、进度显示三态、稳定页码、选区工具条、引用卡参数、目录键盘交互。
- [Readest GitHub](https://github.com/readest/readest/) — AGPL-3.0，只借鉴交互不复用代码。
- [Kobo 官方帮助：Reading Settings 七项](https://help.kobo.com/hc/en-us/articles/360017865293-Adjust-page-margins-line-spacing-and-more-on-the-Kobo-Books-app-iOS-Android)
- [Kobo 官方帮助：Reading Menu 图标](https://help.kobo.com/hc/en-us/articles/360020494854-About-the-Kobo-eReader-Reading-Menu)
- [Kobo 博客：2025 夏季更新 / iOS 4.0](https://www.kobo.com/blog/kobos-summer-2025-update-on-new-features-and-fixes)
- [iA Writer 官方 · Focus Mode](https://ia.net/writer/support/editor/focus-mode) — 三种模式、快捷键、官方使用边界。
- [Bear 官方 FAQ · Editor Typography Options](https://bear.app/faq/typography-options/)
- [Bear 官方 · 编辑器使用说明](https://bear.app/faq/how-to-use-bears-editor/)
- [Amazon 官方 · Kindle 阅读应用无障碍阅读选项](https://www.amazon.com/gp/help/customer/display.html?nodeId=TABlJ4ot69emTO8jJG)
- [Literal 官方 changelog · 书籍页重做](https://literal.club/changelog/book-pages-redesigned)
- [Literal 官网](https://literal.club/)
- [Headspace 品牌指南 · UI](https://live.standards.site/headspace/ui)
- [Italic Studio · Headspace 2024 改版](https://italic-studio.com/projects/headspace-rebrand)
- [Portal 官网](https://www.portal.app/)

### 保留（评测 / 设计拆解）

- [TidBITS：iOS 16 Books 阅读器改版](https://tidbits.com/2022/10/03/apples-books-ios-16/)
- [MacStories：iOS 16 Review（Books 章）](https://www.macstories.net/stories/ios-16-the-macstories-review/10/)
- [MacStories：Matter 评测](https://www.macstories.net/reviews/matter-a-fresh-take-on-read-later-apps/)
- [The Sweet Setup：Matter](https://thesweetsetup.com/apps-were-trying-matter/) ｜ [Matter vs Readwise Reader](https://thesweetsetup.com/is-matter-or-readwise-reader-the-read-later-app-for-you/)
- [优设网：微信读书产品设计策略推导](https://www.uisdc.com/wechat-read-design) ｜ [书架取书拟物交互](https://www.uisdc.com/hunter/0221406473.html)
- [站酷：微信读书视觉交互浅析](https://www.zcool.com.cn/article/ZOTczMTg4.html)
- [优设网：小宇宙设计体验拆解](https://www.uisdc.com/xiaoyuzhou) ｜ [进度条与点赞](https://www.uisdc.com/hunter/0221376869.html) ｜ [双封面](https://www.uisdc.com/hunter/0221400300.html)
- [少数派：小宇宙体验报告](https://sspai.com/post/59722)
- [UICN：中文播客平台体验总结（含网易云）](https://m.ui.cn/details/574173)
- [网易云音乐专栏：搜索入口位置分析](http://music.163.com/m/topic/53217999?type=web)
- [MacStories：Pocket Casts 7](https://www.macstories.net/reviews/pocket-casts-7-a-host-of-improvements-make-the-app-feel-brand-new/) ｜ [9to5Google：2024 改版](https://9to5google.com/2024/05/14/pocket-casts-redesign-android/)
- [pageproofer：Poolsuite 版式](https://pageproofer.com/inspiration/fun-funky/poolsuite/) ｜ [Dutch Digital Design](https://dutchdigital.design/cases/poolside-fm) ｜ [Communication Arts](https://www.commarts.com/webpicks/poolside-fm)
- [MacStories：Things 3](https://www.macstories.net/reviews/things-3-beauty-and-delight-in-a-task-manager/) ｜ [WIRED](https://www.wired.com/2017/05/things-might-prettiest-list-app-ever/)
- [Rosser's Vault：iA Writer 5 评测](https://archive.chrisrosser.net/posts/2019/01/26/ia-writer-5-review/) ｜ [AppleInsider 上手](https://appleinsider.com/articles/18/07/31/hands-on-ia-writer-for-mac-and-ios-claims-to-be-a-calming-relaxing-text-editor)
- [IXD@Pratt：Forest 设计评论](https://ixd.prattsi.org/2022/09/design-critique-forest-ios-app/) ｜ [IXD@Pratt：Kindle](https://ixd.prattsi.org/2022/02/d/) ｜ [IXD@Pratt：Apple Books 桌面](https://ixd.prattsi.org/2022/09/design-critique-apple-books-desktop-app/)
- [人人都是产品经理：Forest 产品分析](https://www.woshipm.com/evaluating/1053804.html) ｜ [Forest 体验分析](https://www.woshipm.com/evaluating/5769925.html)
- [简书：潮汐产品体验报告](https://api3.jianshu.io/p/26169c9677f5) ｜ [人人都是产品经理：潮汐](https://www.woshipm.com/evaluating/4682231.html) ｜ [少数派：潮汐 × Liquid Glass](https://sspai.com/post/102464)
- [UI Lane：Calm 24 屏实机拆解](http://www.uilane.com/apps/calm/) ｜ [Botsi：Calm 引导流](https://www.botsi.com/resources/flows/apps/calm)

### 保留（第三方逆向整理 —— 数值需复核）

- [UI Skillbook · Kindle](https://www.uiskillbook.com/design-md/kindle)
- [UI Skillbook · Calm](https://www.uiskillbook.com/design-md/calm)
- [UI Skillbook · Bear](https://www.uiskillbook.com/design-md/bear)
- [UI Skillbook · Things 3](https://www.uiskillbook.com/design-md/things-3.md)
- [UI Skillbook · Apple Music](https://www.uiskillbook.com/design-md/apple-music)
- [UI Skillbook · Overcast](https://www.uiskillbook.com/design-md/overcast)
- [UI Skillbook · Pocket Casts](https://www.uiskillbook.com/design-md/pocket-casts)
- [UI Skillbook · Goodreads](https://www.uiskillbook.com/design-md/goodreads)
- [UI Skillbook · Headspace（社区文件）](https://www.uiskillbook.com/design-md/headspace)
- [UI Skillbook · Linear](https://www.uiskillbook.com/design-md/linear) ｜ [Notion](https://www.uiskillbook.com/design-md/notion) ｜ [Arc（社区 MIT 文件，时效性存疑）](https://www.uiskillbook.com/design-md/arc)

### 拒绝 / 降权

- grayn / Gummble / Lazyweb / UX Pickle / Nicelydone / Mobbin / Framebin / ScreensDesign 等**截图索引站**：只有标题与付费墙摘要，无法核验具体布局，仅用于线索发现。
- Spectr「Kindle / Headspace design blueprint」：本轮抓取返回 402，无法核验，**不引用其数值**。
- 各类「XX 产品分析报告」中无出处的百分比（如小宇宙步长论证中的 68%/79%/32%）：**标为未核实，不作为设计依据**。
- Arc 社区文件：版本时效存疑，仅作历史参考。
- Apple 支持「Mac 上更改书籍外观」：本轮 429 未取到正文，仅保留链接供后续核验。

### 内部引用

- [docs/research/README.md](E:/reading_light/docs/research/README.md) ｜ [09-chinese-reading-apps.md](E:/reading_light/docs/research/09-chinese-reading-apps.md) ｜ [03-radio-audiobook-ux.md](E:/reading_light/docs/research/03-radio-audiobook-ux.md) ｜ [DESIGN.md](E:/reading_light/DESIGN.md)
