# R16 · 设计工程工作流 v3：让「高级感」可持续、可验证（第四轮增量）

> 增量基线：`docs/research/round3/R12-design-engineering-workflow.md`（2026-12-22）、`docs/research/round2/R09-design-workflow-2026.md`、`docs/lanes/tooling.md`、`docs/lanes/GATES.md`（2026-12-22 门禁报告）。
> 本轮只写**旧报告没写、没核实或已过期**的部分：① 第三轮标「待核实 / 需探针」的两件事（原生 GPUI 能否出像素、`target-size` 是否真跑）**已结案**；② 2026 下半年新出现的三个可直接借力的工具（`@google/design.md` CLI、impeccable detector 规则目录、LoAF 帧时间 API）；③ 本仓库「门禁绿但产品没接线」的具体清单；④ 五个**新**门禁提案（不含 R12 已提的 G6–G13，只写升级或全新角度）。
> 本轮为只读研究：未修改任何代码或配置，只写本报告。
> **检索限制（如实记录）**：`web_search` 的 Exa 配额在本次会话中多次 429（8 个查询里 5 个完全失败），`source_check` 未使用；所有关键结论改为**直接抓取原始页面 / registry 元数据 / 仓库 README**（npm registry JSON、crates.io API、docs.rs、MDN、官网文档页、GitHub raw）。impeccable 的**逐条规则页**（`/slop/<rule>/`）与 superdesign 的**隐私政策正文**是 JS 渲染，抓取失败 → 相关细节标「待核实」。行号凡未逐行核对的一律写「约」。

---

## 摘要（5 条可执行结论）

