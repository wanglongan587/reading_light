# R08 · 前端 / 交互 / UI 设计 Skills 与 MCP 工具全网盘点（2026-12 增量版）

> 调研时间：2026-12-18（全部网络证据均在当日抓取）· 面向 `微光阅读 / Glow Reading`（Rust GPUI + 轻量 WebView TS + epub.js，本地优先）
> 基线：`docs/research/07-skills-and-mcp.md`（2026-12-17）与 `docs/research/06-design-engineering-workflow.md`。本报告只写**增量**：新出现的工具、版本与许可变化、可直接落地的命令与参数、以及与 `DESIGN.md` v2.3 的冲突点。
> 证据类型标注：**[官方文档]** / **[一手源码]** / **[评测]** / **[社区反馈]** / **[推断]**。本机为 pi coding agent（Windows，Node 25，pi-mcp-adapter 已装，配置在 `%USERPROFILE%\.pi\agent\mcp-adapter.json`）。

---

## 摘要（可执行结论）

1. **本轮最大的变化不是新 MCP，而是「设计质量门禁」从提示词变成了可执行检查**。`pbakaus/impeccable`（Apache-2.0，官方 README 明列支持 **Pi**，含设计 hook）和 `plugin87/ux-ui-agent-skills` v3.1.1（MIT，52 个客观门禁、其中 34 个开真实浏览器，且提供 **6 工具 stdio MCP**）都能在**不需要任何账号/API Key** 的前提下，把「反 AI-slop、对比度、键盘、减少动态、无横向溢出、令牌一致性」变成可重复的门禁。这是 07 报告完全没有覆盖的一类工具。
2. **动效与视觉方向不再只能靠 prompt**：`Jakubantalik/transitions.dev`（6.9k★，18 个可复制 CSS 转场，片段自带 `:root` 变量 + `t-*` 命名空间 + `prefers-reduced-motion` 守卫）与 `oil-oil/oil-ui`（MIT，含 `oil-motion-effect` 的 `motion_check.mjs` 帧级检查）提供了「可复制的动效语汇 + 可检查的动效反模式」。但两者都必须**服从 `DESIGN.md` §6.3**（140–200ms、只动 transform/opacity/clip-path、静止态 0 FPS），不能直接采用其默认参数。
3. **已装的两个 MCP 都该升级**：`@playwright/mcp` 0.0.87 → **0.0.88**、`chrome-devtools-mcp` 1.16.0 → **1.17.0**；并且 **1.17.0 首次随包发布 8 个 Skills（含 `a11y-debugging`）**，可以手动拷进 `~/.agents/skills/`，这是本轮最划算的一次升级。Playwright MCP 现在默认**只允许 localhost/loopback 主机**并**默认禁止 `file://`**，需要显式参数——对本项目是好事，但要确认现有配置没被绕过。
4. **Storybook 官方 MCP 已在 2026-12 落地**（`@storybook/mcp` + `@storybook/addon-mcp` 11.0.7，MIT），但它是**「读组件清单」的库/HTTP 端点，不是通用 stdio 服务器**，且我们没有 Storybook；对本项目价值低，列入不推荐。**`axe-mcp-server`（Deque）需要 Docker + 付费订阅 + API Key**，明确不推荐。
5. **安全结论**：`skills` CLI（`skills@1.11.0`）与 `@playwright/mcp`、`chrome-devtools-mcp`、`exa-mcp-server`、`@modelcontextprotocol/server-*` 均带 **npm provenance（SLSA v1）+ GitHub OIDC trusted publisher**，可作为「可信来源」白名单判据；`skills` CLI 默认**发送匿名遥测并对公开 GitHub 仓库发起 security-audit 请求**，必须设 `DISABLE_TELEMETRY=1`；`npx -y` 拉包与 `postinstall` 仍是主要风险面，Impeccable 还会**下载一个引擎二进制到 `~/.impeccable/bin/`**，v0 MCP 的 `import-claude-design-from-url` 会把 HTML 上传到**公开 Vercel Blob**——这两条对本地优先产品必须显式禁止。

---

## 关键发现

### A. Skills（Agent Skills / SKILL.md）

