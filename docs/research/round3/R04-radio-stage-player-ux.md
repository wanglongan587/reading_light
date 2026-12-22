# R04 · 电台 / 氛围播放页的舞台与控件：2025–2026 最新形态（第三轮增量）

> 检索时间：2026-12（本轮）。基线：`docs/research/round2/R03-radio-ambient-ux.md`、`docs/MINERADIO_VISUAL_ANALYSIS.md`。
> 本轮只写**增量**：新事实、更细的数字、上一轮未覆盖的角度、可直接落地的规格。旧结论（调频盘 ARIA 基线、rodio/cpal 能力边界、着色器许可、Shadertoy 条款）**不重复**。
> 证据类型：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**。置信度：高 / 中 / 低。
> **检索限制（如实记录）**：本轮 `web_search` 的 Exa 配额多次返回 429，仅成功 1 次（Apple Music 相关）；`source_check` 未能使用。因此本轮改用三条替代路径：① 直接 `fetch_content` 已知的权威 URL（W3C / MDN / Microsoft Learn / Fluent 2 / EBU / Spotify / 厂商官网）；② **Apple 官方 iTunes Search API**（`itunes.apple.com/search?...&entity=software`）取各 App 的**版本号、当前版本发布日期与官方更新说明原文**（这是一手商店数据，可核）；③ 读本仓库代码原文。凡未取得一手页面的结论一律标「待核实」。

---

## 摘要（可执行）

1. **P0 玻璃可读性有两个静默失效点，必须先修**：(a) `web/src/radio/radio.css` 里 `html[data-active="false"] #stage-shell { opacity: 0.92 }` 会让 `#stage-shell` 变成 **backdrop root**，其后代所有 `backdrop-filter` 只模糊「shell 与子元素之间」的内容——而舞台画布是 shell 的**兄弟节点**，于是玻璃在非激活态**整块失效**（MDN 明确列出 opacity<1 为 backdrop root）。(b) 色散模式下 `glass.ts` 把滤镜写成 `url(#id) saturate(1)`，**没有 blur**，面板内部是清晰背景，只能靠 0.38 的遮罩硬扛对比度。
2. **P0 词卡「透光」滑块目前是死控件**：`#lyric-card` 的 `background: rgba(22,17,14, calc(0.10 + var(--card-glass-alpha) * 0.28))` 被文件后段同特异性的 `background: var(--glass-bg)` 覆盖，`ui.ts` 写入的 `--card-glass-alpha` 在 WebGL2 下不再影响词卡底色（本轮逐行读过 radio.css 1–1693 行，未发现更晚的同名规则；仍需运行时确认）。
3. **P0 数字**：在纯白底景上，`#F4EBDD` 文字配 α=0.38 遮罩 ≈ **2.1:1**、α=0.54 ≈ **3.5:1**、α=0.62–0.64 ≈ **4.5:1**（研究者按 sRGB 合成计算，非来源陈述）。词卡正文只有在 **≥24px** 时才适用 WCAG 大字 3:1；现有 `clamp(20px, 2.4vw, 28px)` 在窗口宽度 <1000px 时跌破 24px，门槛回到 4.5:1。
4. **P1 动效合规有两条硬线**：WCAG 2.2.2 要求「自动开始、持续 >5 秒、与其它内容并行」的移动/自动更新内容必须有暂停、停止或隐藏机制——现有「静帧护眼」只停舞台，**不停歌词文本与时钟**；WCAG 2.3.1 的「面积 <25%」是**任一 10° 视场（1024×768 下约 341×256px）内**的 25%，全屏瞬态提亮 20% 若快于每秒 3 次即越线。
5. **P1 2026 年的播放器形态已经收敛到三件事**：可换皮/可换背景的「器物感」播放器（QQ 音乐磁带随身听 + 物理音效、酷狗概念版「拟态玻璃 / 液体彩胶」、Plexamp「Glow」背景）、**逐词点亮的歌词**（Plexamp 4.75.0）、以及**把淡入淡出长度做成设置项**（Plexamp「Sweet Fades · Longest Fade」）。这三件都能低成本落到微光电台。

---

## 关键发现

### A. 玻璃 / 亚克力：机制与可读性

1. **结论：`opacity < 1`（以及 `filter`、`mask`、`clip-path`、`mix-blend-mode`、`will-change`、自身有 `backdrop-filter`）的元素会成为 backdrop root；backdrop root 之外的像素（包括它的兄弟节点）不会被其后代的 `backdrop-filter` 模糊。**
   **来源**：https://developer.mozilla.org/en-US/docs/Web/CSS/backdrop-filter （页面标注最后修改 2026-11-10）
   **证据类型**：[官方文档]（MDN，引用 Filter Effects Level 2）。**置信度**：高。
   **本仓库的命中点**：`radio.css` 的 `html[data-active="false"] #stage-shell { opacity: 0.92 }`，以及 `#stage-shell` 自身的 `transition: opacity 160ms`（过渡期间 opacity<1）。画布 `#radio-canvas` 是 `body` 下的兄弟节点，不在 shell 内。**推断**：非激活态与每次透明度过渡期间，全部玻璃面板会失去折射与模糊，只剩底色。**待核实**：`data-active` 的写入点（`ui.ts` 未见，入口文件本轮未定位）与真机表现。

2. **结论：Fluent 对亚克力的用法是「瞬态表面用背景亚克力；长驻/大面积表面不要用；多块亚克力不要边对边拼接；不要在亚克力上放强调色文字；亚克力是 GPU 密集的，电池节能模式、关闭透明效果、低端硬件下会被系统替换成实色」。**
   **来源**：https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic （updated_at 2026-12-03）
   **证据类型**：[官方文档]。**置信度**：高。
   **可迁移**：微光电台的 **FM 调频带是整场常驻的表面**（radio.css 注释自述「the one chrome slab that stays on top of the artwork for the whole session」），按 Fluent 的分类它更接近「应使用不透明背景的垂直面板 / 长驻表面」，不应作为最重的玻璃件；`#lyric-card` 与 `.top-btn` 才是瞬态/次级表面。**并且**：回退实色必须纳入验收（节能模式 / 关闭透明效果时玻璃会消失）。

