# AGENTS.md · 微光阅读 Glow Reading

给 coding agent 的项目契约。顺序：读本文件 → 读 `DESIGN.md` 相关章节 → 动手 → 跑第 6 节的门禁。

**优先级**　用户当前指令 > `DESIGN.md`（首行 `v2.4` + v2.5 就地修订） > `docs/UI_TRIAGE_CONTRACT.md` > 本文件 > 任何 skill / MCP / 通用最佳实践。

## 0　真源与生成物

1. `DESIGN.md`（v2.4）是视觉与交互的**唯一真源**。任何 skill、MCP、设计工具或"通用最佳实践"的输出都只是候选；与 `DESIGN.md` 冲突时以 `DESIGN.md` 为准，并把冲突写进你的报告「规格增量」一节，**不要私自改规格**。
2. `crates/core/src/bridge.rs` 是冻结的 v1 契约（DESIGN §7.1）。**不新增必需变体 / 必需字段、不改信封、不改 `BRIDGE_PROTOCOL_VERSION`**；**允许新增可选变体与在既有结构上追加可选字段**，但必须按 §7.1 的三个条件执行（① 缺省不传 / 不发，旧宿主与旧正文可安全忽略；② 重新生成 `web/src/bridge.generated.ts` 并通过 `task check:contracts`；③ 在 DESIGN §7.1 如实登记变体 / 字段名与用途）。
3. 生成物不得手改：`web/src/bridge.generated.ts`、`web/src/tokens.generated.css`、`crates/core/src/tokens.generated.rs`、`web/dist`。
4. 结论必须来自真实渲染或原生窗口。读源码推断、类型检查通过、计数器代替实际帧，都不算证据（`docs/DESIGN_REVIEW.md` §4）。
5. **项目级技能**　`.agents/skills/glow-design/SKILL.md` 是 `DESIGN.md` 的可执行摘要（组件树、首屏预算、令牌、0 FPS、门禁），任何改动 UI / 文案 / 动效 / 排版 / 颜色 / 图标 / 布局的任务先读它。它与本文件同源、条文一致；**两者冲突时以 `DESIGN.md` 为准**（本文件与该技能都不私自改规格）。已核对：本文件 §1–§7 与该技能无相互矛盾的条文，动效曲线一条已按 DESIGN §6.3 的 v2.5 令牌表对齐（见 §2.1）。
6. **修订传播**　修订 `DESIGN.md` 必须在同一次提交内传播到 `AGENTS.md`、`docs/UI_TRIAGE_CONTRACT.md`、`docs/DESIGN_REVIEW.md` 与相关 `scripts/check-*.mjs`；门禁清单与阻塞 / 非阻塞状态以 `docs/DESIGN_REVIEW.md` §7 为准。

## 1　不许改的品牌识别

1. 纸 / 墨 / 强调色体系（DESIGN §2.1 九套空间、§2.2 双极性语义色与四色墨痕）是既定品牌识别，**不得替换、不得"现代化"、不得为新页面新增第二个品牌色**。
2. 每套空间只有一个功能强调色，HSL 饱和度 < 80%。组件禁止硬编码单主题色；颜色一律走令牌或 `var(--…)` / `color-mix(in oklab, …)`。**唯一例外**：书房封面暖晕的固定锚点 `0xd8a65a`（DESIGN §2.2 v2.5 封面工艺条，不随主题）；其他组件不得援引。
3. 禁止：霓虹、发光投影、渐变堆叠、纯黑底（电台点云画布除外）、彩虹描边。
4. 禁止：emoji 标题、宠物 / 吉祥物 / 表情 / 火花 / 拖尾、徽章 / 胶囊 / 统计条、读者排名与虚构热度、任何完读编号（`#001` / `No.0001` / `NO.0007`）、装饰双语眉题、打卡连胜、庆祝动效、成功 Toast、运营横幅与封面墙（完整清单见 `docs/DESIGN_REVIEW.md` §2）。
5. 字体只有两套角色（DESIGN §2.3）。禁用 Inter、SimSun、Times New Roman、Georgia、Garamond、Palatino。
6. 已装的 `frontend-design` 与 `gemini-frontend-design` 会把"暖纸面 / 米色"判成 AI 痕迹。那是既定品牌识别，不是待修问题；不要据此换掉 paper / ink。

## 2　动效

1. 只动 `transform` / `opacity` / `clip-path`；几何一次提交。**曲线与时长以 DESIGN §6.3 的 v2.5 令牌表为准**：进入 140ms、退出 100ms，淡入 `--ease-out: cubic-bezier(.22,1,.36,1)`、位移 `--ease-move: cubic-bezier(.2,0,.38,.9)`、退出 `--ease-exit: cubic-bezier(.2,0,1,.9)`；本条原先的「140–200ms + 单一曲线」是 v2.4 之前的摘要，已被令牌表取代。
2. 禁止 `transition: all`、逐帧改宽高 / 边距、呼吸式骨架、装饰光标、持续指针追踪、无条件自调度。
3. 静止态严格 0 FPS（DESIGN §6.3，唯一例外是电台前台暂停呼吸）。减动时取消位移与缩放，只留 ≤ 100ms 淡入或立即呈现。
4. 禁止引入 GSAP、anime.js、framer-motion、Lottie 等动效库（GSAP 是 no-charge 非开源许可，且与 §6.3 冲突）。

## 3　电台着色器

