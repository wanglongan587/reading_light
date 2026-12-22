# 第四轮评审 · 修复报告（round 4 fix report）

**日期**　2026-12-22
**来源**　三份独立评审：[`round4-code-review.md`](round4-code-review.md)、[`round4-visual-audit.md`](round4-visual-audit.md)、[`round4-spec-audit.md`](round4-spec-audit.md)
**本文件由 fix-docs lane 撰写**。fix-docs lane 只改 `DESIGN.md` / `AGENTS.md` / `docs/UI_TRIAGE_CONTRACT.md` / `CHANGELOG.md` 与本文件，**不改任何代码或测试**。

**状态口径**

- **已修**　本 lane 已在本轮把它落地（规格 / 契约 / 文档层面已改，且不依赖别人）。
- **规格裁决**　本 lane 已把条文写进 `DESIGN.md` 或契约，**实现由 native / web lane 落地**，以其报告为准。
- **留待下一轮（原因）**　本轮未修；必须写原因与归属。

**重要边界**　native lane 与 web lane 的报告不在本 worktree 内，本表**不替它们判定「已修」**；凡实现类条目一律标「规格裁决」或「留待下一轮」，等其报告出来后由集成阶段回填。

---

## 1　代码评审（`round4-code-review.md`）

### P0

| 编号 | 问题 | 状态 | 落地位置 / 原因与归属 |
|---|---|---|---|
| P0-1 | 「正在读」条是常驻播放条 + 计时胶囊，DESIGN 未修订，豁免只写在低优先级文档 | **规格裁决**（按评审建议二「改规格」路线） | `DESIGN.md` §1.2「书页预算 · 听书期间」+ §1.2 `Esc` 栈 + §1.2 氛围胶囊末句 + §8 第 17 项验收指令；`AGENTS.md` §5.1 / §5.2；契约 §1 与 §7 N-08。听书期间预算 5（含该条 1 项），睡眠余量为子项不另计，非听书态仍 4 |
| P0-2 | 锁态下 `open_journey()` 仍读「写给明年」，上锁不清旅程 / 手账派生缓存 | **留待下一轮** | 原因：本 lane 不改代码。归属 native lane（`crates/desktop/src/app/journey.rs`、`mod.rs`），需其报告确认 |

### P1

| 编号 | 问题 | 状态 | 落地位置 / 原因与归属 |
|---|---|---|---|
| P1-1 | 专注态下「正在读」条与专注底栏几何重叠 | **规格裁决** | `DESIGN.md` §1.2 与契约 N-08 写明「专注态不显示该条、不与专注底栏重叠」；CSS 修复属 web lane |
| P1-2 | 条的可访问名称硬编码双语、不随语言切换；a11y 门禁不扫描它 | **规格裁决** | 契约 §7 N-08 写入「名称与 `title` 随语言切换、只显示当前语言」与「a11y 门禁新增 `tts_bar` 可见状态扫描」；实现属 web lane |
| P1-3 | 睡眠定时开着时每秒重发 `tts_highlight`，web 每秒全文搜句 + 重建高亮 | **留待下一轮** | 原因：本 lane 不改代码；归属 native（指纹）+ web（early-return）lane |
| P1-4 | 内嵌 13.8 MB CJK 字体在软件 GL 下让电台页主线程卡 20–25 s，只抬了测试超时 | **留待下一轮** | 原因：字体子集化 / 预热属实现改动，超出本 lane；归属 web lane |
| P1-5 | 「读这一段」把示范书入库并写阅读史，与 §3.1 冲突且未裁决 | **规格裁决** | `DESIGN.md` §3.1「示范短篇入库冲突」：随程序附带的真实书库条目（可删除），**翻开之前不计入阅读史、旅程与任何统计**；契约 §7 N-11 状态改为与裁决一致，按裁决改实现属 native lane |
| P1-6 | 宿主 TTS 控件分发、草稿去抖、旅程锁态三处「改了但没测」 | **留待下一轮** | 原因：补测试属代码改动；归属 native lane |
| P1-7 | 时间河流 0 档 1.3:1，「是否必要图形」留给评审 | **规格裁决** | `DESIGN.md` §3.6：0 档**不填色**，只画 1px 的 12% 墨色结构线；1–3 档对纸面 ≥ 3:1；删掉条件句。实现属 native lane |

### P2

