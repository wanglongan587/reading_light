# lane/tts-wire · 分句规划器解除 feature 门控并接线到真实听书链路

## 做了什么

1. **解除 feature 门控（`crates/core/src/segment.rs`，新建）**
   - 把原先受 `#[cfg(feature = "network")]` 门控的 `plan_segments` / `TtsSegment` / `TtsSegmentKind`、全部私有辅助函数（`delimiter_depths` / `is_sentence_boundary` / `absorb_terminator` / `split_overlong` / `classify` 等）、常量（`MIN_SEGMENT_CHARS` / `ABBREVIATIONS` / `DELIMITER_PAIRS`）与 10 条分句单测整体搬到新的 `crates/core/src/segment.rs`（**不受任何 feature 门控**，纯文本逻辑、零新依赖）。
   - `crates/core/src/lib.rs` 新增 `pub mod segment;`（`rss` 与 `store` 之间，保持字母序）。
   - `crates/core/src/tts.rs` 删除搬走的实现，改为 `pub use crate::segment::{TtsSegment, TtsSegmentKind, plan_segments};`，**保留 `crate::tts::plan_segments` 既有公共路径**（`crates/desktop/src/tts.rs` 的 `pub use glow_core::tts::*;` 行为不变），并新增一条 `tts_re_exports_the_segment_planner` 用例把该重导出路径钉住。

2. **接线（`crates/core/src/book_context.rs`）**
   - `extract_tts_segments` 由 `split_into_tts_chunks(para, 200)` 改为 `crate::segment::plan_segments(para, 200)` 逐段切句，映射成既有 `book_context::TtsSegment { chapter_index, chapter_title, text }`；保留「片段至少 2 个字符」过滤与返回形状 `(Vec<TtsSegment>, usize)`；`start_idx` 仍等于**当前章节第一个片段**的下标（定位逻辑一行未动）。
   - `split_into_tts_chunks` 已无调用方，**整段删除**（不留死代码）；函数文档注释同步改为「句级片段」，不再宣称 `~80-220 chars`。

3. **新增 book_context 用例（4 条）**
   - `tts_segments_split_a_paragraph_into_restorable_sentences`：含 3 句的段落产出 3 个片段，拼接逐字符还原原文。
   - `tts_segments_keep_quotes_abbreviations_and_decimals_whole`：引号内不切（`“晚安。”`）、`Mr.` / `U.S.` / `etc.` / `3.14` / `...` / `……` 均不切，整段保持一个片段。
   - `tts_segments_split_an_overlong_sentence_at_commas`：>200 字的超长句按 `，` 切成 3 个分句，拼接还原。
   - `tts_start_index_points_at_first_segment_of_current_chapter`：`start_idx` 仍是当前章节（第二章）首段，之前全为更早章节、之后全为当前及之后章节。
   - 既有 `cfi_spine_step_and_tts_segmentation_work` 等 `extract_tts_segments` 相关用例未改动、全绿。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p glow-core --all-features --locked` | **178 passed / 0 failed**（≥173 要求满足；含 `segment::tests::*` 10 条、`tts::tests::tts_re_exports_the_segment_planner` 与 4 条新 book_context 用例） |
| `cargo test -p glow-core --locked`（不带 feature） | `segment::tests::*` 与 4 条新 book_context 用例全绿（`-- segment:: book_context::tests::tts book_context::tests::cfi_spine` → 16 passed / 0 failed）；整包 139 passed / 15 failed，**15 条失败为基线既有**（`netguard::tests::*` 9 条 + `online::tests::*` 6 条，需要 `network`/reqwest），已用 `git stash` 在**未改动的基线**上复跑确认同样是这 15 条失败（基线 124 passed / 15 failed） |
| `cargo fmt --all -- --check` | 干净（无输出） |
| `cargo clippy -p glow-core --all-targets --locked -- -D warnings` | 干净 |
| `cargo clippy -p glow-core --all-targets --all-features --locked -- -D warnings` | 干净 |
| `cargo check -p glow-mobile-ffi --locked` / `cargo check -p glow-reading --locked` | 均通过（mobile-ffi 未启用 `network`，直接证明 `segment` 在无 network 时可用；桌面听书链路编译不受影响） |

## 风险与未完成项

1. **片段变多、变短是预期改进，但下游有两处未在本 lane 允许文件内、需主会话留意**（本 lane 未改）：
   - `crates/desktop/src/app/features.rs` 的 `Action::TtsVoice` 会重新调用 `extract_tts_segments` 并用**旧**的 `segment_index`（`resume_at`）续播；片段数量变化后该下标不再对应同一句，切换音色可能跳句。建议后续按文本/章节锚点续播。
   - `crates/desktop/src/tts.rs` 的预取与停顿（`docs/research/round2/R04-audiobook-tts.md` 建议 350 ms 句间停顿、后 2 段预取）仍是旧节奏；片段变短后合成次数增加，离线/云端延迟与缓存命中率表现需复测。
2. `max_chars` 仍取 **200**（保持既有调用参数）；planner 会把 `max_chars` 钳到下限 6，硬切短尾会并回前一片、可能略超上限——与 `docs/lanes/core-tts.md` 记录的取舍一致，本 lane 未改语义。
3. `book_context::TtsSegment` 不携带 `char_start/char_end`，逐句高亮仍走 `tts_highlight(text, chapter?)` 的文本回查（`bridge.rs` 冻结协议未动）；偏移信息在 `crate::segment::TtsSegment` 里存在但接线时被丢弃，属后续升版议题。
4. 章节标题（`<h1>`）本身也是一个段落，因此每章首片段是标题文本（既有行为，未改）。
5. 未闭合引号/括号会让其后文本失去句界（planner 既有取舍）。
6. 共享 `target/`（junction）下曾出现同名测试二进制串扰风险（见 `docs/lanes/core-tts.md` 风险 1）；本次 178 条结果中含本 worktree 独有的 `segment::tests::*` 与 4 条新用例名，可自证跑的是本 worktree 产物。

## 需要主会话裁决的事项

1. `features.rs::Action::TtsVoice` 的续播下标语义（按 `segment_index` 续播已随片段数变化而失真）是否单开 lane 修；以及是否把 `max_chars` 从 200 调到 R04 建议的 15–60（会影响合成单元粒度与停顿节奏）。
2. `docs/CHANGELOG.md` 第 21 行「听书分句（能力已就绪，尚未接线）」已过期，本 lane 未在允许文件内，需主会话统一改写为「已接线」。
3. `docs/lanes/core-tts.md` 的风险 3（「`plan_segments` 只在启用 `network` 时存在」）与建议章节同样已过期，建议一并更新。
4. 不带 feature 的 `cargo test -p glow-core` 有 15 条基线既有失败（netguard/online 需要 `network`），是否把 CI 的无 feature 跑法限定到 `-p glow-core --lib` 的非网络子集，或补 `#[cfg(feature = "network")]` 到这些用例。
