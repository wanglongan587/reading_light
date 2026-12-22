# 治愈系阅读软件 · 第三轮全网研究总纲（2026-12-22）

> **方法**：20 个并行 `researcher` subagent（任务书见 `target/research-round3.js`），每份报告 250–560 行，结构统一为「摘要 / 关键发现 / 可直接落地的规格 / 对微光阅读的建议 / 与现有实现的差距 / 矛盾与缺口 / 来源清单」。本文件是跨报告综合、落地映射与裁决记录。
> **与前两轮的关系**：第一轮（`docs/research/README.md`，2026-12-17）给方向，第二轮（`docs/research/round2/README.md`，2026-12-18）把形容词变成规格；本轮只补**更新的事实、更细的数字、可直接落地的规格**，不重复旧轮的定性结论。
>
> **检索限制（如实记录）**：
> 1. 本轮 `web_search` 的 Exa provider 在几乎所有报告里全程 HTTP 429（免费配额耗尽），`parallel` / `tavily` / `jina` 无 key；`source_check` 因无可用检索后端**全程未使用**（多份报告明确写「未做独立二次校验」）。因此 20 份报告的证据链统一改为**直接抓取已知权威 URL**：W3C / MDN / MDN BCD 原始 JSON / Microsoft Learn / Chromium 源码 / crates.io 与 npm registry / 官方仓库 raw LICENSE 与源码 / 论文 PDF / Apple iTunes Search API / HN Algolia / GitHub REST。
> 2. 后果一：**没有任何「搜索发现型」证据**，凡未直读原文者一律标「待核实」；后果二：**社区反馈类证据稀缺**（Reddit / V2EX / 小红书 / App Store 评论流多未回源，英文社区只剩 HN 与 PTT）；后果三：所有标「手算」的对比度 / 亮度 / HSL 数字（R04 §A-6、R10 全部 CR）落地前必须由 `scripts/check-contrast.mjs` 或真实渲染复核。
> 3. 因检索受限而停留在「待核实」的关键项：WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串（R07）、`timeline-scope` 在 WebView2 159 是否可用（R09）、axe 4.14 `label-content-name-mismatch` 对「×」关闭按钮的判定（R19）、Midjourney / Storyset / ManyPixels / Humaaans / Streamline / SF Symbols 的许可条款（R17）、`suncalc` 许可（R10）、Kokoro v1.1-zh 体积与桌面 x86 实测 RTF（R05）、EBU R 128 s2/s3 的具体目标值（R04）、Spotify Wrapped 引发焦虑的可引用证据（R15，本轮零来源）、Page Flows 各录屏的录制日期与 App 版本（R02）、Material Design 空状态页原文（R02）、CSS Color 4 命名色 hex 未逐字抓取（R10）、APCA 查找表具体数值（R10）、Cochrane 蓝光过滤综述与 AOSP 夜间色温源码（R10，均 404）。

## 0 报告索引

### 0.1 索引表

| 编号 | 主题 | 一句话结论 | 本轮被哪条 lane 落地 |
|---|---|---|---|
| R01 | 「高级优雅」阅读界面逐屏拆解 | 高级感 = 零深度零噪点（`depth 0` / `noise 0`）+ 形状三档（控件 8px / 容器 16px / 胶囊 30px）+ 封面唯一静止阴影 `0 1px 3px rgb(0 0 0/.12)` + 中文专属体例（1.6 / 2em / 1em / justify） | shell（封面工艺）、typo（体例与版心）；页眉页脚 48px 带几何与「中文默认体例层」**未落地** |
| R02 | 冷启动与「打开 30 秒就爱上」 | 把「读到正文」压到 0–5 秒：权限/账号/问卷全部前置的 4 个产品 TTV 为 41s / 102s / 196s / 293s，只把账号后置的 2 个为 4s / 39s；NN/g 明确「视觉定制不属于首启」，空状态必须给系统状态说明 + 就地学习线索 + 可直接执行的路径 | shelf-craft |
| R03 | 阅读器正文页交互细节 | 翻页动画必须三档可选且默认无位移；选区浮层缺 6 个定位常量与消失时机；「我在哪」播报有官方格式可抄（Thorium `Shift+Ctrl+K`） | reader-motion（翻页/选区几何）、reader-a11y（快捷键与「我在哪」） |
| R04 | 电台舞台与播放器形态 2026 | 玻璃在非激活态因 `opacity<1` 成为 backdrop root 而**整块失效**；词卡「透光」滑块是死控件；纯白底景上 α=0.38 遮罩只有 ≈2.1:1 | radio-bugs（+ radio-scenes 取播放器形态） |
| R05 | 听书：逐句跟随、引擎与离线模型 | 句级时间轴 = 段边界（零成本），真正缺的是**预取**与**单段失败不终止整书**；Kokoro 桌面 RTF 必须实测（树莓派 4 上 v1.0 为 4.470） | tts |
| R06 | 程序化声景合成与混音 | 均匀间隔 = 节拍器、T60 与频率脱钩 = 电子 beep、6 轨全干声 + 母线 tanh 是「廉价」的三大来源 | soundscape |
| R07 | 电台 WebGL2 舞台：技法、许可与性能分级 | 每帧 `gl.getError()` 是被 MDN 点名的阻塞调用；调速器量的是 JS 提交耗时而非 GPU 出帧；Chromium 已把 SwiftShader 自动回退标为废弃（desktop milestone 139）并试验 WARP | radio-bugs、radio-scenes |
| R08 | 中英混排排版与字体工程 | WebView2 159 可白拿 `text-spacing-trim` / `text-box-trim`；Chromium 应用字体默认声明的 `chws` 却不应用 `halt`；内嵌子集必须改名（OFL 保留名称） | typo |
| R09 | 平静产品的动效与微交互 | 进入/退出必须拆成两条 transition（基础态写退出、打开态写进入）；位移换 `cubic-bezier(.2,0,.38,.9)`；定位脉冲每帧触发全文档 style recalc | reader-motion |
| R10 | 色彩与主题系统 | 「按目标对比度求解颜色」必须放构建期（CSS `contrast-color()` 只返回 white/black）；HSL S<80% 门禁会误杀暗色柔和强调色；`.glowtheme` 导出走 `validate`、导入走 `validate_strict`，旧档导出的包会被拒 | **本轮无 lane 直接落地**（tooling 只接线 tokens / contrast 门禁） |
| R11 | 前端设计 Skills 与 MCP（2026-12） | MCP 官方 Skills over MCP（SEP-2640）已 Final 但 Pi 不支持；`pi-mcp-adapter` 7.0.1 有一条**未发布**的 Windows 命令注入修复；两个已装技能会主动把暖纸面判为 AI 痕迹 | tooling |
| R12 | 设计工程工作流与质量门禁 | 五个门禁已建好但**一条都没进 CI**；axe 官方明说不测隐藏区域，而微墨条 / 注脚卡 / 回退条 / 专注栏默认全部隐藏 → 交互密度最高的面零自动覆盖 | tooling、reader-a11y |
| R13 | 「有趣、惊艳、想截图分享」的功能灵感库 | 被验证的「惊艳」不是新交互而是**把时间变成可见物**（墨园 40+ 花木 / BookTuning 蜡烛）；划线产品的付费点被一手验证在「卡片模板 + 长图 + 保留出处」（Readmate ¥18 一次性买断） | shelf-craft、journey、quotecard |
| R14 | 手账 / 情绪日记 / 表达性写作 | 书写区没有字体族（写的字和回看的字不是同一种）、草稿不落盘、提示语应从「通用问题」转向「你手边的材料」、锁态泄露面比现有规格多一处（通知 / 小组件 / 日历摘要） | journal |
| R15 | 仪式感与不焦虑的留存 | 伤害来自「断裂的呈现」而非连续记录本身（7 项研究：效应只取决于日志如何呈现）；完读判定要对齐最严格一档；阶段回顾应是五段单列、零绩效的「旅程」 | journey、journal（锁态）、shelf-craft（微文案） |
| R16 | 桌面壳层的「高级感」 | 只有 `Opaque` 背景才启用亚像素文字抗锯齿 → 书页必须 Opaque、Mica 只能给书房/手账；窗口状态零记忆；Windows 拿不到遮挡通知，「遮挡即停帧」不可实现 | shell |
| R17 | 视觉资产：封面、插画、图标、纹理 | 全站存在三套图标线宽（2 / 1.8 / 1.5px）；RemixIcon 2026-01 换成自撰许可；unDraw 明文禁止任何 AI/ML 用途；LottieFiles 的同条款要求与仓库 MIT 冲突 | quotecard（纹理与字体作为资产）、shell（封面配色与书脊） |
| R18 | AI 在阅读软件里：用户想要什么、讨厌什么 | 用户最讨厌的不是「替你读」而是「乱掰」（一手案例：修正耗掉约 20% 额度）；引文只能来自本地原文（模型只返回 evidence id）；端侧主力已从 `qwen2.5:7b` 换成 `qwen3.5` | **本轮无 lane**（P0 缺口：引用回原文） |
| R19 | 无障碍与包容性 UX | 选区墨条对键盘用户不可达（只 `showPopover` 不移焦）；正文没有键盘选文起点；axe 门禁不含 WCAG 2.2；四色墨痕只有颜色不同 | reader-a11y |
| R20 | 跨设备连续性与数据安全感 | 「已同步」必须是可点开的状态位而不是一句 summary；冲突必须显式化（当前同 CFI 的远端批注被静默丢弃）；架构里没有「设备」概念；开启 E2EE 后旧明文快照仍在历史里 | **本轮无 lane** |

