# R09 · 听书：体验规格 v2 + 2026–2027 引擎现状（第四轮增量）

> 检索时间：本轮会话（第四轮；DESIGN.md 的 v2.5 就地修订日期为 2026-12-22，本轮在其后）。
> 只写 round2 `R04-audiobook-tts.md`、round3 `R05-tts-listening-ux-engine.md` 与 `docs/lanes/tts.md` **未覆盖或需要更正**的部分。已落地的 lane 结论（预取、句间 350 ms、单段失败跳过、`tts_highlight` 可选字段、`tts_control` 可选事件变体）不再复述，只在其上做增量。
> 证据类型：**[官方文档] [一手源码] [评测] [社区反馈] [推断]**；无法核实一律写「待核实」。
> **检索限制（如实标注）**：`web_search` 的 exa provider 在本轮多次 429 限流，tavily provider 无 API key；GitHub REST API 匿名限流。因此本轮**未使用任何搜索引擎结论**，全部事实来自直接抓取权威 URL（Microsoft Learn、Apple 文档 JSON、OpenAI 开发者文档 `.md`、sherpa-onnx 官方文档、GitHub raw、模型卡）并用 `get_search_content` 定位原文。**未取得一手证据的项**：Kokoro v1.1 / int8 包体积、v1.1 的独立 RTF、桌面 x86 实测 RTF、Edge Read Aloud 高亮粒度、BookFusion TTS 形态、Azure / 火山 / 讯飞 / 豆包价格与数据留存、ducking 的权威 dB 数值。

## 摘要（可执行）

1. **OpenAI 兼容轨道有硬期限**：`tts-1` / `tts-1-hd` / `gpt-4o-mini-tts`（含两个日期快照）已标记 Deprecated，**2027-01-06 关停**；官方替代 `gpt-realtime-2.1-mini` **不能跑 `/v1/audio/speech`**，且官方明示「生成语音可能不逐字匹配文本」。`crates/core/src/tts.rs` 的 `TtsRuntimeConfig` 默认 `model = "tts-1"` 会在该日之后对 OpenAI 端点全线失败——必须改默认值、加「AI 音色」披露（OpenAI usage policy 要求）、并让失败自动落到系统语音。
2. **词级时间轴在 Windows / macOS 的系统语音上已经零依赖可得**：`System.Speech` 的 `SpeakProgress` 事件每词给出 `AudioPosition` + `CharacterPosition` + `CharacterCount` + `Text`，且官方示例正是「`SetOutputToWaveFile` + `SpeakProgress`」组合；macOS `AVSpeechSynthesizerDelegate.speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`（macOS 10.14+）每「语音单元（一般是词）」回调 `NSRange`，Apple 文档明说用途就是「逐词高亮 UI」。**不必等 Azure 才能做逐词跟随**。
3. **Paradee-zh v2.0.0（2026-12-11）是本轮最值得实测的离线候选**：纯 Rust 运行时（0 Python / 0 ONNX Runtime / 0 GPL）、**16.7 MiB 全栈**、1 线程 **76.6×（Accelerate）/ 50.4×（纯 Rust）实时**、加载 15.4 ms、冷启首音频 37.7 ms、单句峰值 RSS 55.6 MB、**Apache-2.0（代码 + 权重）**、中英句内混读、C ABI + 时间戳输出。**但**：无人耳 MOS、只有 2 个音色（`zf_023` / `af_heart`）、中文时间戳是**逐字近似**（首字可能早约 90 ms，作者明确要求不要当中文词级卖）。结论：先做「可选离线轨道」评估，不当默认。
4. **我们的「句间 350 ms 静音」是加法，模型自己还会带停顿**：Paradee 的实测记录写明教师模型（Kokoro v1.1-zh）句间自然静音 **0.76–0.94 s**，其 `join` 裁剪后句内 170 ms / 句间 290 ms，只裁「最响 10 ms 帧低于同请求最响片 −40 dB」的区间，且不动首片头与末片尾。**逐句合成 + 固定 350 ms 静音 = 双停顿**；落地前必须先按同一 −40 dB 相对口径裁掉每段首尾静音，再谈停顿档位。
5. **三处旧标杆仍不可引用**：KOReader 主线 `plugins/`（40 项）无任何 TTS/speech 插件；BookFusion 官网仍只有一句 TTS 描述、无高亮形态；Edge Read Aloud 官方页仍不提逐词/逐句高亮。另有一条**规格冲突需裁决**：round3 §2 建议的 `.tts-sentence { transition: background-color 120ms }` 与 DESIGN §6.3「只动 `transform` / `opacity` / `clip-path`」冲突，应改为瞬时切换（见「矛盾与缺口」）。

## 关键发现

### A. 引擎：2026 下半年 – 2027 初的新事实

**A1. OpenAI Speech API 全部模型 2027-01-06 关停，替代模型不能跑 `/v1/audio/speech`。** 来源：<https://developers.openai.com/api/docs/deprecations.md>、<https://developers.openai.com/api/docs/guides/text-to-speech>、<https://developers.openai.com/api/reference/resources/audio/subresources/speech/methods/create.md>。[官方文档｜高]
- 弃用表原文（Notice date 2026-10-01）：`tts-1`、`tts-1-hd`、`gpt-4o-mini-tts`、`gpt-4o-mini-tts-2025-03-20`、`gpt-4o-mini-tts-2025-12-15` → Shutdown date **Jan 6, 2027**，Recommended replacement `gpt-realtime-2.1-mini`。
- 弃用页顶部原文：「The listed text-to-speech replacement can't run on `/v1/audio/speech`. If you choose this replacement, use the Realtime API… **The generated speech may not match your text word for word. If you need an exact reading, compare the complete recording with the source text.**」
- 文本转语音指南原文：「The `tts-1`, `tts-1-hd`, and `gpt-4o-mini-tts` models are deprecated and will shut down on **January 6, 2027**… `gpt-realtime-2.1-mini` isn't a supported model for `/v1/audio/speech`.」
- **对微光的含义（推断）**：Realtime API 的「不保证逐字」直接排除它作为**逐句高亮**的音频源——句级高亮的前提就是「这段音频读的就是这段文本」。因此 OpenAI 方向在 2027-01-06 之后**没有合规的逐句跟随方案**，只能保留给「不承诺逐句对齐」的降级模式，或整体退役。
- 兼容性核对（本轮逐参数确认）：`speed` 仍是合法参数（`minimum: 0.25`、`maximum: 4`，默认 1）；`instructions`「Does not work with `tts-1` or `tts-1-hd`」；`input` 最长 4096 字符；内置音色 13 个（`alloy/ash/ballad/coral/echo/fable/nova/onyx/sage/shimmer/verse/marin/cedar`），`tts-1`/`tts-1-hd` 只支持其中 9 个（无 `ballad`/`verse`/`marin`/`cedar`）；官方推荐 `marin` / `cedar`。
- 合规义务（同页原文）：「Our usage policies require you to provide a clear disclosure to end users that the TTS voice they are hearing is AI-generated and not a human voice.」→ 微光使用任何云端神经音色时都必须在界面上披露。

