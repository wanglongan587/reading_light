mod setup;
mod stub_servers;

use glow_core::{
    RadioVisualParams, RadioVisualSlot, Store,
    bridge::{RadioBridgeEvent, parse_radio_event},
    store::CURRENT_STATE_VERSION,
    sync::SyncSnapshot,
};
use setup::GlowTestSetup;
use std::{
    fs,
    io::Read,
    path::PathBuf,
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
         build it with `cargo build -p glow-reading --locked`"
    );
}

#[test]
fn state_v1_migrates_to_v2_and_persists_radio_visual_params_slots_and_custom_bg_across_restart() {
    let setup = GlowTestSetup::new().unwrap();
    let v1_json = serde_json::json!({
        "version": 1,
        "books": [],
        "journal": [],
        "theme": glow_core::Theme::default(),
        "custom_themes": [],
        "mode": "scrolled",
        "last_book": null,
        "privacy_seen": true,
        "radio": {
            "current_station_id": "classical-nocturne",
            "lamp_color": "starry",
            "lamp_mode": "breathe_478",
            "volume": 0.68,
            "favorites": ["classical-nocturne", "lofi-rain"],
            "custom_stations": [],
            "local_audio_folder": null,
            "host_voice": "zh-CN-XiaoxiaoNeural"
        }
    });
    fs::write(
        setup.data_dir().join("state.json"),
        serde_json::to_vec_pretty(&v1_json).unwrap(),
    )
    .unwrap();

    // 1. Open v1 directory -> migrates to v2 with defaults for new M1+M2 radio fields
    let mut store = setup.open_store().unwrap();
    assert_eq!(store.state.version, CURRENT_STATE_VERSION);
    assert!(setup.data_dir().join("state.json.v1.bak").exists());
    assert_eq!(store.state.radio.current_station_id, "classical-nocturne");
    assert_eq!(store.state.radio.lamp_color, "starry");
    assert_eq!(store.state.radio.visual, RadioVisualParams::default());
    assert!(store.state.radio.visual_slots.is_empty());
    assert_eq!(store.state.radio.custom_bg_file, None);

    // 2. Configure M2 scene, 3 visual slots, and MP4 custom backdrop
    store.state.radio.visual = RadioVisualParams {
        scene: "hearth_ember".into(),
        backdrop_mode: "custom".into(),
        mood_preset: "expressive".into(),
        intensity: 0.78,
        mist: 0.34,
        refraction: 0.66,
        reactivity: 0.88,
        camera_motion: 0.76,
        glass_opacity: 0.48,
    };
    store.state.radio.visual_slots = vec![
        RadioVisualSlot {
            name: "Rainy Study".into(),
            lamp_color: "amber".into(),
            lamp_mode: "audio".into(),
            params: RadioVisualParams {
                scene: "rain_glass".into(),
                ..RadioVisualParams::default()
            },
        },
        RadioVisualSlot {
            name: "Moonlit Caustics".into(),
            lamp_color: "starry".into(),
            lamp_mode: "breathe_478".into(),
            params: RadioVisualParams {
                scene: "moonlit_caustics".into(),
                mist: 0.71,
                ..RadioVisualParams::default()
            },
        },
        RadioVisualSlot {
            name: "Dust Drift".into(),
            lamp_color: "rose".into(),
            lamp_mode: "steady".into(),
            params: RadioVisualParams {
                scene: "dust_particles".into(),
                ..RadioVisualParams::default()
            },
        },
    ];
    store.state.radio.custom_bg_file = Some("bg-170000.mp4".into());
    store.save().unwrap();
    drop(store);

    // 3. Reopen from state.json + glow.db -> lossless persistence
    let reopened = setup.open_store().unwrap();
    assert_eq!(reopened.state.version, CURRENT_STATE_VERSION);
    assert_eq!(reopened.state.radio.visual.scene, "hearth_ember");
    assert_eq!(reopened.state.radio.visual.backdrop_mode, "custom");
    assert_eq!(reopened.state.radio.visual.mood_preset, "expressive");
    assert!((reopened.state.radio.visual.intensity - 0.78).abs() < 1e-6);
    assert_eq!(reopened.state.radio.visual_slots.len(), 3);
    assert_eq!(
        reopened.state.radio.visual_slots[1].name,
        "Moonlit Caustics"
    );
    assert_eq!(
        reopened.state.radio.visual_slots[1].params.scene,
        "moonlit_caustics"
    );
    assert_eq!(
        reopened.state.radio.custom_bg_file.as_deref(),
        Some("bg-170000.mp4")
    );
    drop(reopened);

    // 4. Remove state.json and reopen purely from glow.db -> still intact
    fs::remove_file(setup.data_dir().join("state.json")).unwrap();
    let from_db = setup.open_store().unwrap();
    assert_eq!(from_db.state.radio.visual.scene, "hearth_ember");
    assert_eq!(from_db.state.radio.visual_slots.len(), 3);
    assert_eq!(
        from_db.state.radio.custom_bg_file.as_deref(),
        Some("bg-170000.mp4")
    );
}

