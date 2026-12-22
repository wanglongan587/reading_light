# R11 · 前端 / 交互 / 视觉设计 Skills 与 MCP：2026-12 增量盘点（面向 pi agent + 微光阅读）

> 检索时间：2026-12-22（以 npm registry 搜索响应 `time` 字段 `2026-12-22T04:05Z` 为准；本机未装时钟探针，日期以此为准）。
> 基线：`docs/research/round2/R08-design-skills-mcp-2026.md` 与 `R08-install-report.md`（2026-12-18）。本报告**只写增量**：新协议、新版本、新出现的仓库、许可与供应链事实、以及能直接落到 `DESIGN.md` v2.4（2026-12-19 就地修订）条文上的规格。旧结论一律不复述。
> 证据类型：**[官方文档]** / **[一手源码]** / **[评测]** / **[社区反馈]** / **[推断]**。
> **检索限制（如实记录）**：`web_search` 的 Exa provider 全程 429 限流（仅 1 个查询返回结果）；GitHub REST API 多次 `API rate limit exceeded`（同 R08 记录的同一出口 IP），仅 2 次搜索成功。因此本轮证据以**直接抓取的官方页面 / raw.githubusercontent / npm registry JSON / 本机只读文件**为主，缺失项标「待核实」。

---

## 摘要（5 条可执行结论）

1. **本轮最重要的新事实不是新工具，而是一个协议和一个安全公告。** MCP 官方扩展 **Skills over MCP（`io.modelcontextprotocol/skills`，SEP-2640 已 Final）** 让服务器直接下发 `SKILL.md`；但 **Pi 与 pi-mcp-adapter 7.0.1 都不在支持矩阵里**（adapter 的 README 与 CHANGELOG 全文无 "skills" 相关条目）。**结论：不要为它改造任何流程**，继续用 `~/.agents/skills/` 本地目录。
2. **pi-mcp-adapter 7.0.1 仍带一个未发布的 Windows 命令注入修复**（CHANGELOG `[Unreleased]`：服务器发来的登录/浏览器链接此前经 `cmd.exe`/PowerShell 打开，`&notepad` 之类片段会被当作命令执行）。本机正是 Windows + adapter。**结论：给 adapter 留一条「有新版立刻升」的看护项，并在升级前禁止让任何 MCP 服务器发登录链接**（本项目当前三个服务器都不需要 OAuth，风险为零但需记账）。
3. **能真正提升本项目的只有一个新 Skill：`gokayfem/shader-skills`（MIT，1,493★）**——它是目前唯一把 WebGL2/GLSL ES 3.00 做成「库 + 打包器 + 检查器 + 帧预算」的技能。但 `DESIGN.md` §1 明写电台雨窗「**不含第三方着色器代码**」，所以**只能用它 的 `check`（查 WebGL1 残留、sine hash、`#version`、缺 `mainImage`）与帧预算方法，禁止把它的 GLSL 库函数拷进 `web/src/radio/`**。
4. **已装的 `ui-ux-pro-max` 本地副本比 R08 记录的新得多，且已经能当「设计令牌导出器」用**：本机 `SKILL.md` 已含 `--tokens dtcg` / `--tokens css`、`--domain gsap` / `--domain icons`、`--rtl`、以及 `--variance/--motion/--density` 三个旋钮。**结论：把它从「营销落地页生成器」升级为「令牌草稿 + UX 语义检索器」，写进 `AGENTS.md`，并明确禁用 `--motion` 产出的 GSAP 片段**（与 §6.3 冲突）。
5. **供应链上出现两个必须写进黑名单的新对象**：`superdesigndev/superdesign-skill`（MIT，但要求 `superdesign login`，且**把当前 UI 的像素级 HTML 复刻上传到它的云端设计代理**）；以及 Figma 社区 MCP 的一批「zero-cost, no API key, unlimited」fork（`@vkhanhqui/figma-mcp-go` 等 4 个包）。两者都与「本地优先 + 密钥只存本机 + 书稿不外发」冲突。

---

## 关键发现

### 1. Skills over MCP 已成正式扩展，但 Pi 侧完全没有支持
- 结论：扩展标识 `io.modelcontextprotocol/skills`，SEP-2640 状态 **Final**；服务器必须同时声明 `resources` 能力与该扩展，并实现 `skills/list` + `skills/get`，文件经 `resources/read` 读取，可选 `resources/directory/read`（`directoryRead: true`）。每个技能条目必须给出**完整文件清单 + 每个文件的 SHA-256 digest 与字节数**；`skills/list`/`skills/get` 结果必须带 `resultType: "complete"`、`ttlMs`、`cacheScope`。宿主必须：只读清单内 URI、逐文件校验 size + digest、逐字段比对 frontmatter、**不得预取文件**、审批绑定「文件 URI + digest 集合」（任一文件变更即撤销审批）、同名技能不得静默互相替换、把技能内容当**不可信输入**、`allowed-tools` 等权限授予必须逐技能显式批准。服务器侧建议上限：**每技能 ≤ 512 文件 / ≤ 16 MiB**。
- 来源：<https://modelcontextprotocol.io/extensions/skills/overview.md>、<https://raw.githubusercontent.com/modelcontextprotocol/ext-skills/main/docs/implementations.md>
- 证据类型：[官方文档] · 置信度：高
- 客户端矩阵（<https://modelcontextprotocol.io/extensions/client-matrix.md>）列了 Claude Code、VS Code Copilot、ChatGPT（Partial）、Cursor、Kiro、OpenCode、Cherry Studio（Partial）等，**没有 Pi**；adapter 的 README（<https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/README.md>）与 CHANGELOG 全文检索 `skills over mcp` / `io.modelcontextprotocol/skills` / `skills/list` **零命中**。
- 已有服务器侧实现（可直接当「别人的技能怎么发」参考）：**Context7 自 `@upstash/context7-mcp` 4.8.0 起通过该扩展下发技能**；GitHub MCP Server 自 v2.2.0 起可选开启；Cloudflare API MCP 下发 `cloudflare/skills`；Remotion 提供 `https://remotion.dev/mcp` 端点。
- **[推断]** 对本项目：这条协议唯一的现实用途是「如果我们将来要把本项目的设计规则发给别的代理/别的机器」，那时应按它的 digest/manifest 规范自建，而不是现在接任何服务器。置信度：中。

### 2. pi-mcp-adapter 7.0.1 的 Windows 安全修复尚未发布
- 结论：CHANGELOG `[Unreleased] → Security` 写明：Windows 上 MCP 服务器发来的登录链接/浏览器链接此前通过 `cmd.exe` 或 PowerShell 打开，链接里 `&notepad`、`$(notepad)` 这类片段会被当命令执行；修复后改走 Windows 默认 URL 处理器或 `BROWSER` 变量，且只允许 `http`/`https`。同一区块还修了 MCP Apps 页面内置的旧 MCP SDK 1.25.2（GHSA-345p-7cg4-v4c7、GHSA-22jm-h49p-29qw）。**7.0.1 发布于 2026-11-03，上述修复在 `[Unreleased]`，即当前最新正式版仍受影响。**
- 来源：<https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/CHANGELOG.md>、<https://registry.npmjs.org/pi-mcp-adapter/latest>
- 证据类型：[一手源码] + [官方文档] · 置信度：高
- 本机现状：三个服务器（magpie-memory 本地 exe、playwright、chrome-devtools）均无 OAuth、无登录链接，**当前不构成可利用路径**；但 `settings.autoAuth` 若被打开、或将来加 Context7/Figma 远程服务器，风险即成立。
- **[推断]** 建议在 `AGENTS.md` 写「未升级 adapter 前，不要给任何需要 OAuth 的 MCP 服务器发登录链接；需要 OAuth 的服务器一律等 adapter 出修复版」。置信度：中高。

### 3. `skills` CLI 已到 1.12.1，且 lockfile v2 哈希算法公开到可自己复算
- 结论：`skills@1.12.1`（2026-12-21 发布，MIT，`engines.node >= 22.20.0`，带 SLSA v1 provenance + GitHub OIDC trusted publisher）。R08 记录的是 1.11.0。README 新增**可复现的内容哈希规范**（`skills-lock.json` v2 的 `computedHash`）：① 收集技能目录内所有文件，跳过 `metadata.json`、`.git`、`__pycache__`、`.pypackages__`，跟随符号链接但跳过断链/环/指向 `.git`/超出范围的；② 路径相对技能目录、`/` 分隔；③ 文本文件（无 NUL 字节）CRLF→LF，二进制不动；④ 按原始 UTF-8 路径字节排序；⑤ 把 `path`、NUL、**归一化后的十进制字节长度**、NUL、文件内容依次喂进同一个 SHA-256；⑥ 小写十六进制。README 给出 3 组测试向量（空目录 `e3b0c442…`；`SKILL.md` = `# hi\n` → `93c36952…`；`SKILL.md`=`a\n` + `docs/b.md`=`b\n` → `b22c4d22…`）。`skills install --frozen-lockfile` 按 **commit** 而非最新 ref 拉取。
- 来源：<https://raw.githubusercontent.com/vercel-labs/skills/main/README.md>、<https://registry.npmjs.org/skills/latest>
- 证据类型：[官方文档] + [一手源码] · 置信度：高
- 遥测口径未变：`DISABLE_TELEMETRY=1` 或 `DO_NOT_TRACK=1` **同时关闭匿名遥测与 security-audit 请求**。1.12.1 新增运行时依赖 `nostics@1.4.0`（vercel-labs，MIT，"Structured diagnostic code library"，作者 Anthony Fu；带 provenance）——**它是诊断码库，不是遥测 SDK**（其 `reporters/fetch` 导出存在但需显式使用）。支持代理数从 R08 记录的清单扩到「OpenCode、Claude Code、Codex、Cursor + 74 more」。
- **[推断]** 这条哈希规范是本轮唯一「零成本、可执行、能防供应链漂移」的门禁：我们可以对 `~/.agents/skills/` 里每个技能复算哈希并与 `.skill-lock.json` 比对。置信度：高（算法与测试向量都是官方原文）。

