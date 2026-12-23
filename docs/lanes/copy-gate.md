# 第六轮 lane 报告 · copy-gate（禁用词清理 + 文案门禁）

> worktree：`pi-subagents/copy-gate-r6-4c30ded-2f08-s0-t0`；未 `git push`；未改 DESIGN.md / AGENTS.md 契约条文（AGENTS §6 只加门禁表一行，见下）。
> 依据：DESIGN.md §9 第 4 / 5 条（宣称类否决项 + 文案禁用词）、§2.3、§8 第 09 项；`docs/research/round4/R26-onboarding-copy.md`、`R28-chinese-aesthetics.md`、`R14-healing-psychology.md`；AGENTS.md §6。

## 做了什么

### ① 禁用词清理（只改本 lane 拥有的文件）

| # | 文件:行 | 原 | 改后 | 依据 |
|---|---|---|---|---|
| 1 | `crates/core/src/formats.rs:1471` | 「PDF **护眼**重排 · 原稿共 N 页…」 | 「PDF **版面**重排 · 原稿共 N 页…」 | DESIGN §9.4：产品文案不得出现「护眼」；§8 第 09 项「名称里不得出现『护眼』」。该字符串是 PDF 重排前言，读者可见 |
| 2 | `crates/desktop/src/app/features.rs:2964` | ` · 自动柔暖**护眼**` | ` · 自动暖光` | 同上；EN 侧同位置已是 ` · Auto warm tint`，改后中英语义一致（都只说「暖光 / warm tint」，不承诺疗效） |
| 3 | `crates/desktop/src/app/features.rs:5821` | `self.tr("昼夜**护眼**随动", "Circadian daylight auto")` | `self.tr("昼夜随动", "Circadian daylight auto")` | DESIGN §8 第 09 项把设置项名称定为「昼夜随动 / 夜间暖光 / 减少动态」，「护眼」不得入名称；EN 侧无禁用词，未改 |
| 4 | `web/src/shared/i18n.ts:194` | `freezeFrame: '静帧**护眼**'` | `freezeFrame: '定格画面'` | §9.4；EN 侧原本就是 `'Freeze frame'`，改后中英对齐（`unfreezeFrame` 仍为「恢复动态」/ `Resume motion`，与 `web/tests/radio-fallback.spec.ts:451-452` 的断言一致） |

改后复查：`grep -n "护眼\|助眠\|减压\|恢复注意力\|放松大脑\|正念疗效\|研究表明\|疗愈\|脑波\|432" crates/core/src/formats.rs crates/core/src/i18n.rs crates/desktop/src/app/features.rs web/src/shared/i18n.ts` → **无命中**。

未动（**别人的文件**，已列进「需要别人配合」）：`crates/desktop/src/app/{actions,modals,reader,tests,themes_view,theme_meta,mood_journal,radio_view,radio}.rs`、`web/src/radio/{index.html,ui.ts,radio.css}`、`README.md`。

## 验证证据

（逐项完成后追加真实命令与输出摘要）

## 需要修订 DESIGN.md 的条目

（待补）

## 需要别人配合

（待补）

## 未完成与风险

（待补）

## 规格增量登记

（待补）
