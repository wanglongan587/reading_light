# lane/soundscape-rain · 细雨事件率 Λ 400–1000/s + CPU 实测（第六轮）

> 依据：`docs/research/round4/R10-soundscape-ui-audio.md`（落地候选 Top5 #4、参数表 v3「细雨」行）、
> `docs/research/round3/R06-procedural-soundscape.md`（van den Doel 2005 §5–§6 密度参数）、
> `DESIGN.md` §8 第 19 项（v2.6 块里「细雨事件率：待实现」）。
> 拥有的文件：`crates/desktop/src/soundscape.rs`（只改这一个）。
> 状态：【已验证通过】= 有自动化证据；【已实现未验证】= 只能靠人耳确认。

## 做了什么

### ① 细雨从「一滴一声」改成气泡群（已提交 `7e8306e`）——【已验证通过（数值）／已实现未验证（听感）】

- **删掉**：`RAIN_DROP_RATE_HZ = 44_100 / 8_100 ≈ 5.4/s`（单一 Poisson 滴声）、`pings: [VoicePing; 4]`、
  `quietest_ping()`、`advance_pings()`、`RAIN_DROP_AMP_EXPONENT = 4`（雨不再用 `heavy_tail_amp`）。
- **新增**（`soundscape.rs:970–1076`）：
  - 50 档半径 `r ∈ [0.5, 7] mm` 对数分布（`rain_radius_mm`，`:1013`），`f = 3/r`（`bubble_freq_hz`，`:1008`）
    → 6 kHz … 428 Hz；
  - 每档**独立 Poisson 过程**，速率 `λ_k = Λ · w_k`，`w_k ∝ 1/r^γ`、**γ = 5**（`rain_rate_weight`，`:1019`），
    权重在 `TrackEngine::new` 里归一化（`:1273–1284`）；
  - **Λ = 400–1000 /s**（`RAIN_LAMBDA_MIN_HZ` / `RAIN_LAMBDA_MAX_HZ`，`:982–983`），由 0.05–0.2 Hz 的慢随机过程
    推动（目标值每 5–20 s 重抽、一阶平滑 0.33 Hz，`:1408–1421`；**不是正弦 LFO**）；
  - **64 个二阶谐振器池**（`RAIN_RESONATORS`，`:989`；`BubbleSlot`，`:1036`）：每个气泡是
    `y[n+1] = 2R·cos(w)·y[n] − R²·y[n−1]`，初值 `y[0]=0, y[1]=a·R·sin(w)`，即
    `ι(t) = a·sin(2πft)·e^(−dt)`，R 由 `bubble_t60(f)`（van den Doel 频率–阻尼律）按采样率算出；
    空闲谐振器每帧只花一次比较（`advance_bubbles`，`:1339`）；分配取「最早结束 = 最安静」的那一个
    （`free_bubble`，`:1316`）；
  - 幅度 `a = D·r^1.5`、`D = u^10`（`bubble_amp`，`:1024`；van den Doel 2005 式(4)(5)，β = 10）；
    单气泡上限沿用旧滴声上限 `RAIN_DROP_AMP_MAX = 0.26`（`:999`），依据是原文「很大的气泡单独出现
    明显不自然」；实测只有 **1.3 %** 的气泡触到上限；
  - 每气泡随机声像 0.1–0.9（R10 参数表）。
- **铺底不变**：`step_rain` 拆成 `rain_bed(t)`（`:1390`，粉噪 LP 2.5 kHz + 2.45 kHz 空气带 + 起伏，逻辑与参数
  一行未改）与 `rain_bubbles(frame)`（`:1407`），`step_rain` 只是把两层相加（`:1382`）。
- **采样率无关**：半径、权重、极点到帧的换算全部按传入 `fs` 计算（48 kHz 用例通过）。

### ② CPU 实测（dev profile 实测已出，release 复测见「验证证据」）——【已验证通过】

- 新增 `six_tracks_synthesise_faster_than_realtime`（`:2921`）：六轨全部 1.0，量 20 s 音频的合成墙钟时间，
  另量「五轨不含雨」与「只有雨」作对照。

### ③ 断言更新 ——【已验证通过】