### 4. `ui-ux-pro-max`：官方仓库/包事实 + 本机副本的实际能力（比 R08 记录的新）
- 结论（仓库与包）：仓库 `nextlevelbuilder/ui-ux-pro-max-skill`，README 徽章指向 `LICENSE`（MIT）；npm 包是 **`ui-ux-pro-max-cli@2.15.0`**（MIT，2026-08-13 发布，月下载约 9.3 万），命令仍是 `uipro`；**旧包 `uipro-cli@2.2.3` 已被官方标注为 stale，不要用**。README 自述规模：194 条行业推理规则、80 个可检索风格（51 active / 29 supplemental / 9 deprecated）、194 套调色板、74 组字体搭配、25 种图表、22 个技术栈、141 条 UX 准则。运行检索脚本**只需 Python 3 标准库，不联网、不装包**。
- 来源：<https://raw.githubusercontent.com/nextlevelbuilder/ui-ux-pro-max-skill/main/README.md>、<https://registry.npmjs.org/-/v1/search?text=ui-ux-pro-max&size=10>
- 证据类型：[一手源码] + [官方文档] · 置信度：高
- **对 Pi 的安装路径（本轮新增的可执行事实）**：`uipro init --ai universal --global` 写入 `~/.agents/skills/`；`uipro init --ai openclaw` 写入 `.agents/skills/`；两者都是 Agent Skills 标准目录，Pi 会自动发现。另有 `uipro init --dry-run`、`uipro update [--global]`、`uipro uninstall`。
- **本机副本事实（只读核对）**：`C:/Users/10741/.pi/agent/skills/ui-ux-pro-max/SKILL.md` 的 description 已写「80 searchable styles (51 active), 194 product palettes, 74 font pairings, 141 UX guidelines, **105 icons, 20 GSAP presets**, 25 chart types, and **23 stacks**」，并给出**本机绝对路径调用**：`python "C:/Users/10741/.pi/agent/skills/ui-ux-pro-max/scripts/search.py" "<query>" --domain <domain>`，且明确「`python` 找不到就试 `python3`，再试 `py -3`」——**这已经绕开了 R08 记录的「本机只有 python、没有 python3」陷阱**（XIAS 门禁至今仍因此全灭）。
- **本机副本已具备、且对本项目直接有用的四个能力**：
  - `--design-system --tokens dtcg`：输出 W3C DTCG JSON（`$value`/`$type`、`color`/`font` 与 `color.primary` / `color.on-primary` / `color.background` / `font.heading` 语义层），暗色模式输出解析后的暗值并在 `$description` 记模式；`--tokens css` 输出 `:root` 自定义属性（`--color-primary`、`--font-heading`…）。配合 `--persist --output-dir <项目根>` 会写 `design-system/<slug>/MASTER.md`、`tokens.json`、`tokens.css`。
  - `--domain icons`（105 个图标条目，含「decorative icon aria hidden」「icon button accessible label」这类**可访问性语义**查询）与 `--domain ux` 的**语义结果优先**检索（先查 `"error summary validation" --domain ux`，再查组件域，最后才查 stack）。
  - `--rtl=full|partial`：每条 style/product 行带 `rtl_level`。
  - `--variance / --motion / --density` 三个 1–10 旋钮：`--density` 会覆盖输出里的 `--space-*` 变量表；`--density >= 7` 或内部工具类查询会改选 app-shell 布局并排除重度模糊风格。
- 来源：本机 `C:/Users/10741/.pi/agent/skills/ui-ux-pro-max/SKILL.md`（只读）
- 证据类型：[一手源码] · 置信度：高
- **冲突（必须写进 AGENTS.md）**：`--motion` 会**附一段可直接用的 GSAP 片段**；`--domain gsap` 有 20 个预设。`DESIGN.md` §6.3 只允许 140–200ms、`cubic-bezier(0.22,1,0.36,1)`、只动 transform/opacity/clip-path、静止态 0 FPS。**结论：`--motion` 与 `--domain gsap` 的产出只能当反面教材，禁止粘贴。**
- **待核实**：本机副本的版本号未在 `SKILL.md` frontmatter 出现，无法确认它对应上游哪个 release（npm CLI 是 2.15.0）。升级前应先 `uipro update --global --dry-run` 之类预览，或直接比对 `data/styles.csv` 的行数。

### 5. `gokayfem/shader-skills`：唯一成熟的 WebGL2/GLSL 技能，但与「不含第三方着色器代码」冲突
- 结论：MIT，1,493★，创建 2026-06-20，最近推送 2026-12-14。内容：`skills/shader-art-coding/`（SKILL.md + `glsl/` 库 + `templates/` + `references/` + `scripts/glsl_tools.py`）、`tests/`（WebGL2 harness + GPU 性质测试）、`gallery/`（离线查看器）、`worlds/`（两个 WebGPU 世界）、`evals/`。规模：**25 个模块 / 275 个 GLSL 函数名**；43 个交互式 shader study。工具链三条命令：`glsl_tools.py search|bundle|check`，`build_viewer.py`；**只需 Python 3 标准库**，可选 `glslangValidator`（`--require-compiler` 时缺失即失败）。目标平台明确为 **Shadertoy / WebGL2 / GLSL ES 3.00**，HLSL 与 Unity ShaderLab 不在范围内。
- 来源：<https://raw.githubusercontent.com/gokayfem/shader-skills/main/README.md>、GitHub 搜索 API 快照（`gokayfem/shader-skills`，`stargazers_count: 1493`，`pushed_at: 2026-12-14`）
- 证据类型：[一手源码] · 置信度：高
- **可执行门禁部分（这是它对我们唯一的正当用途）**：`check` 会报 **WebGL1 残留、sine hash、`#version` 行、缺 `mainImage`**；`--standalone` 检查最终单文件是否缺辅助函数；`--variants` 检查所有「质量/调试」注解组合；CI 用 `glslangValidator` 编译全部模块、模板与注解变体；harness 记录 **294 个 shader 单元在 ANGLE 下编译通过**，GPU 性质测试 **133 项 × 16,384 采样**（Lipschitz 界、SDF 精确性、内外符号、噪声导数与有限差分一致、curl noise 零散度、色彩变换往返）。仓库自带 `frame-budgets.md` 与可复现的分辨率实验；README 给出的实测数字（Apple M4、800×450、Chrome、60 次热绘取中位数、含 1 像素回读）：高山谷地 **86.25 → 64.20 ms**，云 **16.80 → 11.55 ms**。
- **与本项目的冲突（关键）**：`DESIGN.md` §1 表格「深夜电台」行明写「雨窗为**本项目自研**的珠粒/细流场，**不含第三方着色器代码**」。因此：**它的 GLSL 库函数（`sdRoundCone`、`fbm`、`tonemapAgX` 等）禁止进入 `web/src/radio/`**。可用的只有三样：① `check` 的规则清单（当作我们自己的 shader 审查清单）；② `frame-budgets.md` 的测量方法（1 次热绘 + 7 次计时绘、同分辨率同浏览器、记录全部样本与中位数、含像素回读）；③ 调试模式约定（`#define DEBUG_MODE 0..6`：距离场/法线/id/步数/遮罩/光照项）——**这三条是方法论，不是代码**。
- **适配 Pi**：README 只点名 Claude Code、Codex、Cursor、Copilot、Gemini CLI，**未列 Pi**；但它给出的 Codex 手动路径是「拷 `skills/shader-art-coding` 到 `~/.agents/skills/`」，这正是 Pi 的发现目录。`npx skills add gokayfem/shader-skills`（Node ≥ 22.20，`-g` 全局）在 Pi 上应可用，**但 README 未验证 Pi，属推断**。
- **另一处硬约束**：它的 `check` 假定 Shadertoy 的 `mainImage` 约定。我们的电台舞台不是 Shadertoy 通道结构，直接跑 `check --standalone` 会因缺 `mainImage` 报错。**结论：只借规则，不跑它的 checker 除非我们先写一个适配 shim。**

