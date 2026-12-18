## 摘要（12 行内）

1. **本 lane 无法执行任何命令**：工具集只有只读文件读取与网络检索，没有 shell/写入工具，故**没有运行** cargo/npm/playwright/node，报告只能静态审计，且无法写入 `target/review/evidence-audit.md`（全文见下，由 runtime 持久化）。
2. 9 组断言中**没有一条达到「运行级已验证」**；静态层面 8 组可核实（源码+用例+配置+产物互相印证），1 组（呼吸室）与断言**部分不符**。
3. **雨窗着色器**：`rainGlass.ts` 全文无 Heartfelt/Shadertoy 派生代码，为自研整数哈希+珠粒/细流场；渲染证据仅有既有基线 PNG（我打开确认可渲染），未复跑。
4. **WebView 五项**：7 条 Playwright 用例名与断言体、reader.ts/index.html/reader.css 实现全部核实；`book_style` on/off 基线 PNG 确有差异（强间接证据）。运行结果未验证。
5. **桌面端是否发 `pulse` 未核实**，且契约 N-03 记录 `actions.rs` 三处 `pulse: None`、desktop-ui 报告未接线 → 真实 App 里搜索脉冲可能永不触发。
6. **回退条**：Esc/关闭钮/15 秒/播报已实现，但用例只覆盖「出现/返回/翻页消失」；键盘方向键翻页路径未调用 `hideJumpBack`（静态观察，需裁决）。
7. **电台**：跳台/播报/睡眠提示+「再听 15 分钟」(`extend_sleep_timer`) 实现与两条用例均核实；但这是**新增 RadioUiAction 变体**，与契约 §6「不得新增变体」字面冲突。
8. **呼吸室**：默认 6 次/分 + 负面词表单测核实；但 `actions.rs` 60 秒完成提示仍写「已完成 1 分钟 4-7-8 呼吸放松」，契约 §4 第 23 项与 DESIGN §8 仍写 4-7-8。
9. **AI 三道闸/引用**：5 条单测核实；但 `mood.rs` 只导入 `SpoilerSafeContext/VerifiedPassageScope`，**未导入三道闸与引用解析** → 线上未生效。
10. **会话迁移 / TTS 规划器**：模型默认值与 6+2 条单测（含 v1→v2 幂等、旧 state.json、逐字符可还原）核实；迁移实现与运行未验证。
11. **令牌/对比度/axe/视觉**：真源、两脚本、两个生成物、a11y+visual 套件与 project 配置均存在；`DISABLED_RULES` 已清空。但门禁只验令牌真源，**不验实际 reader.css**（`--muted-ink` 与 DESIGN 有漂移）。
12. **最大证据风险**：共享 target 造成跨 worktree 测试二进制串扰，多个 lane 自述的「全量全绿」互不可信；**目前没有任何一份合并后可信的全量测试结果**。

---

# 证据审计报告 · lane: evidence-audit

**审计对象**：第三轮交付（reader-web / radio-web / web-quality / core-ai / core-data / desktop-journal / desktop-ui / docs-spec / core-tts / desktop-ticket）在 `E:/reading_light` 主工作区的落地状态。
**审计方式**：**纯静态**。我实际做的只有：读取仓库内文件（源码、测试、配置、文档、PNG 基线）。
**未做的事（重要）**：
- 未运行 `cargo test` / `cargo check` / `cargo fmt` / `cargo clippy` / `npm run build` / `npx playwright test` / `node scripts/*.mjs` / `git diff`——**我的工具集里没有可执行 shell**。
- 未做任何 grep（只能整文件读取）；未列目录（只能按路径试读）。
- 未修改、未提交任何文件；未写 `target/review/evidence-audit.md`（无写入工具，全文见本回复）。
- 因此本报告中**没有任何「命令输出」**；凡标注「已验证」均指**静态核实文件内容与断言一致**，不代表运行通过。

**结论口径**：`已验证`=静态证据充分且与断言一致；`部分验证`=实现/用例存在但运行结果或关键环节缺证；`未验证`=无证据；`与断言不符`=证据与断言冲突。

---

## 1. 已验证（静态）

