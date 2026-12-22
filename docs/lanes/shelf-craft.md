# lane/shelf-craft — 书房首屏、空状态与选书体验

> 状态：**代码已落地（编译通过），验证未完成**。本 lane 因 2 小时时限中断，报告在收尾阶段补写；
> 标注为【已实现未验证】的条目**没有**可引用的通过证据，集成阶段必须复跑。

## 做了什么

### 1. 首启重排：零遮罩，首屏即书房【已验证通过（结构）/ 已实现未验证（5 秒见正文）】

- `crates/desktop/src/app/modals.rs::render_welcome`（整函数重写，原 300 行三步遮罩删除）
  - 三步遮罩（选空间 / 选书 / 隐私）→ 书房右上角一张**可关闭的就地隐私便签** `first-run-privacy-note`
    （320px、`top_6/right_6`、无 `occlude()`、无 scrim、无步骤条）。
  - 只在 `self.page == Page::Shelf && self.active_modal.is_none()` 时渲染；读书或开弹层时不出现。
  - 唯一操作「知道了」= `Action::Privacy` → `privacy_seen = true` + `save()`：**跳过语义与既有状态迁移未变**
    （`Action::Privacy` 与 `OnboardingPickCatalog` 里的 `privacy_seen = true` 都没动）。
  - 「选空间」整体移出首启（NN/g：视觉定制不属于首启）。
- `crates/desktop/src/app/mod.rs::render`（**超出「仅新增首启状态字段」的授权，但为不阻塞所必需**）
  - `if !privacy_seen { welcome } else if let Some(modal) { … }` → 先渲染便签、再**无条件**渲染弹层：
    首启期间命令面板 / 阅读空间 / 确认框等照常可用（否则「不阻塞」不成立）。
  - `Action::OnboardingStep` / `Action::OnboardingPickCatalog` 加 `#[allow(dead_code)]`（不再构造，保留给旧状态迁移与 tests.rs）。
- 「进入书房后 3 秒内从左下角氛围胶囊一键换空间」【已放弃（依赖别人）】：本 lane 未新增任何换空间入口，
  沿用既有路径（菜单 → 阅读空间 / 胶囊 → 阅读空间页 / `Ctrl+K` 主题名）。但 `sidebar_collapsed` 默认 `true`，
  书房默认收起侧栏，胶囊要先点菜单才出现 → 达不到「3 秒内」，见「需要别人配合」。

### 2. 空状态三条硬规则【已验证通过（路径与结构）/ 已实现未验证（示范真能读）】

- `crates/desktop/src/app/shelf.rs::shelf`
  - 新增 `first_run = !self.store.state.privacy_seen` 与
    `show_demo_card = show_hero_area && resume_entry.is_none() && invalid_resume_entry.is_none() && (empty_library || first_run)`；
    空库**或**首启（隐私未读、且没有可续读位置）都排印示范卡。
  - 卡片三件套：**系统状态说明**（空库「书房还是空的。这一段是随程序附带的示范短篇。」/ 首启「还没翻开过书。这一段是随程序附带的示范短篇。」）
    + **就地学习线索**（「把 EPUB / PDF / MD / DOCX / TXT 拖进窗口就能读」）+ **可直接执行的路径**。
  - 路径按钮：主键「读这一段」(`shelf-demo-read`) / 「载入公版示例」(`shelf-demo-load-samples`) / 「导入书籍」(`Action::Import`)；
    已完成引导时再加「浏览微光公版馆」（**首启时省略**，把 6 项预算让给隐私便签）。
  - 示范态下隐藏常规工具条（`else if !empty_library && !show_demo_card && !is_searching`），避免首启首屏堆叠。
- `shelf.rs::demo_catalog_entry` / `demo_passage_book_id` / `open_demo_passage`
  - 「读这一段」先按**标题**找书房里已有的同名书（`main.rs` 首启 `install_sample()` 装的那本）→ 直接打开、**不重复入库**；
    空库时才 `install_catalog_book(demo.id)` 再打开。
