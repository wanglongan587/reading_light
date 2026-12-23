# R26 · 首启 30 秒、空状态与微文案语气（第四轮增量）

> 检索时间：2026-12-22。口径：只写「比前三轮更新、更细、可直接落地」的增量；`docs/research/round3/R02-onboarding-first-30-seconds.md` 已覆盖的结论不重复复述，只做**核实 / 修正 / 落地**。
> 证据类型：`[官方文档]` `[一手源码]` `[评测]` `[社区反馈]` `[推断]`。本仓库代码一律标 `[一手源码]`。
> **检索限制（如实记录）**：本轮 `web_search` 全部失败——Exa 持续 429（免费 MCP 配额耗尽），Tavily 无 API key，DuckDuckGo HTML 端点返回人机验证。因此**本报告没有任何一条结论来自搜索结果摘要**，全部证据来自：① 直接 `fetch_content` 权威 URL（Microsoft Learn / GOV.UK / NN/g / W3C / MDN BCD API / GitHub 原始 README）；② 本仓库源码与 DESIGN.md / 契约的实读。Apple HIG（writing / buttons / terminology）为 JS 渲染，未取回，**不作任何断言**。

---

## 摘要（5 条可执行）

1. **第三轮的「零遮罩 + 读这一段」已经落地，但首启首屏 6 项里没有「找书 / 搜索」**：首启（`privacy_seen == false`）时 `shelf.rs` 不渲染常规工具条、也不显示「浏览微光公版馆」，读者必须先点掉右上角隐私便签才能找书；而且只要便签没被点掉，即使已经导入过书，示范卡仍占住 hero 区并继续压掉搜索 / 找书。这是本轮最值得修的一处首启死路。
2. **Windows 官方在 2026-06-27 更新的两份指南正好是微光首启与文案的判据**：`instructional-ui` 明确「不要教基础 / 显而易见 / 复杂功能」「不得遮挡、不得强迫参与、不得重复提示」，并给出「加一个重新显示教学 UI 的设置」优于反复提示；`writing-style` 给出按钮「最多两三个短词」、按钮 / 标签不加句号而 tooltip / 错误 / 对话框用句号、对话框标题与按钮必须构成「问与答」、用 you / we 不用 I / me、**做本地化时不要用缩写**。
3. **Microsoft Style Guide 2026 下半年有一批直接命中微光文案的修订**（What's new 页 `updated_at: 2026-12-18`）：7/2 把「标题与 UI 文本末尾不加标点」收窄为**主要针对句号与冒号**（修正第三轮 E2 的绝对表述）；10/30 把首选术语改为 *dialog box* 并厘清 window / dialog box / pane；11/15 动词条目新增 *select / choose* 指引；4/28 *navigate* 条目补上「为何避免」；5/29 新增 *tooltip* 条目；2025-11-26 *sorry* 条目把 *Oops / Hmm* 从推荐里删除。
4. **WebView2 里不能指望 CSS 自动加中西文间距**：`text-autospace` 在 Chrome / Edge 140（2025-09）只支持 `normal` / `no-autospace`，`auto` / `ideograph-alpha` / `ideograph-numeric` / `insert` 在 Chromium **未实现**（crbug 429178779）；`text-spacing-trim` 自 Chrome / Edge 123 起可用但只管标点挤压。原生面（GPUI）更没有 CSS。所以文案里的盘古之白必须**写在字符串里**，并按 clreq 的口径控制在 **≤ 1/4 汉字宽**、行首行尾不加。
5. **现有文案有 20 条可立即改**（见 §可落地规格 S5），其中三条是结构性的：core 的错误字符串是中文、桌面端多处 `set_error(err.to_string())` 直出，**en-US 界面会显示中文错误**；仍存在多处成功类 Toast（与 AGENTS §1.4 冲突）；「呼吸放慢了」断言了读者的生理状态（疗效承诺）。

---

## 关键发现

### A. 首启：现状核实（对第三轮 R02「待核实」项的逐条回填）

**A1. 零遮罩 + 就地隐私便签 + 示范可读已实现，且预算与 DESIGN v2.5 一致。**
结论：`modals.rs::render_welcome` 已不是三步遮罩，而是书房右上角一张 `first-run-privacy-note`（`absolute().top_6().right_6().w(px(320.))`、`p_4`、`gap_2p5`、`rounded(px(8.))`，仅 `Page::Shelf` 且无弹层时出现，点「知道了」走 `Action::Privacy` 写 `privacy_seen`）。空库 / 首启示范卡 `shelf-empty-state` 含标题（20px/600 正文角色）、作者（13px muted）、可读首段（16px / 1.85 / `max_w 680`）、状态说明行、三条路径「读这一段 / 载入公版示例 / 导入书籍」，首启时隐藏「浏览微光公版馆」。DESIGN §1.2 v2.5 就地修订已把首启计为 6 项。
来源：本仓库 `crates/desktop/src/app/modals.rs`（`render_welcome`）、`crates/desktop/src/app/shelf.rs`（`shelf()` 的 `show_demo_card` 分支）、`DESIGN.md` §1.2 / §3.1 v2.5　证据：`[一手源码]`　置信度：高

**A2. 首启首屏没有「找书 / 搜索」入口，且该缺口会一直持续到读者点掉隐私便签。**
结论：`shelf()` 中 `compact_study_bar()`（搜索 / 找书 / 导入）只在 `!empty_library && !show_demo_card && !is_searching` 时渲染；`show_demo_card = show_hero_area && resume_entry.is_none() && invalid_resume_entry.is_none() && (empty_library || first_run)`，而 `first_run = !privacy_seen`。因此：① 首启首屏 6 项 = 菜单 + 示范卡 + 读这一段 + 载入公版示例 + 导入书籍 + 隐私便签，**没有找书、没有搜索**；② 读者导入了几本书但还没产生可续读位置时，只要 `privacy_seen` 仍为 false，示范卡继续占住 hero 区、继续压掉搜索 / 找书；③ 便签在离开书房页时不消失也不写入 `privacy_seen`，回到书房会再出现。
来源：`shelf.rs`（`show_demo_card` / `compact_study_bar` 条件链）　`[一手源码]`　置信度：高
研究者推断（非源码陈述）：把「载入公版示例」降级为示范卡内的一行文字链接即可在 6 项预算内把「找书」换回来——见 S1。

**A3. 「读这一段」会把示范书装进书库并写阅读史，与 DESIGN v2.5 的裁决冲突（DESIGN 自己已登记为待改实现）。**
结论：`open_demo_passage()` → `demo_passage_book_id()` 在书库没有匹配项时调用 `store.install_catalog_book(demo.id)` 后 `Action::Open`；DESIGN §3.1 v2.5「示范短篇入库冲突」条写明「裁决前的实现（`demo_passage_book_id()` → `store.install_catalog_book` 后直接写阅读史）不符合本条；按本条改实现属 native lane，本轮只落规格」。
来源：`shelf.rs`（`demo_passage_book_id` / `open_demo_passage`）、`DESIGN.md` §3.1 v2.5　`[一手源码]`　置信度：高

**A4. 示范主键没有悬停预热，首次点击要付 WebView 创建成本。**
结论：读者预热只挂在续读条（`on_hover(cx.listener(Self::prepare_reader_on_hover))`）与书行（`note_hovered_book` → 280ms dwell → `maybe_prewarm_reader`）；示范卡的三个按钮都没有 hover 意图钩子。
来源：`shelf.rs`（`prepare_reader_on_hover` / `note_hovered_book` / 示范卡按钮构造）　`[一手源码]`　置信度：中（未实测实际耗时）

**A5. 单实例二次启动仍是错误弹窗（第三轮 R02 P0-4 未落地）。**
结论：`main.rs::run()` 用 `instance.lock` + `try_lock()`，失败即 `anyhow!("这个书库已由另一个微光阅读窗口打开，请先关闭该窗口。")`，`main()` 捕获后弹 `rfd::MessageDialog`（标题「微光阅读」、描述「启动失败：…」）。第二次双击图标得到的是一个错误框而不是激活已有窗口。
来源：`crates/desktop/src/main.rs`　`[一手源码]`　置信度：高

**A6. `store.install_sample()` 的行为仍未定位。**
结论：`main.rs` 在 `Store::open` 之后仍调用 `store.install_sample()?`；本轮在 `crates/core/src/store.rs`（实读约 1–2500 行区间）与 `crates/core/src/library.rs`（前 120 行）中**未找到** `install_sample` 的定义（`install_catalog_book` 同样不在其中，应在其它 `impl Store` 块或 `catalog.rs`）。因此「真实首启时书库是否为空」仍**待核实**；但 A2 的 `empty_library || first_run` 与 `demo_passage_book_id` 的「空库时先装入这一本再打开」注释表明代码路径为「首启可以空库」而设计。
来源：`main.rs`、`store.rs`、`library.rs`　`[一手源码]`　置信度：中（实现未定位）

