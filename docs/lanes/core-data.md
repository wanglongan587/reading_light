# Lane · core-data（阅读会话升级为一等数据，R02 #1）

## 做了什么

只改了本 lane 允许的三个文件：`crates/core/src/model.rs`、`crates/core/src/db.rs`、`crates/core/src/store.rs`。
**没有改 `State` 结构体本身**（`state.rs` 无关），因此与 desktop lane 的 `reader_book_style` 不冲突；本 lane 对 `model.rs` 的改动全部集中在 `ReadingSession` 及其后新增的类型上。

### 1. 模型（`model.rs`）

`ReadingSession` 在原有 6 个字段之后**追加** 8 个字段（全部带 serde 默认值，旧 JSON / 旧同步快照可无损读入）：

| 字段 | 类型 | 默认 | 说明 |
|---|---|---|---|
| `words` | `u32` | 0 | 本次可证已读字数，不估算 |
| `wpm` | `u32` | 0 | 平均速度（字/分钟） |
| `start_cfi` / `end_cfi` | `Option<String>` | `None` | 起止位置（CFI 快路径） |
| `start_chapter` / `end_chapter` | `Option<String>` | `None` | 起止章节标题 |
| `source` | `String` | `"local"` | `local` / `sync` / `import` |
| `session_kind` | `String` | `"read"` | `read` / `listen` / `focus` |

新增的公共项（`model.rs`，因 `pub use model::*` 自动导出到 crate 根）：

- `SESSION_SOURCES` / `SESSION_KINDS`、`valid_session_source()` / `valid_session_kind()`
- `SessionDraft { book_id, date, minutes, words, start_cfi, end_cfi, start_chapter, end_chapter, source, session_kind, theme_id }`（`Default` = local/read）
- `ReadingSession::from_draft(draft)`（分配 UUID + `now()`，按字数÷时长算 `wpm`）、`ReadingSession::normalized()`（未知枚举回落默认、非法 CFI 丢弃、超长章节截断；**不动** words/wpm/date）
- `words_per_minute(words: u64, minutes: u64) -> u32`（向下取整，0 分钟返回 0，不除零）
- `SessionEntry`、`SessionBucket { key, sessions, minutes, words, average_wpm }`、`SessionWindow { from, to, sessions, daily, weekly, total_minutes, total_words, average_wpm }`、`impl From<&ReadingSession> for SessionEntry`
- `parse_ymd()` / `format_ymd()` / `week_start()`（ISO 周，周一为周键）

### 2. 存储与迁移（`db.rs`）

- `SCHEMA_VERSION` 1 → **2**；`CREATE TABLE` 直接带齐 14 列。
- 新增 `migrate_reading_sessions()`：读 `PRAGMA table_info`，对缺失列逐个 `ALTER TABLE ... ADD COLUMN`（带 `NOT NULL DEFAULT`），再把可能存在的 NULL 回落默认值。**旧行不丢、升级不报错、重复打开幂等**。
- `load_state` / `save_state` 读写全部列，共用 `session_from_row()`；整数用 `session_u32()` 容错读取（NULL/负值/超界不阻断整库读取）；读出的行统一 `normalized()`。
- 新增聚合查询 `Database::session_window(from_date, to_date)`。

### 3. 聚合与写入（`store.rs`）

- **公共函数签名（UI/其它 lane 直接用这两个）**：
  - `Store::session_window(&self, from_date: &str, to_date: &str) -> Result<SessionWindow>`（闭区间，按会话本地日历日 `date`）
  - `Store::recent_session_window(&self, days: u32, today: &str) -> Result<SessionWindow>`（含今天；`days` 夹到 1..=365；`today` 非 `YYYY-MM-DD` 直接报错，不返回假空窗口）
  - `Store::record_session(&mut self, draft: SessionDraft) -> Result<u32>`（新入口，写入完整会话）
- `record_reading_session(book_id, minutes, today, theme_id)` 与 `add_reading_minutes(minutes, today)` **签名与行为不变**（desktop 仍在调用），内部改为委派 `record_session`；0 分钟仍不入库。
- `Store::open` 对内存中的 `reading_sessions` 统一 `normalized()`（覆盖 `state.json` 路径）。
- `monthly_reading_summary` **完全未改**（契约 24「月度静读日历」口径不变，已有单测覆盖）。

### 4. 聚合语义（供「会话即叙事」）

- 逐次会话：起止章节、起止 CFI、时长、字数、速度、来源、形态、主题。
- 日汇总按 `date`；周汇总按 ISO 周一为键；`average_wpm` = 总字数 ÷ 总分钟（加权，不是各会话算术平均）。
- **不产出连续天数、目标、排名、断签提示**；`from > to` 返回空窗口而非报错。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo check -p glow-core --all-features --locked` | 通过 |
| `cargo test -p glow-core --all-features --locked` | **153 passed / 0 failed**（基线 147 + 新增 6） |
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy -p glow-core --all-targets --locked -- -D warnings` | 本 lane 三个文件**零告警**；剩余 2 条为他人模块既有问题（见下） |

新增单测（6 个）：