### 0.2 本轮新增的关键事实速查（跨报告）

| 事实 / 数字 | 来源 | 用在哪 |
|---|---|---|
| 首启 TTV：账号后置 4s / 39s，前置 41s / 102s / 196s / 293s | R02 A1–A4 | shelf-craft 首启重排 |
| NN/g：视觉定制不属于首启；空状态三职责 | R02 B2 / C1 | shelf-craft |
| 形状三档 8 / 16 / 30px、`border 1px`、`depth 0`、`noise 0` | R01 #13 | DESIGN §2.2 形状令牌 |
| 封面静止阴影 `0 1px 3px rgb(0 0 0/.12)`；提起 `scale(1.04)` + 200ms `cubic-bezier(.2,0,0,1)` | R01 #17 | shell |
| CJK 默认体例 `lineHeight 1.6 / textIndent 2 / paragraphMargin 1 / fullJustification true` | R01 #11 | 未落地（待裁决 2） |
| WebView2 Evergreen 稳定版 159.0.4402.55（2026-12-15），两周一版 | R08 #1 | 全部 web lane 的能力基线 |
| `text-autospace` / `hanging-punctuation` 在 Chrome 至今零支持（caniuse 4–162） | R08 #2 / #3 | 中西文间距必须自建 |
| 霞鹜文楷 v1.530（2026-10-18），chws 越界 issue #192 仍 OPEN | R08 #7 | typo（`"chws" 0`） |
| 动效：进入 140ms 减速 / 退出 100ms 加速；位移 `cubic-bezier(.2,0,.38,.9)` | R09 #1 / #2 | reader-motion |
| 定位脉冲 1.5s 内每帧触发全文档 style recalc | R09 #3 | reader-motion（CDP 量化） |
| 界面音效峰值 −24 ~ −30 dBFS、全部 <3s、默认关闭 | R09 §3 | 未落地 |
| 电台玻璃遮罩：α=0.38 ≈ 2.1:1、0.54 ≈ 3.5:1、0.62–0.64 ≈ 4.5:1（手算） | R04 A6 | radio-bugs |
| Chromium「Remove SwiftShader fallback」desktop milestone 139；Windows 试验 WARP | R07 #1 / #2 | radio-bugs |
| 气泡阻尼 `d = 0.043f + 0.0014f^1.5`（400Hz → T60≈0.22s） | R06 A1 | soundscape |
| 风铃实测 5 模态增益 `[0.0787, 0.1849, 1.0000, 0.0136, 0.0275]` | R06 A2 | soundscape |
| EBU R 128：−23.0 LUFS、真峰值 ≤ −1 dBTP | R06 §2.5 / R04 E23 | soundscape（未进任务书） |
| 听书段间静音 350ms；Kokoro v1.0 在 RPi4 2 线程 RTF 4.470（311 MB） | R05 摘要 1 / 3 | tts |
| Day One 2026.24「每隔几秒自动保存」；2026.25 起始面板由 Prompts 改为 Journaling Suggestions | R14 A1 / A2 | journal |
| 微信读书：`progress=100` 且有 `finishTime` 才算读完；阅读日 06:00 起、有效阅读日 1 分钟 | R15 A1 / A2 | journey / 未落地 |
| AI 引文只能来自本地原文（evidence id）；`sqlite-vec 0.1.10-alpha.4` 为 pre-v1 | R18 §B / §C | 未落地 |
| E2EE 开启后旧明文快照仍在历史里；口令下限 6 位 | R20 摘要 4 | 未落地（待裁决 11） |
| RemixIcon 2026-01 改为自撰许可（禁 logo / 禁竞品图标库 / 禁独立售卖） | R17 #2 | 资产清点 |
| WCAG 2.2 共 86 条 SC；axe 4.14 里带 `wcag22aa` 的只有 `target-size` 且默认禁用 | R19 #1 / R12 #3 | reader-a11y / tooling |

## 1 第一性原理：这一轮把「治愈 + 高级 + 人性化 + 有趣」拆成了什么

1. **治愈 = 不呈现断裂，而不是不统计。**
   - 依据：R15 #1 —— 消费者研究（7 项研究）证明完整 streak 提高后续参与、断裂 streak 降低后续参与，且该效应**与实际行为无关、只取决于日志如何呈现**；断裂归因于自己时伤害放大、可修复时减弱。
   - 可验收规则：任何回顾视图只画密度，不画连续、不画断签、不画归因，绝不出现「你已经 N 天没读」。
   - 数字：阅读日切分点 **06:00 → 次日 05:59**、有效阅读日门槛 **1 分钟**（R15 A2，微信读书官方口径）；阶段回顾五段单列、零绩效数字。

2. **高级 = 数字纪律 + 零深度零噪点。**
   - 依据：R01 #3 / #13 / #17 —— 形状三档（控件 8px / 容器 16px / 胶囊 30px）、`border 1px`、`depth 0`、`noise 0`；封面只有一条静止阴影。
   - 数字：封面静止 `0 1px 3px rgb(0 0 0/.12)`，提起 `scale(1.04)` + `0 14px 32px rgb(0 0 0/.22), 0 3px 8px rgb(0 0 0/.12)` + 200ms `cubic-bezier(.2,0,0,1)`；正文 19px / 1.85 / `min(var(--glow-width), 44em)`（R08 §D）；全站图标统一「24 画布 + 2px 圆头，≤16px 渲染用 1.5px 光学档」（R17 §4）。

