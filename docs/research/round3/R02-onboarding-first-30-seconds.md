# R02 · 冷启动与「打开 30 秒就爱上」：治愈系产品的首因设计（第三轮增量）

> 检索时间：2026-12（本轮）。口径：只写「比前两轮更新、更细、可直接落地」的增量；`docs/research/round2/R02-reading-products-2026.md`（阅读产品 2026 事实）与 `R11-healing-psychology.md`（治愈感证据）已覆盖的结论不重复。
> 证据类型标记：`[官方文档]` `[一手源码]` `[评测/录屏]` `[社区反馈]` `[推断]`。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 配额在绝大多数查询上返回 429（仅 3 次查询成功），`source_check` 亦不可用（返回 `missing-evidence`，未取回任何段落）。因此本报告的主要证据来自**直接 fetch 权威 URL**（NN/g、Microsoft Learn、GOV.UK、Android 官方文档、Page Flows 录屏页、少数派、Day One 官方 release notes）与**本仓库源码**。凡未取回原文的，一律标「待核实」，不作断言。

---

## 摘要（5 条可执行）

1. **微光现在的首启是「三步遮罩 → 才见内容」，而实测样本里把首个价值放在权限/账号/问卷之前的产品只有 4 秒与 39 秒两种量级。** Page Flows 的 iOS 录屏时间轴显示：Day One **4 秒**进时间线、32 秒已创建第一条内容、**49 秒才出现登录**；Forest **39 秒**进计时器、1:05–1:20 完成第一次专注、**1:32 才注册**；而 Calm 41 秒、Headspace 102 秒、Balance 196 秒、Notion 293 秒才到主界面。建议把「读到正文」压到第 0–5 秒，账号/隐私/主题一律后置。
2. **NN/g 明确反对把「视觉定制」放进首启引导——微光第 1 步「选书房」正属此类。** 原文：visual-design customization doesn't belong in onboarding（反例 Reflectly 强制先选配色），理由是用户在使用前无法判断偏好、且多数人保持默认；只有**内容定制**（选书、选语言）适合首启。建议把 9 套空间从首启移除，改为「进入书房后 3 秒内可一键换空间」。
3. **空状态的三条硬规则已被 NN/g 写成验收清单，且都指向「示范内容 + 直接路径」而不是插画。** ① 必须有系统状态说明（否则用户以为还在加载或出错）；② 提供就地学习线索（DataDog："Star your favorites to list them here"）；③ 给**可直接执行**的路径（Loggly 的两条：接数据源 / **载入 demo 数据**）。微光空库已有示范首段，但**没有「读这一段」的入口**——用户必须先导入才能体验，示范文本只是 decoration。
4. **权限与自启的官方口径都是「就地、可拒、可降级、用户最终控制」。** Android 官方：Ask for a permission **in context**、Don't block the user、拒绝后 gracefully degrade，并写明「研究显示用户知道为什么需要时接受度显著更高」；Windows `StartupTask`：打包桌面应用可声明 `Enabled` 而不弹窗，但**用户必须先启动过应用一次**，且随时可在「设置 → 启动」或任务管理器关闭，`RequestEnableAsync` **不能覆盖**用户的选择。微光应把开机自启做成默认关、仅在用户主动开启时申请。
5. **微文案的语气规范可以落到字面：** GOV.UK 规定「通常不需要说 please / please note」并强制 plain English；Microsoft Style Guide 要求「以动词开头、删掉 you can、避免 there is、用缩写、标题末尾不加句号、句首大写、先说最重要的」。微光现有文案里的「你可以…」「请…」「…即可开始阅读」应按此改写。

---

## 关键发现

### A. 首启时间轴：实测数字（本轮最有决策价值的一组）

**A1. Day One：4 秒到时间线，价值先于账号的完整样本。**
结论：录屏时间轴为 `00:00 商店页 → 00:04 时间线 → 00:07 指南（持续 15 秒）→ 00:22 时间线 → 00:25 通知权限 → 00:27 时间线 → 00:32 创建内容 → 00:39 升级提示 → 00:43 时间线 → 00:49 登录 → 00:57 注册 → 01:08 查收邮件 → 01:12 验证 → 01:15 完成注册 → 01:34 设置 → 02:13 回到时间线`。**用户在没有账号的情况下完成了「看到内容 → 创建一条内容」**，账号在 49 秒之后才出现。
来源：<https://pageflows.com/post/ios/onboarding/day-one/>　证据类型：`[评测/录屏]`　置信度：中（时间戳为一手录屏标注；**录制日期页面未标注，待核实**；iOS 端，不等同桌面端）

**A2. Forest：39 秒进入计时器，1:05 开始第一次专注，注册在 1:32。**
结论：`00:04 启动屏 → 00:06 欢迎轮播（16 秒）→ 00:22 引导浮层 → 00:34 诊断权限 → 00:39 计时器 → 00:46 计时选项 → 00:55 通知权限 → 00:58 引导提示 → 01:05 专注进行中 → 01:13 结束 → 01:20 结算 → 01:32 注册 → 02:11 注册完成`。
来源：<https://pageflows.com/post/ios/onboarding/forest/>　`[评测/录屏]`　置信度：中（同上，日期待核实）

