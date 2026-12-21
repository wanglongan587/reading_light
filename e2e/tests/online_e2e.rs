//! M2「书海」端到端：正向闭环 + 负向矩阵 + 重启恢复 + 硬禁用门禁。
//!
//! 全部走 `glow_core::online` 顶层 API 与 `glow_core::netguard` 加固通道；
//! 上游由 `stub_servers`（回环 HTTP stub）提供，**不访问任何真实外网**。
//! 负向用例逐条断言 `recorded_requests_for` 的实际请求次数（不重试 / 不跟随）。

mod setup;
mod stub_servers;

use glow_core::{
    BookSource, Location, OpdsFeedConfig, Store,
    i18n::Locale,
    netguard::{self, NetworkPolicy},
    online::{
        self, AuthState, BookId, DownloadRequest, DownloadResolution, DownloadTicket, FormatOffer,
        OnlineGate, ProviderContext, ProviderError, ProviderId, ProviderRegistration,
        ProviderRegistry, SearchRequest, UserOpdsProvider, WikisourceProvider,
    },
};
use setup::GlowTestSetup;
use std::{io::Write as _, path::Path, sync::Arc};
use stub_servers::StubServers;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

/// 固定时钟（2026-09-21 前后），让 provenance / TTL / 冷却判定可复现。
const CLOCK_NOW: u64 = 1_790_000_000;

const CONTAINER_XML: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const OPF_XML: &str = r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>t</dc:title><dc:creator>a</dc:creator><dc:language>zh-CN</dc:language></metadata><manifest><item id="c0" href="c0.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c0"/></spine></package>"#;

// ───────────────────────────── 辅助 ─────────────────────────────

fn user_opds_registry(feeds: Vec<OpdsFeedConfig>) -> ProviderRegistry {
    let mut registry = ProviderRegistry::new();
    registry
        .register(ProviderRegistration {
            id: ProviderId::new("user-opds"),
            source_name: "自建 OPDS 书源".into(),
            docs_url: "https://opds-spec.org/opds-1.2".into(),
            tos_reviewed_at: "2026-12-18".into(),
            allowed_hosts: vec!["127.0.0.1".into()],
            auth: AuthState::Basic,
            rate_limit_per_sec: 4,
            burst: 8,
            license: "用户自建书源（由该服务器自行声明）".into(),
            provider: Arc::new(UserOpdsProvider::new(feeds)),
        })
        .expect("登记自建 OPDS 书源");
    registry
}

fn ctx_for(setup: &GlowTestSetup, clock_now_secs: u64) -> ProviderContext {
    ProviderContext::new(
        online::default_cache_dir(setup.data_dir()),
        NetworkPolicy::DevLoopback,
        clock_now_secs,
    )
}

fn production_ctx(setup: &GlowTestSetup) -> ProviderContext {
    ProviderContext::new(
        online::default_cache_dir(setup.data_dir()),
        NetworkPolicy::Production,
        CLOCK_NOW,
    )
}

fn feed_config(stub: &StubServers, path: &str, name: &str) -> OpdsFeedConfig {
    OpdsFeedConfig {
        id: format!("feed-{name}"),
        name: name.to_owned(),
        url: stub.url(path),
        acknowledged: true,
        extra_download_hosts: Vec::new(),
    }
}

fn epub_ticket(url: &str) -> DownloadTicket {
    DownloadTicket {
        offer: FormatOffer {
            format: "epub".into(),
            mime: "application/epub+zip".into(),
            size_bytes: None,
            label: "EPUB".into(),
            url_hash: online::url_hash(url),
        },
        expires_at: None,
        expected_mime: "application/epub+zip".into(),
        expected_size: None,
        url: url.to_owned(),
    }
}

fn wikisource_ticket(url: &str) -> DownloadTicket {
    DownloadTicket {
        offer: FormatOffer {
            format: online::FORMAT_WIKISOURCE_JSON.into(),
            mime: "application/json".into(),
            size_bytes: None,
            label: "官方 API 正文（本地转 EPUB）".into(),
            url_hash: online::url_hash(url),
        },
        expires_at: None,
        expected_mime: "application/json".into(),
        expected_size: None,
        url: url.to_owned(),
    }
}

fn sample_epub() -> Vec<u8> {
    glow_core::library::text_epub(
        "第一章 远行\n火车驶过清晨的田野。\n第二章 归来\n灯火在远处的山坡亮起。",
        "山坡灯火",
        "陈风",
    )
    .expect("构造示例 EPUB")
}

fn opds_feed_xml(epub_href: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>微光测试书源</title>
  <entry>
    <id>urn:book:demo</id>
    <title>山坡灯火</title>
    <author><name>陈风</name></author>
    <summary>一本适合睡前慢读的小书。</summary>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="{epub_href}"/>
  </entry>
  <entry>
    <id>urn:book:unsafe</id>
    <title>恶意本地路径</title>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="file:///etc/passwd"/>
  </entry>
</feed>"#
    )
}

fn build_zip(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data, deflate) in entries {
        let method = if *deflate {
            CompressionMethod::Deflated
        } else {
            CompressionMethod::Stored
        };
        writer
            .start_file(
                (*name).to_owned(),
                SimpleFileOptions::default().compression_method(method),
            )
            .expect("start_file");
        writer.write_all(data).expect("write zip entry");
    }
    writer.finish().expect("finish zip").into_inner()
}

