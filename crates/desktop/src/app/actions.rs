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
        if let Some(result) = self.echo_ai_rx.as_ref().map(|rx| rx.try_recv()) {
            match result {
                Ok(result) => {
                    self.echo_ai_rx = None;
                    self.finish_ai_passage(result, cx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.echo_ai_rx = None;
                    self.error = Some("AI 共读任务已中断，可以稍后重试。".into());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(started) = self.breathing_started {
            let finished = started.elapsed() >= Duration::from_secs(60);
            if finished {
                self.breathing_started = None;
                if self.has_visible_companion() {
                    let origin = self.pet_celebration_origin(window);
                    self.motion
                        .trigger_pet_celebration(origin, self.theme().reduced_motion);
                }
                self.notice = Some("已完成 1 分钟 4-7-8 呼吸放松，愿此刻慢下来。".into());
            }
            if finished || (self.page == Page::Journal && self.breathing_visible()) {
                cx.notify();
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
                if self.has_visible_companion() {
                    let origin = self.pet_celebration_origin(window);
                    self.motion
                        .trigger_pet_celebration(origin, self.theme().reduced_motion);
                }
                self.notice = Some(format!(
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
                    self.notice = Some(format!(
                        "静读计时已满 {mins} 分钟，声音已轻声渐弱淡出，晚安。"
                    ));
                }
                cx.notify();
            } else {
                if self.store.state.tts.sleep_with_timer {
                    let remaining = total_secs.saturating_sub(elapsed_secs);
                    if remaining <= 60 {
                        let fade = (remaining as f32 / 60.0).clamp(0.08, 1.0);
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
                if self.last_focus_timer_sec != Some(remaining_secs) {
                    self.last_focus_timer_sec = Some(remaining_secs);
                    cx.notify();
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
        if changed {
            cx.notify();
        }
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
    fn bridge_highlight(highlight: &glow_core::Highlight) -> BridgeHighlight {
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
                self.spoilers
                    .retain(|flag| !flag.starts_with("__reunion_eligible:"));
                if let Some(book) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    && Self::book_away_over_72h(book)
                {
                    self.spoilers
                        .insert(format!("__reunion_eligible:{}", book.id));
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
                #[cfg(feature = "smoke-test")]
                {
                    self.smoke_location_seq = self.smoke_location_seq.wrapping_add(1);
                }
                if let Some(book) = self
                    .store
                    .state
                    .books
                    .iter_mut()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                {
                    book.location = Some(Location {
                        book_id: book.id.clone(),
                        cfi,
                    });
                    if let Some(progress) = progress {
                        book.progress = Some(progress.clamp(0.0, 1.0));
                    }
                    if !chapter.is_empty() {
                        book.chapter = Some(chapter);
                    }
                    book.updated_at = Some(glow_core::model::now());
                    self.dirty = true;
                }
            }
            BridgeEvent::Echo { text, cfi } => {
                let result = echo::passage_echo(&text);
                let normalized_input = text.trim().to_owned();
                let journal_locked = self.store.state.journal_locked;
                let active_book_id = self.active_book.clone();
                let mut candidates: Vec<(usize, MemoryHit)> = self
                    .store
                    .recall_related_memories(&normalized_input, 12)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|hit| {
                        hit.excerpt.trim() != normalized_input
                            && (!journal_locked || hit.kind != "journal")
                            && !(hit.kind == "highlight"
                                && active_book_id.is_some()
                                && active_book_id.as_deref() == hit.book_id.as_deref())
                    })
                    .filter_map(|hit| {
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
                self.echo_input = text;
                self.echo_cfi = cfi;
                self.echo = Some(result);
                self.echo_saved = false;
                self.echo_ai_rx = None;
                self.highlight_note_target = None;
                self.drawer = "echo".into();
                self.drawer_opened_at = Instant::now();
                self.spoilers.retain(|flag| {
                    flag.starts_with("__reunion_eligible:") || flag == "__reader_tools_open"
                });
            }
            BridgeEvent::Footnote { text, cfi: _ } => {
                let term = text.trim().to_owned();
                self.footnote_dict = dictionary::lookup(&term);
                self.footnote_term = term;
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
                let excerpt = if en {
                    format!("\"{}\"\n· {}", text.trim(), title)
                } else {
                    format!("“{}”\n· 《{}》", text.trim(), title)
                };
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
                text: _,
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
                } else if !self.drawer.is_empty() {
                    self.drawer.clear();
                    self.spoilers.remove("__echo_ai_preview");
                    self.spoilers.remove("__echo_footnote_open");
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
            BridgeEvent::Selection { .. }
            | BridgeEvent::Palette {}
            | BridgeEvent::ZenAction { .. } => {}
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
                | Action::ToggleThemePopover
                | Action::CloseThemePopover
                | Action::OpenBookMenu(_)
                | Action::CloseBookMenu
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
                        self.open(&book_id, window, cx)?;
                        return Ok(());
                    }
                    self.page = Page::Shelf;
                    self.shelf_tab = ShelfTab::Catalog;
                    self.notice = Some("书架上还没有书，从微光公版馆挑一本翻开吧。".into());
                    return Ok(());
                }
                let was_previewing = self.preview.is_some();
                let leaving_radio = self.page == Page::Radio && page != Page::Radio;
                let entering_radio = page == Page::Radio && self.page != Page::Radio;
                let changed_page = self.page != page;
                self.page = page.clone();
                if page == Page::Reader {
                    self.reader_sidebar_open = false;
                }
                if leaving_radio {
                    self.park_radio_webview(cx);
                    self.radio_webview_was_visible = false;
                    if self.radio_webview_ready {
                        self.send_radio(RadioBridgeCommand::SetActive { active: false }, cx);
                    }
                }
                self.preview = None;
                self.draft = None;
                self.theme_draft_baseline = None;
                self.theme_editor_confirm_discard = false;
                if matches!(
                    self.active_modal,
                    Some(
                        ActiveModal::ThemeSwitcher
                            | ActiveModal::BookMenu(_)
                            | ActiveModal::ThemeEditor
                    )
                ) {
                    self.close_modal(window, cx);
                }
                if changed_page {
                    self.page_transition_at = Instant::now();
                }
                self.radio_dial_dragging = false;
                self.radio_drag_mhz = None;
                self.radio_vol_dragging = false;
                self.install_native_theme(cx);
                if was_previewing && self.opened {
                    self.configure(cx);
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
                    if !self.is_radio_webview_ready_visible()
                        && ((self.radio_status.playing && !self.radio_status.paused)
                            || self.store.state.radio.lamp_mode != "steady")
                    {
                        self.schedule_motion_frame(window, cx);
                    }
                }
                self.save();
            }
            Action::Import => {
                self.hide(cx);
                self.busy = true;
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("选择要带回家的书或文档")
                    .add_filter(
                        "支持格式 (EPUB / PDF / MD / DOCX / HTML / TXT)",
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
            Action::Open(id) => self.open(&id, window, cx)?,
            Action::OpenAt(target) => {
                let (id, cfi) = *target;
                if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == id) {
                    book.location = Some(Location {
                        book_id: id.clone(),
                        cfi,
                    });
                }
                self.open(&id, window, cx)?;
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
                        ConfirmAction::ClearJournal => {
                            self.store.edit_journal(Vec::clear)?;
                            self.set_notice(
                                self.tr("已清空全部私人手账。", "Cleared all journal entries."),
                            );
                        }
                        ConfirmAction::DeleteJournalEntry(id) => {
                            self.store
                                .edit_journal(|entries| entries.retain(|entry| entry.id != id))?;
                            self.set_notice(self.tr("已删除该篇手账。", "Journal entry deleted."));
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
                if self.page == Page::Reader && self.active_modal.is_none() {
                    self.send(BridgeCommand::Prev {}, cx);
                }
            }
            Action::Next => {
                if self.page == Page::Reader && self.active_modal.is_none() {
                    self.send(BridgeCommand::Next {}, cx);
                }
            }
            Action::Focus => {
                self.focus_mode = !self.focus_mode;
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
                let current = self
                    .store
                    .state
                    .reader_font_size
                    .unwrap_or_else(|| self.theme().font_size);
                self.store.state.reader_font_size =
                    Some((current + delta as f32).clamp(14.0, 36.0));
                self.configure(cx);
                self.save();
            }
            Action::TypeLeading(delta) => {
                let current = self
                    .store
                    .state
                    .reader_line_height
                    .unwrap_or_else(|| self.theme().line_height);
                let next = (current + delta as f32 * 0.1).clamp(1.3, 2.6);
                self.store.state.reader_line_height = Some((next * 10.0).round() / 10.0);
                self.configure(cx);
                self.save();
            }
            Action::TypeWidth(delta) => {
                let current = self
                    .store
                    .state
                    .reader_width
                    .unwrap_or_else(|| self.theme().width);
                self.store.state.reader_width =
                    Some((current as i32 + delta as i32 * 40).clamp(400, 1100) as u32);
                self.configure(cx);
                self.save();
            }
            Action::ToggleWarmFilter => {
                self.store.state.warm_filter = !self.store.state.warm_filter;
                self.configure(cx);
                self.save();
                self.notice = Some(if self.store.state.warm_filter {
                    self.tr("已开启夜间暖光护眼滤镜。", "Warm eye-care tint enabled.")
                        .into()
                } else {
                    self.tr("已关闭暖光护眼滤镜。", "Warm eye-care tint disabled.")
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
                let book_id = self
                    .active_book
                    .clone()
                    .context("请先打开一本可以划线的书")?;
                anyhow::ensure!(!self.echo_cfi.is_empty(), "请先选择一段文字");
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
                    // Step 1: Associate note with existing highlight (reusing ID & color) or create amber highlight
                    let synced_hl = if let Some(prev) = existing_hl {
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
                        self.store
                            .update_highlight(&book_id, &prev.id, None, Some(Some(merged_note)))?
                            .unwrap_or(prev)
                    } else {
                        let (hl, _) = self.store.add_highlight_styled(
                            &book_id,
                            self.echo_input.clone(),
                            self.echo_cfi.clone(),
                            Some("amber".into()),
                            Some(note_text.clone()),
                        )?;
                        hl
                    };
                    self.send(
                        BridgeCommand::Highlight {
                            highlight: Self::bridge_highlight(&synced_hl),
                        },
                        cx,
                    );
                    // Step 2: Re-check lock & safely APPEND to Journal draft without overwriting unsaved text
                    anyhow::ensure!(
                        !self.store.state.journal_locked,
                        "{}",
                        self.tr(
                            "批注已保存，解锁手账后可继续追加草稿。",
                            "Note saved; unlock journal to append to draft."
                        )
                    );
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
                }
            }
            Action::CancelHighlightNote => {
                self.highlight_note_target = None;
            }
            Action::DeleteHighlight(id) => {
                let Some(book_id) = self.active_book.clone() else {
                    return Ok(());
                };
                if self.highlight_note_target.as_deref() == Some(id.as_str()) {
                    self.highlight_note_target = None;
                }
                if let Some(highlight) = self.store.remove_highlight(&book_id, &id)? {
                    self.send(BridgeCommand::Unhighlight { cfi: highlight.cfi }, cx);
                    self.notice = Some("已删除这条划线，书页内容不受影响。".into());
                }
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
                let echo = self.echo.clone().context("当前没有可保存的回响")?;
                anyhow::ensure!(!self.echo_saved, "这条回响已经存入私人日记了");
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
                if self.echo_ai_rx.is_some() {
                    return Ok(());
                }
                self.spoilers.remove("__echo_ai_preview");
                let passage = self.echo_input.trim().to_owned();
                anyhow::ensure!(!passage.is_empty(), "请先在书中选中一段文字");
                let book_id = self.active_book.clone();
                let cfi = self.echo_cfi.clone();
                let base_title = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == book_id.as_ref())
                    .map(|b| b.title.clone())
                    .unwrap_or_else(|| "微光藏书".into());
                // Strictly enforce spoiler-safe cutoff up to current reading progress
                let spoiler_bounded_title = match self.build_active_book_spoiler_context() {
                    Ok((_, ctx)) => format!(
                        "{base_title}（已读至「{}」{}%，后续 {} 章已截断严禁剧透）",
                        ctx.cutoff_chapter_title, ctx.progress_percent, ctx.skipped_future_chapters
                    ),
                    Err(_) => base_title.clone(),
                };
                let worker = self.echo_ai_worker;
                let use_custom = self.is_custom_mood_worker()
                    || !std::ptr::eq(worker as *const (), mood::generate_passage as *const ());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (sender, receiver) = mpsc::channel();
                self.echo_ai_rx = Some(receiver);
                std::thread::spawn(move || {
                    let generated = if use_custom {
                        worker(&passage, &base_title)
                    } else {
                        mood::generate_passage_with_settings(
                            &ai_settings,
                            &secrets,
                            &passage,
                            &spoiler_bounded_title,
                        )
                    };
                    let outcome = generated.map(|result| PassageGenerated {
                        book_id,
                        passage,
                        cfi,
                        result,
                    });
                    let _ = sender.send(outcome);
                });
            }
            Action::CancelAiPassage => {
                self.echo_ai_rx = None;
                self.notice = Some("已停止等待 AI 段落共读。已发出的请求可能仍会计费。".into());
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
                    && let Some(location) = self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| b.id == book_id)
                        .and_then(|b| b.location.clone())
                    && self.store.add_bookmark(&book_id, location)?
                {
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
            Action::Locate(target) => {
                self.send(
                    if target.starts_with("epubcfi(") {
                        BridgeCommand::Locate {
                            cfi: Some(target),
                            href: None,
                        }
                    } else {
                        BridgeCommand::Locate {
                            cfi: None,
                            href: Some(target),
                        }
                    },
                    cx,
                );
                self.drawer.clear();
            }
            Action::CloseEcho => {
                self.highlight_note_target = None;
                self.spoilers.remove("__echo_ai_preview");
                self.spoilers.remove("__echo_footnote_open");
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
                self.notice = Some("已停止等待，文字已保留。已发出的请求可能仍会计费。".into());
            }
            Action::SubmitMood => {
                if self.mood_rx.is_some() {
                    return Ok(());
                }
                let text = self.mood_input.read(cx).value().trim().to_string();
                anyhow::ensure!(text.chars().count() <= 1000, "心情文字请控制在 1000 字以内");
                if let Some(generated) =
                    mood::take_matching_draft(&mut self.mood_unsaved, &text, &self.mood)
                {
                    self.finish_mood(Ok(generated), window, cx);
                    return Ok(());
                }
                let selected_mood = self.mood.clone();
                let worker = self.mood_worker;
                let use_custom = self.is_custom_mood_worker()
                    || !std::ptr::eq(worker as *const (), mood::generate as *const ());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (sender, receiver) = mpsc::channel();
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
                if self.breathing_started.is_some() {
                    self.breathing_started = None;
                    self.journal_breathing_open = false;
                    self.notice = Some(
                        self.tr(
                            "已结束呼吸引导，随时可以再坐一会儿。",
                            "Breathing guide ended. Return whenever you need a pause.",
                        )
                        .into(),
                    );
                } else {
                    self.journal_breathing_open = true;
                    self.breathing_started = Some(Instant::now());
                    self.schedule_motion_frame(window, cx);
                    self.notice = Some(
                        self.tr(
                            "已开启 4-7-8 呼吸光环：吸气 4 秒 · 屏息 7 秒 · 呼气 8 秒。",
                            "4-7-8 breathing started: Inhale 4s · Hold 7s · Exhale 8s.",
                        )
                        .into(),
                    );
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
                let elapsed_mins = self
                    .focus_timer_started
                    .take()
                    .map(|started| (started.elapsed().as_secs() / 60) as u32)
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
                } else {
                    self.set_notice(self.tr("已结束本次静读计时。", "Focus timer stopped."));
                }
            }
            Action::Favorite(id) => {
                self.store.edit_journal(|entries| {
                    if let Some(entry) = entries.iter_mut().find(|entry| entry.id == id) {
                        entry.favorite = !entry.favorite;
                    }
                })?;
            }
            Action::DeleteEntry(id) => {
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::DeleteJournalEntry(id)),
                    window,
                    cx,
                );
            }
            Action::ClearJournal => {
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::ClearJournal),
                    window,
                    cx,
                );
            }
            Action::ShelfFilter(filter) => self.shelf_filter = filter,
            Action::NextRediscovery => {
                self.rediscovery_offset = self.rediscovery_offset.wrapping_add(1);
            }
            Action::JournalFilter(filter) => self.journal_filter = filter,
            Action::ExportJournalMarkdown => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "手账私密遮罩已开启，请先解锁手账后再导出"
                );
                anyhow::ensure!(
                    !self.store.state.journal.is_empty(),
                    "日记还是空的，先留下几条回响吧"
                );
                self.hide(cx);
                let markdown = format_journal_markdown(&self.store.state.journal);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("导出微光手账 (Markdown)")
                    .set_file_name("微光手账.md")
                    .add_filter("Markdown", &["md"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match glow_core::store::atomic_write(&path, markdown.as_bytes()) {
                                Ok(()) => this.set_notice("已导出为 Markdown 手账文件。"),
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::OpenQuoteCard(draft) => {
                self.open_modal(ActiveModal::QuoteCard(*draft), window, cx);
            }
            Action::QuoteCardStyle(style) => {
                if let Some(card) = self.active_quote_card_mut() {
                    card.style = style;
                }
            }
            Action::SaveQuoteCardPng => {
                let draft = self
                    .active_quote_card()
                    .cloned()
                    .context("请先选择要生成的书摘")?;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("保存高清微光书摘卡")
                    .set_file_name("微光书摘卡.png")
                    .add_filter("PNG 图片", &["png"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let res = quotecard::save_png(&draft, &path);
                        let _ = this.update(cx, |this, cx| {
                            match res {
                                Ok(()) => {
                                    this.set_notice("微光书摘卡已保存为高清 PNG 图片。");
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
                if let Some(card) = self.active_quote_card().cloned() {
                    let mut text =
                        format!("“{}”\n—— {}", card.text.trim(), card.attribution.trim());
                    if let Some(note) = card
                        .note
                        .as_deref()
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                    {
                        text.push_str(&format!("\n批注：{note}"));
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    self.set_notice("已复制书摘文字到剪贴板。");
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
                glow_core::theme::validate(&t)?;
                self.preview = Some(t);
                self.install_native_theme(cx);
                self.configure(cx);
            }
            Action::SaveTheme => {
                let t = self.read_fields(cx)?;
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
                self.notice = Some("主题已经保存。".into());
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
                    .set_title("选择微光主题包")
                    .add_filter("微光主题", &["glowtheme"]);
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
                    .set_title("导出一个微光主题")
                    .set_file_name("我的微光.glowtheme");
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.export_theme(&theme, &path) {
                                Ok(()) => {
                                    this.set_notice("已导出主题包，不包含书籍和日记。");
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
                        .set_title("导出一个微光主题")
                        .set_file_name(format!("{}.glowtheme", t.name));
                    cx.spawn_in(window, async move |this, cx| {
                        if let Some(handle) = dialog.save_file().await {
                            let path = handle.path().to_owned();
                            let _ = this.update(cx, |this, cx| {
                                match this.store.export_theme(&t, &path) {
                                    Ok(()) => {
                                        this.set_notice("已导出主题包，不包含书籍和日记。");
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
                    .set_title("选择主题素材")
                    .add_filter("主题素材", &extensions);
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
            Action::PetInteract(origin) => {
                let reduced = self.theme().reduced_motion;
                let is_prism = self.is_prism();
                let whisper = self.motion.trigger_pet(origin, reduced);
                self.motion.on_click(origin, reduced, is_prism);
                self.notice = Some(whisper.into());
                self.schedule_motion_frame(window, cx);
            }
            Action::RevealSpoiler(id) => match id.as_str() {
                "__reader_tools_toggle" => {
                    if !self.spoilers.remove("__reader_tools_open") {
                        self.spoilers.insert("__reader_tools_open".into());
                    } else {
                        self.zen_reveal_top = false;
                    }
                }
                "__echo_ai_preview_close" => {
                    self.spoilers.remove("__echo_ai_preview");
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
            Action::ToggleThemePopover => {
                if self.is_theme_popover_open() {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::ThemeSwitcher, window, cx);
                }
            }
            Action::CloseThemePopover => {
                self.close_modal(window, cx);
            }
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
            Action::ToggleReaderTools => {
                self.drawer = if self.drawer == "tools" { "" } else { "tools" }.into();
                if !self.drawer.is_empty() {
                    self.drawer_opened_at = Instant::now();
                }
            }
            Action::ToggleShowCompanions => {
                self.store.state.show_companions = !self.store.state.show_companions;
                self.save();
                self.notice = Some(
                    if self.store.state.show_companions {
                        "已开启陪伴小宠彩蛋。"
                    } else {
                        "已收起陪伴小宠，界面回归纯净。"
                    }
                    .into(),
                );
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
    pub(super) fn finish_ai_passage(
        &mut self,
        result: anyhow::Result<PassageGenerated>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Err(error) => self.error = Some(error.to_string()),
            Ok(generated) => {
                let same_passage = self.echo_input.trim() == generated.passage;
                if same_passage {
                    self.echo = Some(generated.result.clone());
                }
                if self.store.state.journal_locked {
                    self.error = None;
                    cx.notify();
                    return;
                }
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
                        if same_passage {
                            self.echo_saved = true;
                        }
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
    pub(super) fn finish_mood(
        &mut self,
        result: anyhow::Result<mood::Generated>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
        self.notice = Some("正在整理书页，请稍候…".into());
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
