# 微光阅读 · 原生桌面面地图（crates/desktop/src，2026-12 快照）

> 只读侦察，未改任何文件。行号以当前工作树为准。

## 0　模块总览

| 文件 | 行数 | 职责 |
|---|---:|---|
| `main.rs` | 442 | 进程入口：数据根、单实例锁、窗口状态、GPUI app 启动、`cx.bind_keys(app::bindings())`（`main.rs:99-118`） |
| `platform.rs` | 927 | WebView 宿主：`origin()/radio_origin()`（69/77）、内嵌字体表 `EMBEDDED_FONTS`（88）、自定义协议响应、CORS/Range、`create_reader`（799）/`create_radio_stage`（593）、`Assets`（843） |
| `prism.rs` | 2435 | 原生动效引擎 + 全部 `canvas()` 绘制：`MotionEngine`（56）、`MotionSnapshot`（36）、棱镜光束、呼吸球、唱片、电台灯、调频盘 |
| `quotecard.rs` | 5323 | 书摘卡 / 完读票根 PNG 渲染（cosmic-text 排版 + SDF 圆角），`QuoteCardDraft`（300）、`CompletionTicketDraft`（338） |
| `radio.rs` | 3156 | 电台音频：台站表、FFT 频带、rodio Source、遥测 |
| `soundscape.rs` | 2162 | 声景合成器（模态合成 / 粉噪 / 混音配方 `MIXER_RECIPES`:178） |
| `tts.rs` | 897 | 听书播放器 + 压低包络（`DuckEnvelope`:42）、`TtsBarSync`:82 |
| `app/mod.rs` | 4874 | `ReadingApp` 状态、页面枚举、`Action`、Render 根、WebView 显隐、主题安装、唤醒调度 |
| `app/sidebar.rs` | 383 | 侧栏 + 边缘触发条 |
| `app/reader.rs` | 3222 | 书页宿主 + 全部原生抽屉 |
| `app/shelf.rs` | 4628 | 书房 / 公版馆 / 慢读箱 / OPDS / 书海 |
| `app/mood_journal.rs` | 4510 | 手账页 + 呼吸室 + 草稿去抖 + 撤销删除 |
| `app/journey.rs` | 1089 | 阅读旅程页 |
| `app/themes_view.rs` | 1984 | 偏好设置页 + 主题编辑弹层 |
| `app/modals.rs` | 3515 | 全部弹层（命令面板 / 确认 / 计时 / 快捷键 / 主题预览 / 书菜单 / 书海来源笺） |
| `app/features.rs` | 7438 | 伴读 / 听书 / 氛围浮层 / 设置各分区卡片 |
| `app/actions.rs` | 3609 | 事件泵 `tick()`、`event()`、`act()/perform()` 分发 |
| `app/theme_meta.rs` | 1614 | 主题派生色、表面/描边/遮罩、通用控件（按钮/滑块/开关/分段）、`hex()` |
| `app/radio_view.rs` | 4803 | 电台页（WebView 舞台 + 原生降级）、电台抽屉 |
| `app/prewarm.rs` / `resume.rs` / `smoke.rs` | 423/256/989 | 预热、续读切片、smoke 驱动与截图 |

## 1　应用状态与页面切换

**`ReadingApp`（`app/mod.rs:1049-1440`）** 是一个巨型单实体，字段按职责分组：