1. **原生面的像素证据早就有了，只是没人用它做门禁。** `crates/desktop/src/app/smoke.rs` 里的 `smoke_capture()` 已经在调用 `window.render_to_image()` 并把 PNG 写进 `GLOW_SMOKE_ARTIFACTS_DIR`，一次 smoke 产出 **22 张命名截图**（shelf / echo-panel / typography / search / highlights / reader-1024 / shelf-resume / mood / journal / themes / prism-* / totoro-* / spirited-* / lantern-* / howl-* / kiki-* / focus-timer-modal / radio / radio-pure-glow / radio-drawer / radio-bg-shelf）；CI 的 `smoke-windows` job 用 `if: always()` 把它们上传成 artifact。**R09 的「必须先做 0.5 天探针」可以结案：探针答案是「已经在用」。** 缺的不是能力，是基线目录、差异判定与复核纪律。
2. **「令牌门禁全绿」目前不等于「产品用了令牌」。** `scripts/tokens-build.mjs` 的头注释自述：`web/src/tokens.generated.css`「not imported yet」、`crates/core/src/tokens.generated.rs`「generated only, not wired into a module」。也就是说 `design-gates` 三个 job 证明的是**生成物没漂移**，不是**产品消费了真源**；web 侧手写色值仍由 `docs/DESIGN_REVIEW.md` §6 明确排除在 `check-token-drift` 之外。最高性价比的新门禁是「**令牌接线断言 + 零依赖 CSS/HTML 审计**」。
3. **DESIGN.md 现在可以被机器 lint 与 diff。** `@google/design.md` 已有 CLI：`lint`（11 条规则，errors 才 exit 1）、`diff before after`（after 的 errors/warnings 变多即判回归，exit 1）、`export --format dtcg`、`spec --rules-only --format json`。**但本仓库不能加 YAML front matter**：`DESIGN.md` 首行版本号被 core 单测 `design_ssot_version_matches_design_md_first_line` 钉住（DESIGN.md:1 与 §3.4.10 / S-12），而规范同时允许「章节内嵌 ```yaml 块」——这是唯一不破坏首行的接入方式。Windows 上还必须用 `npx -p @google/design.md designmd …`（`.md` 后缀会被编辑器关联劫持）。
4. **「AI 设计评审代理」里唯一值得借的是规则目录，不是二进制。** impeccable 的 detector 是 63 条确定性规则 + 6 条 design-review 模式（共 69 条 tell），每条标注捕获方式（source / browser / design review），CLI 支持 `--json/--github/--sarif/--gitlab/--list-rules/--scope/--viewport/--no-design-system/--report-unused-ignores`，存在 `DESIGN.md` 时还会检查字体 / 颜色 / 圆角 / 字号越界。**但它的引擎是平台二进制**（`@impeccable/cli-<os>-<arch>`，缺失时回退到 `~/.impeccable/bin` 或一次性下载），与 `AGENTS.md` §7.3「不要执行 `npx impeccable install`」是同一类供应链风险；而且目录里有一条 `cream-palette`（米色 / 暖纸面）**正面命中本项目的既定品牌识别**。结论：抄规则、抄「三类证据」结构、抄 ignore-with-reason 机制；不跑它的二进制。
5. **门禁接线还剩四处可机械修复的缺口（都已实测绿）**：`check-shader-origin` 现在 7 个文件声明齐全、0 违规（GATES.md §1 门禁 9），却仍未进 `design-gates`，`changes.design` 过滤器也不含 `scripts/check-shader-origin.mjs` 与 `web/src/radio/shaders/**`；`task test:all` 缺 `check:contrast` / `check:tokens-build` / `test:a11y` / `check:shaders`；`docs/DESIGN_REVIEW.md` §7 仍写「当前仓库有 4 个文件缺声明」（**已过期**）；`verify-skills.mjs` 没有 Taskfile 入口。

---

## 关键发现

### 1. 原生窗口像素捕获已在生产路径上（结案 R09 探针）
- **结论**：`crates/desktop/src/app/smoke.rs` 约第 12–26 行的 `smoke_capture(&self, window, name)` 依次 `fs::create_dir_all(dir)` → `match window.render_to_image()` → `image.save(dir.join(format!("{name}.png")))`；`smoke_artifacts_dir()` 读 `GLOW_SMOKE_ARTIFACTS_DIR`，缺省落到 `store.root/artifacts`。同文件约第 300–760 行的状态机里共 **22 处 `self.smoke_capture(window, "<name>")`**（shelf、echo-panel、typography、search、highlights、reader-1024、shelf-resume、mood、journal、themes-first-frame、themes、prism-shelf、prism-mood、totoro-shelf、spirited-shelf、lantern-shelf、howl-shelf、kiki-shelf、focus-timer-modal、radio、radio-pure-glow、radio-drawer、radio-bg-shelf）。`scripts/smoke-windows.ps1` 每次运行前清掉 artifacts 里的 `.png` / `.txt`；`.github/workflows/ci.yml` 的 `smoke-windows` job 以 `if: always()` 上传 `target/smoke-check/artifacts/`。`crates/desktop/src/main.rs` 在 smoke-test 下不恢复也不落盘窗口状态、窗口尺寸由 `GLOW_SMOKE_START_SIZE` 决定（缺省 1280×820）、最小窗 1024×720，并在 Windows 上强制 `GPUI_DISABLE_DIRECT_COMPOSITION=true`。
- **来源**：本仓库 `crates/desktop/src/app/smoke.rs`、`crates/desktop/src/main.rs`、`scripts/smoke-windows.ps1`、`.github/workflows/ci.yml`
- **证据类型**：本地代码（只读核对）｜**置信度**：高（存在性与产出物）／中（跨机器确定性未测）
- **推论（研究者推断）**：`docs/lanes/GATES.md` §5 写「shelf-craft / journey / journal 的原生窗口截图（各 lane 均未产出）」——那句话指的是**人工评审用的截图**；自动产出的 22 张 PNG 一直存在，只是从未被 diff、从未被评审、也从未入库为基线。

### 2. gpui-kit 已到 1.1.0；`render_to_image` 不在 gpui-kit 文档里，升级要回归验证
- **结论**：crates.io API 显示 `gpui-kit` `max_version = 1.1.0`、`num_versions = 21`、`created_at = 2026-09-03`、累计下载 1,137,218；本仓库 `crates/desktop/Cargo.toml` 钉 `gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`。docs.rs 的 **1.1.0 与 0.9.0 根页面都搜不到 `render_to_image` / `screenshot` / `TestAppContext`**；两者都提供 `TestSupportExt`（“Fluent UI test observation, inert unless `test-support` is enabled. Registers an existing element for UI queries. Its native accessibility properties are read automatically; there are no test-only property setters.”）与 `HeadlessAtlas`（“A sprite atlas for windows without a GPU … so glyph, SVG, and image painting can run to completion in tests and headless platforms.”，源码指向 `gpui 0.3.0` 的 `platform.rs`）。
- **来源**：[crates.io API: gpui-kit](https://crates.io/api/v1/crates/gpui-kit)、[docs.rs gpui-kit latest](https://docs.rs/gpui-kit/latest/gpui_kit/)、[docs.rs gpui-kit 0.9.0](https://docs.rs/gpui-kit/0.9.0/gpui_kit/)、[TestSupportExt](https://docs.rs/gpui-kit/latest/gpui_kit/trait.TestSupportExt.html)、[HeadlessAtlas](https://docs.rs/gpui-kit/latest/gpui_kit/struct.HeadlessAtlas.html)
- **证据类型**：官方文档 + registry 元数据 + 本地代码｜**置信度**：高（版本与文档事实）／中（升级风险为推断）
- **含义（推断）**：截图能力来自 `gpui` 的 `Window::render_to_image()`，而 gpui-kit 文档不承诺它 → **任何 gpui-kit / gpui-webview 升级都必须重跑 smoke 并复核 22 张 PNG**，这条应写进升级清单。

### 3. `@google/design.md`：lint + diff + dtcg 导出，格式仍 alpha
- **结论**：仓库 README 现在给出 CLI：`npx @google/design.md lint DESIGN.md`（结构化 JSON findings，`errors` 才 exit 1）、`diff <before> <after>`（输出 tokens 的 added/removed/modified 与 findings delta，**after 的 errors/warnings 变多即 `regression: true`、exit 1**）、`export --format json-tailwind|css-tailwind|tailwind|dtcg`、`spec [--rules] [--rules-only --format json]`。lint 共 **11 条规则**：`broken-ref`(error)、`missing-primary`(warning)、`contrast-ratio`(warning，**只到 WCAG AA 4.5:1**)、`orphaned-tokens`(warning)、`token-summary`(info)、`missing-sections`(info)、`missing-typography`(warning)、`section-order`(warning)、`unknown-key`(warning)、`token-like-ignored`(warning)、`omitted-rules`(info)。令牌可放 front matter **或「章节内嵌 ```yaml 代码块」**；未知章节「Preserve; do not error」，重复章节标题与重复顶层 YAML 键才是 error。Windows 注意事项：直接 `npx @google/design.md` 可能因 `.md` 文件关联把文件在编辑器里打开而没有输出，须用 `npx -p @google/design.md designmd …`。状态仍写 `version: alpha`。
- **来源**：[google-labs-code/design.md README（raw）](https://raw.githubusercontent.com/google-labs-code/design.md/main/README.md)
- **证据类型**：一手源码（README）｜**置信度**：高
- **对本项目的硬约束**：`DESIGN.md:1` 首行是 `# 微光阅读 · Glow Reading 交互设计规格 v2.4`，且 `crates/core/src/online.rs` 的 `DESIGN_SSOT_VERSION = "2.4"` 与单测 `design_ssot_version_matches_design_md_first_line` 以首行为判据（DESIGN.md 第 3 行自述）→ **加 front matter 会把首行变成 `---`，直接打红 core / ui 门禁**。唯一安全形态是章节内嵌 yaml 块，且必须由 `tokens-build.mjs` 生成、不手写。
- **不要用它替代对比度门禁**：`contrast-ratio` 只到 4.5:1，本项目是 7.0 / 4.5 / 3.0 三档（`scripts/check-contrast.mjs` 218 对）。

### 4. impeccable detector：63 + 6 条规则的「确定性设计 QA」成熟样本
- **结论**：CLI README 写明 detector 扫描 HTML / CSS / JSX / TSX / Vue / Svelte 文件，共 **63 条确定性规则**，含 AI-slop 特征（side-tab accent、gradient text、紫 / 青渐变、发光强调色、border+radius 冲突）、排版（Inter / Roboto、扁平层级、单一字体）、颜色对比（WCAG AA、彩色底上的灰字、纯黑 / 纯白）、布局（嵌套卡片、单调间距、全居中）、动效（bounce / elastic、布局属性过渡）、质量（过小正文、挤压内边距、超长行、小命中区）。命令面：`detect [file|dir|url…]`、`--json`、`--github`、`--sarif`、`--gitlab`、`--list-rules`、`--report-unused-ignores`、`--scope type,layout`、`--viewport 390x844`、`--no-design-system`、`--no-advisory`、`--no-inline-ignores`、`--no-config`、`--quiet`；**退出码 `0` 无 primary findings / `2` 有 primary findings / `1` 目标不可扫**（多目标部分失败时 operational failure 优先）。**存在本地 `DESIGN.md` 时会检查文档化的字体 / 颜色 / 圆角 / 字号**（`.impeccable/design.json` 提供结构化令牌与字阶）；ignores 可带理由：`impeccable ignores add-value overused-font Inter --reason "Brand font"`。许可证 Apache-2.0，CLI 本身不需要账号；但 npm 包只是 launcher，引擎是 `impeccable` 平台二进制（`@impeccable/cli-<os>-<arch>`，查找顺序 `IMPECCABLE_BIN` → 平台包 → `~/.impeccable/bin/<version>/` → 下载固定版本）。官网 `/slop` 页把 69 条 tell 分成 **Source / Browser / Design review** 三种捕获方式。
- **来源**：[README.npm.md（raw）](https://raw.githubusercontent.com/pbakaus/impeccable/main/README.npm.md)、[impeccable.style/slop](https://impeccable.style/slop)、[docs/detector](https://impeccable.style/docs/detector)、[docs/cli](https://impeccable.style/docs/cli/)
- **证据类型**：一手源码（README）+ 官方文档｜**置信度**：高（CLI 与目录事实）／中（对 plain `.ts` 的覆盖、对我们中文散文式 DESIGN.md 的解析能力为推断，**待核实**）
- **对本项目的两条硬冲突**（目录原文）：`Cream / beige palette — Caught in your source`（= 我们的暖纸面品牌识别，`AGENTS.md` §1.6 已把它钉死为既定识别）；`Label above a heading`（≈ 我们禁的装饰性双语眉题）。
- **付费面**：官网文档索引列有 Pro / Team（“First critique on a pull request — Connect your GitHub organization on Team, set up previews, and get a rendered design critique on every frontend pull request”）→ 属于「把渲染结果送到第三方」的一类，与 `AGENTS.md` §7.6 的禁令同源。

### 5. 三类「agentic 设计画布」的共同陷阱（已逐页核对）
- **结论**：
  - **21st.dev（原 Magic Chat）**：MCP 的 `generate` 工具「returns a url to open and watch it build, **not inline code**」；两种模式 `code`（React/shadcn + live sandbox）与 `sketch`（自包含 HTML/Tailwind）；免费档「2 free copies / day，**5 free Design Bug Bot reviews**」，Design Bug Bot 即「PR design reviews with findings and fix code」，5 次后需 AI credits（Builder $6/月起；Builder+AI 500 credits $15/月、1000 $30、2000 $60；Team $7.50 / $18.75 每席）。
  - **Subframe**：画布「built on HTML & React」；自带「Motion library. Open-source React animations, Motion components, and **WebGL shaders** your agent can adapt to your app」；「Capture to canvas. Select an element in the browser, then copy & paste to the canvas」；通过 MCP 接入 agent。
  - **pen.dev（pencil.dev 跳转至此）**：agentic canvas，「Try importing any website or app as editable layers」、内置浏览器、「custom WebGL pipeline」、「Vibe Shaders」，可用 Claude / ChatGPT 订阅或 API key、MCP / WebMCP / CLI 接入。
  - **superdesign**：skill 需先 `npm install -g @superdesign/cli@latest` + `superdesign login`，画布项目建在其平台（`create-project` / `iterate-design-draft`）；原开源 IDE 扩展仓库自述「no longer actively maintained」，LICENSE 为 **AGPLv3 + 标 `@license Enterprise` 的商业文件**；npm 上 `@superdesign/cli` 标 MIT、0.14.0（2026-08-31 更新）。
- **来源**：[21st.dev/magic](https://21st.dev/magic)、[21st pricing](https://21st.dev/pricing)、[subframe.com](https://www.subframe.com/)、[pen.dev](https://pen.dev/)、[superdesign-skill README（raw）](https://raw.githubusercontent.com/superdesigndev/superdesign-skill/main/README.md)、[superdesign LICENSE（raw）](https://raw.githubusercontent.com/superdesigndev/superdesign/main/LICENSE)、[npm: @superdesign/cli](https://www.npmjs.com/package/@superdesign/cli)
- **证据类型**：官方页面 / 一手源码｜**置信度**：高（页面原文）／中（superdesign「代码上下文会被上传」这一点只见于第三方摘要，其隐私政策正文 JS 渲染抓取失败，**待核实**）
- **结论性判断（研究者推断）**：四者与本项目的冲突点分别是——产物栈不匹配（React/Tailwind vs Rust GPUI + vanilla TS）、动效库与第三方着色器（违反 `AGENTS.md` §2.4 / §3.2）、把当前 UI 送出仓库（违反 §7.6）。**都不引入**；可借的只有「生成 → 候选稿 → 门禁放行」的流程位置。

### 6. 帧时间与「静止态 0 FPS」现在有比计数器更硬的证据：LoAF
- **结论**：Long Animation Frames（LoAF）定义为「a rendering update that is delayed beyond 50ms」；`PerformanceLongAnimationFrameTiming` 提供 `blockingDuration`（长任务 >50ms 的部分各减 50ms，加渲染时间）、`firstUIEventTimestamp`、`renderStart`、`styleAndLayoutStart`、`paintTime`、`presentationTime`（**UI 更新真正画到屏幕的时刻**）、`scripts[]`（每个脚本的 `invoker` / `invokerType` / `sourceURL` / `sourceFunctionName` / `forcedStyleAndLayoutDuration`）。观测方式：`new PerformanceObserver(list => …).observe({ type: "long-animation-frame", buffered: true })`；`performance.getEntriesByType("long-animation-frame")` 的缓冲上限是 **200 条**，超出即丢弃，所以推荐 observer。规范：W3C Long Animation Frames API；MDN 页最后修改 2026-10-22；60fps 要求每帧约 16ms。
- **来源**：[MDN: PerformanceLongAnimationFrameTiming](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceLongAnimationFrameTiming)、[MDN: Long animation frame timing](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Long_animation_frame_timing)
- **证据类型**：官方文档｜**置信度**：高（API 事实）／低（**本项目 WebView2 运行时是否支持未核实**，MDN 兼容表未取到）
- **含义（推断）**：`docs/DESIGN_REVIEW.md` R-06 明确「计数器 ≠ 实际帧」。LoAF 的 `presentationTime` 是浏览器侧记录的呈现时刻，可作为「静止态无呈现」的独立证据；即使 WebView2 不支持，Playwright（Chromium）侧可先落地。

### 7. 版本基线：第三轮之后没有新的 axe / Playwright 大版本
- **结论**：npm registry `latest`：`@playwright/test@1.66.1`（本仓库钉 `1.65.1`）、`@axe-core/playwright@4.14.1`（依赖 `axe-core ~4.14.1`，仓库写 `^4.14.1`）、`axe-core@4.14.1`、`pixelmatch@8.0.0`（ISC）。registry 的 `tmp` 时间戳显示 Playwright 1.66.1 与 axe 4.14.1 分别在 2026-12 中下旬发布（按毫秒时间戳换算，**约**，非官方发布日期）。
- **来源**：[registry: @playwright/test](https://registry.npmjs.org/@playwright/test/latest)、[@axe-core/playwright](https://registry.npmjs.org/@axe-core/playwright/latest)、[axe-core](https://registry.npmjs.org/axe-core/latest)、[pixelmatch](https://registry.npmjs.org/pixelmatch/latest)
- **证据类型**：registry 元数据（原始字段）｜**置信度**：高
- **含义**：唯一待评估的升级仍是 Playwright 1.65.1 → 1.66.1，而它会改变内置 pixelmatch 的判定口径（R12 发现 10 的「待核实」至今未解）→ 升级前必须先做基线抖动测量。

### 8. 本仓库「门禁绿但没接线」清单（本地核对）
- **结论**：① `scripts/tokens-build.mjs` 头注释自述生成物 `web/src/tokens.generated.css`「not imported yet」、`crates/core/src/tokens.generated.rs`「generated only, not wired into a module」；② `docs/DESIGN_REVIEW.md` §7 写「着色器来源 … **当前仓库有 4 个文件缺声明**，所以先不进 CI」，而 `web/src/radio/shaders/{common,healing,hearthEmber,moonlitCaustics}.ts` 文件头均已有来源声明、`docs/lanes/GATES.md` §1 门禁 9 记录「7 个文件声明齐全 0 违规」；③ `.github/workflows/ci.yml` 的 `design-gates` 只跑三个脚本，`changes.design` 过滤器只列 `design/**` 与三个脚本，**不含** `scripts/check-shader-origin.mjs` 与 `web/src/radio/shaders/**`；④ `Taskfile.yml` 的 `test:all` 只到 `check:tokens`，缺 `check:contrast` / `check:tokens-build` / `test:a11y` / `check:shaders`；⑤ `scripts/verify-skills.mjs` 无 Taskfile 入口（`docs/lanes/GATES.md` §6 已记为差异）。
- **来源**：本仓库上述文件 + `docs/lanes/GATES.md`
- **证据类型**：本地代码 / 文档（只读核对）｜**置信度**：高

### 9. 状态驱动 a11y 已落地（第三轮 P0-2 完成），剩余缺口是几何与媒体偏好
- **结论**：`web/tests/a11y.spec.ts` 现在有 `state-driven axe scan over every hidden reading-surface layer`，覆盖 6 个状态（`selection-pill` / `margin-markers` / `footnote-card` / `jump-back` / `tts-bar` / `zen-bars`），每个状态都扫父文档 **与** 章节 iframe（iframe 是 `sandbox="allow-same-origin"`，由父文档用已注入的 axe `axe.run({include:[doc.body]})` 驱动），并断言 `evaluatedRuleIds` 含 `target-size`、`evaluatedNodeCount > 0`；`WCAG_TAGS` 含 `wcag22aa`，`rules: {'target-size': {enabled: true}}`，`options()` 内含 `runOnly`（因 `options()` 会整体覆盖 `withTags()`）。
- **来源**：本仓库 `web/tests/a11y.spec.ts`
- **证据类型**：本地代码｜**置信度**：高
- **含义**：R12 的发现 2 / 3 / 5 / 6 与建议 P0-2 **已结案**；仍未做的是命中区几何（DESIGN §2.3 的 32×32 / 44×44，axe 只兜 24×24）与 `emulateMedia` 的减动 / 强制颜色 / `contrast: 'more'` 断言。

### 10. 视觉基线的确定性仍缺三项（本地核对）
- **结论**：`web/tests/visual.spec.ts` 的 `SCREENSHOT_OPTIONS` 只有 `animations/caret/scale/threshold:0.1/maxDiffPixelRatio:0.01`；**没有** `page.mouse.move(-1, -1)`（Playwright 官方建议，截图会带上 hover 态）；冻结样式用 `page.addStyleTag(READER_FREEZE_CSS)`，只作用于主框架，**未用 `stylePath`**（R09 已核实 `stylePath` 会穿透 Shadow DOM 与内层 iframe）；基线共 8 张 = 3 空间（paper / night / spirited）× `book_style` on/off + 2 电台场景，视口 1024×720、`deviceScaleFactor: 1`、SwiftShader、1 语言、默认态；无错误态 / 空态 / 锁态 / 减动 / 强制颜色 / 200% 缩放 / en-US。
- **来源**：本仓库 `web/tests/visual.spec.ts`、`web/playwright.config.ts`
- **证据类型**：本地代码｜**置信度**：高

---

## 可直接落地的规格

### A. 工作流升级清单（按「先接线、再新增」排序）

| # | 动作 | 命令 / 配置 | 成本 | 阻塞 |
|---|---|---|---|---|
| W1 | `check-shader-origin` 进 `design-gates`（现已绿） | `design-gates` 追加一步 `node scripts/check-shader-origin.mjs --quiet`；`changes.design` 追加 `scripts/check-shader-origin.mjs`、`web/src/radio/shaders/**` | 小 | 是 |
| W2 | `task test:all` 补齐设计门禁 | 在 `test:all` 末尾追加 `check:tokens-build` / `check:contrast` / `test:a11y` / `check:shaders`（`ci` 已有前三个 + `check:tokens`） | 小 | 是 |
| W3 | `verify-skills` 给本地入口 | `Taskfile.yml` 新增 `check:skills: node scripts/verify-skills.mjs --quiet`（**不进 CI**：基线含本机绝对路径） | 小 | 否 |
| W4 | 修 `docs/DESIGN_REVIEW.md` §7 的过期结论 | 把「当前仓库有 4 个文件缺声明」改为「已补齐，门禁已接入 `design-gates`」，并同步 W1 的 job 名 | 小 | 是（文档即门禁的一部分） |
| W5 | 视觉基线确定性补齐 | `visual.spec.ts`：截图前 `await page.mouse.move(-1, -1)`；把 `READER_FREEZE_CSS` 落成 `web/tests/visual/freeze.css` 并改用 `stylePath`；保持 `threshold: 0.1` + `maxDiffPixelRatio: 0.01` | 小 | 否（基线会变，需在基线机重生成） |
| W6 | 原生 22 张 PNG 进评审证据包 | smoke 跑完后把 `target/smoke-check/artifacts/*.png` 复制到 `target/review/<branch>/native/`，与 WebView 截图并列；评审只看图不看源码 | 小 | 否 |
| W7 | Playwright 升级前置测量 | 升级 1.66.1 **之前**：同一 commit 连跑 5 次 `--project=visual`，记录每张基线的 `maxDiffPixelRatio` 与最密集 16×16 窗口差异，取 P95×1.5 作为新阈值；升级后再跑一次比较 | 中 | 否 |
| W8 | 命中区几何用例（继承 R12 G7，仍缺） | 新增 `web/tests/hit-targets.spec.ts`：`getBoundingClientRect` 断言桌面 ≥32×32、`pointer:coarse` ≥44×44 | 小 | 是 |
| W9 | 媒体偏好用例（继承 R12 G8，仍缺） | `page.emulateMedia({reducedMotion:'reduce', forcedColors:'active', contrast:'more'})` + 断言「减动无位移 / 强制颜色有真实边框 / `contrast:'more'` 下正文仍 ≥7.0」 | 中 | 是 |
| W10 | 反 slop 规则目录对齐 | 把 impeccable 69 条 tell 抄成 `design/slop-rules.json`（规则 id / 捕获方式 / 我们的判定），冲突规则写进 `design/slop-exemptions.json`（含理由与删除条件） | 中 | 否（先只报告） |

### B. 五个新门禁提案

#### NG-1　原生窗口截图基线 + 窗口化像素复核（补 R12 未覆盖的原生面）
- **为什么新**：R09 / R12 都假设「原生面只能存证、不能做像素门禁」，前提是 `render_to_image` 未知；现在已知它可用且已产出 22 张 PNG。
- **检查什么**：smoke 产出的 22 张 PNG 与 `docs/review/native-baselines/*.png` 的差异。
- **命令（建议）**：`cargo run -p glow-reading --example native_visual_diff -- --baseline docs/review/native-baselines --actual target/smoke-check/artifacts --window 16 --max-window 28 --max-ratio 0.01`（新 example，用已依赖的 `image = { version = "0.25", features = ["png"] }`，**不引入新依赖**）。
- **阈值（先标定再写死）**：总量 `maxDiffPixelRatio ≤ 0.01`（与 WebView 侧一致）**且**「最密集 16×16 窗口差异像素 ≤ 28」。28 是占位值：先用同一 commit 连跑 5 次取 P95×1.5 标定，把标定日期与机器指纹写进脚本常量。
- **退出码**：`0` 通过／`1` 超阈值／`2` 尺寸不同或文件缺失（与 pixelmatch CLI 的 `65`/`64` 语义对齐思路一致，但本项目统一 0/1/2）。
- **失败怎么办**：人工看 diff PNG；是回归就修代码，是预期变化就走「基线更新 PR」（附旧 / 新 / diff 三张图 + 理由）。**禁止在 CI 跑 `--update-snapshots` 等价物**；基线只允许在基线机由人执行。
- **必须先解决的确定性风险**：`windows-latest` 镜像会随微软更新；原生壳用系统字体（`cosmic-text`）+ 主题封面图；因此 **NG-1 初期非阻塞**（`continue-on-error: true`，不进 `ci-ok`），并记录 runner 镜像版本、GPU/软件光栅、分辨率、电源。转阻塞的条件：连续 4 周在固定 runner 上零抖动且基线由 codeowner 审批过一次。
- **落点**：`crates/desktop/examples/native_visual_diff.rs`（新）、`.github/workflows/ci.yml` 新 job `native-visual`（windows-latest，非阻塞）、`docs/review/native-baselines/`（新）、`docs/DESIGN_REVIEW.md` §7 追加一行。

#### NG-2　静止态 0 FPS：原生双计数器 + Web rAF/LoAF
- **检查什么**：转场结束、无输入后 10 秒内——原生：`smoke_render_count` 与 `motion_frame_requests` 增量均为 0；Web：注入的 rAF 计数增量 0 且 `long-animation-frame` 条目 0。
- **原生实现（建议）**：在 `smoke_tick` 的收尾阶段插入一个「rest」步：记录两个计数器 → `cx.defer_in(10s)` → 断言增量 0，不满足即 `smoke_fail`。**前置核实（必须）**：`smoke_tick` 自身是否每 tick 调用 `cx.notify()`（若会，render 计数必然增长，断言必须只针对 `motion_frame_requests`，或先让 tick 在 rest 期间静默）。
- **Web 实现（建议）**：

```ts
// web/tests/idle-frames.spec.ts（新增，project: lane 或新 project idle）
const before = await page.evaluate(() => {
  (window as any).__raf = 0;
  (window as any).__loaf = [];
  const tick = () => { (window as any).__raf++; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
  new PerformanceObserver((l) => (window as any).__loaf.push(...l.getEntries().map((e) => e.duration)))
    .observe({ type: 'long-animation-frame', buffered: false });
  return { raf: (window as any).__raf, loaf: 0 };
});
await page.waitForTimeout(10_000);
const after = await page.evaluate(() => ({ raf: (window as any).__raf, loaf: (window as any).__loaf.length }));
expect(after.raf - before.raf, 'no animation frame may be requested at rest').toBe(0);
expect(after.loaf, 'no long animation frame at rest').toBe(0);
```

  - 电台页按 DESIGN §6.3 的**唯一例外**处理：前台暂停呼吸（帧间隔 ≥50ms、无音频驱动、无视频帧、无遥测重绘）单独一条用例，不断言 0；`__glowRadioDebug()` 的 `rafCount / active / frozen / reducedMotion / timeDelta` 作为佐证。
  - 若 WebView2 运行时不支持 LoAF（**待核实**），该断言降级为「只报不判」，并在报告里写明。
- **退出码**：Playwright 断言失败即红；原生走 `GLOW_SMOKE_FAILED`（现有机制）。
- **落点**：`crates/desktop/src/app/smoke.rs`（rest 步）、`web/tests/idle-frames.spec.ts`（新）、`Taskfile.yml` 的 `test:a11y` 旁新增 `test:idle`。

#### NG-3　令牌接线 + 零依赖 CSS/HTML 反 slop 审计
- **检查什么**（零依赖 Node 脚本 `scripts/check-css-audit.mjs`，与既有三个脚本同风格）：
  1. **接线断言（新）**：`web/src/reader.css` 与 `web/src/radio/*.css` 必须 `@import`/`url()` 到 `web/src/tokens.generated.css`（或全部颜色来自 `var(--…)`）；`crates/core` 侧由 `check-token-drift` 覆盖，但需断言 `tokens.generated.rs` 至少被一个模块 `include!`/`mod` 引用（否则报「生成物未消费」）。
  2. **裸色值**：`web/src/**/*.css|ts|html` 中 `#rgb/#rrggbb/#rrggbbaa` 不在白名单 → blocker（生成物与 `design/exemptions.json` 除外）。
  3. **动效纪律**：`transition: all` / `transition-property: all` = 0；时长 >200ms（减动分支 >100ms）= 0；`@keyframes` 只允许 `transform/opacity/clip-path`；含 `@keyframes` 的文件必须有 `@media (prefers-reduced-motion: reduce)` 或 `html[data-reduced-motion="yes"]` 分支；`animation-iteration-count: infinite` 仅允许电台白名单。
  4. **反 slop 目录对齐**（借 impeccable 目录，抄 id 不跑二进制）：`gradient-text`、`dark-glow`、`radial-halo`、`side-tab`、`border-accent-on-rounded`、`repeating-stripes-gradient`、`bounce-easing`、`pulsing-dot`、`marquee`、`overused-font`（Inter/Roboto）、`all-caps-body`、`justified-text`、`kicker-above-heading`、`nested-cards`、`monotonous-spacing`、`tiny-text`、`tight-leading`、`low-contrast`（交由 `check-contrast` 判，不重复实现）、`design-system-{font,color,radius,font-size}`（越界即报：圆角必须落在 6–8px、字号与字体必须来自令牌）。
