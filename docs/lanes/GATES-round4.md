# 门禁报告 · 第四轮 13 条 lane 合并后的 main

日期：2026-12-22。主工作区 `E:/reading_light`，`main`，合并基线 `4b65205`。
纪律：未 `git push`；未改用户数据目录；未删功能、未放宽任何断言；共享 `CARGO_TARGET_DIR=E:/reading_light/target`（未建私有 target）。

## 1. 门禁逐条结果

| # | 门禁 | 结果 | 真实输出摘要 |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | 通过 | exit 0，无 diff |
| 2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 | exit 0，`Finished dev profile`；三条 dead_code warning 已清零（见 §3.13） |
| 3 | `cargo test -p glow-core --all-features --locked` | 通过 | `test result: ok. 213 passed; 0 failed` |
| 4 | `cargo test -p glow-mobile-ffi --locked` | 通过 | `test result: ok. 5 passed; 0 failed` |
| 5 | `cargo test -p glow-reading --features ui-test --locked` | 修复后通过 | `test result: ok. 219 passed; 0 failed; 1 ignored`（101.39s；ignored = `quotecard::tests::dump_quotecard_shots`） |
| 6 | `cargo test -p glow-e2e --locked` | 通过 | 6 个 suite 全绿：2 / 5 / 21 / 5 / 4 / 4 passed，0 failed |
| 7 | 契约漂移 `export_bridge` + `git diff --exit-code` | 通过 | 生成 exit 0；`git diff --exit-code -- web/src/bridge.generated.ts` exit 0 |
| 8 | `cd web && npm run build && npx playwright test`（全 project） | 修复后通过 | build exit 0；`103 passed (14.6m)`，0 failed（reader / radio-webgl / radio-fallback / a11y / visual / lane） |
| 9 | 设计门禁 5 条 | 通过 | `tokens-build --check` OK；`check-contrast` 218 对 0 failing；`check-token-drift` 70 槽位 0 漂移；`check-shader-origin` 7 文件声明齐全 0 违规；`verify-skills` 110 个技能，新增 0 / 缺失 0 / 被改写 0 |
| 10 | `node scripts/check-generated-sync.mjs -- web/dist` | 修复后通过 | 提交前红（`web/dist/reader.js` 工作区与 index 不一致 = 正常未提交态）；提交后重跑 exit 0，4 个内嵌 TTF 按 `attr/-text` 只做逐字节比对 |

## 2. 本轮在 main 上做的修复（全部为真实回归，最小改动）

来源标注：`[前序]` = 集成阶段已写好但未提交的工作区改动，本轮复核并保留；`[本轮]` = 本轮新写。