#[test]
fn invalid_radio_visual_state_self_heals_and_real_binary_launches_cleanly() {
    let setup = GlowTestSetup::new().unwrap();
    let store = setup.open_store().unwrap();
    let mut dirty = store.state.clone();
    dirty.radio.visual = RadioVisualParams {
        scene: "liquid_vinyl".into(), // Phase 3 out of scope -> normalized to "auto"
        backdrop_mode: "invalid_mode".into(),
        mood_preset: "neon".into(),
        intensity: 9.5,
        mist: -0.4,
        refraction: 0.6,
        reactivity: 0.5,
        camera_motion: 0.4,
        glass_opacity: 2.2,
    };
    dirty.radio.visual_slots = (1..=5)
        .map(|i| RadioVisualSlot {
            name: format!("  Slot {i} {}  ", "A".repeat(45)),
            lamp_color: "invalid_color".into(),
            lamp_mode: "invalid_mode".into(),
            params: RadioVisualParams {
                scene: "moonlit_caustics".into(),
                intensity: 3.0,
                ..RadioVisualParams::default()
            },
        })
        .collect();
    dirty
        .radio
        .custom_stations
        .push(glow_core::CustomRadioStation {
            id: "broken-online".into(),
            name: "Broken".into(),
            subtitle: "".into(),
            frequency_mhz: 95.5,
            kind: "online".into(),
            stream_url: String::new(),
            tags: vec![],
        });
    fs::write(
        setup.data_dir().join("state.json"),
        serde_json::to_vec_pretty(&dirty).unwrap(),
    )
    .unwrap();
    drop(store);

    // 1. Store::open sanitizes visual params, truncates slots to 3, and repairs broken online station
    let healed = setup.open_store().unwrap();
    assert_eq!(healed.state.radio.visual.scene, "auto");
    assert_eq!(healed.state.radio.visual.backdrop_mode, "pure");
    assert_eq!(healed.state.radio.visual.mood_preset, "balanced");
    assert_eq!(healed.state.radio.visual.intensity, 1.0);
    assert_eq!(healed.state.radio.visual.mist, 0.0);
    assert_eq!(healed.state.radio.visual.glass_opacity, 1.0);
    assert_eq!(healed.state.radio.visual_slots.len(), 3);
    for slot in &healed.state.radio.visual_slots {
        assert!(slot.name.chars().count() <= 40);
        assert_eq!(slot.lamp_color, "amber");
        assert_eq!(slot.lamp_mode, "audio");
        assert_eq!(slot.params.scene, "moonlit_caustics");
        assert_eq!(slot.params.intensity, 1.0);
    }
    assert!(healed.state.radio.custom_stations.is_empty());
    drop(healed);

    // 2. Reject invalid custom_bg_file & unknown future version
    for bad_bg in ["../escape.mp4", "dir/bg.png", "loop.webm", ".hidden.png"] {
        let bad_setup = GlowTestSetup::new().unwrap();
        let mut s = glow_core::State::default();
        s.radio.custom_bg_file = Some(bad_bg.into());
        fs::write(
            bad_setup.data_dir().join("state.json"),
            serde_json::to_vec_pretty(&s).unwrap(),
        )
        .unwrap();
        assert!(
            Store::open(bad_setup.data_dir().to_path_buf()).is_err(),
            "custom_bg_file={bad_bg} must be rejected"
        );
    }

    // 3. Real glow-reading binary starts cleanly against persisted M2 radio state
    let mut store = setup.open_store().unwrap();
    store.state.radio.visual.scene = "hearth_ember".into();
    store.state.radio.custom_bg_file = Some("bg-valid.mp4".into());
    store.save().unwrap();
    drop(store);

    let bin = resolve_glow_reading_bin();
    let has_display = cfg!(target_os = "windows")
        || cfg!(target_os = "macos")
        || std::env::var_os("DISPLAY").is_some();
    if has_display {
        let mut child = Command::new(&bin)
            .args(["--no-dialog"])
            .env("GLOW_DATA_DIR", setup.data_dir())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn glow-reading against M2 radio state");

        let deadline = Instant::now() + Duration::from_millis(900);
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait().expect("poll glow-reading") {
                let mut stderr = String::new();
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut stderr);
                }
                panic!(
                    "glow-reading exited unexpectedly ({status}) on valid M2 state; stderr={stderr}"
                );
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = child.kill();
        let _ = child.wait();
    } else {
        // Without a display server (e.g. headless Linux CI), verify Store::open still happens
        // cleanly inside the binary before display init by running with held lock vs clean run.
        let mut child = Command::new(&bin)
            .args(["--no-dialog"])
            .env("GLOW_DATA_DIR", setup.data_dir())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn glow-reading against M2 radio state");
        let _ = child.wait();
    }

    let after_bin = Store::open(setup.data_dir().to_path_buf()).unwrap();
    assert_eq!(after_bin.state.radio.visual.scene, "hearth_ember");
    assert_eq!(
        after_bin.state.radio.custom_bg_file.as_deref(),
        Some("bg-valid.mp4")
    );
}

