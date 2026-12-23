# R17 · 动效与微交互：可落地的代码级规格（第四轮增量）

> 检索时间：2026-12（本轮）。定位：第三轮 `docs/research/round3/R09-motion-micro-interaction.md` 已给出曲线/时长令牌表、Carbon/M3/HIG 依据、CDP `Performance.getMetrics` 与 `HeadlessExperimental.beginFrame` 验收法。本轮**只补 R09 没写、且已在本仓库代码里被推翻或仍缺失的部分**：
> ① 用 **Chromium 主干源码**逐字确认「哪些属性真的能在合成线程上跑」，并据此修正 R09 与任务书里关于 `clip-path` 的乐观假设；
> ② 用 **gpui-pre 0.3.11 源码**（项目实际依赖 `gpui-kit =0.9.0`）核实 GPUI 动画/弹簧 API 的**真实字段与停帧条件**，并更正 R09 的一处字段错误；
> ③ 核实 **WebView2 Runtime 159 / Edge 159** 的基线能力（结论：159 没有任何新动效能力）；
> ④ 补 **CDP `LayerTree.paintCount` / `Animation.setPlaybackRate` / `seekAnimations`** 三条 R09 没有的取证通道，并更正「CDP 能告诉你为什么没合成」这一不存在的接口；
> ⑤ 12 张**新的**动效实现卡片（不重复 R09 的 M1–M12）。
>
> 证据类型：**[官方文档]** ｜ **[一手源码]** ｜ **[评测]** ｜ **[社区反馈]** ｜ **[推断]**（我的推导）｜ **[自算]**（我的数值核对）。置信度：高/中/低。
>
> **检索限制（如实记录）**：`web_search` 的 Exa provider 在本轮**大部分查询返回 HTTP 429**（免费额度限流），tavily provider 报「API key not found」。成功返回的只有 2 次（WebView2 release notes 索引、clip-path 合成 / VT-in-iframe 两条）。**`source_check` 本轮未使用**：所有决策关键结论都改为直接 fetch 一手源逐字核对（Chromium 源码两处、gpui-pre 源码两处、devtools-protocol JSON、Microsoft Learn 两页、web.dev、CSSWG 草案）。**本轮无第三方交叉验证**，也**没有任何评测/社区反馈级证据**。本地仓库只读浏览了 `web/src/reader.css`（全文）、`web/src/index.html`（全文）、`web/src/reader.ts`（第 1–240、900–1099 行）、`crates/desktop/src/main.rs`（全文）、两个 `Cargo.toml`。**本轮工具集没有 grep/ls**，`reader.ts` 其余 3000+ 行未读，凡涉及未读区间的结论一律标「待核实」；CSS/HTML 无法给出行号，差距表按**选择器**定位。

## 摘要（可执行）

1. **先修三个「已经写错」的 CSS 声明（零风险、纯 CSS、今天就能做）**：`.margin-mark::before` 的 `transition` 只声明了 `inline-size`（布局属性、且 hover 早已改成 `transform: scaleX(1.4)`）→ **色标悬停现在是瞬时跳变，而那条 `inline-size` transition 是死代码**；`.zen-btn` / `.pill-action` / `.hl-dot::before` 的 hover/active 全部使用 **`ease` 关键字 + `background-color` / `border-color` / `box-shadow`**（不在三条曲线内，且是 paint 属性、每帧主线程重绘）；`#warm-filter` 的 `transition` 只写在基础态且是 **180ms**（超 140ms 进入令牌，退出也没有 100ms）。
2. **`clip-path` 动画不是「免费」的**：Chromium 主干 `compositor_animations.cc` 里 `clip-path` 属于「native paint worklet」一路，合成器只驱动一个 0→1 的进度浮点，clip-path 图像仍要按进度生成（源码原话把它们叫 *raster-inducing properties*）；而且**默认一个动画只允许一个属性上合成线程**，所以「clip-path 擦除 + opacity 淡入」写在同一个 `animation` 里会整体退回主线程。结论：**clip-path 擦除必须单独成一个动画**，并且要先在目标 WebView2 上实测是否真的被合成（159 是否含 `CompositeClipPathAnimation` 本轮未能核实）。
3. **GPUI 侧的硬事实（推翻两条常见假设）**：① `Animation` 结构体**没有 `steps` 字段**（R09 写错了），只有 `duration / oneshot / synced / easing / max_fps`；② **GPUI 没有「只合成」的概念**——`AnimationElement::request_layout` 每帧都对子树重新 `request_layout` 并由 animator 重建元素，所以「只动 transform/opacity」在原生侧不是性能保证，**真正的规则是「只给一个空节点加动画」**。好消息是 oneshot 播完（`delta > 1.0`）与弹簧 `is_settled` 都会**不再调用 `window.request_animation_frame()`**，静止态 0 FPS 是白送的。
4. **要跟 CSS 三条曲线逐字一致，原生侧必须自己写贝塞尔求值**：gpui-pre 的 `easing` 模块只有 `linear / quadratic / ease_in_out / ease_out_quint() / bounce() / pulsating_between()`，**没有 cubic-bezier 助手**。本轮给出可直接粘贴的 `cubic_bezier()` 闭包与弹簧参数表（ζ=0.9 时 `c = 2ζ√(km)`，k=700/m=1 → **c=47.6**）。
5. **View Transitions 仍不接入，但理由要更新**：Chrome 127 起主帧与同源 iframe 可以并发 same-document VT（blink-dev PSA，2024-05-27），所以「iframe 不支持」这个旧理由已不成立；不接入的真正理由是**过渡期间真实 DOM 停止绘制、整章正文被快照替换**，与 DESIGN §7.2「排版零闪白、逐帧无空白」冲突。降级路径不是 VT，而是卡片 2 的 clip-path 擦除。

## 关键发现

### A. WebView2 / Edge 159 基线

1. **当前 Evergreen 运行时是 159**：WebView2 Runtime `159.0.4402.55`，发布日期 **2026-12-15**；前几个版本为 158（2026-11-21）、157（2026-11-06）、156（2026-10-23）、155（2026-10-12）、154（2026-09-28）、153（2026-09-11）、152（2026-08-28）、151（2026-08-03）；预览通道为 160。来源：[Release notes for the WebView2 Runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/)。**[官方文档] 高**
2. **Edge 159 的 web platform 更新里没有任何动效/动画能力**：CSS 侧只有 `AccentColor`/`AccentColorText` 跟随 `accent-color`、computed `background-*` 保留 layer 数量、单轴滚动容器的 scroll snap、`CSSImportRule.styleSheet` 可为 `null`；Web APIs 侧是 Sanitizer、prerender 跨源 iframe、Media Session、WebTransport 等。来源：[Microsoft Edge 159 web platform release notes (Dec. 10, 2026)](https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/159)。**[官方文档] 高**
   - **[推断]** 这意味着本轮所有「能力是否可用」的判断都必须回到 **Chromium 基线版本**（159），不能指望 159 带来新动效能力；任何依赖 Chromium main（文件内注释显示 main 已到 M161/M162）才 stable 的特性都必须实测。
3. **Runtime 159 有两条 breaking change，与动效无关但与发布有关**：移除 `msAbydosHandwritingAttr` 浏览器参数；**app 自管 Fixed Version 运行时必须配置 ACL**（`icacls "{path}" /grant *S-1-15-2-2:(OI)(CI)(RX)` 与 `*S-1-15-2-1:(OI)(CI)(RX)`），Evergreen 无需动作。来源：[Runtime 159.0.4402.55](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/159)。**[官方文档] 高** → **项目用的是 Evergreen 还是 Fixed Version：本轮未核实（待核实）**；若是 Fixed Version，升级到 159 需要改安装器。
4. **项目已在 Chromium 159 上实测过定位脉冲**：`web/src/reader.ts`（第 121–240 行区间）注释原话——「Chromium 159 does not animate `::highlight()` (no animation object is created for it), and animating an inherited custom property on `<html>` recalculated the whole chapter document on every frame (**210 style recalcs per pulse, measured**)」，因此现状改为 4 级离散 alpha 台阶。**[一手源码] 高** → R09 的 M2（改造脉冲）**已被实现**（离散台阶版），本轮不再重复建议，只在卡片里引用其量化方法。

### B. Chromium 合成器：哪些属性真的能上合成线程（源码逐字）

5. **可合成属性白名单（`kCompositableProperties`）只有 9 个**，源码原文：
   `kBackdropFilter, kFilter, kOpacity, kRotate, kScale, kTransform, kTranslate`，加上注释为「The following are native paint worklet properties and compositor support hinges on having a corresponding paint image generator.」的 `kBackgroundColor, kClipPath`。来源：[`third_party/blink/renderer/core/animation/compositor_animations.cc`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/animation/compositor_animations.cc)。**[一手源码] 高**
   - **[推断]** `stroke-dashoffset`、`box-shadow`、`background-color`（走普通路径时）、`border-color`、`inline-size`、`color` 都**不在**白名单里 → 它们的动画是主线程 style+paint（`stroke-dashoffset`/`box-shadow`/`color` 不触发布局，但仍每帧重绘）。
