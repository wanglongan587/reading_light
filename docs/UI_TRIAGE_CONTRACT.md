# 微光阅读 · 原生 UI 冷态审计与功能留存契约

**2026-12-13 · 第一步 · 静态审计**　按 [功能覆盖清单第 3 节](GLOW_FEATURE_COVERAGE.md#3-全量非回归矩阵) 第 47–80 行原序，34 项均已指定目标路径。下文的预算、折叠位置和验收条件是下一阶段的约束。当前没有改动实现，也没有运行应用或测试，不能据此判定 34 项已通过。

**证据范围**　产品基线取自 [README](../README.md)、[DESIGN](../DESIGN.md) 和功能覆盖清单。桌面文件名相对 `crates/desktop/src/app/`，仅核查 `mod.rs`、`sidebar.rs`、`shelf.rs`、`reader.rs`、`mood_journal.rs`、`modals.rs`、`features.rs`。另核查 `crates/core/src/echo.rs`、`web/src/reader.ts`、`web/src/reader.css`。行号指本次快照，函数名用于改版后追踪。仅见调用、动作声明或文档承诺的地方，不能推断被调用模块的内部行为。

**锚点记法**　`D` 表示源码直接调用 `.debug_selector`，`I` 表示 `.id`，`B` 表示传给按钮或控件助手的键，`W` 表示 Web 阅读面的 DOM 选择器。后三类不能直接当作 GPUI 测试选择器。`Action` 变体通常省略前缀。表内「现」记录可见源码，「目标」约定迁移位置，新增入口没有虚构的选择器。

## 原生与电台的边界

- `mod.rs::render`（2158–2418）按 `Page` 分流。书房 `shelf`、手账 `journal`、阅读外壳 `reader` 及其导航、抽屉、弹层均用纯 Rust GPUI，纸木背景保持静态。只在书页正文使用原有 EPUB WebView，保留排版、插图、CFI、选区与专注工具。书房和手账不挂载任何可见或隐藏的雨窗，书页不叠加第二个 WebGL 视图。
- 「合上书听一会儿」进入独立全屏 `Page::Radio`。Heartfelt 雨滴折射、36,864 点云、SVG 色散玻璃仅归 `web/src/radio/` 与 `radio_view.rs`。保留电台内的完整舞台、降级、静帧、纯享、频段和音频。退出恢复原页面和阅读位置。后台可听，舞台必须停帧。电台内部实现未在本次读取范围内。
- **冷启动风险**　`mod.rs::new`（1265–1294）在非测试构建启动约 900 ms 后调用 `ensure_radio_webview`，另有 80 ms 的 `tick` 轮询。前者需要改为首次进入电台才创建，不能依赖隐藏预热来满足隔离。调用本身不能证明已挂载或正在绘制。离开或被模态遮挡时核对 `open_modal`、`open`、`render` 中的 `SetActive(false)`、`park_radio_webview` 与可见性切换。轮询频率不能当作帧率。
- **静止态严格 0 FPS**　转场结束、无输入和可见状态变更时，三页都不得持续请求帧、重绘、跑装饰动画或激活电台。核对 `render` 的 `continuous_flow`、`transition_active`、`motion.step`、`step_radio_motion` 和 `schedule_motion_frame`。仅可见且进行中的呼吸、播放指示或短转场可按需刷新，收起即停。倒计时只在可见数值变化时刷新，后台音频不驱动主界面。减少动态时保留静态反馈。验收分别覆盖冷启动、离开电台后继续听、收起抽屉、专注与锁定，观察稳定期 `motion_frame_requests` 增量为零，并在非测试原生窗口另验实际帧与子视图生命周期。

## 1　主心流首屏常驻清单

**计数口径**　取已完成引导、无悬停、无选区、无抽屉的默认视口。每个独立入口、输入区、内容集合或进度指示各计 1 个。可见的多个按钮逐个计，不能用工具栏打包。书列和时间线各计 1 个内容集合，重复条目另设单条上限。菜单是单一触发器。首屏不另加常驻侧栏、品牌条、统计条或播放条。以下数字是本契约拟定的上限，宽屏也不增加。

| 页面与预算 | 唯一允许常驻的元素 | 条目、空态与例外 | 当前渲染位置与锚点 |
|---|---|---|---|
| 书房 ≤ **6** | 菜单、续读、书列、搜索、导入、找书，各 1 | 续读只在有可恢复位置时出现，同书从默认书列去重，筛选时回归完整结果。每书 1 个打开目标，内含封面、书名、作者、至多一行状态。管理键按需显现。空库仅菜单、空态、导入、浏览公版馆，筛空可重置。找书展开后标签为 **5 项**（原 4 项后追加「书海」），**书海不占书房首屏 6 项预算**；详见 §5。 | `shelf.rs::shelf` 4–405、408–563、817–1003。现续读需 Library、至少两本且上次书有位置。D `continue-reading-strip`、`book-open-{i}`、`shelf-empty-state`、`shelf-filter-empty-state`。 |
| 阅读 ≤ **4**，专注 ≤ **2** | 菜单、书页工具、真实正文、单条进度，各 1。专注仅正文与进度 | 当前章节、返回书房、翻页、书签、播放状态与计时余量按需显示。正文内插图和真实墨痕随内容保留。加载骨架替换正文，禁止并排示例。 | `reader.rs::reader_stage_backdrop`、`reader` 225–608，D `reader-loading-skeleton`。`reader.ts::updateProgressBar`、`reader.css` 的 W `#reader`、`#reading-progress`。消除原生底栏与正文双重进度。 |
| 手账 ≤ **5**，锁定 ≤ **3** | 菜单、书写区、保存、时间线、更多，各 1 | 每条 1 个展开目标，含时间、真实正文或摘录及来源。心情选择和字数在编辑时出现。锁定只显示菜单、遮罩说明、解锁，不泄露条数、时间、颜色或摘要。空态替换时间线。 | `mood_journal.rs::journal` 426–597、671–1116，I `journal-scroll`、`journal-locked-veil-bar`，B `journal-overlay-unlock`。当前遮罩只在非空分支插入，锁态预算需覆盖空库。 |

首次引导 `modals.rs::render_welcome` 的 D `welcome-onboarding-overlay` 仍由 `privacy_seen` 控制，保留选空间、选书、隐私与跳过路径。错误、确认、撤销及用户主动展开的内容不占常驻预算，也不得借此长期展示。

**新增临时条不占预算**　§6 N-01 的跳转回退条是跳转后的临时出口（出现即计时，15 秒、关闭、`Esc`、翻页或换书即消失），不计入书页 4 项 / 专注 2 项常驻预算；§6 N-05 的「本章约 N 分钟」必须并入既有的那一处页脚进度，不得新增第二处进度。

## 2　幽灵层渐进折叠清单

「菜单」在三页共用，展开后可切书房、书页、手账，进入声音、阅读空间、静读计时、深夜电台、偏好设置、快捷指令。表内的「设置」均从「菜单 → 偏好设置」进入。「工具」指阅读页的「书页工具」。点击、触控或键盘聚焦后确认均可展开，悬停只作捷径。专注时先用边缘工具或 `Esc` 退出即可访问全部菜单。

| 现有位置与源码 | 目标位置与触发方式 | 现有动作、锚点与迁移约束 |
|---|---|---|
| 全局侧栏 `sidebar.rs::render_sidebar` 22–172、428–626，`mod.rs::render` 2379 附近 | 菜单 → 三页导航或快捷指令。`Ctrl+K` 打开命令面板，输入筛选、↑↓、Enter 执行。`Ctrl+/` 或 `F1` 打开帮助。 | D `app-sidebar`、`palette-trigger`、`主题与设置`、`shortcuts-help-pill` 移入展开态。`我的书架`、`回到阅读`、`私人日记` 是传给 `nav_button_with_selector` 的键。`modals.rs::filtered_palette_commands`、`command_palette_modal`、`run_palette_command`、`shortcuts_modal`，D `palette-overlay`、`palette-list`、`palette-cmd-{idx}`、`shortcuts-backdrop`、`shortcuts-dialog`。按筛选结果选取，勿固定序号。 |
| 书房四标签、五状态与搜索 `shelf.rs::shelf` 565–695、859–883、979–994 | 找书 → 我的书架 / 微光公版馆 / 慢读箱 / OPDS 书源。搜索 → 输入书名、作者或标签 → 按状态筛选或重置。 | `ShelfTab`、`ShelfFilter`、`ResetShelfFilter`。D 为当前语言标签文本，I `shelf-tab-{idx}`、`shelf-filter-{idx}`。`Ctrl+K` 已列公版馆及 OPDS，慢读箱保留明确点击路径。 |
| 书卡、内联书目编辑、公版心情推荐 `shelf.rs::shelf` 103–272、694–816、885–977，`shelf_catalog_view` | 右击书卡或悬停、聚焦后点更多，触屏长按为目标补充。公版馆 → 分类 / 按心情排序，合为一份书列。 | `modals.rs::book_action_menu_modal`。D `book-more-{i}` → `book-menu-backdrop`、`book-menu-dialog` → `open`、`status`、`edit`、`cover`、`finish`、`export`、`remove`。`book-menu-{key}` 是 I。`i` 是筛选前书库索引。 |
| 侧栏声景常驻入口。六轨滑块现已在 `features.rs::soundscape_mixer_modal` 3070–3431 | 菜单 → 声音 → 开关 / 调音，或 `Ctrl+K` → 搜「声景」→ 打开 6 轨多轨混音台。点轨道、拖动或方向键调整。 | `sidebar.rs::render_sidebar` 173–311，D `sidebar-ambient-capsule` 外壳退役，`开启环境音` / `关闭环境音`、`mixer-trigger` 随入口移动。`ToggleMixer` → D `soundscape-mixer-dialog`，保留 `MixTrack`、`MasterVolume`、I `mix-toggle-{轨道ID}`、`mix-recipe-{rid}`。 |
| 侧栏主题与昼夜、续读条切静夜 `sidebar.rs::render_sidebar` 362–427、490–534，`shelf.rs::shelf` 542–549 | 菜单 → 阅读空间 → 快切 / 昼夜随动 / 打开空间设置。`Ctrl+K` → 主题名直接套用，或搜昼夜、暖光、减少动效。 | `modals.rs::theme_switcher_modal`，D `theme-switcher-trigger`、`daylight-auto-pill` → 快切 D `theme-switcher-backdrop`、`theme-switcher-dialog`、`theme-switcher-scroll`、`quick-theme-{idx}`。`PickTheme` 与 `ToggleThemePopover` 分开，保留 `all_themes()`。 |
| 阅读顶栏六工具 `reader.rs::reader` 243–380 | 点工具 → ①目录 ②搜索 ③排版 ④划线 ⑤专注 ⑥更多。`Ctrl+F` 搜索，`Ctrl+K` → 专注。上缘与键盘聚焦可唤起，移开且失焦后收起。 | 顺序对应 `Toc`、`Search`、`Typography`、`Highlights`、`Focus`、`ToggleReaderTools`。`reader_drawer` 的 I `reader-drawer`，`drawer_type`、`drawer_highlights`。六键未见直接 D。返回书架归菜单，条件性听书中 / 电台中移入更多。 |
| 阅读底栏和更多 `reader.rs::reader` 416–501、`drawer_tools` 2109–2385 | 下缘或工具 → 翻页 / 留书签。工具 → 更多 → 伴读、听书、电台、阅读方式、全部书签、静读计时、完读。仅 TXT 展示编码。分页支持 `PageUp`、`PageDown`、←、→。 | D 原值 `companion`、`tts`、`radio`、`mode`、`bookmarks`、`timer`、`finish`。`reader-tool-{id}` 是 I。D `bookmark-delete-{idx}` 保留。`finish` 要在工具或书菜单容器内定位。 |
| 专注、窄窗、选文 `reader.ts::reportEdge`、`onKey`、`prepareContent`、`syncSelectionFromDoc`，`reader.css` | 专注时靠近上下缘 44 px 唤起，回到距两缘均超 84 px 的中部收起。`F6` / `Alt+Z` 聚焦上栏。选文后用色点、批注、复制、注脚或回响，`Ctrl+Enter` 请求回响。 | W `#zen-bar`、`#zen-bottom-bar` 的 `ZEN_ACTIONS` 仅有 `exit_focus`、`toc`、`typography`、`prev`、`next`、`search`，与原生六键不同。W `#selection-pill`、`.hl-dot`、`#note-btn`、`#copy-btn`、`#footnote-btn`、`#echo`。`mod.rs::is_narrow_reader` 与 `reader.rs::compact_typography_sheet` 保留 D `compact-typography-sheet`，窄窗排版可看正文，其余抽屉替换正文区域。 |
| 久别重逢提示及伴读 `reader.rs::reader` 506–600、`reader_drawer`，`features.rs::drawer_companion`、`drawer_tts` | 续读符合条件时在工具内提示 → 前情唤醒 / 收起。随时可从更多 → 伴读 / 听书重开，或 `Ctrl+K` 搜「前情」或「听书」。 | I `reunion-banner`，现条件 `show_top`、未收起且进度 `[2%,99%)`，未见离开天数门槛。`DismissReunion` 只收提示。D `companion-tab-recap`、`companion-tab-graph`。打开先本地预览，主动分析才调模型。 |
| 计时和电台 `sidebar.rs::render_sidebar` 314–359、428–489，`modals.rs::focus_timer_modal` | 菜单 → 静读计时 / 深夜电台。也可 `Ctrl+K` 搜静读或深夜电台。计时支持预设、自定义 1–180 分钟、随计时开声景和停止。 | D `vial-trigger` → `focus-timer-dialog`，D `深夜电台` 对应 I `radio-trigger`。`Page::Radio` 进入独立空间，`mod.rs::render` 分派 `radio_page`、`radio_drawer_modal`。 |
| 手账月历和情绪光谱 `mood_journal.rs::journal` 52–65、88–223、780–784、821–860 | 手账 → 更多 → 阅读记录 → 月度静读日历。更多 → 心情回顾 → 近期情绪光谱。点开才查询和构建，关闭回时间线。 | I `monthly-glow-calendar`，`monthly_reading_summary` 保留每日分钟、活跃日和总时长。完读数来自全库，不能标作当月。`spectrum_dots` 取最近 14 条逆序，未见独立 D。 |
| 手账检索、明信片、呼吸 `mood_journal.rs::journal` 15–87、225–425、522–533、598–670、720–747 | 更多 → 搜索与筛选 / 重逢明信片 / 呼吸室 / 私密锁。`Ctrl+K` 搜呼吸或私密。呼吸只留一处可发现入口，活动时可结束。 | I `journal-rediscovery-postcard`，B `journal-rediscovery-jump`、`journal-header-lock`。B `journal-header-breathing`、`journal-composer-breathing` 合并。D `journal-breathing-card` 在待开始与进行中复用，`ToggleBreathing` 与 `OpenBreathingRoom` 分别保留。 |
| 导出与清空 `mood_journal.rs::journal` 748–777、1014–1073，`shelf.rs::shelf` 952–972 | 手账 → 更多 → 导出。清空另走更多 → 管理 → 清空并确认。展开单条 → 收藏、书摘卡、票根、回书、删除。单书导出留在书卡菜单。`Ctrl+K` 可搜导出 Markdown 手账。 | `features.rs::perform_feature` 1175–1233、1493–1590，`modals.rs::quote_card_modal`、`render_confirm`。B `journal-entry-ticket-{id}`、`journal-entry-quote-{id}`。保留 D `confirm-modal-overlay`、`confirm-modal-dialog`、`confirm-destructive-btn`。 |
| 偏好与维护 `mod.rs::SettingsTab`、`render`，`features.rs::settings_ai_card`、`settings_tts_card`、`settings_sync_card`、`settings_diagnostics_card` | 设置 → 阅读空间 / AI 共读 / 听书语音 / 同步与备份 / 通用与快捷键。同步与备份 → 健康诊断 / 备份恢复。`Ctrl+K` 已有同步、备份、诊断和检查更新命令。 | 维护现已在设置卡与命令内，继续留在二级。D `settings-tts-card`、`settings-sync-card`，I `settings-diagnostics-card`。`modals.rs::theme_preview_modal` 的 D `theme-preview-dialog` 保留。设置页面主体仅见 `theme_page` 调用。 |

**跨页命令**　`features.rs::perform_feature` 872–875 的 `ShelfTab` 只切子标签并关闭编辑。`ToggleCompanion`、`ToggleTtsDrawer` 也须核验宿主页。从其他页面执行相应命令时须先到书房或当前书页，无活动书时给出选书路径。不能只设置隐藏页状态。

**返回和焦点**　沿用 `mod.rs::bindings`、`handle_escape`、`open_modal`、`close_modal`。`Esc` 先处理顶层弹窗和未保存编辑，再关抽屉、退出专注或恢复电台控制，返回触发处且不丢位置。原生 `Ctrl+K`、`Ctrl+O`、`Ctrl+F`、`Ctrl+/` 在 macOS 另有 `Cmd` 绑定。`reader.ts::onKey` 明确转发 `Ctrl/Cmd+K` 和选文 `Ctrl/Cmd+Enter`，未见显式转发 `Ctrl+F`。须分开验收正文、原生和输入框焦点，不能仅凭原生键表宣称全局生效。

## 3　后台化噪音剔除清单

**测试证据边界**　`crates/desktop/src/app/tests.rs` 不在允许读取范围，未读取。`mod.rs` 14–15、457–460、621–622、2159–2160 可核实 `ui-test` 测试模块、`sent_commands`、`motion_frame_requests`、`rendered_button_ids`。末列逐行给出与该文件对照的定位键和**目标断言**，全部待核，不能据此声称已有同名测试或断言。无直接 D 的项目按可见文本、事件和结果判断，不能用不存在的选择器做阴性测试。

| 退役对象 | 实际证据与处理范围 | 影响 core 存储结构 | `tests.rs` 关联定位与目标断言（待核） |
|---|---|---|---|
| 电台式运营问候大横幅、重复推荐与重复主按钮 | `shelf.rs::shelf` 408–563 现为条件续读条，未发现独立运营问候横幅。`features.rs::perform_feature` 865–871 的欢迎语是引导选书后的一次通知，禁止做成常驻横幅。去掉续读条内 I `continue-rediscovery` 与切静夜按钮的常驻展示。`mood_picker_card` 只在 Catalog，取消 `recommend_for_mood(...).take(3)` 与全量书列重复铺书。 | 否。保留 `last_book`、`location`、进度、真实历史和公版书目。 | D `continue-reading-strip` 验续读至原位置，D `book-open-{i}` 验同书不重复。空库 D `shelf-empty-state` 仅一主导入，筛空 D `shelf-filter-empty-state` 能复位。 |
| 统计数字胶囊、首屏绩效数字 | `shelf.rs::shelf` 689–693、844–857 是条件分钟文字。`mood_journal.rs::journal` 185–209、690–719 是月度摘要和篇数 / 收藏胶囊。`modals.rs::focus_timer_modal` 1619 附近也有今日分钟。去装饰，数据只在记录详情按需读。 | 否。保留 `reading_minutes_date`、`reading_minutes_today`、阅读明细、完读状态、`favorite`。 | 有非零数据时首页也无今日分钟、总篇数及收藏数。I `monthly-glow-calendar` 默认不出现，展开后每日、月合计与历史一致。 |
| 完读编号 `#001`、`No.0001`、`NO.0001` | `shelf.rs::shelf` 40–45 的 `status_summary`，`modals.rs::filtered_palette_commands` 1299–1302 的编号描述，`completion_ceremony_modal` 1966–1969、2019–2023 的标题，`features.rs::perform_feature` 1119–1126 的成功通知、1156 的默认文件名均去号。历史手账的系统标题和两条 PNG 输出也须检查。禁止对读者原文、书名、`#{tag}` 全局替换。 | 否。保留 `completion_ticket_no`、`next_ticket_no`、`already_archived` 判断、`complete_book` 与 `CompletionTicketDraft.ticket_no`。手账导出 1198 现填 `1`，不得当真实序号显示。保留导出字段、格式及旧文件，不追改磁盘。 | 两个 D `finish` 分别进入 I `completion-ceremony-card`，首存、更新、重开、旧票根重导均无可见编号且不重复归档。PNG 图面需另验，渲染器未读。 |
| 全界面装饰性中英混排、大写眉题、徽章与胶囊 | `sidebar.rs::render_sidebar` 70–80、173 起，`shelf.rs::shelf` 标签、`shelf_catalog_view` 1391–1459，`reader.rs::reader` 的 I `reader-chapter-pill`、`echo_card` 1901–1951，`mood_journal.rs::journal` 965–1004，`modals.rs::quote_card_modal`、`theme_preview_modal` 的 `tag_text`（583–639、673 附近的「Glow · 晴空书房书摘」等）、`asset_badges`，`filtered_palette_commands` 971。`features.rs` 四张设置卡的提供方、引擎、同步与健康状态改为当前语言的普通文本。未见所有历史大写样式仍存在，按全局禁复发处理。 | 否。保留真实状态、标签、来源、WCAG 结果、品牌和必要格式名。`tr(中文,英文)` 是二选一。色点、交互分段、选区工具和焦点指示保留。 | 两语言逐页、弹窗及抽屉检查，标题无双语装饰副标，切换和预检仍可用。D `theme-preview-dialog` 仍显示安全、资产与对比度信息。 |
| 普通阅读面暴露引擎术语 | `reader.rs::drawer_echo` 1610–1628 直显 `SQLite FTS5 离线检索` 与条数，`modals.rs::render_welcome` 338、`filtered_palette_commands` 1100 亦有技术描述。改成来源和本地检索说明。技术细节只在主动查看诊断时显示。 | 否。保留 FTS5 索引、重建、`echo_memories`、原文片段与批注。 | 已有跨书命中时可辨来源、日期、摘录及批注，未命中不补造诗句。锁定时无手账命中或片段泄露。 |
| 像素吉祥物、宠物交互和占位 | `reader.rs::reader` 489–491 `pet_dock("reader-pet")`，`mood_journal.rs::journal` 434–440、548–556 `pet_dock("mood-pet")` 和上边距。`mod.rs` 的 `PetInteract`、`ToggleShowCompanions` 不再提供 UI，`has_visible_companion` 不再驱动宠物。贴图实现未读。 | 否。旧 `show_companions` 值仍可读，忽略其装饰效果。保留 `ToggleCompanion`、`BookCompanionCache` 和移动伴侣。 | 用旧偏好开、关两种数据验证均无宠物、点击区和空隙。D `companion` → `companion-tab-graph` 仍可打开。 |
| 光标拖尾、火花与庆祝特效 | `mod.rs::should_track_pointer` 1974、`render` 2302–2308、2415–2417 的 `motion.on_mouse_move`、`snap.pet_sparks` 和 `prism::cursor_fx_overlay_canvas`，`features.rs::perform_feature` 1120–1122 调 `pet_celebration_origin`、`trigger_pet_celebration`。切断装饰链。可证为条件指针追踪和火花，未发现正文 CSS 常驻拖尾。 | 否。保留滑块拖动、文本选择、`reportEdge`、电台调频、完读写入与提示音。 | 空移鼠标及完读后无装饰帧，静止时 `motion_frame_requests` 不增长。混音和排版拖动仍改变真实值，减少动态同验。 |
| 划线成功后的打断式 Toast | `reader.ts::requestHighlight` 569–580 先 `addHighlight` 并发送 `highlight`，普通划线调用 `announceLive` 写 W `#live-feedback`。此处未见视觉 Toast。原生另有 `reader.rs::drawer_echo` 的 `Highlight` / `HighlightColor`，`mod.rs::set_notice`、`render` 2385–2392 与 `modals.rs::render_floating_toast` 4–100 是通用出口。具体成功通知来源未证实。只在成功事件源抑制，避免按翻译文案过滤。 | 否。保留 CFI、四色、批注、失败提示、非打断式读屏反馈及原地墨痕，不能关闭全局错误通道。 | 清空此前通知后分别走色点、回响划线、批注与改色。成功无 D `global-floating-toast`、不抢焦点，重开墨痕仍在。故障仍有 D `toast-dismiss-btn` 或 `modal-inline-error`，W `#status` 可报错。 |
| 单字硬匹配的古典诗词与伪共鸣 | `crates/core/src/echo.rs::quotes` 5–8 读取内置 `quotes.json`。`respond` 10–102 优先取有效心情，否则按 `text.contains(w)` 命中数选标签，含「海」「月」「书」等单字，按标签取至多 3 条。`reader.rs::drawer_echo` 1754、`echo_card` 1978–2064 及 `mood_journal.rs::journal` 594、1090 共享渲染。选文与心情路径不再投放这组诗句及其展开、核出处操作。 | 否。保留 `EchoResult.quotes`、`demo`、`Quote`、`MOODS` 和旧语料兼容。勿删真实书摘、词典、公版诗文或真实引文的防剧透操作。 | 选「月」及显式心情分别覆盖选文、即时结果与历史记录。均无硬配「典籍回声」，仍可存入、查词和召回真实划线。D `companion-tab-recap` 仍在。 |
| `EchoResult.reply` 模板话术、代写口吻与二次传播 | `echo.rs::respond` 91–128 有未命中兜底和按标签预写回复，两者 `demo=true`。`reader.rs::echo_card` 1912–1951、2061–2067 在有无诗句时都可能调用 `reply_card`。`mood_journal.rs::journal` 44、558–595、955–964、1090 会搜索、展示、带入书摘卡。取消模板、伪第一人称和预写回复标题，禁止以模板作默认卡片备注或搜索摘要。 | 否。保留 `entry.input`、`entry.echo.reply`、位置与收藏。先按条目种类、来源区分模板、用户原文、显式模型结果和完读信，禁止一律清空 `reply` 或删除 `reply_card`。 | I `journal-mood-reply` 与时间线验命中、未命中、旧数据三态。搜索模板不产生命中，B `journal-entry-quote-{id}` 预览、复制与 PNG 不带模板。真实模型结果、纸边释义及旧票根的信仍可读。 |

**兼容验收**　不改 SQLite 表、旧 JSON 键名、字段类型、枚举值、默认值、同步快照、备份或桥接协议，不迁移、清洗或回写历史文本。`reader.rs::drawer_echo` 1486 将整组操作置于 `Some(echo)` 内，不能靠置空 `self.echo` 去掉模板。`echo_card` 只接收 `is_passage`，无法单凭这个布尔量区分心情与票根。调用方须先识别 `entry.kind == "ticket"`，`features.rs` 1191–1208 正在从 `echo.quotes.first()` 和 `echo.reply` 取书摘与信。其余路径只投放可辨来源的真实内容，旧记录来源不明时保留底层值，不冒充读者发言。

`echo.rs::tests::corpus_and_matching` 134–169 是范围内可核实的 **core 单测**，含每种心情三条引文、标签命中和非空回复断言。保留兼容行为与 UI 禁展示可以同时成立。后续以旧库、旧 JSON、空回响、真实 AI 回复和已归档票根做读入、重开、再导出与备份恢复对照。

## 4　34 项非回归可达性核对表

每项均须留存。下表「功能域」列与覆盖清单逐字对齐，路径是改版后的验收路线。操作名指现有接点，路径中的菜单层级按表 2 执行。「待验」突出白名单无法证明或当前实现有落差的部分。自动处理与跨端接口从真实触发点验收，不增设占位按钮。

| 序号 | 功能域 | 目标入口路径 | 现有接点与通过条件 |
|---|---|---|---|
| 01 | EPUB / TXT / GB18030 / MD / HTML / DOCX / PDF 导入 | 书房 → 导入 → 选文件，或拖入窗口 / `Ctrl+O`。TXT → 工具 → 更多 → 文本编码 → UTF-8 / GB18030。 | `shelf.rs::shelf` 的 `Import`、`mod.rs::render` 的 `on_drop` → `begin_import`、`reader.rs::drawer_tools` 的 `Encoding`。逐格式验净化、真实转换、入库、重开及编码切换。 |
| 02 | PDF 双栏、CMap、UTF-16BE 元数据、页眉页脚处理 | 书房 → 导入 → 文本型学术 PDF → 自动重排 → 打开书 → 工具 → 目录。 | 同 01 的导入链。按 README 验双栏先后顺序、FlateDecode、ToUnicode CMap、UTF-16BE 书名、跨页重复页眉页脚移除与标题分章。纯扫描件须明确提示。转换器未读。 |
| 03 | 内置公版馆与分类筛选 | 书房 → 找书 → 微光公版馆 → 分类 / 心情排序 → 收入并翻开、仅收入或继续阅读。 | `shelf_catalog_view`、`CatalogCategory`、`ShelfMoodPick`、`InstallCatalogBook`。保留 README 所列 10 部与全部原分类，筛选可回全部，心情只改顺序。 |
| 04 | OPDS 1.2 与 Calibre / Komga / Kavita | 书房 → 找书 → OPDS 书源 → 预设或添加名称和地址 → 拉取 → 进入分类 → 下载收入书架。 | `shelf_opds_view`、`OpdsAddFeed`、`OpdsFetchFeed`、`OpdsImportEntry`、`OpdsRemoveFeed`。`tick_features` 253–310 接收目录和 EPUB。三类服务均需验证。 |
| 05 | 书架状态、标签、编辑元数据、更换封面 | 书房 → 书卡更多或右击 → 切换状态 / 编辑书目与标签 → 保存 / 更换封面。搜索 → 状态筛选。 | `book_action_menu_modal` → `CycleBookStatus`、`EditBookMeta`、`SaveBookMeta`、`ReplaceBookCover`。想读、在读、完读、搁置可筛，标签可检索，移出须确认。 |
| 06 | 网页剪藏、RSS / Atom、离线慢读流、周末小报 | 书房 → 找书 → 慢读箱 → 输入网址剪藏，或添加 RSS / Atom → 拉取 / 试阅离线示范流 → 单篇收入或勾选 → 合订周末慢读小报。 | `shelf_slow_read_view`，I `slow-read-clipper-card`、`slow-read-rss-card`。`ClipWebUrl`、`RssAddFeed`、`RssFetchFeed`、`RssRemoveFeed`、`RssImportItem`、`LoadDemoSlowReadFeed`、`RssToggleSelect`、`CompileWeekendDigest`。验提纯与真实 EPUB 入库，无勾选现取前 6 篇以内。 |
| 07 | 九套官方主题与经典空间 | 设置 → 阅读空间 → 完整画廊 → 选空间。菜单 → 阅读空间 → 快切也可到达。 | `theme_switcher_modal`、`PickTheme`、`filtered_palette_commands`。九个 ID 为 `forest`、`totoro`、`spirited`、`howl`、`kiki`、`lantern`、`paper`、`night`、`prism`。按 DESIGN 验正文对纸面 ≥ 7∶1，次要文字与强调文字 ≥ 4.5∶1，控件边界 ≥ 3∶1。 |
| 08 | 自定义主题、DIY 预览、主题包导入导出 | 设置 → 阅读空间 → 我的私藏 → 新建 / 编辑 → 实时预览、WCAG 检查 → 保存 / 导出。导入 `.glowtheme` → 安全预检 → 确认启用或取消。 | `EditTheme`、`EditCustomTheme`、`PreviewTheme`、`SaveTheme`、`ExportTheme`、`ExportCustomTheme`、`ImportTheme`、`InspectThemePackage` → `theme_preview_modal` → `ConfirmImportThemePackage`。保留素材预览和删除确认。编辑器内部待验。 |
| 09 | 昼夜随动、暖光滤镜、减少动态 | 设置 → 阅读空间 → 昼夜随动 / 暖光 / 减少动态。书页 → 工具 → 排版 → 护眼暖光。 | `ToggleDaylightAuto`、`ToggleWarmFilter`、`ReducedMotion`，命令面板减少动效对应 `ToggleFlow`。核对 `bridge_theme`、`reader.ts::applyTheme`、W `#warm-filter` 和 `reader.css` 的系统、应用两种减动规则。 |
| 10 | 目录、全书搜索、滚动/翻页、书签、阅读位置 | 书页 → 工具 → 目录 / 搜索 → 结果跳转。更多 → 阅读方式 / 全部书签 → 留下、定位或移除。回书房 → 续读。 | `reader_drawer`、`SubmitSearch`、`Locate`、`Mode`、`Bookmark`、`DeleteBookmark`。`reader.ts::searchBook`、`sendLocation`、`reflow`、`open`。用真实图文 EPUB 验分页与滚动切换、改排版、重启后 CFI 锚点。 |
| 11 | 多色划线、批注、删除、回到原文 | 选文 → 色点 / 批注。书页 → 工具 → 划线 → 改色、编辑保存、回到原文、书摘卡或删除。 | `requestHighlight`、`addHighlight`、`removeHighlight`、`drawer_highlights`。`amber`、`sage`、`rose`、`prism` 四键持久化，按 CFI 定位，批注取消不覆盖原值。 |
| 12 | 112 词条离线词典与纸边注脚 | 选词 → 注脚，或选文 → 回响 → 纸边注脚 → 本地释义 → 自愿请求 AI。 | `requestFootnote` → `OpenFootnote` → `dictionary::lookup` → `drawer_footnote`。`AskAiFootnote` 另行触发。离线验词典规模、已收录和未收录分支，不自动外发。 |
| 13 | 久别重逢、防剧透前情唤醒 | 书房 → 续读 → 工具 → 久别重逢 → 前情唤醒 / 收起。收起后从更多 → 伴读 → 前情提要。 | `reader` 的 `resume_moment`、最近划线、章节与进度回退，`DismissReunion`、`ToggleCompanion`、`ensure_companion_preview`。保留上次位置、关键句、人物状态，不因关闭提示丢失。 |
| 14 | 防剧透人物关系图谱、段落共读 | 工具 → 更多 → 伴读 → 人物图谱 → 选人物 / 更新分析 / 海报。选文 → 回响 → 跨书记忆 → 确认发送范围 → 问问微光。 | `drawer_companion`、`CompanionTab(1)`、`SelectCharacter`、`RefreshCompanion`、`OpenCompanionPoster`。`drawer_echo` 的 `echo_memories` 保留本地 SQLite FTS5 跨书划线与解锁手账召回。`AskAiPassage` 与 `CancelAiPassage` 保留。验无命中、离线、取消和锁态。 |
| 15 | BYOK、本地模型与各 AI Provider | 设置 → AI 共读 → 选择提供方 → 地址、模型、自备密钥 → 测试连接 / 发现模型 → 保存。回到伴读或回响主动发起。 | `settings_ai_card` 3432 起，`SelectAiPreset`、`PickDiscoveredModel`、`TestAiConnection`、`SaveAiSettings`。保留 DeepSeek、通义千问、硅基流动、OpenAI、Ollama、LM Studio、llama.cpp、自定义兼容 URL。密钥遮蔽，仅存本机。 |
| 16 | 严格按进度截断未来章节 | 书页 → 工具 → 更多 → 伴读 → 本地预览 / 更新分析。选文共读、注脚和前情复用同一防剧透约束。 | `build_active_book_spoiler_context` 1943–1970 传 CFI、章节、进度给 `build_spoiler_safe_context`。`ensure_companion_preview` 有缓存直接返回。用未来章节独有文本验证回退进度、缓存、请求和回复均不越界，无法定位时不得放宽。截断器内部待验。 |
| 17 | 双轨 TTS、分段缓存、逐句高亮 | 设置 → 听书语音 → 自动 / 系统离线 / 兼容语音接口 → 保存。工具 → 更多 → 听书 → 播放、暂停、上下段、音色、语速、停止 / 清缓存。 | `settings_tts_card`、`drawer_tts`、`TtsStart`、`TtsClearCache`。保留云端及本地 Kokoro 和 `tts_cache/`。`tick_features` 161–206 → `TtsHighlight` / `TtsClear` → `highlightTtsSentence` / `clearTtsHighlight`，停止不损真实划线。 |
| 18 | 智能压低声景、睡前 60 秒渐弱熄灯 | 工具 → 更多 → 听书 → 开启智能压低、随静读计时停播 → 更多 → 静读计时 → 开始。 | B `tts-toggle-duck`、`tts-toggle-sleep`，`TtsToggleDuck`、`TtsToggleSleepTimer`、`tick_features`。验暂停恢复声景、最后 60 秒渐弱、归零停播。可见开关和压低调用，60 秒曲线待实测。 |
| 19 | 六轨自然声景混音台 | 菜单 → 声音 → 调音 → 选配方或分别调细雨、壁炉、微风、星穹、海轨、琴韵 → 总音量 / 开关。 | `soundscape_mixer_modal`、`ApplyMixRecipe`、`SetMixTrack`、`active_soundscape_mix`、`start_audio`。对应 `Rain`、`Fireplace`、`Breeze`、`Cosmos`、`Train`、`Piano`，验独立调节、叠加与收起后持续播放。 |
| 20 | 完整电台、收藏、睡眠定时、夜话段落 | 菜单 → 深夜电台 → 频段 → 搜索 / 调频 / 上下台 / 收藏筛选。电台 → 更多 → 睡眠定时 / 夜话下一段 / 主播 / 存入手账 / 舞台设置。 | `Page::Radio`、`RadioToggleDrawer`、`RadioTuneMhz`、`RadioToggleFavorite`、`RadioToggleFavFilter`、`RadioCycleSleepTimer`、`RadioNextSegment`、`RadioSetHostVoice`、`RadioSaveLineToJournal`。保留全台库、纯享、音量、场景与背景。电台内部仅凭动作和 DESIGN 定约，待验。 |
| 21 | 本地私藏音频目录与自定义流 URL | 深夜电台 → 更多 → 私藏音频 → 选择本地目录，或自定义流 → 输入 URL → 添加 → 选台播放 / 移除。 | `RadioPickLocalFolder`、`RadioAddCustomStream`、`RadioRemoveCustomStation`、`ConfirmAction::RemoveCustomRadioStation`。验真实目录、可播放流、失败反馈及移除确认。控件绑定待验。 |
| 22 | 心情随笔、回响、搜索、收藏、删除/撤销 | 手账 → 书写 → 可选心情 → 保存 → 可选「请求心情回复」或停止等待。选文 → 回响 → 存入日记。更多 → 搜索与筛选 → 全部 / 收藏 / 心情 / 阅读回响 / 票根。展开条目 → 收藏 / 删除 → 确认 → 撤销。 | `SubmitMood`、`CancelMood`、`SaveEchoToJournal`、`JournalFilter`、`Favorite`、`DeleteEntry`。保留失败重试，模型回应须主动请求。**缺口** `render_confirm` 459–465 明示删除不可恢复，未见撤销动作。目标增加单条删除后 5 秒内撤销，恢复原条目与关联。确认前取消不能充当撤销。 |
| 23 | 4-7-8 呼吸室 | 手账 → 更多 → 呼吸室 → 开始 1 分钟呼吸 → 主动结束或到时退出。也可 `Ctrl+K` → 呼吸。 | `run_palette_command`、`journal_breathing_open`、`breathing_started`、`prism::breathing_phase_for`。验吸 4、停 7、呼 8，减少动态仍有文字节拍，结束停帧。 |
| 24 | 月度静读日历与阅读记录 | 手账 → 更多 → 阅读记录 → 月度静读日历 → 当月每日时长、活跃日、总时长及独立的全库完读数。 | `journal` → `current_ym`、`monthly_reading_summary`、`daily_minutes`。与既有记录逐日比对，零分钟和空月正常，折叠或切页不清零。 |
| 25 | 跨时空重逢明信片 | 手账 → 更多 → 重逢明信片 → 换一封 → 有位置时回到书中这一段。 | `daily_rediscovery`、`NextRediscovery`、`OpenAt`。只使用真实历史和来源，缺位置不伪造跳转，无记录或锁定时不展示隐私内容。 |
| 26 | 完读票根与完读信 | 书卡更多或工具 → 更多 → 完读仪式 → 查看书摘和信 / 主动 AI 润色 → 珍藏或更新 → 保存 PNG。手账 → 更多 → 搜索与筛选 → 完读票根 → 展开 → 重导 PNG。 | `completion_ceremony_modal`、`OpenCompletionModal`、`GenerateAiCompletionLetter`、`ConfirmCompleteBook`、`SaveCompletionTicketPng`、`SaveJournalTicketPng`。保留已有信、离线信、摘录及归档。现取末次划线，若开放自选须保留该回退。按表 3 验去号与旧票兼容。 |
| 27 | 手账隐私锁及搜索/导出隔离 | 手账 → 更多 → 私密锁，或 `Ctrl+K` → 切换手账私密遮罩 → 解锁。 | `ToggleJournalLock`、`journal_locked`。锁定时既有搜索、筛选、缓存命中、导出、书摘卡、票根、明信片与 AI 上下文均不得泄露手账。须从命令面板和已打开抽屉复测。现 `journal` 1032–1073 的收藏、删除和回书位于 `!locked` 块外，目标锁态禁止旁路。 |
| 28 | Obsidian Vault、单书 Markdown、Notion CSV | 手账 → 更多 → 导出 → 手账 Markdown / Obsidian Vault / Notion 书单 CSV。书房 → 书卡更多 → 导出单书 Markdown。 | `ExportJournalMarkdown`、`ExportObsidianVault`、`ExportBookMarkdown`、`ExportNotionCsv`。锁态阻断手账和 Vault，单书传空手账切片，Notion 仅传 `books`。核对实际文件、引用及隐私，不能只看按钮禁用。 |
| 29 | ZH-CN / EN-US 全界面双语 | 设置 → 通用与快捷键 → 语言 → 简体中文 / English → 切页、打开抽屉、选文和电台后复验。 | `SetLocale` → `sync_input_placeholders`、`configure` → `reader.ts::applyLocale`。覆盖引导、命令、错误、确认、预检、票根与读屏文本。`features.rs` 1125 等存在硬编码中文，不能视为已全覆盖。 |
| 30 | GitHub 私有仓库与本地同步盘 E2EE | 设置 → 同步与备份 → GitHub 私有仓库或同步盘目录 → 配置连接 → 开启 E2EE → 填写或生成并备存密钥 → 测试、保存、立即同步。 | `settings_sync_card`、`SelectSyncMode`、`PickSyncFolder`、`ToggleSyncE2ee`、`GenerateSyncPassphrase`、`TestSyncConnection`、`RunSyncNow`。保留同步原书、退出同步、三向合并、墓碑删除及防降级。密钥和令牌仅本机 `secrets.json`，两端合并与加密待验。 |
| 31 | SQLite 健康检查、FTS 重建、VACUUM、清理 | 设置 → 同步与备份 → 健康诊断 → 刷新检查 → 修复与优化 → 再检查。 | `settings_diagnostics_card`、`RefreshDiagnostics`、`RepairDatabase`。用可恢复副本验 `quick_check`、FTS5 重建、`VACUUM`、冗余目录清理，前后核对有效数据和检索结果。 |
| 32 | `.glowbackup` 备份恢复与脱敏诊断 | 设置 → 同步与备份 → 备份恢复 → 导出完整包 / 选择包恢复。健康诊断 → 导出脱敏报告。 | `ExportFullBackup`、`ImportFullBackup`、`ExportDiagnosticsReport`。验有密钥时整包加密、旧包无损合并、新笔记保留、报告无正文与凭证。完整备份含手账，必须明确说明范围，不能借此绕过手账隐私。 |
| 33 | 快捷命令、快捷键、更新检查 | 菜单 → 快捷指令或 `Ctrl+K`。设置 → 通用与快捷键 → 快捷键速查 / 检查更新 → 有新版时打开下载。 | `bindings`、`command_palette_modal`、`shortcuts_modal`、`CheckForUpdates`、`OpenUpdateDownload`。复验 `F1`、`Ctrl+/`、导入、搜索、翻页、命令筛选与 `Esc` 返回，更新失败可恢复。 |
| 34 | 移动端 C-ABI 与伴侣内核 | iOS Swift / Android Kotlin-JNI / Flutter `dart:ffi` 宿主 → `include/glow_mobile.h` 对应的 C-ABI → `crates/mobile-ffi` → JSON 信封。 | 依据 README 与覆盖清单保留接口、错误行为及 panic 隔离。以宿主调用验书架进度、听书分段、离线注脚、手账检索、重逢组件和 E2EE 合并。未读取实现，不臆造函数或桌面入口。 |

**放行条件**　后续逐行记录入口、实际结果与重启后数据，覆盖宽窄窗、两种语言、键盘和指针、锁定与解锁、离线与配置模型。补核 `tests.rs` 既有断言、单条删除撤销、启动预热、历史票根、正文快捷键和防剧透缓存后，按 README 分别验证 core / mobile-ffi、GPUI、Web 阅读面、桥接、端到端与原生窗口。任一项仅能看到入口、无法完成操作或破坏历史数据，均不得判为通过。

## 5　书海（M2）非回归项

本节对应 [DESIGN §3.4](../DESIGN.md) 的「书海 · 在线找书」，与 §4 的 34 项并存，不替换、不重编号。S 系列只约束 M2 新增面；每一项的「证据位置」在验收时由实际产物填入（文件名、命令与截图路径），未填不得判为通过。

| 编号 | 非回归项 | 目标入口路径 | 通过条件 | 证据位置（待填） |
|---|---|---|---|---|
| S-01 | 书海是找书展开后的第 5 标签，旧 4 标签索引不变 | 书房 → 找书 → 标签条第 5 项「书海」；`Ctrl+K` → 「书房 · 打开书海」 | 标签共 5 项且原有 4 项的顺序与索引未变；roving tabindex 支持 ← → / Home / End，5 项均可聚焦；命令面板先到书房再选中书海 | 待填 |
| S-02 | 书房首屏预算仍为 ≤ 6 | 书房默认视口（无悬停、无选区、无抽屉） | 计数仍为菜单、续读、书列、搜索、导入、找书；书海未展开时不出现任何书海常驻元素 | 待填 |
| S-03 | 移动三底栏不变 | 移动视口（如 390×844）书房 / 书页 / 手账 | 三底栏项数、顺序与命中区未变；书海与收书篓均不压、不遮、不替换底栏 | 待填 |
| S-04 | 行式结果：每行一个主操作 | 书房 → 找书 → 书海 → 搜索 → 结果列表 | 结果区始终单列；每行一个可聚焦目标且只有一个主操作；来源 / 许可 / 格式 / 大小常显；无彩色封面墙、无第二栏、无行内按钮堆叠 | 待填 |
| S-05 | 信笺抽屉的焦点与模态语义 | 行 → 信笺 → 下载 → 完成 / 失败 / 取消 → `Esc` | `role="dialog"` + `aria-modal="true"`；Tab / Shift+Tab 陷阱循环；`Esc` 关闭并还焦原行；模态内完成只做模态内焦点回收，不夺背景焦点；打开信笺时结果区仍单列 | 待填 |
| S-06 | 下载 → 校验 → 入库 → 仅点击才打开 | 信笺内主操作 → 收书篓 → 完成 → 「立即阅读」 | 下载只在信笺内发起；完成前经大小 / Content-Type / 魔数 / 解压校验；入库后才出现「已收入书房」；未点「立即阅读」时不调用打开阅读器；不自动跳转 | 待填 |
| S-07 | 取消 / 失败 / 限速 / 人工验证的中文提示 | 信笺下载 → 取消；注入失败 → 重试；上游返回 429 / challenge | 取消清任务且不产文件；失败给中文原因 + 重试，失败行 `role="alert"`；`RateLimited{retry_after}` 与 `HumanVerificationRequired` 只提示、不重试、不伪装、不绕过 | 待填 |
| S-08 | 收书篓不遮内容、不压底栏、不夺焦 | 书海 → 发起下载 → `Esc` 离开信笺 → 收书篓 | 空篓隐藏；主体预留空间使末行位于状态条之上；不压移动三底栏；后台完成不移动焦点，重建后焦点恢复篓内主按钮 | 待填 |
| S-09 | provenance 全链路与 SHA-256 可重算 | 书海行 → 信笺 → 收入书房 → 书卡 / 书目更多 → 导出 / 备份 / 诊断 | 来源名与许可在行、信笺、书卡一致；DB 中 `json_extract(book_json,'$.source.kind')` 与界面一致；快照登记来源 / 日期 / 许可 / 商标与 SHA-256，且哈希可重算比对 | 待填 |
| S-10 | 来源笺替代源完整 + 可复制 OPDS 纯文本 + 导入指引 | 书海 → 书源 chip → 来源笺；空态 | 替代源列表完整（中文维基文库 / Project Gutenberg 目录 / Open Library 元数据 / 用户自建 OPDS / 本地导入）；OPDS 地址为可复制纯文本而非链接；空态同时给重置与导入指引 | 待填 |
| S-11 | Z-Library 仅不可聚焦纯文本披露 | 书海 → 来源笺 | 只出现不可聚焦纯文本「不提供接入」与不可聚焦纯文本核查记录；无 details / summary、无域名、无路径、无外链、无可聚焦入口；页面文本、`aria-label`、`title` 与按钮可访问名称均不含该域名 | 待填 |
| S-12 | 网络加固量化达标 + 未达标硬禁用（负向单测） | core 单测 + 桌面 `OnlineSearchSubmit` / `OnlineImportEntry` 负向路径 | 单文件 ≤ 32MB、解压总量 ≤ 100MB、重定向 ≤ 3 且逐跳重验、仅 HTTPS（dev 回环例外；另对用户显式确认的自建书源主机放宽为 `UserFeed`，且仍拒元数据地址与跳主机）、连接 ≤ 10s、总 ≤ 45s 均达标；**已配置代理时仅放行解析结果落在 fake-IP 段 `198.18.0.0/15` 的地址，私网/环回/链路本地/元数据仍无条件拒绝**；`resolve_download` 对 `Ready(ticket)` 强制校验主机白名单；未加固或 `DESIGN.md` 首行版本未达 v2.4 时，命令层直接返回中文错误且不发任何请求 | 待填 |
| S-13 | Bridge v1 零漂移 | `task check:contracts` / `cargo test -p glow-core bridge` | `BRIDGE_PROTOCOL_VERSION = 1`；11 命令与 15 事件不变；`generated_typescript_bindings_are_up_to_date` 通过；书海未向桥接协议新增任何字段或变体 | 待填 |

**放行条件（书海）**　逐行记录入口、实际结果与重启后数据，覆盖宽窄窗、两种语言、键盘 / 指针 / 触控、减动与九套主题，并区分真机走查与回环 stub / 仿真证据（见 DESIGN §3.4.12）。未填证据位置、或仅能看到入口而无法完成操作的项，均不得判为通过。

## 6　第三轮新增能力的可达路径（非回归）

本节只约束第三轮新增面，与 §4 的 34 项、§5 的 S 系列并存：不替换、不重编号、不放宽任何既有预算。每项落地后须复跑 §4 对应行（10 目录 / 搜索 / 书签、20 电台、29 双语等）确认无回归。编号 `N-*` 只用于本节。新增能力若需桥接字段，只能用基线已有的两个可选字段（`BridgeTheme.book_style`、`BridgeCommand::Locate.pulse`），不得新增变体；再扩字段须按 DESIGN §7.3 走升版流程。「证据位置」由实际产物填入（文件名、命令与截图路径），未填不得判为通过。

| 编号 | 新增能力 | 目标入口路径 | 通过条件 | 现状与证据位置（待填） |
|---|---|---|---|---|
| N-01 | 跳转回退条 | 书页 → 工具 → 目录 / 全书搜索 / 全部书签（或手账 → 重逢明信片 → 回到书中这一段）→ 正文下方出现回退条 → 「回到原处」/ 关闭钮 / `Esc` / 翻页 / 15 秒到期 | 只在 `locate` 且跳转前后 CFI 不同时出现一次；回到原处后 CFI 与跳转前一致，`location` 正常提交；关闭、`Esc`、翻页、重新 `open` 与 15 秒到期均消失并注销计时；不进入专注工具条、不新增常驻项（书页 ≤ 4、专注 ≤ 2）；出现与返回各一次 polite 播报；只动 `opacity` / `transform` 且 ≤ 200ms，减动时无过渡；强制颜色用系统画布与真实边框；容器与关闭钮的可访问名称随语言切换 | 已落地（基线）。锚点：`web/src/index.html` `#jump-back` / `#jump-back-go` / `#jump-back-close`；`web/src/reader.ts` `showJumpBack` / `hideJumpBack` / `returnToJumpOrigin` / `JUMP_BACK_MS`；`web/src/reader.css` `#jump-back`；`web/tests/reader.spec.ts`。**缺口**：① 容器 `aria-label` 与关闭钮 `aria-label` / `title` 为固定中文，需补 i18n（§4 第 29 项）；② 关闭钮桌面命中区 28×28px，低于 DESIGN §2.3 的 32×32px 下限（触控 `pointer: coarse` 下已为 44×44px） |
| N-02 | 书籍体例（`book_style`） | 书页 → 工具 → 排版调音台 → 书籍体例开关 | 开关只在排版调音台内，不新增首屏常驻项、不进专注工具条；开启后正文首行缩进 2em、两端对齐、段间距归零，关闭后回到 DESIGN §2.3 默认；不改字号 / 行距 / 版心 / 墨色 / 对比度，不改 `pre` / `code` / `blockquote`；切换走 `configure` 零闪白（保留 DOM、墨痕、CFI，不重新 `open`）；缺省不传字段时行为与 v2.3 一致；两种语言与九套主题下版式一致 | 契约字段已在基线（`crates/core/src/bridge.rs` `BridgeTheme.book_style`）；桌面 `mod.rs::bridge_theme` 现固定 `book_style: None`，正文尚未消费 → 待接线后复验 |
| N-03 | 搜索命中脉冲（`locate.pulse`） | 书页 → 工具 → 全书搜索 → 结果跳转 → 目标句脉冲高亮；书签 / 明信片跳转同路 | 到达后目标句只做一次 ≤ 200ms 的 `opacity` 脉冲（不做持续动画、不改布局）；脉冲不写入划线、不改 CFI、不产生第二处进度；`pulse` 缺省时无脉冲；取消或过期的搜索结果不得回填脉冲；读屏播报一次跳转结果 | 契约字段已在基线（`crates/core/src/bridge.rs` `BridgeCommand::Locate.pulse`）；桌面 `actions.rs` 三处固定 `pulse: None`，正文尚未消费 → 待接线后复验 |
| N-04 | 选区「摘录」格式化复制 | 选文 → 复制路径（系统选区菜单 / `Ctrl+C` / 摘录动作）→ 剪贴板得到带书名与章节的格式化摘录 | 不扩出 DESIGN §4.1 第一阶第四组控件：摘录必须落在既有三组或系统复制路径内；格式化文本只含真实原文、书名与章节，不含编号、热度、统计或模板句；沿用既有 `BridgeEvent::Copy { text, cfi }`，不新增变体；复制不抢焦点、不弹 Toast；锁态下不泄露手账内容；两种语言各一套格式 | 事件已在冻结契约内（`crates/core/src/bridge.rs` `BridgeEvent::Copy`），正文当前未发送 → 待落地。**待裁决**：若需新按钮，须先确认不违反 §4.1「第一阶仅三组」 |
| N-05 | 专注模式「本章约 N 分钟」 | 书页 → 工具 → 专注 → 页脚那一处进度位显示本章剩余时间 | 必须并入 DESIGN §3.2 的「页脚仅一处章节进度」，不新增第二处进度或常驻项（专注仍 ≤ 2）；数值为估算并标「约」，不做倒计时压力、不做打卡 / 排行 / 编号；只在可见值变化时刷新，不驱动持续帧；语义进度仍提供可读值；减动与强制颜色同验 | 待落地。现状：`web/src/reader.ts` 仅有 `#zen-pct` / `#zen-chapter`，无剩余时间 |
| N-06 | 调频盘键盘与播报 | 菜单 → 深夜电台 → 底部调频盘（`role="slider"`） | ← / ↓ −0.1、→ / ↑ +0.1 MHz；`PageUp` / `PageDown` 跳到上 / 下一个电台（无电台时回退 ±1.0 MHz，到头停在最末 / 最前一档）；`Home` / `End` 到 88.0 / 108.0；`keydown` 只预览、`keyup` 才提交；`aria-valuetext` 在 0.6 MHz 吸附半径内带台名；换台后 `#sr-live` 播报一次「已锁定 …」；拖动、滚轮与键盘共用同一预览值与夹紧范围；首次聚焦提示不得常驻 | 已落地（基线）。锚点：`web/src/radio/index.html` `#fm-dial` / `#sr-live`；`web/src/radio/ui.ts` `renderFmDial` / `nearestStation` / `stepStation` / `bindFmDial`；`web/src/shared/i18n.ts` `dialValueWithStation` / `announcedStationLocked`。首次聚焦提示待补 |

**放行条件（第三轮新增）**　逐行记录入口、实际结果与重启后数据，覆盖宽窄窗、两种语言、键盘 / 指针 / 触控、减动、强制颜色与九套主题；新增面不得提高任何既有页面的常驻预算，不得新增桥接变体，不得引入持续帧。未填证据位置、或仅能看到入口而无法完成操作的项，均不得判为通过。