- **豁免登记**：`design/slop-exemptions.json`，每条含 `rule` / `file` / `value` / `reason` / `deleteWhen`。**必须预置**：`cream-palette`（暖纸面是既定品牌识别，`AGENTS.md` §1.6）、`single-font`（我们只有两套字体角色，DESIGN §2.3）、`italic-serif-display`（若命中 Newsreader 斜体用法，需人工确认是否属正文体例）。指向不存在规则的豁免直接失败（防豁免腐烂，沿用 `check-token-drift` 的做法）。
- **阈值与退出码**：`0` 通过／`1` 违规／`2` 读取或解析失败；首跑先出「现状基线」，把既有违规逐条登记豁免后再设为 blocker。
- **落点**：`scripts/check-css-audit.mjs`（新）、`design/slop-exemptions.json`（新）、`Taskfile.yml` `check:css-audit`、`design-gates` 追加一步。

#### NG-4　DESIGN.md 规格回归门禁（lint + diff + 修订传播）
- **检查什么**：
  1. `designmd lint DESIGN.md` → 记录 findings（errors 才阻塞；warnings 只登记基线）。
  2. `designmd diff <main 上的 DESIGN.md> <PR 上的 DESIGN.md>` → `regression: true` 或 tokens 被删除即阻塞（新增令牌只提示）。
  3. **修订传播**：当 PR 改动 `DESIGN.md` 时，要求同一 PR 至少触及 `design/SYNC_MAP.json` 里列出的同步对象（`AGENTS.md`、`docs/DESIGN_REVIEW.md`、`docs/UI_TRIAGE_CONTRACT.md`、`design/tokens/**`、`scripts/check-*.mjs`），否则在 PR 上贴 checklist 失败。
