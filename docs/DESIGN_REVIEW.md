# 微光阅读 · 设计评审 rubric（给 AI agent）

**用途**　在改动界面、动效、文案或桥接字段前后，用同一套可判定标准做设计评审。本文件不重复规格，只把规格变成「查什么、怎么判、什么算反例、怎么取证」。

**真源**　[DESIGN.md](../DESIGN.md)（v2.4，视觉与交互唯一真源）、[docs/UI_TRIAGE_CONTRACT.md](UI_TRIAGE_CONTRACT.md)（34 项留存契约 + S/N 系列非回归）、[docs/ROADMAP.md](ROADMAP.md)（战略与门禁）。三者与本 rubric 冲突时以 DESIGN.md 为准，并把这处冲突写进评审结论。

**判定词**　`通过`（有证据）/ `不通过`（有反例）/ `未验`（没有证据，不得写成通过）。没有证据的一律 `未验`，不允许用「看起来没问题」结案。

## 0　怎么用

1. 先读改动涉及的 DESIGN 章节与契约条目（本文件每项都标了条款号）。
2. 按 §1 的 R-01…R-08 逐项判定；每项都要给出证据（文件:行、截图路径或命令输出）。
3. §2 的反 AI-slop 清单逐行过一遍，命中即 `不通过`。
4. 用 §3 模板输出结论；`不通过` 项必须写清违反的条款与最小修法。
5. 证据不足就写 `未验` 并列出取得证据需要的动作，不要替实现下结论。

## 1　必查清单

### R-01　密度与首屏预算

- **判定标准**　按 [契约 §1](UI_TRIAGE_CONTRACT.md) 的计数口径（已完成引导、无悬停、无选区、无抽屉的默认视口；每个独立入口、输入区、内容集合、进度指示各计 1；可见按钮逐个计，工具栏不能打包成 1 项）逐页计数：书房 ≤ 6、书页 ≤ 4、专注 ≤ 2、手账 ≤ 5、手账锁态 ≤ 3。宽屏不加项；激活后出现的次级工具失焦即退。
- **取证**　默认视口截图 + 逐项编号清单；条件渲染读 `crates/desktop/src/app/` 下 `shelf.rs` / `reader.rs` / `mood_journal.rs` / `modals.rs` 的分支条件。
- **反例**　把「工具条 6 个按钮」算成 1 项；新增常驻侧栏、统计条、播放条或计时胶囊；用「宽屏还有空间」为新增常驻项辩护。
- **常见误判**　把临时出口（跳转回退条、5 秒撤销、收书篓）计入常驻预算——只有常驻才计，但临时条必须在消失后回到基线。

### R-02　静止可见项

- **判定标准**　读者不做任何操作时能看到的项才算；展开、悬停、选文、跳转后才出现的项不算，但出现时不得叠加成第二个常驻层。空态原位替换，不并排示例；锁态只显示菜单、遮罩说明与解锁，不泄露条数、时间、颜色或摘要（DESIGN §1.2、§5）。
- **取证**　三页 + 锁态 + 空态的默认视口截图；对照契约 §1 的「唯一允许常驻的元素」列。
- **反例**　空态里同时放示例卡、引导语和统计；错误提示长期占位当公告栏；锁态遮罩上写「共 12 条」。
- **常见误判**　把「展开后可见」当成静止可见，或反过来把真正常驻的装饰算成「偶尔出现」。

### R-03　单一强调色与语义色

- **判定标准**　每套主题只有一个功能强调色，HSL 饱和度 < 80%；语义色（danger / success / warning）与四色墨痕只表达状态或书摘分类；组件禁止硬编码单主题色、纯黑底、霓虹、彩虹描边与发光投影；自定义主题、公版封面、预览走同一令牌（DESIGN §2.1、§2.2）。
- **取证**　`crates/core/src/theme.rs` 的 `validate_strict` / `audit_theme`；在 `web/src/**/*.css|ts` 里 grep 裸十六进制色值，确认走 `var(--…)` 或 `color-mix(in oklab, …)`。
- **反例**　给新页面加第二个品牌色；用强调色铺装饰背景；把 `#A855F7` 这类霓虹紫当墨色；组件里写死 `#FFFFFF` 纸面。
- **常见误判**　只在默认主题下看色，忘了九套主题与自定义主题都要过。