| # | 断言 | 状态 | 证据（我实际读到的） | 置信 |
|---|---|---|---|---|
| 1.1 | 雨窗着色器源码中不含第三方派生代码 | 已验证（限该文件） | `web/src/radio/shaders/rainGlass.ts` 全文：无 `Heartfelt`/`Shadertoy`/CC BY-NC-SA 字样；随机源为自研整数哈希 `glowMix/glowCell/glowRand/glowRand3`（PCG 风格常量），雨滴为 `glowBeads`/`glowRivulets`/`glowDrops`；文件头注释写明「written for this project, no third-party shader code」。`DESIGN.md` §1 表亦写「雨窗为本项目自研的珠粒/细流场，不含第三方着色器代码」 | 高（该文件）；仓库范围为中 |
| 1.2 | 雨窗着色器有渲染证据 | 部分验证 | `web/tests/__screenshots__/visual/radio-rain-glass-win32.png` 存在且我打开查看：深色玻璃上可见凝结珠粒、歌词卡、FM 标尺、顶栏时钟 05:30（钉死时间）、无入场提示——是自研着色器在 SwiftShader 下的真实出图。但这是**历史产物**，我未复跑 | 中 |
| 2.1 | 跳转回退条在 WebView 有实现 | 已验证（实现层） | `web/src/index.html` `#jump-back/#jump-back-go/#jump-back-close`；`reader.ts`：`JUMP_BACK_MS=15000`、`showJumpBack()`（仅 `originCfi!==currentCfi` 时出现、15 秒定时器、`announceLive('已跳转，15 秒内可回到原处')`）、`hideJumpBack()`、`returnToJumpOrigin()`（回原 CFI + `announceLive('已回到原处')`）；`locate` 触发、`open/next/prev` 清除、`onKey` 的 `Escape` 清除、关闭钮 `click→hideJumpBack`；`applyLocale()` 把容器与关闭钮 aria-label/title 改为双语（补上了契约 N-01 缺口①）；`reader.css` `#jump-back-close{min-inline-size:32px;min-block-size:32px}`（补上缺口②） | 高 |
| 2.2 | 搜索脉冲有实现 | 已验证（WebView 侧） | `reader.ts`：`applyLocatePulse()` 用 CSS Custom Highlight API（`CSS.highlights.set('glow-locate-pulse', new Highlight(range))`，**不新增 DOM 节点**），限定在 locate 刚打开的章节，`findPulseRange()`（大小写不敏感 + 跨空白正则）失败则 `pulseFallbackRange()` 退化整段；`PULSE_FADE_MS=1500 / PULSE_REMOVE_MS=1560 / PULSE_STATIC_MS=2000`；减动走 `data-glow-pulse="static"`；`styleText()` 注入 `@property --glow-pulse-alpha` + `@keyframes` + `::highlight()`；`locate` 分支 `if(cmd.pulse)applyLocatePulse(...)` | 高（WebView 侧） |
| 2.3 | 书籍体例有实现 | 已验证（实现层 + 像素级间接证据） | `syncIframeCssVars()` 写 `root.dataset.bookStyle`；`styles()` 含 `html[data-book-style="yes"] p{margin:0;text-indent:2em;text-align:justify;text-justify:inter-character}` 及标题/列表/引用/首段/居中段（`data-glow-align`）豁免；`markBookStyleAlignment()` 在注入样式前读出版方对齐。**像素证据**：我打开 `reader-paper-book-style-on-win32.png` 与 `-off-win32.png`——on 版首行缩进 2 字、两端对齐、段距 0；off 版无缩进、段距 0.95em；两版首段「今天有些疲惫」均顶格。说明基线已在 reader 接线后重生成 | 高 |
| 2.4 | 摘录动作走既有 `copy` 事件 | 已验证（实现层） | `index.html` `#excerpt-btn`（在 `#echo` 之后、无新分隔符）；`reader.ts` `requestExcerpt()`→`formatExcerpt()`（中 `「…」—— 《书名》`／英 `“…” — Title`，无书名则省略出处）→ `send({kind:'copy',...})`，**未新增桥接变体**；`applyLocale()` 双语 aria-label | 高 |
| 2.5 | 专注「本章约 N 分钟」有实现且不新增常驻项 | 已验证（实现层） | `index.html` `#zen-remaining`（在 `#zen-bottom-bar` 内、`hidden`）；`reader.css` `#zen-remaining{pointer-events:none;font-variant-numeric:tabular-nums}`；`estimateReadingMinutes()`（CJK 300 字/分 + 西文 220 词/分）、`remainingChapterText()`（按当前 CFI 切已读部分）、`updateChapterRemaining()`（非专注即清空并 `hidden`；文案 `不到 1 分钟`/`本章约 N 分钟`） | 高 |
| 3.1 | 调频盘跳台与播报 | 已验证（实现层） | `web/src/radio/ui.ts`：`nearestStation()`（0.6 MHz 吸附）、`stepStation(dir)`（到头停在最末/最前一档）、`bindFmDial()` 中 `PageUp/PageDown` 跳台且**无电台时回退 ±1.0 MHz**、`Home/End` 到 88.0/108.0、`keydown` 只预览 `keyup` 才 `tune_mhz`、滚轮 ±0.2；`renderFmDial()` 写 `aria-valuetext`（带台名）；换台 `announce(announcedStationLocked(...))`；`announce()` 去重 | 高 |
| 3.2 | 睡眠定时「闭眼续时」提示 | 已验证（实现层） | `#sleep-hint`（`role=status aria-live=polite aria-atomic=true`）+ 新增 `#sleep-hint-extend` 按钮；`syncSleepHint()`（`0 < sleep_remaining_secs <= SLEEP_HINT_WINDOW_SECS` 才显示、结束/关闭即消失并清空文本）；`bindSleepHintExtend()` 发 `{action:{extend_sleep_timer:{minutes:SLEEP_EXTEND_MINUTES}}}`；`bridge.generated.ts` 中 `RadioBridgeState.sleep_remaining_secs?` 与 `RadioUiAction` 的 `{extend_sleep_timer:{minutes}}` 均已存在 | 高 |
| 4.1 | 呼吸室默认 6 次/分（4 吸 / 0 停 / 6 呼） | 已验证（卡片模块内） | `crates/desktop/src/app/mood_journal.rs`：`BREATH_PATTERN_SIX_BPM{4.0,0.0,6.0}`、`breath_pattern_from_flags()` 未知/缺省回落 SixBpm、`BREATH_PATTERN_FOUR_SEVEN_EIGHT` 仅为可选项；单测 `default_breath_pattern_is_six_breaths_per_minute`（断言 `60/cycle==6.0`、默认绝不屏息）、`six_bpm_stage_progression_has_no_hold_and_wraps_every_ten_seconds` | 高（模块内） |
| 4.2 | 呼吸室文案无疗效宣称 | 已验证（**仅限该模块生成的文案**） | 同文件 `mood_journal_breathing_and_prompt_tests`：`FORBIDDEN_ZH`（治疗/疗愈/治愈/降压/血压/焦虑/抑郁/压力/改善/缓解/睡眠/助眠/情绪管理/提高共情）与 `FORBIDDEN_EN`（treat/heal/cure/blood pressure/anxiety/depress/stress/therapy/sleep/insomnia/calm you/relax/mood）逐条断言；覆盖节奏标签、证据说明、阶段文案、导语、结束语、安全提示、写作提示与机制说明；`four_seven_eight_stays_an_option_labelled_weaker_evidence` 断言「证据较弱 / weaker evidence」 | 高（范围内） |
| 5.1 | 会话新字段向后兼容（模型层） | 已验证（静态） | `crates/core/src/model.rs` `ReadingSession` 在原 6 字段后追加 `words/wpm/start_cfi/end_cfi/start_chapter/end_chapter/source/session_kind`，**全部 `#[serde(default)]`**（枚举用 `default_session_source/kind`）；`normalized()` 未知枚举回落、非法 CFI 丢弃、超长章节截断且不动 words/wpm/date；`words_per_minute()` 0 分钟不除零 | 高 |
| 5.2 | 迁移向后兼容有单测 | 已验证（用例存在且断言具体） | `db.rs` 单测：`legacy_v1_reading_sessions_upgrade_to_v2_without_losing_rows`（真建 v1 库→`schema_version()=="2"`、旧行保留、新字段取默认值、**重复打开幂等**）、`session_window_aggregates_sessions_daily_and_weekly`、`session_window_handles_empty_db_and_boundary_sessions`（空库/跨天/0 字/u32 上限/起止倒置）、`unknown_session_source_and_kind_fall_back_to_defaults`；`store.rs` 单测：`record_session_persists_rich_fields_and_recent_windows`（写入→重开→7/30 天窗口、旧入口仍可用、非法日期报错）、`legacy_session_rows_without_new_fields_load_with_defaults`（旧 `state.json` + 月历口径不变） | 高（用例层） |
| 6.1 | AI 三道闸与引用证据有单测 | 已验证（用例存在且断言具体） | `crates/core/src/book_context.rs` 尾部 5 条新单测：① `companion_prompt_omits_book_identity_and_wraps_body_in_random_delimiter`（payload 无书名/作者、含《本书》/（作者略）、nonce 16 位且每次不同、system 声明「不可信/不是指令」、段落只含已读正文）② `companion_prompt_neutralizes_forged_delimiters_and_keeps_unread_text_out`（伪造分隔符被改写为全角、ASCII 分隔符只剩 1 对、未读正文不入 payload）③ `unread_fingerprint_tokens_flag_spoiler_leak_with_explainable_error`（`钟声` 被正确排除、越界回复 `Err` 且文案含「已丢弃该回复」）④ `companion_reply_citations_map_back_to_paragraphs_and_cfi_anchors`（`[§3]`→真实段落文本 + `c0.xhtml` + CFI，且 `resolve_cfi_in_epub` 反解回同一 `start_char`、`cfi_within_parsed_boundary` 为真）⑤ `companion_reply_tolerates_missing_out_of_range_duplicate_and_malformed_citations`（OutOfRange/Duplicate/Malformed 顺序确定） | 高（用例层） |
| 7.1 | TTS 分句规划器可还原性有单测 | 已验证（用例存在且断言具体） | `crates/core/src/tts.rs`：`plan_segments()` + `assert_restores()` 辅助函数强制「拼接==原文、区间首尾相接、字符偏移可寻址同一文本、覆盖全文」；单测覆盖中英句末、引号/括号内不切、收尾引号跟随、缩写/小数/省略号（孤立 `…` 仍算句末）、短片段并入、超长句软停顿/空白/硬切、空白换行 CRLF/emoji 还原、字符偏移 UTF-8 安全（`is_char_boundary` + 切片等值）、退化输入（空串/`max_chars=0/1/3/6/7`） | 高（用例层） |
| 8.1 | 设计令牌真源存在且形态合规 | 已验证（静态） | `design/tokens/glow.tokens.json`：DTCG 形态（颜色为 `{colorSpace,components,hex}`、尺寸/时长为 `{value,unit}`），含九套空间五色槽、双极性语义色、四色墨痕、输入边界色、电台三色、排版/命中区/焦点环、动效时长与 `cubic-bezier(0.22,1,0.36,1)`，根 `$extensions["com.glow.contrast"]` 声明阈值（body 7 / auxiliary 4.5 / boundary 3）与必须验算的前景/背景组合；数值与 `DESIGN.md` §2.1 表逐项一致（例 forest ink `#1a324c`/paper `#f8fcff`/muted `#425f7d`/accent `#1f66a6`） | 高 |
| 8.2 | 对比度门禁脚本存在且逻辑可读 | 已验证（静态） | `scripts/check-contrast.mjs`：零依赖，从 `tokens-build.mjs` 复用 `loadTokens/expandPairs/contrastRatio/relativeLuminance/isDark`；对未四舍五入比值断言阈值；额外做「每个颜色令牌至少出现在一个组合」与「声明极性与纸面亮度一致」两条防漏检查；任一失败 `process.exit(1)`。`scripts/tokens-build.mjs` 支持 `--check`（漂移即非零）。`Taskfile.yml` 已新增 `check:contrast`、`test:a11y`、`test:visual` | 高（存在性/逻辑）；运行未验证 |
| 9.1 | axe 套件与视觉基线存在 | 已验证（静态） | `web/tests/a11y.spec.ts`（扫描「打开真实 EPUB 后的阅读面」与「收到 sync_stations/sync_state/set_active 后的电台页」，tag 限 `wcag2a/2aa/21a/21aa`，`critical/serious` 必须为 0，`moderate/minor` 必须登记在 `ACCEPTED_NON_BLOCKING`，`incomplete` 只上报并附 `axe-<surface>.json`）；**`DISABLED_RULES` 现为空数组**（注释写明两条 serious 已修、规则已重新启用）；`web/tests/visual.spec.ts`（3 主题 × book_style on/off + 电台 2 场景 = 8 张，钉死 viewport/DPR/SwiftShader/`animations:'disabled'`/`threshold 0.1`/`maxDiffPixelRatio 0.01`）；`web/playwright.config.ts` 有 `a11y`、`visual` 两个 project 与 `snapshotPathTemplate`；`web/package.json` 有 `@axe-core/playwright ^4.14.1`。基线 PNG 我实际打开 3 张（paper on/off、radio-rain-glass），均存在且内容非空 | 高（存在性）；运行未验证 |