| 编号 | 问题 | 状态 | 落地位置 / 原因与归属 |
|---|---|---|---|
| P2-1 | `ModalVoice::strike()` release 期间串音 | 留待下一轮 | 归属 native lane（soundscape） |
| P2-2 | `spine_colors()` ink 回落分支未复核 4.5:1 | 留待下一轮 | 归属 core / native lane |
| P2-3 | quotecard +2 033 行未接线，27 条单测、对比度未复算 | **规格裁决**（仍不得判为通过） | `DESIGN.md` §4.4 登记 6 条规格增量；契约 §7 N-12 保持「不得判为通过」并写清五条放行条件 |
| P2-4 | 采样率：生产路径仍 44.1 kHz + rodio 重采样，§8-19 措辞不成立 | **已修** | `DESIGN.md` §8 第 19 项改为「合成器支持任意采样率；当前宿主固定 44.1 kHz 并由 rodio 重采样」 |
| P2-5 | `WindowState.display_uuid` 只写不读 | 留待下一轮 | 归属 native lane（shell） |
| P2-6 | `usable_lines` / `pick_prompt_line` 的 `seen` 死路径 | 留待下一轮 | 归属 core lane |
| P2-7 | `#tts-bar` 180 ms 进 / 出过渡是死代码且不遵令牌表 | 留待下一轮 | 归属 web lane；规格侧已由 §6.3 v2.5 令牌表覆盖 |
| P2-8 | `AGENTS.md` §0.2「不新增变体」与 `BridgeEvent::TtsControl` 矛盾 | **已修** | `AGENTS.md` §0.2 改为「不新增必需变体 / 必需字段…允许可选变体 + 三条件」；`DESIGN.md` §7.1 首句与 `TtsControl` 登记段同步 |
| P2-9 | `RUST_MIN_STACK=8 MiB` 只抬测试线程栈，release 未量 | 留待下一轮 | 归属 native lane / CI |
| P2-10 | `#tts-bar-sleep` 无 role、提示行 26ch 截断 | 留待下一轮 | 归属 web lane |
| P2-11 | 字体 `Cache-Control` 过长；示范书按标题匹配 | 留待下一轮 | 归属 native lane |

---

## 2　规格与无障碍审计（`round4-spec-audit.md`）

### P1

| 编号 | 问题 | 状态 | 落地位置 / 原因与归属 |
|---|---|---|---|
| P1-1 | 听书时 `Esc` 语义被状态条劫持 | **规格裁决**（与审计建议相反，已登记代价） | `DESIGN.md` §1.2：`Esc` 栈里「正在读」条先于正文面其他本地层；已知代价（注脚卡 / 微墨条需按两次 `Esc`）与审计的相反建议一并登记，是否改回留待下一轮 |
| P1-2 | 条的名称与提示不随语言切换，且被测试锁死 | **规格裁决** | 契约 §7 N-08 + `DESIGN.md` §8 第 17 项；实现与测试改动属 web lane |
| P1-3 | 听书三条新提示只有中文 | **规格裁决** | 契约 §7 N-08 + `DESIGN.md` §8 第 17 项（宿主下发提示中英成对）；实现属 native lane（`crates/desktop/src/tts.rs`） |
| P1-4 | 顶栏空闲态 `opacity:0.80` 与 §6.2 ③ 直接冲突 | **规格裁决** | `DESIGN.md` §6.2 ③ 补强：玻璃祖先链不得出现 `opacity < 1` / `filter` / `mask` / `will-change: opacity`，适用范围扩到所有玻璃表面；顶栏空闲态不得给 `#top-bar` 设 `opacity < 1`，改为不产生 backdrop root 的做法。CSS 属 web lane |

### P2

