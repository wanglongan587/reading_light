# 第六轮 lane 提示词（未完成项并行收口）

> 本目录是**第六轮**的 lane 任务书与启动脚本，用于把第五轮登记为「未落地 / 待裁决」的项并行做完。
> 任何新对话都可以：① 读本 README；② 直接运行 `docs/lanes/round6/lanes-round6.js`（`subagent_workflow({ file: "./docs/lanes/round6/lanes-round6.js" })`）；③ 全部 lane 合并后按文末「合并后的收尾提示词」跑门禁与截图复核。
>
> 依据：`docs/lanes/GATES.md` §5（已知差距）、`docs/research/round4/`（研究）、`DESIGN.md`（首行 v2.4 + v2.5 / v2.6 就地修订）、`AGENTS.md`、`docs/UI_TRIAGE_CONTRACT.md`。

## 0　纪律（每条 lane 都必须遵守）

1. **只改自己「拥有的文件」**；需要别人文件时写进报告的「需要别人配合」，不要动手。
2. **不要改 `DESIGN.md` / `AGENTS.md` 契约条文**（收尾 lane 统一做），但必须在报告里写清「需要修订哪一节、建议条文」。
3. **不要 `git push`**；在自己的 worktree 里 `git add` + `git commit`，**每完成一项就提交一次**（第五轮有 lane 因攒到最后被超时杀死、crates 侧改动全丢）。
4. **报告在完成第一项时就创建，之后每完成一项就更新**（`docs/lanes/<lane>.md`），保证任何时刻被杀都有可读交付。
5. **不要提交 `web/dist/**`**（集成阶段统一重建）；**不要 `npm install` / `npm ci`**；**不要跑 `task test:visual`**、不要改 `web/tests/visual.spec.ts` 与 `web/tests/__screenshots__/`。
6. worktree 里建联接：`cmd //c mklink /J web\node_modules E:\reading_light\web\node_modules` 与 `cmd //c mklink /J target E:\reading_light\target`（共享 target，cargo 会排队等文件锁，属预期；**不要删除 target 下的任何东西**）。
7. Rust 命令带 `RUST_MIN_STACK=8388608` 与 `--locked`；改 Rust 后 `cargo fmt --all`。
8. **不得**放宽断言、删断言、`test.skip`、把等待缩短到「能过」来变绿；**不得**用 `transition: all`、逐帧改宽高边距、引入动画库。
9. 硬约束：原生面禁止 HTML/CSS/Shader/WebGL；静止态 0 FPS；动效只动 `transform`/`opacity`/`clip-path`（进入 140ms、退出 100ms，三条曲线）；每套空间一个强调色；圆角 6–8px；禁止宠物/徽章/胶囊/统计条/排名/完读编号/打卡/庆祝动效/成功 Toast/emoji 标题；首屏预算 书房≤6 / 书页≤4（听书 5）/ 专注≤2 / 手账≤5 / 锁态≤3，不新增常驻控件；`crates/core/src/bridge.rs` 冻结 v1（只允许**可选**变体/可选字段 + §7.1 三条件）。
10. 文案：只显示当前语言；动词开头；删掉「你可以…」「请…」「…即可」；**不承诺疗效**（禁「护眼 / 助眠 / 减压 / 恢复注意力 / 放松大脑 / 正念疗效 / 研究表明 / 疗愈 / 脑波 / 432 Hz」）。
11. 结论必须来自真实命令输出或真实渲染；类型检查通过不算证据。
12. **时间预算**：目标 45 分钟内收口；做不完的写进「未完成与风险」并给裁决建议，不要无限延长。

## 1　lane 清单与文件所有权（互不重叠）

| lane | 主题 | 拥有的文件 | 报告 |
|---|---|---|---|
| `quotecard-ui` | 书摘卡 UI 接线 + 命令面板键帽/导航 | `crates/desktop/src/quotecard.rs`、`crates/desktop/src/app/{modals,reader,actions,mod,tests}.rs` | `docs/lanes/quotecard-ui.md` |
| `bridge-radio` | 可选桥接变体 `set_muted` + 电台静音 + 顶栏胶囊可读性 | `crates/core/src/bridge.rs`、`crates/desktop/src/app/radio_view.rs`、`web/src/radio/**`、`web/src/bridge.generated.ts`（生成物，勿手改） | `docs/lanes/bridge-radio.md` |
| `reader-finish` | 纸纹层接线 + 墨条在原生操作时收条 + 跨章标签本地显示 | `web/src/reader.ts`、`web/src/reader.css`、`web/src/index.html`、`web/tests/reader-*.lane.spec.ts` | `docs/lanes/reader-finish.md` |
| `tts-finish` | 听书：首尾静音裁剪、停顿三档、OpenAI 退役、读到本章末 | `crates/desktop/src/tts.rs`、`crates/core/src/tts.rs`、`crates/core/src/segment.rs` | `docs/lanes/tts-finish.md` |
| `soundscape-rain` | 细雨事件率 Λ 400–1000/s + CPU 实测 | `crates/desktop/src/soundscape.rs` | `docs/lanes/soundscape-rain.md` |
| `native-finish` | 占位符 `aria-hidden`、月度日历过滤示范书、首启 7 vs 6、书房窗景强度 | `crates/desktop/src/app/{mood_journal,shelf,sidebar,theme_meta,themes_view}.rs`、`crates/core/src/db.rs`、`crates/core/src/journey.rs` | `docs/lanes/native-finish.md` |
| `copy-gate` | 「护眼」等禁用词清理 + `scripts/check-copy.mjs` 文案门禁 | `crates/core/src/{formats,i18n}.rs`、`crates/desktop/src/app/features.rs`、`web/src/shared/i18n.ts`、`scripts/check-copy.mjs`（新建）、`design/copy-exemptions.json`（新建）、`AGENTS.md`（**仅** §6 门禁表新增一行） | `docs/lanes/copy-gate.md` |

