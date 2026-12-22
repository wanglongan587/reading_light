# 评审修复集成报告 · fix-docs / fix-native / fix-web

日期：2026-12-22。主工作区 `E:/reading_light`，`main`，合并基线 `975da62`（`review: round-4 independent code / visual / spec reviews`，已含第四轮 13 条 lane 与文档阶段）。
纪律：未 `git push`；共享 `CARGO_TARGET_DIR=E:/reading_light/target`；未删功能、未放宽断言；`docs/lanes/fix-*.md` 与 `docs/review/round4-fix-report.md` 未重写（只在 §10 一行补状态）。

## 1　合并结果

| # | lane | 分支 | 合并 commit | 冲突 | 文件域 |
|---|---|---|---|---|---|
| 1 | fix-docs | `pi-subagents/fix-docs-1d307dd-22a3-s0-t0` | `e004f81` `merge: fix-docs — 第四轮评审规格裁决（听书预算 5、示范入库、河流 0 档、玻璃祖先链、TtsControl 可选变体、规格增量补齐）` | **无**（`ort` 干净合并） | `DESIGN.md` / `AGENTS.md` / `CHANGELOG.md` / `docs/UI_TRIAGE_CONTRACT.md` / `docs/review/round4-fix-report.md`（新建）/ `docs/lanes/fix-docs.md` |
| 2 | fix-native | `pi-subagents/fix-native-b2263d3-9330-s0-t0` | `5273c79` `merge: fix-native — 锁态旅程页不取数、河流 0 档改结构线、TTS 控件与草稿去抖补测、书房/侧栏/手账/偏好设置/氛围浮层视觉修复` | **无** | `crates/core/src/journey.rs`、`crates/desktop/src/app/{features,journey,mod,mood_journal,shelf,sidebar,theme_meta,themes_view}.rs`、`crates/desktop/src/{platform,soundscape,tts}.rs`、`docs/lanes/fix-native.md` |
| 3 | fix-web | `pi-subagents/fix-web-5dde8c6-ae82-s0-t0` | `5ca5a8c` `merge: fix-web — 阅读面与电台评审修复（tts 条 locale/专注隐藏、删第二处进度、首帧遮罩、电台顶栏与返回胶囊、Ctrl+K）` | **无** | `web/src/{index.html,reader.css,reader.ts}`、`web/src/radio/{index.html,radio.css,ui.ts}`、`web/tests/{reader,a11y,radio}.spec.ts`、`web/tests/{tts,fix-web}.lane.spec.ts`、`docs/lanes/fix-web.md` |

三条分支的 merge-base 都是 `975da62`，且文件域互不重叠（docs / crates / web），因此**零冲突**；按要求 fix-docs → fix-native → fix-web 顺序 `--no-ff` 合并，docs lane 的四个文档以它为准。

合并后：`cd web && npm run build` 重建 `web/dist`（6 个文件）并提交 `383e112 chore(web): rebuild dist from merged fix lanes`；`cargo fmt --all` 无改动。

## 2　集成阶段修的遗留项：氛围浮层打开时正文变骨架（视觉评审 §10 · 高）

**根因（读代码确认）**　`crates/desktop/src/app/mod.rs:4586-4600` 的 `visible = page == Reader && !busy && active_modal.is_none() && …`：任何模态（含氛围浮层 `ActiveModal::SoundscapeMixer`）打开时都会 `view.hide()` 隐藏 EPUB WebView。`reader.rs::reader_stage_backdrop()` 是**常驻**在 `reader-stage-wrap` 里的原生底板（章节名 + 骨架条 + 「正在铺开书页…」），WebView 一隐藏它就露出来。

**关键事实**　`open_modal()` / `close_modal()` **不向阅读面发任何桥接命令**——不存在「让阅读面进入占位态的命令」；`view.hide()` / `show()` 只是原生子窗口的可见性切换，DOM、滚动位置与 CFI 全程保留（评审截图 16 已观察到「关掉浮层正文立刻回来」）。因此「关闭后不重载、不闪」本来就成立。

**已修（不改架构）**　`reader_stage_backdrop()` 在 `active_modal.is_some()` 时改为只给一层素纸（`reader-stage-covered`），**不再出现骨架 / 「正在铺开书页…」占位**；返回类型改 `AnyElement`。新增 ui-test `app::tests::a_modal_over_the_reader_stage_shows_no_loading_skeleton`：书页已打开 → 有骨架；打开氛围浮层 → 无 `reader-loading-skeleton`、有 `reader-stage-covered`；关闭 → 恢复。

**未修（已知限制，已如实登记）**　**正文本身在模态期间仍不可见**：WebView2 是父窗口上的原生子窗口，GPUI 浮层画不到它上面，隐藏它是既有架构的必然结果；要让「正文保持原样被遮罩盖住」需要架构改动（浮层独立顶层窗口 / 分层窗口 / 打开前截屏垫底）。已写进 `docs/review/round4-fix-report.md` §10 一行与 `CHANGELOG.md` 的「未上线 / 已知差距」。

## 3　各 lane 自报的未完成（未在本轮补）

