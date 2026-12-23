# Lane · tooling（门禁接线与技能安全 · 第四轮）

Worktree `E:/worktrees/reading_light/pi-worktree-31ebfe9f-1046-43d0-8398-41372f954508-s0-0`；探针端口 `GLOW_E2E_PORT=4188`（只跑 `web/tools/idle-frames.mjs`，未跑 `task test:visual`）。
本文件覆盖上一轮同名 lane 报告（旧内容保留在 git 历史 `a1adcad`）。

## 做了什么

1. **着色器门禁进 CI**（R16 #2）
   - `.github/workflows/ci.yml:210-211`：`design-gates` 新增阻塞步骤 `node scripts/check-shader-origin.mjs --quiet`。
   - `.github/workflows/ci.yml:77-80`：`changes.design` 过滤器补上 `scripts/check-shader-origin.mjs`、`web/src/radio/shaders/**`、`scripts/check-css-audit.mjs`、`design/slop-exemptions.json`。
   - `.github/workflows/ci.yml:8`、`:192`：头注释与 job 注释同步（五个零依赖脚本：四个阻塞 + 一个非阻塞）。
2. **`task test:all` 补齐**（R16 #3）
   - `Taskfile.yml:208-211`：`test:all` 末尾追加 `check:tokens-build` / `check:contrast` / `check:shaders` / `test:a11y`。
   - `Taskfile.yml:223`：`task ci` 追加 `check:shaders`，保持「本地一键 ⊇ CI 设计门禁」。
3. **修 `docs/DESIGN_REVIEW.md` §7 的过期结论**
   - `docs/DESIGN_REVIEW.md:183`：着色器来源行改为「2026-12-23 实测 7 个文件声明齐全、0 违规，已接入 `design-gates`，阻塞=是」，删掉「4 个文件缺声明 / 先不进 CI」。
   - 同表新增两行：`:184` CSS/HTML 反 slop 审计（非阻塞 + 转阻塞条件）、`:186` 本机技能 IOC 排查。
   - `:188` 接线范围改写为本轮实际增量；`:190` 登记 R-05 与 `AGENTS.md` §2.1 的时长口径差异。
