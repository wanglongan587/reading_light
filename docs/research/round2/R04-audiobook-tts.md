# R04 · 听书 / 朗读（TTS）体验与工程（第二轮增量）

> 检索时间：2026-12（本次会话）。本报告只写**第一轮 `03-radio-audiobook-ux.md` / `04-reader-engineering.md` / `README.md` 未覆盖或需要更新**的部分：标准原文细节、foliate-js 一手实现、2026 年引擎与许可证现状、与 `crates/core/src/tts.rs` 等现有代码的逐条差距。
> 证据类型标注：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**；无法核实的一律写「待核实」。

## 摘要（可执行结论）

1. **不要等 EPUB 3 Media Overlays 的生态**：EPUB 3.3（2025-03-27 W3C Recommendation）把 MO 定义得很完整，foliate-js 也已实现 SMIL 播放，但 **epub.js 只有 manifest 层的只读访问**、**Readium Web 的 MO 仍挂在 Guided Navigation Epic 下未落地**。结论：MO 作为「有则用之」的快路径（自己解析 SMIL，60 行量级），主路径必须是**自建句级时间轴**。
2. **句级高亮的可靠做法是「合成时拿边界事件」，不是「事后对齐」**：edge-tts 的 `WordBoundary/SentenceBoundary`（100ns tick）、foliate-js 的 `Intl.Segmenter + SSML <mark>` 都证明「引擎回传时间点」是成本最低的路线；**没有边界事件时退化为「按句合成 + 句内按时长比例插值」，再不行降级到段落级**——不要伪造逐词高亮。
3. **默认离线引擎建议改为进程内 Kokoro v1.1-zh（sherpa-onnx Rust crate，Apache-2.0）**：现有「Windows 起 PowerShell 调 SAPI / macOS `say` / Linux espeak-ng」是**每段一次进程派生**，无音色选择、无时间戳、跨段有可闻停顿；sherpa-onnx 提供 `OfflineTts` Rust API、24 kHz、103 说话人（55 女 + 45 男中文）、模型包约 310 MB（v1.0）/ 提供 int8 量化版。
4. **许可证红线要写进代码注释与设置页**：ChatTTS（代码 AGPLv3+ / 模型 CC BY-NC 4.0）、Fish Speech（Fish Audio Community License，年收入 50 万美元阈值 + 禁止 Hosted Service）、IndexTTS2（bilibili 自有许可）、Piper `zh_CN-huayan`（数据集 License: Unknown）、edge-tts（未获授权的逆向接口）**都不应作为默认或内置引擎**。
5. **合规产品化**：Google Play Books 官方帮助页明确「**出版商决定是否开放 Read Aloud**」——微光应把「本书是否允许朗读 / 是否允许把正文发给云端」做成**每本书的显式开关 + 首次外发确认**，并把 LibriVox（全部录音进入公有领域）作为唯一可直接分发的音频源。

---

## 关键发现

### A. 同步高亮技术与标准

**A1. EPUB 3.3 Media Overlays 的规范细节足以直接实现，不需要再查二手资料。** 来源：<https://www.w3.org/TR/epub-33/#sec-media-overlays>（EPUB 3.3 在 `epub-tts-10` 的参考文献中被标注为 *W3C Recommendation, 27 March 2025*，见 <https://www.w3.org/TR/epub-tts-10/#references>）。[官方文档｜高]
- `par` 内 `text@src`（可带 `#fragment` 指向元素）+ `audio@src` + 可选 `clipBegin` / `clipEnd`（SMIL clock value）。
- **「`par` 省略 `audio` 元素时，其 `text` 指向的文本可由阅读系统用 TTS 渲染」**——这是「MO 骨架 + TTS 合成」的合法组合。
- 粒度：规范明说越细的粒度同步/检索越好，但 overlay 文件越大；可用不依赖元素的 fragment 方案做到更细。
- 跳过/逃逸：`epub:type` 为 `footnote` / `endnote` / `pagebreak` 时阅读系统应提供「可跳过」选项；`table` / `list` 等嵌套结构提供「逃逸」。
- 高亮样式：`media:active-class`、`media:playback-active-class`（包级 meta，各恰好一个 CSS 类名）；`media:duration`（**明确排除语音合成时长**）；`media:narrator`。
- 关联：被 MO 引用的内容文档，其 manifest `item` 必须带 `media-overlay` 属性。

**A2. EPUB 3 TTS 增强（SSML / PLS / CSS Speech）已降级为 W3C Group Note（2025-08-28），规范自陈「阅读系统支持尚未成熟」。** 来源：<https://www.w3.org/TR/epub-tts-10/>。[官方文档｜高]
- `ssml:ph`（命名空间 `https://www.w3.org/2001/10/synthesis`）用于**多音字/异读词**，`ssml:alphabet` 沿文档树继承；空值或无文本后代的属性必须被忽略。
- 发音词典：`<link rel="pronunciation" type="application/pls+xml" hreflang="…">`（PLS 1.0）。
- 规范原文：「reading systems that support TTS **SHOULD** support SSML attributes, pronunciation lexicons and CSS Speech」。→ 微光可以把 `ssml:ph` / PLS 当作**可选增强**（能显著改善中文多音字），但不能假设书里普遍存在。