3. **结论：Mica 是「不透明、只采样一次壁纸」的长驻底材，Fluent 明确「不要在一个应用里把背景材质用两次以上」「不要把背景材质直接涂在 UI 元素上——它只会在该元素到窗口之间的所有层都透明时才出现」。**
   **来源**：https://learn.microsoft.com/en-us/windows/apps/design/style/mica （updated_at 2026-07-17）
   **证据类型**：[官方文档]。**置信度**：高。
   **可迁移**：电台舞台本身就是「会动的背景」，因此**不需要** Mica；结论是「舞台 + 一层玻璃 chrome」已经是最多两层，不要再叠第三层材质。

4. **结论：Windows 官方文本对比度要求是 4.5:1（例外：logo 与非活动 UI 的附带文本），并明确「不要把高对比度模式当作低可读性的主要补救」。**
   **来源**：https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements （updated_at 2026-08-26）
   **证据类型**：[官方文档]。**置信度**：高。

5. **结论：WCAG 2.2 的对比度门槛：正文 4.5:1；「大字」（≥18pt 即约 24px 常规，或 ≥14pt 即约 18.5px 粗体）3:1；增强级 7:1；且「抗锯齿会让细体在屏幕上比 CSS 声明的颜色淡得多」，细体应选更粗的字形或留余量。**
   **来源**：https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
   **证据类型**：[官方文档]。**置信度**：高。
   **对照**：DESIGN §2.2 已写「正文 ≥7.0:1（AAA）、辅助字 ≥4.5:1、焦点/边界 ≥3:1」，本条只补充**大字判定阈值**与**抗锯齿折扣**这两条实现时会踩的细则。

6. **结论（研究者计算，非来源陈述）：`#F4EBDD` 文字在 sRGB 空间与纯白底景做 alpha 合成时，遮罩 α=0.38 → 合成底 ≈ `rgb(164,163,162)`、CR ≈ **2.14:1**；α=0.54 → ≈ `rgb(126,124,123)`、CR ≈ **3.52:1**；α=0.64（FM 带顶部）→ ≈ `rgb(110,106,103)`、CR ≈ **4.54:1**；α=0.60（FM 带底部）≈ **4.5:1**。**
   **来源**：本轮按 WCAG 相对亮度公式（`c ≤ 0.04045 ? c/12.92 : ((c+0.055)/1.055)^2.4`，`L = 0.2126R+0.7152G+0.0722B`）手算；公式来源同第 5 条。
   **证据类型**：[推断]（计算过程可复算）。**置信度**：中（未在真机取色复核；`text-shadow` 不计入 WCAG）。
   **对照实现**：`--glass-bg: rgba(16,12,10,0.38)`（词卡 / 右侧工具栏 / FM 带以外的所有玻璃件）、`.top-btn` 最终 `rgba(16,12,10,0.54)`、`#fm-ribbon` 渐变 `rgba(28,22,17,0.64)→rgba(14,11,9,0.60)`（`web/src/radio/radio.css`）。
   **结论**：FM 带在纯白底景下刚好过 4.5:1；词卡与顶栏胶囊**不过**。深色舞台（`#16110E`）下三者都远超门槛——**风险只在「电台原画 / 自选底景」是明亮图片时成立**。

### B. 动效、闪烁与自动更新文本

7. **结论：WCAG 2.2.2（Pause, Stop, Hide）——自动开始、持续 >5 秒、与其他内容并行的移动/闪烁/滚动内容必须有暂停、停止或隐藏机制；自动更新信息必须有暂停/停止/隐藏或**频率控制**；且「若页面上有多个移动或自动更新元素，应考虑提供**一个**统一机制」。**
   **来源**：https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
   **证据类型**：[官方文档]。**置信度**：高。
   **对照实现**：`#btn-freeze`（静帧护眼）停的是舞台；`#lyric-line` 是 `aria-live="polite"` 的自动更新文本（`ui.ts` 有 `LYRIC_DEBOUNCE_MS = 200` 合并），`#top-clock` 每分钟更新。**推断**：歌词文本目前没有「停止/降频」入口，构成 2.2.2 缺口。

8. **结论：WCAG 2.3.1 的闪烁阈值——任一秒内不超过 3 次「一般闪烁」或「红闪」；一般闪烁 = 相对亮度一对相反变化且变化量 ≥ 最大相对亮度(1.0) 的 10%、较暗一帧亮度 <0.80；面积规则是「并发闪烁的合计面积在任一 10° 视场内不超过 25%」，而 10° 视场在 1024×768 下约等于 **341×256 px** 的矩形。**
   **来源**：同上（2.2.2 页面的 Glossary 中「general flash and red flash thresholds」定义）。
   **证据类型**：[官方文档]。**置信度**：高。
   **对照 DESIGN §6.2**：「全场亮度调制 ≤0.7Hz、振幅 ≤12%，瞬态提亮 ≤20% 且面积 <25%」。**推断**：0.7Hz/12% 满足「≤3 次/秒 + ≥10% 变化」的双重门槛；但「瞬态提亮 ≤20% 且面积 <25%」的面积口径没有说明是全屏还是 341×256 窗口——若节拍驱动的 20% 提亮在快节奏下超过 3 次/秒且铺满全屏，则无论「面积 <25%」怎么写都越线。**这是本轮发现的规格口径缺口。**

9. **结论：WCAG 2.3.3（AAA）——由交互触发的运动动画必须可关闭；其「motion animation」定义在勘误中已改为**不排除模糊（blur）**，即模糊过渡也算运动动画。**
   **来源**：https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
   **证据类型**：[官方文档]。**置信度**：高。
   **可迁移**：电台的「玻璃模糊淡入」「纯享模式 scale(0.985)」都属于交互触发的运动；现有 `html[data-reduced-motion="true"]` 已把一批过渡置为 `none`（radio.css 末尾），但**纯享模式用的是 `opacity` + `transform: scale(0.985)`，减动时未单独取消缩放**（`radio.css` 的 `html[data-pure-glow="true"]` 规则没有 reduced-motion 分支）。