| lane | 未完成 |
|---|---|
| fix-docs | `docs/DESIGN_REVIEW.md` §7「4 个文件缺声明」失准（审计 P2-1）、`check:shaders` 未并入 `design-gates`（P2-2）、reader-a11y 报告指向不存在的「§2.5.3」（P2-6）、a11y 门禁的 `en-US` 变体未写；`docs/ROADMAP.md` / `docs/research/round3/README.md` 未动 |
| fix-native | **§10 正文变骨架**（本轮部分修复，见 §2）；`WindowState.display_uuid` 首选显示器匹配（P2-5）；`journal_prompts` 的 `seen` 死参数（P2-6）；手账锁态页未加 50px 页眉栏；偏好设置「AAA 标准 ≥ 7.0:1」文案未缩短；**原生界面截图自检未做**（书房徽标 / 书脊、侧栏、手账、偏好设置、氛围浮层的视觉改动只有编译与单测证据） |
| fix-web | 电台页 20–25 s 卡顿未真正解决（删 preload + 首帧后预热只是挪位；`radio.spec.ts` 期限保持 60 s / 120 s）；四处截图未做；命令面板 5 项在 `modals.rs`（web lane 无权）；调频态卡片居中 42px 偏移未复现；仍建议宿主把 `sleep_remaining_secs` 从重发指纹里摘掉 |

## 4　门禁真实输出摘要（合并后 main）

| # | 门禁 | 结果 | 输出摘要 |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | 通过 | exit 0 |
| 2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 | exit 0，`Finished dev profile` |
| 3 | `cargo test -p glow-core --all-features --locked` | 通过 | `213 passed; 0 failed` |
| 4 | `cargo test -p glow-mobile-ffi --locked` | 通过 | `5 passed; 0 failed` |
| 5 | `cargo test -p glow-reading --features ui-test --locked` | 通过 | `229 passed; 0 failed; 1 ignored`（含新增 `a_modal_over_the_reader_stage_shows_no_loading_skeleton`；ignored 仍是 `quotecard::tests::dump_quotecard_shots`） |
| 6 | `cargo test -p glow-e2e --locked` | 通过 | 6 个 suite：2 / 5 / 21 / 5 / 4 / 4 passed |
| 7 | `export_bridge` + `git diff --exit-code -- web/src/bridge.generated.ts` | 通过 | 生成 exit 0，diff exit 0 |
| 8 | `cd web && npm run build && npx playwright test` | 修复后通过 | build exit 0；**`107 passed`（15.2m）**。前两次全量运行各有 1 条 reader 用例红（`stage04 … non-last long-chapter end` 与 `stage04 … delayed image and delayed webfont`，各不同），**隔离重跑各 2/2 通过** → 判为高负载抖动，非回归；视觉基线更新见 §5 |
| 9 | `tokens-build --check` / `check-contrast` / `check-token-drift` / `check-shader-origin` / `verify-skills` | 通过 | 218 对 0 failing；70 槽位 0 漂移；7 着色器声明齐全 0 违规；110 技能 0 漂移 |
| 10 | `node scripts/check-generated-sync.mjs -- web/dist` | 通过 | `OK: generated artifacts match HEAD & index byte-for-byte (LF)`；4 个内嵌 TTF 按 `attr/-text` 只做字节比对 |

## 5　视觉基线更新

| 基线 | 为什么（逐张看过 actual / expected） |
|---|---|
| `web/tests/__screenshots__/visual/radio-rain-glass-win32.png` | fix-web 的电台顶栏与右栏改动：左上角由「回到书房 + 返回阅读 + 圆形图标钮」三颗改为「返回阅读 + 收起侧边栏（带文字胶囊）」两颗；右栏底部 ⌘ 图标换成放大镜（keycap 文字版会让 axe `label-content-name-mismatch` 变红，已回退）；`#stage-shell` 工具栏列改 `minmax(var(--toolbar-col,84px),auto)` 后卡片居中基准统一（整体左移约 18px）。新图渲染正确：卡片、歌词、调频盘、顶栏与右栏均正常，无缺字、无错位 |
| `web/tests/__screenshots__/visual/radio-aurora-veil-win32.png` | 同上（同一套顶栏 / 右栏 / 居中基准改动） |

6 张 reader 基线**未变**（`--project=visual` 全绿）：顶部第二条进度已删但基线截图本就不含顶栏；纸色渐隐遮罩在纸面底色上不可见；内嵌字体与上一轮一致。

## 6　明确没上线 / 没验证

- 氛围浮层打开时**正文本身不可见**（骨架 / 占位已消除；彻底修复需架构改动）。
- 命令面板 5 项（行高、选中高亮、图标、占位符、遮罩）仍在 `modals.rs`，未修。
- 电台页内嵌字体在软件 GL 下的 20–25 s 卡顿未解决；`radio.spec.ts` 仍靠 60 s / 120 s 期限。
- fix-native 的全部原生视觉改动**没有截图证据**；`WindowState.display_uuid` 首选显示器匹配未做。
- 听书 600 ms 压低斜坡、书摘卡接线与样张、Mica、旅程导出等第四轮遗留项不变。
