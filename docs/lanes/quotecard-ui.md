# lane/quotecard-ui · 书摘卡 UI 接线 + 命令面板键帽 / 导航（第六轮）

> 纪律：每完成一项立刻提交（本 lane 共 5 个提交）。拥有的文件：`crates/desktop/src/quotecard.rs`、
> `app/modals.rs`、`app/reader.rs`、`app/actions.rs`、`app/mod.rs`、`app/tests.rs`（**无越权改动**）。

## 做了什么

### ① 命令面板键帽统一（R27 #1）· 提交 `9e140f6`

- `crates/desktop/src/app/modals.rs:24-92`：新增 `keycap_label` / `keycap_chips` / `binding_keycaps`。
  键帽直接读**注册进 keymap 的 `bindings()`**，按动作取 `KeyBinding::keystrokes()`，逐键渲染成 chip；
  修饰键与键都走 GPUI 的 `Keystroke::display(os)`（`os = cx.platform_info().os`），
  键本身取 `KeybindingKeystroke::key()`（Windows 显示键）。Windows 得 `Ctrl`、macOS 得 `⌘`。
- `modals.rs:95-145`：`keycap_chip` / `keycaps_row`（chip = 纸面底 + 1px `border_subtle` + muted + 圆角 6px，
  组合键之间用 4px 间距、不写「+」）。
- 替换手写键帽：面板输入行（`modals.rs:1898` 附近，原 `if cfg!(target_os="macos") { "⌘" } else { "Ctrl" }`）；
  速查表 `shortcuts_modal`（`modals.rs:2725` 起，原 `format!("{mod_key} + K")` / `"PageUp / ←"`），
  行数据改 `ShortcutRow { keys, path, desc }`，面板路径保留为键帽后的 muted 文字。
- ui-test `keycaps_render_from_the_registered_bindings_per_os`：Windows `["Ctrl","K"]` / macOS `["⌘","K"]`，
  任何 chip 不含 `+`、不以 `-` 结尾，`F1` 单独成组。

### ② 面板键盘导航补齐（R27 #4）· 提交 `9e140f6`

- `modals.rs:210-256` `intercept_palette_navigation_key`：`Home` / `End` 首末项、`PageUp` / `PageDown` 跳 5 项
  （`PALETTE_PAGE_STEP`，到底 / 到顶不越界）、带 ctrl/alt/shift/platform 不拦、IME 未完成不抢键。
  **必须走应用级 `cx.intercept_keystrokes`**（注册在 `app/mod.rs:2281`）：实测 keymap 派发先于元素级
  `capture_key_down`，搜索框 `Input` 上下文绑定了这四个键（`gpui-base` `input/base/state.rs:216-250`），
  根绑定又把 PageUp / PageDown 当翻页；拦截器在 keymap 派发之前运行并 `stop_propagation`。
  `↑` / `↓` 仍走原 `capture_key_down`（实测可达）。
- `modals.rs:1860` 附近：行加 `on_mouse_move` → 指针**移动**才改选中，点击才执行（原 `on_click` 不变）。
- `modals.rs:120-165` `scroll_palette_selection_into_view`：用 `ScrollHandle::bounds_for_item / bounds / offset /
  set_offset` 自行计算，选中项上下各留 8px；列表尾部加 8px 占位（否则末项滚到底贴边）。
- 页脚提示补 `Home / End 首末 · PgUp / PgDn 跳 5 项`。
- ui-test `palette_home_end_page_keys_and_pointer_move_selection`：四个新键、面板打开期间 PageDown
  不翻页不关面板、末项底边与选中项顶边各留 8px、指针移动改选中但不执行。

### ③ 书摘卡 UI 接线（DESIGN §4.4「UI 未接线」）· 提交 `1027744` + `035715f`

- 入口：**沿用既有入口**，未新增任何常驻控件——划线抽屉每条划线的「书摘卡」按钮
  （`app/reader.rs:1683`）、页边回响里的「书摘卡」（`app/reader.rs:2183`）、手账时间线条目
  （`app/mood_journal.rs:3683`，非本 lane 文件，未改）。三处都开同一个模态。
- `app/mod.rs:1160-1173` 新增状态：`quote_card_export` / `quote_card_long_draft` / `quote_card_preview` /
  `quote_card_preview_error` / `quote_card_preview_note`；`mod.rs:332` 新增 `Action::QuoteCardExport`；
  `close_modal`（`mod.rs:3409`）关闭时清空。
