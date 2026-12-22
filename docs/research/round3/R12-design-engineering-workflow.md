# R12 · 设计工程工作流 v2：把「高级感」变成可执行门禁与可复现流程（2026 增量）

> 增量基线：`docs/research/06-design-engineering-workflow.md`（第一轮）、`docs/research/round2/R09-design-workflow-2026.md`（第二轮）、`docs/DESIGN_REVIEW.md`（评审 rubric）、`docs/lanes/web-quality.md`（第三轮 web-quality lane）。
> 本轮只写**旧报告没覆盖的部分**：门禁的**接线与覆盖面缺口**、状态驱动扫描、像素差异度量、agent 看界面的官方新接口、文档即代码的「宪章 + 契约」形态、多 lane 并行的可执行协议。R09 已覆盖的令牌选型（DTCG/SD/Tokens Studio）、Playwright 默认值、Zed/GPUI 截图探针、动效库版本**不再重复**。
> 本轮为只读研究：未修改任何代码或配置，只新建本报告。
> **检索限制（如实记录）**：`web_search` 的 Exa 配额多次 429（仅 2 次调用部分成功），`source_check` 未使用；所有关键结论改为**直接抓取原始页面/仓库/registry 元数据**核对（官方文档、W3C 原文、npm registry、GitHub 仓库克隆后的 README/SKILL.md/工具参考）。未能核实项一律标「待核实」。

---

## 摘要（5 条可执行结论）

1. **门禁已经建好，但一条都没进 CI**——这是本轮最高性价比的发现。`.github/workflows/ci.yml` 的五个 job 里**没有** `tokens-build --check`、`check-contrast`、`check-token-drift`、`--project=a11y`、`--project=visual`；`Taskfile.yml` 的 `ci` 同样没有，`test:all` 只带了 `check:tokens`；根 `README.md` 的「验证与测试」还把 `task test:all` 写成「以上全部」。**先接线，再谈新工具**。
2. **无障碍门禁只扫了 2 个「默认态」，而本项目的新增交互几乎全在隐藏层里**。axe 官方 API 文档明确写着「Axe does not test hidden regions, such as inactive menus or modal windows. To test those … activate or render the regions visible and run the analysis again.」；而 `web/src/index.html` 里微墨条（`#selection-pill popover="manual"`）、注脚卡（`#footnote-card popover="manual"`）、跳转回退条（`#jump-back hidden`）、专注工具栏（`#zen-bar hidden inert`）默认全部不可见 → **这些面从未被任何自动门禁覆盖**，包括第三轮新增的「摘录」按钮。补法是「状态驱动扫描」：先激活再扫。
3. **像素差异的度量选错了对象**。Playwright 只暴露 `threshold` / `maxDiffPixels` / `maxDiffPixelRatio`（**总量**），而它内部使用的 pixelmatch 已到 8.0.0，新增 `windowSize`（返回任意 N×N 滑窗内的**最大**差异像素数，官方理由正是「GPU dithering 与亚像素抗锯齿把噪点撒满全图，而真实回归是紧凑区域」）。对软件 GL（SwiftShader）渲染的电台舞台，总量阈值要么放宽到失去意义、要么长期 flaky；应加一层窗口化复核。
4. **视觉基线很可能已经是红的**：web-quality lane 记录 `book_style` 的 on/off 两组基线「MD5 完全相同」，而 reader lane 已落地（`index.html` 现有 `#excerpt-btn`，`data-book-style` 钩子已接线）→ `--project=visual` 的 3 张 `book-style-on` 基线需要重生成；同时基线只覆盖 8 张 / 3 主题 / 1 视口 / 1 语言 / 默认态，DESIGN 要求的 1024×720、更窄分屏、200% 缩放、强制颜色、减动、en-US、错误态/空态/锁态**全部没有基线**。
5. **文档即代码的正确形态是「宪章 + 契约 + 机械门禁」**，而不是再写一份散文：spec-kit 的 constitution（SYNC IMPACT REPORT 头 + MUST 条款 + plan 里的 Constitution Check + `/speckit.analyze` 把与 MUST 的冲突判 CRITICAL + 修订必须在同一 PR 传播到依赖模板 + 治理用 SemVer）可以直接套到 `DESIGN.md`；它的 contract-driven development 指南（单一权威所有者、消费方钉版本、**禁止静默同步到 latest**、provider-first 上线顺序、按契约版本而非分支名选期望的集成测试）正好对应 `crates/core/src/bridge.rs` 与多 lane 边界；配合 agents.md 的「最近文件优先」嵌套 `AGENTS.md`（本仓库根目录**目前没有** AGENTS.md），多 lane 并行才有一致的 agent 上下文。

---

## 关键发现

### 1. 五个设计门禁已存在，但 CI / Taskfile / README 三处都没接（本地核对）
- **结论**：`.github/workflows/ci.yml` 的 job 为 `changes / rust-crates / e2e-integration / gpui-ui / web-e2e / smoke-windows / ci-ok`；`web-e2e` 只跑 `--project=reader --project=radio-webgl --project=radio-fallback`。**没有**任何步骤执行 `node scripts/tokens-build.mjs --check`、`node scripts/check-contrast.mjs`、`node scripts/check-token-drift.mjs`、`--project=a11y`、`--project=visual`。`Taskfile.yml` 的 `ci` 任务同样缺这五项；`test:all` 只在末尾追加了 `check:tokens`（缺 `check:contrast` / `test:a11y` / `test:visual`）。根 `README.md`「验证与测试」只列到 `task test:all # 以上全部`，未提三个新 task。
- **来源**：本仓库 `.github/workflows/ci.yml`、`Taskfile.yml`、`README.md`、`web/playwright.config.ts`（已含 `a11y` / `visual` 两个 project）
- **证据类型**：本地代码（只读核对）｜**置信度**：高
- **补充**：`docs/lanes/web-quality.md` 的「需要主会话裁决的事项」第 3 条正是这件事，尚未裁决。

