# 08　静止功耗与电台生命周期

**上游**　04 阅读稳定状态、06 真实控件、07 可见计时与主题。读 [D §6](../../DESIGN.md)、[T64–65](../UI_TRIAGE_CONTRACT.md)、[R45–48、126–130、170](../POST_DEV_AUDIT_REPORT.md)。使用无 `ui-test`、`smoke-test` 的普通生产路径，合成本地音视频与回环服务。记录构建特性、渲染后端、窗口可见性、时间基准和采样方式。

## P1-10

- **原证据**　R45。`themes_view.rs:685–695` 与 `actions.rs:2140–2147,2248–2258` 有小宠开关，`theme_meta.rs:339–352` 的 `pet_dock` 未挂载。`mod.rs:2135–2143,2477–2484,2593–2595`、`actions.rs:45–48,69–72`、`crates/desktop/src/prism.rs:243–259` 仍可触发火花和约 1.2 秒尾帧。
- **调整与验收**　旧 `show_companions` 开关值各载入一次。检查设置、点击区、占位、空移鼠标、完成呼吸与完读。无假开关、装饰追踪、火花或拖尾，旧偏好仍可读。保留滑块拖动、选文、边缘工具、调频、图谱和移动伴侣。对 `tests.rs:2589` 记录旧断言与 T64–65 冲突的具体理由，补正常交互和无装饰帧断言。将 `PetInteract`、`ToggleShowCompanions` 的处理逐名交 09。

## P1-11

- **原证据**　R46。`mod.rs:1292–1320,2351–2357,2377–2383` 约 900ms 预热、80ms 轮询和持续请求帧。`actions.rs:41–54,108–112,1623–1634` 计时和呼吸通知，`radio_view.rs:208–214,1034–1053` 后台电平可刷新主窗。`radio_view.rs:237–244`、`theme_meta.rs:215–222` 有测试路径差异。轮询频率与夹具顶层 RAF 均不足以证明原生帧率。
- **调整范围**　首进才建电台，按可见和就绪状态激活。后台保留音频，舞台 `SetActive(false)` 并停放或卸载。可见值变化、业务到期与结果事件分开记录，避免无条件循环唤醒。
- **反例与验收**　冷启超过 900ms 未进台无实例。书房、阅读、专注、手账、锁态分别验，补混音收起、静音计时、撤销到期、呼吸结束、减动、静帧、暂停、遮挡、最小化、切后台和退台续听。三页各进退一次，核返回 CFI、焦点、筛选、草稿与锁，听音连续，恢复前台仍可调台。
- **计量**　转场结束且无输入和可见值变化后，每个静止场景连续采样 10 秒。分别记录 `motion_frame_requests` 增量、实际应用重绘、定时唤醒次数与来源、电台实例创建/激活/停放、子视图 RAF 与视频呈帧。静止取帧增量、实际重绘及连续子视图帧均为 0，后台无舞台绘制。单列必要业务唤醒，排查空轮询。可见倒计时仅值变时刷新，真实播放和呼吸按需更新，结束即停。

## P1-13

- **原证据**　R48、128–129。`web/tests/radio.spec.ts:169,309–335` 首轮关闭 context 超 300000ms，次轮等待 8000ms 后期望 `custom_video` 实得 `none`，黑背景，单独复测通过。不能据单次结果推断全部视频状态。
- **调整与验收**　用已知可解码的本地 H.264 MP4，独立新上下文至少三次走自定义图片 → 视频 → 其他背景 → 视频 → 退出。逐轮跟踪资源状态、Range 与字节、媒体就绪、解码错误、首帧实际呈现、引擎状态、退出停帧和上下文关闭。补无效文件、请求失败、快速切换、减动与重进，验回退、重试、过期回调。有效样本每轮可见真实视频帧，失败有可用降级，完整 Web 套件再验。不得延长等待掩盖失败。

**交接**　分别交普通生产窗口的原始时间线和统计、后台听音与返回记录、视频逐轮日志及首帧图、旧测试修订依据。注明模拟音频、原生降级与真实 Web 舞台的差别，供 09 复核。

---

## 2026-12-14 · 阶段 08 实施与验证记录（attempt-1）

### 现场、隔离边界与文件核对

