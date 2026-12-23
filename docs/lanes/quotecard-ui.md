# lane/quotecard-ui · 书摘卡 UI 接线 + 命令面板键帽 / 导航（第六轮）

> 纪律：每完成一项立刻提交 + 更新本文件。拥有的文件：`crates/desktop/src/quotecard.rs`、`app/modals.rs`、
> `app/reader.rs`、`app/actions.rs`、`app/mod.rs`、`app/tests.rs`。

## 做了什么

### ① 命令面板键帽统一（R27 #1，已提交）

- 新增 `binding_keycaps<A: gpui_kit::Action>(action, cx)`（`crates/desktop/src/app/modals.rs:84`）：
  直接读**注册进 keymap 的 `bindings()`**，按动作取 `KeyBinding::keystrokes()`，
  每个 `KeybindingKeystroke` 逐键渲染成 chip（`keycap_chips`，`modals.rs:41`）。
  修饰键与键都走 GPUI 的 `Keystroke::display(os)`（`os` 取 `cx.platform_info().os`）：
  macOS 得 `⌃ ⌥ ⌘ ⇧ ↑ ↓ ← →`，Windows / Linux 得 `Ctrl` `Alt` `Shift`（去掉 GPUI 的 `ctrl-` 连字符并大写首字母）；
  键本身取 `KeybindingKeystroke::key()`（Windows 显示键）。
- 替换两处手写键帽：
  - 面板输入行（`modals.rs:1898` 附近）：原来 `if cfg!(target_os="macos") { "⌘" } else { "Ctrl" }` → `self.keycaps_row(binding_keycaps(&Palette, cx), None)`。
  - 速查表（`shortcuts_modal`，`modals.rs:2725` 起）：原来 `format!("{mod_key} + K")` / `"PageUp / ←"` 等整串 → 逐键 chip，
    行数据改成 `ShortcutRow { keys, path, desc }`；面板路径（`Ctrl K → 声景`）保留为键帽后的 muted 文字。
- 新增 ui-test `keycaps_render_from_the_registered_bindings_per_os`（`modals.rs` 测试段）：
  断言面板键帽在 Windows 是 `["Ctrl","K"]`、macOS 是 `["⌘","K"]`，且任何 chip 不含 `+`、不以 `-` 结尾；`F1` 单独成组。

### ② 面板键盘导航补齐（R27 #4，已提交）

- `Home` / `End` / `PageUp` / `PageDown`（`intercept_palette_navigation_key`，`modals.rs:96`）：
  **必须走应用级 `cx.intercept_keystrokes`**（在 `ReadingApp::new` 注册，`app/mod.rs:2281`）——
  实测 keymap 派发先于元素级 `capture_key_down`，而搜索框的 `Input` 上下文绑定了这四个键
  （`gpui-base` `input/base/state.rs:216-250`），根绑定又把 PageUp / PageDown 当翻页；
  拦截器在 keymap 派发之前运行并 `stop_propagation`。`↑` / `↓` 仍走原有 `capture_key_down`（实测可达）。
  `PageUp` / `PageDown` 跳 5 项（`PALETTE_PAGE_STEP`），到底 / 到顶不越界；带 ctrl / alt / shift / platform 时不拦；
  IME 未完成（`Keystroke::is_ime_in_progress()`）不抢键。
- 指针**移动**才改选中（`on_mouse_move`，`modals.rs:1860` 附近），点击才执行（原 `on_click` 不变）。
- 选中项滚入视口留 8px：`scroll_palette_selection_into_view`（`modals.rs:120`）用
  `ScrollHandle::bounds_for_item` / `bounds` / `offset` / `set_offset` 自行计算，上下各留 8px；
  列表尾部加 8px 占位（否则末项滚到底时贴边）。
- 页脚提示补上新键（`modals.rs` 面板页脚）。
- 新增 ui-test `palette_home_end_page_keys_and_pointer_move_selection`：Home / End / PageUp / PageDown、
  面板打开期间 PageDown 不翻页不关面板、末项底边与选中项顶边各留 8px、指针移动改选中但不执行。

## 验证证据

```bash
cargo fmt --all
RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets
# → Finished（仅 4 条既有 warning：tests.rs:11957/11966 未用变量，非本 lane）
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- palette
# → 10 passed / 0 failed
#   ok app::modals::tests::keycaps_render_from_the_registered_bindings_per_os
#   ok app::modals::tests::palette_home_end_page_keys_and_pointer_move_selection
#   ok app::modals::tests::palette_rows_keep_their_height_and_scroll_instead_of_compressing
#   ok app::tests::phase3_palette_scroll_bookmark_delete_and_skeleton_work
#   ok app::tests::phase4_bilingual_en_us_palette_radio_modals_and_placeholders_work（上一轮登记的既有失败本次通过）
```

调试过程留痕（真实输出）：先在 `capture_key_down` 里打点，`down` 能到达、`end` 完全没有输出 →
定位到 keymap 派发先于元素级监听且 `Input` 上下文吃掉了 `home/end/pageup/pagedown`，改用应用级拦截器后通过。

## 需要修订 DESIGN.md 的条目

- §1.2「命令与返回」：建议登记「命令面板打开期间 Home / End / PageUp / PageDown 归面板（首末项 / 跳 5 项），
  面板吃掉这四个键，根部的翻页绑定不生效；指针移动才改选中，点击才执行；选中项滚入视口上下各留 8px」。
- §1.2 键帽：建议登记「键帽一律由 `bindings()` 的实际绑定经 GPUI `Keystroke::display(os)` 渲染，
  逐键一个 chip，组合键之间不写「+」；Windows 显示 `Ctrl`、macOS 显示 `⌘`」。
- §1.2 面板行高：现状 ui-test 断言 `row_h >= 52`，规格里没有这个数字（沿用 R27 G-8 的建议，写进 §1.2）。

## 需要别人配合

- （暂无）

## 未完成与风险

- **`Esc` 退子页未做**：面板当前没有子页概念（`active_modal` 是单值，`run_palette_command` 先关面板再跳转），
  新造子页属于新增产品行为，需裁决后再做；本轮未实现，页脚文案也未提及。
- 面板打开期间 `left` / `right` / `ctrl-f` / `ctrl-o` / `alt-m` 仍可能被根绑定接走（R27 G-2 未收口，本轮只吃了 PageUp / PageDown）。
- 键帽里非 macOS 平台的键名沿用 GPUI 拼写（`Pageup` / `Left` / `Escape`），只把首字母大写，未做 `PageUp` 这类美化。
- 面板页脚文案变长，窄窗下可能折行（未在真实窗口复核）。

## 规格增量登记

- 键帽 chip 样式：纸面底 + 1px `border_subtle` + muted 字 + 圆角 6px（DESIGN §2.2 圆角 6–8px 内），
  组合键之间用 4px 间距表达、不写「+」；与 R27 S3 的建议值一致。
