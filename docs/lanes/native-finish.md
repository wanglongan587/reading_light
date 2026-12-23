# Lane · native-finish（第六轮 · 原生面收尾）

拥有的文件：`crates/desktop/src/app/{mood_journal.rs,shelf.rs,sidebar.rs,theme_meta.rs,themes_view.rs}`、`crates/core/src/{db.rs,journey.rs}`。
**没有**改 `crates/core/src/bridge.rs`、`web/src/**`、`design/tokens/**`、任何着色器、`DESIGN.md`、`AGENTS.md`、`crates/core/src/store.rs`、`crates/desktop/src/app/mod.rs`。
提交：`47cff1e`（①）/ `43a3fbe`（②）/ `ab5af51`（③）/ `aeb15b3`（禁用词清理）。

## 做了什么

### ① 手账自绘占位符层补 aria-hidden 口径 + ui-test 断言（已完成）

- `crates/desktop/src/app/mood_journal.rs:2624` 起：自绘占位符层加 `.id("journal-writer-placeholder")` 与末尾 `.test_support()`（`test-support` 关闭时原样返回，不改语义），注释改写为**可核对的读屏口径**。
- **事实核对（不是推断）**：GPUI（`gpui-pre 0.3.11`）**没有 `aria_hidden` setter**。`src/elements/div.rs` 的 `AriaProperties` 只有 label / description / keyshortcuts / selected / expanded / toggled / numeric / value / placeholder / orientation / level / position / size / row / column；`src/element.rs:113` 的 `Element::a11y_role()` 默认返回 `None`，`src/element.rs:430` 只在 `a11y_role()` 为 `Some` 时才 `push` 节点；`SharedString` 的 `id()` 恒为 `None`（只有 `text!` 宏才自带 id 与 `Role::Label`）。因此「等价于 `aria-hidden="true"`」的实现口径是：**不给 role、不给任何 `aria_*` 属性、文本用无 id 的 `SharedString`** —— 满足这三条的节点不进入 AccessKit 树。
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
- ui-test 计数断言（`shelf.rs:5122` `shelf_first_screen_stays_within_six_operations`）：原来的 `assert!(… <= 6)` 改成**显式等式** `assert_eq!(1 + 1 + steady_buttons.len() + 1, 6)` 与 `assert_eq!(1 + 1 + first_run_buttons.len(), 6)`，并新增 `assert!(cx.debug_bounds("shelf-demo-load-samples").is_none())`（首启）与 `.is_some()`（非首启空库）；自相矛盾的文档注释改成口径说明。
- `shelf.rs:5104` 的 `first_run_opens_on_the_study_with_a_readable_demo_and_no_overlay` 相应改为断言首启**不**渲染该链接（原来断言 `.is_some()`）。

### ④ 书房窗景强度：**未改**，登记为规格缺口（见下）

### 顺手清理（本 lane 文件内的禁用词）

