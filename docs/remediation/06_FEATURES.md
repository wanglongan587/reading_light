# 06　手账、批注与真实入口

**上游**　01 锁态、02 原 ID 与旧票、03 单次授权和回调、04 CFI、05 纸条布局。对照 [R25–29、42–43 和附录](../POST_DEV_AUDIT_REPORT.md)、[D §2.3、§3.3、§4、§5、§8](../../DESIGN.md)、[T §2–4](../UI_TRIAGE_CONTRACT.md)。从已挂载页面、菜单、命令、键盘、指针与触控重走，另记间接调用和自动处理。

## P0-09

- **原证据**　R25 静态。纯手账“查看原条目”只切页，票根筛选可隐藏目标。`reader.rs:1766–1782`、`actions.rs:725–802`、`mood_journal.rs:1283–1316,1521,1761–1763`。
- **调整与验收**　携带 `entry_id`，验锁后临时解除冲突筛选并滚动、展开、聚焦。用同文异 ID、无书位置、已删、跳转前上锁做反例。准确命中原条，失效可说明并返回，无假跳转或泄漏。返回还原筛选、滚动和书页锚点，有 CFI 的跨书划线仍可回原书。

## P0-10

- **原证据**　R26 静态。`ToggleThemePopover` 无生产启动者，`CloseThemePopover` 只在未挂载子树。`mod.rs:444–446,2587`、`actions.rs:641–642,2222–2231`、`modals.rs:2990,3100,3160`。`sidebar.rs:210` 与 `features.rs:3315–3327,3611–3613` 仍提供快切。
- **调整与验收**　逐项比较旧浮层和菜单氛围、偏好画廊、命令快切。验九主题、私藏、昼夜、设置跳转、键盘关闭、焦点恢复与重启。缺行为先接通。只有证实等价才可正式合并或退役旧动作，保留原名、替代路径、理由及新断言，禁止仅移除声明求通过。

## P0-11

- **原证据**　R27 静态。`TypeSize`、`TypeLeading`、`TypeWidth`、`AudioVolume` 脱离生产树，`smoke.rs:310,488,574` 直接发动作。`actions.rs:1088–1120,2105–2116` 对照 `reader.rs:821,842,863,1505,1535,1565`、`features.rs:3550`、`theme_meta.rs:651–723,906` 的滑块写值。
- **调整与验收**　每个动作分别比较所有宽窄入口的点按、拖动、方向键步进、步长、两端钳制、默认和重置、实时效果、持久化、撤回与读屏值。覆盖字号 16–32、行距 1.5–2.2、版心 540–820、旧档越界值与总音量对六轨的实际影响。排版锚点稳定。缺失则复用或接回，完整等价方可说明退役。冒烟通过真实控件验证，直接分派仅作单元证据。

## P0-12

- **原证据**　R28 静态与 `S/prism-mood.png` 模拟记录。保存清稿后无请求键，未选心情仍带初始“疲惫”。`mod.rs:1089`、`mood_journal.rs:1145–1161,1203–1231,1787–1850`、`actions.rs:1519–1549,2327–2339`。
- **调整与验收**　未选、显式选择、连续写两条分别保存，保存零请求，未选值为空。展开已存条目，解锁后确认本条范围才发。回环服务比对载荷、取消、超时、重试、切条、删条和上锁后迟到返回。只回填原 ID 一次，其他记录与新草稿不变，重开一致。

## P0-13

- **原证据**　R29 静态。`reader.rs:1418–1446` → `actions.rs:1351–1361` 单击直接永久删除含批注划线。
- **调整与验收**　先从未划线原句保存批注，再对已有四色划线追加，验证按范围复用、并发草稿与失败仅重试未完成步骤。重开后区分单独删除批注、确认删除整条及关联批注。确认展示原文和影响范围，取消或 Esc 不变，确认一次才更新存储、Web 墨痕与同步。重开、回跳、改色、写入失败回滚同验，已追加的手账草稿不追改。

## P1-07

