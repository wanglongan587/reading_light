# 微光阅读 · Glow Reading

一个 Local-First 的治愈系沉浸桌面阅读应用（Rust / GPUI Kit `0.9.0` + WebView / `epub.js`），原生支持 Windows / macOS / Linux 三平台构建。全部藏书、划线、书签、阅读记录与私人手账默认保存在本机 SQLite（WAL + FTS5 全文记忆检索）；无广告、无强制登录、无断签打卡焦虑。

## 核心特性（Phase 0 — Phase 3）

### 1. 书房与多格式护眼重排
- **多格式导入**：原生支持 **EPUB / TXT（UTF-8 & GB18030 自动识别）/ Markdown / HTML / Word (`.docx`) / PDF (`.pdf`)**，通过纯 Rust 重排引擎转为护眼可重排书页（PDF 支持 `FlateDecode`、`ToUnicode` CMap、UTF-16BE 元数据、**学术论文双栏自动识别与自然阅读顺序重排**、跨页重复页眉页脚自动剔除与标题感知分章 TOC）。
- **10 部内置「微光公版馆」+ OPDS 1.2**：开箱即读的 100% 合法公版与原创作品，支持分类筛选与情绪荐书；同时支持连接 Calibre / Komga / Kavita 等 OPDS 1.2 开放书源。
- **书海（在线找书，M2）**：书房 → 找书 → 第 5 个标签「书海」；行式结果常显来源 / 许可 / 格式 / 大小，下载只在信笺抽屉内发起，经大小与格式校验后收入书房，仅在点击「立即阅读」时打开；来源笺披露替代源与可重算的 SHA-256 provenance。
- **书海合规边界**：只接文档化的官方接口与用户自建 OPDS——Project Gutenberg 仅使用公共领域机器可读目录 `pg_catalog.csv` 并一律走外部浏览器取书，Open Library 仅元数据，中文维基文库走官方 MediaWiki API；**不接入 Z-Library 及其镜像**，不抓 HTML、不绕验证、不存 Cookie、不破 DRM。
- **书海门禁**：网络加固（单文件 ≤ 32MB、解压总量 ≤ 100MB、重定向 ≤ 3 且逐跳重验、仅 HTTPS、连接 ≤ 10s、总 ≤ 45s）与 `DESIGN.md` v2.4 未**同时**完成前，在线搜索与下载在命令层硬禁用并返回中文错误。
- **慢读箱（Slow-Read Inbox）**：内置网页长文提纯剪藏器（自动剥离广告与侧边栏）、RSS 2.0 / Atom 1.0 慢读订阅、离线原创示范慢读流，以及逐篇勾选合订「微光周末慢读小报」EPUB。
- **书架管理与定制**：支持阅读状态流转（想读 / 在读 / 已完读 / 搁置）、标签书单、内联书目编辑与自定义更换封面。
- **首启零遮罩与空状态三条路径（第四轮）**：首启不再有三步遮罩，进入即书房，右上角一张可关闭的就地隐私便签；空库 / 首启首帧排印随包示范短篇，并给三条可执行路径（读这一段 / 载入公版示例 / 导入书籍）；公版馆新增「今晚想被怎样对待」四个情绪入口（只过滤不重排，不占书房首屏预算）。
- **窗口状态记忆、封面工艺与去材质总开关（第四轮）**：位置 / 最大化 / 全屏 / 显示器记忆到 `window-state.json`（恢复前校验窗口完整落在某台显示器内，否则回退居中 1280×820）；封面圆角 6px、装订侧阴影与外侧暖晕各 ≤ 4%；主题「减少动效」、系统 `App::reduce_motion()` 与 `GLOW_EINK=1` 任一为真时封面材质全部不生成。**Mica 未上线**（默认 Opaque）。

