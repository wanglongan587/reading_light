mod setup;
mod stub_servers;

use glow_core::{
    AiSettings, LocalSecrets, TtsSettings, book_context, clipper, opds, rss,
    tts::{
        self, OpenAiCompatibleTtsProvider, SynthAudio, TtsProvider, TtsRequest, TtsRuntimeConfig,
    },
};
use setup::GlowTestSetup;
use stub_servers::FaultAction;

#[test]
fn tts_synthesis_writes_tts_cache_and_second_call_skips_http() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();

    let audio_payload = [0x49u8, 0x44, 0x33, 0x04, 0x00, 0x00, 0x00, 0x00].repeat(64); // 512 bytes
    assert_eq!(audio_payload.len(), 512);
    stub.set_tts_audio(audio_payload.clone());

    let tts_settings = TtsSettings {
        provider: "openai_compatible".into(),
        api_base_url: stub.url("/v1"),
        model: "tts-1".into(),
        voice: "zh-CN-XiaoxiaoNeural".into(),
        rate: 1.0,
        ..Default::default()
    };
    let cfg = TtsRuntimeConfig::from_store(
        &tts_settings,
        &AiSettings::default(),
        &LocalSecrets::default(),
        setup.data_dir(),
    );
    let provider = OpenAiCompatibleTtsProvider::from_config(&cfg).unwrap();
    let req = TtsRequest {
        text: "夜晚的台灯亮着，适合安静读几页散文。",
        voice: "zh-CN-XiaoxiaoNeural",
        rate: 1.0,
    };

    // First call hits /v1/audio/speech and populates tts_cache
    let first = provider.synthesize(&req).unwrap();
    match first {
        SynthAudio::Mp3(bytes) => assert_eq!(bytes, audio_payload),
        SynthAudio::Wav(_) => panic!("expected Mp3 from OpenAiCompatibleTtsProvider"),
    }
    assert_eq!(stub.recorded_requests_for("/v1/audio/speech").len(), 1);
    assert_eq!(tts::cache_stats(setup.data_dir()), (1, 512));

    // Queue HTTP 500 on /v1/audio/speech; second call MUST hit disk cache and skip HTTP!
    stub.fail_next(
        "/v1/audio/speech",
        1,
        FaultAction::text_status(500, "tts server down"),
    );
    let second = provider.synthesize(&req).unwrap();
    match second {
        SynthAudio::Mp3(bytes) => assert_eq!(bytes, audio_payload),
        SynthAudio::Wav(_) => panic!("expected cached Mp3"),
    }
    assert_eq!(
        stub.recorded_requests_for("/v1/audio/speech").len(),
        1,
        "cache hit must skip HTTP request"
    );

    // Clear cache and verify HTTP fault (and corrupt <128-byte audio) return Err without caching
    assert_eq!(tts::clear_cache(setup.data_dir()).unwrap(), 1);
    assert_eq!(tts::cache_stats(setup.data_dir()), (0, 0));

    // Consume the queued 500 fault
    assert!(provider.synthesize(&req).is_err());
    assert_eq!(tts::cache_stats(setup.data_dir()), (0, 0));

    // Tiny corrupt payload (<= 128 bytes) must be rejected and not written to cache
    stub.set_tts_audio(vec![1u8; 64]);
    assert!(provider.synthesize(&req).is_err());
    assert_eq!(tts::cache_stats(setup.data_dir()), (0, 0));
}

#[test]
fn opds_catalog_fetch_downloads_and_imports_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();

    let epub_bytes = glow_core::library::text_epub(
        "第一章 远行\n火车驶过清晨的田野。\n第二章 归来\n灯火在远处的山坡亮起。",
        "山坡灯火",
        "陈风",
    )
    .unwrap();
    stub.register_route("/opds/books/demo.epub", "application/epub+zip", epub_bytes);

    let feed_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>微光测试书源</title>
  <entry>
    <id>urn:book:demo</id>
    <title>山坡灯火</title>
    <author><name>陈风</name></author>
    <summary>一本适合睡前慢读的小书。</summary>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="/opds/books/demo.epub"/>
  </entry>
  <entry>
    <id>urn:book:unsafe</id>
    <title>恶意本地路径</title>
    <link rel="http://opds-spec.org/acquisition" type="application/epub+zip" href="file:///etc/passwd"/>
  </entry>