fn contains_chinese(text: &str) -> bool {
    text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

/// 从 `glow.db` 的 `books.book_json` 列读回 `source.kind`（等价于
/// `json_extract(book_json,'$.source.kind')`：该列由 `SELECT book_json FROM books` 取出后反序列化）。
fn db_source_kind(data_dir: &Path, book_id: &str) -> Option<String> {
    let db = glow_core::db::Database::open(&data_dir.join("glow.db")).expect("打开 glow.db");
    let state = db.load_state().expect("从 glow.db 读取状态")?;
    state
        .books
        .iter()
        .find(|book| book.id == book_id)
        .and_then(|book| book.source.as_ref())
        .map(|source| source.kind.clone())
}

/// 直接在 SQLite 文件（含 WAL）里找 `book_json` 列的原文片段。
fn db_file_contains(data_dir: &Path, needle: &str) -> bool {
    for name in ["glow.db", "glow.db-wal"] {
        let Ok(bytes) = std::fs::read(data_dir.join(name)) else {
            continue;
        };
        if bytes
            .windows(needle.len())
            .any(|window| window == needle.as_bytes())
        {
            return true;
        }
    }
    false
}

fn requests(stub: &StubServers, path: &str) -> usize {
    stub.recorded_requests_for(path).len()
}

// ───────────────────────────── 正向闭环 ─────────────────────────────

#[test]
fn online_search_detail_download_import_registers_provenance() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let epub = sample_epub();
    stub.register_route(
        "/opds/books/demo.epub",
        "application/epub+zip",
        epub.clone(),
    );
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml("/opds/books/demo.epub").into_bytes(),
    );

    let registry = user_opds_registry(vec![feed_config(stub, "/opds/feed.xml", "微光测试书源")]);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    // 1. search
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    assert_eq!(outcomes.len(), 1);
    let outcome = &outcomes[0];
    assert_eq!(outcome.provider.as_str(), "user-opds");
    assert!(outcome.error.is_none(), "检索不应报错：{:?}", outcome.error);
    let page = outcome.page.as_ref().expect("应有检索结果页");
    assert_eq!(
        page.items.len(),
        1,
        "file:// 条目必须被过滤，只剩 1 本可下载的书"
    );
    let summary = &page.items[0];
    assert_eq!(summary.title, "山坡灯火");
    assert_eq!(summary.author, "陈风");
    assert_eq!(summary.formats.len(), 1);
    assert_eq!(summary.formats[0].format, "epub");

    // 2. detail
    let book_ref = BookId {
        provider: summary.id.provider.clone(),
        value: summary.id.value.clone(),
    };
    let detail = online::detail(&registry, &ctx, &book_ref).unwrap();
    assert_eq!(detail.summary.title, "山坡灯火");
    assert_eq!(detail.provenance.source_name, "微光测试书源");
    assert!(!detail.provenance.fetched_at.is_empty());
    assert!(contains_chinese(&detail.provenance.license));

    // 3. resolve_download(Ready)
    let resolution = online::resolve_download(
        &registry,
        &ctx,
        &DownloadRequest {
            id: book_ref.clone(),
            format: None,
        },
    )
    .unwrap();
    let ticket = match resolution {
        DownloadResolution::Ready(ticket) => ticket,
        other => panic!("自建 OPDS 应返回 Ready，实际：{other:?}"),
    };
    assert_eq!(ticket.expected_mime, "application/epub+zip");
    assert_eq!(ticket.offer.url_hash, online::url_hash(&ticket.url));

    // 4. fetch_ready_ticket（加固通道：Content-Type + 魔数 + 拒 DRM + 大小上限）
    let bytes = online::fetch_ready_ticket(&ctx, &ticket).unwrap();
    assert_eq!(bytes, epub, "取回的字节必须与书源提供的 EPUB 完全一致");

    // 5. import_epub_bytes_with_source（desktop 的 verified 判定：user-opds 视为已核验）
    let verified = book_ref.provider.as_str() == "user-opds"
        || (!detail.provenance.sha256.is_empty()
            && online::sha256_hex(&bytes) == detail.provenance.sha256);
    let source = BookSource::from_provenance(
        "online",
        &detail.provenance,
        &ticket.offer.url_hash,
        verified,
    );
    let mut store = setup.open_store().unwrap();
    let book_id = store
        .import_epub_bytes_with_source(bytes.clone(), "online", &["书海"], source.clone())
        .unwrap();

    // 6. 落盘断言
    assert!(
        setup
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("book.epub")
            .exists(),
        "books/<id>/book.epub 必须存在"
    );

    // 7. provenance 断言（来源名 / host / fetched_at / url_hash / license / verified）
    let stored = store
        .state
        .books
        .iter()
        .find(|book| book.id == book_id)
        .expect("书应在书架上");
    let stored_source = stored.source.as_ref().expect("必须带 provenance");
    assert_eq!(stored_source.kind, "online");
    assert_eq!(stored_source.name, "微光测试书源");
    assert_eq!(stored_source.host, "127.0.0.1");
    assert_eq!(stored_source.fetched_at, detail.provenance.fetched_at);
    assert_eq!(stored_source.url_hash, ticket.offer.url_hash);
    assert_eq!(
        stored_source.license.as_deref(),
        Some(detail.provenance.license.as_str())
    );
    assert!(stored_source.verified, "user-opds 来源应标记为已核验");
    assert!(stored.tags.iter().any(|tag| tag == "书海"));

    // 8. 旧路径零回归：import_epub_bytes_tagged 不写 provenance
    let legacy_bytes =
        glow_core::library::text_epub("旧路径回归\n这一本不带来源。", "旧路径", "测试").unwrap();
    let legacy_id = store
        .import_epub_bytes_tagged(legacy_bytes, "digest", &["慢读箱"])
        .unwrap();
    let legacy = store
        .state
        .books
        .iter()
        .find(|book| book.id == legacy_id)
        .unwrap();
    assert!(legacy.source.is_none(), "旧入口不得写入 provenance");
    drop(store);

    // 9. DB 断言：book_json 中的 source.kind 非空
    assert_eq!(
        db_source_kind(setup.data_dir(), &book_id).as_deref(),
        Some("online"),
        "glow.db 的 book_json 必须带 source.kind"
    );
    assert!(
        db_file_contains(setup.data_dir(), "\"source\":{\"kind\":\"online\""),
        "books.book_json 原文中必须含 source.kind"
    );
    assert!(
        db_source_kind(setup.data_dir(), &legacy_id).is_none(),
        "旧路径入库的书不得带 source"
    );

    assert_eq!(
        requests(stub, "/opds/books/demo.epub"),
        1,
        "EPUB 只应下载 1 次"
    );
    println!(
        "[matrix] 正向闭环：目录请求 {} 次（search / detail / resolve_download 各 1 次），EPUB 下载 1 次",
        requests(stub, "/opds/feed.xml")
    );
}

// ───────────────────────────── 负向矩阵 ─────────────────────────────

#[test]
fn human_verification_challenge_is_not_retried() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route_with_status(
        "/opds/challenge.xml",
        403,
        "text/html; charset=utf-8",
        b"<html><body>Checking your browser before accessing this site.</body></html>".to_vec(),
    );
    let registry = user_opds_registry(vec![feed_config(stub, "/opds/challenge.xml", "挑战书源")]);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    let err = outcomes[0].error.clone().expect("必须报错");
    assert_eq!(err, ProviderError::HumanVerificationRequired);
    assert!(contains_chinese(&err.to_string()));
    assert_eq!(
        requests(stub, "/opds/challenge.xml"),
        1,
        "403 人机验证只允许发 1 次请求，不得重试"
    );
    println!("[matrix] 403 + Checking your browser：1 次请求");
}

#[test]
fn rate_limited_respects_retry_after_without_auto_retry() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route_full(
        "/opds/rate.xml",
        429,
        "text/plain; charset=utf-8",
        vec![("Retry-After".to_owned(), "2".to_owned())],
        b"slow down".to_vec(),
    );
    let registry = user_opds_registry(vec![feed_config(stub, "/opds/rate.xml", "限流书源")]);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let first = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    match first[0].error.clone().expect("必须报错") {
        ProviderError::RateLimited { retry_after_secs } => {
            assert!(
                retry_after_secs >= 2,
                "必须尊重 Retry-After: 2，实际 {retry_after_secs}"
            );
        }
        other => panic!("应为 RateLimited，实际 {other:?}"),
    }
    assert_eq!(requests(stub, "/opds/rate.xml"), 1);

    // 冷却期内再次调用：不得发任何请求。
    let second = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    assert!(matches!(
        second[0].error,
        Some(ProviderError::RateLimited { .. })
    ));
    assert_eq!(requests(stub, "/opds/rate.xml"), 1, "不得自动重试");

    // 调用方显式退避（时钟 +2s）后才发出第 2 次请求。
    let later = ctx_for(&setup, CLOCK_NOW + 2);
    let third = online::search_all(&registry, &later, &SearchRequest::new("山坡")).unwrap();
    assert!(third[0].error.is_some());
    assert_eq!(requests(stub, "/opds/rate.xml"), 2, "显式退避后才发第 2 次");
    println!("[matrix] 429 + Retry-After: 2：首次 1 次；冷却期内 0 次；显式退避后累计 2 次");
}

#[test]
fn refuses_redirect_into_private_or_metadata_addresses() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_redirect(
        "/redir/metadata",
        302,
        "http://169.254.169.254/latest/meta-data/",
    );
    stub.register_redirect("/redir/lan", 302, "http://10.0.0.1/");
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let metadata = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/redir/metadata")));
    let err = metadata.expect_err("跳到云元数据地址必须被拒绝");
    assert!(
        err.to_string().contains("内网或保留地址"),
        "错误文案应说明拒绝原因：{err}"
    );
    assert_eq!(requests(stub, "/redir/metadata"), 1, "只允许发出初始请求");

    let lan = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/redir/lan")));
    let err = lan.expect_err("跳到私网地址必须被拒绝");
    assert!(err.to_string().contains("内网或保留地址"), "{err}");
    assert_eq!(requests(stub, "/redir/lan"), 1);

    assert_eq!(
        stub.recorded_requests().len(),
        2,
        "两次初始请求之外不得有任何其它请求"
    );
    println!("[matrix] 302 → 169.254.169.254 / 10.0.0.1：各 1 次请求，目标跳 0 次");
}