**A2. Paradee-zh v2.0.0：纯 Rust、16.7 MiB、Apache-2.0 的中英混读离线 TTS。** 来源：<https://github.com/green-dalii/paradee-zh>、<https://raw.githubusercontent.com/green-dalii/paradee-zh/main/native/README.md>、<https://raw.githubusercontent.com/green-dalii/paradee-zh/main/docs/en/api.md>、<https://raw.githubusercontent.com/green-dalii/paradee-zh/main/native/crates/paradee-ffi/include/paradee.h>。[一手源码｜高]
- 定位原文：「An **8M-parameter (7.885M)** text-to-speech model that speaks Mandarin, English, and Chinese sentences containing English words… a distilled student of Kokoro-82M-v1.1-zh」。
- v2.0.0 原生运行时（README 表格原文）：全栈磁盘 **16.7 MiB**（`8.14 MB` 零拷贝 `.p8m` 权重 + `7.83 MB` mmap `paradee_g2p.bin` + `1.49 MB` CLI / `1.41 MB` C ABI）；**0 Python / 0 ONNX Runtime / 0 spaCy / 0 espeak-ng / 0 GPL**；**76.6× RT（1 线程 Apple Accelerate）/ 50.4× RT（1 线程纯 Rust matrixmultiply）**；加载 **15.4 ms**（热 5.8 ms）；冷启首音频 **37.7 ms**；峰值 RSS **55.6 MB**（单句）/ **98 MB**（400 句双语批）。
- 同一权重的 v1.2.1 int8 ONNX 版：单文件 `paradee_int8.onnx` 8.46 MB，1 线程 35–37× RT，但 `pip install` 全栈 374.7 MiB、RSS 567–1,570 MB。
- 质量（作者自测，**非第三方**）：held-out 600 句（200 zh / 200 en / 200 code-switch）上 Mandarin CER **8.49%**（教师 8.84%）、English WER **3.31%**（教师 3.45%）、code-switch CER **3.79%**（教师 5.75%）、UTMOS22 zh **3.57**（教师 3.95）。公共 400 句横评（作者自建集）里 native 版 zh CER 1.64% / en WER 0.16% / cs CER 3.36% / cs 英文词召回 0.899；同表 Kokoro-82M fp32 为 2.34% / 0.08% / 4.40% / 0.864。
- **作者自陈的硬限制（必须原样传达）**：「Not validated by human listeners. There is no MOS panel」；「Not better-sounding than its teacher」；「UTMOS is reported for completeness only: on this stack it is **monotone in silence duration (r = +0.977)** and **reverses on real human Mandarin recordings**, so it does not rank systems.」
- 音色只有两个：`zf_023`（普通话 + 句内英文）与 `af_heart`（英文）；无零样本克隆。
- C ABI（`paradee.h`）：`paradee_open(model, g2p)` / `paradee_synth_pcm(handle, text, voice, speed, flags, &pcm, &len, &timestamps_json, &dropped_json)` / `paradee_synth_wav` / `paradee_phonemize` / `paradee_synth_phonemes`；输出固定 **24 kHz mono float32**；`paradee_last_error()` 线程局部。→ Rust 侧可用 `paradee-ffi` 直接链接，不需要 FFI 自研。
- 图契约（`docs/en/api.md`）：输入 `input_ids [1,tokens]`（**≤ 510 tokens/次**）、`speed [1]`、`voice [1]`、`noise [1, noise_len]`；输出 `waveform [1,samples]`、**`durations [1,tokens]`（40 fps 帧，`sum(durations) * 600 == samples`）**；`noise_len = ceil(4.0*tokens/max(speed,0.25)) + 32`。同页给出确定性口径：同图 + 同线程数 + 同种子 + 同 ORT 版本 ⇒ 逐字节一致；线程数变化会让波形差 `9.4e-5`（0.001× RMS，听不见）。

**A3. Paradee 的时间戳：英文词级、中文逐字近似——以及一条可自建精确字级时间的路径。** 来源：同 A2 的 `docs/en/api.md`。[一手源码｜高]
- 原文：「`with_timestamps` returns word times for English (from `misaki` tokens) and **approximate per-character times for Mandarin** — the Mandarin front end returns no per-word tokens, so the times are the character's share of the phoneme count. Two consequences: the first Mandarin timestamp can lead the actual onset by ~90 ms, and Mandarin times are not a forced alignment. **Do not sell them as word-level for Chinese.**」
- **推断（中）**：近似来自「前端不返回逐词 token」，而图输出的 `durations` 是**每 token 精确帧数**（40 fps = 25 ms 粒度）。若在 `paradee_phonemize` 侧自建「汉字 → token 区间」映射，即可把精确 `durations` 折算成字级起止时间，绕开库的近似实现；代价是要维护一份与 G2P 输出对齐的映射表。落地前需实测验证。

**A4. Paradee 的停顿与静音口径（可直接当我们的规格锚点）。** 来源：同 A2 `docs/en/api.md`「Silence and join」。[一手源码｜高]
- 原文：「The audible result is a fixed **170 ms junction inside a sentence and 290 ms between sentences**, instead of the teacher's **0.76–0.94 s**. It only cuts a region whose loudest 10 ms frame is below **−40 dB relative to the loudest piece of the same request** (not an absolute dBFS floor), and it never touches the first piece's head or the last piece's tail.」
- 可调参数与默认值：`edge_head_keep_ms=50`、`edge_tail_keep_ms=120`、`pause_seam_ms=0`、`pause_sentence_ms=120`。
- **对微光的含义（推断）**：Kokoro 系模型在**一次请求内**自带 0.76–0.94 s 的句间静音；我们逐句合成时每段首尾也会带静音。`crates/desktop/src/tts.rs` 的 `DEFAULT_SEGMENT_GAP_MS = 350` 是在**未裁首尾静音**的前提下叠加的，实际听感停顿 = 模型首尾静音 + 350 ms。

**A5. Paradee 的文本前端是本轮最有价值的中文前端参考实现。** 来源：同 A2 `docs/en/api.md`、`native/README.md`。[一手源码｜高]
- 分句规则（原文）：「`split_sentences(text)` (splits on CJK terminators and on `.` only when the next character is not alphanumeric, so `3.5%`, `v1.2.3`, `.env` survive)」。
- 规范化：`normalize_text(text, lang)`「number/currency/date/time rewrites; **pass the language** — every rule emits Mandarin characters, so applying it to English corrupts it」。
- OOV 策略（原文）：严格模式「refuses the whole request **on purpose** — a silently dropped English word inside a Chinese sentence is the failure mode this project was built to avoid」；`tolerant=True` 丢弃不可读片段并记入 `last_dropped`（`{"char","reason",...}`），且「does not promise the sentence still means the same thing」。→ 与微光「单段失败跳过并提示」同构，但更严格：**跳过必须留下可核的丢弃记录**。
- 多音字表规模：`PARADEE_ZH_REDUCED_PINYIN=1` 把 **411,957 条**多音字表换成 **22,469 条**语料子集（**−195 MB**），语料外多音字回落单字默认读音。
- 读音修正层：`PARADEE_ZH_READING_REV=1`（R8，单独可用，修单字「为」）；`PARADEE_B1=1`（B1 层，**必须与 R8 同时开**，否则 G4 parity gate 按设计失败）；native README 记「`340/340 = 100.00%` parity on B1 gold」「`100.00%` parity on 16,200 Mandarin sentences」。
- 英文前端：lexicon + 预计算 OOV（**0 spaCy / 0 espeak / 0 GPL**）；浏览器演示里的 JS 英文 G2P 只有 99.5% 字符准确率（无 spaCy 等价物）——**不要指望 JS 侧复刻**。