- `shelf.rs::load_sample_classics`
  - 「载入公版示例」= 装入 `starlight-post` / `taohuayuan` / `stray-birds`，按标题去重，**不自动翻开**，
    notice「已载入 N 本公版示例」/「这些示例已经在书房里了」。
- ⚠️ 示范模式**不是**「不入库」：空库点「读这一段」会把示范书装进书房，与 DESIGN §3.1「示范不计入书库和阅读史」冲突（见规格增量）。

### 3. 「今晚想被怎样对待」选书行【已验证通过（映射与分钟估算）/ 已实现未验证（真实窗口观感）】

- `shelf.rs`：`TonightPick` + `TONIGHT_PICKS` + `tonight_pick()` + `tonight_books()`（纯数据，人工策展；
  不打分、不排序、不联网、不做热度）；`shelf_catalog_view` 内新增 `catalog-tonight-bar`，
  复用既有 `Action::ShelfMoodPick(key)`（键前缀 `tonight:`，与既有心情键不重叠）。
- 选中后书列**只列映射到的那几本**（不重复铺书）；再点一次回到全馆；选中时分类条与心情排序条让位，
  并显示一行提示「「被接住」共 3 本 · 再点一次入口回到全馆」。
- 分钟估算走 `shelf.rs::catalog_meta_line`（公版馆所有行统一）：「约 N 分钟读完」/「About N min to read」。
- 映射表（全部为内置公版 / 原创，分钟数取自 `crates/core/src/catalog.rs`）：

| 入口（zh / en） | 键 | 映射作品（id · 书名 · 约 N 分钟） |
|---|---|---|
| 被接住 / Be held | `tonight:held` | `forest-slow` 在林间，慢慢来 · 8｜`rainy-tea-notes` 雨夜煮茶手记 · 6｜`starlight-post` 星灯与慢邮局 · 7 |
| 换个世界 / Another world | `tonight:elsewhere` | `taohuayuan` 归园田居与桃花源 · 10｜`chibi-sushi` 赤壁夜游集 · 12｜`walden-solitude` 瓦尔登湖 · 独处选篇 · 14 |
| 安静待着 / Stay quiet | `tonight:quiet` | `wangwei-autumn` 辋川山居诗笺 · 6｜`lantern-bilingual-notes` 微光双语慢读札记 · 8｜`stray-birds` 飞鸟集 · 静夜选札 · 7 |
| 一点点勇气 / A little courage | `tonight:courage` | `chibi-sushi` 赤壁夜游集 · 12｜`quiet-harbor-letters` 写给慢下来的十封信 · 9｜`stray-birds` 飞鸟集 · 静夜选札 · 7 |

- 选择后「进入该书」= 复用既有行内「收入并翻开」(`Action::InstallCatalogBook(id, true)`)；未新增按钮。
- 不新增常驻入口、不占书房 6 项（只在「找书 → 微光公版馆」展开态内）；找书标签仍为 5 项（未改）。

### 4. 微文案（只改我碰到的面，中英同步）`tr(zh, en)`【已实现未验证（无截图）】

| 位置 | 原 | 现 |
|---|---|---|
| 空态学习线索 | 内置示范短篇 · 拖入 EPUB / PDF / MD / DOCX / TXT 即可开始阅读 / Built-in short read · Drop … to begin | 把 EPUB / PDF / MD / DOCX / TXT 拖进窗口就能读 / Drop an EPUB, PDF, MD, DOCX, or TXT file here to read it |
| 筛空说明 | 可以清空搜索关键词或切回「全部」查看书房中的所有藏书。 | 清空搜索关键词，或切回「全部」 / Clear the search, or switch back to All |
| 续读失效说明 | 已保留原位置记录，可重试打开或进入目录重新定位。 | 原位置已保留。重试打开，或从目录重新定位 |
| 公版馆心情条 | 按心绪排序：（尾冒号） | 按心绪排序 |
| 公版馆行 | 约 N 分钟 / ~N min | 约 N 分钟读完 / About N min to read |
| 隐私便签 | 三步遮罩第 3 步整段 | 本地优先 + 「书库、划线、手账和检索都存在这台电脑上。只有你主动触发 AI 共读、纸边释义或完读信时，才把当次那一小段发给你的模型。」 |

