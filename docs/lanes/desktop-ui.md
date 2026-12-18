# Lane 报告 · desktop-ui（分支 `lane/desktop`，提交 `48aeb24`）

## 做了什么

### 1. 书籍体例开关（首行缩进 + 两端对齐）
- **状态字段（core，最小改动）**：`crates/core/src/model.rs`
  - `State` 新增字段（约 **1152–1154 行**，紧跟 `reader_width`）：
    ```rust
    /// 书籍体例：首行缩进 + 两端对齐（`BridgeTheme.book_style` 的唯一真源）。
    #[serde(default)]
    pub reader_book_style: bool,
    ```
  - `impl Default for State` 对应位置新增一行（约 **1217 行**）：`reader_book_style: false,`
  - 容器级 `#[serde(default)]` 保证旧 `state.json` / 旧备份缺字段时回落 `false`（零回归）；未动 `validate_state`、`store.rs`、`db.rs`，未重排其它内容。
- **下发**：`crates/desktop/src/app/mod.rs::bridge_theme()` 把 `book_style: None` 改为 `Some(self.store.state.reader_book_style)`；切换时走既有 `configure(cx)`（`BridgeCommand::Configure`），正文原地换排印。
- **动作**：`Action::ToggleBookStyle`（`mod.rs` 枚举 + `features.rs::perform_feature` 处理：翻转 → `configure` → `save` → 中英提示）。
- **界面**：`features.rs::settings_reading_card()`（新卡片「正文排印 / 书籍体例」+ 复用 `theme_meta.rs::render_switch_setting_row`，行 id `toggle-book-style`）；经主会话批准，在 `crates/desktop/src/app/themes_view.rs` 的 `SettingsTab::Spaces` 分支追加**一行** `inner = inner.child(self.settings_reading_card(cx));`（themes_view.rs 仅此一行改动）。

### 2. 搜索结果可读性（BUG-21）
`crates/desktop/src/app/reader.rs` 搜索抽屉重写：
- 顶部计数改为普通文本「共 N 条 / N results」（`search-result-count`，去掉原胶囊徽章）。
- **按章节分组**：`group_search_hits_by_chapter()`（保持首次出现顺序；空章节名归一组，渲染时兜底「书中位置 / Passage」），每组一个标题 + `search-group-{i}`。
- **条目分隔**：条目之间只用一条 12% 结构线（`border_b_1` + `border_subtle()`），不再用嵌套描边卡片。
- **命中词高亮**：`split_excerpt_by_query()` 切段，命中段用 `accent` + SEMIBOLD（accent 对 paper ≥ 4.5:1 由主题审计保证）。
- **摘录不再硬截断前 86 字**：`search_result_excerpt()` 以首个命中为中心开窗（≤96 字，两侧省略号）。
- 条目改为可点击 / 可聚焦行（`role=Button`、`aria_label`、`tab_index(0)`、Enter/Space 激活），点击发 `Action::Locate(cfi)`；选择器 `search-hit-{idx}`。
- 命中词来源：`actions.rs` 在接受 `BridgeEvent::Search` 时把 `text` 记入新字段 `search_query`（mod.rs），提交新搜索 / 换书时清空，避免用被改过的输入框内容高亮。

### 3. 书签条目（BUG-22）
实现已在基线存在（`actions.rs::Action::Bookmark` 把系统编号「书签 N」改写成 `章节 · N%`，无章节时 `N%`）。本 lane **验证并补测试**：新建书签标签、抽屉渲染、重开持久化、无章节退化分支均被 ui-test 覆盖；旧数据的「书签 N」标签属历史数据，未做迁移（不追改历史）。

### 4. AI 共读引用可点击回原文（core 字段尚不存在 → UI 骨架）
`crates/desktop/src/app/features.rs`：
- `pub(super) struct CompanionEvidenceRow { id, quote, cfi }`。
- `companion_evidence_rows()` **恒返回空**，带 `// TODO(core-evidence)` 注释；因此共读抽屉**不渲染**引用区（宁可不显示，也不伪造引文）。
- `companion_evidence_action(&row) -> Action::Locate(row.cfi)`；`companion_evidence_section()` 渲染可点击 / 可聚焦条目（点击、Enter、Space 都发 `Action::Locate(cfi)`），在「前情提要」页签的伏笔区之后挂载。
- **需要的 core 字段与形状**（写进注释，R07 §D）：
  ```rust
  #[serde(default)] pub evidence: Vec<CompanionEvidence>,           // BookCompanionCache 新字段
  pub struct CompanionEvidence {
      pub id: String,            // "E3"
      pub chapter_index: usize,
      pub start_char: usize,
      pub end_char: usize,
      pub cfi: String,           // 必须落在已读边界内（cfi_within_parsed_boundary）
      pub quote: String,         // 本地取回的原文，绝不能是模型复述
  }
  ```
  落地后只需把 `companion_evidence_rows()` 接到已校验缓存即可，UI 侧无需再改。未改 `bridge.rs`。

### 5. 书架进度可视化（DESIGN §3.1「封面无覆盖物」+ R12 #3）
`crates/desktop/src/app/shelf.rs` 书列行：
- **删除**行右侧的 56×3 进度条（不再与文字百分比叠两种形态）。
- **书脊色标**：封面**旁边**的 4px 竖条（`book-spine-progress-{i}`），自下而上按真实进度用 `accent` 填充；它是独立元素，不叠在封面上。
- **封面下方一行文字进度**：`book-progress-text-{i}`（`{:.0}%`，固定最小宽度 + 居中，等宽数字位宽）。
- 右侧只保留一行真实状态（已完读 / 已搁置 / 章节 / 状态词），不再重复百分比。
- 未记录进度时如实显示 `0%`（不再伪造 4% 最小进度）；完读书且无进度记录时按 100% 计。
- 续读切片（`continue-reading-strip`）的页脚进度条**未改**：它不在封面上，且属于「续读纸页」而非书列每张封面。