- **原证据**　R42。无划线的收藏旧票可在明信片露出 `NO.0001`，FTS 可召回 demo 回复，Markdown 和 Vault 重现模板及配诗。`core/store.rs:843,862,870`、`core/db.rs:360–375`、`core/exporter.rs:249–259`、`theme_meta.rs:293–299,1478–1489`、`mood_journal.rs:560,640–644`、`reader.rs:1680–1759`。
- **调整与验收**　先辨票根和来源，统一检索、历史、明信片、复制、卡片、命令、通知、文件名、可读导出与两路 PNG。用“月”、显式心情、旧 demo、来源不明、真实书中诗文、含编号的用户文字和标签对照。系统号与模板不露出或污染匹配，真实摘录、用户引用、明确授权回复和旧信保留。重建索引再验，原始字段、旧包与恢复不变。

## P1-08

- **原证据**　R43 分支推演。`actions.rs:358–362` 将错误化为空集合，`reader.rs:1785–1806` 误显首次相遇。
- **调整与验收**　隔离副本注入 FTS 失败，再恢复并离线重试。分别断言失败可重试、成功零命中、成功有命中，三态都能批注。排除本书、同摘录、模板与无实义单字，最多一条真实结果。锁定或换选区后不回填旧重试。

**交接**　附各号真实操作链、输入方式、前后数据、失败及重开证据。向 07、09 移交六个旧动作逐名对照与判定，记清仍待决定项。禁止恢复装饰宠物、添加占位按钮或把测试直调算作生产入口。宠物残留归 08。

---

## 实施与验收记录 · 2026-12-14（第 1 轮）