### R-04　对比度

- **判定标准**　正文 `text/paper` ≥ 7.0:1；辅助字、淡页眉页脚、强调字 ≥ 4.5:1；`accent` 对 `paper` 与 `background` 均 ≥ 4.5:1；焦点环、输入边界、滑块、滚动条与必要图形 ≥ 3:1。暖光滤镜、透明层、墨痕、悬停、禁用与退让后的**最终合成色**要逐一验。失败时先降装饰填色强度，再改用合格语义色或实底；**不得**直接把辅助字降到阈值以下（DESIGN §2.2）。
- **计算口径**　sRGB 分量归一化后按 `c ≤ 0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4` 求相对亮度，`L = 0.2126R + 0.7152G + 0.0722B`，对比度 `(较亮 L + 0.05)/(较暗 L + 0.05)`，未四舍五入前判定；禁止比较 RGB 整数。
- **反例**　用 `opacity: .5` 淡化后仍声称达标；只在纸面验、忘了在 backdrop 验；把 4.49 写成 4.5；用「大部分用户看不清」当豁免理由。
- **取证**　`crates/core/src/theme.rs` 的审计输出；Web 侧 `color-mix` 合成色需实算，不能只看变量名。

### R-05　动效预算

- **判定标准**　**曲线与时长以 DESIGN §6.3 的 v2.5 令牌表为准**：进入 140ms（`--dur-enter`）、退出 100ms（`--dur-exit`），淡入 `--ease-out: cubic-bezier(.22,1,.36,1)`、位移 `--ease-move: cubic-bezier(.2,0,.38,.9)`、退出 `--ease-exit: cubic-bezier(.2,0,1,.9)`。本条原先的「一般转场 140–200ms + 单一曲线」是 v2.4 之前的摘要，已被令牌表取代（与 `AGENTS.md` §2.1 同源）。只动 `transform` / `opacity` / `clip-path`；几何一次提交，禁止逐帧改宽高、边距或 `transition: all`。系统或应用任一开启减动时取消位移与缩放，只留 ≤ 100ms 淡入或立即呈现。加载骨架、纸纹、灯光、播放状态图标全部静态（DESIGN §6.3）。**2026-12-23 补**：hover / active 的绘制属性（`background` / `border-color` / `box-shadow`）变化按 DESIGN §6.3 v2.6 条为**瞬时、不参与过渡**，只留 `transform`。
- **取证**　在 `web/src/**/*.css|ts` 与原生动效代码里 grep `transition` / `animation` / `@keyframes`；同时看 `@media (prefers-reduced-motion: reduce)` 与 `html[data-reduced-motion="yes"]` 两条路径。
- **反例**　骨架屏呼吸闪烁；hover 同时缩放加阴影动画；`transition: all 300ms`；用 JS 逐帧改 `height` 做展开。
- **常见误判**　只验系统减动，漏掉应用内「减少动态」开关。

### R-06　0 FPS 与按需取帧

- **判定标准**　转场结束、无输入与可见值变化后连续观察 10 秒，`motion_frame_requests` 增量、实际应用重绘与子视图连续帧均为 0。**唯一例外**是 DESIGN §6.3 的电台前台暂停呼吸：帧间隔 ≥ 50ms、无音频驱动、无视频帧、无遥测重绘。倒计时、睡眠渐弱与文字节拍只在可见值变化时刷新；禁止持续指针追踪、装饰光标、呼吸式骨架与无条件自调度（DESIGN §6.1、§6.3）。
- **取证**　`crates/desktop/src/app/mod.rs` 的 `motion_frame_requests`；`web/src/radio/engine.ts` 的调试快照（`rafCount` / `active` / `frozen` / `reducedMotion` / `timeDelta`）；非测试原生窗口另记子视图创建、激活、停放与帧时间线。
- **反例**　把定时轮询频率当帧率；用计数器代替实际帧；为「秒开」隐藏挂载电台预热；离开电台后仍保留舞台绘制。
- **常见误判**　只测播放态，漏掉暂停、静帧、减动、遮挡、页面隐藏与停放。