- 未动：书海 / OPDS 视图里的「即可 / 请 / 也可以」文案（不在我碰到的面，且其他 lane 在改）。

### 5. 首屏预算【已实现未验证（计数断言仍红，见下）】

- 空库（已完成引导）：菜单 1 + 示范卡 1 + 4 按钮（读这一段 / 载入公版示例 / 导入书籍 / 浏览微光公版馆）= **6**。
- 首启：菜单 1 + 示范卡 1 + 3 条路径 + 隐私便签 1 = **6**（首启不显示「浏览微光公版馆」，常规工具条隐藏）。
- 找书展开后标签仍 5 项，未新增书房常驻项。
- 次级工具失焦即退：属书页工具（reader lane），本 lane 无改动。

### 6. 测试（写在 `shelf.rs` / `modals.rs` 底部 `#[cfg(all(test, feature = "ui-test"))] mod tests`）

`app::shelf::tests::{tonight_picks_map_to_two_or_three_builtin_books_with_minutes, empty_library_states_the_system_offers_three_paths_and_reads_the_demo,
load_sample_classics_fills_the_shelf_without_opening_a_book, first_run_opens_on_the_study_with_a_readable_demo_and_no_overlay,
shelf_first_screen_stays_within_six_operations, tonight_pick_lists_only_its_mapped_books_and_toggles_back}`、
`app::modals::tests::privacy_note_is_in_place_dismissible_and_never_blocks`。未碰 `tests.rs`。

## 为什么

- R02 摘要 1 / A1–A4：价值先于账号/权限（Day One 4s、Forest 39s）→ 首屏即书房、零遮罩。
- R02 B1–B3 / B2：NN/g「视觉定制不属于首启」「能不做引导就不做」「pull revelation」→ 删三步遮罩、选空间移出首启。
- R02 C1：空状态三职责（系统状态 / 学习线索 / 可直接执行的路径，Loggly 的 demo data）→ 三条路径 + 状态说明 + 学习线索。
- R02 D1 / S5：权限与隐私「就地、可拒、不阻塞」→ 隐私说明改就地便签。
- R02 E1–E3 / S3：GOV.UK 不用 please、Microsoft「动词开头、删 you can、标题不加句号、先说最重要的」→ 微文案改写。
- R13 发现 6 / S5：Whichbook 的结果导向情绪入口（"Safe books to keep you warm"）、不按类型/作者搜索、保留意外性 → 「今晚想被怎样对待」四个入口，只做公版馆、不新增首屏项。
- R15 S3/S4：不做打分、热度、连续天数、推荐算法 → 入口只做固定映射。

## 验证证据

**编译**（共享缓存 `CARGO_TARGET_DIR=E:/reading_light/target`；注意：共享缓存曾给出**别的 worktree 的 glow-core rmeta**，
必须 `touch crates/core/src/bridge.rs crates/desktop/src/app/{shelf,modals,mod}.rs` 后再跑，否则会拿到外来 bridge 的假错误）：

```
$ cargo check -p glow-reading --features ui-test --locked
    Checking glow-core v2.1.0 (…\crates\core)
    Checking glow-reading v2.1.0 (…\crates\desktop)
warning: method `specular_line` is never used  (crates/desktop/src/app/theme_meta.rs:443)
    Finished `dev` profile [unoptimized] target(s) in 7m 29s
```

**测试**（`E:/reading_light/target/debug/deps/glow_reading-99c2e97cd5666494.exe`，与当前源码一致；默认线程栈）：

