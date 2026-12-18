# R08 · 设计 Skills 与 MCP 工具安装报告（本机 pi coding agent）

> 执行时间：2026-12-18（Windows，Node v25.8.0，npm 11.11.0，Python 3.12.2 仅 `python`，无 `python3`）
> 依据：`docs/research/round2/R08-design-skills-mcp-2026.md`（只读）
> 写入范围（严格遵守）：仅用户级目录 `~/.agents/skills`、`~/.pi/agent/mcp-adapter.json`（含备份）、临时目录 `/tmp/r08`；本报告是 `E:/reading_light_r2` 内唯一新增文件。**未触碰 `E:/reading_light` 任何文件**（`E:/reading_light_r2` 是其 git worktree，但工作树文件未被修改）。
> 硬约束执行情况：未执行任何下载来的二进制（Impeccable 引擎未下载、未运行；v0 / transitions.dev Refine / Pro 未使用）；未 `npm install -g`；未升级 pi 本体；`skills` CLI 的每次调用都带 `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`。

---

## 后续调整（2026-12-18，安装完成后由主会话复核）

- **`ux-ui-gates` MCP 已从 `~/.pi/agent/mcp-adapter.json` 移除**（备份保留为 `mcp-adapter.json.bak-*-with-ux-ui-gates`）。原因：实测 25 个门禁**全部无法产出结果**（本机无 `python3`、套件解析不到 `playwright`），一个「doctor 显示 ok 但一用就失败」的 server 会误导后续会话。启用条件见下文「风险与后续人工确认项」§4（需要 `python3` 别名 + 把套件装到固定用户级目录并 `npm i playwright`）。
- 复核后 `pi-mcp-adapter doctor`：**magpie-memory ok(4) / playwright ok(25, 0.0.88) / chrome-devtools ok(38, 1.17.0)**，三 server 全绿。
- 其余安装（8 个 chrome-devtools skills、`impeccable` 仅 markdown、`oil-motion-effect`）保持不变；「不推荐 / 未执行二进制」的边界不变。

---

## 已安装

