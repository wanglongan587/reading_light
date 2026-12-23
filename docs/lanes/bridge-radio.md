# Lane · bridge-radio（第六轮）

负责文件：`crates/core/src/bridge.rs`、`crates/desktop/src/app/radio_view.rs`、`web/src/radio/**`、`web/src/bridge.generated.ts`（生成物）。
经主会话两次裁决后**追加授权**（只做裁决要求的最小改动）：`crates/core/src/model.rs`（`RadioSettings` 两行）、`crates/desktop/src/radio.rs`（真静音原语）。
提交：`164a908`（① 真静音 + 可选变体）、`9480bcc`（`cargo fmt --all` 收口）、`2268c27`（② 胶囊纳入可读性求解）。**未 push。**

**越权改动（经主会话两次裁决授权，逐条写清行号范围）**：
- `crates/core/src/model.rs`：**1150–1151**（`RadioSettings` 新增 `#[serde(default)] pub muted: bool`）与 **1172**（`Default` 里 `muted: false`）；共 2 行，不升 state 版本、不改既有字段。
- `crates/desktop/src/radio.rs`：**1573**（`RadioCommand::SetMuted(bool)`）、**1575–1596**（`effective_radio_volume()` 与 `voice_sink_volume()` 两个纯函数）、**1786–1791**（`RadioPlayer::set_muted()`）、**1979–1981**（worker 的 `remembered_volume` / `muted`）、**2044–2057**（`SetVolume` / `SetMuted` 两个分支）、**2119–2121**（`Tune` 分支）、**1850–1852**（`ActivePlayback::set_volume` 走 `voice_sink_volume`）、**1934–1935**（`start_bed_playback` 的语音 sink）、**2158–2164**（调频静噪 sink 在 `volume <= 0.0` 时为 0）、**3199–3217**（新增单测）。

## 做了什么

### ① 真静音（可选事件变体 `set_muted`）

1. **桥接（可选变体 + 可选字段）**　`bridge.rs:524` 新增 `RadioBridgeEvent::SetMuted { muted: bool }`（线上名 `set_muted`）；`bridge.rs:433` 在 `RadioBridgeState` 追加 `#[serde(default, skip_serializing_if = "Option::is_none")] #[ts(optional)] pub muted: Option<bool>`；`bridge.rs:786` 解析白名单加 `"set_muted" => &["kind", "muted"]`，`bridge.rs:849` 校验分支为空（bool 由 serde 负责）。**未改信封、未改 `BRIDGE_PROTOCOL_VERSION`、未新增必需变体 / 必需字段**；11 命令 / 15 事件的冻结本体计数不变。
2. **反序列化兼容单测**　`bridge.rs:1602` `radio_mute_stays_optional_in_both_directions()`：合法 `set_muted` 解析成功；缺 `muted`、带多余字段、类型错一律拒收（等同旧宿主丢弃整条）；旧 `state.json`（无 `muted`）读回 `false` 且音量不变。既有往返用例补 `SetMuted { muted: true }`（`bridge.rs:1417`）与 `muted: None`（并断言序列化结果不含 `"muted"`）。
3. **宿主记忆**　`model.rs:1151` `RadioSettings.muted`（`#[serde(default)]`）+ `model.rs:1172` `Default` 为 `false`；不升 `CURRENT_STATE_VERSION` / `SCHEMA_VERSION`、不改既有字段。`volume` 始终保留静音前的值。
4. **真静音原语（`radio.rs`，授权范围）**　`radio.rs:1573` `RadioCommand::SetMuted(bool)`；`radio.rs:1580` `effective_radio_volume(volume, muted)`；`radio.rs:1590` `voice_sink_volume(vol)`（`vol <= 0.0 → 0.0`，否则维持原 `(vol*1.12).clamp(0.08,1.0)`）；`radio.rs:1789` `RadioPlayer::set_muted()`（走同一条命令队列）；worker 记 `remembered_volume` + `muted`（`radio.rs:1980`），`SetVolume` / `SetMuted`（`radio.rs:2045` / `2051`）与换台 `Tune`（`radio.rs:2120`）统一用同一条规则；`start_bed_playback` 的语音 sink 与 `ActivePlayback::set_volume` 改用 `voice_sink_volume`；调频静噪 sink 改为 `volume <= 0.0 → 0.0`。**muted=false 时行为与改动前逐字一致**（单测 `radio.rs:3203` 断言静音为 0、取消静音恢复、非静音路径不变）。
5. **宿主接线（`radio_view.rs`）**　`radio_view.rs:1380` 分派 `SetMuted` → `set_radio_muted()`（`radio_view.rs:935`）；`radio_view.rs:906` `radio_volume_display()`（原生音量条静音显示 0）、`radio_view.rs:916` `radio_fade_target()`（静音时床声 fade 0，否则睡眠渐暗）、`radio_view.rs:926` `apply_radio_mute()`；换台后重放静音（`tune_to_station`）、睡眠定时三处 fade 改走 `radio_fade_target()`；`radio_view.rs:496` 静音时不发布音频遥测（舞台不再对听不见的频带做反应）；`radio_view.rs:695` 状态里带 `muted`；**调整音量（滑块 / 键盘 / 拖动原生条）即取消静音并采用新值**（`radio_view.rs:971` / `1684` / `1694`）。
6. **Web 侧**　`index.html:139` 原来的 `<label class="vol-icon-label">` 换成 `<button id="btn-mute">`（**同一个图标、同一个位置，不新增常驻控件、不改首屏预算**），`aria-pressed` + `data-shortcut="M"`；`ui.ts:273` `muted`、`ui.ts:2109` `applyMuteChrome()`（写 `aria-pressed` / `aria-label` / `title`）、`ui.ts:2119` `showMutedVolume()`（滑块停在最小值、读数与 `aria-valuetext` 都是 0%）、`ui.ts:2125` `toggleMuted()`、`ui.ts:2149` `emitMuted()`（不再是空方法）；`M` 键接在 `P` 之后（受可编辑守卫与修饰键守卫约束）；`ui.ts:722` 状态同步读 `state.muted`；静音时 `↑/↓` 从宿主记住的音量起算，取消静音恢复原值。**未新增任何测试文件**（`web/tests/**` 不归本 lane）。