- 核心：`store: Store`、`page: Page`、`webview: Option<Entity<WebView>>`、`reader_shell`、`session/request/last_event/rx`（桥接信封）、`opened`、`last_sent_reader_config`
- 预热与报告：`reader_prewarm*`、`pending_page_report`、`perf_tracer`、`perf_render_count`、`motion_frame_requests`
- 书页：`active_book`、`toc`、`drawer: String`（抽屉 id）、`focus_mode`、`zen_reveal_top/bottom`、`search_input/search_results/search_query`、`reader_source/reader_cfi/reader_load_started/reader_retry_used`、`reader_sidebar_open`、`reader_session_*`
- 回响 / 划线：`echo*`、`echo_input`、`echo_memories`、`highlight_note_input`、`footnote_*`
- 手账：`mood`、`mood_input`、`journal_draft_scheduler/disk/bootstrap`、`pending_journal_deletes`、`journal_search`、`journal_lock_epoch`、`breathing_started`
- 书房 / 书海：`shelf_*`、`catalog_category`、`opds_*`、`online_*`（含 `online_focus: OnlineFocusHandles`）、`clip_*`、`rss_*`、`gallery_images`
- 弹层 / 焦点：`active_modal: Option<ActiveModal>`、`modal_return_focus`、`modal_error`、`palette_*`、`settings_tab`、`focus: FocusHandle`、`mixer_trigger_focus`、`slider_focuses/bounds`、`active_slider_drag`
- 主题：`draft`、`preview`（`theme()` 优先用 preview：`mod.rs:2363`）、`fields`
- 音频：`audio`、`fading_audio`、`chime_audio`、`tts_*`、`radio_*`（含独立 `radio_webview` 与 `radio_rx`）
- 时钟：`test_clock_now` / `test_utc_now`（`ui-test`）、`event_wakeup`、`deadline_wakeup_gen`、`frame_scheduled`、`motion: MotionEngine`

**页面切换机制**：DESIGN §1.1 里的 `NavigationHost / PageHost / OverlayHost` **没有同名实现**（全仓 grep 只命中 DESIGN.md 与二进制产物）。实际是 `impl Render for ReadingApp`（`mod.rs:4515-4820`）里手工拼装的三段：

1. `let page = match self.page { Shelf => self.shelf(), Reader => self.reader(), Radio => self.radio_page(), Journal => self.journal(), Themes => self.theme_page(), Journey => self.journey() }`（`mod.rs:4636-4643`；`Page` 枚举 `mod.rs:207-214`）；
2. `main = v_flex(flex_1) → div(flex_1).opacity(0.82+0.18*page_fade_progress).child(page)`，再挂书房收书篓 `online_dock_bar`（`mod.rs:4660-4680`）——即 PageHost；
3. `root = h_flex.relative#glow-app.key_context("GlowReading").track_focus(&self.focus)`，依次 `child(背景图/场景图/遮罩)` → 侧栏或边缘触发条 → `main` → 浮动 Toast → 首启隐私便签 → `active_modal` 分派 → 书海覆盖层（`mod.rs:4682-4815`）——即 NavigationHost + OverlayHost 合在根上。

切页统一走 `Action::Page(page)` → `perform()`（`actions.rs:804-835`）：无书时回落书房并展开公版馆、离开书页先 `flush_reader_session()`、设 `page_transition_at`、重新 `install_native_theme()`、恢复焦点、`schedule_next_deadline_wakeup()`。侧栏显隐由 `is_sidebar_visible()/show_sidebar_edge_trigger()`（`mod.rs:3007-3020`）按页决定。

## 2　各页面元素树与样式手法

通用手法：**没有 CSS、没有 GPUI 主题组件树**——全部 `div()/h_flex()/v_flex()` + gpui-kit 组件（`Button`、`Icon`、`Input`、`Textarea`、`canvas`、`img`）+ `gpui_kit::assets::IconName`（图标表在 `platform.rs:14-67`）。颜色一律 `rgb(hex(&t.<slot>)).opacity(α)`（`theme_meta.rs:1385`），表面/描边走 `card_surface()/subtle_surface()/hover_surface()/active_surface()/border_subtle()/border_strong()`（`theme_meta.rs:400-437`）。圆角以 `rounded(px(8.))`（38 处）与 `px(6.)`（13 处）为主，卡片用 `rounded_lg()/rounded_xl()/rounded_2xl()`；阴影只出现在弹层与设置卡（`shadow_sm/md/lg`，`modals.rs` 8 处、`features.rs` 8 处、`themes_view.rs` 6 处）；字号常量 `TEXT_DISPLAY 24 / TEXT_HEADING 17 / TEXT_BODY 14 / TEXT_SM 12.5`（`mod.rs:96-99`）；字体角色 `ui_font()/display_font()/editorial_font()`（`mod.rs:2372-2393`）。

