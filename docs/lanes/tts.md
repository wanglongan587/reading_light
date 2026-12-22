# lane/tts · 听书：正在读状态条与逐句跟随

## 做了什么

### 1. 播放管线：预取 + 句间静音 + 单段容错 + 降级提示（`crates/desktop/src/tts.rs`，整文件重写播放循环）

- **合成与播放解耦**：新增独立合成线程 `glow-tts-synth`（`synth_worker_loop`），播放线程 `tts_worker_loop` 只做命令处理与播放推进；两者用 `SynthJob` / `SynthOutcome` 通道连接，结果带 `generation`，过期结果直接丢弃。
- **预取**：`prefetch_index(current, len)`（`tts.rs`）决定下一段下标；**播放第 N 段期间**立刻为第 N+1 段发 `SynthJob`（复用 `tts_cache` 分段缓存，缓存命中时合成线程直接返回）。内存里只保留一段预取结果。
- **句间静音**：`DEFAULT_SEGMENT_GAP_MS = 350`，`segment_gap()` 钳制 0–2000 ms；`TtsPlayer::set_gap_ms()` 可配置（宿主 UI 暂未暴露开关）。
- **降级不假装流畅**：`should_flag_degraded(waited, played_any)`（`DEGRADED_HINT_AFTER_MS = 400`，且本会话已播过至少一段）→ `TtsExtra.degraded = true` + hint「合成稍慢，这一句正在准备…」，此时自然退化为「播完再合成」。
- **单段失败不终止整书**：`FailureTracker`（`MAX_CONSECUTIVE_FAILURES = 3`）——单段合成 / 解码 / 输出设备失败时跳过该段、`TtsExtra.skipped += 1`、hint「有一句没能合成，已跳过，继续往下读。」并继续下一段；**连续 3 段**失败才 `active = false` 并写 `TtsStatus.error`。
- **其它**：一次会话复用同一个 `OutputStream` + `Sink`（旧实现每段新建一次设备流）；新增 `TtsCommand::SetRate`（`TtsPlayer::set_rate`）——改语速立即按新语速重新合成当前句；`TtsPlayer::extra()` 暴露 `TtsExtra`。
- **新增单测（文件底部 `#[cfg(test)] mod tests`，6 条）**：`prefetch_targets_the_next_segment_only`、`single_failure_skips_and_only_consecutive_failures_stop`、`degraded_hint_only_after_prefetch_missed_a_played_segment`、`segment_gap_defaults_to_350ms_and_is_clamped`、`duck_envelope_ducks_at_once_and_releases_after_the_delay`、`duck_target_gain_is_about_minus_twelve_db`。

### 2. 契约（`crates/core/src/bridge.rs`；本 lane 唯一被允许的例外，**纯追加**）

- `BridgeCommand::TtsHighlight` 新增**可选**字段：`index?: number`、`total?: number`、`state?: TtsPlayState`、`rate?: number`、`hint?: string`、`sleep_remaining_secs?: number`。全部 `#[serde(default, skip_serializing_if = "Option::is_none")]`——旧宿主只发 `text`(+`chapter`) 时序列化结果里不出现任何新字段，旧形状 JSON 仍可解析。
- 新增可选事件变体 `BridgeEvent::TtsControl { action: TtsControlAction }`（线上 `kind: "tts_control"`）与 `TtsControlAction = play_pause | prev | next | rate_up | rate_down | close`、以及 `TtsPlayState = playing | paused | loading`。
- `parse_event` 增加 `"tts_control" => &["kind","action"]`；未知动作 / 多余字段一律 `Err`（旧宿主遇到未知 `kind` 本来就 `bail` → 丢弃，无副作用）。`render_typescript_bindings()` 追加两个新枚举的 decl，并重新生成 `web/src/bridge.generated.ts`。
- 新增单测 `tts_highlight_optional_fields_default_and_tts_control_event_parses`（缺省不序列化、旧形状可解析、`tts_control` 可解析、未知动作与多余字段被拒）。

### 3. 宿主侧接线