3. **人性化 = 每个打断都有退路，且键盘可达。**
   - 依据：R03 S1 #14 / #23 + R19 §B-1 / §B-2 —— 微墨条现在只 `showPopover` 不移焦，键盘用户要 Tab 穿过整篇正文才能到墨条。
   - 规则：`Alt+M` / `Shift+F10` 把焦点送进墨条、`Esc` 还焦；`Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行选文（不拦截裸方向键）；`Shift+Ctrl+K` 播报「章节 / 小节 / 进度」。
   - 数字：微墨条 6 个定位常量 —— 与选区间距 10px、视口安全边 8px、选柄避让 24px、宽度上限 `min(92vw, 520px)`、换行策略、消失时机（失选 / 滚动 / Esc / 点击外部，100ms 淡出）。

4. **首因 = 价值先于摩擦。**
   - 依据：R02 A1–A4 —— 把权限/账号/问卷全部前置的 4 个产品 TTV 为 41s / 102s / 196s / 293s，只把账号后置的 2 个为 4s / 39s；NN/g 明确「视觉定制不属于首启」（反例 Reflectly 强制先选配色）。
   - 规则：首帧即书房、示范首段必须可读（`Action::OpenDemo`）、隐私说明改为就地可关闭、选空间移出首启；空状态必须同时给系统状态说明 + 就地学习线索 + 可直接执行的路径。

5. **动效 = 只解释因果，并且可以被量化。**
   - 依据：R09 #1 / #2 / §4 —— 现状所有浮层把 `transition` 写在基础态，关闭时沿用进入的减速曲线与时长；全站只有一条 `cubic-bezier(.22,1,.36,1)`（自算等价 `easeOutQuint`，纯减速，用于位移像弹射）。
   - 规则：基础态写退出（100ms、加速）、打开态写进入（140ms、减速）；位移用 `cubic-bezier(.2,0,.38,.9)`、淡入保留现曲线；可召回元素（墨条、注脚卡、工具条）关闭用 standard 而不是 exit。
   - 验收线：`ΔLayoutCount = 0`、`ΔRecalcStyleCount ≤ 1`、静止 10 秒 `beginFrame.hasDamage === false`、转场期间 0 条 LoAF；音效默认关闭、峰值 −24 ~ −30 dBFS、全部 <3 秒。

6. **声音与舞台 = 物理正确 + 一定可降级。**
   - 依据：R06（van den Doel 2005、Lukkari & Välimäki 2004、FoleyAutomatic 2001）＋ R07（MDN WebGL best practices、Chrome Platform Status）。
   - 数字：事件间隔改指数分布 `Δ = −ln(u)/λ`；阻尼 `d = 0.043f + 0.0014f^1.5`（400Hz → T60≈0.22s，1500Hz → ≈0.047s）；风铃 5 模态增益 `[0.0787, 0.1849, 1.0000, 0.0136, 0.0275]`、T60 `[40, 7, 2, 1, 0.5]` 秒；单轨 −23.0 LUFS、母线真峰值 ≤ −1 dBTP。
   - 舞台：每帧 ≤ 2 次全屏 pass + 1 次半分辨率 pass；`getError()` 只在 warmUp / 编译链接 / 诊断采样时调用；WebGL2 上下文创建失败必须优雅落到 Canvas2D。

7. **可核对、不静默丢数据。**
   - 依据：R18 §B（引文只能来自本地原文、召回不足就说不知道、代价前置、语音不等于免检）＋ R20（Obsidian 四态状态位与冲突副本、1Password Emergency Kit、Proton 恢复短语）。
   - 规则：模型只返回 evidence id，应用侧按 id 取 `quote`/`cfi`；发送前一行 `将发送 {n} 段、约 {k} 字已读正文给 {provider}`；同步状态是四态可点开状态位 + 可筛选活动日志；冲突产生副本而不是静默丢弃（当前 `merge_highlights` 对同 CFI 的远端批注直接丢）；恢复密钥走「生成 → 保存 → 复述校验 → 确认」四步并写明「我们无法替你恢复」。

## 2 本轮已落地（13 条 lane）

> 依据 `target/lanes-round4.js` 的任务书**如实描述「计划落地」**。**以各 lane 的 `docs/lanes/<key>.md` 报告与最终门禁为准，本表不代表任何一项已通过实测。**
>
> **最终状态（2026-12-22）**：下表 13 条 lane **全部已合并进 `main`，且合并后的 main 通过全部门禁**（`cargo fmt` / `clippy -D warnings` / core 213 / mobile-ffi 5 / desktop ui-test 219 / e2e / 桥接契约 / `npm run build` + 全部 Playwright project 103 / 令牌·对比度·漂移·着色器来源·skills 五条设计门禁 / `web/dist` 一致性）。逐条门禁的真实输出、修复与裁决见 [`../../lanes/GATES.md`](../../lanes/GATES.md)；**未上线 / 未验证项见 §2.2**。

| lane key | 目标 | 依据报告 | 关键规格数字 |
|---|---|---|---|
| `typo` | 内嵌字体与排版：任何机器上长一个样，不再依赖系统装了什么字体 | R08 全文、R01 排版相关 | 字体总大小 ≤ 50MB；霞鹜文楷 Regular + Medium 与 Newsreader（**禁 CFF2 可变字体**）；正文加 `line-break: strict`、`text-spacing-trim: space-all`、`font-synthesis: none`、`font-kerning: normal`，对文楷显式 `font-feature-settings: "chws" 0`；`font-display: swap`；字体加载失败时不得白屏、不得阻塞首屏超过 2.5s；测试断言阅读面顶层与章节 iframe 内 `document.fonts.check('19px "LXGW WenKai"')` 为 true、电台页同样为 true |
| `reader-motion` | 阅读面动效从「能跑」到「克制且可验收」，并消灭两处性能/规格违背 | R09 全文、R03 摘要 + 翻页/选区几何 | 基础态写退出（100ms、加速曲线）、`:popover-open` / `.is-visible` 写进入（140ms、减速曲线），只动 transform/opacity；新增 `--ease-move: cubic-bezier(.2,0,.38,.9)`；`#ambient-light` 改 `animation-timeline: scroll()` + `timeline-scope`（不滚动就一帧都不产生）；定位脉冲改造前后用 CDP `Performance.getMetrics` 的 `RecalcStyleCount` / `LayoutCount` 各量一次；翻页默认档无位移、仅 ≤120ms 且幅度 ≤6% 的溶解，减动下保留 ≤100ms 溶解；`#selection-pill` 补 6 个定位常量 |
| `reader-a11y` | 键盘与读屏用户能真正划线、批注、知道自己在哪；四色墨痕不只靠颜色区分 | R19 全文、R03 快捷键与「我在哪」、R12 状态驱动扫描 | `Alt+M` 与 `Shift+F10` 把焦点送进墨条、Esc/关闭后还焦；`Alt+Shift+←/→` 逐词、`Alt+Shift+↑/↓` 逐行（`Selection.setBaseAndExtent()`，不拦截裸方向键）；`Shift+Ctrl+K` 礼貌播报一行；四色各加一种形状/字形；错误路径改 `role=alert`（信息类保持 polite）；回退条 15 秒计时在悬停/聚焦时暂停并提供「延长 / 不自动消失」；a11y 门禁加 `wcag22aa` 并改为**状态驱动扫描**（微墨条、注脚卡、回退条、专注工具栏、抽屉逐个激活后扫，含 iframe 内正文；incomplete 单独成表，不算通过） |
| `radio-bugs` | 修掉电台舞台 4 个静默失效/违规问题，并让 Canvas2D 回退与 WebGL2 行为一致 | R04 全文、R07 全文 | 去掉 `html[data-active="false"] #stage-shell { opacity: 0.92 }`（backdrop root）；修 `--card-glass-alpha` 死控件；纯白底景遮罩下限（α=0.38 ≈ 2.1:1、0.54 ≈ 3.5:1、0.62–0.64 ≈ 4.5:1）并把词卡字号拉回 ≥24px；色散滤镜补 `blur`；`gl.getError()` 只在 warmUp / 编译链接 / 诊断采样调用；调速器改用 `gpuFence`（`fenceSync` / `clientWaitSync`）等待时长做 EWMA；`detectSoftwareGl()` 补 WARP 渲染器串；冻结时歌词过渡改瞬时、时钟停止跳动 |
| `radio-scenes` | 电台第一眼就「有画面」，并新增 3 个与现有场景不重复的治愈场景 | R07 §6 八个新场景提案 + 成本/收益重排、R04 播放器形态 | 只选成本 S/A、reduced-motion 静帧成立、与现有 23 个不重复的 3 个（不要光线步进或新纹理/帧缓冲）；场景 id 必须注册到 `RadioSceneKind` / `resolveRadioScene` / `valid_radio_scene` / 控制台列表 / i18n 中英 / Canvas2D 回退，漏一处视为未完成；着色器只允许自研或 MIT/Apache（ashima / stegu webgl-noise、three.js），**禁 Shadertoy 默认许可与 The Book of Shaders**；歌词卡周围 24px 羽化；默认舞台不得停在近乎全黑的纯玻璃星空 |
| `tooling` | 把已建好但没接线的门禁接上，并给所有 coding agent 一份不会「把暖纸面改成紫蓝渐变」的项目契约 | R11 全文、R12 全文 | 新建仓库根 `AGENTS.md`（8 条契约）；`scripts/verify-skills.mjs`（零依赖 Node ≥22，退出码 0 一致 / 1 漂移 / 2 读取失败，附三组测试向量）；`scripts/check-shader-origin.mjs` + `Taskfile.yml` 新增 `check:shaders`；`tokens-build --check`、`check-contrast`、`check-token-drift` 与 web a11y 进**阻塞** job，visual 进非阻塞（`continue-on-error: true`，注明基线平台相关）；`docs/review/web-interface-checklist.md` 抄 11 个类目 |
| `tts` | 听书从「能播」变成「可以边听边看、可以放心睡着」 | R05 全文 | 播放第 N 段**之前**发既有 `tts_highlight(text, chapter)`，段间约 350ms 静音（可配置）；播放第 N 段时后台合成第 N+1 段；单段失败跳过、连续失败 N 段才停；「正在读」状态条只在听书时出现、贴底、不进入专注工具条、不新增常驻项；听书时声景自动压低约 12 dB（600ms 斜坡）、停止后 1.2s 恢复；契约只允许新增可选字段或新变体，并重新生成 `web/src/bridge.generated.ts` |
| `shell` | 补上「不像精品」的壳层缺口：窗口没有记忆、封面像色块、缺少「去材质」总开关 | R16 全文、R01 封面阴影与形状令牌、R17 封面配色 | `native_window_state()` / `restore_native_window_state()` 存 `window-state.json`，恢复失败或窗口落在屏幕外回退居中 1280×820，smoke-test 下继续用 `GLOW_SMOKE_START_SIZE`；书房/手账评估 Mica、书页必须 Opaque（只有 Opaque 才启用亚像素文字抗锯齿），提供 `GLOW_NO_MICA=1`；封面圆角保持 6–8px、装订侧浅阴影 ≤4%、外侧页角静态暖晕 ≤4%、悬停只动 transform/opacity（200ms、`cubic-bezier(.2,0,0,1)`）；`GLOW_EINK=1` 或减少动态时一条属性关掉全部阴影/暖晕/过渡 |
| `journal` | 手账三缺口：写的字和回看的字不是同一种、草稿会丢、提示语是通用问题 | R14 全文、R15 锁态泄露与提示语 | 书写区与时间线用同一套正文字体角色（§2.3）；输入停顿约 800ms 写 `journal-draft.txt`（纯本机、不进 state.json / 同步 / 备份），重开恢复、保存成条目后清空；提示语用本地 FTS5 从最近划线取一句（「你昨天划的那一句：……」），不联网、不用模型、不预写安慰，一次一条、可关闭、无划线时不显示；锁态下系统通知 / 桌面小组件 / 日历摘要不得显示条目内容（本轮只补规格） |
| `shelf-craft` | 打开 5 秒内就有东西可读；空书房不再只是装饰性示范文字；选书按「今晚想被怎样对待」 | R02 全文、R13 Whichbook 与空状态、R15 微文案 | 首屏即书房 + 示范短篇真实首段 + 明确「读这一段」入口；隐私说明改为可关闭的就地说明；「选空间」移出首启（进入书房 3 秒内可从左下角氛围胶囊一键换）；空库三条路径（读示范短篇 / 载入公版示例 / 导入我的书）；四个情绪入口各映射 2–3 本内置作品并给「约 N 分钟读完」，不做打分、不做推荐算法、不做热度；书房首屏独立操作仍 ≤ 6、找书展开后标签仍为 5 项；微文案按 GOV.UK / Microsoft Style Guide（动词开头、删「你可以 / 请」、标题末尾不加句号、中英同步） |
| `journey` | 把「读了什么」做成可回望的旅程而不是成绩单（本轮唯一新页面） | R15 阶段回顾五段结构、R13 年度回顾的分享需求与反焦虑约束 | 五段单列：一句话开头 / 书脊墙（按读完日期）/ 时间河流（只画密度档位，不画连续与断签）/ 句子卡片墙 ≤12 张（可回原文）/ 一句可关闭的「写给明年」；原生 GPUI 静态渲染、静止态 0 FPS；零绩效硬约束：全页不出现本数排名、百分比、目标进度条、徽章、编号、连续天数、「你已经 N 天没读」；入口在手账二级入口与 `Ctrl+K`，Esc 原路返回并恢复滚动位置 |
| `quotecard` | 书摘卡从「一张图」扩成「一套可挑的版式 + 一张长图」 | R13 卡片模板 + 长图的付费点验证、R17 纹理/字体作为视觉资产 | 三个新模板（纸签竖长书签式带打孔与书签带 / 明信片横版带邮戳区与地址线隐喻 / 夜色深色卡）；同一本书 3–8 条划线排成一张长图；26 全角字/行上限、短摘录垂直居中、长摘录缩字号截断、中文标点禁则；正文 ≥7:1、辅助 ≥4.5:1（按合成后真实表面校验，深色模板尤其复算）；任何模板不得出现编号、打卡、时长统计、排名，印章/装饰不得伪造数据 |
| `soundscape` | 程序化声景从「电子 beep」变成「像真的」 | R06 全文 | 事件间隔由均匀分布改指数分布 `Δ = −ln(u)/λ`（保持各轨事件密度不变）；阻尼按 `d = 0.043f + 0.0014f^1.5`；风铃/琴音改多模态合成 + 由接触时长决定的敲击瞬态 + 早期反射/立体声去相关；粉噪按实际输出采样率重设计（Paul Kellet 精修系数只在 44.1kHz 成立，cpal 常见 48kHz）；rodio 0.20.0 已被 yank，优先升 0.20.1，API 迁移到 0.23 很小且测试全绿才考虑 |

