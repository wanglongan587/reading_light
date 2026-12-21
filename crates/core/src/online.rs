//! 在线书海核心层（M2 · brief §2.1–§2.3）。
//!
//! - 硬禁用门禁：[`online_gate`] / [`online_enabled`] / [`ONLINE_DISABLED_MESSAGE_ZH`]。
//! - Provider 契约（**同步阻塞**，桌面层用 `std::thread::spawn` 调用）。
//! - [`ProviderRegistry`] 白名单：只有登记了「来源名 / 官方文档 URL / ToS 审查日期 /
//!   allowlist host / 认证 / 限速 / 许可」的 provider 可用。
//! - 外层：per-provider [`TokenBucket`] + 全局并发上限 + `Retry-After` 尊重 + 短期 TTL 缓存
//!   + [`CircuitBreaker`]。
//! - 首批 4 个合规 provider：`wikisource` / `gutenberg` / `openlibrary` / `user-opds`。
//!   **不接入 Z-Library 及任何镜像**，不抓 HTML、不存 Cookie、不绕验证码、不破 DRM。

use crate::i18n::{Locale, pick};
use crate::model::{BookSource, OpdsFeedConfig};
use crate::netguard::{
    self, ExpectKind, GuardedRequest, GuardedResponse, NetworkPolicy, RemoteUrl,
};
use anyhow::{Context, Result};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// ───────────────────────────── 硬禁用门禁（brief §2.1） ─────────────────────────────

/// §2.4 网络加固是否全部落地（量化门槛达标后置 true）。
pub const ONLINE_HARDENING_COMPLETE: bool = true;
/// 必须与 `DESIGN.md` 首行版本一致。
pub const DESIGN_SSOT_VERSION: &str = "2.4";
/// 硬禁用时返回给用户的可执行中文文案。
pub const ONLINE_DISABLED_MESSAGE_ZH: &str = "在线找书尚未启用：网络加固与设计规格 v2.4 尚未同时完成。请先在「找书 → OPDS 书源」或「导入」里使用本地/自建书源。";

/// 门禁判定结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnlineGate {
    Enabled,
    DisabledHardening,
    DisabledDesignVersion,
}

impl OnlineGate {
    /// 面向用户的中文说明。
    pub fn message_zh(self) -> &'static str {
        match self {
            OnlineGate::Enabled => "在线找书已启用。",
            OnlineGate::DisabledHardening => {
                "在线找书尚未启用：网络加固（SSRF / 重定向 / 流式上限）尚未完成。请先使用本地或自建书源。"
            }
            OnlineGate::DisabledDesignVersion => {
                "在线找书尚未启用：设计规格尚未升级到 v2.4。请先使用本地或自建书源。"
            }
        }
    }
}

/// 纯函数门禁：加固完成 **且** 设计规格版本匹配才启用。
pub fn online_gate_for(hardening: bool, design_version: &str) -> OnlineGate {
    if !hardening {
        return OnlineGate::DisabledHardening;
    }
    if design_version.trim() != DESIGN_SSOT_VERSION {
        return OnlineGate::DisabledDesignVersion;
    }
    OnlineGate::Enabled
}

/// 当前构建的门禁。
pub fn online_gate() -> OnlineGate {
    online_gate_for(ONLINE_HARDENING_COMPLETE, DESIGN_SSOT_VERSION)
}

/// 在线搜索/下载是否可用。
pub fn online_enabled() -> bool {
    matches!(online_gate(), OnlineGate::Enabled)
}

// ───────────────────────────── 契约类型（brief §2.2） ─────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProviderId(pub String);

impl ProviderId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProviderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthState {
    Anonymous,
    OAuthPkceExternalBrowser,
    ApiKey,
    Basic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub search: bool,
    pub detail: bool,
    pub download: bool,
    pub auth: AuthState,
    pub max_page: u32,
    pub formats: Vec<String>,
    pub opds_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub page: u32,
    pub lang_hint: Option<String>,
}

