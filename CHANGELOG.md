# Changelog

All notable changes to **微光阅读 · Glow Reading** are documented in this file.

## [Unreleased] · M2 书海

### Added & Improved (2026-12-22, 第四轮：13 条 lane 落地并过全量门禁)

- **阅读字体内嵌（typo）**：正文与电台内嵌霞鹜文楷 / Newsreader（均为 OFL），`web/src/reader.css` 6 条 `@font-face`；测试服务器补上 `/fonts/` 静态路由后，Playwright 全部 project 与视觉基线都用真实字体渲染（`web/tests/__screenshots__/visual/` 的 6 张 reader 基线随之更新）。
- **首启零遮罩 + 空状态三条路径（shelf-craft）**：三步遮罩改为书房右上角可关闭的就地隐私便签；空库 / 首启排印随包示范短篇与三条可执行路径（读这一段 / 载入公版示例 / 导入书籍）；公版馆新增「今晚想被怎样对待」四个情绪入口（只过滤不重排，不占书房首屏预算）。
- **阅读旅程（journey）**：新增阶段回顾页——一句话开头、书脊墙、时间河流、句子墙、写给明年；零绩效数字、锁态不查询不渲染、Esc 原路返回并恢复手账滚动位置。入口：手账「更多」与 `Ctrl+K`「手账 · 阅读旅程」。
- **手账（journal）**：书写区与时间线同用正文字体角色；草稿 800ms 去抖自动保存（`<data>/journal-draft.txt`，不进 `state.json` / 同步 / 备份 / 导出，锁态不读不写）；提示语只来自本机最近的真实划线，没有划线时只显示一句「还没有划线。读到想留下的一句，选中它，划线。」
- **听书（tts）**：逐句跟随、下一句预取、单段容错与「正在读」状态条。**已知差距：600ms 压低斜坡未落地**（声景只有布尔压低接口），本轮不当作已实现。
- **声景（soundscape）**：Poisson 事件、频率相关衰减、模态合成、采样率感知粉噪。**全部改动只有统计 / 数值验证，听感待人工试听。**
- **书摘卡（quotecard）**：新增纸签 / 明信片 / 夜色三套模板与长图导出 API，quotecard 单测 27 条通过（尺寸、安全区、零绩效、实拍像素对比度；另有 1 条样张导出用例默认忽略）。**界面未接线、无人工看过的样张**，本轮不作为可用能力。
- **电台（radio-scenes / radio-bugs）**：三个新治愈场景（默认舞台改雨窗）、舞台玻璃与词卡可读性、调速器修正。
- **阅读面可访问性与动效（reader-a11y / reader-motion）**：墨条键盘可达、键盘选文、形状反馈、警报播报；进 / 出分离曲线令牌、环境光滚动驱动、脉冲去逐帧重算。

### Fixed & Improved (2026-12-22, 搜索命中可连续跳转)

- **点击搜索命中后抽屉保持打开，可连续点下一条**：`crates/desktop/src/app/actions.rs` 的 `locate_with_pulse()` 不再无条件 `self.drawer.clear()`，改为只在「当前不是搜索抽屉」或「窄窗（抽屉会替换正文区域，见 DESIGN §2.2 容量）」时收起抽屉。宽窗下正文与抽屉并排，命中跳转后搜索抽屉保持打开，读者可以在同一批结果里连续点下一条命中——同一 1.5s 淡出窗口内的第二次带脉冲 `locate` 因此在真实窗口可达（此前被「跳转即收起抽屉」的产品契约挡死）。目录 / 划线 / 书签 / 伴读引用等其余跳转与窄窗行为一字未改；Bridge、`pulse` 字段、状态与 schema 版本零改动。`crates/desktop/src/app/tests.rs` 的 `search_results_group_by_chapter_highlight_hits_and_count` 期望同步调整：宽窗点击命中后 `app.drawer == "search"`、第二次点击仍发出带查询词脉冲的 `locate`、窄窗（1024×720）点击命中仍收起抽屉；`cargo test -p glow-reading --features ui-test --locked` 172 passed / 0 failed。

### Added & Improved (2026-12-21, 书海「只看典籍（维基文库）」筛选)

- **书海结果区新增默认关、可逆、仅会话的「只看典籍（维基文库）」筛选**：`crates/core/src/online.rs` 的 `BookSummary` 新增可选字段 `book_like: Option<bool>`（`#[serde(default, skip_serializing_if = "Option::is_none")]`），只有中文维基文库检索命中按既有 `WikisourceHitTier` 写入（`BookLike` → `Some(true)`，`Neutral` / `NonBookDocument` → `Some(false)`）；其它来源、详情与旧缓存 JSON 缺省为 `None`（配套反序列化兼容单测）。`crates/desktop/src/app/shelf.rs` 结果头新增开关：默认关时全部条目与既有行为完全一致；打开后只隐藏 `provider == wikisource && book_like == Some(false)` 的行，其它来源永不隐藏，并显示「已隐藏 N 条非典籍条目 · 显示全部」/「Hidden N non-classic entries · Show all」（N 为当前来源范围实际隐藏条数），点击提示即一键恢复全部；界面不解析摘要里的「（可能非书籍条目）」标记字符串；保留原始行索引与焦点句柄。筛选状态只保存在 `ReadingApp.online_classics_only` 内存会话中（`crates/desktop/src/app/mod.rs` 仅新增该字段与 `false` 初始化），不写入 `state.json`、不升 `CURRENT_STATE_VERSION` / `SCHEMA_VERSION`、不改 Bridge。

### Docs & Compliance (2026-12-21)

