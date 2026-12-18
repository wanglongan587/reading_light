# lane/radio-web · 电台 WebView 舞台（睡眠提示 / 调频提示 / 无障碍 / 低配护栏）

分支 `lane/radio-web`，worktree `E:/wt/radio`。只改本 lane 允许的文件；未触碰 `crates/core/src/bridge.rs`、`web/src/bridge.generated.ts` 与任何 Rust 模块。

## 做了什么

### 1　睡眠定时「闭眼续时」——到期前 60 秒舞台提示（无按钮）

- 新增 `#sleep-hint`（`web/src/radio/index.html`，与 `#toast-region` 同级、位于 body 末尾）：
  - 属性：`role="status"`、`aria-live="polite"`、`aria-atomic="true"`、`data-visible="true|false"`。
  - class：`sleep-hint`；样式在 `web/src/radio/radio.css`：`position: fixed; inset-block-start: 68px; inset-inline-start: 50%; transform: translateX(-50%)`、z-index 30、**`pointer-events: none`**、160ms opacity/transform 过渡。
  - 文案来自新增 i18n key `sleepEndingHint`（zh：`还有一分钟就要安静了 · 定时关闭后不会自动续播`；en：`One minute until the radio goes quiet · it will not resume on its own`）。
- 逻辑在 `RadioUiController.syncSleepHint()`（`web/src/radio/ui.ts`）：`0 < sleep_remaining_secs <= 60` 时显示，定时结束或被关闭（字段缺省 / 0）时消失；**不弹窗、不抢焦点、不遮挡歌词卡**（测试断言了与 `#lyric-card` 的包围盒不相交、焦点仍在 `body`）。
- 节点常驻无障碍树、空闲时文本为空，因此只有真正变化才播报；重复的 state sync 不会重复念同一句。
- 减动：`@media (prefers-reduced-motion: reduce)` 与 `html[data-reduced-motion="true"]` 下 `transition: none` 且取消位移，只在原位出现。
- **暂停/恢复不取消定时**：web 侧不因播放/暂停发出任何 sleep 事件；回归断言暂停→恢复后未出现 `cycle_sleep_timer`，且提示条保持可见（host 的 `RadioTogglePlay` 本来也不动 `radio_sleep_started`）。
- **本轮没有渲染「再听 15 分钟」按钮**（主会话裁决 B）：现有协议只有 `cycle_sleep_timer`，它按「当前总时长」在 `[0,15,30,45,60]` 取下一档，60 分钟档会**直接关闭定时**，与提示语义相反。按钮待 host 补 `ExtendSleepTimer { minutes }` 后接线。

### 2　调频盘首次聚焦提示

- 新增 `#fm-dial-hint`（`web/src/radio/index.html`，`#fm-ribbon` 内首个子元素，class `fm-dial-hint`），`#fm-dial` 增加 `aria-describedby="fm-dial-hint"`。
- 文案来自新增 i18n key `dialHint`（zh：`←/→ 调频 ±0.1 MHz · PageUp/PageDown 跳台 · Home/End 到频段两端`；en 对应）。
- 行为（`bindDialHint()` / `showDialHint()` / `hideDialHint()` / `dismissDialHint()`）：dial 获得焦点即在刻度带上方（ribbon 上沿外 8px）显示；失焦淡出；**首次真实操作**（方向键/PageUp/PageDown/Home/End、指针按下、滚轮）后本次会话内不再出现。绝对定位、不占布局、不接收指针事件。
- 减动下无动画（`transition-duration: 0s`，测试已断言）。

### 3　无障碍巡检与修复