**A6. tiny-voca-chinese（2026-12-01）：4.5M 参数、18 MB、单线程 60–200× 实时，但仍是 PyTorch 权重。** 来源：<https://huggingface.co/AllenReder/tiny-voca-chinese>。[官方文档（模型卡）｜中]
- 原文数字：参数 **4,545,547**；模型文件 `zh5m_female.pt` **18 MB（fp32）**；Seed-TTS-eval test-zh CER **2.00%**（人类录音 1.25%，教师 1.64%）、test-hard CER **7.63%**；**单 CPU 线程 RTF 0.017（AMD EPYC 9654）/ 0.005（Apple M5 Pro）**；输出 24 kHz mono；许可 **Apache-2.0**；教师为 `Qwen3-TTS-12Hz-1.7B-CustomVoice`（预设音色 Serena），训练数据 20.5 小时合成语音。
- 作者自陈限制：「naturalness has not been measured (no MOS or UTMOS), and the voice is thinner than one from a neural vocoder. One voice, Mandarin only. The rule-based front end misreads some polyphonic characters. **The test sets were also used during development.**」
- 结论：**不进桌面**（PyTorch 运行时 + 单一女声 + 无自然度证据 + 评测集污染）；它的价值是证明「Qwen3-TTS 蒸馏到 <5M 参数、纯 CPU 远超实时」这条路已经成立。

**A7. MOSS-TTS-Nano：0.1B、48 kHz 立体声、20 语言含中文，ONNX CPU 版可单核运行；许可文件与 README 自相矛盾。** 来源：<https://raw.githubusercontent.com/OpenMOSS/MOSS-TTS-Nano/main/README.md>、<https://raw.githubusercontent.com/OpenMOSS/MOSS-TTS-Nano/main/LICENSE>。[一手源码｜高]
- 能力原文：「only **0.1B parameters**」；「Native audio format: **48 kHz**, **2-channel** output」；「Multilingual: supports **Chinese, English, and more**」（支持语言表列 20 种，含 zh）；「CPU friendly: streaming generation can run on a **4-core CPU**」。
- ONNX CPU 版（2026.4.17 更新）：「No PyTorch dependency during inference」；「processing efficiency is nearly **2x** that of the original version」；「on a **MacBook Air M4**, we observed smooth inference with only **1 CPU core**」。配套 `MOSS-TTS-Nano-Reader` 可在浏览器扩展内直接跑模型。
- **许可矛盾（必须记录）**：README 的 License 段写「This repository will follow the license specified in the root `LICENSE` file. **If you are reading this before that file is published, please treat the repository as not yet licensed for redistribution.**」；但仓库根 `LICENSE` **已存在且为 Apache License 2.0**（`Copyright 2026 OpenMOSS Team, Fudan University, SII and MOSI`）。→ 以 LICENSE 文件为准，但**分发前应向作者确认 README 该段是否已过期**。
- 主工作流是**声音克隆**（需参考音频 `assets/audio/zh_1.wav`）；未给出 RTF、ONNX 权重体积与中文自然度数字（**待核实**）；文本规范化依赖 `WeTextProcessing` / `pynini`（Python 生态）。

**A8. Qwen3-TTS（2026-01-21 开源）：最强的开放中文 TTS 之一，但桌面不可内置。** 来源：<https://github.com/QwenLM/Qwen3-TTS/>、<https://arxiv.org/html/2601.15621>、<https://github.com/QwenLM/Qwen3-TTS/discussions/404>。[官方文档 / 社区反馈｜中]
- 仓库：Apache License 2.0；模型规模 **1.7B 与 0.6B**（12 Hz tokenizer）；技术报告称「state-of-the-art 3-second voice cloning and description-based control」，训练数据「over 5 million hours… spanning 10 l[anguages]」。
- 权重许可：Discussion #404 中一位非官方参与者逐项核对称 `Qwen3-TTS-12Hz-0.6B-Base`、`1.7B-CustomVoice`、`1.7B-VoiceDesign`、`Qwen3-TTS-Tokenizer-12Hz` 的 HF 卡均为 `license: apache-2.0`，并明确「Only the Qwen team can give official clarification」。→ **许可结论按「官方仓库 LICENSE 为 Apache-2.0、权重卡标 apache-2.0（第三方核对）」记录，不当作官方声明**。
- 对微光的意义（推断）：它既是 A6 的教师，也是 Paradee 路线图里「打破 Kokoro 蒸馏上限」的候选教师（`feat/v2.5-strong-teacher` 提到 Qwen3-TTS-1.7B 与 VoxCPM 1.5）。**跟踪对象，不是集成对象。**

**A9. Kyutai Pocket TTS：代码 MIT、权重 CC-BY-4.0 且 HF 自动门控；官方语言无中文。** 来源：<https://raw.githubusercontent.com/kyutai-labs/pocket-tts/main/LICENSE>、<https://huggingface.co/api/models/kyutai/pocket-tts>、<https://github.com/kyutai-labs/pocket-tts>。[官方文档｜高]
- `LICENSE` = MIT（代码）；HF 模型卡 `cardData.license = "cc-by-4.0"`，`gated: "auto"`，`extra_gated_fields` 要求填「Company or university if applicable」与用途（Work / Studies / Fun）→ **再分发前必须接受门控条款**，这是产品化摩擦点。
- 能力原文：「Small model size, 100M parameters, and English models down to 1.9M parameters」；「Low latency, ~200ms to get the first audio chunk」；「Faster than real-time, ~6x real-time on a CPU of MacBook Air M4」；「Uses only 2 CPU cores」；语言 `en, fr, de, pt, it, es`（仓库另有 `dutch`）。
- 生态：Rust 移植 `xn-ptts`、sherpa-onnx 移植、**社区 fork `pocket-tts-timestamped` 提供词级时间戳**；社区中文模型 `hustfyb/PocketTTS-ZH-6L`（R21，原生 int8，223 MB，9174 token 词表，内置数字/金额/日期/订单号 TN）——**社区模型，非官方，无许可核实**。
- 结论：**不作为中文默认**；若将来做「英文原版书」音色，它是体积/延迟最 attractive 的选项，但需先解决 CC-BY-4.0 署名与门控。

**A10. sherpa-onnx 现状复核：crate 仍是 2.0.4；Rust 首次构建会自动下载 native 库；v1.1 的体积与 RTF 仍未被官方证实。** 来源：<https://crates.io/crates/sherpa-onnx>、<https://k2-fsa.github.io/sherpa/onnx/rust-api/install.html>、<https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html>、<https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/rtf.html>、<https://csukuangfj.github.io/sherpa/onnx/tts/pretrained_models/rtf.html>。[官方文档｜高]
- crate：最新 **2.0.4**（`Published December 9, 2026`），Apache-2.0，默认 feature `static`，依赖 `serde` / `serde_json` / `sherpa-onnx-sys = 2.0.4`。
- **构建风险（官方原文）**：「During the first build, the matching native `sherpa-onnx` libraries **may be downloaded automatically** for your platform. This is the expected behavior for the default Rust setup.」→ 离线 / 受限 CI 下会失败；`AGENTS.md` §6.2 禁止 `npm install` 的同类纪律要求我们先确认构建脚本的联网行为与产物落点。
- **Kokoro v1.1 页面只给两个下载链接（int8 与非量化），不给文件清单与体积**；v1.0 才有 `ls -lh`（`model.onnx 310M`、`voices.bin 26M`、`lexicon-us-en.txt 5.6M`、`lexicon-gb-en.txt 6.0M`、`lexicon-zh.txt 2.3M`、`date-zh.fst 58K`、`number-zh.fst 63K`、`phone-zh.fst 87K`、`tokens.txt 687B`）。
- **RTF 表的两站不一致**：主站 `k2-fsa.github.io` 的行是 `kokoro-multi-lang-v1_0 (Chinese + English, 53 speakers) | 7.635 | 4.470 | 3.430 | 3.191 | 311 MB`；镜像 `csukuangfj.github.io` 把**同一组数字**标成 `kokoro-multi-lang-v1_1 (Chinese + English, 103 speakers)`，而锚点仍指向 `#kokoro-multi-lang-v1-0`。→ **v1.1 的 RTF 视为未核实**（本轮更正 round3 的「待核实」：不是「表里没有」，而是「镜像有标签但数字与 v1.0 完全相同且锚点错位」）。
- **同一页面自相矛盾**：v1.0 小节标题写「This model contains **53** speakers」，正文写「This model contains **54** speakers and we use integer IDs `0-53`」，映射表以 `em_santa->53` 结尾。round3 记的 54 与页面标题的 53 都成立，取决于读哪一句。
- sherpa-onnx 预训练索引页只列 **Matcha / Kokoro / KittenTTS / vits** 四类，未列 PocketTTS 或 ZipVoice——与 pocket-tts README 声称「sherpa-onnx 支持」存在文档落差（弱证据，不影响结论）。

