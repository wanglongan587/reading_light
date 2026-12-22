# Lane 报告 · fix-native（原生面评审修复）

分支 `pi-subagents/fix-native-b2263d3-9330-s0-t0`；基线 = 第四轮 13 条 lane 合入后的 main。

## 做了什么

### 1　P0-2 隐私：锁态下旅程页不读盘、不建输入框、不取数

- `crates/desktop/src/app/journey.rs`
  - `open_journey()`：进入页面前先判 `store.state.journal_locked`；锁态下**不读 `journey-next-year.txt`、不创建 `TextareaState`**，并把 `journey.note_saved` / `journey.note_input` 清空后只切页（抽出 `enter_journey_page()` 收尾）。
  - `save_journey_note()`：写出前复查锁，锁态直接返回（不读输入框、不落盘）。
- `crates/desktop/src/app/mod.rs`
  - `invalidate_sensitive_state_on_lock()` 追加清空 `journey.note_saved`、`journey.note_input`、`journal_prompt_line`、`journal_draft_disk`。
- `save_journal_note`（手账「保存随笔」内联闭包，`mood_journal.rs`）**已有**锁复查（`"手账已上锁，请先解锁后再保存。"`），`Action::SubmitMood` 也有 `anyhow::ensure!(!journal_locked)`；本轮复核后未再改动。
- 新增用例（`journey.rs`）：
  - `locked_journal_never_touches_the_next_year_file_on_entry`：锁态进入旅程页后断言输入框 / `note_saved` 均为 `None`、文件 mtime 与内容不变、`journey-next-year` 不渲染、渲染文本里不含任何书名 / 划线 / 封存句。
  - `locking_the_journal_drops_journey_and_journal_derived_caches`：上锁即清四项派生缓存。
  - `locked_journal_refuses_to_save_a_line_for_next_year`：锁态不落盘（文件不存在）。

### 2　P1-7 时间河流 0 档

- `journey_tier_color()` 只负责 1–3 档（实心格，按 0.04 步长加浓直到对纸面 ≥ 3:1）；新增 `journey_tier_line()` = 12% 墨色，0 档**不填色、只画 1px 结构线**（`border_1`），与实心格在形态上可区分。
- 新增 `journey_tier_hex()` / `journey_tier_line_hex()` 供对比度实算与单测共用；用例 `river_tiers_meet_the_graphical_contrast_floor` 断言 1–3 档 ≥ 3:1、0 档 < 3:1（结构线不承载数据）。
- **默认「素纸」主题（paper `#F8FCFF` / ink `#1A324C`）实算**：

  | 档 | 墨色 alpha | 实际色 | 对纸面对比度 |
  |---|---|---|---|
  | 0（结构线 1px） | 0.12 | `#DDE4EA` | 1.24:1（不承载数据，不参与图形门槛） |
  | 1 | 0.34 → 0.54（自动加浓） | `#808F9E` | **3.21:1** |
  | 2 | 0.62 | `#6E7F90` | **3.99:1** |
  | 3 | 0.92 | `#2C425A` | **10.01:1** |

  （评审记录的旧 0 档是 10% 墨色 1.3:1 的实心格；现在是 1px 结构线。）

### 3　P1-6 补测试

- `crates/desktop/src/app/features.rs`
  - 抽出纯映射 `tts_control_feature_action(action, rate) -> Action`，`handle_tts_control()` 改为「映射 + `perform_feature` + 错误上抛」。
  - 新增 `tts_control_tests`：6 个动作映射逐条断言 + `tts_control_rate_buttons_reach_the_host_rate_state`（RateUp/RateDown 真的改到 `store.state.tts.rate`）+ `tts_control_close_stops_reading_and_play_pause_surfaces_host_errors`（Close 走 `TtsStop`、未开书时 PlayPause 的宿主错误上抛到 `error`、Prev/Next 未朗读不报错）。
- `crates/desktop/src/app/mood_journal.rs`
  - 新增不依赖 `cx.spawn` 的纯状态机 `DraftScheduler { on_input(now, delay) -> generation / due(now, generation) / settle() }`；`schedule_journal_draft_autosave()` 与 `settle_journal_draft()` 改用它（`mod.rs` 里 `journal_draft_gen: Cell<u64>` 换成 `journal_draft_scheduler`，两行）。
  - 新增 `draft_scheduler_debounces_input_and_settle_cancels_pending_writes`（去抖、被顶掉的代数不再到期、settle 作废）与 `settling_the_draft_cancels_a_pending_autosave`（保存 / 清空顶掉未到期任务）。既有 read/write/clear 三条用例保留并通过。

### 4　视觉·书房

