# 01　隐私锁与敏感数据隔离

**上游**　仅依赖初始化。启动前重核 [总计划](MASTER_PLAN.md) 的现场与隔离条件，读 [D §5、§8 第 27、28、32 项](../../DESIGN.md) 和 [R17–18、148–160](../POST_DEV_AUDIT_REPORT.md)。以下是待执行方案。

**样本与顺序**　用隔离库生成只存在于手账正文、标题、批注、草稿的不同唯一标记，另置一条允许展示的跨书划线和一个同词命中。解锁选文 → 回响，先证明手账确实命中并保留纸条 → `Ctrl+K` 按命令名上锁。记录锁前、锁定瞬间、迟到回调后及解锁后四个状态。另验空库。

## P0-01

- **原证据**　R17、158–159。锁态调用无口令完整备份，解包 `snapshot.json` 命中 `AUDIT_UNDO_1213`。恢复可发起来自静态路径，未证明已写库。`modals.rs:1156`、`features.rs:1893–1922,1960–1977,5048–5057`、`core/diagnostics.rs:252–264`、`core/sync.rs:101–107`。
- **调整范围**　同步与备份页、命令面板、文件选择回调、实际快照读写与恢复提交。锁定取消未提交任务，保留原包格式和加密规则。同步及诊断不得在界面或报告暴露内容。
- **反例与验收**　分别测已锁启动、选文件期间上锁、准备提交时上锁、锁后解锁再返回旧回调。锁态即使有测试口令也拒绝整包导出与恢复，输出目录无新包或临时明文，已有目标文件不变，库的 ID、内容与计数不变。若产生包即记失败并解包查标记。预置仅在恢复包中的独有记录，确认锁态未导入。要求加密却无口令时必须中止。
- **正例**　解锁后重新发起，分别验证允许的普通包、用临时合成口令加密的包。实际解包或解密后核对标记，密文不可直接检出，错口令不改库。旧包恢复到独立新库，保留新笔记并重启核对。另打开实际导出文件验证锁态手账 Markdown、Vault 被拦，单书 Markdown 无手账、Notion CSV 仅书目，解锁后正常导出。

## P0-02

- **原证据**　R18 静态追踪。命中后从命令面板上锁，纸条仍持有标题、日期、原句和批注。新查询先取 12 条再过滤。`actions.rs:353–365,394`、`modals.rs:1326,1407–1421`、`mod.rs:2123–2134`、`features.rs:1454–1460`、`mood_journal.rs:143–154`、`reader.rs:1680–1759,1773`。
- **调整范围**　查询源、候选排序与限量、缓存失效、已开视图与可访问树、待处理查询和模型结果、跳转和写入前复查。覆盖收藏、搜索、删除、回书、明信片、书摘卡、票根、电台存入与导出旁路。02 承接票根细节，03 承接请求范围。
- **反例与验收**　重复开头的先命中后上锁路径，阻塞另一查询与本地模拟回复至锁后再释放，另测锁后重新查询与旧控件激活。核对底层查询在限量前排除手账，用超过 12 条高分手账检验合法划线仍能召回。敏感缓存、可见文本、数量、读屏树、剪贴与跳转均无泄漏，迟到结果不显示也不写回。解锁不复活旧回调，原草稿可续写，新查询可重新命中。

**交接**　逐号附锁态时序、查询候选来源、回调结果、界面与读屏快照、目录差异、解包文件清单和标记命中表、恢复前后摘要。标明真实入口和核心 API 各自覆盖面。更新跟踪行，将锁检查点与隔离样本说明交 02、03、06。

---

## 2026-12-14 · 第 1 轮实施与取证（P0-01、P0-02）

