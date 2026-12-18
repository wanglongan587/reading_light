# R09 · 让「高级优雅」可持续的设计工程工作流与工具链（2026 增量）

> 增量基线：`docs/research/README.md`（2026-12-17）与 `docs/research/06-design-engineering-workflow.md`。本轮只写「更深、更新、可直接落地」的部分；06 已覆盖的结论（Storybook/Chromatic/Percy 选型、axe 覆盖率、Web Vitals）只在被新证据修正时重写。
> 本轮为只读研究：未修改任何代码或配置；仅新建本报告文件。
> 检索时间：2026-12（工具版本以 npm registry `latest` 与官方文档为准，日期与版本号均来自页面/registry 原文，未核实项标注「待核实」）。

---

## 摘要（5 条可执行结论）

1. **令牌真源可以立刻落地，且工具链已就绪**：DTCG 2025.10 是 Candidate Recommendation 且「considered stable」，Style Dictionary 已到 5.8.1（要求 Node ≥ 22，自动识别 DTCG），自定义 format 可直接吐出 Rust 常量。落地动作：新建 `design/tokens/glow.tokens.json`（DTCG 对象型颜色）+ `scripts/tokens-build.mjs` + `scripts/check-contrast.mjs`，CI 用 `git diff --exit-code` 锁生成物。**不要**引入 Tokens Studio / Supernova / Terrazzo——本项目没有 Figma 真源，多一个工具就多一个漂移点。
2. **对比度门禁继续用 WCAG 2.2 比值，APCA 只做旁证**：WCAG 3 现行发布稿明确写着「The contrast algorithm used in WCAG 3 is yet to be determined」，全文没有 APCA 字样。把 DESIGN.md §2.2 的 7.0 / 4.5 / 3.0 阈值写成脚本断言即可；APCA 只输出 Lc 供人看，不参与放行。
3. **视觉回归只押 Playwright 内建 `toHaveScreenshot`，不要新工具**：Lost Pixel 仓库已归档（`archived: true`，最后 push 2026-04-22），reg-suit / BackstopJS 仍在维护但与 Playwright 功能重叠。关键新事实：`stylePath` 会穿透 Shadow DOM **和内层 iframe**（v1.41+），这正好解决 EPUB iframe 的冻结问题；`animations` 默认已是 `"disabled"`、`caret` 默认 `"hide"`，所以 06 里手写的这两项其实可省。
4. **原生 GPUI 的「黄金 PNG」有两条现成路径，但都需要一次本地探针**：Zed 自带的 visual test runner 是 macOS-only（Metal），而新的跨平台 `HeadlessAppContext`（zed-industries/gpui）支持注入 `DirectWriteTextSystem` 并通过 `window.render_to_image()` 截图；但本项目锁的是 `gpui-kit = "=0.9.0"`，其 docs.rs 的 `Window` 页面**看不到** `render_to_image`。先花 0.5 天做探针（`gpui-kit/test-support` 下是否有 capture），失败则退到「真实窗口 CUA 截图 + AX 树」只存证、不做像素门禁。
5. **给 AI agent 的设计契约要机器可读**：`DESIGN.md` 已有 Google Labs 的开放格式（Apache-2.0，`version: alpha`）：YAML front matter / 内嵌 yaml 块 + 10 个固定章节 + `{colors.x}` 引用 + `@path#fragment` 外部引用 + linter 规则。建议把 `DESIGN.md` 的令牌表**从 tokens.json 生成**，并新增一份 `docs/DESIGN_REVIEW.md`（评审 rubric + 反模式清单）给 agent 读，避免 DESIGN.md 与代码双真源。

---

## 关键发现

