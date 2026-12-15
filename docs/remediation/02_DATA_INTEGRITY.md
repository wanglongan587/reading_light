# 02　撤销、同步墓碑与历史票根

**上游**　01 的锁态与回调约束。按 [D137、164–186](../../DESIGN.md) 与 [R19、23–24、146–157](../POST_DEV_AUDIT_REPORT.md) 建两端离线合成库，固定原 ID、时间、来源、关联、收藏、顺序和快照。覆盖旧 JSON、SQLite 重开、本地模拟同步与旧包恢复，不改持久化契约。

## P0-03

- **原证据**　R19、156–157 的存储探针得到 `undo restored=true tombstone=true merged=false`，用原 ID 插回后墓碑仍生效。连续删除共用快照会覆盖。`modals.rs:576–608`、`mood_journal.rs:11–16,57–69,114–139`、`core/store.rs:464–484`、`core/sync.rs:409–418`。原探针未覆盖鼠标路径。
- **调整范围**　确认后按条目独立管理截止时刻、暂时隐藏与撤销，到期一次性提交删除和墓碑。保护并发编辑、失败重试、锁定和重启边界。
- **反例与验收**　从界面连续删 A、B，分别撤销先删项、后删项、两项或均不撤。可控时钟测确认前取消、刚确认、4.999 秒、满 5 秒与过期后。窗口内与另一端合并无提前墓碑，撤销恢复原 ID 及全部属性，双向三向合并、再同步、双端重启后仍在。到期未撤项只删一次且不会复活。插入保存失败、另一端更新、窗口内重启和上锁，核对不丢编辑、不误删、无明文详情，记录临界时刻实际处理顺序。

## P0-07

- **原证据**　R23 静态。更新先插新票，再按书 ID、序号或标题子串清理，可误删异书并留墓碑，第二次保存失败可重复归档。`features.rs:1284–1318`、`core/store.rs:468–473,804–829,839–869`。
- **调整范围**　按稳定书 ID 和原条目 ID 关联并原子更新，保留 `completion_ticket_no`、`next_ticket_no`、`already_archived`。归属无法确定的旧票保留。
- **反例与验收**　两端离线首书同号，标题互含，再测同名异 ID、无关联旧票。合并后仅更新其中一张，注入失败和连点，再合并重开。目标保留原 ID 且仅一份，另一书及不明旧票逐字段不变，无误删墓碑或半写结果。失败可重试。

## P0-08

- **原证据**　R24 静态。重开清空寄语并选末条划线，锁态书卡仍可取 `finish_letter` 并存 PNG，手账重导已有验锁。`features.rs:95–114,1322–1345,1375–1415`、`modals.rs:2290–2342,3408`、`core/store.rs:819–829`。
- **调整范围**　书卡、工具、末页与手账重导共用归属校验。优先读旧票 `echo.quotes.first()`、`echo.reply` 与原完成日期。最近划线只作新票候选。
- **反例与验收**　非末条自选摘录、无划线手写告别、有旧信、归档后新增划线分别重开、更新、重启和重导两路 PNG。逐项核对原句、信、日期、原 ID，空内容禁提交，另存失败不重复归档。锁前打开再锁、锁后重开、润色或另存回调晚到均不可读写、导出或覆盖私密内容。解锁可正常再操作。

**交接**　按号给出双端事件表、可控时间、前后 ID 和墓碑差异、重启与失败注入记录、两条 PNG 证据。交 03 可用的历史边界样本、06 旧票识别与真实信件对照、07 五秒截止语义。

---

## 2026-12-14 · 第 1 轮实施与取证（P0-03、P0-07、P0-08）

