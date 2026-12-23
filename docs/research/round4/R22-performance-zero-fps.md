# R22 · 性能、帧预算与「静止 0 FPS」纪律（第四轮增量）

> 专题：如何**量化**帧、**约束**帧、以及现有实现里**偷偷产生帧 / 偷偷花掉帧预算**的地方。
> 基线：`docs/research/round3/R07-webgl-ambient-shaders.md`（2026-12-22，WebGL2 舞台）、`docs/PERFORMANCE_OPEN_SWITCH.md`（2026-12-17）、`DESIGN.md` §6.1–§6.3（v2.4 + v2.5 就地修订）。
> 本轮只写**增量**：R07 的 P0（每帧 `gl.getError()`、调速器量错对象、WARP 正则、`alpha/powerPreference`）**已全部落地**（读码确认），不再复述；本轮给出的是**新的量化口径、新的违规点、更细的数字**。
> 证据类型：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**；置信度 **[高|中|低]**。

## 检索限制（如实记录，必须随结论一起读）

1. **`web_search` 全程不可用**：Exa provider 连续 HTTP 429（免费配额耗尽，与第三轮同一现象）；`tavily` 无 key；未配置其它 provider。`source_check` 因此**全程未使用**，本报告**没有任何第三方交叉验证**。
2. 全部外部证据来自对**已知权威 URL 的直接 `fetch_content`**（Microsoft Learn、Khronos registry、Chrome Platform Status API、Chrome for Developers blog、MDN）。多个 URL 404 / 抓取失败（如 MDN 的 LoAF 与 `EXT_disjoint_timer_query_webgl2` 页面、Chromium 的 `ui/base/win/visibility_hints.*`、devtools-protocol 的 `tot/Performance.json`、web.dev 的 long-animation-frames、docs.rs 的 `lb-wry 0.53.3` 构建失败），这些条目一律标「待核实」。
3. **时效性警告（影响本轮任务书里的「2026 下半年–2027 初新动向」）**：本轮抓到的页面最新时间戳是 Microsoft Learn 参考页 `updated_at: 2025-11-03`、Chrome Platform Status 记录 `updated: 2026-02-10` 但 `accurate_as_of: 2025-07-09`、Khronos 扩展规范 `Last modified: June 01, 2023`。**我没有任何一条 2026 下半年或 2027 初的一手证据**，本报告不声称覆盖该时段。
4. 代码证据来自本仓库只读浏览（`read` 工具）。**`read` 不返回行号**，因此下文一律用 `路径::函数/常量` 定位，不给 `file:line`（给行号会是编造）。
5. 未读的相邻文件（结论可能因此不完整）：`web/src/radio/fallback2d.ts`、`web/src/radio/glass.ts`、`web/src/radio/index.ts`、`crates/desktop/src/app/reader.rs`、`crates/desktop/src/radio.rs`、`web/tools/open-perf.mjs`。

---

## 摘要（5 条，可执行）

1. **「停放」不等于「挂起」——这是本轮最大的 0 FPS / 资源缺口。** Microsoft Learn 明写：`TrySuspend` 要求 `IsVisible` 必须为 `FALSE`（否则 `ERROR_INVALID_STATE`），挂起后「pauses WebView script timers and animations, minimizes CPU usage for the associated browser renderer process」；而本项目 `park_radio_webview()` 只做 `hide()` + `0×0` bounds，**从不调用挂起**。停放的电台舞台与被隐藏的正文 WebView 仍各占一个渲染进程、仍在跑（被节流的）脚本定时器。**建议：停放后立刻 `TrySuspend`，重现时依赖「变为可见自动恢复」。**
2. **调速器会锯齿振荡。** `stepPerformanceGovernor()` 升档只需连续 90 个「快」帧（+0.1），降档只需 20 个样本（`gpuMs > max(24, rafInterval×1.5)`），且**降档后不记忆任何冷却**；每次换档都 `applyImmediateResize()` → 重建 6 个 FBO/纹理 + `generateMipmap` + 一次全屏重绘。GPU-bound 机器上会形成「90 帧升 / 20 帧降」的循环（周期约 1.8 s @60Hz）。**建议：加降档冷却 + 升档回退到阶梯值 + 用 GPU 计时查询而不是 fence 延迟做输入。**
3. **「听书 + 睡眠定时」组合会稳定产生 1 FPS。** 宿主在睡眠定时期间每秒重发 `tts_highlight`（`reader.ts` 注释自陈），`updateTtsBar()` 每次都调 `showTtsBar()`，而 `showTtsBar()` **无条件 `requestAnimationFrame(...)`**（即使状态条已可见、class 已在）。这是明确的「静止态取帧」违规。
4. **阅读面滚动回调每个 scroll 事件同步读布局 + 二分求首字符 CFI。** `captureStableAnchorFromViewport()` → `firstVisibleTextAnchorInView()` 会对整章 `querySelectorAll('p,h1,…')` 逐个 `getBoundingClientRect()`，再对首个可见文本节点做 **log₂(n) 次 `Range.getBoundingClientRect()` 二分**并 `cfiFromRange()`；`manager.counter()` 还在同一帧里 `syncScrolledBottomSpacer()`（读 rect + 写 margin）+ `restoreAnchorPosition()`（读 3 个 rect + 可能写 scrollTop/Left）。**这是滚动卡顿与「回弹」的头号嫌疑，且当前没有任何 rAF 合并。**
5. **舞台每帧成本的最大嫌疑可能不是着色器，而是玻璃。** `radio.css` 给 `#lyric-card / #right-toolbar / #fm-ribbon / .top-btn / #pure-glow-pill / #entry-ritual-hint / .glass-popover` 全部挂了 `backdrop-filter`，其中「色散」模式的滤镜链含 **SVG `url(#id)` 位移滤镜**（`--glass-filter`）。画布每帧都变 → 每个玻璃表面每帧都要重算一次背景模糊（色散模式还要跑 SVG 滤镜）。**R07 完全没算这一项。**

---

## 关键发现

### A. WebView2 的可见性 / 挂起语义（0 FPS 的宿主侧地基）

1. **结论：作为子窗口的 WebView2 收不到父窗口的最小化 / 恢复消息，宿主必须自己处理 `WM_SIZE`。**
   **来源**：[ICoreWebView2Controller（Microsoft Learn）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller?view=webview2-1.0.3537.50)。**证据类型**：[官方文档]。**置信度**：高。
   原文：「**WebView2 as a child window does not get window messages when the top window is minimized or restored.** For performance reasons, developers should set the `IsVisible` property of the WebView to `FALSE` when the app window is minimized and back to `TRUE` when the app window is restored.」