- **文档清理**：按用户要求删除已被替代的 M2 交接文档（`docs/` 下随 `128ae68` 误提交的文件）；历史提交与 lane 记录中的既成事实保持不变，仅在 `docs/lanes/handoff-items.md` 标注该文档随后移除。

### Fixed & Improved (2026-12-21, 维基文库检索降噪排序)

- **维基文库检索按可解释三级降噪排序，且不丢弃任何条目**：`zh.wikisource.org` 官方 `list=search` 对「山坡」「灯火」等词会先返回大量大体积「…民事判决书」与公告。`crates/core/src/online.rs` 不再以 `size >= 2000` 单方面视为像书，而是先判显式公文 / 法律 / 公告 / 名录标题特征（繁简并列：判决书 / 判決書、裁定书 / 裁定書、调解书 / 調解書、决定书 / 決定書、通知书 / 通知書、通知、公告、通告、通报 / 通報、公示、批复 / 批復、意见 / 意見、报告 / 報告、方案、办法 / 辦法、规定 / 規定、条例 / 條例、细则 / 細則、标准 / 標準、操作/使用/办事/服务指南等现代复合词、目录 / 目錄、索引、纪要 / 紀要、章程、公约 / 公約、声明 / 聲明等；「函」仅限公文式标题：`…的函` / `公函` / `复函` / `復函` / `函〔` / `函[`）→ 沉底（体积再大也不升为像书）；再判典籍 / 诗词 / 词牌 / 演义章回等正向特征（詩 / 詞 / 曲 / 賦 / 集 / 記 / 傳 / 卷 / 篇、山坡羊 / 浣溪沙 / 蝶恋花 等）、`作者：` 标记或非公文 `size >= 2000` → 排最前；其余中性条目居中。同层稳定保持上游相对顺序，成功响应中每个上游命中恰好返回一次（`items.len() == hits.len()`），上游结构异常（缺 `query.search` 或命中缺整数 `pageid`）返回 `UpstreamChanged`、不重试且不产出空 Ok 页；非书条目仍只在摘要前加「（可能非书籍条目）」/「(may not be a book)」本地化标记；请求仍为单次官方 `list=search`，不抓 HTML、不做镜像发现。

### Fixed & Improved (2026-12-20, 听书续播按 CFI 锚点)

- **换音色续播不再跳句**：`Action::TtsVoice` 原本把旧片段下标（`TtsStatus.segment_index`）直接套到重新分句的结果上，分句方式一变下标就失真（真实书库实测一本 22 章的书：旧分句 3701 段 → 新分句 5478 段，按旧下标续播 3688/3701 = 99.6% 的片段会跳到别的句子）。现在 `book_context::TtsSegment` 携带章节内字符偏移（`char_start` / `char_end`，与 `VerifiedCfiSpan` 同一坐标系），续播先用当前片段生成**可反向解析的 CFI 锚点**（`tts_position_cfi`），再严格解析回新片段表（`tts_segment_index_for_cfi`）；锚点不可生成时退回与分句无关的偏移匹配（`tts_segment_index_at`），最后才钳制旧下标。新增 `extract_tts_segments_in` / `tts_position_cfi_in` / `tts_segment_index_for_cfi_in`，换音色只需 `parse_epub_book` 一次。
- **真实书库验证**：`crates/core/examples/tts_resume_probe.rs`（开发期工具，不参与门禁）在真实书库的一本 22 章 EPUB 上：按 CFI 续播抽样 41 段全部回到同一句，锚点 0 失败，单次续播最慢 29 ms。
- **文档同步**：`docs/lanes/core-tts.md` 里「`plan_segments` 只在启用 `network` 时存在」「`extract_tts_segments` 仍用 `split_into_tts_chunks`」等表述已过期，本次按真实接线状态更新；`docs/lanes/handoff-items.md` 记录本轮改动、验证与风险。

### Added & Improved (2026-12-19, 第三轮：10 个并行 lane 落地)