- **现场与工作区**：`E:\reading_light`，`main`，HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（未提交、未暂存、未重置）。原有 ` M web/dist/radio.js`、`?? docs/POST_DEV_AUDIT_REPORT.md`、`target/cold-eye-1213/`、`target/smoke-check/artifacts/` 均保持原状未改动；未读取 `.env.local` 或真实用户书库/密钥。
- **缺陷范围**：`P0-01`、`P0-02`（自测全部通过，待独立只读 Agent 复核，跟踪表标 `FIXED_PENDING_VERIFICATION`）。
- **改动文件（13 个源码/测试文件）**：
  - 核心与 FFI：`crates/core/src/diagnostics.rs`、`crates/core/src/exporter.rs`、`crates/core/src/db.rs`、`crates/core/src/store.rs`、`crates/mobile-ffi/src/lib.rs`
  - 桌面端：`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/actions.rs`、`crates/desktop/src/app/features.rs`、`crates/desktop/src/app/modals.rs`、`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/reader.rs`、`crates/desktop/src/app/radio_view.rs`、`crates/desktop/src/app/tests.rs`
- **隔离样本**：全部使用 `tempfile::tempdir()` 与内置公版书（`taohuayuan`、`chibi-sushi`）及合成唯一标记（`JRN_BODY_MARKER_01` / `S01_JRN_BODY_UNIQUE_A71` / `S01_JRN_REPLY_UNIQUE_B82` / `S01_JRN_DRAFT_UNIQUE_C93` / `S01_HL_ALLOWED_UNIQUE_D04` / `S01_RESTORE_ONLY_UNIQUE_E15` / `P002_JRN_BODY_ONLY_91` / `P002_JRN_REPLY_ONLY_92` / `P002_JRN_DRAFT_ONLY_93` / `P002_HL_CROSSBOOK_ALLOWED_94`），同词 `星河落松林` 置入 14–15 条高分手账与 1 条跨书合法划线；另建独立空库与独立恢复目标库，使用 `e2ee::generate_recovery_passphrase()` 生成临时合成口令。
- **独立取证目录**：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/`

### 缺陷修复前反例复现 vs 修复后结果

| 缺陷 | 入口与步骤 | 预期 | 修复前实测（`repro-before.log`） | 修复后实测（`repro-after.log` & 单测/GPUI） |
|---|---|---|---|---|
| **P0-01** | 核心 API `Store::export_full_backup` / `Store::restore_backup`（锁态、无口令与有合成口令）；桌面 `Settings → SyncBackup`、`Ctrl+K` 命令面板 `ExportFullBackup`、`ImportFullBackup` 及文件对话框提交回调（已锁启动、选文件期间上锁、准备提交时上锁、锁后解锁再返回旧回调）；`e2ee_enabled=true` 无口令导出；解锁后普通包/加密包解包解密与独立新库恢复重启核对；锁态/解锁态手账 MD、Obsidian Vault、单书 MD、Notion CSV 实际落盘文件检查 | 锁态全部拒绝整包备份/恢复与手账 MD/Vault 导出，输出目录无新包或临时明文，已有目标文件与库 ID/内容/计数不变；开启 E2EE 无口令中止；锁后解锁不复活旧回调；单书 MD 锁态不含手账，Notion CSV 仅含书目；解锁后普通/加密包与各类导出正常并可无损恢复重启 | `export_full_backup(locked, None) = true`，解包 `snapshot.json` 命中 `JRN_BODY_MARKER_01`；`restore_backup(locked, None) = true`，`journal_count 15 -> 16` 且导入 `RESTORE_ONLY_MARKER_01` | `repro-after.log`: `export_full_backup(locked, None) = false`，`restore_backup(locked, None) = false`（`15 -> 15`，`imported=false`）。`diagnostics::tests::privacy_lock_blocks_full_backup_export_restore_and_requires_passphrase_when_e2ee_enabled` 与 `stage01_p0_01_full_backup_restore_and_exports_enforce_privacy_lock_across_all_timings` 覆盖全部 4 类锁时序、E2EE 无口令中止、已有哨兵文件未改、密文不含明文标记、错口令不改库、独立新库恢复重启及 4 类 Markdown/CSV 落盘核对，全部通过 |
| **P0-02** | 解锁阅读 `book2` 选文触发 `BridgeEvent::Echo` 命中手账并渲染 `echo-memory-hit` → 阻塞本地模拟 `echo_ai_rx` / `mood_rx` / `completion_letter_rx` → `Ctrl+K` 按命令名 `privacy` 执行 `ToggleJournalLock` 上锁 → 校验锁定瞬间、迟到回调释放后、锁后重新 `BridgeEvent::Echo`（14–15 条高分手账压测 `LIMIT 12`）、旧控件/各旁路（收藏、搜索、删除、清空、回书、明信片、书摘卡、票根、电台存入、同步回写锁态）及解锁后与空库 | 锁前命中手账并渲染；锁定瞬间递增 `journal_lock_epoch`，立即清空 `echo_memories`/`echo`/`mood_reply`/`mood_unsaved`、关闭 `echo` 抽屉与完读/手账确认/手账书摘卡弹窗并从渲染/可访问树移除；迟到结果不显示不写回；同步完成不覆盖锁态；底层 SQLite FTS5 在 `LIMIT` 前排除 `kind != 'journal'` 与同书划线，>12 条手账不饿死合法跨书划线；解锁不复活旧回调，原草稿 `mood_input` 可续写，新查询可重新命中；空库同样遮罩隔离 | `recall_related_memories(locked, limit=12): total=12, journal_hits=12, allowed_highlight_hits=0`；`search_memories(locked, limit=12): total=12, journal_hits=12`；桌面原实现锁后未清 `echo_memories` 且未关 `echo` 抽屉、`Favorite`/`DeleteEntry`/`ClearJournal`/`SubmitMood`/`RadioSaveLineToJournal`/完读票根入口及同步完成回写均存在绕锁风险 | `repro-after.log`: `recall_related_memories(locked, limit=12): total=1, journal_hits=0, allowed_highlight_hits=1`；`search_memories(locked, limit=12): total=1, journal_hits=0`。`store::tests::privacy_lock_filters_fts5_before_limit_and_blocks_journal_writes`、`mobile_ffi_respects_journal_privacy_lock_for_search_rediscovery_and_writes` 与 `stage01_p0_02_echo_drawer_recall_cache_late_callbacks_and_all_bypasses_respect_lock` 覆盖 4 状态、>12 条高分手账召回、迟到回调、全部旁路、解锁草稿续写与空库，全部通过 |

### 命令执行记录与失败轮次

1. **基线核验**：
   - `cargo test -p glow-core diagnostics::tests -- --nocapture` → 退出码 `0`（4 passed），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/baseline-core-diagnostics.log`
   - `cargo build -p glow-core; cargo test -p glow-reading --features ui-test phase1_secrets_no_toast_leak_privacy_lock_sealed_and_radio_delete_confirmed -- --nocapture` → 退出码 `0`（1 passed），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/baseline-desktop-privacy-test.log`
   - 修复前独立探针 `repro_before.rs`（链接 `glow-core`）→ 退出码 `0`（成功复现 P0-01 与 P0-02 全部反例），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/repro-before.log`