**A7. 第三方 TTV 实测数据本轮无法更新。**
结论：第三轮引用的 Page Flows 时间轴（Day One 4s / Forest 39s 等）本轮无法复核（搜索不可用 + 页面日期仍未标注）。本轮**不新增任何产品首启秒数**，也不引用未经核实的数字；微光自身的首启耗时**未实测**（无埋点）。
来源：无（本轮检索失败）　`[推断]`　置信度：低　→ 详见「矛盾与缺口」

### B. 教学 UI 与首启该做什么（2026 官方口径）

**B1. Windows 官方《Guidelines for designing instructional UI》（页面 `updated_at: 2026-06-27`）：四条「不要教」+ 三条「不要做」。**
结论：原文要点——教学 UI「has to be used carefully. When overused, it can be easily ignored or annoy the user」；**不要教** fundamental features（「If a user needs instructions to use your app, consider making the app design more intuitive」）、obvious features、complex features；**不要** obscure important information、force users to participate（「Users should be able to ignore instructional UI and still progress through the app」）、display repeat information（「Don't harass the user with instructional UI, even if they ignore it the first time. Adding a setting to display instructional UI again is a better solution」）。正面案例：Movie Moments 首启用教学 UI 引导开始创作而**不遮挡体验**；Windows Mail 在收件箱底部给一条指向 Settings 的提示。
来源：<https://learn.microsoft.com/en-us/windows/apps/design/in-app-help/instructional-ui>　`[官方文档]`　置信度：高
对微光的直接含义：一次性提示必须「可忽略 + 不遮挡 + 不重复 + 可在设置 / 帮助里重看」——微光隐私便签满足前两条，**不满足「可重看」**（点掉后没有任何地方能再看一遍本地优先说明）。

**B2. Windows 官方《Guidelines for app help》（`updated_at: 2026-06-27`）：帮助不能替代直觉设计；帮助必须 Easy to understand / Straightforward / Relevant / Direct / Consistent。**
结论：原文——「If the user is unable to immediately discover and use the critical functions of your app, the user will not use your app. No amount or quality help will change that first impression.」；「A user will not look for help content unless they already has a problem」；三类帮助（instructional UI / in-app help / external help），外链「should be used sparingly」。
来源：<https://learn.microsoft.com/en-us/windows/apps/design/in-app-help/guidelines-for-app-help>　`[官方文档]`　置信度：高

**B3. NN/g《The Four Dimensions of Tone of Voice》：语气可量化，且效应量很小。**
结论：四个维度——formal↔casual、serious↔funny、respectful↔irreverent、matter-of-fact↔enthusiastic；作者用 4 个行业各 2 份只改语气的样张做**在线调查（50 名美国受访者，5 点 Likert）**，成对差异在 *p* < 0.05 上显著，但**实际评分差异只有 0.5–1 分**；结论是「emphasize your chosen tonal qualities without letting them dominate your writing」，并明确「如果用户到达错误页时已经沮丧，或经常看到它，幽默语气会让人烦躁」。
来源：<https://www.nngroup.com/articles/tone-of-voice-dimensions/>　`[官方文档/权威机构]`（原文含方法与样本量）　置信度：高
研究者推断：把微光语气钉在「略 casual / serious / respectful / matter-of-fact」，把 enthusiastic 与 humor 在**错误、空态、无结果**三类面上压到 0——与 NN/g 的错误页建议和 DESIGN 的「不伪造真诚」一致。

### C. 微文案：2026 年的官方规则与修订

**C1. Windows 官方《Writing style》（`updated_at: 2026-06-27`）给出可直接当验收条文的细则。**
结论：三条语气原则 warm and relaxed / ready to lend a hand / crisp and clear；「Lead with what's important」；「Emphasize action」（全应用用主动语态）；「Short and sweet」；称呼——「Always address the user as 'you'」「Use 'we' to refer to your own perspective」「Don't use 'I' or 'me' to refer to the app's perspective」；缩写——「Don't use abbreviations if you're localizing your app, or if your users speak English as a second language」，且首次出现必须解释；句号——**按钮 / 单选 / 标签 / 复选框不加句号，tooltip / 错误 / 对话框用句号**；对话框——标题与按钮必须构成「call and response」，格式全应用一致；按钮——「The longest the text on a button should ever be is a couple short words」，必须用主动语态、表示动作而非反应。
来源：<https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style>　`[官方文档]`　置信度：高

**C2. Microsoft Style Guide《What's new》确认 2026 下半年的一批修订（页面 `updated_at: 2026-12-18`）。**
结论（逐条为页面表格原文）：**2026-12-15** 更新 *Describing alternative input methods*（键盘指令对齐到 *select*）、*AI and bot terms*、*Units of measure / Date and time terms*；**2026-12-01** 新增 *API* 词条、*pop-up* 词条、*context menu* / *shortcut menu* 澄清；**2026-11-15** *Verbs* 增加「选择 *select* / *choose*」指引、*Keys and keyboard shortcuts* 增加 Fn 键；**2026-10-30** *dialog box* 成为首选术语并扩写用法、*window* 厘清与 dialog box / pane 的区别、*permissions* 增加 AI 语境；**2026-07-02** *Top 10 tips* 澄清「标题 / 标题行 / UI 标题末尾不加标点」**主要适用于句号与冒号**；**2026-05-29** 新增 *tooltip* 词条；**2026-04-28** *navigate, navigation* 补上「为何避免」并给出替代词；**2026-04-02** *Describing interactions with the UI* 新增「当后续 UI 文本以 **Select** 开头时用 *choose*」、*pane* 的介词由 on 改为 in；**2025-11-26** *sorry* 词条**把 *Hmm* 与 *Oops* 从推荐中移除**。
来源：<https://learn.microsoft.com/en-us/style-guide/welcome/whats-new>　`[官方文档]`　置信度：高
对第三轮结论的修正：R02 E2 写「标题末尾不加句号或冒号」是**过强表述**，2026-07-02 已收窄；R02 E2 的「删掉 you can / 动词开头」仍成立，但应补上 C1 的按钮 / 标签 / 错误句号分流规则。

**C3. Microsoft《Describing interactions with the UI》（`updated_at: 2026-11-02`）：用与输入方式无关的动词表。**
结论：原文——「use generic verbs that work with any input method. Don't use input-specific verbs, such as *click* or *swipe*」；动词表：**Open**（应用 / 窗格 / 文件 / 快捷菜单；不用于命令与菜单）、**Close**（含对话框、通知、标签；以及「程序遇到问题无法继续」的动作）、**Leave**（网页）、**Go to**（打开菜单 / 去某个标签或位置）、**Select**（按钮、复选框、列表值、链接、菜单项、快捷键）、**Select and hold (or right-click)**、**Clear**（清除复选框勾选）、**Choose**（按偏好选择；或避免与 UI 文本 *Select* 重复）、**Switch / turn on / turn off**（开关）、**Enter**（输入值）、**Move / drag**、**Zoom**。
来源：<https://learn.microsoft.com/en-us/style-guide/procedures-instructions/describing-interactions-with-ui>　`[官方文档]`　置信度：高

**C4. Microsoft《navigate, navigation》：大多数场景避免这两个词。**
结论：原文——「In most situations, avoid using *navigate* (verb) and *navigation* (noun or adjective) because they're formal words that might not localize well」；替代：browse / go to / move through；不要把控件叫 *navigation buttons*，不要把页面叫 *navigation pages*；「never abbreviate it to *nav*」。
来源：<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/n/navigate>　`[官方文档]`　置信度：高

**C5. Microsoft《sorry》：道歉只用于严重问题，且 Oops / Hmm 已被移除。**
结论：原文——「Use *sorry* … only in error messages that notify the customer about a serious problem」，列举四类（数据丢失 / 无法继续使用 / 必须联系支持 / 产品失败）；「Don't apologize for problems that are outside the product, such as a broken link or waiting for a network connection」；示例含「You're not connected. Let's get you back online.」「This task couldn't be completed. Please try again.」。
来源：<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/s/sorry>（What's new 记载 2025-11-26 修订）　`[官方文档]`　置信度：高

**C6. Microsoft《Mouse and mouse interaction terms》（`updated_at: 2026-12-18`）：默认不谈鼠标与指针。**
结论：原文——「Most of the time, don't talk about the mouse, mouse actions, or the pointer unless it's necessary to avoid confusion. Instead, talk about customer interactions with the UI」；需要时说 *click*（不用 *click on*）、*double-click*（连字符）、*hover over / point to*（不用 *mouse over* / *move the mouse pointer to*）、*right-click*、*drag*（不用 *click and drag* / *drag and drop*）；指针一律用 *pointer*，*cursor* 只用于技术受众或文本插入点。
来源：<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/term-collections/mouse-mouse-interaction-terms>　`[官方文档]`　置信度：高