**A3. foliate-js 已实现 MO 播放，可直接对照移植（约 100 行）。** 来源：<https://raw.githubusercontent.com/johnfactotum/foliate-js/main/epub.js>（`class MediaOverlay`）。[一手源码｜高]
- 解析：`$$$(doc,'par')` → `{text, begin, end}`，**按相同 `audio@src` 合并成数组**（一个音频文件对应多个文本片段）。
- 播放：`new Audio(blobURL)` + `timeupdate`；`while (items[i+1].begin <= t) i++`，索引变化即派发 `highlight`；`t > item.end` 时 `unhighlight`，到片段末尾自动切下一个音频。
- 控制：`start(sectionIndex, filter)`、`pause/resume/stop`、`prev/next`、`setVolume`、`setRate`；`#state==='paused'` 时先高亮再 seek 到 `item.begin`（**暂停态仍要能显示当前句**）。
- 作者在 Discussion #117 中确认「基本支持」，入口是 `<foliate-view>.startMediaOverlay()` 与 `book.mediaOverlay`：<https://github.com/johnfactotum/foliate-js/discussions/117>。[一手源码｜中]

**A4. foliate-js 的 `tts.js` 给出「无 MO 也能句/词级高亮」的成熟范式：DOM → SSML + `<mark>` → 引擎回传 mark 名 → 反查 Range 高亮。** 来源：<https://raw.githubusercontent.com/johnfactotum/foliate-js/main/tts.js>。[一手源码｜高]
- 分块：按 `blockTags`（`p/li/blockquote/h1-h6/td/tr/figcaption…`）用 TreeWalker 切出**块级 Range**，空 Range 丢弃。
- 切分：`new Intl.Segmenter(lang, {granularity:'word'|'sentence'})`，`isWordLike` 过滤标点；**同一段文本在原文档和克隆片段上各跑一次**以同时得到「可高亮 Range」和「可插 mark 的片段」。
- 标记：插入 `<foliate-mark data-name="N">`，序列化成 SSML `<mark name="N">`；`lang`/`xml:lang` 递归继承，`em/strong → <emphasis>`，`br → <break>`，`ssml:ph → <phoneme>`。
- 状态：`ListIterator` 支持 `first/prev/next/find`（惰性向后拉取，避免一次性遍历全书）；`from(range)` 定位到「第一个起点 ≥ 目标 Range」的 mark；`setMark(name)` 触发 `highlight(range.cloneRange())`。
- **可迁移结论**：即使引擎只给「块内第 k 个词」的时间戳，只要 mark 序号与 Range 一一对应就能高亮；**微光当前 `tts_highlight(text)` 走的是「文本回传 + WebView 查找」，等价于丢弃了全部偏移信息**（见差距章节）。

**A5. epub.js 与 Readium Web 都不能指望。** [一手源码｜高]
- epub.js：issue #1043 中 foliate 作者指出「只有对 `book.packaging.manifest` 与 `media_active_class` 的非常基础的访问」（2020-03-09）：<https://github.com/futurepress/epub.js/issues/1043>。当前锁定的 `epubjs 0.3.93` 不提供 MO 播放。
- Readium Web：issue #1「Support for Media Overlays」仍为 Epic，方案是并入 Guided Navigation：<https://github.com/readium/web/issues/1>；Swift 工具包 3.8.0 release note 才「Add Guided Navigation」：<https://github.com/readium/swift-toolkit/releases>。

**A6. 引擎边界事件是可用的时间轴来源（但各有代价）。** [官方文档/一手源码｜中高]
- Web Speech API `boundary` 事件：MDN 标注 **Limited availability（非 Baseline）**，Firefox/Chrome 行为不一致：<https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisUtterance/boundary_event>。
- WebView2 里 `speechSynthesis.getVoices()` 有已知缺陷：UWP 宿主返回 0 个语音（<https://github.com/MicrosoftEdge/WebView2Feedback/issues/3155>），且**取不到 Natural 神经语音**（<https://github.com/MicrosoftEdge/WebView2Feedback/issues/2660>）。→ **不要把 WebView2 的 Web Speech 当主路径**。
- edge-tts（Python）默认 `boundary="SentenceBoundary"`，可切 `WordBoundary`，`offset/duration` 单位为 100ns tick，`SubMaker` 生成 SRT：<https://github.com/rany2/edge-tts/blob/master/src/edge_tts/submaker.py>、<https://github.com/rany2/edge-tts>。**技术上完美，许可证不可用**（见 D2）。

### B. TTS 引擎（2026 现状）

**B1. Kokoro v1.1-zh 是目前最适合「默认离线中文」的开放权重模型。** [官方文档｜高]
- 模型卡：<https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh> — 82M 参数（StyleTTS2 + ISTFTNet，decoder-only，无扩散），**Apache-2.0**；v1.1-zh 发布于 **2025-02-26**，训练数据 >100 小时，含 **100 名中文说话人**（数据由龙猫数据 LongMaoData 授权提供）+ 3 小时英文；模型 SHA256 `b1d8410f…`；作者明说「不是对 v1.0 的严格升级（删掉了许多声音）」。
- sherpa-onnx 打包：`kokoro-multi-lang-v1_1` = **103 说话人（af×2、bf×1、zf×55、zm×45），采样率固定 24000 Hz**，另有 int8 量化包；v1.0 包为 53 说话人、`model.onnx` 310 MB + `voices.bin` 26 MB + `lexicon-us-en.txt` 5.6 MB + `lexicon-zh.txt` 2.3 MB + `espeak-ng-data` + 数字/日期/电话 FST 规则：<https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html>、<https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html>。
- 中文场景需挂 `--tts-rule-fsts=number-zh.fst,date-zh.fst,phone-zh.fst` 才能读对数字/日期/电话（文档示例可见）。
- Rust 侧：crates.io `sherpa-onnx` **2.0.4（2026-12-09 发布，Apache-2.0，默认 feature `static` 静态链接 onnxruntime，累计下载约 116 万）**：<https://crates.io/api/v1/crates/sherpa-onnx>；Rust TTS 示例见上面 v1_1 页面（含 `OfflineTts::create` / `generate_with_config(text, &gen_config, callback)`，callback 可用于**流式取样与进度**）。

