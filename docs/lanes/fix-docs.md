# lane/fix-docs · 规格与文档裁决（第四轮评审修复）

> 范围：只改 `DESIGN.md`、`AGENTS.md`、`docs/UI_TRIAGE_CONTRACT.md`、`CHANGELOG.md`、`docs/review/round4-fix-report.md`（新建）、本文件。**未改任何代码或测试**。

## 做了什么

### DESIGN.md（首行 `v2.4` 未动，全部为就地修订）

1. **§1.2 书页预算 · 听书期间**（代码评审 P0-1，按「改规格」路线）：非听书态仍 4；**听书期间 5，其中 1 项是「正在读」条**（可关闭 / 停止 / `Esc` 即退、不进专注工具条、专注态不显示）；睡眠余量是子项不另计；不新增第二处进度；改写氛围胶囊段末句「禁止另挂播放条…」为「听书期间的条是唯一例外」；`Esc` 栈里条**先于正文面其他本地层**（输入法 / 未保存编辑 / 顶层确认仍先于它），并登记已知代价与规格审计 P1-1 的相反建议。
2. **§3.1 示范短篇入库冲突**（代码评审 P1-5）：示范短篇是随程序附带的**真实书库条目（可删除）**，**在读者真正翻开它之前不计入阅读史、旅程与任何统计**；「加载真实书时不能拿它占位」保留。
3. **§3.6 时间河流 0 档**（代码评审 P1-7）：**0 档不填色，只画 1px 的 12% 墨色结构线；1–3 档对纸面 ≥ 3:1**；删掉「若评审判定为必要图形」的条件句。
4. **§6.2 ③ 玻璃祖先链**（规格审计 P1-4）：约束扩到**所有**玻璃表面；**顶栏空闲态不得给 `#top-bar` 设 `opacity < 1`**，改为不产生 backdrop root 的做法。顺带修掉 §6.2 首条「共 15 场景加 `auto`」旧句（规格审计 P2-3）。
5. **§7.1 桥接**：首句改为「不新增必需变体 / 必需字段、不改信封、不改 `BRIDGE_PROTOCOL_VERSION`；允许可选变体与可选字段 + 三条件」；`BridgeEvent::TtsControl` 明确登记为**可选事件变体 + 三条件**（11 命令 / 15 事件本体计数不变）。
6. **§8 第 19 项采样率**（代码评审 P2-4）：改为「合成器支持任意采样率；当前宿主固定 44.1 kHz 并由 rodio 重采样」；并裁决琴音间隔取带 0.35 s 下限的指数分布（不采用 R06 的对数均匀）。
7. **§8 第 17 项验收指令**：预算 5 / 非听书 4 / 专注不显示 / `Esc` 次序 / 条上名称只显示当前语言 / 宿主三条听书提示中英成对。
8. **规格增量补齐**（规格审计 §7）：新增 **§4.4 书摘卡模板与长图**（quotecard 6 条）与 **§6.5 壳层 · 窗口状态记忆**（shell 3 条中的窗口状态 + 平台落差）；§2.2 封面工艺条补记暖晕锚点例外与「原生侧无强制颜色通道」平台落差；§2.3 补命中区口径裁决记录（tooling 3 条之一）。

### AGENTS.md

- §0.2：「不新增变体」改为「不新增必需变体 / 必需字段…允许可选变体 + 三条件」（代码评审 P2-8）。
- §0.6（新增）：修订传播（tooling 增量 2）。
- §1.2：封面暖晕锚点 `0xd8a65a` 登记为唯一例外（规格审计 P2-11）。
- §5.1 / §5.2：听书期间预算 5 与「正在读」条例外。
- §6 门禁表：视觉基线机机器指纹 + CI 禁 `--update-snapshots`（tooling 增量 3）。

### docs/UI_TRIAGE_CONTRACT.md

- §1 阅读面一行：**单处进度放行条件**（顶部第二条 `#reading-progress` 已删、静止态只有页脚一处）；「新增临时条不占预算」段补「正在读」条计 1 项。
- §7 N-08：预算裁决、`Esc` 次序、专注态不显示、名称随语言切换、三条提示双语、a11y 门禁 `tts_bar` 状态扫描；状态改为「规格已裁决」+ 未落地清单。
- §7 N-11：状态由「已落地 + 规格冲突未决」改为与裁决一致，示范书改实现标为待办。
- §7 N-12：保持**不得判为通过**，写清五条放行条件（接线 / 样张 / 对比度人工复算 / 零绩效回归 / 清 `allow(dead_code)`）。
- §7 N-14 / N-15：补 DESIGN §6.5 指针、落盘时机、暖晕锚点例外与强制颜色平台落差。
- §7 放行条件：听书预算 5 记为唯一裁决例外；未验证项清单更新。

### CHANGELOG.md

在第四轮一节末尾追加 `### Fixed（2026-12-22，评审修复）`，逐条写本 lane 的 8 条规格裁决类条目，并注明 native / web lane 的实现条目待其报告补入。

### docs/review/round4-fix-report.md（新建）

三份评审逐条列表（代码 P0-1…P2-11、规格 P1-1…P2-23、视觉 §1–§13），状态填「已修 / 规格裁决 / 留待下一轮（原因）」；未修项均写原因与归属 lane。

## 验证证据

```
node scripts/verify-skills.mjs
[verify-skills] 110 个技能（agents + pi）；新增 0；缺失 0；被改写 0；结构异常 0。
[verify-skills] OK: 本机技能目录与基线逐一相等。          EXIT=0

export CARGO_TARGET_DIR=E:/reading_light/target
cargo test -p glow-core --all-features --locked design_ssot_version_matches_design_md_first_line
test online::tests::design_ssot_version_matches_design_md_first_line ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 212 filtered out
```

`git status` 提交后干净（仅本 lane 的 6 个文件）。未跑 web 门禁（本 lane 未碰 `web/**`）。

## 未完成

- `docs/ROADMAP.md`、`docs/research/round3/README.md`：任务未要求改动，本轮未动。
- 规格审计 P2-1 / P2-2（`docs/DESIGN_REVIEW.md` §7 失准、`check:shaders` 未进 CI）：文件不属本 lane，未改。
- 规格审计 P2-6（reader-a11y 报告指向不存在的「§2.5.3」）：未新增编号，登记为留待下一轮。
- 规格审计 P2-18 的 `en-US` 门禁变体：只写了 `tts_bar` 状态扫描，未写 `en-US` 变体要求（避免替 web lane 加门禁范围）。

## 需要别人配合

1. **native lane**：按 §3.1 裁决改「读这一段」（翻开前不写阅读史 / 旅程 / 统计）；按 §3.6 落 0 档结构线，**数值若与 1px / 12% 不符须回改 DESIGN §3.6**；三条听书提示双语（`crates/desktop/src/tts.rs`）；P0-2 锁态取数与其余 native 侧条目。
2. **web lane**：顶栏空闲态改为不产生 backdrop root（§6.2 ③）；`#tts-bar` 名称随语言切换；a11y 门禁 `tts_bar` 状态扫描；顶部第二条进度删除后按契约 §1 放行条件验收。
3. **docs lane / 主会话**：`docs/DESIGN_REVIEW.md` §7 的「4 个文件缺声明」失准；`check:shaders` 并入 `design-gates`。
4. **主会话**：§1.2 的 `Esc` 次序裁决与规格审计 P1-1 建议相反（听书期间注脚卡 / 微墨条需按两次 `Esc`），是否改回需下一轮确认；CHANGELOG 的实现修复条目待 native / web 报告补入。
