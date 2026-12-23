# R08 · 电台 / 氛围舞台：2026–2027 最新形态与数值（第四轮增量）

> 专题：全屏电台舞台的分区与尺寸、玻璃可读性、控件显隐与键盘可达、歌词/金句卡、调频盘、音频-视觉联动、场景库与过渡、睡眠定时、收藏与台单、错误与重连、后台与省电。
> 基线：`docs/research/round3/R04-radio-stage-player-ux.md`（舞台与控件）、`docs/research/round3/R07-webgl-ambient-shaders.md`（着色器与性能）。本轮**只写增量**：新事实、更细的数字、未覆盖的角度、可直接落地的规格、2026 下半年新动向；旧结论不重述。
> 证据类型：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**；置信度：高 / 中 / 低。
> **检索限制（如实记录）**：`web_search` 的 Exa 多次 429（本轮约 1/3 的查询失败）；`source_check` 未能使用。替代路径：① 直接 `fetch_content` 已知权威 URL（Apple HIG `.md`、Apple Support、Microsoft Learn、MDN、W3C APG、Chrome Platform Status API、厂商官网、GitHub Release）；② **Apple 官方 iTunes Search API** 取版本号 / 当前版本发布日期 / 更新说明原文；③ 读本仓库代码原文。凡只拿到检索摘要、未取到正文的条目一律标注。**未做独立二次自动校验。**

---

## 摘要（≤5 条，可执行）

1. **P0 · 明亮底景下右侧工具栏图标对比度不达标，且不在可读性求解器覆盖范围内。** `radio.css` 末尾的玻璃块给 `#right-toolbar` 用 `--glass-bg: rgba(16,12,10,0.38)`，其后**没有**任何覆盖规则（词卡 / FM 带 / 顶栏胶囊都有），而 `ui.ts::applyCardGlassFloor()` 只对 `#lyric-card` 求解。按 R04 的 sRGB 合成算法，α=0.38 在纯白底景上对 `#F4EBDD` ≈ **2.1:1**，低于 DESIGN §2.2「必要图形 ≥3:1」。修法：把 `#right-toolbar` 纳入同一个 floor 求解（明亮底景下限 0.62）。
2. **P0 · 滚轮仍然每格立即换台，且按下即跳到指针位置**（`ui.ts` `bindFmDial`）——R04 的两条建议本轮均未落地。滚轮应与键盘 / 拖动统一为「预览 + 停止输入 150ms 后提交一次」；按下应改为相对拖动（不跳台）。
3. **P1 · 2026 年的播放器形态已经给出三条可抄的硬规则**：① **播放器上最多保留 3 个动作**，其余进二级（Volumio Nova）；② **歌词预览默认开 + 一键「Lyrics Off」**（Spotify 2026-02-04 官方）；③ **连接状态是一等公民**（Roon Now Playing 给每块屏一个连接状态传感器；Apple Music 未联网时把歌词按钮**置灰而非隐藏**；Feishin 在波形加载失败时保留回退 seek 控件）。我们的金句卡至今没有「不自动换句」开关，状态只靠一枚胶囊。
4. **P1 · 暂停时的舞台有三种成熟取向，我们选了最贵的一种。** Apple 官方可视化器「必须有歌在播才能开」；Roon Now Playing 的 Smart Idle 在暂停时切到**时钟 / 黑屏 / 另一布局**；我们按 DESIGN §6.3 走「慢呼吸 ×0.45、间隔 ≥50ms」。建议保留默认慢呼吸，但给纯享模式加一个「暂停即只留时钟」的 Smart Idle 变体（零成本、不改 §6.3 默认）。
5. **P1 · 后台省电有官方 API 可用，宿主是否已用待核实。** WebView2 性能文档（2026-11-02 更新）给出 `MemoryUsageTargetLevel = Low`（不活跃时）与 `TrySuspendAsync()` / `Resume()`（挂起渲染进程、暂停脚本，best-effort），并要求「长驻页面定期刷新」「批量消息、优先 web message」。DESIGN §6.1 的「停放或卸载子视图，后台只留音频」可以先落到这两个 API 上，比卸载更省下一次进入的启动成本。

---

## 关键发现

### A. 舞台形态与 chrome 预算

1. **结论：Volumio Nova（2026 年新界面）把「封面优先 + 控件克制」写成了可核对的规则**：封面领衔、标题 / 艺人 / 专辑用大字号；**播放器上最多保留三个动作**（其余「one tap further」）；键盘 `Space` 播放 / 暂停、`←` `→` 快进退 10 秒、`↑` `↓` 音量、`M` 静音；标题下方一枚徽标显示位深 / 采样率 / 格式；**每个命中目标 ≥ 56px**；无障碍设置里集中放「大字号 / 控件解释 / 明亮焦点环 / 朗读换曲」；Now Playing 会按屏幕形状重排（**1920×515 条形屏**、TV Display mode、1280×800、390×844）；首屏只需加载 **209KB**；含睡眠定时与闹钟；浏览器标签图标在播放时变绿。
   **来源**：https://volumio.com/nova/ ｜**证据类型**：[官方文档]（厂商官网）｜**置信度**：功能高 / 数字中（209KB、56px 为厂商自述，未独立复核）。
   **可迁移**：① 电台舞台同样适用「主面 ≤3 个动作」——我们的右栏 9 键 + 顶栏 6 键 + FM 带 3 组，明显超出；② `↑/↓` 音量与 `M` 静音是我们缺的两条快捷键；③ 「标签页图标播放时变绿」对应桌面端的**任务栏 / 窗口标题状态**，比在舞台里加指示器更省 chrome。

2. **结论：Roon Now Playing v1.14.0（自托管 always-on 展示页）把「氛围舞台」做成了可配置的产品**：**15 种布局 + 14 种背景**（背景从专辑封面实时取色：radial / linear / mesh / duotone / blur-subtle / blur-heavy / posterized / gradient-noise / blur-grain 等）；**Smart Idle**——音乐暂停时显示时钟、黑屏或另一布局，并可选「夜间调光」（只改页面亮度，不控制设备电源）；**Kiosk tap controls**——锁定布局与区域点击，但保留 Smart Idle 的唤醒手势；字号随分辨率从床头平板平滑放大到 4K；17 套字体；配套 Home Assistant 集成给每块屏一个 **`binary_sensor` 连接状态**。
   **来源**：https://arthursoares.github.io/roon-now-playing/ ｜**[官方文档]**（项目文档）｜**置信度**：功能高 / 计数中（页面自述）。
   **可迁移**：① 「暂停 → 时钟 / 黑屏」是本轮唯一能把「暂停慢呼吸」变成可选档位的外部先例；② 「连接状态可被自动化系统读取」说明连接状态应是**状态机的一等字段**，不是一句文案。