**B2. 许可证矩阵（决定哪些能内置）。**

| 引擎 | 许可 | 商用/内置结论 | 来源 |
|---|---|---|---|
| Kokoro-82M / v1.1-zh | Apache-2.0 | ✅ 可内置、可再分发 | <https://huggingface.co/hexgrad/Kokoro-82M>、<https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh> |
| sherpa-onnx（含 Rust crate） | Apache-2.0 | ✅ | <https://crates.io/api/v1/crates/sherpa-onnx> |
| MeloTTS | MIT | ✅ 可选（需自备 Python 推理，桌面端成本高） | <https://raw.githubusercontent.com/myshell-ai/MeloTTS/main/LICENSE> |
| CosyVoice | Apache-2.0 | ✅ 但体积/算力需求高，不适合桌面默认 | <https://raw.githubusercontent.com/FunAudioLLM/CosyVoice/main/LICENSE> |
| ChatTTS | 代码 AGPLv3+；模型 CC BY-NC 4.0 | ❌ 禁止商用、且 AGPL 传染 | <https://raw.githubusercontent.com/2noise/ChatTTS/main/README.md>、<https://raw.githubusercontent.com/2noise/ChatTTS/main/LICENSE> |
| Fish Speech | Fish Audio Community License v1.0（2026-10-13） | ⚠️ 年收入 <50 万美元可商用；**任何 Hosted Service 需单独授权**；须展示「Built with Fish Audio」 | <https://raw.githubusercontent.com/fishaudio/fish-speech/main/LICENSE> |
| IndexTTS2 | bilibili Model Use License（自定义） | ⚠️ 非 OSI；MAU>1 亿或年收入>10 亿人民币需单独授权；禁止用于改进其他 AI 模型 | <https://raw.githubusercontent.com/index-tts/index-tts/main/LICENSE> |
| Piper `zh_CN-huayan-medium` | 模型卡 Dataset License: **Unknown** | ❌ 中文默认不可用（63.2 MB / 22.05 kHz，且许可不明） | <https://huggingface.co/rhasspy/piper-voices/blob/main/zh/zh_CN/huayan/medium/MODEL_CARD> |
| edge-tts（rany2） | 无授权的 Edge Read Aloud 逆向接口 | ❌ 不进产品 | 见 D2 |

**B3. 中文离线备选：sherpa-onnx 的 vits/matcha 中文模型可用但音色少。** `vits-piper-zh_CN-chaowen-medium`、`vits-piper-zh_CN-xiao_ya-medium`、`matcha-icefall-zh-baker`（仅中文）：<https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese/index.html>。[官方文档｜中]（音质未实测，**待核实**；`baker` 数据集为非商用许可，**待核实**其再分发条款。）

**B4. 云端价格（仅列可核实项）。**
- ElevenLabs 官方 API 定价页：v4 / v3 / Multilingual v2 = **$0.08 / 1K 字符**；v4 Turbo / Flash / v3 Conversational = **$0.04 / 1K 字符**；官网折算约 $0.08/分钟：<https://elevenlabs.io/pricing/api>、<https://elevenlabs.io/text-to-speech-api>。[官方文档｜高]（抓取时间 2026-12）
- Azure Speech：官方定价页为动态渲染，**本次未取到原文**；多家二手汇总称 Neural $15 / 1M 字符、Neural HD $22、F0 免费 50 万字符/月（2026-10~12 核对）：<https://azure.microsoft.com/en-us/pricing/details/speech/>（官方）、<https://voiceapicost.com/pricing/azure>（二手）。[评测/二手｜中] → **精确价格待核实**。
- OpenAI TTS、豆包/火山、讯飞：**本次未取到官方价格原文，待核实**（`https://openai.com/api/pricing/` 抓取结果为营销页；火山文档页 <https://www.volcengine.com/docs/6561/79820> 只给出 HTTP 接口 `https://openspeech.bytedance.com/api/v1/tts`、Bearer;token 鉴权、base64 音频返回）。

**B5. 系统语音的工程现实。** 现有实现（`crates/core/src/tts.rs`）在 Windows 用 PowerShell `System.Speech.Synthesis.SpeechSynthesizer` 写 WAV、macOS `say -r wpm` + `afconvert`、Linux `espeak-ng -s wpm -w`。[一手源码｜高] 代价：**每段一次进程派生**、无音色枚举、无时间戳、SAPI `Rate` 只有 −10…+10 的整数档（当前映射 `(rate-1)*6` 截断到 ±6，偏保守）。社区测量称 Microsoft Local Voices 相邻 utterance 平均间隔约 1100 ms（<https://www.seabreezecomputers.com/ttsplayer/>，[社区反馈｜低]，未复核）。

### C. 产品拆解（只写第一轮没有的）

