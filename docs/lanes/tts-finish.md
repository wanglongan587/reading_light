# lane/tts-finish · 听书补完：静音裁剪、停顿三档、OpenAI 退役、读到本章末

> 依据：`docs/research/round4/R09-tts-listening-2026.md`（#2 / #3）、`R25-delight-proposals.md`（提案 12）、
> `DESIGN.md` §8 第 17 / 18 项（v2.6 登记为「待实现」的四项）、`docs/lanes/tts.md`、`docs/lanes/audio.md`。
> 拥有的文件：`crates/desktop/src/tts.rs`、`crates/core/src/tts.rs`、`crates/core/src/segment.rs`。
> 纪律：每完成一项立刻提交；本文件随每项更新。

## 做了什么

### ① 首尾静音裁剪 + 停顿三档（R09 Top 5-2）

- **首尾静音裁剪**（`crates/desktop/src/tts.rs`）：
  - 常量 `SILENCE_TRIM_REL_DB = -40.0` / `SILENCE_FRAME_MS = 10` / `HEAD_KEEP_MS = 50` / `TAIL_KEEP_MS = 120`。
  - `frame_len_samples()` / `frame_peaks()`（逐 10 ms 帧取各声道最大绝对值，跳过非有限采样）/
    `trim_silence_frames()`（以**同段最响帧**为基准，低于 −40 dB 的帧算静音，首尾各保留 50 / 120 ms）/
    `trim_silence_bounds()`（折算成交错采样区间）。
  - 播放路径由「直接把 decoder 追加进 sink」改为 `decode_and_trim()` → 裁剪后以
    `rodio::buffer::SamplesBuffer` 追加，**叠加停顿前先裁掉模型自带的首尾静音**，消除
    「逐句合成 + 固定 350 ms」的双停顿。
- **停顿三档**：`SENTENCE_PAUSE_MS = 350` / `PARAGRAPH_PAUSE_MS = 700` / `CHAPTER_PAUSE_MS = 1_200`
  + `SegmentBoundary { Sentence, Paragraph, Chapter, BookEnd }` + `boundary_after()` + `pause_for_boundary()`。
  判定只用片段表自带字段：章节号不同 → 章；同章且 `next.char_start > current.char_end` → 段
  （宿主分句时段落之间占 1 个分隔字符，同段落内片段首尾相接）；其余 → 句。
  播放循环的「播完」与「单段失败跳过」两条推进路径都改成按边界取停顿。
  `DEFAULT_SEGMENT_GAP_MS` 保留为句档的历史名字；`set_gap_ms()` 仍是句档可配置开关（段 / 章两档固定）。
- **新增单测 5 条**：`boundary_after_tells_sentence_paragraph_and_chapter_apart`、
  `pause_for_boundary_uses_the_three_tiers_and_honours_the_sentence_override`、
  `trim_silence_frames_cuts_head_and_tail_but_keeps_the_margins`、
  `trim_uses_a_relative_threshold_not_an_absolute_floor`（相对口径而非绝对 dBFS）、
  `trim_keeps_silent_empty_and_short_audio_untouched`、
  `decode_and_trim_cuts_the_padding_a_synthesizer_leaves_around_a_line`（手写 16 kHz PCM WAV 走真实解码）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 干净（仅 CRLF 提示） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- tts` | **19 passed / 0 failed**（含 6 条新增；236 filtered out） |

## 需要修订 DESIGN.md 的条目

（待补，随每项更新）

## 需要别人配合

（待补）

## 未完成与风险

（待补）

## 规格增量登记

（待补）