#[test]
fn refuses_the_fourth_redirect() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_redirect("/h1", 302, "/h2");
    stub.register_redirect("/h2", 302, "/h3");
    stub.register_redirect("/h3", 302, "/h4");
    stub.register_redirect("/h4", 302, "/h5");
    stub.register_route("/h5", "application/epub+zip", sample_epub());
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/h1")))
        .expect_err("第 4 跳必须被拒绝");
    assert!(
        err.to_string().contains("重定向次数超过 3 次"),
        "错误文案应说明跳数上限：{err}"
    );
    for path in ["/h1", "/h2", "/h3", "/h4"] {
        assert_eq!(requests(stub, path), 1, "{path} 应各请求 1 次");
    }
    assert_eq!(requests(stub, "/h5"), 0, "第 4 跳的目标不得被请求");
    println!("[matrix] 302×4：h1..h4 各 1 次（共 4 次），第 4 跳目标 0 次");
}

#[test]
fn rejects_plain_http_and_dangerous_schemes() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let ctx = production_ctx(&setup);

    for url in [
        "http://example.com/book.epub",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,<script>1</script>",
    ] {
        let err = online::fetch_ready_ticket(&ctx, &epub_ticket(url))
            .expect_err("非 HTTPS / 危险协议必须被拒绝");
        assert!(
            contains_chinese(&err.to_string()),
            "{url} 错误必须是中文：{err}"
        );
    }
    assert_eq!(
        stub.recorded_requests().len(),
        0,
        "被拒绝的地址不得发出任何请求"
    );

    // DevLoopback 例外：只有回环 http 允许。
    assert!(
        netguard::validate_remote_url("http://127.0.0.1:9/x", &NetworkPolicy::DevLoopback).is_ok()
    );
    assert!(
        netguard::validate_remote_url("http://example.com/x", &NetworkPolicy::DevLoopback).is_err()
    );
    println!("[matrix] 非 HTTPS / javascript: / file: / data:：0 次请求");
}

#[test]
fn aborts_streaming_download_at_the_first_byte_over_the_limit() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let total = 48 * 1024 * 1024u64;
    stub.register_stream_route("/big.epub", "application/epub+zip", total, 64 * 1024);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/big.epub")))
        .expect_err("超过 32 MB 必须被拒绝");
    assert!(err.to_string().contains("32 MB"), "错误文案：{err}");
    assert_eq!(requests(stub, "/big.epub"), 1);
    let written = stub.bytes_written_for("/big.epub");
    assert!(
        written < total,
        "必须在流式读取到第 MAX+1 字节时中止，而不是先缓冲全量（实际写出 {written} / {total}）"
    );
    println!(
        "[matrix] 响应体 48 MB（分块无 Content-Length）：1 次请求，服务端实际写出 {written} / {total} 字节"
    );
}

#[test]
fn rejects_html_disguised_as_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route(
        "/fake.epub",
        "text/html; charset=utf-8",
        "<html><body>这不是一本书</body></html>".as_bytes().to_vec(),
    );
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/fake.epub")))
        .expect_err("text/html 冒充 EPUB 必须被拒绝");
    assert!(err.to_string().contains("text/html"), "错误文案：{err}");
    assert_eq!(requests(stub, "/fake.epub"), 1);
    println!("[matrix] Content-Type: text/html 冒充 EPUB：1 次请求");
}

#[test]
fn rejects_bad_magic_disguised_as_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route(
        "/fake-pdf.epub",
        "application/epub+zip",
        b"%PDF-1.7\n%fake".to_vec(),
    );
    stub.register_route(
        "/fake-text.epub",
        "application/epub+zip",
        "这只是纯文本，不是 EPUB。".as_bytes().to_vec(),
    );
    let ctx = ctx_for(&setup, CLOCK_NOW);

    for path in ["/fake-pdf.epub", "/fake-text.epub"] {
        let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url(path))).unwrap_err();
        assert!(
            err.to_string().contains("不是有效的 EPUB"),
            "{path} 错误文案：{err}"
        );
        assert_eq!(requests(stub, path), 1);
    }
    println!("[matrix] 魔数不符（%PDF- / 纯文本）：各 1 次请求");
}

#[test]
fn rejects_drm_encrypted_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let drm = build_zip(&[
        ("mimetype", b"application/epub+zip", false),
        ("META-INF/container.xml", CONTAINER_XML.as_bytes(), false),
        (
            "META-INF/encryption.xml",
            b"<encryption><EncryptedData/></encryption>",
            true,
        ),
        ("book.opf", OPF_XML.as_bytes(), true),
    ]);
    stub.register_route("/drm.epub", "application/epub+zip", drm);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/drm.epub")))
        .expect_err("加密 EPUB 必须被拒绝");
    assert!(err.to_string().contains("DRM"), "错误文案：{err}");
    assert_eq!(requests(stub, "/drm.epub"), 1);
    println!("[matrix] 加密 EPUB（META-INF/encryption.xml）：1 次请求");
}

#[test]
fn rejects_zip_bomb_over_unpacked_limit() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let payload = vec![0u8; 4 * 1024 * 1024];
    let mut entries: Vec<(String, &[u8], bool)> = vec![
        ("mimetype".to_owned(), b"application/epub+zip", false),
        (
            "META-INF/container.xml".to_owned(),
            CONTAINER_XML.as_bytes(),
            false,
        ),
        ("book.opf".to_owned(), OPF_XML.as_bytes(), false),
    ];
    let names: Vec<String> = (0..26).map(|i| format!("bomb-{i}.bin")).collect();
    for name in &names {
        entries.push((name.clone(), payload.as_slice(), true));
    }
    let borrowed: Vec<(&str, &[u8], bool)> = entries
        .iter()
        .map(|(name, data, deflate)| (name.as_str(), *data, *deflate))
        .collect();
    let bomb = build_zip(&borrowed);
    assert!(
        bomb.len() < 8 * 1024 * 1024,
        "压缩包本身必须远小于解压总量（实际 {} 字节）",
        bomb.len()
    );
    stub.register_route("/bomb.epub", "application/epub+zip", bomb);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let err = online::fetch_ready_ticket(&ctx, &epub_ticket(&stub.url("/bomb.epub")))
        .expect_err("解压总量超过 100 MB 必须被拒绝");
    assert!(
        err.to_string().contains("解压后总量超过 100 MB"),
        "错误文案：{err}"
    );
    assert_eq!(requests(stub, "/bomb.epub"), 1);
    println!("[matrix] 解压总量 104 MB 的 zip bomb：1 次请求");
}

#[test]
fn upstream_structure_change_returns_chinese_error_without_panic() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    // ① OPDS 目录缺少 <feed> 根节点
    stub.register_route(
        "/opds/not-a-feed.xml",
        "application/atom+xml; charset=utf-8",
        "<html><body>上游改版了</body></html>".as_bytes().to_vec(),
    );
    // ② 官方 JSON 缺少字段（parse / text）
    stub.register_route(
        "/w/missing-parse.php",
        "application/json",
        br#"{"query":{}}"#.to_vec(),
    );
    stub.register_route(
        "/w/missing-text.php",
        "application/json",
        br#"{"parse":{"title":"x"}}"#.to_vec(),
    );
    let registry = user_opds_registry(vec![feed_config(stub, "/opds/not-a-feed.xml", "改版书源")]);
    let ctx = ctx_for(&setup, CLOCK_NOW);

    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    let err = outcomes[0].error.clone().expect("上游结构变化必须报错");
    let text = err.to_string();
    assert!(contains_chinese(&text), "错误必须是中文：{text}");
    assert!(
        text.contains("OPDS"),
        "错误应点明不是有效 OPDS 目录：{text}"
    );
    assert_eq!(requests(stub, "/opds/not-a-feed.xml"), 1);

    for path in ["/w/missing-parse.php", "/w/missing-text.php"] {
        let err = online::fetch_ready_ticket(&ctx, &wikisource_ticket(&stub.url(path)))
            .expect_err("JSON 缺字段必须报错");
        assert_eq!(
            err,
            ProviderError::UpstreamChanged,
            "{path} 应为 UpstreamChanged"
        );
        assert!(contains_chinese(&err.to_string()));
    }
    assert_eq!(requests(stub, "/w/"), 2);
    println!("[matrix] 上游结构变化：OPDS 1 次 + JSON 2 次，均为中文错误且不 panic");
}