### 2. 沉浸阅读、纸边注脚与防剧透共读
- **九套原创「微光空间」主题**：含六套原创水彩阅读空间与三套经典光影空间，支持昼夜自然光影随动、护眼暖光滤镜、DIY 实时 WCAG 对比度检验及 `.glowtheme` 主题包安全预检导入/导出。
- **阅读器核心体验**：全书检索（`Ctrl+F`）、多色持久化划线与批注、书签、实时排版调音台、专注模式与 30 秒冷启动治愈引导。
- **内嵌字体与排版纪律（第四轮）**：正文与电台内嵌霞鹜文楷 Lite v1.530 与 Newsreader 16pt（Regular / Medium，**OFL-1.1**，许可文本 `assets/fonts/OFL-LXGWWenKai.txt` / `OFL-Newsreader.txt`，共 27.8 MB，不子集化），不依赖系统字体；正文统一 `line-break: strict`、`text-spacing-trim: space-all`、`font-synthesis: none`、`font-kerning: normal`、`font-feature-settings: "chws" 0`。
- **阅读面可访问性与动效（第四轮）**：墨条键盘可达（`Alt+M` / `Shift+F10`）、键盘选文（`Alt+Shift+方向键`）、`Shift+Ctrl+K`「我在哪」播报、四色墨痕除颜色外各有形状、失败走 `role="alert"`；进 / 出分离曲线令牌（进入 140ms / 退出 100ms）、环境光改滚动驱动（不滚动 0 帧）、定位脉冲改离散台阶。
- **纸边注脚与跨书记忆**：内置 112 词条离线文学与哲学词典（含古典意象与英文文学高频词）+ 纸边防剧透释义；选文回响通过本地 SQLite FTS5（CJK Bigram + BM25）离线召回跨书历史划线与手账记忆。
- **防剧透 AI 共读（BYOK & 离线本地模型）**：支持 DeepSeek / 通义千问 / 硅基流动 / OpenAI / 本机离线 Ollama / LM Studio / llama.cpp 及自定义兼容 URL；严格按已读进度截断未来章节，提供前情提要、动态人物关系图谱、段落共读与完读信润色。

### 3. 声音、手账与知识流转
- **双轨合规听书引擎**：离线系统语音 + 用户自配置的合规 `/audio/speech`（云端或本地 Kokoro）双轨伴听，支持分段磁盘缓存 `tts_cache/`、书页逐句高亮同步、智能压低声景与睡前 60 秒柔缓熄灯。
- **6 轨程序化自然声景混音台 & 深夜电台**：纯本地实时音频合成（细雨 / 壁炉 / 微风 / 星穹 / 海轨 / 琴韵）与原创程序化治愈电台 + 本地私藏音频目录 + 自定义流 URL。
- **听书逐句跟随与「正在读」状态条（第四轮）**：逐句跟随、下一句预取、单段容错（连续 3 段失败才停整本书）、句间 350 ms 静音；状态条仅听书时出现，不占书页常驻预算。**已知差距：600 ms 压低斜坡未落地。**
- **声景（第四轮）**：Poisson 事件、频率相关衰减、风铃 5 模态合成、采样率感知粉噪。**只有统计 / 数值验证，听感待人工试听。**
- **电台三新场景与舞台修正（第四轮）**：新增叶影窗光 / 茶烟 / 烛影屏风三个治愈场景（着色器为本项目自研并带来源声明），`auto` 在 `glow-night-talk` 落到 `rain_glass`；词卡遮罩按实测底景亮度求解到卡上文字 ≥ 4.5:1，Canvas2D 回退与 WebGL2 的暂停语义对齐。**调速器真机未验证。**
- **手账草稿、提示语与阅读旅程（第四轮）**：草稿 800 ms 去抖自动保存（`<data>/journal-draft.txt`，不进 `state.json` / 同步 / 备份 / 导出，锁态不读不写）；提示语只来自本机最近的真实划线，无划线时只显示一句不含情绪引导的说明；新增**阅读旅程**回顾页（一句话开头、书脊墙、时间河流、句子墙、写给明年；零绩效数字、锁态不查询不渲染、`Esc` 原路返回），入口为手账「更多」与 `Ctrl+K`。**旅程导出已放弃。**
- **书摘卡三模板与长图（第四轮）**：纸签 / 明信片 / 夜色三套模板与长图导出 API 已实现并有单测，但**未接线 UI、无人工样张**，本轮不作为可用能力。
- **素纸微光手账与知识流转**：采用「左侧素纸即写 + 右侧纯净记忆时间线」双栏自适应布局（不强制前置情绪标签，屏蔽预写鸡汤模板，支持 5 秒删除撤销），将静读月历、4-7-8 呼吸室、跨时空重逢明信片、手账隐私锁收纳至右上角二级入口；全书末章底部内联展开「合上书，留一句话」完读纸签仪式（点选划线或手写寄语，生成零绩效编号纪念票根 PNG）；支持一键导出 **Obsidian Vault**、单书 Markdown 与 **Notion CSV**。
- **全界面中英双语（ZH-CN / EN-US）**：书房、阅读器与全部抽屉、手账、设置卡、引导/票根/主题预检弹窗及 WebView 划词浮层均支持一键中英切换。