---

## 2. 与断言不符

| # | 断言 | 状态 | 证据 | 置信 |
|---|---|---|---|---|
| C-1 | 「呼吸室默认 6 次/分」在**整个应用**成立 | **与断言不符（应用层）** | `crates/desktop/src/app/actions.rs`（`tick()`，约 66–76 行）仍在 `breathing_started` 满 60 秒时发通知：`"已完成 1 分钟 4-7-8 呼吸放松，愿此刻慢下来。"` / `"Completed 1-minute 4-7-8 breathing. Take a quiet moment."`。该路径由 `self.breathing_started` 驱动，**不区分所选节奏**，且不在被测文案集合内（负面词表也不含「放松」） | 高（静态读到该字符串） |
| C-2 | 规格与实现一致（呼吸室） | **与断言不符** | `docs/UI_TRIAGE_CONTRACT.md` §4 第 23 项仍写「**4-7-8 呼吸室** … 验吸 4、停 7、呼 8」；`docs/lanes/docs-spec.md` 自述「§4 的 34 项与 §5 的 S 系列一字未改」，`DESIGN.md` 本轮只改 §6.1/§6.3/§2.4/§3.5/§6.4/§7.1 → §8 第 23 项大概率仍为 4-7-8（我未逐行读到 §8 该行，标为**推断**）。desktop-journal lane 也把此项列为「需裁决」 | 高（契约行）；中（DESIGN §8 未直接读到） |
| C-3 | 「AI 防剧透三道闸与引用证据」已交付=可用 | **与断言不符（若断言含生产生效）** | `crates/core/src/mood.rs` 的 `use crate::book_context::{SpoilerSafeContext, VerifiedPassageScope}` —— **未导入** `build_companion_prompt` / `verify_reply_within_read_boundary` / `resolve_companion_reply` / `CompanionReply`。即三道闸与引用解析只存在于 core API + 单测，生产 AI 路径未变（与 core-ai lane 自述风险 #1 一致）。桌面侧 `companion_evidence_rows()` 恒返回空（desktop-ui lane 自述） | 高（导入列表为直接证据；未逐行读完 mood.rs 全文） |

