# lane/quotecard · 书摘卡模板与长图（第三轮）

> 状态：**代码已落地但从未执行过渲染**。本 lane 在超时前只完成实现，**测试、样张、对比度复算全部未做**。
> 下面每项都标了【已验证通过】/【已实现未验证】/【已放弃】，未验证项不得当作能力项验收。

## 做了什么

### 1. 三套新模板 + 长图的导出 API（`crates/desktop/src/quotecard.rs`）

| 项 | 锚点 | 状态 |
|---|---|---|
| `QuoteCardTemplate { Classic, PaperSlip, Postcard, Nightfall }` + `ALL` + `label_for(en)` | `quotecard.rs:2616` | 【已实现未验证】 |
| `render_template_png(card, template)` / `save_template_png(card, template, path)` | `quotecard.rs:2696` / `:2705` | 【已实现未验证】 |
| `QuoteLongImageDraft { book_title, author, highlights, style, inherited_palette, english }` | `quotecard.rs:2661` | 【已实现未验证】 |
| `render_long_png` / `save_long_png` | `quotecard.rs:2716` / `:2725` | 【已实现未验证】 |
| `TemplateLayout { width, height }`（真实画布尺寸，供调用方与测试核对） | `quotecard.rs:2653` | 【已实现未验证】 |
| 三个模板渲染器 `render_slip_traced` / `render_postcard_traced` / `render_nightfall_traced` | `:3058` / `:3210` / `:3401` | 【已实现未验证】 |
| 长图渲染器 `render_long_traced` | `:3577` | 【已实现未验证】 |
| 共用版式件 `paint_paper_card`（阴影+纸面+边线）、`draw_header_pill`、`draw_quote_group`（引号装饰+正文+批注，整组垂直居中）、`draw_attribution`、`draw_brand`、`template_body_style` / `template_note_style` | `:2756` / `:2831` 等 | 【已实现未验证】 |
| Canvas 新图元 `fill_circle`（打孔）、`stroke_circle`（邮戳双圈）、`stroke_wave`（销票波浪线） | `:521` / `:539` / `:567` | 【已实现未验证】 |
| 版式闸门参数化 `ensure_safe_area_in(trace, label, width, height, margin)`；既有 `ensure_safe_area` 保持 960 宽原口径不变 | `:1344` | 【已实现未验证】 |

**版式参数（写死在常量与几何函数里，均为设计取值，未经实拍校验）**

| 模板 | 画布 | 纸面 / 分区 | 字号与行长 | 垂直节奏 |
|---|---|---|---|---|
| 纸签 `PaperSlip` | 1080×1920（9:16） | 纸签 `BoxRect(200,170,680,1580)`；打孔圆心 (540,268) r=26；书签带宽 46，从画布上缘画到打孔处（画在纸签之下、从孔里透出）；内框细线内缩 16 | 正文 KaiTi 链 32→20px，版心 560px（约 17 全角字/行，≤26 上限）；批注 21→17px | 页眉胶囊 y=298；正文区 390→(attr_y−40)；出处 y=1554；页脚印章+品牌 y=1632 |
| 明信片 `Postcard` | 1350×1080（横版 5:4） | 卡 `BoxRect(70,70,1210,940)`；分栏线 x=760；左留言区 pad_x=138、版心 566；右栏 x=816 宽 396：邮票位 `BoxRect(1062,134,150,184)`（双层描边，无面值/图案）、邮戳圆心 (1032,226) 双圈 r=58/42 + 4 条波浪线、4 条地址线 y=470/548/626/704 | 同上（版心 566 → 约 17 全角字/行） | 页眉胶囊 y=126；正文区 210→840；出处 y=880；右下页脚 y=894 |
| 夜色 `Nightfall` | 1080×1350（4:5） | 卡 `BoxRect(70,70,940,1210)`；暖光边 = 3 层由实到虚的描边（卡沿 2.5px@0.92、外扩 7px@0.42、外扩 14px@0.20）+ 上下两道渐变光带；背景光晕 0.04（≤4%） | 正文版心 804px（32px → 约 25 全角字/行，≤26 上限） | 页眉胶囊 y=126；正文区 220→1056；出处 y=1096；分隔线 y=1142；页脚 y=1172 |
| 长图 | 宽固定 1080，高度随条数 | 卡 `x=90 w=900`，内边距 56（版心 788）；页眉=书名+作者；页脚=印章+「微光阅读」 | 书名 44→28px；作者 22→18px；正文 30→20px，单条正文盒高上限 520px | 外边距 96；页眉→卡片 56；卡间留白 48；卡片→页脚 56；卡片最小高 200 |

