# R09 · 平静产品的动效与微交互：曲线、时长、编排与实现（第三轮增量）

> 检索时间：2026-12（本轮）。定位：在 `docs/research/round2/R01-calm-premium-visual-spec.md`（已给出 M3 曲线/时长令牌、WCAG 2.2.2/2.3.3、氛围层 GPU 预算）与 `R10-accessibility-2026.md`（已给出减动验收）之上，只补**旧报告没写的动效事实**：M3 Expressive 弹簧令牌、IBM Carbon 的曲线/时长/「退出例外」条款、Apple HIG 的克制条款与 0.2 Hz 振荡警告、Web 平台 2025–2026 的动效能力版本、GPUI 现行动画/弹簧 API 表面、以及**用 CDP 量化「动效高级」的可执行方法**。不复述旧结论。
>
> 证据类型：**[官方文档]** 标准/厂商文档原文 ｜ **[一手源码]** 仓库源码或生成令牌 ｜ **[评测]** ｜ **[社区反馈]** ｜ **[推断]** 我的推导（含自算）｜ **[自算]** 我在本轮做的数值核对。置信度：高/中/低。
>
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa provider 全程 HTTP 429（免费额度限流），`source_check` 因此未能使用；**所有结论改为直接 fetch 权威 URL 原文核对**（MDN BCD JSON、AOSP 令牌源码、Chromium 源码、docs.rs、Carbon/Apple/MDN 官方页面）。Apple HIG 两页为 JS 渲染，改用 `r.jina.ai` 只读代理抓取正文，页面内 `Published Time` 与 Change log 均可见，但**代理抓取不等同于原站逐字**，按 [官方文档·经代理] 标注。Linear / Things / Arc 的具体贝塞尔参数**没有任何公开一手来源**，本报告不给出数值（见「矛盾与缺口」）。

## 摘要（可执行）

1. **立刻把「进入」和「退出」拆成两条 transition**：现在 `web/src/reader.css` 的所有浮层把 `transition` 写在**基础态**上，因此关闭时沿用进入的减速曲线与相同时长。CSS 过渡用的是**变化后状态**的 transition，所以只要把退出参数写在基础态、进入参数写在 `:popover-open` / `.is-visible` 态，就能零成本拿到「进 140ms 减速 / 出 100ms 加速」。这是本轮投入产出比最高的一条。
2. **动效 token 表 v2 需要新增一条「移动」曲线**：现状全站只有 `cubic-bezier(.22,1,.36,1)`，我数值核对它等价于 **easeOutQuint**（纯减速、无加速段）。它适合**淡入**，但用于**位移**会像弹射；IBM Carbon 的 productive standard `cubic-bezier(0.2, 0, 0.38, 0.9)` 带缓入段，更接近「轻质材料的物理」。位移类（工具条、抽屉、纸条）应换到 standard，opacity 类保留现状。
3. **定位脉冲（locate pulse）现在每帧重算整篇文档的样式**：它在 `html` 上动画一个注册自定义属性 `--glow-pulse-alpha`，`::highlight()` 靠继承取值 → 1.5 秒内每帧触发全文档 style recalc + 高亮重绘。这是全站唯一「不是只动 transform/opacity」的动效，必须用 `Performance.getMetrics` 的 `RecalcStyleCount`/`LayoutCount` 量化后改造（改法见 §规格 M2）。
4. **氛围光可以从「时间驱动」改成「滚动驱动」**：现在 `#ambient-light` 是 WAAPI 54s × 3 循环（=162 秒自动动画），与 DESIGN §6.3「静止态严格 0 FPS」冲突。`animation-timeline: scroll()` 是 Chrome 115+ 的合成器驱动能力，**不滚动就一帧都不产生**，同时天然规避 WCAG 2.2.2 的「自动启动且持续 >5 秒」。需要 `timeline-scope` 把滚动容器的时间线提升给 `position:fixed` 的光层。
5. **桌面端没有触觉，声音必须极度克制**：Apple HIG 明确「静音模式下只播用户显式发起的音频，非必要音效（键盘声、音效、听觉反馈）应被静音」，且「只调相对音量，不动系统总音量」；WCAG 1.4.2 与 W3C 的 G171 要求声音**由用户动作发起**而非自动播放。结论：音效默认关闭、仅在显式开关打开后启用、全部 <3 秒、绝不自动播放。

## 关键发现

### A. 曲线与时长的权威数值（旧报告未覆盖的部分）

