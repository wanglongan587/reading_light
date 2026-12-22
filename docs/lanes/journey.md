# Lane · journey —— 「旅程」阶段回顾页

> worktree：`pi-worktree-f99c1332-203c-4525-8ae6-e3380239c332-s0-0`
> 分支：`pi-subagents/journey-f99c133-cd4f-s0-t0`
> 状态：**代码完成、编译通过；桌面 ui-test 未执行、截图未产出**（原因见「验证证据」与「风险与未完成」）。

---

## 做了什么

### 1. 数据聚合 `crates/core/src/journey.rs`（新建）+ `crates/core/src/lib.rs`（+1 行 `pub mod journey;`）

纯函数、纯本机、零新增字段（只读 `State` 里的 `books` / `reading_sessions` / `highlights`，不联网、不写库）。

| 函数 / 类型 | 作用 | 状态 |
|---|---|---|
| `DensityTier::of(minutes)` | 当日分钟 → 四档（`Empty` 0 / `Light` 1–14 / `Steady` 15–45 / `Deep` >45） | 【已验证通过】 |
| `finished_spines(state, current)` | 书脊墙：只收**真实落库 `finished_at`** 的书，按读完日期**升序**；解析不出日期的书不进墙（不伪造读完日） | 【已验证通过】 |
| `spine_colors(source, current)` | 书脊配色：优先该书阅读时所在空间的强调色；对当前纸面 < 3:1 时回落到当前强调色；书名字色对填充恒 ≥ 4.5:1 | 【已验证通过】 |
| `source_space(state, book_id)` | 取该书最近一次会话的 `theme_id` → 内置九套 / 自定义空间 | 【已验证通过】 |
| `reading_river(state, today, months)` | 时间河流：从最早会话月（不早于「今天 −(months−1) 月」）到今天所在月，**逐日补齐**；当月只画到今天；无会话返回空 | 【已验证通过】 |
| `recent_sentences(state, limit)` | 最近 12 条真实划线（按划线日倒序）；要求文本非空 + `valid_cfi`；同书同文去重；**不做任何质量过滤** | 【已验证通过】 |
| `opening(state)` | 一句话开头：读者自己**最早**的一句（截断到 40 字 + `……`）；无划线退到中性句；零数据 `Empty` | 【已验证通过】 |
| `build_journey(state, today, months, current)` | 一次构建整页 `JourneySnapshot` | 【已验证通过】 |
| `has_reading_trace` / `clip_quote` | 零数据判定 / 统一省略号 | 【已验证通过】 |

### 2. 页面 `crates/desktop/src/app/journey.rs`（新建）

原生 GPUI 静态渲染（无 WebView / HTML / CSS / Shader / WebGL，页面自身不排任何帧 → 静止态 0 FPS）。单列、最大宽 1160、`px_7`、`overflow_y_scroll`（`journey_scroll`）。

| 段 | 渲染函数 | 数据来源 | 渲染方式 |
|---|---|---|---|
| ① 一句话开头 | `journey_opening` | `JourneyOpening::Sentence(读者原句)` / `Trace` | 一行正文角色（`editorial_font` 19px），文案 = 「这一程，是从这一句开始的：「{读者原句}」。」；**句子里只有读者自己的字** |
| ② 书脊墙 | `journey_spines` | `finished_spines` | `h_flex` 换行；每本书脊 36px 宽、高 96–150px、竖排书名（≤8 字，超出 `…`）、填充=空间强调色、字色=该空间纸色；**无本数、无序号、无评分** |
| ③ 时间河流 | `journey_river` | `reading_river` | 每自然月一行：左 96px 月份标签 + 逐日 8×20px 墨点（`journey_tier_color`：0 档最淡装饰底色，1–3 档按对比度自校验 ≥ 3:1）；**每天都有点，无空格子、无断签、无连续语义** |
| ④ 句子卡片墙 | `journey_sentences` | `recent_sentences`（≤12） | 300px 宽纸面卡片（原文 + 书名 · 划线日 + 「回原文」按钮）；整卡可点，按钮可聚焦（`cx.stop_propagation()` 防双发），统一走 `Action::OpenAt((book_id, cfi))` |
| ⑤ 写给明年 | `journey_next_year` | 本机文件 `<data>/journey-next-year.txt` | `Textarea`（≤200 字）+ 「收下」+ 「不再显示」；已存内容以纸面卡回显；**不设目标、不追问、不提醒** |

其他：`journey_tier_color`（墨色档位，1–3 档循环加浓直到对纸面 ≥ 3:1）、`save_journey_note`、`open_journey`、`return_from_journey`、`JourneyState`（会话级：滚动句柄、输入实体、来路页、来路滚动位置）。

### 3. 入口与返回

