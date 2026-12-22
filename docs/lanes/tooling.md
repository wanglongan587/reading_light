# Lane · tooling（设计质量门禁接线 + AGENTS.md）

分支 `pi-subagents/tooling-916c027-2378-s0-t0`，worktree `E:/worktrees/reading_light/pi-worktree-916c0273-598a-4205-8c85-64b5180bb2c8-s0-0`，Playwright 端口 `GLOW_E2E_PORT=4291…4295`（本 lane 只读跑既有项目）。

## 做了什么

1. **仓库根 `AGENTS.md`（新建）** — 给所有 coding agent 的项目契约，短句、命令式、每条可验证。结构：
   - §0 真源与生成物：优先级（用户指令 > DESIGN.md v2.4 > UI_TRIAGE_CONTRACT > 本文件 > 任何 skill/MCP/通用最佳实践）；`crates/core/src/bridge.rs` 冻结 v1；生成物不得手改；结论必须来自真实渲染。
   - §1 不许改的品牌识别：纸/墨/强调色体系不得替换；每套只一个强调色、HSL 饱和度 < 80%；禁霓虹/发光/渐变堆叠/纯黑底/彩虹描边；禁 emoji 标题、宠物、徽章胶囊、排名、完读编号、装饰双语眉题、打卡连胜、庆祝动效、成功 Toast、运营横幅；字体只有两套角色；显式钉死「`frontend-design` / `gemini-frontend-design` 会把暖纸面判成 AI 痕迹，那是既定品牌识别」。
   - §2 动效：只动 `transform`/`opacity`/`clip-path`、140–200ms、`cubic-bezier(0.22,1,0.36,1)`、静止态 0 FPS、禁 `transition: all` 与动效库（含 GSAP）。
   - §3 电台着色器：禁第三方着色器代码（Shadertoy 默认 CC BY-NC-SA、The Book of Shaders、shader-skills 的 `glsl/`），新文件必须带来源声明并跑 `node scripts/check-shader-origin.mjs`。
   - §4 原生面：书房/手账/导航/设置/抽屉/纸签只用 Rust GPUI，禁 HTML/CSS/Shader/WebGL；正文一个 EPUB WebView、电台独立 WebView、两者不同时挂载。
   - §5 密度与进度：不新增常驻控件（书房 ≤6 / 书页 ≤4 / 专注 ≤2 / 手账 ≤5 / 锁态 ≤3）；全书进度只有正文页脚一处。
   - §6 改 UI 必跑门禁表（按改动类型给命令）+ 「变绿只能修实现或登记带删除条件的豁免」+ 共享 `web/node_modules` 禁 `npm install`/`npm ci`。
   - §7 本机 skills 使用边界：`ui-ux-pro-max` 只当令牌对照器/UX 检索器（允许 `--tokens dtcg|css`、`--domain ux|icons|style`、`--rtl`；禁 `--motion` 与 `--domain gsap`；只用 `python`）；`taste-design` 的 perpetual micro-motion 不适用；`impeccable` 只用 markdown、**不要执行 `npx impeccable install`**；`shader-skills` 只借方法不借代码；`design`/`banner-design` 的云端图像生成不进产品；禁 superdesign 类上传 UI 的设计代理与 Figma 社区「免 Key」fork；`skills` CLI 前 `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`。
   - §8 pi-mcp-adapter 看护项：7.0.1 的 Windows 链接注入修复仍在 `[Unreleased]` → 新版即升；升级前不接需要 OAuth 的 MCP 服务器、不加 `autoAuth`、不加 `url` 型远程服务器；Pi 忽略 `allowed-tools`。

2. **`scripts/verify-skills.mjs`（新建，零依赖 Node ≥ 22）** — 本机技能完整性门禁。
   - 算法 = skills lockfile v2（收集文件、跳过 `metadata.json`/`.git`/`__pycache__`/`__pypackages__`、跟随符号链接并跳过断链/环/超出技能目录范围、相对路径 `/` 分隔、文本 CRLF→LF、按 UTF-8 路径字节排序、`path NUL 十进制长度 NUL 内容` 喂进同一个 SHA-256）。函数：`collectFiles()` / `hashEntries()` / `hashSkillDir()`。
   - 每次运行**先跑三组官方测试向量自检**（`selfTest()`），不通过即退出码 2 拒绝下结论；`--self-test` 只跑自检。
   - 对 `~/.agents/skills` 与 `~/.pi/agent/skills` 下每个含 `SKILL.md` 的技能目录算哈希，与 `docs/review/skills-baseline.json` 比对；新增 / 缺失 / 被改写 / 结构异常分别报告。
   - 退出码：0 一致（或首次运行写出基线）｜1 漂移｜2 读取失败（根目录不可读、基线无法解析、自检失败）。
   - 参数：`--root`（可重复）、`--baseline`、`--update-baseline`、`--self-test`、`--quiet`。
   - 首次运行已生成 `docs/review/skills-baseline.json`（110 个技能，含本机绝对根路径）。

