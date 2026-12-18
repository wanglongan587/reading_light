# lane/ai-wire · 把三道闸与引用证据接到真实调用链

分支：`lane/ai-wire`　改动文件：`crates/core/src/{model.rs,mood.rs}`、`crates/core/src/book_context.rs`（**仅两处授权编辑**）、`crates/desktop/src/app/{features.rs,tests.rs}`。未改 `bridge.rs` / `web/src/bridge.generated.ts` / `mod.rs` / `reader.rs` / `modals.rs`。

## 做了什么

### core · 缓存结构（`model.rs`）

- `BookCompanionCache` 新增两个字段，均带 `#[serde(default)]`（结构体本身还有容器级 `#[serde(default)]`），旧 `state.json` / `glow.db` / 备份可继续反序列化：
  - `evidence: Vec<CompanionEvidence>` —— 可回跳引用；
  - `citation_issues: Vec<CompanionCitationIssue>` —— 被丢弃的引用与降级记录。
- 新增持久化形态 `model::CompanionEvidence`（id / number / chapter_index / chapter_title / chapter_href / paragraph_index / start_char / end_char / cfi / quote）与 `model::CompanionCitationIssue`（`Malformed` / `OutOfRange` / `Duplicate` / `Unanchored` / `Unstructured`，`#[serde(tag = "kind")]`），与 `book_context` 里的同名结构一一对应；`Unstructured` 记录「回复不是合法 JSON、已降级为按行解析」。
- 未动 `State`、会话字段与任何既有字段。

### core · 请求与输出（`mood.rs`）

- `generate_book_companion` / `Config::generate_companion` 增加 `epub_bytes: &[u8]` 参数（提示构造、闸 c、证据锚点都必须在本书真实 EPUB 上重建已读边界）。签名变更只有 desktop 一处调用方，已同步。
- **提示构造**改用 `book_context::build_companion_prompt`：书名/作者脱敏、每次请求随机 nonce 包裹正文、已读段落 `[§n]` 编号全部来自它；system 提示 = core 的 system_prompt + 追加的 `COMPANION_JSON_CONTRACT`（按主会话裁决 B，JSON 契约优先于 core 的「每行一条结论」，并要求 JSON 字符串值里带 `[§n]`、缺键用空数组/空字符串）。原 `COMPANION_INSTRUCTIONS`（会发送书名作者、引用旧 payload 标记）已删除。
- **输出闸**：新增纯函数 `finalize_companion_reply(parsed, prompt, ctx, raw)`，顺序为
  1. `verify_reply_within_read_boundary` → 命中未读独有词即 `Err(CompanionReplyDiscarded)`，**整条回答不进缓存**；错误类型是 `mood::CompanionReplyDiscarded`（`Display` = 「这次回答越过了你读到的位置，已整条丢弃。可以把范围缩到当前章节再试。」），不携带命中的未读词或回复原文，desktop 可 `downcast_ref` 做英文文案。
  2. 结构化解析（`parse_companion_json`，签名与行为未改）；不是合法 JSON 时走 `degraded_companion_cache`（story_summary = 各行去 `[§n]` 拼接，headline 默认文案，open_threads / characters / relations 留空）并追加 `CompanionCitationIssue::Unstructured`。
  3. 对**原始回复文本**跑 `resolve_companion_reply`，把 `evidence` / `dropped_citations` 映射进缓存。
  4. `strip_citation_marks` 把界面文案里的 `[§n]` / `【§n】` 全部剥离（编号只存在于提示与解析层，不渲染给读者）。
- 离线预览路径（`book_context::offline_companion_preview`）行为不变，只补了两个空字段。

### core · 授权编辑（`book_context.rs`）

仅两处、零行为变化（`offline_companion_preview` 的两个 `BookCompanionCache { … }` 字面量末尾各加 `evidence: Vec::new(),` + `citation_issues: Vec::new(),`，并带一行注释「离线预览不产生引用」）。当前 diff 行号：`crates/core/src/book_context.rs:1278-1280` 与 `1351-1353`（`git diff crates/core/src/book_context.rs` 只有这两块，+6 行）。原因：Rust 结构体字面量必须列全字段，给 `BookCompanionCache` 加字段后这两处必然编译失败。

### desktop · 共读抽屉（`features.rs`）

- `RefreshCompanion` 把本书 EPUB 字节带进工作线程（新增 `read_book_epub_bytes`，`build_book_spoiler_context_by_id` 改用它，避免重复读盘逻辑）。
- 异步返回的 `Err` 分支改用 `companion_error_text`：识别 `mood::CompanionReplyDiscarded` 时显示中/英文可解释文案，其余错误原样显示；被丢弃的回复不会进缓存，也不会进界面。
- 引用区落地：`companion_evidence_rows(cache)` 从 `cache.evidence` 生成条目（章节名 + 本地原文短摘录（≤64 字，超出加 `…`）+ CFI）；条目仍是 `role=button`、`tab_index(0)`、点击 / Enter / Space 发 `Action::Locate(cfi)`，不自动跳转、不抢焦点。
- 仅对 `cache.is_ai` 的回答渲染引用区（本地预览不产生引用，整段不出现）；无引用时显示「本次回答没有可回溯的引用」，不编造条目；`citation_issues` 含 `Unstructured` 时追加一行「本次回答未能整理成结构，已按原文逐行呈现。」。

### 测试