- **入口 A（已做）**：手账右上角「更多」→ 第二行新增 `journal-open-journey`（「阅读旅程」/ Reading Journey，`IconName::BookOpen`）。位置在 `mood_journal.rs::render_journal_more_menu` 的 `discovery_row` 末尾，**没有动第一行那两个带名称的线性图标**（DESIGN §3.3 的「仅两个」硬约束）。
- **入口 B（未做，需集成）**：`Ctrl+K` 条目表在 `modals.rs::filtered_palette_commands`（shelf-craft lane 在改，本 lane 不碰）。见「需要别人配合」。
- **返回**：`Esc`（`mod.rs::handle_escape` 顶部新增一支）与页内「返回」按钮都走 `return_from_journey`：按来路 `perform(Action::Page(origin))`，回到手账时 `mood_scroll.set_offset(保存的偏移)`。**从句子卡回原文后回到书页（既有行为），再回手账时滚动位置由句柄保持。**

### 4. 零绩效硬约束（实现层）

- 全页不出现本数排名 / 百分比 / 目标进度条 / 徽章 / 编号 / 连续天数 / 「你已经 N 天没读」式缺口呈现——**实现里没有任何计数变量参与渲染**；河流把 0 分钟日画成最淡一档而不是留洞。
- 断言机制：`journey.rs` 底部 `#[cfg(all(test, feature = "ui-test"))]` 的 `thread_local! RENDERED_JOURNEY_TEXT` 记录**真实渲染出去的每一段文字**（`journey_text` / `journey_copy` 是页面所有可见文字的唯一出口），测试用 `FORBIDDEN`（12 个词：连续 / 排名 / 徽章 / 编号 / 断签 / 超过 / 目标 / 进度 / `%` / `％` / 第 1 本 / streak）逐条否定。
- 手账上锁时（`journal_locked`）**不聚合、不查询、不渲染**任何阅读数据，只显示「手账已上锁」纸面（对齐 DESIGN §5「锁先于渲染和查询」）。

### 5. 导出 —— 【已放弃】

**本轮不做任何导出。** 两条硬理由：

1. R15 §S4-9 明确「**不做整页可分享的年度长图**；单张句子卡可另存，但不得含统计数字」；任务里「做一张可导出的长图」与该禁令直接冲突，按「任何与 DESIGN.md / 研究结论冲突的改动都不做」的纪律停手。
2. 单张句子卡另存需要改 `crates/desktop/src/quotecard.rs`（**不在本 lane 的文件清单内**），且 R15 记录 `desktop-ticket` lane 正在改它的版式，双改必冲突。

方案（留给集成阶段）：走 R13 §S3 的「划线分享卡多模板」路线，在 `quotecard.rs` 复用既有版式常量（安全边距 72、26 字行长、`……` 统一省略、对比度 7.0/4.5/3.0），**只导出单张句子卡**，卡片上不带任何统计数字；整页长图不做。

---

## 为什么

| 决定 | 依据 |
|---|---|
| 五段单列、零绩效数字 | R15 §S2 表 + §S4 不做清单 1–12 |
| 河流只画密度、每天都有点、不画断签 | R15 摘要 1 与 §B1（Silverman & Barasch：伤害来自**断裂的呈现**而非统计本身）→ 「不呈现断裂、不呈现归因」 |
| 开头句用读者自己的句子，不报任何数字 | 任务要求 + R15 §S2 ①「由读者的句子构成」；同时避开 §S4-4「不做 AI 生成的总结」 |
| 书脊墙只收 `finished_at` 落库的书、按日期排序 | R15 §A1（读完必须是硬判定）+ §S2 ②「不按数量排序、不显示本数」 |
| 句子墙**不做质量过滤** | R15 §A8：Readwise 官方承认按字符数过滤会系统性误伤中文短句 |
| 句子墙按时间倒序取最近 12 条 | 任务明确要求；R15 §S2 ④ 另给「按时间均匀抽样」为可选口径（差异见「规格增量」） |
| 锁态不查询不渲染 | DESIGN §5 + R15 §S2「手账锁先于渲染与查询」 |
| 页面 0 FPS、动效仅页面切换淡入（既有 ≤200ms） | R15 §S2 硬约束 + DESIGN §2.3 |
| 放弃导出 | R15 §S4-9 + 文件所有权 |

---

## 验证证据

