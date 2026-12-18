# lane/fix-c · 把规格与文档对齐到当前合并态（只改事实）

分支 `lane/fix-c`，worktree `E:/wt/fix-c`（基线 `b8eb39e`，已含 ai-wire / sessions-ui / reader / radio-web / journal / quality 等合并态）。
只改了授权的 4 个文件：`DESIGN.md`、`docs/UI_TRIAGE_CONTRACT.md`、`CHANGELOG.md`、`Taskfile.yml`（仅 `test:web` 一处）。未改 `crates/core/src/bridge.rs`、`web/src/bridge.generated.ts` 与任何源码。

## 做了什么

1. **F4 过期现状列**
   - `DESIGN.md` §3.5「已知缺口」：②（关闭钮 28×28）已过期，改为「已是 32×32」并给出 `web/src/reader.css:64`（触控 44×44 见 `:117`）；①（aria-label 固定中文）已由 reader lane 修好，改为按实现记录 `web/src/reader.ts:1225-1227` 的 `applyLocale()` 双语写入。同时如实记下「现有回归用例未断言语言切换与命中区尺寸」。
   - 契约 §6 的 N-02 / N-04 / N-05 现状列逐条改为已落地并补「证据位置」（真实 `文件:行号` + 用例名），见下 2 / 3 / 4。
2. **F5 N-02 入口路径**：契约 §6 N-02 的目标入口由「书页 → 工具 → 排版调音台」改为「偏好设置 → 阅读空间 →『书籍体例』开关（`crates/desktop/src/app/themes_view.rs` 的 `SettingsTab::Spaces` 分支）」，通过条件首句同步。`DESIGN.md` §2.4 的「实现状态」按实现重写（`mod.rs:2703` 发送 `Some(...)`、正文 `reader.ts:1040` 消费、回归用例两条），但**没有**改写 §2.4 正文里「开关属于工具 → 排版调音台」这句规格表述（见「需要主会话裁决的事项」）。
3. **F6 摘录（N-04）规格裁决**：`DESIGN.md` §4.1「第一阶仅三组」写成已裁决状态（摘录并入既有页边回响动作组、`#excerpt-btn` 在 `#echo` 之后、不新增分隔符、仍走 `BridgeEvent::Copy`），并明确写「`#selection-pill .pill-action` 守卫断言由 2 改 3 是**规格变更**而非放松」（`.hl-dot` 仍 4、`.pill-sep` 仍 1、新增「`#excerpt-btn` 前一兄弟是 `#echo`」断言）。契约 §6 N-04 的通过条件与现状列同口径改写。
4. **F7 呼吸室文案**：`DESIGN.md` §8 第 23 项与契约 §4 第 23 项由「4-7-8 呼吸室 / 验吸 4、停 7、呼 8」改为「默认 6 次/分（吸 4 秒、呼 6 秒，无屏息），4-7-8 为可选项并标注『证据较弱』」，契约行补 `breath_tick` / `breath_pattern_from_flags` / `BREATH_PATTERN_SIX_BPM` / `BREATH_PATTERN_FOUR_SEVEN_EIGHT` 锚点。
5. **契约 §6 与 `RadioUiAction::ExtendSleepTimer`**：§6 引言由「不得新增变体」改写为与 `DESIGN.md` §7.1 同款口径——不得新增**必需**变体 / 必需字段、不改信封、不改 `BRIDGE_PROTOCOL_VERSION = 1`；**允许新增可选变体 / 可选字段**，条件是 ① 旧宿主与旧正文可安全忽略 ② 重新生成 `web/src/bridge.generated.ts` 并过 `task check:contracts` ③ 在 DESIGN §7.1 登记；并登记本轮的 `RadioUiAction::ExtendSleepTimer { minutes }`（`crates/core/src/bridge.rs:437`）。§6 放行条件同步改为「不得新增必需桥接变体 / 必需字段」。`DESIGN.md` §7.1 新增「登记：电台信封的可选变体」段（含旧宿主丢弃无法解析事件的证据 `radio_view.rs:1244-1247`、宿主处理 `radio_view.rs:1287`、Web 发送 `web/src/radio/ui.ts:692`、按钮 `web/src/radio/index.html:415`），并把 §7.1 末尾「两个字段均未消费」的过期句改为真实接线状态。
6. **CHANGELOG 第三轮条目核对**：①「AI 共读（core 能力）」→「AI 共读三道闸（已落地，已接线）」并补 `mood.rs::finalize_companion_reply` / `features.rs` 的 `RefreshCompanion`、`companion_error_text`、`companion_evidence_rows`；②「跳转命中脉冲」→「能力已就绪，尚未接线」（正文已消费 `Locate.pulse`，桌面 `actions.rs` 三处仍固定 `pulse: None`）；③「听书分句」→「能力已就绪，尚未接线」（`crates/core/src/tts.rs::plan_segments` 目前只有 core 单测调用，听书仍走 `book_context::extract_tts_segments`）。
7. **S-4**：`Taskfile.yml` 的 `test:web` 由 `npx playwright test` 改为 `npx playwright test --project=reader --project=radio-webgl --project=radio-fallback`，与 `.github/workflows/ci.yml:221` 一致（同时避免 `test:web` 顺带跑机器相关的 `a11y` / `visual` 两个 project）。
8. **同类过期事实（顺带修正，均为「现状列 / 实现状态」文字，不动规格结论）**：契约 §6 N-01 的缺口列（与 §3.5 同源过期）、N-03 现状列（正文已消费、桌面未接线）、N-06 现状列（首次聚焦提示已落地）；`DESIGN.md` §6.4 实现状态（首次聚焦提示已实现）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `git diff --stat` | 仅 `CHANGELOG.md`、`DESIGN.md`、`Taskfile.yml`、`docs/UI_TRIAGE_CONTRACT.md` 四个授权文件（+ 本报告） |
| 文档引用路径 `test -e` 逐条核对 | 25 条路径全部存在 |
| 文档引用行号抽查（`sed -n '<行>p'`） | `bridge.rs:99/163/437`、`model.rs:1441`、`mod.rs:2703`、`themes_view.rs:639`、`features.rs:6116/2804`、`actions.rs:1831/1837/2907`、`radio_view.rs:1287`、`reader.css:55/64/117`、`index.html:27/53`、`radio/index.html:113/415` 全部命中对应内容 |
| `touch crates/core/src/lib.rs crates/desktop/src/app/mod.rs` → `cargo test -p glow-core --locked design_ssot_version_matches_design_md_first_line -- --list` | 1 test（确认跑的是本 worktree 源码） |
| `cargo test -p glow-core --locked design_ssot_version_matches_design_md_first_line` | 1 passed（`DESIGN.md` 首行仍以 `v2.4` 结尾，在线门禁未受影响） |
| `cargo fmt --all -- --check` | 干净（0 diff） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 干净（0 警告） |
| `cargo run -q -p glow-core --example export_bridge -- <临时路径>` + `diff` | `web/src/bridge.generated.ts` 与 Rust 定义一致（含 `extend_sleep_timer`），未改动仓库文件 |

