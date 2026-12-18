# 治愈系阅读软件 · 第二轮全网研究总纲（2026-12-18）

> 方法：12 个并行 `researcher` subagent 各自检索并回源核对（官方文档 / 一手源码 / 评测 / 社区反馈分标证据类型），产出 12 份增量报告；本文件是跨报告综合、落地清单与未做事项的裁决记录。
> 与第一轮的关系：第一轮（`docs/research/README.md` + `01`–`09`，2026-12-17）给出方向；第二轮只补**更新的事实、更细的数字、可直接落地的规格**，不重复定性结论。
> 检索限制（如实记录）：本轮 `web_search` 的 Exa 配额多次 429、`tavily` 无 Key、`source_check` 未返回证据；因此每条关键结论都改为**直接抓取原始页面/仓库核对**，未能核实的一律在报告里标「待核实」。

## 0. 报告索引

| 报告 | 主题 | 一句话结论 |
|---|---|---|
| [R01](R01-calm-premium-visual-spec.md) | 平静科技与「高级优雅」视觉硬规格 | 高级感来自留白/字阶/材质分层/单一强调色的**数字纪律**；2025-26 的 AI-slop 模板已换成「奶油纸 + 赤陶 + 斜体衬线 + 等宽眉题 + 装饰编号」，防御手段只能是与产品绑定的具体决策 |
| [R02](R02-reading-products-2026.md) | 2025-2026 阅读产品与用户反馈 | 「不打卡」已成独立赛道，共同语法是**用「重逢」替代「打卡」、用「买断」替代「订阅」**；AI 总结被讨厌的核心是「替你读」 |
| [R03](R03-radio-ambient-ux.md) | 电台 / 氛围音频 / 声景交互 | 舞台视觉要「效果优先」但必须可降级；调频盘需要台名播报与跳台；**合规是唯一的阻塞项** |
| [R04](R04-audiobook-tts.md) | 听书 / 朗读（TTS）体验与工程 | 不要等 EPUB 3 Media Overlays 生态；句级高亮要「合成时拿边界事件」；默认离线引擎应换成进程内 Kokoro（sherpa-onnx） |
| [R05](R05-cjk-typography-css.md) | 阅读器排版与中英混排 CSS/字体 | Chromium 能白拿的只有 `text-spacing-trim` / `text-wrap: pretty`；标点挤压是「字体 × 浏览器」联合能力，子集化会静默关掉它 |
| [R06](R06-reader-engineering.md) | epub.js / WebView / 桌面混合架构 | epub.js 上游实质停更，建议**不换引擎、按条移植补丁**；位置恢复要加 `overflow-anchor: none` 与中文段内定位修复 |
| [R07](R07-ai-companion.md) | AI 阅读陪伴的设计与安全 | 防剧透必须是「模型看不到」而非「提示词别说」；引用可点击回原文是当前最大缺口 |
| [R08](R08-design-skills-mcp-2026.md) | 前端/交互设计 Skills 与 MCP 全网盘点 | 2026 的变化是「设计质量门禁」从提示词变成可执行检查；安装动作与结果见 [R08 安装报告](R08-install-report.md) |
| [R09](R09-design-workflow-2026.md) | 设计工程工作流与工具链 | 令牌真源（DTCG → CSS/Rust）可立刻落地；视觉回归只押 Playwright `toHaveScreenshot` |
| [R10](R10-accessibility-2026.md) | 无障碍与包容性设计 | WCAG 2.2 仍是唯一可引用基线，APCA 不进合规报告；`epub:type` 必须映射为 ARIA role |
| [R11](R11-healing-psychology.md) | 「治愈感」的第一性原理 | 不要把产品说成阅读疗法；**回忆与回响**是唯一有机制支撑的治愈动作；睡前场景应以「结束屏幕使用」为目标 |
| [R12](R12-ui-teardown.md) | 竞品界面逐屏拆解 | 阅读器正文页共识是「零常驻控件 + 中心点按唤出 + 底部 Aa 面板」；「跳转后如何回到原处」是本轮最有价值的空白 |

## 1. 第一性原理：这一轮把「治愈 + 高级」拆成了什么

