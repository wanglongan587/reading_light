# lane/desktop-journal · 呼吸室与手账提示按 R11 证据调整

> 只改了 `crates/desktop/src/app/mood_journal.rs`（唯一允许修改的文件），单测写在该文件内的 `#[cfg(test)] mod`。

## 做了什么

### 1. 呼吸室默认节奏改为 6 次/分（4 秒吸 + 6 秒呼，10 秒一周期）

- 新增 `BreathPattern` / `BreathStage` / `BreathTick` 与纯函数 `breath_tick`、`breath_session_secs_left`、`breath_session_ratio`、`breath_pattern_from_flags`（全部在 `mood_journal.rs` 内，`prism.rs` 未动）。
- 默认节奏 `BREATH_PATTERN_SIX_BPM`：吸气 4.0 s、屏息 0 s、呼气 6.0 s → 周期 10 s = 6 次/分；会话仍为 60 s（与 `app::next_deadline_wakeup` 里写死的 60 s 完成期限保持一致，避免倒计时漂移）。
- 4-7-8 降为**可选项**：`BREATH_PATTERN_FOUR_SEVEN_EIGHT`（4/7/8，周期 19 s），在待开始卡片上以开关按钮呈现，按钮文案直接标注「4-7-8 · 证据较弱」/「4-7-8 · weaker evidence」，选中后下方一行显示证据说明（默认：「研究中验证最多的频率（约每分钟 6 次）」；4-7-8：「证据较弱：对照研究里，它的效果弱于每分钟 6 次」）。
- 节奏选择存放在既有的 `self.spoilers` 标记里（`__journal_breath_pattern:<key>`），未新增结构体字段，因此不需要改 `mod.rs`。会话进行中禁止切换（`set_breath_pattern` 在 `breathing_started.is_some()` 时直接返回），避免倒计时与节拍错位。
- 阶段文案 / 倒计时 / 结束提示全部重写，中英文成对：
  - 阶段标签：慢慢吸气 / 轻轻屏息 / 缓缓呼出；Breathe In / Hold Gently / Breathe Out。
  - 阶段提示：吸气 · 4 秒 · 让呼吸慢下来 / 屏息 · 7 秒 · 停一停就好 / 呼气 · 6 秒 · 把气慢慢吐尽（英文对应）。**删除**了原 4-7-8 文案里的「感受微光充满胸腔」「把疲惫交给风」等情绪暗示。
  - 待开始文案：「坐下来一分钟，只帮你把呼吸放慢。」/「Sit for a minute. It only helps you slow your breathing down.」（只承诺「放慢呼吸」）。
  - 结束提示（R11 §S2）：「呼吸放慢了。要不要把屏幕放下？」/「Your breathing has slowed. Want to put the screen down?」，不追问原因、不打分；由 `__journal_breath_session_ran` 标记区分「尚未开始」与「刚结束」。
  - 安全出口（R11 §S2 要求）：卡片底部固定一行「如果头晕或不舒服，请停下来，正常呼吸。」/「If you feel dizzy or unwell, stop and breathe normally.」（进行中与待开始两种状态都在）。
- 光环动效：继续复用 `prism::breathing_orb_canvas`（不改 `prism.rs`），通过 `breath_orb_elapsed` 把当前阶段的进度映射到该函数固定的 4/7/8 半径曲线上（吸 0–4 s、停 4–11 s、呼 11–19 s），因此光环与文字节拍始终同步；减动模式仍只留文字节拍、不画光环。
- 卡片内的「开始 1 分钟呼吸」「结束呼吸」与「更多 → 呼吸室」入口改用本文件内的 `start_breathing_session` / `end_breathing_session`，提示语随所选节奏生成（如「已开始呼吸：吸气 4 秒 · 呼气 6 秒。只帮你把呼吸放慢。」），不再走 `actions.rs` 里写死 4-7-8 的文案。按钮 id / debug_selector 保持不变（`journal-breathing-card-start`、`journal-breathing-card-end`、`journal-breathing-card-close`，结束按钮 selector 仍为「结束呼吸」），既有 UI 测试不受影响。

### 2. 表达性写作提示（手账空白态）

- 写作区顶部一行改为机制参数说明：「只保存在本机，不上传、不上交。研究里的做法是：一次写满 15 分钟，至少写三次。」/「Saved on this device only — never uploaded or handed in. In the research, sessions ran 15 minutes or more, at least three times.」（对应 Frattaroli 2006 的「不上交作品 / 单次 ≥15 分钟 / ≥3 次」）。
- 空白态（草稿为空）额外显示**一条**「具体问题或例子」式轻提示，一次只显示一条（按已有手账条数轮换，不新增状态字段），并可关闭（「不再提示」→ `__journal_writer_prompt_hidden`）：
  - 今天哪一句话让你停了一下？它在哪一页？
  - 今天有哪一刻你想慢一点？当时你正在做什么？
  - 今天读到的一个具体例子，和你的哪件事有点像？
  - 均为中英成对；不引导创伤/童年/久远回忆，不预写鸡汤，不对情绪标签打分（沿用既有「心境（可选）」原则，未改情绪标签逻辑）。

