# Lane · native-ui（第五轮，从被超时停止的 worktree 恢复）

提交 `5f893dd`（`feat: lane/native-ui`）。改动 9 个文件：`crates/desktop/src/app/{shelf.rs,mood_journal.rs,sidebar.rs,themes_view.rs,mod.rs,actions.rs,theme_meta.rs}` 与 `crates/core/src/{journey.rs,model.rs}`（合计 +1783 / −381）。**没有改 `crates/core/src/bridge.rs`、`web/src/**`、`design/tokens/**` 与任何着色器。** 该 lane 在提交前被工作流超时杀死，代码由主会话从 worktree 恢复并合并进 `main`；lane 自己没有写过报告，也没有跑完自测。行号均为当前 `main` 工作区的真实行号（用 `git show 5f893dd` 逐条核对）。

## 做了什么

1. **书房元信息与视觉债**（评审 §1 建议 1 / 3）
   - `shelf.rs:514` `meta_separator()`：书列元信息统一用间隔号「·」（`--muted-ink`），替换原来的「空格 + 标签」两套体系。
   - 标签由强调色改为 `--muted-ink`（强调色留给同屏唯一主操作「接着读」）；来源徽标与同名标签去重（`tag.trim() == source.name` 时跳过该标签）；徽标加 `max_w(px(320.))` + `text_ellipsis`，不再做胶囊。
   - 「0%」由 `min_w(38).text_center()` 改为 `ml(px(4.)).w(px(38.))`，对齐封面本体左缘。
2. **封面容差带与书脊压暗带**（R05 摘要 1 / 2）
   - `shelf.rs:4564` `COVER_ASPECT_TOLERANCE = 0.15`、`4573` `cover_needs_contain()`（与框比例差 > 0.15 才改 `Contain`，读不出尺寸时保持 `Cover`）、`4697` `cover_image()`（contain 时加该书主题封面色作上下留边，不加模糊背景）。
   - `shelf.rs:4568` `cover_spine_width()` = `max(2px, 0.063 × 封面宽)`（38px → 2.394px，40px → 2.52px），取代固定 3px；`cover_craft()` 新增 `cover_width` 参数。
   - `shelf.rs:4588` `read_image_size()` 只读文件头（PNG / GIF / BMP / WebP VP8·VP8L·VP8X / JPEG SOF），`4660` `cover_natural_size()` 按路径 thread_local 缓存。
3. **首启找书**（R26 摘要 1 / §A2）
   - `shelf.rs:1972` `find_books_button()` 抽出为闭包，常规工具条与首启工具条共用；`shelf.rs:1990` `first_run_find_books_bar()` 在 `show_demo_card && first_run && !is_searching` 分支（`shelf.rs:2081`）挂载，读者不必先点掉隐私便签就能找书。
   - 「载入公版示例」由按钮降为示范卡内的文字链接（`shelf.rs:1288`，`role(Role::Button)` + `aria_label` + `min_h(32px)` + 下划线），腾出 1 项给「找书」；`load_sample_classics()` 不再发成功通知。
4. **侧栏几何与深夜电台入口**（DESIGN §1.2 v2.6；评审 §5 建议 3 / 4）
   - `sidebar.rs:139–144` 内边距 `px_2p5 → px_3`、组间距 `gap_1p5 → gap_3`（12px / 12px），宽度仍 184px。
   - `sidebar.rs:362` `sidebar_icon_slot()`：40×40 固定图标槽，三轴导航行（`theme_meta.rs:1242` 行高 38 → 36）与底部三行共用。
   - `sidebar.rs:186` / `251` / `304` 底部三行统一为同一种 36px 裸行；「深夜电台」由 26px 无文字图标改为带文字入口，并拿到独立焦点 `radio_trigger_focus`（`mod.rs:1275` / `2084`）。