3. **结论：Apple Music 桌面版在 macOS 26 Tahoe 把 iPadOS 的「Now Playing 沉浸视图」下放到窗口级**（点播放条封面或 `⌘⇧F`），内含 AirPlay 与音量控件、可显示**逐音节**高亮歌词；设计师 Jon Hicks 的评测同时批评「封面太小、大量空间被浪费」，并认为 Liquid Glass 的「闪烁边缘与可读性不足」在 Apple Music 里不那么明显、按钮 affordance 更明确、界面「不再那么清瘦」。
   **来源**：https://hicks.design/journal/apple-music-in-tahoe （2026-04-05）｜**[评测]**｜**置信度**：中（单一来源，未取得 Apple 官方文档）。
   **可迁移**：**「沉浸视图是窗口级模式、不是全屏独占」**——我们的电台是全屏独占 WebView；若未来允许在窗口内以「纯享」形态出现，可复用同一套 chrome 显隐逻辑（本轮不改）。

4. **结论：Apple 官方文档明确「歌词不可用时按钮置灰而非隐藏」**：歌词按钮置灰的三种原因是「非 Apple Music 曲目 / 无歌词 / **未连接互联网**」。
   **来源**：https://support.apple.com/en-us/108960 （Published 2025-09-15）｜**[官方文档]**｜**置信度**：高。
   **可迁移**：电台的「夜话段落 / 金句」在离线降级（`fallback_offline`）时应有同款「置灰 + 原因」形态，而不是静默不更新。

5. **结论：Apple 官方可视化器（Mac）的规则是「有歌在播才能开」且「效果随音乐类型与播放 / 暂停状态变化」**。
   **来源**：https://support.apple.com/guide/music/turn-on-visual-effects-muse3aa39574/mac ｜**[官方文档]（仅检索摘要，正文 fetch 429）**｜**置信度**：中（正文待核实）。
   **可迁移**：与我们的取向相反（我们暂停时反而继续慢呼吸）。不是要照抄，而是**证明「暂停时舞台怎么办」是产品决策而非技术必然**。

6. **结论：Spotify 2026-02-04 官方宣布三项歌词升级**：歌词预览**直接出现在 Now Playing 的封面 / Canvas 下方**并逐行滚动；三点菜单可选 **「Lyrics Off」** 关闭；歌词翻译全球可用；离线下载的歌曲自动保存歌词（Premium）。
   **来源**：https://newsroom.spotify.com/2026-02-04/lyric-translations-offline-previews/ ｜**[官方文档]**｜**置信度**：高。
   **可迁移**：「默认显示 + 一键关闭」正是 WCAG 2.2.2 建议的**单一机制**形态；我们的金句卡缺这个开关（R04 P1-2 至今未做）。

7. **结论：Feishin 1.16.0（2026-09-14）把「全屏播放器重做 + 更多自定义」列为三大亮点之一**，并附带：Now Playing 路由支持侧栏播放器 / 歌词、`F11` 全屏热键、全局歌词延迟偏移修复、**波形加载失败时保留回退 seek 控件**、音量越界导致渲染进程白屏崩溃的修复、power save blocker 初始化修复。
   **来源**：https://github.com/jeffvli/feishin/releases/tag/v1.16.0 ｜**[一手源码]（发布说明）**｜**置信度**：高。
   **可迁移**：① 歌词**延迟偏移**是本地 LRC 类歌词的必备设置；② 「装饰性控件失败时必须有可用的回退控件」；③ 音量边界必须夹紧（我们已有 `clamp(volume, 0.05, 1.0)`）。

8. **结论：Endel 2026 年的方向是「把调节权交还用户 + 拆出微会话」**：官网仍把桌面版定位为「streamlined and discreet interface… minimize distractions」，TV 版是「wellness on fullscreen」，并把 **Autoplay 按时段自动选声景**作为卖点；2026-05-21 与 Richie Hawtin 发布「Deeper Focus: Remastered and Reduced」，明确「让听众按偏好 / 当前活动调节」（deeper study / deeper recovery / deeper sleep）；另出独立 App **Endel Rituals**（先说「你现在感觉如何」，再给一段 2 分钟的声音会话；App Store v3.0，2025-12-03）。
   **来源**：https://endel.io/ ｜https://musically.com/2026/05/22/endel-and-richie-hawtins-deeper-focus-gets-remastered-and-reduced/ ｜https://itunes.apple.com/search?term=Endel&country=us&entity=software&limit=3 ｜**[官方文档] + [评测]**｜**置信度**：中。
   **可迁移**：「时段驱动的 auto」我们已有（`auto` 场景 + 台默认场景）；**不要**引入 2 分钟微会话（与「不新增常驻控件 / 不做打卡语义」冲突）。

9. **结论：Endel 官网的疗效数字（7x 专注、3.6x 减压、95% 保持率）带脚注（方法为 Experience Sampling Method），第三方评测指出 7x 来自其自资研究。**
   **来源**：https://endel.io/ （脚注）｜https://muzer.ai/company/endel （2026-12-10，仅检索摘要）｜**[官方文档] + [社区反馈]**｜**置信度**：中。
   **可迁移**：**任何疗效 / 统计数字都不得进入电台 UI**（与 AGENTS §1.4「禁统计条 / 虚构热度」同向，本条只补外部反例）。

10. **结论：潮汐 Tide 5.16.0（App Store 当前版本 2026-12-17）新增「节律曲线」——基于睡眠、运动、压力等个人数据呈现一天中清醒与困倦的相对趋势，Apple Watch 可同步。**
    **来源**：https://itunes.apple.com/search?term=%E6%BD%AE%E6%B1%90&country=cn&entity=software&limit=3 （`trackId 1077776989`，`version 5.16.0`，`currentVersionReleaseDate 2026-12-17T08:37:07Z`，`releaseNotes` 原文）｜**[官方文档]（商店元数据）**｜**置信度**：高（版本与文案）/ 推论为推断。
    **可迁移**：这是「时段 × 状态」自动选台的一手先例，但依赖传感器与个人数据；本项目本地优先、无传感器，**只能用本地可算的代理量**（当前小时 + 最近阅读时段），且不得展示为曲线或分数。