### 6. Superdesign 已换成「云端设计代理 + 技能」，老仓库停止维护
- 结论：`superdesigndev/superdesign`（原 IDE 扩展）README 顶部写明「**no longer actively maintained**」，产品改为 Web 应用 superdesign.dev 与技能仓库 `superdesigndev/superdesign-skill`（README 末尾 `## License MIT`）。技能安装 `npx skills add superdesigndev/superdesign-skill`（支持 70+ 代理），但**必须再装全局 CLI 并登录**：`npm install -g @superdesign/cli@latest` + `superdesign login`。
- 来源：<https://raw.githubusercontent.com/superdesigndev/superdesign/main/README.md>、<https://raw.githubusercontent.com/superdesigndev/superdesign-skill/main/README.md>
- 证据类型：[一手源码] · 置信度：高
- **本地优先冲突（决定性）**：技能 SOP 要求先把当前页面做成「像素级 HTML 复刻」放进 `.superdesign/replica_html_template/<page>.html`，再 `superdesign create-project --template <该文件>` 交给云端设计代理迭代；README 原文解释动机是「**since superdesign doesn't have access to your codebase directly**」。也就是说**我们的界面（书页、书房、手账）会被上传到第三方**。此外它会在项目里写 `.superdesign/design-system.md`（与 `DESIGN.md` 形成第二份真源）。
- **[推断]** 结论：**不推荐**，且理由比 R08 更硬（不再是「需要平台登录」，而是「必然上传 UI」）。置信度：高。

### 7. `vercel-labs/agent-skills`：许可仍是「README 声明 MIT、仓库无 LICENSE 文件」，技能清单已变
- 结论：`https://raw.githubusercontent.com/vercel-labs/agent-skills/main/LICENSE` **本轮再次返回 404**；README 末尾 `## License` 写 `MIT`。README 现列 **8 个技能**：`vercel-optimize`、`react-best-practices`、`web-design-guidelines`、`writing-guidelines`、`react-native-guidelines`、`react-view-transitions`、`composition-patterns`、`deploy-to-vercel`（R08 记录的 9 个里 `vercel-cli-with-tokens` 已不在列表，`react-native-skills` 现名 `react-native-guidelines`）。README 新增「Discovery index」：每次 `main` 变更会发布不可变 GitHub release，含 Agent Skills 发现索引与每技能一个产物，本地可用 `npm ci --ignore-scripts && node scripts/build-discovery-index.mjs <url>` 重建。
- 来源：<https://raw.githubusercontent.com/vercel-labs/agent-skills/main/README.md>、LICENSE 404 复验
- 证据类型：[一手源码] · 置信度：高（许可状态：**声明 MIT 但无 LICENSE 文件，仍需法务/人工确认**）
- `web-design-guidelines` 的 README 描述现为「100+ 条规则」，覆盖 Accessibility / Focus States / Forms / Animation（`prefers-reduced-motion`、compositor-friendly transforms）/ Typography（弯引号、省略号、`tabular-nums`）/ Images / Performance / Navigation & State / Dark Mode & Theming / Touch & Interaction / Locale & i18n。**其中 `tabular-nums`、弯引号、省略号、`prefers-reduced-motion`、`color-scheme` 与 `DESIGN.md` §2.3/§7.2 完全同向**，是本项目少数「规则同源」的外部检查单。
- **[推断]** 由于许可文件缺失，建议**不安装**，改为把它的 11 个类目抄成我们自己的 `docs/review/web-interface-checklist.md`（自持文本，无许可问题）。置信度：中高。

### 8. Impeccable 的引擎分发机制（比 R08 更精确的供应链事实）
- 结论：`impeccable@4.13.16`（Apache-2.0，`engines.node >= 18.19.0`，带 SLSA v1 provenance + GitHub OIDC trusted publisher，`unpackedSize` 57,087 字节，7 个文件）。**引擎不是 postinstall 下载的，而是 npm `optionalDependencies`**：`@impeccable/cli-linux-x64`、`cli-darwin-x64`、`cli-linux-arm64`、`cli-windows-x64`、`cli-darwin-arm64`，全部钉在 `0.1.51`。已发布包的 `scripts` 里**没有 `preinstall`/`postinstall`**（`fetch:engine` 只是开发脚本）。
- 来源：<https://registry.npmjs.org/impeccable/latest>
- 证据类型：[一手源码] · 置信度：高
- **[推断]** 这把 R08 的「会下载引擎二进制到 `~/.impeccable/bin/`」修正为更准确的两条：① `npx impeccable` 会在本机 npm 缓存里落下 `@impeccable/cli-windows-x64` 原生二进制；② 若平台包不可用，仍可能走 `fetch-engine` 路径。要「只用规则不装引擎」，唯一干净的做法仍是 R08 那种**只拷 markdown**（本机已如此）。置信度：高。
- 本机状态（只读核对）：`~/.agents/skills/impeccable/` 只有 markdown，未拷 `scripts/`，引擎未启用 → **`detect` 的 63 条规则在本机依然不可执行**。

### 9. Figma 社区 MCP 出现一批「免 Key、无限量」fork —— 不装
- 结论：npm 搜索 `figma mcp` 的前 8 名里，除 `cursor-talk-to-figma-mcp@0.3.5`、`claude-talk-to-figma-mcp@1.0.0`（MIT）、`figma-mcp-express@2.9.0`（MIT）外，出现 4 个自我描述为「**A zero-cost, unlimited Figma MCP server — no API key, no rate limits**」的包：`@vkhanhqui/figma-mcp-go@0.1.3`、`@tunglt1810/figma-mcp-go@0.8.0`、`@uyen.do/figma-mcp-go@0.4.0`、`@alvinindra/figma-mcp-rust@0.2.2`（后两者互为 Rust/Go 移植）；另有 `@tmegit/figma-developer-mcp@0.16.0`（MIT，fork 自 `felixAnhalt/Figma-Context-MCP`）。月下载量 807–7,119，全部个人维护。
- 来源：<https://registry.npmjs.org/-/v1/search?text=figma%20mcp&size=8>
- 证据类型：[一手源码] · 置信度：中（未逐个审源码）
- **[推断]** 「无需 API Key、无速率限制」意味着它绕过了 Figma 官方 Dev Mode MCP 的席位与配额模型，几乎肯定依赖非官方接口或用户自备 token 的非常规用法；**许可与 Figma ToS 风险都不明确，一律不装**。置信度：中高。

### 10. Storybook / Spline / Lottie / Mermaid 的 MCP 现状（补 R08 未覆盖的四项）
- 结论：
  - **Storybook skills**：npm 搜索 `storybook skills agent` **没有任何 Storybook 官方技能包**（前 6 名是 rsbuild 适配器、`skills` CLI 本身、posthog-js）。R08 记录的 `@storybook/mcp` / `addon-mcp` 仍是唯一官方形态，结论不变（价值 1/5）。
  - **Spline MCP**：npm 搜索 `spline mcp` **无任何 MCP 包**，只有 `@splinetool/runtime@2.0.258`（无 license 字段，© 2026 Spline, Inc.）与 `@splinetool/react-spline@4.2.0`。**没有官方 Spline MCP。**
  - **Lottie MCP**：npm 搜索 `lottie mcp` 前 10 名全是播放器/React 封装（`lottie-web@5.13.0` MIT、`@lottiefiles/dotlottie-web@0.84.0` MIT、`lottie-react@3.1.2` MIT 等），**没有 MCP 服务器**。
  - **Mermaid MCP**：无官方包；社区两个可用候选：`@zombie-mermaid/mcp@5.18.0`（MIT，OIDC 发布，自述是 `beautiful-mermaid` 的延续，暴露 SVG + ASCII 渲染）、`@peng-shawn/mermaid-mcp-server@0.3.0`（MIT，OIDC 发布，Mermaid → PNG）。另有 `mermaid-mcp-app@0.4.4`（MIT，MCP App 交互查看器——**Pi 不渲染 MCP Apps，无用**）。
- 来源：<https://registry.npmjs.org/-/v1/search?text=storybook%20skills%20agent&size=6>、<https://registry.npmjs.org/-/v1/search?text=spline%20mcp&size=6>、<https://registry.npmjs.org/-/v1/search?text=lottie%20mcp&size=10>、<https://registry.npmjs.org/-/v1/search?text=mermaid%20mcp&size=10>
- 证据类型：[一手源码] · 置信度：高（"无结果"这一类结论依赖搜索排序，标为中—高）
- **[推断]** 对本项目：Mermaid 可用于「共读人物图谱」的**设计稿/文档**阶段，但 `DESIGN.md` §8-14 要求图谱只取真实匹配、且是原生 GPUI 绘制，**Mermaid 不能进产品**；文档阶段价值 2/5。Lottie/Spline 与「原生面禁 HTML/CSS/Shader/WebGL」（§1.1）直接冲突，价值 1/5。置信度：高。

