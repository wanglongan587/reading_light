# 电台面地图（web/src/radio/* + crates/desktop/src/radio.rs + app/radio_view.rs）

> 只读侦察，未改任何文件。锚点为 `file:line`（行号取自当前工作树）。

## 1　DOM 结构与显隐逻辑

| 分区 | 锚点 | 说明 / 显隐 |
|---|---|---|
| 舞台画布 | `web/src/radio/index.html:16` `#radio-canvas`（`aria-hidden`，`position:fixed; z-index:0`，`radio.css:126-137`） | WebGL2 或 Canvas2D；`touch-action:none` |
| 外壳 | `index.html:18` `#stage-shell`（grid 3 行：top / stage+toolbar / ribbon，`radio.css:139-163`） | **禁止 opacity<1**（backdrop root 会杀掉后代 backdrop-filter，注释在 `radio.css:155-161`） |
| 顶栏 | `index.html:19-52` `#top-bar`：左组 `btn-back-shelf` / `btn-back-reader` / `btn-toggle-sidebar`；右组 `btn-sleep-timer` + `#top-clock` + `btn-freeze` + `btn-pure-glow` | 互斥：`btnBackReader.hidden = !can_back_to_reader`、`btnBackShelf.hidden = can_back_to_reader`（`ui.ts:521-523`）；空闲 4s 后 `html[data-top-idle=true]` 只把 `.top-btn > *` 与 `.top-clock` 降到 0.80（`radio.css:170-190`，**已修**为不触碰 `#top-bar` 自身） |
| 标题卡（词卡） | `index.html:54-72` `#lyric-stage > #lyric-card`：`#station-meta`（频率 / 台名 / `btn-favorite` / `#status-badge`）、`#lyric-line`（`aria-live=polite atomic`）、`#lyric-sub`（`#now-playing-title` / `#source-hint` / `#stream-meta[hidden]`） | 遮罩 α = `--card-glass-floor + --card-glass-alpha × 0.16`（`radio.css:1548-1570`；Canvas2D floor 0.58 `radio.css:1588-1600`），floor 由 `ui.ts:89 requiredCardMaskAlpha()` 按实测底景亮度求解 |
| 纯享胶囊 | `index.html:74-80` `#pure-glow-pill[hidden]` + `btn-exit-pure-glow` + 提示「按 P 或双击画面退出」 | `html[data-pure-glow=true]` 把 top-bar / lyric-stage / right-toolbar / fm-ribbon 设 `opacity:0 + pointer-events:none + scale(.985)`（`radio.css:378-386`），并加 `inert`（`ui.ts:871-876 syncPureGlowChrome()`） |
| 控制轨（右栏） | `index.html:82-122` `#right-toolbar[role=toolbar][focusgroup]`：播放组（play/pause、prev、next、next-segment、save-journal）+ 分隔 + 光影组（fx-console、station-list、explore-drawer、palette `data-shortcut="Ctrl+K"`） | 图标按钮，可访问名与 title 由 ui.ts 写入；`focusgroup` 不可用时由 `ui.ts:1290-1410 bindToolbarFocusgroupFallback()` 兜底 roving tabindex |
| 调频盘 | `index.html:124-139` `#fm-ribbon`：`#fm-dial-hint`（首次聚焦 cheat-sheet）、`#fm-dial[role=slider][tabindex=0]`（`#fm-ticks` / `#fm-station-dots` / `#fm-needle`）、`#fm-readout`（`aria-live=off`）、`#volume-wrap`（`#volume-slider` + `#volume-readout`） | 提示条 focus 显示 / blur 淡出 / 首次真实操作后本次会话不再出现（`ui.ts:1601-1650`） |
| 调音台弹层 | `index.html:142-417` `#fx-popover[popover=auto][role=dialog]`：`#scene-group`（27 个 `data-scene` 卡片：治愈组 12 + 粒子与光组 14 + `auto`）、6 个 `input[data-param]` 滑块（`index.html:267-311`）、底景 segmented + 上传/清除、玻璃 / 密度 segmented、mood、灯色 swatch、灯档、3 个视觉配方槽 | `popover` toggle 事件同步 `aria-expanded` 并播报（`ui.ts:1445-1460`）；Esc 关闭（`ui.ts:1716-1730`） |
| 电台列表弹层 | `index.html:419-430` `#station-popover` + `#station-list[role=listbox]`（`ui.ts:1482-1530 renderStationList()` 动态生成 `role=option`） | 空列表渲染 `stationsEmpty` |
| 浮层 | `index.html:432-441`：`#entry-ritual-hint[role=status]`（首次进入 5s 自动消，`ui.ts:1265-1345`）、`#sleep-hint[role=status][aria-live=polite]`（剩余 ≤60s 显示，`ui.ts:842-858`）、`#sleep-hint-extend[hidden]`、`#toast-region[aria-live=polite]`、`#sr-live.sr-only[role=status]` | 全部 `position:fixed` 浮层，不占布局 |