未运行 Playwright / `npm`（本 lane 无 web 代码改动；`npm install` / `npm ci` 按硬约束禁止）。

## 与 DESIGN.md 的关系

- 全程只改「实现状态 / 现状列 / 证据位置 / 入口路径」这类事实，未改任何设计结论、编号、预算数字与版本号；`DESIGN.md` 首行仍为 `v2.4`（`crates/core/src/online.rs` 门禁与单测已复验）。
- 三处规格结论按主会话裁决落地：摘录并入既有动作组（§4.1 + 契约 N-04）、呼吸室默认 6 次/分（§8 第 23 项 + 契约 §4 第 23 项）、可选变体口径（§7.1 登记 + 契约 §6）。
- 新写的证据位置一律指向真实 `文件:行号` 或真实用例名；未验证的部分（如「回退条双语与命中区无专门回归断言」）如实写成遗留项，不写成已验。

## 风险与未完成项

1. 行号是当前快照的绝对行号，后续任何 lane 改动对应文件都会让行号漂移；用例名与文件路径是稳定锚点。
2. 回退条双语（`applyLocale()`）与 32×32 命中区目前**没有**专门的 Playwright 断言，只有源码级证据；已在 §3.5 与契约 N-01 记为遗留。
3. `Locate.pulse` 桌面侧仍未接线（`actions.rs` 三处 `pulse: None`），搜索 / 书签跳转不会产生脉冲；CHANGELOG 与契约 N-03 已按「能力已就绪，尚未接线」表述。
4. `glow_core::tts::plan_segments` 无生产调用方；已按「能力已就绪，尚未接线」表述。
5. 本 lane 未改 `docs/research/round2/README.md`（无需要改动的事实）。

## 需要主会话裁决的事项

1. **`DESIGN.md` §2.4 正文仍写「开关属于工具 → 排版调音台内的既有控件位」**，与实现（偏好设置 → 阅读空间）不一致。任务只授权改契约，故我只在该节「实现状态」里如实记录实际位置并标注「该句是否随之改写待裁决」。请裁决：是否把 §2.4 这句也改为「偏好设置 → 阅读空间」。
2. **`DESIGN.md` §7.1 的裁决原文仍写「不新增变体」**，而本轮已登记一个可选电台变体、契约 §6 也已改为「允许可选变体 / 可选字段」。我在 §7.1 新增的登记段里标注了「主会话第三轮裁决：可选变体与可选字段同口径」，但没有改写原裁决句。请裁决：是否把 §7.1 的裁决句同步改为「不新增必需变体」。
3. 契约 §5 S-13（Bridge v1 零漂移）仍写「书海未向桥接协议新增任何字段或变体」。本轮新增的是电台信封变体，书海确实未新增，故未改；若主会话希望 S-13 显式说明「电台信封不在该断言范围内」，可再补一句。