- **命令（Windows 安全形式）**：`npx -p @google/design.md designmd lint DESIGN.md`；`npx -p @google/design.md designmd diff "$BASE_DESIGN" DESIGN.md`；`designmd spec --rules-only --format json` 可把规则表喂给 agent。
- **接入前提（硬约束）**：`web/node_modules` 是共享目录且禁止 `npm install`/`npm ci`（`docs/DESIGN_REVIEW.md` §5）→ **需要单独立项**决定版本与落地位置（CI 里 `npx -p` 即可；本地 agent 需明确缓存目录）。格式仍是 `alpha`，规则可能变 → 门禁先非阻塞跑两周收集 findings。
- **不得破坏的既有约束**：**不能加 front matter**（首行版本号被 `design_ssot_version_matches_design_md_first_line` 钉住）；令牌块只能作为「章节内嵌 ```yaml 块」由 `scripts/tokens-build.mjs` 生成（新增一个 `design-md` 输出目标），**禁止手写**。
- **落点**：`scripts/tokens-build.mjs`（新增 design-md 目标）、`design/SYNC_MAP.json`（新）、`.github/workflows/ci.yml` 新 job `design-spec`（非阻塞 → 稳定后阻塞）。

#### NG-5　门禁接线一致性（gate-docs sync）
- **检查什么**（`scripts/check-gate-docs.mjs`，零依赖）：
  1. `scripts/check-*.mjs` 的每个脚本都必须有 `Taskfile.yml` 任务；
  2. `docs/DESIGN_REVIEW.md` §7 表里每一行的「本地入口」「CI job」必须真实存在（Taskfile 任务名 / ci.yml job 名），且标「阻塞」的行必须在 `ci-ok.needs` 里；
  3. `task ci` 的设计门禁集合 ⊆ `task test:all` 的集合（本地一键不能比 CI 少）；
  4. **过期结论探测**：对 §7 里形如「当前 … 为红 / 缺 …」的断言，若对应脚本实跑退出码为 0，则报错（本轮已实测：`check-shader-origin` 绿而 §7 说红）。
- **退出码**：`0` 一致／`1` 不一致／`2` 解析失败。
- **落点**：`scripts/check-gate-docs.mjs`（新）、`Taskfile.yml` `check:gate-docs`、`design-gates` 追加一步（该脚本需能 `import` 或 `child_process` 调用其它脚本，属零依赖 Node，不碰 `web/node_modules`）。

### C. 审美评审的客观化（补 R12 §E 的两处）

1. **证据类型三分法**（借 impeccable 的 Source / Browser / Design review 分类）：每条 finding 必须标 `source`（静态可判：令牌、裸色值、动效属性、aria 声明）／`browser`（需渲染：溢出、遮挡、行长、命中区、对比度合成色）／`design review`（需判断：层级、疏密、语气）。**只有前两类能进门禁**，第三类只能进评审台账，且无证据一律 `未验`（`docs/DESIGN_REVIEW.md` 判定词）。
2. **原生面首次有了可评审的图像**：把 W6 的 22 张 PNG 作为 R-01 / R-02（密度与静止可见项）的默认取证物——这比「读 `shelf.rs` 分支条件推断」强得多，也正好覆盖 `docs/lanes/GATES.md` §5 记录的「原生窗口截图未产出」。
3. **审美 rubric 不新增维度**：`docs/DESIGN_REVIEW.md` 的 R-01…R-08 + §2 反 AI-slop 清单已足够；本轮只补「证据类型」列与「impeccable 目录对齐表」，避免评审标准膨胀。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪个文件 / 页面 | 成本 | 风险 | 是否需要修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | 原生窗口截图基线与窗口化复核（NG-1 + W6） | 把 smoke 已经在产的 22 张原生 PNG 变成有基线、有阈值、有复核纪律的门禁 | `crates/desktop/examples/native_visual_diff.rs`、`docs/review/native-baselines/`、ci.yml 新 job `native-visual` | 中 | runner 镜像与系统字体漂移；`render_to_image` 不在 gpui-kit 文档里，升级 gpui-kit 需回归 | 否（DESIGN §3.4.12 只要求真机证据；本门禁正是提供真机证据） | 高（`smoke.rs` 已在用 `render_to_image`） |
| 2 | 门禁接线收口（NG-5 + W1–W4） | 把已经绿的 `check-shader-origin` 接进 CI、补齐 `test:all`、修掉 §7 的过期结论，并让「文档 / Taskfile / CI」三者不再漂移 | `.github/workflows/ci.yml`、`Taskfile.yml`、`docs/DESIGN_REVIEW.md` §7、`scripts/check-gate-docs.mjs` | 小 | 低；`check-gate-docs` 的解析规则要写得保守，避免误报阻塞 | 否 | 高（本轮逐文件核对） |
| 3 | 令牌接线 + 反 slop 审计（NG-3） | 终结「生成物绿、产品没消费」的状态，并把 69 条 tell 变成我们自己的零依赖规则与带理由的豁免表 | `scripts/check-css-audit.mjs`、`design/slop-exemptions.json`、`Taskfile.yml`、`design-gates` | 中 | 现状手写色值较多，首跑必然红 → 必须先出基线与豁免再设 blocker；`cream-palette` 等冲突规则要预置豁免 | 否（`AGENTS.md` §1 / §2 已有条文；DESIGN §2.3 的圆角 6–8px 与两套字体可直接作为 `design-system-*` 规则的判据） | 高（`tokens-build.mjs` 头注释 + DESIGN_REVIEW §6） |
| 4 | 静止态 0 FPS 双计数器 + LoAF（NG-2） | 把 R-06 从人工走查变成断言：原生两个计数器 10 秒零增量，Web 侧 rAF 零增量且无 LoAF | `crates/desktop/src/app/smoke.rs`（rest 步）、`web/tests/idle-frames.spec.ts` | 中 | `smoke_tick` 是否自带 `notify` 未核实；WebView2 的 LoAF 支持未核实（降级为只报不判） | 否（DESIGN §6.1 / §6.3 已有条文与电台例外口径） | 中（计数器存在已核实，语义待确认） |
| 5 | DESIGN.md 规格回归（NG-4） | 用 `designmd lint/diff` 把「规格被改坏」变成可判定事件，并用 SYNC_MAP 强制修订传播 | `scripts/tokens-build.mjs`（design-md 目标）、`design/SYNC_MAP.json`、ci.yml 新 job `design-spec` | 小到中 | 格式仍 `alpha`；需新增依赖（**必须单独立项**，不能装进共享 `web/node_modules`）；**加 front matter 会打红 core 单测**，只能走章节内嵌 yaml 块 | **需修订规格**：DESIGN.md 结构（新增由 tokens 生成的章节内嵌 ```yaml 块；首行版本号与 §3.4.10 / S-12 保持不变） | 高（README 原文 + DESIGN.md:1 自述的单测约束） |