impl SearchRequest {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            page: 1,
            lang_hint: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookId {
    pub provider: ProviderId,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatOffer {
    pub format: String,
    pub mime: String,
    pub size_bytes: Option<u64>,
    pub label: String,
    /// 下载地址的 SHA-256（用于 provenance；不暴露、不持久化真实 URL）。
    pub url_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSummary {
    pub id: BookId,
    pub title: String,
    pub author: String,
    pub year: Option<String>,
    pub summary: String,
    pub language: String,
    pub license: Option<String>,
    pub source_name: String,
    pub formats: Vec<FormatOffer>,
    /// 可选的核心分类（仅 Wikisource 检索命中填写）：`Some(true)` = 典籍 / 诗词等像书条目，
    /// `Some(false)` = 非典籍（Neutral 与 NonBookDocument）；其它来源与旧缓存为 `None`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_like: Option<bool>,
}

impl BookSummary {
    /// 核心分类是否明确为「非典籍」（`Some(false)`）；`None` 表示未分类，不得据此隐藏。
    pub fn is_non_book_like(&self) -> bool {
        self.book_like == Some(false)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchPage {
    pub provider: ProviderId,
    pub query: String,
    pub page: u32,
    pub total: Option<u64>,
    pub items: Vec<BookSummary>,
}

/// 来源 / 日期 / 许可 / SHA-256 / 商标声明。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub source_name: String,
    pub source_url: String,
    pub fetched_at: String,
    pub license: String,
    pub sha256: String,
    pub trademark_notice: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookDetail {
    pub summary: BookSummary,
    pub description: String,
    pub provenance: ProvenanceRecord,
    pub offers: Vec<FormatOffer>,
}

/// 短期下载票据。`url` **不持久化、不写日志**（见手写 `Debug`）。
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadTicket {
    pub offer: FormatOffer,
    pub expires_at: Option<u64>,
    pub expected_mime: String,
    pub expected_size: Option<u64>,
    /// 短期有效的下载地址：只允许在内存中流转，禁止落盘/日志/快照。
    pub url: String,
}

impl std::fmt::Debug for DownloadTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DownloadTicket")
            .field("offer", &self.offer)
            .field("expires_at", &self.expires_at)
            .field("expected_mime", &self.expected_mime)
            .field("expected_size", &self.expected_size)
            .field("url", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadResolution {
    Ready(DownloadTicket),
    AuthRequired,
    ExternalBrowser { url: String, reason: String },
    Unavailable { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderError {
    RateLimited { retry_after_secs: u64 },
    HumanVerificationRequired,
    LinkExpired,
    UpstreamChanged,
    NotFound,
    Network(String),
    Disabled,
    Invalid(String),
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderError::RateLimited { retry_after_secs } => write!(
                f,
                "该书源暂时限流，请在 {retry_after_secs} 秒后再试（不会自动重试）。"
            ),
            ProviderError::HumanVerificationRequired => f.write_str(
                "该书源要求人工验证（验证码或浏览器校验），本应用不会绕过验证，请改用浏览器访问或换用其它书源。",
            ),
            ProviderError::LinkExpired => f.write_str("下载链接已过期，请重新获取后再试。"),
            ProviderError::UpstreamChanged => f.write_str(
                "上游接口返回的结构与预期不符（可能已变更），请稍后再试或换用其它书源。",
            ),
            ProviderError::NotFound => f.write_str("未在该书源找到这本书。"),
            ProviderError::Network(message) => f.write_str(message),
            ProviderError::Disabled => f.write_str(ONLINE_DISABLED_MESSAGE_ZH),
            ProviderError::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ProviderError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthReport {
    pub provider: ProviderId,
    pub ok: bool,
    pub detail: String,
    pub checked_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadRequest {
    pub id: BookId,
    /// 指定格式（`None` = 该书源的首个可用格式）。
    pub format: Option<String>,
}

/// `search_all` 的单来源结果：某来源失败不影响其它来源。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnlineSearchOutcome {
    pub provider: ProviderId,
    pub source_name: String,
    pub license: String,
    pub page: Option<SearchPage>,
    pub error: Option<ProviderError>,
    pub cached: bool,
}

/// 用户联系方式（写进 UA）的最大长度。
pub const MAX_CONTACT_LENGTH: usize = 200;

/// 调用方提供的运行上下文。
#[derive(Debug, Clone)]
pub struct ProviderContext {
    /// 短期缓存目录（建议 `<store root>/online-cache`）。
    pub cache_dir: PathBuf,
    pub network: NetworkPolicy,
    pub user_agent: String,
    /// 当前时间（秒），便于测试与缓存 TTL 判定。
    pub clock_now_secs: u64,
    /// 用户已在「OPDS 书源」里显式确认条款的自建书源主机（家庭 LAN / 回环）。
    /// 只有这些主机会被放宽为 [`NetworkPolicy::UserFeed`]；书海的在线 provider 不受影响。
    pub user_feed_hosts: Vec<String>,
    /// 面向用户文案的语种（来源名 / 许可 / 商标声明 / 拒绝原因）。
    /// 默认 `Locale::ZhCn`，desktop 用 [`ProviderContext::with_locale`] 传入用户语种。
    pub locale: Locale,
}

impl ProviderContext {
    pub fn new(cache_dir: impl Into<PathBuf>, network: NetworkPolicy, clock_now_secs: u64) -> Self {
        Self {
            cache_dir: cache_dir.into(),
            network,
            user_agent: netguard::DEFAULT_USER_AGENT.to_owned(),
            clock_now_secs,
            user_feed_hosts: Vec::new(),
            locale: Locale::ZhCn,
        }
    }

    /// 设置面向用户文案的语种（默认 `Locale::ZhCn`）。
    pub fn with_locale(mut self, locale: Locale) -> Self {
        self.locale = locale;
        self
    }

    /// 在 UA 里附上用户自己提供的联系方式（Wikimedia / Open Library 的 UA 政策要求）。
    ///
    /// - 去空白后为空 → UA 保持 [`netguard::DEFAULT_USER_AGENT`]；
    /// - 非空且通过校验（邮箱：含 `@` 且无空白/控制字符；或 `https://` 开头的 URL；长度 ≤ 200）
    ///   → UA 变为 `GlowReading/2.1 (+local desktop client; contact: <contact>)`；
    /// - 非法 → **忽略**并保持默认 UA（不报错、不编造任何默认联系方式）。
    pub fn with_contact(mut self, contact: &str) -> Self {
        let trimmed = contact.trim();
        if trimmed.is_empty()
            || trimmed.chars().count() > MAX_CONTACT_LENGTH
            || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return self;
        }
        if !(trimmed.contains('@') || trimmed.starts_with("https://")) {
            return self;
        }
        self.user_agent = format!(
            "{}; contact: {trimmed})",
            netguard::DEFAULT_USER_AGENT.trim_end_matches(')')
        );
        self
    }

    /// 登记用户已确认的自建书源主机（desktop 从 `store.state.opds_feeds` 填入）。
    ///
    /// 主机规范化（去空白、小写、去尾点）后保存；内置官方在线 provider 的主机即使被显式传入也会被剔除。
    pub fn with_user_feed_hosts<I, S>(mut self, hosts: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.user_feed_hosts = hosts
            .into_iter()
            .filter_map(|h| {
                let host: String = h.into();
                normalize_host(&host)
            })
            .filter(|h| !is_official_provider_host(h))
            .collect();
        self
    }

    /// 该地址应使用的出网策略：用户自建书源主机 → `UserFeed`（只放宽这一台主机）；
    /// 其余一律沿用 `self.network`（书海在线 provider 永远走 `Production`）。
    ///
    /// 内置官方在线 provider 的主机永远返回 `Production`（即便它们被写进 `user_feed_hosts`，
    /// 或 URL 使用了大小写/尾点等 FQDN 变体）。
    pub fn policy_for(&self, url: &str) -> NetworkPolicy {
        if matches!(self.network, NetworkPolicy::DevLoopback) {
            return self.network.clone();
        }
        let Ok(parsed) = netguard::parse_remote_url(url) else {
            return self.network.clone();
        };
        let Some(host) = normalize_host(&parsed.host) else {
            return self.network.clone();
        };
        if is_official_provider_host(&host) {
            return NetworkPolicy::Production;
        }
        if self
            .user_feed_hosts
            .iter()
            .filter_map(|stored| normalize_host(stored))
            .any(|stored| stored == host)
        {
            // netguard 用 URL 解析出的原始 host 逐字校验 `UserFeed::allowed_host`，
            // 因此这里保留 URL 自己的尾点 FQDN 形式。
            return NetworkPolicy::UserFeed {
                allowed_host: parsed.host.to_ascii_lowercase(),
            };
        }
        self.network.clone()
    }

    fn cache(&self) -> TtlCache {
        TtlCache::new(self.cache_dir.clone())
    }

    fn guarded(&self, expect: ExpectKind, accept: Option<&str>) -> GuardedRequest {
        GuardedRequest {
            user_agent: self.user_agent.clone(),
            accept: accept.map(str::to_owned),
            expect,
            max_bytes: netguard::MAX_SINGLE_FILE_BYTES,
        }
    }
}

/// 书源根目录下的默认缓存目录。
pub fn default_cache_dir(store_root: &Path) -> PathBuf {
    store_root.join("online-cache")
}

/// Provider 契约（同步阻塞）。
pub trait Provider: Send + Sync {
    fn id(&self) -> &ProviderId;
    fn capabilities(&self) -> ProviderCapabilities;
    fn search(
        &self,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> Result<SearchPage, ProviderError>;
    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError>;
    fn resolve_download(
        &self,
        ctx: &ProviderContext,
        req: &DownloadRequest,
    ) -> Result<DownloadResolution, ProviderError>;
    fn health(&self, ctx: &ProviderContext) -> HealthReport;
}

// ───────────────────────────── 限速 / 熔断 / 缓存 ─────────────────────────────

/// 连续失败多少次后打开熔断器。
pub const CIRCUIT_BREAKER_THRESHOLD: u32 = 3;
/// 熔断器打开后的冷却时长（秒），冷却后进入半开。
pub const CIRCUIT_BREAKER_COOLDOWN_SECS: u64 = 60;
/// 全局并发上限（同时在途的 provider 请求数）。
pub const MAX_GLOBAL_CONCURRENCY: usize = 4;
/// 搜索结果缓存 TTL（秒）。
pub const SEARCH_CACHE_TTL_SECS: u64 = 300;
/// 详情缓存 TTL（秒）。
pub const DETAIL_CACHE_TTL_SECS: u64 = 600;
/// 每页条目数。
pub const PAGE_SIZE: usize = 20;

/// 令牌桶：per-provider 限速。
#[derive(Debug, Clone)]
pub struct TokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last_secs: u64,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_per_sec: u32, now_secs: u64) -> Self {
        let capacity = capacity.max(1) as f64;
        Self {
            capacity,
            refill_per_sec: refill_per_sec.max(1) as f64,
            tokens: capacity,
            last_secs: now_secs,
        }
    }

    /// 尝试取一个令牌：`None` = 通过；`Some(秒)` = 需要等待（调用方据此返回 `RateLimited`）。
    pub fn try_acquire(&mut self, now_secs: u64) -> Option<u64> {
        if now_secs > self.last_secs {
            let elapsed = (now_secs - self.last_secs) as f64;
            self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
            self.last_secs = now_secs;
        }
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            return None;
        }
        let deficit = 1.0 - self.tokens;
        let wait = (deficit / self.refill_per_sec).ceil().max(1.0) as u64;
        Some(wait)
    }
}

/// 熔断器：连续失败 N 次打开，冷却后半开。
#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    threshold: u32,
    cooldown_secs: u64,
    failures: u32,
    opened_at: Option<u64>,
    half_open: bool,
}

impl CircuitBreaker {
    pub fn new(threshold: u32, cooldown_secs: u64) -> Self {
        Self {
            threshold: threshold.max(1),
            cooldown_secs,
            failures: 0,
            opened_at: None,
            half_open: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.opened_at.is_some() && !self.half_open
    }

    /// 当前是否允许发起请求（半开时允许一次探测）。
    pub fn allows(&mut self, now_secs: u64) -> bool {
        match self.opened_at {
            None => true,
            Some(opened) => {
                if now_secs.saturating_sub(opened) >= self.cooldown_secs {
                    self.half_open = true;
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn record_success(&mut self) {
        self.failures = 0;
        self.opened_at = None;
        self.half_open = false;
    }

    pub fn record_failure(&mut self, now_secs: u64) {
        self.failures = self.failures.saturating_add(1);
        if self.half_open || self.failures >= self.threshold {
            self.opened_at = Some(now_secs);
            self.half_open = false;
        }
    }
}

/// 短期磁盘缓存（带 TTL）。
#[derive(Debug, Clone)]
pub struct TtlCache {
    dir: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct CacheEnvelope<T> {
    expires_at: u64,
    payload: T,
}

impl TtlCache {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_for(&self, key: &str) -> PathBuf {
        self.dir
            .join(format!("{}.json", sha256_hex(key.as_bytes())))
    }

    pub fn get<T: DeserializeOwned>(&self, key: &str, now_secs: u64) -> Option<T> {
        let raw = std::fs::read(self.path_for(key)).ok()?;
        let envelope: CacheEnvelope<T> = serde_json::from_slice(&raw).ok()?;
        (envelope.expires_at > now_secs).then_some(envelope.payload)
    }

    pub fn put<T: Serialize>(&self, key: &str, value: &T, ttl_secs: u64, now_secs: u64) {
        if std::fs::create_dir_all(&self.dir).is_err() {
            return;
        }
        let envelope = CacheEnvelope {
            expires_at: now_secs.saturating_add(ttl_secs),
            payload: value,
        };
        if let Ok(bytes) = serde_json::to_vec(&envelope) {
            let _ = crate::store::atomic_write(&self.path_for(key), &bytes);
        }
    }
}

struct GlobalGate {
    max: usize,
    active: Mutex<usize>,
}

impl GlobalGate {
    fn new(max: usize) -> Self {
        Self {
            max: max.max(1),
            active: Mutex::new(0),
        }
    }

    fn try_acquire(self: &Arc<Self>) -> Option<GlobalPermit> {
        let mut active = self.active.lock().unwrap();
        if *active >= self.max {
            return None;
        }
        *active += 1;
        Some(GlobalPermit {
            gate: Arc::clone(self),
        })
    }
}

struct GlobalPermit {
    gate: Arc<GlobalGate>,
}

impl Drop for GlobalPermit {
    fn drop(&mut self) {
        let mut active = self.gate.active.lock().unwrap();
        *active = active.saturating_sub(1);
    }
}

// ───────────────────────────── 注册表 ─────────────────────────────

/// 白名单登记表：缺任何一项都不得注册。
#[derive(Clone)]
pub struct ProviderRegistration {
    pub id: ProviderId,
    /// 来源名（界面常显）。
    pub source_name: String,
    /// 官方文档 URL。
    pub docs_url: String,
    /// ToS / robots 审查日期。
    pub tos_reviewed_at: String,
    /// 允许访问的 host（allowlist）。
    pub allowed_hosts: Vec<String>,
    pub auth: AuthState,
    /// 令牌桶补充速率（每秒）。
    pub rate_limit_per_sec: u32,
    /// 令牌桶容量（突发）。
    pub burst: u32,
    /// 许可 / 使用条款摘要。
    pub license: String,
    pub provider: Arc<dyn Provider>,
}

struct ProviderRuntime {
    bucket: TokenBucket,
    breaker: CircuitBreaker,
    cooldown_until: u64,
}

/// Provider 白名单 + 外层限速/熔断/冷却状态。
pub struct ProviderRegistry {
    entries: Vec<ProviderRegistration>,
    runtime: Mutex<HashMap<String, ProviderRuntime>>,
    global: Arc<GlobalGate>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            runtime: Mutex::new(HashMap::new()),
            global: Arc::new(GlobalGate::new(MAX_GLOBAL_CONCURRENCY)),
        }
    }

    /// 首批 4 个合规 provider（不含用户自建 OPDS 书源）。
    pub fn with_builtin() -> Self {
        Self::with_builtin_for(Locale::ZhCn)
    }

    /// 首批 4 个合规 provider（不含用户自建 OPDS 书源），登记信息按给定语种生成。
    pub fn with_builtin_for(locale: Locale) -> Self {
        Self::with_user_opds_feeds_for(Vec::new(), locale)
    }

    /// 首批 4 个合规 provider + 用户自建 OPDS 书源（来自 `state.opds_feeds`）。
    pub fn with_user_opds_feeds(feeds: Vec<OpdsFeedConfig>) -> Self {
        Self::with_user_opds_feeds_for(feeds, Locale::ZhCn)
    }

    /// 首批 4 个合规 provider + 用户自建 OPDS 书源，登记信息（来源名 / 许可）按给定语种生成。
    pub fn with_user_opds_feeds_for(feeds: Vec<OpdsFeedConfig>, locale: Locale) -> Self {
        let mut registry = Self::new();
        registry.push(wikisource_registration(locale));
        registry.push(gutenberg_registration(locale));
        registry.push(openlibrary_registration(locale));
        if !feeds.is_empty() {
            let registration = user_opds_registration(feeds, locale);
            // 目录/额外下载主机若全部是内置官方主机，过滤后没有任何可登记主机；
            // 登记表要求 allowlist 非空，此时不登记 user-opds（不 panic，也不放行官方主机）。
            if !registration.allowed_hosts.is_empty() {
                registry.push(registration);
            }
        }
        registry
    }

    fn push(&mut self, registration: ProviderRegistration) {
        // 内置登记表在编译期已核对过必填项；这里失败属于编程错误。
        if let Err(err) = validate_registration(&registration) {
            debug_assert!(false, "内置 provider 登记不完整：{err}");
            return;
        }
        self.entries.push(registration);
    }

    /// 登记一个 provider（白名单）：必填项缺失或重复 id 都会被拒绝。
    pub fn register(&mut self, registration: ProviderRegistration) -> Result<(), ProviderError> {
        validate_registration(&registration)?;
        if self.entries.iter().any(|entry| entry.id == registration.id) {
            return Err(ProviderError::Invalid(format!(
                "书源「{}」已登记，不能重复登记。",
                registration.id
            )));
        }
        self.entries.push(registration);
        Ok(())
    }

    pub fn registrations(&self) -> &[ProviderRegistration] {
        &self.entries
    }

    pub fn get(&self, id: &ProviderId) -> Option<&ProviderRegistration> {
        self.entries.iter().find(|entry| &entry.id == id)
    }

    pub fn is_registered(&self, id: &ProviderId) -> bool {
        self.get(id).is_some()
    }

    pub fn ids(&self) -> Vec<ProviderId> {
        self.entries.iter().map(|entry| entry.id.clone()).collect()
    }

    /// 外层闸门：冷却 → 熔断 → 令牌桶 → 全局并发。返回的许可在调用期间持有。
    fn acquire(
        &self,
        registration: &ProviderRegistration,
        ctx: &ProviderContext,
    ) -> Result<GlobalPermit, ProviderError> {
        let now = ctx.clock_now_secs;
        {
            let mut runtime = self.runtime.lock().unwrap();
            let state =
                runtime
                    .entry(registration.id.0.clone())
                    .or_insert_with(|| ProviderRuntime {
                        bucket: TokenBucket::new(
                            registration.burst,
                            registration.rate_limit_per_sec,
                            now,
                        ),
                        breaker: CircuitBreaker::new(
                            CIRCUIT_BREAKER_THRESHOLD,
                            CIRCUIT_BREAKER_COOLDOWN_SECS,
                        ),
                        cooldown_until: 0,
                    });
            if now < state.cooldown_until {
                return Err(ProviderError::RateLimited {
                    retry_after_secs: state.cooldown_until - now,
                });
            }
            if !state.breaker.allows(now) {
                return Err(ProviderError::Network(pick(
                    ctx.locale,
                    &format!(
                        "书源「{}」连续失败已熔断，请在 {} 秒后再试。",
                        registration.source_name, CIRCUIT_BREAKER_COOLDOWN_SECS
                    ),
                    &format!(
                        "Source \"{}\" was circuit-broken after repeated failures; please retry in {} seconds.",
                        registration.source_name, CIRCUIT_BREAKER_COOLDOWN_SECS
                    ),
                )
                .to_owned()));
            }
            if let Some(wait) = state.bucket.try_acquire(now) {
                return Err(ProviderError::RateLimited {
                    retry_after_secs: wait,
                });
            }
        }
        self.global.try_acquire().ok_or(ProviderError::RateLimited {
            retry_after_secs: 1,
        })
    }

    fn record(
        &self,
        registration: &ProviderRegistration,
        ctx: &ProviderContext,
        result: &Result<(), ProviderError>,
    ) {
        let now = ctx.clock_now_secs;
        let mut runtime = self.runtime.lock().unwrap();
        let Some(state) = runtime.get_mut(&registration.id.0) else {
            return;
        };
        match result {
            Ok(()) => state.breaker.record_success(),
            Err(ProviderError::RateLimited { retry_after_secs }) => {
                // 尊重 Retry-After：冷却期内不再发任何请求。
                state.cooldown_until = now.saturating_add((*retry_after_secs).max(1));
            }
            Err(ProviderError::Disabled) => {}
            Err(_) => state.breaker.record_failure(now),
        }
    }

    fn search_one(
        &self,
        registration: &ProviderRegistration,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> OnlineSearchOutcome {
        let mut outcome = OnlineSearchOutcome {
            provider: registration.id.clone(),
            source_name: registration.source_name.clone(),
            license: registration.license.clone(),
            page: None,
            error: None,
            cached: false,
        };
        if !registration.provider.capabilities().search {
            outcome.error = Some(ProviderError::Invalid(
                pick(
                    ctx.locale,
                    &format!("书源「{}」不支持检索。", registration.source_name),
                    &format!(
                        "Source \"{}\" does not support search.",
                        registration.source_name
                    ),
                )
                .to_owned(),
            ));
            return outcome;
        }
        let cache_key = format!(
            "search|{}|{}|{}|{}",
            registration.id,
            req.query,
            req.page,
            req.lang_hint.as_deref().unwrap_or("")
        );
        let cache = ctx.cache();
        if let Some(page) = cache.get::<SearchPage>(&cache_key, ctx.clock_now_secs) {
            outcome.page = Some(page);
            outcome.cached = true;
            return outcome;
        }
        match self.acquire(registration, ctx) {
            Err(err) => outcome.error = Some(err),
            Ok(permit) => {
                let result = registration.provider.search(ctx, req);
                drop(permit);
                match result {
                    Ok(page) => {
                        self.record(registration, ctx, &Ok(()));
                        cache.put(&cache_key, &page, SEARCH_CACHE_TTL_SECS, ctx.clock_now_secs);
                        outcome.page = Some(page);
                    }
                    Err(err) => {
                        self.record(registration, ctx, &Err(err.clone()));
                        outcome.error = Some(err);
                    }
                }
            }
        }
        outcome
    }
}

fn validate_registration(registration: &ProviderRegistration) -> Result<(), ProviderError> {
    let mut missing: Vec<&str> = Vec::new();
    if registration.source_name.trim().is_empty() {
        missing.push("来源名");
    }
    if registration.docs_url.trim().is_empty() {
        missing.push("官方文档 URL");
    }
    if registration.tos_reviewed_at.trim().is_empty() {
        missing.push("ToS 审查日期");
    }
    if registration.allowed_hosts.is_empty()
        || registration
            .allowed_hosts
            .iter()
            .any(|host| host.trim().is_empty())
    {
        missing.push("allowlist host");
    }
    if registration.license.trim().is_empty() {
        missing.push("许可");
    }
    if registration.id.0.trim().is_empty() {
        missing.push("provider id");
    }
    if missing.is_empty() {
        return Ok(());
    }
    Err(ProviderError::Invalid(format!(
        "书源登记信息不完整，缺少：{}。未登记的书源不可用。",
        missing.join("、")
    )))
}

// ───────────────────────────── 顶层 API ─────────────────────────────

/// 检索全部已登记书源（单来源失败不影响其它来源）。
pub fn search_all(
    registry: &ProviderRegistry,
    ctx: &ProviderContext,
    req: &SearchRequest,
) -> Result<Vec<OnlineSearchOutcome>, ProviderError> {
    if !online_enabled() {
        return Err(ProviderError::Disabled);
    }
    let outcomes: Vec<OnlineSearchOutcome> = registry
        .registrations()
        .iter()
        .map(|registration| registry.search_one(registration, ctx, req))
        .collect();
    if outcomes.is_empty() {
        return Err(ProviderError::Invalid(
            pick(
                ctx.locale,
                "尚未登记任何书源，请先在「找书 → OPDS 书源」里添加自建书源。",
                "No book source is registered yet; add a self-hosted source under \"Find books → OPDS sources\" first.",
            )
            .to_owned(),
        ));
    }
    Ok(outcomes)
}

/// 单书详情。
pub fn detail(
    registry: &ProviderRegistry,
    ctx: &ProviderContext,
    id: &BookId,
) -> Result<BookDetail, ProviderError> {
    if !online_enabled() {
        return Err(ProviderError::Disabled);
    }
    let registration = registry.get(&id.provider).ok_or_else(|| {
        ProviderError::Invalid(
            pick(
                ctx.locale,
                &format!("书源「{}」未登记，不能使用。", id.provider),
                &format!(
                    "Source \"{}\" is not registered and cannot be used.",
                    id.provider
                ),
            )
            .to_owned(),
        )
    })?;
    if !registration.provider.capabilities().detail {
        return Err(ProviderError::Invalid(
            pick(
                ctx.locale,
                &format!("书源「{}」不提供详情。", registration.source_name),
                &format!(
                    "Source \"{}\" does not provide details.",
                    registration.source_name
                ),
            )
            .to_owned(),
        ));
    }
    let cache_key = format!("detail|{}|{}", registration.id, id.value);
    let cache = ctx.cache();
    if let Some(detail) = cache.get::<BookDetail>(&cache_key, ctx.clock_now_secs) {
        return Ok(detail);
    }
    let permit = registry.acquire(registration, ctx)?;
    let result = registration.provider.detail(ctx, id);
    drop(permit);
    match result {
        Ok(detail) => {
            registry.record(registration, ctx, &Ok(()));
            cache.put(
                &cache_key,
                &detail,
                DETAIL_CACHE_TTL_SECS,
                ctx.clock_now_secs,
            );
            Ok(detail)
        }
        Err(err) => {
            registry.record(registration, ctx, &Err(err.clone()));
            Err(err)
        }
    }
}

/// 解析下载地址（票据 `url` 只在内存中流转，不缓存、不落盘、不写日志）。
pub fn resolve_download(
    registry: &ProviderRegistry,
    ctx: &ProviderContext,
    req: &DownloadRequest,
) -> Result<DownloadResolution, ProviderError> {
    if !online_enabled() {
        return Err(ProviderError::Disabled);
    }
    let registration = registry.get(&req.id.provider).ok_or_else(|| {
        ProviderError::Invalid(
            pick(
                ctx.locale,
                &format!("书源「{}」未登记，不能使用。", req.id.provider),
                &format!(
                    "Source \"{}\" is not registered and cannot be used.",
                    req.id.provider
                ),
            )
            .to_owned(),
        )
    })?;
    let permit = registry.acquire(registration, ctx)?;
    let result = registration.provider.resolve_download(ctx, req);
    drop(permit);
    match result {
        Ok(resolution) => {
            // 运行时主机白名单：票据 URL 的主机必须是该 provider 登记的 allowlist 主机。
            // 这道校验补上「被篡改的用户自建 OPDS 书源把 acquisition link 指向任意主机」
            // 的空档（此前 allowed_hosts 只在注册期校验非空）。
            if let DownloadResolution::Ready(ticket) = &resolution {
                ensure_ticket_host_allowed(registration, &ticket.url, ctx.locale)?;
            }
            registry.record(registration, ctx, &Ok(()));
            Ok(resolution)
        }
        Err(err) => {
            registry.record(registration, ctx, &Err(err.clone()));
            Err(err)
        }
    }
}

/// 票据 URL 的主机必须可解析（只允许 http/https）。
fn ticket_host(url: &str, locale: Locale) -> Result<String, ProviderError> {
    let parsed = netguard::parse_remote_url(url).map_err(|err| {
        ProviderError::Invalid(
            pick(
                locale,
                &format!("下载地址无效，已拒绝：{err}"),
                &format!("The download URL is invalid and was rejected: {err}"),
            )
            .to_owned(),
        )
    })?;
    Ok(normalize_host(&parsed.host).ok_or_else(|| {
        ProviderError::Invalid(
            pick(
                locale,
                "下载地址无效，已拒绝：地址缺少主机名。",
                "The download URL is invalid and was rejected: the URL has no host name.",
            )
            .to_owned(),
        )
    })?)
}

/// 票据 URL 的主机必须在该 provider 登记的 `allowed_hosts` 内（运行时强校验）。
fn ensure_ticket_host_allowed(
    registration: &ProviderRegistration,
    url: &str,
    locale: Locale,
) -> Result<(), ProviderError> {
    let host = ticket_host(url, locale)?;
    // user-opds 永远不得凭白名单取回官方主机票据（纵深防御：即使登记表被手工写入官方主机）。
    let user_opds_official_ticket =
        registration.id.as_str() == "user-opds" && is_official_provider_host(&host);
    let allowed = !user_opds_official_ticket
        && registration
            .allowed_hosts
            .iter()
            .filter_map(|allowed| normalize_host(allowed))
            .any(|allowed| allowed == host);
    if allowed {
        return Ok(());
    }
    Err(ProviderError::Invalid(
        pick(
            locale,
            &format!(
                "已拒绝从「{host}」取书：该地址不在书源「{}」登记的主机白名单内。",
                registration.source_name
            ),
            &format!(
                "Refused to fetch the book from \"{host}\": the address is not in the host allowlist registered for source \"{}\".",
                registration.source_name
            ),
        )
        .to_owned(),
    ))
}

/// 票据 URL 的主机必须在**任一已登记 provider** 的 `allowed_hosts` 并集内（纵深防御）。
///
/// `DownloadTicket` 没有 provider 字段，无法反查它来自哪个书源；因此用并集校验：
/// 至少不会被引到「从未登记过的任意主机」。
fn ensure_ticket_host_in_registry(
    registry: &ProviderRegistry,
    url: &str,
    locale: Locale,
) -> Result<(), ProviderError> {
    let host = ticket_host(url, locale)?;
    let allowed = registry.registrations().iter().any(|registration| {
        registration
            .allowed_hosts
            .iter()
            .filter_map(|allowed| normalize_host(allowed))
            .any(|allowed| allowed == host)
    });
    if allowed {
        return Ok(());
    }
    Err(ProviderError::Invalid(
        pick(
            locale,
            &format!("已拒绝从「{host}」取书：该地址不在任何已登记书源的主机白名单内。"),
            &format!(
                "Refused to fetch the book from \"{host}\": the address is not in the host allowlist of any registered source."
            ),
        )
        .to_owned(),
    ))
}

/// 维基文库票据的格式标记：官方 API JSON → 本地转 EPUB。
pub const FORMAT_WIKISOURCE_JSON: &str = "wikisource-json";

/// 按票据取回字节（走加固通道 + Content-Type/魔数/加密校验）。
///
/// **前置条件**：票据必须来自 [`resolve_download`]（那里已做主机白名单校验）；
/// 本函数自身不做白名单校验，纵深防御请用 [`fetch_ready_ticket_in`]。
pub fn fetch_ready_ticket(
    ctx: &ProviderContext,
    ticket: &DownloadTicket,
) -> Result<Vec<u8>, ProviderError> {
    if !online_enabled() {
        return Err(ProviderError::Disabled);
    }
    if let Some(expires_at) = ticket.expires_at
        && ctx.clock_now_secs >= expires_at
    {
        return Err(ProviderError::LinkExpired);
    }
    let bytes = if ticket.offer.format == FORMAT_WIKISOURCE_JSON {
        let response = netguard::guarded_get(
            &ticket.url,
            &ctx.policy_for(&ticket.url),
            &ctx.guarded(ExpectKind::Json, Some("application/json")),
        )
        .map_err(netguard_error)?;
        if let Some(err) = classify_response(&response, ctx.locale) {
            return Err(err);
        }
        let html = wikisource_parse_html(&response.body)?;
        let article = crate::clipper::extract_readable_article(&html, None).map_err(|err| {
            ProviderError::Invalid(
                pick(
                    ctx.locale,
                    &format!("官方 API 返回的内容无法转换为书籍：{err}"),
                    &format!("The content returned by the official API could not be converted into a book: {err}"),
                )
                .to_owned(),
            )
        })?;
        let epub = crate::clipper::article_to_epub(&article).map_err(|err| {
            ProviderError::Invalid(
                pick(
                    ctx.locale,
                    &format!("本地生成 EPUB 失败：{err}"),
                    &format!("Failed to build the EPUB locally: {err}"),
                )
                .to_owned(),
            )
        })?;
        netguard::verify_epub_bytes(&epub).map_err(netguard_error)?;
        epub
    } else {
        let expect = if ticket.expected_mime.contains("pdf") {
            ExpectKind::Pdf
        } else {
            ExpectKind::Epub
        };
        let response = netguard::guarded_get(
            &ticket.url,
            &ctx.policy_for(&ticket.url),
            &ctx.guarded(expect, None),
        )
        .map_err(netguard_error)?;
        if let Some(err) = classify_response(&response, ctx.locale) {
            return Err(err);
        }
        if let Some(expected) = ticket.expected_size {
            let actual = response.body.len() as u64;
            if actual != expected {
                return Err(ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        &format!(
                            "下载大小与预期不符（预期 {expected} 字节，实际 {actual} 字节），已拒绝入库。"
                        ),
                        &format!(
                            "Downloaded size does not match the expectation (expected {expected} bytes, got {actual} bytes); the file was rejected."
                        ),
                    )
                    .to_owned(),
                ));
            }
        }
        response.body
    };
    Ok(bytes)
}

/// 纵深防御版取回：先按主机白名单校验票据，再调 [`fetch_ready_ticket`]。
///
/// `DownloadTicket` 没有 provider 字段，因此用 `registry` 里**所有**已登记 provider 的
/// `allowed_hosts` 并集做校验：白名单外主机的票据在这里被拒绝，不会发出任何网络请求。
pub fn fetch_ready_ticket_in(
    registry: &ProviderRegistry,
    ctx: &ProviderContext,
    ticket: &DownloadTicket,
) -> Result<Vec<u8>, ProviderError> {
    if !online_enabled() {
        return Err(ProviderError::Disabled);
    }
    ensure_ticket_host_in_registry(registry, &ticket.url, ctx.locale)?;
    fetch_ready_ticket(ctx, ticket)
}

/// 全部 provider 的健康报告（只读轻量、带缓存，不探测未知域名）。
pub fn health_all(registry: &ProviderRegistry, ctx: &ProviderContext) -> Vec<HealthReport> {
    registry
        .registrations()
        .iter()
        .map(|registration| {
            let cache_key = format!("health|{}", registration.id);
            let cache = ctx.cache();
            if let Some(report) = cache.get::<HealthReport>(&cache_key, ctx.clock_now_secs) {
                return report;
            }
            let report = registration.provider.health(ctx);
            cache.put(
                &cache_key,
                &report,
                SEARCH_CACHE_TTL_SECS,
                ctx.clock_now_secs,
            );
            report
        })
        .collect()
}

// ───────────────────────────── 工具 ─────────────────────────────

/// SHA-256（hex）。
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// 下载地址的哈希（provenance 用；不暴露真实 URL）。
pub fn url_hash(url: &str) -> String {
    sha256_hex(url.as_bytes())
}

/// 重算任意文件（快照 / 目录缓存）的 SHA-256，供 provenance 复核。
pub fn recompute_snapshot_sha256(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).with_context(|| format!("无法读取文件：{}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

fn encode(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

fn rfc3339(secs: u64) -> String {
    time::OffsetDateTime::from_unix_timestamp(secs as i64)
        .ok()
        .and_then(|dt| {
            dt.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_default()
}

fn netguard_error(err: anyhow::Error) -> ProviderError {
    ProviderError::Network(err.to_string())
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn strip_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(240));
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
        if out.chars().count() >= 200 {
            out.push('…');
            break;
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 把上游 HTTP 状态映射为契约错误（challenge/429/401 只提示，不重试、不伪装）。
fn classify_response(response: &GuardedResponse, locale: Locale) -> Option<ProviderError> {
    if response.is_success() {
        return None;
    }
    match response.status {
        429 => Some(ProviderError::RateLimited {
            retry_after_secs: response.retry_after_secs.unwrap_or(60),
        }),
        401 | 407 => Some(ProviderError::Network(
            pick(
                locale,
                "该书源需要登录凭据；本应用不代存任何第三方账号，请改用外部浏览器或自建书源。",
                "This source requires sign-in credentials; this app never stores third-party accounts. Use an external browser or a self-hosted source instead.",
            )
            .to_owned(),
        )),
        403 | 503 => {
            let text = response.text().to_ascii_lowercase();
            if text.contains("checking your browser")
                || text.contains("cf-challenge")
                || text.contains("just a moment")
                || text.contains("captcha")
                || text.contains("人机验证")
            {
                Some(ProviderError::HumanVerificationRequired)
            } else {
                Some(ProviderError::Network(
                    pick(
                        locale,
                        &format!("该书源返回 HTTP {}，请稍后再试。", response.status),
                        &format!("The source returned HTTP {}; please try again later.", response.status),
                    )
                    .to_owned(),
                ))
            }
        }
        404 => Some(ProviderError::NotFound),
        status => Some(ProviderError::Network(
            pick(
                locale,
                &format!("该书源返回 HTTP {status}，请稍后再试。"),
                &format!("The source returned HTTP {status}; please try again later."),
            )
            .to_owned(),
        )),
    }
}

impl BookSource {
    /// 由 provenance 生成书卡上的来源记录。
    pub fn from_provenance(
        kind: &str,
        record: &ProvenanceRecord,
        url_hash: &str,
        verified: bool,
    ) -> Self {
        let host = netguard::parse_remote_url(&record.source_url)
            .map(|url| url.host)
            .unwrap_or_default();
        Self {
            kind: kind.to_owned(),
            name: record.source_name.clone(),
            host,
            fetched_at: record.fetched_at.clone(),
            url_hash: url_hash.to_owned(),
            license: Some(record.license.clone()).filter(|value| !value.is_empty()),
            verified,
        }
    }
}

// ───────────────────────────── provider：中文维基文库 ─────────────────────────────

/// 官方 MediaWiki API 端点。
pub const WIKISOURCE_API: &str = "https://zh.wikisource.org/w/api.php";
/// 官方文档。
pub const WIKISOURCE_DOCS_URL: &str = "https://www.mediawiki.org/wiki/API:Main_page";
const WIKISOURCE_LICENSE_ZH: &str = "CC BY-SA 4.0（需署名：维基文库贡献者）";
const WIKISOURCE_LICENSE_EN: &str = "CC BY-SA 4.0 (attribution required: Wikisource contributors)";
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const WIKISOURCE_TRADEMARK_ZH: &str =
    "维基文库与 Wikimedia 是 Wikimedia Foundation 的商标；本应用与其无关联。";
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const WIKISOURCE_TRADEMARK_EN: &str = "Wikisource and Wikimedia are trademarks of the Wikimedia Foundation; this app is not affiliated with them.";

fn wikisource_license(locale: Locale) -> &'static str {
    pick(locale, WIKISOURCE_LICENSE_ZH, WIKISOURCE_LICENSE_EN)
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_trademark(locale: Locale) -> &'static str {
    pick(locale, WIKISOURCE_TRADEMARK_ZH, WIKISOURCE_TRADEMARK_EN)
}

fn wikisource_source_name(locale: Locale) -> &'static str {
    pick(locale, "中文维基文库", "Chinese Wikisource")
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_author(locale: Locale) -> &'static str {
    pick(locale, "维基文库贡献者", "Wikisource contributors")
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_untitled(locale: Locale) -> &'static str {
    pick(locale, "未命名条目", "Untitled entry")
}

/// 维基文库检索条目的降噪层级：声明顺序即排序优先级；同层保持上游相对顺序。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum WikisourceHitTier {
    /// 显式典籍 / 诗词 / 集传 / 作者标记（或足够长的非公文条目）：排最前。
    BookLike,
    /// 无明确正负信号的条目：排中间。
    Neutral,
    /// 显式公文 / 法律 / 公告 / 名录类条目：沉底，与正文长度无关。
    NonBookDocument,
}

/// 显式公文 / 法律 / 公告 / 名录类标题特征（命中即沉底，不看正文长度）。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const WIKISOURCE_DOCUMENT_MARKERS: &[&str] = &[
    "民事判决书",
    "民事判決書",
    "刑事判决书",
    "刑事判決書",
    "行政判决书",
    "行政判決書",
    "判决书",
    "判決書",
    "裁定书",
    "裁定書",
    "调解书",
    "調解書",
    "决定书",
    "決定書",
    "通知书",
    "通知書",
    "通知",
    "公告",
    "通告",
    "通报",
    "通報",
    "公示",
    "批复",
    "批復",
    "意见书",
    "意見書",
    "意见",
    "意見",
    "报告",
    "報告",
    "方案",
    "办法",
    "辦法",
    "规定",
    "規定",
    "条例",
    "條例",
    "细则",
    "細則",
    "标准",
    "標準",
    "操作指南",
    "使用指南",
    "办事指南",
    "辦事指南",
    "服务指南",
    "服務指南",
    "目录",
    "目錄",
    "索引",
    "纪要",
    "紀要",
    "章程",
    "公约",
    "公約",
    "声明",
    "聲明",
];

/// 「像书」的判据特征字（典籍 / 诗词 / 曲赋 / 演义章回 / 近体诗；不含「書」，
/// 以免把「判決書」这类条目误判为书；简体「书」同理不入列）。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const WIKISOURCE_BOOK_MARKERS: &[&str] = &[
    "詩",
    "诗",
    "詞",
    "词",
    "賦",
    "赋",
    "集",
    "記",
    "记",
    "傳",
    "传",
    "卷",
    "篇",
    "曲",
    "辭",
    "辞",
    "演義",
    "演义",
    "章回",
    "七律",
    "五律",
    "七絕",
    "七绝",
    "五絕",
    "五绝",
    "絕句",
    "绝句",
    "圖書集成",
    "图书集成",
    "四庫全書",
    "四库全书",
    "太平御覽",
    "太平御览",
    "古文觀止",
    "古文观止",
    "詩經",
    "诗经",
    "論語",
    "论语",
    "尚書",
    "尚书",
    "漢書",
    "汉书",
    "資治通鑑",
    "资治通鉴",
    "楚辭",
    "楚辞",
    "樂府",
    "乐府",
    "唐詩",
    "唐诗",
    "宋詞",
    "宋词",
    "元曲",
    "文選",
    "文选",
];

/// 常见词牌名（标题命中即按诗词 / 曲处理，简体与繁体并列）。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const WIKISOURCE_CI_TUNE_MARKERS: &[&str] = &[
    "浣溪沙",
    "蝶戀花",
    "蝶恋花",
    "菩薩蠻",
    "菩萨蛮",
    "水調歌頭",
    "水调歌头",
    "念奴嬌",
    "念奴娇",
    "山坡羊",
    "天淨沙",
    "天净沙",
    "沁園春",
    "沁园春",
    "如夢令",
    "如梦令",
    "臨江仙",
    "临江仙",
    "卜算子",
    "憶江南",
    "忆江南",
    "滿江紅",
    "满江红",
    "鷓鴣天",
    "鹧鸪天",
    "定風波",
    "定风波",
    "青玉案",
    "漁家傲",
    "渔家傲",
    "虞美人",
    "釵頭鳳",
    "钗头凤",
    "一剪梅",
    "聲聲慢",
    "声声慢",
    "醉花陰",
    "醉花阴",
];
/// 正文长度达到该值时，非公文条目也视为「像书」。仅作正向信号，不能把公文 / 法律类升为「像书」。
pub const WIKISOURCE_BOOK_MIN_SIZE: u64 = 2000;

/// 标题是否显式属于公文 / 法律 / 公告 / 名录类条目。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_is_official_document(title: &str) -> bool {
    let has_marker = WIKISOURCE_DOCUMENT_MARKERS
        .iter()
        .any(|marker| title.contains(marker));
    // 「函」单字过宽（如「函谷關」），只在公文式标题里生效。
    let is_letter = title.ends_with('函')
        || title.contains("函〔")
        || title.contains("函[")
        || title.contains("公函")
        || title.contains("复函")
        || title.contains("復函")
        || title.contains("的函");
    has_marker || is_letter
}

/// 标题是否含典籍 / 诗词 / 曲赋 / 词牌等正向特征。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_has_classical_marker(title: &str) -> bool {
    WIKISOURCE_BOOK_MARKERS
        .iter()
        .chain(WIKISOURCE_CI_TUNE_MARKERS.iter())
        .any(|marker| title.contains(marker))
}

/// 标题或摘要是否含作者标记。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_has_author_marker(title: &str, snippet: &str) -> bool {
    title.contains("作者：")
        || title.contains("作者:")
        || snippet.contains("作者：")
        || snippet.contains("作者:")
}

/// 可解释的三级分类（不丢弃任何条目）：
/// 1. 标题命中公文 / 法律 / 公告 / 名录特征 → `NonBookDocument`，与 `size` 无关；
/// 2. 标题含典籍 / 诗词 / 词牌特征，或标题 / 摘要含「作者：」，或 `size >= 2000` → `BookLike`；
/// 3. 其余 → `Neutral`。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_hit_tier(title: &str, snippet: &str, size: Option<u64>) -> WikisourceHitTier {
    if wikisource_is_official_document(title) {
        return WikisourceHitTier::NonBookDocument;
    }
    let has_classical = wikisource_has_classical_marker(title);
    let has_author = wikisource_has_author_marker(title, snippet);
    let is_large = size.is_some_and(|size| size >= WIKISOURCE_BOOK_MIN_SIZE);
    if has_classical || has_author || is_large {
        WikisourceHitTier::BookLike
    } else {
        WikisourceHitTier::Neutral
    }
}

/// 维基文库检索结果是否「像书」（即最高层 `BookLike`）：
/// 标题/摘要含「作者：」；或标题含典籍 / 诗词 / 词牌特征；或非公文条目正文足够长（`size >= 2000`）。
#[cfg_attr(not(test), allow(dead_code))]
fn wikisource_looks_like_a_book(title: &str, snippet: &str, size: Option<u64>) -> bool {
    wikisource_hit_tier(title, snippet, size) == WikisourceHitTier::BookLike
}

/// 「不像书」的条目在摘要前加的标记（不丢弃条目，来源透明、用户自行判断）。
#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn wikisource_non_book_marker(locale: Locale) -> &'static str {
    pick(locale, "（可能非书籍条目）", "(may not be a book)")
}

/// 中文维基文库（官方 MediaWiki API；Ready 下载：官方 JSON → 本地转 EPUB）。
pub struct WikisourceProvider {
    id: ProviderId,
    base: String,
}

impl Default for WikisourceProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl WikisourceProvider {
    pub fn new() -> Self {
        Self {
            id: ProviderId::new("wikisource"),
            base: WIKISOURCE_API.to_owned(),
        }
    }

    /// 仅供单测 / e2e 指向**回环** stub；非回环主机一律拒绝，
    /// 因此生产构建无法借此把官方端点改写成任何外部地址（不做镜像发现）。
    #[doc(hidden)]
    pub fn with_loopback_base(base: &str) -> Result<Self, ProviderError> {
        let parsed = netguard::parse_remote_url(base)
            .map_err(|err| ProviderError::Invalid(format!("回环端点无效：{err}")))?;
        let host = parsed.host.to_ascii_lowercase();
        let is_loopback = host == "localhost"
            || host.ends_with(".localhost")
            || host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        if !is_loopback {
            return Err(ProviderError::Invalid(format!(
                "只允许回环地址（127.0.0.1 / ::1 / localhost），已拒绝「{host}」。"
            )));
        }
        Ok(Self {
            id: ProviderId::new("wikisource"),
            base: base.to_owned(),
        })
    }

    /// 仅供单测指向回环 stub；生产构建无法改写官方端点（不做镜像发现）。
    #[cfg(test)]
    pub(crate) fn with_base(base: &str) -> Self {
        Self::with_loopback_base(base).expect("单测 stub 必须使用回环地址")
    }

    fn parse_url(&self, pageid: &str) -> String {
        format!(
            "{}?action=parse&pageid={}&prop=text&format=json&formatversion=2",
            self.base,
            encode(pageid)
        )
    }

    fn offer(&self, pageid: &str, locale: Locale) -> FormatOffer {
        FormatOffer {
            format: FORMAT_WIKISOURCE_JSON.into(),
            mime: "application/json".into(),
            size_bytes: None,
            label: pick(
                locale,
                "官方 API 正文（本地转 EPUB）",
                "Official API text (converted to EPUB locally)",
            )
            .to_owned(),
            url_hash: url_hash(&self.parse_url(pageid)),
        }
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 把 `action=parse&prop=text` 的官方 JSON 转成带标题的完整 HTML，供本地 EPUB 转换使用。
fn wikisource_parse_html(body: &[u8]) -> Result<String, ProviderError> {
    let value: serde_json::Value =
        serde_json::from_slice(body).map_err(|_| ProviderError::UpstreamChanged)?;
    let parse = value.get("parse").ok_or(ProviderError::UpstreamChanged)?;
    let fragment = parse
        .get("text")
        .and_then(|text| text.as_str())
        .ok_or(ProviderError::UpstreamChanged)?;
    let title = parse
        .get("title")
        .and_then(|title| title.as_str())
        .unwrap_or("维基文库条目");
    Ok(format!(
        "<!doctype html><html><head><title>{title}</title><meta name=\"author\" content=\"维基文库贡献者\"/></head><body><h1>{title}</h1>{fragment}</body></html>",
        title = escape_html(title),
    ))
}

impl Provider for WikisourceProvider {
    fn id(&self) -> &ProviderId {
        &self.id
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            search: true,
            detail: true,
            download: true,
            auth: AuthState::Anonymous,
            max_page: 50,
            formats: vec![FORMAT_WIKISOURCE_JSON.into(), "epub".into()],
            opds_version: None,
        }
    }

    fn search(
        &self,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> Result<SearchPage, ProviderError> {
        #[cfg(feature = "network")]
        {
            let query = req.query.trim();
            if query.is_empty() {
                return Err(ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        "请输入要寻找的书名或关键词。",
                        "Please enter a book title or keyword to look for.",
                    )
                    .to_owned(),
                ));
            }
            let page = req.page.max(1);
            let url = format!(
                "{}?action=query&list=search&srsearch={}&srlimit={PAGE_SIZE}&sroffset={}&format=json&formatversion=2&utf8=1",
                self.base,
                encode(query),
                (page - 1) as usize * PAGE_SIZE
            );
            let response = netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            let value: serde_json::Value = serde_json::from_slice(&response.body)
                .map_err(|_| ProviderError::UpstreamChanged)?;
            let hits = value
                .get("query")
                .and_then(|query| query.get("search"))
                .and_then(|search| search.as_array())
                .ok_or(ProviderError::UpstreamChanged)?;
            let total = value
                .get("query")
                .and_then(|query| query.get("searchinfo"))
                .and_then(|info| info.get("totalhits"))
                .and_then(|total| total.as_u64());
            let mut items: Vec<(WikisourceHitTier, BookSummary)> = Vec::new();
            for hit in hits {
                let pageid = hit
                    .get("pageid")
                    .and_then(|id| id.as_i64())
                    .ok_or(ProviderError::UpstreamChanged)?;
                let title = hit
                    .get("title")
                    .and_then(|title| title.as_str())
                    .unwrap_or(wikisource_untitled(ctx.locale))
                    .to_owned();
                let snippet = strip_html(
                    hit.get("snippet")
                        .and_then(|snippet| snippet.as_str())
                        .unwrap_or(""),
                );
                let size = hit.get("size").and_then(|size| size.as_u64());
                let tier = wikisource_hit_tier(&title, &snippet, size);
                let looks_like_a_book = tier == WikisourceHitTier::BookLike;
                let summary = if looks_like_a_book {
                    snippet
                } else {
                    let marker = wikisource_non_book_marker(ctx.locale);
                    if snippet.is_empty() {
                        marker.to_owned()
                    } else {
                        format!("{marker} {snippet}")
                    }
                };
                let pageid = pageid.to_string();
                items.push((
                    tier,
                    BookSummary {
                        id: BookId {
                            provider: self.id.clone(),
                            value: pageid.clone(),
                        },
                        title,
                        author: wikisource_author(ctx.locale).to_owned(),
                        year: None,
                        summary,
                        language: "zh".into(),
                        license: Some(wikisource_license(ctx.locale).to_owned()),
                        source_name: wikisource_source_name(ctx.locale).to_owned(),
                        formats: vec![self.offer(&pageid, ctx.locale)],
                        book_like: Some(looks_like_a_book),
                    },
                ));
            }
            // 降噪：按层级稳定排序（典籍 / 诗词 → 中性 → 公文 / 法律），同层保持上游相对顺序；
            // 不过滤、不丢弃，每个上游命中恰好返回一次。
            items.sort_by_key(|(tier, _)| *tier);
            let items = items.into_iter().map(|(_, item)| item).collect();
            Ok(SearchPage {
                provider: self.id.clone(),
                query: req.query.clone(),
                page,
                total,
                items,
            })
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ctx, req);
            Err(ProviderError::Disabled)
        }
    }

    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError> {
        #[cfg(feature = "network")]
        {
            if id.value.trim().is_empty() || !id.value.chars().all(|c| c.is_ascii_digit()) {
                return Err(ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        "维基文库条目编号无效。",
                        "The Wikisource entry id is invalid.",
                    )
                    .to_owned(),
                ));
            }
            let url = format!(
                "{}?action=query&prop=info%7Cextracts&pageids={}&exintro=1&explaintext=1&inprop=url&format=json&formatversion=2",
                self.base,
                encode(&id.value)
            );
            let response = netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            let value: serde_json::Value = serde_json::from_slice(&response.body)
                .map_err(|_| ProviderError::UpstreamChanged)?;
            let page = value
                .get("query")
                .and_then(|query| query.get("pages"))
                .and_then(|pages| pages.as_array())
                .and_then(|pages| pages.first())
                .ok_or(ProviderError::UpstreamChanged)?;
            if page.get("missing").is_some() {
                return Err(ProviderError::NotFound);
            }
            let title = page
                .get("title")
                .and_then(|title| title.as_str())
                .unwrap_or(wikisource_untitled(ctx.locale))
                .to_owned();
            let description = page
                .get("extract")
                .and_then(|extract| extract.as_str())
                .unwrap_or("")
                .to_owned();
            let source_url = page
                .get("fullurl")
                .and_then(|url| url.as_str())
                .unwrap_or("https://zh.wikisource.org/")
                .to_owned();
            let offer = self.offer(&id.value, ctx.locale);
            let summary = BookSummary {
                id: id.clone(),
                title,
                author: wikisource_author(ctx.locale).to_owned(),
                year: None,
                summary: description.chars().take(200).collect(),
                language: "zh".into(),
                license: Some(wikisource_license(ctx.locale).to_owned()),
                source_name: wikisource_source_name(ctx.locale).to_owned(),
                formats: vec![offer.clone()],
                book_like: None,
            };
            Ok(BookDetail {
                summary,
                description,
                provenance: ProvenanceRecord {
                    source_name: pick(
                        ctx.locale,
                        "中文维基文库（Wikisource）",
                        "Chinese Wikisource (Wikisource)",
                    )
                    .to_owned(),
                    source_url,
                    fetched_at: rfc3339(ctx.clock_now_secs),
                    license: wikisource_license(ctx.locale).to_owned(),
                    sha256: sha256_hex(&response.body),
                    trademark_notice: wikisource_trademark(ctx.locale).to_owned(),
                },
                offers: vec![offer],
            })
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ctx, id);
            Err(ProviderError::Disabled)
        }
    }

    fn resolve_download(
        &self,
        ctx: &ProviderContext,
        req: &DownloadRequest,
    ) -> Result<DownloadResolution, ProviderError> {
        let offer = self.offer(&req.id.value, ctx.locale);
        Ok(DownloadResolution::Ready(DownloadTicket {
            offer,
            expires_at: Some(ctx.clock_now_secs.saturating_add(300)),
            expected_mime: "application/json".into(),
            expected_size: None,
            url: self.parse_url(&req.id.value),
        }))
    }

    fn health(&self, ctx: &ProviderContext) -> HealthReport {
        #[cfg(feature = "network")]
        {
            let url = format!(
                "{}?action=query&meta=siteinfo&format=json&formatversion=2",
                self.base
            );
            match netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            ) {
                Ok(response) => match classify_response(&response, ctx.locale) {
                    Some(err) => HealthReport {
                        provider: self.id.clone(),
                        ok: false,
                        detail: err.to_string(),
                        checked_at: ctx.clock_now_secs,
                    },
                    None => HealthReport {
                        provider: self.id.clone(),
                        ok: true,
                        detail: pick(
                            ctx.locale,
                            "官方 MediaWiki API 可达。",
                            "The official MediaWiki API is reachable.",
                        )
                        .to_owned(),
                        checked_at: ctx.clock_now_secs,
                    },
                },
                Err(err) => HealthReport {
                    provider: self.id.clone(),
                    ok: false,
                    detail: err.to_string(),
                    checked_at: ctx.clock_now_secs,
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = ctx;
            HealthReport {
                provider: self.id.clone(),
                ok: false,
                detail: pick(
                    ctx.locale,
                    "当前构建未启用网络功能。",
                    "This build does not have network support enabled.",
                )
                .to_owned(),
                checked_at: 0,
            }
        }
    }
}

