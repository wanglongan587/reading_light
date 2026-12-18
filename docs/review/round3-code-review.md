## 摘要（12 行内）

1. **无法执行 `git diff e881500..HEAD`/`cargo`/`playwright`**：本会话只有读文件工具，`watchdog_diff` 只看工作区（干净，HEAD=`0bb6c4c`），不覆盖已提交区间；报告基于 HEAD 合并态源码 + `docs/lanes/*.md` 承诺逐条核对，测试/clippy 结论**未复跑**。
2. **无法写 `target/review/code-review.md`**（无写工具，且该目录不存在）；全文随本回复返回，请主会话落盘。
3. **阻断 F1**：`Locate.pulse` 宿主侧从未赋值（`actions.rs:1825-1841`、`:2904` 全为 `pulse: None`；搜索命中 `reader.rs:1222/1231` 只发 `Action::Locate(cfi)`）→ 搜索脉冲生产不可达，CHANGELOG:10 却写成已落地。
4. **阻断 F2**：摘录被双重格式化——Web 已发 `「…」—— 《书名》`（`reader.ts:1497-1511`），宿主 `actions.rs:523-545` 再包一层，剪贴板变成 `“「…」—— 《书名》”\n· 《书名》`；桌面侧零测试。
5. **阻断 F3**：AI 三道闸/引用证据只在 `book_context.rs` 库内（调用点全在 `mod tests`），`mood.rs:707-723` 仍发书名作者、无输出校验；`companion_evidence_rows()` 恒空 → CHANGELOG:17 的防剧透承诺不成立。
6. **应修 F4**：DESIGN.md:124 与契约 §6 N-02/N-04/N-05 现状列在合并后过期（写「固定 None/正文未消费/未发送/无剩余时间」），证据位置仍「待填」。
7. **应修 F5**：N-02 入口路径与实现不符（契约写「工具→排版调音台」，实现在「偏好设置→阅读空间」，`themes_view.rs:639`）。
8. **应修 F6**：摘录按钮在规格未裁决时落地（DESIGN.md:277「第一阶仅三组」、契约 N-04 仍「待裁决」），且把守卫断言 `.pill-action` 由 2 改 3（`reader.spec.ts:1711`）；N-04 要求的「章节」缺失。
9. **应修 F7**：呼吸室默认已改 6 次/分，但 `actions.rs:76/1953`、`modals.rs:1151`、`radio_view.rs:3177`（「助眠」）仍写 4-7-8；DESIGN.md:422 与契约第 23 行未同步。
10. **应修 F8**：`findPulseRange`（`reader.ts:2941-2955`）对整章 `indexOf`，接线后同词多次会标到第一处而非 locate 目标；且 locate+脉冲无读屏播报。
11. **正确项**：book_style 端到端真接线且视觉基线已按新实现重生成（我对比了 on/off 两张 PNG）；「再听 15 分钟」端到端真接线（`index.html:415`→`ui.ts:692`→`radio_view.rs:130-158`）；`a11y.spec.ts` 的 `DISABLED_RULES` 已清空；桥接零漂移、`web/dist` 已重建、双语齐全。
12. **可选 F10-F16**：脉冲在 next/prev 不清除；`text-justify: inter-character` 把西文逐字母拉开（基线 PNG 可见）；`task test:web` 现在会跑只有 win32 基线的 visual project；core-tts/core-data 新 API 未接线。

---

# Code Review · 第三轮契约扩展 + 10 个 lane 合并结果（`e881500..HEAD`）

## 0　方法与限制（如实记录）