| # | 命令 | 结果 | 状态 |
|---|---|---|---|
| 1 | `cargo test -p glow-core --all-features --locked journey` | `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 202 filtered out` | 【已验证通过】 |
| 2 | `cargo fmt --all` | 无改动残留（仅本 worktree） | 【已验证通过】 |
| 3 | `cargo check -p glow-reading --features ui-test --locked`（共享缓存 `E:/reading_light/target`） | `Finished dev profile … in 6m 55s`，**0 error** | 【已验证通过】 |
| 4 | `cargo check -p glow-reading --features ui-test --locked --tests` | `error[E0433]: cannot find journey in glow_core`（**非源码问题**：dev profile 同一命令刚通过，test 档拿到的 `glow_core` rmeta 来自并行 lane 的 worktree） | 【已放弃·环境】 |
| 5 | `cargo test -p glow-reading --features ui-test --locked journey` | 一次构建成功但 `running 0 tests`（同上：跑的是别的 worktree 的测试二进制）；后续重跑全部撞 #4 | 【已放弃·环境】 |
| 6 | 本地 `CARGO_TARGET_DIR=$PWD/target` 冷构建 | 27 分钟后 `磁盘空间不足 (os error 112)`，`rustc-LLVM ERROR: IO failure on output stream: no space on device`；**已 `rm -rf target` 归还空间** | 【已放弃·环境】 |

core 单测覆盖（`crates/core/src/journey.rs` 底部 `mod tests`，10 条全绿）：
`empty_state_reports_empty_opening_and_no_sections`（空数据）/ `sessions_without_any_finished_book_still_build_a_river_and_no_spines`（只有会话没有读完）/ `finished_books_are_ordered_by_finished_date_not_by_count`（读完排序 + 日期坏掉的书不进墙）/ `river_draws_every_day_so_gaps_never_read_as_broken_streaks`（16 个空日全部画出、断言无任何连续性字段）/ `density_tiers_follow_the_four_step_scale` / `river_never_starts_before_the_month_window` / `sentence_wall_keeps_the_twelve_most_recent_real_highlights` / `opening_is_built_from_the_readers_own_earliest_sentence` / `long_quotes_are_clipped_with_the_shared_ellipsis` / `spine_colors_keep_ink_readable_against_the_fill`（实测 ≥ 4.5:1 与 ≥ 3:1）。

桌面 ui-test（`crates/desktop/src/app/journey.rs` 底部 `mod journey_ui_tests`，5 条，**已写未跑**）：
`journey_page_opens_and_renders_all_five_sections`（五段 `debug_bounds` 全在 + 零绩效文本断言）/ `empty_journey_shows_a_blank_note_without_empty_charts` / `locked_journal_renders_no_reading_data_on_the_journey_page` / `escape_returns_to_the_journal_and_restores_the_scroll_position` / `keeping_a_line_for_next_year_writes_it_to_the_local_data_dir`。

**截图**：**未产出**。计划路径 `target/journey-shots/`（空数据态 + 有数据态）。阻塞原因同 #5/#6：没有可运行的桌面二进制（共享缓存串味、本地冷构建磁盘不足）。集成阶段在合并后的源码上重建后，按 `scripts/dev/capture-window.ps1 -Title 微光阅读 -Out target/journey-shots/<state>.png` 补拍即可。

---

## 规格增量（需要主会话裁决后写进 DESIGN.md）

1. **§3.3 手账「更多」第二行新增第 3 项「阅读旅程」**（现有：搜索与筛选 / 重逢明信片）。第一行仍严格两个带名称线性图标，未动。
2. **§8 能力表新增一项「阶段回顾 · 旅程页」**，完成条件：五段单列、0 FPS、零绩效词、锁态不查询、Esc 原路返回并恢复滚动。
3. **河流的坐标轴口径**：R15 §S2 ③ 写「横轴为日期（只标 12 个月份短名），纵轴为四档墨色」；本实现取**「一自然月一行、行内横轴为日、墨色为密度档」**（月份在纵轴）。理由：单行 365 格在 1160 宽下必须换行，换行后月份标签会错位；按月分行能保证「不留洞」且不出现星期语义。**请裁决是否接受该口径。**
4. **句子墙抽样口径**：任务要求「最近 12 条」，R15 §S2 ④ 写「按时间均匀抽样，不按数量最多」。本实现按任务取最近 12 条（时间倒序）。若主会话要 R15 口径，只需替换 `recent_sentences` 的排序/抽样。
5. **开头句不报数字**：R15 §S2 ① 的示例是「这一年，你停在这 37 句话上。」（含计数）。本实现改为**零数字**（「这一程，是从这一句开始的：「读者原句」。」），以满足「零绩效」的更严口径。
6. **「写给明年」的落库位置**：R15 §S2 ⑤ 写「存手账」；本实现存本机数据目录文件 `journey-next-year.txt`（不进 `state.json`、不参与同步）。理由：新增 `JournalEntry.kind` 会改变手账时间线的渲染分支，而 `mood_journal.rs` 的渲染分支不在本 lane 的授权改动范围（只允许「加入口」）。**建议集成阶段迁到手账条目。**
7. **书脊配色**：R15 §S2 ② 写「颜色取该书阅读时的空间 accent」；本实现加了一条回落规则——该 accent 对**当前**纸面 < 3:1 时回落当前 accent（否则在换空间后书脊会不可辨）。请裁决是否写入规格。