6. **`clip-path` 的合成路径是「native paint worklet + paint image generator」**：源码在 `case CSSPropertyID::kClipPath` 里要求 `HasDeferredCompositingReason(deferred_compositing_reasons, kClipPathPaintWorklet)` 且 `DCHECK(RuntimeEnabledFeatures::CompositeClipPathAnimationEnabled())`，随后取 `GetClipPathPaintImageGenerator()`；拿不到 generator 就 `DefaultToUnsupportedProperty`。合成曲线由 `AddKeyframesForPaintWorkletAnimation()` 固定为 0→1 的 float 关键帧（**关键帧值本身不进合成器，只进进度**）。`CompositedPropertyRequiresSnapshot()` 对 `kClipPath` / `kBackgroundColor` 返回 `false`。同一文件把这一类称为 *raster-inducing properties*（见 `CompositorElementIdNamespaceForProperty` 里的 TODO 注释）。**[一手源码] 高**
   - **[推断]** 因此 `clip-path` 动画的收益是「主线程不做 style/layout」，代价是「每帧仍要生成 clip-path 图像」。它比 `transform`/`opacity` 贵，但比改几何便宜；预算上应按「paint 级」而不是「合成级」对待。
7. **`CompositeClipPathAnimation` 在 Chromium main 是 `status: "stable", public: true`**；同文件另有 `CompositeBackgroundColorAsDeferredProperty`（`depends_on: ["TrackAnimatedSources"]`，注释：把 background-color 动画改成 deferred property 而非 native paint worklet）。来源：[`runtime_enabled_features.json5`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/platform/runtime_enabled_features.json5)。**[一手源码] 中高**（对 main 成立；**该 feature 进入哪个里程碑、Edge 159 是否已含，本轮未能核实**）
8. **默认「一个动画只允许一个属性上合成线程」**：`HasDeferredCompositingReason()` 原文——「By default, only a single property can be animated on the compositor thread within a single animation.」（除非 `RuntimeEnabledFeatures::ConcurrentNativePaintWorkletsEnabled()`）。**[一手源码] 高**
   - **[推断]** 直接后果：**`clip-path` 擦除与 `opacity` 淡入必须拆成两个动画**（可以挂在同一元素的两个不同 `animation` 上，或挂在一个元素的 clip-path + 另一个子元素的 opacity）。写在一个 `animation: wipe 160ms, fade 140ms` 里没问题（那是两个动画），但写成一个 `@keyframes` 同时改两个属性就会整条退回主线程。
9. **会导致「整条动画不可合成」的其余条件（全部来自同一文件）**：关键帧 `composite` 不是 replace（`kEffectHasNonReplaceCompositeMode`）；`iterationComposite` 不是 replace；同一元素上已有另一条影响同一可合成属性的动画（`HasIncompatibleAnimations` → `kTargetHasIncompatibleAnimations`）；元素子树有 `will-change: contents`（`kTargetHasInvalidCompositingState`）；SVG 元素存在 SMIL 动画、或位于 SVG resource container 内、或有 independent transform property / additional transform / `effective zoom ≠ 1`（`kSVGTargetHasIndependentTransformProperty`、`kTransformRelatedPropertyCannotBeAcceleratedOnTarget`）；`filter` 含 reference filter；`backdrop-filter` 含 reference filter；时间参数无法转换（`kEffectHasUnsupportedTimingParameters`，含非有限 playbackRate、时间值超出 `kMaxCompositorTimeSeconds`）；以及 `document.ShouldForceReduceMotion()` 为真时直接 `kAcceleratedAnimationsDisabled`。**[一手源码] 高**
   - **[推断]** 对本项目最实用的两条：① **减动模式下合成动画被整体关闭**，所以减动降级不能依赖「合成器会自己处理」，必须由 CSS 显式关掉；② 划线 SVG 覆盖层若与 SMIL 或 `<use>` 混用会掉出合成路径。