- 本会话**没有 shell、没有写工具**。因此：无法执行 `git diff e881500..HEAD`、`cargo test/clippy`、`npx playwright`；`watchdog_diff` 仅返回「工作区相对 HEAD `0bb6c4c` 无改动」，按工具语义**不覆盖已提交区间**。本报告不声称审阅了某个 commit range 的 diff，而是审阅 **HEAD 合并态源码** 与各 lane 在 `docs/lanes/*.md` 中的承诺、DESIGN.md（v2.4）、`docs/UI_TRIAGE_CONTRACT.md` 的逐条一致性。
- 报告**未能写入** `E:/reading_light/target/review/code-review.md`（该目录不存在，且无写工具；只读约束也禁止我创建）。全文如下，请主会话落盘。
- 所有「测试全绿 / clippy 全绿」类结论本次**未复跑**，见 §4 复跑清单。

## 1　Standards 轴（是否符合本仓既有约定）

### 1.1 符合（附证据）

| 项 | 证据 |
|---|---|
| Rust 状态字段的迁移约定 | `crates/core/src/model.rs:1398-1400`（`#[serde(default)] pub reader_book_style: bool`）+ `:1463` Default；`crates/desktop/src/app/tests.rs:11551-11555` 断言旧 `state.json` 缺字段回落 `false` |
| GPUI 设置卡写法与既有卡一致 | `crates/desktop/src/app/features.rs:6026-6085` 复用 `render_switch_setting_row`，chrome（`p_5/gap_4/rounded_2xl/border_1/shadow_sm`）与 `settings_ai_card`（:5749）、`settings_tts_card`（:6089）同构；`shadow_sm()` 在 6 处既有卡上使用 |
| 桥接契约零漂移 | `crates/core/src/bridge.rs:99`（`book_style: Option<bool>`）、`:160-163`（`Locate.pulse`）、`:437`（`ExtendSleepTimer`）均为可选/新变体且不改信封；`web/src/bridge.generated.ts:10/20/38` 已同步；`web/dist` 已重建（`dist/index.html:27,53`、`dist/reader.js` 含 `data-book-style`/`book_style`、`dist/radio.html:415`） |
| WebView 桥接的「不新增变体」纪律 | 摘录走既有 `BridgeEvent::Copy`（`reader.ts:1507`），脉冲走既有 `locate`（`reader.ts:3046`），均未加变体 |
| i18n 双语完整 | 阅读面：`reader.ts:1254`（摘录按钮 label/aria）、`:1225-1227`（回退条）、`:1006-1008`（剩余时间）；电台：`web/src/shared/i18n.ts:185-187` 与 `:348-350`（`sleepEndingHint`/`sleepExtend`/`dialHint` 两语言各一条）；桌面新增文案全部 `self.tr` |
| 测试写法 | Web 侧 6 条行为级 Playwright（`web/tests/reader.spec.ts:1880/1935/1991/2023/2070/2087`）+ 新夹具 `/style-sample.epub`；桌面 5 条 ui-test（`tests.rs:11493/11634/…/11738`）；core 侧单测写在模块内 |
| 密度/常驻项纪律 | `#zen-remaining` 非专注模式清空并 `hidden`（`reader.ts:997-1010`）；`#sleep-hint` 空闲时文本为空（`ui.ts:647-661`）；回退条 15s 自动消失（`reader.ts:290-302`）——均未新增常驻项 |
| 单一强调色 | 新增面未引入新色：脉冲/命中词都用既有 `accent`（`reader.ts:1080`、`reader.rs:1200-1204`），未出现第二强调色 |
| 视觉基线已跟上实现 | 我直接打开 `web/tests/__screenshots__/visual/reader-paper-book-style-{on,off}-win32.png` 比对：on = 2em 缩进 + 两端对齐 + 段距 0，off = 现代体例。web-quality lane 报告里的「on/off MD5 相同」风险已被主会话重跑消除 |
| a11y 门禁已收口 | `web/tests/a11y.spec.ts:31-37` 的 `DISABLED_RULES` 已清空（两条 serious 已由 reader/radio lane 修掉） |

### 1.2 Standards 问题