- **日期与现场**　`2026-12-14`，仓库 `E:\reading_light`，分支 `main`，HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（未提交、未暂存）。保护文件核对：`docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）、`web/dist/radio.js`（SHA-256 `EE01D1E1A2C1CF4D3E4184C4BFC7580A46335532FA6687E15F02CC06E1B45F6E`）、`web/src/bridge.generated.ts`（SHA-256 `A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`）、`crates/core/src/bridge.rs`、`crates/core/src/model.rs` 及历史只读目录 `target/cold-eye-1213/`、`target/smoke-check/artifacts/` 均未改动。
- **隔离运行环境**　`CARGO_TARGET_DIR=e:\reading_light\target\remediation-build-06`、`GLOW_ENV_FILE` 指向不存在隔离文件、清空 `OPENAI_API_KEY`，所有数据/产物目录均位于 `target/remediation-evidence/20261214-004844/stage-06/attempt-1/` 与 `tempfile::tempdir()`，AI 回环验证使用本地 `127.0.0.1:0` 临时服务器，未读写 `.env.local`、真实书库或密钥。
- **负责缺陷**　`P0-09`、`P0-10`、`P0-11`、`P0-12`、`P0-13`、`P1-07`、`P1-08`。
- **本阶段改动文件**
  - Core：`crates/core/src/echo.rs`、`crates/core/src/db.rs`、`crates/core/src/exporter.rs`、`crates/core/src/mood.rs`、`crates/core/src/store.rs`
  - Desktop：`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/actions.rs`、`crates/desktop/src/app/reader.rs`、`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/modals.rs`、`crates/desktop/src/app/features.rs`、`crates/desktop/src/app/theme_meta.rs`、`crates/desktop/src/app/sidebar.rs`、`crates/desktop/src/app/smoke.rs`、`crates/desktop/src/app/tests.rs`

### 六个原动作逐名对照与判定（移交 07 / 09）

| 原 Action | 原状（R26–27） | 本轮逐项核对与处理 | 最终判定与生产入口 |
|---|---|---|---|
| `ToggleThemePopover` | 无生产启动者，旧 `theme_switcher_modal` 缺昼夜随动 | 逐项比对九套官方主题、`我的私藏`（含 20+ 自定义主题 1024×720 滚动）、昼夜随动、打开空间设置、背景遮罩阻断、`Esc` 关闭、触发点/输入焦点恢复与重启持久化；补全 `soundscape_mixer_modal` 独立滚动容器 `soundscape-mixer-scroll` 与 `modal_return_focus` + `mixer_trigger_focus` | **正式合并并退役**；替代路径：`sidebar.rs` `mixer-trigger` → `ToggleMixer` + `AmbientPopoverTab(1)`（阅读空间）、`Page::Themes` 偏好画廊、`Ctrl+K` `PickTheme(0..9)` |
| `CloseThemePopover` | 困在未挂载的旧 `theme_switcher_modal` | 同上，合并至 `soundscape_mixer_modal` 的关闭键、遮罩点击与 `Esc` 焦回 | **正式合并并退役**；替代路径：`Action::CloseMixer` 与 `handle_escape` |
| `TypeSize(i8)` | 脱离生产树；范围 `14..36` 违反 D97 | 统一范围至 `16..=32`（步长 `1.0`），旧档越界安全钳制不报错；宽窄两处真实滑块（`reader-slider-size`、`compact-slider-size`）键盘方向键与 GPUI `Previous`/`Next` 动作直接复用 `Action::TypeSize(±1)`，点击/拖动同源写值；`smoke.rs` 改由真实聚焦滑块触发 | **保留并接回生产界面**；生产入口：宽窗 `drawer_type` `reader-slider-size`、窄窗 `compact_typography_sheet` `compact-slider-size` |
| `TypeLeading(i8)` | 脱离生产树；范围 `1.3..2.6` 违反 D97 | 统一范围至 `1.5..=2.2`（步长 `0.1`），旧档越界安全钳制；宽窄真实滑块键盘与 `Previous`/`Next` 复用 `Action::TypeLeading(±1)` | **保留并接回生产界面**；生产入口：`reader-slider-leading`、`compact-slider-leading` |
| `TypeWidth(i16)` | 脱离生产树；范围 `400..1100` 且步长 `40` 与滑块 `20` 不一致 | 统一范围至 `540..=820`（步长 `20`，可精确命中 `540/680/720/820`），旧档越界安全钳制；宽窄真实滑块键盘与 `Previous`/`Next` 复用 `Action::TypeWidth(±1)` | **保留并接回生产界面**；生产入口：`reader-slider-width`、`compact-slider-width` |
| `AudioVolume(i8)` | 脱离生产树 | 统一范围 `0.05..=1.0`（步长 `0.05`），混音台真实总音量滑块 `mix-slider-master` 键盘与 `Previous`/`Next` 复用 `Action::AudioVolume(±1)`，同步驱动六轨混音输出 `Sink::set_volume` 并持久化 | **保留并接回生产界面**；生产入口：`soundscape_mixer_modal` `mix-slider-master` |

新增桌面 Action（桥接 v1 严格冻结未改）：`OpenJournalEntry(String)`、`ReturnFromJournalEntry`、`RetryEchoMemoryLookup`、`OpenJournalEntryAiPreview(String)`、`CloseJournalEntryAiPreview`、`ConfirmJournalEntryAiReply(String)`、`CancelJournalEntryAiReply`、`ClearHighlightNote(String)`。

### 逐缺陷核验摘要（隔离样本 / 入口 / 预期与实际）

1. **P0-09（查看原条目）**：合成双条同文异 ID 纯手账 + 票根 + 跨书带 CFI 划线；在手账切至冲突筛选 `JournalFilter::Ticket` 与不匹配搜索词并设置非零滚动偏移后，从书页回响点击 `echo-memory-jump` → `OpenJournalEntry(newer_id)` 临时解除冲突筛选/搜索、精准展开并聚焦目标 ID（同文旧 ID 未误展开），显示 `journal-return-banner`；点击 `journal-return-btn` 恢复原 `Ticket` 筛选、搜索词、滚动偏移与书页锚点 CFI。反例：跳转前上锁拒绝跳转零泄漏、已删 ID 给出说明无假跳、跨书划线仍走「回到原书」`OpenAt`。
2. **P0-10（主题快切合并与等价）**：`sidebar.rs` `mixer-trigger` → `soundscape-mixer-dialog` → `ambient-tab-spaces`，逐项验证 9 套官方主题 + 1–20 套私藏主题（1024×720 视口内 `soundscape-mixer-scroll` 滚动无溢出）、`daylight-auto-pill` 昼夜随动、`OpenSettingsTab(Spaces)`、遮罩阻断点击穿透/滚轮/右键、`Esc` 关闭并恢复聚焦到 `mixer-trigger`（及键盘唤起时恢复至 `shelf_search`）与重启持久化。
3. **P0-11（四个调节动作与真实控件）**：合成旧 v2.1 越界存档（`14.0/1.3/420` 与 `36.0/2.6/1080`）验证无损加载并钳制至 D97（`16..=32`、`1.5..=2.2`、`540..=820`）；宽窗 `reader-slider-*`、窄窗 `compact-slider-*`、混音台 `mix-slider-master` 均实测点击/拖动、方向键/Home/End/`Previous`/`Next` 步进、两端钳制、六轨总音量与重启一致；原生冒烟 `1280×820` 与 `1024×720` 改经真实聚焦滑块（step `137`/`54`/`160`）完成重排并通过 `GLOW_SMOKE_OK`（`state.json` 记录 `reader_font_size: 22.0`）。
4. **P0-12（空默认心情与存后单条心情 AI 回复）**：初始 `mood == ""`（非 `"疲惫"`）；在未选心情与显式选 `"希望"` 下连续保存两条随笔均零 HTTP 请求、未选落盘 `mood: null`、保存后草稿与心情归空；展开已存条目点 `journal-entry-ask-ai-*` 仅展示 `journal-entry-ai-scope-preview`（零请求），取消零请求，确认后经本地 `127.0.0.1:0` 回环实测请求体仅含该条正文与 `selected_mood: ""` / `"希望"`（不含 `"疲惫"`、他条或新草稿），仅回填原 ID 一次且重开一致；实测 HTTP 500 错误内联重试成功，取消/删条/上锁后迟到回复均被丢弃；原生冒烟落盘手账 `mood: null`。
5. **P0-13（批注两步重试、独立删批注与划线删除确认）**：打开回响本身不建划线；未划线原句保存批注新建 `amber` 划线并追加手账草稿不覆盖原稿且零 Toast；改色 `sage` 后同范围再加批注复用原 ID/颜色换行追加；模拟第一步已成第二步待追加后重试仅执行第二步不重复追加批注；划线抽屉区分「删除批注」(`ClearHighlightNote`，保划线与墨色) 与「删除」(`DeleteHighlight`，弹 `confirm-modal-dialog` 展示原文与关联批注影响范围)；取消/`Esc` 不变，写入失败原子回滚，确认一次删除并下发 `Unhighlight`、记录同步墓碑且两端合并生效、不追改手账草稿。
6. **P1-07（票根编号与 demo 模板/配诗统一过滤）**：在 `core/echo.rs` 建统一来源判定，同步覆盖 `core/db.rs`（入库与 FTS 重建）、`core/exporter.rs`（单书 Markdown 与 Obsidian Vault）、`theme_meta.rs`（`daily_rediscovery` 明信片与 `format_journal_markdown`）、`mood_journal.rs` 与 `reader.rs`；无划线收藏旧票在明信片/FTS/导出均不露 `NO.0001`；`echo::respond("月", Some("疲惫"))` 模板回复与古诗不入 FTS/明信片/导出/卡片；用户手写 `NO.0001`、`#tag`、真诗、明确授权回复与真实旧信均完整保留，底层 `completion_ticket_no` 与旧档字段零改写。
7. **P1-08（FTS 故障三态与离线重试）**：在隔离 SQLite 副本执行真实 `DROP TABLE memory_fts` 故障注入，选文进入 `EchoMemoryLookupState::Failed`（渲染 `echo-memory-error` 与 `echo-memory-retry`，不伪报 `echo-first-encounter`），批注仍可用；经生产 `Action::RepairDatabase` 重建 FTS 后点击 `echo-memory-retry` 恢复命中至多 1 条真实记忆（排除本书、同摘录、模板与无实义单字）；无重合文本进入 `ZeroHits`；切换选区或上锁后旧代次重试严格丢弃。