- **HEAD / 分支**：`790e1b498d54db87fe6ac2bbc4df1c039f738a1a`（`main`，未提交、未暂存，保留阶段 01–07 全部改动）。
- **只读保护核对**：`docs/POST_DEV_AUDIT_REPORT.md`（SHA-256 `FDBC15ADCD27897056CC5C6F7E254C9723A91EFB0E0E6175077C4F99DF61E496`）与 `web/src/bridge.generated.ts`（SHA-256 `A6ADA1ED2DD524F21DBE292FF7609ED14F08D76D7FB03C60EFC74611C9DA0931`）零改动；历史目录 `target/cold-eye-1213/`、`target/smoke-check/artifacts/` 未触碰。因本阶段明确修复电台前端（P1-11/P1-13），经 `npm run build` 重建 `web/dist/radio.js`（SHA-256 `FF8A00DE74E6BBDE8C96718FEC0BF9550F6680513D67D5EF81ED36B85B68DBB0`）。
- **隔离运行条件**：`CARGO_TARGET_DIR=e:\reading_light\target\remediation-build-08`、`CARGO_PROFILE_DEV_DEBUG=0`、`GLOW_ENV_FILE=""`、`GLOW_NO_DIALOG=1`，全部生产探针使用独立 `GLOW_DATA_DIR` 与合成 `state.json`，Playwright 使用独立回环端口 `4188–4203`，零接触 `.env.local` 或真实用户书库/密钥。
- **独立取证根目录**：`target/remediation-evidence/20261214-004844/stage-08/attempt-1/`。

### 本阶段改动文件

- **P1-10**：`crates/desktop/src/app/themes_view.rs`、`crates/desktop/src/app/theme_meta.rs`、`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/actions.rs`、`crates/desktop/src/prism.rs`、`crates/desktop/src/app/smoke.rs`、`crates/desktop/src/app/tests.rs`
- **P1-11**：`crates/desktop/src/radio.rs`、`crates/desktop/src/tts.rs`、`crates/desktop/src/platform.rs`、`crates/desktop/src/app/mod.rs`、`crates/desktop/src/app/actions.rs`、`crates/desktop/src/app/features.rs`、`crates/desktop/src/app/radio_view.rs`、`crates/desktop/src/app/theme_meta.rs`、`crates/desktop/src/app/tests.rs`、`web/src/radio/engine.ts`、`web/src/radio/fallback2d.ts`、`web/src/radio/main.ts`、`web/src/radio/ui.ts`、`web/dist/radio.js`
- **P1-13**：`web/src/radio/engine.ts`、`web/src/radio/fallback2d.ts`、`web/src/radio/main.ts`、`web/dist/radio.js`、`web/test-server.mjs`、`web/tests/radio.spec.ts`

### P1-10 复现、冲突裁决与验证

- **基线反例**：`before/repro-p1-10-old-pet-test.log`、`before/repro-p1-10-prism-pet-test.log` 证实原设置页存在假开关 `toggle-companions`（`themes_view.rs:820–830`），开启后在手账空移鼠标可触发 `motion_frame_requests > 0`；`Action::PetInteract` 仍可触发“棱镜喵”提示与 `pet_sparks` 尾帧；呼吸与静读完成仍调用 `trigger_pet_celebration`。
- **修复措施**：
  1. 移除设置页 `toggle-companions` 假开关及未挂载死代码 `pet_dock`；正式退役 `Action::PetInteract`、`Action::ToggleShowCompanions`（**逐名交 09 动作核对**：两项均因 T64–65 / D186 装饰宠物永久退役而从内部 `Action` 枚举移除，不涉及核心存储、桥接 v1 或 34 项能力；`crates/core/src/model.rs::show_companions` 完整保留并可读）。
  2. 切断 `on_mouse_move` 空移指针追踪、`cursor_fx_overlay_canvas` 火花叠加层及呼吸/静读完成庆祝链；`prism.rs::MotionEngine::step()` 仅在 `!reduced_motion && continuous_flow` 时返回 `true`，杜绝 1.2s 指针尾帧与火花残帧。
  3. 完整保留真实交互：`active_slider_drag`、`radio_dial_dragging`、`radio_vol_dragging`、文本选区、边缘工具、书籍伴读（`ToggleCompanion` → `companion-tab-graph`）与移动伴侣（`glow-mobile-ffi` 4/4）。