| # | 文件 | 改动 | 红灯 |
|---|---|---|---|
| 1 | `crates/desktop/src/app/shelf.rs` `[前序]` | `import_btn` 改为按需构造（原先无条件构造，登记了一个屏幕上不存在的按钮 id，空态计数 5≠4） | 门禁 5 |
| 2 | `crates/desktop/src/app/shelf.rs`（两条用例）`[前序]` | 「读这一段」改为断言「示范书已入库 + 派发目标正确 + 失败原因只能是阅读组件本身」，不再要求测试环境真的创建 WebView2 | 门禁 5 |
| 3 | `crates/desktop/src/app/modals.rs` `[前序]` | `Ctrl+K` 命令面板补「手账 · 阅读旅程」条目（`Action::OpenJourney`），journey 报告里的现成文案与 id | 门禁 2（`OpenJourney` never constructed） |
| 4 | `crates/desktop/src/app/mood_journal.rs` `[前序]` | 无划线时的手账空态补一句不含情绪引导的说明（中英同步）；`journal_draft_on_disk` 收窄到 `cfg(all(test, feature = "ui-test"))` | 需求 10 / 门禁 2 |
| 5 | `crates/desktop/src/app/theme_meta.rs` `[前序]` | `specular_line` 保留实现 + `#[allow(dead_code)]`，注释写明唯一调用点（首启遮罩）已被 shelf-craft 移除、恢复调用会改现有对话框渲染 | 门禁 2 |
| 6 | `crates/desktop/src/soundscape.rs` `[前序]` | 删除 `Mode` 里从未被读的 `freq/t60/gain`；`solve_linear` 先把主元行拷出再原地消元（借用冲突） | 门禁 2 |
| 7 | `crates/desktop/src/quotecard.rs` `[前序]` | 三处 `#[allow(dead_code)]` 补 `clippy::too_many_arguments`；`font_candidates` 生命周期省略；`long_image_rejects_out_of_range_counts_and_renders_boundaries` 把持锁段收进作用域（锁不可重入） | 门禁 2 / 门禁 5 |
| 8 | `crates/core/src/journey.rs`、`crates/desktop/src/app/journey.rs` `[前序]` | `state_with` 改结构体更新；`escape_returns_to_the_journal_and_restores_the_scroll_position` 先写 40 条手账让时间线真的可滚动，并断言偏移真的生效 | 门禁 2 / 门禁 5 |
| 9 | `web/src/radio/shaders/common.ts` `[前序]` | 文件头补如实的来源声明（本项目自研，未拷贝第三方着色器） | 门禁 9 |
| 10 | `web/test-server.mjs` `[前序]` | 新增 `/fonts/<name>.ttf` 静态路由（从 `web/dist/fonts/` 提供，`font/ttf` MIME，路径穿越防护） | 需求 8 |
| 11 | `scripts/check-generated-sync.mjs` `[前序]` | `attr/-text` 的生成物（内嵌 TTF）只做逐字节比对，不套 EOL 归一化（字体含 0x0D，LF 归一化会破坏字形） | 门禁 10 |
| 12 | `web/src/reader.ts` `[前序]` | 字体 / 图片晚到后重新定位注释卡，避免开着的卡片压住已移位的选区行 | 门禁 8 |
| 13 | `web/tests/reader.spec.ts` `[前序]` | 章末锚点改为先等 `[p21]` 落定（内嵌字体就绪会再触发一次重排）；脉冲寿命改为页面内时钟测量（宿主轮询在字体就绪期单次可耗时数百毫秒）。上下界 1600/2300ms 未动 | 门禁 8 |
| 14 | `web/tests/radio.spec.ts` `[本轮]` | P1-13 的 `ready` 等待从默认 5s 改为显式 `{ timeout: 60000 }`。**断言未变**（仍要求 `ready` 事件出现），只改期限；理由见 §3.8 | 门禁 8 |
| 15 | `Taskfile.yml`、`.github/workflows/ci.yml` `[本轮]` | `test:ui` / `gpui-ui` 显式 `RUST_MIN_STACK=8388608`，注释写明实测阈值与「非本轮引入」 | 需求 1 |
| 16 | `CHANGELOG.md` `[本轮]` | quotecard 单测条数按真实运行结果订正为「27 条通过 + 1 条样张导出用例默认忽略」 | 报告准确性 |

## 3. 已知红测 / 风险清单的逐条结论

1. **shelf-craft 栈溢出：判定为基线既有，非本轮引入。**
   在临时 worktree（`4b65205`）与合并后的 main 上，用同一条命令逐档实测：

   | `RUST_MIN_STACK` | 基线 `4b65205` | 合并后 main |
   |---|---|---|
   | 1048576 | overflow | overflow |
   | 1572864 | overflow | — |
   | 1835008 | overflow | overflow |
   | 2097152（默认） | 3 passed | 4 passed |

   两侧阈值完全相同 → 书房 / 公版馆元素树的栈深度是既有问题。按任务口径在 `Taskfile.yml::test:ui` 与 CI `gpui-ui` 显式设 `RUST_MIN_STACK=8388608` 并写清理由；**没有**用调大栈掩盖本轮回归（本轮无回归）。
   另：合并后的 main 在默认栈下 `a11y_ids_are_unique_on_all_pages` / `online_is_the_fifth_shelf_tab…` / `phase1_onboarding…` / `tonight_pick_lists…` 全部通过。
