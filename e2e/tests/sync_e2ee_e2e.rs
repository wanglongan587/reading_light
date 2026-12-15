mod setup;
mod stub_servers;

use glow_core::{
    EchoResult, Location, SyncSettings, e2ee, library,
    sync::SyncSnapshot,
    sync_client::{run_sync, test_github_connection},
};
use setup::GlowTestSetup;
use std::fs;
use stub_servers::{FaultAction, StubServers};

fn github_sync_settings(stub: &StubServers, e2ee_enabled: bool, sync_books: bool) -> SyncSettings {
    SyncSettings {
        mode: "github".into(),
        github_owner: "alice".into(),
        github_repo: "glow-sync-private".into(),
        github_branch: "main".into(),
        github_api_base: stub.base_url(),
        sync_books,
        e2ee_enabled,
        ..Default::default()
    }
}

#[test]
fn e2ee_github_upload_remote_device_modify_three_way_merge_and_book_sync() {
    let setup_a = GlowTestSetup::with_stubs().unwrap();
    let stub = setup_a.stubs();
    stub.set_repo_visibility(true, true);
    stub.set_expected_github_token(Some("ghp_e2e_secret"));

    let passphrase = e2ee::generate_recovery_passphrase();
    let settings_a = github_sync_settings(stub, true, true);

    // 1. Device A verifies repository connectivity, imports EPUB, adds highlight + note + journal
    let conn_msg = test_github_connection(&settings_a, "ghp_e2e_secret").unwrap();
    assert!(conn_msg.contains("私有仓库"));

    let mut store_a = setup_a.open_store().unwrap();
    let book_id = setup_a
        .import_sample_epub(
            &mut store_a,
            "湖畔散记",
            "林间客",
            "第一章 初到湖畔\n清晨的雾气落在木屋窗前。\n第二章 午后微风\n树叶沙沙作响，时间仿佛慢了下来。",
        )
        .unwrap();
    store_a.state.books[0].updated_at = Some("2026-11-29T10:00:00Z".into());
    store_a.save().unwrap();

    store_a
        .add_highlight_styled(
            &book_id,
            "清晨的雾气落在木屋窗前。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some("A设备笔记：很喜欢这句意象".into()),
        )
        .unwrap();
    store_a
        .record(
            "mood",
            "A设备手账：今晚在湖边安静读完第一章".into(),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: "愿今夜的平静继续陪着你。".into(),
                demo: false,
            },
            Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            }),
        )
        .unwrap();

    // Device A pushes encrypted snapshot + encrypted EPUB to stub GitHub API
    let out_a1 = run_sync(
        setup_a.data_dir(),
        &store_a.state,
        &settings_a,
        "ghp_e2e_secret",
        &passphrase,
    )
    .unwrap();
    store_a.state = out_a1.merged_state.clone();
    store_a.save().unwrap();
    assert!(out_a1.encrypted);
    assert_eq!(out_a1.books_uploaded, 1);

    // Assert zero plaintext leakage on remote GitHub stub
    let remote_snap_bytes = stub
        .github_file("glow-sync/snapshot.json")
        .expect("remote encrypted snapshot exists");
    assert!(e2ee::is_encrypted_envelope(&remote_snap_bytes));
    let remote_lossy = String::from_utf8_lossy(&remote_snap_bytes);
    assert!(!remote_lossy.contains("A设备手账"));
    assert!(!remote_lossy.contains("A设备笔记"));

    let remote_book_key = format!("glow-sync/books/{book_id}.epub.glowenc");
    let remote_book_bytes = stub
        .github_file(&remote_book_key)
        .expect("remote encrypted epub exists");
    assert!(e2ee::is_encrypted_envelope(&remote_book_bytes));

    // 2. Device B pulls from stub GitHub API, verifies downloaded EPUB, modifies progress + adds highlight + journal
    let setup_b = GlowTestSetup::new().unwrap();
    let mut store_b = setup_b.open_store().unwrap();
    let settings_b = github_sync_settings(stub, true, true);
    let out_b1 = run_sync(
        setup_b.data_dir(),
        &store_b.state,
        &settings_b,
        "ghp_e2e_secret",
        &passphrase,
    )
    .unwrap();
    store_b.state = out_b1.merged_state.clone();
    store_b.save().unwrap();
    assert!(out_b1.encrypted);
    assert_eq!(out_b1.books_downloaded, 1);
    let b_epub_path = setup_b
        .data_dir()
        .join("books")
        .join(&book_id)
        .join("book.epub");
    assert!(b_epub_path.exists());
    let norm_b = library::normalize_epub(&fs::read(&b_epub_path).unwrap()).unwrap();
    assert_eq!(norm_b.title, "湖畔散记");

    store_b.state.books[0].progress = Some(0.65);
    store_b.state.books[0].chapter = Some("第二章 午后微风".into());
    store_b.state.books[0].updated_at = Some("2026-11-29T12:00:00Z".into());
    store_b.save().unwrap();
    store_b
        .add_highlight_styled(
            &book_id,
            "树叶沙沙作响，时间仿佛慢了下来。".into(),
            "epubcfi(/6/4!/4/2,/1:0,/1:16)".into(),
            Some("sage".into()),
            Some("B设备批注".into()),
        )
        .unwrap();
    store_b
        .record(
            "mood",
            "B设备手账：午后继续读第二章".into(),
            Some("期待".into()),
            EchoResult {
                quotes: vec![],
                reply: "微风正好。".into(),
                demo: false,
            },
            None,
        )
        .unwrap();

    let out_b2 = run_sync(
        setup_b.data_dir(),
        &store_b.state,
        &settings_b,
        "ghp_e2e_secret",
        &passphrase,
    )
    .unwrap();
    store_b.state = out_b2.merged_state;
    store_b.save().unwrap();

    // 3. Device A edits offline (adding a second highlight & journal without advancing updated_at past B)
    store_a
        .add_highlight_styled(
            &book_id,
            "木屋窗前".into(),
            "epubcfi(/6/2!/4/2,/1:6,/1:10)".into(),
            Some("rose".into()),
            Some("A设备离线划线".into()),
        )
        .unwrap();
    store_a
        .record(
            "mood",
            "A设备离线手账：断网前记下一笔".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "离线也安全保存。".into(),
                demo: false,
            },
            None,
        )
        .unwrap();

    // Device A syncs -> 3-way merge pulls B's progress/highlight/journal and pushes merged state
    let out_a2 = run_sync(
        setup_a.data_dir(),
        &store_a.state,
        &settings_a,
        "ghp_e2e_secret",
        &passphrase,
    )
    .unwrap();
    assert!(out_a2.report.changed_local);
    assert!(out_a2.report.changed_remote);
    store_a.state = out_a2.merged_state;
    store_a.save().unwrap();

    assert_eq!(store_a.state.books[0].progress, Some(0.65));
    assert_eq!(
        store_a.state.books[0].chapter.as_deref(),
        Some("第二章 午后微风")
    );
    assert_eq!(store_a.state.books[0].highlights.len(), 3);
    assert_eq!(store_a.state.journal.len(), 3);

    // Reopen Device A store from SQLite/disk to confirm persistence
    let reopened_a = setup_a.open_store().unwrap();
    assert_eq!(reopened_a.state.books[0].highlights.len(), 3);
    assert_eq!(reopened_a.state.journal.len(), 3);
    assert_eq!(reopened_a.state.books[0].progress, Some(0.65));

    // Decrypt remote snapshot on stub and confirm all merged records reached remote
    let final_remote_raw = stub.github_file("glow-sync/snapshot.json").unwrap();
    assert!(e2ee::is_encrypted_envelope(&final_remote_raw));
    let (final_snap, was_enc) =
        e2ee::decrypt_or_parse_snapshot(&final_remote_raw, Some(&passphrase)).unwrap();
    assert!(was_enc);
    assert_eq!(final_snap.books[0].highlights.len(), 3);
    assert_eq!(final_snap.journal.len(), 3);
    assert_eq!(final_snap.books[0].progress, Some(0.65));
}