- **书房** `shelf.rs:590 shelf()`：`v_flex` 主体 → hero 区（续读纸卡「书名 + 原文切片 + 单条进度 + 实心 CTA」，或首启示范卡）→ 查找/导入展开（5 个下划线标签 `ShelfTab`，顺序唯一来源 `mod.rs:119-167`）→ 单一书列（封面 `cover_craft()` `shelf.rs:4293`，`COVER_RADIUS=6`、`COVER_WARM_ANCHOR=0xd8a65a` `shelf.rs:4263-4266`）。子视图：`shelf_catalog_view`(2314)、`shelf_slow_read_view`(1961)、`shelf_opds_view`(3990)、`shelf_online_view`(2925)；书海信笺抽屉 `online_detail_drawer`(3374)、来源笺 `online_source_sheet`(`modals.rs:3059`)、底部收书篓 `online_dock_bar`(3844)。
- **书页宿主** `reader.rs:262 reader()`：纵向 `stage` = 静默页眉 `reader-header`（40px，返回书房 / 书名·章节 / 工具触发）→ 折叠工具条 `reader-top-tools-bar`（目录·搜索·排版·划线·听书·伴读·专注·更多）→ `body`（`h_flex`：`reader-stage-wrap`（WebView + `reader_stage_backdrop()` 骨架）| 抽屉面板）→ 可选内联完读纸条 `reader-inline-completion` / `reader-closing-slip` → 页脚 `reader-footer`（38px，上/下一页、单一百分比、专注计时、书签）。专注态隐藏上下条（`show_top/show_bottom`）。
- **抽屉** `reader.rs:970 reader_drawer()`：按 `self.drawer` 字符串分派 `drawer_tools`(2838)/`drawer_companion`(`features.rs:4339`)/`drawer_tts`(`features.rs:5019`)/`drawer_footnote`(2475)/`drawer_highlights`(1383)/`drawer_type`(1701)/`drawer_echo`(1837)/toc/search/bookmarks；窄窗排版走 `compact_typography_sheet`(838)。
- **手账** `mood_journal.rs:2131 journal()`：锁态只渲染 `journal-locked-veil-bar`（无计数/日期）；否则标题行 + 「更多」→ 左写作纸 `journal-writer-pane`（`Textarea` + 可选心境 chips + 派生提示语）→ 右时间线 / 阅读记录；二级抽屉用 `spoilers` 集合里的 `__journal_*` 标志位。
- **旅程** `journey.rs:545 journey()`：滚动容器 `journey-scroll` + `max_w(1160)` 内容：页眉 + 锁态占位 / 空态留白 / 五段（开场、书脊 `journey_spines`、时间河流 `journey_river`、句子 `journey_sentences`、写给明年 `journey_next_year`）。测试钩子 `take_rendered_journey_text()`（`journey.rs:44`）。
- **偏好设置** `themes_view.rs:502 theme_page()`：五标签条 `settings-tab-strip`（阅读空间 / AI 共读 / 听书语音 / 同步与备份 / 通用与快捷键，激活态下划线 2px）→ `max_w(1160)` 内容；空间卡片 `theme_card`(162)，其余分区 `settings_ai_card`(`features.rs:6011`)、`settings_reading_card`(6291)、`settings_tts_card`(6351)、`settings_sync_card`(6601)、`settings_diagnostics_card`(7064)、`settings_general_card`(`themes_view.rs:829`)、`settings_comfort_card`(1069)。主题编辑弹层 `theme_editor_modal`(1196)。
- **侧栏** `sidebar.rs:5 render_sidebar()`：184px 定宽 `v_flex`（`card_surface()` + 右 1px 线），品牌微标（兼命令面板入口）→ 三轴导航（书房/书页/手账，`nav_button_with_selector`）→ 弹性留白 → 氛围胶囊行（`sidebar-ambient-capsule`，主区开浮层、尾键 `radio-trigger` 直进电台）→ 偏好设置行；收起态是 36px `sidebar-edge-rail`（`sidebar.rs:349`）。
- **氛围浮层** `features.rs:5437 soundscape_mixer_modal()`（声音 / 阅读空间两页、六轨混音、九空间画廊、光瓶 `prism::light_vial_canvas`）。
- **命令面板与弹层** `modals.rs`：`command_palette_modal`(1531，560px 宽、`rounded_2xl`、`shadow_lg`、遮罩降到 30%)、`render_confirm`(193)、`focus_timer_modal`(1219)、`shortcuts_modal`(2547)、`quote_card_modal`(403)、`completion_ceremony_modal`(2181)、`theme_preview_modal`(2219)、`book_action_menu_modal`(2820)、`render_floating_toast`(4)、`render_welcome`(141，首启就地隐私便签)、`modal_inline_error`(102)。模态遮罩统一 `modal_scrim()`（`theme_meta.rs:225`，暗 0.72 / 亮 0.48）。