### 2.1 13 条 lane 的共同纪律（任务书 PRE，摘录）

- 每条 lane 跑在**独立 git worktree**，只改自己拥有的文件；共享编译缓存 `CARGO_TARGET_DIR=E:/reading_light/target`，不写主工作区源码。
- 视觉与交互的唯一基准是 `DESIGN.md`（v2.4）与 `docs/UI_TRIAGE_CONTRACT.md`；研究结论与 DESIGN.md 冲突时写进报告的「规格增量」，由主会话裁决，lane 不得私自改规格。
- 不改 `DESIGN.md` / `CHANGELOG.md` / `README.md` / `docs/UI_TRIAGE_CONTRACT.md` / `Taskfile.yml` / `.github/`（tooling lane 除外）；`crates/core/src/bridge.rs` 冻结（tts lane 是唯一例外）。
- Rust：改完 `cargo fmt --all`；迭代期 `cargo check -p glow-reading --features ui-test --locked`（多 lane 共享缓存会排队等锁）；结束前只跑与自己改动相关的测试，不跑全量。
- Web：新测试一律 `web/tests/<key>.lane.spec.ts`，用 `npx playwright test --project=lane`；必须保证既有 `--project=reader` / `radio-webgl` / `radio-fallback` / `a11y` 不被弄红。
- **不提交 `web/dist`**（提交前 `git add -A && git reset -q web/dist`）；集成阶段统一重建。
- 时间预算 60–75 分钟；风险高、收益低或验证不了的任务**放弃并写清原因**，不硬做。
- 交付：`docs/lanes/<key>.md`，结构为「做了什么 / 为什么（引用研究结论编号）/ 验证证据（命令 + 真实输出摘要 + 截图路径）/ 规格增量 / 风险与未完成 / 需要别人配合」。

### 2.2 最终状态（2026-12-22：13 条 lane 已合并、门禁通过）

| lane key | 合并 | 门禁 | 未上线 / 未验证 |
|---|---|---|---|
| `typo` | 已合并 | 通过（门禁 8、9） | 电台页在软件 GL 下加载内嵌字体时主线程卡 20–25 s（测试环境现象，真机未验） |
| `reader-motion` | 已合并 | 通过（门禁 8） | `#selection-pill` 的 `scale(.98)` 与 `.hl-dot:hover::before{scale(1.16)}` 仅记录未改 |
| `reader-a11y` | 已合并 | 通过（门禁 8，含 `--project=a11y`） | 无 |
| `radio-bugs` | 已合并 | 通过（门禁 8） | **调速器真机未验证**；`html[data-top-idle]` 顶栏玻璃问题未改（需产品裁决） |
| `radio-scenes` | 已合并 | 通过（门禁 8、9） | 无 |
| `tooling` | 已合并 | 通过（门禁 9、10） | `verify-skills` 未收进 `Taskfile.yml`（只有脚本入口） |
| `tts` | 已合并 | 通过（门禁 3、7、8） | **600 ms 压低斜坡未落地**（声景侧只有布尔压低接口） |
| `shell` | 已合并 | 通过（门禁 2、5） | **Mica 未上线**（默认 Opaque）；`native_window_state()` 仅 macOS，Windows / Linux 走 bounds + 显示器 uuid 回退；真机窗口恢复未验 |
| `journal` | 已合并 | 通过（门禁 3、5） | 锁态通知面**只补规格、未实现**；无划线空态已补一句不含情绪引导的说明；派生提示每会话只取一次、跨零点「昨天」可能偏差 |
| `shelf-craft` | 已合并 | 通过（门禁 5） | **空库「读这一段」会入库**，与 DESIGN §3.1「示范不计入书库」冲突（已登记裁决，本轮未改代码）；无原生窗口截图；首启「3 秒内一键换空间」已放弃 |
| `journey` | 已合并 | 通过（门禁 3、5） | **导出已放弃**；书脊竖排长书名观感未眼验；河流 0 档墨色约 1.3:1 低于图形 3:1（已登记裁决）；无原生窗口截图 |
| `quotecard` | 已合并 | 通过（门禁 5：27 单测 passed + 1 ignored） | **未接线 UI、样张未产出、对比度未人工复算**——本轮不作为可用能力 |
| `soundscape` | 已合并 | 通过（门禁 5） | **听感待人工试听**（只有统计 / 数值验证）；与 R06 的琴音间隔分歧（对数均匀 vs 带下限的指数分布）未裁决 |

## 3 明确的边界与不做清单

### 3.1 DESIGN.md 的硬约束（不可协商）

- **原生面禁止 HTML / CSS / Shader / WebGL**：书房、手账、导航、设置、所有原生抽屉和纸签只用 Rust GPUI 的排版、线、静态填色和图像，禁止隐藏舞台；正文只用一个 EPUB WebView；原生纸签和抽屉在 WebView **外**分配互不相交的矩形（DESIGN §1.1）。
- **禁宠物及其空位、表情、火花、拖尾、虚构热度、统计徽章、读者排名和任何完读编号**；禁 Inter / SimSun / Times New Roman / Georgia / Garamond / Palatino；禁装饰双语眉题（§2.3）。
- **静止态严格 0 FPS**（§6.3）；动效只动 `transform / opacity / clip-path`，140–200ms；禁止 spring / bounce / 庆祝动效。
- **`crates/core/src/bridge.rs` 是冻结的 v1 契约**（11 命令 / 15 事件 + 两个可选字段 + 一个可选电台变体）；第三个「就地附加」字段必须走 §7.3 升版（R11 §3、R18 差距 #8）。本轮唯一例外是 `tts` lane（只允许新增可选字段或新变体，且必须重新生成 `web/src/bridge.generated.ts`）。
- **本地优先、不外发书稿**：AI 只发「本段 + 已读前文」并先本地预览；密钥、令牌与口令默认遮蔽，显隐与复制须主动触发，禁止在日志、通知或报告中回显（§2.3 / §4.2）。
- **首屏预算**：书房 6 / 书页 4 / 专注 2 / 手账 5 / 手账已锁 3（§1.2）；不新增常驻控件、不新增第二处进度。

