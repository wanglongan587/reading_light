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