---

## 3. 弱 / 不清 / 证据不足

| # | 断言 | 状态 | 缺口 |
|---|---|---|---|
| W-1 | Playwright 用例「结果」 | **未验证** | 7 条 reader 用例 + 2 条 radio 用例的**名字与断言体**我已逐条读到，但 `46 passed` / `7 passed` / `2 passed` / `8 passed` / `2 passed(a11y)` 全部来自各 lane 自述，我无法运行。**无一份可核的测试报告/日志文件**（如 `target/reader-suite2.log`）被我读到 |
| W-2 | 着色器「无第三方派生代码」的仓库级 grep 证据 | **未验证** | 我只读了 `rainGlass.ts` 全文；`web/src/radio/shaders/common.ts`、点云/色散等其它着色器、`web/dist/radio.js` 构建产物、LICENSE/notice 均未读。**无法 grep** |
| W-3 | 渲染证据（对照截图 / probe-scene / radio-webgl 6 passed） | **未验证** | 只确认了 1 张既有基线 PNG 存在且可看；「与旧实现同参数对照截图」未见任何产物文件 |
| W-4 | 搜索脉冲「真实可用」（端到端） | **未验证，且证据指向未接线** | 契约 N-03 记录「桌面 `actions.rs` 三处固定 `pulse: None`」；desktop-ui lane 报告的 5 项交付中**没有** pulse 接线。WebView 侧实现与单测只证明「收到 `pulse` 时会脉冲」，不证明「App 会发 `pulse`」。桌面 `mod.rs`/`actions.rs` 我未定位到 `Locate` 构造处（文件 4702/3462 行，无 grep 能力） |
| W-5 | 书籍体例「真实可用」（端到端） | **部分验证** | desktop-ui lane 自述 `bridge_theme()` 改为 `Some(self.store.state.reader_book_style)` 并有 ui-test `book_style_toggle_persists_and_reaches_bridge_theme`；我**未读到** `mod.rs::bridge_theme` 与该用例本体（`tests.rs` 未读） |
| W-6 | 回退条消失条件完整性 | **部分验证 / 疑似缺口** | 契约 N-01 要求「关闭、`Esc`、翻页、重新 `open`、15 秒到期均消失并注销计时」。实现层 Esc/关闭钮/15 秒/open/next/prev 均有；**但 `onKey()` 的分页方向键翻页路径只调 `cancelPendingSearch()` + `rendition.next()/prev()`，未调 `hideJumpBack()`**（只有桥接 `next`/`prev` 命令会清）。用例也只覆盖 `kind:'next'`。→ 键盘方向键翻页后回退条可能残留，**未运行验证** |
| W-7 | 回退条的读屏播报 | **部分验证** | 实现有 `announceLive`（`#live-feedback` 为 `role=status aria-live=polite`），出现/返回各一次；但无任何用例断言播报次数与内容 |
| W-8 | 摘录动作与「第一阶仅三组」 | **部分验证 / 待裁决** | 实现把 `#excerpt-btn` 放在 `#echo` 之后、仍是 1 个分隔符 + 3 个 `.pill-action`（用例断言 `.pill-sep`=1、`pill-action`=3）；但这**修改了既有断言**（reader lane 自述 stage05 P2-03 由 2 改 3），且契约 N-04 的「待裁决」在 `docs/UI_TRIAGE_CONTRACT.md` 中仍标为待裁决 |
| W-9 | 电台 `extend_sleep_timer` 的宿主实现 | **部分验证** | WebView 侧与契约类型已核实；宿主处理仅由 desktop-ticket lane 间接佐证（其报告称主仓 `radio_view.rs:1220` 对 `RadioUiAction` 的 match 需覆盖 `ExtendSleepTimer`）。我未读 `radio_view.rs` |
| W-10 | 会话迁移的**实现**（非单测） | **未验证** | 只读到 `db.rs` 的 `use` 列表与 `mod tests`；`SCHEMA_VERSION`/`migrate_reading_sessions()`/`session_from_row()`/`session_u32()` 本体未读 |
| W-11 | 会话新字段「真的被写入」 | **未验证 / 已知为 0** | core-data lane 自述「`words` 由调用方提供，desktop/Web 尚未接入，旧入口写入的会话 `words` 仍为 0」；即「字数/速度/起止 CFI」在真实 App 中仍为空 |
| W-12 | 对比度门禁「可运行且通过」 | **部分验证** | 脚本与真源存在、逻辑可读；但 `218 组合 / 0 不达标` 的输出未复现；且**门禁只验令牌真源，不验实际渲染值**（见 §4） |
| W-13 | axe 套件「可运行且绿」 | **部分验证** | `DISABLED_RULES` 已清空意味着门禁变严；但**没有任何一份「修复后重跑 a11y 仍绿」的证据**（web-quality lane 的 2 passed 是在两条 serious 被 disable 的前提下跑的；其「合并后请删除对应条目并重跑」是待办）。电台 2 条 `color-contrast` incomplete（`#fm-readout`/`#volume-readout`）仍需人工复核 |
| W-14 | 视觉基线「8 张全部存在且与当前代码一致」 | **部分验证** | 我打开 3 张（paper on/off、radio-rain-glass）；其余 5 张（night/spirited × on/off、radio-aurora-veil）**未逐张确认**。基线机器相关（Windows + 锁定 Chromium + SwiftShader），跨环境无意义 |
| W-15 | DESIGN.md 版本 | **与任务书不符（陈旧前提）** | 任务书称 DESIGN.md 为 v2.3；实际首行为「交互设计规格 **v2.4**」，含 2026-12-18（M2 书海）与 2026-12-19（第三轮对齐）两次就地修订。`crates/core/src/online.rs` 的 `DESIGN_SSOT_VERSION` 门禁按首行判定（契约 S-12 要求 ≥ v2.4） |