**C1. Google Play Books：朗读是「权利门控 + 系统 TTS + 可选云端自然音色」三段式。** 来源：<https://support.google.com/googleplay/answer/11938821?co=GENIE.Platform%3DAndroid&hl=en>。[官方文档｜高]
- Read Aloud **仅在移动 App**，且必须处于 flowing text（流式文本）模式。
- 「**Not all books have this option. Publishers choose whether Read Aloud is available for their books.**」→ 出版方决定是否开放朗读，这是最直接的合规参照。
- 「More natural reading voice」**必须联网**；离线需关闭该开关回落到系统 TTS。音色/语速取自系统「无障碍 → 文字转语音输出」的默认引擎与语速。
- 社区反馈：切换「自然音色」后听感变化不明显/变成读得更快（<https://support.google.com/googleplay/thread/255943141>，[社区反馈｜低]）。

**C2. 微信听书 / 微信读书的「文稿」= 卡拉 OK 式逐句高亮 + 点击文字跳转。** [社区反馈｜中]
- 微信听书：播放页左下「文稿」切换为边听边看，**当前朗读内容以红色文字高亮**，点击文稿任意位置可从该处播放：<https://jingyan.baidu.com/article/ca00d56c4b14b7a89febcf5c.html>；日文博客描述「AI 文稿」为卡拉 OK 式跟随：<https://mandarinnote.com/archives/29965>。
- 微信读书 AI 听书：支持**息屏后台播放、多音色切换、语速调节**（2026-11-18 用户长文）：<https://yunzhi.dev/post/poyeipr94u9ud>。

**C3. 中文用户对 AI 朗读的真实评价：跨过了「听得下去」，但死在「没有起伏」和「多音字」。** [社区反馈｜中]
- 煎蛋鱼塘（2024-12-12）：「AI 语音刚开始惊艳，时间长了…节奏和声调不变化，冰冷的让人害怕」；「多音字处理蛋疼，『不同行业』读成『不同形业』」；「Edge 朗读音色多，但**不能记住进度**」：<https://jandan.net/forum/topic/2092>。
- 什么值得买（2026-09-26）：小红书高赞「感觉真人讲书没有智能朗读体验好」（115 赞）——AI 朗读在免费用户群已越过可用线；同时存在「时长税」争议：<https://post.smzdm.com/p/a5rol80x/>。
- 什么值得买（2026-06-22）：微信读书 AI 朗读「断句准确、语速平稳」，但文学性强的作品「缺乏情绪起伏」；称其基于腾讯云 TTS 并支持 emotion 参数（**二手转述，待核实**）：<https://post.smzdm.com/p/a82rpll7/>。

**C4. 反面教训：本地书被上传。** 论坛反馈微信读书「本地导入的图书必须同步云端」，并引用其隐私政策 1.2.8 条：<https://www.readfree.net/bbs/thread-5974405-1-1.html>。[社区反馈｜中] → 对「本地优先」的微光是差异化卖点：**朗读默认不出本机**。

### D. 合规与隐私

**D1. LibriVox 录音全部进入公有领域，可自由使用。** 「LibriVox donates its recordings to the public domain… you may use it for whatever purpose you wish」：<https://librivox.org/pages/about-librivox/>。[官方文档｜高]

**D2. edge-tts 不能进产品。** Microsoft Q&A（learn.microsoft.com 官方论坛）答复要点：没有 Microsoft 文档授权自动化调用 Edge Read Aloud 用于商业/变现场景，微软人员建议改用 Azure AI Speech，且该接口曾因访问方式变更而无预警失效：<https://learn.microsoft.com/en-us/answers/questions/6102333/is-microsoft-edge-tts-permitted-for-commercial-use-in-monetized-videos>、<https://learn.microsoft.com/en-us/answers/questions/6053926/where-can-i-obtain-written-licensing-clarification-for-prerecorded-azure-ai-speech-audio>。[社区反馈（官方论坛答复）｜中] → 结论：**不内置、不默认、不作为「免费云端」选项**。

**D3. 云端 TTS = 正文外发。** 现有代码把整段正文放进 `POST /audio/speech` 的 `input` 字段（`crates/core/src/tts.rs` `OpenAiCompatibleTtsProvider::synthesize`）。[一手源码｜高] 由此产生的隐私含义（服务商侧留存/训练）是**推断**，各服务商的数据留存条款**本次未逐条核实（待核实）**。产品上必须：默认离线、云端需显式开启并二次确认、显示「本段将外发」的范围。

**D4. 「已购 EPUB 能否朗读」没有统一答案。** 参照点：Google Play Books 由出版方逐本决定（C1）；EPUB 3.3 提供 `dc:rights` 元数据但语义自由；中国《著作权法》合理使用条款与平台用户协议**本次未取到权威原文，待核实**。**产品立场（推断）**：朗读是「个人在自有设备上对自有文件的技术处理」，不提供音频导出/分享/公开播放，不做朗读音频缓存的跨设备同步，不绕过 DRM。

---

## 可直接落地的规格建议

### 1. 引擎组合（默认离线 + 可选云端）

| 轨道 | 引擎 | 触发条件 | 备注 |
|---|---|---|---|
| L0 默认离线（神经） | **Kokoro v1.1-zh via sherpa-onnx（Rust crate 2.0.4，static）** | 用户首次开启听书且模型已下载 | 24 kHz；`sid` 3–57 女声 / 58–102 男声；挂 `number-zh/date-zh/phone-zh` FST |
| L0 兜底离线（系统） | Windows SAPI / macOS `say` / espeak-ng | 模型未下载、内存不足、用户选「系统语音」 | 保持现有实现，但**改进程内**（见 §5） |
| L1 可选云端 | OpenAI 兼容 `/audio/speech`（用户 BYOK 或本地 Kokoro-FastAPI / sherpa-onnx HTTP） | 用户显式开启 + 首次外发确认 | 现有 `TtsRuntimeConfig` 已支持 |
| L2 可选云端（高质量） | Azure Speech / ElevenLabs（BYOK） | 用户自备密钥 | ElevenLabs 官方价 $0.08 或 $0.04 / 1K 字符 |
| ❌ 永不内置 | edge-tts、ChatTTS、Fish Speech、IndexTTS2、Piper huayan | — | 许可证/授权原因见 B2、D2 |