**A3. Calm / Headspace / Balance / Notion：先账号、先问卷、先套餐。**
结论：Calm `00:03 通知权限 → 00:10 问卷 → 00:16 追踪授权 → 00:19 注册 → 00:33 套餐 → 00:35 折扣 → 00:38 来源问卷 → 00:41 首页`（13 步，**第 3 秒就弹通知权限**）；Headspace `00:16 注册 → 00:33 欢迎轮播 → 00:48 套餐 → 00:57 通知 → 01:42 首页`（17 步）；Balance `00:11 选目标 → 00:16 优先级 → 00:32 选时间 → 01:02 填年龄 → 01:17 注册 → 01:52 选套餐 → 02:34 播放器 → 03:16 首页`；Notion `00:02 注册 → 00:11 验证邮箱 → 00:20 通知 → 00:44–01:21 自述问卷（37 秒）→ 01:36–02:21 欢迎轮播（45 秒）→ 02:57 Getting started 页 → 04:53`。
来源：<https://pageflows.com/post/ios/onboarding/calm/>、<https://pageflows.com/post/ios/onboarding/headspace/>、<https://pageflows.com/post/ios/onboarding/balance/>、<https://pageflows.com/post/ios/onboarding/notion/>　`[评测/录屏]`　置信度：中（日期待核实）

**A4. 归纳（研究者推断，非来源原话）：首个价值时刻（TTV）与「前置摩擦项数量」强相关。**
结论：把权限/账号/问卷/套餐**全部**放在首个价值之前的 4 个产品，TTV 为 41s / 102s / 196s / 293s；只把**账号**后置的 2 个产品，TTV 为 4s / 39s。**没有公开的留存数据能证明哪种更好**（见「矛盾与缺口」），但「30 秒内到达啊哈」在工程上只对前者可行。`[推断]`　置信度：中

**A5. Day One 官方在 2026 年仍在「简化引导」，并长期用「示例条目」代替教程。**
结论：官方 Android release notes 记载 `2026.24（2026-11-23）Simplified onboarding and template browsing` + `first-entry reminder`；`2026.3（2026-02-03）In app signup flow`、`Make sure a welcome entry is always created`；`2023.19（2023-09-18）New Day One users will see a Welcome Entry explaining the features of Day One`。即：**用一条真实可编辑的示例条目承担教学**，而不是弹教程。
来源：<https://dayoneapp.com/guides/release-notes/android-release-notes/>　`[官方文档]`　置信度：高（条目与日期均见页面原文）

### B. 引导该做/不该做什么

**B1. NN/g：能不做引导就不做；首启不要做功能宣传；不要做卡片轮播。**
结论：原文要点——onboarding 提高交互成本、增加记忆负担、**未必改善任务表现**（其纸牌式教程研究显示 tutorials didn't improve task performance）；「Avoid feature-promotion onboarding at first launch」；「we don't recommend deck-of-cards onboarding」，若仍要做则必须「highly visible Skip + 只讲必须知道的 + 一卡一概念」；教学式引导应「brief, optional, and should only highlight the minimum」。
来源：<https://www.nngroup.com/articles/mobile-app-onboarding/>　`[官方文档/权威机构]`　置信度：高（页面未标注日期，待核实）

**B2. NN/g：视觉定制不属于首启；内容定制才属于。**
结论：原文——「visual-design customization, such as selecting a color scheme, doesn't belong in onboarding」，理由是用户在使用前不知道自己喜欢什么，且「a lot of research shows that people usually stick with defaults」；反例 Reflectly 强制先选配色，正例 Any.do 把主题放进设置；「Content customization can create a relevant experience and is more likely to be appropriate for initial app onboarding」。
来源：同上　`[官方文档/权威机构]`　置信度：高　**直接命中微光第 1 步「选书房」。**

**B3. NN/g：教程是「push revelation」，打断、很快被忘、未必提升表现；应改用 pull revelation。**
结论：原文——用户「want to start using the product right away」（paradox of the active user）；push revelation「slow users down, get in the way, and don't achieve their very reason for being」；成功要素包括「容易关闭**并且能再找回来**」（Evernote 的 What's New 常驻侧栏）、「渐进披露」、「不要要求记忆」、「跳过显而易见的」、「理解用户何时会用到该功能」。正面样本 ArcGIS：教程**不自动弹出**，放在侧栏供需要时重看。
来源：<https://www.nngroup.com/articles/onboarding-tutorials-vs-contextual-help/>　`[官方文档/权威机构]`　置信度：高（日期待核实）

