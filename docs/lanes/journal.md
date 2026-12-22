# lane/journal — 手账人性化（书写区字体 · 草稿自动保存 · 来自划线的提示语）

分支 `pi-subagents/journal-93131cc-5241-s0-t0`；只改本 lane 拥有的文件：
`crates/desktop/src/app/mood_journal.rs`、`crates/core/src/journal_prompts.rs`（新建）、
`crates/core/src/lib.rs`（一行 `pub mod`）、`crates/desktop/src/app/mod.rs`（仅新增 5 个字段 + 初始化）。

## 做了什么

1. **书写区字体**（`mood_journal.rs::journal` → `writer_pane` 的 `Textarea::new(&self.mood_input)`，约 2281 行）【已实现未验证（视觉）】
   - 增 `.font_family(self.editorial_font())` + `.text_size(px(TEXT_HEADING))`（17px）。
   - 与时间线卡片的正文同一字体角色（DESIGN §2.3「正文、切片、摘录、票根」：霞鹜文楷/思源宋体 + Newsreader，中英同一回退链），写的时候与回看的时候是同一种字。
   - 未改时间线卡片既有字号（14px），也未改占位符（`mod.rs` 里 `TextareaState` 的 placeholder 不属于本 lane）。

2. **草稿自动保存**【读写/清空/锁态：已验证通过；800ms 去抖落盘：已实现未验证】
   - 落盘路径：`<store root>/journal-draft.txt`（`JOURNAL_DRAFT_FILE_NAME`，`mood_journal.rs:280`）。纯本机纯文本，原子写（`glow_core::store::atomic_write`）。
   - **不进 `state.json`、不进同步快照、不进 `.glowbackup`、不进任何导出**：备份只打包 `SyncSnapshot` + `books/*/book.epub`（`crates/core/src/diagnostics.rs::export_full_backup`），脱敏诊断只统计文件数与字节数、不读内容。
   - 时机：输入停顿 **800ms** 后落盘（`JOURNAL_DRAFT_AUTOSAVE_DELAY`，`mood_journal.rs:283`）；每次内容变化顶掉上一次未到期的任务（代数 `journal_draft_gen`）；内容与已知磁盘内容一致时不重复写盘（`persist_journal_draft`）。
   - 恢复：每次进程会话首次进入未上锁的手账时跑一次引导（`schedule_journal_bootstrap` → `restore_journal_draft`），输入框已有内容时不覆盖。
   - 清空时机：保存随笔成功、点「取消/Clear」时 `settle_journal_draft("")` 立即删除草稿文件并作废未到期的去抖任务（`mood_journal.rs:942`）。
   - 锁态：读、写、恢复全部在入口复查 `store.state.journal_locked`（`journal_draft_on_disk` / `persist_journal_draft` / `restore_journal_draft`），锁态下既不读也不写，磁盘草稿原样保留，解锁后再恢复。
   - 「清空 / 删除 5 秒可撤销」的既有语义未动（`JOURNAL_UNDO_WINDOW`、`PendingJournalDelete` 一行未改）。

3. **提示语来自读者自己的划线**（`crates/core/src/journal_prompts.rs` + `mood_journal.rs::journal_prompt_line_text`）【取句/去重/文案：已验证通过；界面呈现：已实现未验证】
   - 查询：只读打开 `<store root>/glow.db`，`SELECT entry_id, excerpt, book_title, created_at FROM memory_fts WHERE kind='highlight' ORDER BY created_at DESC LIMIT 8`（本机 SQLite FTS5 索引，不联网、不调用模型、不预写安慰）。
   - 质量过滤按「标点完整性 + 最小字数」双判（<4 字丢弃；有句末标点或 ≥12 字保留），不按字符数阈值单判，避免误杀中文短句（R15 §A8）。
   - 去重：同一句只留一条；`seen`（已提示过的句子）不再出现；一次只显示一条，取时间上最近的一条合格句。
   - 文案：`你昨天划的那一句：「……」` / `你今天划的那一句：…` / `你在 M 月 D 日划的那一句：…`；日期不可解析时退回「你划过的这一句：…」，**不编造「昨天」**。英文一套对应文案。超长句在句末标点处收尾（≤60 字），不腰斩。
   - 可关闭：沿用既有「不再提示」按钮与会话级 `WRITER_PROMPT_HIDDEN_FLAG`；开始输入即消失；**没有划线时不显示任何提示**。
   - 锁态：不派生、不查询；查询结果落地前再复查一次锁，锁态直接丢弃并让引导在解锁后重跑。

4. **锁态泄露面**【只补规格，未实现】见下方「规格增量」。

5. **测试**（`mood_journal.rs` 底部，两个新模块）【已验证通过】
   - `journal_draft_and_prompt_tests`：`draft_round_trips_and_clears`、`prompt_takes_the_most_recent_usable_line_once_and_dedupes`、`prompt_text_says_yesterday_only_when_it_was_yesterday`、`prompt_clip_keeps_a_whole_sentence_and_never_fabricates`、`prompt_lines_come_from_real_local_highlights_only`（真 `Store` + `install_sample` + `add_highlight` → 命中 FTS5；库文件不存在时返回空且不建库）。
   - `journal_draft_lock_tests`（ui-test）：`locked_journal_neither_reads_nor_writes_the_draft`、`unlocked_journal_restores_the_draft_and_clears_it_after_saving`。