模型体积与安装：v1.0 包 `model.onnx` 310 MB + `voices.bin` 26 MB（v1.1 另有 int8 包，**体积待核实**）。建议**按需下载**（设置 → 听书语音 → 下载离线语音，约 340 MB），不随安装包分发；下载前显示体积与许可（Apache-2.0）。

### 2. 段落与时间轴数据结构（替换现有 `TtsSegment`）

```rust
// crates/core/src/book_context.rs —— 建议形态（推断设计）
pub struct TtsSegment {
    pub chapter_index: usize,
    pub chapter_title: String,
    pub text: String,              // 送入引擎的规范化文本
    pub anchor: TextAnchor,        // 定位用，不再靠文本回查
    pub sentences: Vec<SentenceSpan>,
}
pub struct TextAnchor {            // 与 LocatorV2 兼容
    pub href: String,              // spine href
    pub block_index: u32,          // 章内第几个块级元素
    pub char_start: u32,           // 块内 UTF-16 偏移（与 DOM 对齐）
    pub char_end: u32,
}
pub struct SentenceSpan {
    pub char_start: u32, pub char_end: u32,
    pub start_ms: Option<u32>, pub end_ms: Option<u32>, // 合成后回填
    pub confidence: f32,           // <0.6 时高亮降级为段落
}
```

时间轴来源优先级（**逐级降级，绝不伪造**）：
1. EPUB 3 MO（SMIL `par` + `clipBegin/clipEnd`）→ 直接用；
2. 引擎边界事件（sherpa-onnx 侧无 mark 回调时走 3）；
3. **逐句合成**：把段拆成句分别合成，句时长 = 采样数 / 采样率，句间按 §4 停顿拼接 → 句级时间轴天然精确；
4. 句内词级：**不做**（只显示句级高亮），除非引擎给词边界；
5. 置信度 < 0.6（如句数与音频时长严重不符）→ 降级为段落高亮并在 UI 标「未逐句对齐」。

### 3. 中文分句规则（替换 `split_into_tts_chunks`）

现有实现把 `.` `;` 当句末、40 字起切、200 字硬切，会切断 `3.14`、`Dr.`、`U.S.`、`……`、`。」` 等。建议规则表：

| 规则 | 现有 | 建议 |
|---|---|---|
| 句末标点 | `。！？；.!?;` | `。！？；…` + 英文 `.!?` **仅当**后跟空白/结束且前一 token 不是缩写/小数 |
| 缩写白名单 | 无 | `Mr. Mrs. Dr. Prof. St. vs. etc. e.g. i.e. U.S. U.K. No.`（后接大写或数字不切） |
| 小数/编号 | 无 | `digit . digit` 不切；`第3.2节` 不切 |
| 闭合引号/括号 | 无 | 句末标点后允许吸收 `”’」』）)》` 再切 |
| 省略号 | 无 | `……`/`…` 视为**软停顿**，不单独成句 |
| 软停顿 | `，,：:、` | `，、：；—…` 及全角空格 |
| 最小句长 | 40 字才允许句末切 | **12 字**（中文）合并过短句，避免「好。」单独成段 |
| 目标句长 | 40–200 字 | **15–60 字/句**（合成单元），段级 120–260 字（缓存/预取单元） |
| 诗词/歌词 | 按 `<p>` 切 | 保留行结构：`<br>` 或独立 `<p>` 视为**强制句界**，行间加长停顿 |
| 脚注/页码 | 未处理 | 跳过 `epub:type=footnote/pagebreak`、`sup`、`rt/rp`；MO 的 skippability 语义同源 |
| 规范化 | 仅 trim | NFKC 数字/全半角统一；去掉零宽字符；`—` 保留（朗读为停顿） |

### 4. 朗读 UX 参数表（可直接写进 DESIGN §8 第 17/18 项）

| 项 | 建议值 |
|---|---|
| 语速 | 0.5–2.0，步进 0.05；默认 1.0；按书记忆 |
| 音调 | 离线 Kokoro 不支持（**待核实**是否可调）；云端可选 ±10% |
| 音色 | 离线：女 3–57 / 男 58–102 中挑 4–6 个做 UI（试听 3 秒样例）；云端按 provider 枚举 |
| 句间停顿 | 350 ms（句） / 700 ms（段） / 1200 ms（章）；可在「呼吸感」三档间选（紧凑/自然/舒缓 = ×0.7/×1/×1.5） |
| 预取 | 始终保持**后 2 段**已合成；首段合成失败不阻塞 UI 显示 |
| 重试 | 单段最多 3 次，退避 400 ms / 1.2 s / 3 s；**失败只跳过该段**并提示「跳过一段」，不终止整书（现状相反） |
| 睡眠定时 | 10/20/30/45/60/90 分钟 + 自定义 5–120 + 「本章结束」；暂停不取消 |
| 睡前渐弱 | 结束前 60 s 线性降音量到 0，同时降背景声景；到点停播并熄灯 |
| Ducking | 人声出现时声景降 **−10 dB**；attack 120 ms、release 400 ms；人声停 1.5 s 后恢复 |
| 高亮 | 句级底色（`accent` 12–18% 不透明度）+ 当前句左侧 2px 细线；**不改变字体/字号/布局**；停止时清除临时高亮，永久墨痕保留 |
| 跟随滚动 | 句离开视口 1/3 时平滑滚动；手动滚动后暂停自动跟随 4 s |
| 点击句子 | 立即 seek 到该句（`char_start` → 段内句索引）并继续播放 |
| 无障碍 | 高亮不作为唯一状态提示（另有播放/暂停文案）；**朗读期间不向 ARIA live region 逐句推送**（会与语音冲突），仅在状态变化时 polite 播报；键盘：空格播放/暂停、`[`/`]` 上下段、`←/→` ±15 s |
| 减少动态 | 关闭平滑滚动与淡入淡出，仅保留高亮切换 |

