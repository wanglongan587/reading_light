# lane/handoff-items · 交接未决项第 1、2 条（CHANGELOG 补录 + 听书按 CFI 续播）

分支 `lane/handoff-items`，worktree `E:/wt/handoff-items`（从 `main` 的 `af31533` 拉出，主工作区当时有另一会话的未提交 M2 改动，本 lane 全程不碰主工作区）。

## 做了什么

### 未决项 1：CHANGELOG 补两条（外加一条顺带核实的过期表述）

1. **听书分句已接线**：`CHANGELOG.md` 第三轮条目由「能力已就绪，尚未接线」改写为「已接线」，并写明实现位置（`crates/core/src/segment.rs`）与真实调用链（`book_context::extract_tts_segments` → `plan_segments(para, 200)`）。
2. **新增令牌漂移门禁**：质量门禁条目补上 `scripts/check-token-drift.mjs`（手写 Rust 颜色常量 vs 令牌真源，70 个槽位逐一比对、0 漂移；退出码 0/1/2）与 `task check:tokens`。
3. **顺带核实并修正一条同样过期的表述**：「跳转命中脉冲（能力已就绪，尚未接线）」已过期——`reader.rs` 的搜索命中与书签跳转调 `act_locate_with_pulse`、明信片走 `pending_locate_pulse`；只有普通 `Action::Locate` 与「续读回到上次位置」是 `pulse: None`。已按实际接线状态改写（未夸大）。
4. 新增 `### Fixed & Improved (2026-12-20, 听书续播按 CFI 锚点)` 小节记录本轮代码改动与真实书库验证结果。

### 未决项 2：听书续播由「旧片段下标」改为「按 CFI 锚点」

问题：`crates/desktop/src/app/features.rs::Action::TtsVoice` 换音色时重新调用 `extract_tts_segments`，却用**旧**的 `TtsStatus.segment_index`（`resume_at`）续播。分句方式一变（接线前按 200 字硬切 → 接线后按句），下标不再对应同一句。

改动：

- `crates/core/src/book_context.rs`
  - `TtsSegment` 新增 `char_start` / `char_end`：**章节内**字符偏移，与 `VerifiedCfiSpan` 同一坐标系（段落之间占 1 个分隔字符），与分句方式无关。
  - `extract_tts_segments` 填充偏移；拆出 `extract_tts_segments_in(&ParsedEpubBook, …)`（复用已解析的书，换音色只需解析一次）。
  - 新增 `tts_segment_index_at(segments, chapter_index, char_offset)`：包含即命中；否则取该章第一个起点在偏移之后的片段；越过章末取该章最后一段；该章无片段返回 `None`。
  - 新增 `tts_position_cfi[_in]`：为「章节内字符偏移」生成 **CFI 锚点**（按 `resolve_dom_path_offset` 的路径形态反向构造：元素步骤偶数、终点文本步骤 `/{2k+1}:{utf16 偏移}`），生成后**立即用 `resolve_cfi_in_parsed` 回验**，回验不过即报错（绝不返回猜出来的锚点）。
  - 新增 `tts_segment_index_for_cfi[_in]`：严格解析 CFI → 映射到片段下标。
  - 新增 4 条单测：偏移可寻址、命中/空隙/越界/无片段、CFI 往返、**换一套分句后按 CFI 仍回到同一句而按旧下标会跳句**。
- `crates/desktop/src/app/mod.rs`：`ReadingApp` 新增 `tts_segments`（最近一次交给播放器的片段表，用于取当前片段的锚点）。
- `crates/desktop/src/app/features.rs`
  - 新增纯函数 `tts_resume_index_in(parsed, current, previous_index, replanned)`：CFI 锚点 → 严格解析 → 偏移匹配 → 钳制旧下标（三级回退，绝不猜）。
  - `Action::TtsStart` / `Action::TtsVoice` 维护 `tts_segments`；`TtsVoice` 改为 `parse_epub_book` 一次 + `extract_tts_segments_in` + `tts_resume_index_in`。
- `crates/desktop/src/app/tests.rs`：新增 `tts_voice_switch_resumes_by_cfi_instead_of_stale_segment_index`（对旧分句的每一段都断言按 CFI 落回同一句，并断言旧下标确实会跳句）。
- `crates/core/examples/tts_resume_probe.rs`：开发期探针（复刻接线前的 `split_into_tts_chunks` 并带偏移），用于在真实书库上复验；不参与门禁。

### 未决项 3（与 1、2 同源，顺手做掉）

`docs/lanes/core-tts.md` 里「`plan_segments` 只在启用 `network` 时存在」「`extract_tts_segments` 仍用 `split_into_tts_chunks`」等表述已过期，逐条标注为已解决/已完成，并写明当前真实状态。

## 真实书库验证（未决项 2 的「需要在真实书库上验证」）

探针：`cargo run -p glow-core --example tts_resume_probe -- <book.epub> 200 40`，书来自用户真实书库
`%LOCALAPPDATA%/GlowReading/GlowReading/data/books/*/book.epub`（只读）。