| 名称 | 类型 | 来源 URL | 许可证 | 精确安装命令 | 验证结果 |
|---|---|---|---|---|---|
| `chrome-devtools-mcp` 1.16.0 → **1.17.0** | MCP · 本地 stdio（配置项版本号升级） | https://github.com/ChromeDevTools/chrome-devtools-mcp （npm: `chrome-devtools-mcp`） | BSD-3-Clause（`npm view` 核实） | 改 `~/.pi/agent/mcp-adapter.json` 中 `chrome-devtools-mcp@1.16.0` → `@1.17.0`（其余参数逐字保留） | `doctor`：`chrome-devtools: ok, 38 tools`（升级前 37） |
| `@playwright/mcp` 0.0.87 → **0.0.88** | MCP · 本地 stdio（配置项版本号升级） | https://github.com/microsoft/playwright-mcp （npm: `@playwright/mcp`） | Apache-2.0（`npm view` 核实） | 改 `mcp-adapter.json` 中 `@playwright/mcp@0.0.87` → `@0.0.88`（`--isolated --headless --viewport-size 1280x800 --output-dir target/mcp-playwright` 逐字保留） | `doctor`：`playwright: ok, 25 tools`（工具数不变；首次升级后两轮 doctor 出现瞬时失败，见「风险」§5） |
| chrome-devtools 随包 **8 个 Skills**：`a11y-debugging`、`chrome-devtools`、`chrome-devtools-cli`、`cookie-debugging`、`debug-optimize-lcp`、`inspect-in-devtools`、`memory-leak-debugging`、`troubleshooting` | Skill（纯 markdown，保留 `references/` 结构） | npm tarball `chrome-devtools-mcp@1.17.0` 的 `package/skills/` | BSD-3-Clause（随包 `LICENSE`） | `cd /tmp/r08 && npm pack chrome-devtools-mcp@1.17.0 && mkdir cdm && tar -xzf chrome-devtools-mcp-1.17.0.tgz -C cdm && for s in cdm/package/skills/*/; do cp -R "$s" "$HOME/.agents/skills/"; done`（用 `npm pack`+`tar`，**未执行任何 install 脚本**） | 8 个目录均含 `SKILL.md`，frontmatter 均有 `name` + `description`（description 134–439 字符）；共 8 个 `SKILL.md` + 10 个 `references/*.md`（目录内非 `.md` 文件数 = 0） |
| **impeccable**（仅文档部分） | Skill（纯 markdown：1 个 `SKILL.md` + `reference/**` 49 个 md，共 50 个文件 / 419,477 字节） | https://github.com/pbakaus/impeccable @ `e27f603ee6259fd7a7bc1429b9006a1bb3f16bca`（main，2026-12-18） | Apache-2.0（仓库 `LICENSE` 原文核实） | `git clone --depth 1 https://github.com/pbakaus/impeccable.git /tmp/r08/imp && mkdir -p "$HOME/.agents/skills/impeccable" && cp /tmp/r08/imp/.pi/skills/impeccable/SKILL.md "$HOME/.agents/skills/impeccable/" && cp -R /tmp/r08/imp/.pi/skills/impeccable/reference "$HOME/.agents/skills/impeccable/"` | `SKILL.md` frontmatter `name: impeccable` + `description`（589 字符）+ `version: 4.13.16` + `license: Apache 2.0`；**未拷贝 `scripts/`（含会下载引擎二进制的 `impeccable` / `impeccable.cmd` 启动器），未执行 `npx impeccable install`，引擎未启用**；目录内非 `.md` 文件数 = 0 |
| **oil-motion-effect** | Skill（含 `scripts/motion_check.mjs`、`scripts/spring.mjs`、`references/`、`assets/`） | https://github.com/oil-oil/oil-ui @ `456e6cf29db8a19c5d709aaedd8f11e5b03448c0` | MIT（仓库 `LICENSE` 与技能内 `LICENSE` 均为 MIT 原文） | `export DISABLE_TELEMETRY=1 DO_NOT_TRACK=1; npx -y skills@1.11.0 add oil-oil/oil-ui --full-depth --skill oil-motion-effect -a pi -g -y --copy`（cwd 为 `/tmp/r08`） | 安装到 `~/.agents/skills/oil-motion-effect`；`SKILL.md` frontmatter 有 `name` + `description`（197 字符）+ `license: MIT` + `metadata.version: 0.37.0`；`~/.agents/.skill-lock.json` 记录 `commit`/`skillFolderHash`；**未运行 `motion_check.mjs`**（静态审阅：无 `fetch`/`http` 调用，仅 `child_process` 启动本机 Chrome/Edge） |
| **ux-ui-gates**（XIAS / `ux-ui-agent-skills@3.1.1`） | MCP · 本地 stdio（新增 server） | https://github.com/plugin87/ux-ui-agent-skills （npm: `ux-ui-agent-skills`，`bin: ux-ui-mcp`） | MIT（`npm view license` + 仓库 `LICENSE` 原文核实） | 在 `mcp-adapter.json` 新增：`{"command":"npx","args":["-y","--package=ux-ui-agent-skills@3.1.1","ux-ui-mcp"]}` | `doctor`：`ux-ui-gates: ok, 6 tools`（`list_gates / run_gate / review_ui / get_doctrine / get_design_system / get_tokens`）；手工 stdio 握手 `initialize` 返回 `serverInfo.version 3.1.1`、`protocolVersion 2025-06-18`；`list_gates` 返回 **25 gates（18 个需真实浏览器）**——与 R08 所述「52 个门禁」不一致，以实测为准。**门禁当前不可用**，见「风险」§4 |

补充说明：