5. **手账文案、占位符与提示去重**（R12 摘要 1；评审 §6 建议 3 / 4 / 5）
   - `mood_journal.rs:269` `writer_privacy_note()`（只保留「只保存在本机，不上传。」）+ `277` `writer_pace_note()`（「建议一次写满 15 分钟，至少写三次。」，**不带研究主张**）；写法建议单独成行，且只在 `state.journal` 里还没有 `kind == "mood"` 条目时出现，之后收起。
   - 占位符改为自绘层（`mood_journal.rs:2620–2635`，`ui_font` 15px + `--muted-ink`、绝对定位在透明底输入框下层），文案「写下随笔后可以保存」（去掉「（选填）」）；内建占位符在 `mod.rs` 两处置空。
   - 空态文案「在左侧写下随笔」→「在这里写下随笔」。
   - 提示去重：新增 seen 文件 + 「换一个」（`mood_journal.rs:1253` `cycle_journal_prompt()`）。
6. **成功 Toast 清零**（AGENTS §1.4；R26 摘要 5）— 去掉 5 处：载入公版示例（`shelf.rs`）、撤销与重试删除（`mood_journal.rs:3137` / `3160`）、呼吸开始与结束（`actions.rs:1932`、`mood_journal.rs:1295` / `1308`）。错误通道 `set_error` 保留。
7. **指标三开关 + 节气窗景开关**（R01 摘要 1「Advanced reading metrics 三个开关」；DESIGN §3.6 v2.6）
   - `themes_view.rs:1072` `settings_metrics_card()`：偏好设置 → 阅读空间新增四项开关（周快照 / 字数 / 阅读速度 / 节气窗景），每项单独可关。
   - `mood_journal.rs:729` `MetricVisibility`；`reading_log_metrics()` / `reading_log_summary_line()` 按开关省略字数与速度；`mood_journal.rs:736` `reading_log_off_note()` 给「这一项已关闭」中性说明（不留空白）；周快照关闭时不查月历、不渲染日格（`mood_journal.rs:1538–1556`、`1666–1690`）。
   - 动作：`actions.rs:3021` `ToggleReadingMetric` / `3036` `ToggleSeasonalWindowScene`，都 `self.save()`。
8. **节气窗景**（R13 摘要 5「纯本地日期 / 节气版」；R25 摘要 3；DESIGN §2.3 v2.6 命名）
   - `shelf.rs:7` `SolarTerm`（24 项，中英名都是「具体物象 + 时间」，无功能词）、`36` `SceneKind`（平晴 / 雨露 / 雁阵 / 落雪）、`201` `solar_term_today()`（按日期 thread_local 缓存，不联网、不取位置、不引天文依赖）、`737` `window_scene_kind()`（开关关闭时恒平晴）。
   - 雨露四节气画 14 条雨丝、立秋到霜降画 5 只雁阵、立冬到大寒画三座山尖落雪（`shelf.rs:681–730`）。
9. **示范书翻开前不计入**（DESIGN §3.1 v2.5）— 见下文核查。

### 越权改动的文件（逐条）

| 文件 | 改了什么 |
|---|---|
| `crates/desktop/src/app/mod.rs` | `ReadingMetric` 枚举（157）、`Action::ToggleReadingMetric`（477）、`Action::ToggleSeasonalWindowScene`（479）、`radio_trigger_focus`（1275 / 2084）、手账输入框内建占位符两处置空（`ReadingApp::new` 与 `applyLocale`）、`record_reader_seconds()` 的示范书守卫（2886–2897） |
| `crates/desktop/src/app/actions.rs` | `Action::ToggleBreathing` 去掉开始 / 结束两条成功通知（1932–1946）；新增两个开关动作（3021–3039） |
| `crates/desktop/src/app/theme_meta.rs` | `nav_button_with_selector()` 行高 38 → 36（1242）；去掉 `.label().icon()`，改为 `.accessibility_label(label)`（1252）+ 两个 child（40×40 图标槽 + `flex_1` 文字）。**只有导航行改了**；同文件 1320 的情绪按钮 36px 是既有值 |
| `crates/core/src/model.rs` | `State` 新增四个字段（1503 / 1506 / 1509 / 1512）+ `default_true()`（1516），`Default` 同步（1559–1562） |
| `crates/core/src/db.rs` | **本提交没有改动**（`git show --stat 5f893dd` 的 9 个文件里没有它）。会话仍走既有 `store.add_reading_minutes()` / `record_reading_session()`，未新增表或列 |

