//! 网络加固通道（M2 书海 · brief §2.4）。
//!
//! 所有对外取数（OPDS 目录、网页剪藏、在线书源）都必须走本模块：
//!
//! - [`validate_remote_url`]：仅 HTTPS（dev 回环例外）、长度 ≤2048、无控制字符/空白、
//!   拒绝 `javascript:` / `file:` / `data:`，并对**解析出的每一个 IP** 做私网/环回/
//!   链路本地/元数据地址判定（SSRF 防护）。
//! - [`guarded_get`]：`redirect::Policy::none()` + **手动逐跳**（≤3 跳，每跳重新校验
//!   scheme/host/DNS），连接 ≤10s、总 ≤45s，**流式**读取 `take(MAX+1)`（读到第 MAX+1
//!   字节立即判超限，不先全量缓冲），校验 Content-Type 白名单与魔数，拒收加密/DRM EPUB。
//! - 所有错误均为中文可执行文案，不透出 reqwest 英文原文。
//!
//! **本地化边界**：本模块的错误串是全局函数（没有 `ProviderContext`、拿不到用户 locale），
//! 因此**一律保持中文**，不随 UI 语言切换（与既有 core 模式一致）。
//! 需要按用户语言切换的面向用户文案（来源名 / 许可 / 商标声明 / 拒绝原因）写在
//! `crate::online` 里，在构造处用 `crate::i18n::pick(ctx.locale, zh, en)` 生成。

use anyhow::{Result, anyhow, bail, ensure};
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::time::Duration;

/// 单个文件/响应体上限：32 MB。
pub const MAX_SINGLE_FILE_BYTES: u64 = 32 * 1024 * 1024;
/// 解压后总量上限：100 MB。
pub const MAX_UNPACKED_BYTES: u64 = 100 * 1024 * 1024;
/// 手动逐跳重定向上限：3 跳（每跳重新校验）。
pub const MAX_REDIRECTS: usize = 3;
/// 连接超时：10 秒。
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// 单次取数总超时（含全部重定向跳）：45 秒。
pub const TOTAL_TIMEOUT: Duration = Duration::from_secs(45);
/// 允许的最大 URL 长度。
pub const MAX_URL_LENGTH: usize = 2048;

/// 诚实 UA：项目没有公开仓库 URL / 联系邮箱，禁止编造（brief §0.2）。
pub const DEFAULT_USER_AGENT: &str = "GlowReading/2.1 (+local desktop client)";

/// 出网策略。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum NetworkPolicy {
    /// 生产：仅 HTTPS，拒私网/环回/链路本地/元数据地址。
    #[default]
    Production,
    /// 仅测试/dev：在生产规则之上额外允许 `http://127.0.0.1` / `http://localhost` / `http://[::1]`。
    DevLoopback,
    /// 用户在「OPDS 书源」里**显式确认条款**后自己添加的自建书源主机
    /// （Calibre-Web / Komga / Kavita 常见部署在家庭 LAN 的 `http://192.168.x`）。
    ///
    /// 只放宽**这一台主机**：允许明文 http，允许该主机解析出的私网/环回地址；
    /// 跳到任何其它主机（含重定向）一律拒绝；链路本地与云元数据地址始终拒绝。
    /// 书海的在线 provider 永远使用 [`NetworkPolicy::Production`]，不受此放宽影响。
    UserFeed { allowed_host: String },
}

impl NetworkPolicy {
    /// 为用户已确认的自建书源地址构造策略（host 取自 URL，含端口时保留主机名部分）。
    pub fn for_user_feed(url: &str) -> Result<Self> {
        let parsed = parse_remote_url(url)?;
        Ok(NetworkPolicy::UserFeed {
            allowed_host: parsed.host,
        })
    }

    /// 是否允许明文 HTTP（dev 回环，或用户已确认的自建书源主机）。
    fn allows_plain_http(&self) -> bool {
        matches!(
            self,
            NetworkPolicy::DevLoopback | NetworkPolicy::UserFeed { .. }
        )
    }

    /// 是否允许环回地址。
    fn allows_loopback(&self) -> bool {
        matches!(
            self,
            NetworkPolicy::DevLoopback | NetworkPolicy::UserFeed { .. }
        )
    }

    /// 是否允许私网地址（仅用户已确认的自建书源主机）。
    fn allows_private(&self) -> bool {
        matches!(self, NetworkPolicy::UserFeed { .. })
    }

    /// 该策略是否只允许某一台主机。
    fn allowed_host(&self) -> Option<&str> {
        match self {
            NetworkPolicy::UserFeed { allowed_host } => Some(allowed_host.as_str()),
            _ => None,
        }
    }
}

/// 解析后的远程 URL（仅 http/https）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteUrl {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    /// 起始为 `/` 的 path + query。
    pub path: String,
}

impl RemoteUrl {
    /// `scheme://host[:port]`，用于拼接相对地址。
    pub fn origin(&self) -> String {
        let default_port = if self.scheme == "https" { 443 } else { 80 };
        if self.port == default_port {
            format!("{}://{}", self.scheme, self.host)
        } else {
            format!("{}://{}:{}", self.scheme, self.host, self.port)
        }
    }
}

fn blocked_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()                       // 127.0.0.0/8
        || ip.is_private()                 // 10/8、172.16/12、192.168/16
        || ip.is_link_local()              // 169.254/16（含 169.254.169.254 元数据）
        || ip.is_unspecified()             // 0.0.0.0
        || ip.is_broadcast()
        || ip.is_multicast()               // 224.0.0.0/4
        || o[0] == 100 && (o[1] & 0b1100_0000) == 64 // 100.64.0.0/10（CGNAT）
        || o[0] == 192 && o[1] == 0 && o[2] == 0 // 192.0.0.0/24（IETF 协议保留）
        // 注意：**不**封 198.18.0.0/15。它是 Clash / Surge / sing-box 等代理的默认
        // fake-IP 段（fake-ip-range 198.18.0.1/16）；在开代理的机器上，本机 DNS 对
        // 任何公网域名都会返回这个段的地址，封掉它等于把整台机器的联网全部拒掉。
        // 该段既不是私网、也不是环回/链路本地/元数据地址，不构成 SSRF 面。
        || o[0] >= 240 // 240.0.0.0/4 保留
}

fn blocked_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return blocked_v4(v4);
    }
    if let Some(v4) = embedded_v4(ip) {
        return blocked_v4(v4);
    }
    let seg = ip.segments();
    ip.is_loopback()      // ::1
        || ip.is_unspecified() // ::
        || ip.is_multicast()   // ff00::/8
        || (seg[0] & 0xfe00) == 0xfc00 // fc00::/7 唯一本地
        || (seg[0] & 0xffc0) == 0xfe80 // fe80::/10 链路本地
}

/// 6to4（`2002::/16`）与 NAT64（`64:ff9b::/96`）内嵌的 IPv4；非这两类前缀时返回 `None`。
///
/// [`blocked_v6`] 与 [`ip_is_fake_ip`] 共用，保证两者的判定口径一致。
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let seg = ip.segments();
    if seg[0] == 0x2002 {
        return Some(Ipv4Addr::new(
            (seg[1] >> 8) as u8,
            (seg[1] & 0xff) as u8,
            (seg[2] >> 8) as u8,
            (seg[2] & 0xff) as u8,
        ));
    }
    if seg[0] == 0x0064 && seg[1] == 0xff9b {
        return Some(Ipv4Addr::new(
            (seg[6] >> 8) as u8,
            (seg[6] & 0xff) as u8,
            (seg[7] >> 8) as u8,
            (seg[7] & 0xff) as u8,
        ));
    }
    None
}