### 11. 21st / ui-ux-pro-max 的第三方封装与衍生
- 结论：`21st-dev/magic-mcp` 的 `LICENSE` 本轮逐字复核为 **ISC License，Copyright (c) 2026 21st.dev**（与 R08 一致）。`ui-ux-pro-max` 生态出现三个衍生：`@giljae/pi-ui-ux-pro-max@0.0.1`（MIT，OIDC 发布，**自称 "Not affiliated with the author"**，月下载 514，把该技能包装成 pi-package）、`dsh-ui-ux-pro-max@1.5.1`（MIT，DeepSeek Harness 插件，中文优先、离线）、`ui-ux-pro-max-skill-mcp@1.0.0`（MIT，个人，115 月下载）。另有 `uipro-cli-zh@2.5.4`（中文汉化版 CLI）。
- 来源：<https://raw.githubusercontent.com/21st-dev/magic-mcp/main/LICENSE>、<https://registry.npmjs.org/-/v1/search?text=ui-ux-pro-max&size=10>
- 证据类型：[一手源码] · 置信度：高
- **[推断]** 官方 README 已提供 `uipro init --ai universal --global` 这条干净路径，**不需要任何第三方封装**；`@giljae/pi-ui-ux-pro-max` 虽适配 Pi 但引入了一个与上游无关的维护者与一次额外供应链跳转，**不推荐**。置信度：中高。

### 12. SVG / 插画类技能：`wheresryan22/anatomy` 的 star 数异常
- 结论：`wheresryan22/anatomy`（MIT，创建 2026-10-08，推送 2026-10-18）自述「为真实机器与复杂系统生成精细等距插画的 agent skill，产出 SVG，可选 WebGL 着色器与 3D 效果」，GitHub API 快照 `stargazers_count: 32399`、`forks_count: 2779`、`open_issues_count: 76`。
- 来源：GitHub 搜索 API（`agent skills shader webgl`，按 star 降序）
- 证据类型：[一手源码] + [推断] · 置信度：中
- **[推断]** 两个月内 3.2 万 star、2,779 fork、76 个未关 issue，且仓库体量仅 12.8 MB、推送停在 10 月，**star/fork 曲线与内容体量不匹配，疑似刷量**；在未做独立评测前不应作为「插画技能」候选。置信度：中（此为推断，非事实指控）。
- 同批还有 `cesartevisual/threejs-skills`（MIT，33★，26 个 Three.js 技能，含 R3F/WebGPU/着色器）与 `adevra/unity-shader-agent-skills`（MIT，22★，Unity/HLSL + WebGL）——体量与维护度都不足以进生产。

### 13. GSAP 的许可与 provenance（因为 ui-ux-pro-max 会吐 GSAP 片段）
- 结论：`gsap@3.15.1`，`license` 字段为 **`Standard 'no charge' license: https://gsap.com/standard-license.`**（不是 SPDX 开源许可），npm 元数据**无 `attestations`/provenance 字段**（同批核对的 `@playwright/mcp`、`chrome-devtools-mcp`、`skills`、`impeccable`、`nostics` 均有）。维护者只有 `greensock` 一人。
- 来源：<https://registry.npmjs.org/gsap/latest>
- 证据类型：[官方文档] · 置信度：高
- **[推断]** 对本项目：即使 GSAP 现在免费，它也不是开源许可、且我们要的是「静止态 0 FPS + 140–200ms CSS 转场」，**没有引入理由**；这条记录的用途是**在 `AGENTS.md` 里明确「`--motion`/`--domain gsap` 的产出不得粘贴」**。置信度：高。

### 14. 本机已装技能的事实核对（只读，用于「差距」与「不推荐」）
- `taste-design`（来源 `google-labs-code/stitch-skills`，见 `~/.agents/.skill-lock.json`）：SKILL.md 自述是 **Google Stitch 的语义设计系统技能**，前置条件写明「需要 stitch.withgoogle.com 的访问权，可选 Stitch MCP Server」，frontmatter `allowed-tools: ["StitchMCP","Read","Write"]`。默认基线是 `Creativity 9, Variance 8, **Motion 6**, Density 5`，并要求生成「**perpetual micro-motion**」与「hardware-accelerated performance」；同时硬规则与 `DESIGN.md` 同向（最多 1 个强调色、饱和度 < 80%、禁 AI 紫蓝霓虹、禁 `#000000`）。
  - 来源：本机 `C:/Users/10741/.agents/skills/taste-design/SKILL.md`（只读）
  - 证据类型：[一手源码] · 置信度：高
  - **[推断]** 在 Pi 上它**必然降级**：`allowed-tools` 被 Pi 忽略、`StitchMCP` 不存在；且「perpetual micro-motion」与 §6.3「静止态严格 0 FPS、禁止呼吸式骨架」正面冲突。**结论：只保留它的色彩/字体反 slop 段落当检查单，禁止采用其动效哲学。** 置信度：高。
- `design` / `design-system` / `ui-styling` / `banner-design`：frontmatter 均为 `license: MIT` + `metadata.author: claudekit`（`design` 版本 2.1.0，其余 1.0.0）。`design` 的子技能路由指向 `brand` / `design-system` / `ui-styling`，并内置 **logo 生成（55 风格，Gemini AI）、CIP 样机、图标设计（15 风格，Gemini 3.1 Pro）、HTML 演示（Chart.js）**。
  - 来源：本机 `C:/Users/10741/.agents/skills/{design,design-system,ui-styling,banner-design}/SKILL.md`（只读）
  - 证据类型：[一手源码] · 置信度：高
  - **[推断]** `design` 与 `banner-design` 的图像生成路径需要 Gemini 凭据并走云端 → 与本地优先冲突；`ui-styling` 是 shadcn/ui + Tailwind + Radix → 对我们的原生 TS + DOM WebView **无产出**。**结论：这四个只当「设计系统三层令牌（primitive→semantic→component）」的词汇参考**（`design-system` 的三层结构与 06 报告的令牌方案同向）。置信度：高。
- `gemini-frontend-design`（`google-gemini/demolab`，Apache-2.0，commit `482f4ef`）：SKILL.md 开头即「Explore colors beyond beige：模型常自动伸手去拿米色」——**与 R08 记录的 `frontend-design`「暖奶油底 + 陶土色是 AI 痕迹」是同一类警告，且直接点名 beige**。
  - 来源：本机 `C:/Users/10741/.agents/skills/gemini-frontend-design/SKILL.md`、`.skill-lock.json`
  - 证据类型：[一手源码] · 置信度：高
  - **[推断]** 我们有**两个**已装技能都会主动把「暖纸面」判为 AI 痕迹（`frontend-design` 与 `gemini-frontend-design`），而 `DESIGN.md` §2.1 的九套空间正是暖纸面。**这条必须在 `AGENTS.md` 里显式钉死，否则任何一次 `/skill:frontend-design` 或 `/skill:gemini-frontend-design` 都会试图换掉 paper/ink。** 置信度：高。

---

## 可直接落地的规格

### A. 已装技能的完整性门禁（零依赖，可执行）

依据 `skills` README 的 v2 哈希规范，写成 `scripts/verify-skills.mjs`（**建议放项目 `scripts/`，不写用户目录**）：

```js
// 用法：node scripts/verify-skills.mjs ~/.agents/skills ~/.agents/.skill-lock.json
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync, statSync, lstatSync } from 'node:fs';
import { join, relative, sep } from 'node:path';

const SKIP = new Set(['metadata.json', '.git', '__pycache__', '.pypackages__']);

function walk(root, dir = root, out = []) {
  for (const name of readdirSync(dir)) {
    if (SKIP.has(name)) continue;
    const p = join(dir, name);
    const st = lstatSync(p);
    const target = st.isSymbolicLink() ? statSync(p) : st;      // 跟随符号链接；断链/环应 try/catch 后跳过
    if (target.isDirectory()) walk(root, p, out);
    else out.push(p);
  }
  return out;
}

function hashSkill(dir) {
  const files = walk(dir).map((p) => {
    const rel = relative(dir, p).split(sep).join('/');
    const buf = readFileSync(p);
    const isText = !buf.includes(0);
    const body = isText ? Buffer.from(buf.toString('utf8').replace(/\r\n/g, '\n'), 'utf8') : buf;
    return { rel, body };
  }).sort((a, b) => Buffer.compare(Buffer.from(a.rel), Buffer.from(b.rel)));   // 按原始 UTF-8 路径字节
  const h = createHash('sha256');
  for (const f of files) {
    h.update(f.rel); h.update(Buffer.from([0]));
    h.update(String(f.body.length)); h.update(Buffer.from([0]));   // 归一化后的十进制字节长度
    h.update(f.body);
  }
  return h.digest('hex');
}
```

自检（必须先过这三行，才信任脚本）：空目录 → `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`；`SKILL.md` 内容 `# hi\n` → `93c36952d8843b33e68ae970ebabcc03e1687c9bb0dd1acaf357060318952f55`；`SKILL.md`=`a\n` 且 `docs/b.md`=`b\n` → `b22c4d22aa319d2924312fa18fcbfedc88fa89c74dbd8f298c683e1caf7b7f24`。
用途：与 `~/.agents/.skill-lock.json` 的 `skillFolderHash`（v1 语义不同，需先确认本机 lock 版本）或与升级前记录的值比对，**任何技能被改写/被替换都能立刻发现**。

### B. `ui-ux-pro-max` 在本项目的查询矩阵（只读、离线、只用 `python`）