- `crates/desktop/src/app/features.rs`：
  - `tick_features` 第 5 段重写：读 `player.status()` + `player.extra()`；**只有状态指纹 `tts::TtsBarSync`（下标 / 状态 / 语速 / 提示 / 睡眠余量）变了才重发 `tts_highlight`**，同一句不会重复推；整书停止时才把 `TtsStatus.error` 升到宿主错误条（单段跳过只走状态条提示，不弹窗）；压低改由 `tts_duck_envelope` 驱动。
  - 新增 `tts_sleep_remaining_secs()`（仅「随静读计时停播」开启且定时在跑时返回余量）与 `handle_tts_control()`（分发到既有 `Tts*` 动作；倍速步长 `TTS_RATE_STEP = 0.05`）。
  - `tick_features` 开头消费 `tts_pending_control` 队列。
  - `Action::TtsRate` 改为立即生效（`player.set_rate`）；`Action::TtsStop` 不再立刻取消压低（交给 envelope 延迟恢复）。
- `crates/desktop/src/app/mod.rs`：新增 3 个字段（`tts_extra` / `tts_duck_envelope` / `tts_pending_control`）、`tts_last_synced_segment` 类型改为 `Option<tts::TtsBarSync>`、bridge import 追加两个新枚举。
- `crates/desktop/src/app/actions.rs`：**一处授权越界 arm**（`BridgeEvent::TtsControl { action } => self.tts_pending_control = Some(action)`）——`fn event` 对 `BridgeEvent` 是穷尽匹配，不加 arm 无法编译；只入队，逻辑全在 `features.rs`。

### 4. Web 阅读面

- `web/src/index.html`：新增 `#tts-bar`（缺省 `hidden`，`role="toolbar"`，双语 `aria-label="正在读 / Now reading"`）：当前句 + 上一句 / 播放暂停 / 下一句 + 倍速（− / `1.00×` / +）+ 睡眠余量 + 提示 + 关闭。
- `web/src/reader.css`：贴底居中、纸色 + 1px 细边、无 `backdrop-filter`、只动 `opacity`/`transform`（180 ms）、`reduced_motion` 与 `prefers-reduced-motion` 下无过渡、触控 44×44、forced-colors 适配。不进入专注模式工具条（独立元素），不新增常驻项。
- `web/src/reader.ts`：
  - 状态条：`updateTtsBar()` 只在数值变化时写 DOM（睡眠余量 `mm:ss` 仅在宿主给值时显示）；控件发 `{kind:'tts_control',action}`；Esc（条可见时）发 `close` 并收起，且**不再叠加宿主 `escape`**。
  - 逐句跟随：`applyTtsAnnotation(cfi, range, allowScroll)` 先把句子坐标折回宿主阅读容器，**当前句中心距可见区域中心 > 40% 可见高度才 `scrollIntoView({block:'center'})`**；`wheel` / `touchstart`（绑在正文 iframe 文档上）后暂停自动跟随 4 s；**任何正文文档里存在非空选区时只换高亮、不滚动、不换页**；仅状态变化（同一句）不重复滚动；`tts_clear` 清临时高亮并收起状态条，不动真实划线。
- `web/tests/tts.lane.spec.ts`（新建，4 条）：高亮出现且该句滚入视口；状态条出现 / 控件发上行事件 / 双语可访问名称 / Tab 可达 / Esc 关闭；状态刷新 + `tts_clear` 收起并清高亮；选区进行中不滚动且选区保留。

### 5. 压低背景

- 常量（`crates/desktop/src/tts.rs`）：`DUCK_GAIN_DB = -12.0`（`duck_gain()` ≈ 0.251）、`DUCK_ATTACK_MS = 600`、`DUCK_RELEASE_DELAY_MS = 1200`。
- `DuckEnvelope::update(want_duck, now)`：朗读时立刻压低，停止后 **1.2 s** 才恢复（避免句间停顿把背景声景抽走又弹回）；仍受既有「智能压低」开关 `store.state.tts.duck_soundscape`（默认 true，DESIGN §8 第 18 项）约束。
- **600 ms 斜坡未落地**：`SoundscapeHandle::set_ducking` 只接受布尔值（落点 0.24 ≈ −12.4 dB，与本常量同量级），实际平滑是 `soundscape.rs` 的逐采样指数平滑（系数 0.0012，时间常数约 19 ms）。斜坡需要声景侧数值接口，见「需要别人配合」。