**B4. 「活跃用户悖论」的一手出处。**
结论：John M. Carroll 与 Mary Beth Rosson（IBM User Interface Institute，1980 年代初）提出：**用户从不读手册，而是立刻开始用软件**；他们只想完成手头任务，不愿前期花时间「建立系统」。NN/g 的转述结论是「不能为理想化的理性用户设计」。
来源：<https://www.nngroup.com/articles/paradox-of-the-active-user/>（引 Carroll & Rosson 1987, *Interfacing Thought*, MIT Press）　`[官方文档转述一手研究]`　置信度：高（转述；原书未核）

**B5. 潮汐：首屏即「大幅留白」，目标是让用户第一时间安静下来；免登录可用。**
结论：创始人郎启旭在少数派访谈中称「当用户打开《潮汐》时，首先看到的是大幅留白的 app 首页……希望能用留白手法和极简设计让用户第一时间安静下来」，并把声音按「起床冥想 / 上班专注 / 阅读番茄钟 / 睡前故事」等场景做成「声音空间」，「用户每次打开都能第一时间找到所需」。另一份产品分析（潮汐 v3.9.2）记录「用户可以不注册登录的情况，直接体验六个已下载的场景声音……查看日帖等大部分核心功能」。
来源：<https://sspai.com/post/97874>（少数派，2025-03-29）、<https://www.woshipm.com/evaluating/4682231.html>（人人都是产品经理，2021-06-11）　`[评测/访谈]`　置信度：中（创始人表述为一手访谈转述；免登录为 2021 年版本分析，**当前版本是否仍免登录待核实**）

### C. 空状态

**C1. NN/g 空状态三职责 + 两个反例。**
结论：① **系统状态**：完全空的容器会让用户怀疑「是不是还在加载 / 出错了 / 我筛错了」，必须给一句状态说明；**更糟的是先显示「No records」再被内容替换**（用户会不信任甚至直接离开）；② **学习线索**（pull revelation）：DataDog 的 "Star your favorites to list them here"、Power BI 的「最近查看」说明；③ **直接路径**：不要只说「你可以做什么」，要**直接给可点的入口**；Loggly 的空态给两条路：接数据源 **或载入 demo 数据**。结论段：「Do not default to totally empty states」。
来源：<https://www.nngroup.com/articles/empty-state-interface-design/>　`[官方文档/权威机构]`　置信度：高（日期待核实）

**C2. Material 的「空状态替代方案」条目（本轮仅取到检索摘要，未回原页，待核实）。**
结论：检索摘要显示 Material Design 的 empty states 页面把「Starter content / Educational content / Best match」列为空状态的替代方案，并规定最基础的空状态由「一张非交互图片 + 一句 tagline」组成。**原页为 JS 渲染，未能 fetch 核对**。
来源：<https://m2.material.io/design/communication/empty-states.html>　`[官方文档·未核]`　置信度：低（仅检索摘要）

### D. 权限 / 隐私 / 自启 / 桌面外壳

**D1. Android 官方权限原则：就地、可取消、优雅降级、解释「为什么」。**
结论：官方「Basic principles」三条——**Ask for a permission in context, when the user starts to interact with the feature that requires it**；**Don't block the user**（解释性 UI 必须可取消）；用户拒绝或撤销后**gracefully degrade**。流程要求「**Wait** for the user to invoke the task or action」再请求。文档另写明：「Research shows that users are much more comfortable with permissions requests if they know why the app needs them」。
来源：<https://developer.android.com/training/permissions/requesting>　`[官方文档]`　置信度：高（页面未标日期，待核实）

**D2. Windows `StartupTask`：用户必须先启动过一次；用户随时可关；程序不得覆盖。**
结论：打包桌面应用可在清单里写 `Enabled="true"` 而**不弹同意框**；但「to enable startup functionality, the user must either launch the app at least once, or they must enable startup functionality for the app on the Startup page in Settings」；启用后「the user is in control and can change the enabled state at any time via the Startup page in Settings or the Startup tab in Task Manager」；`RequestEnableAsync`「will not override their choice」；状态枚举含 `Disabled / DisabledByUser / DisabledByPolicy / Enabled`；UWP 自启应用「will start minimized」。
来源：<https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask>　`[官方文档]`　置信度：高

**D3. Windows 标题栏设计规范（可直接当验收数字）。**
结论：标准标题栏高 **32px**；窗口图标 **16×16px**，距左边界 **16px**，垂直居中（32px 高时上下各 8px）；标题距图标或返回按钮 **16px**；**标题栏空白区与非交互元素必须可拖动**；非交互区右键出系统窗口菜单；双击切换最大化/还原；**窗口非激活时标题栏元素应半透明**；图标与 caption buttons 必须始终完整可见，标题可截断加省略号；放入搜索框或头像时标题栏高度增至 **48px**；标题栏颜色应随高对比度与明暗主题调整。
来源：<https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design>（页面 `updated_at: 2026-07-14`）　`[官方文档]`　置信度：高

### E. 微文案语气

**E1. GOV.UK：不用 please、强制 plain English、有禁用词表。**
结论：风格指南 A–Z 条目「please」原文：「There's usually no need to say 'please' or 'please note'」；「Plain English is mandatory for all GOV.UK」；并给出 words to avoid 替换表（agenda→plan、advance→improve、collaborate→work with、combat→solve/fix、commit/pledge→plan to x 等）。
来源：<https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style>　`[官方文档]`　置信度：高