```bash
UUP="C:/Users/10741/.pi/agent/skills/ui-ux-pro-max/scripts/search.py"

# 1) 令牌草稿（唯一允许「生成」的用法；产物进 target/，不进仓库）
python "$UUP" "reading app calm paper editorial" --design-system --tokens dtcg -p "Glow Reading" --output-dir target/uupm
python "$UUP" "reading app calm paper editorial" --design-system --tokens css  -p "Glow Reading" --output-dir target/uupm

# 2) 与 DESIGN.md §2.4 直接对口的语义检索（先查结果，再查栈）
python "$UUP" "orphan heading line balance" --domain ux
python "$UUP" "long url wraps narrow width" --domain ux
python "$UUP" "chip badge label wraps to second line" --domain ux
python "$UUP" "focus not obscured" --domain ux
python "$UUP" "dragging movements" --domain ux

# 3) 图标与读屏语义（105 条 icons 域）
python "$UUP" "decorative icon aria hidden" --domain icons
python "$UUP" "icon button accessible label" --domain icons

# 4) RTL（我们只有 zh-CN / en-US，但 §2.3 要求双向都不破）
python "$UUP" "reading" --domain style --rtl=full

# 禁止：--motion <n>（会附 GSAP 片段）、--domain gsap、--persist 写进仓库根
```

采纳规则（写进 `AGENTS.md`）：**`--tokens dtcg` 的输出只能作为 `design/tokens/glow.tokens.json` 的对照稿**；任何色值必须先过 `DESIGN.md` §2.2 的对比度公式（`c ≤ 0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4`，`L = 0.2126R+0.7152G+0.0722B`，`(L1+0.05)/(L2+0.05)`，未四舍五入前判定，禁止比较 RGB 整数）与「每套只用一个功能强调色、HSL 饱和度 < 80%」。

### C. `AGENTS.md` 追加片段（替换 R08 §4 的旧版本）

```markdown
## 设计技能与门禁（服从 DESIGN.md v2.4，2026-12-19 修订）

1. DESIGN.md 是唯一规格；任何 skill / MCP 的输出都是候选。
2. 已装技能里有两个会主动把「暖纸面 / 米色」判为 AI 痕迹（frontend-design、gemini-frontend-design）。
   九套微光空间的 paper/ink 关系、两套字体角色、140–200ms + cubic-bezier(0.22,1,0.36,1) 是既定品牌识别，
   不得作为「AI 默认长相」被替换。
3. ui-ux-pro-max：只允许 --tokens dtcg|css、--domain ux|icons|style、--rtl；
   禁止粘贴 --motion 与 --domain gsap 的任何片段（GSAP 为 no-charge 非开源许可，且与 §6.3 冲突）。
4. taste-design 的「perpetual micro-motion / Motion 6」与 §6.3「静止态严格 0 FPS」冲突，只采用其色彩与字体反 slop 段落。
5. shader-skills：只允许引用其 check 规则清单、DEBUG_MODE 约定与 frame-budgets 测量方法；
   禁止把它的 GLSL 库函数写入 web/src/radio/（§1：雨窗为自研，不含第三方着色器代码）。
6. 禁止在产品代码使用：呼吸式骨架、持续指针追踪、transition: all、逐帧改宽高/边距的动画、
   任何把当前 UI 上传到第三方服务的设计代理（superdesign 等）。
7. 门禁退出码 1 / 2 一律视为未通过；所有视觉与 a11y 结论必须来自真实渲染或原生窗口，不接受读源码推断。
8. 未升级 pi-mcp-adapter 前，不要给需要 OAuth 的 MCP 服务器发登录链接（7.0.1 的 Windows 链接注入修复仍在 Unreleased）。
```

### D. 把 `DESIGN.md` v2.4 的新条文映射到现有可执行检查

| DESIGN.md v2.4 条文 | 可执行检查 | 工具 | 备注 |
|---|---|---|---|
| §6.4 调频盘：`role="slider"`、`aria-valuemin/max=88.0/108.0`、`aria-valuetext` 在 0.6 MHz 吸附半径内改写、`keydown` 只预览 / `keyup` 才提交、`PageUp/PageDown` 跳台、`#sr-live` polite 播报一次 | `take_snapshot` 读 AX 树核对角色与取值；`press_key` 走 ←/→/Home/End/PageUp/PageDown 后再快照；用 `evaluate_script` 断言 `keydown` 期间 `tune_mhz` 未发出 | chrome-devtools `a11y-debugging`（已装） | 现有回归 `web/tests/radio.spec.ts`、`radio-fallback.spec.ts` 已覆盖提示与 aria 状态；**「keyup 才提交」这一条建议补一条显式断言** |
| §2.4 版心 `max-width: min(var(--glow-width), 44em)`；`overflow-wrap: break-word` + `text-wrap: pretty`；禁 `anywhere` / `break-all` | `grep -rn "overflow-wrap\|word-break\|text-wrap" web/src` 应只出现 `break-word` / `pretty`；再在 200% 缩放与 540px 宽度下截图验无横向滚动 | grep + Playwright | ui-ux-pro-max 的 `text-wrap: balance` 建议**只在标题**采纳，正文按 §2.4 用 `pretty` |
| §2.4 `book_style`：首行缩进 2em、两端对齐、段间距归零；不改字号/行距/版心/墨色 | 已存在回归 `web/tests/reader.spec.ts` 的 book style 用例 | Playwright | 开关实际位置在「偏好设置 → 阅读空间」，与 §2.4 正文「工具 → 排版调音台」的表述不一致，**待主会话裁决**（DESIGN.md 自陈） |
| §2.3 桌面命中区 ≥ 32×32、触控 ≥ 44×44；14px 可见滑块 + 扩大透明命中区 | `a11y-debugging` 的 tap-target 片段会按 web.dev 报 48×48 不足 | chrome-devtools | **冲突保留**：在评审表里写明「桌面 32×32 是本产品放行线，48×48 仅适用触控」 |
| §2.2 正文 ≥ 7.0:1、辅助 ≥ 4.5:1、焦点/边界/滑块/滚动条 ≥ 3:1，且对**最终合成色**逐一验 | 令牌级公式（已有）+ 真实渲染对比度（缺） | `@axe-core/playwright`（未装）+ 自建取色脚本 | 合成色（暖光、透明层、墨痕、悬停、禁用）只能靠真实渲染，公式覆盖不到 |
| §1「雨窗为自研，不含第三方着色器代码」 | `grep -rn "sd[A-Z]\|fbm\|tonemapAgX\|pcg3d" web/src/radio` 应为零命中 | grep | 这是把 shader-skills 挡在门外的**可执行**条款 |
| §6.3 静止态严格 0 FPS（含电台暂停、Canvas2D 回退） | `motion_frame_requests` 增量 + 实际重绘 + 子视图生命周期，连续观察 10 秒三项为 0 | 自建原生探针 | **无任何外部工具能替代**；Impeccable / XIAS / shader-skills 都不测帧率 |
| §7.3 解析上限（128 KiB、文本 ≤ 16,384 字节、CFI ≤ 4,096、目录 ≤ 2,000 项、搜索 ≤ 100 条…） | `cargo test -p glow-core bridge` | 已有 | 与技能无关，列出以免被「门禁清单」误认为已覆盖 |

### E. `mcp-adapter.json` 建议（本轮**不新增任何服务器**）

本轮没有发现值得新增的 MCP 服务器。相对 R08 的建议，只补两条与本轮新证据相关的：

```jsonc
{
  "mcpServers": {
    "playwright":      { "command": "npx", "args": ["-y", "@playwright/mcp@0.0.88", "--isolated", "--headless", "--viewport-size", "1280x800", "--output-dir", "target/mcp-playwright", "--snapshot-boxes", "--no-webmcp", "--redact-url-params", "access_token,code,token", "--idle-timeout", "600000"] },
    "chrome-devtools": { "command": "npx", "args": ["-y", "chrome-devtools-mcp@1.17.0", "--isolated", "--headless", "--no-usage-statistics", "--no-performance-crux"], "env": { "CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS": "1" } },
    "magpie-memory":   { "command": "D:\\ChromeDownload\\magpie-windows-amd64.exe", "args": ["mcp", "memory"] }
  },
  "settings": { "approveTools": "destructive" }
}
```

要点：① 两个浏览器服务器版本**与 R08 安装后一致，npm latest 未变**（`@playwright/mcp@0.0.88`、`chrome-devtools-mcp@1.17.0`，本轮复核）；② **不要**加 `autoAuth`；③ **不要**加任何 `url` 型远程服务器，直到 adapter 的 Windows 链接注入修复发布。

### F. 若将来要把项目自身规则做成可分发的技能（按 Skills over MCP 的硬约束自检）

即使不接 MCP，这几条规范也值得当我们的自检表：`SKILL.md` 必须以含 `name` + `description` 的 YAML frontmatter 开头，且**其父目录最后一段必须等于 `name`**；技能目录建议 **≤ 512 文件 / ≤ 16 MiB**；引用文件用相对技能根的路径解析；任何要下发的文件都要能给出 **SHA-256 digest + 字节数**；同名技能不得互相覆盖；`allowed-tools` 之类的权限授予必须逐技能显式批准（Pi 目前直接忽略 `allowed-tools`，所以**不要指望它做权限收敛**）。

---

## 对微光阅读的建议