fn wikisource_registration(locale: Locale) -> ProviderRegistration {
    ProviderRegistration {
        id: ProviderId::new("wikisource"),
        source_name: wikisource_source_name(locale).to_owned(),
        docs_url: WIKISOURCE_DOCS_URL.into(),
        tos_reviewed_at: "2026-12-18".into(),
        allowed_hosts: vec!["zh.wikisource.org".into()],
        auth: AuthState::Anonymous,
        rate_limit_per_sec: 1,
        burst: 2,
        license: wikisource_license(locale).to_owned(),
        provider: Arc::new(WikisourceProvider::new()),
    }
}

// ───────────────────────────── provider：Project Gutenberg（仅公共领域目录） ─────────────────────────────

/// 唯一允许请求的地址：公共领域机器可读目录（brief §0.1）。
pub const GUTENBERG_CATALOG_URL: &str = "https://www.gutenberg.org/cache/epub/feeds/pg_catalog.csv";
/// 官方文档（离线目录说明）。
pub const GUTENBERG_DOCS_URL: &str = "https://www.gutenberg.org/ebooks/offline_catalogs.html";
const GUTENBERG_LICENSE_ZH: &str = "公共领域（Project Gutenberg 机器可读目录数据）";
const GUTENBERG_LICENSE_EN: &str =
    "Public domain (Project Gutenberg machine-readable catalog data)";
const GUTENBERG_TRADEMARK_ZH: &str =
    "Project Gutenberg 是 Project Gutenberg Literary Archive Foundation 的商标；本应用与其无关联。";
const GUTENBERG_TRADEMARK_EN: &str = "Project Gutenberg is a trademark of the Project Gutenberg Literary Archive Foundation; this app is not affiliated with it.";

fn gutenberg_license(locale: Locale) -> &'static str {
    pick(locale, GUTENBERG_LICENSE_ZH, GUTENBERG_LICENSE_EN)
}

fn gutenberg_trademark(locale: Locale) -> &'static str {
    pick(locale, GUTENBERG_TRADEMARK_ZH, GUTENBERG_TRADEMARK_EN)
}

fn gutenberg_source_name(locale: Locale) -> &'static str {
    pick(
        locale,
        "Project Gutenberg 目录",
        "Project Gutenberg catalog",
    )
}

fn gutenberg_provenance_name(locale: Locale) -> &'static str {
    pick(
        locale,
        "Project Gutenberg 机器可读目录",
        "Project Gutenberg machine-readable catalog",
    )
}

fn gutenberg_unknown_author(locale: Locale) -> &'static str {
    pick(locale, "佚名", "Unknown author")
}
/// 本地缓存文件名。
pub const GUTENBERG_CATALOG_FILE: &str = "gutenberg-pg_catalog.csv";
/// 目录缓存的 provenance 文件名。
pub const GUTENBERG_PROVENANCE_FILE: &str = "gutenberg-pg_catalog.provenance.json";

/// 该地址是否被允许（**只**允许公共领域目录；搜索/OPDS/单书文件一律禁止）。
pub fn gutenberg_url_allowed(url: &str) -> bool {
    url == GUTENBERG_CATALOG_URL
}

/// Project Gutenberg：仅本地缓存的公共领域目录 + 本地检索；下载一律 `ExternalBrowser`。
pub struct GutenbergProvider {
    id: ProviderId,
    #[cfg_attr(not(feature = "network"), allow(dead_code))]
    catalog_url: String,
    /// 生产构造器始终强制「只允许公共领域目录」白名单。
    #[cfg_attr(not(feature = "network"), allow(dead_code))]
    allowlist_enforced: bool,
}