### 新增 ui-test（`crates/desktop/src/app/tests.rs`）
1. `book_style_toggle_persists_and_reaches_bridge_theme`
2. `search_results_group_by_chapter_highlight_hits_and_count`
3. `bookmark_entries_show_chapter_and_percentage`
4. `companion_evidence_skeleton_stays_empty_until_core_fields_exist`
5. `shelf_rows_use_spine_marker_and_text_progress_without_cover_overlay`

另把既有测试 `search_results_and_progress_update_native_reader_state` 的断言从「摘录文本选择器」改为新的 `search-result-count` / `search-hit-0`（UI 结构变更导致，属必要同步）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **干净**（无输出） |
| `cargo test -p glow-reading --features ui-test --locked` | **125 passed / 0 failed**（基线 120 + 新增 5），56.9s |
| `cargo clippy -p glow-reading --all-targets --locked -- -D warnings` | **未通过，全部为既有告警**，未改别人文件（见下） |

clippy 明细（均非本 lane 改动引入）：
- `crates/core/src/netguard.rs:731` `clippy::len_zero`（`zip.len() > 0`）
- `crates/core/src/online.rs:1469` `clippy::let_and_return`
- `crates/desktop/src/app/shelf.rs:2352 / 2386` `clippy::too_many_arguments`（`online_click_button` / `online_button`，M2 书海 lane 的既有函数）
- 屏蔽 core 的两条后重跑（`-A clippy::len_zero -A clippy::let_and_return`），**只剩 shelf.rs 那两条既有项**，本 lane 新增代码零 clippy 告警。

其它说明：
- `cargo test` 编译期还有 4 条既有 `unused_variables`（`tests.rs:11365 / 11374`，书海既有测试），未顺手改。
- **共享 target 目录踩坑（请其它 lane 注意）**：一次 `cargo test` 跑到了**别的 worktree 编译出的同名测试二进制**（126 条、含 6 条本 worktree 没有的 quotecard 测试、且没有我的新测试）。`touch crates/desktop/src/app/*.rs crates/core/src/model.rs` 强制重编后恢复正常。若发现测试数量/名称与源码不符，先 touch 再跑。

## 与 DESIGN.md 的关系

- §3.1「封面无覆盖物」：进度条已从书列移除，改为书脊色标（封面旁）+ 封面下方一行文字，封面零覆盖。
- §2.2 / §3.4.2：搜索计数与书卡进度都用普通文本，不做胶囊徽章；条目分隔只用 12% 结构线，不嵌套描边卡片。
- §2.3：进度数字用固定最小宽度 + 居中（等宽位宽），不随位数抖动。
- §7.1：`BridgeTheme.book_style` 是既有可选字段，本 lane 只把它接到真实状态，未新增/改动协议字段。
- §4.2 / §5（真实来源优先、防剧透）：AI 引用区在 core 没有证据字段时整段不渲染，绝不拿模型复述或模板充当引文；点击引用只发 `locate(cfi)`，不写任何数据。
- §1.2 首屏预算：偏好设置仍是五分区，未新增常驻项；书列行只把「进度条 + 百分比文字」换成「色标 + 一行文字」，可见项数量不变。

## 风险与未完成项

1. **AI 引用是骨架**：`companion_evidence_rows()` 恒空，引用区在真机上不出现；core 落地 `evidence` 字段后需要接上并补「证据 CFI 越界」校验（`cfi_within_parsed_boundary`）。ui-test 只能覆盖「当前为空 + 点击动作映射」，**无法覆盖真实渲染与点击**（没有数据源）。
2. **书签**：仅覆盖新建书签；历史「书签 N」标签不会自动补章节/百分比（Bookmark 结构只有 `label` + `location`，补数据需要改 core）。
3. **书籍体例**：Web 侧（`web/src/reader.ts` / `reader.css`）如何消费 `theme.book_style` 属 reader lane，本 lane 只保证字段按契约发出；未做真机排版验收。
4. **书架进度**：续读切片仍保留页脚进度条（两种形态同页并存）；如需统一请主会话裁决。未记录进度的书现在如实显示 `0%`（原来是伪造 4% 的条）。
5. **clippy 门禁未绿**：4 条既有告警（core 2 条 + shelf.rs 2 条）未修，按指令未改别人代码。
6. 未跑 Playwright / CUA（本 lane 无 e2e 任务）；未做真机截图验收。

## 需要主会话裁决的事项

1. **clippy 门禁**：是否由你或对应 lane 修 `shelf.rs:2352/2386` 的 `too_many_arguments` 与 core 的两条？这两处在我的允许文件内（shelf.rs）但属书海 lane 代码，我没有顺手改。
2. **core-evidence 字段落地**：请把上面的 `CompanionEvidence` 形状派给 core-ai lane；落地后我这条 lane 需要一次小改（接数据源 + 越界校验 + 渲染测试）。
3. **续读切片进度条**：是否也统一成「书脊色标 + 文字」？我按最小改动保留了现状。
4. **合并注意**：`crates/core/src/model.rs` 只加了两处（字段 + Default 行，1152–1154 / 1217），`crates/desktop/src/app/themes_view.rs` 只加了一行（Spaces 分支），与 core-data lane 的 `State` 改动按行合并即可。