### 5. 缓存与播放管线

```
tts_cache/
  manifest.json          # 段索引：key → {book_hash, anchor, sentences[], duration_ms, engine, created_at, last_used, bytes}
  v1/{sha256}.mp3|wav    # 音频
```

- **key = sha256(engine_id + engine_version + model + voice/sid + rate + 规范化文本 + 采样率)**。现有 key 已含 model/voice/rate/text，但**缺 engine/version**（升级模型后旧缓存会被误命中）。[一手源码观察]
- 上限：**默认 512 MB 或 2000 段**，LRU 淘汰；「清缓存」按钮保留（现有 `clear_cache`）。
- 元数据：缓存命中时同时返回句时间轴（存 manifest），避免重算。
- 播放：保留 rodio `Sink`，但改为**预取队列**（后 2 段已解码待播），避免「播完一段才合成下一段」造成的网络往返静音（现状）。合成在独立线程（现有 `glow-tts` 线程），解码也在该线程，避免阻塞 UI。
- Windows 系统语音：**改用进程内 SAPI/WinRT**（或直接让 L0 Kokoro 覆盖），避免每段 `powershell` 派生；至少应缓存进程或批量合成（一次合成多段）。

### 6. 点击句子跳转与位置延续（与阅读器对齐）

- 听书位置存 `(book_hash, segment_key, sentence_index, offset_ms)`，与阅读 CFI **分开存**；切回阅读时取最近锚点（`TextAnchor` → CFI），听书时取当前 CFI → 最近 `block_index`。
- 桥接：`tts_highlight` 目前只传 `text`；**在不改 `BRIDGE_PROTOCOL_VERSION = 1` 的前提下**，可在 WebView 侧用「文本 + 块序号」重建 Range；长期建议升版传 `char_start/char_end`。当前阶段最小改动：Rust 侧同时给出 `block_index`（该段在章内第几个块），WebView 用 TreeWalker 取第 N 个块再在其内按规范化文本匹配——**失败则降级为整块高亮**。

### 7. Rust 侧 Kokoro 接入骨架（sherpa-onnx）

```rust
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig,
                 OfflineTtsKokoroModelConfig, OfflineTtsModelConfig};

let cfg = OfflineTtsConfig {
    model: OfflineTtsModelConfig {
        kokoro: OfflineTtsKokoroModelConfig {
            model: Some(dir.join("model.onnx").into()),
            voices: Some(dir.join("voices.bin").into()),
            tokens: Some(dir.join("tokens.txt").into()),
            data_dir: Some(dir.join("espeak-ng-data").into()),
            lexicon: Some("…/lexicon-us-en.txt,…/lexicon-zh.txt".into()),
            ..Default::default()
        },
        num_threads: 2, debug: false, ..Default::default()
    },
    ..Default::default()
};
let tts = OfflineTts::create(&cfg)?;         // 24_000 Hz, 103 speakers
let audio = tts.generate_with_config(text, &GenerationConfig { sid, speed, ..Default::default() }, None)?;
// audio.samples: Vec<f32>, audio.sample_rate → 直接喂 rodio::buffer::SamplesBuffer
```
（API 形状来自 <https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html> 的 Rust 示例；crate 版本与许可来自 crates.io API。**编译体积/Windows 静态链接可行性待实测**。）

---

## 与现有实现的差距

