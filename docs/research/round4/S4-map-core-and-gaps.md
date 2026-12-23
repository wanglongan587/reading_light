# 微光阅读 · 代码侦察报告（S4：core 能力地图 / 未接线清单 / 34+1 可达性）

只读侦察，未改任何文件、未做 git 操作。行号均为 `E:/reading_light` 当前工作区（main，第四轮 13 lane 合并后）的实测行号。

## 0　结论摘要

- `crates/core/src` 33 481 行、28 个模块，**没有一处 `todo!()` / `unimplemented!()` / `FIXME`**；唯一的 "stub" 是单测用的回环 HTTP stub（`netguard.rs:958`）与 TTS 离线标签（`tts.rs:679`）。core 层的"缺口"不是函数缺失，而是**能力已实现但未在桌面/正文侧接线**，或**规格要求的语义没有对应实现**（示范书统计排除、锁态通知面、600ms 斜坡）。
- 第四轮评审的 P0-2（旅程锁态取数）、P1-1/P1-2/P1-3 的一部分（tts 条专注态隐藏、名称随语言切换、a11y `tts_bar` 扫描、提示双语、`#tts-bar-sleep` role）**已经在当前代码里修好**，不要再当待办；CHANGELOG 的「未上线 / 已知差距」比代码现状略保守。
- 真正仍缺的是 6 项：书摘卡三模板 + 长图 UI 接线、听书 600ms 压低斜坡、示范书「翻开前不计入阅读史/统计」、手账锁态通知面（无任何通知实现）、旅程导出（已裁决放弃）、Mica（已裁决默认 Opaque）。
- 34+1 项能力里，**只有 1 项完全无界面入口**（书摘卡模板，N-12）；其余入口存在，差异集中在"绕路 / 只在特定条件可达 / 平台落差"。

---

## A　`crates/core/src` 能力地图