1. **M3 Expressive / Standard 的弹簧令牌已是一等公民**：`MotionScheme` 分 `standard()` 与 `expressive()` 两套，各含 default/fast/slow × spatial/effects 六个 `spring(dampingRatio, stiffness)`。数值（AOSP 生成文件 `VERSION: 41.1.19`）：
   - Standard：spatial damping 0.9，stiffness default 700 / fast 1400 / slow 300；effects damping 1.0，stiffness 1600 / 3800 / 800。
   - Expressive：spatial damping default 0.8 / fast 0.6 / slow 0.8，stiffness 380 / 800 / 200；effects damping 1.0，stiffness 1600 / 3800 / 800。
   来源：[AOSP `StandardMotionTokens.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/StandardMotionTokens.kt)、[`ExpressiveMotionTokens.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ExpressiveMotionTokens.kt)、[`MotionScheme.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/MotionScheme.kt)。**[一手源码] 高**
   - 关键区分（源码注释原话）：spatial 用于**会改变形状或边界**的动画，effects 用于**颜色/透明度**这类「非空间」动画。**[官方文档] 高**
   - **[推断]** 这条区分对本项目直接可用：墨痕显影、纸色渐变属 effects（damping 1.0 = 临界阻尼、不过冲）；工具条/抽屉位移属 spatial。**本项目应只取 damping ≥ 0.9（standard 系）**，expressive 的 0.6/0.8 会产生可见回弹，与 DESIGN §4.3「无庆祝动效」和 R01「禁止 spring、bounce」冲突。

2. **IBM Carbon 给出完整的「曲线 × 风格 × 时长」矩阵，并有一条被广泛忽略的例外条款**：
   - 曲线（CSS 原文）：standard productive `cubic-bezier(0.2, 0, 0.38, 0.9)` / expressive `cubic-bezier(0.4, 0.14, 0.3, 1)`；entrance productive `cubic-bezier(0, 0, 0.38, 0.9)` / expressive `cubic-bezier(0, 0, 0.3, 1)`；exit productive `cubic-bezier(0.2, 0, 1, 0.9)` / expressive `cubic-bezier(0.4, 0.14, 1, 1)`。
   - **例外条款原文**：退出用 exit 曲线，但「**如果元素离开视图但仍留在附近、随时可被用户动作召回，则应改用 standard 曲线**」，并明确举例「side panel」。
   - 时长令牌：`duration-fast-01` 70ms（按钮/开关）、`fast-02` 110ms（淡入）、`moderate-01` 150ms（微交互/小展开/短距离位移）、`moderate-02` 240ms（展开/系统沟通/toast）、`slow-01` 400ms（大展开/重要通知）、`slow-02` 700ms（背景压暗）。Carbon 明确「时长随位移距离与缩放尺寸动态变化」，并提供 Motion Generator 计算器。
   - 自检清单里两条可量化：**「用户输入的微交互是否用 ease-out」「微交互是否落在 90–120ms 的静态时长区间」**；以及「最好的界面动效可能根本不被注意到」。
   来源：[Carbon — Motion](https://carbondesignsystem.com/elements/motion/overview/)。**[官方文档] 高**
   - **[推断]** 「侧栏/抽屉用 standard 而非 exit」正好命中本项目：微墨条、注脚卡、专注栏、侧栏都是「收起后仍可召回」，因此**它们的关闭曲线应当是 standard（先加速后减速，暗示"它就停在视图外"），而不是 exit**。只有「一次性消失」的东西（回退条到期、撤销条到期、临时墨痕撤销）才用 exit。这是一个可以直接写进 DESIGN.md 的判据。

3. **现状曲线的身份（自算）**：`cubic-bezier(0.22, 1, 0.36, 1)` 在参数 t=0.25 时 x≈0.159、y≈0.578；t=0.5 时 x≈0.3425、y≈0.875。与 `easeOutQuint(x)=1-(1-x)^5` 在同 x 处的值（0.579 / 0.877）偏差 ≤0.002。→ **该曲线等价于 easeOutQuint**。**[自算] 高**（计算过程可复现；easings.net 的 [源码](https://raw.githubusercontent.com/ai/easings.net/master/src/easings/easingsFunctions.ts) 给出 `easeOutQuint` 的函数定义，但**未**给出贝塞尔近似，故「等价」是我算出来的，不是来源原话）
   - **[推断]** easeOutQuint 在 15% 时间处已完成 58% 位移——对淡入很好（瞬时可见、无拖尾），对位移则过于「弹射」。这解释了为什么工具条唤起显得比同门类产品更「冲」。

4. **Apple HIG 的克制条款（本轮新增，R01 未引）**：
   - 「有目的地加动效，支持体验而不是盖过体验。不要为了加动效而加动效。」
   - 「**在 App 中，一般不要给高频发生的 UI 交互加动效**」——系统组件已有微妙动画，自定义元素不应让用户每次交互都多花注意力。
   - 「让动效可取消：尽可能不要让人等动画播完才能做别的事。」
   - 「动效必须可选……不要把动效作为传达重要信息的唯一方式，用触觉与音频作为补充。」
   - visionOS 条款中有一条对本项目直接相关：**「避免持续振荡的物体，尤其要避免频率约 0.2 Hz 的振荡，人们对该频率非常敏感；若必须振荡，保持低振幅并考虑让内容半透明。」**
   - 游戏条款：「维持 30–60 fps 的稳定帧率通常就能得到顺滑观感。」
   来源：[Apple HIG — Motion](https://developer.apple.com/design/human-interface-guidelines/motion)（经 r.jina.ai 代理抓取，页面 `Published Time: 2026-12-09`）。**[官方文档·经代理] 中高**
   - **[推断]** 0.2 Hz = 5 秒周期。本项目：呼吸室默认 6 次/分 = **0.1 Hz**（10 秒周期），4-7-8 为 19 秒周期（0.053 Hz），氛围光 54 秒周期（0.0185 Hz）。只有呼吸室接近敏感频段的同一量级 → 呼吸室应保持**低振幅 + 半透明 + 居中**，且 DESIGN §8-23 已要求「减动只用文字节拍」，方向一致。

5. **WCAG 1.4.2 是音效设计的硬约束**：「页面上任何音频若**自动播放超过 3 秒**，必须提供暂停/停止机制，或提供**独立于系统总音量**的音量控制」；W3C 进一步「**不鼓励自动开始声音**，鼓励声音由用户到达页面后的动作**启动**，而不是要求用户落地后再去停止」，并给出技巧 G171「仅在用户请求时播放声音」。来源：[Understanding SC 1.4.2](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html)。**[官方文档] 高**

### B. Web 平台动效能力：版本与边界（WebView2 = Chromium）

6. **View Transitions 的实际支持面**：`view-transition-name` / `none` 值 Chrome **111**、Firefox **144**、Safari **18**；`match-element` 值 Chrome **137**、Firefox 144、Safari 18.4；`Document.startViewTransition()` Chrome **111**、Firefox 144，其 `options` 参数（含 `types` / `update`）Chrome **125**、Firefox **147**；跨文档 `@view-transition`（含 `navigation` / `types` 描述符）Chrome **126**、Firefox **162**、Safari **18.2**。来源：[BCD `view-transition-name.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/view-transition-name.json)、[BCD `view-transition.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/at-rules/view-transition.json)、[BCD `api/Document.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/Document.json)、[MDN — View Transition API](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API)。**[官方文档 + 一手源码] 高**
   - **[推断]** 本项目**不该用** View Transitions：阅读面是单一 WebView + iframe，VT 会对整页（含 iframe 内容）做快照并在过渡期间阻塞渲染，与 DESIGN §7.2「排版零闪白、逐帧无空白」和 §6.3 的 0 FPS 目标冲突；且 VT 的默认交叉淡入正是「换书/换章」时最容易被读者察觉的干扰。**结论：P2 观察，不接入。**