1. **治愈 = 低打扰的连续性 + 可回望的私人经验**（R11）。不是疗效承诺：bibliotherapy 的有效证据只覆盖「结构化自助书 + 治疗师支持」，随便读一本小说不会即时改善情绪。所以文案不能承诺「读完更治愈」，功能要落在「不打断、不催促、能回望」。
2. **高级 = 低噪音契约 + 数字纪律**（R01、R12）。留白比例、字阶、单一低饱和强调色、三层材质（纸/墨/光）、140–200ms 只动 transform/opacity 的动效——这些是可验收的规格，不是风格形容词。
3. **人性化交互 = 给每个「打断」一条退路**（R12）。跳转后要能回到原处；暂停后要能续时；出错后要能重试；所有辅助都必须能一键退场。
4. **听与读是同一段阅读的两种感官**（R03、R04）。位置、章节、定时、离线是第一数据；没有可靠时间轴时不要伪造逐词同步。
5. **合规与隐私是产品属性，不是发布前清单**（R03、R04、R07）。着色器许可、TTS 引擎许可、书名是否外发给模型，都属于「发布前必须清零」的一类。

## 2. 本轮已落地（代码 + 证据）

| 事项 | 依据 | 落地 | 证据 |
|---|---|---|---|
| **雨窗着色器合规重写**（P0） | R03 #1：原实现自述移植自 Shadertoy「Heartfelt」，默认许可为 CC BY-NC-SA 3.0，与仓库 MIT 冲突 | `web/src/radio/shaders/rainGlass.ts` 改为本项目自研的整数哈希 + 珠粒/细流场（`glowBeads` / `glowRivulets` / `glowDrops`），移除全部 Heartfelt 派生代码与注释 | `node tools/probe-scene.mjs rain_glass station …` 编译通过；与旧实现同参数对照截图；`npx playwright test --project=radio-webgl` 6 passed、`--project=radio-fallback` 1 passed |
| **epub.js DOCTYPE 内部子集守卫** | R06 #2（epub.js #1420 / PR #1421 仍 open） | `web/build.mjs` 增加 esbuild 插件，按上游补丁在解析前为 `<!DOCTYPE html[]>` 补空格；锚点消失即构建失败 | `web/tests/reader.spec.ts` 新增「DOCTYPE 内部子集章节可渲染且实体可解析」用例 + `test-server.mjs` 内建夹具 `/doctype-subset.epub`；本机 Chromium 159 未复现失败，故测试同时断言实体解析正确 |
| **跳转后 15 秒「回到原处」临时条** | R12 #2（Readest 模式，零常驻 chrome） | `web/src/index.html` + `reader.css` + `reader.ts`：`#jump-back`（Esc / 翻页 / 15 秒自动消失，不进入专注模式工具条） | 新增 Playwright 用例：跳转后出现、点击后回到原 CFI、翻页后消失、零 error 事件 |
| **阅读面排版纪律** | R01 #2、R05 #4 | `reader.ts` 注入样式：版心 `max-width: min(var(--glow-width), 44em)`（clreq 上限 48 字）、`text-wrap: pretty`、`overflow-wrap: break-word`（替代会腰斩英文单词的 `anywhere`） | 阅读器全套 Playwright 回归（见 `target/reader-suite2.log`） |
| **WebView 无障碍修复** | R10 #2 | `#margin-markers` 补 `role="group"`（ARIA 禁止给 generic 命名）；`#footnote-btn` 补 `aria-controls="footnote-card"` | 现有 a11y 用例（hit targets / roving focus / aria-label）保持通过 |
| **电台调频盘可访问性** | R03 #2 | `web/src/radio/ui.ts`：PageUp/PageDown 改为跳到上/下一个电台（无电台时回退 ±1.0 MHz）；`aria-valuetext` 带上 0.6 MHz 吸附半径内的台名；换台时通过 `#sr-live` 播报「已锁定 …」；`shared/i18n.ts` 增加中英两条文案 | `tsc --noEmit` + esbuild 通过；`radio-webgl` / `radio-fallback` 全绿 |
| **设计 Skills / MCP 实际安装** | R08 | `@playwright/mcp` 0.0.87→0.0.88、`chrome-devtools-mcp` 1.16.0→1.17.0（38 tools）；随包 8 个 skills（含 `a11y-debugging`）、`impeccable`（仅 markdown，未启用其引擎）、`oil-motion-effect` 装入 `~/.agents/skills` | `pi-mcp-adapter doctor` 三 server 全绿；明细与风险见 [R08 安装报告](R08-install-report.md) |

## 3. 本轮明确不做（以及为什么）