- `app/modals.rs:617-930` 模态改造：
  - **版式单选组**（`QuoteCardExport::ALL`：信笺 / 纸签 / 明信片 / 夜色 / 宽幅 / 长图）：圆点 + 文字，
    选中态有形状提示（实心点）+ 边框 + 底色，不只靠颜色；点击选择；键盘 ←/→ ↑/↓ 切换
    （`intercept_quote_card_keys`，`modals.rs:176-207`，同样走应用级拦截器——模态内无可聚焦控件，
    根绑定会把 ←/→ 当翻页）；长图不可用时置灰并给一行原因。
  - **预览 = 与导出同一条渲染路径的真实 PNG**（`render_template_pages` 首页 / `render_long_png` →
    `decode_png_to_render_image` → `img(...).object_fit(Contain)`），只在选中 / 配色变化时重渲一次，不逐帧。
    原手绘示意预览删除（避免预览与导出不一致）。摘录较长时预览下给一行「导出时自动续页，不截断」。
  - **导出是唯一主操作**（按钮文案改「导出 PNG」），复制文字摘录仍是次级 outline。
  - 说明文案去掉写死的 960×960 / 960×1240 尺寸。
- `app/actions.rs:2170-2250` / `3097-3230`：
  - `OpenQuoteCard`：重置选中形态；**锁态下不读草稿**——`from_journal` 时不取任何划线（长图草稿为 `None`），
    其余情况才用 `long_image_draft_for_active_book()`（当前书 3–8 条划线硬约束，不静默截断）。
  - `SaveQuoteCardPng` → `commit_save_quote_card_export`：模板走 `save_template_pages`（续页不截断），
    长图走 `save_long_png`；手账来源在写出前复查 `journal_locked` 与 `journal_lock_epoch`（与旧口径一致）。
  - `QuoteCardStyle` 变化也重渲预览。
- 删除已无调用方的 `commit_save_quote_card_png`；`render_png` / `render_png_with_font_system` / `save_png`
  在 UI 改走续页导出后只剩测试在用，按仓库惯例标 `#[allow(dead_code)]` + 理由。

### ④ 第 5 套宽幅 16:9（R07 #3）· 提交 `28d344b`

- `crates/desktop/src/quotecard.rs`：`QuoteCardTemplate::Wide`（`ALL` 5 项、标签「宽幅 / Wide」）、
  `WIDE_WIDTH/HEIGHT = 1920/1080`、`render_wide_traced`（R07 S3 ⑤ 数值：卡片 `(96,96,1728,888)` 圆角 30；
  左栏 168/1040 摘录 + 批注；右栏 1296/456 出处 y=236 + 品牌 y=868；竖分隔线 x=1248、2px、y 168→912，
  用对比度安全的 `decor` 色以满足必要图形 ≥3:1）；`QuoteCardExport::ALL` 补到 6 项。
- 回归同步：尺寸 + 安全区 + 禁则断言、真实像素对比度取样点（分隔线 vs 卡内纸面）、样张导出。

### ⑤ 样张与对比度（真的看了图）· 提交 `28d344b`

`cargo test -p glow-reading --features ui-test --locked -- quotecard::tests::dump_quotecard_shots --ignored`
→ `target/quotecard-shots/{classic,paper-slip,postcard,nightfall,wide,long-4}.png`，**6 张全部用 read 看过**：

| 样张 | 看到的内容 | 结论 |
|---|---|---|
| `classic.png` | 960 宽信笺：页眉胶囊「晴空旧书房 · 书摘」、几何引号、正文 3 行、批注框、出处、印章 + 品牌 + 标语 | 正常，无编号 / 百分比 |
| `paper-slip.png` | 1080×1920：书签带从画布顶到打孔、孔内透出带色、内框细线、正文 4 行、底部出处 + 品牌 | 正常；打孔与书签带不打架 |
| `postcard.png` | 1350×1080：左留言区 + 分栏线，右栏邮票位（双层描边、无面值无图案）、邮戳双圈 + 4 条波浪线、4 条空地址线 | 正常；邮戳无日期 / 编号 |
| `nightfall.png` | 1080×1350 暗色：三层暖光描边 + 上下光带、页眉「雨夜灯笼巷 · 书摘」、批注框深底浅字 | 正常；暖光边不发光过度，文字可读 |
| `wide.png`（新增） | 1920×1080：左栏引号 + 正文 3 行 + 批注框，右栏出处（顶）与印章品牌（底），竖分隔线清晰 | 正常；右栏留白偏多（按 R07 S3 数值实现，无额外装饰） |
| `long-4.png` | 1080 宽长图：书名 + 作者页眉、4 张划线卡（左侧 accent 竖线）、页脚印章 + 「微光阅读」 | 正常；无条数 / 序号 / 进度 |