## 2　场景库（26 + `auto`）

类型联合与分组：`fallback2d.ts:10-37`（`RadioSceneKind`）、`:39-52`（`POINT_CLOUD_SCENES` 11 个）、`:54-66`（`HEALING_SCENE_KINDS` 11 个）、`:144-155`（`SCENE_POOL`，必须与 `crates/desktop/src/radio.rs:367-393 station_default_scene()` 同序）、`:227-279 resolveRadioScene()`（白名单 + auto 映射 + FNV 池）。

| 场景 | 技法 | 额外 uniform / 资源 | 成本档 | 减动静帧 |
|---|---|---|---|---|
| `rain_glass` 雨夜玻璃窗 | 半分辨率 RG8 ping-pong 擦拭遮罩 + 玻璃合成（`shaders/rainGlass.ts`，`engine.ts:2249-2275`） | `uBackdropTex` `uMaskTex` + 2 FBO | A | 成立（dt=0 → mask 保持） |
| `aurora_veil` / `firefly_glade` / `mist_shafts` / `ink_wash_hills` / `tide_lull` / `jellyfish_drift` / `sakura_drift` | 单 pass 片元（`shaders/healing.ts`，共享 `healingShader()`：`hzCard` 24px 羽化、`hzBackdrop` 媒体让位、`lowSpecStage()` 廉价分支、`hzFinish` 收尾） | `uBackdropTex` | S | 成立（不积分 dt、不用音频缩放相位） |
| `snowfall_hush` 落雪无声 | 同上 + 复用雨窗遮罩 | `uBackdropTex` `uMaskTex`（`scenes.ts:31` `usesMask:true`） | A- | 成立 |
| `leaf_shadows` / `tea_steam` / `candle_screen` | 单 pass（`shaders/indoorLight.ts`，思路参考 R07 §6，自写） | `uBackdropTex` | S | 成立 |
| `dust_particles` / `cover_mosaic` / `star_river` / `eclipse_halo` / `neon_drizzle` / `prism_flock` / `abyssal_bloom` / `sonic_topography` / `vinyl_orbit` / `tunnel_drum` / `planet` | 同一实例化四边形点云（36,864 点，加色混合，**不用 gl.POINTS**）在 11 个 preset 间变形（`shaders/pointCloud.ts:1-50`，`engine.ts:2340-2400`） | `uParticleSeedTex` `uBackdropTex` `uSeedTexWidth` `uStride` `uPreset` `uPrevPreset` `uMorph` + point FBO | B（软件光栅 stride=6，`renderScale<0.75` stride=2，`engine.ts:2358`） | 成立；减动下 `pointMorph=0`，不做 0.9s 变形（`engine.ts:2191-2196`） |
| `pure_glass` 虚空 | 只跑 backdrop + 点云合成（preset=-1，无粒子） | 同上合成 pass | A- | 成立 |
| `hearth_ember` 壁炉余烬 | 半分辨率 3,200 实例化余烬 + 热浪扭曲合成（`shaders/hearthEmber.ts`，`engine.ts:2277-2330`） | `uParticleSeedTex` `uSeedTexWidth` / 合成 `uBackdropTex` `uParticleTex` + particle FBO | B+ | 成立 |
| `moonlit_caustics` 月光焦散 | 单 pass 双倍频焦散 + 8 槽涟漪干涉 + 长虹玻璃 + 4-7-8 潮汐环（`shaders/moonlitCaustics.ts`，`engine.ts:2332-2360`） | `uBackdropTex` `uRipples[8]` `uBreathe478` | A | 成立（涟漪按 `animTime` 计龄，冻结即静止） |