- **旧测试冲突裁决与失败轨迹**：
  - 冲突用例：`companions_toggle_and_pointer_tracking_match_visible_pet_scope`（旧断言期望 `ToggleShowCompanions` 切换后 `has_visible_companion() == true` 且手账空移鼠标 `motion_frame_requests > 0`）与 `prism_theme_mouse_move_click_and_pet_interactions_do_not_panic`（旧断言期望 `Action::PetInteract` 弹出含 `棱镜喵` 的通知）。
  - 冲突依据：T64–65、D186、D §6.3 明定移除像素宠物、点击区、假开关、光标追踪与火花。
  - 失败轨迹留存：`before/p1-10-conflict-trail.log`（exit 101，明确记录两处旧断言分别在 `tests.rs:2750` 与 `tests.rs:529` 失败）。
  - 修订后保护行为与正反例：更新两项旧用例并新增 `stage08_p1_10_legacy_companions_zero_sparks_and_real_controls_intact`，分别载入旧偏好 `show_companions = false` 与 `true`，断言重载可读、设置无 `toggle-companions`、无 `mood-pet`/`reader-pet`、全页空移与呼吸/计时完成 `motion_frame_requests == 0`，同时验证 `companion-tab-graph`、排版滑块步进与电台调频保持正常。

### P1-11 架构整改与普通生产窗口实测计量

- **核心整改**：
  1. **移除 900ms 电台预热与 80ms 永久轮询**：删除 `mod.rs` 冷启 900ms `ensure_radio_webview` 预热和永久 80ms `tick()` 循环；以零依赖异步 `EventWakeup` + `NotifyingSender<T>` 接管全部 15 个后台通道、正文/电台 WebView IPC、以及 `RadioPlayer`/`TtsPlayer` 状态变更通知（`smoke-test` 驱动仅在显式 `--smoke-test` 启用）。
  2. **截止时间调度器 `next_deadline_wakeup` / `schedule_next_deadline_wakeup`**：仅在存在真实定时业务（提示自动消隐、800ms 防抖保存、调频防抖、20s 加载恢复、音频淡出清理、呼吸、静读计时、电台伴眠、手账 5 秒撤销）时按精确到期/可见值边界调度单次延迟，静止时返回 `None`（零定时唤醒）。
  3. **消除非可见/后台刷新与过宽重绘**：将 `focus_vial_visible` 移出 60fps `continuous_flow`（改按可见秒边界唤醒）；静读计时面板关闭时零逐秒通知（仅在到期或最后 60s 静默衰减音量）；呼吸在减动模式按秒边界、离页仅 60s 到期单次唤醒；`tick_radio` 仅在电台原生降级可见时响应电平波动，后台听音永不驱动书房/书页/手账重绘；`ensure_radio_telemetry_loop` 在离台/暂停/静帧/减动/最小化/失活时自动 `break` 退出（零 33ms 空转）。
  4. **窗口可见性、停放与返回栈**：接入 GPUI `observe_window_visibility` 与 `observe_window_activation`；`park_radio_webview` 改为 `v.hide()` + 零尺寸停放；进入 `Page::Radio` 时记录 `RadioReturnPoint`（含来源页、书与 CFI、专注态、筛选、滚动、焦点，重复进台不覆盖），普通电台单次 `Esc` 原路返回并在回手账时复查 `journal_locked`、保留草稿与后台听音；Web 电台端默认 `active = false` 启动，监听 `visibilitychange` 并在 `!active`/`frozen`/`reduced_motion`/暂停静止时停 RAF、`perfTimer` 与 `clockTimer`。
- **普通生产二进制（无 `ui-test`、无 `smoke-test`）实测结果**：
  - 构建：`cargo build -p glow-reading --locked`（`features: "default"`, `backend: "gpui-windows-d3d11"`, `clock_base: "std::time::Instant"`, DPI 125% `1280×820` 物理 / `1024×656` 逻辑，实测日志 `prod-probes/*.jsonl` 与 `summary*.json`）。
  - **10 秒连续静止计量表**：