2. **结论：`IsVisible = FALSE` 只是「不渲染 + 节流」，不是停止。**
   **来源**：同上。**证据类型**：[官方文档]。**置信度**：高。
   原文：「If `IsVisible` is set to `FALSE`, the WebView2 is transparent and is not rendered.」「There are CPU and memory benefits when the page is hidden. For instance, Chromium has code that **throttles** activities on the page like animations and some tasks are run less frequently. Similarly, WebView2 will purge some caches to reduce memory usage.」
   **推论（研究者推断）**：「节流」意味着**定时器仍在跑**（Chromium 对隐藏页的定时器节流到约 1 Hz 量级），只有 rAF 类帧回调会停。本项目 `ui.ts::syncClockTimer()` 靠 `data-active=false` 主动 `clearInterval` 是对的，但**依赖 JS 自觉**，不是宿主级保证。

3. **结论：`TrySuspend`（不是 `TrySuspendAsync`）在 `ICoreWebView2_3` 上，引入于 WebView2 Win32 1.0.774.44；语义与前置条件如下。**
   **来源**：[ICoreWebView2_3（Microsoft Learn）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_3?view=webview2-1.0.3537.50)。**证据类型**：[官方文档]。**置信度**：高。
   原文要点：① 「The CoreWebView2Controller's **IsVisible property must be false** when the API is called. Otherwise, the API fails with `HRESULT_FROM_WIN32(ERROR_INVALID_STATE)`.」② 「Suspending **pauses WebView script timers and animations**, minimizes CPU usage for the associated browser renderer process and allows the operating system to reuse the memory that was used by the renderer process.」③ 「Note that Suspend is **best effort** and considered completed successfully once the request is sent to browser renderer process. If there is a running script, the script will continue to run and the renderer process will be suspended after that script is done.」④ 「**The WebView will be automatically resumed when it becomes visible.** Therefore, the app normally does not have to call `Resume` explicitly.」⑤ 「All WebView APIs can still be accessed when a WebView is suspended. Some APIs like `Navigate` will auto resume the WebView. To avoid unexpected auto resume, check `IsSuspended` property before calling APIs that might change WebView state.」⑥ `Resume()`「can be called while the WebView2 controller is invisible」。
   **对微光的直接含义**：停放路径 `hide()` → 立刻 `TrySuspend()`；重现路径 `show()` 自动恢复，**不需要**显式 `Resume`；但**发 `sync_state` / `set_active` 这类脚本注入要检查 `IsSuspended`**，否则会把刚挂起的进程叫醒（当前 `send_radio()` 无条件 `evaluate_script`）。

4. **结论：`ICoreWebView2Controller` 上没有可见性事件**（该页成员表只有 `GotFocus / LostFocus / MoveFocusRequested / ZoomFactorChanged / AcceleratorKeyPressed`）。**证据类型**：[官方文档]。**置信度**：中（该页为 1.0.3537.50 视图；更高版本是否新增未核实）。
   **含义**：宿主必须**自己**维护可见状态。本项目已经这么做（`window_visible && window_active` → `on_window_visibility_or_activation_changed`），方向正确。