2. **失败轮次记录（未删改生产断言）**：
   - 失败轮次 1：首次编译新增桌面测试 `stage01_p0_01_*` / `stage01_p0_02_*` 退出码 `101`（测试代码中 `SettingsTab::Sync` 应为 `SettingsTab::SyncBackup`、`resolve_memory_jump_target` 需 `pub(super)`、`SyncOutcome` 测试字面量字段名补全）。修正后编译通过。
   - 失败轮次 2：首次运行 85 项桌面 GPUI 测试退出码 `101`（84 passed, 1 failed：`stage01_p0_02_*` 锁前断言 `echo-memory-hit` 可见失败，因无头 `gpui::test` 调用 `Action::Open` 会尝试创建真实 WebView2 导致未进入 `Page::Reader`）。参照同文件 `slice3b_*` 既有模式改为无头设置 `active_book`/`page = Page::Reader`/`opened = true` 后重跑通过。
3. **最终通过验证**：
   - `cargo test -p glow-core` → 退出码 `0`（**72 passed, 0 failed**，含桥接 v1 `generated_typescript_bindings_are_up_to_date` 与新增 P0-01/P0-02 核心单测），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-core.log`
   - `cargo test -p glow-mobile-ffi` → 退出码 `0`（**5 passed, 0 failed**，含移动 C-ABI 锁态检索/明信片/写入拦截测试），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-mobile-ffi.log`
   - `cargo test -p glow-reading --features ui-test` → 退出码 `0`（**85 passed, 0 failed**，含 `stage01_p0_01_*` 与 `stage01_p0_02_*`），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-desktop-ui.log`
   - `cargo test -p glow-e2e` → 退出码 `0`（**20 passed, 0 failed**：`ai_spoiler_e2e` 2、`lifecycle_restart_e2e` 5、`radio_bridge_e2e` 5、`sync_e2ee_e2e` 4、`tts_opds_rss_e2e` 4），日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-e2e.log`
   - 修复后独立探针 `repro_before.rs` 重新链接新 `glow-core` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/repro-after.log`
   - `cargo clippy -p glow-core -p glow-mobile-ffi --all-targets -- -D warnings` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/clippy-core-ffi.log`
   - `cargo clippy -p glow-reading --features ui-test --all-targets -- -D warnings` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-01/attempt-1/clippy-desktop.log`

### 覆盖面与未测范围 / 给下游阶段的交接

- **真实入口与核心 API 覆盖面**：已通过核心 API 探针与单测覆盖 `Store::export_full_backup`、`Store::restore_backup`、`Store::record`、`Store::edit_journal`、`Store::complete_book`、`Store::search_memories`、`Store::recall_related_memories_for_book`、`exporter::export_obsidian_vault` 及 `mobile-ffi` 对应 C-ABI；已通过 GPUI 窗口渲染与事件分发覆盖 `Ctrl+K` 命令面板、设置同步备份页、回响抽屉、手账页锁态遮罩与全部异步提交回调（`commit_export_full_backup`、`commit_restore_full_backup`、`commit_export_journal_markdown`、`commit_export_obsidian_vault`、`commit_export_book_markdown`、`commit_save_ticket_png`、`commit_save_quote_card_png`、`finish_ai_passage`、`finish_mood`、`sync_rx`）。
- **未测范围**：未在带系统原生 `rfd::AsyncFileDialog` 弹窗的真实交互桌面窗口中手工点选保存对话框（改为通过 `AsyncFileDialog` 回调直接调用的生产 `commit_*` 方法验证全时序）；完整带 WebView2 的原生窗口冒烟留待 04/09 统一验收。
- **交接给 02、03、06 的锁检查点**：
  - `ReadingApp.journal_lock_epoch` 在每次上锁（`invalidate_sensitive_state_on_lock`）单调递增；下游新增的异步回调（02 票根重导/归档、03 AI 段落/前情/图谱回调、06 手账原条目跳转/单条心情回复）均应捕获并在返回/写出前校验 `!self.store.state.journal_locked && self.journal_lock_epoch == expected_epoch`。
  - 核心层 `Store::record`、`Store::edit_journal`、`Store::complete_book`、`Store::export_full_backup`、`Store::restore_backup`、`exporter::export_obsidian_vault` 已内建锁拦截，SQLite FTS5 查询已通过 `search_memories_filtered` / `recall_related_memories_filtered` 在 `LIMIT` 前下推 `kind != 'journal'`。


### 独立只读复核记录（阶段 01 · 第 1 轮 · PASS · 2026-12-14 01:11:08）
- **结论**：`PASS`（独立只读 Agent 复核，未修改任何源码）
- **核验生产路径**：crates/core/src/db.rs、crates/core/src/diagnostics.rs、crates/core/src/exporter.rs、crates/core/src/store.rs、crates/mobile-ffi/src/lib.rs、crates/desktop/src/app/mod.rs、crates/desktop/src/app/actions.rs、crates/desktop/src/app/features.rs、crates/desktop/src/app/modals.rs、crates/desktop/src/app/mood_journal.rs、crates/desktop/src/app/reader.rs、crates/desktop/src/app/radio_view.rs、crates/desktop/src/app/tests.rs、docs/remediation/01_PRIVACY.md、docs/remediation/TRACKER.md、docs/remediation/DECISIONS.md、docs/remediation/HANDOFF.md
- **核验运行证据**：docs/remediation/01_PRIVACY.md (lines 1-65)、docs/remediation/TRACKER.md (lines 1-51)、docs/remediation/DECISIONS.md (lines 1-11)、docs/remediation/HANDOFF.md (lines 1-9)、docs/remediation/MASTER_PLAN.md (lines 1-52)、DESIGN.md (§5, §7, §8 items 27/28/32)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/repro_before.rs、target/remediation-evidence/20261214-004844/stage-01/attempt-1/repro-before.log (P0-01 locked backup/restore leaked & imported; P0-02 limit=12 starvation: journal_hits=12, allowed_highlight_hits=0)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/repro-after.log (P0-01 rejected false/15->15/imported=false; P0-02 journal_hits=0, allowed_highlight_hits=1)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-core.log (72 passed, 0 failed; includes bridge v1 generated_typescript_bindings_are_up_to_date and new P0-01/P0-02 core tests)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-mobile-ffi.log (5 passed, 0 failed; includes mobile_ffi_respects_journal_privacy_lock_for_search_rediscovery_and_writes)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-desktop-ui.log (85 passed, 0 failed; includes stage01_p0_01 and stage01_p0_02 GPUI tests)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/test-e2e.log (20 passed, 0 failed across all 5 e2e suites)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/clippy-core-ffi.log (0 warnings, 0 errors)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/clippy-desktop.log (0 warnings, 0 errors)、target/remediation-evidence/20261214-004844/stage-01/attempt-1/baseline-core-diagnostics.log & baseline-desktop-privacy-test.log、git diff across all 13 modified Rust source/test files + timestamp ordering verification confirming all test/clippy/repro-after logs post-date final source edits and tests.rs has +769/-0 lines (zero removed/relaxed assertions)、git diff verification confirming bridge.rs, model.rs, sync.rs, web/src/bridge.generated.ts are untouched and staging area is clean
- **未决风险/备注**：Native OS rfd::AsyncFileDialog modal click-through was verified through production commit_* async callback entry points rather than live OS file-picker UI automation; full WebView2 native window smoke remains scheduled for stages 04 and 09.；render_sanitized_diagnostics_json still includes aggregate integer counts (journal_entries / fts_indexed_count) while exposing zero journal content, titles, notes, or secrets; desktop health UI pills and notices already mask those counts while locked.；Downstream stages 02 (P0-08 completion ticket fidelity/reopen), 03 (AI spoiler scope), and 06 (P0-09 original journal entry jump) must continue honoring ReadingApp.journal_lock_epoch as documented in HANDOFF.md and DECISIONS.md.

---

## 2026-12-15 · 第 2 轮实施与取证（N-01：锁态单书导出仍含完读信）

- **来源**：阶段 10 第 1 轮独立终审退回项 N-01（责任阶段 01，会签 06）。终审指出 `crates/core/src/exporter.rs:100–105` 无条件渲染 `book.finish_letter`、`crates/desktop/src/app/features.rs:420–451` 锁态仅置空手账切片；完读信源自票根流程并镜像于 `entry.echo.reply`；DESIGN §5（D180）明令禁止经「票根 / 导出」绕过隐私锁，而 DECISIONS「单书 Markdown 不含手账」未覆盖 `finish_letter` 归属；`tests.rs:5371–5376` 夹具未设 `finish_letter`，该分支无锁态反例。
- **裁决**：`finish_letter` **属锁保护范围**（理由与边界见 [DECISIONS.md](DECISIONS.md) 新增行）。
- **改动文件（3 个）**：
  - `crates/core/src/exporter.rs`：新增 `BookMarkdownScope { Unlocked, JournalLocked }` 与 `render_book_markdown_scoped(book, journal, scope)`；`JournalLocked` 下**整段省略** `## 完读纪念信`（不输出标题与正文）并忽略手账切片；原 `render_book_markdown` 保留为 `Unlocked` 包装（Obsidian Vault 导出已有 `ensure!(!journal_locked)` 前置拦截，行为不变）。
  - `crates/desktop/src/app/features.rs::commit_export_book_markdown`：按当前 `self.store.state.journal_locked` 选择作用域，不再只置空手账切片。
  - `crates/desktop/src/app/tests.rs`：新增隔离测试 `stage01_n01_locked_book_markdown_export_omits_finish_letter_and_unlocked_export_keeps_it`；并为既有 `stage01_p0_01_full_backup_restore_and_exports_enforce_privacy_lock_across_all_timings` 补 `finish_letter` 夹具（含镜像 `ticket.echo.reply` 断言）与锁态 / 解锁双向断言。