### P0 立刻做
1. **在 `AGENTS.md` 写入上面 §C 的 8 条契约**（尤其第 2、3、5、8 条）。落点：仓库根 `AGENTS.md`（若不存在则新建）。理由：两个已装技能会主动替换暖纸面；`--motion` 会吐 GSAP；shader-skills 会引入第三方着色器；adapter 有未发布的 Windows 注入修复。
2. **把「§1 不含第三方着色器代码」变成 grep 门禁**（§D 最后第二行），放进 `web/` 的既有检查脚本或 `task check:*` 里。理由：这是本轮唯一一条能把「设计规格」直接变成「可执行否定断言」的新条文。
3. **给 `web/tests/radio.spec.ts` 补一条「`keydown` 不提交、`keyup` 才提交 `tune_mhz`」的显式断言**（§6.4「提交时机」）。理由：§6.4 是 v2.4 新增契约，现有回归只覆盖提示与 aria 状态。
4. **给 pi-mcp-adapter 建一条看护项**：下一版发布即升级；升级前禁止 OAuth 服务器。落点：`AGENTS.md` 第 8 条 + 会话开场自检。

### P1 值得做
5. **写 `scripts/verify-skills.mjs`（§A）并跑一次**，把当前 `~/.agents/skills/` 的哈希记成基线。理由：这是零依赖、可复现、能发现「技能被悄悄改写」的唯一门禁。
6. **把 `ui-ux-pro-max` 当令牌对照器用一次**：跑 §B 的第 1 组命令，把 DTCG 输出与 `DESIGN.md` §2.1/§2.2 的九套空间逐项对照，**只记录差异，不改令牌**。落点：产物放 `target/uupm/`，结论写进 `docs/research/round3/` 的后续报告或 `docs/` 下的令牌笔记。
7. **把 `web-design-guidelines` 的 11 个类目抄成自持清单** `docs/review/web-interface-checklist.md`（不安装、避开许可缺口）。重点保留：Focus States、Animation（`prefers-reduced-motion`、compositor-friendly transforms）、Typography（弯引号、省略号、`tabular-nums`）、Dark Mode & Theming（`color-scheme`）、Locale & i18n（`Intl.DateTimeFormat`）。
8. **为 §2.2 的「最终合成色」补真实渲染对比度检查**：`cd web && npm i -D @axe-core/playwright`（MPL-2.0，仅 devDependency），在 `web/tests/a11y.spec.ts` 里跑 `wcag2a, wcag2aa, wcag21aa, wcag22aa` 并遍历所有 iframe（EPUB 正文在 iframe 内）。`incomplete` 项单独成表，不算通过。

### P2 观察
9. **Skills over MCP**：等 Pi 或 pi-mcp-adapter 出现在客户端矩阵后再评估；在此之前不接任何 `skills/list` 服务器。
10. **shader-skills**：只读它的 `references/frame-budgets.md` 与 `DEBUG_MODE` 约定，作为我们电台舞台性能与调试方法的参考；不装、不拷库。
11. **`wheresryan22/anatomy`**：等 star 曲线与独立评测明朗后再看；本轮不作为插画方案候选（我们已有离线排版封面：书脊 + 首字）。
12. **Figma 社区 MCP 的「免 Key」fork**：不装；若将来真要用 Figma，只用官方远程服务器并接受席位配额。

---

## 立即安装清单

> 价值 1–5（5 = 直接提升本项目当前 Pi 的设计/交互产出或**可执行验证**能力）。本轮**没有需要新装的 MCP 服务器**；下表以「技能 / 脚本 / devDependency」为主。风险栏按供应链 / 隐私 / 许可 / 维护四项记账。

| 名称 | 类型 | 许可证 | 精确安装命令 | 验证方式 | 价值 | 风险 |
|---|---|---|---|---|:---:|---|
| `scripts/verify-skills.mjs`（自建，§A） | 项目脚本 | 本项目自有 | 按 §A 写入 `scripts/` | 三组测试向量全部命中；再对 `~/.agents/skills/*` 全部成功算出哈希 | **5** | 极低（无网络、无依赖、只读） |
| `AGENTS.md` 契约片段（§C） | 文档 | 本项目自有 | 追加到仓库根 `AGENTS.md` | 新会话里 `/skill:frontend-design` 不再试图替换 paper/ink | **5** | 极低 |
| §1 着色器来源 grep 门禁（§D） | 项目检查 | 本项目自有 | 加进 `web/` 既有检查或 `task check:*` | `grep -rn "sd[A-Z]\|fbm\|tonemapAgX\|pcg3d" web/src/radio` 零命中 | **5** | 极低 |
| `@axe-core/playwright`（版本以安装时 `npm view` 为准；R08 记录 4.14.1） | devDependency | MPL-2.0 | `cd web && npm i -D @axe-core/playwright` | `npx playwright test tests/a11y.spec.ts` 四标签零违规，`incomplete` 单独成表 | 4 | 低（Deque 官方 + OIDC；MPL-2.0 弱 copyleft，仅 dev 使用；**需人工批准写 `web/package.json`**） |
| `gokayfem/shader-skills`（**仅文档用途**） | Skill（markdown + Python 脚本） | MIT | `git clone --depth 1 https://github.com/gokayfem/shader-skills.git /tmp/ss && cp -R /tmp/ss/skills/shader-art-coding "$HOME/.agents/skills/"`（**不拷 `tests/`、`worlds/`、`gallery/`**） | `/skill:shader-art-coding` 可加载；`python .../scripts/glsl_tools.py search petal leaf` 有输出 | 3 | 中（1.5k★ 个人仓库；**禁止把 GLSL 库函数写入 `web/src/radio/`**；`check` 假定 Shadertoy `mainImage`，直接跑会失败；未验证 Pi 兼容性） |
| `skills@1.12.1`（升级 CLI，不装技能） | CLI | MIT | `npm i -g skills@1.12.1`（或继续用 `npx -y skills@1.12.1`） | `npx skills --version` → `1.12.1`；`npx skills list` | 3 | 低（provenance + OIDC；**必须 `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`**；新增依赖 `nostics` 为诊断库） |
| `ui-ux-pro-max` 官方 CLI（**仅在需要重装/升级时**） | CLI + Skill | MIT | `npm i -g ui-ux-pro-max-cli@2.15.0 && uipro init --ai universal --global` | `python "$HOME/.agents/skills/ui-ux-pro-max/scripts/search.py" "reading" --domain style` 有输出 | 3 | 中（**会覆盖本机已改写的副本**；本机副本已含 `--tokens`/`gsap`/`icons`，升级前先备份；Premium 版在 uupm.cc 收费，注意不要被引导） |
| `playwright-cli`（R08 已列，本轮无新证据） | CLI + Skills | Apache-2.0 | `npm i -g @playwright/cli@latest && playwright-cli install --skills=agents --global` | `playwright-cli set-reduced-motion reduce && playwright-cli snapshot --boxes` | 4 | 低（微软官方；`--skills` 默认是 `claude`，必须显式写 `agents`） |

**统一前置**：任何 `skills` CLI 调用前 `export DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`；任何 `npx -y` 拉包前先 `npm view <pkg> version repository.url license` 核对；**不要**执行 `npx impeccable install`（会落下 `@impeccable/cli-windows-x64` 原生二进制）。

---

## 不推荐清单

