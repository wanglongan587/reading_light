# 03　防剧透与异步请求

**上游**　01 的锁与失效时序、02 的票根和旧划线。依据 [D127、159–162、180–184](../../DESIGN.md) 和 [R20–22、148–155](../POST_DEV_AUDIT_REPORT.md)。仅连本地回环模拟服务，捕获生产请求序列化后的实际载荷，移除凭据。用两本有相同选句的合成 EPUB，分别植入已读正例、同章未读唯一句、未来章唯一句、跨书命中和无关手账标记。

## P0-04

- **原证据**　R20、151–155 实测。无定位、仅 0%、首章加 0%、第二章加 0% 分别返回含标题 3514、814、1214、2249 字符，末例 `cutoff=1 skipped=0`。`features.rs:2170–2196`、`core/book_context.rs:303–350,369–397`。基线已有。
- **调整范围**　用本书经验证的 CFI 与文本偏移核对章节和进度，同章精确截断，冲突取最早可证边界，去掉放宽范围的兜底。
- **反例与验收**　重放四组输入，再测缺失、损坏或异书 CFI、同章同整数百分比不同偏移、选区跨界、章名与进度矛盾。零进度不得附未读正文，无法定位拒发。对照逐字边界与请求次数，合法进度确实包含允许的前文，越界句和未来目录从预览至展示均不存在。

## P0-05

- **原证据**　R21 静态。返回按书 ID 覆盖，预览只比章名和整百分比，`resume_moment`、末条划线或旧海报缓存可能来自回退前。`features.rs:162–174,626–683,2199–2222,2237`、`reader.rs:520–548`。
- **调整范围**　绑定会话、书、位置、选择与请求代次，复查伴读、人物图谱、前情、划线回退、海报、缓存读写和展示。代次留在本地。
- **反例与验收**　后章先生成有效结果，再退回早章或同章早句。控制服务乱序返回、取消后重试、切到同文异书、锁定再解锁、重启重逢。原先合法但现已越界的返回不得写入、显示、制图或复用。无安全内容仅留位置。恰好 72 小时与超过 72 小时分别验自动纸签，收起可主动重开且不自动请求。

## P0-06

- **原证据**　R22 静态，原审计未发模型请求。预览声称有前文，发送只拼章名与百分比，构造失败仍可发，回复仅比文字。注脚、完读润色另走路径。`reader.rs:2017–2059,2103,2255`、`actions.rs:1391–1427,2277–2304`、`features.rs:1183–1208,1238–1260`、`core/mood.rs:82–88,154–159,201–212`。
- **调整范围**　逐入口核对已确认范围与实际载荷。选择、预览和发送分开，预览后状态变更需作废旧授权。共读、注脚、前情、分析与润色均复查，跨书命中只留本机。
- **反例与验收**　先召回异书划线和手账，再预览、确认、取消、断网与重试。构造失败、未确认、锁态或范围失效均零新增请求。有效请求仅含已预览的允许内容，禁止附跨书命中、其他手账、草稿、未来划线或目录。让模拟端回显输入并延迟旧回复，逐次比对返回、丢弃原因、缓存和最终可见文本。离线仍可批注与本地查词。

**交接**　按号交付位置与唯一句表、预览和脱敏请求体逐字段对照、服务收发次数、乱序时间线、缓存和展示证据。交 04 已读锚点边界供重排后复验，交 06 单条授权与失效反例。

---

## 整改执行记录 · 2026-12-14（第 1 轮，自测通过待独立复核）

