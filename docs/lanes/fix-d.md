# Lane · fix-d（书摘卡与完读票根的视觉评审修复）

只改了 `crates/desktop/src/quotecard.rs`（单测写在同一文件内）。公共 API 未变：
`render_png` / `save_png` / `render_ticket_png` / `save_ticket_png` 与
`QuoteCardDraft` / `CompletionTicketDraft` / `QuoteCardPalette` / `QuoteCardStyle` 的签名与字段全部保持原样。

## 做了什么（逐条对应评审编号）

1. **M6 页眉胶囊固定 300px → 按实测文字宽度取值**
   - 新增 `PILL_TEXT_INSET = 34` / `PILL_TRAILING_PAD = 24` / `PILL_HEIGHT = 36`；
     胶囊宽 = `measure_text_width(header, 19|18px).ceil() + 34 + 24`，不再是写死的 300px（书摘卡）/ 216px（票根）。
   - 页眉文字的排版盒宽度同步改成实测宽度，因此单行不会被截断。
   - 票根改成与书摘卡**同款**（补上 8px 装饰圆点、文字左缩进 34px），两处共用同一组常量。
   - 断言（渲染级）：`header_pill_width_follows_measured_text_width` —— 从解码后的 PNG 里扫描胶囊中线，
     断言胶囊右缘 = `pad_x + 实测宽度 + 58`（±2px），且文字墨迹右侧空档 ≤ 右留白 24px。

2. **M7 票根书名标题渲染成无衬线粗体 → 改 400 字重**
   - `ticket_title` 的 `weight: 700` → `400`（KaiTi 48px 本身已足够有分量）。
   - `TracedText` 新增 `font_family`（`resolve_font_family` 解析后的**实际**字族）与 `weight`（实际字重）。
   - 断言：`ticket_title_shares_font_family_with_quote_and_stays_regular_weight` —— 标题与同卡引文（`ticket_highlight`）
     字族完全一致、标题字重 ≤ 500、字号仍为 48px 且真实落墨。

3. **M8 印章用了 §2.2 的 Danger 令牌色且硬编码 → 走 `palette.accent_hex`（主会话裁决方案）**
   - 删掉 `0xb43d2c` 硬编码；印章填色 = `contrast_safe(palette.accent_hex, 纸面合成表面, 3.0)`，
     印章内框与印文统一用 `contrast_safe(palette.paper_hex, 印章表面, 4.5)` 推导，**不新增令牌、不写死色值**。
   - 形状与篆刻感保留（102×102 圆角方印 + 88×88 内框 + 「完读」/「FIN」印文）。
   - 断言：`ticket_seal_fill_derives_from_palette_accent_and_meets_graphical_contrast` —— 九套空间逐一**实拍**
     印章内框像素与印章左侧纸面像素，断言对比度 ≥ 3:1，且实拍色与 accent 推导色一致（≤6 色阶）；
     另加源码闸门：生产代码里不得再出现 `0xb43d2c`。

4. **M9 票根日期重复 + 底部内边距失衡**
   - 删掉 `ticket_meta` 里的「完读于 {date} / Finished {date}」，`ticket_meta` 只剩作者；右上角日期保留。
   - 撕线改为 `tear_y = max(content_bottom + 48, cy + 300).min(tear_y_max)`（`content_bottom` = 完读信下沿），
     票根高度随内容收缩：`card_bottom = tear_y + 150（票根区）+ 66（底部内边距）`，画布高度 = `card_bottom + 92`（与顶部外边距对称）。
   - 断言：`ticket_date_appears_once_and_bottom_padding_is_balanced` —— 全部 traced 行里日期只出现 1 次；
     撕线 = 信下沿 + 48；印章下沿到卡片下缘恒为 66px；画布高度 = 卡片下缘 + 92 且 ≤ 1240。

5. **A1 短摘录两段 215px 空洞 → 短摘录用 960 画布**
   - 新增 `SHORT_HEIGHT = 960` / `SHORT_EXCERPT_MAX_LINES = 3`：先用短画布的可用高度试排正文，
     行数 ≤ 3 就用 960 画布，否则用 1240。全部垂直节奏由 `quote_geometry(height)` 推导，长短画布共用同一套比例。
   - 断言：`short_excerpt_shrinks_canvas_and_removes_blank_bands` —— 短摘录画布 = 960，
     按评审口径量的两段空白带（页眉下沿→引号装饰、批注框下沿→出处）各 < 160px、合计 < 画布 25%；
     长摘录仍用满 1240 画布。

6. **A2 正文行长只有 18–19 字 → 32px 起始字号 + 行长上限成为真约束**
   - 正文起始字号从 `44/36/30/26` 阶梯改为常量 `BODY_MAX_FONT_PX = 32`（DESIGN §2.3 正文 16–32px 区间上限），
     装不下时仍由 `fit_block` 逐级收到 `BODY_MIN_FONT_PX = 20`。672px 版心 → 21 个全角字/行。
   - 新增 `line_measure_px(box_w, px) = min(box_w, MAX_CJK_CHARS_PER_LINE * px)`，
     断行与缩字号都只认这个宽度，让 `MAX_CJK_CHARS_PER_LINE` 成为具名、可断言的断行约束。
   - 断言：`body_line_length_is_21_chars_and_the_cap_is_a_real_break_constraint` —— 真实渲染的正文最宽行 21–22 个全角字；
     版心放宽到 4000px 时 80 字仍被 26 字上限切成 ≥4 行（证明上限是真约束而不是事后断言）。

