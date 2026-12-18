# 研究：2025–2026 设计/前端质量门禁与桌面阅读器视觉验证

## 摘要

“高级感”不能由单一工具证明：CI 只能验证“不破坏高级感”的代理指标，审美判断仍须由有权的设计评审负责。可维护的组合是令牌、对比度、布局与键盘断言、固定环境截图、可访问性扫描、性能和人工评审。对 Glow Reading，GPUI 原生面、正文 WebView 与电台 WebView 必须分开验证，Chromium 截图不能替代原生层证据。以下“建议”均为研究者推断，不是厂商承诺。

## 主要发现

1. **令牌是 Figma、Rust、Web 的共享合同。** DTCG 于 2025-10-28 发布首个稳定版 2025.10，[官方公告](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/)称其生产可用；[FAQ](https://www.designtokens.org/faq/)同时提醒仍会演进且不在 W3C Standards Track。建议以仓库内 DTCG JSON 为唯一发布真源，用 [Style Dictionary](https://styledictionary.com/info/tokens/) 生成 CSS 变量和 Rust 常量。[Figma MCP](https://developers.figma.com/docs/figma-mcp-server/) 可把变量、组件与布局上下文送给编码代理，[Code Connect](https://developers.figma.com/docs/code-connect/) 把 Figma 组件映射到真实代码片段；但应让 Figma 停留在探索/提案层，经“令牌 PR → 生成物 → 视觉基线”单向进入仓库，别让 CI 依赖云端设计稿。

2. **Storybook 管隔离状态，Chromatic/Percy 管云端评审。** [Storybook](https://storybook.js.org/docs/writing-tests/accessibility-testing) 用 stories 与 play 函数覆盖状态和交互；[Chromatic](https://www.chromatic.com/docs/playwright/) 可从 Storybook 或 Playwright 捕获上传并做像素对比，[Percy](https://github.com/percy/percy-playwright) 提供 `percySnapshot(page, name)` 和 `toHaveScreenshot` drop-in。建议只给 WebView 控件（墨条、注脚、禅模式工具条、错误态）建 Storybook，完整 EPUB 与 GPUI 不入内。若需异地设计批注，再二选一接入评审层；两者都会上传页面数据，只应使用合成书稿与测试字体。

3. **像素回归要固定环境、显式容差、人工批准基线。** Playwright 的 `toHaveScreenshot()` 会等到连续两帧一致，[官方文档](https://playwright.dev/docs/test-snapshots)明确 OS、浏览器、硬件与无头模式都会影响渲染；基线应在同环境生成，`--update-snapshots` 只用于显式更新。建议只让 Linux 固定镜像跑视觉门禁，其他平台保留功能测试和原生冒烟，不共享 PNG。`web/playwright.config.ts` 片段：

```ts
expect: { toHaveScreenshot: {
  animations: 'disabled', caret: 'hide',
  threshold: 0.15, maxDiffPixelRatio: 0.002
}},
snapshotPathTemplate:
  '{testDir}/__screenshots__/{platform}/{projectName}/{arg}{ext}',
```

给视觉用例打 `@visual` 后，用 `npx playwright test --grep @visual` 校验，加 `--update-snapshots` 更新。容差只吸收抗锯齿噪声；重叠、裁切、焦点与颜色变量另用几何/样式断言，不能全交给模糊截图。

4. **axe 抓回归，但不签发无障碍合规。** [Storybook 文档](https://storybook.js.org/docs/writing-tests/accessibility-testing)称 axe-core 可自动发现最高约 57% 的 WCAG 问题（来自 Deque，属厂商研究），且结果含须人工确认的 `incomplete`；[axe 规则表](https://github.com/dequelabs/axe-core/blob/develop/doc/rule-descriptions.md)显示 WCAG 2.2 规则默认未启用。`@axe-core/playwright` 会注入所有 frame，适合 EPUB iframe。建议显式启用 `wcag2a`、`wcag2aa`、`wcag21aa`、`wcag22aa` 并要求违规为零；另按 DESIGN 公式用脚本验最终合成色（正文 7:1、辅助/强调 4.5:1、边界 3:1）。键盘、焦点恢复与 NVDA/VoiceOver 仍需人工。

5. **性能预算测桌面阅读器自己的体验。** [web.dev](https://web.dev/articles/vitals)的良好线是 LCP≤2.5s、INP≤200ms、CLS≤0.1（第 75 百分位），但这是网站的真实用户指标，离线桌面端不应只追 Lighthouse 分数。可用 [Lighthouse CI](https://googlechrome.github.io/lighthouse-ci/docs/configuration.html) 断言 `web/dist` 资源体积，再用原生插桩验 DESIGN 已有预算：选区微墨条≤140ms、墨痕显影≤180ms、转场 140–200ms、无输入 10 秒静止态实际重绘为 0。CI 噪声大，交互硬阈值放固定 runner 的原生基准或按周趋势告警；每 PR 卡确定性的体积、长任务与静止取帧契约。

6. **Agentic/computer-use 是探索层，不是最终裁判。** [Playwright Test Agents](https://playwright.dev/docs/test-agents)已有 planner、generator、healer；[Playwright MCP](https://github.com/microsoft/playwright-mcp)以可访问性树为主，不靠像素猜。它们适合补测试计划、探索键盘旅程、生成候选测试和定位器修复，但生成 diff、快照与 heal 必须人审。原生 GPUI 无 DOM，可让 computer-use 夜间跑冒烟并附截图，因不确定性高不宜作合并门禁。“高级感”的可自动代理是令牌覆盖、几何与留白、文本截断、状态完整、动效时长和性能；构图、品味、克制与情绪一致性仍由设计负责人按表签字。

## 针对 Glow Reading 的落地工作流

仓库已有 Playwright 1.65.1、GPUI `ui-test`、桥接漂移门禁与三平台冒烟；但 `reader.css` 仍手写令牌，部分测试夹具色值与 `DESIGN.md` 不完全一致；当前用 esbuild，迁 Vite 不改变门禁。建议落成四层：

1. **令牌与规格。** 新增 `design/tokens/glow.tokens.json`、`scripts/tokens-build.mjs`（Style Dictionary 生成 `web/src/generated/tokens.css` 与 `crates/desktop/src/ui/generated_tokens.rs`）、`scripts/check-contrast.mjs`。CI 执行 `node scripts/tokens-build.mjs && git diff --exit-code -- web/src/generated crates/desktop/src/ui/generated_tokens.rs`，并查对比度与缺失/越界令牌。`DESIGN.md` 仍是规格；另建 `docs/DESIGN_REVIEW.md` 保存状态矩阵和五项评审：焦点是否先落在内容、层级/留白/排印是否一致、空/载/错态是否同质、动效是否克制且可减、九主题×双语×200% 是否无裁切遮挡。

2. **场景与快照。** 在 `web/tests/visual.spec.ts` 固定合成 EPUB、字体并禁用动效，做约 15–20 张 smoke，不做全排列：九主题默认页；`forest/night` 在 900×680、1024×720、1280×800、zh/en、选区、注脚、错误/空态与 200% 缩放下取代表组合。正文含 iframe 用整页截图，浮层用 locator 截图；只遮系统光标，禁用大块 mask。Storybook 只收录可复用控件；现有 `test:web`、`test:ui` 继续跑功能及 GPUI 几何/语义回归。原生层由 `ui-test` 在固定 DPI/字体下导出截图，三平台冒烟只存证，不做跨平台像素比较。

3. **门禁。** `web/tests/a11y.spec.ts` 用 `AxeBuilder` 跑四标签并遍历 iframe，输出 `incomplete` 清单；`scripts/check-budgets.mjs` 读 `design/budgets.json` 检查 gzip 体积、无界动画、隐藏电台预热等确定契约；原生基准单独任务量时序与 0 FPS。CI 保存失败截图、diff、trace 与 HTML 报告。快照只由专门更新 PR 改动，禁止 CI 自动接受；`CODEOWNERS` 让设计负责人共同批准令牌、`__screenshots__/` 与 `DESIGN.md`。

4. **评审与代理。** PR 模板要求写目标、涉及令牌、前后截图、键盘/axe、动效/性能与主题降级；设计评审先看真实应用截图，再看 Storybook。每周由代理基于 seed 生成测试计划和修复候选，评审后才入库；每夜 computer-use 只跑原生路径并存证。若异地批注确有需要，再试用 Chromatic 或 Percy 接管评审 UI，并明确它与本地快照谁是唯一基线，避免双真源。

## 矛盾与未决

- DTCG 公告强调“production-ready”，FAQ 却说“仍在演进、不在 W3C 轨道”：可生产使用，但应锁定 2025.10 并评审升级。
- “axe 零违规=无障碍”不成立：官方文档明确其覆盖有限并含人工项。
- “像素零差异”与跨平台可重复性冲突：应固定环境，只把容差用于噪声。

## 缺失证据

- 未找到原生 GPUI 跨平台视觉回归的权威通用方案；本仓库 `ui-test` 能否稳定导出整窗截图仍需原型验证。
- 未找到 agentic/CUA 用作视觉质量门禁的独立可靠性评估，本文只引用官方机制。
- `source_check` 二次检索因限流失败，证据来自直接抓取的官方页面，未完成独立引文复核。

## 下一步

先在 Linux 固定镜像做 15–20 张快照原型并测多次运行的抖动率；同时落令牌生成与对比度脚本，替换手写色值；最后决定是否需要 Chromatic/Percy 的云端评审。

## 来源

- 保留：[DTCG 稳定版公告](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/)、[DTCG FAQ](https://www.designtokens.org/faq/)、[Style Dictionary](https://styledictionary.com/info/tokens/)、[Figma MCP](https://developers.figma.com/docs/figma-mcp-server/)、[Code Connect](https://developers.figma.com/docs/code-connect/)、[Playwright 视觉比较](https://playwright.dev/docs/test-snapshots)、[Playwright Test Agents](https://playwright.dev/docs/test-agents)、[Playwright MCP](https://github.com/microsoft/playwright-mcp)、[Storybook a11y](https://storybook.js.org/docs/writing-tests/accessibility-testing)、[@axe-core/playwright](https://github.com/dequelabs/axe-core-npm/blob/develop/packages/playwright/README.md)、[axe 规则表](https://github.com/dequelabs/axe-core/blob/develop/doc/rule-descriptions.md)、[Chromatic for Playwright](https://www.chromatic.com/docs/playwright/)、[Percy for Playwright](https://github.com/percy/percy-playwright)、[Web Vitals](https://web.dev/articles/vitals)、[Lighthouse CI 配置](https://googlechrome.github.io/lighthouse-ci/docs/configuration.html)。
- 未采用/降权：只有搜索摘要、无法核对版本与命令的 SEO 博客；Percy 官网为 JS 渲染页，改用其官方仓库 README；Chromatic 只采用官方文档。