| 场景（普通生产二进制 `features=default`） | 采样窗口 (ms) | `motion_frame_requests` 增量 | 实际应用重绘 (`render`) | 定时唤醒次数与来源 | 电台实例状态 | 证据文件 |
|---|---:|---:|---:|---|---|---|
| 冷启书房（`show_companions=true`, 减动关） | `462..10462` (10s) | 0 | 0 | 0 (`[]`) | `created=false`（>12s 无实例） | `prod-probes/prod-shelf-cold-10s.jsonl` |
| 冷启书房（减动开） | `471..10471` (10s) | 0 | 0 | 0 (`[]`) | `created=false` | `prod-probes/prod-shelf-reduced-10s.jsonl` |
| 真实切入手账（`Shelf → Journal`） | `2689..12689` (10s) | 0 | 0 | 0 (`[]`) | `created=false` | `prod-probes/prod-reader-nav-10s.jsonl` |
| 锁态冷启静止 | `461..10461` (10s) | 0 | 0 | 0 (`[]`) | `created=false` | `prod-probes/prod-journal-locked-10s.jsonl` |
| 真实打开书页（`Shelf → Reader` 含 WebView2） | `4792..14792` (10s) | 0 | 0 | 0 (`[]`) | `created=false` | `prod-probes/prod-reader-real-10s.jsonl` |
| 首进电台 → 最小化静止 | `10621..20621` (10s) | 0 | 0 | 0 (`[]`) | `ts=4792 create → 5278 park_hide → 8069 ready → 8071 set_active_true → 8079 show → 10369 visible=false → 10371 park_hide + set_active_false` | `prod-probes/prod-radio-real-v2.jsonl` |
| 恢复电台 → 单次 `Esc` 返回书房静止 | `24643..34643` (10s) | 0 | 0 | 0 (`[]`) | `ts=22426 visible=true → 22428 show + 22429 set_active_true → 24245 Esc → park_hide + set_active_false`，返回 `Shelf` | `prod-probes/prod-radio-real-v2.jsonl` |

  - **补充单测/状态机验证**（`stage08_p1_11_event_driven_deadlines_window_visibility_and_radio_return_stack`）：覆盖静读计时关闭面板（`sleep_with_timer=false` 仅调度 `focus_timer_complete`，`true` 仅调度 `focus_timer_fade_start`）、打开计时面板按秒唤醒且 `motion_frame_requests == 0`、减动呼吸按秒/离页仅 60s 到期、三页（书房筛选 / 书页 CFI+专注态 / 手账筛选+草稿+上锁复查）进退电台与重复进台不覆写返回点、后台连续听音及窗口最小化/失活停遥测。

### P1-13 根因定位、修复与 3× 独立视频验证

- **基线反例与根因**：
  1. `before/repro-p1-13-radio-before.log`：原 4 项 `radio-webgl` 用例在 SwiftShader 上耗时长达 **12.8 分钟**（单用例 2.0–5.1 分钟）。根因叠加四处：① `WebGL2RadioRenderer` 启动即设 `active = true`，在宿主发送 `set_active(true)` 前即满帧空转并阻塞 `context.close()`；② `stepPerformanceGovernor` 存在死条件（`governorSamples >= 20` 包裹 `urgent ? 3 : 8`），软件 GL 前 20 帧全分辨率阻塞媒体解码管线导致 `custom_video` 超时 8000ms；③ `loadeddata` 回调调用 `syncVideoPlayback()` 后又重复调用 `scheduleRvfc()`，覆盖 `videoRvfcId` 造成 `requestVideoFrameCallback` 句柄泄漏；④ `setBackdropImage` 缺少与 `setBackdropVideo` 统一的代次锁，快速切换中止图片 `fetch/blob` 时过期 `catch` 可把已就绪的 `custom_video` 覆写为 `none`；且 WebGL2 未启用 `preserveDrawingBuffer: true`，静态停帧读取画布时缓冲区被清空。
- **修复措施**：
  1. `engine.ts` 与 `fallback2d.ts` 默认 `active = false` 启动；修复软件 GL 降档门槛（3 帧即降档）；开启 WebGL2 `preserveDrawingBuffer: true` 保障停帧/静帧/减动/暂停不黑屏。
  2. 引入统一单调 `backdropToken` + `AbortController` 监听器清理，杜绝图片/视频快速切换过期回调互相覆写；消除重复 `requestVideoFrameCallback` 泄漏；监听 `loadedmetadata`/`loadeddata`/`canplay`/`canplaythrough`/`playing` 并在加载期于软件 GL 暂停重型 RAF 避免解码饥饿；仅在 `uploadVideoToTexture` 成功后才置 `videoReady=true` 与 `backdropKind='custom_video'`，并暴露只读诊断字段（`rafCount`、`videoState`、`videoCommittedReadyState`、`videoFramesPresented`、`videoErrorCode`、`videoLoadMs`、`videoEvents`）。