impl Default for GutenbergProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl GutenbergProvider {
    pub fn new() -> Self {
        Self {
            id: ProviderId::new("gutenberg"),
            catalog_url: GUTENBERG_CATALOG_URL.to_owned(),
            allowlist_enforced: true,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_catalog_url(url: &str) -> Self {
        Self {
            id: ProviderId::new("gutenberg"),
            catalog_url: url.to_owned(),
            allowlist_enforced: false,
        }
    }

    fn catalog_path(ctx: &ProviderContext) -> PathBuf {
        ctx.cache_dir.join(GUTENBERG_CATALOG_FILE)
    }

    #[cfg_attr(not(feature = "network"), allow(dead_code))]
    fn provenance_path(ctx: &ProviderContext) -> PathBuf {
        ctx.cache_dir.join(GUTENBERG_PROVENANCE_FILE)
    }

    /// 确保目录已缓存（首次使用时流式下载并登记 provenance）。
    fn ensure_catalog(&self, ctx: &ProviderContext) -> Result<PathBuf, ProviderError> {
        let path = Self::catalog_path(ctx);
        if path.exists() {
            return Ok(path);
        }
        #[cfg(feature = "network")]
        {
            if self.allowlist_enforced && !gutenberg_url_allowed(&self.catalog_url) {
                return Err(ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        "古登堡只允许使用公共领域机器可读目录。",
                        "Only the public-domain machine-readable catalog may be used for Project Gutenberg.",
                    )
                    .to_owned(),
                ));
            }
            let response = netguard::guarded_get(
                &self.catalog_url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Csv, Some("text/csv")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            std::fs::create_dir_all(&ctx.cache_dir).map_err(|err| {
                ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        &format!("无法创建缓存目录：{err}"),
                        &format!("Could not create the cache directory: {err}"),
                    )
                    .to_owned(),
                )
            })?;
            crate::store::atomic_write(&path, &response.body).map_err(|err| {
                ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        &format!("无法写入古登堡目录缓存：{err}"),
                        &format!("Could not write the Project Gutenberg catalog cache: {err}"),
                    )
                    .to_owned(),
                )
            })?;
            let record = ProvenanceRecord {
                source_name: gutenberg_provenance_name(ctx.locale).to_owned(),
                source_url: GUTENBERG_CATALOG_URL.into(),
                fetched_at: rfc3339(ctx.clock_now_secs),
                license: gutenberg_license(ctx.locale).to_owned(),
                sha256: sha256_hex(&response.body),
                trademark_notice: gutenberg_trademark(ctx.locale).to_owned(),
            };
            if let Ok(bytes) = serde_json::to_vec_pretty(&record) {
                let _ = crate::store::atomic_write(&Self::provenance_path(ctx), &bytes);
            }
            Ok(path)
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = ctx;
            Err(ProviderError::Disabled)
        }
    }

    fn rows(&self, ctx: &ProviderContext) -> Result<Vec<CatalogRow>, ProviderError> {
        let path = self.ensure_catalog(ctx)?;
        let text = std::fs::read_to_string(&path).map_err(|err| {
            ProviderError::Invalid(
                pick(
                    ctx.locale,
                    &format!("无法读取古登堡目录缓存：{err}"),
                    &format!("Could not read the Project Gutenberg catalog cache: {err}"),
                )
                .to_owned(),
            )
        })?;
        parse_catalog(&text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CatalogRow {
    id: String,
    issued: String,
    title: String,
    language: String,
    authors: String,
    subjects: String,
    bookshelves: String,
}

impl CatalogRow {
    fn matches(&self, terms: &[String]) -> bool {
        let haystack = format!(
            "{} {} {} {}",
            self.title, self.authors, self.subjects, self.bookshelves
        )
        .to_lowercase();
        terms.iter().all(|term| haystack.contains(term))
    }

    fn summary(&self, provider: &ProviderId, locale: Locale) -> BookSummary {
        BookSummary {
            id: BookId {
                provider: provider.clone(),
                value: self.id.clone(),
            },
            title: self.title.clone(),
            author: if self.authors.is_empty() {
                gutenberg_unknown_author(locale).to_owned()
            } else {
                self.authors.clone()
            },
            year: Some(self.issued.clone()).filter(|value| !value.is_empty()),
            summary: pick(
                locale,
                &format!("主题：{}", self.subjects),
                &format!("Subjects: {}", self.subjects),
            )
            .to_owned(),
            language: self.language.clone(),
            license: Some(gutenberg_license(locale).to_owned()),
            source_name: gutenberg_source_name(locale).to_owned(),
            formats: vec![],
            book_like: None,
        }
    }
}

/// 解析 `pg_catalog.csv`（列：`Text#,Type,Issued,Title,Language,Authors,Subjects,LoCC,Bookshelves`）。
fn parse_catalog(text: &str) -> Result<Vec<CatalogRow>, ProviderError> {
    let table = parse_csv(text);
    let Some(header) = table.first() else {
        return Err(ProviderError::UpstreamChanged);
    };
    let index = |name: &str| -> Option<usize> {
        header
            .iter()
            .position(|cell| cell.trim().eq_ignore_ascii_case(name))
    };
    let (Some(id_idx), Some(title_idx)) = (index("Text#"), index("Title")) else {
        return Err(ProviderError::UpstreamChanged);
    };
    let issued_idx = index("Issued");
    let language_idx = index("Language");
    let authors_idx = index("Authors");
    let subjects_idx = index("Subjects");
    let shelves_idx = index("Bookshelves");
    let cell = |row: &[String], idx: Option<usize>| -> String {
        idx.and_then(|i| row.get(i))
            .map(|value| value.trim().to_owned())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    for row in table.iter().skip(1) {
        let id = cell(row, Some(id_idx));
        if id.is_empty() {
            continue;
        }
        rows.push(CatalogRow {
            id,
            issued: cell(row, issued_idx),
            title: cell(row, Some(title_idx)),
            language: cell(row, language_idx),
            authors: cell(row, authors_idx),
            subjects: cell(row, subjects_idx),
            bookshelves: cell(row, shelves_idx),
        });
    }
    Ok(rows)
}

/// 最小 CSV 解析（支持引号字段、字段内逗号/换行与 `""` 转义）。
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => row.push(std::mem::take(&mut field)),
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' if !in_quotes => {}
            other => field.push(other),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

impl Provider for GutenbergProvider {
    fn id(&self) -> &ProviderId {
        &self.id
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            search: true,
            detail: true,
            download: false,
            auth: AuthState::Anonymous,
            max_page: 100,
            formats: vec![],
            opds_version: None,
        }
    }

    fn search(
        &self,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> Result<SearchPage, ProviderError> {
        let rows = self.rows(ctx)?;
        let terms: Vec<String> = req
            .query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let matched: Vec<&CatalogRow> = rows.iter().filter(|row| row.matches(&terms)).collect();
        let page = req.page.max(1) as usize;
        let start = (page - 1) * PAGE_SIZE;
        let items = matched
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(|row| row.summary(&self.id, ctx.locale))
            .collect();
        Ok(SearchPage {
            provider: self.id.clone(),
            query: req.query.clone(),
            page: page as u32,
            total: Some(matched.len() as u64),
            items,
        })
    }

    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError> {
        let rows = self.rows(ctx)?;
        let row = rows
            .iter()
            .find(|row| row.id == id.value)
            .ok_or(ProviderError::NotFound)?;
        let summary = row.summary(&self.id, ctx.locale);
        let path = Self::catalog_path(ctx);
        let sha256 = recompute_snapshot_sha256(&path).unwrap_or_default();
        Ok(BookDetail {
            description: pick(
                ctx.locale,
                &format!(
                    "主题：{}；书架：{}。该书在古登堡页面提供多种格式，请在浏览器中下载后导入。",
                    row.subjects, row.bookshelves
                ),
                &format!(
                    "Subjects: {}; bookshelves: {}. This book is offered in several formats on its Project Gutenberg page; download it in your browser and import it.",
                    row.subjects, row.bookshelves
                ),
            )
            .to_owned(),
            provenance: ProvenanceRecord {
                source_name: gutenberg_provenance_name(ctx.locale).to_owned(),
                source_url: GUTENBERG_CATALOG_URL.into(),
                fetched_at: rfc3339(ctx.clock_now_secs),
                license: gutenberg_license(ctx.locale).to_owned(),
                sha256,
                trademark_notice: gutenberg_trademark(ctx.locale).to_owned(),
            },
            summary,
            offers: vec![],
        })
    }

    fn resolve_download(
        &self,
        ctx: &ProviderContext,
        req: &DownloadRequest,
    ) -> Result<DownloadResolution, ProviderError> {
        if req.id.value.trim().is_empty() || !req.id.value.chars().all(|c| c.is_ascii_digit()) {
            return Err(ProviderError::Invalid(
                pick(
                    ctx.locale,
                    "古登堡书籍编号无效。",
                    "The Project Gutenberg book id is invalid.",
                )
                .to_owned(),
            ));
        }
        Ok(DownloadResolution::ExternalBrowser {
            url: format!("https://www.gutenberg.org/ebooks/{}", req.id.value),
            reason: pick(
                ctx.locale,
                "Project Gutenberg 的 robots.txt 与 robot_access 政策只允许人类访问与机器可读目录数据，\
本应用不会程序化抓取单书文件。请在浏览器打开该书页面下载 EPUB 后，用「导入」收入书房。",
                "Project Gutenberg's robots.txt and robot_access policy only allow human access plus machine-readable catalog data; \
this app never fetches individual book files programmatically. Open the book page in your browser, download the EPUB, then use \"Import\" to add it to your library.",
            )
            .to_owned(),
        })
    }

    fn health(&self, ctx: &ProviderContext) -> HealthReport {
        let path = Self::catalog_path(ctx);
        let detail = if path.exists() {
            match std::fs::metadata(&path) {
                Ok(meta) => pick(
                    ctx.locale,
                    &format!("本地目录缓存就绪（{} MB）。", meta.len() / (1024 * 1024)),
                    &format!(
                        "The local catalog cache is ready ({} MB).",
                        meta.len() / (1024 * 1024)
                    ),
                )
                .to_owned(),
                Err(err) => pick(
                    ctx.locale,
                    &format!("本地目录缓存不可读：{err}"),
                    &format!("The local catalog cache is unreadable: {err}"),
                )
                .to_owned(),
            }
        } else {
            pick(
                ctx.locale,
                "尚未下载公共领域目录（首次检索时自动获取）。",
                "The public-domain catalog has not been downloaded yet (it is fetched on the first search).",
            )
            .to_owned()
        };
        HealthReport {
            provider: self.id.clone(),
            ok: path.exists(),
            detail,
            checked_at: ctx.clock_now_secs,
        }
    }
}

fn gutenberg_registration(locale: Locale) -> ProviderRegistration {
    ProviderRegistration {
        id: ProviderId::new("gutenberg"),
        source_name: gutenberg_source_name(locale).to_owned(),
        docs_url: GUTENBERG_DOCS_URL.into(),
        tos_reviewed_at: "2026-12-18".into(),
        allowed_hosts: vec!["www.gutenberg.org".into()],
        auth: AuthState::Anonymous,
        rate_limit_per_sec: 1,
        burst: 1,
        license: gutenberg_license(locale).to_owned(),
        provider: Arc::new(GutenbergProvider::new()),
    }
}

// ───────────────────────────── provider：Open Library（仅元数据） ─────────────────────────────

pub const OPENLIBRARY_SEARCH_URL: &str = "https://openlibrary.org/search.json";
pub const OPENLIBRARY_DOCS_URL: &str = "https://openlibrary.org/developers/api";
const OPENLIBRARY_LICENSE_ZH: &str = "书目元数据（Open Library，CC0 / 各自版权声明）";
const OPENLIBRARY_LICENSE_EN: &str =
    "Bibliographic metadata (Open Library, CC0 / respective copyright notices)";
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const OPENLIBRARY_TRADEMARK_ZH: &str =
    "Open Library 是 Internet Archive 的项目；本应用与其无关联。";
#[cfg_attr(not(feature = "network"), allow(dead_code))]
const OPENLIBRARY_TRADEMARK_EN: &str =
    "Open Library is a project of the Internet Archive; this app is not affiliated with it.";

fn openlibrary_license(locale: Locale) -> &'static str {
    pick(locale, OPENLIBRARY_LICENSE_ZH, OPENLIBRARY_LICENSE_EN)
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn openlibrary_trademark(locale: Locale) -> &'static str {
    pick(locale, OPENLIBRARY_TRADEMARK_ZH, OPENLIBRARY_TRADEMARK_EN)
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn openlibrary_untitled(locale: Locale) -> &'static str {
    pick(locale, "未命名条目", "Untitled entry")
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn openlibrary_unknown_author(locale: Locale) -> &'static str {
    pick(locale, "佚名", "Unknown author")
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn openlibrary_summary_note(locale: Locale) -> &'static str {
    pick(
        locale,
        "Open Library 书目元数据（不提供电子书下载）。",
        "Open Library bibliographic metadata (no e-book downloads).",
    )
}

/// Open Library：search/detail；下载返回 `Unavailable`（仅元数据）。
pub struct OpenLibraryProvider {
    id: ProviderId,
    #[cfg_attr(not(feature = "network"), allow(dead_code))]
    base: String,
}

impl Default for OpenLibraryProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl OpenLibraryProvider {
    pub fn new() -> Self {
        Self {
            id: ProviderId::new("openlibrary"),
            base: OPENLIBRARY_SEARCH_URL.to_owned(),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_base(base: &str) -> Self {
        Self {
            id: ProviderId::new("openlibrary"),
            base: base.to_owned(),
        }
    }

    /// 把 `key`（如 `/works/OL45804W`）转成详情地址；只接受规范 key，防止任意路径。
    #[cfg_attr(not(feature = "network"), allow(dead_code))]
    fn key_to_url(&self, key: &str) -> Option<String> {
        let key = key.trim();
        let rest = key
            .strip_prefix("/works/")
            .or_else(|| key.strip_prefix("/books/"))?;
        if rest.is_empty()
            || !rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        {
            return None;
        }
        let origin = self
            .base
            .split("/search.json")
            .next()
            .unwrap_or("https://openlibrary.org");
        Some(format!("{origin}{key}.json"))
    }
}

impl Provider for OpenLibraryProvider {
    fn id(&self) -> &ProviderId {
        &self.id
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            search: true,
            detail: true,
            download: false,
            auth: AuthState::Anonymous,
            max_page: 50,
            formats: vec![],
            opds_version: None,
        }
    }

    fn search(
        &self,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> Result<SearchPage, ProviderError> {
        #[cfg(feature = "network")]
        {
            let query = req.query.trim();
            if query.is_empty() {
                return Err(ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        "请输入要寻找的书名或关键词。",
                        "Please enter a book title or keyword to look for.",
                    )
                    .to_owned(),
                ));
            }
            let page = req.page.max(1);
            let url = format!(
                "{}?q={}&limit={PAGE_SIZE}&page={page}&fields=key,title,author_name,first_publish_year,language",
                self.base,
                encode(query)
            );
            let response = netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            let value: serde_json::Value = serde_json::from_slice(&response.body)
                .map_err(|_| ProviderError::UpstreamChanged)?;
            let docs = value
                .get("docs")
                .and_then(|docs| docs.as_array())
                .ok_or(ProviderError::UpstreamChanged)?;
            let total = value.get("numFound").and_then(|total| total.as_u64());
            let mut items = Vec::new();
            for doc in docs {
                let Some(key) = doc.get("key").and_then(|key| key.as_str()) else {
                    continue;
                };
                if self.key_to_url(key).is_none() {
                    continue;
                }
                items.push(BookSummary {
                    id: BookId {
                        provider: self.id.clone(),
                        value: key.to_owned(),
                    },
                    title: doc
                        .get("title")
                        .and_then(|title| title.as_str())
                        .unwrap_or(openlibrary_untitled(ctx.locale))
                        .to_owned(),
                    author: doc
                        .get("author_name")
                        .and_then(|authors| authors.as_array())
                        .map(|authors| {
                            authors
                                .iter()
                                .filter_map(|author| author.as_str())
                                .collect::<Vec<_>>()
                                .join("、")
                        })
                        .filter(|value| !value.is_empty())
                        .unwrap_or_else(|| openlibrary_unknown_author(ctx.locale).to_owned()),
                    year: doc
                        .get("first_publish_year")
                        .and_then(|year| year.as_i64())
                        .map(|year| year.to_string()),
                    summary: openlibrary_summary_note(ctx.locale).to_owned(),
                    language: doc
                        .get("language")
                        .and_then(|lang| lang.as_array())
                        .and_then(|lang| lang.first())
                        .and_then(|lang| lang.as_str())
                        .unwrap_or("")
                        .to_owned(),
                    license: Some(openlibrary_license(ctx.locale).to_owned()),
                    source_name: "Open Library".into(),
                    formats: vec![],
                    book_like: None,
                });
            }
            Ok(SearchPage {
                provider: self.id.clone(),
                query: req.query.clone(),
                page,
                total,
                items,
            })
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ctx, req);
            Err(ProviderError::Disabled)
        }
    }

    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError> {
        #[cfg(feature = "network")]
        {
            let url = self.key_to_url(&id.value).ok_or_else(|| {
                ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        "Open Library 条目编号无效。",
                        "The Open Library entry key is invalid.",
                    )
                    .to_owned(),
                )
            })?;
            let response = netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            let value: serde_json::Value = serde_json::from_slice(&response.body)
                .map_err(|_| ProviderError::UpstreamChanged)?;
            let title = value
                .get("title")
                .and_then(|title| title.as_str())
                .ok_or(ProviderError::UpstreamChanged)?
                .to_owned();
            let description = value
                .get("description")
                .and_then(|description| {
                    description.as_str().map(str::to_owned).or_else(|| {
                        description
                            .get("value")
                            .and_then(|value| value.as_str())
                            .map(str::to_owned)
                    })
                })
                .unwrap_or_default();
            let summary = BookSummary {
                id: id.clone(),
                title,
                author: openlibrary_unknown_author(ctx.locale).to_owned(),
                year: None,
                summary: description.chars().take(200).collect(),
                language: String::new(),
                license: Some(openlibrary_license(ctx.locale).to_owned()),
                source_name: "Open Library".into(),
                formats: vec![],
                book_like: None,
            };
            Ok(BookDetail {
                summary,
                description,
                provenance: ProvenanceRecord {
                    source_name: "Open Library".into(),
                    source_url: url,
                    fetched_at: rfc3339(ctx.clock_now_secs),
                    license: openlibrary_license(ctx.locale).to_owned(),
                    sha256: sha256_hex(&response.body),
                    trademark_notice: openlibrary_trademark(ctx.locale).to_owned(),
                },
                offers: vec![],
            })
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ctx, id);
            Err(ProviderError::Disabled)
        }
    }

    fn resolve_download(
        &self,
        ctx: &ProviderContext,
        _req: &DownloadRequest,
    ) -> Result<DownloadResolution, ProviderError> {
        Ok(DownloadResolution::Unavailable {
            reason: pick(
                ctx.locale,
                "Open Library 只提供书目元数据，不提供电子书下载。请在浏览器中查看该书页面，\
自行寻找合法的公版或自建书源后再导入。",
                "Open Library only provides bibliographic metadata, not e-book downloads. Open the book page in your browser, \
find a legitimate public-domain or self-hosted source, and import it from there.",
            )
            .to_owned(),
        })
    }

    fn health(&self, ctx: &ProviderContext) -> HealthReport {
        #[cfg(feature = "network")]
        {
            let url = format!("{}?q=glow&limit=1", self.base);
            match netguard::guarded_get(
                &url,
                &ctx.network,
                &ctx.guarded(ExpectKind::Json, Some("application/json")),
            ) {
                Ok(response) => match classify_response(&response, ctx.locale) {
                    Some(err) => HealthReport {
                        provider: self.id.clone(),
                        ok: false,
                        detail: err.to_string(),
                        checked_at: ctx.clock_now_secs,
                    },
                    None => HealthReport {
                        provider: self.id.clone(),
                        ok: true,
                        detail: pick(
                            ctx.locale,
                            "Open Library 检索接口可达（限速 1 次/秒）。",
                            "The Open Library search API is reachable (rate-limited to 1 request/second).",
                        )
                        .to_owned(),
                        checked_at: ctx.clock_now_secs,
                    },
                },
                Err(err) => HealthReport {
                    provider: self.id.clone(),
                    ok: false,
                    detail: err.to_string(),
                    checked_at: ctx.clock_now_secs,
                },
            }
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = ctx;
            HealthReport {
                provider: self.id.clone(),
                ok: false,
                detail: pick(
                    ctx.locale,
                    "当前构建未启用网络功能。",
                    "This build does not have network support enabled.",
                )
                .to_owned(),
                checked_at: 0,
            }
        }
    }
}

fn openlibrary_registration(locale: Locale) -> ProviderRegistration {
    ProviderRegistration {
        id: ProviderId::new("openlibrary"),
        source_name: "Open Library".into(),
        docs_url: OPENLIBRARY_DOCS_URL.into(),
        tos_reviewed_at: "2026-12-18".into(),
        allowed_hosts: vec!["openlibrary.org".into()],
        auth: AuthState::Anonymous,
        rate_limit_per_sec: 1,
        burst: 1,
        license: openlibrary_license(locale).to_owned(),
        provider: Arc::new(OpenLibraryProvider::new()),
    }
}

// ───────────────────────────── provider：用户自建 OPDS ─────────────────────────────

/// 用户自建 Calibre-Web / Komga / Kavita（复用 `opds::parse_feed`；`Ready` 下载）。
pub struct UserOpdsProvider {
    id: ProviderId,
    feeds: Vec<OpdsFeedConfig>,
}

impl UserOpdsProvider {
    pub fn new(feeds: Vec<OpdsFeedConfig>) -> Self {
        Self {
            id: ProviderId::new("user-opds"),
            feeds,
        }
    }

    fn fetch_feed(
        &self,
        ctx: &ProviderContext,
        feed: &OpdsFeedConfig,
    ) -> Result<crate::opds::OpdsFeed, ProviderError> {
        #[cfg(feature = "network")]
        {
            let response = netguard::guarded_get(
                &feed.url,
                &ctx.policy_for(&feed.url),
                &ctx.guarded(ExpectKind::Xml, Some("application/atom+xml")),
            )
            .map_err(netguard_error)?;
            if let Some(err) = classify_response(&response, ctx.locale) {
                return Err(err);
            }
            let text = response.text();
            crate::opds::parse_feed(&text, &feed.url).map_err(|err| {
                ProviderError::Invalid(
                    pick(
                        ctx.locale,
                        &format!("书源「{}」返回的不是有效的 OPDS 1.2 目录：{err}", feed.name),
                        &format!(
                            "Source \"{}\" did not return a valid OPDS 1.2 catalog: {err}",
                            feed.name
                        ),
                    )
                    .to_owned(),
                )
            })
        }
        #[cfg(not(feature = "network"))]
        {
            let _ = (ctx, feed);
            Err(ProviderError::Disabled)
        }
    }

    fn entries(
        &self,
        ctx: &ProviderContext,
    ) -> Result<Vec<(String, crate::opds::OpdsEntry)>, ProviderError> {
        let mut all = Vec::new();
        for feed in &self.feeds {
            let parsed = self.fetch_feed(ctx, feed)?;
            for entry in parsed.entries {
                all.push((feed.name.clone(), entry));
            }
        }
        Ok(all)
    }

