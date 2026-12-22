use gpui_kit::*;
use gpui_webview::WebView;
use std::{
    borrow::Cow,
    io::{Read as _, Seek as _, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, SyncSender, TrySendError},
    },
};

gpui_kit::assets::icon_assets!(
    ExtraIcons,
    [
        AArrowDown,
        ArrowUpRight,
        AudioLines,
        Bookmark,
        CircleAlert,
        Clock,
        Cloud,
        CloudRain,
        Columns2,
        Command,
        Copy,
        Database,
        Download,
        Ellipsis,
        Eye,
        Feather,
        FileText,
        Flame,
        Focus,
        Highlighter,
        Hourglass,
        Image,
        ImageDown,
        Keyboard,
        Leaf,
        LibraryBig,
        ListTree,
        MessageCircleHeart,
        Minimize2,
        NotebookPen,
        Palette,
        PenLine,
        Quote,
        Radio,
        RefreshCw,
        ScrollText,
        Settings2,
        ShieldCheck,
        SlidersHorizontal,
        Sparkles,
        Star,
        StickyNote,
        Timer,
        Trash,
        Volume1,
        Volume2,
        VolumeX,
        WandSparkles,
        Wind,
        X
    ]
);

pub fn origin() -> &'static str {
    if cfg!(target_os = "windows") {
        "http://glow.localhost"
    } else {
        "glow://localhost"
    }
}

pub fn radio_origin() -> &'static str {
    if cfg!(target_os = "windows") {
        "http://glowradio.localhost"
    } else {
        "glowradio://localhost"
    }
}

/// Font files embedded once in the binary and shared by both WebViews (`/fonts/<file>` on the
/// reader and radio protocols) and the native text system (`cx.text_system().add_fonts`).
/// Sources, versions, checksums and licences: `assets/SOURCES.md` + `THIRD_PARTY_NOTICES.md`.
pub const EMBEDDED_FONTS: &[(&str, &[u8])] = &[
    (
        "LXGWWenKaiLite-Regular.ttf",
        include_bytes!("../../../assets/fonts/LXGWWenKaiLite-Regular.ttf"),
    ),
    (
        "LXGWWenKaiLite-Medium.ttf",
        include_bytes!("../../../assets/fonts/LXGWWenKaiLite-Medium.ttf"),
    ),
    (
        "Newsreader16pt-Regular.ttf",
        include_bytes!("../../../assets/fonts/Newsreader16pt-Regular.ttf"),
    ),
    (
        "Newsreader16pt-Medium.ttf",
        include_bytes!("../../../assets/fonts/Newsreader16pt-Medium.ttf"),
    ),
];

/// Family name the embedded 霞鹜文楷 faces report to the native text system (nameID 16 / 1).
pub const EMBEDDED_EDITORIAL_FAMILY: &str = "LXGW WenKai Lite";

fn embedded_font(name: &str) -> Option<&'static [u8]> {
    EMBEDDED_FONTS
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, bytes)| *bytes)
}

const RADIO_ALLOWED_ORIGINS: &[&str] = &[
    "http://glowradio.localhost",
    "https://glowradio.localhost",
    "glowradio://localhost",
];

const MAX_RANGE_CHUNK_BYTES: u64 = 2 * 1024 * 1024;

const RADIO_SCENE_ASSETS: &[&str] = &[
    "scene.png",
    "scene-totoro.png",
    "scene-spirited.png",
    "scene-howl.png",
    "scene-kiki.png",
    "scene-lantern.png",
    "scene-night.png",
    "scene-prism.png",
];

pub fn webview_data_dir(root: &Path) -> PathBuf {
    root.join("webview")
}

#[cfg(target_os = "windows")]
struct RawParent(wry::raw_window_handle::RawWindowHandle);