- `rms ∈ [0.14, 0.38]`、`peak ≤ 0.88` **未改**（雨轨实测 rms 0.1757、peak 0.6069，仍在原区间内）。
- 三个既有用例**去掉雨这一行**（不是放宽，是雨不再走那条定律，改由新用例覆盖）：
  - `event_amplitudes_are_heavy_tailed_instead_of_uniform`：雨改用 `a = D·r^1.5`，由
    `rain_bubble_amplitudes_grow_with_the_radius_and_a_heavy_tailed_depth` 覆盖（重尾断言保留：中位数 < 0.02×均值，
    并核对中位数/均值 = `0.5^10 × 11`）；
  - `poisson_event_gaps_follow_an_exponential_distribution`、`event_rates_preserve_the_previous_uniform_gap_means`：
    雨的「密度与历史一致」前提被本轮**故意打破**（5.4/s → 400–1000/s），壁炉 / 星穹 / 琴韵三行原样保留。
- 新增 4 个用例：`rain_bubbles_follow_a_fifty_bin_inverse_fifth_power_population`（`:2732`）、
  `rain_bubble_amplitudes_grow_with_the_radius_and_a_heavy_tailed_depth`（`:2819`）、
  `rain_drizzle_layer_is_audible_and_stays_under_the_bed`（`:2885`）、
  `six_tracks_synthesise_faster_than_realtime`（`:2921`）。

## 验证证据

命令（worktree 内 `target` 已联接到 `E:\reading_light\target`）：

```
cargo fmt --all
RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets   # Finished dev profile，仅剩 app/tests.rs 的既有 warning
RUST_MIN_STACK=8388608 cargo test  -p glow-reading --features ui-test --locked -- soundscape --nocapture
```

真实输出（**27 passed / 0 failed**，14.1 s）：

```
rain population: 42642 events in 60s = 710.7/s (mean Λ 707/s, Λ range 614–980), max 12 of 64 resonators ringing at once
rain population: 0.013 of the bubbles reach the 0.26 ceiling
rain layers: drizzle rms=0.0180 (-34.9 dBFS), bed rms=0.1462 (-16.7 dBFS)
soundscape Rain: rms=0.1757 (-15.1 dBFS), peak=0.6069
soundscape Fireplace: rms=0.1934 (-14.3 dBFS), peak=0.6940
soundscape Breeze: rms=0.2180 (-13.2 dBFS), peak=0.7429
soundscape Cosmos: rms=0.1980 (-14.1 dBFS), peak=0.5111
soundscape Train: rms=0.1630 (-15.8 dBFS), peak=0.6488
soundscape Piano: rms=0.1811 (-14.8 dBFS), peak=0.5583
soundscape CPU: six tracks synthesises 20s in 6.614s = 3.0x realtime (33.1% of one core)
soundscape CPU: five tracks without rain synthesises 20s in 4.735s = 4.2x realtime (23.7% of one core)
soundscape CPU: rain alone synthesises 20s in 1.215s = 16.5x realtime (6.1% of one core)
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 226 filtered out; finished in 14.11s
```

- **事件率**：60 s 内 42 642 个事件 = **710.7 /s**，实测 Λ 落在 614–980 /s（全程在 400–1000 内），与当帧生效的
  平均 Λ（707 /s）相差 < 5 %；50 档逐档计数与各自 Poisson 期望相差都在 5σ + 10 以内。
- **池大小**：同时在响的谐振器**最多 12 个**（池 64 个），取 64（区间下限）留了 5 倍余量，没有削声。
- **电平**：雨轨整体 rms 0.1757（改前 0.1751）、peak 0.6069（改前 0.6015），`rms ∈ [0.14, 0.38]` 断言未动；
  分层量得雨滴层 rms 0.0180（−34.9 dBFS）、铺底 0.1462（−16.7 dBFS）。
- **CPU（dev profile，未优化构建）**：六轨 3.0× 实时 = 单核 33.1 %；五轨不含雨 4.2×（23.7 %）；只有雨 16.5×
  （6.1 %）。也就是新雨层在未优化构建里多占约 **6 个百分点**（33.1 − 23.7 约 9.4 个百分点，含铺底与粉噪）。
  实时余量 3.0×，**未超预算，因此没有降低 Λ 或池大小**。
- 48 kHz 源（`soundscape_source_honours_an_explicit_device_sample_rate`，只开雨）通过。