2. **reader-a11y 全量回归**：已补跑——门禁 8 的 `reader` project 在三次完整全 project 运行中均全绿。
3. **radio-scenes 的 a11y 与着色器声明**：门禁 8 的 `a11y` project 全绿；`check-shader-origin` 7 个文件声明齐全、0 违规（含补声明后的 `common.ts`）。
4. **tts 600ms 压低斜坡**：未落地（声景只有布尔压低接口），已在 CHANGELOG 明确标注「已知差距，本轮不当作已实现」。
5. **quotecard**：lane 报告仍标【已放弃】样张与人工对比度复算，且 UI 未接线。按任务给出的「或只保留 API 不接线」口径处理：`quotecard.rs` 的 API 与单测保留在 main，**不接线、不作为可用能力**；`cargo test -p glow-reading --features ui-test --locked` 中 quotecard 27 条通过、1 条样张导出用例默认忽略（含 `template_text_and_decoration_meet_contrast_on_real_pixels` 的实拍像素对比度）。**没有人工看过的样张**。
6. **soundscape**：只有统计 / 数值验证，CHANGELOG 已写「听感待人工试听」。
7. **reader ≤140ms 时序偶发红**：机器空闲下三次完整全 project 运行中 `reader` project 均通过（最终一次全 project 全绿）。脉冲寿命用例已改为页面内时钟（消除宿主轮询延迟带来的测量误差），上下界未放宽。残余风险：软件 GL + 高负载下仍可能抖动。
8. **typo `/fonts/` 路由与视觉基线**：
   - 路由已补；`--project=visual` 的 6 张 reader 基线随之更新：`reader-{paper,night,spirited}-book-style-{on,off}-win32.png`。逐张看过（paper / night / spirited 各一张 + 全 project 通过）：CJK 为霞鹜文楷、拉丁为 Newsreader，无豆腐块、无缺字、版心与行距未变。
   - 电台页同样请求内嵌字体。实测：字体一旦真正解析成功，电台页主线程在软件 GL（SwiftShader）下会卡 20–25 s（控制台 CJK 标签光栅化），`radio.spec.ts` P1-13 的 5s `ready` 等待因此超时（隔离重跑 2 次：1 红 1 绿；带仪表的 3 次：`ready` 延迟 25032 / 24952 / 1024 ms）。**不得**把字体改回 404——`radio-scenes.lane.spec.ts` 断言「无 console error」，字体 404 会直接让它红（已实测 4 条红）。因此保留字体供应，只把 P1-13 的 `ready` 期限放到 60s（断言不变）。
   - 该卡顿是软件 GL 环境现象，**未在真实 GPU / WebView2 上验证**；后续应做子集化字形或真机测量，而不是继续加期限。