### ② 顶栏 / 纯享 / 入场胶囊纳入可读性求解（R08 #2）

`ui.ts:77` `PILL_MASK_FLOOR_PROCEDURAL = 0.54`；`ui.ts:576` `pillTextColors()` 读 `.top-btn` / `#pure-glow-pill` / `#entry-ritual-hint` 及其**全部后代**的计算色；`ui.ts:626-630` `applyCardGlassFloor()` 用同一个 `requiredToolbarMaskAlpha()`（3:1 必要图形）求解并写 `--pill-glass-floor`（程序化舞台恒 0.54，媒体底景 `max(0.62, 求解值)`，上限 `CARD_MASK_MAX`）；`radio.css:1729` 消费该变量。**未改规格、未改令牌。**

### 顺手清理（禁用词）

`web/src/radio/index.html`、`radio.css`、`ui.ts` 里的「静帧护眼」全部改为「静帧暖光」（3 处注释 + 1 处静态占位文案）；`radio_view.rs:17` 的台单标签「深空助眠 / Ambient Sleep」**未改**（见「未完成与风险」）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `CARGO_TARGET_DIR=target-local cargo test -p glow-core --all-features --locked bridge` | **10 passed / 0 failed**，含 `bridge::tests::radio_mute_stays_optional_in_both_directions ... ok` 与 `generated_typescript_bindings_are_up_to_date ... ok` |
| `CARGO_TARGET_DIR=target-local cargo check -p glow-reading --features ui-test --locked --all-targets` | **exit 0，0 error**；4 条 `unused variable: window / cx` 告警（`tests.rs` 既有，非本 lane 引入） |
| `CARGO_TARGET_DIR=target-local RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- radio` | **20 passed / 0 failed**，含新用例 `radio::tests::muted_sinks_get_zero_and_unmuting_restores_the_remembered_volume ... ok` |
| `CARGO_TARGET_DIR=target-local cargo fmt --all -- --check` | **exit 0**（先 `--check` 报 2 处、跑 `cargo fmt --all` 后归零；fmt 只动了 `radio_view.rs` 与 `radio.rs` 两个文件，已单独提交 `9480bcc`） |
| `cargo run -q -p glow-core --example export_bridge -- web/src/bridge.generated.ts` | 生成成功；`RadioBridgeEvent` 含 `{ "kind": "set_muted", muted: boolean, }`，`RadioBridgeState` 含 `muted?: boolean` |
| `node scripts/check-generated-sync.mjs -- web/src/bridge.generated.ts` | **OK**：`i/lf w/lf`，与 HEAD / index 逐字节一致 |
| `node scripts/check-shader-origin.mjs` | **OK**：7 个着色器来源声明齐全、0 违规（本 lane 未动 shaders） |
| `cd web && npx tsc --noEmit` | exit 0（①② 两次提交前各跑一次） |
| `cd web && npm run build` | exit 0（`web/dist/**` 不提交，验证后 `git checkout -- web/dist` 还原） |
| `npx playwright test --project=radio-fallback --project=a11y`（`GLOW_E2E_PORT=4199`，跑在重建后的 `web/dist` 上） | **6 passed / 0 failed（1.7 m）**：`radio-fallback` 3 条全绿；`a11y` 3 条全绿，其中电台页 axe **0 violation / 24 passing rule checks**（`aria-prohibited-attr` 已重新启用且未命中；仅剩 2 条既有 incomplete：`#fm-readout` / `#volume-readout` 背景渐变无法判色，与本 lane 无关） |
| `--project=radio-webgl`、`--project=lane`、`node scripts/check-css-audit.mjs` | **未跑** |

