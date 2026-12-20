# lane/core-tts · 中英混排分句规划器（`plan_segments`）

## 做了什么

只改了一个文件：`crates/core/src/tts.rs`（纯新增，未改动任何既有公共 API 的行为）。

> **后续状态（2026-12-20）**：本 lane 的实现已被 `lane/tts-wire` 整体搬到 `crates/core/src/segment.rs`（**不再受 `network` feature 门控**），并由 `crate::tts` 继续重导出；`book_context::extract_tts_segments` 已切到 `plan_segments(para, 200)`。`lane/handoff-items` 又把 `char_start/char_end` 保留到 `book_context::TtsSegment` 并实现按 CFI 续播。下方「风险与未完成项」「建议的桌面端调用点」「需要主会话裁决的事项」里已过期的条目已逐条标注。

新增能力：为听书（朗读）提供**可靠的中英混排分句规划器**，让 WebView 能做句级高亮与「点击句子 seek」。
句级时间轴按 `docs/research/round2/R04-audiobook-tts.md` 的结论实现为「按句合成 + 句时长即时间轴」的上游：
本函数只负责**把原文切成可逐句合成的单元并给出字符偏移**，**不伪造任何逐词/时间信息**。

### 确切定义（`crates/core/src/tts.rs`）

```rust
/// Role of a planned unit. Chosen from the last meaningful character of the segment, so a
/// merged short fragment keeps the kind of the punctuation it ends with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsSegmentKind {
    Sentence,   // 以句末标点收尾（可后接收尾引号/括号/空白）
    Clause,     // 超长句在软停顿 ，、, 处切开
    Remainder,  // 无终结标点：硬切、尾部余文、纯空白
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsSegment {
    pub text: String,        // 原文切片（逐字符等于原文对应区间）
    pub char_start: usize,   // 字符索引（含），不是字节、不是 UTF-16
    pub char_end: usize,     // 字符索引（不含）
    pub kind: TtsSegmentKind,
}

pub fn plan_segments(text: &str, max_chars: usize) -> Vec<TtsSegment>;
```

不变量（由单测保证）：

1. 片段**首尾相接、覆盖全文**：`segments[0].char_start == 0`，`segments[i].char_end == segments[i+1].char_start`，末片 `char_end == text.chars().count()`；因此**按顺序拼接 `text` 逐字符还原原文**（含空白、换行、CRLF、Tab、emoji）。
2. 偏移是**字符索引**，切片全部在 `Vec<char>` 上完成，**不可能切在多字节字符中间**（UTF-8 安全）。
3. `kind` 由片段最后一个「有意义字符」（跳过尾部空白与收尾引号/括号）判定。

### 分句规则覆盖矩阵

| 规则 | 实现 | 单测 |
|---|---|---|
| 中文句末 `。！？；` | 深度为 0 时切 | `plan_segments_splits_at_chinese_and_western_sentence_ends` |
| 西文句末 `.!?;` | 深度为 0 **且**后跟空白/结束/收尾符/另一终结符才切 | 同上 |
| 引号/括号内不切（`「…」` `“…”` `（…）` `(...)`，另含 `『』‘’《》〈〉【】[]`） | 栈式配对，`depths[i] > 0` 不切；直引号 `"` 仅在全文出现偶数次时启用（避免孤立 `"` 让全文失去句界） | `plan_segments_never_splits_inside_quotes_or_brackets` |
| 收尾引号跟随前一句 | 边界后吸收连续终结符 + 收尾引号/括号 + 空白 | `closing_quote_stays_with_the_previous_sentence` |
| 缩写不切（`Mr.` `Dr.` `e.g.` `i.e.` `etc.` `U.S.`） | 前一个 ASCII 字母 token 长度 1（首字母缩写）或命中白名单（mr/mrs/ms/dr/prof/st/vs/etc/no/fig/jr/sr/inc/ltd/co/approx/dept/est/al/cf） | `plan_segments_keeps_abbreviations_decimals_and_ellipses` |
| 小数不切（`3.14`） | 前一位数字 + 后一位数字；且 `.` 后非空白/结束/收尾符一律不切 | 同上 |
| 省略号不切（`……` `...`） | 连续 ≥2 个 `.`/`…` 视为省略号；**孤立单个 `…` 仍算句末**（两条要求都满足） | 同上 |
| 过短片段（<6 字符）并入相邻句 | 按非空白字符数计；优先向后并，末片向后无门时向前并 | `short_fragments_merge_into_a_neighbouring_sentence` |
| 超长句按 `，、,` 继续切（`Clause`） | 取窗口内最后一个软停顿，且尽量给尾部留 ≥6 字符；无软停顿时退到空白边界，再无则硬切（`Remainder`） | `overlong_sentence_splits_into_clauses_at_soft_breaks`、`overlong_western_text_prefers_commas_then_whitespace` |
| 空白/换行可还原 | 片段区间连续覆盖全文，尾随空白并入前一片 | `concatenation_restores_original_whitespace_and_newlines` |
| 字符偏移 + UTF-8 安全 | 断言具体 `char_start/char_end`，并用 `char_indices` 反算字节偏移验证 `is_char_boundary` 且切片等于 `text` | `char_offsets_are_character_indices_and_utf8_safe` |
| 退化输入 | 空串 → 空 Vec；纯空白 → 单个 `Remainder`；`max_chars = 0/1/3/6/7` 均终止且可还原 | `degenerate_inputs_terminate_and_restore` |