**C7. GOV.UK《A to Z style guide》：click → select；please 通常不必要；强制 plain English + 禁用词表。**
结论：原文——「**click**：Don't use 'click' when talking about user interfaces because not all users click. Use 'select'. You can use 'right-click' …」；「**please**：There's usually no need to say 'please' or 'please note'」；「**Words to avoid**：Plain English is mandatory for all of GOV.UK」，表中含 agenda→plan、advance→improve、collaborate→work with、combat→solve/fix、commit/pledge→plan to x、counter、strengthening→increasing/concentrating/adding、tackle→stop/solve/deal with、transform→描述具体在改什么、utilise→use；并「Avoid using metaphors」，含 drive→create/cause/encourage、drive out→stop/avoid/prevent、going/moving forward→from now on / in the future；「**sign in or log in**：Use sign in rather than log in … Do not use login as a noun」。
来源：<https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style>　`[官方文档]`　置信度：高（本轮实读原文条目；未在页面找到 "ensure" / "e.g." 条目）

### D. 空状态、无结果与错误

**D1. NN/g 空状态三职责（本轮回原文复核，含一条第三轮未写的细则）。**
结论：① 系统状态——「Totally empty states cause confusion about how and whether the system is working」，且**先显示「No records」再被内容替换**是「a worse, yet equally common scenario」，会让用户「develop a severe distrust of and distaste for the application」；② 学习线索（pull revelation）——DataDog「Star your favorites to list them here」、Power BI「最近查看」说明；③ 直接路径——Loggly 两条路：接数据源**或载入 demo 数据**。结论段另加一条第三轮未引的细则：「When a process is running, use progress indicators … If there is no relevant data to display after a process has completed, use the empty space to provide a system-status message」。
来源：<https://www.nngroup.com/articles/empty-state-interface-design/>　`[官方文档/权威机构]`　置信度：高
对微光的直接含义：示范卡 + 「载入公版示例」正好是 Loggly 的两条路径；但**加载中**与**加载完为空**必须分开——首启时书房首帧就是内容，没有中间态，现状合规；书页加载骨架另有 `reader-loading-skeleton`。

**D2. NN/g 无结果页三原则：必须回显查询并给出前进路径。**
结论：① 「Clearly explain that there are no matching results」，且必须放在**主体内容区、足够显眼**（NexTag 的例子：说明文字又小又挤在 logo 与第一个粗体标题之间，眼动仪显示**零注视点**）；② 「Offer a path forward」——保留原查询便于修改、给相似查询 / 拼写建议、建议换词或减词；③ 「Don't mock the user」——幽默在无结果页极易被读成嘲笑（Help-U-Sell 的困惑表情图）。正面样本 Food.com：大号粗体「Sorry, no results were found」+ 改词建议。
来源：<https://www.nngroup.com/articles/search-no-results-serp/>　`[官方文档/权威机构]`　置信度：高
对微光的直接含义：`shelf-filter-empty-state` 与 `journal-filter-empty` 都没有回显查询词，也没有「换个词 / 减少词」的建议——见 S5 第 3 条。

**D3. NN/g 错误信息指南：十条可当验收条文。**
结论：可见性——靠近错误源、冗余且可访问的指示（不只靠颜色 / 动画）、**按影响分级**（toast / banner 用于几乎不需要交互的问题，模态框留给严重错误）、**不要过早报错**（「Presenting errors too early is a hostile pattern」）。沟通——说人话（避免术语；错误码只在诊断时显示）、精确描述问题（「An error occurred」缺上下文）、给建设性建议、**正面语气且不责怪用户**（「Don't use phrasing that blames users … such as *invalid*, *illegal*, or *incorrect*」）、**避免幽默**（「Avoid humor since it can become stale」）。效率——预防常见错误、**保留用户输入**、减少纠错成本（给可点的修复项）、简洁解释系统如何工作。
来源：<https://www.nngroup.com/articles/error-message-guidelines/>　`[官方文档/权威机构]`　置信度：高（页面配图时间戳 2023-04）

### E. 中英混排与双语对齐（可直接落到字符串）

**E1. W3C clreq：汉字与西文 / 数字之间 ≤ 1/4 汉字宽，行首行尾不加。**
结论：原文（横排）——「原则上，汉字与西文字母、数字间使用不多于四分之一个汉字宽的字距或空白。但西文、数字出现在行首或行尾时，则无须加入空白」；并规定「在中文点号前后、中文开始夹注符号之后、结束夹注符号之前的西文字母或数字，其前后不做字距调整」；均排时「各西文词组间、阿拉伯数字间的空格，以及西文字母与阿拉伯数字之间不使用均排」。
来源：<https://www.w3.org/TR/clreq/>　`[官方文档/标准]`　置信度：高
对微光的直接含义：原生面是 GPUI 排版，**没有任何 autospace 机制**，只能靠字符串里手写空格；且因为无法控制行首行尾，宁可接受偶发的行首空格，也不要去掉空格。

**E2. CSS `text-autospace` 在 Chromium / WebView2 尚不可用（2026-12-22 BCD 快照）。**
结论：BCD（`version: 8.1.14`，`timestamp: 2026-12-22`）：`text-autospace` 属性本身 Chrome / Edge **140**（2025-09-02 / 2025-09-05）起支持，但仅 `normal` 与 `no-autospace`；`auto`、`ideograph-alpha`、`ideograph-numeric`、`insert` 在 Chrome / Edge / Opera / Samsung **均 `version_added: false`**（Chromium 跟踪单 crbug 429178779），Firefox **145**（2025-11-11）与 Safari **18.4**（2025-03-31）全支持，Safari **27**（2026-09-14）补上 `insert`。另：`text-spacing-trim` 自 Chrome / Edge **123**（2024-03）起支持，Firefox / Safari 尚未实现（WebKit 252068）。
来源：<https://bcd.developer.mozilla.org/bcd/api/v0/current/css.properties.text-autospace.json>、<https://bcd.developer.mozilla.org/bcd/api/v0/current/css.properties.text-spacing-trim.json>　`[一手数据]`　置信度：高
对微光的直接含义：DESIGN §2.4 已用 `text-spacing-trim: space-all`（合规）；**不要**指望 `text-autospace` 替文案补空格，WebView2 里写了也无效。

**E3. 《中文文案排版指北》：空格、全角标点、数字半角的具体规则。**
结论：中英文之间、中文与数字之间加空格；数字与单位之间加空格（**度数 / 百分比与数字之间不加**）；全角标点与其他字符之间不加空格；不重复使用标点；数字用半角；专有名词大小写正确；并指出 `text-spacing` / `-ms-text-autospace` 「目前并未普及……Windows 等用户界面目前并不存在这个特性」。采用方含 Apple 中国、Microsoft 中国、少数派。
来源：<https://github.com/sparanoid/chinese-copywriting-guidelines>（README.zh-Hans.md）　`[社区规范]`　置信度：中（社区规范，非标准；与 clreq 不冲突）

### F. 现有实现的结构性文案问题（源码核实）

**F1. core 错误是中文 anyhow 字符串，桌面端直出 → en-US 界面出现中文错误。**
结论：`crates/core/src/store.rs` 的校验错误全部是中文（如「手账私密锁已开启，请先解锁手账后再写入。」「不支持的书架状态」「划线文字过长」「批注请控制在 1000 字以内」「OPDS 书源地址必须以 http:// 或 https:// 开头」）；桌面端多处 `self.set_error(err.to_string())`（`shelf.rs::open_demo_passage`、`mood_journal.rs` 的保存 / 删除 / 重试路径）把原文直接送进 toast。`set_error` 通道不区分语言。
来源：`store.rs`、`shelf.rs`、`mood_journal.rs`　`[一手源码]`　置信度：高

**F2. 成功类 Toast 仍存在，且与撤销条信息重复。**
结论：`load_sample_classics` 成功时 `self.notice = Some("已载入 {added} 本公版示例")`；`undo_pending_journal_delete` 成功后 `set_notice("已恢复刚才删除的手账。")`；`retry_failed_journal_delete` 成功后 `set_notice("已完成手账删除。")`；`start_breathing_session` 成功后 `set_notice("已开始呼吸：…")`。这些都走 `modals.rs::render_floating_toast`（`global-floating-toast`，带 `Check` 图标）。AGENTS §1.4 明列「成功 Toast」为禁止项；契约 §3 只要求在**划线成功**这一事件源抑制，并保留全局错误通道。
来源：`shelf.rs`、`mood_journal.rs`、`modals.rs`、`AGENTS.md` §1.4、`docs/UI_TRIAGE_CONTRACT.md` §3　`[一手源码]`　置信度：高