/// 该 IP 是否属于必须拒绝的私网/环回/链路本地/元数据/保留地址。
pub fn ip_is_blocked(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => blocked_v4(v4),
        IpAddr::V6(v6) => blocked_v6(v6),
    }
}

/// 始终拒绝的地址：链路本地（含 169.254.169.254 / fe80::/10 云元数据）、未指定、广播、
/// 组播与保留段。用户自建书源策略也不放宽这一组。
pub fn ip_is_always_blocked(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || (o[0] == 192 && o[1] == 0 && o[2] == 0)
                || o[0] >= 240
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_always_blocked(IpAddr::V4(v4));
            }
            let seg = v6.segments();
            v6.is_unspecified()
                || v6.is_multicast()
                || (seg[0] & 0xffc0) == 0xfe80
                || (seg[0] == 0x2002
                    && ip_is_always_blocked(IpAddr::V4(Ipv4Addr::new(
                        (seg[1] >> 8) as u8,
                        (seg[1] & 0xff) as u8,
                        (seg[2] >> 8) as u8,
                        (seg[2] & 0xff) as u8,
                    ))))
        }
    }
}

/// 用户自建书源主机允许的「家庭/私有网络」地址：环回、RFC1918、CGNAT（含 Tailscale）、
/// IPv6 唯一本地。不含链路本地与元数据地址。
pub fn ip_is_private_network(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_loopback() || v4.is_private() || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_private_network(IpAddr::V4(v4));
            }
            let seg = v6.segments();
            v6.is_loopback() || (seg[0] & 0xfe00) == 0xfc00
        }
    }
}

/// 代理 fake-IP 段（Clash / Surge / sing-box 的默认 `fake-ip-range`）。
///
/// 只有「开代理 + 解析结果落在此段」才放行；该段本身不是私网 / 环回 / 链路本地 /
/// 元数据地址，因此放行不构成 SSRF 面。
pub fn ip_is_fake_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            o[0] == 198 && (o[1] & 0xfe) == 18 // 198.18.0.0/15
        }
        // IPv4 映射、6to4（2002::/16）与 NAT64（64:ff9b::/96）一律按内嵌的 IPv4 判定
        // （与 `blocked_v6` 口径一致）。
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .or_else(|| embedded_v4(v6))
            .map(|v4| ip_is_fake_ip(IpAddr::V4(v4)))
            .unwrap_or(false),
    }
}

/// 在给定策略下该 IP 是否允许出网。
pub fn ip_allowed(ip: IpAddr, policy: &NetworkPolicy) -> bool {
    if policy.allows_loopback() && ip.is_loopback() {
        return true;
    }
    if policy.allows_private() && ip_is_private_network(ip) && !ip_is_always_blocked(ip) {
        return true;
    }
    !ip_is_blocked(ip)
}

/// 解析 URL（不做 DNS），仅接受 http/https。
pub fn parse_remote_url(url: &str) -> Result<RemoteUrl> {
    let trimmed = url.trim();
    ensure!(
        !trimmed.is_empty(),
        "地址为空，请填写完整的书源或下载链接。"
    );
    ensure!(
        trimmed.len() <= MAX_URL_LENGTH,
        "地址过长（最多 {MAX_URL_LENGTH} 个字符），请检查是否粘贴了多余内容。"
    );
    ensure!(
        !trimmed.chars().any(|c| c.is_control() || c.is_whitespace()),
        "地址包含空格或控制字符，请删除后重试。"
    );
    let Some(scheme_end) = trimmed.find("://") else {
        // 显式点名最常见的危险协议，给出可执行提示。
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("javascript:") {
            bail!("已拒绝 javascript: 脚本地址，只允许 https:// 链接。");
        }
        if lower.starts_with("file:") {
            bail!("已拒绝 file: 本地文件地址，只允许 https:// 链接。");
        }
        if lower.starts_with("data:") {
            bail!("已拒绝 data: 内联数据地址，只允许 https:// 链接。");
        }
        bail!("地址必须以 https:// 开头（当前不是有效的网络链接）。");
    };
    let scheme = trimmed[..scheme_end].to_ascii_lowercase();
    ensure!(
        scheme == "https" || scheme == "http",
        "已拒绝 {scheme}: 协议，只允许 https:// 链接。"
    );
    let rest = &trimmed[scheme_end + 3..];
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].to_owned()),
        None => (rest, "/".to_owned()),
    };
    ensure!(
        !authority.contains('@'),
        "地址包含用户名或密码，本应用不代存任何第三方凭据，请改用不含凭据的链接。"
    );
    let (host, port_text) = if let Some(stripped) = authority.strip_prefix('[') {
        let Some(close) = stripped.find(']') else {
            bail!("IPv6 地址格式不正确，缺少右方括号。");
        };
        let host = &stripped[..close];
        let tail = &stripped[close + 1..];
        let port = tail.strip_prefix(':');
        ensure!(
            tail.is_empty() || port.is_some(),
            "IPv6 地址后的端口格式不正确。"
        );
        (host.to_owned(), port)
    } else {
        match authority.rsplit_once(':') {
            Some((host, port)) => (host.to_owned(), Some(port)),
            None => (authority.to_owned(), None),
        }
    };
    ensure!(!host.is_empty(), "地址缺少主机名，请检查链接是否完整。");
    ensure!(
        host.chars().all(|c| c.is_ascii_alphanumeric()
            || c == '.'
            || c == '-'
            || c == '_'
            || c == ':'),
        "主机名包含非法字符，请检查链接是否完整。"
    );
    let port = match port_text {
        Some(text) => text
            .parse::<u16>()
            .map_err(|_| anyhow!("端口号无效，请检查链接是否完整。"))?,
        None => {
            if scheme == "https" {
                443
            } else {
                80
            }
        }
    };
    ensure!(port != 0, "端口号无效，请检查链接是否完整。");
    Ok(RemoteUrl {
        scheme,
        host: host.to_ascii_lowercase(),
        port,
        path,
    })
}

/// 解析主机名（含字面量 IP）到 IP 列表。
pub fn resolve_host(host: &str, port: u16) -> Result<Vec<IpAddr>> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(vec![ip]);
    }
    let addrs = (host, port).to_socket_addrs().map_err(|_| {
        anyhow!("无法解析主机名「{host}」，请检查网络连接或确认该地址是否仍然有效。")
    })?;
    let ips: Vec<IpAddr> = addrs.map(|a| a.ip()).collect();
    ensure!(
        !ips.is_empty(),
        "无法解析主机名「{host}」，请检查网络连接或确认该地址是否仍然有效。"
    );
    Ok(ips)
}

/// 系统是否配置了出网代理（环境变量或 Windows 系统代理）。
///
/// 开代理时 reqwest 会把**主机名**交给代理去解析/连接，本机 DNS 的结果并不是真正会被
/// 连接的地址；Clash / Surge 等还会用 fake-IP 把所有域名映射到 `198.18.0.0/15`。
///
/// 因此本函数**只**用于「解析结果恰好落在 fake-IP 段」这一种情况的放行：
/// 私网 / 环回 / 链路本地 / 元数据地址**仍然无条件拒绝**（见 [`ip_is_fake_ip`] 与
/// [`ip_allowed`]）。字面量 IP 校验、协议校验、逐跳重验同样全部保留。
pub fn system_proxy_configured() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| {
        for key in [
            "HTTPS_PROXY",
            "https_proxy",
            "HTTP_PROXY",
            "http_proxy",
            "ALL_PROXY",
            "all_proxy",
        ] {
            if std::env::var(key)
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false)
            {
                return true;
            }
        }
        #[cfg(target_os = "windows")]
        {
            const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
            if let Ok(out) = std::process::Command::new("reg")
                .args(["query", KEY, "/v", "ProxyEnable"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                if text.contains("proxyenable") && text.contains("0x1") {
                    return true;
                }
            }
            if let Ok(out) = std::process::Command::new("reg")
                .args(["query", KEY, "/v", "AutoConfigURL"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                if text.contains("autoconfigurl") && text.contains("http") {
                    return true;
                }
            }
        }
        false
    })
}

