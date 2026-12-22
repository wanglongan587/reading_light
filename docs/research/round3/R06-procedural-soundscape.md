# R06 · 程序化自然声景的合成与混音工程（第三轮增量）

> 检索时间：2026-12。基线：`docs/research/round2/R03-radio-ambient-ux.md`、`crates/desktop/src/soundscape.rs`、`DESIGN.md` v2.4（2026-12-19 就地修订）。
> 本轮只写**增量**：合成/混音的物理与工程参数、Rust 音频栈的**当前版本事实**、可听感「廉价」的成因与修法、6 轨参数表 v2。R03 已覆盖的 meander / 按频率排序 / 一次性校准 / 设备热插拔 / ebur128 引入建议**不重复**。
> 证据类型：**[官方文档] [一手源码] [论文] [评测] [社区反馈] [推断/计算]**。
> **检索限制（如实记录）**：`web_search` 本轮全程 429（Exa 免费配额耗尽），**零次成功检索**；所有结论均靠 `fetch_content` 直取已知权威 URL 原文。`source_check` 未使用（无可用检索后端）。因此本轮**没有**「检索发现 → 二次校验」链路，凡未直读原文者一律标「待核实」。

---

## 摘要（可执行）

1. **P0｜事件间隔不是 Poisson。** `soundscape.rs` 的雨滴、柴火、风铃、琴音全部用 `next = frame + A + rng % B`（**均匀分布**间隔）。van den Doel 的液体声模型明确用**每半径一个 Poisson 过程**（期望间隔 1/λ）；均匀间隔会让滴水/噼啪听起来像节拍器。改法：间隔改为指数分布 `Δ = −ln(u)/λ`，且按速率而非按固定帧数。
2. **P0｜衰减与频率脱钩。** 现有 ping 全部用**每样本常数 decay**（雨 0.9985、星穹 0.99991、琴 0.999935），即 T60 固定。van den Doel 给出气泡的识别线索之一就是 **频率–阻尼关系** `d = 0.043f + 0.0014f^1.5`（400 Hz→T60 0.22 s；1500 Hz→T60 0.047 s）。固定 T60 会让「材质/液体」线索失效，听感变成电子 beep。
3. **P0｜纯正弦 ping 没有模态、没有敲击瞬态、没有空间。** Lukkari & Välimäki 对真实五管风铃的实测显示 **5 个模态**、第 3 模态增益 1.000 而第 1 模态仅 0.0787；van den Doel 指出硬碰撞需要「前 4 个模态频率上的脉冲串」才可信，且**硬度由接触时长（0.2–3.2 ms）决定、不是音量**。现有 `advance_pings()` 是单正弦 × 指数包络。
4. **P1｜rodio 落后 3 个大版本，且钉住的 0.20.0 已被 yank。** crates.io：`rodio 0.23.0`（2026-10-11，依赖 `cpal ^0.18.2`），`cpal 0.18.2`（2026-08-16）。`rodio 0.20.0` 状态为 **yanked**（0.20.1 为未 yank 的补丁）。0.18 起 WASAPI 默认流**自动跟随系统默认设备**（0.18.0 加、0.18.2 撤回错误上报、master 又恢复），可解决 R03 记录的「换设备不跟随」。
5. **P1｜粉噪滤波器只在 44.1 kHz 成立。** 项目用的 Paul Kellet 精修系数原文写明「accurate to within ±0.05 dB above 9.2 Hz (**44100 Hz sampling rate**)」；rodio 0.21 的修复条目也正是「Pink noise was not correctly distributed on sampling rates other than 44100 Hz」。cpal 0.18 的默认配置**优先 48 kHz**，rodio master 已把默认采样率统一改为 48 kHz。若要跟随设备采样率，粉噪必须重设计。

---

## 关键发现

### A. 合成方法（可直接抄的公式与数字）