### 4. 零知识端到端加密同步、本地健康备份与移动端伴侣内核
- **零知识端到端加密（E2EE）多端同步**：支持 **GitHub 私有仓库** 与 **本地同步盘目录（iCloud / OneDrive / 坚果云 / Syncthing）** 双向无损三向合并（含墓碑删除）；开启 E2EE 后，采用 `PBKDF2-HMAC-SHA256`（150,000 轮）+ `AES-256-GCM` 在本机加密快照与 `.epub.glowenc` 书籍原文（并脱敏 Git 提交信息与防降级校验），API Key、Token 与同步恢复密钥严格留在 `secrets.json`。
- **本地健康诊断与完整备份中心**：内置 SQLite 完整性校验（`PRAGMA quick_check`）、FTS5 记忆索引重建、`VACUUM` 与冗余目录清理；支持一键导出/无损恢复便携式 `.glowbackup` 完整备份包（有同步密钥时自动全包加密）以及零隐私泄露的脱敏诊断报告 `.json`。
- **移动端伴侣 C-ABI 内核桥（`crates/mobile-ffi`）**：零额外依赖的 panic-safe C-ABI + JSON 信封动态/静态库（`rlib`/`cdylib`/`staticlib`）与 C 头文件 `include/glow_mobile.h`，直接为 iOS (Swift)、Android (Kotlin/JNI) 与 Flutter (`dart:ffi`) 提供书架进度、通勤听书分段、离线纸边注脚、手账检索、每日重逢明信片小组件与零知识 E2EE 同步合并能力。

## 生产设计基准与桌面架构（`DESIGN.md` v2.4 首行 + v2.5 就地修订）

**[`DESIGN.md`](DESIGN.md)（首行 `v2.4` + v2.5 就地修订）是微光阅读唯一的生产视觉与交互规格基准**（首行版本号是 `crates/core/src/online.rs` 的在线找书门禁判据，改它须同步改代码常量并重跑 core / ui 门禁），配合 [`docs/UI_TRIAGE_CONTRACT.md`](docs/UI_TRIAGE_CONTRACT.md)（34 项功能留存契约）与 `crates/core/src/bridge.rs`（冻结 v1 Rust ↔ WebView 桥接契约）约束全仓生产代码：