### 任务点名核查的四项

- **指标三开关与节气窗景的持久化字段名**（`state.json`，均带 serde 默认）：`show_weekly_snapshot`（默认 `true`）、`show_word_count`（`true`）、`show_reading_pace`（**`false`**）、`seasonal_window_scene`（`true`）。旧 `state.json` 缺字段时按默认值读（`journey.rs:770` 单测 `legacy_state_without_metric_switches_keeps_reading_pace_off`）。
- **示范书「翻开前不计入」的实现口径**
  - 判定：`journey.rs:135` `is_bundled_demo_book()` = 作者 `trim().starts_with("微光阅读")` **且** 标题等于 `catalog::CATALOG_BOOKS` 中 id 为 `forest-slow`（「在林间，慢慢来」）或 `lantern-bilingual-notes`（「微光双语慢读札记 · Quiet Hours」）的标题；`journey.rs:145` `demo_book_is_unopened()` = 是示范书 **且** `location.is_none() && progress.is_none() && highlights.is_empty() && finished_at.is_none()`；`journey.rs:154` `unopened_demo_book_ids()`。读者自己导入的同名书（作者不同）不命中。
  - 过滤点：`has_reading_trace()`（164）、`finished_spines()`、`reading_river()`、`recent_sentences()`、`opening()`；阅读记录侧 `mood_journal.rs:505` `window_without_unopened_demo()` 重算日 / 周桶与总计，`reading_log_view()` 对两个汇总窗口与列表窗口都套用；会话写入侧 `mod.rs:2886–2897` 在 `last_book` 命中未翻开示范书时直接 return。
  - 单测：`journey.rs:727` / `756` / `770`，`shelf.rs:5022`（含「绕过宿主守卫直接写一条记在示范书名下的会话」）。
- **提示语 seen 文件的路径与排除口径**
  - 路径：`<store.root>/journal-prompt-seen.txt`（`mood_journal.rs:335` / `340`）。一行一条已提示过的划线原文（`split_whitespace().join(" ")` 折叠空白）；上限 30 条（`338`），超出按先进先出截断；已存在不重复写；全部候选都提示过时 `clear_prompt_seen()` 清空后从头再来（`382` `pick_unseen_prompt_line()`），提示不会永久消失。
  - 排除口径（注释自陈，我核对了备份实现）：不是 `State` 字段 → 不进 `state.json`；同步快照走 `SyncSnapshot::from_state` → 不进；`.glowbackup` 走 `crates/core/src/diagnostics.rs:244` `export_full_backup()` 的**白名单**（快照 + `books/<id>/book.epub` + 封面）→ 不进；锁态不读不写（异步 bootstrap 先读 `journal_locked`，`cycle_journal_prompt()` 开头直接 return）。
- **自绘占位符层是否 `aria-hidden`：不是。** `mood_journal.rs:2620–2635` 的占位符层只有 `debug_selector("journal-writer-placeholder")` + 绝对定位 + 字体/颜色，**没有 `aria-hidden`、没有 `role`**；注释自陈「无 id 无 role → 不进无障碍树」。全仓库 `aria_hidden` 零命中（只有 4 处 `accessibility_label`），GPUI 是否把「无 role 的纯文本 div」排除出无障碍树**未经核实**，所以「读屏不会读两遍」是推断而非验证。相关单测（`mood_journal.rs:4910`）只断言 `debug_bounds` 存在 / 消失。

## 验证证据