### 3.2 因此被否决的创意（附来源）

| 创意 | 否决理由 |
|---|---|
| 划线花园的稀有度 / 图鉴解锁 / 收集进度 / 生长动画 | §2.3 禁宠物与徽章；R13 S7 只保留「只生长、不枯萎、无稀有度、无解锁计数」，且需先裁决「植物是否算宠物」 |
| 墨园式实时天气联动 | 需要位置（其 App Store 页已把「位置」列为收集项），与本地优先承诺冲突；R13 S8 只保留本地日期 / 时区方案 |
| 完读编号、读完序号（微信读书 `finishedBookIndex`）、读完率、阅读速度常驻展示、年度目标进度条 | §2.3 + R15 S4；底层字段保留、界面与导出永不显示 |
| 连续天数 / 断签提示 / 补签 / streak 冻结 / 好友对比 / 「你超过了 X% 的读者」 | R15 S4；借书卡的 14 天蜡烛条不得导出为「连续 N 天」（R13 S2） |
| 微信读书式「推荐值 xx.x%」与热门划线 | 禁虚构热度；本地优先没有群体数据（R01 P2-11、R15 A4） |
| View Transitions、`interpolate-size`、呼吸式骨架、`repeat_synced()` | 与 §6.3 的静止态 0 FPS / 逐帧无空白冲突（R09 关键发现 6/8、M12） |
| 仿真卷页（Curl）作为默认档 | 纯装饰，与「静止 0 FPS / 反 AI-slop」张力最大；R03 P2-14 建议只做「平移 / 无」两档 |
| 正文内人物名下划线（Character Tracker 式） | 需要新的 Bridge 命令，属 §7.3 升版；R13 S6 明确不做，改为纸条内列出该人物出现过的划线 |
| Lottie / Rive 素材、LottieFiles 免费动画 | Lottie Simple License 要求分发文件附带相同条款，与仓库 `license = "MIT"` 冲突（R17 摘要 4） |
| RemixIcon | 2026-01 改为自撰 Remix Icon License v1.0（禁作 logo/商标、禁据以做竞品图标库、禁独立售卖），CNCF 与 Debian 侧均判定不兼容（R17 关键发现 2） |
| unDraw / Blush 素材 | 禁再分发、禁汇编成竞品服务；unDraw 明文禁止任何 AI/ML 训练与评测用途（R17 关键发现 8/9） |
| AI 生成封面 / 插画 | 美国版权局 Part 2（2025-01-29）：仅凭提示词不足以构成人类作者；FLUX.1 [dev] 为非商用许可；与反 AI-slop 立场冲突（R17 摘要 5、R13 #24） |
| 第三方着色器代码（Shadertoy 默认 CC BY-NC-SA、The Book of Shaders） | The Book of Shaders 仓库 LICENSE 已是 All rights reserved（Copyright 2025）；只允许自研或 MIT/Apache（R07 #5） |
| 云端视觉回归 / 图像生成 MCP、superdesign | superdesign 要求登录并把当前 UI 的像素级 HTML 复刻上传云端；界面与书稿不得外发（R11 不推荐清单） |
| 导出或分享 AI 产物（音频回顾 / AI 完读信） | 出版商授权闸门（Google Expert Intelligence）+ ElevenReader「only for personal listening」；R18 §E 默认不导出、不分享、不进备份 |
| 书的地图 / 书中美食 / 人物足迹 | 本轮无一手来源（待核实）且难度 4–5，需 NER + 离线地图数据（R13 #21/#22） |
| 「写给下一位读者」 | 跨设备/跨人传递，与本地优先冲突，且无产品先例证据（R15 S1） |
| 稳定 fluids / 光线步进场景 | 成本等级 C/D，且静帧不成立（R07 §4/§7） |
| CSS Anchor Positioning 作为选区浮层唯一路径 | Chrome 125–156 为 partial、157+ 才完整；用 JS 矩形计算 + 可选渐进增强（R03 发现 30） |
| 鼠标侧键翻页 | Chromium 源码注释与代码不一致、宿主是否同时触发历史后退未核实；先做真机探测再写规格（R03 P2-13） |
| 双栏、词距/字距/段距面板、任意已装字体名输入 | Thorium / Apple 有，微光 §2.3/§2.4 未定义；列为 P2，不进本轮（R03 差距 #12） |

### 3.3 本轮明确不引入的工具与能力（避免每轮重复评估）

- **Storybook / Chromatic / odiff / stylelint**：R12 P2-14 建议把理由写进「不做」清单；本项目只有 8 张基线、共享 `node_modules` 禁止改依赖，引入组件测试链路收益低于成本。
- **Figma Code Connect**：R12 P2-15 —— 若未来真引入设计稿工具，优先「把代码与令牌暴露给 agent」，而不是把设计稿当第二真源。
- **`ux-ui-gates` MCP**：第二轮已从 `mcp-adapter.json` 移除（25 个门禁全灭，本机无 `python3`）；本轮无新证据，仍不启用（R11 §1）。
- **Impeccable 引擎 / v0 MCP / transitions.dev**：会下载二进制或把 HTML 上传到公开 Blob，对本地优先产品属于必须显式禁止的动作（第二轮结论，本轮维持）。
- **云端视觉回归**：Playwright 官方要求基线同环境，因此视觉门禁不进通用 CI，改为「基线机 + PR 附件」；只有确定性门禁（对比度、令牌、a11y、CSS 审计）进 CI（R12 矛盾 3）。
- **播放架构改动**：R06 P1-10 明确「不要为了升级 rodio 而改动播放架构」；R16 P2 也把 SMTC 列为「先做可行性 spike 再决定是否替换 rodio 播放层」。

## 4 设计 Skills 与 MCP 的结论

### 4.1 已装（及使用边界）

| 技能 | 许可 | 边界 |
|---|---|---|
| `frontend-design`（Anthropic）、`gemini-frontend-design` | Apache-2.0 | 两者都会主动把「暖纸面 / 米色」判为 AI 痕迹（后者开头即 "Explore colors beyond beige"），而九套微光空间正是暖纸面 → 必须在 `AGENTS.md` 钉死「这是既定品牌识别」，输出只当候选 |
| `ui-ux-pro-max` | MIT | 本机副本已含 `--tokens dtcg|css`、`--domain ux/icons/style/gsap`、`--rtl`、`--variance/--motion/--density`，调用路径已适配 `python`（绕开本机无 `python3` 的陷阱）→ 升级为「令牌草稿 + UX 语义检索器」；**禁止粘贴 `--motion` 与 `--domain gsap` 产出**（GSAP 为 no-charge 非开源许可，且与 §6.3 冲突）；`--tokens dtcg` 输出只能作为 `design/tokens/glow.tokens.json` 的对照稿，产物进 `target/` 不进仓库 |
| `taste-design` | — | 默认 Motion 6 + perpetual micro-motion 与 §6.3 冲突；`allowed-tools: StitchMCP` 在 Pi 上被忽略 → 只采用其色彩 / 字体反 slop 段落 |
| `design` / `design-system` / `ui-styling` / `banner-design`（claudekit） | MIT | 图像生成走 Gemini 云端、UI 走 shadcn/Tailwind → 只当「primitive → semantic → component」三层令牌的词汇参考 |
| `impeccable` | Apache-2.0 | 只保留 markdown；**不要执行 `npx impeccable install`**（会落下 `@impeccable/cli-windows-x64` 原生二进制，hooks 在模型审批之外运行，默认有遥测） |
| `oil-motion-effect`、`a11y-debugging`（随 chrome-devtools-mcp） | MIT / BSD-3-Clause | `a11y-debugging` 的 tap-target 片段按 web.dev 报 48×48，评审表里必须写明「桌面 32×32 是本产品放行线」 |

### 4.2 该装（本轮建议）

- **`scripts/verify-skills.mjs`**（零依赖 Node ≥22）：按 `skills` README 的 lockfile v2 哈希规范，对 `~/.agents/skills` 与 `~/.pi/agent/skills` 下每个技能计算规范化哈希并与基线比对；退出码 0 一致 / 1 漂移 / 2 读取失败；必须先过三组官方测试向量（空目录 `e3b0c442…`；`SKILL.md` = `# hi\n` → `93c36952…`；`SKILL.md`=`a\n` + `docs/b.md`=`b\n` → `b22c4d22…`）。
- **着色器来源 grep 门禁**：`grep -rn "sd[A-Z]\|fbm\|tonemapAgX\|pcg3d" web/src/radio` 应零命中；每个着色器文件头必须有来源声明。这是把 DESIGN §1「雨窗为自研，不含第三方着色器代码」变成可执行否定断言的唯一手段。
- **`@axe-core/playwright`**（MPL-2.0，仅 devDependency，需人工批准写 `web/package.json`）：`wcag2a, wcag2aa, wcag21aa, wcag22aa` + 状态驱动扫描 + 遍历所有 iframe；`incomplete` 单独成表、不算通过；axe 版本从 `^4.14.1` 改为精确锁定，避免 4.15 静默改变门禁。
- **`docs/review/web-interface-checklist.md`**：把 `web-design-guidelines` 的 11 个类目（Focus States、Animation、Typography、Dark Mode & Theming、Locale & i18n、Forms、Images、Performance、Accessibility、Security、Tooling）抄成自持清单，**不安装原技能**（`vercel-labs/agent-skills` README 写 MIT 但 LICENSE 两次 404，许可缺口未闭合）。
- **一条 adapter 看护项**：`pi-mcp-adapter` 下一版发布即升级；升级前禁止让任何 MCP 服务器发登录链接（见 4.4）。