**E2. Microsoft Style Guide「十条」：动词开头、删 you can、不加句号、先说最重要的。**
结论：原文要点——「Use bigger ideas, fewer words」；「Write like you speak」；「Use contractions」；「Get to the point fast（front-load keywords）」；「Be brief」；「When in doubt, don't capitalize（句首大写，不用标题式）」；「Don't use a period or a colon at the end of titles, headings, subheadings, and UI titles」；「Revise weak writing：**start each statement with a verb**，**edit out 'you can'**，avoid *there is / there are*」。示例把「You can access Office apps across your devices…」改为「Store files online, access them from all your devices, and share them with coworkers.」
来源：<https://learn.microsoft.com/en-us/style-guide/top-10-tips-style-voice>（`updated_at: 2026-10-15`）　`[官方文档]`　置信度：高

**E3. 指令文案里不要谈论 UI 元素。**
结论：Microsoft 规定在步骤类文字中「Avoid talking about UI elements. Instead, describe what the customer needs to do」；必须提到时用名称本身、不带「按钮/复选框」这类控件类型词、不带标签末尾的冒号或省略号；错误信息用句首大写并在正文中加引号。
来源：<https://learn.microsoft.com/en-us/style-guide/procedures-instructions/formatting-text-in-instructions>（`updated_at: 2026-12-18`）　`[官方文档]`　置信度：高

---

## 可直接落地的规格

### S1. 首启 30 秒脚本 v2（微光阅读）

设计前提（与 DESIGN v2.4 的关系）：**本脚本要求把「三步引导遮罩」改为「零遮罩 + 示范可读」**，属于规格变更（DESIGN §1.2「首次 `privacy_seen` 门控保留选空间、选书、隐私说明与跳过」与 §3.1 空库条需随之改写），须主会话裁决后再动代码。书房首屏预算不变：空库仍是 **4 项**（菜单、示范纸页、主键、次级）。

| 时刻 | 用户看到 | 用户可做 | 听到 | 硬性验收 |
|---|---|---|---|---|
| 0.0 s | 窗口以 **1280×820 居中**出现（最小 1024×720），标题栏「微光阅读」；**无启动屏、无遮罩、无动画等待**；书房首帧已排印内置示范短篇的标题、作者与第一段（120–180 字，中文 `forest-slow` / 英文 `lantern-bilingual-notes`），字体为正文衬线角色 19px / 1.85 | 焦点默认落在唯一主键「读这一段」 | **静音**（不自动外放任何声景/电台） | 首帧到可读正文 ≤ 1 帧；无 `welcome-onboarding-overlay` |
| 0–3 s | 示范纸页下方一行状态说明（13px muted）：「书房还是空的。这一段是随程序附带的示范短篇。」 | Enter / 空格 / 点击主键；或把 EPUB/PDF/MD/DOCX/TXT 拖进窗口；或点「导入书籍」「浏览微光公版馆」 | 静音 | 状态说明 ≤ 40 字；不出现插画、emoji、统计、推荐 |
| 3–5 s | 点击后 140–200ms 转场进入书页；侧栏已收起；页眉 muted 章节名 + 页脚单处章节进度；上下缘工具**默认不可见** | 滚动 / `PageDown` / ← → | 静音 | 正文首帧可见；无骨架闪烁；示范书不写入阅读史/进度/统计 |
| 5–12 s | 读到第二段；指针移到上缘 44px 内才唤起工具（目录/搜索/排版/划线/专注/更多） | 正常阅读 | 静音 | 工具不自动出现；`motion_frame_requests` 静止期增量为 0 |
| 12–20 s | 选一句 → **140ms 内**出现微墨条（四色墨点 + 纸边注脚 + 页边回响三组）→ 点色点 **180ms 内**显影 + 页边细色标 | 留下第一道墨痕（**第一次「啊哈」**） | 静音；零 Toast、零弹窗、零抢焦点 | 与 §4.1 时限一致；示范书上的墨痕**不写入**真实划线库 |
| 20–30 s | 停手后界面只剩正文、章节名与一处进度 | 可继续读，或 `Esc` / 菜单回书房 | 静音 | 30 秒内**没有任何**系统通知、权限请求、账号请求、套餐提示 |
| 第 2 次打开书房 | 示范纸页换成一行 pull revelation：「把你的书拖进来，或者去公版馆挑一本。」（仅出现一次，可关闭，可在「帮助」重看） | 导入 / 逛公版馆 | 静音 | 只在用户**第二次**回到书房时出现；不占首屏 6 项预算外的常驻项 |