#[cfg(target_os = "windows")]
impl wry::raw_window_handle::HasWindowHandle for RawParent {
    fn window_handle(
        &self,
    ) -> Result<wry::raw_window_handle::WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        // SAFETY: `RawWindowHandle` is captured from the live GPUI `Window` on the UI thread,
        // and `build_as_child` runs on that same UI thread while the window remains open.
        Ok(unsafe { wry::raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

fn empty_500() -> wry::http::Response<Cow<'static, [u8]>> {
    let mut resp = wry::http::Response::new(Cow::Borrowed(&[][..]));
    *resp.status_mut() = wry::http::StatusCode::INTERNAL_SERVER_ERROR;
    resp
}

fn apply_cors_headers(
    builder: wry::http::response::Builder,
    req_origin: Option<&str>,
) -> wry::http::response::Builder {
    let allow_origin: &'static str = req_origin
        .map(str::trim)
        .and_then(|origin| {
            RADIO_ALLOWED_ORIGINS
                .iter()
                .copied()
                .find(|&allowed| allowed == origin)
        })
        .unwrap_or_else(radio_origin);
    builder
        .header("Access-Control-Allow-Origin", allow_origin)
        .header("Vary", "Origin")
        .header(
            "Access-Control-Expose-Headers",
            "Content-Range, Content-Length, Accept-Ranges",
        )
        .header("X-Content-Type-Options", "nosniff")
        .header("Cache-Control", "no-store")
}

fn build_radio_response(
    status: u16,
    mime: &str,
    body: Cow<'static, [u8]>,
    req_origin: Option<&str>,
    extra: &[(&str, &str)],
) -> wry::http::Response<Cow<'static, [u8]>> {
    let mut builder = apply_cors_headers(
        wry::http::Response::builder()
            .status(status)
            .header("Content-Type", mime)
            // The stage assets are embedded in the binary: never let the WebView2 profile
            // serve a stale radio.html / radio.js / radio.css after an app update.
            .header("Cache-Control", "no-store, max-age=0"),
        req_origin,
    );
    for &(k, v) in extra {
        builder = builder.header(k, v);
    }
    builder.body(body).unwrap_or_else(|_| empty_500())
}

fn build_radio_font_response(
    body: Cow<'static, [u8]>,
    req_origin: Option<&str>,
) -> wry::http::Response<Cow<'static, [u8]>> {
    apply_cors_headers(
        wry::http::Response::builder()
            .status(200)
            .header("Content-Type", "font/ttf")
            .header("Cache-Control", "public, max-age=3600"),
        req_origin,
    )
    .body(body)
    .unwrap_or_else(|_| empty_500())
}

fn parse_byte_range(header: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let trimmed = header.trim();
    if !trimmed
        .get(..6)
        .is_some_and(|p| p.eq_ignore_ascii_case("bytes="))
    {
        return None;
    }
    let spec = &trimmed[6..];
    if spec.contains(',') {
        return None;
    }
    let (start_str, end_str) = spec.split_once('-')?;
    let start_s = start_str.trim();
    let end_s = end_str.trim();
    if start_s.is_empty() {
        let suffix = end_s.parse::<u64>().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total.saturating_sub(suffix);
        return Some((start, total - 1));
    }
    let start = start_s.parse::<u64>().ok()?;
    if start >= total {
        return None;
    }
    if end_s.is_empty() {
        Some((start, total - 1))
    } else {
        let end = end_s.parse::<u64>().ok()?;
        if start > end {
            return None;
        }
        Some((start, end.min(total - 1)))
    }
}

struct RadioBgIoRequest {
    file_name: String,
    method: String,
    range: Option<String>,
    origin: Option<String>,
    responder: wry::RequestAsyncResponder,
}