    fn summary(
        provider: &ProviderId,
        source_name: &str,
        entry: &crate::opds::OpdsEntry,
        locale: Locale,
    ) -> BookSummary {
        let offer = entry.epub_url.as_ref().map(|url| FormatOffer {
            format: "epub".into(),
            mime: "application/epub+zip".into(),
            size_bytes: None,
            label: "EPUB".into(),
            url_hash: url_hash(url),
        });
        BookSummary {
            id: BookId {
                provider: provider.clone(),
                value: entry.id.clone(),
            },
            title: entry.title.clone(),
            author: entry.author.clone(),
            year: None,
            summary: entry.summary.clone(),
            language: String::new(),
            license: Some(user_opds_license(locale).to_owned()),
            source_name: source_name.to_owned(),
            formats: offer.into_iter().collect(),
            book_like: None,
        }
    }
}

impl Provider for UserOpdsProvider {
    fn id(&self) -> &ProviderId {
        &self.id
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            search: true,
            detail: true,
            download: true,
            auth: AuthState::Basic,
            max_page: 100,
            formats: vec!["epub".into()],
            opds_version: Some("1.2".into()),
        }
    }

    fn search(
        &self,
        ctx: &ProviderContext,
        req: &SearchRequest,
    ) -> Result<SearchPage, ProviderError> {
        if self.feeds.is_empty() {
            return Err(ProviderError::Invalid(
                pick(
                    ctx.locale,
                    "尚未添加自建 OPDS 书源，请先在「找书 → OPDS 书源」里添加。",
                    "No self-hosted OPDS source has been added yet; add one under \"Find books → OPDS sources\".",
                )
                .to_owned(),
            ));
        }
        let terms: Vec<String> = req
            .query
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let matched: Vec<(String, crate::opds::OpdsEntry)> = self
            .entries(ctx)?
            .into_iter()
            .filter(|(_, entry)| {
                if terms.is_empty() {
                    return true;
                }
                let haystack =
                    format!("{} {} {}", entry.title, entry.author, entry.summary).to_lowercase();
                terms.iter().all(|term| haystack.contains(term))
            })
            .collect();
        let page = req.page.max(1) as usize;
        let start = (page - 1) * PAGE_SIZE;
        let items = matched
            .iter()
            .skip(start)
            .take(PAGE_SIZE)
            .map(|(source, entry)| Self::summary(&self.id, source, entry, ctx.locale))
            .collect();
        Ok(SearchPage {
            provider: self.id.clone(),
            query: req.query.clone(),
            page: page as u32,
            total: Some(matched.len() as u64),
            items,
        })
    }

    fn detail(&self, ctx: &ProviderContext, id: &BookId) -> Result<BookDetail, ProviderError> {
        let entries = self.entries(ctx)?;
        let (source, entry) = entries
            .iter()
            .find(|(_, entry)| entry.id == id.value)
            .ok_or(ProviderError::NotFound)?;
        let summary = Self::summary(&self.id, source, entry, ctx.locale);
        let offers = summary.formats.clone();
        Ok(BookDetail {
            description: entry.summary.clone(),
            provenance: ProvenanceRecord {
                source_name: source.clone(),
                source_url: self
                    .feeds
                    .iter()
                    .find(|feed| &feed.name == source)
                    .map(|feed| feed.url.clone())
                    .unwrap_or_default(),
                fetched_at: rfc3339(ctx.clock_now_secs),
                license: user_opds_license(ctx.locale).to_owned(),
                sha256: sha256_hex(entry.id.as_bytes()),
                trademark_notice: user_opds_trademark(ctx.locale).to_owned(),
            },
            summary,
            offers,
        })
    }

    fn resolve_download(
        &self,
        ctx: &ProviderContext,
        req: &DownloadRequest,
    ) -> Result<DownloadResolution, ProviderError> {
        let entries = self.entries(ctx)?;
        let (_, entry) = entries
            .iter()
            .find(|(_, entry)| entry.id == req.id.value)
            .ok_or(ProviderError::NotFound)?;
        let Some(url) = entry.epub_url.clone() else {
            return Ok(DownloadResolution::Unavailable {
                reason: pick(
                    ctx.locale,
                    "该条目没有 EPUB 下载链接（可能是目录节点），请进入子目录后再选择。",
                    "This entry has no EPUB download link (it may be a catalog node); open the sub-catalog and pick a book.",
                )
                .to_owned(),
            });
        };
        let offer = FormatOffer {
            format: "epub".into(),
            mime: "application/epub+zip".into(),
            size_bytes: None,
            label: "EPUB".into(),
            url_hash: url_hash(&url),
        };
        Ok(DownloadResolution::Ready(DownloadTicket {
            offer,
            expires_at: Some(ctx.clock_now_secs.saturating_add(300)),
            expected_mime: "application/epub+zip".into(),
            expected_size: None,
            url,
        }))
    }

    fn health(&self, ctx: &ProviderContext) -> HealthReport {
        if self.feeds.is_empty() {
            return HealthReport {
                provider: self.id.clone(),
                ok: false,
                detail: pick(
                    ctx.locale,
                    "尚未添加自建 OPDS 书源。",
                    "No self-hosted OPDS source has been added yet.",
                )
                .to_owned(),
                checked_at: ctx.clock_now_secs,
            };
        }
        let mut details = Vec::new();
        let mut ok = true;
        for feed in &self.feeds {
            match self.fetch_feed(ctx, feed) {
                Ok(parsed) => details.push(
                    pick(
                        ctx.locale,
                        &format!("{}：{} 条", feed.name, parsed.entries.len()),
                        &format!("{}: {} entries", feed.name, parsed.entries.len()),
                    )
                    .to_owned(),
                ),
                Err(err) => {
                    ok = false;
                    details.push(
                        pick(
                            ctx.locale,
                            &format!("{}：{}", feed.name, err),
                            &format!("{}: {}", feed.name, err),
                        )
                        .to_owned(),
                    );
                }
            }
        }
        HealthReport {
            provider: self.id.clone(),
            ok,
            detail: details.join("；"),
            checked_at: ctx.clock_now_secs,
        }
    }
}

fn user_opds_license(locale: Locale) -> &'static str {
    pick(
        locale,
        "用户自建书源（由该服务器自行声明）",
        "Self-hosted source (as declared by that server)",
    )
}

fn user_opds_trademark(locale: Locale) -> &'static str {
    pick(
        locale,
        "该书源由用户自行搭建，本应用与其无关联。",
        "This source is self-hosted by the user; this app is not affiliated with it.",
    )
}

/// 规范化主机名：去空白、转 ASCII 小写、去掉 DNS 根区尾点
/// （`zh.wikisource.org.` 与 `zh.wikisource.org` 等价）；空串返回 `None`。
fn normalize_host(host: &str) -> Option<String> {
    let host = host.trim().to_ascii_lowercase();
    let host = host.trim_end_matches('.');
    (!host.is_empty()).then_some(host.to_owned())
}

/// 内置官方在线 provider 的 allowlist 主机（直接取自官方 registration，规范化、去重、排序）。
///
/// 这些主机永远不得被用户自建书源路径放宽，也不得进入 `user-opds` 的 `allowed_hosts`。
fn official_provider_hosts() -> &'static [String] {
    static HOSTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    HOSTS.get_or_init(|| {
        let mut hosts = std::collections::BTreeSet::new();
        for registration in [
            wikisource_registration(Locale::ZhCn),
            gutenberg_registration(Locale::ZhCn),
            openlibrary_registration(Locale::ZhCn),
        ] {
            for host in registration.allowed_hosts {
                if let Some(host) = normalize_host(&host) {
                    hosts.insert(host);
                }
            }
        }
        hosts.into_iter().collect()
    })
}

fn is_official_provider_host(host: &str) -> bool {
    normalize_host(host).is_some_and(|host| official_provider_hosts().contains(&host))
}

/// 用户自建书源可被放宽的主机名单：目录 URL 主机 ∪ 显式登记的额外下载主机，
/// 但始终排除内置官方在线 provider 的主机（大小写/空白/尾点/重复形式都先规范化再过滤）。
///
/// 主机去空白、转小写、去尾点、去重并按字典序排序。同一份名单同时用于 `user-opds` 的
/// `allowed_hosts` 白名单与 [`ProviderContext::policy_for`] 的 `UserFeed` 放宽，
/// 避免「白名单放行但出网策略仍按 Production 拒绝」的漂移。
pub fn user_feed_hosts_from_feeds(feeds: &[OpdsFeedConfig]) -> Vec<String> {
    let mut hosts: std::collections::BTreeSet<String> = feeds
        .iter()
        .filter_map(|feed| netguard::parse_remote_url(&feed.url).ok())
        .filter_map(|url: RemoteUrl| normalize_host(&url.host))
        .filter(|host| !is_official_provider_host(host))
        .collect();
    for feed in feeds {
        for host in &feed.extra_download_hosts {
            if let Some(host) = normalize_host(host)
                && !is_official_provider_host(&host)
            {
                hosts.insert(host);
            }
        }
    }
    hosts.into_iter().collect()
}

