# docs-spec lane 报告（第三轮 · 规格与实现对齐）

- worktree：`E:/wt/docs`　分支：`lane/docs`（基线 `2c1a61c`）
- 允许修改的文件：`DESIGN.md`、`docs/UI_TRIAGE_CONTRACT.md`、`docs/ROADMAP.md`、`docs/DESIGN_REVIEW.md`（新建）、`docs/research/round2/README.md`；本报告写在 `docs/lanes/docs-spec.md`。

## 做了什么

1. **DESIGN.md（首行版本号保持 `v2.4` 不动）**
   - 顶部新增「2026-12-19　v2.4 就地修订（来源：第三轮规格对齐）」说明，列出本次只做的四件事。
   - §6.1 表「电台前台播放且可见」一行按实现改写：暂停时舞台不冻结（时间流速 ×0.45、帧间隔 ≥ 50ms、约 20 fps 上限、音频驱动与视频背景关闭）；显式静帧与减动取一帧并停止，页面隐藏与停放注销 RAF。
   - §6.3 新增「电台暂停呼吸（以实现为准）」与「实现落差（如实记录）」两段，并把验收句改为「电台前台暂停不计入 0 FPS 断言，改按帧间隔 ≥ 50ms / 无音频驱动 / 无视频帧 / 无遥测重绘验收」。
   - 新增 §2.4「正文排版体例与版心纪律」：`min(var(--glow-width), 44em)`、`text-wrap: pretty`、`overflow-wrap: break-word`（禁 `anywhere` / `break-all`）、`BridgeTheme.book_style` 体例（2em 缩进 / 两端对齐 / 段距归零）与 `configure` 零闪白切换。
   - 新增 §3.5「跳转回退条」：何时出现（仅 `locate` 且前后 CFI 不同）、如何消失（回到原处 / 关闭钮 / `Esc` / 翻页 / `open` / 15 秒）、为何不常驻（书页 4 项、专注 2 项预算）、可达与读屏、动效与强制颜色、边界。
   - 新增 §6.4「调频盘可访问性契约」：`role="slider"` 取值、±0.1 步进、`PageUp` / `PageDown` 跳台、`keydown` 预览 `keyup` 提交、`aria-valuetext` 带台名（0.6 MHz 吸附半径）、`#sr-live` 换台播报、首次聚焦提示不得常驻。
   - §7.1 附「两个可选附加字段（如实记录）」：`BridgeTheme.book_style?` 与 `BridgeCommand::Locate.pulse?`，并写明与本节「不扩展字段或变体」字面表述的冲突待裁决。
2. **docs/UI_TRIAGE_CONTRACT.md**
   - §1 表后补一句「新增临时条不占预算」（回退条不计入常驻预算；「本章约 N 分钟」必须并入既有那一处进度）。
   - 新增 §6「第三轮新增能力的可达路径（非回归）」：N-01 跳转回退条、N-02 书籍体例、N-03 搜索命中脉冲、N-04 选区「摘录」格式化复制、N-05 专注「本章约 N 分钟」、N-06 调频盘键盘与播报，各带目标入口路径、通过条件、现状与证据位置占位；§4 的 34 项与 §5 的 S 系列一字未改。
3. **docs/DESIGN_REVIEW.md（新建）**　给 AI agent 的设计评审 rubric：R-01 密度与首屏预算、R-02 静止可见项、R-03 单一强调色与语义色、R-04 对比度（含计算口径）、R-05 动效预算、R-06 0 FPS 与按需取帧、R-07 键盘与读屏路径、R-08 反 AI-slop；每项含判定标准 / 取证方式 / 反例 / 常见误判；另含 14 行反 AI-slop 清单、评审输出模板、证据边界与真实取证命令。
4. **docs/research/round2/README.md**　新增 §6「第三轮落地（10 个并行 lane）」表（lane id / worktree / 分支 / 目标 / 不做边界 / 状态，状态一律「进行中」）与 §6.1「本轮已定的规格动作」（§4 待裁决 1 结清、基线契约扩展、新增面不提高既有预算）。
5. **docs/ROADMAP.md**　未改动（任务未要求，避免扩大范围）。

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | clean（本 lane 无 Rust 改动，仍全量跑过） |
| `cargo test -p glow-core --locked design_ssot_version_matches_design_md_first_line` | 1 passed（DESIGN.md 首行仍以 `v2.4` 结尾，`online.rs` 门禁未受影响） |
| `git diff --stat` | 仅 `DESIGN.md`、`docs/UI_TRIAGE_CONTRACT.md`、`docs/research/round2/README.md` 三个文件改动 + 新建 `docs/DESIGN_REVIEW.md`、`docs/lanes/docs-spec.md` |
| 引用路径核对（`ls` / `test -e`） | 文档中引用的 `web/src/{index.html,reader.ts,reader.css}`、`web/src/radio/{engine.ts,fallback2d.ts,ui.ts,index.html}`、`web/src/shared/i18n.ts`、`web/tests/reader.spec.ts`、`web/playwright.config.ts`、`Taskfile.yml`、`crates/core/src/{bridge.rs,theme.rs,online.rs}`、`crates/desktop/src/app/*`、`docs/revamp/RADIO_HEALING_REVAMP.md` 全部存在 |
| 事实核对（读源码） | `AMBIENT_IDLE_TIME_SCALE = 0.45`、`AMBIENT_IDLE_MIN_INTERVAL_MS = 50`、`isAmbientIdle()` / `getTimeScale()` / `syncLoopState()`、`fallback2d.ts::isPausedIdle()`、`JUMP_BACK_MS = 15000`、`#jump-back` 系列、`fmDial` 键盘与 `aria-valuetext`、`bridge.rs` 的 `book_style` / `Locate.pulse`、桌面 `book_style: None` / `pulse: None` 均逐一核对 |