#[test]
fn e2ee_anti_downgrade_enforced_when_local_disables_e2ee() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let passphrase = e2ee::generate_recovery_passphrase();

    // Seed remote GitHub stub with an encrypted snapshot from another device
    let remote_store_setup = GlowTestSetup::new().unwrap();
    let mut remote_store = remote_store_setup.open_store().unwrap();
    remote_store
        .record(
            "mood",
            "远端加密日记".into(),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: "已加密".into(),
                demo: false,
            },
            None,
        )
        .unwrap();
    let remote_snap = SyncSnapshot::from_state(&remote_store.state, "RemoteDevice".into());
    let enc_remote = e2ee::encrypt_snapshot(&remote_snap, &passphrase).unwrap();
    let initial_sha = stub.put_github_file_as_remote_device("glow-sync/snapshot.json", enc_remote);
    stub.clear_requests();

    // Local device attempts sync with e2ee_enabled = false and NO passphrase -> rejected, zero PUTs
    let mut local_store = setup.open_store().unwrap();
    let plain_settings = github_sync_settings(stub, false, false);
    assert!(
        run_sync(
            setup.data_dir(),
            &local_store.state,
            &plain_settings,
            "ghp_tok",
            ""
        )
        .is_err()
    );
    assert!(
        stub.recorded_requests().iter().all(|r| r.method != "PUT"),
        "missing passphrase must not issue PUT"
    );
    assert_eq!(
        stub.github_file_sha("glow-sync/snapshot.json").as_deref(),
        Some(initial_sha.as_str())
    );

    // Local device attempts sync with e2ee_enabled = false and WRONG passphrase -> rejected
    assert!(
        run_sync(
            setup.data_dir(),
            &local_store.state,
            &plain_settings,
            "ghp_tok",
            "WRONG-PASSPHRASE-999"
        )
        .is_err()
    );
    assert_eq!(
        stub.github_file_sha("glow-sync/snapshot.json").as_deref(),
        Some(initial_sha.as_str())
    );

    // Local device provides correct passphrase while local e2ee_enabled = false + new local edit:
    // anti-downgrade forces encryption ON and uploads an encrypted snapshot!
    local_store
        .record(
            "mood",
            "本地补充条目".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "合并后仍保持加密".into(),
                demo: false,
            },
            None,
        )
        .unwrap();
    let outcome = run_sync(
        setup.data_dir(),
        &local_store.state,
        &plain_settings,
        "ghp_tok",
        &passphrase,
    )
    .unwrap();
    assert!(outcome.encrypted);
    assert!(outcome.merged_state.sync.e2ee_enabled);
    assert_eq!(outcome.merged_state.journal.len(), 2);

    let updated_remote = stub.github_file("glow-sync/snapshot.json").unwrap();
    assert!(
        e2ee::is_encrypted_envelope(&updated_remote),
        "remote snapshot must never be downgraded to plaintext"
    );
}