/// `GLOW_TRUST_PROXY_DNS` 的取值解析（纯函数，便于单测）。
///
/// 仅 `1` / `true` / `yes`（大小写不敏感、去空白）为真；其余（含未设置）一律为假。
pub fn trust_proxy_dns_from(value: Option<&str>) -> bool {
    value
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes"))
}

/// 用户是否显式开启「信任代理侧 DNS」开关（环境变量 `GLOW_TRUST_PROXY_DNS`，`OnceLock` 缓存）。
///
/// 开代理时本机 DNS 的结果并不是真正会被连接的地址；部分部署把代理的 `fake-ip-range`
/// 配成了私网段（例如 `10.0.0.0/8`），此时默认规则会把**所有**域名都拒掉。开启本开关后，
/// [`validate_remote_url`] 在**已配置代理**的前提下跳过「解析结果 IP」这一道校验；
/// 字面量 IP、协议、逐跳重验、主机白名单与 UserFeed 主机钉住全部保留。
pub fn trust_proxy_dns() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE
        .get_or_init(|| trust_proxy_dns_from(std::env::var("GLOW_TRUST_PROXY_DNS").ok().as_deref()))
}

/// 「本机 DNS 解析出的 IP」是否放行（纯函数：四个参数全部显式传入，不依赖宿主环境）。
///
/// - `trust_proxy_dns && proxy_configured`：跳过这道校验（主机名交给代理解析）。
/// - 否则保持默认：开代理时只有落在 [`ip_is_fake_ip`] 的解析结果放行，其余按 [`ip_allowed`]。
pub fn resolved_ip_allowed(
    ip: IpAddr,
    policy: &NetworkPolicy,
    proxy_configured: bool,
    trust_proxy_dns: bool,
) -> bool {
    if trust_proxy_dns && proxy_configured {
        return true;
    }
    if proxy_configured && ip_is_fake_ip(ip) {
        return true;
    }
    ip_allowed(ip, policy)
}

/// 校验远程地址：协议 / 长度 / 字符 / 主机解析结果（SSRF）。
pub fn validate_remote_url(url: &str, policy: &NetworkPolicy) -> Result<RemoteUrl> {
    let parsed = parse_remote_url(url)?;
    // 用户自建书源策略只放宽**用户确认的那一台主机**；任何其它主机（含重定向跳过去的）一律拒绝。
    if let Some(allowed) = policy.allowed_host() {
        ensure!(
            parsed.host.eq_ignore_ascii_case(allowed),
            "已拒绝跳转到其它主机「{}」：自建书源只允许访问你添加的「{}」。",
            parsed.host,
            allowed
        );
    }
    // 字面量 IP 先判内网/保留地址（无需 DNS，且报错更准确）。
    if let Ok(ip) = parsed.host.parse::<IpAddr>() {
        ensure!(
            ip_allowed(ip, policy),
            "已拒绝访问内网或保留地址（{ip}），该链接可能指向本机或私有网络。"
        );
    }
    if parsed.scheme == "http" {
        ensure!(
            policy.allows_plain_http(),
            "只允许 https:// 链接；明文 http:// 已被拒绝（自建书源请启用 HTTPS）。"
        );
        if policy.allowed_host().is_none() {
            let loopback_host = parsed.host == "localhost"
                || parsed.host.ends_with(".localhost")
                || parsed
                    .host
                    .parse::<IpAddr>()
                    .map(|ip| ip.is_loopback())
                    .unwrap_or(false);
            ensure!(
                loopback_host,
                "只允许 https:// 链接；明文 http:// 仅在开发回环（127.0.0.1 / localhost）下允许。"
            );
        }
    }
    let is_loopback_name = parsed.host == "localhost" || parsed.host.ends_with(".localhost");
    let ips = if is_loopback_name && policy.allows_loopback() {
        // dev 回环：localhost 直接视为环回，避免离线环境下解析失败。
        vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]
    } else if parsed.host.parse::<IpAddr>().is_ok() {
        Vec::new()
    } else {
        resolve_host(&parsed.host, parsed.port)?
    };
    // 代理 fake-IP：开代理时本机 DNS 结果不是实际连接地址，但**只在解析结果落在
    // fake-IP 段时**放行；私网/环回/链路本地/元数据仍然无条件拒绝。
    // `GLOW_TRUST_PROXY_DNS` 开关开启且已配置代理时，整道「解析结果 IP」校验跳过
    // （见 [`resolved_ip_allowed`]）；字面量 IP、协议、逐跳重验与主机钉住不受影响。
    let proxy_configured = system_proxy_configured();
    let trust_proxy_dns = trust_proxy_dns();
    for ip in ips {
        ensure!(
            resolved_ip_allowed(ip, policy, proxy_configured, trust_proxy_dns),
            "已拒绝访问内网或保留地址（{ip}），该链接可能指向本机或私有网络。"
        );
    }
    Ok(parsed)
}

/// 把重定向 `Location` 解析为绝对地址（相对地址按 base 解析）。
pub fn join_url(base: &str, href: &str) -> Result<String> {
    let href = href.trim();
    ensure!(!href.is_empty(), "服务器返回了空的重定向地址，已中止请求。");
    if href.contains("://") {
        return Ok(href.to_owned());
    }
    let parsed = parse_remote_url(base)?;
    if let Some(rest) = href.strip_prefix("//") {
        return Ok(format!("{}://{}", parsed.scheme, rest));
    }
    if href.starts_with('/') {
        return Ok(format!("{}{}", parsed.origin(), href));
    }
    let dir = match parsed.path.rfind('/') {
        Some(idx) => &parsed.path[..=idx],
        None => "/",
    };
    Ok(format!("{}{}{}", parsed.origin(), dir, href))
}

/// 期望的响应类型：决定 Content-Type 白名单与魔数校验。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExpectKind {
    /// 只做大小与状态校验（不校验 Content-Type / 魔数）。
    #[default]
    Any,
    /// 文本（HTML / XML / JSON 等）。
    Text,
    /// JSON。
    Json,
    /// XML / OPDS Atom。
    Xml,
    /// CSV 目录。
    Csv,
    /// EPUB（ZIP 魔数 + mimetype 首项 + 拒加密/DRM）。
    Epub,
    /// PDF（`%PDF-` 魔数）。
    Pdf,
}

fn content_type_allowed(expect: ExpectKind, content_type: &str) -> bool {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if mime.is_empty() {
        return false;
    }
    let allowed: &[&str] = match expect {
        ExpectKind::Any => return true,
        ExpectKind::Text => &[
            "text/",
            "application/xml",
            "application/xhtml+xml",
            "application/json",
        ],
        ExpectKind::Json => &["application/json", "text/json", "application/problem+json"],
        ExpectKind::Xml => &[
            "application/atom+xml",
            "application/xml",
            "text/xml",
            "application/xhtml+xml",
            "application/opds+json",
        ],
        ExpectKind::Csv => &["text/csv", "application/csv", "text/plain"],
        ExpectKind::Epub => &[
            "application/epub+zip",
            "application/zip",
            "application/octet-stream",
            "binary/octet-stream",
        ],
        ExpectKind::Pdf => &["application/pdf", "application/octet-stream"],
    };
    allowed
        .iter()
        .any(|prefix| mime == *prefix || (prefix.ends_with('/') && mime.starts_with(prefix)))
}