**F3. 「呼吸放慢了」是疗效承诺，且提出了一个没有按钮的问题。**
结论：`breath_room_ending()` = 「呼吸放慢了。要不要把屏幕放下？」/ "Your breathing has slowed. Want to put the screen down?"；同一文件的 `breath_room_intro()` 已经用了合规措辞「只帮你把呼吸放慢」。程序无法知道读者的呼吸是否变慢。
来源：`mood_journal.rs`（`breath_room_ending` / `breath_room_intro`）　`[一手源码]`　置信度：高

**F4. i18n 双语存在语义漂移（不是长度问题）。**
结论：`web/src/shared/i18n.ts` 中 `noStationSelected` ZH「深夜微光频道」vs EN "Midnight Sanctuary"；`statusOffline` ZH「离线温柔续播中」vs EN "Offline ambient fallback"（中文承诺「续播」，英文说的是 fallback）；`nextSegment` ZH「切换夜话段落」vs EN "Next voice segment"。另有语法 / 术语问题：EN "Start 1-Min Breathe"（`mood_journal.rs`）、"Listening…" 对应中文「正在回应…」、`pureGlowHint` EN 用 "canvas"、EN "Open TOC"、EN "Want"（书架筛选段与 `i18n.rs::book_status`）。
来源：`web/src/shared/i18n.ts`、`mood_journal.rs`、`shelf.rs`、`crates/core/src/i18n.rs`　`[一手源码]`　置信度：高

**F5. `i18n.rs` 的覆盖面很窄，`tr()` 散落在各 rs 文件里。**
结论：`crates/core/src/i18n.rs` 只提供 `pick` / `book_status` / `mood_name` / `catalog_category` 四组；其余全部是各文件内联的 `self.tr(中文, 英文)`，没有单一词表、没有长度与术语校验、没有错误码映射。
来源：`crates/core/src/i18n.rs`　`[一手源码]`　置信度：高

---

## 可直接落地的规格

### S1. 首启脚本 v3（微光阅读 · 桌面）

与 v2 的差别：v2 假设「零遮罩」是待裁决的规格变更；**v3 以已落地的实现为基线**，只补 4 处：① 把「找书」换回 6 项预算；② 主键默认焦点；③ 示范主键的悬停预热；④ 隐私说明「可重看」。预算不变（6 项），零遮罩不变，零权限请求不变。

**预算（首启，`privacy_seen == false`，默认视口）**：菜单 ① + 示范卡 ② + 「读这一段」③ + 「导入书籍」④ + 「找书」⑤ + 隐私便签 ⑥ = **6**。「载入公版示例」改为示范卡底部的一行**文字链接**（`13px muted` + `accent` 下划线，命中区 ≥ 32px 高），不占按钮位；「浏览微光公版馆」在首启不出现（找书已可达）。→ **需修订 DESIGN §1.2 v2.5 就地修订条与 §3.1 v2.5「空库三条路径」条**（把三条路径改为「读这一段 / 导入书籍 / 找书」+ 文字链接「载入三本公版示例」）。

| 时刻 | 读者看到 | 读者可做 | 听到 | 硬性验收 |
|---|---|---|---|---|
| 0.0 s | 窗口 1280×820 居中（最小 1024×720）；系统标题栏「微光阅读」；**无启动屏、无遮罩、无等待动画**。书房首帧：示范卡（标题 20px/600、作者 13px muted、首段 16px/1.85、版心 ≤ 680px、状态行 13px muted、底部提示行 13px muted）+ 右上隐私便签（320px 宽、`p_4`、`gap 2.5`、`rounded 8`） | 键盘焦点默认落在「读这一段」；Enter / Space 激活；或把 EPUB / PDF / MD / DOCX / TXT 拖进窗口 | **静音**（不自动外放声景 / 电台） | 首帧即有可读正文；无 `welcome-onboarding-overlay`；静止态 `motion_frame_requests` 增量为 0 |
| 0–3 s | 状态行：「书房还是空的。这段是随程序附带的示范短篇。」；底部提示：「把 EPUB、PDF、MD、DOCX 或 TXT 拖进窗口」；便签两行短句（见 S5 第 10 条） | 读这一段 / 导入书籍 / 找书 / 拖文件 / 点便签「知道了」 | 静音 | 状态行 ≤ 40 字；便签正文每行 ≤ 65ch；不出现插画、emoji、统计、推荐、封面墙 |
| 3–5 s | 点「读这一段」后 140ms 进入转场（`--ease-out`），侧栏收起；书页首帧为真实正文；页眉 muted 章节名 + 页脚单处章节进度；上下缘工具默认不可见 | 滚动 / `PageDown` / ← → | 静音 | 正文首帧可见；无骨架闪烁；**示范书在真正翻开前不写进度 / 划线 / 阅读史**（A3，当前实现未达标） |
| 5–12 s | 正常阅读；指针进入上缘 44px 内才唤起工具 | 阅读 | 静音 | 工具不自动出现 |
| 12–20 s | 选一句 → 140ms 内出现微墨条（四色墨点 + 形状区分 + 纸边注脚 + 页边回响）→ 点色点 180ms 内显影 | 留下第一道墨痕（第一次「啊哈」） | 静音；零 Toast、零弹窗、零抢焦点 | 与 DESIGN §4.1 时限一致；成功划线不出 `global-floating-toast` |
| 20–30 s | 停手后只剩正文、章节名与一处进度 | 继续读，或 `Esc` / 菜单回书房 | 静音 | 30 秒内**没有任何**系统通知、权限请求、账号请求、套餐提示 |
| 第 2 次回到书房 | 示范卡仍在（若书库为空）或被续读切片替换；**隐私便签若仍未确认则再出现一次**（现状）→ 改为：便签在读者第一次翻开任何书后不再出现 | 导入 / 找书 / 搜索 | 静音 | 便签最多出现 2 次（首启 + 首次回书房），此后只在「设置 → 关于」可查 |

**一次性提示（pull revelation）规格**：每条 ≤ 65ch、只出现一次、可关闭、可在「菜单 → 快捷键帮助」重看（B1：不要重复提示，给一个重新显示的入口）。三条：① 首次选文后「这一句会留在页边。」② 首次打开电台键「深夜电台从这里进，Esc 回到你刚才那一行。」③ 首次合上书后「票根只写书名、你选的那句和日期。」

**首启埋点（本地、零网络）**：在现有诊断日志里记 5 个时间戳——`t_window_created`、`t_first_frame_rendered`、`t_demo_click`、`t_reader_first_frame`、`t_first_highlight`；用 5–8 位目标读者做任务测试，验证「0–5s 见到正文 / 12–20s 留下第一道墨痕」。**不新增任何联网统计。**

### S2. 空状态文案表（9 态）

视觉通则（对全部 9 态）：容器 `rounded 8` + `1px text@12%` 描边 + `paper` 底；图标 ≤ 22px muted（不做插画墙、不做教程关卡）；标题用正文角色 17–20px，说明 13px muted；每态最多 **1 个主键**；空态**必须**同时给「系统状态」+「一条可执行路径」（D1）；无结果态**必须**回显查询词（D2）。