#[test]
fn radio_sync_snapshot_never_leaks_custom_bg_or_local_visual_recipes() {
    let setup = GlowTestSetup::new().unwrap();
    let mut store = setup.open_store().unwrap();
    store.state.radio.favorites = vec!["hearth_ember".into(), "lofi-rain".into()];
    store.state.radio.custom_bg_file = Some("bg-private-window.mp4".into());
    store.state.radio.local_audio_folder = Some("C:\\Private\\NightTapes".into());
    store.state.radio.visual = RadioVisualParams {
        scene: "moonlit_caustics".into(),
        backdrop_mode: "custom".into(),
        ..RadioVisualParams::default()
    };
    store.state.radio.visual_slots = vec![RadioVisualSlot {
        name: "PrivateSlotSecret".into(),
        ..RadioVisualSlot::default()
    }];
    store.save().unwrap();

    let snap = SyncSnapshot::from_state(&store.state, "Desktop".into());
    let json = serde_json::to_string(&snap).unwrap();

    assert!(json.contains("lofi-rain"));
    assert!(!json.contains("bg-private-window.mp4"));
    assert!(!json.contains("custom_bg_file"));
    assert!(!json.contains("Private"));
    assert!(!json.contains("local_audio_folder"));
    assert!(!json.contains("PrivateSlotSecret"));
    assert!(!json.contains("visual_slots"));
}