**已合并但未完成 lane 自测。** 该 lane 在提交前被工作流超时杀死：没有写过 lane 报告，也没有跑过自己新增 / 修改的单测。合并后由主会话跑的门禁（不是本 lane 的自测）：

| 门禁 | 结果 | 备注 |
|---|---|---|
| `cargo check -p glow-reading --features ui-test --locked --all-targets` | 通过 | 4 条既有 `tests.rs` 告警 |
| `npx tsc --noEmit` + `npm run build`（`cd web`） | 通过 | 本 lane 未改 web |
| `node scripts/tokens-build.mjs --check` / `check-contrast.mjs` / `check-token-drift.mjs` / `check-shader-origin.mjs` / `verify-skills.mjs` / `scan-skill-ioc.mjs` | 全绿 | 本 lane 未改令牌与着色器 |
| `node scripts/check-css-audit.mjs` | 重新基线化后 0 违规 0 腐烂 | 本 lane 未改 CSS |
| `cargo fmt --all` / `cargo clippy -D warnings` / `cargo test -p glow-core --all-features --locked` / `cargo test -p glow-reading --features ui-test --locked` | **未跑** | 结果以主会话后续门禁为准，见 `docs/lanes/GATES.md` |

本报告里所有「已核对」都只来自 `git show` / `git diff` / `grep` 只读检查，**没有跑过任何构建或测试**。

## 需要修订 DESIGN.md 的条目

1. **§1.2 v2.5「首启构成 = 菜单、示范卡、读这一段、载入公版示例、导入书籍、隐私便签 = 6」（`DESIGN.md:46`）已与实现不符。** 实现是「读这一段 + 导入书籍 + 找书 + 便签」，「载入公版示例」降为卡内文字链接。v2.6 头部声称已按第五轮落地结果改写 §1.2 首启构成，但 `git show ca4245e -- DESIGN.md` 里**没有**这条改动（只加了侧栏几何与「永不设限」）。
2. **§3.1 v2.5「空库三条路径…『载入公版示例』」（`DESIGN.md:178`）** → 改为「两条按钮路径 + 一条卡内文字链接」。
3. **§1.2 首屏预算口径需要裁决**：`role="button"` 的文字链接算不算 1 项（见「未完成与风险」第 3 条）。
4. **§3.1 v2.5「不进月度静读日历」目前未实现**（见风险第 2 条），需在条文里登记为差距或补实现。
5. **§3.6 v2.6「指标逐项可关、速度默认不外泄」标记为已落地**，并补一句「关闭后显示『这一项已关闭』」；「速度关闭后不进入任何导出、PNG 与分享」这句承诺我**未在导出路径里核实**。
6. **§1.2 v2.6 侧栏几何（36 / 40×40 / 12 / 12）与「深夜电台必须是带文字入口」标记为已落地**；§2.3 v2.6 命名（24 节气中英名）同样已落地；§9 第 4 条禁用「研究表明」——手账写法建议已改为不带研究主张。

## 需要别人配合

1. **导出 / quotecard lane**：核实 `show_reading_pace == false` 时阅读速度真的不进任何导出、PNG 与分享（设置项文案在 `themes_view.rs:1146` 这么承诺）。
2. **a11y / web-ts lane**：确认 GPUI 无障碍树里「无 role 的纯文本 div」是否可见；若可见，占位符层需要 `aria-hidden`。
3. **docs lane**：修订上面第 1–4 条 DESIGN 条文（尤其首启构成与预算口径）。
4. **主会话**：跑 `cargo test -p glow-core --all-features --locked`（`journey.rs` 3 条新单测）与 `cargo test -p glow-reading --features ui-test --locked`（`shelf.rs` / `mood_journal.rs` 新单测，含**被修改过断言**的 `shelf_first_screen_stays_within_six_operations`）。

## 未完成与风险