- **测试与反例 / 正例**：
  - 核心 `exporter::tests::stage01_n01_locked_book_markdown_omits_finish_letter_while_unlocked_export_keeps_it`：含信夹具 → 锁态渲染无信件正文 / 无 `完读纪念信` / 无 `关联手账与回响` / 无票根编号，仍保留读者划线、批注与 frontmatter（含 `finished_at`）→ 解锁渲染含信件与关联手账 → `render_book_markdown` 等价于 `Unlocked` → 锁态 Vault 仍被拒且不建目录、解锁 Vault 保留信件 → 渲染不改写持久化字段。
  - 桌面 `stage01_n01_*`：经生产 `commit_export_book_markdown` 落盘实测——锁态文件不含信件与手账、含读者划线；解锁后含 `## 完读纪念信` 与信件；再次上锁后重新导出仍无信（无缓存泄漏）；持久化 `finish_letter` 与 `ticket.echo.reply` 未被改写。
  - 既有 `stage01_p0_01_*` 补强后仍全绿（锁态单书 MD 新增 `!contains(FINISH_LETTER_MARKER)`、`!contains("完读纪念信")`、`!contains("关联手账与回响")`；解锁正例新增 `contains("## 完读纪念信")`、`contains(FINISH_LETTER_MARKER)`）。