- **现场与工作区**：`E:\reading_light`，`main`，HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（未提交、未暂存、未重置）。原有 ` M web/dist/radio.js`、`?? docs/POST_DEV_AUDIT_REPORT.md`、`target/cold-eye-1213/`、`target/smoke-check/artifacts/` 均未改动；未读取 `.env.local` 或真实用户书库/密钥。未改动 SQLite 表结构、`model.rs`、`bridge.rs` 或 `web/src/bridge.generated.ts`。
- **缺陷范围**：`P0-03`、`P0-07`、`P0-08`（自测与回归全部通过，待独立只读 Agent 复核，跟踪表标 `FIXED_PENDING_VERIFICATION`）。
- **本阶段改动文件（10 个源码/测试文件）**：
  - 核心层：`crates/core/src/store.rs`、`crates/core/src/sync.rs`
  - 桌面层：`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/actions.rs`、`crates/desktop/src/app/features.rs`、`crates/desktop/src/app/modals.rs`、`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/reader.rs`、`crates/desktop/src/app/theme_meta.rs`、`crates/desktop/src/app/tests.rs`
- **隔离样本**：全部使用 `tempfile::tempdir()` 与内置公版书（`taohuayuan`、`chibi-sushi`、`wangwei-autumn`、`walden-solitude`）构建双端/三端离线合成库（`dev-a`、`dev-b`、`dev-c` / `dev1`、`dev2`），含固定原 ID、时间戳（含回填历史完读日期 `2025-05-01T10:00:00Z` / `2025-03-18T09:00:00Z`）、收藏、来源定位、标题互含同号书（《三体》与《三体：黑暗森林》，同为 `NO.0001`）、同名异 ID 书（两本《小王子》）及无关联旧票（`location: None`、`legacy-orphan-ticket-0001` / `orphan-unlinked-no0001`）。
- **独立取证目录**：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/`

### 缺陷修复前反例复现 vs 修复后结果

| 缺陷 | 入口与步骤 | 预期 | 修复前实测（`repro-before.log` & 代码核实） | 修复后实测（`repro-after.log` & 单测/GPUI） |
|---|---|---|---|---|
| **P0-03** | 手账界面确认删除（点击 `confirm-destructive-btn` 与 `Action::ConfirmDestructive` 统一入口）连续删 A（`t0`）、B（`t0+1s`）；可控时钟测取消确认、`t0`、`t0+4.999s`、`t0+5.000s`、`t0+5.001s`；窗口内重启、窗口内 B 端并发收藏并同步、到期注入 `state.json` 保存失败并点击 UI「重试删除」、窗口内 `ToggleJournalLock` 上锁与解锁、三端同步与双端/三端 SQLite 重开 | 取消确认不进待删；窗口内按条目独立管理截止时刻与临时隐藏，零提前落盘与零提前墓碑；`4.999s` 撤销恢复原 ID 及全部属性且保留远端并发收藏；`5.000s` 到期一次性提交删除并写墓碑且不再复活；失败原子回滚可重试；窗口内重启不丢项、上锁立即隐藏详情且取消未提交删除避免误删 | `repro-before.log`: `undo_reinsert: restored_locally=true tombstone_present=true merged_has_a=false`；旧 `mood_journal.rs` 使用按 `root` 覆盖的单槽全局静态 `OnceLock` 且 `modals.rs`/`actions.rs` 立即落库写墓碑 | `repro-after.log`: `undo_reinsert: restored_locally=true tombstone_present=false merged_has_a=true`。`store::tests::stage02_p0_03_*`、`sync::tests::stage02_sync_*`、`stage02_p0_03_deferred_delete_independent_deadlines_sync_failure_and_lock` 全量覆盖连续删 A/B 四类撤销组合、精确毫秒时钟、三端同步重开、保存失败重试与锁态边界，全部通过 |
| **P0-07** | 两端离线首书同号（《三体》与《三体：黑暗森林》均为 `ticket_no=1`），另置同名异 ID（两本《小王子》）与无关联旧票（`location: None`、`NO.0001`）；合并后仅更新《三体》票根，注入 `state.json` 保存失败后重试、连点 `ConfirmCompleteBook`，再双向同步并重开 SQLite | 仅按稳定 `book_id` 与原条目 ID 原子原位更新，单次 `Store::save()` 提交，保留原 `entry.id`、`completion_ticket_no`、`next_ticket_no`、`already_archived`；异书同号票、同名异 ID 票与不明归属旧票逐字段不变，零误删墓碑或重复归档 | `repro-before.log`: `complete_book_update: tno1=1 tno2=1 updated_tno=1 book1_ticket_count=2 orig_id_preserved=false book1_date_after=2026-12-13`、`noloc_ticket_book_id_linked=false`；旧 `features.rs:1436-1461` 第二次 `edit_journal` 按 `NO.0001` 清理可跨书误删并写墓碑 | `repro-after.log`: `book1_ticket_count=1 orig_id_preserved=true book1_date_after=2025-05-01 book2_ticket_exists=true tombstones=0`、`noloc_ticket_book_id_linked=true`。`store::tests::stage02_p0_07_and_p0_08_*` 与 `stage02_p0_07_atomic_ticket_update_*` 验证所有组合与逐字段 JSON 相等，全部通过 |
| **P0-08** | 非末条自选摘录（`hl1`）归档后回填日期 `2025-05-01` 并新增第 3 条划线后重开；无划线手写告别归档后新增划线再重开；空内容提交拦截；更新并重启 SQLite；对比仪式面板与手账时间线两条 PNG 导出路径；另存目录失败不重复归档；锁前打开再锁、锁后重开、迟到 AI 润色与迟到 PNG 回调均拦截，解锁后恢复正常 | 书卡/工具/末页/手账重导共用 `Store::find_ticket_for_book` / `find_book_for_ticket`；优先读旧票 `echo.quotes.first()`、`echo.reply` 与原完成日期，最近划线仅作新票候选；两条 PNG 逐字节一致；锁态关闭仪式、清空私密草稿并封堵所有读写/导出/迟到回调 | 旧 `init_completion_session` 清空手写框并强制选 `highlights.last()`，`modals.rs:2039` 与 `features.rs:1491` 写死 `today_ymd()`，`render_completion_ritual_panel` 锁态仍渲染信件 | `stage02_p0_08_ticket_reopen_fidelity_both_png_paths_and_lock_guards` 全部通过；两路实产 PNG（`ticket-path1-ritual.png` 与 `ticket-path2-journal.png`，各 270,833 字节）SHA-256 完全一致：`B8560764E3FDF4347017B5FD396F4A53C6D44F25DD90D5497DFDC88AAA0503C2`，画面实显 `2025-05-01`、原选非末条划线与旧完读信且无序号 |

### 临界时刻与双端事件处理顺序（P0-03 / P0-07 / P0-08）

| 时刻/事件 | 实际处理顺序与状态 | ID / 墓碑 / 持久化结果 |
|---|---|---|
| 取消确认（「保留」） | 仅关闭确认弹窗，不入队 `pending_journal_deletes` | 原条目仍在 UI 与 SQLite，`deleted_journal_ids` 无变化 |
| 确认删除 A（`t0`）→ 确认删除 B（`t0+1000ms`） | 分别推入独立 `PendingJournalDelete`（独立 `token`、`entry_ids`、`deadline = now + 5000ms`、`lock_epoch`），UI 隐藏 A/B 并展示两条独立倒计时撤销条；非测试环境各注册一次性 5s 到期任务 | SQLite 暂不变更，`deleted_journal_ids = []`；`t0+2000ms` 窗口内重启 `Store::open` 仍完整保留 A、B |
| `t0+2000ms` 远端 B 收藏 A 并双向同步 | 本地导出快照无提前墓碑；合并接受远端 `favorite=true`；`prune_pending_journal_deletes_after_sync` 仅裁剪已被远端墓碑移除的 ID | A 保留在待删队列且底层已更新 `favorite=true`；远端零提前墓碑 |
| `t0+4999ms` 点击撤销 A | `app_now() < A.deadline`，先结算其他到期项，再移除 A 的待删记录 | A 立即恢复展示，保留原 ID、正文、时间、位置及远端 `favorite=true`，`deleted_journal_ids` 无 A；三端同步重开后 A 仍在 |
| `t0+6000ms` B 到期且 `state.json` 保存失败 | `commit_due_journal_deletes` 调 `Store::delete_journal_entries([B])` 失败 → `Store` 原子回滚内存与墓碑 → 标记 `B.commit_error = Some(...)` 停止自动轮询重试并渲染「重试删除 / 撤销」 | B 仍在库且无墓碑，A 等其余编辑不受影响；恢复磁盘后点「重试删除」一次性删除并写 1 条 B 墓碑 |
| `t >= 5000ms` 过期后尝试撤销 | `undo_pending_journal_delete` 先执行 `commit_due_journal_deletes()`，已提交项返回 `Ok(false)` | 到期项仅删除一次并带墓碑，三端合并重开永不复活 |
| 窗口内上锁（`t2+2000ms`） | `invalidate_sensitive_state_on_lock` 递增 `journal_lock_epoch`，调用 `clear_journal_undo()` 取消未提交待删并隐藏撤销条与所有明文；锁态核心 `delete_journal_entries`/`edit_journal` 拒写 | 锁期间推进至 `t2+7000ms` 零写入、零明文、零误删；解锁后原条目完好 |
| 票根更新与两路 PNG | `Store::complete_book_with_target` 单次 `save()` 原位更新，保留原 `entry.id`、`created_at` 与 `finished_at`、刷新 `book.updated_at`；同步合并按 `book.updated_at` 收敛同 ID 票根内容 | 目标票根仅 1 份且原 ID/原日期不变，异书同号与不明旧票逐字段不变，零误删墓碑；两路 PNG 共享归属与日期解析，逐字节一致 |

### 既有测试与设计文档冲突裁决（依约束第 6 条）

实施 P0-03 延后 5 秒提交删除及墓碑后，在未修改旧测试前首次运行 `cargo test -p glow-reading --features ui-test`（失败轨迹已完整留存 `target/remediation-evidence/20261214-004844/stage-02/attempt-1/desktop-conflict-trail.log`，83 passed / 2 failed，退出码 `101`），仅以下 2 条既有断言与明确设计冲突：

| 旧用例 | 旧断言（冲突行） | 明确设计条文 | 冲突原因 | 仍须保护的行为 | 新断言与前后结果 |
|---|---|---|---|---|---|
| `bookmark_and_journal_controls_update_persistent_state` | `tests.rs:252` `assert!(app.store.state.journal.is_empty())`、`tests.rs:255` `assert!(persisted.state.journal.is_empty())`（紧接点击 `confirm-destructive-btn` 的 `t=0` 瞬间） | [DESIGN.md §3.3 删除](../../DESIGN.md#L137)（D137）：「提交后提供完整 5 秒『撤销』……窗口内延迟最终删除及同步墓碑」及 `02_DATA_INTEGRITY.md` P0-03 | 旧断言要求在点击确认瞬间（`t=0s`）即刻从 `store.state.journal` 与 SQLite 永久删除，这正是 P0-03 导致撤销后墓碑残留并被同步删除的根因 | 书签持久化、手账收藏持久化、点击删除先弹确认框、确认后 UI 立即隐藏、满 5 秒后真实落盘删除并写墓碑且重开仍为空 | 补足 `t0` 确认瞬间隐藏且无提前墓碑断言，再以可控时钟推进至 `t0+5s` 触发 `tick_features`，验证内存、墓碑与 `Store::open` 均已持久删除（`FAILED` → `ok`） |
| `slice3c_uncoated_paper_journal_undo_and_inline_closing_ritual` | `tests.rs:4760-4761` `assert_eq!(app.store.state.journal.len(), 1); assert!(app.store.state.journal.iter().all(\|e\| e.id != target_id));`（`t=0` 瞬间） | [DESIGN.md §3.3 删除](../../DESIGN.md#L137)（D137）及 `02_DATA_INTEGRITY.md` P0-03 | 同上：旧断言在 5 秒窗口内直接检查底层 `store.state.journal` 长度减 1 | 确认删除后时间线卡片立即隐藏且显示 5 秒撤销按钮；5 秒内点击撤销恢复原条目 ID 与正文，零墓碑 | 改为确认后断言 `is_journal_entry_pending_delete`、`deleted_journal_ids` 无提前墓碑、时间线节点 `journal-entry-{id}` 隐藏且 `journal-undo-delete` 可点；点击撤销后断言恢复原 ID、正文且零墓碑（`FAILED` → `ok`） |

### 命令执行记录与失败轮次

1. **修复前基线反例复现**：
   - 编译并运行 `repro_before.rs`（链接修复前 `glow-core`）→ 退出码 `0`（成功复现 P0-03 墓碑删回、P0-07/08 重复票/丢原 ID/改写原日期/无定位失联反例），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/repro-before.log`