fn serve_custom_bg_request(
    root: &Path,
    req: &RadioBgIoRequest,
) -> wry::http::Response<Cow<'static, [u8]>> {
    let origin = req.origin.as_deref();
    if req.method == "OPTIONS" {
        return build_radio_response(
            204,
            "text/plain",
            Cow::Borrowed(&[][..]),
            origin,
            &[
                ("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS"),
                ("Access-Control-Allow-Headers", "Range"),
            ],
        );
    }
    if req.method != "GET" && req.method != "HEAD" {
        return build_radio_response(405, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    }
    if !glow_core::valid_radio_bg_file(&req.file_name) {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    }
    let bg_dir = root.join("radio_bg");
    let Ok(canon_dir) = bg_dir.canonicalize() else {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    };
    let Ok(canon_file) = bg_dir.join(&req.file_name).canonicalize() else {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    };
    if !canon_file.starts_with(&canon_dir) || !canon_file.is_file() {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    }
    let Ok(mut file) = std::fs::File::open(&canon_file) else {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    };
    let Ok(meta) = file.metadata() else {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    };
    let total = meta.len();
    if total == 0 {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    }
    let mut header = [0u8; 16];
    let n = file.read(&mut header).unwrap_or(0);
    let Some(kind) = glow_core::sniff_radio_bg_media(&header[..n]) else {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    };
    let ext = canon_file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if !kind.matches_extension(ext) || total > kind.max_bytes() {
        return build_radio_response(404, "text/plain", Cow::Borrowed(&[][..]), origin, &[]);
    }
    let mime = kind.mime();
    let total_str = total.to_string();

    if req.method == "HEAD" {
        return build_radio_response(
            200,
            mime,
            Cow::Borrowed(&[][..]),
            origin,
            &[("Content-Length", &total_str), ("Accept-Ranges", "bytes")],
        );
    }

    let (status, start, clamped_end) = if let Some(range_hdr) = req.range.as_deref() {
        let Some((start, end)) = parse_byte_range(range_hdr, total) else {
            let content_range = format!("bytes */{total}");
            return build_radio_response(
                416,
                "text/plain",
                Cow::Borrowed(&[][..]),
                origin,
                &[
                    ("Content-Range", &content_range),
                    ("Accept-Ranges", "bytes"),
                ],
            );
        };
        let clamped_end = end
            .min(start.saturating_add(MAX_RANGE_CHUNK_BYTES - 1))
            .min(total - 1);
        (206u16, start, clamped_end)
    } else if kind.is_video() {
        let clamped_end = (MAX_RANGE_CHUNK_BYTES - 1).min(total - 1);
        (206u16, 0u64, clamped_end)
    } else {
        (200u16, 0u64, total - 1)
    };

    let want_len = clamped_end - start + 1;
    if file.seek(SeekFrom::Start(start)).is_err() {
        return empty_500();
    }
    let mut buf = Vec::with_capacity(want_len.min(MAX_RANGE_CHUNK_BYTES) as usize);
    if file.take(want_len).read_to_end(&mut buf).is_err() {
        return empty_500();
    }
    let len_str = buf.len().to_string();
    if status == 206 {
        let content_range = format!("bytes {start}-{clamped_end}/{total}");
        build_radio_response(
            206,
            mime,
            Cow::Owned(buf),
            origin,
            &[
                ("Content-Range", &content_range),
                ("Content-Length", &len_str),
                ("Accept-Ranges", "bytes"),
            ],
        )
    } else {
        build_radio_response(
            200,
            mime,
            Cow::Owned(buf),
            origin,
            &[("Content-Length", &len_str), ("Accept-Ranges", "bytes")],
        )
    }
}

fn web_context(root: &Path) -> anyhow::Result<wry::WebContext> {
    let data = webview_data_dir(root);
    std::fs::create_dir_all(&data)?;
    Ok(wry::WebContext::new(Some(data)))
}