| 模块（行数） | 对外能力 | 完整度 / stub | 关键类型与函数 |
|---|---|---|---|
| `bridge.rs`（1581） | Rust↔WebView 冻结 v1 契约：正文 11 命令 / 15 事件 + 电台信封 + TS 绑定生成 | 完整；`BRIDGE_PROTOCOL_VERSION=1`（`:6`）。已按三条件追加可选字段 `BridgeTheme.book_style`（`:69`）、`Locate.pulse`（`:163` 附近）、`TtsHighlight` 6 可选字段、可选事件 `TtsControl`（`:226`/`:258`） | `BridgeCommand`（`:131`）、`BridgeEvent`（`:258`）、`render_typescript_bindings()`（`:549`）、`parse_event()`（`:617`）、`parse_radio_event()`（`:746`）、`sanitize_radio_font_family()`（`:353`） |
| `db.rs`（1139） | SQLite（rusqlite bundled）状态与 FTS5 记忆索引、阅读会话聚合、健康检查 | 完整；`SCHEMA_VERSION=2`（`:10`）。`memory_fts` 排除 demo 模板回复（有单测 `store.rs:2874`） | `Database::open/load_state/save_state`（`:37`/`:211`/`:297`）、`search_memories(_filtered)`（`:452`）、`recall_related_memories(_filtered)`（`:502`）、`monthly_reading_summary`（`:586`）、`session_window`（`:617`）、`integrity_check`（`:676`）、`optimize_and_rebuild_fts`（`:703`） |
| `store.rs`（3136） | 状态真源：书/划线/书签/手账/票根/OPDS·RSS 源/主题/密钥/阅读会话；原子写盘 | 完整；`CURRENT_STATE_VERSION=2`（`:14`）。**无 demo/示范书排除标记**（见 B-3） | `Store`（`:27`）、`validate_state`（`:238`）、`atomic_write`（`:1486`）、`add_highlight(_styled)`（`:633`）、`complete_book(_with_target)`（`:1056`/`:1069`）、`record_session`（`:803`）、`add_opds_feed*`（`:1236`）、`load_secrets/save_secrets`（`:461`/`:469`） |
| `library.rs`（1141） | EPUB 解包/打包、路径安全、规范化、TXT/MD/HTML/DOCX/PDF 分派导入、编码切换 | 完整；解压上限 `MAX_ARCHIVE=100MB`（`:13`） | `safe_path`（`:15`）、`unpack/pack`（`:24`/`:56`）、`normalize_epub`（`:353`）、`text_epub`（`:449`）、`prepare_book(path, encoding)`（`:521`）、`prepare_epub_bytes`（`:628`） |
| `catalog.rs`（438） | 内置「微光公版馆」静态书目 + 分类/心情筛选 + 入库 | 完整；≥10 本（单测 `catalog.rs:394`） | `CatalogBook`（`:7`）、`CATALOG_BOOKS`（`:209`）、`all_books/find/filter_by_category/recommend_for_mood`（`:332`–`:354`）、`Store::install_catalog_book`（`:372`，只写书 + 「微光公版馆」标签，**不写会话/进度**） |
| `online.rs`（5614） | 「书海」在线找书：门禁、Provider 契约与白名单注册、限速/熔断/TTL 缓存、搜索/详情/下载 | 完整且加固；`ONLINE_HARDENING_COMPLETE=true`（`:28`）、`DESIGN_SSOT_VERSION="2.4"`（`:30`）。4 个合规 provider：wikisource / gutenberg / openlibrary / user-opds（`:2092`/`:2555`/`:2928`/`:3296`）。大量 `cfg_attr(not(feature="network"), allow(dead_code))` 属特性门控，非缺口 | `online_gate()`（`:69`）、`Provider` trait（`:430`）、`ProviderRegistry::register`（`:726`）、`search_all/detail/resolve_download`（`:930`/`:957`/`:1018`）、`fetch_ready_ticket(_in)`（`:1158`/`:1244`）、`TokenBucket`/`CircuitBreaker`/`TtlCache`（`:464`/`:501`/`:556`） |
| `opds.rs`（350） | OPDS 1.2 解析、预设源、URL 解析、下载、探测 | 完整；无 `network` 特性时 `fetch_feed`/`probe_feed` 返回明确错误（`:258`–`:264`），非 stub 掩盖 | `OpdsEntry/OpdsFeed`（`:5`/`:16`）、`preset_feeds`（`:22`）、`parse_feed`（`:71`）、`fetch_feed_with_policy`（`:169`）、`download_epub_with_policy`（`:204`）、`probe_feed_with_policy`（`:235`） |
| `rss.rs`（464） | RSS 2.0 / Atom 解析、单篇转 EPUB、周末小报合订、离线示范流 | 完整 | `RssFeed/RssItem`（`:9`/`:17`）、`parse_feed`（`:70`）、`item_to_epub`（`:241`）、`compile_weekend_digest`（`:266`）、`demo_slow_read_feed`（`:354`） |
| `clipper.rs`（710） | 网页剪藏：可读正文提取、阅读时长估算、转 EPUB | 完整（html5ever + rcdom） | `ClippedArticle`（`:11`）、`estimate_reading_minutes`（`:431`）、`extract_readable_article`（`:466`）、`article_to_epub`（`:562`）、`fetch_and_extract_with_policy`（`:632`）、`fetch_to_epub`（`:660`） |
| `dictionary.rs`（832） | 离线纸边注脚词典（文言词/成语/英文阅读词汇） | 完整；条目数 ≥110（单测 `:790`，规格写 112 词条） | `DictEntry`（`:4`）、`ENTRIES`、`entry_count()`（`:691`）、`lookup()`（`:696`） |
| `tts.rs`（769） | 听书：音色表、运行时配置、缓存统计/清理、OpenAI 兼容合成 + 系统离线合成、电台合成 | 完整，但**整个模块在 `network` 特性下**（`lib.rs:32`）；`SystemNativeTtsProvider` 在非 Windows 走平台实现。**无 600ms 斜坡**（斜坡常量在桌面 `tts.rs`，见 B-2） | `VoiceOption/VOICES`（`:12`/`:51`）、`TtsRuntimeConfig`（`:128`）、`cache_stats/clear_cache`（`:312`/`:330`）、`TtsProvider` trait（`:362`）、`OpenAiCompatibleTtsProvider`（`:370`，SHA-256 磁盘缓存）、`synthesize_with_config`（`:511`）、`synthesize_for_radio`（`:538`） |
| `mood.rs`（1845） | AI 共读：心情回复、段落共读、注脚、完读信、书籍伴读、连接测试、JSON 解析与防剧透裁剪 | 完整，`network` 特性下（`lib.rs:21`）。含 BYOK + Ollama/LM Studio/llama.cpp 端点推断 | `generate*` 系列（`:73`–`:253`）、`build_spoiler_safe_*_payload`（`:103`/`:199`）、`test_connection`（`:460`）、`provider_display_name`（`:556`）、`parse_companion_json`（`:971`）、`finalize_companion_reply`（`:1135`） |
| `journal_prompts.rs`（168） | 手账空态提示：只从本机 FTS5 取最近真实划线 | 完整；`seen` 参数在生产调用点恒为 `&[]`（`mood_journal.rs:1059`）→ 「已提示过不再出现」是死路径（P2-6，未修） | `RECENT_HIGHLIGHT_LIMIT=8`（`:14`）、`recent_highlight_lines`（`:33`）、`usable_lines`（`:69`）、`pick_prompt_line`（`:87`）、`prompt_line_text`（`:92`）、`clip_line`（`:133`） |
| `journey.rs`（667） | 旅程五段数据聚合（开头句 / 书脊墙 / 时间河流 / 句子墙 / 写给明年） | 完整；纯只读 `State`，零绩效。**无导出函数**（grep `export` 0 命中，见 B-5）；**无示范书排除**（见 B-3） | `DensityTier`（`:20`）、`JourneySnapshot`（`:106`）、`has_reading_trace`（`:133`）、`finished_spines`（`:216`）、`reading_river`（`:245`）、`recent_sentences`（`:336`）、`opening`（`:371`）、`build_journey`（`:393`）、`spine_colors`（`:159`，P2-2 回落分支已补对比度复核） |
| `echo.rs`（289） | 回响：心情模板回复、demo 模板识别与隔离、票根标题清洗、手账 FTS 投影 | 完整；`respond()` 产物恒 `demo: true`（`:214`–`:240`），`passage_echo` 不塞古诗/预写感悟（`:206`） | `MOODS`（`:4`）、`quotes()`（`:16`）、`is_bundled_demo_quote`（`:37`）、`is_known_demo_template_reply`（`:43`）、`clean_ticket_title_parts`（`:62`）、`real_journal_reply/quotes`（`:118`/`:134`）、`journal_fts_projection`（`:164`） |
| `exporter.rs`（615） | 导出：单书 Markdown（可作用域）、Obsidian Vault、Notion 书单 CSV | 完整 | `ObsidianExportReport`（`:6`）、`BookMarkdownScope`（`:71`）、`render_book_markdown(_scoped)`（`:82`/`:91`）、`export_obsidian_vault`（`:225`）、`render_notion_csv`（`:363`） |
| `sync.rs`（973） | 无密钥同步快照 + 三向合并（墓碑、书/划线/书签/手账/会话/主题/声景） | 完整 | `SyncSnapshot`（`:12`）、`MergeReport`（`:57`）、`merge_state_with_snapshot`（`:330`） |
| `sync_client.rs`（1663） | 同步后端：GitHub 私有仓库（Contents/Blob API）+ 本地同步盘目录，可选 E2EE | 完整，`network` 特性下（`lib.rs:26`） | `SyncOutcome`（`:16`）、`test_github_connection`（`:95`）、`test_sync_connection`（`:143`）、`run_sync`（`:166`）、`github_get_snapshot/put_file`（`:485`/`:510`） |
| `e2ee.rs`（327） | 端到端加密：PBKDF2-HMAC-SHA256 + AES-256-GCM，AAD 绑定快照/书/备份资产 | 完整 | `ENVELOPE_FORMAT="glow-e2ee-v1"`（`:13`）、`DEFAULT_PBKDF2_ITERATIONS=150_000`（`:16`）、`passphrase_strength`（`:62`）、`generate_recovery_passphrase`（`:90`）、`encrypt/decrypt_bytes`（`:145`/`:187`）、`encrypt_snapshot`（`:229`）、`decrypt_or_parse_snapshot`（`:236`） |
| `netguard.rs`（1710） | 全部对外取数的唯一通道：HTTPS-only、SSRF（逐 IP 私网/环回/元数据/fake-ip）、手动逐跳重定向、流式限长、Content-Type 与魔数校验、拒收加密 EPUB | 完整；`pub(crate) mod stub`（`:958`）是**单测回环服务器**，非生产缺口 | `NetworkPolicy`（`:41`）、`parse_remote_url`（`:263`）、`resolve_host`（`:354`）、`validate_remote_url`（`:463`）、`guarded_get`（`:676`）、`verify_pdf_bytes/verify_epub_bytes`（`:767`/`:776`）、`probe_url`（`:941`） |
| `update.rs`（214） | 更新检查：清单 JSON 解析、语义版本比较、平台资产匹配 | 完整（不含下载/安装，只给下载页 URL） | `DEFAULT_MANIFEST_URL`（`:5`）、`UpdateManifest`（`:20`）、`parse_semver`（`:50`）、`is_newer_version`（`:61`）、`current_platform_keys`（`:69`）、`evaluate_manifest_json`（`:103`） |
| `theme.rs`（664） | 主题：色彩数学、对比度审计、严格校验、主题包预检/导入/导出/复制/删除 | 完整 | `contrast`（`:65`）、`derive_functional_border`（`:136`）、`ThemeContrastReport`（`:164`）、`audit_theme`（`:243`）、`validate/validate_strict`（`:254`/`:320`）、`inspect_theme_package`（`:344`）、`Store::{save_theme, import_theme, export_theme, copy_theme_asset, duplicate_theme}`（`:391`–`:485`） |
| `i18n.rs`（109） | 极小双语表：`Locale` + `pick(zh,en)` + 书目状态/心情/公版馆分类译名 | 完整但**只覆盖 core 侧少量枚举**；桌面与正文各有自己的 `tr()` / `t()`，不存在"core 未翻译"的缺口 | `Locale`（`:3`）、`pick`（`:37`）、`book_status`（`:44`）、`mood_name`（`:59`）、`catalog_category`（`:78`） |
| `segment.rs`（634） | 听书分句纯逻辑（中英混排、引号/括号/缩写/小数/省略号安全） | 完整；不依赖 `network`，任何构建可用 | `TtsSegmentKind`（`:10`）、`TtsSegment`（`:27`）、`plan_segments(text, max_chars)`（`:289`） |
| `book_context.rs`（2959） | EPUB 解析、CFI 解析与校验、防剧透上下文/已读边界、听书片段与 CFI 续播锚点、伴读提示与回复校验 | 完整，是 core 里最重的模块 | `ParsedEpubBook`（`:78`）、`parse_epub_book`（`:393`）、`resolve_cfi_in_epub`（`:782`）、`build_spoiler_safe_context`（`:936`）、`build_verified_passage_scope`（`:1067`）、`extract_tts_segments(_in)`（`:1176`/`:1187`）、`tts_position_cfi(_in)`（`:1273`/`:1283`）、`tts_segment_index_for_cfi(_in)`（`:1292`/`:1302`）、`build_companion_prompt`（`:1852`）、`verify_reply_within_read_boundary`（`:2238`） |
| `formats.rs`（1784） | Markdown / DOCX / PDF → 规范化 EPUB（PDF 含 FlateDecode、ToUnicode CMap、UTF-16BE 元数据、双栏与页眉页脚处理） | 完整 | `markdown_to_epub`（`:147`）、`docx_to_epub`（`:328`）、`pdf_to_epub`（`:1361`） |
| `model.rs`（1551） | 全部持久化类型与校验器（`Book`/`State`/`AiSettings`/`TtsSettings`/`SyncSettings`/`ReadingSession`/电台视觉参数等） | 完整；`State`（`:1441`）含 `reader_book_style`（`:1458`）与四类墓碑列表 | `Book`（`:11`）、`valid_shelf_status`（`:67`）、`AiSettings`（`:217`）、`SoundscapeMix`（`:304`）、`ReadingSession`（`:516`）、`words_per_minute`（`:585`）、`LocalSecrets`（`:799`）、`valid_highlight_color`（`:829`）、`valid_radio_scene`（`:857`）、`sniff_radio_bg_media`（`:958`） |
| `diagnostics.rs`（1000） | 健康诊断、修复优化、`.glowbackup` 导出/预检/恢复、脱敏诊断 JSON | 完整；备份包逐文件白名单，**不含** `journal-draft.txt` / `journey-next-year.txt` / `window-state.json` | `BACKUP_FORMAT="glow-backup-v1"`（`:18`）、`health_report`（`:133`）、`repair_and_optimize`（`:208`）、`export_full_backup`（`:247`）、`inspect_backup`（`:355`）、`restore_backup`（`:376`）、`render_sanitized_diagnostics_json`（`:507`） |
| （生成物）`tokens.generated.rs`（101） | 设计令牌 Rust 侧生成物 | 生成物，勿手改（AGENTS §0.3） | — |