- **独立 A/B 探针**：`target/remediation-evidence/20261214-004844/stage-01/attempt-2/probe_n01.rs`（链接 `glow-core`）证明**修复前锁态导出路径**（空手账切片 + 无条件渲染）`contains_letter = true`、`contains_letter_heading = true`；修复后锁态 `false / false / 无关联手账段 / 保留读者划线`，解锁正例 `true`，持久化字段完好（`probe-n01.log`）。
- **运行记录（隔离干净 Windows 副本，HEAD `bd21df3`）**：
  - `cargo test -p glow-core --locked exporter:: -- --nocapture` → 退出 `0`，3 passed（`test-core-n01.log`）；
  - `cargo test -p glow-reading --features ui-test --locked stage01 -- --nocapture` → 退出 `0`，3 passed（`test-desktop-ui-n01.log`）；
  - 全链 `task test:all`（Run 4）退出 `0`：`glow-core` 98/98、`glow-mobile-ffi` 5/5、`glow-e2e` 20/20、`glow-reading ui-test` 106/106、Playwright 43/43（`stage-09/attempt-2/task-test-all-run4-{full,summary}.log`）。
- **未测范围**：真实 OS 文件选择弹窗的手工点选仍以生产 `commit_*` 回调直接调用验证（与第 1 轮一致），未做 UI 自动化点选；真实外部服务维持「未测」。
- **证据目录**：`target/remediation-evidence/20261214-004844/stage-01/attempt-2/`（`README.md`、`test-core-n01.log`、`test-desktop-ui-n01.log`、`probe_n01.rs`、`probe_n01.exe`、`probe-n01.log`）。