真实像素对比度（`template_text_and_decoration_meet_contrast_on_real_pixels`，5 套版式 × 3 套空间，**含宽幅**）
与 `long_image_header_body_and_decoration_meet_contrast_on_real_pixels` 全部通过；零绩效
（`rendered_text_carries_no_performance_markers`）、续页不截断（`long_excerpt_becomes_continuation_pages_without_ellipsis`）、
墨色文字标签（`ink_label_is_written_as_text_next_to_the_ink_dot`）在加入宽幅后仍全绿。

### 顺手清理（禁用词 / 文案）· 提交 `88363d5`

- `app/modals.rs`：主题描述「护眼治愈绿 / 温润护眼 / 护眼暗夜空间 / eye relief / eye comfort」、
  命令标题「切换护眼暖光滤镜」、「自动调节暖光护眼」、「WCAG AAA 护眼级 / Comfort」→ 改为「夜间暖光 / 暖光 /
  WCAG AAA 对比度」等不承诺疗效的说法（中英同步）。
- `app/reader.rs`：「护眼暖光」「护眼暖光滤镜 / Warm Eye-Care Filter」→ 「夜间暖光 / 夜间暖光滤镜 / Warm Light Filter」；
  空态文案删「即可」。
- `app/actions.rs`：暖光滤镜开 / 关提示同步。
- `app/tests.rs`：对应断言文案同步（断言本身未放宽、未删）。
- 本 lane 文件内已无「护眼 / eye comfort / eye-care / 即可」（`quotecard.rs:14` 注释里的「即可」是代码注释，非用户文案，保留）。

## 验证证据

```bash
cargo fmt --all                                    # 无残留 diff
RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets
# → Finished；仅 4 条既有 warning（tests.rs:11957/11966 未用变量，非本 lane 引入）
RUST_MIN_STACK=8388608 cargo clippy -p glow-reading --all-targets --locked -- -D warnings
# → Finished（默认门禁口径，通过；曾因 Action::QuoteCardExport 永不构造 + 死代码报 5 条，已修）
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- quotecard modal palette reader
# → 53 passed / 0 failed / 1 ignored（dump_quotecard_shots）
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- palette
# → 10 passed / 0 failed（含 2 条本 lane 新增 ui-test）
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- quote
# → 32 passed / 0 failed / 1 ignored
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- online_letter_offers_a_single_primary_action breathing_focus_timer
# → 2 passed / 0 failed（文案清理后焦点 / 暖光开关断言仍绿）
```

调试留痕（真实输出）：`capture_key_down` 里打点后 `down` 能到达、`end` 无输出 → 定位 keymap 派发先于元素级监听
且 `Input` 上下文吃掉 `home/end/pageup/pagedown` → 改应用级拦截器后通过。
未跑：`cargo test -p glow-core`（本 lane 未改 core）、`task test:visual`（纪律禁止）、web 侧门禁（未改 `web/**`）。

## 需要修订 DESIGN.md 的条目

1. **§1.2 命令与返回**：登记「命令面板打开期间 Home / End / PageUp / PageDown 归面板（首末项 / 跳 5 项），
   面板吃掉这四个键，根部翻页绑定不生效；指针移动才改选中、点击才执行；选中项滚入视口上下各留 8px」。
2. **§1.2 键帽**：登记「键帽一律由 `bindings()` 的实际绑定经 GPUI `Keystroke::display(os)` 渲染，逐键一个 chip，
   组合键之间不写「+」；Windows 显示 `Ctrl`、macOS 显示 `⌘`」。
3. **§4.4 书摘卡**：把「UI 未接线」改为已接线，并登记
   - 版式单选组（信笺 / 纸签 / 明信片 / 夜色 / 宽幅 / 长图），键盘 ←/→ ↑/↓ 可操作，导出是唯一主操作；
   - 预览与导出同一条渲染路径；摘录较长时导出续页、不截断；
   - 长图只在划线抽屉（同一本书 3–8 条划线）可用，手账来源与锁态下不读草稿；
   - 导出前复查 `journal_locked` + `journal_lock_epoch`。
4. **§4.4 画幅表**：新增第 5 套「宽幅 16:9（1920×1080）」及其几何（卡片 (96,96,1728,888)、左栏 168/1040、
   右栏 1296/456、分隔线 x=1248）。
5. **§1.2 面板行高**：现状 ui-test 断言 `row_h >= 52`，规格里没有这个数字（沿用 R27 G-8 的建议）。

## 需要别人配合