## 为什么（引用研究结论编号）

- R05 摘要 1 / §7 表第 1–3 条：段=句已成立，播放前发 `tts_highlight` 即可；真正缺的是**预取**与**单段失败不终止整书**。
- R05 摘要 3 / B1：Kokoro 在 RPi4 上 RTF 4.470，**不能假设桌面一定实时** → 必须做「合成慢于播放自动降级 + 提示」，不假装流畅。
- R05 §2 参数表：句级高亮、开始播放时高亮 / 下一段切换、跟随滚动 40% 阈值、手动滚动暂停 4 s、停止只清临时高亮、读屏只在状态变化时播报（状态条 hint 用 `role="status"`，不逐句推送）。
- R05 §1：状态条「按需出现、只此一条、不新增第二处进度、上一句/下一句语义为 `segment_index ± 1`（不做 ±15 s）、语速 0.5–2.0 步长 0.05 且改变后重合成当前段、睡眠余量仅定时开启时显示、只动 opacity+transform ≤ 200 ms」。
- R05 §4 / A10：声景与朗读同属一个 app，**系统不会替你压低，必须自己实现**；−12 dB 为设计取值（Android 文档不给数值）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cargo fmt --all` | 干净 |
| `CARGO_TARGET_DIR=E:/reading_light/target cargo check -p glow-reading --features ui-test --locked` | 通过（`Finished dev profile`，仅剩的 dead_code 提示已用 `#[allow(dead_code)]` + 注释说明） |
| `cargo run -q -p glow-core --example export_bridge -- web/src/bridge.generated.ts` | 重新生成，含 `TtsPlayState` / `TtsControlAction` |
| `CARGO_TARGET_DIR=<worktree>/.verify-target cargo test -p glow-core --locked --lib bridge::tests::` | **9 passed / 0 failed**（含新增 `tts_highlight_optional_fields_default_and_tts_control_event_parses` 与 `generated_typescript_bindings_are_up_to_date`） |
| `CARGO_TARGET_DIR=<worktree>/.verify-target cargo test -p glow-reading --features ui-test --locked tts::` | **6 passed / 0 failed**（`prefetch_targets_the_next_segment_only`、`single_failure_skips_and_only_consecutive_failures_stop`、`degraded_hint_only_after_prefetch_missed_a_played_segment`、`segment_gap_defaults_to_350ms_and_is_clamped`、`duck_envelope_ducks_at_once_and_releases_after_the_delay`、`duck_target_gain_is_about_minus_twelve_db`；172 filtered out） |
| `cd web && npm run build` | 通过（`tsc --noEmit` + esbuild） |
| `GLOW_E2E_PORT=4392 npx playwright test --project=lane tests/tts.lane.spec.ts` | **4 passed**（高亮+滚入视口 / 状态条+上行事件+键盘+Esc / 状态刷新+tts_clear / 选区不被打断） |
| `GLOW_E2E_PORT=4393 npx playwright test --project=reader` | 49 passed / 3 failed；3 个失败为 teardown/几何类，且**与本 lane 无关**（见风险） |
| 同上再跑一次（`GLOW_E2E_PORT=4396`） | 50 passed / 2 failed（失败用例与第一次**不重叠**，均为 `Tearing down "context" exceeded the test timeout`，机器被多 lane 构建占满时出现） |
| 隔离复跑：`-g "closing and reopening…\|a failed replacement book…\|stage05 P1-02"`（含改动 / `git stash` 基线各一次） | 两种情况均 **3 passed** |

> 说明：共享 `CARGO_TARGET_DIR` 下 `cargo test -p glow-core` 曾执行到**别的 worktree 的同名二进制**（202 tests，不含本 lane 新增用例）；因此核心与桌面单测改用本 worktree 私有 `.verify-target` 复跑。

## 规格增量（需要写进 DESIGN.md）