- **时间与现场**：2026-12-14，仓库 `E:\reading_light`，分支 `main`，HEAD `790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（未提交、未暂存）。原 ` M web/dist/radio.js`、`?? docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）与只读目录 `target/cold-eye-1213/`、`target/smoke-check/artifacts/` 均未改动。全程隔离 `GLOW_ENV_FILE=<evidence>/isolated-missing.env` 与空 `OPENAI_API_KEY`，未读写用户真实书库、密钥或 `.env.local`。
- **负责缺陷**：`P0-04`、`P0-05`、`P0-06`（已全部在 `TRACKER.md` 标为 `FIXED_PENDING_VERIFICATION`）。
- **改动文件（9 个源码/测试文件）**：
  - `crates/core/src/book_context.rs`：新增 OPF `<spine>` + `html5ever` XHTML DOM 逐字索引映射、`resolve_cfi_in_epub` 严格 CFI 解析与 `[id]`/节点/UTF-16 偏移校验；移除 `resolve_read_boundary` 的 800/1200/3500 最小字符兜底与标题优先越界，改为缺失定位报错、0% 返回 0 字符、多信号冲突严格取最早 `(cutoff_chapter_index, cutoff_char_offset)`；新增 `build_verified_passage_scope`（越界选区拒发、跨界选区按已验证 DOM 文本截断至已读前缀）与 `is_cfi_within_boundary`；`extract_tts_segments` 独立起点定位保持新书听书能力不退化；`offline_companion_preview` 在 0% 时不伪造未读句。
  - `crates/core/src/mood.rs`：新增 `build_spoiler_safe_passage_payload` / `generate_passage_with_spoiler_context` 与 `build_spoiler_safe_footnote_payload` / `generate_margin_footnote_with_spoiler_context`，使真实线上载荷严格携带已验证允许选段与已读前文且禁止附带跨书记忆/手账/未来目录；`generate_companion` 拒发 0 字符空上下文。
  - `crates/desktop/src/app/mod.rs`：仅在本地运行时新增 `ReadPositionKey`、不可变授权预览态（`EchoAiPreviewState`、`FootnoteAiPreviewState`、`AuthorizedCompanionScope`）、单调递增代次（`session_seq`、`echo_selection_gen`、`echo_ai_req_gen`、`footnote_selection_gen`、`footnote_ai_req_gen`、`companion_req_gen`、`completion_letter_req_gen`）、`companion_runtime_bounds`、`last_discarded_ai_reason` 与可控测试 UTC 时钟 `test_utc_now`（不改持久化模型 `model.rs` 与桥接 v1 `bridge.rs`）；`ensure_shelf_resume_excerpt` 改走 `build_spoiler_safe_context`；抽离 `activate_book_session` 统一处理切书会话递增、72 小时重逢快照与过期状态清理；上锁 `invalidate_sensitive_state_on_lock` 同步递增全部 AI 代次并撤销全部预览与在途回调。
  - `crates/desktop/src/app/features.rs`：实现 `validated_companion_cache_for_book`（运行期比对精确 `(chapter_index, char_offset)`；跨重启无运行期偏移证明时，同章同整百分比拒不复用）与 `invalidate_stale_spoiler_state_for_book`；改造 `RefreshCompanion`、`OpenCompanionPoster`、`AskAiFootnote`、`GenerateAiCompletionLetter`（未完读书严格按 `is_cfi_within_boundary` 过滤划线，拒绝未来划线进入润色）及三路异步轮询校验（`req_gen`、`session`、`lock_epoch`、`selection_gen`、`book_id`、重建当前边界复验，失效记录 `last_discarded_ai_reason` 并不写库、不展示、不制图）。
  - `crates/desktop/src/app/actions.rs`：`BridgeEvent::Location` 更新后立即调用 `invalidate_stale_spoiler_state_for_book`；`BridgeEvent::Echo` / `Selection` / `Footnote` 递增对应选择与请求代次并作废旧预览；`Action::AskAiPassage` 强制锁态/未确认/构造失败/状态漂移均零请求，消费不可变 `AuthorizedPassageScope` 后调用 `generate_passage_with_spoiler_context`；`finish_ai_passage` 全维度复验后才展示并写手账；`Action::RevealSpoiler` 支持 `__echo_ai_preview`、`__footnote_ai_preview`、`__footnote_ai_cancel` 与 `__reunion_reopen`。
  - `crates/desktop/src/app/reader.rs`：`book_away_over_72h_at` 采用严格 `elapsed > Duration::hours(72)`（恰好 72h、缺时间、时钟倒退均不自动展开），在打开时快照 `__reunion_checked` / `__reunion_eligible` 防止会话内转场/改排版/电台返回重复触发；`reunion_hint` 仅使用通过 `validated_companion_cache_for_book` 的 `resume_moment` 或通过 `is_cfi_within_boundary` 的最新划线，无安全内容仅留位置；工具抽屉新增「久别重逢」入口（`__reunion_reopen`）供收起后主动重开且零 AI 请求；回响与注脚抽屉预览直接渲染不可变授权对象，构造失败隐藏发送键。
  - `crates/desktop/src/app/shelf.rs`：书架续读摘要同样按 `is_cfi_within_boundary` 与 `validated_companion_cache_for_book` 过滤，防止回退后泄漏未来划线或旧 `resume_moment`。
  - `crates/desktop/src/app/tests.rs`、`e2e/tests/ai_spoiler_e2e.rs`：依据 D162/D184 裁决更新 6 条旧冲突测试（加核心 1 条共 7 条，均已留存失败轨迹），并新增 `stage03_p0_04_strict_boundary_zero_progress_conflicts_and_cfi_verification`、`stage03_p0_06_loopback_wire_payloads_carry_verified_read_context_without_spoilers` 与 `stage03_p0_04_p0_05_p0_06_full_spoiler_loopback_and_async_timeline`。