### B. 词级 / 字级时间轴：本地可得的三个来源

**B1. Windows SAPI5（`System.Speech`）的 `SpeakProgress` 就是现成的词级时间轴。** 来源：<https://learn.microsoft.com/en-us/dotnet/api/system.speech.synthesis.speechsynthesizer.speakprogress?view=net-9.0>、<https://learn.microsoft.com/en-us/dotnet/api/system.speech.synthesis.speakprogresseventargs?view=net-9.0>。[官方文档｜高]
- 事件语义原文：「Raised **after** the SpeechSynthesizer speaks each individual word of a prompt.」并且「raises this event for each new word that it speaks in a prompt using any of the `Speak`, `SpeakAsync`, `SpeakSsml`, `SpeakSsmlAsync` methods」。
- `SpeakProgressEventArgs` 属性：`AudioPosition`（音频流位置）、`CharacterCount`（「the number of characters in the word that was spoken just before the event was raised」）、`CharacterPosition`（「the number of characters and spaces from the beginning of the prompt to the position before the first letter of the word that was just spoken」）、`Text`。
- **官方示例正好是「写 WAV + 收事件」**：`synth.SetOutputToWaveFile(@"C:\test\weather.wav")` 之后挂 `SpeakProgress` 再 `synth.Speak(builder)` → 说明**我们现有的 PowerShell 脚本只需加一个 handler 就能同时拿到 WAV 与词级时间**，不需要换 WinRT、不需要新依赖。
- 两条必须知道的坑（文档原文）：① 「The values returned for `CharacterCount` **include spaces and the characters and contents of the SSML tags** generated by the code」——用 `PromptBuilder` 会插入 `<p>/<s>` 标签并污染偏移；② 数字会产生多条同位置记录：「there are two entries in the output for "30%", one for each word to speak this number string (thirty percent). The `CharacterCount` and `CharacterPosition` are the same for each entry… However, the `AudioPosition` changes」。
- **对微光的含义（推断）**：`crates/core/src/tts.rs::synthesize_system_native`（Windows）现在只写 WAV；把 `Speak` 换成挂 handler 的版本、把每词的 `(AudioPosition_ms, CharacterPosition, CharacterCount)` 写成 JSON 旁路文件，就能给「系统离线」轨道补上**词级**高亮（中文的分词粒度由引擎决定，需实测）。

**B2. macOS `AVSpeechSynthesizer` 逐词回调（macOS 10.14+），Apple 明说用于逐词高亮。** 来源：<https://developer.apple.com/tutorials/data/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeakrangeofspeechstring:utterance:).json>（Apple 文档 JSON 端点）。[官方文档｜高]
- 平台可用性：`iOS 7.0+`、`macOS 10.14+`、`Mac Catalyst 13.1+`、`tvOS 7.0+`、`visionOS 1.0+`、`watchOS 1.0+`。
- 语义原文：「Tells the delegate when the synthesizer is about to speak a portion of an utterance's text.」参数 `characterRange: NSRange` = 「The range of characters in the utterance's `speechString` that correspond to the unit of speech the synthesizer is about to speak.」
- Discussion 原文：「The system calls this method **once for each unit of speech** in the utterance's text, which is **generally a word**.」Tip 原文：「Implement this method if you want to provide a user interface to **visually highlight each word** as the synthesizer speaks it.」
- 另有 `speechSynthesizer(_:willSpeak:utterance:)`（`AVSpeechSynthesisMarker`，可做书签/段落标记）。
- **对微光的含义（推断）**：`crates/core/src/tts.rs` 的 macOS 分支现在用 `say -r wpm -o aiff` + `afconvert`；改用进程内 `AVSpeechSynthesizer`（Rust 侧需 `objc2` 桥接）可同时拿到**词级 `NSRange`**、去掉两次进程派生、并可用 `AVSpeechUtterance` 的语速/音高/音量参数。成本中等，收益明确。

**B3. Paradee 的时间戳与 Azure 的 `WordBoundary` 构成「本地两条 + 云端一条」词/字级来源。** [一手源码 + 官方文档｜高]
- Paradee：英文词级、中文逐字近似（首字可能早约 90 ms），见 A3。
- Azure `WordBoundary`（round3 A8 已核实，本轮不重复）：`BoundaryType`（Word / Punctuation / Sentence）、`AudioOffset`（100 ns tick）、`Duration`、`Text`、`TextOffset`、`WordLength`；句级需显式打开 `SpeechServiceResponse_RequestSentenceBoundary`。
- **新增判断**：OpenAI Realtime 方向因「不保证逐字」不能作为任何词/句级时间轴来源（A1）。→ 词级跟随的可行组合是：**Windows SAPI（免费、零依赖）＋ macOS AVSpeech（免费、需桥接）＋ Paradee（本地神经、需评估）＋ Azure BYOK（云端、唯一逐词）**。

### C. 标杆核实（本轮只做「待核实」项的复核）

**C1. KOReader 主线仍无 TTS。** 来源：<https://github.com/koreader/koreader/tree/master/plugins>。[一手源码｜高] 目录列出 40 个 `.koplugin`（`SSH / archiveviewer / autodim / autostandby / autosuspend / autoturn / autowarmth / batterystat / bookshortcuts / calibre / cloudstorage / coverbrowser / coverimage / docsettingtweak / exporter / externalkeyboard / gestures / hello / hotkeys / japanese / keepalive / kosync / movetoarchive / newsdownloader / opds / perceptionexpander / profiles / qrclipboard / readtimer / statistics / systemstat / terminal / texteditor / timesync / vocabbuilder / wallabag`），**无任何 tts / speech / readaloud 项**。→ round3 的结论成立，**「KOReader TTS」不得再作为标杆引用**。

**C2. BookFusion 的 TTS 仍只有一句营销描述。** 来源：<https://www.bookfusion.com/>。[官方文档｜中] 首页「What you'll use every day」原文：「Turn reading into listening with **natural voices, flexible playback speed, and seamless sync across devices**.」——无高亮粒度、无定时、无离线、无音色数量。官网同时强调 DRM / 加密分发与组织级图书馆。→ **形态仍待核实**（不要写成「BookFusion 逐句高亮」）。

**C3. Edge Read Aloud 的高亮粒度本轮仍未取到一手证据。** [缺口｜低] round3 已核官方功能页只写「多种自然音色与口音 + 阅读速度」；本轮 exa/tavily 均不可用，未找到可抓取的官方支持页。→ 维持「待核实」，不要在文档中断言 Edge 是逐词或逐句。

### D. 混音与压低

