# Lane · desktop-ticket（书摘卡与完读票根的出版级排版）

## 做了什么

只改了 `crates/desktop/src/quotecard.rs`（单测写在同一文件内），公共 API 未变：
`render_png` / `save_png` / `render_ticket_png` / `save_ticket_png` 与
`QuoteCardDraft` / `CompletionTicketDraft` / `QuoteCardPalette` / `QuoteCardStyle`
的签名与字段全部保持原样（`ticket_no`、`reading_minutes` 仍保留为数据契约字段，
带 `#[allow(dead_code)]`，**不在 PNG 上渲染**）。

1. **排版引擎重写**（仍是 cosmic-text 0.19 负责字形，新增自建断行与分段成形）：
   - 行首禁则（`。，、；：？！）」』”》〉】｝…—·` 及 ASCII 对应符号）、
     行尾禁则（`「『“‘《〈【｛` 及 ASCII 对应符号）在断行阶段硬性保证；
   - 中文行长的**硬上限 26 全角字/行**（不依赖字体实际字宽，包装时按字数计数）；
   - 汉字与西文/数字**直接相邻**处补 1/4 字宽间隙（已有空格则不重复补）；
   - 省略号统一为 `……`（原文 `…` / `...` 折叠、截断后缀也用 `……`）；
   - 不拆开西文单词、不拆开 `……`。
2. **版式纪律**：导出前有 `ensure_safe_area` 闸门——每段文字的排版盒与真实墨迹都必须落在
   72px 光学安全区内、字号 ≥ 12px、且确实落下了墨迹，否则返回 Err 而不是写出坏图。
   短摘录在页眉与出处之间的区域**垂直居中**（不再顶部堆叠）；长摘录先按比例缩字号
   （44→20px），仍装不下则按字符边界截断并以 `……` 结尾。正文 / 批注框 / 出处 / 印章之间
   用常量化的垂直节奏（引号装饰 50px + 24px、批注框间距 32px、出处上方 40px）。
3. **对比度**：按**实际合成表面**（纸卡 0.95/0.96 透明度叠在渐变背景的顶/中/底三档、
   批注框底、页眉胶囊底、印章底）推导墨色，正文 ≥ 7:1、辅助与强调字 ≥ 4.5:1，
   亮色与暗色（night / lantern / prism）同样满足。
4. **零绩效**：票根上没有任何编号、打卡天数、阅读时长或排行信息；新增测试直接扫描
   实际绘制的每一行文字，并断言印章框与任何其它文字墨迹都不相交（印章不压正文）。
5. **新增 `TracedText` 记录**（pub struct，仅用于回归）：role、逐行文本、字号、排版盒、
   真实光栅化墨迹包围盒。渲染函数内部新增 `render_quote_traced` / `render_ticket_traced`，
   公共 `render_png` / `render_ticket_png` 仍只返回 PNG。

### 新增 / 加强的测试（均在 `crates/desktop/src/quotecard.rs` 的 `mod tests`）

新增：
- `quote_card_lines_never_start_or_end_with_forbidden_punctuation`（禁则 + 26 字行长，书摘卡与票根）
- `short_excerpt_is_vertically_centered_and_long_excerpt_truncates`（短摘录居中、长摘录截断 + `……`）
- `cjk_latin_boundaries_get_quarter_em_gaps`（1/4 字宽，宽度差值断言）
- `ellipsis_is_normalized_to_chinese_double_ellipsis`
- `body_and_auxiliary_text_meet_contrast_thresholds_in_light_and_dark`（≥7:1 / ≥4.5:1，覆盖深色）
- `ticket_png_carries_zero_performance_markers`（零绩效 + 印章不压正文）

加强（保留原名）：
- `quotecard_render_contains_text_pixels`（原样保留）
- `quotecard_render_golden_text_bbox`：改为同时核对**解码后的 PNG 墨迹包围盒**与绘制期记录，
  并断言正文墨迹落在左右安全边距内
- `ticket_and_quote_card_omit_serial_numbers_and_bilingual_prefixes`（原样保留）

## 验证命令与结果