## 卡死用例的根因与修法（重要）

- **现象**：`quotecard -- --test-threads=1` 在 `header_pill_width_follows_measured_text_width` 处挂住 8 分钟以上（CPU 1.56s，内存 15MB，几乎不动）。
- **根因**：不是排版死循环，而是**自死锁**。该用例开头 `let mut fs = font_system();` 持有
  `shared_font_system()` 的 `std::sync::Mutex<FontSystem>`（不可重入），随后调用 `quote_render()`，
  后者内部再次 `shared_font_system().lock()` → 同一线程二次加锁，Windows 上直接死锁。
- **修法**：测量与渲染分段加锁——先在一个作用域里用 guard 量完文字宽度，`drop(fs)` 之后再渲染；
  并在用例里写了注释说明这条锁约束。修后该用例 0.5s 内完成。
- **附带加固（按主会话要求）**：所有「拟合 / 断行 / 缩字号 / 截断」循环改成**显式有界 `for`**：
  - `BREAK_SEARCH_STEPS = 64`：三处二分搜索（单行截断、多行截断、断点搜索）；
  - `FIT_SHRINK_STEPS = 64`：`fit_block` 的缩字号循环（原为无界 `loop`），并在循环后重算一次最终断行；
  - `wrap_paragraph` 外层 `while start < n` → `for _ in 0..n.max(1)`，并加**不前进即收尾**的保护
    （`let end = if end > start { end } else { n };`），内层逐字扫描同样改成 `for _ in 0..n`。
  - 现在文件里没有无界 `while` / `loop`（仅 `while start < n && chars[start].is_whitespace()` 这种每次必前进的跳空白）。

## 验证命令与结果

```
cargo test -p glow-reading --features ui-test --locked quotecard -- --test-threads=1
→ 21 passed / 0 failed（既有 15 条 + 新增 6 条），44.28s
cargo fmt --all -- --check        → clean
cargo clippy -p glow-reading --all-targets --locked -- -D warnings → clean（无本 lane 引入的警告）
```

**注意（共享 target 的坑，已踩过一次）**：`E:/wt/fix-d/target` 是指向 `E:/reading_light/target` 的 junction，
同名 `glow_reading-99c2e97cd5666494.exe` 会被其它 lane 覆盖，`cargo test --list` 可能列到**别的 worktree 的用例**
（我一度看到只有 15 条）。可靠做法：`touch crates/desktop/src/quotecard.rs` → `cargo test --no-run` →
把 exe 拷到临时目录直接运行，能稳定看到本源码的 21 条。

## 与 DESIGN.md 的关系

- §2.2 对比度：印章属「必要图形」，按 ≥3:1 验（新增 `GRAPHIC_CONTRAST_MIN = 3.0`）；
  正文 ≥7:1、辅助/强调字 ≥4.5:1 的既有闸门未放松，印章色改走 accent 后九套空间全部过线。
- §2.2「语义色与墨色只表达状态或书摘分类」：印章不再借用 Danger 令牌色。
- §2.3 正文 16–32px：正文起始字号取区间上限 32px（原 44/36px 超出该区间）。
- §5 反 AI-slop「徽章/胶囊」：页眉胶囊从固定宽空胶囊改成按内容取宽；票根仍零编号、零统计、零徽章。

## 风险与未完成项

1. **画布高度变成可变（960 / 1240；票根随内容收缩）**，而 `crates/desktop/src/app/modals.rs:871-872` 的文案仍写
   「导出为 960×1240 高清 PNG 图片」。该文件不在本 lane 允许修改范围内，**文案需主会话另派 lane 修**（建议改成「最高 960×1240」）。
2. **A2 的两个要求在 672px 版心下互斥**：26 字/行需要 25px 字号，21–22 字/行需要 32px 字号。
   我按「32px → 21 字/行」实现（视觉目标），并让 `MAX_CJK_CHARS_PER_LINE` 成为具名断行约束 + 独立单测证明它在宽版心下真的会截断；
   但在当前版心下它不 binding。若要让常量成为硬约束，需要把常量降到 21 或把版心加宽到 832px —— **请裁决**。
3. 票根印章从朱砂红改为 accent 后，「朱砂印」的文化意象变成与整卡同色系（评审 M8 已裁决，形状与篆刻感保留）。
4. 票根页眉补了 8px 装饰圆点（为与书摘卡同款、复用同一组胶囊常量）；若不希望票根出现圆点，需要另定一组内边距常量。
5. 未做真机/多语言截图复核；`GLOW_DUMP_*` 环境变量仍可用于导出 PNG 人工复核。

## 需要主会话裁决的事项

1. modals.rs 的「960×1240」文案是否改成「最高 960×1240」（本 lane 无权改）。
2. A2 中 `MAX_CJK_CHARS_PER_LINE` 是否要从 26 降到 21 以成为 binding 约束（会改变代码注释里的规格口径）。
3. 票根页眉是否保留新加的 8px 圆点。