## 需要修订 DESIGN.md 的条目（收尾 lane 统一写）

1. §8 第 19 项 v2.6 块「**细雨事件率：待实现**」应改为**已落地**，并写明口径：
   细雨 = 50 档半径（0.5–7 mm 对数分布）的**气泡群**，每档独立 Poisson、速率 ∝ `1/r^γ`（γ = 5），
   总速率 **Λ = 400–1000 事件/秒**（由 0.05–0.2 Hz 慢随机过程推动，不用正弦 LFO），幅度 `a = D·r^1.5`、`D = u^10`，
   64 个二阶谐振器池；旧口径（单一滴声 5.4 /s、4 个槽）作废。
2. §8 第 19 项 v2.5 块里「事件间隔服从指数分布……**各轨事件密度与历史一致**」需要补一句例外：
   **细雨除外**（本轮按 van den Doel 把密度提到 Λ 400–1000/s）。
3. §8 第 19 项「事件幅度重尾 `A = a_max·u^4`」需要补一句：**细雨改用物理幅度律** `a = D·r^1.5`、`D = u^10`
   （单气泡上限 0.26），壁炉仍是 `0.88·u^4`。
4. 「**听感待人工试听**」一句仍然成立（见下）。

## 需要别人配合

1. 集成阶段请重建 `web/dist`（本 lane 未碰 web）。
2. 试听：需要一个能听的人确认雨层电平（见「未完成与风险」第 1 条）。

## 未完成与风险

1. **听感待人工试听**：本项只有统计 / 数值验证（事件率、逐档 Poisson、池占用、电平、实时余量），没有任何人工试听。
   雨滴层 rms 比铺底低约 18 dB（−34.9 vs −16.7 dBFS），事件大多落在 4–6 kHz（铺底在 2.5 kHz 低通之外，
   掩蔽小），预期能听见一层细密的「沙沙」而不是大颗雨点；**如果太弱或太刺，只改一个常量**：
   `RAIN_BUBBLE_AMP_SCALE`（`soundscape.rs:994`，现 0.6）。研究者用同一模型算出的档位（供试听时参考，
   未落地）：0.6 → −34.8 dBFS / 上限触发 1.3 %；1.0 → −32.4 dBFS / 5.6 %；1.5 + 上限 0.6 → −27.1 dBFS / 1.7 %。
2. **幅度上限 0.26 是安全阀而不是物理量**：γ = 5 下大泡极罕见，但一旦出现（`r = 7 mm, u → 1`）会远超铺底，
   故沿用旧滴声上限截断；触发比例 1.3 % 已量出。
3. **Λ 的「随机游走」是研究者实现**：目标值每 5–20 s 重抽 + 0.33 Hz 一阶平滑（R10 只给「0.05–0.2 Hz 随机游走
   调 ±40 %」，本轮改成在整个 400–1000 区间内取值，均值 700）。若评审要严格 ±40 %，只需改
   `RAIN_LAMBDA_MIN_HZ` / `RAIN_LAMBDA_MAX_HZ`。
4. **未做的事**：池大小未做 128 档对照（实测最多 12 个同时在响，64 已留 5 倍余量）；没有改铺底、没有加共享混响；
   没有把雨滴层单独烘焙成 −23 LUFS（R10 的统一响度口径需修订规格才能改）。
5. `rodio_default_output_pulls_real_frames_from_soundscape` 依赖真实输出设备，本轮通过；集成阶段如遇失败先重跑。

## 规格增量登记

1. 细雨事件率：5.4 /s → Λ 400–1000 /s（约两个数量级），依据 van den Doel 2005 §6「Λ ≤ 1000/s = 滴水到轻雨」。
2. 细雨事件音色：单正弦滴声 → 50 档半径气泡群（`f = 3/r`、阻尼由 `bubble_t60` 给、幅度 `D·r^1.5`）。
3. 细雨容器：4 个 `VoicePing` → 64 个二阶谐振器池（空闲槽每帧一次比较）。
4. 与 R10 参数表的唯一口径差异：R10 写「Λ 被 0.05–0.2 Hz 随机游走调 ±40 %」，本轮改为「Λ 在 400–1000 /s 区间内
   取值」（任务书要求 Λ 取 400–1000/s；±40 % 与「400–1000」两种读法不兼容，取后者）。