10. **运行中的动画自带 `will-change` 语义**：`AnimationImpliesWillChange`（`status: "stable"`，注释：「A current animation acts as if will-change includes the animated property.」）。**[一手源码] 高**；web.dev 同向建议——`will-change` 只在出现图形问题后再加，且应在变化停止后移除。来源：[web.dev — Animations guide](https://web.dev/articles/animations-guide)。**[官方文档] 高**
    - **[推断]** 现状 CSS 里已经**没有** `will-change`（R09 记录的 `#ambient-light.is-breathing{will-change:transform}` 已被删除），这是对的，**不要加回来**。
11. **最后一个关键帧的 easing 被忽略**：`AddKeyframesToCurve()` 原文——「Ignore timing function of last frame.」→ `animation-timing-function` 写在 `@keyframes` 的 `100%` 上无效。**[一手源码] 高**（对写多段关键帧的卡片 1 有直接影响）
12. **两个 2026 年的新动画 API 在 Chromium main 已 stable，但在 159 的状态未核实**：`AnimationTrigger`（`status: "stable"`, `implied_by: ["EventTrigger","TimelineTrigger"]`）、`TimelineTrigger`（stable）、`CompositorTimelineTrigger`（stable）、`CompositorEventTrigger`（**无 status = 默认关闭**）、`AnimationProgressAPI`（stable，chromestatus 5083257285378048）。**[一手源码] 中高**
    - 规范侧：`animation-trigger` 已从 CSS Animations 2 **移到新规范 `animation-triggers-1`**（CSS Animations 2 的变更记录里写明「Moved the animation-trigger property to a new spec, animation-triggers-1 (PR 13571)」）。新规范定义了 `trigger-scope`、`timeline-trigger`（含 `-name` / `-source` / `-activation-range` / `-active-range` / `-range`）、`event-trigger`、`animation-trigger`（值形如 `<dashed-ident> <animation-action>+`，`animation-action` 至少含 `play`，变更记录里另有 `play-once`）。来源：[CSS Animations Module Level 2（Editor Draft）](https://drafts.csswg.org/css-animations-2/#triggers)、[Animation Triggers（Editor Draft）](https://drafts.csswg.org/animation-triggers-1/)。**[官方文档·草案] 中**
    - **[推断]** 这是「微交互零 JS」的潜在未来形态（例如「元素进入视口 → 播一次 140ms 淡入」），但它是 **Editor Draft + 里程碑未知**。**本轮不建议接入**，只列为观察项；接入前必须用 `CSS.supports()` 在目标 WebView2 上探测，探测用的具体合法值需照 `animation-triggers-1` 现读（本轮未核实到可直接写进代码的示例）。

### C. GPUI（gpui-kit 0.9.0 → gpui-pre 0.3.11）真实 API

13. **`Animation` 的字段是 5 个，没有 `steps`**：`pub struct Animation { pub duration: Duration, pub oneshot: bool, pub synced: bool, pub easing: Rc<dyn Fn(f32) -> f32>, pub max_fps: Option<f32> }`。构造器 `Animation::new(duration)`（默认 oneshot + linear）、`.repeat()`、`.repeat_synced()`（相位锁定到 `cx.synced_animation_epoch`）、`.with_easing(f)`（「The output is not clamped, allowing physical easing functions such as springs to overshoot.」）、`.with_max_fps(f32)`（「Values that are not finite and positive are ignored.」）。来源：[gpui_kit::Animation 源码](https://docs.rs/gpui-pre/0.3.11/x86_64-unknown-linux-gnu/src/gpui/elements/animation.rs.html)。**[一手源码] 高** → **更正 R09**（R09 写有 `steps: Option<NonZeroUsize>`，该字段在此版本不存在；需要阶跃动画只能自己在 easing 闭包里做 `floor`）。
14. **内置 easing 只有 6 个，没有 cubic-bezier**：`mod easing` 导出 `linear`、`quadratic`、`ease_in_out`、`ease_out_quint() -> impl Fn(f32)->f32`、`bounce(easing)`、`pulsating_between(min,max)`。**[一手源码] 高**
    - **[推断]** `ease_out_quint()` 恰好等价于 Web 侧的 `--ease-out`（R09 已自算 `cubic-bezier(.22,1,.36,1) ≈ easeOutQuint`），所以**淡入类**可以直接用内置函数；**位移类 `--ease-move` 与退出类 `--ease-exit` 必须自己写贝塞尔**（见规格 §2）。
15. **动画元素每帧重新 layout + 重建元素**：`AnimationElement::request_layout()` 每帧执行 `(self.animator)(element, animation_ix, delta).into_any_element()` 后 `element.request_layout(window, cx)`；`SpringAnimationElement` 同理。**[一手源码] 高**
    - **[推断]** 这是本轮对原生侧最重要的一条：**GPUI 的动画没有合成层**，「只动 transform/opacity」在原生侧不能省掉 layout/paint，只能省掉「子树规模」。因此规则是：**把动画挂在一个没有子节点的空 `div` 上**，让它承担位移/宽度/透明度，真正耗时的内容作为兄弟节点放在外面，靠父层 `overflow_hidden()` 裁切。
16. **静止态是白送的，但判据是严格大于**：`AnimationElement` 里 `if delta > 1.0 { if oneshot { if animation_ix >= len-1 { done = true } ... } }`，随后 `if !done { ... window.request_animation_frame() }` → oneshot 播完后**不再请求帧**。`delta == 1.0` 的那一帧仍会再要一帧（下一帧 `delta > 1.0` 才停）。**[一手源码] 高**
17. **减动 = 静态渲染 + 不调度帧**：trait 文档原文——「Animations rendered through this trait automatically respect `App::reduce_motion`: when it is set, the element is rendered in a static state (the end state for oneshot animations, the start state for repeating ones) and **no animation frames are scheduled**.」源码里 `if cx.reduce_motion() { animation_ix = len-1; delta = if oneshot {1.0} else {0.0}; done = true }`。**[一手源码] 高** → 原生侧不需要另写「减动停帧」代码。
18. **`with_max_fps` 不走 rAF，而是定时器 + 整 view 重绘**：`max_fps` 分支起 `cx.background_executor().timer(1/max_fps)`，到点后 `cx.notify(window.current_view())`，并用 `delayed_frame_pending: Rc<Cell<bool>>` 防止叠加。**[一手源码] 高**
    - **[推断]** 也就是说 `with_max_fps(20)` 的代价是**每 50ms 重绘整个 view**，不是「只重绘那个元素」。用它做「电台暂停呼吸 ≤20fps」时要把 view 保持得很轻；而且它与 `repeat_synced()` 组合才稳定（源码测试里就是 `repeat_synced().with_max_fps(..)`）。
19. **弹簧是物理量不是阻尼比**：`SpringConfig { stiffness: k, damping: c, mass: m }`；`canonical() -> (ω0, ζ)`，其中 `ω0 = √(k/m)`、`ζ = c / (2√(km))`；另有 `step`（解析步进、帧率无关、保留速度）、`step_ramp`（目标匀速运动时的一阶保持）、`propagator(dt)`（精确状态转移矩阵）、`is_settled(state, target, epsilon)`（位移 ≤ ε 且速度 ≤ ε·ω0）、`settle_time(state, target, epsilon) -> Duration`（保守 settle 时间，无阻尼返回 `Duration::MAX`）。`DEFAULT_SPRING_EPSILON = 0.001`。来源：[gpui `spring.rs` 源码](https://docs.rs/gpui-pre/0.3.11/src/gpui/spring.rs.html)。**[一手源码] 高**
    - **[自算]** 要 ζ ≥ 0.9（本产品禁回弹）：`c = 2ζ√(k·m)`。k=700, m=1 → √700 = 26.4575 → **c = 47.62**；k=1400 → √1400 = 37.4166 → **c = 67.35**；k=300 → √300 = 17.3205 → **c = 31.18**。
20. **弹簧自带静止态**：`SpringAnimationElement::request_layout` 在 `is_settled` 为真时把状态吸附为 `{position: target, velocity: 0}` 并令 `done = true` → 不 `request_animation_frame()`。`SpringPlayback` 有 `Running / Paused / Stopped / Completed / Cancelled` 五态（`Completed` 直接吸附到 target，`Cancelled` 回到 initial）。`SpringAnimation::new(config).to(target).with_epsilon(e).playback(p).from(initial)`；**新挂载的弹簧从 target 开始，除非 `.from(initial)`**。**[一手源码] 高**
21. **多阶段动画有原生支持**：`AnimationPhase(pub f32)`（可越界）+ `interpolate / interpolate_clamped / interpolate_between(range, from, to) / interpolate_between_clamped`；`SpringTarget` 已实现 `f32 / Pixels / Rems / bool→AnimationPhase / AnimationPhase`；`Interpolate` 已实现 `f32 / Pixels / Rems / Rgba / Hsla`（Hsla 走最短色相路径）。**[一手源码] 高**
    - **[推断]** `AnimationPhase::interpolate_between(0.0..=1.0, …)` + `(1.0..=2.0, …)` 正好可以表达「进入 140ms 用 enter 曲线、退出 100ms 用 exit 曲线」的**不对称两段**，不需要两条 `Animation`（`with_animations` 也可以，但阶段坐标更省）。
22. **`sampled_easing(config, epsilon) -> (Duration, impl Fn(f32)->f32)`** 可以把弹簧变成时长型 easing（内部用 `settle_time` 定时长），但注释明确「Retargeting this duration-based form restarts the spring」。**[一手源码] 高** → **[推断]** 只适合一次性入场，不适合跟手；且它给出的时长由 settle_time 决定，**不是 140/100 令牌**，本项目不采用。
23. **项目已具备全部所需 API**：`crates/desktop/Cargo.toml` 依赖 `gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`；docs.rs 的 gpui-kit 0.9.0 索引列出 `Animation`、`AnimationElement`、`AnimationPhase`、`AnimationExt`（`with_animation` / `with_animations` / `with_spring`）。**[一手源码] 高** → R09 标「待核实」的「gpui-kit 0.9.0 是否暴露 `with_animation` / `App::reduce_motion`」**已核实为是**。**但项目代码里是否已经用过这些 API，本轮未核实**（`crates/desktop/src/app.rs` 未读）。

### D. 取证通道（R09 之外的补充与更正）

24. **`LayerTree.Layer.paintCount`** 存在，描述原文「Indicates how many time this layer has painted.」→ 静止态 0 FPS 与「动画期间是否重绘」的最直接机器证据。来源：[devtools-protocol `browser_protocol.json`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/json/browser_protocol.json)。**[一手源码] 高**
25. **`Animation.setPlaybackRate`**（「Sets the playback rate of the document timeline.」）与 **`Animation.seekAnimations`**（「Seek a set of animations to a particular time within each animation.」）都存在 → 可以把 140ms 的过渡放慢 20 倍逐帧截图，或直接 seek 到指定时刻取证。**[一手源码] 高**
26. **协议里没有 `compositorFailed`（更正）**：整个 `browser_protocol.json` 中 "compositor" 只出现 2 次，都在 `HeadlessExperimental.beginFrame` 的描述里。**[一手源码] 高** → **不存在「CDP 告诉你为什么这条动画没上合成线程」的接口**；判断是否合成只能靠 `Performance.getMetrics` 的 `RecalcStyleCount`/`LayoutCount` 在动画期间是否增长，以及 `LayerTree` 的 `paintCount`/层结构。

### E. View Transitions

27. **Chrome 127 起主帧与同源 iframe 可以并发 same-document VT**：blink-dev PSA（2024-05-27）原文——「Starting in Chrome M127 … Concurrent same-document View Transitions in a main frame and same-origin iframe will be available」。来源：[Web-Facing Change PSA: View Transitions in iframes](https://groups.google.com/a/chromium.org/g/blink-dev/c/VlAubz58zho)、[Chrome 127 beta](https://developer.chrome.com/blog/chrome-127-beta)。**[官方文档] 高**
28. **iframe 的快照包含块在规范里是专门议题**：`[css-view-transitions-1] What is the snapshot containing block for iframes?`（w3c/csswg-drafts#9786，已关闭）与 PR #10104「Clarify SCB for iframe」。**[一手源码·规范讨论] 中**
    - **[推断]** VT 的语义是「过渡期间真实 DOM 停止绘制、只画快照」，整章正文（含 iframe 内容）会被替换成两张位图并在过渡期间冻结。这与 DESIGN §7.2 的「排版零闪白、逐帧检查无空白」和 §6.3 的 0 FPS 目标直接冲突。**结论：仍不接入**（理由从「iframe 不支持」更新为「快照语义与阅读面冲突」）。若未来真要做整页级转场，应先在实机上量一次：过渡期间 iframe 内的滚动位置、`relocated` 事件、划线 SVG 是否被冻结。

## 可直接落地的规格

### 1. WebView2 / Chromium 159 能力核实表

| 能力 | 依据 | 在 159 的状态 | 置信度 | 验收方法 |
|---|---|---|---|---|
| `transform` / `opacity` / `filter` / `backdrop-filter` / `translate` / `scale` / `rotate` 合成动画 | `kCompositableProperties`（源码） | 可用（Chromium 111 起早已稳定） | 高 | 过渡期间 `ΔRecalcStyleCount = 0`、`ΔLayoutCount = 0` |
| `clip-path` 合成动画 | 源码：native paint worklet + `ClipPathPaintImageGenerator`；feature `CompositeClipPathAnimation` 在 main 为 stable | **待核实**（feature 的里程碑未知） | 中 | 跑一次 160ms `clip-path` 动画，看 `ΔRecalcStyleCount`；若 >0 视为未合成（退化为每帧 paint，无 layout） |
| `background-color` 合成动画 | 同上；另有 `CompositeBackgroundColorAsDeferredProperty`（依赖 `TrackAnimatedSources`） | **待核实** | 中 | 同上 |
| 同一动画里多个属性上合成线程 | 源码：默认只允许一个 | **不可**（除非 `ConcurrentNativePaintWorklets`） | 高 | 拆成两个 `animation` |
| 关键帧 `composite` / `iterationComposite` 非 replace | 源码 `kEffectHasNonReplaceCompositeMode` | 不可合成 | 高 | 一律用默认 replace |
| 同一元素上两条动画影响同一可合成属性 | 源码 `HasIncompatibleAnimations` | 不可合成 | 高 | 避免叠加 |
| 子树含 `will-change: contents` | 源码 `kTargetHasInvalidCompositingState` | 不可合成 | 高 | 全站禁用该值 |
| SVG 元素与 SMIL / resource container / `<use>` 附加变换 / `zoom≠1` 共存 | 源码 `CheckCanStartSVGElementOnCompositor` 等 | 不可合成 | 高 | 划线 SVG 覆盖层保持纯净 |
| 强制减动（`ShouldForceReduceMotion`） | 源码 `kAcceleratedAnimationsDisabled` | 合成动画整体关闭 | 高 | 减动降级必须由 CSS 显式写 |
| 运行中动画自带 `will-change` | `AnimationImpliesWillChange`（stable） | 生效 | 高 | **不要手写 `will-change`** |
| `@keyframes` 末帧 easing 被忽略 | 源码 `AddKeyframesToCurve` | 生效 | 高 | easing 写在 `animation` 简写或非末帧 |
| scroll-driven：`animation-timeline: scroll()` / `view()` / `timeline-scope` | 项目 CSS 已在用（`body{timeline-scope:--glow-scroll}` + `@supports` 兜底） | 可用（R09 已核 Chrome 115+） | 高 | 不滚动时 `LayerTree.paintCount` 不变 |
| LoAF（`long-animation-frame`） | R09 已核：基础 Chrome 123；`styleDuration`/`layoutDuration` 需 158 | 159 满足全部字段 | 高 | `PerformanceObserver` 观察 |
| View Transitions（同文档） | Chrome 111；主帧+同源 iframe 并发自 127 | 可用但**不采用** | 高 | 见发现 27/28 |
| View Transitions（跨文档 `@view-transition`） | Chrome 126 | 单文档应用不适用 | 高 | — |
| Animation Triggers（`animation-trigger` / `timeline-trigger` / `event-trigger` / `trigger-scope`） | Chromium main：`AnimationTrigger` / `TimelineTrigger` / `CompositorTimelineTrigger` stable，`CompositorEventTrigger` 默认关；规范为 Editor Draft | **待核实**（里程碑未知） | 中 | `CSS.supports()` 探测（合法值需照 `animation-triggers-1` 现读） |
| `AnimationProgressAPI` | main stable（chromestatus 5083257285378048） | **待核实** | 中 | `'progress' in Animation.prototype` 之类探测（本轮未核实具体 IDL） |
| `::highlight()` 动画 | 项目实测：Chromium 159 不为 `::highlight()` 创建动画对象 | **不可用** | 高 | 项目已改离散台阶 |
| SVG `stroke-dashoffset` 动画 | 不在 `kCompositableProperties` | 主线程 paint（非合成） | 高 | 改用卡片 9 的 clip-path 揭示 |
| `box-shadow` / `color` / `border-color` / `inline-size` 动画 | 不在白名单 | 主线程 paint（`inline-size` 还会 layout） | 高 | 全站禁用 |
| CDP `LayerTree.paintCount` / `Animation.setPlaybackRate` / `Animation.seekAnimations` | 协议 JSON | 可用 | 高 | 见 §4 |
| CDP `compositorFailed` | 协议 JSON 中不存在 | **不存在** | 高 | 不要依赖 |
| `HeadlessExperimental.beginFrame`（`hasDamage`） | R09 已核；限 headless shell + BeginFrameControl | 可用（R09 已给限制） | 高 | R09 §4 |

### 2. 原生侧曲线：与 CSS 逐字一致的 `cubic_bezier` 闭包

```rust
/// 与 CSS cubic-bezier(x1,y1,x2,y2) 逐值一致的求值（Newton-Raphson 4 次 + 二分兜底）。
/// 放在 crates/desktop 的一个 motion 模块里，Web 与原生共用同一组常量。
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 + 'static {
    move |x: f32| {
        if x <= 0.0 { return 0.0; }
        if x >= 1.0 { return 1.0; }
        let cx = 3.0 * x1; let bx = 3.0 * (x2 - x1) - cx; let ax = 1.0 - cx - bx;
        let cy = 3.0 * y1; let by = 3.0 * (y2 - y1) - cy; let ay = 1.0 - cy - by;
        let sample = |t: f32| ((ax * t + bx) * t + cx) * t;       // x(t)
        let slope  = |t: f32| (3.0 * ax * t + 2.0 * bx) * t + cx;  // dx/dt
        let mut t = x;
        for _ in 0..4 {
            let d = sample(t) - x;
            if d.abs() < 1e-5 { break; }
            let s = slope(t);
            if s.abs() < 1e-6 { break; }
            t -= d / s;
        }
        if !(0.0..=1.0).contains(&t) || (sample(t) - x).abs() > 1e-4 {
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            t = x;
            for _ in 0..24 {
                let v = sample(t);
                if (v - x).abs() < 1e-5 { break; }
                if v < x { lo = t } else { hi = t }
                t = (lo + hi) * 0.5;
            }
        }
        ((ay * t + by) * t + cy) * t
    }
}

/// DESIGN §6.3 v2.5 令牌表在 Rust 侧的对应常量（与 web/src/reader.css 的 --ease-* 同源）。
pub fn ease_enter() -> impl Fn(f32) -> f32 + 'static { cubic_bezier(0.22, 1.0, 0.36, 1.0) }
pub fn ease_move()  -> impl Fn(f32) -> f32 + 'static { cubic_bezier(0.20, 0.0, 0.38, 0.90) }
pub fn ease_exit()  -> impl Fn(f32) -> f32 + 'static { cubic_bezier(0.20, 0.0, 1.00, 0.90) }
```

> 淡入类也可以直接用 gpui-pre 内置的 `ease_out_quint()`（R09 已自算它等价于 `--ease-out`），但为「一处真源」建议统一走 `ease_enter()`。以上代码是**[推断]**（我写的实现，无上游对照实现可引）。

### 3. 原生侧弹簧参数表（ζ ≥ 0.9，禁回弹）

| 用途 | k | c | m | ζ（自算） | ε | 备注 |
|---|---|---|---|---|---|---|
| 跟手（FM 刻度盘、纸条拖动） | 700 | **47.6** | 1 | 0.90 | 0.5 px | `c = 2ζ√(k·m)`；ε 用 0.5px 避免长尾拖 0.001 的默认容差 |
| 快速吸附（松手回位） | 1400 | **67.4** | 1 | 0.90 | 0.5 px | 更快但仍无回弹 |
| 慢速面板 | 300 | **31.2** | 1 | 0.90 | 0.5 px | **本产品不采用**（面板入场一律走 `Animation` + 贝塞尔，不用弹簧） |
| 一次性入场/退出 | — | — | — | — | — | **禁用弹簧**：用 `Animation::new(160ms).with_easing(ease_move())` |

- 一律 `SpringPlayback::Running`；需要强制收尾时用 `SpringPlayback::Completed`（吸附到 target 并停帧）。
- 新挂载的弹簧从 target 开始，**要「从别处弹过来」必须 `.from(initial)`**。
- `sampled_easing()` 会给出由 `settle_time` 决定的时长，**不是 140/100 令牌** → 不采用。

### 4. 12 张动效实现卡片

> 每张：触发 / 视觉 / 时长·曲线 / 实现要点 / 减动降级 / 是否产生持续帧。**所有卡片都不新增常驻控件、不新增首屏项**。CSS 令牌沿用现状 `--ease-out` / `--ease-move` / `--ease-exit`、`--dur-enter:140ms` / `--dur-exit:100ms`。

**C1 墨痕双层晕染（替代 R09 M1 的单层 keyframes）**
- 触发：点击四色墨点，Rust 回写 `highlight` 落地后，**仅本次新建**的划线（恢复既有划线不播）。
- 视觉：划线底色从 0 显影到目标不透明度（亮 0.24 / 暗 0.30），同时一层「晕」层（同一几何、`filter: blur(6px)` 静态）先亮起再退去，形成墨在纸上洇开的一瞬；无位移、无缩放，多行同时显影（不做逐行 stagger）。
- 时长·曲线：晕层 `opacity 0→.9` **80ms** `--ease-out`；实色层 `opacity 0→target` **140ms** `--ease-out`（两者同时开始）；晕层 `opacity .9→0` **100ms** `--ease-exit`（在 80ms 处开始）。**总时长 180ms = DESIGN §4.1 上限**。
- 实现要点：三层各自一个 `animation`、各自只动 `opacity`（发现 8：同一动画只能一个属性上合成线程；三个动画挂在不同元素上，互不干扰）。晕层用独立 `<g>`/`<rect>` 复用同一 `Range.getClientRects()` 几何，**只算一次**。末帧 easing 无效（发现 11），所以 easing 写在 `animation` 简写里，不写在 `100%` 关键帧上。
```css
/* 注入到 iframe 的样式里（与 reader.ts 现有 styles() 拼接） */
@keyframes glow-ink-bloom{from{opacity:0}to{opacity:var(--glow-ink-target,.24)}}
@keyframes glow-ink-halo-in{from{opacity:0}to{opacity:.9}}
@keyframes glow-ink-halo-out{from{opacity:.9}to{opacity:0}}
.glow-highlight[data-fresh="yes"]{animation:glow-ink-bloom 140ms cubic-bezier(.22,1,.36,1) both}
.glow-highlight-halo[data-fresh="yes"]{filter:blur(6px);animation:glow-ink-halo-in 80ms cubic-bezier(.22,1,.36,1) both,glow-ink-halo-out 100ms cubic-bezier(.2,0,1,.9) 80ms both}
html[data-reduced-motion="yes"] .glow-highlight[data-fresh="yes"],html[data-reduced-motion="yes"] .glow-highlight-halo[data-fresh="yes"]{animation:none}
```
- 减动：两条 `animation` 全关，直接显示实色层。
- 持续帧：仅 180ms（约 11 帧）；晕层的 `filter: blur(6px)` 是**静态**的，只在动画前栅格化一次。

**C2 分页翻页 `clip-path` 擦除（替代现状整页 6% 亮度跌落）**
- 触发：分页模式 `prev` / `next` / 目录跳转。**滚动模式不做**（内容本来连续）。
- 视觉：新页容器从翻页方向一侧被「揭开」，旧页不动；无亮度变化、无位移。
- 时长·曲线：**160ms** `--ease-move`。
- 实现要点：**`clip-path` 必须单独成一个动画**（发现 8），不能与 `opacity` 合并：
```css
/* 新页 iframe 的包裹层（reader.ts 在 display 完成后加 class） */
.glow-page-enter-next{animation:glow-wipe-from-right 160ms cubic-bezier(.2,0,.38,.9) both}
.glow-page-enter-prev{animation:glow-wipe-from-left  160ms cubic-bezier(.2,0,.38,.9) both}
@keyframes glow-wipe-from-right{from{clip-path:inset(0 0 0 100%)}to{clip-path:inset(0)}}
@keyframes glow-wipe-from-left {from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}
html[data-reduced-motion="yes"] .glow-page-enter-next,html[data-reduced-motion="yes"] .glow-page-enter-prev{animation:none}
```
  同时删除 `#reader.page-settling{opacity:.94}` 与 `#reader{transition:opacity 60ms}`（现状是整页 6% 亮度跌落 60ms，见差距表 G4）。
- 减动：不做擦除，直接换页。
- 持续帧：160ms。**注意**：`clip-path` 动画是否真合成在 159 待核实（发现 6/7）；未合成时退化为每帧主线程 paint（**不触发布局**），仍满足「无 layout thrash」，但要在 CI 里用 `ΔRecalcStyleCount` 记录基线。

**C3 浮层「面板层 + 阴影层」分离**
- 触发：微墨条 / 注脚卡 / 回退条 / 正在读条 的进入与退出。
- 视觉：面板（背景 + 1px 12% 分隔线 + 内容）做 `translateY(2–4px)` + `opacity`；阴影层**固定不动**，只做 `opacity`。现状阴影挂在面板元素上，会跟着面板一起位移/缩放，边缘会有一次抖动。
- 时长·曲线：进入 140ms（`--ease-out` 淡入 + `--ease-move` 位移）；退出 100ms（可召回元素用 `--ease-move`，一次性消失用 `--ease-exit`）。
- 实现要点：容器 `#selection-pill` 保留定位与 popover 语义但**不再持有 transform**；内部拆成 `.pill-panel`（transform + opacity）与 `.pill-shadow`（`position:absolute; inset:0; z-index:-1; box-shadow:…; opacity`）。两个元素各自一个属性 → 各自可合成。**这是唯一需要改 HTML 结构的卡片**（`index.html` 的 `#selection-pill` / `#footnote-card` / `#jump-back` / `#tts-bar`）。
- 减动：现状的 `html[data-reduced-motion="yes"] *{transition:none!important}` 已经覆盖。
- 持续帧：140ms / 100ms。阴影层是静态 `box-shadow`，只在合成阶段做 opacity。

**C4 按压与悬停反馈去 scale**
- 触发：指针按下 / 悬停在墨点、工具条按钮、页边色标上。
- 视觉：按下 = 元素 `opacity` 降到 .72（不再 `scale(.97)`）；悬停 = 只加一圈 3px 焦点环式外扩（`::before` 的 `clip-path: inset(-3px)` 从 `inset(0)` 展开）+ 底色 `opacity` 变化，**不放大**。
- 时长·曲线：按下 100ms `--ease-out`；悬停环 140ms `--ease-out`。
- 实现要点：`clip-path` 环与 `opacity` 分属两个元素/两个动画（发现 8）。**需修订 DESIGN §6.3**：现状 CSS 里 `.zen-btn:active{scale(.97)}`、`.pill-action:active{scale(.97)}`、`.hl-dot:active::before{scale(.94)}`、`.hl-dot:hover::before{scale(1.16)}`、`#selection-pill` 的 `scale(.98)` 都是 scale；§6.3 只允许位移/透明度/裁切 → 要么判「按压 scale 豁免」，要么按本卡片全改。
- 减动：现状已有 `transform:none!important` 覆盖；改成 opacity/clip-path 后需要补 `clip-path` 的减动复位。
- 持续帧：100–140ms。

**C5 页边色标增量渲染 + WAAPI 一次性淡入**
- 触发：划线新增/删除、滚动、换章。
- 视觉：新色标 140ms 淡入；消失 100ms 淡出；其余节点**不动**（现状 `replaceChildren` 全量重建 → 新节点没有 before-change style，`.margin-mark` 上写好的 transition 永远不生效，且会丢键盘焦点）。
- 时长·曲线：140ms `--ease-out` / 100ms `--ease-exit`。
- 实现要点：按 `data-cfi` 做 diff，只插入新增、只移除消失的节点；淡入用 WAAPI 并在结束后 `commitStyles()` + `cancel()`（**不要用 `fill:'forwards'` 常驻**，会一直占着动画对象）：
```ts
// reader.ts syncMarginMarkers() 内，仅对本次新增的节点
btn.animate([{opacity:0},{opacity:1}],{duration:140,easing:'cubic-bezier(.22,1,.36,1)'})
   .finished.then(a=>{a.commitStyles();a.cancel();}).catch(()=>{});
```
  同时把循环里所有 `getBoundingClientRect()` 提到循环外先读后写（现状是「读-写-读-写」= layout thrash，R09 已指出）。
- 减动：`html[data-reduced-motion="yes"]` 下跳过 `animate()`。
- 持续帧：仅新增/删除时 140ms / 100ms。

**C6 主题切换：装饰层先暗后亮**
- 触发：切换九套「微光空间」之一。
- 视觉：正文与纸色**瞬时**换成新令牌（不做整页淡入，避免文字发虚与闪白）；只有装饰层（`#ambient-light` + `#paper-vignette`）走「100ms 暗 → 换令牌 → 140ms 亮」，观感像换了一盏灯。
- 时长·曲线：暗 100ms `--ease-exit`；亮 140ms `--ease-out`。
- 实现要点：`reader.ts` 在 `applyTheme()` 前把两个装饰层 `opacity` 置 0（`transition: opacity 100ms var(--ease-exit)`），`transitionend`（或 100ms 定时器）后写新令牌并把 `opacity` 置 1（`transition: opacity 140ms var(--ease-out)`）。**两个装饰层各自一个 opacity 动画**，不合并。
- 减动：直接换，不做暗/亮。
- 持续帧：240ms。**前提**：`#ambient-light` 当前的滚动时间线动画（`glow-ambient-drift`）与本卡片的 opacity 动画会共存于同一元素 → 触发发现 9 的「同一元素上两条动画影响同一可合成属性」风险（一个是 transform、一个是 opacity，属性不同 → 不冲突），但仍应在实机上验证。

**C7 上下纸边渐变随滚动加厚（scroll-driven，0 FPS）**
- 触发：读者滚动（不是时间）。
- 视觉：现状 `body::before/::after` 的 12px 纸边渐变，在滚动到章节边缘时加厚到约 26px，让「被页边切掉半行的字」更柔和。
- 时长·曲线：**无时间维度**（由滚动位置 scrub），因此没有曲线。
- 实现要点：不能动 `block-size`（布局）→ 用 `transform: scaleY()`：
```css
body::before{transform-origin:50% 0;animation:glow-edge-thicken auto linear both;animation-timeline:--glow-scroll}
body::after {transform-origin:50% 100%;animation:glow-edge-thicken auto linear both;animation-timeline:--glow-scroll}
@keyframes glow-edge-thicken{from{transform:scaleY(1)}to{transform:scaleY(2.2)}}
html[data-reduced-motion="yes"] body::before,html[data-reduced-motion="yes"] body::after{animation:none}
```
  `body{timeline-scope:--glow-scroll}` 与 `html[data-glow-mode="scrolled"] .epub-container{scroll-timeline:--glow-scroll block}` 已在现状 CSS 里；`animation-timeline` 必须写在 `animation` 之后（R09 已核）。分页模式不注册时间线 → 自然不产生帧。
- 减动：静态 12px。
- 持续帧：**仅滚动时**；静止时 0 帧（这是本卡片的核心价值）。

**C8 章首标题进入时的一次性淡入（view timeline）**
- 触发：章首标题元素进入视口。
- 视觉：标题从 `opacity:0; translateY(6px)` 到 `opacity:1; translateY(0)`，只播一次（`animation-fill-mode: both` + `entry` 区间）。
- 时长·曲线：**无时间维度**（由滚动 scrub）；`animation-range: entry 0% entry 60%`。
- 实现要点：样式必须注入 **iframe 内**（epub.js 的章节文档），因为 `view()` 取的是元素所在文档的最近滚动容器（`.epub-container`）。用 `animation-timeline: view()` 而**不要**用主文档的具名时间线（iframe 内外是两棵文档树）。**风险**：这属于「滚动驱动」，滚动时会产生帧（可接受，滚动本来就有帧），但**静止态仍为 0 FPS**；不要给正文段落加，只给章首标题（每章最多一次）。
- 减动：`html[data-reduced-motion="yes"]` 下 `animation:none`（注意：iframe 内的 `html` 也需要这个属性，现状 `reader.ts` 是否往 iframe 写 `data-reduced-motion` **待核实**）。
- 持续帧：仅滚动时。

**C9 票根 / 书摘卡的描线：clip-path 揭示替代 `stroke-dashoffset`**
- 触发：完读票根或书摘卡出现时。
- 视觉：一条已经画好的细线（票根齿孔线 / 引号）从左到右被「揭开」，观感等同描线。
- 时长·曲线：**240ms** `--ease-move`（一次性，不循环）。
- 实现要点：**不要用 `stroke-dashoffset`**——它不在 `kCompositableProperties` 里（发现 5），每帧主线程重绘；改用 `clip-path: inset(0 100% 0 0)` → `inset(0)`，单独一个动画：
```css
.glow-ticket-rule{animation:glow-rule-reveal 240ms cubic-bezier(.2,0,.38,.9) both}
@keyframes glow-rule-reveal{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}
```
  票根/书摘卡在原生侧还是 Web 侧**本轮未核实**；若在原生 GPUI 侧，则用卡片 10 的方式（`Animation` + `ease_move()` 驱动一个 `clip`/遮罩节点的宽度，且只动那一个空节点）。
- 减动：直接显示完整线。
- 持续帧：240ms。
- **需修订规格**：若坚持要真正的 `stroke-dashoffset` 描线，必须在 DESIGN §6.3 显式登记「一次性 ≤240ms 的 SVG 描线豁免」，并接受它是主线程 paint 动画。

**C10 原生：侧栏 / 抽屉 / 纸签的 160ms 一次性动画（「只动空节点」技巧）**
- 触发：进入书页收侧栏（DESIGN §1.2 规定 160ms）、打开/关闭回响纸条、出现合上书纸签。
- 视觉：侧栏宽度 228→184px；纸条 160ms 位移。
- 时长·曲线：160ms `ease_move()`（`cubic_bezier(.2,0,.38,.9)`）；退出 100ms `ease_exit()`（可召回元素用 `ease_move()`）。
- 实现要点（**这是原生侧最关键的一条**）：GPUI 每帧重排被动画包住的子树（发现 15），所以**不要**把整个侧栏内容塞进 `with_animation`。改成：外层 `div().overflow_hidden().w(px(228.))` 承担裁切；里面放一个**没有子节点**的动画节点负责宽度，内容作为兄弟节点固定宽度：
```rust
// crates/desktop 内的 motion 模块
use gpui_kit::*; use std::time::Duration;

fn sidebar_shell(open: bool) -> impl IntoElement {
    let target = if open { 228.0 } else { 184.0 };
    let from   = if open { 184.0 } else { 228.0 };
    div().id("sidebar-shell").overflow_hidden().w(px(target)).h_full()
        .child(
            // 只有一个空节点参与动画：每帧只重排它自己
            div().id("sidebar-width").w(px(target)).h_full()
                .with_animation(
                    "sidebar-width",
                    Animation::new(Duration::from_millis(160)).with_easing(ease_move()),
                    move |el, t| el.w(px(from + (target - from) * t)),
                ),
        )
        .child(/* 侧栏内容：固定宽度 184/228，不进动画 */)
}
```
  要点：① `Animation::new()` 默认就是 oneshot（不要 `.repeat()` / `.repeat_synced()`）；② 播完 `done=true` → 不再 `request_animation_frame()`（发现 16），静止态 0 FPS 自动成立；③ 减动由 `App::reduce_motion` 自动静态渲染且不调度帧（发现 17）；④ `with_animation` 的 `id` 必须稳定，否则重挂载会重播。
- 减动：自动（终态）。
- 持续帧：160ms（约 10 帧），**每帧代价 = 该空节点的 layout + 整个窗口一帧**。

**C11 原生：跟手弹簧（FM 刻度盘 / 纸条拖动）**
- 触发：拖动 FM 刻度盘或纸条时目标值连续变化；松手后吸附。
- 视觉：元素位置由弹簧驱动，松手后无回弹地停在目标。
- 时长·曲线：无固定时长（settle 由物理参数决定）；**ζ = 0.9**。
- 实现要点：
```rust
let spring = SpringAnimation::new(SpringConfig::new(700.0, 47.6, 1.0)) // ζ=0.9（自算）
    .to(px(target))
    .with_epsilon(0.5)                 // 0.5px 足够；默认 0.001 会拖出长尾
    .from(px(initial));                // 新挂载时从 initial 开始，否则从 target 开始
div().id("fm-dial").with_spring("fm-dial", spring, |el, v| el.left(v))
```
  `is_settled` 后自动吸附并停帧（发现 20）；需要立刻收尾时用 `.playback(SpringPlayback::Completed)`；暂停用 `Paused`（保留速度，恢复后继续）。
- 减动：`reduce_motion` 时直接把 `position` 设为 `target`、速度归零，并 `done=true`。
- 持续帧：仅拖动中 + settle 期间；settle 后 0 帧。**注意**：`with_max_fps` 走的是「定时器 + `cx.notify(整个 view)`」（发现 18），**不要**用它来「省帧」，它省的是 rAF 但仍整 view 重绘。

**C12 原生：封面 / 图像首次淡入**
- 触发：封面图**首次**解码完成（不是每次重绘）。
- 视觉：图像 `opacity` 0→1，无位移、无缩放。
- 时长·曲线：140ms `ease_enter()`。
- 实现要点：用一个 `Entity<bool>`（或 view 字段）记录「已淡入过」，只有首次为 `false` 时才包 `with_animation`；`id` 用图像的稳定 key（书 id），避免列表滚动重挂载时重播。GPUI 的 opacity 走 `div().opacity(t)` 包住 `img()`（**本轮未核实 `img()` 是否直接支持 `.opacity()`**，按包一层 `div` 写）。
- 减动：自动终态。
- 持续帧：140ms。

### 5. 取证与验收（R09 §4 的补充）

| 指标 | 工具 | 通过线 | 依据 |
|---|---|---|---|
| 静止态 0 FPS（比 rAF 计数更严格） | `LayerTree.enable` → 读每个 `Layer.paintCount`；静止 10 秒前后各读一次 | 所有层 `paintCount` 不变 | 协议原文「Indicates how many time this layer has painted.」 |
| 过渡期间零布局 | `Performance.enable` + `getMetrics`（R09 已给指标名） | `ΔLayoutCount = 0`、`ΔLayoutDuration = 0` | R09 |
| 过渡期间样式重算 | 同上 | `ΔRecalcStyleCount ≤ 1` | R09 |
| **某条动画是否被合成** | 动画期间 `ΔRecalcStyleCount` 是否增长 + `LayerTree` 是否出现新层 | 合成 → `ΔRecalcStyleCount = 0`；未合成 → 每帧 +1 | 发现 5/6/26（**没有 `compositorFailed` 可用**） |
| 逐帧视觉取证（放慢） | `Animation.setPlaybackRate({playbackRate: 0.05})` + `Page.startScreencast` | 逐帧人工核对无空白帧 | 协议原文「Sets the playback rate of the document timeline.」 |
| 逐帧视觉取证（定位） | `Animation.seekAnimations({animations:[id], time})` + 截图 | 同上 | 协议原文「Seek a set of animations to a particular time within each animation.」 |
| 长动画帧 | `PerformanceObserver({type:'long-animation-frame',buffered:true})` | 转场期间 0 条；`scripts[].forcedStyleAndLayoutDuration = 0` | R09（159 已含 `styleDuration`/`layoutDuration`） |
| 减动生效 | Playwright `page.emulateMedia({reducedMotion:'reduce'})` | 全部 `transition-duration`/`animation-duration` 为 0s，位移/缩放/裁切被移除 | R09 |
| 原生侧静止态 | 源码判据：`done=true` 时不调用 `window.request_animation_frame()` | oneshot 播完 / 弹簧 `is_settled` 后不再要帧 | 发现 16/20 |

## 落地候选 Top 5

1. **修 `.margin-mark::before` 的死 transition + 补 `transform` transition**
   - 一句话：色标悬停现在从「瞬时跳变」变成 140ms 缓动，同时删掉一条永远不生效的 `inline-size`（布局属性）transition。
   - 落在：`web/src/reader.css` 的 `.margin-mark::before`（把 `transition:inline-size 140ms …,opacity 140ms ease` 改成 `transition:transform 140ms cubic-bezier(.22,1,.36,1),opacity 140ms cubic-bezier(.22,1,.36,1)`）。
   - 成本：小（纯 CSS，2 行）。风险：几乎为零；`@media (hover:hover)` 之外的触屏路径不受影响。**不需要修订 DESIGN.md**。证据强度：高（CSS 全文逐字核对）。
2. **把 hover/active 的 off-token 曲线与 paint 属性收敛到令牌**
   - 一句话：`.zen-btn` / `.pill-action` / `.hl-dot::before` 现在的 `ease` 关键字与 `background-color` / `border-color` / `box-shadow` 过渡都不在三条曲线与可合成白名单里，改为 `opacity` + 令牌曲线（按卡片 C4）。
   - 落在：`web/src/reader.css` 的 `.zen-btn`、`.pill-action`、`.hl-dot`、`.hl-dot::before`、`.margin-mark::before`。
   - 成本：小～中（`.hl-dot:hover::before` 的 `scale(1.16)` 需换成 `clip-path` 环）。风险：按压/悬停的触感变化需实机确认。**需要修订 DESIGN.md §6.3**（裁决「按压 scale 是否豁免」；现状 5 处 scale 超出「只动位移/透明度/裁切」）。证据强度：高。
3. **`#warm-filter` 拆进入/退出并降到令牌时长**
   - 一句话：现状 `transition` 只写在基础态且是 180ms（超 140ms 进入令牌、退出也没有 100ms）；同时它是一个全屏 `mix-blend-mode: multiply` 层，opacity 动画期间每帧一次全屏混合，应实测 GPU 成本。
   - 落在：`web/src/reader.css` 的 `#warm-filter` 与 `html[data-warm-filter="yes"] #warm-filter`。
   - 成本：小。风险：暖光滤镜的观感可能需要重新调色（180ms→140ms 几乎无感）。**不需要修订 DESIGN.md**（令牌表 v2.5 已是 140/100）。证据强度：高。
4. **墨痕双层晕染（卡片 C1）**
   - 一句话：用「静态 blur 晕层 + 实色层」的三段 opacity 做出墨洇开的一瞬，全程合成器、无 canvas 循环、总时长 180ms 卡在 DESIGN §4.1 上限。
   - 落在：`web/src/reader.ts` 的 `addHighlight()`（区分「恢复既有划线」与「本次新建」）+ 注入 iframe 的 `styleText()`。
   - 成本：中。风险：`filter: blur(6px)` 作用在划线 `<g>` 上，划线很长时栅格化成本高 → 需限制晕层只覆盖选区包围盒并实测。**不需要修订 DESIGN.md**（§4.1 允许 180ms 显影）。证据强度：中高（机制有源码支撑；观感需实机验收）。
5. **原生侧「只动空节点」+ `cubic_bezier` 闭包 + 弹簧 ζ=0.9 参数表**
   - 一句话：把侧栏/抽屉/纸签的 160ms 动画限制在一个空节点上，并让原生与 Web 共用同一组贝塞尔常量；跟手场景用 `SpringConfig::new(700, 47.6, 1)`。
   - 落在：`crates/desktop/src/`（新建 motion 模块；`app.rs` 内的侧栏/抽屉/纸签渲染处 —— **具体文件与行号本轮未核实**）。
   - 成本：中。风险：GPUI 每帧仍会重排窗口；`with_max_fps` 会整 view 重绘（发现 18），不要误用。**不需要修订 DESIGN.md**（§6.3 令牌表已覆盖）；但需登记「原生侧动画每帧重排子树」这一实现约束。证据强度：高（源码逐字）。

**明确不推荐 / 观察项**：View Transitions（发现 27/28）；`stroke-dashoffset` 描线（发现 5）；Animation Triggers（发现 12，规范为 Editor Draft、里程碑未知）；`interpolate-size` / 高度动画（R09 已判）；手写 `will-change`（发现 10）。

## 与现有实现的差距

> CSS/HTML 无法给出行号（本轮无 grep 工具），按选择器定位；`reader.ts` 给已读区间。

| # | 现状（已核实） | 规范/研究依据 | 差距 | 建议 |
|---|---|---|---|---|
| G1 | `.margin-mark::before{transition:inline-size 140ms cubic-bezier(.22,1,.36,1),opacity 140ms ease}`，而 hover 规则是 `.margin-mark:hover::before{opacity:1;transform:scaleX(1.4)}`（`transform` 在 `::before` 上**没有** transition） | 发现 5（`inline-size` 是布局属性、不在可合成白名单） | **悬停色标瞬时跳变**；那条 `inline-size` transition 是**死代码**（`inline-size` 从未被改变） | Top 5-1 |
| G2 | `.zen-btn{transition:background-color 140ms ease,border-color 140ms ease,transform 100ms ease}`；`.pill-action{transition:background-color 140ms ease,color 140ms ease,transform 100ms ease}` | 发现 5 + DESIGN §6.3 三条曲线 | `ease` 关键字不在三条曲线内；`background-color`/`border-color`/`color` 是 paint 属性、每帧主线程重绘 | Top 5-2 |
| G3 | `.hl-dot::before{transition:transform 120ms cubic-bezier(.22,1,.36,1),box-shadow 120ms ease}`；`.hl-dot:hover::before{transform:scale(1.16);box-shadow:0 0 0 3px …}`；`.hl-dot:active::before{transform:scale(.94)}` | 发现 5；DESIGN §6.3；R01 的 hover-放大 slop 清单 | `box-shadow` 过渡 = 每帧重绘；`120ms` 不是令牌值；hover 放大 + 按压缩放超出允许集 | Top 5-2（卡片 C4） |
| G4 | `#reader{transition:opacity 60ms var(--ease-out)}` + `#reader.page-settling{opacity:.94}`；`reader.ts`（第 900–1099 行区间）`PAGE_SETTLE_MS=60` / `PAGE_SETTLE_REDUCED_MS=50` / `triggerPageTransition()` 用 `setTimeout` 摘 class | DESIGN §6.3（进入 140ms / 退出 100ms）；§7.2 逐帧无空白 | 整页 6% 亮度跌落 60ms：既不是令牌时长，也不是「进/出」语义；R09 M9 建议删除，现状是折中版 | 卡片 C2（改 clip-path 擦除） |
| G5 | `#warm-filter{transition:opacity 180ms cubic-bezier(.22,1,.36,1)}`（**只在基础态**），`html[data-warm-filter="yes"] #warm-filter{opacity:1;background:…;mix-blend-mode:multiply}` | DESIGN §6.3 令牌 140/100 | 进出都是 180ms（超令牌）；全屏 `multiply` + opacity 动画 = 每帧一次全屏混合，成本未量化 | Top 5-3 |
| G6 | `#selection-pill{transform:translateY(4px) scale(.98)}` / `:popover-open{transform:translateY(0) scale(1)}` + `@starting-style` | DESIGN §6.3；R09 M5 | scale 超出允许集；13px 文本在 0.98 倍下边缘发虚（R09 已论证） | 卡片 C3/C4 |
| G7 | 浮层阴影与面板在**同一元素**上（`#selection-pill` / `#footnote-card` / `#jump-back` / `#tts-bar` 的 `box-shadow`） | 卡片 C3 | 阴影随面板位移/缩放一起动，边缘抖动 | 卡片 C3（需改 HTML 结构，成本中） |
| G8 | 已实现：进入/退出不对称（基础态=退出参数，打开态=进入参数）覆盖 `#selection-pill` / `#footnote-card` / `#jump-back` / `#zen-bar` / `#zen-bottom-bar` / `#tts-bar`；`--ease-move` / `--ease-exit` / `--dur-enter` / `--dur-exit` 令牌已存在 | R09 P0-1 | **R09 的 P0-1 已落地**，无需再改 | 仅记录 |
| G9 | 已实现：氛围光改为滚动驱动（`body{timeline-scope:--glow-scroll}` + `html[data-glow-mode="scrolled"] .epub-container{scroll-timeline:--glow-scroll block}` + `@supports (animation-timeline:scroll()) and (timeline-scope:--glow-scroll)` 兜底 + `html[data-reduced-motion="yes"]`/减动媒体查询关掉） | R09 M7 | **R09 的 M7 已落地**；`.is-breathing{will-change:transform}` 已删除 | 仅记录；卡片 C7 在此基础上扩展 |
| G10 | 已实现：定位脉冲改为 4 级离散 alpha 台阶（`PULSE_STEP_ALPHAS=[0.8,0.6,0.4,0.2]`），注释记录「210 style recalcs per pulse, measured」 | R09 M2 | **R09 的 M2 已落地**（离散版，非 SVG 覆盖层版） | 仅记录；本轮的 `paintCount`/`ΔRecalcStyleCount` 可作为它的回归指标 |
| G11 | 已实现：`.margin-mark:hover::before{transform:scaleX(1.4)}`（不再是 `inline-size` 变化） | R09 M10 | 部分落地（但 transition 声明没跟上，见 G1） | Top 5-1 |
| G12 | 减动：同时存在 `html[data-reduced-motion="yes"] *{transition:none!important;animation:none!important}` 与 `@media (prefers-reduced-motion:reduce)` 两套；`#reader` 在减动下保留 `opacity 50ms linear` | 发现 9（强制减动时合成动画整体关闭） | 两套并存且都用 `!important`，后续新增动画必须**同时**加两套降级，否则减动下会漏 | 卡片里每张都写了减动降级；建议在 `check-*.mjs` 里加一条「新增 `@keyframes` 必须有减动覆盖」的静态检查（本轮未核实现有检查脚本） |
| G13 | 现状 CSS 中**没有** `will-change` | 发现 10 | 正确，不要加回 | 仅记录 |
| G14 | `web/src/index.html` 已无 `<progress>` 元素；进度在原生页脚（DESIGN §5.2）与 `#zen-pct` | R09 M8 | **R09 的 M8 已不适用**（Web 侧没有可改的进度条） | 仅记录（更正） |
| G15 | `index.html` 使用 `focusgroup="toolbar wrap"`，`reader.ts` 有 `supportsFocusgroup='focusGroup' in HTMLElement.prototype` 探测 | — | 与动效无关，但说明项目已在用 2025–2026 的新 HTML 能力；同类「探测 + 兜底」写法可复用到 Animation Triggers | 观察项 |
| G16 | 原生侧动画使用情况**未知**（`crates/desktop/src/app.rs` 等未读） | 发现 13/15/16 | 是否已用 `with_animation` / `with_spring`、侧栏 160ms 是否已实现、是否 oneshot、是否误用 `repeat_synced` / `with_max_fps` —— 全部**待核实** | 先读 `app.rs` + `prism.rs` + `radio.rs` 再动 Top 5-5 |

## 矛盾与缺口

**矛盾 / 张力**

1. **`clip-path` 到底算不算「合规且便宜」**：DESIGN §6.3 把 clip-path 列为允许的三个属性之一，隐含「它和 transform/opacity 一样便宜」；Chromium 源码显示它走 native paint worklet，合成器只驱动进度、图像仍需按进度生成（发现 6）。本报告按「合规但按 paint 级预算」处理——**这是一个需要主会话裁决的预算问题，不是合规问题**。
2. **159 上 clip-path 是否真合成未知**：`CompositeClipPathAnimation` 在 Chromium main 是 stable（发现 7），但 main 已到 M161/M162，Edge 159 是否包含**未能核实**。若 159 未含，卡片 C2/C9 会退化为每帧主线程 paint（仍无 layout）。**在写代码前必须先实测**。
3. **GPUI 「只动 transform/opacity」是伪命题**：原生侧没有合成层，动画 = 每帧重排子树（发现 15）。因此 DESIGN §6.3 的「只动位移/透明度/裁切」在原生侧只能理解为**语义约束**（不引入几何抖动），不能理解为性能保证。真正可执行的规则是「只给空节点加动画」。
4. **`with_max_fps` 的语义与直觉相反**：它不是「降低该动画的帧率」，而是「用定时器 + `cx.notify(整个 view)` 重绘」（发现 18）。用它「省帧」会把成本转移到整个 view。
5. **减动下合成动画被整体关闭（发现 9）**：这意味着「减动 = 只去掉位移」这类降级写法在 Chromium 上不会自动生效，必须 CSS 显式关闭；现状 CSS 已有两套 `!important` 覆盖（G12），但新增动画容易漏。

**缺口 / 未核实**

- `CompositeClipPathAnimation` / `AnimationTrigger` / `TimelineTrigger` / `AnimationProgressAPI` **进入 Chromium 的里程碑**，以及 **Edge 159 / WebView2 Runtime 159 是否包含**（本轮无有效搜索通道；Chromium 源码只能证明 main 的状态）。
- 项目使用的 WebView2 部署模式（Evergreen vs Fixed Version）——影响 Runtime 159 的 ACL breaking change 是否需要处理。
- `crates/desktop/**` 的动画现状（G16）；`gpui-kit 0.9.0` 的 `img()` 是否支持 `.opacity()`；`reader.ts` 是否往 iframe 内的 `html` 写 `data-reduced-motion`（影响卡片 C8 的减动降级）。
- `reader.ts` 未读区间（240–899、1100–3990 行）：`addHighlight()` 是否已有 fresh 标记、`syncMarginMarkers()` 是否已改增量、`applyTheme()` 的调用点、是否有 `AudioContext` 音效实现（R09 也标了待核实）。
- 票根 / 书摘卡 / 完读票根的渲染归属（原生 GPUI 还是 Web）——决定卡片 C9 落在哪一侧。
- 现有 `scripts/check-*.mjs` 是否已有「动效令牌 / 减动覆盖」静态检查。
- `AnimationProgressAPI` 的具体 IDL（未核实，不写进规格）。
- **本轮无评测/社区反馈级证据**，也无第三方交叉验证（Exa 429、tavily 无 key、`source_check` 未使用）。

## 来源清单

**保留（一手 / 权威）**

- [Chromium `third_party/blink/renderer/core/animation/compositor_animations.cc`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/animation/compositor_animations.cc) — `kCompositableProperties` 九个属性、clip-path/background-color 的 native paint worklet 路径与 `CompositeClipPathAnimation` DCHECK、默认单属性上合成线程、全部「不可合成」判据、末帧 easing 被忽略、paint worklet 的 0→1 进度曲线。
- [Chromium `third_party/blink/renderer/platform/runtime_enabled_features.json5`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/platform/runtime_enabled_features.json5) — `CompositeClipPathAnimation`（stable/public）、`AnimationImpliesWillChange`（stable）、`AnimationProgressAPI`（stable）、`AnimationTrigger` / `TimelineTrigger` / `CompositorTimelineTrigger`（stable）、`CompositorEventTrigger`（默认关）；文件内注释显示 main 已到 M161/M162。
- [gpui-pre 0.3.11 `elements/animation.rs` 源码](https://docs.rs/gpui-pre/0.3.11/x86_64-unknown-linux-gnu/src/gpui/elements/animation.rs.html) — `Animation` 五字段（无 `steps`）、构造器、内置 easing 六函数、`AnimationExt` 三个方法、`reduce_motion` 静态渲染且不调度帧、oneshot `delta > 1.0` 停帧、`max_fps` 的定时器 + `cx.notify(view)` 路径、每帧 `request_layout`。
- [gpui-pre 0.3.11 `spring.rs` 源码](https://docs.rs/gpui-pre/0.3.11/src/gpui/spring.rs.html) — `SpringConfig`/`canonical`/`step`/`step_ramp`/`propagator`/`is_settled`/`settle_time`、`DEFAULT_SPRING_EPSILON=0.001`、`SpringPlayback` 五态、`SpringTarget`/`Interpolate`/`AnimationPhase` 实现、`sampled_easing`。
- [docs.rs `gpui_kit::AnimationExt`（0.9.0）](https://docs.rs/gpui-kit/0.9.0/x86_64-unknown-linux-gnu/gpui_kit/trait.AnimationExt.html)、[`gpui_kit::Animation`](https://docs.rs/gpui-kit/0.9.0/x86_64-unknown-linux-gnu/gpui_kit/struct.Animation.html)、[`gpui_kit` 索引](https://docs.rs/gpui-kit/0.9.0/gpui_kit/) — 证明项目锁定的 `gpui-kit =0.9.0` 暴露 `Animation` / `AnimationElement` / `AnimationPhase` / `AnimationExt`。
- [devtools-protocol `browser_protocol.json`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/json/browser_protocol.json) — `LayerTree.Layer.paintCount`、`Animation.setPlaybackRate`、`Animation.seekAnimations`；并证明 `compositorFailed` 不存在。
- [Release notes for the WebView2 Runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/) — 159.0.4402.55（2026-12-15）及 151–158 的日期。
- [Runtime 159.0.4402.55](https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/159) — 两条 breaking change（`msAbydosHandwritingAttr` 移除、Fixed Version 的 ACL 要求）。
- [Microsoft Edge 159 web platform release notes (Dec. 10, 2026)](https://learn.microsoft.com/en-us/microsoft-edge/web-platform/release-notes/159) — 159 无任何新动效能力。
- [web.dev — Animations guide](https://web.dev/articles/animations-guide) — 只推荐 transform/opacity；`will-change` 只在出现图形问题后加并在变化停止后移除。
- [Web-Facing Change PSA: View Transitions in iframes（blink-dev，2024-05-27）](https://groups.google.com/a/chromium.org/g/blink-dev/c/VlAubz58zho)、[Chrome 127 beta](https://developer.chrome.com/blog/chrome-127-beta) — M127 起主帧 + 同源 iframe 并发 same-document VT。
- [CSS Animations Module Level 2（Editor Draft）](https://drafts.csswg.org/css-animations-2/#triggers)、[Animation Triggers（Editor Draft）](https://drafts.csswg.org/animation-triggers-1/) — `animation-trigger` 已移至新规范；`trigger-scope` / `timeline-trigger-*` / `event-trigger` / `animation-trigger` 的语法与语义。
- [w3c/csswg-drafts#9786](https://github.com/w3c/csswg-drafts/issues/9786)、[PR #10104](https://github.com/w3c/csswg-drafts/pull/10104) — iframe 的 snapshot containing block 议题。
- [Chrome for Developers — Updates in hardware-accelerated animations capabilities（2021-02-22）](https://developer.chrome.com/blog/hardware-accelerated-animations) — 历史语境：clip-path / background-color 当时是「即将」加入硬件加速；本轮以 main 源码为准。

**弃用 / 未采用**

- `developer.mozilla.org/en-US/docs/Web/CSS/animation-trigger` — HTTP 404（MDN 尚无该页），改用 CSSWG 草案。
- `docs.rs/gpui-kit/0.9.0/.../gpui_kit/struct.SpringConfig.html` — 404，改用 `gpui-pre` 下的 `spring.rs` 源码与 `gpui/struct.SpringConfig.html`。
- Exa 的其余 6 条查询（VT 跨文档、`timeline-scope` 版本、GPUI 2026 文档、stroke-dashoffset 合成、animation-trigger 里程碑等）— 全部 HTTP 429；tavily — 无 API key。相关结论改为直接读一手源，未能核实的写进「缺口」。
- Motion Magazine《Web Animation Performance Tier List》、animejs 文档、completefrontend.com — 二手/SEO 性质，仅用于发现线索，**不作为任何结论的证据**。
- `r.jina.ai` 代理抓取 — 本轮未使用（无 Apple HIG 相关新结论）。

**本轮未使用 `source_check`**：所有决策关键结论（属性白名单、API 字段、协议字段、版本号、时长）都已直接 fetch 一手源逐字核对；`source_check` 需要已注册的 provider，而本轮搜索通道受限，故未启用，也未产生交叉验证。