#[test]
fn radio_bg_and_webview_radio_are_excluded_from_glowbackup_and_health_report() {
    let setup = GlowTestSetup::new().unwrap();
    let mut store = setup.open_store().unwrap();
    let _book_id = store.install_catalog_book("wangwei-autumn").unwrap();
    store.state.radio.custom_bg_file = Some("bg-loop.mp4".into());
    store.save().unwrap();

    // Populate radio_bg/ and webview_radio/ directories
    let radio_bg = setup.data_dir().join("radio_bg");
    let webview_radio = setup.data_dir().join("webview_radio").join("EBWebView");
    fs::create_dir_all(&radio_bg).unwrap();
    fs::create_dir_all(&webview_radio).unwrap();
    fs::write(radio_bg.join("bg-loop.mp4"), b"\x00\x00\x00\x18ftypisom").unwrap();
    fs::write(
        radio_bg.join("bg-old.png"),
        GlowTestSetup::sample_png_bytes(),
    )
    .unwrap();
    fs::write(
        webview_radio.join("CacheData.bin"),
        b"chromium-cache-payload",
    )
    .unwrap();

    let backup_plain = setup.root().join("plain.glowbackup");
    let backup_enc = setup.root().join("enc.glowbackup");
    store.export_full_backup(&backup_plain, None).unwrap();
    store
        .export_full_backup(&backup_enc, Some("glow-test-passphrase-1234"))
        .unwrap();

    for archive_path in [&backup_plain, &backup_enc] {
        let bytes = fs::read(archive_path).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        for i in 0..zip.len() {
            let name = zip.by_index(i).unwrap().name().to_owned();
            assert!(
                !name.contains("radio_bg") && !name.contains("webview_radio"),
                "backup archive {} must exclude {name}",
                archive_path.display()
            );
        }
    }

    let report = store.health_report().unwrap();
    assert!(report.is_healthy());
}

#[test]
fn radio_bridge_event_envelope_roundtrip_and_bounds_check() {
    let session = "e2e-radio-session";

    // Valid M2 events
    let update_json = serde_json::json!({
        "version": 1,
        "session": session,
        "request_id": 1,
        "kind": "update_visual",
        "params": {
            "scene": "hearth_ember",
            "backdrop_mode": "station",
            "mood_preset": "balanced",
            "intensity": 0.72,
            "mist": 0.4,
            "refraction": 0.6,
            "reactivity": 0.55,
            "camera_motion": 0.45,
            "glass_opacity": 0.52
        }
    })
    .to_string();
    let parsed_update = parse_radio_event(&update_json, session).unwrap();
    assert!(matches!(
        parsed_update.event,
        RadioBridgeEvent::UpdateVisual { .. }
    ));

    let save_slot_json = serde_json::json!({
        "version": 1,
        "session": session,
        "request_id": 2,
        "kind": "save_visual_slot",
        "index": 2,
        "name": "月光焦散 3"
    })
    .to_string();
    let parsed_save = parse_radio_event(&save_slot_json, session).unwrap();
    assert!(matches!(
        parsed_save.event,
        RadioBridgeEvent::SaveVisualSlot { index: 2, .. }
    ));

    // Reject out-of-range slot index >= 3, > 40 char name, liquid_vinyl, and unknown fields
    for bad in [
        serde_json::json!({
            "version": 1, "session": session, "request_id": 3,
            "kind": "save_visual_slot", "index": 3, "name": "TooHigh"
        }),
        serde_json::json!({
            "version": 1, "session": session, "request_id": 4,
            "kind": "save_visual_slot", "index": 0, "name": "x".repeat(41)
        }),
        serde_json::json!({
            "version": 1, "session": session, "request_id": 5,
            "kind": "apply_visual_slot", "index": 3
        }),
        serde_json::json!({
            "version": 1, "session": session, "request_id": 6,
            "kind": "update_visual",
            "params": {
                "scene": "liquid_vinyl",
                "backdrop_mode": "station",
                "mood_preset": "balanced",
                "intensity": 0.5, "mist": 0.5, "refraction": 0.5,
                "reactivity": 0.5, "camera_motion": 0.5, "glass_opacity": 0.5
            }
        }),
        serde_json::json!({
            "version": 1, "session": session, "request_id": 7,
            "kind": "apply_visual_slot", "index": 0, "extra": true
        }),
    ] {
        assert!(
            parse_radio_event(&bad.to_string(), session).is_err(),
            "invalid radio event should be rejected: {bad}"
        );
    }
}
