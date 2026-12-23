# lane/audio · 声景与听书（第四轮重跑）

> 依据：`docs/research/round4/R10-soundscape-ui-audio.md`、`docs/research/round4/R09-tts-listening-2026.md`、`DESIGN.md` §8 第 17 / 18 / 19 项。
> 拥有的文件：`crates/desktop/src/soundscape.rs`、`crates/desktop/src/tts.rs`、`crates/core/src/tts.rs`、`crates/core/src/segment.rs`。
> 纪律：每完成一项立刻提交；本文件随每项更新，被杀时也能读到已完成的部分。

## 做了什么

### ① ducking 600 ms 斜坡 + 1.2 s 恢复（已提交 `33035b8`）

- **先枚举调用点**（全仓库 `set_ducking` 共 6 处，**全部传 bool**）：`crates/desktop/src/app/features.rs:838`、`:1891`、`crates/desktop/src/app/mod.rs:2992`、`:3014`、`crates/desktop/src/radio.rs:2439`、`:2499`。因此**签名不变**（`set_ducking(&self, active: bool)`），时间策略整体搬进音频线程，宿主零改动。
- `crates/desktop/src/soundscape.rs`：
  - 新增常量与包络（`soundscape.rs:20-45`）：`DUCK_GAIN_DB = -12.0` / `duck_gain()`（0.2512，取代旧落点 0.24 ≈ −12.4 dB）、`DUCK_ATTACK_MS = 600`、`DUCK_HOLD_MS = 1_200`、`DUCK_RELEASE_MS = 600`；`DuckRamp`（f64 状态，按采样率推帧数与步长，线性幅度斜坡）。
  - `SoundscapeHandle` / `SoundscapeSource` 的 `duck_target: AtomicU32 + smoothed_duck`（τ = 18.9 ms 一阶平滑）换成 `duck_requested: AtomicBool + duck: DuckRamp`；`synthesize_frame` 改为 `fade_in * fade_out * self.duck.advance(want_duck)`。
  - 语义（写进代码注释）：请求压低 → 600 ms 线性降到 −12 dB；请求撤回 → **保持 1.2 s**（避免句间停顿抽走又弹回）→ 600 ms 线性回升；恢复途中再次请求压低则从当前电平继续下行（不跳变）。
- `crates/desktop/src/tts.rs`：`DuckEnvelope` 改为**直通**（原来自带 1.2 s 宿主延迟；斜坡落地后两处都延迟会叠成 2.4 s）；`DUCK_ATTACK_MS` / `DUCK_HOLD_MS` / `duck_gain()` 改为从 `crate::soundscape` 转出（一个概念一处常量）。
- 新增单测（`soundscape.rs`）：`ducking_ramps_over_600ms_holds_1200ms_and_releases_over_600ms`（44.1 kHz 与 48 kHz 两档断言：半程 = 中点、600 ms 到位、差 2 帧仍在斜坡上、保持期不动、保持 + 600 ms 回到 1.0）、`ducking_re_requested_during_a_release_resumes_from_the_current_level`、`soundscape_source_drives_its_duck_gain_from_the_handle`；`tts.rs` 的 `duck_envelope_*` 改为断言直通。

### ② 夜虫层按实测蟋蟀重写（已提交 `a28b16a` + `9c2af4d`）

- `crates/desktop/src/soundscape.rs`：删掉 `step_breeze` 里的「28 Hz 颤音 × 9.7 s 起伏 × 2.68/3.12 kHz 载波」，换成 4 只实测蟋蟀（`Cricket`，Hirtenlehner & Römer 2014）：
  - 每组 **4 个脉冲 × 23 ms**、脉冲间隔 **16 ms**（整组 140 ms）、起落 2 ms（升余弦）；组周期 **400–600 ms**（四只分别 0.600 / 0.462 / 0.400 / 0.520 s，逐组 ±8 % 抖动）。
  - 载波 **4.9 kHz**（最近的一只，雌虫听觉最佳频率）+ 4.7 / 5.3 / 4.4 kHz（实测 4.0–5.3 kHz 区间）。
  - **各自固定声像** 0.38 / 0.15 / 0.85 / 0.62；距离衰减 −6 / −10 / −14 / −18 dB + 8 kHz 一阶低通；起始相位错开（0.11 s 起每只 +0.27 s）。
  - `step_breeze` 签名加 `frame`（需要帧计数做调度），调用点同步改。
- 新增单测 `crickets_chirp_in_four_23ms_pulses_on_a_measured_carrier`：逐只验证固定声像（左右比全程不变）、FFT 峰值落在载波（±1 %）、每组恰好 4 个脉冲、脉冲长 23 ms ±1.5 ms、脉冲间隔 16 ms ±1.5 ms、组间隔落在 400–600 ms ±8 % 且均值等于设定值。

### ③ 事件幅度重尾 + 背景耦合（已提交 `6659e9f`）

- `crates/desktop/src/soundscape.rs`：
  - 新增 `heavy_tail_amp(u, a_max, exponent)`：`A = a_max · u^4`，下限为相对 `a_max` 的 −40 dB（避免事件沉进底噪）。
  - 雨滴幅度：`0.14 + u·0.12`（均匀 0.14–0.26）→ `0.26 · u^4`；柴火爆裂：`0.42 + u·0.46`（均匀 0.42–0.88）→ `0.88 · u^4`。
  - 柴火背景层（lapping）增益**跟随爆裂能量**：每次爆裂把 `crackle_energy` 加上本次幅度（上限 1.5），逐帧按 τ = 120 ms 衰减，底噪乘 `1 + 0.4 · energy`（`background_coupling_gain()`）。依据：Kersten & Purwins（DAFx-12, 2012）——与前景事件不同步的噪声爆发会让重合成比原声更吵。
  - `trigger_crackle` 的归一化分母改为 `FIRE_CRACKLE_AMP_MAX`（旧硬编码 0.88）。