1. `web/src/radio/shaders/` 只放本项目自研 GLSL（DESIGN §1、§6.2「不含第三方着色器代码」）。
2. 禁止拷入第三方着色器代码：Shadertoy（默认 CC BY-NC-SA）、The Book of Shaders、`gokayfem/shader-skills` 的 `glsl/` 库函数。
3. 新增或改动着色器文件时，在文件头注释里写来源声明（可用措辞：`自研` / `原创` / `@origin` / `independent implementation` / `written for this project` / `no third-party shader code`），并跑 `node scripts/check-shader-origin.mjs`。

## 4　原生面

1. 书房、手账、导航、设置、所有原生抽屉与纸签只用 Rust GPUI 的排版、线、静态填色与图像。禁止 HTML、CSS、Shader、WebGL 或隐藏舞台（DESIGN §1.1）。
2. 正文只用一个 EPUB WebView；电台是独立 WebView；两者不同时挂载可见视图。原生纸签与抽屉在 WebView **外**分配互不相交的矩形。

## 5　密度与进度

1. 不新增常驻控件。首屏预算（DESIGN §1.2）：书房 ≤ 6、书页 ≤ 4、专注 ≤ 2、手账 ≤ 5、手账锁态 ≤ 3。宽屏不加项。**听书期间书页预算为 5**（其中 1 项是「正在读」条，可关闭 / 停止 / `Esc` 即退，不进专注工具条；睡眠余量是它的子项、不另计）；非听书态仍为 4。
2. 全书进度只有正文页脚一处。禁止第二处进度、常驻播放条、计时胶囊。**例外**：听书期间的「正在读」条（DESIGN §1.2 v2.5 就地修订）不计为第二处进度，也不计为常驻播放条 / 计时胶囊；除此之外仍然禁止。

## 6　改 UI 必跑的门禁

| 改了什么 | 必跑 |
|---|---|
| `web/src/**` | `cd web && npm run build`；`task test:web`；`task test:a11y` |
| 任何颜色 / `design/tokens/**` | `node scripts/tokens-build.mjs --check`（漂移就跑 `node scripts/tokens-build.mjs` 重新生成并提交生成物）；`node scripts/check-contrast.mjs`；`node scripts/check-token-drift.mjs` |
| `web/src/radio/shaders/**` | `node scripts/check-shader-origin.mjs` |
| `crates/**` | `cargo fmt --all`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test -p glow-core --all-features --locked`；`cargo test -p glow-reading --features ui-test --locked` |
| 桥接字段 | `task check:contracts`；`cargo test -p glow-core --all-features --locked bridge` |
| 界面截图相关 | `task test:visual`（基线与机器绑定；`--update-snapshots` 只允许在基线机由人执行，CI 禁止运行）。基线机的机器指纹（OS、Chromium 构建、GPU 或软件 GL、电源模式、分辨率与缩放）必须随基线记录在案；未登记指纹的机器不得更新基线 |

1. 门禁退出码非 0 一律算未通过。变绿只有两条路：修实现，或登记带删除条件的豁免。**不得**放宽阈值、缩减测试集合、把 `retry` 当放行。
2. `web/node_modules` 是共享目录：**禁止** `npm install` / `npm ci`。需要新依赖时单独立项。
3. 本机技能完整性：`node scripts/verify-skills.mjs`（漂移即退出码 1）。

## 7　本机 skills 的使用边界

1. `ui-ux-pro-max`：只当**令牌对照器 + UX 语义检索器**。允许 `--tokens dtcg|css`（只作 `design/tokens/glow.tokens.json` 的对照稿，产物写 `target/`，不进仓库）、`--domain ux|icons|style`、`--rtl`。**禁止粘贴 `--motion` 与 `--domain gsap` 的任何片段。** 调用用 `python`（本机 `python3` 只是 Microsoft Store 占位符）：
   `python "$HOME/.pi/agent/skills/ui-ux-pro-max/scripts/search.py" "<query>" --domain ux`
2. `taste-design`：默认 `Motion 6` 与「perpetual micro-motion」与 §6.3 正面冲突，**动效哲学不适用**；只采用它的色彩 / 字体反 slop 段落。它依赖的 `StitchMCP` 在 Pi 上不存在。
3. `impeccable`：只用已拷到本机的 markdown 规则。**不要执行 `npx impeccable install`**（会落下 `@impeccable/cli-windows-x64` 原生二进制）。
4. `shader-skills`：只借它的 `check` 规则清单、`DEBUG_MODE` 调试约定与 `frame-budgets` 测量方法；**禁止**把它的 GLSL 库函数写入 `web/src/radio/`。
5. `design` / `design-system` / `ui-styling` / `banner-design`：只当「primitive → semantic → component」三层令牌的词汇参考；它们的图像生成走云端 Gemini，禁止用于产品。
6. 禁止任何把当前 UI 上传到第三方的设计代理（superdesign 等）；禁止 Figma 社区「免 Key、无限量」MCP fork。
7. 任何 `skills` CLI 调用前先 `export DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`。

## 8　pi-mcp-adapter 看护项

1. `pi-mcp-adapter` 7.0.1 的 Windows 链接命令注入修复仍在 `[Unreleased]`：**新版一发布就升级**。
2. 升级前：不要接入任何需要 OAuth 的 MCP 服务器；不要在 `mcp-adapter.json` 里加 `autoAuth`；不要加 `url` 型远程服务器。
3. Pi 忽略技能 frontmatter 的 `allowed-tools`：不要指望它做权限收敛。
