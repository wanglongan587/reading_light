# lane/soundscape · 声景真实感（第三轮）

> 依据：`docs/research/round3/R06-procedural-soundscape.md`（全文）、`DESIGN.md` v2.4 §8 #19、既有 `crates/desktop/src/soundscape.rs`。
> 改动文件：`crates/desktop/src/soundscape.rs`、`crates/desktop/Cargo.toml`（仅 rodio 钉版本）。`Cargo.lock` **未改动**（本来就解析到 0.20.1）。
> 状态标记：【已验证通过】= 有自动化证据；【已实现未验证】= 代码已落地但只能靠人耳确认；【已放弃】= 本 lane 不做并写明原因。

## 做了什么

### 1. 事件间隔改 Poisson（指数分布），密度不变 —— 【已验证通过】

`soundscape.rs::poisson_gap_frames(u, rate_hz, fs) = −ln(u)/λ·fs`，`Rng::unit_open()` 提供 `u ∈ (0,1]`。四处事件全部改成按**速率**（事件/秒）而不是按固定帧数触发，速率由旧均匀间隔的**期望值**换算，密度逐轨不变：

| 轨 | 旧间隔（帧 @44.1k） | 旧均值 | 新速率 | 锚点 |
|---|---|---|---|---|
| 雨滴 | `3_200 + rng%9_800` | 8_100 帧 = 0.1837 s | `RAIN_DROP_RATE_HZ = 5.444/s` | `step_rain` |
| 柴火爆裂 | `3_400 + rng%13_500` | 10_150 帧 = 0.2302 s | `FIREPLACE_CRACKLE_RATE_HZ = 4.345/s` | `step_fireplace` |
| 星穹风铃 | `28_000 + rng%44_000` | 50_000 帧 = 1.1338 s | `COSMOS_CHIME_RATE_HZ = 0.882/s` | `step_cosmos` |
| 琴音 | `36_000 + rng%22_000` | 47_000 帧 = 1.0658 s | `PIANO_NOTE_RATE_HZ = 0.938/s` | `step_piano` |

- 琴音用**带下限的移位指数**：`Δ = 0.35 s + Exp(λ')`，`PIANO_GAP_RATE_HZ = 1/(1.0658 − 0.35)`，均值仍等于旧均值。理由：纯指数会给出接近 0 的间隔，琶音会糊成一片；下限保证可弹奏性，密度不变。
- R06 建议的「对数均匀（0.85–1.35 s）」**未采用**（见规格增量第 5 条）。
- 单测 `event_rates_preserve_the_previous_uniform_gap_means` 逐轨锁死「速率 ⇔ 旧均匀间隔均值」的换算。

### 2. 衰减与频率挂钩（van den Doel） —— 【已验证通过】

- `bubble_damping(f) = 0.043·f + 0.0014·f^1.5`、`t60_from_damping`、`bubble_t60`、`decay_per_sample(t60, fs)`。
- 雨滴 `slot.decay` 从常数 `0.9985`（T60 固定 0.104 s）改为 `decay_per_sample(bubble_t60(freq), fs)`：740 Hz → T60 0.115 s，1920 Hz → T60 0.035 s（高频成为短促的「嗒」，低频才拖尾）。
- 柴火爆裂包络 `0.990/样本` 换成等效 T60（15.6 ms）的采样率无关写法。

### 3. 风铃 / 琴音改多模态合成 + 接触时长瞬态 + 早期反射 —— 【已验证通过（数值）／已实现未验证（听感）】