- `mcp-adapter.json` 已按要求先备份为 `~/.pi/agent/mcp-adapter.json.bak-20261218-182448`；`magpie-memory` 条目逐字未动；两个浏览器 server **只改版本号**，未追加 R08 建议的 `--snapshot-boxes / --no-webmcp / --redact-url-params / --output-max-size / --idle-timeout / CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS=1 / settings.approveTools / lifecycle`（硬约束 4 要求「只升级版本号」，这些列为待批准项）。
- 包/仓库核实方式：`npm view <pkg> version repository.url license`（全部命中真实版本）；GitHub 仓库存在性用 `git ls-remote` 核实、许可证用 `raw.githubusercontent.com` 原文核实（**GitHub REST API 本次未认证配额已耗尽**，因此 star 数等 API 字段本轮未复核）。

---

## 已跳过及原因

| 名称 | 跳过原因（证据） |
|---|---|
| `vercel-labs/agent-skills` → `web-design-guidelines` | **许可不可核实**。仓库真实存在（clone 到 `/tmp/r08/vskills`，HEAD `18e8440f8e9eebe072fe1617bf19af957e942a97`，2026-12-11），但全仓 `find -iname "*licen*"` **无任何 LICENSE 文件**，仅 README 末尾写 `## License` / `MIT`；R08 亦标注「仓库级 license 为 null，各技能许可待核实」。按「许可清晰才装、不确定就跳过」处理。可执行命令（待人工确认许可后）：`DISABLE_TELEMETRY=1 npx -y skills@1.11.0 add vercel-labs/agent-skills --skill web-design-guidelines -a pi -g -y --copy` |
| `Jakubantalik/transitions.dev`（免费 CSS 片段） | ① **许可为自定义条款**（仓库 `LICENSE` = “Transitions.dev License”：可无限个人/商业使用、可修改、可随产品分发，但**不得把该库本身再分发为竞争性产品**；npm 包 `transitions-dev@0.3.0` 的 MIT 只覆盖工具链），R08 明确要求法务确认；② 无法在「只取免费片段」前提下装成可用 Skill：仓库 `skills/transitions-dev/` 含 38 个片段，其中 6 个（`text-morph`、`text-swap-soft`、`donut-chart`、`number-subtle-change`、`to-do-reorder`、`magnetic-slider`）**不在 npm `free-manifest.json`（32 个免费片段）内**，即公开仓库的 skill 目录混有 Pro 片段；③ `npx transitions-dev add --free` 写入的是**项目内 `./transitions/` 目录**，不产生 `SKILL.md`，无法成为用户级 skill。结论：跳过；需要时可直接阅读 npm tarball 的 `free/*.md`（本次已解包在 `/tmp/r08/tdev/package/free/`，未拷入用户级目录） |
| `transitions-ui-generation`、`transitions-polish`、`transitions-refine`、Pro / `login` | R08「不推荐」：前者与 `DESIGN.md` §6.3「静止态 0 FPS、禁止呼吸式骨架」直接冲突；Refine 会往运行中的应用注入 `<script>` 并起本地 relay；Pro 需浏览器登录。均未安装、未运行 |
| Impeccable 的 CLI / 引擎 / design hook（`npx impeccable install`、`detect`、`telemetry off`） | 硬约束 2：安装脚本会下载引擎二进制到 `~/.impeccable/bin/`，且 hooks 在模型审批之外运行。**未执行**，因此 `detect` 的 63 条确定性规则、live mode、hook 在本机均不可用 |
| `@playwright/cli`（`playwright-cli`）+ 其 Skills | 包真实存在（`npm view @playwright/cli` → `0.1.27`，Apache-2.0，repo `microsoft/playwright-cli`），但它需要 `npm i -g @playwright/cli`（全局可执行文件）+ `playwright-cli install --skills=agents --global`；不在本次任务 B 清单内，属于「装全局 CLI」的额外落点，需先确认。命令已核实，留作待批准项 |
| `@axe-core/playwright@4.14.1` | 包真实存在（MPL-2.0），但安装位置是 `web/` 的 devDependency（项目内），超出「只写用户级目录」的授权范围，未安装 |
| Context7（远程 MCP）、Figma 远程 MCP | 需要 API Key / 账号；本次范围明确排除 |
| oil-ui 的 `oil-ui`、`oil-ux` 两个技能 | 不在「立即安装」清单；只装了 `oil-motion-effect` |
| R08「不推荐清单」全部条目（v0、21st、axe-mcp-server、Storybook MCP、Superdesign、云端视觉回归 / 图像生成 MCP、设计令牌 MCP 等） | 按报告结论不安装 |