### 4.3 不该装

`superdesigndev/superdesign-skill` + `@superdesign/cli`（必须登录、把 UI 复刻上传云端、还会写第二份设计真源）、Figma 社区「免 Key 无限量」fork（`@vkhanhqui/figma-mcp-go` 等 4 个包）、`@tmegit/figma-developer-mcp`、`@giljae/pi-ui-ux-pro-max`、`ui-ux-pro-max-skill-mcp` / `dsh-ui-ux-pro-max` / `uipro-cli-zh`（第三方衍生与汉化，版本不同步）、`@remotion/mcp`（2026-10-26 已关闭）、`wheresryan22/anatomy`（star 曲线异常为推断）、`cesartevisual/threejs-skills` / `adevra/unity-shader-agent-skills`、Spline / Lottie 的「MCP」（npm 搜索确认不存在）、`mermaid-mcp-app`（Pi 不渲染 MCP Apps）、Storybook MCP / Skills（无官方技能包，本项目也无 Storybook）、`npx impeccable install`、任何云端视觉回归 / 图像生成 MCP。

### 4.4 供应链与隐私边界

- **MCP 现状**：三个服务器保持不变 —— `@playwright/mcp@0.0.88`（Apache-2.0，provenance，无 install 脚本）、`chrome-devtools-mcp@1.17.0`（BSD-3-Clause）、`magpie-memory`（本地 exe）。本轮**不新增任何 MCP 服务器**；建议只加 `settings.approveTools: "destructive"`，**明确不要加 `autoAuth`**，也不要加任何 `url` 型远程服务器。
- **`pi-mcp-adapter` 7.0.1 的未发布安全修复**：CHANGELOG `[Unreleased]` 写明 Windows 上 MCP 服务器发来的登录/浏览器链接此前经 `cmd.exe` 或 PowerShell 打开，链接里的 `&notepad`、`$(notepad)` 会被当命令执行；同区块还修了 MCP Apps 内置的旧 SDK（GHSA-345p-7cg4-v4c7、GHSA-22jm-h49p-29qw）。本机三个服务器都不需要 OAuth，当前风险为零但必须记账：**有新版立刻升；升级前不接任何需要 OAuth 的 MCP 服务器**。
- **Skills over MCP**（`io.modelcontextprotocol/skills`，SEP-2640 已 Final）的客户端矩阵里没有 Pi，adapter 的 README / CHANGELOG 全文零命中 → 不要为它改造流程，继续用 `~/.agents/skills/` 本地目录。
- **Pi 直接忽略 `allowed-tools`** → 不要指望它做权限收敛；技能内容必须当不可信输入。
- 任何 `skills` CLI 调用前 `export DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`（同时关闭匿名遥测与 security-audit 请求）；任何 `npx -y` 拉包前先 `npm view <pkg> version repository.url license` 核对；`skills@1.12.1` 新增运行时依赖 `nostics@1.4.0`（诊断码库，不是遥测 SDK）。
- `gokayfem/shader-skills`（MIT）只允许引用其 `check` 规则、DEBUG_MODE 约定与 frame-budgets 测量方法，**禁止把它的 GLSL 库函数写入 `web/src/radio/`**。

### 4.5 给 pi agent 的可执行建议

1. 仓库根 `AGENTS.md` 写 8 条契约（R11 §C）：DESIGN.md 是唯一规格、skill 输出都是候选；暖纸面 / 两套字体角色 / 140–200ms + `cubic-bezier(.22,1,.36,1)` 是既定品牌识别；`ui-ux-pro-max` 的允许与禁止查询；`taste-design` 的动效哲学不适用；`shader-skills` 只借方法；禁止呼吸式骨架、持续指针追踪、`transition: all`、逐帧改宽高边距、任何上传 UI 的设计代理；门禁退出码 1 / 2 一律视为未通过，视觉与 a11y 结论必须来自真实渲染或原生窗口；未升级 adapter 前不发 OAuth 登录链接。
2. `ui-ux-pro-max` 只允许这四类查询（R11 §B，本机绝对路径、只用 `python`）：`--design-system --tokens dtcg|css`（产物进 `target/uupm`）；`--domain ux` 的语义检索（`orphan heading line balance`、`long url wraps narrow width`、`focus not obscured`、`dragging movements`）；`--domain icons`（`decorative icon aria hidden`、`icon button accessible label`）；`--domain style --rtl=full`。**禁止** `--motion <n>`、`--domain gsap`、`--persist` 写进仓库根。采纳规则：令牌输出只是对照稿，任何色值必须先过 DESIGN §2.2 的对比度公式与「每套只用一个功能强调色」。
3. 截图评审按 R12 §E 八步：脚本取证（`task fixtures && task build:web` + a11y / visual / contrast，产物进 `target/review/<branch>/`）→ `page.ariaSnapshot({ mode: 'ai', boxes: true })` 存 `*.aria.yml` → 截图只用于布局与观感 → 对照 `docs/DESIGN_REVIEW.md` 逐项判定（没有证据一律「未验」）→ 反 AI-slop 清单逐行过 → 由**没写过这段代码**的 context 独立评审 → 覆盖台账（`clear / finding / not reviewed`）→ 结论与可测试的下一轮指令。**禁止**让模型从截图判断对比度数值、**禁止**按截图坐标点击、**禁止** agent 自行 `--update-snapshots` 或修改 DESIGN.md 阈值。
4. 多 lane 并行按 R12 §G：任务契约八段（Objective / Allowed paths / Prohibited paths / Acceptance criteria / Isolation / Dependencies / Stop conditions / Budget）、路径边界 CI 检查、按依赖顺序串行合并、每次合并后其余 lane 必须 rebase 并**重跑自己的验收命令**（干净 rebase ≠ 语义无冲突）、同一时刻只允许一个集成；每个 reviewer ≤2–4 个并发 lane。

## 5 待裁决 / 待验证清单

> 证据强度标注：**一手**（官方文档 / 规范 / 仓库源码 / registry）｜**计算**（报告内手算，可复算）｜**推断**（研究者判断）｜**待核实**（本轮未取到原文）。

### A. 需要主会话裁决的规格冲突

1. **正文字体**：R08 定稿「思源宋体 SC 2.003 + Newsreader」（理由：Windows 禁 CFF2 可变字体；霞鹜文楷 chws 越界缺陷 issue #192 至今 OPEN，v1.530 未修 `？` / `》`）；而 `target/lanes-round4.js` 的 `typo` lane 任务书要求内嵌「霞鹜文楷 + Newsreader」。证据：**一手**（issue + release）＋ 单一 issue 实测（中高，需本项目自测复核）。裁决点：内嵌文楷（改名 `GlowKai` + `"chws" 0`）还是思源宋体（须先自测其是否含 `halt`/`chws`，否则 `text-spacing-trim` 会被整体禁用）。
2. **默认行高**：R01 指出 Readest CJK 默认 1.6 / 西文 1.4，微光全局 1.85（DESIGN §2.3 允许 1.5–2.2）→ 建议按语言分档。证据：**一手**。本轮无 lane 落地。
3. **页眉页脚带几何**：R01 P0-1（foliate-js 48px 栅格带、0.75em / opacity .6 / 居中省略、章节首页隐藏页眉）与 DESIGN §3.2「页眉用合格 muted 显示章节名」存在显隐冲突。证据：**一手**。本轮无 lane 落地。
4. **顶部 2px 常驻进度条**：R01 P0-3 与 R03 #7 都指出它可能是第二处进度（§3.2 页脚仅一处），且 Apple / Readest 的进度条都可拖动；`reader-motion` lane 未包含此项。证据：**一手**。
5. **场景数量文档**：DESIGN §6.2 写「共 15 场景加 auto」，代码 `RadioSceneKind` 实为 **23** 个（R04 与 R07 各自复核），任务书写 24 → **以代码 23 为准**，需更新 DESIGN §6.2 与验收用例。证据：**一手**。
6. **命中区三套数字**：DESIGN §2.3（桌面 ≥32×32 / 触控 ≥44×44）vs WCAG 2.5.8（24×24）vs web.dev（48×48）。R12 / R19 结论：门禁以 DESIGN 为准，24 视为合规底线、48 视为外部建议。证据：**一手**。
7. **强制颜色下的四色墨痕**：round2 R10 记「视觉上完全相同」，R19 读源码后认为 `forced-color-adjust: none` 会保留作者墨色、真正风险是浅色主题墨色落在深色系统画布上 → 需 Windows 高对比实机截图裁决。证据：**一手**（源码）＋ 结论冲突。
8. **`book_style` 开关位置**：实现落在「偏好设置 → 阅读空间」，DESIGN §2.4 正文写「工具 → 排版调音台」，DESIGN 自陈待裁决（R11 §3）。证据：**一手**。
9. **`--muted-ink` 漂移**：`web/src/reader.css` 的 `#4a627a` vs DESIGN `forest` 的 `#425F7D`，跨 lane 裁决未完成（R12 D10）。证据：**一手**。
10. **共享 `web/node_modules`（禁止 `npm install`）vs 每 worktree 独立依赖**：R12 矛盾 2 —— 共享可接受，但代价是任何 lane 都不能改依赖，必须写进任务契约的 Prohibited paths。证据：**一手**。
11. **E2EE 的诚实性**：R20 指出开启 E2EE 后旧明文快照仍留在 GitHub 仓库历史 / 同步盘历史里，且 `derive_key` 口令下限只有 6 位，与「零知识」承诺不匹配 → 需裁决提到 12 位或强制使用生成的恢复密钥。证据：**一手**（源码）。
12. **完读判定口径**：微信读书官方严格（`progress=100` 且有 `finishTime`，`markedStatus` 不单独认定）vs 用户观察（出现「读完了」页面或手动点也算）→ 微光需写死 `finish_reason ∈ {reached_end, manual}` 并落库 `started_at` / `finished_at`。证据：**一手**（官方接口文档）vs **社区反馈**。
13. **Canvas2D 回退的暂停语义**：DESIGN §6.3 已如实记录落差（WebGL2 暂停慢呼吸 `AMBIENT_IDLE_TIME_SCALE = 0.45`、帧间隔 ≥50ms；Canvas2D 的 `isPausedIdle()` 暂停即静止），`radio-bugs` lane 必须二选一并说明。证据：**一手**。