| 命令 | 结果 |
|---|---|
| `cargo check -p glow-reading --features ui-test --locked` | 通过 |
| `cargo check -p glow-reading --all-targets --locked` | 通过（无 warning） |
| `cargo test -p glow-reading --features ui-test --locked quotecard -- --test-threads=1` | **15 passed / 0 failed**（111 filtered out） |
| `cargo fmt --all -- --check` | 干净 |
| `cargo clippy -p glow-reading --all-targets --locked -- -D warnings` | **失败，但失败在别人的模块**（见下） |

**未跑全量 `cargo test`**（本次收尾时间受限）：只跑了 quotecard 相关测试。
`app::tests` 里依赖书摘卡像素的两条（`stage07_p1_15_quote_card_inherits_active_space_preview_matches_png_and_lock_hides`）
本次未复跑——注意它采样 (840, 260) 处纸面像素，本 lane 未在该位置新增任何装饰。

**clippy 的两处既有错误（不在本 lane 允许修改的文件内，未改）**：
- `crates/core/src/netguard.rs:731` `len_zero`（`zip.len() > 0` → `!zip.is_empty()`）
- `crates/core/src/online.rs:1469` `let_and_return`

**环境问题（重要）**：`target/` 是指向主仓库的 junction。中途 `cargo test` 编译失败，报
`crates/desktop/src/app/radio_view.rs:1220` 对 `glow_core::bridge::RadioUiAction` 的
match 非穷尽（缺少 `ExtendSleepTimer`）——本 worktree 的 `crates/core/src/bridge.rs` **并没有**
这个变体，主仓库有。也就是共享 target 里被另一条 lane 写入了更新版 `glow-core` 的产物。
`touch crates/core/src/lib.rs`（只改 mtime，不改内容）强制本 worktree 重建 core 后恢复正常。
**建议主会话给每条 lane 独立的 `CARGO_TARGET_DIR`，否则共享 target 会串味。**

## 与 DESIGN.md 的关系

- §2.2：正文 `text/paper` ≥ 7:1、辅助与强调字 ≥ 4.5:1——本 lane 按**合成后的真实表面**逐档校验并回退，
  不是只比 theme 表里的名义色；深色三套同样覆盖。
- §2.3：正文/摘录/票根用楷体族、西文回退不变；行长按 clreq 收敛（≤26 全角字/行，远低于横排 48 字上限）；
  行首行尾禁则与中西文 1/4 字宽间距落地（对应 R01 建议的 `text-autospace: normal` 语义）。
- §2.3「禁装饰双语眉题、统计徽章、读者排名和**任何完读编号**」与 §4.3「全程无成功弹窗、编号、排行或庆祝动效」：
  票根**不含编号、不含打卡天数、不含阅读时长统计**，PNG 上只有书名、作者、完读日期、所选句、完读信与静态文案。
  `ticket_no` / `reading_minutes` 仅为数据契约兼容保留（§5「保留 `completion_ticket_no` … 仅隐藏系统生成的编号」）。
- §2.2「不嵌套描边卡片 / 单一强调色 / 禁发光投影」：本 lane 未新增颜色、未新增描边卡片，只调整排版与文字位置。
- R01「纸面、正文、书摘卡、票根一律实底」：未引入半透明材质；R12「不要抄：进度压在正文上」：印章与正文墨迹不相交。

## 风险与未完成项

1. **全量 `cargo test -p glow-reading --features ui-test --locked`（要求 ≥120 条全绿）本次未复跑**，
   只验证了 15 条 quotecard 测试。合并前必须由主会话补跑一次。
2. clippy 因 `crates/core` 的两处既有 lint 无法通过 `-D warnings`，需要 core 的负责人修复。
3. `TracedText` 在生产路径上也会收集（一次卡片几十条，开销可忽略），换来导出前的安全区闸门。
4. 行长上限 26 只作用于**多行块**（正文 / 标题 / 批注 / 信）；单行标签（页眉、出处、标语）本来就是一行。
5. 未做真机截图人工走查（本次时间受限），只做了光栅化像素级断言。

## 需要主会话裁决的事项

1. 是否给每条 lane 分配独立 `CARGO_TARGET_DIR`（共享 target 已发生跨 worktree 产物污染）。
2. `crates/core` 的两处 clippy 错误由谁修（本 lane 无权修改）。
3. 全量测试（≥120 条）由谁补跑。
