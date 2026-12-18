# Research: 电台、听书、声景产品的设计与交互最佳实践

## Summary

Glow Reading 应把“直播电台、点播听书、声景/朗读混音”做成三种体验、共用一套播放内核：直播强调线性、低操作与节目单；听书强调位置、章节、倍速、定时和离线；声景强调分层混音、渐弱与场景预设。可迁移的 Mineradio 经验主要不是电台功能，而是歌词/视觉舞台的层级、性能预算、低配降级与播放状态健壮性。同步朗读优先复用 EPUB 3 Media Overlays；没有现成同步包时做句级强制对齐，词级高亮只在有可靠时间戳时开放。

> 证据说明：关键事实来自官方帮助页、标准文档或原始仓库；`source_check` 因搜索配额受限未返回结果，故未做二次自动校验。

## Findings

1. **Mineradio 是沉浸式音乐播放器，不是广播电台。** “天气电台”由 Open-Meteo 天气与推荐曲库生成队列，并非线性广播；核心为歌词舞台、节奏镜头、粒子视觉与 3D 歌单架。仓库已声明长期停更（正式版 2.2.0），官网 FAQ 仍写“持续更新中”。可借的是视觉层级、交互与低配原则，不是广播功能。→ [repo][changelog][issue483][site]

2. **Mineradio 的进入与降级值得借。** WebGL 开场停在“点击进入”，支持 Enter/Space，失败回退 2D canvas；控制台默认隐藏、热区唤出；手动播放必须在用户点击栈内调用 `audio.play()`，自动播放被拦时保留重试。低配原则：能力检测、默认路径轻、后台停不可见渲染、后台策略与质量分档，且不靠降低可见动画帧率换性能。→ [changelog][doctrine][lyrics]

3. **直播电台用不同导航组织线性内容。** BBC Sounds 有睡眠定时、6 档倍速、可关闭的自动连播；下载质量可选，多数节目因版权 30 天后到期，部分播客无到期。NTS 有 2 条直播、16 条 Infinite Mixtapes、归档和带时间戳的 tracklist。Radio Garden 以地球—城市—台站导航。Radio Browser API 返回 `stationuuid`、`url_resolved`、`lastcheckok`、`ssl_error`、`hls`、`codec`、`bitrate`，可做发现与健康度判断。→ [BBC][NTS][RG][RB]

4. **听书把“位置”当第一数据，歌词是带时间轴的文本层。** Libby：睡眠定时 5–120 分钟并记住上次（“本章结束”除外）；0.6–3x；Wi‑Fi 默认自动下载、网页版必须联网；键盘 Space、±15 秒、±60 秒；支持 VoiceOver/TalkBack/NVDA/JAWS。Audible Read & Listen（原 Whispersync for Voice）在两版间切换并逐词高亮，要求两版都购买、同版本、同账号、标题支持；Page Sync 用摄像头匹配纸质页。Spotify 歌词在移动端封面下/Canvas 上逐行预览，可全屏分享，但并非所有歌曲/设备可用；播客另有文字稿。→ [Libby][Audible][AudibleNews][SpotifyLyrics]

5. **声景/睡眠产品把定时分层，并把渐弱做成体验。** Calm 的 Music timer 与 Scene timer 分开；Sleep Story 本身无独立定时，靠“Play sounds outside the app”控制故事结束后的背景声时长；支持锁屏后台、离线和 3–5 小时睡眠歌单。Endel 在设备端生成声景，输入天气、时间、心率、步频；Scenarios 预生成初/中/末三阶段。Portal 有 12K 动态自然影像、头动追踪空间音频、智能灯，可混入音乐/播客/有声书，支持 Sleep timer、离线和 Dynamic Type。Sleep Cycle 可设 10–90 分钟后淡出；加速度计模式可按入睡淡出或整夜播放，只有环境声可整夜。→ [CalmTimer][CalmOffline][Endel][Portal][PortalApp][SleepCycle]