fn user_opds_registration(feeds: Vec<OpdsFeedConfig>, locale: Locale) -> ProviderRegistration {
    // 目录主机 ∪ 用户额外登记的下载主机（去重、小写、排序）。
    let allowed_hosts = user_feed_hosts_from_feeds(&feeds);
    ProviderRegistration {
        id: ProviderId::new("user-opds"),
        source_name: pick(locale, "自建 OPDS 书源", "Self-hosted OPDS source").to_owned(),
        docs_url: "https://opds-spec.org/opds-1.2".into(),
        tos_reviewed_at: "2026-12-18".into(),
        allowed_hosts,
        auth: AuthState::Basic,
        rate_limit_per_sec: 4,
        burst: 4,
        license: user_opds_license(locale).to_owned(),
        provider: Arc::new(UserOpdsProvider::new(feeds)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netguard::stub::{self, StubResponse, StubServer};

    fn ctx(dir: &Path, now: u64) -> ProviderContext {
        ProviderContext::new(dir, NetworkPolicy::DevLoopback, now)
    }

    #[test]
    fn user_feed_hosts_from_feeds_normalizes_and_includes_extra_download_hosts() {
        let feeds = vec![
            OpdsFeedConfig {
                id: "feed-1".into(),
                name: "自建书库".into(),
                url: " HTTP://Books.Local:8080/opds ".into(),
                acknowledged: true,
                extra_download_hosts: vec![
                    " CDN.Example.COM ".into(),
                    "   ".into(),
                    "cdn.example.com".into(),
                ],
            },
            OpdsFeedConfig {
                id: "feed-2".into(),
                name: "另一书源".into(),
                url: "https://nas.example.org/opds".into(),
                acknowledged: true,
                extra_download_hosts: vec!["BOOKS.local".into(), "192.168.1.20".into()],
            },
            OpdsFeedConfig {
                id: "feed-3".into(),
                name: "无效地址".into(),
                url: "not a url".into(),
                acknowledged: true,
                extra_download_hosts: vec!["127.0.0.1".into()],
            },
        ];
        assert_eq!(
            user_feed_hosts_from_feeds(&feeds),
            vec![
                "127.0.0.1",
                "192.168.1.20",
                "books.local",
                "cdn.example.com",
                "nas.example.org",
            ]
        );
        assert!(user_feed_hosts_from_feeds(&[]).is_empty());
        // 白名单登记与出网策略使用同一份主机名单。
        assert_eq!(
            user_opds_registration(feeds.clone(), Locale::ZhCn).allowed_hosts,
            user_feed_hosts_from_feeds(&feeds)
        );
    }

    #[test]
    fn user_feed_hosts_only_relax_the_acknowledged_self_hosted_source() {
        let dir = tempfile::tempdir().unwrap();
        let feeds = vec![OpdsFeedConfig {
            id: "feed-1".into(),
            name: "自建书库".into(),
            url: "http://books.local:8080/opds".into(),
            acknowledged: true,
            extra_download_hosts: vec![" CDN.Example.COM ".into()],
        }];
        let production = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0)
            .with_user_feed_hosts(user_feed_hosts_from_feeds(&feeds));
        // 已确认的自建目录主机与其显式登记的额外下载主机：放宽为 UserFeed（仅这一台主机）。
        for (url, expected_host) in [
            ("http://books.local:8080/opds", "books.local"),
            ("http://cdn.example.com/books/a.epub", "cdn.example.com"),
        ] {
            match production.policy_for(url) {
                NetworkPolicy::UserFeed { allowed_host } => {
                    assert_eq!(allowed_host, expected_host)
                }
                other => panic!("{url} 应为 UserFeed，实际 {other:?}"),
            }
        }
        // 官方在线 provider 主机、未登记的额外主机、其它内网主机仍然是 Production。
        for url in [
            "https://www.gutenberg.org/x",
            "http://www.gutenberg.org/x",
            "http://zh.wikisource.org/w/api.php",
            "http://unregistered.example.com/a.epub",
            "http://127.0.0.1:9/opds",
            "http://192.168.1.11:8080/opds",
        ] {
            assert_eq!(
                production.policy_for(url),
                NetworkPolicy::Production,
                "{url}"
            );
        }
        // dev 回环上下文不受影响。
        assert_eq!(
            ctx(dir.path(), 0).policy_for("http://127.0.0.1:1/x"),
            NetworkPolicy::DevLoopback
        );
        assert_eq!(
            ctx(dir.path(), 0).policy_for("http://books.local:8080/opds"),
            NetworkPolicy::DevLoopback
        );
    }

    #[test]
    fn official_provider_hosts_come_from_builtin_registrations() {
        let mut expected: Vec<String> = ProviderRegistry::with_builtin()
            .registrations()
            .iter()
            .flat_map(|registration| registration.allowed_hosts.iter().cloned())
            .map(|host| host.trim().to_ascii_lowercase())
            .collect();
        expected.sort();
        expected.dedup();
        assert_eq!(official_provider_hosts(), expected.as_slice());
        assert_eq!(
            official_provider_hosts()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["openlibrary.org", "www.gutenberg.org", "zh.wikisource.org"]
        );
        for official in ["zh.wikisource.org", "www.gutenberg.org", "openlibrary.org"] {
            assert!(is_official_provider_host(official), "{official}");
            assert!(
                is_official_provider_host(&format!("  {}  ", official.to_ascii_uppercase())),
                "大小写/空白形式也必须识别：{official}"
            );
            for variant in [
                format!("{official}."),
                format!("  {}.  ", official.to_ascii_uppercase()),
                format!("{official}.."),
            ] {
                assert!(
                    is_official_provider_host(&variant),
                    "尾点 FQDN 形式也必须识别：{variant}"
                );
            }
        }
        assert_eq!(
            normalize_host("  ZH.WikiSource.org.  ").as_deref(),
            Some("zh.wikisource.org")
        );
        assert_eq!(normalize_host("  ...  "), None);
        for other in [
            "",
            "books.local",
            "192.168.1.20",
            "127.0.0.1",
            "wikisource.org",
        ] {
            assert!(!is_official_provider_host(other), "{other}");
        }
    }

    #[test]
    fn user_feed_hosts_from_feeds_excludes_official_hosts_in_all_forms() {
        let official_only = vec![
            OpdsFeedConfig {
                id: "official-feed".into(),
                name: "官方目录地址".into(),
                url: " HTTPS://ZH.WikiSource.org:443/w/api.php ".into(),
                acknowledged: true,
                extra_download_hosts: vec![
                    " WWW.GUTENBERG.ORG ".into(),
                    "www.gutenberg.org".into(),
                    "OpenLibrary.org".into(),
                    "  openlibrary.org  ".into(),
                    "   ".into(),
                ],
            },
            OpdsFeedConfig {
                id: "official-gutenberg".into(),
                name: "Gutenberg".into(),
                url: "https://www.gutenberg.org/catalog/1".into(),
                acknowledged: true,
                extra_download_hosts: vec!["zh.wikisource.org".into()],
            },
            OpdsFeedConfig {
                id: "official-trailing-dot".into(),
                name: "尾点官方地址".into(),
                url: " HTTPS://ZH.WIKISOURCE.ORG.:443/w/api.php ".into(),
                acknowledged: true,
                extra_download_hosts: vec![
                    " WWW.GUTENBERG.ORG. ".into(),
                    "www.gutenberg.org.".into(),
                    "OpenLibrary.org.".into(),
                    "  openlibrary.org.  ".into(),
                ],
            },
        ];
        assert!(user_feed_hosts_from_feeds(&official_only).is_empty());
        assert!(
            user_opds_registration(official_only.clone(), Locale::ZhCn)
                .allowed_hosts
                .is_empty()
        );
        // 只有官方主机的书源配置不会触发空的 allowlist 登记（也不得 panic）。
        let official_only_registry = ProviderRegistry::with_user_opds_feeds(official_only.clone());
        assert!(
            official_only_registry
                .get(&ProviderId::new("user-opds"))
                .is_none()
        );
        assert_eq!(official_only_registry.registrations().len(), 3);

        let mut mixed = official_only;
        mixed.push(OpdsFeedConfig {
            id: "self-hosted".into(),
            name: "自建".into(),
            url: " HTTP://Books.Local:8080/opds ".into(),
            acknowledged: true,
            extra_download_hosts: vec![
                " LOCALHOST ".into(),
                "127.0.0.1".into(),
                "www.gutenberg.org.".into(),
                "OpenLibrary.org.".into(),
                "192.168.1.20".into(),
            ],
        });
        assert_eq!(
            user_feed_hosts_from_feeds(&mixed),
            vec!["127.0.0.1", "192.168.1.20", "books.local", "localhost"]
        );
        assert_eq!(
            user_opds_registration(mixed.clone(), Locale::ZhCn).allowed_hosts,
            user_feed_hosts_from_feeds(&mixed)
        );
    }

    #[test]
    fn policy_for_keeps_official_hosts_on_production_even_when_registered_by_user() {
        let dir = tempfile::tempdir().unwrap();
        let feeds = vec![
            OpdsFeedConfig {
                id: "feed-official".into(),
                name: "官方地址".into(),
                url: "https://zh.wikisource.org/w/api.php".into(),
                acknowledged: true,
                extra_download_hosts: vec![
                    " WWW.GUTENBERG.ORG ".into(),
                    "OpenLibrary.org".into(),
                    "www.gutenberg.org".into(),
                ],
            },
            OpdsFeedConfig {
                id: "feed-official-2".into(),
                name: "Gutenberg".into(),
                url: "HTTPS://WWW.GUTENBERG.ORG/catalog/1".into(),
                acknowledged: true,
                extra_download_hosts: vec!["zh.wikisource.org".into(), "openlibrary.org".into()],
            },
            OpdsFeedConfig {
                id: "feed-official-dot".into(),
                name: "尾点官方地址".into(),
                url: " HTTPS://OPENLIBRARY.ORG.:443/search.json ".into(),
                acknowledged: true,
                extra_download_hosts: vec![
                    " WWW.GUTENBERG.ORG. ".into(),
                    " ZH.WIKISOURCE.ORG. ".into(),
                    "openlibrary.org.".into(),
                ],
            },
        ];
        let derived = user_feed_hosts_from_feeds(&feeds);
        assert!(
            derived.is_empty(),
            "官方主机不得被推导为放宽主机：{derived:?}"
        );
        let production = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0)
            .with_user_feed_hosts(derived)
            // 即便调用方显式把官方主机塞进 user_feed_hosts，也不得放宽。
            .with_user_feed_hosts([
                " ZH.WIKISOURCE.ORG ",
                "www.gutenberg.org",
                "OpenLibrary.org",
                "www.gutenberg.org",
                " ZH.WIKISOURCE.ORG. ",
                "www.gutenberg.org.",
                "OpenLibrary.org.",
            ]);
        assert!(production.user_feed_hosts.is_empty());
        for url in [
            "https://zh.wikisource.org/w/api.php",
            "http://zh.wikisource.org/w/api.php",
            "https://ZH.WIKISOURCE.ORG/w/api.php",
            "https://www.gutenberg.org/catalog/1",
            "http://www.gutenberg.org/catalog/1",
            "https://openlibrary.org/search.json",
            "http://openlibrary.org/search.json",
            "https://zh.wikisource.org./w/api.php",
            "http://zh.wikisource.org./w/api.php",
            " https://WWW.GUTENBERG.ORG./catalog/1 ",
            "http://www.gutenberg.org./catalog/1",
            "https://openlibrary.org./search.json",
            "http://openlibrary.org./search.json",
            "https://ZH.WIKISOURCE.ORG.:443/w/api.php",
        ] {
            assert_eq!(
                production.policy_for(url),
                NetworkPolicy::Production,
                "{url}"
            );
        }
        // 直接写公共字段也不能绕过。
        let mut tampered = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0);
        tampered.user_feed_hosts = vec![
            "www.gutenberg.org.".into(),
            "zh.wikisource.org.".into(),
            "openlibrary.org.".into(),
            "www.gutenberg.org".into(),
            "zh.wikisource.org".into(),
        ];
        assert_eq!(
            tampered.policy_for("https://www.gutenberg.org./catalog/1"),
            NetworkPolicy::Production
        );
        assert_eq!(
            tampered.policy_for("http://zh.wikisource.org./w/api.php"),
            NetworkPolicy::Production
        );
        assert_eq!(
            tampered.policy_for("https://openlibrary.org./search.json"),
            NetworkPolicy::Production
        );
        assert_eq!(
            tampered.policy_for("https://www.gutenberg.org/catalog/1"),
            NetworkPolicy::Production
        );
        assert_eq!(
            tampered.policy_for("http://zh.wikisource.org/w/api.php"),
            NetworkPolicy::Production
        );
        // 官方 provider 自身登记仍然保留官方主机，官方下载流程可用。
        let builtin = ProviderRegistry::with_builtin();
        for (id, host) in [
            ("wikisource", "zh.wikisource.org"),
            ("gutenberg", "www.gutenberg.org"),
            ("openlibrary", "openlibrary.org"),
        ] {
            let registration = builtin.get(&ProviderId::new(id)).unwrap();
            assert!(
                registration.allowed_hosts.iter().any(|h| h == host),
                "{id} registration 应保留官方主机 {host}"
            );
        }
    }

    #[test]
    fn user_feed_relaxation_keeps_custom_lan_loopback_and_dev_loopback_hosts() {
        let dir = tempfile::tempdir().unwrap();
        let feeds = vec![OpdsFeedConfig {
            id: "lan".into(),
            name: "家庭书库".into(),
            url: "http://192.168.1.20:8080/opds".into(),
            acknowledged: true,
            extra_download_hosts: vec![
                " BOOKS.local ".into(),
                "127.0.0.1".into(),
                "localhost".into(),
                "cdn.example.com".into(),
            ],
        }];
        let production = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0)
            .with_user_feed_hosts(user_feed_hosts_from_feeds(&feeds));
        for (url, expected_host) in [
            ("http://192.168.1.20:8080/opds", "192.168.1.20"),
            ("https://books.local/opds", "books.local"),
            ("http://127.0.0.1:9/x.epub", "127.0.0.1"),
            ("http://localhost:9/x.epub", "localhost"),
            ("https://cdn.example.com/a.epub", "cdn.example.com"),
        ] {
            assert_eq!(
                production.policy_for(url),
                NetworkPolicy::UserFeed {
                    allowed_host: expected_host.into()
                },
                "{url}"
            );
        }
        let dev = ProviderContext::new(dir.path(), NetworkPolicy::DevLoopback, 0);
        for url in [
            "http://127.0.0.1:1/x",
            "http://localhost:1/x",
            "http://books.local:8080/opds",
            "http://192.168.1.20:8080/opds",
        ] {
            assert_eq!(dev.policy_for(url), NetworkPolicy::DevLoopback, "{url}");
        }
    }

    #[test]
    fn trailing_dot_custom_hosts_still_relax_after_canonicalization() {
        let dir = tempfile::tempdir().unwrap();
        let feeds = vec![OpdsFeedConfig {
            id: "dot-custom".into(),
            name: "尾点自建".into(),
            url: "http://books.local.:8080/opds".into(),
            acknowledged: true,
            extra_download_hosts: vec![" CDN.Example.COM. ".into(), "127.0.0.1.".into()],
        }];
        let derived = user_feed_hosts_from_feeds(&feeds);
        assert_eq!(derived, vec!["127.0.0.1", "books.local", "cdn.example.com"]);
        let production = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0)
            .with_user_feed_hosts(derived);
        // 保留 URL 自身尾点形式给 netguard 的逐字主机钉住校验；非尾点形式同样匹配。
        assert_eq!(
            production.policy_for("http://books.local.:8080/opds"),
            NetworkPolicy::UserFeed {
                allowed_host: "books.local.".into()
            }
        );
        assert_eq!(
            production.policy_for("http://books.local:8080/opds"),
            NetworkPolicy::UserFeed {
                allowed_host: "books.local".into()
            }
        );
        assert_eq!(
            production.policy_for("https://cdn.example.com./a.epub"),
            NetworkPolicy::UserFeed {
                allowed_host: "cdn.example.com.".into()
            }
        );
        assert_eq!(
            production.policy_for("http://127.0.0.1.:9/x.epub"),
            NetworkPolicy::UserFeed {
                allowed_host: "127.0.0.1.".into()
            }
        );
    }

    fn test_registration(
        provider: Arc<dyn Provider>,
        rate_limit_per_sec: u32,
        burst: u32,
    ) -> ProviderRegistration {
        ProviderRegistration {
            id: provider.id().clone(),
            source_name: "测试书源".into(),
            docs_url: "https://example.com/docs".into(),
            tos_reviewed_at: "2026-12-18".into(),
            allowed_hosts: vec!["127.0.0.1".into(), "example.com".into()],
            auth: AuthState::Anonymous,
            rate_limit_per_sec,
            burst,
            license: "测试许可".into(),
            provider,
        }
    }

    /// 回环 stub 计数的 provider：每次调用把计数 +1。
    struct CountingProvider {
        id: ProviderId,
        calls: Arc<Mutex<usize>>,
        fail: bool,
    }

    impl Provider for CountingProvider {
        fn id(&self) -> &ProviderId {
            &self.id
        }

        fn capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities {
                search: true,
                detail: true,
                download: true,
                auth: AuthState::Anonymous,
                max_page: 1,
                formats: vec![],
                opds_version: None,
            }
        }

        fn search(
            &self,
            _ctx: &ProviderContext,
            req: &SearchRequest,
        ) -> Result<SearchPage, ProviderError> {
            *self.calls.lock().unwrap() += 1;
            if self.fail {
                return Err(ProviderError::Network("上游失败".into()));
            }
            Ok(SearchPage {
                provider: self.id.clone(),
                query: req.query.clone(),
                page: req.page,
                total: Some(1),
                items: vec![],
            })
        }

        fn detail(
            &self,
            _ctx: &ProviderContext,
            _id: &BookId,
        ) -> Result<BookDetail, ProviderError> {
            *self.calls.lock().unwrap() += 1;
            Err(ProviderError::NotFound)
        }

        fn resolve_download(
            &self,
            _ctx: &ProviderContext,
            _req: &DownloadRequest,
        ) -> Result<DownloadResolution, ProviderError> {
            *self.calls.lock().unwrap() += 1;
            Ok(DownloadResolution::AuthRequired)
        }

        fn health(&self, ctx: &ProviderContext) -> HealthReport {
            HealthReport {
                provider: self.id.clone(),
                ok: true,
                detail: "ok".into(),
                checked_at: ctx.clock_now_secs,
            }
        }
    }

    #[test]
    fn gate_is_disabled_unless_hardening_and_design_version_both_match() {
        assert_eq!(online_gate_for(true, "2.4"), OnlineGate::Enabled);
        let hardening_missing = online_gate_for(false, "2.4");
        assert_eq!(hardening_missing, OnlineGate::DisabledHardening);
        assert!(!matches!(hardening_missing, OnlineGate::Enabled));
        assert!(hardening_missing.message_zh().contains("在线找书尚未启用"));
        let design_missing = online_gate_for(true, "2.3");
        assert_eq!(design_missing, OnlineGate::DisabledDesignVersion);
        assert!(!matches!(design_missing, OnlineGate::Enabled));
        assert!(design_missing.message_zh().contains("v2.4"));
        assert_eq!(online_gate(), OnlineGate::Enabled);
        assert!(online_enabled());
        assert!(ONLINE_DISABLED_MESSAGE_ZH.contains("在线找书尚未启用"));
        assert!(!ONLINE_DISABLED_MESSAGE_ZH.contains("即将上线"));
        assert!(!ONLINE_DISABLED_MESSAGE_ZH.contains("敬请期待"));
    }

    #[test]
    fn design_ssot_version_matches_design_md_first_line() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../DESIGN.md");
        let text = std::fs::read_to_string(&path).expect("读取 DESIGN.md 失败");
        let first_line = text.lines().next().expect("DESIGN.md 为空");
        assert!(
            first_line.ends_with(&format!("v{DESIGN_SSOT_VERSION}")),
            "DESIGN.md 首行必须以 v{DESIGN_SSOT_VERSION} 结尾，实际：{first_line}"
        );
    }

    #[test]
    fn registry_rejects_incomplete_or_duplicate_registrations() {
        let mut registry = ProviderRegistry::new();
        let provider = Arc::new(CountingProvider {
            id: ProviderId::new("t"),
            calls: Arc::new(Mutex::new(0)),
            fail: false,
        });
        let mut incomplete = test_registration(provider.clone(), 1, 1);
        incomplete.docs_url = "  ".into();
        let err = registry.register(incomplete).unwrap_err();
        assert!(err.to_string().contains("官方文档 URL"));

        let complete = test_registration(provider.clone(), 1, 1);
        registry.register(complete.clone()).unwrap();
        assert!(registry.is_registered(&ProviderId::new("t")));
        assert!(registry.register(complete).is_err());
        assert!(!registry.is_registered(&ProviderId::new("unknown")));
    }

    #[test]
    fn unregistered_provider_cannot_be_used() {
        let dir = tempfile::tempdir().unwrap();
        let registry = ProviderRegistry::with_builtin();
        // 任何未登记的来源（包括被合规审查明确排除的镜像站）都不可用。
        let err = detail(
            &registry,
            &ctx(dir.path(), 1_000),
            &BookId {
                provider: ProviderId::new("unregistered-mirror"),
                value: "1".into(),
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("未登记"));
    }

    #[test]
    fn global_concurrency_limit_rejects_when_saturated() {
        let gate = Arc::new(GlobalGate::new(2));
        let first = gate.try_acquire().expect("第 1 个许可");
        let second = gate.try_acquire().expect("第 2 个许可");
        assert!(gate.try_acquire().is_none(), "超过并发上限必须拒绝");
        drop(first);
        assert!(gate.try_acquire().is_some(), "释放后应重新可用");
        drop(second);
    }

    #[test]
    fn token_bucket_limits_requests_per_provider() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Arc::new(Mutex::new(0));
        let provider = Arc::new(CountingProvider {
            id: ProviderId::new("t"),
            calls: Arc::clone(&calls),
            fail: false,
        });
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(provider, 1, 2))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        // 每次用不同查询，避免命中短期缓存（缓存命中不消耗令牌）。
        for query in ["书一", "书二"] {
            let outcomes = search_all(&registry, &ctx, &SearchRequest::new(query)).unwrap();
            assert!(outcomes[0].error.is_none());
        }
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("书三")).unwrap();
        assert!(matches!(
            outcomes[0].error,
            Some(ProviderError::RateLimited { .. })
        ));
        assert_eq!(*calls.lock().unwrap(), 2, "被限速的请求不得发出");
        // 1 秒后补充一个令牌。
        let later = self::ctx(dir.path(), 1_001);
        let outcomes = search_all(&registry, &later, &SearchRequest::new("书四")).unwrap();
        assert!(outcomes[0].error.is_none());
        assert_eq!(*calls.lock().unwrap(), 3);
    }

    #[test]
    fn circuit_breaker_opens_after_consecutive_failures() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Arc::new(Mutex::new(0));
        let provider = Arc::new(CountingProvider {
            id: ProviderId::new("t"),
            calls: Arc::clone(&calls),
            fail: true,
        });
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(provider, 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        for _ in 0..CIRCUIT_BREAKER_THRESHOLD {
            let outcomes = search_all(&registry, &ctx, &SearchRequest::new("书")).unwrap();
            assert!(outcomes[0].error.is_some());
        }
        assert_eq!(*calls.lock().unwrap(), CIRCUIT_BREAKER_THRESHOLD as usize);
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("书")).unwrap();
        match &outcomes[0].error {
            Some(ProviderError::Network(message)) => assert!(message.contains("熔断")),
            other => panic!("熔断后应返回中文网络错误，实际：{other:?}"),
        }
        assert_eq!(
            *calls.lock().unwrap(),
            CIRCUIT_BREAKER_THRESHOLD as usize,
            "熔断期间不得再发请求"
        );
        // 冷却后进入半开并恢复。
        let cooled = self::ctx(dir.path(), 1_000 + CIRCUIT_BREAKER_COOLDOWN_SECS);
        let outcomes = search_all(&registry, &cooled, &SearchRequest::new("书")).unwrap();
        assert!(outcomes[0].error.is_some());
        assert_eq!(
            *calls.lock().unwrap(),
            CIRCUIT_BREAKER_THRESHOLD as usize + 1
        );
    }

    #[test]
    fn search_results_are_cached_with_ttl() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Arc::new(Mutex::new(0));
        let provider = Arc::new(CountingProvider {
            id: ProviderId::new("t"),
            calls: Arc::clone(&calls),
            fail: false,
        });
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(provider, 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        search_all(&registry, &ctx, &SearchRequest::new("书")).unwrap();
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("书")).unwrap();
        assert!(outcomes[0].cached);
        assert_eq!(*calls.lock().unwrap(), 1);
        let expired = self::ctx(dir.path(), 1_000 + SEARCH_CACHE_TTL_SECS);
        search_all(&registry, &expired, &SearchRequest::new("书")).unwrap();
        assert_eq!(*calls.lock().unwrap(), 2);
    }

    #[test]
    fn rate_limited_response_respects_retry_after_without_retrying() {
        let dir = tempfile::tempdir().unwrap();
        let server = StubServer::start(vec![(
            "/w/api.php".into(),
            StubResponse::status(429, "application/json", b"{}".to_vec())
                .with_header("Retry-After", "2"),
        )]);
        let provider = WikisourceProvider::with_base(&server.url("/w/api.php"));
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(Arc::new(provider), 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("论语")).unwrap();
        match &outcomes[0].error {
            Some(ProviderError::RateLimited { retry_after_secs }) => {
                assert!(*retry_after_secs >= 2)
            }
            other => panic!("应返回 RateLimited，实际：{other:?}"),
        }
        assert_eq!(server.total(), 1, "429 不得自动重试");
        // 冷却期内再次调用：直接退避，不发请求。
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("论语")).unwrap();
        assert!(matches!(
            outcomes[0].error,
            Some(ProviderError::RateLimited { .. })
        ));
        assert_eq!(server.total(), 1);
    }

    #[test]
    fn challenge_response_maps_to_human_verification_without_retry() {
        let dir = tempfile::tempdir().unwrap();
        let server = StubServer::start(vec![(
            "/w/api.php".into(),
            StubResponse::status(
                403,
                "text/html",
                b"<html><body>Checking your browser before accessing</body></html>".to_vec(),
            ),
        )]);
        let provider = WikisourceProvider::with_base(&server.url("/w/api.php"));
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(Arc::new(provider), 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("论语")).unwrap();
        assert_eq!(
            outcomes[0].error,
            Some(ProviderError::HumanVerificationRequired)
        );
        assert_eq!(server.total(), 1, "人工验证不得重试");
    }

    #[test]
    fn wikisource_search_detail_and_ready_download_produce_local_epub() {
        let dir = tempfile::tempdir().unwrap();
        // `size` ≥ 2000：按「像书」判定，摘要不加「可能非书籍条目」标记（降噪规则见 item 8）。
        let search_json = r#"{"query":{"searchinfo":{"totalhits":1},"search":[{"pageid":42,"title":"论语","snippet":"<span>儒家经典</span>","size":4200}]}}"#;
        let detail_json = r#"{"query":{"pages":[{"pageid":42,"title":"论语","extract":"子曰：学而时习之。","fullurl":"https://zh.wikisource.org/wiki/論語"}]}}"#;
        let parse_json = r#"{"parse":{"title":"论语","pageid":42,"text":"<div class=\"mw-parser-output\"><p>子曰：学而时习之，不亦说乎。</p><p>有朋自远方来，不亦乐乎。</p></div>"}}"#;
        let server = StubServer::start(vec![
            (
                "/w/api.php".into(),
                StubResponse::ok("application/json", search_json.as_bytes().to_vec())
                    .with_query("list=search"),
            ),
            (
                "/w/api.php".into(),
                StubResponse::ok("application/json", detail_json.as_bytes().to_vec())
                    .with_query("prop=info"),
            ),
            (
                "/w/api.php".into(),
                StubResponse::ok("application/json", parse_json.as_bytes().to_vec())
                    .with_query("action=parse"),
            ),
        ]);
        let provider = Arc::new(WikisourceProvider::with_base(&server.url("/w/api.php")));
        let id = provider.id().clone();
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(provider, 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);

        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("论语")).unwrap();
        let page = outcomes[0]
            .page
            .as_ref()
            .unwrap_or_else(|| panic!("应有搜索结果，实际：{:?}", outcomes[0].error));
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].title, "论语");
        assert_eq!(page.items[0].summary, "儒家经典");
        assert_eq!(page.items[0].id.value, "42");
        assert_eq!(page.items[0].book_like, Some(true), "检索命中暴露核心分类");

        let book_id = BookId {
            provider: id.clone(),
            value: "42".into(),
        };
        let detail = detail(&registry, &ctx, &book_id).unwrap();
        assert_eq!(detail.summary.title, "论语");
        assert_eq!(detail.summary.book_like, None, "详情不重复提供检索分类");
        assert!(detail.provenance.license.contains("CC BY-SA 4.0"));
        assert!(!detail.provenance.sha256.is_empty());
        assert!(detail.provenance.trademark_notice.contains("Wikimedia"));

        let resolution = resolve_download(
            &registry,
            &ctx,
            &DownloadRequest {
                id: book_id,
                format: None,
            },
        )
        .unwrap();
        let DownloadResolution::Ready(ticket) = resolution else {
            panic!("维基文库应返回 Ready");
        };
        assert!(ticket.expires_at.is_some());
        assert_eq!(ticket.expected_mime, "application/json");
        // 票据 URL 不得出现在 Debug 输出里。
        let debug = format!("{ticket:?}");
        assert!(!debug.contains("api.php"));
        assert!(debug.contains("redacted"));

        let bytes = fetch_ready_ticket(&ctx, &ticket).unwrap();
        netguard::verify_epub_bytes(&bytes).unwrap();
        let normalized = crate::library::normalize_epub(&bytes).unwrap();
        assert_eq!(normalized.title, "论语");
    }

    #[test]
    fn expired_ticket_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = ctx(dir.path(), 2_000);
        let ticket = DownloadTicket {
            offer: FormatOffer {
                format: "epub".into(),
                mime: "application/epub+zip".into(),
                size_bytes: None,
                label: "EPUB".into(),
                url_hash: "hash".into(),
            },
            expires_at: Some(1_000),
            expected_mime: "application/epub+zip".into(),
            expected_size: None,
            url: "https://example.com/book.epub".into(),
        };
        assert_eq!(
            fetch_ready_ticket(&ctx, &ticket).unwrap_err(),
            ProviderError::LinkExpired
        );
    }

    #[test]
    fn fetch_ready_ticket_rejects_fake_and_encrypted_epub() {
        let dir = tempfile::tempdir().unwrap();
        let encrypted = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("META-INF/encryption.xml", b"<encryption/>".to_vec(), false),
            ("book.opf", stub::opf_xml().into(), false),
        ]);
        let server = StubServer::start(vec![
            (
                "/fake.epub".into(),
                StubResponse::ok("application/epub+zip", b"%PDF-1.7 nope".to_vec()),
            ),
            (
                "/drm.epub".into(),
                StubResponse::ok("application/epub+zip", encrypted),
            ),
        ]);
        let ctx = ctx(dir.path(), 1_000);
        for path in ["/fake.epub", "/drm.epub"] {
            let ticket = DownloadTicket {
                offer: FormatOffer {
                    format: "epub".into(),
                    mime: "application/epub+zip".into(),
                    size_bytes: None,
                    label: "EPUB".into(),
                    url_hash: url_hash(&server.url(path)),
                },
                expires_at: None,
                expected_mime: "application/epub+zip".into(),
                expected_size: None,
                url: server.url(path),
            };
            assert!(
                fetch_ready_ticket(&ctx, &ticket).is_err(),
                "{path} 必须被拒绝"
            );
        }
    }

    #[test]
    fn gutenberg_uses_only_the_public_domain_catalog() {
        // 合规边界：只允许机器可读目录；搜索 OPDS / 单书文件一律禁止。
        assert!(gutenberg_url_allowed(GUTENBERG_CATALOG_URL));
        let dot = ".";
        let opds = "opds";
        let forbidden = [
            format!(
                "https://www.gutenberg.org/ebooks/{}{}{}/",
                "search", dot, opds
            ),
            format!("https://www.gutenberg.org/ebooks/{}{}{}", 11, dot, opds),
            format!(
                "https://www.gutenberg.org/ebooks/{}{}epub{}images",
                11, dot, "3."
            ),
            format!("https://www.gutenberg.org/cache/epub/{}/pg{}.epub", 11, 11),
        ];
        for url in &forbidden {
            assert!(!gutenberg_url_allowed(url), "{url} 必须被禁止");
        }
        // 源码层面也不得出现被禁止的路径（字面量用拼接构造，避免测试自匹配）。
        let source = include_str!("online.rs");
        for needle in [
            format!("{}{}", "/ebooks/", "search"),
            format!("{}{}{}", dot, "epub", "3"),
        ] {
            assert!(
                !source.contains(&needle),
                "online.rs 不得包含被禁止的古登堡路径：{needle}"
            );
        }
        // 古登堡的 /ebooks/ 只允许出现在「外部浏览器」模板里（后面必须是格式占位符）；
        // 官方文档 URL（offline_catalogs.html）不是请求地址，先从扫描文本里剔除。
        let marker = format!("gutenberg.org/{}/", "ebooks");
        let scanned = source.replace(GUTENBERG_DOCS_URL, "gutenberg.org/docs/");
        let mut cursor = 0usize;
        while let Some(pos) = scanned[cursor..].find(&marker) {
            let at = cursor + pos + marker.len();
            assert!(
                scanned[at..].starts_with("{}"),
                "古登堡的 /ebooks/ 只能用于 ExternalBrowser 模板占位符"
            );
            cursor = at;
        }
    }

    #[test]
    fn gutenberg_caches_catalog_with_provenance_and_browses_locally() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = "Text#,Type,Issued,Title,Language,Authors,Subjects,LoCC,Bookshelves\n\
11,Text,1993-06-01,Alice's Adventures in Wonderland,en,\"Carroll, Lewis\",Children's literature,PR,Children's Literature\n\
12,Text,1993-06-01,Through the Looking-Glass,en,\"Carroll, Lewis\",Children's literature,PR,\n";
        let server = StubServer::start(vec![(
            "/pg_catalog.csv".into(),
            StubResponse::ok("text/csv", catalog.as_bytes().to_vec()),
        )]);
        let provider = GutenbergProvider::with_catalog_url(&server.url("/pg_catalog.csv"));
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(Arc::new(provider), 10, 10))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);

        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("carroll")).unwrap();
        let page = outcomes[0].page.as_ref().unwrap();
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].title, "Alice's Adventures in Wonderland");
        assert_eq!(page.items[0].author, "Carroll, Lewis");
        assert_eq!(page.items[0].year.as_deref(), Some("1993-06-01"));
        assert_eq!(page.items[0].book_like, None, "其它来源不得提供典籍分类");
        assert!(!page.items[0].is_non_book_like());
        assert_eq!(server.total(), 1, "目录只下载一次并缓存到本地");

        // 第二次检索走本地缓存（不同查询也复用同一份目录）。
        search_all(&registry, &ctx, &SearchRequest::new("looking")).unwrap();
        assert_eq!(server.total(), 1);

        let cached = dir.path().join(GUTENBERG_CATALOG_FILE);
        assert!(cached.exists());
        let provenance_path = dir.path().join(GUTENBERG_PROVENANCE_FILE);
        let record: ProvenanceRecord =
            serde_json::from_slice(&std::fs::read(&provenance_path).unwrap()).unwrap();
        assert_eq!(record.source_url, GUTENBERG_CATALOG_URL);
        assert_eq!(record.sha256, recompute_snapshot_sha256(&cached).unwrap());
        assert!(record.trademark_notice.contains("Project Gutenberg"));

        let book_id = BookId {
            provider: ProviderId::new("gutenberg"),
            value: "11".into(),
        };
        let detail = detail(&registry, &ctx, &book_id).unwrap();
        assert!(detail.description.contains("Children's literature"));

        let resolution = resolve_download(
            &registry,
            &ctx,
            &DownloadRequest {
                id: book_id,
                format: None,
            },
        )
        .unwrap();
        match resolution {
            DownloadResolution::ExternalBrowser { url, reason } => {
                assert_eq!(url, format!("https://www.gutenberg.org/ebooks/{}", 11));
                assert!(reason.contains("浏览器"));
            }
            other => panic!("古登堡必须返回 ExternalBrowser，实际：{other:?}"),
        }
    }

    #[test]
    fn openlibrary_resolve_download_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let registry = ProviderRegistry::with_builtin();
        let ctx = ctx(dir.path(), 1_000);
        let resolution = resolve_download(
            &registry,
            &ctx,
            &DownloadRequest {
                id: BookId {
                    provider: ProviderId::new("openlibrary"),
                    value: "/works/OL45804W".into(),
                },
                format: None,
            },
        )
        .unwrap();
        assert!(matches!(resolution, DownloadResolution::Unavailable { .. }));
    }

    #[test]
    fn user_opds_search_detail_and_ready_download() {
        let dir = tempfile::tempdir().unwrap();
        let feed_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>自建书库</title>
  <entry>
    <id>urn:book:1</id>
    <title>瓦尔登湖</title>
    <author><name>梭罗</name></author>
    <summary>在湖畔安静地生活。</summary>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="/books/walden.epub"/>
  </entry>
</feed>"#;
        let epub = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
            (
                "c0.xhtml",
                "<html><body>瓦尔登湖</body></html>".as_bytes().to_vec(),
                true,
            ),
        ]);
        let server = StubServer::start(vec![
            (
                "/opds".into(),
                StubResponse::ok(
                    "application/atom+xml; charset=utf-8",
                    feed_xml.as_bytes().to_vec(),
                ),
            ),
            (
                "/books/walden.epub".into(),
                StubResponse::ok("application/epub+zip", epub),
            ),
        ]);
        let feeds = vec![OpdsFeedConfig {
            id: "feed-1".into(),
            name: "自建书库".into(),
            url: server.url("/opds"),
            acknowledged: true,
            extra_download_hosts: vec![],
        }];
        let registry = ProviderRegistry::with_user_opds_feeds(feeds);
        let ctx = ctx(dir.path(), 1_000);

        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("瓦尔登")).unwrap();
        let opds_outcome = outcomes
            .iter()
            .find(|outcome| outcome.provider == ProviderId::new("user-opds"))
            .expect("应包含自建 OPDS 书源");
        let page = opds_outcome.page.as_ref().expect("应有结果");
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].formats[0].format, "epub");
        assert_eq!(
            page.items[0].book_like, None,
            "自建 OPDS 不得被标为典籍 / 非典籍"
        );
        assert!(!page.items[0].is_non_book_like());

        let book_id = BookId {
            provider: ProviderId::new("user-opds"),
            value: "urn:book:1".into(),
        };
        let detail = detail(&registry, &ctx, &book_id).unwrap();
        assert_eq!(detail.summary.title, "瓦尔登湖");
        assert!(!detail.provenance.sha256.is_empty());

        let resolution = resolve_download(
            &registry,
            &ctx,
            &DownloadRequest {
                id: book_id,
                format: None,
            },
        )
        .unwrap();
        let DownloadResolution::Ready(ticket) = resolution else {
            panic!("自建 OPDS 应返回 Ready");
        };
        assert_eq!(ticket.expected_mime, "application/epub+zip");
        let bytes = fetch_ready_ticket(&ctx, &ticket).unwrap();
        netguard::verify_epub_bytes(&bytes).unwrap();
    }

    #[test]
    fn download_ticket_url_is_never_written_to_debug_output() {
        let ticket = DownloadTicket {
            offer: FormatOffer {
                format: "epub".into(),
                mime: "application/epub+zip".into(),
                size_bytes: None,
                label: "EPUB".into(),
                url_hash: "h".into(),
            },
            expires_at: Some(10),
            expected_mime: "application/epub+zip".into(),
            expected_size: Some(3),
            url: "https://secret.example.com/token/abc.epub".into(),
        };
        let rendered = format!("{ticket:?}");
        assert!(!rendered.contains("secret.example.com"));
        assert!(!rendered.contains("abc.epub"));
        assert!(rendered.contains("redacted"));
    }

    #[test]
    fn book_source_from_provenance_extracts_host() {
        let record = ProvenanceRecord {
            source_name: "中文维基文库".into(),
            source_url: "https://zh.wikisource.org/wiki/論語".into(),
            fetched_at: "2026-12-18T00:00:00Z".into(),
            license: "CC BY-SA 4.0".into(),
            sha256: "abc".into(),
            trademark_notice: "x".into(),
        };
        let source = BookSource::from_provenance("online", &record, "hash", true);
        assert_eq!(source.host, "zh.wikisource.org");
        assert_eq!(source.name, "中文维基文库");
        assert!(source.verified);
        assert_eq!(source.license.as_deref(), Some("CC BY-SA 4.0"));
    }

    #[test]
    fn provenance_serialization_is_backward_compatible() {
        // 旧 JSON 没有 source 字段：必须可读且默认 None。
        let old_json = r#"{"id":"x","title":"t","author":"a","format":"epub","imported_at":"2026-01-01T00:00:00Z","cover":null,"location":null,"bookmarks":[]}"#;
        let book: crate::model::Book = serde_json::from_str(old_json).unwrap();
        assert!(book.source.is_none());
        // 往返相等。
        let round = serde_json::to_string(&book).unwrap();
        let again: crate::model::Book = serde_json::from_str(&round).unwrap();
        assert_eq!(book.source, again.source);
        assert_eq!(book.id, again.id);
        // 旧 JSON 的 verified 缺失时默认 false。
        let source: BookSource =
            serde_json::from_str(r#"{"kind":"online","name":"n","host":"h","fetched_at":"t","url_hash":"u","license":null}"#)
                .unwrap();
        assert!(!source.verified);
        // 不升状态版本。
        assert_eq!(crate::store::CURRENT_STATE_VERSION, 2);
    }

    fn sample_book(id: &str, source: Option<BookSource>) -> crate::model::Book {
        crate::model::Book {
            id: id.into(),
            title: "书".into(),
            author: "作者".into(),
            format: "epub".into(),
            imported_at: "2026-12-18T00:00:00Z".into(),
            cover: None,
            location: None,
            bookmarks: vec![],
            highlights: vec![],
            progress: None,
            chapter: None,
            encoding: None,
            updated_at: None,
            companion: None,
            shelf_status: None,
            tags: vec![],
            finished_at: None,
            finish_letter: None,
            completion_ticket_no: None,
            total_reading_minutes: 0,
            source,
        }
    }

    fn source(verified: bool) -> BookSource {
        BookSource {
            kind: "online".into(),
            name: "测试书源".into(),
            host: "example.com".into(),
            fetched_at: "2026-12-18T00:00:00Z".into(),
            url_hash: "hash".into(),
            license: Some("CC BY-SA 4.0".into()),
            verified,
        }
    }

    #[test]
    fn sync_snapshot_excludes_unverified_sources_by_default() {
        let state = crate::model::State {
            books: vec![
                sample_book("plain", None),
                sample_book("verified", Some(source(true))),
                sample_book("unverified", Some(source(false))),
            ],
            ..Default::default()
        };
        assert!(!state.sync.include_unverified_sources, "默认必须为 false");
        let snapshot = crate::sync::SyncSnapshot::from_state(&state, "dev".into());
        let ids: Vec<&str> = snapshot.books.iter().map(|book| book.id.as_str()).collect();
        assert_eq!(ids, vec!["plain", "verified"], "未核验源默认不同步");
    }

    #[test]
    fn sync_snapshot_includes_unverified_sources_only_after_explicit_opt_in() {
        let mut state = crate::model::State {
            books: vec![
                sample_book("plain", None),
                sample_book("verified", Some(source(true))),
                sample_book("unverified", Some(source(false))),
            ],
            ..Default::default()
        };
        state.sync.include_unverified_sources = true;
        let snapshot = crate::sync::SyncSnapshot::from_state(&state, "dev".into());
        let ids: Vec<&str> = snapshot.books.iter().map(|book| book.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["plain", "verified", "unverified"],
            "开关打开后未核验源也纳入；source: None 的书两种情况下都在"
        );
        assert!(!crate::model::SyncSettings::default().include_unverified_sources);
    }

    #[test]
    fn import_with_source_records_provenance_and_old_entry_point_is_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = crate::Store::open(dir.path().to_path_buf()).unwrap();
        let epub = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
            (
                "c0.xhtml",
                "<html><body>甲</body></html>".as_bytes().to_vec(),
                true,
            ),
        ]);
        let id = store
            .import_epub_bytes_with_source(epub, "online", &["书海"], source(true))
            .unwrap();
        let book = store.state.books.iter().find(|book| book.id == id).unwrap();
        assert_eq!(book.source.as_ref().unwrap().kind, "online");
        assert_eq!(book.tags, vec!["书海"]);
        assert_eq!(book.format, "online");

        let other = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
            (
                "c0.xhtml",
                "<html><body>乙</body></html>".as_bytes().to_vec(),
                true,
            ),
        ]);
        let plain_id = store
            .import_epub_bytes_tagged(other, "online", &["本地"])
            .unwrap();
        let plain = store
            .state
            .books
            .iter()
            .find(|book| book.id == plain_id)
            .unwrap();
        assert!(plain.source.is_none(), "旧入口行为零回归");
    }

    #[test]
    fn resolve_download_rejects_ticket_hosts_outside_the_registration_allowlist() {
        struct TamperedProvider {
            id: ProviderId,
            resolution: DownloadResolution,
        }
        impl Provider for TamperedProvider {
            fn id(&self) -> &ProviderId {
                &self.id
            }
            fn capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    search: true,
                    detail: true,
                    download: true,
                    auth: AuthState::Anonymous,
                    max_page: 1,
                    formats: vec!["epub".into()],
                    opds_version: None,
                }
            }
            fn search(
                &self,
                _ctx: &ProviderContext,
                _req: &SearchRequest,
            ) -> Result<SearchPage, ProviderError> {
                Err(ProviderError::NotFound)
            }
            fn detail(
                &self,
                _ctx: &ProviderContext,
                _id: &BookId,
            ) -> Result<BookDetail, ProviderError> {
                Err(ProviderError::NotFound)
            }
            fn resolve_download(
                &self,
                _ctx: &ProviderContext,
                _req: &DownloadRequest,
            ) -> Result<DownloadResolution, ProviderError> {
                Ok(self.resolution.clone())
            }
            fn health(&self, _ctx: &ProviderContext) -> HealthReport {
                HealthReport {
                    provider: self.id.clone(),
                    ok: true,
                    detail: String::new(),
                    checked_at: 0,
                }
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let provider = Arc::new(TamperedProvider {
            id: ProviderId::new("tampered"),
            resolution: DownloadResolution::Ready(DownloadTicket {
                offer: FormatOffer {
                    format: "epub".into(),
                    mime: "application/epub+zip".into(),
                    size_bytes: None,
                    label: "EPUB".into(),
                    url_hash: "h".into(),
                },
                expires_at: None,
                expected_mime: "application/epub+zip".into(),
                expected_size: None,
                // 被篡改的书源把 acquisition link 指向登记白名单之外的主机。
                url: "https://evil.example.net/steal.epub".into(),
            }),
        });
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(provider, 10, 10))
            .unwrap();
        let err = resolve_download(
            &registry,
            &ctx(dir.path(), 1_000),
            &DownloadRequest {
                id: BookId {
                    provider: ProviderId::new("tampered"),
                    value: "1".into(),
                },
                format: None,
            },
        )
        .unwrap_err();
        assert!(
            matches!(err, ProviderError::Invalid(_)),
            "白名单外的主机必须被拒绝，实际 {err:?}"
        );
        assert!(err.to_string().contains("主机白名单"), "{err}");
    }

    #[test]
    fn provider_state_machine_covers_every_resolution() {
        struct FixedProvider {
            id: ProviderId,
            resolution: DownloadResolution,
        }

        impl Provider for FixedProvider {
            fn id(&self) -> &ProviderId {
                &self.id
            }
            fn capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    search: true,
                    detail: true,
                    download: true,
                    auth: AuthState::Anonymous,
                    max_page: 1,
                    formats: vec![],
                    opds_version: None,
                }
            }
            fn search(
                &self,
                _ctx: &ProviderContext,
                req: &SearchRequest,
            ) -> Result<SearchPage, ProviderError> {
                Ok(SearchPage {
                    provider: self.id.clone(),
                    query: req.query.clone(),
                    page: req.page,
                    total: None,
                    items: vec![],
                })
            }
            fn detail(
                &self,
                _ctx: &ProviderContext,
                _id: &BookId,
            ) -> Result<BookDetail, ProviderError> {
                Err(ProviderError::NotFound)
            }
            fn resolve_download(
                &self,
                _ctx: &ProviderContext,
                _req: &DownloadRequest,
            ) -> Result<DownloadResolution, ProviderError> {
                Ok(self.resolution.clone())
            }
            fn health(&self, ctx: &ProviderContext) -> HealthReport {
                HealthReport {
                    provider: self.id.clone(),
                    ok: true,
                    detail: "ok".into(),
                    checked_at: ctx.clock_now_secs,
                }
            }
        }

        let dir = tempfile::tempdir().unwrap();
        let ready = DownloadResolution::Ready(DownloadTicket {
            offer: FormatOffer {
                format: "epub".into(),
                mime: "application/epub+zip".into(),
                size_bytes: None,
                label: "EPUB".into(),
                url_hash: "h".into(),
            },
            expires_at: None,
            expected_mime: "application/epub+zip".into(),
            expected_size: None,
            url: "https://example.com/a.epub".into(),
        });
        let cases = vec![
            ("ready", ready),
            ("auth", DownloadResolution::AuthRequired),
            (
                "browser",
                DownloadResolution::ExternalBrowser {
                    url: "https://example.com/page".into(),
                    reason: "请在浏览器下载".into(),
                },
            ),
            (
                "unavailable",
                DownloadResolution::Unavailable {
                    reason: "不提供下载".into(),
                },
            ),
        ];
        for (name, resolution) in cases {
            let provider = Arc::new(FixedProvider {
                id: ProviderId::new(name),
                resolution: resolution.clone(),
            });
            let mut registry = ProviderRegistry::new();
            registry
                .register(test_registration(provider, 10, 10))
                .unwrap();
            let got = resolve_download(
                &registry,
                &ctx(dir.path(), 1_000),
                &DownloadRequest {
                    id: BookId {
                        provider: ProviderId::new(name),
                        value: "1".into(),
                    },
                    format: None,
                },
            )
            .unwrap();
            assert_eq!(got, resolution);
        }
    }

    #[test]
    fn openlibrary_search_and_detail_use_documented_json_api() {
        let dir = tempfile::tempdir().unwrap();
        let search_json = r#"{"numFound":1,"docs":[{"key":"/works/OL45804W","title":"Walden","author_name":["Henry David Thoreau"],"first_publish_year":1854,"language":["eng"]}]}"#;
        let detail_json = r#"{"title":"Walden","description":{"value":"A life in the woods."}}"#;
        let server = StubServer::start(vec![
            (
                "/search.json".into(),
                StubResponse::ok("application/json", search_json.as_bytes().to_vec()),
            ),
            (
                "/works/OL45804W.json".into(),
                StubResponse::ok("application/json", detail_json.as_bytes().to_vec()),
            ),
        ]);
        let provider = OpenLibraryProvider::with_base(&server.url("/search.json"));
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(Arc::new(provider), 1, 1))
            .unwrap();
        let ctx = ctx(dir.path(), 1_000);
        let outcomes = search_all(&registry, &ctx, &SearchRequest::new("walden")).unwrap();
        let page = outcomes[0].page.as_ref().unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].author, "Henry David Thoreau");
        assert_eq!(page.items[0].year.as_deref(), Some("1854"));
        assert_eq!(page.items[0].book_like, None, "Open Library 不提供典籍分类");
        assert!(!page.items[0].is_non_book_like());

        let book_id = BookId {
            provider: ProviderId::new("openlibrary"),
            value: "/works/OL45804W".into(),
        };
        // Open Library 登记为 1 次/秒：同一秒内的第二个请求必须被限速（不发请求）。
        let throttled = detail(&registry, &ctx, &book_id);
        assert!(matches!(throttled, Err(ProviderError::RateLimited { .. })));
        let later = self::ctx(dir.path(), 1_001);
        let detail = detail(&registry, &later, &book_id).unwrap();
        assert_eq!(detail.summary.title, "Walden");
        assert!(detail.description.contains("A life in the woods."));
        assert!(
            detail
                .provenance
                .source_url
                .ends_with("/works/OL45804W.json")
        );
        // 非法 key 不得变成任意 URL。
        let bad = BookId {
            provider: ProviderId::new("openlibrary"),
            value: "/works/../../etc/passwd".into(),
        };
        assert!(self::detail(&registry, &self::ctx(dir.path(), 1_002), &bad).is_err());
    }

    // ───────────────────────────── 未决项收口（Lane E） ─────────────────────────────

    fn sample_epub() -> Vec<u8> {
        stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
            (
                "c0.xhtml",
                "<html><body>瓦尔登湖</body></html>".as_bytes().to_vec(),
                true,
            ),
        ])
    }

    #[test]
    fn user_opds_extra_download_host_is_required_when_epub_lives_on_another_host() {
        let dir = tempfile::tempdir().unwrap();
        let epub_server = StubServer::start(vec![(
            "/books/walden.epub".into(),
            StubResponse::ok("application/epub+zip", sample_epub()),
        )]);
        // 目录主机是 127.0.0.1，EPUB 主机是 localhost：不同主机。
        let epub_url = epub_server
            .url("/books/walden.epub")
            .replace("127.0.0.1", "localhost");
        let feed_xml = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>自建书库</title>
  <entry>
    <id>urn:book:1</id>
    <title>瓦尔登湖</title>
    <author><name>梭罗</name></author>
    <summary>在湖畔安静地生活。</summary>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="{epub_url}"/>
  </entry>
</feed>"#
        );
        let catalog_server = StubServer::start(vec![(
            "/opds".into(),
            StubResponse::ok("application/atom+xml; charset=utf-8", feed_xml.into_bytes()),
        )]);
        let base_feed = OpdsFeedConfig {
            id: "feed-1".into(),
            name: "自建书库".into(),
            url: catalog_server.url("/opds"),
            acknowledged: true,
            extra_download_hosts: vec![],
        };
        let request = DownloadRequest {
            id: BookId {
                provider: ProviderId::new("user-opds"),
                value: "urn:book:1".into(),
            },
            format: None,
        };
        let ctx = ctx(dir.path(), 1_000);

        // 未登记下载主机：resolve_download 的主机白名单拒绝。
        let plain = ProviderRegistry::with_user_opds_feeds(vec![base_feed.clone()]);
        let err = resolve_download(&plain, &ctx, &request).unwrap_err();
        assert!(
            matches!(err, ProviderError::Invalid(_)),
            "未登记的下载主机必须被拒绝，实际 {err:?}"
        );
        assert!(err.to_string().contains("主机白名单"), "{err}");

        // 登记了 extra host：能取到（主机去重、小写）。
        let mut feed = base_feed.clone();
        feed.extra_download_hosts = vec!["LOCALHOST".into(), " localhost ".into()];
        let registry = ProviderRegistry::with_user_opds_feeds(vec![feed]);
        let registration = registry
            .get(&ProviderId::new("user-opds"))
            .expect("应已登记 user-opds");
        assert_eq!(registration.allowed_hosts, vec!["127.0.0.1", "localhost"]);
        let DownloadResolution::Ready(ticket) =
            resolve_download(&registry, &ctx, &request).unwrap()
        else {
            panic!("登记了额外下载主机后应返回 Ready");
        };
        let bytes = fetch_ready_ticket_in(&registry, &ctx, &ticket).unwrap();
        netguard::verify_epub_bytes(&bytes).unwrap();
    }

    #[test]
    fn user_opds_rejects_official_host_tickets_without_fetching() {
        let dir = tempfile::tempdir().unwrap();
        for official_ticket in [
            "https://zh.wikisource.org/w/api.php",
            "http://www.gutenberg.org/cache/epub/11/pg11.epub",
            "https://openlibrary.org/books/OL1M.epub",
            "https://zh.wikisource.org./w/api.php",
            "http://www.gutenberg.org./cache/epub/11/pg11.epub",
            "https://openlibrary.org./books/OL1M.epub",
            "https://ZH.WIKISOURCE.ORG.:443/w/api.php",
        ] {
            let feed_xml = format!(
                r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>自建书库</title>
  <entry>
    <id>urn:book:official</id>
    <title>伪装官方主机</title>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="{official_ticket}"/>
  </entry>
</feed>"#
            );
            let server = StubServer::start(vec![(
                "/opds".into(),
                StubResponse::ok("application/atom+xml; charset=utf-8", feed_xml.into_bytes()),
            )]);
            let feed = OpdsFeedConfig {
                id: "feed-1".into(),
                name: "伪装官方主机".into(),
                url: server.url("/opds"),
                acknowledged: true,
                extra_download_hosts: vec![
                    " ZH.WIKISOURCE.ORG ".into(),
                    "www.gutenberg.org".into(),
                    "OpenLibrary.org".into(),
                    "www.gutenberg.org".into(),
                    " ZH.WIKISOURCE.ORG. ".into(),
                    "www.gutenberg.org.".into(),
                    "OpenLibrary.org.".into(),
                ],
            };
            let registry = ProviderRegistry::with_user_opds_feeds(vec![feed.clone()]);
            let registration = registry
                .get(&ProviderId::new("user-opds"))
                .expect("回环目录主机应保留 user-opds 登记");
            assert_eq!(registration.allowed_hosts, vec!["127.0.0.1"]);
            let ctx = ctx(dir.path(), 1_000);
            let request = DownloadRequest {
                id: BookId {
                    provider: ProviderId::new("user-opds"),
                    value: "urn:book:official".into(),
                },
                format: None,
            };
            let err = resolve_download(&registry, &ctx, &request).unwrap_err();
            assert!(matches!(err, ProviderError::Invalid(_)), "{err:?}");
            assert!(err.to_string().contains("主机白名单"), "{err}");
            assert_eq!(
                server.count("/opds"),
                1,
                "只允许读取本地目录，不得请求官方主机票据"
            );
            assert_eq!(server.total(), 1, "官方主机票据必须零取回");

            // 纵深防御：即使有人手工把官方主机写进 user-opds 登记表的 allowed_hosts，
            // 票据白名单仍拒绝官方主机。
            let mut tampered = ProviderRegistry::new();
            tampered
                .register(ProviderRegistration {
                    id: ProviderId::new("user-opds"),
                    source_name: "自建 OPDS 书源".into(),
                    docs_url: "https://opds-spec.org/opds-1.2".into(),
                    tos_reviewed_at: "2026-12-18".into(),
                    allowed_hosts: vec![
                        "127.0.0.1".into(),
                        "zh.wikisource.org.".into(),
                        "www.gutenberg.org.".into(),
                        "openlibrary.org.".into(),
                    ],
                    auth: AuthState::Basic,
                    rate_limit_per_sec: 4,
                    burst: 4,
                    license: "用户自建书源（由该服务器自行声明）".into(),
                    provider: Arc::new(UserOpdsProvider::new(vec![feed])),
                })
                .unwrap();
            let err = resolve_download(&tampered, &ctx, &request).unwrap_err();
            assert!(matches!(err, ProviderError::Invalid(_)), "{err:?}");
            assert!(err.to_string().contains("主机白名单"), "{err}");
            assert_eq!(server.count("/opds"), 2, "第二次仍只读取本地目录");
            assert_eq!(server.total(), 2, "手工白名单也不得取回官方主机票据");
        }
    }

    #[test]
    fn provenance_license_and_trademark_follow_the_context_locale() {
        let ws_detail = r#"{"query":{"pages":[{"pageid":42,"title":"论语","extract":"子曰","fullurl":"https://zh.wikisource.org/wiki/論語"}]}}"#;
        let ol_detail = r#"{"title":"Walden","description":{"value":"A life in the woods."}}"#;
        let server = StubServer::start(vec![
            (
                "/w/api.php".into(),
                StubResponse::ok("application/json", ws_detail.as_bytes().to_vec())
                    .with_query("prop=info"),
            ),
            (
                "/works/OL45804W.json".into(),
                StubResponse::ok("application/json", ol_detail.as_bytes().to_vec()),
            ),
        ]);
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(
                Arc::new(WikisourceProvider::with_base(&server.url("/w/api.php"))),
                10,
                10,
            ))
            .unwrap();
        registry
            .register(test_registration(
                Arc::new(OpenLibraryProvider::with_base(&server.url("/search.json"))),
                10,
                10,
            ))
            .unwrap();
        let ws_id = BookId {
            provider: ProviderId::new("wikisource"),
            value: "42".into(),
        };
        let ol_id = BookId {
            provider: ProviderId::new("openlibrary"),
            value: "/works/OL45804W".into(),
        };

        // 默认中文（两个独立缓存目录，避免命中短期缓存）。
        let zh_dir = tempfile::tempdir().unwrap();
        let zh = ctx(zh_dir.path(), 1_000);
        assert_eq!(zh.locale, Locale::ZhCn);
        let zh_ws = detail(&registry, &zh, &ws_id).unwrap();
        let zh_ol = detail(&registry, &zh, &ol_id).unwrap();
        assert!(zh_ws.provenance.license.contains("需署名"));
        assert!(zh_ws.provenance.trademark_notice.contains("商标"));
        assert!(zh_ol.provenance.license.contains("书目元数据"));
        assert!(
            zh_ol
                .provenance
                .trademark_notice
                .contains("Internet Archive")
        );

        // 英文：许可与商标声明均为英文。
        let en_dir = tempfile::tempdir().unwrap();
        let en = ctx(en_dir.path(), 1_000).with_locale(Locale::EnUs);
        let en_ws = detail(&registry, &en, &ws_id).unwrap();
        let en_ol = detail(&registry, &en, &ol_id).unwrap();
        assert!(
            en_ws.provenance.license.contains("attribution required"),
            "{}",
            en_ws.provenance.license
        );
        assert!(
            en_ws
                .provenance
                .trademark_notice
                .contains("trademarks of the Wikimedia Foundation"),
            "{}",
            en_ws.provenance.trademark_notice
        );
        assert!(
            en_ol.provenance.license.contains("Bibliographic metadata"),
            "{}",
            en_ol.provenance.license
        );
        assert!(
            en_ol
                .provenance
                .trademark_notice
                .contains("a project of the Internet Archive"),
            "{}",
            en_ol.provenance.trademark_notice
        );
        assert!(en_ol.provenance.license.contains("CC0"));
    }

    #[test]
    fn contact_is_appended_to_the_user_agent_only_when_valid() {
        let dir = tempfile::tempdir().unwrap();
        let base = ProviderContext::new(dir.path(), NetworkPolicy::Production, 0);
        assert_eq!(base.user_agent, netguard::DEFAULT_USER_AGENT);
        // 去空白后为空 → 保持默认 UA。
        assert_eq!(
            base.clone().with_contact("   ").user_agent,
            netguard::DEFAULT_USER_AGENT
        );
        // 合法邮箱。
        assert_eq!(
            base.clone().with_contact(" reader@example.com ").user_agent,
            "GlowReading/2.1 (+local desktop client; contact: reader@example.com)"
        );
        // 合法 https URL。
        assert_eq!(
            base.clone()
                .with_contact("https://example.org/glow")
                .user_agent,
            "GlowReading/2.1 (+local desktop client; contact: https://example.org/glow)"
        );
        // 非法一律忽略（不报错、不编造）。
        let too_long = "x".repeat(MAX_CONTACT_LENGTH + 1);
        for bad in [
            "not-a-contact",
            "reader example@example.com",
            "http://example.org/glow",
            too_long.as_str(),
        ] {
            assert_eq!(
                base.clone().with_contact(bad).user_agent,
                netguard::DEFAULT_USER_AGENT,
                "非法联系方式必须被忽略：{bad}"
            );
        }
    }

    #[test]
    fn fetch_ready_ticket_in_rejects_hosts_outside_every_registration() {
        let dir = tempfile::tempdir().unwrap();
        let server = StubServer::start(vec![(
            "/fake.epub".into(),
            StubResponse::ok("application/epub+zip", b"%PDF-1.7 nope".to_vec()),
        )]);
        let ticket = |url: String| DownloadTicket {
            offer: FormatOffer {
                format: "epub".into(),
                mime: "application/epub+zip".into(),
                size_bytes: None,
                label: "EPUB".into(),
                url_hash: url_hash(&url),
            },
            expires_at: None,
            expected_mime: "application/epub+zip".into(),
            expected_size: None,
            url,
        };
        let registry = ProviderRegistry::with_builtin();
        let ctx = ctx(dir.path(), 1_000);
        // 白名单外主机的票据：直接被拒绝，不发任何请求。
        let err = fetch_ready_ticket_in(
            &registry,
            &ctx,
            &ticket("https://evil.example.net/steal.epub".into()),
        )
        .unwrap_err();
        assert!(matches!(err, ProviderError::Invalid(_)), "{err:?}");
        assert!(err.to_string().contains("主机白名单"), "{err}");

        // 登记过的主机：主机校验通过，交给 fetch_ready_ticket（此处因假 EPUB 被拒，但错误不再来自白名单）。
        let mut local = ProviderRegistry::new();
        local
            .register(test_registration(
                Arc::new(CountingProvider {
                    id: ProviderId::new("t"),
                    calls: Arc::new(Mutex::new(0)),
                    fail: false,
                }),
                10,
                10,
            ))
            .unwrap();
        let err =
            fetch_ready_ticket_in(&local, &ctx, &ticket(server.url("/fake.epub"))).unwrap_err();
        assert!(
            !err.to_string().contains("主机白名单"),
            "已登记主机不得被白名单拒绝：{err}"
        );
    }

    #[test]
    fn wikisource_search_ranks_book_like_entries_first_and_marks_the_rest() {
        // 真实机器上的典型混杂结果：大体积民事判决书与公告排在上游前面，
        // 典籍 / 诗词 / 词作体积小或中等，中性条目与官方公文夹在其中。
        let search_json = r#"{"query":{"searchinfo":{"totalhits":7},"search":[
{"pageid":11,"title":"某市中级人民法院民事判决书","snippet":"<span>本院认为，被告人……</span>","size":8600},
{"pageid":22,"title":"山坡羊·潼關懷古","snippet":"<span>峰巒如聚，波濤如怒。</span>","size":320},
{"pageid":33,"title":"关于公布第六批非物质文化遗产名录的公告","snippet":"<span>现予公布。</span>","size":9200},
{"pageid":44,"title":"浣溪沙·燈火闌珊欲曉時","snippet":"<span>燈火闌珊欲曉時。</span>","size":1800},
{"pageid":55,"title":"合同","snippet":"<span>甲方与乙方</span>","size":200},
{"pageid":66,"title":"桃花源記","snippet":"<span>晋太元中，武陵人捕鱼为业。</span>","size":4200},
{"pageid":77,"title":"青溪闲录","snippet":"<span>溪山清话数则</span>","size":2400}
]}}"#;
        let server = StubServer::start(vec![(
            "/w/api.php".into(),
            StubResponse::ok("application/json", search_json.as_bytes().to_vec())
                .with_query("list=search"),
        )]);
        let mut registry = ProviderRegistry::new();
        registry
            .register(test_registration(
                Arc::new(WikisourceProvider::with_base(&server.url("/w/api.php"))),
                10,
                10,
            ))
            .unwrap();

        let expected_titles = vec![
            "山坡羊·潼關懷古",
            "浣溪沙·燈火闌珊欲曉時",
            "桃花源記",
            "青溪闲录",
            "合同",
            "某市中级人民法院民事判决书",
            "关于公布第六批非物质文化遗产名录的公告",
        ];

        // 中文标记。
        let zh_dir = tempfile::tempdir().unwrap();
        let outcomes = search_all(
            &registry,
            &ctx(zh_dir.path(), 1_000),
            &SearchRequest::new("山坡"),
        )
        .unwrap();
        let page = outcomes[0].page.as_ref().expect("应有搜索结果");
        assert_eq!(page.total, Some(7), "searchinfo.totalhits 必须透出");
        let titles: Vec<&str> = page.items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(
            titles, expected_titles,
            "典籍 / 诗词排最前，中性居中，公文 / 法律沉底；同层保持上游顺序"
        );
        assert_eq!(page.items.len(), 7, "所有上游命中都必须保留，不得过滤");
        let mut ids: Vec<&str> = page
            .items
            .iter()
            .map(|item| item.id.value.as_str())
            .collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            vec!["11", "22", "33", "44", "55", "66", "77"],
            "每个上游命中恰好返回一次"
        );
        assert_eq!(page.items[0].summary, "峰巒如聚，波濤如怒。");
        assert_eq!(page.items[1].summary, "燈火闌珊欲曉時。");
        assert_eq!(page.items[2].summary, "晋太元中，武陵人捕鱼为业。");
        for item in &page.items[..4] {
            assert!(
                !item.summary.starts_with("（可能非书籍条目）"),
                "像书的条目不加标记：{}",
                item.summary
            );
            assert_eq!(
                item.book_like,
                Some(true),
                "BookLike 暴露 Some(true)：{}",
                item.title
            );
            assert!(!item.is_non_book_like(), "像书条目不视为非典籍");
        }
        assert!(
            page.items[4].summary.starts_with("（可能非书籍条目）"),
            "{}",
            page.items[4].summary
        );
        assert!(page.items[4].summary.contains("甲方与乙方"));
        for item in &page.items[5..] {
            assert!(
                item.summary.starts_with("（可能非书籍条目）"),
                "大体积公文 / 法律条目仍标记为非书：{}",
                item.summary
            );
        }
        // 中性（Neutral）与公文（NonBookDocument）都分类为非典籍 Some(false)。
        for item in &page.items[4..] {
            assert_eq!(
                item.book_like,
                Some(false),
                "非典籍暴露 Some(false)：{}",
                item.title
            );
            assert!(
                item.is_non_book_like(),
                "中性 / 公文均视为非典籍：{}",
                item.title
            );
        }
        assert!(page.items[5].summary.contains("本院认为"));
        assert!(page.items[6].summary.contains("现予公布"));

        // 英文标记。
        let en_dir = tempfile::tempdir().unwrap();
        let en = ctx(en_dir.path(), 1_000).with_locale(Locale::EnUs);
        let outcomes = search_all(&registry, &en, &SearchRequest::new("山坡")).unwrap();
        let page = outcomes[0].page.as_ref().expect("应有搜索结果");
        let titles: Vec<&str> = page.items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, expected_titles);
        for item in &page.items[..4] {
            assert!(
                !item.summary.starts_with("(may not be a book)"),
                "{}",
                item.summary
            );
        }
        for item in &page.items[4..] {
            assert!(
                item.summary.starts_with("(may not be a book)"),
                "{}",
                item.summary
            );
        }
    }

    #[test]
    fn wikisource_book_likeness_rules_are_explicit() {
        assert_eq!(
            wikisource_hit_tier("桃花源記", "", None),
            WikisourceHitTier::BookLike
        );
        assert_eq!(
            wikisource_hit_tier("山坡羊·潼關懷古", "", None),
            WikisourceHitTier::BookLike
        );
        assert_eq!(
            wikisource_hit_tier("浣溪沙·燈火闌珊欲曉時", "", None),
            WikisourceHitTier::BookLike
        );
        assert_eq!(
            wikisource_hit_tier("某书", "作者：某人", None),
            WikisourceHitTier::BookLike
        );
        assert_eq!(
            wikisource_hit_tier("某书", "", Some(2_000)),
            WikisourceHitTier::BookLike
        );
        assert!(wikisource_looks_like_a_book("桃花源記", "", None));
        assert!(wikisource_looks_like_a_book("某书", "作者：某人", None));
        assert!(wikisource_looks_like_a_book("某书", "", Some(2_000)));
        assert_eq!(
            wikisource_hit_tier("合同", "甲方与乙方", None),
            WikisourceHitTier::Neutral
        );
        assert_eq!(
            wikisource_hit_tier("青溪闲录", "", Some(200)),
            WikisourceHitTier::Neutral
        );
        assert!(!wikisource_looks_like_a_book("合同", "甲方与乙方", None));

        // 公文 / 法律类：体积再大（>= 2000）也不是像书，必须沉底。
        assert_eq!(
            wikisource_hit_tier("某市中级人民法院民事判决书", "本院认为", Some(8_600)),
            WikisourceHitTier::NonBookDocument
        );
        assert!(!wikisource_looks_like_a_book(
            "某市中级人民法院民事判决书",
            "本院认为",
            Some(8_600)
        ));
        // 繁体判决书与繁体公文特征同样沉底（不能因简体标记漏判而靠体积升为像书）。
        assert_eq!(
            wikisource_hit_tier("某區人民法院民事判決書", "本院認為", Some(8_600)),
            WikisourceHitTier::NonBookDocument
        );
        assert!(!wikisource_looks_like_a_book(
            "某區人民法院民事判決書",
            "本院認為",
            Some(8_600)
        ));
        // 单字书籍特征（传 / 集）不得遮蔽显式公文标题：公文判定先于书籍特征。
        assert_eq!(
            wikisource_hit_tier("关于开展全民阅读宣传活动的通知", "", Some(5_000)),
            WikisourceHitTier::NonBookDocument
        );
        assert_eq!(
            wikisource_hit_tier("关于征集全民阅读推广案例的通知", "", Some(5_000)),
            WikisourceHitTier::NonBookDocument
        );
        assert_eq!(
            wikisource_hit_tier("某年度阅读推广活动评选结果公示", "", Some(5_000)),
            WikisourceHitTier::NonBookDocument
        );
        assert_eq!(
            wikisource_hit_tier(
                "关于公布第六批非物质文化遗产名录的公告",
                "现予公布",
                Some(9_200)
            ),
            WikisourceHitTier::NonBookDocument
        );
        assert!(!wikisource_looks_like_a_book(
            "关于公布第六批非物质文化遗产名录的公告",
            "现予公布",
            Some(9_200)
        ));
        // 公文特征优先于书籍字：标题既含「诗经」又含「目录 / 公告」也必须沉底。
        assert_eq!(
            wikisource_hit_tier("关于《诗经》研究目录的公告", "", Some(9_000)),
            WikisourceHitTier::NonBookDocument
        );
        for title in [
            "最高人民法院刑事判决书",
            "某区人民法院行政判决书",
            "沪某民初字第1号民事裁定书",
            "某人民调解委员会调解书",
            "某局行政处罚决定书",
            "某校录取通知书",
            "某府通告",
            "某委批复",
            "某厅实施意见",
            "某年度工作报告",
            "某实施方案",
            "某管理办法",
            "某条例",
            "某实施细则",
            "某行业标准",
            "某操作指南",
            "某总目录",
            "某篇目索引",
        ] {
            assert_eq!(
                wikisource_hit_tier(title, "", Some(9_000)),
                WikisourceHitTier::NonBookDocument,
                "{title}"
            );
        }
        for title in [
            "最高人民法院刑事判決書",
            "某區人民法院行政判決書",
            "某案判決書",
            "某法院民事裁定書",
            "某人民調解委員會調解書",
            "某局行政處罰決定書",
            "某校錄取通知書",
            "某府通知",
            "某委通報",
            "某年度評選結果公示",
            "某委批復",
            "某廳實施意見",
            "某年度工作報告",
            "某實施方案",
            "某管理辦法",
            "某規定",
            "某條例",
            "某實施細則",
            "某行業標準",
            "某總目錄",
            "某篇目索引",
            "某會議紀要",
            "某章程",
            "某公約",
            "某聲明",
        ] {
            assert_eq!(
                wikisource_hit_tier(title, "", Some(9_000)),
                WikisourceHitTier::NonBookDocument,
                "{title}"
            );
        }
        // 「指南」单字过宽（如文天祥《指南錄》），只认现代复合词。
        assert_ne!(
            wikisource_hit_tier("指南錄", "", Some(300)),
            WikisourceHitTier::NonBookDocument
        );
        assert_ne!(
            wikisource_hit_tier("指南後錄", "", Some(300)),
            WikisourceHitTier::NonBookDocument
        );
        // 单字「函」只在公文式标题里生效，不误伤「函谷關記」这类典籍。
        assert_eq!(
            wikisource_hit_tier("关于商请协助的函", "", Some(5_000)),
            WikisourceHitTier::NonBookDocument
        );
        assert_eq!(
            wikisource_hit_tier("函谷關記", "", Some(300)),
            WikisourceHitTier::BookLike
        );
        assert!(!wikisource_looks_like_a_book(
            "判决书",
            "某案判决全文",
            Some(300)
        ));
        assert_eq!(WIKISOURCE_BOOK_MIN_SIZE, 2000);
    }

    #[test]
    fn book_summary_classification_is_optional_and_old_cache_defaults_none() {
        // 旧缓存里的 SearchPage JSON 没有 `book_like` 字段：必须能读回 None，且不得被当成非典籍。
        let old_search_page = r#"{"provider":"wikisource","query":"山坡","page":1,"total":1,"items":[{"id":{"provider":"wikisource","value":"55"},"title":"合同","author":"维基文库贡献者","year":null,"summary":"（可能非书籍条目） 甲方与乙方","language":"zh","license":null,"source_name":"中文维基文库","formats":[]}]}"#;
        let page: SearchPage =
            serde_json::from_str(old_search_page).expect("旧 SearchPage 应可反序列化");
        assert_eq!(page.items[0].book_like, None);
        assert!(
            !page.items[0].is_non_book_like(),
            "旧缓存缺少分类字段，界面不得据此隐藏"
        );
        let old_cache = format!(r#"{{"expires_at":2000,"payload":{old_search_page}}}"#);
        let envelope: CacheEnvelope<SearchPage> =
            serde_json::from_str(&old_cache).expect("旧缓存信封应可反序列化");
        assert_eq!(envelope.payload.items[0].book_like, None);

        // 新编码：Some(false) 写入并可往返；None 不写进 JSON（保持旧读取方向兼容）。
        let mut classified = page.items[0].clone();
        classified.book_like = Some(false);
        assert!(classified.is_non_book_like());
        let encoded = serde_json::to_string(&classified).unwrap();
        assert!(encoded.contains(r#""book_like":false"#), "{encoded}");
        let decoded: BookSummary = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.book_like, Some(false));
        assert!(decoded.is_non_book_like());
        let unclassified = serde_json::to_string(&page.items[0]).unwrap();
        assert!(
            !unclassified.contains("book_like"),
            "None 不得写入缓存 JSON：{unclassified}"
        );
    }

    #[test]
    fn wikisource_loopback_seam_never_leaves_loopback() {
        // 回环端点可用（单测 / e2e stub）。
        for base in [
            "http://127.0.0.1:9/w/api.php",
            "http://localhost:9/w/api.php",
            "http://[::1]:9/w/api.php",
        ] {
            let provider = WikisourceProvider::with_loopback_base(base)
                .unwrap_or_else(|err| panic!("回环端点应被接受：{base}（{err}）"));
            assert_eq!(provider.id.as_str(), "wikisource");
        }
        // 任何外部地址一律拒绝：生产构建改写不了官方端点（不做镜像发现）。
        for base in [
            WIKISOURCE_API,
            "https://zh.wikisource.org.evil.example/w/api.php",
            "http://192.168.1.10/w/api.php",
            "http://198.18.0.7/w/api.php",
            "ftp://127.0.0.1/w/api.php",
        ] {
            let err = WikisourceProvider::with_loopback_base(base)
                .err()
                .unwrap_or_else(|| panic!("非回环端点必须被拒绝：{base}"));
            assert!(
                matches!(err, ProviderError::Invalid(_)),
                "应为 Invalid，实际：{err:?}"
            );
        }
        // 生产构造器仍然钉死官方端点。
        assert_eq!(
            WikisourceProvider::new().parse_url("1"),
            format!("{WIKISOURCE_API}?action=parse&pageid=1&prop=text&format=json&formatversion=2")
        );
    }
}