**D1. 仍无权威 ducking dB 数值；应把规格改成可测量口径。** [推断｜中]
- round3 A10 已核实 Android 官方立场：自动 ducking **不作用于语音内容**（「the app should pause instead」），且同 app 内的声景压低必须自己实现。本轮未找到任何标准或平台文档给出 dB 值（检索受限）。
- 现行实现（`crates/desktop/src/tts.rs`）：`DUCK_GAIN_DB = -12.0`（`duck_gain()` ≈ 0.251）、`DUCK_ATTACK_MS = 600`（**未落地**，声景侧只有布尔接口）、`DUCK_RELEASE_DELAY_MS = 1_200`；DESIGN §8 第 18 项已如实登记「600 ms 压低斜坡未落地」。
- **建议（推断）**：把验收口径从「−12 dB 固定增益」改成**可测量判据**——朗读期间以 400 ms RMS 窗口计，「人声 RMS − 声景 RMS ≥ +12 dB」；恢复判据为「人声停止 1.2 s 后声景回到原电平」。这样即使将来换成数值型压低接口，验收也不依赖实现常量。

## 可直接落地的规格

### 1. 听书页界面与交互规格 v2（在 lane/tts 已落地基础上增补）

已落地、**不再改动**：底部居中「正在读」条（按需出现、书页预算 5、可关闭 / 停止 / `Esc` 即退、不进专注工具条、睡眠余量为子项）、句级高亮 + 40% 视口阈值跟随滚动、手动滚动暂停跟随 4 s、选区进行中不滚动、`tts_clear` 只清临时高亮。

| 增量项 | 规格（v2） | 依据 |
|---|---|---|
| 高亮粒度分层 | `sentence`（默认，永远可用）→ `word`（仅当引擎给出词边界：SAPI `SpeakProgress` / AVSpeech `NSRange` / Azure `WordBoundary`）→ `char`（仅 Paradee 类逐字近似，**UI 必须标注「近似」**） | A3 / B1 / B2 |
| 高亮切换方式 | **瞬时切换，禁止 `transition`**（`::highlight()` 在 Chromium 159 不产生动画对象，见 `web/src/reader.ts` 的 `PULSE_HIGHLIGHT` 注释；且 DESIGN §6.3 只允许 `transform`/`opacity`/`clip-path`） | DESIGN §6.3 |
| 词/字级高亮视觉 | 与句级**同一层墨色**，词级只把当前词的 `background` 提到 `accent 22%`（句级 `14%`），不新增第二强调色、不加描边、不改字号行距 | §2.2 单强调色 |
| 点击句子 seek | 点击已高亮句 → 立即从该句播放；点击未高亮句 → 定位到最近的 `TtsSegment` 并播放；未命中任何段 → 忽略（不报错、不清高亮） | 交互人性化 |
| 失败降级链 | 合成失败（单段）→ 跳过 + 提示（已落地）→ **连续 3 段**停整书（已落地）→ 引擎整体不可用（401/404/模型缺失）→ 自动切系统语音并提示一次，不静默 | A1 |
| 「未逐句对齐」标注 | 引擎不保证逐字（OpenAI Realtime 方向）或时间轴缺失时，条上显示「未逐句对齐」；**不伪造逐词高亮** | A1 / round3 §2 |
| AI 音色披露 | 使用任何云端神经音色时，设置页与首次开始朗读时各披露一次「这是合成语音，不是真人录音」；离线系统语音不披露 | A1（OpenAI usage policy） |
| 句间停顿三档 | 紧凑 / 自然 / 舒缓 = 基准 ×0.7 / ×1.0 / ×1.5；基准在**裁掉首尾静音之后**取：句 350 ms、段 700 ms、章 1200 ms | A4 + round3 §3 |
| 首尾静音裁剪 | 每段合成结果先裁：仅裁「最响 10 ms 帧 < 同请求最响片 −40 dB」的区间；保留 head 50 ms / tail 120 ms；**不动首片头与末片尾**（避免吃掉起音） | A4 |
| 朗读位置持久化 | 存 `(book_hash, chapter_index, char_start, engine_id, engine_version)`；切音色 / 重启按文本锚点续播，不用 `segment_index` | round3 差距 5/7 |
| 语速 | 0.5–2.0、步长 0.05、显示 `1.00×`、按书记忆；改速重合成当前段（已落地） | lane/tts |
| 睡眠定时 | 10/20/30/45/60/90 分钟 + 自定义 5–120 + **「本章结束」**；「再听 15 分钟」= 累加不关闭（与电台 `ExtendSleepTimer` 同语义） | round3 §4 |
| 睡前渐弱 | 最后 60 s 余弦渐弱（人声与声景同步），到点 2 s 内停播并熄灯 | DESIGN §8 第 18 项 |
| 读屏 | 朗读期间**不逐句推送** ARIA live；仅播放 / 暂停 / 停止 / 出错 / 跳过时 polite 播报一次 | round3 §2 |

### 2. 引擎选型决策表 v2（本地优先 + 可选云端）

| 轨道 | 引擎 | 许可（核实状态） | 体积 | 速度（核实口径） | 中文 | 词/字边界 | 结论 |
|---|---|---|---|---|---|---|---|
| L0 默认离线（系统） | Windows `System.Speech`（SAPI5）+ `SpeakProgress` | 系统自带 | 0 | 进程派生/段 | 视系统 | ✅ 词级（`AudioPosition` + `CharacterPosition`） | ✅ **默认兜底 + 词级高亮**（B1） |
| L0 默认离线（系统） | macOS `AVSpeechSynthesizer` + `willSpeakRangeOfSpeechString` | 系统自带 | 0 | 进程内 | 视系统 | ✅ 词级 `NSRange` | ✅ 替换 `say`（B2，成本中） |
| L0 离线神经（候选） | **Paradee-zh v2.0.0 原生 Rust** | Apache-2.0（代码 + 权重，README 明示） | **16.7 MiB 全栈** | 76.6× / 50.4× RT（1T，M1 Pro） | ✅ 中 + 句内英 | 英文词级 / 中文逐字近似 | ⚠️ **先实测再定默认**：无人耳 MOS、仅 2 音色、中文时间戳近似 |
| L0 离线神经 | Kokoro v1.1-zh（sherpa-onnx 2.0.4） | Apache-2.0 | v1_0 311 MB；v1_1 / int8 **待核实** | v1_0 RPi4 2T **4.470**；v1_1 **未核实** | 103 speakers | ❌（逐句合成） | ✅ 备选；**首次构建会联网下载 native 库** |
| L0 离线神经 | MOSS-TTS-Nano（ONNX CPU） | LICENSE = Apache-2.0；README 段自相矛盾 | **待核实** | 「单核 M4 可流畅」，无 RTF | ✅（20 语言） | ❌ | ⚠️ 需声音克隆参考音频；分发前确认许可段 |
| L0 极速兜底 | aishell3 / matcha-icefall-zh-baker | 数据集许可**待核实** | 30 / 73 MB | RPi4 2T 0.220 / 0.536 | ✅ | ❌ | ⚠️ 仅低端机；先核实 baker 再分发 |
| ❌ 不进桌面 | tiny-voca-chinese | Apache-2.0 | 18 MB（`.pt`） | RTF 0.017 / 0.005 | ✅ 单女声 | ❌ | ❌ PyTorch 运行时 + 评测集污染 + 无 MOS |
| ❌ 不进桌面 | Kyutai Pocket TTS（官方） | 代码 MIT / 权重 **CC-BY-4.0 + HF 门控** | 100M | ~6× RT（M4，2 核） | ❌ 官方无中文 | 社区 fork 有词级 | ❌ 中文不可默认；CC-BY 署名 + 门控摩擦 |
| ❌ 不进桌面 | Qwen3-TTS 1.7B / 0.6B | 仓库 Apache-2.0；权重卡 apache-2.0（第三方核对） | 1.7B / 0.6B | 未测 | ✅ 强 | ❌ | ❌ 桌面算力/体积；**跟踪其蒸馏产物** |
| L1 云端 BYOK | **Azure Speech** | 官方服务 | – | – | ✅ | ✅ `WordBoundary` + `TextOffset` | ✅ 唯一云端逐词来源 |
| L1 云端 BYOK | OpenAI 兼容 `/audio/speech` | 官方服务 | – | – | ✅ | ❌ | ⚠️ **2027-01-06 关停**；Realtime 替代不保证逐字 → 只能作「不承诺逐句对齐」的降级 |
| ❌ 永不内置 | edge-tts、ChatTTS、Fish Speech、IndexTTS2、VibeVoice、Piper huayan | round2 B2 / round3 B6 | – | – | – | – | 许可 / 授权 |

