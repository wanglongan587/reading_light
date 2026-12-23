# Lane · native-finish（第六轮 · 原生面收尾）

拥有的文件：`crates/desktop/src/app/{mood_journal.rs,shelf.rs,sidebar.rs,theme_meta.rs,themes_view.rs}`、`crates/core/src/{db.rs,journey.rs}`。
**没有**改 `crates/core/src/bridge.rs`、`web/src/**`、`design/tokens/**`、任何着色器、`DESIGN.md`、`AGENTS.md`、`crates/core/src/store.rs`。

## 做了什么

### ① 手账自绘占位符层补 aria-hidden 口径 + ui-test 断言（已完成）

- `crates/desktop/src/app/mood_journal.rs:2624` 起：自绘占位符层加 `.id("journal-writer-placeholder")` 与末尾 `.test_support()`（`test-support` 关闭时原样返回，不改语义），并把注释改写为**可核对的读屏口径**。
- **事实核对（不是推断）**：GPUI（`gpui-pre 0.3.11`）**没有 `aria_hidden` setter**。`src/elements/div.rs` 的 `AriaProperties` 只有 label / description / keyshortcuts / selected / expanded / toggled / numeric / value / placeholder / orientation / level / position / size / row / column；`src/element.rs:113` 的 `Element::a11y_role()` 默认返回 `None`，`src/element.rs:430` 只在 `a11y_role()` 为 `Some` 时才 `push` 节点。因此「等价于 `aria-hidden="true"`」的实现口径是：**不给 role、不给任何 `aria_*` 属性、文本用无 id 的 `SharedString`（不是自带 id 的 `text!` 宏）** —— 满足这三条的节点不会进入 AccessKit 树。
- 新增 ui-test `writer_placeholder_layer_stays_out_of_the_accessibility_tree`（`mood_journal.rs:4973`）：用 `gpui_kit::test::TestWindowExt::try_find` 取该层的无障碍快照，断言 `role()` / `label()` / `value()` / `description()` 全为空、且 `bounds().size.width > 0`（仍然真实绘制）。

### ② 月度静读日历过滤未翻开的示范书（已完成）

- `crates/core/src/journey.rs:145` 新增 `demo_book_is_unopened_with(book, has_highlights)`；`demo_book_is_unopened(book)` 改为它的薄封装（`has_highlights = !book.highlights.is_empty()`），行为不变。数据库侧的 `books.book_json` 不带划线（划线在 `highlights` 表），所以需要把「有没有划线」作为参数传进去。
- `crates/core/src/db.rs:585` 新增私有 `unopened_demo_book_ids()`：读 `books.book_json` + `SELECT book_id, COUNT(*) FROM highlights GROUP BY book_id`，按 `journey::demo_book_is_unopened_with` 得出本库未翻开示范书 id；`book_json` 解析失败的书**按已翻开处理**（不误删真实记录）。
- `crates/core/src/db.rs:619` `monthly_reading_summary()` 改为逐行取 `date, book_id, minutes` 后在 Rust 侧按日累加（`saturating_add`），跳过 `book_id` 命中未翻开示范书的会话；`book_id` 为 `NULL` 或指向已删书的孤儿会话照常计入。`Store::monthly_reading_summary` 签名不变，桌面侧无需改动。
- 新增 4 条单测（`db.rs` tests）：未翻开示范书不进日历 / 翻开后照常计入 / 只划过线也算翻开 / 无归属书与孤儿会话不被误删。

### ③ 首启可交互项 7 vs 6 的裁决与修正（已完成）

**裁决：文字链接按「独立操作」计 1 项；首启不渲染它。**

- **理由**：DESIGN §1.2 的口径是「逐个计**独立操作**、输入、内容集合及进度」，不是「数按钮」。「载入公版示例」有独立动作、可点击、`role(Role::Button)`、有 `aria_label`，就是一个独立操作；把它排除在预算外等于把预算口径偷偷改成「数 `rendered_button_ids`」，预算就失去意义。另一条路（移出首启）代价最小：首启 6 项已满，点掉便签后的空库首屏才多出这一项，仍是 6。
- `crates/desktop/src/app/shelf.rs:1288`：`load_samples_link` 改为 `(!first_run).then(|| …)`，挂载点改为 `.when_some(...)`（`shelf.rs:1391`）；首启不再渲染该链接。
- 预算核对：首启 = 菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书 + 便签 = **6**；空库（非首启）= 菜单 + 示范卡 + 读这一段 + 导入书籍 + 浏览微光公版馆 + 文字链接 = **6**。
- ui-test 计数断言（`shelf.rs:5122` `shelf_first_screen_stays_within_six_operations`）：把原来的 `assert!(… <= 6)` 改成**显式等式** `assert_eq!(1 + 1 + steady_buttons.len() + 1, 6)` 与 `assert_eq!(1 + 1 + first_run_buttons.len(), 6)`，并新增 `assert!(cx.debug_bounds("shelf-demo-load-samples").is_none())`（首启）与 `.is_some()`（非首启空库）；同时把自相矛盾的文档注释改成口径说明。
- `shelf.rs:5104` 的 `first_run_opens_on_the_study_with_a_readable_demo_and_no_overlay` 相应改为断言首启**不**渲染该链接（原来断言 `.is_some()`）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 通过（无输出） |
| `RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过；仅 4 条既有 `tests.rs` 未使用变量告警 |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- journal` | `45 passed; 0 failed`（含新增的 `writer_placeholder_layer_stays_out_of_the_accessibility_tree`） |
| 变异验证（临时给占位符层加 `.role(Role::Label)` 后跑同一条测试，再还原） | `FAILED … 占位符层不得带无障碍角色（等价于 aria-hidden）：Some(Label)` —— 证明断言不是空转；已 `git diff` 确认还原 |
| `RUST_MIN_STACK=8388608 cargo test -p glow-core --all-features --locked db` | `8 passed; 0 failed`（含 4 条新单测） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-core --all-features --locked` | `220 passed; 0 failed`（含 `store.rs` 里既有月度口径断言） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- shelf` | `20 passed; 0 failed`（含改写后的 `shelf_first_screen_stays_within_six_operations` 与 `first_run_opens_on_the_study_with_a_readable_demo_and_no_overlay`） |

## 需要修订 DESIGN.md 的条目

（待补）

## 需要别人配合

（待补）

## 未完成与风险

（待补）

## 规格增量登记

（待补）