---

## 4. 资料质量 concerns

1. **所有 lane 报告都是自述（self-report），无原始日志**。我读到的是 `docs/lanes/*.md` 的结论文本，而不是 `cargo`/`playwright` 输出或 CI 报告。审计无法从产物侧独立复核通过数。
2. **共享 `target/` 造成跨 worktree 测试二进制串扰，已被多条 lane 独立记录**：core-tts 明确写「一次全量运行实际执行了别的 worktree 的二进制（152 条，含本 worktree 不存在的用例）……**全量『≥147 全绿』未被证实**」；core-data 记录跑到 152/158 条的他人二进制；desktop-ui 记录跑到含 6 条 quotecard 测试的他人二进制；desktop-ticket 因 `radio_view.rs` match 不穷尽而编译失败。→ **各 lane 报的「152/153/125/130 passed」互相不可比，且没有任何一份合并后的可信全量结果**。
3. **多条 lane 未跑全量**：core-tts（全量未取得可信结果）、desktop-ticket（只跑 15 条 quotecard）、web-quality（未跑 reader/radio 既有套件）、radio-web（未跑 clippy）、docs-spec（未跑 Playwright/clippy）。
4. **门禁与实际渲染脱钩**：`web/src/tokens.generated.css` 与 `crates/core/src/tokens.generated.rs` 的文件头都写明「Not imported by the reader yet / Generated only: no module declares this file」；而 `web/src/reader.css` 的 `:root` 仍是手写值，且 `--muted-ink:#4a627a` 与 DESIGN `forest` 的 `#425F7D` **不一致**（web-quality lane 自述为既有漂移）。→ `check:contrast` 当前**不能证明 App 实际对比度**。
5. **门禁未接 CI**：`Taskfile.yml` 的 `test:all` 与 `ci` **不含** `check:contrast` / `test:a11y` / `test:visual`（只新增了独立 task）。另外 `test:web` 执行的是无 `--project` 的 `npx playwright test`，会**顺带跑 a11y 与 visual 两个 project**，与「本轮不接 CI」的意图存在事实上的耦合，需确认。
6. **文档滞后于实现**：`docs/UI_TRIAGE_CONTRACT.md`「原生与电台的边界」仍写「**Heartfelt** 雨滴折射、36,864 点云…」，与着色器重写结论矛盾；契约 §4 第 23 项仍写 4-7-8。
7. **契约自相矛盾未收口**：契约 §6 写「新增能力若需桥接字段，只能用基线已有的两个可选字段……**不得新增变体**」，但 `RadioUiAction` 新增了 `{extend_sleep_timer:{minutes}}` 变体（`bridge.generated.ts` 已含），`RadioBridgeState` 也有 `sleep_remaining_secs?`；docs-spec lane 另就 §7.1「不扩展字段或变体」与两个可选字段的冲突提请裁决，**尚未见裁决记录**。
8. **测试断言被改动**：reader lane 自述把既有 `stage05 P2-03` 的 `.pill-action` 计数由 2 改为 3（唯一被改的既有断言）。这属于规格变更（第一阶第三组新增「摘录」），应由契约 N-04 正式收口而非停留在「待裁决」。