11. **结论：Loóna 的教训是「重内容型助眠 App 会因停更而失去用户」**：第三方商店数据站显示其 App Store 最后更新为 2025-03-21（v2.56.2），2026 年评论称「被抛弃、一年没更新」；Google Play 评论同样。
    **来源**：https://apptuninglab.com/apps/ios/1465238901-lo%C3%B3na-sleep-reduce-anxiety ｜https://play.google.com/store/apps/details?hl=en_US&id=co.loona ｜**[社区反馈]（仅检索摘要，未取正文）**｜**置信度**：中。
    **可迁移**：我们的电台是程序化合成 + 用户自有内容 + 自研着色器，**不依赖内容供给**，方向正确；**不要**把电台做成需要持续内容更新的形态（不要做「今日夜话」这类需要排期的内容位）。

12. **结论：Portal 官网本轮未见形态变化**——仍是「12K 动态影像 + 头追空间音频 + 智能灯光（Nanoleaf / Hue / HomeKit 仅 iOS）」，Mac / iPhone / iPad，App of the Year 决赛与 Webby 最佳视觉设计。
    **来源**：https://portal.app/ ｜**[官方文档]**｜**置信度**：中（营销文案）。
    **可迁移**：与 R04 结论一致，**不追** 12K 实拍与灯光联动（超出本项目边界）。

### B. 玻璃 / 亚克力 / 可读性

13. **结论：Apple HIG（2025-09-09 更新，页面版权 2026）给出了一组可直接对照的玻璃规则与数字**：Liquid Glass 只用于**控件与导航层**，「**不要用在内容层**」；自定义控件上「sparingly」；`clear` 变体只用于压在视觉丰富背景上的组件，且「**若底层内容明亮，考虑加 35% 不透明度的暗化层**」；`regular` 变体自带模糊与亮度调整以保证文字可读；更厚的材质对比更好；材质上用 vibrant 颜色；系统设置（减少透明度 / 增强对比度 / 材质外观偏好）会改变其表现。
    **来源**：https://developer.apple.com/design/human-interface-guidelines/materials.md ｜**[官方文档]**｜**置信度**：高。
    **可迁移**：① 词卡属于内容层，按 HIG 不该用最重的玻璃——与 R04 引用的 Fluent「长驻表面不用亚克力」同向，本轮补上 Apple 侧的同向证据与 **35%** 这个数字；② 我们的 floor 求解器求的是「所有文字色 ≥4.5:1 的最小 α」（纯白最坏 0.82），与 Apple 的「35% 暗化层」口径不同，**不要混用**；③ 「系统设置会改材质表现」要求我们把「玻璃被换成实色」纳入验收（现有 `--surface-popover` 0.94 / Canvas2D 分支已具备）。

14. **结论（研究者计算，非来源陈述）：`#right-toolbar` 的遮罩 α=0.38 在明亮底景下不足 3:1。** 该元素用 `--glass-bg: rgba(16,12,10,0.38)`，其后的覆盖规则只给了 `#lyric-card`（floor 公式）、`#fm-ribbon`（0.64→0.60 渐变）、`.top-btn` / `#pure-glow-pill` / `#entry-ritual-hint`（0.54）；`ui.ts::applyCardGlassFloor()` 的 `cardTextColors()` 只读 `#lyric-line / #station-meta / #lyric-sub / #station-freq / #status-badge`。按 R04 §A-6 的同一算法，α=0.38 + 纯白底景 + `#F4EBDD` ≈ **2.14:1**；α=0.62 ≈ 4.5:1。
    **来源**：`web/src/radio/radio.css`（末尾玻璃块与后续覆盖）、`web/src/radio/ui.ts`（`applyCardGlassFloor` / `cardTextColors` / `requiredCardMaskAlpha`）；算法沿用 `docs/research/round3/R04-radio-stage-player-ux.md` §A-6 ｜**[一手源码] + [推断]**｜**置信度**：中（未真机取色）。
    **结论**：明亮底景（`backdrop_mode = station | custom`）下右侧工具栏的图标不满足 DESIGN §2.2「必要图形 ≥3:1」。

15. **结论：舞台玻璃里有三处「发光」需要口径裁决**：`--glass-rim`（`inset 0 0 2px 1px rgba(255,255,255,0.20), inset 0 0 8px 3px rgba(255,255,255,0.08)` 内发光）、`#fm-needle::before` 的 `box-shadow: 0 0 8px rgba(217,148,78,0.45)`（指针辉光）、`--glass-shadow` 里 6 条 `rgba(17,17,26,0.05)` 内外阴影。AGENTS §1.3 禁「发光投影」，DESIGN §2.2 禁「发光投影」。
    **来源**：`web/src/radio/radio.css` ｜**[一手源码]**｜**置信度**：高（事实）/ 中（是否属「发光投影」需裁决）。
    **建议**：要么在 §6.2 登记「玻璃边缘高光 / 调频指针辉光」为明示例外并给出上限（如内发光 ≤20% / 辉光半径 ≤8px、不随时间变化），要么下调到 12% / 0。

### C. 键盘、命中与 ARIA

16. **结论：WAI-ARIA APG 的 Slider 契约与我们 §6.4 一致**：`→` / `↑` 增加一步、`←` / `↓` 减少一步、`Home` / `End` 到两端、`PageUp` / `PageDown` 可选大步；`aria-valuetext` 用于「数值不友好」的场景；并警告触屏辅助技术对 slider 的支持尚不完整，需实测。
    **来源**：https://www.w3.org/WAI/ARIA/apg/patterns/slider/ ｜**[官方文档]**｜**置信度**：高。
    **对照**：`ui.ts::bindFmDial` 的 keydown 映射与 §6.4 一致；`aria-valuetext` 已带台名（`renderFmDial`）。

17. **结论：APG Toolbar 要求「垂直工具栏用 `↑` / `↓` 导航」「只有 ≥3 个控件才用 `toolbar` 角色」「避免在工具栏里放需要同一对方向键的控件」。**
    **来源**：https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/ ｜**[官方文档]**｜**置信度**：高。
    **对照**：`#right-toolbar` 9 个按钮、垂直、无滑块，合规；`ui.ts::bindToolbarFocusgroupFallback()` 在 `'focusGroup' in HTMLElement.prototype` 为假时提供 roving tabindex（`↑` / `↓` / `Home` / `End`，循环），**回退路径存在**。