#[test]
fn github_sync_fault_injection_and_recovery() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let passphrase = e2ee::generate_recovery_passphrase();
    let settings = github_sync_settings(stub, true, false);
    let mut store = setup.open_store().unwrap();
    store
        .record(
            "mood",
            "容错测试日记".into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: "ok".into(),
                demo: false,
            },
            None,
        )
        .unwrap();

    // 1. HTTP 500 on GET
    stub.fail_next(
        "/repos/",
        1,
        FaultAction::text_status(500, "internal error"),
    );
    let err_500 = run_sync(
        setup.data_dir(),
        &store.state,
        &settings,
        "tok",
        &passphrase,
    )
    .unwrap_err()
    .to_string();
    assert!(err_500.contains("HTTP 500"), "unexpected error: {err_500}");

    // 2. TCP Disconnect
    stub.fail_next("/repos/", 1, FaultAction::Disconnect);
    assert!(
        run_sync(
            setup.data_dir(),
            &store.state,
            &settings,
            "tok",
            &passphrase
        )
        .is_err()
    );

    // 3. HTTP 409 Conflict on PUT (after GET 404)
    stub.fail_next(
        "/repos/alice/glow-sync-private/contents/glow-sync/snapshot.json",
        1,
        FaultAction::Status {
            status: 200,
            content_type: "application/json".into(),
            body: br#"{"sha":"old","content":"e30=","encoding":"base64"}"#.to_vec(),
        },
    );
    // Actually simulate real CAS 409 via queued 409 on PUT (or corrupt payload on GET first)
    stub.clear_faults();

    // Corrupt ciphertext payload on GET -> clean error without panic
    stub.fail_next(
        "/repos/alice/glow-sync-private/contents/glow-sync/snapshot.json",
        1,
        FaultAction::CorruptPayload {
            status: 200,
            content_type: "application/json".into(),
            body: br#"{"sha":"bad","content":"not-valid-base64-or-json!!!"}"#.to_vec(),
        },
    );
    assert!(
        run_sync(
            setup.data_dir(),
            &store.state,
            &settings,
            "tok",
            &passphrase
        )
        .is_err()
    );

    // Now test real 409 Conflict on PUT: GET succeeds (404), PUT returns 409
    stub.fail_next(
        "/repos/alice/glow-sync-private/contents/glow-sync/snapshot.json",
        1,
        FaultAction::Status {
            status: 404,
            content_type: "application/json".into(),
            body: br#"{"message":"Not Found"}"#.to_vec(),
        },
    );
    stub.fail_next(
        "/repos/alice/glow-sync-private/contents/glow-sync/snapshot.json",
        1,
        FaultAction::json_status(409, serde_json::json!({"message": "sha conflict"})),
    );
    let err_409 = run_sync(
        setup.data_dir(),
        &store.state,
        &settings,
        "tok",
        &passphrase,
    )
    .unwrap_err()
    .to_string();
    assert!(
        err_409.contains("被另一台设备更新"),
        "expected conflict hint, got: {err_409}"
    );

    // 4. Clear faults and retry -> succeeds cleanly
    stub.clear_faults();
    let ok = run_sync(
        setup.data_dir(),
        &store.state,
        &settings,
        "tok",
        &passphrase,
    )
    .unwrap();
    assert!(ok.encrypted);
    assert!(stub.github_file("glow-sync/snapshot.json").is_some());
}