- 全部场景共享一个 std140 UBO（80 float，`shaders/common.ts:14-48`）：viewport / timing / paramsA / paramsB / audioA / audioB / breathDim / lamp / stageBg / textRect / pointer / fluidA(`uSoftGl`) / fluidB / 24 段频谱。
- Canvas2D 回退为每个场景提供替身：`fallback2d.ts:1043-1303 drawPointCloud()`、`:1305-1372 drawRain()`、`:1373-1638 drawHealingScene()`、`:1640-1823 drawFrame()`（hearth / moonlit 为专门分支）。
- SwiftShader 实测 fps（`docs/lanes/radio-scenes.md`）：dust 1.0 / rain 2.7 / mist 5.7 / leaf 5.0 / tea 4.7 / candle 7.7（仅相对比较，真机未测）。

## 3　渲染循环、预算与降级链

- **创建与降级**：`engine.ts:2408-2457 createRadioRenderer()`：WebGL2 上下文（`alpha:true, antialias:false, preserveDrawingBuffer:true, powerPreference:'default'`）→ 创建失败 → 克隆画布换 Canvas2D；`new WebGL2RadioRenderer` 抛错 → 同样落 Canvas2D；**运行中 60s 内 3 次 context lost → 永久切 Canvas2D**（`engine.ts:1236-1250`、`switchToPermanentFallback2d()` `engine.ts:1265-1300`）；Canvas2D 也不可用时宿主侧落到原生 GPUI 电台页（`crates/desktop/src/app/radio_view.rs:2453-2520`：`webview_failed` 才显示旧原生页，否则显示「预热中」引导）。
- **启动/停止条件**：`engine.ts:1829-1843 syncLoopState()` —— `!state || !fbosInitialized || parked || document.hidden || (softwareGl && videoLoading)` 时 cancel RAF；否则补一帧。`setActive(false)`（`engine.ts:644-660`）停放并 `warmUp()` 预链接程序；`setFrozen()` / 减动 / 隐藏同样停循环。
- **单帧流程** `engine.ts:1845-1918 onRaf()`：① 首帧让位（`firstPaintPending`，先让文字与控件绘制）② GPU 背压（`gpuBusy()` fence 未触发则跳过本帧）③ 暂停节流（`isAmbientIdle()` 时 ≥50ms 才画，≈20fps）④ 减动/冻结/非激活 → `renderFrame(0)` 画一帧后**不再续 RAF**（真正 0 FPS）⑤ 否则积分 `dt×timeScale` → `renderFrame(dt)` → `markGpuFrame()` → `stepPerformanceGovernor()` → 续 RAF。
- **时间尺度**：`engine.ts:547-555 getTimeScale()`：减动/冻结/停放/隐藏 = 0；mood `calm 0.55 / balanced 1.0 / expressive 1.35`；音频暂停时再 ×`AMBIENT_IDLE_TIME_SCALE = 0.45`（`fallback2d.ts:161`，DESIGN §6.3 明示的「唯一例外」）。
- **帧预算与调速器**：`engine.ts:176-177`（`RENDER_SCALE_STEPS = [1.0, .85, .72, .58, .50]`，20 帧 EWMA）、`engine.ts:1921-1968 stepPerformanceGovernor()`：输入是 **GPU fence 延迟** `gpuFrameMsEwma`（不是 JS 提交时间）；降档阈值 `gpuMs > max(24, rafInterval×1.5)`（紧急档 `>80ms` 或软件光栅 3 帧降 2 档），升档 `< rafInterval×1.25` 连续 90 帧 +0.1。DPR 上限 2（`engine.ts:1100`、`1628`）。**未做**：0.38 档、0.50 档仍 >33ms → 降 Canvas2D 的兜底（`docs/lanes/radio-bugs.md`）。
- **软件光栅识别**：`engine.ts:51-57 SOFTWARE_RENDERER_RE`（swiftshader/llvmpipe/warp/basic render…）+ `detectSoftwareGl()`；软件光栅下点云减薄、关闭色散、玻璃强制 soft（`ui.ts:344-360 initGlass()`），且 `softwareGl && videoLoading` 时整体停循环防饿死。
- **暂停 / 后台 / 隐藏**：暂停 = 慢呼吸（见上），视频底景同时 `pause()`（`fallback2d.ts:761-771`、`engine.ts syncVideoPlayback()`）；`document.hidden` → 停 RAF、停遥测、停时钟（`main.ts:167-186`、`ui.ts:397-430`）；停放（`set_active:false`）= 隐藏零尺寸 WebView（`radio_view.rs:254-266 park_radio_webview()`）。
- **音频-视觉联动**：宿主 33ms 推 `window.glowRadioTelemetry([35 float])`（`radio_view.rs:420-546`，仅在 ready+可见+非减动+非冻结+（播放中｜4-7-8 呼吸｜scatter 窗口）时运行）；web 侧 `main.ts:296-311` 装填并带 **120ms 看门狗**（超时回落 `ZERO_TELEMETRY`）；`engine.ts:600-642 setTelemetry()` 平滑 + `piano/onset` 上升沿触发 `moonlit_caustics` 涟漪；`applyTelemetryWatchdog()`（`engine.ts:1970-2016`）145ms 归零；WCAG 2.3.1 亮度调制 ≤0.7Hz、±12%（`engine.ts:2007-2014`）。索引表见 `web/src/bridge.generated.ts:56-57`（0-7 特征、8-31 频段、32 breath、33 dim、34 playing_bit）。
- **指针联动**：`main.ts:225-278` 把 `pointerdown/move/up/cancel`（仅当 target 是 shell 或 canvas）换算成左下原点 UV + 速度 → `engine.setPointer()` → UBO `uPointer`；换台触发 `triggerScatter()`（`engine.ts:566-590`、`ui.ts:588-595`）。