- 长图硬约束：有效划线 **3–8 条**，超出或不足直接 `Err`（`quotecard.rs:3593` 的 `ensure!`），不做静默截断。
- 三个模板与长图都走同一套既有排版引擎（`fit_block` 缩字号→截断为 `……`、`wrap_paragraph` 禁则与 26 全角字上限、中西文 1/4 字宽间隙），并复用 `resolve_inks` / `contrast_safe` 按**合成后表面**推导墨色。

### 2. 零绩效（代码级检查，【已验证通过】仅限静态检查）

- 新增生产段（`quotecard.rs:2550–3797`）内**没有任何含数字的字符串字面量**（`grep -oE '"[^"]*"' | grep -E '[0-9]'` 输出为空）。
- 模板自绘文案只有：`{空间名} · 书摘`、`读时批注 / Reader Note`、`微光阅读 / Glow Reading`、`一盏灯，一本书 · 把触动留给时间`、`微 / G`、模板名（信笺/纸签/明信片/夜色，仅供选择器 UI，不上卡）。
- 邮戳只有双圈 + 4 条波浪线，**不写日期、编号、面值**；邮票位只有描边，无图案无面值；地址线为空线，不含任何地址数据。
- 长图不画条数、序号、进度、时长、排名；卡片左侧只有一道 accent 竖线。
- 唯一带数字的文案是导出失败时的 `anyhow` 报错（`长图需要 {MIN}–{MAX} 条划线`），不会出现在任何图片上。

### 3. 字体：已内嵌 / 未内嵌两条回退（【已实现未验证】）

- 新增正文字族角色 `BODY_FONT_ROLE = "GlowBody"`（`:2242`），候选链顺序：`LXGW WenKai` → `LXGW WenKai GB` → `霞鹜文楷` → `Source Han Serif SC/CN` → 既有 KaiTi 链（KaiTi / STKaiti / Kaiti SC / Songti SC / STZhongsong / Noto Serif CJK SC / …）→ `Family::Serif`。
- `resolve_font_family` 改为 `font_candidates`（`:2247`）+ `first_available`（`:2314`，可用性由闭包判定），因此「typo lane 内嵌了霞鹜文楷」与「系统只有 KaiTi」两种情况走同一条解析路径，不会假设某个字族一定存在。
- 既有模板（Classic / 票根）**未改动**字族链，行为不变。

### 4. 收尾卫生（【已验证通过】）

- 新增 API 在 bin 目标里全是 dead_code（UI 未接线），逐项加了 `#[allow(dead_code)]` 并在段首写明原因；接线后可整体移除。
- `SAFE_MARGIN_Y` 因闸门参数化后不再被生产代码引用，保留常量并加 `allow(dead_code)` + 注释。

## 为什么

- R13 发现 3/4 与 S3：划线产品的付费点被一手验证在「卡片模板 + 长图 + 保留出处」（Readmate ¥18 买断含全部分享卡片模板与长图）；R13 建议「扩 `quotecard.rs` 是投入产出比最高的一件事」。
- R13 S3 规格表：模板 4–6 套、尺寸 1080×1350 / 1080×1920 / 1080×1080、长图宽度固定 1080、单卡引用 ≤300 字、字体沿用 §2.3。
- R17 §5「字体作为视觉资产」：封面/题签只用 DESIGN §2.3 的两套角色，不得引入第三套展示字体；R17 表格第 8 行确认既有 `quotecard.rs` 已实现出版级版式纪律（安全边距、≤26 全角字、禁则、印章对比度），新模板沿用同一套纪律。
- DESIGN §2.2（正文 ≥7:1、辅助 ≥4.5:1、必要图形 ≥3:1、禁硬编码单主题色/纯黑底/发光投影）、§2.3（两套字体角色、禁装饰双语眉题、禁编号与排名）；DESIGN_REVIEW R-03 / R-04 / R-08。

## 验证证据

**唯一真正跑过的命令（收尾自检）**

```bash
export CARGO_TARGET_DIR=E:/reading_light/target
touch crates/core/src/lib.rs crates/desktop/src/quotecard.rs   # 强制重编，规避共享缓存串味
cargo check -p glow-reading --features ui-test --locked
```

真实输出摘要（完整日志 `/tmp/selfcheck2.txt`）：

```
    Checking glow-core v2.1.0 (E:\worktrees\reading_light\pi-worktree-dbf05ba4-...\crates\core)
    Checking glow-reading v2.1.0 (E:\worktrees\reading_light\pi-worktree-dbf05ba4-...\crates\desktop)
warning: `glow-reading` (bin "glow-reading") generated 1 warning      # app/theme_meta.rs:443，非本 lane 文件
    Finished `dev` profile [unoptimized] target(s) in 4m 12s
# grep -c "^error" → 0 ；grep -c "quotecard.rs" → 0（本 lane 零警告）
```

