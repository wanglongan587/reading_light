use super::*;
use crate::soundscape::MIXER_RECIPES;
use glow_core::{book_context, model::CompanionCitationIssue};

/// 「正在读」条的倍速步长（R05 §1：0.5–2.0，步长 0.05）。
const TTS_RATE_STEP: f32 = 0.05;

#[derive(Clone, Debug, Default)]
pub(super) struct CompletionUiState {
    pub book_id: String,
    pub ticket_entry_id: Option<String>,
    pub finished_date: Option<String>,
    pub selected_highlight_id: Option<String>,
    pub custom_mode: bool,
}

/// AI 共读引用条目（UI 侧形状）：点击后发 `Action::Locate(cfi)` 回到原文。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CompanionEvidenceRow {
    pub id: String,
    pub chapter_title: String,
    pub quote: String,
    pub cfi: String,
}

/// 引用条目只显示一段短摘录，完整段落回到原文再看。
fn short_evidence_quote(quote: &str) -> String {
    const MAX_CHARS: usize = 64;
    let trimmed = quote.trim();
    if trimmed.chars().count() <= MAX_CHARS {
        trimmed.to_owned()
    } else {
        let head: String = trimmed.chars().take(MAX_CHARS).collect();
        format!("{head}…")
    }
}

/// 换音色后重新分句时，按 CFI 锚点找回「当前正在读的那一句」。
///
/// 旧实现直接把旧片段下标（`TtsStatus.segment_index`）套到重新分句的结果上；分句方式一变
/// （实测一本 22 章的书：3701 段 → 5478 段）下标就不再对应同一句，切换音色会跳句。
/// 现在先用当前片段的章节内字符偏移生成**可反向解析的 CFI 锚点**，再严格解析回新片段表；
/// 锚点生成失败时退回与分句无关的偏移匹配，最后才保守钳制旧下标。
pub(super) fn tts_resume_index_in(
    parsed: &glow_core::book_context::ParsedEpubBook,
    current: Option<&book_context::TtsSegment>,
    previous_index: usize,
    replanned: &[book_context::TtsSegment],
) -> usize {
    let clamp = || previous_index.min(replanned.len().saturating_sub(1));
    let Some(current) = current else {
        return clamp();
    };
    if let Ok(cfi) =
        book_context::tts_position_cfi_in(parsed, current.chapter_index, current.char_start)
        && let Ok(idx) = book_context::tts_segment_index_for_cfi_in(parsed, replanned, &cfi)
    {
        return idx;
    }
    book_context::tts_segment_index_at(replanned, current.chapter_index, current.char_start)
        .unwrap_or_else(clamp)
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

    pub(super) fn resolve_completion_date(&self, book_id: &str) -> String {
        if let Some(ticket) = self.store.find_ticket_for_book(book_id)
            && let Some(ymd) = ticket.created_at.get(..10)
            && !ymd.trim().is_empty()
        {
            return ymd.to_owned();
        }
        if let Some(book) = self.store.state.books.iter().find(|b| b.id == book_id)
            && let Some(ymd) = book.finished_at.as_deref().and_then(|ts| ts.get(..10))
            && !ymd.trim().is_empty()
        {
            return ymd.to_owned();
        }
        today_ymd()
    }

    pub(super) fn completion_ui_state(&self, book_id: &str) -> CompletionUiState {
        if let Some(state) = self.completion_ui_state.as_ref()
            && state.book_id == book_id
        {
            return state.clone();
        }
        let book = self.store.state.books.iter().find(|b| b.id == book_id);
        let existing_ticket = self.store.find_ticket_for_book(book_id);
        if let Some(ticket) = existing_ticket {
            let saved_quote = ticket
                .echo
                .quotes
                .first()
                .map(|q| q.text.trim())
                .filter(|s| !s.is_empty());
            let matched_hl_id = saved_quote.and_then(|qtext| {
                book.and_then(|b| {
                    b.highlights
                        .iter()
                        .find(|h| h.text.trim() == qtext)
                        .map(|h| h.id.clone())
                })
            });
            return CompletionUiState {
                book_id: book_id.to_owned(),
                ticket_entry_id: Some(ticket.id.clone()),
                finished_date: Some(self.resolve_completion_date(book_id)),
                custom_mode: matched_hl_id.is_none(),
                selected_highlight_id: matched_hl_id,
            };
        }
        let latest_id = book.and_then(|b| b.highlights.last()).map(|h| h.id.clone());
        CompletionUiState {
            book_id: book_id.to_owned(),
            ticket_entry_id: None,
            finished_date: Some(self.resolve_completion_date(book_id)),
            custom_mode: latest_id.is_none(),
            selected_highlight_id: latest_id,
        }
    }

    pub(super) fn set_completion_ui_state(&mut self, state: CompletionUiState) {
        self.completion_ui_state = Some(state);
    }

    pub(super) fn clear_completion_ui_state(&mut self) {
        self.completion_ui_state = None;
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
            .or_else(|| {
                ui.ticket_entry_id
                    .is_none()
                    .then(|| book.highlights.last())
                    .flatten()
            });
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
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再打开完读仪式。",
                "Journal Privacy Lock is active. Unlock your journal before opening the closing ritual."
            )
        );
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .context(self.tr("未找到这本书", "Book not found"))?
            .clone();
        let existing_ticket = self.store.find_ticket_for_book(book_id).cloned();
        let highlights: Vec<String> = book.highlights.iter().map(|h| h.text.clone()).collect();
        let draft_letter = existing_ticket
            .as_ref()
            .map(|entry| entry.echo.reply.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                book.finish_letter
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| {
                mood::offline_completion_letter(
                    &book.title,
                    &book.author,
                    &highlights,
                    book.total_reading_minutes,
                )
            });

        let (selected_highlight_id, custom_mode, custom_input) =
            if let Some(ticket) = existing_ticket.as_ref() {
                if let Some(saved_quote) = ticket
                    .echo
                    .quotes
                    .first()
                    .map(|q| q.text.trim())
                    .filter(|s| !s.is_empty())
                {
                    if let Some(matched) = book
                        .highlights
                        .iter()
                        .find(|h| h.text.trim() == saved_quote)
                    {
                        (Some(matched.id.clone()), false, String::new())
                    } else {
                        (None, true, saved_quote.to_owned())
                    }
                } else {
                    (None, true, String::new())
                }
            } else {
                // Recent highlight is ONLY a candidate for a brand-new ticket
                let latest_hl_id = book.highlights.last().map(|h| h.id.clone());
                let is_custom = latest_hl_id.is_none();
                (latest_hl_id, is_custom, String::new())
            };

        let finished_date = self.resolve_completion_date(book_id);
        self.completion_letter_req_gen = self.completion_letter_req_gen.wrapping_add(1);
        self.completion_letter_rx = None;
        self.completion_letter_rx_book_id = None;
        self.completion_draft_letter = draft_letter;
        self.highlight_note_target = None;
        self.highlight_note_input
            .update(cx, |s, cx| s.set_value(custom_input, window, cx));
        self.set_completion_ui_state(CompletionUiState {
            book_id: book_id.to_owned(),
            ticket_entry_id: existing_ticket.map(|e| e.id),
            finished_date: Some(finished_date),
            custom_mode,
            selected_highlight_id,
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
        self.completion_letter_req_gen = self.completion_letter_req_gen.wrapping_add(1);
        self.completion_letter_rx = None;
        self.completion_letter_rx_book_id = None;
        self.spoilers
            .retain(|flag| !flag.starts_with("__inline_completion_book:"));
        self.clear_completion_ui_state();
        if matches!(self.active_modal, Some(ActiveModal::Completion { .. })) {
            self.close_modal(window, cx);
        }
    }

    pub(super) fn build_completion_ticket_draft_for_book(
        &self,
        book_id: &str,
        cx: &Context<Self>,
    ) -> anyhow::Result<CompletionTicketDraft> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再保存完读票根。",
                "Journal Privacy Lock is active. Unlock your journal before saving a completion ticket."
            )
        );
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .context(self.tr("书籍已不在书架中", "Book is no longer in your library"))?;
        let chosen_quote = self.resolve_completion_quote(book_id, cx);
        anyhow::ensure!(
            chosen_quote.is_some(),
            "{}",
            self.tr(
                "请先从本书划线中点选一句，或手写一句完读寄语。",
                "Please select a highlight or write a closing line first."
            )
        );
        let letter = self.completion_draft_letter.trim().to_owned();
        anyhow::ensure!(
            !letter.is_empty(),
            "{}",
            self.tr(
                "完读纪念信内容不能为空。",
                "Closing letter cannot be empty."
            )
        );
        Ok(CompletionTicketDraft {
            ticket_no: book
                .completion_ticket_no
                .unwrap_or(self.store.state.next_ticket_no.max(1)),
            title: book.title.clone(),
            author: book.author.clone(),
            finished_date: self.resolve_completion_date(book_id),
            reading_minutes: 0,
            highlight: chosen_quote,
            letter,
            style: QuoteCardStyle::from_theme_id(&self.theme().id),
            palette: Some(QuoteCardPalette::from_theme(self.theme())),
            english: self.locale().is_english(),
        })
    }

    pub(super) fn build_completion_ticket_draft_for_journal_entry(
        &self,
        entry_id: &str,
    ) -> anyhow::Result<CompletionTicketDraft> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密遮罩已开启，请先解锁手账后再保存完读票根。",
                "Privacy Lock is active. Unlock your journal before saving a completion ticket."
            )
        );
        anyhow::ensure!(
            !self.is_journal_entry_pending_delete(entry_id),
            "{}",
            self.tr(
                "该完读票根处于待删除状态",
                "Completion ticket is pending deletion"
            )
        );
        let entry = self
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == entry_id && e.kind == "ticket")
            .context(self.tr("未找到该完读票根", "Completion ticket not found"))?;
        let linked_book = Store::find_book_for_ticket(&self.store.state, entry);
        let (title, author, highlight) = entry
            .echo
            .quotes
            .first()
            .map(|q| {
                let text = q.text.trim();
                (
                    q.work.clone(),
                    q.author.clone(),
                    (!text.is_empty()).then(|| text.to_owned()),
                )
            })
            .unwrap_or_else(|| {
                if let Some(book) = linked_book {
                    (book.title.clone(), book.author.clone(), None)
                } else {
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
                }
            });
        let finished_date = entry
            .created_at
            .get(..10)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .or_else(|| {
                linked_book
                    .and_then(|b| b.finished_at.as_deref())
                    .and_then(|ts| ts.get(..10))
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(today_ymd);
        let ticket_no = linked_book
            .and_then(|b| b.completion_ticket_no)
            .unwrap_or(1);
        Ok(CompletionTicketDraft {
            ticket_no,
            title,
            author,
            finished_date,
            reading_minutes: 0,
            highlight,
            letter: entry.echo.reply.clone(),
            style: QuoteCardStyle::from_theme_id(&self.theme().id),
            palette: Some(QuoteCardPalette::from_theme(self.theme())),
            english: self.locale().is_english(),
        })
    }

    pub(super) fn commit_save_ticket_png(
        &self,
        draft: &CompletionTicketDraft,
        path: &std::path::Path,
        expected_lock_epoch: u64,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
            "{}",
            self.tr(
                "手账私密锁状态已变更，完读纪念票根导出已取消，请解锁后重新发起。",
                "Journal privacy lock state changed; ticket PNG export canceled. Unlock and retry."
            )
        );
        quotecard::save_ticket_png(draft, path)?;
        Ok(())
    }

    pub(super) fn commit_export_obsidian_vault(
        &self,
        dir: &std::path::Path,
        expected_lock_epoch: u64,
    ) -> anyhow::Result<exporter::ObsidianExportReport> {
        anyhow::ensure!(
            !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
            "{}",
            self.tr(
                "手账私密锁状态已变更，Obsidian 笔记库导出已取消，请解锁后重新发起。",
                "Journal privacy lock state changed; Obsidian vault export canceled. Unlock and retry."
            )
        );
        exporter::export_obsidian_vault(&self.store.state, dir)
    }

    pub(super) fn commit_export_book_markdown(
        &self,
        book_id: &str,
        path: &std::path::Path,
        expected_lock_epoch: u64,
        started_locked: bool,
    ) -> anyhow::Result<()> {
        if !started_locked
            && (self.store.state.journal_locked || self.journal_lock_epoch != expected_lock_epoch)
        {
            anyhow::bail!(
                "{}",
                self.tr(
                    "手账私密锁状态已变更，本次单书笔记导出已取消，请重新发起。",
                    "Journal privacy lock state changed; book Markdown export canceled. Please retry."
                )
            );
        }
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
        // DESIGN §5 (D180): the completion letter is ticket/journal content mirrored onto the book,
        // so a locked single-book export must omit it as well as the journal slice.
        let scope = if self.store.state.journal_locked {
            exporter::BookMarkdownScope::JournalLocked
        } else {
            exporter::BookMarkdownScope::Unlocked
        };
        let md = exporter::render_book_markdown_scoped(book, journal_slice, scope);
        glow_core::store::atomic_write(path, md.as_bytes())?;
        Ok(())
    }

    pub(super) fn commit_export_full_backup(
        &self,
        dest: &std::path::Path,
        passphrase: Option<&str>,
        expected_lock_epoch: u64,
    ) -> anyhow::Result<diagnostics::BackupReport> {
        anyhow::ensure!(
            !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
            "{}",
            self.tr(
                "手账私密锁状态已变更，完整备份导出已取消，请解锁后重新发起。",
                "Journal privacy lock state changed; full backup export canceled. Unlock and retry."
            )
        );
        self.store.export_full_backup(dest, passphrase)
    }

    pub(super) fn commit_restore_full_backup(
        &mut self,
        src: &std::path::Path,
        passphrase: Option<&str>,
        expected_lock_epoch: u64,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<diagnostics::RestoreReport> {
        anyhow::ensure!(
            !self.store.state.journal_locked && self.journal_lock_epoch == expected_lock_epoch,
            "{}",
            self.tr(
                "手账私密锁状态已变更，完整备份恢复已取消，请解锁后重新发起。",
                "Journal privacy lock state changed; full backup restore canceled. Unlock and retry."
            )
        );
        let report = self.store.restore_backup(src, passphrase)?;
        self.health_report = self.store.health_report().ok();
        self.install_native_theme(cx);
        self.configure(cx);
        Ok(report)
    }

    pub(super) fn ensure_tts(&mut self) -> &tts::TtsPlayer {
        let notifier = self.event_wakeup.notifier_fn();
        let en = self.locale().is_english();
        let player = self
            .tts_player
            .get_or_insert_with(move || tts::TtsPlayer::new_with_notifier(Some(notifier)));
        // 状态条提示按当前 locale 给 zh/en 两版。
        player.set_english(en);
        player
    }

    /// 「读到本章末」定时还剩多少秒（估）；未启用或没在播 / 暂停时为 `None`。
    pub(super) fn chapter_end_sleep_remaining_secs(&self) -> Option<u32> {
        let sleep = self.sleep_chapter_end?;
        if !self.tts_status.active || self.tts_status.paused {
            return None;
        }
        Some(sleep.remaining_secs(
            &self.tts_segments,
            self.store.state.tts.rate,
            Instant::now(),
        ))
    }

    /// 睡眠定时余量（秒）；未开定时或未开「随静读计时停播」时为 `None`（状态条不显示余量）。
    /// 「读到本章末」档生效时给的是按当前语速估的读完本章秒数。
    pub(super) fn tts_sleep_remaining_secs(&self) -> Option<u32> {
        if self.sleep_chapter_end.is_some() {
            return self.chapter_end_sleep_remaining_secs();
        }
        if !self.store.state.tts.sleep_with_timer {
            return None;
        }
        let started = self.focus_timer_started?;
        let total = self.focus_timer_total_secs as u64;
        Some(total.saturating_sub(started.elapsed().as_secs()) as u32)
    }

    /// 「正在读」状态条控件的上行动作（`BridgeEvent::TtsControl`）。
    /// 只做分发：行为全部复用既有的 Tts* 动作。
    pub(super) fn handle_tts_control(
        &mut self,
        action: TtsControlAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mapped = tts_control_feature_action(action, self.store.state.tts.rate);
        let result = self.perform_feature(mapped, window, cx);
        if let Err(err) = result {
            self.error = Some(err.to_string());
            cx.notify();
        }
    }

    pub(super) fn tick_features(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 0. Commit any expired 5-second Journal deferred-delete deadlines cleanly
        if self.commit_due_journal_deletes() {
            cx.notify();
        }

        // 0b. 「正在读」条控件（BridgeEvent::TtsControl）在这里分发。
        if let Some(action) = self.tts_pending_control.take() {
            self.handle_tts_control(action, window, cx);
        }

        // 1. Poll Spoiler-Free AI Companion generation
        if let Some(res) = self.companion_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(async_res) => {
                    self.companion_rx = None;
                    let stale_reason = if self.store.state.journal_locked
                        || async_res.lock_epoch != self.journal_lock_epoch
                    {
                        Some("companion_discarded:privacy_lock_epoch_mismatch")
                    } else if async_res.req_gen != self.companion_req_gen {
                        Some("companion_discarded:stale_request_generation")
                    } else if async_res.session != self.session {
                        Some("companion_discarded:session_changed")
                    } else if self.active_book.as_deref() != Some(async_res.book_id.as_str()) {
                        Some("companion_discarded:book_switched")
                    } else {
                        match self.build_book_spoiler_context_by_id(&async_res.book_id) {
                            Ok((_, current_ctx)) => {
                                let current_bound = self
                                    .store
                                    .state
                                    .books
                                    .iter()
                                    .find(|b| b.id == async_res.book_id)
                                    .map(|b| ReadPositionKey::from_book_and_ctx(b, &current_ctx));
                                if current_bound.as_ref().is_some_and(|cur| {
                                    cur.total_read_chars > 0 && async_res.boundary.is_within(cur)
                                }) {
                                    None
                                } else {
                                    Some("companion_discarded:rewound_past_request_boundary")
                                }
                            }
                            Err(_) => Some("companion_discarded:current_boundary_unverifiable"),
                        }
                    };
                    if let Some(reason) = stale_reason {
                        self.last_discarded_ai_reason = Some(reason.into());
                        cx.notify();
                    } else {
                        match async_res.result {
                            Ok(cache) => {
                                if let Some(book) = self
                                    .store
                                    .state
                                    .books
                                    .iter_mut()
                                    .find(|b| b.id == async_res.book_id)
                                {
                                    let generated_at = cache.generated_at.clone();
                                    book.companion = Some(cache);
                                    book.updated_at = Some(glow_core::model::now());
                                    self.companion_runtime_bounds.insert(
                                        async_res.book_id.clone(),
                                        (generated_at, async_res.boundary),
                                    );
                                }
                                self.companion_selected_char = 0;
                                self.save();
                                self.notice =
                                    Some("已根据当前已读进度生成防剧透前情提要与人物图谱。".into());
                                cx.notify();
                            }
                            Err(err) => {
                                self.error = Some(self.companion_error_text(&err));
                                cx.notify();
                            }
                        }
                    }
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
                    let was_locked = self.store.state.journal_locked;
                    self.store.state = outcome.merged_state;
                    if was_locked {
                        self.store.state.journal_locked = true;
                    }
                    self.prune_pending_journal_deletes_after_sync();
                    self.save();
                    self.health_report = self.store.health_report().ok();
                    self.notice = Some(if self.store.state.journal_locked {
                        self.tr(
                            "双向同步已完成（手账内容受隐私锁保护）。",
                            "Bidirectional sync complete (journal protected by privacy lock).",
                        )
                        .into()
                    } else {
                        outcome.summary
                    });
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
            let next_extra = player.extra();
            let changed = next_status.active != self.tts_status.active
                || next_status.paused != self.tts_status.paused
                || next_status.loading != self.tts_status.loading
                || next_status.segment_index != self.tts_status.segment_index
                || next_status.error != self.tts_status.error
                || next_status.engine_label != self.tts_status.engine_label
                || next_extra != self.tts_extra;
            // 单段失败只是跳过（提示走状态条）；只有整本书停下来才升到宿主错误条。
            if let Some(err) = next_status.error.clone()
                && !next_status.active
                && self.tts_status.error.as_deref() != Some(err.as_str())
            {
                self.error = Some(err);
            }
            self.tts_status = next_status;
            self.tts_extra = next_extra;
            let should_duck = self.tts_status.active
                && !self.tts_status.paused
                && self.store.state.tts.duck_soundscape;
            let duck_now = self.tts_duck_envelope.update(should_duck, Instant::now());
            if duck_now != self.tts_ducking_applied {
                self.tts_ducking_applied = duck_now;
                if let Some((_, _, Some(handle))) = &self.audio {
                    handle.set_ducking(duck_now);
                }
            }
            // 「正在读」状态条：只有状态指纹变了才重发（同一句不重复推，避免无谓滚动）。
            if self.tts_status.active {
                let state = if self.tts_status.paused {
                    Some(TtsPlayState::Paused)
                } else if self.tts_status.loading {
                    Some(TtsPlayState::Loading)
                } else {
                    Some(TtsPlayState::Playing)
                };
                let rate = self.store.state.tts.rate.clamp(0.5, 2.0);
                let sleep_remaining_secs = self.tts_sleep_remaining_secs();
                let sync = tts::TtsBarSync {
                    index: self.tts_status.segment_index,
                    state,
                    rate_bits: rate.to_bits(),
                    hint: self.tts_extra.hint.clone(),
                    sleep_remaining_secs,
                };
                if self.tts_last_synced_segment.as_ref() != Some(&sync)
                    && !self.tts_status.current_text.trim().is_empty()
                {
                    let sentence = self.tts_status.current_text.clone();
                    let chapter = self.tts_status.chapter_title.clone();
                    self.tts_last_synced_segment = Some(sync);
                    self.send(
                        BridgeCommand::TtsHighlight {
                            text: sentence,
                            chapter: Some(chapter),
                            index: Some(self.tts_status.segment_index as u32),
                            total: Some(self.tts_status.total_segments as u32),
                            state,
                            rate: Some(rate),
                            hint: self.tts_extra.hint.clone(),
                            sleep_remaining_secs,
                        },
                        cx,
                    );
                }
            } else if self.tts_last_synced_segment.is_some() {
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
                Ok(async_res) => {
                    self.footnote_ai_rx = None;
                    let stale_reason = if self.store.state.journal_locked
                        || async_res.lock_epoch != self.journal_lock_epoch
                    {
                        Some("footnote_discarded:privacy_lock_epoch_mismatch")
                    } else if async_res.req_gen != self.footnote_ai_req_gen {
                        Some("footnote_discarded:stale_request_generation")
                    } else if async_res.session != self.session {
                        Some("footnote_discarded:session_changed")
                    } else if async_res.selection_gen != self.footnote_selection_gen {
                        Some("footnote_discarded:selection_changed")
                    } else if self.active_book.as_deref() != Some(async_res.book_id.as_str()) {
                        Some("footnote_discarded:book_switched")
                    } else if self.footnote_cfi != async_res.cfi
                        || self.footnote_term.trim() != async_res.term
                    {
                        Some("footnote_discarded:term_or_cfi_changed")
                    } else {
                        match self.build_book_spoiler_context_by_id(&async_res.book_id) {
                            Ok((epub_bytes, current_ctx)) => {
                                let current_bound = self
                                    .store
                                    .state
                                    .books
                                    .iter()
                                    .find(|b| b.id == async_res.book_id)
                                    .map(|b| ReadPositionKey::from_book_and_ctx(b, &current_ctx));
                                let still_in_bounds = current_bound.as_ref().is_some_and(|cur| {
                                    cur.total_read_chars > 0
                                        && async_res.boundary.is_within(cur)
                                        && book_context::is_cfi_within_boundary(
                                            &epub_bytes,
                                            &async_res.cfi,
                                            &current_ctx,
                                        )
                                });
                                if still_in_bounds {
                                    None
                                } else {
                                    Some("footnote_discarded:rewound_past_boundary")
                                }
                            }
                            Err(_) => Some("footnote_discarded:current_boundary_unverifiable"),
                        }
                    };
                    if let Some(reason) = stale_reason {
                        self.last_discarded_ai_reason = Some(reason.into());
                        cx.notify();
                    } else {
                        match async_res.result {
                            Ok(reply) => {
                                self.footnote_ai_reply = Some(reply);
                                cx.notify();
                            }
                            Err(err) => {
                                self.error = Some(err.to_string());
                                cx.notify();
                            }
                        }
                    }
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
                Ok(async_res) => {
                    self.completion_letter_rx = None;
                    let expected_book = self.completion_letter_rx_book_id.take();
                    let stale_reason = if self.store.state.journal_locked
                        || async_res.lock_epoch != self.journal_lock_epoch
                        || self.completion_letter_rx_lock_epoch != self.journal_lock_epoch
                    {
                        Some("completion_letter_discarded:privacy_lock_epoch_mismatch")
                    } else if async_res.req_gen != self.completion_letter_req_gen {
                        Some("completion_letter_discarded:stale_request_generation")
                    } else if expected_book.as_deref() != Some(async_res.book_id.as_str())
                        || self.resolve_completion_book_id().as_deref()
                            != Some(async_res.book_id.as_str())
                    {
                        Some("completion_letter_discarded:book_or_session_changed")
                    } else if let Some(req_bound) = &async_res.boundary {
                        match self.build_book_spoiler_context_by_id(&async_res.book_id) {
                            Ok((_, current_ctx)) => {
                                let current_bound = self
                                    .store
                                    .state
                                    .books
                                    .iter()
                                    .find(|b| b.id == async_res.book_id)
                                    .map(|b| ReadPositionKey::from_book_and_ctx(b, &current_ctx));
                                if current_bound.as_ref().is_some_and(|cur| {
                                    cur.total_read_chars > 0 && req_bound.is_within(cur)
                                }) {
                                    None
                                } else {
                                    Some("completion_letter_discarded:rewound_past_boundary")
                                }
                            }
                            Err(_) => {
                                Some("completion_letter_discarded:current_boundary_unverifiable")
                            }
                        }
                    } else {
                        None
                    };
                    if let Some(reason) = stale_reason {
                        self.last_discarded_ai_reason = Some(reason.into());
                        cx.notify();
                    } else {
                        match async_res.result {
                            Ok(letter) => {
                                self.completion_draft_letter = letter;
                                self.notice = Some(
                                    self.tr("已为你润色完读信。", "Polished your closing letter.")
                                        .into(),
                                );
                                cx.notify();
                            }
                            Err(err) => {
                                self.error = Some(err.to_string());
                                cx.notify();
                            }
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.completion_letter_rx = None;
                    self.completion_letter_rx_book_id = None;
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
                Ok(Err(_err)) => {
                    self.opds_fetch_rx = None;
                    self.error = Some(
                        self.tr(
                            "无法连接这个 OPDS 书源。请检查地址是否可访问、网络是否正常，然后再试一次。",
                            "Could not reach this OPDS catalog. Check that the address is reachable and your network is online, then try again.",
                        )
                        .into(),
                    );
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

        // 10. Poll 书海检索结果（比对 search_id，过期的直接丢弃）
        if let Some(res) = self.online_search_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(payload) => {
                    self.online_search_rx = None;
                    if payload.search_id == self.online_search_id {
                        self.finish_online_search(payload, cx);
                    }
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.online_search_rx = None;
                    if self.online_notice_state == OnlineNoticeState::Loading {
                        self.online_notice_state = OnlineNoticeState::Error(
                            self.tr(
                                "检索任务已中断，请重试。",
                                "The search task was interrupted. Please retry.",
                            )
                            .to_owned(),
                        );
                        self.online_retry_target = Some(OnlineRetryTarget::Search);
                    }
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 11. Poll 书海详情（信笺）
        if let Some(res) = self.online_detail_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(payload) => {
                    self.online_detail_rx = None;
                    if self.online_selected == Some(payload.entry) {
                        match payload.result {
                            Ok(detail) => {
                                self.online_detail = Some(detail);
                                self.online_detail_state = OnlineDetailState::Ready;
                            }
                            Err(err) => {
                                self.online_detail = None;
                                self.online_detail_state =
                                    OnlineDetailState::Error(err.to_string());
                                self.online_retry_target =
                                    Some(OnlineRetryTarget::Detail(payload.entry));
                            }
                        }
                    }
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.online_detail_rx = None;
                    if self.online_detail_open {
                        self.online_detail_state = OnlineDetailState::Error(
                            self.tr(
                                "详情任务已中断，请重试。",
                                "The detail task was interrupted. Please retry.",
                            )
                            .to_owned(),
                        );
                    }
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 12. Poll 书海下载 → 校验 → 入库（仅 open_now 才打开阅读器）
        if let Some(res) = self.online_download_rx.as_ref().map(|rx| rx.try_recv()) {
            match res {
                Ok(payload) => {
                    self.online_download_rx = None;
                    self.finish_online_download(payload, window, cx);
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.online_download_rx = None;
                    let title = match self.online_dock.take() {
                        Some(OnlineDockState::Downloading { title, entry, .. }) => {
                            self.online_outcome_entry = Some(entry);
                            Some(title)
                        }
                        other => {
                            self.online_dock = other;
                            None
                        }
                    };
                    let message = self
                        .tr(
                            "下载任务已中断，没有产生任何文件，可以重试。",
                            "The download task was interrupted. Nothing was written; you can retry.",
                        )
                        .to_owned();
                    if let Some(title) = title {
                        self.online_dock = Some(OnlineDockState::Failed {
                            title,
                            message: message.clone(),
                            retryable: true,
                        });
                    }
                    self.online_outcome = Some(OnlineOutcome::Failed {
                        message,
                        retryable: true,
                    });
                    cx.notify();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }

        // 13. Poll Web Article Clipper fetch & distillation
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

    /// 检索结果落地：单来源失败只记一行中文提示，不把整次搜索当失败。
    fn finish_online_search(&mut self, payload: OnlineSearchPayload, cx: &mut Context<Self>) {
        match payload.result {
            Ok(outcomes) => {
                let mut rows = Vec::new();
                let mut errors = Vec::new();
                for outcome in outcomes {
                    if let Some(err) = outcome.error {
                        errors.push((outcome.source_name.clone(), err.to_string()));
                    }
                    let Some(page) = outcome.page else {
                        continue;
                    };
                    for summary in page.items {
                        rows.push(OnlineResultRow {
                            provider: outcome.provider.clone(),
                            license: outcome.license.clone(),
                            summary,
                        });
                    }
                }
                self.online_focus.rows = (0..rows.len()).map(|_| cx.focus_handle()).collect();
                self.online_results = rows;
                self.online_source_errors = errors;
                if !self.online_results.is_empty() {
                    self.online_notice_state = OnlineNoticeState::Ready;
                    self.online_retry_target = None;
                } else if !self.online_source_errors.is_empty() {
                    let reasons = self
                        .online_source_errors
                        .iter()
                        .map(|(name, message)| format!("{name}：{message}"))
                        .collect::<Vec<_>>()
                        .join("；");
                    self.online_notice_state = OnlineNoticeState::Error(reasons);
                    self.online_retry_target = Some(OnlineRetryTarget::Search);
                } else {
                    self.online_notice_state = OnlineNoticeState::Empty { searched: true };
                    self.online_retry_target = None;
                }
            }
            Err(err) => {
                self.online_results.clear();
                self.online_focus.rows.clear();
                self.online_source_errors.clear();
                self.online_notice_state = OnlineNoticeState::Error(err.to_string());
                self.online_retry_target = Some(OnlineRetryTarget::Search);
            }
        }
    }

    /// 下载结果落地：校验 → 入库（带 provenance）→ 只有 `open_now` 才打开阅读器。
    fn finish_online_download(
        &mut self,
        payload: OnlineDownloadPayload,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dock_had_focus = self.online_focus.dock_primary.is_focused(window)
            || self.online_focus.dock_secondary.is_focused(window);
        let entry = payload.entry;
        let title = payload.title.clone();
        match payload.result {
            Ok(OnlineDownloadResult::Bytes {
                bytes,
                provenance,
                url_hash,
            }) => {
                // 用户显式确认条款的自建书源 = 用户自己核验过 → 参与同步/备份；
                // 第三方在线书源只有在能把登记的哈希在下载字节上重算比对时才算「已核验」。
                let verified = payload.user_owned
                    || (!provenance.sha256.is_empty()
                        && glow_core::online::sha256_hex(&bytes) == provenance.sha256);
                let source = glow_core::BookSource::from_provenance(
                    "online",
                    &provenance,
                    &url_hash,
                    verified,
                );
                let source_name = provenance.source_name.clone();
                match self.store.import_epub_bytes_with_source(
                    bytes,
                    "online",
                    &["书海", source_name.as_str()],
                    source,
                ) {
                    Ok(book_id) => {
                        self.online_dock = Some(OnlineDockState::Done {
                            title: title.clone(),
                            book_id: book_id.clone(),
                        });
                        self.online_outcome = Some(OnlineOutcome::Done {
                            book_id: book_id.clone(),
                            title: title.clone(),
                        });
                        self.online_outcome_entry = Some(entry);
                        self.online_retry_target = None;
                        if payload.open_now {
                            if let Err(err) = self.open(&book_id, window, cx) {
                                self.error = Some(err.to_string());
                            }
                            return;
                        }
                        self.set_notice(format!("已把《{title}》收入书房。"));
                    }
                    Err(err) => {
                        let message = format!("{}：{err}", self.tr("入库失败", "Import failed"));
                        self.online_dock = Some(OnlineDockState::Failed {
                            title,
                            message: message.clone(),
                            retryable: true,
                        });
                        self.online_outcome = Some(OnlineOutcome::Failed {
                            message,
                            retryable: true,
                        });
                        self.online_outcome_entry = Some(entry);
                        self.online_retry_target = Some(OnlineRetryTarget::Download(entry));
                    }
                }
            }
            Ok(OnlineDownloadResult::ExternalBrowser { url, reason }) => {
                self.online_dock = None;
                self.online_outcome = Some(OnlineOutcome::ExternalBrowser { url, reason });
                self.online_outcome_entry = Some(entry);
                self.online_retry_target = None;
                self.set_notice(
                    self.tr(
                        "该书源不提供程序化下载：请在浏览器下载后用「导入」收入书房。",
                        "This source offers no programmatic download. Download it in your browser, then use Import.",
                    )
                    .to_owned(),
                );
            }
            Ok(OnlineDownloadResult::AuthRequired) => {
                let message = self
                    .tr(
                        "该书源需要登录凭据；本应用不代存任何第三方账号，请改用外部浏览器或自建书源。",
                        "This source needs credentials. Glow Reading never stores third-party accounts; use your browser or a self-hosted source.",
                    )
                    .to_owned();
                self.online_dock = None;
                self.online_outcome = Some(OnlineOutcome::AuthRequired);
                self.online_outcome_entry = Some(entry);
                self.online_retry_target = None;
                self.set_notice(message);
            }
            Ok(OnlineDownloadResult::Unavailable { reason }) => {
                self.online_dock = None;
                self.online_outcome = Some(OnlineOutcome::Unavailable { reason });
                self.online_outcome_entry = Some(entry);
                self.online_retry_target = None;
            }
            Err(err) => {
                // 限速与人工验证：只提示、不自动重试、不伪装。
                let (message, retryable, outcome) = match &err {
                    glow_core::online::ProviderError::RateLimited { retry_after_secs } => (
                        format!(
                            "{}（{retry_after_secs} {}）",
                            self.tr("对方要求稍后再试", "The source asks you to try again later"),
                            self.tr("秒后", "seconds")
                        ),
                        false,
                        OnlineOutcome::RateLimited {
                            retry_after_secs: *retry_after_secs,
                        },
                    ),
                    glow_core::online::ProviderError::HumanVerificationRequired => (
                        self.tr(
                            "该来源要求人工验证，未自动继续。",
                            "This source requires human verification; nothing was retried automatically.",
                        )
                        .to_owned(),
                        false,
                        OnlineOutcome::HumanVerification,
                    ),
                    glow_core::online::ProviderError::Disabled => (
                        glow_core::online::ONLINE_DISABLED_MESSAGE_ZH.to_owned(),
                        false,
                        OnlineOutcome::Failed {
                            message: glow_core::online::ONLINE_DISABLED_MESSAGE_ZH.to_owned(),
                            retryable: false,
                        },
                    ),
                    other => (
                        other.to_string(),
                        true,
                        OnlineOutcome::Failed {
                            message: other.to_string(),
                            retryable: true,
                        },
                    ),
                };
                self.online_dock = Some(OnlineDockState::Failed {
                    title,
                    message: message.clone(),
                    retryable,
                });
                self.online_outcome = Some(outcome);
                self.online_outcome_entry = Some(entry);
                self.online_retry_target = retryable.then_some(OnlineRetryTarget::Download(entry));
            }
        }
        // 后台完成不移动焦点；只有重建前焦点就在篓内，才恢复到篓内主按钮。
        if dock_had_focus {
            window.focus(&self.online_focus.dock_primary.clone(), cx);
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
                // Recipes are multi-track mixes, not a single preset. Clear the old
                // single-track preset so every label and restart derives from the mix.
                self.store.state.soundscape_preset = None;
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
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，锁态下已禁止发起 AI 共读请求。",
                        "Journal Privacy Lock is active. AI companion requests are blocked while locked."
                    )
                );
                if self.companion_rx.is_some() {
                    return Ok(());
                }
                let Some(preview) = self.companion_preview.as_ref() else {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "请先打开防剧透前情预览确认当前已读范围后再发起分析。",
                            "Open the spoiler-free preview to confirm your current read scope before analyzing."
                        )
                    );
                };
                let (book_id, current_ctx) = self.build_active_book_spoiler_context()?;
                anyhow::ensure!(
                    current_ctx.total_read_chars > 0 && !current_ctx.excerpt.trim().is_empty(),
                    "{}",
                    self.tr(
                        "当前阅读进度为 0%，尚无已读正文可供分析。",
                        "Reading progress is 0%; no read text is available to analyze."
                    )
                );
                let current_book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context("请先打开一本书")?;
                let current_bound = ReadPositionKey::from_book_and_ctx(current_book, &current_ctx);
                if preview.session != self.session
                    || preview.lock_epoch != self.journal_lock_epoch
                    || preview.book_id != book_id
                    || !preview.boundary.matches_boundary(&current_bound)
                {
                    self.companion_preview = None;
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "阅读位置或状态已变更，旧预览授权已作废，请重新确认范围后再发起。",
                            "Reading position or state changed; stale preview authorization invalidated. Re-confirm scope first."
                        )
                    );
                }
                let ctx = preview.ctx.clone();
                let boundary = preview.boundary.clone();
                // 提示构造与输出闸都要在本书的真实 EPUB 上重建已读边界，所以把字节带进工作线程。
                let epub_bytes = self.read_book_epub_bytes(&book_id)?;
                let req_gen = self.companion_req_gen.wrapping_add(1);
                self.companion_req_gen = req_gen;
                let session = self.session.clone();
                let lock_epoch = self.journal_lock_epoch;
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = self.notifying_channel();
                self.companion_rx = Some(rx);
                self.notice = Some(format!(
                    "正在仅依据前 {}% 已读正文生成防剧透提要与人物图谱…",
                    ctx.progress_percent
                ));
                std::thread::spawn(move || {
                    let result =
                        mood::generate_book_companion(&ai_settings, &secrets, &epub_bytes, &ctx);
                    let _ = tx.send(CompanionAsyncResult {
                        req_gen,
                        session,
                        lock_epoch,
                        book_id,
                        boundary,
                        result,
                    });
                });
            }
            Action::CancelCompanion => {
                self.companion_req_gen = self.companion_req_gen.wrapping_add(1);
                self.companion_rx = None;
                self.notice = Some("已取消 AI 伴读解析。".into());
            }
            Action::OpenCompanionPoster => {
                let (book_id, ctx) = self.build_active_book_spoiler_context()?;
                anyhow::ensure!(
                    ctx.total_read_chars > 0,
                    "{}",
                    self.tr(
                        "当前尚无可证已读进度，无法生成防剧透海报。",
                        "No verified read progress is available to export a spoiler-free poster."
                    )
                );
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context("请先打开一本书")?;
                let cache = self
                    .validated_companion_cache_for_book(book, &ctx)
                    .context("当前已读进度下没有有效的前情提要缓存，请先重新生成本地预览")?;
                let bound = ReadPositionKey::from_book_and_ctx(book, &ctx);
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
                self.quote_card_companion_bound = Some(bound);
                let en = self.locale().is_english();
                let attr = if en {
                    format!(
                        "{} · {}% Spoiler-Free Companion",
                        book.title, cache.progress_percent
                    )
                } else {
                    format!(
                        "《{}》 · 读至 {}% 防剧透共读手账",
                        book.title, cache.progress_percent
                    )
                };
                self.open_modal(
                    ActiveModal::QuoteCard(QuoteCardDraft::from_active_theme(
                        self.theme(),
                        body,
                        attr,
                        note,
                        en,
                    )),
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
                // 新一次朗读：旧的「读到本章末」定时作废（新轴从头开始）。
                self.clear_sleep_chapter_end(false);
                self.tts_segments = segments.clone();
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
                let had_chapter_sleep = self.sleep_chapter_end.is_some();
                self.clear_sleep_chapter_end(had_chapter_sleep);
                if let Some(p) = &self.tts_player {
                    p.stop();
                }
                self.tts_status.active = false;
                self.tts_status.paused = false;
                self.tts_status.loading = false;
                // 声景压低的恢复交给 tts_duck_envelope（停止后延迟恢复，避免句间抽走又弹回）。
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
                let sleep_anchor = self.sleep_chapter_end.map(|s| s.anchor_chapter);
                if self.tts_status.active {
                    let previous_index = self.tts_status.segment_index;
                    let current = self.tts_segments.get(previous_index).cloned();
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
                        && let Ok(parsed) = book_context::parse_epub_book(&bytes)
                        && let Ok((segs, _)) = book_context::extract_tts_segments_in(
                            &parsed,
                            book.location.as_ref().map(|l| l.cfi.as_str()),
                            book.chapter.as_deref(),
                            book.progress,
                        )
                    {
                        let resume_at =
                            tts_resume_index_in(&parsed, current.as_ref(), previous_index, &segs);
                        let rate = self.store.state.tts.rate;
                        let tts_cfg = tts::TtsRuntimeConfig::from_store(
                            &self.store.state.tts,
                            &self.store.state.ai,
                            &self.store.load_secrets(),
                            &self.store.root,
                        );
                        self.tts_segments = segs.clone();
                        self.ensure_tts()
                            .start(segs, resume_at, voice_id, rate, 0.92, tts_cfg);
                        // 换音色重起朗读时保留「读到本章末」定时，并按新起点重新锚定。
                        if let Some(anchor) = sleep_anchor {
                            self.sleep_chapter_end = Some(tts::ChapterEndSleep::start(
                                anchor,
                                resume_at,
                                Instant::now(),
                            ));
                            if let Some(p) = &self.tts_player {
                                p.stop_at_chapter_end(Some(anchor));
                            }
                        }
                    }
                }
                self.notice = Some(format!("听书音色已切换为「{label}」。"));
            }
            Action::TtsRate(rate) => {
                self.store.state.tts.rate = (rate.clamp(0.5, 2.0) * 100.0).round() / 100.0;
                self.save();
                if self.tts_status.active
                    && let Some(p) = &self.tts_player
                {
                    // 正在朗读时立即按新语速重新合成当前句（音高不变）。
                    p.set_rate(self.store.state.tts.rate);
                    self.notice = Some(format!(
                        "朗读语速已设为 {:.2}x，当前句已按新语速重新合成。",
                        self.store.state.tts.rate
                    ));
                } else {
                    self.notice = Some(format!(
                        "朗读语速已设为 {:.2}x（开始朗读后生效）。",
                        self.store.state.tts.rate
                    ));
                }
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
                let (tx, rx) = self.notifying_channel();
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
            Action::ToggleSyncUnverifiedSources => {
                self.store.state.sync.include_unverified_sources =
                    !self.store.state.sync.include_unverified_sources;
                self.save();
                self.set_notice(if self.store.state.sync.include_unverified_sources {
                    self.tr(
                        "已开启：未核验来源的在线书也会进入同步与备份。",
                        "Enabled: books from unverified online sources now join sync and backup.",
                    )
                    .to_owned()
                } else {
                    self.tr(
                        "已关闭：未核验来源的在线书不再进入同步与备份。",
                        "Disabled: books from unverified online sources are excluded from sync and backup again.",
                    )
                    .to_owned()
                });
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
                let (tx, rx) = self.notifying_channel();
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
                    "请先在「偏好设置 → 同步与备份」中选择 GitHub 或同步文件夹"
                );
                let secrets = self.store.load_secrets();
                let token = secrets.github_token;
                let passphrase = secrets.sync_passphrase;
                let root = self.store.root.clone();
                let state_snapshot = self.store.state.clone();
                let (tx, rx) = self.notifying_channel();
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
                self.notice = Some(
                    self.tr(
                        "欢迎来到微光书房，慢慢读这一页吧。",
                        "Welcome to Glow Study. Take your time with this page.",
                    )
                    .into(),
                );
            }
            Action::ShelfTab(tab) => {
                self.shelf_tab = tab;
                if tab != ShelfTab::Library {
                    self.shelf_discover_open = true;
                }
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
                let label = i18n::book_status(self.locale(), next_status);
                self.notice = Some(if self.locale().is_english() {
                    format!("Book status updated to {label}.")
                } else {
                    format!("已将书架状态切换为「{label}」。")
                });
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
                let book_id = self
                    .editing_book_id
                    .clone()
                    .context(self.tr("没有正在编辑的书籍", "No book is being edited"))?;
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
                self.notice = Some(
                    self.tr(
                        "已更新书名、作者与书单标签。",
                        "Updated book metadata and tags.",
                    )
                    .into(),
                );
            }
            Action::CancelBookMeta => {
                self.editing_book_id = None;
                window.focus(&self.focus, cx);
            }
            Action::OpdsToggleAcknowledge => {
                self.opds_acknowledged = !self.opds_acknowledged;
            }
            Action::OpdsAddFeed => {
                let name = self.opds_name_input.read(cx).value().trim().to_owned();
                let url = self.opds_url_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    self.opds_acknowledged,
                    "{}",
                    self.tr(
                        "请先勾选「我已确认该书源允许程序化访问（已阅读其 robots.txt 与使用条款）」后再保存；未确认的书源不会入库。",
                        "Tick \"I confirm this catalog allows programmatic access (I have read its robots.txt and terms)\" before saving; unconfirmed catalogs are never stored.",
                    )
                );
                // 额外下载主机：逗号分隔（兼容全角逗号），归一化与校验交给 core。
                let extra_hosts = self
                    .opds_extra_hosts_input
                    .read(cx)
                    .value()
                    .split([',', '，'])
                    .map(|host| host.trim().to_owned())
                    .filter(|host| !host.is_empty())
                    .collect::<Vec<_>>();
                let feed = self.store.add_opds_feed_acknowledged_with_hosts(
                    name,
                    url,
                    self.opds_acknowledged,
                    extra_hosts,
                )?;
                self.opds_name_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.opds_url_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.opds_extra_hosts_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.notice = Some(format!("已添加 OPDS 书源「{}」。", feed.name));
            }
            Action::OpdsRemoveFeed(id) => {
                self.store.remove_opds_feed(&id)?;
                self.notice = Some(
                    self.tr("已移除该 OPDS 书源。", "Removed OPDS catalog.")
                        .into(),
                );
            }
            Action::OpdsFetchFeed(url) => {
                if self.opds_fetch_rx.is_some() {
                    return Ok(());
                }
                anyhow::ensure!(
                    glow_core::model::valid_radio_stream_url(&url),
                    "OPDS 书源地址无效"
                );
                // 用户已保存的自建书源只放宽这一台主机；内置预设走公网 HTTPS。
                let policy = if self.store.state.opds_feeds.iter().any(|f| f.url == url) {
                    glow_core::netguard::NetworkPolicy::for_user_feed(&url)
                        .map_err(|err| anyhow::anyhow!("{err}"))?
                } else {
                    glow_core::netguard::NetworkPolicy::Production
                };
                let (tx, rx) = self.notifying_channel();
                self.opds_fetch_rx = Some(rx);
                self.notice = Some(format!("正在连接 OPDS 书源 {url} …"));
                std::thread::spawn(move || {
                    let outcome =
                        opds::fetch_feed_with_policy(&url, policy).map(|feed| (url, feed));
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
                    let active_url = self.opds_active_url.clone();
                    let policy = if active_url.is_empty() {
                        glow_core::netguard::NetworkPolicy::Production
                    } else if self
                        .store
                        .state
                        .opds_feeds
                        .iter()
                        .any(|f| f.url == active_url)
                    {
                        glow_core::netguard::NetworkPolicy::for_user_feed(&active_url)
                            .map_err(|err| anyhow::anyhow!("{err}"))?
                    } else {
                        glow_core::netguard::NetworkPolicy::Production
                    };
                    let (tx, rx) = self.notifying_channel();
                    self.opds_import_rx = Some(rx);
                    self.notice = Some(format!("正在下载《{}》…", entry.title));
                    std::thread::spawn(move || {
                        let outcome = opds::download_epub_with_policy(&epub_url, policy);
                        let _ = tx.send(outcome);
                    });
                } else if let Some(sub_url) = entry.subsection_url {
                    self.perform_feature(Action::OpdsFetchFeed(sub_url), window, cx)?;
                }
            }
            // ================= 书海（M2 · DESIGN §3.4） =================
            Action::OnlineSearchSubmit => {
                // 硬禁用：直接返回中文错误，不建 rx、不起线程、不发网络。
                self.ensure_online_enabled()?;
                let query = self.online_query_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    !query.is_empty(),
                    "{}",
                    self.tr(
                        "请输入要寻找的书名或关键词。",
                        "Enter a title or keyword to look for.",
                    )
                );
                let search_id = self.online_search_id.wrapping_add(1);
                self.online_search_id = search_id;
                let registry = self.online_registry();
                let context = self.online_context();
                let worker = self.online_search_worker;
                let request = glow_core::online::SearchRequest::new(query);
                self.online_search_rx =
                    Some(self.spawn_online_worker(move || OnlineSearchPayload {
                        search_id,
                        result: worker(&registry, &context, &request),
                    }));
                self.online_notice_state = OnlineNoticeState::Loading;
                self.online_results.clear();
                self.online_source_errors.clear();
                self.online_selected = None;
                self.online_detail_open = false;
                self.online_detail = None;
                self.online_detail_rx = None;
                self.online_focus.rows.clear();
                self.online_retry_target = Some(OnlineRetryTarget::Search);
            }
            Action::OnlineCancelSearch => {
                // 取消检索：清 rx + 递增 search_id（让在途结果作废）；不产生任何文件。
                self.online_search_rx = None;
                self.online_search_id = self.online_search_id.wrapping_add(1);
                self.online_notice_state = OnlineNoticeState::Empty { searched: true };
                self.online_retry_target = None;
                self.set_notice(
                    self.tr("已取消这次检索。", "Cancelled this search.")
                        .to_owned(),
                );
            }
            Action::OnlineSelectSource(provider) => {
                // 再次选中同一书源 = 恢复「全部已登记书源」。
                self.online_source_id = if self.online_source_id.as_ref() == Some(&provider) {
                    None
                } else {
                    Some(provider)
                };
            }
            Action::OnlineOpenDetail(idx) => {
                self.ensure_online_enabled()?;
                let row = self
                    .online_results
                    .get(idx)
                    .cloned()
                    .context("未找到这条书海结果。")?;
                self.online_selected = Some(idx);
                self.online_detail_open = true;
                self.online_detail = None;
                self.online_detail_state = OnlineDetailState::Loading;
                self.online_outcome = None;
                self.online_outcome_entry = None;
                let registry = self.online_registry();
                let context = self.online_context();
                let worker = self.online_detail_worker;
                let id = row.summary.id.clone();
                self.online_detail_rx =
                    Some(self.spawn_online_worker(move || OnlineDetailPayload {
                        entry: idx,
                        result: worker(&registry, &context, &id),
                    }));
                window.focus(&self.online_focus.detail_title.clone(), cx);
            }
            Action::OnlineCloseDetail => {
                let entry = self.online_selected;
                self.online_detail_open = false;
                self.online_detail = None;
                self.online_detail_rx = None;
                self.online_selected = None;
                self.focus_online_row(entry, window, cx);
            }
            Action::OnlineOpenSourceSheet => {
                self.online_source_sheet_open = true;
                window.focus(&self.online_focus.sheet_title.clone(), cx);
            }
            Action::OnlineCloseSourceSheet => {
                self.online_source_sheet_open = false;
                window.focus(&self.online_focus.source_chip.clone(), cx);
            }
            Action::OnlineImportEntry(idx, open_now) => {
                // 硬禁用：直接返回中文错误，不建 rx、不起线程、不发网络。
                self.ensure_online_enabled()?;
                if self.online_download_rx.is_some() {
                    return Ok(());
                }
                let row = self
                    .online_results
                    .get(idx)
                    .cloned()
                    .context("未找到这条书海结果。")?;
                let title = row.summary.title.clone();
                let id = row.summary.id.clone();
                let registry = self.online_registry();
                let context = self.online_context();
                let detail_worker = self.online_detail_worker;
                let download_worker = self.online_download_worker;
                let fetch_worker = self.online_fetch_worker;
                self.online_dock = Some(OnlineDockState::Downloading {
                    title: title.clone(),
                    entry: idx,
                    open_now,
                });
                self.online_dock_collapsed = false;
                self.online_outcome = None;
                self.online_outcome_entry = Some(idx);
                self.online_retry_target = Some(OnlineRetryTarget::Download(idx));
                self.online_download_rx = Some(self.spawn_online_worker(move || {
                    // 用户显式确认条款的自建书源 = 用户自己核验过；第三方在线书源不是。
                    let user_owned = id.provider.as_str() == "user-opds";
                    let result = (|| {
                        let detail = detail_worker(&registry, &context, &id)?;
                        let request = glow_core::online::DownloadRequest {
                            id: id.clone(),
                            format: None,
                        };
                        match download_worker(&registry, &context, &request)? {
                            glow_core::online::DownloadResolution::Ready(ticket) => {
                                let bytes = fetch_worker(&context, &ticket)?;
                                Ok(OnlineDownloadResult::Bytes {
                                    bytes,
                                    provenance: detail.provenance,
                                    url_hash: ticket.offer.url_hash,
                                })
                            }
                            glow_core::online::DownloadResolution::ExternalBrowser {
                                url,
                                reason,
                            } => Ok(OnlineDownloadResult::ExternalBrowser { url, reason }),
                            glow_core::online::DownloadResolution::AuthRequired => {
                                Ok(OnlineDownloadResult::AuthRequired)
                            }
                            glow_core::online::DownloadResolution::Unavailable { reason } => {
                                Ok(OnlineDownloadResult::Unavailable { reason })
                            }
                        }
                    })();
                    OnlineDownloadPayload {
                        entry: idx,
                        open_now,
                        title,
                        user_owned,
                        result,
                    }
                }));
            }
            Action::OnlineCancelDownload => {
                // 取消：清任务与 rx；后台结果被丢弃，不写盘、不入库、不产文件。
                self.online_download_rx = None;
                self.online_dock = None;
                if self.online_outcome_entry.is_some() {
                    self.online_outcome = Some(OnlineOutcome::Cancelled);
                }
                self.set_notice(
                    self.tr(
                        "已取消这次收书，没有产生任何文件。",
                        "Cancelled. No file was written.",
                    )
                    .to_owned(),
                );
            }
            Action::OnlineRetry => match self.online_retry_target {
                Some(OnlineRetryTarget::Search) => {
                    self.perform_feature(Action::OnlineSearchSubmit, window, cx)?;
                }
                Some(OnlineRetryTarget::Detail(idx)) => {
                    self.perform_feature(Action::OnlineOpenDetail(idx), window, cx)?;
                }
                Some(OnlineRetryTarget::Download(idx)) => {
                    self.perform_feature(Action::OnlineImportEntry(idx, false), window, cx)?;
                }
                None => {}
            },
            Action::OnlineClear => {
                self.online_query_input
                    .update(cx, |s, cx| s.set_value("", window, cx));
                self.online_results.clear();
                self.online_source_errors.clear();
                self.online_focus.rows.clear();
                self.online_selected = None;
                self.online_detail_open = false;
                self.online_detail = None;
                self.online_detail_rx = None;
                self.online_search_rx = None;
                self.online_notice_state = OnlineNoticeState::Empty { searched: false };
                self.online_retry_target = None;
                // 清空后焦点留在输入框。
                let focus = self.online_query_input.read(cx).focus_handle(cx).clone();
                window.focus(&focus, cx);
            }
            Action::OnlineToggleDock => {
                self.online_dock_collapsed = !self.online_dock_collapsed;
            }
            Action::OnlineRecomputeSnapshotSha => {
                let path = glow_core::online::default_cache_dir(&self.store.root)
                    .join(glow_core::online::GUTENBERG_CATALOG_FILE);
                match glow_core::online::recompute_snapshot_sha256(&path) {
                    Ok(sha) => {
                        let recorded = self.online_snapshot_recorded_sha();
                        self.online_snapshot_note = Some(match recorded {
                            Some(recorded) if recorded == sha => self
                                .tr(
                                    "重算一致：目录快照的 SHA-256 与登记值相同。",
                                    "Recomputed hash matches the recorded snapshot SHA-256.",
                                )
                                .to_owned(),
                            Some(_) => self
                                .tr(
                                    "重算不一致：目录快照已变化，请以本次重算值为准。",
                                    "Recomputed hash differs from the recorded value; trust the recomputed one.",
                                )
                                .to_owned(),
                            None => format!(
                                "{} {sha}",
                                self.tr("重算 SHA-256：", "Recomputed SHA-256:")
                            ),
                        });
                    }
                    Err(_) => {
                        self.online_snapshot_note = Some(
                            self.tr(
                                "本地还没有这份目录快照，首次检索该书源时才会下载。",
                                "No local snapshot yet; it is downloaded on the first search of this source.",
                            )
                            .to_owned(),
                        );
                    }
                }
            }
            Action::SaveOnlineContact => {
                // 联系方式是个人数据：只写本机专用文件，不进 state.json / 同步 / 备份。
                // 这里只做长度上限提示；邮箱 / URL 格式由 core 静默忽略（非法 = 默认 UA）。
                let contact = self.online_contact_input.read(cx).value().trim().to_owned();
                anyhow::ensure!(
                    contact.chars().count() <= glow_core::online::MAX_CONTACT_LENGTH,
                    "{}",
                    self.tr(
                        "联系方式请控制在 200 个字符以内。",
                        "Keep the contact within 200 characters.",
                    )
                );
                let path = Self::online_contact_path(&self.store.root);
                if contact.is_empty() {
                    // 清空 = 删文件：`with_contact("")` 回到默认 UA。
                    if path.exists() {
                        std::fs::remove_file(&path)?;
                    }
                } else {
                    glow_core::store::atomic_write(&path, contact.as_bytes())?;
                }
                self.online_contact = contact;
                self.set_notice(self.tr("已保存联系方式。", "Contact saved.").to_owned());
            }
            Action::DismissReunion => {
                self.reunion_dismissed = true;
                self.spoilers.retain(|flag| {
                    !flag.starts_with("__reunion_eligible:")
                        && !flag.starts_with("__reunion_manual:")
                });
            }
            Action::OpenFootnote(term) => {
                let cleaned = term.trim().to_owned();
                anyhow::ensure!(!cleaned.is_empty(), "请先选择要查询纸边注脚的词句");
                self.footnote_dict = dictionary::lookup(&cleaned);
                self.footnote_term = cleaned;
                if self.drawer == "echo" && !self.echo_cfi.trim().is_empty() {
                    self.footnote_cfi = self.echo_cfi.clone();
                }
                self.footnote_selection_gen = self.footnote_selection_gen.wrapping_add(1);
                self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
                self.footnote_ai_preview = None;
                self.spoilers.remove("__footnote_ai_preview");
                self.footnote_ai_reply = None;
                self.footnote_ai_rx = None;
                self.drawer = "footnote".into();
            }
            Action::AskAiFootnote => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，锁态下已禁止发起 AI 注脚请求。",
                        "Journal Privacy Lock is active. AI footnote requests are blocked while locked."
                    )
                );
                if self.footnote_ai_rx.is_some() {
                    return Ok(());
                }
                let Some(preview_state) = self.footnote_ai_preview.clone() else {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "请先打开范围预览并确认发送范围后再请求 AI 纸边注脚。",
                            "Open and confirm the local scope preview before sending an AI footnote request."
                        )
                    );
                };
                let auth = match preview_state {
                    FootnoteAiPreviewState::Blocked(reason) => anyhow::bail!("{reason}"),
                    FootnoteAiPreviewState::Authorized(auth) => *auth,
                };
                let current_term = self.footnote_term.trim().to_owned();
                anyhow::ensure!(!current_term.is_empty(), "没有待释义的词句");
                if auth.session != self.session
                    || auth.lock_epoch != self.journal_lock_epoch
                    || auth.selection_gen != self.footnote_selection_gen
                    || self.active_book.as_deref() != Some(auth.book_id.as_str())
                    || self.footnote_cfi != auth.cfi
                    || current_term != auth.term
                {
                    self.footnote_ai_preview = None;
                    self.spoilers.remove("__footnote_ai_preview");
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "选区、书籍或锁态已变更，旧注脚范围授权已失效，请重新预览确认。",
                            "Selection, book, or lock state changed; footnote scope authorization invalidated."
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
                    .context("请先打开一本书")?;
                let current_bound = ReadPositionKey::from_book_and_ctx(current_book, &current_ctx);
                if !auth.boundary.matches_boundary(&current_bound)
                    || !book_context::is_cfi_within_boundary(&epub_bytes, &auth.cfi, &current_ctx)
                {
                    self.footnote_ai_preview = None;
                    self.spoilers.remove("__footnote_ai_preview");
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "当前阅读边界已变化，旧注脚范围授权已作废，请重新预览确认。",
                            "Read boundary changed; stale footnote scope authorization invalidated."
                        )
                    );
                }
                self.footnote_ai_preview = None;
                self.spoilers.remove("__footnote_ai_preview");
                let req_gen = self.footnote_ai_req_gen.wrapping_add(1);
                self.footnote_ai_req_gen = req_gen;
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let (tx, rx) = self.notifying_channel();
                self.footnote_ai_rx = Some(rx);
                self.notice = Some("正在生成克制的防剧透纸边注脚…".into());
                std::thread::spawn(move || {
                    let result = mood::generate_margin_footnote_with_spoiler_context(
                        &ai_settings,
                        &secrets,
                        &auth.term,
                        &auth.scope,
                    );
                    let _ = tx.send(FootnoteAsyncResult {
                        req_gen,
                        session: auth.session,
                        lock_epoch: auth.lock_epoch,
                        selection_gen: auth.selection_gen,
                        book_id: auth.book_id,
                        cfi: auth.cfi,
                        term: auth.term,
                        boundary: auth.boundary,
                        result,
                    });
                });
            }
            Action::CloseFootnote => {
                self.footnote_ai_req_gen = self.footnote_ai_req_gen.wrapping_add(1);
                self.footnote_ai_rx = None;
                self.footnote_ai_preview = None;
                self.spoilers.remove("__footnote_ai_preview");
                if self.drawer == "footnote" {
                    self.drawer.clear();
                    self.send(BridgeCommand::Restore {}, cx);
                }
            }
            Action::OpenCompletionModal(book_id) => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再打开完读仪式。",
                        "Journal Privacy Lock is active. Unlock your journal before opening the closing ritual."
                    )
                );
                let inline = self.page == Page::Reader
                    && self.active_book.as_deref() == Some(book_id.as_str());
                self.init_completion_session(&book_id, inline, window, cx)?;
            }
            Action::GenerateAiCompletionLetter => {
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再润色完读信。",
                        "Journal Privacy Lock is active. Unlock your journal before polishing the closing letter."
                    )
                );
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
                let is_finished = Self::book_is_finished_for_completion(&book);
                let (safe_highlights, req_boundary) = if is_finished {
                    (book.highlights.clone(), None)
                } else {
                    let (epub_bytes, ctx) = self.build_book_spoiler_context_by_id(&book_id)?;
                    anyhow::ensure!(
                        ctx.total_read_chars > 0,
                        "{}",
                        self.tr(
                            "当前阅读进度为 0%，未读完的书籍需有已读范围才可润色完读信。",
                            "Reading progress is 0%; cannot polish closing letter without verified read progress."
                        )
                    );
                    let bound = ReadPositionKey::from_book_and_ctx(&book, &ctx);
                    let filtered: Vec<glow_core::Highlight> = book
                        .highlights
                        .iter()
                        .filter(|h| book_context::is_cfi_within_boundary(&epub_bytes, &h.cfi, &ctx))
                        .cloned()
                        .collect();
                    (filtered, Some(bound))
                };

                let mut highlights: Vec<String> = Vec::new();
                let ui = self.completion_ui_state(&book_id);
                if ui.custom_mode {
                    let custom = self.highlight_note_input.read(cx).value().trim().to_owned();
                    if !custom.is_empty() {
                        highlights.push(custom);
                    }
                } else if let Some(selected_id) = ui.selected_highlight_id.as_deref() {
                    if let Some(hl) = safe_highlights.iter().find(|h| h.id == selected_id) {
                        highlights.push(hl.text.clone());
                    } else if !is_finished {
                        anyhow::bail!(
                            "{}",
                            self.tr(
                                "所选划线位于当前已读进度之后，已拒绝将其发送给 AI 润色。",
                                "Selected highlight lies beyond current read progress; refused AI polish request."
                            )
                        );
                    }
                }
                for h in &safe_highlights {
                    if !highlights.contains(&h.text) {
                        highlights.push(h.text.clone());
                    }
                }
                let ai_settings = self.store.state.ai.clone();
                let secrets = self.store.load_secrets();
                let req_gen = self.completion_letter_req_gen.wrapping_add(1);
                self.completion_letter_req_gen = req_gen;
                let lock_epoch = self.journal_lock_epoch;
                let (tx, rx) = self.notifying_channel();
                self.completion_letter_rx_lock_epoch = lock_epoch;
                self.completion_letter_rx_book_id = Some(book_id.clone());
                self.completion_letter_rx = Some(rx);
                self.set_notice(self.tr("正在为你润色完读信…", "Polishing your closing letter…"));
                std::thread::spawn(move || {
                    let result = mood::generate_completion_letter(
                        &ai_settings,
                        &secrets,
                        &book.title,
                        &book.author,
                        &highlights,
                        book.total_reading_minutes,
                    );
                    let _ = tx.send(CompletionLetterAsyncResult {
                        req_gen,
                        lock_epoch,
                        book_id,
                        boundary: req_boundary,
                        result,
                    });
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
                let target_entry_id = self
                    .completion_ui_state
                    .as_ref()
                    .filter(|s| s.book_id == book_id)
                    .and_then(|s| s.ticket_entry_id.clone());
                let letter = self.completion_draft_letter.clone();
                let (_ticket_no, entry_id) = self.store.complete_book_with_target(
                    &book_id,
                    letter,
                    favorite_quote,
                    target_entry_id.as_deref(),
                )?;
                let mut next_ui = self.completion_ui_state(&book_id);
                next_ui.ticket_entry_id = Some(entry_id);
                next_ui.finished_date = Some(self.resolve_completion_date(&book_id));
                self.set_completion_ui_state(next_ui);
                self.play_chime();
            }
            Action::SaveCompletionTicketPng => {
                let book_id = self
                    .resolve_completion_book_id()
                    .context(self.tr("请先打开完读仪式", "Open the closing ritual first"))?;
                let draft = self.build_completion_ticket_draft_for_book(&book_id, cx)?;
                let lock_epoch = self.journal_lock_epoch;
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
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_save_ticket_png(&draft, &path, lock_epoch) {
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
                let draft = self.build_completion_ticket_draft_for_journal_entry(&entry_id)?;
                let lock_epoch = self.journal_lock_epoch;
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
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_save_ticket_png(&draft, &path, lock_epoch) {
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
                    self.invalidate_sensitive_state_on_lock(window, cx);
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
                                " · 自动暖光"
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
            Action::ToggleBookStyle => {
                self.store.state.reader_book_style = !self.store.state.reader_book_style;
                self.configure(cx);
                self.save();
                self.notice = Some(if self.store.state.reader_book_style {
                    self.tr(
                        "已开启书籍体例：正文首行缩进并两端对齐。",
                        "Book typography enabled: first-line indent with justified prose.",
                    )
                    .into()
                } else {
                    self.tr(
                        "已关闭书籍体例，正文回到主题默认排印。",
                        "Book typography disabled; prose returns to the theme defaults.",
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
                // 默认模型不再写死：空串就存空串，由服务端 / provider 决定。
                self.store.state.tts.model = model;
                self.save();
                let model_label = if self.store.state.tts.model.is_empty() {
                    self.tr("服务端决定", "server decided").to_owned()
                } else {
                    self.store.state.tts.model.clone()
                };
                self.notice = Some(format!(
                    "听书语音配置已保存（轨道：{} · 模型：{}）。",
                    tts::provider_label(&self.store.state.tts.provider),
                    model_label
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
                let (tx, rx) = self.notifying_channel();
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
                self.notice = Some(self.tr("已移除该慢读订阅源。", "Removed RSS feed.").into());
            }
            Action::RssFetchFeed(url) => {
                if self.rss_fetch_rx.is_some() {
                    return Ok(());
                }
                anyhow::ensure!(
                    glow_core::model::valid_radio_stream_url(&url),
                    "RSS 订阅地址无效"
                );
                let (tx, rx) = self.notifying_channel();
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
                let lock_epoch = self.journal_lock_epoch;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "选择 Obsidian 笔记库导出目录",
                        "Choose Obsidian Vault Export Folder",
                    ));
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_folder().await {
                        let dir = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_export_obsidian_vault(&dir, lock_epoch) {
                                Ok(report) => {
                                    let msg = if this.locale().is_english() {
                                        format!(
                                            "Exported to Obsidian vault: {} books, {} monthly journals, {} highlights ({} Markdown files).",
                                            report.books_exported,
                                            report.journal_months_exported,
                                            report.total_highlights,
                                            report.files_written
                                        )
                                    } else {
                                        format!(
                                            "已导出至 Obsidian 笔记库：{} 本书、{} 篇月度手账、{} 条划线（共写入 {} 个 Markdown 文件）。",
                                            report.books_exported,
                                            report.journal_months_exported,
                                            report.total_highlights,
                                            report.files_written
                                        )
                                    };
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
            Action::ExportNotionCsv => {
                let csv = exporter::render_notion_csv(&self.store.state.books)?;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("导出 Notion 书单数据库 CSV", "Export Notion Library CSV"))
                    .set_file_name(self.tr("微光书单-Notion.csv", "glow-library-notion.csv"))
                    .add_filter(self.tr("CSV 文件", "CSV File"), &["csv"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match glow_core::store::atomic_write(&path, csv.as_bytes()) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "已导出 Notion 兼容书单 CSV（UTF-8 BOM，可直接导入数据库）。",
                                            "Exported Notion-compatible library CSV (UTF-8 BOM).",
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
            Action::ExportBookMarkdown(book_id) => {
                let book = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| b.id == book_id)
                    .context(self.tr("未找到这本书", "Book not found"))?;
                let book_title = book.title.clone();
                let filename = if self.locale().is_english() {
                    format!("{book_title}-glow-notes.md")
                } else {
                    format!("{book_title}-微光笔记.md")
                };
                let lock_epoch = self.journal_lock_epoch;
                let started_locked = self.store.state.journal_locked;
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr(
                        "导出本书精排笔记 (Obsidian / Notion Markdown)",
                        "Export Book Notes (Obsidian / Notion Markdown)",
                    ))
                    .set_file_name(&filename)
                    .add_filter("Markdown", &["md"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.save_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.commit_export_book_markdown(
                                &book_id,
                                &path,
                                lock_epoch,
                                started_locked,
                            ) {
                                Ok(()) => {
                                    let msg = if this.locale().is_english() {
                                        format!("Exported notes for {book_title} as Markdown.")
                                    } else {
                                        format!("已导出《{book_title}》的划线与完读笔记 Markdown。")
                                    };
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
            Action::ReplaceBookCover(book_id) => {
                self.hide(cx);
                let dialog = rfd::AsyncFileDialog::new()
                    .set_parent(window)
                    .set_title(self.tr("选择新的书籍封面图片", "Choose Book Cover Image"))
                    .add_filter(self.tr("图片", "Image"), &["png", "jpg", "jpeg", "webp"]);
                cx.spawn_in(window, async move |this, cx| {
                    if let Some(handle) = dialog.pick_file().await {
                        let path = handle.path().to_owned();
                        let _ = this.update(cx, |this, cx| {
                            match this.store.set_book_cover(&book_id, &path) {
                                Ok(()) => {
                                    let msg = this
                                        .tr(
                                            "已更新这本书的本地封面图片。",
                                            "Updated local cover image.",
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
                let locked = self.store.state.journal_locked;
                let msg = if self.locale().is_english() {
                    if locked {
                        format!(
                            "Health check complete: SQLite {} · {} total footprint (journal counts hidden while locked).",
                            if report.db_ok { "OK" } else { "Warning" },
                            diagnostics::format_bytes(report.total_bytes)
                        )
                    } else {
                        format!(
                            "Health check complete: SQLite {} · {} FTS5 memories · {} total footprint.",
                            if report.db_ok { "OK" } else { "Warning" },
                            report.fts_indexed_count,
                            diagnostics::format_bytes(report.total_bytes)
                        )
                    }
                } else if locked {
                    format!(
                        "健康诊断完成：SQLite {} · 本地总占用 {}（手账已锁定保护）。",
                        if report.db_ok { "正常" } else { "需修复" },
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
                let locked = self.store.state.journal_locked;
                let msg = if self.locale().is_english() {
                    if locked {
                        format!(
                            "Database optimized: SQLite {} · removed {} orphan folder(s) (reclaimed {}).",
                            if repair.db_ok { "OK" } else { "Warning" },
                            repair.orphans_removed,
                            diagnostics::format_bytes(repair.reclaimed_bytes)
                        )
                    } else {
                        format!(
                            "Database optimized: SQLite {} · rebuilt {} FTS5 memories · removed {} orphan folder(s) (reclaimed {}).",
                            if repair.db_ok { "OK" } else { "Warning" },
                            repair.fts_indexed_count,
                            repair.orphans_removed,
                            diagnostics::format_bytes(repair.reclaimed_bytes)
                        )
                    }
                } else if locked {
                    format!(
                        "数据库优化完成：SQLite {} · 清理冗余目录 {} 个（释放 {}）。",
                        if repair.db_ok { "正常" } else { "异常" },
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
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，完整备份包含手账，请先解锁手账后再导出。",
                        "Journal Privacy Lock is active. Full backups include journal entries; unlock your journal first."
                    )
                );
                self.sync_remote_inputs_to_store(cx)?;
                let secrets = self.store.load_secrets();
                let trimmed = secrets.sync_passphrase.trim();
                if self.store.state.sync.e2ee_enabled && trimmed.is_empty() {
                    anyhow::bail!(
                        "{}",
                        self.tr(
                            "已开启端到端加密但未填写同步密钥，已中止明文完整备份导出。请先填写或生成同步密钥。",
                            "E2EE encryption is enabled without a sync passphrase; plain full backup aborted. Set a passphrase first."
                        )
                    );
                }
                let pass = (!trimmed.is_empty()).then(|| trimmed.to_owned());
                let lock_epoch = self.journal_lock_epoch;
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
                            match this.commit_export_full_backup(
                                &dest,
                                pass.as_deref(),
                                lock_epoch,
                            ) {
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
                anyhow::ensure!(
                    !self.store.state.journal_locked,
                    "{}",
                    self.tr(
                        "手账私密锁已开启，请先解锁手账后再恢复完整备份。",
                        "Journal Privacy Lock is active. Unlock your journal before restoring a full backup."
                    )
                );
                self.sync_remote_inputs_to_store(cx)?;
                let secrets = self.store.load_secrets();
                let pass = (!secrets.sync_passphrase.trim().is_empty())
                    .then(|| secrets.sync_passphrase.trim().to_owned());
                let lock_epoch = self.journal_lock_epoch;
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
                            match this.commit_restore_full_backup(
                                &src,
                                pass.as_deref(),
                                lock_epoch,
                                cx,
                            ) {
                                Ok(report) => {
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
                let (tx, rx) = self.notifying_channel();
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
            // ================= 阶段回顾「阅读旅程」（R15 §S2）=================
            Action::OpenJourney => {
                self.open_journey(window, cx);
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

    pub(super) fn book_is_finished_for_completion(book: &glow_core::Book) -> bool {
        book.finished_at.is_some()
            || book.completion_ticket_no.is_some()
            || book.shelf_status.as_deref() == Some("finished")
            || book.progress.is_some_and(|p| p >= 0.999)
    }

    /// 共读请求失败的界面文案：被输出闸整条丢弃的回答给出可解释说明，不带被丢弃的原文。
    pub(super) fn companion_error_text(&self, err: &anyhow::Error) -> String {
        if err
            .downcast_ref::<mood::CompanionReplyDiscarded>()
            .is_some()
        {
            self.tr(
                "这次回答越过了你读到的位置，已整条丢弃。可以把范围缩到当前章节再试。",
                "This reply went past where you have read, so the whole answer was discarded. Try narrowing the scope to the current chapter.",
            )
            .to_owned()
        } else {
            err.to_string()
        }
    }

    /// 读取本书 EPUB 字节（提示构造与输出闸都要在真实书本上重建已读边界）。
    pub(super) fn read_book_epub_bytes(&self, book_id: &str) -> anyhow::Result<Vec<u8>> {
        fs::read(
            self.store
                .root
                .join("books")
                .join(book_id)
                .join("book.epub"),
        )
        .context("无法读取书籍文件")
    }

    pub(super) fn build_book_spoiler_context_by_id(
        &self,
        book_id: &str,
    ) -> anyhow::Result<(Vec<u8>, book_context::SpoilerSafeContext)> {
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .context("请先打开一本书")?;
        let epub_bytes = self.read_book_epub_bytes(book_id)?;
        let ctx = book_context::build_spoiler_safe_context(
            &epub_bytes,
            &book.title,
            &book.author,
            book.location.as_ref().map(|l| l.cfi.as_str()),
            book.chapter.as_deref(),
            book.progress,
        )?;
        Ok((epub_bytes, ctx))
    }

    pub(super) fn build_active_book_spoiler_context(
        &self,
    ) -> anyhow::Result<(String, book_context::SpoilerSafeContext)> {
        let book_id = self.active_book.clone().context("请先打开一本书")?;
        let (_, ctx) = self.build_book_spoiler_context_by_id(&book_id)?;
        Ok((book_id, ctx))
    }

    pub(super) fn build_active_book_passage_scope(
        &self,
        selection_cfi: &str,
        selected_text: &str,
    ) -> anyhow::Result<(String, ReadPositionKey, book_context::VerifiedPassageScope)> {
        let book_id = self.active_book.clone().context("请先打开一本书")?;
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .context("请先打开一本书")?;
        let epub_bytes = fs::read(
            self.store
                .root
                .join("books")
                .join(&book.id)
                .join("book.epub"),
        )
        .context("无法读取书籍文件")?;
        let scope = book_context::build_verified_passage_scope(
            &epub_bytes,
            &book.title,
            &book.author,
            book.location.as_ref().map(|l| l.cfi.as_str()),
            book.chapter.as_deref(),
            book.progress,
            selection_cfi,
            selected_text,
        )?;
        let boundary = ReadPositionKey::from_book_and_ctx(book, &scope.context);
        Ok((book_id, boundary, scope))
    }

    pub(super) fn open_echo_ai_preview(&mut self) {
        if self.store.state.journal_locked {
            self.echo_ai_preview = Some(EchoAiPreviewState::Blocked(
                self.tr(
                    "手账私密锁已开启，锁态下不能发起 AI 共读请求。",
                    "Journal Privacy Lock is active. AI co-reading is blocked while locked.",
                )
                .to_owned(),
            ));
            self.spoilers.insert("__echo_ai_preview".into());
            return;
        }
        let cfi = self.echo_cfi.clone();
        let original_input = self.echo_input.trim().to_owned();
        if original_input.is_empty() {
            self.echo_ai_preview = Some(EchoAiPreviewState::Blocked(
                self.tr(
                    "请先在书中选中一段文字。",
                    "Select a passage in the book first.",
                )
                .to_owned(),
            ));
            self.spoilers.insert("__echo_ai_preview".into());
            return;
        }
        match self.build_active_book_passage_scope(&cfi, &original_input) {
            Ok((book_id, boundary, scope)) => {
                self.echo_ai_preview = Some(EchoAiPreviewState::Authorized(Box::new(
                    AuthorizedPassageScope {
                        session: self.session.clone(),
                        lock_epoch: self.journal_lock_epoch,
                        selection_gen: self.echo_selection_gen,
                        book_id,
                        cfi,
                        original_input,
                        boundary,
                        scope,
                    },
                )));
            }
            Err(err) => {
                self.echo_ai_preview = Some(EchoAiPreviewState::Blocked(err.to_string()));
            }
        }
        self.spoilers.insert("__echo_ai_preview".into());
    }

    pub(super) fn open_footnote_ai_preview(&mut self) {
        if self.store.state.journal_locked {
            self.footnote_ai_preview = Some(FootnoteAiPreviewState::Blocked(
                self.tr(
                    "手账私密锁已开启，锁态下不能发起 AI 注脚请求。",
                    "Journal Privacy Lock is active. AI footnote requests are blocked while locked.",
                )
                .to_owned(),
            ));
            self.spoilers.insert("__footnote_ai_preview".into());
            return;
        }
        let term = self.footnote_term.trim().to_owned();
        let cfi = self.footnote_cfi.clone();
        if term.is_empty() {
            self.footnote_ai_preview = Some(FootnoteAiPreviewState::Blocked(
                self.tr("没有待释义的词句。", "No term selected for footnote.")
                    .to_owned(),
            ));
            self.spoilers.insert("__footnote_ai_preview".into());
            return;
        }
        match self.build_active_book_passage_scope(&cfi, &term) {
            Ok((book_id, boundary, scope)) => {
                self.footnote_ai_preview = Some(FootnoteAiPreviewState::Authorized(Box::new(
                    AuthorizedFootnoteScope {
                        session: self.session.clone(),
                        lock_epoch: self.journal_lock_epoch,
                        selection_gen: self.footnote_selection_gen,
                        book_id,
                        cfi,
                        term,
                        boundary,
                        scope,
                    },
                )));
            }
            Err(err) => {
                self.footnote_ai_preview = Some(FootnoteAiPreviewState::Blocked(err.to_string()));
            }
        }
        self.spoilers.insert("__footnote_ai_preview".into());
    }

    /// Strictly validate whether `book.companion` is provably within `ctx`'s current read boundary.
    /// - At 0% (`total_read_chars == 0`), cached companion content is never reusable.
    /// - If a runtime exact `(chapter_index, char_offset)` bound exists for this `generated_at`,
    ///   compare exact sub-chapter offsets (`bound <= current`).
    /// - If loaded from disk across restart (no runtime offset bound), same-chapter + same-percent
    ///   cannot prove sub-chapter safety (R21 / D184) and is treated as stale; only strictly
    ///   earlier chapter or strictly lower floored percent in the same chapter is accepted.
    pub(super) fn validated_companion_cache_for_book<'a>(
        &self,
        book: &'a glow_core::Book,
        ctx: &book_context::SpoilerSafeContext,
    ) -> Option<&'a BookCompanionCache> {
        if ctx.total_read_chars == 0 {
            return None;
        }
        let cached = book.companion.as_ref()?;
        if cached.skipped_future_chapters < ctx.skipped_future_chapters {
            return None;
        }
        if cached.progress_percent > ctx.progress_percent {
            return None;
        }
        let current_bound = ReadPositionKey::from_book_and_ctx(book, ctx);
        if let Some((gen_at, bound)) = self.companion_runtime_bounds.get(&book.id)
            && *gen_at == cached.generated_at
        {
            return bound.is_within(&current_bound).then_some(cached);
        }
        // No runtime sub-chapter offset proof (e.g. loaded from disk across restart):
        // check chapter index from skipped_future_chapters & title
        let cached_ch_idx = ctx
            .total_chapters
            .checked_sub(cached.skipped_future_chapters + 1)?;
        if cached_ch_idx < ctx.cutoff_chapter_index
            || (cached_ch_idx == ctx.cutoff_chapter_index
                && cached.cutoff_chapter == ctx.cutoff_chapter_title
                && cached.progress_percent < ctx.progress_percent)
        {
            Some(cached)
        } else {
            None
        }
    }

    /// Re-verify all cached/in-flight/displayed spoiler-bounded state after location changes or book open.
    pub(super) fn invalidate_stale_spoiler_state_for_book(
        &mut self,
        book_id: &str,
        cx: &mut Context<Self>,
    ) {
        // Rebuild the verified boundary only when some existing state uses it.
        // Requests and late responses always perform their own fresh verification.
        let has_companion = self
            .store
            .state
            .books
            .iter()
            .any(|b| b.id == book_id && b.companion.is_some());
        let needs_boundary = has_companion
            || self
                .companion_preview
                .as_ref()
                .is_some_and(|p| p.book_id == book_id)
            || (self.active_book.as_deref() == Some(book_id)
                && (matches!(
                    self.echo_ai_preview,
                    Some(EchoAiPreviewState::Authorized(_))
                ) || self
                    .echo
                    .as_ref()
                    .is_some_and(|e| !e.demo && !e.reply.trim().is_empty())
                    || matches!(
                        self.footnote_ai_preview,
                        Some(FootnoteAiPreviewState::Authorized(_))
                    )
                    || self.footnote_ai_reply.is_some()
                    || self
                        .quote_card_companion_bound
                        .as_ref()
                        .is_some_and(|b| b.book_id == book_id)));
        let rebuilt = if needs_boundary {
            self.build_book_spoiler_context_by_id(book_id).ok()
        } else {
            None
        };
        let current_bound = rebuilt.as_ref().and_then(|(_, ctx)| {
            self.store
                .state
                .books
                .iter()
                .find(|b| b.id == book_id)
                .map(|b| ReadPositionKey::from_book_and_ctx(b, ctx))
        });

        // 1. Validate or clear book.companion cache
        let companion_is_valid = rebuilt.as_ref().is_some_and(|(_, ctx)| {
            self.store
                .state
                .books
                .iter()
                .find(|b| b.id == book_id)
                .and_then(|b| self.validated_companion_cache_for_book(b, ctx))
                .is_some()
        });
        if !companion_is_valid {
            if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id)
                && book.companion.is_some()
            {
                book.companion = None;
                self.dirty = true;
            }
            self.companion_runtime_bounds.remove(book_id);
        }

        // 2. Invalidate companion preview & in-flight companion request if position moved/rewound
        if self
            .companion_preview
            .as_ref()
            .is_some_and(|p| p.book_id == book_id)
        {
            let still_matches = current_bound.as_ref().is_some_and(|cur| {
                self.companion_preview
                    .as_ref()
                    .is_some_and(|p| p.boundary.matches_boundary(cur))
            });
            if !still_matches {
                self.companion_preview = None;
            }
        }
        if self.active_book.as_deref() == Some(book_id) {
            // Invalidate Echo AI preview if boundary changed
            if let Some(EchoAiPreviewState::Authorized(auth)) = &self.echo_ai_preview {
                let still_matches = current_bound
                    .as_ref()
                    .is_some_and(|cur| auth.boundary.matches_boundary(cur));
                if !still_matches {
                    self.echo_ai_preview = None;
                    self.spoilers.remove("__echo_ai_preview");
                }
            }
            // Clear displayed Echo AI reply if echo_cfi is now past the read boundary
            if self
                .echo
                .as_ref()
                .is_some_and(|e| !e.demo && !e.reply.trim().is_empty())
            {
                let echo_still_safe = rebuilt.as_ref().is_some_and(|(epub_bytes, ctx)| {
                    book_context::is_cfi_within_boundary(epub_bytes, &self.echo_cfi, ctx)
                });
                if !echo_still_safe {
                    self.echo = Some(echo::passage_echo(&self.echo_input));
                }
            }
            // Invalidate Footnote AI preview & displayed reply if footnote_cfi is now past boundary
            if let Some(FootnoteAiPreviewState::Authorized(auth)) = &self.footnote_ai_preview {
                let still_matches = current_bound
                    .as_ref()
                    .is_some_and(|cur| auth.boundary.matches_boundary(cur));
                if !still_matches {
                    self.footnote_ai_preview = None;
                    self.spoilers.remove("__footnote_ai_preview");
                }
            }
            if self.footnote_ai_reply.is_some() {
                let fn_still_safe = rebuilt.as_ref().is_some_and(|(epub_bytes, ctx)| {
                    book_context::is_cfi_within_boundary(epub_bytes, &self.footnote_cfi, ctx)
                });
                if !fn_still_safe {
                    self.footnote_ai_reply = None;
                }
            }
            // Close stale companion poster modal if rewound past its boundary
            if let Some(poster_bound) = &self.quote_card_companion_bound
                && poster_bound.book_id == book_id
            {
                let poster_still_safe = current_bound
                    .as_ref()
                    .is_some_and(|cur| cur.total_read_chars > 0 && poster_bound.is_within(cur));
                if !poster_still_safe {
                    self.quote_card_companion_bound = None;
                    if matches!(self.active_modal, Some(ActiveModal::QuoteCard(_))) {
                        self.active_modal = None;
                    }
                }
            }
        }

        // The preview cache compares the exact reading position before rendering.
        let _ = cx;
    }

    fn ensure_companion_preview(&mut self) -> anyhow::Result<()> {
        let Some(book_id) = self.active_book.clone() else {
            return Ok(());
        };
        let Ok((_, ctx)) = self.build_active_book_spoiler_context() else {
            if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id) {
                book.companion = None;
            }
            self.companion_runtime_bounds.remove(&book_id);
            self.companion_preview = None;
            return Ok(());
        };
        let boundary = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .map(|b| ReadPositionKey::from_book_and_ctx(b, &ctx));
        let cache_valid = self
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .and_then(|b| self.validated_companion_cache_for_book(b, &ctx))
            .is_some();
        if let Some(bound) = boundary.clone() {
            self.companion_preview = if ctx.total_read_chars > 0 {
                Some(AuthorizedCompanionScope {
                    session: self.session.clone(),
                    lock_epoch: self.journal_lock_epoch,
                    book_id: book_id.clone(),
                    boundary: bound,
                    ctx: ctx.clone(),
                })
            } else {
                None
            };
        }
        if cache_valid {
            return Ok(());
        }
        if ctx.total_read_chars == 0 {
            if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id) {
                book.companion = None;
            }
            self.companion_runtime_bounds.remove(&book_id);
            self.companion_selected_char = 0;
            return Ok(());
        }
        let preview = book_context::offline_companion_preview(&ctx);
        let generated_at = preview.generated_at.clone();
        if let Some(book) = self.store.state.books.iter_mut().find(|b| b.id == book_id) {
            book.companion = Some(preview);
        }
        if let Some(bound) = boundary {
            self.companion_runtime_bounds
                .insert(book_id, (generated_at, bound));
        }
        self.companion_selected_char = 0;
        Ok(())
    }

    // ================= UI: Spoiler-Free AI Companion Drawer =================
    #[inline(never)]
    /// 当前共读缓存里可回原文的引用条目：章节名 + 本地原文短摘录 + CFI。
    /// 引用全部来自 core（`BookCompanionCache::evidence`，原文与 CFI 锚点已校验），
    /// 这里只做展示裁剪，不拿模型复述或模板充当引文。
    pub(super) fn companion_evidence_rows(cache: &BookCompanionCache) -> Vec<CompanionEvidenceRow> {
        cache
            .evidence
            .iter()
            .map(|evidence| CompanionEvidenceRow {
                id: evidence.id.clone(),
                chapter_title: evidence.chapter_title.clone(),
                quote: short_evidence_quote(&evidence.quote),
                cfi: evidence.cfi.clone(),
            })
            .collect()
    }

    /// 引用条目的点击动作：回到原文（`locate(cfi)`）。
    pub(super) fn companion_evidence_action(row: &CompanionEvidenceRow) -> Action {
        Action::Locate(row.cfi.clone())
    }

    /// 引用区：每条引用一个可点击条目，点击 / Enter / Space 发 `Action::Locate(cfi)`。
    /// 没有引用时如实说明，不编造；不自动跳转、不抢焦点。
    fn companion_evidence_section(
        &self,
        cache: &BookCompanionCache,
        rows: &[CompanionEvidenceRow],
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme();
        let mut section = v_flex()
            .id("companion-evidence-section")
            .debug_selector(|| "companion-evidence-section".into())
            .w_full()
            .min_w_0()
            .gap_2()
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "原文依据 · 点一条就回到那句话",
                        "Evidence in the text · click one to jump back",
                    )),
            );
        if rows.is_empty() {
            section = section.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "本次回答没有可回溯的引用",
                        "This reply has no citation you can trace back",
                    )),
            );
        }
        if cache
            .citation_issues
            .iter()
            .any(|issue| matches!(issue, CompanionCitationIssue::Unstructured))
        {
            section = section.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "本次回答未能整理成结构，已按原文逐行呈现。",
                        "This reply could not be structured, so it is shown line by line.",
                    )),
            );
        }
        for (idx, row) in rows.iter().enumerate() {
            let click_row = row.clone();
            let key_row = row.clone();
            section = section.child(
                div()
                    .id(SharedString::from(format!("companion-evidence-{idx}")))
                    .debug_selector(move || format!("companion-evidence-{idx}"))
                    .role(Role::Button)
                    .aria_label(row.quote.clone())
                    .tab_index(0)
                    .cursor_pointer()
                    .w_full()
                    .min_w_0()
                    .px_3()
                    .py_2()
                    .border_l_2()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .hover(|style| style.bg(self.hover_surface()))
                    .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Self::companion_evidence_action(&click_row), window, cx);
                    }))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            this.act(Self::companion_evidence_action(&key_row), window, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .child(
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(row.chapter_title.clone()),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.display_font())
                                    .line_height(relative(1.6))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(format!("“{}”", row.quote)),
                            ),
                    ),
            );
        }
        section
    }

    pub(super) fn drawer_companion(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let dark = self.is_dark();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let verified_ctx = self
            .build_active_book_spoiler_context()
            .ok()
            .map(|(_, c)| c);
        let cache = book.and_then(|b| {
            verified_ctx
                .as_ref()
                .and_then(|ctx| self.validated_companion_cache_for_book(b, ctx))
        });
        let can_analyze = verified_ctx
            .as_ref()
            .is_some_and(|ctx| ctx.total_read_chars > 0)
            && !self.store.state.journal_locked;
        let loading = self.companion_rx.is_some();

        let mut panel = v_flex().gap_4().w_full().min_w_0();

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
                        .min_w_0()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .line_height(relative(1.45))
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
                    .primary()
                    .disabled(!can_analyze),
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
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.55))
                                    .child(item.clone()),
                            ),
                    );
                }
                panel = panel.child(threads_box);
            }
            // 引用区：只渲染 core 提供的真实证据条目；本地预览不产生引用，整段不出现。
            if cache.is_ai {
                let evidence_rows = Self::companion_evidence_rows(cache);
                panel = panel.child(self.companion_evidence_section(cache, &evidence_rows, cx));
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
                v_flex()
                    .w_full()
                    .min_w_0()
                    .items_start()
                    .gap_2()
                    .p_3()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.52))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.5))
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
        let runtime_cfg = tts::TtsRuntimeConfig::from_store(
            &self.store.state.tts,
            &self.store.state.ai,
            &self.store.load_secrets(),
            &self.store.root,
        );

        let status_label = if st.loading {
            self.tr("正在合成语音…", "Synthesizing audio…").to_owned()
        } else if st.active && !st.paused {
            let engine = if st.engine_label.is_empty() {
                self.tr("微光语音引擎", "Glow Speech Engine").to_owned()
            } else {
                localized_engine_label(&st.engine_label, en)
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
                ))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(self.tr("读到本章末停播", "Stop at Chapter End")),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr(
                                            "读完当前章即渐弱停播（需正在朗读）。",
                                            "Fades out and stops when the current chapter ends (while listening).",
                                        )),
                                ),
                        )
                        .child(self.pill_button(
                            self.tr("读到本章末", "End of Chapter"),
                            None,
                            self.sleep_chapter_end.is_some(),
                            Action::ToggleChapterEndSleepTimer,
                            cx,
                        )),
                ),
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
                .when_some(runtime_cfg.openai_retirement_hint(en), |this, hint| {
                    this.child(
                        div()
                            .id("tts-openai-retirement-hint")
                            .debug_selector(|| "tts-openai-retirement-hint".into())
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.45))
                            .text_color(rgb(self.warning_hex()))
                            .child(hint),
                    )
                })
                .when(runtime_cfg.uses_cloud_voice(), |this| {
                    this.child(
                        div()
                            .id("tts-cloud-voice-disclosure")
                            .debug_selector(|| "tts-cloud-voice-disclosure".into())
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.45))
                            .text_color(rgb(hex(&t.muted)))
                            .child(tts::cloud_voice_disclosure(en)),
                    )
                })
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
                SegmentedOption {
                    label: self.tr("声音", "Sound"),
                    selector: "ambient-tab-sound",
                    value: 0u8,
                },
                SegmentedOption {
                    label: self.tr("阅读空间", "Reading Spaces"),
                    selector: "ambient-tab-spaces",
                    value: 1u8,
                },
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
                let recipe_accessible = format!("{name}: {desc}");
                recipe_row = recipe_row.child(
                    v_flex()
                        .id(SharedString::from(format!("mix-recipe-{rid}")))
                        .role(Role::Button)
                        .aria_label(recipe_accessible)
                        .aria_toggled(if selected {
                            gpui::accesskit::Toggled::True
                        } else {
                            gpui::accesskit::Toggled::False
                        })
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
                                // 开关状态只用强调色实心 / 空心点（去掉全应用唯一的绿色状态点）。
                                .child(self.ambient_state_dot(active))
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
                    self.tr("昼夜随动", "Circadian daylight auto"),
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
            .debug_selector(|| "soundscape-mixer-overlay".into())
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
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
                    .on_mouse_down(MouseButton::Right, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_down(MouseButton::Middle, |_, _, cx| {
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
                            .flex_shrink_0()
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
                    .child(
                        div()
                            .id("soundscape-mixer-scroll")
                            .debug_selector(|| "soundscape-mixer-scroll".into())
                            .flex_shrink(1.)
                            .min_h_0()
                            .overflow_y_scroll()
                            .pr_1()
                            .child(if active_tab == 0 {
                                sound_body.into_any_element()
                            } else {
                                spaces_body.into_any_element()
                            }),
                    ),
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

    /// 偏好设置 → 阅读空间：书籍体例开关（首行缩进 + 两端对齐）。
    /// 状态真源是 `State::reader_book_style`，经 `BridgeTheme.book_style` 下发给正文 WebView。
    pub(super) fn settings_reading_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        v_flex()
            .id("settings-reading-card")
            .debug_selector(|| "settings-reading-card".into())
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("正文排印", "Prose typesetting")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("书籍体例", "Book Typography")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "只影响书页正文，不改字号、行距与版心。",
                                "Applies to book pages only; font size, line height and measure stay unchanged.",
                            )),
                    ),
            )
            .child(self.render_switch_setting_row(
                "toggle-book-style",
                self.tr(
                    "书籍体例（首行缩进 + 两端对齐）",
                    "Book typography (first-line indent + justified)",
                ),
                self.tr(
                    "像纸质书一样首行缩进两格并两端对齐，段间不再留空行。",
                    "Indents the first line and justifies prose like a printed book, without paragraph gaps.",
                ),
                self.store.state.reader_book_style,
                Action::ToggleBookStyle,
                cx,
            ))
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
                                        "语音模型名（留空由服务决定；Kokoro 可填 kokoro）",
                                        "Speech Model (blank lets the server decide; Kokoro: kokoro)",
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
            .when_some(runtime_cfg.openai_retirement_hint(en), |this, hint| {
                this.child(
                    div()
                        .id("settings-tts-openai-retirement-hint")
                        .debug_selector(|| "settings-tts-openai-retirement-hint".into())
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .line_height(relative(1.45))
                        .text_color(rgb(self.warning_hex()))
                        .child(hint),
                )
            })
            .when(runtime_cfg.uses_cloud_voice(), |this| {
                this.child(
                    div()
                        .id("settings-tts-cloud-voice-disclosure")
                        .debug_selector(|| "settings-tts-cloud-voice-disclosure".into())
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .line_height(relative(1.45))
                        .text_color(rgb(hex(&t.muted)))
                        .child(tts::cloud_voice_disclosure(en)),
                )
            })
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
            .child(mode_pills)
            // 未核验来源的 opt-in：与同步模式无关（备份走同一份 snapshot），因此常显。
            .child(self.render_switch_setting_row(
                "sync-toggle-unverified-sources",
                self.tr(
                    "同步未核验来源的在线书（默认关闭）",
                    "Sync books from unverified online sources (off by default)",
                ),
                self.tr(
                    "开启后，来自第三方在线书源且未核验的书也会进入同步与备份。",
                    "When on, books from third-party online sources that are not verified also join sync and backup.",
                ),
                sync.include_unverified_sources,
                Action::ToggleSyncUnverifiedSources,
                cx,
            ));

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
                if self.store.state.journal_locked {
                    self.tr("手账已锁定保护", "Protected (Locked)").into()
                } else if en {
                    format!("{} entries", report.fts_indexed_count)
                } else {
                    format!("{} 条记忆", report.fts_indexed_count)
                },
                false,
            ))
            .child(stat_pill(
                self.tr("书库 / 划线 / 手账", "Books / Notes / Journal")
                    .into(),
                if self.store.state.journal_locked {
                    format!(
                        "{} / {} / {}",
                        report.book_count,
                        report.highlight_count,
                        self.tr("已上锁", "Locked")
                    )
                } else {
                    format!(
                        "{} / {} / {}",
                        report.book_count, report.highlight_count, report.journal_count
                    )
                },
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
                        "完整备份包（.glowbackup）包含你的全部书目、划线、手账、阅读记录、自定义主题与书房 EPUB 文件，绝不包含 API Key 或 Token，并受手账私密锁保护（上锁期间禁止导出与恢复）。若已开启端到端加密且未填写同步密钥，导出将中止；已填写密钥时自动以 AES-256-GCM 整包加密。恢复采用无损合并，不会覆盖设备上的新笔记。",
                        "Full backups (.glowbackup) bundle books, highlights, journal entries, sessions, custom themes, and EPUBs with zero API keys or tokens, and are guarded by Journal Privacy Lock (blocked while locked). When E2EE is enabled without a passphrase, export aborts; with a passphrase set, backups are AES-256-GCM encrypted. Restore merges cleanly without overwriting local notes.",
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
                        .primary()
                        .disabled(self.store.state.journal_locked),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("从备份无损恢复", "Restore Backup"),
                            IconName::Plus,
                            Action::ImportFullBackup,
                            cx,
                        )
                        .outline()
                        .disabled(self.store.state.journal_locked),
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

/// 「正在读」条控件动作 → 既有 Tts* 动作的纯映射（宿主分发与 ui-test 共用）。
pub(super) fn tts_control_feature_action(action: TtsControlAction, rate: f32) -> Action {
    match action {
        TtsControlAction::PlayPause => Action::TtsPauseResume,
        TtsControlAction::Prev => Action::TtsPrev,
        TtsControlAction::Next => Action::TtsNext,
        TtsControlAction::RateUp => Action::TtsRate(rate + TTS_RATE_STEP),
        TtsControlAction::RateDown => Action::TtsRate(rate - TTS_RATE_STEP),
        TtsControlAction::Close => Action::TtsStop,
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod tts_control_tests {
    use super::*;
    use core::prelude::v1::test;

    fn tts_control_app<'a>(
        cx: &'a mut TestAppContext,
        dir: &tempfile::TempDir,
    ) -> (Entity<ReadingApp>, &'a mut gpui::VisualTestContext) {
        cx.update(gpui_kit::init);
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx))
    }

    #[test]
    fn tts_control_actions_map_onto_the_existing_tts_actions() {
        assert!(matches!(
            tts_control_feature_action(TtsControlAction::PlayPause, 1.0),
            Action::TtsPauseResume
        ));
        assert!(matches!(
            tts_control_feature_action(TtsControlAction::Prev, 1.0),
            Action::TtsPrev
        ));
        assert!(matches!(
            tts_control_feature_action(TtsControlAction::Next, 1.0),
            Action::TtsNext
        ));
        assert!(matches!(
            tts_control_feature_action(TtsControlAction::Close, 1.0),
            Action::TtsStop
        ));
        match tts_control_feature_action(TtsControlAction::RateUp, 1.0) {
            Action::TtsRate(rate) => assert!((rate - 1.05).abs() < 1e-6),
            other => panic!("RateUp 应映射到 TtsRate，实际 {other:?}"),
        }
        match tts_control_feature_action(TtsControlAction::RateDown, 1.0) {
            Action::TtsRate(rate) => assert!((rate - 0.95).abs() < 1e-6),
            other => panic!("RateDown 应映射到 TtsRate，实际 {other:?}"),
        }
    }

    #[gpui::test]
    fn tts_control_rate_buttons_reach_the_host_rate_state(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let (app, cx) = tts_control_app(cx, &dir);
        app.update_in(cx, |app, window, cx| {
            let before = app.store.state.tts.rate;
            app.handle_tts_control(TtsControlAction::RateUp, window, cx);
            assert!((app.store.state.tts.rate - (before + TTS_RATE_STEP)).abs() < 1e-6);
            app.handle_tts_control(TtsControlAction::RateDown, window, cx);
            assert!((app.store.state.tts.rate - before).abs() < 1e-6);
        });
    }

    #[gpui::test]
    fn tts_control_close_stops_reading_and_play_pause_surfaces_host_errors(
        cx: &mut TestAppContext,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let (app, cx) = tts_control_app(cx, &dir);
        app.update_in(cx, |app, window, cx| {
            app.tts_status.active = true;
            app.handle_tts_control(TtsControlAction::Close, window, cx);
            assert!(!app.tts_status.active, "Close 应走 TtsStop");

            // 未开书时 PlayPause 会落到 TtsStart 并失败：错误必须上抛到 error。
            app.error = None;
            app.handle_tts_control(TtsControlAction::PlayPause, window, cx);
            assert!(app.error.is_some(), "宿主分发失败时必须把错误上抛到界面");
            // Prev / Next 在未朗读时是空操作，不得报错。
            app.error = None;
            app.handle_tts_control(TtsControlAction::Prev, window, cx);
            app.handle_tts_control(TtsControlAction::Next, window, cx);
            assert!(app.error.is_none(), "Prev / Next 未朗读时不应报错");
        });
    }
}