18. **结论：APG Listbox 要求 `↑` / `↓` 在选项间移动焦点、`Home` / `End`（>5 项强烈建议）、>7 项建议 type-ahead，并明确「listbox 不适合呈现可交互元素（按钮 / 链接 / 复选框）」。**
    **来源**：https://www.w3.org/WAI/ARIA/apg/patterns/listbox/ ｜**[官方文档]**｜**置信度**：高。
    **对照**：`index.html` 的 `#station-list` 是 `role="listbox"`，`ui.ts::renderStationList()` 为每个台创建 `<button role="option" aria-selected>`——**每个选项都是独立 Tab 停靠点，没有方向键导航、没有 type-ahead**。电台数 >7 时与 APG 冲突。

19. **结论：`focusgroup` 属性在 Chromium 侧的状态**：Chrome Platform Status 记录「Focusgroup」的 Origin Trial 桌面里程碑为 **146–149**，记录标注 `shipping_year: 2026`、`rollout_plan: "Will ship enabled for all users"`、`webview_first: null`；另有「FocusgroupV2: grid and feed」（2026-07-29 创建，shipping_year 2026）与「把 toolbar 做成一等 HTML 元素」的提案（未发布）；Firefox 立场「Positive」、WebKit「No signal」；存在 `@microsoft/focusgroup-polyfill`，Fluent UI Web Components V3 计划采用。
    **来源**：https://chromestatus.com/api/v0/features?q=focusgroup ｜**[官方文档]**｜**置信度**：中（记录字段语义需谨慎解读；**WebView2 上的实际可用性待核实**）。
    **结论**：`focusgroup="toolbar wrap block"` 在 WebView2 上是否生效不能假定，roving tabindex 回退必须长期保留（已实现）。

### D. 音频-视觉联动、暂停与 0 FPS

20. **结论：我们的遥测链路与暂停口径（现状核实）**：Rust 侧 `FFT_SIZE = 1024`、`FFT_HOP = 512`、`BAND_COUNT = 24`、频带 45 Hz–10 kHz（`crates/desktop/src/radio.rs:25–29`）；遥测固定 35 位，索引 8–31 为 24 频带、32–34 为呼吸 / 调暗 / 播放位（DESIGN §7.3）；暂停时 `AMBIENT_IDLE_TIME_SCALE = 0.45`、重绘间隔 ≥ `AMBIENT_IDLE_MIN_INTERVAL_MS = 50`、音频驱动与视频背景关闭（DESIGN §6.1 / §6.3 v2.5）。
    **来源**：`crates/desktop/src/radio.rs`、`DESIGN.md` §6.1 / §6.3 / §7.3 ｜**[一手源码] + [官方文档]（项目规格）**｜**置信度**：高。

21. **结论：若未来在 Web 侧自建分析器，官方默认值可依**：`AnalyserNode.fftSize` 必须是 2^5–2^15 的幂（32–32768，默认 **2048**）；`smoothingTimeConstant` 范围 0–1（默认 **0.8**，0 表示不做时间平均）。
    **来源**：https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/fftSize ｜https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/smoothingTimeConstant ｜**[官方文档]**｜**置信度**：高。
    **结论**：当前架构（Rust FFT → 35 位遥测 → UBO）不需要 `AnalyserNode`，与 R07 结论一致；本条只登记参数，供未来若做「逐词 / 逐拍」效果时取用。

### E. 睡眠定时、渐弱、收藏与台单

22. **结论（现状核实）：睡眠定时是 5 档循环 + 「再听 15 分钟」+ 末 60 秒线性调暗。** 预设 `SLEEP_PRESETS_MINS = [0, 15, 30, 45, 60]`（`crates/desktop/src/app/radio_view.rs` 顶部常量），循环到 0 即关闭；`extend_radio_sleep_timer(minutes)` 把分钟夹到 **1–120** 并在剩余时间上累加；`radio_sleep_remaining_and_dim()` 在剩余 <60 秒时 `dim = clamp(remaining / 60, 0.08, 1.0)`，**灯光与音量共用同一条线性 dim**；Web 侧最后 60 秒出现「状态行 + 再听 15 分钟」按钮，从不弹窗、不抢焦点。
    **来源**：`crates/desktop/src/app/radio_view.rs`（`extend_radio_sleep_timer` / `radio_sleep_remaining_and_dim` / `set_radio_toast`）、`web/src/radio/ui.ts`（`syncSleepHint` / `bindSleepHintExtend`）、`web/src/radio/radio.css`（`.sleep-hint` / `.sleep-hint-extend`）｜**[一手源码]**｜**置信度**：高。
    **缺口**：音量线性衰减的听感问题（R04 §E-25 已指出：线性幅度斜坡后段听感几乎不变）；且 `dim` 下限 0.08 意味着音量不会真正收到 0，需与「到点停播」的时序对齐（**待核实**）。

23. **结论：2026 年的「收藏」形态在往「钉住 / 可自定义」走**：Volumio Nova 的「Pin anything」把专辑、播放列表、电台或整个来源钉在 Browse 顶部；Feishin 1.16.0 把评分 / 收藏做成可自定义。
    **来源**：https://volumio.com/nova/ ｜https://github.com/jeffvli/feishin/releases/tag/v1.16.0 ｜**[官方文档] + [一手源码]**｜**置信度**：高（事实）/ 中（迁移建议为推断）。
    **对照**：我们的收藏只有台级 `is_favorite` + 线性书签图标（DESIGN §3.4.3 禁心形），台单（自定义播放列表）不存在。**建议只做「钉在台单顶部」，不引入计数、排名或热度。**

### F. 错误、重连与后台省电

24. **结论：WebView2 官方性能文档（updated_at 2026-11-02）给出四条可直接落地的后台规则**：① 不活跃的 WebView 设 `MemoryUsageTargetLevel = Low`（可能丢缓存或把内存换到磁盘），恢复时设回 `Normal`；② 长时间不用时 `TrySuspendAsync()` 挂起渲染进程（**暂停脚本**），需要时 `Resume()`，两者都是 best-effort；③ 长驻页面应**定期刷新**回到干净基线；④ 减少宿主 ↔ web 通信、**批量消息**、优先 web message 而非 host object；不要用 `disable-gpu`；首屏尽量轻（HTML 优先、延迟重组件）。
    **来源**：https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance ｜**[官方文档]**｜**置信度**：高。
    **对照**：DESIGN §6.1 要求「隐藏并停放或卸载子视图，后台只留音频」；`ui.ts::setActive(false)` 只停时钟与空闲计时器（RAF 由 engine 注销）。**宿主是否已使用 `MemoryUsageTargetLevel` / `TrySuspendAsync` = 待核实**（本轮未读宿主 WebView2 封装代码）。