</feed>"#;
    stub.register_route(
        "/opds/feed.xml",
        "application/atom+xml; charset=utf-8",
        feed_xml.as_bytes().to_vec(),
    );

    let mut store = setup.open_store().unwrap();
    let feed_url = stub.url("/opds/feed.xml");
    store
        .add_opds_feed_acknowledged("测试 OPDS".into(), feed_url.clone(), true)
        .unwrap();

    let feed =
        opds::fetch_feed_with_policy(&feed_url, glow_core::netguard::NetworkPolicy::DevLoopback)
            .unwrap();
    assert_eq!(feed.title, "微光测试书源");
    assert_eq!(
        feed.entries.len(),
        1,
        "unsafe file:// entry must be filtered"
    );
    assert_eq!(feed.entries[0].title, "山坡灯火");

    let dl_url = feed.entries[0].epub_url.as_deref().unwrap();
    let downloaded =
        opds::download_epub_with_policy(dl_url, glow_core::netguard::NetworkPolicy::DevLoopback)
            .unwrap();
    let book_id = store.import_epub_bytes(downloaded).unwrap();

    // Reopen Store and verify book + EPUB file persist
    let reopened = setup.open_store().unwrap();
    assert!(reopened.state.books.iter().any(|b| b.id == book_id));
    assert!(
        setup
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("book.epub")
            .exists()
    );

    // Fault / corrupt XML checks
    assert!(
        opds::fetch_feed_with_policy(
            &stub.url("/opds/missing.xml"),
            glow_core::netguard::NetworkPolicy::DevLoopback
        )
        .is_err()
    );
    stub.register_route(
        "/opds/corrupt.xml",
        "application/xml",
        b"<not-valid-xml".to_vec(),
    );
    assert!(
        opds::fetch_feed_with_policy(
            &stub.url("/opds/corrupt.xml"),
            glow_core::netguard::NetworkPolicy::DevLoopback
        )
        .is_err()
    );
}

#[test]
fn rss_feed_fetch_and_compile_weekend_digest_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();

    let rss_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/">
  <channel>
    <title>松风通讯</title>
    <link>http://127.0.0.1/rss</link>
    <description>周末慢读</description>
    <item>
      <title>雨夜煮茶</title>
      <link>http://127.0.0.1/posts/tea</link>
      <guid>rss-1</guid>
      <pubDate>Fri, 27 Nov 2026 20:00:00 GMT</pubDate>
      <content:encoded><![CDATA[<p>烧开一壶泉水，看茶叶在玻璃壶里慢慢舒展。</p>]]></content:encoded>
    </item>
    <item>
      <title>旧书店角落</title>
      <link>http://127.0.0.1/posts/bookstore</link>
      <guid>rss-2</guid>
      <pubDate>Sat, 28 Nov 2026 10:00:00 GMT</pubDate>
      <content:encoded><![CDATA[<p>木书架后面总能翻到意想不到的旧版诗集。</p>]]></content:encoded>
    </item>
  </channel>
</rss>"#;

    let atom_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Quiet Notebook</title>
  <entry>
    <id>atom-1</id>
    <title>Sunday Morning Desk</title>
    <link href="http://127.0.0.1/posts/desk" rel="alternate"/>
    <author><name>Clara</name></author>
    <content type="html">&lt;p&gt;Warm lamp light and a calm notebook before noon.&lt;/p&gt;</content>
  </entry>