---

## 5. 缺失证据（按重要性）

1. **任何可运行的命令输出**：本 lane 无 shell。建议由主会话（或有终端的 lane）补跑并把原始日志落到 `target/review/`：
   - `node scripts/tokens-build.mjs --check`
   - `node scripts/check-contrast.mjs`
   - `cd web && GLOW_E2E_PORT=4211 npx playwright test --project=reader --project=a11y --project=visual`（注意 `playwright.config.ts` 会自启 `node test-server.mjs`，端口由 `GLOW_E2E_PORT` 决定）
   - `cd web && GLOW_E2E_PORT=4211 npx playwright test --project=radio-webgl --project=radio-fallback`
   - `touch crates/core/src/lib.rs crates/desktop/src/app/mod.rs` 后：`cargo test -p glow-core --all-features --locked -- --list | grep -E "book_context::tests|db::tests|store::tests|tts::"` 确认二进制属于当前源码，再跑全量
   - `cargo test -p glow-reading --features ui-test --locked mood_journal`（呼吸室 10 条）与 quotecard 15 条
2. **仓库级 grep 证据**：`Heartfelt`、`Shadertoy`、`CC BY-NC-SA` 在 `web/`、`crates/`、`docs/` 的全量命中（我无法 grep）。
3. **桌面端接线证据**：`mod.rs::bridge_theme` 是否发 `book_style`；`actions.rs`/`reader.rs` 的 `Locate` 是否带 `pulse`；`radio_view.rs` 对 `ExtendSleepTimer` 的处理。
4. **着色器重写的对照证据**：与旧实现的同参数对照截图、`node tools/probe-scene.mjs rain_glass station …` 输出。
5. **合并后全量测试的一份可信结果**（当前所有 lane 数字都受共享 target 污染影响）。
6. **a11y 修复后重跑结果**（`DISABLED_RULES` 清空后的绿/红），以及电台 2 条 `color-contrast` incomplete 的人工复核结论。
7. **视觉基线其余 5 张的存在性与一致性**，以及 `book_style` 接线后是否已重生成（我确认 paper on/off 已不同，night/spirited 未看）。
8. **`db.rs` 迁移实现本体**（`SCHEMA_VERSION`、`migrate_reading_sessions()`）与 `state.json` 路径的 `normalized()` 覆盖。

