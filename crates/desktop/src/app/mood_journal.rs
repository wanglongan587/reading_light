use super::*;

#[derive(Clone, Debug)]
pub(super) struct PendingJournalDelete {
    pub token: String,
    pub entry_ids: Vec<String>,
    pub is_clear_batch: bool,
    pub deadline: Instant,
    pub commit_error: Option<String>,
    pub lock_epoch: u64,
}

pub(super) const JOURNAL_UNDO_WINDOW: Duration = Duration::from_secs(5);

/// Returns visible countdown seconds `1..=5` while `now < deadline`, or `None` once expired.
/// Uses ceiling milliseconds so t=0..999ms displays 5, t=1000..1999ms displays 4, ..., t=4999ms displays 1.
pub(super) fn pending_delete_visible_secs(deadline: Instant, now: Instant) -> Option<u64> {
    if now >= deadline {
        return None;
    }
    let rem_ms = deadline.saturating_duration_since(now).as_millis();
    Some(rem_ms.div_ceil(1000).clamp(1, 5) as u64)
}

pub(super) fn clean_ticket_display_title(
    entry: &JournalEntry,
    en: bool,
) -> (String, Option<String>) {
    echo::clean_ticket_title_parts(entry, en)
}

fn real_entry_reply(entry: &JournalEntry) -> Option<&str> {
    echo::real_journal_reply(entry)
}

impl ReadingApp {
    pub(super) fn is_journal_entry_pending_delete(&self, entry_id: &str) -> bool {
        self.pending_journal_deletes
            .iter()
            .any(|pending| pending.entry_ids.iter().any(|id| id == entry_id))
    }

    pub(super) fn has_visible_journal_entries(&self) -> bool {
        self.store
            .state
            .journal
            .iter()
            .any(|entry| !self.is_journal_entry_pending_delete(&entry.id))
    }

    fn undo_countdown_snapshot(&self, now: Instant) -> Vec<(String, u64)> {
        self.pending_journal_deletes
            .iter()
            .map(|item| {
                let secs = if item.commit_error.is_some() {
                    0
                } else {
                    pending_delete_visible_secs(item.deadline, now).unwrap_or(0)
                };
                (item.token.clone(), secs)
            })
            .collect()
    }

    /// Computes exact delay until the next visible second change (when Journal banner is visible)
    /// or until the earliest expiry deadline (when Journal is hidden — zero intermediate wakeups).
    pub(super) fn next_undo_wakeup_delay(&self, now: Instant) -> Option<Duration> {
        if self.store.state.journal_locked || self.pending_journal_deletes.is_empty() {
            return None;
        }
        let banner_visible = self.page == Page::Journal;
        let mut min_wait: Option<Duration> = None;
        for item in &self.pending_journal_deletes {
            if item.commit_error.is_some() {
                continue;
            }
            let wait = if now >= item.deadline {
                Duration::ZERO
            } else if banner_visible {
                let rem_ms = item.deadline.saturating_duration_since(now).as_millis() as u64;
                let secs = rem_ms.div_ceil(1000).clamp(1, 5);
                let next_boundary_rem_ms = (secs - 1) * 1000;
                let delta_ms = rem_ms.saturating_sub(next_boundary_rem_ms);
                Duration::from_millis(delta_ms.max(1))
            } else {
                item.deadline.saturating_duration_since(now)
            };
            min_wait = Some(match min_wait {
                Some(prev) => prev.min(wait),
                None => wait,
            });
        }
        min_wait
    }