**取消的东西**：三步遮罩（选书房 / 挑一本书 / 安心启程）、步骤条、欢迎页图标、套餐/折扣/来源问卷类提问（微光本就没有，保持）。
**改成 pull revelation 的三条一次性提示**（每条 ≤ 65ch、只出现一次、可关闭、可在「菜单 → 快捷键帮助」重看）：① 首次选文后：「这一句会留在页边。」② 首次打开电台键：「深夜电台从这里进，Esc 回到你刚才那一行。」③ 首次合上书后：「票根只写书名、你选的那句和日期。」

### S2. 三种空状态设计（零书 / 只有一本 / 有很多书）

**状态 A · 零书（`state.books.is_empty()`）**

| 元素 | 规格 |
|---|---|
| 状态说明 | 一行，13px muted，≤ 40 字：「书房还是空的。这一段是随程序附带的示范短篇。」/ "Your study is empty. This is a bundled sample." |
| 示范内容 | 标题 20px/600 衬线、作者 13px muted、正文 16px/1.85、版心 ≤ 680px，120–180 字（现状已实现，保留） |
| 主键（唯一） | **「读这一段」/ "Read this passage"**（`Action::OpenDemo`，示范模式：不入库、不写进度、不写划线、不计阅读时长） |
| 次级 | 「导入书籍」「浏览微光公版馆」（现状保留） |
| 学习线索 | 底部一行（现状已有，保留并按 E2 改写）：「拖入 EPUB / PDF / MD / DOCX / TXT 就能开始读」 |
| 禁止 | 插画、封面墙、推荐、统计、任何引导浮层 |

**状态 B · 只有一本**

| 元素 | 规格 |
|---|---|
| 续读切片 | 书名 + 当前章 + **真实连续原文**（现状已实现：优先已读范围内最近划线 → 章节缓存原文 → 已验证伴读摘要） |
| 主键 | 「接着读」（回存档 CFI，现状已实现） |
| 书列 | **不补第二张书卡**（现状已实现，保留）；书列区只显示这 1 本 |
| 新增一行学习线索 | 13px muted，≤ 40 字：「划一句，页边会留一道墨痕。」/ "Highlight a line and it stays in the margin."（首次出现后即消失） |
| 进度 | 保留百分比，但与 DESIGN §2.3 一致使用 tabular-nums；**不出现「今日分钟」「连续天数」** |

**状态 C · 有很多书（≥ 2 本且有续读点）**

| 元素 | 规格 |
|---|---|
| 布局 | 维持 §3.1：上 `0.60H` 原文切片，下 `0.40H` 书列 + 搜索 / 导入 / 找书；720px 高至少露出一行藏书 |
| 排序 | 书列按最近打开排序，**当前书去重**（现状已实现） |
| 新增一行学习线索 | 仅首次：13px muted：「按书名、作者或标签搜索。」/ "Search by title, author, or tag."（出现一次后消失） |
| 筛空 | 原位「重置」（现状已实现） |
| 禁止 | 网格、封面墙、第二套推荐、「床头七本」这类新分区（会突破 6 项预算） |

### S3. 微文案语气规则（可直接进 i18n 校验）

| 规则 | 规定 | 反例 → 正例 |
|---|---|---|
| 人称 | 第二人称「你 / you」，不用「用户」「大家」 | 「用户可以导入书籍」→「拖进来就能读」 |
| 动词开头 | 每个按钮/说明以动词开头（E2） | 「你可以在这里导入」→「导入书籍」 |
| 删弱化词 | 删「你可以」「there is」「请 / please」 | 「请先选择一间书房」→「挑一间今晚想待着的书房」（仅在保留遮罩时使用） |
| 标点 | 标题/按钮末尾不加句号或冒号；句首大写；中文不用感叹号 | 「进入我的微光书房。」→「进入我的微光书房」 |
| 长度 | 按钮 ≤ 8 字；状态说明 ≤ 40 字；说明段 ≤ 65ch | — |
| 禁用词 | 疗效词、剂量词、评估词、拟人词（沿用 R11 S1）；另加「轻松」「治愈」「沉浸」「仪式感」等形容词 | — |
| 不谈控件 | 不写「点击『X』按钮」，直接写要做的动作（E3） | 「点击导入按钮」→「导入书籍」 |

### S4. 桌面外壳首启参数表

| 项 | 规格 | 依据 |
|---|---|---|
| 窗口 | 首次 1280×820 居中；最小 1024×720（**代码现状已符合**，`crates/desktop/src/main.rs`） | 源码 |
| 标题栏 | 保留系统默认标题栏（32px，标题「微光阅读」）；进入书页后标题改为「《书名》· 微光阅读」；非激活时由系统半透明 | D3 |
| 单实例 | 第二次启动**不得弹错误对话框**，应激活已有窗口；当前实现是 `instance.lock` 失败后 `rfd::MessageDialog` 报「这个书库已由另一个微光阅读窗口打开」（`main.rs`） | 源码 + A1（首启摩擦） |
| 开机自启 | **默认关**；仅在「设置 → 通用与快捷键」由用户开启；不弹系统同意框、不重复请求、尊重 `DisabledByUser`；自启时以最小化/静默启动 | D2 |
| 托盘 | **不做常驻托盘**；后台只保留音频（电台/听书），不保留窗口 | DESIGN §6.1 + R11 C5 |
| 导入旧数据 | 空态次级入口「从别处搬过来」→ 微信读书（自带 `wrk-` 密钥，只存本机）、Kindle `My Clippings.txt`、通用备份 | R02(round2) S4 |
| 通知 | 默认全关；阅读中永不触发；无角标、无弹窗、无声音 | R11 C5 |