## 为什么

- 书写区字体族缺失：R14 摘要①/A5（`Textarea` 只有 `aria_label` + `w_full()`，时间线用 `editorial_font()`），对齐 DESIGN §2.3 正文角色。
- 草稿不落盘：R14 摘要②/A1（Day One 2026.24「每隔几秒自动保存」）；DESIGN §3.3 已承诺「已有草稿原样续写」，代码原本未兑现。
- 提示语从「通用问题」转向「你手边的材料」：R14 摘要③/B3（固定提示会「千篇一律」）、A2（提示是可整体关闭的一层）、A3（派生只用本地检索、不出本机）；R15 §A8（中文短句不得被质量过滤误杀）。
- 锁态泄露面比现有规格多一处：R14 摘要⑤/E1（Day One 2026.25 修复项）、R15 §C1（通知面）。

## 验证证据

- `export CARGO_TARGET_DIR=E:/reading_light/target && cargo check -p glow-reading --features ui-test --locked` → `Finished dev profile`（exit 0，仅一条既有 `specular_line` 警告）。
- `cargo test -p glow-reading --features ui-test --locked journal_draft` → **7 passed; 0 failed**（171 filtered out）。
- **共享缓存陷阱（集成阶段务必注意）**：多 lane 共用 `CARGO_TARGET_DIR` 时，别的 worktree 重建过 `glow-core` 会让本 worktree 的 `glow-core` 被判 `Fresh` 并链到别人的产物，报 `could not find journal_prompts in glow_core`。解法：`touch crates/core/src/lib.rs crates/core/src/journal_prompts.rs` 后再 check/test/build。
- 截图：`target/journal-shots/` 下只有 `probe*.png`、`after-0-shelf.png`、`after-1-journal*.png`（书房 / 首启引导 / 命令面板 / 侧栏）。**未取到手账页本身的截图**（UI 自动化只做到打开侧栏，点「手账」未跳转即超时），因此字体与派生提示的界面呈现没有视觉证据。app 已全部关闭（`Get-Process glow-reading` 计数 0）。

## 规格增量（需主会话裁决后写进 DESIGN.md / 契约）

1. §5 追加（依 R14 §E1 / §S7）：**开启手账隐私锁后，系统通知、桌面提醒、桌面小组件、日历摘要一律不得显示手账正文、摘要、照片、条数或日期**；锁态下触发的通知只允许「手账有一条新记录」。本轮无通知实现，仅补规格。
2. §3.3 追加：手账草稿落在数据目录 `journal-draft.txt`，**不进 `state.json`、同步快照、`.glowbackup` 与任何导出**；锁态下不读、不写、不恢复；保存成条目或清空输入即删除。
3. §3.3 追加：书写区空态提示**只来自读者本机最近的真实划线**（本地 FTS5，不联网、不调用模型、不预写安慰），一次一条、可关闭；**没有划线时不显示任何提示**。
4. §2.3 追加：书写区与时间线卡片共用同一正文角色；本轮书写区取 17px（正文角色范围 16–32px 内），时间线卡片仍为 14px —— 是否把时间线也提到 ≥16px 请裁决。

## 风险与未完成

- **视觉证据缺失**（最大缺口）：手账页改动前后截图未取得，字体与提示语的界面呈现【已实现未验证】。
- **800ms 去抖落盘未在真实进程里验证**：`cfg!(test)` 下不排异步任务，测试只覆盖读写/清空/锁态；去抖时序与「离开手账页后任务仍会落盘」属【已实现未验证】。
- **行为变更**：删除了 3 条静态通用提示（`WRITER_PROMPTS` / `writer_prompt()` 及其测试）。没有划线的读者在手账空态将看不到任何提示——按任务口径实现，需主会话确认这是期望结果。
- 派生提示**每次进程会话只取一次**（进入手账时），会话内新增划线不会刷新；`created_at` 为 UTC、`today_ymd()` 为本地日期，跨零点时「昨天」可能偏差数小时。
- `journal_prompts` 自开一条只读 SQLite 连接（WAL + 2s busy_timeout），与主连接并存；只做 SELECT，不建表不写库。
- 只用 `kind='highlight'` 的行（划线原文），未使用 `note`（批注）。
- 新增 5 个 `ReadingApp` 字段（`mod.rs`）：`journal_draft_gen` / `journal_draft_disk` / `journal_bootstrap_started` / `journal_bootstrap_done` / `journal_prompt_line`。

## 需要别人配合

- `crates/core/src/db.rs`：若愿意提供 `recent_highlights(limit)`，`journal_prompts` 就不必自开第二条连接（本轮未改他人文件）。
- `crates/desktop/src/app/tests.rs`：本轮未碰；建议集成阶段补一条「手账页渲染出派生提示 / 无划线时不渲染任何提示」的用例。
- 集成阶段统一重建 `web/dist`（本 lane 无 web 改动）。