- **渲染边界与 0 FPS 静止态**：书房（`shelf.rs`）、手账（`mood_journal.rs`）、184px 精简侧栏（`sidebar.rs`）、偏好设置及所有原生抽屉与纸签全部由纯 Rust GPUI 渲染，静止态严格 0 FPS；正文独占单个 EPUB WebView，原生纸签与抽屉在 WebView 矩形之外分配互不相交的区域；深夜电台（`radio_view.rs` + `web/src/radio/`）独占全屏 `Page::Radio`，离开或遮挡时停帧且仅保留后台音频。
- **书房 · 纸页续读**：184px 侧栏（进入书页自动收起，`Alt+M` / 左上角边缘按钮随时召回）+ 左下角统一氛围胶囊 + 真实连续原文续读纸页（空库首帧展示内置短篇可读首段），无统计横幅与重复书卡。
- **书页 · 无框双阶墨痕与内联合书仪式**：默认仅留正文、淡章节名与单处进度；第一阶微墨条提供四色墨点与 112 词条离线注脚（零 Toast 打断），第二阶 `≤300px` 夹书回响纸条提供 Top-1 跨书 FTS5 记忆召回、追加到手账草稿的行内批注与二次确认防剧透 AI 共读；读至全书末章页尾时内联展开「合上书，留一句话」纸签仪式（点选划线或手写完读寄语，生成不含 `#001` 编号与打卡统计的高清纪念票根 PNG）。
- **手账 · 左侧素纸即写，右侧纯净时间线**：去除运营胶囊、14 点光谱平铺与常驻日历，打开即可落笔（情绪降为左下角可选微标），右侧时间线统一呈现随笔、句子回响与完读纸签，静读月历、4-7-8 呼吸室、重逢明信片与隐私锁/导出/清空撤销统一收纳至右上角二级入口。

### 历史交互评审原型（`web/prototype/`）

前期「一窗一页」体验评审原型保留在 `web/prototype/`（纯前端静态演示，不连接真实书库、AI 或账号），仅供历史设计脉络参考；**全部生产视觉与交互验收均以根目录 `DESIGN.md`（v2.4 首行 + v2.5 就地修订）为唯一基准**。

```bash
cd web
npm run prototype
```

打开 `http://127.0.0.1:4199/prototype/`（历史设计推演与验证记录见 `docs/GLOW_ONE_WINDOW_DESIGN.md`、`docs/GLOW_EXPERT_REVIEW.md` 与 `docs/GLOW_FEATURE_COVERAGE.md`）。

原型另含「书海（本地演示）」在线找书扩展（找书第 4 标签）：零外联的公版/原创 + 古登堡离线快照浏览、搜索、本机生成 EPUB 下载、会话入库与直接阅读；设计与多 subagent 评审共识见 `docs/ONLINE_BOOKS_DESIGN.md`、`docs/ONLINE_BOOKS_COUNCIL.md`、`docs/ONLINE_BOOKS_RESEARCH.md`、`docs/ONLINE_BOOKS_INTEGRATION.md`，验证 `cd web && npm run prototype:verify:online`（28 项）与快照 `docs/screenshots/online-booksea/`。**不接入 Z-Library**（无公开接口、版权与条款风险，见研究文档）。

## 直接运行与发布

解压对应平台发布包（Windows ZIP / NSIS 安装包，或 macOS 应用包）。Windows 需要 Microsoft Edge WebView2 Runtime（官方页面：https://developer.microsoft.com/microsoft-edge/webview2/ ）。发布流水线（`.github/workflows/release.yml`）支持 Windows Authenticode 与 macOS Developer ID / Notarization 签名及 `latest.json` 更新清单。

## 从源码运行

需要 Rust（1.85+ / edition 2024）、Node.js 22+ 与对应平台桌面依赖（依赖安装清单见 `.github/workflows/ci.yml`）：

```bash
cd web
npm ci
npm run build
cd ..
cargo run -p glow-reading --locked
```

书页资源在编译时嵌入程序，修改 `web/src` 后需先在 `web/` 执行 `npm run build` 再构建 Rust。

## 验证与测试