#[test]
fn large_book_sync_plaintext_and_e2ee_over_github_api() {
    use sha2::Digest as _;
    let fixture_big = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target")
        .join("fixtures")
        .join("hundred-years.epub");
    let big_bytes = if fixture_big.is_file() {
        fs::read(&fixture_big).unwrap()
    } else {
        let mut text = String::with_capacity(3_300_000);
        text.push_str("第一章 远航\n");
        let mut seed: u64 = 0x1234_5678_9ABC_DEF0;
        for i in 0..36_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            text.push_str(&format!(
                "段落{i:05}：夜读同步样本 {:016x} {:016x} {:016x}。\n",
                seed,
                seed.rotate_left(13),
                seed.rotate_right(9)
            ));
        }
        library::text_epub(&text, "大书同步E2E", "微光测试").unwrap()
    };
    assert!(
        big_bytes.len() > 1_000_000,
        "test sample must be > 1 MB, got {} bytes",
        big_bytes.len()
    );

    for e2ee_mode in [false, true] {
        let setup_a = GlowTestSetup::with_stubs().unwrap();
        let stub = setup_a.stubs();
        stub.set_repo_visibility(true, true);
        let pass = if e2ee_mode {
            e2ee::generate_recovery_passphrase()
        } else {
            String::new()
        };
        let settings = github_sync_settings(stub, e2ee_mode, true);

        let mut store_a = setup_a.open_store().unwrap();
        let src_file = setup_a.data_dir().join("source-big.epub");
        fs::write(&src_file, &big_bytes).unwrap();
        let book_id = store_a.import_book(&src_file, None).unwrap();
        let a_epub = fs::read(
            setup_a
                .data_dir()
                .join("books")
                .join(&book_id)
                .join("book.epub"),
        )
        .unwrap();
        let a_sha = format!("{:x}", sha2::Sha256::digest(&a_epub));

        let out_a = run_sync(setup_a.data_dir(), &store_a.state, &settings, "tok", &pass).unwrap();
        assert_eq!(out_a.books_uploaded, 1);

        // Device B pulls >1MB book (plaintext & E2EE)
        let setup_b = GlowTestSetup::new().unwrap();
        let store_b = setup_b.open_store().unwrap();
        let out_b = run_sync(setup_b.data_dir(), &store_b.state, &settings, "tok", &pass).unwrap();
        assert_eq!(out_b.books_downloaded, 1);
        assert_eq!(out_b.books_failed, 0);

        let b_epub_path = setup_b
            .data_dir()
            .join("books")
            .join(&book_id)
            .join("book.epub");
        let b_epub = fs::read(&b_epub_path).unwrap();
        let b_sha = format!("{:x}", sha2::Sha256::digest(&b_epub));
        assert_eq!(b_epub.len(), a_epub.len());
        assert_eq!(b_sha, a_sha);
        assert_eq!(&b_epub[..4], b"PK\x03\x04");
        library::prepare_book(&b_epub_path, None)
            .expect("downloaded >1MB book must pass prepare_book cleanly");
    }
}
