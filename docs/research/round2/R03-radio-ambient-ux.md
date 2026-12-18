# R03 · 电台 / 氛围音频 / 声景 App 的界面与交互细节（第二轮增量）

> 检索时间：2026-12（本轮）。基线：`docs/research/01..09` 与 `docs/research/README.md`（2026-12-17）。
> 本轮只写**增量**：更深的交互细节、可直接落地的数值、以及对照现有代码的差距。
> 证据类型标注：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**。
> 校验限制：本轮 `source_check` 因搜索配额（Exa 429）未能返回结果，**未做独立二次自动校验**；关键结论均已回到原始页面/仓库读取，但引用不等于第三方验证。未能核实的条目一律标「待核实」。

---

## 摘要（可执行结论）

1. **P0 合规红灯：`web/src/radio/shaders/rainGlass.ts` 自述 "ported from the Shadertoy classic 'Heartfelt' (BigWings)"，而 Shadertoy 未声明许可的着色器默认适用 CC BY-NC-SA 3.0（禁止商业使用 + 相同方式共享）。这与仓库 `MIT` 许可直接冲突，必须在发布前核对原着色器许可声明、重写该场景或取得作者书面授权。**（本轮唯一阻塞项）
2. **调频盘只做到 `role="slider"` 的最低线**：现有实现有 `aria-valuemin/max/now/valuetext`，但缺 PageUp/PageDown 跳台、`aria-valuetext` 里的台名、锁台状态的 `aria-live`、以及 reduced-motion 下取消吸附动画。业界组件已给出可直接抄的数值（±0.1 MHz 步进、0.6 MHz 吸附半径、Home/End 到频段两端）。
3. **自定义流的能力边界要写进 UI**：桌面端音频走 `rodio 0.20`（`crates/desktop/Cargo.toml` 仅开 `wav/vorbis/mp3`），依赖 `cpal ^0.15.3`（crates.io 依赖接口核实）。因此 AAC / FLAC / Opus / HLS(`.m3u8`) 流一律播不了；`open_online_stream` 只读响应头 `icy-name`/`icy-description`，**没有请求 `Icy-MetaData`**，所以在线台不会更新「正在播放的曲目名」。
4. **暂停时是否「呼吸」必须先做决策再改文档**：代码 `web/src/radio/engine.ts` 用 `AMBIENT_IDLE_TIME_SCALE = 0.45` + `AMBIENT_IDLE_MIN_INTERVAL_MS = 50`（暂停仍以 ~20fps 慢速呼吸），而 `DESIGN.md` §6.1/§6.3 写「暂停后静止」「静止态严格 0 FPS」。二者必须二选一并同步。
5. **睡眠定时可以补两个低成本高价值细节**：Castro 的「闭眼续时」（定时结束后在锁屏/耳机遥控上再按一次播放即延长；剩余 <60 秒时暂停再恢复也延长）与小宇宙的「到期前渐弱」。桌面端没有锁屏，但可以用**全局快捷键 / 窗口内单键**复刻「不看屏幕续时」。

---

## 关键发现

### A. 合规与许可