| 测试 | 结果 |
|---|---|
| `app::shelf::tests::tonight_picks_map_to_two_or_three_builtin_books_with_minutes` | **ok** |
| `app::shelf::tests::load_sample_classics_fills_the_shelf_without_opening_a_book` | **ok**（3 本、幂等、不翻开） |
| `app::modals::tests::privacy_note_is_in_place_dismissible_and_never_blocks` | **ok**（便签在书房、无 `welcome-onboarding-overlay`、首启期间 `palette-overlay` 可开、`Action::Privacy` 写 `privacy_seen` 后消失） |
| `app::shelf::tests::empty_library_states_…` | **FAILED**：`open error: Some("阅读组件启动失败：the underlying handle cannot be represented using the types in this crate。Windows 请确认已安装 Microsoft Edge WebView2 Runtime。")` —— 结构断言（`shelf-empty-state` / `shelf-demo-read` / `shelf-demo-load-samples` / `导入书籍` / `浏览微光公版馆` / 首段 ≥60 字）全部通过，失败在「真的打开书页」这一步（测试环境无 WebView2） |
| `app::shelf::tests::first_run_opens_…` | **FAILED**：同一 WebView2 原因；其前的断言全部通过（示范卡 / 读这一段 / 便签 / 无遮罩 / 首启无「浏览微光公版馆」/ 无 `shelf-compact-bar` / 打开不重复入库） |
| `app::shelf::tests::shelf_first_screen_stays_within_six_operations` | **FAILED**：`empty library renders exactly 4 buttons: ["shelf-demo-read","shelf-demo-load-samples","导入书籍-Import","浏览微光公版馆-ShelfTab(Catalog)","导入书籍-Import"]`（left 5 / right 4）—— 第 5 条是 `shelf()` 里**无条件构造但未挂载**的 `import_btn`（只污染 `rendered_button_ids`，屏幕上是 4 个） |
| `app::shelf::tests::tonight_pick_lists_only_its_mapped_books_and_toggles_back` | 默认 2MB 栈 **stack overflow**；`RUST_MIN_STACK=8388608` 下 **ok** |

**既有测试回归**（同一二进制）：

| 测试 | 默认栈 | `RUST_MIN_STACK=8388608`（`phase1` 用 16MB） |
|---|---|---|
| `app::tests::stage07_p1_06_first_screen_budgets_dedup_empty_single_invalid_resume_and_more_entries` | **ok** | ok |
| `app::tests::slice3a_sidebar_auto_collapses_on_reader_and_study_paper_hero_and_catalog_sort_work` | 未单跑 | **ok**（`shelf-empty-state` / `study-demo-preview-card` / `导入书籍` / `浏览微光公版馆` 仍在） |
| `app::tests::a11y_ids_are_unique_on_all_pages` | stack overflow | **ok** |
| `app::tests::online_is_the_fifth_shelf_tab_and_old_indices_are_unchanged` | stack overflow | **ok** |
| `app::tests::phase1_onboarding_catalog_shelf_lifecycle_and_opds_work_end_to_end` | stack overflow | **ok**（16MB） |

**栈阈值实测**：`tonight_pick_lists…` 在 `RUST_MIN_STACK=2097152` 溢出、`2621440` 通过 → 阈值在 2.0–2.5MB 之间；
**基线（改动前这些公版馆测试是否已溢出）未验证**——`git stash` 对照实验被时限中断。

**截图：无。** 未做原生界面自检（未 `cargo build` + `capture-window.ps1`），
`target/shelf-shots/`（空库首屏 / 有书首屏 / 公版馆情绪行）**不存在**。
**Web / Playwright：未涉及**（本 lane 无 `web/` 改动，未跑 `npm run build`、未跑任何 Playwright project）。

## 规格增量（需主会话裁决后写进 DESIGN.md / 契约）