- `Mode`：二阶谐振器 `H(z) = b0·(1 − z⁻²)/(1 − a1 z⁻¹ − a2 z⁻²)`，`R = 10^(−3/(T60·fs))`、`cosθ = (2R/(1+R²))·cos ω0`（Lukkari & Välimäki 2004），`b0 = gain/2` 使单位面积力脉冲的响应峰值 ≈ `gain`；`(1 − z⁻²)` 分子去掉直流（激励是单极性力脉冲）。
- `ModalVoice`：每声部独立模态库（`[Mode; 5]`，f64 状态，18 s 的 T60 在 f32 下会掉精度）。新敲击**不复用仍在响的系数**：先以 5 ms 斜坡把旧余音淡出，再清零状态并换系数（避免「移动极点 = 移动已经在里面的声音」）。
- `StrikeSpec` / `excitation()`：接触时长 = 升余弦力脉冲（单位面积），风铃 0.35 ms、琴 2.4 ms；风铃另有 3 个 15 ms 内的微碰撞脉冲串（间隔与幅度抖动）。周期短于接触时长的模态自然不被激励 → 硬度是接触时长而不是音量。
- 星穹：`chime_strike()` 用实测五管风铃的**模态比** `1 : 2.6852 : 5.0746 : 8.0355 : 11.4372`、**增益比** `[0.0787, 0.1849, 1.0000, 0.0136, 0.0275]`（第 3 模态主导）、T60 `[18, 6, 2, 1, 0.5] s`；5 根管取原五声音阶 `[523.25, 587.33, 659.25, 783.99, 880.0]` 为基频，**每管固定声像** `0.20/0.35/0.50/0.65/0.80`（不随机）。
- 琴韵：`piano_strike()` 3 个分音 `f_k = k·f0·√(1 + B·k²)`（`B = 0.0004`，**待标定**），增益 `1 / 0.24 / 0.06`，`T60 = 2.4 s·(440/f0)^0.35`，高次分音 `T60/√k`。
- `EarlyReflections`：4 个 7/13/21/29 ms 抽头、正负交替增益、左右不对称的单声道发送（不是混响，只是把敲击和尾巴分开）。星穹与琴韵各接一路。
- `advance_pings()` 现在只服务雨滴（单正弦 + 频率相关阻尼），`warm_overtone` 分支删除。

### 4. 粉噪按实际采样率重新设计 —— 【已验证通过】

- 删除 Paul Kellet 44.1 kHz 硬编码系数。`PinkFilter::new(fs, seed)` 在构造时**按采样率设计**：10 个对数间隔（8 Hz 起）一阶低通 + 3 个交替符号极点 + 1 个纯白分支（极点 0），每分支由**独立白噪**驱动（功率可加），权重用**非负最小二乘**拟合使总功率响应 = `1/f`（20 Hz–20 kHz，1/4 倍频程探针，相对误差加权）。
- 输出按解析方差归一到 `PINK_TARGET_RMS = 0.192`（= 旧 Kellet 滤波器在 44.1 kHz 下的 RMS），各采样率电平一致，底噪响度不变。
- `TrackEngine` / `SoundscapeSource` 全面采样率感知：一阶平滑系数、泄漏积分极点、biquad、事件间隔、淡入淡出全部由 `fs` 推出；`Source::sample_rate()` 返回实际值。新增 `SoundscapeSource::with_mix_handle_and_signals_at_rate(mix, signals, sample_rate)`。

### 5. rodio —— 【已验证通过（0.20.1）／已放弃（0.23）】

- `crates/desktop/Cargo.toml`：`rodio = "0.20"` → `"0.20.1"`（最小的未 yank 补丁）。`Cargo.lock` 原本就解析到 **0.20.1**（`version = "0.20.1"`, checksum `e7ceb660…`），因此**锁文件无需改动**，`cargo check --locked` 通过。
- **升 0.23 已放弃**：`Sink → Player`、`OutputStream → MixerDeviceSink`、`StreamError → OsSinkError`、`current_frame_len → current_span_len` 等改名会波及 `app/mod.rs`、`radio.rs`、`tts.rs`（非本 lane 文件），且 rodio 0.20 已通过 `UniformSourceIterator` 把 44.1 kHz 源重采样到设备采样率，本 lane 的采样率感知设计已覆盖「设备 48 kHz」的频谱正确性。风险：仍落后 3 个大版本、无默认设备自动重路由。

### 6. 统计性质单测 —— 【已验证通过】

新增 8 个测试（全部在 `soundscape.rs` 底部 `#[cfg(test)] mod tests`），既有 6 个测试保持全绿。

## 为什么（引用研究结论编号）

- 事件间隔：R06 摘要 P0-1、发现 A1（van den Doel 2005 §5：每半径一档独立 Poisson）、避坑清单 1。
- 频率–阻尼：R06 摘要 P0-2、发现 A1（`d = 0.043f + 0.0014f^1.5`）、避坑清单 2。
- 模态与瞬态：R06 摘要 P0-3、发现 A2（Lukkari 实测表与增益比）、发现 A3（接触时长 0.2–3.2 ms）、发现 A4（15 ms 内微碰撞脉冲串）。
- 粉噪采样率：R06 摘要 P1-5、发现 A7（Kellet 系数仅 44.1 kHz 成立）、发现 12（rodio 0.21 修的正是同一问题）。
- rodio：R06 发现 9（0.20.0 yanked，0.20.1 未 yank）、发现 12（0.21–0.23 改名清单）。
- 立体声去相关 / 早期反射：R06 §1 表「立体声策略」、§2.4（本 lane 只做早期反射，**不做**混响总线）。