---

## B　「规格里声明但实现缺失 / 未接线」清单

> 排序按「规格已明确要求 + 现状确证缺失」。已在本轮修好的条目列在 B 末「不要再当待办」。

### B-1　书摘卡三模板 + 长图导出：API 全在，UI 零入口（N-12，本轮最重的未接线项）

- 规格出处：`DESIGN.md:369-383`（§4.4「API 未接线」「当前只有 API，UI 未接线、无样张、对比度未人工复算，不得判为通过」）；`docs/UI_TRIAGE_CONTRACT.md:174`（N-12 五条放行条件）；`CHANGELOG.md:27`。
- 现状证据：`crates/desktop/src/quotecard.rs:2616`（`QuoteCardTemplate`）、`:2696` `render_template_png`、`:2705` `save_template_png`、`:2716` `render_long_png`、`:2725` `save_long_png` —— 全部带 `#[allow(dead_code)]`（`:2560`–`:2660` 整段注释「接线完成后可整体移除」）；生产调用点只有旧的两条：`crates/desktop/src/app/actions.rs:3087`（`quotecard::save_png`）与 `crates/desktop/src/app/features.rs:449`（`save_ticket_png`）；样张用例 `quotecard.rs:5306` `dump_quotecard_shots` 默认 `#[ignore]`（GATES §1 门禁 5 的 1 ignored）。
- 接入难度：中。改 `crates/desktop/src/app/{actions.rs,features.rs,modals.rs}`（书摘卡弹窗加模板选择 + 长图入口）、`quotecard.rs`（删 `allow(dead_code)`、`SAFE_MARGIN_Y:25`）、`crates/desktop/src/app/tests.rs`；不改 core、不改 Bridge（长图 3–8 条硬约束已在 API 内）。需复跑门禁 5 + 产出真实 PNG 并用 `read` 看图 + 人工对比度复算。
- 风险：接线即进入 DESIGN §8 第 11/22 项的可达面，零绩效回归（无条数/序号/日期/编号/面值）与夜色模板合成表面对比度必须人工核；`fit_block` 超 300 字仍省略号截断（R13 建议的「续页」未实现，`DESIGN.md:379`）会被评审抓。