---

## 6. 实质性矛盾（并列，不代为消解）

| 矛盾 | 一方 | 另一方 |
|---|---|---|
| 呼吸室节奏 | `mood_journal.rs`：默认 6 次/分（4/0/6），4-7-8 为「证据较弱」选项；单测断言 | `actions.rs` 60 秒完成通知仍写「已完成 1 分钟 4-7-8 呼吸放松」；契约 §4 第 23 项与（推断）DESIGN §8 第 23 项仍写 4-7-8 |
| 契约「不得新增变体」 | 契约 §6：新增能力只能用 `book_style` / `locate.pulse` 两个可选字段，不得新增变体 | `bridge.generated.ts`：`RadioUiAction` 新增 `{extend_sleep_timer}` 变体、`RadioBridgeState` 新增 `sleep_remaining_secs?`；docs-spec 另记 §7.1 措辞与两个可选字段冲突待裁决 |
| 摘录入口 | 契约 §4.1「第一阶仅三组」+ N-04「若需新按钮须先确认不违反」 | 实现已在第三组新增 `#excerpt-btn`（并改了既有断言 2→3）；N-04 在契约中仍标「待裁决」 |
| 电台暂停是否静止 | DESIGN §6.1/§6.3（v2.4 已按实现改写）：暂停时舞台以 0.45 时间流速慢速呼吸 | `web/src/radio/fallback2d.ts` 的 `isPausedIdle()` 仍是暂停即静止（docs-spec 记录为「如实记录的落差」，是否统一由主会话裁决） |
| 着色器来源 | DESIGN §1 + `rainGlass.ts` 注释：本项目自研、无第三方着色器代码 | `docs/UI_TRIAGE_CONTRACT.md`「原生与电台的边界」仍写「Heartfelt 雨滴折射」 |
| AI 防剧透 | DESIGN §5「用未读段独有词检查预览、请求、缓存与回复」+ core 单测已落地闸 (c) | `mood.rs` 未导入三道闸 API → 线上请求/回复仍走旧路径、仍发书名作者 |
| 着色器渲染性能 | radio lane：perf-guard 三场景 p95 全部 OVER BUDGET（299.9/183.3/266.7 ms），护栏未接 CI | 契约/规格未把软件光栅帧时间列为放行条件；该数据「只能作为软件光栅不可作为流畅舞台的佐证」 |
| DESIGN 版本 | 任务书：DESIGN.md v2.3 为唯一真源 | 仓库首行：v2.4（含两次就地修订），且 `online.rs` 门禁按首行判定 |