| 事项 | 依据 | 不做的原因 / 后续条件 |
|---|---|---|
| `text-spacing-trim` 标点挤压 | R05 #2 | 需要字体带 `halt`/`chws`；霞鹜文楷 v1.522+ 的 `chws` 有实测缺陷（U+FF1B 步进被压到墨迹左界之内）。要先钉字体版本并做像素回归，再开 |
| 书籍体例（首行缩进 2 字 + 两端对齐 + 段距 0） | R05 #4、R12 #1 | 需要一个用户偏好字段；`crates/core/src/bridge.rs` 的 v1 契约被明确冻结，本轮不扩契约。列为「v2.4 契约变更」候选 |
| 电台「效果行」chip 行 | R12 #4 | 现有顶部栏 + 右侧控制轨已覆盖同类能力（定时/静帧/纯享/收藏/上下台）；再叠一行会突破「低密度」原则 |
| 听书引擎换成进程内 Kokoro（sherpa-onnx） | R04 #3 | 需要新增依赖 + 约 310 MB 模型分发与首次下载体验设计，属于独立里程碑 |
| AI 共读的「引用可点击回原文」 | R07 #3 | 需要给 `BookCompanionCache` 增加证据字段并改桥接契约；本轮只记录为 P0 缺口 |
| 设计令牌真源（`design/tokens/glow.tokens.json` → CSS/Rust） | R09 #1 | 与正在进行的其它改动共享 `DESIGN.md`/主题代码，需单独立项避免双真源冲突 |
| `ux-ui-gates` MCP（`ux-ui-agent-skills`） | R08 #1 | 实测 25 个门禁全部跑不出结果（本机无 `python3`、套件解析不到 `playwright`）。**已从 `mcp-adapter.json` 移除**（备份保留），启用条件与命令见安装报告 §风险 4 |
| 运行 Impeccable 引擎 / v0 MCP / transitions.dev | R08 #5 | 会下载二进制或把 HTML 上传到公开 Blob；对本地优先产品属于必须显式禁止的动作 |

## 4. 待裁决 / 待验证清单

1. **暂停时电台是否继续「呼吸」**：`web/src/radio/engine.ts` 暂停仍以约 20 fps 慢速重绘（`AMBIENT_IDLE_TIME_SCALE = 0.45`），而 `DESIGN.md` §6.1/§6.3 写「暂停后静止 / 静止态严格 0 FPS」。`docs/revamp/RADIO_HEALING_REVAMP.md` 已记录这是有意为之，**需要把 `DESIGN.md` 同步到实现**（本轮未改 `DESIGN.md`，避免与并行改动冲突）。
2. **自定义流的能力边界**：`rodio` 仅开 `wav/vorbis/mp3`，AAC/FLAC/Opus/HLS 播不了；`open_online_stream` 未请求 `Icy-MetaData`，在线台不会更新曲目名（R03 #3）。应写进 UI 文案。
3. **呼吸室默认节奏**：R11 #3 建议默认 6 次/分（4:6 或 5:5），把 4-7-8 降为可选项并标注证据较弱；当前默认仍是 4-7-8。
4. **睡前路径**：R11 #4 建议提供「纯听（熄屏）」出口，并把暖光/渐弱定位为体感而非疗效。
5. **阅读会话数据模型**：R02 #1 指出缺口不是「没有计时」，而是缺字数/速度/起止位置/来源与「会话即叙事」的呈现。
6. **无障碍自动化**：R10 #5 建议补 `@axe-core/playwright`、`toMatchAriaSnapshot()`、`AxeWindowsCLI.exe` 与 Guidepup+NVDA 读屏回归。

## 5. 一句话结论

第二轮把「治愈、高级、优雅」从形容词变成了**可验收的规格与可执行的合规清单**：本轮清掉了唯一的许可红灯（雨窗着色器）、补上了最有价值的交互空白（跳转后回到原处）、把排版与无障碍的细节钉到 CSS/ARIA，并把设计工具链真正装进了本机 pi agent。剩下的最大缺口集中在**需要动桥接契约或新增依赖**的三件事上：书籍体例偏好、听书引擎、AI 引用回链。

## 6. 第三轮落地（10 个并行 lane）

> 状态一律先写「进行中」；每个 lane 的报告在各自 worktree 的 `docs/lanes/<lane id>.md`，合并进主仓后由主会话更新状态。本节只登记目标与边界，**不代表任何一项已通过实测**。