- **S-1（P1）残留 4-7-8 文案与「助眠」措辞**：见 §3 F7。
- **S-2（P1）摘录在宿主被二次包装**：见 §3 F2（同时违反「格式化摘录」的契约语义）。
- **S-3（P2）两套 `CompanionEvidence` 形状**：见 §3 F9。
- **S-4（P2）默认 `task test:web` 被 visual project 污染**：`web/playwright.config.ts:110-127` 把 `visual` 放进默认 projects，`Taskfile.yml:117-123` 的 `test:web` 跑 `npx playwright test`（全部 project），而基线只有 `-win32`（`snapshotPathTemplate` 带 `{platform}`）；非 Windows 开发机上 `task test:web` 会因缺基线失败。CI 未受影响（`.github/workflows/ci.yml` web-e2e 显式只跑 `--project=reader --project=radio-webgl --project=radio-fallback`）。修法：让 `test:web` 与 CI 一致显式列 project，或给 `visual` 加 `testIgnore: !process.env.GLOW_VISUAL`。
- **S-5（P2）既有守卫断言被放松而非规格被修订**：`web/tests/reader.spec.ts:1711` 把 `#selection-pill .pill-action` 从 2 改成 3，注释写「3 groups … one separator」——但一个 `.pill-sep`（`index.html:44`）只能分出两组，注释与结构不符，且这条断言原本是 DESIGN §4.1「第一阶仅三组」的守卫。见 §3 F6。

## 2　Spec 轴（是否真的实现各 lane 承诺）

### 2.1 真接线（端到端可核）

| 能力 | 链路证据 | 结论 |
|---|---|---|
| **书籍体例 book_style** | `model.rs:1398` → `mod.rs:2703`（`book_style: Some(state)`）→ `features.rs:2787-2804`（`ToggleBookStyle` → `configure` → `save`）→ `themes_view.rs:639`（挂到 `SettingsTab::Spaces`）→ `reader.ts:1040`（`root.dataset.bookStyle`）+ `:1058-1064`（体例规则）+ `:1366-1380`（`markBookStyleAlignment` 只在首次注入样式前跑，避免二次标记误判居中段）→ 视觉基线 on/off 已分化 | **真接线**。`layoutChanged`（`reader.ts:2677-2683`）不含 `book_style`，单独切换走 `applyTheme(true)`（`:2695`）→ `:1320` 重同步 iframe 变量，热切换成立 |
| **「再听 15 分钟」** | `web/src/radio/index.html:415` → `ui.ts:686-694`（发 `{extend_sleep_timer:{minutes:15}}`）→ `radio_view.rs:1287-1289` → `radio_view.rs:130-158`（在剩余时间上累加、clamp 1..120、绝不关定时） | **真接线**（主会话补的 host 变体 + 按钮） |
| **章节剩余时间** | `reader.ts:962-1010` + `index.html:27` + `reader.css:55`；`applyTheme`/就地 reflow/`sendLocation` 三处刷新 | **真接线**，非专注隐藏 |
| **跳转回退条 i18n / 32px 命中区** | `reader.ts:1225-1227`、`reader.css` `#jump-back-close` | 已补 |
| **`.epub-container` 可聚焦** | `reader.ts:1112-1121`（`role=region`+`tabindex=0`+双语名） | 已补 |

### 2.2 假实现 / 未接线（"看起来做了其实没接线"）