- 书源徽标去掉 `border_1 + rounded(6) + px_1p5/py_0p5`，改回注释里写的「普通文本」。
- 封面占位的书脊由「浅灰条 + 深棕条」两块改成**单条**：`cover_spine_strip()`（`left_0 + top_0 + bottom_0`，与封面等高，`rounded_l(COVER_RADIUS)` 同圆角），占位根节点补 `rounded(COVER_RADIUS)`；`cover_craft()` 的 6px 圆角改用同一个 `COVER_RADIUS` 常量。两处占位（续读卡 40×56、书列 38×52）都改了。
- 因此不再被引用的 `spine_highlight_color()` 从 `theme_meta.rs` 删除（避免 `-D warnings` 下的死代码）。

### 5　视觉·侧栏

- 选中导航项：`nav_button_with_selector()` 改为「1px 强调色左缘 + accent 8% 极浅底 + 文字强调色」，去掉整块实心强调色与块内 4px 白竖条；实心填充只留给「接着读」。
- 底部两行统一成同一种裸行样式：「静默氛围」去掉边框 / 底色 / 分隔线 / 天线按钮底色，「偏好设置」同款；选中态与导航项一致。
- 开关状态统一用 `ambient_state_dot()`：开 = 强调色实心点，关 = 1px 强调色空心环。浮层里那颗全应用唯一的绿色状态点（`success_hex()`）也换成了它。

### 6　视觉·手账

- 两张卡片等高：两列容器 `items_start()` → `items_stretch()`，右侧空态卡 `flex_1 + justify_center`。
- 手账页补 50px 页眉栏（`h(px(50.))` + 发丝下边线）：左对齐标题 + 右上「更多」。标题字号 / 字体角色不变（`TEXT_DISPLAY` + `display_font()`）。
- 锁态分支未加页眉栏（保持原样，见「未完成」）。

### 7　视觉·偏好设置

- **标题字体统一：选 `display_font()`**。`theme_meta.rs::heading()` 由 `editorial_font()` 改为 `display_font()`，与手账 / 旅程 / 书列标题一致（`display_font()` 是多数派，改 1 处即可）。
- 对比度徽标文字改 `--ink`（`active_theme.text`）。
- 每张卡下 4 颗色点里**最浅的两颗**（按相对亮度排序）改用 1px `--muted-ink` 描边，其余保持 `border_subtle()`。
- 「同步与备份」图标由 `IconName::Database`（实测渲染为空）改为 `IconName::RefreshCw`。
- 页眉补一颗「完成」（`settings-back`，`Action::Page(Page::Shelf)`）。
- 删掉右侧那句把 6 张卡名字再念一遍的说明。

### 8　视觉·氛围浮层

- 0% 的滑块拇指降到 `--muted-ink` 40%，只有非 0 才用强调色（`render_interactive_slider`，对所有滑块一致）。
- 绿点已换成强调色实心 / 空心点（见第 5 条）。
- **正文变骨架未修**，见「未完成」。

### 9　P2

- `soundscape.rs`：`ModalVoice::excitation()` 在 `releasing` 期间直接返回 0（release 期间不再用新 spec 的 taps/amp 驱动旧模态组）。
- `crates/core/src/journey.rs`：`spine_colors()` 回落分支补对比度判定（当前强调色对纸面 < 3:1 时退到纯墨色，书名再按 4.5:1 取纸色 / 墨色）。
- `platform.rs`：reader 协议 `/fonts/` 的 `Cache-Control` 由 `public, max-age=3600` 改为 `no-cache` + 内容 SHA-256 的 `ETag`。
- `shelf.rs`：`demo_passage_book_id()` 由「按标题」改为「标题 + 第一方来源标记」（作者以「微光阅读」开头，或带「微光公版馆」标签），读者自己导入的同名书不再被当成示范书。

### 10　听书三条提示双语

- `crates/desktop/src/tts.rs`：新增 `TtsHint { Slow, Stopped, Skipped }` + `tts_hint(en, hint)`；三条提示（合成稍慢 / 朗读已停止 / 有一句没能合成）按 locale 给 zh/en 两版；`TtsPlayer` 新增 `set_english()`，宿主 `ensure_tts()` 每次按当前 locale 设置。

## 越权授权

