# 第六轮 lane 报告 · copy-gate（禁用词清理 + 文案门禁）

> worktree：`pi-subagents/copy-gate-r6-4c30ded-2f08-s0-t0`；未 `git push`；未改 DESIGN.md 契约条文；AGENTS.md 只在 §6 门禁表加了**一行**。
> 依据：DESIGN.md §9 第 4 / 5 条、§8 第 09 项、§2.3；`docs/research/round4/R26-onboarding-copy.md`（C1 / C3 / E1 / S3 / S5 / F4）、`R28-chinese-aesthetics.md`、`R14-healing-psychology.md`；AGENTS.md §6。
> 提交：① `5db564d`（禁用词清理）　② `15f0201`（门禁 + 基线豁免 + AGENTS §6 一行）　③ 本报告。

## 做了什么

### ① 禁用词清理（只改本 lane 拥有的文件）

| # | 文件:行 | 原 | 改后 | 依据 |
|---|---|---|---|---|
| 1 | `crates/core/src/formats.rs:1471` | 「PDF **护眼**重排 · 原稿共 N 页…」 | 「PDF **版面**重排 · 原稿共 N 页…」 | DESIGN §9.4；§8 第 09 项「名称里不得出现『护眼』」。PDF 重排前言，读者可见 |
| 2 | `crates/desktop/src/app/features.rs:2964` | ` · 自动柔暖**护眼**` | ` · 自动暖光` | 同上；同位置 EN 本来就是 ` · Auto warm tint`，改后中英都只说「暖光 / warm tint」 |
| 3 | `crates/desktop/src/app/features.rs:5821` | `self.tr("昼夜**护眼**随动", "Circadian daylight auto")` | `self.tr("昼夜随动", "Circadian daylight auto")` | §8 第 09 项把设置项名称定为「昼夜随动 / 夜间暖光 / 减少动态」；EN 无禁用词，未改 |
| 4 | `web/src/shared/i18n.ts:194` | `freezeFrame: '静帧**护眼**'` | `freezeFrame: '定格画面'` | §9.4；EN 本来就是 `'Freeze frame'`，改后中英对齐。`unfreezeFrame` 仍为「恢复动态」（`web/tests/radio-fallback.spec.ts:451-452` 断言的就是它） |

复查：`grep -n "护眼\|助眠\|减压\|恢复注意力\|放松大脑\|正念疗效\|研究表明\|疗愈\|脑波\|432" crates/core/src/formats.rs crates/core/src/i18n.rs crates/desktop/src/app/features.rs web/src/shared/i18n.ts` → **无命中**（`crates/core/src/i18n.rs` 本来就没有禁用词，未改）。

### ② 文案门禁 `scripts/check-copy.mjs`（新建，零依赖）+ 基线豁免 + AGENTS §6

- `scripts/check-copy.mjs`（911 行）：6 条规则 —— `key-parity` / `banned-claim`（§9.4）/ `perf-word`（§9.5）/ `cjk-spacing` / `label-punctuation` / `button-length`。
  - 扫描面 A（跑全部规则）：`web/src/shared/i18n.ts` 的 `RadioCopy` 接口 + `ZH_COPY` + `EN_COPY` 三张键集合；`crates/core/src/i18n.rs` 的 `(Locale::ZhCn|EnUs, "key") => "值"` 匹配臂；`crates/core/src/**`、`crates/desktop/src/**`（跳过 `tests.rs` 与 `tests/`）里 `tr(zh, en)` / `pick(locale, zh, en)` 的成对字面量。
  - 扫描面 B（只跑 `banned-claim`）：上述 Rust 文件的全部字符串字面量、`web/src/**/*.ts` 字面量（跳过生成物）、`web/src/**/*.html` 文本节点。
  - 按钮 / 标签只按**声明**判定，不猜长度：`index.html` 里 `<button>` 标签上或内部的 `data-i18n-text`（排除 preset 卡片的 `*Desc` 副行）+ `EXTRA_BUTTON_KEYS`；键名以 `Label` / `Title` 结尾的算标签；Rust 侧是 `button` / `button_with_icon` / `button_with_id` / `button_with_icon_id` 括号内第一对 `tr()`，以及 `render_switch_setting_row` 的第一对。状态句 / 提示 / 错误**不**套「短字符串 = 按钮」的启发式（它们本来就该有句号）。
  - 退出码：0 = 无违规且豁免表对齐；1 = 有未豁免违规 / 豁免腐烂 / 豁免表非法；2 = 读取失败。参数：`--json` / `--quiet` / `--list-rules` / `--no-exemptions` / `--exemptions` / `--target`（fixture 用，需配 `--no-exemptions`）。
