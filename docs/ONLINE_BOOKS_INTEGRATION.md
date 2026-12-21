# 在线书海 · 生产对接蓝图（M2，门禁后启用）

**前提**：M1 原型验收通过；完成下列加固并升 `DESIGN.md` → v2.4 后才允许启用在线搜索/下载；否则命令层硬禁用 + 负向单测。**不接入 Z-Library 及其镜像**（见 RESEARCH）。

## 0. M2 实施修订（2026-12-18）

本节是 M2 落地时的实际口径，**优先于下文 M1 蓝图中的对应描述**；蓝图其余内容保持不变。

### 0.1 首批适配器按实测合规证据收窄

| 来源 | 允许的接口 | 取书方式 | 依据 |
|---|---|---|---|
| 中文维基文库 `wikisource` | 官方 MediaWiki API `https://zh.wikisource.org/w/api.php`：`action=query&list=search`、`action=query&prop=info｜extracts`、`action=parse&prop=text` 或 `Special:Export` XML；`list=search` 结果按可解释三级降噪排序（典籍 / 诗词 → 中性 → 公文 / 法律，成功页不丢弃、非书加本地化标记；结构异常报 `UpstreamChanged`） | `Ready`（本地 HTML → EPUB，复用 `crate::formats`）；许可 CC BY-SA 与署名写入 provenance | 实测 `list=search` 返回 200 JSON（含大量「民事判决书」类上位结果） |
| Project Gutenberg `gutenberg` | **仅**公共领域机器可读目录 `https://www.gutenberg.org/cache/epub/feeds/pg_catalog.csv`（本地缓存 + 本地检索） | `ExternalBrowser { url: "https://www.gutenberg.org/ebooks/{id}", reason }` | `robots.txt` 有 `Disallow: /ebooks/search`；`policy/robot_access.html` 声明站点仅供人类、自动化访问会封 IP，例外只有镜像 / `robot/harvest` / 机器可读目录数据 |
| Open Library `openlibrary` | `https://openlibrary.org/search.json`（1 req/s），**仅元数据** | `Unavailable` / `ExternalBrowser` | 实测 200；官方定位为发现与元数据 |
| 用户自建 OPDS `user-opds` | 用户配置的 Calibre-Web / Komga / Kavita feed，复用 `opds::parse_feed` | `Ready` | 用户自有服务器 |

- **禁止**任何代码请求 `https://www.gutenberg.org/ebooks/search*`、`/ebooks/{id}.opds`、`/ebooks/{id}.epub*`、`/cache/epub/{id}/*`；**禁止** z-lib / 镜像 / HTML 抓取 / Cookie / 验证码分支 / DRM 破解。
- Standard Ebooks 完整 OPDS 需 Patrons Circle 令牌，M2 **不接**（保留为后续候选）。
- **UA 联系方式（可选设置项，默认留空）**：Wikimedia 与 Open Library 的 UA 政策要求带联系方式；设置里可填联系邮箱或 `https://` URL，非空且合法时拼进 UA（`GlowReading/2.1 (+local desktop client; contact: <…>)`），留空或非法时保持默认 UA `GlowReading/2.1 (+local desktop client)`，**不得编造**地址或邮箱。**未决项**：项目方尚未提供公开仓库地址与联系邮箱，因此默认留空。

### 0.2 `online.rs` 的同步 trait 签名

桌面侧用 `std::thread::spawn` + `notifying_channel`，不引入 async runtime，因此 trait 采用**同步签名**（下文的 `async fn` 蓝图保留作历史记录，M2 以此为准）：

```rust
pub trait Provider: Send + Sync {
    fn id(&self) -> &ProviderId;
    fn capabilities(&self) -> ProviderCapabilities;
    fn search(&self, ctx: &ProviderContext, req: &SearchRequest) -> Result<SearchPage, ProviderError>;
    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError>;
    fn resolve_download(&self, ctx: &ProviderContext, req: &DownloadRequest) -> Result<DownloadResolution, ProviderError>;
    fn health(&self, ctx: &ProviderContext) -> HealthReport;
}
```

