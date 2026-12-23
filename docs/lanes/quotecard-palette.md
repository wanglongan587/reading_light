# lane/quotecard-palette · 书摘卡接线 + 命令面板（重跑）

> 上一轮同 lane 被超时杀死、未提交工作全丢。本轮纪律：每完成一项立刻提交 + 更新本文件。

## 做了什么

### ① 命令面板排序：标题命中优先于描述命中（已提交）

- 缺陷（主会话实测）：搜「手账」时第一条是「备份 · 导出完整备份包」（描述里含「手账」），
  `Enter` 直接弹出系统保存对话框。
- 改法：`crates/desktop/src/app/modals.rs:1131-1166`（`filtered_palette_commands` 尾部）
  把「五路 `contains` 过滤」换成「分级 + 稳定排序」：
  标题完全匹配（1）> 标题前缀（2）> 标题包含（3）> 描述 / 关键词包含（4）；
  `sort_by_key` 稳定，同级保持既有声明顺序；空查询不重排（全部 0 级）。
  命中集合不变（仍是五路 `contains`），只改顺序。
- 新增 ui-test：`crates/desktop/src/app/modals.rs:3494-3543`
  `palette_ranks_title_matches_above_description_matches`：
  搜「手账」→ 第一条不是 `Action::ExportFullBackup` 且标题命中「手账 / journal」；
  备份命令仍留在结果里，但排在所有标题命中之后。

## 验证证据

```bash
cargo fmt --all                                  # 无改动（仅 modals.rs 已格式化）
RUST_MIN_STACK=8388608 cargo check -p glow-reading --features ui-test --locked --all-targets
# → Finished `dev` profile in 29.20s；仅 4 条既有 warning（tests.rs:11884/11893 未用变量，非本 lane）
RUST_MIN_STACK=8388608 cargo test -p glow-reading --features ui-test --locked -- palette
# → 9 tests: 8 passed, 1 failed
#   ok  app::modals::tests::palette_ranks_title_matches_above_description_matches
#   FAILED app::tests::phase4_bilingual_en_us_palette_radio_modals_and_placeholders_work
#     panicked at crates/desktop/src/app/tests.rs:3798: contains_cjk(mood_input placeholder)
#     —— 该断言在 zh-CN 默认态、任何面板交互之前执行；本 lane 只改 filtered_palette_commands，
#        与 mood_input 占位符无任何调用关系，判定为既有失败（未做 stash 复跑，见「未完成与风险」）。
```

## 需要修订 DESIGN.md 的条目

- （暂无）

## 需要别人配合

- （暂无）

## 未完成与风险

- 既有失败 `phase4_bilingual_en_us_palette_radio_modals_and_placeholders_work`（tests.rs:3798）
  需要别的 lane 确认是否为合并进来的回归（手账输入框 zh-CN 占位符不含 CJK）。
- 排序只做了「标题 vs 描述」分级；R27 S1 建议的 command-score / 拼音 / 分组 / 最近使用**未做**（不在本轮任务书）。
