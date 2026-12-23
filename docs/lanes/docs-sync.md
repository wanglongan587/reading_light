# Lane · docs-sync（第五轮文档与规格同步）

日期：2026-12-23。**只改文档与规格文件**，未改任何代码、未跑 `npm` / `playwright`、未 `git push`；只跑了 `cargo test -p glow-core --all-features --locked design_ssot_version`（首行版本号单测，exit 0）与若干只读 `git` / `grep` 检查。

## 拥有的文件（实际改动）

`DESIGN.md`、`AGENTS.md`、`docs/UI_TRIAGE_CONTRACT.md`、`CHANGELOG.md`、`docs/DESIGN_REVIEW.md`、`docs/research/round4/README.md`、`assets/fonts/FONTS.md`（新建）、`docs/lanes/docs-sync.md`（本文件）。

## 依据

- 七条 lane 报告：`docs/lanes/{web-css,radio,native-ui,quotecard-palette,audio,tooling}.md`。**`docs/lanes/web-ts.md` 不存在**（web-ts lane 被超时杀死前没写报告），其状态由提交 `e3182cd` 的 `git show` 与 `web/tests/reader-ts.lane.spec.ts` 的 8 条用例名还原。
- 逐条用只读 `grep` / `git show` / `git diff` 复核了报告里的关键断言（字段名、函数名、常量值、桥接调用点、CI 接线），**没有跑浏览器、构建或测试**。
- **本轮没有第五轮门禁报告**：`docs/lanes/GATES.md` 仍是第四轮（2026-12-22）的。四条 lane（web-css / radio / native-ui / web-ts）自陈或被判定为「已合并但未完成自测」，因此本轮状态只能按 lane 报告与代码核对，**不得当作已过门禁**。

## 做了什么

1. **`DESIGN.md`（v2.6 就地修订，首行仍 `v2.4`）**　顶部 v2.6 块追加「第五轮实现状态补记」；就地新增 v2.6 块：§1.2（首启构成与侧栏几何）、§2.2（墨条四形 / 当前墨色环 / 禁用态 / muted-ink / ambient-light / **纸纹未接线**）、§2.3（图标线宽与滑块命中区）、§3.1（空库路径与示范书）、§3.3（占位符自绘层 / 提示去重 / 机制说明 / 成功 Toast）、§3.6（指标三开关落地状态）、§4.4（去掉「API 未接线 / 不得判为通过」旧表述，按 quotecard lane 写真实状态；单卡字数行就地修订）、§6.2（右栏可读性 / 底栏隐喻 / 顶栏时间 / 「不自动换句」/ 调速器 / `M` 静音未做）、§6.3（hover-active 瞬时 / 死 transition / warm-filter / 纸纹未接线）、§6.4（提交时机与键盘音量）、§8 第 09 / 17 / 18 / 19 项（ducking 已落地、夜虫与重尾已落地、细雨事件率 / 静音裁剪 / 停顿三档 / OpenAI 退役 / 读到本章末未落地）。**不删除、不重排既有条目与编号。**
2. **`AGENTS.md`**　§1 新增第 7 条（新增字体必须先取许可原文并登记 `assets/fonts/FONTS.md`）；§6 门禁表按 `Taskfile.yml` 实际存在的任务补齐 `task` 入口（`check:css-audit` / `check:tokens-build` / `check:contrast` / `check:tokens` / `check:shaders` / `fmt:check` / `lint:rust` / `lint:web` / `test:core` / `test:ui` / `check:web-dist` / `check:skills` / `check:skill-ioc`），新增「生成物」与「本机技能」两行，并写明 `task ci` / `task test:all` **不含** `check:css-audit` / `check:skills` / `check:skill-ioc` / `test:visual`。**未改写 tooling lane 已写的 §7.7–§7.11。**
3. **`docs/UI_TRIAGE_CONTRACT.md`**　新增 §8「第五轮新增能力的可达路径（非回归）」，编号 `N-18`…`N-26` 接在现有最大编号 `N-17` 之后，**不改既有编号**；末尾登记与 §4 第 09 行（「护眼暖光」）的冲突但不改既有行。
4. **`CHANGELOG.md`**　新增「Added & Improved (2026-12-23, 第五轮：7 条 lane)」与「未上线 / 已知差距（第五轮）」两节，逐条写「做了什么 / 落在哪个文件·函数 / 证据来自哪份 lane 报告」。
5. **`docs/research/round4/README.md`**　§3「本轮落地的 lane」表新增「真实落地状态」列，逐条写已落地 / 部分落地 / 未落地 + 原因。
6. **`docs/DESIGN_REVIEW.md`**　§7 已由 tooling lane 按实际接线写好（着色器门禁阻塞、CSS 审计非阻塞 + 转阻塞条件、技能 IOC），本轮复核无误后只补：R-05 的曲线 / 时长改按 DESIGN §6.3 v2.5 令牌表（收口 tooling lane 登记的「口径差异」）、§5 加一条指向 §7 的门禁清单指针、§7 的口径差异段改为「已收口 R-05 + 仍待裁决三条」。§4 的「0 FPS 怎么量」已存在，未重复。
7. **`assets/fonts/FONTS.md`（新建）**　逐文件登记来源 / 版本 / 字节数 / sha256 / 许可 / 保留名称 / 再分发义务，全部以 `assets/SOURCES.md` 与 `assets/fonts/OFL-*.txt` 为准；sha256 与字节数按仓库内实际文件重算并与 `assets/SOURCES.md` 一致。