- `DownloadTicket.url` **不持久化、不写日志**；`ProviderError::{RateLimited{retry_after_secs}, HumanVerificationRequired, LinkExpired, UpstreamChanged, NotFound, Network(String), Disabled, Invalid(String)}`。
- `ProviderRegistry` 为白名单：只有登记了来源名 / 官方文档 URL / ToS 审查日期 / allowlist host / 认证 / 限速 / 许可的 provider 可用。
- 外层：per-provider `TokenBucket` + 全局并发上限 + 尊重 `Retry-After` + 短期缓存 + circuit breaker。

### 0.3 `netguard` 加固模块

新增 `netguard`（与 `opds.rs`、`clipper.rs` 共用），提供 `validate_remote_url(url, policy)` 与流式限额读取：

```rust
pub const MAX_SINGLE_FILE_BYTES: u64 = 32 * 1024 * 1024;   // 单文件
pub const MAX_UNPACKED_BYTES: u64 = 100 * 1024 * 1024;     // 解压总量
pub const MAX_REDIRECTS: usize = 3;                        // 逐跳重验 scheme/host/DNS
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
pub const TOTAL_TIMEOUT: Duration = Duration::from_secs(45);
```

- 仅 HTTPS（`NetworkPolicy::DevLoopback` 允许 `http://127.0.0.1｜localhost`，仅测试 / dev）；拒 `javascript:` / `file:` / `data:`；长度 ≤ 2048、无控制字符与空白；拒私网 / 环回 / 链路本地 / 元数据地址（`169.254.169.254`、`fd00::/8`、`fe80::/10`、`10/8`、`172.16/12`、`192.168/16`、`127/8`、`::1`）。
- **代理 fake-IP 放宽（`system_proxy_configured()` + `ip_is_fake_ip`）**：已配置出网代理（环境变量或 Windows 注册表 `ProxyEnable=1` / `AutoConfigURL`）时，**仅**当解析结果落在 fake-IP 段 `198.18.0.0/15` 才放行；私网 / 环回 / 链路本地 / 元数据在开代理时仍无条件拒绝（`ip_is_always_blocked`）。字面量 IP、协议、逐跳重验全部保留。
- **运行时主机白名单**：`resolve_download` 对 `Ready(ticket)` 强制校验 `ProviderRegistration.allowed_hosts`（此前仅注册期校验非空），白名单外主机直接 `ProviderError::Invalid` 且不取数。
- **自建 OPDS 的额外下载主机**：目录与 EPUB 文件不在同一主机（反向代理 + NAS 等）时，用户可在「OPDS 书源」里额外登记下载主机；`resolve_download` 的主机白名单 = 书源主机 ∪ 额外下载主机；未登记的主机一律拒绝。
- **代理 DNS 信任开关（默认关）**：环境变量 `GLOW_TRUST_PROXY_DNS=1` 且系统已配置代理时，跳过「解析结果 IP」这道校验；**字面量 IP、协议、逐跳重验、主机白名单、自建书源主机钉住全部保留**。默认（关）时只放行 fake-IP 段 `198.18.0.0/15`。
- **自建书源放宽（`NetworkPolicy::UserFeed { allowed_host }`）**：仅对用户在「OPDS 书源」里显式确认条款后添加的那一台主机生效——允许明文 http 与该主机的私网 / 环回 / CGNAT 地址（`ip_is_private_network`），但 `ip_is_always_blocked`（链路本地、含 `169.254.169.254` 与 `fe80::/10` 的元数据段、未指定、广播、组播、保留段）**始终拒绝**，且任何跳到其它主机的重定向一律拒绝。`NetworkPolicy::for_user_feed(url)` 由地址推导；`ProviderContext::with_user_feed_hosts(...)` + `ProviderContext::policy_for(url)` 让书海里的 `user-opds` provider 只对已确认主机放宽，在线 provider 仍走 `Production`。
- `opds.rs::fetch_feed` / `download_epub`、`clipper.rs::fetch_and_extract` / `fetch_to_epub` 全部改为流式 `take(MAX+1)`（即时判限，不先全量缓冲），并校验 Content-Type 与魔数（EPUB = ZIP `PK\x03\x04` 且 mimetype 首项 `application/epub+zip`；PDF = `%PDF-`），拒加密 EPUB（`META-INF/encryption.xml`），错误为中文可执行文案。
- `store.rs::add_opds_feed` 增加合规确认标记与可达性探测（走加固通道；失败可选择仍保存但标记不可达）。
- **不在本次范围**：`rss.rs`、`tts.rs`、`mood.rs`、`sync_client.rs` 与 desktop `radio.rs` 的 reqwest client 保持不动。