| # | 现状（代码路径） | 差距 | 建议 |
|---|---|---|---|
| 1 | `crates/core/src/book_context.rs::split_into_tts_chunks`（`。！？；.!?;` + 40/200 字阈值） | 小数、缩写、省略号、闭合引号、诗词行、脚注均未处理 | 按 §3 规则表重写；单测覆盖 `3.14 / Dr. / U.S. / …… / 他说：「好。」 / 诗行` |
| 2 | `TtsSegment { chapter_index, chapter_title, text }` | **无字符偏移/CFI/句列表**，高亮只能靠 `tts_highlight(text, chapter?)` 文本回查（`crates/core/src/bridge.rs` 冻结协议） | 引入 `TextAnchor` + `SentenceSpan`；不改协议先加 `block_index` |
| 3 | `crates/desktop/src/tts.rs` 工作循环 | **播完一段才合成下一段**（`sink.empty()` 后才 `synthesize_with_config`）→ 段间有网络/合成静音 | 后 2 段预取队列 |
| 4 | 同上，错误处理 | 任一段失败 → `active = false`，**整书停止** | 单段重试 3 次后跳过并提示 |
| 5 | `crates/core/src/tts.rs::OpenAiCompatibleTtsProvider` | 缓存 key 缺 engine/version；缓存无索引、无上限、无 LRU、无时长元数据 | manifest + LRU + 上限 |
| 6 | `VOICES` 用 Azure 神经语音 ID（`zh-CN-XiaoxiaoNeural`…）却映射到 OpenAI 音色名（nova/onyx…） | **音色 ID 与 provider 不匹配**：OpenAI 兼容端点根本不认 Azure ID；Kokoro 用 `sid` | 音色表按 provider 分组；离线默认给 Kokoro `sid` |
| 7 | `synthesize_system_native`（Windows PowerShell / macOS `say` / espeak-ng） | 每段一次进程派生；无音色枚举；无时间戳；SAPI 速率档位粗 | L0 换成进程内 Kokoro；系统语音保留为兜底并批量化 |
| 8 | 无 MO 支持 | EPUB 3 MO 一律忽略（epub.js 0.3.93 也不支持） | 自解析 SMIL（参照 foliate-js `MediaOverlay`），有则用之 |
| 9 | 无时间轴/无逐句高亮基础 | 只有整段文本高亮 | 逐句合成 → 句级时间轴；置信度低降级段落 |
| 10 | 无 `ssml:ph` / PLS 处理 | 中文多音字（用户明确抱怨）无法纠正 | 解析 `ssml:ph` 与 `link rel=pronunciation`，映射到引擎 lexicon/phoneme（Kokoro 侧可行性**待核实**） |
| 11 | DESIGN §8 第 17 项写「自动 / 系统离线 / 兼容语音接口」+「分段 `tts_cache/`」 | 与实现基本一致，但缺「本地 Kokoro」这条独立轨道（当前靠用户自建 Kokoro-FastAPI HTTP） | 增加「离线神经语音（内置模型）」轨道 |
| 12 | DESIGN §8 第 18 项「智能压低 / 睡前 60 秒渐弱」 | 需确认与 TTS 播放器联动（`crates/desktop/src/soundscape.rs`），本轮未逐行核验 | 明确 ducking 与渐弱由谁驱动（建议 TTS 状态机发事件，声景执行） |
| 13 | 隐私 | 云端请求直接发整段正文，无「本段将外发」提示、无每本书开关 | 每本书「允许云端朗读」开关 + 首次确认 + 离线默认 |

---

## 矛盾与缺口

**矛盾**
- **Kokoro v1.1-zh 不是 v1.0 的严格升级**（作者自述删掉了许多声音）：v1.0 的 53 说话人（含 `zf_xiaoxiao` 等命名音色）与 v1.1 的 103 说话人（`zf_001…` 编号音色）不能混用，UI 音色表必须绑定模型版本。<https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh>
- **edge-tts 技术上最省事（自带句/词边界）但法律上不可用**；**离线 Kokoro 法律干净但当前无边界事件**——这是本专题最大的工程张力，解法是「逐句合成 + 句时长即时间轴」。
- 中文用户口碑分裂：AI 朗读「已可替代真人」（smzdm 2026-09）vs「听久了难受」（煎蛋 2024）——说明**长时间舒适度（停顿、语调变化、语速）比音色更重要**，但两处均为社区样本，不能当作定量结论。
- Piper 中文只有 `huayan` 且许可不明（模型卡写 Unknown），与「Piper 是 MIT」的常见说法冲突——**代码 MIT ≠ 音色可用**。

**缺口（待核实）**
- 火山/豆包、讯飞、OpenAI TTS 的**官方**价格与数据留存条款未取到原文。
- Azure Speech 精确价格（仅二手汇总）与「朗读文本是否被留存」的官方条款页未取到。
- Kokoro v1.1-zh 的 **int8 包体积、桌面 CPU 实时率（RTF）** 未实测（sherpa-onnx 文档只给了树莓派 4 的 RTF 章节，本次未读到具体数值）。
- sherpa-onnx Rust crate 静态链接在 Windows + 现有 `rustls`/GPUI 构建下的**产物体积与编译时间**未验证。
- Kokoro 是否支持音调/停顿控制（`silence_scale` 在 Node/其他 API 示例中出现，Rust `GenerationConfig` 是否暴露**待核实**）。
- Audible / Libby / Spotify / Speechify / ElevenReader / Voice Dream / NaturalReader / Read Aloud 的**本轮新增**证据不足（第一轮 03 报告已覆盖 Libby/Audible/BBC/Calm 等），本轮未重复检索。
- 中国《著作权法》关于「个人使用已购电子书进行朗读/合成」的权威条文未取到原文。

---

## 来源清单