| 编号 | 问题 | 状态 | 落地位置 / 原因与归属 |
|---|---|---|---|
| P2-1 | `docs/DESIGN_REVIEW.md` §7 写「4 个文件缺声明」，实跑 7/7 齐全 | 留待下一轮 | 原因：`docs/DESIGN_REVIEW.md` 不属本 lane 文件；需 docs lane / 主会话改 |
| P2-2 | 着色器来源门禁未进 CI | 留待下一轮 | 原因：`.github/workflows/ci.yml` 不属本 lane 文件；需主会话 |
| P2-3 | §6.2 仍保留「共 15 场景加 `auto`」旧句 | **已修** | `DESIGN.md` §6.2 首条改为「场景总数以本节 v2.5 ① 为准（26 场景加 `auto`）」 |
| P2-4 | `.margin-mark::before` 仍声明 `transition: inline-size` | 留待下一轮 | 归属 web lane |
| P2-5 | `.hl-dot` / `.margin-mark` 硬编码曲线与时长 | 留待下一轮 | 归属 web lane |
| P2-6 | reader-a11y 增量 7 指向的「§2.5.3」在 DESIGN 中不存在 | 留待下一轮 | 原因：涉及既有 lane 报告的编号指向，本轮不新增编号；需 reader-a11y lane / 主会话改指向 §3.5 ③ |
| P2-7 | 「正在读」条只在契约，DESIGN 无视觉 / 交互 / 预算 / 无障碍条文 | **已修** | `DESIGN.md` §1.2（预算、关闭 / 停止 / `Esc`、专注态、`Esc` 栈）+ §8 第 17 项（验收指令、名称语言、提示双语） |
| P2-8 | soundscape 与 R06 的琴音间隔分歧未登记 | **已修** | `DESIGN.md` §8 第 19 项：琴音间隔取带 0.35 s 下限的指数分布（均值不变），不采用 R06 的对数均匀 |
| P2-9 | quotecard 6 条规格增量既未进 DESIGN 也未进契约 | **已修** | `DESIGN.md` §4.4（6 条）+ 契约 §7 N-12 |
| P2-10 | 窗口状态记忆无 DESIGN 条文 | **已修** | `DESIGN.md` §6.5 壳层 · 窗口状态记忆（含 Windows / Linux 平台落差、落盘时机、未纳入备份） |
| P2-11 | 封面暖晕锚点 `0xd8a65a` 与 `AGENTS.md` §1.2 冲突 | **已修** | `AGENTS.md` §1.2 写明该唯一例外；`DESIGN.md` §2.2 封面工艺条补记 |
| P2-12 | 原生侧无强制颜色通道 | **已修（登记为平台落差）** | `DESIGN.md` §2.2 封面工艺条补记 + 契约 §7 N-15 |
| P2-13 | 零绩效断言记录了未渲染的完整书名 | 留待下一轮 | 归属 native lane（journey） |
| P2-14 | 旅程书脊圆角 4px 低于 6–8px | 留待下一轮 | 归属 native lane；本轮未在 §3.6 登记「书脊是图形不是纸面」，需先裁决再改 |
| P2-15 | `#jump-back-pin` 按下态只有颜色变化 | 留待下一轮 | 归属 web lane |
| P2-16 | 两枚章节 iframe 标题相同（`frame-title-unique`） | 留待下一轮 | 归属 web lane |
| P2-17 | EPUB 内容文档 `lang` 未注入 | 留待下一轮 | 归属 web / core lane（内容管线） |
| P2-18 | a11y 门禁只跑 `zh-CN`、状态扫描不含 `#tts-bar` | **规格裁决（一半）** | 契约 §7 N-08 写入「a11y 门禁新增 `tts_bar` 可见状态扫描」；`en-US` 变体未写进契约，留待 web lane |
| P2-19 | 回退条播报英文保留 `you can` | 留待下一轮 | 归属 web lane |
| P2-20 | `#tts-bar` 180ms、`radio.css` 320 / 1200ms 未走令牌表 | 留待下一轮 | 归属 web lane |
| P2-21 | 旅程页窄窗未适配 | 留待下一轮 | 归属 native lane |
| P2-22 | `opening()` 用完整 `created_at` 字典序比较 | 留待下一轮 | 归属 core lane |
| P2-23 | 锁态下 `open_journey()` 仍先读盘 | 留待下一轮 | 同代码评审 P0-2，归属 native lane |

---

## 3　视觉与交互评审（`round4-visual-audit.md`）

视觉评审全部是实现问题；本 lane 只在契约里补了「单处进度」的放行条件，其余一律不改代码。

