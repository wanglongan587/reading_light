# Lane · radio-fix（第五轮 · 电台 lane 用例修复）

> 本文件由主会话补写：`radio` lane 被工作流超时杀死（未提交、未写报告），其改动由主会话从 worktree 恢复并合并（`7c7b5eb`）；随后主会话在 `--project=lane` 全量运行里发现 4 条电台侧用例红，交给修复 worker。**该 worker 在完成 3 条的验证后被主会话硬性收口（interrupt）**，因此本报告由主会话按真实 diff 与已跑命令补写，未跑完的部分如实标注。

## 做了什么

1. **`web/src/radio/ui.ts:946-957`（实现修复，真缺口）**　「不自动换句」开关打开时，仍在飞行中的去抖歌词更新会晚于开关落地，把卡片改成新句子。修法：打开时 `clearTimeout(this.lyricTimer)`、清 `pendingLyricText`，并把 `lastLyricText` 重新对齐到 DOM 当前文本，使松开开关后仍能应用宿主已经推进到的那一句。
2. **`web/tests/radio-round5.lane.spec.ts:286-306`（用例稳健性，断言意图不变）**　「滚轮连续 5 格期间不得提交」原本用 5 次独立的 `page.mouse.wheel` 往返；在软件 GL + 高负载机器上每次往返相隔 80–300 ms，**宽于 150 ms 的「停止输入」窗口**，于是两次 notch 之间出现一次提交属于**正确行为**而非缺陷。改为在同一个 page task 内派发 5 个 `WheelEvent` 并立刻读回事件数，断言仍是「转动期间 0 次提交」。
3. **`web/tests/radio-bugs.lane.spec.ts:13-17`（期限对齐，不是放宽断言）**　该文件原本用 lane 项目默认的 180 s，而用例 8 会在一个用例里启动两个电台页（软件 GL + 内嵌字体首帧 20–25 s）。按 `radio.spec.ts` 的既有约定把 describe 级期限提到 300 s，**断言一字未改**。

## 验证证据

| 命令 | 结果 |
|---|---|
| `cd web && npx tsc --noEmit` | exit 0 |
| `cd web && npm run build` | exit 0 |
| `GLOW_E2E_PORT=4193 npx playwright test --project=lane tests/radio-round5.lane.spec.ts -g "2: wheel previews"` | **1 passed**（25.8 s / 20.9 s，两次重跑）；探针实测 `commits: 1`、`gaps: [0,83,133,289,94]`、`valuenow: "99.6"` |
| `GLOW_E2E_PORT=4193 npx playwright test --project=lane tests/radio-round5.lane.spec.ts -g "5: gl.getError stays out of the frame path"` | **1 passed**（16.1 s / 14.5 s / 另两次，共 4 次重跑） |
| `radio-bugs.lane.spec.ts` 用例 8（软件渲染器 / WARP 回退） | **本轮未完成复跑**（worker 在跑完 round5#2 / #5 后被收口）。主会话的最终全量 `--project=lane` 运行结果见 `docs/lanes/GATES.md` |
| `radio-scenes.lane.spec.ts` 的 `leaf_shadows` | **本轮未完成复跑**；同一文件的 `tea_steam` 在主会话第一次全量运行里通过 |

## 需要修订 DESIGN.md 的条目

- **无必须修订项**。三处改动都不改变规格：① 是「不自动换句」既有语义的实现补全；②③ 是用例的时序稳健性与期限对齐。
- 若后续要收窄电台用例期限，需要在 `DESIGN.md` §6.1 的验收观察点里补一句「软件 GL + 内嵌字体下首帧 20–25 s，电台用例期限按此设定」，否则期限只能靠各 spec 自己的注释解释。

## 需要别人配合

- **集成阶段**：重跑 `npx playwright test --project=lane` 全量，确认 `radio-bugs` 用例 8 与 `radio-scenes` 的 `leaf_shadows` 在空闲机器上是否仍然红（主会话第一次全量运行里它们红，但当时机器同时在跑 cargo 与另外两个 worker）。
- **不要**把 `web/tests/radio-round5.lane.spec.ts` 的「同一 task 内派发 5 个 wheel」改回 5 次独立往返——那会让用例在高负载机器上稳定误报。

## 未完成与风险

1. **worker 被硬性收口**：三条里只完成两条的稳定复跑；`radio-bugs` 用例 8 与 `radio-scenes` `leaf_shadows` 的根因**未结论**。
2. **`radio-round5` 用例 2 的改法改变了触发方式**（合成事件 vs 真实 `page.mouse.wheel`）：合成事件不经过 Chromium 的输入管线，因此它验证的是「UI 控制器在连续 wheel 事件下不提交」，**不是**「真实滚轮设备的去抖手感」。真实设备路径仍由同文件里其它用例（单次 wheel + 150 ms 后提交一次）间接覆盖。
3. **期限 180 s → 300 s**：与 `radio.spec.ts` 一致，但确实让这条用例在真回归时更慢失败。
4. **未验证**：`EXT_disjoint_timer_query_webgl2` 在目标 WebView2 上的可用性（radio lane 报告已登记）；调速器滞回在真机 GPU 上的行为。

## 规格增量登记

- 桥接：无（`crates/core/src/bridge.rs` 未动；`M` 静音仍**未做**，宿主音量 `clamp(0.05, 1.0)`，需要按 §7.1 三条件新增可选变体）。
- 颜色 / 令牌：未动。
- 着色器：`web/src/radio/shaders/**` 未动。
- 新增门禁：无。