## 4　桥接消息清单（`crates/core/src/bridge.rs:447-472` → `web/src/bridge.generated.ts:38-54`）

宿主 → web（`window.glowRadioReceive(envelope)`，`main.ts:280-294`；信封 `{version, session, request_id}`，session 不匹配或 request_id 倒退即丢弃）：
- `sync_stations { stations: RadioStationSummary[] }`
- `sync_state { state_rev, state: RadioBridgeState }`（`RadioBridgeState` 字段见 `bridge.generated.ts:44`：locale / reduced_motion / font_url / font_family / playing / paused / tuning / connecting / fallback_offline / host_speaking / station_id / station_name / frequency_mhz / now_playing_title / current_line / source_hint / stream_meta / lamp_color / lamp_mode / volume / pure_glow / sidebar_hidden / can_back_to_reader / sleep_remaining_secs / dim_factor / visual / visual_slots / custom_bg_url / custom_bg_is_video）
- `set_active { active }`
- `toast { message, is_error }`
- 旁路（非信封）：`window.glowRadioTelemetry(number[35])`、`window.__GLOW_RADIO_SESSION__`、`window.__glowRadioDebug()`。

web → 宿主（`window.ipc.postMessage(JSON)`，无宿主时落 `window.__glowRadioEvents` 最多 200 条，`main.ts:80-105`）：
- `action { action: RadioUiAction }`：`ready` / `toggle_play` / `prev_station` / `next_station` / `next_segment` / `cycle_sleep_timer` / `{extend_sleep_timer:{minutes}}` / `toggle_pure_glow` / `toggle_sidebar` / `save_line_to_journal` / `open_explore_drawer` / `back_to_shelf` / `back_to_reader` / `open_palette` / `escape` / `pick_custom_backdrop` / `clear_custom_backdrop`
- `tune_station { station_id }`、`tune_mhz { mhz }`、`toggle_favorite { station_id }`、`set_volume { volume }`、`set_lamp { color?, mode? }`、`update_visual { params: RadioVisualParams }`（滑块 60ms 节流，`ui.ts:1347-1385`）、`save_visual_slot { index, name }`、`apply_visual_slot { index }`、`backdrop_error { reason }`
- 发送侧：`crates/desktop/src/app/radio_view.rs:548-566 send_radio()`；状态去重 `sync_radio_state_if_changed()`（`:714-728`）。

## 5　交互与可访问性契约