---

## 与现有实现的差距

| # | 现状（文件 / 锚点） | 本轮建议 | 性质 |
|---|---|---|---|
| D1 | `crates/desktop/src/app/smoke.rs` 约 12–26 行：`smoke_capture()` 已用 `window.render_to_image()` 写 PNG；约 22 处调用覆盖 22 个界面状态 | NG-1 + W6：入库基线 + 窗口化差异 + 进评审证据包 | **能力已有、门禁缺失**（R09 的「待探针」结案） |
| D2 | `.github/workflows/ci.yml` job `smoke-windows`：`if: always()` 上传 `target/smoke-check/artifacts/` | 追加 `native-visual` job 消费这些 PNG | 产物无人消费 |
| D3 | `scripts/tokens-build.mjs` 头注释：CSS「not imported yet」、Rust「generated only, not wired into a module」 | NG-3 第 1 条接线断言 | **门禁绿但产品未接线** |
| D4 | `docs/DESIGN_REVIEW.md` §6 末段：web 侧手写色值「迁移完成前不在本门禁范围内」 | NG-3 裸色值 + `design-system-*` 规则 + 豁免表 | 覆盖缺口（已知且被登记） |
| D5 | `docs/DESIGN_REVIEW.md` §7：「着色器来源 … 当前仓库有 4 个文件缺声明，所以先不进 CI」 | W1 + W4（实测已绿） | **文档过期**（与 `docs/lanes/GATES.md` §1 门禁 9 矛盾） |
| D6 | `ci.yml` `changes.design` 过滤器：只含 `design/**` + 三个脚本 | 追加 `scripts/check-shader-origin.mjs`、`web/src/radio/shaders/**`、`scripts/check-css-audit.mjs`、`scripts/check-gate-docs.mjs` | 路径漏配（改着色器不会触发 `design-gates`） |
| D7 | `Taskfile.yml` `test:all`：止于 `check:tokens` | W2 追加 4 项 | 本地一键比 CI 少 |
| D8 | `Taskfile.yml`：无 `verify-skills` 入口 | W3 | 缺入口（不进 CI） |
| D9 | `web/tests/a11y.spec.ts`：6 状态 + 章节 iframe + `target-size` 已覆盖 | 无（本轮结案）；仍缺命中区几何（W8）与媒体偏好（W9） | 第三轮 P0-2 已完成 |
| D10 | `web/tests/visual.spec.ts`：无 `page.mouse.move(-1,-1)`；冻结样式用 `addStyleTag`（不进内层 iframe）；8 张基线 / 1 视口 / 1 语言 / 默认态 | W5 + 扩到 16–20 张（R12 §D1 矩阵） | 确定性 + 覆盖缺口 |
| D11 | `web/playwright.config.ts`：`visual` 项目 1024×720 + `deviceScaleFactor: 1` + SwiftShader；`snapshotPathTemplate` 带 `{platform}` | 保持；新增 `idle`（NG-2）项目时沿用同一确定性口径 | 基础良好 |
| D12 | `crates/desktop/Cargo.toml`：`gpui-kit = "=0.9.0"`、`gpui-webview = "=0.9.0"`（crates.io 最新 1.1.0）、`image 0.25 + png` | 升级前必须重跑 smoke 并复核 22 张 PNG（`render_to_image` 非 gpui-kit 文档化 API） | 升级风险（未排期） |
| D13 | `DESIGN.md:1` 首行版本号被 core 单测钉住；全文为中文散文 + Markdown 表格，无机器可读令牌 | NG-4：章节内嵌 ```yaml 块（由 tokens 生成），**禁止 front matter** | 规格结构限制（需修订规格） |
| D14 | `web/package.json`：`@playwright/test 1.65.1`、`@axe-core/playwright ^4.14.1`（registry latest 分别为 1.66.1 / 4.14.1） | W7 抖动测量后再评估升级 | 版本滞后 1 个小版本 |
| D15 | 无 `scripts/check-css-audit.mjs`、无 `scripts/check-gate-docs.mjs`、无 `web/tests/hit-targets.spec.ts`（本轮以 `read` 探测均为 ENOENT） | NG-3 / NG-5 / W8 | 缺件 |
| D16 | `docs/lanes/GATES.md` §5：原生窗口截图「未产出」；§3.8：电台页在软件 GL 下加载内嵌字体卡 20–25s（未在真机验证） | W6 用自动 PNG 替代人工截图；NG-1 的基线标定要避开字体加载未稳的帧（smoke 的 capture 都在 `smoke_render_count` 增长后触发，需确认字体已就绪） | 证据缺口 + 已知性能风险 |

---

## 矛盾与缺口

**矛盾 / 表述差异**

1. **「米色 = AI 痕迹」vs 品牌识别**：impeccable 目录把 `Cream / beige palette` 列为 source 级 tell；`AGENTS.md` §1.6 明确「已装的 `frontend-design` 与 `gemini-frontend-design` 会把暖纸面判成 AI 痕迹，那是既定品牌识别」。结论：借目录时必须预置带理由的豁免，并把「冲突规则清单」写进 `design/slop-exemptions.json`，否则审计会把品牌识别当缺陷。
2. **退出码语义相反**：impeccable 是 `0` 无发现 / `2` 有发现 / `1` 不可扫；本仓库脚本统一 `0` 通过 / `1` 违规或漂移 / `2` 读取或解析失败（`docs/DESIGN_REVIEW.md` §7 治理规则 4）。**不得**把第三方退出码直接接进 `design-gates`，必须包一层映射。
3. **对比度口径**：impeccable detector 与 `@google/design.md` 的 `contrast-ratio` 都只到 WCAG AA 4.5:1；本项目是 7.0 / 4.5 / 3.0 三档且要求未四舍五入判定。结论：对比度只认 `scripts/check-contrast.mjs`，外部工具的对比度结果仅作线索。
4. **front matter vs 首行版本号**：`@google/design.md` 的规范把 front matter 放在文件顶部；`DESIGN.md` 首行是版本号且被单测钉住。结论：只能走「章节内嵌 ```yaml 块」。
5. **`windows-latest` 的可复现性 vs 像素门禁**：Playwright 官方已说明渲染随 OS / 浏览器构建 / 硬件 / 电源变化（R12 发现 9）；原生侧还叠加微软 runner 镜像更新。结论：NG-1 先非阻塞，转阻塞需「连续 4 周零抖动 + codeowner 审批」这一显式条件。
6. **共享 `web/node_modules` vs 新工具依赖**：NG-4 需要 `@google/design.md`（以及若真要跑 impeccable 则是平台二进制）。`docs/DESIGN_REVIEW.md` §5 禁止 `npm install` / `npm ci` 到共享目录。结论：CI 里用 `npx -p`（不污染共享目录）；本地 agent 使用需单独立项并指定缓存目录。
7. **gpui-kit 版本**：仓库钉 `=0.9.0`（含 `TestSupportExt`），crates.io 最新 1.1.0 同样无 `render_to_image` 文档条目。**不能**据此断定升级安全或危险——只能结论「升级后必须重跑 smoke 并复核 22 张 PNG」。