### R-07　键盘与读屏路径

- **判定标准**　Tab 按阅读顺序移动，Enter / Space 激活，2px 焦点环不改变布局；工具条单 Tab 入口 + 方向键循环（Web 用 `role="toolbar"` + `focusgroup`，不支持时 roving tabindex）；图标提供本地化名称；颜色不作为唯一提示；强制颜色用系统画布、文字、高亮与真实边框；桌面命中区 ≥ 32×32px、触控 ≥ 44×44px；弹层与滚动体限高可纵向滚动（Web 用 `100dvh`）；以 1024×720、更窄分屏与 200% 缩放验末项可达；每个打断都有 `Esc` 退路，焦点回到触发处（DESIGN §1.2、§2.3）。
- **取证**　`web/src/index.html`、`web/src/radio/index.html` 的 role / aria 声明；`web/src/reader.ts` 的 `announceLive` 与 `onKey`；键盘路径要实际走一遍，不能只看键表。
- **反例**　新增控件只支持鼠标；`aria-label` 写死一种语言；给 generic 元素加 `aria-label`（应先给 role）；用 live region 逐帧播报；把焦点移出模态层。
- **常见误判**　只验鼠标路径；只验中文；只验默认缩放。

### R-08　反 AI-slop 清单

逐行过 §2；命中任意一行即 `不通过`，并写明命中位置。

## 2　反 AI-slop 清单

| 禁止项 | 判定 | 反例 | 允许的替代 |
|---|---|---|---|
| 打卡 / 连续天数 / 断签惩罚 | 任何连续计数、连胜、提醒回访的机制 | 「已连续阅读 7 天」 | 只在记录详情里展示真实分钟数与月度日历（契约 24） |
| 排行 / 热度 / 「N 人在读」 | 任何读者之间的比较或虚构热度 | 书房角落「今日第 3 名」 | 无；需要陪伴感时用真实历史重逢 |
| 完读编号 | 界面、通知、文件名、PNG 上出现 `#001` / `No.0001` / `NO.0001` | 票根角标 `NO.0007` | 只显示书名、摘录、信与真实日期（DESIGN §5） |
| 装饰双语眉题 / 全大写眉题 | 标题下再挂一行英文或全大写副标 | 「GLOW · 晴空书房书摘」 | 只显示当前语言的普通说明，≤ 65ch |
| 徽章 / 胶囊 / 统计条 | 用胶囊装状态、分数、篇数、收藏数 | 「收藏 12」胶囊 | 展开详情后用普通文本 |
| 吉祥物 / 宠物 / 表情 / 火花 / 拖尾 | 任何角色化装饰或指针特效 | 阅读页宠物坞、光标拖尾 | 无；陪伴感交给真实划线与回响 |
| 庆祝动效 / 成功弹窗 | 完读、收藏、保存成功时的动效或弹窗 | 完读彩带、「保存成功！」弹窗 | 原地状态变化 + 礼貌读屏播报 |
| 打断式 Toast（成功路径） | 成功时弹全局 Toast 或抢焦点 | 划线后右上角提示 | 零 Toast；失败才用原位错误 |
| 模板话术 / 预写感悟 / 单字硬配古诗 | 用模板冒充读者或模型的真实回应 | 选「月」就回一句古诗 | 只投放读者原文、可核来源摘录与显式请求的真实回复（DESIGN §5） |
| 运营横幅 / 推荐墙 / 封面墙 / 等大网格 | 首屏推荐位、彩色封面墙、网格铺书 | 书房顶部「今日推荐」 | 单一书列 + 续读切片（DESIGN §3.1） |
| 硬编码单主题色 / 纯黑底 / 霓虹 / 彩虹描边 / 发光投影 | 组件里写死颜色或用发光阴影做层次 | `background:#000` 卡片 | 走 §2 令牌；层次用 1px 结构线与 ≤ 4% 暖晕 |
| 呼吸式骨架 / 装饰光标 / 指针追踪 | 持续取帧的装饰 | 加载时闪烁的占位块 | 同色静态骨架原位替换 |
| 第二处进度 / 常驻播放条 / 计时胶囊 | 与页脚进度重复的常驻指示 | 原生底栏再显示一次全书进度 | 只保留正文那一处进度 |
| 阅读中付费弹窗 / 开屏推广 / 强制登录 | 打断阅读的商业动作 | 读到第 3 章弹出升级提示 | 付费触点只出现在设置与额度用尽时 |