</feed>"#;

    stub.register_route(
        "/rss/week.xml",
        "application/rss+xml",
        rss_xml.as_bytes().to_vec(),
    );
    stub.register_route(
        "/atom/week.xml",
        "application/atom+xml",
        atom_xml.as_bytes().to_vec(),
    );

    let feed1 = rss::fetch_feed(&stub.url("/rss/week.xml")).unwrap();
    let feed2 = rss::fetch_feed(&stub.url("/atom/week.xml")).unwrap();
    assert_eq!(feed1.items.len(), 2);
    assert_eq!(feed2.items.len(), 1);

    let mut entries = Vec::new();
    for item in feed1.items {
        entries.push((feed1.title.clone(), item));
    }
    for item in feed2.items {
        entries.push((feed2.title.clone(), item));
    }
    let digest_bytes =
        rss::compile_weekend_digest("微光周末慢读小报 · 2026-11-29", "2026-11-29", &entries)
            .unwrap();

    let mut store = setup.open_store().unwrap();
    let book_id = store
        .import_epub_bytes_tagged(digest_bytes.clone(), "digest", &["慢读箱", "周末慢读小报"])
        .unwrap();

    let chapters = book_context::extract_epub_chapters(&digest_bytes).unwrap();
    assert_eq!(chapters.len(), 4); // preface + 3 articles
    assert!(chapters[1].text.contains("茶叶在玻璃壶里慢慢舒展"));
    assert!(chapters[2].text.contains("木书架后面"));
    assert!(chapters[3].text.contains("Warm lamp light"));

    let reopened = setup.open_store().unwrap();
    let stored = reopened
        .state
        .books
        .iter()
        .find(|b| b.id == book_id)
        .unwrap();
    assert_eq!(stored.format, "digest");
    assert!(stored.tags.iter().any(|t| t == "周末慢读小报"));
}

#[test]
fn web_clipper_fetch_sanitizes_and_imports_article_epub() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();

    let html = r#"<!doctype html>
<html>
  <head>
    <title>在雨夜读完一首短诗 | 静思随笔</title>
    <meta name="author" content="沈清" />
    <meta property="og:site_name" content="静思随笔" />
    <script>window.evilXss = "XSS_MARKER_SHOULD_NOT_SURVIVE";</script>
  </head>
  <body>
    <nav><a href="/">首页导航</a></nav>
    <div class="sidebar">SIDEBAR_AD_NOISE_MARKER 立即订阅促销</div>
    <main>
      <article>
        <h1>在雨夜读完一首短诗</h1>
        <p>窗外的雨丝细密而平稳，台灯在桌面投下一圈温柔的橘色光晕。</p>
        <p>把手机放到另一个房间之后，一行诗句竟然有了足够呼吸的空间。</p>
      </article>
    </main>
  </body>
</html>"#;
    stub.register_route(
        "/articles/calm.html",
        "text/html; charset=utf-8",
        html.as_bytes().to_vec(),
    );

    let article_url = stub.url("/articles/calm.html");
    let article = clipper::fetch_and_extract_with_policy(
        &article_url,
        glow_core::netguard::NetworkPolicy::DevLoopback,
    )
    .unwrap();
    let epub_bytes = clipper::article_to_epub(&article).unwrap();

    let mut store = setup.open_store().unwrap();
    let book_id = store
        .import_epub_bytes_tagged(epub_bytes.clone(), "web", &["慢读箱", "网页剪藏"])
        .unwrap();

    let chapters = book_context::extract_epub_chapters(&epub_bytes).unwrap();
    assert_eq!(chapters.len(), 1);
    assert!(chapters[0].text.contains("窗外的雨丝细密而平稳"));
    assert!(!chapters[0].text.contains("XSS_MARKER_SHOULD_NOT_SURVIVE"));
    assert!(!chapters[0].text.contains("SIDEBAR_AD_NOISE_MARKER"));

    let reopened = setup.open_store().unwrap();
    let stored = reopened
        .state
        .books
        .iter()
        .find(|b| b.id == book_id)
        .unwrap();
    assert_eq!(stored.title, "在雨夜读完一首短诗");
    assert_eq!(stored.format, "web");
    assert!(stored.tags.iter().any(|t| t == "网页剪藏"));

    // Fault injection: HTTP 500 returns Err
    stub.fail_next(
        "/articles/calm.html",
        1,
        FaultAction::text_status(500, "clip failed"),
    );
    assert!(
        clipper::fetch_and_extract_with_policy(
            &article_url,
            glow_core::netguard::NetworkPolicy::DevLoopback
        )
        .is_err()
    );
}