### 隔离样本与唯一句表

1. **原审计样书（只读）**：`target/fixtures/book.epub`（2 章：`第一章 窗边`、`第二章 明天`）。
2. **双合成 EPUB（同选句对照）**：
   - `合成书甲`（`book_a`）：
     - 已读正例：`READ_POS_ALPHA_A：港口雾灯在夜色里微微闪烁，远方轮渡慢慢靠岸。`（ch0 `p0`）
     - 同章未读唯一句：`SAME_CH_UNREAD_BETA_A：同章未读剧透，钥匙藏在船长袖口。`（ch0 `p2`）
     - 未来章唯一句：`FUTURE_CH_GAMMA_A：未来章大结局剧透，守灯人就是失踪兄长。`（ch1 `p0`，章名 `第二章 终局密信`）
     - 书内划线：ch0 安全划线（`READ_POS_ALPHA_A`）+ ch1 未来划线（`FUTURE_CH_GAMMA_A`）
   - `合成书乙`（`book_b`）：含与甲完全相同的选句 `港口雾灯在夜色里微微闪烁，远方轮渡慢慢靠岸。`，并植入跨书划线唯一标记 `CROSS_BOOK_HIT_SECRET_B`。
   - **本地手账与草稿隔离标记**：无关手账 `UNRELATED_JOURNAL_SECRET_MARK`、未保存草稿 `UNSAVED_JOURNAL_DRAFT_SECRET`。

### 修复前后对比（入口 / 步骤 / 预期 / 实际）

#### 1. P0-04 已读边界与 CFI 校验（`repro-before.log` vs `repro-after.log`）

| 输入场景 | 修复前实际（`repro-before.log`） | 预期（D184） | 修复后实际（`repro-after.log`） |
|---|---|---|---|
| `fixture`: `ch=None, p=None` | `OK cutoff=0 pct=38 excerpt=3514` | 无法定位拒发 | `ERR(缺少有效的阅读定位，无法确认已读范围)` |
| `fixture`: `ch=None, p=0.0` | `OK cutoff=0 pct=1 tail=800 excerpt=814` | 0% 不附未读正文 | `OK cutoff=0 offset=0 pct=0 skipped=1 tail=0 excerpt=0` |
| `fixture`: `ch=ch0, p=0.0` | `OK cutoff=0 pct=1 tail=1200 excerpt=1214` | 0% 不附未读正文 | `OK cutoff=0 offset=0 pct=0 skipped=1 tail=0 excerpt=0` |
| `fixture`: `ch=ch1, p=0.0` | `OK cutoff=1 pct=1 skipped=0 excerpt=2249` | 冲突取最早，0% 不附正文 | `OK cutoff=0 offset=0 pct=0 skipped=1 tail=0 excerpt=0` |
| 合成书 `ch0` 早 CFI vs `ch1` 章名 + `80%` | `cutoff=1 skipped=0`，泄漏同章/未来章/未来目录 | 冲突取最早 `ch0` 偏移 | `cutoff=0 offset=41 pct=10 skipped=1`，含正例、零泄漏 |
| 异书/损坏 CFI（如 `[foreign]`、越界节点/偏移） | 忽略 CFI 回退章名/进度 | 严格拒绝 | `ERR(CFI 元素标识与本书不匹配)` 等 |
| 同章同整数百分比（`2%`）不同偏移（`:20` vs `:26`） | 同整百分比混为一谈且 `.max(1200)` | 逐字区分截断 | `ctx_a.cutoff_char_offset < ctx_b.cutoff_char_offset`，前句不含「听见钟声」、后句含 |
| 跨界选区（`:0..:32` 跨 `:20`）与越界选区（`p2` / `ch1`） | 未校验，原样外发 | 跨界截断允许前缀，越界拒发 | `truncated_selection=true` 仅留允许前缀；越界与未来章均返回 `Err` |