### S5. 权限与隐私的最低摩擦写法

| 场景 | 规格 |
|---|---|
| 首启 | **零权限请求**（微光无麦克风/定位/通讯录需求，这是结构性优势，应写进产品页） |
| 任何未来权限 | 就地请求（在用户点那个功能时）、解释「为什么」与「拒绝会失去什么」、可取消、拒绝后功能降级但不报错（D1） |
| 隐私说明 | 从首启第 3 步移到：①「设置 → 关于」常驻一页；② 首次触发 AI 共读 / 纸边释义 / 完读信润色时的**就地**一行说明（≤ 65ch），不弹窗 |
| 账号 | 无账号、无登录、无注册；同步是可选项且在设置里 |

---

## 对微光阅读的建议

### P0 · 立刻做

1. **空库加「读这一段」主键，让示范短篇真的能读**（`crates/desktop/src/app/shelf.rs` 的 `shelf-empty-state` 分支 + 新增 `Action::OpenDemo`）。示范模式必须：入库但不计入书库与阅读史（沿用 DESIGN §3.1「示范不计入书库和阅读史」）、不写 `reading_sessions`、不写划线、退出即丢弃。理由：C1（Loggly 的 demo data 路径）+ A1/A2（价值先于账号）。空库首屏计数仍为 4 项，不违反契约。
2. **把三步遮罩改为「零遮罩 + 3 条 pull revelation」**（`crates/desktop/src/app/modals.rs::render_welcome` 及其 `privacy_seen` 门控）。理由：B1/B2/B3。若保留遮罩，**至少删掉第 1 步「选书房」**（B2 明确反对视觉定制前置），把选空间挪到书房内的「阅读空间」快切（现状已有）。此项是规格变更，须主会话裁决并同步 DESIGN §1.2 与契约 §1。
3. **把隐私说明从首启移走**（第 3 步 → 设置「关于」+ AI 首次触发时就地说明）。理由：D1（就地、可降级）+ A1（Day One 49 秒后才提账号）。
4. **单实例二次启动改为激活已有窗口，不弹错误框**（`crates/desktop/src/main.rs` 的 `instance.lock` 分支）。这是桌面端最容易被骂的首启摩擦。
5. **核清 `store.install_sample()` 在首次启动时到底做了什么**（`main.rs` 调用，行为本轮未核实）。若它在首启就往书库里塞了一本示范书，则「零书空态」在真实首启中根本不会出现，A/B/C 三态的触发条件与脚本 S1 都要按实际数据重排——这是本报告最需要先确认的事实。

### P1 · 值得做

6. **空态补一行状态说明 + 一行学习线索**（S2 的 A/B/C 三态各一行，13px muted，≤ 40 字，出现一次后消失）。理由：C1（系统状态 + 学习线索）。
7. **按 S3 改写首启与空态文案**（现有「内置示范短篇 · 拖入 EPUB / PDF / MD / DOCX / TXT 即可开始阅读」「知道了，先坐一会儿」「稍后自己导入」等），统一动词开头、删「你可以/请」、按钮不加句号。
8. **书页标题栏显示书名**（「《书名》· 微光阅读」），符合 D3 的 32px 默认标题栏，不改自定义标题栏。
9. **开机自启做成默认关的用户开关**（D2），并把「用户可在任务管理器关闭」写进设置页说明一行。
10. **空态加「从别处搬过来」入口**（微信读书 / Kindle clippings / 备份），理由见 round2 R02 S4。

### P2 · 观察 / 待验证

11. **首次进入时是否播放一段极轻的声音**：目前证据只支持「不自动外放」（R11 C5 通知/打断有代价；Day One/Forest/潮汐的录屏都无法判断音频）。若要做，限定为用户点声景键之后，不做首启自动播放。
12. **「30 秒内到达啊哈」是否真的提升留存**：无公开数据（见缺口）。建议把 S1 的 0–3s / 3–5s / 12–20s / 20–30s 四段做成可埋点漏斗，用 5–8 位目标读者做任务测试。
13. **桌面端是否需要「示例书可编辑」**（Day One 的 Welcome Entry 模式，A5）：可作为远期选项，但会与 DESIGN「示范不计入书库」冲突，需另行设计。

---

## 与现有实现的差距（对照 DESIGN.md v2.4、契约与代码路径）