// ───────────────────────────── 硬禁用门禁 ─────────────────────────────

#[test]
fn hard_disable_gate_requires_hardening_and_design_version() {
    assert_eq!(
        online::online_gate_for(false, "2.4"),
        OnlineGate::DisabledHardening
    );
    assert_eq!(
        online::online_gate_for(true, "2.3"),
        OnlineGate::DisabledDesignVersion
    );
    assert_ne!(online::online_gate_for(false, "2.4"), OnlineGate::Enabled);
    assert_ne!(online::online_gate_for(true, "2.3"), OnlineGate::Enabled);

    // 当前构建的门禁与 online_enabled() 必须一致（加固完成 + 设计规格 v2.4 → 启用）。
    assert_eq!(
        online::online_enabled(),
        matches!(online::online_gate(), OnlineGate::Enabled)
    );

    let message = online::ONLINE_DISABLED_MESSAGE_ZH;
    assert!(contains_chinese(message), "禁用文案必须是中文");
    assert!(!message.contains("即将上线"), "禁用文案不得是「即将上线」");
    assert!(!message.contains("敬请期待"), "禁用文案不得是「敬请期待」");
    assert!(
        message.contains("OPDS 书源") || message.contains("导入"),
        "禁用文案必须给出可执行的替代路径：{message}"
    );
}

// ───────────────────────────── 重启恢复 ─────────────────────────────

#[test]
fn restart_preserves_online_book_provenance_and_reading_position() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let epub = sample_epub();
    stub.register_route(
        "/opds/books/demo.epub",
        "application/epub+zip",
        epub.clone(),
    );
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml("/opds/books/demo.epub").into_bytes(),
    );

    // GLOW_DATA_DIR 隔离：把本用例的数据目录登记为应用根目录。
    // SAFETY：本测试二进制里没有其它用例读取 GLOW_DATA_DIR（其余用例都用显式路径）。
    unsafe { std::env::set_var("GLOW_DATA_DIR", setup.data_dir()) };
    assert_eq!(Store::default_root().unwrap(), setup.data_dir());

    let registry = user_opds_registry(vec![feed_config(stub, "/opds/feed.xml", "微光测试书源")]);
    let ctx = ctx_for(&setup, CLOCK_NOW);
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    let summary = &outcomes[0].page.as_ref().unwrap().items[0];
    let book_ref = BookId {
        provider: summary.id.provider.clone(),
        value: summary.id.value.clone(),
    };
    let detail = online::detail(&registry, &ctx, &book_ref).unwrap();
    let ticket = match online::resolve_download(
        &registry,
        &ctx,
        &DownloadRequest {
            id: book_ref.clone(),
            format: None,
        },
    )
    .unwrap()
    {
        DownloadResolution::Ready(ticket) => ticket,
        other => panic!("应为 Ready，实际 {other:?}"),
    };
    let bytes = online::fetch_ready_ticket(&ctx, &ticket).unwrap();
    let source =
        BookSource::from_provenance("online", &detail.provenance, &ticket.offer.url_hash, true);

    let book_id = {
        let mut store = Store::open(setup.data_dir().to_path_buf()).unwrap();
        let book_id = store
            .import_epub_bytes_with_source(bytes, "online", &["书海"], source.clone())
            .unwrap();
        let cfi = "epubcfi(/6/2!/4/2,/1:0,/1:12)".to_owned();
        {
            let book = store
                .state
                .books
                .iter_mut()
                .find(|book| book.id == book_id)
                .expect("书应在书架上");
            book.progress = Some(0.42);
            book.chapter = Some("第二章 归来".into());
            book.location = Some(Location {
                book_id: book_id.clone(),
                cfi: cfi.clone(),
            });
        }
        store.save().unwrap();
        book_id
    };

    // 重启：重新打开同一个 root
    let reopened = Store::open(Store::default_root().unwrap()).unwrap();
    let book = reopened
        .state
        .books
        .iter()
        .find(|book| book.id == book_id)
        .expect("重启后书仍在");
    assert_eq!(book.title, "山坡灯火");
    assert_eq!(book.format, "online");
    assert_eq!(book.progress, Some(0.42));
    assert_eq!(book.chapter.as_deref(), Some("第二章 归来"));
    assert_eq!(
        book.location.as_ref().map(|loc| loc.cfi.as_str()),
        Some("epubcfi(/6/2!/4/2,/1:0,/1:12)")
    );
    let stored_source = book.source.as_ref().expect("重启后 provenance 仍在");
    assert_eq!(stored_source, &source);
    assert!(stored_source.verified);
    assert!(
        setup
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("book.epub")
            .exists()
    );
    drop(reopened);

    assert_eq!(
        db_source_kind(setup.data_dir(), &book_id).as_deref(),
        Some("online"),
        "重启后 glow.db 中的 provenance 仍在"
    );
}

// ───────────────────── 维基文库检索（官方 MediaWiki list=search） ─────────────────────

/// 官方 `action=query&list=search` 响应：标题 / 摘要 / `size` 共同决定三级降噪排序，
/// 故意把大体积民事判决书与官方公告放在上游前面，典籍 / 诗词体积小或中等，检验不丢弃且可解释。
const WIKISOURCE_SEARCH_JSON: &str = r#"{"query":{"searchinfo":{"totalhits":7},"search":[
{"pageid":11,"title":"某市中级人民法院民事判决书","snippet":"<span class=\"searchmatch\">本院认为</span>，被告人……","size":8600},
{"pageid":22,"title":"山坡羊·潼關懷古","snippet":"<span class=\"searchmatch\">峰巒如聚，波濤如怒。</span>","size":320},
{"pageid":33,"title":"关于公布第六批非物质文化遗产名录的公告","snippet":"<span>现予公布。</span>","size":9200},
{"pageid":44,"title":"浣溪沙·燈火闌珊欲曉時","snippet":"<span>燈火闌珊欲曉時。</span>","size":1800},
{"pageid":55,"title":"合同","snippet":"<span>甲方与乙方</span>","size":200},
{"pageid":66,"title":"桃花源記","snippet":"<span class=\"searchmatch\">晋太元中，武陵人捕鱼为业。</span>","size":4200},
{"pageid":77,"title":"青溪闲录","snippet":"<span>溪山清话数则</span>","size":2400}
]}}"#;

/// 登记一个指向回环 stub 的维基文库书源（端点只能回环，见 `with_loopback_base`）。
fn wikisource_registry(stub: &StubServers) -> ProviderRegistry {
    let mut registry = ProviderRegistry::new();
    registry
        .register(ProviderRegistration {
            id: ProviderId::new("wikisource"),
            source_name: "中文维基文库".into(),
            docs_url: online::WIKISOURCE_DOCS_URL.into(),
            tos_reviewed_at: "2026-12-18".into(),
            allowed_hosts: vec!["127.0.0.1".into()],
            auth: AuthState::Anonymous,
            rate_limit_per_sec: 10,
            burst: 10,
            license: "CC BY-SA 4.0（需署名：维基文库贡献者）".into(),
            provider: Arc::new(
                WikisourceProvider::with_loopback_base(&stub.url("/w/api.php"))
                    .expect("回环 stub 端点应被接受"),
            ),
        })
        .expect("登记维基文库书源");
    registry
}