7. **滚动驱动动画（Scroll/View Timelines）**：Chrome/Edge **115**、Firefox **159**、Safari **26**（`animation-timeline` 及其 `scroll()` / `view()` 子特性、`animation-range` 同版本）。Chrome 官方文章原话：经典做法是「在主线程响应 scroll 事件」，会导致两个问题（滚动在独立进程、事件异步投递；主线程动画会卡顿），而新 API「**可以让你用几行 CSS 得到由滚动驱动、运行在主线程之外**的顺滑动画」。来源：[BCD `animation-timeline.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/animation-timeline.json)、[BCD `animation-range.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/animation-range.json)、[Chrome — Scroll-driven animations](https://developer.chrome.com/docs/css-ui/scroll-driven-animations)。**[官方文档 + 一手源码] 高**
   - 三条实现陷阱（原文）：① `animation-timeline` **必须写在 `animation` 简写之后**，否则简写会把它重置为初始值；② 用滚动时间线时 `animation-duration` 必须是 `auto`（或省略）；③ `scroll(nearest)` 的查找是**沿 containing block 链**走的，绝对定位元素会「跳过」祖先滚动容器 —— 因此对本项目必须用**具名**时间线 + `timeline-scope` 提升。`timeline-scope` 用于把子滚动容器的时间线「hoist」到共同祖先，文章注明 Chrome 115 尚不支持（需在目标运行时实测）。
   - View Timeline 的 range 名：`cover` / `entry` / `exit` / `entry-crossing` / `exit-crossing` / `contain`；range 由**未变换的 principal box** 推导，因此对被缩放的主体不会闪烁。
   - 进度条官方示例用 `transform: scaleX()` 而非 `width`，理由是「为了利用合成动画」。

8. **其余 CSS 动效能力的版本**：`linear()` 缓动 Chrome **113** / Firefox 112 / Safari 17.2（可用来在 Web 侧复刻弹簧，但本项目不需要）；`@starting-style` Chrome **117** / Firefox 129 / Safari 17.5；`transition-behavior: allow-discrete` Chrome **117** / Safari 17.4 / Firefox 129（**部分实现：Firefox 不支持 `display` 的离散过渡**，见 bug 1882408）；`interpolate-size` Chrome **129**、Firefox 未实现、Safari 仅 preview。来源：[BCD `easing-function.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/types/easing-function.json)、[`starting-style.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/at-rules/starting-style.json)、[`transition-behavior.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/transition-behavior.json)、[`interpolate-size.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/interpolate-size.json)。**[一手源码] 高**
   - **[推断]** `interpolate-size` 只有 Chrome 129+ 单边支持，而本项目 §6.3 禁止逐帧改宽高 → **不采用**；需要高度动画的场景一律用 transform 或一次性提交几何。

9. **长动画帧（LoAF）是量化「动效是否高级」最省事的官方指标**：`PerformanceObserver` 观察 `long-animation-frame`（渲染更新延迟超过 50ms），条目含 `blockingDuration`、`renderStart`、`styleAndLayoutStart`、`paintTime`、`presentationTime`，`scripts[]` 含 `forcedStyleAndLayoutDuration`（强制同步布局耗时）、`invoker`、`sourceURL`。缓冲区上限 200 条，建议用 observer 而非 `getEntriesByType`。支持：基础 Chrome **123**；`paintTime` / `presentationTime` Chrome **145**；`styleDuration` / `layoutDuration` Chrome **158**；Firefox / Safari 均未实现。来源：[MDN — Long animation frame timing](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Long_animation_frame_timing)、[BCD `PerformanceLongAnimationFrameTiming.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/PerformanceLongAnimationFrameTiming.json)。**[官方文档 + 一手源码] 高**

10. **CDP `Performance.getMetrics` 的指标名可从 Chromium 源码逐字确认**（旧报告未给）：`Timestamp`、实例计数器（`Documents`/`Frames`/`JSEventListeners`/`Nodes` 等，由 `INSTANCE_COUNTERS_LIST` 展开）、`LayoutCount`、`RecalcStyleCount`、`LayoutDuration`、`RecalcStyleDuration`、`DevToolsCommandDuration`、`ScriptDuration`、`V8CompileDuration`、`TaskDuration`、`TaskOtherDuration`、`ThreadTime`、`ProcessTime`、`JSHeapUsedSize`、`JSHeapTotalSize`、`FirstMeaningfulPaint`、`DomContentLoaded`、`NavigationStart`；`enable` 可选 `timeDomain: timeTicks | threadTicks`；**未 enable 时 `getMetrics` 返回空数组**。来源：[Chromium `inspector_performance_agent.cc`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/inspector/inspector_performance_agent.cc)。**[一手源码] 高**

11. **逐帧取证的两条 CDP 通道**：
    - `HeadlessExperimental.beginFrame`：「向目标发送一个 BeginFrame 并在该帧完成时返回，可选地截取该帧截图。**要求目标以 enabled BeginFrameControl 创建**，设计配合 `--run-all-compositor-stages-before-draw`」；参数 `frameTimeTicks`、`interval`（默认 60fps ≈ 16.666ms）、`noDisplayUpdates`、`screenshot`；返回 `hasDamage`（「该 BeginFrame 是否产生损伤、从而提交了新帧」）。`Target.createTarget` 的 `enableBeginFrameControl` 注明「**仅 headless shell，且 macOS 尚不支持**」。
    - `Page.startScreencast`（experimental）：「开始用 `screencastFrame` 事件发送每一帧」，参数含 `format`、`quality`、`maxWidth`/`maxHeight`、`everyNthFrame`（「每 n 帧发送一帧」）、`maxFramesInFlight`。
    来源：[devtools-protocol `browser_protocol.json`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/json/browser_protocol.json)。**[一手源码] 高**
    - **[推断]** `hasDamage` 是「静止态严格 0 FPS」最直接的机器证据：在无输入、无可见值变化时连续 `beginFrame` 10 秒，若 `hasDamage` 全为 false，则确实没有新帧被提交——这比数 `requestAnimationFrame` 回调更严格（rAF 被调用不等于产生损伤）。

12. **GPUI 现行动画 API 表面（docs.rs latest）**：
    - `Animation { duration, oneshot, synced, easing: Rc<dyn Fn(f32)->f32>, max_fps: Option<f32>, steps: Option<NonZeroUsize> }`，构造器 `Animation::new(duration)`（默认单次、线性）、`.repeat()`、`.repeat_synced()`（相位锁定到全 App 共享时钟）、`.with_easing()`（**输出不 clamp，允许弹簧过冲**）、`.with_max_fps(f32)`（限制重绘频率）、`.with_steps(n)`（类 CSS `steps()`）。
    - `AnimationExt` 提供 `with_animation(id, animation, animator)`、`with_animations(id, Vec<Animation>, animator)`、`with_spring(id, SpringAnimation<T>, animator)`。
    - **原文关键句**：「通过该 trait 渲染的动画**自动遵守 `App::reduce_motion`**：开启时元素以静态状态渲染（单次动画取终态、循环动画取初态）并且**不调度任何动画帧**。」
    - 弹簧：`SpringConfig { stiffness, damping, mass }`（k / c / m），解析步进**与帧率无关且保留速度**，可在不重启的情况下改目标；`SpringAnimation::new(config).target(t).with_epsilon().with_playback().from(initial)`；`SpringConfig` 提供保守的 settle 时间；`with_spring` 的元素 ID 跨目标变化保留位置与速度。
    - 内置缓动函数（docs.rs 索引可见）：`ease_in_out`（二次缓入缓出）、`ease_out_quint`。
    来源：[docs.rs `gpui::Animation`](https://docs.rs/gpui/latest/gpui/struct.Animation.html)、[`AnimationExt`](https://docs.rs/gpui/latest/gpui/trait.AnimationExt.html)、[`SpringConfig`](https://docs.rs/gpui/latest/gpui/struct.SpringConfig.html)、[`SpringAnimation`](https://docs.rs/gpui/latest/gpui/struct.SpringAnimation.html)、[gpui crate 索引](https://docs.rs/gpui/latest/gpui/)。**[一手源码（上游文档）] 高；对本项目可用性为中**（项目依赖 `gpui-kit =0.9.0` / `gpui-webview =0.9.0`，其是否已暴露 `with_spring` / `App::reduce_motion` **待核实**）
    - **[推断]** 「reduce_motion 时不调度任何动画帧」意味着原生侧的减动与 0 FPS 是**同一条机制**，不需要额外写「停帧」代码；但 `with_max_fps` 与 `repeat_synced()` 是本项目实现「电台暂停呼吸 ≤20fps」同类需求的现成手段。

### C. 声音反馈

13. **桌面无触觉 → 声音是唯一的多通道反馈，但门槛更高**：Apple HIG 明确静音模式下「只播放用户显式发起的音频（媒体播放、闹钟、音视频消息）」，而「键盘点击声、音效、游戏配乐与其他听觉反馈」属于**应被静音的非必要声音**；同时「**只调整相对音量，不要调整整体音量**——系统音量永远决定最终输出」；macOS 上「通知声默认与其他音频混音」。来源：[Apple HIG — Playing audio](https://developer.apple.com/design/human-interface-guidelines/playing-audio)（经代理，Change log 显示 2023-06-21 更新 visionOS 段落）。**[官方文档·经代理] 中高**
14. **重复声音必须做变化**：HIG visionOS 段原话——「考虑让那些会被感知为重复的声音随时间变化……一个高效的做法是**在播放时随机化音频文件的音高与音量**，而不是准备多个文件」。来源同上。**[官方文档·经代理] 中高** → Web 侧对应 `AudioBufferSourceNode.playbackRate`（k-rate，1.0 为自然采样率）与 `detune`（单位 cent，与 playbackRate 复合）。来源：[MDN `AudioBufferSourceNode`](https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode)。**[官方文档] 高**
15. **Web Audio 的两条硬规则**：① 在用户输入事件上下文之外调用 source node 的 `start()` 受自动播放策略约束，`media.autoplay.block-webaudio` 默认 `true`，即**音频上下文只有在页面获得 sticky activation 之后才能发声**；② `GainNode` 的 gain 是逐采样相乘的无单位值，**直接改 `.value` 会「立刻生效并产生不悦的爆音」，必须用 `AudioParam` 的指数插值方法**。来源：[MDN — Autoplay guide](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Autoplay)、[MDN `GainNode`](https://developer.mozilla.org/en-US/docs/Web/API/GainNode)。**[官方文档] 高**

### D. 布局抖动与「只动 transform/opacity」

16. **layout thrash 的判定与修法**（web.dev，2025-05-07 更新）：改 `width`/`height`/`left`/`top` 这类几何属性**必然触发 layout**，而 layout 几乎总是**整篇文档作用域**；强制同步布局发生在「先改样式、再读 `offsetHeight`」的顺序里；最坏的是「读-写-读-写」循环，每次迭代都触发一次 layout。修法是**先读完再写**。DevTools 提供 **Forced Reflow** insight 直接标出强制同步布局。来源：[web.dev — Avoid large, complex layouts and layout thrashing](https://web.dev/articles/avoid-large-complex-layouts-and-layout-thrashing)。**[官方文档] 高**
    - **[推断]** 本项目的 `syncMarginMarkers()` 是典型的高危点：循环里对每个划线调用 `rendition.getRange()` + `getBoundingClientRect()`（读），随后 `btn.style.top = ...`（写），再进入下一轮继续读 —— 命中「读-写-读-写」模式。划线多时应在循环外先收集全部 rect，再统一建 DOM。

## 可直接落地的规格

### 1. 动效 token 表 v2（建议写入 `DESIGN.md §2.5` 新小节，Web CSS 与 Rust GPUI 共用同一真源）

| Token | 时长 | 曲线 | 用途 | 依据 |
|---|---|---|---|---|
| `--glow-dur-micro` | 100ms | `--glow-ease-enter` | 按压反馈、墨点按下、开关切换 | Carbon fast-01 70ms / M3 short 100ms；Carbon 自检「微交互 90–120ms」 |
| `--glow-dur-fade` | 140ms | `--glow-ease-enter` | 纯淡入（骨架替换、主题色淡入、错误提示） | 现状 140ms；Carbon moderate-01 150ms |
| `--glow-dur-move` | 160ms | `--glow-ease-move` | 短距离位移（工具条唤起、纸条、回退条、注脚卡） | 现状 160ms；DESIGN §6.3 一般转场 140–200ms |
| `--glow-dur-ink` | 180ms | `--glow-ease-enter` | 墨痕显影（DESIGN §4.1 上限） | DESIGN §4.1 |
| `--glow-dur-panel` | 240ms | `--glow-ease-move` | 抽屉/侧栏/纸签等大块位移 | Carbon moderate-02 240ms |
| `--glow-dur-page` | 320ms | `--glow-ease-move` | 换书、跨页大面板（上限 400ms） | Carbon slow-01 400ms 为上限 |
| `--glow-dur-exit` | **进入时长的 0.7 倍，下限 80ms** | `--glow-ease-exit` 或 `--glow-ease-move`（见判据） | 一切关闭/消失 | Carbon exit 语义；本项目补充系数为 **[推断]** |
| `--glow-dur-pulse` | 1500ms | `linear` | 定位脉冲（现状：0–87% 保持 + 末 13% 淡出） | 现状 `PULSE_FADE_MS` |
| `--glow-ease-enter` | — | `cubic-bezier(0.22, 1, 0.36, 1)`（= easeOutQuint） | **仅 opacity / 颜色**类进入 | 现状；自算等价 easeOutQuint |
| `--glow-ease-move` | — | `cubic-bezier(0.2, 0, 0.38, 0.9)` | **位移**类进入与「可召回」元素的关闭 | Carbon productive standard |
| `--glow-ease-exit` | — | `cubic-bezier(0.2, 0, 1, 0.9)` | **一次性消失**（回退条到期、撤销条到期、临时墨痕撤销） | Carbon productive exit |
| `--glow-ease-emphasized` | — | `cubic-bezier(0.4, 0.14, 0.3, 1)` | **本产品禁用**（expressive） | Carbon expressive；DESIGN §4.3 禁庆祝动效 |
| 位移幅度 | — | ≤6px（浮层/工具条）、≤12px（大面板）；**scale 禁用**（见 §差距 3） | — | 现状 4–12px；DESIGN §6.3 只允许位移/透明度/裁切 |
| 弹簧（仅 GPUI） | — | `SpringConfig { stiffness, damping, mass }`，**damping/mass ≥ 0.9**（临界阻尼附近），**仅用于跟手场景**（FM 刻度盘拖动），入场禁用 | — | AOSP Standard spatial damping 0.9；M3 spatial/effects 区分 |

**距离—时长对照（按 Carbon「时长随距离变化」原则折算，[推断]）**：≤8px → 100ms；8–40px → 140–160ms；40–200px → 240ms；>200px 或全屏 → 320–400ms。同一动作在窄窗（位移更小）应自动取更短时长。

### 2. 十二条高杠杆微交互

> 每条格式：触发 → 视觉 → 时长/曲线 → 声音 → 实现要点。**「声音」一栏默认全部为「无」**；音效只在 §3 的开关打开后启用。

**M1 墨痕显影（ink bloom）**
- 触发：点击四色墨点，Rust 回写 `highlight` 命令落地后。
- 视觉：划线底色从 0 显影到 0.24（暗 0.30），无位移、无缩放；多行划线各行**同时**显影（不做逐行 stagger，避免变成表演）。
- 时长/曲线：180ms / `--glow-ease-enter`。
- 声音：墨点声（低频短促，见 §3），仅本次新建时播放。
- 实现要点：epub.js 的 `annotations.highlight()` 把 `fill` / `fill-opacity` / `mix-blend-mode` 作为**内联样式写到每个 `<rect>`** 上，且 rect 是**每次新建**的 → `transition` 不会生效，必须用 **CSS keyframes 动画**（新元素插入即播放）。关键约束：**只对本次新建的划线播放**，重开书恢复既有划线时必须无动画（否则开书即一片闪烁）。做法：`addHighlight()` 区分「来自 `open.highlights` 的恢复」与「来自 `highlight` 命令的新增」，后者在 rect 上打 `data-fresh="yes"` 并在 `animationend` 后移除。CSS：

```css
/* 注入到 iframe 的样式里（与现有 styles() 拼接） */
@keyframes glow-ink-bloom { from { fill-opacity: 0; } to { fill-opacity: var(--glow-ink-target, .24); } }
.glow-highlight rect[data-fresh="yes"] { animation: glow-ink-bloom 180ms cubic-bezier(.22,1,.36,1) both; }
html[data-reduced-motion="yes"] .glow-highlight rect[data-fresh="yes"] { animation: none; }
```

**M2 定位脉冲改造（去掉每帧全文档样式重算）**
- 触发：`locate` 命令带 `pulse`（现状桌面侧仍固定 `pulse: None`，未接线）。
- 视觉：目标句被墨色标记 1.3 秒，末 195ms 淡出（现状语义，保持不变）。
- 时长/曲线：1500ms / linear（保持）。
- 声音：无（阅读中定位不该出声）。
- 实现要点：现状在 `html` 上动画注册属性 `--glow-pulse-alpha`，`::highlight()` 靠**继承**取值 → 每帧全文档 style recalc。两条可选路径：**(a) 保守**：把 `data-glow-pulse` 与动画从 `html` 挪到 `body`，并用 `Performance.getMetrics` 复测 `RecalcStyleCount` 增量；**(b) 彻底**：放弃 CSS Custom Highlight API，改用与 epub.js 划线同款的 **SVG 覆盖层 rect**（`Range.getClientRects()` 一次性取几何），整组 rect 挂在一个 `<g>` 上做 `opacity` 动画 → 合成器驱动、几何只算一次。**(b) 是推荐解**，因为它同时满足「只动 transform/opacity」和「不进入文字流」。改造前先按 §4 的方法量化现状代价。

**M3 浮层进入/退出不对称（微墨条、注脚卡、回退条）**
- 触发：打开 / 关闭（Esc、失选、到期）。
- 视觉：进入 opacity 0→1 + translateY(2px)；退出仅 opacity 1→0 + translateY(2px)（可召回元素用 move 曲线，一次性消失用 exit 曲线）。
- 时长/曲线：进入 140ms / enter；退出 100ms / move（微墨条、注脚卡）或 100ms / exit（回退条）。
- 声音：无。
- 实现要点：**CSS 过渡使用「变化后状态」上的 transition**，所以把退出参数写在基础态、进入参数写在打开态即可，零 JS 改动：

```css
/* 基础态 = 关闭 → 退出参数 */
#selection-pill, #footnote-card {
  transition: opacity 100ms cubic-bezier(.2,0,.38,.9),
              transform 100ms cubic-bezier(.2,0,.38,.9),
              overlay 100ms allow-discrete, display 100ms allow-discrete;
}
#selection-pill:popover-open, #footnote-card:popover-open {
  transition: opacity 140ms cubic-bezier(.22,1,.36,1),
              transform 140ms cubic-bezier(.22,1,.36,1),
              overlay 140ms allow-discrete, display 140ms allow-discrete;
}
```

**M4 边缘工具条唤起/收起不对称（专注上下栏）**
- 触发：指针进入上下缘 44px / 离开 >84px。
- 视觉：唤起 opacity 0→1 + translateY(∓6px)（现状 12px，**减半**）；收起仅 opacity。
- 时长/曲线：唤起 160ms / move；收起 110ms / move（可召回 → 不用 exit）。
- 声音：无。
- 实现要点：`#zen-bar` / `#zen-bottom-bar` 现状把 transition 写在基础态，同样按 M3 的「基础态=退出」拆开；位移从 `translate(-50%,-12px)` 改 `translate(-50%,-6px)`。