- **书籍体例**：偏好设置 → 阅读空间新增开关（`reader_book_style` 持久化，旧状态零回归）；开启后正文首行缩进 2em、两端对齐、段距归零，标题 / 居中段 / 块引用 / 列表 / 首段保持齐头，`configure` 可热切换。契约新增可选字段 `BridgeTheme.book_style?: boolean`。
- **跳转命中脉冲（已接线）**：正文消费 `Locate.pulse`——带脉冲的跳转在目标章节用 CSS Custom Highlight 做一次性高亮（1.5s 淡出并清注册表；减少动态下静态 2s 后移除），零 DOM 残留；桌面搜索命中、书签跳转、明信片跳转均已带脉冲（`actions.rs` 的 `act_locate_with_pulse` / `pending_locate_pulse`），普通 `Action::Locate` 与「续读回到上次位置」不带脉冲（`pulse: None`）。（此前写「能力已就绪，尚未接线」已过期。）
- **跳转回退条**补齐：容器与关闭钮 aria-label / title 双语、关闭钮命中区 32×32；翻页 / Esc / 15 秒后消失。
- **选区「摘录」**：微墨条动作组新增「摘录」（仍是三组结构），通过现有 `copy` 事件回传带书名出处的格式化引文；宿主对已格式化引文原样复制，不再二次包装。
- **专注模式「本章约 N 分钟」**：CJK 300 字/分、西文 220 词/分估算，`tabular-nums`，非专注模式隐藏。
- **阅读面可访问性**：`.epub-container` 获得 `tabindex=0` + `role="region"` + 双语可访问名称（方向键翻页 / F6 / Ctrl+F 契约不变）；滚动停稳后主动重读视口，进度不再因 epub.js 的 `relocated` 节流而滞后；`html,body` 与微墨条补齐 UI 字体栈（拉丁不再落到 Times New Roman）；注脚卡关闭钮与调频盘命中区提到 32px。
- **阅读面静帧纪律**：`#ambient-light` 由 54s 无限循环改为**有限呼吸**（交互后 3 个周期即静止，减少动态下始终静态），符合 §6.3「静止态 0 FPS」；blockquote 增加 12% 结构线；选区底色改 12% 墨色（彩色标记只留给四色墨）；页边色标改为贴页边而非窗口边。
- **电台**：睡眠定时到期前 60 秒温和提示 + **「再听 15 分钟」按钮**（新增 `RadioUiAction::ExtendSleepTimer { minutes }`，在剩余时间上累加、绝不关闭定时）；调频盘首次聚焦键盘提示；歌词行 `aria-live` 去抖；`#sr-live` 去重；纯享模式 chrome `inert`；控制分组补 `aria-labelledby`；`<label>` 违规 aria-label 移除；玻璃白色内发光 34%→20%；心形收藏钮换成线性书签图标；落雪密度上限 0.6 并按屏高分层速度（不再像星空）。
- **呼吸室**：默认 6 次/分（吸 4s / 呼 6s），4-7-8 降为可选并标注「证据较弱」；文案只承诺「帮你把呼吸放慢」，删除疗效宣称，新增头晕安全出口与「要不要把屏幕放下？」结束提示。
- **手账**：空白态改为「具体问题或例子」式提示（一次一条、可关闭、不引导创伤）+ 机制参数行（不上交 / 一次 15 分钟 / 至少三次）。
- **AI 共读三道闸（已落地，已接线）**：防剧透三道闸（不向模型发送书名与作者、随机 nonce 包裹正文、输出未读独有词二次校验）+ 引用证据（`[§n]` → 段落 / 章节 href / CFI 锚点）已接入真实共读调用链（`crates/core/src/mood.rs::finalize_companion_reply`；桌面 `crates/desktop/src/app/features.rs` 的 `RefreshCompanion` / `companion_error_text` / `companion_evidence_rows`）。
- **阅读会话**：`words / wpm / start_cfi / end_cfi / start_chapter / end_chapter / source / session_kind` + schema 1→2 幂等迁移 + 7/30 天聚合查询。
- **听书分句（已接线）**：`crates/core/src/segment.rs` 的 `plan_segments(text, max_chars) -> Vec<TtsSegment>` 中英混排分句（引号 / 括号 / 缩写 / 小数 / 省略号安全，过短片段合并，超长句按逗号切），拼接可逐字符还原原文；`book_context::extract_tts_segments` 已按句切分（`max_chars = 200`），听书逐句合成与逐句高亮走的就是它。（此前写「能力已就绪，尚未接线」已过期。）
- **书摘卡与完读票根**：出版级版式（光学边距、垂直节奏、26 全角字/行上限、短摘录垂直居中、长摘录缩字号截断）、中文标点禁则、按合成后真实表面对比度校验（正文 ≥7:1 / 辅助 ≥4.5:1）、零绩效（无编号 / 打卡 / 时长统计）。
- **书房**：搜索结果按章节分组、命中词高亮、顶部「共 N 条」、条目可点击回原文；书签显示章节与百分比；书架进度改为封面旁书脊色标 + 封面下方文字行（封面零覆盖）。
- **质量门禁**：新增 `@axe-core/playwright` 无障碍套件（阅读面 + 电台，critical/serious 零违规）、Playwright 视觉回归基线（8 张）、设计令牌真源 `design/tokens/glow.tokens.json`（DTCG）+ `scripts/tokens-build.mjs` + `scripts/check-contrast.mjs`（218 组前景/背景组合 0 不达标）与 Taskfile 的 `check:contrast` / `test:a11y` / `test:visual`；新增**令牌漂移门禁** `scripts/check-token-drift.mjs`（手写 Rust 颜色常量 vs 令牌真源：70 个槽位逐一比对、0 漂移，65 个颜色令牌 0 未覆盖；退出码 0 一致 / 1 漂移 / 2 解析失败）与 Taskfile 的 `check:tokens`。
- **规格**：`DESIGN.md` 与实现对齐（暂停呼吸、排版体例、回退条、调频盘可访问性契约、§7.1 可选字段裁决）；`docs/UI_TRIAGE_CONTRACT.md` 新增 N-01…N-06 可达路径；新建 `docs/DESIGN_REVIEW.md`（给 agent 的设计评审 rubric）。
- **门禁修复**：`cargo clippy --workspace --all-targets -- -D warnings` 恢复全绿；阅读器「从末行滚回顶部」用例改为可重试（断言不变），消除偶发失败。

### Fixed & Polished (2026-12-18, round-2 research landing)

