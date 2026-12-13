use super::*;
use crate::soundscape::MIXER_RECIPES;
use glow_core::book_context;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Default)]
pub(super) struct CompletionUiState {
    pub book_id: String,
    pub selected_highlight_id: Option<String>,
    pub custom_mode: bool,
}

fn completion_ui_map() -> &'static Mutex<HashMap<PathBuf, CompletionUiState>> {
    static MAP: OnceLock<Mutex<HashMap<PathBuf, CompletionUiState>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

impl ReadingApp {
    pub(super) fn inline_completion_book_id(&self) -> Option<String> {
        self.spoilers
            .iter()
            .find_map(|f| f.strip_prefix("__inline_completion_book:"))
            .map(str::to_owned)
    }

    pub(super) fn resolve_completion_book_id(&self) -> Option<String> {
        self.inline_completion_book_id()
            .or_else(|| self.active_completion_book_id().map(str::to_owned))
    }

    pub(super) fn completion_ui_state(&self, book_id: &str) -> CompletionUiState {
        if let Ok(map) = completion_ui_map().lock()
            && let Some(state) = map.get(&self.store.root)
            && state.book_id == book_id
        {
            return state.clone();
        }
        let book = self.store.state.books.iter().find(|b| b.id == book_id);
        let latest_id = book.and_then(|b| b.highlights.last()).map(|h| h.id.clone());
        CompletionUiState {
            book_id: book_id.to_owned(),
            custom_mode: latest_id.is_none(),
            selected_highlight_id: latest_id,
        }
    }

    pub(super) fn set_completion_ui_state(&self, state: CompletionUiState) {
        if let Ok(mut map) = completion_ui_map().lock() {
            map.insert(self.store.root.clone(), state);
        }
    }

    pub(super) fn clear_completion_ui_state(&self) {
        if let Ok(mut map) = completion_ui_map().lock() {
            map.remove(&self.store.root);
        }
    }

    pub(super) fn resolve_completion_quote(
        &self,
        book_id: &str,
        cx: &Context<Self>,
    ) -> Option<String> {
        let ui = self.completion_ui_state(book_id);
        if ui.custom_mode {
            let typed = self.highlight_note_input.read(cx).value().trim().to_owned();
            return (!typed.is_empty()).then_some(typed);
        }
        let book = self.store.state.books.iter().find(|b| b.id == book_id)?;
        let selected = ui
            .selected_highlight_id
            .as_deref()
            .and_then(|hid| book.highlights.iter().find(|h| h.id == hid))
            .or_else(|| book.highlights.last());
        selected
            .map(|h| h.text.trim().to_owned())
            .filter(|s| !s.is_empty())
    }