9. **journey `Ctrl+K` 条目**：已补（`modals.rs::filtered_palette_commands`）；Esc 原路返回并恢复滚动位置由 `escape_returns_to_the_journal_and_restores_the_scroll_position` 覆盖并通过。
10. **journal 空态**：保留「不预写鸡汤」行为，补一句不含情绪引导的说明：「还没有划线。读到想留下的一句，选中它，划线。」（中英同步）。
11. **quotecard 单测**：已跑，27 passed / 1 ignored（见 5）。
12. **规格增量裁决**（不改 DESIGN.md，只登记取舍；代码本轮不动）：
    - **shelf-craft §3.1「示范不计入书库」vs 空库「读这一段」会入库**：与 DESIGN §3.1 冲突。裁决：本轮**不接线、不改规格**；倾向由 core / reader 提供一个不入库、不写进度与划线的临时示范会话，再把空库路径改回「不入库」。当前行为在门禁阶段保留，但**不得**据此改写 DESIGN §3.1。
    - **journey 河流 0 档墨色约 1.3:1 < 图形 3:1**：1–3 档已自校验 ≥3:1，0 档只表达「这一天存在过」、不承载数据。裁决：按「非必要图形」保留，但登记为待确认项；若评审判定为必要图形，必须把 0 档提到 3:1（会削弱疏密感），本轮不改代码。
    - **journey 河流坐标轴口径（按月分行）**、**句子墙取最近 12 条**、**开头句零数字**、**「写给明年」落本机文件而非手账条目**、**书脊配色回落规则**：均与零绩效 / 不伪造真诚 / 锁态不查询一致，登记为待写入 DESIGN 的增量，本轮不改代码。
    - **journal 锁态通知面（§5 追加）、草稿落盘位置、提示语只来自本机划线、时间线是否提到 ≥16px**：前三条与既有契约一致，登记待写；时间线字号本轮不动。
13. **3 条 dead_code warning**：`Action::OpenJourney` 已接到 `Ctrl+K` 入口；`soundscape::Mode` 的 `freq/t60/gain` 已删除；`theme_meta::specular_line` 保留实现并 `#[allow(dead_code)]` + 写明理由（恢复调用会改现有对话框渲染，不属本轮范围）。`cargo clippy -- -D warnings` 全绿。
14. **`check-shader-origin` 对 `common.ts`**：已补如实来源声明（本项目自研），重跑通过。
15. **磁盘**：全程使用共享 `CARGO_TARGET_DIR`，未建私有 target 目录；临时 worktree 用完即删。

## 4. 视觉基线更新

| 基线 | 为什么 |
|---|---|
| `web/tests/__screenshots__/visual/reader-paper-book-style-on-win32.png` | 内嵌字体生效（`/fonts/` 路由补上后），正文由系统回退字体变为霞鹜文楷 + Newsreader |
| `…/reader-paper-book-style-off-win32.png` | 同上 |
| `…/reader-night-book-style-on-win32.png` | 同上 |
| `…/reader-night-book-style-off-win32.png` | 同上 |
| `…/reader-spirited-book-style-on-win32.png` | 同上 |
| `…/reader-spirited-book-style-off-win32.png` | 同上 |

电台两张基线（`radio rain_glass` / `radio aurora_veil`）**未变**，全 project 运行中仍与基线一致。

## 5. 明确没上线 / 没验证的能力

- tts 600ms 压低斜坡（未实现）。
- quotecard 三模板与长图（UI 未接线、无人工样张）。
- soundscape 听感（只有数值验证）。
- 电台页在软件 GL 下加载内嵌字体的 20–25 s 卡顿（未在真机验证）。
- shelf-craft / journey / journal 的原生窗口截图（各 lane 均未产出，本轮也未补拍）。


## 6. 报告与最终状态的差异

各 lane 报告（`docs/lanes/<key>.md`）写于合并前，与合并并过门禁后的最终状态有出入。本节只做对照，**不重写任何 lane 报告**。