## 3　评审输出模板

```text
评审对象：<分支 / commit / 改动文件>
覆盖：视口（1024×720 / 更窄 / 200% 缩放）· 语言（zh-CN / en-US）· 输入（键盘 / 指针 / 触控）· 减动 · 强制颜色 · 九套主题
真机 or 仿真：<真机窗口 / Chromium 仿真 / 回环 stub>

| 检查项 | 结论 | 证据（文件:行 / 截图 / 命令输出） | 违反条款 |
|---|---|---|---|
| R-01 密度与首屏预算 | 通过 / 不通过 / 未验 | | DESIGN §1.2 / 契约 §1 |
| R-02 静止可见项 | | | |
| R-03 强调色 | | | DESIGN §2.1–2.2 |
| R-04 对比度 | | | DESIGN §2.2 |
| R-05 动效预算 | | | DESIGN §6.3 |
| R-06 0 FPS | | | DESIGN §6.1 / §6.3 |
| R-07 键盘与读屏 | | | DESIGN §1.2 / §2.3 |
| R-08 反 AI-slop | | | 本文件 §2 |

阻断项：<必须修的项 + 最小修法>
未验项：<需要补的证据与动作>
```

## 4　证据边界与常见误判

- Chromium 仿真视口、e2e 回环 stub 与前端断言只能证明渲染与状态机行为，**不能**代替真实窗口、真实网络与真实下载的验收；未在真机取得的结论一律记 `未验`（DESIGN §3.4.12）。
- 按钮存在 ≠ 操作可完成；选择器消失 ≠ 行为正确；类型检查通过 ≠ 运行时校验通过；计数器 ≠ 实际帧。
- 规格审查通过不能替代实测（DESIGN §9）。评审只判定「是否符合规格」，不代替实现 lane 的验收。
- 发现越界问题时只记录，不顺手改别人的模块；需要裁决的写进报告的「需要主会话裁决的事项」。

**R-06「静止态 0 FPS」怎么量**

计数器只是必要条件，所以必须先说清「量的是什么」：

1. **Web 侧只读探针**：`node web/tools/idle-frames.mjs [--page reader|radio] [--seconds 10] [--settle 3000] [--json]`（需要先 `task fixtures` 与 `task build:web`）。
   它在页面里给 `requestAnimationFrame` / `setTimeout` / `setInterval` 各包一层**计数**（不替页面申请帧），再加上 LoAF（`long-animation-frame`）条目数与 CDP `Performance.getMetrics` 的 `LayoutCount` / `RecalcStyleCount` / `ScriptDuration` / `TaskDuration`；收口后读一次、Node 侧静默 N 秒、再读一次，只比增量。
   测量窗口内**不向页面发任何指令**（`waitForFunction` / `expect.poll` 默认按 rAF 轮询，会自己产帧）。
   退出码：`0` = rAF 申请增量与 LoAF 条目增量都是 0；`1` = 静止态仍在申请帧；`2` = 探针自身失败。
2. **判读口径**：`0` 只说明「页面没有申请帧、没有长动画帧」，不等于「屏幕上什么都没变」——仍需人工看一眼静止画面（DESIGN §6.3 的「不能以计数器代替实际帧」）。
   反向对照用 `--url 'data:text/html,<script>function t(){requestAnimationFrame(t)}t()</script>'`，它必须报 FAIL，否则探针本身失效。