#[test]
fn wikisource_search_uses_official_list_search_and_ranks_book_like_entries_first() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route(
        "/w/api.php",
        "application/json",
        WIKISOURCE_SEARCH_JSON.as_bytes(),
    );
    let registry = wikisource_registry(stub);

    // 1. 中文：只打一次官方 API，且是 list=search（不抓 HTML、不做镜像发现）。
    let ctx = ProviderContext::new(
        setup.data_dir().join("online-cache-wikisource-zh"),
        NetworkPolicy::DevLoopback,
        CLOCK_NOW,
    );
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("桃花源")).unwrap();
    assert_eq!(outcomes.len(), 1);
    let outcome = &outcomes[0];
    assert_eq!(outcome.provider.as_str(), "wikisource");
    assert!(outcome.error.is_none(), "检索不应报错：{:?}", outcome.error);
    assert!(!outcome.cached, "首次检索不应命中缓存");

    let recorded = stub.recorded_requests_for("/w/api.php");
    assert_eq!(recorded.len(), 1, "一次检索只允许一次官方 API 请求");
    let request = &recorded[0];
    assert_eq!(request.method, "GET");
    assert!(request.body.is_empty(), "官方 API 是只读 GET，不带请求体");
    let query = request.query.as_deref().unwrap_or_default();
    for needle in [
        "action=query",
        "list=search",
        "srsearch=%E6%A1%83%E8%8A%B1%E6%BA%90",
        "srlimit=20",
        "sroffset=0",
        "format=json",
        "formatversion=2",
        "utf8=1",
    ] {
        assert!(query.contains(needle), "请求必须带 {needle}，实际：{query}");
    }
    assert_eq!(
        request.header("user-agent").unwrap_or_default(),
        netguard::DEFAULT_USER_AGENT,
        "默认必须是诚实 UA（不编造联系方式）"
    );

    // 2. 降噪：典籍 / 诗词排最前，中性居中，公文 / 法律沉底；同层保持上游顺序，不过滤。
    let page = outcome.page.as_ref().expect("应有检索结果页");
    assert_eq!(page.provider.as_str(), "wikisource");
    assert_eq!(page.query, "桃花源");
    assert_eq!(page.page, 1);
    assert_eq!(page.total, Some(7), "searchinfo.totalhits 必须透出");
    let titles: Vec<&str> = page.items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(
        titles,
        vec![
            "山坡羊·潼關懷古",
            "浣溪沙·燈火闌珊欲曉時",
            "桃花源記",
            "青溪闲录",
            "合同",
            "某市中级人民法院民事判决书",
            "关于公布第六批非物质文化遗产名录的公告",
        ],
        "典籍 / 诗词排最前，中性居中，大体积公文 / 法律沉底；同层保持上游顺序"
    );
    assert_eq!(page.items.len(), 7, "所有上游命中都必须保留，不得丢弃");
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
    // 分类暴露不改变「不丢弃」：BookLike 为 Some(true)，Neutral / NonBookDocument 为 Some(false)。
    for item in &page.items[..4] {
        assert_eq!(
            item.book_like,
            Some(true),
            "典籍 / 诗词必须暴露 Some(true)：{}",
            item.title
        );
        assert!(!item.is_non_book_like());
    }
    for item in &page.items[4..] {
        assert_eq!(
            item.book_like,
            Some(false),
            "中性 / 公文必须暴露 Some(false)：{}",
            item.title
        );
        assert!(item.is_non_book_like());
    }

    let classic = &page.items[0];
    assert_eq!(
        classic.summary, "峰巒如聚，波濤如怒。",
        "HTML 标签必须剥离，且像书的条目不加标记"
    );
    assert_eq!(classic.id.value, "22");
    assert_eq!(classic.author, "维基文库贡献者");
    assert_eq!(classic.language, "zh");
    assert_eq!(classic.source_name, "中文维基文库");
    assert_eq!(
        classic.license.as_deref(),
        Some("CC BY-SA 4.0（需署名：维基文库贡献者）")
    );
    assert_eq!(classic.formats.len(), 1);
    assert_eq!(classic.formats[0].format, online::FORMAT_WIKISOURCE_JSON);
    assert_eq!(classic.formats[0].mime, "application/json");
    assert_eq!(
        classic.formats[0].url_hash,
        online::url_hash(&format!(
            "{}?action=parse&pageid={}&prop=text&format=json&formatversion=2",
            stub.url("/w/api.php"),
            classic.id.value
        )),
        "票据地址必须是同一官方 API 的 action=parse；只留哈希，不落真实 URL"
    );
    assert_eq!(
        page.items[1].summary, "燈火闌珊欲曉時。",
        "词牌条目（体积 < 2000）仍按典籍 / 诗词排最前"
    );
    assert_eq!(
        page.items[2].summary, "晋太元中，武陵人捕鱼为业。",
        "桃花源記 保留原文摘要且不加标记"
    );
    assert_eq!(page.items[2].id.value, "66");
    for item in &page.items[..4] {
        assert!(
            !item.summary.starts_with("（可能非书籍条目）"),
            "像书的条目不加标记：{}",
            item.summary
        );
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
    assert!(page.items[5].summary.contains("本院认为"));
    assert!(
        page.items[5].summary.contains("民事判决书") || page.items[5].title.contains("民事判决书")
    );
    assert!(page.items[6].summary.contains("现予公布"));
    assert!(page.items[6].title.contains("公告"));

    // 3. 同参再检索命中 TTL 缓存，不再打上游。
    let again = online::search_all(&registry, &ctx, &SearchRequest::new("桃花源")).unwrap();
    assert!(again[0].cached, "同参检索应命中 TTL 缓存");
    assert_eq!(
        stub.recorded_requests_for("/w/api.php").len(),
        1,
        "缓存命中不得再请求上游"
    );

    // 4. 第 2 页：sroffset = PAGE_SIZE。
    let page2 = SearchRequest {
        query: "桃花源".into(),
        page: 2,
        lang_hint: None,
    };
    let outcomes = online::search_all(&registry, &ctx, &page2).unwrap();
    assert!(outcomes[0].error.is_none(), "{:?}", outcomes[0].error);
    let recorded = stub.recorded_requests_for("/w/api.php");
    assert_eq!(recorded.len(), 2);
    assert!(
        recorded[1]
            .query
            .as_deref()
            .unwrap_or_default()
            .contains("sroffset=20"),
        "第 2 页必须带 sroffset=20：{:?}",
        recorded[1].query
    );

    // 5. 英文：独立缓存目录（缓存键不含 locale），标记与 provenance 走英文。
    let en_ctx = ProviderContext::new(
        setup.data_dir().join("online-cache-wikisource-en"),
        NetworkPolicy::DevLoopback,
        CLOCK_NOW,
    )
    .with_locale(Locale::EnUs)
    .with_contact("glow@example.org");
    let outcomes = online::search_all(&registry, &en_ctx, &SearchRequest::new("桃花源")).unwrap();
    let page = outcomes[0].page.as_ref().expect("应有检索结果页");
    let titles: Vec<&str> = page.items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(
        titles,
        vec![
            "山坡羊·潼關懷古",
            "浣溪沙·燈火闌珊欲曉時",
            "桃花源記",
            "青溪闲录",
            "合同",
            "某市中级人民法院民事判决书",
            "关于公布第六批非物质文化遗产名录的公告",
        ]
    );
    assert_eq!(page.items.len(), 7, "英文 locale 下同样不丢弃任何条目");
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
    assert_eq!(page.items[0].author, "Wikisource contributors");
    assert_eq!(page.items[0].source_name, "Chinese Wikisource");
    assert_eq!(
        page.items[0].license.as_deref(),
        Some("CC BY-SA 4.0 (attribution required: Wikisource contributors)")
    );
    let ua = stub.recorded_requests_for("/w/api.php")[2]
        .header("user-agent")
        .unwrap_or_default()
        .to_owned();
    assert!(
        ua.contains("contact: glow@example.org"),
        "用户自己填的联系方式才拼进 UA：{ua}"
    );
}