/// 取数选项。
#[derive(Debug, Clone)]
pub struct GuardedRequest {
    pub user_agent: String,
    pub accept: Option<String>,
    pub expect: ExpectKind,
    pub max_bytes: u64,
}

impl Default for GuardedRequest {
    fn default() -> Self {
        Self {
            user_agent: DEFAULT_USER_AGENT.to_owned(),
            accept: None,
            expect: ExpectKind::Any,
            max_bytes: MAX_SINGLE_FILE_BYTES,
        }
    }
}

/// 加固通道的响应（任何最终状态码都会返回，由调用方决定语义）。
#[derive(Debug, Clone)]
pub struct GuardedResponse {
    pub status: u16,
    pub final_url: String,
    pub content_type: String,
    pub retry_after_secs: Option<u64>,
    pub body: Vec<u8>,
    /// 实际跟随的重定向跳数。
    pub hops: usize,
}

impl GuardedResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// 按 UTF-8（失败回退 GB18030）解码为文本。
    pub fn text(&self) -> String {
        match std::str::from_utf8(&self.body) {
            Ok(text) => text.trim_start_matches('\u{feff}').to_owned(),
            Err(_) => {
                let (decoded, _, _) = encoding_rs::GB18030.decode(&self.body);
                decoded.into_owned()
            }
        }
    }
}

struct RawResponse {
    status: u16,
    content_type: String,
    location: Option<String>,
    retry_after_secs: Option<u64>,
    body: Vec<u8>,
}

fn is_redirect(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn parse_retry_after(value: &str) -> Option<u64> {
    let trimmed = value.trim();
    trimmed.parse::<u64>().ok().or_else(|| {
        // HTTP-date 形式：保守退避 60 秒。
        (!trimmed.is_empty()).then_some(60)
    })
}

/// 统一的加固取数入口。
pub fn guarded_get(
    url: &str,
    policy: &NetworkPolicy,
    opts: &GuardedRequest,
) -> Result<GuardedResponse> {
    let started = std::time::Instant::now();
    let mut current = url.trim().to_owned();
    let mut hops = 0usize;
    loop {
        // 每一跳都重新校验 scheme / host / DNS 解析结果。
        validate_remote_url(&current, policy)?;
        let elapsed = started.elapsed();
        let remaining = TOTAL_TIMEOUT.checked_sub(elapsed).unwrap_or_default();
        ensure!(
            !remaining.is_zero(),
            "取数总耗时已超过 {} 秒上限，请检查网络后重试。",
            TOTAL_TIMEOUT.as_secs()
        );
        let raw = send_once(&current, opts, remaining)?;
        if is_redirect(raw.status) {
            let Some(location) = raw.location.clone() else {
                bail!(
                    "服务器返回 HTTP {} 重定向但缺少目标地址，已中止请求。",
                    raw.status
                );
            };
            if hops >= MAX_REDIRECTS {
                bail!(
                    "重定向次数超过 {MAX_REDIRECTS} 次上限，已拒绝继续跟随（可能存在跳转陷阱）。"
                );
            }
            current = join_url(&current, &location)?;
            hops += 1;
            continue;
        }
        let response = GuardedResponse {
            status: raw.status,
            final_url: current,
            content_type: raw.content_type,
            retry_after_secs: raw.retry_after_secs,
            body: raw.body,
            hops,
        };
        if response.is_success() {
            verify_payload(&response, opts)?;
        }
        return Ok(response);
    }
}

/// 校验成功响应的 Content-Type 白名单与魔数。
fn verify_payload(response: &GuardedResponse, opts: &GuardedRequest) -> Result<()> {
    if opts.expect == ExpectKind::Any {
        return Ok(());
    }
    ensure!(
        content_type_allowed(opts.expect, &response.content_type),
        "服务器返回的类型是「{}」，与预期的内容不符，已拒绝（可能是错误页或伪装文件）。",
        if response.content_type.trim().is_empty() {
            "未声明"
        } else {
            response.content_type.trim()
        }
    );
    match opts.expect {
        ExpectKind::Any => Ok(()),
        ExpectKind::Text | ExpectKind::Csv => Ok(()),
        ExpectKind::Json => {
            let text = response.text();
            let first = text.trim_start().chars().next();
            ensure!(
                matches!(first, Some('{') | Some('[')),
                "服务器返回的内容不是有效的 JSON（缺少 {{ 或 [ 起始），上游接口可能已变更。"
            );
            Ok(())
        }
        ExpectKind::Xml => {
            let text = response.text();
            let head = text.trim_start();
            ensure!(
                head.starts_with('<'),
                "服务器返回的内容不是有效的 XML/OPDS 目录，上游接口可能已变更。"
            );
            Ok(())
        }
        ExpectKind::Epub => verify_epub_bytes(&response.body),
        ExpectKind::Pdf => verify_pdf_bytes(&response.body),
    }
}

/// PDF 魔数校验。
pub fn verify_pdf_bytes(bytes: &[u8]) -> Result<()> {
    ensure!(
        bytes.starts_with(b"%PDF-"),
        "下载到的文件不是有效的 PDF（缺少 %PDF- 文件头），已拒绝入库。"
    );
    Ok(())
}

/// EPUB 校验：ZIP 魔数 + `mimetype` 首项 + 容器 + 拒加密/DRM + 解压总量上限。
pub fn verify_epub_bytes(bytes: &[u8]) -> Result<()> {
    ensure!(
        bytes.len() as u64 <= MAX_SINGLE_FILE_BYTES,
        "EPUB 文件超过 {} MB 上限，已拒绝下载。",
        MAX_SINGLE_FILE_BYTES / (1024 * 1024)
    );
    ensure!(
        bytes.starts_with(b"PK\x03\x04"),
        "下载到的文件不是有效的 EPUB（缺少 ZIP 文件头 PK\\x03\\x04），已拒绝入库。"
    );
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|_| anyhow!("下载到的文件不是有效的 EPUB（压缩包结构损坏），已拒绝入库。"))?;
    ensure!(!zip.is_empty(), "下载到的 EPUB 是空压缩包，已拒绝入库。");
    {
        let first = zip
            .by_index(0)
            .map_err(|_| anyhow!("下载到的 EPUB 结构损坏，已拒绝入库。"))?;
        ensure!(
            first.name() == "mimetype",
            "下载到的文件不是标准 EPUB（首个条目不是 mimetype），已拒绝入库。"
        );
    }
    let mut total_unpacked = 0u64;
    let mut has_container = false;
    for i in 0..zip.len() {
        let entry = zip
            .by_index(i)
            .map_err(|_| anyhow!("下载到的 EPUB 结构损坏，已拒绝入库。"))?;
        let name = entry.name().trim_end_matches('/').to_owned();
        if name == "META-INF/encryption.xml" {
            bail!(
                "该 EPUB 含加密或 DRM 保护（META-INF/encryption.xml），本应用不破解 DRM，已拒绝入库。"
            );
        }
        if name == "META-INF/container.xml" {
            has_container = true;
        }
        let size = entry.size();
        ensure!(
            size <= MAX_SINGLE_FILE_BYTES,
            "EPUB 内单个文件超过 {} MB 上限，已拒绝入库。",
            MAX_SINGLE_FILE_BYTES / (1024 * 1024)
        );
        total_unpacked = total_unpacked.saturating_add(size);
        ensure!(
            total_unpacked <= MAX_UNPACKED_BYTES,
            "EPUB 解压后总量超过 {} MB 上限，已拒绝入库。",
            MAX_UNPACKED_BYTES / (1024 * 1024)
        );
        if name == "META-INF/rights.xml" {
            let mut buf = Vec::new();
            let mut limited = entry.take(64 * 1024);
            let _ = limited.read_to_end(&mut buf);
            let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
            ensure!(
                !text.contains("encrypt"),
                "该 EPUB 的权利声明指向加密内容（META-INF/rights.xml），本应用不破解 DRM，已拒绝入库。"
            );
        }
    }
    ensure!(
        has_container,
        "下载到的 EPUB 缺少 META-INF/container.xml，不是有效的 EPUB，已拒绝入库。"
    );
    {
        let mut mimetype = Vec::new();
        let entry = zip
            .by_name("mimetype")
            .map_err(|_| anyhow!("下载到的 EPUB 缺少 mimetype 声明，已拒绝入库。"))?;
        let _ = entry.take(64).read_to_end(&mut mimetype);
        ensure!(
            mimetype.starts_with(b"application/epub+zip"),
            "下载到的文件声明的类型不是 application/epub+zip，不是有效的 EPUB，已拒绝入库。"
        );
    }
    Ok(())
}