| 名称 | 类型 / 许可 | 不推荐理由（本轮新增证据） |
|---|---|---|
| **`superdesigndev/superdesign-skill` + `@superdesign/cli`** | Skill + CLI · MIT | 必须 `superdesign login`；SOP 要求把当前页面的**像素级 HTML 复刻上传到云端设计代理**（README 自陈「superdesign 无法直接访问你的代码库」）；还会在项目里写 `.superdesign/design-system.md` 形成第二份设计真源。老仓库 `superdesigndev/superdesign` 已明写「no longer actively maintained」 |
| **Figma 社区「免 Key 无限量」MCP**（`@vkhanhqui/figma-mcp-go` / `@tunglt1810/figma-mcp-go` / `@uyen.do/figma-mcp-go` / `@alvinindra/figma-mcp-rust`） | 本地 stdio · MIT | 自我描述「no API key, no rate limits」，等于绕过官方 Dev Mode MCP 的席位与配额模型；全部个人维护、月下载 807–7,119；许可与 Figma ToS 风险不明确 |
| **`@tmegit/figma-developer-mcp`** | 本地 stdio · MIT | 第三方 fork（自 `felixAnhalt/Figma-Context-MCP`），月下载 1,978；官方 Figma MCP 已有远程形态与配额说明，不需要社区替代 |
| **`@giljae/pi-ui-ux-pro-max`** | pi-package · MIT | 自称「Not affiliated with the author」；官方已有 `uipro init --ai universal --global` 干净路径；多一次供应链跳转，月下载 514 |
| **`ui-ux-pro-max-skill-mcp` / `dsh-ui-ux-pro-max` / `uipro-cli-zh`** | MCP / 插件 / 汉化 CLI · MIT | 均为个人或第三方衍生（115 / 6,980 / 91 月下载）；汉化版与官方 CLI 版本号不同步（2.5.4 vs 2.15.0） |
| **`@remotion/mcp`** | MCP · MIT | **已于 2026-10-26 关闭**（npm 页面 deprecation 公告）；官方改为 Agent Skills 与 `https://remotion.dev/mcp`（Skills over MCP，Pi 不支持）。本项目也不做视频 |
| **`vercel-labs/agent-skills`（全部技能，含 `web-design-guidelines`）** | Skill · README 声明 MIT，**无 LICENSE 文件（404 两次复验）** | 许可缺口未闭合；`writing-guidelines` 每次评审联网拉规则（可变指令注入面）。改为**抄写其 11 个类目**成自持清单 |
| **`wheresryan22/anatomy`** | Skill · MIT | 两个月 32,399★ / 2,779 fork / 76 未关 issue 与 12.8 MB 体量、10 月后无推送不匹配（**推断为刷量**）；未做独立评测 |
| **`cesartevisual/threejs-skills` / `adevra/unity-shader-agent-skills`** | Skill · MIT | 33★ / 22★，个人维护；前者面向 R3F/WebGPU，后者面向 Unity/HLSL，与本项目栈不符 |
| **Spline / Lottie 的「MCP」** | — | npm 搜索确认**不存在**官方或社区 MCP 包（只有 `@splinetool/runtime`、`lottie-web` 等播放器）；且 §1.1 禁止原生面使用 HTML/CSS/Shader/WebGL |
| **`mermaid-mcp-app`** | MCP App · MIT | Pi 不渲染 MCP Apps；`@zombie-mermaid/mcp` / `@peng-shawn/mermaid-mcp-server` 虽可用，但 Mermaid 只能进文档、不能进产品（§8-14 图谱为原生绘制） |
| **Storybook MCP / Skills** | 库 + dev server 端点 · MIT | npm 搜索确认**无官方 Storybook 技能包**；`@storybook/mcp` 仍是无 bin 的库、需 `storybook dev`；本项目无 Storybook |
| **`npx impeccable install`（引擎与 hook）** | CLI + 原生二进制 | 引擎以 `optionalDependencies` 形式落下 `@impeccable/cli-windows-x64@0.1.51` 原生二进制；hooks 在模型审批之外运行；默认有遥测。本机「只拷 markdown」的状态应保持 |
| **`ui-ux-pro-max` 的 `--motion` / `--domain gsap` 产出** | 提示词片段 | 会附 GSAP 片段；GSAP 为 `Standard 'no charge' license`（非开源）且 npm 无 provenance；与 §6.3（140–200ms、只动 transform/opacity/clip-path、静止 0 FPS）冲突 |
| **`taste-design` 的动效哲学** | 已装 Skill | 默认 `Motion 6` + 「perpetual micro-motion」，与 §6.3 正面冲突；且 `allowed-tools: StitchMCP` 在 Pi 上被忽略、Stitch 不可用 |
| **`design` / `banner-design` 的图像生成路径** | 已装 Skill | 依赖 Gemini AI（logo 55 风格、图标 Gemini 3.1 Pro）与 HTML→截图流程，需要云端凭据；与本地优先冲突 |
| **任何云端视觉回归 / 图像生成 MCP** | 远程 · 商业 | R08 结论不变；本轮无新证据改变，且书稿正文不得外发 |

---

## 与现有实现的差距

### 1. 本机 MCP 配置（`%USERPROFILE%\.pi\agent\mcp-adapter.json`，只读核对）
| 项 | 现状 | 本轮复核结论 |
|---|---|---|
| `@playwright/mcp` | `0.0.88` | npm latest 仍为 `0.0.88`（Apache-2.0、provenance、`playwright@1.67.0-alpha-2026-12-17`、无 install 脚本）→ **无需升级** |
| `chrome-devtools-mcp` | `1.17.0` | npm latest 仍为 `1.17.0`（BSD-3-Clause、provenance、`allowScripts.puppeteer: true`、新增可选 peer `@toon-format/toon` 与 `@blackwell-systems/gcf`）→ **无需升级**；8 个随包 Skills 已在 `~/.agents/skills/` |
| `ux-ui-gates` | 已按 R08 复核移除 | 本轮无变化；`python3` 缺失导致门禁全灭的问题**仍未解决**（见「矛盾与缺口」） |
| `settings` | 无 `approveTools` / `lifecycle` / `directTools` / `autoAuth` | 建议只加 `approveTools: "destructive"`；**明确不要加 `autoAuth`**（adapter 7.0.1 的 Windows 链接注入修复未发布） |
| `pi-mcp-adapter` | `7.0.1` | npm latest 仍为 `7.0.1`；CHANGELOG `[Unreleased]` 有 2 条 Security 修复 → **等新版** |

### 2. Skills（`~/.agents/skills/` 与 `~/.pi/agent/skills/`，只读核对）
| 项 | 现状 | 差距 |
|---|---|---|
| `ui-ux-pro-max` | 本机副本已含 `--tokens dtcg/css`、`--domain gsap/icons`、`--rtl`、三旋钮，且调用路径已适配 `python` | **能力被低估**：R08 仍把它当「营销落地页生成器」。应升级为令牌对照器 + UX 语义检索器；版本号待核实 |
| `frontend-design` + `gemini-frontend-design` | 均已装 | **两个技能都会把暖纸面判为 AI 痕迹**，`AGENTS.md` 里没有任何一条钉死品牌识别 → P0-1 |
| `taste-design` | 已装（`google-labs-code/stitch-skills`） | 依赖 StitchMCP（Pi 忽略 `allowed-tools`），默认动效哲学与 §6.3 冲突 → 只当色彩/字体检查单 |
| `design` / `design-system` / `ui-styling` / `banner-design` | 已装（claudekit，MIT） | 图像生成走云端、UI 走 shadcn/Tailwind → 只当令牌三层结构词汇参考 |
| `impeccable` | 仅 markdown | `detect` 的 63 条规则**仍不可执行**；本轮确认引擎以 `optionalDependencies` 分发 |
| `oil-motion-effect` | 已装（MIT） | `motion_check.mjs` 未跑过；本轮无新证据 |
| 完整性校验 | 无 | **缺 `scripts/verify-skills.mjs`**（§A）→ P1-5 |
| 遥测 | R08 记录全程 `DISABLE_TELEMETRY=1` | 建议写进 `AGENTS.md` 的固定前置，避免新会话遗漏 |

### 3. 与 `DESIGN.md` v2.4（2026-12-19 修订）的差距
| v2.4 条文 | 现状 | 本轮可加速的方式 |
|---|---|---|
| §1「雨窗为自研，**不含第三方着色器代码**」 | 规格已写，**无任何自动化检查** | 新增 grep 门禁（P0-2）；shader-skills 因此被挡在门外 |
| §2.4 版心 `min(var(--glow-width), 44em)`、`break-word` + `pretty`、禁 `anywhere`/`break-all` | 已落地（`web/src/reader.ts` 体例规则） | 加一条 grep + 200% 缩放截图检查；ui-ux-pro-max 的 `text-wrap: balance` 只用于标题 |
| §2.4 `book_style` 开关位置 | 实现落在「偏好设置 → 阅读空间」，与条文「工具 → 排版调音台」不一致（DESIGN.md 自陈「待主会话裁决」） | 本报告不裁决，仅记录：任何 UI 改动前先确认这条裁决 |
| §6.4 调频盘 a11y 契约 | 已落地（`web/src/radio/ui.ts`），回归覆盖提示与 aria 状态 | 补「keyup 才提交」的显式断言（P0-3） |
| §2.2 最终合成色对比度 | 只有令牌级公式 | `@axe-core/playwright` 补真实渲染层（P1-8） |
| §6.3 静止态 0 FPS（含 Canvas2D 回退） | 自建原生探针 | 无外部工具可替代；**不要指望任何 skill/MCP** |
| §7.1 冻结 v1（11 命令 / 15 事件 + 两个可选字段 + 一个可选电台变体） | 已落地并登记 | 与技能无关；但**任何 UI 改动都不得新增第三个「就地附加」字段**（必须走 §7.3 升版） |

---

## 矛盾与缺口

### 矛盾（记录不消解）
1. **两个已装技能都把「暖纸面 / 米色」判为 AI 痕迹，而九套微光空间正是暖纸面。** `frontend-design` 点名「near #F4F1EA 暖奶油底 + 陶土色强调」，`gemini-frontend-design` 开头即「Explore colors beyond beige」。处置：不消解，在 `AGENTS.md` 声明「这是既定品牌识别」。
2. **点击目标三套数字并存**：`DESIGN.md` §2.3 桌面 ≥32×32 / 触控 ≥44×44；web.dev（经 `a11y-debugging` 引用）≥48×48；WCAG 2.5.8 最小 24×24。处置：评审表里明确放行线是 32×32（桌面）。
3. **`vercel-labs/agent-skills` 的许可自相矛盾**：README 写 `## License MIT`，仓库 `LICENSE` 两次 404。处置：不安装，抄写类目。
4. **Skills over MCP 的安全模型与 Pi 现实不符**：规范要求「`allowed-tools` 等权限授予必须逐技能显式批准」，而 Pi 直接忽略 `allowed-tools`（R08 已核实）。处置：不要依赖 `allowed-tools` 做权限收敛。
5. **`ui-ux-pro-max` 的定位冲突**：它既能产出「Hero + Testimonials + CTA」式营销建议（R08 实测），又能产出 DTCG 令牌与 a11y 语义检索（本轮核实）。处置：只允许 §B 矩阵里的 8 条查询。
6. **shader-skills 的价值与 §1 冲突**：它是唯一成熟的 WebGL2 技能，但 §1 禁止第三方着色器代码。处置：只借方法（check 规则、DEBUG_MODE、frame-budgets），不借代码。
7. **adapter 的安全修复在 `[Unreleased]`**：本机是 Windows、adapter 是 7.0.1。处置：不用 OAuth 服务器，并盯下一版。