#[test]
fn mixed_provider_search_classifies_only_wikisource_and_leaves_other_providers_unclassified() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route(
        "/w/api.php",
        "application/json",
        WIKISOURCE_SEARCH_JSON.as_bytes(),
    );
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml("/opds/books/demo.epub").into_bytes(),
    );
    let mut registry = wikisource_registry(stub);
    registry
        .register(ProviderRegistration {
            id: ProviderId::new("user-opds"),
            source_name: "自建 OPDS 书源".into(),
            docs_url: "https://opds-spec.org/opds-1.2".into(),
            tos_reviewed_at: "2026-12-18".into(),
            allowed_hosts: vec!["127.0.0.1".into()],
            auth: AuthState::Basic,
            rate_limit_per_sec: 10,
            burst: 10,
            license: "用户自建书源（由该服务器自行声明）".into(),
            provider: Arc::new(UserOpdsProvider::new(vec![feed_config(
                stub,
                "/opds/feed.xml",
                "微光测试书源",
            )])),
        })
        .expect("登记自建 OPDS 书源");
    let ctx = ProviderContext::new(
        setup.data_dir().join("online-cache-mixed"),
        NetworkPolicy::DevLoopback,
        CLOCK_NOW,
    );

    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("山坡")).unwrap();
    assert_eq!(outcomes.len(), 2, "混合来源应各自返回一个 outcome");
    let wikisource = outcomes
        .iter()
        .find(|outcome| outcome.provider.as_str() == "wikisource")
        .expect("应包含维基文库");
    let opds = outcomes
        .iter()
        .find(|outcome| outcome.provider.as_str() == "user-opds")
        .expect("应包含自建 OPDS");
    let wikisource_page = wikisource.page.as_ref().expect("维基文库应有结果页");
    let opds_page = opds.page.as_ref().expect("自建 OPDS 应有结果页");
    assert!(wikisource.error.is_none(), "{:?}", wikisource.error);
    assert!(opds.error.is_none(), "{:?}", opds.error);
    assert_eq!(
        wikisource_page.items.len(),
        7,
        "分类暴露不得丢弃任何维基文库命中"
    );
    assert_eq!(opds_page.items.len(), 1, "其它来源结果保持不变");
    assert_eq!(
        requests(stub, "/w/api.php"),
        1,
        "分类暴露不得增加官方请求次数"
    );

    // 其它来源永远 None（未分类），绝不在「只看典籍」下被隐藏。
    assert_eq!(opds_page.items[0].title, "山坡灯火");
    assert_eq!(opds_page.items[0].book_like, None);
    assert!(!opds_page.items[0].is_non_book_like());

    // 只有 wikisource 且非典籍（Some(false)）的条目会被 UI 筛选隐藏。
    let hidden: Vec<&str> = outcomes
        .iter()
        .filter(|outcome| outcome.provider.as_str() == "wikisource")
        .flat_map(|outcome| outcome.page.iter())
        .flat_map(|page| page.items.iter())
        .filter(|item| item.is_non_book_like())
        .map(|item| item.title.as_str())
        .collect();
    assert_eq!(
        hidden,
        vec![
            "合同",
            "某市中级人民法院民事判决书",
            "关于公布第六批非物质文化遗产名录的公告"
        ],
        "仅维基文库 Neutral / NonBookDocument 命中会隐藏；其它来源与未分类条目永不进入"
    );
    let surviving_wikisource: Vec<&str> = wikisource_page
        .items
        .iter()
        .filter(|item| item.book_like == Some(true))
        .map(|item| item.title.as_str())
        .collect();
    assert_eq!(
        surviving_wikisource,
        vec![
            "山坡羊·潼關懷古",
            "浣溪沙·燈火闌珊欲曉時",
            "桃花源記",
            "青溪闲录"
        ]
    );
}

#[test]
fn wikisource_search_rejects_empty_query_and_upstream_change_without_scraping() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    stub.register_route(
        "/w/api.php",
        "application/json",
        WIKISOURCE_SEARCH_JSON.as_bytes(),
    );
    let registry = wikisource_registry(stub);
    let ctx = ProviderContext::new(
        setup.data_dir().join("online-cache-wikisource-neg"),
        NetworkPolicy::DevLoopback,
        CLOCK_NOW,
    );

    // 空查询：直接拒绝，不发任何请求。
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("   ")).unwrap();
    assert!(outcomes[0].page.is_none());
    match outcomes[0].error.as_ref() {
        Some(ProviderError::Invalid(message)) => {
            assert!(contains_chinese(message), "必须是中文错误：{message}")
        }
        other => panic!("空查询应返回 Invalid，实际：{other:?}"),
    }
    assert_eq!(requests(stub, "/w/api.php"), 0, "空查询不得打上游");

    // 上游结构变化（缺 query.search）：UpstreamChanged，不 panic、不重试。
    stub.register_route(
        "/w/api.php",
        "application/json",
        r#"{"query":{"searchinfo":{"totalhits":0}}}"#.as_bytes(),
    );
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("桃花源")).unwrap();
    assert_eq!(outcomes[0].error, Some(ProviderError::UpstreamChanged));
    assert!(outcomes[0].page.is_none());
    assert_eq!(requests(stub, "/w/api.php"), 1, "失败不得重试");

    // 上游命中缺整数 pageid：不静默丢弃成空 Ok 页，而是 UpstreamChanged，不重试。
    stub.register_route(
        "/w/api.php",
        "application/json",
        r#"{"query":{"searchinfo":{"totalhits":1},"search":[{"title":"某书","snippet":"正文","size":3000}]}}"#.as_bytes(),
    );
    let outcomes = online::search_all(&registry, &ctx, &SearchRequest::new("桃花源")).unwrap();
    assert_eq!(outcomes[0].error, Some(ProviderError::UpstreamChanged));
    assert!(outcomes[0].page.is_none());
    assert_eq!(
        requests(stub, "/w/api.php"),
        2,
        "缺 pageid 的命中必须报错，且只请求一次不重试"
    );

    // 端点钉死：非回环地址构造不出 provider（生产改写不了官方端点，不做镜像发现）。
    for base in [
        online::WIKISOURCE_API,
        "https://zh.wikisource.org.evil.example/w/api.php",
        "http://192.168.1.10/w/api.php",
    ] {
        let err = WikisourceProvider::with_loopback_base(base)
            .err()
            .unwrap_or_else(|| panic!("非回环端点必须被拒绝：{base}"));
        assert!(
            matches!(err, ProviderError::Invalid(_)),
            "应为 Invalid，实际：{err:?}"
        );
    }
    assert_eq!(requests(stub, "/w/api.php"), 2, "端点校验不得发出任何请求");
}

// ───────────────────── 生产策略下的跨主机下载（额外下载主机） ─────────────────────