6. **同类开源与包容性。** Mineradio-LX-Music 增加 29 种音乐电台模式、AI 控制、音效与多歌词动画（GPL-3.0，Folia 歌词代码为 AGPL-3.0）；Audiobookshelf 自托管听书/播客，支持跨设备进度、章节、倍速与书签。WCAG 2.2 要求自动音频超过 3 秒可停或独立调音量，自动运动超过 5 秒可暂停，交互触发动效可关闭；Libby 提供减少颜色/文字变化、减少动效/震动、弹窗时长、文本缩放；Radio Garden 页面内置 reduced-motion、高对比与焦点环。→ [MLX][ABS][WCAG1][WCAG2][WCAG3][LibbyA11y]

## 同步朗读：四条路线

1. **现成同步包：EPUB 3 Media Overlays/SMIL。** `<par>` 用 `<text src>` 绑定 `<audio clipBegin/clipEnd>`；`span` 等片段决定句/词粒度；省略 `<audio>` 可交给 TTS，`epub:type` 可跳过脚注/页码。→ [EPUB]
2. **真人音频强制对齐。** 文本+音频对齐成 `(charStart, charEnd, startMs, endMs)` 的 sidecar JSON。open-whispersync 用 aeneas 对 kepub span 生成数万片段，查表定位，长篇约耗 1 小时，不确定就不动作；Earmark 转写每个文件前 15 秒再匹配 Kindle 位置；ttu-whispersync 用 SRT/VTT，VBR 音频会漂移。→ [open-whispersync][Earmark][ttu]
3. **实时 TTS 高亮。** Android 用 `UtteranceProgressListener.onRangeStart`，iOS 用 `willSpeakRangeOfSpeechString`，Web 用 `SpeechSynthesisUtterance` 的 `boundary` 事件；引擎不提供时间信息时降级为句级/段落级。→ [AndroidTTS][AppleTTS][MDN]
4. **状态与产品层。** 音频时间与阅读定位符（CFI/charOffset）分开存；切换取最近锚点，点击句子 seek；低置信度提示并可回到章首。Audible Read & Listen 即此形态；Page Sync 用摄像头 OCR/文本匹配定位纸质页。→ [AudibleNews][Audible]

## 对 Glow Reading 电台与听书模块的 15 条可执行建议

1. **三条管线一套内核。** `live/onDemand/mix` 共用队列、历史、音量与错误处理；`canSeek/canPause/canRate/canMix` 能力位驱动 UI，直播默认无进度条。
2. **进入先给“继续听”。** 首屏“继续《X》12:34”和“正在直播/今日声景”，不自动外放，Enter/Space 可进入；状态机 `idle/loading/playing/paused/error/reconnecting`，新操作取消旧请求，启停 150–250ms 淡入淡出。
3. **不伪造 FM 调频。** 用“附近/情绪/节目”发现；调谐盘只映射上一台、下一台、扫描并 300ms 去抖；展示 `LIVE`、城市、真实 codec/bitrate；过滤 `lastcheckok=1 && ssl_error=0`，收藏存 `stationuuid`。
4. **直播与点播分控。** 非 HLS 直播只留直播、暂停、重连，不开放 seek；HLS 才提供时移/回听。点播给 ±15 秒、章节、0.6–3.0x，并按内容类型记倍速。
5. **定时器。** 预设 10/20/30/45/60/90 分钟加 5–120 分钟自定义并记住上次；增加“本章/本集结束”；暂停不取消，通知或锁屏可 +5 分钟。
6. **睡眠渐弱与双定时。** 结束前 2–5 分钟淡出，再降亮度/动效并停在静态封面；故事结束后环境声可按 10–90 分钟继续；保存“睡眠预设”（层音量、定时、亮度）。
7. **三层混音。** `voice/music/ambience` 三总线，预设“电台/朗读/专注/睡眠”；人声出现时音乐/环境自动 duck 8–12dB（80–150ms attack、300–600ms release），总线限幅；每个场景记住各层音量。
8. **歌词与节目单。** 点播音乐只用有授权的逐行歌词；直播用“正在播/刚播过/节目单”时间戳替代。支持译文、字号、对比度、全屏；手动滚动后暂停自动跟随。
9. **同步朗读先句级。** 有 EPUB 3 Media Overlays 直接读 SMIL；否则离线对齐生成 `time↔charOffset/CFI`，低置信度降段落；点击句子 seek，存 `(editionHash,audioId,time,offset)`。TTS 用系统 range/boundary 回调，缺失按句分段；预生成音频存词级时间戳，VBR 音频需警惕漂移。
10. **离线缓存。** 默认仅 Wi‑Fi、单队列；状态为排队/下载中/已下载/已过期/失败；key 含 `contentId+edition+bitrate+rightsExpiry`；到期/退登/换设备可清理；联网补全，离线回退本地。
11. **音质四档。** 自动/省流/标准/高质，显示实际 codec/bitrate；蜂窝默认标准、Wi‑Fi 高质；弱网连续失败两次再降档，5 秒内不反复跳；下载质量独立。
12. **视觉舞台三档。** 静态封面/轻动效/完整舞台，默认轻动效；仅播放且可见时驱动镜头与粒子；歌词和控制始终在视觉层之上；完整舞台需显式开启。
13. **低配降级。** 检测 `deviceMemory`、WebGL、省流量、低电量，失败回退静态封面；后台停粒子、歌词纹理、音频分析；长列表虚拟化；视觉失败不得阻断音频。
14. **后台与可访问性。** 移动端用 Media3 `MediaSessionService`/AVAudioSession，Web 用 Media Session API；处理音频焦点、来电、导航、锁屏、耳机、车机、断点恢复；控件可键盘操作、焦点可见、读屏命名，支持减少动效、动态字号、≥24px 热点，默认不自动外放。
15. **版权合规。** 只接白名单/可嵌入电台、已授权曲库、公版 LibriVox；LibriVox API 每请求不超过 500 条、请求间留数秒、增量用 `since`；离线遵守到期/地域/设备限制；不绕过 DRM、不下载商业平台音频；复用 Mineradio 代码核对 GPL/AGPL 与品牌限制；Spotify SDK 商业项目需事先书面批准。

