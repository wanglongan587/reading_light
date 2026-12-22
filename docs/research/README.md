# 治愈系阅读软件 · 全网研究与落地总纲

> 调研时间：2026-12-17 · 面向 `微光阅读 / Glow Reading`（Rust GPUI + WebView + SQLite，本地优先，桌面三平台）
>
> 方法：9 个并行 `researcher` subagent 分别检索产品、视觉、电台/听书、阅读器工程、AI 共读、设计工作流、Skills/MCP、无障碍与中文阅读产品；关键结论尽量回到官方文档、原始仓库或标准原文。分报告见同目录 `01`–`09`，本文是跨报告综合与工程映射。
>
> **后续轮次**：第三轮总纲与第四轮 13 条 lane 的落地状态见 [`round3/README.md`](round3/README.md)（§2.2「最终状态」）；本轮合并后的门禁结果、裁决与已知差距见 [`../lanes/GATES.md`](../lanes/GATES.md)。

## 1. 第一性原理：读者为什么打开一款“治愈”的阅读软件

把所有功能、主题、声景和 AI 全部拿掉，读者真正购买的只有五件事：

1. **低摩擦的开始**：下班后大脑只剩 10% 电量时，第一屏应该直接给出“现在就能读的几行字”，而不是空书架、配置向导或营销横幅。（综合判断：Calm / Headspace 的官方截图只支持其低密度、沉浸式视觉倾向，未核实注册流程；Readwise Reader / Matter 的继续阅读与收件箱入口见 01 报告。）
2. **不被打断的连续感**：阅读面只服务文字；工具、搜索、设置按需出现，关闭后原 CFI、滚动锚点和焦点都不丢。iA Writer 的 “Nothing distracts, nothing decorates”、Readwise 长文视图隐藏底栏、Bear 的 “fonts sit silently” 指向同一件事：**高级感是低噪音契约，而不是装饰风格**。
3. **被记住、被接住**：划线后能回到原句，旧句子会在合适的时候重新出现；AI 只在用户确认范围内工作，并且引用能回到原文。Readwise 的逐段引用、Kindle “Story So Far” 的进度截断、Matter Co-Reader 的可核对出处，都说明“可验证的陪伴”比“万能聊天框”更可信。
4. **从读到听的顺滑延伸**：听书不是另一个播放器，而是阅读位置的延续。Libby / Audible 把位置、章节、倍速、睡眠定时和离线缓存当第一数据；EPUB 3 Media Overlays 是同步朗读的标准路径，没有现成包时先做可靠的句级高亮，不伪造逐词同步。
5. **低压力但有仪式感的收束**：不打卡、不排行、不制造“今天读了几分钟”的负债；但在合上书时给一个可保存的余韵（一句话、一张无编号的票根、一次跨书重逢），让阅读成为可回望的私人经验。

对应的产品原则：**书房是入口，书页是主角，手账是回声，电台/听书是同一段阅读的另一种感官；所有辅助都必须能一键退场。**

## 2. 业界优秀实践（跨报告摘要）

> 阅读提示：以下把**已核实的产品事实**与**对本项目的设计推断/建议**放在一起。带“综合判断/目标设计/建议”的句子不是对原产品的逐条实测；每个事实的来源链接见分报告。

### 2.1 产品与信息架构