### 3. 单测（写在 `mood_journal.rs` 内的 `#[cfg(test)] mod mood_journal_breathing_and_prompt_tests`，10 条）

节奏切换（flag 解析与回退默认）、阶段推进（6 次/分无屏息且每 10 秒回绕、4-7-8 保留屏息）、倒计时归零（阶段倒计时永不为 0、会话倒计时在 60 s 归零）、光环映射不越界、文案中英文完整性与负面词表（治疗/降压/血压/焦虑/抑郁/压力/改善/缓解/睡眠…，英文 treat/heal/blood pressure/anxiety/stress/therapy/sleep…）、写作提示的具体性（必须是问句）与不引导创伤、机制参数三要素（不上交 / 15 分钟 / 三次）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p glow-reading --features ui-test --locked` | **130 passed / 0 failed**（基线 120 条 + 本 lane 新增 10 条；改动前基线同样全绿） |
| `cargo fmt --all -- --check` | 干净（0 diff） |
| `cargo clippy -p glow-reading --all-targets --locked` | `mood_journal.rs` **0 条**告警；全仓仍有 4 条**既有**告警（见下） |
| `cargo clippy ... -- -D warnings` | 无法整体通过：告警来自**本 lane 未修改**的 `crates/core`（`length comparison to zero`、`let_and_return`）与 `crates/desktop/src/app/shelf.rs`（2× `too_many_arguments`），按约束未顺手改他人文件 |

未跑 Playwright（本 lane 不涉及 web/e2e，且未指定 `GLOW_E2E_PORT`）。

## 与 DESIGN.md 的关系

- 低密度：呼吸室仍是手账页的二级抽屉，默认不出现；只新增「节奏二选一」一行与一行安全提示，未新增页面、弹窗、Toast。
- 动效：仍只在呼吸进行中取帧，减动模式只留文字节拍，结束/收起即停帧（未改 `schedule_motion_frame` 与完成期限逻辑）。
- 单一强调色、无打卡/排行/编号：未引入任何计数、连续天数或评分。
- **与现有规格的偏差（需裁决）**：`DESIGN.md` §8 第 23 项与 `docs/UI_TRIAGE_CONTRACT.md` 第 23 行仍写着「4-7-8 呼吸室：吸 4 停 7 呼 8」。本 lane 按 R11 证据把默认改为 6 次/分后，这两处规格文本已与实现不一致，需要主会话决定是否同步修订。

## 风险与未完成项

1. **本 lane 之外仍残留 4-7-8 文案**（未改，按约束只动 `mood_journal.rs`）：
   - `crates/desktop/src/app/actions.rs`：`ToggleBreathing` 的开始提示（「已开启 4-7-8 呼吸光环…」）与 60 秒完成提示（「已完成 1 分钟 4-7-8 呼吸放松…」）。**通过命令面板 / `Ctrl+K` 启动的会话仍会显示这两条与默认节奏不符的提示**，且完成时不会显示 R11 的结束提示（结束提示目前只在卡片内呈现）。
   - `crates/desktop/src/app/modals.rs`：命令面板条目仍写「仪式 · 启动 4-7-8 呼吸放松（1 分钟）」等。
   - `crates/desktop/src/app/radio_view.rs`：电台「4-7-8 助眠呼吸」灯模式仍用 `prism::breathing_phase_for`（4-7-8 固定曲线），且含「助眠」字样（属 R11 §S1 负面清单）。
2. 节奏选择存在 `spoilers` 标记里，退出阅读器时的 `spoilers.retain` 清理规则未覆盖它（不会被误删），但也意味着它不会随书切换重置——符合「偏好设置」语义，若主会话希望持久化到 `store.state` 需要另开 lane。
3. 写作提示按「已有手账条数」轮换，保存一篇后会换一条；这是无状态实现，若需要固定或可手动切换需另开 lane。
4. 光环复用 `prism::breathing_orb_canvas` 的 4/7/8 半径曲线做映射：6 次/分下光环每 10 秒完成一次吸—呼，视觉与文字同步，但光环内部色彩相位仍沿用 4-7-8 的 `color_t` 取值。
5. 未做真机/截图验收（本 lane 无 UI 自动化要求）。

## 需要主会话裁决的事项

1. 是否批准**跨文件**修订：把 `actions.rs` 的开始/完成提示、`modals.rs` 的命令面板条目改为随所选节奏生成（或统一为「呼吸室」中性文案），并把 R11 的结束提示接入 60 秒完成分支——这是消除「默认 6 次/分 vs 提示仍写 4-7-8」矛盾的唯一彻底办法。
2. 是否同步修订 `DESIGN.md` §8 第 23 项与 `docs/UI_TRIAGE_CONTRACT.md` 第 23 行（4-7-8 → 默认 6 次/分 + 4-7-8 可选项 + 证据较弱标注 + 头晕出口）。
3. 电台 `radio_view.rs` 的「4-7-8 助眠呼吸」是否纳入后续 lane（R11 §S1 禁止「助眠」类表述）。
4. 是否需要把 R11 §S6 的「需要帮助 / 不是心理治疗」入口与 12356 资源做进呼吸室结束页（本 lane 未做，因超出任务范围）。