| 态 | 现状（实读） | 建议 ZH | 建议 EN | 主键 / 路径 |
|---|---|---|---|---|
| 1 零书 | 「书房还是空的。这一段是随程序附带的示范短篇。」+「把 EPUB / PDF / MD / DOCX / TXT 拖进窗口就能读」+ 三按钮 | 「书房还是空的。这段是随程序附带的示范短篇。」+「把 EPUB、PDF、MD、DOCX 或 TXT 拖进窗口」 | "Your study is empty. This passage ships with the app." + "Drag an EPUB, PDF, MD, DOCX, or TXT into the window" | 读这一段（主）/ 导入书籍 / 找书；文字链接「载入三本公版示例」 |
| 2 只有一本 | 续读切片（书名 + 当前章 + 真实连续原文）+「接着读」；书列只 1 本 | 追加一行学习线索（首次出现后消失）：「划一句，页边会留一道墨痕。」 | "Highlight a line and it stays in the margin." | 接着读（唯一主键） |
| 3 多本 | 续读切片 + 书列（最近打开排序、当前书去重）+ 搜索 / 导入 / 找书 | 首次追加一行：「按书名、作者或标签搜索。」 | "Search by title, author, or tag." | 接着读（主）；搜索 / 找书为次级 |
| 4 搜索 / 筛选无结果（书房） | 「当前筛选条件下暂无匹配书籍」+「清空搜索关键词，或切回「全部」」+「重置筛选」 | 标题：「「{query}」没有匹配的书」（无查询词时：「没有符合当前筛选的书」）；副行：「换个词、减少词，或把筛选切回全部。」 | "No books match \"{query}\"" / "Try another word, fewer words, or set the filter to All." | 重置筛选（保留输入框里的原查询，勿清空） |
| 5 搜索 / 筛选无结果（手账） | 「没有符合当前筛选的记录」+「重置筛选」 | 「「{query}」没有匹配的手账」/「没有符合当前筛选的手账」；副行：「换个词，或把筛选切回全部。」 | "No entries match \"{query}\"" / "Try another word, or set the filter to All." | 重置筛选（保留原查询） |
| 6 离线 | 电台：`statusOffline`「离线温柔续播中」/ "Offline ambient fallback" | 「离线：正在播放本地声景」 | "Offline: playing a local soundscape" | 无（状态行，不加按钮）；若功能不可用则给「重试」 |
| 7 首次听书 | **本轮未读取 `features.rs::drawer_tts` / `reader.rs`，现状待核实** | 目标：「听书会从你停下的这一句开始念。」+ 主键「开始听书」 | "Read aloud starts from the line you stopped at." + "Start reading aloud" | 开始听书（唯一主键）；不自动播放 |
| 8 首次电台 | `firstEntryHint`「拖动下方标尺调频，点击右侧调音台调节窗景与灯色」；`stationsEmpty`「暂无可用电台频道」；`noStationSelected`「深夜微光频道」 | 首入：「拖动标尺调频；调音台可以调窗景和灯色。」；空台：「还没有可用的电台。」+ 主键「浏览全部电台」；默认台名与 EN 对齐 | "Drag the dial to tune. The console shapes the window and lamp." / "No stations available yet." + "Browse all stations" | 浏览全部电台（唯一主键）；不自动外放 |
| 9 手账空 | 「这里还很安静。」+「在左侧写下随笔，或在书页中存下句子与完读纸签，都会沉淀在这里。」 | 「还没有手账。」「在书写区写一段，或在书页里存下一句。」 | "No journal entries yet." / "Write a note, or save a line from a book." | 无主键（书写区本身即入口）；不出现插画、统计、鼓励语 |
| 10 手账锁态 | 「手账已上锁」+「私密锁开启期间，随笔、检索、书摘卡、明信片与导出均已隐藏保护。」+「解锁手账」 | 保持；仅把「均已隐藏保护」改为「都已隐藏」 | "Entries, search, quote cards, postcards, and exports stay hidden while locked." | 解锁手账（唯一主键）；不泄露条数 / 时间 / 颜色 / 摘要（契约 §1） |

### S3. 微文案规则（可直接进 i18n 校验）

**语气定位（B3）**：formal↔casual 取「略 casual」；serious↔funny 取「serious（错误 / 空态 / 无结果处 humor = 0）」；respectful↔irreverent 取「respectful」；matter-of-fact↔enthusiastic 取「matter-of-fact（不承诺疗效、不伪造真诚）」。

**硬规则**

| 规则 | 规定 | 依据 |
|---|---|---|
| 人称 | 读者一律「你 / you」；应用自称「我们 / we」；**不用「我 / I / me」**；不用「用户 / 大家」 | C1 |
| 动词开头 | 按钮、状态说明、步骤一律动词开头；主动语态 | C1、C2 |
| 删弱化词 | 删「你可以 / 请 / 即可 / 稍后 / 先…一会儿」；英文删 *you can* / *there is* | C1、C7 |
| 输入无关动词 | 用 打开 / 关闭 / 前往 / 选择 / 选用 / 输入 / 切换 / 打开开关 / 关闭开关 / 移动 / 拖动 / 缩放 / 清除；**不用「点击 / 单击 / 滑动」**（EN 不用 *click on* / *swipe*）；必须提鼠标时用 *click* / *double-click* / *right-click* / *hover over* | C3、C6、C7 |
| 术语 | 不用 *navigate / navigation*（改 浏览 / 前往 / 逐页移动）；不用 *login* 作名词；不用 *canvas* / *TOC* 这类技术词；做本地化时尽量不用缩写 | C4、C7、C1 |
| 长度 | 按钮 ZH ≤ 6 字 / EN ≤ 3 词；状态说明 ZH ≤ 40 字；说明段每行 ≤ 65ch（DESIGN §2.3 的既有规格；**外部权威来源未核到字符上限**，Microsoft 只给「按钮最多两三个短词」） | C1、DESIGN §2.3 |
| 标点 | 按钮 / 标签 / 单选 / 复选框**不加句号**；tooltip / 错误 / 对话框**用句号**；标题末尾不加句号或冒号（2026-07-02 起为主要针对句号与冒号）；中文不用感叹号；不重复标点 | C1、C2、E3 |
| 道歉 | 只在数据丢失 / 无法继续 / 必须联系支持 / 产品失败时用「抱歉 / sorry」；不为断网、失效链接等产品外问题道歉；**不用 Oops / Hmm / 哎呀** | C5 |
| 错误 | 靠近错误源；说人话；精确描述；给可执行建议；**不用 invalid / illegal / incorrect / 非法 / 无效 / 错误操作**；不幽默；保留用户输入；能一键修复就给按钮 | D3 |
| 不谈控件 | 不写「点击『X』按钮」；不写「在左侧 / 下方 / 右侧」（窄窗会错）；用动作本身代替位置 | C1、C3 |
| 中英对齐 | 同一 key 的 zh / en 信息单元与顺序一致；不允许一边两句一边一句；不允许一边承诺一边技术描述（F4 的三条漂移） | F4 |
| 混排 | 中西文之间、中文与数字之间加空格；数字与单位之间加空格（百分比 / 度数除外）；全角标点前后不加空格；数字半角；中文列举用「、」+「或」，**不用 " / "** | E1、E3 |
| 不可用 CSS 兜底 | WebView2 的 `text-autospace` 不可用（E2），原生面无 CSS → 空格必须写在字符串里 | E2、E1 |
| 门禁建议 | 新增 `scripts/check-copy.mjs`（尚未存在）：① zh / en 同 key 存在且非空；② 按钮长度；③ 禁用词表；④ 中西文之间缺空格；⑤ 标题 / 按钮末尾标点；⑥ 「点击 / click on / navigate / login / Oops」黑名单。**AGENTS §6 门禁表未列此脚本，需先登记再启用** | 本报告 |

**禁用词表（30 条）**　① 你可以 ② 请 ③ 即可 ④ 稍后 ⑤ 敬请 ⑥ 务必 ⑦ 恭喜 ⑧ 成功（作 Toast / 通知用） ⑨ 太棒了 ⑩ 轻松 ⑪ 治愈（作疗效承诺用） ⑫ 沉浸 ⑬ 仪式感 ⑭ 打卡 ⑮ 连续天数 ⑯ 排名 ⑰ 热度 ⑱ 徽章 ⑲ 精选 / 推荐（无算法依据时） ⑳ 有效 / 无效 / 非法 / 错误操作 ㉑ 点击 / 单击（改 选择 / 打开） ㉒ 导航（作动词） ㉓ 登录（作名词） ㉔ 哎呀 / 糟糕 / Oops / Hmm ㉕ 抱歉（用于产品外问题） ㉖ 赋能 ㉗ 打造 ㉘ 闭环 ㉙ 抓手 ㉚ 让我们一起
英文对应禁用：*you can*, *please*, *simply*, *just*, *navigate*, *click on*, *login*（名词）, *invalid / illegal / incorrect*, *Oops / Hmm*, *empower*, *leverage*, *utilise*, *tackle*, *transform*, *going forward*, *drive*, *seamless*, *delight*, *amazing*, *congrats*, *success!*（Toast）, *streak*, *badge*, *leaderboard*, *trending*, *curated*（无依据）, *healing / therapeutic*, *immersive*, *ritual*, *journey*（作功能名之外的比喻）。

**推荐词表（30 条）**　① 读 ② 接着读 ③ 打开 ④ 关闭 ⑤ 收起 ⑥ 前往 ⑦ 选择 ⑧ 选用 ⑨ 输入 ⑩ 拖动 ⑪ 移动 ⑫ 清除 ⑬ 重置 ⑭ 重试 ⑮ 撤销 ⑯ 保留 ⑰ 留在书架 ⑱ 存下 ⑲ 划线 ⑳ 换一封 ㉑ 找书 ㉒ 导入 ㉓ 导出 ㉔ 备份 ㉕ 恢复 ㉖ 锁定 / 解锁 ㉗ 隐藏 ㉘ 稍后再说（仅用于可延后项） ㉙ 只存在这台电脑上 ㉚ 慢慢来（仅用于「不催促」语境，不作承诺）
英文对应推荐：*Open*, *Close*, *Go to*, *Select*, *Choose*, *Enter*, *Switch*, *Turn on / off*, *Move*, *Drag*, *Zoom*, *Clear*, *Reset*, *Retry*, *Undo*, *Keep*, *Save*, *Hide*, *Browse*, *Move through*, *Start*, *Stop*, *Read this passage*, *Continue*, *Find books*, *Import*, *Export*, *Back up*, *Restore*, *stays on this machine*。