新增单测 11 条（写在同文件 `#[cfg(test)] mod tests` 内），`tts` 模块测试由 3 条增至 14 条。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过（干净） |
| `cargo check -p glow-core --all-features --locked` | 通过 |
| `cargo test -p glow-core --all-features --locked tts::` | **14 passed / 0 failed**（144 filtered，全模块共 158 条） |
| `cargo clippy -p glow-core --all-targets --locked -- -D warnings` | **未通过，但与本 lane 无关**：`tts.rs` 零告警；两处既有错误在别人模块——`crates/core/src/netguard.rs:731`（`length comparison to zero`）、`crates/core/src/online.rs:3238`（`field_reassign_with_default`）。按约束未改他人文件 |
| `cargo test -p glow-core --all-features --locked`（全量） | **本轮未取得可信结果**，见「风险」第 1 条 |

## 与 DESIGN.md 的关系

- 本 lane 是**纯逻辑**改动，不新增任何界面元素，因此不触及 DESIGN v2.3 的低密度 / 单一强调色 / 禁止打卡·排行·编号等视觉与交互约束。
- 服务的规格条目是 §8 第 17 项「双轨 TTS、分段缓存、**逐句高亮**」与 §7.1 的 `tts_highlight(text, chapter?)` / `tts_clear`：本函数提供句级单元与字符偏移，供「逐句高亮」「停止清临时高亮、原墨痕保留」在 WebView 侧定位；**未改动** `bridge.rs` 与 `BRIDGE_PROTOCOL_VERSION`。
- 与 R04 的关系：采用「按句合成 + 句时长即时间轴」，句内**不做**逐词插值，不伪造同步。

## 风险与未完成项

1. **全量测试未取得可信结果（环境问题，非代码问题）**：`target/` 与主仓库 junction 共享，其他 lane 的 `glow-core` lib-test 产物**同名**（`target/debug/deps/glow_core-6457043bb68dc1ea.exe`）。本 lane 一次全量运行实际执行了**别的 worktree 的二进制**（只有 152 条测试，且含本 worktree 不存在的 `book_context::tests::companion_prompt_neutralizes_forged_delimiters_and_keeps_unread_text_out`）。因此全量「≥147 全绿」**未被证实**；改用独立 `CARGO_TARGET_DIR` 重跑时因 30 分钟会话超时被中止（该目录 `.verify-target/` 已删除，未提交）。请主会话在 lane 合并后统一跑一次全量。
2. 共享 target 下还出现过 `LNK1104`（exe 被其他 lane 的测试进程占用），需错峰构建。
3. ~~`crate::tts` 处于 `#[cfg(feature = "network")]` 之下，`plan_segments` 只在启用 `network` 时存在（desktop 已启用；`mobile-ffi` 未启用）。~~ **已解决**（`lane/tts-wire`）：实现搬到不受 feature 门控的 `crates/core/src/segment.rs`，`crate::tts` 仅做重导出，`mobile-ffi` 不启用 `network` 也能用。
4. **命名冲突提示**：`crate::book_context::TtsSegment { chapter_index, chapter_title, text }` 与新类型 `crate::tts::TtsSegment` 不同模块，接线时须写全路径。**现状**：`book_context::TtsSegment` 已新增 `char_start` / `char_end`（章节内字符偏移），与 `segment::TtsSegment` 的字段含义不同（后者是段落内偏移 + `kind`），仍需写全路径区分。
5. 已知取舍（已在文档注释与本报告写明）：`max_chars` 被钳到下限 6（`MIN_SEGMENT_CHARS`），以免超长句切出比最小句长更短的碎片；硬切的短尾会并回前一片，可能**略超** `max_chars`。
6. 单字母缩写规则（`A.` `I.`）偏保守：以单个字母结尾的英文句子不会被切开。
7. 未闭合的引号/括号会让其后的文本失去句界（仅剩 `max_chars` 级别的 Clause/Remainder 切分）——这是「不切引号内部」的必然代价。
8. 桌面端接线、桥接协议、WebView 侧 UTF-16 换算**均未做**（不在本 lane 范围）。

## 建议的桌面端调用点

1. ~~**分段阶段**：`crates/core/src/book_context.rs::extract_tts_segments` 目前用 `split_into_tts_chunks(para, 200)` 生成 `book_context::TtsSegment`。建议改为：对每个段落调用 `glow_core::tts::plan_segments(para, 60)`（R04 §3 建议 15–60 字/句），把每个 `tts::TtsSegment` 作为一个合成单元，并保留 `char_start/char_end` 作为锚点。~~ **已完成**（`lane/tts-wire` + `lane/handoff-items`）：已切到 `plan_segments(para, 200)`（`max_chars` 取 200 是主会话裁决，R04 的 15–60 未采纳），`char_start/char_end` 已换算成章节内偏移保留在 `book_context::TtsSegment` 上。
2. **合成阶段**：`crates/desktop/src/tts.rs` 的播放循环逐单元调用 `synthesize_with_config`；逐句合成后**句时长即时间轴**，句间停顿按 R04 §4（350 ms）拼接，预取后 2 段。
3. **高亮/seek**：`TtsStatus.segment_index` 之外再带上当前句的 `char_start/char_end`；`tts_highlight(text, chapter?)` 协议不变，WebView 侧用「块序号 + 文本」重建 Range，长期再升版传偏移（字符 → UTF-16 的换算放在 WebView 或桥接层，本 lane 未提供）。

## 需要主会话裁决的事项

1. ~~是否把 `book_context::extract_tts_segments` 切到 `plan_segments`（属于别的 lane 的文件）。~~ **已裁决并完成**：切到 `plan_segments`，`max_chars = 200`。
2. 句间/段间停顿与 `max_chars` 的最终取值（R04 建议 15–60 字/句、350 ms 句间停顿），需与听书 UI lane 对齐。
3. 全量 `cargo test -p glow-core --all-features --locked` 需在 lane 合并后统一复跑；共享 `target/` 造成的同名测试二进制串扰建议由主会话统一处理（如错峰或临时隔离 target）。