## 验证证据

命令（共享缓存，`CARGO_TARGET_DIR=E:/reading_light/target`）：

```
cargo fmt --all
cargo check -p glow-reading --features ui-test --locked                  # Finished `dev` profile
cargo test  -p glow-reading --features ui-test,smoke-test --locked --no-run
cp E:/reading_light/target/debug/deps/glow_reading-22ceb589669535d0.exe target-lane/soundscape-tests.exe
./target-lane/soundscape-tests.exe soundscape --nocapture
```

真实输出（收尾复跑，rodio 钉到 0.20.1 且 `cargo fmt` 之后）：

```
running 16 tests
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 164 filtered out; finished in 58.32s
soundscape Rain: rms=0.1753 (-15.1 dBFS), peak=0.6015
soundscape Fireplace: rms=0.1885 (-14.5 dBFS), peak=0.6876
soundscape Breeze: rms=0.2180 (-13.2 dBFS), peak=0.7400
soundscape Cosmos: rms=0.1975 (-14.1 dBFS), peak=0.5124
soundscape Train: rms=0.1633 (-15.7 dBFS), peak=0.6510
soundscape Piano: rms=0.1888 (-14.5 dBFS), peak=0.5486
```

逐项：

- 既有 6 个测试全绿；`all_soundscape_presets...` 断言区间**未改**（rms 0.14–0.38、peak ≤ 0.88），上表为实测电平。
- `poisson_event_gaps_follow_an_exponential_distribution`：3 轨各 20 000 个间隔，均值与指数律期望相差 < 3%，对 Exp(λ) 的 KS 统计量 < 1.63/√N（α=0.01），且最短间隔 < 5% 期望（均匀分布不可能）。
- `event_rates_preserve_the_previous_uniform_gap_means`：4 轨速率与旧均值逐一对齐（1e-9），含琴音移位指数的均值校验。
- `bubble_t60_falls_monotonically_with_frequency`：100 Hz–~35 kHz 单调下降；400 Hz → 0.243 s、1500 Hz → 0.0474 s（论文引值 0.22 / 0.047）。
- `struck_mode_reaches_its_designed_t60`：400 Hz/0.22 s、1500 Hz/0.047 s、1000 Hz/0.5 s 三个模态，敲击后 T60 处实测 −60 dB ±1.5 dB（按一个周期取峰值，避免单样本相位假象）。
- `chime_strike_uses_five_modes_with_the_measured_gain_ratios`：5 模态、增益表与实测一致、模态比逐个对齐且比谐波列更「拉伸」、T60 递减、微碰撞 ≤ 15 ms。
- `strike_hardness_is_a_contact_time_not_a_volume`：同幅度同模态，3.2 ms 软接触对 1.2 kHz 模态的激励峰值 < 硬接触（0.2 ms）的一半。
- `pink_noise_has_equal_power_per_octave_at_every_sampling_rate`：22.05 / 44.1 / 48 / 96 kHz 四档，倍频程带功率斜率 |slope| < 0.4 dB/oct（粉噪 = 每倍频程等功率，即 PSD −3 dB/oct）、单带残差 < 1.5 dB、解析设计响应在 20 Hz–20 kHz 内偏离 1/f < 0.5 dB、RMS = 0.192 ± 0.02。
- `soundscape_source_honours_an_explicit_device_sample_rate`：48 kHz 源 96 000 样本有限、不削波。

原生界面自检：未做（本 lane 只改音频合成，不涉及界面；无截图）。

> 共享缓存注意事项：`E:/reading_light/target` 下多个 lane 的同名 `glow-reading` 测试二进制会互相覆盖（实测出现过「跑的是别人 worktree 的旧二进制」，表现为测试名单里没有本 lane 的新测试）。收尾用 `--features ui-test,smoke-test` 取得本 worktree 独有的元数据哈希（`glow_reading-22ceb589669535d0.exe`），复制到私有 `target-lane/` 后执行；**`target-lane/` 未提交**（`git status` 干净，见下）。

## 人工试听重点（听感无法自动化验证）

改动的参数与预期听感：

