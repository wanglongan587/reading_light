# Research: 前端/UI/UX 设计 Skills 与 MCP 工具（Pi / GPUI / WebView）

## Summary

截至 2026-12 中旬，Pi 已原生支持 Agent Skills 与 MCP，无需适配器。无额外云端凭据时，首选 7 个本地工具；Figma、Stitch、21st、Superdesign 均需登录或 Key，只作有账号时的补充。对 GPUI 它们只能提供规范、线框与参考，不能直接生成 GPUI 代码，自动验证仅覆盖 WebView/Web。

## Findings

### 1. Pi 接入前提

- **Skills**：默认目录为 `~/.pi/agent/skills/`、`.pi/skills/`，也兼容 `~/.agents/skills/`、`.agents/skills/`；`npx skills ... -a pi -g` 写入 `~/.agents/skills/`（[Pi skills 文档](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md)、[skills 支持列表](https://github.com/vercel-labs/skills/blob/main/docs/agents.md)）。
- **MCP**：读取 `~/.pi/agent/mcp.json` 与 `.pi/mcp.json`，支持 stdio、streamable HTTP、OAuth、环境变量；命令 `pi mcp add/list/login`，会话内 `/mcp`。默认 `exposure: codemode`，工具不直接占上下文；可改 `deferred` 或 `direct`（[Pi MCP 文档](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/mcp.md)）。

### 2. 推荐：7 个本地优先工具（无需云端凭据）

1. **UI UX Pro Max**：生成设计系统（194 规则、80 风格、194 色板、74 字体、22 技术栈）与 tokens/检查表。MIT；2026-12-17 仍有提交；Python 3 标准库、不联网；无凭据 ✅。GPUI、WebView 适配高（只借规范，需手动映射）。风险：启发式建议、非基准；高级品牌/素材为付费版。
2. **Anthropic `frontend-design`**：反模板审美、字体、版式与文案准则，纯 prompt。Apache-2.0；官方仓库活跃；无凭据 ✅。GPUI、WebView 高。风险：不产 tokens/代码，强风格需与品牌校准。同仓 `canvas-design`（Apache-2.0）做海报/PDF，不是应用 UI 主力。
3. **Anthropic `webapp-testing`**：Python Playwright 测试、截图、日志，自带 server 生命周期脚本。Apache-2.0；活跃；无凭据 ✅。GPUI 无，WebView/Playwright 高。风险：需另装 Python Playwright；与 CLI 功能重叠，二选一。
4. **Playwright CLI + Skills**：微软官方称 coding agent 首选、比 MCP 省 token；`install --skills=agents --global` 装入 `~/.agents/skills`。Apache-2.0；活跃；无凭据 ✅。GPUI 无，WebView/Playwright 高。需持续浏览器状态时再用 MCP。
5. **Chrome DevTools MCP**：性能 trace/LCP、无障碍、console、network、截图。BSD-3-Clause；极活跃；无凭据 ✅。GPUI 无，WebView/Chrome 高，与 Playwright 互补。风险：默认上报统计并把 trace URL 发往 Google CrUX，须显式关闭。
6. **obra/superpowers**：设计相关的是 `brainstorming` 的 visual companion：本地浏览器展示 HTML 线框、布局、配色 A/B 并记录点击。MIT；活跃；Pi 官方安装；无凭据 ✅。GPUI 前期适配高（仅讨论稿）。风险：整套流程强制 brainstorm/plan/TDD，较重；视觉组件默认外链 logo 遥测，可 `SUPERPOWERS_DISABLE_TELEMETRY=1`；Windows 需 Git Bash。
7. **shadcn MCP**：搜索/安装 shadcn 与兼容 registry 组件。MIT；活跃；官方 registry 免认证，本地 npx；无凭据 ✅。GPUI 无，WebView 高（仅 React/Tailwind 且有 `components.json`）。风险：直接改项目与依赖，需信任 registry。
8. **Figma MCP（有账号再加）**：读设计上下文/变量/截图，写回画布；OAuth，Starter 低配额。Pi 不在 Figma 官方客户端目录，Pi 文档的 `clientName` 是变通；无凭据 ❌。GPUI 中（React+Tailwind 表示需翻译），WebView 高。

```powershell
# 1) UI UX Pro Max
npm i -g ui-ux-pro-max-cli; uipro init --ai universal --global
# 2+3) Anthropic frontend-design 与 webapp-testing
npx skills add anthropics/skills --skill frontend-design -a pi -g
npx skills add anthropics/skills --skill webapp-testing -a pi -g
python -m pip install playwright; python -m playwright install chromium
# 4) Playwright CLI + skill
npm i -g @playwright/cli@latest; playwright-cli install --skills=agents --global
# 6) Superpowers
pi install git:github.com/obra/superpowers
```

保存为 `~/.pi/agent/mcp.json`（或项目 `.pi/mcp.json`）后运行 `pi mcp list`；Windows 找不到 `npx` 时可改 `npx.cmd`（经验，需实测）。

```json
{
  "mcpServers": {
    "playwright": {"command":"npx","args":["-y","@playwright/mcp@latest","--isolated"]},
    "chrome-devtools": {"command":"npx","args":["-y","chrome-devtools-mcp@latest","--no-usage-statistics","--no-performance-crux"]},
    "shadcn": {"command":"npx","args":["shadcn@latest","mcp"]}
  }
}
```

Figma 条件配置：加入下方条目后执行 `pi mcp login figma`。

```json
{"mcpServers":{"figma":{"url":"https://mcp.figma.com/mcp","oauth":{"clientName":"Claude Code"}}}}
```

### 3. 其余候选项逐项核查

| 工具 | 用途与安装/认证 | License / 维护 / 无凭据 | GPUI / WebView / Playwright 与结论 |
|---|---|---|---|
| **Google Stitch Skills + MCP** | 16 skills/3 插件；远程 MCP 18 工具（DESIGN.md、生成屏幕、React/RN 转换）。认证 API key（`X-Goog-Api-Key`，推荐）或 gcloud ADC OAuth（约 1h）。 | skills Apache-2.0、18k★、活跃；MCP 按 Google APIs ToS。❌ 需账号/key；`extract-design-md` 源码模式可离线，但 `stitch::` 名不合 Pi 规范，须改 `name`。 | 低/高/低；配额未公开、非 Google 官方支持产品；有账号再用。 |
| **Superdesign** | 旧仓停维护；现为 Web+skill：`npm i -g @superdesign/cli@latest && superdesign login`。 | skill MIT，最近提交 2026-08；❌ 登录。 | 低/高/低；只适合接受云端设计稿的 Web 项目。 |
| **21st MCP（原 Magic）** | `@21st-dev/magic` 已是 21st MCP 的兼容代理（`https://21st.dev/api/mcp`）；组件检索/可选 AI 生成。OAuth 或 `x-api-key`，旧 key 重置。 | ISC、12 月活跃；❌ 云服务，生成/部分代码可能付费。 | 无/仅 React/无；旧配置名易误导，不推荐。 |
| **Penpot MCP** | `npx -y @penpot/mcp@latest` + Penpot 加载 `localhost:4400/manifest.json`，Pi 连 `localhost:4401/mcp`；也有托管版。 | MPL-2.0、极活跃；⚠️ 本地不要 key，但需 Penpot 账号或自建。 | 低/中/低；需视觉模型、PNA 授权、标签页保活；偏重。 |
| **Excalidraw MCP App** | 远程 `mcp.excalidraw.com` 或本地 stdio；核心是 MCP Apps 交互画布。 | README 写 MIT 但 GitHub 未识别 LICENSE；最近提交 2026-03。 | 无/低/无；Pi 明确不渲染 MCP Apps，基本不可用。 |
| **Onlook** | 桌面可视化编辑器（Windows x64 有包）；AI 接 Claude/Codex 账号；本地 MCP 变更说明只写同机 Mac。 | Apache-2.0、28k★、极活跃；❌ AI 需账号。 | 低/中/无；不是 Pi skill，Windows+GPUI 不推荐。 |

### 4. GPUI / WebView / Playwright 匹配

GPUI 是 Rust 原生渲染、无 DOM/CSS，所有 HTML/React/Tailwind 生成物都要人工翻译；最佳组合是 UI UX Pro Max 规范 + `frontend-design` 审美 + superpowers 线框，Figma/Stitch 仅作参考。WebView 若为 React/Tailwind，shadcn + Playwright + Chrome DevTools 全通；纯 HTML 可跳过 shadcn。Playwright/`webapp-testing` 只测 Web；WebView2 开放 CDP 时可用 `--cdp-endpoint` 或 `attach --cdp` 接入（推断，需实测）。

## Contradictions

- **Figma**：开发者文档写 Starter/View/Collab 每月 20 次，GitHub README 仍写 6 次；文档既称只允许 MCP 目录内客户端，又给 “Other clients” 接法，Pi 还用 `clientName` 变通，属非官方支持。
- **Stitch**：README 称 skills 都需要 Stitch MCP，但 `extract-design-md/SKILL.md` 明确源码模式无 key、无需联网，需逐 skill 核对。
- **Excalidraw**：README 标 MIT，GitHub 徽章 “not specified”，未见被识别的 LICENSE。
- **旧教程陷阱**：旧 `penpot/penpot-mcp` 已归档并并入主仓；旧 `superdesigndev/superdesign` 停维护；Magic MCP 已由 21st MCP 取代。

## Missing evidence

- 未实测 Figma/Stitch OAuth；Pi + Figma `clientName` 变通及 Stitch 配额/费用未验证。
- Onlook 本地 MCP 的 Windows 支持只有变更说明，无正式文档。
- 未找到独立设计质量基准；规则数与效果主要来自自述，不能当实测结论。

## Sources

- Kept: [Pi skills](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md)、[Pi MCP](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/mcp.md) — 路径、认证、工具暴露。
- Kept: [UI UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill)、[anthropics/skills](https://github.com/anthropics/skills) — 安装、规则与许可。
- Kept: [stitch-skills](https://github.com/google-labs-code/stitch-skills)、[Stitch MCP setup](https://stitch.withgoogle.com/docs/mcp/setup/)、[superpowers](https://github.com/obra/superpowers) — 技能内容与认证；superpowers 另见 [visual companion](https://github.com/obra/superpowers/blob/main/skills/brainstorming/visual-companion.md)。
- Kept: [Playwright MCP](https://github.com/microsoft/playwright-mcp)、[Playwright CLI](https://github.com/microsoft/playwright-cli)、[Chrome DevTools MCP](https://github.com/ChromeDevTools/chrome-devtools-mcp) — 安装、CLI 优先建议、遥测开关。
- Kept: [Figma MCP](https://developers.figma.com/docs/figma-mcp-server/)、[配额](https://developers.figma.com/docs/figma-mcp-server/rate-limits-access/)、[Figma skills](https://help.figma.com/hc/en-us/articles/39166810751895)、[shadcn MCP](https://ui.shadcn.com/docs/mcp) — 认证、限额与 Beta 条款。
- Kept: [21st/Magic](https://github.com/21st-dev/magic-mcp)、[Penpot MCP](https://github.com/penpot/penpot/tree/develop/mcp)、[Excalidraw MCP](https://github.com/excalidraw/excalidraw-mcp)、[Onlook](https://github.com/onlook-dev/onlook) — 迁移、许可与现状。
- Rejected: 旧 Penpot MCP 仓（已归档）、旧 Superdesign 仓（停维护）、Excalidraw MCP App（Pi 不兼容 MCP Apps）、Onlook（Windows/GPUI 不适配）。

## Next steps

先按命令装本地工具，用 `reading_light` 的一个真实界面跑通“规范→审美评审→线框确认→WebView 截图验证”；有 Figma/Google 账号后再单独验证 OAuth 与配额。

## 本机实测补记（2026-12-18，编辑加注）

- 上述“Pi 原生 MCP / `~/.pi/agent/mcp.json`”为调研时的通用前提；本机已安装 `pi-mcp-adapter` 并关闭内置 MCP，因此实际配置写入 `~/.pi/agent/mcp-adapter.json`，通过 `mcp({...})` 代理调用。
- 已安装并验证：`frontend-design`（`~/.agents/skills/frontend-design`）与 `ui-ux-pro-max` 系列 7 个技能（`~/.agents/skills/`）；`playwright`（`@playwright/mcp@0.0.87`，25 tools）与 `chrome-devtools`（`chrome-devtools-mcp@1.16.0`，37 tools，已关闭遥测与 CrUX）；`pi-mcp-adapter doctor` 显示三个服务器（含 magpie-memory）全部 `ok`。
- 许可更正：`chrome-devtools-mcp` 为 **BSD-3-Clause**（本报告正文即如此）；`shadcn` MCP 为 MIT、官方 registry 免认证，不适合本项目的真实原因是其面向 React/Tailwind，而非需要账号。