- **雨窗着色器合规重写（P0）**：`web/src/radio/shaders/rainGlass.ts` 不再包含任何第三方着色器派生代码，改为本项目自研的整数哈希 + 珠粒/细流场（`glowBeads` / `glowRivulets` / `glowDrops`）；原实现自述移植自 Shadertoy「Heartfelt」，其默认许可（CC BY-NC-SA 3.0）与仓库 MIT 冲突。视觉与性能同档（`radio-webgl` 6 项 + `radio-fallback` 1 项全绿）。
- **epub.js DOCTYPE 内部子集守卫**：`web/build.mjs` 增加 esbuild 插件，按上游 PR #1421 在解析前为 `<!DOCTYPE html[]>` 补空格（锚点消失即构建失败）；新增 `/doctype-subset.epub` 夹具与回归用例。本机 Chromium 159 未复现失败，守卫保留以覆盖不同 WebView2 运行时。
- **跳转后 15 秒「回到原处」临时条**：目录 / 搜索 / 书签 / 明信片跳转后，页面底部出现可回到原 CFI 的临时条；Esc、翻页或 15 秒后消失，不进入专注模式工具条，不新增常驻控件（Readest 模式）。
- **阅读面排版纪律**：版心改为 `min(var(--glow-width), 44em)`（clreq 行长上限 48 字）、`text-wrap: pretty`、`overflow-wrap: break-word`（不再腰斩英文单词）。
- **WebView 无障碍**：`#margin-markers` 补 `role="group"`（ARIA 禁止给 generic 元素命名）；`#footnote-btn` 补 `aria-controls="footnote-card"`。
- **电台调频盘可访问性**：PageUp/PageDown 跳到上/下一个电台（无电台时回退 ±1.0 MHz），`aria-valuetext` 带上 0.6 MHz 吸附半径内的台名，换台时通过 `aria-live` 播报「已锁定 …」。
- **第二轮全网研究**：12 份并行增量报告 + 落地总纲见 `docs/research/round2/`；设计 Skills / MCP 的升级与安装结果见 `docs/research/round2/R08-install-report.md`。

### Added & Improved (2026-12-18, online book discovery)

- **书海（在线找书）**：书房 → 找书 → 第 5 个标签「书海」（原 4 个标签的索引与顺序不变，不新增侧栏项、不新增首屏常驻项、不改动移动三底栏，书房首屏预算仍为 ≤ 6）。页面含静态窗景图（`aria-hidden` 装饰，不新增强调色）、搜索表单、常显的范围 / 许可 / 是否联网角标、行式结果（来源 / 许可 / 格式 / 大小常显，每行一个主操作）、覆盖式信笺抽屉（`role="dialog"` + `aria-modal` + 焦点陷阱 + `Esc` 还焦 + 模态内焦点回收，结果区始终单列）、空 / 错 / 加载三态原位静态骨架、来源笺与收书篓底部状态条。
- **下载只在信笺内发起**：进度增量更新不重建按钮；取消清任务且不产文件；失败给中文原因与重试；完成显式「立即阅读 / 已收入书房 / 再次下载」，**不自动跳转、不抢背景焦点**；`RateLimited{retry_after}` 与 `HumanVerificationRequired` 只提示、不重试、不伪装。
- **来源透明与 provenance**：书卡 / 信笺 / DB（`book_json`）/ 备份边界全链路；目录快照登记来源、日期、许可、可重算的 SHA-256 与商标；**未核验来源的书不默认进 E2EE 同步与备份**（`source` 为空的既有书照旧同步）。
- **门禁与加固**：在线搜索 / 下载在网络加固与 `DESIGN.md` v2.4 未同时完成前于命令层硬禁用并返回中文错误（附负向单测）；量化门槛为单文件 ≤ 32MB、解压总量 ≤ 100MB、重定向 ≤ 3 且逐跳重验、仅 HTTPS（dev 回环例外）、连接 ≤ 10s、总 ≤ 45s。Bridge v1 保持零漂移。

### Docs & Compliance (2026-12-18)

- **`DESIGN.md` v2.3 → v2.4**（就地修订，v2.3 条目与编号全部保留）：新增 §1.2「书海入口」、§3.1 标签数量修订与 §3.4「书海 · 在线找书」。
- **`docs/UI_TRIAGE_CONTRACT.md`**：§1 书房预算表补「找书展开后标签为 5 项、书海不占 6 项预算」；新增 §5「书海（M2）非回归项」S-01…S-13。
- **`docs/ONLINE_BOOKS_INTEGRATION.md`**：新增 §0「M2 实施修订」（适配器收窄、同步 trait 签名、`netguard` 加固、`BookSource` / `import_epub_bytes_with_source` / 同步默认排除未核验源、硬禁用门禁函数）。
- **`docs/ONLINE_BOOKS_RESEARCH.md`**：追加「2026-12-18 复核」，记录实测证据并给出「PG OPDS 搜索不可程序化使用」的明确结论与替代方案。
- **`docs/ROADMAP.md`**：新增第 8 节「M2 书海：进行中 · 门禁清单」。**`README.md`**：功能列表补「书海（在线找书）」、合规边界与门禁说明。
- **合规收窄（如实记录，未美化）**：Project Gutenberg `robots.txt` 有 `Disallow: /ebooks/search`，`policy/robot_access.html` 声明站点仅供人类、自动化访问会封 IP，例外只有镜像 / `robot/harvest` / 机器可读目录数据。因此生产**不请求** PG 的搜索 OPDS、`/ebooks/{id}.opds` 与单书文件，只用公共领域机器可读目录 `pg_catalog.csv`（本地缓存 + 本地检索），取书一律 `ExternalBrowser`。Open Library 仅元数据，中文维基文库走官方 MediaWiki API，用户自建 OPDS 照旧。**不接入 Z-Library 及其镜像。**
- **未决项**：Wikimedia 与 Open Library 的 UA 政策要求带联系方式，项目尚无公开仓库地址与联系邮箱，默认 UA 保持诚实且不编造；未核验源同步的 opt-in 粒度待定。

### Fixed & Improved (2026-12-18, M2 open items)