### 3. 不改桥接契约能做的最小落地方案

| # | 动作 | 落点 | 改协议？ |
|---|---|---|---|
| 1 | PowerShell 脚本挂 `SpeakProgress`，把每词 `(audio_ms, char_pos, char_count, text)` 写 JSON 旁路；Rust 读回 | `crates/core/src/tts.rs::synthesize_system_native`（Windows 分支） | ❌ |
| 2 | 每段音频裁首尾静音（−40 dB 相对口径，保留 head 50 / tail 120 ms）后再拼接 | `crates/desktop/src/tts.rs`（`Playback` 追加样本处） | ❌ |
| 3 | 句间停顿三档 + 「本章结束」定时 + 位置持久化按文本锚点 | `crates/desktop/src/tts.rs` + `crates/desktop/src/app/features.rs` | ❌ |
| 4 | 默认模型不再写死 `tts-1`；指向 `api.openai.com` 时在设置页提示 2027-01-06；云端音色加 AI 披露；401/404 自动落系统语音 | `crates/core/src/tts.rs`（`TtsRuntimeConfig`）+ 设置页 | ❌ |
| 5 | 缓存 key 补 `engine_id + engine_version`（现状只有 model/voice/rate/text） | `crates/core/src/tts.rs::OpenAiCompatibleTtsProvider::cache_key` | ❌ |
| 6 | 词级高亮：把词边界随段一起下发 → **需在 `TtsHighlight` 上追加可选字段**（如 `words?: [{start,end,at_ms}]`） | `crates/core/src/bridge.rs` + `web/src/reader.ts` | ⚠️ 可选字段，按 §7.1 三条件登记（不升版本） |
| 7 | 点击句子 seek → **需新增可选事件变体**（如 `tts_seek { cfi?, text }`） | `bridge.rs` + `reader.ts` + `features.rs` | ⚠️ 可选变体，按 §7.1 三条件登记（不升版本） |

### 4. 文本前端规格（中文分句 / 数字 / 多音字 / 英文混读 / SSML）

| 项 | 规格 | 依据 |
|---|---|---|
| 句末标点 | `。！？；…` + 英文 `.!?`；**英文 `.` 仅当后一字符不是字母数字时才切**（`3.5%` / `v1.2.3` / `.env` 不切） | A5 |
| 闭合引号 | 句末标点后吸收 `”’」』）)》` 再切 | round2 §3 |
| 最小 / 目标句长 | 最小 12 字（过短并入前句）；合成单元 15–60 字；缓存/预取单元 120–260 字 | round2 §3 |
| 诗词 / 歌词 | `<br>` 或独立 `<p>` 视为强制句界，行间加长停顿 | round2 §3 |
| 跳过项 | `epub:type=footnote/pagebreak`、`sup`、`rt/rp` 不送引擎 | round2 §3 / MO skippability |
| 数字 / 日期 / 电话 | 走规则 FST（`number-zh.fst` / `date-zh.fst` / `phone-zh.fst`）；**规范化必须按语言分支**（中文规则会把英文文本改坏） | A5 + round3 C2 |
| 多音字 | ① 引擎词典优先；② 每本书的**本地读音覆盖表**（词 → 读音），合成前替换；③ 覆盖表只存本机、不外发 | round3 C3 + A5 |
| 多音字表规模 | 参考 Paradee：全表 411,957 条 vs 语料子集 22,469 条（−195 MB）——**桌面取子集 + 用户覆盖表** | A5 |
| 读音修正层 | 参考 Paradee 的 R8（修单字「为」）+ B1（需与 R8 同开，否则 parity gate 失败）——**教训：训练期与部署期 G2P 必须同源** | A5 |
| OOV 策略 | 严格模式整句拒绝（不静默丢词）；tolerant 模式丢弃片段并**逐条记录 `{char, reason}`**，UI 提示「有一处没读出来」 | A5 |
| 英文混读 | 优先用引擎自带英文前端（Paradee 内置 lexicon + 预计算 OOV，0 GPL）；**不要用 JS 复刻**（实测只有 99.5% 字符准确率） | A5 |
| SSML | 只在 Azure / WinRT 生效；Kokoro / Paradee 系**不接受 SSML**，停顿一律靠拼接静音 | round3 C4 |
| 单次长度上限 | Paradee：≤ 510 phoneme tokens/次；OpenAI：`input` ≤ 4096 字符 | A2 / A1 |

## 落地候选 Top 5

| # | 名称 | 一句话 | 落点 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **SAPI `SpeakProgress` 词级时间轴** | 在现有 PowerShell 脚本里挂一个事件处理器，零依赖拿到 Windows 系统语音的逐词时间与字符偏移 | `crates/core/src/tts.rs::synthesize_system_native`（Windows） | 小 | 中文分词粒度由引擎定；`CharacterCount` 含 SSML 标签（须用纯文本 `Speak` 而非 `PromptBuilder`）；数字会产生多条同位置记录；PowerShell 冷启动仍在 | 否（属 §8 第 17 项「逐句高亮」的实现增强） | 强（Microsoft Learn 原文 + 官方示例） |
| 2 | **首尾静音裁剪 + 停顿三档** | 按 −40 dB 相对口径裁掉每段首尾静音，再叠加 350/700/1200 ms 三档停顿，消除「双停顿」 | `crates/desktop/src/tts.rs` | 小 | 阈值需按引擎标定（系统语音与神经模型静音形态不同）；裁剪不能吃掉起音（保留 head 50 ms） | 否（§8 第 17 项已写「句间 350 ms 可配置」） | 中（Paradee 实测记录，非本项目实测） |
| 3 | **OpenAI 轨道退役处理 + AI 音色披露** | 默认模型不再写死 `tts-1`；指向 OpenAI 时提示 2027-01-06 关停；云端音色披露「合成语音」；401/404 自动落系统语音 | `crates/core/src/tts.rs`（`TtsRuntimeConfig`）+ 设置页 | 小 | 用户自建 Kokoro-FastAPI 也常用 `tts-1` 名称 → 只在 host 为 `api.openai.com` 时提示；披露文案需双语 | 否（§8 第 17 项） | 强（OpenAI 官方弃用表 + usage policy 原文） |
| 4 | **点击句子 seek（可选事件变体）** | 正文里点一句就从那一句读，告别「只能上下句」 | `crates/core/src/bridge.rs` + `web/src/reader.ts` + `crates/desktop/src/app/features.rs` | 中 | 需按 §7.1 三条件登记（缺省不发、旧宿主丢弃、重生成 `bridge.generated.ts` + `task check:contracts`）；命中判定要用文本锚点而非 `segment_index` | **需修订 §7.1 登记段**（新增一个可选事件变体，不升 `BRIDGE_PROTOCOL_VERSION`） | 中（机制已由 `tts_control` 验证可行） |
| 5 | **Paradee-zh 原生运行时评估** | 16.7 MiB、纯 Rust、Apache-2.0、中英混读的离线神经语音，做一次桌面实测（RTF / 内存 / 中文自然度 / 时间戳精度） | 新 crate（如 `crates/desktop/src/tts_paradee.rs`）+ 设置页「离线神经语音」卡片 | 大 | 无人耳 MOS；仅 2 音色；中文时间戳近似；教师为 Kokoro v1.1-zh，需复核 `NOTICE` 归属链；纯 Rust 引擎的 Windows 产物与线程行为未测 | **需修订 §8 第 17 项**（新增「内置离线神经语音」轨道；现行只有「自动 / 系统离线 / 兼容语音接口」） | 中（作者自测 + 自陈限制；无第三方评测） |

