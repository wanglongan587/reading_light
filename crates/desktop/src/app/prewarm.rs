//! Predictive reader prewarm.
//!
//! Opening a book means: create a WebView2 instance, parse the EPUB, inflate the target
//! chapter, lay it out and settle fonts. Doing all of that *after* the click is what makes the
//! reader feel slow. This module moves the work ahead of the click: while the shelf is idle we
//! spin up the reader session for the book the user is most likely to open next and let it
//! finish opening in the background. A click on that book then only has to show the already
//! rendered page.
//!
//! Invariants preserved:
//! - one book per WebView (the payload `OnceLock` is still written exactly once);
//! - the prewarmed session never writes reading state and never renders to the screen;
//! - if anything about the prediction is stale (different book, changed file, missing session)
//!   the normal open path runs unchanged.

// The prewarm pipeline is Windows/WebView2-only and inert under `cfg(test)`.
#![cfg_attr(test, allow(dead_code))]

use super::*;
use resume::BookSource;

/// A reader session that is opening a book in the background, ahead of the user's click.
pub(super) struct ReaderPrewarm {
    pub(super) book_id: String,
    pub(super) source: Option<BookSource>,
    pub(super) session: String,
    pub(super) rx: mpsc::Receiver<String>,
    pub(super) view: Option<Entity<WebView>>,
    pub(super) ready: bool,
    pub(super) opened: bool,
    pub(super) last_event: u64,
    /// Events already consumed while prewarming, replayed into the live session on adopt.
    pub(super) buffered: Vec<String>,
    pub(super) sent_config: Option<(BridgeTheme, ReaderMode)>,
    pub(super) started_at: Instant,
}

impl ReaderPrewarm {
    pub(super) fn matches(&self, id: &str, source: &Option<BookSource>) -> bool {
        self.book_id == id && &self.source == source
    }
}

impl ReadingApp {
    /// The book the user is most likely to open next: the continue-reading card first,
    /// then the most recently read book, then the first book on the shelf.
    pub(super) fn predicted_book_id(&self) -> Option<String> {
        // Pointer intent only wins once it has rested on a card, and never while another
        // book's session is still opening (a stray pointer must not steal the slot).
        if let Some((id, at)) = &self.hovered_book
            && at.elapsed() >= Duration::from_millis(250)
            && self.store.state.books.iter().any(|b| &b.id == id)
            && !self
                .reader_prewarm
                .as_ref()
                .is_some_and(|p| !p.opened && &p.book_id != id)
        {
            return Some(id.clone());
        }
        if let Some((_, book)) = self.current_study_resume_book() {
            return Some(book.id.clone());
        }
        self.store
            .state
            .last_book
            .clone()
            .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
            .or_else(|| self.store.state.books.first().map(|b| b.id.clone()))
    }

    pub(super) fn prewarm_enabled(&self) -> bool {
        if cfg!(test) || self.is_smoke() {
            return false;
        }
        !matches!(
            std::env::var("GLOW_PREWARM").ok().as_deref(),
            Some("0") | Some("off") | Some("false")
        )
    }