/// 生产 `ProviderContext` 下，显式登记的额外下载主机与目录主机一样被放宽为 `UserFeed`：
/// 目录在 127.0.0.1、EPUB 在 localhost 时也能下载成功。
#[test]
fn production_user_feed_policy_allows_registered_extra_download_host_across_hosts() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let epub = sample_epub();
    stub.register_route(
        "/opds/books/demo.epub",
        "application/epub+zip",
        epub.clone(),
    );
    let epub_on_other_host = stub
        .url("/opds/books/demo.epub")
        .replace("127.0.0.1", "localhost");
    assert!(epub_on_other_host.starts_with("http://localhost:"));
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml(&epub_on_other_host).into_bytes(),
    );
    let feed_url = stub.url("/opds/feed.xml");
    let feed = OpdsFeedConfig {
        id: "feed-cross-host".into(),
        name: "跨主机书源".into(),
        url: feed_url.clone(),
        acknowledged: true,
        extra_download_hosts: vec!["LOCALHOST".into()],
    };

    // 与 desktop online_context() 同一条接线：从书源配置（目录主机 ∪ 额外下载主机）推导策略主机。
    let ctx = production_ctx(&setup).with_user_feed_hosts(online::user_feed_hosts_from_feeds(
        std::slice::from_ref(&feed),
    ));
    assert_eq!(ctx.network, NetworkPolicy::Production);
    // 目录主机与显式登记的额外下载主机：仅各自这一台主机放宽为 UserFeed。
    assert_eq!(
        ctx.policy_for(&feed_url),
        NetworkPolicy::UserFeed {
            allowed_host: "127.0.0.1".into()
        }
    );
    assert_eq!(
        ctx.policy_for(&epub_on_other_host),
        NetworkPolicy::UserFeed {
            allowed_host: "localhost".into()
        }
    );
    // 官方在线 provider 主机保持 Production（明文 http 也不会被放宽）。
    for official in [
        "https://www.gutenberg.org/ebooks/1",
        "http://www.gutenberg.org/ebooks/1",
        "https://zh.wikisource.org/w/api.php",
    ] {
        assert_eq!(
            ctx.policy_for(official),
            NetworkPolicy::Production,
            "{official} 必须保持 Production"
        );
    }

    let registry = ProviderRegistry::with_user_opds_feeds(vec![feed]);
    let request = DownloadRequest {
        id: BookId {
            provider: ProviderId::new("user-opds"),
            value: "urn:book:demo".into(),
        },
        format: None,
    };
    let DownloadResolution::Ready(ticket) =
        online::resolve_download(&registry, &ctx, &request).unwrap()
    else {
        panic!("登记了额外下载主机后生产策略下应返回 Ready");
    };
    assert_eq!(ticket.url, epub_on_other_host);
    let bytes = online::fetch_ready_ticket_in(&registry, &ctx, &ticket).unwrap();
    assert_eq!(bytes, epub, "经白名单校验取回的字节应等于示例 EPUB");
    let direct = online::fetch_ready_ticket(&ctx, &ticket).unwrap();
    assert_eq!(direct, epub, "直接取回应等于示例 EPUB");
    assert_eq!(requests(stub, "/opds/books/demo.epub"), 2);
    println!("[policy] 生产策略 + 显式额外下载主机：跨主机取回 EPUB 2 次");
}

/// 负向：未登记的额外主机仍被主机白名单拒绝；登记了白名单但生产上下文未放宽该主机时，
/// 出网策略仍按 Production 拒绝明文 http。
#[test]
fn production_user_feed_policy_rejects_unregistered_and_unrelaxed_extra_hosts() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let epub = sample_epub();
    stub.register_route(
        "/opds/books/demo.epub",
        "application/epub+zip",
        epub.clone(),
    );
    let epub_on_other_host = stub
        .url("/opds/books/demo.epub")
        .replace("127.0.0.1", "localhost");
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml(&epub_on_other_host).into_bytes(),
    );
    let feed_url = stub.url("/opds/feed.xml");
    let request = DownloadRequest {
        id: BookId {
            provider: ProviderId::new("user-opds"),
            value: "urn:book:demo".into(),
        },
        format: None,
    };
    let plain_feed = OpdsFeedConfig {
        id: "feed-cross-host".into(),
        name: "未登记下载主机".into(),
        url: feed_url.clone(),
        acknowledged: true,
        extra_download_hosts: Vec::new(),
    };
    let registered_feed = OpdsFeedConfig {
        id: "feed-cross-host".into(),
        name: "跨主机书源".into(),
        url: feed_url,
        acknowledged: true,
        extra_download_hosts: vec!["LOCALHOST".into()],
    };
    let ctx = production_ctx(&setup).with_user_feed_hosts(online::user_feed_hosts_from_feeds(
        std::slice::from_ref(&registered_feed),
    ));

    // ① 未登记 extra host：resolve_download 的主机白名单拒绝，不发 EPUB 请求。
    let plain_registry = ProviderRegistry::with_user_opds_feeds(vec![plain_feed.clone()]);
    let err = online::resolve_download(&plain_registry, &ctx, &request).unwrap_err();
    assert!(
        matches!(err, ProviderError::Invalid(_)),
        "未登记的下载主机必须被拒绝，实际 {err:?}"
    );
    let text = err.to_string();
    assert!(text.contains("主机白名单"), "{text}");
    assert!(text.contains("localhost"), "{text}");
    assert_eq!(requests(stub, "/opds/books/demo.epub"), 0);

    // ② 白名单登记了 extra host，但生产上下文只放宽目录主机：明文 http 仍被策略拒绝。
    let registry = ProviderRegistry::with_user_opds_feeds(vec![registered_feed]);
    // 只从「未登记额外主机」的书源推导：user_feed_hosts 只有目录主机 127.0.0.1。
    let ctx_without_extra = production_ctx(&setup).with_user_feed_hosts(
        online::user_feed_hosts_from_feeds(std::slice::from_ref(&plain_feed)),
    );
    assert_eq!(
        ctx_without_extra.policy_for(&epub_on_other_host),
        NetworkPolicy::Production,
        "未登记进 user_feed_hosts 的额外主机必须保持 Production"
    );
    let DownloadResolution::Ready(ticket) =
        online::resolve_download(&registry, &ctx_without_extra, &request).unwrap()
    else {
        panic!("目录主机已放宽，票据解析应返回 Ready");
    };
    let err = online::fetch_ready_ticket_in(&registry, &ctx_without_extra, &ticket).unwrap_err();
    let text = err.to_string();
    assert!(text.contains("只允许 https:// 链接"), "{text}");
    assert!(text.contains("明文 http:// 已被拒绝"), "{text}");
    assert!(text.contains("自建书源请启用 HTTPS"), "{text}");
    assert_eq!(requests(stub, "/opds/books/demo.epub"), 0);
}