- `design/copy-exemptions.json`（新建）：第六轮基线 **20 条**（按 rule + file 分组，带 `count` / `reason` / `deleteWhen`），与 `design/slop-exemptions.json` 同一套语义（现状 > count 算新违规，< count 算豁免腐烂）。
- `AGENTS.md:55`：§6 门禁表新增一行（`node scripts/check-copy.mjs`，非阻塞基线，注明**未接进 Taskfile**）。

### ③ 反向对照（fixture，临时构造，未提交）

`target/copy-gate-fixture/{i18n.ts,buttons.rs,spacing.rs}`，命令 `node scripts/check-copy.mjs --target <fixture> --no-exemptions` → **退出码 1**，真实输出见下节。覆盖：`key-parity`（zh-only + interface-only）、`banned-claim`（中英）、`label-punctuation`（标签末尾句号）、`button-length`（ZH 16 字 / EN 9 词 / Rust 4 词）、`cjk-spacing`（4 处缺空格）。`perf-word` 未进 fixture，但真实仓库里已命中 5 处（见基线）。

## 验证证据

| 命令 | 结果 |
|---|---|
| `node scripts/check-copy.mjs --quiet` | **exit 0**：`扫描 62 个文件；命中 84 处；豁免 84 处；违规 0 处；豁免腐烂 0 条；豁免表问题 0 条。` |
| `node scripts/check-copy.mjs --json`（规则分布） | `{"perf-word":5,"banned-claim":32,"button-length":47}`；`key-parity` / `cjk-spacing` / `label-punctuation` **0 命中**（现状合规） |
| `node scripts/check-copy.mjs --list-rules` | 列出 6 条规则 |
| fixture：`--target target/copy-gate-fixture/i18n.ts --target …/buttons.rs --no-exemptions` | **exit 1**，10 处 FAIL：`key-parity zh-only:pause`、`key-parity interface-only:pause`、`banned-claim 护眼`、`banned-claim 助眠`、`banned-claim eye-care`、`label-punctuation 。`、`button-length 16 字 > 6`、`button-length 9 words > 3`、`button-length 4 words > 3` |
| fixture：`--target target/copy-gate-fixture/spacing.rs --no-exemptions` | **exit 1**，4 处 `cjk-spacing missing-space`（`把EPUB拖进窗口就能读PDF重排`） |
| `cargo fmt --all` | exit 0，无 diff（Rust 改动后已跑） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-core --all-features --locked` | **220 passed / 0 failed**（162.5 s） |
| `RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- features` | **3 passed / 0 failed / 247 filtered out**；4 条 `unused variable` warning 来自 `crates/desktop/src/app/tests.rs`（非本 lane 文件，现状） |
| `cd web && npx tsc --noEmit` | exit 0 |
| `cd web && npm run build` | exit 0（`web/dist/radio.js` 因 `freezeFrame` 改动而变，**已 `git checkout` 还原，未提交**） |

基线明细（`--no-exemptions` 首跑，84 处）：`banned-claim` 32（全部在**别人拥有的文件**里，见下节）、`button-length` 47、`perf-word` 5。

## 需要修订 DESIGN.md 的条目

1. **§9.5（按钮长度阈值）**：现只写「按钮最多两三个短词」。建议补一句可执行阈值：「按钮文字 ZH ≤ 6 字、EN ≤ 3 词（阈值取自 R26 S3；超出即否决）」，并补一句边界：「状态句、提示与错误不是按钮 / 标签，保留句号」。本门禁已按此实现，阈值若不登记则门禁无条文依据。
2. **§9.4（英文侧词表）**：现只列中文词。建议补英文对应词：`eye-care / eye care / eye comfort / sleep aid / helps you sleep / reduces stress / restores focus / relax your brain / mindfulness therapy / studies show / research shows / healing / therapeutic / brainwave / binaural / 432 Hz`。门禁已按此实现（整词匹配）。
3. **§9.4 或 §2.3 v2.6（命名）**：裁决「治愈 / healing」是否入禁用词表。`web/src/shared/i18n.ts:400` 的 `sceneGroupHealing`（「治愈窗景」/ "Healing windows"）是场景分组名，现按基线豁免登记、未改。
4. **§8 第 09 项（实现状态）**：把「实现侧尚未清理」更新为「copy-gate 已清理 `formats.rs` / `features.rs` / `web/src/shared/i18n.ts`；`actions.rs`、`modals.rs`、`reader.rs`、`themes_view.rs`、`theme_meta.rs` 仍未清理（见门禁基线）」。

## 需要别人配合

| 文件:行 | 内容 | 建议 owning lane |
|---|---|---|
| `crates/desktop/src/app/actions.rs:1319,1322` | 「已开启 / 已关闭夜间暖光**护眼**滤镜」+ EN "Warm eye-care tint" | quotecard-ui |
| `crates/desktop/src/app/modals.rs:690,735,753,754,942,1098,2247` | 主题 zh_desc / zh_title「护眼」、EN "tuned for eye comfort」、「WCAG AAA 护眼级」 | quotecard-ui |
| `crates/desktop/src/app/reader.rs:881,1809` | 「护眼暖光」「护眼暖光滤镜」+ EN "Warm Eye-Care Filter"（`tests.rs` 有 4 处断言写的是「护眼暖光滤镜」，改文案要同步） | quotecard-ui |
| `crates/desktop/src/app/mood_journal.rs:3868,3878,4170,4180` | 心情词表「疗愈」「助眠」 | native-finish |
| `crates/desktop/src/app/mood_journal.rs:1747,1748` | 月历脚注「无连续打卡要求」/ "No streaks"（R26 S5 第 15 条：删前半句） | native-finish |
| `crates/desktop/src/app/theme_meta.rs:174,181`、`themes_view.rs:42,43,52,1199,1236` | 「温柔护眼」「护眼夜读」「护眼与动效」「护眼暖光滤镜」+ EN "Eye comfort & motion" / "Warm Eye-Care Tint" | native-finish |
| `crates/desktop/src/app/radio_view.rs:17` | 频段名「深空助眠」 | bridge-radio |
| `web/src/radio/index.html:48` | `#btn-freeze` 静态初始文本「静帧护眼」（i18n.ts 已改「定格画面」，HTML 未改会有一帧旧文案）；`index.html:158`「治愈窗景」 | bridge-radio |
| `web/src/radio/ui.ts:476,497,922`、`radio.css:1725` | 注释里的「静帧护眼」（非读者可见，可选） | bridge-radio |
| `crates/desktop/src/radio.rs:114,268` | EN "Offline healing synth"、"助眠和弦" | 不在任何 lane 清单 → 收尾 lane |
| `README.md:7` | 「书房与多格式**护眼**重排」 | 收尾 lane（对外材料，§9.4 明列） |
| `Taskfile.yml` | 补 `check:copy`（= `node scripts/check-copy.mjs`），并决定是否进 `task ci` | tooling lane |
| 按钮长度基线 47 处 | `features.rs` 15、`reader.rs` 8、`mood_journal.rs` 6、`shelf.rs` 6、`modals.rs` 5、`themes_view.rs` 3、`web/src/shared/i18n.ts` 4（`pickCustomBackdrop` / `openExplore`） | 各 owning lane（改短或由收尾 lane 调阈值） |