25. **结论：连接 / 失败状态在 2026 年的做法是「可见、可自动化、有回退」**：Roon Now Playing 的 HA 集成暴露 `binary_sensor` 连接状态；Feishin 在波形加载失败时保留回退 seek 控件；Apple Music 未联网时把歌词按钮置灰；Volumio Nova 会「告诉你它自己更新了」。
    **来源**：同第 2 / 7 / 4 / 1 条 ｜**[官方文档] + [一手源码]**｜**置信度**：高。
    **对照**：我们的 `#status-badge` 已有六态（frozen / tuning / connecting / offline / host_speaking / paused），`resolveStatusBadge()` 顺序固定；**但没有「重连中 / 已放弃重连 / 下次重试时间」这三态**。流失败后的退避与自动重试策略在宿主侧，**本轮未读，标待核实**。

---

## 可直接落地的规格

### 1. 电台舞台布局 v3（两档，逻辑 px）

推导自现有 `#stage-shell`（`padding: 16px 20px`；`grid-template-rows: auto 1fr auto`；`grid-template-columns: minmax(0, 1fr) minmax(var(--toolbar-col, 84px), auto)`；`gap: 12px`）、顶栏 36px（`.top-btn` 最小 36px）、FM 带 48px（`padding: 8px 18px` + `#fm-dial` 32px）、`#right-toolbar` 实宽 54px 但列宽取下限 84px。**以下数值为研究者按现有 CSS 推算，不是来源陈述。**

| 区 | 1440×900 | 1024×720 | 规则 |
|---|---|---|---|
| 内容盒 | 1400 × 868（x 20–1420，y 16–884） | 984 × 688（x 20–1004，y 16–704） | 扣掉 `padding: 16px 20px` |
| Z0 舞台画布 | 1440 × 900 满铺 | 1024 × 720 满铺 | `#radio-canvas` `position: fixed; inset: 0` |
| Z1 顶栏 | y 16–52（36px） | y 16–52（36px） | **≤1024 宽时收起 `.btn-text`**（只留图标 + `title` / `aria-label`），保持 36×36 命中；200% 缩放下同样收起 |
| Z2 舞台列 | x 20–1324（宽 1304），y 64–824（高 760） | x 20–908（宽 888），y 64–644（高 580） | 列宽 = 内容盒宽 − 84 − 12 |
| Z3 词卡 | 宽 `min(680px, 100%)` = 680；中心 x = 672、y = 444 | 宽 680（列内可用 888 − 48 = 840）；中心 x = 464、y = 354 | `#lyric-stage` 居中 + `padding: 12px 24px`；`#lyric-card` `max-inline-size: min(680px, 100%)` |
| Z4 右侧工具栏 | 宽 54，右缘 x = 1420，垂直居中于舞台列（y 中心 444） | 宽 54，右缘 x = 1004，y 中心 354 | 列宽固定 84px，**词卡不随工具栏显隐横向跳动**（现有注释已说明） |
| Z5 FM 带 | y 836–884（48px），x 20–1420 | y 656–704（48px），x 20–1004 | 刻度盘命中区 32px 保持；1024 档音量滑块 96px 可保留（实测余量 ≥ 300px） |
| Z6 浮层（fx / 台单） | 宽 372，x 982–1354，y 68–808 | 宽 372，x 566–938，y 68–628 | 现有 `inset-block: 68px / 92px`、`inset-inline-end: 86px`、`max-block-size: calc(100dvh - 160px)` |
| Z7 纯享 | 画布 + 底部居中退出胶囊（32px 高，距底 24px） | 同 | chrome 全部 `inert`（已实现） |
| Z8 睡眠提示 | y 68 起，居中，宽 `min(560px, 100vw − 48px)`；「再听 15 分钟」按钮由 JS 定位在提示下方 8px | 同 | 现状保持 |

**显隐状态机（v3）**

| 状态 | 顶栏 | 词卡 | 工具栏 | FM 带 | 退出胶囊 | 触发 / 时长 |
|---|---|---|---|---|---|---|
| 常规 | 显示 | 显示 | 显示 | 显示 | 隐 | — |
| 顶栏空闲 4s | 胶囊内容降到 0.80（**不**给 `#top-bar` 设 opacity） | 显示 | 显示 | 显示 | 隐 | 200ms；指针 / 键入 / 焦点进入即恢复（现状） |
| 纯享 | 隐 + `inert` | 隐 | 隐 + `inert` | 隐 + `inert` | 显示 | 140ms 进入 / 100ms 退出；`P` 或双击舞台空白切换；`Esc` 退出 |
| 纯享 + 暂停（**新增可选**） | 隐 | 隐 | 隐 | 隐 | 显示 + **只留时钟**（Smart Idle 变体） | 默认关；开启后暂停时舞台取一帧后停 RAF |
| 静帧护眼 | 显示 | 显示（文本瞬时替换） | 显示 | 显示 | 隐 | 舞台取一帧后停 RAF；时钟停（现状） |
| 减动 | 显示 | 显示 | 显示 | 显示 | 隐 | 取消位移 / 缩放 / 模糊过渡，只留 ≤100ms 淡入或立即呈现 |
| 停放 / 隐藏 / 后台 | 隐 | 隐 | 隐 | 隐 | 隐 | `SetActive(false)`；注销 RAF；**新增**：`MemoryUsageTargetLevel = Low` 或 `TrySuspendAsync()` |
| 歌词不可用（离线 / 无段落） | — | 文本不更新 + 状态行说明原因 | — | — | — | 对齐 Apple「置灰 + 原因」做法 |

### 2. 玻璃与可读性参数表 v3

| 项 | v3 值 | 依据 |
|---|---|---|
| 词卡遮罩 | `α = floor + 词卡透光 × 0.16`；floor 程序化 0.38 / Canvas2D 0.58 / 明亮媒体按实测亮度求解（纯白最坏 0.82） | 现状已实现，保留 |
| **右侧工具栏遮罩** | **纳入同一 floor 求解**；明亮底景下限 **≥0.62**；深色舞台保持 0.38 | 发现 14（α=0.38 → 2.14:1 < 3:1） |
| 顶栏胶囊 / 纯享胶囊 / 入场提示 | 0.54（现状） | 明亮底景下仍低于 4.5:1，仅因文字带 `text-shadow` 而勉强可读；**建议同样纳入 floor** |
| FM 带 | 0.64 → 0.60 渐变（现状） | 纯白底景 ≈ 4.5:1，保留 |
| 强调色文字 | 不放在玻璃上；`#station-freq` / `#fm-readout` 的 accent 文字在明亮底景下靠 0.62+ 遮罩 | Apple：材质上用 vibrant 颜色；Fluent：不在亚克力上放强调色文字 |
| 玻璃边缘高光 | 内发光 ≤ 20% / 8%（现状），**不随时间变化**；指针辉光半径 ≤ 8px、α ≤ 0.45（现状） | 发现 15：需在 §6.2 登记为例外或下调 |
| 回退实色 | 节能 / 关闭透明效果 / 低配：按 `--surface-popover`（0.94）实色跑一遍验收 | Apple：系统设置会改材质表现 |
| 强制颜色 | 现状已覆盖（`Canvas` / `CanvasText` / `Highlight` / 真实边框 / 去掉阴影与 backdrop-filter） | 保留 |