- `theme_meta.rs:174/178/181`：空间卡文案「温柔护眼」→「暖光午后」、「治愈夜读」→「夜间暖光」、「护眼夜读」→「夜间暖光」；英文 `gentle on eyes` → `warm afternoon light`（保持 ASCII，`tests.rs` 的 EN 断言仍过）。
- `themes_view.rs:42/52/1199/1236`：「护眼与动效」→「暖光与动效」（EN `Eye comfort & motion` → `Warm light & motion`）、「护眼暖光滤镜」→「暖光滤镜」（EN `Warm Eye-Care Tint` → `Warm Tint`）；顺带修正 `themes_view.rs:1067` 挂错位置的文档注释（原本属于 `settings_comfort_card`，却挂在 `settings_metrics_card` 上）。
- `mood_journal.rs` 里的「疗愈 / 治愈 / 助眠」命中全部是**单测的禁用词负向清单**，不是文案，保留。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 通过（无输出） |
| `RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过；仅 4 条既有 `tests.rs` 未使用变量告警 |
| `RUST_MIN_STACK=8388608 cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（`Finished dev profile`） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- shelf sidebar journal theme journey` | `83 passed; 0 failed` |
| `RUST_MIN_STACK=8388608 cargo test -p glow-core --all-features --locked -- journey db` | `21 passed; 0 failed` |
| `RUST_MIN_STACK=8388608 cargo test -p glow-core --all-features --locked`（全量） | `220 passed; 0 failed` |
| 变异验证（临时给占位符层加 `.role(Role::Label)` 后跑 ① 的新测试，再还原） | `FAILED … 占位符层不得带无障碍角色（等价于 aria-hidden）：Some(Label)` —— 证明断言不是空转；已 `git diff` 确认还原 |

未跑：`task test:visual`（按纪律禁止）、`npm`/`web` 侧门禁（本 lane 未改 `web/src/**` 与令牌）。

## 需要修订 DESIGN.md 的条目

1. **§1.2 v2.6「首屏预算口径待裁决」→ 改为已裁决。** 建议条文：「文字链接按**独立操作**计 1 项（口径是『逐个计独立操作』，不是数按钮）。**首启** = 菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书 + 隐私便签 = 6，**首启不渲染**『载入公版示例』文字链接；点掉便签后的**空库首屏** = 菜单 + 示范卡 + 读这一段 + 导入书籍 + 浏览微光公版馆 + 文字链接 = 6。」
2. **§3.1 v2.6「月度静读日历未过滤未翻开的示范书：待实现」→ 改为已落地**，并补一句口径：判定在 `journey::demo_book_is_unopened_with()`（划线由数据库侧 `highlights` 表计数补齐）、过滤在 `db.rs::monthly_reading_summary()`；`book_json` 解析失败的书按已翻开处理；`book_id` 为空或指向已删书的会话照常计入。
3. **§3.3 v2.6「占位符层的 `aria-hidden`：待实现」→ 改为已落地**，并如实写明：**GPUI 没有 `aria-hidden` setter**，等价口径是「无 `role`、无 `aria_*`、文本用无 id 的 `SharedString`」，由 ui-test 断言无障碍快照的 role / label / value / description 全为空。
4. **§3.1 / §2 需要新增一条「书房背景插画的不透明度上限」（本轮缺口，见「未完成与风险」第 1 条）。** 建议条文：「书房 / 手账 / 电台原生降级页铺在内容之下的空间背景图是**环境光**，不是壁纸：不透明度亮色 ≤ 0.08、暗色 ≤ 0.05；正文卡、书列与工具条一律不透明压在它之上；同一张图不新增强调色。」——**数值需主会话裁决**，本 lane 不自行定。
5. **§9 第 4 条禁用词**：`theme_meta.rs` / `themes_view.rs` 已清；`actions.rs` / `features.rs` / `modals.rs` / `reader.rs` / `formats.rs` 仍有「护眼」（9 处）与「治愈」（2 处），不在本 lane 文件内。

## 需要别人配合

1. **`mod.rs` 的 owner（④ 窗景强度）**：`crates/desktop/src/app/mod.rs:4785-4795` 把空间背景图硬编码为 `.opacity(if dark { 0.13 } else { 0.20 })`，挂载条件是 `self.page != Page::Reader`（即书房 / 手账 / 电台原生降级页都会铺）。**本 lane 不拥有该文件，未改。** 建议：先由 DESIGN 定上限（见上第 4 条），再改这一行；改完出前后对比截图（`scripts/dev/capture-window.ps1`）并用 `read` 真的看图。
2. **a11y / 读屏 lane**：手账占位符的**提示文字本身**现在对读屏完全不可见（内建占位符置空 + 自绘层不进树）。`Textarea`（`gpui-component 0.9.0`）只暴露 `aria_label`，没有 `aria_placeholder` / `aria_description`，本 lane 无法把提示挂回输入框。是否需要一条读屏可达的提示（例如输入框 `aria_label` 追加一句）请裁决。
3. **键盘可达性**：文字链接 `shelf-demo-load-samples` 仍没有 `track_focus`（DESIGN §1.2 v2.6 已登记为待实现），键盘 / 读屏用户无法聚焦激活。需要一个新的 `FocusHandle` 与焦点次序决定，本 lane 未擅自加。
4. **禁用词清理**：`actions.rs:1319/1322`、`features.rs:2964/5821`、`modals.rs:690/726/735/753/942/1098/2247`、`reader.rs:881/1809`、`formats.rs:1471` 仍有「护眼 / 治愈」。

## 未完成与风险

1. **④ 书房窗景强度：未改，也未出前后对比截图。** 两条独立理由：
   - **不是本 lane 的文件**：实现只有一处，在 `crates/desktop/src/app/mod.rs:4785-4795`（本 lane 拥有的 7 个文件里没有 `mod.rs`），按纪律 1 只能写进本节。
   - **没有可对齐的规格数值**：`grep` 全文核对后，DESIGN.md 里**没有**「窗景是环境光」这句话，也**没有**任何书房背景插画的不透明度数值；§3.4.2 只约束**书海页**的静态窗景（纯装饰、`aria-hidden`、不新增强调色），R14 只给「氛围与陪伴」的定位、不给数值。所以「降到规格口径」目前**无口径可降**——先补条文再改实现，否则就是私自定规格。
   - 事实记录：现状亮色 0.20 / 暗色 0.13，铺在所有非书页页面之下；卡片本身带 0.90–0.96 的纸面不透明度，正文可读性不受影响。若主会话给出数值，改动是**单行**的。
2. **② 的边界仍然存在**（沿用第五轮登记）：宿主守卫 `record_reader_seconds()` 只看 `last_book`；`is_bundled_demo_book()` 只认 `forest-slow` / `lantern-bilingual-notes` 两本，「载入公版示例」装入的三本（`starlight-post` / `taohuayuan` / `stray-birds`）照常计入。本轮没有扩大判定范围（那会改变已落地的单测口径）。
3. **③ 的行为变化**：首启读者在点掉隐私便签之前**看不到**「载入公版示例」。这是把 7 项压回 6 项的代价；若主会话更愿意保留它，请改裁决为「把『找书』移出首启」，改法同样是一行。
4. **① 的 `test_support()` 观测**：`gpui_kit::TestSupportExt` 在 `test-support` 关闭时原样返回元素，因此生产构建不引入额外节点；但占位符层因此多了一个 `ElementId`（`journal-writer-placeholder`），同一帧内必须唯一（当前只有一处）。

## 规格增量登记

- **桥接**：无。未改 `crates/core/src/bridge.rs`，未重新生成 `web/src/bridge.generated.ts`，`BRIDGE_PROTOCOL_VERSION` 未动。
- **持久化（非桥接）**：无新增字段、无新增文件、无 schema 变更（`monthly_reading_summary` 只改查询与聚合方式，`SCHEMA_VERSION` 仍为 2）。
- **颜色令牌**：无。未改 `design/tokens/**`，未改任何颜色值（本轮只改了两处文案里的词）。
- **着色器**：无。未触碰 `web/src/radio/shaders/**`。
- **新增门禁**：无。新增的是既有测试模块里的单测（`mood_journal.rs` 1 条 ui-test、`db.rs` 4 条单测），没有新增脚本或 CI 步骤。

---

## 收尾裁决（合并后，2026-12-23 · 详见 `docs/lanes/round6-closeout.md` §4.1）

- **④ 书房窗景强度：按 DESIGN 裁决为「不实现」，维持现状（亮 0.20 / 暗 0.13，`app/mod.rs` `scene_asset_for` 层）。**
  - 核对：DESIGN 全文没有「窗景是环境光」这句话（本条此前是本 lane 的转述），也没有书房背景插画 / 空间背景图的不透明度数值；§3.4.2 的静态窗景只约束书海页，§2.2 的「环境光」是正文页 ambient-light。建议值「亮 ≤ 0.08 / 暗 ≤ 0.05」没有条文依据。
  - 裁决：九套空间的场景插画不透明度属空间视觉识别（AGENTS §1.1 / §0.1），在 DESIGN 无数值条文前不自拟上限、不改实现。若主会话要收窄：先修订 DESIGN §3.1 补上带上限的条文，再改 `app/mod.rs` 一行并出前后对比截图。