    /// Start (or continue) the background open for the predicted book.
    pub(super) fn maybe_prewarm_reader(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(all(target_os = "windows", not(test)))]
        {
            if !self.prewarm_enabled()
                || self.page != Page::Shelf
                || self.reader_shell.is_some()
                || !self.store.state.privacy_seen
                || !self.is_window_foreground_visible()
            {
                return;
            }
            let Some(book_id) = self.predicted_book_id() else {
                return;
            };
            // A live session for this same book already resumes in one frame: no need to warm.
            if self.active_book.as_deref() == Some(book_id.as_str()) && self.webview.is_some() {
                return;
            }
            // Already warming exactly this book (its WebView may still be building): nothing to do.
            if self
                .reader_prewarm
                .as_ref()
                .is_some_and(|p| p.book_id == book_id)
            {
                return;
            }
            // A prewarm for another book would only hold a WebView open for nothing: swap it.
            if self.reader_prewarm.is_some() {
                self.discard_prewarm(cx);
            }
            if self.store.state.books.iter().all(|b| b.id != book_id) {
                return;
            }
            // Bounded churn: a new WebView at most every 1.2s, and never a retry storm after
            // a failed or timed-out attempt.
            if self
                .prewarm_last_failure
                .as_ref()
                .is_some_and(|(id, at)| id == &book_id && at.elapsed() < Duration::from_secs(60))
            {
                return;
            }
            if self
                .prewarm_last_attempt
                .as_ref()
                .is_some_and(|(_, at)| at.elapsed() < Duration::from_millis(1200))
            {
                return;
            }
            let path = self
                .store
                .root
                .join("books")
                .join(&book_id)
                .join("book.epub");
            let Some(source) = BookSource::read(&path, &book_id) else {
                return;
            };
            let Ok(raw_handle) =
                wry::raw_window_handle::HasWindowHandle::window_handle(window).map(|h| h.as_raw())
            else {
                return;
            };
            let (tx, rx) = mpsc::sync_channel(128);
            let payload = platform::ReaderPayload::default();
            let root = self.store.root.clone();
            let on_ipc = self.event_wakeup.notifier_fn();
            let boot_theme = self.reader_boot_theme();
            let session = self.next_reader_session();
            let target = session.clone();
            let payload_for_build = payload.clone();
            self.record_perf_open("prewarm_begin", Some(&book_id));
            let prewarm = ReaderPrewarm {
                book_id: book_id.clone(),
                source: Some(source),
                session: session.clone(),
                rx,
                view: None,
                ready: false,
                opened: false,
                last_event: 0,
                buffered: Vec::new(),
                sent_config: None,
                started_at: Instant::now(),
            };
            self.reader_prewarm = Some(prewarm);
            self.prewarm_last_attempt = Some((book_id.clone(), Instant::now()));
            cx.spawn_in(window, async move |this, cx| {
                futures_timer::Delay::new(Duration::ZERO).await;
                // Reading the book off the UI thread keeps the shelf frame budget intact.
                let Ok(bytes) = std::fs::read(&path) else {
                    let _ = this.update(cx, |app, _| {
                        if app
                            .reader_prewarm
                            .as_ref()
                            .is_some_and(|p| p.session == target)
                        {
                            app.reader_prewarm = None;
                        }
                    });
                    return;
                };
                let _ = payload.set(bytes);
                let built = platform::build_reader_raw(
                    raw_handle,
                    session.clone(),
                    payload_for_build,
                    root,
                    boot_theme,
                    tx,
                    on_ipc,
                )
                .await;
                let _ = this.update_in(cx, |app, window, cx| {
                    let Some(prewarm) = app.reader_prewarm.as_mut() else {
                        return;
                    };
                    if prewarm.session != target {
                        return;
                    }
                    match built {
                        Ok(raw_webview) => {
                            let view = cx.new(|cx| WebView::new(raw_webview, window, cx));
                            // The page must lay out at the real reader size while it is parked,
                            // otherwise showing it later would force a full reflow.
                            let viewport = window.viewport_size();
                            let width = f64::from(viewport.width).max(1.0);
                            let height = f64::from(viewport.height).max(1.0);
                            let _ = view.read(cx).raw().set_bounds(wry::Rect {
                                position: wry::dpi::LogicalPosition::new(0.0, 0.0).into(),
                                size: wry::dpi::LogicalSize::new(width, height).into(),
                            });
                            let _ = view.read(cx).raw().set_visible(false);
                            prewarm.view = Some(view);
                            app.record_perf_open("prewarm_webview", Some(&book_id));
                            cx.notify();
                        }
                        Err(err) => {
                            app.record_perf_open("prewarm_failed", Some(&book_id));
                            tracing_log(&err.to_string());
                            app.prewarm_last_failure = Some((book_id, Instant::now()));
                            app.reader_prewarm = None;
                        }
                    }
                });
            })
            .detach();
        }
        #[cfg(not(all(target_os = "windows", not(test))))]
        {
            let _ = (window, cx);
        }
    }

    /// Drain the prewarmed session's queue and keep it opening in the background.
    pub(super) fn pump_prewarm(&mut self, cx: &mut Context<Self>) {
        #[cfg(all(target_os = "windows", not(test)))]
        {
            let Some(book_id) = self.reader_prewarm.as_ref().map(|p| p.book_id.clone()) else {
                return;
            };
            let mut messages = Vec::new();
            let mut send_open = false;
            let mut timed_out = false;
            let mut opened = false;
            if let Some(prewarm) = self.reader_prewarm.as_mut() {
                for message in prewarm.rx.try_iter().take(64) {
                    messages.push(message);
                }
                for message in &messages {
                    let Ok(envelope) = glow_core::bridge::parse_event(message, &prewarm.session)
                    else {
                        continue;
                    };
                    if envelope.request_id <= prewarm.last_event {
                        continue;
                    }
                    prewarm.last_event = envelope.request_id;
                    match envelope.event {
                        BridgeEvent::Ready {} => {
                            prewarm.ready = true;
                            send_open = true;
                        }
                        BridgeEvent::Opened {} => {
                            prewarm.opened = true;
                            opened = true;
                        }
                        _ => prewarm.buffered.push(message.clone()),
                    }
                }
                if !prewarm.opened && prewarm.started_at.elapsed() > Duration::from_secs(45) {
                    timed_out = true;
                }
            }
            if send_open {
                self.send_prewarm_open(cx);
            }
            if opened {
                self.record_perf_open("prewarm_opened", Some(&book_id));
            }
            // A prewarm that never finishes must not pin a WebView forever.
            if timed_out {
                self.record_perf_open("prewarm_timeout", Some(&book_id));
                self.prewarm_last_failure = Some((book_id, Instant::now()));
                self.discard_prewarm(cx);
            }
        }
        #[cfg(not(all(target_os = "windows", not(test))))]
        {
            let _ = cx;
        }
    }

    #[cfg(all(target_os = "windows", not(test)))]
    fn send_prewarm_open(&mut self, cx: &mut Context<Self>) {
        let Some(prewarm) = self.reader_prewarm.as_ref() else {
            return;
        };
        let Some(view) = prewarm.view.clone() else {
            return;
        };
        let book_id = prewarm.book_id.clone();
        let theme = self.bridge_theme();
        let mode = ReaderMode::from_state_str(&self.store.state.mode);
        let highlights = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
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
        let envelope = BridgeCommandEnvelope {
            version: BRIDGE_PROTOCOL_VERSION,
            session: prewarm.session.clone(),
            request_id: 1,
            command: BridgeCommand::Open {
                url: format!("{}/book.epub", platform::origin()),
                cfi: highlights.0,
                highlights: Some(highlights.1),
                theme: theme.clone(),
                mode: Some(mode),
            },
        };
        let Ok(payload) = serde_json::to_string(&envelope) else {
            return;
        };
        let script = format!("window.glowReceive({payload});");
        view.update(cx, |v, _| {
            let _ = v.raw().evaluate_script(&script);
        });
        if let Some(prewarm) = self.reader_prewarm.as_mut() {
            prewarm.sent_config = Some((theme, mode));
        }
        self.record_perf_open("prewarm_open_sent", Some(&book_id));
    }

    pub(super) fn discard_prewarm(&mut self, cx: &mut Context<Self>) {
        if let Some(prewarm) = self.reader_prewarm.take()
            && let Some(view) = prewarm.view
        {
            view.update(cx, |v, _| v.hide());
        }
    }

    /// Adopt a prewarmed session for `id`. Returns true when the reader session was swapped in.
    /// A session that is still opening is adopted too: its WebView, EPUB bytes and parsed book
    /// are already in place, so it finishes in view instead of starting over.
    pub(super) fn adopt_prewarm(
        &mut self,
        id: &str,
        source: &Option<BookSource>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        #[cfg(all(target_os = "windows", not(test)))]
        {
            let usable = self
                .reader_prewarm
                .as_ref()
                .is_some_and(|p| p.matches(id, source) && p.view.is_some());
            if !usable {
                // A prewarm for another book would only hold a WebView open for nothing.
                self.discard_prewarm(cx);
                return false;
            }
            let Some(prewarm) = self.reader_prewarm.take() else {
                return false;
            };
            let Some(view) = prewarm.view else {
                return false;
            };
            let already_opened = prewarm.opened;
            self.hovered_book = None;
            if let Some(old) = self.webview.replace(view) {
                old.update(cx, |v, _| v.hide());
            }
            self.session = prewarm.session;
            self.rx = Some(prewarm.rx);
            self.last_event = prewarm.last_event;
            self.request = 1;
            self.record_perf_open("prewarm_adopted", Some(id));
            self.activate_book_session(id, false, window, cx);
            self.reader_source = prewarm.source;
            self.opened = already_opened;
            self.last_sent_reader_config = prewarm.sent_config;
            // Replay what the session already reported while it was warming up (toc, location…).
            for message in prewarm.buffered {
                let Ok(envelope) = glow_core::bridge::parse_event(&message, &self.session) else {
                    continue;
                };
                self.event(envelope.event, cx);
            }
            let current = (
                self.bridge_theme(),
                ReaderMode::from_state_str(&self.store.state.mode),
            );
            if self.last_sent_reader_config.as_ref() != Some(&current) {
                self.configure(cx);
            }
            self.save();
            true
        }
        #[cfg(not(all(target_os = "windows", not(test))))]
        {
            let _ = (id, source, window, cx);
            false
        }
    }
}

fn tracing_log(message: &str) {
    eprintln!("[glow] reader prewarm: {message}");
}