**M5 微墨条去掉 scale（避免小字号文本发虚）**
- 触发：选区稳定后 140ms 内出现微墨条。
- 视觉：现状 `transform: translateY(4px) scale(.98)` → 改为 `translateY(2px)`，**移除 scale**。
- 时长/曲线：140ms / enter。
- 声音：无。
- 实现要点：缩放中的文本会被栅格化到非整数倍设备像素，13px 字号在 0.98 倍下边缘发虚；且 DESIGN §6.3 只允许位移/透明度/裁切，scale 属越界。`@starting-style` 与 `overlay`/`display` 的 `allow-discrete` 组合保持不变。

**M6 页边色标增量渲染（现状每次全量重建）**
- 触发：划线新增/删除、滚动、换章。
- 视觉：新色标 140ms 淡入；消失 100ms 淡出。
- 时长/曲线：140ms / enter；100ms / exit。
- 声音：无。
- 实现要点：现状 `syncMarginMarkers()` 每帧 `marginMarkers.replaceChildren(frag)` 全量替换，两个后果：① 新建的 `<button>` 没有 before-change style，`.margin-mark` 上写好的 `transition` **完全不会生效**；② 重建会**丢失键盘焦点**（Tab 到某个色标时若触发一次同步，焦点回到 body）。改法：按 `data-cfi` 做 diff，只插入新增、只移除消失的节点，保留其余节点与其焦点；同时把循环里的 `getBoundingClientRect()` 全部提到循环外先读后写（见关键发现 16）。