`cargo fmt --all` 已执行（仅 `crates/desktop/src/quotecard.rs` 有改动）。

**没有做的（全部为 0 次）**

- 【已放弃】单测：任务要求的三模板 + 长图（尺寸 / 文本不溢出 / 对比度）测试**未写**。
- 【已放弃】PNG 样张：`target/quotecard-shots/` **不存在**，本 lane 从未调用过任何渲染函数，未用 `read` 看过任何图片。
- 【已放弃】对比度复算：新模板的正文 ≥7:1 / 辅助 ≥4.5:1 / 装饰图形 ≥3:1 **没有实算数字**；代码只复用了既有 `resolve_inks` + `contrast_safe`（按合成表面推导），深色「夜色」尤其未复算。
- 【已放弃】Playwright / 原生窗口截图：本 lane 未触碰 `web/`，无需跑。

## 规格增量（需主会话裁决）

1. **明信片画布 1350×1080**：R13 S3 只列了 1080×1350（4:5）、1080×1920（9:16）、1080×1080，没有横版尺寸；本实现把 4:5 转 90° 当作横版。纸签 1080×1920、夜色 1080×1350 直接取自 R13 S3。
2. **夜色模板的调色板规则**（`nightfall_palette`，`quotecard.rs:2685`）：草稿空间为暗色时沿用其令牌；**亮色空间改用「雨夜灯笼巷」空间令牌**（现有九套空间之一，暗色纸 + 暖琥珀 accent）。理由：DESIGN §2.2 禁止硬编码单主题色与第二强调色，而「暖光边」需要一个暖色 accent；R-03 要求每套主题只有一个功能强调色。若主会话希望固定暖琥珀（如复用 §6.2 灯琥珀 `color.radio.lamp-amber`，该令牌目前注明只用于 WebView 电台页），需先在 DESIGN 增补其用途。
3. **长图条数硬约束 3–8**：<3 或 >8 直接返回 `Err`，不做静默截断；是否放宽需裁决。
4. **长图页脚**只有印章 + 「微光阅读」字样，不带标语（按任务要求）；单卡模板页脚仍带标语。
5. **单卡引用上限 300 字**（R13 S3），但超长仍是「缩字号后截断为 `……`」（沿用既有 `fit_block`）；R13 S3 建议的「超出续页、不做省略号截断」**未实现**。
6. **`SAFE_MARGIN_Y`** 在闸门参数化后不再被生产代码引用（保留常量 + `allow(dead_code)`）。

## 风险与未完成

- **全部渲染路径从未执行**：可能存在运行时 panic、布局溢出、文字被单行省略号吃掉、几何互相遮挡等问题，**在补测试与样张前不应视为可用能力**。
- **对比度未复算**：新模板（尤其深色夜色）没有任何实算或实拍数字；`contrast_safe` 只能保证推导出的墨色达标，前提是合成表面列表正确——夜色模板的表面列表未做独立核对。
- **无测试、无样张**：任务第 6 项完全未完成。
- **UI 未接线**：`app/actions.rs` / `app/features.rs` 仍只调用既有 `save_png` / `save_ticket_png`；新模板与长图在界面上**不可达**。
- **共享 `CARGO_TARGET_DIR` 跨 worktree 污染**（已遇到一次）：我的 worktree 编译时 rustc 报 `BridgeEvent::TtsControl` 未覆盖、`BridgeCommand::TtsHighlight` 缺 `hint/index/rate` 字段，而我的 worktree 与主工作区的 `bridge.rs` 都没有这些定义；`touch crates/core/src/lib.rs` 后恢复正常。后续 lane 验证前建议先 touch core，或改用私有 target 目录。
- 死代码 `#[allow(dead_code)]` 较多（新增段 42 处 + `SAFE_MARGIN_Y` 1 处），接线后需清理，否则会掩盖后续真正的死代码。

## 需要别人配合

1. **UI 接线**（`crates/desktop/src/app/actions.rs` / `features.rs`，非本 lane 文件）：模板选择入口（调用 `quotecard::render_template_png` / `save_template_png`）与长图导出入口（`render_long_png` / `save_long_png`）；接线后移除本 lane 的 `#[allow(dead_code)]`。
2. **补测试与样张**（本 lane 的 `quotecard.rs` 底部 `#[cfg(test)] mod tests`）：三模板 + 长图的尺寸、文本不溢出、对比度达标、零绩效回归；并把每个模板与长图的真实 PNG 落到 `target/quotecard-shots/` 后用 `read` 看过。
3. **裁决上节「规格增量」1–6 条**，尤其夜色模板的调色板规则与明信片横版尺寸。