---

## 风险与未完成

### 【已实现未验证】

1. 桌面 ui-test 5 条**从未执行**（环境阻塞）。其中「五段都渲染」「零绩效文本断言」「Esc 恢复滚动」都还没有真跑证据。
2. 页面**从未在真实窗口里渲染过**——版式（书脊竖排字高、河流格宽、卡片 300px 在窄窗的换行）都是按数值推算的，没有眼验。
3. `mood_journal.rs` 的入口按钮与 `mod.rs` 的 7 处小改动**只在 `cargo check` 层面验证**，没有跑 `app::tests` 的既有回归（13k 行，多 lane 共享，未跑）。

### 最弱的三个地方（自己挑刺）

1. **书脊墙的竖排书名是我自己用 `v_flex` 逐字堆的**——没有 `writing-mode`，字距/行高靠 15px 硬估，8 个字以上截断成 7 字 + `…`；长书名（外文）会变成一列单个字母，实际观感很可能别扭。**这是全页最可能需要重做的一块。**
2. **句子卡片固定 300px 宽 + `flex_wrap`**：窗口窄于约 700px 时会横向裁切（DESIGN 要求 1024×720 与更窄分屏都要可达）。未做窄窗适配。
3. **河流 0 档（当天没读）用的是 10% 墨色，对纸面约 1.3:1，低于 DESIGN 的图形 3:1 门槛**——我的立场是「它不承载数据、只表达『这一天存在过』，属于装饰」，但这需要评审确认；若判定为必要图形，就必须把 0 档也提到 3:1（会明显变深，河流的疏密感会变弱）。

### 其他未完成

- `Ctrl+K`「阅读旅程」条目未加（`modals.rs` 不归本 lane）。
- 「写给明年」的「不再显示」是**本次进入有效**（`open_journey` 每次重置），不是持久关闭——用户下次进页面还会看到。若要持久关闭需落库字段（会动 `State` / 契约，不在本 lane 范围）。
- 导出：见上，【已放弃】。
- 截图：见上，未产出。

---

## 需要别人配合

1. **`modals.rs`（shelf-craft / 集成阶段）** —— 在 `filtered_palette_commands` 的 `entries` 里新增一条（位置建议紧跟「手账 · 打开呼吸室与此刻心情」）：

   ```rust
   PaletteItem {
       zh_title: "手账 · 阅读旅程",
       en_title: "Journal · Reading Journey",
       zh_desc: "回望读过的时间、读完的书与停下的句子",
       en_desc: "Look back at time read, finished books, and lines you stopped at",
       keywords: "journey look back review recap 回望 旅程",
       icon: IconName::BookOpen,
       action: Action::OpenJourney,
   },
   ```

   `Action::OpenJourney` 已在 `mod.rs` 的 `Action` 枚举中声明，在 `features.rs::perform_feature` 中处理（`self.open_journey(window, cx)`）。

2. **`mod.rs` 的改动比任务预估的多**（任务写「三处小改动」，实际 7 处，均为编译必需或返回语义必需）：
   `mod journey;` / `Page::Journey` / `Action::OpenJourney` / 结构体字段 `journey: journey::JourneyState` + 构造 / `render` 的 `Page::Journey => self.journey(cx)` / `return_from_radio` 的穷尽分支（`Page::Journey => self.page = Page::Shelf`）/ `handle_escape` 顶部一支。**合并时注意与其它 lane 在 `mod.rs` 的冲突。**

3. **集成阶段请在合并后的源码上重跑**：
   `cargo check -p glow-reading --features ui-test --locked --tests` 与 `cargo test -p glow-reading --features ui-test --locked journey_ui`（**不要用共享 `E:/reading_light/target` 跑多 worktree 的同一 package**——本次实测会拿到别的 worktree 的 `glow_core` rmeta / 测试二进制，表现为「找不到 `glow_core::journey`」或「running 0 tests」）。

4. **磁盘**：本次本地冷构建把 E: 写到 96%（5.4G 可用）。请提醒各 lane 不要再各开 `CARGO_TARGET_DIR=<worktree>/target`。

5. **截图与眼验**：重建后补拍 `target/journey-shots/`（空数据 / 有数据两态），并重点看「最弱的三个地方」。

6. **裁决项**：见「规格增量」1–7，尤其是 3（河流坐标轴口径）、5（开头句是否允许计数）、6（写给明年是否迁到手账条目）。