### 1. DTCG 2025.10 已稳定，但 `tr.designtokens.org/format/` 现在是「不要实现」的预览稿
- **结论**：2025.10 版状态为 *Candidate Recommendation*，原文写「This specification is considered stable. Further updates will be provided in superseding specifications.」；而 `https://tr.designtokens.org/format/` 当前页面顶部是「This is a **preview draft** … Do not attempt to implement this version of the specification.」。实现必须锁定 `https://www.designtokens.org/tr/2025.10/`，不要用 `tr.designtokens.org/format/` 这个滚动地址。
- **来源**：[2025.10 Format Module](https://www.designtokens.org/tr/2025.10/format/)、[Technical Reports 列表](https://www.designtokens.org/technical-reports/)、[稳定版公告（2025-10-28）](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/)、[Publish 2025.10 PR](https://github.com/design-tokens/community-group/pull/340)
- **证据类型**：官方文档 ｜ **置信度**：高

### 2. DTCG 2025.10 的颜色是**对象型**，不是 hex 字符串
- **结论**：颜色 `$value` 形如 `{"colorSpace":"srgb","components":[0.8,0,0.4],"hex":"#cc0066"}`；`{colors.blue}` 这类花括号引用解析为**整个颜色对象**；`$type` 可在 group 层继承；令牌/组名不得含 `{ } .` 且不得以 `$` 开头；同路径覆盖是「整值替换」而非逐属性合并；group 支持 `$extends`（等价 JSON Schema `$ref`，深合并 + 本地覆盖）；文件扩展名建议 `.tokens` / `.tokens.json`，MIME `application/design-tokens+json`。
- **来源**：[2025.10 Format Module](https://www.designtokens.org/tr/2025.10/format/)
- **证据类型**：官方文档 ｜ **置信度**：高
- **对本项目的含义（推断）**：现有 `web/src/reader.css` 的 `:root{--paper:#f8fcff;…}` 手写十六进制不能直接当 DTCG 文件；需要一次性把九套空间 + 四色墨痕 + 语义色转成对象型 token。**待核实**：Style Dictionary 在 `usesDtcg: true` 下是否容忍字符串型颜色（本次未核对源码，按规范应使用对象型）。

### 3. Style Dictionary 5.8.1：Node ≥ 22、DTCG 原生、5.8 起开放 utils 便于写自定义 Rust format
- **结论**：registry `latest` 为 `style-dictionary@5.8.1`，`engines.node: ">=22.0.0"`。5.8.0 起通过 `style-dictionary/utils` 暴露 `stripMetaProps`、`formatJS`、`isColor`，并新增 `StopTransformError`（transform 抛它可跳过后续 transform 且保留已做的改动）；5.8.1 修掉「展开复合 token 时把 DTCG dimension/duration/color 拆成 `-value`/`-unit`」的问题（`fontSize`、`letterSpacing`、border width、shadow offset、transition delay 保持整体），并让「对象/数组值覆盖」变成整值替换。配置可直接用 JS（ESM）写 `hooks.formats` / `hooks.transforms`，`usesDtcg` 通常自动探测，`platforms.<name>.files[].options` 可传任意自定义字段给 format。
- **来源**：[registry: style-dictionary latest](https://registry.npmjs.org/style-dictionary/latest)、[CHANGELOG（main）](https://github.com/style-dictionary/style-dictionary/blob/main/CHANGELOG.md)、[Configuration 文档](https://styledictionary.com/reference/config/)、[Design Tokens 文档](https://styledictionary.com/info/tokens/)
- **证据类型**：官方文档 + 一手源码（CHANGELOG / registry 元数据） ｜ **置信度**：高
- **注意（矛盾）**：sd-transforms 的 README 仍写「examples assume latest version of this package & v4 style-dictionary」，而它自己的 `peerDependencies` 已是 `style-dictionary: ^5.0.0`。以 registry peer 依赖为准，README 示例滞后。

### 4. Tokens Studio 侧（sd-transforms 2.0.3）能力很强，但本项目不需要
- **结论**：`@tokens-studio/sd-transforms@2.0.3`（peer `style-dictionary ^5.0.0`）提供 `tokens-studio` preprocessor（对齐 DTCG 类型、可剔除单文件导出的父键）、`ts/resolveMath`、`ts/color/modifiers`（lighten/darken/mix/transparentize）、`ts/size/px` 等 transform，以及 `permutateThemes()` 做多维主题排列（mode × brand）。`expand` 已上移到 Style Dictionary 本体，Tokens Studio 类型需配 `expandTypesMap`。
- **来源**：[sd-transforms README](https://github.com/tokens-studio/sd-transforms)、[registry: @tokens-studio/sd-transforms latest](https://registry.npmjs.org/@tokens-studio/sd-transforms/latest)
- **证据类型**：一手源码（README / registry） ｜ **置信度**：高
- **对本项目的含义（推断）**：我们没有 Figma 变量真源，直接用 Style Dictionary 的多文件 `source` + 每主题一个 platform 就能覆盖「九空间 × 亮暗」，无需 Tokens Studio；`ts/color/modifiers` 的 lighten/darken 思路可借鉴用于**自定义主题派生**（见规格建议 §B4）。

### 5. Terrazzo 是 DTCG 原生替代方案，但不要与 Style Dictionary 并存
- **结论**：`@terrazzo/cli@2.11.0`（bin `tz` / `terrazzo`）在 DTCG 2025.10 规范正文中被列为「translation tool」示例之一。
- **来源**：[registry: @terrazzo/cli latest](https://registry.npmjs.org/@terrazzo/cli/latest)、[2025.10 Format §3.4](https://www.designtokens.org/tr/2025.10/format/)
- **证据类型**：官方文档 + registry ｜ **置信度**：中（未逐项核对 Terrazzo 的输出格式与插件生态）

### 6. WCAG 3 仍未选定对比度算法；APCA 不是标准的一部分
- **结论**：`https://www.w3.org/TR/wcag-3.0/` 现行稿在多处写「Editor's note: The contrast algorithm used in WCAG 3 is yet to be determined.」，且全文检索不到「APCA」；`apca-w3` 最新版 `0.1.9`（registry 元数据显示其发布时间戳为 2022 年，仓库自述「the only code that should be used」）。社区解读同样结论：合规仍看 WCAG 2.x，APCA 当第二意见。
- **来源**：[WCAG 3.0 TR](https://www.w3.org/TR/wcag-3.0/)、[Myndex/apca-w3](https://github.com/Myndex/apca-w3/)、[registry: apca-w3 latest](https://registry.npmjs.org/apca-w3/latest)、[Where APCA stands in WCAG 3 today（社区解读）](https://useuix.com/blog/apca-wcag-3-status)、[WCAG 3.0 publication history](https://www.w3.org/standards/history/wcag-3.0/)
- **证据类型**：官方文档 + 一手源码 + 社区反馈 ｜ **置信度**：高（对「未选定算法」）；中（对 APCA 的具体 Lc 阈值，本次未核对官方 lookup 表）

### 7. 视觉回归工具现状：Lost Pixel 已归档，reg-suit / BackstopJS 仍活跃
- **结论**：GitHub API 显示 `lost-pixel/lost-pixel` → `"archived": true`，`pushed_at: 2026-04-22T17:12:49Z`，stars 1681；`reg-viz/reg-suit` → `archived: false`，`pushed_at: 2026-12-09`；`garris/BackstopJS` → `archived: false`，`pushed_at: 2026-10-10`，stars 7209，open issues 579。
- **来源**：[api.github.com/repos/lost-pixel/lost-pixel](https://api.github.com/repos/lost-pixel/lost-pixel)、[…/reg-viz/reg-suit](https://api.github.com/repos/reg-viz/reg-suit)、[…/garris/BackstopJS](https://api.github.com/repos/garris/BackstopJS)
- **证据类型**：一手源码（GitHub API 原始字段） ｜ **置信度**：高
- **对本项目的含义（推断）**：06 报告里「是否需要云端评审层」的备选里，Lost Pixel 应直接剔除；reg-suit/BackstopJS 只有在需要「独立于 Playwright 的第二套基线」时才有意义，而双基线本身就是反模式。

### 8. Playwright `toHaveScreenshot` 的真实默认值与关键能力（比 06 更精确）
- **结论**：
  - 断言会「等到连续两次截图完全一致」再比较；仅 Playwright Test runner 可用。
  - `animations` 默认 `"disabled"`（有限动画快进到终态并触发 `transitionend`，无限动画取消到初态、截图后恢复）；`caret` 默认 `"hide"`；`scale` 默认 `"css"`；`threshold` 默认 `0.2`（YIQ 感知色差，0 严 1 松）；`maxDiffPixels` / `maxDiffPixelRatio` 默认未设。
  - `stylePath`（v1.41+）**穿透 Shadow DOM 并应用到内层 frame**——这是 EPUB iframe 场景的关键手段；`mask` 用 `maskColor`（默认 `#FF00FF`）覆盖元素包围盒，且对不可见元素也生效；`omitBackground` 可出透明底。
  - 快照名以 `.webp` 结尾即存无损 WebP；路径由 `snapshotPathTemplate` 控制。
  - 官方警告：渲染随宿主 OS、浏览器版本与设置、硬件、**电源（电池 vs 适配器）**、headless 模式变化，基线必须在同一环境生成。
- **来源**：[Visual comparisons](https://playwright.dev/docs/test-snapshots)、[PageAssertions API](https://playwright.dev/docs/api/class-pageassertions)
- **证据类型**：官方文档 ｜ **置信度**：高
- **修正 06**：06 建议显式写 `animations:'disabled', caret:'hide'`——它们本就是默认值；真正需要显式写的是 `threshold` / `maxDiffPixelRatio` / `stylePath` / `snapshotPathTemplate`。

### 9. UI 契约测试的正道是 ARIA 快照（v1.60+），不是像素
- **结论**：`expect(locator|page).toMatchAriaSnapshot(template)`（v1.60 起）把可访问树写成 YAML 模板；**模板是约束而非完整序列化**；比较大小写敏感、名称内空白归一化、**顺序敏感**、缩进决定嵌套；名称可用 `/regex/`；节点形如 `- role "name" [attr=value]`（`checked/disabled/expanded/level/pressed/selected…`）；无参调用会把快照存成独立 `.aria.yml`，位置由 `expect.toMatchAriaSnapshot.pathTemplate` / `snapshotPathTemplate` 决定。官方同时提醒快照测试的缺点：容易「不过脑接受变更」、大快照难定位差异、不适合高频变化内容。
- **来源**：[Snapshot testing (aria snapshots)](https://playwright.dev/docs/aria-snapshots)、[PageAssertions.toMatchAriaSnapshot](https://playwright.dev/docs/api/class-pageassertions)
- **证据类型**：官方文档 ｜ **置信度**：高
- **对本项目的含义（推断）**：DESIGN.md §2.3 的「可访问名称 / Tab 顺序 / 工具条单 Tab 入口 + roving tabindex」可以各写一条 aria 模板断言，把「读屏可读」从 CUA 人工走查变成 CI 门禁；EPUB 正文 iframe 需用 `frameLocator` 单独断言。

### 10. 原生 GPUI 截图：Zed 的两条路径 + 本项目必须先做探针
- **结论**：
  - Zed 的 `crates/zed/src/visual_test_runner.rs` 明确「**This tool is macOS-only**」，依赖 `VisualTestAppContext` + Metal；要点：不需要屏幕录制权限、窗口可放在屏外（`-10000,-10000`）、捕获的是不含系统窗口装饰的原始 GPUI 输出、确定性调度（`TestDispatcher`）+ 可控时钟（`advance_clock`）；基线目录 `crates/zed/test_fixtures/visual_tests`，`MATCH_THRESHOLD: f64 = 0.99`（「Images must match at least this percentage」），`UPDATE_BASELINE=1` 更新基线，`VISUAL_TEST_OUTPUT_DIR` 指定输出；tooltip 延迟常量必须与 `gpui/src/elements/div.rs` 的 `TOOLTIP_SHOW_DELAY`（500ms）一致。
  - 新的跨平台 `HeadlessAppContext`（zed-industries/gpui）文档写明：替代 macOS-only 的 `HeadlessMetalAppContext`，用 `TestPlatform` + 可注入 `PlatformTextSystem`（**Windows 用 `DirectWriteTextSystem`**）获得真实字形测量；可选传入 renderer factory 以启用真实 GPU 渲染，`capture_screenshot(window)` 内部调用 `window.render_to_image()` 返回 `BgraImage`；`open_window` 用 `show: false`；`SEED` 环境变量控制 `TestDispatcher` 种子。
  - 但本项目 `crates/desktop/Cargo.toml` 锁的是 `gpui-kit = "=0.9.0"`（其 `Window` 来自 `gpui-pre 0.3.11`），docs.rs 的 `Window` 页面**未出现** `render_to_image`，crate 根页也未列出 `TestAppContext`。docs.rs 默认 feature 构建，`#[cfg(any(test, feature = "test-support"))]` 项可能不显示——因此**不能据此断定不存在**，需要本地探针。
- **来源**：[visual_test_runner.rs](https://github.com/zed-industries/zed/blob/main/crates/zed/src/visual_test_runner.rs)、[headless_app_context.rs（zed-industries/gpui）](https://github.com/zed-industries/gpui/blob/main/crates/gpui/src/app/headless_app_context.rs)、[Screenshot testing #45259 提交](https://github.com/zed-industries/zed/commit/8c0b088366545e5050711066a4be666266f28110)、[gpui-kit 0.9.0 docs（Window / crate root）](https://docs.rs/gpui-kit/0.9.0/gpui_kit/)、本仓库 `crates/desktop/Cargo.toml`
- **证据类型**：一手源码 + 官方文档 + 本地代码 ｜ **置信度**：高（Zed 侧事实）/ 中（本项目可用性，需探针）

### 11. GPUI 自带「减动即静帧」的动画 API，正好对上 DESIGN.md §6.3
- **结论**：`gpui_kit::AnimationExt` 提供 `with_animation(id, Animation, animator)`、`with_animations(...)`、`with_spring(id, SpringAnimation<T>, animator)`；文档明确「Animations rendered through this trait automatically respect `App::reduce_motion`：置位时元素以静态状态渲染（一次性动画取终态、循环动画取起始态）且**不调度任何动画帧**」；`with_spring` 的元素 ID 跨目标变化保留位置与速度，新挂载的弹簧默认从目标值开始，除非用 `SpringAnimation::from` 指定起点。`Window::request_animation_frame` 的文档也要求：纯装饰动画应改用 `with_animation`，直接调用时需自行检查 `App::reduce_motion` 并跳过请求。
- **来源**：[AnimationExt（gpui-kit 0.9.0）](https://docs.rs/gpui-kit/0.9.0/gpui_kit/trait.AnimationExt.html)、[Window（gpui-kit 0.9.0）](https://docs.rs/gpui-kit/0.9.0/gpui_kit/struct.Window.html)
- **证据类型**：官方文档（docs.rs 生成自源码） ｜ **置信度**：高
- **对本项目的含义（推断）**：`crates/desktop/src/prism.rs` 里自建的 `MotionEngine`（`last_frame: Instant` + 指针平滑）应逐步收敛到 `with_animation` / `with_spring`，否则「静止态 0 FPS」「减动取消位移」两条契约只能靠人工纪律维持。

### 12. 动效库现状（2026-12 registry）：本项目仍应「零库」
- **结论**：`motion@15.0.3`（文档：混合引擎，优先 Web Animations API + ScrollTimeline 跑到 120fps，需要弹簧/可打断关键帧/手势时才回落 JS；物理属性默认弹簧、视觉属性默认 tween；`motion/react` 导入）；`gsap@3.15.1`（自 2025-04-30 起 Webflow 宣布 GSAP 100% 免费，含 SplitText/MorphSVG 等全部插件，商用亦可）；`animejs@5.1.0`（文档模块：timer / animation / timeline / animatable / draggable / layout / scope / svg / text / easings / WAAPI / engine / adapters）；`popmotion@11.0.5`（registry 时间戳为 2022 年，视为停更）。
- **来源**：[registry: motion](https://registry.npmjs.org/motion/latest)、[Motion for React 快速开始](https://motion.dev/docs/react-quick-start)、[registry: gsap](https://registry.npmjs.org/gsap/latest)、[Webflow 公告（2025-04-30）](https://webflow.com/blog/gsap-becomes-free)、[GSAP 3.13 release](https://gsap.com/blog/3-13/)、[registry: animejs](https://registry.npmjs.org/animejs/latest)、[Anime.js 文档](https://animejs.com/documentation/)、[registry: popmotion](https://registry.npmjs.org/popmotion/latest)
- **证据类型**：官方文档 + registry ｜ **置信度**：高（版本与许可）/ 中（性能与体验主张，属厂商自述）
- **对本项目的含义（推断）**：阅读面的动效只有 140–200ms 的 transform/opacity 过渡，CSS 已足够；引入 30–70KB 级库只会增加「静止态是否真的 0 帧」的验证成本。电台舞台已有自己的 RAF 管线，也不该混用。

### 13. View Transitions：能力变强了，但对「阅读位置不能丢」的场景是陷阱
- **结论**：MDN 现已同时覆盖同文档（`document.startViewTransition()`）与跨文档（`@view-transition`、`pagereveal`/`pageswap` 事件、`<link rel="expect">`）两条路径，新增 `view-transition-class`、`view-transition-scope`、`ViewTransitionTypeSet`、`CSSViewTransitionRule`，并提供 `ViewTransition.skipTransition()`。MDN 同时点明历史痛点包含**可访问性问题：阅读位置丢失、焦点混乱、live region 异常播报**（新旧内容同时在 DOM 中）。
- **来源**：[View Transition API（MDN）](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API)
- **证据类型**：官方文档 ｜ **置信度**：高
- **对本项目的含义（推断）**：书页内的任何状态切换都必须保住 CFI、滚动锚点与焦点（DESIGN.md §4.1、§7.2），因此**阅读面禁用 View Transitions**；书房/手账的原生外壳切换本来就不走 WebView，也不受益。结论：本项目暂不需要 VT。**待核实**：项目所用 WebView2 运行时版本对 VT 的支持程度（本次未核对）。

### 14. 让 agent「看见」界面的官方姿势：截图只用来看，快照用来操作
- **结论**：Playwright MCP 文档对 `browser_take_screenshot` 的定位是「Screenshots are for looking at, not for acting on — use `browser_snapshot` to get refs to interact with」；参数含 `target`（元素 ref/选择器）、`type`（png/jpeg/webp）、`filename`、`fullPage`（不能与 `target` 同用）、`scale`（`css` 默认 / `device` 高分屏）；**省略 `filename` 时图片会内联进工具返回，模型才「看得见」**，可用 `--image-responses=omit` 关闭。官方给出的分工表：交互→快照；验证视觉布局→截图；canvas/图表→截图；记录 bug→截图；理解结构/读文本→快照。Vision mode 文档补充：默认基于可访问性树更可靠也更省 token，只在树覆盖不到时才用视觉点击。
- **来源**：[Playwright MCP · Screenshots](https://playwright.dev/mcp/tools/screenshots)、[Vision Mode](https://playwright.dev/mcp/vision-mode)
- **证据类型**：官方文档 ｜ **置信度**：高
- **对本项目的含义（推断）**：README §4 已装好 Playwright MCP（25 tools）。给 agent 的任务书要写死这条分工，否则会出现「按截图坐标点按钮」这类不可复现操作。

### 15. 对抗式设计评审有可抄的协议（社区），核心是「生成与评估分离 + 证据化」
- **结论**：社区 `agentic-design-system` 的 `adversarial-design-review` 工作流要点：由**没有写过这段代码的独立 context** 评审；评审看**像素证据（截图 + evidence.json）而不是源码**；每条 finding 必须带 category / severity / rubric row / state / breakpoint / 精确 artifact / 具体目标（或归一化区域）/ observation / evidence；覆盖台账要求每个诊断类别标 `clear` / `finding` / `not reviewed`，**证据不足只能标 not reviewed，不许标 clear**；结论枚举 `satisfied` / `needs_revision` / `max_iterations` / `failed`；**构建者不得推翻评审者**；必须先跑「邻近动作一致性检查」（状态文案与可见按钮是否矛盾）；缺交互回执（初始焦点、Tab 收敛、Esc、焦点返回、背景 inert）时直接 blocked。
- **来源**：[adversarial-design-review.md](https://github.com/aa-on-ai/agentic-design-system/blob/main/workflows/adversarial-design-review.md)
- **证据类型**：社区反馈 ｜ **置信度**：中（单一社区仓库，无独立可靠性评估）
- **对本项目的含义（推断）**：可直接借它的**结构**（证据字段 + 覆盖台账 + verdict 枚举 + 禁止自我推翻），内容换成 DESIGN.md 的反模式清单与 §8 的 34 项能力。

### 16. 给 agent 读的 DESIGN.md 已有开放格式（Google Labs，alpha）
- **结论**：`google-labs-code/design.md` 定义「markdown 散文 + 机器可读 YAML 令牌」的自包含文件：令牌可放 YAML front matter 或穿插的 ```yaml 代码块（多个块会合并成同一棵令牌树，**同一顶层键重复定义是错误**）；10 个固定章节顺序 Overview / Colors / Typography / Layout / Elevation & Depth / Shapes / Motion & Micro-interaction / Voice & Content Strategy / Components / Do's and Don'ts；引用语法 `{colors.primary-60}`；散文里的外部引用是「整段内容形如 `@path[#fragment]` 的行内 code」，一律相对 DESIGN.md 所在目录解析，越界或以 `/` 开头是 error，缺失目标/锚点是 warning；linter 还会拒绝「扁平键与分组键扁平化后同名」的冲突与重复章节标题；未知内容有明确宽容表（未知章节保留、未知令牌名接受、未知组件属性 warning）。Motion 章节要求**按用途命名**（`state-change` / `surface-enter` / `surface-exit`）而非速度命名，并写明「honor `prefers-reduced-motion`、避免触发重排的属性，优先 transform 与 opacity」。
- **来源**：[design.md 仓库](https://github.com/google-labs-code/design.md/)、[docs/spec.md](https://github.com/google-labs-code/design.md/blob/main/docs/spec.md)、[Shopify 的 DESIGN.md 用法](https://shopify.dev/docs/storefronts/themes/agentic-workflows/design-md)
- **证据类型**：官方文档（一手 spec） ｜ **置信度**：高（格式事实）；格式版本为 `alpha`，字段仍可能变
- **对本项目的含义（推断）**：本项目 `DESIGN.md` v2.3 是「散文 + Markdown 表格」，agent 只能读不能验。把 §2.1/§2.2/§2.3/§6.3 的数值**从 tokens.json 生成**成 YAML 块，DESIGN.md 立刻变成可 lint 的契约。

### 17. 生成式设计工具（2026）：能产出稿，但不适合当本项目真源
- **结论**：Google Stitch 于 2026-03-18 宣布演进为「AI-native software design canvas」，可从自然语言产出高保真 UI 并导出（含 DESIGN.md）；Figma Make / v0 等仍在迭代。各家对比文章均基于厂商文档与定价页，属编辑判断而非实测基准。
- **来源**：[Google 官方博客（2026-03-18）](https://blog.google/innovation-and-ai/models-and-research/google-labs/stitch-ai-ui-design/)、[ToolPotion 对比（2026-12-16）](https://toolpotion.ai/en/blog/figma-make-vs-stitch-vs-v0-ui-design)、[troiana 对比（2026-11-28）](https://troiana.net/insights/ai-ui-design-tools/)
- **证据类型**：官方文档（Stitch 公告）+ 评测（编辑型对比） ｜ **置信度**：中
- **对本项目的含义（推断）**：本项目界面是 Rust GPUI 原生 + 一个 EPUB WebView，生成式设计工具产出的是 React/HTML 稿，落地成本高于收益。边界应写成：**生成式工具与 agent 只能提候选；令牌、对比度门禁、截图基线与人工签字才是放行条件。**

### 18. 依赖版本基线（用于升级评估）
- **结论**：`@playwright/test@1.66.1`（本项目锁 `1.65.1`）；`@axe-core/playwright@4.14.1`（依赖 `axe-core ~4.14.1`，peer `playwright-core >= 1.0.0`）；`colorjs.io@0.7.1`（sd-transforms 的依赖，可直接用于对比度计算）；`style-dictionary@5.8.1`；`@tokens-studio/sd-transforms@2.0.3`；`@terrazzo/cli@2.11.0`；`motion@15.0.3`；`gsap@3.15.1`；`animejs@5.1.0`；`popmotion@11.0.5`；`apca-w3@0.1.9`。
- **来源**：各包 `https://registry.npmjs.org/<pkg>/latest`
- **证据类型**：一手源码（registry 元数据） ｜ **置信度**：高

---

## 可直接落地的规格建议

### A. 令牌流水线（唯一真源 → CSS + Rust + 主题包）

**A1. 目录与职责**

```
design/
  tokens/
    core.tokens.json        # 语义色（双极性）、墨痕四色、字体、间距、动效
    spaces/<id>.tokens.json # 九套空间：backdrop/paper/ink/muted/accent + 派生
    budgets.json            # 体积/时长/帧预算（供 check-budgets 读取）
scripts/
  tokens-build.mjs          # Style Dictionary：CSS 变量 + Rust 常量 + 主题包
  check-contrast.mjs        # WCAG 2.2 比值门禁 + APCA 旁证
  check-tokens-drift.mjs    # git diff --exit-code 包装
web/src/generated/tokens.css
crates/desktop/src/ui/generated_tokens.rs
```

**A2. `core.tokens.json`（DTCG 2025.10 形态，颜色用对象型）**

```json
{
  "$description": "Glow Reading 语义令牌（双极性）。数值真源，DESIGN.md §2 由本文件生成。",
  "color": {
    "$type": "color",
    "semantic": {
      "danger":  { "$value": {"colorSpace":"srgb","components":[0.706,0.239,0.173],"hex":"#B43D2C"}, "$description": "删除确认/校验错误/失败态" },
      "success": { "$value": {"colorSpace":"srgb","components":[0.169,0.420,0.290],"hex":"#2B6B4A"} },
      "warning": { "$value": {"colorSpace":"srgb","components":[0.553,0.333,0.102],"hex":"#8D551A"} }
    },
    "highlight": {
      "amber": { "$value": {"colorSpace":"srgb","components":[0.620,0.369,0.086],"hex":"#9E5E16"}, "$description": "fill-opacity 0.24(亮)/0.30(暗)" },
      "sage":  { "$value": {"colorSpace":"srgb","components":[0.173,0.451,0.322],"hex":"#2C7352"} },
      "rose":  { "$value": {"colorSpace":"srgb","components":[0.686,0.271,0.337],"hex":"#AF4556"} },
      "prism": { "$value": {"colorSpace":"srgb","components":[0.302,0.369,0.569],"hex":"#4D5E91"} }
    }
  },
  "motion": {
    "state-change":  { "$type": "transition", "$value": { "duration": {"value":140,"unit":"ms"}, "delay": {"value":0,"unit":"ms"}, "timingFunction": {"$type":"cubicBezier","$value":[0.22,1,0.36,1]} } },
    "surface-enter": { "$type": "transition", "$value": { "duration": {"value":200,"unit":"ms"}, "delay": {"value":0,"unit":"ms"}, "timingFunction": {"$type":"cubicBezier","$value":[0.22,1,0.36,1]} } },
    "reduced":       { "$type": "duration",   "$value": {"value":100,"unit":"ms"}, "$description": "减动时仅允许 ≤100ms 淡入或立即呈现" }
  }
}
```

> `components` 为 0–1 的 sRGB 分量；`hex` 字段与分量必须一致，脚本需校验二者互逆（误差 < 1/255）。**待核实**：SD 5.8.1 对 `cubicBezier` 作为 `timingFunction` 嵌套值的解析细节，落地时以实际 build 结果为准。

**A3. `scripts/tokens-build.mjs`（Style Dictionary 5.8.1，Node ≥ 22）**

```js
import StyleDictionary from 'style-dictionary';
import { formatJS, isColor } from 'style-dictionary/utils';   // 5.8.0+ 开放
import { mkdir, writeFile } from 'node:fs/promises';

const SPACES = ['forest','paper','totoro','spirited','howl','kiki','night','lantern','prism'];

const rustFormat = ({ dictionary, file }) => {
  const lines = [
    '// @generated by scripts/tokens-build.mjs — DO NOT EDIT.',
    '// 真源：design/tokens/**.tokens.json',
    '#![allow(dead_code)]',
    '',
  ];
  for (const t of dictionary.allTokens) {
    const name = 'T_' + t.path.join('_').toUpperCase().replace(/[^A-Z0-9]/g, '_');
    if (isColor(t)) {
      const hex = (t.$value?.hex ?? t.value?.hex ?? '').replace('#', '');
      lines.push(`pub const ${name}: u32 = 0x${hex.toUpperCase()};`);
    } else if (typeof t.value === 'number') {
      lines.push(`pub const ${name}: f32 = ${t.value.toFixed(3)};`);
    } else {
      lines.push(`pub const ${name}: &str = ${JSON.stringify(String(t.value))};`);
    }
  }
  return lines.join('\n') + '\n';
};

const configs = SPACES.map((id) => ({
  source: ['design/tokens/core.tokens.json', `design/tokens/spaces/${id}.tokens.json`],
  usesDtcg: true,
  hooks: { formats: { 'rust/consts': rustFormat } },
  platforms: {
    css: {
      transforms: ['name/kebab'],
      buildPath: 'web/src/generated/',
      files: [{ destination: `tokens.${id}.css`, format: 'css/variables',
                options: { outputReferences: false } }],
    },
    rust: {
      transforms: ['name/constant'],
      buildPath: 'crates/desktop/src/ui/',
      files: [{ destination: `generated_tokens_${id}.rs`, format: 'rust/consts' }],
    },
  },
}));

for (const cfg of configs) {
  const sd = new StyleDictionary(cfg);
  await sd.cleanAllPlatforms();
  await sd.buildAllPlatforms();
}
```

- 生成物全部带 `@generated` 头；**CI 禁止手改**：`node scripts/tokens-build.mjs && git diff --exit-code -- web/src/generated crates/desktop/src/ui`。
- 主题包（`.glowtheme` 导出，DESIGN.md §8 编号 08）直接由同一份 tokens 序列化，避免「导出包与内置主题两套数值」。
- 一次性迁移成本：把 `web/src/reader.css` 现有 `:root` 变量与 `BridgeTheme` 字段对齐到 tokens（见差距 §D2）。

**A4. 对比度门禁 `scripts/check-contrast.mjs`（用 `colorjs.io@0.7.1`，无需新依赖）**

| 检查项 | 阈值（DESIGN.md §2.2） | 失败处理 |
|---|---|---|
| `text` / `paper` | ≥ 7.0 | block |
| `muted`、`accent`（对 `paper` 与 `backdrop`） | ≥ 4.5 | block |
| 实心主键反白（`paper` on `accent`） | ≥ 4.5 | block |
| 焦点环、输入边界、滑块、滚动条、必要图形 | ≥ 3.0 | block |
| 墨痕填充（`fill-opacity` 0.24/0.30 合成后） | 记录实际合成色并对 `paper` 复算 | block |
| 暖光滤镜 / 透明层叠加后的最终合成色 | 逐层 `color-mix` 复算 | block |
| APCA `Lc`（`apca-w3@0.1.9`） | **仅输出，不判定** | 报告 |

- 判定公式必须与 DESIGN.md 一致：sRGB 分量归一化 → `c ≤ 0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4` → `L = 0.2126R + 0.7152G + 0.0722B` → `(Lmax+0.05)/(Lmin+0.05)`，**未四舍五入前判定**，禁止比较 RGB 整数。
- 自定义主题（编号 08）走同一脚本：先按门槛派生，不合格则拒绝保存并列出不合格色对。

**A5. 暗色派生（自定义主题 / 昼夜随动）**

- 派生顺序（借鉴 sd-transforms 的 color modifier 思路，但固定为确定性规则）：保持色相 → 在 OKLCH 中把 `L` 映射到目标带（背景 L∈[0.16,0.22]，纸面比背景高 0.02–0.04，正文 L∈[0.88,0.94]）→ 饱和度上限 0.8（HSL < 80% 的既有约束）→ 跑 A4 校验 → 不合格则沿 L 方向二分直到达标或判定不可派生。
- 派生结果**不写回 tokens**，只作为「自定义主题运行时派生」；官方九套空间仍是手写真源。

### B. 视觉回归与质量门禁

**B1. Playwright 配置（基于已核实的默认值，只写需要覆盖的项）**

```ts
// web/playwright.config.ts 增量
export default defineConfig({
  expect: {
    toHaveScreenshot: {
      threshold: 0.1,            // 默认 0.2；正文细字建议收紧
      maxDiffPixelRatio: 0.002,   // 默认未设；只吸收抗锯齿噪声
      scale: 'css',               // 默认值，显式写出以防被改
      stylePath: './tests/visual/freeze.css', // v1.41+：穿透 Shadow DOM 与内层 iframe
    },
    toMatchAriaSnapshot: { pathTemplate: '{testDir}/__aria__/{projectName}/{arg}{ext}' },
  },
  snapshotPathTemplate: '{testDir}/__screenshots__/{platform}/{projectName}/{arg}{ext}',
  projects: [ /* 现有 reader / radio-webgl / radio-fallback 之外新增 */ ],
});
```

`tests/visual/freeze.css`（冻结动态层，避免 flaky）：

```css
#ambient-light, #paper-vignette, #warm-filter { animation: none !important; transition: none !important; }
#reading-progress { visibility: hidden; }   /* 进度条宽度随 CFI 抖动 */
iframe { caret-color: transparent; }
```

- 截图前 `await page.mouse.move(-1, -1)` 消除 hover 态（官方建议）。
- 基线只在**同一台机器/同一 Chromium**生成；跨平台不共享 PNG（官方明确渲染随 OS/硬件/电源/headless 变化）。
- CI 规则：`--update-snapshots` **禁止在 CI 运行**；快照变更必须走独立 PR，并由设计负责人 codeowner 审批。

**B2. 视觉用例集合（smoke 级 15–20 张，不做全排列）**

| 维度 | 取值 |
|---|---|
| 主题 | 九套各 1 张默认页；`forest` / `night` 加做状态页 |
| 视口 | 900×680（现有）、1024×720（DESIGN 最小窗）、1280×800 |
| 语言 | zh-CN / en-US（只对 `forest`） |
| 状态 | 默认、选区+微墨条、纸边注脚、回响纸条、错误态、空态 |
| 缩放 | 200%（只对 `forest` + `night`） |

**B3. 原生 GPUI 基线：先探针，再决定门禁等级**

探针（0.5 天，只读验证，不改产品代码）：

1. 在 `crates/desktop` 的 `ui-test` feature（已映射到 `gpui-kit/test-support`）下尝试调用窗口离屏渲染/截图 API（Zed 侧叫 `window.render_to_image()` / `HeadlessAppContext::capture_screenshot`），编译并导出一张 1024×720 PNG。
2. 若存在：连续跑 5 次，用 `image` crate（本项目已依赖 `image = "0.25"`，`png` feature）做逐像素比较，统计抖动率；抖动率 < 0.1% 才允许做像素门禁，阈值参考 Zed 的 `MATCH_THRESHOLD = 0.99`。
3. 若不存在：原生层**只存证不判定**——真实窗口 CUA 截图 + AccessKit 树导出，作为 PR 附件；像素门禁只覆盖 WebView。

**B4. UI 契约测试（ARIA 快照，v1.60+）**

```ts
// 工具条：单 Tab 入口 + 方向键循环（DESIGN.md §2.3）
await expect(page.locator('#zen-bar')).toMatchAriaSnapshot(`
  - toolbar "阅读工具":
    - button "目录"
    - button "全书搜索"
    - button "排版"
    - button "划线"
    - button "专注"
    - button "更多"
`);

// 可访问名称与状态（示例：微墨条三组）
await expect(page.locator('#selection-pill')).toMatchAriaSnapshot(`
  - button "琥珀色划线"
  - button "鼠尾草色划线"
  - button "玫瑰色划线"
  - button "靛蓝划线"
  - button "纸边注脚"
  - button "页边回响"
`);
```

- 模板是**约束**：只写关键节点，别整树 dump（官方警告大快照难定位差异）。
- 键盘路径（Tab 顺序、Esc 逐层退）用 `page.keyboard` + `toBeFocused()` 断言，不用快照。

### C. AI agent 参与设计的闭环

**C1. 分工（写进任务书）**

| 目的 | 工具 | 依据 |
|---|---|---|
| 交互、读文本、理解结构 | `browser_snapshot`（可访问性树 refs） | 官方：截图不可用于操作 |
| 判断布局/裁切/重叠/换行 | `browser_take_screenshot`（**不传 `filename`**，图片内联返回） | 官方：省略 filename 才内联 |
| canvas/图表/电台舞台 | 截图（必要时 `scale: "device"`） | 官方 |
| 性能与控制台 | Chrome DevTools MCP | README §4 已装 |

**C2. 对抗式评审提示词模板（借社区协议结构，换成本项目 rubric）**

```
角色：独立设计评审者。你没有写过这段代码，只看证据。
输入：截图（PNG）、aria 快照、DESIGN.md §2/§6.3、docs/UI_TRIAGE_CONTRACT.md 编号。
禁止：读实现源码后替作者解释；禁止无证据的「感觉不好」。

逐项输出 finding：
  category: hierarchy | spacing | typography | color-contrast | state | motion | a11y | anti-slop
  severity: blocker | major | minor
  state: default | hover | focus | empty | loading | error | locked | reduced-motion
  breakpoint: 900x680 | 1024x720 | 1280x800 | 200%
  artifact: 文件名 + 归一化区域 [x0,y0,x1,y1]
  observation: 一句话可复核现象
  evidence: 引用截图/快照/度量

覆盖台账：每个 category 一行，状态只能是 clear / finding / not reviewed。
  证据不足一律 not reviewed，禁止写 clear。
verdict: satisfied | needs_revision | max_iterations | failed
若非 satisfied，附「可测试的下一轮修改指令」，逐条对应 blocker/major id。
```

**C3. 边界（防止 AI-slop 与漂移）**

- 生成式设计工具（Stitch / Figma Make / v0）产出**只当候选稿**，不进仓库；
- 任何 agent 改动必须过：令牌漂移门禁 → 对比度门禁 → ARIA 契约 → 截图基线 diff → 人工签字；
- agent 不得自行 `--update-snapshots` 或改 `DESIGN.md` 阈值。

### D. 动效工程

**D1. 动效令牌表（与 DESIGN.md §6.3 对齐，命名改为「按用途」）**

| 令牌 | 时长 | 曲线 | 允许属性 | 减动时 |
|---|---|---|---|---|
| `state-change` | 140ms | `cubic-bezier(0.22,1,0.36,1)` | transform / opacity / clip-path | ≤100ms 淡入或立即呈现 |
| `surface-enter` | 200ms | 同上 | 同上 | 同上 |
| `surface-exit` | 160ms | 同上 | 同上 | 同上 |
| 选区→微墨条 | ≤140ms | 同上 | transform / opacity | 立即呈现 |
| 墨痕显影 | ≤180ms | 同上 | opacity（底层色） | 立即呈现 |
| 电台舞台 | 按需 | 场景自管 | — | 取一帧后停止 |

- 禁止：`transition: all`、逐帧改宽高/边距、装饰性循环、呼吸式骨架、无条件自调度帧。
- 验收：转场结束 + 无输入后连续 10 秒，`motion_frame_requests` 增量与实际重绘均为 0（DESIGN.md §6.3）。

**D2. GPUI 侧（用官方 API 替代自研引擎）**

```rust
use gpui_kit::*;

// 一次性入场：减动时自动渲染终态且不调度任何帧
div().with_animation(
    ElementId::Name("echo-note".into()),
    Animation::new(Duration::from_millis(200)).with_easing(ease_out_cubic),
    |el, t| el.opacity(t),
);

// 弹簧：ID 保留位置与速度；需要从中间值起步时用 SpringAnimation::from
div().with_spring(
    ElementId::Name("drawer-x".into()),
    SpringAnimation::from(px(24.), px(0.)),
    |el, x| el.left(x),
);
```

- 不要用 `window.request_animation_frame()` 做装饰动画；确需使用时要自行检查 `App::reduce_motion` 并跳过（官方文档要求）。
- `crates/desktop/src/prism.rs` 的 `MotionEngine`（`last_frame: Instant`）建议分三步收敛：① 标记为「仅电台/呼吸室可用」；② 桌面静态面改用 `with_animation`；③ 删除指针平滑这类持续追踪。

### E. 设计文档与契约

**E1. DESIGN.md 机器可读化（不引入双真源）**

- 保留 `DESIGN.md` v2.3 的散文与验收表；把 §2.1 九空间表、§2.2 语义色表、§2.3 排版表、§6.3 动效表**改为由 tokens 生成**的 YAML 块（`scripts/tokens-build.mjs` 追加一个 `design-md` platform）。
- 章节顺序向 design.md 规范靠拢（Overview / Colors / Typography / Layout / Elevation / Shapes / Motion / Voice / Components / Do's and Don'ts），本项目特有的「三页空间契约」「隐私」等作为**额外章节保留**（规范对未知章节是「保留、不报错」）。
- 新增 `docs/DESIGN_REVIEW.md`：状态矩阵 + 反模式清单 + 评审 rubric（与 C2 模板字段一一对应）。
- 令牌引用统一 `{color.semantic.danger}`；外部引用用 `@docs/UI_TRIAGE_CONTRACT.md#...`。

**E2. 契约测试清单（自动化）**

| 契约 | 手段 |
|---|---|
| 可访问名称 | aria 快照模板 |
| 角色与状态（`aria-valuenow/valuetext`、pressed、expanded） | aria 快照 `[attr=value]` |
| 键盘路径与焦点顺序 | `page.keyboard` + `toBeFocused()` |
| Esc 逐层退 | 逐步断言当前阻塞层数量（DESIGN.md §1.2） |
| 强制颜色 / 减动 | `page.emulateMedia({ reducedMotion: 'reduce', colorScheme })` + 断言静态终态 |
| 原生 AccessKit 树 | 既有 CUA/AX 走查，导出树快照入 PR |

### F. 门禁按投入产出排序（建议执行顺序）

| 优先级 | 门禁 | 成本 | 收益 |
|---|---|---|---|
| P0 | `tokens-build` + `git diff --exit-code`（令牌单一真源） | 1–2 天 | 消除 CSS/Rust/DESIGN 三处漂移，后续所有门禁的地基 |
| P0 | `check-contrast`（WCAG 2.2 比值，9 空间 + 4 墨痕 + 语义色） | 0.5 天 | 直接保护「高级感」里最可量化的部分 |
| P0 | 冻结 CSS + 3–5 张 WebView 截图基线（`forest`/`night`） | 0.5 天 | 立刻挡住「重排后空白/裁切」类回归 |
| P1 | ARIA 契约测试（工具条、微墨条、抽屉） | 1 天 | 把读屏可达性从人工走查变成 CI |
| P1 | GPUI 离屏截图探针 → 决定是否做原生像素门禁 | 0.5 天 | 明确原生层能自动化到什么程度 |
| P1 | `docs/DESIGN_REVIEW.md` + 评审提示词模板 | 0.5 天 | 让 agent 与人的评审用同一套 rubric |
| P2 | 九空间 × 关键状态截图矩阵（15–20 张） | 1–2 天 | 主题回归保护 |
| P2 | 动效/预算门禁（`design/budgets.json`：时长、0 FPS、体积） | 1–2 天 | 保护「静止态 0 FPS」与体积 |
| P3 | DESIGN.md 令牌块自动生成 + lint | 1 天 | 文档与代码永不脱节 |
| P3 | 升级 `@playwright/test` 1.65.1 → 1.66.1 | 0.5 天（含回归） | 新断言/修复，需先跑全量 green |

---

## 与现有实现的差距

| # | 现状（代码/文档路径） | 本轮建议 | 差距性质 |
|---|---|---|---|
| D1 | README §3.1 明确「尚未建立 `design/tokens/glow.tokens.json` → CSS/Rust 生成链路」 | A1–A3 全套 | **未开始**（06 已提出，本轮给出可直接抄的配置与格式） |
| D2 | `web/src/reader.css` 第 1 行手写 `:root{--paper:#f8fcff;--ink:#1a324c;--muted-ink:#4a627a;--accent:#1f66a6;…}`，`html[data-dark="yes"]` 再覆写墨痕色 | 由 tokens 生成；并核对与 DESIGN.md §2.1 的一致性 | **疑似数值漂移**：CSS 默认 `--muted-ink:#4a627a`，而 DESIGN.md `forest` 的 Muted Text 为 `#425F7D`。运行时是否被 `BridgeTheme`（`configure`/`open`）覆盖**待核实**；若未被覆盖即是对比度与观感的隐性偏差 |
| D3 | `web/playwright.config.ts`：`workers: 1`、`fullyParallel: false`、viewport 900×680、`screenshot: 'only-on-failure'`，**无 `expect.toHaveScreenshot`、无 `snapshotPathTemplate`、无 visual project** | B1–B2 | **未接入**截图基线（与 06 结论一致，本轮补齐了确切参数与冻结 CSS 方案） |
| D4 | `web/package.json`：`@playwright/test 1.65.1`，**无 `@axe-core/playwright`**，无 tokens 相关依赖 | 引入 `@axe-core/playwright@4.14.1`（如需 a11y 扫描）；tokens 工具链建议放仓库根 `package.json` 或 `design/` 独立 workspace，避免污染阅读面构建 | 缺件 |
| D5 | `crates/desktop/Cargo.toml`：`gpui-kit = "=0.9.0"`、`ui-test = ["gpui-kit/test-support"]`、`image = { version = "0.25", features = ["png"] }` | B3 探针；`image` 已具备做像素 diff 的能力 | **能力待验证**：docs.rs 的 `Window` 页未见 `render_to_image` |
| D6 | `crates/desktop/src/prism.rs`：自建 `MotionEngine { pointer_target, pointer_smooth, phase, last_frame: Instant }` + `MotionSnapshot` | D2 收敛到 `with_animation` / `with_spring` | 与「静止态 0 FPS」「减动取消位移」契约存在结构性风险（自研帧循环不会自动尊重 `App::reduce_motion`） |
| D7 | `DESIGN.md` v2.3：九空间/语义色/排版/动效全是 Markdown 表格；§8 的 34 项能力是验收指令表 | E1 令牌块自动生成 + `docs/DESIGN_REVIEW.md` | agent 只能「读」不能「验」；文档与代码无机械一致性检查 |
| D8 | README §3.4：「尚未建立入库的黄金 PNG/视觉差异基线」；本轮验证记录里的 `target/quote-short.png` 等是开发产物、未入库 | B2/B3 + 基线入库 + codeowner | **未开始**（本轮给出冻结、阈值、目录、CI 规则） |
| D9 | README §3.2：WebView 交互已用 Playwright DOM/CSS/几何/ARIA 断言（38 passed） | 追加 ARIA 快照契约 + 截图基线 | 已有良好基础，缺「可访问名称/顺序」的模板化契约 |
| D10 | 06 报告曾建议「只让 Linux 固定镜像跑视觉门禁」 | 本项目是 Windows 桌面应用；建议改为「固定一台 Windows runner（固定 Chromium + 固定电源/分辨率）生成并校验基线」，Linux 镜像不适用 | 需按本项目平台修正 06 的假设 |

---

## 矛盾与缺口

**矛盾 / 需注意的表述差异**

1. **DTCG「稳定」vs「不要实现」**：2025.10 TR 自称 stable（Candidate Recommendation），而 `tr.designtokens.org/format/` 这个滚动地址现在指向 preview 并写明「Do not attempt to implement this version」。结论：锁版本，不锁滚动地址。
2. **Style Dictionary 版本表述**：sd-transforms README 说「assume v4 style-dictionary」，但其 registry `peerDependencies` 是 `^5.0.0`。以 registry 为准。
3. **Zed 截图方案的平台性**：旧 runner 自述 macOS-only；新 `HeadlessAppContext` 自述跨平台并点名 Windows 的 `DirectWriteTextSystem`。但本项目用的不是 zed 的 git gpui，而是 crates.io 的 `gpui-kit 0.9.0`（`gpui-pre 0.3.11`），两者 API 不能直接等同。
4. **APCA 地位**：社区文章与官方 TR 一致（WCAG 3 未选定算法），但网上仍有大量「APCA 即将成为标准」的旧说法，不要据此改门禁。
5. **像素零差异 vs 跨平台可复现**：Playwright 官方明确渲染受 OS/硬件/电源/headless 影响，因此「零差异」只能在固定环境内成立。

**缺口（未核实 / 需本地验证）**

- `gpui-kit 0.9.0` 在 `test-support` 下是否暴露离屏渲染/截图 API（`render_to_image` 之类）——**必须本地探针**，docs.rs 默认 feature 构建可能隐藏 cfg 项。
- Style Dictionary 5.8.1 在 `usesDtcg: true` 下对「字符串型颜色」「嵌套 `cubicBezier` 作为 `timingFunction`」的容忍度。
- 项目所用 WebView2 运行时版本对 View Transitions / `popover` / `@starting-style` 的支持矩阵（`reader.css` 已用 `:popover-open` 与 `@starting-style` 并带 `@supports not` 回退，说明已做兼容处理，但具体版本未核对）。
- APCA 的推荐 Lc 阈值表（本次未核对 `apca-w3` 官方 lookup），因此本报告只把 APCA 定位为「输出不判定」。
- DTCG「Resolver 规范」的当前状态（博客列表提到 2026 年有 RFC 与新文章，具体日期与内容本次未逐篇核对，**待核实**）。
- `reader.css` 中 `--muted-ink:#4a627a` 是否在运行时被 `BridgeTheme.muted` 覆盖（需读 `web/src/reader.ts` 的 `configure`/`open` 处理与 `crates/core/src/bridge.rs`）。
- 社区对抗式评审协议的**可靠性**没有任何独立评估，本报告只借其结构。
- 本轮 `source_check` 未使用（相关检索受 provider 限流影响），关键结论均回到官方文档、registry 元数据、GitHub API 原始字段或仓库源码核对；未能取得独立二次引文复核。

---

## 来源清单

**保留（按用途）**

- [DTCG 2025.10 Format Module](https://www.designtokens.org/tr/2025.10/format/) — 令牌文件格式、颜色对象形态、引用与 `$extends` 规则（本轮最核心依据）
- [DTCG Technical Reports 列表](https://www.designtokens.org/technical-reports/) — 版本与状态
- [DTCG 稳定版公告（2025-10-28）](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/) — 「首个稳定版」事实
- [tr.designtokens.org/format/（preview）](https://tr.designtokens.org/format/) — 反面证据：滚动地址现在是「不要实现」的预览稿
- [Style Dictionary CHANGELOG](https://github.com/style-dictionary/style-dictionary/blob/main/CHANGELOG.md)、[Configuration](https://styledictionary.com/reference/config/)、[Design Tokens](https://styledictionary.com/info/tokens/) — 5.8.x 行为与配置字段
- [registry: style-dictionary / @tokens-studio/sd-transforms / @terrazzo/cli / @playwright/test / @axe-core/playwright / motion / gsap / animejs / popmotion / apca-w3 / colorjs.io 的 `latest`](https://registry.npmjs.org/style-dictionary/latest) — 版本、engines、peerDependencies（原始元数据）
- [tokens-studio/sd-transforms README](https://github.com/tokens-studio/sd-transforms) — preprocessor / transform / `permutateThemes` / 兼容表
- [WCAG 3.0 TR](https://www.w3.org/TR/wcag-3.0/) — 「对比度算法未定」原文；[WCAG 3.0 publication history](https://www.w3.org/standards/history/wcag-3.0/)；[WAI 2026-09-10 评审通知](https://www.w3.org/WAI/news/2026-09-10/wcag3/)
- [Myndex/apca-w3](https://github.com/Myndex/apca-w3/) — APCA 官方实现与「唯一应使用的代码」自述
- [Playwright Visual comparisons](https://playwright.dev/docs/test-snapshots)、[PageAssertions API](https://playwright.dev/docs/api/class-pageassertions)、[ARIA snapshots](https://playwright.dev/docs/aria-snapshots) — 截图与契约断言的全部参数与默认值
- [Playwright MCP · Screenshots](https://playwright.dev/mcp/tools/screenshots)、[Vision Mode](https://playwright.dev/mcp/vision-mode) — agent「看见」界面的官方分工
- [GitHub API：lost-pixel / reg-suit / BackstopJS](https://api.github.com/repos/lost-pixel/lost-pixel) — `archived`、`pushed_at`、stars 原始字段
- [Zed visual_test_runner.rs](https://github.com/zed-industries/zed/blob/main/crates/zed/src/visual_test_runner.rs)、[zed-industries/gpui headless_app_context.rs](https://github.com/zed-industries/gpui/blob/main/crates/gpui/src/app/headless_app_context.rs)、[Screenshot testing #45259](https://github.com/zed-industries/zed/commit/8c0b088366545e5050711066a4be666266f28110) — 原生截图基线的两种实现与阈值
- [gpui-kit 0.9.0 docs：crate root](https://docs.rs/gpui-kit/0.9.0/gpui_kit/)、[Window](https://docs.rs/gpui-kit/0.9.0/gpui_kit/struct.Window.html)、[AnimationExt](https://docs.rs/gpui-kit/0.9.0/gpui_kit/trait.AnimationExt.html) — 本项目实际依赖的 API 面（含 `reduce_motion` 自动静帧）
- [google-labs-code/design.md](https://github.com/google-labs-code/design.md/)、[docs/spec.md](https://github.com/google-labs-code/design.md/blob/main/docs/spec.md)、[Shopify DESIGN.md](https://shopify.dev/docs/storefronts/themes/agentic-workflows/design-md) — 给 agent 读的设计契约格式
- [View Transition API（MDN）](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API) — 能力与可访问性风险
- [Motion for React 快速开始](https://motion.dev/docs/react-quick-start)、[Anime.js 文档](https://animejs.com/documentation/)、[Webflow：GSAP 100% free](https://webflow.com/blog/gsap-becomes-free)、[GSAP 3.13 release](https://gsap.com/blog/3-13/) — 动效库现状与许可
- [adversarial-design-review.md（社区）](https://github.com/aa-on-ai/agentic-design-system/blob/main/workflows/adversarial-design-review.md) — 评审协议结构
- [Google Stitch 公告（2026-03-18）](https://blog.google/innovation-and-ai/models-and-research/google-labs/stitch-ai-ui-design/) — 生成式设计工具现状

**降权 / 未采用**

- 各类「2026 视觉回归工具对比」聚合站（faun.dev、uiverify.ai、pagebeam、freeqatools、cloudzy 等）— 多为 SEO 型对比且含商业利益披露；仅用于发现线索，工具状态一律回到 GitHub API 原始字段核对。
- 「Lost Pixel 替代方案」类博客 — 与 API 事实一致但不作为唯一依据。
- `gpui-kit.origingame.dev/docs/screenshot-testing.html` — 两次抓取均失败（站点不可达），其「`gpui_kit_testkit::capture` / `render_frame` 字节级一致」的说法**未核实**，不作为结论依据。
- Percy / Chromatic 官方页 — 本轮未新增证据，沿用 06 的「非必要不引入云端评审层」结论。
- APCA 阈值类博客（useuix、coolcolor.space、benjaminwalsh.co.uk）— 仅作旁证，阈值未采信。

---

## 附：本轮方法与边界

- 检索分 4 条线：① 令牌规范与流水线；② 视觉回归/门禁工具现状；③ agent 参与设计的闭环；④ 动效与设计文档契约。多次遇到 provider 限流（Exa 429），已改为直接抓取官方文档、npm registry、GitHub API 与仓库源码。
- 所有版本号、日期、阈值均取自页面/registry 原文；未核实项已标注「待核实」。
- 本轮为只读研究：未修改 `E:/reading_light` 下任何代码或配置，仅新建本报告。