1. **结论：Shadertoy 上未标注许可的着色器默认是 CC BY-NC-SA 3.0（NonCommercial + ShareAlike）。**
   **来源**：[Shady Headstash「Shadertoy Legal」](https://www.headsta.sh/shadertoy-legal/)（逐条引用 [Shadertoy Terms](https://www.shadertoy.com/terms)）、[Shadertoy Terms 镜像](http://beautypi.com/terms)、[GameDev.net 讨论](https://gamedev.net/forums/topic/684320-shadertoycom-issue/)、[Magic Music Visuals 论坛](https://magicmusicvisuals.com/forums/viewtopic.php?t=2099)。
   **证据类型**：[官方文档]（条款镜像）+ [社区反馈]。
   **置信度**：条款本身=高；「Heartfelt 具体声明」=**待核实**（`shadertoy.com/terms` 与着色器页 403/无法抓取）。
   **说明**：镜像页原文写明「Unless specified, all shaders from Shadertoy are Creative Commons Attribution-NonCommercial-ShareAlike 3.0 Unported License… You must always ask the author to use a shader in a commercial project.」

2. **结论：本仓库的雨窗着色器明确自述移植自 Heartfelt（BigWings）。**
   **来源**：`web/src/radio/shaders/rainGlass.ts` 注释「Pass 3: Rain on glass, ported from the Shadertoy classic "Heartfelt" (BigWings).」并列出 `hfStaticDrops / hfDropLayer / hfDrops` 等与原作同名的函数。
   **证据类型**：[一手源码]。
   **置信度**：高（代码自述）。
   **推断**：即使「仅重写实现、保留思路」，NC-SA 仍可能被认定为演绎作品；发布前需法务判断或替换为自研实现。**这是推断，不是来源陈述。**

3. **结论：Radio Browser API 明确允许免费与非免费软件使用，但要求用 uuid 字段、`countrycode`、有意义的 User-Agent，且每次用户点击回发 `/json/url`。**
   **来源**：[api.radio-browser.info 文档](https://api.radio-browser.info/)。
   **证据类型**：[官方文档]。**置信度**：高。
   **要点**：服务器列表用 `all.api.radio-browser.info` 的 DNS 查询 + 随机化，失败换下一台；「Do NOT use the `id` fields anymore… Use the uuid fields」；「Do NOT use the `country` fields… Use `countrycode`」。

4. **结论：LibriVox API 现已把 `limit` 上限硬性限制为 500，并预告可能加入限流（429）。**
   **来源**：[librivox.org/api/info](https://librivox.org/api/info)（页面标注「Last update (approximate go-live date: 2026-09-26) - Added a maximum of 500 to the 'limit' parameter」；Dev Notes 写明可能返回 HTTP 429）。
   **证据类型**：[官方文档]。**置信度**：高。
   **要点**：`format=json`、`extended=1` 才带 `sections`/`url_iarchive`、`coverart=1` 才带封面、`since=<unix ts>` 做增量、`fields=` 可裁剪返回字段；大范围抓取需 `offset` 分页并「add a delay between your requests」。

5. **结论：Internet Archive 要求以 permalink 形式引用文件（`https://archive.org/download/IDENTIFIER/FILE`），并提供 iframe 嵌入播放器与 playlist/autoplay 参数。**
   **来源**：[archive.org/help/audio.php](https://archive.org/help/audio.php)。
   **证据类型**：[官方文档]。**置信度**：高。
   **注意**：该页只讲「如何嵌入」，**没有**给出「第三方客户端可直接拉流/缓存」的授权条款；商用批量拉取需另查 IA 使用条款（**待核实**）。

### B. 调频刻度盘（dial / tuner）

6. **结论：ARIA slider 的键盘与语义基线是固定的——方向键步进、Home/End 到两端、PageUp/PageDown（可选）大步、`aria-valuetext` 承载人可读值。**
   **来源**：[W3C APG Slider Pattern](https://www.w3.org/WAI/ARIA/apg/patterns/slider/)。
   **证据类型**：[官方文档]。**置信度**：高。

7. **结论：可落地的调频盘数值（业界组件实测规格）。**
   **来源**：[LumeSec Pixel Lab「Radio tuner」](https://elements.lumesec.ai/components/pixel-lab/tuner)、[Echo UI「Tuner」](https://echo-ui.com/docs/tuner)、[movin.design「Radio, animated slider」](https://movin.design/components/sliders/radio/)。
   **证据类型**：[评测]（组件文档，非标准）。
   **置信度**：中。
   **要点**：
   - LumeSec：←/→ 每次 0.1 MHz，随后「spring onto a station within 0.6 MHz」；Home/End 到 87.5/108；PageUp/PageDown 直接跳上/下一个台（循环）；`aria-valuetext` 锁台时带台名（例：`101.1 MHz, Opus FM`）；状态文本是 `aria-live="polite"`；reduced motion 下「dial jumps onto a station instead of springing, the static stops flickering and the waveform holds still」。
   - Echo UI：PageUp/PageDown 移动「一个带编号的刻度」；滚轮**仅在聚焦后**才生效（避免滚动页面时误触）；每过一个刻度有短促 click 声；reduced motion 下「no coasting after a flick, no travel after a key」；命中区 ≥24×24px；声明通过 axe / keyboard / focus-visible / forced-colors / target-size / reflow 机器检查，并明确「screen-reader 未由真人验证」。
   - 两者共同点：**拖拽与惯性只是指针的附加能力，键盘必须能完成全部同等操作。**

### C. 舞台视觉与性能

8. **结论：60Hz 下每帧 16.66ms，扣除浏览器开销后应用侧应把工作压到 10ms 内；离散（非动画）状态变化以 100ms 为「感觉即时」，INP 的 good 阈值是 200ms。**
   **来源**：[web.dev「Rendering Performance」（Paul Lewis）](https://web.dev/articles/rendering-performance)。
   **证据类型**：[官方文档]。**置信度**：高。

9. **结论：`AnalyserNode.fftSize` 必须是 2^5–2^15 的 2 的幂，默认 2048，`frequencyBinCount = fftSize/2`；`smoothingTimeConstant` 用于帧间平滑。**
   **来源**：[MDN AnalyserNode](https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode)、[MDN AnalyserNode.fftSize](https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/fftSize)。
   **证据类型**：[官方文档]。**置信度**：高。
   **推断**：本项目在 Rust 侧用 `FFT_SIZE=1024 / FFT_HOP=512 / BAND_COUNT=24 / 45Hz–10kHz`（`crates/desktop/src/radio.rs`）算好再发 35 位遥测，比在 WebView 里再挂 `AnalyserNode` 更省主线程；应保持这个方向，不要在 Web 侧重复做 FFT。

10. **结论：治愈感的关键不是「动得多」，而是「缓慢且非人工的变化」。**
    **来源**：[A Soft Murmur](https://asoftmurmur.com/?lang=en)（官网写明 meander 激活时「the volume of each active sound wanders up and down at random」）、[MyNoise Quick Manual](https://mynoise.net/NoiseMachines/help.php)（10 个滑块按频率从低到高排列；纯噪声机=每滑块一档频率，声景机=每滑块一条 stem）、[MyNoise 校准页](https://mynoise.net/calibration.php)（iEQ 校准结果存 cookie，可选 Balanced/Full）。
    **证据类型**：[官方文档]。**置信度**：高。
    **可迁移**：六轨混音台可加「按频率排序 + 每轨随机慢游走（meander）+ 一次性校准」。

### D. 音频管线

11. **结论：rodio 的解码器要求 `Seek`，这是互联网直播流的历史障碍；官方与社区的解法是「已知长度即可 seek」或自建可 seek 读封装。**
    **来源**：[rodio #333「Unnecessary Seek for decoders - prevents internet radio」](https://github.com/RustAudio/rodio/issues/333)、[#439「playing audio from an async stream」](https://github.com/RustAudio/rodio/issues/439)、[#580「Cannot use symphonia ReadOnlySource due to no seek support」](https://github.com/RustAudio/rodio/issues/580)、[PR #744「a stream is now seekable if bytes_len is known」](https://github.com/RustAudio/rodio/pull/744)、[rodio symphonia.rs 源码](https://docs.rs/rodio/latest/src/rodio/decoder/symphonia.rs.html)。
    **证据类型**：[一手源码]。**置信度**：高（问题与 PR 事实）；PR 是否已进入发行版=**待核实**。
    **对照**：本仓库已自建 `SeekableStreamReader`（256 KiB 缓冲、`prebuffer(20 KiB)`），方向正确。

12. **结论：`rodio 0.20.0` 依赖 `cpal ^0.15.3`；本项目关闭默认 features 只开 `wav/vorbis/mp3`（hound / lewton / minimp3_fixed），即没有 symphonia，也没有 FLAC/AAC/Opus。**
    **来源**：[crates.io rodio 0.20.0 dependencies](https://crates.io/api/v1/crates/rodio/0.20.0/dependencies)、`crates/desktop/Cargo.toml`。
    **证据类型**：[官方文档]（crates.io API）+ [一手源码]。**置信度**：高。

13. **结论：Windows 上换默认输出设备后，cpal/rodio 的流不会自动跟随；cpal 已在 2026-05-02 合并 WASAPI 自动重路由 PR。**
    **来源**：[cpal #740「Respect Windows output device selection」](https://github.com/RustAudio/cpal/issues/740)、[cpal PR #1183「feat(wasapi): auto-rerouting of default device streams」（merged 2026-05-02）](https://github.com/RustAudio/cpal/pull/1183)、[rodio #544](https://github.com/RustAudio/rodio/issues/544)。
    **证据类型**：[一手源码]。**置信度**：高（issue/合并事实）；**该修复是否包含在 `cpal 0.15.x` = 待核实**。

14. **结论：响度归一可用 `ebur128`（MIT，0.1.11，crates.io 页面标注 2026-10-26 发布），支持 EBU R128 的 M/S/I 模式。**
    **来源**：[crates.io/crates/ebur128](https://crates.io/crates/ebur128)、[sdroege/ebur128](https://github.com/sdroege/ebur128)、[docs.rs EbuR128](https://docs.rs/ebur128/latest/ebur128/struct.EbuR128.html)。
    **证据类型**：[官方文档]（crates.io/docs.rs）+ [一手源码]。**置信度**：高。
    **缺口**：EBU R128 官方目标值页面（tech.ebu.ch）本轮 403，**具体 LUFS 目标值待核实**，不要在规格里写死未核实的数字。

15. **结论：HLS 在 Rust 侧已有可用库，但都不是 rodio 生态的一部分。**
    **来源**：[RFC 8216（HLS）](https://www.rfc-editor.org/rfc/rfc8216.txt)、[kithara / kithara-hls（MIT OR Apache-2.0）](https://github.com/zvuk/kithara)、[hls-engine（docs.rs）](https://docs.rs/hls-engine/latest/hls_engine/)、[veloster_hls](https://docs.rs/veloster-hls/latest/veloster_hls/)。
    **证据类型**：[官方文档]（RFC）+ [一手源码]。**置信度**：中（均为早期版本，稳定性待核实）。

### E. 产品级拆解（本轮新增细节）

16. **Poolsuite FM**：整个站点是一个「复古 Macintosh 桌面」——居中的奶油色窗口（1px 黑描边 + 柔和投影）、8–16px 像素字体、底部像素图标 Dock（Player / Mixtapes / Members），**页面不滚动**；移动端保留窗口与横向 Dock。播放器窗口把「视频 + 曲目信息 + 传输控制 + 频道选择」放在同一窗口里。
    **来源**：[poolsuite.net newsroom（V3，页面标注 2025-06-04）](https://poolsuite.net/?newsroom=poolsuite-v3)、[Pageproofer 拆解](https://pageproofer.com/inspiration/fun-funky/poolsuite/)、[Airlancer 拆解](https://airlancer.com/looks/poolsuite)、[VibeCheck 设计系统](https://vibecheck.itool.tech/en/r/poolsuite-net)、[Uiland Player 流程](https://uiland.design/screens/poolsuite-fm/screens/63fa6d4e-f61e-44ce-a445-2994825c9356/flows/player)。
    **证据类型**：[评测]（设计拆解站）+ [官方文档]（官方 newsroom）。**置信度**：中。
    **可借鉴**：**「不滚动的物」**——电台首屏就是一件完整的器物，而不是信息流。

17. **NTS Radio**：首页即产品——header 下方直接是两条直播频道及其当前节目（同一格式），黑色 caption 面板保证大图切换时标题可读，全站统一播放三角；Atonemo×NTS 实体播放器用**图标转盘**（小号=爵士、安全别针=后朋、莲花=氛围）在 16 条 Infinite Mixtapes 间切换，另有两个实体键对应 NTS 1 / NTS 2。
    **来源**：[nts.live/radio](https://www.nts.live/radio)、[Design Quest 拆解](https://design-quest.park-labs.com/en/inspiration/nts-radio)、[Dezeen（2026-06-22）](https://www.dezeen.com/2026/06/22/atonemo-nts-radio-player/)、[Uncrate](https://uncrate.com/atonemo-nts-radio-player/)。
    **证据类型**：[官方文档] + [评测]。**置信度**：中。
    **可借鉴**：**用「图标/情绪转盘」替代台站列表**作为调频的第二入口；直播与点播用同一个播放三角降低识别成本。

18. **Endel**：黑白极简、几乎无 chrome，生成式视觉随音频响应；`Tune Sound` 是一个 2D 触控板，拖动 puck 在 Bright / Spacy 等抽象概念间调节；`Autoplay` 用健康与运动数据自动切换声景。
    **来源**：[Daily Design Challenge 拆解](https://dailydesignchallenge.com/breakdowns/endel/)、[ScreensDesign 拆解](https://screensdesign.com/showcase/endel-focus-sleep-sounds)、[IXD@Pratt 设计批评](https://ixd.prattsi.org/2026/02/design-critique-endel-ios-app/)。
    **证据类型**：[评测]。**置信度**：中。
    **可借鉴**：**二维连续调节（不是预设按钮）**；本项目已有 `calm / balanced / expressive` 三档，可再加一个二维 pad 作为「情绪微调」。

19. **Loóna**：睡前互动「sleepscape」（按数字涂色的夜景）+ 故事，把入睡前的注意力从屏幕移开；交互是多步加载页 + 星空背景上的淡入文字。
    **来源**：[Apple Developer「Behind the Design: Loóna」](https://developer.apple.com/news/?id=wg07z90y)、[dezzayn 拆解](https://dezzayn.com/apps/loona)、[60fps.design](https://60fps.design/apps/loona)。
    **证据类型**：[官方文档] + [评测]。**置信度**：中。
    **可借鉴**：电台的「纯享微光」可以承担同样角色——**给眼睛一个极低认知负荷的收束动作**（擦雾、留一盏灯），而不是更多信息。

20. **Radiooooo**：二维选择（国家 × 年代）+ SLOW / FAST / WEIRD 过滤 + Shuffle + Taxi 模式；App Store 版本说明（3.1.0，页面标注 12/18/2025）加入曲目间交叉淡化。
    **来源**：[App Store](https://apps.apple.com/us/app/radiooooo/id893151807)、[The New Yorker](https://www.newyorker.com/culture/culture-desk/radiooooo-the-hit-tune-time-machine)、[RouteNote](https://routenote.com/blog/radiooooo-takes-you-on-a-musical-journey-around-the-world-and-through-time/)。
    **证据类型**：[官方文档]（商店页）+ [评测]。**置信度**：中。
    **可借鉴**：调频的语义维度可以是「时段 × 情绪」，并给每台加 1–2 个可过滤标签。

21. **睡眠定时的三种成熟形态**：
    - **Castro**：定时结束后在**锁屏或耳机遥控上再按一次播放即可延长**（官方 2014-05-13 博客）；2.3 更新说明写明「剩余 <60 秒时暂停再恢复会延长定时」且「锁屏不再每秒刷新（仍显示分钟）」。
      **来源**：[Castro 1.1 博客](https://castro.fm/blog/castro-1-1)、[Castro 2.3 release notes（gist）](https://gist.github.com/prendio2/60074cc5666287d4c55ca9940996879a)、[TidBITS（2024-03-18）](https://tidbits.com/2024/03/18/do-you-use-it-podcast-apps/)、[Player FM 支持页](https://support.player.fm/hc/en-us/articles/54880913291035-Castro-Sleep-Timer-Tips)。
      **证据类型**：[官方文档] + [社区反馈]。**置信度**：中（gist 为第三方整理的 release notes）。
    - **小宇宙**：2.15.1 起定时结束前**声音渐弱直至听不见**，而非硬停。
      **来源**：[优设网细节（2021-11-08）](https://www.uisdc.com/hunter/0221438322.html)、[优设网播放设置手势](https://www.uisdc.com/hunter/0221405547.html)（倍速与睡眠定时用**左右滑动标尺**而非选项列表）。
      **证据类型**：[社区反馈]。**置信度**：中。
    - **Pocket Casts**：睡眠定时**仅 iOS/Android**，Web 与桌面（Windows/macOS）不可用。
      **来源**：[Pocket Casts 支持页](https://support.pocketcasts.com/knowledge-base/sleep-timer/)。
      **证据类型**：[官方文档]。**置信度**：高。
      **推断**：桌面端做睡眠定时是**差异化机会**，且应把「闭眼续时」做成全局快捷键。

22. **Noisli**：计时结束时可选择「渐弱停止」或「用声音/网页通知提醒」，并可把剩余时间显示在浏览器标签页。
    **来源**：[Noisli Timer 指南](https://support.noisli.com/timer/)、[Noisli Features](https://www.noisli.com/features)。
    **证据类型**：[官方文档]。**置信度**：高。
    **可借鉴**：桌面端对应物是**窗口标题栏/托盘显示剩余时间**（本项目已有 `top-clock`）。

23. **潮汐 Tide / I Miss My Café / MyNoise / A Soft Murmur**：潮汐以「睡眠/专注/呼吸」场景组织，主页极简、背景图随场景变化、定时停止与「轻唤醒」；I Miss My Café 把咖啡馆拆成可独立开关+调音量的多层（人声嗡鸣、冲煮、脚步、音乐）；MyNoise 是 10 滑块频率/stem 混音；A Soft Murmur 是图标 + 每层滑块 + meander。
    **来源**：[tide.fm](https://tide.fm/)、[人人都是产品经理（2021-06-11）](https://www.woshipm.com/evaluating/4682231.html)、[Mac 玩儿法（2018-03-08）](https://www.waerfa.com/tide-app)、[imissmycafe.com](https://imissmycafe.com/)、[MakeUseOf（2021-05-17）](https://www.makeuseof.com/websites-with-ambient-coffee-shop-sounds-stay-productive/)、[mynoise.net](https://mynoise.net/index.php)、[asoftmurmur.com](https://asoftmurmur.com/?lang=en)。
    **证据类型**：[官方文档] + [社区反馈]。**置信度**：中。

24. **本轮未覆盖（不编造）**：Headspace、网易云音乐电台/播客、喜马拉雅、Portal 的界面细节本轮因搜索配额未能取得一手页面，**待核实**；Calm / Portal / Endel 的定时与后台策略请继续沿用 `docs/research/03-radio-audiobook-ux.md` 的来源。

---

## 可直接落地的规格建议

### 1. 调频盘（`#fm-dial`）参数表

| 项 | 建议值 | 依据 |
|---|---|---|
| 语义 | `role="slider"` + `aria-label="调频频率"` + `aria-valuemin=88.0` `aria-valuemax=108.0` | 现有已具备（`web/src/radio/index.html`）；APG |
| 步进 | ←/→ 每次 **0.1 MHz**；Shift+←/→ 每次 **1.0 MHz** | LumeSec 0.1 MHz 步进；Shift 为推断 |
| 吸附 | 松手后若距最近台 **≤ 0.6 MHz**，弹簧吸附到该台；否则保持自由频率并显示「未锁台」 | LumeSec 0.6 MHz |
| 跳台 | **PageUp / PageDown = 上/下一个台（循环）**；Home/End = 88.0 / 108.0 | LumeSec、APG |
| 提交时机 | 拖动中实时预览（300ms 去抖），**松开才提交**（现有设计已写「松开提交」，保持） | 现有 DESIGN.md §6.2 |
| 阻尼/惯性 | 指数衰减 `v *= 0.92`（60Hz 标定），松手后 `≤ 350ms` 内停止；不做无限滑行 | 推断（Echo UI 只描述「coasts」，未给数值） |
| 反馈 | 每跨过一个 0.1 MHz 刻度触发一次**短促 click（≤ 30ms，−30 dBFS）**，可在设置中关闭；锁台时台名淡入 | Echo UI「every tick that passes the needle clicks」 |
| `aria-valuetext` | `"98.6 MHz · 深夜微光频道"`（锁台时带台名）；未锁台时 `"98.6 MHz · 未锁台"` | LumeSec `aria-valuetext` 带台名 |
| 状态播报 | 独立 `aria-live="polite"` 区域，只播「已锁定：X」/「搜索中」，**不随拖动刷屏**（拖动时 `aria-live="off"`，现有 `#fm-readout` 已是 `off`，保持） | LumeSec；现有实现 |
| 滚轮 | **仅在 dial 聚焦时**生效，避免与页面滚动冲突 | Echo UI |
| reduced-motion | 取消惯性滑行与弹簧吸附动画，直接跳到目标值；静态噪声/波形不闪烁 | LumeSec、Echo UI |
| 命中区 | 桌面 ≥ 32×32px（DESIGN.md §2.3），dial 本体高度 ≥ 44px | 现有规范 |
| 强制颜色 | 刻度/指针用 `currentColor` + 实线，状态不只靠颜色 | Echo UI forced-colors 检查 |

```ts
// 键盘与吸附的最小实现（伪代码，替换现有 #fm-dial 键盘分支）
const STEP = 0.1, BIG = 1.0, SNAP_MHZ = 0.6;
function onKey(e: KeyboardEvent, cur: number, stations: number[]) {
  const clamp = (v: number) => Math.min(108.0, Math.max(88.0, Math.round(v * 10) / 10));
  switch (e.key) {
    case 'ArrowRight': case 'ArrowUp':   return clamp(cur + (e.shiftKey ? BIG : STEP));
    case 'ArrowLeft':  case 'ArrowDown': return clamp(cur - (e.shiftKey ? BIG : STEP));
    case 'Home': return 88.0;
    case 'End':  return 108.0;
    case 'PageUp':   return nextStation(cur, stations, +1); // 循环
    case 'PageDown': return nextStation(cur, stations, -1);
  }
}
function onRelease(mhz: number, stations: number[]) {
  const nearest = stations.reduce((a, b) => Math.abs(b - mhz) < Math.abs(a - mhz) ? b : a);
  return Math.abs(nearest - mhz) <= SNAP_MHZ ? nearest : mhz; // 吸附或保持自由
}
```

### 2. 视觉舞台预算与分档

| 档 | 触发 | 行为 |
|---|---|---|
| 完整舞台 | WebGL2 + 硬件渲染 + `renderScale ≥ 0.8` | 现有 23 场景 + 色散玻璃 |
| 轻动效 | 软件光栅（SwiftShader/llvmpipe）或用户关闭色散 | 普通磨砂玻璃；现有 `softwareGl` 判定 |
| Canvas2D | WebGL2 不可用 | 现有 `fallback2d.ts` |
| 静态 | 减少动态 / 显式静帧 / 不可见 | 取一帧后停止 |

- **帧预算**：60Hz 下 16.66ms/帧，应用侧 ≤ **10ms**；舞台每帧只允许一次全屏 pass（`healing.ts` 已按「一场景一次全屏 pass」设计，保持）。
- **暂停时**：二选一并写进 `DESIGN.md`：
  - (A) 严格 0 FPS（符合现文档）：暂停即取一帧后停止；
  - (B) 慢呼吸（符合现代码）：`timeScale 0.45`、重绘间隔 ≥ 50ms（~20fps），且**不随音频**（遥测置零）。
  建议选 (B) 但把「暂停呼吸」做成显式开关，并在 §6.3 的「静止态严格 0 FPS」里加一条例外。
- **音频驱动**：继续用 Rust 侧 FFT（`FFT_SIZE=1024`、`FFT_HOP=512`、24 带、45–10 kHz）→ 35 位遥测；Web 侧不要再建 `AnalyserNode`（若将来必须，`fftSize` 只能取 32…32768 的 2 的幂，默认 2048）。

### 3. 音频管线

| 能力 | 现状 | 建议 |
|---|---|---|
| 解码 | `rodio 0.20`，仅 wav/vorbis/mp3 | 面向自定义流：明确「仅支持 MP3 / Ogg Vorbis / WAV」，在添加 URL 的输入框下方写死这句；AAC/FLAC/Opus 给出可操作错误 |
| 流读取 | `SeekableStreamReader`（256 KiB 缓冲 + 20 KiB 预缓冲） | 保持；补 `Icy-MetaData: 1` 请求与 `icy-metaint` 解析，用于更新「正在播放」 |
| HLS | 不支持 | 第一版**不做**；若要做，评估 `kithara`（MIT OR Apache-2.0）或 `hls-engine`，不要自己写 m3u8 解析 |
| 设备切换 | 一次性 `OutputStream` | 监听默认输出设备变化并重建流（cpal #740 现象）；评估升级到含 WASAPI 自动重路由的 cpal 版本（**是否在 0.15.x 待核实**） |
| 响度 | 只有 RMS + `clamp(-0.98, 0.98)` + 渐变 | 对**本地私藏音频**与**在线流首 3–5 秒**用 `ebur128`（MIT）测 I 值后做一次性增益（目标值待核实，先用「与内置合成台一致的相对响度」实现，不写死 LUFS） |
| 中断 | 未见系统级媒体键 | 桌面端可考虑 Windows SMTC（本轮官方页面 404，**待核实**）；在此之前提供窗口内单键续时 |

### 4. 六轨混音台（`crates/desktop/src/soundscape.rs`）

- **meander**：每轨音量在 `[0.75×, 1.0×]` 之间做随机游走，周期 20–60 秒，步长 ≤ 1%/帧，仅在播放且可见时推进；与「智能压低」互不叠加。
- **按频率排序**：轨道顺序按主频从低到高（雨=宽带高频、火=中低频、风=低频宽带…），并在 UI 上给一条极淡的频率刻度。
- **一次校准**：提供「按我的耳朵校准」：逐轨播放 2 秒并让用户拖到刚好听得见，存本地（MyNoise iEQ 思路）。

### 5. 睡眠定时（桌面版）

- 预设 10/20/30/45/60/90 + 自定义 5–120（沿用 round-1）。
- **闭眼续时**：定时结束后进入「待续」态（音量 0、舞台静帧），此时按**播放键 / 空格 / 媒体键**即 +5 分钟并重新渐入；30 秒无操作则真正停止。
- **<60 秒保护**：剩余 <60 秒时暂停再恢复，剩余时间重置为 60 秒（Castro 2.3 行为）。
- **渐弱**：结束前 60 秒线性渐弱到 0，同时舞台降亮（现有 §18 已有 60 秒渐弱，保持）。
- **剩余时间显示**：窗口标题或 `top-clock` 旁显示分钟数，**不每秒刷新 DOM**（Castro 2.3 的教训）。

---

## 与现有实现的差距

| 差距 | 证据（代码/文档路径） | 建议动作 |
|---|---|---|
| **着色器许可风险** | `web/src/radio/shaders/rainGlass.ts` 注释「ported from the Shadertoy classic "Heartfelt" (BigWings)」；仓库 `Cargo.toml` 声明 `license = "MIT"` | 核对原作许可声明；重写或取得授权；补 NOTICE |
| **场景数量文档滞后** | `DESIGN.md` §6.2 写「共 15 场景加 `auto`」；`web/src/radio/fallback2d.ts` 的 `RadioSceneKind` 实为 **23** 个（多出 `aurora_veil / firefly_glade / mist_shafts / snowfall_hush / ink_wash_hills / tide_lull / jellyfish_drift / sakura_drift`） | 更新 §6.2 清单与验收用例 |
| **暂停 ≠ 静止** | `web/src/radio/engine.ts`：`AMBIENT_IDLE_TIME_SCALE = 0.45`、`AMBIENT_IDLE_MIN_INTERVAL_MS = 50`；`DESIGN.md` §6.1「暂停后静止」、§6.3「静止态严格 0 FPS」 | 先决策，再同步文档与测试 |
| **调频盘可访问性不完整** | `web/src/radio/index.html`：`#fm-dial` 有 `role/valuemin/valuemax/valuenow/valuetext="98.6 MHz"`，但 `aria-valuetext` 无台名；未见 PageUp/PageDown 跳台与 reduced-motion 分支说明 | 按上文参数表补齐；补 AX 树验收 |
| **自定义流能力未在 UI 说明** | `crates/desktop/Cargo.toml`：`rodio` 仅 `wav/vorbis/mp3`；`radio.rs::open_online_stream` 只读 `icy-name`/`icy-description` 响应头 | UI 写明支持格式；补 `Icy-MetaData` |
| **无设备切换处理** | `soundscape.rs::try_default_output_stream()` / `radio.rs::start_bed_playback` 一次性打开 `rodio::OutputStream` | 监听默认设备变化并重建流 |
| **无响度归一** | `radio.rs::MeteredRadioSource` 仅 RMS + `clamp(-0.98, 0.98)` + fade | 引入 `ebur128`（MIT）做首段测量 |
| **混音台无 meander / 无频率排序 / 无校准** | `crates/desktop/src/soundscape.rs`（`FADE_IN_FRAMES=0.35s`、`FADE_OUT_FRAMES=260ms`） | 见上文 §4 |
| **睡眠定时无「闭眼续时」与 <60s 保护** | `DESIGN.md` §18 只写「末 60 秒渐弱、归零停播熄灯」 | 见上文 §5 |
| **合规提示缺失** | 自定义流仅经 `glow_core::valid_radio_stream_url` 校验（规则细节本轮未读） | 在「添加自定义流」处写明「仅添加你有权收听的公开流；本应用不代为下载或缓存第三方内容」 |

---

## 矛盾与缺口

**矛盾**
1. **暂停时的帧率**：代码（慢呼吸 20fps）vs `DESIGN.md`（严格 0 FPS）——必须由设计侧裁决。
2. **场景清单**：`DESIGN.md` 15 场景 vs 代码 23 场景。
3. **Shadertoy 许可**：`rainGlass.ts` 自述移植 vs 项目 MIT 许可；若原着色器确为 NC-SA，则「MIT 仓库 + NC-SA 派生着色器」在分发时自相矛盾。

**缺口 / 待核实**
- Heartfelt 着色器页面的**具体许可声明**（`shadertoy.com` 403，`source_check` 配额失败）。
- `cpal` 的 WASAPI 自动重路由（PR #1183，2026-05-02 合并）**是否已进入 0.15.x 发行版**。
- rodio PR #744（已知长度即可 seek）**是否已发布**。
- EBU R128 官方目标响度数值（tech.ebu.ch 403）。
- Internet Archive 对「第三方客户端直接拉流/缓存」的授权条款。
- Windows SMTC（系统媒体键）官方文档（本轮 URL 404）。
- Headspace、网易云音乐电台、喜马拉雅、Portal 的界面细节本轮未取得一手来源。
- 各产品「后台/锁屏」的精确行为本轮未实测，仅有官方帮助页文字。

---

## 来源清单

**保留（官方 / 一手）**
- W3C APG Slider Pattern — https://www.w3.org/WAI/ARIA/apg/patterns/slider/
- MDN AnalyserNode — https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode
- MDN AnalyserNode.fftSize — https://developer.mozilla.org/en-US/docs/Web/API/AnalyserNode/fftSize
- MDN Media Session API — https://developer.mozilla.org/en-US/docs/Web/API/Media_Session_API
- web.dev Rendering Performance — https://web.dev/articles/rendering-performance
- Radio Browser API 文档 — https://api.radio-browser.info/
- LibriVox API Info — https://librivox.org/api/info
- LibriVox Public Domain — https://librivox.org/pages/public-domain/
- Internet Archive Audio help — https://archive.org/help/audio.php
- RFC 8216 (HLS) — https://www.rfc-editor.org/rfc/rfc8216.txt
- crates.io rodio 0.20.0 依赖 — https://crates.io/api/v1/crates/rodio/0.20.0/dependencies
- rodio issues #333 / #439 / #580 / #544、PR #744 — https://github.com/RustAudio/rodio/issues/333 · /439 · /580 · /544 · /pull/744
- cpal issue #740、PR #1183 — https://github.com/RustAudio/cpal/issues/740 · https://github.com/RustAudio/cpal/pull/1183
- ebur128 — https://crates.io/crates/ebur128 · https://github.com/sdroege/ebur128
- kithara（HLS，MIT OR Apache-2.0）— https://github.com/zvuk/kithara
- Pocket Casts Sleep Timer — https://support.pocketcasts.com/knowledge-base/sleep-timer/
- Noisli Timer / Features — https://support.noisli.com/timer/ · https://www.noisli.com/features
- MyNoise Quick Manual / Calibration — https://mynoise.net/NoiseMachines/help.php · https://mynoise.net/calibration.php
- A Soft Murmur — https://asoftmurmur.com/?lang=en
- Castro 1.1 博客 — https://castro.fm/blog/castro-1-1
- NTS Radio — https://www.nts.live/radio
- Poolsuite newsroom — https://poolsuite.net/?newsroom=poolsuite-v3
- Apple Developer「Behind the Design: Loóna」— https://developer.apple.com/news/?id=wg07z90y
- Radiooooo App Store — https://apps.apple.com/us/app/radiooooo/id893151807
- 潮汐官网 — https://tide.fm/
- I Miss My Café — https://imissmycafe.com/
- Shadertoy 条款引用 — https://www.headsta.sh/shadertoy-legal/ · http://beautypi.com/terms

**保留（评测 / 社区，用于交互细节）**
- LumeSec Radio tuner — https://elements.lumesec.ai/components/pixel-lab/tuner
- Echo UI Tuner — https://echo-ui.com/docs/tuner
- movin.design Radio slider — https://movin.design/components/sliders/radio/
- Daily Design Challenge（Endel）— https://dailydesignchallenge.com/breakdowns/endel/
- ScreensDesign（Endel / MyNoise）— https://screensdesign.com/showcase/endel-focus-sleep-sounds
- IXD@Pratt（Endel / Tide）— https://ixd.prattsi.org/2026/02/design-critique-endel-ios-app/ · https://ixd.prattsi.org/2024/09/design-critique-tide-iphone-app/
- Dezeen（Atonemo × NTS）— https://www.dezeen.com/2026/06/22/atonemo-nts-radio-player/
- Design Quest（NTS）— https://design-quest.park-labs.com/en/inspiration/nts-radio
- Pageproofer / Airlancer / VibeCheck（Poolsuite）— https://pageproofer.com/inspiration/fun-funky/poolsuite/ · https://airlancer.com/looks/poolsuite · https://vibecheck.itool.tech/en/r/poolsuite-net
- 优设网（小宇宙定时 / 播放设置）— https://www.uisdc.com/hunter/0221438322.html · https://www.uisdc.com/hunter/0221405547.html
- TidBITS（播客 App 定时对比）— https://tidbits.com/2024/03/18/do-you-use-it-podcast-apps/
- 人人都是产品经理（潮汐）— https://www.woshipm.com/evaluating/4682231.html

**弃用 / 未采用**
- 各类「best ambient sound apps」SEO 榜单（bestproductivityresources、newsworlddaily 等）— 二手转述，未用于任何结论。
- Shadertoy 着色器页与 terms 页 — 403/无法抓取，仅用镜像与引用页，并标注待核实。
- GameDev.net / pouët / VJ Union 论坛 — 仅作许可背景，不作为许可结论的唯一依据。
- MakeUseOf、RouteNote 等 — 仅用于产品功能交叉印证，不用于规格数值。