**错误文案模板**（四段式，≤ 2 句）：`[发生了什么（说人话，不甩锅）]。[接下来会发生什么 / 你的数据怎样]。` + 一个可点的修复动作。示例：
- 现状：「手账私密锁已开启，请先解锁手账后再删除。」→ 建议：「手账已上锁，这篇没有删除。先解锁手账，再删一次。」
- 现状（core）：「OPDS 书源地址必须以 http:// 或 https:// 开头」→ 建议：「书源地址要以 http:// 或 https:// 开头。」
- 现状（EN 侧技术腔）："Saved reading spot for \"X\" could not be resolved" → "We couldn't find where you left off in \"X\". Your notes and highlights are safe."

**按钮命名一致性表（全应用）**

| 语义 | ZH | EN | 现状不一致处 |
|---|---|---|---|
| 关闭 / 收起浮层 | 收起 | Close | 「收起找书」/ "Done"、「收起搜索」/ "Close"、手账「收起」/ "Close"、条目「收起」/ "Less" |
| 导入 | 导入书籍 | Import | 示范卡 "Import Book" vs 常规条 "Import" |
| 目录 | 打开目录 | Open contents | 「从目录定位」/ "Open TOC" |
| 取消（破坏性确认的否定键） | 保留 + 对象（留在书架 / 保留划线 / 保留手账） | Keep + object | 现统一为「保留」/ "Keep" |
| 重试 | 重试 | Retry | 「重试打开」/ "Retry"、「重试保存回答」/ "Retry Save" |
| 撤销 | 撤销 | Undo | 一致 |
| 不再提示 | 不再提示 | Don't show again | 现 EN 为 "Hide" |
| 放弃草稿 | 放弃 | Discard | 现为「取消」/ "Clear" |

### S4. 双语对齐方法（可执行）

1. **单一词表**：把散落的 `self.tr(zh, en)` 收敛为 `docs/copy/GLOSSARY.md` + 代码内 `const` 表；`crates/core/src/i18n.rs` 扩成同构表（现在只有 4 组）。**core 错误必须带错误码**（如 `E_JOURNAL_LOCKED`），桌面端按码取本地化文案，停止 `err.to_string()` 直出（F1）。
2. **结构对齐检查**：同一 key 的 zh / en 句子数、动作数、是否含「否定」必须一致；F4 三条漂移即此类。
3. **长度对齐**：按钮 ZH ≤ 6 字 / EN ≤ 3 词；说明每行 ≤ 65ch；隐私便签这类多句内容拆成多行，每行独立成义（C1 的「short and sweet」）。
4. **标点对齐**：ZH 全角 + 「」；EN 半角 + “ ”；数字半角；千位分隔（EN）。
5. **术语锁定**：书架状态（想读 / 在读 / 已完读 / 搁置）四处必须同源（`i18n.rs::book_status`、`shelf.rs` 筛选段、书卡状态、契约）；EN 的 "Want" 统一改 "Want to read"。
6. **回译抽检**：每轮抽 10 条让另一位 reviewer 只看 EN 反推 ZH，语义不等即判漂移。

### S5. 现有文案修订清单（20 条，均为本轮实读原文）

> 行号说明：本轮按文件区间实读，未逐行编号；下表用**锚点**（函数名 / `debug_selector` / 稳定短语）定位，可直接搜索定位。