### 0.4 provenance（`BookSource` / 入库 / 同步边界）

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BookSource {
    pub kind: String, pub name: String, pub host: String,
    pub fetched_at: String, pub url_hash: String,
    pub license: Option<String>, #[serde(default)] pub verified: bool,
}
// Book 增：#[serde(default)] pub source: Option<BookSource>   ← 不升 CURRENT_STATE_VERSION、不改表
```

- **新增** `Store::import_epub_bytes_with_source(bytes, format_label, tags, source: BookSource)`；旧 `import_epub_bytes_tagged` 签名不变，零回归。
- `SyncSnapshot::from_state` 与备份：**默认排除** `source.is_some() && !source.verified` 的书；`source: None` 的既有书照旧同步。
- **未核验来源参与同步 / 备份的 opt-in（默认关）**：设置 → 同步与备份新增开关；默认排除 `source.is_some() && !source.verified` 的书，打开后纳入；`source` 为空的既有书行为零变化。
- provenance 的展示文案（来源名 / 许可等）按 locale 双语提供，界面只显示当前语言。
- DB 断言用 `json_extract(book_json,'$.source.kind')`（不改表、不升 `SCHEMA_VERSION`）。
- desktop 已有同名 `resume::BookSource`（表示书文件来源），core 的类型**必须**用全路径 `glow_core::BookSource` 引用，不得改 desktop 的 `use`。

### 0.5 硬禁用门禁函数

```rust
pub const ONLINE_HARDENING_COMPLETE: bool = true;   // §0.3 加固全部落地后置 true
pub const DESIGN_SSOT_VERSION: &str = "2.4";        // 必须与 DESIGN.md 首行版本一致
pub enum OnlineGate { Enabled, DisabledHardening, DisabledDesignVersion }
pub fn online_gate_for(hardening: bool, design_version: &str) -> OnlineGate;
pub fn online_gate() -> OnlineGate;
pub fn online_enabled() -> bool;
pub const ONLINE_DISABLED_MESSAGE_ZH: &str = "在线找书尚未启用：网络加固与设计规格 v2.4 尚未同时完成。请先在「找书 → OPDS 书源」或「导入」里使用本地/自建书源。";
```

- core 单测：① `online_gate_for(false,"2.4")` 与 `online_gate_for(true,"2.3")` 均非 `Enabled`；② 读 `../../DESIGN.md` 首行版本必须等于 `DESIGN_SSOT_VERSION`；③ 加固常量必须等于上表量化门槛。
- desktop：`Action::OnlineSearchSubmit` / `OnlineImportEntry` 在 `!online_enabled()` 时直接返回上述中文错误，不建通道、不发网络，并有 ui-test 负向断言。

### 0.6 取数纵深防御与检索降噪（2026-12-18）

- **取数纵深防御**：`fetch_ready_ticket_in(registry, ctx, ticket)` 是 `fetch_ready_ticket` 的纵深防御变体，**先做主机白名单校验再取数**（白名单 = 该 provider 登记的书源主机 ∪ 用户额外登记的下载主机）。`fetch_ready_ticket` 自身**不做**白名单校验，因此**票据必须来自 `resolve_download`**（那里已强制校验主机白名单），不得从其它路径构造票据后直接取数。
- **维基文库检索降噪**：按可解释三级分类稳定排序——① 标题命中显式公文 / 法律 / 公告 / 名录特征（繁简并列：「民事判决书 / 民事判決書」「刑事判决书 / 刑事判決書」「行政判决书 / 行政判決書」「判决书 / 判決書」「裁定书 / 裁定書」「调解书 / 調解書」「决定书 / 決定書」「通知书 / 通知書」「通知」「公告」「通告」「通报 / 通報」「公示」「批复 / 批復」「意见书 / 意見書」「意见 / 意見」「报告 / 報告」「方案」「办法 / 辦法」「规定 / 規定」「条例 / 條例」「细则 / 細則」「标准 / 標準」「操作指南 / 使用指南 / 办事指南 / 辦事指南 / 服务指南 / 服務指南」「目录 / 目錄」「索引」「纪要 / 紀要」「章程」「公约 / 公約」「声明 / 聲明」等；「函」只认公文式标题：`…的函` / `公函` / `复函` / `復函` / `函〔` / `函[`）→ 沉底，**`size >= 2000` 也不得升为「像书」**；单字「指南」不入列（避免误伤《指南錄》/《指南後錄》）；② 标题具典籍 / 诗词 / 词牌 / 演义章回特征（「詩 / 詞 / 曲 / 賦 / 集 / 記 / 傳 / 卷 / 篇」、浣溪沙 / 蝶恋花 / 菩萨蛮 / 水调歌头 / 念奴娇 / 山坡羊 / 天净沙等）、标题或摘要含 `作者：`、或非公文条目 `size >= 2000` → 排最前；③ 其余中性条目 → 居中。同层保持上游相对顺序；**成功响应中每个上游命中都必须返回且恰好一次（`items.len() == hits.len()`），不静默丢弃**；上游结构异常（缺 `query.search` 或命中缺整数 `pageid`）返回 `UpstreamChanged`，不重试、不产出空 Ok 页；不像书的条目只在摘要前加本地化「（可能非书籍条目）」/「(may not be a book)」标记（来源透明，由用户自行判断）。仍只发一次官方 `list=search` 请求，不抓 HTML、不做镜像发现。
- **可选典籍分类与筛选（additive、默认关）**：`BookSummary` 新增可选字段 `book_like: Option<bool>`（`#[serde(default, skip_serializing_if = "Option::is_none")]`）；仅中文维基文库检索命中按既有三级分类写入（`BookLike` → `Some(true)`，`Neutral` / `NonBookDocument` → `Some(false)`），其它 provider、详情与旧缓存缺省为 `None`（旧 `SearchPage` 缓存 JSON 可直接读回 `None`）。桌面书海结果头提供默认关、仅会话的「只看典籍（维基文库）」开关：打开时只隐藏 `provider == wikisource && book_like == Some(false)` 的行，其它来源（`None`）永不隐藏，并显示「已隐藏 N 条非典籍条目 · 显示全部」一键恢复；界面不解析摘要里的「（可能非书籍条目）」标记字符串，不写 `state.json`，不升 `CURRENT_STATE_VERSION` / `SCHEMA_VERSION`，不改 Bridge。


## 1. 核心层 `crates/core/src/online.rs`

Provider 契约（仅文档化官方 API/OPDS；无 HTML 选择器、无 Cookie 注入、无验证码分支）：

```rust
pub trait Provider: Send + Sync {
    fn id(&self) -> &ProviderId;
    fn capabilities(&self) -> ProviderCapabilities; // search/detail/download/auth/max_page/formats/opds_version
    async fn search(&self, ctx: &ProviderContext, req: SearchRequest) -> Result<SearchPage, ProviderError>;
    async fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError>;
    async fn resolve_download(&self, ctx: &ProviderContext, req: DownloadRequest) -> Result<DownloadResolution, ProviderError>;
    async fn health(&self, ctx: &ProviderContext) -> HealthReport; // 只读轻量、带缓存，不探测未知域名
}
```

- `DownloadResolution::{Ready(DownloadTicket), AuthRequired, ExternalBrowser{url,reason}, Unavailable}`；ticket 含 `expires_at/expected_mime/expected_size`，**不持久化 URL、不写日志**。
- `ProviderError::{RateLimited{retry_after}, HumanVerificationRequired, LinkExpired, UpstreamChanged, …}`；遇 challenge/403/429 **只提示不重试不伪装**。
- `AuthState` 匿名/OAuth(PKCE 外部浏览器)/ApiKey/Basic；密钥进 OS keychain，不序列化/不日志。
- 首批适配器：Gutenberg（OPDS/元数据，`Ready` 公版）、Open Library（仅 search/detail，`Unavailable/ExternalBrowser`）、维基文库（官方 API/XML 导出）、Calibre-Web（用户 OPDS）、Standard Ebooks（Patron 令牌可选）。**（M2 已按实测合规证据收窄，见 §0.1：Gutenberg 仅目录数据 + `ExternalBrowser`；Standard Ebooks 不接。）**
- 外层：per-provider 令牌桶 + 全局并发上限 + 尊重 `Retry-After` + 短期缓存 + circuit breaker。
- 准入清单：来源名/官方文档 URL/ToS 审查日期/allowlist host/认证/限速/商业许可；无书面许可不入注册表。

## 2. 网络加固（前置 P1，复用统一 `validate_remote_url`）

- 仅 HTTPS（dev 回环例外）；拒 `javascript:/file:/data:`；长度/控制字符校验。
- 重定向 ≤3 且**逐跳**重验 scheme/host/DNS；拒私网/环回/链路本地/元数据地址（SSRF）。
- **流式**大小上限：单文件 ≤32MB、解压总量 ≤100MB（`take(MAX+1)` 即时判限，不先全量缓冲）；校验 Content-Type 与魔数（EPUB ZIP/mimetype、PDF `%PDF-`）。
- 连接 ≤10s、总 ≤45s；并发上限；中文可执行错误（不透出 reqwest 英文）。
- 改造点：`opds.rs fetch_feed/download_epub`、`clipper.rs`、`radio.rs` 共用；`store.rs add_opds_feed` 加合规确认与可达性探测。

## 3. 桌面层（GPUI，不改 Bridge v1）

- `mod.rs`：`ShelfTab::Online`（第 5 位，旧索引不变）；`ReadingApp` 增 `online_query_input/online_results/online_search_rx/online_download_rx/online_source_id/online_selected`；`Action::{OnlineSearchSubmit, OnlineSelectSource, OnlineImportEntry(idx, open_now), OnlineRetry, OnlineClear}`；`handle_escape` 增书海层（先清搜索/关信笺再收找书）。
- `shelf.rs`：`study_tabs` 追加第 5 项（可聚焦、roving）；新增 `shelf_online_view()`：窄窗景静态图 + 搜索表单 + 常显不联网/范围角标 + 行式结果（来源/许可/格式/大小常显、每行一主操作）+ 信笺抽屉；空/错/加载三态原位静态。
- `features.rs`：`perform_feature` 增 online actions（`notifying_channel`+`std::thread::spawn`）；`tick_features` 增轮询段（带 search_id 过期丢弃）；下载成功 → `store.import_epub_bytes_with_source(bytes,"online",&[], source)`（M2 新增签名，见 §0.4）→ 仅当 `open_now`（用户点「立即阅读」）才 `self.open(&book_id)`；失败中文 notice + 重试。
- `modals.rs`：命令面板增「书房 · 打开书海」；来源笺 modal（替代源 + provenance + Z-Library 纯文本披露）。
-  provenance：`Book` 增 `#[serde(default)] source: BookSource{kind,name,host,fetched_at,url_hash,license}`（M2 另加 `verified`，见 §0.4）；旧数据兼容、不升 state version；书卡/信笺显来源徽标；未核验源不默认进 E2EE/备份。

## 4. 测试与门禁

- core 单测：URL/重定向/SSRF/流式上限/Content-Type/魔数/DRM 拒收/Provider 状态机/限速退避（回环 Stub）。
- e2e：`glow-e2e` 增 online Stub（合法 OPDS/JSON）覆盖 search→resolve→download→import→open；负向：challenge/403/429/私网/超限/非 HTTPS 各只发预期次数请求。
- ui-test：书海 tab/roving/信笺还焦/下载不抢焦/来源徽标/空错态/强制色/减动；`ShelfTab` 穷举 match 同步。
- 契约：`task check:contracts` 保持 Bridge v1 不漂移。
- 门禁负向单测：未加固/未升 v2.4 时 `OnlineSearchSubmit/OnlineImportEntry` 返回硬禁用错误。

## 5. 里程碑

- **M1（本次）**：原型 + 研究 + 评审共识 + 26/34 自动验证全绿。
- **M2（M1 验收后 2 周）**：加固 + v2.4 + Gutenberg/维基文库官方接口 E2E；量化门槛达标后启用；未核验源不默认同步/备份。