#### 2. P0-05 回退失效、乱序时序、缓存/海报与 72 小时重逢（`test-desktop-ui.log`）

- **后章生成有效伴读缓存后回退早章**：`book_a` 在 ch1（`99.5%`）经回环服务生成 `COMP_CH2_RESUME_FUTURE_SENTINEL`，发 `BridgeEvent::Location` 退回 ch0（`8%`）后，`book.companion` 立即清空、`Action::OpenCompanionPoster` 拒出图（`active_quote_card().is_none()`）。
- **乱序延迟回复时间线**：
  1. ch1 伴读请求在回环服务端 `gate_comp` 挂起 → 退回 ch0 → 释放延迟回复 → 丢弃，`last_discarded_ai_reason = Some("companion_discarded:rewound_past_request_boundary")`，`book.companion` 仍为 `None`。
  2. `book_a` 段落共读请求在 `gate_switch` 挂起 → 切至同选句 `book_b` → 释放延迟回复 → 丢弃，不写入 `book_b` 的 `echo` 或手账。
  3. `book_a` 段落共读请求在 `gate_cancel` 挂起 → `Action::CancelAiPassage` → 释放延迟回复 → 丢弃，`last_discarded_ai_reason = Some("passage_discarded:stale_request_generation")`。
  4. 锁定→解锁：旧 `lock_epoch` 与旧 `req_gen` 在所有 4 路 AI 回调中均被丢弃。
- **重启同章同百分比缓存复验**：清除 `companion_runtime_bounds` 模拟重启加载旧盘同章同整百分比 `book.companion`（含 `STALE_DISK_SAME_CH_SAME_PCT_LEAK`），`activate_book_session` 打开时立即作废，重逢纸签绝不显示该内容。
- **72 小时重逢边界**：可控 UTC 时钟 `test_utc_now` 实测：恰好 `72h` → `is_reunion_eligible == false`；时钟倒退 `+2h` → `false`；严格 `72h + 1s` → `true` 且 `reunion-banner` 展示（零 AI 请求）；点 `DismissReunion` 隐藏 → 经「工具 → 久别重逢」（`__reunion_reopen`）主动重开可见且零 AI 请求。

#### 3. P0-06 预览与回环请求体逐字段对照及服务端计数（`repro-after.log`、`test-core.log`、`test-desktop-ui.log`）

- **零请求门禁验证**：本地已召回跨书命中 `CROSS_BOOK_HIT_SECRET_B` / 手账 `UNRELATED_JOURNAL_SECRET_MARK` 且草稿含 `UNSAVED_JOURNAL_DRAFT_SECRET` 时，依次触发未确认 `AskAiPassage`、无定位预览后发送、0% 预览后发送、预览→取消→发送、预览→位置变化→发送、锁态预览与发送、未确认 `AskAiFootnote`，回环服务端计数严格保持 **0 次新增请求**。
- **真实回环载荷逐字段核对**（认证头为空/仅连 `127.0.0.1:0`）：
  - **段落共读（`req #1`）**：载荷 JSON 字段为 `book_title`、`cutoff_chapter`、`progress_percent`、`skipped_future_chapters`、`selected_passage`（已验证允许段）、`read_context_excerpt`（真实已读前文，含 `READ_POS_ALPHA_A`）；无 `past_memories`，零含 `SAME_CH_UNREAD_BETA_A` / `FUTURE_CH_GAMMA_A` / `第二章 终局密信` / `CROSS_BOOK_HIT_SECRET_B` / `UNRELATED_JOURNAL_SECRET_MARK` / `UNSAVED_JOURNAL_DRAFT_SECRET`。
  - **纸边注脚（`req #2`）**：两步预览确认后发出，载荷 JSON 字段为 `book_title`、`cutoff_chapter`、`progress_percent`、`skipped_future_chapters`、`selected_term`（`"雾灯"`）、`read_context_excerpt`（含 `READ_POS_ALPHA_A`），零越界与零隐私泄漏。
  - **完读润色（`req #3`）**：未完读书在 ch0 进度触发 `GenerateAiCompletionLetter`，载荷含 ch0 安全划线 `READ_POS_ALPHA_A`，严格排除 ch1 未来划线 `FUTURE_CH_GAMMA_A` 与跨书/手账/草稿。
  - **异常与离线能力**：服务端注入 `500 Internal Server Error` 后保留选文便于重试；离线/无请求下 `SaveHighlightNote` 与 `OpenFootnote("豁然开朗")` 离线词典均正常完成，服务端计数零增长。