### B-2　听书 600ms 压低斜坡：常量与策略都在，宿主无法按斜坡驱动

- 规格出处：`DESIGN.md:532`（§8 第 18 项「600 ms 压低斜坡未落地（声景侧只有布尔压低接口），本轮不当作已实现」）；`docs/UI_TRIAGE_CONTRACT.md:170`（N-08 未落地项）；`CHANGELOG.md:30`；`docs/lanes/GATES.md` §3.4、§5。
- 现状证据：`crates/desktop/src/tts.rs:21-30`（`DUCK_GAIN_DB=-12.0`、`DUCK_ATTACK_MS=600` 均 `#[allow(dead_code)]`，注释写明「落地需要声景侧暴露数值型压低接口」）、`:36` `duck_gain()`（dead_code）、`:40-70` `DuckEnvelope`（只有「立刻压低 / 停止后 1.2s 恢复」的布尔时序，无斜坡）；声景侧 `crates/desktop/src/soundscape.rs:282` `set_ducking(&self, active: bool)`（布尔）、`:1434-1435` 实际平滑是逐采样指数（系数 0.0012，约 19ms 时间常数，与 600ms 无关）。
- 接入难度：低-中。改 `crates/desktop/src/soundscape.rs`（`SoundscapeHandle` 增数值型目标 + 斜坡时长，`:1319` `duck_target` / `:1320` `smoothed_duck` 改为按时间常数计算）+ `crates/desktop/src/tts.rs`（删 dead_code，宿主下发目标/斜坡）+ `crates/desktop/src/app/features.rs`（调用点）+ 单测。
- 风险：声景改动触及音频线程与 `soundscape` 既有统计单测（门禁 5）；听感仍需人工试听（见 B-8）。