### 3. 金句卡 v3

| 项 | 规格 |
|---|---|
| 结构 | 两行：当前句 + **下一句预告**（16px / 400 / muted / `opacity: .55`；减动时取消模糊与缩放） |
| 字号 | `clamp(24px, 2.4vw, 30px)`（现为 `clamp(20px, 2.4vw, 28px)`，窗口 <1000px 时跌破 WCAG 大字门槛 24px） |
| 换句 | 只动 `opacity` + `transform`，140ms `cubic-bezier(.22,1,.36,1)`；减动 / 静帧时瞬时替换（静帧已实现） |
| 读屏 | `#lyric-line` 保持 `aria-live="polite"` + `aria-atomic="true"` + 200ms 去抖（已实现）；**新增「不自动换句」开关**（放在 fx 面板，不进顶栏），开启后 `aria-live="off"` 且文本不换 |
| 不可用态 | 离线 / 无段落时文本不更新，并在 `#lyric-sub` 给一行原因（对齐 Apple 的「置灰 + 原因」） |
| 时间锚点 | 每句带 `segment_index` + `offset_sec`，存入手账时一并写入（走既有 `save_line_to_journal` 载荷，需评估 §7.3 升版） |

### 4. 调频盘与滑块 v3

| 项 | v3 值 |
|---|---|
| 提交时机 | 拖动 / 键盘 / **滚轮**统一为「预览 + 停止输入 150ms 后提交一次 `tune_mhz`」；`pointercancel` 不提交（现状已对） |
| 按下行为 | **相对拖动**（不跳到指针位置）；位移灵敏度 = 频段宽度 / 轨宽 |
| 滚轮步进 | 0.2 MHz / 格（保持），但一次连续滚动只提交一次 |
| 键盘 | 现状已符合 APG 与 §6.4；**新增全局 `↑` / `↓` 音量 ±5%、`M` 静音**（参照 Volumio Nova） |
| 命中区 | `input[type="range"] { block-size: 32px }`（现为 20px，低于 §2.3 桌面下限）；视觉轨 4px + 14px 滑块不变 |
| 台单 listbox | 改为 roving tabindex 或 `aria-activedescendant` + `↑`/`↓`/`Home`/`End`；>7 台时加 type-ahead；或去掉 `role="listbox"` 改成普通按钮组（APG 明确 listbox 不适合放按钮） |

### 5. 后台与省电 v3

| 事件 | 动作 |
|---|---|
| `SetActive(false)`（遮挡 / 最小化 / 离开电台） | 注销 RAF（现状）+ 停时钟（现状）+ **`MemoryUsageTargetLevel = Low`**；连续停放 >5 分钟再 `TrySuspendAsync()` |
| 回到电台 | `Resume()` → `MemoryUsageTargetLevel = Normal` → `set_active(true)` → 首帧再启动 RAF |
| 长驻 | 连续运行 >12 小时且处于后台时，择机刷新一次 WebView2（回到干净基线） |
| 通信 | 遥测批量下发（现状 35 位定长）；宿主 → web 优先 web message；避免高频 host object 调用 |

### 6. 十条「不要做」

1. **不要**让明亮底景下的玻璃件停留在 α=0.38（右侧工具栏现状）——按 sRGB 合成对 `#F4EBDD` 只有 ≈2.1:1。
2. **不要**把 Apple 的「35% 暗化层」当成我们的对比度目标——它是给 clear 玻璃的经验值，我们求的是「所有文字色 ≥4.5:1 的最小 α」，两者口径不同。
3. **不要**在内容层（词卡、浮层正文）使用最重的玻璃配方；长驻表面（FM 带、工具栏）按「会被系统换成实色」验收。
4. **不要**在玻璃上放强调色文字，也不要让内发光 / 指针辉光随时间变化（静止态必须 0 FPS）。
5. **不要**让滚轮、拖动、键盘三者的提交时机不一致（当前滚轮每格立即换台），也不要让按下即跳台。
6. **不要**把「入场仪式」的 1200ms 指针扫动与 320ms 工具栏错峰当成常规转场——§6.3 v2.5 的令牌是进入 140ms / 退出 100ms；要么登记为一次性仪式例外，要么改实现。
7. **不要**在电台里发成功 Toast（`set_radio_toast(..., is_error: false)` 现状），也不要让状态胶囊承担「重连中 / 已放弃 / 下次重试」这类需要动作的信息。
8. **不要**让自动更新的金句 / 时钟没有「暂停、停止或降频」入口（WCAG 2.2.2）；Spotify 的「Lyrics Off」就是那个入口的成熟形态。
9. **不要**在电台 UI 里放任何疗效 / 统计数字（Endel 的 7x / 3.6x / 95% 是反面教材，且第三方指出 7x 来自自资研究）。
10. **不要**把电台做成需要持续内容供给的形态（Loóna 停更即流失），也不要做「钉住」以外的收藏语义（不引入计数、排名、热度）。

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **滚轮 / 按下提交统一** | 滚轮改为「预览 + 150ms 静默提交一次」，按下改为相对拖动 | `web/src/radio/ui.ts`（`bindFmDial`，约 1569–1672） | 小 | 拖动手感需实测；快速滚动的换台次数变少可能被视为「不跟手」 | 否（§6.4 只规定「松开提交」，实现层修正） | 强（R04 + APG + 现状代码） |
| 2 | **右侧工具栏纳入可读性求解** | 把 `#right-toolbar` 的遮罩接到 `requiredCardMaskAlpha()`，明亮底景下限 0.62 | `web/src/radio/radio.css`（玻璃块）、`web/src/radio/ui.ts`（`applyCardGlassFloor` / `cardTextColors`） | 小 | 明亮底景下工具栏变重；需与 `--glass-rim` 一起看观感 | 否（属实现；§2.2 已有 3:1 门槛） | 中（计算为推断，未真机取色） |
| 3 | **键盘补音量与静音 + 滑块命中 32px** | 全局 `↑` / `↓` 音量 ±5%、`M` 静音；`input[type=range]` 命中区 20px → 32px | `web/src/radio/ui.ts`（`bindGlobalShortcuts`，约 1745–1830）、`web/src/radio/radio.css` | 小 | 与 FM 盘的 `↑`/`↓` 冲突需按焦点区分（焦点在 `#fm-dial` 时不拦截） | 否 | 强（Volumio Nova + APG + §2.3） |
| 4 | **「不自动换句」开关 + 不可用态说明** | fx 面板加一个开关，开启后金句不自动更新、`aria-live="off"`；离线 / 无段落时给出原因行 | `web/src/radio/index.html`（fx 面板）、`ui.ts`（`syncLyricLine`）、`radio.css` | 小–中 | 面板项已多（26 场景 + 6 滑块 + 4 组分段 + 槽位）；建议放在「灯光律动」附近而非顶栏 | 需在 §6.2 登记该开关（属新增设置项，不是常驻控件）；§6.3 ⑥ 已记「需另开开关，未做」 | 强（Spotify 官方 + WCAG 2.2.2 + Apple 置灰先例） |
| 5 | **停放时降内存 / 挂起** | `SetActive(false)` 时 `MemoryUsageTargetLevel = Low`，长停放再 `TrySuspendAsync()`；返回时 `Resume()` | 宿主 WebView2 封装（**文件待定位**）+ `crates/desktop/src/app/radio_view.rs` | 中 | Resume 时机与音频 / 遥测不同步会造成首帧空窗；best-effort API 可能无效 | 否（与 §6.1「停放或卸载子视图，后台只留音频」一致） | 中（官方文档强；宿主现状待核实） |