| 承诺 | 实际 | 证据 |
|---|---|---|
| **搜索脉冲 pulse** | Web 侧完整实现，但**宿主从不发送** `pulse` | `actions.rs:1825-1841` 两个分支 + `:2904-2907` 全部 `pulse: None`；`reader.rs:1222/1231`（搜索命中点击/Enter）只发 `Action::Locate(cfi)`；`reader.rs:1309`（书签）、`smoke.rs:321` 同。全仓 `pulse` 仅 `bridge.rs:163` 定义 + 三处 `None` + `reader.ts:3046` 消费 + 单测。CHANGELOG.md:10 写成已落地 |
| **AI 引用可回原文** | 双侧骨架：core 有 `CompanionEvidence`/`resolve_companion_reply`（`book_context.rs:1492/1932`）但**未进 `BookCompanionCache`、未接桥接**；桌面 `companion_evidence_rows()` **恒返回空** | `features.rs:3999-4001`（`Vec::new()` + `TODO(core-evidence)`）、`:4400-4404`（空则不渲染）、`tests.rs:11738`（只断言为空）。core 侧调用点全部在 `book_context.rs:2349-2541` 的 `mod tests` 内 |
| **防剧透三道闸** | 只有 core API + 单测；生产请求仍发书名/作者、无 nonce 包裹、无输出校验 | `crates/core/src/mood.rs:707-723`（`generate_companion` 仍拼 `书名：《{}》\n作者：{}`，直接 `parse_companion_json`）；`scrub_book_identity`/`build_companion_prompt`/`verify_reply_within_read_boundary`（`book_context.rs:1662/1703/2089`）无生产调用点。DESIGN.md:308 要求「用未读段独有词检查预览、请求、缓存与回复」——**线上未满足**。CHANGELOG.md:17 写成已落地 |
| **听书分句 `plan_segments`** | 纯库新增，未接线 | `book_context::extract_tts_segments` 仍用 `split_into_tts_chunks`（core-tts 报告自述）；CHANGELOG.md:20 按「已落地」措辞 |
| **阅读会话新字段** | 库 + 迁移 + 聚合就绪，UI 未接 | `record_reading_session` 旧入口仍写 `words=0`（core-data 报告自述）；`session_window` 无调用点 |

## 3　阻断项 / 应修项 / 可选改进

### 阻断项（P0）

**F1　`Locate.pulse` 宿主侧从未赋值 → N-03 在生产路径不可达**
- 位置：`crates/desktop/src/app/actions.rs:1825-1841`（`Action::Locate` 的 cfi/href 两分支均 `pulse: None`）、`:2904-2907`（手账返回）、`crates/desktop/src/app/reader.rs:1222` 与 `:1231`（搜索命中点击 / Enter+Space）、`:1309`（书签）、`crates/desktop/src/app/smoke.rs:321`。
- 影响：`web/src/reader.ts:3046` 的 `applyLocatePulse` 永远收不到 `pulse`；`web/tests/reader.spec.ts:1935/1991` 是**直接注入 `locate` 命令**测的，因此这条链路缺口没有任何测试覆盖。CHANGELOG.md:10 对外宣称已落地。
- 最小修法：
  1. `crates/desktop/src/app/mod.rs` 的 `Action` 增加 `LocatePulse { target: String, pulse: Option<String> }`（保留 `Locate(String)` 不动，避免改 5 个调用点）；
  2. `actions.rs` 增加分支，构造 `BridgeCommand::Locate { cfi/href, pulse }`（pulse 非空才填）；
  3. `reader.rs:1222` / `:1231` 改为 `Action::LocatePulse { target: cfi.clone(), pulse: Some(query.clone()) }`（`query` 已在 `reader.rs:1151` 克隆好；`search_query` 只在 `!cancelled` 且 `search_id` 匹配时写入（`actions.rs:598-602`），满足 N-03「取消或过期的搜索结果不得回填脉冲」）；
  4. 补一条 desktop ui-test：点 `search-hit-0` 后断言捕获的 `BridgeCommand::Locate { pulse: Some("微光"), .. }`；
  5. 接线前先把 CHANGELOG.md:10 改成「宿主未接线」。

