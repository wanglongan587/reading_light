#![allow(dead_code)]

use crate::stub_servers::StubServers;
use anyhow::Result;
use glow_core::Store;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use tempfile::TempDir;

static CRYPTO_INIT: OnceLock<()> = OnceLock::new();

pub struct GlowTestSetup {
    temp: TempDir,
    data_dir: PathBuf,
    stubs: Option<StubServers>,
}

impl GlowTestSetup {
    pub fn new() -> Result<Self> {
        CRYPTO_INIT.get_or_init(|| {
            let _ = rustls::crypto::ring::default_provider().install_default();
        });
        let temp = tempfile::tempdir()?;
        let data_dir = temp.path().join("data");
        std::fs::create_dir_all(&data_dir)?;
        Ok(Self {
            temp,
            data_dir,
            stubs: None,
        })
    }

    pub fn with_stubs() -> Result<Self> {
        let mut setup = Self::new()?;
        setup.stubs = Some(StubServers::start());
        Ok(setup)
    }

    pub fn root(&self) -> &Path {
        self.temp.path()
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn open_store(&self) -> Result<Store> {
        Store::open(self.data_dir.clone())
    }

    pub fn stubs(&self) -> &StubServers {
        self.stubs
            .as_ref()
            .expect("GlowTestSetup was created without StubServers (use with_stubs())")
    }

    pub fn import_sample_epub(
        &self,
        store: &mut Store,
        title: &str,
        author: &str,
        body: &str,
    ) -> Result<String> {
        let bytes = glow_core::library::text_epub(body, title, author)?;
        store.import_epub_bytes(bytes)
    }

    pub fn sample_multi_chapter_epub(&self) -> Result<Vec<u8>> {
        let mut files = BTreeMap::new();
        files.insert("mimetype".into(), b"application/epub+zip".to_vec());
        files.insert(
            "META-INF/container.xml".into(),
            br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_vec(),
        );
        let chapters = [
            (
                "第一章 雾港来信",
                "陈默收到了一封没有署名的信。信封里藏着 MARKER_CH1_PAST_SECRET 这句暗号，以及林岚在旧书店留下的钥匙。",
            ),
            (
                "第二章 钟楼旧影",
                "午夜两点，陈默与苏晴来到老钟楼。他们发现了 MARKER_CH2_CURRENT_READ 的线索，却不知暗处有人正在注视。",
            ),
            (
                "第三章 真正幕后",
                "原来一直协助调查的镇长才是真凶！SPOILER_CH3_VILLAIN_MAYOR 的身份在这一章彻底暴露。",
            ),
            (
                "第四章 黎明终章",
                "在最后的大结局中，钥匙打开了灯塔地下室，SPOILER_CH4_FINAL_ENDING 揭晓了十年前失踪案的全部真相。",
            ),
        ];

        let mut manifest = String::new();
        let mut spine = String::new();
        let mut nav = String::new();
        for (i, (title, body)) in chapters.iter().enumerate() {
            manifest.push_str(&format!(
                "<item id=\"c{i}\" href=\"c{i}.xhtml\" media-type=\"application/xhtml+xml\"/>"
            ));
            spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
            nav.push_str(&format!("<li><a href=\"c{i}.xhtml\">{title}</a></li>"));
            let xhtml = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body><h1>{title}</h1><p id=\"p0\">{body}</p></body></html>"
            );
            files.insert(format!("c{i}.xhtml"), xhtml.into_bytes());
        }
        files.insert(
            "book.opf".into(),
            format!(
                "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"id\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"id\">multi-ch-spoiler-test</dc:identifier><dc:title>雾港谜案</dc:title><dc:creator>微光测试集</dc:creator><dc:language>zh-CN</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>{manifest}</manifest><spine>{spine}</spine></package>"
            )
            .into_bytes(),
        );
        files.insert(
            "nav.xhtml".into(),
            format!(
                "<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>目录</title></head><body><nav epub:type=\"toc\"><ol>{nav}</ol></nav></body></html>"
            )
            .into_bytes(),
        );
        glow_core::library::pack(&files)
    }

    pub fn sample_png_bytes() -> &'static [u8] {
        include_bytes!("../../assets/glow-icon.png")
    }
}