| 书 | 章节 | 旧分句段数 | 新分句段数 | 按旧下标续播会跳句 | 按 CFI 续播抽样 |
|---|---|---|---|---|---|
| 8.7 MB 正版书 | 22 | 3701 | 5478 | 3688 / 3701（**99.6%**） | 41 段全部回到同一句，锚点 0 失败 |
| 5 KB 样书 | 1 | 34 | 57 | 32 / 34（**94.1%**） | 34 段全部回到同一句，锚点 0 失败 |

- 8.7 MB 那本：`parse_epub_book` 371 ms、重新分句 52 ms、**单次续播（锚点 + 严格解析）最慢 29 ms**（复用已解析的书）。
- 样例输出（旧下标 vs CFI）：旧下标 92 的旧片段「他经历了危害人类的各种疾病和灾难…」→ 旧下标续播落到「不知道6.1奥雷里亚诺是其侄子，…」，按 CFI 续播落回「他经历了危害人类的各种疾病和灾难…」。

## 验证命令与结果（本 worktree 独立 `target/`，不与主工作区共享）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 干净 |
| `cargo clippy -p glow-core --all-targets --all-features --locked -- -D warnings` | 干净 |
| `cargo test -p glow-core --all-features --locked` | **182 passed / 0 failed**（基线 178 + 新增 4 条） |
| `cargo test -p glow-reading --features ui-test --locked` | **161 passed / 0 failed**（基线 160 + 新增 1 条） |
| `cargo test -p glow-mobile-ffi --locked` | 5 passed / 0 failed |
| `cargo clippy -p glow-reading --all-targets --features ui-test --locked -- -D warnings` | **基线既有 4 条** `unused variable`（`tests.rs:11369/11378` 的 `window` / `cx`）未通过；本轮新增代码零告警（同一命令去掉 `-D warnings` 只有这 4 条）。**未修**（不在本 lane 范围，且主工作区另一会话正在改同一文件） |
| `cargo test -p glow-e2e --locked` | **未跑**（本轮不涉及 e2e 覆盖的代码；交接文档 §2 已记录 e2e 需要一次干净复跑） |

## 风险与未完成项

1. **`--features ui-test` 的 clippy 基线不绿**（4 条 `unused variable`，见上表）。仓库现有门禁 `cargo clippy --workspace --all-targets --locked -- -D warnings` 不带 `ui-test`，因此不影响既有门禁；若以后要把 `ui-test` 纳入 clippy 门禁，需先修这 4 条。
2. **锚点可能不可生成**：`tts_position_cfi` 依赖 `index_xhtml` 的文本节点 → 规范化偏移映射；`<br>` 合成出的空格等位置没有文本节点映射，此时返回 Err，调用方退回 `tts_segment_index_at`（与分句无关的偏移匹配，语义等价，只是不经过 CFI 往返）。真实书库两本书上抽样 0 次触发，但代码路径保留。
3. **`max_chars` 仍是 200**（未采纳 R04 的 15–60）：本轮只修续播语义，不改合成粒度；片段变多后合成次数与缓存命中率的表现仍需真机复测（`docs/lanes/tts-wire.md` 风险 1）。
4. **`tts_highlight` 协议未动**：WebView 侧仍按「块序号 + 文本」重建 Range，没有传偏移（Bridge v1 冻结）。
5. **只在真实书库上用探针验证，未做真机 CUA 走查**（换音色需要可用的 TTS 后端与音频设备）。
6. `crates/core/examples/tts_resume_probe.rs` 是开发期工具，已随 lane 提交；如不需要可在合并后删除。

## 合并到 main（已完成，2026-12-21）

本 lane 已在用户指示下**直接提交到 main**：

| main 提交 | 内容 |
|---|---|
| `128ae68` | `feat(online)`：主工作区里另一会话完成但未提交的 M2 书海收尾（按用户指示直接提交，含 `docs/M2_HANDOFF.md`）。该文档随后按用户要求移除 |
| `ad44eb6` | `merge: lane/handoff-items` —— 本 lane（`2b8c26c`）合入 main，**无冲突** |
| `5559e9a` | `fix(clippy)`：M2 新增用例里的 `assert_eq!(bool, false)` 触发仓库门禁 `clippy::bool_assert_comparison`，改为 `assert!(!..)` |

合并前已在临时 worktree（`E:/wt/merge-check`，已删除）模拟过一次：无冲突（`tests.rs` 最初因两边都在文件末尾追加而冲突，已把本 lane 的桌面用例挪到文件中部后复验通过）。

### 合并后在 main 上的全量门禁（已实跑）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 干净（修 `5559e9a` 之后） |
| `cargo test -p glow-core --all-features --locked` | **193 passed / 0 failed**（M2 的 189 + 本 lane 新增 4） |
| `cargo test -p glow-reading --features ui-test --locked` | **166 passed / 0 failed**（M2 的 165 + 本 lane 新增 1） |
| `cargo test -p glow-mobile-ffi --locked` | 5 passed / 0 failed |
| `cargo test -p glow-e2e --locked` | **34 passed / 0 failed**（含 `online_e2e` 14）——交接文档 §2 / 未决项 6 的「e2e 需要一次干净复跑」到此**已解决** |

**未推送**（`main` 领先 `origin/main`，推送需用户明确指示）。

## 需要主会话裁决的事项

1. 是否推送 `main` 到 `origin`（目前未推）。
2. 是否把 `--features ui-test` 纳入 clippy 门禁（需先修 4 条既有告警）。