**F2　摘录被双重格式化（用户可见错误输出）**
- 位置：Web `web/src/reader.ts:1497-1511`（`formatExcerpt` 产出 `「原文」—— 《书名》` 并经 `copy` 事件发送，`reader.spec.ts:2050` 断言的正是这个字符串）；宿主 `crates/desktop/src/app/actions.rs:523-545` 无条件再 `format!("“{}”\n· 《{}》", text.trim(), title)` 后写剪贴板。
- 结果：剪贴板 = `“「原文」—— 《书名》”\n· 《书名》`（引号嵌套 + 出处重复）。`BridgeEvent::Copy` 在桌面侧**没有任何测试**（全仓仅 `actions.rs:523` 一处引用）。
- 最小修法（二选一，写进契约 N-04）：① 宿主改为原样写剪贴板——`actions.rs:524-537` 删掉包装，只留 `cx.write_to_clipboard(ClipboardItem::new_string(text))`（推荐，保留 Web 的双语/无书名分支）；② 或 Web 只发原文（`reader.ts:1497-1503` 改为 `text.trim()`），由宿主统一格式化。补一条 desktop ui-test 断言剪贴板字符串。

**F3　AI 防剧透三道闸与引用证据未接入生产路径，发布说明却宣称已落地**
- 位置：`crates/core/src/book_context.rs:1662`（`scrub_book_identity`）、`:1703`（`build_companion_prompt`）、`:1932`（`resolve_companion_reply`）、`:2089`（`verify_reply_within_read_boundary`）——调用点只在 `:2349-2541` 的 `mod tests`；`crates/core/src/mood.rs:707-723`（`generate_companion` 仍发 `书名：《{}》\n作者：{}`、直接 `parse_companion_json`）；`crates/desktop/src/app/features.rs:3999-4001`（`companion_evidence_rows()` 恒空）、`:4400-4404`（空则不渲染）。
- 影响：DESIGN.md:308 的「用未读段独有词检查预览、请求、缓存与回复」在生产上未满足；CHANGELOG.md:17「不向模型发送书名与作者」与事实相反（这是隐私/剧透承诺，不是普通功能）。
- 最小修法：先改 CHANGELOG.md:17 为「core API 与单测就绪，未接入 `mood.rs`/桥接」；若要真接线，需要一次小改：`generate_companion` 改用 `build_companion_prompt` + `verify_reply_within_read_boundary`（注意 `verify_reply_within_read_boundary` 需要 `&ParsedEpubBook`，`mood.rs` 现在只有 `SpoilerSafeContext`，需把 parsed 传进来或在 desktop 侧调用），并把 `CompanionReply.evidence` 以 `#[serde(default)]` 落到 `BookCompanionCache`（`model.rs`）后接 `features.rs:3999`。UI 侧「宁可不显示也不伪造引文」的取舍本身是对的，保留。

### 应修项（P1）

**F4　DESIGN §2.4 与契约 §6 的「现状」在合并后过期，且证据位置仍为空**
- 位置：`DESIGN.md:124`（写「桌面 `mod.rs::bridge_theme` 目前固定发送 `book_style: None`，正文尚未消费」——实际 `mod.rs:2703` 发 `Some(state)`、`reader.ts:1040` 消费）；`docs/UI_TRIAGE_CONTRACT.md:148`（N-02「固定 None / 正文尚未消费」）、`:149`（N-03「正文尚未消费」）、`:151`（N-04「正文当前未发送 → 待落地」）、`:152`（N-05「无剩余时间」）；四行「证据位置」列仍是「待填」，而该文件 §6 放行条件写「未填不得判为通过」。
- 修法：按 HEAD 代码改写这四行现状，并填证据（`web/tests/reader.spec.ts:1880/1935/1991/2023/2070`；视觉基线 `web/tests/__screenshots__/visual/reader-*-book-style-{on,off}-win32.png`；`crates/desktop/src/app/tests.rs:11493`）。N-03 的现状要写成「正文已消费、宿主仍固定 `None`」（见 F1）。

**F5　N-02 的目标入口路径与实现不符**
- 位置：契约 `docs/UI_TRIAGE_CONTRACT.md:148` 与 `DESIGN.md:126` 都写「工具 → 排版调音台内的既有控件位」；实现是 `crates/desktop/src/app/themes_view.rs:639`（`SettingsTab::Spaces` 分支挂 `settings_reading_card`）+ `features.rs:6026-6085`，即「偏好设置 → 阅读空间」。
- 修法：二选一——把开关移进正文 `drawer_type`（`reader.rs` 的 `"type"` 分支），或把 DESIGN §2.4 与契约 N-02 的入口路径改成「偏好设置 → 阅读空间」。后者改动最小。

