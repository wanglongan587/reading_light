#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod app;
mod platform;
mod prism;
mod quotecard;
mod radio;
mod soundscape;
mod tts;
#[cfg(all(test, feature = "ui-test"))]
extern crate gpui_kit as gpui;
#[cfg(feature = "smoke-test")]
pub(crate) static SMOKE_FAILED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
use gpui_kit::*;
use std::path::{Path, PathBuf};

/// 数据目录下的窗口状态文件（位置 / 大小 / 最大化 / 原生恢复 blob）。
const WINDOW_STATE_FILE: &str = "window-state.json";
const WINDOW_STATE_VERSION: u32 = 1;

fn env_flag_value(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed == "1" || trimmed.eq_ignore_ascii_case("true") || trimmed.eq_ignore_ascii_case("yes")
}

fn env_flag(name: &str) -> bool {
    std::env::var(name)
        .map(|v| env_flag_value(&v))
        .unwrap_or(false)
}

fn should_suppress_dialog() -> bool {
    if env_flag("GLOW_NO_DIALOG") {
        return true;
    }
    std::env::args().any(|a| {
        #[cfg(feature = "smoke-test")]
        if a == "--smoke-test" {
            return true;
        }
        a == "--no-dialog" || a == "--check-mood"
    })
}

fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    if let Err(error) = run() {
        eprintln!("微光阅读启动失败：{error:#}");
        if !should_suppress_dialog() {
            rfd::MessageDialog::new()
                .set_title("微光阅读")
                .set_description(format!("启动失败：{error:#}"))
                .set_level(rfd::MessageLevel::Error)
                .show();
        }
        std::process::exit(1);
    }
}
fn run() -> anyhow::Result<()> {
    if std::env::args().any(|arg| arg == "--check-mood") {
        let config = glow_core::mood::Config::load()?;
        for text in [
            "今天终于升职了，想和家人庆祝，但又怕新岗位做不好。",
            "我养了十年的猫去世了，回家看到空猫窝就忍不住哭。",
        ] {
            let result = config.generate(text, "疲惫")?;
            println!("INPUT: {text}\nREPLY: {}\n", result.reply);
        }
        return Ok(());
    }
    let root = glow_core::Store::default_root()?;
    std::fs::create_dir_all(&root)?;
    let crash_log = root.join("last-crash.log");
    std::panic::set_hook(Box::new(move |info| {
        let _ = std::fs::write(&crash_log, format!("{info}\n"));
        eprintln!("微光阅读遇到意外错误：{info}");
    }));
    let instance_lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("instance.lock"))?;
    instance_lock
        .try_lock()
        .map_err(|_| anyhow::anyhow!("这个书库已由另一个微光阅读窗口打开，请先关闭该窗口。"))?;
    let mut store = glow_core::Store::open(root.clone())?;
    store.install_sample()?;
    let window_state_path = window_state_path(&root);
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true");
    }
    #[cfg(target_os = "linux")]
    let application = gpui_kit::platform::linux(WindowingModes::X11);
    #[cfg(not(target_os = "linux"))]
    let application = gpui_kit::application();
    application.with_assets(platform::Assets).run(move |cx| {
        gpui_kit::init(cx);
        cx.bind_keys(app::bindings());
        let initial_size = {
            #[cfg(feature = "smoke-test")]
            {
                std::env::var("GLOW_SMOKE_START_SIZE")
                    .ok()
                    .and_then(|raw| {
                        let (w, h) = raw.split_once('x')?;
                        Some(size(px(w.trim().parse().ok()?), px(h.trim().parse().ok()?)))
                    })
                    .unwrap_or_else(|| size(px(1280.), px(820.)))
            }
            #[cfg(not(feature = "smoke-test"))]
            {
                size(px(1280.), px(820.))
            }
        };
        // smoke-test 必须保持确定性：既不恢复也不落盘窗口状态。
        #[cfg(feature = "smoke-test")]
        let restored_state: Option<WindowState> = None;
        #[cfg(not(feature = "smoke-test"))]
        let restored_state: Option<WindowState> = load_window_state(&window_state_path);
        let display_bounds: Vec<Bounds<Pixels>> = cx
            .displays()
            .iter()
            .map(|display| display.bounds())
            .collect();
        let restored_bounds = restored_state
            .as_ref()
            .and_then(|state| resolve_window_bounds(state, &display_bounds));
        let native_blob = restored_state
            .as_ref()
            .and_then(|state| state.native.as_deref())
            .and_then(decode_native_blob);
        let options = WindowOptions {
            window_bounds: Some(restored_bounds.unwrap_or_else(|| {
                WindowBounds::Windowed(Bounds::centered(None, initial_size, cx))
            })),
            window_min_size: Some(size(px(1024.), px(720.))),
            // 书房外壳默认不透明：根层铺满静态 Backdrop（DESIGN §2.1），Mica 只在
            // `GLOW_MICA=1` 时做评估用；`GLOW_NO_MICA=1` 永远强制不透明。
            window_background: if env_flag("GLOW_MICA") && !env_flag("GLOW_NO_MICA") {
                WindowBackgroundAppearance::MicaBackdrop
            } else {
                WindowBackgroundAppearance::Opaque
            },
            titlebar: Some(TitlebarOptions {
                title: Some("微光阅读".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        if let Err(e) = gpui_kit::open_window(options, cx, |window, cx| {
            if let Some(blob) = native_blob.as_deref() {
                window.restore_native_window_state(blob);
            }
            #[cfg(not(feature = "smoke-test"))]
            {
                let save_path = window_state_path.clone();
                window.on_window_should_close(cx, move |window, cx| {
                    let state = capture_window_state(window, cx);
                    if let Err(error) = save_window_state(&save_path, &state) {
                        eprintln!("保存窗口状态失败：{error:#}");
                    }
                    true
                });
            }
            cx.new(|cx| app::ReadingApp::new(store, window, cx))
        }) {
            eprintln!("无法创建窗口：{e}");
            cx.quit();
        }
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
    #[cfg(feature = "smoke-test")]
    if SMOKE_FAILED.load(std::sync::atomic::Ordering::SeqCst) {
        anyhow::bail!("native smoke test failed");
    }
    Ok(())
}

/// 持久化的窗口状态：原生恢复 blob（目前只有 macOS 实现）优先，其余平台走
/// 「可见边框 + 最大化 / 全屏 + 显示器 uuid」回退。
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct WindowState {
    #[serde(default)]
    version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bounds: Option<StoredBounds>,
    #[serde(default)]
    maximized: bool,
    #[serde(default)]
    fullscreen: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_uuid: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
struct StoredBounds {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

fn window_state_path(root: &Path) -> PathBuf {
    root.join(WINDOW_STATE_FILE)
}

/// 读取失败（缺失 / 损坏 / 版本不符）一律回退到居中默认窗口。
fn load_window_state(path: &Path) -> Option<WindowState> {
    let raw = std::fs::read(path).ok()?;
    let state: WindowState = serde_json::from_slice(&raw).ok()?;
    (state.version == WINDOW_STATE_VERSION).then_some(state)
}

fn save_window_state(path: &Path, state: &WindowState) -> anyhow::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(state)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn stored_bounds(bounds: Bounds<Pixels>) -> StoredBounds {
    StoredBounds {
        x: f32::from(bounds.origin.x),
        y: f32::from(bounds.origin.y),
        width: f32::from(bounds.size.width),
        height: f32::from(bounds.size.height),
    }
}

fn bounds_from_stored(stored: StoredBounds) -> Bounds<Pixels> {
    Bounds::new(
        point(px(stored.x), px(stored.y)),
        size(px(stored.width), px(stored.height)),
    )
}

/// 恢复前校验：窗口必须完整落在某台显示器内且尺寸为正，否则回退到居中 1280×820。
fn resolve_window_bounds(state: &WindowState, displays: &[Bounds<Pixels>]) -> Option<WindowBounds> {
    let stored = state.bounds?;
    let finite = [stored.x, stored.y, stored.width, stored.height]
        .iter()
        .all(|value| value.is_finite());
    if !finite || stored.width <= 0. || stored.height <= 0. {
        return None;
    }
    let bounds = bounds_from_stored(stored);
    let visible = displays.iter().any(|display| {
        bounds.origin.x >= display.origin.x
            && bounds.origin.y >= display.origin.y
            && bounds.origin.x + bounds.size.width <= display.origin.x + display.size.width
            && bounds.origin.y + bounds.size.height <= display.origin.y + display.size.height
    });
    if !visible {
        return None;
    }
    Some(if state.fullscreen {
        WindowBounds::Fullscreen(bounds)
    } else if state.maximized {
        WindowBounds::Maximized(bounds)
    } else {
        WindowBounds::Windowed(bounds)
    })
}

fn encode_native_blob(blob: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(blob)
}

fn decode_native_blob(encoded: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()
}

fn capture_window_state(window: &Window, cx: &App) -> WindowState {
    let native = window
        .native_window_state()
        .map(|blob| encode_native_blob(&blob));
    let (bounds, maximized, fullscreen) = match window.window_bounds() {
        WindowBounds::Windowed(bounds) => (Some(stored_bounds(bounds)), false, false),
        WindowBounds::Maximized(bounds) => (Some(stored_bounds(bounds)), true, false),
        WindowBounds::Fullscreen(bounds) => (Some(stored_bounds(bounds)), false, true),
    };
    let display_uuid = window
        .display(cx)
        .and_then(|display| display.uuid().ok())
        .map(|uuid| uuid.to_string());
    WindowState {
        version: WINDOW_STATE_VERSION,
        native,
        bounds,
        maximized,
        fullscreen,
        display_uuid,
    }
}

#[cfg(test)]
mod window_state_tests {
    use super::*;
    use core::prelude::v1::test;

    fn display() -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(1080.)))
    }

    #[test]
    fn window_state_roundtrips_through_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = window_state_path(dir.path());
        let state = WindowState {
            version: WINDOW_STATE_VERSION,
            native: Some(encode_native_blob(b"native-blob")),
            bounds: Some(StoredBounds {
                x: 120.,
                y: 80.,
                width: 1280.,
                height: 820.,
            }),
            maximized: true,
            fullscreen: false,
            display_uuid: Some("display-uuid".into()),
        };
        save_window_state(&path, &state).unwrap();
        assert_eq!(load_window_state(&path), Some(state));
        assert!(
            !path.with_extension("json.tmp").exists(),
            "临时文件必须改名落盘"
        );
    }

    #[test]
    fn missing_corrupt_and_stale_state_fall_back_to_none() {
        let dir = tempfile::tempdir().unwrap();
        let path = window_state_path(dir.path());
        assert_eq!(load_window_state(&path), None, "缺失文件回退");
        std::fs::write(&path, b"{not json").unwrap();
        assert_eq!(load_window_state(&path), None, "损坏文件回退");
        std::fs::write(
            &path,
            br#"{"version":0,"bounds":{"x":0,"y":0,"width":10,"height":10}}"#,
        )
        .unwrap();
        assert_eq!(load_window_state(&path), None, "版本不符回退");
    }

    #[test]
    fn native_blob_roundtrips_and_rejects_garbage() {
        assert_eq!(
            decode_native_blob(&encode_native_blob(b"abc")),
            Some(b"abc".to_vec())
        );
        assert_eq!(decode_native_blob("not base64!!"), None);
    }

    #[test]
    fn in_display_bounds_restore_mode() {
        let state = WindowState {
            version: WINDOW_STATE_VERSION,
            bounds: Some(StoredBounds {
                x: 100.,
                y: 60.,
                width: 1024.,
                height: 720.,
            }),
            maximized: true,
            ..WindowState::default()
        };
        match resolve_window_bounds(&state, &[display()]) {
            Some(WindowBounds::Maximized(bounds)) => {
                assert_eq!(f32::from(bounds.size.width), 1024.);
                assert_eq!(f32::from(bounds.origin.x), 100.);
            }
            other => panic!("应当恢复为最大化窗口，实际：{other:?}"),
        }
    }

    #[test]
    fn off_screen_or_degenerate_bounds_fall_back_to_centered_default() {
        let off_screen = WindowState {
            version: WINDOW_STATE_VERSION,
            bounds: Some(StoredBounds {
                x: 2400.,
                y: 100.,
                width: 1280.,
                height: 820.,
            }),
            ..WindowState::default()
        };
        assert_eq!(resolve_window_bounds(&off_screen, &[display()]), None);
        let partially_off = WindowState {
            bounds: Some(StoredBounds {
                x: 1800.,
                y: 0.,
                width: 1280.,
                height: 820.,
            }),
            ..off_screen.clone()
        };
        assert_eq!(resolve_window_bounds(&partially_off, &[display()]), None);
        let degenerate = WindowState {
            bounds: Some(StoredBounds {
                x: 0.,
                y: 0.,
                width: 0.,
                height: 820.,
            }),
            ..off_screen
        };
        assert_eq!(resolve_window_bounds(&degenerate, &[display()]), None);
        assert_eq!(
            resolve_window_bounds(&WindowState::default(), &[display()]),
            None,
            "无 bounds 时回退"
        );
    }

    #[test]
    fn env_flag_accepts_one_true_yes_only() {
        for raw in ["1", "true", "TRUE", " yes "] {
            assert!(env_flag_value(raw), "{raw} 应当为真");
        }
        for raw in ["0", "false", "", "on", "2"] {
            assert!(!env_flag_value(raw), "{raw} 应当为假");
        }
    }
}
