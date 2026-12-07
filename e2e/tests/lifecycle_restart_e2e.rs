mod setup;
mod stub_servers;

use glow_core::{EchoResult, Store, e2ee};
use setup::GlowTestSetup;
use std::{
    fs::{self, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn resolve_glow_reading_bin() -> PathBuf {
    if let Ok(explicit) = std::env::var("GLOW_READING_BIN") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return p;
        }
    }
    let bin_name = format!("glow-reading{}", std::env::consts::EXE_SUFFIX);
    // Walk up from the test executable: old cargo layout puts it in
    // target/<profile>/deps/, cargo >= 1.100 in target/<profile>/build/<pkg>/<hash>/out/.
    // The binary lives directly under target/<profile>/ in both layouts.
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1) {
            let candidate = ancestor.join(&bin_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    panic!(
        "glow-reading binary not found next to the test executable; \
         build it into the same target directory with `cargo build -p glow-reading --locked` \
         (or run `task test:e2e`), or point GLOW_READING_BIN at an explicit binary"
    );
}

fn spawn_with_timeout(
    bin: &Path,
    data_dir: &Path,
    extra_args: &[&str],
    extra_env: &[(&str, &str)],
) -> (std::process::ExitStatus, String, String) {
    let mut cmd = Command::new(bin);
    cmd.args(extra_args)
        .env("GLOW_DATA_DIR", data_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().expect("spawn glow-reading process");
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        match child.try_wait().expect("poll glow-reading process") {
            Some(st) => break st,
            None if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("glow-reading did not exit within 10s (possible dialog hang)");
            }
        }
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut stdout);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut stderr);
    }
    (status, stdout, stderr)
}

#[test]
fn instance_lock_rejects_second_process_with_no_dialog_env_and_flag() {
    let setup = GlowTestSetup::new().unwrap();
    let bin = resolve_glow_reading_bin();
    let lock_path = setup.data_dir().join("instance.lock");

    // Hold instance.lock in this parent process (simulating an open Glow Reading window)
    let lock_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    lock_file.try_lock().expect("acquire initial instance.lock");

    // 1. Spawn real glow-reading with GLOW_NO_DIALOG=1 -> exits non-zero cleanly without dialog hang
    let (st_env, _out_env, err_env) =
        spawn_with_timeout(&bin, setup.data_dir(), &[], &[("GLOW_NO_DIALOG", "1")]);
    assert!(!st_env.success(), "expected non-zero exit on held lock");
    assert!(
        err_env.contains("已由另一个微光阅读窗口打开"),
        "expected lock conflict error on stderr, got: {err_env}"
    );

    // 2. Spawn real glow-reading with --no-dialog CLI flag -> exits non-zero cleanly
    let (st_flag, _out_flag, err_flag) =
        spawn_with_timeout(&bin, setup.data_dir(), &["--no-dialog"], &[]);
    assert!(!st_flag.success(), "expected non-zero exit on held lock");
    assert!(
        err_flag.contains("已由另一个微光阅读窗口打开"),
        "expected lock conflict error on stderr, got: {err_flag}"
    );

    // 3. Release lock and confirm a fresh handle can now acquire instance.lock
    drop(lock_file);
    let reopened_lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .unwrap();
    reopened_lock
        .try_lock()
        .expect("instance.lock must be acquirable after holder drops");
}