- **进度条 SSOT 收敛（改规格，不改代码）**：`DESIGN.md` §3.4.7 的「进度推进」行改为「下载为单次取数，**不显示进度条、不显示百分比**（禁假进度）；只显示『下载中…』状态文字 + 可取消；完成 / 失败 / 取消各自给出明确文案」；同步删除 §3.4 里其它 `aria-valuenow` 措辞，并收敛 §3.4.6 收书篓与 §3.4.9 的相关表述（实现只有状态文字 + 「先不收了」取消）。
- **唯一主操作**：信笺内**只有一个主操作**「下载到书架」（移除「下载后立即阅读」）；「立即阅读」只在下载完成后出现，且是唯一会打开阅读器的动作。`DESIGN.md` §3.4.4 与 §3.4.7 已按实现收敛。
- **UA 联系方式（可选设置项，默认留空）**：设置里可填联系邮箱或 `https://` URL，非空且合法时拼进 User-Agent（`GlowReading/2.1 (+local desktop client; contact: <…>)`）；留空或非法时保持默认诚实 UA，不编造。项目方尚未提供公开仓库 / 邮箱，因此默认留空。
- **自建 OPDS 的额外下载主机**：目录与 EPUB 文件不在同一主机（反向代理 + NAS 等）时，用户可在「OPDS 书源」里额外登记下载主机；`resolve_download` 的主机白名单 = 书源主机 ∪ 额外下载主机；未登记的主机一律拒绝。
- **代理 DNS 信任开关（默认关）**：环境变量 `GLOW_TRUST_PROXY_DNS=1` 且系统已配置代理时，跳过「解析结果 IP」这道校验；字面量 IP、协议、逐跳重验、主机白名单、自建书源主机钉住全部保留。默认（关）时只放行 fake-IP 段 `198.18.0.0/15`。
- **未核验来源参与同步 / 备份的 opt-in（默认关）**：设置 → 同步与备份新增开关；默认排除 `source.is_some() && !source.verified` 的书，打开后纳入；`source` 为空的既有书行为零变化。
- **维基文库检索降噪**：稳定排序把「像书」的条目排前（判据：`作者：`、典籍特征标题、正文长度）；不像书的条目**不丢弃**，只在摘要前加「（可能非书籍条目）」标记，由用户自行判断。
- **core provenance 双语**：来源名 / 许可等 provenance 展示文案按 locale 双语提供，界面只显示当前语言。
- **文档同步**：`docs/ONLINE_BOOKS_INTEGRATION.md` §0（新增 §0.6 取数纵深防御 `fetch_ready_ticket_in(registry, ctx, ticket)` 与检索降噪；§0.1 / §0.3 / §0.4 同步四个新能力）、`docs/ROADMAP.md` §8.1 / §8.3（未决项清零，仅保留项目方公开仓库 / 邮箱等待决）、`docs/UI_TRIAGE_CONTRACT.md` §5 新增 S-14…S-17。

## [Unreleased]

### Fixed & Polished (2026-12-18, healing reading audit)

- **Paged reading no longer blanks after a page turn**: in-place paged reflow now dispatches `append`/`prepend` to `epub.js`'s default manager, so crossing a chapter boundary keeps the new iframe instead of clearing the stage (`web/src/reader.ts`). Added a Playwright regression covering scrolled→paged→cross-chapter turns.
- **No permanent horizontal scrollbar under prose**: the continuous stage hides `overflow-x` while still allowing programmatic `scrollLeft` for paged columns; highlights, location and mode switches remain anchored (`web/src/reader.css`, `reader.ts`).
- **Chinese PDF import restored**: Type0/Identity-H PDFs often emit two-byte CIDs as literal strings, not hex; literal strings now decode through the full ToUnicode CMap, with a byte-marker collision removed and a regression test (`crates/core/src/formats.rs`). DOCX imports without core title metadata now use their first H1 as the book title.
- **Reading progress semantics & focus mode**: `<progress>` mirrors explicit ARIA numeric values; entering focus mode clears any open drawer and a subsequent Esc exits focus in one step.
- **Accessibility tree**: reading-tool cards, sidebar ambient capsule/radio/settings triggers, shelf book rows/book menus and companion controls expose button roles and localized names; the reading-tools drawer cards are now reachable by screen readers.
- **English layout**: shortcuts cheat-sheet rows wrap without collisions, sidebar brand fits ("Glow"), built-in author/format names and radio/TTS engine labels localize in English, and AI/sync guidance points to the real Settings tab names.
- **Shelf truth & polish**: the resume card shows the real opening of the current chapter when a verified boundary sits at offset 0 (and still refuses conflicting unverified excerpts); scene art reads at 20% light / 13% dark as a soft watercolour window; fallback covers gain a spine and typographic initial.
- **Reading time, soundscape labels, bookmarks**: ordinary foreground reading now records to `reading_sessions` when leaving the reader, losing focus or closing the window (timer-free, 60-second carry, no double count with the focus timer); mix recipes clear the stale single-track preset and display their localized recipe name; new bookmarks are labeled with chapter and percentage.
- **Quote card & ticket PNGs**: geometric quotation marks replace a missing decorative glyph, seal glyphs use real CJK UI fonts at 600 weight, short excerpts are vertically balanced, and the note callout hugs its content (verified by re-rendered PNGs and unit tests).
- **Research & toolchain**: 9 parallel research briefs + synthesis live in `docs/research/`; global Pi skills `frontend-design` and `ui-ux-pro-max` installed; local Playwright MCP and Chrome DevTools MCP configured and verified with `pi-mcp-adapter doctor` (telemetry/CrUX disabled).

### Added & Improved (2026-12-17, healing radio + UI revamp)