2. **失败轮次记录（完整保留）**：
   - 失败轮次 1（冲突轨迹留证）：核心与桌面修复后、未改旧测试前运行 `cargo test -p glow-reading --features ui-test` → 退出码 `101`（83 passed, 2 failed：上述 2 条与 D137 冲突的旧断言），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/desktop-conflict-trail.log`。
   - 失败轮次 2（新增测试编译与样本 ID 修正）：新增桌面测试首编因 `Quote` 路径与 `cx.debug_bounds` 需 `&'static str` 退出码 `101`；新增核心测试首次运行因误用不存在的公版书 ID `kongyiji`/`baimang` 退出码 `101`。修正为真实内置 ID `wangwei-autumn`/`walden-solitude` 后全部通过。
   - 失败轮次 3（Clippy 严格 lint）：`clippy -D warnings` 检出 `collapsible_if`（`sync.rs`）、`cloned_ref_to_slice_refs`（`store.rs` 测试）与 `manual_div_ceil`（`mood_journal.rs`），清理后重跑全部 0 警告。
3. **最终全量通过验证（均在最后一次源码编辑之后重新执行）**：
   - `cargo test -p glow-core` → 退出码 `0`（**75 passed, 0 failed**，含桥接 v1 `generated_typescript_bindings_are_up_to_date` 及新增 3 项 Stage 02 核心/同步单测），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-core.log`
   - `cargo test -p glow-mobile-ffi` → 退出码 `0`（**5 passed, 0 failed**），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-mobile-ffi.log`
   - `GLOW_STAGE02_PNG_EVIDENCE_DIR=... cargo test -p glow-reading --features ui-test` → 退出码 `0`（**88 passed, 0 failed**，含 3 项 Stage 02 GPUI 全路径测试与 2 路 PNG 实产），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-desktop-ui.log`
   - `cargo test -p glow-e2e` → 退出码 `0`（**20 passed, 0 failed**，全部 5 组 E2E 套件），日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-e2e.log`
   - 修复后独立探针 `repro_before.rs` 重新链接新 `glow-core` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/repro-after.log`
   - `cargo clippy -p glow-core -p glow-mobile-ffi --all-targets -- -D warnings` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/clippy-core-ffi.log`
   - `cargo clippy -p glow-reading --features ui-test --all-targets -- -D warnings` → 退出码 `0`，日志：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/clippy-desktop.log`
   - 两路 PNG 证据与 SHA-256 校验：`target/remediation-evidence/20261214-004844/stage-02/attempt-1/ticket-path1-ritual.png`、`target/remediation-evidence/20261214-004844/stage-02/attempt-1/ticket-path2-journal.png`、`target/remediation-evidence/20261214-004844/stage-02/attempt-1/png-hashes.log`（均 `B8560764E3FDF4347017B5FD396F4A53C6D44F25DD90D5497DFDC88AAA0503C2`）。

### 未测范围与给下游阶段的交接

- **未测范围**：未驱动系统原生 `rfd::AsyncFileDialog` 弹窗交互（继续经由生产 `commit_save_ticket_png` 回调及两路 `build_completion_ticket_draft_*` 验证全锁态与落盘）；真实远程 GitHub 同步服务与完整 WebView2 原生窗口冒烟留待 04/09。
- **交接给 03、06、07 的复用成果**：
  - **交 03**：提供稳定历史票根边界样本与 `completion_letter_rx_book_id` + `journal_lock_epoch` 双重异步回调校验模式；注意 03 需进一步约束 `GenerateAiCompletionLetter` 的已读范围。
  - **交 06**：复用 `Store::find_ticket_for_book` / `Store::find_book_for_ticket` 识别旧票归属，保留 `entry.kind == "ticket"` 真实引文与 `echo.reply` 对照；注意在 P0-09 跳转原条目时排除 `is_journal_entry_pending_delete` 中的条目。
  - **交 07**：复用 `PendingJournalDelete` 的独立 5 秒截止时刻（`deadline`）与 `rem.as_millis().div_ceil(1000).clamp(1, 5)` 倒计时快照机制（仅在可见秒数变化或到期提交时触发 `cx.notify()`），供 P2-01 验证静止首帧与完整 5 秒不跳秒。


### 独立只读复核记录（阶段 02 · 第 1 轮 · PASS · 2026-12-14 01:36:41）
- **结论**：`PASS`（独立只读 Agent 复核，未修改任何源码）
- **核验生产路径**：crates/core/src/store.rs、crates/core/src/sync.rs、crates/desktop/src/app/mod.rs、crates/desktop/src/app/actions.rs、crates/desktop/src/app/features.rs、crates/desktop/src/app/modals.rs、crates/desktop/src/app/mood_journal.rs、crates/desktop/src/app/reader.rs、crates/desktop/src/app/theme_meta.rs、crates/desktop/src/app/tests.rs、docs/remediation/02_DATA_INTEGRITY.md、docs/remediation/DECISIONS.md、docs/remediation/TRACKER.md、docs/remediation/HANDOFF.md
- **核验运行证据**：docs/remediation/02_DATA_INTEGRITY.md、docs/remediation/DECISIONS.md、docs/remediation/TRACKER.md、docs/remediation/HANDOFF.md、DESIGN.md (D137, D164-186)、docs/POST_DEV_AUDIT_REPORT.md (R19, R23-24, R146-157)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/repro_before.rs、target/remediation-evidence/20261214-004844/stage-02/attempt-1/repro-before.log、target/remediation-evidence/20261214-004844/stage-02/attempt-1/repro-after.log、target/remediation-evidence/20261214-004844/stage-02/attempt-1/desktop-conflict-trail.log、target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-core.log (75 passed, 0 failed)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-mobile-ffi.log (5 passed, 0 failed)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-desktop-ui.log (88 passed, 0 failed)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/test-e2e.log (20 passed, 0 failed)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/clippy-core-ffi.log (0 warnings)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/clippy-desktop.log (0 warnings)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/ticket-path1-ritual.png (visually verified, SHA-256 B8560764E3FDF4347017B5FD396F4A53C6D44F25DD90D5497DFDC88AAA0503C2)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/ticket-path2-journal.png (visually verified, byte-identical SHA-256 B8560764E3FDF4347017B5FD396F4A53C6D44F25DD90D5497DFDC88AAA0503C2)、target/remediation-evidence/20261214-004844/stage-02/attempt-1/png-hashes.log、Independent SHA-256 check on dual PNGs and web/dist/radio.js, mtime ordering check (all post-fix evidence strictly newer than last source edit), zero-diff check on model.rs/bridge.rs/bridge.generated.ts, zero sleep-hack check
- **未决风险/备注**：Native OS rfd::AsyncFileDialog modal click-through, live external GitHub sync server, and full WebView2 native window smoke remain outside Stage 02 scope (verified via production callbacks/builders and isolated local stores; scheduled for Stages 04 and 09).；Minor non-blocking UI polish detail: in crates/desktop/src/app/modals.rs:2054-2055, when an already-archived custom-farewell ticket gains highlights later and the user switches to 'Pick a highlight', row 0 renders a checkmark while resolve_completion_quote conservatively returns None until a highlight is explicitly clicked (prevents accidental overwrite or empty submission).；Minor non-blocking test-coverage note: stage02_p0_03_deferred_delete_independent_deadlines_sync_failure_and_lock tests undo-earlier-only, undo-both, and undo-neither explicitly, while undo-later-only relies on the symmetric per-token and per-deadline implementation verified across indices 0 and 1.