- **失败轮次与复验记录**：
  - 失败轨迹 1：`after/test-web-full.log`（41/43，暴露 `preserveDrawingBuffer` 缺省清屏与快速切换 `setBackdropImage` 过期 `catch` 覆写 `backdropKind='none'`）。
  - 失败轨迹 2：`video-runs/final-run-1/run.log`（1s 循环视频回卷瞬间瞬时 `readyState` 短暂回落至 1，随后补记 `videoCommittedReadyState` 区分提交就绪态与瞬时回卷态，保留实时 `videoReadyState`）。
  - **最终 3× 独立新鲜上下文视频验证**（自定义图片 → H.264 MP4 `mock.mp4` → `fluid` → `mock-alt.mp4` → `bad.mp4` / `fail-500.mp4` 失败降级与重试 → 快速切换 → 减动首帧停 RAF → 暂停停 RAF → `set_active(false)` 停帧与重进恢复）：
    - `video-runs/final-v2-run-1/`（端口 4201，**31.9s PASS**，`video-first-frame.png` + `video-trace.json`：`206 Partial Content`, `bytes 0-1431/1432`, `videoCommittedReadyState=4`, `16×16`, `videoErrorCode=0`, `fail-500.mp4 -> 500`）
    - `video-runs/final-v2-run-2/`（端口 4202，**35.8s PASS**，`video-first-frame.png` + `video-trace.json`）
    - `video-runs/final-v2-run-3/`（端口 4203，**40.6s PASS**，`video-first-frame.png` + `video-trace.json`）
  - **完整 Web 套件**：`after/test-web-full-v2.log` — **43/43 PASSED**（`reader` 37 + `radio-webgl` 5 + `radio-fallback` 1，总耗时 4.6m，较基线仅 4 项电台 12.8m 大幅提速且零超时）。

### 命令与退出码汇总

| 命令 | 结果 / 退出码 | 证据路径 |
|---|---|---|
| `npm run build`（`tsc --noEmit && node build.mjs`） | 0 错 / `0` | `after/web-build-final.log` |
| `npx playwright test`（43 项全量 Web） | 43/43 通过 / `0` | `after/test-web-full-v2.log` |
| 3× 独立 `P1-13` 视频切换复测 | 3/3 通过 / `0` | `video-runs/final-v2-run-{1,2,3}/{run.log,video-trace.json,video-first-frame.png}` |
| `cargo test -p glow-core --all-features --locked` | 97/97 通过（含 `bridge` 8/8）/ `0` | `after/test-core.log` |
| `cargo test -p glow-mobile-ffi --locked` | 4/4 通过 / `0` | `after/test-mobile-ffi.log` |
| `cargo test -p glow-reading --features ui-test --locked` | 105/105 通过（含 `stage08_p1_10_*`、`stage08_p1_11_*`）/ `0` | `after/test-desktop-ui-final.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 警告 / `0` | `after/clippy-final.log` |
| `cargo build -p glow-reading --locked`（普通生产构建） | 0 警告 / `0` | `after/build-prod-final.log` |
| `cargo test -p glow-e2e --locked` | 20/20 通过 / `0` | `after/test-e2e.log` |
| 普通生产窗口 10s 静止与电台生命周期探针 | 全部 0 静止帧/重绘/唤醒 / `0` | `prod-probes/{summary,summary-nav,summary-real-reader-radio,summary-radio-real-v2}.json` 及原始 `.jsonl` |

### 模拟项、差异说明与未测范围（供 09 复核）

- **真实 Web 舞台 vs 原生降级 vs 模拟音频**：① 普通生产探针实测的是 Windows D3D11 + 真实 WebView2 正文/电台子视图；② 单元测试 `stage08_p1_11_*` 中电台音频在 `cfg!(test)` 下采用确定性虚拟音频状态（避免 CI 无声卡阻塞），真实 rodio 声景与 `RadioPlayer` 线程通知器由 `soundscape::tests::*`、`radio::tests::*` 独立覆盖；③ Playwright `radio-webgl` 使用 Chromium SwiftShader 软件 GL 与本地回环合成 H.264 Baseline MP4（16×16, 1432B, 206 Range）及 500/损坏文件夹具，`radio-fallback` 验证禁用 WebGL2 后的 Canvas2D 降级；④ 外部在线电台流、硬件 GPU 全屏高码率 1080p MP4 与全仓 `cargo fmt --all` / Windows 门禁留待阶段 09 统一回归。