- `#lyric-line` 增加 `aria-live="polite"` + `aria-atomic="true"`；文本写入改为 200ms 去抖（`syncLyricLine()`），且内容未变则不写 DOM。回归用 MutationObserver 断言「三次连续 sync 只产生 1 次 DOM 写入」。
- `#sr-live` 不再重复播报同一句：`announce()` 记录上一条文案，相同则跳过（同时去掉了原先「清空再写入 + 强制回流」的重复触发写法）。回归断言连续两次「应用同一配方」只产生 1 次 live region 变更。
- 音量：`#volume-slider` 增加并维护 `aria-valuetext`（`65%` / `72%` 形式），与可见读数一致。
- 纯享：进入纯享时对 `#top-bar` / `#right-toolbar` / `#fm-ribbon` 设置 `inert`（原来只靠 `opacity:0` 隐藏，仍可聚焦、仍进无障碍树）；退出时移除。
- 控制台分组补可访问名：`#scene-group` / `#backdrop-group` / `#glass-group` / `#density-group` / `#mood-group` / `#lamp-color-group` / `#lamp-mode-group` 用 `aria-labelledby` 指向既有可见标签（未新增文案；玻璃与密度两组共用「玻璃与粒子」）。
- **axe `aria-prohibited-attr`（serious）已修**：`<label for="volume-slider" class="vol-icon-label">` 上的 `data-i18n-aria="volumeLabel"` 已删除，`ui.ts` 不再给 `<label>` 写 `aria-label`；滑块自身的 `aria-label`（来自 `copy.volumeLabel`）保留。两个 spec 均新增断言 `document.querySelectorAll('label[aria-label]').length === 0`。
- 巡检后判定「已一致、未改动」的项：静帧（text/title/aria-pressed 同源）、收藏（label/title/pressed 随站点 `is_favorite` 更新，host 在收藏后会重发 `sync_stations`）、上下台（动作型按钮，无 pressed）、场景/底景/灯色/灯档（`aria-pressed` 与实际值同源）。
- 未改（不在本 lane 范围）：`#btn-play-pause` 同时改 `aria-label`（动作）又带 `aria-pressed`（状态）的混合语义；`backdrop_mode='custom'` 但没有 `custom_bg_url` 时按钮仍显示按下而舞台回退到台标原画（host 侧归一化问题）。

### 4　低配/软件光栅护栏

- 新增 `web/tools/perf-guard.mjs`（**未接入 CI**）：自带 `test-server.mjs`、以 `--use-angle=swiftshader` 启动 Chromium，在 1280×800 下依次测 `rain_glass`、`aurora_veil`、`star_river`（点云代表）的真实 rAF 帧间隔，每场景预热 1500ms、采样 4000ms，打印 p50/p95 与当前 `renderScale`。
- 退出码：全部在预算内 = 0；任一 p95 > 预算（默认 50ms，可用 `GLOW_PERF_BUDGET_MS` 覆盖）= 1；舞台没起来或不是软件 WebGL2 = 2。
- 端口默认 `GLOW_E2E_PORT ?? 4202`；另有 `GLOW_PERF_WINDOW_MS` / `GLOW_PERF_WARMUP_MS`。

## 验证命令与结果

```bash
cd E:/wt/radio/web && npm run build                      # tsc --noEmit + esbuild，通过
cd E:/wt/radio/web && GLOW_E2E_PORT=4202 npx playwright test --project=radio-fallback
#   2 passed（原有 1 条 + 新增「sleep ending hint, dial first-focus cheat-sheet and aria state stay consistent」）
cd E:/wt/radio/web && GLOW_E2E_PORT=4202 npx playwright test --project=radio-webgl
#   7 passed（原有 6 条 + 新增「sleep ending hint and dial first-focus cheat-sheet … on the WebGL2 stage」）
cd E:/wt/radio/web && GLOW_E2E_PORT=4202 node tools/perf-guard.mjs
#   三个场景均 OVER BUDGET（见下表），按设计以非零码失败
cd E:/wt/radio && cargo fmt --all -- --check              # 干净（本 lane 无 Rust 改动，未跑 clippy）
```

### perf-guard 实测（单次，软件 GL / SwiftShader，1280×800，窗口 4000ms）

| scene | frames | p50 | p95 | renderScale | 结论 |
|---|---|---|---|---|---|
| rain_glass | 40 | 16.7 ms | 299.9 ms | 1.00 | OVER BUDGET |
| aurora_veil | 58 | 16.7 ms | 183.3 ms | 1.00 | OVER BUDGET |
| star_river | 39 | 16.7 ms | 266.7 ms | 0.72 | OVER BUDGET |

结论：中位数稳在 60fps（16.7ms），但**尾部帧间隔远超 50ms 预算**，软件光栅下存在明显卡顿尖峰；`star_river` 已被渲染调节器降到 `renderScale 0.72`，另两个场景采样期内仍为 1.00。数据来自共享机器（其他 lane 同时在跑）且只测了一轮，只能作为「软件光栅不可作为流畅舞台」的佐证，不能当作回归基线。**护栏未接入 CI。**

## 与 DESIGN.md 的关系

- §6.1「静帧仍可听、调台和操作」「暂停后静止」：提示条与 cheat-sheet 都是纯状态呈现，不新增持续帧；减动下不位移、不淡入。
- §6.2「底部 FM 支持拖动、滚轮与键盘」：cheat-sheet 只描述既有键盘能力，未新增协议或行为。
- §6.3「一般转场 140–200ms，`cubic-bezier(0.22,1,0.36,1)`，只动位移、透明度与裁切」「减动时取消位移与缩放」：两处提示均使用 `--dur-ui: 160ms` + `--ease-out`，只动 `opacity` / `transform`，减动分支 `transition: none` 并去掉位移。
- §6.3「倒计时、睡眠渐弱只在可见值变化时刷新」：提示条文案静态，不做逐秒倒计时；只在 `sleep_remaining_secs` 跨越 60 秒边界时改变。
- §1.2 低密度与「同一时刻只允许一个阻塞层」：提示条是 `role="status"` 的非阻塞行，不弹窗、不抢焦点、不遮挡歌词卡；本轮未加按钮，避免常驻死控件。
- 契约 §8 第 20 项（完整电台、收藏、睡眠定时）：睡眠提示与收藏/静帧/音量的状态语义已对齐并有回归。