> 备选第 6 项：**入场仪式时长裁决**——1200ms 指针扫动 + 320ms / 45ms 错峰与 §6.3 v2.5 令牌（140 / 100ms）冲突，需主会话裁决「登记为一次性仪式例外」或「改实现」。本轮不建议自行改动。

---

## 与现有实现的差距

| 差距 | 证据（路径 / 位置） | 建议 |
|---|---|---|
| 滚轮每格立即 `tune_mhz` | `web/src/radio/ui.ts` `bindFmDial` 的 `wheel` 监听（约 1660–1672） | Top 5-1 |
| 按下即跳到指针位置 | `ui.ts` `bindFmDial` 的 `pointerdown`（`this.previewMhz = this.mhzFromClientX(...)`，约 1570–1578） | Top 5-1 |
| 右侧工具栏遮罩 α=0.38 且不在 floor 求解内 | `radio.css` 末尾玻璃块 + 后续覆盖规则只覆盖词卡 / FM 带 / 顶栏胶囊；`ui.ts::cardTextColors()` 只读词卡内 5 个元素 | Top 5-2 |
| 顶栏胶囊 / 纯享胶囊 / 入场提示固定 0.54 | `radio.css`（`.top-btn, .top-clock, #pure-glow-pill, #entry-ritual-hint { background: rgba(16,12,10,0.54) }`） | 同样纳入 floor（明亮底景） |
| 金句字号下限 20px | `radio.css` `#lyric-line { font-size: clamp(20px, 2.4vw, 28px) }` | §3：下限提到 24px |
| 无「不自动换句」开关 | `index.html` 无该控件；`ui.ts::syncLyricLine` 只在 `frozen` 时瞬时替换；DESIGN §6.3 ⑥ 已记「未做」 | Top 5-4 |
| 无音量键盘快捷键 / 无静音键 | `ui.ts::bindGlobalShortcuts`（约 1745–1830）只有 `Esc` / `Ctrl+K` / `P` / `[` `]` / `G` / `Space` | Top 5-3 |
| 滑块命中区 20px | `radio.css` `input[type="range"] { block-size: 20px }` | Top 5-3 |
| 台单是 `listbox` + 独立 Tab 的按钮选项 | `index.html` `#station-list role="listbox"`；`ui.ts::renderStationList()` 创建 `<button role="option">` | §4：roving / activedescendant + type-ahead，或去掉 listbox 角色 |
| 顶栏时钟 15 秒轮询 | `ui.ts::syncClockTimer()`（`setInterval(..., 15000)`） | 改为对齐分钟边界（否则时钟最多滞后 15 秒） |
| 入场仪式超出 §6.3 令牌 | `radio.css` `@keyframes radio-toolbar-enter 320ms`、`#fm-needle.fm-needle-sweep { transition: transform 1200ms }`；`ui.ts::maybeRunFirstEntryRitual`（1260ms / 680ms / 5000ms） | 裁决（备选第 6 项） |
| 成功 Toast | `crates/desktop/src/app/radio_view.rs` `set_radio_toast(...)` 固定 `is_error: false`（约 170–190）；`ui.ts::showToast` 非错误 3200ms / 错误 4800ms | 裁决：是否与 AGENTS §1.4「禁止成功 Toast」冲突 |
| 圆角口径 | `radio.css` 大量 `999px`（顶栏胶囊 / 工具栏 / FM 带 / toast / hint）、`18px`（词卡 / 浮层）、`12px`（台单项 / 预设卡）、`10px`（分段键 / 槽位）；DESIGN §2.2 只写「纸面圆角 6–8px」 | 裁决：电台舞台是否豁免，并写进 §6.2 |
| 状态胶囊 | `index.html` `#status-badge` + `radio.css`（999px 胶囊 + accent-soft 底）；`ui.ts::resolveStatusBadge()` 六态 | 补「重连中 / 已放弃 / 下次重试」；与「禁徽章 / 胶囊」清单的口径需裁决 |
| 缺重连 / 退避状态 | 宿主侧流失败处理**本轮未读** | 待核实后补 |
| 停放未用 WebView2 内存 API | `ui.ts::setActive(false)` 只停时钟与空闲计时器；宿主侧**待核实** | Top 5-5 |
| `focusgroup` 可用性未验证 | `index.html` `#right-toolbar[focusgroup="toolbar wrap block"]`；`ui.ts::bindToolbarFocusgroupFallback()` 以 `'focusGroup' in HTMLElement.prototype` 判定 | 保留回退；真机确认走哪条路径 |
| `neon_drizzle` 仍在场景池 | `index.html` 预设卡「雨幕霓虹」；DESIGN §6.2 仍列 | 沿用 R07 记录，本轮未变 |
| 场景总数 | `index.html` 实为 **26 场景 + auto**，与 DESIGN §6.2 v2.5 ① 一致 | 无差距（旧报告的「15 场景」滞后已修） |