**M7 氛围光改为滚动驱动（0 FPS 友好）**
- 触发：读者滚动 / 翻页（不再由时间驱动）。
- 视觉：纸边暖光与冷光随章节内滚动进度缓慢位移（幅度 ≤2% 视口、scale 1.00–1.06），不进入正文列。
- 时长/曲线：无时间维度（由滚动位置 scrub），因此没有曲线。
- 声音：无。
- 实现要点：删除 `reader.ts` 的 `wakeAmbientBreath()` / `AMBIENT_CYCLE_MS=54000` / `AMBIENT_CYCLES=3` 与 `#ambient-light.is-breathing{will-change:transform}`；改用具名滚动时间线 + `timeline-scope`（因为 `#ambient-light` 是 `position:fixed`，不是 `.epub-container` 的后代，`scroll(nearest)` 会沿 containing block 链跳过它）：

```css
#reader { timeline-scope: --glow-scroll; }              /* hoist：让 fixed 的光层也能拿到 */
.epub-container { scroll-timeline: --glow-scroll block; }
#ambient-light {
  animation: glow-ambient-drift auto linear both;
  animation-timeline: --glow-scroll;                   /* 必须写在 animation 之后 */
}
@keyframes glow-ambient-drift {
  from { transform: translate3d(-1.5%,-1%,0) scale(1.02); }
  to   { transform: translate3d(1.5%,1%,0) scale(1.06); }
}
html[data-reduced-motion="yes"] #ambient-light { animation: none; }
```
  验收：不滚动时连续 `beginFrame` 的 `hasDamage` 必须为 false；`timeline-scope` 在目标 WebView2 运行时是否可用**待实测**（Chrome 官方文章只写明 Chrome 115 不支持）。分页模式（无滚动容器）下该动画自然不产生帧，需确认 `.epub-container` 在分页模式下不注册时间线。

**M8 顶部进度条平滑**
- 触发：`location` 事件更新进度。
- 视觉：2px 进度条从旧值平滑过渡到新值（现状是瞬时跳变）。
- 时长/曲线：160ms / move。
- 声音：无。
- 实现要点：`<progress>` 无法做 transform 过渡，且其值由 JS 写；改为 `<div role="progressbar">` + `transform: scaleX(var(--progress))` + `transition: transform 160ms cubic-bezier(.2,0,.38,.9)`，`transform-origin: 0 50%`（Chrome 官方进度条示例同款做法，理由是「为了利用合成动画」）。**注意**：必须保留 R10 §B 的 `aria-valuenow` / `aria-valuetext` 同帧写入，且视觉与语义值仍由同一个 `pct` 一次写完。

**M9 翻页 / 换章：去掉整页 opacity 跌落**
- 触发：`prev` / `next` / 目录跳转 / 换书。
- 视觉：现状 `#reader.page-settling{opacity:.88}` + `#reader{transition:opacity 150ms}` = 整页先变暗再回来，读者会看到一次全局亮度抖动。改为：**滚动模式无动效**（内容本来连续）；**分页模式**只让新页 iframe 做 opacity 0→1。
- 时长/曲线：120ms / enter（仅分页模式）。
- 声音：翻页声（可选，默认关；连续翻页时每页一声会变成噪音 → 建议只在**跨章节**时播一次）。
- 实现要点：删除 `.page-settling` 规则；`#reader` 的 `transition: opacity 150ms` 一并删除（它没有任何其他用途）。

**M10 按下与悬停反馈收敛**
- 触发：指针按下 / 悬停。
- 视觉：按下保留 `scale(.97)`（100ms）；**悬停取消缩放**（现状 `.hl-dot:hover::before{transform:scale(1.16)}`），改为只加 3px 焦点环式外扩（现状已有 `box-shadow: 0 0 0 3px`）与不透明度变化。
- 时长/曲线：100ms / enter。
- 声音：无（悬停绝不出声）。
- 实现要点：R01 已把「hover 放大」列为 AI-slop tell；本轮补充一条更硬的理由：悬停缩放会改变 18px 墨点的命中视觉中心，且在 32px 命中区里造成 3px 的边缘抖动。`.margin-mark:hover::before{inline-size:5px}` 属**几何变化**（触发 layout），改为 `transform: scaleX(1.6)` + `transform-origin: right center`。

**M11 声音反馈（全部程序化合成，零音频资源）**
- 触发：翻页（跨章）、墨点落笔、开关切换、错误。
- 视觉：无（声音不得替代视觉反馈）。
- 时长/曲线：见 §3 参数表。
- 声音：见 §3。
- 实现要点：Web 侧用 `AudioContext` + 噪声 `AudioBuffer` + `BiquadFilter` + `GainNode` 包络；**必须**在用户手势内 `resume()`（`media.autoplay.block-webaudio` 默认 true）；**必须**用 `AudioParam` 斜坡而非直接写 `.value`（否则爆音）；重复音效每次随机 `playbackRate`（±3%）与 `detune`（±40 cent）。原生侧若要发声，走系统音频输出且**不得改系统总音量**（Apple HIG）。