3. **电台**：`--page radio` 量的是**停放态**（不注入 active）；DESIGN §6.3 的「前台暂停呼吸」是唯一例外，不断言 0。
4. **原生侧**：`crates/desktop/src/app/mod.rs` 的 `motion_frame_requests` 增量 + 一次真实窗口截图，两者都取。

## 5　取证命令与锚点

命令以仓库实际入口为准（`Taskfile.yml`、`web/package.json`、`web/playwright.config.ts`）：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p glow-core --all-features --locked
cargo test -p glow-reading --features ui-test --locked
task check:contracts                                  # bridge.generated.ts 与 Rust 契约零漂移
cd web && npx tsc --noEmit
cd web && GLOW_E2E_PORT=<任务指定端口> npx playwright test --project=reader   # 项目：reader / radio-webgl / radio-fallback
```

- 其余门禁（令牌生成物 / 对比度 / Rust 颜色漂移 / 着色器来源 / CSS 审计 / 本机技能完整性与 IOC）见 §7 的「命令」与「本地入口」列，不在此重复。

- Playwright 必须用任务指定的 `GLOW_E2E_PORT`；`web/node_modules` 为共享目录，**禁止** `npm install` / `npm ci`。
- 规格条款 → 代码锚点：对比度与主题校验 `crates/core/src/theme.rs`；桥接契约 `crates/core/src/bridge.rs`；阅读面 `web/src/reader.ts` / `web/src/reader.css` / `web/src/index.html`；电台舞台 `web/src/radio/engine.ts`、调频盘 `web/src/radio/ui.ts` / `web/src/radio/index.html`；帧计数 `crates/desktop/src/app/mod.rs`；留存契约锚点见 `docs/UI_TRIAGE_CONTRACT.md` 各表的「锚点」列。

## 6　令牌漂移门禁

**什么时候跑**

- 改动了 `design/tokens/glow.tokens.json` 的任何颜色令牌之后。
- 改动了任何手写 Rust 颜色常量之后：九套空间配色 `crates/core/src/model.rs`（`impl Default for Theme` + `pub fn themes()`）、输入边界色 / 语义色 / 墨痕色 `crates/desktop/src/app/theme_meta.rs`、电台内联色 `crates/desktop/src/app/radio_view.rs`。
- 本地一键：`task check:tokens`（已追加在 `task test:all` 末尾）；单跑：`node scripts/check-token-drift.mjs [--quiet]`。

**失败意味着什么**

- 退出码 `1`：手写常量与令牌真源对不上，或某个颜色令牌既没被校验也没登记豁免。输出里的对照表逐行给出「令牌值 vs 代码值 + 文件:行」，**以哪一边为准由主会话裁决**；门禁本身不改任何主题代码，也不允许为了变绿去改主题代码迎合令牌。
- 退出码 `2`：Rust 侧结构与门禁登记的锚点不符（函数改名、分支形状变了、被检查的表达式里出现 0 个或多个颜色字面量）。这是「门禁需要重新登记」的信号，不是数值漂移；修法是同步更新 `scripts/check-token-drift.mjs` 顶部的登记处，不要靠放宽解析蒙混过去。
- 门禁只覆盖 Rust 侧；`web/src/reader.css` / `reader.ts` / `radio/radio.css` 里的手写副本仍由 `docs/lanes/web-quality.md` 的令牌迁移清单负责，迁移完成前不在本门禁范围内。

**派生色的例外口径**

- 只校验「令牌里声明了、且 Rust 侧确有对应常量」的槽位；其余必须在脚本的 `EXEMPT` 里逐条登记并写清原因，登记指向不存在的令牌路径会直接失败（防止豁免腐烂）。
- 当前唯一豁免：`color.radio.lamp-amber`——原生舞台灯色由 `crates/desktop/src/prism.rs` 的 `RadioLampColor::palette()` 按灯色档位派生，DESIGN §6.2 的灯琥珀只用于 WebView 电台页。
- 运行时派生色不属于令牌槽位，因此不校验、也不需要登记：输入边界的兜底（`derive_functional_border` 在 `preferred` 不足 3:1 时向 ink 混合）、主题封面调色板、书脊阴影等。门禁只保证喂给派生函数的**输入常量**与令牌一致，派生结果的对比度由 `check-contrast` 的 `input-border-on-*` 等组合兜底。
- 门禁校验的是 `input_border_hex()` 里的 `preferred` 常量与 `com.glow.borderVariant` 的**分配关系**：某套空间落到哪个分支（极性分支 / id 集合分支 / else 兜底）也必须与令牌声明一致，不只是颜色相等。


## 7　门禁接线现状

本节只记录「每个门禁什么时候跑、失败意味着什么、哪些不阻塞」。阈值与判定口径仍以 §1 的 R-01…R-08 与 DESIGN.md 为准。

| 门禁 | 命令 | 本地入口 | CI job | 阻塞 | 失败意味着什么 |
|---|---|---|---|---|---|
| 令牌生成物同步 | `node scripts/tokens-build.mjs --check` | `task check:tokens-build`（已进 `task ci`） | `design-gates` | 是 | `web/src/tokens.generated.css` 或 `crates/core/src/tokens.generated.rs` 与 `design/tokens/glow.tokens.json` 不一致。修法：跑一次 `node scripts/tokens-build.mjs` 并提交生成物，**禁止手改生成物** |
| 对比度 | `node scripts/check-contrast.mjs` | `task check:contrast`（已进 `task ci`） | `design-gates` | 是 | 有前景/背景组合低于 DESIGN §2.2 阈值，或某个颜色令牌从未被任何组合覆盖。修法：改令牌（不是改门禁） |
| Rust 颜色常量漂移 | `node scripts/check-token-drift.mjs` | `task check:tokens`（已进 `task ci`） | `design-gates` | 是 | 退出码 `1` = 数值漂移 / 未覆盖 / 豁免失效（以哪边为准由主会话裁决）；`2` = Rust 结构与门禁登记不符（同步更新脚本顶部登记处，不许放宽解析）。详见 §6 |
| Web 无障碍 | `npx playwright test --project=a11y` | `task test:a11y`（已进 `task ci`） | `web-a11y` | 是 | 阅读面或电台页出现 `critical` / `serious` 违规，或有未登记的 `moderate` / `minor`。`incomplete` 只上报 |
| Web 视觉基线 | `npx playwright test --project=visual` | `task test:visual`（**不在** `task ci`） | `web-visual` | **否**（`continue-on-error: true`） | 截图与基线不一致。基线与生成它的机器绑定（OS、浏览器构建、GPU/软件 GL、字体、电源），仓库目前只有 `-win32` 基线；红了先人工看 diff PNG，确认是回归就修代码，是预期变化就走「基线更新」流程 |
| 着色器来源 | `node scripts/check-shader-origin.mjs` | `task check:shaders`（已进 `task ci` 与 `task test:all`） | `design-gates` | 是 | 有着色器文件缺来源声明，或命中第三方特征标识 / 版权行 / 未登记的 `sd*` 函数。2026-12-23 实测：7 个着色器文件来源声明齐全、0 违规（`check-shader-origin` 早已绿，旧版写的「4 个文件缺声明」已过期），本轮接入 `design-gates` 并把 `scripts/check-shader-origin.mjs` 与 `web/src/radio/shaders/**` 加进 `changes.design` 过滤器 |
| CSS/HTML 反 slop 审计 | `node scripts/check-css-audit.mjs` | `task check:css-audit`（**不在** `task ci` / `task test:all`） | `design-gates` 的非阻塞步骤（`continue-on-error: true`） | **否**（首跑基线） | `web/src/**` 里出现手写色值、硬编码曲线 / 时长、`transition: all`、越界圆角、禁用字体或 `!important`，且不在 `design/slop-exemptions.json` 的登记里。2026-12-23 首跑 284 处命中已逐条登记。转阻塞的条件：web lane 把 reader.css / reader.ts 的颜色迁到令牌、docs lane 对玻璃表面圆角与舞台转场时长给出裁决，并把对应豁免删到 0；在此之前只提供信号，**不得**为了变绿放宽规则 |
| 本机技能完整性 | `node scripts/verify-skills.mjs` | `task check:skills` | 不进 CI | — | 本机 `~/.agents/skills` / `~/.pi/agent/skills` 里的技能被改写、被替换、新增或缺失。基线与机器绑定（`docs/review/skills-baseline.json`），确认是本人升级后跑 `--update-baseline` |
| 本机技能 IOC 排查 | `node scripts/scan-skill-ioc.mjs` | `task check:skill-ioc` | 不进 CI | — | 技能来源命中 `surge.sh` / 名字以 `-kit` 结尾的仓库 / 已知中继，或出现 `dxgibudget.exe` 载荷、自带 `node_modules/`、`Action-Required`、「加载即执行」命令行、`PRESET_GRAMMAR` 特征串。命中即按 Vercel 2026-12-21 公告处置（断网、换干净设备改密码、吊销会话、轮换密钥）。未在 lock 里登记的技能只列为提示，不算命中 |

**接线范围（如实记录）**　第三轮新增 `design-gates`、`web-a11y`、`web-visual` 三个 job 与 `changes` 的 `design` 过滤器，并把 `design-gates` / `web-a11y` 加进 `ci-ok` 的聚合。本轮（tooling lane）在此基础上：① 把已绿的 `check-shader-origin` 接进 `design-gates`（阻塞）并补全 `changes.design` 过滤器；② `design-gates` 追加一个非阻塞的 `check-css-audit` 步骤；③ `task test:all` 补上 `check:tokens-build` / `check:contrast` / `check:shaders` / `test:a11y`，`task ci` 补上 `check:shaders`；④ 给 `verify-skills` 与新的 IOC 排查脚本各加一个本地 task 入口（都不进 CI）。`rust-crates`、`e2e-integration`、`gpui-ui`、`web-e2e`、`smoke-windows` 的行为未改；`web-visual` 与 `check-css-audit` 有意不进 `ci-ok`。

**口径差异（2026-12-23 docs lane 已收口 R-05）**　`check-css-audit` 的时长白名单按 `AGENTS.md` §2.1 的 v2.5 令牌表（进入 140ms / 退出 100ms）；本文件 R-05 原先写的「一般转场 140–200ms」已按 DESIGN §6.3 的 v2.5 令牌表改写，三者现同源。**仍待主会话裁决**（tooling lane 提出，均不阻塞）：① 舞台转场时长（`radio.css` 的 1200ms 调频指针扫动、320ms 入场仪式、200ms 顶栏与调频按钮）不在令牌表内，`hardcoded-duration` 会长期命中；② 玻璃表面圆角（`radio.css` 9 处 10 / 12 / 18px 与 1 处 2px）不在 DESIGN §2.3 的纸面 6–8px 内，`radius-out-of-range` 会长期命中；③ `reader.css` 的 `.hl-dot[data-color="sage"]::before{border-radius:3px}` 是「苔藓＝方」的形状标记，不适用 6–8px。收口方式（写进 DESIGN §6.2 / §2.3，或由 web lane 收回）由主会话裁决。

**治理规则**

1. `npx playwright test --update-snapshots` **禁止在 CI 运行**；基线变更必须走独立 PR，并附「旧基线 / 新基线 / diff」三张图与变更理由。
2. 门禁变绿只有两条路：修实现，或登记带删除条件的豁免。**不得**放宽阈值、缩减测试集合、把 `retry` 当放行。
3. 每次门禁失败必须在 PR 里留下「失败截图 / axe JSON / 脚本输出」三件套之一，否则视为未验。
4. 门禁脚本的退出码语义写在各脚本头注释里（`0` 通过 / `1` 违规或漂移 / `2` 读取或解析失败）。