### B. 必须实跑 / 实测才能定

14. **定位脉冲改造路线**（R09 M2）：CSS Custom Highlight（语义干净、每帧全文档 recalc）vs SVG 覆盖层（可合成、几何只算一次）→ 先用 CDP `Performance.getMetrics` 量出 `RecalcStyleCount` / `LayoutCount` 基线再决定。证据：**一手**（Chromium 指标名）＋ 路线为**推断**。
15. **氛围光**：`timeline-scope` 在目标 WebView2 运行时是否可用**未实测**（Chrome 官方文章只写明 Chrome 115 尚不支持）；且 R09 矛盾 4 提出「若主会话认为阅读面应完全无装饰光，则应直接删除该层而不是改造」。证据：**一手**＋**待核实**。
16. **axe 4.14 `label-content-name-mismatch`**（默认开启 + 支持 CJK 分词）对可见文字为「×」、可访问名称为「收起注脚 / 关闭回退条」的判定 → 必须实跑，不能推断；另需本地 `axe.getRules(['wcag22aa'])` 打印 `target-size` 的 `enabled` 值。证据：**一手**（规则 JSON）＋ 判定**待核实**。
17. **WebView2 版本基线**：R08 记 Evergreen 稳定版 **159.0.4402.55（2026-12-15）**、Preview 160、两周一版；R09 建议在正文页打印一次 `navigator.userAgent` 的 Chromium 版本并写进验收记录（决定 `timeline-scope` / `focusgroup` / LoAF 字段 / Anchor Positioning 的可用性）。证据：**一手**。
18. **软件光栅**：Chromium「Remove SwiftShader fallback」定为 desktop milestone **139**、macOS/Linux 最早 138，Windows 另有一条同里程碑记录「试验用 Microsoft WARP 取代 SwiftShader」（记录 `accurate_as_of: 2025-07-09`）；WARP 落地后 `UNMASKED_RENDERER_WEBGL` 的实际字符串**待核实** → `detectSoftwareGl()` 正则需补 `warp|microsoft basic|lavapipe|softpipe`，并补一条「WebGL2 创建失败必须走 Canvas2D 且不崩」的回归。证据：**一手**（Chrome Platform Status API）＋ 字符串**待核实**。
19. **Mica 与 `GPUI_DISABLE_DIRECT_COMPOSITION=true`**：DirectComposition 关闭时 DWM 的 `DWMWA_SYSTEMBACKDROP_TYPE` 是否仍对 GPUI 的 D3D11 窗口生效，官方文档未覆盖 → 必须真机 Win11 验证；不生效就退到「自绘纸纹 + 不透明」，不要为了 Mica 去掉该环境变量。另：Mica 会关掉亚像素文字抗锯齿（`can_use_subpixel_rendering = is_subpixel_rendering_supported() && background_appearance() == Opaque`），书页必须 Opaque。证据：**一手**（GPUI 源码）＋ 交互**待核实**。
20. **遮挡即停帧在 Windows 不可实现**：`WindowVisibility` 文档直述 Windows 只看 `WS_VISIBLE` 与最小化、被完全盖住的窗口仍是 `Visible`（DWM 要为缩略图/Alt-Tab 继续合成）→ DESIGN §6.1 / §6.3 需降级为「最小化 / 隐藏 / 锁屏 0 帧」；且 GPUI `inactive_frame_interval` 默认约 30fps，与静止态 0 FPS 冲突，需显式调慢。证据：**一手**。
21. **`gpui-pre 0.3.11` 与上游 `main` 的行为差异**：R16 引用的多数行为修复来自 zed-industries/gpui 的 `main` 与 Release Notes；`WindowOptions` 20 个字段已核对一致，但行为修复是否 cherry-pick 进 0.3.11 未核实 → 落地前本地 `cargo doc -p gpui --no-deps` 或读 `~/.cargo/registry` 源码。证据：**一手**＋**待核实**。
22. **视觉基线可能已红**：R12 记录 `book_style` on/off 两组基线 MD5 完全相同，而 reader lane 已接线 → 3 张 `book-style-on` 基线需在基线机重生成；现有基线只覆盖 8 张 / 3 主题 / 1 视口 / 1 语言 / 默认态，1024×720、200% 缩放、强制颜色、减动、en-US、错误态/空态/锁态全部没有基线。证据：**一手**（本仓库）。
23. **阅读速度常数**：`CJK_CHARS_PER_MINUTE = 300` / `LATIN_WORDS_PER_MINUTE = 220` 本轮未找到权威出处（R03）→ **待核实**，建议改为按读者实际速度的 EMA 自适应。

### C. 本轮未落地的缺口（无 lane 承接）

24. **R10（色彩与主题）全部未落地**：OKLCH 派生脚本 `scripts/palette-solve.mjs`、14 组参考色板、6 套新主题提案（`xuan` / `kraft` / `sage` / `rouge` / `steel` / `pine`）、`ICoreWebView2Profile::PreferredColorScheme` 与主题极性同步、`.glowtheme` 导出/导入不对称与 id 重写、暖光层纳入对比度门禁、令牌生成物接线。注意：R10 的所有 CR / L / HSL S 均为**手算**（方法已用 `#808080`、`#767676` 校准，误差约 ±0.5%），必须由 `scripts/check-contrast.mjs` 复核；OKLCH chroma 上限 0.12 为**推断**。
25. **R18（AI 共读）全部未落地**：引用回原文（`BookCompanionCache.evidence` + id 白名单 + `cfi_within_parsed_boundary`）、发送前代价预览与三态位置标签（含 `is_local()` 漏判 `172.16.0.0/12`）、输出校验闸与 `boundary_fingerprint`、索引批 / 30s 查询超时 / 429 退避规格、模型预置升到 `qwen3.5`。桥接冻结下 AI 引用只能复用既有 `locate(cfi)`。
26. **R20（同步与备份）全部未落地**：四态状态位 + 可筛选活动日志、冲突副本（Obsidian 式命名）、恢复密钥四步与「无法替你恢复」文案、导入向导 v2（微信读书 `status=3` 判重 / Kindle 只有 location 无页码 / Goodreads `="…"` 与 `My Rating=0`）、`.glowbackup` 的 `manifest.json` 校验与版本字段、健康检查三级分档。
27. **其它未进 lane 的 P0 / P1**：R01 的页眉页脚带与中文默认体例层；R04 的换台声音设计（click ≤30ms / −30 dBFS + 调频噪声 260ms + 淡入淡出短 0.5s / 中 1.5s / 长 4s）与金句时间锚点；R06 的共享混响总线、每轨 −23 LUFS 烘焙、ducking 改 attack 400ms / hold 600ms / release 2500ms、去掉母线 tanh、biquad 系数降到控制率；R15 的完读仪式 20 秒脚本、提醒模块（`SuppressPopup = true` + `ToastAudio.Silent = true` + `Scenario = Default`，禁用 Reminder/Alarm）、阅读日切分点改 06:00；R17 的图标线宽统一、封面配色改 `hash(book.id) % 4`、静态纸纹 `#paper-grain`；R19 的 `epub:type` → ARIA role 注入与 iframe `lang`。