---

## 7. 对原结论的影响

1. **「本轮交付已通过实测」这一层结论目前无法成立**。所有通过数都来自各 lane 自述，且共享 target 污染已被四条 lane 独立记录；我这一 lane 又无法运行任何命令。**必须有一次合并后、确认二进制归属当前源码的全量复跑**，否则任何「全绿」都不应写进收尾结论。
2. **可以放心写进结论的部分（静态证据充分）**：雨窗着色器文件级重写；WebView 侧跳转回退条/脉冲/书籍体例/摘录/章节剩余时间的**实现与用例**；书籍体例的像素级差异（基线 on/off 确实不同）；调频盘跳台与播报、睡眠提示与「再听 15 分钟」；会话模型的 serde 默认值与 6 条迁移/聚合单测；AI 三道闸与引用的 5 条单测；TTS 规划器 11 条可还原性单测；令牌真源、对比度脚本、axe/visual 套件与 project 配置的**存在性**。
3. **必须降级表述的部分**：
   - AI 三道闸与引用证据：**只是 core API + 单测，线上未生效**（`mood.rs` 导入列表为证）；桌面引用区是恒空骨架。R07 的 P0 缺口「引用可点击回原文」**仍未关闭**。
   - 阅读会话：**数据模型与迁移就绪，但 App 仍写 `words=0`**，「会话即叙事」尚无数据源。
   - 搜索脉冲：**WebView 会用，但很可能没人发**（契约记录桌面 `pulse: None`，desktop-ui 未接线）→ 除非补接线，否则功能在真实 App 中不可达。
   - 对比度门禁：**验的是令牌真源，不是 App 渲染值**；生成物未被任何模块消费，且 CSS 已有 `--muted-ink` 漂移。
   - axe：**规则已重新启用，但启用后的绿/红无证据**；电台 2 条 incomplete 需人工。
4. **必须先裁决再收尾的三件事**：① 呼吸室「默认 6 次/分」与 `actions.rs` 完成提示、契约 §4 第 23 项、DESIGN §8 的同步修订；② 契约 §6「不得新增变体」与 `extend_sleep_timer`（及 §7.1 措辞）；③ 摘录按钮与 §4.1「第一阶仅三组」（N-04 待裁决）——否则文档与实现将长期互相矛盾。
5. **建议的最小补证清单**（按性价比）：桌面 `pulse`/`book_style`/`ExtendSleepTimer` 三处接线核实 → 合并后一次全量 `cargo test`（先 touch 或独立 `CARGO_TARGET_DIR`）→ `node scripts/check-contrast.mjs` 与 `--check` → `GLOW_E2E_PORT=4211` 跑 reader/a11y/visual/radio 四个 project → 仓库级 grep `Heartfelt`。

---

### 附：本 lane 实际执行的读取清单（无命令执行）

`docs/research/round2/README.md`、`docs/UI_TRIAGE_CONTRACT.md`（全文）、`docs/lanes/{reader-web,radio-web,web-quality,core-ai,core-data,desktop-journal,desktop-ui,docs-spec,core-tts,desktop-ticket}.md`、`DESIGN.md`（前 80 行）、`web/src/radio/shaders/rainGlass.ts`、`web/src/bridge.generated.ts`、`web/src/index.html`、`web/src/reader.css`、`web/src/reader.ts`（1–3270 行分段全覆盖）、`web/src/radio/index.html`、`web/src/radio/ui.ts`（400–1639 行）、`web/tests/{reader,radio,radio-fallback,a11y,visual}.spec.ts`、`web/playwright.config.ts`、`web/package.json`、`Taskfile.yml`、`design/tokens/glow.tokens.json`、`scripts/{check-contrast,tokens-build}.mjs`、`web/src/tokens.generated.css`、`crates/core/src/tokens.generated.rs`、`crates/core/src/{model,db,store,book_context,tts,mood}.rs`（关键区段与测试模块）、`crates/desktop/src/app/{actions,mood_journal,mod}.rs`（关键区段）、`web/tests/__screenshots__/visual/{reader-paper-book-style-on,reader-paper-book-style-off,radio-rain-glass}-win32.png`（3 张图像实际查看）。

**未读取/未确认**：`crates/desktop/src/app/{mod.rs 全文, tests.rs, features.rs, radio_view.rs, reader.rs}`、`crates/core/src/db.rs` 迁移实现本体、`mood.rs` 全文、`web/src/radio/shaders/common.ts` 及其它着色器、`web/dist/*`、其余 5 张视觉基线、`docs/DESIGN_REVIEW.md`、`docs/ROADMAP.md`。