| 事实 / 规范 | 微光现状（本轮实读） | 差距 | 建议 |
|---|---|---|---|
| NN/g：视觉定制不属于首启（B2） | `modals.rs::render_welcome` 第 0 步「1 · 选书房」，5 个主题胶囊（晴空旧书房 / 夏风樟树下 / 浅海晚风号 / 雨夜灯笼巷 / 月夜星砂），可直接 `PickTheme` | **直接冲突**：首启在用户见到任何正文前要求选视觉 | P0-2：删第 1 步或整个遮罩 |
| NN/g：空态要给可直接执行的路径（C1） | `shelf.rs` 空库分支有「导入书籍」（主键）+「浏览微光公版馆」（次级），示范首段只是排印文本；另有 `study-demo-preview-card` 高度为 0 的占位 | **示范不可读**：用户必须先有书才能体验产品 | P0-1：加「读这一段」 |
| NN/g：空态要有系统状态说明（C1） | 空库卡底部只有「内置示范短篇 · 拖入 EPUB / PDF / MD / DOCX / TXT 即可开始阅读」 | 有「怎么填满」的说明，**没有「现在是空的、这不是加载中」的状态说明** | P1-6 |
| 实测样本：账号/权限后置（A1/A2） | 首启第 3 步即隐私说明，第 2 步推荐公版书，全程无账号（符合本地优先） | 隐私说明**前置**；公版书推荐**前置**（用户还没读过任何东西） | P0-2/P0-3 |
| Android：权限就地请求（D1） | 微光当前**无任何权限请求** | 已领先；未来新增权限时按 S5 执行 | 保持 |
| Windows：自启由用户控制（D2） | 本轮未在代码中读到自启实现 | 若后续实现，须默认关 + 尊重 `DisabledByUser` | P1-9 |
| Windows 标题栏规范（D3） | `main.rs` 使用 `TitlebarOptions { title: Some("微光阅读") }`，默认系统标题栏；窗口 1280×820 / 最小 1024×720 | 尺寸合规；**标题不随书名变化** | P1-8 |
| 单实例 | `main.rs` 用 `instance.lock` + `try_lock`，失败即 `rfd::MessageDialog` 报错退出 | 第二次启动是**错误弹窗**而非激活已有窗口 | P0-4 |
| 首启是否真的空库 | `main.rs` 在 `Store::open` 后调用 `store.install_sample()?` | **行为未核实**（见缺口 1），可能使「零书空态」在真实首启不可达 | P0-5 |
| 首屏预算（契约 §1） | 空库仅 菜单 / 空态 / 导入 / 浏览公版馆（4 项）；书房常规 ≤ 6 | S1/S2 的改动**不增加项数**（主键由「导入」换成「读这一段」，次级保留两项） | 无预算风险 |
| 微文案（E1/E2/E3） | 现文案含「即可开始阅读」「知道了，先坐一会儿」「稍后自己导入」「进入我的微光书房」 | 「即可」「稍后」「先…一会儿」偏弱；未见「请」类问题 | P1-7 |

---

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「首启尽量零摩擦」vs「治愈系产品需要仪式感」**：NN/g（B1–B3）与实测时间轴（A1–A3）都指向「尽快给价值」；而潮汐创始人把「大幅留白的首屏」本身当作让用户安静下来的手段（B5），微光的九套空间与窗景也是氛围资产。**两者不必然冲突**（潮汐的留白首页本身就是首个界面，不是遮罩），但「先遮罩再进内容」与两者都冲突。`[推断]`
2. **空状态要「不空」vs「不要装饰内容」**：NN/g 反对完全空态（C1），Material 摘要又要求空状态的图片是**非交互**的（C2，未核）。微光的示范首段属于「内容型空态」，与「非交互图片 + tagline」的最小空态是两条路线；本报告选择前者，理由是 C1 的 Loggly demo data 路径。
3. **Day One 的做法内部也有张力**：4 秒进时间线（A1），但 7–22 秒插入 15 秒指南、25 秒弹通知权限、39 秒弹升级提示——**价值先行并不等于全程无摩擦**。
4. **Page Flows 页面自称「Desktop Examples」，实际录的是 iOS**（URL 为 `/post/ios/onboarding/...`）：标题与内容不一致，引用时必须写明是 iOS。

**缺口（本轮未能核实）**

1. **`store.install_sample()` 的实际行为**（是否写入书库、是否可读、是否计入统计）：本轮未读到实现，**待核实**。它决定 S1/S2 的 A 态在真实首启是否可达。
2. **Page Flows 各录屏的录制日期与 App 版本**：页面均未标注，**待核实**；因此 A1–A3 只能作「相对量级」证据，不能断言是 2026 年现状。
3. **Calm / Headspace / Balance / Notion / Forest / Day One 的首启转化与留存**：无公开一手数据，A4 的相关性是研究者推断。
4. **「50 毫秒形成第一印象」（Lindgaard 等 2005）**：本轮 `source_check` 返回 `missing-evidence`、原刊页面 403，**未核实**，本报告不引用其数值。
5. **Material Design 空状态页原文**（starter content / educational content / best match）：页面为 JS 渲染，仅取到检索摘要，**待核实**。
6. **微光是否已有开机自启 / 托盘实现**：本轮未在所读文件（`main.rs`、`modals.rs`、`shelf.rs`、`mod.rs` 部分）中确认，**待核实**。
7. **小睡眠 / 蜗牛睡眠 / Loóna / Portal / Endel / Oak / Waking Up / Apple Journal / Flomo / 微信读书 / Readwise Reader / Matter / Arc / Things 3 / Linear / Superhuman 的首启细节**：本轮检索配额不足，**均未取得一手证据**（Loóna、Endel、Oak、Portal、Linear、Things、Arc 的猜测 URL 返回 404 或 JS 空页；Apple 官方 Journal 页 404/429）。这些产品在本报告中**不作任何断言**。
8. **中文产品「免登录可用」的当前状态**：仅有潮汐 2021 年的分析（B5）与 2025 年的创始人访谈，**当前版本待核实**。