**M12 原生侧（GPUI）抽屉 / 侧栏 / 纸签动画与 0 FPS**
- 触发：进入书页收侧栏（DESIGN §1.2 规定 160ms）、打开/关闭回响纸条、出现合上书纸签。
- 视觉：侧栏宽度 228→184px；纸条 160ms 位移衔接（DESIGN §4.2 已有规定）。
- 时长/曲线：侧栏 160ms / move（`ease_out_quint` 近似 → 建议改为与 Web 同款 standard 曲线以统一观感）；纸条 160ms / move。
- 声音：无。
- 实现要点：用 `AnimationExt::with_animation(id, Animation::new(Duration::from_millis(160)).with_easing(...), |el, delta| ...)`；**必须 oneshot**（默认即 oneshot，不要 `.repeat()`）；不要用 `repeat_synced()`（全 App 共享时钟，会在无输入时继续取帧）；减动由 `App::reduce_motion` 自动处理（静态渲染且**不调度动画帧**）。若 `gpui-kit 0.9.0` 未暴露 `with_animation`，则**该处不做动画**而不是退化为 CSS/HTML（DESIGN §1.1 禁止原生面用 HTML/CSS）。

### 3. 声音反馈规格（默认关闭；开启后仍受下列约束）

| 音效 | 合成方式 | 时长 | 峰值（相对，满刻度 0 dBFS） | 触发限制 |
|---|---|---|---|---|
| 翻页声 | 白噪声 → 带通 1.8–3.2 kHz（Q≈0.9）→ 包络 4ms 起 / 90ms 落 | ≤120ms | **−26 dBFS** | 仅跨章节翻页；连续同章翻页不出声 |
| 墨点声 | 正弦 180 Hz → 指数下滑到 120 Hz + 20ms 噪声瞬态 | ≤80ms | **−28 dBFS** | 仅本次新建划线；恢复既有划线不出声 |
| 开关声 | 两个 3ms 噪声脉冲（间隔 30ms），高通 2 kHz | ≤60ms | **−30 dBFS** | 仅显式二值开关；滑块连续拖动不出声 |
| 错误音 | 两个正弦 440/330 Hz，各 60ms，无和声 | ≤160ms | **−24 dBFS** | **阅读面禁用**（改用文字 + `role="alert"`）；仅导入/同步等长流程 |

- 峰值与时长为 **[推断]**（无一手规范给出 UI 音效电平），依据是「非必要音效应低于用户主动媒体内容」与 WCAG 1.4.2 的 3 秒上限；**必须在真实设备上用耳朵验收**。
- **什么时候不该有声音**（逐条对应来源）：① 系统静音 / 勿扰 / 应用内「静音」任一开启（Apple HIG：静音模式下只播显式发起的音频）；② 专注态与静读态；③ 听书（TTS）或声景/电台正在播放时**全部静默**；④ 悬停、滚动、指针移动、进度变化、加载骨架；⑤ 重复高频动作（连续翻页、连续调频、拖动滑块）；⑥ 阅读面内的任何错误（用文字与 live region）；⑦ 夜间时段（建议 22:00–07:00 默认关，**[推断]**，无一手依据）；⑧ 任何非用户动作触发的场景（WCAG 1.4.2 / G171）。
- 音量实现：只调 `GainNode` 的**相对**增益，不触碰系统总音量（Apple HIG 原文）；提供独立于系统音量的应用内音效音量滑块（WCAG 1.4.2 要求的「独立音量控制」在桌面端的对应实现）。

### 4. 「动效是否高级」的量化验收（可直接进 CI / 走查脚本）

| 指标 | 工具 | 通过线 | 依据 |
|---|---|---|---|
| 过渡期间零布局 | CDP `Performance.enable` + `getMetrics`，在 200ms 过渡前后各取一次 | `ΔLayoutCount = 0`、`ΔLayoutDuration = 0` | Chromium 源码确认指标名 |
| 过渡期间样式重算次数 | 同上 | `ΔRecalcStyleCount ≤ 1`（一次状态切换）；脉冲类长动画按帧数/秒折算 | 同上 |
| 无长动画帧 | `PerformanceObserver({type:'long-animation-frame', buffered:true})` | 任何转场期间 0 条 LoAF；`scripts[].forcedStyleAndLayoutDuration = 0` | MDN LoAF |
| 静止态 0 FPS | `HeadlessExperimental.beginFrame`（需 `enableBeginFrameControl` + `--run-all-compositor-stages-before-draw`），静止 10 秒 | 每次返回 `hasDamage === false` | devtools-protocol |
| 逐帧视觉检查 | `Page.startScreencast`（`format:'jpeg'`, `quality:80`, `everyNthFrame:1`）或 `beginFrame` 的 `screenshot` | 逐帧人工核对：无空白帧、无闪白、无位移抖动 | devtools-protocol |
| 无强制同步布局 | DevTools Performance 面板的 **Forced Reflow** insight | 0 处 | web.dev |
| 减动生效 | Playwright `page.emulateMedia({reducedMotion:'reduce'})` | 所有 `transition-duration` / `animation-duration` 为 0s，且位移/缩放被移除 | 现有 `web/tests/reader.spec.ts` 已有同类断言 |

```ts
// 建议新增 web/tests/motion.spec.ts 的核心片段（CDP 指标 + LoAF）
import { test, expect } from '@playwright/test';
test('a 200ms transition never touches layout', async ({ page }) => {
  await page.goto('http://127.0.0.1:4178/index.html');
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Performance.enable', { timeDomain: 'timeTicks' }); // 不 enable 则 getMetrics 返回空数组
  const read = async () => Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m => [m.name, m.value]));
  await page.evaluate(() => { (window as any).__loaf = []; new PerformanceObserver(l => (window as any).__loaf.push(...l.getEntries())).observe({ type: 'long-animation-frame', buffered: true }); });
  const before = await read();
  await page.evaluate(() => document.documentElement.dataset.zenTop = 'yes'); // 触发一次 160ms 工具条唤起
  await page.waitForTimeout(400);
  const after = await read();
  expect(after.LayoutCount - before.LayoutCount).toBe(0);
  expect(after.LayoutDuration - before.LayoutDuration).toBe(0);
  expect(await page.evaluate(() => (window as any).__loaf.length)).toBe(0);
});
```

## 对微光阅读的建议

### P0 立刻做

1. **拆开进入/退出 transition**（M3、M4）— 落在 `web/src/reader.css` 的 `#selection-pill` / `#footnote-card` / `#jump-back` / `#zen-bar` / `#zen-bottom-bar`。零 JS 改动，只改 CSS 的声明位置。
2. **页边色标改增量渲染 + 先读后写**（M6）— 落在 `web/src/reader.ts` 的 `syncMarginMarkers()`。这是本轮发现的**唯一功能性缺陷**（transition 永远不生效 + 键盘焦点可能被重建打断）。
3. **删除 `#reader.page-settling` 整页 opacity 跌落与 `#reader` 的 150ms opacity transition**（M9）— 落在 `web/src/reader.css`；`reader.ts` 中 `triggerPageTransition()` 的调用点需一并核对（**待核实**具体实现）。
4. **把 M2 的量化做成一条回归用例**（§4 表格第一、二行）— 落在 `web/tests/motion.spec.ts`（新建）。在改脉冲之前先量出基线数字。
5. **在 `DESIGN.md` 新增 §2.5「动效令牌」** — 写入 §1 的 token 表；并显式记录两条裁决：① expressive 曲线与弹簧入场**在本产品禁用**；② 悬停缩放**禁用**（理由：R01 的 slop 清单 + 命中区抖动）。

### P1 值得做