fn radio_stage_builder(
    context: &mut wry::WebContext,
    session: String,
    root: PathBuf,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> anyhow::Result<wry::WebViewBuilder<'_>> {
    let url = format!("{}/radio.html?session={session}", radio_origin());
    let expected = url.clone();
    let ipc_url = url.clone();

    let (bg_tx, bg_rx) = mpsc::sync_channel::<RadioBgIoRequest>(64);
    let bg_root = root.clone();
    std::thread::Builder::new()
        .name("glow-radio-bg-io".into())
        .spawn(move || {
            while let Ok(req) = bg_rx.recv() {
                let resp = serve_custom_bg_request(&bg_root, &req);
                req.responder.respond(resp);
            }
        })?;

    let static_root = root.clone();
    let builder = wry::WebViewBuilder::new_with_web_context(context)
        .with_background_color((0x12, 0x0f, 0x0d, 255))
        .with_asynchronous_custom_protocol("glowradio".into(), move |_, request, responder| {
            let req_origin = request
                .headers()
                .get("origin")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let method = request.method().as_str().to_owned();
            let path = request.uri().path().trim_start_matches('/').to_owned();

            if let Some(file_name) = path.strip_prefix("custom-bg/") {
                let range = request
                    .headers()
                    .get("range")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
                let io_req = RadioBgIoRequest {
                    file_name: file_name.to_owned(),
                    method,
                    range,
                    origin: req_origin.clone(),
                    responder,
                };
                if let Err(TrySendError::Full(req) | TrySendError::Disconnected(req)) =
                    bg_tx.try_send(io_req)
                {
                    req.responder.respond(build_radio_response(
                        503,
                        "text/plain",
                        Cow::Borrowed(&[][..]),
                        req.origin.as_deref(),
                        &[],
                    ));
                }
                return;
            }

            if method == "OPTIONS" {
                responder.respond(build_radio_response(
                    204,
                    "text/plain",
                    Cow::Borrowed(&[][..]),
                    req_origin.as_deref(),
                    &[("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS")],
                ));
                return;
            }

            // Embedded stage fonts (assets/fonts): same bytes the reader serves, cached for an hour
            // so the lyric card does not re-read 14 MB on every reload.
            if let Some(file_name) = path.strip_prefix("fonts/") {
                let body = match embedded_font(file_name) {
                    Some(bytes) if method != "HEAD" => Cow::Borrowed(bytes),
                    Some(_) => Cow::Borrowed(&[][..]),
                    None => {
                        responder.respond(build_radio_response(
                            404,
                            "text/plain",
                            Cow::Borrowed(&[][..]),
                            req_origin.as_deref(),
                            &[],
                        ));
                        return;
                    }
                };
                responder.respond(build_radio_font_response(body, req_origin.as_deref()));
                return;
            }

            let (mime, data): (&str, Option<Cow<'static, [u8]>>) = match path.as_str() {
                "radio.html" => (
                    "text/html; charset=utf-8",
                    Some(Cow::Borrowed(include_bytes!(
                        "../../../web/dist/radio.html"
                    ))),
                ),
                "radio.js" => (
                    "text/javascript; charset=utf-8",
                    Some(Cow::Borrowed(include_bytes!("../../../web/dist/radio.js"))),
                ),
                "radio.css" => (
                    "text/css; charset=utf-8",
                    Some(Cow::Borrowed(include_bytes!("../../../web/dist/radio.css"))),
                ),
                _ if path.starts_with("assets/") => {
                    let asset_name = &path["assets/".len()..];
                    if RADIO_SCENE_ASSETS.contains(&asset_name) {
                        ("image/png", Assets.load(asset_name).ok().flatten())
                    } else {
                        ("text/plain", None)
                    }
                }
                _ if path.starts_with("theme/") && glow_core::library::safe_path(&path) => {
                    let local = static_root.join("themes").join(&path[6..]);
                    let allowed = local
                        .canonicalize()
                        .ok()
                        .zip(static_root.join("themes").canonicalize().ok())
                        .is_some_and(|(p, r)| p.starts_with(r));
                    let ext = local
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(str::to_ascii_lowercase)
                        .unwrap_or_default();
                    let mime = match ext.as_str() {
                        "ttf" => "font/ttf",
                        "otf" => "font/otf",
                        _ => "application/octet-stream",
                    };
                    (
                        mime,
                        if allowed && (ext == "ttf" || ext == "otf") {
                            std::fs::read(local).ok().map(Cow::Owned)
                        } else {
                            None
                        },
                    )
                }
                _ => ("text/plain", None),
            };

            let status = if data.is_some() { 200 } else { 404 };
            let body = if method == "HEAD" {
                Cow::Borrowed(&[][..])
            } else {
                data.unwrap_or_else(|| Cow::Borrowed(&[][..]))
            };
            responder.respond(build_radio_response(
                status,
                mime,
                body,
                req_origin.as_deref(),
                &[],
            ));
        })
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == ipc_url
                && request.body().len() <= 32 * 1024
                && tx.try_send(request.body().clone()).is_ok()
            {
                on_ipc();
            }
        })
        .with_navigation_handler(move |next| next == expected || next.starts_with("blob:"))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_url(url);

    Ok(builder)
}