未运行 clippy 与 Playwright：本 lane 没有代码改动，跑了也只是复验别人的模块；未运行 `npm install` / `npm ci`（共享 `web/node_modules`）。

## 与 DESIGN.md 的关系

- 只补不改：除任务明确授权的 (a)「以实现为准改写 §6.1 / §6.3 暂停条目」外，没有改动任何既有结论、编号或预算数字；版本号保持 `v2.4`，避免触碰 §3.4.10 的在线门禁（该门禁由 `crates/core/src/online.rs` 按首行版本判定，已有单测覆盖并已复跑通过）。
- 新增章节均按「规格 + 实现状态（如实记录）」两段写：规格给未来实现用，实现状态写清基线里已落地 / 未落地的部分，避免文档超前于代码。
- 新增面一律服从既有约束：回退条不占常驻预算、书籍体例不新增首屏项、章节剩余时间并入既有那一处进度、摘录不得扩出 §4.1 第一阶第四组、调频盘提示不得常驻。

## 风险与未完成项

1. **Canvas2D 回退与 WebGL2 暂停行为不一致**：`web/src/radio/fallback2d.ts` 的 `isPausedIdle()` 仍是暂停即静止（`getTimeScale()` 返回 0 且不再调度 RAF）。本 lane 只记录落差，未改实现。
2. **回退条两处既有缺口**（基线实现问题，未改）：容器 `aria-label`（「跳转回退」）与关闭钮 `aria-label` / `title` 为固定中文，违反 §8 第 29 项双语要求；关闭钮桌面命中区 28×28px，低于 §2.3 的 32×32px 下限（`pointer: coarse` 下已是 44×44px）。
3. **N-02 / N-03 / N-04 / N-05 尚未落地**：契约字段（`book_style`、`locate.pulse`）与 `BridgeEvent::Copy` 已在基线，但桌面固定发 `None`、正文未消费；契约条目按「待接线 / 待落地」记录，未声称已实现。
4. **摘录入口与 §4.1 的潜在冲突**：若「摘录」需要第一阶新按钮，会违反「第一阶仅三组」；已在 N-04 标注待裁决。
5. 文档中所有「已落地」均指基线代码可核实的实现，**未做真机或 Playwright 复验**；N 系列的「证据位置」列留空待填。

## 需要主会话裁决的事项

1. **Canvas2D 回退是否统一为暂停呼吸**（改 `fallback2d.ts`），还是保持「回退即静止」并在规格里长期保留这条例外。
2. **§7.1 措辞**：基线已加入两个可选字段（`BridgeTheme.book_style`、`BridgeCommand::Locate.pulse`），与「`BridgeCommand` 不扩展字段或变体」的字面表述冲突——改写 §7.1 措辞、还是按 §7.3 走升版流程？在此之前文档已写明「不得再增加第三个字段」。
3. **摘录（N-04）入口**：是否允许在第一阶新增按钮（需给 §4.1 例外），还是必须落在系统复制路径 / 既有三组内。
4. **回退条两处缺口（i18n、32px 命中区）** 交给哪个 lane 修（建议 reader-web），本 lane 只记录。
5. **docs/ROADMAP.md** 是否需要同步第三轮落地（本 lane 未改，避免与 M2 门禁段落交叉）。