### C. 控件：滑块 / 旋钮 / 调频

10. **结论：Material Web 的 slider 把**原生 `<input type="range">` 作为唯一交互与 AT 目标**，可见手柄 `pointer-events: none`，悬停/按下态由 JS 手动镜像；按下时手柄**直接跳到指针位置**；`pointerup` 后用一次 `requestAnimationFrame` 再触发 `change`（注释说明 Firefox/Safari 在 clamp 后 input 可能晚于 pointerup）。**
    **来源**：https://raw.githubusercontent.com/material-components/material-web/main/slider/internal/slider.ts （`handleDown` / `handleUp` / `handleMove` / `inBounds` 注释原文）
    **证据类型**：[一手源码]。**置信度**：高。
    **可迁移**：调频盘现在是自绘 `div[role=slider]` + `pointer-events: none` 的指针层；改为「原生 input 承担语义与命中、自绘刻度只做呈现」可以一次性拿到键盘、触屏、AT、强制颜色的全部默认行为。**但要保留「按下不跳、按住相对拖动」**——Material 的跳到指针对调频是错的（会误跳台）。

11. **结论：现有调频盘的滚轮与键盘提交时机不一致——键盘是「keydown 只预览、keyup 才 `tune_mhz`」，滚轮是**每格（±0.2 MHz）立即 `tune_mhz`**。**
    **来源**：`web/src/radio/ui.ts`（`wheel` 监听内 `this.callbacks.onEmit({ kind: 'tune_mhz', mhz: this.previewMhz })`；`keyup` 监听内同样 emit）。
    **证据类型**：[一手源码]。**置信度**：高。
    **推断**：一次连续滚动会连发多次换台，与 DESIGN §6.4「禁止按下即换台」的意图相悖；建议滚轮也走「预览 + 150ms 静默后提交」。

12. **结论：现有滑块命中区低于 DESIGN §2.3 的桌面下限——`input[type="range"] { block-size: 20px }`，音量滑块 `#volume-slider { inline-size: 96px }`；调频盘 `#fm-dial { block-size: 32px }` 达标。**
    **来源**：`web/src/radio/radio.css`（`input[type="range"]`、`#volume-slider`、`#fm-dial` 规则原文）。
    **证据类型**：[一手源码]。**置信度**：高。

### D. 2025–2026 的播放器形态（一手商店数据）

13. **结论：QQ 音乐 21.0.7（App Store 当前版本发布日期 2026-12-16）把播放器做成「创意磁带随身听，机身魔法变色，质感还原物理音效」；同版还有「宝宝哄睡模式」（跳过儿歌片头口播广告 + 舒缓白噪音）。**
    **来源**：https://itunes.apple.com/search?term=%E7%BD%91%E6%98%93%E4%BA%91%E9%9F%B3%E4%B9%90&country=cn&entity=software&limit=3 （QQ音乐 `trackId 414603431` 的 `releaseNotes` / `currentVersionReleaseDate` / `version` 字段）
    **证据类型**：[官方文档]（Apple 官方接口返回的开发者更新说明原文）。**置信度**：高。
    **可迁移**：「质感还原物理音效」= 播放器皮肤自带**触觉化的声音反馈**（按键、旋钮、磁带转动），这正是「电台感」最便宜也最有效的抓手；微光电台的调频盘已有刻度与指针，缺的是**与刻度同步的短促 click 声与换台噪声**（旧报告已给出 click 的时长与电平建议，本轮补上「与皮肤绑定」的形态证据）。

14. **结论：酷狗概念版（当前版本 2026-12-14）把「拟态玻璃新风格，清新透亮，质感轻盈高级」写进主要功能；往期更新含「液体彩胶播放器上线，光影流转中触摸律动」「星光花路播放器：选一朵你喜欢的听歌花伴」「歌词手账本」。**
    **来源**：https://itunes.apple.com/search?term=%E9%85%B7%E7%8B%97%E6%A6%82%E5%BF%B5%E7%89%88&country=cn&entity=software&limit=2 （`trackId 1480205582`）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：玻璃/亚克力在 2026 年的中文音乐 App 里仍是**主推视觉**，但表述是「清新透亮 + 质感轻盈」——与我们「深色胡桃 + 琥珀灯」的取向不同；「歌词手账本」与微光「存入手账」是同一功能族，可作为命名与形态参照。

15. **结论：网易云音乐 9.6.48（2026-12-21）新增「灵感调音台」——一句话描述想要的听感，直接生成专属音效，支持试听、迭代、自定义命名并分享。**
    **来源**：https://itunes.apple.com/search?term=%E7%BD%91%E6%98%93%E4%BA%91%E9%9F%B3%E4%B9%90&country=cn&entity=software&limit=3 （`trackId 590338362`）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：电台的六轨声景目前是「配方 + 单轨」；自然语言调音是 2026 年的主流方向，但**本项目应保持本地优先**：可先做「一句话 → 映射到现有六轨参数」的**本地**规则版（不联网、不调用模型），作为 P2 观察项。

16. **结论：小宇宙 3.7.3（2026-12-17）本版更新为「运动电台功能优化迭代 / 视频播客入口与展示优化 / Apple Watch 支持扬声器播放」；近期更新含「语音动态默认持久可见，可选 48 小时后消失」「语音动态可长按倍速播放」「视频播客可在播放页直接展示特定时点的评论」。**
    **来源**：https://itunes.apple.com/search?term=%E5%B0%8F%E5%AE%87%E5%AE%99&country=cn&entity=software&limit=3 （`trackId 1488894313`）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：「播放页直接展示特定时点的评论」= **时间戳锚点**。微光电台的「夜话段落 / 金句」可以给每句一个时间锚点，存入手账时带上「第几段 · 几分几秒」，回到电台可定位。这是本轮唯一发现的、能把「金句卡」变成「可回访物」的低成本改动。