### 旧测试冲突裁决与失败轨迹

- **`exporter::tests::exports_obsidian_vault_and_notion_csv_with_frontmatter_and_callouts`**：旧断言 `assert!(book_md.contains("完读纪念信 · 票根 NO.0001"))` 与 D186（仅隐藏系统生成编号）冲突。失败轨迹已归档 `before/core-conflict-trail.log`（`EXIT=101`），更新为断言隐藏 `NO.0001`/`ticket_no:` 并保留 `## 完读纪念信`、真实信件与底层 `completion_ticket_no == Some(1)`，另增 `stage06_p1_07_exports_*` 正反例。
- **`tests.rs` 中 3 处 `ToggleThemePopover`/`CloseThemePopover`/`is_theme_popover_open`**：随 P0-10 正式合并退役旧浮层，编译失败轨迹已归档 `before/desktop-conflict-trail.log`（`EXIT=101`），迁移至统一 `ToggleMixer` + `AmbientPopoverTab(1)` + `CloseMixer` 并补齐 `stage06_p0_10_*` 完整等价与焦点恢复断言。
- **`reader_can_keep_and_remove_a_highlight_from_the_echo_panel`**：旧断言期望单次 `Action::DeleteHighlight` 即删，与 D168/P0-13 冲突。失败轨迹归档 `before/desktop-runtime-conflict-trail.log`（`EXIT=101`），更新为验证确认弹窗、取消保原、确认删除。
- **`reader_typography_overrides_apply_and_persist`**：旧断言 `Action::TypeWidth(1)` 产出 `760`（旧步长 `40`），与 D97/P0-11 统一滑块步长 `20`（`540..=820` 精确命中 `680`/`720`）冲突。失败轨迹归档 `before/desktop-runtime-conflict-trail.log`（`EXIT=101`），更新为 `740` 并补足宽窄滑块与越界旧档正反例。