#[cfg(feature = "network")]
fn send_once(url: &str, opts: &GuardedRequest, budget: Duration) -> Result<RawResponse> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(budget)
        .user_agent(opts.user_agent.clone())
        .build()
        .map_err(|_| anyhow!("无法初始化网络客户端，请重启应用后重试。"))?;
    let mut request = client.get(url);
    if let Some(accept) = &opts.accept {
        request = request.header(reqwest::header::ACCEPT, accept);
    }
    let mut response = request
        .send()
        .map_err(|err| friendly_request_error(url, err.is_timeout(), err.is_connect()))?;
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let retry_after_secs = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_retry_after);
    if let Some(len) = response.content_length() {
        ensure!(
            len <= opts.max_bytes,
            "文件大小 {} MB 超过 {} MB 上限，已拒绝下载。",
            len / (1024 * 1024),
            opts.max_bytes / (1024 * 1024)
        );
    }
    // 流式读取：读到第 max+1 字节立即判超限，绝不先全量缓冲。
    let mut body = Vec::new();
    let mut limited = (&mut response).take(opts.max_bytes + 1);
    limited
        .read_to_end(&mut body)
        .map_err(|_| anyhow!("读取响应时网络中断，请检查连接后重试。"))?;
    ensure!(
        body.len() as u64 <= opts.max_bytes,
        "文件超过 {} MB 上限，已在流式读取到第 {} 字节时中止下载。",
        opts.max_bytes / (1024 * 1024),
        opts.max_bytes + 1
    );
    Ok(RawResponse {
        status,
        content_type,
        location,
        retry_after_secs,
        body,
    })
}

#[cfg(not(feature = "network"))]
fn send_once(_url: &str, _opts: &GuardedRequest, _budget: Duration) -> Result<RawResponse> {
    bail!(
        "当前构建未启用网络功能（缺少 network feature），无法联网取数。请使用带网络功能的桌面版本。"
    )
}

#[cfg_attr(not(feature = "network"), allow(dead_code))]
fn friendly_request_error(url: &str, is_timeout: bool, is_connect: bool) -> anyhow::Error {
    let host = parse_remote_url(url)
        .map(|u| u.host)
        .unwrap_or_else(|_| "该服务器".to_owned());
    if is_timeout {
        anyhow!(
            "连接「{host}」超时（连接 {CONNECT_TIMEOUT:?} / 总 {TOTAL_TIMEOUT:?} 上限），请检查网络后重试。"
        )
    } else if is_connect {
        anyhow!("无法连接到「{host}」，请确认地址无误且该服务正在运行。")
    } else {
        anyhow!("向「{host}」取数失败，连接被中断或被对方拒绝，请稍后重试。")
    }
}

/// 可达性探测：走加固通道做一次有上限的 GET（HEAD 在多数 OPDS 服务上不可靠）。
pub fn probe_url(
    url: &str,
    policy: &NetworkPolicy,
    opts: &GuardedRequest,
) -> Result<GuardedResponse> {
    let mut probe_opts = opts.clone();
    probe_opts.max_bytes = probe_opts.max_bytes.min(8 * 1024 * 1024);
    let response = guarded_get(url, policy, &probe_opts)?;
    ensure!(
        response.status < 400,
        "该地址返回 HTTP {}，请确认书源地址是否正确、是否需要登录。",
        response.status
    );
    Ok(response)
}

#[cfg(test)]
pub(crate) mod stub {
    //! 仅供本 crate 单测使用的回环 HTTP stub（`std::net::TcpListener`，无第三方依赖）。

    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;

    #[derive(Debug, Clone)]
    pub(crate) struct StubResponse {
        pub status: u16,
        pub content_type: String,
        pub headers: Vec<(String, String)>,
        pub body: Vec<u8>,
        /// 仅当请求的 query 包含该子串时才命中（便于区分同一路径的不同 API 参数）。
        pub match_query: Option<String>,
    }

    impl StubResponse {
        pub fn ok(content_type: &str, body: Vec<u8>) -> Self {
            Self {
                status: 200,
                content_type: content_type.to_owned(),
                headers: vec![],
                body,
                match_query: None,
            }
        }

        pub fn status(code: u16, content_type: &str, body: Vec<u8>) -> Self {
            Self {
                status: code,
                content_type: content_type.to_owned(),
                headers: vec![],
                body,
                match_query: None,
            }
        }

        pub fn redirect(code: u16, location: &str) -> Self {
            Self {
                status: code,
                content_type: "text/plain".to_owned(),
                headers: vec![("Location".to_owned(), location.to_owned())],
                body: Vec::new(),
                match_query: None,
            }
        }

        pub fn with_header(mut self, name: &str, value: &str) -> Self {
            self.headers.push((name.to_owned(), value.to_owned()));
            self
        }

        pub fn with_query(mut self, needle: &str) -> Self {
            self.match_query = Some(needle.to_owned());
            self
        }
    }

    #[derive(Default)]
    struct StubState {
        routes: Vec<(String, StubResponse)>,
        counts: HashMap<String, usize>,
        written: HashMap<String, u64>,
        total: usize,
        shutdown: bool,
    }

    pub(crate) struct StubServer {
        addr: SocketAddr,
        state: Arc<Mutex<StubState>>,
        _handle: Option<JoinHandle<()>>,
    }