17. **结论：Plexamp 4.75.0（2026-12-16，官方称「多年来最大的一次更新」）新增：滑动专辑封面切歌；「Glow」——由专辑封面生成的新背景；Signal Path；**逐词点亮的歌词**；点按播放器里的艺人/曲目/专辑可直接打开；以及「Loudness Leveling 在播放器菜单里有了开关，Sweet Fades 增加 Longest Fade 设置」。**
    **来源**：https://itunes.apple.com/search?term=Plexamp&country=us&entity=software&limit=2 （`trackId 1500797510`，`version 4.75.0`，`currentVersionReleaseDate 2026-12-16T19:37:14Z`）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：① 背景由封面生成（我们已有 `cover_mosaic` 封面粒子，方向一致）；② **把淡入淡出长度做成设置**——微光电台的换台淡入淡出目前是写死常量，应给一个「淡入淡出：短 / 中 / 长」；③ 逐词歌词只适合有 LRC 时间轴的本地音频，直播流与夜话段落**不做**。

18. **结论：NTS RADIO 5.21（2026-12-15）新增 NTS 1 / NTS 2 的锁屏小组件、可从锁屏或控制中心打开、以及用 Shortcuts 播放节目与单集。**
    **来源**：https://itunes.apple.com/search?term=NTS%20Radio&country=gb&entity=software&limit=2 （`trackId 1204567739`）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：桌面端对应物不是锁屏而是**全局快捷键 / 托盘**——本项目尚未做系统媒体键（旧报告已记 SMTC 待核实），本轮不重复。

19. **结论：Radiooooo 3.2.0（2026-12-19）更新说明含「CarPlay：浏览 Islands、Moods 与你的播放列表」「后台播放可在曲目之间连续不断」；Radio Garden 5.1.0（2026-12-08）重写了电台播放器：「电台启动更快、支持更多流格式、播放更可靠」。**
    **来源**：https://itunes.apple.com/search?term=Radiooooo&country=us&entity=software&limit=2 ；https://itunes.apple.com/search?term=NTS%20Radio&country=gb&entity=software&limit=2 （第二条返回的第二个结果即 Radio Garden）
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：「Islands / Moods」是**情绪维度的浏览入口**，与旧报告建议的「时段 × 情绪」调频语义一致，此处只补一条新证据：**电台类 App 在 2026 年仍把「启动更快、更多流格式、更可靠」当作版本卖点**，说明播放器的失败态（转圈、格式不支持）比视觉更影响留存。

20. **结论：Apple Music 在 macOS 上的全屏播放器自 macOS 11 起可用，入口是「窗口 → Full Screen Player」或 `⌘⇧F`；界面包含专辑封面、由专辑颜色生成的**可视化背景**、播放控制；时间轴歌词**逐行**移动，Apple Music Sing 歌词**逐拍**移动；没有歌词时只显示封面与控制。**
    **来源**：https://9to5mac.com/2023/10/11/apple-music-mac-fullscreen-lyrics/
    **证据类型**：[评测]（9to5Mac 实机操作说明）。**置信度**：中（单一来源，未取得 Apple 官方文档）。
    **可迁移**：**全屏播放器是一个「模式」而不是一个「页面」**——有独立快捷键、有独立退出路径、且**歌词是可选层**（无歌词时退化为封面 + 控制）。微光电台的「纯享微光」已经是这个模式，但纯享下**没有任何信息层**；可以给纯享一个可选的「只留一句」形态。

21. **结论：Apple Music 歌词页的转场与排版：点歌词按钮后封面缩小并滑到左上角，歌词淡入上滑；滚动时**居中行放大并提亮到纯白**，非焦点行缩小、变暗、**加模糊**；背景是由专辑封面生成的动态模糊。**
    **来源**：https://60fps.design/shots/apple-music-lyrics-interaction （页面标注 published 2026-12-19）
    **证据类型**：[评测]（动效拆解站，录屏描述）。**置信度**：中。
    **可迁移**：**「非焦点行加模糊」是 2024–2026 歌词页的通用手法**——微光电台只有单行金句，可以把「下一句预告」以缩小 + 变暗 + 模糊的形态放在当前句下方一行，形成「正在说 / 即将说」的两行结构。**注意**：模糊过渡按 WCAG 2.3.3 属于运动动画，减动时必须取消。

22. **结论：Endel 的桌面版自我定位是「streamlined and discreet interface… minimize distractions」；电视版把「wellness on fullscreen」作为卖点；每个声景配自己的生成式视觉。Portal（Mac / iOS）用「12K 动态影像 + 头追空间音频 + 智能灯光（Nanoleaf / Hue / HomeKit）」，并把「窗」作为核心隐喻。**
    **来源**：https://endel.io/ ；https://portal.app/
    **证据类型**：[官方文档]（厂商官网）。**置信度**：中（营销文案，数字未独立核实）。
    **可迁移**：桌面端氛围 App 的共识是**「界面要收敛，舞台要占满」**；Portal 的「窗」隐喻与我们的「窗景」完全同构——但 Portal 把视觉当作**内容**，我们把视觉当作**背景**，因此**不要**去追 12K 实拍，也不要做灯光联动（超出本项目边界）。

### E. 声音设计与响度

23. **结论：EBU R 128（2023-11 第 5 版）规定节目响度目标 **−23.0 LUFS**，直播类允许 ±1.0 LU 容差，实施层面允许 ±0.2 LU 测量误差；制作阶段真峰值不得超过 **−1 dBTP**（测量容差 ±0.3 dB）；流媒体指引在 R 128 s2、**电台**指引在 R 128 s3 与 Tech 3401。**
    **来源**：https://tech.ebu.ch/docs/r/r128.pdf
    **证据类型**：[官方文档]。**置信度**：高。
    **说明**：旧报告把「EBU R128 目标值」标为待核实（tech.ebu.ch 403），本轮已取到原文并核实。**R 128 s2 / s3 的具体数值本轮未读，标待核实。**