**重要方法学警告（必须读）**：共享 `target` 目录（`E:\reading_light\target` 的 junction）在本轮**会返回别的 worktree 的构建产物**——`target/debug/deps/glow_core-6457043bb68dc1ea.exe` 的 dep-info 指向 `pi-worktree-449fd9f2-…`，`--list` 里没有本 lane 新增的用例，用它跑出来的「9 passed」**不是本 lane 的证据**。本 lane 改用私有 `CARGO_TARGET_DIR=target-local`（已写进 `.git/info/exclude`，不进仓库）重跑，上面第一行是私有目录的真实输出。**其他 lane 若也在共享 target 上验证 Rust，请同样复核。**

## 需要修订 DESIGN.md 的条目（收尾 lane 统一写）

1. **§7.1 登记（必须）**　建议条文：「**登记：电台信封的可选事件变体 `set_muted` 与可选状态字段 `muted`（如实记录）**　`RadioBridgeEvent` 新增可选变体 `SetMuted { muted }`（`crates/core/src/bridge.rs:524`，线上 `kind: "set_muted"`），`RadioBridgeState` 追加可选字段 `muted?: boolean`（`bridge.rs:433`，`serde default` + `skip_serializing_if` + `ts(optional)`）。用途：真静音——宿主音量 clamp 到 0.05–1.0，`set_volume` 无法表达静音。① 缺省不传 / 不发：旧正文不会发送该变体，旧宿主 `parse_radio_event` 拒收未知 `kind` 后整条丢弃（`radio_view.rs` 的 `let Ok(..) else { continue }`）；旧宿主发的状态里没有 `muted`，新正文按 `false` 处理。② 已重新生成 `web/src/bridge.generated.ts` 并通过 `generated_typescript_bindings_are_up_to_date`。③ 变体名、线上名与用途已在此登记。**不新增必需变体 / 必需字段、不改信封、不改 `BRIDGE_PROTOCOL_VERSION = 1`**；11 命令 / 15 事件与电台 `RadioBridgeCommand` 的冻结本体计数不变。宿主侧：`crates/desktop/src/app/radio_view.rs:935` `set_radio_muted()`；Web 侧：`web/src/radio/ui.ts:2149` `emitMuted()`（按钮 `web/src/radio/index.html:139`，`M` 键）；回归：`crates/core/src/bridge.rs:1602`。」
2. **§6.2 / §6.4 把「`M` 静音：未做」改为已落地**　建议条文：「`M` 静音：已落地。真静音走可选变体 `set_muted`（§7.1）；静音态随 `RadioSettings.muted` 跨重启记忆，`volume` 保留静音前的值，取消静音恢复原值；所有 sink 在静音时为 0.0（不是 0.05 / 0.08 的 clamp 下限），床声 fade 同步为 0 且不发布音频遥测；调整音量（Web 滑块、`↑`/`↓`、原生音量条）即取消静音并采用新值。静音状态位走既有音量图标的 `aria-pressed` / `aria-label`（图标位置不变，未新增常驻控件，未改首屏预算）。」
3. **§6.2「右栏纳入可读性求解：已落地（顶栏未纳入，待实现）」改为全部纳入**　建议条文：「顶栏胶囊 / 纯享胶囊 / 入场提示已纳入同一求解器（`--pill-glass-floor`，3:1 必要图形目标，程序化舞台 0.54，媒体底景下限 0.62），读取这些表面及其全部后代的计算色。」
4. **§9 禁用词**　`web/src/radio/**` 的「护眼」已清；但 `web/src/shared/i18n.ts` 的 `freezeFrame: '静帧护眼'` 仍是**运行时可见文案**（`applyLanguage()` 会覆盖 `index.html` 的静态占位），需要 copy lane 同步改成「静帧暖光」，否则本 lane 的清理只是注释级。