### B-3　示范短篇「翻开前不计入阅读史 / 旅程 / 统计」：规格已裁决，实现未改

- 规格出处：`DESIGN.md` §3.1 v2.5 就地修订（首行 `:3` 概述）；`docs/UI_TRIAGE_CONTRACT.md:173`（N-11「**待实现**：按裁决改『读这一段』的入库与阅读史写入（native lane）」）、`:181`；`docs/lanes/GATES.md` §3.12（裁决「本轮不接线、不改规格」）。
- 现状证据：`crates/desktop/src/app/shelf.rs:162-172` `demo_passage_book_id()`（已有则复用，否则 `install_catalog_book` 入库）、`:175-184` `open_demo_passage()` 直接 `Action::Open`（与普通书同路，会写位置/会话）；`crates/core/src/catalog.rs:372-386` 入库只写书与标签；`crates/core/src/journey.rs:216` `finished_spines` / `:245` `reading_river` 与 `crates/core/src/db.rs:586` `monthly_reading_summary` **都没有任何 demo/示范排除**（`journey.rs` 全文无 `demo`）。
- 接入难度：中。需在 `model.rs`/`catalog.rs` 给示范书一个第一方来源标记（已有「作者以『微光阅读』开头 / 标签『微光公版馆』」的弱判据，`shelf.rs:160-161`），并在 `journey.rs`、`db.rs`/`store.rs` 统计路径、桌面书房书列与月度日历里统一排除「未翻开」的示范书；改后须复跑门禁 3、5 与 N-09。
- 风险：示范书当前靠标题 + 作者/标签匹配（round4 P2-11 已部分修），加排除标记时容易与「读者自己导入的同名书」混淆；统计口径变更要保证旧 `state.json` 零回归（不改 schema 版本）。

### B-4　手账锁态通知面：只有规格，无任何通知实现

- 规格出处：`DESIGN.md:191`（§3.3 v2.5 ⑤「**待实现**：开启手账隐私锁后，系统通知、桌面提醒、桌面小组件与日历摘要一律不得显示手账正文、摘要、照片、条数或日期……本轮无通知实现，仅登记规格」）；`CHANGELOG.md:35`。
- 现状证据：全仓无系统通知 / 桌面提醒 / 小组件 / 日历摘要代码（`grep notify_rust|系统通知|desktop notification` 在 `crates/**` 0 命中；`app/modals.rs:4` 的 `render_floating_toast` 是应用内浮层，且 DESIGN 禁成功 Toast）。锁态防线目前只覆盖应用内：`crates/desktop/src/app/mod.rs:3398-3461` `invalidate_sensitive_state_on_lock()`（已清 `journey.note_saved/note_input`、`journal_prompt_line`、`journal_draft_disk`）、`crates/desktop/src/app/journey.rs:83-89`（锁态不读盘）。
- 接入难度：高（若无通知功能则只需"不实现即合规"；若要加通知，需新增通知模块 + 锁态判定 + 平台适配）。
- 风险：低（当前无通知 = 无泄露面），但一旦有人加提醒/小组件而漏掉锁态判定，就是 DESIGN §9.3 的隐私泄露否决项。建议在 AGENTS/契约里留一条"新增任何外发通知必须先过锁态"的门禁。

### B-5　旅程导出：已裁决放弃（不是待接线，是待改规格/文档）

- 规格出处：`DESIGN.md:326`（§3.6「**未落地**：导出**已放弃**」）；`CHANGELOG.md:28`（R15 §S4-9 与文件所有权）；`docs/UI_TRIAGE_CONTRACT.md:172`（N-09「**已放弃**：导出」）。
- 现状证据：`crates/core/src/journey.rs` 与 `crates/desktop/src/app/journey.rs` 全文无 `export`/`导出` 符号；桌面只写本机 `journey-next-year.txt`（`journey.rs:88-116` 附近读盘、锁态先判）。
- 接入难度：若要恢复需新增 core 导出 + 桌面入口 + 锁态/零绩效校验；当前**不建议**接线，应在 DESIGN §3.6 把「已放弃」写成明确的不做项（现在措辞是"未落地"）。
- 风险：文档口径与实现长期不一致会被规格审计重复记为缺口。