24. **结论：Spotify 的响度归一目标是 **−14 dB LUFS**（ITU 1770），可选档位为 Loud −11 / Normal −14 / Quiet −19；建议母带真峰值 ≤ −1 dBTP；并明确「**网页播放器与第三方设备不做响度归一**」。**
    **来源**：https://support.spotify.com/us/artists/article/loudness-normalization/
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：微光电台正是「第三方播放器」——**不会**被任何平台归一，所以换台时的音量落差必须自己处理。**推断**：夜间场景取 −16 LUFS 左右的中间目标（介于广播 −23 与流媒体 −14 之间）比直接照搬 −14 更合适；这是推断，不是来源陈述。

25. **结论：`setTargetAtTime(target, startTime, timeConstant)` 是指数逼近，每经过 1 个 timeConstant 逼近 63.2%，3 个 timeConstant 达 95%，5 个达 99.3%；文档建议「若 95% 足够，把 timeConstant 设为期望时长的三分之一」；`exponentialRampToValueAtTime` 在当前值或目标值为 0 时不可用。**
    **来源**：https://developer.mozilla.org/en-US/docs/Web/API/AudioParam/setTargetAtTime
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：给「淡入 400ms」一个精确参数：`timeConstant = 0.4 / 3 ≈ 0.133s`；「末 60 秒渐弱到 0」若要听感线性，**不能**用线性幅度斜坡（后段听感几乎不变），应分段或用 `setTargetAtTime` τ≈20s + 末 5 秒线性收尾。**推断**。

26. **结论：WebGL 上下文可能丢失，`webglcontextlost` 事件不冒泡；可用 `WEBGL_lose_context` 扩展模拟。**
    **来源**：https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/webglcontextlost_event
    **证据类型**：[官方文档]。**置信度**：高。
    **对照实现**：`web/src/radio/engine.ts` 的 `RadioDebugSnapshot` 已有 `contextLostCount` 字段，说明丢失被计数；**是否恢复到 Canvas2D 降级本轮未读实现，标待核实**。电台 WebView 会被停放/隐藏（DESIGN §6.1），这是丢失的高发场景。

---

## 可直接落地的规格

### 1. 舞台布局 v2（两档）

统一网格（`#stage-shell`），逻辑 px：

```css
#stage-shell {
  display: grid;
  grid-template-columns: [stage] minmax(0, 1fr) [dock] 52px;
  grid-template-rows: [top] 36px [stage] minmax(0, 1fr) [ribbon] 48px;
  gap: 12px;
  padding: 16px 20px;
  /* 关键：不要给 #stage-shell 设 opacity < 1（backdrop root 会关掉后代的 backdrop-filter） */
}
```

| 区 | 1440×900 | 1024×720 | 说明 |
|---|---|---|---|
| 内容盒 | 1400 × 868 | 984 × 688 | 扣掉 `padding: 16px 20px` |
| Z0 舞台画布 | 1440 × 900 满铺 | 1024 × 720 满铺 | `#radio-canvas`，`position: fixed; inset: 0` |
| Z1 顶栏 | y 16–52，x 20–1420 | y 16–52，x 20–1004 | 36px；1024 档**隐藏 `.btn-text`，只留图标 + `title`/`aria-label`** |
| Z2 舞台列 | 1336 × 760（y 64–824） | 920 × 580（y 64–644） | 词卡与粒子避让区（`uTextRect`） |
| Z3 词卡 | 宽 `min(720px, 100% - 96px)` = 720；中心落在舞台列 **46%** 高度（屏 y ≈ 413） | 宽 `min(640px, 100% - 48px)` = 640；中心 46%（屏 y ≈ 331） | 内边距 28/36（1440）/ 24/28（1024）；圆角 18；`max-block-size: 60%` 舞台列高，超出内部滚动 |
| Z4 右侧工具栏 | 宽 52，垂直居中于舞台列，右缘 x = 1420 | 同 | 按钮 40×40（触控 44×44 已实现） |
| Z5 调频带 | y 836–884，x 20–1420 | y 656–704，x 20–1004 | 48px；刻度盘命中区 32px 高保持；1024 档音量滑块宽收到 72px |
| Z6 浮层 | 宽 372，右缘距右 86，垂直夹在 y 68 与 y 808 之间 | 宽 `min(372px, 100vw - 104px)` = 372，夹在 y 68 与 y 628 | 现有实现已满足，保留 |
| Z7 纯享 | 只留画布 + 底部居中退出胶囊（32px 高，距底 24px） | 同 | **纯享下所有 chrome `inert`（不可聚焦、不可 Tab）**，不只 `opacity: 0` |

**显隐逻辑（v2 建议）**

| 状态 | 顶栏 | 词卡 | 工具栏 | 调频带 | 退出胶囊 | 触发 / 时长 |
|---|---|---|---|---|---|---|
| 常规 | 显示 | 显示 | 显示 | 显示 | 隐 | — |
| 顶栏空闲（4s 无输入） | **收起文字标签**（不是降到 0.8 不透明度） | 显示 | 显示 | 显示 | 隐 | 200ms 淡入淡出；指针移动 / 键入 / 焦点进入即恢复 |
| 纯享 | 隐 | 隐 | 隐 | 隐 | 显示 | 160ms；`P` 或双击舞台空白处切换；`Esc` 退出 |
| 静帧护眼 | 显示 | 显示 | 显示 | 显示 | 隐 | 舞台取一帧后停止 RAF |
| 减动 | 显示 | 显示 | 显示 | 显示 | 隐 | 取消位移/缩放/模糊过渡，只留 ≤100ms 淡入或立即呈现 |
| 遮挡 / 后台 / 停放 | 隐 | 隐 | 隐 | 隐 | 隐 | `SetActive(false)`，注销 RAF，只留音频 |
| 歌词到达 | — | 文本替换 | — | — | — | 现有 200ms 去抖；减动或静帧时**不自动更新**（见 §建议 P1-3） |