**保留（官方 / 一手）**
- EPUB 3.3 §9 Media Overlays（par/text/audio、clipBegin/clipEnd、TTS 渲染、skippability、active-class、duration）— <https://www.w3.org/TR/epub-33/#sec-media-overlays>
- EPUB 3 Text-to-Speech Enhancements 1.0（ssml:ph、PLS、CSS Speech；2025-08-28 Group Note）— <https://www.w3.org/TR/epub-tts-10/>
- foliate-js `epub.js`（MediaOverlay 类实现）— <https://raw.githubusercontent.com/johnfactotum/foliate-js/main/epub.js>
- foliate-js `tts.js`（Intl.Segmenter + SSML mark 高亮范式）— <https://raw.githubusercontent.com/johnfactotum/foliate-js/main/tts.js>
- foliate-js Discussion #117（MO 支持范围）— <https://github.com/johnfactotum/foliate-js/discussions/117>
- epub.js issue #1043（MO 仅基础访问）— <https://github.com/futurepress/epub.js/issues/1043>
- Readium Web issue #1（MO → Guided Navigation Epic）— <https://github.com/readium/web/issues/1>；Swift Toolkit releases — <https://github.com/readium/swift-toolkit/releases>
- Kokoro-82M-v1.1-zh 模型卡（Apache-2.0、103 说话人、数据来源、日期）— <https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh>；Kokoro-82M — <https://huggingface.co/hexgrad/Kokoro-82M>
- sherpa-onnx Kokoro 预训练模型页（体积、文件清单、sid 映射、命令行）— <https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html>
- sherpa-onnx kokoro-multi-lang-v1_1（103 说话人、24 kHz、Rust/C/Python API 示例）— <https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese-English/kokoro-multi-lang-v1_1.html>
- sherpa-onnx 中文模型列表 — <https://k2-fsa.github.io/sherpa/onnx/tts/all/Chinese/index.html>
- crates.io `sherpa-onnx` API（2.0.4、Apache-2.0、static feature、下载量）— <https://crates.io/api/v1/crates/sherpa-onnx>
- MDN `boundary` 事件（Limited availability）— <https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisUtterance/boundary_event>
- WebView2 Feedback #3155 / #2660（getVoices 缺陷、Natural 语音不可用）— <https://github.com/MicrosoftEdge/WebView2Feedback/issues/3155>、<https://github.com/MicrosoftEdge/WebView2Feedback/issues/2660>
- Google Play Books Read Aloud 官方帮助（出版方门控、需联网的自然音色、系统 TTS）— <https://support.google.com/googleplay/answer/11938821?co=GENIE.Platform%3DAndroid&hl=en>
- LibriVox About（录音进入公有领域）— <https://librivox.org/pages/about-librivox/>
- ElevenLabs API 定价（$0.08 / $0.04 每 1K 字符）— <https://elevenlabs.io/pricing/api>、<https://elevenlabs.io/text-to-speech-api>
- 许可证原文：MeloTTS MIT — <https://raw.githubusercontent.com/myshell-ai/MeloTTS/main/LICENSE>；CosyVoice Apache-2.0 — <https://raw.githubusercontent.com/FunAudioLLM/CosyVoice/main/LICENSE>；ChatTTS README（AGPLv3+ / CC BY-NC 4.0）— <https://raw.githubusercontent.com/2noise/ChatTTS/main/README.md>、<https://raw.githubusercontent.com/2noise/ChatTTS/main/LICENSE>；Fish Speech FACL v1.0 — <https://raw.githubusercontent.com/fishaudio/fish-speech/main/LICENSE>；IndexTTS2 bilibili 许可 — <https://raw.githubusercontent.com/index-tts/index-tts/main/LICENSE>；Piper huayan MODEL_CARD — <https://huggingface.co/rhasspy/piper-voices/blob/main/zh/zh_CN/huayan/medium/MODEL_CARD>
- edge-tts README / submaker（边界事件与 SSML 限制）— <https://github.com/rany2/edge-tts>、<https://github.com/rany2/edge-tts/blob/master/src/edge_tts/submaker.py>

**社区反馈（保留但降权）**
- Microsoft Q&A：Edge TTS 商用授权 — <https://learn.microsoft.com/en-us/answers/questions/6102333/is-microsoft-edge-tts-permitted-for-commercial-use-in-monetized-videos>、<https://learn.microsoft.com/en-us/answers/questions/6053926/where-can-i-obtain-written-licensing-clarification-for-prerecorded-azure-ai-speech-audio>
- 微信听书「文稿」逐句高亮 — <https://jingyan.baidu.com/article/ca00d56c4b14b7a89febcf5c.html>、<https://mandarinnote.com/archives/29965>
- 微信读书 AI 听书体验（后台播放/音色/语速）— <https://yunzhi.dev/post/poyeipr94u9ud>
- AI 朗读吐槽（多音字、无起伏、进度记忆）— <https://jandan.net/forum/topic/2092>
- 番茄/微信 AI 听书口碑与「时长税」— <https://post.smzdm.com/p/a5rol80x/>；微信读书 AI 朗读短板 — <https://post.smzdm.com/p/a82rpll7/>
- 本地书上传云端（隐私政策 1.2.8 转述）— <https://www.readfree.net/bbs/thread-5974405-1-1.html>
- CoolTTS 语音间隔测量 — <https://www.seabreezecomputers.com/ttsplayer/>

**弃用 / 降级**
- 各类「TTS 引擎排行榜」「Piper 中文怎么选」类 SEO 文章（biegao.ai、blog.gitcode.com、loudness.ai 等）：二手且含未实测结论，仅用于发现线索。
- Azure / OpenAI / 火山 / 讯飞价格聚合站（voiceapicost、costbrake、siftguide、unyou-data 等）：未采信为事实，仅标注为「二手、待核实」。
- `openai.com/api/pricing/` 与 `volcengine.com/docs/6561/1355249` 抓取结果为营销页/空壳页，未获有效价格信息。
- `learn.microsoft.com/.../speech-sdk-privacy`：404，改用 Q&A 答复并标注证据等级。

**方法说明**：本轮 `web_search` 多次触发 Exa 配额限流，关键结论均改为**直接抓取一手来源**（W3C 规范、GitHub raw 源码、Hugging Face 模型卡、crates.io API、官方帮助页）核验；`source_check` 未成功返回结果，故未做二次自动校验，重要数字（价格、体积、说话人数、日期）均标注了来源与抓取位置。