## 与现有实现的差距

| # | 现状（文件 / 符号） | 差距 | 建议 |
|---|---|---|---|
| 1 | `crates/core/src/tts.rs::TtsRuntimeConfig`（`Default` 与 `from_store` 都写 `model: "tts-1"`） | OpenAI 端点 **2027-01-06 关停**；且官方替代不能跑 `/audio/speech` | 默认值改为空/由 provider 决定；指向 OpenAI 时给退役提示（Top 5-3） |
| 2 | 同上 `OpenAiCompatibleTtsProvider::synthesize` | 无 AI 音色披露；无「本段将外发」提示 | 设置页 + 首次开始朗读各披露一次（A1） |
| 3 | `crates/core/src/tts.rs::OpenAiCompatibleTtsProvider::cache_key` | key = `model | voice | rate | text`，**缺 engine_id / engine_version** | 补两项，否则升级模型会误命中旧缓存 |
| 4 | `crates/core/src/tts.rs::VOICES` | 用 Azure 神经音色 ID（`zh-CN-XiaoxiaoNeural`…）却映射到 OpenAI 音色名（`nova/onyx/…`） | 按 provider 分组；离线轨道给系统语音 / Paradee 音色 ID（round2/3 已记，仍未改） |
| 5 | `crates/core/src/tts.rs::synthesize_system_native`（Windows PowerShell / macOS `say` / Linux espeak-ng） | 每段一次进程派生、无音色枚举、**无时间戳** | Windows 挂 `SpeakProgress`（Top 5-1）；macOS 换 `AVSpeechSynthesizer`（B2） |
| 6 | `crates/desktop/src/tts.rs::Playback`（`segment_gap()` 只**加**静音） | 无首尾静音裁剪 → 模型自带静音 + 350 ms 叠加 | 追加 −40 dB 相对裁剪（Top 5-2） |
| 7 | `crates/core/src/bridge.rs::BridgeCommand::TtsHighlight` | 只有 `text` + 状态条可选字段，**无词/字边界** | 追加可选 `words?` 字段（最小方案 #6） |
| 8 | `crates/core/src/bridge.rs::BridgeEvent`（`TtsControl` 六动作） | 无 seek / 无定时 / 无书签类动作；`parse_event` 的 `tts_control` 白名单只有 `["kind","action"]` | 点击句子 seek 需新增可选变体（Top 5-4） |
| 9 | `crates/desktop/src/tts.rs`（`DUCK_ATTACK_MS = 600` 标 `#[allow(dead_code)]`） | 声景侧只有布尔压低接口，600 ms 斜坡未落地（DESIGN §8 第 18 项已如实登记） | 声景暴露数值型 `set_duck_gain(f32)`；验收改用「人声 − 声景 ≥ +12 dB」可测口径（D1） |
| 10 | `crates/core/src/tts.rs::TtsStatus` | 无 `skipped` / `degraded` / 位置锚点（`TtsExtra` 只在 desktop 侧） | 提升为 core 字段，便于设置页与诊断（lane/tts「需要别人配合」第 4 条） |
| 11 | DESIGN §8 第 17 项写「验云端和**本地 Kokoro**」 | 代码里没有内置离线模型轨道，只有「自动 / 系统离线 / 兼容语音接口」 | 要么改 §8 措辞，要么真的加一条离线神经轨道（Top 5-5） |
| 12 | 听书路径的分句参数 | round3 记为 `plan_segments(para, 200)`（阅读路径），建议听书改 60；**本轮未核验 `extract_tts_segments` 的实际参数** | 落地前先核验；本报告的分句规格（§4）可直接替换 |
| 13 | `crates/desktop/src/app/features.rs` 的 `Action::TtsVoice` 续播下标 | round3 记为仍用 `segment_index`；**本轮未核验** | 改为按 `(chapter_index, char_start)` 续播（最小方案 #3） |
| 14 | 词级高亮 CSS | round3 §2 建议 `transition: background-color 120ms` | **与 DESIGN §6.3 冲突**，改为瞬时切换（见下） |

## 矛盾与缺口

**矛盾 / 更正**
- **round3 §2 的 `.tts-sentence { transition: background-color 120ms linear }` 与 DESIGN §6.3「只动 `transform` / `opacity` / `clip-path`」冲突**（`background-color` 不在允许列表）。且 `web/src/reader.ts` 的注释已实测记录「Chromium 159 does not animate `::highlight()`」。→ **需裁决**：改为瞬时切换（本报告按此写规格），或修订 §6.3 明确「高亮底色切换不属于动效」。**需修订规格**（若选后者）。
- **sherpa-onnx RTF 表两站不一致**：主站标 `v1_0 (53 speakers)`，镜像把同一组 `7.635 / 4.470 / 3.430 / 3.191 / 311 MB` 标成 `v1_1 (103 speakers)` 且锚点仍指向 v1_0 → **v1.1 的 RTF 视为未核实**（更正 round3 的「表里没有 v1_1」）。
- **Kokoro 页面自相矛盾**：标题「53 speakers」vs 正文「54 speakers, IDs 0-53」；v1_0 说话人数按正文取 54。
- **MOSS-TTS-Nano**：README 的 License 段称「LICENSE 未发布前视为不可再分发」，而根目录 `LICENSE` 已是 Apache-2.0（`Copyright 2026 OpenMOSS Team, Fudan University, SII and MOSI`）→ 以文件为准，但分发前应确认。
- **Paradee 自陈 UTMOS 不可用于中文排序**（「monotone in silence duration, r = +0.977」且「reverses on real human Mandarin recordings」）→ **任何以 UTMOS 排中文 TTS 的结论都不成立**，包括它自己 3.57 vs 3.95 的对比只能当相对信号。
- **tiny-voca-chinese 自陈「test sets were also used during development」** → 其 2.00% CER 不能与他人数字横向比较。
- **pocket-tts README 称 sherpa-onnx 支持 PocketTTS**，而 sherpa-onnx 预训练索引页只列 Matcha / Kokoro / KittenTTS / vits（弱证据，可能在别的页面）。
- **「KOReader TTS」第三次核实仍不成立**（plugins 目录 40 项无 TTS）；**BookFusion / Edge Read Aloud 的高亮形态仍无一手证据**。