### 命令、失败轮次与最终结果

- 失败/冲突留痕轮次：
  1. `cargo test -p glow-core --locked`（更新旧导出断言前）：`EXIT=101`（`before/core-conflict-trail.log`，仅冲突用例失败）；
  2. `cargo test -p glow-reading --features ui-test --locked`（退役旧弹窗迁移前）：`EXIT=101`（`before/desktop-conflict-trail.log`）；
  3. `cargo test -p glow-reading --features ui-test --locked`（运行时旧冲突留痕 + 发现 `soundscape-mixer-dialog` 多余 `.occlude()` 阻断滑块拖动）：`EXIT=101`（`before/desktop-runtime-conflict-trail.log`，随即移除多余 `.occlude()`）；
  4. `stage06_p0_10_and_p0_11` 初跑：捕获 `Store::validate_state` v2.1 下界与 `mixer-trigger` 鼠标按下失焦导致 `Esc` 未回到触发器两处真实问题，补 `mixer_trigger_focus` 后全过；
  5. `clippy` 初跑 2 条 lint（`clone_on_copy`、`type_complexity`）与 `glow-e2e` 未先编 `glow-reading` 二进制，修复后全过。
- 最终通过命令（隔离目录 `target/remediation-evidence/20261214-004844/stage-06/attempt-1/after/`）：
  - `cargo test -p glow-core --locked` → `EXIT=0`（78/78 passed，含 8/8 `bridge` 契约，日志 `after/test-core.log`）
  - `cargo test -p glow-mobile-ffi --locked` → `EXIT=0`（全部通过，日志 `after/test-mobile-ffi.log`）
  - `cargo test -p glow-reading --features ui-test --locked` → `EXIT=0`（97/97 passed，日志 `after/test-desktop-ui.log`）
  - `cargo clippy -p glow-core -p glow-mobile-ffi -p glow-reading --features ui-test --tests --locked -- -D warnings` → `EXIT=0`（零警告，日志 `after/clippy.log`）
  - `cargo build -p glow-reading --locked` + `cargo test -p glow-e2e --locked` → `EXIT=0`（20/20 passed，日志 `after/build-desktop.log`、`after/test-e2e.log`）
  - `cargo build -p glow-reading --features smoke-test --locked` + 隔离实跑 `glow-reading --smoke-test`（`1280×820` 与 `1024×720`）→ 双轮 `EXIT=0`（`GLOW_SMOKE_OK`，日志 `after/build-smoke.log`、`after/smoke-1280.log`、`after/smoke-1024.log`，截图目录 `after/smoke-1280/`、`after/smoke-1024/`）

### 未测范围

- 真实第三方云端 AI 服务（本轮仅用本地 `127.0.0.1` 回环模拟接口校验真实 HTTP 载荷与错误重试，未连外部付费服务）；
- 真机触控屏手势拖动与音频听感曲线（滑块与 6 轨音量由 GPUI 指针/键盘测试及 `soundscape` 音频单测验证）；
- 视觉混色/首屏预算/语言键名（P1-05/06/09/15、P2-01/02）与电台静止帧（P1-10/11/13）分别归阶段 07 与 08。