### B-6　Mica 材质：默认 Opaque，仅评估开关

- 规格出处：`CHANGELOG.md:29`（未上线 + 三条理由）；`docs/UI_TRIAGE_CONTRACT.md:176`（N-15「**未上线**：Mica」）；`docs/lanes/GATES.md` §5。
- 现状证据：`crates/desktop/src/main.rs:142-145`（`window_background` 仅在 `GLOW_MICA=1 && !GLOW_NO_MICA` 时为 `MicaBackdrop`，否则不透明）。
- 接入难度：高（需根层透明 + 与静态 Backdrop / 对比度基线 / 窗口状态恢复互斥问题一起解）。
- 风险：与 DESIGN §2.1 纸面体系、对比度门禁冲突；建议保持关闭，只把环境变量评估路径写清。

### B-7　声景「按设备采样率合成」：合成器支持，生产路径未接

- 规格出处：`DESIGN.md:532`（§8 第 19 项「合成器支持任意采样率；当前宿主固定 44.1 kHz 并由 rodio 重采样……不得声称产品已按设备采样率合成」）；`docs/review/round4-code-review.md` P2-4。
- 现状证据：`crates/desktop/src/soundscape.rs:11` `SAMPLE_RATE=44_100`、`:1354` 生产构造走默认、`:1361` `with_mix_handle_and_signals_at_rate` 只有单测调用。
- 接入难度：中（需从 rodio 设备取采样率并贯穿三处生产构造：`app/mod.rs`、`radio.rs` 两处）。
- 风险：中；规格已如实降级措辞，属"能力未接线"而非"规格未落地"。

### B-8　声景听感、调速器真机、窗口状态真机恢复、旅程/手账/书房原生截图：未验证（非未实现）

- 规格出处：`CHANGELOG.md:31`/`:34`/`:36`；`docs/lanes/GATES.md` §5；`docs/UI_TRIAGE_CONTRACT.md:181`。
- 现状证据：GATES §1 门禁全绿但 `quotecard` 样张 1 ignored；`docs/review/round4-visual-audit.md:336-340` 列出未验项（0 FPS、减动/强制颜色墨点形状、英文 locale、宽窄窗分支）；`docs/review/round4-code-review.md` 残余风险段。
- 接入难度：低（只做验证），但需要真机 / 真 GPU / 人工试听。
- 风险：这些是 DESIGN §9 的放行条件；不补证据就不能声称能力通过。

### B-9　其余已登记但影响较小的未接线 / 死路径

| 项 | 规格/评审出处 | 现状证据 | 难度 | 风险 |
|---|---|---|---|---|
| 电台内嵌字体在软件 GL 下卡 20–25s（只抬了测试超时） | `round4-code-review.md` P1-4；`CHANGELOG.md:37`；GATES §3.8 | `web/tests/radio.spec.ts` P1-13 `ready` 期限 60s；字体 13.8MB 未子集化 | 中（字体子集化 / 预热） | 真机 GPU 未验；不得改回 404 |
| 睡眠定时开着时每秒重发 `tts_highlight`（指纹含 `sleep_remaining_secs`） | `round4-code-review.md` P1-3 | `crates/desktop/src/tts.rs:81-88` `TtsBarSync` 含 `sleep_remaining_secs`（仍参与指纹） | 低（摘出指纹或 web early-return） | 高亮每秒重建、视觉闪动 |
| `ModalVoice::strike()` release 期间串音 | `round4-code-review.md` P2-1 | `crates/desktop/src/soundscape.rs:690-697`（先写 `self.spec` 再 release，未改） | 低 | 敲击间隔 <15ms 时串音 |
| `journal_prompts` 的 `seen` 死路径 + 只取最近 8 条 | `round4-code-review.md` P2-6 | `crates/core/src/journal_prompts.rs:69/87`；`crates/desktop/src/app/mood_journal.rs:1059` 恒传 `&[]` | 低 | 提示可能重复；8 条全不合格时不回落 |
| `WindowState.display_uuid` 只写不读 | `round4-code-review.md` P2-5；`DESIGN.md:444` | `crates/desktop/src/main.rs` 窗口状态恢复只做 containment 判定 | 低 | 跨显示器每次回退居中 |
| 单卡 >300 字仍省略号截断（R13 建议续页） | `DESIGN.md:379` | `quotecard.rs` 沿用 `fit_block` 缩字号 + 「……」 | 中 | 与 B-1 一起处理 |
| 手账时间线字号是否提到 ≥16px | `DESIGN.md:191`（待裁决） | `crates/desktop/src/app/mood_journal.rs` 时间线卡片 14px | 低 | 需裁决后才动 |
| 氛围浮层打开时正文不可见（WebView2 子窗口） | `CHANGELOG.md:36` | 需架构改动（独立顶层窗口 / 分层窗口 / 截屏垫底） | 高 | 评审 §10 高；本轮只消除了骨架 |
| 着色器来源门禁未进 CI、`docs/DESIGN_REVIEW.md` §7 文档失准 | `round4-spec-audit.md` P2-1/P2-2；`round4-fix-report.md` §2 P2 | `.github/workflows/ci.yml` 无 `check:shaders` | 低 | 文档/门禁漂移 |
| 视觉基线机未指定机器指纹 | `round4-spec-audit.md` §1.1 增量 3 | `docs/DESIGN_REVIEW.md` §7 只写"机器绑定" | 低 | 基线更新不可复现 |