1. **lane 被超时杀死、未写报告、未完成自测**；新增 / 修改的单测从未跑过。
2. **月度静读日历未过滤未翻开的示范书**：`mood_journal.rs:1538–1556` 的 `monthly_reading_summary(&ym)` 没有套 `window_without_unopened_demo()`，与 DESIGN §3.1 v2.5「不进月度静读日历」不符；只有 `record_reader_seconds()` 的宿主守卫间接保护**新建**会话，旧数据 / 同步进来的会话仍会出现在月历里。
3. **首屏预算口径可疑**：`shelf.rs:5125` 的单测把空库按钮数从 4 改成 3，但「载入公版示例」现在是 `role(Role::Button)` 的可点击 div（`shelf.rs:1288`），不进 `rendered_button_ids`。按「独立可操作」数，首启是 菜单 + 示范卡 + 读这一段 + 导入书籍 + 找书 + 便签 + 文字链接 = **7**，超过 §1.2 的 6。该测试的文档注释（`shelf.rs:5122–5123`）自相矛盾：写「空库 5 项（菜单 + 示范卡 + 3 个按钮 + 卡内文字链接）」，断言注释却写「菜单(1) + 示范卡(1) + 3 个按钮 = 5」。
4. **文字链接键盘不可达**：`shelf.rs:1288` 的链接没有 `track_focus`（同文件的侧栏行都有），键盘 / 读屏用户无法聚焦激活「载入公版示例」。
5. **`themes_view.rs:1068–1071` 文档注释错位**：`settings_comfort_card` 的三行 doc comment（「护眼与动效开关 + 在线书源 UA 联系方式…」）现在挂在 `settings_metrics_card` 上。
6. **「成功 Toast 清零」只清了 5 处**：`actions.rs:78–82`（1 分钟呼吸完成）与 `actions.rs:107–121`（静读计时已满）仍在发成功通知；全库仍有 42 处 `set_notice(` 与 70 处 `self.notice = Some`（`features.rs` 52 处、`actions.rs` 17 处）。提交信息的「清零」应理解为「本 lane 触及的 5 处」。
7. **封面自然尺寸缓存没有失效机制**：`shelf.rs:4660` `COVER_SIZE_CACHE` 以路径为键，同一路径的封面文件被替换后仍用旧尺寸；`read_image_size()` 每次最多读 8 MiB 到内存（`take(8 * 1024 * 1024)`），是挂在渲染路径上的同步磁盘 IO（每张封面首次一次）。
8. **宿主守卫只看 `last_book`**：`mod.rs:2888–2897` 在 `last_book` 为 `None` 时不生效；`is_bundled_demo_book` 只认 `forest-slow` / `lantern-bilingual-notes` 两本，「载入公版示例」装入的三本（`starlight-post` / `taohuayuan` / `stray-birds`）照常计入。
9. **节气表是固定公历月日**（`SolarTerm::start()`，注释自陈误差 ±1 天），跨年 / 闰年不校正；`solar_term_today()` 用 thread_local 按日期缓存，长时间运行跨零点后首次渲染才重算。

## 规格增量登记

- **桥接**：无。未改 `crates/core/src/bridge.rs`，未重新生成 `web/src/bridge.generated.ts`。
- **持久化（非桥接）**：`state.json` 的 `State` 新增四个带 serde 默认的字段（`show_weekly_snapshot` / `show_word_count` / `show_reading_pace` / `seasonal_window_scene`）；数据目录新增一个纯文本文件 `journal-prompt-seen.txt`（不进 state / 同步 / 备份 / 导出）。
- **颜色令牌**：无。未改 `design/tokens/**`；书房标签与间隔号改用既有 `--muted-ink`（`t.muted`），封面 contain 的留边用该书既有的主题封面色。
- **着色器**：无。未触碰 `web/src/radio/shaders/**`，`check-shader-origin` 仍绿。
- **新增门禁**：无。新增的是既有测试模块里的单测（`journey.rs` 3 条、`shelf.rs` 5 条、`mood_journal.rs` 4 条，另有 1 条既有手账文案单测被改写），没有新增脚本或 CI 步骤。