---

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- NN/g《Designing Empty States in Complex Applications: 3 Guidelines》<https://www.nngroup.com/articles/empty-state-interface-design/> — 空状态三职责、DataDog / Power BI / Loggly 实证截图
- NN/g《Mobile-App Onboarding: An Analysis of Components and Techniques》<https://www.nngroup.com/articles/mobile-app-onboarding/> — 反对首启功能宣传与卡片轮播、视觉定制不属于首启、内容定制才属于
- NN/g《Onboarding Tutorials vs. Contextual Help》<https://www.nngroup.com/articles/onboarding-tutorials-vs-contextual-help/> — push vs pull revelation、Evernote / ArcGIS / Figma / Photoshop 案例
- NN/g《Paradox of the Active User》<https://www.nngroup.com/articles/paradox-of-the-active-user/> — Carroll & Rosson 1987 的转述
- Page Flows 录屏页：Day One <https://pageflows.com/post/ios/onboarding/day-one/>、Forest <https://pageflows.com/post/ios/onboarding/forest/>、Calm <https://pageflows.com/post/ios/onboarding/calm/>、Headspace <https://pageflows.com/post/ios/onboarding/headspace/>、Balance <https://pageflows.com/post/ios/onboarding/balance/>、Notion <https://pageflows.com/post/ios/onboarding/notion/> — 带时间戳的完整首启时间轴
- Day One 官方 Android Release Notes <https://dayoneapp.com/guides/release-notes/android-release-notes/> — 2026.24 简化引导、2026.3 in-app signup、2023.19 Welcome Entry
- 少数派《三段奇遇，三种风格》（2025-03-29）<https://sspai.com/post/97874> — 潮汐创始人关于首屏留白的表述
- 人人都是产品经理《潮汐产品分析报告》（2021-06-11）<https://www.woshipm.com/evaluating/4682231.html> — 免登录可体验六个场景
- Android Developers《Request app permissions》<https://developer.android.com/training/permissions/requesting> — 权限三原则与「解释为什么」的研究结论
- Microsoft Learn《StartupTask Class》<https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask> — 自启的用户控制与状态枚举
- Microsoft Learn《Windows app title bar》<https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design>（2026-07-14）— 32px / 16px / 48px 与行为规范
- Microsoft Style Guide《Top 10 tips》<https://learn.microsoft.com/en-us/style-guide/top-10-tips-style-voice>（2026-10-15）、《Formatting text in instructions》<https://learn.microsoft.com/en-us/style-guide/procedures-instructions/formatting-text-in-instructions>（2026-12-18）
- GOV.UK《A to Z style guide》<https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style> — please / plain English / words to avoid

**本仓库实读（源码与规格）**

- `crates/desktop/src/main.rs` — 窗口 1280×820、最小 1024×720、默认标题栏、`instance.lock` 单实例、`store.install_sample()`
- `crates/desktop/src/app/modals.rs::render_welcome` — 三步引导、步骤条、跳过路径、隐私文案
- `crates/desktop/src/app/shelf.rs` — `extract_demo_first_paragraph`（120/180 字）、`shelf-empty-state`、续读切片与失效位置提示
- `DESIGN.md` v2.4（§1.2 首屏预算、§3.1 书房、§4.1 墨条时限、§6.1 电台、§8 能力表）、`docs/UI_TRIAGE_CONTRACT.md` §1 首屏清单

**降权 / 未采用**

- `m2.material.io` 空状态页、mdui 镜像（已改为无关站点）：JS 渲染或内容漂移，未核。
- `tandfonline.com`（Lindgaard 2005）：403，未核，不引用。
- `apple.com/journal`、`support.apple.com` Journal 指南、`linear.app/docs/start-a-workspace`、`docs.readwise.io` getting-started、Page Flows 的 tide/waking-up/oak/portal/flomo/linear/arc/things：404 / 429 / 仅一般浏览流，无首启证据。
- First Round Review《How Superhuman Built an Engine to Find Product Market Fit》：全文已读，内容是 PMF 度量与路线图，**不含首启引导细节**，仅作背景，不作证据。
- 潮汐其它评测（2016–2019）：版本过旧，仅作趋势旁证。