**A1. `anthropics/skills` 当前是 21 个技能目录，`artifacts-builder` 的正确名字是 `web-artifacts-builder`；仓库级 license 为空，许可按技能目录内的 `LICENSE.txt` 单独给出。**
- 来源：[GitHub API: anthropics/skills /contents/skills](https://api.github.com/repos/anthropics/skills/contents/skills)、[仓库元数据](https://api.github.com/repos/anthropics/skills)（`license: null`，`pushed_at: 2026-12-17T21:38:31Z`，209,141★）
- 证据类型：[一手源码] · 置信度：高
- 21 个目录：`academy-guide, algorithmic-art, brand-guidelines, canvas-design, claude-api, discernment-nudge, doc-coauthoring, docx, frontend-design, internal-comms, mcp-builder, pdf, pptx, skill-creator, slack-gif-creator, theme-factory, web-artifacts-builder, webapp-testing, xlsx`（另含若干 zip 打包副本未计入）。
- **与 UI 相关且 07 报告未覆盖的增量**：`theme-factory`（10 套预设主题 + `theme-showcase.pdf`，可「现场生成新主题」）、`brand-guidelines`、`canvas-design`（海报/PDF）、`discernment-nudge`。
- `frontend-design/LICENSE.txt` 我逐字抓取确认为 **Apache License 2.0 全文**（[raw](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/LICENSE.txt)）。置信度：高。

**A2. `frontend-design` 的 SKILL.md 直接点名了「暖奶油底 + 陶土色强调」是 AI 生成的典型痕迹——这正好命中本项目的纸面美学，必须在 brief 里显式钉死。**
- 来源：[skills/frontend-design/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)
- 证据类型：[一手源码] · 置信度：高
- 原文列出的 5 类「AI 默认长相」第 1 条即为：*"a warm cream background (near #F4F1EA) with a high-contrast serif display and a terracotta or warm-clay accent (often near #D97757 — Anthropic's own Claude-interaction accent, so on a user's brief it reads as a tell)"*；第 4 条是「SaaS 卡片套件：统一圆角、同一柔和灰阴影、渐变装饰」；第 5 条是「模板化外壳：全大写眉题、`A · B · C` 中点串、`WORD — fragment` 间隔破折号、`#0B0B0B` 假黑、小字等宽、链接后缀 `→`」。
- 同一文件还给出可执行纪律：正文行长 **< 80 字符**（衬线可略长、衬线行高略大于无衬线）、**避免只给标题里一个词加粗/斜体/变色**、**避免全大写标签**、**避免在内容上方加无必要的排版标签**、结构装置（编号 01/02/03、眉题、分隔线）必须承载信息而非装饰、**「把大胆只花在一处」**、自我评审时**截图看图**（原文 "a picture is worth 1000 tokens"）、以及「Chanel 出门前摘掉一件配饰」式的减法。
- **[推断]** `DESIGN.md` 的 `paper`/`spine` 暖白 + 低饱和强调色 + 衬线正文，与该技能列出的第 1 类 AI 痕迹高度重叠。若不显式声明「这是有意的产品识别，不是默认」，任何调用 `/skill:frontend-design` 的会话都会被它推向「换掉暖纸面」的方向。**必须在项目 `AGENTS.md` 里写明：`DESIGN.md` 的九套空间是既定品牌识别，frontend-design 的输出只允许在不改变 paper/ink 关系与字体角色的前提下采纳。**

**A3. `webapp-testing` 是 Python Playwright 脚本工具箱（带 `scripts/with_server.py` 服务器生命周期管理），`web-artifacts-builder` 是 React 18 + Vite + Parcel + Tailwind + shadcn 的单文件 HTML 打包器——两者对本项目都只有「参考」价值。**
- 来源：[webapp-testing/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/webapp-testing/SKILL.md)、[web-artifacts-builder/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/web-artifacts-builder/SKILL.md)
- 证据类型：[一手源码] · 置信度：高
- `webapp-testing`：决策树（静态 HTML 直读选择器 / 动态应用先 `networkidle` 再侦察）、`with_server.py --server "npm run dev" --port 5173 -- python your_automation.py`、强制 `headless=True`、把脚本当黑盒调用以免污染上下文。**本项目已有 `web/tests/reader.spec.ts`（Playwright 1.65.1，38 项通过），再装 Python Playwright 是重复投入。**
- `web-artifacts-builder`：`init-artifact.sh` / `bundle-artifact.sh`，40+ shadcn 组件预装，Node 18+。其「Design & Style Guidelines」只有一句：**避免过度居中、紫色渐变、统一圆角和 Inter 字体**。对非 React 的 WebView 无直接产出。

**A4. `vercel-labs/agent-skills`（36,060★，2025-12-08 创建，2026-12-11 推送）有 9 个技能；其中 `web-design-guidelines` 把规则**打包在本地**并显式禁止联网，而 `writing-guidelines` **每次评审都从网络拉取规则**——两者是同一仓库里的相反供应链策略。**
- 来源：[仓库元数据](https://api.github.com/repos/vercel-labs/agent-skills)、[skills 目录](https://api.github.com/repos/vercel-labs/agent-skills/contents/skills)、[web-design-guidelines/SKILL.md](https://raw.githubusercontent.com/vercel-labs/agent-skills/main/skills/web-design-guidelines/SKILL.md)、[writing-guidelines/SKILL.md](https://raw.githubusercontent.com/vercel-labs/agent-skills/main/skills/writing-guidelines/SKILL.md)
- 证据类型：[一手源码] · 置信度：高（仓库级 `license: null`，**各技能许可待核实**）
- 9 个技能：`composition-patterns, deploy-to-vercel, react-best-practices, react-native-skills, react-view-transitions, vercel-cli-with-tokens, vercel-optimize, web-design-guidelines, writing-guidelines`。
- `web-design-guidelines` v1.1.0：读取本地 `references/command.md`，该快照钉在 `vercel-labs/web-interface-guidelines` 的 commit `434b7f91364665f2f733b310ec54809bf8f37937`，并记录 SHA-256 `d246b026f4f29b5823a9cc857f9edf3d2507002e055e32040cadeaf3b38e0234`；SKILL.md 原文明确 **"Do not fetch rules from the network."** 输出格式是 `file:line` 精简清单。
- `writing-guidelines` v1.0.0：SKILL.md 指示 **"Fetch fresh guidelines before each review"**，从 `raw.githubusercontent.com/vercel-labs/writing-guidelines/main/command.md` 拉取。**[推断]** 这意味着评审内容由远端随时决定，属于可变指令注入面；对本地优先/离线项目应避免或先本地固定。
- 对本项目：`web-design-guidelines` **可用且值得装**（纯本地、规则可审计、输出 `file:line` 便于贴进 PR）；`react-*`、`composition-patterns`、`react-view-transitions` 对非 React 的 WebView 无价值。

**A5. `skills` CLI（`skills@1.11.0`，MIT）已把 Pi 列为一级支持目标，并新增 lockfile v2 内容哈希、`sync`、`find`、`use`、`check/update` 与**默认开启的遥测 + 安全审计请求**。
- 来源：[vercel-labs/skills README](https://raw.githubusercontent.com/vercel-labs/skills/main/README.md)、[docs/agents.md](https://raw.githubusercontent.com/vercel-labs/skills/main/docs/agents.md)、[docs/troubleshooting.md](https://raw.githubusercontent.com/vercel-labs/skills/main/docs/troubleshooting.md)、[npm registry: skills/latest](https://registry.npmjs.org/skills/latest)
- 证据类型：[官方文档] + [一手源码] · 置信度：高
- 版本与要求：`skills@1.11.0`，`engines.node >= 22.20.0`（本机 Node 25 ✅），`license: MIT`，npm 元数据含 `attestations.provenance`（SLSA v1）与 `_npmUser.trustedPublisher`（GitHub OIDC）。
- Pi 映射：`--agent pi`，项目路径 `.agents/skills/`，全局路径 `~/.agents/skills/`（与 07 报告一致）；兼容矩阵中 **Pi：Basic skills ✅ / `allowed-tools` ✅ / `context: fork` ❌ / Hooks ❌**。
- 命令面：`add / find / install / sync / list / use / check / update / remove / init / config`；`skills-lock.json` v2 为每个技能存 `computedHash`（SHA-256，规则公开可复现），`skills install --frozen-lockfile` 按 commit 而非最新 ref 拉取。
- **遥测与安全审计**：README 与 troubleshooting 均写明 `skills` 发送匿名遥测；`DISABLE_TELEMETRY=1` 或 `DO_NOT_TRACK=1` **同时关闭遥测与 security-audit 请求**；安全审计只对「GitHub 确认公开」的仓库运行，其他远程源类型可能包含源与技能标识符。子模块默认只在同主机初始化，跨主机子模块会被跳过并给 `SKILLS_SUBMODULE_OTHER_HOST` 警告（防止 `.gitmodules` 把 SSH key / Git 凭据送到别的主机）。
- **[推断]** 对本项目的直接含义：安装任何技能前先 `set DISABLE_TELEMETRY=1`（PowerShell: `$env:DISABLE_TELEMETRY="1"`），并优先用 `--copy`/git clone 到本地审阅后再放进 `~/.agents/skills/`。

**A6. Pi 的技能加载规则（name ≤64 字符、description ≤1024 字符、`allowed-tools` 被解析但忽略、名字冲突保留先发现者并告警、缺 description 的技能不加载）会直接决定哪些第三方技能「装得上但用不了」。**
- 来源：[Pi skills 文档](https://raw.githubusercontent.com/earendil-works/pi/main/packages/coding-agent/docs/skills.md)
- 证据类型：[官方文档] · 置信度：高
- 项目 `.agents/skills/` 从工作目录向上发现，**遇到仓库根即停**；`~/.agents/skills/` 为全局。`/skill:name` 强制加载，`/reload` 重载；`disable-model-invocation: true` 让技能只能被显式命令触发。
- **[推断]** 任何依赖 `allowed-tools` 做权限收敛、或依赖 hooks / `context: fork` 的技能（如 XIAS 的 `/observe`、Impeccable 的 design hook 的部分能力）在 Pi 上会退化，需要按「技能能跑、hook 不跑」来规划。

**A7. 2026 年新出现、且值得立刻装的三个设计技能：Impeccable、XIAS（ux-ui-agent-skills）、transitions.dev。**

- **A7.1 `pbakaus/impeccable`（Apache-2.0，官方 README 明列支持 Pi）**
  - 来源：[README](https://raw.githubusercontent.com/pbakaus/impeccable/main/README.md)
  - 证据类型：[一手源码] · 置信度：高
  - 安装：`npx impeccable install`（**无需账号**；检测工具并询问项目/全局作用域，在支持的工具上提供 design hook）。Pi 的手动拷贝路径：仓库根的 `.pi/` → 拷 `skills/impeccable`；全局 `~/.agents/skills/`（Pi 行在手动表格中标注为 `.pi/`，全局目录按 Agent Skills 规范为 `~/.agents/skills/`）。
  - **24 个命令**，分四类：Steer（`bolder / quieter / distill / colorize / typeset / layout / animate / delight / overdrive`）、Review（`critique` 打分 UX 评审、`audit` 技术质量报告 P0–P3）、Finish（`polish / harden / clarify / adapt / optimize / onboard`）、Iterate live（`live / generate`）、Plan（`shape / init / document / extract`）；`craft` 已废弃。
  - **63 条确定性 slop 规则，无需 LLM、无需 API Key**。CLI 三种跑法：agent 内 design hook、终端/CI、浏览器扩展。终端形态：
    ```bash
    npx impeccable detect src/                 # 扫目录
    npx impeccable detect http://127.0.0.1:4178/index.html   # 扫渲染页（用本机 Chrome/Edge）
    npx impeccable detect --json .             # 机器可读
    npx impeccable detect --sarif src/ > impeccable.sarif    # 代码扫描
    npx impeccable detect --list-rules         # 全部规则 id 与说明
    npx impeccable detect --report-unused-ignores src/       # 失效豁免
    ```
    **退出码语义（关键）**：`2` = 有发现，`1` = 目标无法扫描。CI 里必须写 `|| test $? -eq 2`，否则「扫不了」会被当成「干净」。
  - 豁免机制：`npx impeccable ignores add-value overused-font Inter --reason "Brand font"`；单文件注释 `<!-- impeccable-disable overused-font: exported brand doc -->`；失效豁免由 `--report-unused-ignores` 报出。
  - **能力边界（决定它只能覆盖 WebView）**：detector、live mode、edit hook **都是 web-only**（工作于浏览器里的 HTML/CSS）；源码文件（JSX/TSX）只跑模式规则，需要渲染的规则（低对比度、小字号）只在扫 URL 时跑；`audit`/`adapt` 有 native 版本（读 SwiftUI / Compose / React Native / Flutter 源码），**没有 Rust/GPUI**。
  - **网络与遥测**：新设计开始时会从 impeccable.style 目录拉取一组视觉方向；遥测开启时匿名记录「展示了哪些方向、你选了哪个」；`npx impeccable telemetry off`、`DO_NOT_TRACK=1` 或 `.impeccable/config.json` 的 `"telemetry": false` 可关；`IMPECCABLE_NO_UPDATE_CHECK=1` 关每日更新检查，`IMPECCABLE_OFFLINE=1` 跳过全部网络请求。项目名、文件、代码、`PRODUCT.md` 永不外发。
  - **供应链注意**：技能运行一个**自带引擎二进制**，随包发布或**首次下载到 `~/.impeccable/bin/`**；README 明确警告 **hooks 在模型审批之外运行**（Claude Code 下即使拒绝模型命令，已安装的 command hook 仍会跑，第一次编辑就可能下载引擎）。
  - 项目文件：写 `PRODUCT.md`、`DESIGN.md`（`/impeccable document`）、`.impeccable/`（含应入库的 `config.json / live/config.json / design.json / design-full.md / surfaces/*.md / critique/ignore.md / audit/ignore.md`，其余为截图与缓存，需按其给出的 `.gitignore` 段落忽略）。
  - 来源声明：License Apache 2.0，**起步于 Anthropic 的 `frontend-design` 技能**。

- **A7.2 `plugin87/ux-ui-agent-skills`（XIAS）v3.1.1，MIT，26 个可运行技能 + 52 个客观门禁 + 6 工具 stdio MCP**
  - 来源：[README](https://raw.githubusercontent.com/plugin87/ux-ui-agent-skills/main/README.md)、[仓库元数据](https://api.github.com/search/repositories?q=agent+skills+design+ui&sort=stars&order=desc&per_page=20)
  - 证据类型：[一手源码] · 置信度：高（门禁效果为作者自测，**未见独立第三方评测**）
  - **MCP 形态（对本机最有价值的一条）**：
    ```bash
    claude mcp add ux-ui-gates -- npx -y --package=ux-ui-agent-skills@3.1.1 ux-ui-mcp
    ```
    6 个工具：`list_gates`、`run_gate`、`review_ui`、`get_doctrine`、`get_design_system`、`get_tokens`。协议直接实现（`"dependencies": {}`），**返回门禁原始输出与退出码**：`0` 看了且没发现问题，`1` 发现了问题，**`2` 无法查看（绝不算通过）**。
  - 门禁覆盖（README 自述，52 项中 34 项开真实浏览器）：真实渲染 WCAG 对比度（亮/暗双主题、每个元素 default/hover/focus 全状态）、axe-core 角色与名称、焦点陷阱、RTL、280–951px 响应式与折叠屏、目标尺寸、键盘可操作性、减少动态（含「只靠动画才显现的内容」）、静默文本裁切、令牌按意图（`token-by-intent`，如「删除」按钮必须是危险色）、零 emoji、零硬编码值、slop 特征、品味审计。
  - 运行环境：Node 20+、**Python 3**、Chrome（34 项必需；`npm install && npx playwright install chrome`，套件钉 Playwright 1.63.0）。**没有浏览器时这些门禁报 `REQUIRED, FAILING`（全量报告）或 `SKIPPED` 且单跑退出码 0**——README 明确警告不要把「静默」读成「绿」。
  - 其他安装路径：Claude Code 插件、`brew install plugin87/tap/ux-ui-agent-skills`、`npx ux-ui-agent-skills@3.1.1 init`（`--dry-run` 打印将写入的文件清单）、`npx ux-ui-agent-skills@3.1.1 demo`（只复制示例并打开，不安装）。
  - **重要陷阱**：`npx skills@1.7.6 add plugin87/ux-ui-agent-skills` **只拷 26 个技能文件夹**，没有门禁/令牌/参考库；此时多数技能进入「guidance-only mode」（明说没有测量数字、不报对比度、不说「通过 WCAG」），`gate / ship / observe / scaffold-project / critique` 五个技能直接停止。要拿结论必须装完整套件。
  - 2,144 个设计系统规格共 27.6MB，`init` 只装索引 + sha256，按需 `node scripts/library.mjs get <name>` 拉取，**哈希不符则拒绝写入**。
  - 诚实边界（作者自述）：Vue 与 Swift 只做文件级检查，**52/52 不代表它们**；React 源码会被 esbuild 编译 + SSR 后过同一批浏览器门禁；「通过门禁 ≠ 有品味」，`/critique` 是独立（forked）子代理，评审时看不到制作过程；`tests/fixtures/critic/` 里 4 个页面**故意通过全部 52 个门禁**但带 14 个植入缺陷。
  - **[推断]** 对本项目：门禁只覆盖「渲染后的 HTML」，所以它能守 `web/dist` 的阅读面 CSS，但**完全不能覆盖 Rust GPUI 原生面**（书房/手账/抽屉/纸签）；`/observe` 与 Stop hook 在 Pi 上不可用（Hooks ❌）。

- **A7.3 `Jakubantalik/transitions.dev`（6,939★，2026-04-21 创建，2026-12-17 推送；许可为自定义条款）**
  - 来源：[README](https://raw.githubusercontent.com/Jakubantalik/transitions.dev/main/README.md)、[仓库元数据](https://api.github.com/search/repositories?q=agent+skills+design+ui&sort=stars&order=desc&per_page=20)（`license: NOASSERTION`）
  - 证据类型：[一手源码] · 置信度：高（**许可条款需法务确认**）
  - 18 个转场（README 表格列出 12 个名称，另有 `01-card-resize.md … 18-texts-reveal.md` 共 18 个参考文件）。每个片段是**自包含 CSS**：`:root` 上的语义自定义属性、`t-*` 命名空间的规则、以及**内建 `@media (prefers-reduced-motion: reduce)` 守卫**。
  - 安装（两条路）：
    ```bash
    npx transitions-dev add card-resize      # 免费，无需账号
    npx transitions-dev add --free           # 一次装全部免费转场
    npx transitions-dev list
    npx skills add Jakubantalik/transitions.dev   # 同时装 transitions-dev 与 transitions-ui-generation 两个技能
    ```
    Pro 转场需 `npx transitions-dev login`（无密码浏览器设备流，终端里不出现 API key），Pro 配方从**已认证 API** 拉取。
  - `transitions-ui-generation` 技能：把 UI 呈现为「代理正在生成」的效果（点阵线框 → 真实 UI 显影），含 `skeleton / skeleton-texts / text / small-text / image / auto / transform / scan / analyze / generation` 模式。**[推断]** 这与 `DESIGN.md` §6.3「静止态严格 0 FPS」「禁止呼吸式骨架」直接冲突，除非只用于演示/截图，绝不能进产品阅读面。
  - **Refine 工具**：`npx transitions-refine live` 往运行中的应用注入时间线 + Refine 面板并起本地 relay（无需 `npm install`、不改你的源码），`--llm` 会安装/接线 Cursor CLI 让 relay 用 LLM 回答，`stop` 移除注入的 `<script>`。**[推断]** 注入脚本 + 本地 relay 是明确的供应链/隐私面，只应在一次性分支上用。
  - 许可原文要点：可无限用于个人与商业项目、可修改、可随产品分发；**唯一限制是不得把该库本身再分发为竞争性的转场库/套件**；工具链（CLI、agent、Refine）为 MIT。

**A8. `oil-oil/oil-ui`（MIT，4,700★，2026-09-30 创建，2026-12-16 推送）：开源版覆盖「0→1 设计 / 三方向并排对比 / 截图复刻 / 只读真实浏览器视觉评审」，另有两个开源伴侣技能 `oil-motion-effect`（含 `motion_check.mjs`）与 `oil-ux`。**
- 来源：[README](https://raw.githubusercontent.com/oil-oil/oil-ui/main/README.md)
- 证据类型：[一手源码] · 置信度：高（其「4 个 UI 设计技能对比」为作者自测，事实核对日期自述为 2026-12-13，**属自评而非独立评测**）
- 安装：`npx skills add oil-oil/oil-ui --skill oil-ui`；伴侣技能必须加 `--full-depth`（因为它们在 `skills/` 下与根技能并列）：
  ```bash
  npx skills add oil-oil/oil-ui --full-depth --skill oil-motion-effect
  npx skills add oil-oil/oil-ui --full-depth --skill oil-ux
  ```
- **对「设计方向不撞脸」有硬规则**：三方向对比页由 `scripts/build_explorer.py` 生成，任意两个方向在 layout / typography / palette / visual anchor 四项中**最多只能共享一项**，以防「换个颜色的克隆」。
- `oil-motion-effect`：`motion_check.mjs` 会**标记样板化的 CSS/JS 转场**并**抓取逐帧联络表（contact sheet）**——这是本轮唯一直接对应「动效检查」的开源工具。
- 运行环境：核心是宿主无关的 Markdown；对比页生成需 **Python 3.10+**；截图/媒体辅助需 **Node 22+ 与本机 Chrome/Chromium/Edge**；无视觉或无浏览器时它会**跳过截图相关检查而不是编造结果**。
- 网络行为：最多每 10 分钟检查一次 `ui.oiloil.org` 的公开版本列表，**不上传项目内容**；`OIL_NO_UPDATE_CHECK=1` 关闭；缓存目录 Windows 为 `%LOCALAPPDATA%\oil\`。
- 开源 vs Pro：现有项目改造、`DESIGN.md` 治理、多轮打磨、对话框/浮层/工作台布局、19 个卡片原型等在 **Pro（一次性 $19.99，含 100 次图像生成额度）**；开源版只「识别改动类型」与「标记冲突」。
- **[推断]** 对本项目最实用的只有两点：`oil-motion-effect` 的 `motion_check.mjs`（跑在 `web/src` 上查样板转场）与三方向对比页（做原生 GPUI 界面方向探索时，把 GPUI 截图当候选图放进去比）。0→1 生成与截图复刻会产出 HTML/CSS，对 GPUI 只能人工翻译。

**A9. 2026 年其他值得记录但**不推荐安装**的设计技能仓库（用于判断生态噪声）**：`Owl-Listener/designer-skills`（3,741★，MIT）、`mankidev/antialgorithm`（反「第一个最平均选项」）、`TudeOrangBiasa/design-skill`（9★）、`DevvGwardo/impeccable`（Impeccable 的第三方打包，23★）、`BlueFenixProductions/impeccable-rails`（3★）、`sharadchaturveda-coder/agency-agents-codex`（5★）、`imMamdouhaboammar/unslop-preflight`（4★，**已 archived**）。**
- 来源：[GitHub 搜索 API（agent skills design ui，按 star 排序）](https://api.github.com/search/repositories?q=agent+skills+design+ui&sort=stars&order=desc&per_page=20)、[impeccable 关键词搜索](https://api.github.com/search/repositories?q=impeccable+skill+design+agent&sort=stars&order=desc&per_page=8)
- 证据类型：[一手源码] · 置信度：中（star 数与时间取自 API 快照）
- **[推断]** 这类仓库多为二次打包或个人实验，缺少许可清晰度与维护承诺；`unslop-preflight` 已归档，说明该赛道淘汰率极高。**只从「官方组织 / 明确 Apache-2.0 或 MIT / 有版本钉住」三类来源安装。**

**A10. `shadcn/ui` 现在有官方 Skill（`pnpm dlx skills add shadcn/ui`），靠 `components.json` 激活并会执行 `shadcn info --json` 注入项目上下文——对本项目是「装了也不会触发」的类型。**
- 来源：[ui.shadcn.com/docs/skills](https://ui.shadcn.com/docs/skills)、[ui.shadcn.com/docs/mcp](https://ui.shadcn.com/docs/mcp)
- 证据类型：[官方文档] · 置信度：高
- 激活条件是「项目里存在 `components.json`」；本项目 WebView 是原生 TS + DOM，无 `components.json`，技能不会加载。
- shadcn MCP（`npx shadcn@latest mcp`）现在支持**任意 shadcn 兼容 registry**（含私有 registry，`components.json` 里配 `registries`，私有源用 `.env.local` 的 token）；官方 registry 免认证。仍需 React/Tailwind 才有意义。

### B. MCP 服务器

**B1. `@playwright/mcp` 最新为 0.0.88（本机 0.0.87）；Apache-2.0；带 npm provenance + GitHub OIDC；**无 install 脚本字段**；默认只允许 localhost/loopback 主机且**默认禁止 `file://`**。**
- 来源：[npm registry @playwright/mcp/latest](https://registry.npmjs.org/@playwright%2Fmcp/latest)、[README](https://raw.githubusercontent.com/microsoft/playwright-mcp/main/README.md)
- 证据类型：[官方文档] + [一手源码] · 置信度：高
- 版本细节：`0.0.88`，`engines.node >= 20`，依赖 `playwright@1.67.0-alpha-2026-12-17` / `playwright-core` 同版本，`license: Apache-2.0`，`mcpName: io.github.microsoft/playwright-mcp`，`attestations.provenance` 存在，发布者为 GitHub OIDC trusted publisher；`scripts` 中**只有 lint/roll/test/build/npm-publish，没有 preinstall/postinstall**。
- 与本项目直接相关的**新参数**：
  | 参数 | 语义 | 对本项目的建议 |
  |---|---|---|
  | `--allowed-hosts <hosts...>` | 允许服务的主机；**默认 localhost、loopback 与 `--host` 传入的主机**，其他必须显式列出，`*` 关闭检查 | 保持默认（不加 `*`） |
  | `--allow-unrestricted-file-access` | 允许访问工作区根之外的文件，**并允许 `file://` URL**（默认禁止） | **不要加**；`web/dist` 用 `http://127.0.0.1:4178` |
  | `--snapshot-boxes` | 快照里带 `[box=x,y,w,h]`（视口相对 CSS px） | **建议开启**：几何/裁切/重叠断言可直接读 |
  | `--redact-url-params <names>` | 把 URL query/fragment 中指定参数值替换为 `<redacted>` | 建议加 `access_token,code,token` |
  | `--no-webmcp` | 不采集/暴露页面通过 WebMCP API 注册的工具 | 建议开启（页面注册的工具是**不可信输入**） |
  | `--idle-timeout <ms>` | 无完成调用后关闭浏览器；headless 默认 1 小时 | 可设 `600000` 降内存 |
  | `--output-dir` / `--output-max-size` | 自动命名输出目录 / 淘汰阈值 | 已用 `target/mcp-playwright`，建议加 `--output-max-size` |
  | `--caps vision,pdf,devtools` | 额外能力 | 不建议开 `vision`（与 AX 快照路线冲突且更耗 token） |
  | `--secrets <path>` | dotenv 格式密钥文件 | 本项目不适用（本地优先） |
- 官方立场（README 明写）：**coding agent 更适合 CLI + SKILLS**（省 token、不把大工具 schema 与冗长 AX 树塞进上下文）；MCP 适合需要**持久状态、富内省、迭代推理**的场景（探索式自动化、自愈测试、长时自主流程）。
- **[推断]** 结论：本项目已有 `web/tests/reader.spec.ts` 做回归，**日常验证走 Playwright CLI + Skills**；只有「需要跨多轮保持浏览器状态」的排查才用 MCP。

**B2. `chrome-devtools-mcp` 最新为 1.17.0（本机 1.16.0）；BSD-3-Clause；**随包发布 8 个 Skills（含 `a11y-debugging`）**，并有 `--slim`（仅 3 个工具）与独立 CLI。**
- 来源：[npm registry chrome-devtools-mcp/latest](https://registry.npmjs.org/chrome-devtools-mcp/latest)、[README](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/README.md)、[skills 目录](https://api.github.com/repos/ChromeDevTools/chrome-devtools-mcp/contents/skills)、[a11y-debugging/SKILL.md](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/skills/a11y-debugging/SKILL.md)、[slim-tool-reference.md](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/docs/slim-tool-reference.md)
- 证据类型：[官方文档] + [一手源码] · 置信度：高
- 版本细节：`1.17.0`，`license: BSD-3-Clause`，`engines.node: ^20.19.0 || ^22.12.0 || >=23`（Node 25 ✅），`mcpName: io.github.ChromeDevTools/chrome-devtools-mcp`，provenance 存在，trusted publisher GitHub OIDC，`unpackedSize` 约 9.9 MB。
- **`allowScripts` 字段值得注意**：`{"core-js": false, "puppeteer": true, "protobufjs": false, "@google/genai": false}` —— 即该包**允许 puppeteer 的安装脚本执行**。这是本轮唯一在 npm 元数据里显式声明允许依赖脚本的候选，评估供应链时应单独记账。
- **8 个随包 Skills**：`chrome-devtools`、`chrome-devtools-cli`、`a11y-debugging`、`cookie-debugging`、`debug-optimize-lcp`、`inspect-in-devtools`、`memory-leak-debugging`、`troubleshooting`。手动安装路径（README 给出）：
  ```bash
  npm i chrome-devtools-mcp@latest -g
  mkdir -p ~/.agents/skills
  cp -R "$(npm root -g)/chrome-devtools-mcp/skills/a11y-debugging" ~/.agents/skills/
  ```
  README 明确要求**每次升级 MCP/CLI 后重新拷贝**，因为技能描述的是特定版本的工具与参数。
- `a11y-debugging` 技能的可执行内容（对本项目极对味）：
  - 先跑 `lighthouse_audit`（`mode: "navigation"`），**不要逐行读 report.json**，用 `node -e` 或 `jq` 过滤 `score < 1` 的审计项，只取 `selector` 与 `snippet`；
  - 用 `list_console_messages`（`types: ["issue"]`、`includePreservedMessages: true`）抓 Chrome 原生 a11y 问题（缺标签、非法 ARIA）；
  - 用 `take_snapshot` 拿**无障碍树**作为语义结构真源（明确指出 `opacity: 0` 与 `display:none` / `aria-hidden` 对读屏不同）；检查标题层级不跳级、DOM 顺序与视觉阅读顺序一致；
  - 焦点与键盘陷阱：`press_key` Tab / Shift+Tab → `take_snapshot` 看哪个元素被标记为 focused；模态必须移入焦点并陷住；
  - **点击目标按 web.dev 至少 48×48px 且有间距**（无障碍树看不到尺寸，用 `evaluate_script` 片段测）；
  - 对比度、孤立表单输入、全局页面检查都有现成片段在 `references/a11y-snippets.md`；
  - 读 web.dev 文档的技巧：URL 加 `.md.txt` 拿干净 Markdown。
  - **[推断]** `DESIGN.md` §2.3 规定桌面命中区 ≥32×32px、触控 ≥44×44px，**比 web.dev 的 48×48 宽松**。这个技能会持续报「tap target 不足」。要么把桌面命中区提到 48×48（对阅读器的边缘工具可能过宽），要么在评审清单里明确「桌面 32×32 是本产品既定下限，48×48 仅适用于触控」。
- `--slim`：只暴露 3 个工具 `navigate` / `evaluate` / `screenshot`（自动生成文档确认）。**日常截图/取色/量几何用 `--slim` 足够，token 成本最低。**
- 遥测与更新检查：`--no-usage-statistics` 关闭默认开启的 Google 使用统计；`--no-performance-crux` 关闭把 trace URL 发往 Google CrUX；环境变量 `CHROME_DEVTOOLS_MCP_NO_USAGE_STATISTICS` 或 `CI` 也会禁用统计；`CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS` 关闭 npm 更新检查。**本机已正确关闭前两项，建议补 `CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS=1`。**
- 官方限制：只官方支持 Google Chrome 与 Chrome for Testing；其他 Chromium 内核（含 **WebView2**）不保证。**[推断]** 因此它不能直接 attach 到应用内 WebView2，只能验证 `web/dist` 在 Chrome 里的表现。

**B3. `playwright-cli`（CLI + SKILLS）提供本轮最被低估的能力组合：会话仪表盘、减少动态/强制颜色/对比度仿真、带标注录屏、快照增量 diff、`find`/`--regex` 局部搜索。**
- 来源：[microsoft/playwright-cli README](https://raw.githubusercontent.com/microsoft/playwright-cli/main/README.md)
- 证据类型：[官方文档] · 置信度：高
- 安装与技能：`npm install -g @playwright/cli@latest`；`playwright-cli install --skills=agents`（装到 `.agents/skills`；**`--skills` 默认是 `claude`**），`--global` 装到主目录。
- 对 `DESIGN.md` 直接可用的命令：
  ```bash
  playwright-cli set-reduced-motion reduce      # 仿真 prefers-reduced-motion
  playwright-cli set-forced-colors active       # 仿真强制颜色
  playwright-cli set-contrast more              # 仿真偏好对比度
  playwright-cli set-color-scheme dark
  playwright-cli snapshot --boxes               # 带包围盒
  playwright-cli find "接着读" --max-results=5   # 只取匹配节点 + 3 行上下文
  playwright-cli screenshot --full-page --hires
  playwright-cli video-start demo.webm --size=1280x720 --cursor --fps=60
  playwright-cli video-show-actions --highlight-style="outline: 2px solid #333"
  playwright-cli show --annotate                # 打开用于 UI 评审/设计反馈的仪表盘
  ```
- 快照是**增量式**的：动作后返回「Snapshot changes since rN」的 diff（`-` 消失 / `+` 新增 / `...` 省略未变兄弟节点），比整树更省 token。
- `attach --cdp=remote-debugging://chrome` / `--cdp=<url>` / `attach <name>`（连接被 `--bind` 绑定的浏览器）。**[推断]** 这是把 CLI 接到 WebView2 的唯一现实路径（需应用侧开启远程调试端口），07 报告把它标为「推断，需实测」，本轮仍**未实测**，标注为待核实。
- WebMCP 警告（README 原文）：页面通过实验性 WebMCP API 注册的工具，其名称、描述、schema、注解与结果**来自页面，是不可信输入，不是指令**。

**B4. Storybook 官方 MCP 已在 2026-12 落地，但它不是通用 stdio 服务器：`@storybook/mcp` 只是一个库（无 bin、无进程、无 CLI），真正的运行端点由 `@storybook/addon-mcp` 在 `storybook dev` 的 `/mcp` 提供。**
- 来源：[npm 搜索 storybook mcp](https://registry.npmjs.org/-/v1/search?text=storybook%20mcp&size=15)、[@storybook/mcp README](https://raw.githubusercontent.com/storybookjs/storybook/next/code/lib/mcp/README.md)、[@storybook/addon-mcp README](https://raw.githubusercontent.com/storybookjs/storybook/next/code/addons/mcp/README.md)
- 证据类型：[一手源码] · 置信度：高
- 版本与许可：`@storybook/mcp@11.0.7` 与 `@storybook/addon-mcp@11.0.7`，均 **MIT**，均由 Storybook 团队通过 GitHub OIDC trusted publisher 发布；月下载量分别约 1,223 万与 1,824 万（npm 搜索快照，2026-12-17）。
- `@storybook/mcp` 只注册 **3 个工具**：`docs-list`、`docs-show`、`docs-show-story`；需要 Node 22.12+ 与 manifests 源（`./manifests/components.json` 必需，`docs.json` 可选）；传输用 `@tmcp/transport-http`；**其组合辅助函数不能直接装进用官方 `@modelcontextprotocol/sdk` 搭的服务器**（README 明确）。
- `@storybook/addon-mcp` 在 `.storybook/main.ts` 里配 `options.endpoint`（必须是 URL pathname，如 `/custom-mcp`）。
- **[推断]** 对本项目：没有 Storybook、没有组件清单、只有 3 个「读文档」工具、还需要一个运行中的 `storybook dev` HTTP 端点 → 价值 1/5。若将来为 WebView 控件（墨条、注脚、禅模式工具条、错误态）建 Storybook，它才有用，而 06 报告已建议只对可复用控件建 Storybook。

**B5. `axe-mcp-server`（Deque，v1.10.0）需要 Docker + 付费 Axe DevTools for Web 订阅 + API Key，许可为专有——明确不推荐。**
- 来源：[npm 搜索 axe accessibility mcp](https://registry.npmjs.org/-/v1/search?text=axe%20accessibility%20mcp&size=15)、[dequelabs/axe-mcp-server-public README](https://raw.githubusercontent.com/dequelabs/axe-mcp-server-public/main/README.md)
- 证据类型：[官方文档] · 置信度：高
- npm 元数据：`axe-mcp-server@1.10.0`（2026-12-03 发布），`license: "SEE LICENSE IN LICENSE"`，README 徽章写 **License: Proprietary**；仅 **2 个工具** `analyze` / `remediate`。
- Requirements 原文：Docker、**Axe DevTools for Web 订阅**、axe MCP Server API key、MCP 兼容客户端；并注明 *"Requires a paid Axe DevTools for Web subscription."*
- 正确替代：`@axe-core/playwright@4.14.1`（**MPL-2.0**，Deque 官方，OIDC 发布）在已有 Playwright 用例里注入 axe，遍历所有 frame（适合 EPUB iframe）。**注意 MPL-2.0 是弱 copyleft，动态链接/独立进程使用一般无碍，但修改其源码需回馈；本项目若只作为 devDependency 使用风险低。**

**B6. Figma MCP 2026 年的能力大幅扩张：远程服务器成为推荐形态，新增「写回画布」与「从实时 UI 生成设计」，但**配额与席位强绑定**，且 Pi 仍不在官方客户端目录。**
- 来源：[Figma MCP 概览](https://developers.figma.com/docs/figma-mcp-server/)、[配额与权限](https://developers.figma.com/docs/figma-mcp-server/rate-limits-access/)
- 证据类型：[官方文档] · 置信度：高
- 两种接法：**远程** `https://mcp.figma.com/mcp`（推荐，功能最全，无需桌面应用）；**桌面**（本地，需 Professional/Education/Organization/Government/Enterprise 计划上的 Dev 或 Full 席位）。Figma for Government 只支持桌面服务器。
- **新能力（07 报告未覆盖）**：
  - **写回画布**（仅远程）：代理可在 Figma Design / FigJam / Figma Slides 里创建修改原生内容（帧、组件、变量、自动布局），并「以你的设计系统为真源」；
  - **code-to-canvas**：把**浏览器里的实时 UI（生产、预发或 localhost）**变成可编辑的 Figma 设计图层 —— **[推断]** 这是唯一能把本项目 WebView 阅读面「逆向」进 Figma 做设计评审的官方路径；
  - **Figma Specs**（开放 beta）+ `figma-spec` 技能：代理可读/写/更新团队规格；写规格需远程服务器 + 文件编辑权限；
  - 读评论（需远程服务器 + Can view 及以上）。
- **配额（官方表格，2026-12 抓取）**：
  | 席位 | Starter | Professional | Organization | Enterprise |
  |---|---|---|---|---|
  | View / Collab | 20 次/月 | 20 次/月 | 20 次/月 | 20 次/月 |
  | Full | — | 5,000 次/天 | 7,500 次/天 | 10,000 次/天 |
  | Dev | — | 200 次/天 | 200 次/天 | 600 次/天 |
  - 读数据的工具受配额限制；**写文件的工具豁免**：`add_code_connect_map`、`create_new_file`、`generate_figma_design`、`send_feedback`、`whoami`。Figma 保留随时改配额的权利。
  - **消耗 Figma AI credits 的工具**：`generate_image`、`generate_vector_illustration`、`send_prompt`（Figma Make）；`send_code_to_figma` 首次上传不耗 credits，后续提示与修改会。Figma Weave 工具用 Weave credits。
  - 企业托管授权：Claude 通过 Okta Cross App Access (XAA) 支持单点登录。
- 客户端支持表**没有 Pi**（列了 Amazon Q、Android Studio、Augment、Claude Code/Desktop、Codex、Copilot CLI、Cursor、Dia、Factory、Firebender、Gemini CLI、Kiro、Linear、Meta Muse、OpenCode、OpenHands、Replit、VS Code、Warp、Xcode）。07 报告记录的 `clientName` 变通仍属非官方支持。
- **[推断]** 对本项目：只有「有 Figma 账号 + 想把 WebView 界面拉进 Figma 做评审」时才值得；Starter/View 席位每月 20 次调用基本无法用于日常门禁。**图像生成需求可由 Figma 的 `generate_image` / `generate_vector_illustration` 覆盖，但它消耗 credits 且是云端生成，与本地优先冲突。**

**B7. 21st MCP 已统一（`https://21st.dev/api/mcp`，HTTP + OAuth 或 `x-api-key`）；`@21st-dev/magic` 退化为兼容代理，旧 Magic API Key 已全部重置。**
- 来源：[21st-dev/magic-mcp README](https://raw.githubusercontent.com/21st-dev/magic-mcp/main/README.md)
- 证据类型：[一手源码] · 置信度：高
- 官方推荐 `npx @21st-dev/cli@latest init --client cursor|claude|vscode|windsurf|codex`；手动配置就是 `{"url": "https://21st.dev/api/mcp"}`；客户端无 OAuth 时用 `"headers": {"x-api-key": "..."}`。
- `@21st-dev/magic` v0.2.0+ 是**把每条 MCP 消息转发到 21st MCP 的 stdio 代理**；旧 key 形式（`API_KEY="..."`、`--API_KEY=`、`TWENTY_FIRST_API_KEY`、`API_KEY_21ST`）仍被接受。
- 工具名迁移：`21st_magic_component_builder` → `generate`；`21st_magic_component_inspiration` → `get_inspiration`；`21st_magic_component_refiner` → `generate`；`logo_search` → `search_logo`（每次一查）。**`generate` 与 `iterate_generation` 只在账号启用 AI 时才列出**，用 `get_usage.aiGenerationEnabled` 判断；未启用时返回 `ai_subscription_required`，**不要重试**。
- 仓库同时是 agent plugin 市场：21st MCP + **九个 21st.dev 技能**（build、explore、review and reference UI、find and install components、publish、design sync、21st AI、video）。
- **[推断]** 对本项目：组件目录与「付费代码检索」面向 React/Tailwind 生态，且生成走云端、可能付费；**不推荐**（与 07 结论一致，但配置名与工具名已变化，旧配置会误导）。

**B8. v0 MCP（`https://v0.app/api/mcp`）是纯 OAuth 远程服务器，工具与 v0 API v2 完全对齐，但 `import-claude-design-from-url` 会把 HTML 上传到公开 Vercel Blob —— 对本地优先产品是硬性排除项。**
- 来源：[Use v0 from an MCP Client（lastUpdated 2026-12-17）](https://www.v0.build/docs/api/v2/guides/mcp-server)、[Integrate v0 with AI Agents](https://www.v0.build/docs/api/v2/guides/integrating-v0-into-agents)、[v0 MCP 适配器文档](https://v0.app/docs/api/v1/adapters/mcp-server)
- 证据类型：[官方文档] · 置信度：高
- 认证：**仅 OAuth**；文档明确 *"Do not put a v0 API key in your MCP client configuration."* 客户端不支持远程 MCP 时用 `npx mcp-remote https://v0.app/api/mcp` 做 stdio 桥。
- 工具面：与公开 v0 API v2 全量对齐，**两个例外**——流式操作不作为 MCP 工具暴露；ZIP 下载（`chats.downloadFiles`）不暴露，用 `chats.getFiles` 读源码。工具名即 API 操作名（`chats.create`、`messages.send`…）。异步生成用 `chats.createAsync` + 轮询 `messages.get` 直到 `finishReason` 非空。
- 附加工具：`chats.getUrl`（拿可分享的 v0 网页 URL）、`import-claude-design-from-url`（把 Claude Design 的 HTML 导出**上传到公开 Vercel Blob** 后再开始生成）。
- `messages.resolve` 用于回答 v0 暂停时的计划批准/提问/权限请求；若返回 `approve_in_chat` 应去 v0 网页处理，**不要先 resolve 或先发后续消息**（会替换待批准卡片）。
- **[推断]** 结论：**不推荐**。v0 面向「生成并部署 React 应用」，与本项目技术栈不符；更关键的是它天然把设计稿/源码推到云端并可一键 `chats.deploy` 到 Vercel，与「本地优先、隐私锁、密钥只存本机」的产品契约正面冲突。

**B9. 检索/推理/记忆类 MCP 的 2026-12 事实核对（本项目已有 magpie-memory，故官方 memory 只需知道版本约束）。**
- 来源：[modelcontextprotocol/servers README](https://raw.githubusercontent.com/modelcontextprotocol/servers/main/README.md)、[npm: server-memory/latest](https://registry.npmjs.org/@modelcontextprotocol%2Fserver-memory/latest)、[npm: server-sequential-thinking/latest](https://registry.npmjs.org/@modelcontextprotocol%2Fserver-sequential-thinking/latest)、[npm: exa-mcp-server/latest](https://registry.npmjs.org/exa-mcp-server/latest)、[npm 搜索 tavily mcp](https://registry.npmjs.org/-/v1/search?text=tavily%20mcp&size=5)、[npm: @upstash/context7-mcp/latest](https://registry.npmjs.org/@upstash%2Fcontext7-mcp/latest)、[Context7 README](https://github.com/upstash/context7)、[Context7 Pi 客户端文档](https://raw.githubusercontent.com/upstash/context7/master/docs/clients/pi.mdx)
- 证据类型：[官方文档] + [一手源码] · 置信度：高
- **官方参考服务器现状**：`Memory` 与 `Sequential Thinking` **仍是参考实现**（未归档）；已归档：AWS KB Retrieval、Brave Search、EverArt、GitHub、GitLab、Google Drive、Google Maps、PostgreSQL、**Puppeteer**、Redis、Sentry、Slack、SQLite。仓库许可为「新贡献 Apache-2.0，既有代码 MIT」。README 顶部有明确警告：这些是**参考实现，非生产就绪**。传输：默认 stdio，也可 `--transport streamable-http`（默认 `http://127.0.0.1:3001/mcp`）。Windows 上 `npx` 需 `cmd /c` 包装。**官方 MCP Registry 已上线：<https://registry.modelcontextprotocol.io/>**；规范版本 2026-07-28。
- `@modelcontextprotocol/server-memory@2.2.3`：`engines.node >= 24`（本机 Node 25 ✅）、`license: "SEE LICENSE IN LICENSE"`、有 provenance、bin 为 `mcp-server-memory`。
- `@modelcontextprotocol/server-sequential-thinking@2.2.1`：`engines.node >= 24`、有 provenance、bin 为 `mcp-server-sequential-thinking`。
- `exa-mcp-server@3.5.2`：MIT、`engines.node >= 20`、有 provenance、OIDC 发布、依赖 `exa-js@^2.16.0`；需 Exa API Key（本轮调研中 Exa MCP 已触发 429 限流，说明免费额度很紧）。
- `tavily-mcp@0.2.22`：MIT，由 Tavily 维护者发布，需 `TAVILY_API_KEY`。
- **Context7 有官方 Pi 路径（07 报告未覆盖）**：`npx ctx7 setup --pi` 会登录、生成 API key，并写三处：`~/.pi/agent/mcp.json`（`direct` exposure）、`~/.pi/agent/AGENTS.md` 里的 Context7 规则、`~/.agents/skills` 里的 `context7-mcp` 技能。`--project` 改为写 `.pi/mcp.json` + 项目 `AGENTS.md` + `.agents/skills`；`--oauth` 写 OAuth 条目（之后 `pi mcp login context7`）。**注意它假设 Pi 内置 MCP，而本机用 pi-mcp-adapter 取代了内置 MCP** → 需手工把服务器条目搬到 `mcp-adapter.json`。
  - **2 个工具**：`resolve-library-id`、`query-docs`（CLI 对应 `ctx7 library` / `ctx7 docs`）。也可选官方扩展 `pi install npm:@upstash/context7-pi`（含 `context7-docs` 技能与 `/c7-docs` 提示模板）。
  - `@upstash/context7-mcp@4.9.14`：MIT、`engines.node >= 20.18.1`、**依赖较重**（express 5、undici、jose、OpenTelemetry 全家桶）；**本次抓取的 npm 元数据中未见 `attestations` 字段（其余候选均有）** → 标注为**待核实**的供应链差异。
  - 官方免责声明：Context7 上的项目文档是社区贡献，**不保证准确性、完整性或安全性**；后端 API、解析与爬取引擎是私有的，不在仓库内。
- **[推断]** 对本项目：`Sequential Thinking` 与官方 `Memory` 价值低（本机已有 magpie-memory，且设计评审的价值来自真实截图与门禁而非推理脚手架）；`Context7` 对「epub.js 0.3.93 / Playwright / GPUI 的 API 细节」有实际价值（能显著降低幻觉 API），**推荐但需手工适配 adapter**；`Exa` / `Tavily` 只在需要外部资料时用，且都要 Key。

**B10. 视觉回归 / 截图对比类 MCP 在 2026 年爆发，但**几乎全部需要云账号或 API Key**；真正可本地 stdio 运行的只有少数个人项目，且体量极小。**
- 来源：[Snapvisor MCP](https://snapvisor.io/mcp)、[UI Verify MCP](https://uiverify.ai/docs/visual-testing-mcp-server)、[TestivAI MCP](https://testiv.ai/docs/mcp/)、[astuanax/qa-screens](https://github.com/astuanax/qa-screens)、[visual-parity-mcp（npm）](https://www.npmjs.com/package/visual-parity-mcp)、[corralimited/snapdiff-mcp](https://github.com/corralimited/snapdiff-mcp)、[The Pixel House MCP](https://thepixelhouse.co.uk/docs/mcp)
- 证据类型：[官方文档] / [一手源码] · 置信度：中（多为厂商自述，未见独立评测；本轮未逐个抓取源码）
- 分类：
  | 名称 | 形态 | 认证 | 备注 |
  |---|---|---|---|
  | Snapvisor | 远程 MCP | 需账号 | 无需 CI 即可 create builds / upload screenshots / run diffs / approve / comment |
  | UI Verify | MCP | 需账号 | 面向 Storybook / Playwright / Vitest / Bun；让**写改动的那同一个代理**在会话内审阅 before/after 基线 |
  | TestivAI | MCP | 需账号（无托管 AI、无 API key for AI） | 暴露结构化判定 + 实际 diff 图 + `explain_snapshot`（把分层证据交给你的模型） |
  | The Pixel House | MCP | 付费计划 | `take_screenshot` / `compare_screenshots` / `run_visual_regression` / `create_baseline` |
  | qa-screens | 本地（Playwright + SSIM） | 无 | 返回分数、变化区域与 `REFERENCE | LIVE` 标注预览图；面向「重构安全性」与「设计一致性」 |
  | visual-parity-mcp | 本地 stdio + CLI | 无 | Playwright Chromium 抓取 + 像素 diff + computed-style 报告 |
  | snapdiff-mcp | 本地代理 → 公有 REST | **需 API Key** | 4 个工具：比较两页 / 截图 / 是否变化 / HTML→图 |
- **[推断]** 对本项目：**不建议引入任何云端视觉回归 MCP**。理由：(1) 06 报告已确定「固定环境 + 显式容差 + 人工批准基线」路线，`toHaveScreenshot` 足够；(2) 云端服务会把**页面数据（含书稿正文）**上传，与本地优先/隐私锁冲突（06 已明确「只应使用合成书稿与测试字体」）；(3) `qa-screens` / `visual-parity-mcp` 是个人项目、体量小、许可与维护待核实。若要「代理能在会话内看到 before/after」，**用 Playwright CLI 的截图 + `--boxes` 快照 + 本地 `toHaveScreenshot` diff 图**即可，无需新依赖。

**B11. 设计令牌 MCP 在 2026 年出现多个实现，但全部是个人/小团队项目，下载量与维护度都不足以进入生产；本项目的令牌链路应继续用 Style Dictionary 直连。**
- 来源：[npm 搜索 design tokens mcp](https://registry.npmjs.org/-/v1/search?text=storybook%20mcp&size=15) 同批检索结果、[jtmchorse/tokensmith](https://github.com/jtmchorse/tokensmith)、[hectorpalmatellez/toki](https://github.com/hectorpalmatellez/toki)、[codysue/strake](https://github.com/codysue/strake)、[pghoshal/design-system-mcp](https://github.com/pghoshal/design-system-mcp)、[ibrahimkhan94/design-system-mcp](https://github.com/ibrahimkhan94/design-system-mcp)、[dimitrovdaniel/brand-mcp-server](https://github.com/dimitrovdaniel/brand-mcp-server)、[northkeellabs/brand-mcp-sample](https://github.com/northkeellabs/brand-mcp-sample)、[design-token-bridge-mcp（npm）](https://www.npmjs.com/package/design-token-bridge-mcp)
- 证据类型：[一手源码] · 置信度：中（未逐仓核验许可与维护状态）
- 观察到两条路线：(a) **把 DTCG 令牌 + 规则做成 MCP 让代理自查**（tokensmith「让代理查询令牌而不是猜 hex」、brand-mcp-server「让代理在人类看到之前对照品牌规则检查自己的输出」、design-system-mcp 系列）；(b) **令牌跨平台翻译**（toki 支持 10 个目标平台含 CSS/JS/React Native/SwiftUI/Tailwind v4；design-token-bridge-mcp 面向「v0 → Figma → Claude Code」管线）。
- **[推断]** 对本项目：(1) 我们需要的是 **Rust 常量 + CSS 变量** 两个输出，`Style Dictionary` 直接生成即可（06 已给出 `scripts/tokens-build.mjs` 方案），不需要 MCP；(2) 「让代理自查令牌」这个**理念**值得吸收，但应通过 **XIAS 的 `get_tokens` / `get_doctrine` + `token-by-intent` 门禁**实现（它已有 MCP 且许可清晰），而不是引入一个新的小众服务器；(3) `toki` 的「DTCG → 10 平台」若要生成 Rust 目标需自写 adapter，收益不明。

**B12. 图像生成 MCP 生态极度碎片化且全部需要外部凭据；Figma MCP 内建的 `generate_image` / `generate_vector_illustration` 是唯一「已有账号即可用」的选项，但它消耗 credits 且是云端。**
- 来源：[npm 搜索 mcp image generation](https://registry.npmjs.org/-/v1/search?text=mcp%20image%20generation&size=15)、[Figma 配额页](https://developers.figma.com/docs/figma-mcp-server/rate-limits-access/)
- 证据类型：[一手源码] / [官方文档] · 置信度：中
- npm 快照（2026-12-17/18）显示的候选：`imageforge-mcp@0.6.2`（MIT，22 个一方图像 provider，月下载 584）、`@pixfaro/mcp@0.1.3`（MIT，546）、`@image-mcp/cli@0.1.6`（MIT，122）、`apick-mcp-image-generation@1.0.0`（MIT，392）、`@juanmicrosoft/image-gen-mcp@0.1.0`（MIT，50，Azure 部署）、`@reaatech/media-pipeline-mcp-{fal,comfyui,stability,openai}@0.4.0`（MIT，各约 5–7 万月下载，但同批更新、同一维护者）。
- **[推断]** 对本项目：**不推荐安装任何图像生成 MCP**。理由：(1) 全部需要 API Key 或云账号，且多数是个人维护者；(2) 本项目已有更好的本地路径——无封面书生成「有书脊与首字的排版封面」（README §5 已落地），完全离线、零版权风险；(3) 治愈系插画/封面若要生成，应作为**离线设计资产流程**（人工或一次性批量），而不是让编码代理在会话里调用云端生成；(4) 唯一例外是「已有 Figma 账号且要做设计探索」，此时用 Figma 的 `generate_vector_illustration`（矢量插画，可直接进设计稿）。

**B13. pi-mcp-adapter 7.0.1 的能力决定了「怎么装」：懒启动、10 分钟空闲断开、OAuth 令牌进 OS 钥匙串、`approveTools`、`directTools`、`/mcp-adapter setup` 预设（含 Figma desktop、Context7、Tavily Search、Chrome DevTools）。**
- 来源：[pi-mcp-adapter README](https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/README.md)、[npm: pi-mcp-adapter/latest](https://registry.npmjs.org/pi-mcp-adapter/latest)
- 证据类型：[官方文档] · 置信度：高
- 版本：`pi-mcp-adapter@7.0.1`，MIT，`engines.node >= 20`，默认配置 `~/.pi/agent/mcp-adapter.json`（与本机一致）。
- 与本项目直接相关的机制：
  - **懒启动**：默认首次调用工具时才连接，空闲 10 分钟停；需要跨调用保持状态的服务器设 `"lifecycle": "lazy-keep-alive"` 或 `"keep-alive"`；
  - **OAuth 令牌默认存 OS 钥匙串**（依赖 `@napi-rs/keyring`），加密文件为可选项 —— 比「明文 JSON 放 `~/.pi/agent`」好；
  - **`"approveTools": "destructive"`** 让风险工具先问再跑；
  - **`"directTools": [...]`** 把少数工具提升为一等 Pi 工具（省一次 search）；
  - **`"protocolVersion": "auto"`** 让支持 MCP Tasks 的服务器把慢工具放后台；
  - **`/mcp-adapter setup`** 会扫描并导入 Cursor / Claude Code / Codex / VS Code 的配置，并提供预设：**Figma desktop、RepoPrompt、GitHub、Notion、Context7、DeepWiki、Parallel Search、Tavily Search、Chrome DevTools**；
  - **`mcp({ action: "install", url })`**：给代理一个 URL，它当场安装并检查工具，OAuth 服务器会先开登录；
  - 传输支持 stdio、streamable HTTP、legacy SSE、`rmcp-mux` socket；npx 类服务器会解析为直接二进制路径（跳过约 143 MB 的 npm 父进程）。
- 本机现状（读取 `%USERPROFILE%\.pi\agent\mcp-adapter.json`）：三个服务器 `magpie-memory`（本地 exe）、`playwright`（`@playwright/mcp@0.0.87 --isolated --headless --viewport-size 1280x800 --output-dir target/mcp-playwright`）、`chrome-devtools`（`chrome-devtools-mcp@1.16.0 --isolated --headless --no-usage-statistics --no-performance-crux`）。**没有任何 `settings` / `approveTools` / `lifecycle` / `directTools`。**

### C. 2026 年「值得立刻装」的新东西（汇总判断）

**C1. 立刻装（无账号、无 Key、许可清晰、直接提升当前 Pi）**：`chrome-devtools-mcp` 升到 1.17.0 **并拷出 8 个随包 Skills（尤其 `a11y-debugging`）**；`pbakaus/impeccable`（Pi 原生支持 + 63 条确定性规则 + `detect` CLI）；`plugin87/ux-ui-agent-skills` 的 **MCP（6 工具门禁）**；`vercel-labs/agent-skills` 的 `web-design-guidelines`（纯本地规则）。
- 证据类型：[推断]，基于 A1–A7、B2、B13 的直接证据 · 置信度：中高

**C2. 值得装但需约束使用**：`Jakubantalik/transitions.dev`（只取免费 CSS 片段做参考，禁 Pro/Refine/UI-generation 进产品）；`oil-oil/oil-ui` 的 `oil-motion-effect`（只跑 `motion_check.mjs`）；`@axe-core/playwright`（进 `web/tests/a11y.spec.ts`）。
- 证据类型：[推断] · 置信度：中

**C3. 有账号才考虑**：Figma 远程 MCP（code-to-canvas 把 WebView 界面拉进 Figma 评审）、Context7（免费 Key，官方有 Pi 路径但需手工适配 adapter）、Exa / Tavily（外部资料检索）。
- 证据类型：[推断] · 置信度：中

**C4. 明确不装**：v0 MCP、21st MCP、axe-mcp-server（付费+Docker+专有许可）、Storybook MCP（无 Storybook）、Superdesign（`@superdesign/cli@0.14.0` 需平台登录；其 `@superdesign/loopbase` 为 **AGPL-3.0-only**）、所有云端视觉回归 MCP、所有图像生成 MCP、Google Stitch（07 已判定需 Key 且非官方支持产品）。
- 来源补充：[npm 搜索 superdesign](https://registry.npmjs.org/-/v1/search?text=superdesign&size=8)（`@superdesign/cli@0.14.0` MIT，描述为「agent skills for Claude Code」，仓库 `superdesigndev/superdesign-platform`，2026-08-31 发布；`@superdesign/loopbase@0.2.0` 许可 **AGPL-3.0-only**，描述提到支持 pi 的跨会话记忆）
- 证据类型：[一手源码] + [推断] · 置信度：中高

---

## 可直接落地的规格建议

### 1. 升级两个已装 MCP（精确 diff）

`%USERPROFILE%\.pi\agent\mcp-adapter.json` 建议改为：

```jsonc
{
  "mcpServers": {
    "magpie-memory": {
      "command": "D:\\ChromeDownload\\magpie-windows-amd64.exe",
      "args": ["mcp", "memory"]
    },
    "playwright": {
      "command": "npx",
      "args": [
        "-y", "@playwright/mcp@0.0.88",
        "--isolated", "--headless",
        "--viewport-size", "1280x800",
        "--output-dir", "target/mcp-playwright",
        "--output-max-size", "104857600",
        "--snapshot-boxes",
        "--no-webmcp",
        "--redact-url-params", "access_token,code,token",
        "--idle-timeout", "600000"
      ]
    },
    "chrome-devtools": {
      "command": "npx",
      "args": [
        "-y", "chrome-devtools-mcp@1.17.0",
        "--isolated", "--headless",
        "--no-usage-statistics", "--no-performance-crux"
      ],
      "env": { "CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS": "1" }
    },
    "ux-ui-gates": {
      "command": "npx",
      "args": ["-y", "--package=ux-ui-agent-skills@3.1.1", "ux-ui-mcp"],
      "lifecycle": "lazy-keep-alive"
    },
    "context7": {
      "url": "https://mcp.context7.com/mcp",
      "headers": { "Authorization": "Bearer ${CONTEXT7_API_KEY}" }
    }
  },
  "settings": {
    "approveTools": "destructive"
  }
}
```

要点与理由（逐条对应证据）：
- `0.0.87 → 0.0.88`、`1.16.0 → 1.17.0`：见 B1/B2。**版本用精确钉住而不是 `@latest`**（与 07 的做法一致，也避免 `npx -y` 每次拉新包）。
- `--snapshot-boxes`（B1）：让「抽屉不裁切、按钮出窗、纸条与正文交集为空」这类 `DESIGN.md` 几何约束能直接从快照读 `[box=x,y,w,h]` 断言，而不必靠截图目测。
- `--no-webmcp`（B1/B3）：页面注册的工具是**不可信输入**；本项目没有 WebMCP 需求。
- `--redact-url-params access_token,code,token`（B1）：与 `DESIGN.md` §2.3「密钥、令牌与口令…禁止在日志、通知或报告中回显」对齐。
- **不加** `--allow-unrestricted-file-access`、**不加** `--allowed-hosts *`（B1）：保持 localhost-only 与 `file://` 禁止。
- `--idle-timeout 600000`（B1）：headless 默认 1 小时；10 分钟更贴合 adapter 的 10 分钟空闲策略。
- `CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS=1`（B2）：本机已关统计与 CrUX，补上更新检查可做到**零外发**。
- `ux-ui-gates` 用 `lifecycle: lazy-keep-alive`（B13）：门禁需要跨多次调用保持浏览器与 Chrome 实例。
- `settings.approveTools: "destructive"`（B13）：门禁与浏览器工具都能改状态，先问再跑。
- Context7 用远程 URL + Bearer（B9）：**不要**用 `npx ctx7 setup --pi`（它会写 `~/.pi/agent/mcp.json` 与内置 MCP 路径，与 adapter 冲突）。

### 2. 立即安装清单的精确命令（Windows / bash）

```bash
# 0) 全局关闭 skills CLI 的遥测与 security-audit 请求（必须在任何 add 之前）
export DISABLE_TELEMETRY=1        # PowerShell: $env:DISABLE_TELEMETRY="1"
export DO_NOT_TRACK=1

# 1) 升级 chrome-devtools-mcp 并拷出 8 个随包 Skills（Pi 从 ~/.agents/skills 自动发现）
npm i -g chrome-devtools-mcp@1.17.0
for s in a11y-debugging chrome-devtools chrome-devtools-cli debug-optimize-lcp \
         memory-leak-debugging inspect-in-devtools cookie-debugging troubleshooting; do
  cp -R "$(npm root -g)/chrome-devtools-mcp/skills/$s" "$HOME/.agents/skills/"
done
ls "$HOME/.agents/skills/"

# 2) Impeccable（Apache-2.0，官方支持 Pi，无需账号）
npx impeccable install --providers=pi --scope=global     # 脚本化时用 --providers/--scope
npx impeccable telemetry off
npx impeccable detect --list-rules > target/impeccable-rules.txt

# 3) Vercel web-design-guidelines（规则本地打包，SKILL.md 明确禁止联网）
npx skills@1.11.0 add vercel-labs/agent-skills --skill web-design-guidelines -a pi -g -y --copy

# 4) 动效参考（只取免费片段；不要 login / 不要 refine / 不要 transitions-ui-generation 进产品）
npx transitions-dev list
npx transitions-dev add --free

# 5) oil-ui 的动效检查器（--full-depth 必需）
npx skills@1.11.0 add oil-oil/oil-ui --full-depth --skill oil-motion-effect -a pi -g -y --copy

# 6) a11y 门禁（进 web/tests，不进产品依赖）
cd web && npm i -D @axe-core/playwright@4.14.1
```

验证方式（逐条）：
| 步骤 | 验证命令 | 期望 |
|---|---|---|
| 1 | `node "$HOME/.pi/agent/npm/node_modules/pi-mcp-adapter/cli.js" doctor` | `chrome-devtools: ok`，工具数应 ≥ 37；`/reload` 后 `/skill:a11y-debugging` 可用 |
| 2 | `npx impeccable detect web/src` 与 `npx impeccable detect http://127.0.0.1:4178/index.html` | 有发现时退出码 **2**；无法扫描时 **1**；**绝不能把 1 当成通过** |
| 3 | 在 Pi 里 `/skill:web-design-guidelines web/src/reader.css` | 输出 `file:line` 清单，且**不产生任何网络请求** |
| 4 | `grep -r "prefers-reduced-motion" web/src/` 中新增片段 | 每个片段都自带 reduced-motion 守卫 |
| 5 | `node ~/.agents/skills/oil-motion-effect/**/motion_check.mjs`（以技能内实际路径为准） | 输出样板转场清单 + 逐帧联络表 |
| 6 | `cd web && npx playwright test tests/a11y.spec.ts` | 四标签（`wcag2a/wcag2aa/wcag21aa/wcag22aa`）零违规，`incomplete` 单独成表 |

### 3. 把门禁接进本项目的参数表

| 门禁 | 命令 / 工具 | 阈值与参数 | 覆盖 `DESIGN.md` 的哪一条 |
|---|---|---|---|
| 反 slop（确定性） | `npx impeccable detect <dir|url>` | 退出码 `2`=有发现；CI 写 `\|\| test $? -eq 2` | §2.1「组件禁止硬编码单主题色、纯黑底、霓虹、彩虹描边和发光投影」；§2.3「禁用 Inter…禁装饰双语眉题、表情」 |
| 品牌字体豁免 | `npx impeccable ignores add-value overused-font <font> --reason "..."` | 霞鹜文楷 / 思源宋体 / Newsreader / Geist 若被误报则登记 | §2.3 两套字体角色 |
| 真实渲染对比度 | XIAS `run_gate`（WCAG，亮+暗，全状态） | 正文 ≥ 7.0:1；辅助/强调 ≥ 4.5:1；焦点/边界/滑块/滚动条 ≥ 3:1 | §2.2 全部阈值 |
| 令牌按意图 | XIAS `token-by-intent` 门禁 | 破坏性操作必须是危险色（`#B43D2C` / `#E68A82`） | §2.2 双极性语义表 |
| 无横向溢出 | XIAS responsive 门禁 | 280px 起不得横向溢出；本项目另加 **1024×720 与 200% 缩放** | §2.3「以 1024×720 和更窄分屏、200% 缩放检验末项可达」 |
| 减少动态 | XIAS reduced-motion 门禁 + Playwright `set-reduced-motion reduce` | 减动时取消位移与缩放，只留 ≤100ms 淡入或立即呈现 | §6.3 |
| 静止 0 FPS | **本项目自建**（`motion_frame_requests` 增量 + 实际重绘 + 子视图连续帧） | 转场结束、无输入后连续观察 **10 秒**三项均为 **0** | §6.3（**XIAS/Impeccable 都不测这个**） |
| a11y 规则 | `@axe-core/playwright` | 启用 `wcag2a, wcag2aa, wcag21aa, wcag22aa`；遍历所有 iframe；`incomplete` 单独列出 | §2.2、§7.2「键盘与辅助功能」 |
| 点击目标 | chrome-devtools `a11y-debugging` 的 tap-target 片段 | web.dev 建议 **48×48px**；本项目桌面 **≥32×32**、触控 **≥44×44** | §2.3（**冲突，见「矛盾与缺口」**） |
| 视觉基线 | Playwright `toHaveScreenshot` | `animations:'disabled'`、`caret:'hide'`、`threshold: 0.15`、`maxDiffPixelRatio: 0.002`；只在固定环境生成基线；`--update-snapshots` 只在专门 PR | 06 报告 §3；本项目**尚未接入** |

### 4. 一段可直接放进项目 `AGENTS.md` 的「技能与门禁使用契约」

```markdown
## 设计技能与门禁（必须服从 DESIGN.md v2.3）

1. DESIGN.md 是唯一规格。任何 skill / MCP 的输出都是候选，不是规格。
2. 调用 `/skill:frontend-design` 前必须声明：九套微光空间的 paper/ink 关系、
   两套字体角色、140–200ms + cubic-bezier(0.22,1,0.36,1) 动效曲线是既定品牌识别，
   不得作为「AI 默认痕迹」被替换。
3. 禁止在产品代码中使用：transitions.dev 的 transitions-ui-generation（骨架/点阵生成效果）、
   任何呼吸式骨架、任何持续指针追踪、任何 transition: all、任何逐帧改宽高/边距的动画。
4. Impeccable 的 animate / delight / overdrive 命令只能用于一次性探索分支，
   不得进入 web/src 或 crates/。
5. 所有视觉与 a11y 结论必须来自真实渲染（Chrome）或原生窗口（CUA + AX 树），
   不接受「读源码推断通过」。门禁退出码 1 / 2 一律视为未通过。
6. 门禁与 MCP 只在受信任项目启用；不要把 API Key / Token 写进仓库或提交记录。
```

### 5. `.gitignore` 追加（若采用 Impeccable）

按其 README 给出的段落原样加入（保留应入库的 `config.json / live/config.json / design.json / design-full.md / surfaces/*.md / critique/ignore.md / audit/ignore.md`）：

```gitignore
**/.impeccable/config.local.json
**/.impeccable/hook.cache.json
**/.impeccable/hook.pending.json
**/.impeccable/*.png
**/.impeccable/review/
**/.impeccable/questions/
**/.impeccable/live/server.json
**/.impeccable/live/sessions/
**/.impeccable/live/previews/
**/.impeccable/live/annotations/
**/.impeccable/live/cache/
**/.impeccable/live/*.png
```

同时把 `target/impeccable-rules.txt`、`target/mcp-playwright/`、门禁报告与 diff 图放进 `target/`（不入库）。

---

## 立即安装清单

> 价值评分 1–5（5 = 直接提升本项目当前 Pi 的设计/交互产出或验证能力）。风险 = 供应链 / 隐私 / 许可 / 维护。

| 名称 | 类型 | 许可证 | 安装命令 | 验证方式 | 价值 | 风险 |
|---|---|---|---|---|:---:|---|
| `chrome-devtools-mcp@1.17.0`（升级） | MCP · 本地 stdio | BSD-3-Clause | `npm i -g chrome-devtools-mcp@1.17.0`；配置改版本号 | `pi-mcp-adapter doctor` → `chrome-devtools: ok`；`/reload` | 5 | 低（provenance + OIDC；**但 `allowScripts.puppeteer: true`**，需记账） |
| chrome-devtools 随包 8 个 Skills（尤其 `a11y-debugging`） | Skill | 随包（BSD-3-Clause 仓库） | `cp -R "$(npm root -g)/chrome-devtools-mcp/skills/<name>" ~/.agents/skills/` | `/skill:a11y-debugging` 可加载；`take_snapshot` 返回 AX 树 | 5 | 低（本地文件；**每次升级需重拷**） |
| `pbakaus/impeccable` | Skill + CLI + hook | Apache-2.0 | `npx impeccable install --providers=pi --scope=global` | `npx impeccable detect --list-rules`；`detect web/src` 退出码 2/1 语义 | 5 | 中（**首次会下载引擎二进制到 `~/.impeccable/bin/`**；hooks 在模型审批外运行；默认有遥测 → 必须 `telemetry off`） |
| `plugin87/ux-ui-agent-skills@3.1.1` 的 MCP（6 工具门禁） | MCP · 本地 stdio | MIT | 配置 `npx -y --package=ux-ui-agent-skills@3.1.1 ux-ui-mcp` | `mcp({ search: "gate" })` → `list_gates` 返回 52 项；`run_gate` 退出码 0/1/2 | 5 | 中（需 Node 20+ **与 Python 3** 与 Chrome；无浏览器时 34 项报 `REQUIRED, FAILING`；门禁效果为作者自测） |
| `vercel-labs/agent-skills` → `web-design-guidelines` | Skill | **待核实**（仓库级 license 为 null） | `npx skills@1.11.0 add vercel-labs/agent-skills --skill web-design-guidelines -a pi -g -y --copy` | `/skill:web-design-guidelines web/src/reader.css` 输出 `file:line`，**零网络请求** | 4 | 低（规则本地打包 + 上游 commit 与 SHA-256 钉住；许可需核） |
| `@playwright/mcp@0.0.88`（升级） | MCP · 本地 stdio | Apache-2.0 | 配置改版本号 + 加 `--snapshot-boxes --no-webmcp --redact-url-params …` | `doctor` → `playwright: ok`；快照含 `[box=…]` | 4 | 低（provenance + OIDC；无 install 脚本；默认 localhost-only） |
| `@axe-core/playwright@4.14.1` | devDependency | MPL-2.0 | `cd web && npm i -D @axe-core/playwright@4.14.1` | `npx playwright test tests/a11y.spec.ts` 四标签零违规 | 4 | 低（Deque 官方 + OIDC；MPL-2.0 弱 copyleft，仅 dev 使用） |
| `Jakubantalik/transitions.dev`（**仅免费 CSS 片段**） | Skill + CLI | **自定义条款**（GitHub 标 NOASSERTION；工具链 MIT） | `npx transitions-dev add --free` | 每个片段含 `:root` 变量 + `t-*` 类 + `prefers-reduced-motion` 守卫 | 3 | 中（许可需法务确认「不得作为竞争性转场库再分发」；**Pro 需浏览器登录、Refine 会注入 `<script>` → 禁用**） |
| `oil-oil/oil-ui` → `oil-motion-effect` | Skill | MIT | `npx skills@1.11.0 add oil-oil/oil-ui --full-depth --skill oil-motion-effect -a pi -g -y --copy` | `motion_check.mjs` 输出样板转场清单 + 逐帧联络表 | 3 | 低（每 10 分钟最多一次版本检查、不上传项目；`OIL_NO_UPDATE_CHECK=1` 可关） |
| `@upstash/context7-mcp`（远程） | MCP · 远程 HTTP | MIT | 在 `mcp-adapter.json` 加 `{"url":"https://mcp.context7.com/mcp","headers":{"Authorization":"Bearer ${CONTEXT7_API_KEY}"}}` | `mcp({ search: "context7" })` → `resolve-library-id` / `query-docs` | 3 | 中（需免费 API Key；文档为社区贡献、不保证准确；**本次 npm 元数据未见 provenance，待核实**；后端私有） |
| `playwright-cli`（CLI + Skills） | CLI + Skill | Apache-2.0 | `npm i -g @playwright/cli@latest` + `playwright-cli install --skills=agents`（**注意 `--skills` 默认是 `claude`**） | `playwright-cli set-reduced-motion reduce && playwright-cli snapshot --boxes` | 4 | 低（微软官方；比 MCP 更省 token，官方推荐 coding agent 用它） |
| Figma 远程 MCP（**仅在有账号时**） | MCP · 远程 OAuth | 商业服务 | `mcp({ action: "install", url: "https://mcp.figma.com/mcp" })` | `whoami` 返回邮箱/计划/席位 | 2 | 中（Starter/View 每月仅 20 次读调用；`generate_image` 等耗 AI credits；Pi 不在官方客户端目录） |

---

## 不推荐清单

| 名称 | 类型 / 许可 | 不推荐理由 |
|---|---|---|
| **v0 MCP**（`https://v0.app/api/mcp`） | 远程 MCP · 商业 | 面向「生成并部署 React 应用」，与本项目栈不符；`chats.deploy` 可一键部署到 Vercel；`import-claude-design-from-url` **把 HTML 上传到公开 Vercel Blob**。与「本地优先 + 隐私锁 + 密钥只存本机」正面冲突 |
| **21st MCP / `@21st-dev/magic`** | 远程 MCP · ISC | 组件目录与付费代码检索面向 React/Tailwind；`generate`/`iterate_generation` 需账号启用 AI（云端生成、可能付费）；旧 Magic key 已全部重置，旧配置会误导 |
| **`axe-mcp-server@1.10.0`（Deque）** | 本地 Docker · **专有许可** | README 明写需要 Docker + **付费 Axe DevTools for Web 订阅** + API Key；仅 2 个工具。`@axe-core/playwright`（MPL-2.0）已覆盖同一需求 |
| **Storybook MCP**（`@storybook/mcp` / `@storybook/addon-mcp` 11.0.7） | 库 + dev server HTTP 端点 · MIT | `@storybook/mcp` **无 bin、无进程、无 CLI**，只注册 3 个「读组件清单」工具；真实端点需运行 `storybook dev`。本项目没有 Storybook 与 manifests，价值 1/5 |
| **Superdesign**（`@superdesign/cli@0.14.0`） | CLI + 平台 · MIT | 需平台登录；同厂 `@superdesign/loopbase@0.2.0` 为 **AGPL-3.0-only**；对原生 GPUI 无产出 |
| **所有云端视觉回归 MCP**（Snapvisor / UI Verify / TestivAI / The Pixel House / snapdiff-mcp） | 远程 MCP · 商业 | 全部需账号或 API Key；**会把页面数据（含书稿正文）上传**，与本地优先/隐私锁冲突（06 已限定「只用合成书稿与测试字体」）；本地 `toHaveScreenshot` 已足够 |
| **所有图像生成 MCP**（imageforge-mcp / @pixfaro/mcp / @image-mcp/cli / apick / @reaatech/media-pipeline-mcp-* / @juanmicrosoft/image-gen-mcp） | 本地或远程 · 多数 MIT | 全部需外部 Key 或云账号；多为个人维护者、下载量极低（几十到几千/月）；本项目已有离线排版封面方案（书脊 + 首字），零版权风险 |
| **设计令牌 MCP**（tokensmith / toki / strake / design-system-mcp / brand-mcp-server / design-token-bridge-mcp） | 本地或远程 · 许可待核实 | 理念可取（让代理查令牌而不是猜 hex），但实现均为个人/小团队项目；本项目只需 Rust 常量 + CSS 变量两个输出，**Style Dictionary 直连即可**；「代理自查令牌」用 XIAS 的 `get_tokens` / `token-by-intent` 门禁实现更稳 |
| **`vercel-labs/agent-skills` → `writing-guidelines`** | Skill | SKILL.md 要求**每次评审都从网络拉取规则**（可变指令注入面）；与本地优先/离线评审冲突。`web-design-guidelines` 是同仓库里的本地打包版本，用它 |
| **`anthropics/skills` → `web-artifacts-builder`** | Skill · Apache-2.0 | React 18 + Vite + Parcel + Tailwind + shadcn 的单文件 HTML 打包器；本项目 WebView 是原生 TS + DOM，无产出 |
| **`anthropics/skills` → `webapp-testing`** | Skill · Apache-2.0 | 需要另装 Python Playwright；与已有 `web/tests/reader.spec.ts`（Playwright 1.65.1，38 项）功能重叠 |
| **Google Stitch MCP / Skills** | MCP/Skill · 需 Key 或 OAuth | 07 已判定：需 API Key 或 gcloud ADC，配额与支持不透明，非 Google 官方支持产品；本轮无新证据改变该结论 |
| **Excalidraw MCP App / Onlook / Penpot MCP** | 远程或桌面 | 07 已判定：Pi 不渲染 MCP Apps；Onlook 的本地 MCP 只写同机 Mac；Penpot 偏重且需视觉模型与 PNA 授权 |
| **`@modelcontextprotocol/server-memory` / `server-sequential-thinking`** | 本地 stdio | 本机已有 `magpie-memory`（doctor ok, 4 tools）；设计评审的价值来自真实截图与门禁，不是推理脚手架。**若将来要装：两者 `engines.node >= 24`，且官方 README 明示这些是参考实现、非生产就绪** |
| **`ui-ux-pro-max` 用于生成设计系统** | Skill · MIT | 07 已实测：输出的是「Hero + Testimonials + CTA」营销落地页建议。**保留为检查单**，但不得用于本项目的设计系统生成 |
| **`transitions.dev` 的 `transitions-ui-generation` 与 Refine** | Skill / CLI | 前者是「UI 正在被代理生成」的点阵/骨架效果，与 `DESIGN.md` §6.3「静止态严格 0 FPS、禁止呼吸式骨架」直接冲突；后者往运行中的应用注入 `<script>` 并起本地 relay |

---

## 与现有实现的差距

对照 `docs/research/README.md`（2026-12-17）、`docs/research/07-skills-and-mcp.md`、`DESIGN.md` v2.3 与本机配置：

### 1. 本机 MCP 配置（`%USERPROFILE%\.pi\agent\mcp-adapter.json`，已读取）

| 项 | 现状 | 差距 | 依据 |
|---|---|---|---|
| `@playwright/mcp` | `0.0.87` | 最新 `0.0.88`（依赖 `playwright@1.67.0-alpha-2026-12-17`） | B1 |
| `chrome-devtools-mcp` | `1.16.0` | 最新 `1.17.0`；**1.17.0 随包 8 个 Skills 本机一个都没装** | B2 |
| 主机白名单 | 未设 `--allowed-hosts`（走默认） | 默认已足够安全，但**未写入显式值**，未来有人加 `*` 不会被发现 | B1 |
| `file://` | 未设 `--allow-unrestricted-file-access` | ✅ 正确（默认禁止）。需确认没有测试用 `file://` 打开 `web/dist` | B1 |
| 快照几何 | 未开 `--snapshot-boxes` | 缺：`DESIGN.md` 的几何约束（抽屉 356px、正文 ≥600px、纸条与正文交集为空）无法从快照断言 | B1、§3.2/§4.2 |
| 页面注册工具 | 未开 `--no-webmcp` | 缺：页面 WebMCP 工具是**不可信输入** | B1/B3 |
| URL 脱敏 | 未设 `--redact-url-params` | 缺：与 §2.3「禁止回显令牌」不齐 | B1 |
| 输出上限 | 未设 `--output-max-size` | 缺：长时间会话会堆积截图 | B1 |
| 遥测 | 已关 `--no-usage-statistics --no-performance-crux` | ✅ 正确；**缺 `CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS=1`**（仍有 npm 更新检查） | B2 |
| adapter 设置 | 无 `settings` / `approveTools` / `lifecycle` / `directTools` | 缺：门禁类服务器需要 `lazy-keep-alive`；风险工具需要 `approveTools` | B13 |
| 设计门禁 | 无 | 缺：XIAS 6 工具 MCP、Impeccable `detect` 都不在链路上 | A7、B13 |
| 检索 | 无 Context7 / Exa / Tavily | 缺：查 epub.js / Playwright / GPUI API 时仍靠模型记忆 | B9 |

### 2. Skills（`~/.agents/skills/`，按 README 记为 7 个 ui-ux-pro-max + frontend-design）

| 项 | 现状 | 差距 |
|---|---|---|
| `frontend-design` | 已装 | ✅ 但**未在项目 `AGENTS.md` 里钉住「九套空间是品牌识别」** → 见 A2 的冲突 |
| `ui-ux-pro-max` 系列 7 个 | 已装 | 07 已实测其输出偏营销落地页；**本轮无新证据改变**。建议在 `AGENTS.md` 明确「只当检查单」 |
| `gemini-frontend-design` / `taste-design` | 原有全局技能 | 07 已记录；本轮未新增证据 |
| chrome-devtools 8 Skills | **未装** | 缺，尤其 `a11y-debugging`（Lighthouse + AX 树 + 焦点追踪 + tap target + 对比度片段） |
| Impeccable | **未装** | 缺：63 条确定性 slop 规则、`detect` CLI、Pi 原生支持 |
| `web-design-guidelines` | **未装** | 缺：纯本地、输出 `file:line` 的 UI 规范评审 |
| `oil-motion-effect` | **未装** | 缺：唯一直接对应「动效检查」的开源工具（`motion_check.mjs`） |
| transitions.dev | **未装** | 缺：可复制的动效语汇（但需强约束，见「不推荐」中的部分能力） |
| 遥测 | 未记录是否设 `DISABLE_TELEMETRY` | **缺口**：README 明确 `skills` 默认发送遥测与 security-audit 请求 |

### 3. 设计工程工作流（对照 06 报告与 README §3）

| 06 报告的建议 | 现状 | 本轮可加速的方式 |
|---|---|---|
| 令牌单一真源（`design/tokens/glow.tokens.json` → CSS/Rust） | **未落地**（README 明写「尚未建立」） | 仍用 Style Dictionary；**不要**引入设计令牌 MCP。XIAS 的 `get_tokens` / `token-by-intent` 可作代理侧守卫 |
| WebView 交互用 Playwright DOM/CSS/几何/ARIA 断言 | **已落地**（38 项通过，含跨章分页回归） | 加 `--snapshot-boxes` + `@axe-core/playwright` 四标签 |
| 截图基线（`toHaveScreenshot` / Chromatic） | **未接入**（README 明写） | 本轮结论：**不要**接云端 Chromatic/Percy/视觉回归 MCP；先在固定环境做 15–20 张本地 smoke |
| 原生 GPUI 用真实窗口 CUA + AccessKit 树验收 | **已落地** | Impeccable/XIAS **都不能**覆盖 GPUI（detector/live/hook 是 web-only；XIAS 门禁只测渲染 HTML）→ 原生层仍必须靠 CUA + AX 树 |
| 样张验证（书摘卡/票根 PNG） | 本轮手工检查，**未建立入库黄金 PNG** | 同上，先本地固定环境基线 |
| 对比度与可访问性（7:1 / 4.5:1 / 3:1） | 有公式与单测 | XIAS 的**真实渲染**对比度门禁能覆盖 `DESIGN.md` §2.2 强调的「对暖光、透明层、墨痕、悬停、禁用提示与退让后的最终合成色逐一验」——**这是当前令牌级公式检查的盲区** |
| 静止态 0 FPS 预算 | 有原生探针与验收方法 | **无任何外部工具能替代**；Impeccable/XIAS 都不测帧率。保持自建 |

### 4. 与 `DESIGN.md` v2.3 的具体冲突点（必须写进 `AGENTS.md`）

| `DESIGN.md` 条款 | 与候选工具的冲突 | 处置 |
|---|---|---|
| §6.3「一般转场 140–200ms、`cubic-bezier(0.22,1,0.36,1)`，只动位移、透明度与裁切，禁止逐帧改变宽高、边距或 `transition: all`」 | transitions.dev 片段是「可复制的通用转场」，其参数需逐一映射到我们的曲线与时长；`transitions-ui-generation` 是骨架/点阵生成效果 | 只把片段当**语汇参考**；任何采纳都必须改写为 140–200ms + 指定曲线 + 只动 transform/opacity/clip-path |
| §6.3「静止态严格 0 FPS…禁止持续指针追踪、装饰光标、呼吸式骨架或无条件自调度」 | transitions.dev `transitions-ui-generation`、Impeccable `animate`/`delight`/`overdrive`、任何「UI 正在生成」效果 | **产品代码禁用**；仅允许在一次性探索分支或演示截图里用 |
| §2.3「桌面命中区 ≥ 32×32px，触控 ≥ 44×44px」 | chrome-devtools `a11y-debugging` 按 web.dev 要求 **48×48px** | 在评审清单里显式记录「桌面 32×32 是本产品下限，48×48 仅适用触控」；或把桌面命中区提到 48×48（会改变 §3.2 的 44/84px 滞回手感，需设计评审） |
| §2.3「禁用 Inter、SimSun、Times New Roman、Georgia、Garamond、Palatino」 | Impeccable 有 `overused-font` 规则（会拦 Inter 等） | 方向一致 ✅；但需为霞鹜文楷 / 思源宋体 / Newsreader / Geist 登记 `ignores add-value`，避免误报 |
| §2.1「每套只用一个功能强调色，HSL 饱和度 < 80%…禁止霓虹、彩虹描边和发光投影」 | Impeccable 63 条 slop 规则、XIAS `slop tells` / `taste audit` | 方向一致 ✅，可直接作为门禁 |
| §2.2「正文 ≥ 7.0:1（AAA）…对最终合成色逐一验」 | XIAS 的 real-render / state-aware WCAG 门禁 | **互补**：用 XIAS 补上「最终合成色」这一层 |
| §2.3「强制颜色用系统画布、文字、高亮和真实边框」「以 1024×720 和更窄分屏、200% 缩放检验末项可达」 | XIAS responsive 门禁覆盖 280–951px；Playwright CLI 有 `set-forced-colors` / `set-contrast` | 需**自建** 1024×720 + 200% 缩放用例；强制颜色用 Playwright CLI 仿真 |
| §1.1「书房、手账、导航、设置、所有原生抽屉和纸签只用 Rust GPUI…禁止 HTML、CSS、Shader、WebGL」 | 几乎所有 2026 设计技能与 MCP 的产出都是 HTML/CSS | **所有技能输出必须人工翻译为 GPUI**；不要把任何 HTML 组件直接搬进原生面 |

---

## 矛盾与缺口

### 矛盾（记录不消解）

1. **「暖纸面 + 衬线」是品牌识别还是 AI 痕迹？** `frontend-design` 的 SKILL.md 把「near #F4F1EA 暖奶油底 + 高对比衬线标题 + 陶土色强调（near #D97757）」列为最常见的 AI 生成痕迹之一（[来源](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)）；而 `DESIGN.md` §2.1 的九套空间（如 `paper` 的 `#FFFCF6` / `#2E2B27` / `#8A5E3B`）正是这一类。同一份 SKILL.md 也说「当 brief 钉死了视觉方向时，严格照 brief 执行，brief 的话永远优先」。**处置：不消解，改为在 `AGENTS.md` 里显式声明「这是既定品牌识别」，并禁止技能擅自替换 paper/ink 关系与字体角色。**
2. **点击目标尺寸**：`DESIGN.md` §2.3 桌面 ≥32×32px、触控 ≥44×44px；web.dev（经 chrome-devtools `a11y-debugging` 引用）要求 ≥48×48px 且有间距；XIAS 的 target-size 门禁引用 WCAG 2.5.8 的 **24×24** 最小值。三套数字都存在且都「有出处」。**处置：把三者写进同一张评审表，明确哪个是本产品的放行线。**
3. **`skills` CLI 的安全姿态自相矛盾**：它会**主动发起 security-audit 请求**（对确认公开的 GitHub 仓库），同时又做了防 `.gitmodules` 跨主机凭据外泄的保护。**处置：一律 `DISABLE_TELEMETRY=1`。**
4. **`@upstash/context7-mcp@4.9.14` 的 provenance 与其他候选不一致**：本次抓取的 npm 元数据中，`skills`、`@playwright/mcp`、`chrome-devtools-mcp`、`exa-mcp-server`、`@modelcontextprotocol/server-memory`、`server-sequential-thinking` 均带 `attestations.provenance`；`@upstash/context7-mcp` 的 `dist` 对象中**未见该字段**。**这可能只是发布方式差异，也可能是真实差异 → 标注「待核实」，不要据此断定其不安全。**
5. **同一仓库内两种相反的供应链策略**：`web-design-guidelines`（规则本地打包 + 钉 commit + SHA-256 + 明确禁止联网）vs `writing-guidelines`（每次评审从网络拉最新规则）。**处置：只用前者。**
6. **XIAS 的「52/52」与「不能证明品味」**：其 README 自述 4 个植入 14 个缺陷的页面**通过全部 52 个门禁**；同时又说 `/critique` 才是评审。**处置：门禁只当「不破坏高级感」的防退化线，不当审美证明。**
7. **Storybook 官方 MCP 的形态与「MCP 服务器」的直觉不符**：`@storybook/mcp` 无 bin、无进程、无 CLI，只能被别人的 MCP 服务器注册；`@storybook/addon-mcp` 才给出 `/mcp` 端点但需要 `storybook dev`。**处置：不要按「`npx @storybook/mcp`」的方式安装。**
8. **`@21st-dev/magic` 的存在本身是兼容性陷阱**：它现在只是一个 stdio 代理，旧配置仍「能用」但已指向统一 21st MCP，且旧 API Key 全部失效。**处置：删除该条目，不要「修好它」。**

### 缺口（本轮未能核实）

1. **未实测**：Impeccable 在 Pi 上的 design hook 是否真的被 Pi 正确触发（Pi 在 `skills` CLI 兼容矩阵里 **Hooks ❌**，但 Impeccable README 明确把 Pi 列入 hook 支持名单 —— **两处证据直接冲突，未解决**）。
2. **未实测**：XIAS 的门禁在 Windows 上能否找到 `python3`（README 只说「Python 3」）；Windows 上通常只有 `python`。**待核实。**
3. **未实测**：XIAS 的 52 个门禁对 `epub.js` 的 **iframe 内正文**如何处理（`@axe-core/playwright` 明确会注入所有 frame；XIAS 门禁是否遍历 iframe 未在 README 中说明）。**这是本项目最关键的适配问题。**
4. **未实测**：Playwright CLI / MCP 通过 `--cdp` 附加到应用内 **WebView2** 的可行性（07 标为推断，本轮仍无实机证据）。
5. **未核实**：`vercel-labs/agent-skills` 各技能的具体许可（仓库级 `license: null`）。
6. **未核实**：transitions.dev 的 18 个片段中，哪些会动画 `width/height/margin`（与 §6.3「禁止逐帧改变宽高、边距」冲突）。**必须逐片段 `grep` 后再决定采纳。**
7. **未核实**：Figma MCP 的 `code-to-canvas` 对「localhost + 无登录态 + 含 iframe 的 EPUB 阅读面」的实际效果；以及 Pi 通过 adapter 的 OAuth 能否连上 `https://mcp.figma.com/mcp`（Pi 不在 Figma 官方客户端目录）。
8. **未核实**：Context7 的 Pi 路径（`npx ctx7 setup --pi`）在本机「内置 MCP 已被 adapter 关闭」的前提下会写坏什么；本报告建议手工配置，但未实机验证。
9. **未做独立评测**：本轮所有「门禁数量 / 规则数量 / 效果」均来自各项目自述（Impeccable 63 条、XIAS 52 项、oil-ui 自评对比），**没有独立第三方基准**。不能把自述当实测结论。
10. **未覆盖**：`source_check` 二次引文复核因检索限流未执行；本报告证据来自直接抓取的官方页面 / GitHub API / npm registry 元数据。

---

## 来源清单

### 保留（一手 / 官方，直接支撑结论）

**Skills 生态**
- [anthropics/skills 仓库元数据（GitHub API）](https://api.github.com/repos/anthropics/skills) — star、pushed_at、仓库级 license 为 null
- [anthropics/skills /contents/skills（GitHub API）](https://api.github.com/repos/anthropics/skills/contents/skills) — 21 个技能目录的权威清单
- [skills/frontend-design/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md) — 5 类 AI 痕迹（含暖奶油+陶土色）、行长 <80、减法纪律
- [skills/frontend-design/LICENSE.txt](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/LICENSE.txt) — Apache-2.0 全文
- [skills/webapp-testing/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/webapp-testing/SKILL.md) — Python Playwright + `with_server.py`
- [skills/web-artifacts-builder/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/web-artifacts-builder/SKILL.md) — React+Vite+Parcel+Tailwind+shadcn 单文件打包
- [skills/theme-factory/SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/theme-factory/SKILL.md) — 10 套预设主题
- [vercel-labs/skills README](https://raw.githubusercontent.com/vercel-labs/skills/main/README.md) — 命令面、lockfile v2 哈希算法、遥测开关
- [vercel-labs/skills docs/agents.md](https://raw.githubusercontent.com/vercel-labs/skills/main/docs/agents.md) — Pi 的 `--agent pi`、`.agents/skills/`、兼容矩阵（Hooks ❌）
- [vercel-labs/skills docs/troubleshooting.md](https://raw.githubusercontent.com/vercel-labs/skills/main/docs/troubleshooting.md) — 遥测与 security-audit、子模块跨主机保护
- [npm: skills/latest](https://registry.npmjs.org/skills/latest) — 1.11.0、Node ≥22.20、MIT、provenance
- [Pi skills 文档](https://raw.githubusercontent.com/earendil-works/pi/main/packages/coding-agent/docs/skills.md) — name/description 上限、`allowed-tools` 被忽略、冲突与加载规则
- [vercel-labs/agent-skills 仓库元数据](https://api.github.com/repos/vercel-labs/agent-skills) — 36,060★、创建/推送时间、license null
- [vercel-labs/agent-skills /contents/skills](https://api.github.com/repos/vercel-labs/agent-skills/contents/skills) — 9 个技能
- [web-design-guidelines/SKILL.md](https://raw.githubusercontent.com/vercel-labs/agent-skills/main/skills/web-design-guidelines/SKILL.md) — 本地打包 + 钉 commit + SHA-256 + 禁止联网
- [writing-guidelines/SKILL.md](https://raw.githubusercontent.com/vercel-labs/agent-skills/main/skills/writing-guidelines/SKILL.md) — 每次评审联网拉规则（不推荐依据）
- [pbakaus/impeccable README](https://raw.githubusercontent.com/pbakaus/impeccable/main/README.md) — 24 命令、63 规则、Pi 支持、detect CLI、退出码、遥测、引擎二进制、hooks 审批外运行
- [plugin87/ux-ui-agent-skills README](https://raw.githubusercontent.com/plugin87/ux-ui-agent-skills/main/README.md) — v3.1.1、26 技能、52 门禁（34 开浏览器）、6 工具 MCP、退出码 0/1/2、guidance-only 陷阱、诚实边界
- [Jakubantalik/transitions.dev README](https://raw.githubusercontent.com/Jakubantalik/transitions.dev/main/README.md) — 18 转场、`:root`+`t-*`+reduced-motion 守卫、CLI/技能/Refine、许可条款
- [oil-oil/oil-ui README](https://raw.githubusercontent.com/oil-oil/oil-ui/main/README.md) — 三方向「最多共享一项」、`oil-motion-effect`/`motion_check.mjs`、运行环境、版本检查、Pro 边界
- [ui.shadcn.com/docs/skills](https://ui.shadcn.com/docs/skills) — 官方 shadcn Skill 与激活条件
- [ui.shadcn.com/docs/mcp](https://ui.shadcn.com/docs/mcp) — shadcn MCP、多 registry、私有源认证
- [GitHub 搜索 API：agent skills design ui（按 star）](https://api.github.com/search/repositories?q=agent+skills+design+ui&sort=stars&order=desc&per_page=20) — 2026 新仓库的 star / 创建时间 / 许可快照
- [GitHub 搜索 API：impeccable skill design agent](https://api.github.com/search/repositories?q=impeccable+skill+design+agent&sort=stars&order=desc&per_page=8) — 生态噪声与二次打包情况

**MCP**
- [npm: @playwright/mcp/latest](https://registry.npmjs.org/@playwright%2Fmcp/latest) — 0.0.88、Apache-2.0、provenance、无 install 脚本、playwright 1.67.0-alpha
- [microsoft/playwright-mcp README](https://raw.githubusercontent.com/microsoft/playwright-mcp/main/README.md) — CLI vs MCP 立场、全部参数（`--allowed-hosts`、`--snapshot-boxes`、`--no-webmcp`、`--redact-url-params`…）
- [npm: chrome-devtools-mcp/latest](https://registry.npmjs.org/chrome-devtools-mcp/latest) — 1.17.0、BSD-3-Clause、Node 引擎、`allowScripts.puppeteer: true`、provenance
- [ChromeDevTools/chrome-devtools-mcp README](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/README.md) — 8 个 Skills、手动安装路径、遥测与 CrUX 开关、更新检查
- [chrome-devtools-mcp /contents/skills](https://api.github.com/repos/ChromeDevTools/chrome-devtools-mcp/contents/skills) — 8 个技能目录
- [skills/a11y-debugging/SKILL.md](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/skills/a11y-debugging/SKILL.md) — Lighthouse+AX 树+焦点追踪+tap target 48×48+对比度片段
- [docs/slim-tool-reference.md](https://raw.githubusercontent.com/ChromeDevTools/chrome-devtools-mcp/main/docs/slim-tool-reference.md) — `--slim` 仅 3 个工具
- [microsoft/playwright-cli README](https://raw.githubusercontent.com/microsoft/playwright-cli/main/README.md) — `--skills=agents`、会话与仪表盘、减少动态/强制颜色/对比度仿真、录屏标注、快照增量 diff、WebMCP 不可信警告
- [npm 搜索：storybook mcp](https://registry.npmjs.org/-/v1/search?text=storybook%20mcp&size=15) — `@storybook/mcp` / `@storybook/addon-mcp` 11.0.7、MIT、下载量
- [@storybook/mcp README](https://raw.githubusercontent.com/storybookjs/storybook/next/code/lib/mcp/README.md) — 库形态、3 个工具、manifests 要求、Node 22.12+、不能与官方 SDK 组合
- [@storybook/addon-mcp README](https://raw.githubusercontent.com/storybookjs/storybook/next/code/addons/mcp/README.md) — `/mcp` 端点与 `options.endpoint`
- [npm 搜索：axe accessibility mcp](https://registry.npmjs.org/-/v1/search?text=axe%20accessibility%20mcp&size=15) — `axe-mcp-server@1.10.0` 许可字段、`@axe-core/playwright@4.14.1` MPL-2.0
- [dequelabs/axe-mcp-server-public README](https://raw.githubusercontent.com/dequelabs/axe-mcp-server-public/main/README.md) — Docker + 付费订阅 + API Key、专有许可、2 个工具
- [Figma MCP 概览](https://developers.figma.com/docs/figma-mcp-server/) — 远程/桌面、写回画布、code-to-canvas、Figma Specs、客户端支持表（无 Pi）
- [Figma MCP 配额与权限](https://developers.figma.com/docs/figma-mcp-server/rate-limits-access/) — 席位/计划配额表、豁免工具、AI credits 工具
- [21st-dev/magic-mcp README](https://raw.githubusercontent.com/21st-dev/magic-mcp/main/README.md) — 统一 21st MCP、兼容代理、旧 key 重置、工具名迁移、AI 开关
- [Use v0 from an MCP Client](https://www.v0.build/docs/api/v2/guides/mcp-server) — `https://v0.app/api/mcp`、仅 OAuth、API v2 对齐与两个例外、`import-claude-design-from-url` 上传公开 Blob
- [Integrate v0 with AI Agents](https://www.v0.build/docs/api/v2/guides/integrating-v0-into-agents) — MCP/AI SDK/CLI 三种接法与认证方式
- [modelcontextprotocol/servers README](https://raw.githubusercontent.com/modelcontextprotocol/servers/main/README.md) — 参考服务器现状与归档清单、许可、传输、Windows `cmd /c`、官方 Registry、规范 2026-07-28
- [npm: @modelcontextprotocol/server-memory/latest](https://registry.npmjs.org/@modelcontextprotocol%2Fserver-memory/latest) — 2.2.3、Node ≥24、provenance
- [npm: @modelcontextprotocol/server-sequential-thinking/latest](https://registry.npmjs.org/@modelcontextprotocol%2Fserver-sequential-thinking/latest) — 2.2.1、Node ≥24、provenance
- [npm: exa-mcp-server/latest](https://registry.npmjs.org/exa-mcp-server/latest) — 3.5.2、MIT、provenance
- [npm 搜索：tavily mcp](https://registry.npmjs.org/-/v1/search?text=tavily%20mcp&size=5) — `tavily-mcp@0.2.22` MIT
- [npm: @upstash/context7-mcp/latest](https://registry.npmjs.org/@upstash/context7-mcp/latest) — 4.9.14、MIT、Node ≥20.18.1、依赖清单、provenance 缺失（待核实）
- [Context7 README](https://github.com/upstash/context7) — `npx ctx7 setup`、CLI+Skills vs MCP、2 个工具、免责声明
- [Context7 Pi 客户端文档](https://raw.githubusercontent.com/upstash/context7/master/docs/clients/pi.mdx) — `--pi` 写入的三处文件、`@upstash/context7-pi` 扩展
- [npm 搜索：superdesign](https://registry.npmjs.org/-/v1/search?text=superdesign&size=8) — `@superdesign/cli@0.14.0` MIT、`@superdesign/loopbase` AGPL-3.0-only
- [npm 搜索：mcp image generation](https://registry.npmjs.org/-/v1/search?text=mcp%20image%20generation&size=15) — 图像生成 MCP 的下载量与维护者快照
- [pi-mcp-adapter README](https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/README.md) — 懒启动、10 分钟空闲、钥匙串 OAuth、`approveTools`/`directTools`/`lifecycle`、`/mcp-adapter setup` 预设、`mcp({action:"install",url})`
- [npm: pi-mcp-adapter/latest](https://registry.npmjs.org/pi-mcp-adapter/latest) — 7.0.1、MIT、依赖（含 `@napi-rs/keyring`）

**视觉回归 / 令牌 MCP（用于「不推荐」判断，证据等级较低）**
- [Snapvisor MCP](https://snapvisor.io/mcp)、[UI Verify MCP](https://uiverify.ai/docs/visual-testing-mcp-server)、[TestivAI MCP](https://testiv.ai/docs/mcp/)、[The Pixel House MCP](https://thepixelhouse.co.uk/docs/mcp) — 云端视觉回归 MCP 的能力与认证要求
- [astuanax/qa-screens](https://github.com/astuanax/qa-screens)、[visual-parity-mcp（npm）](https://www.npmjs.com/package/visual-parity-mcp)、[corralimited/snapdiff-mcp](https://github.com/corralimited/snapdiff-mcp) — 本地/半本地候选
- [jtmchorse/tokensmith](https://github.com/jtmchorse/tokensmith)、[hectorpalmatellez/toki](https://github.com/hectorpalmatellez/toki)、[codysue/strake](https://github.com/codysue/strake)、[pghoshal/design-system-mcp](https://github.com/pghoshal/design-system-mcp)、[ibrahimkhan94/design-system-mcp](https://github.com/ibrahimkhan94/design-system-mcp)、[dimitrovdaniel/brand-mcp-server](https://github.com/dimitrovdaniel/brand-mcp-server)、[northkeellabs/brand-mcp-sample](https://github.com/northkeellabs/brand-mcp-sample)、[design-token-bridge-mcp（npm）](https://www.npmjs.com/package/design-token-bridge-mcp) — 设计令牌 MCP 的两条路线

### 本机文件（只读核对）
- `C:\Users\10741\.pi\agent\mcp-adapter.json` — 三个服务器的精确参数（0.0.87 / 1.16.0 / 遥测开关）
- `E:\reading_light\DESIGN.md`（v2.3，2026-12-13）— 九套空间、语义色、字体纪律、动效预算、0 FPS 契约
- `E:\reading_light\docs\research\README.md`、`07-skills-and-mcp.md`、`06-design-engineering-workflow.md` — 基线与差距对照

### 拒绝 / 降权
- 各类 SEO 博客与「2026 最佳 MCP 榜单」类页面 — 无版本号与可核命令，无法核对
- `skills.sh` / `gitrank.cc` / `devsly.io` / `tessl.io` 的技能聚合页 — 只有安装量与评分摘要，不能作为许可、版本与能力证据
- `sourceweft.com`、`ductileai.com` 等第三方 MCP 目录页 — 二手镜像，工具清单与认证状态不可靠
- `imMamdouhaboammar/unslop-preflight` — 仓库已 archived
- `DevvGwardo/impeccable`、`BlueFenixProductions/impeccable-rails`、`TudeOrangBiasa/design-skill`、`sharadchaturveda-coder/agency-agents-codex` — 二次打包或极低 star，许可与维护承诺不足
- 旧 `penpot/penpot-mcp`（已归档）、旧 `superdesigndev/superdesign`（停维护）— 沿用 07 报告判断