所有本地入口都收口在根目录 `Taskfile.yml`（[task](https://taskfile.dev) 可选；没有它时直接执行对应命令）：

```bash
task test:core          # glow-core / glow-mobile-ffi 单元测试
task test:ui            # GPUI UI 回归测试（glow-reading --features ui-test）
task test:web           # WebView 阅读面 Playwright 套件（支持 GLOW_E2E_PORT / PW_CHROMIUM_PATH）
task test:e2e           # glow-e2e 回环 Stub + 重启恢复集成测试
task check:contracts    # Rust ↔ WebView 桥接契约漂移门禁（web/src/bridge.generated.ts）
task check:web-dist     # web/dist 与 web/src 的一致性门禁（重建后逐字节比对）
task check:shaders      # 电台着色器来源声明门禁（node scripts/check-shader-origin.mjs）
task check:tokens-build # 令牌生成物是否与 design/tokens/glow.tokens.json 一致
task check:contrast     # WCAG 2.2 对比度门禁
task check:tokens       # 手写 Rust 颜色常量与令牌真源的漂移门禁
node scripts/verify-skills.mjs   # 本机 skills 基线校验（漂移即退出码 1；未收进 Taskfile）
task smoke:win          # Windows 原生冒烟测试（--features smoke-test，产物归档到 target/smoke-check/artifacts）
task test:all           # 以上全部
```

等价的原始命令：

```bash
cargo fmt --all -- --check
cargo test -p glow-core --all-features --locked
cargo test -p glow-mobile-ffi --locked
cargo test -p glow-reading --features ui-test --locked
cargo test -p glow-e2e --locked
cargo run -p glow-core --example export_bridge -- web/src/bridge.generated.ts && git diff --exit-code -- web/src/bridge.generated.ts
node scripts/tokens-build.mjs --check
node scripts/check-contrast.mjs
node scripts/check-token-drift.mjs
node scripts/check-shader-origin.mjs
node scripts/verify-skills.mjs
node scripts/check-generated-sync.mjs -- web/dist
cargo build -p glow-reading --locked
cargo run -p glow-core --example fixtures -- target/fixtures
cd web && npm ci && npm run build && npx playwright install chromium && npm test
```

GitHub Actions CI（`.github/workflows/ci.yml`）按路径过滤拆成 `rust-crates`、`e2e-integration`、`gpui-ui`、`web-e2e`（三平台）、`smoke-windows` 五个 job，由 `ci-ok` 聚合作为分支保护的唯一必需检查；`main` 推送全量运行，PR 只跑受影响的块。

## 项目结构与数据目录

- `DESIGN.md` & `docs/UI_TRIAGE_CONTRACT.md`：微光阅读唯一生产视觉与交互规格基准（v2.4）、34 项功能留存非回归契约与书海（M2）非回归项。
- `crates/core`：多格式重排引擎（EPUB/TXT/MD/HTML/DOCX/PDF，含学术双栏重排）、SQLite + FTS5 持久化、零知识 E2EE 加密、健康诊断与 `.glowbackup` 备份恢复、网页剪藏、RSS 慢读与周末小报、Obsidian/Notion 导出、公版馆、OPDS、112 词条离线词典、主题包与双语词表。
- `crates/mobile-ffi`：零额外依赖的 C-ABI + JSON 信封移动端伴侣内核（`include/glow_mobile.h`），供 iOS / Android / Flutter 复用 `glow-core` 书库、听书、手账、小组件与 E2EE 同步能力。
- `crates/desktop`：GPUI 原生界面（模块化 `app/` 子模块）、WebView 桥接、双轨听书、程序化声景与深夜电台、AI 客户端、E2EE 同步客户端与 GPUI UI 回归测试。
- `web`：TypeScript 阅读面、`epub.js` 渲染、划词浮层（双语）与位置/高亮/主题同步；`src/bridge.generated.ts` 由 `crates/core/src/bridge.rs` 经 ts-rs 生成，两端共享同一份桥接契约。
- `e2e`：`glow-e2e` 集成测试 crate（`publish = false`）：本地回环 HTTP Stub + 真实客户端覆盖 E2EE 同步、防剧透 AI、TTS/OPDS/RSS 以及进程级重启（单实例锁、`state.json` → `glow.db` 迁移、`.glowbackup` 恢复）。
- `assets`：原创短篇与场景插图、引用语料及来源说明；`assets/fonts/` 为内嵌字体（霞鹜文楷 Lite / Newsreader 16pt，OFL-1.1，附许可文本）。
- `.agents/skills/glow-design/SKILL.md`：项目级设计技能，是 `DESIGN.md` 的可执行摘要；与任何通用设计技能冲突时以 `DESIGN.md` 为准（`AGENTS.md` §0）。
- `scripts/dev/capture-window.ps1`：原生窗口截图脚本（改原生面后按 `AGENTS.md` §6 用它真的看图，1280×820 与 1024×720 两档）。
- `docs/ROADMAP.md`：Glow Reading 2.0 产品战略与演进蓝图。
- `docs/research/`：治愈系阅读软件全网研究总纲与 9 份专题报告（产品、视觉、电台/听书、阅读器工程、AI 隐私、设计工作流、Skills/MCP、无障碍、中文阅读产品）。

### 设计研究、Skills 与 MCP

- 研究总纲：[`docs/research/README.md`](docs/research/README.md)；第三轮总纲与本轮 13 条 lane 的落地状态见 [`docs/research/round3/README.md`](docs/research/round3/README.md)，门禁与裁决见 [`docs/lanes/GATES.md`](docs/lanes/GATES.md)。
- **项目级技能**：[`.agents/skills/glow-design/SKILL.md`](.agents/skills/glow-design/SKILL.md) 是 `DESIGN.md` 的可执行摘要（组件树、首屏预算、令牌、0 FPS、门禁），任何改动 UI / 文案 / 动效 / 排版 / 颜色 / 图标 / 布局的任务先读它；它与 `AGENTS.md` 一致，冲突时以 `DESIGN.md` 为准。
- **内嵌字体许可**：霞鹜文楷 Lite 与 Newsreader 16pt 均为 SIL OFL 1.1，许可文本随包（`assets/fonts/OFL-LXGWWenKai.txt`、`OFL-Newsreader.txt`）；字体不子集化、沿用原家族名。
- 已在本机 Pi 环境安装全局设计 Skills：`frontend-design`（Anthropic，Apache-2.0）与 `ui-ux-pro-max` 系列（MIT）；它们位于 `~/.agents/skills/`，新会话自动发现。
- 已在本机 `~/.pi/agent/mcp-adapter.json` 配置并验证两个本地 MCP 服务器：`playwright`（`@playwright/mcp@0.0.87`，25 tools）与 `chrome-devtools`（`chrome-devtools-mcp@1.16.0`，37 tools，已关闭遥测与 CrUX 上报）。`node "$HOME/.pi/agent/npm/node_modules/pi-mcp-adapter/cli.js" doctor` 显示全部 `ok`；运行中的旧会话需重启或 `/reload` 后出现。

本地数据默认存放于系统应用数据目录的 `GlowReading` 文件夹（可通过 `GLOW_DATA_DIR` 覆盖）：
- `glow.db`：SQLite（WAL + FTS5）主数据库；首次从旧版升级时自动无损迁移 `state.json` 并留存 `state.json.v1.bak`。
- `secrets.json`：仅存本机的 AI API Key、GitHub Token 与零知识同步密钥，绝不写入数据库或上传至云端。
- `books/`、`themes/`、`tts_cache/`：净化后的离线书库、自定义主题素材与听书音频缓存。

## 兼容边界与说明

- 仅支持无 DRM 加密的文档；纯图片扫描版 PDF（无文本层）会给出明确提示而非乱码导入。
- 导入与备份严格执行路径穿越拦截、脚本/危险标签净化与体积上限控制（单 EPUB ≤ 100 MB、单备份包 ≤ 512 MB）。
- 心情 AI 与防剧透共读用于温柔的阅读陪伴，不构成任何医疗或心理诊断。

## 框架依据

- https://gpui-kit.com/docs/installation/
- https://gpui-kit.com/docs/webview/
- https://gpui-kit.com/docs/packaging/
- https://github.com/futurepress/epub.js