## 3　原生抽屉 / 纸签的矩形分配（与 WebView 互不相交）

做法是**布局兄弟节点**而非浮层：`reader()` 的 `body` 是一个 `h_flex`，WebView 只被放进 `reader-stage-wrap`（`reader.rs:442-456`），抽屉是它的兄弟（`reader.rs:497-535`），因此 GPUI 排版天然给两者互不相交的矩形：

- 回响并排（可用宽 ≥ 916，`mod.rs:3232`）：舞台 + `gap 16px` + 300px `echo-margin-slip`；
- 回响窄窗（< 916）：舞台在上、40% 高 `echo-bottom-dock` 右对齐 300px 纸条（`reader.rs:466-496`）；
- 其它抽屉：宽窗 356px 定宽面板 + 左 1px 线；窄窗（`is_narrow_reader`，`mod.rs:3235`：可用宽 − 364 < 640）面板吃掉剩余宽度且 `show_stage=false`（WebView 被 `hide()`）；
- 窄窗「排版」走底部 `compact_typography_sheet`（同样在 WebView 之外）。

WebView 显隐：`mod.rs:4597-4606` 的 `visible` 判定后 `view.show()/hide()`。**已知限制**（`reader.rs:163-168` 注释）：WebView2 是父窗口上的原生子窗口，GPUI 浮层画不到它上面——所以模态期间 `reader_stage_backdrop()` 只画一层素纸 `reader-stage-covered`，正文不可见（DOM/CFI 不丢）。

## 4　主题 / 令牌读取

- 真源是 `crates/core/src/model.rs:1241 pub struct Theme`（`background/paper/text/muted/accent/font/font_size/line_height/width/overlay/image/font_asset/audio/volume/reduced_motion`），九套空间由 `model::themes()` 给出；原生侧 `ReadingTheme = glow_core::Theme`。
- **`crates/core/src/tokens.generated.rs` 目前没有任何模块声明、无人消费**（文件头自述），原生面不用它；`crates/core/src/theme.rs` 提供 `color()/relative_luminance()/is_dark_hex()/contrast_u32()/hsl_saturation()/blend_over()/derive_functional_border()`。
- `app/theme_meta.rs` 是原生面的令牌适配层：`is_dark()`(58) 判纸面亮度；语义色 `danger/success/warning_hex`(61-69) 与 `input_border_hex`(70) 为双极性硬编码常量（与 DESIGN §2.2 表一致）；`theme_cover_palette`(185)、`spine_shadow_color`(213)、`modal_scrim`(225)、`theme_hud_palette`(238)。
- 用色规范：`rgb(hex(&t.accent)).opacity(0.12)` 这类写法；交互态 `hover_surface/active_surface`；结构性 1px 线 `border_subtle()`（text 12%）。
- `install_native_theme()`（`mod.rs:2394-2445`）在切页 / 改主题时把同一套色写进 gpui-kit 的 `KitTheme`（background/foreground/border/input/ring/primary/danger + `radius=10`、`font_size=14`），自定义字体通过 `text_system().add_fonts()`。