- `db::tests::legacy_v1_reading_sessions_upgrade_to_v2_without_losing_rows`（旧 schema → 新 schema，旧行保留、默认值正确、重复打开幂等）
- `db::tests::session_window_aggregates_sessions_daily_and_weekly`（逐次会话 + 日/周桶 + 总计 + 闭区间边界）
- `db::tests::session_window_handles_empty_db_and_boundary_sessions`（空库、跨天、0 字、u32 上限超长会话、起止倒置）
- `db::tests::unknown_session_source_and_kind_fall_back_to_defaults`（未知枚举/非法 CFI/超长章节归一化）
- `store::tests::record_session_persists_rich_fields_and_recent_windows`（写入→重开→7/30 天窗口、旧入口仍可用、非法日期报错）
- `store::tests::legacy_session_rows_without_new_fields_load_with_defaults`（旧 `state.json` 会话行 + 月历口径不变）

> **重要提醒（共享 target 陷阱）**：`target/` 是指向主仓库的 junction，多个 lane 的 `glow-core` 产物落在**同一个** `glow_core-6457043bb68dc1ea.exe`。本次曾两次跑到别人 lane 的二进制（152 / 158 个用例，均非本 worktree 源码）。最终结论以「`--list` 能看到 6 个新用例 + 153 passed」的那一次为准。合并后复验请先跑 `cargo test -p glow-core --lib -- --list | grep db::tests` 确认二进制是自己的。

## 迁移与向后兼容说明

1. **旧库（schema v1）**：打开时 `init_schema` 后执行 `migrate_reading_sessions()`，只加列、不改不删既有列；旧行 `words=0 / wpm=0 / source='local' / session_kind='read' / 位置为 NULL`，分钟数、日期、书 ID、主题原样保留。
2. **旧 `state.json` / 旧同步快照**：新字段全部 `#[serde(default)]`（枚举用 `default_session_source/kind`），缺字段即默认值；`SyncSnapshot` 按 ID 合并，无需改动 `sync.rs`。
3. **未知枚举不报错**：同步/导入带来的未知 `source`/`session_kind` 在读入与写入时归一化为 `local`/`read`，避免 `validate_state` 因脏数据拒绝整次保存。
4. **不升级 `CURRENT_STATE_VERSION`**：State 版本仍为 2，旧数据版本号无需迁移。

## 与 DESIGN.md / 契约的关系

- 只提供数据与聚合，**不含任何界面**；不产生连续天数、目标、徽章、编号、排行（DESIGN §2.3 / R02 S6）。
- 契约 24「月度静读日历」实现未变（`monthly_reading_summary` 原样保留并有单测）。
- 聚合结果仅在用户主动打开记录时查询，不新增首屏常驻项（低密度约束不受影响）。

## 风险与未完成项

- `start_chapter` / `end_chapter` **超出任务列出的 6 个字段**，是为满足「每次会话的起止章节」聚合要求而加的两个可空列（CFI 无法还原章节标题）。如主会话认为不需要，可只删这两列与对应断言，其余不受影响。
- `words` 由调用方提供，本 lane **不做字数估算**（R02 要求「不得估算」）；desktop / Web 侧尚未接入，`record_reading_session` 旧入口写入的会话 `words` 仍为 0。
- 未改 `bridge.rs`：`SessionWindow`/`SessionEntry` 未派生 `Serialize`，也未加任何桥接事件；UI 接入需主会话裁决（见下）。
- clippy 剩余 2 条**非本 lane**（未改动文件，按要求不顺手改）：
  - `crates/core/src/netguard.rs:731` `length comparison to zero`（lib）
  - `crates/core/src/online.rs:3237` `field_reassign_with_default`（test）
  - 因此 `cargo clippy ... -D warnings` 整体仍会失败，但本 lane 三个文件已干净。
- 会话切分规则（R02：>90 秒失焦切分、<20 秒不入库）**不在本 lane**，当前仍沿用既有「满 60 秒进位」逻辑。

## 需要主会话裁决的事项

1. **桥接字段**：若 UI 要展示「会话即叙事」，建议新增只读事件/命令（**本 lane 未动 bridge.rs**），字段建议：
   `session_window { from, to, sessions: [{ id, book_id, date, recorded_at, minutes, words, wpm, start_cfi, end_cfi, start_chapter, end_chapter, source, session_kind }], daily: [{ key, sessions, minutes, words, average_wpm }], weekly: [...], total_minutes, total_words, average_wpm }`；
   展示口径建议：仅在「手账 → 更多 → 阅读记录」与单书详情内呈现「这次读了 N 字 · 用时 mm:ss · 速度」，不出现目标/连续天数/排行；是否派生 `Serialize` 由主会话决定。
2. **`start_chapter` / `end_chapter` 是否保留**（见风险第 1 条）。
3. **合并冲突点**：本 lane 在 `model.rs` 的改动位于 `ReadingSession`（约 444–700 行：常量/校验、`ReadingSession` 追加字段、`SessionDraft`、`SessionEntry/Bucket/Window`、日期工具），**未触碰 `State`**；与 desktop lane 的 `reader_book_style` 手工解冲突时应无重叠。
4. **clippy 的两条他人模块告警**由谁修（netguard / online）。
