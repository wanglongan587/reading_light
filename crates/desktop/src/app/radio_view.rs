use super::*;
use crate::{
    prism::{RadioLampColor, RadioLampMode},
    radio::{self, NightSegment, RadioStation, RadioStationKind},
};
use glow_core::{
    CustomRadioStation, RadioVisualSlot, sniff_radio_bg_media, valid_radio_bg_file,
    valid_radio_stream_url,
};
use std::io::Read as _;

const GENRE_SEARCH_TAGS: &[(&str, &str, &str)] = &[
    ("lofi", "Lofi 书房", "Lo-fi Study"),
    ("jazz", "午夜轻爵士", "Midnight Jazz"),
    ("piano", "轻柔钢琴", "Soft Piano"),
    ("classical", "古典夜曲", "Classical Nocturne"),
    ("ambient", "深空助眠", "Ambient Sleep"),
    ("chillout", "晚风轻音乐", "Chill Breeze"),
];

const SLEEP_PRESETS_MINS: &[u32] = &[0, 15, 30, 45, 60];

impl ReadingApp {
    pub(super) fn ensure_radio(&mut self) -> &radio::RadioPlayer {
        let notifier = self.event_wakeup.notifier_fn();
        self.radio_player
            .get_or_insert_with(move || radio::RadioPlayer::new_with_notifier(Some(notifier)))
    }

    pub(super) fn all_radio_stations(&self) -> Vec<RadioStation> {
        radio::all_stations(&self.store.state.radio.custom_stations)
    }

    pub(super) fn current_radio_station(&self) -> RadioStation {
        let stations = self.all_radio_stations();
        radio::station_by_id(&stations, &self.store.state.radio.current_station_id)
    }

    pub(super) fn stop_radio_if_playing(&mut self) {
        if let Some(player) = &self.radio_player {
            player.stop();
        }
        self.radio_status.playing = false;
        self.radio_status.paused = false;
        self.radio_status.tuning = false;
        self.radio_status.connecting = false;
        self.radio_status.host_speaking = false;
        self.radio_audio_level = 0.0;
        self.radio_sleep_started = None;
        self.last_radio_sleep_sec = None;
    }