---

## 矛盾与缺口

**矛盾 / 需裁决**

1. **圆角**：任务与 AGENTS 把「圆角 6–8px」当硬约束，而 DESIGN §2.2 的原文是「**纸面**圆角 6–8px」；电台舞台实际用 999px / 18px / 12px。**要么在 §6.2 明确「电台舞台不受纸面圆角约束」，要么改实现**——本轮不建议自行改。
2. **成功 Toast**：`RadioBridgeCommand::Toast` 是 §7.3 冻结命令之一（协议允许），但 `set_radio_toast` 固定 `is_error: false`，与 AGENTS §1.4「禁止成功 Toast」冲突。
3. **入场仪式 vs 时间线令牌**：1200ms / 320ms vs §6.3 v2.5 的 140ms / 100ms。
4. **状态胶囊 vs 「禁徽章 / 胶囊」**：`#status-badge` 是功能性状态而非统计徽章，但字面上落在清单里。
5. **暂停时的舞台**：Apple（必须有歌在播）与 Roon（暂停换时钟 / 黑屏）与我们的「暂停慢呼吸」三种取向并存；本轮建议保留现状默认 + 增加可选 Smart Idle 变体，不改 §6.3。

**缺口 / 待核实**

- 宿主是否已使用 `MemoryUsageTargetLevel` / `TrySuspendAsync()`；停放与卸载的实际路径。
- 流失败后的退避、自动重试与「放弃」判定（`crates/desktop/src/radio.rs` 3158 行、`radio_view.rs` 4805 行，本轮仅抽样阅读）。
- `focusgroup` 在 WebView2 实际 Runtime 上的可用性（Chrome Platform Status 只给 Chromium 里程碑，`webview_first` 为空）。
- Apple 可视化器页正文（fetch 429，仅有检索摘要）。
- Volumio Nova 的 209KB / 56px、Endel 的 7x / 3.6x / 95%、Portal 的 12K 均为厂商自述，未独立核实。
- Loóna 的「最后更新 2025-03-21」来自第三方商店数据站（未取 App Store 原页）。
- macOS 26.4 beta「非全屏动态歌词与翻译」仅有 V2EX 社区贴（未取 Apple 官方页）。
- 词卡遮罩 α 与工具栏 α 的对比度数值为按 sRGB 合成的手算，**未在真机取色复核**。
- 1024 档顶栏在 200% 缩放下的实际换行情况（`.top-group` 有 `flex-wrap: wrap`，未实测）。
- `source_check` 本轮不可用，未做独立二次自动校验。

---

## 来源清单

**保留 · 官方文档 / 标准**
- Apple HIG · Materials（Liquid Glass 规则与 35% 暗化层）— https://developer.apple.com/design/human-interface-guidelines/materials.md
- Apple Support · See lyrics in Apple Music on your Mac or PC（置灰的三种原因）— https://support.apple.com/en-us/108960
- Apple Support · Turn on visual effects in Music on Mac（仅检索摘要，正文 429）— https://support.apple.com/guide/music/turn-on-visual-effects-muse3aa39574/mac
- Spotify Newsroom · Get More From Lyrics on Spotify（2026-02-04）— https://newsroom.spotify.com/2026-02-04/lyric-translations-offline-previews/
- Volumio · Nova 新界面 — https://volumio.com/nova/
- Roon Now Playing 项目页 — https://arthursoares.github.io/roon-now-playing/
- Microsoft Learn · Performance best practices for WebView2 apps（2026-11-02）— https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance
- Chrome Platform Status API · focusgroup — https://chromestatus.com/api/v0/features?q=focusgroup
- MDN · AnalyserNode.fftSize / smoothingTimeConstant — https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/fftSize ｜ https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/smoothingTimeConstant
- W3C WAI-ARIA APG · Slider / Toolbar / Listbox — https://www.w3.org/WAI/ARIA/apg/patterns/slider/ ｜ https://www.w3.org/WAI/ARIA/apg/patterns/toolbar/ ｜ https://www.w3.org/WAI/ARIA/apg/patterns/listbox/
- Apple iTunes Search API（潮汐 5.16.0 / Endel 4.9.8 / Endel Rituals 3.0 / Calm 7.8）— `https://itunes.apple.com/search?term=…&entity=software`
- Endel 官网 — https://endel.io/ ｜Portal 官网 — https://portal.app/
- 本仓库：`DESIGN.md`（§1.2 / §2.2 / §2.3 / §6.1–§6.4 / §7.3）、`web/src/radio/index.html`、`web/src/radio/radio.css`、`web/src/radio/ui.ts`、`crates/desktop/src/radio.rs`、`crates/desktop/src/app/radio_view.rs`

**保留 · 一手源码 / 发布说明**
- Feishin 1.16.0 Release — https://github.com/jeffvli/feishin/releases/tag/v1.16.0

**保留 · 评测 / 社区**
- Hicks.design · Apple Music in Tahoe（2026-04-05）— https://hicks.design/journal/apple-music-in-tahoe
- Music Ally · Endel × Richie Hawtin「Deeper Focus: Remastered and Reduced」（2026-05-22）— https://musically.com/2026/05/22/endel-and-richie-hawtins-deeper-focus-gets-remastered-and-reduced/
- Loóna 商店数据与评论（仅检索摘要）— https://apptuninglab.com/apps/ios/1465238901-lo%C3%B3na-sleep-reduce-anxiety ｜ https://play.google.com/store/apps/details?hl=en_US&id=co.loona
- Muzer · Endel 评测（仅检索摘要）— https://muzer.ai/company/endel

**弃用 / 未采用**
- Supersonic 0.22.0 / 0.22.1 发布说明 — 迁移 Fyne 2.8 与 Wayland 修复，与舞台形态无关。
- V2EX「Mac Tahoe 26.4 beta1 音乐 app 支持动态歌词和翻译」— 社区单贴，未取官方页，不作为结论依据。
- Portal / Noisli 的 iTunes 搜索结果 — 命中的是同名游戏与无关 App，弃用。
- Poolsuite / Lofi.cafe / NTS 的设计拆解页 — 形态描述偏营销，无可用数值。
- Apple Support 其它语言副本（CA / IE）— 与 en-us 内容重复。