### D. 检索受限导致的「待核实」（不得当作事实引用）

28. **许可类**：Midjourney、Storyset / Freepik、ManyPixels、Humaaans、Streamline Icons、SF Symbols、Twemoji / Noto Emoji、`suncalc`、FLUX.1 [schnell]、美国版权局 Part 3（R17 / R10）。
29. **引擎与模型类**：Kokoro v1.1-zh 与 int8 包的体积与 RTF、桌面 x86（2/4 线程）实测 RTF 与内存、`matcha-icefall-zh-baker` / `aishell3` 的数据集再分发许可、sherpa-onnx 静态链接在 Windows + GPUI + rustls 下的产物体积与编译时间（R05）。
30. **标准与文档类**：EBU R 128 s2（流媒体）/ s3（电台）的具体目标值、WCAG 大字阈值在 CJK 字体下的等效字号、WebView2 默认右键菜单项清单、WebView2 能否关闭触控选区 quick menu、Material 3 时长页、Apple HIG 暗色模式与 Material 暗色主题官方数值、Cochrane 蓝光过滤综述、Windows 未打包应用的开机自启官方文档（R04 / R03 / R10 / R15）。
31. **社区与市场类**：Spotify Wrapped 引发焦虑 / 比较的可引用证据（本轮零来源）、Kindle Popular Highlights 官方文档、Hardcover / Literal 的年度回顾形态、微信读书年度报告的官方口径、Page Flows 各录屏的录制日期与 App 版本、Reddit / V2EX / 小红书 / App Store 的原始评论流（R15 / R02 / R18）。
32. **竞品「自述数字」不可当实测**：shader-skills 的 294 单元 / 133×16,384 采样 / 86.25→64.20 ms；Day One 商店页「over 15 million downloads and 200,000 5-star ratings」与同页「4.8 / 119K Ratings」不一致；Rosebud 首页「100K+」与评价区「150K+」不一致；墨园「5.0 分但只有 2 个评分」；BookTuning「Product of the Day 第 98 名 / 3 upvote / 2 评论」；BookCrossing「120 万会员」的引注是 2019 年存档页（R11 / R14 / R13）。

### E. 下一轮（第四轮）研究建议

1. 补 Presently（开源、无账号、极简）与 Obsidian 每日笔记的一手资料，验证「本地优先 + Markdown」路线的手账形态（R14 下一轮建议 1）。
2. 核实微光手账锁是否已有 PIN / 生物识别、导出是否支持日期范围（R14 建议 2）；并按 R20 把「删除本机数据不会删除你的 GitHub 仓库」写进卸载流程文案。
3. 若要做「书页派生提示」，先用真实划线样本跑一次本地 FTS5 命中率评估，命中率过低则不做的成本高于收益（R14 建议 3）。
4. 跟踪 WARP 在 WebView2 的落地与 `WEBGL_debug_renderer_info` 的可用性变化（隐私收紧方向）；若未来不可用，需引入不依赖渲染器字符串的降级判据（纯 GPU 帧时间 + 上下文丢失次数）（R07 P2-12/13）。
5. 补 R18 的端侧中文小模型在「前情提要」这一具体任务上的质量评测（本轮与 round2 同一缺口未闭合）。
6. 品牌色卡（Kinfolk / Cereal / Muji / Kvadrat / Farrow & Ball / Paper / Things / iA Writer）若项目方能提供原始色卡或截图，再做一次「结构性参考」专题；本轮不给近似 hex（R10 P2-14）。

## 6 一句话结论

第三轮把「治愈 + 高级 + 人性化 + 有趣」拆成了**可以验收的数字与规则**：治愈是不呈现断裂（阅读日 06:00 切分、回顾只画密度、全页零绩效），高级是零深度零噪点与形状 / 阴影 / 图标线宽的数字纪律，人性化是每个打断都有一条键盘可达的退路（`Alt+M` 进墨条、`Alt+Shift` 选文、`Shift+Ctrl+K` 播报我在哪），有趣是把时间变成可见物且只允许发生在书房窗景、手账纸面与电台舞台三处；13 条 lane 已按这些结论写好任务书，但**门禁接线、正文字体裁决、AI 引用回原文、同步冲突可见性**这四件事仍然悬空——前两件决定「看起来高级」能否被持续验证，后两件决定「被接住」的承诺是否成立。

## 附：本轮引用最密集的一手来源

- WCAG 2.2 规范与编辑版等级表（86 条 SC）— <https://www.w3.org/TR/WCAG22/>（R19、R12、R03、R04）
- EPUB Type to ARIA Role Authoring Guide 1.1 — <https://www.w3.org/TR/epub-aria-authoring/>（R19）
- MDN browser-compat-data 原始 JSON（`text-autospace` / `text-wrap` / `text-box-trim` / `animation-timeline` / `view-transition-name` / `css/types/color`）— <https://github.com/mdn/browser-compat-data>（R08、R09、R10）
- MDN WebGL best practices（阻塞调用、`alpha:false`、小后备缓冲）— <https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices>（R07）
- MDN `backdrop-filter`（backdrop root 规则）— <https://developer.mozilla.org/en-US/docs/Web/CSS/backdrop-filter>（R04）
- Chrome Platform Status API（Remove SwiftShader fallback / WARP）— <https://chromestatus.com/api/v0/features?q=swiftshader>（R07）
- Chromium `render_widget_host_view_event_handler.cc`（X 按钮、触控板 `finger_count`、IME）— <https://raw.githubusercontent.com/chromium/chromium/main/content/browser/renderer_host/render_widget_host_view_event_handler.cc>（R03）
- WebView2 Runtime Release Notes（159.0.4402.55）— <https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/>（R08）
- WebView2 browser flags（生产应用不要用开发期 flag）— <https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags>（R07）
- Microsoft Learn · Mica / Acrylic / Title bar customization / StartupTask / ToastNotification / FocusSessionManager（R16、R04、R15、R02）
- Fluent 2 · Motion（顶层级转场用淡入、避免闪烁）— <https://fluent2.microsoft.design/motion>（R03）
- IBM Carbon · Motion（六条曲线、六个时长令牌、「可召回元素用 standard」）— <https://carbondesignsystem.com/elements/motion/overview/>（R09）
- AOSP `StandardMotionTokens.kt` / `ExpressiveMotionTokens.kt`（M3 弹簧 damping/stiffness）— <https://raw.githubusercontent.com/androidx/androidx/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/>（R09）
- Apple HIG · Motion / Playing audio（经 r.jina.ai 代理抓取）— <https://developer.apple.com/design/human-interface-guidelines/motion>（R09）
- NN/g · Mobile-App Onboarding / Empty States / Onboarding Tutorials vs. Contextual Help / Paradox of the Active User（R02）
- Page Flows 录屏页（Day One / Forest / Calm / Headspace / Balance / Notion 的首启时间轴）— <https://pageflows.com/post/ios/onboarding/>（R02）
- foliate-js `paginator.js` 与 Readest `constants.ts` / `themes.ts` / `globals.css`（页眉页脚带、CJK 默认、形状令牌、封面阴影）— <https://raw.githubusercontent.com/readest/readest/main/apps/readest-app/src/>（R01）
- van den Doel, *Physically-based Models for Liquid Sounds*, ACM TAP 2(4) 2005 — <http://www.cs.ubc.ca/~kvdoel/publications/tap05.pdf>（R06）
- Lukkari & Välimäki, *Modal Synthesis of Wind Chime Sounds*, NORSIG 2004 — <http://legacy.spa.aalto.fi/sig-legacy/norsig2004/publications/61_LUKKA.PDF>（R06）
- EBU R 128（v5, 2023-11）— <https://tech.ebu.ch/docs/r/r128.pdf>（R06、R04）
- 微信读书官方 Skill（Tencent/WeChatReading v1.0.7，Apache-2.0）的 `book.md` / `readdata.md` / `notes.md` — <https://github.com/Tencent/WeChatReading>（R15、R20）
- zed-industries/gpui `window.rs` / `platform.rs` / `app.rs` 与 GPUI Release Notes — <https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui/src/window.rs>（R16）
- pi-mcp-adapter CHANGELOG（`[Unreleased]` Security）与 MCP Skills over MCP 规范 / 客户端矩阵 — <https://raw.githubusercontent.com/nicobailon/pi-mcp-adapter/main/CHANGELOG.md>、<https://modelcontextprotocol.io/extensions/client-matrix.md>（R11）
- `vercel-labs/skills` README（lockfile v2 哈希规范与三组测试向量）— <https://raw.githubusercontent.com/vercel-labs/skills/main/README.md>（R11）
- axe-core `rule-descriptions.md` / `API.md` / `target-size.json` / `label-content-name-mismatch.json` 与 Deque University 4.14 规则表（R12、R19）
- RemixIcon License v1.0（2026-01）与 issue #1069；unDraw / Blush / LottieFiles 许可页；美国版权局 Part 2 报告（R17）