### 2. 玻璃与可读性参数表

| 项 | v2 建议值 | 依据 |
|---|---|---|
| 遮罩 α（深色舞台：`pure` / `fluid`） | 词卡 0.38、胶囊 0.54、FM 带 0.60–0.64 保持 | 现有值在深色舞台下远超门槛 |
| 遮罩 α（底景为 `station` / `custom` 的**明亮**图片） | 词卡与胶囊 **≥ 0.62**，FM 带 ≥ 0.64 | §A-6 计算：α≈0.62 才到 4.5:1 |
| 切换方式 | 按底景模式自动切（不是用户手动）；`#lyric-card` 的背景改为 `color-mix` 表达式并把 `--card-glass-alpha` 重新接上 | §摘要 2 |
| 色散模式滤镜 | `url(#id) blur(10px) saturate(1.2)`（**保留模糊**），位移只作用在 bevel | §摘要 1(b) |
| 祖先透明度 | `#stage-shell` 恒为 `opacity: 1`；非激活态改用 `filter: none` + 子元素自身过渡 | §A-1 |
| 文字 | 词卡正文 `font-size: clamp(24px, 2.4vw, 32px)`、`font-weight: 500`、`line-height: 1.68`、`letter-spacing: 0.015em` | 24px 是 WCAG 大字门槛（§A-5） |
| 强调色文字 | 不放在玻璃上；`#station-freq` 的 `--accent` 文字在明亮底景下改用实底胶囊或加 0.62 遮罩 | §A-2（Fluent 明确不建议） |
| 回退实色 | 电池节能 / 关闭透明效果 / 低配时玻璃消失，验收按 `--surface-popover`（0.94）实色跑一遍 | §A-2 |

### 3. 金句卡排版

| 项 | 规格 |
|---|---|
| 结构 | 两行：当前句（24–32px / 500 / 1.68）+ **下一句预告**（16px / 400 / `muted`、`filter: blur(2px)`、`opacity: .55`）；减动时取消模糊与缩放 |
| 字体 | `--font-editorial`（霞鹜文楷 / 思源宋体 / Newsreader），与正文同族，保持「书」的语感 |
| 换句动画 | 只动 `opacity` + `transform`，160ms `cubic-bezier(0.22,1,0.36,1)`；减动时 ≤100ms 淡入或立即呈现 |
| 读屏 | `#lyric-line` 保持 `aria-live="polite"` + `aria-atomic="true"` + 200ms 去抖（已实现）；**新增「停止自动更新歌词」开关**（与静帧护眼同处一组），开启后 `aria-live="off"` 且文本不换 |
| 时间锚点 | 每句带 `segment_index` 与 `offset_sec`，「存入手账」时一并写入（走既有 `save_line_to_journal` 动作的载荷，需评估是否触发 §7.3 升版） |
| 对比度 | 词卡正文 ≥ 4.5:1（<24px 时）/ ≥ 3:1（≥24px 时）；辅助行 ≥ 4.5:1 |

### 4. 调频盘与滑块

| 项 | v2 建议值 |
|---|---|
| 交互层 | 原生 `<input type="range" min="88" max="108" step="0.1">` 承担语义、命中与键盘；`#fm-ticks` / `#fm-needle` / `#fm-station-dots` 全部 `pointer-events: none` 只做呈现 |
| 按下行为 | **不跳到指针**（与 Material 相反）；相对拖动，位移灵敏度 = 频段宽度 / 轨宽 |
| 提交 | 拖动 / 键盘 / **滚轮**统一为「预览 + 停止输入 150ms 后提交一次 `tune_mhz`」；`pointercancel` 不提交 |
| 滚轮步进 | 保持 0.2 MHz/格，但一次连续滚动只提交一次 |
| 刻度 click | 每跨 0.1 MHz 一次 ≤30ms、−30 dBFS 的短促 click（可关）；锁台时台名淡入 |
| 音量滑块 | 命中区 `block-size: 32px`（现为 20px）；宽度 96px（1440）/ 72px（1024） |
| 键盘 | 现有 ←→ 0.1 / PageUp·PageDown 跳台 / Home·End 保持；**补 ↑/↓ 音量 ±5%**（Mineradio 已有，电台当前未绑定） |

### 5. 声音设计（电台感）

| 事件 | 参数 |
|---|---|
| 换台（直播流） | 当前台 `setTargetAtTime(0, t, 0.04)`（≈120ms 淡出）→ 调频噪声 260ms（带通噪声，中心频率随 \|ΔMHz\| 偏移，锁台瞬间衰减 12dB）→ 目标台 `setTargetAtTime(1, t, 0.133)`（≈400ms 淡入） |
| 换曲（本地私藏音频） | 等功率交叉淡化 1.5s（默认）；提供「淡入淡出：短 0.5s / 中 1.5s / 长 4s」三档（参照 Plexamp 的 Longest Fade 设置） |
| 睡眠渐弱 | T−60s 起 `setTargetAtTime(0, t, 20)`，末 5s 线性收尾；同时舞台降亮（现有 §18 行为保留） |
| 响度 | 自建流与私藏音频首 3–5s 测 I 值，按目标做一次性增益；目标值建议 −16 LUFS、真峰值 ≤ −1 dBTP（**推断**，见 §E-23/24） |
| 台标 | 进入电台时一次 ≤1.2s 的柔和台标音（自研），可关；**不做**品牌口播 |

### 6. 十条「不要做」