- **键盘**（`ui.ts:1704-1790 bindGlobalShortcuts()`）：`Esc` 依次关入场提示 → 关弹层 → 退纯享 → 发 `escape`；`Ctrl/⌘+K` 开命令面板（在输入框内也生效）；`P` 切纯享；`[` `]` 循环场景（`cycleScene()`）；`G` 切玻璃色散（软件光栅强制 soft 时无效）；空格 = 播放/暂停（焦点不在按钮 / 调频盘上时）。调频盘：`←/→/↑/↓` ±0.1 MHz、`PageUp/PageDown` 跳台、`Home/End` 频段两端，keyup 才提交 `tune_mhz`（`ui.ts:1568-1600`）。
- **指针/触摸**：调频盘 pointerdown/move（`setPointerCapture`）+ pointerup 提交、pointercancel 放弃；滚轮 ±0.2 MHz（`ui.ts:1548-1567`、`1601-1620`）；舞台双击切纯享；舞台指针驱动着色器。
- **aria-live**：`#lyric-line` polite+atomic，200ms 去抖且内容未变不写 DOM（`ui.ts:813-838`）；`#sr-live` 用 `announce()` 去重（`ui.ts:1824-1831`）；`#sleep-hint` / `#entry-ritual-hint` 常驻节点、空闲文本为空；`#toast-region`（错误用 `role=alert`，`ui.ts:600-611`）；`#fm-readout` 显式 `aria-live=off`，屏幕阅读器靠 `aria-valuetext`（含最近台名，`ui.ts:1532-1546`）。
- **其他契约**：`aria-pressed` 与实际状态同源（收藏 / 播放 / 侧栏 / 纯享 / 静帧 / 场景 / 底景 / 灯色 / 灯档 / 密度 / 玻璃）；`#btn-toggle-sidebar` 可见文字 = 可访问名（WCAG 2.5.3）；冻结时 `html[data-frozen=true]` 停时钟（15s interval）、歌词瞬时替换、CSS `transition:none !important`（`radio.css:1659-1662`，WCAG 2.2.2）；减动分支 `radio.css:1254-1270`、`1412-1435`。
- **已知 a11y 遗留**（`docs/lanes/radio-web.md`）：`#btn-play-pause` 同时用 label（动作）+ `aria-pressed`（状态）；`backdrop_mode='custom'` 但无 `custom_bg_url` 时按钮仍按下而舞台回退台标原画（宿主归一化问题，未修）。

## 6　已知弱点 / 未修项

1. **着色器门禁未进 CI**：`check-shader-origin.mjs` 实跑 7/7 齐全，但 `.github/workflows/ci.yml` 无 `check:shaders`；`docs/DESIGN_REVIEW.md` §7 仍写「4 个文件缺声明」（`docs/review/round4-spec-audit.md:36-37`、`258-259`）。
2. **动效未走 v2.5 令牌表**：`radio.css` 入场 320ms、FM 指针扫频 1200ms 硬编码（`radio.css:561-573`、`1329-1355`；`round4-spec-audit.md:277` P2-20）。
3. **13.8 MB 内嵌 CJK 字体**：软件 GL 下解析/光栅化卡主线程 20-25s；已改为首帧后 idle 预热（`ui.ts:302-318`），但**未子集化**，评审 P1-4 仍标「留待下一轮」（`docs/review/round4-fix-report.md:33`）。
4. **perf-guard 必然失败**：`web/tools/perf-guard.mjs`（未接 CI）在 SwiftShader 下三场景 p95 183-300ms，远超 50ms 预算；`star_river` 被降到 0.72（`docs/lanes/radio-web.md`）。
5. **调速器未做真机验证**：仅字段级验证，没有真实 GPU-bound 降档/升档曲线（`docs/lanes/radio-bugs.md` 第 6 项）。
6. **降级链缺口**：无 0.38 档、无「0.50 档仍 >33ms → Canvas2D」兜底；`WEBGL_debug_renderer_info` 被禁时 `rendererString='unavailable'` 路径未验证，WARP 字符串只是按 Chromium 文档预判。
7. **对比度边界**：底景亮度取原图 95 分位（未计舞台 tone-map），余量 ×1.15+0.02；视频仅首帧 + 每 ≥2s 复测，中间突变最坏一帧窗口（`engine.ts:2165-2172`、`docs/lanes/radio-bugs.md`）。
8. **0 FPS 风险点**：暂停慢呼吸是 §6.3 明示例外；但 CSS 侧仍有 `fm-needle-sweep` 1200ms、toolbar 入场 320ms、`#top-clock` 15s 刷新、`topIdle` 4s 定时器、main.ts 2s 压力轮询（仅 active+可见+webgl2，`main.ts:167-186`）。
9. **廉价分支未目视验证**：SwiftShader 下 `lowSpecStage()` 恒为 1，茶烟只画两缕、烛影单层竖格、叶影为阈值噪声；非廉价分支只验证了能编译链接（`docs/lanes/radio-scenes.md`）。评审还记录叶影偏圆润、烛芯被屏风遮住只有光晕。
10. **场景注册漂移风险**：`SCENE_POOL`（`fallback2d.ts:144`）必须与 `radio.rs:377-393` 同序；三个新治愈场景**故意未入池**，改了会移动既有哈希落点。
11. **设计评审（视觉）未修**：顶栏时钟裸露无容器、底栏三种视觉语言叠加、右栏图标无可见标签、两个「返回」并排语义不清（`docs/review/round4-visual-audit.md:240-254`）。`Ctrl+K` 在电台页失效一项**已修**（`ui.ts:1736-1741`）。
12. **测试脆弱**：lane 用例 3/8 在并行负载下超时；`radio-webgl` / `radio-fallback` / `a11y` 未全量复跑（`docs/lanes/radio-bugs.md` 风险段）。