#[test]
fn v1_state_json_migrates_losslessly_to_v2_sqlite_wal_fts5_across_reopen() {
    let setup = GlowTestSetup::new().unwrap();
    let epub_bytes = glow_core::library::text_epub(
        "第一章 初雪\n夜晚的雪落在书房窗台上。",
        "冬夜读书札记",
        "苏青",
    )
    .unwrap();
    let book_id = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&epub_bytes));
    let book_dir = setup.data_dir().join("books").join(&book_id);
    fs::create_dir_all(&book_dir).unwrap();
    fs::write(book_dir.join("book.epub"), &epub_bytes).unwrap();

    let v1_json = serde_json::json!({
        "version": 1,
        "books": [{
            "id": book_id,
            "title": "冬夜读书札记",
            "author": "苏青",
            "format": "epub",
            "imported_at": "2026-10-01T00:00:00Z",
            "cover": null,
            "location": {
                "book_id": book_id,
                "cfi": "epubcfi(/6/2!/4/2,/1:0,/1:12)"
            },
            "bookmarks": [{
                "label": "初雪页",
                "location": {
                    "book_id": book_id,
                    "cfi": "epubcfi(/6/2!/4/2,/1:0,/1:6)"
                }
            }],
            "highlights": [{
                "id": "hl-v1-1",
                "text": "夜晚的雪落在书房窗台上 snowlight",
                "cfi": "epubcfi(/6/2!/4/2,/1:0,/1:14)",
                "created_at": "2026-10-15T20:00:00Z",
                "color": "amber",
                "note": "冬夜的安静感"
            }],
            "progress": 0.42,
            "chapter": "第一章 初雪"
        }],
        "journal": [{
            "id": "j-v1-1",
            "created_at": "2026-10-16T21:00:00Z",
            "kind": "mood",
            "input": "雪夜泡茶读完第一章，心里很踏实",
            "mood": "安静",
            "echo": {
                "quotes": [],
                "reply": "雪落无声，刚好适合读书。",
                "demo": false
            },
            "location": null,
            "favorite": true
        }],
        "reading_sessions": [{
            "id": "sess-v1-1",
            "book_id": book_id,
            "date": "2026-10-16",
            "minutes": 35,
            "recorded_at": "2026-10-16T21:35:00Z",
            "theme_id": "totoro"
        }],
        "opds_feeds": [{
            "id": "opds-1",
            "name": "Calibre 书库",
            "url": "https://books.example.com/opds"
        }],
        "rss_feeds": [{
            "id": "rss-1",
            "name": "松风通讯",
            "url": "https://notes.example.com/rss.xml",
            "added_at": "2026-10-10T08:00:00Z"
        }],
        "theme": {
            "version": 1,
            "id": "totoro",
            "name": "龙猫林荫",
            "background": "#E1ECDF",
            "paper": "#F9FCF6",
            "text": "#1F3626",
            "muted": "#4E6B56",
            "accent": "#3D7A52",
            "font": "serif",
            "font_size": 20.0,
            "line_height": 1.9,
            "width": 720,
            "overlay": 0.86,
            "volume": 0.55,
            "reduced_motion": false
        },
        "custom_themes": [],
        "mode": "scrolled",
        "last_book": book_id,
        "privacy_seen": true
    });
    let original_bytes = serde_json::to_vec_pretty(&v1_json).unwrap();
    fs::write(setup.data_dir().join("state.json"), &original_bytes).unwrap();
    assert!(!setup.data_dir().join("glow.db").exists());

    // 1. Open Store -> migrates v1 state.json -> glow.db (WAL + FTS5) + state.json.v1.bak
    let store = setup.open_store().unwrap();
    assert!(setup.data_dir().join("glow.db").exists());
    let backup_bytes = fs::read(setup.data_dir().join("state.json.v1.bak")).unwrap();
    assert_eq!(backup_bytes, original_bytes);
    assert_eq!(store.db_journal_mode().unwrap().to_ascii_lowercase(), "wal");
    assert_eq!(store.state.theme.name, "夏风樟树下");

    let cjk_hits = store.search_memories("窗台", 10).unwrap();
    assert_eq!(cjk_hits.len(), 1);
    assert_eq!(cjk_hits[0].kind, "highlight");
    let eng_hits = store.search_memories("snowlight", 10).unwrap();
    assert_eq!(eng_hits.len(), 1);
    let journal_hits = store.search_memories("踏实", 10).unwrap();
    assert_eq!(journal_hits.len(), 1);
    assert_eq!(journal_hits[0].kind, "journal");
    drop(store);

    // 2. Remove state.json completely and reopen Store -> everything reloads losslessly from glow.db
    fs::remove_file(setup.data_dir().join("state.json")).unwrap();
    let reopened = setup.open_store().unwrap();
    assert!(reopened.health_report().unwrap().is_healthy());
    assert_eq!(reopened.state.books.len(), 1);
    assert_eq!(reopened.state.books[0].highlights.len(), 1);
    assert_eq!(reopened.state.books[0].bookmarks.len(), 1);
    assert_eq!(reopened.state.journal.len(), 1);
    assert_eq!(reopened.state.reading_sessions.len(), 1);
    assert_eq!(reopened.state.opds_feeds.len(), 1);
    assert_eq!(reopened.state.rss_feeds.len(), 1);
    let summary = reopened.monthly_reading_summary("2026-10").unwrap();
    assert_eq!(summary.total_minutes, 35);
    assert_eq!(summary.active_days, 1);
    assert_eq!(reopened.search_memories("snowlight", 5).unwrap().len(), 1);
}