#[cfg(target_os = "windows")]
pub async fn build_radio_stage_raw(
    raw_handle: wry::raw_window_handle::RawWindowHandle,
    session: String,
    root: PathBuf,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> anyhow::Result<wry::WebView> {
    let mut context = web_context(&root)?;
    radio_stage_builder(&mut context, session, root, tx, on_ipc)?
        .build_as_child_async(&RawParent(raw_handle)).await.map_err(|e| {
            anyhow::anyhow!("深夜电台动态舞台启动失败：{e}。Windows 请确认已安装 Microsoft Edge WebView2 Runtime。")
        })
}

#[allow(dead_code)]
pub fn create_radio_stage(
    window: &mut Window,
    cx: &mut App,
    session: String,
    root: PathBuf,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> anyhow::Result<Entity<WebView>> {
    let mut context = web_context(&root)?;
    let builder = radio_stage_builder(&mut context, session, root, tx, on_ipc)?;
    {
        let mut outcome = None;
        let entity = cx.new(|cx| {
            let result = WebView::build(builder, window, cx);
            match result {
                Ok(view) => Some(view),
                Err(e) => {
                    outcome = Some(e);
                    None
                }
            }
        });
        let view = entity.update(cx, |slot, _| slot.take());
        match view {
            Some(view) => Ok(cx.new(|_| view)),
            None => Err(anyhow::anyhow!(
                "深夜电台动态舞台启动失败：{}。Windows 请确认已安装 Microsoft Edge WebView2 Runtime。",
                outcome.map(|e| e.to_string()).unwrap_or_default()
            )),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ReaderBootTheme {
    pub paper_hex: String,
    pub text_hex: String,
    pub dark: bool,
}

// Each WebView gets exactly one book. Until the user opens it the renderer
// has access only to the application assets, never a previous book.
pub type ReaderPayload = Arc<std::sync::OnceLock<Vec<u8>>>;

fn reader_builder(
    context: &mut wry::WebContext,
    session: String,
    book: ReaderPayload,
    root: PathBuf,
    boot_theme: ReaderBootTheme,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> wry::WebViewBuilder<'_> {
    let url = format!("{}/index.html?session={session}", origin());
    let expected = url.clone();
    let ipc_url = url.clone();
    let paper_u32 = glow_core::theme::color(&boot_theme.paper_hex).unwrap_or(0xf8fcff);
    let bg_rgba = (
        ((paper_u32 >> 16) & 255) as u8,
        ((paper_u32 >> 8) & 255) as u8,
        (paper_u32 & 255) as u8,
        255u8,
    );
    let safe_paper = if glow_core::theme::color(&boot_theme.paper_hex).is_some() {
        boot_theme.paper_hex
    } else {
        "#f8fcff".to_owned()
    };
    let safe_text = if glow_core::theme::color(&boot_theme.text_hex).is_some() {
        boot_theme.text_hex
    } else {
        "#1a324c".to_owned()
    };
    let initial_dark = boot_theme.dark;
    wry::WebViewBuilder::new_with_web_context(context)
        .with_background_color(bg_rgba)
        .with_custom_protocol("glow".into(), move |_, request| {
            let path = request.uri().path().trim_start_matches('/');
            let (mime, data): (&str, Option<Cow<'static, [u8]>>) = match path {
                "index.html" => {
                    let raw = include_str!("../../../web/dist/index.html");
                    let dark_attr = if initial_dark { " data-dark=\"yes\"" } else { "" };
                    let scheme = if initial_dark { "dark" } else { "light" };
                    let boot_style = format!(
                        "<style id=\"glow-boot-theme\">:root{{color-scheme:{scheme};--paper:{safe_paper};--ink:{safe_text}}}html,body{{background:{safe_paper};color:{safe_text}}}</style></head>"
                    );
                    let patched = raw
                        .replacen("<html ", &format!("<html{dark_attr} "), 1)
                        .replacen("</head>", &boot_style, 1);
                    (
                        "text/html; charset=utf-8",
                        Some(Cow::Owned(patched.into_bytes())),
                    )
                }
                "reader.js" => (
                    "text/javascript; charset=utf-8",
                    Some(Cow::Borrowed(include_bytes!(
                        "../../../web/dist/reader.js"
                    ))),
                ),
                "reader.css" => (
                    "text/css; charset=utf-8",
                    Some(Cow::Borrowed(include_bytes!(
                        "../../../web/dist/reader.css"
                    ))),
                ),
                "book.epub" => (
                    "application/epub+zip",
                    book.get().map(|bytes| Cow::Owned(bytes.clone())),
                ),
                // Embedded reading fonts (assets/fonts). Every chapter is its own iframe document,
                // so they are cached for an hour instead of being re-read on each page turn.
                _ if path.starts_with("fonts/") => {
                    match embedded_font(&path["fonts/".len()..]) {
                        Some(bytes) => ("font/ttf", Some(Cow::Borrowed(bytes))),
                        None => ("text/plain", None),
                    }
                }
                _ if path.starts_with("theme/") && glow_core::library::safe_path(path) => {
                    let local = root.join("themes").join(&path[6..]);
                    let allowed = local
                        .canonicalize()
                        .ok()
                        .zip(root.join("themes").canonicalize().ok())
                        .is_some_and(|(p, r)| p.starts_with(r));
                    let ext = local.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let mime = match ext {
                        "ttf" => "font/ttf",
                        "otf" => "font/otf",
                        _ => "application/octet-stream",
                    };
                    (
                        mime,
                        if allowed && ["ttf", "otf"].contains(&ext) {
                            std::fs::read(local).ok().map(Cow::Owned)
                        } else {
                            None
                        },
                    )
                }
                _ => ("text/plain", None),
            };
            // 字体也要每次回源校验：`max-age=3600` 会让应用升级后 WebView 继续用旧字体最多一小时
            // （round4 P2-11）。改成 `no-cache` + 内容 ETag。
            let cache_control = if path.starts_with("fonts/") {
                "no-cache"
            } else {
                "no-store"
            };
            let etag = data.as_ref().map(|bytes| {
                use sha2::{Digest, Sha256};
                let mut hasher = Sha256::new();
                hasher.update(bytes.as_ref());
                format!("\"{:x}\"", hasher.finalize())
            });
            let mut response = wry::http::Response::builder()
                .status(if data.is_some() { 200 } else { 404 })
                .header("Content-Type", mime)
                .header("Access-Control-Allow-Origin", origin())
                .header("Cache-Control", cache_control)
                .header("X-Content-Type-Options", "nosniff");
            if let Some(etag) = etag {
                response = response.header("ETag", etag);
            }
            response
                .body(data.unwrap_or(Cow::Borrowed(&[])))
                .expect("constant headers")
        })
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == ipc_url
                && request.body().len() <= 128 * 1024
                && tx.try_send(request.body().clone()).is_ok()
            {
                on_ipc();
            }
        })
        .with_navigation_handler(move |next| next == expected || next.starts_with("blob:"))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_url(url)
}

#[cfg(target_os = "windows")]
#[cfg_attr(test, allow(dead_code))]
pub async fn build_reader_raw(
    raw_handle: wry::raw_window_handle::RawWindowHandle,
    session: String,
    book: ReaderPayload,
    root: PathBuf,
    boot_theme: ReaderBootTheme,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> anyhow::Result<wry::WebView> {
    let mut context = web_context(&root)?;
    reader_builder(&mut context, session, book, root, boot_theme, tx, on_ipc)
        .with_visible(false)
        .build_as_child_async(&RawParent(raw_handle))
        .await
        .map_err(|e| {
            anyhow::anyhow!(
                "阅读组件启动失败：{e}。Windows 请确认已安装 Microsoft Edge WebView2 Runtime。"
            )
        })
}

#[allow(dead_code, clippy::too_many_arguments)]
pub fn create_reader(
    window: &mut Window,
    cx: &mut App,
    session: String,
    book: Vec<u8>,
    root: PathBuf,
    boot_theme: ReaderBootTheme,
    tx: SyncSender<String>,
    on_ipc: Arc<dyn Fn() + Send + Sync>,
) -> anyhow::Result<Entity<WebView>> {
    let mut context = web_context(&root)?;
    let builder = reader_builder(
        &mut context,
        session,
        Arc::new(std::sync::OnceLock::from(book)),
        root,
        boot_theme,
        tx,
        on_ipc,
    );
    {
        let mut outcome = None;
        let entity = cx.new(|cx| {
            let result = WebView::build(builder, window, cx);
            match result {
                Ok(view) => Some(view),
                Err(e) => {
                    outcome = Some(e);
                    None
                }
            }
        });
        // Construct the public Entity only after initialization has succeeded.
        let view = entity.update(cx, |slot, _| slot.take());
        match view {
            Some(view) => Ok(cx.new(|_| view)),
            None => Err(anyhow::anyhow!(
                "阅读组件启动失败：{}。Windows 请确认已安装 Microsoft Edge WebView2 Runtime。",
                outcome.map(|e| e.to_string()).unwrap_or_default()
            )),
        }
    }
}

pub struct Assets;
impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        match path {
            "scene.svg" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene.svg"
            )))),
            "scene-night.svg" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-night.svg"
            )))),
            "scene-prism.svg" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-prism.svg"
            )))),
            "scene.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene.png"
            )))),
            "scene-totoro.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-totoro.png"
            )))),
            "scene-spirited.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-spirited.png"
            )))),
            "scene-howl.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-howl.png"
            )))),
            "scene-kiki.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-kiki.png"
            )))),
            "scene-lantern.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-lantern.png"
            )))),
            "scene-night.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-night.png"
            )))),
            "scene-prism.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/scene-prism.png"
            )))),
            "glow-icon.png" => Ok(Some(Cow::Borrowed(include_bytes!(
                "../../../assets/glow-icon.png"
            )))),
            _ => {
                if let Some(bytes) = ExtraIcons.load(path)? {
                    return Ok(Some(bytes));
                }
                gpui_kit::assets::Assets.load(path)
            }
        }
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut paths = gpui_kit::assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    // Explicit imports: a glob import here pulls in the `icon_assets!` expansion and makes the
    // `#[test]` attribute blow the crate's macro recursion limit.
    use super::{EMBEDDED_EDITORIAL_FAMILY, EMBEDDED_FONTS, embedded_font};

    /// The bytes the WebViews fetch from `/fonts/<file>` must load into the native text system
    /// and report the family names the shell asks for by name.
    #[test]
    fn embedded_fonts_load_into_cosmic_text() {
        let mut db = cosmic_text::fontdb::Database::new();
        for entry in EMBEDDED_FONTS {
            db.load_font_data(entry.1.to_vec());
        }
        let families: Vec<String> = db
            .faces()
            .flat_map(|face| face.families.iter().map(|(name, _)| name.clone()))
            .collect();
        assert!(
            families
                .iter()
                .any(|name| name == EMBEDDED_EDITORIAL_FAMILY)
        );
        assert!(families.iter().any(|name| name == "Newsreader 16pt"));
        assert!(embedded_font("LXGWWenKaiLite-Regular.ttf").is_some());
        assert!(embedded_font("../../etc/passwd").is_none());
    }
}