**缺口（待核实）**
- Kokoro v1.1 与 int8 包的**体积**（官方页面不给；第三方镜像显示 140 MiB / HF 仓库 215 MB，均非权威）。
- Kokoro v1.1 的**独立 RTF**，以及 Windows x64（2/4 线程）上 Kokoro / Paradee / MOSS 的**实测 RTF 与内存**。
- Paradee-zh 的**中文人耳自然度**（无 MOS 面板）、`NOTICE` 归属链与训练语料条款、纯 Rust 引擎在 Windows 的产物与线程行为、逐字时间戳自建映射的可行性（A3 推断）。
- MOSS-TTS-Nano 的 **ONNX 权重体积、RTF、中文自然度**与许可段落的现行有效性。
- `matcha-icefall-zh-baker` / `aishell3` 的数据集再分发许可。
- sherpa-onnx Rust crate 在 Windows + GPUI + rustls 构建下的**产物体积、编译时间**，以及**构建脚本自动下载 native 库**在离线 CI 的影响（A10）。
- Azure / 火山 / 豆包 / 讯飞 / 阿里 CosyVoice 的**官方价格与数据留存条款**（本轮检索受限，未取原文）。
- **ducking 的权威 dB 数值**（本轮仍无；现值 −12 dB 与 1.2 s 恢复均为设计取值）。
- SAPI `SpeakProgress` 在**中文**上的分词粒度与 `AudioPosition` 精度（需实测）；`AVSpeechSynthesizer` 中文 `NSRange` 粒度（同）。
- 中国《著作权法》关于「个人使用已购电子书进行朗读」的权威条文（round2 起仍缺）。

## 来源清单

**保留（官方 / 一手）**
- OpenAI 弃用表（`tts-1` / `tts-1-hd` / `gpt-4o-mini-tts` 2027-01-06 关停、Realtime 替代不保证逐字）— <https://developers.openai.com/api/docs/deprecations.md>
- OpenAI 文本转语音指南（关停日期、`/v1/audio/speech` 不支持替代模型、13 音色、AI 音色披露义务）— <https://developers.openai.com/api/docs/guides/text-to-speech>
- OpenAI `POST /audio/speech` 参考（`speed` 0.25–4.0、`instructions` 不适用 `tts-1`/`tts-1-hd`、`input` ≤ 4096）— <https://developers.openai.com/api/reference/resources/audio/subresources/speech/methods/create.md>
- `System.Speech.SpeechSynthesizer.SpeakProgress`（每词事件、`SetOutputToWaveFile` 官方示例）— <https://learn.microsoft.com/en-us/dotnet/api/system.speech.synthesis.speechsynthesizer.speakprogress?view=net-9.0>
- `SpeakProgressEventArgs`（`AudioPosition` / `CharacterCount` / `CharacterPosition` / `Text`；SSML 标签与「30%」双记录说明）— <https://learn.microsoft.com/en-us/dotnet/api/system.speech.synthesis.speakprogresseventargs?view=net-9.0>
- Apple `AVSpeechSynthesizerDelegate.speechSynthesizer(_:willSpeakRangeOfSpeechString:utterance:)`（macOS 10.14+、每语音单元回调 `NSRange`、逐词高亮 Tip）— <https://developer.apple.com/documentation/avfaudio/avspeechsynthesizerdelegate/speechsynthesizer(_:willspeakrangeofspeechstring:utterance:)>
- Paradee-zh README（v2.0.0 2026-12-11、16.7 MiB、76.6×/50.4× RT、Apache-2.0、0 GPL、限制自陈、横评表）— <https://github.com/green-dalii/paradee-zh>
- Paradee-zh `native/README.md`（5 crate 布局、timestamp calculator、Public-400 实测）— <https://raw.githubusercontent.com/green-dalii/paradee-zh/main/native/README.md>
- Paradee-zh `docs/en/api.md`（时间戳口径、silence/join −40 dB 与 170/290 ms、OOV 策略、分句与规范化规则、图契约 `durations`、多音字表规模、R8/B1）— <https://raw.githubusercontent.com/green-dalii/paradee-zh/main/docs/en/api.md>
- Paradee-zh `paradee.h`（C ABI：`paradee_synth_pcm` + `out_timestamps_json`、24 kHz float32）— <https://raw.githubusercontent.com/green-dalii/paradee-zh/main/native/crates/paradee-ffi/include/paradee.h>
- tiny-voca-chinese 模型卡（4,545,547 参数、18 MB、RTF 0.017/0.005、CER 2.00%、Apache-2.0、限制自陈）— <https://huggingface.co/AllenReder/tiny-voca-chinese>
- MOSS-TTS-Nano README（0.1B、48 kHz 立体声、20 语言、ONNX CPU 版、License 段原文）— <https://raw.githubusercontent.com/OpenMOSS/MOSS-TTS-Nano/main/README.md>
- MOSS-TTS-Nano LICENSE（Apache-2.0，Copyright 2026 OpenMOSS Team, Fudan University, SII and MOSI）— <https://raw.githubusercontent.com/OpenMOSS/MOSS-TTS-Nano/main/LICENSE>
- Kyutai Pocket TTS README（100M、~6× RT、~200 ms、2 核、语言列表、社区时间戳 fork）— <https://github.com/kyutai-labs/pocket-tts>
- Kyutai Pocket TTS LICENSE（MIT）— <https://raw.githubusercontent.com/kyutai-labs/pocket-tts/main/LICENSE>
- HF API `kyutai/pocket-tts`（`license: cc-by-4.0`、`gated: auto`、`extra_gated_fields`）— <https://huggingface.co/api/models/kyutai/pocket-tts>
- QwenLM/Qwen3-TTS（Apache-2.0、1.7B/0.6B、2026-01-21 创建）— <https://github.com/QwenLM/Qwen3-TTS/>；技术报告 — <https://arxiv.org/html/2601.15621>；权重许可讨论（非官方答复）— <https://github.com/QwenLM/Qwen3-TTS/discussions/404>
- sherpa-onnx crates.io（2.0.4 / 2026-12-09 / Apache-2.0 / static）— <https://crates.io/crates/sherpa-onnx>
- sherpa-onnx Rust 安装页（首次构建自动下载 native 库）— <https://k2-fsa.github.io/sherpa/onnx/rust-api/install.html>
- sherpa-onnx Kokoro 预训练模型页（v1_1 无体积、v1_0 `ls -lh`、53 vs 54 speakers、rule FST 用法）— <https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/kokoro.html>
- sherpa-onnx RTF 表（主站 v1_0 行）— <https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/rtf.html>；镜像（同一数字标 v1_1、锚点错位）— <https://csukuangfj.github.io/sherpa/onnx/tts/pretrained_models/rtf.html>
- sherpa-onnx 预训练模型索引（仅 Matcha / Kokoro / KittenTTS / vits）— <https://k2-fsa.github.io/sherpa/onnx/tts/pretrained_models/index.html>
- KOReader `plugins/` 目录（40 项，无 TTS）— <https://github.com/koreader/koreader/tree/master/plugins>
- BookFusion 首页（仅一句 TTS 描述）— <https://www.bookfusion.com/>

**弃用 / 降级**
- `dl.photonicat.com` 的 Kokoro 镜像目录（int8 140 MiB / fp32 348 MiB）：第三方镜像，非权威体积来源，仅作线索。
- `hustfyb/PocketTTS-ZH-6L`（社区中文 Pocket TTS，223 MB int8）：社区模型，许可与质量未核实，仅作线索。
- `wintbiit/sherpa-onnx-openai-server`、`kizuna-ai-lab/sokuji` 等第三方 README：对模型选择的主观推荐，未采信。
- 各类「TTS 引擎排行榜 / 中文 TTS 怎么选」SEO 文章：未采信。
- GitHub REST API（`api.github.com`）：本轮匿名限流，未使用。

**方法说明**：`web_search` 的 exa provider 多次 429、tavily 无 key、GitHub API 限流，因此本轮**全部事实均来自直接抓取权威 URL 并定位原文**；`source_check` 未注册/未成功，故对关键数字（关停日期、参数范围、事件字段、体积、速度、许可）逐条给出了来源 URL 与原文片段，未核实的项一律标注「待核实」。