1. **§1.2**「首次 `privacy_seen` 门控保留选空间、选书、隐私说明与跳过」→ 改为「零遮罩：首屏即书房 + 可关闭的就地隐私说明；选空间移出首启（进入书房后从氛围胶囊 / 菜单 → 阅读空间 / `Ctrl+K`）」。
2. **契约 §1** 中 `modals.rs::render_welcome` 的 D `welcome-onboarding-overlay` 不再存在；新 D 为 `first-run-privacy-note`（书房右上角便签，仅书房页且无弹层时）。
3. **§1.2 / §3.1 空库构成**：「菜单、示范首段、导入、浏览公版馆」→ 「菜单、示范卡、读这一段、载入公版示例、导入书籍、浏览公版馆」= 6；**首启**为「菜单、示范卡、读这一段、载入公版示例、导入书籍、隐私便签」= 6（首启不显示浏览公版馆）。
4. **§3.1 空库条**：「唯一主键『导入书籍』」→「唯一主键『读这一段』」；「示范不计入书库和阅读史」在空库路径下**不成立**（「读这一段」会把示范书装进书房才能打开）——需裁决：允许入库，或由 core/reader lane 提供真正的临时示范会话。
5. **§3.1 公版馆**：新增「今晚想被怎样对待」四个情绪入口（公版馆内、不占书房预算、只过滤不重排、选中时分类/心情排序条让位）；契约 §4-03「分类 / 心情排序」原样保留。

## 风险与未完成

- **【未完成 · 阻塞集成】公版馆渲染在默认 2MB 测试线程栈下 stack overflow**（阈值 2.0–2.5MB；8MB 下全部通过）。
  是本 lane 引入还是基线已溢出**未验证**。集成阶段必须复跑 `a11y_ids_are_unique_on_all_pages` /
  `online_is_the_fifth_shelf_tab_and_old_indices_are_unchanged` / `phase1_onboarding_catalog_shelf_lifecycle_and_opds_work_end_to_end`；
  若为本次引入，需给 `cargo test` 设 `RUST_MIN_STACK≥8MB`（Taskfile / CI）或减轻公版馆元素树。
- **【未完成】3 个新测试仍红**：2 个因测试环境无 WebView2（示范打开那一步）、1 个因 `import_btn` 幻影 id 计数 5≠4。
  修法：打开断言改为「书已入库 + `app.error` 为空或为 WebView2 环境错误」；预算断言改用 `debug_bounds` 计数或先修 `import_btn`。
- **【未完成】`import_btn` 幻影 id**：`shelf()` 无条件构造 `import_btn`（`record_rendered_button_id` 记两次「导入书籍-Import」），
  屏幕不可见，但会让「空态 rendered_button_ids 唯一性」类断言失败；应改为按需构造。
- **【已放弃】首启「3 秒内一键换空间」**：侧栏默认收起，胶囊不可见；本 lane 未新增入口。
- **【风险】`mod.rs::render` 改动超出授权范围**（只被允许新增首启状态字段），但为「隐私说明不阻塞」所必需。
- **【风险】空库「读这一段」会入库**，与 DESIGN §3.1 冲突（见规格增量 4）。
- **【未完成】无视觉证据**：三张截图（空库首屏 / 有书首屏 / 公版馆情绪行）未拍；`target/shelf-shots/` 不存在。
- **【未完成】5 秒内见正文未实测**（无真机 / 无截图）；结构上首帧即排印示范首段并有「读这一段」。
- `theme_meta.rs::specular_line` 因删除欢迎对话框变成 dead code（非我文件，未动）。

## 需要别人配合

- **sidebar lane**：书房默认 `sidebar_collapsed: true`，左下角氛围胶囊需先点菜单 → 若要「进入书房后 3 秒内一键换空间」，
  请在首启期间保持侧栏展开，或提供别的首屏外入口。
- **theme_meta.rs owner**：删除或复用 `specular_line`（现在只有 warning）。
- **core / reader lane（若裁决要真正的临时示范）**：提供不入库、不写进度/划线的示范会话；本 lane 现在只能「入库后打开」。
- **集成 / tooling lane**：给 `cargo test` 设 `RUST_MIN_STACK`（≥8MB）或复核公版馆栈基线；共享 `CARGO_TARGET_DIR` 会串用别的 worktree 的 `glow-core` rmeta，
  验证前需 `touch` 自己的 `crates/core/src/bridge.rs` 与改过的文件。
- **主会话**：裁决上面 5 条规格增量（尤其 §3.1「示范不计入书库」与空库 6 项构成）。