| 章节 | 严重度 | 问题 | 状态 | 原因与归属 |
|---|---|---|---|---|
| §1 书房首屏 | 中 | 书源徽标渲染成带边框胶囊并与标签重复 | 留待下一轮 | 归属 native lane（shelf） |
| §1 | 中 | 封面占位「书脊」是三块拼出来的 | 留待下一轮 | 归属 native lane |
| §1 | 低 | 元信息分隔符两套、标签用强调色、导轨空沟、首屏下方空白、ClearType 彩边 | 留待下一轮 | 归属 native lane |
| §2 书页 | 高 | 首次进入书页时章节标题被页眉切掉上半 | 留待下一轮 | 归属 web lane |
| §2 | 高 | 顶部出现第二条进度（`#reading-progress`） | **规格裁决** | 契约 §1 阅读面一行写入单处进度放行条件（顶部第二条已删、静止态只有页脚一处）；删除属 web lane |
| §2 | 中 | 底栏把最后一行正文从字腰切断；滚动条是实心强调色 | 留待下一轮 | 归属 web lane |
| §2 | 低 | 首段缩进体例不一、章节名同屏两处 | 留待下一轮 | 归属 web lane |
| §3 微墨条 | 中 | 四颗墨点外框不统一（三角 / 菱形小 20%）、虚线禁用态、无当前墨色指示 | 留待下一轮 | 归属 web lane |
| §3 | 低 | 原生操作后墨条不收 | 留待下一轮 | 归属 native + web lane |
| §4 工具抽屉 | 中 | 打开工具行把正文下推 50px；「更多」缺图标 | 留待下一轮 | 归属 native lane |
| §4 | 低 | 图标视觉重量不均、激活态不同调 | 留待下一轮 | 归属 native lane |
| §5 侧栏 | 中 | 选中项是整块实心强调色 + 4px 白竖条；深绿品牌微标；「静默氛围」胶囊语义不可读 | 留待下一轮 | 归属 native lane（sidebar） |
| §5 | 低 | 底部两项不同调、中段空白、品牌重复、展开态不跨页 | 留待下一轮 | 归属 native lane |
| §6 手账 | 中 | 两张卡片不等高、无页眉栏、占位符用错字体角色、「选填」与禁用矛盾 | 留待下一轮 | 归属 native lane（mood_journal） |
| §6 | 低 | 研究主张文案、「在左侧」与布局耦合、主操作圆角不一 | 留待下一轮 | 归属 native lane |
| §7 命令面板 | 高 | 结果列表压缩行高、选中高亮盖不住描述行 | 留待下一轮 | 归属 native lane（modals） |
| §7 | 中 | 缺图标、占位符截断、⌘ 符号、`Ctrl+K` 在电台失效 | 留待下一轮 | 归属 native lane |
| §7 | 低 | 遮罩偏重、关闭按钮重复、焦点环双环 | 留待下一轮 | 归属 native lane |
| §8 电台 | 中 | 两个「返回」、裸露时间、三层叠加底栏、无标签图标栏、居中基准不一致 | 留待下一轮 | 归属 web（radio）+ native lane |
| §8 | 低 | 静帧 / 纯享图标语义、实心书签图标、剧场隐喻文案 | 留待下一轮 | 归属 web lane |
| §9 偏好设置 | 高 | 标题字体与同级页面不一致；对比度徽标自身 4.01:1 不过 AA | 留待下一轮 | 归属 native lane（theme_meta / features） |
| §9 | 中 | 6 张空间插画是第二套视觉语言；缺图标；色点不可见；无返回 affordance | 留待下一轮 | 归属 native lane + 资产 |
| §9 | 低 | 章节标题右侧长说明、AI 共读星芒图标 | 留待下一轮 | 归属 native lane |
| §10 氛围浮层 | 高 | 打开浮层时正文被替换成加载骨架 | **部分修复（集成阶段）+ 已知限制** | 骨架与「正在铺开书页…」占位**已消除**：`crates/desktop/src/app/reader.rs::reader_stage_backdrop()` 在 `active_modal.is_some()` 时只给一层素纸（`reader-stage-covered`），新增 ui-test `a_modal_over_the_reader_stage_shows_no_loading_skeleton`（模态期间无 `reader-loading-skeleton`，关闭后恢复）。**正文本身在模态期间仍不可见**：EPUB WebView2 是父窗口上的原生子窗口，GPUI 浮层画不到它上面，`mod.rs` 的 `visible` 因此必须 `view.hide()`；关闭模态后 WebView 直接 `show()`，DOM / 滚动位置 / CFI 原样保留（不重载、不闪，评审截图 16 已观察到）。彻底修复需要架构改动（浮层独立顶层窗口 / 分层窗口 / 打开前截屏垫底），留待下一轮 |
| §10 | 中 | 同一「开」状态用绿 / 棕两种颜色 | 留待下一轮 | 归属 native lane |
| §10 | 低 | 0% 滑块拇指抢眼、配方网格空格子 | 留待下一轮 | 归属 native lane |
| §13 规格冲突 | — | `shelf.rs:1382` 注释「不做彩色胶囊」与实现相反 | 留待下一轮 | 原因：需先裁决「注释让步还是实现让步」；归属 native lane |

---

## 4　本 lane 未覆盖 / 需要别人配合

1. `docs/DESIGN_REVIEW.md` §7 的「4 个文件缺声明」失准（审计 P2-1）与 `check:shaders` 进 CI（P2-2）：不属本 lane 文件，需 docs lane / 主会话。
2. 契约 §7 N-08 的实现项（名称随语言切换、三条提示双语、a11y `tts_bar` 状态扫描）与 N-11 的实现项（示范书翻开前不写阅读史）：需 web / native lane 报告回填。
3. `DESIGN.md` §1.2 的 `Esc` 次序裁决与规格审计 P1-1 的建议相反，本轮按任务裁决执行；是否改回需主会话在下一轮确认。
4. native lane 的河流 0 档具体数值（1px / 12% 墨色结构线）以其报告为准；如与本条不符须回改 `DESIGN.md` §3.6。