#[test]
fn encrypted_glowbackup_export_wipe_restore_and_reopen_roundtrip() {
    let setup_a = GlowTestSetup::new().unwrap();
    let mut store_a = setup_a.open_store().unwrap();

    let book_id = store_a.install_catalog_book("wangwei-autumn").unwrap();
    let cover_src = setup_a.root().join("cover.png");
    fs::write(&cover_src, GlowTestSetup::sample_png_bytes()).unwrap();
    store_a.set_book_cover(&book_id, &cover_src).unwrap();

    store_a
        .add_highlight_styled(
            &book_id,
            "空山新雨后，天气晚来秋。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some("初秋雨后的清凉感".into()),
        )
        .unwrap();
    store_a
        .record(
            "mood",
            "读完《山居秋暝》，整个人安静下来".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "竹喧归浣女，莲动下渔舟。".into(),
                demo: false,
            },
            None,
        )
        .unwrap();
    store_a
        .record_reading_session(Some(book_id.clone()), 22, "2026-11-28", None)
        .unwrap();

    let passphrase = e2ee::generate_recovery_passphrase();
    let backup_path = setup_a.root().join("library.glowbackup");
    let report = store_a
        .export_full_backup(&backup_path, Some(&passphrase))
        .unwrap();
    assert!(report.encrypted);
    assert_eq!(report.book_count, 1);
    assert_eq!(report.book_files_included, 1);

    let manifest = Store::inspect_backup(&backup_path).unwrap();
    assert!(manifest.encrypted);
    assert_eq!(manifest.book_count, 1);
    assert_eq!(manifest.journal_count, 1);
    assert_eq!(manifest.highlight_count, 1);

    // Inspect ZIP directly: must contain .glowenc files and zero plaintext snapshot.json/book.epub
    let zip_bytes = fs::read(&backup_path).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).unwrap();
    let mut entry_names = Vec::new();
    for i in 0..zip.len() {
        entry_names.push(zip.by_index(i).unwrap().name().to_owned());
    }
    assert!(entry_names.iter().any(|n| n == "snapshot.glowenc"));
    assert!(!entry_names.iter().any(|n| n == "snapshot.json"));
    assert!(
        entry_names
            .iter()
            .any(|n| n == &format!("books/{book_id}/book.epub.glowenc"))
    );
    assert!(
        !entry_names
            .iter()
            .any(|n| n == &format!("books/{book_id}/book.epub"))
    );

    // Open fresh/wiped Store B -> reject missing/wrong passphrase cleanly
    let setup_b = GlowTestSetup::new().unwrap();
    let mut store_b = setup_b.open_store().unwrap();
    assert!(store_b.restore_backup(&backup_path, None).is_err());
    assert!(
        store_b
            .restore_backup(&backup_path, Some("WRONG-KEY-0000"))
            .is_err()
    );
    assert!(store_b.state.books.is_empty());

    // Restore with correct passphrase
    let restored = store_b
        .restore_backup(&backup_path, Some(&passphrase))
        .unwrap();
    assert!(restored.encrypted);
    assert_eq!(restored.books_added, 1);
    assert_eq!(restored.book_files_restored, 1);
    assert_eq!(restored.journal_added, 1);
    drop(store_b);

    // Reopen Store B from disk and verify everything survived across restart
    let reopened_b = setup_b.open_store().unwrap();
    assert!(reopened_b.health_report().unwrap().is_healthy());
    assert_eq!(reopened_b.state.books.len(), 1);
    assert_eq!(reopened_b.state.books[0].highlights.len(), 1);
    assert_eq!(
        reopened_b.state.books[0].highlights[0].note.as_deref(),
        Some("初秋雨后的清凉感")
    );
    assert_eq!(reopened_b.state.journal.len(), 1);
    assert_eq!(reopened_b.state.reading_sessions.len(), 1);
    assert!(
        setup_b
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("book.epub")
            .exists()
    );
    assert!(
        setup_b
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("cover.png")
            .exists()
    );
    assert_eq!(reopened_b.search_memories("山居秋暝", 5).unwrap().len(), 1);
    assert_eq!(reopened_b.search_memories("清凉感", 5).unwrap().len(), 1);
}