## Contradictions

- **Mineradio 状态：** 仓库 README 与 issue #483 称长期停更，官网 FAQ 仍写“持续更新中”；以仓库公告为主。
- **Mineradio 许可元数据：** README、LICENSE、package.json 声明 GPL-3.0，GitHub API 显示 `Other/NOASSERTION`；复用前需核对 LICENSE/NOTICE 与第三方代码。
- **Calm：** Sleep Story 本身无独立定时，Scene timer 控制故事结束后的背景声；不是所有内容共用同一个定时器。
- **Audible 命名：** “Whispersync for Voice”现更名“Read & Listen”，是同一能力的更名，不是两套技术。

## Missing evidence

- Amazon Whispersync/Read & Listen、Audible、Spotify 的底层对齐算法、精确淡出时长与后台策略未公开；本报告未做逆向或实测。
- Portal 的 Sleep timer 渐弱曲线、Calm 的无障碍合规声明未查到明确数值/版本。
- 未实测各端后台播放、音频焦点与离线到期行为；低配阈值需真机基准后再定。
- `source_check` 受配额限制未返回结果；以上事实由直接读取官方页面/仓库原文核验，不等于独立二次验证。

## Sources

### 保留（官方/原始仓库）

- Mineradio：<https://github.com/XxHuberrr/Mineradio-paused>；<https://github.com/XxHuberrr/Mineradio-paused/blob/main/CHANGELOG.md>；<https://github.com/XxHuberrr/Mineradio-paused/blob/main/docs/LOW_SPEC_OPTIMIZATION_DOCTRINE.md>；<https://github.com/XxHuberrr/Mineradio-paused/blob/main/docs/DESKTOP_LYRICS_VISUAL.md>；<https://github.com/XxHuberrr/Mineradio-paused/issues/483>；<https://mineradio.cn/>
- 电台：<https://www.bbc.co.uk/sounds/help/>；<https://www.bbc.co.uk/sounds/help/questions/features/sleep-timer>；<https://www.bbc.co.uk/sounds/help/questions/features/playback-speed>；<https://www.bbc.co.uk/sounds/help/questions/features/hd-sound>；<https://www.bbc.co.uk/sounds/help/questions/downloading/download-quality>；<https://www.bbc.co.uk/sounds/help/questions/downloading/app-download>；<https://ntslive.freshdesk.com/support/solutions/articles/77000569504-infinite-mixtapes>；<https://ntslive.freshdesk.com/support/solutions/articles/77000570052-live-and-archive-tracklists>；<https://radio.garden/>；<https://api.radio-browser.info/>；<https://de1.api.radio-browser.info/>
- 听书：<https://help.libbyapp.com/en-us/6049.htm>；<https://help.libbyapp.com/en-us/6022.htm>；<https://help.libbyapp.com/en-us/6243.htm>；<https://help.libbyapp.com/en-us/6056.htm>；<https://help.libbyapp.com/en-us/6205.htm>；<https://www.audible.com/ep/read-listen>；<https://www.audible.com/help/article/use-timer>；<https://www.audible.com/about/newsroom/audible-launches-immersion-reading-for-deeper-engagement-with-books>；<https://librivox.org/pages/about-librivox/>；<https://librivox.org/2026/09/16/librivox-api-update/>
- Spotify：<https://support.spotify.com/us/article/audio-quality/>；<https://support.spotify.com/us/article/offline-listening/>；<https://support.spotify.com/us/article/lyrics/>；<https://support.spotify.com/us/article/now-playing/>；<https://newsroom.spotify.com/2025-09-10/lossless-listening-arrives-on-spotify-premium-with-a-richer-more-detailed-listening-experience/>；<https://developer.spotify.com/documentation/web-playback-sdk>
- 声景/睡眠：<https://support.calm.com/hc/en-us/articles/115002582908-How-to-Use-the-Calm-App-to-Fall-Asleep-Sleep-Timers-Playlists>；<https://support.calm.com/hc/en-us/articles/115002474187-How-to-Download-Content-Use-the-Calm-App-Offline>；<https://endel.io/>；<https://www.portal.app/>；<https://www.portal.app/experience>；<https://apps.apple.com/us/app/portal-escape-into-nature/id1436994560>；<https://support.sleepcycle.com/hc/en-us/articles/206705129-How-to-enable-and-use-Sleep-Aid>
- 同步朗读/标准：<https://www.w3.org/TR/epub-33/#sec-media-overlays>；<https://github.com/jstriblet/open-whispersync>；<https://github.com/ForsythsGambit/Earmark>；<https://github.com/Renji-XD/ttu-whispersync>；<https://developer.android.com/reference/android/speech/tts/UtteranceProgressListener>；<https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeakrangeofspeechstring:utterance:)>；<https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisUtterance/boundary_event>
- 平台/无障碍：<https://developer.android.com/media/media3/session/background-playback>；<https://developer.mozilla.org/en-US/docs/Web/API/Media_Session_API>；<https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html>；<https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html>；<https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html>
- 开源同类：<https://github.com/ww085213/Mineradio-LX-Music>；<https://github.com/advplyr/audiobookshelf>

### Rejected/deprioritized

- toprepo.dev、winget.rocks、AUR 页面：第三方仓库摘要，已用 GitHub 原始仓库替代。
- NoteBurner、Headphonesty 等 Spotify 音质文章：二手/SEO 内容，已用 Spotify 官方音频质量页与 Newsroom 替代。
- Wikipedia《Radio Garden》：仅作背景，不用于核心产品结论。
- Wakemeuper、Sekin、NarratorFirst 等 Audible 定时器教程：非官方；已用 Audible 官方 Use timer 页与 Read & Listen 页替代。
- 第三方 Calm 帮助摘要：已通过 Calm 官方帮助中心公开 API 读取原文。

## Next steps

1. 用一本 Gutenberg EPUB 3 + LibriVox 公版有声书做原型：比较“现成 Media Overlays”与“句级强制对齐”的覆盖率、存储、对齐耗时和漂移。
2. 在 iOS/Android 真机验证后台播放、音频焦点、锁屏跳过、离线到期和低配自动降级；同时完成内容源与 Mineradio 代码复用的法务核对。