> **跨 lane 协调**：禁用词（「护眼」等）在别的 lane 拥有的文件里也有。`copy-gate` 只改自己拥有的文件，其余由各 lane **在自己的任务里顺手清理**（每条 lane 任务书第 0 条已写明）。

## 2　每条 lane 的提示词

见 `lanes-round6.js`（`PRE` + 各 lane 的 `tasks`）。新对话若要手工启动某一条，可直接把该 lane 的 `task` 字符串作为 `subagent({ agent: "worker", worktree: true, task })` 的任务。

## 3　合并后的收尾提示词（复制给新对话）

```
第五轮 7 条 lane + 修复 lane 已合并（见 docs/lanes/GATES.md）。第六轮 7 条 lane 的分支是
pi-subagents/<lane>-*（quotecard-ui / bridge-radio / reader-finish / tts-finish / soundscape-rain /
native-finish / copy-gate），报告在 docs/lanes/<lane>.md。

请按顺序做：
1. 逐条读 7 份 lane 报告，确认每条的「未完成与风险」与「需要别人配合」。
2. `git merge --no-ff` 逐条合并；冲突只可能出现在 mod.rs / actions.rs / tests.rs / bridge.rs，
   按「两侧意图同时在位」解决，不要丢掉任何一侧的改动。
3. `cd web && npx tsc --noEmit && npm run build`（重建 dist 并提交）。
4. `cargo fmt --all`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；
   `cargo test -p glow-core --all-features --locked`；`cargo test -p glow-mobile-ffi --locked`；
   `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked`；
   契约：`cargo run -q -p glow-core --example export_bridge -- web/src/bridge.generated.ts` +
   `node scripts/check-generated-sync.mjs -- web/src/bridge.generated.ts`。
5. 设计门禁：`node scripts/tokens-build.mjs --check`、`node scripts/check-contrast.mjs`、
   `node scripts/check-token-drift.mjs`、`node scripts/check-shader-origin.mjs`、
   `node scripts/verify-skills.mjs`、`node scripts/scan-skill-ioc.mjs`、
   `node scripts/check-css-audit.mjs`（合并后计数会漂移，按真实计数更新 design/slop-exemptions.json）。
6. `cd web && npx playwright test --project=reader --project=radio-webgl --project=radio-fallback
   --project=a11y --project=lane`（**空闲机器**跑；负载下的红要单独复跑两次再判）。
7. 规格传播（AGENTS §0.6）：按 lane 报告把实现状态写进 DESIGN.md（首行必须仍是 v2.4）、
   AGENTS.md、docs/UI_TRIAGE_CONTRACT.md、docs/DESIGN_REVIEW.md、CHANGELOG.md。
8. 真实窗口截图复核（scripts/dev/capture-window.ps1 + read 工具真的看图）：书房首启、书页、
   选区墨条、命令面板、侧栏、手账、电台、偏好设置、书摘卡模态；1024×720 与英文 locale 各一张。
9. 写 docs/lanes/GATES.md（第六轮），如实登记已知差距与流程偏差。
10. 不要 git push（除非用户明确要求）。
```

## 4　本轮明确不做（避免范围爆炸）

- 不换阅读器引擎（epub.js → foliate/Readium）、不升级 gpui-kit（0.9.0 → 1.x）、不引入新依赖（pinyin / webview2-com / 通知 API 等需单独立项）。
- 不做「墨色浓度三档」「字距滑块」（需要修订 §2.1/§2.3/§2.4 与桥接可选字段，另立项）。
- 不做提醒模块、跨设备同步冲突 UI、可回导 JSON/CSV（研究已给方案，另立项）。
- 不改品牌识别（纸/墨/强调色体系、九套空间数值）。