## 5　键盘、IME、焦点、AccessKit

- 全局键：`bindings()`（`mod.rs:4852-4878`，上下文 `GlowReading`）：`escape`、`ctrl/cmd-k`、`ctrl/cmd-/`、`f1`、`ctrl/cmd-o`、`ctrl/cmd-f`、`alt-m`、`pageup/pagedown/left/right`；书海层另有 `OnlineLayerTab / OnlineLayerTabPrev`（上下文 `ONLINE_LAYER_CONTEXT`，`mod.rs:92`）。根节点用 `.on_action(...)` 接住（`mod.rs:4716-4745`）。
- **Esc 栈**：`handle_escape()`（`mod.rs:4126-4215`）自上而下：旅程返回 → 书海来源笺/信笺/清搜索 → 主题编辑器 → 模态 → 书籍编辑 → 划线备注 → 抽屉 → 书页侧栏 → 手账更多/二级层 → 书房搜索/找书 → 侧栏收起 → 专注 → 电台纯享 → 离开电台。
- 局部键盘：`capture_key_down` 用于命令面板上下键（`modals.rs:1668-1694`）与滑块（`theme_meta.rs:973-996`，含 home/end）；`on_key_down` 用于书海行、搜索命中、伴读证据行的 enter/space（`shelf.rs:1644`、`reader.rs:1248`、`features.rs:4303`）；书海层焦点陷阱 `cycle_online_layer_focus()`（`mod.rs:3661-3680`）。
- 焦点：`open_modal()` 先 `capture_current_focus()`（`mod.rs:3298`，候选含各 Input/Textarea、mixer 触发器、滑块、根 focus）存入 `modal_return_focus`，关闭时还原（`close_modal()` `mod.rs:3364-3382`）；书海关闭后 `focus_online_row()` 还焦原行。
- **IME**：桌面 crate 里没有显式输入法代码（grep 无 composition/marked_text）；依赖 gpui-kit `Input/Textarea`，根上另接 `InputEscape` action（`mod.rs:4719`）让输入框内的 Esc 也能走同一栈。DESIGN §1.2「输入法组合中不截键」在原生侧未做专门处理。
- **AccessKit**：走 GPUI 的 `role()/aria_label()/aria_*_numeric_value()/track_focus()/focus_visible()`，例如滑块 `Role::Slider` + 数值（`theme_meta.rs:938-952`）、侧栏各项 `Role::Button + aria_label`（`sidebar.rs`）。全仓 `aria_label` 46 处、`Role::` 若干；**没有** `forced_color`/高对比通道（DESIGN §2.2 已登记落差）。`debug_selector(|| "…")` 是测试/截图用的稳定选择器。

## 6　动效与静止态

- 动效只做 `opacity` 淡入：页切换 `page_fade_progress`（160ms 三次缓出，`mod.rs:4551-4557`）、抽屉 `drawer_fade_progress`（150ms，`mod.rs:4558-4564`；抽屉 `0.86→1.0`）；减动 / `cfg!(test)` / smoke 下恒为 1.0。过渡期间才 `schedule_motion_frame()`。
- 连续流只有三种（`continuous_flow`，`mod.rs:4540-4545`）：电台前台播放或 4-7-8 呼吸灯、书页听书电平、手账呼吸球。`MotionEngine::step()`（`prism.rs:76-97`）只在 `!reduced_motion && continuous_flow` 时推进相位；指针追踪 / 宠物跳跃 / 火花已按 DESIGN §6.3 退役（`has_visible_companion()/should_track_pointer()` 恒 false，`mod.rs:4119-4127`）。
- 帧调度：`schedule_motion_frame()`（`theme_meta.rs:249-263`）用 `cx.on_next_frame`，`frame_scheduled` 防重入；另有 `step_radio_motion()`（`radio_view.rs:730`）。
- **静止态 0 FPS**：无 80ms 轮询；事件驱动唤醒环 `EventWakeup`（`mod.rs:739-792`，`NotifyingSender` 包裹后台通道）+ 单一 deadline 唤醒 `next_deadline_wakeup()/schedule_next_deadline_wakeup()`（`mod.rs:3820-3985`），空闲时零 timer。评审记录：静止态 0 FPS 本轮**未实测**（`docs/review/round4-visual-audit.md` §13）。