1. **不要**在任何玻璃面板的祖先上使用 `opacity < 1`（含过渡期间的中间值）——它会成为 backdrop root，静默关掉后代的 `backdrop-filter`。
2. **不要**让「色散 / 折射」滤镜替换掉模糊：`backdrop-filter` 里没有 `blur()` 的玻璃，内部就是清晰背景，可读性只能靠遮罩硬扛。
3. **不要**把模糊当作对比度手段——blur 不改变亮度；可读性只由遮罩 α、字重与字号决定。
4. **不要**在明亮底景上使用 α < 0.62 的遮罩配 13–14px 文字（实测 ≈2.1–3.5:1）。
5. **不要**把「面积 <25%」当作闪烁豁免——WCAG 的 25% 是任一 10° 视场（约 341×256px）内的面积，全屏瞬态提亮不适用。
6. **不要**让自动更新的歌词 / 时钟在没有「暂停、停止或降频」入口的情况下持续刷新（WCAG 2.2.2），也不要把「静帧护眼」当成这个入口——它只停舞台。
7. **不要**在长驻表面（调频带、顶栏）使用最重的玻璃配方：Fluent 建议长驻用不透明 / Mica，亚克力留给瞬态表面；并且必须按「玻璃被系统换成实色」来验收。
8. **不要**把多块玻璃 / 亚克力边对边拼接（Fluent：会出现接缝条纹），也不要在玻璃上放强调色文字。
9. **不要**让滚轮、拖动、键盘三者的提交时机不一致（当前滚轮每格立即换台）。
10. **不要**在命中区 <32px 的控件上做精细调节（当前 `input[type=range]` 只有 20px 高），也不要在纯享模式下留下任何可 Tab 到的隐藏控件（用 `inert`，不要只靠 `opacity: 0`）。

---

## 对微光阅读的建议

### P0（立刻做）

1. **修 backdrop root**：把 `html[data-active="false"] #stage-shell { opacity: 0.92 }` 换成对子元素逐个降透明度（或去掉），`#stage-shell` 恒 `opacity: 1`；同时给纯享模式补 `inert`。落点：`web/src/radio/radio.css`（`#stage-shell`、`html[data-pure-glow="true"]` 规则）、`web/src/radio/ui.ts`（`handlePureGlowToggle`）。
2. **修死控件**：把 `#lyric-card` 的背景改回以 `--card-glass-alpha` 为主，并按底景模式给出 α 下限（明亮图片 ≥0.62）。落点：`web/src/radio/radio.css`（`#lyric-card` 与玻璃块）、`web/src/radio/ui.ts`（`--card-glass-alpha` 写入点）。
3. **色散保留模糊**：`glass.ts` 的 `applyMode()` 把 `url(#id) saturate(1)` 改为 `url(#id) blur(10px) saturate(1.2)`，并同步更新「轻量毛玻璃」降级路径的取值。落点：`web/src/radio/glass.ts`。
4. **滚轮提交对齐**：`ui.ts` 的 `wheel` 监听改为预览 + 150ms 静默后提交一次。落点：`web/src/radio/ui.ts`（`bindFmDial`）。
5. **滑块命中区**：`input[type="range"] { block-size: 32px }`，音量滑块保持视觉 4px 轨 + 14px 滑块。落点：`web/src/radio/radio.css`。

### P1（值得做）

1. **词卡两行结构 + 字号下限 24px**：见 §3。落点：`web/src/radio/index.html`（`#lyric-card` 内新增 `#lyric-next`）、`radio.css`、`ui.ts`。
2. **歌词自动更新的停止入口**：与「静帧护眼」同组加一个「不自动换句」开关（默认开自动），减动与静帧时默认不自动更新。落点：`index.html` 顶栏、`ui.ts`。
3. **闪烁口径写进 DESIGN §6.2**：把「瞬态提亮 ≤20% 且面积 <25%」改成「任一 341×256px 窗口内、每秒不超过 3 次、相对亮度变化 <10% 或面积 <25%」。落点：`DESIGN.md` §6.2。
4. **换台声音设计**：click + 调频噪声 + 淡入淡出三档设置。落点：`crates/desktop/src/radio.rs`（或 `soundscape.rs`）、`web/src/radio/ui.ts`（设置项）。
5. **金句时间锚点**：存入手账时带段落序号与偏移。落点：`crates/core/src/bridge.rs`（需评估 §7.3 升版）、`crates/desktop/src/app/radio_view.rs`。
6. **WebGL 上下文丢失的降级路径**：确认 `contextLostCount` 之后是否落到 Canvas2D；没有则补。落点：`web/src/radio/engine.ts`。

### P2（观察）

1. **「一句话调音」的本地规则版**（网易云「灵感调音台」的本地化）：把自然语言映射到六轨参数，不联网、不调模型。
2. **纯享模式的「只留一句」变体**（Apple Music 全屏播放器在无歌词时退化为封面 + 控制；我们的对应物是「只留当前金句」）。
3. **播放器皮肤化**（QQ 音乐磁带随身听 / 酷狗概念版液体彩胶）：微光已有 23 个场景 + 4 灯色 + 3 槽位，形态上已足够，**不建议**再做可换皮；观察即可。

---

## 与现有实现的差距