    fn collect_book_echo_segments(&self) -> Vec<NightSegment> {
        let en = self.locale().is_english();
        let mut segments = Vec::new();
        for book in &self.store.state.books {
            for hl in book.highlights.iter().rev().take(6) {
                let text = hl.text.trim();
                if text.is_empty() {
                    continue;
                }
                let mut script = if en {
                    format!(
                        "Reading back a highlight you saved in \"{}\": {}",
                        book.title, text
                    )
                } else {
                    format!(
                        "书页回声私人台为你读起《{}》里曾触动过你的这一句：{}",
                        book.title, text
                    )
                };
                if let Some(note) = hl.note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                    if en {
                        script.push_str(&format!(". Your note: {note}"));
                    } else {
                        script.push_str(&format!("。当时你写下的批注是：{}", note));
                    }
                }
                segments.push(NightSegment {
                    title: if en {
                        format!("{} · Highlight Echo", book.title)
                    } else {
                        format!("《{}》划线回声", book.title)
                    },
                    script,
                    source_hint: if en {
                        format!("From Library · {}", book.title)
                    } else {
                        format!("来自你的书架 · 《{}》", book.title)
                    },
                });
            }
        }
        if !self.store.state.journal_locked {
            for entry in self
                .store
                .state
                .journal
                .iter()
                .filter(|e| e.favorite)
                .take(6)
            {
                let reply = entry.echo.reply.trim();
                if !reply.is_empty() {
                    segments.push(NightSegment {
                        title: self.tr("微光手账珍藏回响", "Starred Journal Echo").into(),
                        script: if en {
                            format!("Reopening a starred reflection from your journal: {reply}")
                        } else {
                            format!("翻开你珍藏的一页微光手账：{}", reply)
                        },
                        source_hint: self
                            .tr("来自你的私人日记收藏", "From your private journal")
                            .into(),
                    });
                }
            }
        }
        if segments.is_empty() {
            radio::default_book_echo_segments_for(en)
        } else {
            segments
        }
    }

    /// Extend the radio sleep timer by `minutes` on top of whatever is left. The preset cycle
    /// cannot express "a little longer" (and 60 min would switch the timer off), so the
    /// bedside hint uses this instead of cycling.
    pub(super) fn extend_radio_sleep_timer(&mut self, minutes: u32, cx: &mut Context<Self>) {
        let minutes = minutes.clamp(1, 120);
        let add_secs = minutes * 60;
        let remaining = self.radio_sleep_started.map(|started| {
            self.radio_sleep_total_secs
                .saturating_sub(started.elapsed().as_secs() as u32)
        });
        let total = match remaining {
            Some(left) => left + add_secs,
            None => add_secs,
        };
        self.radio_sleep_total_secs = total;
        self.radio_sleep_started = Some(Instant::now());
        self.last_radio_sleep_sec = None;
        self.last_radio_sleep_min = None;
        if let Some(player) = &self.radio_player {
            player.set_fade_multiplier(self.radio_fade_target());
        }
        let mins = (total / 60).max(1);
        self.set_radio_toast(
            if self.locale().is_english() {
                format!("Sleep timer extended: {mins} min left, fading gently in the final minute.")
            } else {
                format!("伴眠定时已延长：还剩 {mins} 分钟，最后 1 分钟音量与氛围灯将同步渐暗。")
            },
            cx,
        );
        cx.notify();
    }

    pub(super) fn radio_sleep_remaining_and_dim(&self) -> (Option<u32>, f32) {
        let Some(started) = self.radio_sleep_started else {
            return (None, 1.0);
        };
        let elapsed = started.elapsed().as_secs_f32();
        let total = (self.radio_sleep_total_secs as f32).max(1.0);
        let remaining = (total - elapsed).max(0.0);
        // Smoothly dim both breathing light and radio volume during the last 60 seconds
        let dim = if remaining < 60.0 {
            (remaining / 60.0).clamp(0.08, 1.0)
        } else {
            1.0
        };
        (Some(remaining.ceil() as u32), dim)
    }

    fn set_radio_toast(&mut self, msg: impl Into<String>, cx: &App) {
        let msg = msg.into();
        if self.is_radio_webview_ready_visible() {
            self.send_radio(
                RadioBridgeCommand::Toast {
                    message: msg.clone(),
                    is_error: false,
                },
                cx,
            );
        }
        self.set_notice(msg);
        self.radio_toast_at = Some(Instant::now());
    }

    pub(super) fn gc_radio_bg(root: &std::path::Path, keep_file: Option<&str>) {
        let dir = root.join("radio_bg");
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str());
            if keep_file.is_some() && name == keep_file {
                continue;
            }
            let _ = fs::remove_file(path);
        }
    }

    fn retain_recent_radio_bg(root: &std::path::Path, keep_count: usize) {
        let dir = root.join("radio_bg");
        let Ok(entries) = fs::read_dir(&dir) else {
            return;
        };
        let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                if !path.is_file() {
                    return None;
                }
                let modified = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH);
                Some((modified, path))
            })
            .collect();
        files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (_, path) in files.into_iter().skip(keep_count) {
            let _ = fs::remove_file(path);
        }
    }

    pub(super) fn is_radio_webview_visible(&self) -> bool {
        self.page == Page::Radio
            && !self.busy
            && self.active_modal.is_none()
            && self.store.state.privacy_seen
            && self.is_window_foreground_visible()
            && self.radio_webview.is_some()
    }

    pub(super) fn is_radio_webview_ready_visible(&self) -> bool {
        self.page == Page::Radio
            && !self.busy
            && self.active_modal.is_none()
            && self.store.state.privacy_seen
            && self.is_window_foreground_visible()
            && self.radio_webview_ready
            && (self.radio_webview.is_some() || cfg!(test))
    }

    /// Hide and park the radio WebView so WebView2 suspends composition (zero background stage rendering).
    pub(super) fn park_radio_webview<C: AppContext>(&self, cx: &mut C) {
        if let Some(view) = &self.radio_webview {
            view.update(cx, |v, _| {
                v.hide();
                let _ = v.set_bounds(wry::Rect {
                    position: wry::dpi::LogicalPosition::new(-8192.0, -8192.0).into(),
                    size: wry::dpi::LogicalSize::new(0.0, 0.0).into(),
                });
            });
            self.record_perf_radio_webview("park_hide");
        }
    }

    /// Create the radio stage ahead of the first visit so entering the page is a show, not a boot.
    /// The stage stays parked (hidden, zero-size, zero RAF) until the user actually opens it.
    pub(super) fn maybe_prewarm_radio(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cfg!(test)
            || self.is_smoke()
            || self.radio_webview.is_some()
            || self.radio_webview_creating
            || !self.store.state.privacy_seen
            || !self.is_window_foreground_visible()
        {
            return;
        }
        if matches!(
            std::env::var("GLOW_RADIO_PREWARM").ok().as_deref(),
            Some("0") | Some("off") | Some("false")
        ) {
            return;
        }
        if self
            .radio_prewarm_attempted_at
            .is_some_and(|at| at.elapsed() < Duration::from_secs(60))
        {
            return;
        }
        self.radio_prewarm_attempted_at = Some(Instant::now());
        self.record_perf_radio_webview("prewarm");
        self.ensure_radio_webview(window, cx);
    }

    pub(super) fn ensure_radio_webview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cfg!(test)
            || self.is_smoke()
            || self.radio_webview.is_some()
            || self.radio_webview_creating
        {
            return;
        }
        let stamp = glow_core::model::now().replace([':', '.'], "-");
        let session = format!("radio-{stamp}");
        self.radio_session = session.clone();
        self.radio_webview_ready = false;
        self.radio_webview_failed = false;
        self.radio_webview_was_visible = false;
        self.radio_request = 0;
        self.radio_last_event = 0;
        self.last_sent_radio_state = None;
        let (tx, rx) = mpsc::sync_channel(128);
        self.radio_rx = Some(rx);
        let on_ipc = self.event_wakeup.notifier_fn();
        self.record_perf_radio_webview("create");

        #[cfg(target_os = "windows")]
        {
            let raw_handle = match wry::raw_window_handle::HasWindowHandle::window_handle(window) {
                Ok(h) => h.as_raw(),
                Err(err) => {
                    self.radio_rx = None;
                    self.radio_webview_creating = false;
                    self.radio_webview_failed = true;
                    self.set_error(format!("深夜电台动态舞台启动失败：{err}"));
                    return;
                }
            };
            self.radio_webview_creating = true;
            let root = self.store.root.clone();
            cx.spawn_in(window, async move |this, cx| {
                futures_timer::Delay::new(Duration::ZERO).await;
                let should_build = this
                    .read_with(cx, |app, _| {
                        app.radio_session == session && app.radio_webview.is_none()
                    })
                    .unwrap_or(false);
                if !should_build {
                    let _ = this.update(cx, |app, _| {
                        if app.radio_session == session {
                            app.radio_webview_creating = false;
                        }
                    });
                    return;
                }
                let built =
                    platform::build_radio_stage_raw(raw_handle, session.clone(), root, tx, on_ipc)
                        .await;
                let _ = this.update_in(cx, |app, window, cx| {
                    if app.radio_session != session {
                        return;
                    }
                    app.radio_webview_creating = false;
                    match built {
                        Ok(raw_webview) => {
                            let view = cx.new(|cx| WebView::new(raw_webview, window, cx));
                            app.radio_webview = Some(view);
                            // Keep hidden/parked until page reports Ready and stage is foreground-visible.
                            if !app.is_radio_webview_ready_visible() {
                                app.park_radio_webview(cx);
                            }
                            cx.notify();
                        }
                        Err(err) => {
                            app.radio_webview = None;
                            app.radio_rx = None;
                            app.radio_webview_ready = false;
                            app.radio_webview_failed = true;
                            app.set_error(err.to_string());
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
        }
        #[cfg(not(target_os = "windows"))]
        {
            match platform::create_radio_stage(
                window,
                cx,
                session,
                self.store.root.clone(),
                tx,
                on_ipc,
            ) {
                Ok(view) => {
                    self.radio_webview = Some(view);
                    if !self.is_radio_webview_ready_visible() {
                        self.park_radio_webview(cx);
                    }
                }
                Err(err) => {
                    self.radio_webview = None;
                    self.radio_rx = None;
                    self.radio_webview_ready = false;
                    self.radio_webview_failed = true;
                    self.set_error(err.to_string());
                }
            }
        }
    }

    pub(super) fn should_run_radio_telemetry(&self) -> bool {
        if !self.is_radio_webview_ready_visible()
            || self.theme().reduced_motion
            || self.radio_frozen
        {
            return false;
        }
        let playing_active = self.radio_status.playing && !self.radio_status.paused;
        let breathe_478 = self.store.state.radio.lamp_mode == "breathe_478";
        let scatter_active = self
            .radio_scatter_until
            .is_some_and(|until| Instant::now() < until);
        playing_active || breathe_478 || scatter_active
    }

    pub(super) fn ensure_radio_telemetry_loop(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if cfg!(test) || self.radio_telemetry_loop_started || !self.should_run_radio_telemetry() {
            return;
        }
        self.radio_telemetry_loop_started = true;
        self.record_perf_radio_webview("telemetry_start");
        let window_handle = window.window_handle();
        let view = cx.weak_entity();
        cx.spawn(async move |_, cx| {
            loop {
                futures_timer::Delay::new(Duration::from_millis(33)).await;
                let Some(view) = view.upgrade() else {
                    break;
                };
                let keep_going = window_handle
                    .update(cx, |_, _, cx| {
                        view.update(cx, |app, cx| {
                            if !app.should_run_radio_telemetry() {
                                app.radio_telemetry_loop_started = false;
                                app.record_perf_radio_webview("telemetry_stop");
                                return false;
                            }
                            app.push_radio_telemetry(cx);
                            true
                        })
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn push_radio_telemetry(&self, cx: &App) {
        if !self.is_radio_webview_ready_visible() {
            return;
        }
        let Some(view) = &self.radio_webview else {
            return;
        };
        let playing_active = self.radio_status.playing && !self.radio_status.paused;
        let breathe_478 = self.store.state.radio.lamp_mode == "breathe_478";
        let scatter_active = self
            .radio_scatter_until
            .is_some_and(|until| Instant::now() < until);
        if !(playing_active || breathe_478 || scatter_active) {
            return;
        }
        let now_ms = self.radio_telemetry_epoch.elapsed().as_millis() as u64;
        if self.radio_telemetry_in_flight.load(Ordering::Acquire) {
            let sent_ms = self.radio_telemetry_sent_at_ms.load(Ordering::Relaxed);
            if now_ms.saturating_sub(sent_ms) < 250 {
                return;
            }
            self.radio_telemetry_in_flight
                .store(false, Ordering::Release);
        }
        if self.radio_telemetry_in_flight.swap(true, Ordering::AcqRel) {
            return;
        }
        self.radio_telemetry_sent_at_ms
            .store(now_ms, Ordering::Release);

        let (raw32, _) = if let Some(player) = &self.radio_player {
            player.telemetry_handle().snapshot()
        } else {
            ([0.0; 32], 0)
        };
        let mut packet = [0.0_f32; RADIO_TELEMETRY_LEN];
        // A muted stage has no audible energy: never let the stage animate on bands nobody hears.
        if playing_active && !self.store.state.radio.muted {
            for (dst, &src) in packet[..32].iter_mut().zip(raw32.iter()) {
                *dst = if src.is_finite() {
                    src.clamp(0.0, 1.0)
                } else {
                    0.0
                };
            }
        }
        let reduced = self.theme().reduced_motion;
        let level = packet[0];
        let breathe_elapsed = self.radio_breathe_started.elapsed().as_secs_f32();
        let phase = self.radio_telemetry_epoch.elapsed().as_secs_f32();
        packet[32] = if reduced {
            0.78 + level * 0.06
        } else {
            match self.store.state.radio.lamp_mode.as_str() {
                "breathe_478" => {
                    let bp = prism::breathing_phase(breathe_elapsed);
                    (bp.radius_factor + level * 0.05).clamp(0.42, 1.08)
                }
                "steady" => 0.82 + 0.025 * (phase * 0.42).sin(),
                _ => (0.72 + 0.11 * (phase * 0.68).sin() + level * 0.22).clamp(0.54, 1.08),
            }
        };
        packet[33] = self.radio_sleep_remaining_and_dim().1;
        packet[34] = if playing_active { 1.0 } else { 0.0 };

        let mut js = String::with_capacity(280);
        js.push_str("window.glowRadioTelemetry&&window.glowRadioTelemetry([");
        for (idx, &val) in packet.iter().enumerate() {
            if idx > 0 {
                js.push(',');
            }
            use std::fmt::Write as _;
            let _ = write!(js, "{val:.3}");
        }
        js.push_str("]);");

        let flag = Arc::clone(&self.radio_telemetry_in_flight);
        if view
            .read(cx)
            .raw()
            .evaluate_script_with_callback(&js, move |_| {
                flag.store(false, Ordering::Release);
            })
            .is_err()
        {
            self.radio_telemetry_in_flight
                .store(false, Ordering::Release);
        }
    }

    pub(super) fn send_radio(&mut self, command: RadioBridgeCommand, cx: &App) {
        #[cfg(all(test, feature = "ui-test"))]
        self.sent_radio_commands.push(command.clone());
        self.radio_request += 1;
        let envelope = RadioBridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: self.radio_session.clone(),
            request_id: self.radio_request,
            command,
        };
        let Ok(payload) = serde_json::to_string(&envelope) else {
            return;
        };
        if let Some(view) = &self.radio_webview {
            let script = format!("window.glowRadioReceive&&window.glowRadioReceive({payload});");
            let _ = view.read(cx).raw().evaluate_script(&script);
        }
    }

    fn build_radio_station_summaries(&self) -> Vec<RadioStationSummary> {
        let en = self.locale().is_english();
        let origin = platform::radio_origin();
        self.all_radio_stations()
            .into_iter()
            .map(|st| {
                let asset = radio::station_scene_asset(&st.id);
                let kind = match st.kind {
                    RadioStationKind::OnlineStream => "online",
                    RadioStationKind::NightHost => "night_host",
                    RadioStationKind::BookEchoHost => "book_echo",
                    RadioStationKind::AmbientSynth => "ambient_synth",
                    RadioStationKind::LocalFolder => "local_folder",
                };
                let is_favorite = self.store.state.radio.favorites.iter().any(|f| f == &st.id);
                RadioStationSummary {
                    id: st.id.clone(),
                    frequency_mhz: st.frequency_mhz,
                    name: st.display_name(en),
                    subtitle: st.display_subtitle(en),
                    mood_line: st.display_mood_line(en),
                    kind: kind.into(),
                    badge_label: st.kind.badge_label_for(en).into(),
                    scene_url: format!("{origin}/assets/{asset}"),
                    suggested_lamp: st.suggested_lamp.into(),
                    default_scene: radio::station_default_scene(&st.id).into(),
                    is_favorite,
                    is_custom: st.is_custom,
                    tags: st.tags,
                }
            })
            .collect()
    }

    pub(super) fn send_radio_stations(&mut self, cx: &App) {
        let stations = self.build_radio_station_summaries();
        self.send_radio(RadioBridgeCommand::SyncStations { stations }, cx);
    }

    fn build_radio_bridge_state(&self) -> RadioBridgeState {
        let en = self.locale().is_english();
        let t = self.theme();
        let origin = platform::radio_origin();
        let font_url = t
            .font_asset
            .as_ref()
            .map(|font| format!("{origin}/theme/{}/{font}", t.id));
        let font_family =
            glow_core::bridge::sanitize_radio_font_family(&t.font, font_url.is_some());
        let current = self.current_radio_station();
        let station_mhz = if self.radio_status.playing && self.radio_status.frequency_mhz > 0.0 {
            self.radio_status.frequency_mhz
        } else {
            current.frequency_mhz
        };
        let station_name =
            if !en && self.radio_status.playing && !self.radio_status.station_name.is_empty() {
                self.radio_status.station_name.clone()
            } else {
                current.display_name(en)
            };
        let (fallback_title, fallback_line, fallback_hint) =
            radio::initial_copy_for_station_for(&current, &[], en);
        let now_playing_title = if (!en || current.is_custom)
            && !self.radio_status.now_playing_title.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.now_playing_title.clone()
        } else {
            fallback_title
        };
        let current_line = if !en
            && !self.radio_status.current_line.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.current_line.clone()
        } else {
            fallback_line
        };
        let source_hint = if !en
            && !self.radio_status.source_hint.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.source_hint.clone()
        } else {
            fallback_hint
        };
        let (sleep_remaining_secs, dim_factor) = self.radio_sleep_remaining_and_dim();
        let custom_bg_file = self
            .store
            .state
            .radio
            .custom_bg_file
            .as_deref()
            .filter(|f| valid_radio_bg_file(f));
        let custom_bg_url = custom_bg_file.map(|f| format!("{origin}/custom-bg/{f}"));
        let custom_bg_is_video = custom_bg_file.is_some_and(|f| {
            f.rsplit('.')
                .next()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("mp4"))
        });

        RadioBridgeState {
            locale: self.locale().code().into(),
            reduced_motion: t.reduced_motion,
            font_url,
            font_family,
            playing: self.radio_status.playing,
            paused: self.radio_status.paused,
            tuning: self.radio_status.tuning,
            connecting: self.radio_status.connecting,
            fallback_offline: self.radio_status.fallback_offline,
            host_speaking: self.radio_status.host_speaking,
            station_id: current.id,
            station_name,
            frequency_mhz: station_mhz,
            now_playing_title,
            current_line,
            source_hint,
            stream_meta: self
                .radio_status
                .stream_meta
                .as_ref()
                .map(|meta| localized_engine_label(meta, en)),
            lamp_color: self.store.state.radio.lamp_color.clone(),
            lamp_mode: self.store.state.radio.lamp_mode.clone(),
            volume: self.store.state.radio.volume.clamp(0.05, 1.0),
            muted: Some(self.store.state.radio.muted),
            pure_glow: self.radio_pure_glow,
            sidebar_hidden: self.radio_hide_sidebar,
            can_back_to_reader: self.active_book.is_some(),
            sleep_remaining_secs,
            dim_factor,
            visual: self.store.state.radio.visual.sanitized(),
            visual_slots: self
                .store
                .state
                .radio
                .visual_slots
                .iter()
                .take(3)
                .map(|slot| slot.sanitized())
                .collect(),
            custom_bg_url,
            custom_bg_is_video,
        }
    }

    pub(super) fn sync_radio_state_if_changed(&mut self, cx: &App) {
        let next = self.build_radio_bridge_state();
        if self.last_sent_radio_state.as_ref() == Some(&next) {
            return;
        }
        self.radio_state_rev += 1;
        self.last_sent_radio_state = Some(next.clone());
        self.send_radio(
            RadioBridgeCommand::SyncState {
                state_rev: self.radio_state_rev,
                state: next,
            },
            cx,
        );
    }

    pub(super) fn step_radio_motion(&mut self, reduced_motion: bool) -> bool {
        if self.is_radio_webview_ready_visible() {
            return false;
        }
        let now = Instant::now();
        let dt = now
            .saturating_duration_since(self.radio_last_motion_at)
            .as_secs_f32()
            .clamp(0.004, 0.042);
        self.radio_last_motion_at = now;

        // Auto-fade transient floating radio notice pill without altering layout
        if self.page == Page::Radio
            && self.error.is_none()
            && self
                .radio_toast_at
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(2800))
        {
            self.radio_toast_at = None;
            self.notice = None;
        }

        let playing_active = self.radio_status.playing && !self.radio_status.paused;

        // 1. Vinyl platter angular inertia (smoothly accelerates & gently coasts down)
        let target_vel = if playing_active && !reduced_motion {
            0.44_f32 // ~14.3 seconds per serene revolution
        } else {
            0.0_f32
        };
        if reduced_motion {
            self.radio_vinyl_vel = 0.0;
        } else {
            self.radio_vinyl_vel += (target_vel - self.radio_vinyl_vel) * (dt * 3.6).min(1.0);
            if self.radio_vinyl_vel.abs() < 0.001 && target_vel == 0.0 {
                self.radio_vinyl_vel = 0.0;
            }
            self.radio_vinyl_angle = (self.radio_vinyl_angle + self.radio_vinyl_vel * dt)
                .rem_euclid(std::f32::consts::TAU);
        }

        // 2. Tonearm smooth pivot (0.0 parked off disc -> 1.0 engaged on grooves)
        let target_arm = if self.radio_dial_dragging {
            0.28_f32
        } else if playing_active {
            1.0_f32
        } else {
            0.0_f32
        };
        if reduced_motion || cfg!(test) {
            self.radio_tonearm_pos = target_arm;
        } else {
            self.radio_tonearm_pos += (target_arm - self.radio_tonearm_pos) * (dt * 6.4).min(1.0);
            if (target_arm - self.radio_tonearm_pos).abs() < 0.002 {
                self.radio_tonearm_pos = target_arm;
            }
        }

        // 3. Analog FM dial needle smooth glide
        let target_mhz = self.radio_drag_mhz.unwrap_or_else(|| {
            if self.radio_status.playing && self.radio_status.frequency_mhz > 0.0 {
                self.radio_status.frequency_mhz
            } else {
                self.current_radio_station().frequency_mhz
            }
        });
        if self.radio_dial_dragging
            || reduced_motion
            || cfg!(test)
            || self.radio_dial_display_mhz <= 0.0
        {
            self.radio_dial_display_mhz = target_mhz;
        } else {
            self.radio_dial_display_mhz +=
                (target_mhz - self.radio_dial_display_mhz) * (dt * 12.0).min(1.0);
            if (target_mhz - self.radio_dial_display_mhz).abs() < 0.015 {
                self.radio_dial_display_mhz = target_mhz;
            }
        }

        if reduced_motion {
            return false;
        }
        self.page == Page::Radio
            && (playing_active
                || self.radio_vinyl_vel.abs() > 0.002
                || (target_arm - self.radio_tonearm_pos).abs() > 0.004
                || (target_mhz - self.radio_dial_display_mhz).abs() > 0.02
                || self.radio_dial_dragging)
    }

    fn mhz_from_dial_x(&self, x: Pixels) -> Option<f32> {
        let bounds = self.radio_dial_bounds.lock().ok().and_then(|g| *g)?;
        let pad_x = 20.0_f32;
        let track_w = (f32::from(bounds.size.width) - pad_x * 2.0).max(20.0);
        let frac =
            ((f32::from(x) - (f32::from(bounds.origin.x) + pad_x)) / track_w).clamp(0.0, 1.0);
        let mhz = 88.0 + frac * 20.0;
        Some(((mhz * 10.0).round() / 10.0).clamp(88.0, 108.0))
    }

    pub(super) fn begin_radio_dial_drag(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mhz = self
            .mhz_from_dial_x(pos.x)
            .unwrap_or_else(|| self.current_radio_station().frequency_mhz);
        self.radio_dial_dragging = true;
        self.radio_drag_mhz = Some(mhz);
        self.radio_dial_display_mhz = mhz;
        if !self.is_radio_webview_ready_visible() {
            self.schedule_motion_frame(window, cx);
        }
        cx.notify();
    }

    pub(super) fn update_radio_dial_drag(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.radio_dial_dragging {
            return;
        }
        if let Some(mhz) = self.mhz_from_dial_x(pos.x) {
            self.radio_drag_mhz = Some(mhz);
            self.radio_dial_display_mhz = mhz;
            if !self.is_radio_webview_ready_visible() {
                self.schedule_motion_frame(window, cx);
            }
        }
    }

    pub(super) fn finish_radio_dial_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.radio_dial_dragging {
            return;
        }
        self.radio_dial_dragging = false;
        let Some(mhz) = self.radio_drag_mhz.take() else {
            cx.notify();
            return;
        };
        let stations = self.all_radio_stations();
        if let Some(st) = radio::nearest_station_for_mhz(&stations, mhz) {
            if self.radio_status.playing && self.radio_status.station_id == st.id {
                // Already tuned to this station: smoothly snap the needle back without interrupting audio
                if cfg!(test) || self.theme().reduced_motion {
                    self.radio_dial_display_mhz = st.frequency_mhz;
                } else if self.page == Page::Radio
                    && self.is_window_foreground_visible()
                    && !self.is_radio_webview_ready_visible()
                {
                    self.schedule_motion_frame(window, cx);
                }
                cx.notify();
            } else {
                self.act(Action::RadioTuneMhz(mhz), window, cx);
            }
        }
    }

    fn volume_from_bar_x(&self, x: Pixels) -> Option<f32> {
        let bounds = self.radio_vol_bounds.lock().ok().and_then(|g| *g)?;
        let pad = 7.0_f32;
        let track_w = (f32::from(bounds.size.width) - pad * 2.0).max(8.0);
        let frac = ((f32::from(x) - (f32::from(bounds.origin.x) + pad)) / track_w).clamp(0.0, 1.0);
        Some((0.05 + frac * 0.95).clamp(0.05, 1.0))
    }

    /// What the native volume bar shows: the remembered level, or 0 while the stage is muted.
    fn radio_volume_display(&self) -> f32 {
        if self.store.state.radio.muted {
            0.0
        } else {
            self.store.state.radio.volume.clamp(0.05, 1.0)
        }
    }

    /// Bed fade: 0 while muted (so the metered samples stop claiming a silent stage has energy),
    /// the sleep-timer dim otherwise.
    fn radio_fade_target(&self) -> f32 {
        if self.store.state.radio.muted {
            0.0
        } else {
            self.radio_sleep_remaining_and_dim().1
        }
    }

    /// Push the mute state to the player. The sinks get 0.0 while `volume` keeps the remembered
    /// level, so unmuting restores it (radio.rs::effective_radio_volume).
    fn apply_radio_mute(&mut self) {
        if let Some(player) = &self.radio_player {
            player.set_muted(self.store.state.radio.muted);
            player.set_fade_multiplier(self.radio_fade_target());
        }
    }

    /// `set_muted` from the stage (DESIGN §7.1 optional variant). Adjusting the volume anywhere
    /// cancels the mute and adopts the new level; this only flips the flag.
    pub(super) fn set_radio_muted(&mut self, muted: bool, cx: &mut Context<Self>) {
        if self.store.state.radio.muted == muted {
            return;
        }
        self.store.state.radio.muted = muted;
        self.apply_radio_mute();
        self.save();
        if self.radio_webview_ready {
            self.sync_radio_state_if_changed(cx);
        }
        cx.notify();
    }

    pub(super) fn begin_radio_vol_drag(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.radio_vol_dragging = true;
        if let Some(vol) = self.volume_from_bar_x(pos.x) {
            self.act(Action::RadioSetVolume(vol), window, cx);
        }
    }

    pub(super) fn update_radio_vol_drag(
        &mut self,
        pos: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        if !self.radio_vol_dragging {
            return;
        }
        if let Some(vol) = self.volume_from_bar_x(pos.x) {
            self.store.state.radio.volume = vol;
            self.store.state.radio.muted = false;
            if let Some(p) = &self.radio_player {
                p.set_volume(vol);
                p.set_muted(false);
                p.set_fade_multiplier(self.radio_fade_target());
            }
        }
    }

    pub(super) fn finish_radio_vol_drag(&mut self, cx: &mut Context<Self>) {
        if !self.radio_vol_dragging {
            return;
        }
        self.radio_vol_dragging = false;
        self.save();
        cx.notify();
    }

    pub(super) fn finish_radio_drags(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_radio_dial_drag(window, cx);
        self.finish_radio_vol_drag(cx);
    }

    pub(super) fn on_radio_dial_scroll(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.radio_last_wheel_at.elapsed() < Duration::from_millis(130) {
            return;
        }
        let delta = match event.delta {
            ScrollDelta::Pixels(p) => f32::from(p.y) + f32::from(p.x),
            ScrollDelta::Lines(p) => p.y + p.x,
        };
        if delta.abs() < 0.05 {
            return;
        }
        self.radio_last_wheel_at = Instant::now();
        if delta > 0.0 {
            self.act(Action::RadioPrevStation, window, cx);
        } else {
            self.act(Action::RadioNextStation, window, cx);
        }
    }

    fn tune_to_station(
        &mut self,
        station: RadioStation,
        with_static: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Mutual exclusion with reading ambient soundscape and audiobook TTS
        self.stop_audio_smoothly();
        if self.tts_status.active {
            if let Some(p) = &self.tts_player {
                p.stop();
            }
            self.tts_status.active = false;
            self.tts_status.paused = false;
            self.tts_status.loading = false;
        }

        self.store.state.radio.current_station_id = station.id.clone();
        self.save();

        let echoes = if station.kind == RadioStationKind::BookEchoHost {
            self.collect_book_echo_segments()
        } else {
            vec![]
        };
        let (init_title, init_line, init_hint) = radio::initial_copy_for_station(&station, &echoes);

        // Optimistically sync UI state so the dial needle and copy respond immediately with zero flash
        self.radio_status.playing = true;
        self.radio_status.paused = false;
        self.radio_status.tuning = with_static;
        self.radio_status.connecting = station.kind == RadioStationKind::OnlineStream;
        self.radio_status.fallback_offline = false;
        self.radio_status.station_id = station.id.clone();
        self.radio_status.station_name = station.name.clone();
        self.radio_status.frequency_mhz = station.frequency_mhz;
        self.radio_status.kind_label = station.kind.badge_label().into();
        self.radio_status.now_playing_title = init_title;
        self.radio_status.current_line = init_line;
        self.radio_status.source_hint = init_hint;
        self.radio_status.error = None;

        let use_real_radio = !cfg!(test)
            && (!self.is_smoke() || std::env::var_os("GLOW_SMOKE_REAL_AUDIO").is_some());
        if !use_real_radio || self.theme().reduced_motion {
            self.radio_dial_display_mhz = station.frequency_mhz;
        }

        if use_real_radio {
            let vol = self.store.state.radio.volume.clamp(0.05, 1.0);
            let host_voice = self.store.state.radio.host_voice.clone();
            let local_folder = self
                .store
                .state
                .radio
                .local_audio_folder
                .as_deref()
                .map(PathBuf::from);
            let tts_cfg = tts::TtsRuntimeConfig::from_store(
                &self.store.state.tts,
                &self.store.state.ai,
                &self.store.load_secrets(),
                &self.store.root,
            );
            self.ensure_radio().tune(
                station,
                vol,
                host_voice,
                echoes,
                local_folder,
                with_static,
                tts_cfg,
            );
            // A fresh playback starts from `vol` and fade 1.0; re-apply the mute so a station
            // change never makes a muted stage audible again.
            self.apply_radio_mute();
        } else {
            // Deterministic virtual audio sink for unit tests and unattended
            // smoke runs on headless runners without hardware audio devices.
            self.radio_status.tuning = false;
            self.radio_status.connecting = false;
            self.radio_status.error = None;
            self.radio_audio_level = 0.42;
        }
        self.radio_scatter_until = Some(Instant::now() + Duration::from_millis(1200));
        if self.page == Page::Radio
            && self.is_window_foreground_visible()
            && !self.is_radio_webview_ready_visible()
            && !self.radio_frozen
        {
            self.schedule_motion_frame(window, cx);
        }
        self.ensure_radio_telemetry_loop(window, cx);
    }

    fn execute_tune_mhz(&mut self, mhz: f32, window: &mut Window, cx: &mut Context<Self>) {
        let en = self.locale().is_english();
        let stations = self.all_radio_stations();
        if let Some(st) = radio::nearest_station_for_mhz(&stations, mhz) {
            let title = st.display_name(en);
            let actual = st.frequency_mhz;
            self.tune_to_station(st, true, window, cx);
            self.set_radio_toast(
                if en {
                    format!("Locked onto FM {actual:.1} · {title}")
                } else {
                    format!("已吸附至 FM {actual:.1} · {title}")
                },
                cx,
            );
        }
    }

    pub(super) fn tick_radio(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 0. Flush debounced TuneMhz requests (B5)
        if let Some(until) = self.radio_tune_debounce_until
            && Instant::now() >= until
        {
            self.radio_tune_debounce_until = None;
            if let Some(mhz) = self.radio_pending_tune_mhz.take() {
                self.execute_tune_mhz(mhz, window, cx);
                if self.radio_webview_ready {
                    self.sync_radio_state_if_changed(cx);
                }
                cx.notify();
            }
        }

        // 1. Poll curated station search results
        if let Some(res) = self.radio_search_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(hits)) => {
                    self.radio_search_rx = None;
                    let count = hits.len();
                    self.radio_search_results = hits;
                    self.set_radio_toast(
                        if count == 0 {
                            self.tr(
                                "暂未搜到匹配的 MP3 电台，换个关键词或点选治愈标签试试。",
                                "No matching stations found. Try another keyword or mood tag.",
                            )
                            .to_owned()
                        } else if self.locale().is_english() {
                            format!("Found {count} stations. Click Preview or Pin to dial.")
                        } else {
                            format!("已为你找到 {count} 个深夜电台，点击即可试听或收藏到刻度尺。")
                        },
                        cx,
                    );
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.radio_search_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.radio_search_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 2. Poll live RadioPlayer status & RMS energy
        if let Some(player) = &self.radio_player {
            let next_status = player.status();
            let next_level = player.audio_level();
            let status_changed = next_status.playing != self.radio_status.playing
                || next_status.paused != self.radio_status.paused
                || next_status.tuning != self.radio_status.tuning
                || next_status.connecting != self.radio_status.connecting
                || next_status.fallback_offline != self.radio_status.fallback_offline
                || next_status.station_id != self.radio_status.station_id
                || next_status.now_playing_title != self.radio_status.now_playing_title
                || next_status.current_line != self.radio_status.current_line
                || next_status.source_hint != self.radio_status.source_hint
                || next_status.stream_meta != self.radio_status.stream_meta
                || next_status.host_speaking != self.radio_status.host_speaking
                || next_status.error != self.radio_status.error;
            let level_changed = (next_level - self.radio_audio_level).abs() > 0.015;
            let radio_wv_ready_visible = self.is_radio_webview_ready_visible();
            let fg_visible = self.is_window_foreground_visible();
            let error_changed = next_status.error != self.radio_status.error;
            let chrome_status_changed = next_status.playing != self.radio_status.playing
                || next_status.paused != self.radio_status.paused
                || next_status.station_id != self.radio_status.station_id
                || next_status.station_name != self.radio_status.station_name;
            if let Some(err) = next_status.error.clone()
                && self.radio_status.error.as_deref() != Some(err.as_str())
            {
                self.error = Some(err.clone());
                if radio_wv_ready_visible {
                    self.send_radio(
                        RadioBridgeCommand::Toast {
                            message: err,
                            is_error: true,
                        },
                        cx,
                    );
                }
            }
            self.radio_status = next_status;
            self.radio_audio_level = next_level;
            // Background radio audio NEVER redraws Shelf/Reader/Journal for RMS level fluctuations.
            let native_radio_meter_visible = fg_visible
                && self.page == Page::Radio
                && !radio_wv_ready_visible
                && !self.theme().reduced_motion
                && !self.radio_frozen;
            let should_notify_ui = if self.page == Page::Radio {
                status_changed || (native_radio_meter_visible && level_changed)
            } else {
                error_changed
                    || (fg_visible
                        && (self.is_sidebar_visible() || self.is_mixer_open())
                        && chrome_status_changed)
            };
            if should_notify_ui {
                cx.notify();
            }
            if self.radio_webview_ready && self.is_radio_webview_ready_visible() {
                self.sync_radio_state_if_changed(cx);
                self.ensure_radio_telemetry_loop(window, cx);
            }
        }

        // 3. Sleep-timer smooth fade-out (audio + lamp dimming synchronously; zero background UI redraws)
        if let Some(started) = self.radio_sleep_started {
            let elapsed = started.elapsed().as_secs_f32();
            let total = (self.radio_sleep_total_secs as f32).max(1.0);
            if elapsed >= total {
                self.radio_sleep_started = None;
                self.last_radio_sleep_sec = None;
                self.last_radio_sleep_min = None;
                self.stop_radio_if_playing();
                self.set_radio_toast(
                    self.tr(
                        "深夜电台伴眠定时已结束，呼吸灯已熄灭，晚安。",
                        "Radio sleep timer finished. Lamp dimmed out, good night.",
                    ),
                    cx,
                );
                if self.radio_webview_ready && self.is_radio_webview_ready_visible() {
                    self.sync_radio_state_if_changed(cx);
                }
                cx.notify();
            } else {
                let (_, dim) = self.radio_sleep_remaining_and_dim();
                if let Some(player) = &self.radio_player {
                    player.set_fade_multiplier(if self.store.state.radio.muted {
                        0.0
                    } else {
                        dim
                    });
                }
                let rem_secs = (total - elapsed).max(0.0).ceil() as u32;
                let rem_mins = rem_secs.div_ceil(60).max(1);
                let fg_radio = self.is_window_foreground_visible() && self.page == Page::Radio;
                let wv_visible = self.is_radio_webview_ready_visible();
                if fg_radio && !wv_visible && self.last_radio_sleep_sec != Some(rem_secs) {
                    self.last_radio_sleep_sec = Some(rem_secs);
                    cx.notify();
                } else if fg_radio && wv_visible {
                    let min_changed = self.last_radio_sleep_min != Some(rem_mins);
                    if min_changed || rem_secs <= 60 {
                        self.last_radio_sleep_min = Some(rem_mins);
                        self.sync_radio_state_if_changed(cx);
                    }
                }
            }
        }

        // 4. Poll isolated Radio WebView IPC events
        let messages = self
            .radio_rx
            .as_ref()
            .map(|rx| rx.try_iter().take(64).collect::<Vec<_>>())
            .unwrap_or_default();
        for message in messages {
            let Ok(envelope) = glow_core::bridge::parse_radio_event(&message, &self.radio_session)
            else {
                continue;
            };
            if envelope.request_id <= self.radio_last_event {
                continue;
            }
            self.radio_last_event = envelope.request_id;
            match envelope.event {
                RadioBridgeEvent::Action { action } => match action {
                    RadioUiAction::Ready => {
                        self.radio_webview_ready = true;
                        self.record_perf_radio_webview("ready");
                        self.last_sent_radio_state = None;
                        self.send_radio_stations(cx);
                        self.sync_radio_state_if_changed(cx);
                        let visible = self.is_radio_webview_ready_visible();
                        self.radio_webview_was_visible = visible;
                        self.record_perf_radio_webview(if visible {
                            "set_active_true"
                        } else {
                            "set_active_false"
                        });
                        self.send_radio(RadioBridgeCommand::SetActive { active: visible }, cx);
                        if visible {
                            if let Some(view) = &self.radio_webview {
                                view.update(cx, |v, _| v.show());
                                let _ = view.read(cx).raw().focus();
                            }
                            self.record_perf_radio_webview("show");
                            self.ensure_radio_telemetry_loop(window, cx);
                        } else {
                            self.park_radio_webview(cx);
                        }
                        cx.notify();
                    }
                    RadioUiAction::TogglePlay => self.act(Action::RadioTogglePlay, window, cx),
                    RadioUiAction::PrevStation => self.act(Action::RadioPrevStation, window, cx),
                    RadioUiAction::NextStation => self.act(Action::RadioNextStation, window, cx),
                    RadioUiAction::NextSegment => self.act(Action::RadioNextSegment, window, cx),
                    RadioUiAction::CycleSleepTimer => {
                        self.act(Action::RadioCycleSleepTimer, window, cx);
                    }
                    RadioUiAction::ExtendSleepTimer { minutes } => {
                        self.extend_radio_sleep_timer(minutes, cx);
                    }
                    RadioUiAction::TogglePureGlow => {
                        self.act(Action::RadioTogglePureGlow, window, cx);
                    }
                    RadioUiAction::ToggleSidebar => {
                        self.act(Action::RadioToggleImmersive, window, cx);
                    }
                    RadioUiAction::SaveLineToJournal => {
                        self.act(Action::RadioSaveLineToJournal, window, cx);
                    }
                    RadioUiAction::OpenExploreDrawer => {
                        self.act(Action::RadioToggleDrawer, window, cx);
                    }
                    RadioUiAction::BackToShelf => self.act(Action::Page(Page::Shelf), window, cx),
                    RadioUiAction::BackToReader => {
                        if self.active_book.is_some() {
                            self.act(Action::Page(Page::Reader), window, cx);
                        }
                    }
                    RadioUiAction::OpenPalette => self.act(Action::TogglePalette, window, cx),
                    RadioUiAction::Escape => self.handle_escape(window, cx),
                    RadioUiAction::PickCustomBackdrop => {
                        self.act(Action::RadioPickCustomBackdrop, window, cx);
                    }
                    RadioUiAction::ClearCustomBackdrop => {
                        self.act(Action::RadioClearCustomBackdrop, window, cx);
                    }
                },
                RadioBridgeEvent::TuneStation { station_id } => {
                    self.act(Action::RadioTuneStation(station_id), window, cx);
                }
                RadioBridgeEvent::TuneMhz { mhz } => {
                    self.act(Action::RadioTuneMhz(mhz), window, cx);
                }
                RadioBridgeEvent::ToggleFavorite { station_id } => {
                    self.act(Action::RadioToggleFavorite(station_id), window, cx);
                }
                RadioBridgeEvent::SetVolume { volume } => {
                    self.act(Action::RadioSetVolume(volume), window, cx);
                }
                RadioBridgeEvent::SetMuted { muted } => {
                    self.set_radio_muted(muted, cx);
                }
                RadioBridgeEvent::SetLamp { color, mode } => {
                    if let Some(c) = color {
                        self.act(Action::RadioLampColor(c), window, cx);
                    }
                    if let Some(m) = mode {
                        self.act(Action::RadioLampMode(m), window, cx);
                    }
                }
                RadioBridgeEvent::UpdateVisual { params } => {
                    self.store.state.radio.visual = params.sanitized();
                    self.save();
                    if self.radio_webview_ready {
                        self.sync_radio_state_if_changed(cx);
                    }
                }
                RadioBridgeEvent::SaveVisualSlot { index, name } => {
                    let slot = RadioVisualSlot {
                        name,
                        lamp_color: self.store.state.radio.lamp_color.clone(),
                        lamp_mode: self.store.state.radio.lamp_mode.clone(),
                        params: self.store.state.radio.visual.sanitized(),
                    }
                    .sanitized();
                    let idx = index as usize;
                    if idx < 3 && slot.is_valid() {
                        if idx < self.store.state.radio.visual_slots.len() {
                            self.store.state.radio.visual_slots[idx] = slot;
                        } else {
                            self.store.state.radio.visual_slots.push(slot);
                        }
                        self.store.state.radio.visual_slots.truncate(3);
                        self.save();
                        if self.radio_webview_ready {
                            self.sync_radio_state_if_changed(cx);
                        }
                        self.set_radio_toast(
                            self.tr("已保存当前意境配方。", "Saved visual preset slot."),
                            cx,
                        );
                    }
                }
                RadioBridgeEvent::ApplyVisualSlot { index } => {
                    if let Some(slot) = self
                        .store
                        .state
                        .radio
                        .visual_slots
                        .get(index as usize)
                        .cloned()
                    {
                        let clean = slot.sanitized();
                        self.store.state.radio.lamp_color = clean.lamp_color;
                        self.store.state.radio.lamp_mode = clean.lamp_mode.clone();
                        if clean.lamp_mode == "breathe_478" {
                            self.radio_breathe_started = Instant::now();
                        }
                        self.store.state.radio.visual = clean.params;
                        self.save();
                        if self.radio_webview_ready {
                            self.sync_radio_state_if_changed(cx);
                        }
                        self.set_radio_toast(
                            self.tr("已应用视觉配方槽位。", "Applied visual preset slot."),
                            cx,
                        );
                        cx.notify();
                    }
                }
                RadioBridgeEvent::BackdropError { reason } => {
                    self.store.state.radio.visual.backdrop_mode = "pure".into();
                    self.save();
                    if self.radio_webview_ready {
                        self.sync_radio_state_if_changed(cx);
                    }
                    let msg = if reason.trim().is_empty() {
                        self.tr(
                            "自定义背景加载失败，已回落至纯净玻璃。",
                            "Custom backdrop failed to load; restored pure glass.",
                        )
                        .to_owned()
                    } else {
                        reason
                    };
                    self.set_error(msg.clone());
                    if self.is_radio_webview_ready_visible() {
                        self.send_radio(
                            RadioBridgeCommand::Toast {
                                message: msg,
                                is_error: true,
                            },
                            cx,
                        );
                    }
                    cx.notify();
                }
            }
        }
    }

    pub(super) fn perform_radio(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        match action {
            Action::RadioTogglePlay => {
                if self.radio_status.playing {
                    if self.radio_status.paused {
                        if let Some(p) = &self.radio_player {
                            p.resume();
                        }
                        self.radio_status.paused = false;
                        if self.page == Page::Radio
                            && self.is_window_foreground_visible()
                            && !self.is_radio_webview_ready_visible()
                            && !self.radio_frozen
                        {
                            self.schedule_motion_frame(window, cx);
                        }
                        self.ensure_radio_telemetry_loop(window, cx);
                    } else {
                        if let Some(p) = &self.radio_player {
                            p.pause();
                        }
                        self.radio_status.paused = true;
                        self.radio_audio_level = 0.0;
                        if self.page == Page::Radio
                            && self.is_window_foreground_visible()
                            && !self.is_radio_webview_ready_visible()
                            && self.radio_vinyl_vel.abs() > 0.002
                        {
                            self.schedule_motion_frame(window, cx);
                        }
                    }
                } else {
                    let st = self.current_radio_station();
                    self.tune_to_station(st, true, window, cx);
                }
            }
            Action::RadioTuneStation(station_id) => {
                let en = self.locale().is_english();
                let stations = self.all_radio_stations();
                let st = radio::station_by_id(&stations, &station_id);
                let title = st.display_name(en);
                let mhz = st.frequency_mhz;
                self.tune_to_station(st, true, window, cx);
                self.set_radio_toast(
                    if en {
                        format!("Tuned to FM {mhz:.1} · {title}")
                    } else {
                        format!("已调频至 FM {mhz:.1} · {title}")
                    },
                    cx,
                );
            }
            Action::RadioTuneMhz(mhz) => {
                if cfg!(test) {
                    self.execute_tune_mhz(mhz, window, cx);
                } else {
                    self.radio_pending_tune_mhz = Some(mhz.clamp(88.0, 108.0));
                    self.radio_tune_debounce_until =
                        Some(Instant::now() + Duration::from_millis(120));
                }
            }
            Action::RadioPrevStation => {
                let en = self.locale().is_english();
                let stations = self.all_radio_stations();
                if !stations.is_empty() {
                    let cur_idx = stations
                        .iter()
                        .position(|s| s.id == self.store.state.radio.current_station_id)
                        .unwrap_or(0);
                    let prev_idx = if cur_idx == 0 {
                        stations.len() - 1
                    } else {
                        cur_idx - 1
                    };
                    let st = stations[prev_idx].clone();
                    let label = format!("FM {:.1} · {}", st.frequency_mhz, st.display_name(en));
                    self.tune_to_station(st, true, window, cx);
                    self.set_radio_toast(
                        if en {
                            format!("Tuned to {label}")
                        } else {
                            format!("已调频至 {label}")
                        },
                        cx,
                    );
                }
            }
            Action::RadioNextStation => {
                let en = self.locale().is_english();
                let stations = self.all_radio_stations();
                if !stations.is_empty() {
                    let cur_idx = stations
                        .iter()
                        .position(|s| s.id == self.store.state.radio.current_station_id)
                        .unwrap_or(0);
                    let next_idx = (cur_idx + 1) % stations.len();
                    let st = stations[next_idx].clone();
                    let label = format!("FM {:.1} · {}", st.frequency_mhz, st.display_name(en));
                    self.tune_to_station(st, true, window, cx);
                    self.set_radio_toast(
                        if en {
                            format!("Tuned to {label}")
                        } else {
                            format!("已调频至 {label}")
                        },
                        cx,
                    );
                }
            }
            Action::RadioNextSegment => {
                if let Some(p) = &self.radio_player {
                    p.next_segment();
                } else {
                    let st = self.current_radio_station();
                    self.tune_to_station(st, false, window, cx);
                }
            }
            Action::RadioToggleFavorite(id) => {
                if let Some(pos) = self
                    .store
                    .state
                    .radio
                    .favorites
                    .iter()
                    .position(|f| f == &id)
                {
                    self.store.state.radio.favorites.remove(pos);
                    self.set_radio_toast(
                        self.tr("已从红心频段移出。", "Removed from favorite stations."),
                        cx,
                    );
                } else {
                    self.store.state.radio.favorites.push(id);
                    self.set_radio_toast(
                        self.tr(
                            "已点亮红心收藏，刻度尺上会为你保留这颗星点。",
                            "Starred station pinned as a warm marker on your dial.",
                        ),
                        cx,
                    );
                }
                self.save();
                if self.radio_webview_ready {
                    self.send_radio_stations(cx);
                }
            }
            Action::RadioLampColor(color) => {
                let en = self.locale().is_english();
                let resolved = RadioLampColor::from_id(&color);
                self.store.state.radio.lamp_color = resolved.id().into();
                self.save();
                self.set_radio_toast(
                    if en {
                        format!("Lamp tone switched to {}.", resolved.label_for(true))
                    } else {
                        format!("氛围灯色温已切至「{}」。", resolved.label())
                    },
                    cx,
                );
            }
            Action::RadioLampMode(mode) => {
                let en = self.locale().is_english();
                let resolved = RadioLampMode::from_id(&mode);
                self.store.state.radio.lamp_mode = resolved.id().into();
                if resolved == RadioLampMode::Breathe478 {
                    self.radio_breathe_started = Instant::now();
                }
                self.save();
                if self.page == Page::Radio
                    && self.is_window_foreground_visible()
                    && !self.is_radio_webview_ready_visible()
                    && resolved == RadioLampMode::Breathe478
                {
                    self.schedule_motion_frame(window, cx);
                }
                self.ensure_radio_telemetry_loop(window, cx);
                self.set_radio_toast(
                    if en {
                        format!(
                            "Lamp cadence set to {} ({}).",
                            resolved.label_for(true),
                            resolved.hint_for(true)
                        )
                    } else {
                        format!(
                            "呼吸灯律动已切换为「{}」（{}）。",
                            resolved.label(),
                            resolved.hint()
                        )
                    },
                    cx,
                );
            }
            Action::RadioVolume(delta) => {
                let steps = (self.store.state.radio.volume * 20.0).round() as i32 + delta as i32;
                let clamped = (steps as f32 / 20.0).clamp(0.05, 1.0);
                self.store.state.radio.volume = clamped;
                self.store.state.radio.muted = false;
                if let Some(p) = &self.radio_player {
                    p.set_volume(clamped);
                }
                self.apply_radio_mute();
                self.save();
            }
            Action::RadioSetVolume(vol) => {
                let clamped = vol.clamp(0.05, 1.0);
                self.store.state.radio.volume = clamped;
                self.store.state.radio.muted = false;
                if let Some(p) = &self.radio_player {
                    p.set_volume(clamped);
                }
                self.apply_radio_mute();
                self.save();
            }
            Action::RadioTogglePureGlow => {
                self.radio_pure_glow = !self.radio_pure_glow;
                if self.radio_pure_glow && self.is_radio_drawer_open() {
                    self.close_modal(window, cx);
                }
            }
            Action::RadioToggleImmersive => {
                self.radio_hide_sidebar = !self.radio_hide_sidebar;
                if !self.radio_hide_sidebar {
                    self.radio_pure_glow = false;
                }
            }
            Action::RadioToggleVisualMode => {
                self.radio_visual_mode = if self.radio_visual_mode == 0 { 1 } else { 0 };
                self.set_radio_toast(
                    if self.radio_visual_mode == 0 {
                        self.tr(
                            "已切至「旋转黑胶唱片」沉浸主视觉。",
                            "Switched to spinning vinyl stage.",
                        )
                    } else {
                        self.tr(
                            "已切至「治愈呼吸光球」床头氛围主视觉。",
                            "Switched to breathing bedside lamp orb.",
                        )
                    },
                    cx,
                );
            }
            Action::RadioCycleSleepTimer => {
                let cur_mins = if self.radio_sleep_started.is_some() {
                    self.radio_sleep_total_secs / 60
                } else {
                    0
                };
                let next_idx = SLEEP_PRESETS_MINS
                    .iter()
                    .position(|&m| m == cur_mins)
                    .map(|i| (i + 1) % SLEEP_PRESETS_MINS.len())
                    .unwrap_or(1);
                let next_mins = SLEEP_PRESETS_MINS[next_idx];
                if next_mins == 0 {
                    self.radio_sleep_started = None;
                    self.last_radio_sleep_sec = None;
                    if let Some(p) = &self.radio_player {
                        p.set_fade_multiplier(self.radio_fade_target());
                    }
                    self.set_radio_toast(
                        self.tr("已关闭电台伴眠定时。", "Radio sleep timer turned off."),
                        cx,
                    );
                } else {
                    self.radio_sleep_total_secs = next_mins * 60;
                    self.radio_sleep_started = Some(Instant::now());
                    self.last_radio_sleep_sec = Some(next_mins * 60);
                    if let Some(p) = &self.radio_player {
                        p.set_fade_multiplier(self.radio_fade_target());
                    }
                    self.set_radio_toast(
                        if self.locale().is_english() {
                            format!(
                                "Sleep timer set for {next_mins} min: audio and lamp fade gently in the final minute."
                            )
                        } else {
                            format!(
                                "已开启 {next_mins} 分钟伴眠定时：最后 1 分钟音量与氛围灯将同步渐暗。"
                            )
                        },
                        cx,
                    );
                }
            }
            Action::RadioToggleDrawer => {
                if self.is_radio_drawer_open() {
                    self.close_modal(window, cx);
                } else {
                    self.radio_pure_glow = false;
                    self.open_modal(ActiveModal::RadioDrawer, window, cx);
                }
            }
            Action::RadioCloseDrawer => {
                self.close_modal(window, cx);
            }
            Action::RadioDrawerTab(tab) => {
                self.radio_drawer_tab = tab.min(2);
            }
            Action::RadioToggleFavFilter => {
                self.radio_only_favorites = !self.radio_only_favorites;
            }
            Action::RadioSearchSubmit => {
                if self.radio_search_rx.is_some() {
                    return Ok(());
                }
                let query = self.radio_search_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    !query.is_empty(),
                    "{}",
                    self.tr(
                        "请输入频段名称或风格关键词（如 lofi、piano、夜话）",
                        "Enter a station name or style keyword (e.g., lofi, piano, rain)"
                    )
                );
                let custom = self.store.state.radio.custom_stations.clone();
                let (tx, rx) = self.notifying_channel();
                self.radio_search_rx = Some(rx);
                self.set_radio_toast(
                    if self.locale().is_english() {
                        format!("Filtering stations matching \"{query}\"...")
                    } else {
                        format!("正在筛选匹配「{query}」的频段…")
                    },
                    cx,
                );
                std::thread::spawn(move || {
                    let _ = tx.send(radio::search_curated_stations(&query, None, &custom));
                });
            }
            Action::RadioSearchTag(tag) => {
                if self.radio_search_rx.is_some() {
                    return Ok(());
                }
                let tag_owned = tag.to_owned();
                let custom = self.store.state.radio.custom_stations.clone();
                let (tx, rx) = self.notifying_channel();
                self.radio_search_rx = Some(rx);
                self.set_radio_toast(
                    if self.locale().is_english() {
                        format!("Filtering \"{tag}\" stations...")
                    } else {
                        format!("正在筛选「{tag}」治愈频段…")
                    },
                    cx,
                );
                std::thread::spawn(move || {
                    let _ = tx.send(radio::search_curated_stations(
                        "",
                        Some(&tag_owned),
                        &custom,
                    ));
                });
            }
            Action::RadioPreviewHit(idx) => {
                let en = self.locale().is_english();
                if let Some(hit) = self.radio_search_results.get(idx).cloned() {
                    let all = self.all_radio_stations();
                    let target =
                        all.into_iter()
                            .find(|s| s.id == hit.id)
                            .unwrap_or_else(|| RadioStation {
                                id: hit.id.clone(),
                                frequency_mhz: hit.suggested_mhz,
                                name: hit.name.clone(),
                                subtitle: if en {
                                    format!("Custom stream preview · {} kbps", hit.bitrate)
                                } else {
                                    format!("自定义流试听 · {} kbps", hit.bitrate)
                                },
                                mood_line: if en {
                                    format!(
                                        "Previewing \"{}\". Click Pin to Dial to keep it.",
                                        hit.name
                                    )
                                } else {
                                    format!(
                                        "正在试听「{}」，如果喜欢可点击收藏固定到刻度尺。",
                                        hit.name
                                    )
                                },
                                kind: RadioStationKind::OnlineStream,
                                stream_urls: vec![hit.stream_url],
                                suggested_lamp: "amber",
                                tags: hit.tags,
                                is_custom: true,
                            });
                    self.tune_to_station(target, true, window, cx);
                }
            }
            Action::RadioAddHit(idx) => {
                if let Some(hit) = self.radio_search_results.get(idx).cloned() {
                    let is_builtin = radio::builtin_stations().iter().any(|s| s.id == hit.id);
                    if !is_builtin {
                        anyhow::ensure!(
                            glow_core::model::valid_radio_stream_url(&hit.stream_url),
                            "{}",
                            self.tr(
                                "该电台缺少有效的 http(s) 音频流地址，无法加入自定义刻度尺。",
                                "This station lacks a valid http(s) stream URL and cannot be pinned as a custom stream.",
                            )
                        );
                        let exists = self
                            .store
                            .state
                            .radio
                            .custom_stations
                            .iter()
                            .any(|s| s.id == hit.id || s.stream_url == hit.stream_url);
                        if !exists {
                            self.store
                                .state
                                .radio
                                .custom_stations
                                .push(CustomRadioStation {
                                    id: hit.id.clone(),
                                    name: hit.name.clone(),
                                    subtitle: if hit.country.is_empty() {
                                        "在线收藏电台".into()
                                    } else {
                                        format!("{} · {} kbps", hit.country, hit.bitrate)
                                    },
                                    frequency_mhz: hit.suggested_mhz.clamp(88.0, 108.0),
                                    kind: "online".into(),
                                    stream_url: hit.stream_url.clone(),
                                    tags: hit.tags.clone(),
                                });
                        }
                    }
                    if !self
                        .store
                        .state
                        .radio
                        .favorites
                        .iter()
                        .any(|f| f == &hit.id)
                    {
                        self.store.state.radio.favorites.push(hit.id.clone());
                    }
                    self.save();
                    if self.radio_webview_ready {
                        self.send_radio_stations(cx);
                    }
                    let stations = self.all_radio_stations();
                    let st = radio::station_by_id(&stations, &hit.id);
                    let st_name = st.display_name(self.locale().is_english());
                    self.tune_to_station(st, true, window, cx);
                    self.set_radio_toast(
                        if self.locale().is_english() {
                            format!("Pinned \"{st_name}\" to FM {:.1}.", hit.suggested_mhz)
                        } else {
                            format!(
                                "已将「{}」收藏至 FM {:.1} 刻度尺。",
                                hit.name, hit.suggested_mhz
                            )
                        },
                        cx,
                    );
                }
            }
            Action::RadioAddCustomStream => {
                let en = self.locale().is_english();
                let name = self
                    .radio_custom_name_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_owned();
                let url = self
                    .radio_custom_url_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_owned();
                anyhow::ensure!(
                    !name.is_empty(),
                    "{}",
                    self.tr(
                        "请为自定义电台起一个名字",
                        "Please enter a name for the custom station"
                    )
                );
                anyhow::ensure!(
                    valid_radio_stream_url(&url),
                    "{}",
                    self.tr(
                        "请输入合法的 http:// 或 https:// 音频流地址（推荐 MP3 / Ogg）",
                        "Please enter a valid http:// or https:// audio stream URL (MP3 / Ogg)"
                    )
                );
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let id = format!("custom-{stamp}");
                let mhz = radio::deterministic_mhz(&url);
                self.store
                    .state
                    .radio
                    .custom_stations
                    .push(CustomRadioStation {
                        id: id.clone(),
                        name: name.clone(),
                        subtitle: self
                            .tr("我的自定义电台流", "Custom internet radio stream")
                            .into(),
                        frequency_mhz: mhz,
                        kind: "online".into(),
                        stream_url: url,
                        tags: vec![self.tr("自定义", "custom").into()],
                    });
                self.store.state.radio.favorites.push(id.clone());
                self.save();
                if self.radio_webview_ready {
                    self.send_radio_stations(cx);
                }
                self.radio_custom_name_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.radio_custom_url_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                let stations = self.all_radio_stations();
                let st = radio::station_by_id(&stations, &id);
                self.tune_to_station(st, true, window, cx);
                self.set_radio_toast(
                    if en {
                        format!("Saved and tuned to custom station \"{name}\" (FM {mhz:.1}).")
                    } else {
                        format!("已收藏并调频至自定义电台「{name}」(FM {mhz:.1})。")
                    },
                    cx,
                );
            }
            Action::RadioRemoveCustomStation(id) => {
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::RemoveCustomRadioStation(id)),
                    window,
                    cx,
                );
            }
            Action::RadioPickLocalFolder => {
                let en = self.locale().is_english();
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "选择私藏本地音乐或播客文件夹（支持 MP3 / WAV / OGG）",
                        "Select Local Audio Folder (MP3 / WAV / OGG)",
                    ));
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_folder().await {
                        let dir = handle.path().to_owned();
                        let _ = this.update_in(cx, |this, window, cx| {
                            let tracks = radio::scan_local_audio_files(&dir);
                            let count = tracks.len();
                            this.store.state.radio.local_audio_folder =
                                Some(dir.to_string_lossy().into_owned());
                            this.save();
                            let stations = this.all_radio_stations();
                            let st = radio::station_by_id(&stations, "local-tape-fm");
                            this.tune_to_station(st, true, window, cx);
                            this.set_radio_toast(
                                if count > 0 {
                                    if en {
                                        format!(
                                            "Loaded local tape folder with {count} audio tracks."
                                        )
                                    } else {
                                        format!(
                                            "已载入本地私藏磁带目录，共发现 {count} 首音频，正在温柔连播。"
                                        )
                                    }
                                } else {
                                    this.tr(
                                        "已保存该目录，但未找到 MP3 / WAV / OGG 文件，暂以雨夜炉火陪伴。",
                                        "Saved folder, though no MP3 / WAV / OGG files were found yet.",
                                    )
                                    .into()
                                },
                                cx,
                            );
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::RadioSetHostVoice(voice_id) => {
                let en = self.locale().is_english();
                self.store.state.radio.host_voice = voice_id.clone();
                self.save();
                let label = tts::voice_by_id(&voice_id).localized_label(en);
                let cur = self.current_radio_station();
                if self.radio_status.playing
                    && matches!(
                        cur.kind,
                        RadioStationKind::NightHost | RadioStationKind::BookEchoHost
                    )
                {
                    self.tune_to_station(cur, false, window, cx);
                }
                self.set_radio_toast(
                    if en {
                        format!("Night host voice switched to {label}.")
                    } else {
                        format!("深夜电台主播音色已切为「{label}」。")
                    },
                    cx,
                );
            }
            Action::RadioSaveLineToJournal => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再收入夜话。",
                        "Journal Privacy Lock is active. Unlock your journal before saving."
                    )
                );
                let en = self.locale().is_english();
                let cur = self.current_radio_station();
                let line = if !self.radio_status.current_line.trim().is_empty()
                    && self.radio_status.station_id == cur.id
                {
                    self.radio_status.current_line.trim().to_owned()
                } else {
                    cur.display_mood_line(en)
                };
                anyhow::ensure!(
                    !line.is_empty(),
                    "{}",
                    self.tr(
                        "当前没有可收藏的夜话句子",
                        "No broadcast quote available to save yet"
                    )
                );
                let title = if self.radio_status.now_playing_title.is_empty() {
                    cur.display_name(en)
                } else {
                    self.radio_status.now_playing_title.clone()
                };
                self.store.record(
                    "mood",
                    if en {
                        format!("Late-Night Radio · {title}")
                    } else {
                        format!("深夜电台 · {title}")
                    },
                    Some("安静".into()),
                    EchoResult {
                        quotes: vec![],
                        reply: line,
                        demo: false,
                    },
                    None,
                )?;
                self.set_radio_toast(
                    self.tr(
                        "已把这句深夜电台夜话温柔收入私人手账。",
                        "Saved this radio reflection to your Journal.",
                    ),
                    cx,
                );
            }
            Action::RadioPickCustomBackdrop => {
                self.hide(cx);
                self.busy = true;
                let root = self.store.root.clone();
                let title = self
                    .tr(
                        "选择电台自定义背景（图片或 MP4 视频）",
                        "Select Radio Backdrop (Image or MP4)",
                    )
                    .to_owned();
                let filter_name = self.tr("图片或 MP4 视频", "Image or MP4 Video").to_owned();
                let err_ext = self
                    .tr(
                        "仅支持 PNG、JPG、WEBP 或 MP4 文件。",
                        "Only PNG, JPG, WEBP, or MP4 files are supported.",
                    )
                    .to_owned();
                let err_magic = self
                    .tr(
                        "文件内容与扩展名不匹配或超过大小限制。",
                        "File signature does not match extension or exceeds size limit.",
                    )
                    .to_owned();
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(title)
                    .add_filter(filter_name, &["png", "jpg", "jpeg", "webp", "mp4"]);
                cx.spawn_in(window, async move |this, cx| {
                    let picked = dialog.pick_file().await;
                    let result: Option<anyhow::Result<String>> = if let Some(handle) = picked {
                        let src_path = handle.path().to_owned();
                        let res = (|| -> anyhow::Result<String> {
                            let lower_ext = src_path
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(str::to_ascii_lowercase)
                                .unwrap_or_default();
                            anyhow::ensure!(
                                matches!(
                                    lower_ext.as_str(),
                                    "png" | "jpg" | "jpeg" | "webp" | "mp4"
                                ),
                                "{err_ext}"
                            );
                            let mut file = fs::File::open(&src_path)?;
                            let total = file.metadata()?.len();
                            let mut header = [0u8; 16];
                            let n = file.read(&mut header)?;
                            let kind = sniff_radio_bg_media(&header[..n])
                                .filter(|k| {
                                    k.matches_extension(&lower_ext)
                                        && total > 0
                                        && total <= k.max_bytes()
                                })
                                .ok_or_else(|| anyhow::anyhow!("{err_magic}"))?;
                            let _ = kind;
                            let ts = std::time::SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_millis())
                                .unwrap_or(0);
                            let dest_name = format!("bg-{ts}.{lower_ext}");
                            anyhow::ensure!(valid_radio_bg_file(&dest_name), "{err_ext}");
                            let bg_dir = root.join("radio_bg");
                            fs::create_dir_all(&bg_dir)?;
                            let dest_path = bg_dir.join(&dest_name);
                            fs::copy(&src_path, &dest_path)?;
                            Self::retain_recent_radio_bg(&root, 2);
                            Ok(dest_name)
                        })();
                        Some(res)
                    } else {
                        None
                    };
                    let _ = this.update(cx, |this, cx| {
                        this.busy = false;
                        match result {
                            Some(Ok(dest_name)) => {
                                this.store.state.radio.custom_bg_file = Some(dest_name);
                                this.store.state.radio.visual.backdrop_mode = "custom".into();
                                this.save();
                                if this.radio_webview_ready {
                                    this.sync_radio_state_if_changed(cx);
                                }
                                this.set_radio_toast(
                                    this.tr("已更新自定义意境背景。", "Custom backdrop updated."),
                                    cx,
                                );
                            }
                            Some(Err(err)) => {
                                let msg = err.to_string();
                                this.set_error(msg.clone());
                                if this.is_radio_webview_ready_visible() {
                                    this.send_radio(
                                        RadioBridgeCommand::Toast {
                                            message: msg,
                                            is_error: true,
                                        },
                                        cx,
                                    );
                                }
                            }
                            None => {}
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            Action::RadioClearCustomBackdrop => {
                self.store.state.radio.custom_bg_file = None;
                self.store.state.radio.visual.backdrop_mode = "pure".into();
                self.save();
                if self.radio_webview_ready {
                    self.sync_radio_state_if_changed(cx);
                }
                self.set_radio_toast(
                    self.tr("已恢复纯净玻璃背景。", "Restored pure glass backdrop."),
                    cx,
                );
            }
            _ => {}
        }
        Ok(())
    }

    // ================= UI: Sidebar FM ON AIR Mini Companion Strip =================
    #[inline(never)]
    pub(super) fn render_sidebar_radio_mini(
        &self,
        t: &ReadingTheme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let en = self.locale().is_english();
        let playing_now = self.radio_status.playing && !self.radio_status.paused;
        let lamp_color = RadioLampColor::from_id(&self.store.state.radio.lamp_color);
        let (primary_hex, _, _, _) = lamp_color.palette();
        let cur_station = self.current_radio_station();
        let st_mhz = if self.radio_status.frequency_mhz > 0.0 {
            self.radio_status.frequency_mhz
        } else {
            cur_station.frequency_mhz
        };
        let st_name = if !en && !self.radio_status.station_name.is_empty() {
            self.radio_status.station_name.clone()
        } else {
            cur_station.display_name(en)
        };

        v_flex()
            .id("sidebar-radio-mini")
            .debug_selector(|| "sidebar-radio-mini".into())
            .gap_1()
            .px_2p5()
            .py_2()
            .rounded_xl()
            .bg(rgb(primary_hex).opacity(0.14))
            .border_1()
            .border_color(rgb(primary_hex).opacity(0.42))
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap_1p5()
                    .child(
                        h_flex()
                            .id("sidebar-radio-open")
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .gap_1p5()
                            .items_center()
                            .min_h(px(32.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::Page(Page::Radio), window, cx);
                            }))
                            .child(div().size(px(6.)).flex_shrink_0().rounded_full().bg(rgb(
                                if playing_now {
                                    primary_hex
                                } else {
                                    hex(&t.muted)
                                },
                            )))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(primary_hex))
                                    .text_ellipsis()
                                    .child(format!("FM {st_mhz:.1} · {st_name}")),
                            ),
                    )
                    .child(
                        div()
                            .id("sidebar-radio-toggle")
                            .cursor_pointer()
                            .flex_shrink_0()
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .px_1p5()
                            .py_0p5()
                            .rounded_lg()
                            .bg(rgb(primary_hex).opacity(0.24))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(primary_hex))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioTogglePlay, window, cx);
                            }))
                            .child(if playing_now {
                                self.tr("暂停", "Pause")
                            } else {
                                self.tr("继续", "Resume")
                            }),
                    ),
            )
            .child(
                h_flex()
                    .id("sidebar-radio-return")
                    .cursor_pointer()
                    .items_center()
                    .justify_between()
                    .min_h(px(32.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::Page(Page::Radio), window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if playing_now {
                                self.tr(
                                    "后台伴听中 · 点此回到电台",
                                    "Playing in background · Return",
                                )
                            } else {
                                self.tr("电台已暂停 · 点此回到电台", "Radio paused · Open")
                            }),
                    )
                    .child(
                        Icon::new(if playing_now {
                            IconName::AudioLines
                        } else {
                            IconName::Pause
                        })
                        .size(px(14.))
                        .text_color(if playing_now {
                            rgb(primary_hex)
                        } else {
                            rgb(hex(&t.muted))
                        }),
                    ),
            )
            .into_any_element()
    }

    /// New-version entry screen shown while the WebGL radio stage warms up (WebView creating
    /// or its page not ready yet). It speaks the same design language as the new stage, so
    /// the first click on 电台 never lands on the legacy GPUI radio page.
    fn radio_boot_stage(&self, _cx: &Context<Self>) -> AnyElement {
        #[cfg(all(test, feature = "ui-test"))]
        self.radio_boot_stage_rendered.set(true);
        let en = self.locale().is_english();
        let snap = self.motion_snapshot();
        let lamp_color = RadioLampColor::from_id(&self.store.state.radio.lamp_color);
        let lamp_mode = RadioLampMode::from_id(&self.store.state.radio.lamp_mode);
        let (primary_hex, core_hex, _outer_hex, stage_bg_hex) = lamp_color.palette();
        let current = self.current_radio_station();
        let playing_active = self.radio_status.playing && !self.radio_status.paused;
        let (_, dim_factor) = self.radio_sleep_remaining_and_dim();
        let station_mhz = if self.radio_status.playing && self.radio_status.frequency_mhz > 0.0 {
            self.radio_status.frequency_mhz
        } else {
            current.frequency_mhz
        };
        let station_name = current.display_name(en);

        v_flex()
            .id("radio-boot-stage")
            .debug_selector(|| "radio-boot-stage".into())
            .relative()
            .size_full()
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bg(rgb(stage_bg_hex))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .size_full()
                    .child(prism::radio_ambient_room_canvas(
                        snap,
                        lamp_color,
                        lamp_mode,
                        self.radio_audio_level,
                        self.radio_breathe_started.elapsed().as_secs_f32(),
                        playing_active,
                        dim_factor,
                        true,
                    )),
            )
            .child(
                v_flex()
                    .relative()
                    .items_center()
                    .gap_2()
                    .max_w(px(520.))
                    .px_8()
                    .py_6()
                    .rounded_2xl()
                    .bg(rgb(0x16110e).opacity(0.74))
                    .border_1()
                    .border_color(rgb(0xf4ebdd).opacity(0.14))
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(primary_hex))
                                    .child(format!("{station_mhz:.1} MHz")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(0xc4b09d))
                                    .child(station_name),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY + 6.0))
                            .font_family(self.display_font())
                            .text_color(rgb(0xf4ebdd))
                            .child(self.tr("正在为你调频…", "Tuning your stage…")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(core_hex).opacity(0.72))
                            .child(self.tr(
                                "新舞台正在预热，片刻后即可入座",
                                "The new stage is warming up, it will be ready in a moment",
                            )),
                    ),
            )
            .into_any_element()
    }

    // ================= UI: Glow FM Immersive Sanctuary Page =================
    #[inline(never)]
    pub(super) fn radio_page(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        if self.is_radio_webview_ready_visible() {
            let mut stage = div()
                .id("radio-page")
                .debug_selector(|| "radio-page".into())
                .relative()
                .size_full()
                .overflow_hidden()
                .bg(rgb(0x120f0d));
            if let Some(view) = &self.radio_webview {
                stage = stage.child(view.clone());
            }
            return stage.into_any_element();
        }
        // The new stage is warming up (WebView creating / page not ready yet): show the
        // new-version entry screen, never the legacy GPUI radio page.
        if !self.radio_webview_failed
            && (self.radio_webview.is_some() || self.radio_webview_creating)
        {
            return self.radio_boot_stage(cx);
        }
        let en = self.locale().is_english();
        let snap = self.motion_snapshot();
        let lamp_color = RadioLampColor::from_id(&self.store.state.radio.lamp_color);
        let lamp_mode = RadioLampMode::from_id(&self.store.state.radio.lamp_mode);
        let (primary_hex, core_hex, _outer_hex, stage_bg_hex) = lamp_color.palette();
        let stations = self.all_radio_stations();
        let current = self.current_radio_station();
        let playing_active = self.radio_status.playing && !self.radio_status.paused;
        let is_fav = self
            .store
            .state
            .radio
            .favorites
            .iter()
            .any(|f| f == &current.id);
        let (sleep_rem, dim_factor) = self.radio_sleep_remaining_and_dim();
        let breathe_elapsed = self.radio_breathe_started.elapsed().as_secs_f32();
        let station_scene = radio::station_scene_asset(&current.id);

        let station_mhz = if self.radio_status.playing && self.radio_status.frequency_mhz > 0.0 {
            self.radio_status.frequency_mhz
        } else {
            current.frequency_mhz
        };
        let dial_mhz = if self.radio_dial_dragging {
            self.radio_drag_mhz.unwrap_or(self.radio_dial_display_mhz)
        } else if self.radio_dial_display_mhz >= 88.0 && self.radio_dial_display_mhz <= 108.0 {
            self.radio_dial_display_mhz
        } else {
            station_mhz
        };
        let drag_nearest = if self.radio_dial_dragging {
            radio::nearest_station_for_mhz(&stations, dial_mhz)
        } else {
            None
        };
        let locked_marker_mhz = drag_nearest
            .as_ref()
            .map(|s| s.frequency_mhz)
            .or(Some(station_mhz));

        let display_mhz = if self.radio_dial_dragging {
            dial_mhz
        } else {
            station_mhz
        };
        let display_name =
            if !en && self.radio_status.playing && !self.radio_status.station_name.is_empty() {
                self.radio_status.station_name.clone()
            } else {
                current.display_name(en)
            };
        let (fallback_title, fallback_line, fallback_hint) =
            radio::initial_copy_for_station_for(&current, &[], en);
        let display_title = if (!en || current.is_custom)
            && !self.radio_status.now_playing_title.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.now_playing_title.clone()
        } else {
            fallback_title
        };
        let display_line = if !en
            && !self.radio_status.current_line.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.current_line.clone()
        } else {
            fallback_line
        };
        let display_hint = if !en
            && !self.radio_status.source_hint.is_empty()
            && self.radio_status.station_id == current.id
        {
            self.radio_status.source_hint.clone()
        } else {
            fallback_hint
        };

        let text_warm = rgb(0xf6efe6);
        let text_muted = rgb(0xaba197);
        let primary = rgb(primary_hex);
        let core = rgb(core_hex);

        // ---- Pure-Glow Zen Mode (Minimalist Full-Room Bedside Breathing Lamp Only) ----
        if self.radio_pure_glow {
            let bp_cue = if lamp_mode == RadioLampMode::Breathe478 {
                let bp = prism::breathing_phase_for(breathe_elapsed, en);
                Some(format!(
                    "{} · {}s  ·  {}",
                    bp.label, bp.seconds_left, bp.cue
                ))
            } else {
                None
            };
            return v_flex()
                .id("radio-pure-glow-stage")
                .debug_selector(|| "radio-pure-glow-stage".into())
                .relative()
                .size_full()
                .overflow_hidden()
                .items_center()
                .justify_between()
                .p_8()
                .bg(rgb(stage_bg_hex))
                .child(
                    img(station_scene)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover)
                        .opacity(0.11 * dim_factor),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .size_full()
                        .bg(rgb(stage_bg_hex).opacity(0.84)),
                )
                .child(prism::radio_ambient_room_canvas(
                    snap.clone(),
                    lamp_color,
                    lamp_mode,
                    self.radio_audio_level,
                    breathe_elapsed,
                    playing_active,
                    dim_factor,
                    true,
                ))
                .child(
                    h_flex()
                        .relative()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(text_muted.opacity(0.55 * dim_factor))
                                .child(if let Some(rem) = sleep_rem {
                                    if en {
                                        format!("Sleep Fade {:02}:{:02}", rem / 60, rem % 60)
                                    } else {
                                        format!("伴眠渐暗 {:02}:{:02}", rem / 60, rem % 60)
                                    }
                                } else {
                                    local_clock_hm()
                                }),
                        )
                        .child(
                            div()
                                .id("radio-exit-pure-glow")
                                .debug_selector(|| "radio-exit-pure-glow".into())
                                .cursor_pointer()
                                .px_3p5()
                                .py_1p5()
                                .rounded_full()
                                .bg(rgb(0xffffff).opacity(0.07))
                                .border_1()
                                .border_color(rgb(0xffffff).opacity(0.14))
                                .hover(|s| s.bg(rgb(0xffffff).opacity(0.14)))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(text_warm.opacity(0.78))
                                .min_h(px(32.))
                                .flex()
                                .items_center()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::RadioTogglePureGlow, window, cx);
                                }))
                                .child(self.tr("唤醒界面 · Esc", "Wake Controls · Esc")),
                        ),
                )
                .child(
                    v_flex()
                        .relative()
                        .items_center()
                        .gap_5()
                        .child(
                            div()
                                .id("radio-pure-orb-hit")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                                    if event.click_count() >= 2 {
                                        this.act(Action::RadioTogglePureGlow, window, cx);
                                    }
                                }))
                                .child(prism::radio_breathing_lamp_canvas(
                                    snap,
                                    lamp_color,
                                    lamp_mode,
                                    self.radio_audio_level,
                                    breathe_elapsed,
                                    playing_active,
                                    dim_factor,
                                    368.0,
                                )),
                        )
                        .child(
                            v_flex()
                                .items_center()
                                .gap_2()
                                .max_w(px(560.))
                                .child(
                                    div()
                                        .text_size(px(TEXT_HEADING))
                                        .font_family(self.display_font())
                                        .text_color(core.opacity(0.78 * dim_factor))
                                        .child(format!("FM {display_mhz:.1}  ·  {display_name}")),
                                )
                                .child(
                                    div()
                                        .h(px(22.))
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(primary.opacity(0.82 * dim_factor))
                                        .child(bp_cue.unwrap_or_default()),
                                )
                                .child(
                                    div()
                                        .h(px(74.))
                                        .overflow_hidden()
                                        .text_center()
                                        .text_size(px(TEXT_BODY))
                                        .font_family(self.display_font())
                                        .line_height(relative(1.75))
                                        .text_color(text_warm.opacity(0.60 * dim_factor))
                                        .child(display_line),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .relative()
                        .gap_3()
                        .items_center()
                        .px_5()
                        .py_2()
                        .rounded_full()
                        .bg(rgb(0xffffff).opacity(0.06))
                        .border_1()
                        .border_color(rgb(0xffffff).opacity(0.11))
                        .child(
                            div()
                                .id("pure-prev-st")
                                .cursor_pointer()
                                .px_2()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(text_muted.opacity(0.78))
                                .min_h(px(32.))
                                .flex()
                                .items_center()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::RadioPrevStation, window, cx);
                                }))
                                .child(self.tr("上一频段", "Prev Station")),
                        )
                        .child(
                            div()
                                .id("pure-play-toggle")
                                .cursor_pointer()
                                .w(px(64.))
                                .min_h(px(32.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .py_1()
                                .rounded_full()
                                .bg(primary.opacity(0.24 * dim_factor))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(core.opacity(0.92 * dim_factor))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::RadioTogglePlay, window, cx);
                                }))
                                .child(if playing_active {
                                    self.tr("暂停", "Pause")
                                } else {
                                    self.tr("开播", "Play")
                                }),
                        )
                        .child(
                            div()
                                .id("pure-next-st")
                                .cursor_pointer()
                                .min_h(px(32.))
                                .flex()
                                .items_center()
                                .px_2()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(text_muted.opacity(0.78))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::RadioNextStation, window, cx);
                                }))
                                .child(self.tr("下一频段", "Next Station")),
                        ),
                )
                .into_any_element();
        }

        // ---- Immersive Full-Viewport Glow FM Vinyl × Breathing Lamp Sanctuary ----
        let vp = window.viewport_size();
        let vp_w = f32::from(vp.width).max(640.0);
        let vp_h = f32::from(vp.height).max(520.0);
        let avail_w = if self.radio_hide_sidebar {
            vp_w
        } else {
            (vp_w - 240.0).max(540.0)
        };
        let compact = vp_h < 760.0 || avail_w < 940.0;
        let stage_size = if compact { 324.0_f32 } else { 404.0_f32 };
        let cover_d = (stage_size * 0.375 * 0.47 * 2.0).round();

        let status_badge = if self.radio_dial_dragging {
            self.tr("手动调频中", "Tuning...")
        } else if self.radio_status.connecting {
            self.tr("信号接入中…", "Connecting...")
        } else if self.radio_status.tuning {
            self.tr("电波锁频中…", "Locking Signal...")
        } else if self.radio_status.fallback_offline {
            self.tr("离线微光代播", "Offline Synth")
        } else if playing_active {
            if self.radio_status.host_speaking {
                self.tr("播映中 · 夜话", "On Air · Talk")
            } else {
                self.tr("播映中", "On Air")
            }
        } else if self.radio_status.playing && self.radio_status.paused {
            self.tr("已暂停", "Paused")
        } else {
            self.tr("待开播", "Ready")
        };

        let sleep_label = if let Some(rem) = sleep_rem {
            if en {
                format!("Sleep {:02}:{:02}", rem / 60, rem % 60)
            } else {
                format!("伴眠 {:02}:{:02}", rem / 60, rem % 60)
            }
        } else {
            self.tr("伴眠定时", "Sleep Timer").into()
        };

        // 1. Fixed-height floating glass header bar (54px)
        let mut top_right = h_flex().gap_2().items_center().flex_shrink_0();
        top_right = top_right
            .child(
                h_flex()
                    .id("radio-sleep-btn")
                    .debug_selector(|| "radio-sleep-btn".into())
                    .cursor_pointer()
                    .gap_1p5()
                    .items_center()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(if sleep_rem.is_some() {
                        primary.opacity(0.22)
                    } else {
                        rgb(0xffffff).opacity(0.06)
                    })
                    .border_1()
                    .border_color(if sleep_rem.is_some() {
                        primary.opacity(0.55)
                    } else {
                        rgb(0xffffff).opacity(0.11)
                    })
                    .hover(|s| s.border_color(primary.opacity(0.6)))
                    .min_h(px(32.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::RadioCycleSleepTimer, window, cx);
                    }))
                    .child(Icon::new(IconName::Timer).size(px(12.5)).text_color(
                        if sleep_rem.is_some() {
                            core
                        } else {
                            text_muted
                        },
                    ))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(if sleep_rem.is_some() { core } else { text_warm })
                            .child(sleep_label),
                    ),
            )
            .child(
                h_flex()
                    .id("radio-pure-glow-btn")
                    .debug_selector(|| "radio-pure-glow-btn".into())
                    .cursor_pointer()
                    .gap_1p5()
                    .items_center()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(rgb(0xffffff).opacity(0.06))
                    .border_1()
                    .border_color(rgb(0xffffff).opacity(0.11))
                    .hover(|s| {
                        s.bg(primary.opacity(0.18))
                            .border_color(primary.opacity(0.5))
                    })
                    .min_h(px(32.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::RadioTogglePureGlow, window, cx);
                    }))
                    .child(Icon::new(IconName::Moon).size(px(12.5)).text_color(core))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(text_warm)
                            .child(self.tr("纯享微光", "Pure Glow")),
                    ),
            );
        if self.active_book.is_some() {
            top_right = top_right.child(
                h_flex()
                    .id("radio-back-reader")
                    .cursor_pointer()
                    .gap_1p5()
                    .items_center()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(primary.opacity(0.15))
                    .border_1()
                    .border_color(primary.opacity(0.38))
                    .hover(|s| s.bg(primary.opacity(0.24)))
                    .min_h(px(32.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::Page(Page::Reader), window, cx);
                    }))
                    .child(
                        Icon::new(IconName::BookOpen)
                            .size(px(12.5))
                            .text_color(core),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(core)
                            .child(self.tr("回到阅读", "Resume Book")),
                    ),
            );
        }

        let top_bar = h_flex()
            .relative()
            .w_full()
            .h(px(54.))
            .flex_shrink_0()
            .px_6()
            .justify_between()
            .items_center()
            .border_b_1()
            .border_color(rgb(0xffffff).opacity(0.07))
            .child(
                h_flex()
                    .gap_2p5()
                    .items_center()
                    .child(
                        h_flex()
                            .id("radio-back-shelf")
                            .debug_selector(|| "radio-back-shelf".into())
                            .cursor_pointer()
                            .gap_1p5()
                            .items_center()
                            .px_3()
                            .py_1p5()
                            .rounded_full()
                            .bg(rgb(0xffffff).opacity(0.06))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.11))
                            .hover(|s| s.bg(rgb(0xffffff).opacity(0.12)))
                            .min_h(px(32.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::Page(Page::Shelf), window, cx);
                            }))
                            .child(
                                Icon::new(IconName::ArrowLeft)
                                    .size(px(12.5))
                                    .text_color(text_warm),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_warm)
                                    .child(self.tr("返回书架", "Library")),
                            ),
                    )
                    .child(
                        h_flex()
                            .id("radio-immersive-btn")
                            .debug_selector(|| "radio-immersive-btn".into())
                            .cursor_pointer()
                            .gap_1p5()
                            .items_center()
                            .px_2p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(if !self.radio_hide_sidebar {
                                primary.opacity(0.20)
                            } else {
                                rgb(0xffffff).opacity(0.05)
                            })
                            .border_1()
                            .border_color(if !self.radio_hide_sidebar {
                                primary.opacity(0.45)
                            } else {
                                rgb(0xffffff).opacity(0.10)
                            })
                            .hover(|s| s.border_color(primary.opacity(0.48)))
                            .min_h(px(32.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioToggleImmersive, window, cx);
                            }))
                            .child(
                                Icon::new(if self.radio_hide_sidebar {
                                    IconName::PanelLeftOpen
                                } else {
                                    IconName::PanelLeftClose
                                })
                                .size(px(12.5))
                                .text_color(text_muted),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_muted)
                                    .child(if self.radio_hide_sidebar {
                                        self.tr("侧栏", "Sidebar")
                                    } else {
                                        self.tr("收起侧栏", "Hide Bar")
                                    }),
                            ),
                    )
                    .child(
                        h_flex()
                            .w(px(122.))
                            .justify_center()
                            .gap_1p5()
                            .items_center()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(primary.opacity(0.15))
                            .border_1()
                            .border_color(primary.opacity(0.36))
                            .child(
                                div()
                                    .size(px(6.))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(if playing_active { primary } else { text_muted }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(core)
                                    .child(status_badge),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(text_muted.opacity(0.85))
                            .child(if en {
                                format!("Late-Night Radio · {}", local_clock_hm())
                            } else {
                                format!("深夜电台 · {}", local_clock_hm())
                            }),
                    ),
            )
            .child(top_right);

        // 2. Left Hero Visual Stage: Spinning Vinyl Turntable OR Breathing Glow Orb (fixed size!)
        let turntable_visual: AnyElement = if self.radio_visual_mode == 0 {
            div()
                .relative()
                .size(px(stage_size))
                .flex()
                .items_center()
                .justify_center()
                .child(prism::radio_vinyl_underlay_canvas(
                    snap.clone(),
                    lamp_color,
                    lamp_mode,
                    self.radio_audio_level,
                    breathe_elapsed,
                    self.radio_vinyl_angle,
                    playing_active,
                    self.radio_dial_dragging,
                    dim_factor,
                    stage_size,
                ))
                .child(
                    div()
                        .absolute()
                        .size(px(cover_d))
                        .rounded(px(cover_d * 0.5))
                        .overflow_hidden()
                        .child(prism::radio_vinyl_cover_canvas(
                            station_scene,
                            self.radio_vinyl_angle,
                            dim_factor,
                            cover_d,
                            self.theme().reduced_motion,
                            Arc::clone(&self.radio_cover_cache),
                        )),
                )
                .child(prism::radio_vinyl_overlay_canvas(
                    snap.clone(),
                    lamp_color,
                    self.radio_audio_level,
                    self.radio_vinyl_angle,
                    self.radio_tonearm_pos,
                    playing_active,
                    dim_factor,
                    stage_size,
                ))
                .into_any_element()
        } else {
            prism::radio_breathing_lamp_canvas(
                snap.clone(),
                lamp_color,
                lamp_mode,
                self.radio_audio_level,
                breathe_elapsed,
                playing_active,
                dim_factor,
                stage_size,
            )
            .into_any_element()
        };

        let left_hero = v_flex()
            .flex_shrink_0()
            .w(px(stage_size))
            .items_center()
            .gap_1p5()
            .child(
                div()
                    .id("radio-lamp-stage")
                    .debug_selector(|| "radio-lamp-stage".into())
                    .cursor_pointer()
                    .size(px(stage_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                        if event.click_count() >= 2 {
                            this.act(Action::RadioTogglePureGlow, window, cx);
                        }
                    }))
                    .child(turntable_visual),
            )
            .child(
                div()
                    .h(px(18.))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(text_muted.opacity(0.62))
                    .child(if self.radio_visual_mode == 0 {
                        self.tr(
                            "旋转黑胶唱片 · 双击进入纯享微光",
                            "Spinning Vinyl · Double-click for Pure Glow",
                        )
                    } else {
                        self.tr(
                            "床头呼吸氛围灯 · 双击进入纯享微光",
                            "Breathing Bedside Lamp · Double-click for Pure Glow",
                        )
                    }),
            );

        // 3. Right Editorial Lyric / Night-Talk & Fixed 2x4 Station Preset Stage (ZERO JITTER!)
        let is_host_or_local = matches!(
            current.kind,
            RadioStationKind::NightHost
                | RadioStationKind::BookEchoHost
                | RadioStationKind::LocalFolder
        );
        let subtitle_line = if lamp_mode == RadioLampMode::Breathe478 {
            let bp = prism::breathing_phase_for(breathe_elapsed, en);
            if en {
                format!(
                    "Breathing Lamp · {} {}s · {}",
                    bp.label, bp.seconds_left, bp.cue
                )
            } else {
                format!(
                    "呼吸氛围灯 · {} {}s · {}",
                    bp.label, bp.seconds_left, bp.cue
                )
            }
        } else {
            display_hint
        };

        let card_h = if compact { 164.0_f32 } else { 196.0_f32 };
        let lyric_card = v_flex()
            .w_full()
            .h(px(card_h))
            .flex_shrink_0()
            .rounded_2xl()
            .bg(rgb(0x0b0c12).opacity(0.48))
            .border_1()
            .border_color(primary.opacity(0.22))
            .overflow_hidden()
            .child(
                v_flex()
                    .id("radio-story-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_5()
                    .py_4()
                    .gap_2()
                    .child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(primary.opacity(0.88))
                                    .text_ellipsis()
                                    .child(display_title),
                            )
                            .child(self.waveform_bars(playing_active, &[4., 10., 6., 12., 5.])),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.display_font())
                            .line_height(relative(1.85))
                            .text_color(text_warm.opacity(0.92))
                            .child(display_line),
                    ),
            )
            .child(
                h_flex()
                    .h(px(38.))
                    .flex_shrink_0()
                    .px_4()
                    .items_center()
                    .justify_between()
                    .bg(rgb(0xffffff).opacity(0.025))
                    .border_t_1()
                    .border_color(rgb(0xffffff).opacity(0.07))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(text_muted.opacity(0.75))
                            .text_ellipsis()
                            .child(if self.radio_status.fallback_offline {
                                self.tr(
                                    "离线微光琴韵温柔代播中",
                                    "Playing offline ambient synth smoothly",
                                )
                                .to_owned()
                            } else if let Some(meta) = &self.radio_status.stream_meta {
                                localized_engine_label(meta, self.locale().is_english())
                            } else {
                                self.tr(
                                    "沉浸伴听 · 切回书架仍可在后台轻声播放",
                                    "Background audio continues softly when returning to Library",
                                )
                                .to_owned()
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .flex_shrink_0()
                            .when(is_host_or_local, |el| {
                                el.child(
                                    div()
                                        .id("radio-next-segment")
                                        .cursor_pointer()
                                        .px_2p5()
                                        .py_1()
                                        .rounded_full()
                                        .bg(rgb(0xffffff).opacity(0.07))
                                        .border_1()
                                        .border_color(rgb(0xffffff).opacity(0.11))
                                        .hover(|s| s.border_color(primary.opacity(0.55)))
                                        .min_h(px(32.))
                                        .flex()
                                        .items_center()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(text_warm.opacity(0.86))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.act(Action::RadioNextSegment, window, cx);
                                        }))
                                        .child(if current.kind == RadioStationKind::LocalFolder {
                                            self.tr("下一首", "Next Track")
                                        } else {
                                            self.tr("换一句", "Next Line")
                                        }),
                                )
                            })
                            .child(
                                div()
                                    .id("radio-save-journal")
                                    .cursor_pointer()
                                    .min_h(px(32.))
                                    .flex()
                                    .items_center()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_full()
                                    .bg(primary.opacity(0.14))
                                    .border_1()
                                    .border_color(primary.opacity(0.32))
                                    .hover(|s| s.bg(primary.opacity(0.24)))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(core)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::RadioSaveLineToJournal, window, cx);
                                    }))
                                    .child(self.tr("收入手账", "Save to Journal")),
                            ),
                    ),
            );

        // Fixed-height 2×4 symmetrical station preset grid (76px total — NEVER wraps or shifts!)
        let mut preset_slots: Vec<RadioStation> = stations.iter().take(8).cloned().collect();
        if stations.len() > 8
            && !preset_slots.iter().any(|s| s.id == current.id)
            && let Some(last) = preset_slots.last_mut()
        {
            *last = current.clone();
        }
        let render_preset_row = |slice: &[RadioStation]| {
            let mut row = h_flex().w_full().h(px(34.)).gap_1p5().items_center();
            for st in slice {
                let active = st.id == current.id;
                let previewed = drag_nearest.as_ref().is_some_and(|d| d.id == st.id);
                let fav = self.store.state.radio.favorites.iter().any(|f| f == &st.id);
                let sid = st.id.clone();
                row = row.child(
                    h_flex()
                        .id(SharedString::from(format!("fm-pill-{}", st.id)))
                        .cursor_pointer()
                        .flex_1()
                        .min_w_0()
                        .h(px(34.))
                        .gap_1()
                        .items_center()
                        .px_2p5()
                        .rounded_xl()
                        .bg(if previewed {
                            primary.opacity(0.32)
                        } else if active {
                            primary.opacity(0.22)
                        } else {
                            rgb(0xffffff).opacity(0.045)
                        })
                        .border_1()
                        .border_color(if previewed || active {
                            primary.opacity(0.68)
                        } else {
                            rgb(0xffffff).opacity(0.09)
                        })
                        .hover(|s| s.border_color(primary.opacity(0.55)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::RadioTuneStation(sid.clone()), window, cx);
                        }))
                        .child(div().size(px(5.5)).flex_shrink_0().rounded_full().bg(
                            if active || previewed {
                                core
                            } else if fav {
                                primary
                            } else {
                                text_muted.opacity(0.45)
                            },
                        ))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(if active || previewed {
                                    core
                                } else {
                                    text_muted
                                })
                                .child(format!("{:.1}", st.frequency_mhz)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(if active || previewed {
                                    text_warm
                                } else {
                                    text_muted
                                })
                                .text_ellipsis()
                                .child(st.display_name(en)),
                        ),
                );
            }
            row
        };
        let row1_end = preset_slots.len().min(4);
        let preset_grid = v_flex()
            .w_full()
            .h(px(74.))
            .flex_shrink_0()
            .gap_1p5()
            .child(render_preset_row(&preset_slots[..row1_end]))
            .child(render_preset_row(&preset_slots[row1_end..]));

        let right_editorial = v_flex()
            .flex_1()
            .min_w_0()
            .max_w(px(540.))
            .gap_3()
            .child(
                // Fixed-height station headline (42px)
                h_flex()
                    .w_full()
                    .h(px(42.))
                    .flex_shrink_0()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .flex_shrink_0()
                            .w(px(116.))
                            .text_size(px(TEXT_DISPLAY))
                            .font_family(self.display_font())
                            .text_color(if self.radio_dial_dragging {
                                primary
                            } else {
                                core
                            })
                            .child(format!("FM {display_mhz:.1}")),
                    )
                    .child(
                        div()
                            .w(px(1.))
                            .h(px(22.))
                            .flex_shrink_0()
                            .bg(rgb(0xffffff).opacity(0.18)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(text_warm)
                            .text_ellipsis()
                            .child(
                                drag_nearest
                                    .as_ref()
                                    .map(|s| s.display_name(en))
                                    .unwrap_or(display_name),
                            ),
                    )
                    .child({
                        let fav_id = current.id.clone();
                        div()
                            .id("radio-fav-btn")
                            .debug_selector(|| "radio-fav-btn".into())
                            .cursor_pointer()
                            .flex_shrink_0()
                            .size(px(34.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(if is_fav {
                                primary.opacity(0.24)
                            } else {
                                rgb(0xffffff).opacity(0.06)
                            })
                            .border_1()
                            .border_color(if is_fav {
                                primary.opacity(0.65)
                            } else {
                                rgb(0xffffff).opacity(0.12)
                            })
                            .hover(|s| s.border_color(primary.opacity(0.6)))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::RadioToggleFavorite(fav_id.clone()), window, cx);
                            }))
                            .child(
                                Icon::new(IconName::Heart)
                                    .size(px(14.))
                                    .text_color(if is_fav { primary } else { text_muted }),
                            )
                    }),
            )
            .child(
                // Fixed-height badge + subtitle / breathing cadence slot (26px)
                h_flex()
                    .w_full()
                    .h(px(26.))
                    .flex_shrink_0()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_2p5()
                            .py_0p5()
                            .rounded_full()
                            .bg(primary.opacity(0.16))
                            .border_1()
                            .border_color(primary.opacity(0.32))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(core)
                            .child(current.kind.badge_label_for(en)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(if lamp_mode == RadioLampMode::Breathe478 {
                                core.opacity(0.88)
                            } else {
                                text_muted
                            })
                            .text_ellipsis()
                            .child(subtitle_line),
                    ),
            )
            .child(lyric_card)
            .child(preset_grid);

        let hero_stage = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .px_8()
            .flex()
            .items_center()
            .justify_center()
            .child(
                h_flex()
                    .w_full()
                    .max_w(px(1060.))
                    .items_center()
                    .justify_center()
                    .gap(px(if compact { 24. } else { 44. }))
                    .child(left_hero)
                    .child(right_editorial),
            );

        // 4. Full-Width Draggable Analog 88.0 – 108.0 MHz FM Tuner Deck (fixed 96px)
        let markers: Vec<(f32, bool)> = stations
            .iter()
            .map(|s| {
                (
                    s.frequency_mhz,
                    self.store.state.radio.favorites.iter().any(|f| f == &s.id),
                )
            })
            .collect();
        let tuner_status_text = if let Some(ref target) = drag_nearest {
            let tname = target.display_name(en);
            if en {
                format!(
                    "Tuning FM {:.1} · Snap to FM {:.1} · {tname}",
                    dial_mhz, target.frequency_mhz
                )
            } else {
                format!(
                    "拖动调频 FM {:.1}  →  松手吸附 FM {:.1} · {tname}",
                    dial_mhz, target.frequency_mhz
                )
            }
        } else if en {
            format!(
                "Locked on FM {:.1} · {}",
                station_mhz,
                current.display_name(true)
            )
        } else {
            format!("当前锁频 FM {:.1} · {}", station_mhz, current.name)
        };
        let tuner_deck = div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .px_8()
            .pb_2p5()
            .flex()
            .justify_center()
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(1060.))
                    .h(px(96.))
                    .px_4()
                    .py_2()
                    .justify_between()
                    .rounded_2xl()
                    .bg(rgb(0x0b0c12).opacity(0.46))
                    .border_1()
                    .border_color(if self.radio_dial_dragging {
                        primary.opacity(0.48)
                    } else {
                        primary.opacity(0.20)
                    })
                    .child(
                        h_flex()
                            .h(px(16.))
                            .justify_between()
                            .items_center()
                            .px_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_muted.opacity(0.76))
                                    .child(self.tr(
                                        "88.0 - 108.0 MHz · 按住指针左右拖动调频 / 滚轮切台",
                                        "88.0 - 108.0 MHz · Drag dial needle or scroll to tune",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(if self.radio_dial_dragging {
                                        core
                                    } else {
                                        primary
                                    })
                                    .child(tuner_status_text),
                            ),
                    )
                    .child(
                        h_flex()
                            .h(px(13.))
                            .justify_between()
                            .items_center()
                            .px_3()
                            .children(
                                [
                                    "88", "90", "92", "94", "96", "98", "100", "102", "104", "106",
                                    "108 MHz",
                                ]
                                .into_iter()
                                .map(|lbl| {
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(text_muted.opacity(0.68))
                                        .child(lbl)
                                }),
                            ),
                    )
                    .child(
                        div()
                            .id("radio-dial-track")
                            .debug_selector(|| "radio-dial-track".into())
                            .relative()
                            .w_full()
                            .h(px(54.))
                            .cursor(if self.radio_dial_dragging {
                                CursorStyle::ClosedHand
                            } else {
                                CursorStyle::OpenHand
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                    this.begin_radio_dial_drag(event.position, window, cx);
                                    cx.stop_propagation();
                                }),
                            )
                            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                                this.on_radio_dial_scroll(event, window, cx);
                            }))
                            .child(prism::fm_tuner_dial_canvas(
                                snap.clone(),
                                dial_mhz,
                                locked_marker_mhz,
                                markers,
                                lamp_color,
                                playing_active,
                                self.radio_dial_dragging,
                                Arc::clone(&self.radio_dial_bounds),
                            )),
                    ),
            );

        // 5. Bottom Immersive Glass Control Dock (fixed 70px, rock-solid 3-zone grid!)
        let mut lamp_swatches = h_flex().gap_1p5().items_center();
        for c in RadioLampColor::ALL {
            let (c_hex, _, _, _) = c.palette();
            let active = c == lamp_color;
            let cid = c.id().to_owned();
            lamp_swatches = lamp_swatches.child(
                div()
                    .id(SharedString::from(format!("lamp-color-{}", c.id())))
                    .debug_selector(move || format!("lamp-color-{}", c.id()))
                    .cursor_pointer()
                    .size(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_1()
                    .border_color(if active {
                        rgb(c_hex)
                    } else {
                        rgb(0xffffff).opacity(0.14)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::RadioLampColor(cid.clone()), window, cx);
                    }))
                    .child(div().size(px(14.)).rounded_full().bg(rgb(c_hex))),
            );
        }

        let mut mode_pills = h_flex().gap_1().items_center();
        for m in RadioLampMode::ALL {
            let active = m == lamp_mode;
            let mid = m.id().to_owned();
            let short_label = match m {
                RadioLampMode::Audio => self.tr("声波", "Pulse"),
                RadioLampMode::Breathe478 => self.tr("呼吸", "Breath"),
                RadioLampMode::Steady => self.tr("暖灯", "Steady"),
            };
            mode_pills = mode_pills.child(
                div()
                    .id(SharedString::from(format!("lamp-mode-{}", m.id())))
                    .debug_selector(move || format!("lamp-mode-{}", m.id()))
                    .cursor_pointer()
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded_lg()
                    .bg(if active {
                        primary.opacity(0.24)
                    } else {
                        rgb(0xffffff).opacity(0.05)
                    })
                    .border_1()
                    .border_color(if active {
                        primary.opacity(0.60)
                    } else {
                        rgb(0xffffff).opacity(0.10)
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(if active { core } else { text_muted })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::RadioLampMode(mid.clone()), window, cx);
                    }))
                    .child(short_label),
            );
        }

        let vol_pct = (self.radio_volume_display() * 100.0).round() as u32;
        let drawer_open = self.is_radio_drawer_open();
        let bottom_dock = h_flex()
            .relative()
            .w_full()
            .h(px(68.))
            .flex_shrink_0()
            .px_4()
            .justify_between()
            .items_center()
            .gap_2()
            .bg(rgb(0x090a0f).opacity(0.76))
            .border_t_1()
            .border_color(primary.opacity(0.18))
            // Left: Breathing Lamp Color + Cadence + Vinyl/Orb visual toggle
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .items_center()
                    .child(lamp_swatches)
                    .child(div().w(px(1.)).h(px(16.)).bg(rgb(0xffffff).opacity(0.12)))
                    .child(mode_pills)
                    .child(div().w(px(1.)).h(px(16.)).bg(rgb(0xffffff).opacity(0.12)))
                    .child(
                        div()
                            .id("radio-visual-toggle")
                            .debug_selector(|| "radio-visual-toggle".into())
                            .cursor_pointer()
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .bg(rgb(0xffffff).opacity(0.06))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.12))
                            .hover(|s| s.border_color(primary.opacity(0.55)))
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(text_warm.opacity(0.88))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioToggleVisualMode, window, cx);
                            }))
                            .child(if self.radio_visual_mode == 0 {
                                self.tr("切光球", "Lamp Orb")
                            } else {
                                self.tr("切黑胶", "Vinyl")
                            }),
                    ),
            )
            // Center: Rock-solid fixed-width circular Transport Cluster (NEVER shifts!)
            .child(
                h_flex()
                    .w(px(148.))
                    .flex_shrink_0()
                    .justify_center()
                    .gap_2p5()
                    .items_center()
                    .child(
                        div()
                            .id("radio-prev-btn")
                            .debug_selector(|| "radio-prev-btn".into())
                            .cursor_pointer()
                            .size(px(36.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(0xffffff).opacity(0.06))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.12))
                            .hover(|s| s.border_color(primary.opacity(0.6)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioPrevStation, window, cx);
                            }))
                            .child(
                                Icon::new(IconName::ChevronLeft)
                                    .size(px(16.))
                                    .text_color(text_warm),
                            ),
                    )
                    .child(
                        div()
                            .id("radio-play-btn")
                            .debug_selector(|| "radio-play-btn".into())
                            .cursor_pointer()
                            .size(px(48.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(primary)
                            .hover(|s| s.opacity(0.92))
                            .shadow_md()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioTogglePlay, window, cx);
                            }))
                            .child(
                                Icon::new(if playing_active {
                                    IconName::Pause
                                } else {
                                    IconName::Play
                                })
                                .size(px(19.))
                                .text_color(rgb(0x141010)),
                            ),
                    )
                    .child(
                        div()
                            .id("radio-next-btn")
                            .debug_selector(|| "radio-next-btn".into())
                            .cursor_pointer()
                            .size(px(36.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(0xffffff).opacity(0.06))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.12))
                            .hover(|s| s.border_color(primary.opacity(0.6)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioNextStation, window, cx);
                            }))
                            .child(
                                Icon::new(IconName::ChevronRight)
                                    .size(px(16.))
                                    .text_color(text_warm),
                            ),
                    ),
            )
            // Right: Draggable Smooth Volume Slider + Explore Drawer Trigger
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .justify_end()
                    .gap_2p5()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(0xffffff).opacity(0.05))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.10))
                            .child(
                                div()
                                    .id("radio-vol-down")
                                    .cursor_pointer()
                                    .size(px(32.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(TEXT_SM))
                                    .text_color(text_warm)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::RadioVolume(-1), window, cx);
                                    }))
                                    .child("−"),
                            )
                            .child(
                                div()
                                    .id("radio-vol-track")
                                    .debug_selector(|| "radio-vol-track".into())
                                    .cursor(if self.radio_vol_dragging {
                                        CursorStyle::ClosedHand
                                    } else {
                                        CursorStyle::OpenHand
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                            this.begin_radio_vol_drag(event.position, window, cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(prism::radio_volume_bar_canvas(
                                        self.radio_volume_display(),
                                        lamp_color,
                                        self.radio_vol_dragging,
                                        Arc::clone(&self.radio_vol_bounds),
                                    )),
                            )
                            .child(
                                div()
                                    .id("radio-vol-up")
                                    .cursor_pointer()
                                    .size(px(32.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(TEXT_SM))
                                    .text_color(text_warm)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::RadioVolume(1), window, cx);
                                    }))
                                    .child("+"),
                            )
                            .child(
                                div()
                                    .w(px(30.))
                                    .text_right()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_muted)
                                    .child(format!("{vol_pct}%")),
                            ),
                    )
                    .child(
                        h_flex()
                            .id("radio-drawer-btn")
                            .debug_selector(|| "radio-drawer-btn".into())
                            .cursor_pointer()
                            .flex_shrink_0()
                            .gap_1p5()
                            .items_center()
                            .px_3()
                            .py_1p5()
                            .rounded_full()
                            .bg(if drawer_open {
                                primary.opacity(0.28)
                            } else {
                                primary.opacity(0.14)
                            })
                            .border_1()
                            .border_color(primary.opacity(0.45))
                            .hover(|s| s.bg(primary.opacity(0.24)))
                            .min_h(px(32.))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::RadioToggleDrawer, window, cx);
                            }))
                            .child(Icon::new(IconName::Search).size(px(12.5)).text_color(core))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(core)
                                    .child(self.tr("探索频段", "Explore")),
                            ),
                    ),
            );

        v_flex()
            .id("radio-page")
            .debug_selector(|| "radio-page".into())
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(stage_bg_hex))
            .text_color(text_warm)
            .child(
                img(station_scene)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(0.22 * dim_factor),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .size_full()
                    .bg(rgb(stage_bg_hex).opacity(0.76)),
            )
            .child(prism::radio_ambient_room_canvas(
                snap,
                lamp_color,
                lamp_mode,
                self.radio_audio_level,
                breathe_elapsed,
                playing_active,
                dim_factor,
                false,
            ))
            .child(top_bar)
            .child(hero_stage)
            .child(tuner_deck)
            .child(bottom_dock)
            .into_any_element()
    }

    // ================= UI: Explore / Search / Custom / Local Stations Modal =================
    #[inline(never)]
    pub(super) fn radio_drawer_modal(&self, cx: &Context<Self>) -> AnyElement {
        let en = self.locale().is_english();
        let lamp_color = RadioLampColor::from_id(&self.store.state.radio.lamp_color);
        let (primary_hex, core_hex, _, stage_bg_hex) = lamp_color.palette();
        let primary = rgb(primary_hex);
        let core = rgb(core_hex);
        let text_warm = rgb(0xf4ebe0);
        let text_muted = rgb(0xa89f96);

        let tabs = [
            (0u8, self.tr("频段与主播", "Stations & Hosts")),
            (1u8, self.tr("在线搜台 · 自定义流", "Search & Custom URL")),
            (2u8, self.tr("本地私藏磁带", "Local Audio")),
        ];
        let mut tab_bar = h_flex()
            .gap_1p5()
            .p_1()
            .rounded_xl()
            .bg(rgb(0xffffff).opacity(0.05));
        for (idx, label) in tabs {
            let active = self.radio_drawer_tab == idx;
            tab_bar = tab_bar.child(
                div()
                    .id(SharedString::from(format!("radio-tab-{idx}")))
                    .cursor_pointer()
                    .flex_1()
                    .py_1p5()
                    .rounded_lg()
                    .flex()
                    .justify_center()
                    .bg(if active {
                        primary.opacity(0.24)
                    } else {
                        rgb(0x000000).opacity(0.0)
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .min_h(px(32.))
                    .text_color(if active { core } else { text_muted })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::RadioDrawerTab(idx), window, cx);
                    }))
                    .child(label),
            );
        }

        let body: AnyElement = match self.radio_drawer_tab {
            0 => {
                let stations = self.all_radio_stations();
                let mut list = v_flex().gap_2();
                let filtered: Vec<&RadioStation> = stations
                    .iter()
                    .filter(|s| {
                        !self.radio_only_favorites
                            || self.store.state.radio.favorites.iter().any(|f| f == &s.id)
                    })
                    .collect();
                for st in filtered {
                    let active = st.id == self.store.state.radio.current_station_id;
                    let fav = self.store.state.radio.favorites.iter().any(|f| f == &st.id);
                    let sid = st.id.clone();
                    let fav_id = st.id.clone();
                    let rm_id = st.id.clone();
                    list = list.child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .p_3()
                            .rounded_xl()
                            .bg(if active {
                                primary.opacity(0.18)
                            } else {
                                rgb(0xffffff).opacity(0.04)
                            })
                            .border_1()
                            .border_color(if active {
                                primary.opacity(0.60)
                            } else {
                                rgb(0xffffff).opacity(0.09)
                            })
                            .child(
                                h_flex()
                                    .id(SharedString::from(format!("drawer-tune-{}", st.id)))
                                    .cursor_pointer()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_3()
                                    .items_center()
                                    .min_h(px(32.))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.act(Action::RadioTuneStation(sid.clone()), window, cx);
                                    }))
                                    .child(
                                        h_flex()
                                            .w(px(62.))
                                            .gap_1p5()
                                            .items_center()
                                            .child(
                                                div().size(px(6.)).rounded_full().bg(rgb(
                                                    RadioLampColor::from_id(st.suggested_lamp)
                                                        .palette()
                                                        .0,
                                                )),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.display_font())
                                                    .text_color(core)
                                                    .child(format!("{:.1}", st.frequency_mhz)),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_0p5()
                                            .child(
                                                h_flex()
                                                    .gap_1p5()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .text_size(px(TEXT_SM))
                                                            .font_family(self.ui_font())
                                                            .text_color(text_warm)
                                                            .child(st.display_name(en)),
                                                    )
                                                    .child(
                                                        div()
                                                            .px_1p5()
                                                            .py_0p5()
                                                            .rounded_full()
                                                            .bg(primary.opacity(0.14))
                                                            .text_size(px(TEXT_SM))
                                                            .font_family(self.ui_font())
                                                            .text_color(core)
                                                            .child(st.kind.badge_label_for(en)),
                                                    )
                                                    .when(!st.tags.is_empty(), |el| {
                                                        el.child(
                                                            div()
                                                                .text_size(px(TEXT_SM))
                                                                .font_family(self.ui_font())
                                                                .text_color(
                                                                    text_muted.opacity(0.76),
                                                                )
                                                                .child(
                                                                    st.tags
                                                                        .iter()
                                                                        .take(2)
                                                                        .map(|t| format!("#{t}"))
                                                                        .collect::<Vec<_>>()
                                                                        .join(" "),
                                                                ),
                                                        )
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(text_muted)
                                                    .text_ellipsis()
                                                    .child(st.display_subtitle(en)),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("drawer-fav-{}", st.id)))
                                            .cursor_pointer()
                                            .p_1p5()
                                            .rounded_lg()
                                            .bg(if fav {
                                                primary.opacity(0.22)
                                            } else {
                                                rgb(0xffffff).opacity(0.05)
                                            })
                                            .size(px(32.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.act(
                                                    Action::RadioToggleFavorite(fav_id.clone()),
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            .child(
                                                Icon::new(IconName::Heart)
                                                    .size(px(12.5))
                                                    .text_color(if fav {
                                                        primary
                                                    } else {
                                                        text_muted
                                                    }),
                                            ),
                                    )
                                    .when(st.is_custom, |el| {
                                        el.child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "drawer-rm-{}",
                                                    st.id
                                                )))
                                                .cursor_pointer()
                                                .size(px(32.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded_lg()
                                                .bg(rgb(0xffffff).opacity(0.05))
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.act(
                                                            Action::RadioRemoveCustomStation(
                                                                rm_id.clone(),
                                                            ),
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                ))
                                                .child(
                                                    Icon::new(IconName::X)
                                                        .size(px(12.))
                                                        .text_color(text_muted),
                                                ),
                                        )
                                    }),
                            ),
                    );
                }

                // Night host voice chooser
                let mut voice_row = h_flex().gap_1p5().flex_wrap();
                for v in tts::VOICES.iter().take(4) {
                    let selected = self.store.state.radio.host_voice == v.id;
                    let vid = v.id.to_owned();
                    voice_row = voice_row.child(
                        div()
                            .id(SharedString::from(format!("radio-voice-{}", v.id)))
                            .cursor_pointer()
                            .px_2p5()
                            .py_1()
                            .rounded_lg()
                            .bg(if selected {
                                primary.opacity(0.24)
                            } else {
                                rgb(0xffffff).opacity(0.05)
                            })
                            .border_1()
                            .border_color(if selected {
                                primary.opacity(0.65)
                            } else {
                                rgb(0xffffff).opacity(0.10)
                            })
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .text_color(if selected { core } else { text_muted })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::RadioSetHostVoice(vid.clone()), window, cx);
                            }))
                            .child(format!(
                                "{} · {}",
                                v.localized_label(en),
                                v.localized_style(en)
                            )),
                    );
                }

                v_flex()
                    .gap_3()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_muted)
                                    .child(self.tr(
                                        "点击频段即刻调频收听（带老收音机柔和过渡音）",
                                        "Click any station to tune with warm static transition",
                                    )),
                            )
                            .child(
                                div()
                                    .id("radio-fav-filter")
                                    .cursor_pointer()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_full()
                                    .bg(if self.radio_only_favorites {
                                        primary.opacity(0.24)
                                    } else {
                                        rgb(0xffffff).opacity(0.06)
                                    })
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .min_h(px(32.))
                                    .flex()
                                    .items_center()
                                    .text_color(if self.radio_only_favorites {
                                        core
                                    } else {
                                        text_muted
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::RadioToggleFavFilter, window, cx);
                                    }))
                                    .child(if self.radio_only_favorites {
                                        self.tr("仅看红心收藏", "Starred Only")
                                    } else {
                                        self.tr("全部频段", "All Stations")
                                    }),
                            ),
                    )
                    .child(list)
                    .child(
                        v_flex()
                            .gap_1p5()
                            .pt_2()
                            .border_t_1()
                            .border_color(rgb(0xffffff).opacity(0.08))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_muted)
                                    .child(self.tr(
                                        "深夜夜话 / 书摘回声主播音色",
                                        "Night Talk & Book Echo Voice",
                                    )),
                            )
                            .child(voice_row),
                    )
                    .into_any_element()
            }
            1 => {
                let searching = self.radio_search_rx.is_some();
                let mut tag_row = h_flex().gap_1p5().flex_wrap();
                for &(tag_id, label_zh, label_en) in GENRE_SEARCH_TAGS {
                    let label = if en { label_en } else { label_zh };
                    tag_row = tag_row.child(
                        div()
                            .id(SharedString::from(format!("radio-tag-{tag_id}")))
                            .cursor_pointer()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(primary.opacity(0.14))
                            .border_1()
                            .border_color(primary.opacity(0.32))
                            .hover(|s| s.bg(primary.opacity(0.24)))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .text_color(core)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::RadioSearchTag(tag_id), window, cx);
                            }))
                            .child(label),
                    );
                }

                let mut hits_list = v_flex().gap_1p5();
                for (idx, hit) in self.radio_search_results.iter().enumerate() {
                    hits_list = hits_list.child(
                        h_flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .p_2p5()
                            .rounded_xl()
                            .bg(rgb(0xffffff).opacity(0.04))
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.09))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(text_warm)
                                            .text_ellipsis()
                                            .child(hit.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(text_muted)
                                            .text_ellipsis()
                                            .child(format!(
                                                "{} · {} kbps · FM {:.1}",
                                                if hit.country.is_empty() {
                                                    self.tr("全球电台", "Global Stream")
                                                } else {
                                                    hit.country.as_str()
                                                },
                                                hit.bitrate,
                                                hit.suggested_mhz
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("rb-preview-{idx}")))
                                            .cursor_pointer()
                                            .px_2p5()
                                            .py_1()
                                            .rounded_lg()
                                            .bg(rgb(0xffffff).opacity(0.08))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .min_h(px(32.))
                                            .flex()
                                            .items_center()
                                            .text_color(text_warm)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.act(Action::RadioPreviewHit(idx), window, cx);
                                            }))
                                            .child(self.tr("试听", "Preview")),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("rb-add-{idx}")))
                                            .cursor_pointer()
                                            .min_h(px(32.))
                                            .flex()
                                            .items_center()
                                            .px_2p5()
                                            .py_1()
                                            .rounded_lg()
                                            .bg(primary.opacity(0.24))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(core)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.act(Action::RadioAddHit(idx), window, cx);
                                            }))
                                            .child(self.tr("加入刻度尺", "Pin to Dial")),
                                    ),
                            ),
                    );
                }

                v_flex()
                    .gap_3p5()
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_warm)
                                    .child(self.tr(
                                        "筛选内置原创治愈频段与已收藏电台",
                                        "Filter built-in soundscapes and saved custom streams",
                                    )),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div().flex_1().child(Input::new(&self.radio_search_input)),
                                    )
                                    .child(
                                        div()
                                            .id("radio-search-go")
                                            .cursor_pointer()
                                            .px_4()
                                            .py_2()
                                            .rounded_lg()
                                            .bg(primary)
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .min_h(px(32.))
                                            .flex()
                                            .items_center()
                                            .text_color(rgb(0x141010))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.act(Action::RadioSearchSubmit, window, cx);
                                            }))
                                            .child(if searching {
                                                self.tr("搜索中…", "Searching...")
                                            } else {
                                                self.tr("搜索", "Search")
                                            }),
                                    ),
                            )
                            .child(tag_row),
                    )
                    .when(!self.radio_search_results.is_empty(), |el| {
                        el.child(hits_list)
                    })
                    .child(
                        v_flex()
                            .gap_2()
                            .pt_3()
                            .border_t_1()
                            .border_color(rgb(0xffffff).opacity(0.08))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(text_warm)
                                    .child(self.tr(
                                        "手动添加自定义电台流（MP3 / Ogg URL）",
                                        "Add Custom Radio Stream (MP3 / Ogg URL)",
                                    )),
                            )
                            .child(self.render_labeled_field(
                                "radio-custom-name-label",
                                self.tr("电台名称", "Station Name"),
                                Input::new(&self.radio_custom_name_input).into_any_element(),
                            ))
                            .child(self.render_labeled_field(
                                "radio-custom-url-label",
                                self.tr("音频流地址 (MP3 / OGG URL)", "Stream URL"),
                                Input::new(&self.radio_custom_url_input).into_any_element(),
                            ))
                            .child(
                                h_flex().justify_end().child(
                                    div()
                                        .id("radio-add-custom-btn")
                                        .debug_selector(|| "radio-add-custom-btn".into())
                                        .cursor_pointer()
                                        .min_h(px(32.))
                                        .flex()
                                        .items_center()
                                        .px_4()
                                        .py_1p5()
                                        .rounded_lg()
                                        .bg(primary.opacity(0.26))
                                        .border_1()
                                        .border_color(primary.opacity(0.55))
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(core)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.act(Action::RadioAddCustomStream, window, cx);
                                        }))
                                        .child(self.tr("添加并收藏到刻度尺", "Add & Pin to Dial")),
                                ),
                            ),
                    )
                    .into_any_element()
            }
            _ => {
                let folder = self.store.state.radio.local_audio_folder.clone();
                let track_count = folder
                    .as_deref()
                    .map(|p| radio::scan_local_audio_files(std::path::Path::new(p)).len())
                    .unwrap_or(0);
                v_flex()
                    .gap_4()
                    .p_4()
                    .rounded_2xl()
                    .bg(rgb(0xffffff).opacity(0.04))
                    .border_1()
                    .border_color(rgb(0xffffff).opacity(0.09))
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(core)
                            .child(self.tr("FM 107.6 · 本地私藏磁带", "FM 107.6 · Local Audio Folder")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.65))
                            .text_color(text_muted)
                            .child(self.tr(
                                "选择一个存放 MP3、WAV 或 OGG 音乐与播客的本地文件夹，微光会自动将其变成你的专属离线深夜电台（仅保存本机路径，不复制原文件，也不会上传同步）。",
                                "Pick a local folder containing MP3, WAV, or OGG tracks. Glow turns it into an offline late-night tape deck using local paths only, without copying or uploading files.",
                            )),
                    )
                    .child(
                        div()
                            .p_3()
                            .rounded_xl()
                            .bg(rgb(0x000000).opacity(0.28))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(text_warm)
                            .child(match folder {
                                Some(path) => {
                                    if en {
                                        format!("Folder: {path}\n{track_count} audio tracks found")
                                    } else {
                                        format!("当前目录：{path}\n已发现 {track_count} 首音频")
                                    }
                                }
                                None => self
                                    .tr("尚未选择本地音频文件夹", "No local audio folder selected yet")
                                    .into(),
                            }),
                    )
                    .child(
                        h_flex().gap_2().child(
                            div()
                                .id("radio-pick-folder-btn")
                                .cursor_pointer()
                                .px_4()
                                .py_2()
                                .rounded_lg()
                                .bg(primary)
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .min_h(px(32.))
                                .flex()
                                .items_center()
                                .text_color(rgb(0x141010))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::RadioPickLocalFolder, window, cx);
                                }))
                                .child(self.tr("选择本地音频文件夹", "Choose Audio Folder")),
                        ),
                    )
                    .into_any_element()
            }
        };

        div()
            .id("radio-drawer-backdrop")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(rgb(0x05060a).opacity(0.72))
            .on_click(cx.listener(|this, _, window, cx| {
                this.act(Action::RadioCloseDrawer, window, cx);
            }))
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(
                v_flex()
                    .id("radio-drawer-card")
                    .w(px(660.))
                    .max_w_full()
                    .max_h_full()
                    .p_5()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(stage_bg_hex).opacity(0.98))
                    .border_1()
                    .border_color(primary.opacity(0.35))
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .when_some(self.modal_inline_error(), |el, err| el.child(err))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .text_color(core)
                                            .child(self.tr("探索深夜频段", "Explore stations")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(text_muted)
                                            .child(self.tr(
                                                "精选治愈流 · 在线免费电台搜索 · 本地私藏磁带",
                                                "Curated Synth · Station Filter · Local Audio Folder",
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .id("radio-drawer-close")
                                    .cursor_pointer()
                                    .size(px(32.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .bg(rgb(0xffffff).opacity(0.06))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::RadioCloseDrawer, window, cx);
                                    }))
                                    .child(
                                        Icon::new(IconName::X).size(px(14.)).text_color(text_muted),
                                    ),
                            ),
                    )
                    .child(tab_bar)
                    .child(
                        v_flex()
                            .id("radio-drawer-body-scroll")
                            .overflow_y_scroll()
                            .flex_1()
                            .min_h_0()
                            .pr_1()
                            .child(body),
                    ),
            )
            .into_any_element()
    }
}

fn local_clock_hm() -> String {
    time::OffsetDateTime::now_local()
        .ok()
        .and_then(|dt| {
            dt.format(&time::macros::format_description!("[hour]:[minute]"))
                .ok()
        })
        .unwrap_or_else(|| "23:00".into())
}