### B-10　已在本轮修好，不要再当待办（避免重复接线）

- 旅程锁态取数（P0-2）：`crates/desktop/src/app/journey.rs:83-89` 锁态早退、不读盘；`app/mod.rs:3457-3461` 上锁清 `journey.note_saved/note_input`、`journal_prompt_line`、`journal_draft_disk`。
- 「正在读」条：专注态隐藏（`web/src/reader.css:207`）、名称随语言切换（`web/src/reader.ts:3382-3397` 走 `t()`）、`#tts-bar-sleep` 有 `role="timer"` + 提示行可换行（`web/src/index.html:54-55`、`reader.css:217`）、三条宿主提示中英成对（`crates/desktop/src/tts.rs:90-120`）、a11y 门禁已扫描 `tts-bar`（`web/tests/a11y.spec.ts:375-401`）、过渡改用 v2.5 令牌（`reader.css:205-206`）。
- 搜索命中脉冲（N-03）：`crates/desktop/src/app/actions.rs:3471/3508/3522` `locate_with_pulse` / `act_locate_with_pulse` 已接线（`CHANGELOG.md:77`）；剩下的 `pulse: None`（`actions.rs:2909`）是「续读回到上次位置」，按规格就该不带脉冲。**`DESIGN.md:464` 与契约 N-03 里"三处 `pulse: None` 未接线"的表述已过期。**
- 顶栏空闲态 `opacity`（规格审计 P1-4）：`web/src/radio/radio.css:183-184` 已改为只对 `.top-btn > *` / `.top-clock` 降透明度。
- 书脊配色回落对比度（P2-2）：`crates/core/src/journey.rs:159-180` 已复核 3:1 / 4.5:1。
- 字体缓存（P2-11）：`crates/desktop/src/platform.rs:735-753` 字体改 `no-cache` + ETag；示范书匹配已加第一方来源判据（`shelf.rs:160-161`）。
- 双重进度：`#reading-progress` 在 `web/src` 已无任何引用（顶部第二条进度已删）。

---

## C　34+1 项能力（DESIGN §8）与实际可达路径差异

| # | 能力 | 入口是否存在 | 差异 / 绕路 |
|---|---|---|---|
| 01 | 多格式导入 | 有（书房导入 / `Ctrl+O` / 拖入；TXT 编码在 `reader.rs:3116-3123`） | 无 |
| 02 | PDF 重排 | 有 | 纯扫描件只提示；真机 PDF 验收未在门禁内 |
| 03 | 公版馆 | 有（书房 → 找书 → 微光公版馆；`tonight_pick` 情绪入口） | 无 |
| 04 | OPDS | 有（`features.rs` 书源管理 + `opds.rs`） | 需 `network` 特性（桌面已开）；三类服务真机未验 |
| 05 | 书架状态/标签/元数据/封面 | 有 | 无 |
| 06 | 慢读箱（剪藏 / RSS / 周末小报） | 有（`features.rs:1220`、`:3139`、`:3193`） | 无 |
| 07 | 九套主题 | 有 | 无 |
| 08 | 自定义主题 / DIY / 主题包 | 有（`theme.rs:344-485` + `modals.rs:2519`） | 无 |
| 09 | 昼夜 / 暖光 / 减动 | 有 | 原生侧无强制颜色通道（`DESIGN.md:112` 平台落差） |
| 10 | 目录 / 搜索 / 书签 / 位置 | 有 | 搜索命中脉冲已接线；`Locate.pulse` 文档过期（见 B-10） |
| 11 | 划线 / 批注 / 回原文 / **书摘卡** | 部分 | **书摘卡只有旧单模板（`actions.rs:3087`）；§4.4 三模板 + 长图无入口（B-1）** |
| 12 | 离线词典 + AI 注脚 | 有（`dictionary::lookup` 三处调用） | 词条 ≥110（规格写 112） |
| 13 | 久别重逢 / 前情 | 有 | 无 |
| 14 | 人物图谱 / 段落共读 | 有 | 无 |
| 15 | BYOK / 本地模型 | 有（`mood.rs:364-500` 端点推断） | 无 |
| 16 | 严格按进度截断 | 有（`book_context.rs:1147/2238`） | 无 |
| 17 | 双轨 TTS / 分段缓存 / 逐句高亮 | 有 | 「正在读」条已修；**600ms 斜坡缺（B-2）** |
| 18 | 智能压低声景 / 睡前渐弱 | 部分 | 压低为布尔 + ~19ms 平滑，**600ms 斜坡缺**；停止后 1.2s 恢复已实现（`tts.rs:40-70`） |
| 19 | 六轨声景 | 有 | 固定 44.1kHz + rodio 重采样（B-7）；听感未人工试听（B-8） |
| 20 | 电台 | 有 | 调速器真机未验；软件 GL 字体卡顿（B-9） |
| 21 | 私藏音频目录 / 自定义流 | 有（`radio_view.rs:1975-1998` 选目录；`:4068` 自定义流） | 无 |
| 22 | 心情随笔 / 回响 / 票根筛选 | 有 | 无 |
| 23 | 呼吸室 | 有（`actions.rs:70-85`） | 无 |
| 24 | 月度静读日历 | 有 | 示范书是否计入未定（B-3） |
| 25 | 重逢明信片 | 有（`actions.rs:974-975` 带脉冲跳转） | 无 |
| 26 | 完读票根 / 完读信 | 有（`features.rs:179-457`） | 票根 PNG 走旧 `save_ticket_png`，与 §4.4 模板体系未统一 |
| 27 | 手账隐私锁 | 有 | 应用内锁态完备；**锁态通知面无实现（B-4）** |
| 28 | 导出（Obsidian / 单书 MD / Notion CSV） | 有（`exporter.rs` + `actions.rs:2146-2218`） | 无 |
| 29 | 双语 | 有 | 视觉评审未测英文 locale（B-8） |
| 30 | GitHub / 本地同步盘 E2EE | 有（`features.rs:2004-2085`） | 无 |
| 31 | 健康检查 / FTS 重建 / VACUUM | 有（`features.rs:3396-3413`、`:7323`） | 无 |
| 32 | `.glowbackup` / 脱敏诊断 | 有（`features.rs:511-525`、`:3605-3618`） | 备份不含 `window-state.json` / 草稿 / 明年信（按设计） |
| 33 | 命令面板 / 快捷键 / 更新检查 | 有（`themes_view.rs:996-1021`） | 更新只到下载页（`update.rs:7`），无自动下载 |
| 34 | 移动端 C-ABI | 无桌面入口（按规格「无虚构桌面入口」） | `crates/mobile-ffi/src/lib.rs:125-509` 13 个 `extern "C"` + `include/glow_mobile.h`；宿主侧未在本仓验证 |
| 35 | 旅程页 | 有（手账更多 / `Ctrl+K`） | **导出已放弃（B-5）**；书脊竖排长外文书名未眼验；无原生截图 |