**缺口（未核实 / 需本地验证）**

- `smoke_tick` 是否每 tick 触发 `cx.notify()`（决定 NG-2 原生断言能否用 `smoke_render_count`）；`motion_frame_requests` 的精确语义与自增点。
- `window.render_to_image()` 的跨运行 / 跨机器确定性（同一 commit 连跑 5 次的抖动率）——NG-1 阈值标定的前提。
- WebView2 运行时是否支持 `long-animation-frame`（MDN 兼容表未取到）；不支持时 NG-2 的 Web 侧降级为「只报不判」。
- impeccable detector 是否扫描 plain `.ts`（README 只列 HTML / CSS / JSX / TSX / Vue / Svelte / Astro + 样式表，另有 `detector.extensions` 扩展）；它能否解析我们这份中文散文式 `DESIGN.md`（很可能需要 `.impeccable/design.json`）。
- impeccable 逐条规则的触发条件（`/slop/<rule>/` 页面 JS 渲染，抓取失败）——抄规则时只能按目录名与一句话描述实现，细节需本地试跑校准（本报告不主张跑它的二进制）。
- superdesign 隐私政策的正文（JS 渲染，抓取失败）；「代码上下文会被上传」目前只有第三方摘要级证据。
- Playwright 1.65.1 / 1.66.1 内置的 pixelmatch 版本（R12 遗留，仍未解）——决定升级是否会作废 8 张 WebView 基线与未来的原生基线。
- `@google/design.md` 的具体版本号与 `lint` 对我们当前 `DESIGN.md` 的实际 findings（本轮未运行；无网络安装条件）——NG-4 的基线数字待补。
- 电台页在软件 GL 下 20–25s 字体卡顿是否影响 NG-1 / NG-2 的计时（`docs/lanes/GATES.md` §3.8 记录为未在真机验证）。
- 本轮 `source_check` 未使用（provider 限流）；关键结论均回到 registry 元数据 / 官方文档 / 仓库 raw README / 本地代码核对，未取得独立二次引文复核。