### 旧测试与设计冲突裁决记录（保留失败轨迹）

共 7 条既有测试依赖 P0-04/05/06 的旧放宽逻辑，在实施生产修复后先运行保留失败轨迹，再依 D151/D162/D184 补足反例与正例并更新：

| 旧用例 | 旧断言与失败轨迹 | 设计条文 | 冲突原因 | 仍须保护的行为 | 新断言与复验结果 |
|---|---|---|---|---|---|
| `book_context::tests::spoiler_guardrail_excludes_future_chapters` | `0.30` 进度（28/96 字）下断言 `preview.characters` 含 `苏晚`（位于第 30 字后）；见 `core-conflict-trail.log` | D184、R20 | 旧 `.max(1200)` 兜底把未读的同章后文全部吞入 | 同章未读截断 + 已读章人物提取 + 未来章排除 | 新增 `0.30` 排除未读句反例 + `0.45`/验证 CFI 读完首章正例，通过 |
| `e2e::ai_companion_strictly_truncates_future_unread_chapters_across_chat_and_responses` | `0.45` 进度下断言含 `MARKER_CH2_CURRENT_READ`（末尾落于第 128 字，0.45 为 127 字）；见 `e2e-conflict-trail.log` | D184、R20 | 依赖旧 `.max(1200)` 吞入整章第二章 | Chat/Responses 双端截断 Ch3/Ch4 与 `store:false` | 保留 `0.45` 不泄漏第二章未读尾句反例 + `0.48` 正例双端回环通过 |
| `app::tests::direct_colored_highlights_notes_echo_and_ai_passage_work_without_journal_spam` | 无定位书籍不经预览直接 `AskAiPassage` 期望 `echo_ai_rx.is_some()`；见 `desktop-conflict-trail.log` | D162、D184 | 绕过定位检查与两步预览确认 | 彩色划线、批注编辑、无手账刷屏、无模板诗 | 先验未确认/无定位零请求反例，再设已读 CFI + 两步预览确认正例，通过 |
| `app::tests::stale_ai_passage_and_failed_note_event_preserve_active_state` | 切至段落 B 后旧段落 A 迟到结果仍断言 `journal.len() == 1`；见 `desktop-conflict-trail.log` | D151、D184 | 迟到过期选区回复不应落盘写入手账 | 段落 B 视图与 `echo_saved=false` 不受污染、批注失败保草稿 | 更新为 `journal.len() == 0` 且记录 `last_discarded_ai_reason`，通过 |
| `app::tests::mixer_companion_tts_and_github_sync_ui_render_and_keep_secrets_out_of_state` | 无定位 0% 书籍直接 `OpenCompanionPoster` 断言 `active_quote_card().is_some()`；见 `desktop-conflict-trail.log` | D184 | 依赖旧 3500 字兜底在未读新书伪造缓存与海报 | 混音、伴读、海报、TTS、AI/同步设置全链路 | 先验无定位拒出图反例，再设已读位置重开伴读出图正例，通过 |
| `app::tests::slice3a_sidebar_auto_collapses_on_reader_and_study_paper_hero_and_catalog_sort_work` | 设冲突位置 `cfi=/6/2!/4/2/1:0`（偏移 0）+ `progress=0.32` 期望缓存非空章节摘录；见 `desktop-conflict-trail.log` | D184 | 冲突应取最早边界 `(0, 0)`，零字符不得附正文 | 侧栏折叠、书房续读卡、0 FPS、公版馆心情重排 | 先验冲突偏移 0 不泄漏摘录反例，再设有效已读 CFI 正例缓存摘录，通过 |
| `app::tests::slice3b_borderless_reader_two_stage_ink_margin_slip_and_spoiler_guard` | 设 `cfi=/6/2!/4/2/1:0` + `progress=0.35` 后选 `/6/2!/4/4,/1:0,/1:10` 期望发送按钮可用；见 `desktop-conflict-trail.log` | D184、R22 | 选区位于最早边界 `(0,0)` 之后，属越界选区 | 静读、微墨条、Top-1 FTS5、草稿追加、两步确认、回退清缓存 | 调整测试初始阅读 CFI 为 `/6/2!/4/4/1:60`（与 35% 及选区一致），通过 |