**F6　摘录按钮在规格未裁决时落地，守卫断言被放松，且缺「章节」**
- 位置：`DESIGN.md:277`（第一阶仅三组、复制走系统选区菜单或 `Ctrl/Cmd+C`、不得扩出第四组）；契约 N-04（`UI_TRIAGE_CONTRACT.md:151`）仍写「**待裁决**：若需新按钮，须先确认不违反 §4.1」；实现 `web/src/index.html:53` 新增 `#excerpt-btn`；`web/tests/reader.spec.ts:1711` 把 `.pill-action` 计数由 2 改为 3。
- 另：N-04 通过条件要求剪贴板「带书名与章节」，`reader.ts:1497-1503` 只有书名。
- 修法：① 先在 DESIGN §4.1 写明例外（或把摘录退回系统复制路径），再把契约 N-04 的「待裁决」改成实测结论；② 若保留按钮，在 `formatExcerpt` 里补 `chapterForHref(currentHref)`；③ 把 `reader.spec.ts:1708` 的注释改成与结构一致的描述（一个分隔符 = 两组）。

**F7　呼吸室默认节奏已改 6 次/分，但提示/命令面板/电台与两份规格仍写 4-7-8**
- 位置：新实现 `crates/desktop/src/app/mood_journal.rs:16`、`:207`（默认 6 次/分 + 「4-7-8 · 证据较弱」）；残留 `crates/desktop/src/app/actions.rs:76-79`（60 秒完成提示「已完成 1 分钟 4-7-8 呼吸放松」——该分支对任何节奏都会触发）、`actions.rs:1953-1954`（`ToggleBreathing` 开始提示）、`modals.rs:1151-1158` 与 `:1221-1222`（命令面板）、`radio_view.rs:3177` 与 `prism.rs:829`（「4-7-8 助眠呼吸」，「助眠」属 R11 负面清单）；规格 `DESIGN.md:422` 与 `docs/UI_TRIAGE_CONTRACT.md:104` 仍写「吸 4 停 7 呼 8」。
- 修法：`actions.rs:76-79` 与 `:1953-1954` 改为按 `breath_pattern_from_flags`（journal lane 已在 `mood_journal.rs` 内提供）生成文案；`modals.rs` 改中性「呼吸室」；`DESIGN.md:422` 与契约第 23 行改为「默认 6 次/分（吸 4 呼 6），4-7-8 为可选项并标注证据较弱，含头晕安全出口」。

**F8　脉冲会命中章内第一处同文，而非 locate 目标那一处；且无读屏播报**
- 位置：`web/src/reader.ts:2941-2955`（`findPulseRange` 对整章 `text` 做 `indexOf`，`:2947`），只有找不到时才用 `pulseFallbackRange`（`:2956`，以 `cmd.cfi` 定位）；`applyLocatePulse` 在 `:2974-2997`。
- 影响：F1 接线后，搜索命中若同词在章内出现多次，脉冲会标到第一处（可能不是跳转目标）。N-03 还要求「读屏播报一次跳转结果」，而 locate+脉冲路径没有任何 `announceLive`（`reader.ts` 仅 `:301`、`:317` 的回退条播报）。
- 修法：先取 `content.range(cmd.cfi)` 所在块（复用 `pulseFallbackRange` 的定位逻辑），在块内 `indexOf`，块内无命中再退回整章；或在宿主侧改发命中摘录片段（`hit.excerpt` 的命中段）而非整条 query。同时在 `applyLocatePulse` 成功后补一次 `announceLive(t('已跳到这句','Jumped to this line'))`。