    pub(super) fn schedule_next_undo_wakeup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.undo_wakeup_gen = self.undo_wakeup_gen.wrapping_add(1);
        let wakeup_gen = self.undo_wakeup_gen;
        if cfg!(test) {
            return;
        }
        let now = self.app_now();
        let Some(wait) = self.next_undo_wakeup_delay(now) else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            futures_timer::Delay::new(wait).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.undo_wakeup_gen != wakeup_gen {
                    return;
                }
                if this.commit_due_journal_deletes() {
                    cx.notify();
                }
                if !this.pending_journal_deletes.is_empty() && !this.store.state.journal_locked {
                    this.schedule_next_undo_wakeup(window, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn queue_journal_delete_entry(
        &mut self,
        entry_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再删除。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        if self.is_journal_entry_pending_delete(&entry_id)
            || !self.store.state.journal.iter().any(|e| e.id == entry_id)
        {
            return Ok(false);
        }
        let now = self.app_now();
        self.spoilers
            .remove(&format!("__journal_entry_expanded:{entry_id}"));
        self.pending_journal_deletes.push(PendingJournalDelete {
            token: entry_id.clone(),
            entry_ids: vec![entry_id],
            is_clear_batch: false,
            deadline: now + JOURNAL_UNDO_WINDOW,
            commit_error: None,
            lock_epoch: self.journal_lock_epoch,
        });
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        self.schedule_next_undo_wakeup(window, cx);
        Ok(true)
    }

    pub(super) fn queue_journal_clear_all(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账后再删除。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        let ids: Vec<String> = self
            .store
            .state
            .journal
            .iter()
            .filter(|e| !self.is_journal_entry_pending_delete(&e.id))
            .map(|e| e.id.clone())
            .collect();
        if ids.is_empty() {
            return Ok(false);
        }
        let now = self.app_now();
        self.pending_journal_delete_seq = self.pending_journal_delete_seq.wrapping_add(1);
        for id in &ids {
            self.spoilers
                .remove(&format!("__journal_entry_expanded:{id}"));
        }
        self.pending_journal_deletes.push(PendingJournalDelete {
            token: format!("clear-{}", self.pending_journal_delete_seq),
            entry_ids: ids,
            is_clear_batch: true,
            deadline: now + JOURNAL_UNDO_WINDOW,
            commit_error: None,
            lock_epoch: self.journal_lock_epoch,
        });
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        self.schedule_next_undo_wakeup(window, cx);
        Ok(true)
    }

    pub(super) fn confirm_journal_delete_action(
        &mut self,
        confirm: &ConfirmAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        match confirm {
            ConfirmAction::DeleteJournalEntry(id) => {
                self.queue_journal_delete_entry(id.clone(), window, cx)?;
            }
            ConfirmAction::ClearJournal => {
                self.queue_journal_clear_all(window, cx)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn clear_journal_undo(&mut self) {
        self.pending_journal_deletes.clear();
        self.last_undo_countdown_snapshot.clear();
        self.undo_wakeup_gen = self.undo_wakeup_gen.wrapping_add(1);
    }

    pub(super) fn prune_pending_journal_deletes_after_sync(&mut self) {
        if self.pending_journal_deletes.is_empty() {
            return;
        }
        let existing_ids: std::collections::HashSet<&str> = self
            .store
            .state
            .journal
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        for item in &mut self.pending_journal_deletes {
            item.entry_ids
                .retain(|id| existing_ids.contains(id.as_str()));
        }
        self.pending_journal_deletes
            .retain(|item| !item.entry_ids.is_empty());
        let now = self.app_now();
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
    }

    /// Commits any pending journal deletions whose 5-second undo deadline has elapsed.
    /// Returns `true` when state or visible countdown seconds changed and UI should redraw.
    pub(super) fn commit_due_journal_deletes(&mut self) -> bool {
        if self.pending_journal_deletes.is_empty() {
            return false;
        }
        if self.store.state.journal_locked {
            self.clear_journal_undo();
            return true;
        }
        let now = self.app_now();
        let mut changed = false;
        let mut remaining = Vec::with_capacity(self.pending_journal_deletes.len());
        let pending = std::mem::take(&mut self.pending_journal_deletes);
        for mut item in pending {
            if item.lock_epoch != self.journal_lock_epoch {
                changed = true;
                continue;
            }
            if item.commit_error.is_none() && now >= item.deadline {
                match self.store.delete_journal_entries(&item.entry_ids) {
                    Ok(_) => {
                        changed = true;
                        continue;
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        item.commit_error = Some(msg.clone());
                        self.set_error(msg);
                        changed = true;
                    }
                }
            }
            remaining.push(item);
        }
        self.pending_journal_deletes = remaining;
        let next_snapshot = self.undo_countdown_snapshot(now);
        if next_snapshot != self.last_undo_countdown_snapshot {
            self.last_undo_countdown_snapshot = next_snapshot;
            changed = true;
        }
        changed
    }

    pub(super) fn undo_pending_journal_delete(&mut self, token: &str) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        // First settle any already-expired items so an expired item cannot be undone past 5.000s.
        self.commit_due_journal_deletes();
        let now = self.app_now();
        let Some(pos) = self
            .pending_journal_deletes
            .iter()
            .position(|item| item.token == token)
        else {
            return Ok(false);
        };
        let item = &self.pending_journal_deletes[pos];
        if item.commit_error.is_none() && now >= item.deadline {
            self.commit_due_journal_deletes();
            return Ok(false);
        }
        self.pending_journal_deletes.remove(pos);
        self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
        Ok(true)
    }

    pub(super) fn retry_failed_journal_delete(&mut self, token: &str) -> anyhow::Result<bool> {
        anyhow::ensure!(
            !self.store.state.journal_locked,
            "{}",
            self.tr(
                "手账私密锁已开启，请先解锁手账。",
                "Journal Privacy Lock is active. Unlock your journal first."
            )
        );
        let Some(pos) = self
            .pending_journal_deletes
            .iter()
            .position(|item| item.token == token)
        else {
            return Ok(false);
        };
        let ids = self.pending_journal_deletes[pos].entry_ids.clone();
        match self.store.delete_journal_entries(&ids) {
            Ok(_) => {
                self.pending_journal_deletes.remove(pos);
                let now = self.app_now();
                self.last_undo_countdown_snapshot = self.undo_countdown_snapshot(now);
                self.error = None;
                Ok(true)
            }
            Err(err) => {
                let msg = err.to_string();
                self.pending_journal_deletes[pos].commit_error = Some(msg.clone());
                self.set_error(msg);
                Err(err)
            }
        }
    }

    pub(super) fn close_journal_secondary_layers(&mut self) {
        self.spoilers.retain(|flag| {
            !matches!(
                flag.as_str(),
                "__journal_drawer_calendar"
                    | "__journal_drawer_postcard"
                    | "__journal_more_open"
                    | "__journal_mood_picker_open"
            ) && !flag.starts_with("__journal_entry_expanded:")
        });
        self.journal_breathing_open = false;
        self.breathing_started = None;
    }

    fn journal_inline_button(
        &self,
        id: impl Into<SharedString>,
        selector: impl Into<String>,
        label: impl Into<String>,
        icon: Option<IconName>,
        on_click: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> Button {
        let id = id.into();
        let selector = selector.into();
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(id.as_ref());
        let mut btn = Button::new(id)
            .label(label.into())
            .ghost()
            .font_family(self.ui_font())
            .text_size(px(TEXT_SM))
            .disabled(self.busy)
            .debug_selector(move || selector.clone())
            .on_click(cx.listener(on_click));
        if let Some(ic) = icon {
            btn = btn.icon(ic);
        }
        btn
    }

    fn render_journal_calendar_drawer(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let (ym, year, month) = current_ym();
        let monthly =
            self.store
                .monthly_reading_summary(&ym)
                .unwrap_or(glow_core::MonthlyReadingSummary {
                    year_month: ym.clone(),
                    total_minutes: 0,
                    active_days: 0,
                    daily_minutes: vec![],
                });
        let total_days = days_in_month(year, month);
        let mut day_cells = h_flex().gap_1p5().flex_wrap().items_center();
        for day in 1..=total_days {
            let key = format!("{year:04}-{month:02}-{day:02}");
            let mins = monthly
                .daily_minutes
                .iter()
                .find(|(d, _)| d == &key)
                .map(|(_, m)| *m)
                .unwrap_or(0);
            let opacity = if mins >= 40 {
                0.88
            } else if mins >= 15 {
                0.58
            } else if mins > 0 {
                0.30
            } else {
                0.06
            };
            day_cells = day_cells.child(
                div()
                    .w(px(24.))
                    .h(px(24.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if mins > 0 {
                        rgb(hex(&t.accent)).opacity(opacity)
                    } else {
                        rgb(hex(&t.text)).opacity(0.05)
                    })
                    .border_1()
                    .border_color(if mins > 0 {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.38))
                    } else {
                        self.border_subtle()
                    })
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(if mins >= 40 {
                        rgb(hex(&t.paper))
                    } else if mins > 0 {
                        rgb(hex(&t.text))
                    } else {
                        rgb(hex(&t.muted))
                    })
                    .child(format!("{day}")),
            );
        }
        let finished_books_count = self
            .store
            .state
            .books
            .iter()
            .filter(|b| b.effective_status() == "finished")
            .count();

        let mut spectrum_dots = h_flex().gap_1p5().items_center().flex_wrap();
        let recent_with_mood: Vec<&JournalEntry> = self
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.mood.is_some())
            .take(14)
            .collect();
        for entry in recent_with_mood.iter().rev() {
            let dot_hex = mood_spectrum_color(entry.mood.as_deref());
            spectrum_dots = spectrum_dots.child(
                div()
                    .w(px(12.))
                    .h(px(7.))
                    .rounded_full()
                    .bg(rgb(dot_hex).opacity(0.86)),
            );
        }

        v_flex()
            .id("monthly-glow-calendar")
            .debug_selector(|| "monthly-glow-calendar".into())
            .w_full()
            .p_5()
            .gap_3p5()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(if en {
                                        format!("{year}-{month:02} · Quiet Reading Log")
                                    } else {
                                        format!("{year} 年 {month} 月 · 静读月历")
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if en {
                                        format!(
                                            "{} reading days this month · {} min total · {} finished in library",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    } else {
                                        format!(
                                            "本月静读 {} 天 · 共 {} 分钟 · 全库已完读 {} 本",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    }),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-calendar-close",
                        "journal-calendar-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_drawer_calendar");
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(day_cells)
            .when(!recent_with_mood.is_empty(), |el| {
                el.child(
                    h_flex()
                        .pt_2p5()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .gap_3()
                        .items_center()
                        .flex_wrap()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr("近期心境回顾", "Recent Mood Notes")),
                        )
                        .child(spectrum_dots),
                )
            })
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)).opacity(if is_dark { 0.88 } else { 0.92 }))
                    .child(self.tr(
                        "无连续打卡要求 · 空白的日子同样属于你。",
                        "No streaks or penalties · Quiet days belong here too.",
                    )),
            )
            .into_any_element()
    }

    fn render_journal_breathing_drawer(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let t = self.theme();
        let en = self.locale().is_english();
        let snap = self.motion_snapshot();
        if let Some(started) = self.breathing_started {
            let elapsed = started.elapsed().as_secs_f32();
            let bp = prism::breathing_phase_for(elapsed, en);
            let session_left = (60.0 - elapsed).max(0.0).ceil() as u32;
            let session_ratio = (elapsed / 60.0).clamp(0.0, 1.0);
            Some(
                v_flex()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .w_full()
                    .p_5()
                    .gap_3p5()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.42))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("4-7-8 呼吸室", "4-7-8 Breathing Room")),
                            )
                            .child(self.button_with_icon_id(
                                "journal-breathing-card-end",
                                self.tr("结束呼吸", "End Breathing"),
                                IconName::X,
                                Action::ToggleBreathing,
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_5()
                            .items_center()
                            .when(!t.reduced_motion, |el| {
                                el.child(prism::breathing_orb_canvas(snap.clone(), elapsed))
                            })
                            .child(
                                v_flex()
                                    .flex_1()
                                    .gap_1p5()
                                    .child(
                                        h_flex()
                                            .gap_2p5()
                                            .items_baseline()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_DISPLAY))
                                                    .font_family(self.display_font())
                                                    .text_color(rgb(hex(&t.text)))
                                                    .child(bp.label),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_HEADING))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.accent)))
                                                    .child(format!("{} s", bp.seconds_left)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(bp.cue),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .pt_1()
                                            .child(
                                                div()
                                                    .w(px(140.))
                                                    .h(px(4.))
                                                    .rounded_full()
                                                    .overflow_hidden()
                                                    .bg(rgb(hex(&t.text)).opacity(0.10))
                                                    .child(
                                                        div()
                                                            .w(relative(session_ratio.max(0.03)))
                                                            .h_full()
                                                            .rounded_full()
                                                            .bg(rgb(hex(&t.accent))),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(if en {
                                                        format!("{session_left}s left")
                                                    } else {
                                                        format!("还剩 {session_left} 秒")
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .into_any_element(),
            )
        } else if self.journal_breathing_open {
            Some(
                h_flex()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .w_full()
                    .p_5()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_4()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(220.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(self.tr("4-7-8 呼吸室", "4-7-8 Breathing Room")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "吸气 4 秒 · 屏息 7 秒 · 呼气 8 秒，坐下来放慢一分钟。",
                                        "Inhale 4s · Hold 7s · Exhale 8s for a calm one-minute pause.",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                self.button_with_icon_id(
                                    "journal-breathing-card-start",
                                    self.tr("开始 1 分钟呼吸", "Start 1-Min Breathe"),
                                    IconName::Wind,
                                    Action::ToggleBreathing,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.journal_inline_button(
                                "journal-breathing-card-close",
                                "journal-breathing-card-close",
                                self.tr("收起", "Close"),
                                Some(IconName::X),
                                |this, _, _, cx| {
                                    this.journal_breathing_open = false;
                                    cx.notify();
                                },
                                cx,
                            )),
                    )
                    .into_any_element(),
            )
        } else {
            None
        }
    }

    fn render_journal_postcard_drawer(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let rediscovery = self.daily_rediscovery();
        let mut card = v_flex()
            .id("journal-rediscovery-postcard")
            .debug_selector(|| "journal-rediscovery-postcard".into())
            .w_full()
            .p_5()
            .gap_3()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Icon::new(IconName::Feather)
                                    .size(px(14.))
                                    .text_color(rgb(hex(&t.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(
                                        self.tr("跨时空重逢明信片", "Postcard from Past Reading"),
                                    ),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-postcard-close",
                        "journal-postcard-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_drawer_postcard");
                            cx.notify();
                        },
                        cx,
                    )),
            );

        if let Some((quote, source, target, total)) = rediscovery {
            let mut actions = h_flex().gap_2().items_center().flex_wrap();
            if let Some(loc) = target {
                actions = actions.child(
                    self.button_with_icon_id(
                        "journal-rediscovery-jump",
                        self.tr("回到书中这一段", "Jump to Passage"),
                        IconName::ArrowUpRight,
                        Action::OpenAt(Box::new(loc)),
                        cx,
                    )
                    .primary(),
                );
            }
            if total > 1 {
                actions = actions.child(self.button_with_icon_id(
                    "journal-rediscovery-next",
                    self.tr("换一封", "Another"),
                    IconName::RefreshCw,
                    Action::NextRediscovery,
                    cx,
                ));
            }
            card = card
                .child(
                    div()
                        .pl_3p5()
                        .border_l_2()
                        .border_color(rgb(hex(&t.accent)))
                        .text_size(px(TEXT_BODY))
                        .font_family(self.editorial_font())
                        .line_height(relative(1.7))
                        .text_color(rgb(hex(&t.text)))
                        .child(if en {
                            format!("“{quote}”")
                        } else {
                            format!("「{quote}」")
                        }),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(source),
                        )
                        .child(actions),
                );
        } else {
            card = card.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "书页里划下的句子或收藏的手账，会在往后的某一天寄来一封重逢明信片。",
                        "Highlights or starred journal notes will return here later as a quiet postcard.",
                    )),
            );
        }

        card.into_any_element()
    }

    fn render_journal_more_menu(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let locked = self.store.state.journal_locked;
        let calendar_open = self.spoilers.contains("__journal_drawer_calendar");
        let postcard_open = self.spoilers.contains("__journal_drawer_postcard");
        let breathing_open = self.breathing_started.is_some() || self.journal_breathing_open;
        let export_book_id = self
            .active_book
            .clone()
            .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
            .or_else(|| {
                self.store
                    .state
                    .last_book
                    .clone()
                    .filter(|id| self.store.state.books.iter().any(|b| &b.id == id))
            })
            .or_else(|| self.store.state.books.first().map(|b| b.id.clone()));

        // D135 Row 1: Strictly two labeled linear-icon entries (Reading Log / Calendar & 4-7-8 Breathing)
        let primary_drawers_row = h_flex()
            .id("journal-more-primary-row")
            .debug_selector(|| "journal-more-primary-row".into())
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.journal_inline_button(
                    "journal-toggle-calendar",
                    "journal-toggle-calendar",
                    self.tr("阅读记录", "Reading Log"),
                    Some(IconName::Sun),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_drawer_calendar");
                        this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.remove("__journal_drawer_postcard");
                            this.journal_breathing_open = false;
                            this.spoilers.insert("__journal_drawer_calendar".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(calendar_open),
            )
            .child(
                self.journal_inline_button(
                    "journal-header-breathing",
                    "journal-header-breathing",
                    if self.breathing_started.is_some() {
                        self.tr("结束呼吸", "End Breathing")
                    } else {
                        self.tr("呼吸室", "Breathing Room")
                    },
                    Some(IconName::Wind),
                    |this, _, window, cx| {
                        this.spoilers.remove("__journal_more_open");
                        if this.breathing_started.is_some() {
                            this.act(Action::ToggleBreathing, window, cx);
                        } else if this.journal_breathing_open {
                            this.journal_breathing_open = false;
                            cx.notify();
                        } else {
                            this.spoilers.remove("__journal_drawer_calendar");
                            this.spoilers.remove("__journal_drawer_postcard");
                            this.journal_breathing_open = true;
                            cx.notify();
                        }
                    },
                    cx,
                )
                .toggled(breathing_open),
            );

        // D135 Row 2: Search & Filter, Rediscovery Postcard
        let discovery_row = h_flex()
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.journal_inline_button(
                    "journal-toggle-search-filter",
                    "journal-toggle-search-filter",
                    self.tr("搜索与筛选", "Search & Filter"),
                    Some(IconName::Search),
                    |this, _, window, cx| {
                        this.journal_search_open = !this.journal_search_open;
                        this.spoilers.remove("__journal_more_open");
                        if this.journal_search_open {
                            let focus = this.journal_search.read(cx).focus_handle(cx).clone();
                            window.focus(&focus, cx);
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(self.journal_search_open),
            )
            .child(
                self.journal_inline_button(
                    "journal-toggle-postcard",
                    "journal-toggle-postcard",
                    self.tr("重逢明信片", "Postcard"),
                    Some(IconName::Feather),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_drawer_postcard");
                        this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.remove("__journal_drawer_calendar");
                            this.journal_breathing_open = false;
                            this.spoilers.insert("__journal_drawer_postcard".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(postcard_open),
            );

        let mut actions = h_flex()
            .gap_2()
            .flex_wrap()
            .items_center()
            .child(
                self.button_with_icon_id(
                    "journal-more-lock",
                    if locked {
                        self.tr("解锁手账", "Unlock Journal")
                    } else {
                        self.tr("手账隐私锁", "Privacy Lock")
                    },
                    IconName::Focus,
                    Action::ToggleJournalLock,
                    cx,
                )
                .toggled(locked),
            )
            .child(
                self.button_with_icon_id(
                    "journal-more-export-md",
                    self.tr("导出手账 Markdown", "Export Journal MD"),
                    IconName::Download,
                    Action::ExportJournalMarkdown,
                    cx,
                )
                .disabled(locked),
            )
            .child(
                self.button_with_icon_id(
                    "journal-more-export-obsidian",
                    self.tr("导出 Obsidian Vault", "Obsidian Vault"),
                    IconName::ArrowUpRight,
                    Action::ExportObsidianVault,
                    cx,
                )
                .disabled(locked),
            );

        if let Some(book_id) = export_book_id {
            actions = actions.child(self.button_with_icon_id(
                "journal-more-export-book",
                self.tr("导出单书 Markdown", "Export Book MD"),
                IconName::BookOpen,
                Action::ExportBookMarkdown(book_id),
                cx,
            ));
        }

        actions = actions
            .child(self.button_with_icon_id(
                "journal-more-export-notion",
                self.tr("导出 Notion CSV", "Notion CSV"),
                IconName::FileText,
                Action::ExportNotionCsv,
                cx,
            ))
            .child(
                self.button_with_icon_id(
                    "journal-more-clear",
                    self.tr("清空日记", "Clear Journal"),
                    IconName::Trash,
                    Action::ClearJournal,
                    cx,
                )
                .disabled(locked || !self.has_visible_journal_entries()),
            );

        v_flex()
            .id("journal-more-menu")
            .debug_selector(|| "journal-more-menu".into())
            .w_full()
            .p_4()
            .gap_3()
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("更多工具与管理", "More Tools & Management")),
                    )
                    .child(self.journal_inline_button(
                        "journal-more-close",
                        "journal-more-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, _, cx| {
                            this.spoilers.remove("__journal_more_open");
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(primary_drawers_row)
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(discovery_row),
            )
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(actions),
            )
            .into_any_element()
    }

    pub(super) fn journal(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let locked = self.store.state.journal_locked;

        // Locked state covers BOTH empty and non-empty journal: reveals zero counts, dates, or content
        if locked {
            let locked_content = v_flex()
                .w_full()
                .max_w(px(1160.))
                .mx_auto()
                .gap_6()
                .child(
                    div()
                        .text_size(px(TEXT_DISPLAY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .font_family(self.display_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(self.tr("手账", "Journal")),
                )
                .child(
                    v_flex()
                        .id("journal-locked-veil-bar")
                        .debug_selector(|| "journal-locked-veil-bar".into())
                        .w_full()
                        .py_12()
                        .px_6()
                        .items_center()
                        .gap_4()
                        .rounded_lg()
                        .bg(rgb(hex(&t.paper)))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            Icon::new(IconName::Focus)
                                .size(px(24.))
                                .text_color(rgb(hex(&t.accent))),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_HEADING))
                                .font_family(self.display_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(self.tr("手账已上锁", "Journal is Locked")),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "私密锁开启期间，随笔、检索、书摘卡、明信片与导出均已隐藏保护。",
                                    "Entries, search, quote cards, postcards, and exports stay concealed while locked.",
                                )),
                        )
                        .child(
                            self.button_with_icon_id(
                                "journal-overlay-unlock",
                                self.tr("解锁手账", "Unlock Journal"),
                                IconName::Focus,
                                Action::ToggleJournalLock,
                                cx,
                            )
                            .primary()
                            .debug_selector(|| "journal-overlay-unlock".into()),
                        ),
                );
            return v_flex()
                .id("journal-scroll")
                .track_scroll(&self.mood_scroll)
                .overflow_y_scroll()
                .size_full()
                .px_7()
                .py_6()
                .child(locked_content)
                .into_any_element();
        }

        let calendar_open = self.spoilers.contains("__journal_drawer_calendar");
        let postcard_open = self.spoilers.contains("__journal_drawer_postcard");
        let more_open = self.spoilers.contains("__journal_more_open");

        // Top quiet header: title + single "More" button (strictly within D §1.2 <= 5 budget)
        let header = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_3()
            .child(
                div()
                    .text_size(px(TEXT_DISPLAY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .font_family(self.display_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.tr("手账", "Journal")),
            )
            .child(
                self.journal_inline_button(
                    "journal-more-trigger",
                    "journal-more-trigger",
                    self.tr("更多", "More"),
                    Some(IconName::Ellipsis),
                    |this, _, _, cx| {
                        let open = !this.spoilers.remove("__journal_more_open");
                        if open {
                            this.spoilers.insert("__journal_more_open".into());
                        }
                        cx.notify();
                    },
                    cx,
                )
                .toggled(more_open),
            );

        // Left Pane: Uncoated-Paper Direct Writer (zero mandatory mood wall, zero pet)
        let raw_draft = self.mood_input.read(cx).value().to_string();
        let trimmed_draft = raw_draft.trim();
        let input_count = trimmed_draft.chars().count();
        let is_editing = input_count > 0;
        let mood_picker_open = self.spoilers.contains("__journal_mood_picker_open");
        let mood_chosen = !self.mood.trim().is_empty();
        let retry_pending = self
            .mood_unsaved
            .as_ref()
            .is_some_and(|pending| pending.input == trimmed_draft && pending.mood == self.mood);

        let mood_micro_label = if mood_chosen {
            i18n::mood_name(self.locale(), &self.mood).to_owned()
        } else {
            self.tr("心境（可选）", "Mood (optional)").to_owned()
        };

        let mut writer_pane = v_flex()
            .id("journal-writer-pane")
            .debug_selector(|| "journal-writer-pane".into())
            .flex_1()
            .min_w(px(300.))
            .gap_4()
            .child(
                v_flex()
                    .w_full()
                    .p_5()
                    .gap_3p5()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "在素纸上直接落笔，仅保存在本机。",
                                "Write directly on paper. Saved privately on this device.",
                            )),
                    )
                    .child(
                        Textarea::new(&self.mood_input)
                            .aria_label(self.tr("手账随笔", "Journal note"))
                            .w_full(),
                    )
                    .when(mood_picker_open, |el| {
                        let mut chips = h_flex().gap_1p5().flex_wrap().items_center();
                        chips = chips.child(
                            self.journal_inline_button(
                                "journal-mood-none",
                                "journal-mood-none",
                                self.tr("不标记", "None"),
                                None,
                                |this, _, _, cx| {
                                    this.mood.clear();
                                    this.spoilers.remove("__journal_mood_chosen");
                                    this.spoilers.remove("__journal_mood_picker_open");
                                    cx.notify();
                                },
                                cx,
                            )
                            .toggled(!mood_chosen),
                        );
                        for &m in echo::MOODS {
                            let m_owned = m.to_owned();
                            let active = mood_chosen && self.mood == m;
                            chips = chips.child(
                                self.journal_inline_button(
                                    format!("journal-mood-opt-{m}"),
                                    format!("journal-mood-opt-{m}"),
                                    i18n::mood_name(self.locale(), m),
                                    None,
                                    move |this, _, window, cx| {
                                        this.act(Action::Mood(m_owned.clone()), window, cx);
                                        this.spoilers.insert("__journal_mood_chosen".into());
                                        this.spoilers.remove("__journal_mood_picker_open");
                                        cx.notify();
                                    },
                                    cx,
                                )
                                .toggled(active),
                            );
                        }
                        el.child(
                            div()
                                .pt_2()
                                .border_t_1()
                                .border_color(self.border_subtle())
                                .child(chips),
                        )
                    })
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .pt_1()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .when(is_editing || mood_chosen || mood_picker_open, |el| {
                                        el.child(
                                            self.journal_inline_button(
                                                "journal-mood-toggle",
                                                "journal-mood-toggle",
                                                mood_micro_label,
                                                Some(IconName::Feather),
                                                |this, _, _, cx| {
                                                    if !this
                                                        .spoilers
                                                        .remove("__journal_mood_picker_open")
                                                    {
                                                        this.spoilers.insert(
                                                            "__journal_mood_picker_open".into(),
                                                        );
                                                    }
                                                    cx.notify();
                                                },
                                                cx,
                                            )
                                            .toggled(mood_chosen || mood_picker_open),
                                        )
                                    })
                                    .when(is_editing, |el| {
                                        el.child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hex(&t.muted)))
                                                .child(format!("{input_count}/1000")),
                                        )
                                        .child(self.journal_inline_button(
                                            "journal-draft-cancel",
                                            "journal-draft-cancel",
                                            self.tr("取消", "Clear"),
                                            None,
                                            |this, _, window, cx| {
                                                this.mood_input.update(cx, |s, cx| {
                                                    s.set_value("", window, cx)
                                                });
                                                this.mood.clear();
                                                this.spoilers.remove("__journal_mood_chosen");
                                                this.spoilers.remove("__journal_mood_picker_open");
                                                cx.notify();
                                            },
                                            cx,
                                        ))
                                    }),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .flex_wrap()
                                    .when(retry_pending || self.mood_rx.is_some(), |el| {
                                        el.child(
                                            self.button_with_icon_id(
                                                "journal-ask-ai-reply",
                                                if self.mood_rx.is_some() {
                                                    self.tr("正在回应…", "Listening…")
                                                } else {
                                                    self.tr("重试保存回答", "Retry Save")
                                                },
                                                IconName::WandSparkles,
                                                Action::SubmitMood,
                                                cx,
                                            )
                                            .disabled(self.mood_rx.is_some()),
                                        )
                                    })
                                    .when(self.mood_rx.is_some(), |el| {
                                        el.child(self.button_with_id(
                                            "journal-cancel-ai-reply",
                                            self.tr("停止等待", "Stop"),
                                            Action::CancelMood,
                                            cx,
                                        ))
                                    })
                                    .child(
                                        self.journal_inline_button(
                                            "journal-save-note",
                                            "journal-save-note",
                                            self.tr("保存随笔", "Save Note"),
                                            Some(IconName::PenLine),
                                            |this, _, window, cx| {
                                                if this.store.state.journal_locked {
                                                    this.set_error(this.tr(
                                                        "手账已上锁，请先解锁后再保存。",
                                                        "Journal is locked. Unlock before saving.",
                                                    ));
                                                    cx.notify();
                                                    return;
                                                }
                                                let text = this
                                                    .mood_input
                                                    .read(cx)
                                                    .value()
                                                    .trim()
                                                    .to_owned();
                                                if text.is_empty() {
                                                    return;
                                                }
                                                if text.chars().count() > 1000 {
                                                    this.set_error(this.tr(
                                                        "随笔请控制在 1000 字以内",
                                                        "Journal note must be 1000 characters or less",
                                                    ));
                                                    cx.notify();
                                                    return;
                                                }
                                                let optional_mood = (!this.mood.trim().is_empty())
                                                    .then(|| this.mood.clone());
                                                let pure_echo = EchoResult {
                                                    quotes: vec![],
                                                    reply: String::new(),
                                                    demo: false,
                                                };
                                                match this.store.record(
                                                    "mood",
                                                    text,
                                                    optional_mood,
                                                    pure_echo,
                                                    None,
                                                ) {
                                                    Ok(()) => {
                                                        this.mood_input.update(cx, |s, cx| {
                                                            s.set_value("", window, cx)
                                                        });
                                                        this.mood.clear();
                                                        this.spoilers
                                                            .remove("__journal_mood_chosen");
                                                        this.spoilers
                                                            .remove("__journal_mood_picker_open");
                                                        this.error = None;
                                                    }
                                                    Err(err) => {
                                                        this.set_error(err.to_string());
                                                    }
                                                }
                                                cx.notify();
                                            },
                                            cx,
                                        )
                                        .primary()
                                        .disabled(!is_editing || self.mood_rx.is_some()),
                                    ),
                            ),
                    ),
            );

        // Render real AI mood reply only when explicitly generated (never demo template)
        if let Some((input, echo)) = self.mood_reply.as_ref()
            && !echo.demo
            && !echo.reply.trim().is_empty()
        {
            writer_pane = writer_pane.child(
                v_flex()
                    .id("journal-mood-reply")
                    .debug_selector(|| "journal-mood-reply".into())
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("AI 回应", "AI Reflection")),
                    )
                    .child(self.echo_card(echo, input, false, cx)),
            );
        }

        // Right Pane: Pure Memory Timeline (unified notes, quotes/echoes, completion slips)
        let query = self.journal_search.read(cx).value().trim().to_lowercase();
        let filtered: Vec<&JournalEntry> = self
            .store
            .state
            .journal
            .iter()
            .filter(|entry| {
                if self.is_journal_entry_pending_delete(&entry.id) {
                    return false;
                }
                let kind_ok = match self.journal_filter {
                    JournalFilter::All => true,
                    JournalFilter::Favorite => entry.favorite,
                    JournalFilter::Mood => entry.kind == "mood",
                    JournalFilter::Selection => entry.kind == "selection",
                    JournalFilter::Ticket => entry.kind == "ticket",
                };
                if !kind_ok {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let input_match = if entry.kind == "ticket" {
                    let (title, author) = clean_ticket_display_title(entry, en);
                    title.to_lowercase().contains(&query)
                        || author.is_some_and(|a| a.to_lowercase().contains(&query))
                        || entry
                            .echo
                            .quotes
                            .first()
                            .is_some_and(|q| q.text.to_lowercase().contains(&query))
                } else {
                    entry.input.to_lowercase().contains(&query)
                };
                let reply_match =
                    real_entry_reply(entry).is_some_and(|r| r.to_lowercase().contains(&query));
                let mood_match = entry
                    .mood
                    .as_deref()
                    .is_some_and(|m| m.to_lowercase().contains(&query));
                input_match || reply_match || mood_match
            })
            .collect();

        let filter_bar = self.render_segmented_control(
            "journal-filter",
            vec![
                SegmentedOption {
                    label: self.tr("全部", "All"),
                    selector: "journal-filter-all",
                    value: JournalFilter::All,
                },
                SegmentedOption {
                    label: self.tr("句子", "Quotes"),
                    selector: "journal-filter-echo",
                    value: JournalFilter::Selection,
                },
                SegmentedOption {
                    label: self.tr("随笔", "Notes"),
                    selector: "journal-filter-mood",
                    value: JournalFilter::Mood,
                },
                SegmentedOption {
                    label: self.tr("完读", "Finished"),
                    selector: "journal-filter-ticket",
                    value: JournalFilter::Ticket,
                },
            ],
            &self.journal_filter,
            Action::JournalFilter,
            cx,
        );

        let fav_active = self.journal_filter == JournalFilter::Favorite;
        let show_timeline_toolbar = self.journal_search_open
            || self.journal_filter != JournalFilter::All
            || !query.is_empty();
        let timeline_toolbar = h_flex()
            .id("journal-search-filter-bar")
            .debug_selector(|| "journal-search-filter-bar".into())
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_2p5()
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .flex_wrap()
                    .child(filter_bar)
                    .child(
                        self.journal_inline_button(
                            "journal-filter-fav",
                            "journal-filter-fav",
                            self.tr("收藏", "Starred"),
                            Some(IconName::Heart),
                            |this, _, window, cx| {
                                let next = if this.journal_filter == JournalFilter::Favorite {
                                    JournalFilter::All
                                } else {
                                    JournalFilter::Favorite
                                };
                                this.act(Action::JournalFilter(next), window, cx);
                            },
                            cx,
                        )
                        .toggled(fav_active),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .w(px(200.))
                            .min_w(px(160.))
                            .child(Input::new(&self.journal_search).w_full()),
                    )
                    .child(self.journal_inline_button(
                        "journal-search-filter-close",
                        "journal-search-filter-close",
                        self.tr("收起", "Close"),
                        Some(IconName::X),
                        |this, _, window, cx| {
                            this.journal_search_open = false;
                            this.journal_filter = JournalFilter::All;
                            this.journal_search
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            window.focus(&this.focus, cx);
                            cx.notify();
                        },
                        cx,
                    )),
            );

        let mut timeline_pane = v_flex()
            .id("journal-timeline-pane")
            .debug_selector(|| "journal-timeline-pane".into())
            .flex_1()
            .min_w(px(460.))
            .gap_3p5()
            .when(show_timeline_toolbar, |pane| pane.child(timeline_toolbar));

        // Return banner when arrived via Echo "View in Journal" jump (restores filter, scroll, and reader anchor)
        if let Some(jump_ret) = self.journal_jump_return.as_ref() {
            let banner_msg = if jump_ret.lifted_filter {
                self.tr(
                    "已临时解除冲突筛选以定位原条目，返回后将自动恢复原筛选与书页位置。",
                    "Temporarily lifted conflicting filter to show this entry. Returning restores your filter and reading spot.",
                )
            } else {
                self.tr(
                    "已定位到原手账条目，可随时返回阅读位置。",
                    "Located the original journal entry. Return to your reading spot anytime.",
                )
            };
            timeline_pane = timeline_pane.child(
                h_flex()
                    .id("journal-return-banner")
                    .debug_selector(|| "journal-return-banner".into())
                    .w_full()
                    .px_4()
                    .py_2p5()
                    .justify_between()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.accent)).opacity(if is_dark { 0.16 } else { 0.10 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(banner_msg),
                    )
                    .child(
                        self.button_with_icon_id(
                            "journal-return-btn",
                            self.tr("返回并恢复", "Return & Restore"),
                            IconName::ChevronLeft,
                            Action::ReturnFromJournalEntry,
                            cx,
                        )
                        .primary()
                        .debug_selector(|| "journal-return-btn".into()),
                    ),
            );
        }

        // In-place per-item 5-second deferred-delete Undo banners (each entry has an independent deadline)
        if !self.store.state.journal_locked && !self.pending_journal_deletes.is_empty() {
            let now = self.app_now();
            let mut undo_stack = v_flex()
                .id("journal-undo-bar")
                .debug_selector(|| "journal-undo-bar".into())
                .w_full()
                .gap_2();
            for (idx, item) in self.pending_journal_deletes.iter().enumerate() {
                let count = item.entry_ids.len();
                let token = item.token.clone();
                let token_for_undo = token.clone();
                let token_for_retry = token.clone();
                let token_sel = token.clone();
                let is_failed = item.commit_error.is_some();
                let undo_msg = if is_failed {
                    if en {
                        if !item.is_clear_batch && count == 1 {
                            "Could not save deletion · Retry or undo to keep this entry".into()
                        } else {
                            format!("Could not save deletion of {count} entries · Retry or undo")
                        }
                    } else if !item.is_clear_batch && count == 1 {
                        "删除未能保存 · 可重试或撤销以保留这篇手账".into()
                    } else {
                        format!("清空 {count} 篇手账未能保存 · 可重试或撤销")
                    }
                } else {
                    let secs_left = pending_delete_visible_secs(item.deadline, now).unwrap_or(1);
                    if en {
                        if !item.is_clear_batch && count == 1 {
                            format!("Entry deleted · Undo available for {secs_left}s")
                        } else {
                            format!("{count} entries cleared · Undo available for {secs_left}s")
                        }
                    } else if !item.is_clear_batch && count == 1 {
                        format!("已删除这篇手账 · {secs_left} 秒内可撤销")
                    } else {
                        format!("已清空 {count} 篇手账 · {secs_left} 秒内可撤销")
                    }
                };
                let primary_undo_selector = if idx == 0 {
                    "journal-undo-delete".to_owned()
                } else {
                    format!("journal-undo-delete-{token}")
                };
                let mut actions_box = h_flex().gap_2().items_center();
                if is_failed {
                    let retry_sel = format!("journal-retry-delete-{token}");
                    actions_box = actions_box.child(
                        self.journal_inline_button(
                            format!("journal-retry-delete-{token}"),
                            retry_sel,
                            self.tr("重试删除", "Retry Delete"),
                            Some(IconName::Trash),
                            move |this, _, _, cx| {
                                match this.retry_failed_journal_delete(&token_for_retry) {
                                    Ok(true) => {
                                        this.set_notice(
                                            this.tr("已完成手账删除。", "Deleted journal entry."),
                                        );
                                    }
                                    Ok(false) => {}
                                    Err(err) => this.set_error(err.to_string()),
                                }
                                cx.notify();
                            },
                            cx,
                        )
                        .danger(),
                    );
                }
                let undo_btn_wrap_sel = format!("journal-undo-btn-{token}");
                actions_box = actions_box.child(
                    div()
                        .debug_selector(move || undo_btn_wrap_sel.clone())
                        .child(
                            self.journal_inline_button(
                                format!("journal-undo-delete-{token}"),
                                primary_undo_selector,
                                self.tr("撤销", "Undo"),
                                Some(IconName::RefreshCw),
                                move |this, _, _, cx| {
                                    match this.undo_pending_journal_delete(&token_for_undo) {
                                        Ok(true) => {
                                            this.set_notice(this.tr(
                                                "已恢复刚才删除的手账。",
                                                "Restored deleted journal entry.",
                                            ));
                                        }
                                        Ok(false) => {}
                                        Err(err) => this.set_error(err.to_string()),
                                    }
                                    cx.notify();
                                },
                                cx,
                            )
                            .primary(),
                        ),
                );
                undo_stack = undo_stack.child(
                    h_flex()
                        .id(SharedString::from(format!("journal-undo-item-{token}")))
                        .debug_selector(move || format!("journal-undo-item-{token_sel}"))
                        .w_full()
                        .px_4()
                        .py_2p5()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .rounded_lg()
                        .bg(rgb(hex(&t.paper)))
                        .border_1()
                        .border_color(rgb(hex(&t.accent)).opacity(0.45))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(undo_msg),
                        )
                        .child(actions_box),
                );
            }
            timeline_pane = timeline_pane.child(undo_stack);
        }

        if !self.has_visible_journal_entries() {
            timeline_pane = timeline_pane.child(
                v_flex()
                    .id("journal-empty-state")
                    .debug_selector(|| "journal-empty-state".into())
                    .w_full()
                    .py_12()
                    .px_6()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        Icon::new(IconName::NotebookPen)
                            .size(px(22.))
                            .text_color(rgb(hex(&t.muted))),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("这里还很安静。", "Still quiet here.")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "在左侧写下随笔，或在书页中存下句子与完读纸签，都会沉淀在这里。",
                                "Notes you write, book passages, and closing slips will gather quietly here.",
                            )),
                    ),
            );
        } else if filtered.is_empty() {
            timeline_pane = timeline_pane.child(
                v_flex()
                    .id("journal-filter-empty")
                    .debug_selector(|| "journal-filter-empty".into())
                    .w_full()
                    .py_10()
                    .px_5()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(
                                self.tr("没有符合当前筛选的记录", "No entries match this filter"),
                            ),
                    )
                    .child(self.journal_inline_button(
                        "journal-filter-reset",
                        "journal-filter-reset",
                        self.tr("重置筛选", "Reset Filter"),
                        Some(IconName::RefreshCw),
                        |this, _, window, cx| {
                            this.journal_filter = JournalFilter::All;
                            this.journal_search
                                .update(cx, |s, cx| s.set_value("", window, cx));
                            cx.notify();
                        },
                        cx,
                    )),
            );
        } else {
            for (entry_idx, entry) in filtered.into_iter().enumerate() {
                let expanded_key = format!("__journal_entry_expanded:{}", entry.id);
                let is_expanded = self.spoilers.contains(&expanded_key);
                let localized_mood = entry
                    .mood
                    .as_deref()
                    .filter(|m| !m.trim().is_empty())
                    .map(|m| i18n::mood_name(self.locale(), m));
                let real_reply = real_entry_reply(entry);

                let (quote_text, quote_attribution, body_el) = if entry.kind == "ticket" {
                    let (book_title, book_author) = clean_ticket_display_title(entry, en);
                    let chosen_line = entry
                        .echo
                        .quotes
                        .first()
                        .map(|q| q.text.trim().to_owned())
                        .filter(|s| !s.is_empty());
                    let mut ticket_body = v_flex().gap_2p5().child(
                        h_flex()
                            .gap_2()
                            .items_baseline()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.editorial_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(book_title.clone()),
                            )
                            .when_some(book_author.clone(), |el, author| {
                                el.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(author),
                                )
                            }),
                    );
                    if let Some(line) = &chosen_line {
                        ticket_body = ticket_body.child(
                            div()
                                .pl_3()
                                .border_l_2()
                                .border_color(rgb(hex(&t.accent)))
                                .text_size(px(TEXT_BODY))
                                .font_family(self.editorial_font())
                                .line_height(relative(1.65))
                                .text_color(rgb(hex(&t.text)))
                                .child(if en {
                                    format!("“{line}”")
                                } else {
                                    format!("「{line}」")
                                }),
                        );
                    }
                    if let Some(letter) = real_reply {
                        ticket_body = ticket_body.child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .line_height(relative(1.7))
                                .text_color(rgb(hex(&t.text)).opacity(0.90))
                                .child(letter.to_owned()),
                        );
                    }
                    let card_text = chosen_line.unwrap_or_else(|| book_title.clone());
                    let attr = match book_author {
                        Some(a) => format!("{book_title} · {a}"),
                        None => book_title,
                    };
                    (card_text, attr, ticket_body.into_any_element())
                } else if entry.kind == "selection" {
                    let book_name = entry.location.as_ref().and_then(|loc| {
                        self.store
                            .state
                            .books
                            .iter()
                            .find(|b| b.id == loc.book_id)
                            .map(|b| b.title.clone())
                    });
                    let mut sel_body = v_flex().gap_2p5().child(
                        div()
                            .pl_3()
                            .border_l_2()
                            .border_color(rgb(hex(&t.accent)))
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.68))
                            .text_color(rgb(hex(&t.text)))
                            .child(entry.input.clone()),
                    );
                    if let Some(reply) = real_reply {
                        sel_body = sel_body.child(
                            div()
                                .pt_1()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .line_height(relative(1.68))
                                .text_color(rgb(hex(&t.muted)))
                                .child(reply.to_owned()),
                        );
                    }
                    let attr = match book_name {
                        Some(title) if !en => {
                            format!("《{title}》 · {}", display_time(&entry.created_at))
                        }
                        Some(title) => format!("{title} · {}", display_time(&entry.created_at)),
                        None => format!(
                            "{} · {}",
                            self.tr("句子", "Excerpt"),
                            display_time(&entry.created_at)
                        ),
                    };
                    (entry.input.clone(), attr, sel_body.into_any_element())
                } else {
                    let note_text = if entry.input.trim().is_empty() {
                        localized_mood
                            .map(|m| m.to_owned())
                            .unwrap_or_else(|| self.tr("随笔", "Note").to_owned())
                    } else {
                        entry.input.clone()
                    };
                    let mut mood_body = v_flex().gap_2p5().child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.72))
                            .text_color(rgb(hex(&t.text)))
                            .child(note_text.clone()),
                    );
                    if let Some(reply) = real_reply {
                        mood_body = mood_body.child(
                            div()
                                .pl_3()
                                .border_l_2()
                                .border_color(self.border_subtle())
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .line_height(relative(1.65))
                                .text_color(rgb(hex(&t.muted)))
                                .child(reply.to_owned()),
                        );
                    }
                    let attr = format!(
                        "{} · {}",
                        localized_mood.unwrap_or_else(|| self.tr("随笔", "Note")),
                        display_time(&entry.created_at)
                    );
                    (note_text, attr, mood_body.into_any_element())
                };

                let kind_label = if entry.kind == "ticket" {
                    self.tr("完读纸签", "Closing Slip").to_owned()
                } else if entry.kind == "selection" {
                    entry
                        .location
                        .as_ref()
                        .and_then(|loc| {
                            self.store
                                .state
                                .books
                                .iter()
                                .find(|b| b.id == loc.book_id)
                                .map(|b| {
                                    if en {
                                        b.title.clone()
                                    } else {
                                        format!("《{}》", b.title)
                                    }
                                })
                        })
                        .unwrap_or_else(|| self.tr("句子", "Quote").to_owned())
                } else if let Some(mood) = localized_mood {
                    format!("{} · {mood}", self.tr("随笔", "Note"))
                } else {
                    self.tr("随笔", "Note").to_owned()
                };

                // QuoteCardDraft NEVER includes demo templates and inherits active reading space by default
                let card_draft = QuoteCardDraft::from_active_theme(
                    t,
                    quote_text,
                    quote_attribution,
                    real_reply.map(str::to_owned),
                    en,
                );

                let entry_id_for_toggle = entry.id.clone();
                let meta_row = h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(display_time(&entry.created_at)),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(if entry.kind == "mood" && entry.mood.is_some() {
                                        rgb(mood_badge_text_color(entry.mood.as_deref(), is_dark))
                                    } else {
                                        rgb(hex(&t.accent))
                                    })
                                    .child(kind_label),
                            )
                            .when(entry.favorite, |el| {
                                el.child(
                                    Icon::new(IconName::Heart)
                                        .size(px(12.))
                                        .text_color(rgb(hex(&t.accent))),
                                )
                            }),
                    )
                    .child(self.journal_inline_button(
                        format!("journal-entry-toggle-{}", entry.id),
                        format!("journal-entry-toggle-{entry_idx}"),
                        if is_expanded {
                            self.tr("收起", "Less")
                        } else {
                            self.tr("操作", "Actions")
                        },
                        Some(if is_expanded {
                            IconName::X
                        } else {
                            IconName::Ellipsis
                        }),
                        move |this, _, _, cx| {
                            let key = format!("__journal_entry_expanded:{entry_id_for_toggle}");
                            if !this.spoilers.remove(&key) {
                                this.spoilers.insert(key);
                            }
                            cx.notify();
                        },
                        cx,
                    ));

                let is_focused_jump =
                    self.focused_journal_entry_id.as_deref() == Some(entry.id.as_str());
                let mut entry_card = v_flex()
                    .id(SharedString::from(format!("journal-entry-{}", entry.id)))
                    .debug_selector({
                        let eid = entry.id.clone();
                        let focused = is_focused_jump;
                        move || {
                            if focused {
                                "journal-entry-focused".to_owned()
                            } else {
                                format!("journal-entry-{eid}")
                            }
                        }
                    })
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .when(is_focused_jump, |card| {
                        card.border_2().border_color(rgb(hex(&t.accent)))
                    })
                    .when(!is_focused_jump, |card| {
                        card.border_1().border_color(self.border_subtle())
                    })
                    .child(body_el);

                if is_expanded {
                    let mut actions_row = h_flex().gap_1p5().flex_wrap().items_center().pt_1();
                    actions_row = actions_row.child(self.button_with_icon_id(
                        format!("journal-entry-fav-{}", entry.id),
                        if entry.favorite {
                            self.tr("已收藏", "Starred")
                        } else {
                            self.tr("收藏", "Star")
                        },
                        IconName::Heart,
                        Action::Favorite(entry.id.clone()),
                        cx,
                    ));
                    if entry.kind == "mood" && !entry.input.trim().is_empty() {
                        let this_pending = self
                            .journal_entry_ai_pending
                            .as_ref()
                            .is_some_and(|p| p.entry_id == entry.id);
                        let this_has_error = self
                            .journal_entry_ai_error
                            .as_ref()
                            .is_some_and(|(eid, _)| eid == &entry.id);
                        if this_pending {
                            actions_row = actions_row
                                .child(
                                    self.button_with_icon_id(
                                        format!("journal-entry-ask-ai-{}", entry.id),
                                        self.tr("正在回应…", "Listening…"),
                                        IconName::WandSparkles,
                                        Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                        cx,
                                    )
                                    .disabled(true),
                                )
                                .child(
                                    self.button_with_id(
                                        format!("journal-entry-cancel-ai-{}", entry.id),
                                        self.tr("停止等待", "Stop"),
                                        Action::CancelJournalEntryAiReply,
                                        cx,
                                    )
                                    .debug_selector(|| "journal-entry-cancel-ai".into()),
                                );
                        } else {
                            actions_row = actions_row.child(
                                self.button_with_icon_id(
                                    format!("journal-entry-ask-ai-{}", entry.id),
                                    if this_has_error {
                                        self.tr("重试心情回复", "Retry AI Reply")
                                    } else {
                                        self.tr("请求心情回复", "Ask AI Reply")
                                    },
                                    IconName::WandSparkles,
                                    Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                    cx,
                                )
                                .disabled(self.journal_entry_ai_pending.is_some())
                                .debug_selector(move || {
                                    format!("journal-entry-ask-ai-{entry_idx}")
                                }),
                            );
                        }
                    }
                    if let Some(loc) = &entry.location
                        && glow_core::model::valid_cfi(&loc.cfi)
                        && self.store.state.books.iter().any(|b| b.id == loc.book_id)
                    {
                        let loc = loc.clone();
                        let ret_id = format!("return-{}", entry.id);
                        #[cfg(all(test, feature = "ui-test"))]
                        self.record_rendered_button_id(&ret_id);
                        actions_row = actions_row.child(
                            Button::new(SharedString::from(ret_id))
                                .ghost()
                                .icon(IconName::BookOpen)
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .text_color(rgb(hex(&t.accent)))
                                .label(self.tr("回到书中", "Return to Book"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if this.store.state.journal_locked {
                                        this.set_error(this.tr(
                                            "手账私密锁已开启，请先解锁手账后再跳转。",
                                            "Journal Privacy Lock is active. Unlock your journal first.",
                                        ));
                                        cx.notify();
                                        return;
                                    }
                                    if let Some(book) = this
                                        .store
                                        .state
                                        .books
                                        .iter_mut()
                                        .find(|b| b.id == loc.book_id)
                                    {
                                        book.location = Some(loc.clone());
                                    }
                                    this.act(Action::Open(loc.book_id.clone()), window, cx);
                                })),
                        );
                    }
                    if entry.kind == "ticket" {
                        actions_row = actions_row.child(self.button_with_icon_id(
                            format!("journal-entry-ticket-{}", entry.id),
                            self.tr("保存票根 PNG", "Save Ticket PNG"),
                            IconName::ImageDown,
                            Action::SaveJournalTicketPng(entry.id.clone()),
                            cx,
                        ));
                    }
                    actions_row = actions_row
                        .child(self.button_with_icon_id(
                            format!("journal-entry-quote-{}", entry.id),
                            self.tr("生成书摘卡", "Quote Card"),
                            IconName::ImageDown,
                            Action::OpenQuoteCard(Box::new(card_draft)),
                            cx,
                        ))
                        .child(self.button_with_icon_id(
                            format!("journal-entry-del-{}", entry.id),
                            self.tr("删除", "Delete"),
                            IconName::Trash,
                            Action::DeleteEntry(entry.id.clone()),
                            cx,
                        ));
                    entry_card = entry_card.child(meta_row).child(actions_row);
                    if let Some(preview) = self
                        .journal_entry_ai_preview
                        .as_ref()
                        .filter(|p| p.entry_id == entry.id)
                    {
                        let mood_display = if preview.entry_mood.trim().is_empty() {
                            self.tr("未选心情（空）", "No mood selected (empty)")
                                .to_owned()
                        } else {
                            i18n::mood_name(self.locale(), &preview.entry_mood).to_owned()
                        };
                        let preview_snippet: String =
                            preview.entry_input.chars().take(120).collect();
                        entry_card = entry_card.child(
                            v_flex()
                                .id(SharedString::from(format!(
                                    "journal-entry-ai-preview-{}",
                                    entry.id
                                )))
                                .debug_selector(|| "journal-entry-ai-scope-preview".into())
                                .p_3()
                                .gap_2()
                                .rounded_lg()
                                .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.56 } else { 0.62 }))
                                .border_1()
                                .border_color(rgb(hex(&t.accent)).opacity(0.45))
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(self.tr(
                                            "确认仅发送此条手账（不夹带其他记录、书籍或草稿）",
                                            "Confirm sending only this entry (no other notes, books, or drafts)",
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(if en {
                                            format!("Mood: {mood_display} · Text: “{preview_snippet}”")
                                        } else {
                                            format!("心情：{mood_display} · 正文：「{preview_snippet}」")
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            self.button_with_icon_id(
                                                format!("journal-entry-confirm-ai-{}", entry.id),
                                                self.tr("确认发送此条", "Confirm & Send"),
                                                IconName::WandSparkles,
                                                Action::ConfirmJournalEntryAiReply(
                                                    entry.id.clone(),
                                                ),
                                                cx,
                                            )
                                            .primary()
                                            .debug_selector(|| "journal-entry-confirm-ai".into()),
                                        )
                                        .child(
                                            self.button_with_id(
                                                format!("journal-entry-cancel-preview-{}", entry.id),
                                                self.tr("取消", "Cancel"),
                                                Action::CloseJournalEntryAiPreview,
                                                cx,
                                            )
                                            .debug_selector(|| "journal-entry-cancel-preview".into()),
                                        ),
                                ),
                        );
                    }
                    if let Some((_, err_msg)) = self
                        .journal_entry_ai_error
                        .as_ref()
                        .filter(|(eid, _)| eid == &entry.id)
                    {
                        entry_card = entry_card.child(
                            h_flex()
                                .id(SharedString::from(format!(
                                    "journal-entry-ai-err-{}",
                                    entry.id
                                )))
                                .debug_selector(|| "journal-entry-ai-error".into())
                                .p_2p5()
                                .gap_2()
                                .justify_between()
                                .items_center()
                                .rounded_lg()
                                .bg(rgb(self.danger_hex()).opacity(0.10))
                                .border_1()
                                .border_color(rgb(self.danger_hex()).opacity(0.42))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(err_msg.clone()),
                                )
                                .child(
                                    self.button_with_icon_id(
                                        format!("journal-entry-retry-ai-{}", entry.id),
                                        self.tr("重试", "Retry"),
                                        IconName::RefreshCw,
                                        Action::OpenJournalEntryAiPreview(entry.id.clone()),
                                        cx,
                                    )
                                    .debug_selector(|| "journal-entry-retry-ai".into()),
                                ),
                        );
                    }
                } else {
                    entry_card = entry_card.child(meta_row);
                }

                timeline_pane = timeline_pane.child(entry_card);
            }
        }

        // Responsive 4:6 two-column layout on wide screens, auto-stacks to single column on narrow screens
        let two_column_body = h_flex()
            .w_full()
            .flex_wrap()
            .gap_6()
            .items_start()
            .child(writer_pane)
            .child(timeline_pane);

        let mut content = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_5()
            .child(header);

        if let Some(breathing) = self.render_journal_breathing_drawer(cx) {
            content = content.child(breathing);
        } else if calendar_open {
            content = content.child(self.render_journal_calendar_drawer(cx));
        } else if postcard_open {
            content = content.child(self.render_journal_postcard_drawer(cx));
        }
        if more_open {
            content = content.child(self.render_journal_more_menu(cx));
        }
        content = content.child(two_column_body);

        v_flex()
            .id("journal-scroll")
            .track_scroll(&self.mood_scroll)
            .overflow_y_scroll()
            .size_full()
            .px_7()
            .py_6()
            .child(content)
            .into_any_element()
    }
}