1. **§7.1 桥接登记（纯追加，不升 `BRIDGE_PROTOCOL_VERSION`）**
   - `BridgeCommand::TtsHighlight` 可选字段：`index?: number`、`total?: number`、`state?: "playing"|"paused"|"loading"`、`rate?: number`、`hint?: string`、`sleep_remaining_secs?: number`。缺省不传；旧宿主 / 旧正文行为不变。
   - 可选事件变体 `BridgeEvent::TtsControl { action: "play_pause"|"prev"|"next"|"rate_up"|"rate_down"|"close" }`（线上 `kind: "tts_control"`）。旧宿主 `parse_event` 对未知 `kind` 直接丢弃。
2. **§8 第 17 项补充**：句间 350 ms 静音（可配置）；后台预取下一段；单段合成/播放失败跳过并给一次不打断提示，**连续 3 段**失败才停整本书；合成慢于播放时降级为「播完再合成」并在状态条提示。
3. **§8 第 18 项补充**：听书时声景压低目标 −12 dB、停止后 1.2 s 恢复；600 ms 斜坡待声景侧数值接口落地。
4. **契约 §1**：「正在读」条按需出现（仅听书时），不计入书页 ≤4 常驻，不新增第二处进度，不进入专注模式工具条；睡眠余量仅在定时开启时显示。

## 风险与未完成

1. **600 ms 压低斜坡未落地**（声景只有布尔接口）；当前生效的是「立刻压低 + 停止后 1.2 s 恢复」。
2. **播放管线未做端到端音频验证**：本机无 TTS 配置 / 无可用音频设备的沙箱里无法起播；单测覆盖的是纯逻辑（预取下标、失败策略、降级判定、句间静音、压低包络）。真实合成/预取时序需在有设备的环境复测。
3. **未做原生界面自检截图**（时间预算内未启动应用）。
4. **`--project=reader` 全量两次运行各有 2–3 个用例失败**，两次失败集合不重叠、均为 teardown 超时，且这些用例在隔离运行（含 `git stash` 基线）下全绿——判断为多 lane 并发负载所致，非本 lane 改动。
5. **点击句子 seek 未做**（R05 §2）：需要 WebView → 宿主的定位上行通道，本轮只加了状态条控件通道。
6. R05 §1 的全局快捷键（空格 / `[` `]` / `Shift+←→`）未采纳，避免与正文既有按键冲突；状态条只保证 Tab 可达与 Esc 关闭。
7. **磁盘**：验证期间为避开共享 target 的二进制串扰，在本 worktree 建了私有 `.verify-target`（约 3 GB），一度把 E: 盘写满（`git add -A` 报 `No space left on device`）；已 `git reset` + 删除该目录并确认未进入提交，磁盘恢复到 3.2 GB 可用。集成阶段请留意各 lane 的私有 target 占用。
8. `TtsExtra.skipped` 未进核心 `TtsStatus`（`crates/core/src/tts.rs` 不在本 lane 文件内），目前只经状态条 hint 体现。

## 需要别人配合

1. **`crates/desktop/src/soundscape.rs`**：暴露数值型压低接口（例如 `set_duck_gain(f32)`），以便按 `DUCK_GAIN_DB = -12` / `DUCK_ATTACK_MS = 600` 落地斜坡；本 lane 的常量与包络已在 `tts.rs` 就位。
2. **`crates/desktop/src/app/actions.rs`**：本 lane 按授权加了 1 处 `BridgeEvent::TtsControl` 入队 arm（`fn event` 穷尽匹配所必需），请集成时确认保留。
3. **`crates/desktop/src/app/mod.rs::start_audio`**：仍直接按 `tts_status` 调 `handle.set_ducking(..)`，未走 `tts_duck_envelope`；建议后续统一。
4. **core lane**：若要把 `skipped` / `degraded` 提升为 `TtsStatus` 字段（便于设置页与诊断），需在 `crates/core/src/tts.rs` 增字段。
5. **集成阶段**：`web/dist` 未提交，需从合并后的源码重建；`web/src/bridge.generated.ts` 必须与 `bridge.rs` 同步（`task check:contracts`）。