- 新增单测：`event_amplitudes_are_heavy_tailed_instead_of_uniform`（2 万样本：中位数 < 均值的一半、多数事件低于旧均匀下限、对 `u^4` 的 KS < 1.63/√N）、`fireplace_bed_follows_the_crackle_energy_with_a_120ms_tau`（首次爆裂后底噪增益 > 1，抑制后续事件后一个 τ 能量回落到峰值的 1/e）。

## 验证证据

命令（worktree 内 `target` 已联接到 `E:\reading_light\target`）：

```
cargo fmt --all
RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets   # Finished dev profile，仅剩 app/tests.rs 的既有 warning
RUST_MIN_STACK=8388608 cargo test  -p glow-reading --features ui-test --locked -- soundscape tts
```

`cargo test … -- soundscape tts` 真实输出（31 个用例）：**29 passed / 2 failed**，其中

- `soundscape::tests::ducking_ramps_over_600ms_holds_1200ms_and_releases_over_600ms` 第一次失败是**测试自身的阈值写错**（差 2 帧的余量 5.7e-5 小于我写的 1e-4），改为按 `2 × 步长` 断言后通过。
- `soundscape::tests::rodio_default_output_pulls_real_frames_from_soundscape` 两次失败（`pulled=0` / `pulled=14`）为**环境抖动**：把 `soundscape.rs` / `tts.rs` 回退到 `HEAD~1` 复跑该用例 **ok**，回到 `HEAD` 复跑同样 **ok**（`1 passed`）。该用例依赖真实输出设备与机器负载，与本项改动无关。

其余 soundscape / tts 用例全绿（含 `multi_track_recipe_and_tts_ducking_scale_cleanly`，其量电平窗口已按新斜坡改为等 600 ms 斜坡走完再量）。

> **共享 target 的二进制串扰（实测）**：`target` 联接到 `E:\reading_light\target` 后，别的 worktree 会用同一个 `glow_reading-99c2e97cd5666494.exe` 覆盖本 worktree 的产物（出现过「跑起来没有本 lane 新测试」与 `LNK1104 无法打开文件…exe`）。**验证一律加 `smoke-test` feature 取本 worktree 独有的元数据哈希**（`glow_reading-22ceb589669535d0.exe`）。

② 的真实输出（`--features ui-test,smoke-test -- soundscape --nocapture`）：**21 passed / 0 failed**，各轨电平与改前一致（夜虫层能量相对风声底噪很小）：

```
soundscape Rain: rms=0.1753 (-15.1 dBFS), peak=0.6015
soundscape Fireplace: rms=0.1885 (-14.5 dBFS), peak=0.6876
soundscape Breeze: rms=0.2180 (-13.2 dBFS), peak=0.7400
soundscape Cosmos: rms=0.1975 (-14.1 dBFS), peak=0.5124
soundscape Train: rms=0.1633 (-15.7 dBFS), peak=0.6510
soundscape Piano: rms=0.1888 (-14.5 dBFS), peak=0.5486
```

③ 的真实输出（同上命令）：**23 passed / 0 failed**；电平变化只有柴火（背景层被爆裂顶起来）：

```
soundscape Rain: rms=0.1751 (-15.1 dBFS), peak=0.6015      # 改前 0.1753
soundscape Fireplace: rms=0.2007 (-13.9 dBFS), peak=0.7362  # 改前 0.1885 / 0.6876
soundscape Breeze: rms=0.2180 (-13.2 dBFS), peak=0.7400
soundscape Cosmos: rms=0.1975 (-14.1 dBFS), peak=0.5124
soundscape Train: rms=0.1633 (-15.7 dBFS), peak=0.6510
soundscape Piano: rms=0.1888 (-14.5 dBFS), peak=0.5486
```

`rms ∈ [0.14, 0.38]` 与 `peak ≤ 0.88` 断言**未改**。

## 需要修订 DESIGN.md 的条目

1. §8 第 18 项「**600 ms 压低斜坡未落地**」应改为已落地，并写明状态机口径：**压低 600 ms 线性斜坡 → 停止后保持 1.2 s → 600 ms 线性恢复**（R10 指出「1.2 s 后开始恢复」与「用 1.2 s 恢复」两种读法，本 lane 取「停止后保持 1.2 s 再开始恢复」，恢复斜坡 600 ms 为研究者设定、对称取值）。
2. §8 第 18 项的 −12 dB 现为精确值（`10^(-12/20) = 0.2512`，旧落点 0.24 ≈ −12.4 dB 已改）。
3. R10 建议的 −15 LU（Torcoli，CoA 下限）/ −20 dB（WCAG 1.4.7 AAA）**未采纳**（需修订规格才能改）。

## 需要别人配合

1. `crates/desktop/src/app/features.rs:834` 与 `app/mod.rs`：宿主侧 `DuckEnvelope` 已改直通，**不需要改代码**；但 `Action::TtsToggleDuck`（`features.rs:1889`）绕过包络直接写 `set_ducking`，语义仍正确（声景侧自己保持 1.2 s）。
2. `radio.rs:2439/2499` 的主持人语音压低同样自动获得 600 ms 斜坡（原来 19 ms），如需更短的斜坡需另立工单。

## 未完成与风险

- 听感待人工试听：本项只有数值 / 时序验证（斜坡时长、保持时长、恢复时长、−12 dB 落点），没有人工试听。
- `rodio_default_output_pulls_real_frames_from_soundscape` 在本机负载下会抖动（见上），集成阶段如遇失败先重跑。
