# R10 · 程序化声景 v3 与界面音效设计规范（第四轮增量）

> 检索时间：2026-12（第四轮）。基线：`docs/research/round3/R06-procedural-soundscape.md`、`crates/desktop/src/soundscape.rs`（当前 HEAD）、`DESIGN.md`（首行 v2.4 + v2.5 就地修订，2026-12-22）。
> 本轮只写**增量**：① 第三轮之后**尚未落地**的声景缺口；② 第三轮**未覆盖**的声源（海浪、远处雷、溪流、夜虫、咖啡馆人声底噪、翻书、钟摆、颂钵、屋檐/大雨）；③ **界面音效**规范（第三轮完全没有）；④ 2026 下半年可核实的 Rust 音频栈与响度/ducking 标准。R06 已核实并已在代码落地的结论（Poisson 间隔、气泡 f–d 阻尼、5 模态风铃、接触时长、采样率无关粉噪）**不重复论证**，只在差距表里标「已落地」。
> 证据类型：**[官方文档] [一手源码] [论文] [评测] [社区反馈] [推断/计算]**；置信度 **高/中/低**。
> **检索限制（如实记录）**：`web_search` 的 Exa provider 本轮间歇 429（部分 query 整条失败）；`source_check` 未使用。**关键 PDF 抓取失败 3 次**：Torcoli 等 JAES 2019 ducking 论文（aes.org / salford / worktribe 三镜像均 HTTP 403）——该条只核对到**检索摘要 + 机构库摘要 + Fraunhofer 博客的转述**，标「未直读原文」。Cirio 等 2016  crumpling 论文 PDF 两次抓取失败，只有检索摘要。Apple HIG `playing-audio` 页与 Material m2 sound 页为 JS 渲染，无法直读；改用 Apple WWDC17 官方视频文字稿与 Google design.google 官方文章（均直读成功）。本地只有 `read`（无 grep / bash），因此**未能枚举 `ChimeSource` / `set_ducking` 在 `soundscape.rs` 之外的调用点**，相关结论标「待核实」。
> **写入路径说明**：本次运行的唯一允许写入文件是 subagent 产物路径；本报告的仓库内归宿应为 `docs/research/round4/R10-soundscape-ui-audio.md`，请由父会话搬运。**未修改任何代码 / 配置**。

---

## 摘要（可执行）

1. **「电子味」在证据上等于「太完美」。** Fineberg 等的雷声听评（n=54）里，合成雷最常见的差评是 *too perfect* / 初始击发可疑 / 回声衰减可疑；他们的处方与未来工作都是「给所有子模型加随机性」。落到本项目：事件幅度仍是**均匀分布**、背景层与前景事件**不耦合**、调制器仍是**正弦 LFO**——这三条是本轮最便宜的「去电子味」修复。
2. **两个具体数字差了一到两个数量级。** 「天空细雨」的事件率是 `RAIN_DROP_RATE_HZ = 44100/8100 ≈ 5.4 次/秒`，而 van den Doel 的「轻雨」量级是 Λ ≤ 1000/s（差约两个数量级）；`step_breeze` 里的「远景夜虫」是 28 Hz 颤音、每 `2π/0.65 ≈ 9.7 s` 起伏一次、载波 2680/3120 Hz，而实测蟋蟀是 4.9 kHz 载波、每 400–600 ms 一组 4 个脉冲（时间尺度差约 20 倍）。两处都能在 20 行内改完。
3. **ducking 是「规格已写、代码没做」。** DESIGN §8 第 18 项已写「−12 dB / 停止后 1.2 s 恢复 / 600 ms 斜坡（未落地）」；代码只有 0.24（−12.4 dB）目标 + τ=18.9 ms 的一阶平滑（`soundscape.rs:283` / `:1435`）。**实现 600 ms 斜坡不需要修订规格**；但若要把 −12 dB 改成证据侧建议的 −15 LU（Torcoli 等，JAES 2019）或 −20 dB（WCAG 1.4.7 AAA），**必须修订 DESIGN §8 第 18 项**。
4. **界面音效：两家官方设计团队都把「稀疏 / 极短 / 可关闭 / 越频繁越轻」写成明文**（Apple WWDC17、Google design.google），Brewster 的实验给出可用硬数字（音高 125 Hz–5 kHz、单音 ≥ 82.5 ms、串接间隔 0.1 s、强度窄带）。建议新增 `crates/desktop/src/ui_sfx.rs`，**默认关闭**，开关挂在既有「设置 → 通用与快捷键」，不新增常驻控件；现有 `ChimeSource`（C5–E5–G5 上行三音、3 s）属庆祝性，建议替换或取消（需裁决）。
5. **「治愈感」只有自然声（录音）的证据，没有合成声或频率疗法的证据。** Buxton 等（PNAS 2021）元分析：压力/烦扰 g = −0.60（95% CI −0.97…−0.23）、健康/正向情绪 g = 1.63（CI 0.09…3.16，极宽）；双耳节拍 14 篇研究里 8 篇与脑波夹带假设矛盾（Ingendoh 2023）。**产品文案不得写「疗愈 / 脑波 / 432 Hz」**。

---

## 关键发现

### A. 合成方法（本轮新增或补齐的声源）