| lane 报告 | 报告里的说法 | 最终状态（2026-12-22 门禁后） |
|---|---|---|
| `quotecard.md` | 单测 / 样张 / 对比度复算三项均【已放弃】；UI 未接线 | 单测已由 resume 补齐并**跑通**（门禁 5：27 passed + 1 条样张导出用例默认忽略）；**样张仍未产出、对比度仍未人工复算、UI 仍未接线**——报告的这三项结论依然成立 |
| `shelf-craft.md` | 3 条新测试红（2 条无 WebView2、1 条幻影 `import_btn`）；栈溢出「是否基线既有未验证」；`specular_line` 变成 dead code | 两条改为断言「动作已派发 / 入库正确」，幻影按钮改为按需构造，**三条全绿**；栈溢出**已判定为基线既有**（`4b65205` 与 main 在 1.75 MB 溢出 / 2 MB 通过，阈值相同），并在 `Taskfile::test:ui` 与 CI `gpui-ui` 显式设 `RUST_MIN_STACK=8388608`；`specular_line` 保留实现 + `#[allow(dead_code)]` 并写明理由 |
| `journey.md` | 桌面 ui-test 5 条「已写未跑」；入口 B（`Ctrl+K`）未做；无截图 | 5 条**已跑通**（门禁 5），其中「Esc 恢复滚动位置」补了 40 条手账夹具；**`Ctrl+K`「手账 · 阅读旅程」已补**（`modals.rs`）；仍**无原生窗口截图** |
| `journal.md` | 删除 3 条静态提示后「无划线时手账空态不显示任何提示」 | 保留「不预写鸡汤」行为，并**补了一句不含情绪引导的说明**（中英同步）；`journal_draft_on_disk` 的 cfg 收窄为 `all(test, feature = "ui-test")` |
| `tts.md` | 600 ms 压低斜坡未落地 | **仍未落地**（声景只有布尔压低接口）；桥接的 6 个可选字段与 `BridgeEvent::TtsControl` 已登记进 DESIGN §7.1 |
| `soundscape.md` | 全部改动只有统计 / 数值验证 | 结论不变（**听感待人工试听**）；另：`Mode` 里从未被读的 `freq/t60/gain` 已删除（报告未提） |
| `radio-bugs.md` | 调速器未做真机验证；Canvas2D 回退与 WebGL2 暂停语义不一致 | 调速器**仍未做真机验证**；Canvas2D 回退**已与 WebGL2 对齐**（`fallback2d.ts` 的 `AMBIENT_IDLE_TIME_SCALE`），DESIGN §6.3 的「实现落差」条目按此标注为已被取代 |
| `radio-scenes.md` | 着色器来源声明待补；`check-shader-origin` 曾因此红 | 声明**已补齐**（含 `common.ts`），门禁 9 通过（7 个文件齐全、0 违规） |
| `typo.md` | 「需要别人配合」：`web/test-server.mjs` 没有 `/fonts/` 路由 | **已补**（`font/ttf`，从 `web/dist/fonts/` 提供）；6 张 reader 视觉基线随之更新并逐张看过 |
| `reader-a11y.md` / `reader-motion.md` | `--project=reader` 全量回归未跑（lane 超时） | **已补跑**（门禁 8，三次完整全 project 运行中 `reader` 均通过） |
| `shell.md` | Mica 未上线；窗口状态记忆已实现 | 结论不变（Mica 默认 Opaque）；窗口状态记忆由门禁 5 的 `window_state_tests::*` 覆盖，**真机恢复未验** |
| `tooling.md` | `check-shader-origin` 在补声明前是红的 | 合并后**绿**；`verify-skills` 只有脚本入口，未收进 `Taskfile.yml` |

**文档阶段的补充说明（2026-12-22）**

- `DESIGN.md` 版本号常量（`crates/core/src/online.rs` 的 `DESIGN_SSOT_VERSION = "2.4"` 与两处 v2.4 文案）**本轮未动**，留作后续单独一条改动（改它需要同步改代码并重跑 core / ui 门禁）；因此 `DESIGN.md` 首行仍为 `v2.4`，正文按「v2.4 首行 + v2.5 就地修订」表述。
- `AGENTS.md` 与 `.agents/skills/glow-design/SKILL.md` 已核对：原先在动效曲线上互相矛盾（`AGENTS.md` §2.1 写单一曲线，技能写位移 / 淡入两条曲线），已按 DESIGN §6.3 的 v2.5 令牌表统一；其余条文无冲突。仓库内的 `.agents/skills/` 不在 `scripts/verify-skills.mjs` 的基线范围内（基线只覆盖 `~/.agents/skills` 与 `~/.pi/agent/skills`），改动后该门禁仍为绿。