---

## 来源清单

**保留（按用途）**

- [crates.io API: gpui-kit](https://crates.io/api/v1/crates/gpui-kit) — `max_version 1.1.0`、`num_versions 21`、`created_at 2026-09-03`、下载量（本轮唯一可靠的版本事实）
- [docs.rs gpui-kit latest](https://docs.rs/gpui-kit/latest/gpui_kit/) / [0.9.0](https://docs.rs/gpui-kit/0.9.0/gpui_kit/) — 两版都无 `render_to_image` / `screenshot` 文档条目；均有 `TestSupportExt`
- [TestSupportExt](https://docs.rs/gpui-kit/latest/gpui_kit/trait.TestSupportExt.html)、[HeadlessAtlas](https://docs.rs/gpui-kit/latest/gpui_kit/struct.HeadlessAtlas.html) — 测试观测与无 GPU 绘制能力的官方描述
- [google-labs-code/design.md README（raw）](https://raw.githubusercontent.com/google-labs-code/design.md/main/README.md) — `lint` / `diff` / `export` / `spec` 全部命令、11 条 lint 规则与严重度、章节顺序表、未知内容宽容表、Windows `designmd` 别名与 `ENOVERSIONS` 排查、`alpha` 状态
- [impeccable README.npm.md（raw）](https://raw.githubusercontent.com/pbakaus/impeccable/main/README.npm.md) — detector 覆盖面、63 条规则分类、命令与选项、退出码 0/2/1、引擎二进制查找顺序、Apache-2.0
- [impeccable.style/slop](https://impeccable.style/slop) — 69 条 tell 的 id 与捕获方式（source / browser / design review）、`cream-palette` 等与本项目冲突的条目
- [impeccable docs/detector](https://impeccable.style/docs/detector) — DESIGN.md 设计系统越界检查、`.impeccable/design.json`、ignores 带 `--reason`、`--scope` / `--viewport` / `--no-design-system`
- [impeccable docs 首页](https://impeccable.style/docs/) — 24 个命令、Pro / Team 的 PR critique 入口（第三方渲染结果）
- [21st.dev/magic](https://21st.dev/magic)、[21st pricing](https://21st.dev/pricing) — MCP `generate` 返回 URL 而非内联代码、code/sketch 模式、免费档额度、Design Bug Bot 与 AI credits 价格
- [subframe.com](https://www.subframe.com/) — HTML & React 画布、Motion / WebGL shader 库、Capture to canvas、MCP
- [pen.dev](https://pen.dev/) — 导入任意网站 / 应用为可编辑图层、内置浏览器、WebGL 管线、Vibe Shaders、MCP / CLI
- [superdesign-skill README（raw）](https://raw.githubusercontent.com/superdesigndev/superdesign-skill/main/README.md)、[superdesign LICENSE（raw）](https://raw.githubusercontent.com/superdesigndev/superdesign/main/LICENSE)、[npm: @superdesign/cli](https://www.npmjs.com/package/@superdesign/cli) — 需 `superdesign login` 与全局 CLI、平台画布、AGPLv3 + Enterprise 文件、原仓库停止维护
- [MDN: PerformanceLongAnimationFrameTiming](https://developer.mozilla.org/en-US/docs/Web/API/PerformanceLongAnimationFrameTiming)、[MDN: Long animation frame timing](https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/Long_animation_frame_timing) — LoAF 定义（>50ms）、全部时间戳属性、observer 用法、200 条缓冲上限、60fps ≈16ms
- [registry: @playwright/test](https://registry.npmjs.org/@playwright/test/latest)、[@axe-core/playwright](https://registry.npmjs.org/@axe-core/playwright/latest)、[axe-core](https://registry.npmjs.org/axe-core/latest)、[pixelmatch](https://registry.npmjs.org/pixelmatch/latest) — 版本、依赖与发布时间戳
- 本仓库只读核对：`crates/desktop/src/app/smoke.rs`、`crates/desktop/src/main.rs`、`crates/desktop/Cargo.toml`、`scripts/smoke-windows.ps1`、`scripts/tokens-build.mjs`、`.github/workflows/ci.yml`、`Taskfile.yml`、`web/playwright.config.ts`、`web/tests/a11y.spec.ts`、`web/tests/visual.spec.ts`、`web/package.json`、`web/src/radio/shaders/{common,healing,hearthEmber,moonlitCaustics}.ts`、`DESIGN.md`（前 40 行）、`docs/DESIGN_REVIEW.md`（§1–§7）、`docs/lanes/tooling.md`、`docs/lanes/GATES.md`、`AGENTS.md`

**降级 / 未采用**

- `impeccable.style/slop/<rule>/` 逐条规则页 — JS 渲染，仅返回 500–600 字符外壳，未采用
- `superdesign.dev/privacy-policy` — JS 渲染，正文未取得；仅保留「存在且最近更新为 2026-12-20」这一搜索摘要级事实
- `web.dev/articles/long-animation-frames` — HTTP 404（路径已变），改用 MDN
- `magicpatterns.com`、`tempo.new` — 抓取失败 / 无法抽取正文，**本报告不对二者下任何结论**
- `pencil.dev` — 301 到 `pen.dev`，按 `pen.dev` 记录
- 各类「AI 设计工具对比」博客 — 编辑型对比、含厂商自述，不作结论依据
- `source_check` — 本轮 provider 限流未使用