1. **结论：海浪用「带通噪声 + 双重 AM」就能达到与录音无显著差异的听感，且不需要水滴。** Tez / Selfridge / Reiss（AES 152, 2022）模型：① 背景风 = 粉噪 → 二阶谐振低通（12 dB/oct，截止 10 Hz–9 kHz 可调）→ 0.09 Hz 正弦 LFO 调幅（×0.5 + 1.5 直流）；② 两条弥散浪 = 粉噪 → 低通 + 带通（**Q = 0.322**，试错确定），中心频率范围 Wave1 **599 Hz–9 kHz**、Wave2 **755 Hz–9 kHz**；**两次调幅**：第一次 LFO **0.062–0.33 Hz**（×0.5 + 1.5），第二次 LFO **0.05 Hz**（先 +1 偏移再 ×0.25）；③ 左右各一条「定时浪」：**6 s 循环**，中心频率线性升到最大再线性降到**一半**（造出涌起感），每循环随机增益；④ 浪周期取文献值 **10–20 s**（Bass 2013；Means & Heitmeyer 2002）。听评 n=52：与真实录音**无统计显著差异**（Original − Nem，p = 0.649），显著优于 bit-crushed / SST（McDermott & Simoncelli 纹理合成）/ SMS（均 p < 0.001）；**额外加水滴模型没有提升**（p = 1.000）。
   **来源**：[Tez, Selfridge & Reiss, *Ocean Wave Sound Synthesis and Perceptual Evaluation*, AES 152 (2022)](https://joshreiss.github.io/documents/2022/Tez%20AES152.pdf)。**证据类型**：[论文]（AES 会议论文，摘要经同行评审）。**置信度**：高（数字直读 PDF 原文）。**对本项目的直接含义**：现有「海轨」潮汐是固定 7 s 正弦（`0.90 rad/s`）+ 780–1100 Hz 带通，应按此模型重写。

2. **结论：远处雷应当只保留「Rumbler + Deepener」，去掉硬击发，并按听评结论加随机性。** Fineberg / Walters / Reiss（AES 152, 2022）的四段结构与参数：
   - **Multi-Strike**：击发数 `i ~ U[1,6)`（依据：62% 的闪电只有 1–2 声）；每击 = 白噪或 20 个冲激 → **Q = 10 的时变带通组**（听评后降到 **Q = 7**），截止 `f = r·1200 + 100 Hz`（r ~ U(0,1)）线性滑到一半；击发时长 `d′ = d + 240·(1.4 − r)^5`，**界限 (2.45, 1290) ms**（原文写「seconds」但界限是毫秒，落地按 ms）。
   - **Rumbler**：两路白噪；WN1 增益按 `P_rumble·2.5` 斜坡 → 低通 → `max(·, 0)`；WN2 低通后被采样保持，触发率由 WN1 增益控制；两路低通截止在 T 内 **1000 Hz → 0 Hz 线性下滑**；`d′ = d + 9 s` / `d + 12 s`。
   - **Afterimage**：`X = clip(LP(WN1)·80 · WN2, −1, 1)` → 带通 **333 Hz、Q = 4**；低通截止 **33 Hz → 0 Hz**；`d′ = d + 14 s`；整体增益听评后从 1.0 降到 **0.4**。
   - **Deepener**：白噪 → LP **60 Hz** → HP **15 Hz（改进后 30 Hz）** → ×3.5 → 限幅 → LP **80 Hz**，全部 **Q = 3**；`d′ = d + 18.5 s`。
   - 后处理：击发加 **0.6 s 延迟 / 0.15 反馈**、随机 HRTF 声像、卷积混响（海滩 IR）；听评后加**压缩器**（阈值 −20 dB、knee 20 dB、比率 12、attack 0、release 0.5 s）。
   - 听评（n=54，中位数 1–10）：录音 **8.17** > 本模型 **6.15** > Farnell **5.04** > Saksela **5.0** > FXive **2.47**；**没有任何合成雷与录音不可区分**。差评原文：*“a bit too movie-like and perfect”*、*“too perfect to be real”*、*“a single thunderclap is usually faster, and the echo decay is suspicious”*。作者结论与未来工作：**给所有子模型（增益包络与波形整形）加更多随机性**、补上云间放电的噼啪声。
   **来源**：[Fineberg, Walters & Reiss, *Advances in Thunder Sound Synthesis*, arXiv:2204.08026 / AES 152](https://arxiv.org/pdf/2204.08026)。**证据类型**：[论文]。**置信度**：高。

3. **结论：火的噪声谱是幂律 f^−2.5，且背景层必须与前景爆裂耦合，否则听起来「更吵」。** Chadwick & James（SIGGRAPH 2011）：火焰声功率谱在峰值频率以上遵循 `P(f) ∝ f^−α`，实验拟合 **α ∈ [2.1, 3.4]**，理论（Clavin & Siggia 1991 + Kolmogorov 湍流）为 **f^−5/2**；其带宽扩展参数 α 2.5–3.5、`f_cut` 180 Hz、`σ_cut` 10 Hz、窗半宽 500 样本（11.34 ms）、混合带 [165, 195] Hz。Kersten & Purwins（DAFx-12, 2012）把火拆成 **lapping（气体燃烧）/ crackling（燃料应力的小爆炸）/ hissing（气体逸出）** 三层（Farnell, *Designing Sound* p.412），前景事件按 **Poisson** 建模；其重合成的主要缺陷原文是「**与前景事件不同步的噪声爆发**让重合成听感比原声更吵」，并指出应让残差帧分布**依赖前景事件能量**。
   **来源**：[Chadwick & James, *Animating Fire with Sound*](https://dougjam.github.io/demos/fire-bandwidth-extension/docs/2011%20Chadwick%20-%20Fire%20Sound_rekt.pdf)、[Kersten & Purwins, *Fire texture sound re-synthesis using sparse decomposition and noise modelling*, DAFx-12](https://www.dafx12.hosted.york.ac.uk/papers/dafx12_submission_65.pdf)。**证据类型**：[论文]。**置信度**：高。

4. **结论：蟋蟀的合成参数有实测值，且与现有「夜虫」层差 20 倍时间尺度。** Hirtenlehner & Römer（2014）在 48 kHz 下合成 *Gryllus bimaculatus* 召唤歌：**4 个脉冲、每脉冲 23 ms、脉冲间隔 16 ms**（脉冲周期 39 ms）、**整组 140 ms**；组周期 **600 / 462 / 400 ms**（100 / 130 / 150 chirps·min⁻¹）；载波 **4.0 / 4.4 / 4.7 / 4.9 / 5.3 kHz**，其中 **4.9 kHz** 是雌虫听觉最佳频率；脉冲起落 2 ms。另一物种（Steppengrille）摘要给出 2–3 脉冲、5.0 kHz、脉冲周期 30.2 ms、0.43 组/秒（**仅检索摘要，未直读**）。
   **来源**：[Hirtenlehner & Römer, *Selective phonotaxis of female crickets under natural outdoor conditions*, PLoS ONE 2014 (PMC3929774)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3929774/)。**证据类型**：[论文]（直读全文的方法节）。**置信度**：高。

5. **结论：咖啡馆人声底噪可用「语音谱噪声 × 30 Hz 包络」合成，但它是所有声床里对朗读掩蔽最强的一类——听书时必须压得比别人更深。** Rosen 等（JASA 2013）用 16 名男性说话人构造 1/2/4/8/16 人 babble、12 通道噪声声码版（Greenwood 等距 0.1–11 kHz、6 阶 Butterworth、包络 **30 Hz 低通** × 宽带噪声载波）与「语音长时谱噪声 × babble 宽带包络」版，结论：① **自然 babble 在任何人数下都是最强掩蔽源**；② 表现变化最大的是 **1→2 或 4 人**，**超过 4 人后变化很小**（分段回归：babble 断点 2 人、调制噪声断点 5.4 人、声码 4.7 人）；③ 加入更多说话人后 babble 的掩蔽**反而下降**（背景越不像「一个可辨识的说话人」，信息掩蔽越弱）。这既是「≥8 条流才像底噪而不是像人在说话」的依据，也是「人声底噪在 TTS 下要额外压低」的依据。
   **来源**：[Rosen, Souza, Ekelund et al., *Listening to speech in a background of other talkers*, JASA 2013 (PMC3631264)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3631264/)。**证据类型**：[论文]。**置信度**：高。**研究者推断**：把 babble 轨的 ducking 深度设为其它轨 +3…6 dB（依据是信息掩蔽而非能量掩蔽），标为待验证。

6. **结论：颂钵的模态比、拍频来源与起振时间都有实测/仿真值。** Inácio / Henrique / Antunes（*Revista de Acústica* 35）：碗 2（φ = 152 mm、563 g、f₁ = 314 Hz）的模态频率 **314 / 836 / 1519 / 2360 / 3341 / 4462 / 5696 Hz**，比值 **1 : 2.7 : 4.8 : 7.5 : 10.7 : 14.2 : 18.2**；轴对称壳有 **A/B 两个正交模态族**，对称性破缺使两者相差 Δω，形成**拍频**；即使碗完全对称，摩擦激发时模态「跟随 puja 旋转」，听者固定位置上幅度以 **4 × puja 角速度**起伏（`Ω_fluct = 4·(2·V_T/φ)`）；论文示例参数 `F_N = 3 N`、`V_T = 0.3 m/s`、φ = 0.152 m → **Ω_fluct ≈ 15.8 rad/s ≈ 2.5 Hz**；第一弹性模态（4 个方位节点）不稳定增长到**约 7.5 s 饱和**；所有模态阻尼系数取 **0.005%**。
   **来源**：[Inácio, Henrique & Antunes, *The physics of tibetan singing bowls*](https://www.sea-acustica.es/archivo/publicaciones/revista_VOL35-12_05_01.pdf)。**证据类型**：[论文]。**置信度**：高（模态表与公式直读）。**研究者计算**：把 0.005% 当作阻尼比 ζ 时 `T60 = 6.908/(ζ·2πf)` → 314 Hz ≈ **70 s**、836 Hz ≈ 26 s、1519 Hz ≈ 14 s、2360 Hz ≈ 9 s、5696 Hz ≈ 3.9 s（ζ 的口径是研究者假设，论文只写「modal damping coefficients」）。

7. **结论：纸张/翻书声是「分形噪声刮擦 + 幂律微点击」。** 屈曲（buckling）事件释放的声能**跨六个数量级**（Kramer & Lobkovsky 1996；Houle & Sethna 1996；Abobaker 等 2015），且这一规律不限于纸（塑料、铝同样成立）；Cirio 等（SIGGRAPH Asia 2016）把揉纸声合成为**大量独立点击的叠加**。刮擦/滑动部分用 van den Doel 的分形噪声（功率谱 ∝ ω^β，β 与分形维数 `D = β/2 + 2`）驱动谐振器（R06 已核实）。
   **来源**：[Cirio et al., *Crumpling Sound Synthesis*（PDF 抓取失败，仅检索摘要）](http://www.cs.columbia.edu/cg/crumpling/crumpling-sound-synthesis-siggraph-asia-2016-cirio-et-al.pdf)、[van den Doel, Kry & Pai, *FoleyAutomatic*（R06 已核实）](http://www.cs.ubc.ca/~kvdoel/publications/foleyautomatic.pdf)。**证据类型**：[论文]（前者仅摘要）+ [推断]。**置信度**：中（能量跨 6 个数量级这一条未直读原文）。

8. **结论：风声的可用骨架来自海浪论文的背景风层；阵风统计没有权威来源。** 背景风参数见发现 1（Tez）。阵风包络的统计分布本轮**未找到权威来源**，标为研究者设定。
   **来源**：同发现 1。**证据类型**：[论文] + [推断]。**置信度**：中。

9. **结论：雨/溪的密度参数维持 R06 的核实结果，本轮只补「落地换算」。** van den Doel（2005）：`γ = 0–3` 像溪流、`γ > 约 5` 才像雨；`Λ ≤ 1000/s` = 滴水到轻雨，`≤ 10000/s` = 密但仍能听出单滴，`≤ 100000/s` = 融合成暴雨；半径量化 50 档足够；**去掉最小的 0.2 mm 气泡会降低溪流/滴水质量**；2–7 mm 的气泡最易被听成水滴。
   **来源**：[van den Doel, *Physically-based Models for Liquid Sounds*, ACM TAP 2(4) 2005](http://www.cs.ubc.ca/~kvdoel/publications/tap05.pdf)（R06 已直读核实，本轮未重抓）。**证据类型**：[论文]。**置信度**：高（继承 R06）。

### B. 混音、ducking 与响度标准

10. **结论：ducking 深度第一次有了可引用的数字：旁白对环境声至少 15 LU。** Torcoli / Freke-Morin / Paulus / Simon / Shirley（JAES 67(12), 2019）摘要指出「推荐 ducking 实践的技术细节在文献中并无记载」，因此做了 22 人主观测试；结论原文（检索摘要与机构库转述）：**旁白对音乐（CoM）至少 10 LU、旁白对环境声（CoA）至少 15 LU**；审美上可接受的上限是 **CoM 15 LU、CoA 20 LU**（非专业听众偏好的 75% 分位）；**非专业听众比专业混音师平均偏好高 4 LU** 的差值，与 BBC「把音乐再压 4 dB」的提示吻合；10–15 LU 也是被分析的真实节目里的常见取值。
    **来源**：[AES E-Library 页面](https://aes.org/publications/elibrary-page/?id=20308)、[Salford 机构库记录](https://salford-repository.worktribe.com/output/1360952)、[Fraunhofer IIS 博客](https://www.audioblog.iis.fraunhofer.com/awards-fraunhoferiis-aes146)。**证据类型**：[论文]（**未直读原文**，三镜像 403）。**置信度**：中–高（多来源一致，但缺一手 PDF）。

11. **结论：WCAG 给了两条与本项目直接相关的硬约束。** ① **1.4.2 Audio Control（A 级）**：「若页面上任何音频**自动播放超过 3 秒**，必须提供暂停/停止机制，或提供**独立于系统音量**的音量控制」；「自动播放」指**非用户主动触发**的音频。② **1.4.7 Low or No Background Audio（AAA 级）**：以语音为主的预录音频，背景声必须**可关闭**，或**比前景语音低至少 20 dB**（1–2 秒的偶发声音除外）。规范明确 20 dB 取值来自助听器/大区域助听系统研究。
    **来源**：[Understanding SC 1.4.2](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html)、[Understanding SC 1.4.7](https://www.w3.org/WAI/WCAG22/Understanding/low-or-no-background-audio.html)。**证据类型**：[官方文档]（直读）。**置信度**：高。**适用性说明**：WCAG 约束的是 Web 内容；本项目 TTS 与声景在原生侧，**不构成合规义务**，但这是目前唯一带具体数字的公开规范，建议作为设计目标引用而非合规声明。

12. **结论：R06 标「待核实」的 EBU R 128 s2 已核实。** R 128 s2-2021（2023-11 第三次发布）：节目应**以 −23.0 LUFS 原样流式传输**；若广播方要自己掌控动态处理，可先把分发响度提到 **−20.0 到 −16.0 LUFS**；设备端在目标高于 −23 LUFS 而余量不足时做**符合 Tech 3344 的真峰值限制**；应携带正确的响度元数据。
    **来源**：[EBU R 128 s2 v2.0](https://tech.ebu.ch/docs/r/r128s2v2_0.pdf)。**证据类型**：[官方文档]（直读）。**置信度**：高。

### C. 界面音效：官方设计团队的可引用原话 + 实验数字

13. **结论：Apple 把「稀疏、很轻、可关闭、与视觉对齐 10 ms」写成了明文。** WWDC17 *Designing Sound*（Hugo Verweij，Human Interface 团队）原文要点：*“we definitely don't do this for every interaction. We really try to find the right balance between no sound and too much.”*；好的 UI 音效 *“used sparingly… It has a much lower volume than a notification sound, because people have their phones in their hands. We can keep it very quiet.”*；*“Silence is golden.”*；*“If you do add UI sounds, also add the option for people to turn them off.”*；*“if your notification sound is too long, it ducks for a very long time, so it becomes annoying”*；*“pushing it back or forward by as little as ten milliseconds sometimes makes a difference”*；键盘音在**打字变快时把音量略微调低**；通知音的四条标准是 distinguishable / 匹配设计 / unobtrusive and repeatable / clear。
    **来源**：[WWDC17 Designing Sound 文字稿](https://developer.apple.com/videos/play/wwdc2017/803/)。**证据类型**：[官方文档]（直读官方文字稿）。**置信度**：高。

14. **结论：Google 的规则更短，但更硬：「越频繁的交互，声音越不侵入」。** design.google《Good Vibrations》原文：*“Does this action need sound or haptics, and why? … The more often an interaction happens, the less intrusive that sound or haptic should be.”*；*“Not every button you press, or input between you and your device, results in a haptic or sound.”*；*“Overusing sound and haptics takes away from moments that we want to highlight.”*；相机快门从「带旋律」演进为「更极简、更不侵入：让你知道它在工作，然后退开」；*“Good multisensory design often disappears.”*
    **来源**：[Good Vibrations, design.google](https://design.google/library/ux-sound-haptic-material-design)。**证据类型**：[官方文档]（直读）。**置信度**：高。

15. **结论：Earcon 有可落地的硬数字，且强度是烦扰的首要来源。** Brewster / Wright / Edwards 指南原文：音高**上限 5 kHz、下限 125–150 Hz**；**不要用短于 0.0825 s 的音符**（只有 1–2 个音的极简 earcon 可短到 0.03 s）；一秒内最多 6 个音；串接 earcon 之间留 **0.1 s** 间隔；首音略重、末音略长；**「Great care must be taken over the use of intensity because it is the main cause of annoyance due to sound」**，强度应保持窄带（建议上限高于背景听阈 20 dB、下限高于 10 dB），**不要单独用强度区分**；抓注意用节奏/音高而非强度；音色优先用多谐波的乐器音色。
    **来源**：[Earcon construction guidelines, Glasgow Multimodal Interaction Group](https://www.dcs.gla.ac.uk/~stephen/earcon_guidelines.shtml)。**证据类型**：[论文]（作者自维护的指南页，直读）。**置信度**：高（指南页）；实验证据见下条。

16. **结论：界面音效的收益是「更快从错误里恢复」和「更高偏好」，不是「更少工作量」。** Brewster（*Displays* 17(3), 1997）按钮实验（n=12，每条件 15 分钟）：滑出错误恢复时间 **听觉 2.00 s vs 视觉 4.21 s**（T(12)=3.51, p=0.004），恢复所需点击 **1.5 vs 5.89**（p=0.0008），整体偏好显著更高（p=0.0003）；**NASA-TLX 各维度与烦扰度均无显著差异**；总输入量无差异。
    **来源**：[Brewster, *Using non-speech sound to overcome information overload*](https://eprints.gla.ac.uk/3249/1/Displays22.pdf)。**证据类型**：[论文]（直读）。**置信度**：中（样本小、任务单一、1997 年设备）。

### D. Rust 音频栈现状（2026 下半年核实）

17. **结论：rodio / cpal 仍是 R06 记录的那两个版本；本轮新增一条对实时线程有直接价值的事实。**
    - `rodio` **0.23.0**（发布 2026-10-11，MSRV 1.87，`MIT OR Apache-2.0`，默认 features 含 `dither`、依赖 `cpal`），`0.20.0` 仍为 yanked；本仓库 `crates/desktop/Cargo.toml` 钉 **0.20.1**（未被 yank，但落后 3 个大版本）。
    - `cpal` **0.18.2**（2026-08-16，MSRV 1.85）：`realtime` feature（Windows 走 MMCSS）依赖 `audio_thread_priority`；`pulseaudio` feature 依赖 `portable-atomic`。
    - `audio_thread_priority` **0.38.0**（2026-09-17，**MPL-2.0**，「Bump a thread to real-time priority, for audio work, on Linux, Android, Windows and macOS」）。
    - `fundsp` **0.23.0**（2026-01-07）：**默认 features = `["std", "files", "fft"]`**，即 `fft-convolver` 卷积混响开箱可用。
    - **crates.io 上仍没有名为 `sos` 的 DSP crate**（R06 核实 `sos 0.18.0` 是加密密钥库）；本轮用 `q=second order section` 复查，返回 `sci-rs` / `scirs2-signal 0.6.6`（2026-12-09）/ `numeris`，**均非 sos**。`biquad 0.6.0`、`dasp` 本轮未复查（沿用 R06）。
    **来源**：[crates.io API rodio](https://crates.io/api/v1/crates/rodio)、[crates.io API cpal](https://crates.io/api/v1/crates/cpal)、[crates.io API audio_thread_priority](https://crates.io/api/v1/crates/audio_thread_priority)、[crates.io API fundsp](https://crates.io/api/v1/crates/fundsp)、crates.io 搜索 API。**证据类型**：[官方文档] + [一手源码]。**置信度**：高。

---

## 可直接落地的规格

### 1. 声景参数表 v3（14 轨）

> **通用约定**：采样率跟随合成器（`with_mix_handle_and_signals_at_rate`，已支持任意 fs；生产路径仍固定 44.1 kHz 由 rodio 重采样，按 DESIGN §8 第 19 项不得声称「按设备采样率合成」）。每轨**离线测 integrated loudness（BS.1770 门限）后烘焙 make-up gain**，单轨目标 **−23.0 LUFS**；母线真峰值 **≤ −1 dBTP**（R 128 v5；R 128 s2 允许分发端在 −20…−16 LUFS 之间自控，但须配 Tech 3344 真峰值限制）。所有「事件」= 指数间隔 `Δ = −ln(u)/λ`；所有「随机游走」= 0.05–0.2 Hz 的平滑随机过程，**不得用正弦 LFO**。标 ⚠ 的是**研究者设定**（无权威来源，落地前需试听）。

| 轨 | 源与滤波链 | 事件 / 调制 | 立体声 | 备注 |
|---|---|---|---|---|
| **细雨** | 气泡群（`f=3/r`，`d=0.043f+0.0014f^1.5`，`a=D·r^1.5`，`D=u^10`，`ξ=0.1` 且仅 `D>0.9` 升调）+ 粉噪铺底（LP 2.5 kHz + BP 2.4–2.6 kHz Q 0.9） | 50 档 `r∈[0.5,7] mm`（428 Hz–6 kHz）对数分布；`λ̄=1/r^γ`，**γ=5**；**Λ=400–1000/s**；Λ 被 0.05–0.2 Hz 随机游走调 ±40% | 每气泡随机 pan 0.1–0.9；铺底 L/R 独立 + 0.85/0.15 交叉 | 需要 **64–128 个二阶谐振器池**（现状 4 个 `VoicePing`） |
| **大雨** | 同上，铺底 +6 dB 并加 4–8 kHz 空气带 | **Λ=10⁴/s**、γ=6–7；另加「硬表面」宽带脉冲串（Poisson 200/s，1–3 ms） | 同上 | 事件池 ≥128；CPU 约 17–34 Mflops/s |
| **屋檐** | 仅气泡（无铺底或铺底 −12 dB） | **Λ=2–6/s**，`r∈[2,7] mm`（最易听成水滴的区间）；每滴派生 2–3 个次级气泡（延迟 8–30 ms，幅度 ×0.5 / ×0.3） | **2–3 个固定滴水点**（pan 0.25 / 0.5 / 0.75），各点独立速率与相位 | 固定声像 = 「那里有个东西在滴」 |
| **壁炉** | 三层：① lapping = 幂律噪声 `P(f)∝f^−2.5`（α∈[2.1,3.4]），带通 60–1200 Hz；② crackling = 15 ms 内 4 模态脉冲串 → 木质 4 模态（310/742/1380/2210 Hz，T60 0.09/0.05/0.03/0.02 s，R06 设定⚠）；③ hissing = 带通白噪 Q 1.8、T60 15.6 ms（现状保留） | ② Poisson **λ=6/s**；幅度**重尾 `A=u^4`**（现状 0.42–0.88 均匀）；① 的增益**跟随②的事件能量**（耦合系数 0.3–0.5，τ=120 ms） | ①L/R 独立 + 0.8/0.2 交叉；②**同一次爆裂的 4 个模态共用一个 pan** | 耦合是 Kersten 的直接教训；⚠ 模态频率需真实录音标定 |
| **森林风声** | 粉噪 → 二阶谐振 LP 12 dB/oct（cutoff 0.3–2.5 kHz）+ 叶层 BP 1.2–1.5 kHz Q 1.1 | 阵风包络 = 两个不可公约随机游走（0.05–0.2 Hz）同时改 cutoff、Q（0.9–1.6）与叶层增益（±50%） | L/R 独立粉噪（已 decorrelated） | 现状是 9 个正弦 LFO（0.17–0.65 rad/s），可闻循环 |
| **海浪** | 粉噪 → LP + BP（**Q=0.322**），两条弥散浪（默认中心 1.2 kHz / 2.2 kHz，范围 599 Hz–9 kHz / 755 Hz–9 kHz） | 双重 AM：LFO1 **0.062–0.33 Hz**（×0.5+1.5）、LFO2 **0.05 Hz**（+1 偏移 ×0.25）；左右各一条 **6 s 循环**定时浪，中心频率线性升到最大再降到一半，每循环随机增益；浪周期 **10–20 s** | 两条弥散浪双声道；两条定时浪分居左右 | **不加水滴**（Tez：p=1.000 无提升） |
| **夜虫** | 3–5 只蟋蟀：载波 **4.0–5.3 kHz**（主 4.9 kHz），每组 **4 脉冲 × 23 ms**、脉冲间隔 16 ms、组周期 **400–600 ms**、起落 2 ms；另加 6–9 kHz 宽带「纺织娘」噪声床 ⚠ | 每只独立组周期（±8% 抖动）、相位、载波、距离（−6…−18 dB + 8 kHz 一阶 LP） | 每只固定 pan（0.15–0.85） | 现状是 28 Hz 颤音 + 9.7 s 起伏 + 2.68/3.12 kHz，**改 20 行即可** |
| **溪流** | 气泡群 + 连续水流噪声（粉噪 BP 400–2500 Hz Q 0.7） | **Λ=150–400/s**、**γ=0–3**、`r∈[0.3,4] mm`；水流噪声 AM 0.3–1.2 Hz 随机；**保留 ≥0.2 mm 的小气泡** | 气泡随机 pan；水流噪声 L/R 独立 | 与「细雨」的差别就是 γ 与 Λ |
| **远处雷** | 只取 Rumbler（两路白噪 + LP + `max(·,0)` + 采样保持；LP 1000→0 Hz）+ Deepener（HP 30 Hz、LP1 60 Hz、LP2 80 Hz、Q=3、×3.5、限幅）+ Afterimage（BP 333 Hz Q 4、LP 33→0 Hz、增益 0.4） | 事件 Poisson **λ=1/90–1/240 s** ⚠；时长 Rumbler 12 s、Afterimage 14 s、Deepener 18.5 s；整体一阶 LP 250 Hz + 长混响 RT60 3–4 s ⚠ | 随机声像（HRTF 可选）；湿声只进 Mid | **不要硬击发**；真峰值 ≤ −6 dBTP（低频能量大） |
| **咖啡馆人声底噪** | **N=8–12** 条独立流：语音长时谱形状噪声 × 独立包络（整流 + **30 Hz 低通**）；加 200–500 Hz 房间底噪与偶发杯碟模态敲击 | 每条包络 = 3–6 Hz 音节门 + Poisson 停顿（0.3–1.5 s）；杯碟 λ=0.3/s；整体 LP 5 kHz | 每条随机 pan + 距离衰减 | **听书时 ducking 深度 +3…6 dB**（发现 5）；合成噪声≠真人语音，隐私干净 |
| **翻书声** | 分形噪声刮擦（β≈1.0–1.6 驱动 2–6 kHz 谐振器）+ 8–20 个屈曲微点击（幅度 `A=u^3`，间隔指数分布，均值 8 ms）+ 末端一次轻「落页」模态敲击（300–900 Hz，T60 40 ms） | 总长 **180–260 ms** ⚠ | 轻微随机 pan | 同一交互只响一次 |
| **钟摆** | 交替 tick / tock 两组模态：tick 2100/3400/5200 Hz、tock 1800/2900/4600 Hz ⚠，T60 25/15/10 ms，接触时长 0.3 ms | 周期 **2 s**（秒摆，每 1 s 一声）；间隔抖动 ±1.5%、幅度 ±1 dB | 固定 pan 0.35 | ⚠ 真实擒纵机构频谱未找到来源 |
| **风铃** | Lukkari 实测 5 管 × 5 模态（已实现） | **补风能状态机**：`E_n = 0.999975·(E_{n−1}+T_s·f_wind)`，`p(E)=1/(1+99·exp(−2E))`，转移检查间隔 0.03–0.05 s 均匀随机；`f_wind` = 0.05–0.2 Hz 随机游走 | **每管固定 pan**（已实现 `CHIME_TUBE_PAN`） | 现状是均匀随机选管 |
| **颂钵** | 模态对（A/B 族）：314 / 836 / 1519 / 2360 Hz（实测比 1 : 2.7 : 4.8 : 7.5），每对两频相差 **Δf = 0.6–1.5 Hz** ⚠；`T60 = 6.908/(ζ·2πf)`，ζ=0.005% → **70 / 26 / 14 / 9 s** | 敲击：软槌接触 2.4 ms；摩擦（唱）模式：幅度以 **4·Ω_puja** 起伏，`Ω_puja = 2V_T/φ`（示例 0.3 m/s、0.152 m → **2.5 Hz**），起振到饱和约 **7.5 s** | 居中；湿声只进 Mid | 拍频是「器物感」的核心，不要用单频 |

### 2. 「去电子味 / 去节拍器感」的 8 条判据（每条附现状）

| # | 判据 | 现状 |
|---|---|---|
| 1 | 事件间隔服从指数分布，**且速率被慢随机游走调制** | 间隔已改（Poisson ✓）；**速率是常数 ✗** |
| 2 | 事件幅度**重尾**（幂律/指数），不用均匀分布 | 雨 0.14–0.26 均匀、柴 0.42–0.88 均匀 **✗** |
| 3 | 频率–阻尼耦合（T60 随频率递减） | 雨 ✓；柴火 / 翻书 / 钟摆的模态需按此设计 |
| 4 | 敲击硬度 = 接触时长，不是音量 | 风铃 / 琴 ✓ |
| 5 | **背景层与前景事件耦合** | ✗（Kersten 的直接教训） |
| 6 | 调制器用不可公约 / 随机游走，不用正弦 | ✗（breeze 9 个正弦 LFO；train 潮汐固定 0.90 rad/s） |
| 7 | **每一轨**都要有早期反射 / 混响发送 | ✗（只有 cosmos / piano 调 `reflections.process`） |
| 8 | 「不完美」：包络与截止频率加随机；乐音轨不过 tanh | ✗（母线 `(x·1.38).tanh()·0.86` 作用于全部 6 轨） |

### 3. ducking、交叉淡化与响度

| 项 | 现状（代码） | 建议值 | 依据 |
|---|---|---|---|
| duck 目标 | `set_ducking(true) → 0.24`（−12.4 dB），`soundscape.rs:283`；目标被 `clamp(0.1, 1.0)` 夹住（:1434，即最深 −20 dB） | **保持 −12 dB**（DESIGN §8 第 18 项已写）；若要按证据改为 **−15 LU**（Torcoli，CoA 下限）或 **−20 dB**（WCAG 1.4.7 AAA），**需修订 DESIGN §8 第 18 项** | 发现 10 / 11 |
| duck 斜坡 | 一阶平滑 `0.0012`/样本 → τ = 833 样本 = **18.9 ms**（95% 到位 57 ms），:1435 | **600 ms 斜坡**（DESIGN 已写、未落地）：一阶系数按采样率 `c = 1 − exp(−1/(τ·fs))`，取 τ = 200 ms（95% 到位 600 ms）→ 44.1 kHz 下 `c ≈ 1.134e-4`；或直接线性 600 ms | DESIGN §8 第 18 项 |
| 恢复 | `set_ducking(false)` 立即以同一 τ 回升 | **停止后 1.2 s 恢复**（DESIGN 已写）：建议 hold 300 ms + 释放 τ = 400 ms；**「1.2 s 后开始恢复」还是「用 1.2 s 恢复」需裁决** | DESIGN §8 第 18 项 |
| 轨道增益 | `0.0025`/样本 → τ = 400 样本 = **9.1 ms**，:1445 | 拖动中保持快响应（τ ≈ 30 ms）；**配方切换用 τ = 400 ms**（`c ≈ 5.67e-5`），两条路径在 handle 上分开 | 研究者设定 |
| 交叉淡化 | 无（各轨一直运行，只改增益） | 不同轨之间**等功率**（`cos/sin`，各轨不相关）；同一轨内改参数用线性 | 研究者计算 |
| 睡眠 60 s 渐弱 | `FADE_OUT_SECONDS = 0.26`（:14）只有停播淡出 | DESIGN §8 第 18 项的「末 60 秒渐弱」需独立长斜坡；**是否已在 app 层实现 = 待核实** | DESIGN §8 第 18 项 |
| 响度 / 峰值 | 测试断言 `rms ∈ [0.14, 0.38]`（允许 **8.7 dB** 轨间差） | 单轨 −23.0 LUFS ±1 LU；母线 ≤ −1 dBTP；分发口径按 R 128 s2（−23 不变，或 −20…−16 + Tech 3344 真峰值限制） | 发现 12 + R06 |

```rust
// 采样率无关的一阶斜坡系数：τ 秒，95% 到位 ≈ 3τ
fn ramp_coeff(tau_s: f64, fs: f64) -> f32 { (1.0 - (-1.0 / (tau_s.max(1e-4) * fs)).exp()) as f32 }
// duck: 目标 0.126（−18 dB）时 600 ms 斜坡 → c = ramp_coeff(0.200, fs)
// 恢复: hold 300 ms 后以 ramp_coeff(0.400, fs) 回到 1.0
// 事件幅度重尾（替代 `0.14 + rng.unit() * 0.12`）：A = (u^4) · a_max，并 clamp 到 [-40 dB, 0 dB] 相对值
```

### 4. 界面音效表

> **全局规则（写进规格）**：① **默认关闭**，开关在「设置 → 通用与快捷键 → 界面音效」，**不新增常驻控件、不占首屏预算**；② 每个 one-shot **≤ 3 s**（WCAG 1.4.2 的 3 s 门槛），实际目标 ≤ 400 ms；③ 与视觉事件对齐误差 **≤ 10 ms**（Apple）；④ 强度保持**窄带**（Brewster：高于背景听阈 10–20 dB 之间），**不得单独用强度区分语义**；⑤ 同一事件连续触发的最小间隔 **82.5 ms**，且**触发越快音量越低**（Apple 键盘音做法）；⑥ **听书、电台播放、声景播放、专注态、窗口失焦、系统静音**时一律不响；⑦ 音高全部落在 **125 Hz–5 kHz**（Brewster）；⑧ 抓注意靠节奏 / 音高变化，不靠音量。

| 事件 | 合成 | 时长 | 峰值 | 什么时候不响 |
|---|---|---|---|---|
| **翻页** | 分形噪声刮擦（2–6 kHz）+ 6–10 个幂律微点击；比声景版更短更轻 | 120–180 ms | −24 dBFS | 听书 / 电台 / 声景播放中；连续翻页 ≥3 次/秒（改用最小间隔 + 降音量）；专注态 |
| **划线** | 单次软槌模态敲击（木 / 纸感），**1 个音**，660 Hz 附近 | 80–120 ms | −26 dBFS | 同一次交互只响一次；撤销 / 重做不响；批量操作不响 |
| **开关** | 同一音高、两种音色 / 时长（开 = 略长略亮，关 = 略短略暗），**不用音高差** | 40–60 ms | −28 dBFS | 拖动滑块过程中不响（只在提交时） |
| **错误** | 低而钝的**同音双击**（间隔 0.1 s），单音 60 ms，196–247 Hz | 2×60 ms + 0.1 s | −22 dBFS | 同一错误 3 s 内不重复；不得用高频警报式音色 |
| **完成（不带庆祝）** | **单音**、软槌、落在大调主音、**不构成上行琶音** | 300–400 ms | −24 dBFS | 完读 / 票根 / 珍藏等仪式节点**一律不响**（DESIGN §4.3 禁庆祝动效，音效同口径需裁决） |
| **电台调频噪声** | 带通噪声 200–4000 Hz（AM 风格，**带宽待核实**）+ 过台时的扫频哨音（0.5–3 kHz 正弦，随距离衰减）+ 泊松爆点 | 拖动期间持续，提交后 250 ms 内淡出 | −20 dBFS | 未拖动调频盘时不响；提交后不残留 |

**现有 `ChimeSource` 的问题**（`soundscape.rs` 的 `ChimeSource::new`，3 s、C5→E5→G5 上行、每个音 `exp(−1.9·dt)` 衰减、硬 `clamp(±0.85)`）：上行大三和弦琶音是典型的「完成庆祝」音色，与 DESIGN §4.3「全程无成功弹窗、编号、排行或庆祝动效」的精神冲突；且 3 s 时长正好触发 Apple 说的「duck 太久变烦」。**建议**：改为单音软槌（392 Hz、T60 0.8 s、峰值 −24 dBFS）或取消；**是否保留需主会话裁决**（DESIGN 未明文禁止音效）。

### 5. 蟋蟀发生器（可直接替换 `step_breeze` 的 chirp 分支）

```rust
struct Cricket { carrier_hz: f32, chirp_period_s: f32, pan: f32, gain: f32, lp: f32,
                 next_chirp: u64, pulse_idx: u8, pulse_age: u32 }
const PULSE_S: f32 = 0.023;      // 脉冲时长（Hirtenlehner & Römer 2014）
const PULSE_GAP_S: f32 = 0.016;  // 脉冲间隔 → 脉冲周期 39 ms
const PULSES: u8 = 4;            // 每组 4 个脉冲，整组 140 ms
// 每只：carrier ∈ [4000, 5300] Hz（主 4900），chirp_period ∈ [0.40, 0.60] s × (1 ± 0.08 抖动)
// 脉冲包络：2 ms 升 / 2 ms 降（汉宁窗），组内固定相位；下一次 chirp 间隔 = chirp_period × (1 + 0.08·(u−0.5)·2)
```

---

## 落地候选 Top 5

| # | 名称 | 一句话 | 落在哪 | 成本 | 风险 | 是否需修订 DESIGN.md | 证据强度 |
|---|---|---|---|---|---|---|---|
| 1 | **夜虫层按实测蟋蟀重写** | 把 28 Hz 颤音 / 9.7 s 起伏 / 2.68–3.12 kHz 换成 4.9 kHz 载波、4×23 ms 脉冲组、400–600 ms 组周期、3–5 只各自固定声像 | `soundscape.rs::step_breeze`（chirp 分支） | 小 | 低（现有 `breeze` 副标题已写「远景夜虫」） | **否** | 强（论文直读） |
| 2 | **事件幅度改重尾 + 背景层耦合** | 雨 / 柴的事件幅度从均匀改 `u^k`，并让柴火背景层增益跟随爆裂能量 | `step_rain` / `step_fireplace` | 小 | 低（只改幅度分布，不改速率均值） | **否** | 中–强（Kersten 原文 + Cirio 摘要） |
| 3 | **落地 600 ms ducking 斜坡与 1.2 s 恢复** | 把 `set_ducking` 从「布尔 + 18.9 ms」改成 attack/hold/release 状态机 | `SoundscapeHandle::set_ducking`（:283）+ `synthesize_frame`（:1435） | 小 | 中（`set_ducking` 是布尔接口，改签名会牵动调用点 → **需先枚举调用点，本轮未做**） | **否**（§8 第 18 项已写 600 ms / 1.2 s / −12 dB）；但 **1.2 s 的语义需裁决**；若改 −15 LU / −20 dB 则**需修订 §8 第 18 项** | 强（规格 + 代码 + Torcoli/WCAG） |
| 4 | **细雨事件率提到 Λ = 400–1000/s** | 用 64–128 个二阶谐振器池替换 4 个 `VoicePing`，速率按 `1/r^γ`（γ=5）分布 | `step_rain` / `advance_pings` / `TrackEngine` | 中 | 中（CPU 约 17–34 Mflops/s，需实测；旧测试断言 `rms ∈ [0.14,0.38]` 会失效） | **否** | 强（van den Doel，R06 已核实） |
| 5 | **新增 `ui_sfx.rs` 界面音效（默认关闭）** | 6 个 one-shot + 全局静音/限速规则，开关挂既有设置页 | 新文件 `crates/desktop/src/ui_sfx.rs` + 设置页 | 中 | 中（新增设置项 = 新增能力，需走留存契约；「完成」音效与「禁庆祝」的边界需裁决；`ChimeSource` 需一并处理） | **是**：需在 §8 增补一项（或在 §2.3 增补「界面音效」小节），并明确「完成音不属庆祝动效」的口径 | 强（Apple / Google 官方原文 + Brewster 实验） |

**次优（若有余量）**：把「海轨」的固定 7 s 潮汐按 Tez 模型重写（成本中，证据强，且听评证明可达到与录音无显著差异）；把「远处雷」作为新轨加入（成本中，证据强，但需注意 Fineberg 的结论是「所有合成雷都可被听出」，所以只做低频、无硬击发的远雷）。

---

## 与现有实现的差距（对照当前代码与 DESIGN.md）

| 差距 | 证据（file:line / 函数） | 建议动作 |
|---|---|---|
| 细雨事件率比「轻雨」低两个数量级（5.4/s vs Λ ≤ 1000/s），且只有 4 个事件槽 | `soundscape.rs`：`RAIN_DROP_RATE_HZ = 44_100.0 / 8_100.0`、`pings: [VoicePing; 4]`、`advance_pings()` | Top5-#4 |
| 雨滴频率仍是 740–1920 Hz **均匀**分布，幅度 0.14–0.26 均匀 | `step_rain()`：`let freq = 740.0 + self.rng.unit() * 1_180.0;` | 按 `1/r^γ` 分布 + 重尾幅度（#2） |
| 「远景夜虫」时间尺度差 20 倍、载波低 1.6 kHz、无脉冲成组 | `step_breeze()`：`let cycle = (0.5 + 0.5 * (t * 0.65).sin()).powi(6);` + `sine_hz(t, 28.0)` + 2680/3120 Hz | Top5-#1 |
| 柴火爆裂是「带通白噪 × 15.6 ms 包络」，幅度均匀，背景层不耦合 | `step_fireplace()` + `crackle_decay: decay_per_sample(0.0156, fs)`（`TrackEngine::new`，约 :940–969） | #2 + R06 的 4 模态木质谐振器 |
| 只有 cosmos / piano 有早期反射，雨 / 柴 / 风 / 海四轨全干 | `EarlyReflections::process` 仅在 `step_cosmos()` / `step_piano()` 调用 | 加共享混响发送（R06 §2.4） |
| 调制器全为正弦 LFO；潮汐周期固定 7 s | `step_breeze()`（9 个 `sin/cos`）、`step_train()`（`t * 0.90`） | 换随机游走 / 不可公约周期 |
| ducking 只有目标值，没有 600 ms 斜坡与 1.2 s 恢复 | `:283`（0.24）、`:1434`（clamp 0.1–1.0）、`:1435`（0.0012） | Top5-#3 |
| 轨道增益 τ = 9.1 ms，配方切换近乎瞬切 | `:1445`（0.0025） | 双路径增益（拖动 / 配方） |
| 母线 tanh 作用于全部 6 轨（含琴与风铃） | `:1473–1474`（`(mix_l * norm * fade * 1.38).tanh() * 0.86`） | 换前视限幅或只对噪声轨饱和 |
| 轨间响度允许 8.7 dB 差异 | 测试 `all_soundscape_presets_produce_finite_non_clipping_audible_samples`（`rms ∈ [0.14, 0.38]`） | 烘焙 −23 LUFS make-up gain |
| 采样率仍硬编码 44.1 kHz（合成器已支持任意 fs） | `:11` `const SAMPLE_RATE: u32 = 44_100;`；`with_mix_handle_and_signals_at_rate` 已存在 | 保持现状即可，但**不得声称按设备采样率合成**（DESIGN §8 第 19 项） |
| rodio 落后 3 个大版本（0.20.1 vs 0.23.0） | `crates/desktop/Cargo.toml`：`rodio = { version = "0.20.1", … }` | 独立工单（R06 已列 API 破坏点） |
| 没有任何界面音效模块；`ChimeSource` 是唯一的「完成音」且属庆祝性 | `soundscape.rs` 的 `ChimeSource`（3 s 上行三音） | Top5-#5 |
| DESIGN §8 第 19 项**未规定任何音频质量指标**（响度 / 峰值 / ducking 曲线） | DESIGN.md §8 第 19 项 v2.5 修订段 | 建议在同段补可验收项（见下） |

**已落地（不再重复建议）**：Poisson 间隔（含琴的 0.35 s 下限，DESIGN 已裁决不采用 R06 的对数均匀）、气泡 f–d 阻尼、5 模态风铃 + 接触时长、采样率无关粉噪（`PinkFilter` NNLS 设计 + 1/f 断言）、`ModalVoice` 的 release 不再激励（代码内已有 `round4 P2-1` 注释，约 :731）。

**建议补进 DESIGN §8 第 19 项的可验收项**（不改动既有条文，只追加）：① 单轨 integrated loudness 与 −23.0 LUFS 相差 ≤ 1 LU；② 母线真峰值 ≤ −1 dBTP；③ ducking 斜坡 600 ms、恢复 1.2 s（与第 18 项同口径）；④ 「听感待人工试听」应改为**至少一次人工试听 + 一次与真实录音的盲听对比**（依据：Tez 的 n=52 听评、Fineberg 的 n=54 听评都表明数值指标无法替代听感）。

---

## 矛盾与缺口

**矛盾 / 需裁决**
1. **ducking 深度三套数字打架**：DESIGN §8 第 18 项 −12 dB（已写、已实现）；Torcoli 等建议旁白对环境声 ≥ 15 LU（未直读原文）；WCAG 1.4.7 AAA 要求背景比语音低 ≥ 20 dB。**裁决建议**：保留 −12 dB 作为默认，但把人声底噪（咖啡馆）轨的 ducking 单独加深 3–6 dB（依据是信息掩蔽），并把 −15 LU / −20 dB 作为可选的「听书清晰度优先」档——**这需要修订 DESIGN §8 第 18 项**。
2. **「完成音」是否属于被禁的「庆祝」**：DESIGN §4.3 禁的是「成功弹窗、编号、排行或庆祝动效」，未提音效；`ChimeSource` 却是上行大三和弦琶音。**需主会话裁决**。
3. **1.2 s 恢复的语义**：DESIGN 写「停止后 1.2 s 恢复」，可读作「1.2 s 后开始恢复」或「用 1.2 s 恢复」。两种实现的可听感差别明显。
4. **海浪模型的内部矛盾（Tez 原文）**：模型描述里两条弥散浪的 AM LFO 频率由 UI 滑块给定（0.062–0.33 Hz），而文中又写「LFO 频率也由频率滑块决定」，与「浪周期 10–20 s」的文献值不是同一回事（0.062 Hz = 16 s、0.33 Hz = 3 s）。落地时取 0.05–0.1 Hz（10–20 s）作默认，把 0.33 Hz 留作「碎浪」。
5. **Fineberg 论文的单位不一致**：`d′ = d + 240·(1.4 − r)^5` 写作 seconds，但给出的界限 (2.45, 1290) 是毫秒。落地按毫秒（已在参数表注明）。

**缺口 / 待核实**
- **Torcoli 等 JAES 2019 原文未直读**（三个镜像 403）；其「22 人」「至少 10 LU / 15 LU」「上限 15 / 20 LU」「非专业比专业高 4 LU」均来自检索摘要、机构库摘要与 Fraunhofer 博客的一致转述。
- **Cirio 等 2016 crumpling 论文未直读**（PDF 两次失败）；「屈曲事件能量跨 6 个数量级」来自检索摘要。
- **Apple HIG `playing-audio` 与 Material m2 sound 页面为 JS 渲染，未直读**；本轮改用 Apple WWDC17 文字稿与 Google design.google 文章作为一手材料。Material 的具体音效时长/音量规范**未取得**。
- **真实钟摆擒纵机构、真实柴火、真实翻书的频谱参数未找到权威来源**，参数表中相应数值全部标 ⚠（研究者设定）。
- **阵风统计、远处雷事件率、纺织娘噪声床带宽**无来源，均为研究者设定。
- **调频噪声的带宽**（AM 约 4.5–5 kHz、FM 约 15 kHz）本轮未核实，参数表写 200–4000 Hz 并标待核实。
- **电台音频在哪一侧实现**（WebView 内 `<audio>` / Web Audio，还是原生 rodio）本轮未能确认（无 grep）；调频噪声的落点因此未定。
- **`ChimeSource` / `set_ducking` / `apply_mix` 在 `soundscape.rs` 之外的调用点未枚举**（本地只有 `read`，无 grep / bash）；改动这些接口前必须先枚举。
- **睡眠定时「末 60 秒渐弱」是否已在 app 层实现**未核实（`soundscape.rs` 只有 0.26 s 停播淡出）。
- **CPU 数字全部为研究者估算**（按谐振器数 × 采样率 × 每次约 6 flops），未实测；落地前请用 `divan` / `criterion` 实测。
- `biquad 0.6.0`、`dasp`、`rtrb` 的版本本轮未复查（沿用 R06）。

---

## 来源清单

**保留（官方 / 一手 / 论文）**
- [Tez, Selfridge & Reiss, *Ocean Wave Sound Synthesis and Perceptual Evaluation*, AES 152 (2022)](https://joshreiss.github.io/documents/2022/Tez%20AES152.pdf) — 海浪与背景风的全部参数 + n=52 听评；本轮海浪轨的直接来源。
- [Fineberg, Walters & Reiss, *Advances in Thunder Sound Synthesis*, arXiv:2204.08026](https://arxiv.org/pdf/2204.08026) — 雷的四段结构与参数、n=54 听评、「太完美」的差评原文。
- [Chadwick & James, *Animating Fire with Sound*, SIGGRAPH 2011](https://dougjam.github.io/demos/fire-bandwidth-extension/docs/2011%20Chadwick%20-%20Fire%20Sound_rekt.pdf) — 火焰声 f^−2.5 幂律谱与带宽扩展参数。
- [Kersten & Purwins, *Fire texture sound re-synthesis…*, DAFx-12 (2012)](https://www.dafx12.hosted.york.ac.uk/papers/dafx12_submission_65.pdf) — 火的三层结构、Poisson 前景、背景/前景耦合的教训。
- [Hirtenlehner & Römer, *Selective phonotaxis of female crickets…*, PLoS ONE 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC3929774/) — 蟋蟀脉冲/组/载波的全部实测值。
- [Rosen, Souza, Ekelund et al., *Listening to speech in a background of other talkers*, JASA 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3631264/) — babble 人数与掩蔽的关系、30 Hz 包络与 12 通道声码配方。
- [Inácio, Henrique & Antunes, *The physics of tibetan singing bowls*](https://www.sea-acustica.es/archivo/publicaciones/revista_VOL35-12_05_01.pdf) — 颂钵模态表、拍频机制、4·Ω_puja 起伏、阻尼系数。
- [Understanding SC 1.4.2 Audio Control (W3C)](https://www.w3.org/WAI/WCAG22/Understanding/audio-control.html) / [Understanding SC 1.4.7 Low or No Background Audio (W3C)](https://www.w3.org/WAI/WCAG22/Understanding/low-or-no-background-audio.html) — 3 秒自动播放门槛、背景比语音低 20 dB。
- [EBU R 128 s2 v2.0 *Loudness in Streaming*](https://tech.ebu.ch/docs/r/r128s2v2_0.pdf) — 关闭 R06 的待核实项。
- [Apple WWDC17 *Designing Sound* 文字稿](https://developer.apple.com/videos/play/wwdc2017/803/) — 界面音效「稀疏 / 很轻 / 可关闭 / 10 ms 对齐 / 打字变快降音量」。
- [Google design.google *Good Vibrations*](https://design.google/library/ux-sound-haptic-material-design) — 「越频繁越不侵入」「刻意使用沉默」。
- [Brewster, Wright & Edwards, *Earcon construction guidelines*](https://www.dcs.gla.ac.uk/~stephen/earcon_guidelines.shtml) — 音高 125 Hz–5 kHz、≥ 82.5 ms、0.1 s 间隔、强度窄带。
- [Brewster, *Using non-speech sound to overcome information overload*, Displays 1997](https://eprints.gla.ac.uk/3249/1/Displays22.pdf) — 2.00 s vs 4.21 s 错误恢复、无烦扰差异。
- [Buxton et al., *A synthesis of health benefits of natural sounds…*, PNAS 2021（Europe PMC 摘要）](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:%2210.1073/pnas.2013097118%22&resultType=core&format=json) — g = −0.60 / 1.63、36 篇、221 站点。
- [Ingendoh, Posny & Heine, *Binaural beats to entrain the brain?*, PLOS ONE 2023（Europe PMC 摘要）](https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:%2210.1371/journal.pone.0286023%22&resultType=core&format=json) — 14 篇里 8 篇与夹带假设矛盾。
- crates.io API：[rodio](https://crates.io/api/v1/crates/rodio)、[cpal](https://crates.io/api/v1/crates/cpal)、[audio_thread_priority](https://crates.io/api/v1/crates/audio_thread_priority)、[fundsp](https://crates.io/api/v1/crates/fundsp) — 版本与许可事实。

**保留但仅摘要级（未直读原文）**
- [Torcoli et al., JAES 67(12) 2019（ducking 15 LU）](https://aes.org/publications/elibrary-page/?id=20308) — 三个镜像 403，只有摘要与转述。
- [Cirio et al., *Crumpling Sound Synthesis*（SIGGRAPH Asia 2016）](http://www.cs.columbia.edu/cg/crumpling/crumpling-sound-synthesis-siggraph-asia-2016-cirio-et-al.pdf) — PDF 抓取失败，只有检索摘要。

**拒绝 / 降权**
- Terwagne & Bush《Tibetan singing bowls》(Nonlinearity 2011) — PDF 抓取失败（terminated），其「模态对导致拍频」的说法已由 Inácio 等的直读原文覆盖。
- 各类「UI 音效响度规范」博客（sonusgearflow / assetloom / rasterloom / cotorano 等）— 无标准出处、互相矛盾（−24 LUFS、−27…−17 LUFS、−8 dBFS 等），仅作「业界做法很多」的反例，不进参数表。
- Material Design m2 sound 页面 — JS 渲染无法直读，且 m3 页面抓取失败。