5. **结论：Wry 侧能否拿到 `ICoreWebView2Controller` 以调用 `TrySuspend` —— 待核实。** `crates/desktop/Cargo.toml` 用 `wry = { package = "lb-wry", version = "=0.53.3" }`；[docs.rs 的 lb-wry 0.53.3](https://docs.rs/lb-wry/0.53.3/lb_wry/) **构建失败**，无法核对它是否导出 Windows 扩展 trait（如 `WebViewExtWindows` / `inner()` / `controller()`）。**证据类型**：[官方文档]（docs.rs 构建失败提示）+ [推断]。**置信度**：低。
   **两条路径**（按优先级）：① 若 `lb-wry 0.53.3` 暴露 controller，则 `QueryInterface` 到 `ICoreWebView2_3` 即可，零新依赖；② 否则需要直接依赖 `webview2-com`——按 `AGENTS.md` §6.2「需要新依赖时单独立项」，**必须先立项**。

### B. 软件光栅 / WebGL 可用性（R07 的更新）

6. **结论：Chrome Platform Status 该记录在 2026-02-10 被更新过，但准确日期仍停在 2025-07-09；desktop milestone 仍是 139；`webview_first` 为空。**
   **来源**：[Chrome Platform Status API `Remove SwiftShader fallback`](https://chromestatus.com/api/v0/features?q=swiftshader)。**证据类型**：[官方文档]。**置信度**：高（字段原文）。
   字段：`updated.when = 2026-02-10 13:20:17`；`accurate_as_of = 2025-07-09 15:32:46`；`desktop_first = 139`（两条 rollout stage 都是 139）；`webview_first = null`；`rollout_plan_displayname = "Will ship enabled for all users"`；`first_enterprise_notification_milestone = 131`；`star_count = 110`；`bug_url = issues.chromium.org/40277080`。
   **R07 的一处纠正**：R07 把 `6082061477347328` 说成「第二条独立 feature」，实际它是**同一 feature 的第二条 rollout stage**（`total_count: 1`）。

7. **结论：Windows 的落地口径与「上下文创建直接失败」不同——无 GPU / GPU 在 blocklist 的机器仍然用 SwiftShader。**
   **来源**：同上（stage `6082061477347328`，`rollout_platforms: ["7"]`）。**证据类型**：[官方文档]。**置信度**：高。
   原文：「The fallback to Swiftshader after three out-of-memory (OOM) errors will be disabled on Windows. **Swiftshader usage will be limited to devices without a GPU or those with a GPU on the blocklist.** Simultaneously on Windows, we will experiment will replacing SwiftShader with Microsoft WARP.」（原文两处拼写错误照录）
   **含义（研究者推断）**：① 「没有独显的机器」不等于「没有 GPU」，核显机器不会被 SwiftShader 接管；② 真正会被 WARP / SwiftShader 命中的仍是无 GPU 与 blocklist 机型；③ 本项目 `isSoftwareRendererName()` 已覆盖 `swiftshader|llvmpipe|softpipe|lavapipe|software|basic render|\bwarp\b|microsoft basic`，**方向正确**；④ **WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串仍待核实**（R07 同一结论，本轮无新证据）。

### C. 量化口径（怎么「数帧」与「量 GPU」）

8. **结论：`fenceSync` + `clientWaitSync` 量到的不是 GPU 出帧耗时，而是「从提交到下一次 rAF 轮询看见信号」的间隔，下界被帧间隔量化。**
   **来源**：本仓库 `web/src/radio/engine.ts::gpuBusy()` / `markGpuFrame()` / `onRaf()`（读码）。**证据类型**：[一手源码] + [推断]。**置信度**：高（读码）/ 中（量化结论）。
   代码事实：`markGpuFrame()` 在提交后立刻 `fenceSync` + `flush()`；`gpuBusy()` 每帧（`onRaf`）用 `clientWaitSync(fence, 0, 0)` 轮询一次，**只有当某次轮询返回非 `TIMEOUT_EXPIRED` 时才结算** `ms = now - fenceIssuedAt`。因此 `ms` 的最小可观测值 ≈ 一个帧间隔（16.7ms@60Hz），**无法区分 2ms 与 15ms 的真实 GPU 耗时**。当前调速器的升档条件 `gpuMs < rafIntervalMs × 1.25` 因此几乎恒真（除非跨帧未完成）。

9. **结论：WebGL2 有官方的 GPU 计时查询扩展，可直接量 `TIME_ELAPSED`，但必须处理 `GPU_DISJOINT` 且结果只在「把控制权还给浏览器之后」才可用。**
   **来源**：[Khronos WebGL `EXT_disjoint_timer_query_webgl2`（registry，Revision 4，Last modified June 01, 2023）](https://registry.khronos.org/webgl/extensions/EXT_disjoint_timer_query_webgl2/)。**证据类型**：[官方文档]。**置信度**：高（规范原文）/ 该扩展在 WebView2 上的可用性**待核实**。
   原文要点：「Specifies that queries' results only become available at certain well-defined times.」；令牌 `TIME_ELAPSED_EXT (0x88BF)` / `TIMESTAMP_EXT (0x8E28)` / `GPU_DISJOINT_EXT (0x8FBB)` / `QUERY_COUNTER_BITS_EXT (0x8864)`；官方示例要求 `available && !disjoint` 才采用结果，并在 `available || disjoint` 时 `deleteQuery`。
   **含义**：把调速器输入换成「每 N 帧一次的 `TIME_ELAPSED` 采样（EWMA）」，fence 只保留做**背压**（不排队），这是本轮最实质的度量升级。

10. **结论：`text-wrap: pretty` 是官方定位的「以速度换美观」。**
    **来源**：[CSS `text-wrap: pretty`（Chrome for Developers blog）](https://developer.chrome.com/blog/css-text-wrap-pretty)。**证据类型**：[官方文档]。**置信度**：高（原文）/ 实际代价**待实测**。
    原文副标题：「Opt-in optimized text wrapping, **for beauty over speed**.」；并指向工程设计文档「performance considerations」。
    **对照**：`DESIGN.md` §2.4 要求正文统一 `text-wrap: pretty`（`web/src/reader.css` 的 `overflow-wrap: break-word` + `text-wrap: pretty`），`radio.css` 的 `#lyric-line` 也用了。**建议在验收里量一次「开启 / 关闭 pretty」的长章节 `LayoutDuration` 差值**，再决定是否保留为默认。

11. **结论：CDP `Performance.getMetrics` 的指标名与 `Tracing` 类别清单本轮未能回源。**
    **来源**：`https://chromedevtools.github.io/devtools-protocol/tot/Performance/`（JS 渲染，抽取失败）、`raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/tot/Performance.json`（404）、`web.dev/articles/long-animation-frames`（404）、MDN LoAF 页（404）。**证据类型**：[官方文档]（均失败）。**置信度**：低。
    **可用的替代**：`docs/research/round3/R09` 已在本项目里用 CDP `Performance.getMetrics` 的 `RecalcStyleCount` / `LayoutCount` 做过实测（见 round3 README §0.2「定位脉冲 1.5s 内每帧触发全文档 style recalc」），所以**指标名在本项目语境下已被验证可用**；LoAF / long-task 的字段名与可用性**待核实**。

### D. 现有实现里的「偷偷产生帧 / 偷偷花预算」（读码）

12. **结论：CSS 侧是干净的——两个样式表里没有任何 `infinite` 动画。**
    **来源**：`web/src/reader.css`（全文）、`web/src/radio/radio.css`（全文）。**证据类型**：[一手源码]。**置信度**：高。
    事实：`reader.css` 唯一的 `@keyframes` 是 `glow-ambient-drift`，且绑定 `animation-timeline: --glow-scroll`（滚动驱动，不滚动不产帧）；`radio.css` 唯一的 `@keyframes` 是 `radio-toolbar-enter`（320ms、一次性、`data-entry-ritual` 门控），另有 `#fm-needle.fm-needle-sweep` 的 1200ms 一次性 transition。全部有界。

13. **结论：`showTtsBar()` 每次调用都申请一帧。**
    **来源**：`web/src/reader.ts::showTtsBar()`（`requestAnimationFrame(()=>{if(ttsBarVisible)ttsBar.classList.add('is-visible')})`）+ 同文件 `glowReceive` 的 `tts_highlight` 分支注释（「睡眠定时开着时宿主每秒重发同一条」）。**证据类型**：[一手源码]。**置信度**：高（读码）/ 中（宿主 1 Hz 的实际触发条件未逐行核对 `tts` 侧代码）。
    **修法**：`if (ttsBarVisible) return;` 早退（幂等），只有从隐藏转为可见时才需要那一帧。

14. **结论：`ui.ts::syncState()` 是「无条件重写」——每次宿主状态同步都写 ~30 处 DOM 并申请一帧。**
    **来源**：`web/src/radio/ui.ts::syncState()`（读码）。**证据类型**：[一手源码]。**置信度**：高。
    事实：`textContent` / `setAttribute` / `slider.value` / `style.setProperty` 全部无条件赋值，末尾固定 `requestAnimationFrame(() => this.reportTextRect())`；`renderStationDots()` / `renderStationList()` / `syncRangeVisuals()` 也无条件跑。宿主侧 `sync_radio_state_if_changed()` 有全量比较（好），但**睡眠定时最后 60 秒 `dim_factor` 每秒变化**（`next_deadline_wakeup()` 的 `radio_sleep_fade_step` 每秒唤醒一次），因此这段时间是**每秒一次全量 DOM 重写 + 一次 rAF**。
    **修法**：对每个字段做「值不同才写」的 dirty check（`updateTtsBar()` 已经这么做了，是现成范式）；`reportTextRect()` 改为「只有词卡几何可能变了才 rAF」。

15. **结论：滚动回调没有 rAF 合并，且在同一事件里做大量同步布局读。**
    **来源**：`web/src/reader.ts` 的 `rendered` 回调里的 `container.addEventListener('scroll', …, {passive:true})` → `captureStableAnchorFromViewport()` / `scheduleMarginMarkersSync()` / `scheduleScrollSettleCapture()`；`firstVisibleTextAnchorInView()`；`manager.counter()`。**证据类型**：[一手源码] + [推断]（代价量级）。**置信度**：高（读码）/ 中（代价）。
    事实：`captureStableAnchorFromViewport()` 会 `getBoundingClientRect()` 容器与所有可见 iframe，再进 `firstVisibleTextAnchorInView()`：`querySelectorAll('p,h1,h2,h3,h4,blockquote,li')` 逐元素 `getBoundingClientRect()`，对首个可见文本节点做 **二分 + 每步 `Range.getBoundingClientRect()`**，最后 `cfiFromRange()`。这些**没有**被 rAF 合并，也没有被 320ms 的 settle 计时器收口。
    `manager.counter()`（epub.js 的滚动计数器）在非重排期还会 `syncScrolledBottomSpacer()`（读 rect、写 `marginBottom`）+ `restoreAnchorPosition(lastStableAnchor)`（读 3 个 rect、分页模式下可能写 `scrollLeft`）。
    **修法**：把锚点捕获移进已存在的 `scheduleScrollSettleCapture()`（320ms 收口），滚动期间只留 `scheduleMarginMarkersSync()` 的 rAF 合并；`manager.counter()` 在用户滚动期间（`userScrollSeq` 刚变）直接 return。

16. **结论：阅读面字体协议每次请求都重算 SHA-256 并回全文（不认 `If-None-Match`）。**
    **来源**：`crates/desktop/src/platform.rs::reader_builder()` 的 `with_custom_protocol` 闭包。**证据类型**：[一手源码]。**置信度**：高。
    事实：`fonts/` 路径设 `Cache-Control: no-cache` 并计算 `ETag`（`sha2::Sha256` 对**整个字体字节**），但**响应状态恒为 `200`、从不读取请求的 `If-None-Match`、从不回 `304`**。每个章节 iframe 都是新文档 → 每次都要重新拉 4 个字体（共 27.8 MB 级别）并对每一份做一次全量 SHA-256。注释里写「`max-age=3600` 会让应用升级后继续用旧字体最多一小时」——正确做法是**回 `304`**，而不是每次回全文。
    **修法**：读 `If-None-Match`，命中则 `304` + 空 body；ETag 用进程内 `OnceLock` 缓存（字体是 `include_bytes!` 常量，值永不变）。

17. **结论：原生电台降级舞台的每帧绘制量不小（64 条描边路径 + 4 个大半径模糊阴影 + 22–26 个光点）。**
    **来源**：`crates/desktop/src/prism.rs::radio_vinyl_underlay_canvas()` / `radio_ambient_room_canvas()`。**证据类型**：[一手源码]。**置信度**：高（读码）/ 中（实际耗时需实测）。
    事实：vinyl underlay 每帧 `PathBuilder::stroke` 画 64 根频谱条、14 圈纹路、6 个扇形楔、2 个 `paint_drop_shadows`（blur 115 / 66px）；ambient room 每帧 4 个 `paint_drop_shadows`（blur 210 / 138 / 175 / 150px）+ 22–26 个光点（其中 `i % 5 == 0` 再加一个 blur 12px 阴影）。它只在 `radio_live_on_stage`（WebView 不可用但电台在播）时跑，属于 DESIGN 允许的「前台动态电台」，但**它是 CPU 侧路径构造 + GPU 侧大半径模糊**，与「WebGL2 不可用 = 低端机」高度重合。
    **修法**：低配（`GLOW_EINK` / 减少动效 / 无 GPU）时把 64 条降到 24 条、模糊半径减半；或直接按 DESIGN §6.2「再失败由 GPUI 提供**静态**可操作电台，不复刻特效」退到静态帧——**当前实现复刻了特效，与该句冲突，需裁决**。

18. **结论：遥测回路的纪律是好的（30 Hz、有 in-flight 守卫、暂停/静帧/减动/失焦即停）。**
    **来源**：`crates/desktop/src/app/radio_view.rs::should_run_radio_telemetry()` / `ensure_radio_telemetry_loop()` / `push_radio_telemetry()`。**证据类型**：[一手源码]。**置信度**：高。
    事实：33 ms `futures_timer::Delay` 循环；`should_run_radio_telemetry()` 要求 `is_radio_webview_ready_visible()` 且非减动、非静帧，且（播放中 ∨ `breathe_478` ∨ 散射窗口）；`evaluate_script_with_callback` + `AtomicBool` in-flight，250 ms 超时复位。
    **一个待核实点**：循环体每 33 ms 调用 `window_handle.update(cx, …)`。**GPUI 是否把一次 `window.update` 当作需要重绘，本轮无法核实**（gpui-kit 0.9.0 的文档页没有 `request_animation_frame` 条目，gpui 内部实现未读）。若会重绘，则电台播放时原生面是 30 FPS 的空转重绘——**必须用 `perf_render_count` 实测**。

19. **结论：GPUI 依赖里带着弹簧动画 API，与 DESIGN 的「禁 spring / bounce」直接冲突，需要一条 grep 门禁。**
    **来源**：[docs.rs `gpui-kit` 0.9.0 索引](https://docs.rs/gpui-kit/0.9.0/gpui_kit/)。**证据类型**：[官方文档]。**置信度**：中（索引页可见类型名；具体 API 语义未读）。
    事实：索引列出 `Animation` / `AnimationElement` / `AnimationExt` / **`SpringAnimation`** / **`SpringAnimationElement`** / `SpringConfig` / `SpringState`。
    **建议**：`scripts/` 加一条与 `check-shader-origin.mjs` 同形的否定断言：`Spring` 在 `crates/**` 零命中。

20. **结论：`DESIGN.md` §6.3 的验收口径已经写对了，但缺「怎么量」。**
    **来源**：`DESIGN.md` §6.3 末段（「验收在转场结束、无输入与可见值变化后连续观察 10 秒，`motion_frame_requests` 增量、实际应用重绘和子视图连续帧均为 0……不能以计数器代替实际帧，也不能把定时轮询频率当帧率」）。**证据类型**：[官方文档]（项目自身规格）。**置信度**：高。
    **缺口**：原生侧有 `perf_render_count` / `motion_frame_requests` / `wakeup` 三类 trace 事件（`record_perf_*`），**WebView 侧只有一个 `rafCount`**（`engine.ts` 的 `getDebugSnapshot()`），正文页**完全没有帧探针**。

---

## 可直接落地的规格

### 规格 A · 0 FPS 自查清单（20 项，每项含检测方法）

口径：转场结束、无输入、无可见值变化后**连续 10 秒**；除第 20 项外全部要求「增量 = 0」。

| # | 检查项 | 检测方法（可执行） | 当前状态 |
|---:|---|---|---|
| 1 | 原生 `motion_frame_requests` 增量 | `GLOW_PERF_TRACE_FILE` 的 `kind:"motion_frame_request"` 计数 | 有埋点 |
| 2 | 原生 `render_count` 增量 | 同上 `kind:"render"` 的 `render_count` | 有埋点 |
| 3 | 原生 `wakeup` 事件 | 同上 `kind:"wakeup"`；除真实截止时间外应为 0 | 有埋点 |
| 4 | 无自调度定时器 | 静态：`grep -rn "futures_timer::Delay\|Timer::after\|setInterval(" crates/ web/src/` 逐个确认有终止条件 | 现有 2 处（遥测 33ms、deadline 唤醒） |
| 5 | 鼠标移动不重绘 | 在窗口上匀速移动指针 10 秒，看 `render_count` | **待实测**（root 的 `on_mouse_move` 只在拖动时 `notify`，但 GPUI 的 hover 样式可能触发） |
| 6 | 失焦 / 最小化即停放 | `kind:"window_state"` 后应出现 `radio_webview: park_hide` + `set_active_false` | 已实现 |
| 7 | 停放后渲染进程挂起 | 挂起后 `IsSuspended == TRUE`（新增只读探针）；任务管理器里该 WebView 进程 CPU ≈ 0 | **未实现**（发现 1/3） |
| 8 | WebView `requestAnimationFrame` 计数 | 电台：已有 `getDebugSnapshot().rafCount`；正文：**新增只读 `__glowFrames`**（`{raf, layoutTick, timers}`） | 正文缺失 |
| 9 | WebView 布局 / 样式重算 | CDP `Performance.getMetrics` 的 `LayoutCount` / `RecalcStyleCount` 10 秒增量 | 方法已在 R09 验证 |
| 10 | 合成器实际出帧 | CDP `Tracing.start`（`cc` / `gpu` / `viz` / `blink` 类别），统计 `hasDamage=true` 的 `BeginFrame`；或录屏逐帧差分 | **待核实**（类别名与事件名未回源） |
| 11 | 长任务 / 长动画帧 | `PerformanceObserver` 观察 `longtask`（Chrome 早已支持）；LoAF 字段**待核实** | 部分 |
| 12 | CSS 无限动画 | 静态：`grep -n "infinite" web/src/**/*.css` 零命中 | **已通过**（发现 12） |
| 13 | `transitionend` / `animationend` 不再自调度 | 静态：`grep -n "transitionend\|animationend" web/src/` 逐个确认回调里不 `requestAnimationFrame` | 需扫 |
| 14 | `ResizeObserver` / `visualViewport` / `scroll` 静止时不触发 | 静止 10 秒内给回调打点计数 | 已有 24ms / 320ms 去抖 |
| 15 | 滚动回调每帧最多一次且只读 | 新增探针：`scrollHandlerCalls` 与 `scrollLayoutReads` | **当前违规**（发现 15） |
| 16 | 音频遥测不驱动重绘 | `kind:"radio_webview"` 的 `telemetry_start/stop`；暂停 / 静帧 / 减动 / 失焦时无 `telemetry_*` | 已实现 |
| 17 | 视频背景停帧 | `shouldPlayVideo()` 为假时 `video.pause()` + `cancelVideoFrameCallback` | 已实现 |
| 18 | 选区浮层静止不重算 | 选区存在但指针不动 10 秒，`positionSelectionPill` 调用数 = 0 | 需探针 |
| 19 | 听书状态条不产帧 | 睡眠定时开启 + 听书中，10 秒内 rAF 增量 = 0 | **当前违规**（发现 13） |
| 20 | 页面隐藏时全停 | `document.hidden` 时 rAF 停；`visibilitychange` 恢复只补一帧 | 已实现（`engine.ts::syncLoopState`） |

**判定规则（写进验收）**：1–19 全部「增量 = 0」且第 20 项成立 → 通过；任一项非 0 → 未通过，**不允许用「这是低频」「这是必要的」口头豁免**（与 `AGENTS.md` §6.1 一致）。

### 规格 B · 帧预算（建议值，全部需在目标机型实测后定稿）

| 面 | 指标 | 建议预算 | 现状 |
|---|---|---|---|
| 电台舞台 | 每帧全屏 pass | ≤ 2 次全屏 + 1 次半分辨率 | 符合（backdrop + scene/composite） |
| 电台舞台 | 真实 GPU 帧时间（`TIME_ELAPSED`） | 播放 ≤ 8 ms；暂停呼吸 ≤ 5 ms | **无此度量** |
| 电台舞台 | fence 延迟（背压用） | ≤ 1.0 × 帧间隔；> 1.5 × 触发降档 | 已实现（阈值 24 ms / 1.5×） |
| 电台舞台 | 舞台 DPR 上限 | **1.5**（现为 2） | 未改（R07 建议，本轮仍未落地） |
| 电台舞台 | backdrop FBO 分辨率 | **半分辨率**（雾 / 光学卡片本来采高 LOD） | 未改 |
| 电台舞台 | 玻璃表面 | 同时启用 SVG 色散的表面 ≤ 2（词卡 + 调频带） | 现状 7 个表面全挂 |
| 电台舞台 | 暂停呼吸 | 间隔 ≥ 50 ms（≤ 20 fps），无音频驱动 / 视频帧 / 遥测 | 已实现 |
| 阅读面 | 每帧 JS | ≤ 4 ms | 无度量 |
| 阅读面 | 每帧 Layout + Paint | ≤ 8 ms；滚动时 0 long task | 无度量 |
| 阅读面 | scroll 回调 | 每帧 ≤ 1 次，且**只读**（写操作只在 settle） | **违规** |
| 阅读面 | 锚点 / CFI 捕获 | 只在 320 ms settle 收口时做一次 | **违规** |
| 原生 | 每帧 `cx.notify()` | ≤ 1 次 | 需探针 |
| 原生 | `render()` 耗时 | ≤ 4 ms | 需探针 |
| 原生 | 转场帧数 | 进入 ≤ 9 帧（140 ms@60Hz）、退出 ≤ 6 帧（100 ms） | 符合 DESIGN §6.3 |
| 宿主 | 停放 | `IsVisible=false` **且** `TrySuspend` 成功 | **未实现** |
| 宿主 | 遥测 | 30 Hz（现状 33 ms），有 in-flight 守卫 | 已实现 |

### 规格 C · 四段可直接抄的代码骨架

```rust
// C1 · 停放后挂起（crates/desktop/src/app/radio_view.rs::park_radio_webview）
// 前提：IsVisible 必须已经是 FALSE，否则 TrySuspend 返回 ERROR_INVALID_STATE。
fn park_radio_webview<C: AppContext>(&self, cx: &mut C) {
    if let Some(view) = &self.radio_webview {
        view.update(cx, |v, _| {
            v.hide();                       // IsVisible = FALSE
            let _ = v.set_bounds(/* -8192, 0x0 */);
        });
        // 新增：挂起渲染进程（暂停脚本定时器与动画，释放内存）
        if let Some(wv3) = query_core_webview2_3(view) {   // 见「待核实」：lb-wry 是否暴露 controller
            let _ = wv3.TrySuspend(/* handler: 记录 isSuccessful / errorCode 到 perf trace */);
        }
        self.record_perf_radio_webview("park_suspend");
    }
}
// 重现路径不需要 Resume：变为可见会自动恢复；但 send_radio() 注入脚本前要先看 IsSuspended，
// 否则会把刚挂起的进程叫醒（发现 3 ⑤）。
```

```ts
// C2 · 调速器滞回（web/src/radio/engine.ts::stepPerformanceGovernor）
private lastDowngradeAt = 0;
private static readonly UPGRADE_COOLDOWN_MS = 10_000;   // 降档后 10s 内不许升档
private static readonly UPGRADE_STREAK = 240;           // 原来 90 → 240 帧（4s@60Hz）

// 升档：回到阶梯值而不是 +0.1
if (this.fastStreak >= UPGRADE_STREAK
    && this.renderScale < 1.0
    && performance.now() - this.lastDowngradeAt > UPGRADE_COOLDOWN_MS) {
  const idx = RENDER_SCALE_STEPS.findIndex(s => s > this.renderScale + 0.01);
  this.renderScale = idx === -1 ? 1.0 : RENDER_SCALE_STEPS[idx];
  this.fastStreak = 0;
  this.applyImmediateResize(/* … */);
}
// 降档：记录时间戳
this.lastDowngradeAt = performance.now();
```

```ts
// C3 · GPU 计时查询（替换 fence 延迟做调速器输入；fence 只留作背压）
private gpuMsQuery: WebGLQuery | null = null;
private beginGpuTimer() {
  const ext = this.gl.getExtension('EXT_disjoint_timer_query_webgl2');
  if (!ext) return;                       // 不可用就继续用 fence
  if (this.gpuMsQuery) return;            // 上一帧结果还没取，不叠加
  this.gpuMsQuery = this.gl.createQuery();
  this.gl.beginQuery(ext.TIME_ELAPSED_EXT, this.gpuMsQuery);
}
private endGpuTimer() { /* renderFrame 末尾 */ this.gl.endQuery(ext.TIME_ELAPSED_EXT); }
private pollGpuTimer() {                  // 每帧调用一次，不阻塞
  const q = this.gpuMsQuery; if (!q) return;
  const available = this.gl.getQueryParameter(q, this.gl.QUERY_RESULT_AVAILABLE);
  const disjoint = this.gl.getParameter(ext.GPU_DISJOINT_EXT);
  if (!available && !disjoint) return;
  if (available && !disjoint) {
    const ns = this.gl.getQueryParameter(q, this.gl.QUERY_RESULT);   // 纳秒
    this.gpuMsEwma = this.gpuMsEwma * (1 - A) + (ns / 1e6) * A;
  }
  this.gl.deleteQuery(q); this.gpuMsQuery = null;
}
```

```ts
// C4 · 滚动回调只读 + 收口（web/src/reader.ts）
container.addEventListener('scroll', () => {
  if (relocating || anchorPinActive) return;
  // 1) 事件里只做记账，不读布局
  if (!isProgEcho) { userScrollSeq++; if (pillOpen || !echo.hidden) hideEcho(); }
  scheduleMarginMarkersSync();     // 已有 rAF 合并
  scheduleScrollSettleCapture();   // 320ms 收口
}, { passive: true });
// 2) 把锚点捕获搬进 settle：
function scheduleScrollSettleCapture() {
  clearTimeout(scrollSettleTimer);
  scrollSettleTimer = setTimeout(() => {
    captureStableAnchorFromViewport();   // 从这里搬进来：一次读布局 + 一次 CFI
    void captureLocation();
  }, 320);
}
// 3) manager.counter()：用户正在滚动时直接 return，避免读写混合
manager.counter = function (bounds) {
  if (mode === 'paginated') return;
  if (userScrollingRecently()) return;   // 新增
  /* 原有逻辑 */
};
```

```ts
// C5 · 听书状态条幂等（web/src/reader.ts::showTtsBar）
function showTtsBar() {
  if (!ttsBar) return;
  if (ttsBarVisible && !ttsBar.hidden) return;   // 新增：已可见就不再申请帧
  /* 原有逻辑 */
}
```

### 规格 D · 测量脚本（建议落 `web/tools/frames.mjs` + `target/` 产物）

1. **原生**：`GLOW_PERF_TRACE_FILE=<jsonl>` 跑 30 秒（静止 10 s → 滚动 10 s → 电台播放 10 s），统计 `render` / `motion_frame_request` / `wakeup` / `radio_webview` 四类事件；输出「每 100 ms 的 render 计数直方图」。
2. **正文 WebView**：CDP `Performance.enable` → 每 100 ms `Performance.getMetrics` 采样 `LayoutCount` / `RecalcStyleCount` / `LayoutDuration` / `RecalcStyleDuration` / `ScriptDuration` / `TaskDuration`；静止段要求前两项增量为 0。
3. **电台 WebView**：读 `getDebugSnapshot()` 的 `rafCount` / `renderScale` / `gpuFrameMs` / `rendererString` / `softwareGl` / `videoFramesPresented`；加采样 `TIME_ELAPSED`（若扩展可用）。
4. **合成器**：`Tracing.start`（`cc` / `gpu` / `viz` / `blink.user_timing`）录 10 秒，统计 `BeginFrame` 数与 `hasDamage`；**类别名与事件名待核实**。
5. **电池 / 发热**（本轮无一手来源，**待核实**）：Windows 侧可用 `powercfg /batteryreport` 与任务管理器的「GPU 引擎」列做 A/B；基线场景建议固定为「电台前台播放 30 分钟，屏幕亮度 50%，同一首曲子」。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---:|---|---|---|---|---|---|---|
| 1 | **停放即挂起（Park → Suspend）** | 停放后立刻 `TrySuspend`，让渲染进程真正睡着 | `crates/desktop/src/app/radio_view.rs::park_radio_webview()`、`platform.rs`（取 controller）、正文 WebView 的 `hide()` 路径 | 中（可能需新依赖 `webview2-com`，须先立项） | 挂起期间注入脚本会把它叫醒；`Navigate` 会自动恢复 → 需 `IsSuspended` 守卫 | **否**（§6.1「隐藏并停放或卸载子视图」本就是这个意思） | 强（MS Learn 原文） |
| 2 | **调速器滞回 + GPU 计时查询** | 消除锯齿振荡，用 `TIME_ELAPSED` 代替 fence 延迟 | `web/src/radio/engine.ts`（`stepPerformanceGovernor` / `gpuBusy`） | 小～中 | 扩展在 WebView2 上可能不可用 → 必须保留 fence 作回退；`GPU_DISJOINT` 要处理 | **否** | 中强（Khronos 规范 + 读码） |
| 3 | **阅读面「零帧」三修** | 状态条幂等、滚动只读 + 收口、字体协议回 304 | `web/src/reader.ts`（`showTtsBar` / scroll 监听 / `manager.counter`）、`crates/desktop/src/platform.rs`（`reader_builder` 字体分支） | 小 | 锚点捕获时机变化可能影响「重排后回到同一句」→ 必须跑既有 `restore` 回归 | **否** | 强（读码） |
| 4 | **玻璃成本封顶** | 同时启用 SVG 色散的表面 ≤ 2（词卡 + 调频带），其余只 `blur`；并把「每帧玻璃重算」纳入帧预算 | `web/src/radio/radio.css` + `glass.ts`（未读） | 中 | 观感变化（顶栏胶囊失去色散）→ **需裁决** | **需修订 §6.2**（现写「歌词、调频带和控制台用玻璃表面」+ 色散滤镜链） | 中（读码 + 推断，未实测） |
| 5 | **0 FPS 自查清单进验收 + 正文帧探针** | 把规格 A 的 20 项写成脚本化门禁，正文页补 `__glowFrames` 只读探针 | `web/tools/`、`web/src/reader.ts`（`__glowDebug` 旁）、`docs/DESIGN_REVIEW.md` §4 | 小 | 探针本身不得产帧（只在被调用时读计数器） | **否**（§6.3 已要求「不能以计数器代替实际帧」，本项是补「怎么量」） | 强（读码 + 规格原文） |

---

## 与现有实现的差距（路径 + 函数；`read` 工具不给行号，故不给 `file:line`）

| 差距 | 证据（路径 :: 定位） | 严重度 | 建议 |
|---|---|---|---|
| 停放只隐藏不挂起 | `crates/desktop/src/app/radio_view.rs::park_radio_webview()`（`v.hide()` + `set_bounds(-8192, 0×0)`，无 `TrySuspend`） | 高 | 候选 1 |
| 停放期间仍可注入脚本 | `radio_view.rs::send_radio()` 无条件 `evaluate_script` | 中 | 加 `IsSuspended` 守卫 |
| 调速器锯齿振荡 | `web/src/radio/engine.ts::stepPerformanceGovernor()`（升档 `fastStreak >= 90`、`+0.1`；降档后 `fastStreak = 0` 但无冷却记忆） | 高 | 规格 C2 |
| 换档代价未计入 | `engine.ts::applyImmediateResize()` → `rebuildFramebuffers()`（删建 6 张纹理 / FBO + `generateMipmap` + `blitFramebuffer` + 一次 `renderFrame(0)`） | 中 | 与候选 2 一起 |
| GPU 时间度量被帧间隔量化 | `engine.ts::gpuBusy()` / `markGpuFrame()` | 中 | 规格 C3 |
| 舞台 DPR 上限仍是 2 | `engine.ts::applyImmediateResize()` / `resize()`（`Math.max(1, Math.min(2, dpr))`） | 中 | 降到 1.5（R07 已建议） |
| backdrop 全分辨率 + 每帧 mipmap | `engine.ts::rebuildFramebuffers()`（`LINEAR_MIPMAP_LINEAR` 全尺寸）+ `renderFrame()` Pass 1 末尾 `generateMipmap` | 中 | 半分辨率 |
| 7 个表面全挂 `backdrop-filter`，色散含 SVG 位移滤镜 | `web/src/radio/radio.css`（`#lyric-card / #right-toolbar / #fm-ribbon / .top-btn / #pure-glow-pill / #entry-ritual-hint / .glass-popover`） | 中 | 候选 4 |
| 听书状态条每秒一帧 | `web/src/reader.ts::showTtsBar()` | 高 | 规格 C5 |
| 状态同步无条件重写 DOM + rAF | `web/src/radio/ui.ts::syncState()` | 中 | dirty check |
| 滚动回调同步读布局 + 二分 CFI | `web/src/reader.ts`（scroll 监听 → `captureStableAnchorFromViewport()` → `firstVisibleTextAnchorInView()`）；`manager.counter()` | 高 | 规格 C4 |
| 字体协议不回 304、每次重算 SHA-256 | `crates/desktop/src/platform.rs::reader_builder()`（`no-cache` + ETag，状态恒 200） | 高 | 读 `If-None-Match` 回 304；ETag 进程内缓存 |
| 原生降级舞台复刻特效（64 条路径 + 大半径模糊） | `crates/desktop/src/prism.rs::radio_vinyl_underlay_canvas()` / `radio_ambient_room_canvas()` | 中 | 低配降档或按 §6.2 退静态（**需裁决**） |
| 遥测 33 ms 的 `window.update` 是否触发重绘 | `radio_view.rs::ensure_radio_telemetry_loop()` | 待核实 | 用 `perf_render_count` 实测 |
| 正文页没有帧探针 | `web/src/reader.ts::__glowDebug()`（无 raf / layout 计数） | 中 | 候选 5 |
| 依赖里带弹簧动画 API | `gpui-kit 0.9.0` 暴露 `SpringAnimation` / `SpringAnimationElement` | 低 | 加 `Spring` 零命中门禁 |
| `preserveDrawingBuffer: true` 常开 | `engine.ts::createRadioRenderer()`（注释说明为验证探针保留） | 低 | 改为仅 dev 开关 |

---

## 矛盾与缺口

**矛盾 / 冲突**

1. **DESIGN §6.2「再失败由 GPUI 提供静态可操作电台，不复刻特效」 vs `prism.rs` 的动态降级舞台**（发现 17）。当前实现复刻了呼吸灯、64 条频谱、旋转唱片。需主会话裁决：保留（并给低配降档）还是按规格退静态。
2. **DESIGN §6.3「静止态严格 0 FPS」 vs 电台暂停时的慢呼吸例外**——本轮读码确认例外实现与规格一致（`AMBIENT_IDLE_MIN_INTERVAL_MS = 50` / `AMBIENT_IDLE_TIME_SCALE = 0.45`），**不是矛盾**；但「唯一例外」的边界（Canvas2D 回退是否同样）本轮未读 `fallback2d.ts`，**待核实**。
3. **R07 把 `6082061477347328` 当成第二条 feature** vs Chrome Platform Status API 的 `total_count: 1`（发现 6）。以 API 为准。
4. **「WebGL 上下文创建会直接失败」的概括 vs Windows stage 的实际口径**（发现 7）：无 GPU / blocklist 机器仍用 SwiftShader。R07 的 P0-4「不要用 `--enable-unsafe-swiftshader` 兜底」结论不变，但风险模型要改：**不是「无 GPU 机器拿不到 WebGL2」，而是「无 GPU 机器会拿到一个更慢的 SwiftShader/WARP」**。
5. **`text-wrap: pretty` 被 §2.4 定为正文默认** vs Chrome 官方「beauty over speed」定位（发现 10）。需实测再裁决。

**缺口 / 待核实**

- **lb-wry 0.53.3 是否暴露 `ICoreWebView2Controller`**（docs.rs 构建失败）→ 决定候选 1 是否需要新依赖。
- **`EXT_disjoint_timer_query_webgl2` 在 WebView2 Evergreen 上的可用性**（规范存在，运行时可用性未核实）。
- **WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串**（R07 同一缺口，本轮无新证据）。
- **CDP `Tracing` 类别名 / `BeginFrame` 事件字段 / LoAF 字段**（全部 404 或 JS 渲染）。
- **GPUI 是否把 `window.update` 当作重绘请求**；gpui 的 damage tracking 语义（`cx.notify()` 之外是否还有隐式脏标记）。
- **GPUI 的 hover 样式是否在指针移动时触发重绘**（清单第 5 项）。
- **WebView2 `IsVisible=false` 是否让页面 `document.hidden === true`**（本项目靠 `set_active(false)` 兜底，但语义未核实）。
- **`fallback2d.ts` 的暂停语义是否已与 WebGL2 对齐**（§6.3 v2.5 ⑤ 声称已对齐，本轮未读该文件）。
- **电池 / 发热的量化方法**（本轮无一手来源）。
- **2026 下半年–2027 初的 WebView2 / Chromium 变更**：本轮抓到的页面时间戳最晚为 2026-02-10（Chrome Platform Status 的 `updated` 字段），**无 2026 下半年证据**。round3 R08 记的「WebView2 Evergreen 159.0.4402.55（2026-12-15）」在本轮**无法用任何一手来源证实**（Learn 参考页的 `updated_at` 为 2025-11-03，我看到的「Other Supported Versions」片段最新到 `1.0.1340.42`，且该列表被截断）→ **该版本号与由它推导的能力结论（`timeline-scope` / `focusgroup` / Anchor Positioning 可用性）应重新核实**。
- 本轮**未使用 `source_check`**（无检索后端），所有外部结论都是「读原文」级别，不等于交叉验证。

---

## 来源清单

**保留 · 官方文档 / 规范**

- [ICoreWebView2Controller（Microsoft Learn，view=webview2-1.0.3537.50）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller?view=webview2-1.0.3537.50) — `IsVisible` 语义、子窗口收不到最小化消息、隐藏的 CPU/内存收益
- [ICoreWebView2_3（Microsoft Learn）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_3?view=webview2-1.0.3537.50) — `TrySuspend` / `Resume` / `IsSuspended` 的完整语义与前置条件（本轮最重要来源）
- [ICoreWebView2_2（Microsoft Learn）](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_2?view=webview2-1.0.3537.50) — 确认 `TrySuspend` **不在** `_2` 上（避免落错接口）
- [Chrome Platform Status API：`Remove SwiftShader fallback`](https://chromestatus.com/api/v0/features?q=swiftshader) — milestone 139、`accurate_as_of 2025-07-09`、`updated 2026-02-10`、Windows 口径、`webview_first: null`
- [Khronos WebGL `EXT_disjoint_timer_query_webgl2`（registry，Rev 4，2023-06-01）](https://registry.khronos.org/webgl/extensions/EXT_disjoint_timer_query_webgl2/) — `TIME_ELAPSED_EXT` / `GPU_DISJOINT_EXT` 与「结果只在特定时刻可用」
- [CSS `text-wrap: pretty`（Chrome for Developers）](https://developer.chrome.com/blog/css-text-wrap-pretty) — 「for beauty over speed」
- [docs.rs `gpui-kit` 0.9.0 索引](https://docs.rs/gpui-kit/0.9.0/gpui_kit/) — 暴露 `Animation` / `SpringAnimation` 等类型
- `DESIGN.md` §6.1–§6.3（v2.4 + v2.5 就地修订）— 0 FPS 与暂停呼吸的规格原文、验收口径
- `docs/PERFORMANCE_OPEN_SWITCH.md`（2026-12-17）— 已有性能基线与 trace 事件名
- `docs/research/round3/R07-webgl-ambient-shaders.md` — 本轮基线（P0 已落地）

**保留 · 本仓库一手源码（只读）**

- `web/src/radio/engine.ts`（全文）— 调速器、fence、UBO、renderFrame、上下文恢复
- `web/src/radio/ui.ts`（前 900 行）— 时钟 / 顶栏空闲 / 歌词去抖 / `syncState` / 字体预热
- `web/src/radio/radio.css`（全文）— 玻璃滤镜链、无无限动画
- `web/src/reader.ts`（1–691、2100–2500、2650–3100、3400–3992）— 脉冲、滚动、锚点、状态条、ResizeObserver
- `web/src/reader.css`（全文）— 动效令牌、滚动驱动环境光
- `crates/desktop/src/app/mod.rs`（1–140、3400–4400、4400–4875）— `render()`、`next_deadline_wakeup()`、`is_window_foreground_visible()`
- `crates/desktop/src/app/radio_view.rs`（1–1000）— 停放、遥测、状态同步、`step_radio_motion`
- `crates/desktop/src/app/prewarm.rs`（1–120）— 预热门控
- `crates/desktop/src/platform.rs`（全文）— 两个 WebView 的构建、字体协议
- `crates/desktop/src/prism.rs`（1–1345）— `MotionEngine`、原生降级舞台
- `crates/desktop/Cargo.toml` — `gpui-kit =0.9.0`、`wry = lb-wry 0.53.3`

**拒绝 / 未采用**

- `https://raw.githubusercontent.com/chromium/chromium/main/ui/base/win/visibility_hints.h`、`.../occlusion/occlusion_tracker.h` — 404，无法取得 Chromium 的 Windows 遮挡实现原文
- `https://chromedevtools.github.io/devtools-protocol/tot/Performance/` — JS 渲染，抽取失败
- `https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/tot/Performance.json` — 404
- `https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Long_animation_frame_tracing`、`.../EXT_disjoint_timer_query_webgl2` — 404
- `https://web.dev/articles/long-animation-frames`、`https://developer.chrome.com/blog/long-animation-frames` — 404
- `https://docs.rs/lb-wry/0.53.3/lb_wry/` — docs.rs 构建失败
- `web_search`（Exa 429 / tavily 无 key）与 `source_check` — 本轮全程不可用，未产出任何来源