6. **氛围光改滚动驱动**（M7）— 落在 `web/src/reader.css` + `web/src/reader.ts`（删 `wakeAmbientBreath`）。同时解决 0 FPS、WCAG 2.2.2 与「开书后 162 秒自动动画」三件事。**前置**：`timeline-scope` 在目标 WebView2 运行时实测。
7. **墨痕显影**（M1）— 落在 `web/src/reader.ts` 的 `addHighlight()` 与 `styleText()`。
8. **定位脉冲改 SVG 覆盖层**（M2 方案 b）— 落在 `web/src/reader.ts` 的 `applyLocatePulse()` / `styleText()`；顺带把 `actions.rs` 三处 `Locate { pulse: None }` 接线（DESIGN §7.1 已登记为未接线）。
9. **进度条改 scaleX 过渡**（M8）— 落在 `web/src/index.html` + `web/src/reader.css` + `updateProgressBar()`；保留 R10 §B 的语义同帧写入。
10. **位移类动效换 `--glow-ease-move`**（token 表）— 落在 `web/src/reader.css` 全部 `transform` 类 transition。
11. **声音反馈按 §3 实现，默认关闭** — 落在 `web/src/`（新建一个小模块）+ 设置 → 通用与快捷键新增「界面音效」开关与音量滑块。**注意首屏预算**：开关必须放在既有设置分区，不新增首屏项。

### P2 观察

12. **View Transitions** — 明确**不接入**（理由见关键发现 6），仅在未来出现「同一 WebView 内的多视图切换」需求时重新评估。
13. **`interpolate-size` / 高度动画** — 单边支持（Chrome 129+）且与 §6.3 冲突，不采用。
14. **GPUI `with_spring` 用于 FM 刻度盘跟手** — 需先核实 `gpui-kit 0.9.0` 是否暴露；若可用，`damping/mass ≥ 0.9`，且松手后必须 settle 并停止取帧。
15. **呼吸室的 0.1 Hz 振荡** — 保持低振幅、半透明、居中；不做任何额外呼吸光效（Apple 0.2 Hz 警告）。

## 与现有实现的差距

> 代码事实来自本轮只读浏览 `web/src/reader.css`（全文）、`web/src/reader.ts`（第 1–340、880–1120、1120–1300、1650–1790、2380–2500、2990–3240 行区间）。未浏览的区间一律标「待核实」。

| # | 现状（已核实） | 规范/研究依据 | 差距 | 建议 |
|---|---|---|---|---|
| 1 | `reader.css` 全站只有一条曲线 `cubic-bezier(.22,1,.36,1)`，时长 100/120/140/150/160/180ms 混用 | Carbon 三族曲线 + 「可召回元素用 standard 而非 exit」 | 缺「位移」曲线、缺「退出」曲线、缺距离—时长规则 | 引入 token 表 v2（§1） |
| 2 | 所有浮层的 `transition` 都写在**基础态**（`#selection-pill`、`#footnote-card`、`#jump-back`、`#zen-bar`、`#zen-bottom-bar`） | CSS 过渡取「变化后状态」的 transition | **进入与退出完全同曲线同时长**，退出比进入还慢 | M3/M4 |
| 3 | 现状使用 scale：`#selection-pill` 的 `scale(.98)`、`.zen-btn:active{scale(.97)}`、`.pill-action:active{scale(.97)}`、`.hl-dot:active::before{scale(.94)}`、`.hl-dot:hover::before{scale(1.16)}` | DESIGN §6.3「只动位移、透明度与裁切」 | scale 超出允许集；小字号文本在缩放中发虚 | M5/M10；DESIGN §6.3 需裁决「按压反馈是否豁免」 |
| 4 | `.margin-mark` 上写了 `transition: transform 140ms, opacity 140ms`，但节点由 `replaceChildren` 每次新建 | 新元素无 before-change style → transition 不触发 | **该 transition 是死代码**；且重建会丢键盘焦点 | M6 |
| 5 | `syncMarginMarkers()` 在循环内交替 `getBoundingClientRect()`（读）与 `btn.style.top`（写） | web.dev「读-写-读-写」= layout thrash | 划线多时每帧触发 N 次强制布局 | M6：先读后写 |
| 6 | 定位脉冲：`html[data-glow-pulse="fade"]{animation: glow-locate-pulse 1500ms linear forwards}`，关键帧 `0%,87%{--glow-pulse-alpha:1} 100%{--glow-pulse-alpha:0}`，值被 `::highlight()` 继承 | 「只动 transform/opacity」 | **每帧全文档 style recalc**（唯一非合成动效） | M2 |
| 7 | `#ambient-light` 由 WAAPI 驱动：`AMBIENT_CYCLE_MS=54000`、`AMBIENT_CYCLES=3`、`direction:'alternate'`、`easing:'ease-in-out'`，关键帧 `translate3d(-1.5%,-1%,0) scale(1.02)` → `translate3d(1.5%,1%,0) scale(1.08)`；`#ambient-light.is-breathing{will-change:transform}` | DESIGN §6.3 静止态 0 FPS；WCAG 2.2.2 | 开书后 162 秒自动动画；R01 记的「infinite」**已过时**（现为有限 3 循环，R01 差距 #4 应更新）；`scale(1.08)` 触到 R01 建议上限 | M7 |
| 8 | `html[data-reduced-motion="yes"]` 与 `reader.ts` 的 `dataset.reducedMotion='yes'/'no'` **一致** | — | R01 差距 #3（「`="true"` 永不命中」）**已修复**，无需再改 | 无（仅更正记录） |
| 9 | 划线由 epub.js `annotations.highlight()` 以内联 `fill` / `fill-opacity` / `mix-blend-mode` 绘制，**无任何 transition/animation** | DESIGN §4.1「点击后 180ms 内完成显影」 | 现状瞬时完成（满足「≤180ms」上限，但**没有显影过程**）；`mix-blend-mode: multiply/screen` 也会阻止部分快速路径 | M1 |
| 10 | `#reader{transition:opacity 150ms}` + `#reader.page-settling{opacity:.88}` | DESIGN §7.2「逐帧检查无空白」、§6.3 | 整页亮度抖动一次 | M9 |
| 11 | `#reading-progress` 是原生 `<progress>`，值由 `updateProgressBar()` 直接写 | 合成动画原则 | 进度跳变无过渡；`<progress>` 不支持 transform | M8 |
| 12 | 顶部 `<progress>` 的 `aria-valuenow` / `aria-valuetext` 已在 `updateProgressBar()` 中同帧写入 | R10 §B | **与 R10 的要求一致**（R10 记录的 BUG-05 需复验，本轮看到的是已修版本） | 仅在 M8 改造时保持 |
| 13 | 本轮已读片段中**未见** `AudioContext` / 音效代码 | §3 | 是否已有音效实现**待核实** | 先核实再决定 §3 的落点 |
| 14 | 原生侧（`crates/desktop/**`）本轮未浏览 | GPUI `with_animation` / `App::reduce_motion` | 侧栏 160ms 收起、纸条 160ms 位移的实现方式与是否 oneshot **待核实** | M12；先查 `gpui-kit 0.9.0` API |

## 矛盾与缺口

**矛盾 / 张力**

1. **「位移用什么曲线」两派并存**：现状 easeOutQuint（纯减速）vs Carbon productive standard（带缓入）。前者「响应快」，后者「像轻质材料」。本报告按「opacity 用 enter、位移用 move」拆分，但这是一个**审美裁决**，需要主会话确认；M3 Expressive 的 spatial/effects 区分（源码注释）支持这种拆分。
2. **「可召回元素关闭用 standard」vs「退出必须加速」**：Carbon 自己的例外条款与常见的「exit 都要加速」建议冲突；本报告采信 Carbon 原文（有明确 side panel 举例）。若主会话更认同「所有关闭都加速」，则微墨条/注脚卡/工具条也要改 exit 曲线——代价是这些元素「消失」而不是「停在视图外」，与 DESIGN §3.2 的滞回语义相反。
3. **脉冲的实现路线**：CSS Custom Highlight API（现状，语义干净、无 DOM 节点）vs SVG 覆盖层（可合成、几何只算一次）。前者更优雅但每帧重算样式，后者更省但要自己维护 rect 与滚动同步。**先量化再决定**（§4）。
4. **氛围光要不要存在**：DESIGN §6.3 要求静止态 0 FPS 与「加载骨架、纸纹、灯光、播放状态图标全部静态」；而 `#ambient-light` 是一个有意的治愈元素。M7 的滚动驱动方案是两者的折中，但**如果主会话认为阅读面应当完全无装饰光**，则应直接删除该层而不是改造。
5. **Apple HIG 的 0.2 Hz 警告 vs 呼吸室 0.1 Hz**：不同量级，不构成直接冲突，但呼吸室若加任何视觉振荡都需复核。