### 2. axe 不测隐藏区域——本项目的隐藏层恰好是交互密度最高的地方
- **结论**：axe-core API 文档原文：「Axe does not test hidden regions, such as inactive menus or modal windows. To test those for accessibility, write tests that activate or render the regions visible and run the analysis again.」同时说明 axe「Only checks rendered content to minimize false positives」。`web/tests/a11y.spec.ts` 只扫两个状态：阅读面 `open` 之后、电台页 `sync_state + set_active` 之后。
- **来源**：[axe-core API 文档](https://www.deque.com/axe/core-documentation/api-documentation/)、本仓库 `web/tests/a11y.spec.ts`、`web/src/index.html`
- **证据类型**：官方文档 + 本地代码｜**置信度**：高
- **推论（研究者推断）**：微墨条（含 4 个墨点 + 注脚 + 回响 + 新增「摘录」）、注脚卡、跳转回退条、专注工具栏与底部翻页栏、电台调频盘以外的抽屉类控件，目前**零自动覆盖**；R10 报告建议的 axe 接入只覆盖了默认态。

### 3. axe-core 4.14 的 WCAG 2.2 A&AA 规则只有一条 `target-size`，且默认禁用
- **结论**：`doc/rule-descriptions.md`（4.14）分节标题为「WCAG 2.2 Level A & AA Rules」，小节说明写「These rules are disabled by default, until WCAG 2.2 is more widely adopted and required.」，表内**只有一行**：`target-size` —「Ensure touch targets have sufficient size and space」，Impact **Serious**，Tags `cat.sensory-and-visual-cues, wcag22aa, wcag258, EN-301-549v4, EN-9.2.5.8`。
- **来源**：[axe-core rule-descriptions.md（develop）](https://raw.githubusercontent.com/dequelabs/axe-core/develop/doc/rule-descriptions.md)
- **证据类型**：官方文档（一手生成文件）｜**置信度**：高
- **含义**：`a11y.spec.ts` 注释里「2.2 规则不在本门禁内」的说法准确；但代价是**唯一一条 2.2 规则恰好是命中区**，而 DESIGN.md §2.3 有明确的 32×32 / 44×44 契约。

### 4. WCAG 2.2 SC 2.5.8 的门槛是 24×24（或 24px 直径圆不相交），比本项目契约宽松
- **结论**：SC 原文「The size of the target for pointer inputs is at least 24 by 24 CSS pixels」，五条例外（Spacing / Equivalent / Inline / User Agent Control / Essential）；Spacing 例外要求「以每个欠尺寸目标的包围盒中心为圆心、直径 24 CSS 像素的圆，不与其它目标或其它欠尺寸目标的圆相交」；「The requirement is independent of the zoom factor」；「does however apply to targets in any new content that appears on top of other content」（**叠加层的新内容要测**）；2.5.5 Target Size (Enhanced) 用 44×44。
- **来源**：[Understanding SC 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
- **证据类型**：官方文档（W3C）｜**置信度**：高
- **推论（研究者推断）**：即使打开 `target-size`，它只能兜住 24px 底线；本项目「桌面 ≥32×32、触控 ≥44×44」必须**自建几何断言**（`getBoundingClientRect`），不能指望 axe。

### 5. axe 的规则启用、性能与 iframe 边界（决定扫描怎么写）
- **结论**：① `axe.getRules(tags)` 返回每条规则的 `enabled` 布尔，「`true` for rules that run by default … `false` for rules that are disabled by default」；② 官方示例 4 展示 `runOnly:{type:'tag',values:[...]}` **加** `rules:{'color-contrast':{enabled:true}}` 的组合，可把「不属该 tag 的规则」纳入；③ 性能：「>50K elements … analysis times that run over 10s」，可用 `resultTypes:['violations']` 限制；④ iframe：默认 `iframes:true`、`frameWaitTime:60000`，且「Axe-core will only communicate results to frames of the same origin」，跨源需 `allowedOrigins`。
- **来源**：[axe-core doc/API.md](https://raw.githubusercontent.com/dequelabs/axe-core/develop/doc/API.md)
- **证据类型**：官方文档｜**置信度**：高
- **待核实**：`target-size` 到底是「`enabled:false` 的默认禁用规则」还是「仅靠 tag 过滤」，需本地用 `axe.getRules(['wcag22aa'])` 打印 `enabled` 一次性确认，再决定是「加 tag」还是「显式 `rules:{'target-size':{enabled:true}}`」。

### 6. `@axe-core/playwright` 的版本语义与 `options()` 覆盖行为
- **结论**：该包「does not follow Semantic Versioning … uses the major and minor version (but not patch version) of axe-core」；`AxeBuilder#options()`「Will override any other configured options, including calls to `AxeBuilder#withRules()` and `AxeBuilder#withTags()`」；`setLegacyMode()` 是最后手段（会关闭跨源 frame 测试并让 `frame-tested` 规则报未测）；包「automatically injects into all frames」。
- **来源**：[axe-core-npm playwright README](https://raw.githubusercontent.com/dequelabs/axe-core-npm/develop/packages/playwright/README.md)
- **证据类型**：一手源码（README）｜**置信度**：高
- **含义**：一旦改用 `options()`（为了显式启用规则），`withTags` 会被整体覆盖——现有 `WCAG_TAGS` 逻辑必须搬进 `options().runOnly`。

### 7. Playwright `emulateMedia` 能把「减动 / 强制颜色 / 对比度偏好」变成门禁
- **结论**：`page.emulateMedia({ colorScheme, contrast, forcedColors, media, reducedMotion })`；`reducedMotion`（v1.12）、`forcedColors`（v1.15）、`contrast`（v1.51，取值 `'no-preference' | 'more'`）。
- **来源**：[Page API · emulateMedia](https://playwright.dev/docs/api/class-page#page-emulate-media)
- **证据类型**：官方文档｜**置信度**：高
- **含义**：DESIGN §2.3（强制颜色）与 §6.3（减动）目前只靠人工走查；这两个开关足以写出「减动态下无位移、强制颜色下有真实边框」的自动化断言。

### 8. agent「看界面」的官方新接口是带坐标的可访问性树，不是像素
- **结论**：`page.ariaSnapshot(options)`（v1.59）支持 `mode: "ai"`（「returns a snapshot optimized for AI consumption: including element references like `[ref=e2]` and snapshots of `<iframe>`s」，默认 `"default"`）、`boxes`（v1.60，「appends each element's bounding box as `[box=x,y,width,height]`」）、`depth`、`signal`（v1.62）、`timeout`；`page.ariaSnapshotJSON()`（v1.63）返回同一棵树的 JSON。本项目锁 `@playwright/test@1.65.1`，全部可用。
- **来源**：[Page API · ariaSnapshot / ariaSnapshotJSON](https://playwright.dev/docs/api/class-page#page-aria-snapshot)
- **证据类型**：官方文档｜**置信度**：高
- **含义（研究者推断）**：`mode:'ai' + boxes:true` 正是「网格标注 + 结构化」的低成本替代：agent 拿到的是坐标与角色，而不是靠截图猜坐标；EPUB 正文在 iframe 里，`mode:'ai'` 会把 iframe 一起快照，正好覆盖本项目最大的盲区。

### 9. Playwright 截图比较的官方事实（用于修正本项目视觉规格）
- **结论**：`toHaveScreenshot` 「uses the pixelmatch library」；`threshold` 默认 `0.2`（YIQ 感知色差，0 严 1 松）、`maxDiffPixels` 默认未设；`stylePath` 可注入样式过滤动态元素；截图会带上当时的 hover 效果，官方建议 `await page.mouse.move(-1, -1)`；快照可存无损 WebP（名字以 `.webp` 结尾或 `expect.toHaveScreenshot.type`）；官方警告「Browser rendering can vary based on the host OS, version, settings, hardware, power source (battery vs. power adapter), headless mode … For consistent screenshots, run tests in the same environment where the baseline screenshots were generated.」
- **来源**：[Visual comparisons](https://playwright.dev/docs/test-snapshots)
- **证据类型**：官方文档｜**置信度**：高
- **与本项目的对照**：`web/tests/visual.spec.ts` 已显式写 `animations/caret/scale/threshold:0.1/maxDiffPixelRatio:0.01`（比默认严格），但**没有** `page.mouse.move(-1,-1)`，也**没有** `stylePath`（改用 `addStyleTag`，只能作用于主框架——而 `stylePath` 才能穿透内层 iframe）。

### 10. pixelmatch 8.0.0：度量从「总量」升级到「窗口最大值」
- **结论**：README 写明用 [OKLab 色彩空间](https://bottosson.github.io/posts/oklab/) + HyAB 距离比较颜色；`threshold` 是「per-pixel perceptual color difference, where `1` is the difference between black and white, not a share of the image」，默认 `0.1`；新增 `windowSize`（「return the maximum number of differing pixels in any N×N sliding window」，理由：「GPU dithering and sub-pixel anti-aliasing scatter stray pixels all over the image, so they never fill up one small square, while a real regression usually changes a compact area」）、`ignoreMask`、`checkerboard`（默认 `true`）、`diffColorAlt`；CLI 退出码 `0` 一致 / `66` 有差异 / `65` 尺寸不同 / `64` 用法错误。registry：`pixelmatch@8.0.0`，ISC，依赖 `pngjs ^7`。
- **来源**：[pixelmatch README](https://raw.githubusercontent.com/mapbox/pixelmatch/main/README.md)、[registry: pixelmatch/latest](https://registry.npmjs.org/pixelmatch/latest)
- **证据类型**：一手源码（README）+ registry｜**置信度**：高
- **待核实**：Playwright 1.65.1 内置的 pixelmatch 版本（`playwright-core` 的 `package.json` 无 `dependencies`，算法被打进 `lib/utilsBundle*`；本机 `web/node_modules/` 下没有独立 `pixelmatch` 包）。这决定「升级 Playwright 是否会改变差异判定从而作废基线」，值得在升级前用一次实验确认。

### 11. odiff 更快，但本项目不需要
- **结论**：`odiff-bin@4.5.1`（Zig 重写 + SIMD，`optionalDependencies` 含 `@odiff/win32-x64`）。odiff 仓库自述基准：`pixelmatch` 7.712s vs `odiff` 1.168s（cypress.io 全页截图），8K 图 10.614s vs 1.951s。
- **来源**：[registry: odiff-bin/latest](https://registry.npmjs.org/odiff-bin/latest)、[dmtrKovalenko/odiff（搜索摘要引 README 基准表）](https://github.com/dmtrKovalenko/odiff)
- **证据类型**：registry + 仓库基准（二手摘要，未逐行核对 README）｜**置信度**：中（基准数字）/ 高（版本与平台包）
- **结论**：8 张 1024×720 基线的 diff 耗时可忽略，**不引入 odiff**；引入第二个 diff 引擎等于引入第二套判定口径。

### 12. Storybook 生态的版本错位（作为「不引入」的理由）
- **结论**：`storybook@11.0.7`（registry latest）；`@storybook/test-runner@0.26.1` 的 `peerDependencies.storybook` 为 `^0.0.0-0 || ^10.0.0 || ^10.0.0-0 || ^10.1.0-0 || … || ^10.6.0-0`——**没有 11**，且其自身依赖 `jest ^30`、`playwright ^1.14`。Storybook 官网 `docs/releases/overview` 返回 404（路径已变，**待核实**新地址）。
- **来源**：[registry: storybook/latest](https://registry.npmjs.org/storybook/latest)、[registry: @storybook/test-runner/latest](https://registry.npmjs.org/@storybook/test-runner/latest)
- **证据类型**：registry 元数据（原始字段）｜**置信度**：高
- **含义**：本项目只有 2 个 WebView 页面 + 原生 GPUI 壳，没有组件库与 story 概念；引入 Storybook/Chromatic 属于「为工具造工具」。

### 13. Chromatic 的成本量级（今日抓取定价页）
- **结论**：Free `$0/月`、5,000 billed snapshots（「Equivalent to 25k turbosnaps」）；Starter `$179/月`、35,000（≈175k turbosnaps）；Pro `$399/月`、85,000（≈425k turbosnaps）；Enterprise 定制。TurboSnap「tracks file changes to determine which tests are affected, then captures snapshots only for those tests」。
- **来源**：[Chromatic Pricing](https://www.chromatic.com/pricing)
- **证据类型**：官方页面｜**置信度**：高（价格与额度）；**待核实**（各档位功能矩阵在页面表格里列顺序含糊，未逐格核对）
- **含义**：8 张基线用云端评审层是数量级 overkill；本项目更需要的是「基线在谁的那台机器上生成、由谁审批」这条治理规则。

### 14. Figma Code Connect 的定位已转向「给 agent 喂真实代码」
- **结论**：官方文档开篇：「Code Connect is a bridge between your codebase and Figma's Dev Mode … these connections enhance the Figma MCP server's ability to guide AI agents with more precise implementation details by giving them direct references to your actual code.」Code Connect UI 支持一对多映射（一个设计组件对多个框架实现）；「On Professional plans, you can have one active framework at a time」；提供 `figma-code-connect` skill 让 AI agent 从 Figma 组件 URL 写模板。
- **来源**：[Figma Code Connect 文档](https://www.figma.com/code-connect-docs/)
- **证据类型**：官方文档｜**置信度**：高
- **可借鉴的只有模式（研究者推断）**：本项目没有 Figma，但「把真实代码/令牌暴露给 agent」这件事已经可以做——`DESIGN.md` + `design/tokens/glow.tokens.json` + `web/src/tokens.generated.css` 就是我们的「Code Connect」，缺的只是把它写进 agent 的必读清单。

### 15. chrome-devtools MCP：快照优先于截图，且自带 Lighthouse 与 8 个 skill
- **结论**：工具参考（自动生成）里 `take_snapshot` 的说明是「Take a text snapshot of the target page based on the a11y tree … **Prefer taking a snapshot over taking a screenshot**」，参数 `pageId` / `filePath` / `verbose`；`take_screenshot` 参数 `pageId` / `filePath` / `format(png|jpeg|webp)` / `fullPage`（与 `uid` 互斥）/ `omitBackground` / `quality` / `uid`；另有 `lighthouse_audit`、`emulate`、`resize_page`、`performance_start_trace` / `performance_stop_trace` / `performance_analyze_insight`、`click_at`（需 `--experimentalVision=true`）。随包 skills：`chrome-devtools`、`chrome-devtools-cli`、`a11y-debugging`、`cookie-debugging`、`debug-optimize-lcp`、`inspect-in-devtools`、`memory-leak-debugging`、`troubleshooting`。默认开启使用统计（`--no-usage-statistics` 关闭）与 CrUX 上报（`--no-performance-crux`）。
- **来源**：[ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp)（克隆后读 `docs/tool-reference.md`、`skills/a11y-debugging/SKILL.md`）
- **证据类型**：一手源码｜**置信度**：高
- **本机状态**：第二轮记录已装 `chrome-devtools-mcp@1.17.0`（38 tools），而根 `README.md` 仍写 `1.16.0`（37 tools）——文档漂移，见差距表。

### 16. 官方 skill 自己承认「模型不能从图上量对比度」
- **结论**：`a11y-debugging` skill 的 Troubleshooting 写：「While models cannot measure exact contrast ratios from images, they can visually assess legibility and identify obvious issues.」其标准工作流是：先 `lighthouse_audit` 拿基线 → 用 `node -e`/`jq` 只抽失败项（明确警告不要逐行读整份报告）→ `take_snapshot` 验标题层级/可访问名称/焦点移动 → `evaluate_script` 跑片段测命中区与对比度 → 截图只用于「自动判定不了时的人工判断」。它还给出实用技巧：web.dev 文章加 `.md.txt` 后缀可取纯 markdown。
- **来源**：同 15（`skills/a11y-debugging/SKILL.md`）
- **证据类型**：一手源码（skill 文档）｜**置信度**：高
- **含义**：这正是「截图评审流程」必须写死的边界——**对比度、命中区、焦点顺序一律走脚本/快照，截图只做布局与观感判断**。

### 17. Anthropic skills 仓库：webapp-testing 的模式可借，栈不必换
- **结论**：`skills/webapp-testing/SKILL.md` 的决策树是「静态 HTML 直接读；动态应用先 `with_server.py` 起服务 → **reconnaissance-then-action**（先 `networkidle` 再截图/读 DOM，再从渲染态反推选择器）」，并强调「Don't inspect the DOM before waiting for `networkidle`」、把辅助脚本当黑盒调用以免污染上下文。仓库 README 自述「These skills are provided for demonstration and educational purposes only.」
- **来源**：[anthropics/skills](https://github.com/anthropics/skills)（克隆后读 `skills/webapp-testing/SKILL.md`）
- **证据类型**：一手源码｜**置信度**：高
- **含义**：模式（先侦察后行动、先等稳定再取证）与本项目 `visual.spec.ts` 的 `settle()` 同源；但它是 Python Playwright，本项目是 Node/TS 套件，**不引入 Python 依赖**。

### 18. agents.md：格式事实与本仓库缺口
- **结论**：官网称「used by over 60k open-source projects」；「Agents automatically read the nearest file in the directory tree, so the closest one takes precedence」，并举例「the main OpenAI repo has 88 AGENTS.md files」；冲突时「The closest AGENTS.md to the edited file wins; explicit user chat prompts override everything」；现由 Linux 基金会下的 Agentic AI Foundation 托管。本仓库根目录**不存在** `AGENTS.md`（`read` 返回 ENOENT）。
- **来源**：[agents.md](https://agents.md/)、本仓库根目录
- **证据类型**：官方站点 + 本地核对｜**置信度**：高

### 19. spec-kit 的 constitution 模式（可直接映射到 DESIGN.md）
- **结论**：`.specify/memory/constitution.md` 顶部有 `SYNC IMPACT REPORT`（版本变化、bump 理由、原则清单、模板对齐核对、后续 TODO）；原则用 `MUST` 表述并在末尾给 Rationale；`## Governance` 写明「The `## Constitution Check` section of the plan template MUST be evaluated against these principles, and `/speckit.analyze` treats conflicts with a MUST as CRITICAL」；修订需 PR + 理由 + 维护者批准 + 版本 bump，且「Any amendment MUST propagate to dependent templates and command guidance in the same change」；治理版本用 SemVer（MAJOR=不兼容/删改原则，MINOR=新增原则或实质扩展，PATCH=澄清）。文件尾行 `Version: 1.0.0 | Ratified: 2026-06-19 | Last Amended: 2026-06-19`。
- **来源**：[github/spec-kit](https://github.com/github/spec-kit)（克隆后读 `.specify/memory/constitution.md`）
- **证据类型**：一手源码｜**置信度**：高
- **含义**：`DESIGN.md` v2.4 现在是「散文 + Markdown 表格 + 验收表」，没有修订传播规则，也没有「改动必须同步哪些文件」的清单。

### 20. spec-kit 的契约纪律（对应 bridge 契约与 lane 边界）
- **结论**：`docs/how-to/contract-driven-development.md` 的核心条款：① **一个权威所有者**，消费方引用同一份产物或钉住版本副本；② 「Do not silently synchronize everyone to 'latest'」；③ 契约要写清输入/输出/错误/行为（含幂等、顺序、重试、超时）/兼容与弃用策略/验证标准——「A schema alone may not capture the full agreement」；④ 「Plan verification explicitly … include provider and consumer contract tests, including negative cases」；⑤ 演进顺序是 provider-first：先让提供方同时支持新旧消费方，再启用消费方新行为；集成测试按**契约版本或显式能力**选期望，而不是按分支名；⑥ 保留回滚路径（先回滚消费方再回滚提供方，并检查持久化状态兼容性）。结论句：「The contract connects the implementations; repository layout only changes how that agreement is shared.」
- **来源**：同 19（`docs/how-to/contract-driven-development.md`）
- **证据类型**：一手源码（官方指南）｜**置信度**：高
- **含义**：本项目 `check:contracts`（`bridge.generated.ts` 零漂移）已经是 provider 侧门禁；缺的是**消费方版本钉住**与「按契约版本选期望」的集成测试写法。

### 21. 并行 agent 的可执行协议（社区手册，2026-11-06 v1.0）
- **结论**：只在「(a) 触碰不相交文件 (b) 验收标准可独立验证 (c) 单任务 >~30 分钟 agent 工作量」时并行；任务契约必须含 **Objective / Allowed paths / Prohibited paths / Acceptance criteria / Isolation / Dependencies / Stop conditions / Budget** 八段；每个评审人 **≤2–4 个并发 agent**（「The bottleneck in parallel agent work is human review and integration, not generation」）；合并前跑**路径边界检查**（「run the path-boundary check in CI against the contract committed on the branch」）；**按依赖顺序串行合并**，每次合并后重跑验证（「A clean rebase is not proof」）；每 worktree 独立端口与 DB schema；PR 记录 base SHA、契约哈希、agent runtime 与模型；反模式第一条是「Parallelizing an unsplit plan … Freeze the interface first, as its own task」。
- **来源**：[Parallel Agents and Git Worktrees · AIES Handbook](https://www.ai-standards.dev/docs/handbook/parallel-agents-and-worktrees)
- **证据类型**：社区/手册（单一来源，无独立评估）｜**置信度**：中（结构可用）；高（与本项目第三轮 lane 表的实践一致）

### 22. lanes skill：集成脚本与「红灯不许跳」
- **结论**（MIT，社区 skill）：集成脚本在**临时 worktree** 上把分支合并进默认分支 → 跑全量检查 → 只有全绿且主 checkout 无未提交改动时才 `git merge --ff-only` 推进默认分支，并用**全局锁**保证同一时刻只有一个集成；`retryCheckCommand` 用于区分 flaky 与真红，但「must run the same tests with the same pass criteria, never a reduced set」；「A red check is fixed, never skipped」；只按文件名 staging（禁止 `git add -A`）；可选 guard hook 阻止在主 checkout 里 Edit/Write；明确 Windows PowerShell 5.1 没有 `&&`，要写日志再判 `$LASTEXITCODE`。
- **来源**：[lanes SKILL.md](https://www.jakobchristensen.com/agent-skills/lanes/SKILL.md)
- **证据类型**：社区反馈（单一 skill）｜**置信度**：中
- **本项目对照**：第三轮 lane 表已分配 worktree、分支、端口与「不做边界」，但**没有**路径边界自动检查，也没有「集成在临时 worktree 上先跑全量」的机制。

### 23. stylelint 的 Node 门槛与本项目的依赖约束
- **结论**：`stylelint@18.2.0` 的 `engines.node` 为 `^22.22.2 || ^24.15.0 || >=26`；`stylelint-declaration-strict-value@1.13.0`（强制颜色/尺寸等必须用变量）`peerDependencies.stylelint: ">=16 <=18"`，`engines.node: ">=20.19.0"`。本项目 CI 用 `actions/setup-node@v4` + `node-version: '22'`（会解析到最新 22.x，是否 ≥22.22.2 **待核实**）；且 `docs/DESIGN_REVIEW.md` §5 明确「`web/node_modules` 为共享目录，**禁止** `npm install` / `npm ci`」。
- **来源**：[registry: stylelint/latest](https://registry.npmjs.org/stylelint/latest)、[registry: stylelint-declaration-strict-value/latest](https://registry.npmjs.org/stylelint-declaration-strict-value/latest)、本仓库 `docs/DESIGN_REVIEW.md`
- **证据类型**：registry + 本地文档｜**置信度**：高
- **结论**：本项目更适合**零依赖 Node 脚本**做 CSS 审计（与 `tokens-build.mjs` / `check-contrast.mjs` / `check-token-drift.mjs` 的既有风格一致），不引入 stylelint。

---

## 可直接落地的规格

### A. 设计质量门禁 v2 清单（每条：检查什么 / 命令 / 阈值 / 失败怎么办）

**A1. 已有门禁（先接线，零新增代码）**

| # | 检查什么 | 命令 | 阈值 | 失败怎么办 |
|---|---|---|---|---|
| G1 | 令牌生成物是否与真源一致 | `node scripts/tokens-build.mjs --check` | 生成物与 `design/tokens/glow.tokens.json` 逐字节一致（脚本已做 LF 归一化） | 跑一次 `node scripts/tokens-build.mjs` 并把生成物提交；**禁止手改生成物** |
| G2 | 218 个前景/背景组合的 WCAG 2.2 比值 | `node scripts/check-contrast.mjs` | 正文 ≥7.0 / 辅助与强调 ≥4.5 / 焦点环·边界·滑块 ≥3.0（未四舍五入判定）；每个颜色令牌至少出现在一个组合里；声明极性与纸面亮度一致 | 改令牌（不是改门禁）；自定义主题先按门槛派生再保存 |
| G3 | 手写 Rust 颜色常量 vs 令牌 | `node scripts/check-token-drift.mjs` | 退出码 0=一致；1=漂移/未覆盖/豁免失效；2=结构与登记不符 | 1→由主会话裁决以哪边为准；2→更新脚本顶部登记处，**不许放宽解析** |
| G4 | 阅读面 + 电台页默认态 axe 扫描 | `cd web && npx playwright test --project=a11y` | `critical`/`serious` = 0；`moderate`/`minor` 必须逐条登记在 `ACCEPTED_NON_BLOCKING`（含理由与目标选择器）；`incomplete` 只上报 | 修缺陷；确实不能修的写进 `DISABLED_RULES` 并注明责任 lane 与删除时机 |
| G5 | 8 张 WebView 截图基线 | `cd web && npx playwright test --project=visual` | `threshold 0.1` + `maxDiffPixelRatio 0.01`（当前值） | 人工看 diff PNG；确认是回归就修代码，是预期变化就走「基线更新 PR」 |

**A2. 新增门禁（按投入产出排序）**

| # | 检查什么 | 命令（建议） | 阈值 | 失败怎么办 |
|---|---|---|---|---|
| G6 | **状态驱动 a11y 扫描**（微墨条 / 注脚卡 / 回退条 / 专注栏 / 电台调频盘 / 抽屉） | `--project=a11y` 内新增状态用例（见 §C） | 同 G4；另要求「EPUB iframe 内至少有一个节点被扫到」（`target` 长度为 2） | 修；隐藏层不得成为豁免理由 |
| G7 | **命中区几何**（axe 的 `target-size` 只兜 24px） | 新增 `web/tests/hit-targets.spec.ts` | 桌面 ≥32×32 CSS px；`pointer:coarse` ≥44×44；与缩放无关 | 调 CSS；不得用「视觉上够大」辩解 |
| G8 | **减动 / 强制颜色 / 对比度偏好** | `page.emulateMedia({reducedMotion:'reduce', forcedColors:'active', contrast:'more'})` + 断言 | 减动：无位移/缩放，只允许 ≤100ms 淡入或立即呈现；强制颜色：有真实边框与系统画布/文字色；`contrast:'more'` 下正文仍 ≥7.0 | 修 CSS 分支 |
| G9 | **CSS 令牌与动效审计**（零依赖脚本） | `node scripts/check-css-audit.mjs`（规格见 §H） | 裸十六进制色 = 0（白名单除外）；`transition: all` = 0；时长 >200ms = 0；动画属性只允许 `transform/opacity/clip-path`；每个含 `@keyframes` 的文件必须同时有减动分支 | 改 CSS；确需例外登记到 `design/exemptions.json` 并写删除条件 |
| G10 | **静止态 0 FPS** | `cargo test -p glow-reading --features ui-test --locked` 内新增断言（读 `crates/desktop/src/app/mod.rs` 的 `motion_frame_requests`） | 转场结束 + 无输入后连续 10 秒增量 = 0；电台前台暂停呼吸按 DESIGN §6.3 的例外口径 | 停掉自调度帧；不要用计数器冒充实际帧（rubric R-06） |
| G11 | **窗口化像素复核**（软件 GL 场景） | `node scripts/visual-windowed-diff.mjs`（规格见 §D3） | `pixelmatch(..., {windowSize:16})` 返回值 ≤ 28（先按现有 8 张基线标定，再写死） | 超过就当作真实回归处理；总量阈值不再单独放行 |
| G12 | **ARIA 契约快照**（工具条 / 微墨条 / 注脚卡） | `expect(locator).toMatchAriaSnapshot(template)` | 模板是约束而非全树；顺序敏感 | 更新模板需评审；键盘路径另用 `toBeFocused()` |
| G13 | **文档一致性**（README/Taskfile/CI 与实际门禁一致） | `node scripts/check-gate-docs.mjs`（或人工 checklist） | README 列出的 task 集合 == Taskfile 实际存在的集合；CI job 名与 `ci-ok` 聚合列表一致 | 改文档或改 CI，二选一 |

**A3. 门禁的治理规则（写进 `docs/DESIGN_REVIEW.md` §7）**

1. `npx playwright test --update-snapshots` **禁止在 CI 运行**；基线变更必须走独立 PR，并由设计负责人（CODEOWNERS 覆盖 `web/tests/__screenshots__/**`）审批。
2. 任何门禁变绿的方式只能是「修实现」或「登记带删除条件的豁免」，**不得**放宽阈值、不得缩减测试集合、不得把 `retry` 当放行。
3. 每次门禁失败必须在 PR 里留下「失败截图 / axe JSON / 脚本输出」三件套之一，否则视为未验。
4. 门禁脚本的退出码语义必须写进脚本头注释（现有 `check-token-drift.mjs` 的 0/1/2 是好范例）。

### B. CI 片段（草案，追加到 `.github/workflows/ci.yml`）

```yaml
  design-gates:
    needs: changes
    if: github.event_name == 'push' || needs.changes.outputs.design == 'true' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-latest
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: '22' }
      # 零依赖脚本：不需要 npm ci
      - name: Token artifacts are up to date
        run: node scripts/tokens-build.mjs --check
      - name: WCAG 2.2 contrast gate
        run: node scripts/check-contrast.mjs --quiet
      - name: Rust color constants match tokens
        run: node scripts/check-token-drift.mjs --quiet
      - name: CSS token / motion audit
        run: node scripts/check-css-audit.mjs

  web-a11y:
    needs: changes
    if: github.event_name == 'push' || needs.changes.outputs.web == 'true' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-latest
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: '22', cache: npm, cache-dependency-path: web/package-lock.json }
      - uses: dtolnay/rust-toolchain@stable
        with: { toolchain: '1.100.0' }
      - run: cargo run -p glow-core --example fixtures --locked -- target/fixtures
      - working-directory: web
        run: npm ci
      - working-directory: web
        run: npx playwright install --with-deps chromium
      - working-directory: web
        run: npx playwright test --project=a11y
      - uses: actions/upload-artifact@v4
        if: always()
        with: { name: axe-reports, path: web/test-results/ }
```

- `changes` 的 `filters` 需新增 `design:`（`design/**`、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`scripts/check-token-drift.mjs`、`scripts/check-css-audit.mjs`）并把两个新 job 加进 `ci-ok` 的 `needs` 与 `RESULTS` 列表。
- **视觉 job 暂不进 CI**（基线与机器绑定，见 §D4）；改为「PR 附件 + 固定一台 Windows 机器复现」。
- `Taskfile.yml` 的 `test:all` 追加 `check:contrast` / `test:a11y`；`ci` 追加 `check:contrast` 与 `check:tokens`（`test:all` 已有 `check:tokens`）。

### C. 状态驱动 a11y 扫描（`web/tests/a11y.spec.ts` 增补规格）

```ts
// 1) 状态清单：每个状态都是「先激活、再扫描」，因为 axe 不测隐藏区域
const STATES = [
  { name: 'selection-pill', open: async (p) => { /* 造选区 → 等 #selection-pill 可见 */ } },
  { name: 'footnote-card',  open: async (p) => { /* 点 #footnote-btn → 等 #footnote-card 可见 */ } },
  { name: 'jump-back',      open: async (p) => { /* 触发 locate → 等 #jump-back 可见 */ } },
  { name: 'zen-bar',        open: async (p) => { /* 打开专注 → 等 #zen-bar 可见 */ } },
  { name: 'zen-bottom-bar', open: async (p) => { /* 同上 */ } },
  { name: 'radio-dial',     open: async (p) => { /* 聚焦调频盘 */ } },
];

for (const s of STATES) {
  test(`no blocking axe violations in state: ${s.name}`, async ({ page, baseURL }) => {
    await openBook(page);              // 复用现有夹具
    await s.open(page);
    await assertGate(await scan(page, s.name), s.name);
  });
}

// 2) 覆盖 EPUB iframe 的自检：至少有一个节点来自内层 frame
const results = await scan(page, 'reader');
const inFrame = [...results.violations, ...results.passes, ...results.incomplete]
  .flatMap((r) => r.nodes)
  .some((n) => Array.isArray(n.target) && n.target.some((t) => Array.isArray(t)) || n.target.length > 1);
expect(inFrame, 'axe must have evaluated nodes inside the EPUB chapter iframe').toBe(true);

// 3) 命中区：axe 的 target-size 只兜 WCAG 2.5.8 的 24px，本项目契约更严
const small = await page.evaluate(() => {
  const out: string[] = [];
  for (const el of document.querySelectorAll<HTMLElement>('button, [role="button"], a[href], input, select, textarea')) {
    const r = el.getBoundingClientRect();
    const coarse = matchMedia('(pointer: coarse)').matches;
    const min = coarse ? 44 : 32;
    if (r.width > 0 && r.height > 0 && (r.width < min || r.height < min)) out.push(`${el.id || el.className} ${r.width}x${r.height}`);
  }
  return out;
});
expect(small, 'desktop hit targets must be >= 32x32 CSS px (44x44 on coarse pointers)').toEqual([]);
```

- **性能护栏**：整本书打开后元素数可能很大，扫描统一加 `resultTypes: ['violations','incomplete']`（官方：>50K 元素会超过 10s，`resultTypes` 只影响尾部选择器生成）。
- **`target-size` 启用方式待核实**：先在本地跑 `page.evaluate(() => axe.getRules(['wcag22aa']).map(r => [r.ruleId, r.enabled]))`（需要 axe 已注入；或用 `AxeBuilder` 的 `options({ runOnly: {type:'tag', values:[...WCAG_TAGS,'wcag22aa']}, rules: { 'target-size': { enabled: true } } })`）。注意 `options()` 会**整体覆盖** `withTags()`。

### D. 视觉回归：从「8 张」到「最小可复现矩阵」

**D1. 建议矩阵（先扩到 16–20 张，仍不做全排列）**

| 维度 | 取值 |
|---|---|
| 主题 | `paper`（经典亮）/ `night`（暗）/ `spirited`（水彩）各 1；`forest` 补 1（默认主题，必须有） |
| 状态 | 默认、选区 + 微墨条、注脚卡、跳转回退条、专注工具栏、错误态、空态 |
| 视口 | 1024×720（DESIGN 最小窗）、900×680（现有 e2e 视口）、更窄分屏（如 720×800） |
| 语言 | zh-CN；`forest` + `night` 加 en-US |
| 变体 | `book_style` on/off；200% 缩放（只对 `forest`）；`reduced_motion`（电台已是减动静帧） |

**D2. 确定性清单（在 `visual.spec.ts` 顶部写成注释契约）**

- 视口 + `deviceScaleFactor: 1` + SwiftShader 参数（已有）；
- `page.clock.setFixedTime`（电台顶栏时钟，已有）；
- `page.mouse.move(-1, -1)`（**缺**，官方建议）；
- 冻结样式：主框架用 `addStyleTag` 可以，但**内层 iframe 需要 `stylePath`**（官方说明 `stylePath` 应用于内层 frame）；建议把 `READER_FREEZE_CSS` 落成 `web/tests/visual/freeze.css` 并在断言里传 `stylePath`；
- 字体：钉死已安装字体栈、不发 `font_url`（已有）；换机器必须重装同名字体，否则基线作废；
- 截图前 `settle()`：等所有 document 的 `fonts.status !== 'loading'` + 两个 rAF（已有）。

**D3. 窗口化复核脚本（新增，零依赖，用 `pixelmatch@8` + `pngjs`）**

```js
// scripts/visual-windowed-diff.mjs — 复核 Playwright 的总量差异，改为「最密集 16×16 窗口」的差异
import { readFile } from 'node:fs/promises';
import { PNG } from 'pngjs';
import pixelmatch from 'pixelmatch';

const [baseline, actual, limit = '28', window = '16'] = process.argv.slice(2);
const a = PNG.sync.read(await readFile(baseline));
const b = PNG.sync.read(await readFile(actual));
if (a.width !== b.width || a.height !== b.height) { console.error('size mismatch'); process.exit(65); }
const worst = pixelmatch(a.data, b.data, null, a.width, a.height, { threshold: 0.1, windowSize: Number(window) });
console.log(`worst ${window}x${window} window: ${worst} px (limit ${limit})`);
process.exit(worst > Number(limit) ? 66 : 0);   // 与 pixelmatch CLI 退出码语义一致
```

- **标定方法**：先把现有 8 张基线各跑 5 次，收集 `worst window` 的最大值 P95，把 `limit` 定在 P95 × 1.5，写进脚本常量并注明标定日期与机器。
- **注意**：`windowSize` 与 `includeAA` 的交互（README：「Anti-aliased pixels are only included if `includeAA` is `true`」）——保持默认 `includeAA:false` 以吸收抗锯齿。

**D4. 基线治理**

- 基线文件名带 `-{platform}`（现有 `snapshotPathTemplate` 已做），**跨平台不共享**；
- 官方明确渲染受 OS / 浏览器版本 / 设置 / 硬件 / **电源（电池 vs 适配器）** / headless 影响 → 基线只在**生成它的机器**有效：指定一台固定 Windows 机器（或固定电源与分辨率的 runner）作为「基线机」，并在 `docs/lanes/web-quality.md` 记录机器指纹（OS 版本、Chromium 构建、GPU/软件 GL、电源、分辨率）；
- 基线变更 PR 必须附「旧基线 / 新基线 / diff」三张图 + 变更理由；`--update-snapshots` 只允许在基线机上由人执行。

### E. 截图评审流程（步骤与产出物）

**输入**：改动分支、DESIGN.md 相关章节号、`docs/UI_TRIAGE_CONTRACT.md` 条目号、`docs/DESIGN_REVIEW.md` 的 R-01…R-08。

**步骤**

1. **取证（脚本优先）**：`task fixtures && task build:web`，起服务后跑 `--project=a11y`（含状态用例）、`--project=visual`（基线机）、`node scripts/check-contrast.mjs`；把 axe JSON、diff PNG、脚本输出存到 `target/review/<branch>/`。
2. **结构快照**：对每个状态跑 `page.ariaSnapshot({ mode: 'ai', boxes: true })`，存成 `*.aria.yml`。这一步替代「按截图猜坐标」，并覆盖 EPUB iframe。
3. **截图（只用于布局与观感）**：Playwright MCP `browser_take_screenshot` **不传 `filename`**（图片内联返回，模型才看得见）；需要坐标级判断时改用 chrome-devtools MCP `take_snapshot`（官方：「Prefer taking a snapshot over taking a screenshot」）。
4. **对照 rubric 逐项判定**：`docs/DESIGN_REVIEW.md` 的 R-01…R-08，每项写 `通过 / 不通过 / 未验` + 证据；**没有证据一律 `未验`**。
5. **反 AI-slop 清单逐行过**（rubric §2），命中即不通过。
6. **独立评审者**：由**没有写过这段代码**的 context 评审；评审者只看证据（截图 / aria 快照 / 度量），不读实现源码替作者解释。
7. **覆盖台账**：每个诊断类别一行，状态只能是 `clear / finding / not reviewed`；证据不足只能 `not reviewed`。
8. **结论**：`satisfied / needs_revision / max_iterations / failed`；非 satisfied 时必须给出「可测试的下一轮修改指令」，逐条对应 blocker/major id。**构建者不得推翻评审者**。

**产出物（固定目录 `target/review/<branch>/`）**

- `evidence.json`（每个 finding：category / severity / rubric row / state / breakpoint / artifact / 归一化区域 / observation / evidence 引用）
- `*.png`（每状态 1 张）+ `*.diff.png`（基线机产出）
- `*.aria.yml`（`mode:'ai' + boxes:true`）
- `axe-*.json`
- `REVIEW.md`（rubric 表格 + 覆盖台账 + verdict + 下一轮指令）

**禁止事项**

- 禁止让模型从截图判断对比度数值（官方 skill 明说做不到）；
- 禁止按截图坐标点击（Playwright MCP 官方：截图只用于看，不用于操作）；
- 禁止 agent 自行 `--update-snapshots` 或修改 `DESIGN.md` 阈值；
- 禁止把 Chromium 仿真视口的结论写成真机结论（rubric §4）。

### F. 设计文档即代码

**F1. `DESIGN.md` 宪章化（新增头部与治理节，不改现有规格正文）**

```markdown
<!--
SYNC IMPACT REPORT
Version change: 2.3 → 2.4
Bump rationale: <一句话>
Principles touched: P1 密度 / P2 单一强调色 / P3 对比度 / P4 动效 / P5 0 FPS
Templates reviewed: docs/DESIGN_REVIEW.md ✅ · docs/UI_TRIAGE_CONTRACT.md ✅ · design/tokens/glow.tokens.json ✅
Follow-up TODOs: <必须同步的文件清单>
-->

## 治理
- 本文件的 MUST 条款是 binding gate；`docs/DESIGN_REVIEW.md` 的 R-01…R-08 必须逐条对应。
- 修订需 PR + 理由 + 设计负责人批准 + 版本 bump（MAJOR=删除或重定义条款；MINOR=新增条款或实质扩展；PATCH=澄清）。
- 任何修订必须在同一 PR 内传播到：`design/tokens/**`、`scripts/check-*.mjs`、`docs/DESIGN_REVIEW.md`、`docs/UI_TRIAGE_CONTRACT.md`、受影响的 lane 文档。
- 与实现冲突时：先记入评审结论的「需要主会话裁决的事项」，不得由实现 lane 私自改规格。
```

**F2. 嵌套 `AGENTS.md`（最近文件优先；本仓库目前一个都没有）**

- 根 `AGENTS.md`：构建/测试命令总表（`task` 入口）、禁止事项（禁止 `npm install` 到共享 `web/node_modules`、禁止改生成物、禁止 `--update-snapshots`）、门禁失败处理、提交与 PR 规则。
- `web/AGENTS.md`：阅读面与电台的目录结构、`BridgeTheme`/`BridgeCommand` 契约只读、视觉/无障碍门禁命令、CSS 令牌纪律。
- `crates/desktop/AGENTS.md`：`app/` 子模块边界、GPUI 动画必须走 `with_animation`/`with_spring`（减动自动静态）、0 FPS 断言入口。
- `docs/AGENTS.md`：报告写作规范（证据类型标注、不得编造日期/版本、检索限制如实记录）。

**F3. 契约纪律（写进 `docs/UI_TRIAGE_CONTRACT.md` 的桥接小节）**

- `crates/core/src/bridge.rs` 是**唯一权威所有者**；`web/src/bridge.generated.ts` 是生成物，消费方不得手改；
- 新增字段必须是**可选 + 缺省不传**（第三轮 `book_style` / `Locate.pulse` 已按此执行），并记录「消费方最低支持的契约版本」；
- 集成测试按**契约能力**（字段是否存在）选期望，而不是按分支名或 lane 名；
- 破坏性变更先让提供方同时支持新旧，再启用消费方，并保留回滚路径。

### G. 多 lane 并行：任务契约模板与模块边界

**G1. 任务契约模板（`docs/lanes/_TASK_CONTRACT.md`，每个 lane 一份）**

```markdown
# Lane <id>
- Objective: <一个可观察结果>
- Allowed paths: <glob 列表>            # 其它一切路径都是越界
- Prohibited paths: Cargo.lock, .github/**, crates/core/src/bridge.rs, web/src/bridge.generated.ts, design/tokens/**
- Acceptance criteria: <每条都能用一条命令验证>
- Isolation: GLOW_E2E_PORT=<port> · worktree <path> · branch <name> · node_modules 共享（禁止 npm install）
- Dependencies: <必须先合并的 lane>
- Stop conditions: 越界需求 / 与契约冲突 / 连续 3 次门禁失败 / 超出预算
- Budget: <墙钟时间 / 工具调用数>
- Evidence: base SHA · contract hash · runtime · model（写进 PR 描述）
```

**G2. 合并门禁（顺序固定）**

1. lane 自查：只改了 Allowed paths（`git status --porcelain` 全在清单内）+ 自评报告；
2. 路径边界检查（在 CI 里对着分支上提交的契约跑）；
3. 人工评审 diff 与自评；
4. **按依赖顺序串行合并**；每次合并后，其余 lane 必须 rebase 并**重跑自己的验收命令**（干净 rebase 不等于语义无冲突）；
5. 合并后在临时 worktree 上跑一次全量门禁（`task test:all` + 新增门禁），全绿才推进默认分支；
6. 同一时刻只允许一个集成（全局锁），避免两个 lane 同时改默认分支。

**G3. 模块边界建议（66k 行 Rust + 13k 行 Web；行数为任务给定，未复核）**

| 层 | 目录 | 允许依赖 | 禁止 |
|---|---|---|---|
| 契约层 | `crates/core/src/bridge.rs`、`web/src/bridge.generated.ts`、`design/tokens/**` | 无 | 任何 lane 单独修改；必须走「契约变更」任务 |
| 数据/引擎层 | `crates/core/**`（除 bridge） | 只依赖自身 | 依赖 `crates/desktop` |
| 原生渲染层 | `crates/desktop/src/app/**`、`prism.rs`、`quotecard.rs` | 契约层 + core | 直接写颜色字面量（走令牌/主题表） |
| Web 渲染层 | `web/src/**`（reader / radio / shared） | 契约层 | 手写与令牌重复的色值；`transition: all` |
| 门禁层 | `scripts/**`、`web/tests/**`、`.github/workflows/**` | 只读产品代码 | 修改产品代码来让门禁变绿 |

- **lane 切分原则**：按「文件不相交 + 验收可独立验证 + 单任务 >~30 分钟」切；两个 lane 都要改同一文件时，第二个必须等第一个合并后再 rebase；
- **共享资源的隔离**：`web/node_modules` 共享（省磁盘、避免重复安装）意味着**任何 lane 都不能改 `package.json` 依赖**——需要新依赖时单独立项；
- **每个 reviewer ≤2–4 个并发 lane**（第三轮 10 个 lane 已超出该比例，评审队列会变成瓶颈）。

### H. 零依赖 CSS 审计脚本规格（`scripts/check-css-audit.mjs`）

| 规则 | 判定 | 严重度 |
|---|---|---|
| `no-raw-hex` | `web/src/**/*.css` 中出现 `#rgb/#rrggbb/#rrggbbaa` 且不在 `design/exemptions.json` 白名单 → 失败（`tokens.generated.css` 与生成物除外） | blocker |
| `no-transition-all` | 出现 `transition: all` 或 `transition-property: all` | blocker |
| `duration-budget` | `transition-duration` / `animation-duration` > 200ms（减动分支里 > 100ms） | blocker |
| `animatable-props` | `transition-property` / `@keyframes` 里出现 `width/height/top/left/margin/padding` 等布局属性 | major |
| `reduced-motion-branch` | 文件里出现 `@keyframes` 却没有 `@media (prefers-reduced-motion: reduce)` 或 `html[data-reduced-motion="yes"]` 分支 | major |
| `no-infinite-decorative` | `animation-iteration-count: infinite` 且不在电台/呼吸室白名单 | major |
| `no-important-sprawl` | 单文件 `!important` 数量超过阈值（先统计现状再定） | minor（先只报告） |

- 输出格式对齐现有脚本：逐行 `[check-css-audit] FAIL <file>:<line> <rule> <snippet>`，末行汇总，退出码非零；`--quiet` 只出汇总。
- 首次运行先出「现状基线」，把既有违规逐条登记进 `design/exemptions.json`（含删除条件），再把门禁设为 blocker。

---

## 对微光阅读的建议

### P0 立刻做

1. **把已有五个门禁接进 CI 与 Taskfile**（落点：`.github/workflows/ci.yml` 新增 `design-gates` + `web-a11y` job 与 `changes` 过滤器；`Taskfile.yml` 的 `test:all` / `ci`；根 `README.md`「验证与测试」补 `check:contrast` / `test:a11y` / `test:visual`）。依据：发现 1。
2. **a11y 增加状态驱动扫描**（落点：`web/tests/a11y.spec.ts`）。当前微墨条 / 注脚卡 / 回退条 / 专注栏 / 新增「摘录」按钮**零覆盖**。依据：发现 2。
3. **重生成 `book-style-on` 三张基线并复跑 `--project=visual`**（落点：`web/tests/__screenshots__/visual/`，在基线机上执行）。依据：发现 4 + `docs/lanes/web-quality.md` 风险 1。
4. **补命中区几何断言**（落点：新增 `web/tests/hit-targets.spec.ts`）。axe 的 `target-size` 只到 24px，DESIGN 要求 32/44。依据：发现 3、4。
5. **修 README 的 MCP 版本与门禁清单漂移**（落点：根 `README.md` 的「设计研究、Skills 与 MCP」与「验证与测试」两节）。

### P1 值得做

6. **减动 / 强制颜色 / 对比度偏好的自动化断言**（落点：`web/tests/visual.spec.ts` 或新 `web/tests/media-prefs.spec.ts`）。依据：发现 7。
7. **窗口化像素复核脚本 + 标定**（落点：`scripts/visual-windowed-diff.mjs`）。依据：发现 10。
8. **零依赖 CSS/动效审计脚本**（落点：`scripts/check-css-audit.mjs` + `design/exemptions.json`）。依据：发现 23。
9. **`DESIGN.md` 宪章化 + 嵌套 `AGENTS.md`**（落点：`DESIGN.md` 头部与治理节、`AGENTS.md`、`web/AGENTS.md`、`crates/desktop/AGENTS.md`、`docs/AGENTS.md`）。依据：发现 18、19。
10. **截图评审流程文档化**（落点：`docs/DESIGN_REVIEW.md` 新增 §7「截图评审流程」；产出物目录 `target/review/<branch>/`）。依据：发现 8、15、16。
11. **契约纪律补齐：消费方版本钉住 + 按能力选期望的集成测试**（落点：`docs/UI_TRIAGE_CONTRACT.md`、`e2e/`）。依据：发现 20。

### P2 观察

12. **0 FPS 自动化断言**（落点：`crates/desktop/src/app/mod.rs` 的 `motion_frame_requests` + `ui-test` 用例）。先确认计数器语义再设阈值。
13. **lane 任务契约模板与路径边界 CI 检查**（落点：`docs/lanes/_TASK_CONTRACT.md` + CI）。依据：发现 21、22。
14. **Storybook / Chromatic / odiff / stylelint 明确不引入**，把理由写进 `docs/ROADMAP.md` 的「不做」清单，避免每轮重复评估。依据：发现 11、12、13、23。
15. **Figma Code Connect 模式**：如果未来真的引入设计稿工具，优先考虑「把代码与令牌暴露给 agent」的路径，而不是把设计稿当第二真源。依据：发现 14。

---

## 与现有实现的差距

| # | 现状（文件 / 页面） | 本轮建议 | 性质 |
|---|---|---|---|
| D1 | `.github/workflows/ci.yml`：无 `design-gates` / `web-a11y` / visual job；`ci-ok` 只聚合 6 个 job | §B | **未接线**（P0） |
| D2 | `Taskfile.yml`：`test:all` 缺 `check:contrast` / `test:a11y` / `test:visual`；`ci` 缺 `check:tokens` / `check:contrast` | §B 末条 | **未接线**（P0） |
| D3 | 根 `README.md`：「验证与测试」把 `test:all` 写成「以上全部」；MCP 版本写 `chrome-devtools-mcp@1.16.0`（37 tools），第二轮记录已升到 `1.17.0`（38 tools） | 修文档 | 文档漂移 |
| D4 | `web/tests/a11y.spec.ts`：只扫 2 个默认态；`WCAG_TAGS` 不含 `wcag22aa`；无 `resultTypes` | §C | **覆盖缺口**（P0） |
| D5 | `web/src/index.html`：`#selection-pill` / `#footnote-card` 为 `popover="manual"`、`#jump-back` 为 `hidden`、`#zen-bar` / `#zen-bottom-bar` 为 `hidden inert` | 状态驱动扫描 | 与 D4 叠加成盲区 |
| D6 | `web/tests/visual.spec.ts`：无 `page.mouse.move(-1,-1)`；冻结样式用 `addStyleTag`（不进内层 iframe，未用 `stylePath`）；8 张基线覆盖 3 主题 / 1 视口 / 1 语言 / 默认态 | §D1–D2 | 覆盖与确定性缺口 |
| D7 | `docs/lanes/web-quality.md` 风险 1：`book_style` on/off 基线 MD5 相同；reader lane 现已接线（`index.html` 含 `#excerpt-btn`） | 重生成 3 张 on 基线 | **基线可能已红** |
| D8 | 无命中区几何断言（DESIGN §2.3 的 32/44 只在 rubric 与人工走查里） | §C 第 3 段 | 缺件 |
| D9 | 无减动 / 强制颜色 / 对比度偏好的自动化用例 | §A2 G8 | 缺件 |
| D10 | 无 CSS 令牌与动效审计；`web/src/reader.css` 仍有手写 `:root` 色值（`--muted-ink:#4a627a` vs DESIGN `forest` 的 `#425F7D`，裁决未完成） | §H + 令牌迁移清单 | 既有漂移（web-quality lane 已记录） |
| D11 | 无 ARIA 契约快照（`toMatchAriaSnapshot` / `ariaSnapshot({mode:'ai',boxes:true})` 均未使用） | §A2 G12 | 缺件 |
| D12 | 无 0 FPS / 帧预算的 CI 断言（只有人工与 rubric） | §A2 G10 | 缺件 |
| D13 | 仓库根**无** `AGENTS.md`；`DESIGN.md` 无治理节与修订传播规则 | §F | 缺件 |
| D14 | lane 协作无任务契约文件、无路径边界自动检查、无「临时 worktree 全量门禁后 ff-only」集成机制 | §G | 缺件（第三轮 10 lane 已并行） |
| D15 | `web/node_modules` 为共享目录且禁止 `npm install`（`docs/DESIGN_REVIEW.md` §5） | 与「每 worktree 独立依赖」的通用建议冲突，见矛盾 | 需裁决 |

---

## 矛盾与缺口

**矛盾 / 表述差异**

1. **命中区口径三套并存**：WCAG 2.2 SC 2.5.8 = 24×24（或 24px 圆不相交）；2.5.5 Enhanced = 44×44；chrome-devtools 的 `a11y-debugging` skill 引 web.dev 写「at least 48x48 pixels with sufficient spacing」；本项目 DESIGN §2.3 是桌面 32×32 / 触控 44×44。**结论**：门禁以 DESIGN 为准（32/44），把 24 视为合规底线、48 视为外部建议，不因外部建议改契约。
2. **共享 `node_modules` vs 每 worktree 独立依赖**：AIES 手册建议每个 worktree 独立安装与独立 DB schema；本项目为省磁盘共享 `web/node_modules` 并禁止安装。**结论**：共享可接受，但代价是**任何 lane 都不能改依赖**，必须单独立项；这条应写进任务契约的 Prohibited paths。
3. **Playwright 官方「基线必须同环境」vs 期望 CI 里跑视觉门禁**：两者不可兼得。**结论**：视觉门禁不进通用 CI，改为「基线机 + PR 附件」；只有确定性门禁（对比度、令牌、a11y、CSS 审计）进 CI。
4. **`threshold` 语义的两套说法**：Playwright 文档说 `threshold` 是「acceptable perceived color difference between the same pixel … between 0 (strict) and 1 (lax)」，pixelmatch 8 README 进一步说明它是「per-pixel perceptual color difference, where 1 is the difference between black and white, not a share of the image」。本项目 `threshold: 0.1` 恰好等于 pixelmatch 默认值（比 Playwright 默认 0.2 严格）。
5. **Storybook 主线与 test-runner 的 peer 错位**（11.0.7 vs `^10.x`）：说明组件测试链路与主线版本不同步；本项目不引入，但若未来引入需先确认兼容矩阵。
6. **axe `target-size` 的启用方式**：文档同时存在「WCAG 2.2 规则默认禁用」与「`runOnly` tag 可与 `rules[id].enabled` 组合」两种表述，未说明 tag 过滤是否会绕过默认禁用 → **必须本地实验**（见发现 5 的待核实项）。

**缺口（未核实 / 需本地验证）**

- Playwright 1.65.1 内置的 pixelmatch 版本，以及升级到 1.66.x 是否改变差异判定（会影响全部基线）。
- `axe.getRules(['wcag22aa'])` 中 `target-size` 的 `enabled` 值。
- a11y 扫描是否真的覆盖到 EPUB 章节 iframe（同源、blob/srcdoc 细节未核对）；建议用 §C 第 2 段的自检断言一次性确认。
- `book_style` 三张 on 基线当前是否已失败（需在基线机跑一次 `--project=visual`）。
- CI 的 `node-version: '22'` 解析到的补丁版本是否满足 `stylelint@18.2.0` 的 `^22.22.2`（仅在决定引入 stylelint 时才需要）。
- 电台 2 条 `color-contrast` incomplete（`#fm-readout` / `#volume-readout` 压在动画画布与玻璃层上）仍需人工复核。
- 第三轮各 lane 的合并顺序与依赖图（`docs/research/round2/README.md` §6 只给了 lane 表，未给依赖顺序）。
- `web/src/reader.css` 的 `--muted-ink:#4a627a` 与 DESIGN `forest` 的 `#425F7D` 究竟以哪边为准（跨 lane 裁决未完成）。
- 本轮 `source_check` 未使用（provider 限流），关键结论均回到官方文档 / registry 元数据 / 仓库源码核对，未取得独立二次引文复核。

---

## 来源清单

**保留（按用途）**

- [axe-core API 文档（deque.com）](https://www.deque.com/axe/core-documentation/api-documentation/) — 「不测隐藏区域」原文、结果数组语义、性能提示
- [axe-core doc/API.md（develop）](https://raw.githubusercontent.com/dequelabs/axe-core/develop/doc/API.md) — `getRules().enabled`、`runOnly` + `rules.enabled` 组合、`resultTypes`、iframe 同源与 `frameWaitTime`
- [axe-core doc/rule-descriptions.md（develop，4.14）](https://raw.githubusercontent.com/dequelabs/axe-core/develop/doc/rule-descriptions.md) — WCAG 2.2 A&AA 仅 `target-size` 且默认禁用
- [@axe-core/playwright README](https://raw.githubusercontent.com/dequelabs/axe-core-npm/develop/packages/playwright/README.md) — 非 SemVer、`options()` 覆盖、`setLegacyMode`、自动注入所有 frame
- [Understanding SC 2.5.8 Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) — 24×24 / 24px 圆间距例外 / 与缩放无关 / 叠加层适用；2.5.5 = 44×44
- [Playwright · Visual comparisons](https://playwright.dev/docs/test-snapshots) — pixelmatch、`threshold`/`maxDiffPixels` 默认、`stylePath`、hover 建议、基线同环境警告
- [Playwright · Page API](https://playwright.dev/docs/api/class-page) — `emulateMedia`（reducedMotion/forcedColors/contrast）、`ariaSnapshot`（`mode:'ai'`、`boxes`）、`ariaSnapshotJSON`
- [pixelmatch README](https://raw.githubusercontent.com/mapbox/pixelmatch/main/README.md) + [registry: pixelmatch](https://registry.npmjs.org/pixelmatch/latest) — OKLab/HyAB、`threshold` 语义、`windowSize`/`ignoreMask`/`checkerboard`、CLI 退出码、8.0.0
- [registry: odiff-bin](https://registry.npmjs.org/odiff-bin/latest)、[registry: storybook](https://registry.npmjs.org/storybook/latest)、[registry: @storybook/test-runner](https://registry.npmjs.org/@storybook/test-runner/latest)、[registry: stylelint](https://registry.npmjs.org/stylelint/latest)、[registry: stylelint-declaration-strict-value](https://registry.npmjs.org/stylelint-declaration-strict-value/latest)、[registry: playwright-core](https://registry.npmjs.org/playwright-core/latest) — 版本、engines、peerDependencies 原始字段
- [Chromatic Pricing](https://www.chromatic.com/pricing) — 档位价格与 billed snapshots / turbosnaps
- [Figma Code Connect 文档](https://www.figma.com/code-connect-docs/) — 「给 Figma MCP server 提供真实代码引用以引导 agent」、Code Connect UI 一对多、Professional 单 framework、`figma-code-connect` skill
- [ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp) — 工具参考（`take_snapshot` / `take_screenshot` / `lighthouse_audit` / `emulate` / `performance_*`）、8 个随包 skills、遥测与 CrUX 开关
- [anthropics/skills](https://github.com/anthropics/skills) — `webapp-testing` skill（reconnaissance-then-action、networkidle、黑盒脚本）与仓库免责声明
- [agents.md](https://agents.md/) — 60k+ 项目、嵌套与「最近文件优先」、AAIF 托管
- [github/spec-kit](https://github.com/github/spec-kit) — constitution（SYNC IMPACT REPORT / Constitution Check / SemVer 治理）与 contract-driven development 指南
- [Parallel Agents and Git Worktrees（AIES Handbook，2026-11-06 v1.0）](https://www.ai-standards.dev/docs/handbook/parallel-agents-and-worktrees) — 任务契约八段、2–4 并发上限、路径边界 CI 检查、串行合并与重验
- [lanes SKILL.md（MIT）](https://www.jakobchristensen.com/agent-skills/lanes/SKILL.md) — 临时 worktree 集成 + ff-only + 全局锁、retry 不得缩减测试、红灯不许跳、命名文件 staging
- 本仓库只读核对：`.github/workflows/ci.yml`、`Taskfile.yml`、`README.md`、`web/playwright.config.ts`、`web/tests/a11y.spec.ts`、`web/tests/visual.spec.ts`、`web/src/index.html`、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`scripts/check-token-drift.mjs`、`docs/lanes/web-quality.md`、`docs/lanes/reader-web.md`、`docs/DESIGN_REVIEW.md`

**降级 / 未采用**

- Storybook 官网 `docs/releases/overview` — HTTP 404，路径已变，未核实新地址
- 各类「视觉回归工具对比」「AI 设计工具对比」博客（aidemo、wopee、toolpotion 等）— 编辑型对比、含厂商自述，仅作线索，不作结论依据
- BlazeDiff / Honeydiff / pixeldelta 等新 diff 引擎基准 — 与本项目 8 张基线的规模不匹配，未深究
- `source_check` — 本轮 provider 限流未使用