### 命令与退出码（均在隔离环境执行）

| 命令 | 轮次 / 阶段 | 退出码 | 结果摘要 | 证据路径 |
|---|---|---:|---|---|
| 编译并运行 `probe_before.rs`（修复前） | 第 1 轮 · 修复前 | `0` | 完整复现 R151–155 四组越界字数及 P0-06 载荷缺前文 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/repro-before.log` |
| `cargo test -p glow-core`（修复后未改旧测试） | 第 1 轮 · 冲突取证 | `101` | 留存 `spoiler_guardrail_excludes_future_chapters` 失败轨迹 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/core-conflict-trail.log` |
| `cargo test -p glow-e2e`（修复后未改旧测试） | 第 1 轮 · 冲突取证 | `101` | 留存 `ai_companion_strictly_truncates...` 失败轨迹 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/e2e-conflict-trail.log` |
| `cargo test -p glow-reading --features ui-test`（修复后未改旧测试） | 第 1 轮 · 冲突取证 | `101` | 83 通过 / 5 条旧冲突失败轨迹留存 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/desktop-conflict-trail.log` |
| 编译并运行 `probe_after.rs`（修复后） | 第 1 轮 · 复验 | `0` | 4 组原反例与合成反例全清零，回环载荷含允许前文且零泄漏 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/repro-after.log` |
| `cargo test -p glow-core --features network` | 第 1 轮 · 终验 | `0` | 95/95 通过（含 P0-04/P0-06 新单测与回环、bridge v1 门禁） | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-core.log` |
| `cargo test -p glow-mobile-ffi` | 第 1 轮 · 终验 | `0` | 5/5 通过 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-mobile-ffi.log` |
| `cargo test -p glow-e2e` | 第 1 轮 · 终验 | `0` | 20/20 通过（含 Chat/Responses 双端防剧透回环） | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-e2e.log` |
| `cargo test -p glow-reading --features ui-test` | 第 1 轮 · 终验 | `0` | 89/89 通过（含双合成书全链路回环、乱序、72h 重逢） | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-desktop-ui.log` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 第 1 轮 · 终验 | `0` | 全工作区零警告、零错误 | `target/remediation-evidence/20261214-004844/stage-03/attempt-1/clippy.log` |

- **未测范围与下游注意点**：
  - 真实外部云端模型服务（OpenAI / DeepSeek / Qwen 等）未调用，本轮所有网络校验均基于本地回环模拟服务（`127.0.0.1:0`）；真实 WebView2 原生窗口端到端重排与选区联动留待阶段 04/05/09。
  - **交 04**：`glow_core::book_context::resolve_cfi_in_epub` 与 `build_spoiler_safe_context` 现以经验证的精确 `(cutoff_chapter_index, cutoff_char_offset)` 作为已读锚点，阶段 04 重排与模式切换需确保回传的 `location.cfi` 在本章 DOM 内合法且不跨章漂移。
  - **交 06**：`EchoAiPreviewState` / `FootnoteAiPreviewState` 的不可变单条授权与状态变更作废模式可直接供阶段 06（P0-12 已存手账单条心情授权与失效反例）复用。


### 独立只读复核记录（阶段 03 · 第 1 轮 · PASS · 2026-12-14 02:17:03）
- **结论**：`PASS`（独立只读 Agent 复核，未修改任何源码）
- **核验生产路径**：crates/core/src/book_context.rs、crates/core/src/mood.rs、crates/desktop/src/app/mod.rs、crates/desktop/src/app/actions.rs、crates/desktop/src/app/features.rs、crates/desktop/src/app/reader.rs、crates/desktop/src/app/shelf.rs、crates/desktop/src/app/tests.rs、e2e/tests/ai_spoiler_e2e.rs、docs/remediation/03_SPOILER.md、docs/remediation/TRACKER.md、docs/remediation/DECISIONS.md、docs/remediation/HANDOFF.md
- **核验运行证据**：target/remediation-evidence/20261214-004844/stage-03/attempt-1/repro-before.log (exact R151-155 counts 3514/814/1214/2249, cutoff=1 skipped=0, synthetic leaks, P0-06 missing read context)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/repro-after.log (unlocated rejected, all 0% cases return 0 unread chars, conflict takes earliest ch0 offset, foreign CFI rejected, wire payloads carry verified read context with zero leaks)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/probe_before.rs & probe_after.rs (isolated synthetic EPUB + target/fixtures/book.epub + 127.0.0.1:0 loopback)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/core-conflict-trail.log (exit 101 failure trail before old-test updates)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/e2e-conflict-trail.log (exit 101 failure trail for ai_companion_strictly_truncates_future_unread_chapters_across_chat_and_responses)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/desktop-conflict-trail.log (exit 101 failure trail for 5 old desktop tests vs D151/D162/D184)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-core.log (95/95 passed including P0-04/P0-06 tests and bridge v1 contract test)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-mobile-ffi.log (5/5 passed)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-e2e.log (20/20 passed including Chat & Responses spoiler-free checks)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/test-desktop-ui.log (89/89 passed including stage03_p0_04_p0_05_p0_06_full_spoiler_loopback_and_async_timeline with deterministic mpsc channel gates and test_utc_now)、target/remediation-evidence/20261214-004844/stage-03/attempt-1/clippy.log (0 warnings, 0 errors across workspace --all-targets -D warnings)、git diff HEAD -- crates/core/src/model.rs crates/core/src/bridge.rs web/src/bridge.generated.ts web/dist/radio.js (empty diff; contract red lines intact)、SHA-256 verification of docs/POST_DEV_AUDIT_REPORT.md (FDBC15AD...) and web/dist/radio.js (EE01D1E1...) confirmed untouched
- **未决风险/备注**：External cloud LLM providers were not called; all wire-payload, error, and out-of-order delay checks ran against local 127.0.0.1:0 loopback mock servers with isolated GLOW_ENV_FILE and empty OPENAI_API_KEY.；Live WebView2 native window reflow and selection CFI round-trip remain for stages 04, 05, and 09.；Evidence timestamps show test-mobile-ffi.log (02:00:21), test-e2e.log (02:01:03), and repro-after.log (02:01:07) ran ~2 minutes before the final cleanup edit to book_context.rs (02:02:59), though test-core.log (02:03:30, 95/95), test-desktop-ui.log (02:08:38, 89/89), and workspace clippy (02:08:40) all passed after all edits; stage 09 full regression will re-run the complete suite.；Lock->unlock discard of stale pre-lock lock_epoch/req_gen is implemented identically across all 4 AI callbacks (passage, companion, footnote, completion letter), while stage 03's new desktop test directly gated rewind/book-switch/cancel and tested lock-blocking/unlock (relying on stage 01/02 tests for post-unlock stale-epoch injection on mood/passage/completion letter rather than a separate gated lock->unlock case for companion/footnote).

---

## 2026-12-15 · 记录级裁决（N-02：已完读书润色跳过边界过滤）

- **来源**：阶段 10 第 1 轮独立终审记录级退回项 N-02（责任阶段 03）。终审指出 `crates/desktop/src/app/features.rs` 的 `GenerateAiCompletionLetter` 对 `book_is_finished_for_completion` 为真的书（含读者**手动置「完读」**状态）发送全部划线、不做进度过滤；载荷仅含读者亲手划线的句子与时长，不含未读正文，终审判定**无实质剧透泄露、不构成否决**。
- **裁决（已写入 [DECISIONS.md](DECISIONS.md)）**：**完读状态（含手动标记）视为已读证明，完读信润色载荷仅限读者自有划线。**
  - 语义：手动置「完读」是读者显式声明已读，不应再被进度边界二次否决；`book_is_finished_for_completion` 为真时不再做 `is_cfi_within_boundary` 过滤。
  - 边界：载荷**仅限读者亲手划线的句子与阅读时长**——不含未读正文、不含跨书命中、不含草稿、不含其他手账；未完读书仍严格按已验证 CFI 边界过滤，所选划线越界仍拒发。
- **代码改动**：**无**（本条为记录级裁决，不改生产逻辑、不改任何既有断言）。
- **未测范围**：真实外部 AI 服务维持「未测」声明，回环 / 模拟结果不冒充实测。