## 7　新增一个场景 / 一个控件的最短路径

**新增场景（单 pass 治愈类，最短）**
1. `web/src/radio/shaders/indoorLight.ts`（或 `healing.ts`）新增 `export const X_FRAG_SHADER = healingShader(\`…\`)`；文件头必须写来源声明（自研 / written for this project）。
2. `web/src/radio/scenes.ts:28-45` 在 `FULLSCREEN_SCENES` 登记 `{ frag, uniforms: ['uBackdropTex'] }`（需遮罩则加 `usesMask:true` + `uMaskTex`）。
3. `web/src/radio/fallback2d.ts`：加进 `RadioSceneKind`（`:10-37`）、`HEALING_SCENE_KINDS`（`:54-66`）、`resolveRadioScene()` 白名单（`:229-256`）、`drawHealingScene()` 替身（`:1373-1638`）。
4. `web/src/radio/index.html:153-266` 在 `#scene-group` 加一张 `preset-card`（`data-scene` + `data-i18n-text` name/desc）。
5. `web/src/shared/i18n.ts` 补中英 `sceneX` / `sceneXDesc`（接口 `:102-117`，zh `:271+`，en 对应段）。
6. `web/src/radio/ui.ts:1092-1146 sceneLabelFor()` 加 `case`。
7. `crates/core/src/model.rs:857-888 valid_radio_scene()` 追加字符串（否则宿主 sanitize 会把场景打回默认）。
8. （可选）`crates/desktop/src/radio.rs:367-393 station_default_scene()` + `fallback2d.ts:144 SCENE_POOL` 同步入池 —— 会改变既有哈希落点，需裁决。
9. 门禁：`node scripts/check-shader-origin.mjs`；`cd web && npm run build`；`task test:web`；`task test:a11y`；改了 `radio.rs`/`model.rs` 还要 `cargo fmt/clippy/test`。

**新增一个控件**
1. `web/src/radio/index.html` 加节点（带 `data-i18n-*`；图标按钮必须由 ui.ts 写 `aria-label` + `title`）。
2. `web/src/radio/ui.ts`：在构造函数字段区（`:199-266`）取元素 → `bindActions()`（`:892-1030`）或新 `bindXxx()` 绑事件 → 发已有事件（`emitAction` / `callbacks.onEmit`）或**新增事件变体**。
3. 若新增桥接事件/字段：改 `crates/core/src/bridge.rs`（只允许可选变体 + 追加可选字段）→ 重新生成 `web/src/bridge.generated.ts` → `task check:contracts` + DESIGN §7.1 登记。
4. `web/src/shared/i18n.ts` 补文案；`web/src/radio/radio.css` 补样式（禁 `transition: all`、禁硬编码单主题色、动效走 `--dur-ui/--ease-out`、减动分支）。
5. 若属常驻控件：先核对 DESIGN §1.2 首屏预算（电台页预算以 DESIGN 为准）与「不新增第二处进度 / 常驻播放条」。