---

## 风险与后续人工确认项

1. **impeccable 技能会引导执行引擎（需人工设防）**：拷入的 `SKILL.md` 仍写着 Setup 第 1 步「运行 `<skill-base-dir>/scripts/impeccable context`」，frontmatter `allowed-tools` 含 `Bash(npx impeccable *)`。本次**未拷贝 `scripts/`**，因此该步骤必然失败，SKILL.md 自带「Launcher unavailable」降级路径（改为直接读 `PRODUCT.md` / `DESIGN.md`）。但未来会话若自行执行 `npx impeccable …`，npm 会拉包并可能下载引擎二进制到 `~/.impeccable/bin/`。**建议**：在项目 `AGENTS.md` 写明「禁止在本机运行 `npx impeccable` / `impeccable.cmd`」，或给该技能加 `disable-model-invocation: true`（需人工决定，本次未改第三方文件）。
2. **chrome-devtools 8 个 Skills 每次升级 MCP 都要重拷**（上游 README 明确要求），否则技能描述与工具参数会漂移。本次拷贝源为 1.17.0 tarball。
3. **供应链记账**：`chrome-devtools-mcp` 的 npm 元数据含 `allowScripts: {"puppeteer": true, ...}`（R08 已提示）。本次技能提取走 `npm pack` + `tar`，**未触发任何 install 脚本**；MCP server 本身经 `npx -y` 运行（与升级前一致的风险面）。
4. **ux-ui-gates 的门禁目前全部跑不出结果（重要）**：实测 `run_gate`：
   - Python 门禁（7 个，如 `check_no_emoji`）→ `exited 9009`，`Python was not found`（本机只有 `python`，无 `python3`；`gates.mjs` 硬编码 `runner: 'python3'`）；
   - 浏览器门禁（18 个，如 `verify_states`）→ `exited 1`，`playwright not installed: REQUIRED, FAILING`（该包 `dependencies` 为空，脚本从 npx 缓存目录解析不到 `playwright`）。
   - 即 25 个门禁当前**无一可用**；按该套件自己的教义，退出码 1/2 **绝不能当作通过**。要让门禁可用，需要：给 `python3` 提供可用别名/路径，并让套件脚本能解析到 `playwright`（例如把套件装到固定用户级目录并 `npm i playwright`、用系统 Chrome channel）。这属于新增落点，**需批准后再做**。另外 `get_design_system` 在按需取规格时会联网写入 `~/.cache/ux-ui-agent-skills/`。
5. **doctor 瞬时失败（已恢复）**：版本号升级后第一次 `doctor` 报 `playwright: failed — did not finish connecting within 15s`（首次 `npx` 拉取 0.0.88 超过适配器 15s 连接超时），第二次报 `playwright: failed — Connection closed`；随后连续两次全绿。手工 stdio 握手 0.0.88 正常（`serverInfo: Playwright 1.67.0-alpha-2026-12-17`，25 工具）。建议：升级后先 `npx -y @playwright/mcp@<ver> --help` 预热缓存再跑 doctor。
6. **未采纳的 R08 配置建议（待批准）**：`--snapshot-boxes`、`--no-webmcp`、`--redact-url-params access_token,code,token`、`--output-max-size`、`--idle-timeout 600000`、`CHROME_DEVTOOLS_MCP_NO_UPDATE_CHECKS=1`、`settings.approveTools: "destructive"`、`ux-ui-gates` 的 `lifecycle: "lazy-keep-alive"`。本次按硬约束只做版本号升级与新增 server。
7. **与 `DESIGN.md` 的冲突（使用前必须人工裁决）**：
   - `a11y-debugging` 按 web.dev 要求点击目标 ≥48×48px，而 `DESIGN.md` §2.3 是桌面 ≥32×32 / 触控 ≥44×44 —— 该技能会持续报「tap target 不足」；
   - `oil-motion-effect` 的参考片段是通用动效语汇，**只能当参考**，任何采纳必须改写为 §6.3 的 140–200ms + `cubic-bezier(0.22,1,0.36,1)` + 只动 transform/opacity/clip-path，且静止态 0 FPS；
   - impeccable 与 XIAS 门禁都只覆盖**渲染后的 HTML/CSS**，不覆盖 Rust GPUI 原生面。