| 产品 | 值得借鉴 | 明确不要学 |
|---|---|---|
| [Readwise Reader](https://readwise.io/pricing/reader) | 长文视图隐藏动作栏、主题系统成体系、AI 回答附逐段出处并可跳回原文 | 功能密度成为默认，而不是按需展开 |
| [Matter](https://getmatter.com/) | “Simple by default. Powerful by design.”；免费层保留离线、标签、导入导出；TTS 与 Co-Reader 作为 Pro 增强 | 把听书/总结做成首屏主入口 |
| iA Writer / Bear | 字体安静、Focus Mode 只亮当前句、工具栏可淡入淡出；排版参数（字体、字号、行高、版心）可迁移 | 用统一米色滤镜假装“文艺” |
| Apple Books / Kindle | 位置、笔记、高亮跨设备同步；Kindle “Story So Far” 只回顾到停读处 | 封闭格式与账号墙；本地优先产品不能依赖它们 |
| Libby / Audible Read & Listen | 听书位置即第一数据；定时、倍速、离线、屏幕阅读器完整；Audible 的逐词高亮只在双版本匹配时开放 | 没有可靠时间轴时假装逐词同步 |
| 微信读书 / 掌阅 / 豆瓣阅读 / 网易蜗牛 | 段落级想法、选字后就地划线、听读无缝切换、纸张与字体可调；中文排版是核心资产 | 超级 App 化、开屏/正文广告、公开时长排行、伪夜间模式 |
| Linear / Things / Calm | Linear 的减噪与层级、Things 的“白纸”式界面、Calm 的冷色夜间氛围（02 报告的视觉/IA 观察）；键盘流与命令面板的可用案例见 Matter / Are.na | 紫蓝渐变、发光玻璃卡、假仪表盘、全页粒子 |

**中文阅读产品的额外结论**：高级感在用户评论中对应“干净、清爽、有质感”；治愈感对应“安静、陪伴、不被打扰”。两者的共同底层是**被尊重**：不抢注意力、不催促、不把私人阅读变成社交货币（详见 `09-chinese-reading-apps.md`）。

### 2.2 视觉与交互语言

- **阅读面低密度，控制面才允许高密度**：正文宽而疏，管理/工具区紧而有序；用留白、12% 墨色细线和表面 tint 分组，不嵌套卡片。
- **三层材质**：`backdrop` 是环境光与窗景，`paper` 是近暖白的纸面卡片，`ink` 是深墨文字；正文区域不叠纹理、渐变或发光。我们实测将窗景在亮色主题从 0.035 提到 0.20、暗色 0.13，书房立刻有了“窗”的空间感，同时不透入纸面卡片与正文。
- **一空间一强调色**：只用低饱和（HSL < 80%）的单一功能强调色；语义色只给成功/警告/危险；颜色不是唯一状态提示。
- **高级感的字体纪律**：长文衬线（霞鹜文楷 / 思源宋体）+ UI 无衬线两套角色；正文默认 19–20px、1.85–1.9 行高、680–720px 版心；数字用 `tabular-nums`；英文句首大写；禁用 Inter、Times New Roman、Georgia。
- **空态就是第一件可做的事**：空书房直接给可读的示范首段与“导入”，有书但无位置时书列前移；不堆插画墙或教程关卡。书架续读卡在章节起点显示该章开头真实原文，而不是上一章末尾或摘要。
- **动效只解释因果**：140–200ms、`cubic-bezier(0.22,1,0.36,1)`、只动 `transform/opacity/clip-path`；JS 自调度帧与动画在静止时应为 0；遵守 `prefers-reduced-motion`。氛围生成视觉（雨窗、点云、呼吸灯）主要属于电台与呼吸室；当前 WebView 阅读面保留一层极慢的 `#ambient-light` CSS 纸边光晕（不进入文字区，减少动态时关闭），这是与严格“零 CSS 动画”表述的已知差异。
- **反 AI-slop 清单**：无紫蓝霓虹、无发光玻璃堆叠、无渐变大字、无 emoji 标题、无装饰性英文眉题、无假数据仪表盘、无打卡/排行/编号票根、无每步 Toast。

### 2.3 电台、听书与声景

> 本节主要是综合 03 报告后的目标体验建议；Calm/Libby 等个别能力已在该报告中对照官方帮助页，具体以 03 的来源与边界说明为准。

- 三条管线一套内核：`live / on-demand / mix` 共用队列、历史、音量、错误处理；能力位驱动 UI（直播默认无进度条，点播才有章节/倍速/±15 秒）。
- 进入电台先给“继续听/上次的台/正在播放”，不自动外放；状态机覆盖 `idle/loading/playing/paused/error/reconnecting`，新操作取消旧请求。
- 睡眠定时：10/20/30/45/60/90 分钟 + 自定义；结束前 2–5 分钟渐弱并随灯光一起淡出；暂停不取消定时。
- 朗读优先复用 EPUB 3 Media Overlays；没有同步包时做句级 TTS 高亮并在低置信度时降为段落；音频时间与 CFI 分开存，点击句子可 seek，切回阅读取最近锚点。
- 视觉舞台分档（静态封面 / 轻动效 / 完整舞台）；只在可见且播放时驱动镜头与粒子，后台、最小化、减少动态、低配自动降级；视觉失败不得阻断音频。Mineradio 可借的是“同一批粒子变形 + 玻璃色散 + 低配教条”，不是其 GPL 源码或品牌素材。
- 合规：只接白名单/可嵌入电台、公版 LibriVox、本地用户文件与程序化合成；不绕过 DRM、不下载商业平台音频。

### 2.4 阅读器工程（针对 epub.js + WebView 的现实约束）

- **CFI 只能做快路径，不能做唯一身份**：长期应演进为 `Locator`（href + progression + 结构锚点 + quote 上下文）；当前继续保留现有的锚点快照、晚到资源稳定与底部 spacer，不推倒重来。
- **分页/滚动共享逻辑位置**：页号和 `scrollTop` 只是投影，模式切换后必须回到同一个“首个可见字符”（04 报告中的工程推断）。这也是本次处理 `docs/CUA_E2E_TEST_REPORT_2026-12-17.md` 中分页空白、重开划线、切模式丢进度三项问题的依据。
- **空白帧的根因常常是管理器生命周期**：`epub.js` 的 `ContinuousViewManager` 重写了 `append/prepend` 为同步 DOM 操作，而 `DefaultViewManager.next/prev` 期待它们返回 `view.display()` 的 Promise；原代码在分页模式只替换了 `next/prev`，跨章时 `this.append(...).then` 不是函数，`clear()` 后没有新 iframe，导致整页空白且无法恢复。修复为在分页模式同步分派 `append/prepend` 到默认管理器，并给 WebView2 的连续容器隐藏横向滚动条（`overflow-x:hidden!important` 仍允许 `scrollLeft` 程序化翻页）。
- **批注与 DOM 解耦**：重开、重排、切换模式只重放 overlay；本次在原生端修复了恢复位置锚点，并验证分页下重开后墨痕与页边色标都在。
- **导入器是数据层，不是展示层**：PDF 的 Type0 / Identity-H 文档常把 2 字节 CID 写成字面量字符串 `(\x00\x01\x00\x02)`。只在 hex 路径查 ToUnicode 会漏掉全部中文；本次让字面量字符串也走完整 CMap 解码，并用本地保留的 `fpdf2` 中文样本（`target/cua-e2e-1217/inputs/test.pdf`，非入库夹具）通过 `import_file` 实测成功，另有合成回归单测。
- **AI 的边界是安全属性**：按当前 CFI、章节和进度重建可证已读范围；同章也截到当前位置；换书/回退/上锁让旧预览授权失效；回答附原文引用；写入手账/导出前再次检查隐私锁。详见 `05-ai-reading-privacy.md`。

## 3. 设计工程工作流：让“高级感”可持续验证

“高级感”不能被单一工具证明，但可以被**防退化门禁**保护：

1. **单一设计真源**：`DESIGN.md` 定义九套空间、语义色、字体、动效与反模式；任何新增页面先对照 `docs/UI_TRIAGE_CONTRACT.md` 的 34 项能力可达路径。**待落地建议（见 06）**：当前 Rust 与轻量 Web CSS 的令牌仍分别手写，尚未建立 `design/tokens/glow.tokens.json` → CSS/Rust 生成链路。
2. **WebView 内交互用 Playwright 的 DOM/CSS/几何/ARIA 断言**：模式互切、跨章翻页、选择→墨痕、脚注重叠、缩放、隐藏重排、帧探针；本次新增“原地重排后分页跨章不空白”回归用例。**尚未接入**截图基线（未配置 `toHaveScreenshot` / Chromatic）。
3. **原生 GPUI 用真实窗口 CUA + AccessKit 树验收**：截图只能证明视觉的一部分，还要读 AX 树确认菜单/书籍行/工具卡有可访问名称、进度语义值同步、焦点与 Esc 层级正确。
4. **样张验证**：书摘卡与完读票根用真实字体光栅化做边缘像素与文本包围盒单测，并在本轮导出了短/长书摘卡与票根 PNG 人工检查；本轮修掉了 CJK 粗体回退导致的“三点”缺字、装饰引号缺字和短摘录 40% 空白。**尚未建立**入库的黄金 PNG/视觉差异基线（06 的后续建议）。
5. **对比度与可访问性**：正文 ≥ 7:1，辅助/强调 ≥ 4.5:1，焦点/边界 ≥ 3:1；200% 缩放与 1024×720 最小窗同验；强制颜色与减少动态必须保留可用路径。
6. **低配与静止态预算**：除可见转场、呼吸、前台动态电台外不允许持续 JS 自调度帧；后台音频留声停画；阅读面仅保留可被减少动态关闭的慢速 CSS 边缘光晕。新增效果必须回答“是否每帧多做事、不可见能否停、低配降级是什么”。

## 4. 前端/交互设计 Skills 与 MCP 工具评估

完整核查见 `07-skills-and-mcp.md`。**接入路径修正**：`07` 的 Pi 接入前提按内置 MCP（`pi mcp ...` / `~/.pi/agent/mcp.json`）写成；本机实际使用已安装的 `pi-mcp-adapter`，配置位于 `%USERPROFILE%\.pi\agent\mcp-adapter.json`，通过 `mcp({...})` 代理调用。以下状态以本机实际配置与 `doctor` 输出为准。结论按“本机无需云端凭据、能直接提升当前 Pi”排序：

| 工具 | 类型 / 许可 | 适配与结论 | 本机状态 |
|---|---|---|---|
| `ui-ux-pro-max` + `ui-styling` / `design-system` / `design` / `brand` 等 | Skill · MIT · 本地 Python 检索，无网络 | 设计系统、UX 检查单、字体/配色/响应式知识库。本机试跑 `--design-system "healing reading desktop app..."` 输出的是 “Hero + Testimonials + CTA” 营销落地页建议，提示它更适合做检查单，**必须服从 `DESIGN.md`** | 已安装到 `~/.agents/skills/`（全局，7 个技能） |
| Anthropic `frontend-design` | Skill · Apache-2.0 · 纯 prompt | 反模板审美、字体/版式/文案纪律，适合写新界面前做一次“设计总监评审” | 已安装到 `~/.agents/skills/frontend-design` |
| `gemini-frontend-design`、`taste-design` | Skill · 已有全局技能 | 前者偏网页视觉方向与动效，后者偏语义设计系统/anti-slop；已在 Pi 可用 | 原有全局技能 |
| Playwright MCP (`@playwright/mcp@0.0.87`) | MCP · Apache-2.0 · 本地 stdio | 浏览器自动化、截图、可访问性快照，直接服务 `web/dist` 阅读面与 `web/prototype`；已禁用遥测、独立 profile、headless | 已写入 `~/.pi/agent/mcp-adapter.json`；`pi-mcp-adapter doctor` 显示 **ok, 25 tools** |
| Chrome DevTools MCP (`chrome-devtools-mcp@1.16.0`) | MCP · BSD-3-Clause · 本地 stdio | 性能 trace、console/network、无障碍审计；显式 `--no-usage-statistics --no-performance-crux` 关闭上报 | 已写入同一配置；doctor **ok, 37 tools** |
| Figma Dev Mode MCP | MCP · 需 OAuth / 配额 | 适合有设计稿时读取变量与截图；对 GPUI 只能人工翻译，且 Pi 不在官方客户端目录 | 未配置（需用户账号） |
| Google Stitch MCP / Skills | MCP/Skill · 需 API Key 或 OAuth | 生成屏幕/React 稿与 DESIGN.md；配额与支持不透明 | 未配置（需用户凭据） |
| shadcn MCP / 21st MCP / Superdesign | MCP/CLI · shadcn 为 MIT、免认证本地 npx；21st/Superdesign 需云账号 | 当前 WebView 是原生 TypeScript + DOM，不是 React/Tailwind，shadcn 与 21st 直接价值低；Superdesign 需登录且偏 Web 设计稿 | 未配置 |

**已实际执行的安装与验证**

```powershell
# 全局 Skills（Pi 自动发现 ~/.agents/skills）
npx -y skills add anthropics/skills -s frontend-design -a pi -g -y --copy
npx -y ui-ux-pro-max-cli init --ai universal --global

# MCP 配置已写入 %USERPROFILE%\.pi\agent\mcp-adapter.json
# 三个服务器均验证可启动：
node "$HOME/.pi/agent/npm/node_modules/pi-mcp-adapter/cli.js" doctor
# magpie-memory: ok, 4 tools
# playwright: ok, 25 tools
# chrome-devtools: ok, 37 tools
```

**使用方式（新开会话或 `/reload` 后）**

- 设计新页面：先读 `DESIGN.md`，再按需调用 `/skill:frontend-design`、`/skill:ui-ux-pro-max`；把输出当候选，不当规格。
- WebView 验证：`mcp({ search: "playwright" })` → `mcp({ tool: "browser_navigate", args: { url: "http://127.0.0.1:4178/index.html" } })`；截图与 AX 快照存档到 `target/mcp-playwright/`。
- 性能与控制台：`mcp({ search: "chrome devtools performance" })`；不向 Google 发送使用统计或 CrUX。
- 原生 GPUI 窗口仍以 `cua_repl` + 真实 `glow-reading.exe` 为准；浏览器工具不能替代原生视觉证据。

安全边界：MCP server 以当前用户权限运行，只在受信任项目使用；不要把 API Key/Token 写进项目文件或提交记录。

## 5. 本轮从研究到代码的落地清单

| 问题 / 目标 | 落地 | 证据 |
|---|---|---|
| 分页翻页整页空白（P0） | 在分页模式把 `append/prepend` 同步分派给默认管理器，修复跨章 `clear()` 后不显示新 iframe | 新增 Playwright“原地重排后跨章翻页”用例通过；真实 Windows 窗口切分页→下一页显示第二章、进度 20% |
| 重开丢划线 / 切模式丢位置 | 保留并验证 CFI 锚点恢复；分页下创建玫红划线→返回书房→重开→墨痕和页边色标恢复；分页⇄滚动后章节/进度保持 | CUA 实机走查（本轮会话；分页重开墨痕可见、20% 标注保持）；Playwright `saved highlights are restored`（滚动模式）与 `short-chapter ... mode switches`（章节 CFI `/6/8/`、`progress<1`）通过 |
| 阅读区常驻横向滚动条 | `.epub-container` 强制 `overflow-x:hidden`，运行时同步；仍可程序化 `scrollLeft` | CUA 实机滚动模式截图无横条；Playwright 分页/跨章/重排测试通过 |
| 中文 PDF 被判无文本层 | 字面量 PDF 字符串也走完整 ToUnicode CMap 解码；修复 CID 以 `0x01` 开头的哨兵冲突 | 本地保留的 `fpdf2` 中文样本（`target/cua-e2e-1217/inputs/test.pdf`，非入库）经 `import_file` 导入成功，正文正确提取“微光测试：第一章…”；新增合成单测通过 |
| 进度语义滞后 | WebView `<progress>` 同步显式 `aria-valuemin/max/now/valuetext` | 原生 AX 树进度 Value 与视觉同步更新（本轮复验） |
| 阅读工具箱卡片读屏不可见 / 侧栏入口不可见 | 工具卡、侧栏入口、书列打开/更多操作补 `Role::Button` 与可访问名称 | CUA AX 树可读出 8 张工具卡、氛围声景/电台/偏好设置/书房等按钮 |
| 共读抽屉右侧裁切、按钮出窗 | 抽屉根节点 `min_w_0` + 横向裁剪；说明文字与支持卡改纵向布局，`min-w-0` 允许中文换行 | 实机截图 356px 抽屉内卡片完整，按钮位于可滚动区域且 AX 可达 |
| 书摘卡/票根 PNG 缺字与版式 | 书摘卡改为几何引号，封印/票根改用有 CJK 字形的 UI 字体 600 字重；短摘录与批注块垂直居中、批注盒随内容收缩 | 重新渲染短/长书摘卡与完读票根 PNG 实看，无三点缺字、无 40% 空白，单测通过 |
| 续读卡章节与正文不符 | 章节起点（CFI 偏移 0）显示该章开头真实原文，不再回退到上一章 `recent_tail` | 实机返回书房截图：第二章标题不再配第一章末尾；单测与编译通过 |
| 声景配方名不同步 | 应用配方时清空旧单轨 preset；胶囊/启动提示按 recipe 本地化名称显示 | 代码路径修正，相关声景单测通过 |
| 普通阅读不计入静读月历 | 前台阅读时计时，离开书页/切书/失焦/关闭窗口时冲刷入 `reading_sessions`（60 秒进位、无定时唤醒）；静读计时开始前先结算普通时段，完成后重新起算，避免双计 | 实机验证：阅读 >60 秒后返回书房，`state.json` 中 `reading_sessions` 1 条 / 1 分钟、`reading_minutes_today=1`；UI 测试全绿 |
| 英文界面截断与重叠 | 快捷键行可换行 + 键位徽标不收缩；侧栏品牌缩为 “Glow” 并优化宽度；内置作者名与电台语音标签英文化；同步/AI 错误文案指向真实入口 | 实机切 English：快捷键弹窗、侧栏、工具抽屉无重叠；`cargo check` 通过 |
| 专注模式 Esc 两次 / 抽屉不收起 | 进入专注复用 CloseEcho 清抽屉/搜索/AI 预览并收起侧栏；之后的 Esc 一次退出专注（保留“弹层→抽屉→专注”的既有优先级） | CUA 实机：带抽屉进入专注后只剩正文，按一次 Esc 退出；UI 回归 109 项通过 |
| 书签列表难辨认 | 新增书签时把标签写成“章节 · 百分比”，保留旧数据兼容 | 代码路径修正；UI 回归 109 项通过 |
| 书房过于空、缺治愈氛围 | 窗景透明度从 3.5% 提升到亮色 20% / 暗色 13%，纸卡保持不透明；无封面书生成有书脊与首字的排版封面 | 实机亮色书房截图：云上小屋窗景可见、续读卡像纸页、封面不再是无字色块 |
| 书摘/票根内部编号与导出 | 保持 `completion_ticket_no` 与底层原始记录不变（同步/备份兼容契约要求）；所有可读界面与导出继续过滤系统编号 | `cargo test -p glow-core --all-features --locked` 100 项通过（含导出过滤与底层保留测试） |

### 本轮验证记录（2026-12-18）

- `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过。
- `cargo test -p glow-core --all-features --locked`：**100 passed**；`cargo test -p glow-reading --locked`：**27 passed**；`cargo test -p glow-reading --features ui-test --locked`：**109 passed**。
- `cargo test -p glow-mobile-ffi --locked`：**5 passed**；`cargo test -p glow-e2e --locked`：**8 passed**。
- `cd web && npm run build` + `npx playwright test tests/reader.spec.ts --project=reader`：**38 passed**（含新增跨章分页回归）。
- `powershell -File scripts/smoke-windows.ps1`：输出 `GLOW_SMOKE_OK native_window webview epub toc selection echo search highlight typography progress mood_ai journal bookmark mode theme visibility location`。
- 原生 CUA 实机走查：分页跨章翻页、重开恢复墨痕、分页⇄滚动保位、进度 AX 值（40%=40）、共读抽屉不裁切、工具箱 8 卡 AX 可读、配方名同步、English 快捷键弹窗、普通阅读入账、专注态单次 Esc 退出。
- `pi-mcp-adapter doctor`：`magpie-memory: ok, 4 tools`；`playwright: ok, 25 tools`；`chrome-devtools: ok, 37 tools`。
- 导出样张检查：`target/quote-short.png`、`target/quote-new.png`、`target/ticket-new.png`（开发产物，未入库）。

### 已知边界与后续路线

- WebView 仍基于 `epub.js 0.3.93` 的 CSS 多栏；竖排、RTL、ruby、跨 XHTML 脚注是独立渲染路径，当前不能宣称完整支持。若这些成为目标用户 P0，应并行验证 `foliate-js` 或 Readium，而不是继续叠 CSS 补丁。
- 全书搜索与 `locations.generate()` 当前仍在 WebView 内遍历；大书应在 Rust/SQLite 导入阶段建文本索引并返回章节/字符区间，再按需映射 CFI。
- E2EE 同步/E2EE 备份恢复、移动端 C-ABI、真实外网 OPDS/RSS 与长时间听书渐弱需要独立环境/账号验收，不在本轮“无凭据实机”证据内。
- 本轮研究是设计与工程依据，不替代真实用户可用性测试；建议下一轮招募 5–8 位目标读者，完成“30 秒开始阅读—划线—听书—合上书”的任务测试并记录情绪曲线。

## 6. 分报告索引

- [`01-reading-products.md`](01-reading-products.md) — Readwise Reader、Matter、iA Writer、Bear、Apple Books、Kindle、微信读书等定位、收费、功能与可借鉴清单
- [`02-calm-visual-ia.md`](02-calm-visual-ia.md) — 安静/高级视觉系统、字体、留白、动效与 15 条 DESIGN 建议
- [`03-radio-audiobook-ux.md`](03-radio-audiobook-ux.md) — Mineradio、BBC Sounds、Libby、Audible、Calm、Endel 等电台/听书/声景交互与同步朗读路线
- [`04-reader-engineering.md`](04-reader-engineering.md) — epub.js/foliate-js/Readium/Calibre 的定位、批注、分页与安全工程实践
- [`05-ai-reading-privacy.md`](05-ai-reading-privacy.md) — 防剧透共读、引用、本地 RAG、BYOK 与隐私边界
- [`06-design-engineering-workflow.md`](06-design-engineering-workflow.md) — 令牌、视觉回归、可访问性与 CI 工作流
- [`07-skills-and-mcp.md`](07-skills-and-mcp.md) — 前端 Skills 与 MCP 工具的逐项核查、安装方式与许可
- [`08-accessibility-qa.md`](08-accessibility-qa.md) — WCAG 2.2、EN 301 549、桌面无障碍与测试清单
- [`09-chinese-reading-apps.md`](09-chinese-reading-apps.md) — 中文阅读/听书产品共同模式、反模式与 12 条设计