3. **`scripts/check-shader-origin.mjs`（新建，零依赖）** — `web/src/radio/shaders/` 来源门禁。
   - 规则一：每个文件前 100 行注释里必须有来源声明（`自研` / `原创` / `@origin` / `independent implementation` / `written for this project` / `no third-party shader code` / `original work`）。
   - 规则二：具名第三方特征零命中（Shadertoy 的 `mainImage`/`iChannel*`/`iTime`/`iResolution`/`iMouse`/`iFrame`/`iDate`/`iSampleRate`；`Heartfelt`/`Seascape`/`ProteanClouds` 等；第三方库函数 `tonemapAgX`/`pcg3d`/`pcg4d`/裸 `fbm`/`sdRoundCone`/`sdRoundedBox`/`sdBoxFrame` 等）。
   - 规则三：任何提到 shadertoy / the book of shaders / creativecommons 许可的注释行即违规。
   - 规则四：`sd[A-Z]*` 家族必须在脚本的 `SELF_AUTHORED` 登记处逐个登记（当前登记 `sdRoundBox`@`common.ts`、`sdSegment`@`rainGlass.ts`）；未登记按疑似第三方库函数失败，登记了却找不到按「登记腐烂」失败。
   - 退出码：0 通过｜1 违规｜2 读取失败。参数：`--dir`、`--quiet`。

4. **`Taskfile.yml`** — 新增 `check:tokens-build`（`node scripts/tokens-build.mjs --check`）与 `check:shaders`；`ci` 任务补 `check:tokens-build` / `check:contrast` / `check:tokens` / `test:a11y`，并在 desc 里注明 visual 基线与机器绑定、不进 `ci`。**未改任何其它 task**（含 `test:all`）。

5. **`.github/workflows/ci.yml`** — 接线：
   - `changes` 新增 `design` 输出与过滤器（`design/**`、`scripts/tokens-build.mjs`、`scripts/check-contrast.mjs`、`scripts/check-token-drift.mjs`）。
   - 新 job `design-gates`（**阻塞**）：ubuntu + node 22，零依赖跑 `tokens-build --check`、`check-contrast --quiet`、`check-token-drift --quiet`；触发条件含 `design` / `web` / `rust`（令牌真源同时被生成的 CSS 与 Rust 手写常量消费）。
   - 新 job `web-a11y`（**阻塞**）：ubuntu-24.04，fixtures → `npm ci` → `playwright install` → `--project=a11y`，失败上传 `web/test-results/`。
   - 新 job `web-visual`（**非阻塞**，`continue-on-error: true`，windows-latest，注释写明基线与机器绑定、仓库只有 `-win32` 基线、不进 `ci-ok`、禁止 CI 跑 `--update-snapshots`）。
   - `ci-ok` 的 `needs` 与 `RESULTS` 加入 `design-gates` 与 `web-a11y`（不含 `web-visual`）。**其它 job 行为未改**。

6. **`docs/review/web-interface-checklist.md`（新建）** — 11 个类目的自持检查单（Focus States / Animation / Typography / Dark Mode & Theming / Locale & i18n / Forms / Images / Performance / Accessibility / Security / Tooling），每类 3–6 条可勾选条目 + 本项目对应命令。文件头如实记录来源（`vercel-labs/web-interface-guidelines` commit `434b7f9…` 的 `command.md`，SHA-256 `d246b026…`）、许可状态（README 声明 MIT 但 `LICENSE` 两次 404 → **不安装原技能**，只保留改写后的检查项）与类目差异（上游快照实际 16 个小节；`Security`/`Tooling` 是本项目自加）。

7. **`docs/DESIGN_REVIEW.md`** — 追加 §7「门禁接线现状」：每个门禁的本地入口 / CI job / 是否阻塞 / 失败意味着什么，加 4 条治理规则（禁 CI 跑 `--update-snapshots`、变绿只能修实现或登记带删除条件的豁免、失败必须留证据、退出码语义写在脚本头）。

## 为什么