    pub(super) fn init_completion_session(
        &mut self,
        book_id: &str,
        inline: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .context(self.tr("未找到这本书", "Book not found"))?;
        let highlights: Vec<String> = book.highlights.iter().map(|h| h.text.clone()).collect();
        let latest_hl_id = book.highlights.last().map(|h| h.id.clone());
        let draft_letter = book.finish_letter.clone().unwrap_or_else(|| {
            mood::offline_completion_letter(
                &book.title,
                &book.author,
                &highlights,
                book.total_reading_minutes,
            )
        });
        self.completion_letter_rx = None;
        self.completion_draft_letter = draft_letter;
        self.highlight_note_target = None;
        self.highlight_note_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.set_completion_ui_state(CompletionUiState {
            book_id: book_id.to_owned(),
            custom_mode: latest_hl_id.is_none(),
            selected_highlight_id: latest_hl_id,
        });
        if inline {
            self.spoilers
                .retain(|flag| !flag.starts_with("__inline_completion_book:"));
            self.spoilers
                .insert(format!("__inline_completion_book:{book_id}"));
            self.reunion_dismissed = true;
            if matches!(self.drawer.as_str(), "echo" | "highlights" | "tools") {
                self.drawer.clear();
            }
            if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
                self.close_modal(window, cx);
            }
        } else {
            self.spoilers
                .retain(|flag| !flag.starts_with("__inline_completion_book:"));
            self.open_modal(
                ActiveModal::Completion {
                    book_id: book_id.to_owned(),
                },
                window,
                cx,
            );
        }
        Ok(())
    }

    pub(super) fn close_completion_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.completion_letter_rx = None;
        self.spoilers
            .retain(|flag| !flag.starts_with("__inline_completion_book:"));
        self.clear_completion_ui_state();
        if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
            self.close_modal(window, cx);
        }
    }

    pub(super) fn ensure_tts(&mut self) -> &tts::TtsPlayer {
        self.tts_player.get_or_insert_with(tts::TtsPlayer::new)
    }

    pub(super) fn tick_features(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 0. Expire 5-second Journal delete undo window cleanly
        if self.expire_journal_undo_if_needed() {
            cx.notify();
        }

        // 1. Poll Spoiler-Free AI Companion generation
        if let Some(res) = self.companion_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok((book_id, cache))) => {
                    self.companion_rx = None;
                    if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id)
                    {
                        book.companion = Some(cache);
                        book.updated_at = Some(glow_core::model::now());
                    }
                    self.companion_selected_char = 0;
                    self.save();
                    self.notice = Some("已根据当前已读进度生成防剧透前情提要与人物图谱。".into());
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.companion_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.companion_rx = None;
                    self.error = Some("AI 共读解析任务已中断，请重试。".into());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 2. Poll AI connection test & model discovery
        if let Some(res) = self.ai_test_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(check)) => {
                    self.ai_test_rx = None;
                    self.discovered_ai_models = check.models;
                    self.notice = Some(check.summary);
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.ai_test_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.ai_test_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 3. Poll Sync connection test
        if let Some(res) = self.sync_test_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(msg)) => {
                    self.sync_test_rx = None;
                    self.notice = Some(msg);
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.sync_test_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.sync_test_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 3b. Poll gentle manual update check (latest.json)
        if let Some(res) = self.update_rx.as_ref().map(|rx| rx.try_recv()) {
            let en = self.locale().is_english();
            match res {
                Ok(Ok(outcome)) => {
                    self.update_rx = None;
                    let note = if outcome.has_update {
                        if en {
                            format!(
                                "New release v{} is available (current v{}).",
                                outcome.latest_version, outcome.current_version
                            )
                        } else {
                            format!(
                                "发现新版本 v{}（当前 v{}），可随时前往官方发布页下载。",
                                outcome.latest_version, outcome.current_version
                            )
                        }
                    } else if en {
                        format!(
                            "You are already on the latest version (v{}).",
                            outcome.current_version
                        )
                    } else {
                        format!(
                            "当前已是最新版本（v{}），安心慢读即可。",
                            outcome.current_version
                        )
                    };
                    self.update_outcome = Some(outcome);
                    self.update_note = Some(note.clone());
                    self.notice = Some(note);
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.update_rx = None;
                    let msg = if en {
                        format!("Update check skipped or unavailable: {err}")
                    } else {
                        format!("未能获取更新清单（离线或尚未发布新版本）：{err}")
                    };
                    self.update_note = Some(msg.clone());
                    self.notice = Some(msg);
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.update_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 4. Poll Multi-Device Sync execution
        if let Some(res) = self.sync_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(outcome)) => {
                    self.sync_rx = None;
                    self.store.state = outcome.merged_state;
                    self.save();
                    self.health_report = self.store.health_report().ok();
                    self.notice = Some(outcome.summary);
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.sync_rx = None;
                    self.error = Some(format!("同步失败：{err}"));
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.sync_rx = None;
                    self.error = Some("同步任务已中断，请稍后重试。".into());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 5. Poll audiobook TTS status, WebView synced sentence highlight, & soundscape ducking
        if let Some(player) = &self.tts_player {
            let next_status = player.status();
            let changed = next_status.active != self.tts_status.active
                || next_status.paused != self.tts_status.paused
                || next_status.loading != self.tts_status.loading
                || next_status.segment_index != self.tts_status.segment_index
                || next_status.error != self.tts_status.error
                || next_status.engine_label != self.tts_status.engine_label;
            if let Some(err) = next_status.error.clone()
                && self.tts_status.error.as_deref() != Some(err.as_str())
            {
                self.error = Some(err);
            }
            self.tts_status = next_status;
            let should_duck = self.tts_status.active
                && !self.tts_status.paused
                && self.store.state.tts.duck_soundscape;
            if should_duck != self.tts_ducking_applied {
                self.tts_ducking_applied = should_duck;
                if let Some((_, _, Some(handle))) = &self.audio {
                    handle.set_ducking(should_duck);
                }
            }
            if self.tts_status.active && !self.tts_status.paused {
                let seg_idx = self.tts_status.segment_index;
                if self.tts_last_synced_segment != Some(seg_idx)
                    && !self.tts_status.current_text.trim().is_empty()
                {
                    let sentence = self.tts_status.current_text.clone();
                    let chapter = self.tts_status.chapter_title.clone();
                    self.tts_last_synced_segment = Some(seg_idx);
                    self.send(
                        BridgeCommand::TtsHighlight {
                            text: sentence,
                            chapter: Some(chapter),
                        },
                        cx,
                    );
                }
            } else if !self.tts_status.active && self.tts_last_synced_segment.is_some() {
                self.tts_last_synced_segment = None;
                self.send(BridgeCommand::TtsClear {}, cx);
            }
            if changed {
                cx.notify();
            }
        }

        // 6. Poll AI paper-margin footnote generation
        if let Some(res) = self.footnote_ai_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(reply)) => {
                    self.footnote_ai_rx = None;
                    self.footnote_ai_reply = Some(reply);
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.footnote_ai_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.footnote_ai_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 7. Poll AI completion letter polish
        if let Some(res) = self.completion_letter_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(letter)) => {
                    self.completion_letter_rx = None;
                    self.completion_draft_letter = letter;
                    self.notice = Some(
                        self.tr("已为你润色完读信。", "Polished your closing letter.")
                            .into(),
                    );
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.completion_letter_rx = None;
                    self.error = Some(err.to_string());
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.completion_letter_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 8. Poll OPDS 1.2 catalog feed fetch
        if let Some(res) = self.opds_fetch_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok((url, feed))) => {
                    self.opds_fetch_rx = None;
                    self.opds_active_url = url;
                    self.opds_active_title = feed.title;
                    let count = feed.entries.len();
                    self.opds_entries = feed.entries;
                    self.notice = Some(format!(
                        "已连接 OPDS 书源「{}」，共发现 {} 条书目/分类。",
                        self.opds_active_title, count
                    ));
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.opds_fetch_rx = None;
                    self.error = Some(format!("拉取 OPDS 书源失败：{err}"));
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.opds_fetch_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 9. Poll OPDS EPUB download & import
        if let Some(res) = self.opds_import_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(bytes)) => {
                    self.opds_import_rx = None;
                    match self.store.import_epub_bytes(bytes) {
                        Ok(book_id) => {
                            let title = self
                                .store
                                .state
                                .books
                                .iter()
                                .find(|b| b.id == book_id)
                                .map(|b| b.title.clone())
                                .unwrap_or_else(|| "新书".into());
                            self.shelf_tab = ShelfTab::Library;
                            self.notice = Some(format!("已从 OPDS 收入《{title}》至你的书架。"));
                        }
                        Err(err) => self.error = Some(format!("OPDS 电子书导入失败：{err}")),
                    }
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.opds_import_rx = None;
                    self.error = Some(format!("OPDS 下载失败：{err}"));
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.opds_import_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 10. Poll Web Article Clipper fetch & distillation
        if let Some(res) = self.clip_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok((epub_bytes, open_after))) => {
                    self.clip_rx = None;
                    match self.store.import_epub_bytes_tagged(
                        epub_bytes,
                        "web",
                        &["慢读箱", "网页剪藏"],
                    ) {
                        Ok(book_id) => {
                            let title = self
                                .store
                                .state
                                .books
                                .iter()
                                .find(|b| b.id == book_id)
                                .map(|b| b.title.clone())
                                .unwrap_or_else(|| "网页长文".into());
                            self.clip_url_input
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            if open_after {
                                if let Err(err) = self.open(&book_id, window, cx) {
                                    self.error = Some(format!("打开剪藏文章失败：{err}"));
                                } else {
                                    self.notice =
                                        Some(format!("已将网页长文《{title}》剪藏并铺开书页。"));
                                }
                            } else {
                                self.notice =
                                    Some(format!("已将网页长文《{title}》收进你的书房。"));
                            }
                        }
                        Err(err) => self.error = Some(format!("剪藏文章导入失败：{err}")),
                    }
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.clip_rx = None;
                    self.error = Some(format!("网页剪藏失败：{err}"));
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.clip_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 11. Poll RSS / Atom Slow-Read feed fetch
        if let Some(res) = self.rss_fetch_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(Ok(feed)) => {
                    self.rss_fetch_rx = None;
                    let count = feed.items.len();
                    self.rss_active_title = feed.title;
                    self.rss_items = feed.items;
                    self.rss_selected = (0..count.min(6)).collect();
                    self.notice = Some(format!(
                        "已拉取慢读订阅「{}」，共 {} 篇文章（可勾选篇目合订周末慢读小报）。",
                        self.rss_active_title, count
                    ));
                    cx.notify();
                }
                Ok(Err(err)) => {
                    self.rss_fetch_rx = None;
                    self.error = Some(format!("拉取 RSS 订阅失败：{err}"));
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rss_fetch_rx = None;
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    pub(super) fn perform_feature(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        match action {
            // ================= Multi-Track Soundscape Mixer =================
            Action::ToggleMixer => {
                if self.is_mixer_open() {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::SoundscapeMixer, window, cx);
                }
            }
            Action::CloseMixer => {
                self.close_modal(window, cx);
            }
            Action::SetMixTrack(track, value) => {
                track.set_mix_value(&mut self.store.state.soundscape_mix, value);
                self.store.state.soundscape_preset = Some(track.id().into());
                self.save();
                if self.store.state.soundscape_mix.is_silent() {
                    self.stop_audio_smoothly();
                } else {
                    self.stop_radio_if_playing();
                    let label = self.start_audio(true)?;
                    self.notice = Some(if self.locale().is_english() {
                        format!("Mixer updated: {label}")
                    } else {
                        format!("混音台已更新：{label}")
                    });
                }
            }
            Action::ApplyMixRecipe(recipe_id) => {
                let en = self.locale().is_english();
                self.store.state.soundscape_mix = SoundscapeMix::from_recipe(recipe_id);
                self.save();
                self.stop_radio_if_playing();
                let label = self.start_audio(true)?;
                let name = MIXER_RECIPES
                    .iter()
                    .find(|(id, _, _)| *id == recipe_id)
                    .map(|(id, zh, _)| crate::soundscape::mixer_recipe_text(id, zh, "", en).0)
                    .unwrap_or_else(|| self.tr("混音配方", "Sound Recipe"));
                self.notice = Some(if en {
                    format!("Switched mix recipe \"{name}\": {label}")
                } else {
                    format!("已切换声景配方「{name}」：{label}")
                });
            }

            // ================= Spoiler-Free AI Companion =================
            Action::ToggleCompanion => {
                if self.page != Page::Reader && self.active_book.is_some() {
                    self.page = Page::Reader;
                    self.reader_sidebar_open = false;
                }
                if self.drawer == "companion" {
                    self.drawer.clear();
                    self.send(BridgeCommand::Restore {}, cx);
                } else {
                    self.drawer = "companion".into();
                    self.drawer_opened_at = Instant::now();
                    self.ensure_companion_preview()?;
                }
            }
            Action::CompanionTab(tab) => {
                self.companion_tab = tab.min(1);
                if self.drawer != "companion" && self.active_book.is_some() {
                    self.drawer = "companion".into();
                    self.drawer_opened_at = Instant::now();
                    self.ensure_companion_preview()?;
                }
            }
            Action::SelectCharacter(idx) => {
                self.companion_selected_char = idx;
            }
            Action::RefreshCompanion => {
                if self.companion_rx.is_some() {
                    return Ok(());
                }
                let (book_id, ctx) = self.build_active_book_spoiler_context()?;
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = mpsc::channel();
                self.companion_rx = Some(rx);
                self.notice = Some(format!(
                    "正在仅依据前 {}% 已读正文生成防剧透提要与人物图谱…",
                    ctx.progress_percent
                ));
                std::thread::spawn(move || {
                    let result = mood::generate_book_companion(&ai_settings, &secrets, &ctx)
                        .map(|cache| (book_id, cache));
                    let _ = tx.send(result);
                });
            }
            Action::CancelCompanion => {
                self.companion_rx = None;
                self.notice = Some("已取消 AI 伴读解析。".into());
            }
            Action::OpenCompanionPoster => {
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .context("请先打开一本书")?;
                let cache = book
                    .companion
                    .as_ref()
                    .context("请先生成前情提要与人物图谱")?;
                let mut body = format!("【{}】\n{}", cache.headline, cache.story_summary);
                let rel_lines: Vec<String> = cache
                    .relations
                    .iter()
                    .take(4)
                    .map(|r| format!("{} —({})— {}", r.from, r.label, r.to))
                    .collect();
                let note = if !rel_lines.is_empty() {
                    Some(format!("人物关系 · {}", rel_lines.join("  /  ")))
                } else if !cache.open_threads.is_empty() {
                    Some(format!("未解悬念 · {}", cache.open_threads[0]))
                } else {
                    None
                };
                if body.chars().count() > 260 {
                    body = format!("{}…", body.chars().take(258).collect::<String>());
                }
                self.open_modal(
                    ActiveModal::QuoteCard(QuoteCardDraft {
                        text: body,
                        attribution: format!(
                            "《{}》 · 读至 {}% 防剧透共读手账",
                            book.title, cache.progress_percent
                        ),
                        note,
                        style: QuoteCardStyle::from_theme_id(&self.theme().id),
                    }),
                    window,
                    cx,
                );
            }

            // ================= Compliant Dual-Track TTS Audiobook Studio =================
            Action::ToggleTtsDrawer => {
                if self.drawer == "tts" {
                    self.drawer.clear();
                    self.send(BridgeCommand::Restore {}, cx);
                } else {
                    self.drawer = "tts".into();
                }
            }
            Action::TtsStart => {
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .context("请先打开一本书再开启听书")?
                    .clone();
                let epub_bytes = fs::read(
                    self.store
                        .root
                        .join("books")
                        .join(&book.id)
                        .join("book.epub"),
                )
                .context("无法读取当前书籍内容")?;
                let (segments, start_idx) = book_context::extract_tts_segments(
                    &epub_bytes,
                    book.location.as_ref().map(|l| l.cfi.as_str()),
                    book.chapter.as_deref(),
                    book.progress,
                )?;
                let voice = self.store.state.tts.voice.clone();
                let rate = self.store.state.tts.rate;
                let voice_label = tts::voice_by_id(&voice).label;
                let tts_cfg = tts::TtsRuntimeConfig::from_store(
                    &self.store.state.tts,
                    &self.store.state.ai,
                    &self.store.load_secrets(),
                    &self.store.root,
                );
                self.stop_radio_if_playing();
                self.ensure_tts()
                    .start(segments, start_idx, voice, rate, 0.92, tts_cfg);
                self.notice = Some(format!("正在召唤「{voice_label}」为您朗读当前章节…"));
            }
            Action::TtsPauseResume => {
                if self.tts_status.active {
                    if self.tts_status.paused {
                        if let Some(p) = &self.tts_player {
                            p.resume();
                        }
                    } else if let Some(p) = &self.tts_player {
                        p.pause();
                    }
                } else {
                    self.perform_feature(Action::TtsStart, window, cx)?;
                }
            }
            Action::TtsStop => {
                if let Some(p) = &self.tts_player {
                    p.stop();
                }
                self.tts_status.active = false;
                self.tts_status.paused = false;
                self.tts_status.loading = false;
                if let Some((_, _, Some(handle))) = &self.audio {
                    handle.set_ducking(false);
                }
                self.tts_ducking_applied = false;
                self.notice = Some("已停止听书。".into());
            }
            Action::TtsPrev => {
                if self.tts_status.active {
                    let target = self.tts_status.segment_index.saturating_sub(1);
                    if let Some(p) = &self.tts_player {
                        p.jump(target);
                    }
                }
            }
            Action::TtsNext => {
                if self.tts_status.active && self.tts_status.total_segments > 0 {
                    let target =
                        (self.tts_status.segment_index + 1).min(self.tts_status.total_segments - 1);
                    if let Some(p) = &self.tts_player {
                        p.jump(target);
                    }
                }
            }
            Action::TtsVoice(voice_id) => {
                self.store.state.tts.voice = voice_id.clone();
                self.save();
                let label = tts::voice_by_id(&voice_id).label;
                if self.tts_status.active {
                    let resume_at = self.tts_status.segment_index;
                    if let Ok(book) = self
                        .store
                        .state
                        .books
                        .iter()
                        .find(|b| Some(&b.id) == self.active_book.as_ref())
                        .cloned()
                        .context("no book")
                        && let Ok(bytes) = fs::read(
                            self.store
                                .root
                                .join("books")
                                .join(&book.id)
                                .join("book.epub"),
                        )
                        && let Ok((segs, _)) = book_context::extract_tts_segments(
                            &bytes,
                            book.location.as_ref().map(|l| l.cfi.as_str()),
                            book.chapter.as_deref(),
                            book.progress,
                        )
                    {
                        let rate = self.store.state.tts.rate;
                        let tts_cfg = tts::TtsRuntimeConfig::from_store(
                            &self.store.state.tts,
                            &self.store.state.ai,
                            &self.store.load_secrets(),
                            &self.store.root,
                        );
                        self.ensure_tts()
                            .start(segs, resume_at, voice_id, rate, 0.92, tts_cfg);
                    }
                }
                self.notice = Some(format!("听书音色已切换为「{label}」。"));
            }
            Action::TtsRate(rate) => {
                self.store.state.tts.rate = rate.clamp(0.5, 2.0);
                self.save();
                self.notice = Some(format!(
                    "朗读语速已设为 {:.2}x（下一段生效或重新点击开始）。",
                    self.store.state.tts.rate
                ));
            }
            Action::TtsToggleDuck => {
                self.store.state.tts.duck_soundscape = !self.store.state.tts.duck_soundscape;
                self.save();
                let duck = self.tts_status.active
                    && !self.tts_status.paused
                    && self.store.state.tts.duck_soundscape;
                self.tts_ducking_applied = duck;
                if let Some((_, _, Some(handle))) = &self.audio {
                    handle.set_ducking(duck);
                }
            }
            Action::TtsToggleSleepTimer => {
                self.store.state.tts.sleep_with_timer = !self.store.state.tts.sleep_with_timer;
                self.save();
            }

            // ================= Multi-Provider AI Settings =================
            Action::SelectAiPreset(provider) => {
                let preset = AiSettings::for_preset(&provider);
                self.store.state.ai = preset.clone();
                self.discovered_ai_models.clear();
                self.ai_base_url_input
                    .update(cx, |s, cx| s.set_value(preset.base_url, window, cx));
                self.ai_model_input
                    .update(cx, |s, cx| s.set_value(preset.model, window, cx));
                self.save();
                self.notice = Some(format!(
                    "已切换 AI 预设：{}（点击保存或测试连接即可拉取可用模型）。",
                    mood::provider_display_name(&provider)
                ));
            }
            Action::PickDiscoveredModel(model_id) => {
                self.store.state.ai.model = model_id.clone();
                self.ai_model_input
                    .update(cx, |s, cx| s.set_value(model_id.clone(), window, cx));
                self.save();
                self.notice = Some(format!("已选中模型：{model_id}"));
            }
            Action::SaveAiSettings => {
                self.sync_ai_inputs_to_store(cx)?;
                self.notice = Some(format!(
                    "已保存 AI 配置（{} · {}），密钥仅存于本机 secrets.json。",
                    mood::provider_display_name(&self.store.state.ai.provider),
                    self.store.state.ai.model
                ));
            }
            Action::TestAiConnection => {
                if self.ai_test_rx.is_some() {
                    return Ok(());
                }
                self.sync_ai_inputs_to_store(cx)?;
                let settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = mpsc::channel();
                self.ai_test_rx = Some(rx);
                self.notice = Some(format!(
                    "正在检测 {} 连接状态…",
                    mood::provider_display_name(&settings.provider)
                ));
                std::thread::spawn(move || {
                    let _ = tx.send(mood::test_connection(&settings, &secrets));
                });
            }

            // ================= Multi-Device Sync Settings & Run =================
            Action::SelectSyncMode(mode) => {
                self.store.state.sync.mode = mode;
                self.save();
            }
            Action::PickSyncFolder => {
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("选择多端同步目录（坚果云 / OneDrive / iCloud 等）");
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_folder().await {
                        let dir = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            this.store.state.sync.folder_path = dir.to_string_lossy().into_owned();
                            this.store.state.sync.mode = "folder".into();
                            this.save();
                            this.set_notice("已设置本地同步文件夹。");
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ToggleSyncBooks => {
                self.store.state.sync.sync_books = !self.store.state.sync.sync_books;
                self.save();
            }
            Action::ToggleSyncOnExit => {
                self.store.state.sync.auto_sync_on_exit = !self.store.state.sync.auto_sync_on_exit;
                self.save();
            }
            Action::ToggleSyncE2ee => {
                self.store.state.sync.e2ee_enabled = !self.store.state.sync.e2ee_enabled;
                self.save();
                self.health_report = self.store.health_report().ok();
                self.notice = Some(if self.store.state.sync.e2ee_enabled {
                    self.tr(
                        "已开启零知识端到端加密（AES-256-GCM）：同步前将在本机加密所有快照与书籍。",
                        "Zero-Knowledge E2EE (AES-256-GCM) enabled: snapshots and books are encrypted locally before upload.",
                    )
                    .into()
                } else {
                    self.tr(
                        "已关闭新建同步的端到端加密（若远端已加密，仍会自动保持加密防降级）。",
                        "E2EE toggled off for new syncs (already-encrypted remotes remain protected against downgrade).",
                    )
                    .into()
                });
            }
            Action::GenerateSyncPassphrase => {
                let key = e2ee::generate_recovery_passphrase();
                self.sync_passphrase_input
                    .update(cx, |s, cx| s.set_value(key, window, cx));
                self.store.state.sync.e2ee_enabled = true;
                self.sync_remote_inputs_to_store(cx)?;
                self.health_report = self.store.health_report().ok();
                self.set_notice(
                    self.tr(
                        "已生成高强度零知识恢复密钥并保存至本机 secrets.json。可点击输入框眼睛按钮查看或点击「复制密钥」妥善备份。",
                        "Generated strong E2EE recovery key and saved locally in secrets.json. Use the eye toggle to reveal or Copy Key to back it up safely.",
                    ),
                );
            }
            Action::SaveSyncSettings => {
                self.sync_remote_inputs_to_store(cx)?;
                self.health_report = self.store.health_report().ok();
                self.notice = Some(
                    self.tr(
                        "多端同步设置已保存（Token 与 E2EE 密钥仅存本机 secrets.json，绝不上传至云端）。",
                        "Sync settings saved (Tokens & E2EE passphrase stay strictly local in secrets.json).",
                    )
                    .into(),
                );
            }
            Action::TestSyncConnection => {
                if self.sync_test_rx.is_some() {
                    return Ok(());
                }
                self.sync_remote_inputs_to_store(cx)?;
                let settings = self.store.state.sync.clone();
                let token = self.store.load_secrets().github_token;
                let (tx, rx) = mpsc::channel();
                self.sync_test_rx = Some(rx);
                self.notice = Some(
                    self.tr("正在验证多端同步目标…", "Verifying sync destination…")
                        .into(),
                );
                std::thread::spawn(move || {
                    let _ = tx.send(sync_client::test_sync_connection(&settings, &token));
                });
            }
            Action::RunSyncNow => {
                if self.sync_rx.is_some() {
                    return Ok(());
                }
                self.sync_remote_inputs_to_store(cx)?;
                let settings = self.store.state.sync.clone();
                anyhow::ensure!(
                    settings.mode != "off",
                    "请先在「主题与设置 → 多端同步」中选择 GitHub 或同步文件夹"
                );
                let secrets = self.store.load_secrets();
                let token = secrets.github_token;
                let passphrase = secrets.sync_passphrase;
                let root = self.store.root.clone();
                let state_snapshot = self.store.state.clone();
                let (tx, rx) = mpsc::channel();
                self.sync_rx = Some(rx);
                self.notice = Some(if settings.e2ee_enabled {
                    self.tr(
                        "正在执行零知识端到端加密双向同步…",
                        "Running Zero-Knowledge E2EE bidirectional sync…",
                    )
                    .into()
                } else {
                    self.tr("正在执行多端双向合并同步…", "Running bidirectional sync…")
                        .into()
                });
                std::thread::spawn(move || {
                    let _ = tx.send(sync_client::run_sync(
                        &root,
                        &state_snapshot,
                        &settings,
                        &token,
                        &passphrase,
                    ));
                });
            }
            // ================= Phase 1 V1.0 Core Experience =================
            Action::OnboardingStep(step) => {
                self.onboarding_step = step.min(2);
            }
            Action::OnboardingPickCatalog(catalog_id) => {
                let book_id = self.store.install_catalog_book(&catalog_id)?;
                self.store.state.privacy_seen = true;
                self.save();
                self.open(&book_id, window, cx)?;
                self.notice = Some("欢迎来到微光书房，慢慢读这一页吧。".into());
            }
            Action::ShelfTab(tab) => {
                self.shelf_tab = tab;
                self.editing_book_id = None;
            }
            Action::ShelfMoodPick(mood) => {
                if self.shelf_mood_pick == mood {
                    self.shelf_mood_pick.clear();
                } else {
                    self.shelf_mood_pick = mood;
                }
            }
            Action::InstallCatalogBook(catalog_id, open_now) => {
                let book_id = self.store.install_catalog_book(&catalog_id)?;
                let title = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .map(|b| b.title.clone())
                    .unwrap_or_else(|| "公版书".into());
                if open_now {
                    self.shelf_tab = ShelfTab::Library;
                    self.open(&book_id, window, cx)?;
                } else {
                    self.shelf_tab = ShelfTab::Library;
                    self.notice = Some(format!("已将《{title}》收入你的书架。"));
                }
            }
            Action::CycleBookStatus(book_id) => {
                let next_status = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .map(|b| match b.effective_status() {
                        "want" => "reading",
                        "reading" => "paused",
                        "paused" => "finished",
                        _ => "want",
                    })
                    .unwrap_or("reading");
                self.store.set_book_status(&book_id, next_status)?;
                self.notice = Some(format!(
                    "已将书架状态切换为「{}」。",
                    glow_core::Book::status_label(next_status)
                ));
            }
            Action::EditBookMeta(book_id) => {
                if let Some(book) = self.store.state.books.iter().find(|b| b.id == book_id) {
                    let title = book.title.clone();
                    let author = book.author.clone();
                    let tags = book.tags.join(", ");
                    self.book_meta_title_input
                        .update(cx, |s, cx| s.set_value(title, window, cx));
                    self.book_meta_author_input
                        .update(cx, |s, cx| s.set_value(author, window, cx));
                    self.book_meta_tags_input
                        .update(cx, |s, cx| s.set_value(tags, window, cx));
                    self.editing_book_id = Some(book_id);
                }
            }
            Action::SaveBookMeta => {
                let book_id = self.editing_book_id.clone().context("没有正在编辑的书籍")?;
                let title = self.book_meta_title_input.read(cx).value().to_string();
                let author = self.book_meta_author_input.read(cx).value().to_string();
                let raw_tags = self.book_meta_tags_input.read(cx).value().to_string();
                let tags: Vec<String> = raw_tags
                    .split([',', '，', '、', ';', '；'])
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect();
                self.store.update_book_meta(&book_id, title, author)?;
                self.store.set_book_tags(&book_id, tags)?;
                self.editing_book_id = None;
                window.focus(&self.focus, cx);
                self.notice = Some("已更新书名、作者与书单标签。".into());
            }
            Action::CancelBookMeta => {
                self.editing_book_id = None;
                window.focus(&self.focus, cx);
            }
            Action::OpdsAddFeed => {
                let name = self.opds_name_input.read(cx).value().trim().to_owned();
                let url = self.opds_url_input.read(cx).value().trim().to_owned();
                let feed = self.store.add_opds_feed(name, url)?;
                self.opds_name_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.opds_url_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.notice = Some(format!("已添加 OPDS 书源「{}」。", feed.name));
            }
            Action::OpdsRemoveFeed(id) => {
                self.store.remove_opds_feed(&id)?;
                self.notice = Some("已移除该 OPDS 书源。".into());
            }
            Action::OpdsFetchFeed(url) => {
                if self.opds_fetch_rx.is_some() {
                    return Ok(());
                }
                anyhow::ensure!(
                    glow_core::model::valid_radio_stream_url(&url),
                    "OPDS 书源地址无效"
                );
                let (tx, rx) = mpsc::channel();
                self.opds_fetch_rx = Some(rx);
                self.notice = Some(format!("正在连接 OPDS 书源 {url} …"));
                std::thread::spawn(move || {
                    let outcome = opds::fetch_feed(&url).map(|feed| (url, feed));
                    let _ = tx.send(outcome);
                });
            }
            Action::OpdsImportEntry(idx) => {
                if self.opds_import_rx.is_some() {
                    return Ok(());
                }
                let entry = self
                    .opds_entries
                    .get(idx)
                    .cloned()
                    .context("未找到该 OPDS 书目")?;
                if let Some(epub_url) = entry.epub_url {
                    let (tx, rx) = mpsc::channel();
                    self.opds_import_rx = Some(rx);
                    self.notice = Some(format!("正在下载《{}》…", entry.title));
                    std::thread::spawn(move || {
                        let outcome = opds::download_epub(&epub_url);
                        let _ = tx.send(outcome);
                    });
                } else if let Some(sub_url) = entry.subsection_url {
                    self.perform_feature(Action::OpdsFetchFeed(sub_url), window, cx)?;
                }
            }
            Action::DismissReunion => {
                self.reunion_dismissed = true;
                self.spoilers
                    .retain(|flag| !flag.starts_with("__reunion_eligible:"));
            }
            Action::OpenFootnote(term) => {
                let cleaned = term.trim().to_owned();
                anyhow::ensure!(!cleaned.is_empty(), "请先选择要查询纸边注脚的词句");
                self.footnote_dict = dictionary::lookup(&cleaned);
                self.footnote_term = cleaned;
                self.footnote_ai_reply = None;
                self.footnote_ai_rx = None;
                self.drawer = "footnote".into();
            }
            Action::AskAiFootnote => {
                if self.footnote_ai_rx.is_some() {
                    return Ok(());
                }
                let term = self.footnote_term.trim().to_owned();
                anyhow::ensure!(!term.is_empty(), "没有待释义的词句");
                let book_title = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                    .map(|b| b.title.clone())
                    .unwrap_or_else(|| "微光藏书".into());
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = mpsc::channel();
                self.footnote_ai_rx = Some(rx);
                self.notice = Some("正在生成克制的防剧透纸边注脚…".into());
                std::thread::spawn(move || {
                    let _ = tx.send(mood::generate_margin_footnote(
                        &ai_settings,
                        &secrets,
                        &term,
                        &book_title,
                    ));
                });
            }
            Action::CloseFootnote => {
                self.footnote_ai_rx = None;
                if self.drawer == "footnote" {
                    self.drawer.clear();
                    self.send(BridgeCommand::Restore {}, cx);
                }
            }
            Action::OpenCompletionModal(book_id) => {
                let inline = self.page == Page::Reader
                    && self.active_book.as_deref() == Some(book_id.as_str());
                self.init_completion_session(&book_id, inline, window, cx)?;
            }
            Action::GenerateAiCompletionLetter => {
                if self.completion_letter_rx.is_some() {
                    return Ok(());
                }
                let book_id = self
                    .resolve_completion_book_id()
                    .context(self.tr("请先打开完读仪式", "Open the closing ritual first"))?;
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context(self.tr("书籍已不在书架中", "Book is no longer in your library"))?
                    .clone();
                let mut highlights: Vec<String> = Vec::new();
                if let Some(chosen) = self.resolve_completion_quote(&book_id, cx) {
                    highlights.push(chosen);
                }
                for h in &book.highlights {
                    if !highlights.contains(&h.text) {
                        highlights.push(h.text.clone());
                    }
                }
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = mpsc::channel();
                self.completion_letter_rx = Some(rx);
                self.set_notice(self.tr("正在为你润色完读信…", "Polishing your closing letter…"));
                std::thread::spawn(move || {
                    let _ = tx.send(mood::generate_completion_letter(
                        &ai_settings,
                        &secrets,
                        &book.title,
                        &book.author,
                        &highlights,
                        book.total_reading_minutes,
                    ));
                });
            }
            Action::ConfirmCompleteBook => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再珍藏完读纸签。",
                        "Journal Privacy Lock is active. Unlock your journal before archiving."
                    )
                );
                let book_id = self
                    .resolve_completion_book_id()
                    .context(self.tr("请先打开完读仪式", "Open the closing ritual first"))?;
                let favorite_quote = self.resolve_completion_quote(&book_id, cx);
                anyhow::ensure!(
                    favorite_quote.is_some(),
                    "{}",
                    self.tr(
                        "请先从本书划线中点选一句，或手写一句完读寄语。",
                        "Please select a highlight or write a closing line first."
                    )
                );
                let prev_ticket_no = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .and_then(|b| b.completion_ticket_no);
                let letter = self.completion_draft_letter.clone();
                let ticket_no = self.store.complete_book(&book_id, letter, favorite_quote)?;
                if prev_ticket_no.is_some() {
                    let marker_id = format!("ticket-{ticket_no:04}");
                    let marker_suffix = format!("NO.{ticket_no:04}");
                    let _ = self.store.edit_journal(|entries| {
                        let mut seen_first = false;
                        entries.retain(|entry| {
                            if entry.kind != "ticket" {
                                return true;
                            }
                            let same_book = entry
                                .location
                                .as_ref()
                                .is_some_and(|loc| loc.book_id == book_id)
                                || entry.echo.quotes.first().is_some_and(|q| q.id == marker_id)
                                || entry.input.contains(&marker_suffix);
                            if !same_book {
                                return true;
                            }
                            if !seen_first {
                                seen_first = true;
                                true
                            } else {
                                false
                            }
                        });
                    });
                }
                self.play_chime();
            }
            Action::SaveCompletionTicketPng => {
                let book_id = self
                    .resolve_completion_book_id()
                    .context(self.tr("请先打开完读仪式", "Open the closing ritual first"))?;
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context(self.tr("书籍已不在书架中", "Book is no longer in your library"))?;
                let chosen_quote = self.resolve_completion_quote(&book_id, cx);
                let draft = CompletionTicketDraft {
                    ticket_no: book
                        .completion_ticket_no
                        .unwrap_or(self.store.state.next_ticket_no.max(1)),
                    title: book.title.clone(),
                    author: book.author.clone(),
                    finished_date: today_ymd(),
                    reading_minutes: 0,
                    highlight: chosen_quote,
                    letter: self.completion_draft_letter.clone(),
                    style: QuoteCardStyle::from_theme_id(&self.theme().id),
                };
                self.hide(cx);
                let dialog_title = self
                    .tr("保存高清完读纪念票根 PNG", "Save Completion Ticket PNG")
                    .to_owned();
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(&dialog_title)
                    .set_file_name("完读纪念票根.png")
                    .add_filter("PNG", &["png"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let res = quotecard::save_ticket_png(&draft, &path);
                        let _ = this.update(cx, |this, cx| {
                            match res {
                                Ok(()) => {
                                    this.set_notice(this.tr(
                                        "完读纪念票根已保存为高清 PNG。",
                                        "Saved completion ticket PNG.",
                                    ));
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::SaveJournalTicketPng(entry_id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    self.tr(
                        "手账私密遮罩已开启，请先解锁手账后再保存完读票根。",
                        "Privacy Lock is active. Unlock your journal before saving a completion ticket."
                    )
                    .to_owned()
                );
                let entry = self
                    .store
                    .state
                    .journal
                    .iter()
                    .find(|e| e.id == entry_id)
                    .context(self.tr("未找到该完读票根", "Completion ticket not found"))?;
                let (title, author, highlight) = entry
                    .echo
                    .quotes
                    .first()
                    .map(|q| (q.work.clone(), q.author.clone(), Some(q.text.clone())))
                    .unwrap_or_else(|| {
                        let (clean_title, clean_author) =
                            super::mood_journal::clean_ticket_display_title(
                                entry,
                                self.locale().is_english(),
                            );
                        (
                            clean_title.trim_matches(&['《', '》'][..]).to_owned(),
                            clean_author.unwrap_or_else(|| "微光藏书".into()),
                            None,
                        )
                    });
                let draft = CompletionTicketDraft {
                    ticket_no: 1,
                    title,
                    author,
                    finished_date: entry
                        .created_at
                        .get(..10)
                        .unwrap_or(&today_ymd())
                        .to_owned(),
                    reading_minutes: 0,
                    highlight,
                    letter: entry.echo.reply.clone(),
                    style: QuoteCardStyle::from_theme_id(&self.theme().id),
                };
                self.hide(cx);
                let dialog_title = self
                    .tr("保存高清完读纪念票根 PNG", "Save Completion Ticket PNG")
                    .to_owned();
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(&dialog_title)
                    .set_file_name("完读纪念票根.png")
                    .add_filter("PNG", &["png"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let res = quotecard::save_ticket_png(&draft, &path);
                        let _ = this.update(cx, |this, cx| {
                            match res {
                                Ok(()) => {
                                    this.set_notice(this.tr(
                                        "完读纪念票根已保存为高清 PNG。",
                                        "Saved completion ticket PNG.",
                                    ));
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::CloseCompletionModal => {
                self.close_completion_session(window, cx);
            }
            Action::ToggleJournalLock => {
                self.store.state.journal_locked = !self.store.state.journal_locked;
                if self.store.state.journal_locked {
                    self.close_journal_secondary_layers();
                    self.clear_journal_undo();
                    self.mood_rx = None;
                }
                self.save();
                self.notice = Some(
                    if self.store.state.journal_locked {
                        self.tr(
                            "已开启手账私密锁，手账正文与派生内容已隐藏保护。",
                            "Journal Privacy Lock enabled.",
                        )
                    } else {
                        self.tr("已解锁手账内容。", "Journal unlocked.")
                    }
                    .into(),
                );
            }
            Action::ToggleDaylightAuto => {
                let en = self.locale().is_english();
                self.store.state.daylight_auto = !self.store.state.daylight_auto;
                self.configure(cx);
                self.save();
                let (stage, is_warm) = circadian_daylight_stage_for(en);
                self.notice = Some(if self.store.state.daylight_auto {
                    if en {
                        format!(
                            "Circadian daylight enabled ({stage}{}).",
                            if is_warm {
                                " · Auto warm tint"
                            } else {
                                " · Clear daylight"
                            }
                        )
                    } else {
                        format!(
                            "已开启昼夜自然光影（当前时段：{stage}{}）。",
                            if is_warm {
                                " · 自动柔暖护眼"
                            } else {
                                " · 清澈日光"
                            }
                        )
                    }
                } else {
                    self.tr(
                        "已关闭昼夜自动光影，保持手动设定。",
                        "Circadian daylight disabled. Using manual settings.",
                    )
                    .into()
                });
            }
            Action::InspectThemePackage(path) => {
                let preview = glow_core::theme::inspect_theme_package(&path)?;
                self.open_modal(
                    ActiveModal::ThemePreview {
                        path,
                        preview: Box::new(preview),
                    },
                    window,
                    cx,
                );
            }
            Action::ConfirmImportThemePackage => {
                let path = match &self.active_modal {
                    Some(ActiveModal::ThemePreview { path, .. }) => path.clone(),
                    _ => anyhow::bail!("没有待导入的主题包"),
                };
                let imported = self.store.import_theme(&path)?;
                self.stop_audio_smoothly();
                self.preview = None;
                self.install_native_theme(cx);
                self.configure(cx);
                self.close_modal(window, cx);
                self.set_notice(format!("已导入并启用主题「{}」。", imported.name));
            }
            Action::CancelImportThemePackage => {
                self.close_modal(window, cx);
            }
            Action::DeleteCustomTheme(id) => {
                self.open_modal(
                    ActiveModal::Confirm(ConfirmAction::DeleteCustomTheme(id)),
                    window,
                    cx,
                );
            }
            Action::TtsProvider(provider) => {
                let normalized = match provider.trim().to_ascii_lowercase().as_str() {
                    "system" => "system",
                    "openai_compatible" => "openai_compatible",
                    _ => "auto",
                };
                self.store.state.tts.provider = normalized.into();
                self.save();
                self.notice = Some(format!(
                    "听书引擎轨道已切换为：{}。",
                    tts::provider_label(normalized)
                ));
            }
            Action::SaveTtsSettings => {
                let api_base_url = self.tts_api_base_input.read(cx).value().trim().to_owned();
                let model = self.tts_model_input.read(cx).value().trim().to_owned();
                if !api_base_url.is_empty() {
                    anyhow::ensure!(
                        (api_base_url.starts_with("http://")
                            || api_base_url.starts_with("https://"))
                            && !api_base_url.chars().any(char::is_whitespace),
                        "听书语音服务 URL 必须以 http:// 或 https:// 开头"
                    );
                }
                self.store.state.tts.api_base_url = api_base_url;
                self.store.state.tts.model = if model.is_empty() {
                    "tts-1".into()
                } else {
                    model
                };
                self.save();
                self.notice = Some(format!(
                    "听书语音配置已保存（轨道：{} · 模型：{}）。",
                    tts::provider_label(&self.store.state.tts.provider),
                    self.store.state.tts.model
                ));
            }
            Action::TtsClearCache => {
                let removed = tts::clear_cache(&self.store.root)?;
                self.notice = Some(if removed == 0 {
                    "当前暂无听书音频缓存。".into()
                } else {
                    format!("已清理 {removed} 段听书音频缓存文件。")
                });
            }
            Action::CatalogCategory(cat) => {
                self.catalog_category = cat;
            }
            Action::ClipWebUrl(open_after) => {
                if self.clip_rx.is_some() {
                    return Ok(());
                }
                let url = self.clip_url_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    glow_core::model::valid_radio_stream_url(&url),
                    "请输入以 http:// 或 https:// 开头的文章链接"
                );
                let (tx, rx) = mpsc::channel();
                self.clip_rx = Some(rx);
                self.notice = Some(format!("正在提纯网页长文 {url} …"));
                std::thread::spawn(move || {
                    let outcome = clipper::fetch_to_epub(&url).map(|epub| (epub, open_after));
                    let _ = tx.send(outcome);
                });
            }
            Action::RssAddFeed => {
                let name = self.rss_name_input.read(cx).value().trim().to_owned();
                let url = self.rss_url_input.read(cx).value().trim().to_owned();
                let feed = self.store.add_rss_feed(name, url)?;
                self.rss_name_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.rss_url_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.notice = Some(format!("已添加慢读订阅「{}」。", feed.name));
            }
            Action::RssRemoveFeed(id) => {
                self.store.remove_rss_feed(&id)?;
                self.notice = Some("已移除该慢读订阅源。".into());
            }
            Action::RssFetchFeed(url) => {
                if self.rss_fetch_rx.is_some() {
                    return Ok(());
                }
                anyhow::ensure!(
                    glow_core::model::valid_radio_stream_url(&url),
                    "RSS 订阅地址无效"
                );
                let (tx, rx) = mpsc::channel();
                self.rss_fetch_rx = Some(rx);
                self.notice = Some(format!("正在拉取慢读订阅 {url} …"));
                std::thread::spawn(move || {
                    let outcome = rss::fetch_feed(&url);
                    let _ = tx.send(outcome);
                });
            }
            Action::RssImportItem(idx, open_after) => {
                let item = self
                    .rss_items
                    .get(idx)
                    .cloned()
                    .context("未找到该慢读文章")?;
                let feed_title = if self.rss_active_title.is_empty() {
                    "慢读订阅".to_owned()
                } else {
                    self.rss_active_title.clone()
                };
                let epub = rss::item_to_epub(&item, &feed_title)?;
                let book_id =
                    self.store
                        .import_epub_bytes_tagged(epub, "rss", &["慢读箱", "RSS"])?;
                if open_after {
                    self.open(&book_id, window, cx)?;
                } else {
                    self.notice = Some(format!("已将《{}》收入你的慢读书架。", item.title));
                }
            }
            Action::RssToggleSelect(idx) => {
                if !self.rss_selected.remove(&idx) && idx < self.rss_items.len() {
                    self.rss_selected.insert(idx);
                }
            }
            Action::LoadDemoSlowReadFeed => {
                let demo = rss::demo_slow_read_feed();
                let count = demo.items.len();
                self.rss_active_title = demo.title;
                self.rss_items = demo.items;
                self.rss_selected = (0..count).collect();
                self.notice = Some(
                    self.tr(
                        "已载入微光离线示范慢读流（3 篇），可直接勾选并合订周末慢读小报。",
                        "Loaded offline Glow Slow-Read demo feed (3 essays) — ready to clip or compile into a Weekend Digest.",
                    )
                    .to_owned(),
                );
            }
            Action::CompileWeekendDigest => {
                anyhow::ensure!(
                    !self.rss_items.is_empty(),
                    "请先拉取一个 RSS 订阅源，再合订周末慢读小报"
                );
                let today = today_ymd();
                let source = if self.rss_active_title.is_empty() {
                    "微光慢读".to_owned()
                } else {
                    self.rss_active_title.clone()
                };
                let selected: Vec<(String, rss::RssItem)> = if self.rss_selected.is_empty() {
                    self.rss_items
                        .iter()
                        .take(6)
                        .cloned()
                        .map(|it| (source.clone(), it))
                        .collect()
                } else {
                    self.rss_items
                        .iter()
                        .enumerate()
                        .filter(|(idx, _)| self.rss_selected.contains(idx))
                        .map(|(_, it)| (source.clone(), it.clone()))
                        .collect()
                };
                anyhow::ensure!(!selected.is_empty(), "请至少勾选一篇文章再合订小报");
                let issue_title = format!("微光周末慢读小报 · {today}");
                let epub = rss::compile_weekend_digest(&issue_title, &today, &selected)?;
                let book_id = self.store.import_epub_bytes_tagged(
                    epub,
                    "digest",
                    &["慢读箱", "周末慢读小报"],
                )?;
                self.shelf_tab = ShelfTab::Library;
                self.notice = Some(format!(
                    "已合订《{issue_title}》（共 {} 篇），随时可泡杯热茶慢读。",
                    selected.len()
                ));
                if self.store.state.books.iter().any(|b| b.id == book_id) {
                    self.shelf_filter = ShelfFilter::All;
                }
            }
            Action::ExportObsidianVault => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    self.tr(
                        "手账私密遮罩已开启，请先解锁手账后再导出 Obsidian 笔记库。",
                        "Privacy Lock is active. Unlock your journal before exporting the Obsidian vault."
                    )
                    .to_owned()
                );
                self.hide(cx);
                let state_snapshot = self.store.state.clone();
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("选择 Obsidian 笔记库导出目录");
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_folder().await {
                        let dir = handle.path().to_owned();
                        let res = exporter::export_obsidian_vault(&state_snapshot, &dir);
                        let _ = this.update(cx, |this, cx| {
                            match res {
                                Ok(report) => this.set_notice(format!(
                                    "已导出至 Obsidian 笔记库：{} 本书、{} 篇月度手账、{} 条划线（共写入 {} 个 Markdown 文件）。",
                                    report.books_exported,
                                    report.journal_months_exported,
                                    report.total_highlights,
                                    report.files_written
                                )),
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ExportNotionCsv => {
                let csv = exporter::render_notion_csv(&self.store.state.books)?;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("导出 Notion 书单数据库 CSV")
                    .set_file_name("微光书单-Notion.csv")
                    .add_filter("CSV 文件", &["csv"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match glow_core::store::atomic_write(&path, csv.as_bytes()) {
                                Ok(()) => this.set_notice(
                                    "已导出 Notion 兼容书单 CSV（UTF-8 BOM，可直接导入数据库）。",
                                ),
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ExportBookMarkdown(book_id) => {
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context("未找到这本书")?;
                let journal_slice: &[JournalEntry] = if self.store.state.journal_locked {
                    &[]
                } else {
                    &self.store.state.journal
                };
                let md = exporter::render_book_markdown(book, journal_slice);
                let book_title = book.title.clone();
                let filename = format!("{}-微光笔记.md", book_title);
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("导出本书精排笔记 (Obsidian / Notion Markdown)")
                    .set_file_name(&filename)
                    .add_filter("Markdown", &["md"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match glow_core::store::atomic_write(&path, md.as_bytes()) {
                                Ok(()) => this.set_notice(format!(
                                    "已导出《{}》的划线与完读笔记 Markdown。",
                                    book_title
                                )),
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::ReplaceBookCover(book_id) => {
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title("选择新的书籍封面图片")
                    .add_filter("图片", &["png", "jpg", "jpeg", "webp"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.set_book_cover(&book_id, &path) {
                                Ok(()) => {
                                    this.set_notice("已更新这本书的本地封面图片。");
                                }
                                Err(err) => this.set_error(err.to_string()),
                            }
                            cx.notify();
                        });
                    }
                })
                .detach();
            }
            Action::SetLocale(code) => {
                let locale = self.store.set_locale(&code)?;
                self.sync_input_placeholders(window, cx);
                self.configure(cx);
                self.notice = Some(match locale {
                    i18n::Locale::ZhCn => "界面语言已切换为简体中文。".into(),
                    i18n::Locale::EnUs => "Interface language switched to English.".into(),
                });
            }
            Action::RefreshDiagnostics => {
                let report = self.store.health_report()?;
                let msg = if self.locale().is_english() {
                    format!(
                        "Health check complete: SQLite {} · {} FTS5 memories · {} total footprint.",
                        if report.db_ok { "OK" } else { "Warning" },
                        report.fts_indexed_count,
                        diagnostics::format_bytes(report.total_bytes)
                    )
                } else {
                    format!(
                        "健康诊断完成：SQLite {} · FTS5 索引 {} 条 · 本地总占用 {}。",
                        if report.db_ok { "正常" } else { "需修复" },
                        report.fts_indexed_count,
                        diagnostics::format_bytes(report.total_bytes)
                    )
                };
                self.health_report = Some(report);
                self.last_diagnostics_note = Some(msg.clone());
                self.notice = Some(msg);
            }
            Action::RepairDatabase => {
                let repair = self.store.repair_and_optimize()?;
                self.health_report = self.store.health_report().ok();
                let msg = if self.locale().is_english() {
                    format!(
                        "Database optimized: SQLite {} · rebuilt {} FTS5 memories · removed {} orphan folder(s) (reclaimed {}).",
                        if repair.db_ok { "OK" } else { "Warning" },
                        repair.fts_indexed_count,
                        repair.orphans_removed,
                        diagnostics::format_bytes(repair.reclaimed_bytes)
                    )
                } else {
                    format!(
                        "数据库优化完成：SQLite {} · 重建 FTS5 记忆索引 {} 条 · 清理冗余目录 {} 个（释放 {}）。",
                        if repair.db_ok { "正常" } else { "异常" },
                        repair.fts_indexed_count,
                        repair.orphans_removed,
                        diagnostics::format_bytes(repair.reclaimed_bytes)
                    )
                };
                self.last_diagnostics_note = Some(msg.clone());
                self.notice = Some(msg);
            }
            Action::ExportFullBackup => {
                self.sync_remote_inputs_to_store(cx)?;
                let secrets = self.store.load_secrets();
                let pass = if self.store.state.sync.e2ee_enabled
                    || !secrets.sync_passphrase.trim().is_empty()
                {
                    let trimmed = secrets.sync_passphrase.trim();
                    if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed.to_owned())
                    }
                } else {
                    None
                };
                self.hide(cx);
                let filename = format!("glow-reading-backup-{}.glowbackup", today_ymd());
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "导出微光完整备份包 (.glowbackup)",
                        "Export Full Glow Reading Backup (.glowbackup)",
                    ))
                    .set_file_name(&filename)
                    .add_filter("Glow Backup", &["glowbackup"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let dest = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.export_full_backup(&dest, pass.as_deref()) {
                                Ok(report) => {
                                    let msg = if this.locale().is_english() {
                                        format!(
                                            "Full backup saved ({}, {}, {} books, {} journal entries).",
                                            diagnostics::format_bytes(report.archive_bytes),
                                            if report.encrypted {
                                                "E2EE AES-256-GCM"
                                            } else {
                                                "Plain Archive"
                                            },
                                            report.book_count,
                                            report.journal_count
                                        )
                                    } else {
                                        format!(
                                            "完整备份已导出（{} · {} · {} 本书 / {} 篇手账）。",
                                            diagnostics::format_bytes(report.archive_bytes),
                                            if report.encrypted {
                                                "E2EE AES-256-GCM 加密"
                                            } else {
                                                "未加密明文包"
                                            },
                                            report.book_count,
                                            report.journal_count
                                        )
                                    };
                                    this.last_diagnostics_note = Some(msg.clone());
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
            Action::ImportFullBackup => {
                self.sync_remote_inputs_to_store(cx)?;
                let secrets = self.store.load_secrets();
                let pass = (!secrets.sync_passphrase.trim().is_empty())
                    .then(|| secrets.sync_passphrase.trim().to_owned());
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "选择微光完整备份包 (.glowbackup) 进行无损合并恢复",
                        "Choose a .glowbackup Archive for Lossless Restore",
                    ))
                    .add_filter("Glow Backup", &["glowbackup", "zip"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_file().await {
                        let src = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.restore_backup(&src, pass.as_deref()) {
                                Ok(report) => {
                                    this.health_report = this.store.health_report().ok();
                                    this.install_native_theme(cx);
                                    this.configure(cx);
                                    let msg = if this.locale().is_english() {
                                        format!(
                                            "Backup restored{}: +{} books, +{} journal entries, {} EPUB files restored.",
                                            if report.encrypted {
                                                " (E2EE decrypted)"
                                            } else {
                                                ""
                                            },
                                            report.books_added,
                                            report.journal_added,
                                            report.book_files_restored
                                        )
                                    } else {
                                        format!(
                                            "备份无损恢复完成{}：{}",
                                            if report.encrypted {
                                                "（已通过 E2EE 解密）"
                                            } else {
                                                ""
                                            },
                                            report.summary
                                        )
                                    };
                                    this.last_diagnostics_note = Some(msg.clone());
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
            Action::ExportDiagnosticsReport => {
                let json = self.store.render_sanitized_diagnostics_json()?;
                self.hide(cx);
                let filename = format!("glow-diagnostics-{}.json", today_ymd());
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "导出脱敏健康诊断报告 (.json，不含书名/手账/密钥)",
                        "Export Sanitized Diagnostics Report (.json, no titles/notes/secrets)",
                    ))
                    .set_file_name(&filename)
                    .add_filter("JSON", &["json"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let dest = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match glow_core::store::atomic_write(&dest, json.as_bytes()) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "已导出脱敏诊断报告（仅含系统、数据库与计数信息，不含书名、手账与任何密钥）。",
                                            "Exported sanitized diagnostics report (contains only OS, DB, and aggregate counts — no titles, notes, or secrets).",
                                        )
                                        .to_owned();
                                    this.last_diagnostics_note = Some(msg.clone());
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
            Action::ToggleShortcuts => {
                if self.is_shortcuts_open() {
                    self.close_modal(window, cx);
                } else {
                    self.open_modal(ActiveModal::Shortcuts, window, cx);
                }
            }
            Action::CloseShortcuts => {
                self.close_modal(window, cx);
            }
            Action::CheckForUpdates => {
                if self.update_rx.is_some() {
                    return Ok(());
                }
                let en = self.locale().is_english();
                let (tx, rx) = mpsc::channel();
                self.update_rx = Some(rx);
                self.update_note = Some(
                    self.tr(
                        "正在静默拉取官方 latest.json 更新清单…",
                        "Quietly checking official latest.json release manifest…",
                    )
                    .into(),
                );
                let current_version = env!("CARGO_PKG_VERSION").to_owned();
                let manifest_url = update::DEFAULT_MANIFEST_URL.to_owned();
                std::thread::spawn(move || {
                    let result = (|| -> anyhow::Result<update::UpdateCheckOutcome> {
                        let client = reqwest::blocking::Client::builder()
                            .timeout(Duration::from_secs(8))
                            .user_agent(format!("GlowReading/{current_version}"))
                            .build()?;
                        let resp = client.get(&manifest_url).send()?;
                        let status = resp.status();
                        if !status.is_success() {
                            anyhow::bail!(if en {
                                format!("HTTP {}", status.as_u16())
                            } else {
                                format!("远端返回状态码 {}", status.as_u16())
                            });
                        }
                        let body = resp.text()?;
                        update::evaluate_manifest_json(
                            &body,
                            &current_version,
                            update::current_platform_keys(),
                        )
                    })();
                    let _ = tx.send(result);
                });
            }
            Action::OpenUpdateDownload => {
                let target_url = self
                    .update_outcome
                    .as_ref()
                    .map(|o| o.download_url.as_str())
                    .unwrap_or(update::RELEASES_PAGE_URL);
                if target_url.starts_with("https://") {
                    cx.open_url(target_url);
                    self.notice = Some(
                        self.tr(
                            "已在浏览器中打开微光阅读官方发布页。",
                            "Opened the official Glow Reading release page in your browser.",
                        )
                        .into(),
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn sync_ai_inputs_to_store(&mut self, cx: &App) -> anyhow::Result<()> {
        let base_url = self.ai_base_url_input.read(cx).value().trim().to_owned();
        let model = self.ai_model_input.read(cx).value().trim().to_owned();
        let api_key = self.ai_key_input.read(cx).value().trim().to_owned();
        if !base_url.is_empty() {
            self.store.state.ai.base_url = base_url;
        }
        if !model.is_empty() {
            self.store.state.ai.model = model;
        }
        let mut secrets: LocalSecrets = self.store.load_secrets();
        secrets.ai_api_key = api_key;
        self.store.save_secrets(&secrets)?;
        self.save();
        Ok(())
    }

    fn sync_remote_inputs_to_store(&mut self, cx: &App) -> anyhow::Result<()> {
        self.store.state.sync.github_owner =
            self.sync_owner_input.read(cx).value().trim().to_owned();
        self.store.state.sync.github_repo = self.sync_repo_input.read(cx).value().trim().to_owned();
        let branch = self.sync_branch_input.read(cx).value().trim().to_owned();
        self.store.state.sync.github_branch = if branch.is_empty() {
            "main".into()
        } else {
            branch
        };
        let api_base = self.sync_api_base_input.read(cx).value().trim().to_owned();
        self.store.state.sync.github_api_base = if api_base.is_empty() {
            "https://api.github.com".into()
        } else {
            api_base
        };
        let mut secrets = self.store.load_secrets();
        secrets.github_token = self.sync_token_input.read(cx).value().trim().to_owned();
        secrets.sync_passphrase = self
            .sync_passphrase_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        self.store.save_secrets(&secrets)?;
        self.save();
        Ok(())
    }

    pub(super) fn build_active_book_spoiler_context(
        &self,
    ) -> anyhow::Result<(String, book_context::SpoilerSafeContext)> {
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref())
            .context("请先打开一本书")?;
        let epub_bytes = fs::read(
            self.store
                .root
                .join("books")
                .join(&book.id)
                .join("book.epub"),
        )
        .context("无法读取书籍文件")?;
        let ctx = book_context::build_spoiler_safe_context(
            &epub_bytes,
            &book.title,
            &book.author,
            book.location.as_ref().map(|l| l.cfi.as_str()),
            book.chapter.as_deref(),
            book.progress,
        )?;
        Ok((book.id.clone(), ctx))
    }

    fn ensure_companion_preview(&mut self) -> anyhow::Result<()> {
        let Some(book_id) = self.active_book.clone() else {
            return Ok(());
        };
        let (_, ctx) = self.build_active_book_spoiler_context()?;
        let cache_valid = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .and_then(|b| b.companion.as_ref())
            .is_some_and(|cached| {
                cached.progress_percent <= ctx.progress_percent
                    && cached.cutoff_chapter == ctx.cutoff_chapter_title
            });
        if cache_valid {
            return Ok(());
        }
        let preview = book_context::offline_companion_preview(&ctx);
        if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id) {
            book.companion = Some(preview);
        }
        self.companion_selected_char = 0;
        Ok(())
    }

    // ================= UI: Spoiler-Free AI Companion Drawer =================
    #[inline(never)]
    pub(super) fn drawer_companion(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let dark = self.is_dark();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let cache = book.and_then(|b| b.companion.as_ref());
        let loading = self.companion_rx.is_some();

        let mut panel = v_flex().gap_4();

        // Spoiler-free shield banner
        let shield_text = if let Some(c) = cache {
            if self.locale().is_english() {
                format!(
                    "Spoiler-Free · Read up to “{}” (~{}%), {} future chapters shielded",
                    c.cutoff_chapter, c.progress_percent, c.skipped_future_chapters
                )
            } else {
                format!(
                    "严防剧透 · 仅读至「{}」（约 {}%），已隔离后续 {} 章",
                    c.cutoff_chapter, c.progress_percent, c.skipped_future_chapters
                )
            }
        } else {
            self.tr(
                "严防剧透 · 只分析你当前已读进度之前的章节",
                "Spoiler-Free · Only analyzes chapters up to your current reading position",
            )
            .to_owned()
        };
        panel = panel.child(
            h_flex()
                .gap_2()
                .items_center()
                .px_3()
                .py_2()
                .rounded_xl()
                .bg(rgb(hex(&t.accent)).opacity(0.12))
                .border_1()
                .border_color(rgb(hex(&t.accent)).opacity(0.32))
                .child(
                    Icon::new(IconName::ShieldCheck)
                        .size(px(14.))
                        .text_color(rgb(hex(&t.accent))),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .child(shield_text),
                ),
        );

        // Segmented tabs: 前情提要 / 人物图谱
        panel = panel.child(
            h_flex()
                .gap_1p5()
                .p_1()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(if dark { 0.66 } else { 0.72 }))
                .child(
                    div()
                        .id("companion-tab-recap")
                        .debug_selector(|| "companion-tab-recap".into())
                        .cursor_pointer()
                        .flex_1()
                        .py_1p5()
                        .rounded_lg()
                        .flex()
                        .min_h(px(32.))
                        .items_center()
                        .justify_center()
                        .bg(if self.companion_tab == 0 {
                            rgb(hex(&t.accent)).opacity(0.20)
                        } else {
                            rgb(0x000000).opacity(0.0)
                        })
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(if self.companion_tab == 0 {
                            rgb(hex(&t.accent))
                        } else {
                            rgb(hex(&t.muted))
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.act(Action::CompanionTab(0), window, cx);
                        }))
                        .child(self.tr("前情提要", "Story Recap")),
                )
                .child(
                    div()
                        .id("companion-tab-graph")
                        .debug_selector(|| "companion-tab-graph".into())
                        .cursor_pointer()
                        .flex_1()
                        .py_1p5()
                        .rounded_lg()
                        .flex()
                        .min_h(px(32.))
                        .items_center()
                        .justify_center()
                        .bg(if self.companion_tab == 1 {
                            rgb(hex(&t.accent)).opacity(0.20)
                        } else {
                            rgb(0x000000).opacity(0.0)
                        })
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(if self.companion_tab == 1 {
                            rgb(hex(&t.accent))
                        } else {
                            rgb(hex(&t.muted))
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.act(Action::CompanionTab(1), window, cx);
                        }))
                        .child({
                            let count = cache.map(|c| c.characters.len()).unwrap_or(0);
                            if self.locale().is_english() {
                                format!("Characters ({count})")
                            } else {
                                format!("人物图谱 ({count})")
                            }
                        }),
                ),
        );

        // Primary AI refresh + poster button
        let mut action_row = h_flex().gap_2().flex_wrap();
        if loading {
            action_row = action_row.child(
                self.button_with_icon(
                    self.tr("AI 正在梳理脉络… 点此取消", "Analyzing… Click to Cancel"),
                    IconName::X,
                    Action::CancelCompanion,
                    cx,
                )
                .outline(),
            );
        } else {
            action_row = action_row
                .child(
                    self.button_with_icon(
                        self.tr("AI 深度解析（防剧透）", "Analyze Spoiler-Free"),
                        IconName::WandSparkles,
                        Action::RefreshCompanion,
                        cx,
                    )
                    .primary(),
                )
                .when(cache.is_some(), |el| {
                    el.child(
                        self.button_with_icon(
                            self.tr("出图海报", "Export Poster"),
                            IconName::ImageDown,
                            Action::OpenCompanionPoster,
                            cx,
                        )
                        .outline(),
                    )
                });
        }
        panel = panel.child(action_row);

        let Some(cache) = cache else {
            return panel
                .child(
                    div()
                        .p_4()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.55))
                        .text_size(px(12.5))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "点击上方按钮，AI 将只读取你已经读过的章节，为你梳理前情提要与动态人物关系。",
                            "Click Analyze above to build a spoiler-free story recap and character map using only the chapters you have read.",
                        )),
                )
                .into_any_element();
        };

        if self.companion_tab == 0 {
            // ===== Tab 0: Spoiler-Free Story Recap =====
            panel =
                panel
                    .child(
                        v_flex()
                            .p_4()
                            .gap_2p5()
                            .rounded_2xl()
                            .bg(rgb(hex(&t.background)).opacity(if dark { 0.64 } else { 0.70 }))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(if cache.is_ai {
                                                self.tr("前情回顾", "Story recap")
                                            } else {
                                                self.tr("本地预览", "Local preview")
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(format!("{}%", cache.progress_percent)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(cache.headline.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.75))
                                    .text_color(rgb(hex(&t.text)).opacity(0.92))
                                    .child(cache.story_summary.clone()),
                            ),
                    )
                    .child(
                        v_flex()
                            .p_3p5()
                            .gap_1p5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.accent)).opacity(0.08))
                            .border_1()
                            .border_color(rgb(hex(&t.accent)).opacity(0.24))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr(
                                        "上次停在这里的瞬间",
                                        "Last Moment Before Stepping Away",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.display_font())
                                    .line_height(relative(1.65))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(format!("“{}”", cache.resume_moment)),
                            ),
                    );

            if !cache.open_threads.is_empty() {
                let mut threads_box = v_flex().gap_2().child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "未解伏笔与悬念（绝不剧透答案）",
                            "Open Story Threads (No Spoilers)",
                        )),
                );
                for (idx, item) in cache.open_threads.iter().enumerate() {
                    threads_box = threads_box.child(
                        h_flex()
                            .gap_2()
                            .items_start()
                            .p_2p5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(0.54))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.16))
                                    .text_size(px(TEXT_SM))
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(format!("{}", idx + 1)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.55))
                                    .child(item.clone()),
                            ),
                    );
                }
                panel = panel.child(threads_box);
            }
        } else {
            // ===== Tab 1: Interactive Character Relationship Constellation Graph =====
            if cache.characters.is_empty() {
                panel = panel.child(
                    div()
                        .p_4()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.55))
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "当前已读内容暂未提取到足够人物，点击上方「AI 深度解析」可从已读正文构建完整关系图谱。",
                            "No character nodes extracted yet from read chapters. Click Analyze above to map relationships safely.",
                        )),
                );
            } else {
                let selected_idx = self.companion_selected_char.min(cache.characters.len() - 1);
                let stage_w = 312.0_f32;
                let stage_h = 224.0_f32;
                let center_x = stage_w * 0.5;
                let center_y = stage_h * 0.5;
                let rx = 104.0_f32;
                let ry = 74.0_f32;
                let count = cache.characters.len();

                let mut coords: Vec<(f32, f32)> = Vec::with_capacity(count);
                for i in 0..count {
                    if count == 1 {
                        coords.push((center_x, center_y));
                    } else {
                        let angle = -std::f32::consts::FRAC_PI_2
                            + (i as f32 / count as f32) * std::f32::consts::TAU;
                        coords.push((center_x + rx * angle.cos(), center_y + ry * angle.sin()));
                    }
                }

                let name_to_idx: std::collections::HashMap<&str, usize> = cache
                    .characters
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (c.name.as_str(), i))
                    .collect();

                // Prepare edges for background constellation canvas
                type GraphEdge = ((f32, f32), (f32, f32), u32, bool);
                let edge_data: Vec<GraphEdge> = cache
                    .relations
                    .iter()
                    .filter_map(|rel| {
                        let a = *name_to_idx.get(rel.from.as_str())?;
                        let b = *name_to_idx.get(rel.to.as_str())?;
                        let col = relation_tone_color(&rel.tone, hex(&t.accent));
                        let active = a == selected_idx || b == selected_idx;
                        Some((coords[a], coords[b], col, active))
                    })
                    .collect();
                let accent_hex = hex(&t.accent);
                let edges_canvas = canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let ox = f32::from(bounds.origin.x);
                        let oy = f32::from(bounds.origin.y);
                        // Soft subtle constellation orbit ring
                        let ring_steps = 48;
                        for s in 0..ring_steps {
                            let a = (s as f32 / ring_steps as f32) * std::f32::consts::TAU;
                            let x = ox + center_x + rx * a.cos();
                            let y = oy + center_y + ry * a.sin();
                            window.paint_quad(PaintQuad {
                                bounds: Bounds::new(
                                    point(px(x - 1.0), px(y - 1.0)),
                                    size(px(2.0), px(2.0)),
                                ),
                                corner_radii: Corners::all(px(1.0)),
                                background: Hsla::from(rgb(accent_hex).opacity(0.18)).into(),
                                border_widths: Edges::default(),
                                border_color: Hsla::transparent_black(),
                                border_style: BorderStyle::Solid,
                            });
                        }
                        // Dotted luminous relationship connectors
                        for &((x0, y0), (x1, y1), col, active) in &edge_data {
                            let steps = 22usize;
                            let dot = if active { 3.2 } else { 2.0 };
                            let alpha = if active { 0.85 } else { 0.30 };
                            for s in 1..steps {
                                let p = s as f32 / steps as f32;
                                let x = ox + x0 + (x1 - x0) * p;
                                let y = oy + y0 + (y1 - y0) * p;
                                window.paint_quad(PaintQuad {
                                    bounds: Bounds::new(
                                        point(px(x - dot * 0.5), px(y - dot * 0.5)),
                                        size(px(dot), px(dot)),
                                    ),
                                    corner_radii: Corners::all(px(dot * 0.5)),
                                    background: Hsla::from(rgb(col).opacity(alpha)).into(),
                                    border_widths: Edges::default(),
                                    border_color: Hsla::transparent_black(),
                                    border_style: BorderStyle::Solid,
                                });
                            }
                        }
                    },
                )
                .absolute()
                .inset_0();

                let mut graph_stage = div()
                    .relative()
                    .w(px(stage_w))
                    .h(px(stage_h))
                    .rounded_2xl()
                    .overflow_hidden()
                    .bg(rgb(hex(&t.background)).opacity(if dark { 0.72 } else { 0.78 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(edges_canvas);

                for (idx, character) in cache.characters.iter().enumerate() {
                    let (nx, ny) = coords[idx];
                    let selected = idx == selected_idx;
                    let short_name: String = character.name.chars().take(6).collect();
                    let pill_w = 78.0_f32;
                    let pill_h = 30.0_f32;
                    graph_stage = graph_stage.child(
                        div()
                            .id(SharedString::from(format!("char-node-{idx}")))
                            .cursor_pointer()
                            .absolute()
                            .left(px((nx - pill_w * 0.5).clamp(6.0, stage_w - pill_w - 6.0)))
                            .top(px((ny - pill_h * 0.5).clamp(6.0, stage_h - pill_h - 6.0)))
                            .w(px(pill_w))
                            .h(px(pill_h))
                            .px_1p5()
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(if selected {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.paper)).opacity(0.95)
                            })
                            .border_1()
                            .border_color(if selected {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.accent)).opacity(0.42)
                            })
                            .shadow_sm()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::SelectCharacter(idx), window, cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_ellipsis()
                                    .text_color(if selected {
                                        rgb(hex(&t.paper))
                                    } else {
                                        rgb(hex(&t.text))
                                    })
                                    .child(short_name),
                            ),
                    );
                }

                // Legend strip
                let legend = h_flex().gap_3().flex_wrap().px_1().children(
                    [
                        (self.tr("羁绊", "Bond"), hex(&t.accent)),
                        (self.tr("亲缘", "Kin"), 0x34d399u32),
                        (self.tr("对立", "Rivalry"), 0xfb7185u32),
                        (self.tr("悬念", "Mystery"), 0xf59e0bu32),
                    ]
                    .into_iter()
                    .map(|(label, col)| {
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(div().size(px(7.)).rounded_full().bg(rgb(col)))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(label),
                            )
                    }),
                );

                // Selected character dossier card
                let ch = &cache.characters[selected_idx];
                let mut dossier = v_flex()
                    .p_4()
                    .gap_2()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.background)).opacity(if dark { 0.64 } else { 0.70 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.36))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(ch.name.clone()),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.14))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(ch.role.clone()),
                            ),
                    );
                if !ch.aliases.is_empty() {
                    dossier = dossier.child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if self.locale().is_english() {
                                format!("Aliases: {}", ch.aliases.join(" / "))
                            } else {
                                format!("别称：{}", ch.aliases.join(" / "))
                            }),
                    );
                }
                if !ch.traits.is_empty() {
                    let mut tags = h_flex().gap_1p5().flex_wrap();
                    for tr in &ch.traits {
                        tags = tags.child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(rgb(hex(&t.paper)).opacity(0.82))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(tr.clone()),
                        );
                    }
                    dossier = dossier.child(tags);
                }
                if !ch.status.is_empty() {
                    dossier = dossier.child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.6))
                            .child(if self.locale().is_english() {
                                format!("Status: {}", ch.status)
                            } else {
                                format!("当前状态：{}", ch.status)
                            }),
                    );
                }
                let linked: Vec<&glow_core::CharacterRelation> = cache
                    .relations
                    .iter()
                    .filter(|r| r.from == ch.name || r.to == ch.name)
                    .collect();
                if !linked.is_empty() {
                    let mut rel_box = v_flex()
                        .gap_1()
                        .pt_1()
                        .border_t_1()
                        .border_color(self.border_subtle());
                    for rel in linked {
                        let other = if rel.from == ch.name {
                            &rel.to
                        } else {
                            &rel.from
                        };
                        let col = relation_tone_color(&rel.tone, hex(&t.accent));
                        rel_box = rel_box.child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(div().size(px(6.)).rounded_full().bg(rgb(col)))
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(if self.locale().is_english() {
                                            format!("With {other}: {}", rel.label)
                                        } else {
                                            format!("与 {other}：{}", rel.label)
                                        }),
                                ),
                        );
                    }
                    dossier = dossier.child(rel_box);
                }

                panel = panel.child(graph_stage).child(legend).child(dossier);
            }
        }

        if !cache.is_ai {
            panel = panel.child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .p_3()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.52))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "支持 DeepSeek / 通义千问 / OpenAI 或本机 Ollama 离线模型",
                                "Supports DeepSeek, Qwen, OpenAI, or local offline Ollama",
                            )),
                    )
                    .child(self.button(
                        self.tr("去配置 AI", "Configure AI"),
                        Action::OpenSettingsTab(SettingsTab::Ai),
                        cx,
                    )),
            );
        }

        panel.into_any_element()
    }

    // ================= UI: Compliant Dual-Track TTS Audiobook Studio Drawer =================
    #[inline(never)]
    pub(super) fn drawer_tts(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let dark = self.is_dark();
        let en = self.locale().is_english();
        let st = &self.tts_status;
        let cur_voice = tts::voice_by_id(&self.store.state.tts.voice);

        let status_label = if st.loading {
            self.tr("正在合成语音…", "Synthesizing audio…").to_owned()
        } else if st.active && !st.paused {
            let engine = if st.engine_label.is_empty() {
                self.tr("微光语音引擎", "Glow Speech Engine")
            } else {
                st.engine_label.as_str()
            };
            if en {
                format!("Reading · {engine}")
            } else {
                format!("正在朗读 · {engine}")
            }
        } else if st.active && st.paused {
            self.tr("已暂停听书", "Paused").to_owned()
        } else if en {
            format!("Ready · Voice “{}”", cur_voice.localized_label(true))
        } else {
            format!("就绪 · 音色「{}」", cur_voice.label)
        };

        let mut panel = v_flex().gap_4();

        // Now-playing card
        panel = panel.child(
            v_flex()
                .p_4()
                .gap_3()
                .rounded_2xl()
                .bg(rgb(hex(&t.background)).opacity(if dark { 0.68 } else { 0.74 }))
                .border_1()
                .border_color(if st.active {
                    Hsla::from(rgb(hex(&t.accent)).opacity(0.55))
                } else {
                    self.border_subtle()
                })
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(status_label),
                        )
                        .child(self.waveform_bars(
                            st.active && !st.paused && !st.loading,
                            &[5., 11., 14., 8., 12., 7., 10.],
                        )),
                )
                .child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.display_font())
                        .line_height(relative(1.7))
                        .text_color(rgb(hex(&t.text)))
                        .child(if st.current_text.is_empty() {
                            self.tr(
                                "点击下方「开始听书」，将优先使用您配置的合规云端或本地神经语音服务（自动缓存分段音频），未配置时自动降级为本机离线系统语音。",
                                "Click “Start Listening” below. Glow uses your configured compliant cloud or local neural TTS (with per-segment disk cache), and seamlessly falls back to offline system speech.",
                            )
                            .to_owned()
                        } else {
                            st.current_text.clone()
                        }),
                )
                .when(st.total_segments > 0, |el| {
                    el.child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .text_ellipsis()
                                    .child(st.chapter_title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if self.locale().is_english() {
                                        format!(
                                            "Segment {} / {}",
                                            st.segment_index + 1,
                                            st.total_segments
                                        )
                                    } else {
                                        format!(
                                            "第 {} / {} 段",
                                            st.segment_index + 1,
                                            st.total_segments
                                        )
                                    }),
                            ),
                    )
                }),
        );

        // Transport controls
        panel = panel.child(
            h_flex()
                .gap_2()
                .items_center()
                .justify_between()
                .child(
                    self.button_with_icon(
                        self.tr("上句", "Prev"),
                        IconName::ChevronLeft,
                        Action::TtsPrev,
                        cx,
                    )
                    .disabled(!st.active),
                )
                .child(
                    self.button_with_icon(
                        if !st.active {
                            self.tr("开始听书", "Start Listening")
                        } else if st.paused {
                            self.tr("继续朗读", "Resume")
                        } else {
                            self.tr("暂停朗读", "Pause")
                        },
                        IconName::AudioLines,
                        Action::TtsPauseResume,
                        cx,
                    )
                    .primary()
                    .flex_1(),
                )
                .child(
                    self.button_with_icon(
                        self.tr("下句", "Next"),
                        IconName::ChevronRight,
                        Action::TtsNext,
                        cx,
                    )
                    .disabled(!st.active),
                )
                .when(st.active, |el| {
                    el.child(self.button_with_icon(
                        self.tr("停止", "Stop"),
                        IconName::X,
                        Action::TtsStop,
                        cx,
                    ))
                }),
        );

        // Voice selector grid
        let mut voices_grid = h_flex().gap_2().flex_wrap();
        for v in tts::VOICES {
            let selected = self.store.state.tts.voice == v.id;
            let vid = v.id.to_owned();
            voices_grid = voices_grid.child(
                v_flex()
                    .id(SharedString::from(format!("tts-voice-{}", v.id)))
                    .cursor_pointer()
                    .w(px(148.))
                    .p_2p5()
                    .gap_0p5()
                    .rounded_xl()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.18)
                    } else {
                        rgb(hex(&t.background)).opacity(0.56)
                    })
                    .border_1()
                    .min_h(px(32.))
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.68))
                    } else {
                        self.border_subtle()
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::TtsVoice(vid.clone()), window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(if selected {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.text))
                            })
                            .child(v.localized_label(en)),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(v.localized_style(en)),
                    ),
            );
        }
        panel = panel.child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "陪伴主播音色（兼容云端与离线）",
                            "Companion Voices (Cloud & Offline)",
                        )),
                )
                .child(voices_grid),
        );

        // Speed selector
        let mut speed_row = h_flex().gap_1p5().flex_wrap();
        for &rate in &[0.75_f32, 1.0, 1.15, 1.3, 1.5] {
            let selected = (self.store.state.tts.rate - rate).abs() < 0.03;
            speed_row = speed_row.child(
                div()
                    .id(SharedString::from(format!("tts-rate-{:.2}", rate)))
                    .cursor_pointer()
                    .px_2p5()
                    .py_1()
                    .rounded_lg()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.20)
                    } else {
                        rgb(hex(&t.background)).opacity(0.60)
                    })
                    .border_1()
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(if selected {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.text))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::TtsRate(rate), window, cx);
                    }))
                    .child(format!("{rate:.2}x")),
            );
        }
        panel = panel.child(
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr("朗读语速", "Playback Speed")),
                )
                .child(speed_row),
        );

        // Cozy integration toggles
        panel = panel.child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(0.52))
                .border_1()
                .border_color(self.border_subtle())
                .child(self.render_switch_setting_row(
                    "tts-toggle-duck",
                    self.tr("朗读时智能压低环境声景", "Duck Ambient Soundscape"),
                    self.tr(
                        "开始语音朗读时自动把环境声景降到 30% 以下。",
                        "Softly lowers background soundscape while voice reads.",
                    ),
                    self.store.state.tts.duck_soundscape,
                    Action::TtsToggleDuck,
                    cx,
                ))
                .child(self.render_switch_setting_row(
                    "tts-toggle-sleep",
                    self.tr("静读计时结束自动停播", "Stop With Focus Timer"),
                    self.tr(
                        "专注倒计时归零后平滑淡出并停止朗读。",
                        "Fades out playback automatically when the focus timer ends.",
                    ),
                    self.store.state.tts.sleep_with_timer,
                    Action::TtsToggleSleepTimer,
                    cx,
                )),
        );

        // Dual-track engine selector & local cache status
        let cur_tts_provider = self.store.state.tts.provider.as_str();
        let mut track_row = h_flex().gap_1p5().flex_wrap();
        for (pid, label_zh, label_en) in [
            ("auto", "自动双轨", "Auto Dual-Track"),
            ("system", "纯离线系统", "Offline System"),
            ("openai_compatible", "神经语音 API", "Neural API"),
        ] {
            let active = (pid == "auto"
                && cur_tts_provider != "system"
                && cur_tts_provider != "openai_compatible")
                || cur_tts_provider == pid;
            track_row = track_row.child(self.pill_button(
                self.tr(label_zh, label_en),
                None,
                active,
                Action::TtsProvider(pid.into()),
                cx,
            ));
        }
        let (local_badge, local_detail) = tts::detect_local_engine_hint_for(en);
        let (cache_files, cache_bytes) = tts::cache_stats(&self.store.root);
        let cache_kb = cache_bytes.div_ceil(1024);
        panel = panel.child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(0.52))
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr("双轨合规听书引擎", "Compliant Dual-Track Engine")),
                        )
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(rgb(hex(&t.accent)).opacity(0.14))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(local_badge),
                        ),
                )
                .child(track_row)
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .line_height(relative(1.45))
                        .text_color(rgb(hex(&t.muted)))
                        .child(local_detail),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_1p5()
                        .pt_1()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(if cache_files == 0 {
                                    self.tr("本地语音缓存：0 段", "Audio cache: 0 segments")
                                        .to_owned()
                                } else if self.locale().is_english() {
                                    format!("Audio cache: {cache_files} segments (~{cache_kb} KB)")
                                } else {
                                    format!("本地语音缓存：{cache_files} 段（约 {cache_kb} KB）")
                                }),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .child(self.button(
                                    self.tr("清缓存", "Clear Cache"),
                                    Action::TtsClearCache,
                                    cx,
                                ))
                                .child(self.button(
                                    self.tr("配置服务", "Configure"),
                                    Action::OpenSettingsTab(SettingsTab::Tts),
                                    cx,
                                )),
                        ),
                ),
        );

        panel.into_any_element()
    }

    // ================= UI: Unified Ambient Popover (Sound Mixer + Reading Spaces) =================
    #[inline(never)]
    pub(super) fn soundscape_mixer_modal(
        &self,
        snap: MotionSnapshot,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let dark = self.is_dark();
        let en = self.locale().is_english();
        let active_tab = self.ambient_popover_tab;
        let mix = self.store.state.soundscape_mix.clamped();
        let vol_pct = (t.volume.clamp(0.05, 1.0) * 100.0).round() as u32;
        let focus_status = self.focus_timer_progress();

        let tab_bar = self.render_segmented_control(
            "ambient-popover-tab",
            vec![
                (self.tr("声音", "Sound"), "ambient-tab-sound", 0u8),
                (
                    self.tr("阅读空间", "Reading Spaces"),
                    "ambient-tab-spaces",
                    1u8,
                ),
            ],
            &active_tab,
            Action::AmbientPopoverTab,
            cx,
        );

        let sound_body = {
            let mut recipe_row = h_flex().gap_2().flex_wrap();
            for &(rid, name_zh, desc_zh) in MIXER_RECIPES {
                let (name, desc) = crate::soundscape::mixer_recipe_text(rid, name_zh, desc_zh, en);
                let selected = mix.recipe.as_deref() == Some(rid);
                recipe_row = recipe_row.child(
                    v_flex()
                        .id(SharedString::from(format!("mix-recipe-{rid}")))
                        .cursor_pointer()
                        .min_h(px(36.))
                        .px_3()
                        .py_2()
                        .gap_0p5()
                        .rounded(px(8.))
                        .bg(if selected {
                            rgb(hex(&t.accent)).opacity(0.18)
                        } else {
                            rgb(hex(&t.background)).opacity(if dark { 0.62 } else { 0.72 })
                        })
                        .border_1()
                        .border_color(if selected {
                            Hsla::from(rgb(hex(&t.accent)).opacity(0.72))
                        } else {
                            self.border_subtle()
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::ApplyMixRecipe(rid), window, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(if selected {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.text))
                                })
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(desc),
                        ),
                );
            }

            let mut tracks_col = v_flex().gap_2();
            for preset in SoundscapePreset::ALL {
                let val = preset.mix_value(&mix);
                let pct = (val * 100.0).round() as u32;
                let active = val >= 0.01;
                let toggle_target = if active { 0.0 } else { 0.65 };
                let slider_id = match preset {
                    SoundscapePreset::Rain => "mix-slider-rain",
                    SoundscapePreset::Fireplace => "mix-slider-fire",
                    SoundscapePreset::Breeze => "mix-slider-breeze",
                    SoundscapePreset::Cosmos => "mix-slider-cosmos",
                    SoundscapePreset::Train => "mix-slider-train",
                    SoundscapePreset::Piano => "mix-slider-piano",
                };
                tracks_col = tracks_col.child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .px_3()
                        .py_2()
                        .rounded(px(8.))
                        .bg(rgb(hex(&t.background)).opacity(if dark { 0.62 } else { 0.68 }))
                        .border_1()
                        .border_color(if active {
                            Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
                        } else {
                            self.border_subtle()
                        })
                        .child(
                            h_flex()
                                .id(SharedString::from(format!("mix-toggle-{}", preset.id())))
                                .cursor_pointer()
                                .w(px(156.))
                                .min_h(px(36.))
                                .gap_2()
                                .items_center()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.act(
                                        Action::SetMixTrack(preset, toggle_target),
                                        window,
                                        cx,
                                    );
                                }))
                                .child(div().size(px(8.)).rounded_full().bg(if active {
                                    rgb(self.success_hex())
                                } else {
                                    rgb(hex(&t.muted)).opacity(0.35)
                                }))
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(if active {
                                                    rgb(hex(&t.text))
                                                } else {
                                                    rgb(hex(&t.muted))
                                                })
                                                .child(preset.label_for(en)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hex(&t.muted)))
                                                .child(preset.subtitle_for(en)),
                                        ),
                                ),
                        )
                        .child(div().flex_1().min_w(px(120.)).child(
                            self.render_interactive_slider(
                                slider_id,
                                SliderTarget::MixTrack(preset),
                                val,
                                preset.label_for(en),
                                window,
                                cx,
                            ),
                        ))
                        .child(
                            div()
                                .w(px(40.))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(if active {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.muted))
                                })
                                .child(format!("{pct}%")),
                        ),
                );
            }

            v_flex()
                .gap_4()
                .when(
                    self.radio_status.playing && self.page != Page::Radio,
                    |col| col.child(self.render_sidebar_radio_mini(t, cx)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr("一键声景配方", "Sound recipes")),
                        )
                        .child(recipe_row),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr("六轨自然声景", "6 ambient tracks")),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(if en {
                                            format!("Blend: {}", mix.summary_label())
                                        } else {
                                            format!("当前配方：{}", mix.summary_label())
                                        }),
                                ),
                        )
                        .child(tracks_col),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .pt_2()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w(px(220.))
                                .gap_2p5()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(if en {
                                            format!("Volume {vol_pct}%")
                                        } else {
                                            format!("总音量 {vol_pct}%")
                                        }),
                                )
                                .child(div().flex_1().min_w(px(120.)).child(
                                    self.render_interactive_slider(
                                        "mix-slider-master",
                                        SliderTarget::MasterVolume,
                                        t.volume.clamp(0.05, 1.0),
                                        self.tr("总输出音量", "Master Volume"),
                                        window,
                                        cx,
                                    ),
                                )),
                        )
                        .child(
                            self.button_with_icon(
                                if self.audio.is_some() {
                                    self.tr("停止声景", "Mute Sound")
                                } else {
                                    self.tr("开启声景", "Play Sound")
                                },
                                if self.audio.is_some() {
                                    IconName::VolumeX
                                } else {
                                    IconName::AudioLines
                                },
                                Action::Audio,
                                cx,
                            )
                            .primary(),
                        ),
                )
        };

        let spaces_body = {
            let all = self.all_themes();
            let mut grid = h_flex().gap_2p5().flex_wrap().items_stretch();
            for (idx, preset) in all.iter().enumerate() {
                let selected = t.id == preset.id;
                let dot_hex = hex(&preset.accent);
                let note = Self::theme_card_meta(&preset.id, self.locale());
                let display_name = Self::theme_display_name(preset, self.locale());
                grid = grid.child(
                    div()
                        .id(SharedString::from(format!("ambient-theme-{idx}")))
                        .debug_selector(move || format!("ambient-theme-{idx}"))
                        .cursor_pointer()
                        .w(px(280.))
                        .px_3()
                        .py_2p5()
                        .rounded(px(8.))
                        .bg(if selected {
                            rgb(hex(&t.accent)).opacity(if dark { 0.22 } else { 0.12 })
                        } else {
                            rgb(hex(&t.background)).opacity(if dark { 0.80 } else { 0.72 })
                        })
                        .border_1()
                        .border_color(if selected {
                            Hsla::from(rgb(hex(&t.accent)).opacity(0.85))
                        } else {
                            self.border_subtle()
                        })
                        .hover(|s| {
                            s.bg(self.hover_surface())
                                .border_color(rgb(hex(&t.accent)).opacity(0.55))
                        })
                        .active(|s| s.bg(self.active_surface()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::PickTheme(idx), window, cx);
                        }))
                        .child(
                            h_flex()
                                .gap_2p5()
                                .items_center()
                                .child(
                                    div()
                                        .size(px(22.))
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(rgb(hex(&preset.paper)))
                                        .border_2()
                                        .border_color(rgb(dot_hex))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(div().size(px(8.)).rounded_full().bg(rgb(dot_hex))),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_0p5()
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .items_center()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_size(px(TEXT_BODY))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .font_family(self.ui_font())
                                                        .text_color(rgb(hex(&t.text)))
                                                        .text_ellipsis()
                                                        .child(display_name),
                                                )
                                                .when(selected, |row| {
                                                    row.child(
                                                        Icon::new(IconName::Check)
                                                            .size(px(13.))
                                                            .text_color(rgb(hex(&t.accent))),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hex(&t.muted)))
                                                .text_ellipsis()
                                                .child(note),
                                        ),
                                ),
                        ),
                );
            }

            v_flex()
                .gap_3p5()
                .child(grid)
                .child(self.render_switch_setting_row(
                    "daylight-auto-pill",
                    self.tr("昼夜护眼随动", "Circadian daylight auto"),
                    self.tr(
                        "傍晚与深夜自动柔化色温，白天保持清透纸面",
                        "Softens paper warmth at dusk and night automatically",
                    ),
                    self.store.state.daylight_auto,
                    Action::ToggleDaylightAuto,
                    cx,
                ))
                .child(
                    h_flex().justify_end().pt_1().child(
                        self.button_with_icon(
                            self.tr("打开完整空间设置", "Open Space Settings"),
                            IconName::Settings2,
                            Action::OpenSettingsTab(SettingsTab::Spaces),
                            cx,
                        )
                        .outline(),
                    ),
                )
        };

        div()
            .id("soundscape-mixer-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(rgb(0x060910).opacity(0.56))
            .on_click(cx.listener(|this, _, window, cx| {
                this.act(Action::CloseMixer, window, cx);
            }))
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if this.active_slider_drag.is_some() {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_slider_drag(event.position, window, cx);
                    } else {
                        this.finish_slider_drag(window, cx);
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_slider_drag(window, cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_slider_drag(window, cx);
                }),
            )
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(
                v_flex()
                    .id("soundscape-mixer-dialog")
                    .debug_selector(|| "soundscape-mixer-dialog".into())
                    .relative()
                    .overflow_hidden()
                    .w(px(640.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_4()
                    .rounded(px(10.))
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(prism::prism_beam_horizontal(snap, 2.0, 0.9, false)),
                    )
                    .when_some(self.modal_inline_error(), |el, err| el.child(err))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(tab_bar)
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .child(
                                        div()
                                            .id("vial-trigger")
                                            .debug_selector(|| "vial-trigger".into())
                                            .cursor_pointer()
                                            .min_h(px(32.))
                                            .px_2p5()
                                            .py_1()
                                            .rounded(px(8.))
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .bg(if focus_status.is_some() {
                                                Hsla::from(rgb(hex(&t.accent)).opacity(if dark {
                                                    0.20
                                                } else {
                                                    0.12
                                                }))
                                            } else {
                                                self.subtle_surface()
                                            })
                                            .border_1()
                                            .border_color(self.border_subtle())
                                            .hover(|s| s.bg(self.hover_surface()))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.act(Action::ToggleTimerPicker, window, cx);
                                            }))
                                            .child(
                                                Icon::new(IconName::Timer)
                                                    .size(px(13.))
                                                    .text_color(if focus_status.is_some() {
                                                        rgb(hex(&t.accent))
                                                    } else {
                                                        rgb(hex(&t.muted))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .font_family(self.ui_font())
                                                    .text_color(if focus_status.is_some() {
                                                        rgb(hex(&t.accent))
                                                    } else {
                                                        rgb(hex(&t.text))
                                                    })
                                                    .child(if let Some((_, rem)) = focus_status {
                                                        format!("{:02}:{:02}", rem / 60, rem % 60)
                                                    } else {
                                                        self.tr("静读计时", "Timer").to_owned()
                                                    }),
                                            ),
                                    )
                                    .child(self.button_with_icon(
                                        self.tr("关闭", "Close"),
                                        IconName::X,
                                        Action::CloseMixer,
                                        cx,
                                    )),
                            ),
                    )
                    .child(if active_tab == 0 {
                        sound_body.into_any_element()
                    } else {
                        spaces_body.into_any_element()
                    }),
            )
            .into_any_element()
    }

    // ================= UI: Settings Cards on Page::Themes =================
    #[inline(never)]
    pub(super) fn settings_ai_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let cur_provider = self.store.state.ai.provider.as_str();
        let is_local = self.store.state.ai.is_local();

        let presets: &[(&str, &str, &str)] = &[
            ("deepseek", "DeepSeek", "DeepSeek"),
            ("qwen", "通义千问", "Qwen"),
            ("siliconflow", "硅基流动", "SiliconFlow"),
            ("openai", "OpenAI", "OpenAI"),
            ("ollama", "Ollama 离线", "Ollama Local"),
            ("lmstudio", "LM Studio 离线", "LM Studio Local"),
            ("llamacpp", "llama.cpp 离线", "llama.cpp Local"),
            ("custom", "自定义大模型 URL", "Custom LLM URL"),
        ];
        let mut preset_pills = h_flex().gap_1p5().flex_wrap();
        for &(pid, label_zh, label_en) in presets {
            let selected = cur_provider == pid;
            let pid_owned = pid.to_owned();
            preset_pills = preset_pills.child(
                div()
                    .id(SharedString::from(format!("ai-preset-{pid}")))
                    .cursor_pointer()
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.20)
                    } else {
                        rgb(hex(&t.background)).opacity(if is_dark { 0.65 } else { 0.78 })
                    })
                    .border_1()
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.70))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(if selected {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.text))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::SelectAiPreset(pid_owned.clone()), window, cx);
                    }))
                    .child(self.tr(label_zh, label_en)),
            );
        }

        v_flex()
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("大模型引擎", "AI engine")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .child(self.tr(
                                        "AI 共读引擎（本地离线大模型 / 任意大模型 URL）",
                                        "AI Reading Engine (Local Offline LLM / Custom URL)",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(mood::provider_display_name(cur_provider)),
                    ),
            )
            .child(preset_pills)
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(230.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "大模型 URL（支持 Base URL 或完整接口路径）",
                                        "Model Endpoint URL (Base URL or Full Path)",
                                    )),
                            )
                            .child(Input::new(&self.ai_base_url_input)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(200.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr("模型名称（Model ID）", "Model ID")),
                            )
                            .child(Input::new(&self.ai_model_input)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(230.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if is_local || cur_provider == "custom" {
                                        self.tr(
                                            "API Key（离线/免鉴权 URL 可留空 · 仅存本机）",
                                            "API Key (Optional for local / unauthenticated endpoints)",
                                        )
                                    } else {
                                        self.tr(
                                            "API Key（仅存本机 secrets.json，永不同步）",
                                            "API Key (Stored locally in secrets.json only, never synced)",
                                        )
                                    }),
                            )
                            .child(Input::new(&self.ai_key_input).mask_toggle()),
                    ),
            )
            .when(!self.discovered_ai_models.is_empty(), |card| {
                let mut chips = h_flex().gap_1p5().flex_wrap();
                for model_id in &self.discovered_ai_models {
                    let selected = self.store.state.ai.model == *model_id;
                    let mid = model_id.clone();
                    chips = chips.child(
                        div()
                            .id(SharedString::from(format!("discovered-model-{model_id}")))
                            .cursor_pointer()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(if selected {
                                rgb(hex(&t.accent)).opacity(0.22)
                            } else {
                                rgb(hex(&t.background)).opacity(0.66)
                            })
                            .border_1()
                            .border_color(if selected {
                                Hsla::from(rgb(hex(&t.accent)).opacity(0.72))
                            } else {
                                self.border_subtle()
                            })
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(if selected {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.text))
                            })
                            .min_h(px(32.))
                            .flex()
                            .items_center()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::PickDiscoveredModel(mid.clone()), window, cx);
                            }))
                            .child(model_id.clone()),
                    );
                }
                card.child(
                    v_flex()
                        .gap_1p5()
                        .p_3()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.52))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(self.tr(
                                    "已发现可用模型（点击即可一键选用）：",
                                    "Discovered Models (click to select):",
                                )),
                        )
                        .child(chips),
                )
            })
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(if is_local {
                        self.tr(
                            "离线大模型模式：支持本机或局域网 Ollama（11434）、LM Studio（1234）、llama.cpp（8080）与 vLLM。推理全程不出内网、断网可用、零 API 费用；点击下方「测试连接并拉取模型」可自动列出已安装模型。",
                            "Offline LLM mode supports Ollama (11434), LM Studio (1234), llama.cpp (8080), and vLLM on localhost or LAN. Click “Test & Fetch Models” to discover installed models.",
                        )
                    } else if cur_provider == "custom" {
                        self.tr(
                            "自定义 URL 模式：兼容任意 OpenAI 协议地址，可直接粘贴根域名、/v1 地址（如 OpenRouter、One-API、New-API、Gemini 兼容端点）或完整 .../chat/completions、.../responses 路径；局域网/免鉴权中转允许留空 Key。",
                            "Custom URL mode works with any OpenAI-compatible endpoint (root, /v1, /chat/completions, or /responses). Leave API Key blank for local relays.",
                        )
                    } else {
                        self.tr(
                            "配置后将同时驱动「防剧透前情提要」「动态人物关系图谱」「段落共读」与「此刻心情」；保留原有 .env.local 自动兼容。",
                            "Powers Spoiler-Free Recaps, Character Graph, Passage Echoes, and Mood Journal replies; remains compatible with .env.local.",
                        )
                    }),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .items_center()
                    .flex_wrap()
                    .child(
                        self.button_with_icon(
                            self.tr("保存 AI 配置", "Save AI Settings"),
                            IconName::Check,
                            Action::SaveAiSettings,
                            cx,
                        )
                        .primary(),
                    )
                    .child(
                        self.button_with_icon(
                            if self.ai_test_rx.is_some() {
                                self.tr("正在检测并拉取模型…", "Testing & Fetching Models…")
                            } else {
                                self.tr("测试连接并拉取模型", "Test & Fetch Models")
                            },
                            IconName::RefreshCw,
                            Action::TestAiConnection,
                            cx,
                        )
                        .outline()
                        .disabled(self.ai_test_rx.is_some()),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn settings_tts_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let cur_provider = self.store.state.tts.provider.as_str();
        let (local_badge, local_detail) = tts::detect_local_engine_hint_for(en);
        let (cache_files, cache_bytes) = tts::cache_stats(&self.store.root);
        let cache_kb = cache_bytes.div_ceil(1024);
        let runtime_cfg = tts::TtsRuntimeConfig::from_store(
            &self.store.state.tts,
            &self.store.state.ai,
            &self.store.load_secrets(),
            &self.store.root,
        );
        let api_ready = runtime_cfg.can_use_api();

        let tracks: &[(&str, &str, &str)] = &[
            ("auto", "自动双轨（推荐）", "Auto Dual-Track (Recommended)"),
            ("system", "纯离线系统语音", "Offline System Speech"),
            (
                "openai_compatible",
                "云端 / 本地神经语音 API",
                "Cloud / Local Neural TTS API",
            ),
        ];
        let mut track_pills = h_flex().gap_2().flex_wrap();
        for &(pid, label_zh, label_en) in tracks {
            let selected =
                (pid == "auto" && cur_provider != "system" && cur_provider != "openai_compatible")
                    || cur_provider == pid;
            let pid_owned = pid.to_owned();
            track_pills = track_pills.child(
                div()
                    .id(SharedString::from(format!("settings-tts-track-{pid}")))
                    .cursor_pointer()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.20)
                    } else {
                        rgb(hex(&t.background)).opacity(if is_dark { 0.65 } else { 0.78 })
                    })
                    .border_1()
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.70))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .text_color(if selected {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.text))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::TtsProvider(pid_owned.clone()), window, cx);
                    }))
                    .child(self.tr(label_zh, label_en)),
            );
        }

        v_flex()
            .id("settings-tts-card")
            .debug_selector(|| "settings-tts-card".into())
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("双轨有声朗读", "Audiobook TTS")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .child(self.tr(
                                        "双轨合规听书引擎（离线系统语音 + 神经语音 API）",
                                        "Compliant Dual-Track Audiobook Engine (System + Neural API)",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .flex_wrap()
                            .child(
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.12))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if self.locale().is_english() {
                                        format!("Local: {local_badge}")
                                    } else {
                                        format!("本机：{local_badge}")
                                    }),
                            )
                            .child(
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.background)).opacity(0.75))
                                    .border_1()
                                    .border_color(self.border_subtle())
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if api_ready {
                                        self.tr("神经语音 API 已就绪", "Neural TTS Ready")
                                    } else {
                                        self.tr("神经语音 API 未配置", "Neural TTS Not Set")
                                    }),
                            ),
                    ),
            )
            .child(track_pills)
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(260.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "独立语音服务 URL（留空则复用上方 AI 端点；本地 Kokoro 如 http://127.0.0.1:8880/v1）",
                                        "Dedicated TTS URL (leave blank to reuse AI endpoint; e.g. Kokoro http://127.0.0.1:8880/v1)",
                                    )),
                            )
                            .child(Input::new(&self.tts_api_base_input)),
                    )
                    .child(
                        v_flex()
                            .w(px(240.))
                            .max_w_full()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "语音模型名（OpenAI tts-1 / Kokoro kokoro）",
                                        "Speech Model (OpenAI tts-1 / Kokoro)",
                                    )),
                            )
                            .child(Input::new(&self.tts_model_input)),
                    ),
            )
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(if self.locale().is_english() {
                        format!(
                            "{local_detail}. Auto mode prefers compliant /audio/speech APIs with local tts_cache/ reuse, and falls back smoothly to offline system speech."
                        )
                    } else {
                        format!(
                            "{local_detail}。自动双轨优先调用合规 `/audio/speech` 服务并按段写入本地 `tts_cache/` 复用，无网络或未配置时零门槛切换至本机离线语音。"
                        )
                    }),
            )
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_2p5()
                            .items_center()
                            .flex_wrap()
                            .child(
                                self.button_with_icon(
                                    self.tr("保存听书配置", "Save TTS Settings"),
                                    IconName::Check,
                                    Action::SaveTtsSettings,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("清理听书音频缓存", "Clear Audio Cache"),
                                    IconName::X,
                                    Action::TtsClearCache,
                                    cx,
                                )
                                .outline(),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if cache_files == 0 {
                                self.tr(
                                    "当前磁盘缓存：0 段（0 KB）",
                                    "Disk cache: 0 segments (0 KB)",
                                )
                                .to_owned()
                            } else if self.locale().is_english() {
                                format!("Disk cache: {cache_files} segments (~{cache_kb} KB)")
                            } else {
                                format!("当前磁盘缓存：{cache_files} 段（约 {cache_kb} KB）")
                            }),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn settings_sync_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let sync = &self.store.state.sync;
        let mode = sync.mode.as_str();

        let modes: &[(&str, &str, &str)] = &[
            ("off", "暂不开启", "Off"),
            (
                "github",
                "GitHub 私有仓库（推荐）",
                "GitHub Private Repo (Recommended)",
            ),
            (
                "folder",
                "同步盘目录（坚果云 / OneDrive）",
                "Cloud Drive Folder (iCloud / OneDrive)",
            ),
        ];
        let mut mode_pills = h_flex().gap_2().flex_wrap();
        for &(mid, label_zh, label_en) in modes {
            let selected = mode == mid;
            let mid_owned = mid.to_owned();
            mode_pills = mode_pills.child(
                div()
                    .id(SharedString::from(format!("sync-mode-{mid}")))
                    .cursor_pointer()
                    .px_3()
                    .py_1p5()
                    .rounded_full()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.20)
                    } else {
                        rgb(hex(&t.background)).opacity(if is_dark { 0.65 } else { 0.78 })
                    })
                    .border_1()
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.70))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .min_h(px(32.))
                    .flex()
                    .items_center()
                    .text_color(if selected {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.text))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::SelectSyncMode(mid_owned.clone()), window, cx);
                    }))
                    .child(self.tr(label_zh, label_en)),
            );
        }

        let mut card = v_flex()
            .id("settings-sync-card")
            .debug_selector(|| "settings-sync-card".into())
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("多端同步", "Multi-device sync")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .child(self.tr(
                                        "多端双向同步（零服务器 · 冲突无损合并）",
                                        "Multi-Device Sync (Serverless · Lossless Merge)",
                                    )),
                            ),
                    )
                    .when_some(sync.last_sync_at.as_ref(), |el, ts| {
                        let formatted = ts.chars().take(19).collect::<String>().replace('T', " ");
                        el.child(
                            div()
                                .px_2p5()
                                .py_1()
                                .rounded_full()
                                .bg(rgb(self.success_hex()).opacity(0.14))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(self.success_hex()))
                                .child(if self.locale().is_english() {
                                    format!("Last sync: {formatted}")
                                } else {
                                    format!("最近同步：{formatted}")
                                }),
                        )
                    }),
            )
            .child(mode_pills);

        if mode == "github" {
            card = card
                .child(
                    h_flex()
                        .gap_4()
                        .flex_wrap()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(180.))
                                .gap_1()
                                .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("GitHub 用户名（Owner）", "GitHub Owner")),
                                    )
                                    .child(Input::new(&self.sync_owner_input)),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(200.))
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("私有仓库名（Repo）", "Private Repository")),
                                    )
                                    .child(Input::new(&self.sync_repo_input)),
                            )
                            .child(
                                v_flex()
                                    .w(px(130.))
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("分支（Branch）", "Branch")),
                                    )
                                    .child(Input::new(&self.sync_branch_input)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .flex_wrap()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(260.))
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr(
                                                "Personal Access Token（仅存本机，绝不提交到仓库）",
                                                "Personal Access Token (Local only, never uploaded)",
                                            )),
                                    )
                                    .child(Input::new(&self.sync_token_input).mask_toggle()),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(220.))
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr(
                                                "GitHub API 地址（可填镜像代理）",
                                                "GitHub API Base URL (optional proxy)",
                                            )),
                                    )
                                    .child(Input::new(&self.sync_api_base_input)),
                            ),
                    )
                    .child(
                        div()
                            .p_3()
                            .rounded_xl()
                            .bg(rgb(hex(&t.accent)).opacity(0.08))
                            .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .line_height(relative(1.6))
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "安全建议：请在 GitHub 新建一个 Private 私有仓库（如 glow-reading-sync），创建 Fine-grained Token 且只勾选该仓库的 Contents: Read and write。同步基于无损三向合并，多台电脑同时划线、写手账、更新进度绝不互相覆盖；API Key 与 Token 严格留在各设备本地。",
                            "Tip: Create a private GitHub repo (e.g. glow-reading-sync) with a Fine-grained Token scoped only to Contents: Read and write. Lossless 3-way merge protects concurrent highlights, journal entries, and progress; secrets stay local.",
                        )),
                );
        } else if mode == "folder" {
            card = card.child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .flex_wrap()
                    .p_3()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.58))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(if sync.folder_path.is_empty() {
                                self.tr(
                                    "尚未选择目录（可指向坚果云、OneDrive、iCloud Drive 或 Syncthing 本地目录）",
                                    "No folder chosen (select an iCloud Drive, OneDrive, Dropbox, or Syncthing folder)",
                                )
                                .to_owned()
                            } else if self.locale().is_english() {
                                format!("Sync folder: {}", sync.folder_path)
                            } else {
                                format!("当前同步目录：{}", sync.folder_path)
                            }),
                    )
                    .child(self.button_with_icon(
                        self.tr("选择目录", "Choose Folder"),
                        IconName::Download,
                        Action::PickSyncFolder,
                        cx,
                    )),
            );
        }

        if mode != "off" {
            let en = self.locale().is_english();
            let current_pass = self.sync_passphrase_input.read(cx).value();
            let strength = e2ee::passphrase_strength(&current_pass);
            let strength_color = match strength {
                e2ee::PassphraseStrength::Strong => self.success_hex(),
                e2ee::PassphraseStrength::Good => hex(&t.accent),
                e2ee::PassphraseStrength::Weak => self.warning_hex(),
                e2ee::PassphraseStrength::Empty => hex(&t.muted),
            };

            card = card
                .child(
                    v_flex()
                        .gap_2p5()
                        .child(self.render_switch_setting_row(
                            "sync-toggle-e2ee",
                            self.tr("零知识端到端加密 (AES-256-GCM)", "Zero-Knowledge E2EE (AES-256-GCM)"),
                            self.tr(
                                "使用同步口令在本地加密书单与日记后再上传，云端无法窥探明文。",
                                "Encrypts snapshots locally with your passphrase before upload.",
                            ),
                            sync.e2ee_enabled,
                            Action::ToggleSyncE2ee,
                            cx,
                        ))
                        .child(self.render_switch_setting_row(
                            "sync-toggle-books",
                            self.tr("同步 ≤15MB 电子书原文", "Sync ≤15MB Book Files"),
                            self.tr(
                                "关闭时仅同步阅读进度、高亮与手账，节省流量与仓库体积。",
                                "When off, syncs reading positions, highlights, and journal notes only.",
                            ),
                            sync.sync_books,
                            Action::ToggleSyncBooks,
                            cx,
                        ))
                        .child(self.render_switch_setting_row(
                            "sync-toggle-exit",
                            self.tr("退出时自动同步", "Auto-Sync on Exit"),
                            self.tr(
                                "关闭微光桌面端前静默执行一次双向无损合并。",
                                "Runs a silent lossless two-way merge when closing Glow Reading.",
                            ),
                            sync.auto_sync_on_exit,
                            Action::ToggleSyncOnExit,
                            cx,
                        )),
                )
                .when(sync.e2ee_enabled || !current_pass.trim().is_empty(), |el| {
                    el.child(
                        v_flex()
                            .p_3p5()
                            .gap_2p5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.64 } else { 0.72 }))
                            .border_1()
                            .border_color(if sync.e2ee_enabled {
                                Hsla::from(rgb(self.success_hex()).opacity(0.45))
                            } else {
                                self.border_subtle()
                            })
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .child(self.tr(
                                                "零知识同步密钥 / 恢复密钥（仅存本机 secrets.json，同时用于加密 .glowbackup）",
                                                "Zero-Knowledge Sync Passphrase (Local secrets.json only · also encrypts .glowbackup)",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(rgb(strength_color).opacity(0.14))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(strength_color))
                                            .child(if en {
                                                format!("Strength: {}", strength.label(true))
                                            } else {
                                                format!("密钥强度：{}", strength.label(false))
                                            }),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(260.))
                                            .child(
                                                Input::new(&self.sync_passphrase_input)
                                                    .mask_toggle()
                                                    .w_full(),
                                            ),
                                    )
                                    .child(self.button_with_icon(
                                        self.tr("复制密钥", "Copy Key"),
                                        IconName::Copy,
                                        Action::CopySyncPassphrase,
                                        cx,
                                    ))
                                    .child(self.button_with_icon(
                                        self.tr("生成高强度恢复密钥", "Generate Recovery Key"),
                                        IconName::ShieldCheck,
                                        Action::GenerateSyncPassphrase,
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.55))
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "采用 PBKDF2-HMAC-SHA256（150,000 轮）+ AES-256-GCM 在本机加密快照与电子书原文，云端只看到密文且提交记录自动脱敏；请妥善保管密钥以便在新设备解密。",
                                        "Encrypts snapshots and EPUBs locally with PBKDF2-HMAC-SHA256 (150,000 rounds) + AES-256-GCM before upload, with redacted commit logs. Keep a backup of your key for other devices.",
                                    )),
                            ),
                    )
                })
                .when_some(sync.last_sync_summary.as_ref(), |el, sum| {
                    el.child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if en {
                                format!("Last sync summary: {sum}")
                            } else {
                                format!("上次同步记录：{sum}")
                            }),
                    )
                })
                .child(
                    h_flex()
                        .gap_2p5()
                        .flex_wrap()
                        .child(
                            self.button_with_icon(
                                if self.sync_rx.is_some() {
                                    self.tr("正在双向同步…", "Syncing…")
                                } else {
                                    self.tr("立即双向同步", "Sync Now")
                                },
                                IconName::RefreshCw,
                                Action::RunSyncNow,
                                cx,
                            )
                            .primary()
                            .disabled(self.sync_rx.is_some()),
                        )
                        .child(
                            self.button_with_icon(
                                if self.sync_test_rx.is_some() {
                                    self.tr("正在验证…", "Verifying…")
                                } else {
                                    self.tr("测试连接", "Test Connection")
                                },
                                IconName::ShieldCheck,
                                Action::TestSyncConnection,
                                cx,
                            )
                            .outline()
                            .disabled(self.sync_test_rx.is_some()),
                        )
                        .child(self.button_with_icon(
                            self.tr("保存设置", "Save Sync Settings"),
                            IconName::Check,
                            Action::SaveSyncSettings,
                            cx,
                        )),
                );
        }

        card.into_any_element()
    }

    #[inline(never)]
    pub(super) fn settings_diagnostics_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let fallback_report;
        let report = match &self.health_report {
            Some(r) => r,
            None => {
                fallback_report = self.store.health_report().unwrap_or_default();
                &fallback_report
            }
        };
        let healthy = report.is_healthy();
        let e2ee_ready = report.e2ee_enabled && report.has_sync_passphrase;

        let stat_pill = |label: String, value: String, accent_tint: bool| {
            v_flex()
                .px_3p5()
                .py_2p5()
                .gap_0p5()
                .rounded_xl()
                .bg(if accent_tint {
                    rgb(hex(&t.accent)).opacity(0.11)
                } else {
                    rgb(hex(&t.background)).opacity(if is_dark { 0.62 } else { 0.72 })
                })
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.display_font())
                        .text_color(if accent_tint {
                            rgb(hex(&t.accent))
                        } else {
                            rgb(hex(&t.text))
                        })
                        .child(value),
                )
        };

        let metrics_row = h_flex()
            .gap_2p5()
            .flex_wrap()
            .child(stat_pill(
                self.tr("SQLite 完整性", "SQLite Integrity").into(),
                if report.db_ok {
                    if en {
                        format!("Healthy (v{})", report.schema_version)
                    } else {
                        format!("正常（v{}）", report.schema_version)
                    }
                } else {
                    self.tr("建议立即修复", "Needs Repair").into()
                },
                report.db_ok,
            ))
            .child(stat_pill(
                self.tr("FTS5 跨书记忆索引", "FTS5 Memory Index").into(),
                if en {
                    format!("{} entries", report.fts_indexed_count)
                } else {
                    format!("{} 条记忆", report.fts_indexed_count)
                },
                false,
            ))
            .child(stat_pill(
                self.tr("书库 / 划线 / 手账", "Books / Notes / Journal")
                    .into(),
                format!(
                    "{} / {} / {}",
                    report.book_count, report.highlight_count, report.journal_count
                ),
                false,
            ))
            .child(stat_pill(
                self.tr("本地数据总占用", "Local Disk Footprint").into(),
                format!(
                    "{} (DB {})",
                    diagnostics::format_bytes(report.total_bytes),
                    diagnostics::format_bytes(report.db_bytes)
                ),
                false,
            ))
            .child(stat_pill(
                self.tr("零知识加密状态", "Zero-Knowledge Shield").into(),
                if e2ee_ready {
                    self.tr("AES-256-GCM 已就绪", "AES-256-GCM Ready").into()
                } else if report.has_sync_passphrase {
                    self.tr("备份加密密钥已设置", "Backup Key Ready").into()
                } else {
                    self.tr("仅本地离线模式", "Local-Only Mode").into()
                },
                e2ee_ready,
            ));

        v_flex()
            .id("settings-diagnostics-card")
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("本地备份与诊断", "Health & backup")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .child(self.tr(
                                        "本地健康诊断与完整备份中心",
                                        "Local Health Diagnostics & Full Backup Center",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(if healthy {
                                rgb(self.success_hex()).opacity(0.14)
                            } else {
                                rgb(self.warning_hex()).opacity(0.16)
                            })
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(if healthy {
                                rgb(self.success_hex())
                            } else {
                                rgb(self.warning_hex())
                            })
                            .child(if healthy {
                                self.tr("所有本地数据健康", "All Local Data Healthy")
                            } else {
                                self.tr("发现可修复项", "Action Recommended")
                            }),
                    ),
            )
            .child(metrics_row)
            .when(
                !report.orphan_book_dirs.is_empty() || !report.missing_book_titles.is_empty(),
                |el| {
                    el.child(
                        div()
                            .p_3()
                            .rounded_xl()
                            .bg(rgb(self.warning_hex()).opacity(0.10))
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.55))
                            .text_color(rgb(hex(&t.text)))
                            .child(if en {
                                format!(
                                    "Detected {} orphan folder(s) ({} reclaimable) and {} book(s) missing local EPUB files.",
                                    report.orphan_book_dirs.len(),
                                    diagnostics::format_bytes(report.reclaimable_bytes),
                                    report.missing_book_titles.len()
                                )
                            } else {
                                format!(
                                    "检测到 {} 个可清理的冗余书籍目录（可释放 {}），以及 {} 本缺失本地 EPUB 文件的书目。",
                                    report.orphan_book_dirs.len(),
                                    diagnostics::format_bytes(report.reclaimable_bytes),
                                    report.missing_book_titles.len()
                                )
                            }),
                    )
                },
            )
            .when_some(self.last_diagnostics_note.as_ref(), |el, note| {
                el.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .child(note.clone()),
                )
            })
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "完整备份包（.glowbackup）包含你的全部书目、划线、手账、阅读记录、自定义主题与书房 EPUB 文件，绝不包含 API Key 或 Token；若已填写同步密钥，导出时将自动以 AES-256-GCM 全包端到端加密。恢复时采用无损合并，不会覆盖设备上的新笔记。",
                        "Full backups (.glowbackup) bundle books, highlights, journal entries, sessions, custom themes, and EPUBs, with zero API keys or tokens. When a sync passphrase is set, backups are AES-256-GCM encrypted. Restore merges cleanly without overwriting local notes.",
                    )),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .child(
                        self.button_with_icon(
                            self.tr("导出完整备份 (.glowbackup)", "Export Full Backup (.glowbackup)"),
                            IconName::Download,
                            Action::ExportFullBackup,
                            cx,
                        )
                        .primary(),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("从备份无损恢复", "Restore Backup"),
                            IconName::Plus,
                            Action::ImportFullBackup,
                            cx,
                        )
                        .outline(),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("重建索引并优化数据库", "Rebuild Index & Optimize DB"),
                            IconName::RefreshCw,
                            Action::RepairDatabase,
                            cx,
                        )
                        .outline(),
                    )
                    .child(self.button_with_icon(
                        self.tr("刷新健康诊断", "Refresh Health Check"),
                        IconName::RefreshCw,
                        Action::RefreshDiagnostics,
                        cx,
                    ))
                    .child(self.button_with_icon(
                        self.tr("导出脱敏诊断 (.json)", "Export Diagnostics (.json)"),
                        IconName::ShieldCheck,
                        Action::ExportDiagnosticsReport,
                        cx,
                    )),
            )
            .into_any_element()
    }
}

fn relation_tone_color(tone: &str, default_accent: u32) -> u32 {
    match tone {
        "family" => 0x34d399,
        "conflict" => 0xfb7185,
        "mystery" => 0xf59e0b,
        _ => default_accent,
    }
}