### 缺口（本轮未能核实）
1. **本机 `ui-ux-pro-max` 副本对应的上游版本**：SKILL.md frontmatter 无版本号；npm CLI 为 2.15.0（2026-08-13）。**待核实**。
2. **`skills` CLI 1.11.0 → 1.12.1 的具体变更**：README 未附 changelog，本轮未抓到 release notes；只确认新增依赖 `nostics` 与 lockfile v2 哈希规范。**待核实**。
3. **`gokayfem/shader-skills` 在 Pi 上的实际加载与 `glsl_tools.py` 在 Windows 上的表现**：README 未列 Pi；`python3` 在本机不存在（其脚本调用写的是 `python3`）。**未实测**。
4. **`@axe-core/playwright` 的当前版本号**：本轮未单独查 registry（R08 记录 4.14.1）。**待核实**。
5. **`wheresryan22/anatomy` 的 star 异常**：仅为推断，未做取证（无 star 历史 API 权限）。
6. **GitHub REST API 与 Exa 限流**：导致 star 数、`pushed_at`、技能目录清单等只拿到 2 次搜索快照；`anthropics/skills` 的当前技能目录清单本轮**未能复核**（R08 记录 21 个，2026-12-17）。
7. **未做独立评测**：所有「规则数量 / 门禁效果 / 性能数字」均来自各项目自述（shader-skills 的 294 单元 / 133×16,384 采样 / 86.25→64.20 ms 等）。**不能把自述当实测结论**。
8. **未复核 R08 的 XIAS 门禁修复路径**（`python3` 别名 + 固定目录装 playwright）是否仍可行；本轮无新证据。

---

## 来源清单

### 保留（一手 / 官方，直接支撑结论）
**协议与适配器**
- <https://modelcontextprotocol.io/extensions/skills/overview.md> — Skills over MCP 规范：能力声明、`skills/list`/`skills/get`、manifest digest/size、`ttlMs`/`cacheScope`、完整性校验、512 文件 / 16 MiB、安全要求
- <https://modelcontextprotocol.io/extensions/client-matrix.md> — 客户端支持矩阵（无 Pi）
- <https://raw.githubusercontent.com/modelcontextprotocol/ext-skills/main/docs/implementations.md> — SDK/服务器实现清单（Context7 4.8.0、GitHub MCP v2.2.0、Cloudflare、Remotion 等）
- <https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/CHANGELOG.md> — `[Unreleased]` 两条 Security（Windows 链接注入、旧 MCP SDK）与 7.0.1/7.0.0 变更
- <https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/README.md> — 7.0 能力、懒启动、OAuth 钥匙串、`approveTools`/`directTools`、与 Pi 内置 MCP 对比（全文无 skills 扩展条目）
- <https://registry.npmjs.org/pi-mcp-adapter/latest> — 7.0.1、MIT、依赖 `@modelcontextprotocol/core|client 2.3.1`

**skills CLI**
- <https://raw.githubusercontent.com/vercel-labs/skills/main/README.md> — 1.12.x 命令面、lockfile v2 哈希算法与 3 组测试向量、遥测开关、78 个代理
- <https://registry.npmjs.org/skills/latest> — 1.12.1、MIT、Node ≥22.20、provenance、依赖 `nostics`
- <https://registry.npmjs.org/nostics/latest> — 1.4.0、MIT、"Structured diagnostic code library"

**Skills 仓库**
- <https://raw.githubusercontent.com/nextlevelbuilder/ui-ux-pro-max-skill/main/README.md> — 规模数字、`uipro init --ai universal --global`、`--tokens dtcg|css`、`--rtl`、Premium 边界、Python 3 前置
- <https://registry.npmjs.org/-/v1/search?text=ui-ux-pro-max&size=10> — `ui-ux-pro-max-cli@2.15.0`（MIT）、`uipro-cli@2.2.3`（stale）、`@giljae/pi-ui-ux-pro-max`、`dsh-ui-ux-pro-max`、`ui-ux-pro-max-skill-mcp`、`uipro-cli-zh`
- <https://raw.githubusercontent.com/gokayfem/shader-skills/main/README.md> — 25 模块 / 275 函数、`glsl_tools.py search|bundle|check`、Shadertoy/WebGL2 目标、`frame-budgets` 实测数字、294 单元 ANGLE 编译、133×16,384 性质测试、安装路径
- <https://raw.githubusercontent.com/superdesigndev/superdesign/main/README.md> — 老仓库「no longer actively maintained」
- <https://raw.githubusercontent.com/superdesigndev/superdesign-skill/main/README.md> — MIT、`superdesign login`、replica HTML 上传云端、`.superdesign/design-system.md`
- <https://raw.githubusercontent.com/vercel-labs/agent-skills/main/README.md> — 8 个技能、`web-design-guidelines` 的 11 个类目、discovery index、`## License MIT`
- <https://raw.githubusercontent.com/vercel-labs/agent-skills/main/LICENSE> — 404（两次）
- <https://raw.githubusercontent.com/21st-dev/magic-mcp/main/LICENSE> — ISC，Copyright (c) 2026 21st.dev
- GitHub 搜索 API（`agent skills shader webgl`，按 star）— `gokayfem/shader-skills`（1,493★，pushed 2026-12-14）、`wheresryan22/anatomy`（32,399★）、`cesartevisual/threejs-skills`（33★）、`adevra/unity-shader-agent-skills`（22★）、`alevizio/globestudio`（29★）

**npm registry（版本 / 许可 / 供应链）**
- <https://registry.npmjs.org/@playwright/mcp/latest> — 0.0.88、Apache-2.0、provenance、无 install 脚本
- <https://registry.npmjs.org/chrome-devtools-mcp/latest> — 1.17.0、BSD-3-Clause、`allowScripts.puppeteer: true`、新增可选 peer
- <https://registry.npmjs.org/impeccable/latest> — 4.13.16、Apache-2.0、`optionalDependencies` 平台引擎包 0.1.51、无 postinstall
- <https://registry.npmjs.org/gsap/latest> — 3.15.1、`Standard 'no charge' license`、无 attestations
- <https://registry.npmjs.org/-/v1/search?text=figma%20mcp&size=8> — 社区 Figma MCP 与「免 Key」fork 快照
- <https://registry.npmjs.org/-/v1/search?text=mermaid%20mcp&size=10> — `@zombie-mermaid/mcp@5.18.0`、`@peng-shawn/mermaid-mcp-server@0.3.0`、`mermaid-mcp-app@0.4.4`
- <https://registry.npmjs.org/-/v1/search?text=lottie%20mcp&size=10>、<https://registry.npmjs.org/-/v1/search?text=spline%20mcp&size=6>、<https://registry.npmjs.org/-/v1/search?text=storybook%20skills%20agent&size=6> — 三个「无 MCP / 无技能包」结论
- <https://www.npmjs.com/package/@remotion/mcp> — deprecation 公告（2026-10-26 关闭）；<https://www.remotion.dev/docs/agents/skills-over-mcp.md> — Remotion Agent Skills 与 `https://remotion.dev/mcp`、客户端兼容表（截至 2026-12-07）

**本机文件（只读核对）**
- `C:/Users/10741/.pi/agent/skills/ui-ux-pro-max/SKILL.md` — 本机副本能力与调用路径
- `C:/Users/10741/.agents/skills/{taste-design,design,design-system,ui-styling,banner-design,gemini-frontend-design}/SKILL.md` — frontmatter 与冲突点
- `C:/Users/10741/.agents/.skill-lock.json` — 已装技能的来源仓库与 commit
- `E:/reading_light/DESIGN.md`（v2.4，2026-12-19 修订）— §1、§2.2、§2.3、§2.4、§6.3、§6.4、§7.1、§7.3、§8、§9
- `E:/reading_light/docs/UI_TRIAGE_CONTRACT.md` — 首屏预算、0 FPS 验收口径、冷启动风险

### 拒绝 / 降权
- 各类「2026 最佳 MCP 榜单」与 SEO 博客 — 无版本号与可核命令
- `everymcpserver.com`、`mcpexplorer.com`、`npm.io` — 二手镜像，版本与许可不可靠（仅用于发现，不作证据）
- GitHub 搜索 `agent skill design review critique` — 返回与设计评审无关的仓库，判定为噪声
- Exa `web_search` 的 4 个查询 — 全部 429 限流，未产生证据

### 检索限制声明
`web_search`（Exa）本轮 4 个查询全部 429；GitHub REST API 未认证配额多次耗尽（仅 2 次搜索成功）。因此 star 数、`pushed_at`、`anthropics/skills` 目录清单等字段本轮**未复核**，已在上文逐处标注。