## 未完成与风险

1. **门禁目前是非阻塞基线**：84 处现状全部登记豁免，退出码 0；新违规与豁免腐烂仍会红。未接 Taskfile / CI（不是本 lane 文件）。
2. **扫描面局限**：HTML 只扫文本节点（不扫属性值）；`web/src/radio/ui.ts` 里 lane 私有的 `RADIO_LOCAL_COPY` 表不是 `ZH_COPY` / `EN_COPY` 形态，未做 key-parity；Rust 按钮判定依赖 helper 名字，自定义构造的按钮不在内。
3. **`perf-word` 的「连续」在技术语境误报**（熔断计数、连续滚动），已按技术语义豁免 2 条；词表若要更准需 DESIGN §9.5 补语境说明。
4. **`button-length` 阈值来自 R26 S3 而非 DESIGN**，47 处现状是「按研究口径超长」而非「按契约超长」；收尾 lane 需先裁决阈值再决定改文案还是调阈值。
5. **`web/dist` 未提交**：`freezeFrame` 改动后 dist 需在集成阶段重建。
6. **未跑** `task test:visual` / Playwright（按本轮纪律）；i18n.ts 与 features.rs 的改动只经 `tsc --noEmit` + `npm run build` + `cargo test` 验证，**未做真实窗口渲染复核**（冻结按钮的中文新名「定格画面」未在真实电台窗口里看过）。
7. **时间**：实际约 70 分钟，超 45 分钟预算，主要耗在共享 `target` 的 cargo 编译等待。

## 规格增量登记

- 无桥接变更（`crates/core/src/bridge.rs` 未动）、无新增依赖、无生成物提交。
- 门禁阈值（ZH ≤ 6 字 / EN ≤ 3 词、按钮 / 标签收尾标点、EN 禁用词表）来源是 `docs/research/round4/R26-onboarding-copy.md` S3 / C1 与 R14，**DESIGN.md 尚未登记**，见「需要修订 DESIGN.md 的条目」第 1 / 2 条。
- 未改任何断言、未放宽任何门禁；`web/tests/visual.spec.ts` 与 `__screenshots__` 未动。