    impl StubServer {
        pub fn start(routes: Vec<(String, StubResponse)>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("绑定回环端口失败");
            let addr = listener.local_addr().expect("读取回环端口失败");
            let state = Arc::new(Mutex::new(StubState {
                routes,
                ..StubState::default()
            }));
            let thread_state = Arc::clone(&state);
            let handle = std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { break };
                    if thread_state.lock().unwrap().shutdown {
                        break;
                    }
                    serve_one(stream, &thread_state);
                }
            });
            Self {
                addr,
                state,
                _handle: Some(handle),
            }
        }

        pub fn url(&self, path: &str) -> String {
            format!("http://{}{}", self.addr, path)
        }

        pub fn count(&self, path: &str) -> usize {
            self.state
                .lock()
                .unwrap()
                .counts
                .get(path)
                .copied()
                .unwrap_or(0)
        }

        pub fn total(&self) -> usize {
            self.state.lock().unwrap().total
        }

        pub fn bytes_written(&self, path: &str) -> u64 {
            self.state
                .lock()
                .unwrap()
                .written
                .get(path)
                .copied()
                .unwrap_or(0)
        }
    }

    impl Drop for StubServer {
        fn drop(&mut self) {
            self.state.lock().unwrap().shutdown = true;
            let _ = TcpStream::connect(self.addr);
        }
    }

    fn serve_one(mut stream: TcpStream, state: &Arc<Mutex<StubState>>) {
        let mut head: Vec<u8> = Vec::with_capacity(1024);
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") && head.len() < 16 * 1024 {
            match stream.read(&mut byte) {
                Ok(0) | Err(_) => break,
                Ok(_) => head.push(byte[0]),
            }
        }
        let text = String::from_utf8_lossy(&head);
        let target = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("/")
            .to_owned();
        let (path, query) = match target.split_once('?') {
            Some((path, query)) => (path.to_owned(), query.to_owned()),
            None => (target.clone(), String::new()),
        };
        let route = {
            let mut guard = state.lock().unwrap();
            guard.total += 1;
            *guard.counts.entry(path.clone()).or_insert(0) += 1;
            guard
                .routes
                .iter()
                .find(|(route_path, response)| {
                    route_path.as_str() == path.as_str()
                        && response
                            .match_query
                            .as_ref()
                            .is_none_or(|needle| query.contains(needle.as_str()))
                })
                .map(|(_, response)| response.clone())
        };
        let Some(route) = route else {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n");
            return;
        };
        let mut response = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nConnection: close\r\n",
            route.status,
            reason_phrase(route.status),
            route.content_type
        );
        for (name, value) in &route.headers {
            response.push_str(&format!("{name}: {value}\r\n"));
        }
        response.push_str("\r\n");
        let mut written = 0u64;
        if stream.write_all(response.as_bytes()).is_err() {
            return;
        }
        // 分块写出：客户端一旦中止（流式上限），后续写入失败并停止累计。
        for chunk in route.body.chunks(64 * 1024) {
            match stream.write(chunk) {
                Ok(0) => break,
                Ok(n) => written += n as u64,
                Err(_) => break,
            }
        }
        let _ = stream.flush();
        state.lock().unwrap().written.insert(path, written);
    }

    fn reason_phrase(status: u16) -> &'static str {
        match status {
            200 => "OK",
            301 => "Moved Permanently",
            302 => "Found",
            307 => "Temporary Redirect",
            308 => "Permanent Redirect",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            429 => "Too Many Requests",
            500 => "Internal Server Error",
            503 => "Service Unavailable",
            _ => "Status",
        }
    }

    pub(crate) fn container_xml() -> &'static str {
        r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#
    }

    pub(crate) fn opf_xml() -> &'static str {
        r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>t</dc:title><dc:creator>a</dc:creator><dc:language>zh-CN</dc:language></metadata><manifest><item id="c0" href="c0.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c0"/></spine></package>"#
    }

    /// 构造 EPUB 字节：按顺序写入条目，`deflate` 决定是否压缩。
    pub(crate) fn build_epub(files: &[(&str, Vec<u8>, bool)]) -> Vec<u8> {
        use zip::write::SimpleFileOptions;
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data, deflate) in files {
            let method = if *deflate {
                zip::CompressionMethod::Deflated
            } else {
                zip::CompressionMethod::Stored
            };
            writer
                .start_file(
                    (*name).to_owned(),
                    SimpleFileOptions::default().compression_method(method),
                )
                .unwrap();
            std::io::Write::write_all(&mut writer, data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    /// 构造「解压总量超过上限」的压缩包：把 `payload` 以不同文件名重复写入 `repeat` 次。
    pub(crate) fn build_unpacked_bomb(payload: &[u8], repeat: usize) -> Vec<u8> {
        use zip::write::SimpleFileOptions;
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        writer
            .start_file(
                "mimetype",
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
        std::io::Write::write_all(&mut writer, b"application/epub+zip").unwrap();
        writer
            .start_file(
                "META-INF/container.xml",
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
        std::io::Write::write_all(&mut writer, container_xml().as_bytes()).unwrap();
        writer
            .start_file(
                "book.opf",
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
            )
            .unwrap();
        std::io::Write::write_all(&mut writer, opf_xml().as_bytes()).unwrap();
        for i in 0..repeat {
            writer
                .start_file(
                    format!("bomb-{i}.bin"),
                    SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
            std::io::Write::write_all(&mut writer, payload).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::stub::{self, StubResponse, StubServer};
    use super::*;

    fn production() -> NetworkPolicy {
        NetworkPolicy::Production
    }

    #[test]
    fn hardening_constants_match_quantified_thresholds() {
        assert_eq!(MAX_SINGLE_FILE_BYTES, 32 * 1024 * 1024);
        assert_eq!(MAX_UNPACKED_BYTES, 100 * 1024 * 1024);
        assert_eq!(MAX_REDIRECTS, 3);
        assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(10));
        assert_eq!(TOTAL_TIMEOUT, Duration::from_secs(45));
        assert_eq!(MAX_URL_LENGTH, 2048);
        assert_eq!(
            DEFAULT_USER_AGENT,
            "GlowReading/2.1 (+local desktop client)"
        );
    }

    #[test]
    fn rejects_non_https_and_dangerous_schemes() {
        let err = validate_remote_url("http://example.com/feed", &production()).unwrap_err();
        assert!(err.to_string().contains("只允许 https://"));
        for url in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,<script>1</script>",
        ] {
            assert!(
                validate_remote_url(url, &production()).is_err(),
                "{url} 必须被拒绝"
            );
        }
        // dev 回环才允许明文 http，且仅限环回主机。
        assert!(
            validate_remote_url("http://example.com/feed", &NetworkPolicy::DevLoopback).is_err()
        );
    }

    #[test]
    fn user_feed_policy_only_relaxes_the_acknowledged_host() {
        // 用户显式确认的自建书源：家庭 LAN 的明文 http + 私网地址可用。
        let lan = NetworkPolicy::for_user_feed("http://192.168.1.10:8080/opds").unwrap();
        assert!(validate_remote_url("http://192.168.1.10:8080/opds", &lan).is_ok());
        assert!(validate_remote_url("http://192.168.1.10:8080/books/1.epub", &lan).is_ok());
        // 但跳到任何其它主机一律拒绝（SSRF 仍然成立）。
        assert!(validate_remote_url("http://192.168.1.11:8080/opds", &lan).is_err());
        assert!(validate_remote_url("https://evil.example.com/x", &lan).is_err());
        assert!(validate_remote_url("http://169.254.169.254/latest/meta-data", &lan).is_err());
        // 链路本地 / 元数据 / 保留段始终拒绝。
        assert!(ip_is_always_blocked("169.254.169.254".parse().unwrap()));
        assert!(ip_is_always_blocked("fe80::1".parse().unwrap()));
        assert!(!ip_allowed("169.254.169.254".parse().unwrap(), &lan));
        assert!(!ip_allowed("fe80::1".parse().unwrap(), &lan));
        // 生产策略不受影响：同一地址仍然被拒。
        assert!(validate_remote_url("http://192.168.1.10:8080/opds", &production()).is_err());
        // Tailscale / CGNAT 自建主机可用。
        let tailscale = NetworkPolicy::for_user_feed("http://100.101.102.103:8080/opds").unwrap();
        assert!(validate_remote_url("http://100.101.102.103:8080/opds", &tailscale).is_ok());
    }

    #[test]
    fn proxy_relaxation_only_covers_the_fake_ip_range() {
        // 代理 fake-IP 段本身不是私网/环回/链路本地/元数据地址。
        assert!(ip_is_fake_ip("198.18.0.166".parse().unwrap()));
        assert!(ip_is_fake_ip("198.19.255.254".parse().unwrap()));
        assert!(!ip_is_fake_ip("198.17.255.255".parse().unwrap()));
        assert!(!ip_is_fake_ip("198.20.0.1".parse().unwrap()));
        assert!(!ip_is_fake_ip("10.0.0.1".parse().unwrap()));
        assert!(!ip_is_fake_ip("127.0.0.1".parse().unwrap()));
        assert!(!ip_is_fake_ip("169.254.169.254".parse().unwrap()));
        assert!(!ip_is_fake_ip("fe80::1".parse().unwrap()));
        // 生产策略下，fake-IP 段仍然允许（它不是 SSRF 面）。
        assert!(ip_allowed("198.18.0.166".parse().unwrap(), &production()));
        // 私网/环回/元数据在开代理时也**不会**被放行（放行只看 fake-IP 段）。
        assert!(!ip_allowed("10.0.0.1".parse().unwrap(), &production()));
        assert!(!ip_allowed(
            "169.254.169.254".parse().unwrap(),
            &production()
        ));
    }

    #[test]
    fn fake_ip_range_covers_6to4_and_nat64_embedded_addresses() {
        // 6to4（2002::/16）内嵌 198.18.0.166 → 属于 fake-IP 段。
        assert!(ip_is_fake_ip("2002:c612:00a6::1".parse().unwrap()));
        // NAT64（64:ff9b::/96）内嵌 198.18.0.166。
        assert!(ip_is_fake_ip("64:ff9b::c612:00a6".parse().unwrap()));
        // 内嵌私网地址不属于 fake-IP（并且与 blocked_v6 口径一致地按内嵌地址拒绝）。
        assert!(!ip_is_fake_ip("2002:0a00:0001::1".parse().unwrap()));
        assert!(ip_is_blocked("2002:0a00:0001::1".parse().unwrap()));
        assert!(!ip_is_fake_ip("64:ff9b::0a00:0001".parse().unwrap()));
        // 普通公网 IPv6 不受影响。
        assert!(!ip_is_fake_ip("2001:4860:4860::8888".parse().unwrap()));
    }

    #[test]
    fn trust_proxy_dns_env_values_are_explicit() {
        for value in ["1", "true", "TRUE", " yes ", "Yes"] {
            assert!(trust_proxy_dns_from(Some(value)), "{value} 应为真");
        }
        for value in ["0", "false", "no", "", "on", "1 2", "truex"] {
            assert!(!trust_proxy_dns_from(Some(value)), "{value} 应为假");
        }
        assert!(!trust_proxy_dns_from(None));
        // 进程内 OnceLock 缓存：重复读取必须一致（不依赖宿主环境变量）。
        assert_eq!(trust_proxy_dns(), trust_proxy_dns());
    }

    #[test]
    fn proxy_dns_trust_switch_only_skips_the_resolved_ip_check() {
        let private: IpAddr = "10.0.0.1".parse().unwrap();
        // 开关开 + 已配置代理：解析结果 IP 这道校验跳过。
        assert!(resolved_ip_allowed(private, &production(), true, true));
        // 开关关（默认）：私网解析结果仍然拒绝。
        assert!(!resolved_ip_allowed(private, &production(), true, false));
        // 开关开但没有代理：与默认完全一致。
        assert!(!resolved_ip_allowed(private, &production(), false, true));
        // fake-IP 段的既有放行不受开关影响。
        let fake: IpAddr = "198.18.0.166".parse().unwrap();
        assert!(resolved_ip_allowed(fake, &production(), true, false));
        assert!(resolved_ip_allowed(fake, &production(), false, false));
        // 链路本地 / 元数据在开关打开时也不会被放行到「总是拒绝」之外（ip_is_always_blocked 保留）。
        assert!(ip_is_always_blocked("169.254.169.254".parse().unwrap()));
        // 字面量 IP 校验、协议校验、主机钉住不经过本函数，全部保留。
        assert!(validate_remote_url("https://10.0.0.1/x", &production()).is_err());
        assert!(validate_remote_url("http://example.com/x", &production()).is_err());
        let lan = NetworkPolicy::for_user_feed("http://192.168.1.10:8080/opds").unwrap();
        assert!(validate_remote_url("https://evil.example.com/x", &lan).is_err());
    }

    #[test]
    fn rejects_overlong_and_control_character_urls() {
        let long = format!("https://example.com/{}", "a".repeat(MAX_URL_LENGTH));
        assert!(validate_remote_url(&long, &production()).is_err());
        assert!(validate_remote_url("https://example.com/a b", &production()).is_err());
        assert!(validate_remote_url("https://example.com/\npath", &production()).is_err());
        assert!(validate_remote_url("https://example.com/\u{7}path", &production()).is_err());
        assert!(validate_remote_url("https://user:pw@example.com/x", &production()).is_err());
    }

    #[test]
    fn rejects_private_loopback_link_local_and_metadata_addresses() {
        for host in [
            "127.0.0.1",
            "127.13.2.9",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "[::1]",
            "[fc00::1]",
            "[fd12:3456::1]",
            "[fe80::1]",
            "[::ffff:10.0.0.1]",
            "[::ffff:127.0.0.1]",
        ] {
            let url = format!("https://{host}/opds");
            assert!(
                validate_remote_url(&url, &production()).is_err(),
                "{url} 必须被拒绝（SSRF）"
            );
        }
        // 公网地址在语法层面可通过（不做 DNS 的解析器验证）。
        assert_eq!(
            parse_remote_url("https://example.com/opds").unwrap().port,
            443
        );
        assert!(ip_allowed(
            IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34)),
            &production()
        ));
    }

    #[test]
    fn dev_loopback_allows_only_loopback_http() {
        let dev = NetworkPolicy::DevLoopback;
        assert!(validate_remote_url("http://127.0.0.1:8080/opds", &dev).is_ok());
        assert!(validate_remote_url("http://localhost:8080/opds", &dev).is_ok());
        assert!(validate_remote_url("http://[::1]:8080/opds", &dev).is_ok());
        assert!(validate_remote_url("https://127.0.0.1:8443/opds", &dev).is_ok());
        assert!(validate_remote_url("http://10.0.0.5:8080/opds", &dev).is_err());
        assert!(validate_remote_url("http://192.168.1.9:8080/opds", &dev).is_err());
    }

    #[test]
    fn join_url_resolves_relative_locations() {
        assert_eq!(
            join_url("https://a.example/opds/index.xml", "/books/1.epub").unwrap(),
            "https://a.example/books/1.epub"
        );
        assert_eq!(
            join_url("https://a.example/opds/index.xml", "next.xml").unwrap(),
            "https://a.example/opds/next.xml"
        );
        assert_eq!(
            join_url("https://a.example/opds/index.xml", "//b.example/x").unwrap(),
            "https://b.example/x"
        );
        assert_eq!(
            join_url("https://a.example/opds/index.xml", "https://c.example/y").unwrap(),
            "https://c.example/y"
        );
    }

    fn req(expect: ExpectKind) -> GuardedRequest {
        GuardedRequest {
            expect,
            ..GuardedRequest::default()
        }
    }

    #[test]
    fn follows_up_to_three_redirects_and_revalidates_each_hop() {
        let server = StubServer::start(vec![
            ("/a".into(), StubResponse::redirect(302, "/b")),
            ("/b".into(), StubResponse::redirect(302, "/c")),
            ("/c".into(), StubResponse::redirect(302, "/d")),
            (
                "/d".into(),
                StubResponse::ok("text/plain", b"done".to_vec()),
            ),
        ]);
        let response = guarded_get(
            &server.url("/a"),
            &NetworkPolicy::DevLoopback,
            &req(ExpectKind::Text),
        )
        .unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.hops, 3);
        assert_eq!(response.body, b"done");
        assert_eq!(server.count("/a"), 1);
        assert_eq!(server.count("/d"), 1);
    }

    #[test]
    fn rejects_the_fourth_redirect() {
        let server = StubServer::start(vec![
            ("/a".into(), StubResponse::redirect(302, "/b")),
            ("/b".into(), StubResponse::redirect(302, "/c")),
            ("/c".into(), StubResponse::redirect(302, "/d")),
            ("/d".into(), StubResponse::redirect(302, "/e")),
            (
                "/e".into(),
                StubResponse::ok("text/plain", b"never".to_vec()),
            ),
        ]);
        let err = guarded_get(
            &server.url("/a"),
            &NetworkPolicy::DevLoopback,
            &req(ExpectKind::Text),
        )
        .unwrap_err();
        assert!(err.to_string().contains("重定向次数超过 3 次"));
        assert_eq!(server.count("/e"), 0, "第 4 跳不得被请求");
    }

    #[test]
    fn refuses_to_follow_redirect_into_private_network() {
        let server = StubServer::start(vec![(
            "/a".into(),
            StubResponse::redirect(302, "http://169.254.169.254/latest/meta-data/"),
        )]);
        let err = guarded_get(
            &server.url("/a"),
            &NetworkPolicy::DevLoopback,
            &req(ExpectKind::Any),
        )
        .unwrap_err();
        assert!(err.to_string().contains("内网或保留地址"));
        assert_eq!(server.total(), 1, "只允许发出初始请求");
    }

    #[test]
    fn refuses_to_follow_redirect_into_plain_http_public_host() {
        let server = StubServer::start(vec![(
            "/a".into(),
            StubResponse::redirect(302, "http://example.com/evil"),
        )]);
        let err = guarded_get(
            &server.url("/a"),
            &NetworkPolicy::DevLoopback,
            &req(ExpectKind::Any),
        )
        .unwrap_err();
        assert!(err.to_string().contains("只允许 https://"));
    }

    #[test]
    fn streams_and_aborts_at_the_first_byte_over_the_limit() {
        let body_len = 48 * 1024 * 1024usize;
        let server = StubServer::start(vec![(
            "/big".into(),
            StubResponse::ok("application/octet-stream", vec![b'x'; body_len]),
        )]);
        let err = guarded_get(
            &server.url("/big"),
            &NetworkPolicy::DevLoopback,
            &GuardedRequest {
                expect: ExpectKind::Any,
                max_bytes: MAX_SINGLE_FILE_BYTES,
                ..GuardedRequest::default()
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("32 MB"));
        assert!(
            server.bytes_written("/big") < body_len as u64,
            "必须在流式读取到第 MAX+1 字节时中止，而不是先缓冲全量（实际写出 {} / {body_len}）",
            server.bytes_written("/big")
        );
    }

    #[test]
    fn rejects_body_one_byte_over_the_limit() {
        let body_len = MAX_SINGLE_FILE_BYTES as usize + 1;
        let server = StubServer::start(vec![(
            "/plus-one".into(),
            StubResponse::ok("application/octet-stream", vec![b'z'; body_len]),
        )]);
        let err = guarded_get(
            &server.url("/plus-one"),
            &NetworkPolicy::DevLoopback,
            &GuardedRequest {
                expect: ExpectKind::Any,
                max_bytes: MAX_SINGLE_FILE_BYTES,
                ..GuardedRequest::default()
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("32 MB"));
    }

    #[test]
    fn accepts_body_exactly_at_the_limit() {
        let server = StubServer::start(vec![(
            "/exact".into(),
            StubResponse::ok(
                "application/octet-stream",
                vec![b'y'; MAX_SINGLE_FILE_BYTES as usize],
            ),
        )]);
        let response = guarded_get(
            &server.url("/exact"),
            &NetworkPolicy::DevLoopback,
            &GuardedRequest {
                expect: ExpectKind::Any,
                max_bytes: MAX_SINGLE_FILE_BYTES,
                ..GuardedRequest::default()
            },
        )
        .unwrap();
        assert_eq!(response.body.len() as u64, MAX_SINGLE_FILE_BYTES);
    }

    #[test]
    fn rejects_mismatched_content_type() {
        let server = StubServer::start(vec![(
            "/feed".into(),
            StubResponse::ok("text/html; charset=utf-8", b"<html>hi</html>".to_vec()),
        )]);
        let err = guarded_get(
            &server.url("/feed"),
            &NetworkPolicy::DevLoopback,
            &req(ExpectKind::Xml),
        )
        .unwrap_err();
        assert!(err.to_string().contains("类型"));
    }

    #[test]
    fn rejects_fake_epub_magic_numbers() {
        let server = StubServer::start(vec![
            (
                "/html.epub".into(),
                StubResponse::ok("application/epub+zip", b"<html>not a book</html>".to_vec()),
            ),
            (
                "/pdf.epub".into(),
                StubResponse::ok("application/epub+zip", b"%PDF-1.7 fake".to_vec()),
            ),
        ]);
        for path in ["/html.epub", "/pdf.epub"] {
            let err = guarded_get(
                &server.url(path),
                &NetworkPolicy::DevLoopback,
                &req(ExpectKind::Epub),
            )
            .unwrap_err();
            assert!(err.to_string().contains("不是有效的 EPUB"), "{path}: {err}");
        }
    }

    #[test]
    fn rejects_encrypted_or_drm_epub() {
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
        let err = verify_epub_bytes(&encrypted).unwrap_err();
        assert!(err.to_string().contains("加密"));

        let rights = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            (
                "META-INF/rights.xml",
                b"<rights><Encrypted>true</Encrypted></rights>".to_vec(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
        ]);
        let err = verify_epub_bytes(&rights).unwrap_err();
        assert!(err.to_string().contains("加密"));
    }

    #[test]
    fn accepts_a_well_formed_epub() {
        let epub = stub::build_epub(&[
            ("mimetype", b"application/epub+zip".to_vec(), false),
            (
                "META-INF/container.xml",
                stub::container_xml().into(),
                false,
            ),
            ("book.opf", stub::opf_xml().into(), false),
            ("c0.xhtml", b"<html/>".to_vec(), true),
        ]);
        verify_epub_bytes(&epub).unwrap();
    }

    #[test]
    fn rejects_zip_bomb_exceeding_unpacked_limit() {
        // 26 × 4 MB = 104 MB 解压总量 > 100 MB 上限（压缩后仅数百 KB）。
        let bomb = stub::build_unpacked_bomb(&vec![0u8; 4 * 1024 * 1024], 26);
        assert!(bomb.len() as u64 <= MAX_SINGLE_FILE_BYTES);
        let err = verify_epub_bytes(&bomb).unwrap_err();
        assert!(err.to_string().contains("解压后总量超过 100 MB"), "{err}");
    }

    #[test]
    fn rejects_pdf_magic_mismatch() {
        assert!(verify_pdf_bytes(b"%PDF-1.4 ...").is_ok());
        assert!(verify_pdf_bytes(b"PK\x03\x04").is_err());
    }
}