| 差距 | 证据（代码 / 文档路径） | 建议 |
|---|---|---|
| 玻璃在非激活态整块失效 | `radio.css`：`html[data-active="false"] #stage-shell { opacity: 0.92 }`；MDN backdrop root 规则 | P0-1 |
| 色散模式无模糊 | `glass.ts`：`b.element.style.setProperty('--glass-filter', \`url(#${b.id}) saturate(1)\`)` | P0-3 |
| 词卡透光滑块无效 | `radio.css`：`#lyric-card` 早期 `background: rgba(22,17,14, calc(0.10 + var(--card-glass-alpha)*0.28))` 被后段 `background: var(--glass-bg)` 覆盖；`ui.ts` 仍写 `--card-glass-alpha` | P0-2 |
| 明亮底景下对比度不足 | `--glass-bg: rgba(16,12,10,0.38)`、`.top-btn` 0.54（§A-6 计算） | P0-2 |
| 滚轮立即提交 | `ui.ts` `wheel` 监听内 `onEmit({kind:'tune_mhz'})` | P0-4 |
| 滑块命中区 20px | `radio.css`：`input[type="range"] { block-size: 20px }` | P0-5 |
| 歌词自动更新无停止入口 | `index.html` `#lyric-line[aria-live=polite]`；`ui.ts` `LYRIC_DEBOUNCE_MS = 200` | P1-2 |
| 纯享模式未 `inert`，减动未取消 `scale(0.985)` | `radio.css` `html[data-pure-glow="true"]` 规则；`ui.ts` `handlePureGlowToggle` | P0-1 / P1-3 |
| 闪烁面积口径含糊 | `DESIGN.md` §6.2「瞬态提亮 ≤20% 且面积 <25%」 | P1-3 |
| 音量无键盘快捷键 | `ui.ts` `bindGlobalShortcuts` 只绑定 Space / P / [ ] / G / Esc | P1（§4 键盘行） |
| 场景数量文档滞后 | `DESIGN.md` §6.2 写「共 15 场景加 auto」，`index.html` 的 `#scene-group` 实为 24 个按钮（23 场景 + auto） | 沿用旧报告记录，本轮只复核未变 |
| 上下文丢失降级未确认 | `engine.ts` `RadioDebugSnapshot.contextLostCount` | P1-6 |

---

## 矛盾与缺口

**矛盾**
1. `DESIGN.md` §6.2 承诺「歌词、调频带和控制台用玻璃表面」，而 §A-1 的 backdrop root 规则使非激活态的玻璃必然失效——**文档承诺与浏览器机制冲突**，只能改实现。
2. Fluent 建议「长驻表面不用亚克力」，而 `radio.css` 注释把 FM 调频带自述为「整场常驻的最重玻璃件」。二者需要一次取舍：要么把 FM 带降为实底 + 细描边，要么接受它作为唯一的重玻璃并按实色回退验收。
3. WCAG 2.2.2 要求自动更新文本可停止，而「夜话金句自动更新」是产品的核心体验——**取舍点应是「默认开 + 一键停」，而不是「默认关」**（推断）。

**缺口 / 待核实**
- `html[data-active]` 的写入点与触发条件（本轮未在 `web/src/radio/` 中定位到）。
- 色散滤镜在 WebView2（Chromium）下的实际渲染：`backdrop-filter: url(#id)` 与 `blur()` 串联是否被支持、是否有性能回退。
- WCAG 大字阈值在 CJK 字体下的等效字号（WCAG 只写「equivalent size for CJK」，未给数值）。
- EBU R 128 s2（流媒体）与 s3（电台）的具体目标值；本轮只核实了 R 128 正文。
- Apple Music macOS 全屏播放器的官方文档（仅有 9to5Mac 一手操作说明）。
- Portal 的「12K 影像 / 头追空间音频」等数字来自官网营销文案，未独立核实。
- 60fps.design 的动效描述为录屏观察，未取得 Apple 官方规范。
- `source_check` 本轮不可用，**未做独立二次自动校验**；所有关键数字均已回到原始页面或仓库文件读取。

---

## 来源清单

**保留（官方 / 一手）**
- MDN `backdrop-filter`（backdrop root 规则）— https://developer.mozilla.org/en-US/docs/Web/CSS/backdrop-filter
- MDN `AudioParam.setTargetAtTime` — https://developer.mozilla.org/en-US/docs/Web/API/AudioParam/setTargetAtTime
- MDN `webglcontextlost` — https://developer.mozilla.org/en-US/docs/Web/API/HTMLCanvasElement/webglcontextlost_event
- W3C WCAG 2.2 Understanding 1.4.3 对比度 — https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- W3C WCAG 2.2 Understanding 2.2.2 Pause, Stop, Hide（含闪烁阈值定义）— https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html
- W3C WCAG 2.2 Understanding 2.3.3 Animation from Interactions — https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
- Microsoft Learn · Acrylic material — https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic
- Microsoft Learn · Mica material — https://learn.microsoft.com/en-us/windows/apps/design/style/mica
- Microsoft Learn · Accessible text requirements — https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements
- Fluent 2 · Typography（Windows / Web type ramp）— https://fluent2.microsoft.design/typography
- EBU R 128（2023-11 V5）— https://tech.ebu.ch/docs/r/r128.pdf
- Spotify for Artists · Loudness normalization — https://support.spotify.com/us/artists/article/loudness-normalization/
- Apple iTunes Search API（小宇宙 / 网易云音乐 / QQ 音乐 / 酷狗概念版 / 潮汐 / Plexamp / NTS / Radiooooo / Radio Garden / Endel / Calm / YouTube Music）— `https://itunes.apple.com/search?term=…&entity=software`
- Material Web `slider/internal/slider.ts` — https://raw.githubusercontent.com/material-components/material-web/main/slider/internal/slider.ts
- Endel 官网 — https://endel.io/ ；Portal 官网 — https://portal.app/
- 本仓库：`web/src/radio/index.html`、`web/src/radio/radio.css`、`web/src/radio/glass.ts`、`web/src/radio/ui.ts`、`web/src/radio/engine.ts`、`DESIGN.md`

**保留（评测 / 拆解，用于形态与动效）**
- 9to5Mac · Apple Music Mac 全屏歌词 — https://9to5mac.com/2023/10/11/apple-music-mac-fullscreen-lyrics/
- 60fps.design · Apple Music Lyrics Interaction — https://60fps.design/shots/apple-music-lyrics-interaction

**弃用 / 未采用**
- Spotify / Apple Music / Calm / Headspace / YouTube Music 的 App Store 更新说明 — 均为「bug fixes and performance improvements」式通用文案，无可用事实。
- blakecrosley.com、uiskillbook.com、code.jiangshu.ai 等「设计系统拆解」页 — 疑似 AI 生成或二手转述，未用于任何结论。
- mobbin.com 流程页 — 需登录，未取得内容。
- material-web 仓库目录页 — 仅用于定位 `slider/internal/slider.ts`，本身不作为证据。