**缺口 / 未核实**

- `web_search`（Exa）全程 429、`source_check` 未能使用 → **本轮无第三方交叉验证**，所有数字来自一手源（MDN BCD JSON、AOSP 生成令牌、Chromium 源码、docs.rs、Carbon/Apple/MDN 页面）。
- **Linear / Things / Arc 的实际曲线参数**：无任何公开一手来源（这些产品的动效参数不在公开设计系统里），本报告**不给出数值**。若需要，只能在实机上用 DevTools 录屏反推，标为社区/推断级。
- **项目所用 WebView2 运行时版本**未核实 → 决定 `timeline-scope`、`focusgroup`、`view-transition-name`、`LoAF` 的 `styleDuration`/`layoutDuration`（Chrome 158）是否可用。**建议在正文页打印一次 `navigator.userAgent` 的 Chromium 版本并写进验收记录。**
- `gpui-kit 0.9.0` 是否暴露 `Animation` / `with_animation` / `with_spring` / `App::reduce_motion`（上游 docs.rs latest 有，fork 未必）。
- `reader.ts` 中 `triggerPageTransition()` 的具体实现、`wakeAmbientBreath()` 的全部调用点、`requestHighlight()` 的乐观显影路径，本轮未逐行核对。
- 是否有既有音效实现（AudioContext / 原生音频）。
- Apple HIG 两页经 `r.jina.ai` 代理抓取，**未在原站逐字复核**；HIG 的 `Published Time: 2026-12-09` 与 `playing-audio` 的 Change log（2023-06-21 更新 visionOS）为代理文本中的原文，未二次核对。
- §3 的音效电平（−24 ~ −30 dBFS）与 §1 的「退出 = 进入 × 0.7」系数均为 **[推断]**，无一手依据，需实测/主观验收。
- 未做像素级实测：M5 的「scale 导致文本发虚」、M7 的光层幅度、M1 的 180ms 显影观感，都需要在真实窗口截图上验证。

## 来源清单

**保留（一手 / 权威）**

- [AOSP `StandardMotionTokens.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/StandardMotionTokens.kt)、[`ExpressiveMotionTokens.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ExpressiveMotionTokens.kt)、[`MotionScheme.kt`](https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/MotionScheme.kt) — M3 弹簧 damping/stiffness 数值与 spatial/effects 区分。
- [Carbon Design System — Motion](https://carbondesignsystem.com/elements/motion/overview/) — 六条曲线（standard/entrance/exit × productive/expressive）的 cubic-bezier 原文、六个时长令牌、「可召回元素用 standard」的例外条款、微交互自检清单。
- [Apple HIG — Motion](https://developer.apple.com/design/human-interface-guidelines/motion)（经代理）— 有目的地加动效、高频交互不加动效、可取消、动效可选、0.2 Hz 振荡警告、30–60fps。
- [Apple HIG — Playing audio](https://developer.apple.com/design/human-interface-guidelines/playing-audio)（经代理）— 静音模式只播显式发起音频、只调相对音量、macOS 通知声默认混音、重复声音随机化音高与音量。
- [W3C — Understanding SC 1.4.2 Audio Control](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html) — 3 秒规则、独立音量控制、不鼓励自动开始、G171。
- [MDN — View Transition API](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API) + [BCD `view-transition-name.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/view-transition-name.json) / [`view-transition.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/at-rules/view-transition.json) / [`api/Document.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/Document.json) — VT 各能力版本。
- [Chrome for Developers — Scroll-driven animations](https://developer.chrome.com/docs/css-ui/scroll-driven-animations) + [BCD `animation-timeline.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/animation-timeline.json) / [`animation-range.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/animation-range.json) — 主线程之外运行、声明顺序、`auto` 时长、`nearest` 的 containing-block 查找、`timeline-scope`、range 名称、scaleX 进度条。
- [BCD `easing-function.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/types/easing-function.json) / [`starting-style.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/at-rules/starting-style.json) / [`transition-behavior.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/transition-behavior.json) / [`interpolate-size.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/css/properties/interpolate-size.json) — `linear()` / `@starting-style` / `allow-discrete` / `interpolate-size` 版本与 Firefox 的部分实现说明。
- [MDN — Long animation frame timing](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Long_animation_frame_timing) + [BCD `PerformanceLongAnimationFrameTiming.json`](https://raw.githubusercontent.com/mdn/browser-compat-data/main/api/PerformanceLongAnimationFrameTiming.json) — LoAF 字段、200 条缓冲、各字段的 Chrome 版本。
- [Chromium `inspector_performance_agent.cc`](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/inspector/inspector_performance_agent.cc) — `Performance.getMetrics` 的全部指标名与 enable 语义。
- [devtools-protocol `browser_protocol.json`](https://raw.githubusercontent.com/ChromeDevTools/devtools-protocol/master/json/browser_protocol.json) — `HeadlessExperimental.beginFrame`（`hasDamage` / `interval` / `screenshot` / BeginFrameControl 限制）、`Page.startScreencast`（`everyNthFrame` 等）。
- [docs.rs `gpui::Animation`](https://docs.rs/gpui/latest/gpui/struct.Animation.html) / [`AnimationExt`](https://docs.rs/gpui/latest/gpui/trait.AnimationExt.html) / [`SpringConfig`](https://docs.rs/gpui/latest/gpui/struct.SpringConfig.html) / [`SpringAnimation`](https://docs.rs/gpui/latest/gpui/struct.SpringAnimation.html) / [gpui 索引](https://docs.rs/gpui/latest/gpui/) — 动画与弹簧 API 表面、`App::reduce_motion` 自动静态渲染且不调度帧、内置缓动函数。
- [web.dev — Avoid large, complex layouts and layout thrashing](https://web.dev/articles/avoid-large-complex-layouts-and-layout-thrashing) — 几何属性必触发 layout、整文档作用域、先读后写、Forced Reflow insight。
- [MDN — Autoplay guide](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Autoplay)、[`GainNode`](https://developer.mozilla.org/en-US/docs/Web/API/GainNode)、[`AudioBufferSourceNode`](https://developer.mozilla.org/en-US/docs/Web/API/AudioBufferSourceNode)、[`AudioContext`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext) — sticky activation、`block-webaudio` 默认 true、gain 需用 AudioParam 斜坡、`playbackRate` / `detune`。
- [easings.net `easingsFunctions.ts`](https://raw.githubusercontent.com/ai/easings.net/master/src/easings/easingsFunctions.ts) — `easeOutQuint` 的函数定义（用于我的等价性自算）。

**弃用 / 未采用**

- `developer.apple.com/design/human-interface-guidelines/{motion,playing-audio}` 直连 — JS 渲染，改用 `r.jina.ai` 只读代理。
- `zed-industries/gpui` 与 `zed-industries/zed` 的 `animation.rs` 多个候选路径 — 全部 HTTP 404，改用 docs.rs 的 API 文档与源码链接。
- `api.github.com` 目录列表 — 403 限流。
- `chromedevtools.github.io/devtools-protocol/tot/...` HTML 页 — JS 渲染，改用仓库里的 `browser_protocol.json`。
- `carbon-design-system/carbon` 的 `packages/motion/src/index.js` / `index.ts` — 404 / 仅 233 字符，改用 Carbon 官方文档页。
- View Transitions API 与 `interpolate-size` — 结论为**不采用**（理由见关键发现 6、8），故未展开实现细节。