| # | 位置（锚点） | 原文 ZH / EN | 建议 ZH / EN | 理由与依据 |
|---|---|---|---|---|
| 1 | `shelf.rs` 示范卡底部提示 | 「把 EPUB / PDF / MD / DOCX / TXT 拖进窗口就能读」/ "Drop an EPUB, PDF, MD, DOCX, or TXT file here to read it" | 「把 EPUB、PDF、MD、DOCX 或 TXT 拖进窗口」/ "Drag an EPUB, PDF, MD, DOCX, or TXT into the window" | 中文不用 " / "（E3）；EN 不说 "here"（整窗可拖放）；去掉「就能读」的弱化尾巴 |
| 2 | `shelf.rs` 示范卡状态行（非空库分支） | 「还没翻开过书。这一段是随程序附带的示范短篇。」 | 「还没翻开过任何书。这段是随程序附带的示范短篇。」 | 补宾语；去指示词「这一段」 |
| 3 | `shelf.rs` `shelf-filter-empty-state` 标题 | 「当前筛选条件下暂无匹配书籍」/ "No books match your current filter" | 「「{query}」没有匹配的书」（无查询词时「没有符合当前筛选的书」）/ "No books match \"{query}\"" | D2：必须回显查询、放在主体内容区 |
| 4 | 同上副行 | 「清空搜索关键词，或切回「全部」」/ "Clear the search, or switch back to All" | 「换个词、减少词，或把筛选切回全部。」/ "Try another word, fewer words, or set the filter to All." | 不谈 UI 元素；给 D2 要求的「前进路径」；重置时**保留输入框原查询** |
| 5 | `shelf.rs` `shelf-invalid-resume-notice` 标题 | 「《{}》上次的续读位置暂时失效」/ "Saved reading spot for \"{}\" could not be resolved" | 「《{}》的续读位置失效了」/ "We couldn't find where you left off in \"{}\"" | 中英语义对齐；EN 去技术腔；用 we（C1）；不甩锅（D3） |
| 6 | `shelf.rs` 失效提示两个按钮 | 「重试打开」/ "Retry"；「从目录定位」/ "Open TOC" | 「重试」/ "Retry"；「打开目录」/ "Open contents" | 动词开头；EN 不用缩写 TOC（C1 本地化）；按钮 ≤ 3 词 |
| 7 | `shelf.rs` 导入按钮 | 示范卡 "Import Book"；常规条 "Import" | 统一 "Import"（中文统一「导入书籍」） | 按钮命名一致性（C1） |
| 8 | `shelf.rs` / `mood_journal.rs` 关闭类按钮 | 「收起找书」/ "Done"；「收起搜索」/ "Close"；手账「收起」/ "Close"；条目「收起」/ "Less" | 统一「收起」/ "Close" | 同一语义四种写法 |
| 9 | `shelf.rs` 筛选段 + `i18n.rs::book_status` | 「想读」/ "Want" | 「想读」/ "Want to read" | "Want" 单独成词不成句；两处同源必须一起改 |
| 10 | `modals.rs` `first-run-privacy-note` 正文 | 「书库、划线、手账和检索都存在这台电脑上。只有你主动触发 AI 共读、纸边释义或完读信时，才把当次那一小段发给你的模型。」/ EN 单段长句 | 拆两行：「书库、划线、手账和检索都只存在这台电脑上。」「只有你主动触发 AI 共读、纸边释义或完读信时，才把那一小段发给你的模型。」/ "Your library, highlights, journal, and search stay on this machine." / "Only when you ask for AI reading, a footnote, or a completion letter do we send that one passage to your model." | DESIGN §2.3「说明不超过 65ch」；C1「short and sweet」；用 we |
| 11 | `modals.rs` `render_confirm` 否定键 | 「保留」/ "Keep"（用于「把这本书移出书架？」「删除这条划线？」「清空全部私人手账？」） | 按对象命名：「留在书架」/「保留划线」/「保留手账」；EN "Keep on shelf" / "Keep highlight" / "Keep entries" | C1：按钮必须是标题问题的明确答案 |
| 12 | `modals.rs` / `mood_journal.rs` 锁态错误 | 「手账私密锁已开启，请先解锁手账后再删除。」/「手账已上锁，请先解锁后再保存。」 | 「手账已上锁，这篇没有删除。先解锁手账，再删一次。」/「手账已上锁，这段没有保存。先解锁手账，再存一次。」 | 删「请」（C7）；按 D3 模板补「发生了什么 + 数据怎样」 |
| 13 | `mood_journal.rs` 长度错误 | 「随笔请控制在 1000 字以内」/ "Journal note must be 1000 characters or less" | 「随笔最多 1000 字」/ "Notes can be up to 1,000 characters" | 删「请」；不用 must；千位分隔 |
| 14 | `mood_journal.rs` `journal-empty-state` | 「这里还很安静。」+「在左侧写下随笔，或在书页中存下句子与完读纸签，都会沉淀在这里。」 | 「还没有手账。」+「在书写区写一段，或在书页里存下一句。」/ "No journal entries yet." + "Write a note, or save a line from a book." | D1 系统状态；不谈位置（C3）；去「沉淀」这类比喻（C7） |
| 15 | `mood_journal.rs` 月历脚注 | 「无连续打卡要求 · 空白的日子同样属于你。」/ "No streaks or penalties · Quiet days belong here too." | 「空白的日子同样属于你。」/ "Quiet days belong here too." | 「打卡」属被禁概念词；前半句在解释「没有的东西」 |
| 16 | `mood_journal.rs` `breath_room_ending` | 「呼吸放慢了。要不要把屏幕放下？」/ "Your breathing has slowed. Want to put the screen down?" | 「这一分钟结束了。」+ 两个按钮「再坐一会儿」「好」；或纯陈述「这一分钟结束了。」/ "That minute is over." | 断言读者生理状态＝疗效承诺（F3）；不要问没有按钮的问题；B1 不得强迫参与 |
| 17 | `mood_journal.rs` `writer_mechanism_note` | 「只保存在本机，不上传、不上交。研究里的做法是：一次写满 15 分钟，至少写三次。」 | 「只存在这台电脑上，不上传。研究里的做法是每次写满 15 分钟，至少写三次。」 | 「不上交」无对象；冒号改逗号 |
| 18 | `mood_journal.rs` 按钮 EN | "Start 1-Min Breathe" / 「正在回应…」"Listening…" / 「重试保存回答」"Retry Save" / 「不再提示」"Hide" / 「取消」"Clear" | "Start a 1-minute session" / 「正在回应」"Writing…" / "Retry" / "Don't show again" / 「放弃」"Discard" | 语法与语义对齐；按钮标签不以省略号结尾（C1 句号规则同理） |
| 19 | `web/src/shared/i18n.ts` 双语漂移 | `noStationSelected`「深夜微光频道」/ "Midnight Sanctuary"；`statusOffline`「离线温柔续播中」/ "Offline ambient fallback"；`nextSegment`「切换夜话段落」/ "Next voice segment" | 「深夜微光频道」/ "Late-night Glow Channel"；「离线：正在播放本地声景」/ "Offline: playing a local soundscape"；「下一段夜话」/ "Next voice segment" | F4 语义漂移；中文不得承诺「续播」而英文说 fallback |
| 20 | `web/src/shared/i18n.ts` 提示语 | `firstEntryHint`「拖动下方标尺调频，点击右侧调音台调节窗景与灯色」；`pureGlowHint`「按 P 或双击画面退出纯享」/ "Press P or double-click canvas to exit" | 「拖动标尺调频；调音台可以调窗景和灯色。」/ "Drag the dial to tune. The console shapes the window and lamp."；「按 P 或双击舞台退出纯享」/ "Press P or double-click the stage to exit" | 不用「点击」（C3/C7）；不谈位置（窄窗会错）；EN 不用 *canvas*；拆成两句（C1） |

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **首启把「找书」换回 6 项预算** | 把「载入公版示例」降级为示范卡内的文字链接，腾出 1 项给「找书」，并让 `first_run` 不再长期压掉搜索 / 找书条 | `crates/desktop/src/app/shelf.rs`（`show_demo_card` / `demo_actions` / `compact_study_bar` 条件） | 小 | 契约 §1 的首屏计数断言与 `docs/lanes/GATES.md` 需同步；`tests.rs` 本轮未读，可能有按钮计数断言 | **需要**：§1.2 v2.5 就地修订条 + §3.1 v2.5「空库三条路径」条 | 高（源码条件链逐条核实） |
| 2 | **首启主键焦点 + 示范主键悬停预热** | 首帧把焦点放在「读这一段」；指针在主键上停留 ≥ 280ms 触发与书行相同的 reader 预热 | `shelf.rs`（示范卡按钮构造；复用 `prepare_reader_on_hover` / `note_hovered_book`） | 小 | 预热会创建 WebView：契约已警告「不能依赖隐藏预热满足隔离」，必须只在明确意图（hover / focus）时触发，且不产生可见帧 | 不需要（属实现细节；§6.3 静止态 0 FPS 仍须验） | 中（预热缺口已核实；实际耗时未测） |
| 3 | **错误文案本地化 + 去「请」** | core 错误改带错误码，桌面端按码取 zh / en 文案，停止 `err.to_string()` 直出；统一按 D3 四段式模板改写 | `crates/core/src/store.rs`（错误码）、`crates/desktop/src/app/{shelf,mood_journal,features}.rs`、`crates/core/src/i18n.rs` | 中 | core 错误字符串可能被单测断言（`store.rs` 测试区本轮读到部分未见断言，**未全量核**）；bridge 冻结不受影响（不改协议） | 不需要 | 高（直出路径与中文错误均已核实） |
| 4 | **成功 Toast 清零（保留错误通道）** | 去掉「已载入 N 本公版示例」「已恢复刚才删除的手账。」「已完成手账删除。」「已开始呼吸：…」四条成功通知，改为就地状态（撤销条 / 按钮态） | `shelf.rs::load_sample_classics`、`mood_journal.rs`（undo / retry / breathing）、`modals.rs::render_floating_toast` | 小 | 契约 §3 要求保留全局错误通道与失败提示——只删成功事件源，不动错误路径 | 不需要（AGENTS §1.4 已禁） | 高 |
| 5 | **空态与无结果文案升级** | 按 S2 / S5 改 9 态文案：无结果回显查询词并给「换词 / 减词」建议；手账空态补系统状态；电台空台补「浏览全部电台」主键；去掉位置词与「点击」 | `shelf.rs`、`mood_journal.rs`、`web/src/shared/i18n.ts` | 小 | 电台空台新增主键需确认不新增常驻控件（仅空态内，不占预算） | 不需要 | 高（原文逐条实读） |
| 6（可选） | **`scripts/check-copy.mjs` 文案门禁** | 校验 zh / en 同 key、按钮长度、禁用词、中西文空格、标题 / 按钮标点、黑名单词 | 新增脚本 + AGENTS §6 门禁表登记 | 中 | 新门禁会一次性拦下大量现有文案，需分批修；**AGENTS §6 未列此脚本，必须先登记** | 不需要（但需改 AGENTS §6，属契约级变更） | 中（规则均有官方来源；脚本本身是工程建议） |

---

## 与现有实现的差距

| 规范 / 事实 | 现状（本轮实读） | 差距 | 建议 |
|---|---|---|---|
| DESIGN §1.2 v2.5：首启 6 项 | 菜单 + 示范卡 + 读这一段 + 载入公版示例 + 导入书籍 + 隐私便签 | **无找书 / 搜索入口**；且 `first_run` 会持续压掉常规工具条 | Top 5-1 |
| DESIGN §3.1 v2.5：示范书在真正翻开前不计入阅读史 | `demo_passage_book_id()` → `install_catalog_book` → `Action::Open` | 实现与裁决不符（DESIGN 已自记为 native lane） | 保持登记；实现时把示范模式做成「不写进度 / 划线 / 会话」 |
| B1：教学 UI 必须可忽略、可重看、不重复 | 隐私便签可关闭、不遮挡，但**点掉后无处可查**；且未确认时会重复出现 | 缺「设置 → 关于」常驻的本地优先说明页；缺「最多出现 2 次」的上限 | 便签正文同步进「设置 → 关于」；加出现次数上限 |
| C1：按钮 ≤ 两三个短词、动词开头 | 「从目录定位」「重试保存回答」「编辑书目信息、自定义封面与笔记导出」 | 3 处超长 / 非动词开头 | S5 第 6、18 条 + 编辑卡标题拆成短标题 |
| C1：做本地化时不用缩写 | "Open TOC"、"OPDS 书源"、"FTS5"（契约 §3 已要求把 `SQLite FTS5 离线检索` 改成来源说明） | 仍有缩写直接进面向读者的文案 | S5 第 6 条；OPDS 首次出现处加一句解释 |
| C3 / C7：不用「点击」、用输入无关动词 | 电台 `firstEntryHint` 用「点击」；多处谈「下方 / 右侧 / 左侧」 | 3 处 | S5 第 14、20 条 |
| C4：避免 navigate / navigation | 契约与 DESIGN 用「导航」描述侧栏与三轴（内部术语），界面文案未见 | 需确认界面可见文案里没有「导航」；本轮未见 | 抽查 `sidebar.rs`（本轮未读） |
| D1 / D2：空态要系统状态 + 路径；无结果要回显查询 | 书房 / 手账无结果态都不回显查询词；手账空态缺系统状态 | 2 类 | Top 5-5 |
| D3：错误不甩锅、保留输入、给修复动作 | core 错误用「请先…」「必须…」「不支持的…」；部分错误无修复动作 | 系统性 | Top 5-3 |
| AGENTS §1.4：禁止成功 Toast | 4 处成功通知仍走 `global-floating-toast` | 违反 | Top 5-4 |
| 「不承诺疗效」 | `breath_room_ending` 断言「呼吸放慢了」 | 违反 | S5 第 16 条 |
| E1 / E2：中西文空格写在字符串里 | 现状大体合规（如「把 EPUB / PDF…」有空格），但用 " / " 分隔 | 1 处 | S5 第 1 条 |
| 中英双语（契约 29 项） | core 错误中文直出；EN 侧技术腔与漂移若干 | en-US 界面会出现中文错误 | Top 5-3、S4 |
| 单实例（第三轮 P0-4） | `main.rs` 二次启动仍是错误弹窗 | 未落地 | 改为激活已有窗口；无窗口时再提示 |