## 7　测试

- `ui-test` 特性：`app/tests.rs` 13709 行、**112 个 `#[gpui::test]`**；各模块还带内联单测（`shelf.rs:4346+`、`modals.rs:3428+`、`journey.rs:726+`、`features.rs:7376+`、`platform.rs:909+`）。运行：`task test:ui`（`Taskfile.yml:126-136`，`RUST_MIN_STACK=8 MiB` + `cargo test -p glow-reading --features ui-test --locked`）。
- 写一条新 UI 回归用例的模板：
  ```rust
  #[gpui::test]
  fn my_case(cx: &mut TestAppContext) {
      cx.update(gpui_kit::init);
      let dir = tempfile::tempdir().unwrap();
      let mut store = Store::open(dir.path().into()).unwrap();
      store.state.privacy_seen = true;           // 跳过首启便签
      store.install_sample().unwrap();
      let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx)); // tests.rs:3
      app.update_in(cx, |app, window, cx| {
          app.act(Action::Page(Page::Shelf), window, cx);
          // 状态断言 / app.event(BridgeEvent::…, cx) / app.sent_commands
      });
      assert!(cx.debug_bounds("sidebar-edge-trigger").is_some()); // 元素树断言
  }
  ```
  常用断言手段：`cx.debug_bounds("<debug_selector>")`（选择器来自 `debug_selector(|| …)`）、`app.rendered_button_ids`（`theme_meta.rs:1075 record_rendered_button_id`）、`app.sent_commands` / `sent_radio_commands`（桥接命令）、`test_clock_now/test_utc_now`（`app_now()/app_utc_now()`，`mod.rs:3384-3395`）、`take_rendered_journey_text()`。键盘用例用 `cx.simulate_event(KeyDownEvent {..})`（`tests.rs:11394`、`13333`）。
- 截图：`scripts/dev/capture-window.ps1`（PrintWindow + `PW_RENDERFULLCONTENT`，可截被遮挡窗口）：
  `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/dev/capture-window.ps1 -Title '微光阅读' -Out target/shots/x.png`（也支持 `-ProcessId`）；配套 `scripts/dev/resize-window.ps1`。进程内截图走 `window.render_to_image()`（`smoke.rs:13-28`），`task smoke:win` → `scripts/smoke-windows.ps1`（`--features smoke-test`，80ms 步进驱动 + 失败自动截图）。`task test:visual` 是 **web 侧** Playwright 视觉基线（`Taskfile.yml:155-161`），不覆盖原生面。

## 8　已知弱点 / 未修项

代码内 TODO 极少（只有 `reader.rs:163` 的 WebView2 子窗口限制注释）。主要来自评审：

- `docs/review/round4-visual-audit.md` §11「最影响高级感的 5 个问题」：① 命令面板行压缩（已在 `modals.rs:1556` 加 `flex_shrink_0 + min_h(36)`，需复验）；② 偏好设置标题字体与手账分叉（`heading()` vs `display_font()`）；③ 打开氛围浮层时正文变成加载骨架（现改为素纸 `reader-stage-covered`）；④ 书页页脚百分比与 web 顶部进度并存（违反 AGENTS §5.2，**未修**）；⑤ 六张空间插画引入第二套视觉语言。
- 同一文件 §13：书源徽标注释与实现冲突（`shelf.rs:1382` 说不做胶囊，实现有 `border_1 + rounded(6)`）；静止态 0 FPS、减动 / 强制颜色下的墨点形状、英文 locale、窄宽分支均**未验证**。
- `docs/review/round4-code-review.md`：P1-1 专注态「正在读」条与专注底栏重叠；P1-2 该条可访问名称硬编码双语；P1-3 睡眠定时时每秒重发 `tts_highlight`；P1-4 内嵌 13.8 MB CJK 字体软件 GL 下卡 20–25s；P1-5「读这一段」写阅读史；P1-6 宿主 TTS 控件分发 / 草稿去抖 / 旅程锁态三处改了没测；P1-7 时间河流 0 档 1.3:1。P2：quotecard 大量未接线渲染代码（`quotecard.rs`）、声景生产路径固定 44.1kHz、`WindowState.display_uuid` 只写不读、`journal_prompts` 的 `seen` 死路径、字体 `Cache-Control: max-age=3600`、`demo_passage_book_id()` 按标题匹配示范书（`shelf.rs:150-158`）、release 栈深未量。
- 代码里可见的其它弱点：`specular_line()` 已无调用点却保留（`theme_meta.rs:432-444` 自述豁免）；`ModalVoice::strike()` release 期间串音（`soundscape.rs:690`）；手账/旅程大量状态散在 `spoilers: HashSet<String>` 字符串标志位里，扩展时易漏；`ReadingApp` 单实体 400+ 字段，无子视图拆分。