/// 对抗性官方主机配置：用户把内置官方主机填进 OPDS 目录 URL 与额外下载主机时，
/// 策略仍是 Production、user-opds 白名单排除官方主机、官方主机票据被白名单拒绝且零取回。
#[test]
fn production_policy_excludes_official_hosts_from_user_feeds_and_refuses_official_tickets() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let official_ticket = "https://www.gutenberg.org/cache/epub/11/pg11.epub";
    stub.register_route(
        "/opds/official-trap.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml(official_ticket).into_bytes(),
    );
    let trap_feed_url = stub.url("/opds/official-trap.xml");
    let trap_feed = OpdsFeedConfig {
        id: "feed-official-trap".into(),
        name: "伪装官方主机".into(),
        url: trap_feed_url.clone(),
        acknowledged: true,
        extra_download_hosts: vec![
            " ZH.WIKISOURCE.ORG ".into(),
            "www.gutenberg.org".into(),
            "OpenLibrary.org".into(),
            "www.gutenberg.org".into(),
            "   ".into(),
            " CDN.Example.COM ".into(),
        ],
    };
    let official_feed = OpdsFeedConfig {
        id: "feed-official-url".into(),
        name: "官方 URL 伪装".into(),
        url: " https://zh.wikisource.org/w/api.php ".into(),
        acknowledged: true,
        extra_download_hosts: vec![
            " WWW.GUTENBERG.ORG ".into(),
            " openlibrary.org ".into(),
            "www.gutenberg.org".into(),
        ],
    };

    // 官方主机（无论来自目录 URL 还是额外下载主机、任何大小写/空白/重复形式）不进入放宽名单。
    let derived = online::user_feed_hosts_from_feeds(&[official_feed.clone(), trap_feed.clone()]);
    assert_eq!(derived, vec!["127.0.0.1", "cdn.example.com"]);
    let ctx = production_ctx(&setup).with_user_feed_hosts(derived);
    assert_eq!(ctx.network, NetworkPolicy::Production);

    // 官方主机一律保持 Production（http 明文也不会被放宽）。
    for official in [
        "https://zh.wikisource.org/w/api.php",
        "http://zh.wikisource.org/w/api.php",
        "https://ZH.WIKISOURCE.ORG/w/api.php",
        "https://www.gutenberg.org/ebooks/1",
        "http://www.gutenberg.org/ebooks/1",
        "https://openlibrary.org/search.json",
        "http://openlibrary.org/search.json",
        official_feed.url.as_str(),
    ] {
        assert_eq!(
            ctx.policy_for(official),
            NetworkPolicy::Production,
            "{official} 必须保持 Production"
        );
    }
    // 自建/回环/自定义主机保持既有放宽行为。
    assert_eq!(
        ctx.policy_for(&trap_feed_url),
        NetworkPolicy::UserFeed {
            allowed_host: "127.0.0.1".into()
        }
    );
    assert_eq!(
        ctx.policy_for("http://cdn.example.com/books/a.epub"),
        NetworkPolicy::UserFeed {
            allowed_host: "cdn.example.com".into()
        }
    );

    // 官方主机不得进入 user-opds allowed_hosts；纯官方配置不登记空的 user-opds。
    let official_only_registry = ProviderRegistry::with_user_opds_feeds(vec![official_feed]);
    assert!(
        official_only_registry
            .get(&ProviderId::new("user-opds"))
            .is_none()
    );
    for (id, host) in [
        ("wikisource", "zh.wikisource.org"),
        ("gutenberg", "www.gutenberg.org"),
        ("openlibrary", "openlibrary.org"),
    ] {
        let registration = official_only_registry.get(&ProviderId::new(id)).unwrap();
        assert!(
            registration.allowed_hosts.iter().any(|h| h == host),
            "{id} 官方登记必须保留 {host}"
        );
    }

    // user-opds 解析到官方主机票据：白名单拒绝，只读了一次本地目录，零 EPUB/官方主机请求。
    let registry = ProviderRegistry::with_user_opds_feeds(vec![trap_feed]);
    let registration = registry
        .get(&ProviderId::new("user-opds"))
        .expect("回环目录主机应登记 user-opds");
    assert_eq!(
        registration.allowed_hosts,
        vec!["127.0.0.1", "cdn.example.com"]
    );
    let request = DownloadRequest {
        id: BookId {
            provider: ProviderId::new("user-opds"),
            value: "urn:book:demo".into(),
        },
        format: None,
    };
    let err = online::resolve_download(&registry, &ctx, &request).unwrap_err();
    assert!(matches!(err, ProviderError::Invalid(_)), "{err:?}");
    let text = err.to_string();
    assert!(text.contains("主机白名单"), "{text}");
    assert!(text.contains("www.gutenberg.org"), "{text}");
    assert_eq!(requests(stub, "/opds/official-trap.xml"), 1);
    assert_eq!(requests(stub, "/opds/books/demo.epub"), 0);
    assert_eq!(stub.recorded_requests().len(), 1, "官方主机票据必须零取回");
}

/// 对抗性尾点 FQDN：官方主机的尾点形式（含大小写/空白/重复）同样不得放宽，
/// 不得进入 user-opds 白名单，尾点官方票据也必须被白名单拒绝且零取回。
#[test]
fn production_policy_excludes_trailing_dot_official_hosts_and_refuses_dotted_tickets() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let official_ticket = "http://www.gutenberg.org./cache/epub/11/pg11.epub";
    stub.register_route(
        "/opds/official-dot-trap.xml",
        "application/atom+xml; charset=utf-8",
        opds_feed_xml(official_ticket).into_bytes(),
    );
    let trap_feed_url = stub.url("/opds/official-dot-trap.xml");
    let trap_feed = OpdsFeedConfig {
        id: "feed-official-dot-trap".into(),
        name: "尾点伪装官方主机".into(),
        url: trap_feed_url.clone(),
        acknowledged: true,
        extra_download_hosts: vec![
            " ZH.WIKISOURCE.ORG. ".into(),
            "www.gutenberg.org.".into(),
            "OpenLibrary.org.".into(),
            "www.gutenberg.org".into(),
            "   ".into(),
            " CDN.Example.COM ".into(),
        ],
    };
    let official_dot_feed = OpdsFeedConfig {
        id: "feed-official-dot-url".into(),
        name: "官方尾点 URL 伪装".into(),
        url: " HTTPS://ZH.WIKISOURCE.ORG.:443/w/api.php ".into(),
        acknowledged: true,
        extra_download_hosts: vec![
            " WWW.GUTENBERG.ORG. ".into(),
            " openlibrary.org. ".into(),
            "www.gutenberg.org".into(),
        ],
    };

    // 目录 URL 与额外下载主机里的尾点官方主机都不进入放宽名单。
    let derived =
        online::user_feed_hosts_from_feeds(&[official_dot_feed.clone(), trap_feed.clone()]);
    assert_eq!(derived, vec!["127.0.0.1", "cdn.example.com"]);
    let ctx = production_ctx(&setup).with_user_feed_hosts(derived);
    assert_eq!(ctx.network, NetworkPolicy::Production);

    // 尾点官方 FQDN 的 http/https、大小写/空白形式一律保持 Production。
    for official in [
        "https://zh.wikisource.org./w/api.php",
        "http://zh.wikisource.org./w/api.php",
        " https://WWW.GUTENBERG.ORG./catalog/1 ",
        "http://www.gutenberg.org./cache/epub/11/pg11.epub",
        "https://openlibrary.org./search.json",
        "http://openlibrary.org./search.json",
        "https://ZH.WIKISOURCE.ORG.:443/w/api.php",
        official_dot_feed.url.as_str(),
    ] {
        assert_eq!(
            ctx.policy_for(official),
            NetworkPolicy::Production,
            "{official} 必须保持 Production"
        );
    }
    // 普通自建/回环/自定义主机保持既有放宽行为。
    assert_eq!(
        ctx.policy_for(&trap_feed_url),
        NetworkPolicy::UserFeed {
            allowed_host: "127.0.0.1".into()
        }
    );
    assert_eq!(
        ctx.policy_for("http://cdn.example.com/books/a.epub"),
        NetworkPolicy::UserFeed {
            allowed_host: "cdn.example.com".into()
        }
    );

    // 纯尾点官方配置不登记 user-opds（避免空的 allowlist）。
    let official_only_registry = ProviderRegistry::with_user_opds_feeds(vec![official_dot_feed]);
    assert!(
        official_only_registry
            .get(&ProviderId::new("user-opds"))
            .is_none()
    );

    // user-opds 解析到尾点官方票据：白名单拒绝，只读本地目录，零官方主机/EPUB 请求。
    let registry = ProviderRegistry::with_user_opds_feeds(vec![trap_feed]);
    let registration = registry
        .get(&ProviderId::new("user-opds"))
        .expect("回环目录主机应登记 user-opds");
    assert_eq!(
        registration.allowed_hosts,
        vec!["127.0.0.1", "cdn.example.com"]
    );
    let request = DownloadRequest {
        id: BookId {
            provider: ProviderId::new("user-opds"),
            value: "urn:book:demo".into(),
        },
        format: None,
    };
    let err = online::resolve_download(&registry, &ctx, &request).unwrap_err();
    assert!(matches!(err, ProviderError::Invalid(_)), "{err:?}");
    let text = err.to_string();
    assert!(text.contains("主机白名单"), "{text}");
    assert!(text.contains("www.gutenberg.org"), "{text}");
    assert_eq!(requests(stub, "/opds/official-dot-trap.xml"), 1);
    assert_eq!(requests(stub, "/opds/books/demo.epub"), 0);
    assert_eq!(
        stub.recorded_requests().len(),
        1,
        "尾点官方主机票据必须零取回"
    );
}