## 需要别人配合

1. **web lane / 主会话：`web/tests/radio-round5.lane.spec.ts` 第 3 条用例现在必然红。** 该用例断言「按 `m` / `M` 后 `__glowRadioEvents` 为 0 且读数不变」（注释写明「M is not wired this round」）。本 lane 按任务把 `M` 接线后这条断言与实现相反，需要改成断言发出 `{ kind: 'set_muted', muted: true }`、读数变 0%、`#btn-mute[aria-pressed="true"]`，再按 `M` 恢复。**本 lane 无权改 `web/tests/**`，未动。**
2. **copy / i18n lane**：`web/src/shared/i18n.ts` 的 `freezeFrame`（「静帧护眼」）改为「静帧暖光」，中英同步（英文 `Freeze frame` 无禁用词）。
3. **收尾 lane**：把 `RADIO_LOCAL_COPY` 新增的 4 条（`mute` / `unmute` / `announcedMuted` / `announcedUnmuted`）与既有的 5 条一起并入共享文案表；本 lane 沿用 lane-local 双轨写法，未动 `i18n.ts`。
4. **集成阶段**：重建 `web/dist`（本 lane 未提交 `web/dist/**`）；复跑 `npx playwright test --project=radio-webgl --project=radio-fallback --project=lane` 与 `task check:css-audit`（本 lane 新增的 CSS 只用既有变量、无手写颜色 / 时长 / 圆角，理论上零新增违规，但**未跑**该门禁）。

## 未完成与风险