## 9　新增一个原生面板 / 抽屉 / 控件的最短路径

**书页原生抽屉**（WebView 之外）：
1. `app/mod.rs` `Action` 枚举（251+）加一个打开动作；在 `actions.rs::perform()`（797+）里设 `self.drawer = "<id>"`、更新 `self.drawer_opened_at = Instant::now()`，并 `schedule_next_deadline_wakeup()` / `cx.notify()`。
2. `app/reader.rs::reader_drawer()`（970）的 `title` match 加中文/英文标题（用 `self.tr(zh, en)`），`match self.drawer.as_str()` 加一支调用新函数 `drawer_<id>(&self, cx)`；在 `top_tools_bar`（`reader.rs:334`）加一个 `self.button_with_icon(...).toggled(self.drawer == "<id>")`。
3. 新函数返回 `AnyElement`，颜色用 `t.*` + `theme_meta` 的表面/描边助手，`id()` + `debug_selector()` 必加（测试靠它）。
4. `handle_escape()` 无需改（`!self.drawer.is_empty()` 分支已覆盖）。矩形分配自动成立（兄弟节点）。

**模态弹层**：在 `ActiveModal`（`mod.rs:231`）加变体 → `open_modal()` 会自动捕获返回焦点 → 在 `mod.rs` Render 的 `match modal`（4780+）加一支 → 在 `modals.rs` 写 `xxx_modal(&self, snap, cx)`（遮罩 `modal_scrim()`、`shadow_lg()`、`on_click` 停止冒泡）。

**独立页面**：`Page` 枚举 + `render()` 的 `match self.page` + `Action::Page` 已通用；新文件 `app/<page>.rs` 挂到 `mod.rs` 顶部 `mod` 列表，写 `pub(super) fn <page>(&self, cx) -> AnyElement`；侧栏项在 `sidebar.rs:150-176` 的三轴数组里加。

**通用控件**（按钮/开关/滑块/分段）：优先复用 `theme_meta.rs` 的 `button_with_icon(_id)`(1103/1112)、`pill_button`(1122)、`render_toggle_switch`(467)、`render_switch_setting_row`(540)、`render_labeled_field`(600)、`render_segmented_control`(621)、`render_interactive_slider`(903)；新控件若需键盘/无障碍，照 `render_interactive_slider` 的 `role + aria_* + track_focus + capture_key_down + on_action(Previous/Next)` 模式。

**收尾门禁**（AGENTS §6）：改 `crates/**` 必跑 `cargo fmt --all`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test -p glow-core --all-features --locked`、`cargo test -p glow-reading --features ui-test --locked`；涉及颜色还要 `node scripts/check-contrast.mjs`、`node scripts/check-token-drift.mjs`；**不得**改 `bridge.rs` 必需字段 / 生成物。

## 10　起点建议

先读 `crates/desktop/src/app/mod.rs:4515-4820`（Render 根，三段宿主与 WebView 显隐），再读 `app/reader.rs:262-840`（书页宿主与抽屉矩形分配），其余按需查表。