8. **遥测**：`skills` CLI 全程带 `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`（同时关闭匿名遥测与对公开仓库的 security-audit 请求）；CLI 仅在用户级写入 `~/.agents/.skill-lock.json`。Impeccable 的遥测/更新检查因未安装 CLI 而不适用。
9. **本轮未复核**：GitHub REST API 未认证配额耗尽，star 数、`pushed_at` 等字段未复核；各仓库存在性与许可证改用 `git ls-remote` + `raw.githubusercontent.com` 原文核实。

---

## mcp-adapter.json 变更前后 diff

备份：`~/.pi/agent/mcp-adapter.json.bak-20261218-182448`

```diff
--- mcp-adapter.json.bak-20261218-182448
+++ mcp-adapter.json
@@ -14,7 +14,7 @@
       "args": [
         "-y",
-        "@playwright/mcp@0.0.87",
+        "@playwright/mcp@0.0.88",
         "--isolated",
         "--headless",
         "--viewport-size",
@@ -27,7 +27,15 @@
         "-y",
-        "chrome-devtools-mcp@1.16.0",
+        "chrome-devtools-mcp@1.17.0",
         "--isolated",
         "--headless",
         "--no-usage-statistics",
         "--no-performance-crux"
       ]
+    },
+    "ux-ui-gates": {
+      "command": "npx",
+      "args": [
+        "-y",
+        "--package=ux-ui-agent-skills@3.1.1",
+        "ux-ui-mcp"
+      ]
     }
   }
 }
```

变更后 JSON 已通过 `JSON.parse` 校验；`magpie-memory` 与两个浏览器 server 的隐私参数（`--isolated`、`--no-usage-statistics`、`--no-performance-crux`）逐字保留。

---

## doctor 输出

变更前（基线，`/tmp` 下执行）：

```
magpie-memory: ok, 4 tools
playwright: ok, 25 tools
chrome-devtools: ok, 37 tools
```

变更后（最终，连续两次一致）：

```
magpie-memory: ok, 4 tools
playwright: ok, 25 tools
chrome-devtools: ok, 38 tools
ux-ui-gates: ok, 6 tools
```

命令：`node "$HOME/.pi/agent/npm/node_modules/pi-mcp-adapter/cli.js" doctor`（cwd `/tmp/r08`，避免把 `target/mcp-playwright` 写进仓库）。
（升级后头两轮的瞬时失败记录见「风险」§5。）

---

## 附录 A：最终 skills 目录清单

「本次新增」列标 ✅ 的 10 个技能为本次安装；其余为原有技能，来源取自 `~/.agents/.skill-lock.json`，许可证取自各自 `SKILL.md` frontmatter，未核实者如实标注。

#### ~/.agents/skills（60 个技能目录）