1. **本 lane 未跑完所有门禁**（时间预算耗尽，如实登记）：`--project=radio-webgl`、`--project=lane`、`node scripts/check-css-audit.mjs` **未执行**。已跑的是上表全部条目（含 `radio-fallback` + `a11y` 6 条全绿）。本 lane 新增的 CSS 只用既有变量、无手写颜色 / 时长 / 圆角 / `!important`，理论上零新增违规，但**未跑** `check-css-audit` 复核。`--project=lane` 里 `radio-round5.lane.spec.ts` 第 3 条**预期红**（见「需要别人配合」第 1 条）。
2. **③ 玻璃成本封顶的实测数据未产出**（R22 #4）。原因：需要真实渲染对比「7 组表面全开 SVG 色散」与「仅词卡 + 调频带 2 组」，而本轮剩余时间不足，且 `glass.ts` 的色散是按表面逐个写内联 `--glass-filter`，做对比需要一次可重复的测量脚本（`web/tests/**` 不归本 lane）。**给出裁决建议**：不要凭 R22 的「读码 + 推断」修订 §6.2；先在集成阶段用 `?glass=dispersion`（`ui.ts::initGlass()` 的验证专用开关）跑一次「全部表面」对「只留 `#lyric-card` + `#fm-ribbon`」的帧间隔对比（同一台机器、同一场景、≥300 帧、`RadioDebugSnapshot.gpuQueryMs` 与 rAF 间隔各取中位数），拿到数字再决定是否把「同时启用 SVG 色散的表面 ≤ 2」写进 §6.2。**本 lane 不给结论。**
3. **静音时语音遥测已停，但语音 sink 的 `VoiceMeterSource` 仍在音频线程里跑**（`radio.rs` 不归本 lane 的部分未改）；静音是「sink 音量 0」，不是停止合成，因此静音期间仍会合成并丢弃夜话语音（CPU 开销与未静音相同）。
4. **旧宿主的自愈行为**：新正文对旧宿主发 `set_muted` 会被丢弃，下一次状态同步把 `muted` 拉回 `false`，按钮自动弹起——不会留下「UI 说静音、实际有声」的假态，但用户会看到按钮闪一下。
5. **「深空助眠 / Ambient Sleep」未改**：`radio_view.rs:17` 的 `GENRE_SEARCH_TAGS` 是台单搜索的流派标签，「助眠」属禁用词，但它是**面向用户的检索标签**且可能与别处（CHANGELOG / 其它 lane 的文案）耦合，改动会超出「顺手清理」的范围；建议 copy lane 统一改成「深空环境音 / Ambient Soundscape」。
6. **`radio.rs` 是本轮唯一被授权修改的非本 lane 文件**：改动集中在 `SetMuted` / `effective_radio_volume` / `voice_sink_volume` / worker 三个赋值点，合并时若与别的 lane 冲突，冲突面就是这几处。

## 规格增量登记

- **桥接**：新增**可选事件变体** `RadioBridgeEvent::SetMuted { muted }` 与**可选字段** `RadioBridgeState.muted: Option<bool>`；已重新生成 `web/src/bridge.generated.ts`（生成物，未手改）；DESIGN §7.1 登记条文见上（待收尾 lane 写入）。信封、`BRIDGE_PROTOCOL_VERSION`、11 命令 / 15 事件冻结本体**均未改**。
- **持久化**：`RadioSettings.muted`（`serde default false`，不升 state 版本）。
- **颜色 / 令牌**：未改 `design/tokens/**`；新增的运行时 CSS 变量只有 `--pill-glass-floor`（`ui.ts` 写，CSS 兜底 0.54）。新增 CSS 无手写颜色 / 曲线 / 时长 / 圆角 / `!important`。
- **着色器**：未触碰 `web/src/radio/shaders/**`。
- **新增门禁**：无。新增单测 2 条（`bridge.rs:1602`、`radio.rs:3203`），均挂在既有 `cargo test` 入口下。

---

## 收尾裁决（合并后，2026-12-23 · 详见 `docs/lanes/round6-closeout.md` §4.2）

- **③ 玻璃成本封顶：按 DESIGN 裁决为「不实现」（不把「同时启用 SVG 色散的表面 ≤ 2」写进代码或规格）。**
  - 核对：DESIGN §6.2 明文「歌词、调频带和控制台用玻璃表面」「支持时开启 SVG 色散，软件渲染、减动、`renderScale < 0.8` 或用户关闭时回退普通磨砂并准确呈现开关状态」，v2.5 ⑤ 固定色散滤镜链；没有表面数上限，也没有每帧玻璃重算的帧预算条文。
  - 证据状态：R22 #4 是读码 + 推断、未实测，且 R22 自己写明不要据此修订 §6.2。本机 Playwright 走 SwiftShader 软件渲染，不能代表真机 GPU / WebView2。
  - 裁决：维持现状（用户可用 `G` 开关 + 四条自动回退）。后续若在真机用 `?glass=dispersion` 测出「全部表面」对「仅词卡 + 调频带」超帧预算，先修订 §6.2 再改 `radio.css` / `glass.ts`。
- 合并后 `node scripts/check-css-audit.mjs` exit 0（282 / 282 / 0 违规）；`node scripts/check-copy.mjs` exit 0。