- 门禁「建好但没接线」：R12 摘要 1 与 §发现 1、差距 D1/D2 —— `.github/workflows/ci.yml` 与 `Taskfile.yml` 的 `ci` 都没有 `tokens-build --check` / `check-contrast` / `check-token-drift` / `--project=a11y` / `--project=visual`。本 lane 只接线，不新增门禁实现。
- AGENTS.md 的必要性：R12 §发现 18（本仓库根**没有** `AGENTS.md`，agents.md 的「最近文件优先」约定）与 R11 §C 的 8 条契约；尤其 R11 §14 与「矛盾 1」——两个已装技能会主动把暖纸面判成 AI 痕迹，必须在契约里钉死。
- skills 使用边界：R11 摘要 4/5、§4（`--motion` 会附 GSAP 片段；GSAP 为 no-charge 非开源许可、无 provenance）、§8（impeccable 引擎以 `optionalDependencies` 落下 `@impeccable/cli-windows-x64`）、§5（shader-skills 的 GLSL 库禁止进 `web/src/radio/`）、§6（superdesign 必然上传 UI）、§9（Figma 免 Key fork）、§2（adapter 7.0.1 的 Windows 注入修复未发布）。
- `verify-skills.mjs`：R11 §3（lockfile v2 哈希算法公开可复算 + 三组测试向量）与 §A、建议 P1-5。
- `check-shader-origin.mjs`：R11 摘要 3、§D 表中「§1 雨窗为自研，不含第三方着色器代码 → 可执行检查」一行、建议 P0-2。
- 视觉门禁非阻塞：R12 §发现 9（Playwright 官方：渲染受 OS/浏览器版本/设置/硬件/**电源**影响，基线只在生成它的机器有效）与「矛盾 3」。
- 自持检查单而非安装技能：R11 §7 与「不推荐清单」（许可缺口未闭合 → 抄写类目）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `node scripts/verify-skills.mjs --self-test` | 三组官方向量全部命中：`e3b0c442…`（空目录）、`93c36952…`（`SKILL.md`=`# hi\n`）、`b22c4d22…`（`SKILL.md`=`a\n` + `docs/b.md`=`b\n`），exit 0 |
| `node scripts/verify-skills.mjs`（首次） | 「首次运行，已生成基线：docs\review\skills-baseline.json（110 个技能）」，exit 0，耗时约 2.9s |
| `node scripts/verify-skills.mjs --quiet`（复跑） | 「110 个技能（agents + pi）；新增 0；缺失 0；被改写 0；结构异常 0」+ OK，exit 0 |
| 漂移夹具（`--root /tmp/vs-fixture/root --baseline …`） | 改写 beta / 新增 gamma / 删除 alpha 后：`ADDED root/gamma`、`MISSING root/alpha`、`MODIFIED root/beta 基线 9deb3fa4b24f… → 现在 d7c38633ec24…`、`STRUCT root/no-skill-md`，exit 1；根目录不存在 → exit 2；基线不是 JSON → exit 2 |
| `node scripts/check-shader-origin.mjs` | `6 个着色器文件；2 个来源声明齐全；2 个自写 sd* 登记（0 个腐烂）；4 处违规`，逐条 `FAIL common.ts:1 / healing.ts:1 / hearthEmber.ts:1 / moonlitCaustics.ts:1 missing-origin-declaration`，exit 1 |
| `node scripts/check-shader-origin.mjs --dir nope` | `读取失败：…（ENOENT）`，exit 2 |
| `node scripts/tokens-build.mjs --check` | `OK: generated artifacts are up to date.`，exit 0 |
| `node scripts/check-contrast.mjs --quiet` | `218 pairs checked across 9 spaces; 0 failing; 65 color tokens, 0 unchecked`，exit 0 |
| `node scripts/check-token-drift.mjs --quiet` | `70 个槽位逐一比对（9 套空间）；0 处漂移；65 个颜色令牌，1 个显式豁免，0 个未覆盖`，exit 0 |
| `task --list` | 列出新增 `check:tokens-build`、`check:shaders`；`ci` 的 desc 已更新（Taskfile 语法由 task 本身解析通过） |
| YAML 结构核对（`pyyaml` 临时装在 `/tmp/pyyaml`，未进仓库） | `jobs: ['changes','rust-crates','e2e-integration','gpui-ui','design-gates','web-e2e','web-a11y','web-visual','smoke-windows','ci-ok']`；`changes outputs` 含 `design`；`ci-ok needs` 含 `design-gates`/`web-a11y`；`web-visual.continue-on-error = True` |
| `GLOW_E2E_PORT=4294 npx playwright test --project=a11y` | **2 passed**（27.8s）：阅读面 0 violation / 0 incomplete / 19 passing；电台页 0 violation / 1 incomplete（`#fm-readout`、`#volume-readout` 的 color-contrast 需人工复核）/ 22 passing |
| `GLOW_E2E_PORT=4295 npx playwright test --project=visual` | **8 passed**（2.3m），本机（win32）与 8 张基线全部一致 |
| `GLOW_E2E_PORT=4292 npx playwright test --project=reader` | 51 passed / **1 failed**：`stage05 P2-03 … <=140ms/<=180ms timing budgets`（release→pill 延迟断言，本机多 lane 并行负载下超时；与本 lane 改动无关，本 lane 未改任何 `web/**`） |
| `cargo fmt --all -- --check` | 干净（本 lane 未改任何 Rust 文件，`git status` 只有 6 个自有文件 + 1 个新基线） |
| `cd web && npm run build` | `tsc --noEmit` + esbuild 通过，`git status` 中 `web/dist` 无差异（未被本 lane 改动） |

截图：无（本 lane 不改界面；原生窗口自检未触发）。

## 规格增量（需要写进 DESIGN.md 的条文）

1. **§1 / §6.2「不含第三方着色器代码」补一条可执行条款**：着色器文件必须带来源声明，`node scripts/check-shader-origin.mjs` 是该条文的门禁（当前 4 个文件待补声明，见「需要别人配合」）。
2. **治理节（若采纳 R12 §F1 的宪章化）**：声明 `AGENTS.md` 是 agent 契约、门禁清单与阻塞/非阻塞状态见 `docs/DESIGN_REVIEW.md` §7；修订 DESIGN.md 时必须在同一 PR 内传播到 `AGENTS.md`、`docs/DESIGN_REVIEW.md`、`scripts/check-*.mjs`。
3. **视觉基线治理**：基线只在生成它的机器有效（R12 §发现 9），需要指定「基线机」并写明机器指纹（OS、Chromium 构建、GPU/软件 GL、电源、分辨率）；`--update-snapshots` 禁止在 CI 运行。
4. **命中区口径裁决记录**（R11 §D「冲突保留」）：门禁以 DESIGN §2.3 的桌面 32×32 / 触控 44×44 为准，WCAG 2.5.8 的 24×24 视为合规底线、web.dev 的 48×48 视为外部建议，不因外部建议改契约。

## 风险与未完成

1. **`check-shader-origin` 当前是红的**（4 个文件缺来源声明），因此**没有接进 CI**，只在 `task check:shaders` 提供。补齐声明后由主会话决定是否并入 `design-gates`。
2. **a11y 已成为阻塞门禁，但它的开书轮询在高负载下会超时**：本机第一次整跑时阅读面用例失败（`opened` 事件 30s 轮询超时，页面显示「这一页暂时没有打开」），随后单跑与整跑两次都通过。CI runner 通常比本机（多 lane 并行）空闲，但这条 flaky 风险应当记录。
3. **`web-visual` 在 windows-latest 上很可能长期红**：基线是在本机生成的，字体（`Noto Serif SC` 打头）与 GPU/软件 GL 环境都不同。已按要求设为非阻塞，但「长期红」会降低信号价值；需要基线机或 Linux 基线才能变成真门禁。
4. **`docs/review/skills-baseline.json` 与机器绑定**（含 `C:\Users\10741\…` 绝对路径）；换机器或升级技能后必须 `--update-baseline`。它只做本机供应链校验，不进 CI。
5. **R11 §A 的第二组测试向量有一个字符转录错误**：报告写 `93c36952…bb0dd1acaf…`，官方 `skills` README 原文是 `93c36952…bb0dd1ecaf…`（脚本按官方值自检通过）。建议后续修订 R11。
6. **`SELF_AUTHORED` 登记是判断而非事实**：`sdRoundBox`（`common.ts`）与 `sdSegment`（`rainGlass.ts`）是通用教科书式 SDF 公式，脚本把它们登记为本项目自写；若主会话认为「与 iq 风格同名同式」仍需处置，请在门禁登记处改判。
7. 未改 `test:all`（任务只要求同步 `ci`）；未改 README（按要求交主会话）。

## 需要别人配合

1. **radio lane**：`web/src/radio/shaders/` 的 `common.ts` / `healing.ts` / `hearthEmber.ts` / `moonlitCaustics.ts` 各补一句来源声明注释（例：`* Technique (written for this project, no third-party shader code).`），放在文件头 100 行内；补齐后 `node scripts/check-shader-origin.mjs` 应为 exit 0。
2. **web-quality lane**：`web/tests/a11y.spec.ts` 的 `openBook()` 里 `opened` 轮询 30s 在高负载下不够；既然 a11y 现在是阻塞门禁，建议加预算或加一次重试，并保留失败截图。
3. **主会话**：① 更新 README「验证与测试」（新增 `task check:tokens-build` / `check:shaders` / `test:a11y` / `test:visual` 与三个新 CI job，`test:all` 不再等于「以上全部」）；② 决定 `test:all` 是否也补 `check:contrast` / `test:a11y`；③ 决定 `check:shaders` 何时进 `design-gates`；④ 指定视觉基线机。
4. **reader lane**（仅记录）：`web/tests/reader.spec.ts` 的 `stage05 P2-03` ≤140ms 时序断言在并行负载下会红，本 lane 未改动其代码。