| 名称 | 来源 | 许可证 | 本次新增 |
|---|---|---|---|
| a11y-debugging | chrome-devtools-mcp@1.17.0（npm tarball `skills/a11y-debugging`） | BSD-3-Clause（随包） | ✅ |
| ask-matt | mattpocock/skills（skills-lock） | 未核实 |  |
| banner-design | 未核实（本次未触碰） | MIT |  |
| brand | 未核实（本次未触碰） | 未核实 |  |
| chrome-devtools | chrome-devtools-mcp@1.17.0（npm tarball `skills/chrome-devtools`） | BSD-3-Clause（随包） | ✅ |
| chrome-devtools-cli | chrome-devtools-mcp@1.17.0（npm tarball `skills/chrome-devtools-cli`） | BSD-3-Clause（随包） | ✅ |
| claude-handoff | mattpocock/skills（skills-lock） | 未核实 |  |
| code-review | mattpocock/skills（skills-lock） | 未核实 |  |
| codebase-design | mattpocock/skills（skills-lock） | 未核实 |  |
| cookie-debugging | chrome-devtools-mcp@1.17.0（npm tarball `skills/cookie-debugging`） | BSD-3-Clause（随包） | ✅ |
| debug-optimize-lcp | chrome-devtools-mcp@1.17.0（npm tarball `skills/debug-optimize-lcp`） | BSD-3-Clause（随包） | ✅ |
| design | 未核实（本次未触碰） | MIT |  |
| design-system | 未核实（本次未触碰） | MIT |  |
| diagnosing-bugs | mattpocock/skills（skills-lock） | 未核实 |  |
| docx | anthropics/skills（skills-lock） | Proprietary. LICENSE.txt has complete terms |  |
| domain-modeling | mattpocock/skills（skills-lock） | 未核实 |  |
| find-skills | vercel-labs/skills（skills-lock） | 未核实 |  |
| frontend-design | anthropics/skills @ c82f95b（skills-lock） | Complete terms in LICENSE.txt |  |
| gemini-frontend-design | google-gemini/demolab @ 6a5e364（skills-lock） | Apache-2.0 |  |
| git-guardrails-claude-code | mattpocock/skills（skills-lock） | 未核实 |  |
| grill-me | mattpocock/skills（skills-lock） | 未核实 |  |
| grill-with-docs | mattpocock/skills（skills-lock） | 未核实 |  |
| grilling | mattpocock/skills @ 6f7f783（skills-lock） | 未核实 |  |
| handoff | mattpocock/skills（skills-lock） | 未核实 |  |
| impeccable | github.com/pbakaus/impeccable @ e27f603（main，2026-12-18）· 仅 `.pi/skills/impeccable` 的 md | Apache-2.0 | ✅ |
| implement | mattpocock/skills（skills-lock） | 未核实 |  |
| implement-spec | mattpocock/skills（skills-lock） | 未核实 |  |
| improve-codebase-architecture | mattpocock/skills（skills-lock） | 未核实 |  |
| inspect-in-devtools | chrome-devtools-mcp@1.17.0（npm tarball `skills/inspect-in-devtools`） | BSD-3-Clause（随包） | ✅ |
| loop-me | mattpocock/skills（skills-lock） | 未核实 |  |
| memory-leak-debugging | chrome-devtools-mcp@1.17.0（npm tarball `skills/memory-leak-debugging`） | BSD-3-Clause（随包） | ✅ |
| migrate-to-shoehorn | mattpocock/skills（skills-lock） | 未核实 |  |
| oil-motion-effect | github.com/oil-oil/oil-ui @ 456e6cf（skills CLI 复制） | MIT | ✅ |
| prototype | mattpocock/skills（skills-lock） | 未核实 |  |
| research | mattpocock/skills（skills-lock） | 未核实 |  |
| resolving-merge-conflicts | mattpocock/skills（skills-lock） | 未核实 |  |
| retro | mattpocock/skills（skills-lock） | 未核实 |  |
| scaffold-exercises | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-matt-pocock-skills | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-pre-commit | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-ts-deep-modules | mattpocock/skills（skills-lock） | 未核实 |  |
| slides | 未核实（本次未触碰） | 未核实 |  |
| taste-design | google-labs-code/stitch-skills @ 347cd50（skills-lock） | 未核实 |  |
| tdd | mattpocock/skills（skills-lock） | 未核实 |  |
| teach | mattpocock/skills（skills-lock） | 未核实 |  |
| tech-resume-optimizer | 未核实（本次未触碰） | 未核实 |  |
| to-questionnaire | mattpocock/skills（skills-lock） | 未核实 |  |
| to-spec | mattpocock/skills（skills-lock） | 未核实 |  |
| to-tickets | mattpocock/skills（skills-lock） | 未核实 |  |
| triage | mattpocock/skills（skills-lock） | 未核实 |  |
| troubleshooting | chrome-devtools-mcp@1.17.0（npm tarball `skills/troubleshooting`） | BSD-3-Clause（随包） | ✅ |
| ui-styling | 未核实（本次未触碰） | MIT |  |
| ui-ux-pro-max | 未核实（本次未触碰） | 未核实 |  |
| wait-what | mattpocock/skills（skills-lock） | 未核实 |  |
| wayfinder | mattpocock/skills（skills-lock） | 未核实 |  |
| wizard | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-beats | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-for-agents | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-fragments | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-shape | mattpocock/skills（skills-lock） | 未核实 |  |