- core（`mood.rs`）新增 4 条：`companion_request_scrubs_identity_wraps_body_and_numbers_paragraphs`（真实回环请求体无书名/作者、nonce 成对、system 含 nonce 与 JSON 契约、`[§1..3]`、未读章不入 prompt、结构化字段保留、标记已剥离、离线预览无引用）、`companion_reply_past_read_boundary_is_discarded_without_leaking`（越界回答被丢弃、错误可 downcast、错误不含未读词）、`companion_citations_map_to_local_paragraphs_and_cfi_anchors`（`[§2]` → 本地原文段落 + CFI 反解回同一 start_char + 在已读边界内）、`companion_reply_without_citations_or_structure_is_deterministic`（JSON 无引用 → 证据空；非 JSON → 降级拼接、记 `Unstructured`、证据仍从行文本取）。
- core 改 2 条既有：`openai_compatible_chat_and_companion_json_parser_work` 改用真实合成书 + 新签名（断言 model / is_ai / characters / relations / skipped_future_chapters）；`stage03_p0_06_…` 的 0% 拒绝断言补 `&epub`。
- desktop（`tests.rs`）：`companion_evidence_skeleton_stays_empty_until_core_fields_exist` 替换为 `companion_evidence_rows_locate_source_and_never_fabricate_citations`（AI 回答无引用 → 无条目；有种引用 → `companion-evidence-0` 可点击，点击后 `sent_commands` 出现 `BridgeCommand::Locate { cfi: Some(证据 CFI) }`；动作固定为 `Action::Locate`）。回环 mock 的共读请求判定从 `【已读正文摘录】` 改为 `<book-data-`；磁盘陈旧缓存字面量补两个空字段。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p glow-core --all-features --locked` | **173 passed / 0 failed**（要求 ≥152） |
| `cargo test -p glow-reading --features ui-test --locked` | **141 passed / 0 failed**（要求 ≥130），含新 ui-test 与 `stage03_p0_04_p0_05_p0_06_…` 回环用例 |
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy -p glow-core --all-features --all-targets --locked` | 本 lane 文件零警告 |
| `cargo clippy -p glow-reading --features ui-test --all-targets --locked` | 仅 4 条**他人既有**警告（`tests.rs:11369/11378` online 空态用例的未用 `window`/`cx`），未改 |

二进制来源确认：共享 `target/` 下每次跑测试前先 `touch crates/core/src/lib.rs`；`cargo test -p glow-core --all-features --locked -- --list` 输出 173 条且包含本 lane 新增的 `mood::tests::companion_*` 4 条，desktop 侧运行结果里出现 `app::tests::companion_evidence_rows_locate_source_and_never_fabricate_citations`，确认跑的是本 worktree 的二进制。

## 与 DESIGN.md 的关系

- §5「用未读段独有词检查预览、请求、缓存与回复」：闸 c 首次进入生产请求路径（此前只有 core API + 单测）；命中即整条丢弃，不落缓存、不落界面。
- §5「按当前书、CFI、章节与进度重建可证的已读范围……无法定位拒绝发送」：提示与校验都在同一份 `parsed` + `ctx` 上做，`build_companion_prompt` 的 0% / 结构不一致 / 无可发送段落一律拒绝，没有新增放宽边界的路径。
- §8 第 16 项「严格按进度截断未来章节」：发给模型的只有 `build_companion_prompt` 选出的已读段落；测试断言未读章正文不进请求体。
- §8 第 13/14 项「引用可回跳」：引用条目点击发 `Action::Locate(cfi)`，CFI 锚点在 core 已对本书 OPF/DOM 反解校验且落在已读边界内。
- §2/§3 低密度与「不抢焦点」：引用区只在 AI 回答的前情页签出现，无引用时只有一行说明；条目不自动跳转、不自动聚焦；无打卡/排行/编号，`[§n]` 只存在于提示与解析层，不渲染。
- 留存契约（`docs/UI_TRIAGE_CONTRACT.md`）：`companion-tab-recap` / `companion-tab-graph` 两个入口与「打开先本地预览、主动分析才调模型」保持不变；人物图谱仍由 JSON 契约填充（未退化为空）。

## 风险与未完成项

1. **提示里并存两种输出格式**（core 的「每行一条结论」与追加的 JSON 契约）：按裁决 B 以 JSON 优先，但小模型合规率未实测；不合规时走降级路径并在 UI 明示，不会假装完整。
2. **闸 c 的误报/漏报**未在真实书库回归（与 R07「80% 而非 100%」一致，不承诺零剧透）；命中即整条丢弃，用户需要重试。
3. **证据 CFI 是段落起点 point CFI**（core-ai lane 的既有实现），引用条目跳到段落开头而不是高亮整段。
4. **缓存授权失效**（R07 §E 的 boundary fingerprint）仍未做：回退/多端同步后的旧缓存仍靠既有 `validated_companion_cache_for_book` + 运行时候界把关，本次未改。
5. **引用证据会随 `state.json` / `glow.db` 持久化与同步**：`quote` 是本地原文，等于把已读段落写进缓存；旧版本读新数据时忽略未知字段（serde 默认），反向兼容未逐端验证。
6. **引用区只在「前情提要」页签**，人物图谱页签没有引用区。
7. `citation_issues` 里除 `Unstructured` 外的丢弃原因（越界 / 重复 / 坏标记 / 无法锚定）只在 core 记录，UI 未展示。

## 需要主会话裁决的事项

1. 是否把被丢弃引用的原因（`OutOfRange` / `Duplicate` / `Malformed` / `Unanchored`）也渲染到引用区，还是保持「静默丢弃 + 只在 core 记录」。
2. 是否另开 lane 做缓存授权失效（boundary fingerprint + 展示前重算边界），这是 R07 §E 的 P0，本 lane 未做。
3. `mood::generate_book_companion` / `Config::generate_companion` 的签名已变为需要 `epub_bytes`：目前只有 desktop 一处调用方；若将来桥接或其他端要复用，需要确认是否改成接收 `ParsedEpubBook`（不可跨线程）或保持字节入参。