| lane id | worktree 路径 | 分支 | 一句话目标（交付物） | 不做边界 | 状态 |
|---|---|---|---|---|---|
| reader-web | `E:/wt/reader` | `lane/reader` | 阅读面：书籍体例（首行缩进 + 两端对齐）、搜索命中脉冲高亮、选区「摘录」格式化复制、专注模式显示「本章约 N 分钟」，含 Playwright 回归 | 不改 bridge 契约；不新增常驻控件；不动 radio 文件 | 进行中 |
| radio-web | `E:/wt/radio` | `lane/radio` | 电台舞台：睡眠定时「闭眼续时」提示、调频盘首次聚焦键盘提示、aria 巡检修复、软件光栅帧时间护栏工具 | 不发明新协议（host 缺能力只做骨架并写进报告）；不改已有文案，只新增 i18n key | 进行中 |
| web-quality | `E:/wt/quality` | `lane/quality` | axe-core 无障碍套件、Playwright 视觉回归基线、设计令牌真源（DTCG）+ WCAG 对比度门禁脚本 | 不把令牌接线进现有主题代码（避免双真源）；本轮不接 CI，只提供工具与数据 | 进行中 |
| core-ai | `E:/wt/core-ai` | `lane/core-ai` | AI 共读：防剧透三道闸（不发书名 / 随机分隔符 / 输出二次校验）+ 回答的引用证据（可回原文） | 不改 `bridge.rs` / `store.rs` / `model.rs` / `db.rs` | 进行中 |
| core-data | `E:/wt/core-data` | `lane/core-data` | 阅读会话升级为一等数据（字数 / 速度 / 起止 CFI / 来源 / 类型）+ 向后兼容迁移 + 7/30 天聚合 | 不改 `bridge.rs` / `book_context.rs` / `tts.rs` | 进行中 |
| desktop-journal | `E:/wt/journal` | `lane/journal` | 呼吸室默认 6 次/分（4-7-8 降为可选）、文案去疗效宣称、表达性写作提示 | 只改 `mood_journal.rs`；不动 `tests.rs` / `mod.rs` / `i18n.rs` | 进行中 |
| desktop-ui | `E:/wt/desktop` | `lane/desktop` | 书籍体例开关接线、搜索结果高亮与「共 N 条」、书签章节百分比、AI 引用可点击回原文、书架进度可视化 | 不改 `bridge.rs`；core 证据字段未就绪时只做骨架 + TODO 注释 | 进行中 |
| docs-spec | `E:/wt/docs` | `lane/docs` | DESIGN.md 与实现对齐、UI 契约补可达路径、给 agent 的设计评审 rubric（`docs/DESIGN_REVIEW.md`） | 只改 `DESIGN.md` / `docs/UI_TRIAGE_CONTRACT.md` / `docs/ROADMAP.md` / 新建 `docs/DESIGN_REVIEW.md` / 本 README | 进行中 |
| core-tts | `E:/wt/core-tts` | `lane/core-tts` | 听书：中英混排分句规划器（引号 / 缩写 / 小数 / 省略号安全，偏移可逐字符还原） | 只改 `tts.rs`；不接线桌面端（调用点建议写进报告） | 进行中 |
| desktop-ticket | `E:/wt/ticket` | `lane/ticket` | 书摘卡与完读票根的出版级版式、标点禁则、对比度达标 | 只改 `quotecard.rs`；API 不变；票根不得出现编号 / 打卡统计 | 进行中 |

### 6.1 本轮已定的规格动作

- **§4 待裁决 1（暂停是否呼吸）已结清**：docs-spec lane 把 [DESIGN.md](../../DESIGN.md) §6.1 / §6.3 改写为「暂停时舞台以 `AMBIENT_IDLE_TIME_SCALE = 0.45`、帧间隔 ≥ 50ms 慢速呼吸；静帧护眼 / 减少动态 / 页面隐藏 / 停放仍然完全停止」，并如实记录 Canvas2D 回退（`web/src/radio/fallback2d.ts` 的 `isPausedIdle()`）仍为暂停即静止的落差。是否统一回退实现由主会话裁决。
- **本轮契约扩展已在基线**：`BridgeTheme.book_style?: boolean` 与 `BridgeCommand::Locate.pulse?: string`（均可选、缺省不传，`web/src/bridge.generated.ts` 已重新生成）。规格记录见 DESIGN §2.4 / §7.1，可达路径与非回归条件见 [UI_TRIAGE_CONTRACT §6](../../UI_TRIAGE_CONTRACT.md)。§3「书籍体例不做」一条的前提（v1 契约冻结）已变化，本轮由 reader-web / desktop-ui 接线。
- **新增面不提高既有预算**：跳转回退条、书籍体例、搜索脉冲、摘录、章节剩余时间、调频盘键盘提示均不得新增常驻项或第二处进度，评审用 [docs/DESIGN_REVIEW.md](../../DESIGN_REVIEW.md)。