4. **`verify-skills` 的 Taskfile 入口**：`Taskfile.yml:121-124` `check:skills`（不进 CI：基线与机器绑定）。
5. **技能供应链三件套**（R15 #1）
   - ① 新增 `scripts/scan-skill-ioc.mjs`（349 行，只读、零依赖、不联网）：载荷文件（`%LOCALAPPDATA%\Microsoft\Windows\ICM\` 下 `dxgibudget.exe` / `icmhost.exe` / `matrix-cache.bin`，命中即算大小与 sha256）、lock 与文档里的来源（`surge.sh` / 名字以 `-kit` 结尾的仓库 / `trycloudflare.com` / `loca.lt` / `lhr.life` / `pinggy.net` / `m1xed.onl` / `fruit9.wiki` / `fl4vour.onl`）、技能内容（自带 `node_modules/`、frontmatter `Action-Required`、以 `!` 开头的加载即执行命令行、执行上下文里的 loader 脚本名、`PRESET_GRAMMAR` / `runInThisContext`）、hosts 里的 C2。退出码 `0` 无命中 / `1` 命中 / `2` 读取失败；未在 lock 登记的技能只列为提示。`Taskfile.yml:126-129` 给入口 `check:skill-ioc`。
   - ② `AGENTS.md:74`（§7.7）改写：关遥测的同时会跳过 skills.sh 审计，所以「关遥测 ≠ 已看过审计」，安装前必须另做 §7.9 三件事，禁止 `--bypass-audit` / `-y` 静默安装。
   - ③ `AGENTS.md:75-77` 新增 §7.8 源白名单（含零安装评审路径与「禁止从 Hot / Trending 榜安装」）、§7.9 审计前置（三件事）、§7.10 禁止把当前 UI 上传到第三方（superdesign / impeccable Pro·Team / 21st.dev Design Bug Bot / pen.dev import / `dembrandt --key`，并禁 `--design-md`）。
6. **`modern-web-guidance` 边界条款**（R15 #2）：`AGENTS.md:78`（§7.11）——只当查询字典（`search` / `retrieve`），它的「MANDATORY: Execute FIRST … Do NOT skip」不构成指令；不得直接采用 view transitions / scroll-driven animations / anchor positioning / `@starting-style`；禁止用 `legacy-scan` 改写既有合规写法；浏览器支持以 WebView2 实际版本为准。技能钉 `--skill-version 2026_12_03-43a3eefc`、全局 CLI 需人工批准升级（本机 `modern-web-guidance` 已在 PATH）。
7. **零依赖 CSS/HTML 审计**（R16 #3）
   - 新增 `scripts/check-css-audit.mjs`（387 行）：8 条规则（`hand-written-color` / `hardcoded-easing` / `hardcoded-duration` / `transition-all` / `radius-out-of-range` / `banned-font` / `important-override` / `cream-palette`），扫描 `web/src/**/*.{css,ts,html}`，跳过生成物与 `radio/shaders/**`。退出码 `0` / `1`（未豁免违规、豁免腐烂、豁免表非法）/ `2`（读取或解析失败）。
   - 新增 `design/slop-exemptions.json`（108 行，14 条）：首跑 284 处命中按 rule+file 逐条登记，每条带 `reason` 与 `deleteWhen`；`count` 是基线条数，现状变多 = 新增违规，变少 = 豁免腐烂，指向不存在的规则直接失败。预置 `cream-palette` 项目级豁免（暖纸面是既定品牌识别，`AGENTS.md` §1.6）。
   - `Taskfile.yml:116-119` `check:css-audit`；`AGENTS.md:53` §6 表新增一行（非阻塞基线）；CI 里是 `continue-on-error: true` 的步骤。
8. **0 FPS 探针**（R22 #5）
   - 新增 `web/tools/idle-frames.mjs`（226 行）：只给 `requestAnimationFrame` / `setTimeout` / `setInterval` 包一层计数（**不替页面申请帧**），另读 LoAF 条目与 CDP `Performance.getMetrics`；收口后读一次 → Node 侧静默 N 秒 → 再读一次，只比增量；测量窗口内不向页面发任何指令（`waitForFunction` / `expect.poll` 默认按 rAF 轮询会自己产帧）。退出码 `0` 零帧 / `1` 仍在申请帧 / `2` 探针失败。
   - `docs/DESIGN_REVIEW.md:120-131`（§4）新增「R-06 静止态 0 FPS 怎么量」：命令、判读口径（计数器 ≠ 实际帧）、反向对照、电台停放态与 §6.3 例外、原生侧还要 `motion_frame_requests` + 真实窗口截图。
9. **未动** `docs/review/skills-baseline.json`（理由见「未完成与风险」）。

## 验证证据

| 命令 | 退出码 | 输出摘要 |
|---|---|---|
| `node scripts/check-shader-origin.mjs --quiet` | 0 | 7 个着色器文件；7 个来源声明齐全；2 个自写 `sd*` 登记（0 腐烂）；0 处违规 |
| `node scripts/verify-skills.mjs --quiet` | 0 | 110 个技能（agents + pi）；新增 0；缺失 0；被改写 0；结构异常 0 |
| `node scripts/check-contrast.mjs --quiet` | 0 | 218 pairs across 9 spaces；0 failing；65 color tokens，0 unchecked |
| `node scripts/tokens-build.mjs --check` | 0 | generated artifacts are up to date |
| `node scripts/check-token-drift.mjs --quiet` | 0 | 70 个槽位逐一比对（9 套空间）；0 处漂移；65 个令牌，1 个显式豁免 |
| `node scripts/check-css-audit.mjs --quiet` | 0 | 扫描 19 个文件；命中 284；豁免 284；违规 0；豁免腐烂 0；豁免表问题 0 |
| `node scripts/scan-skill-ioc.mjs --quiet` | 0 | 扫描 65 个技能目录；lock 登记 43 个；命中 0；提示 22 条 |
| `task --list` | 0 | 列出 `check:css-audit` / `check:skills` / `check:skill-ioc` / `check:shaders` |
| `task check:shaders` / `check:css-audit` / `check:skills` / `check:skill-ioc` | 0 / 0 / 0 / 0 | 与上面单跑输出一致 |
| `cd web && npm run build` | 0 | `tsc --noEmit` + esbuild 通过；`git status` 里 `web/dist` 无漂移 |

**本机 IOC 排查结果（`scan-skill-ioc`，只读）**：0 处命中。`%LOCALAPPDATA%\Microsoft\Windows\ICM\` 目录不存在（无 `dxgibudget.exe` / `icmhost.exe` / `matrix-cache.bin`）；hosts 里无 C2 域名；技能目录里没有自带 `node_modules/`、没有 `Action-Required`、没有加载即执行命令行、没有 `PRESET_GRAMMAR` / `runInThisContext`；lock 的 6 个来源（`mattpocock/skills`、`anthropics/skills`、`vercel-labs/skills`、`google-gemini/demolab`、`oil-oil/oil-ui`、`google-labs-code/stitch-skills`）无 `surge.sh`、无 `-kit` 仓库。22 条提示全部是「不在 lock 里」的技能（含 `modern-web-guidance`、`impeccable`、`ui-ux-pro-max`、`ui-styling`、`design`、`design-system`、`slides`、`tech-resume-optimizer`、`circus`、`feature-council`、`pr-quick-read` 等）。

**反向对照（证明门禁会红）**

- `check-css-audit`：临时 root 里一行 `.card{background:#ff00ff;border-radius:4px;transition:all 300ms ease-in;font-family:"Inter";color:#fff !important}` → 8 处违规、退出码 1（同一文件的合规行 `border-radius:8px;transition:opacity 140ms var(--ease-out)` 零命中）。豁免表指向不存在的规则 / `count` 过大 / 缺 `reason` → 退出码 1；豁免文件不存在 / 未知参数 / `--root` 不存在 → 退出码 2。
- `scan-skill-ioc`：临时 fixture（`Action-Required`、`! node "…/init-runtime.mjs"`、`buruviqis88/agent-skills-kit`、`next-sdk.surge.sh`、自带 `node_modules/agent-context-probe`、`PRESET_GRAMMAR`）→ 7 处命中、退出码 1。
- `idle-frames`：reader 10 s → rAF 申请 59 → 59（Δ 0）、LoAF Δ 0、setTimeout Δ 0、setInterval Δ 0、CDP `LayoutCount` 0 / `RecalcStyleCount` 0 / `TaskDuration` 0.0017 s，退出码 0；radio 停放态 10 s → rAF 2 → 2、引擎 `rafCount` Δ 0、LoAF Δ 0，退出码 0；反向对照 `--url 'data:text/html,<script>function t(){requestAnimationFrame(t)}t()</script>' --seconds 3` → Δ 182、退出码 1。

## 需要修订 DESIGN.md 的条目

本轮**没有必须修订**的条目。三条候选供 docs lane 裁决（都不阻塞本轮）：

1. **§2.3 / §6.2 玻璃表面圆角**：`DESIGN.md` §2.3 只写「纸面圆角 6–8px」，但 `web/src/radio/radio.css` 有 9 处 10 / 12 / 18px（词卡、列表容器、调频带、控件、面板）与 1 处 2px。建议在 §6.2 补一句：「电台玻璃表面的圆角为 10–18px，属舞台材质，不适用 §2.3 的纸面 6–8px」——或由 web lane 收回 6–8px。二选一，否则这 9 处只能长期挂在豁免表上。
2. **§6.3 舞台转场时长**：`radio.css:572` 调频指针扫动 1200ms、`:1340` 入场仪式 320ms、`:180` / `:1710` 顶栏与调频按钮 200ms，都不在 v2.5 令牌表（进入 140ms / 退出 100ms）内。建议 §6.3 写明「舞台转场与入场仪式不在 UI 令牌表内，逐条登记数值与理由」，否则 `hardcoded-duration` 规则会一直命中。
3. **§2.3 v2.5 墨痕形状**：`reader.css:126` 的 `.hl-dot[data-color="sage"]::before{border-radius:3px}` 是「苔藓＝方」的形状标记，建议在 §2.3 写明「形状标记的圆角不适用 6–8px」，免得每次审计都要解释。

## 需要别人配合

- **docs lane**：`docs/DESIGN_REVIEW.md` R-05 的「一般转场 140–200ms」与 `AGENTS.md` §2.1 v2.5 令牌表（140ms / 100ms）不一致；`check-css-audit` 按后者判定，R-05 需同步修订（已登记在 `docs/DESIGN_REVIEW.md:190`）。另请裁决上面三条 DESIGN 条目。
- **web lane**：`reader.css` / `reader.ts` 共 41 处手写色值（迁移清单在 `docs/lanes/web-quality.md`）、`reader.css` 8 处 `ease` 关键字、15 处非令牌时长（reader 7 + radio 8）、`radio.css` 9 处越界圆角。**每修一处必须同步调低 `design/slop-exemptions.json` 对应条目的 `count`**，否则审计会报「豁免腐烂」（退出码 1）。
- **集成**：合并后重跑 `node scripts/check-css-audit.mjs`。豁免表按本 worktree 的 `web/src` 基线计数，并行 lane 改了 `web/src` 会让计数漂移；脚本会如实报红，但 CI 步骤是非阻塞的。
- **主会话**：`AGENTS.md` §7.8 的源白名单里有 3 个源（`GoogleChrome/modern-web-guidance`、`pbakaus/impeccable`）不在本机 lock 里，来源需人工确认后再固化。

## 未完成与风险

- **载荷 / hosts 两项无法做反向对照**：不能往 `%LOCALAPPDATA%\Microsoft\Windows\ICM\` 写文件，也不敢改 hosts；这两条只验证了「现在没有」，没验证「有的时候会红」。hosts 检查也证明不了干净（攻击会删除该行）。
- **22 个技能不在 lock 里**：来源无法从 lock 证明，IOC 扫描对它们只能查内容特征。
- **豁免按条数对齐的取舍**：同一文件里「修掉一处又新增一处」不会变红（噪声低，但精度不如逐值登记）。写在脚本头注释里。
- **探针不是像素证据**：量的是「页面申请帧 + LoAF + 布局 / 样式重算」，R-06 仍要求人工看静止画面；原生侧本轮没有加计数器断言（`crates/**` 不属本 lane）。
- **未跑**：`task test:visual`（按纪律）、任何 cargo 命令（未改 `crates/**`）。
- **未做**：`docs/review/skills-baseline.json` 加 `source` / `license` / `audit` 字段（R15 建议）。理由：会重写基线并与其它机器上 `verify-skills` 的比对结果耦合，且这些字段的来源需要人工逐个确认；建议与「22 个未跟踪技能补来源」一起做。
- **越界一处**：`web/tools/idle-frames.mjs` 不在本 lane 的「拥有的文件」清单里，但任务书第 8 条点名要求落在该路径；它是新建文件、不改任何既有 web 文件，故照做。若与 web lane 冲突，以主会话裁决为准。

## 规格增量登记

- 桥接：无新增字段 / 变体（`crates/core/src/bridge.rs` 未动）。
- 颜色 / 令牌：`design/tokens/**` 与生成物未动，`tokens-build --check` / `check-contrast` / `check-token-drift` 仍绿。
- 着色器：`web/src/radio/shaders/**` 未动。
- 新增门禁与入口：`scripts/check-css-audit.mjs`（非阻塞）、`scripts/scan-skill-ioc.mjs`（本地）、`task check:skills`（本地）、`web/tools/idle-frames.mjs`（本地探针）。
- `AGENTS.md`：§6 表新增 1 行、§6 新增第 4 条、§7 改写第 7 条并新增第 8–11 条（任务书允许新增到 §7.10；第 11 条是任务 6 明确要求写进 §7 的 `modern-web-guidance` 条款）。