`crates/desktop/src/app/themes_view.rs`（任务 7 的 4 项）与 `crates/desktop/src/tts.rs`（任务 10）不在本 lane 的「拥有的文件」清单里，已由主会话授权做任务明确要求的**最小改动**，未顺手重构。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 干净 |
| `cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过；仅剩 `app/tests.rs:11884/11893` 的 4 条**既有** `unused variable` 警告（本轮未触碰该文件） |
| `cargo test -p glow-reading --features ui-test --locked -- journey journal shelf sidebar tts soundscape` | **88 passed / 0 failed**（含本轮新增 9 条） |
| `cargo test -p glow-core --all-features --locked journey` | 10 passed / 0 failed |
| `cargo clippy -p glow-reading --all-targets --features ui-test --locked -- -D warnings` | 本轮改动文件**零告警**；剩余 26 条 error 全部在未改动的 `crates/desktop/src/app/tests.rs`（`unused variable` ×4 + `unnecessary_mut_passed` ×22），属既有告警 |

未跑：`task test:visual`、原生窗口截图自检（`scripts/dev/capture-window.ps1` 五张图）——时间预算用尽，见「未完成」。

## 未完成

1. **氛围浮层打开时正文变骨架（评审 §10 高）未修。** 根因已定位：`crates/desktop/src/app/mod.rs:4586-4600` 里 `visible = … && self.active_modal.is_none() && …`，任何模态打开时都会 `view.hide()` 隐藏 EPUB WebView（原生子窗口），于是 `reader_stage_backdrop()` 的加载骨架露出来。直接改成「模态时不隐藏」有风险：WebView2 是父窗口上的原生子窗口，会盖住 GPUI 画的浮层（很可能正是当初隐藏它的原因）。可选方案：① 只对氛围浮层不隐藏，并把浮层限制在正文列之外；② 打开浮层前给正文列截一张静态图垫底；③ 走 z-order / 分层窗口。需要主会话裁决后再动。
2. `WindowState.display_uuid`（P2-5）未处理：既没有做「首选显示器匹配」，也没有删字段——需要显示器枚举 API，盲改风险高。
3. `journal_prompts` 的 `seen` 死参数（P2-6）未处理。
4. 手账锁态页未加 50px 页眉栏（只改了未锁态）。
5. 偏好设置「AAA 标准 ≥ 7.0:1」文案未缩短（评审建议「AAA ≥ 7.0:1」），不在任务条目内。
6. 原生界面截图自检未做，视觉改动（书房徽标 / 书脊、侧栏、手账、偏好设置、氛围浮层）**没有真实渲染证据**，只有编译与单测。

## 需要别人配合

- docs lane：DESIGN §3.6「河流 0 档墨色（v2.5 裁决，如实登记）」需要按本轮实现更新为「0 档不填色、只画 1px 的 12% 墨色结构线；1–3 档对纸面 ≥ 3:1（实算 3.21 / 3.99 / 10.01）」。
- 主会话：上面「未完成 1」的方案裁决；「未完成 6」的截图复核（`target/fix-sandbox` 数据目录）。
- 集成阶段：`web/dist` 本轮未改、未提交。

---

# 第二轮收尾（主会话追加任务）

## A　命令面板 5 项（round4-visual-audit §7）

全部在 `crates/desktop/src/app/modals.rs`（原生面板），占位符在 `crates/desktop/src/app/mod.rs`。

| # | 评审问题 | 改法 |
|---|---|---|
| ① | 超过约 6 项时行距 79 → 49px、选中高亮（43px）盖不住自己的描述行 | 每行加 `flex_shrink_0()`：超出 `max_h(360)` 时列表纵向滚动，行高锁定为内容高度；高亮框就是整行，因此与标题 + 描述等高。新增用例 `palette_rows_keep_their_height_and_scroll_instead_of_compressing`（实测 `row_h=62.5` 逻辑 px = 78 物理 px，列表高 360） |
| ② | 第 2 项「仪式 · 打开当前书籍的完读仪式」缺图标 | 根因：`IconName::Bookmark` **不在图标资产里**（`gpui-kit-assets` 默认 106 枚 + 本项目 `ExtraIcons` 都没有 `bookmark.svg`），渲染为空。改用资产里有的 `IconName::ScrollText`。同一条目列表里「同步 · 切换未核验来源的在线书」用的 `IconName::Database` 同样渲染为空，改成 `IconName::RefreshCw`（与偏好设置同名标签一致） |
| ③ | 输入框占位符被截断成省略号 | 改为「输入指令，或搜索主题 / 声景 / 导出」/「Type a command, or search themes / soundscapes / export」（`mod.rs` 两处） |
| ④ | Windows 上出现「⌘」 | 面板左上角的 `IconName::Command` 换成键帽文本：Windows 显示 `Ctrl`，macOS 保留 `⌘` |
| ⑤ | 遮罩约 50% 偏重；关闭按钮「× 关闭」重复 | 面板专用遮罩 `Hsla { a: 0.30, ..modal_scrim() }`（其它模态不变）；关闭按钮只留 `×`，可访问名称走 `accessibility_label("关闭" / "Close")` |

## B　原生视觉截图复核（`target/fix-native-shots/`）

环境：`E:/reading_light/target/debug/glow-reading.exe`（本 worktree 源码构建），数据目录 `<worktree>/target/fix-sandbox`（复制自 `E:/reading_light/target/accept-r4/data`），窗口 1618×1072 物理 px（原点 471,155），`scripts/dev/capture-window.ps1`（PrintWindow + PW_RENDERFULLCONTENT）。逐张用 `read` 看过，关键处做了像素测量。

| 截图 | 改前问题（评审） | 改后观察（实测） |
|---|---|---|
| `01-shelf.png` | 书源徽标是带边框圆角胶囊；封面占位书脊由「不等高、无圆角浅灰条 + 深棕条」两块拼成 | 徽标是普通文本（无边框 / 圆角 / 内边距）。封面占位只有**一条**书脊：x 125–130 色 `(102,75,53)`，纵向 441–505 与封面本体（441–505）**等高**，左上 / 左下角有圆角抗锯齿（`rounded_l(6)`）。封面左侧 x 120–124 的 `(138,94,59)` 是既有的「书脊色标进度条」，不属于占位书脊 |
| `02-sidebar.png` | 选中项是整块实心强调色 + 块内 4px 白竖条；底部两项不同调；状态点语义不清 | 选中行底色 `(246,240,231)` = accent 8% 叠纸面，x=20 处 1px 强调色 `(138,94,59)` 左缘，文字强调色，无白竖条、无实心填充。底部「静默氛围」「偏好设置」同一种裸行样式；状态点是 1px 强调色空心环（关） |
| `03-journal.png` | 左卡 y 135–426、右卡 y 135–352（差 74px）；手账页没有页眉栏 | 两张卡片纵向都是 y 148–449（**等高**），右卡内容居中。页眉栏 50px：左对齐标题 + 右上「更多」+ 发丝下边线 |
| `04-prefs.png` | 标题衬线与手账不一致；徽标文字 4.01:1 不过 AA；「同步与备份」无图标；最浅两颗色点 1.01–1.19:1 不可见；无返回；右侧重复 6 张卡名 | 标题与手账同为无衬线 `display_font()`；徽标文字改 `--ink`；「同步与备份」有图标；页眉有「完成」；重复说明已删。色点：最浅两颗加了 1px `--muted-ink` 描边，描边像素 `(130,128,124)` / `(136,131,126)`，对卡底约 3.8:1（改前无描边时填充对卡底 1.01–1.19:1） |
| `05-ambient.png` | 0% 轨道也画实心棕色拇指；「开」状态是全应用唯一的绿点 | 0% 拇指 `(153,147,139)`（`--muted-ink` 40%），80% 拇指 `(138,94,59)` 强调色；活跃行状态点是强调色实心点、静默行是空心环，全图无绿色 |
| `06-palette.png` / `07-palette-with-book.png` | 9 项时行距 49px、高亮 43px 盖不住描述；第 2 项无图标；占位符截断；⌘；遮罩 50%；「× 关闭」 | 行距 79 物理 px（与 3 项时一致），选中高亮 y 186–260 完整盖住标题（200–216）与描述（229–243）；列表滚动（第 6 行在列表下缘被裁）；「仪式」项有图标；占位符完整；`Ctrl` 键帽；遮罩实测纸面 `(255,252,246)` → `(204,201,196)`（约 30%）；关闭按钮只有 `×` |

**没有发现改坏的地方**（无错位 / 截断 / 对比度不足）。

## C　验证

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 干净 |
| `cargo clippy -p glow-reading --all-targets --features ui-test --locked -- -D warnings` | 本轮改动文件**零告警**；26 条 error 全部在未改动的 `crates/desktop/src/app/tests.rs`（既有） |
| `cargo test -p glow-reading --features ui-test --locked -- modal palette shelf sidebar journal theme` | **81 passed / 0 failed**（含新增 `palette_rows_keep_their_height_and_scroll_instead_of_compressing`） |
| `cargo build -p glow-reading --locked` + 6 张原生截图 | 逐张 `read` 看过，见上表 |

## D　这一轮新发现（未修，需主会话裁决）

1. **图标资产缺两枚**：`IconName::Bookmark`（`reader.rs` 的书签相关位置仍在用）与 `IconName::Database` 都不在 `gpui-kit-assets` 默认集和本项目 `ExtraIcons` 里，**全应用渲染为空**。本轮只在命令面板里换成有资产的图标；根治办法是在 `crates/desktop/src/platform.rs` 的 `icon_assets!(ExtraIcons, [...])` 里补上 `Bookmark` / `Database`（一行），但那会让书页书签等处新出现图标，属于新范围，未动。
2. **书页（WebView 获得焦点时）按 `Ctrl+K` 不生效**：与评审 §7「电台页按 Ctrl+K 无反应」同类，焦点在 WebView 内时原生快捷键收不到。未修（跨 web / reader lane）。
3. 书房书源徽标仍与同一行的 `#真机复验书源` 标签重复（评审建议顺手去掉重复，本轮任务只要求去胶囊）。
4. 上一轮登记的「氛围浮层打开时正文变加载骨架」仍未修（根因与方案见上一轮「未完成 1」）。