1. **收尾 lane**：把上面 5 条写进 DESIGN.md（§1.2 / §4.4），并把 §4.4「书摘卡真实状态」一节从「未接线」更新。
2. **手账 lane（`app/mood_journal.rs`）**：手账时间线条目的书摘卡入口已存在，本 lane 未改；若希望手账来源
   也能出长图，需要在 `mood_journal.rs` 侧提供「同一本书 3–8 条划线」的上下文（目前长图在手账来源下置灰）。
3. **集成阶段**：`web/dist` 未重建（本 lane 未改 `web/**`）；`target/` 为共享联接，样张在
   `target/quotecard-shots/`（未提交，属生成物）。

## 未完成与风险

- **`Esc` 退子页未做**（需裁决）：面板没有子页概念（`active_modal` 是单值，`run_palette_command` 先关面板再跳转），
  新造子页属新增产品行为；本轮未实现，页脚文案也未提及。
- **书摘卡接线没有专属 ui-test**：模态改造后只复用了既有 quote 测试（`stage07_p1_15_quote_card_inherits_active_space_preview_matches_png_and_lock_hides`
  等）与「导出 PNG」按钮存在性断言；单选组键盘切换、预览随版式变化、长图可用性、导出锁口径**没有新增断言**。
  这是本 lane 最大的验证缺口，建议下一轮补 1–2 条 ui-test（开模态 → ←/→ 切版式 → 断言 `quote_card_export` 与预览非空）。
- 面板打开期间 `left` / `right` / `ctrl-f` / `ctrl-o` / `alt-m` 仍可能被根绑定接走（R27 G-2 未收口；本轮只吃了
  PageUp / PageDown 与书摘卡模态的 ←/→）。
- 非 macOS 键帽沿用 GPUI 键名拼写（`Pageup` / `Left` / `Escape`），只把首字母大写。
- 预览是真实 PNG，渲染成本约百毫秒级；选中切换时同步渲染（本轮未做异步 / 缓存），在慢机器上可能有一次卡顿。
- 宽幅右栏留白偏多（按 R07 S3 数值实现，未加额外装饰）；若观感需调整属规格裁决。
- `clippy --features ui-test` 下 tests.rs 有 24 条 `unnecessary_mut_passed` + 4 条未用变量 warning（**既有**，
  非本 lane 引入；默认门禁不含 `ui-test` feature 故不阻塞）。

## 规格增量登记

- 键帽 chip：纸面底 + 1px `border_subtle` + muted 字 + 圆角 6px，组合键用 4px 间距表达（与 R27 S3 建议一致）。
- 面板列表尾部 8px 占位：用于让末项也能留 8px 滚入视口（等价于 cmdk 的 `scroll-padding-block: 8px`）。
- 宽幅竖分隔线用对比度安全的 `decor` 色（≥3:1），不用低透明度 `border`（R07 S3 只写了 2px，未指定颜色）。
- 书摘卡模态的版式单选组：圆点 + 文字，选中态 = 实心圆点 + accent 边框 + 10% 底（形状 + 颜色双提示）。
- 预览与导出同源：预览走 `render_template_pages` 首页，导出走同一函数的全部分页。

---

## 收尾（合并后，2026-12-23 · 详见 `docs/lanes/round6-closeout.md` §3）

- **「Esc 退子页」裁决：不新造子页。** DESIGN §1.2 只规定「`Esc` 每次只退一层」；命令面板是顶层单层弹层（`active_modal` 单值，`run_palette_command` 先关面板再跳转），没有可退的面板子页，R27 G-12 的子页 / 面包屑只是研究建议、DESIGN 未采纳为条文。页脚维持「Esc 或点击空白处关闭」。
- **专属 ui-test 已补**（`crates/desktop/src/app/modals.rs` 的 tests 模块）：
  - `palette_escape_backs_out_one_layer_without_touching_lower_layers`：面板带输入打开、下层侧栏 + 专注同时在场，第一次 Esc 只关面板、第二次才收侧栏、第三次才退专注。
  - `quote_card_wiring_switches_layouts_by_keyboard_and_gates_long_image_and_lock`：开模态 → 默认信笺真实预览非空 → ←/→ 逐档切 5 套模板（每次重渲预览、不翻页、不关模态）→ 1 条划线时长图不可用且被跳过 → 3 条划线后重开长图可选且预览非空 → `commit_save_quote_card_export` 锁态 / `journal_lock_epoch` 不符拒绝且不写文件、正常写出真实 PNG。
- **验证**：`RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked` 269 passed / 0 failed / 1 ignored（含上述 2 条）。
