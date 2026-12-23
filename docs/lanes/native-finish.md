# Lane · native-finish（第六轮 · 原生面收尾）

拥有的文件：`crates/desktop/src/app/{mood_journal.rs,shelf.rs,sidebar.rs,theme_meta.rs,themes_view.rs}`、`crates/core/src/{db.rs,journey.rs}`。
**没有**改 `crates/core/src/bridge.rs`、`web/src/**`、`design/tokens/**`、任何着色器、`DESIGN.md`、`AGENTS.md`。

## 做了什么

### ① 手账自绘占位符层补 aria-hidden 口径 + ui-test 断言（已完成）

- `crates/desktop/src/app/mood_journal.rs:2624` 起：自绘占位符层加 `.id("journal-writer-placeholder")` 与末尾 `.test_support()`（`test-support` 关闭时原样返回，不改语义），并把注释改写为**可核对的读屏口径**。
- **事实核对（不是推断）**：GPUI（`gpui-pre 0.3.11`）**没有 `aria_hidden` setter**。`src/elements/div.rs` 的 `AriaProperties` 只有 label / description / keyshortcuts / selected / expanded / toggled / numeric / value / placeholder / orientation / level / position / size / row / column；`src/element.rs:113` 的 `Element::a11y_role()` 默认返回 `None`，`src/element.rs:430` 只在 `a11y_role()` 为 `Some` 时才 `push` 节点。因此「等价于 `aria-hidden="true"`」的实现口径是：**不给 role、不给任何 `aria_*` 属性、文本用无 id 的 `SharedString`（不是自带 id 的 `text!` 宏）** —— 满足这三条的节点不会进入 AccessKit 树。
- 新增 ui-test `writer_placeholder_layer_stays_out_of_the_accessibility_tree`（`mood_journal.rs:4973`）：用 `gpui_kit::test::TestWindowExt::try_find` 取该层的无障碍快照，断言 `role()` / `label()` / `value()` / `description()` 全为空、且 `bounds().size.width > 0`（仍然真实绘制）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 通过（无输出） |
| `RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过；仅 4 条既有 `tests.rs` 未使用变量告警 |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- journal` | `45 passed; 0 failed`（含新增的 `writer_placeholder_layer_stays_out_of_the_accessibility_tree`） |
| 变异验证（临时给占位符层加 `.role(Role::Label)` 后跑同一条测试，再还原） | `FAILED … 占位符层不得带无障碍角色（等价于 aria-hidden）：Some(Label)` —— 证明断言不是空转；已 `git diff` 确认还原 |

## 需要修订 DESIGN.md 的条目

（待补）

## 需要别人配合

（待补）

## 未完成与风险

（待补）

## 规格增量登记

（待补）