#### ~/.pi/agent/skills（42 个技能目录）

| 名称 | 来源 | 许可证 | 本次新增 |
|---|---|---|---|
| ask-matt | mattpocock/skills（skills-lock） | 未核实 |  |
| circus | 未核实（本次未触碰） | 未核实 |  |
| claude-handoff | mattpocock/skills（skills-lock） | 未核实 |  |
| code-review | mattpocock/skills（skills-lock） | 未核实 |  |
| codebase-design | mattpocock/skills（skills-lock） | 未核实 |  |
| diagnosing-bugs | mattpocock/skills（skills-lock） | 未核实 |  |
| docx | anthropics/skills（skills-lock） | Proprietary. LICENSE.txt has complete terms |  |
| domain-modeling | mattpocock/skills（skills-lock） | 未核实 |  |
| feature-council | 未核实（本次未触碰） | 未核实 |  |
| find-skills | vercel-labs/skills（skills-lock） | 未核实 |  |
| git-guardrails-claude-code | mattpocock/skills（skills-lock） | 未核实 |  |
| grill-me | mattpocock/skills（skills-lock） | 未核实 |  |
| grill-with-docs | mattpocock/skills（skills-lock） | 未核实 |  |
| grilling | mattpocock/skills @ 6f7f783（skills-lock） | 未核实 |  |
| handoff | mattpocock/skills（skills-lock） | 未核实 |  |
| implement | mattpocock/skills（skills-lock） | 未核实 |  |
| implement-spec | mattpocock/skills（skills-lock） | 未核实 |  |
| improve-codebase-architecture | mattpocock/skills（skills-lock） | 未核实 |  |
| loop-me | mattpocock/skills（skills-lock） | 未核实 |  |
| migrate-to-shoehorn | mattpocock/skills（skills-lock） | 未核实 |  |
| pr-quick-read | 未核实（本次未触碰） | 未核实 |  |
| prototype | mattpocock/skills（skills-lock） | 未核实 |  |
| research | mattpocock/skills（skills-lock） | 未核实 |  |
| resolving-merge-conflicts | mattpocock/skills（skills-lock） | 未核实 |  |
| retro | mattpocock/skills（skills-lock） | 未核实 |  |
| scaffold-exercises | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-matt-pocock-skills | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-pre-commit | mattpocock/skills（skills-lock） | 未核实 |  |
| setup-ts-deep-modules | mattpocock/skills（skills-lock） | 未核实 |  |
| tdd | mattpocock/skills（skills-lock） | 未核实 |  |
| teach | mattpocock/skills（skills-lock） | 未核实 |  |
| to-questionnaire | mattpocock/skills（skills-lock） | 未核实 |  |
| to-spec | mattpocock/skills（skills-lock） | 未核实 |  |
| to-tickets | mattpocock/skills（skills-lock） | 未核实 |  |
| triage | mattpocock/skills（skills-lock） | 未核实 |  |
| wait-what | mattpocock/skills（skills-lock） | 未核实 |  |
| wayfinder | mattpocock/skills（skills-lock） | 未核实 |  |
| wizard | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-beats | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-for-agents | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-fragments | mattpocock/skills（skills-lock） | 未核实 |  |
| writing-shape | mattpocock/skills（skills-lock） | 未核实 |  |

---

## 附录 B：核实证据（本轮实际执行）

npm（`npm view <pkg> version repository.url license`）：