## 风险与未完成项

- **perf-guard 会失败**：按当前数据它必然以退出码 1 结束（本轮只提供工具与数据，不接 CI）。p95 的尖峰可能受共享机器负载影响，需在隔离环境复测后再决定预算值。
- 歌词文本去抖 200ms：视觉上歌词最多晚 200ms 出现（换取 live region 不被连续打断）。
- `#sr-live` 去重后，连续两次语义相同的操作（例如连点两次「应用同一配方」）第二次不再播报——这是刻意的，但属于行为变更。
- 纯享 `inert` 属于本次审计的附带修复（原本隐藏的 chrome 仍可聚焦），若与后续「纯享下仍要键盘操作」的设想冲突需回退。
- `backdrop_mode='custom'` 无 URL 时按钮状态与实际底景不一致（host 侧，未修）。
- `#btn-play-pause` 的 label/pressed 混合语义未改（不在本轮清单内）。
- 未跑 `cargo clippy`（本 lane 无 Rust 改动）。

## 需要主会话裁决的事项

1. **「再听 15 分钟」按钮接线**（host 已在主工作区补 `RadioUiAction::ExtendSleepTimer { minutes }`）：按钮应放进 `#sleep-hint` 内。接线须知：
   - 容器 `#sleep-hint`（class `sleep-hint`）当前 `pointer-events: none`，加按钮时需给按钮（或容器）显式 `pointer-events: auto`。
   - 容器文本由 `RadioUiController.syncSleepHint()` 整体写入（`textContent`），加子节点后需改成「文本 span + 按钮」结构，否则按钮会被覆盖；建议给文案加独立 span（如 `#sleep-hint-text`）并让 `syncSleepHint()` 只写该 span。
   - 提示条在 `0 < sleep_remaining_secs <= 60` 时 `data-visible="true"`，定时关闭/结束时 `false`；`aria-live="polite"` 已就位，按钮可获得焦点但不抢焦点。
   - 事件语义应为「在当前剩余时间上累加 N 分钟，绝不关闭定时」，不要复用 `cycle_sleep_timer` 的档位循环。
2. perf-guard 的预算（p95 ≤ 50ms）是否保留为默认值，以及是否要在隔离机器上建立基线。
3. 是否接受纯享 `inert` 与 `#sr-live` 去重这两处行为变更。

## 附：新增 / 修改的 i18n key（`web/src/shared/i18n.ts`，只新增、未改既有文案）

| key | zh-CN | en-US |
|---|---|---|
| `sleepEndingHint` | 还有一分钟就要安静了 · 定时关闭后不会自动续播 | One minute until the radio goes quiet · it will not resume on its own |
| `dialHint` | ←/→ 调频 ±0.1 MHz · PageUp/PageDown 跳台 · Home/End 到频段两端 | ←/→ tune ±0.1 MHz · PageUp/PageDown jump stations · Home/End band ends |

（`RadioCopy` 接口同步新增这两个字段，ZH/EN 两份文案各补一条。）

## 附：改动文件

- `web/src/radio/index.html`（`#sleep-hint`、`#fm-dial-hint` + `aria-describedby`、`#lyric-line` 的 `aria-live`、音量 `aria-valuetext`、7 个分组的 `aria-labelledby`、删除 `<label>` 上的 `data-i18n-aria`）
- `web/src/radio/ui.ts`（`syncSleepHint` / `syncLyricLine` / `syncVolumeValueText` / `syncPureGlowChrome` / `bindDialHint` 系列 / `announce` 去重）
- `web/src/radio/radio.css`（`.sleep-hint`、`.fm-dial-hint`、`#fm-ribbon { position: relative }`、减动与强制颜色分支）
- `web/src/shared/i18n.ts`（2 个新 key）
- `web/tests/radio-fallback.spec.ts`、`web/tests/radio.spec.ts`（各新增 1 条用例）
- `web/tools/perf-guard.mjs`（新增）
- `web/dist/radio.html`、`web/dist/radio.css`、`web/dist/radio.js`（`npm run build` 产物，仓库跟踪且由 `test-server.mjs` 提供服务）