1. **结论：液体声（雨/溪/浪）的最小可信单元是「气泡」而非噪声。** 单气泡脉冲响应 `ι(t) = a·sin(2πft)·e^(−dt)`；Minnaert 共振频率 `f = 3/r`（r 为气泡半径，**米**）；阻尼 `d = 0.13/r + 0.0072·r^(−3/2)`（对 r > 0.15 mm 成立），合并后 **`d = 0.043f + 0.0014f^(3/2)`**；幅度 `a ≈ r·√(r·u)`，若假设内陷速度与半径无关则 `a = D·r^α` 且 **α = 1.5**；深度因子 `D = rnd^β`，**β = 10「在多数有可听效果的场景下最好」**；上浮气泡的升调 `f(t) = f0(1+σt)`，`σ = ξ·d`，**水滴取 ξ ≈ 0.1**。
   **来源**：[van den Doel, *Physically-based Models for Liquid Sounds*, ACM TAP 2(4), 2005](http://www.cs.ubc.ca/~kvdoel/publications/tap05.pdf)（§3 式(1)(2)(3)(4)、§4 式(5)、§5 式(6)(7)）。
   **证据类型**：[论文]（同行评审 + 19 人主观评分实验）。**置信度**：高（公式与数字均直读 PDF 原文）。
   **可直接用的密度参数（原文 §6）**：气泡总数 **N = 50**、半径对数均匀分布 `r_k = r_min·(r_max/r_min)^((k−1)/(N−1))`；每档独立 Poisson，速率 `λ_k = Λ·λ̄_k / (N·Σλ̄_k)`；速率分布 `λ̄_k = 1/r^γ`，**γ = 0–3 听起来像溪流，γ > 约 5 才像雨**；总速率 **Λ ≤ 1000/s** = 滴水到轻雨/细流，**≤ 10000/s** = 密但仍能听出单滴，**≤ 100000/s** = 融合成暴雨/瀑布（再高无差别）；**去掉最小的 0.2 mm 气泡总会降低溪流/滴水质量**；半径量化为 50 档「听感足够」，减少会出现可闻伪影；**Λ 大且 ξ 大且 riseCutoff = 0 会产生 flanging 伪影、不真实**；α 越小越亮/越「贴近水面」，α 越大越有距离感。
   **主观实验结论**：半径 **2–7 mm** 的气泡最容易被听成「水滴」；升调对 ≥ 4 mm 的大气泡提升真实感，对小气泡无影响；很大的气泡单独出现「明显不自然」。

2. **结论：风铃/颂钵类「敲击金属」应做模态合成，模态比应取实测值而非理想自由梁。** 真实五管低音风铃实测（fs = 11025 Hz）：

   | 管 | 模态 1 | 模态 2 | 模态 3 | 模态 4 | 模态 5 |
   |---|---|---|---|---|---|
   | #1 | 219.8 Hz | 590.2 | 1115.4 | 1766.2 | 2513.9 |
   | #2 | 245.8 | 657.6 | 1239.2 | 1955.3 | 2773.1 |
   | #3 | 293.9 | 782.4 | 1465.2 | 2311.8 | 3278.8 |
   | #4 | 331.6 | 875.5 | 1633.0 | 2576.5 | 3654.2 |
   | #5 | 366.1 | 967.5 | 1794.2 | 2831.0 | 4015.1 |

   **模态增益（各管共用）**：`[0.0787, 0.1849, 1.0000, 0.0136, 0.0275]` —— **第 3 模态是主能量**。
   **T60**：`[40, 7, 2, 1, 0.5]` 秒；极点半径由 `10·log10(R^(T60·fs)) = −60` 解出，即 **`R = 10^(−3/(T60·fs))`**。
   **谐振器**：`H(z) = G·A0·(1 − z⁻²) / (1 − 2R·cosθ·z⁻¹ + R²·z⁻²)`，`cosθ = (2R/(1+R²))·cos ω0`，`A0 = (1+R²)·sinθ`。
   **激励**：`x(k) = a·R_input^k·n_k`（`n_k` 为 [−1,1] 均匀噪声），**突发长度 20 ms**，`fs = 11025` 时 `R_input = 0.97`；`a = √E + α`，`α = 0.1`。
   **随机触发**：能量 `E_n = R_decay·(E_{n−1} + d_n)`，`R_decay = 0.9999`（fs = 11025），`d_n = T_s·f((n−1)T_s)`（f 为风力函数）；命中概率 `p(E) = 1/(1 + c·exp(−2E))`，**c = 99**（示例里改用 19 以放大「零风力仍有偶发敲击」）；状态机为「0 = 中心」+ 5 管：从 0 出发概率均分 p/5，从某管出发分给相邻两管各 p/2，未命中回 0；**状态转移检查间隔取 0.03–0.05 s 的均匀随机**（原文说明：固定间隔在「几乎必中」时会不自然）。
   **来源**：[Lukkari & Välimäki, *Modal Synthesis of Wind Chime Sounds with Stochastic Event Triggering*, NORSIG 2004](http://legacy.spa.aalto.fi/sig-legacy/norsig2004/publications/61_LUKKA.PDF)。
   **证据类型**：[论文]（含真实采样分析）。**置信度**：高。
   **换算到 44.1 kHz（研究者计算）**：`R_input = 0.97^(11025/44100) = 0.9924`；`R_decay = 0.9999^(11025/44100) = 0.999975`。T60 与频率是物理量，**不随采样率变**，但极点半径 R 必须按新 fs 重算。
   **重要提醒**：实测管模态比约 `1 : 2.685 : 5.075 : 8.036 : 11.44`，**不等于**理想自由–自由梁的 `1 : 2.756 : 5.404 : 8.933 : 13.34`（[drishan.com 模态条](https://drishan.com/writing/three-instruments-in-faust/)）。直接套理想梁比会得到「塑料音」；要「像金属管」请用上表实测值，要「像金属板/木琴」才用理想梁比。

3. **结论：敲击硬度 = 接触时长，不是音量、也不是一个低通滤波器的截止频率。** 原文：「strike hardness is a *contact time*, not a volume. The strike is a raised-cosine force pulse between **0.2 ms（硬槌）** and **3.2 ms（软）**, and a pulse that long simply can't push on a mode whose period is shorter than the contact.」同时打击位置按 `|sin((k+1)πx)|` 加权各模态（中心敲击消掉偶次模态）。模态条设计/实测对照：440.0 Hz 设计 T60 10.00 s → 实测 10.02 s；1212.9 Hz 4.02 s → 4.02 s；2377.7 Hz 2.20 s → 2.19 s。
   **来源**：[Three instruments in sixty lines each（Faust 物理建模，含实测对照）](https://drishan.com/writing/three-instruments-in-faust/)。
   **证据类型**：[评测]（个人技术文章，但给出可复算的设计/实测对照）。**置信度**：中（未复核其代码仓库）。
   **另一条硬教训（原文）**：「a ringing resonator's state lives inside its filter coefficients, and you cannot move the poles without moving the sound already inside them」——**每个音/每个声部必须独立的模态库**，不能靠改系数「移调」。

4. **结论：硬碰撞的「可信」来自微碰撞脉冲串，而非单个非零样本。** van den Doel 等：「非常硬」的碰撞（如大理石落地）单次接触约 50 μs，但「such contacts sound too *clean* in practice when represented by a single non-zero sample」；实测显示硬冲击存在极快的接触分离/再碰撞序列，作者用**前 4 个模态共振频率上的短脉冲串**模拟，**微碰撞在所研究物体上发生于 15 ms 内**，听感「very convincing」。另外：刮擦/滑动用**分形噪声（功率谱 ∝ ω^β，β 与分形维数 D 的关系 `D = β/2 + 2`）**驱动谐振器；实测光滑塑料的 D ≈ 0.88；滚动声用同一模型但**额外加一个可调截止的低通**（球越大只「感觉得到」越大的表面结构）。
   **来源**：[van den Doel, Kry & Pai, *FoleyAutomatic*, SIGGRAPH 2001](http://www.cs.ubc.ca/~kvdoel/publications/foleyautomatic.pdf)（§4.1 Impact、§4.2 Scraping/Sliding、§4.3 Rolling）。
   **证据类型**：[论文]。**置信度**：高。
   **性能参照（原文 §5）**：在 **900 MHz Pentium III**、纯 Java、20 ms 块向量化下，可实时合成约 **800 个模态 @ 44.1 kHz**。→ 现代 x86 上 6 轨 × 几十个模态的预算极其宽裕（研究者推断）。

5. **结论：Karplus–Strong 的「安全增益」陷阱。** 一段社区风铃实现的故障原因是：反馈回路里的阻尼滤波器用了默认 `Q = 1` 的二阶低通，而**二阶低通在截止处有 1.1547× 的峰值**，于是「安全地小于 1」的 0.965 反馈增益实际往返增益是 **1.114**，每次敲击都以约 11%/圈 增长。
   **来源**：[zzstoatzz.io/chimes README（检索摘要）](https://tangled.org/zzstoatzz.io/chimes/raw/156156288536fe48cc5686dbd6daf91223ba51fc/README.md?download=1)。
   **证据类型**：[社区反馈]（**仅来自搜索结果摘要，本轮未直读原文 → 待核实**）。**置信度**：低–中。
   **可直接核对的算术（研究者计算）**：二阶低通在 ω0 处的幅值增益 `|H| = Q`（当 Q>0.707 时出现峰值，峰值高度 `Q/√(1−1/(4Q²))`，Q=1 时 = 1.1547）。**本项目不涉及 KS，但如果将来加拨弦/弦乐轨，必须先验证往返增益 < 1。**

6. **结论：biquad 系数公式应统一到 RBJ/W3C 版本，且要区分两种带通。** 「constant 0 dB peak gain」BPF：`b0 = α`, `b1 = 0`, `b2 = −α`, `a0 = 1+α`, `a1 = −2cos ω0`, `a2 = 1−α`，`α = sin ω0/(2Q)`；「constant skirt gain, peak gain = Q」BPF：`b0 = sin ω0 / 2 = Qα`。现有 `BiquadBp::process` 用的是前者（`b0 = α/a0`、`b2 = −α/a0`），**正确**。
   **来源**：[W3C Web Audio API — Audio EQ Cookbook（RBJ 授权改编）](https://www.w3.org/TR/audio-eq-cookbook/)。
   **证据类型**：[官方文档]。**置信度**：高。
   **性能问题（研究者计算）**：现有实现**每样本**重算 `w0.sin()`、`w0.cos()`、`sin/(2q)` 与两次除法。6 轨全开时每帧约 12–13 个 biquad（rain 2、fireplace 2–3、breeze 4、train 4），即 **约 26 次三角函数 + 26 次除法 / 帧 ≈ 115 万 trig / 秒 + 115 万 div / 秒**。把系数更新降到控制率（每 32 样本）可把这部分开销降到 1/32。

7. **结论：粉噪的两种做法与「只在 44.1 kHz 成立」的限制。** Paul Kellet 精修滤波器（项目所用）原文：「accurate to within **±0.05 dB above 9.2 Hz (44100 Hz sampling rate)**. Unity gain is at Nyquist」；经济版精度 ±0.5 dB。RBJ 的三极点三零点方案在 `0.0009·nyquist – 0.9·nyquist` 的 10 个倍频程内 ±0.3 dB。Voss–McCartney（McCartney 的树形重排 + 额外一路逐样本白噪）上端有 sin(x)/x 零点问题，需补一路等幅白噪。
   **来源**：[Robin Whittle, *Pink noise*（汇总 Kellet / RBJ / McCartney / Burk 的原始帖子）](https://www.firstpr.com.au/dsp/pink-noise/)。
   **证据类型**：[官方文档]（原始 music-dsp 帖子汇编；Whittle 声明「most or all of the work presented here has been placed in the public domain by its creators」）。**置信度**：高（系数与原文一致）。
   **注意**：页面作者明确要求不要镜像/转载该页内容；**引用系数本身（出自 Kellet 的公开域帖子）没问题，但不要把该页复制进仓库**。

8. **结论：没有权威标准规定「环境声床相对语音的压低量」。** 本轮未找到任何标准给出 ducking 深度或时间常数。EBU R 128（v5，2023-11）只规定节目响度与真峰值，不涉及声床/前景比。
   **来源**：[EBU R 128 (2023-11)](https://tech.ebu.ch/docs/r/r128.pdf)。**证据类型**：[官方文档]。**置信度**：高（对「不存在」这一判断为中——本轮检索能力受限）。
   **本轮已核实的响度数字**：节目响度目标 **−23.0 LUFS**（实况允许 ±1.0 LU；QC 工作流允许 ±0.2 LU）；**最大真峰值 −1 dBTP**（测量容差 ±0.3 dB，带宽限 20 kHz 时）；测量须用符合 ITU-R BS.1770（含式(7) 的门限）与 EBU Tech 3341 的表。流媒体补充文件 **R 128 s2「Loudness in Streaming」本轮 404，未取得 → 待核实**。

### B. Rust 音频栈的当前事实（版本、许可、API）

9. **结论：rodio 已到 0.23.0，项目钉在已被 yank 的 0.20。** crates.io API 事实：
   - `rodio` **0.23.0**（发布 2026-10-11），`rust_version = 1.87`，`MIT OR Apache-2.0`；默认 features = `["playback","recording","flac","mp3","mp4","vorbis","wav","dither"]`；依赖 `cpal ^0.18.2`、`symphonia ^0.5.5`、`dasp_sample ^0.11`、`num-rational ^0.4.2`、`thiserror ^2`，可选 `rtrb ^0.3.2`（录音）、`crossbeam-channel`、`rand ^0.10` + `rand_distr ^0.6`（`noise` feature）；**dev-dependency 含 `divan ^0.1.14`**（基准测试工具）。
   - `rodio` **0.20.0 状态 yanked**（2024-11-08 发布同日被 yank）；0.20.1 未 yank。`crates/desktop/Cargo.toml` 写 `rodio = { version = "0.20", default-features = false, features = ["wav","vorbis","mp3"] }`，Cargo 语义版本会解析到 **0.20.1**，所以当前构建不会失败，但已经落后 **3 个大版本**。
   **来源**：[crates.io API rodio](https://crates.io/api/v1/crates/rodio)、[rodio 0.23.0 dependencies](https://crates.io/api/v1/crates/rodio/0.23.0/dependencies)、`crates/desktop/Cargo.toml`。
   **证据类型**：[官方文档]（crates.io API）+ [一手源码]。**置信度**：高。

10. **结论：cpal 0.18.2 已支持 WASAPI 默认流自动重路由（R03 的「待核实」已可关闭）。**
    - 0.18.0（2026-06-06）Added/Changed：**「WASAPI: Default output and input streams now automatically reroute when the system default device changes; stream error callback receives `ErrorKind::DeviceChanged`」**；实现方式在 `device.rs` 中可见：默认设备走 `ActivateAudioInterfaceAsync` + `DEVINTERFACE_AUDIO_RENDER` / `DEVINTERFACE_AUDIO_CAPTURE` **虚拟默认设备 GUID**，由 Windows 音频引擎自动重路由，并配一个 `DefaultDeviceMonitor`。
    - 0.18.2（2026-08-16）Fixed：**「WASAPI: Default device changes no longer report `DeviceChanged`, which wrongly implied the stream had rerouted automatically」**（撤回错误上报）。
    - master Unreleased Fixed：**「WASAPI: Revert "Default device changes no longer report `DeviceChanged`" as it was misinformed」**（又改回上报）。
    - 0.18.0 其它相关：**流不再在 `build_*_stream()` 后自动启动，必须显式 `play()`（master 已改名 `start()`）**；默认配置**优先 48 kHz**、其次 44.1 kHz、再设备最大值；新增 `realtime` feature（音频线程实时优先级，WASAPI 用 MMCSS）；统一错误类型 `ErrorKind`（含 `DeviceChanged` / `DeviceBusy` / `RealtimeDenied` / `DeviceNotAvailable`）；`DeviceTrait`/`StreamTrait` 要求 `Send + Sync`。
    - master Unreleased（**尚未确认随哪个版本发布**）：`CallbackInfo::xrun()` 报告缓冲区欠载/过载；`StreamTrait::stop` 优雅排空后停止。
    **来源**：[cpal CHANGELOG（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/CHANGELOG.md)、[cpal `src/host/wasapi/device.rs`（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/src/host/wasapi/device.rs)。
    **证据类型**：[一手源码] + [官方文档]。**置信度**：高（0.18.0 / 0.18.2 条目）；master Unreleased 条目=**待核实**。

11. **结论：项目里的 `ensure_wasapi_mta_anchor()` 补丁在 cpal 0.18 仍然必要——底层结构没变。** master 的 `src/host/com.rs` 仍是 `thread_local!` + `CoInitializeEx(None, COINIT_APARTMENTTHREADED)`，并在注释里写明「Try to initialize COM with STA by default to avoid compatibility issues with the ASIO backend … or winit」；`device.rs` 里 `get_enumerator()` 仍是 `ENUMERATOR.get_or_init(...)` 的**进程级 OnceLock 单例**，且注释写「COM initialization is thread local, but we only need to have COM initialized in the thread we create the objects in」。
    **来源**：[cpal `src/host/com.rs`（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/src/host/com.rs)、[cpal `src/host/wasapi/device.rs`（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/src/host/wasapi/device.rs)、`crates/desktop/src/soundscape.rs::ensure_wasapi_mta_anchor`。
    **证据类型**：[一手源码]。**置信度**：高（master 现状）；**cpal 0.18.2 发布版是否与 master 一致 = 待核实**（本轮只读到 master 分支）。

12. **结论：rodio 0.21–0.23 里有 4 条直接命中本项目的变更。**
    - 0.21.0 Fixed：**「Pink noise was not correctly distributed on sampling rates other than 44100 Hz」**；「An issue with `SignalGenerator` that caused it to create increasingly distorted waveforms over long run times has been corrected (#201)」。
    - 0.21.0 Breaking：`Source::current_frame_len()` **改名为 `current_span_len()`**（项目实现了前者 → 升级必改）；`OutputStreamBuilder` 为唯一初始化入口；`Sink::try_new` → `connect_new`；`DynamicMixer` → `MixerSource`；新增 `Source::amplify_decibel()`、可调输出缓冲大小。
    - 0.22.0：新增 **`Resample` 高质量重采样源**，`SampleRateConverter` **被标记废弃**并改用 `Resample`；新增 `Red` 噪声源（比 `Brownian` 更实用）；`dither` feature（TPDF/RPDF/GPDF/HighPass）；**大改名**：`OutputStream` → `MixerDeviceSink`、`OutputStreamHandle` 移除、`StreamError` → `OsSinkError`、`Sink` → `Player`。
    - 0.22.2 Fixed：不再使用系统默认音频缓冲大小（0.22 引入的 cpal 升级导致设置不当会破坏播放），改为设置安全缓冲时长。
    - master Unreleased：**「Default sample rate changed from 44.1 kHz to 48 kHz consistently」**、`open_sink_or_fallback` 先试 48 kHz 再 44.1 kHz、新增 `Source::resample` + `ResampleConfig`、新增 `DEFAULT_SAMPLE_RATE = cpal::SAMPLE_RATE_48K`、改进 AGC（快约 25%，音量变化更稳）。
    **来源**：[rodio CHANGELOG（master）](https://raw.githubusercontent.com/RustAudio/rodio/master/CHANGELOG.md)。
    **证据类型**：[一手源码]。**置信度**：0.21/0.22 条目=高；**Unreleased 条目=待核实**（该 CHANGELOG **没有 0.23.0 章节**，无法判断 Unreleased 段是否已随 0.23.0 发布）。

13. **结论：其余 crate 现状。**
    - `fundsp` **0.23.0**（2026-01-07），`MIT OR Apache-2.0`，edition 2024，features = `std` / `files`（symphonia）/ **`fft`（`fft-convolver`）** → **卷积混响现成可用**。适合做「共享混响总线」和滤波器图，但引入它意味着重写现有 DSP 风格（研究者判断）。
    - `biquad` **0.6.0**（2026-03-22），`MIT OR Apache-2.0`，edition 2024，`no_std`，仅 679 行 —— 若只想换掉手写 biquad，这是最轻的选项。
    - **`sos` 在 crates.io 上不是 DSP 库**：`sos 0.18.0`（2026-10-14）的描述是「Distributed, encrypted database for private secrets」。**任务里点名的「sos」二阶节滤波器 crate 在 crates.io 上不存在同名物 → 请勿按名引入。**
    - `synthesis-theory`（docs.rs）：Rust/Python/WASM 三语言一致的 `modal_chime` / `karplus_strong` / `fm_bell` / `soft_voice`，`BAR_MODES = 1 : 2.756 : 5.404 : 8.933`（自由梁），`karplus_strong` 默认 `decay = 0.996`、`pluck_brightness_hz = 2000`，并给出**音高偏差公式** `f = sr/(N + 1/2)`（440 Hz @ 44.1 kHz 实测 438.806 Hz，−4.70 cents；880 Hz −13.30 cents；1760 Hz −30.35 cents）。**这是理想梁/拨弦模型的参考实现，不适合风铃管（见发现 2）。**
    **来源**：[crates.io API fundsp](https://crates.io/api/v1/crates/fundsp)、[crates.io API biquad](https://crates.io/api/v1/crates/biquad)、[crates.io API sos](https://crates.io/api/v1/crates/sos)、[docs.rs synthesis-theory](https://docs.rs/synthesis-theory/latest/synthesis_theory/index.html)。
    **证据类型**：[官方文档]。**置信度**：高。

### C. 版权与参考项目

14. **结论：myNoise 是「录音 + 真人演奏」，不是程序化合成，且明确不可再授权——本项目的程序化路线是唯一干净的路线。** 官方 Legal 页原文：
    - 「The sound generators on this website are provided for **personal/private use only**. All other uses are prohibited, unless otherwise specified.」
    - 「Can I use your sounds for my own project? **No, not without licensing.** … they are not readily available to use for commercial projects or any other public use.」
    - 「**myNoise is NOT a source of CC-BY sounds**; trying to license myNoise contents in exchange for links or credits will NOT work.」
    - 「Is myNoise using AI? In short, no. Not for the audio. **Nature sounds are recorded in the field, and musical soundscapes are played by real musicians.**」
    - 技术栈：「does not rely on any proprietary technology, but requires a browser that is compatible with the Web Audio API」。
    **来源**：[mynoise.net/about.php（Legal 段）](https://mynoise.net/about.php)。**证据类型**：[官方文档]。**置信度**：高。
    **可迁移的只有 UX**（R03 已记录 10 滑块按频率排序 / iEQ 校准 / 每滑块一条 stem），**音频与代码都不可用**。

15. **结论：本轮未找到可直接复用的「开源程序化自然声景」仓库。** 因检索全程 429，未能枚举 GitHub。已知可复用的是**算法论文与公开域滤波器系数**（van den Doel 2001/2005、Lukkari & Välimäki 2004、Kellet 系数、RBJ 公式），它们的**论文文字有版权、但公式与系数可自由实现**（研究者判断；Kellet 部分页面声明为 public domain）。**Noisli / A Soft Murmur / Tide 的授权条款本轮未取得一手页面 → 待核实。**

---

## 可直接落地的规格

### 1. 6 轨声景参数表 v2

> 通用约定（全部 6 轨）：采样率**跟随设备**（先按 48 kHz 实现，粉噪按目标 fs 重新设计，见 §2.1）；每轨**离线测 integrated loudness（ebur128 + BS.1770 门限）后烘焙 make-up gain**，使 6 轨单独播放时都落在 **L0 = −23.0 LUFS**；母线真峰值 **≤ −1 dBTP**（R128 v5 原文）；多轨叠加沿用现有 `1/√(Σg²)` 功率归一（6 轨全开 ≈ 仍为 L0，实测为 −15.2 LUFS 而未归一）。

| 轨 | 噪声源 | 滤波链 | 调制 / 事件 | 目标响度 | 立体声策略 |
|---|---|---|---|---|---|
| **细雨 Rain** | ① 气泡群（主）② 粉噪铺底（辅） | ① **不做带通**：每气泡是一个二阶谐振器，频率 `f = 3/r`、阻尼 `d = 0.043f + 0.0014f^1.5`，幅度 `a = D·r^1.5`，`D = u^10`；② 铺底用粉噪 → 一阶低通（现状 `lp += (p−lp)·0.30` 保留）+ 一路 2.4–2.6 kHz 带通「空气」（现状保留） | **N = 50 档半径对数分布 `r ∈ [0.5 mm, 7 mm]` → `f ∈ [428 Hz, 6 kHz]`**；每档独立 **Poisson**（`Δ = −ln(u)/λ_k`）；`λ̄_k = 1/r^γ`，**γ = 5（雨）**；总速率 **Λ = 1000/s（细雨）**；上浮升调 `σ = ξ·d`，**ξ = 0.1**，仅 `D > 0.9` 的气泡启用（riseCutoff 0.9） | −23 LUFS；单轨 RMS 现状 0.14–0.38（−17…−8.4 dBFS），需统一 | 每气泡随机声像 `pan ∈ [0.1, 0.9]`（现状保留）；铺底保留现有 0.85/0.15 交叉混合；**新增共享混响发送（见 §2.4）** |
| **壁炉 Fireplace** | ① 褐噪/粉噪暖流（主）② **模态木质爆裂**（辅） | ① 现状保留（`brown·0.993` 泄漏积分 + 420/450 Hz 带通 Q≈0.95 + `lp` 系数 0.10）；② **爆裂改为「脉冲串激励 4 模态木质谐振器」**：`f = [310, 742, 1380, 2210] Hz`（研究者设定的木块量级，**待用真实录音标定**），T60 = `[0.09, 0.05, 0.03, 0.02] s`，增益 `[1.0, 0.62, 0.35, 0.18]`；激励为 **15 ms 内的 4 个模态频率上的短脉冲串**（FoleyAutomatic §4.1） | 爆裂事件 **Poisson**（`Δ = −ln(u)/λ`），**λ = 6/s**（现状 3.3–13/s 均匀间隔）；每次爆裂幅度 `A = u^3`（重尾：多数很轻、偶有响的「啪」）；暖流保留现有 `flutter = 0.80 + 0.14·sin(2.1t) + 0.06·cos(4.7t)`，**再叠一个 0.07 Hz 的极慢 LFO（±15%）**避免周期可辨 | −23 LUFS | 暖流：L/R 独立粉噪 + 0.8/0.2 交叉（现状）；爆裂：每次随机 `pan ∈ [0.15, 0.85]`，**同一爆裂的 4 个模态共用一个 pan**（避免模态被拆到两侧） |
| **微风 Breeze** | 粉噪 ×2 路 | 现状双带通（体 360–390 Hz Q=1.2、叶 1280–1340 Hz Q=1.1）**保留**；**新增：Q 也随 LFO 慢变**（Q ∈ [0.9, 1.6]），风「紧」与「松」交替 | 体/叶的中心频率 LFO 保留，但把现有 `sin(0.34t)`+`cos(0.17t)` 换成**两个不可公约周期**（如 0.31 Hz 与 0.173 Hz），避免 ~10 s 后听出循环；叶层增益 LFO 幅度从 ±35% 提到 ±50% | −23 LUFS | **Mid/Side 展宽**：`M = (L+R)/2`、`S = (L−R)/2`，`S` 通道额外 +3 dB 且对 S 做 1.2 kHz 高通（避免低频相位问题）；现有 L/R 独立粉噪已提供 decorrelation，保留 |
| **星穹 Cosmos** | ① 5 管模态风铃（主）② 现有大九和弦 pad（辅） | ① **Lukkari 实测表**（发现 2）**整体上移 2 倍**（→ 基频 439.6 / 491.6 / 587.8 / 663.2 / 732.2 Hz）以贴合「水晶」而非「低音」；模态增益 `[0.0787, 0.1849, 1.0000, 0.0136, 0.0275]`；T60 `[40, 7, 2, 1, 0.5] s`（上移后 T60 建议按 `[18, 6, 2, 1, 0.5]` 缩短，**研究者设定**）；激励 `x(k) = a·0.9924^k·n_k`，20 ms 突发；`a = √E + 0.1`；② pad 保留现有 5 分音 + `breath` LFO | **Lukkari 能量状态机**：`E_n = 0.999975·(E_{n−1} + T_s·f_wind(t))`，`p(E) = 1/(1 + 99·exp(−2E))`；状态 = 中心 + 5 管（0→各 p/5；管→相邻两管各 p/2；未命中→0）；**转移检查间隔 0.03–0.05 s 均匀随机**；风力 `f_wind(t)` 用 0.05–0.2 Hz 的慢随机游走，幅度 0–2 | −23 LUFS（pad 与铃分开测，再合成） | **每管固定声像**（5 管在 −0.6 / −0.3 / 0 / +0.3 / +0.6），**不要每次随机**——同一根管必须总在同一位置，否则失去「物体」感；pad 保留现有 L/R 失谐（130.81/131.05 等） |
| **海轨 Train** | 粉噪 + 褐噪 | 现状保留（车厢滚动 220/235 Hz Q=0.85；潮汐 780–1100 Hz Q=0.8） | 潮汐周期从固定 7 s（`0.90 rad/s`）改为 **6.5–8.5 s 随机游走**；轨缝双脉冲保留 1.45 s 周期（列车本来就周期），但**每次双脉冲幅度 ±2 dB 随机、间隔 ±15 ms 抖动** | −23 LUFS | 现状 L/R 独立 + 0.72/0.58 混合保留；`clack` 现状 L 0.92 / R 1.08 保留（轻微偏置 = 列车在右前方） |
| **琴韵 Piano** | 无噪声；模态/加法合成 | **每音 3 个分音**（1、2、3 次，幅度 1 / 0.24 / 0.06 —— 沿用现有 `advance_pings(warm_overtone=true)` 的比例）+ **上分音轻微拉伸**（`f_k = k·f0·√(1 + B·k²)`，**B 待用真实电钢/钢琴标定**）+ **接触时长低通**：软槌 = 升余弦力脉冲 **2.4 ms**（0.2 ms 硬 / 3.2 ms 软之间），实现为「周期短于接触时长的模态根本不被激励」 | 音符间隔保留 0.85–1.35 s，但改为**对数均匀**（避免算术均匀在中间值堆积）；和弦进行 Fmaj7→G6→Em7→Am7 保留；**每音 T60 按音高递减**：`T60 = 2.4 s × (440/f0)^0.35`（研究者设定；现状固定 0.999935 → 2.41 s） | −23 LUFS | 现状 `pan ∈ [0.24, 0.76]` 保留；**新增：每音独立 3 分音模态库**（发现 3 的「一个声部一个模态库」原则）；pad 保留现有 L/R 失谐 |

### 2. 关键实现片段

**2.1 粉噪按采样率重设计（48 kHz 场景）**

Paul Kellet 系数是 44.1 kHz 专用的。若跟随设备到 48 kHz，两条路：

```rust
// 方案 A（推荐）：把一阶节的极点按 fs 重标定，再重新拟合权重
// 原始 44.1 kHz 系数对（极点 p，输入增益 g）：
//   (0.99886, 0.0555179) (0.99332, 0.0750759) (0.96900, 0.1538520)
//   (0.86650, 0.3104856) (0.55000, 0.5329522) (-0.7616, -0.0168980)
// 极点重标定：p' = p.powf(44100.0 / fs)
let k = 44100.0 / fs as f64;
let p0 = 0.99886_f64.powf(k); // 48 kHz → 0.9989525
// 注意：增益权重 g 与 0.5362 / 0.115926 尾项也需重拟合，
// 单纯改极点只会得到「近似粉噪」，必须在目标 fs 下重新跑 ±0.05 dB 平坦度验证。

// 方案 B（更稳）：与采样率无关的 Voss–McCartney（McCartney 树形重排）
// 每样本只更新一路（由计数器尾零个数决定），并额外加一路等幅白噪填补 sin(x)/x 零点。
// 尾零数 = trailing_zeros(counter)；第 i 路每 2^(i+1) 个样本更新一次。
```

**2.2 气泡（雨滴）谐振器——O(1)/模态/样本**

```rust
// van den Doel 2005：ι(t) = a·sin(2πft)·e^(−dt)，f = 3/r，d = 0.043f + 0.0014f^1.5
struct Bubble { // 二阶谐振器（等价于 Lukkari 式(4)）
    r: f64, a1: f64, a2: f64, b0: f64, y1: f64, y2: f64, gain: f32, pan: f32, alive: bool,
}
impl Bubble {
    fn spawn(&mut self, radius_m: f64, amp: f32, pan: f32, fs: f64) {
        let f  = 3.0 / radius_m;                       // Minnaert
        let d  = 0.043 * f + 0.0014 * f.powf(1.5);     // 频率–阻尼关系（关键！）
        let w0 = std::f64::consts::TAU * f / fs;
        let rr = (-d / fs).exp();                      // 极点半径
        self.a1 = -2.0 * rr * w0.cos();
        self.a2 = rr * rr;
        self.b0 = amp as f64 * (1.0 - rr * rr).sqrt(); // 归一化到初始幅度
        self.y1 = 0.0; self.y2 = 0.0; self.pan = pan; self.alive = true;
    }
    #[inline] fn tick(&mut self, exc: f64) -> f32 {    // exc 仅在触发瞬间非零
        let y = self.b0 * exc - self.a1 * self.y1 - self.a2 * self.y2;
        self.y2 = self.y1; self.y1 = y;
        if y.abs() < 1e-5 { self.alive = false; }
        y as f32
    }
}
// Poisson 事件：Δ = -ln(u)/λ（u ∈ (0,1]），而不是 A + rand % B
let delta = (-(1.0 - rng.unit() as f64).ln() / lambda * fs as f64) as u64;
self.next_event_frame = frame + delta.max(1);
```

**2.3 风铃模态库（每管 5 模态，每声部独立）**

```rust
const TUBE_HZ: [[f32; 5]; 5] = [
    [219.8, 590.2, 1115.4, 1766.2, 2513.9],
    [245.8, 657.6, 1239.2, 1955.3, 2773.1],
    [293.9, 782.4, 1465.2, 2311.8, 3278.8],
    [331.6, 875.5, 1633.0, 2576.5, 3654.2],
    [366.1, 967.5, 1794.2, 2831.0, 4015.1],
];
const MODE_GAIN: [f32; 5] = [0.0787, 0.1849, 1.0000, 0.0136, 0.0275];
const MODE_T60:  [f32; 5] = [40.0, 7.0, 2.0, 1.0, 0.5];   // 秒
// 极点半径：R = 10^(-3 / (T60 * fs))
// 谐振器：H(z) = G·A0·(1 − z⁻²)/(1 − 2R·cosθ·z⁻¹ + R²·z⁻²)
//   cosθ = (2R/(1+R²))·cos(ω0)，A0 = (1+R²)·sinθ
// 激励：x(k) = a·Rin^k·n_k，20 ms 突发；fs=44100 时 Rin = 0.9924；a = √E + 0.1
// 触发：E_n = 0.999975·(E_{n−1} + Ts·f_wind)，p(E) = 1/(1 + 99·exp(−2E))
// 状态转移检查间隔：0.03–0.05 s 均匀随机
```

**2.4 共享混响总线（当前完全没有空间感）**

现有 6 轨全部**干声直出**，这是「廉价」的最大单一来源。建议加一条共享发送：

| 参数 | 建议值 | 依据 |
|---|---|---|
| 拓扑 | 4 路延迟线 FDN **或** `fundsp 0.23` 的 `fft` feature（`fft-convolver`）卷积混响 + 程序生成 IR | fundsp 0.23 features 含 `fft`（[crates.io](https://crates.io/api/v1/crates/fundsp)） |
| 预延迟 | 18–25 ms | 研究者设定（无来源） |
| RT60 | 雨/风/海：**1.4 s**；壁炉/星穹/琴：**2.2 s** | 研究者设定；RT60→极点半径用 `R = 10^(−3/(T60·fs))`（Lukkari 式(7)） |
| 高频阻尼 | RT60 在 8 kHz 处衰减到 0.5×（木材/布艺书房感） | 研究者设定 |
| 发送量 | 雨 0.12 / 壁炉 0.20 / 微风 0.10 / 星穹 0.35 / 海轨 0.15 / 琴 0.28 | 研究者设定 |
| 混响返回 | 100% 湿信号**只进 Mid**（不做 Side），避免宽度失控 | 研究者设定 |
| **具体延迟线调谐长度** | **待核实**（Freeverb / FDN 经典调谐本轮未取得一手来源，不写死数字） | — |

**2.5 响度、峰值与 ducking**

| 项 | 建议 | 依据 |
|---|---|---|
| 单轨目标 | **−23.0 LUFS**（integrated，BS.1770 门限），离线测后烘焙 make-up gain | [EBU R 128 v5](https://tech.ebu.ch/docs/r/r128.pdf) |
| 母线真峰值 | **≤ −1 dBTP**（4× 过采样测量） | 同上 |
| 现状问题 | 单轨 RMS 断言区间 `0.14..=0.38` 允许 **8.7 dB 的轨间差异**；且 `tanh(1.38·x)·0.86` 硬顶在 0.86（−1.31 dBFS），**tanh 作用在乐音轨（琴/星穹）上会生成奇次谐波与混叠**（无过采样） | `crates/desktop/src/soundscape.rs` 测试与 `synthesize_frame` |
| 建议 | 去掉母线 tanh，改用 **前视限幅器**（5 ms 前视、50 ms 释放）；或至少**只对噪声轨做 tanh，乐音轨走线性 + 独立限幅** | 研究者判断 |
| TTS ducking 深度 | 现状 `set_ducking(true) → 0.24`（**−12.4 dB**），`smoothed_duck += (target−smoothed)·0.0012` → **τ = 833 样本 = 18.9 ms，95% 到位 57 ms** —— 太快，会「抽吸」。建议：**−18 dB**（0.126）、**attack 400 ms / hold 600 ms / release 2500 ms**，指数曲线 | **无标准出处，本条为研究者设定**；R128 不涉及声床比 |
| 声床–语音比 | 建议用 `ebur128` 测 TTS 段 integrated loudness `L_tts`，声床目标 = `L_tts − 18 LU`（而不是固定 0.24） | 研究者设定 |
| 推子/配方切换 | 现状 `smoothed_gains[i] += (target − g)·0.0025` → **τ = 400 样本 = 9.1 ms，95% 到位 27 ms**；配方切换几乎是瞬切。建议 **τ = 400 ms**（系数 `5.67e-5`），单轨拖动保持快响应 | 研究者计算 |

**2.6 实时性与 CPU 预算**

| 项 | 数字 | 依据 |
|---|---|---|
| 6 轨全开的三角函数调用 | **约 65 次/帧**（13 个 biquad × 2 = 26；cosmos pad 10；breeze 9；piano 4；train 2；pings 最多 12）≈ **287 万次/秒 @ 44.1 kHz** | 研究者计算（读 `soundscape.rs` 逐函数统计） |
| 其中可省部分 | biquad 系数重算占 **26/65 ≈ 40%**；降到 32 样本控制率后省约 **110 万次 trig/秒** | 同上 |
| 估算占用 | 约 **4–8% 单核**（按 15–25 ns/trig 估）；48 kHz 再 ×1.09 | 研究者估算，**未实测** |
| 参考上限 | 900 MHz Pentium III 纯 Java 可实时跑 **800 个模态 @ 44.1 kHz** | FoleyAutomatic §5 |
| 气泡群成本 | 50 档 × 每档 1 个二阶谐振器 ≈ 50 × 44100 × ~6 flops ≈ 13 M flops/s | 研究者计算 |
| 风铃成本 | 5 管 × 5 模态 = 25 谐振器/次敲击，3 次重叠 = 75 谐振器 ≈ 20 M flops/s | 研究者计算 |
| 观测手段 | cpal master `CallbackInfo::xrun()` 报欠载（**待核实是否已发布**）；rodio 0.21+ 可调输出缓冲大小；rodio 0.23 自带 `divan` dev-dependency 可做基准 | cpal / rodio CHANGELOG |
| 线程安全 | 现有 `AtomicU32` 存 `f32::to_bits` + `Ordering::Relaxed` 的做法在音频线程上**安全且无锁**，继续沿用；**不要**在音频线程里加 `Mutex`、不要分配 | `soundscape.rs`（一手源码） |
| 采样率 | **去掉 `const SAMPLE_RATE: u32 = 44_100` 硬编码**：`Source::sample_rate()` 应返回设备实际采样率；cpal 0.18 默认优先 48 kHz，rodio master 默认也改 48 kHz | cpal / rodio CHANGELOG |

---

## 三条「听起来廉价」的避坑清单

1. **【事件节奏】均匀间隔 + 固定最小间隔 = 节拍器。**
   现状：`next_event_frame = frame + 3_200 + rng % 9_800`（雨）、`+ 3_400 + rng % 13_500`（柴）、`+ 28_000 + rng % 44_000`（星穹）、`+ 36_000 + rng % 22_000`（琴）——**全部是「固定下限 + 均匀分布」**，既不是 Poisson 也不是指数。真实液体声是**每档半径一个独立 Poisson 过程**（van den Doel 2005 §5）；风铃用「能量状态机 + 0.03–0.05 s 均匀随机检查间隔」（Lukkari §2.2）。
   **判据**：把事件间隔画成直方图，若呈「平顶 + 硬左边界」就是廉价；应呈指数衰减。
   **修法**：`Δ = −ln(u)/λ`；并让 λ 本身被慢 LFO 调制（雨势起伏）。

2. **【音色线索】频率与阻尼脱钩、只有单模态、没有敲击瞬态。**
   现状：`VoicePing` 是**单个正弦 + 每样本常数 decay**（`0.9985` / `0.99991` / `0.999935`），即 T60 与频率无关；`advance_pings()` 无任何敲击瞬态；`step_fireplace` 的爆裂是「带通白噪 × 指数包络」（`bp_hi_l` Q=1.8，`env *= 0.990` → T60 = **15.6 ms**），是「嘶」不是「啪」。
   **为什么廉价**：van den Doel 明确指出「识别指数衰减正弦为气泡」的两个线索之一就是 **f–d 关系** `d = 0.043f + 0.0014f^1.5`；固体材质也由 f–d 关系编码（引 Klatzky et al. 2000）。Lukkari 的实测风铃有 5 个模态且第 3 模态占绝对主导（增益 1.000 vs 第 1 模态 0.0787）。FoleyAutomatic 指出单个非零样本「too clean」，需要**前 4 个模态频率上的 15 ms 内微碰撞脉冲串**。
   **修法**：按 §1 表与 §2.2/2.3 重写；爆裂改「脉冲串 → 4 模态木质谐振器」。

3. **【空间与动态】全干声 + 母线 tanh + 过快的自动化。**
   现状：6 轨**无任何混响/早期反射**；母线 `(x·1.38).tanh()·0.86` 把乐音轨（琴、星穹 pad）也送进软削波（奇次谐波 + 混叠，无过采样）；ducking τ = 18.9 ms、推子 τ = 9.1 ms；单轨 RMS 允许 8.7 dB 差异。
   **为什么廉价**：空间感缺失让每个事件都「贴在耳朵上」；过快的 ducking 会听成「抽吸/门限」，过快 的推子让配方切换变成「跳切」。
   **修法**：加共享混响总线（§2.4）；去 tanh 换前视限幅或分轨处理；ducking 改 400 ms / 600 ms / 2500 ms；每轨烘焙 make-up gain 到同一 LUFS。

> **附加避坑（不在 3 条之内但同样致命）**：**粉噪系数与采样率耦合**。若为了跟随设备而改用 48 kHz，Kellet 系数必须重标定（§2.1），否则整条雨/风/海的底噪频谱会偏；rodio 0.21 的修复条目正是同一问题。

---

## 对微光阅读的建议

### P0 立刻做

1. **事件间隔改 Poisson（指数分布）** —— `crates/desktop/src/soundscape.rs`：`step_rain` / `step_fireplace` / `step_cosmos` / `step_piano` 四处 `next_event_frame` 计算。**改动量极小、可听感收益最大。**
2. **雨滴阻尼按频率计算** —— `soundscape.rs::step_rain` 的 `slot.decay = 0.9985` 改为由 `d = 0.043f + 0.0014f^1.5` 推出 `decay = exp(−d/44100)`；并把雨滴频率范围收到 **428 Hz–6 kHz**（对应 r ∈ [0.5, 7] mm）而不是现状 740–1920 Hz 的均匀分布。**这一条直接决定「像不像雨」。**
3. **每轨烘焙 make-up gain 到 −23 LUFS** —— 新增一个离线测试（`#[test]`，不接设备）：用 `ebur128` 逐轨渲染 30 s、测 integrated loudness、输出建议增益表；把增益写进 `SoundscapePreset` 的常量表。**同时把现有测试断言 `rms ∈ [0.14, 0.38]` 改成「与目标 LUFS 相差 ≤ 1 LU」。**
4. **ducking 与推子时间常数** —— `soundscape.rs`：`set_ducking` 目标 0.24 → 0.126（−18 dB）并改用 attack/hold/release 状态机；`smoothed_gains` 系数 0.0025 → 5.67e-5（τ=400 ms），同时保留一个「拖动中」快速通道。落点：`SoundscapeHandle::set_ducking`、`SoundscapeSource::synthesize_frame`。

### P1 值得做

5. **星穹轨改 Lukkari 5 管模态风铃** —— `step_cosmos`：删掉 `PENTATONIC` 单正弦 ping，换成 5 管 × 5 模态 + 能量状态机；每管固定声像。这是「黑曜星穹」从「电子提示音」变成「器物」的关键。
6. **壁炉爆裂改「脉冲串 → 4 模态木质谐振器」** —— `step_fireplace` 的 `crackle` 分支。
7. **加共享混响总线** —— 新增 `ReverbBus`（4 路 FDN 或 fundsp `fft` 卷积），6 轨按 §2.4 的发送量接入；`SoundscapeEventSignals` 的 `piano_pulse` / `crackle_pulse` 继续驱动视觉，不变。
8. **biquad 系数降到控制率** —— `BiquadBp::process` 拆成 `update_coeffs(freq, q)`（每 32 样本调一次）+ `tick(x)`（纯乘加）。预计省掉约 110 万次 trig/秒。
9. **去掉采样率硬编码** —— `const SAMPLE_RATE: u32 = 44_100` 改为运行时字段；粉噪按 §2.1 重设计；`Source::sample_rate()` 返回设备实际值。
10. **升级 rodio → 0.23 + cpal 0.18**（独立工单）—— 收益：默认设备自动重路由、48 kHz 默认、`Resample` 高质量重采样、`amplify_decibel`、`dither`。**代价（必须先评估）**：`current_frame_len` → `current_span_len`；`Sink` → `Player`、`OutputStream` → `MixerDeviceSink`、`StreamError` → `OsSinkError`；`OutputStreamBuilder` 唯一初始化入口；流不再自动启动；MSRV 1.87。**`ensure_wasapi_mta_anchor()` 必须保留**（cpal 0.18 仍是 thread-local STA COM + 进程级 OnceLock 枚举器）。
11. **母线去 tanh** —— `synthesize_frame` 末尾的 `.tanh() * 0.86` 换成前视限幅器，或只对噪声轨做饱和。

### P2 观察

12. **meander / 频率排序 / 一次性校准**（R03 已提，本轮不重复）—— 但注意：一旦引入混响与 per-track LUFS 归一，meander 的幅度应按 **LU** 而非线性增益来定义。
13. **cpal master 的 `CallbackInfo::xrun()`** —— 待发布后接入，用于在设置里显示「音频欠载」诊断（当前无任何欠载可观测性）。
14. **声音 ↔ 主题联动**：`SoundscapePreset::for_theme` 现有 6 条映射；`DESIGN.md` §1.2 的氛围胶囊已把它做成单行控件，**不建议**再加联动开关（会突破首屏预算）。若要做，做成「切换主题时**不自动换声景**，只在胶囊里轻提示一次」。
15. **混音台 UX 的参数显示**：`DESIGN.md` §2.3 已规定「频率与全部音频参数用 tabular-nums」——6 轨推子若显示 dB/LUFS 数值，请沿用该规则。

---

## 与现有实现的差距（对照 DESIGN.md 与代码路径）

| 差距 | 证据（代码 / 文档） | 建议动作 |
|---|---|---|
| 事件间隔是均匀分布而非 Poisson | `soundscape.rs`：`step_rain` (`+3_200 + rng%9_800`)、`step_fireplace` (`+3_400 + rng%13_500`)、`step_cosmos` (`+28_000 + rng%44_000`)、`step_piano` (`+36_000 + rng%22_000`) | P0-1 |
| 衰减与频率脱钩（T60 固定） | `VoicePing.decay` 为常数：`0.9985`（雨，T60≈0.104 s）、`0.99991`（星穹，T60≈1.74 s）、`0.999935`（琴，T60≈2.41 s） | P0-2 / P1-5 |
| ping 是单正弦，无模态、无敲击瞬态 | `advance_pings()`：`fund = (phase·TAU).sin()`，可选 h2/h3（琴），无激励瞬态 | P1-5 / P1-6 |
| 雨滴频率范围与真实气泡不符 | `step_rain`：`freq = 740 + rng·1180`（740–1920 Hz 均匀）；van den Doel 的「水滴」区间是 r 2–7 mm → 428–1500 Hz，且应按 `1/r^γ` 分布 | P0-2 |
| 雨滴事件速率远低于「细雨」 | 现状 3.4–14 事件/秒；van den Doel：Λ ≤ 1000/s 才是「滴水到轻雨」 | P0-2（提高 Λ 与气泡档数） |
| 柴火爆裂是「带通白噪」而非「敲击木质」 | `step_fireplace`：`bp_hi_l.process(rng.signed(), crackle_freq, 1.8) * crackle_env`，`crackle_env *= 0.990`（T60≈15.6 ms） | P1-6 |
| 6 轨全部干声，无混响 / 早期反射 | `synthesize_frame()` 直接 `mix_l += tl * g`，无任何空间处理 | P1-7 |
| 母线 tanh 软削波作用在乐音轨上 | `synthesize_frame()`：`(mix_l * norm * fade * 1.38).tanh() * 0.86` | P1-11 |
| 轨间响度可差 8.7 dB | 测试断言 `rms ∈ [0.14, 0.38]`（−17.1 … −8.4 dBFS） | P0-3 |
| ducking / 推子时间常数过短 | `set_ducking` → `0.24`；`smoothed_duck += (t−s)·0.0012`（τ=18.9 ms）；`smoothed_gains += (t−g)·0.0025`（τ=9.1 ms） | P0-4 |
| biquad 每样本重算系数 | `BiquadBp::process` 内含 `w0.sin()` / `w0.cos()` / `alpha = w0.sin()/(2q)` / 两次除法 | P1-8 |
| 采样率硬编码 44.1 kHz，粉噪系数随之锁死 | `const SAMPLE_RATE: u32 = 44_100`；`PinkFilter` 为 Kellet 44.1 kHz 系数 | P1-9 |
| rodio 落后 3 个大版本且 0.20.0 已 yank | `crates/desktop/Cargo.toml`：`rodio = { version = "0.20", … }`；crates.io 0.20.0 `yanked: true` | P1-10 |
| 无设备切换处理（R03 已记） | `try_default_output_stream()` 一次性打开 `rodio::OutputStream` | P1-10（cpal 0.18 自动重路由可解决） |
| DESIGN.md §8 #19 只写「独立调节、可叠加、收起续播且静止停帧」，**未规定任何音频质量指标** | `DESIGN.md` §8 编号 19 | 建议在 §8 #19 补一条可验收项：「单轨 integrated loudness 与 −23 LUFS 相差 ≤ 1 LU；母线真峰值 ≤ −1 dBTP」 |

**已解决 / 不再是问题（对照 R03）**
- R03 的「暂停 ≠ 静止」矛盾：`DESIGN.md` v2.4（2026-12-19）已就地改写 §6.1 / §6.3，把「电台暂停慢呼吸（×0.45、≥50 ms）」写成唯一例外，Canvas2D 回退的落差也已如实记录。**该矛盾本轮已闭合。**
- R03 的「Shadertoy 许可」阻塞项：`DESIGN.md` §1 与 §6.2 现写明「雨窗为本项目自研珠粒/细流场，不含第三方着色器代码」；本轮抽查 `web/src/radio/shaders/rainGlass.ts` **前 30 行未见 Shadertoy 移植注释**（全文件 304 行未逐行核对 → **待核实**）。
- R03 的「cpal WASAPI 自动重路由是否已进 0.15.x」：**已可回答——没有，进的是 0.18.0**（见发现 10）。

---

## 矛盾与缺口

**矛盾 / 需裁决**
1. **cpal 的 `DeviceChanged` 上报状态自相矛盾且反复**：0.18.0 加（自动重路由 + 上报）→ 0.18.2 撤回上报（称「错误地暗示流已自动重路由」）→ master Unreleased 又把 0.18.2 那条 revert 掉（「as it was misinformed」）。**在 0.18.2 上，默认流会自动重路由但不通知应用**；若应用依赖 `DeviceChanged` 做 UI 提示，在 0.18.2 上会收不到。裁决：升级到 0.18.2 后**不要**依赖 `DeviceChanged`，改为按需轮询 `default_output_device()` 的 `id()`（0.17+ 有稳定 `DeviceId`）。
2. **rodio CHANGELOG 没有 0.23.0 章节**：「Unreleased」段里同时出现「Updated `cpal` to v0.18」与「Default sample rate changed from 44.1 kHz to 48 kHz」，而 crates.io 上 0.23.0 **已经**依赖 `cpal ^0.18.2`。**无法判断 Unreleased 段的哪些条目已随 0.23.0 发布** → 一律标「待核实」，落地前请以 `cargo doc` / 实际 API 为准。
3. **风铃管模态比 vs 理想自由梁模态比**：Lukkari 实测 `1 : 2.685 : 5.075 : 8.036 : 11.44`；`synthesis-theory` 的 `BAR_MODES` 是 `1 : 2.756 : 5.404 : 8.933`。二者不矛盾（管 ≠ 实心梁），但**不能混用**。
4. **Lukkari 表 4 第 1 模态的极点半径与其 T60 不完全自洽**：按 `R = 10^(−3/(T60·fs))`，T60 = 40 s、fs = 11025 应得 `R = 0.99998434`，论文印的是 `0.99996867280237`（反推 T60 ≈ **40.115 s**）；第 2–5 模态均自洽（6.999 / 1.9995 / 0.5002 s）。**这是论文排印/取整问题还是笔误，本轮无法判定 → 待核实**；实现时以 T60 为准自行计算 R。

**缺口 / 待核实**
- **本轮 `web_search` 全程 429，零次成功**；`source_check` 未使用。下列条目**没有**经过「检索 → 二次校验」：Noisli / A Soft Murmur / Tide 的授权条款；任何 GitHub 开源程序化声景仓库及其许可证；Freeverb / FDN 的经典延迟线调谐长度；钢琴非谐性系数 B 的典型值；混响的预延迟 / RT60 / 发送量（§2.4 全部为研究者设定）。
- **EBU R 128 s2「Loudness in Streaming」** 未取得（猜测 URL 404）→ 流媒体目标响度未知。
- **「环境声床相对语音的压低量」没有任何标准出处**；§2.5 的 −18 dB / 400-600-2500 ms 为研究者设定。
- **cpal 0.18.2 发布版源码**未直读（本轮只读 master 分支的 `com.rs` / `wasapi/device.rs`）；`ENUMERATOR` OnceLock + thread-local STA COM 在 0.18.2 是否与 master 一致 → 待核实。
- **cpal master 的 `CallbackInfo::xrun()` / `StreamTrait::stop`** 是否已随某版本发布 → 待核实。
- `web/src/radio/shaders/rainGlass.ts` 是否**全文**已无第三方着色器痕迹 → 待核实（本轮只读前 30 行）。
- 柴火木质谐振器的模态频率/增益（§1 表）为研究者设定，**需用真实柴火录音做模态拟合**（Lukkari §3 的方法可直接照搬：分段 → 带通隔离 → 抛物线插值找峰 → 陷波剔除 → 重复）。
- 全部 CPU 数字为**研究者按代码逐函数统计 + 经验单价估算**，**未实测**；落地前请用 rodio 0.23 自带的 `divan` 或 `criterion` 实测。

---

## 来源清单

**保留（官方 / 一手 / 论文）**
- [EBU R 128 (v5, 2023-11)](https://tech.ebu.ch/docs/r/r128.pdf) — −23.0 LUFS / −1 dBTP / BS.1770 门限，唯一权威响度数字来源。
- [van den Doel, *Physically-based Models for Liquid Sounds*, ACM TAP 2(4) 2005](http://www.cs.ubc.ca/~kvdoel/publications/tap05.pdf) — 气泡模型、Minnaert、f–d 关系、Poisson 气泡群、密度参数、19 人主观实验。**本轮最关键来源。**
- [van den Doel, Kry & Pai, *FoleyAutomatic*, SIGGRAPH 2001](http://www.cs.ubc.ca/~kvdoel/publications/foleyautomatic.pdf) — 冲击微碰撞脉冲串、接触硬度、分形噪声刮擦、滚动低通、800 模态性能参照。
- [Lukkari & Välimäki, *Modal Synthesis of Wind Chime Sounds with Stochastic Event Triggering*, NORSIG 2004](http://legacy.spa.aalto.fi/sig-legacy/norsig2004/publications/61_LUKKA.PDF) — 实测五管风铃模态频率/增益/T60、谐振器形式、能量状态机触发。
- [W3C Web Audio API — Audio EQ Cookbook（RBJ）](https://www.w3.org/TR/audio-eq-cookbook/) — biquad 系数公式（两种带通）、Q/BW/S 换算。
- [Robin Whittle, *Pink noise*](https://www.firstpr.com.au/dsp/pink-noise/) — Kellet 精修/经济系数及其 **44.1 kHz** 适用性、RBJ 三极点方案、Voss–McCartney。**页面禁止镜像，勿复制进仓库。**
- [cpal CHANGELOG（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/CHANGELOG.md) — 0.18.0/0.18.2 的 WASAPI 重路由、48 kHz 默认、`realtime` feature、错误类型。
- [cpal `src/host/com.rs`（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/src/host/com.rs) — thread-local STA COM，证实项目 MTA 锚定补丁仍必要。
- [cpal `src/host/wasapi/device.rs`（master）](https://raw.githubusercontent.com/RustAudio/cpal/master/src/host/wasapi/device.rs) — `ActivateAudioInterfaceAsync` + 虚拟默认设备 GUID、`DefaultDeviceMonitor`、`ENUMERATOR` OnceLock。
- [rodio CHANGELOG（master）](https://raw.githubusercontent.com/RustAudio/rodio/master/CHANGELOG.md) — 0.21/0.22/0.22.2/Unreleased 的重采样、粉噪采样率修复、API 改名、48 kHz 默认。
- [crates.io API：rodio](https://crates.io/api/v1/crates/rodio) / [rodio 0.23.0 dependencies](https://crates.io/api/v1/crates/rodio/0.23.0/dependencies) — 0.23.0 版本、日期、features、依赖、0.20.0 yanked。
- [crates.io API：cpal](https://crates.io/api/v1/crates/cpal) — 0.18.2 版本、日期、MSRV 1.85、`realtime` feature。
- [crates.io API：fundsp](https://crates.io/api/v1/crates/fundsp) — 0.23.0、`fft` feature（fft-convolver）、MIT OR Apache-2.0。
- [crates.io API：biquad](https://crates.io/api/v1/crates/biquad) — 0.6.0、no_std、MIT OR Apache-2.0。
- [crates.io API：sos](https://crates.io/api/v1/crates/sos) — **同名但无关**（加密密钥库），纠正任务里的 crate 名。
- [docs.rs：synthesis-theory](https://docs.rs/synthesis-theory/latest/synthesis_theory/index.html) — Rust 模态/KS 参考实现与音高偏差公式。
- [mynoise.net/about.php（Legal）](https://mynoise.net/about.php) — 「personal/private use only」「NOT a source of CC-BY sounds」「Nature sounds are recorded in the field」。
- `crates/desktop/src/soundscape.rs`、`crates/desktop/Cargo.toml`、`DESIGN.md` v2.4、`docs/research/round2/R03-radio-ambient-ux.md` — 项目一手基线。

**保留（评测 / 个人技术文章，用于方法而非权威数字）**
- [Three instruments in sixty lines each（Faust 物理建模）](https://drishan.com/writing/three-instruments-in-faust/) — 自由梁模态比、接触时长 0.2–3.2 ms、打击位置加权、每声部独立模态库、设计/实测 T60 对照。
- [CMU 15-322 *Intro to Computer Music* §12.1 Physical modeling](https://www.cs.cmu.edu/~15322/book/ch12/01.html) — Karplus–Strong 基础（反馈梳状、衰减）。

**弃用 / 未采用**
- `zzstoatzz.io/chimes` README（KS 反馈增益 1.114 爆音）— **仅见搜索摘要，未直读原文**，仅作为「必须验证往返增益 < 1」的提醒，不作为数字依据。
- 各类「best ambient sound apps」SEO 榜单 — 本轮未检索到，且不用于任何结论。
- `mynoise.net/calibration.php` / `NoiseMachines/help.php` — R03 已用，本轮不重复引用。
- Freeverb / FDN 调谐表 — 未取得一手来源，**不写死数字**。