```
@playwright/mcp        version = '0.0.88'   repository.url = 'git+https://github.com/microsoft/playwright-mcp.git'   license = 'Apache-2.0'
chrome-devtools-mcp    version = '1.17.0'   repository.url = 'git+https://github.com/ChromeDevTools/chrome-devtools-mcp.git'  license = 'BSD-3-Clause'
ux-ui-agent-skills     version = '3.1.1'    repository.url = 'git+https://github.com/plugin87/ux-ui-agent-skills.git'   license = 'MIT'
                       bin = { 'ux-ui-mcp': 'mcp/server.mjs', 'ux-ui-skills': 'bin/cli.js', 'ux-ui-agent-skills': 'bin/cli.js' }
skills                 version = '1.11.0'   repository.url = 'git+https://github.com/vercel-labs/skills.git'            license = 'MIT'
transitions-dev        version = '0.3.0'    repository.url = 'git+https://github.com/Jakubantalik/transitions.dev.git'   license = 'MIT'（仅工具链）
impeccable             version = '4.13.16'  repository.url = 'git+https://github.com/pbakaus/impeccable.git'            license = 'Apache-2.0'
@playwright/cli        version = '0.1.27'   repository.url = 'git+https://github.com/microsoft/playwright-cli.git'      license = 'Apache-2.0'
@axe-core/playwright   version = '4.14.1'   license = 'MPL-2.0'
```

GitHub 仓库存在性（`git ls-remote --heads`，全部返回真实分支）：`pbakaus/impeccable`、`plugin87/ux-ui-agent-skills`（`main` = `d0ee2fa38edea5eba0b3d3a4a43f6b7e9ab923a6`）、`vercel-labs/agent-skills`、`Jakubantalik/transitions.dev`、`oil-oil/oil-ui`、`ChromeDevTools/chrome-devtools-mcp`、`microsoft/playwright-mcp`、`vercel-labs/skills`。
（GitHub REST API 未认证配额已耗尽：`API rate limit exceeded for 23.247.137.168`，故未取 `full_name`/`stargazers_count`。）

许可证原文（`raw.githubusercontent.com`）：

```
pbakaus/impeccable/main/LICENSE                       200  "Apache License / Version 2.0, January 2004"
plugin87/ux-ui-agent-skills/main/LICENSE              200  "MIT License / Copyright (c) 2026 Thientan Soparat"
oil-oil/oil-ui/main/LICENSE                           200  "MIT License / Copyright (c) 2026 oil-oil"
Jakubantalik/transitions.dev/main/LICENSE             200  "Transitions.dev License / Copyright (c) 2026 Jakub Antalik / Transitions.dev"（自定义条款）
vercel-labs/agent-skills/main/LICENSE                 404  （全仓无 LICENSE 文件；仅 README 写 "## License / MIT"）
```

已克隆仓库的提交：`pbakaus/impeccable` = `e27f603ee6259fd7a7bc1429b9006a1bb3f16bca`（2026-12-18）；`vercel-labs/agent-skills` = `18e8440f8e9eebe072fe1617bf19af957e942a97`（2026-12-11）；`Jakubantalik/transitions.dev` = `cb28b017e304859116f47d4758e429fe27b69ba7`（2026-12-17）；`oil-oil/oil-ui` = `456e6cf29db8a19c5d709aaedd8f11e5b03448c0`（skills-lock 记录）。

ux-ui-gates 手工 stdio 探针（`/tmp/r08/mcpprobe.mjs`，未写入任何项目文件）：

```
initialize: {"name":"ux-ui-agent-skills","title":"UX/UI design system gates","version":"3.1.1"} proto 2025-06-18
tools: list_gates, run_gate, review_ui, get_doctrine, get_design_system, get_tokens
list_gates: "25 gates. 18 open a real browser; the rest read files."
run_gate check_no_emoji -> exited 9009  "Python was not found ..."            (isError=true)
run_gate verify_states  -> exited 1     "playwright not installed: REQUIRED, FAILING"  (isError=true)
```