---

## D　性价比排序：最值得接线的 8 项

1. **B-1 书摘卡三模板 + 长图 UI 接线**（`quotecard.rs:2616-2730` → `app/{actions,features,modals}.rs`）：2000+ 行已实现代码 + 27 条单测在等一个入口；纯桌面改动、不动 Bridge/core；风险是样张与对比度必须人工核（契约 N-12 五条放行条件）。
2. **B-3 示范书「翻开前不计入阅读史/旅程/统计」**：契约 N-11 明确"待实现"且已裁决；改 `shelf.rs` + `journey.rs`/`db.rs` 排除口径，是当前唯一"规格已裁决但实现未跟上"的功能缺口。
3. **B-2 听书 600ms 压低斜坡**：常量与时序策略已写好（`tts.rs:21-70`），只差声景侧数值接口（`soundscape.rs:282`）；改动面小、可单测。
4. **B-9 睡眠定时每秒重发 `tts_highlight`**（`tts.rs:81-88` 指纹）：几行改动即可消掉"高亮每秒重建"的视觉闪动，性价比极高。
5. **B-9 `ModalVoice::strike()` 串音**（`soundscape.rs:690-697`）：把 `self.spec` 赋值挪到 `begin()`，一行级修复。
6. **B-9 `journal_prompts` 的 `seen` 死路径 + 8 条候选不回落**（`journal_prompts.rs:69/87`、`mood_journal.rs:1059`）：要么持久化已提示 id，要么删参数；纯 core 改动 + 单测。
7. **B-10 文档纠偏**：`DESIGN.md:464` 与契约 N-03 的"pulse 未接线"、B-5 的"旅程导出未落地"措辞、`docs/DESIGN_REVIEW.md` §7 的"4 个文件缺声明"、着色器门禁进 CI —— 零代码风险，直接消掉 4 条会被重复审计的假缺口。
8. **B-8 补验证证据**（声景人工试听、英文 locale、宽窄窗、减动/强制颜色墨点、旅程/手账/书房原生截图）：不改实现即可把 DESIGN §9 的放行条件从"未验"变"已验"。

## E　残余风险与未决问题

- 本次为静态侦察：未编译、未跑门禁、未启动窗口；"已修好"判定基于源码与测试文件内容，不等于门禁实跑通过。
- B-1 的对比度、B-8 的听感/观感都只能靠人工看图/试听，代码层面无法证明。
- `crates/core` 的 `mood` / `tts` / `sync_client` 三个模块在 `network` 特性下（`lib.rs:21/26/32`）；桌面 `Cargo.toml:12` 已开启 `network`，但 `mobile-ffi` 若未开则这些能力在移动侧不可达（未核 `crates/mobile-ffi/Cargo.toml`）。
- DESIGN 首行仍为 `v2.4` 而正文按 v2.5 就地修订，`online.rs:30` 的 `DESIGN_SSOT_VERSION` 与之绑定；改首行会连带触发 core/ui 门禁，属独立一条改动。
