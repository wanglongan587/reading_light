use super::*;

impl ReadingApp {
    pub(super) fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.fading_audio.retain(|(_, sink)| !sink.empty());
        if self
            .chime_audio
            .as_ref()
            .is_some_and(|(_, sink)| sink.empty())
        {
            self.chime_audio = None;
        }
        if let Some(result) = self.mood_rx.as_ref().map(|rx| rx.try_recv()) {
            match result {
                Ok(result) => {
                    self.mood_rx = None;
                    self.finish_mood(result, window, cx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.mood_rx = None;
                    self.error = Some("回复任务已中断，文字已保留，请重试。".into());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(result) = self.journal_entry_ai_rx.as_ref().map(|rx| rx.try_recv()) {
            match result {
                Ok((entry_id, req_gen, lock_epoch, res)) => {
                    self.journal_entry_ai_rx = None;
                    self.finish_journal_entry_ai(entry_id, req_gen, lock_epoch, res, cx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.journal_entry_ai_rx = None;
                    if let Some(pending) = self.journal_entry_ai_pending.take() {
                        self.journal_entry_ai_error = Some((
                            pending.entry_id,
                            self.tr(
                                "回复任务已中断，原条目与草稿未改动，可重试。",
                                "Reply interrupted. Your entry and draft are safe; you can retry.",
                            )
                            .to_owned(),
                        ));
                    }
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(result) = self.echo_ai_rx.as_ref().map(|rx| rx.try_recv()) {
            match result {
                Ok(result) => {
                    self.echo_ai_rx = None;
                    self.finish_ai_passage(result, cx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.echo_ai_rx = None;
                    self.error = Some(
                        self.tr(
                            "AI 共读任务已中断，可以稍后重试。",
                            "AI co-reading request was interrupted. Please try again.",
                        )
                        .into(),
                    );
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(started) = self.breathing_started {
            let elapsed = started.elapsed();
            let finished = elapsed >= Duration::from_secs(60);
            if finished {
                self.breathing_started = None;
                self.last_breathing_sec = None;
                // 只承诺「帮你把呼吸放慢」，不写节奏名、不做疗效宣称（R11 §S2）。
                let (ending_zh, ending_en) = mood_journal::breath_room_ending();
                self.set_notice(if self.locale().is_english() {
                    format!("1-minute breathing complete. {ending_en}")
                } else {
                    format!("已完成 1 分钟呼吸。{ending_zh}")
                });
                cx.notify();
            } else if self.page == Page::Journal
                && self.breathing_visible()
                && self.is_window_foreground_visible()
            {
                let sec = elapsed.as_secs() as u32;
                if self.last_breathing_sec != Some(sec) {
                    self.last_breathing_sec = Some(sec);
                    cx.notify();
                }
            }
        }
        if let Some(started) = self.focus_timer_started {
            let elapsed_secs = started.elapsed().as_secs();
            let total_secs = self.focus_timer_total_secs as u64;
            if elapsed_secs >= total_secs {
                self.focus_timer_started = None;
                self.last_focus_timer_sec = None;
                let mins = (self.focus_timer_total_secs / 60).max(1);
                let today = today_ymd();
                let total_today = self
                    .store
                    .add_reading_minutes(mins, &today)
                    .unwrap_or(self.store.state.reading_minutes_today);
                self.play_chime();
                self.set_notice(format!(
                    "静读计时已满 {mins} 分钟，今天共静心阅读 {total_today} 分钟。"
                ));
                if self.store.state.tts.sleep_with_timer {
                    if self.tts_status.active
                        && let Some(player) = &self.tts_player
                    {
                        player.stop();
                        player.set_volume(1.0);
                    }
                    if self.audio.is_some() {
                        self.stop_audio_smoothly();
                    }
                    self.set_notice(format!(
                        "静读计时已满 {mins} 分钟，声音已轻声渐弱淡出，晚安。"
                    ));
                }
                // The focus span is already logged; resume ordinary reading timing
                // if the reader is still open and visible.
                self.begin_reader_session();
                cx.notify();
            } else {
                if self.store.state.tts.sleep_with_timer {
                    let remaining = total_secs.saturating_sub(elapsed_secs);
                    if remaining <= 60 {
                        let fade = tts::sleep_fade_factor(remaining as u32);
                        if let Some(player) = &self.tts_player
                            && self.tts_status.active
                        {
                            player.set_volume(fade);
                        }
                        if let Some((_, sink, _)) = &self.audio {
                            let base = self.theme().volume.clamp(0.05, 1.0);
                            sink.set_volume((base * fade).clamp(0.02, 1.0));
                        }
                    }
                }
                let remaining_secs = total_secs.saturating_sub(elapsed_secs) as u32;
                let modal_visible = self.is_window_foreground_visible()
                    && matches!(self.active_modal, Some(ActiveModal::FocusTimer));
                if modal_visible && self.last_focus_timer_sec != Some(remaining_secs) {
                    self.last_focus_timer_sec = Some(remaining_secs);
                    cx.notify();
                }
            }
        }
        // 「读到本章末」睡眠定时：末 60 s 渐弱与静读计时走同一条公式；
        // 停播点是播放器在锚定章末的最后一段播完后停机（真实章界，不靠估值）。
        if let Some(mut sleep) = self.sleep_chapter_end {
            if self.tts_extra.chapter_end_stopped {
                self.finish_sleep_at_chapter_end(sleep, cx);
            } else if !self.tts_status.active {
                // 用户自己停了朗读或整本读完：定时随之结束，不重复收尾。
                self.clear_sleep_chapter_end(true);
                cx.notify();
            } else if self.tts_status.paused {
                sleep.observe(self.tts_status.segment_index, true, Instant::now());
                self.sleep_chapter_end = Some(sleep);
            } else if tts::chapter_passed(
                &self.tts_segments,
                self.tts_status.segment_index,
                sleep.anchor_chapter,
            ) {
                // 用户跳到锅定章之后：立即停播并走同一收尾链。
                if let Some(player) = &self.tts_player {
                    player.stop();
                }
                self.finish_sleep_at_chapter_end(sleep, cx);
            } else {
                let now = Instant::now();
                sleep.observe(self.tts_status.segment_index, false, now);
                self.sleep_chapter_end = Some(sleep);
                let remaining =
                    sleep.remaining_secs(&self.tts_segments, self.store.state.tts.rate, now);
                if remaining <= tts::SLEEP_FADE_SECS {
                    let fade = tts::sleep_fade_factor(remaining);
                    if let Some(player) = &self.tts_player {
                        player.set_volume(fade);
                    }
                    if let Some((_, sink, _)) = &self.audio {
                        let base = self.theme().volume.clamp(0.05, 1.0);
                        sink.set_volume((base * fade).clamp(0.02, 1.0));
                    }
                }
            }
        }
        if self.notice.is_some()
            && self
                .notice_set_at
                .is_some_and(|t| t.elapsed() >= Duration::from_millis(3500))
        {
            self.notice = None;
            self.notice_set_at = None;
            cx.notify();
        }
        self.tick_features(window, cx);
        self.tick_radio(window, cx);
        self.pump_prewarm(cx);
        let messages = self
            .rx
            .as_ref()
            .map(|rx| rx.try_iter().take(64).collect::<Vec<_>>())
            .unwrap_or_default();
        let changed = !messages.is_empty();
        for message in messages {
            if let Ok(envelope) = glow_core::bridge::parse_event(&message, &self.session) {
                if envelope.request_id <= self.last_event {
                    continue;
                }
                self.last_event = envelope.request_id;
                match envelope.event {
                    BridgeEvent::Palette {} => {
                        self.act(Action::TogglePalette, window, cx);
                        continue;
                    }
                    BridgeEvent::Escape {} => {
                        self.handle_escape(window, cx);
                        continue;
                    }
                    BridgeEvent::ZenAction { action } => {
                        if self.page == Page::Reader {
                            if action == ZenAction::Search {
                                self.act(Action::Search, window, cx);
                            } else if self.focus_mode {
                                match action {
                                    ZenAction::ExitFocus => self.act(Action::ExitFocus, window, cx),
                                    ZenAction::Toc => self.act(Action::Toc, window, cx),
                                    ZenAction::Typography => {
                                        self.act(Action::Typography, window, cx)
                                    }
                                    ZenAction::Search => self.act(Action::Search, window, cx),
                                    ZenAction::Prev => self.act(Action::Prev, window, cx),
                                    ZenAction::Next => self.act(Action::Next, window, cx),
                                }
                            }
                        }
                        continue;
                    }
                    event => {
                        let open_note = matches!(
                            event,
                            BridgeEvent::Highlight {
                                open_note: true,
                                ..
                            }
                        );
                        let is_new_echo = matches!(event, BridgeEvent::Echo { .. });
                        let prev_echo_cfi = self.echo_cfi.clone();
                        self.event(event, cx);
                        if is_new_echo
                            && self.highlight_note_target.is_none()
                            && self.echo_cfi != prev_echo_cfi
                        {
                            self.highlight_note_input
                                .update(cx, |s, cx| s.set_value("", window, cx));
                        }
                        if open_note
                            && self.error.is_none()
                            && let Some(target_id) = self.highlight_note_target.clone()
                        {
                            let existing = self
                                .store
                                .state
                                .books
                                .iter()
                                .find(|b| Some(&b.id) == self.active_book.as_ref())
                                .and_then(|b| b.highlights.iter().find(|h| h.id == target_id))
                                .and_then(|h| h.note.clone())
                                .unwrap_or_default();
                            self.highlight_note_input
                                .update(cx, |s, cx| s.set_value(existing, window, cx));
                            let focus = self.highlight_note_input.read(cx).focus_handle(cx).clone();
                            window.focus(&focus, cx);
                        }
                    }
                }
            }
        }
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(800) {
            self.save();
        }
        self.recover_stalled_reader(window, cx);
        #[cfg(feature = "smoke-test")]
        if self.smoke {
            self.smoke_tick(window, cx);
        }
        self.schedule_next_deadline_wakeup(window, cx);
        if changed {
            cx.notify();
        }
    }
    /// 取消「读到本章末」定时（不写时长、不弹声）：通知播放器清除锚定章，并交还音量。
    pub(super) fn clear_sleep_chapter_end(&mut self, restore_volume: bool) {
        self.sleep_chapter_end = None;
        if let Some(player) = &self.tts_player {
            player.stop_at_chapter_end(None);
            if restore_volume {
                player.set_volume(1.0);
            }
        }
    }

    /// 「读到本章末」到点收尾：与静读计时完成走同一条链路（恢复音量、淡出声景、记下时长、善后提示）。
    fn finish_sleep_at_chapter_end(&mut self, sleep: tts::ChapterEndSleep, cx: &mut Context<Self>) {
        self.sleep_chapter_end = None;
        if let Some(player) = &self.tts_player {
            player.set_volume(1.0);
        }
        self.stop_audio_smoothly();
        let elapsed_mins = (sleep.started.elapsed().as_secs() / 60) as u32;
        if elapsed_mins > 0 {
            let today = today_ymd();
            let _ = self.store.add_reading_minutes(elapsed_mins, &today);
        }
        self.set_notice(if self.locale().is_english() {
            "Reached the end of the chapter. Playback faded out; good night."
        } else {
            "已读到本章末，声音已轻声淡出，晚安。"
        });
        self.begin_reader_session();
        cx.notify();
    }

    pub(super) fn recover_stalled_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let stalled = self
            .reader_load_started
            .is_some_and(|started| started.elapsed() > Duration::from_secs(20));
        if self.page != Page::Reader
            || self.opened
            || self.busy
            || self.active_modal.is_some()
            || !stalled
        {
            return;
        }
        self.reader_load_started = None;
        if self.reader_retry_used {
            self.error =
                Some("这本书的书页加载超时。请检查 EPUB 是否完整，或返回书架后重新打开。".into());
            cx.notify();
            return;
        }
        let Some(book_id) = self.active_book.clone() else {
            return;
        };
        self.error = None;
        self.notice = Some("书页连接较慢，正在重新打开一次…".into());
        self.pending_locate_pulse = None;
        match self.open(&book_id, window, cx) {
            Ok(()) => {
                self.reader_retry_used = true;
                cx.notify();
            }
            Err(error) => {
                self.reader_load_started = None;
                self.error = Some(format!("重新打开书页失败：{error}"));
                cx.notify();
            }
        }
    }
    pub(super) fn bridge_highlight(highlight: &glow_core::Highlight) -> BridgeHighlight {
        BridgeHighlight {
            id: highlight.id.clone(),
            cfi: highlight.cfi.clone(),
            text: Some(highlight.text.clone()),
            color: highlight.color.clone(),
        }
    }
    pub(super) fn event(&mut self, event: BridgeEvent, cx: &mut Context<Self>) {
        match event {
            BridgeEvent::Ready {} => {
                self.reader_load_started = Some(Instant::now());
                self.record_perf_open("reader_ready", self.active_book.as_deref());
                let now_utc = self.app_utc_now();
                if let Some(book) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                {
                    let checked_key = format!("__reunion_checked:{}", book.id);
                    if !self.spoilers.contains(&checked_key) {
                        self.spoilers
                            .retain(|flag| !flag.starts_with("__reunion_eligible:"));
                        self.spoilers.insert(checked_key);
                        if Self::book_away_over_72h_at(book, now_utc) {
                            self.spoilers
                                .insert(format!("__reunion_eligible:{}", book.id));
                        }
                    }
                }
                let (cfi, highlights) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .map(|book| {
                        (
                            book.location.as_ref().map(|location| location.cfi.clone()),
                            book.highlights
                                .iter()
                                .map(Self::bridge_highlight)
                                .collect::<Vec<_>>(),
                        )
                    })
                    .unwrap_or_default();
                let theme = self.bridge_theme();
                let mode = ReaderMode::from_state_str(&self.store.state.mode);
                self.last_sent_reader_config = Some((theme.clone(), mode));
                self.send(
                    BridgeCommand::Open {
                        url: format!("{}/book.epub", platform::origin()),
                        cfi,
                        highlights: Some(highlights),
                        theme,
                        mode: Some(mode),
                    },
                    cx,
                );
            }
            BridgeEvent::Opened {} => {
                self.error = None;
                self.opened = true;
                self.reader_load_started = None;
                self.reader_retry_used = false;
                self.record_perf_open("opened", self.active_book.as_deref());
                self.begin_reader_session();
                self.flush_pending_locate_pulse(cx);
                let current = (
                    self.bridge_theme(),
                    ReaderMode::from_state_str(&self.store.state.mode),
                );
                if self.last_sent_reader_config.as_ref() != Some(&current) {
                    self.configure(cx);
                }
            }
            BridgeEvent::Toc { entries } => self.toc = entries,
            BridgeEvent::Location {
                cfi,
                chapter,
                progress,
            } => {
                // Reject empty or syntactically invalid CFIs so missing/corrupted locations
                // never corrupt persisted reading progress or satisfy sync readiness (P0-14 / P1-12).
                if !glow_core::model::valid_cfi(&cfi) {
                    return;
                }
                let active_id = self.active_book.clone();
                // Full spine and DOM verification is only relevant to the 100% gate.
                let verified_in_last_chapter = progress.is_some_and(|p| p >= 0.9999)
                    && active_id.as_deref().is_some_and(|book_id| {
                        let epub_path = self
                            .store
                            .root
                            .join("books")
                            .join(book_id)
                            .join("book.epub");
                        fs::read(epub_path).ok().is_some_and(|bytes| {
                            glow_core::book_context::is_cfi_in_last_readable_chapter(&bytes, &cfi)
                        })
                    });
                let mut reached_verified_end = false;
                let updated_book_id = if let Some(book) = self
                    .store
                    .state
                    .books
                    .iter_mut()
                    .find(|b| Some(&b.id) == active_id.as_ref())
                {
                    self.reader_cfi = Some(cfi.clone());
                    book.location = Some(Location {
                        book_id: book.id.clone(),
                        cfi,
                    });
                    if let Some(raw_progress) = progress {
                        let clamped = raw_progress.clamp(0.0, 1.0);
                        if clamped >= 0.9999 && verified_in_last_chapter {
                            book.progress = Some(1.0);
                            reached_verified_end = true;
                        } else {
                            // Never let rounding or non-last-chapter progress reach 100% (D237)
                            book.progress = Some(clamped.min(0.99));
                        }
                    }
                    if !chapter.is_empty() {
                        book.chapter = Some(chapter);
                    }
                    book.updated_at = Some(glow_core::model::now());
                    self.dirty = true;
                    Some(book.id.clone())
                } else {
                    None
                };
                if let Some(book_id) = updated_book_id {
                    self.session_location_confirmed = true;
                    if progress.is_some() {
                        self.session_end_reached_book =
                            reached_verified_end.then(|| book_id.clone());
                    }
                    #[cfg(feature = "smoke-test")]
                    {
                        self.smoke_location_seq = self.smoke_location_seq.wrapping_add(1);
                    }
                    self.invalidate_stale_spoiler_state_for_book(&book_id, cx);
                }
            }
            BridgeEvent::Echo { text, cfi } => {
                let result = echo::passage_echo(&text);
                self.echo_input = text;
                self.echo_cfi = cfi;
                self.echo = Some(result);
                self.echo_saved = false;
                self.echo_selection_gen = self.echo_selection_gen.wrapping_add(1);
                self.echo_ai_req_gen = self.echo_ai_req_gen.wrapping_add(1);
                self.echo_ai_preview = None;
                self.echo_ai_rx = None;
                self.highlight_note_target = None;
                self.pending_echo_note_save = None;
                let sel_gen = self.echo_selection_gen;
                let lock_epoch = self.journal_lock_epoch;
                self.refresh_echo_memories(sel_gen, lock_epoch);
                self.drawer = "echo".into();
                self.drawer_opened_at = Instant::now();
                self.spoilers
                    .retain(|flag| flag.starts_with("__reunion_") || flag == "__reader_tools_open");
            }
            BridgeEvent::Footnote { text, cfi } => {
                let term = text.trim().to_owned();
                self.footnote_dict = dictionary::lookup(&term);
                self.footnote_term = term;
                self.footnote_cfi = cfi.unwrap_or_default();
                self.footnote_selection_gen = self.footnote_selection_gen.wrapping_add(1);
                self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
                self.footnote_ai_preview = None;
                self.spoilers.remove("__footnote_ai_preview");
                self.footnote_ai_reply = None;
                self.footnote_ai_rx = None;
                self.drawer = "footnote".into();
            }
            BridgeEvent::Highlight {
                text,
                cfi,
                color,
                open_note,
            } => {
                let Some(book_id) = self.active_book.clone() else {
                    return;
                };
                let previous = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .and_then(|b| b.highlights.iter().find(|h| h.cfi == cfi))
                    .cloned();
                let color = color.filter(|c| !c.is_empty());
                match self
                    .store
                    .add_highlight_styled(&book_id, text, cfi.clone(), color, None)
                {
                    Ok((highlight, _inserted)) => {
                        self.error = None;
                        self.send(
                            BridgeCommand::Highlight {
                                highlight: Self::bridge_highlight(&highlight),
                            },
                            cx,
                        );
                        if open_note {
                            self.drawer = "highlights".into();
                            self.highlight_note_target = Some(highlight.id);
                        }
                    }
                    Err(e) => {
                        self.error = Some(e.to_string());
                        // Roll back any optimistic highlight rendered by the WebView
                        if let Some(prev) = previous {
                            self.send(
                                BridgeCommand::Highlight {
                                    highlight: Self::bridge_highlight(&prev),
                                },
                                cx,
                            );
                        } else if !cfi.is_empty() {
                            self.send(BridgeCommand::Unhighlight { cfi }, cx);
                        }
                    }
                }
            }
            BridgeEvent::Copy { text, cfi: _ } => {
                let en = self.locale().is_english();
                let title = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .map(|b| b.title.as_str())
                    .unwrap_or_else(|| self.tr("微光藏书", "Glow Book"));
                let excerpt = copy_excerpt_payload(&text, title, en);
                cx.write_to_clipboard(ClipboardItem::new_string(excerpt));
                self.notice = Some(
                    self.tr(
                        "已复制带书名出处的摘录到剪贴板。",
                        "Copied excerpt with book attribution.",
                    )
                    .into(),
                );
            }
            BridgeEvent::Edge { text } => {
                if self.page == Page::Reader {
                    if self.focus_mode {
                        match text {
                            EdgePosition::Top => {
                                self.zen_reveal_top = true;
                                self.zen_reveal_bottom = false;
                                self.zen_revealed_at = Some(Instant::now());
                            }
                            EdgePosition::Bottom => {
                                self.zen_reveal_bottom = true;
                                self.zen_reveal_top = false;
                                self.zen_revealed_at = Some(Instant::now());
                            }
                            EdgePosition::None => {
                                if self
                                    .zen_revealed_at
                                    .is_none_or(|t| t.elapsed() >= Duration::from_millis(320))
                                {
                                    self.zen_reveal_top = false;
                                    self.zen_reveal_bottom = false;
                                }
                            }
                        }
                    } else {
                        match text {
                            EdgePosition::Top => {
                                self.zen_reveal_top = true;
                                self.zen_revealed_at = Some(Instant::now());
                            }
                            EdgePosition::None | EdgePosition::Bottom => {
                                if self
                                    .zen_revealed_at
                                    .is_none_or(|t| t.elapsed() >= Duration::from_millis(320))
                                {
                                    self.zen_reveal_top = false;
                                }
                            }
                        }
                    }
                }
            }
            BridgeEvent::Search {
                text,
                results,
                search_id,
                cancelled,
            } => {
                if search_id.is_some_and(|id| id != self.active_search_id) {
                    return;
                }
                self.searching = false;
                if !cancelled {
                    self.search_results = results;
                    self.search_query = text.unwrap_or_default();
                }
            }
            BridgeEvent::Escape {} => {
                if self.is_theme_editor_open() {
                    if !self.theme_editor_confirm_discard && self.theme_draft_is_dirty(cx) {
                        self.theme_editor_confirm_discard = true;
                    } else {
                        self.draft = None;
                        self.preview = None;
                        self.theme_draft_baseline = None;
                        self.theme_editor_confirm_discard = false;
                        self.active_modal = None;
                        self.modal_error = None;
                        self.install_native_theme(cx);
                        self.configure(cx);
                    }
                } else if self.active_modal.is_some() {
                    if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
                        self.completion_letter_rx = None;
                    }
                    self.active_modal = None;
                    self.modal_error = None;
                } else if self.highlight_note_target.is_some() {
                    self.highlight_note_target = None;
                } else if self.drawer == "echo" && self.spoilers.remove("__echo_ai_preview") {
                    self.echo_ai_preview = None;
                } else if self.drawer == "footnote" && self.spoilers.remove("__footnote_ai_preview")
                {
                    self.footnote_ai_preview = None;
                } else if !self.drawer.is_empty() {
                    self.drawer.clear();
                    self.echo_ai_preview = None;
                    self.footnote_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                    self.spoilers.remove("__echo_footnote_open");
                    self.spoilers.remove("__footnote_ai_preview");
                } else if self.page == Page::Reader
                    && (self.spoilers.remove("__reader_tools_open") || self.zen_reveal_top)
                {
                    self.zen_reveal_top = false;
                } else if self.page == Page::Reader && self.reader_sidebar_open {
                    self.reader_sidebar_open = false;
                } else {
                    self.focus_mode = false;
                    self.zen_reveal_top = false;
                    self.zen_reveal_bottom = false;
                }
            }
            BridgeEvent::Error { text } => {
                #[cfg(feature = "smoke-test")]
                if self.smoke {
                    // Keep the raw WebView error and the smoke step that
                    // observed it for the failure diagnostics dump (#15).
                    self.smoke_last_reader_error = Some((self.smoke_step, text.clone()));
                }
                self.error = Some(text);
                self.opened = false;
                self.reader_load_started = None;
            }
            BridgeEvent::Selection { text, cfi } => {
                if text.trim() != self.echo_input.trim() || cfi != self.echo_cfi {
                    self.echo_selection_gen = self.echo_selection_gen.wrapping_add(1);
                    self.echo_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                }
            }
            BridgeEvent::Palette {} | BridgeEvent::ZenAction { .. } => {}
            // 「正在读」条控件：只入队，分发在 features.rs::tick_features（那边有 window）。
            BridgeEvent::TtsControl { action } => self.tts_pending_control = Some(action),
        }
    }
    fn theme_draft_is_dirty(&self, cx: &App) -> bool {
        let Some(baseline) = &self.theme_draft_baseline else {
            return false;
        };
        let Ok(current) = self.read_fields(cx) else {
            return true;
        };
        baseline.name != current.name
            || baseline.background != current.background
            || baseline.paper != current.paper
            || baseline.text != current.text
            || baseline.muted != current.muted
            || baseline.accent != current.accent
            || baseline.font != current.font
            || baseline.font_size != current.font_size
            || (baseline.line_height - current.line_height).abs() > 0.001
            || baseline.width != current.width
            || (baseline.overlay - current.overlay).abs() > 0.001
            || (baseline.volume - current.volume).abs() > 0.001
            || baseline.reduced_motion != current.reduced_motion
    }
    fn clears_prior_error(action: &Action) -> bool {
        !matches!(
            action,
            Action::Page(_)
                | Action::SettingsTab(_)
                | Action::OpenSettingsTab(_)
                | Action::OpenBreathingRoom
                | Action::ShelfFilter(_)
                | Action::ShelfTab(_)
                | Action::ShelfMoodPick(_)
                | Action::CatalogCategory(_)
                | Action::JournalFilter(_)
                | Action::NextRediscovery
                | Action::TogglePalette
                | Action::ClosePalette
                | Action::ToggleShortcuts
                | Action::CloseShortcuts
                | Action::ToggleSidebar
                | Action::AmbientPopoverTab(_)
                | Action::OpenBookMenu(_)
                | Action::CloseBookMenu
                | Action::OpenJournalEntry(_)
                | Action::ReturnFromJournalEntry
                | Action::RetryEchoMemoryLookup
                | Action::OpenJournalEntryAiPreview(_)
                | Action::CloseJournalEntryAiPreview
                | Action::CancelJournalEntryAiReply
                | Action::ClearHighlightNote(_)
                | Action::ToggleMixer
                | Action::CloseMixer
                | Action::ToggleTimerPicker
                | Action::CloseTimerPicker
                | Action::RadioToggleDrawer
                | Action::RadioCloseDrawer
                | Action::RadioDrawerTab(_)
                | Action::RadioToggleFavFilter
                | Action::CompanionTab(_)
                | Action::SelectCharacter(_)
                | Action::ToggleReaderTools
                | Action::Toc
                | Action::Bookmarks
                | Action::Highlights
                | Action::Typography
                | Action::Focus
                | Action::ExitFocus
                | Action::DismissReunion
                | Action::CloseEcho
                | Action::CloseFootnote
                | Action::CloseQuoteCard
                | Action::CloseCompletionModal
                | Action::Cancel
                | Action::CancelBookMeta
                | Action::CancelHighlightNote
                | Action::RequestCloseThemeEditor
                | Action::KeepEditingTheme
                | Action::CancelTheme
                | Action::CancelImportThemePackage
                | Action::DismissNotice
        )
    }

    pub(super) fn act(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let prev_notice = self.notice.clone();
        if Self::clears_prior_error(&action) {
            self.error = None;
            self.modal_error = None;
        }
        if !matches!(action, Action::DismissError) {
            self.notice = None;
            self.notice_set_at = None;
        }
        match self.perform(action, window, cx) {
            Ok(()) => {
                if self.notice.is_some()
                    && (self.notice != prev_notice || self.notice_set_at.is_none())
                {
                    self.notice_set_at = Some(Instant::now());
                }
                if self.radio_webview_ready {
                    self.sync_radio_state_if_changed(cx);
                }
            }
            Err(e) => {
                let msg = e.to_string();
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
            }
        }
        self.schedule_next_deadline_wakeup(window, cx);
        cx.notify();
    }
    pub(super) fn perform(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        match action {
            Action::Page(page) => {
                if page == Page::Reader && self.active_book.is_none() {
                    let target = self
                        .store
                        .state
                        .last_book
                        .clone()
                        .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
                        .or_else(|| self.store.state.books.first().map(|b| b.id.clone()));
                    if let Some(book_id) = target {
                        self.pending_locate_pulse = None;
                        self.open(&book_id, window, cx)?;
                        return Ok(());
                    }
                    self.page = Page::Shelf;
                    self.shelf_discover_open = true;
                    self.shelf_tab = ShelfTab::Catalog;
                    self.notice = Some(
                        self.tr(
                            "书架上还没有书，从微光公版馆挑一本翻开吧。",
                            "Your library is empty. Pick a book from the Public Library to start.",
                        )
                        .into(),
                    );
                    return Ok(());
                }
                if self.page == Page::Reader && page != Page::Reader {
                    self.flush_reader_session();
                }
                let was_previewing = self.preview.is_some();
                let leaving_radio = self.page == Page::Radio && page != Page::Radio;
                let entering_radio = page == Page::Radio && self.page != Page::Radio;
                let changed_page = self.page != page;
                if changed_page {
                    self.pending_page_report = Some(page.clone());
                    self.record_perf_page("request", &page);
                }
                if entering_radio {
                    self.save_radio_return_point(window, cx);
                } else if leaving_radio {
                    self.radio_return_point = None;
                }
                self.page = page.clone();
                if page == Page::Reader {
                    self.reader_sidebar_open = false;
                    self.begin_reader_session();
                }
                if page == Page::Themes {
                    self.ensure_gallery_images_loaded(cx);
                }
                if !self.pending_journal_deletes.is_empty() {
                    self.schedule_next_undo_wakeup(window, cx);
                }
                if leaving_radio {
                    self.park_radio_webview(cx);
                    self.radio_webview_was_visible = false;
                    if self.radio_webview_ready {
                        self.record_perf_radio_webview("set_active_false");
                        self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
                    }
                }
                self.preview = None;
                self.draft = None;
                self.theme_draft_baseline = None;
                self.theme_editor_confirm_discard = false;
                if matches!(
                    self.active_modal,
                    Some(ActiveModal::BookMenu(_) | ActiveModal::ThemeEditor)
                ) {
                    self.close_modal(window, cx);
                }
                if changed_page {
                    self.page_transition_at = Instant::now();
                }
                self.radio_dial_dragging = false;
                self.radio_drag_mhz = None;
                self.radio_vol_dragging = false;
                if was_previewing {
                    self.install_native_theme(cx);
                    if self.opened {
                        self.configure(cx);
                    }
                }
                if page == Page::Radio {
                    if entering_radio {
                        self.radio_hide_sidebar = true;
                    }
                    self.ensure_radio_webview(window, cx);
                    self.radio_dial_display_mhz =
                        if self.radio_status.playing && self.radio_status.frequency_mhz > 0.0 {
                            self.radio_status.frequency_mhz
                        } else {
                            self.current_radio_station().frequency_mhz
                        };
                    self.radio_last_motion_at = Instant::now();
                    if self.is_window_foreground_visible()
                        && !self.is_radio_webview_ready_visible()
                        && !self.radio_frozen
                        && ((self.radio_status.playing && !self.radio_status.paused)
                            || self.store.state.radio.lamp_mode == "breathe_478")
                    {
                        self.schedule_motion_frame(window, cx);
                    }
                    self.ensure_radio_telemetry_loop(window, cx);
                }
                if self.dirty {
                    self.save();
                }
            }
            Action::Import => {
                self.hide(cx);
                self.busy = true;
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "选择要带回家的书或文档",
                        "Select books or documents to import",
                    ))
                    .add_filter(
                        self.tr(
                            "支持格式 (EPUB / PDF / MD / DOCX / HTML / TXT)",
                            "Supported formats (EPUB / PDF / MD / DOCX / HTML / TXT)",
                        ),
                        &[
                            "epub", "pdf", "md", "markdown", "docx", "html", "htm", "txt",
                        ],
                    );
                cx.spawn_in(window, async move |this, cx| {
                    let files = dialog.pick_files().await;
                    let _ = this.update(cx, |this, cx| {
                        if let Some(files) = files {
                            this.begin_import(
                                files.into_iter().map(|f| f.path().to_owned()).collect(),
                                cx,
                            );
                        } else {
                            this.busy = false;
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            Action::Open(id) => {
                if self.webview.is_some()
                    && self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| b.id == id)
                        .is_some_and(|book| self.can_resume_reader(book))
                {
                    self.reset_reader_tools(window, cx);
                    self.perform(Action::Page(Page::Reader), window, cx)?;
                    if self.last_sent_reader_config.as_ref()
                        != Some(&(
                            self.bridge_theme(),
                            ReaderMode::from_state_str(&self.store.state.mode),
                        ))
                    {
                        self.configure(cx);
                    }
                } else {
                    self.pending_locate_pulse = None;
                    self.open(&id, window, cx)?;
                }
            }
            Action::OpenAt(target) => {
                let (id, cfi) = *target;
                // 重逢明信片跳转：先记住卡片摘录，书页就绪后补发一次带 pulse 的 locate。
                self.pending_locate_pulse = self.postcard_pulse_for(&id, &cfi);
                if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == id) {
                    book.location = Some(Location {
                        book_id: id.clone(),
                        cfi,
                    });
                }
                if let Err(error) = self.open(&id, window, cx) {
                    self.pending_locate_pulse = None;
                    return Err(error);
                }
                // 预热会话已经就绪时不会再有 Opened 事件，这里直接补发。
                if self.opened {
                    self.flush_pending_locate_pulse(cx);
                }
            }
            Action::Remove(id) => {
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::RemoveBook(id)),
                    window,
                    cx,
                );
            }
            Action::ConfirmDestructive => {
                let pending = match &self.active_modal {
                    Some(ActiveModal::Confirm(action)) => Some(action.clone()),
                    _ => None,
                };
                if let Some(confirm) = pending {
                    match confirm {
                        ConfirmAction::RemoveBook(id) => {
                            self.store.remove_book(&id)?;
                            if self.active_book.as_deref() == Some(id.as_str()) {
                                self.hide(cx);
                                self.webview = None;
                                self.active_book = None;
                            }
                            self.set_notice(
                                self.tr("已将该书移出书架。", "Book removed from library."),
                            );
                        }
                        ConfirmAction::ClearJournal | ConfirmAction::DeleteJournalEntry(_) => {
                            self.confirm_journal_delete_action(&confirm, window, cx)?;
                        }
                        ConfirmAction::DeleteHighlight {
                            book_id,
                            highlight_id,
                            ..
                        } => {
                            if self.highlight_note_target.as_deref() == Some(highlight_id.as_str())
                            {
                                self.highlight_note_target = None;
                            }
                            if self
                                .pending_echo_note_save
                                .as_ref()
                                .and_then(|p| p.step1_highlight_id.as_deref())
                                == Some(highlight_id.as_str())
                            {
                                self.pending_echo_note_save = None;
                            }
                            if let Some(highlight) =
                                self.store.remove_highlight(&book_id, &highlight_id)?
                            {
                                self.send(BridgeCommand::Unhighlight { cfi: highlight.cfi }, cx);
                                self.set_notice(self.tr(
                                    "已删除这条划线，书页内容不受影响。",
                                    "Highlight deleted. Book text is unchanged.",
                                ));
                            }
                        }
                        ConfirmAction::DeleteCustomTheme(id) => {
                            let deleted = self.store.delete_custom_theme(&id)?;
                            if deleted {
                                if self.draft.as_ref().is_some_and(|d| d.id == id) {
                                    self.draft = None;
                                }
                                if self.preview.as_ref().is_some_and(|p| p.id == id) {
                                    self.preview = None;
                                }
                                self.stop_audio_smoothly();
                                self.install_native_theme(cx);
                                self.configure(cx);
                                self.set_notice(self.tr(
                                    "已删除该自定义主题，并清理本地素材。",
                                    "Custom theme deleted and local assets cleaned up.",
                                ));
                            }
                        }
                        ConfirmAction::RemoveCustomRadioStation(id) => {
                            self.store
                                .state
                                .radio
                                .custom_stations
                                .retain(|s| s.id != id);
                            self.store.state.radio.favorites.retain(|f| f != &id);
                            if self.store.state.radio.current_station_id == id {
                                self.store.state.radio.current_station_id =
                                    "glow-night-talk".into();
                            }
                            self.save();
                            if self.radio_webview_ready {
                                self.send_radio_stations(cx);
                            }
                            self.set_notice(
                                self.tr("已移除该自定义电台。", "Custom station removed."),
                            );
                        }
                    }
                    self.close_modal(window, cx);
                }
            }
            Action::Cancel => self.close_modal(window, cx),
            Action::DismissNotice => {
                self.notice = None;
                self.notice_set_at = None;
            }
            Action::DismissError => {
                self.error = None;
                self.modal_error = None;
            }
            Action::ResetShelfFilter => {
                self.shelf_filter = ShelfFilter::All;
                self.shelf_search_open = false;
                self.shelf_search
                    .update(cx, |s, cx| s.set_value("", window, cx));
            }
            Action::CopySyncPassphrase => {
                let value = self
                    .sync_passphrase_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_owned();
                anyhow::ensure!(
                    !value.is_empty(),
                    self.tr("尚未设置同步密钥", "No sync passphrase set yet")
                );
                cx.write_to_clipboard(ClipboardItem::new_string(value));
                self.set_notice(self.tr(
                    "已复制恢复密钥到剪贴板，请妥善保存。",
                    "Recovery passphrase copied to clipboard.",
                ));
            }
            Action::Mode => {
                self.store.state.mode = if self.store.state.mode == "scrolled" {
                    "paginated"
                } else {
                    "scrolled"
                }
                .into();
                self.configure(cx);
                self.save();
            }
            Action::Prev => {
                // 找书标签条持有焦点时，← 是 tablist roving（激活并移焦），不是翻页。
                // 只有标签条真的画出来了才算（否则阅读页的 ← 翻页会被旧焦点句柄抢走）。
                let tabs_rendered = self.page == Page::Shelf
                    && (self.shelf_discover_open || self.shelf_tab != ShelfTab::Library);
                if tabs_rendered && let Some(idx) = self.focused_study_tab_index(window) {
                    let next = self.study_tab_step(idx, false);
                    self.perform(Action::ShelfTab(ShelfTab::ALL[next]), window, cx)?;
                    if let Some(handle) = self.study_tab_focus_handle(next) {
                        window.focus(&handle, cx);
                    }
                    cx.notify();
                    return Ok(());
                }
                if self.page == Page::Reader && self.active_modal.is_none() {
                    self.send(BridgeCommand::Prev {}, cx);
                }
            }
            Action::Next => {
                let tabs_rendered = self.page == Page::Shelf
                    && (self.shelf_discover_open || self.shelf_tab != ShelfTab::Library);
                if tabs_rendered && let Some(idx) = self.focused_study_tab_index(window) {
                    let next = self.study_tab_step(idx, true);
                    self.perform(Action::ShelfTab(ShelfTab::ALL[next]), window, cx)?;
                    if let Some(handle) = self.study_tab_focus_handle(next) {
                        window.focus(&handle, cx);
                    }
                    cx.notify();
                    return Ok(());
                }
                if self.page == Page::Reader && self.active_modal.is_none() {
                    self.send(BridgeCommand::Next {}, cx);
                }
            }
            Action::Focus => {
                self.focus_mode = !self.focus_mode;
                if self.focus_mode {
                    // Focus mode is prose + one progress cue only. Use the same
                    // cleanup as CloseEcho (drawers, echo slips, search, pending AI
                    // previews) and hide the reader sidebar so the next Esc leaves
                    // focus in one step.
                    self.reader_sidebar_open = false;
                    self.perform(Action::CloseEcho, window, cx)?;
                }
                self.zen_reveal_top = false;
                self.zen_reveal_bottom = false;
                self.zen_revealed_at = None;
                if self.opened {
                    self.configure(cx);
                }
            }
            Action::ExitFocus => {
                if self.focus_mode {
                    self.focus_mode = false;
                    self.zen_reveal_top = false;
                    self.zen_reveal_bottom = false;
                    self.zen_revealed_at = None;
                    if self.opened {
                        self.configure(cx);
                    }
                }
            }
            Action::Toc => {
                self.drawer = if self.drawer == "toc" { "" } else { "toc" }.into();
                if !self.drawer.is_empty() {
                    self.drawer_opened_at = Instant::now();
                }
            }
            Action::Search => {
                if self.active_modal.is_some() {
                    return Ok(());
                }
                match self.page {
                    Page::Shelf => {
                        self.shelf_tab = ShelfTab::Library;
                        self.shelf_search_open = true;
                        let focus = self.shelf_search.read(cx).focus_handle(cx).clone();
                        window.focus(&focus, cx);
                    }
                    Page::Journal => {
                        if self.store.state.journal_locked {
                            self.set_notice(self.tr(
                                "手账私密遮罩已开启，请先解锁手账再检索。",
                                "Journal privacy lock is active. Unlock journal before searching.",
                            ));
                        } else {
                            self.journal_search_open = true;
                            let focus = self.journal_search.read(cx).focus_handle(cx).clone();
                            window.focus(&focus, cx);
                        }
                    }
                    Page::Reader => {
                        if self.drawer == "search" {
                            self.drawer.clear();
                            if self.searching {
                                self.searching = false;
                                self.active_search_id = self.active_search_id.wrapping_add(1);
                                self.send(
                                    BridgeCommand::Search {
                                        query: String::new(),
                                        search_id: None,
                                    },
                                    cx,
                                );
                            }
                        } else {
                            self.drawer = "search".into();
                            self.drawer_opened_at = Instant::now();
                            let focus = self.search_input.read(cx).focus_handle(cx).clone();
                            window.focus(&focus, cx);
                        }
                    }
                    _ => {}
                }
            }
            Action::SubmitSearch => {
                anyhow::ensure!(
                    self.opened,
                    "{}",
                    self.tr(
                        "书页还在整理，请稍后再搜索",
                        "Pages are still loading, please try again shortly"
                    )
                );
                let query = self.search_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    !query.is_empty(),
                    "{}",
                    self.tr("请输入要搜索的文字", "Enter text to search")
                );
                anyhow::ensure!(
                    query.chars().count() <= 100,
                    "{}",
                    self.tr(
                        "搜索文字请控制在 100 字以内",
                        "Search query must be 100 characters or less"
                    )
                );
                self.search_results.clear();
                self.search_query.clear();
                self.searching = true;
                self.active_search_id = self.active_search_id.wrapping_add(1);
                let search_id = self.active_search_id;
                self.send(
                    BridgeCommand::Search {
                        query,
                        search_id: Some(search_id),
                    },
                    cx,
                );
            }
            Action::Highlights => {
                self.highlight_note_target = None;
                self.drawer = if self.drawer == "highlights" {
                    ""
                } else {
                    "highlights"
                }
                .into();
            }
            Action::Typography => {
                self.drawer = if self.drawer == "type" { "" } else { "type" }.into();
            }
            Action::TypeSize(delta) => {
                let current = self.effective_reader_font_size();
                self.store.state.reader_font_size =
                    Some((current + delta as f32).clamp(16.0, 32.0));
                self.configure(cx);
                self.save();
            }
            Action::TypeLeading(delta) => {
                let current = self.effective_reader_line_height();
                let next = (current + delta as f32 * 0.1).clamp(1.5, 2.2);
                self.store.state.reader_line_height =
                    Some(((next * 10.0).round() / 10.0).clamp(1.5, 2.2));
                self.configure(cx);
                self.save();
            }
            Action::TypeWidth(delta) => {
                let current = self.effective_reader_width();
                self.store.state.reader_width =
                    Some((current as i32 + delta as i32 * 20).clamp(540, 820) as u32);
                self.configure(cx);
                self.save();
            }
            Action::ToggleWarmFilter => {
                self.store.state.warm_filter = !self.store.state.warm_filter;
                self.configure(cx);
                self.save();
                self.notice = Some(if self.store.state.warm_filter {
                    self.tr("已开启夜间暖光滤镜。", "Warm light filter enabled.")
                        .into()
                } else {
                    self.tr("已关闭夜间暖光滤镜。", "Warm light filter disabled.")
                        .into()
                });
            }
            Action::ResetTypography => {
                self.store.state.reader_font_size = None;
                self.store.state.reader_line_height = None;
                self.store.state.reader_width = None;
                self.store.state.warm_filter = false;
                self.configure(cx);
                self.save();
                self.notice = Some(
                    self.tr(
                        "已恢复当前主题的默认排版。",
                        "Typography reset to theme defaults.",
                    )
                    .into(),
                );
            }
            Action::Highlight => {
                let book_id = self
                    .active_book
                    .clone()
                    .context(self.tr("请先打开一本可以划线的书", "Please open a book first"))?;
                anyhow::ensure!(
                    !self.echo_cfi.is_empty(),
                    "{}",
                    self.tr("请先选择一段文字", "Please select a passage first")
                );
                let (highlight, _inserted) = self.store.add_highlight_styled(
                    &book_id,
                    self.echo_input.clone(),
                    self.echo_cfi.clone(),
                    Some("amber".into()),
                    None,
                )?;
                self.send(
                    BridgeCommand::Highlight {
                        highlight: Self::bridge_highlight(&highlight),
                    },
                    cx,
                );
            }
            Action::HighlightColor(color) => {
                let book_id = self.active_book.clone().context(self.tr(
                    "请先打开一本可以划线的书",
                    "Open a book before highlighting",
                ))?;
                anyhow::ensure!(
                    !self.echo_cfi.is_empty(),
                    "{}",
                    self.tr("请先选择一段文字", "Select a passage first")
                );
                let (highlight, _inserted) = self.store.add_highlight_styled(
                    &book_id,
                    self.echo_input.clone(),
                    self.echo_cfi.clone(),
                    Some(color),
                    None,
                )?;
                self.send(
                    BridgeCommand::Highlight {
                        highlight: Self::bridge_highlight(&highlight),
                    },
                    cx,
                );
            }
            Action::RecolorHighlight(pair) => {
                let (id, color) = *pair;
                let Some(book_id) = self.active_book.clone() else {
                    return Ok(());
                };
                if let Some(highlight) =
                    self.store
                        .update_highlight(&book_id, &id, Some(Some(color)), None)?
                {
                    self.send(
                        BridgeCommand::Highlight {
                            highlight: Self::bridge_highlight(&highlight),
                        },
                        cx,
                    );
                }
            }
            Action::EditHighlightNote(id) => {
                let existing = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .and_then(|b| b.highlights.iter().find(|h| h.id == id))
                    .and_then(|h| h.note.clone())
                    .unwrap_or_default();
                self.highlight_note_target = Some(id);
                self.highlight_note_input
                    .update(cx, |s, cx| s.set_value(existing, window, cx));
                let focus = self.highlight_note_input.read(cx).focus_handle(cx).clone();
                window.focus(&focus, cx);
            }
            Action::SaveHighlightNote => {
                let Some(book_id) = self.active_book.clone() else {
                    return Ok(());
                };
                if let Some(target_id) = self.highlight_note_target.clone() {
                    let note = self.highlight_note_input.read(cx).value().to_string();
                    self.store
                        .update_highlight(&book_id, &target_id, None, Some(Some(note)))?;
                    self.highlight_note_target = None;
                } else if self.drawer == "echo" {
                    anyhow::ensure!(
                        !self.store.state.journal_locked,
                        "{}",
                        self.tr(
                            "手账私密锁已开启，请先解锁手账再保存批注并追加草稿。",
                            "Journal Privacy Lock is active. Unlock your journal before saving and appending.",
                        )
                    );
                    anyhow::ensure!(
                        glow_core::model::valid_cfi(&self.echo_cfi),
                        "{}",
                        self.tr(
                            "当前选区缺少有效阅读位置，请重新选文。",
                            "Selection lacks a valid reading anchor."
                        )
                    );
                    let note_text = self.highlight_note_input.read(cx).value().trim().to_owned();
                    anyhow::ensure!(
                        !note_text.is_empty(),
                        "{}",
                        self.tr("请先写下批注内容", "Please enter a margin note first")
                    );
                    anyhow::ensure!(
                        note_text.chars().count() <= 1000,
                        "{}",
                        self.tr(
                            "批注请控制在 1000 字以内",
                            "Margin note must be 1000 characters or less"
                        )
                    );
                    let (book_title, existing_hl) = self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| b.id == book_id)
                        .map(|b| {
                            (
                                b.title.clone(),
                                b.highlights
                                    .iter()
                                    .find(|h| h.cfi == self.echo_cfi)
                                    .cloned(),
                            )
                        })
                        .context(
                            self.tr("书籍已不在书架中", "Book is no longer in your library"),
                        )?;
                    let step1_already_done =
                        self.pending_echo_note_save.as_ref().is_some_and(|p| {
                            p.book_id == book_id
                                && p.cfi == self.echo_cfi
                                && p.note_text == note_text
                                && p.step1_highlight_id.is_some()
                        });
                    // Step 1: Associate note with existing highlight (reusing ID & color) or create amber highlight.
                    // If Step 1 already completed in a prior attempt whose Step 2 failed, skip Step 1 to avoid duplicating the note.
                    let synced_hl = if step1_already_done {
                        existing_hl.context(self.tr(
                            "原划线已不存在，请重新保存批注。",
                            "Original highlight is gone; please save the note again.",
                        ))?
                    } else if let Some(prev) = existing_hl {
                        let merged_note = match prev
                            .note
                            .as_deref()
                            .map(str::trim)
                            .filter(|n| !n.is_empty())
                        {
                            Some(old) => format!("{old}\n{note_text}"),
                            None => note_text.clone(),
                        };
                        anyhow::ensure!(
                            merged_note.chars().count() <= 1000,
                            "{}",
                            self.tr(
                                "合并后的批注超过 1000 字上限",
                                "Combined margin note exceeds 1000 characters"
                            )
                        );
                        let updated = self
                            .store
                            .update_highlight(&book_id, &prev.id, None, Some(Some(merged_note)))?
                            .unwrap_or(prev);
                        self.send(
                            BridgeCommand::Highlight {
                                highlight: Self::bridge_highlight(&updated),
                            },
                            cx,
                        );
                        self.pending_echo_note_save = Some(PendingEchoNoteSave {
                            book_id: book_id.clone(),
                            cfi: self.echo_cfi.clone(),
                            excerpt: self.echo_input.clone(),
                            note_text: note_text.clone(),
                            step1_highlight_id: Some(updated.id.clone()),
                            step2_error: None,
                        });
                        updated
                    } else {
                        let (hl, _) = self.store.add_highlight_styled(
                            &book_id,
                            self.echo_input.clone(),
                            self.echo_cfi.clone(),
                            Some("amber".into()),
                            Some(note_text.clone()),
                        )?;
                        self.send(
                            BridgeCommand::Highlight {
                                highlight: Self::bridge_highlight(&hl),
                            },
                            cx,
                        );
                        self.pending_echo_note_save = Some(PendingEchoNoteSave {
                            book_id: book_id.clone(),
                            cfi: self.echo_cfi.clone(),
                            excerpt: self.echo_input.clone(),
                            note_text: note_text.clone(),
                            step1_highlight_id: Some(hl.id.clone()),
                            step2_error: None,
                        });
                        hl
                    };
                    let _ = &synced_hl;
                    // Step 2: Re-check lock & safely APPEND to Journal draft without overwriting unsaved text
                    if self.store.state.journal_locked {
                        let msg = self
                            .tr(
                                "批注已保存，草稿待追加（手账已上锁，解锁后重试仅追加草稿）。",
                                "Note saved; draft append pending (unlock journal and retry to append only).",
                            )
                            .to_owned();
                        if let Some(pending) = self.pending_echo_note_save.as_mut() {
                            pending.step2_error = Some(msg.clone());
                        }
                        anyhow::bail!("{msg}");
                    }
                    let excerpt_short: String = self.echo_input.trim().chars().take(60).collect();
                    let appended = if self.locale().is_english() {
                        format!("\"{excerpt_short}\" — {book_title}\n{note_text}")
                    } else {
                        format!("「{excerpt_short}」——《{book_title}》\n{note_text}")
                    };
                    let current_draft = self.mood_input.read(cx).value().to_string();
                    let next_draft = if current_draft.trim().is_empty() {
                        appended
                    } else {
                        format!("{}\n\n{appended}", current_draft.trim_end())
                    };
                    self.mood_input
                        .update(cx, |s, cx| s.set_value(next_draft, window, cx));
                    self.highlight_note_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    self.pending_echo_note_save = None;
                }
            }
            Action::CancelHighlightNote => {
                self.highlight_note_target = None;
                self.pending_echo_note_save = None;
            }
            Action::ClearHighlightNote(id) => {
                let Some(book_id) = self.active_book.clone() else {
                    return Ok(());
                };
                if self.highlight_note_target.as_deref() == Some(id.as_str()) {
                    self.highlight_note_target = None;
                }
                self.store
                    .update_highlight(&book_id, &id, None, Some(None))?;
            }
            Action::DeleteHighlight(id) => {
                let Some(book_id) = self.active_book.clone() else {
                    return Ok(());
                };
                let Some(hl) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .and_then(|b| b.highlights.iter().find(|h| h.id == id))
                    .cloned()
                else {
                    return Ok(());
                };
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::DeleteHighlight {
                        book_id,
                        highlight_id: hl.id,
                        excerpt: hl.text,
                        note: hl.note.filter(|n| !n.trim().is_empty()),
                    }),
                    window,
                    cx,
                );
            }
            Action::SaveEchoToJournal => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再存入。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                let echo = self
                    .echo
                    .clone()
                    .context(self.tr("当前没有可保存的回响", "No echo available to save"))?;
                anyhow::ensure!(
                    !self.echo_saved,
                    "{}",
                    self.tr(
                        "这条回响已经存入私人日记了",
                        "This echo is already saved to your journal"
                    )
                );
                let location = self
                    .active_book
                    .as_ref()
                    .filter(|_| glow_core::model::valid_cfi(&self.echo_cfi))
                    .map(|id| Location {
                        book_id: id.clone(),
                        cfi: self.echo_cfi.clone(),
                    });
                self.store
                    .record("selection", self.echo_input.clone(), None, echo, location)?;
                self.echo_saved = true;
            }
            Action::AskAiPassage => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，锁态下已禁止发起 AI 共读请求。",
                        "Journal Privacy Lock is active. AI co-reading requests are blocked while locked."
                    )
                );
                if self.echo_ai_rx.is_some() {
                    return Ok(());
                }
                let Some(preview_state) = self.echo_ai_preview.clone() else {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "请先点击「问问微光」打开本地范围预览并确认后再发送。",
                            "Open and confirm the local scope preview before sending an AI passage request."
                        )
                    );
                };
                let auth = match preview_state {
                    EchoAiPreviewState::Blocked(reason) => anyhow::bail!("{reason}"),
                    EchoAiPreviewState::Authorized(auth) => *auth,
                };
                let current_input = self.echo_input.trim().to_owned();
                anyhow::ensure!(
                    !current_input.is_empty(),
                    "{}",
                    self.tr(
                        "请先在书中选中一段文字",
                        "Select a passage in the book first"
                    )
                );
                if auth.session != self.session
                    || auth.lock_epoch != self.journal_lock_epoch
                    || auth.selection_gen != self.echo_selection_gen
                    || self.active_book.as_deref() != Some(auth.book_id.as_str())
                    || self.echo_cfi != auth.cfi
                    || current_input != auth.original_input
                {
                    self.echo_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "书籍、选区或锁态已变更，旧预览授权已作废，请重新预览确认。",
                            "Book, selection, or lock state changed; stale preview authorization invalidated."
                        )
                    );
                }
                let (epub_bytes, current_ctx) =
                    self.build_book_spoiler_context_by_id(&auth.book_id)?;
                let current_book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == auth.book_id)
                    .context(self.tr("请先打开一本书", "Open a book first"))?;
                let current_bound = ReadPositionKey::from_book_and_ctx(current_book, &current_ctx);
                if !auth.boundary.matches_boundary(&current_bound)
                    || current_ctx.total_read_chars == 0
                    || !glow_core::book_context::is_cfi_within_boundary(
                        &epub_bytes,
                        &auth.cfi,
                        &current_ctx,
                    ) && !auth.scope.truncated_selection
                {
                    self.echo_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "当前已读范围已变化，旧预览授权已作废，请重新预览确认。",
                            "Current read boundary changed; stale preview authorization invalidated."
                        )
                    );
                }
                self.echo_ai_preview = None;
                self.spoilers.remove("__echo_ai_preview");
                let req_gen = self.echo_ai_req_gen.wrapping_add(1);
                self.echo_ai_req_gen = req_gen;
                let worker = self.echo_ai_worker;
                let use_custom = self.is_custom_mood_worker()
                    || !std::ptr::eq(worker as *const (), mood::generate_passage as *const ());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (sender, receiver) = self.notifying_channel();
                self.echo_ai_rx_lock_epoch = auth.lock_epoch;
                self.echo_ai_rx = Some(receiver);
                std::thread::spawn(move || {
                    let generated = if use_custom {
                        worker(&auth.scope.allowed_passage, &auth.scope.context.book_title)
                    } else {
                        mood::generate_passage_with_spoiler_context(
                            &ai_settings,
                            &secrets,
                            &auth.scope,
                        )
                    };
                    let outcome = generated.map(|result| PassageGenerated {
                        req_gen,
                        session: auth.session,
                        lock_epoch: auth.lock_epoch,
                        selection_gen: auth.selection_gen,
                        book_id: Some(auth.book_id),
                        passage: auth.scope.allowed_passage,
                        original_input: auth.original_input,
                        cfi: auth.cfi,
                        boundary: auth.boundary,
                        result,
                    });
                    let _ = sender.send(outcome);
                });
            }
            Action::CancelAiPassage => {
                self.echo_ai_req_gen = self.echo_ai_req_gen.wrapping_add(1);
                self.echo_ai_rx = None;
                self.notice = Some(
                    self.tr(
                        "已停止等待 AI 段落共读。已发出的请求可能仍会计费。",
                        "Stopped waiting for AI co-reading. An in-flight request may still incur provider usage.",
                    )
                    .into(),
                );
            }
            Action::Bookmarks => {
                self.drawer = if self.drawer == "bookmarks" {
                    ""
                } else {
                    "bookmarks"
                }
                .into()
            }
            Action::Bookmark => {
                if let Some(book_id) = self.active_book.clone()
                    && let Some((location, chapter, progress)) = self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| b.id == book_id)
                        .and_then(|b| {
                            b.location
                                .clone()
                                .map(|loc| (loc, b.chapter.clone(), b.progress.unwrap_or(0.0)))
                        })
                    && self.store.add_bookmark(&book_id, location)?
                {
                    // Replace the bare system index with a human-readable cue so
                    // the bookmark drawer is scannable at a glance.
                    if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id)
                        && let Some(mark) = book.bookmarks.last_mut()
                    {
                        let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
                        mark.label = match chapter
                            .map(|c| c.trim().to_owned())
                            .filter(|c| !c.is_empty())
                        {
                            Some(ch) => format!("{ch} · {pct}%"),
                            None => format!("{pct}%"),
                        };
                        let _ = self.store.save();
                    }
                    self.notice = Some(
                        self.tr("已留下这一页的书签。", "Bookmark saved for this page.")
                            .into(),
                    );
                }
            }
            Action::DeleteBookmark(cfi) => {
                if let Some(book_id) = self.active_book.clone()
                    && self.store.remove_bookmark(&book_id, &cfi)?.is_some()
                {
                    self.notice = Some(self.tr("已移除这条书签。", "Bookmark removed.").into());
                }
            }
            Action::Locate(target) => self.locate_with_pulse(target, None, window, cx),
            Action::CloseEcho => {
                self.highlight_note_target = None;
                self.echo_ai_preview = None;
                self.footnote_ai_preview = None;
                self.spoilers.remove("__echo_ai_preview");
                self.spoilers.remove("__echo_footnote_open");
                self.spoilers.remove("__footnote_ai_preview");
                let was_searching = self.searching;
                self.searching = false;
                if !self.drawer.is_empty() {
                    self.drawer.clear();
                    if was_searching {
                        self.active_search_id = self.active_search_id.wrapping_add(1);
                        self.send(
                            BridgeCommand::Search {
                                query: String::new(),
                                search_id: None,
                            },
                            cx,
                        );
                    }
                    self.send(BridgeCommand::Restore {}, cx);
                } else if self.spoilers.remove("__reader_tools_open") || self.zen_reveal_top {
                    self.zen_reveal_top = false;
                }
            }
            Action::Mood(mood) => self.mood = mood,
            Action::CancelMood => {
                self.mood_rx = None;
                self.notice = Some(
                    self.tr(
                        "已停止等待，文字已保留。已发出的请求可能仍会计费。",
                        "Stopped waiting; your text is preserved. An in-flight request may still incur provider usage.",
                    )
                    .into(),
                );
            }
            Action::SubmitMood => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再请求心情回复。",
                        "Journal Privacy Lock is active. Unlock your journal before requesting a mood reply."
                    )
                );
                if self.mood_rx.is_some() {
                    return Ok(());
                }
                let text = self.mood_input.read(cx).value().trim().to_string();
                anyhow::ensure!(
                    text.chars().count() <= 1000,
                    "{}",
                    self.tr(
                        "心情文字请控制在 1000 字以内",
                        "Journal note must be 1000 characters or less"
                    )
                );
                if let Some(generated) =
                    mood::take_matching_draft(&mut self.mood_unsaved, &text, &self.mood)
                {
                    self.mood_rx_lock_epoch = self.journal_lock_epoch;
                    self.finish_mood(Ok(generated), window, cx);
                    return Ok(());
                }
                let selected_mood = self.mood.clone();
                let worker = self.mood_worker;
                let use_custom = self.is_custom_mood_worker()
                    || !std::ptr::eq(worker as *const (), mood::generate as *const ());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (sender, receiver) = self.notifying_channel();
                self.mood_rx_lock_epoch = self.journal_lock_epoch;
                self.mood_rx = Some(receiver);
                std::thread::spawn(move || {
                    let generated = if use_custom {
                        worker(&text, &selected_mood)
                    } else {
                        mood::generate_with_settings(&ai_settings, &secrets, &text, &selected_mood)
                    };
                    let result = generated.map(|result| mood::Generated {
                        input: text,
                        mood: selected_mood,
                        result,
                    });
                    let _ = sender.send(result);
                });
            }
            Action::OpenBreathingRoom => {
                self.journal_breathing_open = true;
                return self.perform(Action::Page(Page::Journal), window, cx);
            }
            Action::ToggleBreathing => {
                // 呼吸室自身已有就地文案（`breath_room_intro` / `breath_room_ending`）；
                // 不再发成功 Toast（AGENTS §1.4）。
                if self.breathing_started.is_some() {
                    self.breathing_started = None;
                    self.journal_breathing_open = false;
                } else {
                    self.journal_breathing_open = true;
                    self.breathing_started = Some(Instant::now());
                    self.schedule_motion_frame(window, cx);
                }
            }
            Action::ToggleTimerPicker => {
                if self.is_timer_picker_open() {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::FocusTimer, window, cx);
                }
            }
            Action::CloseTimerPicker => {
                self.close_modal(window, cx);
            }
            Action::StepCustomTimer(delta) => {
                let current = self
                    .focus_timer_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<i32>()
                    .unwrap_or((self.focus_timer_total_secs / 60).clamp(1, 180) as i32);
                let next = (current + delta).clamp(1, 180);
                self.focus_timer_input
                    .update(cx, |s, cx| s.set_value(next.to_string(), window, cx));
            }
            Action::ToggleTimerWithAudio => {
                self.focus_timer_with_audio = !self.focus_timer_with_audio;
            }
            Action::StartCustomFocusTimer => {
                let raw = self.focus_timer_input.read(cx).value().trim().to_owned();
                let mins = raw
                    .parse::<u32>()
                    .ok()
                    .filter(|m| (1..=180).contains(m))
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "{}",
                            self.tr(
                                "请输入 1 至 180 之间的整数分钟数",
                                "Enter a whole number between 1 and 180"
                            )
                        )
                    })?;
                self.perform(Action::StartFocusTimer(mins), window, cx)?;
            }
            Action::StartFocusTimer(minutes) => {
                let en = self.locale().is_english();
                let mins = minutes.clamp(1, 180);
                // 与「读到本章末」定时互斥：开始时清掉另一档并交还音量。
                self.clear_sleep_chapter_end(true);
                // Close the ordinary span before the explicit focus timer begins so
                // elapsed minutes are neither lost nor double-counted at page leave.
                self.flush_reader_session();
                self.focus_timer_total_secs = mins * 60;
                self.focus_timer_started = Some(Instant::now());
                self.last_focus_timer_sec = Some(self.focus_timer_total_secs);
                self.focus_timer_input
                    .update(cx, |s, cx| s.set_value(mins.to_string(), window, cx));
                if self.is_timer_picker_open() {
                    self.close_modal(window, cx);
                } else {
                    window.focus(&self.focus, cx);
                }
                let audio_note = if self.focus_timer_with_audio && self.audio.is_none() {
                    match self.start_audio(false) {
                        Ok(label) => {
                            if en {
                                format!(", with \"{label}\" playing")
                            } else {
                                format!("，并已同步开启「{label}」声景")
                            }
                        }
                        Err(_) => String::new(),
                    }
                } else {
                    String::new()
                };
                if self.is_timer_picker_open() {
                    self.schedule_motion_frame(window, cx);
                }
                self.set_notice(if en {
                    format!("Started {mins}-minute quiet reading timer{audio_note}.")
                } else {
                    format!("已开启 {mins} 分钟静读计时{audio_note}，不急不躁，慢慢读吧。")
                });
            }
            Action::StopFocusTimer => {
                let en = self.locale().is_english();
                let had_focus_timer = self.focus_timer_started.is_some();
                let chapter_sleep = self.sleep_chapter_end;
                self.clear_sleep_chapter_end(true);
                let elapsed_mins = self
                    .focus_timer_started
                    .take()
                    .map(|started| (started.elapsed().as_secs() / 60) as u32)
                    .or_else(|| {
                        chapter_sleep.map(|sleep| (sleep.started.elapsed().as_secs() / 60) as u32)
                    })
                    .unwrap_or(0);
                self.last_focus_timer_sec = None;
                if self.is_timer_picker_open() {
                    self.close_modal(window, cx);
                } else {
                    window.focus(&self.focus, cx);
                }
                if elapsed_mins > 0 {
                    let today = today_ymd();
                    let total_today = self
                        .store
                        .add_reading_minutes(elapsed_mins, &today)
                        .unwrap_or(self.store.state.reading_minutes_today);
                    self.set_notice(if en {
                        format!(
                            "Focus session ended. Logged {elapsed_mins} min ({total_today} min total today)."
                        )
                    } else {
                        format!(
                            "已结束静读计时，为你记下刚才的 {elapsed_mins} 分钟（今日共 {total_today} 分钟）。"
                        )
                    });
                } else if chapter_sleep.is_some() && !had_focus_timer {
                    self.set_notice(
                        self.tr("已结束读到本章末定时。", "End-of-chapter timer stopped."),
                    );
                } else {
                    self.set_notice(self.tr("已结束本次静读计时。", "Focus timer stopped."));
                }
                self.begin_reader_session();
            }
            Action::ToggleChapterEndSleepTimer => {
                let en = self.locale().is_english();
                if self.sleep_chapter_end.is_some() {
                    self.clear_sleep_chapter_end(true);
                    self.set_notice(
                        self.tr("已取消读到本章末定时。", "End-of-chapter timer canceled."),
                    );
                } else {
                    anyhow::ensure!(
                        self.tts_status.active && !self.tts_segments.is_empty(),
                        "{}",
                        self.tr(
                            "开始听书后可用「读到本章末」",
                            "Start listening first to use end of chapter"
                        )
                    );
                    let idx = self
                        .tts_status
                        .segment_index
                        .min(self.tts_segments.len() - 1);
                    let anchor = self.tts_segments[idx].chapter_index;
                    // 与静读计时互斥：换档时不写时长，只换定时。
                    if self.focus_timer_started.is_some() {
                        self.focus_timer_started = None;
                        self.last_focus_timer_sec = None;
                    }
                    self.sleep_chapter_end =
                        Some(tts::ChapterEndSleep::start(anchor, idx, Instant::now()));
                    if let Some(player) = &self.tts_player {
                        player.stop_at_chapter_end(Some(anchor));
                    }
                    if self.is_timer_picker_open() {
                        self.close_modal(window, cx);
                    } else {
                        window.focus(&self.focus, cx);
                    }
                    self.set_notice(if en {
                        "Stopping at the end of this chapter.".to_owned()
                    } else {
                        "读到本章末即轻声淡出停播。".to_owned()
                    });
                }
            }
            Action::Favorite(id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再收藏。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                if self.is_journal_entry_pending_delete(&id) {
                    return Ok(());
                }
                self.store.edit_journal(|entries| {
                    if let Some(entry) = entries.iter_mut().find(|entry| entry.id == id) {
                        entry.favorite = !entry.favorite;
                    }
                })?;
            }
            Action::DeleteEntry(id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再删除。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                if self.is_journal_entry_pending_delete(&id) {
                    return Ok(());
                }
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::DeleteJournalEntry(id)),
                    window,
                    cx,
                );
            }
            Action::ClearJournal => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再清空。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::ClearJournal),
                    window,
                    cx,
                );
            }
            Action::ShelfFilter(filter) => {
                self.shelf_filter = filter;
                if filter != ShelfFilter::All {
                    self.shelf_search_open = true;
                }
            }
            Action::NextRediscovery => {
                self.rediscovery_offset = self.rediscovery_offset.wrapping_add(1);
            }
            Action::JournalFilter(filter) => {
                self.journal_filter = filter;
                if filter != JournalFilter::All {
                    self.journal_search_open = true;
                }
            }
            Action::ExportJournalMarkdown => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密遮罩已开启，请先解锁手账后再导出",
                        "Journal Privacy Lock is active. Unlock your journal before exporting."
                    )
                );
                anyhow::ensure!(
                    !self.store.state.journal.is_empty(),
                    "{}",
                    self.tr(
                        "日记还是空的，先留下几条回响吧",
                        "Your journal is empty. Write a note or save a passage first."
                    )
                );
                let lock_epoch = self.journal_lock_epoch;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("导出微光手账 (Markdown)", "Export Glow Journal (Markdown)"))
                    .set_file_name(self.tr("微光手账.md", "glow-journal.md"))
                    .add_filter("Markdown", &["md"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_export_journal_markdown(&path, lock_epoch) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "已导出为 Markdown 手账文件。",
                                            "Exported journal as Markdown.",
                                        )
                                        .to_owned();
                                    this.set_notice(msg);
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::OpenQuoteCard(mut draft) => {
                let from_journal = self.page == Page::Journal;
                if from_journal {
                    anyhow::ensure!(
                        !self.store.state.journal_locked,
                        "{}",
                        self.tr(
                            "手账私密锁已开启，请先解锁手账后再生成手账书摘卡。",
                            "Journal Privacy Lock is active. Unlock your journal first."
                        )
                    );
                }
                if draft.inherited_palette.is_none() {
                    draft.inherited_palette = Some(QuoteCardPalette::from_theme(self.theme()));
                }
                draft.english = self.locale().is_english();
                self.open_modal(ActiveModal::QuoteCard(*draft), window, cx);
                self.quote_card_from_journal = from_journal;
                self.quote_card_export = QuoteCardExport::Template(QuoteCardTemplate::Classic);
                // 锁态下不读草稿：手账来源不碰任何划线；长图草稿只从当前书的划线取。
                self.quote_card_long_draft = if from_journal {
                    None
                } else {
                    self.long_image_draft_for_active_book()
                };
                self.refresh_quote_card_preview(cx);
            }
            Action::QuoteCardStyle(style) => {
                if let Some(card) = self.active_quote_card_mut() {
                    card.style = style;
                }
                self.refresh_quote_card_preview(cx);
            }
            Action::QuoteCardExport(export) => {
                self.select_quote_card_export(export, cx);
            }
            Action::SaveQuoteCardPng => {
                let from_journal = self.quote_card_from_journal;
                if from_journal {
                    anyhow::ensure!(
                        !self.store.state.journal_locked,
                        "{}",
                        self.tr(
                            "手账私密锁已开启，已拒绝导出手账书摘卡。",
                            "Journal Privacy Lock is active. Cannot export journal quote card."
                        )
                    );
                }
                let export = self.quote_card_export;
                let draft = self
                    .active_quote_card()
                    .cloned()
                    .context(self.tr("请先选择要生成的书摘", "Select a quote to export first"))?;
                let long_draft = self.quote_card_long_draft.clone();
                if matches!(export, QuoteCardExport::LongImage) && long_draft.is_none() {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "长图需要同一本书的 3–8 条划线。",
                            "A long image needs 3–8 highlights from one book."
                        )
                    );
                }
                let lock_epoch = self.journal_lock_epoch;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("保存高清微光书摘卡", "Save Glow Quote Card"))
                    .set_file_name(self.tr("微光书摘卡.png", "glow-quote-card.png"))
                    .add_filter(self.tr("PNG 图片", "PNG Image"), &["png"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_save_quote_card_export(
                                export,
                                &draft,
                                long_draft.as_ref(),
                                from_journal,
                                &path,
                                lock_epoch,
                            ) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "微光书摘卡已保存为高清 PNG 图片。",
                                            "Saved quote card as PNG.",
                                        )
                                        .to_owned();
                                    this.set_notice(msg);
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::CopyQuoteCardText => {
                if self.quote_card_from_journal {
                    anyhow::ensure!(
                        !self.store.state.journal_locked,
                        "{}",
                        self.tr(
                            "手账私密锁已开启，已拒绝复制手账书摘。",
                            "Journal Privacy Lock is active. Cannot copy journal quote card."
                        )
                    );
                }
                if let Some(card) = self.active_quote_card().cloned() {
                    let en = self.locale().is_english();
                    let mut text = if en {
                        format!("\"{}\"\n— {}", card.text.trim(), card.attribution.trim())
                    } else {
                        format!("“{}”\n—— {}", card.text.trim(), card.attribution.trim())
                    };
                    if let Some(note) = card
                        .note
                        .as_deref()
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                    {
                        if en {
                            text.push_str(&format!("\nNote: {note}"));
                        } else {
                            text.push_str(&format!("\n批注：{note}"));
                        }
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    let msg = self
                        .tr(
                            "已复制书摘文字到剪贴板。",
                            "Copied quote text to clipboard.",
                        )
                        .to_owned();
                    self.set_notice(msg);
                }
            }
            Action::CloseQuoteCard => {
                self.close_modal(window, cx);
            }
            Action::TogglePalette => {
                if self.is_palette_open() {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::CommandPalette, window, cx);
                }
            }
            Action::ClosePalette => {
                self.close_modal(window, cx);
            }
            Action::PickTheme(index) => {
                let all = self.all_themes();
                if let Some(t) = all.get(index) {
                    let was_playing = self.audio.is_some();
                    let prev_volume = self.store.state.theme.volume;
                    let prev_reduced_motion = self.store.state.theme.reduced_motion;
                    let mut next = t.clone();
                    if index < themes().len() {
                        next.volume = prev_volume;
                        next.reduced_motion = prev_reduced_motion;
                    }
                    self.store.state.theme = next;
                    self.store.state.soundscape_preset = None;
                    let paired = SoundscapePreset::for_theme(&self.store.state.theme.id);
                    self.store.state.soundscape_mix = SoundscapeMix::from_single(paired.id());
                    self.stop_audio_smoothly();
                    self.preview = None;
                    self.install_native_theme(cx);
                    self.configure(cx);
                    if was_playing {
                        let _ = self.start_audio(false);
                    }
                    self.save();
                }
            }
            Action::EditTheme => {
                let t = self.store.duplicate_theme(&self.store.state.theme)?;
                self.fill_fields(&t, window, cx);
                self.theme_draft_baseline = Some(t.clone());
                self.theme_editor_confirm_discard = false;
                self.draft = Some(t);
                self.open_modal(ActiveModal::ThemeEditor, window, cx);
            }
            Action::EditCustomTheme(id) => {
                if let Some(t) = self
                    .store
                    .state
                    .custom_themes
                    .iter()
                    .find(|theme| theme.id == id)
                    .cloned()
                {
                    self.fill_fields(&t, window, cx);
                    self.theme_draft_baseline = Some(t.clone());
                    self.theme_editor_confirm_discard = false;
                    self.draft = Some(t);
                    self.open_modal(ActiveModal::ThemeEditor, window, cx);
                }
            }
            Action::RequestCloseThemeEditor => {
                if !self.theme_editor_confirm_discard && self.theme_draft_is_dirty(cx) {
                    self.theme_editor_confirm_discard = true;
                } else {
                    return self.perform(Action::CancelTheme, window, cx);
                }
            }
            Action::KeepEditingTheme => {
                self.theme_editor_confirm_discard = false;
            }
            Action::SelectDraftFont(font) => {
                self.fields[6].update(cx, |s, cx| s.set_value(font.clone(), window, cx));
                if let Some(d) = &mut self.draft {
                    d.font = font.clone();
                }
                if let Some(p) = &mut self.preview {
                    p.font = font;
                    self.install_native_theme(cx);
                    self.configure(cx);
                }
            }
            Action::SetDraftSwatch(field_idx, hex_color) => {
                if (1..=5).contains(&field_idx) {
                    self.fields[field_idx]
                        .update(cx, |s, cx| s.set_value(hex_color.clone(), window, cx));
                    let apply_hex = |theme: &mut ReadingTheme| match field_idx {
                        1 => theme.background = hex_color.clone(),
                        2 => theme.paper = hex_color.clone(),
                        3 => theme.text = hex_color.clone(),
                        4 => theme.muted = hex_color.clone(),
                        5 => theme.accent = hex_color.clone(),
                        _ => {}
                    };
                    if let Some(d) = &mut self.draft {
                        apply_hex(d);
                    }
                    if let Some(p) = &mut self.preview {
                        apply_hex(p);
                        self.install_native_theme(cx);
                        self.configure(cx);
                    }
                }
            }
            Action::SettingsTab(tab) => {
                self.settings_tab = tab;
            }
            Action::OpenSettingsTab(tab) => {
                self.settings_tab = tab;
                return self.perform(Action::Page(Page::Themes), window, cx);
            }
            Action::ToggleSidebar => match self.page {
                Page::Reader => {
                    if self.focus_mode {
                        self.focus_mode = false;
                        self.zen_reveal_top = false;
                        self.zen_reveal_bottom = false;
                        self.zen_revealed_at = None;
                        self.reader_sidebar_open = true;
                        if self.opened {
                            self.configure(cx);
                        }
                    } else {
                        self.reader_sidebar_open = !self.reader_sidebar_open;
                    }
                }
                Page::Radio => {
                    self.radio_pure_glow = false;
                    self.radio_hide_sidebar = !self.radio_hide_sidebar;
                }
                _ => {
                    self.sidebar_collapsed = !self.sidebar_collapsed;
                }
            },
            Action::AmbientPopoverTab(tab) => {
                self.ambient_popover_tab = tab.min(1);
            }
            Action::PreviewTheme => {
                let t = self.read_fields(cx)?;
                let failures =
                    glow_core::theme::audit_theme(&t).failing_pairs(self.locale().is_english());
                if !failures.is_empty() {
                    anyhow::bail!(
                        "{}{}",
                        self.tr(
                            "无法应用预览，以下色对未达标：",
                            "Cannot preview theme; failing color checks: "
                        ),
                        failures.join(self.tr("；", "; "))
                    );
                }
                glow_core::theme::validate(&t)?;
                self.preview = Some(t);
                self.install_native_theme(cx);
                self.configure(cx);
            }
            Action::SaveTheme => {
                let t = self.read_fields(cx)?;
                let failures =
                    glow_core::theme::audit_theme(&t).failing_pairs(self.locale().is_english());
                if !failures.is_empty() {
                    anyhow::bail!(
                        "{}{}",
                        self.tr(
                            "无法保存主题，以下色对未达标：",
                            "Cannot save theme; failing color checks: "
                        ),
                        failures.join(self.tr("；", "; "))
                    );
                }
                self.store.save_theme(t)?;
                self.stop_audio_smoothly();
                self.draft = None;
                self.preview = None;
                self.theme_draft_baseline = None;
                self.theme_editor_confirm_discard = false;
                if self.is_theme_editor_open() {
                    self.close_modal(window, cx);
                }
                self.install_native_theme(cx);
                self.configure(cx);
                self.notice = Some(self.tr("主题已经保存。", "Theme saved.").into());
            }
            Action::CancelTheme => {
                self.draft = None;
                self.preview = None;
                self.theme_draft_baseline = None;
                self.theme_editor_confirm_discard = false;
                if self.is_theme_editor_open() {
                    self.close_modal(window, cx);
                }
                self.install_native_theme(cx);
                self.configure(cx);
            }
            Action::ResetTheme => {
                let mut t = ReadingTheme::default();
                if let Some(d) = &self.draft {
                    t.id = d.id.clone();
                }
                self.fill_fields(&t, window, cx);
                self.draft = Some(t);
            }
            Action::ImportTheme => {
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("选择微光主题包", "Choose Glow Theme Package"))
                    .add_filter(self.tr("微光主题", "Glow Theme"), &["glowtheme"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update_in(cx, |this, window, cx| {
                            if let Err(err) =
                                this.perform_feature(Action::InspectThemePackage(path), window, cx)
                            {
                                this.set_error(err.to_string());
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ExportTheme => {
                self.hide(cx);
                let theme = self.theme().clone();
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("导出一个微光主题", "Export Glow Theme"))
                    .set_file_name(self.tr("我的微光.glowtheme", "my-glow-theme.glowtheme"));
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.export_theme(&theme, &path) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "已导出主题包，不包含书籍和日记。",
                                            "Theme package exported (excludes books and journal).",
                                        )
                                        .to_owned();
                                    this.set_notice(msg);
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ExportCustomTheme(id) => {
                if let Some(t) = self.all_themes().into_iter().find(|theme| theme.id == id) {
                    self.hide(cx);
                    let dialog = rfd::AsyncFileDialog::new()
                        .set_parent(window)
                        .set_title(self.tr("导出一个微光主题", "Export Glow Theme"))
                        .set_file_name(format!("{}.glowtheme", t.name));
                    cx.spawn_in(window, async move |this, cx| {
                        if let Some(handle) = dialog.save_file().await {
                            let path = handle.path().to_owned();
                            let _ = this.update(cx, |this, cx| {
                                match this.store.export_theme(&t, &path) {
                                    Ok(()) => {
                                        let msg = this
                                            .tr(
                                                "已导出主题包，不包含书籍和日记。",
                                                "Theme package exported (excludes books and journal).",
                                            )
                                            .to_owned();
                                        this.set_notice(msg);
                                    }
                                    Err(err) => this.set_error(err.to_string()),
                                }
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                }
            }
            Action::Asset(kind) => {
                self.hide(cx);
                let extensions = match kind.as_str() {
                    "background" => vec!["png", "jpg", "jpeg", "webp"],
                    "font" => vec!["ttf", "otf"],
                    _ => vec!["wav", "ogg", "mp3"],
                };
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("选择主题素材", "Choose Theme Asset"))
                    .add_filter(self.tr("主题素材", "Theme Asset"), &extensions);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update_in(cx, |this, window, cx| {
                            if let Err(err) =
                                this.apply_picked_theme_asset(&kind, &path, window, cx)
                            {
                                this.set_error(err.to_string());
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::Audio => {
                let en = self.locale().is_english();
                if self.audio.is_some() {
                    self.stop_audio_smoothly();
                    self.notice = Some(
                        self.tr("已轻声关闭环境声景。", "Ambient soundscape muted.")
                            .into(),
                    );
                } else {
                    self.stop_radio_if_playing();
                    let label = self.start_audio(false)?;
                    let vol_pct = (self.theme().volume.clamp(0.05, 1.0) * 100.0).round() as u32;
                    self.notice = Some(if en {
                        format!("Playing soundscape: {label} ({vol_pct}% volume).")
                    } else {
                        format!("已开启环境声景：{label}（音量 {vol_pct}%）。")
                    });
                }
            }
            Action::Soundscape(preset) => {
                let en = self.locale().is_english();
                self.stop_radio_if_playing();
                self.store.state.soundscape_preset = Some(preset.id().into());
                self.store.state.soundscape_mix = SoundscapeMix::from_single(preset.id());
                self.save();
                let label = self.start_audio(true)?;
                let vol_pct = (self.theme().volume.clamp(0.05, 1.0) * 100.0).round() as u32;
                self.notice = Some(if en {
                    format!("Soundscape tuned to: {label} ({vol_pct}% volume).")
                } else {
                    format!("声景频道已调频至：{label}（音量 {vol_pct}%）。")
                });
            }
            Action::AudioVolume(delta) => {
                let steps = (self.store.state.theme.volume * 20.0).round() as i32 + delta as i32;
                let clamped = (steps as f32 / 20.0).clamp(0.05, 1.0);
                self.store.state.theme.volume = clamped;
                if let Some(preview) = &mut self.preview {
                    preview.volume = clamped;
                }
                if let Some((_, sink, _)) = &self.audio {
                    sink.set_volume(clamped);
                }
                self.save();
            }
            Action::ReducedMotion => {
                if let Some(t) = &mut self.draft {
                    t.reduced_motion = !t.reduced_motion;
                }
            }
            Action::ToggleFlow => {
                self.store.state.theme.reduced_motion = !self.store.state.theme.reduced_motion;
                if let Some(preview) = &mut self.preview {
                    preview.reduced_motion = self.store.state.theme.reduced_motion;
                }
                self.configure(cx);
                self.save();
                self.notice = Some(if self.store.state.theme.reduced_motion {
                    self.tr(
                        "已切换为静谧模式（关闭动态效果）。",
                        "Reduced motion enabled.",
                    )
                    .into()
                } else {
                    self.tr("已开启动态交互效果。", "Reduced motion disabled.")
                        .into()
                });
            }
            Action::RevealSpoiler(id) => match id.as_str() {
                "__reader_tools_toggle" => {
                    if !self.spoilers.remove("__reader_tools_open") {
                        self.spoilers.insert("__reader_tools_open".into());
                    } else {
                        self.zen_reveal_top = false;
                    }
                }
                "__echo_ai_preview" => {
                    self.open_echo_ai_preview();
                }
                "__echo_ai_preview_close" => {
                    self.echo_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                }
                "__footnote_ai_preview" => {
                    self.open_footnote_ai_preview();
                }
                "__footnote_ai_preview_close" => {
                    self.footnote_ai_preview = None;
                    self.spoilers.remove("__footnote_ai_preview");
                }
                "__footnote_ai_cancel" => {
                    self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
                    self.footnote_ai_rx = None;
                    self.notice = Some(
                        self.tr("已取消等待 AI 纸边注脚。", "Canceled AI footnote request.")
                            .into(),
                    );
                }
                "__reunion_reopen" => {
                    if let Some(book_id) = self.active_book.clone() {
                        self.reunion_dismissed = false;
                        self.spoilers
                            .retain(|flag| !flag.starts_with("__reunion_manual:"));
                        self.spoilers.insert(format!("__reunion_manual:{book_id}"));
                        if self.drawer == "tools" {
                            self.drawer.clear();
                        }
                    }
                }
                "__echo_footnote_toggle" => {
                    if !self.spoilers.remove("__echo_footnote_open") {
                        self.spoilers.insert("__echo_footnote_open".into());
                    }
                }
                _ => {
                    self.spoilers.insert(id);
                }
            },
            Action::Privacy => {
                self.store.state.privacy_seen = true;
                self.save();
            }
            Action::Encoding(encoding) => {
                if let Some(id) = self.active_book.clone() {
                    let path = self.store.root.join("books").join(&id).join("original.txt");
                    let title = self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| b.id == id)
                        .map(|b| b.title.clone());
                    let prepared = glow_core::library::prepare_book(&path, Some(&encoding))?;
                    self.store.commit_book_as(prepared, Some(&id))?;
                    if let Some(title) = title
                        && let Some(b) = self.store.state.books.iter_mut().find(|b| b.id == id)
                    {
                        b.title = title;
                    }
                    self.pending_locate_pulse = None;
                    self.open(&id, window, cx)?;
                }
            }
            action @ (Action::RadioTogglePlay
            | Action::RadioTuneStation(_)
            | Action::RadioTuneMhz(_)
            | Action::RadioPrevStation
            | Action::RadioNextStation
            | Action::RadioNextSegment
            | Action::RadioToggleFavorite(_)
            | Action::RadioLampColor(_)
            | Action::RadioLampMode(_)
            | Action::RadioVolume(_)
            | Action::RadioSetVolume(_)
            | Action::RadioTogglePureGlow
            | Action::RadioToggleImmersive
            | Action::RadioToggleVisualMode
            | Action::RadioCycleSleepTimer
            | Action::RadioToggleDrawer
            | Action::RadioCloseDrawer
            | Action::RadioDrawerTab(_)
            | Action::RadioToggleFavFilter
            | Action::RadioSearchSubmit
            | Action::RadioSearchTag(_)
            | Action::RadioPreviewHit(_)
            | Action::RadioAddHit(_)
            | Action::RadioAddCustomStream
            | Action::RadioRemoveCustomStation(_)
            | Action::RadioPickLocalFolder
            | Action::RadioSetHostVoice(_)
            | Action::RadioSaveLineToJournal
            | Action::RadioPickCustomBackdrop
            | Action::RadioClearCustomBackdrop) => self.perform_radio(action, window, cx)?,
            Action::OpenBookMenu(id) => {
                if self.active_book_menu_id() == Some(id.as_str()) {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::BookMenu(id), window, cx);
                }
            }
            Action::CloseBookMenu => {
                self.close_modal(window, cx);
            }
            Action::OpenJournalEntry(entry_id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再查看原条目。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                let Some(entry) = self
                    .store
                    .state
                    .journal
                    .iter()
                    .find(|e| e.id == entry_id && !self.is_journal_entry_pending_delete(&e.id))
                    .cloned()
                else {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "原手账条目已不存在或已被删除，无法跳转。",
                            "The original journal entry no longer exists."
                        )
                    );
                };
                let prev_filter = self.journal_filter;
                let prev_search = self.journal_search.read(cx).value().to_string();
                let prev_scroll_offset = self.mood_scroll.offset();
                let filter_hides = !match prev_filter {
                    JournalFilter::All => true,
                    JournalFilter::Favorite => entry.favorite,
                    JournalFilter::Mood => entry.kind == "mood",
                    JournalFilter::Selection => entry.kind == "selection",
                    JournalFilter::Ticket => entry.kind == "ticket",
                };
                let q = prev_search.trim().to_lowercase();
                let search_hides = !q.is_empty()
                    && !entry.input.to_lowercase().contains(&q)
                    && !echo::real_journal_reply(&entry)
                        .is_some_and(|r| r.to_lowercase().contains(&q))
                    && !entry
                        .mood
                        .as_deref()
                        .is_some_and(|m| m.to_lowercase().contains(&q));
                let lifted_filter = filter_hides || search_hides;
                if self.journal_jump_return.is_none() {
                    let return_cfi = self
                        .active_book
                        .as_deref()
                        .and_then(|bid| self.store.state.books.iter().find(|b| b.id == bid))
                        .and_then(|b| b.location.as_ref())
                        .map(|loc| loc.cfi.clone())
                        .or_else(|| {
                            glow_core::model::valid_cfi(&self.echo_cfi)
                                .then(|| self.echo_cfi.clone())
                        });
                    self.journal_jump_return = Some(JournalEntryJumpReturn {
                        target_entry_id: entry_id.clone(),
                        return_page: self.page.clone(),
                        return_book_id: self.active_book.clone(),
                        return_cfi,
                        return_drawer: self.drawer.clone(),
                        prev_filter,
                        prev_search,
                        prev_scroll_offset,
                        lifted_filter,
                    });
                } else if let Some(ret) = self.journal_jump_return.as_mut() {
                    ret.target_entry_id = entry_id.clone();
                    ret.lifted_filter = ret.lifted_filter || lifted_filter;
                }
                if filter_hides {
                    self.journal_filter = JournalFilter::All;
                }
                if search_hides {
                    self.journal_search
                        .update(cx, |s, cx| s.set_value("", window, cx));
                }
                self.spoilers
                    .insert(format!("__journal_entry_expanded:{entry_id}"));
                self.focused_journal_entry_id = Some(entry_id);
                self.page = Page::Journal;
                self.page_transition_at = Instant::now();
                self.mood_scroll.scroll_to_item(0);
                window.focus(&self.focus, cx);
            }
            Action::ReturnFromJournalEntry => {
                if let Some(ret) = self.journal_jump_return.take() {
                    self.journal_filter = ret.prev_filter;
                    self.journal_search
                        .update(cx, |s, cx| s.set_value(ret.prev_search, window, cx));
                    self.mood_scroll.set_offset(ret.prev_scroll_offset);
                    self.focused_journal_entry_id = None;
                    if ret.return_page == Page::Reader {
                        self.page = Page::Reader;
                        self.drawer = ret.return_drawer;
                        if let Some(book_id) = ret.return_book_id
                            && self.store.state.books.iter().any(|b| b.id == book_id)
                        {
                            self.active_book = Some(book_id.clone());
                            if let Some(cfi) = ret.return_cfi
                                && glow_core::model::valid_cfi(&cfi)
                            {
                                if let Some(book) =
                                    self.store.state.books.iter_mut().find(|b| b.id == book_id)
                                {
                                    book.location = Some(Location {
                                        book_id: book_id.clone(),
                                        cfi: cfi.clone(),
                                    });
                                }
                                if self.opened {
                                    self.send(
                                        BridgeCommand::Locate {
                                            cfi: Some(cfi),
                                            href: None,
                                            pulse: None,
                                        },
                                        cx,
                                    );
                                }
                            }
                        }
                    } else {
                        self.page = ret.return_page;
                    }
                    self.page_transition_at = Instant::now();
                    window.focus(&self.focus, cx);
                }
            }
            Action::RetryEchoMemoryLookup => {
                let sel_gen = self.echo_selection_gen;
                let lock_epoch = self.journal_lock_epoch;
                self.refresh_echo_memories(sel_gen, lock_epoch);
            }
            Action::OpenJournalEntryAiPreview(entry_id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再请求心情回复。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                let entry = self
                    .store
                    .state
                    .journal
                    .iter()
                    .find(|e| {
                        e.id == entry_id
                            && e.kind == "mood"
                            && !self.is_journal_entry_pending_delete(&e.id)
                    })
                    .context(self.tr("未找到该手账条目", "Journal entry not found"))?;
                let trimmed = entry.input.trim().to_owned();
                anyhow::ensure!(
                    !trimmed.is_empty(),
                    "{}",
                    self.tr("该条目没有可发送的正文内容", "Entry has no text to send")
                );
                self.journal_entry_ai_error = None;
                self.journal_entry_ai_preview = Some(JournalEntryAiPreview {
                    entry_id,
                    entry_input: trimmed,
                    entry_mood: entry.mood.clone().unwrap_or_default(),
                    lock_epoch: self.journal_lock_epoch,
                });
            }
            Action::CloseJournalEntryAiPreview => {
                self.journal_entry_ai_preview = None;
            }
            Action::ConfirmJournalEntryAiReply(entry_id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再请求心情回复。",
                        "Journal Privacy Lock is active. Unlock your journal first."
                    )
                );
                if self.journal_entry_ai_rx.is_some() {
                    return Ok(());
                }
                let preview = self
                    .journal_entry_ai_preview
                    .as_ref()
                    .filter(|p| p.entry_id == entry_id && p.lock_epoch == self.journal_lock_epoch)
                    .cloned()
                    .context(self.tr(
                        "请先打开并确认该条手账的发送范围。",
                        "Please review and confirm this entry's scope before sending.",
                    ))?;
                anyhow::ensure!(
                    self.store.state.journal.iter().any(|e| {
                        e.id == entry_id && !self.is_journal_entry_pending_delete(&e.id)
                    }),
                    "{}",
                    self.tr("该手账条目已被删除", "This journal entry was deleted")
                );
                self.journal_entry_ai_preview = None;
                self.journal_entry_ai_error = None;
                self.journal_entry_ai_req_gen = self.journal_entry_ai_req_gen.wrapping_add(1);
                let req_gen = self.journal_entry_ai_req_gen;
                let lock_epoch = self.journal_lock_epoch;
                let text = preview.entry_input;
                let selected_mood = preview.entry_mood;
                let worker = self.mood_worker;
                let use_custom = self.is_custom_mood_worker()
                    || !std::ptr::eq(worker as *const (), mood::generate as *const ());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (sender, receiver) = self.notifying_channel();
                self.journal_entry_ai_pending = Some(JournalEntryAiPending {
                    entry_id: entry_id.clone(),
                    req_gen,
                });
                self.journal_entry_ai_rx = Some(receiver);
                std::thread::spawn(move || {
                    let generated = if use_custom {
                        worker(&text, &selected_mood)
                    } else {
                        mood::generate_with_settings(&ai_settings, &secrets, &text, &selected_mood)
                    };
                    let _ = sender.send((entry_id, req_gen, lock_epoch, generated));
                });
            }
            Action::CancelJournalEntryAiReply => {
                self.journal_entry_ai_req_gen = self.journal_entry_ai_req_gen.wrapping_add(1);
                self.journal_entry_ai_pending = None;
                self.journal_entry_ai_rx = None;
                self.notice = Some(
                    self.tr(
                        "已停止等待心情回复，原条目与草稿不受影响。",
                        "Stopped waiting for mood reply. Your entry and draft are untouched.",
                    )
                    .into(),
                );
            }
            Action::ToggleReaderTools => {
                self.drawer = if self.drawer == "tools" { "" } else { "tools" }.into();
                if !self.drawer.is_empty() {
                    self.drawer_opened_at = Instant::now();
                }
            }
            Action::ToggleReadingMetric(metric) => {
                match metric {
                    ReadingMetric::WeeklySnapshot => {
                        self.store.state.show_weekly_snapshot =
                            !self.store.state.show_weekly_snapshot
                    }
                    ReadingMetric::WordCount => {
                        self.store.state.show_word_count = !self.store.state.show_word_count
                    }
                    ReadingMetric::ReadingPace => {
                        self.store.state.show_reading_pace = !self.store.state.show_reading_pace
                    }
                }
                self.save();
            }
            Action::ToggleSeasonalWindowScene => {
                self.store.state.seasonal_window_scene = !self.store.state.seasonal_window_scene;
                self.save();
            }
            other => {
                let is_locale = matches!(other, Action::SetLocale(_));
                self.perform_feature(other, window, cx)?;
                if is_locale && self.radio_webview_ready {
                    self.send_radio_stations(cx);
                }
            }
        }
        Ok(())
    }
    pub(super) fn commit_export_journal_markdown(
        &self,
        path: &std::path::Path,
        expected_lock_epoch: u64,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
            "{}",
            self.tr(
                "手账私密锁状态已变更，本次手账导出已取消，请解锁后重新发起。",
                "Journal privacy lock state changed; export canceled. Unlock and retry."
            )
        );
        anyhow::ensure!(
            !self.store.state.journal.is_empty(),
            "日记还是空的，先留下几条回响吧"
        );
        let markdown = format_journal_markdown(&self.store.state.journal);
        glow_core::store::atomic_write(path, markdown.as_bytes())?;
        Ok(())
    }

    /// 长图草稿：当前书的划线（3–8 条硬约束，不静默截断；不足或超出时不可用）。
    pub(super) fn long_image_draft_for_active_book(&self) -> Option<QuoteLongImageDraft> {
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|book| Some(&book.id) == self.active_book.as_ref())?;
        let highlights: Vec<String> = book
            .highlights
            .iter()
            .map(|highlight| highlight.text.trim().to_owned())
            .filter(|text| !text.is_empty())
            .collect();
        if !(quotecard::LONG_IMAGE_MIN_HIGHLIGHTS..=quotecard::LONG_IMAGE_MAX_HIGHLIGHTS)
            .contains(&highlights.len())
        {
            return None;
        }
        Some(QuoteLongImageDraft {
            book_title: book.title.clone(),
            author: book.author.clone(),
            highlights,
            style: QuoteCardStyle::Active,
            inherited_palette: Some(QuoteCardPalette::from_theme(self.theme())),
            english: self.locale().is_english(),
        })
    }

    /// 选中导出形态（单选组）；长图在当前来源不可用时不改选中。
    pub(super) fn select_quote_card_export(
        &mut self,
        export: QuoteCardExport,
        cx: &mut Context<Self>,
    ) {
        if matches!(export, QuoteCardExport::LongImage) && self.quote_card_long_draft.is_none() {
            return;
        }
        self.quote_card_export = export;
        self.refresh_quote_card_preview(cx);
    }

    /// 按当前选中形态重渲真实预览（与导出同一条渲染路径；只在选中变化时跑一次）。
    pub(super) fn refresh_quote_card_preview(&mut self, cx: &mut Context<Self>) {
        self.quote_card_preview = None;
        self.quote_card_preview_error = None;
        self.quote_card_preview_note = None;
        let Some(draft) = self.active_quote_card().cloned() else {
            cx.notify();
            return;
        };
        let export = self.quote_card_export;
        let rendered = match export {
            QuoteCardExport::Template(template) => {
                match quotecard::render_template_pages(
                    &draft,
                    template,
                    quotecard::CardRenderOptions {
                        ink: None,
                        paged: true,
                    },
                ) {
                    Ok(pages) => {
                        if pages.len() > 1 {
                            self.quote_card_preview_note = Some(
                                self.tr(
                                    "摘录较长：导出时自动续页，不截断。",
                                    "Long excerpt: export continues onto extra pages instead of truncating.",
                                )
                                .to_owned(),
                            );
                        }
                        pages.into_iter().next()
                    }
                    Err(err) => {
                        self.quote_card_preview_error = Some(err.to_string());
                        None
                    }
                }
            }
            QuoteCardExport::LongImage => match self.quote_card_long_draft.as_ref() {
                Some(long) => match quotecard::render_long_png(long) {
                    Ok(bytes) => Some(bytes),
                    Err(err) => {
                        self.quote_card_preview_error = Some(err.to_string());
                        None
                    }
                },
                None => None,
            },
        };
        if let Some(bytes) = rendered {
            match decode_png_to_render_image(&bytes) {
                Ok(image) => self.quote_card_preview = Some(image),
                Err(err) => self.quote_card_preview_error = Some(err.to_string()),
            }
        }
        cx.notify();
    }

    /// 导出当前选中的形态；手账来源在写出前复查锁与 `journal_lock_epoch`（DESIGN §5）。
    pub(super) fn commit_save_quote_card_export(
        &self,
        export: QuoteCardExport,
        draft: &QuoteCardDraft,
        long_draft: Option<&QuoteLongImageDraft>,
        from_journal: bool,
        path: &std::path::Path,
        expected_lock_epoch: u64,
    ) -> anyhow::Result<()> {
        if from_journal {
            anyhow::ensure!(
                !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
                "{}",
                self.tr(
                    "手账私密锁状态已变更，本次手账书摘卡导出已取消。",
                    "Journal privacy lock state changed; journal quote card export canceled."
                )
            );
        }
        match export {
            QuoteCardExport::Template(template) => {
                quotecard::save_template_pages(
                    draft,
                    template,
                    quotecard::CardRenderOptions {
                        ink: None,
                        paged: true,
                    },
                    path,
                )?;
            }
            QuoteCardExport::LongImage => {
                let long = long_draft.context(self.tr(
                    "长图需要同一本书的 3–8 条划线。",
                    "A long image needs 3–8 highlights from one book.",
                ))?;
                quotecard::save_long_png(long, path)?;
            }
        }
        Ok(())
    }

    pub(super) fn finish_ai_passage(
        &mut self,
        result: anyhow::Result<PassageGenerated>,
        cx: &mut Context<Self>,
    ) {
        if self.store.state.journal_locked || self.echo_ai_rx_lock_epoch != self.journal_lock_epoch
        {
            self.last_discarded_ai_reason =
                Some("passage_discarded:privacy_lock_epoch_mismatch".into());
            return;
        }
        match result {
            Err(error) => self.error = Some(error.to_string()),
            Ok(generated) => {
                let stale_reason =
                    if generated.lock_epoch != self.journal_lock_epoch {
                        Some("passage_discarded:privacy_lock_epoch_mismatch")
                    } else if generated.req_gen != self.echo_ai_req_gen {
                        Some("passage_discarded:stale_request_generation")
                    } else if generated.session != self.session {
                        Some("passage_discarded:session_changed")
                    } else if generated.selection_gen != self.echo_selection_gen {
                        Some("passage_discarded:selection_changed")
                    } else if self.active_book != generated.book_id {
                        Some("passage_discarded:book_switched")
                    } else if self.echo_cfi != generated.cfi
                        || self.echo_input.trim() != generated.original_input
                    {
                        Some("passage_discarded:cfi_or_passage_changed")
                    } else if let Some(book_id) = generated.book_id.as_deref() {
                        match self.build_book_spoiler_context_by_id(book_id) {
                            Ok((_, current_ctx)) => {
                                let current_bound =
                                    self.store.state.books.iter().find(|b| b.id == book_id).map(
                                        |b| ReadPositionKey::from_book_and_ctx(b, &current_ctx),
                                    );
                                if current_bound.as_ref().is_some_and(|cur| {
                                    cur.total_read_chars > 0 && generated.boundary.is_within(cur)
                                }) {
                                    None
                                } else {
                                    Some("passage_discarded:rewound_past_boundary")
                                }
                            }
                            Err(_) => Some("passage_discarded:current_boundary_unverifiable"),
                        }
                    } else {
                        Some("passage_discarded:missing_book_id")
                    };

                if let Some(reason) = stale_reason {
                    self.last_discarded_ai_reason = Some(reason.into());
                    cx.notify();
                    return;
                }

                self.echo = Some(generated.result.clone());
                let location = generated
                    .book_id
                    .as_ref()
                    .filter(|id| {
                        glow_core::model::valid_cfi(&generated.cfi)
                            && self.store.state.books.iter().any(|b| &b.id == *id)
                    })
                    .map(|id| Location {
                        book_id: id.clone(),
                        cfi: generated.cfi.clone(),
                    });
                match self.store.record(
                    "selection",
                    generated.passage,
                    None,
                    generated.result,
                    location,
                ) {
                    Ok(()) => {
                        self.echo_saved = true;
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("AI 共读已生成，但日记保存失败：{error}"));
                    }
                }
            }
        }
        cx.notify();
    }
    pub(super) fn refresh_echo_memories(
        &mut self,
        expected_selection_gen: u64,
        expected_lock_epoch: u64,
    ) {
        if self.echo_selection_gen != expected_selection_gen
            || self.journal_lock_epoch != expected_lock_epoch
        {
            return;
        }
        let normalized_input = self.echo_input.trim().to_owned();
        if normalized_input.is_empty() {
            self.echo_memories.clear();
            self.echo_memory_state = EchoMemoryLookupState::ZeroHits;
            return;
        }
        let journal_locked = self.store.state.journal_locked;
        let active_book_id = self.active_book.clone();
        match self.store.recall_related_memories_for_book(
            &normalized_input,
            12,
            active_book_id.as_deref(),
        ) {
            Err(err) => {
                self.echo_memories.clear();
                self.echo_memory_state = EchoMemoryLookupState::Failed(err.to_string());
            }
            Ok(raw_hits) => {
                let mut candidates: Vec<(usize, MemoryHit)> = raw_hits
                    .into_iter()
                    .filter(|hit| {
                        if hit.excerpt.trim() == normalized_input {
                            return false;
                        }
                        if journal_locked && hit.kind == "journal" {
                            return false;
                        }
                        if hit.kind == "journal"
                            && self.is_journal_entry_pending_delete(&hit.entry_id)
                        {
                            return false;
                        }
                        if hit.kind == "highlight"
                            && active_book_id.is_some()
                            && active_book_id.as_deref() == hit.book_id.as_deref()
                        {
                            return false;
                        }
                        if hit.kind == "journal" {
                            let Some(entry) = self
                                .store
                                .state
                                .journal
                                .iter()
                                .find(|e| e.id == hit.entry_id)
                            else {
                                return false;
                            };
                            if entry.kind != "ticket"
                                && entry.input.trim().is_empty()
                                && echo::real_journal_reply(entry).is_none()
                            {
                                return false;
                            }
                        }
                        true
                    })
                    .filter_map(|mut hit| {
                        // Sanitize any legacy note field on journal hits if it was a demo template
                        if hit.kind == "journal"
                            && let Some(entry) = self
                                .store
                                .state
                                .journal
                                .iter()
                                .find(|e| e.id == hit.entry_id)
                        {
                            hit.note = echo::real_journal_reply(entry).map(str::to_owned);
                            if entry.kind == "ticket" {
                                hit.excerpt = echo::ticket_primary_excerpt(entry)
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| {
                                        echo::clean_ticket_title_parts(
                                            entry,
                                            self.locale().is_english(),
                                        )
                                        .0
                                    });
                            }
                        }
                        let shared = Self::shared_memory_terms(
                            &normalized_input,
                            &hit.excerpt,
                            hit.note.as_deref(),
                        );
                        if shared.is_empty() {
                            None
                        } else {
                            Some((shared.len(), hit))
                        }
                    })
                    .collect();
                candidates.sort_by(|(cnt_a, a), (cnt_b, b)| {
                    cnt_b
                        .cmp(cnt_a)
                        .then_with(|| {
                            a.score
                                .partial_cmp(&b.score)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .then_with(|| b.created_at.cmp(&a.created_at))
                        .then_with(|| a.entry_id.cmp(&b.entry_id))
                });
                self.echo_memories = candidates.into_iter().map(|(_, hit)| hit).take(1).collect();
                self.echo_memory_state = if self.echo_memories.is_empty() {
                    EchoMemoryLookupState::ZeroHits
                } else {
                    EchoMemoryLookupState::Matched
                };
            }
        }
    }

    pub(super) fn finish_journal_entry_ai(
        &mut self,
        entry_id: String,
        req_gen: u64,
        lock_epoch: u64,
        result: anyhow::Result<EchoResult>,
        cx: &mut Context<Self>,
    ) {
        if self.store.state.journal_locked
            || lock_epoch != self.journal_lock_epoch
            || req_gen != self.journal_entry_ai_req_gen
            || self.is_journal_entry_pending_delete(&entry_id)
            || !self.store.state.journal.iter().any(|e| e.id == entry_id)
        {
            self.last_discarded_ai_reason = Some("stale_or_locked_journal_entry_ai".into());
            if self
                .journal_entry_ai_pending
                .as_ref()
                .is_some_and(|p| p.req_gen == req_gen)
            {
                self.journal_entry_ai_pending = None;
            }
            cx.notify();
            return;
        }
        self.journal_entry_ai_pending = None;
        match result {
            Err(err) => {
                self.journal_entry_ai_error = Some((entry_id, err.to_string()));
            }
            Ok(mut echo) => {
                echo.demo = false;
                echo.quotes.clear();
                match self.store.update_journal_entry_reply(&entry_id, echo) {
                    Ok(true) => {
                        self.journal_entry_ai_error = None;
                        self.error = None;
                    }
                    Ok(false) => {
                        self.last_discarded_ai_reason = Some("deleted_journal_entry_ai".into());
                    }
                    Err(err) => {
                        self.journal_entry_ai_error = Some((entry_id, err.to_string()));
                    }
                }
            }
        }
        cx.notify();
    }

    pub(super) fn finish_mood(
        &mut self,
        result: anyhow::Result<mood::Generated>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.store.state.journal_locked || self.mood_rx_lock_epoch != self.journal_lock_epoch {
            return;
        }
        match result {
            Err(error) => self.error = Some(error.to_string()),
            Ok(generated) => {
                match mood::try_save_mood_draft(&mut self.store, &mut self.mood_unsaved, generated)
                {
                    Err(error) => {
                        self.error = Some(format!(
                            "回答已生成，但日记保存失败：{error}。请保留当前文字再次点击，重试保存不会重新生成。"
                        ));
                    }
                    Ok(generated) => {
                        if self.mood_input.read(cx).value().trim() == generated.input {
                            self.mood_input
                                .update(cx, |state, cx| state.set_value("", window, cx));
                        }
                        let input = if generated.input.is_empty() {
                            generated.mood
                        } else {
                            generated.input
                        };
                        self.mood_reply = Some((input, generated.result));
                        self.error = None;
                        cx.on_next_frame(window, |_, _, cx| {
                            cx.notify();
                        });
                    }
                }
            }
        }
        cx.notify();
    }

    pub(super) fn apply_picked_theme_asset(
        &mut self,
        kind: &str,
        path: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let mut t = self.read_fields(cx)?;
        self.store.copy_theme_asset(&mut t, kind, path)?;
        self.fill_fields(&t, window, cx);
        self.draft = Some(t);
        Ok(())
    }

    pub(super) fn hide(&self, cx: &mut App) {
        if let Some(view) = &self.webview {
            view.update(cx, |v, _| v.hide());
        }
        self.park_radio_webview(cx);
    }
    pub(super) fn begin_import(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() {
            self.busy = false;
            return;
        }
        self.busy = true;
        self.notice = Some(
            self.tr(
                "正在整理书页，请稍候…",
                "Preparing book pages, please wait…",
            )
            .into(),
        );
        let task = cx.background_executor().spawn(async move {
            let total = paths.iter().try_fold(0u64, |total, path| {
                fs::metadata(path).map(|m| total.saturating_add(m.len()))
            });
            if total.is_ok_and(|size| size > glow_core::library::MAX_ARCHIVE) {
                return vec![Err(anyhow::anyhow!(
                    "一次导入的文件总量不能超过 100 MB，请分批导入"
                ))];
            }
            paths
                .into_iter()
                .map(|path| glow_core::library::prepare_book(&path, None))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let prepared = task.await;
            let _ = this.update(cx, |this, cx| {
                let mut errors = Vec::new();
                let mut count = 0;
                for book in prepared {
                    match book.and_then(|b| this.store.commit_book(b, false)) {
                        Ok(_) => count += 1,
                        Err(e) => errors.push(e.to_string()),
                    }
                }
                this.busy = false;
                this.notice = Some(format!("已整理 {count} 本书，随时可以开始。"));
                this.error = if errors.is_empty() {
                    None
                } else {
                    Some(errors.join("；"))
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl ReadingApp {
    /// 跳转到 `target`（CFI 或 href），并让书页在到达处把 `pulse` 文本脉冲一次。
    ///
    /// 抽屉默认照旧收起；唯一例外是**宽窗下的搜索抽屉**：正文仍在抽屉旁边，命中跳转后抽屉保持
    /// 打开，读者可以连续点下一条命中（同一 1.5s 淡出窗口内的第二次带脉冲跳转因此可达）。窄窗
    /// 抽屉会替换正文区域（DESIGN §2.2「容量」），仍收起抽屉让跳转结果可见。
    pub(super) fn locate_with_pulse(
        &mut self,
        target: String,
        pulse: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let pulse = pulse
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        self.send(
            if target.starts_with("epubcfi(") {
                BridgeCommand::Locate {
                    cfi: Some(target),
                    href: None,
                    pulse,
                }
            } else {
                BridgeCommand::Locate {
                    cfi: None,
                    href: Some(target),
                    pulse,
                }
            },
            cx,
        );
        if !self.keeps_drawer_open_on_locate(window) {
            self.drawer.clear();
        }
    }

    /// 跳转后是否保留当前抽屉：只有宽窗（正文与抽屉并排）下的搜索抽屉保持打开。
    fn keeps_drawer_open_on_locate(&self, window: &Window) -> bool {
        self.drawer == "search" && !self.is_narrow_reader(window)
    }

    /// 与 `act(Action::Locate(..))` 同构的跳转，但可以带上脉冲文本（搜索命中 / 书签）。
    pub(super) fn act_locate_with_pulse(
        &mut self,
        target: String,
        pulse: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.error = None;
        self.modal_error = None;
        self.notice = None;
        self.notice_set_at = None;
        self.locate_with_pulse(target, pulse, window, cx);
        self.schedule_next_deadline_wakeup(window, cx);
        cx.notify();
    }

    /// 重逢明信片跳转的脉冲文本：只有目标正好是当前明信片的（书, CFI）时才返回卡片摘录。
    pub(super) fn postcard_pulse_for(&self, book_id: &str, cfi: &str) -> Option<String> {
        if !glow_core::model::valid_cfi(cfi) {
            return None;
        }
        let (quote, _, target, _) = self.daily_rediscovery()?;
        let (target_book, target_cfi) = target?;
        (target_book == book_id && target_cfi == cfi)
            .then(|| quote.trim().to_owned())
            .filter(|quote| !quote.is_empty())
    }

    /// 书页就绪后补发一次带脉冲的 `locate`；无论是否发出都清空待发脉冲。
    fn flush_pending_locate_pulse(&mut self, cx: &mut Context<Self>) {
        let Some(pulse) = self.pending_locate_pulse.take() else {
            return;
        };
        let Some(book_id) = self.active_book.clone() else {
            return;
        };
        let Some(cfi) = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .and_then(|b| b.location.as_ref())
            .map(|location| location.cfi.clone())
        else {
            return;
        };
        // 仍是同一封明信片才脉冲：其它 open 路径不会被残留脉冲污染。
        if self.postcard_pulse_for(&book_id, &cfi).as_deref() != Some(pulse.as_str()) {
            return;
        }
        self.send(
            BridgeCommand::Locate {
                cfi: Some(cfi),
                href: None,
                pulse: Some(pulse),
            },
            cx,
        );
    }
}

/// 已格式化的引文以 `「` 或 `“` 开头（`web/src/reader.ts::formatExcerpt` 的产物）。
fn is_formatted_quote(text: &str) -> bool {
    text.starts_with('「') || text.starts_with('\u{201C}')
}

/// 剪贴板文本：Web 侧已格式化的引文原样复制，裸摘录才补一层引号与书名出处。
pub(super) fn copy_excerpt_payload(text: &str, title: &str, en: bool) -> String {
    let body = text.trim();
    if is_formatted_quote(body) {
        return body.to_owned();
    }
    if en {
        format!("\"{body}\"\n· {title}")
    } else {
        format!("“{body}”\n· 《{title}》")
    }
}

/// CFI 所在段落的键：范围 CFI 取第一个逗号之前的父路径，点 CFI 取最后一个 `/` 之前的父路径。
fn cfi_paragraph_key(cfi: &str) -> &str {
    let head = cfi.split(',').next().unwrap_or(cfi).trim();
    let head = head.strip_suffix(')').unwrap_or(head);
    match head.rfind('/') {
        Some(idx) if head[idx + 1..].contains(':') => &head[..idx],
        _ => head,
    }
}

/// 书签跳转的脉冲文本：书签只存标签与位置，所以取落在同一位置上的划线原文。
pub(super) fn bookmark_pulse_text(book: &glow_core::Book, cfi: &str) -> Option<String> {
    let key = cfi_paragraph_key(cfi);
    book.highlights
        .iter()
        .find(|highlight| highlight.cfi == cfi || cfi_paragraph_key(&highlight.cfi) == key)
        .map(|highlight| highlight.text.trim().to_owned())
        .filter(|text| !text.is_empty())
}