1. **雨滴**：间隔从「等间隔节拍」变为「疏密不均」；740 Hz 的滴声余音约 0.115 s，1920 Hz 的滴声约 0.035 s（原来一律 0.104 s）。预期：高频滴声变短促、清脆，低频滴声仍有水感；**风险**：若整体变「干」，可把 `bubble_damping` 的常数项调小。
2. **星穹风铃**：从单正弦（基频 523–880 Hz）变成 5 模态金属管，主能量在第 3 模态（约 2.6–4.5 kHz），带 0.35 ms 硬接触与 15 ms 内二次碰撞；每根管固定声像。预期：明显更「金属器物」、更亮；**风险**：若偏亮/偏刺，可把 `CHIME_STRIKE_AMP`（0.17）调低或把 `CHIME_CONTACT_SECONDS` 调到 0.6 ms。
3. **琴韵**：3 个分音 + 轻微非谐 + 2.4 ms 软接触（高频分音被接触脉冲自然压低），音符间隔带 0.35 s 下限的指数分布。预期：更接近「毡槌电钢」，节奏更像即兴而不是节拍器；**风险**：非谐系数 `PIANO_INHARMONICITY_B = 0.0004` 为研究者设定，未经真实钢琴标定，可能偏「电钢」或偏「木」；节奏若过于随机，把 `PIANO_MIN_GAP_SECONDS` 从 0.35 提到 0.5。
4. **柴火爆裂**：只有间隔分布变了（音色仍是带通噪声 × 15.6 ms 包络，R06 P1-6 未做）。
5. **底噪（雨/壁炉/微风/海轨）**：粉噪改为按采样率设计，44.1 kHz 下电平与频谱与旧 Kellet 等效（±0.5 dB），不应有可闻变化。

需要人工确认：整体电平是否仍舒适（单轨 rms 0.16–0.22，未做 LUFS 归一）、风铃亮度、琴的节奏是否过于随机。

## 规格增量（需要写进 DESIGN.md 的条文）

1. §8 #19 可补一条可验收项：「事件间隔服从指数分布（Poisson），按速率而非固定帧数触发；各轨事件密度与历史一致」。
2. §8 #19 可补一条：「衰减由频率决定（van den Doel `d = 0.043f + 0.0014f^1.5`），同一轨内高频事件比低频事件衰减更快」。
3. §8 #19 可补一条：「风铃/琴音为多模态合成（风铃 5 模态、实测模态比与增益比），敲击硬度由接触时长决定，非音量」。
4. §8 #19 可补一条：「程序化底噪（粉噪）在任意设备采样率下保持 1/f 频谱与一致电平」。
5. 与 R06 的分歧（需主会话裁决）：R06 建议琴音间隔改**对数均匀**（0.85–1.35 s），本 lane 按任务要求改为**带 0.35 s 下限的指数分布**（均值不变）。若主会话倾向对数均匀，只需改 `step_piano` 的间隔计算。

## 风险与未完成

- **听感未验证**【已实现未验证】：全部改动只有统计/数值验证，没有人工试听（见上）。
- **已放弃**（R06 建议但不在本 lane 任务内，或需别人配合）：共享混响总线（§2.4）、单轨 −23 LUFS 烘焙、ducking/推子时间常数、母线 tanh、柴火 4 模态木质爆裂、Lukkari 风力能量状态机（会改变事件密度，与「密度不变」冲突）、biquad 系数降到控制率、rodio 0.23 迁移。
- **风铃 T60 `[18, 6, 2, 1, 0.5] s`、钢琴 `T60 = 2.4·(440/f0)^0.35`、非谐 B 均为研究者设定**，无实测来源；管基频取原五声音阶而非 R06 建议的「实测表整体上移 2 倍」（后者与现有 C 大九和弦 pad 不协和）。
- **粉噪 20 kHz 以上不受约束**（拟合带上限），48 kHz 设备上 20–24 kHz 会偏离 1/f（理论 20 kHz 处 +0.38 dB，可闻度可忽略）。
- **新构造函数未被使用**：`with_mix_handle_and_signals_at_rate` 目前没有调用方；实际播放仍走 44.1 kHz + rodio 重采样（频谱正确，仅多一次线性重采样）。
- **共享 target 缓存的二进制覆盖风险**：见「验证证据」的说明；集成阶段跑测试时建议核对二进制内的测试名单或用私有 target。

## 需要别人配合

1. 若要让声景真正按设备采样率合成（省掉 rodio 的一次重采样），需要在 `app/mod.rs::start_audio`、`radio.rs`（3 处）与 `tts.rs` 创建 `SoundscapeSource` 的地方改用 `with_mix_handle_and_signals_at_rate(mix, signals, 设备采样率)` —— 这些文件不在本 lane。
2. rodio 升 0.23（默认设备自动重路由、48 kHz 默认、`Resample`）需要 `app/mod.rs` / `radio.rs` / `tts.rs` 一起改 API，建议单独立工单。
3. 集成阶段请重建 `web/dist`（本 lane 未碰 web）。