**F9　桌面与 core 的证据结构形状不一致（两套真源）**
- 位置：`crates/desktop/src/app/features.rs:3992-3998` 的 TODO 写 6 字段、`id: "E3"`；core `crates/core/src/book_context.rs:1492-1506` 是 10 字段、`id: "§3"`、含 `number/chapter_title/chapter_href/paragraph_index`。
- 修法：把 TODO 改成直接引用 `glow_core::book_context::CompanionEvidence`，并按 core 形状调整 `CompanionEvidenceRow`（`features.rs:14-20`），避免接线时二次返工。

### 可选改进（P2）

- **F10**　`next`/`prev`/`search` 分支未调 `clearLocatePulse`（`reader.ts:3050-3075`），翻页后旧章高亮会挂到计时结束；建议在这三个分支也清一次。
- **F11**　`text-justify: inter-character`（`reader.ts:1058`）会把西文单词逐字母拉开——已提交的基线 `web/tests/__screenshots__/visual/reader-paper-book-style-on-win32.png` 第 3 行可见 "T h e  l i g h t  f a l l s"。建议改 `text-justify: auto`（或只对无空格的段落用 inter-character），改后重跑 `--project=visual --update-snapshots`。
- **F12**　脉冲底色用 32% accent（`reader.ts:1080`），高于 §2.2 墨痕 0.24/0.30 起点，正文 ≥7:1 未验算（既有 `::selection` 用 28%，`reader.ts:1056`）。建议对齐墨痕纪律并按 §2.2 公式验一次合成后对比度。
- **F13**　`layoutChanged`（`reader.ts:2677-2683`）不含 `book_style`；「同时改字号 + 切体例」时，分页模式的就地分支（`reader.ts:2735-2805`）不调 `syncIframeCssVars`，`data-book-style` 会停在旧值。建议把 `book_style` 计入 `layoutChanged`，或在该分支补一次 `syncIframeCssVars(activeView.contents.document)`。
- **F14**　`task test:web` 现在会跑只有 win32 基线的 `visual` project（见 §1.2 S-4）。
- **F15**　`#sleep-hint-extend` 的位置只在 `syncSleepHint` 时算一次（`web/src/radio/ui.ts:663-669`），窗口缩放或语言切换后可能与提示条重叠；建议在 resize 与 `applyLocale` 后重算。
- **F16**　`plan_segments`（`crates/core/src/tts.rs`）与阅读会话新字段（`model.rs`/`db.rs`/`store.rs`）均未接线，CHANGELOG.md:19-20 建议补「未接线」字样。

## 4　需主会话复跑的命令（本次未执行）

```
git diff --stat e881500..HEAD            # 确认本报告覆盖的文件集合
touch crates/core/src/lib.rs crates/desktop/src/app/mod.rs
cargo test -p glow-core --all-features --locked -- --list | grep -c companion_prompt   # 确认二进制属于当前源码
cargo test -p glow-core --all-features --locked
cargo test -p glow-reading --features ui-test --locked
cargo clippy --workspace --all-targets --locked -- -D warnings      # CHANGELOG:29 声称已全绿
cd web && GLOW_E2E_PORT=4211 npx playwright test --project=reader --project=a11y --project=visual
```

## 5　结论

- **合并判定：BLOCK**。三个阻断项都是「发布说明/契约宣称已落地，但生产路径不可达或输出错误」：F1（脉冲无发送方）、F2（摘录双重格式化）、F3（防剧透三道闸未接入 `mood.rs`）。三者都能用很小的改动修掉（各 5–20 行），但必须先修或先改 CHANGELOG/契约，再对外发布。
- 书籍体例与「再听 15 分钟」是本轮**真正端到端接线**的两项，视觉基线、桥接生成物、`web/dist`、双语与 a11y 门禁都跟上了，值得肯定；本轮的短板集中在**跨 lane 的接缝**（宿主↔Web、core↔桌面、规格↔实现），而不是单 lane 内部质量。