## 登记为「未落地 / 待实现」的条目

纸纹层未接线（无 `data-grain` 写入方、未注入章节 iframe）；电台侧图标线宽未统一（23 处 `1.8` + 2 处 `1.9`）；月度静读日历未过滤未翻开示范书；手账占位符自绘层缺 `aria-hidden`；成功 Toast 只清了本 lane 触及的 5 处；书摘卡 UI 入口未接线；书摘卡样张未产出、对比度未人工复算；`M` 静音未做（`emitMuted()` 空实现）；细雨事件率未做；听书首尾静音裁剪未做；停顿三档未做；OpenAI `tts-1` 退役处理未做；「读到本章末」未做；顶栏 / 纯享 / 入场提示胶囊未纳入可读性求解；§9 第 4 条禁用词在实现里未清理（「护眼」）；文字链接无 `track_focus`、键盘不可达；宿主示范书守卫只看 `last_book` 且只认两本示范书；指标「关闭后不进导出 / PNG / 分享」未在导出路径核实；宽幅 16:9 模板、键帽统一、面板键盘导航未做；`RADIO_LOCAL_COPY` 未并入共享 i18n 表。

## 待主会话裁决（本 lane 不自行决定）

1. **首屏预算口径**：文字链接「载入公版示例」是 `role(Role::Button)` 的可点击 div、不进 `rendered_button_ids`；按「独立可操作」数首启为 **7** 项，超过 DESIGN §1.2 的 6。`shelf.rs` 内该测试的文档注释自相矛盾。
2. **墨条四形的视觉等大系数**：评审建议 1.18 / 1.12，实现取 1.16 / 1.11，需有一处成为条文。
3. **书摘卡两条截断路径并存**：非续页路径仍按 300 字省略号截断，续页路径已落地；UI 接线时只能暴露一条。
4. **tooling lane 提出的三条**：`radio.css` 舞台转场时长不在 v2.5 令牌表内；玻璃表面圆角 10 / 12 / 18px 不在 §2.3 纸面 6–8px 内；`.hl-dot[data-color="sage"]::before{border-radius:3px}` 是形状标记。
5. **R10 的 −15 LU / −20 dB 压低目标**：audio lane 未采纳（需修订规格才能改）。
6. **`assets/fonts/FONTS.md` §5 的两项**：许可文本未随 `web/dist/fonts/` 一起分发（`web/build.mjs` 只复制 `*.ttf`），TTF name 表是否带足以满足 OFL 条件 2 的版权 / 许可字段未核实；以及「仅用于 web font 投递」附加许可是否覆盖本项目的本机 WebView + 原生字体注册场景。

## 需要别人配合

- **主会话**：跑第五轮门禁并写 `docs/lanes/GATES.md`（本轮缺）；跑三条 lane 从未执行的新用例（`web/tests/reader-css.lane.spec.ts` 7 条、`web/tests/radio-round5.lane.spec.ts` 6 条、`web/tests/reader-ts.lane.spec.ts` 8 条）与 native-ui 新增 / 修改的单测。
- **native lane**：月度日历过滤示范书、占位符层 `aria-hidden`、文字链接 `track_focus`、剩余成功 Toast、清理「护眼」字样。
- **web lane**：纸纹层接线或删除、电台侧图标线宽、`RADIO_LOCAL_COPY` 并入共享 i18n。
- **quotecard lane**：UI 接线 + 样张 + 人工对比度复算；`QuoteCardExport` 接线后移除 `#[allow(dead_code)]`。
- **radio lane**：`emitMuted()` 空实现要么等 `set_muted` 可选变体落地后接线、要么删掉（不留 placeholder）。

## 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p glow-core --all-features --locked design_ssot_version` | exit 0；`online::tests::design_ssot_version_matches_design_md_first_line ... ok`（1 passed / 0 failed） |
| `head -1 DESIGN.md` | `# 微光阅读 · Glow Reading 交互设计规格 v2.4`（首行未动） |
| 字节级换行检查 | `DESIGN.md` / `AGENTS.md` / `docs/UI_TRIAGE_CONTRACT.md` / `docs/DESIGN_REVIEW.md` / `docs/research/round4/README.md` 全 CRLF、无 LF-only 行；`CHANGELOG.md` 全 LF（与改动前一致） |
| `sha256sum assets/fonts/*.ttf` | 四个哈希与 `assets/SOURCES.md` 登记值一致 |

## 未完成与风险

- 本 lane **没有跑**任何浏览器、构建、`npm`、Playwright 或除上述一条 `cargo test` 之外的 Rust 命令；所有「已落地」结论来自 lane 报告 + 只读代码核对。
- 工作区里有**不属于本 lane 的未提交改动**（`crates/desktop/src/app/mood_journal.rs`、`crates/desktop/src/app/tests.rs`、`design/slop-exemptions.json`、`web/dist/*`）与未跟踪文件（`docs/lanes/{native-ui,radio,web-css}.md`）；本 lane 未触碰它们。`tests.rs` 的未提交改动看起来是在修 quotecard-palette lane 报告的既有失败 `phase4_bilingual_en_us_palette_radio_modals_and_placeholders_work`，本 lane 未核实其正确性。
- `docs/lanes/GATES.md` 未更新为第五轮；`DESIGN.md` 与 `CHANGELOG.md` 里已写明本轮无门禁报告。