---

## 矛盾与缺口

**矛盾（记录不调和）**

1. **「首启尽量零摩擦」vs「治愈系需要留白与仪式感」**：本轮无新证据可裁决；现状（零遮罩 + 示范可读 + 就地便签）在两者之间取了一个可接受的点。
2. **Microsoft 2026-04-10 的 emoji 指引**（What's new：出于无障碍考虑「favor the use of emoji over emoticons」，并新增 emoji 使用规范）与本项目 AGENTS §1.4「禁止 emoji 标题」**方向相反**。本项目禁令更严（品牌识别），**保持不变**；仅记录冲突，不采纳。
3. **「≤ 65ch」是本项目规格而非外部标准**：DESIGN §2.3 写「说明不超过 65ch」，但本轮在 Microsoft / GOV.UK / NN/g / Windows writing style 中**都没有找到字符数上限条文**（Microsoft 只给「按钮最多两三个短词」）。保留为内部规格，不作为外部引用。
4. **「读这一段」把示范书入库** vs DESIGN 旧条文「示范不计入书库」：DESIGN v2.5 已就地裁决为「示范是真实书库条目、可删除、未翻开前不计阅读史」，本报告按新裁决写，不再按旧条文。

**缺口（本轮未能核实）**

1. **`store.install_sample()` 的实现仍未定位**（A6）：`store.rs` 实读区间与 `library.rs` 前 120 行均未见；可能在 `catalog.rs` 或其它 `impl Store` 块。它决定「真实首启是否空库」，**待核实**。
2. **首次听书、书海 / OPDS / 同步的离线态文案**：`crates/desktop/src/app/features.rs`、`reader.rs`、`sidebar.rs`、`themes_view.rs`、`radio_view.rs` 本轮**未读取**，因此 S2 第 6、7 态只给目标文案，现状标「待核实」。
3. **微光首启的真实耗时**：无埋点、未实测；S1 的时刻表是**目标预算**而非实测值。
4. **第三方首启 TTV 数据**：搜索不可用，Page Flows 各页仍无录制日期，**本轮不新增任何数字**。
5. **Apple HIG**（writing / buttons / terminology）JS 渲染未取回，**不作断言**。
6. **`crates/desktop/src/app/tests.rs` 未读**（契约 §3 明确不在允许读取范围）：因此「首屏 6 项」「成功无 Toast」等是否已有断言，本报告一律标「待核」。
7. **Microsoft Style Guide 没有「error messages」专页**（`toc.json` 全量检索无 `error` 条目）：错误文案规则只能取自 Windows writing style、NN/g 与 `sorry` / `dialog box` 等词条。
8. **中文产品侧的语气规范**：本轮未取得任何中文厂商的一手文案风格指南（仅有社区《中文文案排版指北》与 W3C clreq），中文「禁用词 / 推荐词」表中 ①–⑨、㉖–㉚ 属**研究者归纳**，非引用。

---

## 来源清单

**保留（一手 / 官方 / 直接相关）**

- Microsoft Learn《Guidelines for designing instructional UI》<https://learn.microsoft.com/en-us/windows/apps/design/in-app-help/instructional-ui>（`updated_at: 2026-06-27`）— 教学 UI 的「不要教 / 不要做」清单与「加设置重看」建议
- Microsoft Learn《Guidelines for app help》<https://learn.microsoft.com/en-us/windows/apps/design/in-app-help/guidelines-for-app-help>（2026-06-27）— 帮助的五条原则与「帮助不能替代直觉设计」
- Microsoft Learn《Writing style - Windows apps》<https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style>（2026-06-27）— 语气三原则、按钮 / 句号 / 对话框「问与答」/ 缩写与本地化
- Microsoft Writing Style Guide《What's new》<https://learn.microsoft.com/en-us/style-guide/welcome/whats-new>（`updated_at: 2026-12-18`）— 2026 全年修订清单
- Microsoft Writing Style Guide《Describing interactions with the UI》<https://learn.microsoft.com/en-us/style-guide/procedures-instructions/describing-interactions-with-ui>（2026-11-02）— 输入无关动词表
- Microsoft Writing Style Guide《navigate, navigation》<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/n/navigate> — 为何避免与替代词
- Microsoft Writing Style Guide《sorry》<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/s/sorry> — 道歉边界；Oops / Hmm 已移除
- Microsoft Writing Style Guide《Mouse and mouse interaction terms》<https://learn.microsoft.com/en-us/style-guide/a-z-word-list-term-collections/term-collections/mouse-mouse-interaction-terms>（2026-12-18）
- Microsoft Writing Style Guide `toc.json` <https://learn.microsoft.com/en-us/style-guide/toc.json> — 确认无 error messages 专页；定位 onboarding / OK / tooltip 等词条
- GOV.UK《A to Z style guide》<https://www.gov.uk/guidance/style-guide/a-to-z-of-gov-uk-style> — click→select、please、words to avoid、sign in
- NN/g《Designing Empty States in Complex Applications》<https://www.nngroup.com/articles/empty-state-interface-design/> — 三职责 + 加载中与加载完为空的区分
- NN/g《3 Guidelines for Search Engine "No Results" Pages》<https://www.nngroup.com/articles/search-no-results-serp/> — 回显查询、前进路径、不嘲笑用户
- NN/g《Error-Message Guidelines》<https://www.nngroup.com/articles/error-message-guidelines/> — 十条错误文案规则
- NN/g《The Four Dimensions of Tone of Voice》<https://www.nngroup.com/articles/tone-of-voice-dimensions/> — 四维度 + 50 人调查与效应量
- W3C《Requirements for Chinese Text Layout》<https://www.w3.org/TR/clreq/> — 汉字与西文 ≤ 1/4 em、行首行尾不加、点号前后不调
- MDN BCD API `css.properties.text-autospace` <https://bcd.developer.mozilla.org/bcd/api/v0/current/css.properties.text-autospace.json>、`css.properties.text-spacing-trim` <https://bcd.developer.mozilla.org/bcd/api/v0/current/css.properties.text-spacing-trim.json>（快照 2026-12-22，BCD 8.1.14）— 浏览器支持矩阵
- MDN《text-spacing-trim》<https://developer.mozilla.org/en-US/docs/Web/CSS/text-spacing-trim> — 属性语义
- GitHub sparanoid/chinese-copywriting-guidelines <https://github.com/sparanoid/chinese-copywriting-guidelines> — 中文空格 / 全角标点 / 数字规则

**本仓库实读**

- `DESIGN.md`（首行 v2.4 + v2.5 就地修订：§1.2 首屏预算与首启、§2.3 排版与控件含 65ch、§2.4 排版纪律含 `text-spacing-trim`、§3.1 书房与示范入库裁决、§3.2 状态消息）
- `docs/UI_TRIAGE_CONTRACT.md` §1 首屏清单、§3 噪音剔除与「成功无 Toast」边界
- `AGENTS.md` §1.4 禁止项、§6 门禁表
- `crates/desktop/src/main.rs`（窗口 1280×820 / 最小 1024×720、单实例 `instance.lock`、`store.install_sample()`）
- `crates/desktop/src/app/shelf.rs`（示范卡、`show_demo_card` / `first_run` / `compact_study_bar`、续读切片、筛空态、失效位置提示、书卡来源徽标、预热钩子）
- `crates/desktop/src/app/modals.rs`（`render_welcome` 隐私便签、`render_confirm`、`render_floating_toast`、`modal_inline_error`）
- `crates/desktop/src/app/mood_journal.rs`（空态、锁态、筛选空态、撤销条、呼吸室全部文案、机制说明、阅读记录空态）
- `crates/core/src/i18n.rs`、`crates/core/src/store.rs`（中文错误串）、`crates/core/src/library.rs`（前 120 行）
- `web/src/shared/i18n.ts`（电台 zh / en 全量 copy）
- `docs/research/round3/R02-onboarding-first-30-seconds.md`（本轮核实与修正对象）

**降权 / 未采用**

- Apple HIG（writing / buttons / terminology）：JS 渲染，未取回，不引用。
- DuckDuckGo HTML 搜索、Exa、Tavily：本轮全部不可用，未产生任何证据。
- `m2.material.io` / `m3.material.io` 空状态页：第三轮已记为未核，本轮未再尝试。
- 第三轮引用的 Page Flows 时间轴：本轮无法复核日期，未再引用具体秒数。