#[test]
fn radio_add_hit_restart_e2e() {
    let setup = GlowTestSetup::new().unwrap();
    let mut store = setup.open_store().unwrap();
    let b1 = store.install_catalog_book("wangwei-autumn").unwrap();
    let b2 = store.install_catalog_book("taohuayuan").unwrap();

    // Inject the exact M5.3.10 bricked state into state.json, then launch the REAL
    // glow-reading binary directly against the bricked directory (no pre-recovery!).
    let mut bricked = store.state.clone();
    bricked
        .radio
        .custom_stations
        .push(glow_core::CustomRadioStation {
            id: "lofi-rain".into(),
            name: "雨夜书房声景".into(),
            subtitle: "离线微光琴房 · 0 kbps".into(),
            frequency_mhz: 88.6,
            kind: "online".into(),
            stream_url: String::new(),
            tags: vec!["lofi".into(), "rain".into()],
        });
    fs::write(
        setup.data_dir().join("state.json"),
        serde_json::to_vec_pretty(&bricked).unwrap(),
    )
    .unwrap();
    drop(store);

    let bin = resolve_glow_reading_bin();
    let mut child = Command::new(&bin)
        .args(["--no-dialog"])
        .env("GLOW_DATA_DIR", setup.data_dir())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn glow-reading on bricked data dir");

    let deadline = Instant::now() + Duration::from_secs(8);
    let mut recovered_backup_found = false;
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("poll glow-reading") {
            let mut stderr = String::new();
            if let Some(mut err) = child.stderr.take() {
                let _ = err.read_to_string(&mut stderr);
            }
            panic!(
                "glow-reading exited prematurely ({status}) instead of recovering bricked station; stderr={stderr}"
            );
        }
        if fs::read_dir(setup.data_dir())
            .ok()
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("state.json.recovered-")
            })
        {
            recovered_backup_found = true;
            // Give the process a brief moment to verify it remains alive after Store::open
            std::thread::sleep(Duration::from_millis(300));
            if let Some(status) = child.try_wait().expect("poll glow-reading") {
                let mut stderr = String::new();
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut stderr);
                }
                panic!("glow-reading crashed right after recovery ({status}); stderr={stderr}");
            }
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(
        recovered_backup_found,
        "real glow-reading process must recover bricked state.json and write state.json.recovered-*"
    );

    // Verify repaired store has clean custom_stations and all seeded books intact across restart
    let recovered = Store::open(setup.data_dir().to_path_buf()).unwrap();
    assert!(recovered.state.radio.custom_stations.is_empty());
    assert!(recovered.state.books.len() >= 2);
    assert!(recovered.state.books.iter().any(|b| b.id == b1));
    assert!(recovered.state.books.iter().any(|b| b.id == b2));
}

#[test]
fn ffi_progress_boundary_then_desktop_open() {
    use std::ffi::{CStr, CString};
    let setup = GlowTestSetup::new().unwrap();
    let c_dir = CString::new(setup.data_dir().to_string_lossy().as_ref()).unwrap();
    let handle = glow_mobile_ffi::glow_mobile_open(c_dir.as_ptr());
    assert!(!handle.is_null());

    let take_json = |ptr: *mut std::os::raw::c_char| -> serde_json::Value {
        assert!(!ptr.is_null());
        let s = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { glow_mobile_ffi::glow_mobile_free_string(ptr) };
        serde_json::from_str(&s).unwrap()
    };

    let cid = CString::new("taohuayuan").unwrap();
    let installed = take_json(glow_mobile_ffi::glow_mobile_install_catalog_book(
        handle,
        cid.as_ptr(),
    ));
    assert_eq!(installed["ok"], true);
    let book_id = installed["data"]["book_id"].as_str().unwrap().to_owned();
    let c_bid = CString::new(book_id.clone()).unwrap();
    let c_cfi = CString::new("epubcfi(/6/2!/4/2,/1:0,/1:12)").unwrap();

    // Valid progress update succeeds
    let valid_ch = CString::new("第一章 桃花源").unwrap();
    let ok_resp = take_json(glow_mobile_ffi::glow_mobile_update_progress(
        handle,
        c_bid.as_ptr(),
        c_cfi.as_ptr(),
        0.35,
        valid_ch.as_ptr(),
    ));
    assert_eq!(ok_resp["ok"], true);

    // Oversized 399-byte chapter MUST be rejected by FFI without bricking directory
    let oversized_ch = CString::new("章".repeat(133)).unwrap();
    let bad_resp = take_json(glow_mobile_ffi::glow_mobile_update_progress(
        handle,
        c_bid.as_ptr(),
        c_cfi.as_ptr(),
        0.42,
        oversized_ch.as_ptr(),
    ));
    assert_eq!(bad_resp["ok"], false);

    unsafe { glow_mobile_ffi::glow_mobile_close(handle) };

    // Desktop Store::open must open cleanly with intact book & valid chapter
    let store = Store::open(setup.data_dir().to_path_buf()).unwrap();
    assert_eq!(store.state.books.len(), 1);
    assert_eq!(store.state.books[0].id, book_id);
    assert_eq!(
        store.state.books[0].chapter.as_deref(),
        Some("第一章 桃花源")
    );
}