- **Eight new WebGL2 healing scenes** (`web/src/radio/shaders/healing.ts`, `web/src/radio/scenes.ts`): `aurora_veil` 极光帷幕 · `firefly_glade` 萤火林间 · `mist_shafts` 晨雾光束 · `snowfall_hush` 落雪无声 (re-uses the rain pane's persistent wipe mask, so a finger wipes the frost) · `sakura_drift` 樱落 · `ink_wash_hills` 水墨远山 · `tide_lull` 潮汐 · `jellyfish_drift` 深海水母. Every scene is a single full-screen fragment program over the mipmapped backdrop (no new texture, framebuffer or uniform block), with a cheap path for software rasterisers (`lowSpecStage()`), a Canvas2D stand-in, reduced-motion stills that look complete on their own, and a 24 px feather around the lyric card so the text always wins.
- **The effect is the hero again**: the "media-first" doctrine that thinned every scene to a veil over a station picture is reversed. A real picture now yields (dimmed, slightly desaturated, softened by the `mist` slider) while rain drops, embers, fluted glass, point clouds and the new healing scenes render at full strength. This restores the look the rain pane had before the performance work and is the single biggest change in this release.
- **A paused radio keeps breathing**: pausing the audio no longer freezes the stage into a still. The window animates at 45 % time scale and repaints at ~20 fps (audio reactivity is off, the video backdrop stays paused); reduced motion, the freeze toggle, a parked stage and a hidden page still stop everything.
- **GPU back-pressure**: the renderer fences every frame (`fenceSync` + `clientWaitSync`) and never queues a new frame while the previous one is still in the pipeline, so a slow or software rasteriser can no longer accumulate a command backlog that stalls the WebView.
- **Console**: the scene list is grouped (治愈窗景 / 粒子与光) and scrolls on its own, so the sliders stay reachable with 24 presets.
- **Reader ambient light**: a slow window light drifts over the paper edges (`#ambient-light`); the reading column stays untouched and the animation is disabled under reduced motion.

### Fixed

- **Flat radio stage**: station artwork no longer suppresses the scene (see above); the rain pane carries its full drop field, fog and water relief again, `hearth_ember` keeps its plume and hearth wash, `moonlit_caustics` keeps its fluted glass, and the point cloud keeps 72 % of its points.
- **Scene ids** are registered in every place that matters (`RadioSceneKind`, `resolveRadioScene`, `valid_radio_scene`, the console, i18n and the Canvas2D fallback), and the renderer's point-cloud guard now routes any registered single-pass scene away from the dust preset.

### Added & Improved
- **Pure Glass Stage + Glass Chrome (Mineradio-inspired design language)**: The Radio stage is now pure by default — new `pure` backdrop (near-black pane, one soft lamp glow, slow diagonal glass sheen, sub-pixel grain) and the whole chrome (lyric card, right toolbar, FM ribbon, top pills, console, hint) shares one glass recipe with a per-surface inline SVG displacement filter that produces real RGB chromatic dispersion at the bevel (`web/src/radio/glass.ts`). Design/interaction analysis and the licence note live in `docs/MINERADIO_VISUAL_ANALYSIS.md`; no Mineradio code or assets were copied.
- **Point Cloud Stage with 11 Built-In Presets** (`web/src/radio/shaders/pointCloud.ts`, 36,864 instanced additive quads): `dust_particles` 星尘 (sparse field + one slow dust current) · `cover_mosaic` 封面粒子 (the backdrop rebuilt from points on a dimmed stage) · `star_river` 星河 (five crisp ribbons) · `eclipse_halo` 月蚀圣环 · `neon_drizzle` 雨幕霓虹 · `prism_flock` 折光蝶群 · `abyssal_bloom` 深海绽放 · `sonic_topography` 音域回响 · `vinyl_orbit` 唱片 · `tunnel_drum` 滚筒 · `planet` 星球, plus `pure_glass` 虚空. Switching presets morphs the same cloud (~0.9 s, wall-clock based), pointer movement adds parallax and a repulsion ripple, and everything is driven by the audio telemetry. The vinyl and planet presets park themselves left of the lyric card so their focal part is never hidden behind it.
- **Station "Auto" Mapping**: `随台自动` now picks `vinyl_orbit` for 本地磁带电台 (`local-tape-fm`) and `planet` for 深空助眠 (`deep-space-sleep`); custom stations hash across all nine non-media presets (Rust `station_default_scene` and the WebView `SCENE_POOL` stay in lock-step).
- **Preset Card Grid, Hotkeys & Density Tiers**: the console opens with a 2-column grid of 16 scene cards (`auto` + 15 presets, name + one-line description); `[` / `]` cycle scenes, `G` toggles glass dispersion, and particle density has three tiers (细腻 / 均衡 / 节能) persisted in `localStorage`.
- **Low-Spec Doctrine for the Glass**: software rasterisers (SwiftShader / llvmpipe), `prefers-reduced-motion`, a struggling render governor (`renderScale < 0.8`) and the user's own choice all fall back to the plain frosted filter; while the doctrine holds the dispersion toggle is disabled and the pressed state always shows the mode that is really on screen. `getDebugSnapshot().softwareGl` reports the detection.
- **Rain Glass Rewritten as a Faithful "Heartfelt" Port** (`web/src/radio/shaders/rainGlass.ts`): The Radio rain scene now reproduces the Shadertoy classic instead of the previous flat bokeh discs. Lingering beads (`40x40` hashed grid), two scrolling layers of drops that linger, gather and slide (`Saw` timing) with tapered wiped trails and leftover beads, a cheap finite-difference refraction normal, and mip-filtered drop interiors (no sawtooth aliasing at the rim). Fog is a continuous mip-LOD blur that drops, trails and finger wipes cut clean through; the milky veil, grey mist tint and micro-bead noise that made the pane look dirty are gone. Slider mapping: `intensity -> rain amount`, `mist -> fog`, `refraction -> distortion`, with audio only nudging the rain amount (WCAG 2.3.1 safe).
- **Dual-Tone Light Field** stays available as a backdrop, now as two low washes of light over the pure stage's near-black floor with a thin specular seam (light behind smoked glass) instead of two opaque fills; uploaded images / MP4 are shown as authored (no colour cast, no dimming veil). "Clear custom backdrop" and backdrop-load failures now fall back to the pure glass stage.
- **Canvas2D Fallback Parity**: The no-WebGL fallback draws the same pure stage / light field and a simplified point cloud for every preset.

### Fixed
- **Dirty Particle Look**: the old `dust_particles` scene painted the backdrop as 19,200 translucent discs plus large bokeh over the photo; `hearth_ember` and `moonlit_caustics` lost their brown haze, bokeh discs and grey flute bands. All three are now fine additive points / thin filaments on a clean stage, and the fluted-glass refraction of `moonlit_caustics` only engages when a real image or video sits behind the pane (on the pure stage it produced dirty vertical bands).
- **Muddy Fluid Backdrop**: the dual-tone fluid painted two opaque fills, so the glass chrome in front of it turned into a flat tinted slab; it is now a dark light field under the same near-black floor as the pure stage.
- **Console Overlap**: the fx console is vertically centred between the top bar and the FM ribbon instead of covering the top-right pills.
- **Slow-Machine Robustness**: the video backdrop readiness probe grew from 3s to 10s (a blocked main thread no longer discards a valid MP4), software rasterisers draw a thinned point cloud without dispersion (frame time on par with the other scenes), and the first-entry hint stays 5s so it can actually be read. The  Playwright project timeout is 300s for software-GL machines.
- **Black Frame After Governor Resize**: Changing the adaptive render scale cleared the WebGL drawing buffer without repainting; the frame is now redrawn immediately. Extremely slow frames (software GL) converge to a lower scale in a few frames instead of twenty.

### Fixed (2026-12-09, radio stage polish)

- **Upside-down backdrops**: every station / custom image backdrop was uploaded upside down. `UNPACK_FLIP_Y_WEBGL` is ignored for `ImageBitmap` sources, so the flip now happens at decode time (`createImageBitmap(blob, { imageOrientation: 'flipY' })`, with a flipped-canvas fallback). Covered by a new Playwright regression (`station artwork is drawn upright`) that renders a half-white / half-black probe and asserts the top of the stage shows the top of the picture.
- **Media-first stage**: when a real picture or video is the backdrop the artwork is now the hero. The stage is no longer dimmed to 20% behind point presets; the point cloud thins into a sparse veil; `hearth_ember` keeps a low, sparse plume and drops its brown wash; `moonlit_caustics` drops the blocky fluted-glass bands; `rain_glass` carries fewer drops and almost no steam. The lyric card is desaturated into smoked glass instead of a colour smear, and the top pills / FM ribbon stay legible on bright daytime artwork.
- **First click on 电台**: the radio WebView is pre-warmed ~0.9s after launch, and while it warms up the app shows a new-version boot stage instead of the legacy GPUI radio page. The WebView is parked off-screen (never hidden) so revealing it no longer flashes a black frame, and the stage assets are served with `Cache-Control: no-store` so an updated binary can never show a stale page.
- **Chrome harmony**: the FM ribbon is now a slim glass pill with a bare ruler dial, the idle top bar keeps its controls readable, and the pills / ribbon carry a smoked tint plus a soft text shadow.

## [2.1.0] - 2026-12-03

### Added & Improved
- **CJK Typography Clarity & WCAG AA Contrast**: Eliminated sub-11px UI text across the desktop GPUI shell, upgraded font weights/contrast on light themes, made custom theme switcher scrollable, and synchronized full ZH-CN / EN-US localization across theme descriptions, reading spaces, and WebView Zen bar `aria-label`s.
- **Native Micro-Interactions & Focus Ergonomics**: Refined GPUI modal backdrop occlusion (`.occlude()`), pointer tracking scope for companions, and WebView Zen mode focus bars (`inert`/`hidden` outside focus mode, button-only `pointer-events`, edge re-entry reset, `F6`/`Alt+Z` keyboard entry, and `reduced_motion` support).
- **Bridge Contract SSOT & Type Safety**: Single-source-of-truth Rust ↔ TypeScript bridge definitions (`ZenAction`, `search_id`, `cancelled`) generated via `ts-rs`.

### Fixed
- **WebView2 & Reflow Reliability**: Deferred reflows and iframe style injection when the reader WebView is hidden (`document.hidden` / `0x0`), remounted `epub.js` renditions cleanly across `paginated` ↔ `scrolled` mode switches, anchored `ContinuousViewManager` scroll positions on remount, and added transient srcdoc stall recovery.
- **Synchronous Search Cancellation**: Propagated whole-book search cancellation (`search_id` + `cancelled`) from both host commands and reader keyboard turns so the desktop search button re-enables immediately without closing the drawer.
- **CI, Packaging & Smoke Hardening**: Added Linux `.deb` + Windows NSIS installer packaging, deterministic `glow-e2e` loopback/restart integration tests, and dual-path (wide + narrow) Windows native smoke verification.

## [2.0.0] - 2026-11-28

Glow Reading 2.0 is a ground-up evolution into a complete **Local-First Healing Reading Sanctuary** across Windows, macOS, and Linux, backed by SQLite + FTS5, Zero-Knowledge E2EE Sync, multi-format eye-care reflow, and a shared mobile companion FFI core.

### Added

#### Architecture & Local-First Storage (Phase 0)
- **SQLite (WAL) + FTS5 Persistence (`glow.db`)**: Seamless automatic migration from legacy `state.json` (preserving `state.json.v1.bak`), storing books, colored highlights, bookmarks, mood/echo journal entries, reading sessions, and full-text memory index (CJK Bigram + BM25).
- **Strict Secret Isolation (`secrets.json`)**: AI API keys, GitHub sync tokens, and E2EE recovery passphrases stay strictly on-device and never enter `glow.db`, sync snapshots, backups, or diagnostic reports.
- **Compliance & Asset Hygiene**: Removed all third-party IP/brand names, unverified TTS endpoints, and third-party radio URLs in favor of 100% original / verified public-domain content and procedural audio synthesis.
- **Modular Desktop Architecture**: Refactored the desktop GPUI app into focused submodules (`crates/desktop/src/app/*`) and added cross-platform release pipelines (Windows ZIP/NSIS + Authenticode, macOS arm64/x86_64 DMG + Developer ID/Notarization, Linux x64 `.tar.gz`, and `latest.json` update manifest).

#### V1.0 Core Experience (Phase 1)
- **3-Axis Calm Information Architecture & 30s Onboarding**: Gentle first-run guide with theme/soundscape sampling and zero account wall.
- **10-Book Built-In Public Classics Shelf (微光公版馆) + OPDS 1.2**: Ready-to-read classical and original works with mood/category filters, plus OPDS 1.2 open catalog support (Calibre / Komga / Kavita).
- **Margin Footnotes & Cross-Book Memory Recall**: Offline literary/philosophical dictionary (expanded to **112 entries**) + local SQLite FTS5 cross-book memory resonance.
- **Anti-Anxiety Journal, Completion Ceremony & Theme Previews**: Monthly quiet reading calendar (no streak guilt), Cross-Time Rediscovery postcards, HD completion ticket PNG export, journal privacy lock, and safe `.glowtheme` pre-import preview with WCAG contrast check.

#### V1.5 Reading Ecosystem (Phase 2)
- **Pure-Rust Multi-Format Reflow Engine**: Native import for **EPUB, TXT (UTF-8 / GB18030), Markdown, HTML, Word (`.docx`), and PDF (`.pdf`)** with `FlateDecode`, `ToUnicode` CMap, UTF-16BE metadata, **academic two-column layout detection & natural reading-order reflow**, repeated running header/footer stripping, and heading-aware chapter splitting.
- **Slow-Read Inbox**: Distraction-free web article clipper, RSS 2.0 / Atom 1.0 subscriptions, offline curated demo feed, and selective **Weekend Slow-Read Digest** EPUB compiler.
- **Knowledge Export & Custom Covers**: One-click export to **Obsidian Vault**, single-book Markdown, and **Notion CSV**, plus custom book cover replacement.
- **Full ZH-CN / EN-US Bilingual UI**: Instant language switching across shelf, reader, drawers, journal, settings, modals, and WebView selection toolbar.

#### V2.0 Deep Privacy, Resilience & Mobile Core (Phase 3)
- **Zero-Knowledge E2EE Multi-Device Sync**: Lossless 3-way merge (with deletion tombstones) over **GitHub Private Repo** or **Local Sync Folder** (iCloud / OneDrive / Jianguoyun / Syncthing), encrypted locally via `PBKDF2-HMAC-SHA256` (150,000 iterations) + `AES-256-GCM` with 24-character recovery key (`GLOW-XXXX-XXXX-XXXX-XXXX`), sanitized commit messages, and downgrade protection.
- **Local Health Diagnostics & Encrypted Full Backup Center**: `PRAGMA quick_check`, FTS5 index rebuild, `VACUUM` + orphan folder cleanup, portable `.glowbackup` full archive export/lossless restore (auto-encrypted when recovery key is set), and zero-PII sanitized diagnostics `.json`.
- **Mobile Companion C-ABI FFI Bridge (`crates/mobile-ffi`)**: Zero-extra-dependency panic-safe C-ABI + JSON-Envelope library (`rlib` / `cdylib` / `staticlib`) with `include/glow_mobile.h` for iOS (Swift), Android (Kotlin/JNI), and Flutter (`dart:ffi`).
- **Pre-Release Polish**: On-demand quiet update checker (`latest.json`, HTTPS-verified, zero startup nag, zero telemetry), bilingual Keyboard Shortcuts Cheat-Sheet (`Ctrl+/` / `⌘+/` / `F1` / sidebar `?`), and strict `cargo clippy --workspace --all-targets -- -D warnings` CI enforcement.

### Upgrade Notes (from v0.1.5)
- Existing v0.1.5 users keep all books, highlights, and journal notes automatically on first launch (`state.json` is migrated into `glow.db` and backed up to `state.json.v1.bak`).
- Recommended: after upgrading, open **Settings → Local Health Diagnostics & Full Backup Center** to export a `.glowbackup` snapshot and optionally generate a Zero-Knowledge E2EE recovery key.

## [0.1.5] - Initial Desktop Preview
- Initial GPUI Kit + `epub.js` desktop reader prototype with local shelf, themes, ambient soundscapes, and JSON state storage.
