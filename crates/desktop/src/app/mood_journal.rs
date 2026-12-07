use super::*;

impl ReadingApp {
    pub(super) fn journal(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let snap = self.motion_snapshot();
        let fav_count = self
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.favorite)
            .count();
        let locked = self.store.state.journal_locked;
        let query = if locked {
            String::new()
        } else {
            self.journal_search.read(cx).value().trim().to_lowercase()
        };
        let filtered: Vec<&JournalEntry> = self
            .store
            .state
            .journal
            .iter()
            .filter(|entry| {
                if locked {
                    return true;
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
                entry.input.to_lowercase().contains(&query)
                    || entry.echo.reply.to_lowercase().contains(&query)
                    || entry
                        .mood
                        .as_deref()
                        .is_some_and(|m| m.to_lowercase().contains(&query))
            })
            .collect();

        // Mood Spectrum Bar: last 14 entries rendered purely as soft color temperature dots
        let mut spectrum_dots = h_flex().gap_1p5().items_center();
        for entry in self.store.state.journal.iter().take(14).rev() {
            let dot_hex = mood_spectrum_color(entry.mood.as_deref());
            spectrum_dots = spectrum_dots.child(
                div()
                    .w(px(12.))
                    .h(px(7.))
                    .rounded_full()
                    .bg(rgb(dot_hex).opacity(0.88)),
            );
        }

        let en = self.locale().is_english();
        let filter_bar = self.render_segmented_control(
            "journal-filter",
            vec![
                ("all", self.tr("全部", "All"), JournalFilter::All),
                ("fav", self.tr("已收藏", "Starred"), JournalFilter::Favorite),
                ("mood", self.tr("心情", "Mood"), JournalFilter::Mood),
                (
                    "echo",
                    self.tr("阅读回响", "Echoes"),
                    JournalFilter::Selection,
                ),
                (
                    "ticket",
                    self.tr("完读票根", "Tickets"),
                    JournalFilter::Ticket,
                ),
            ],
            &self.journal_filter,
            Action::JournalFilter,
            cx,
        );

        // Anti-anxiety Monthly Glow Calendar (zero streaks, zero penalties)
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
                0.92
            } else if mins >= 15 {
                0.62
            } else if mins > 0 {
                0.34
            } else {
                0.08
            };
            day_cells = day_cells.child(
                div()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(if mins > 0 {
                        rgb(hex(&t.accent)).opacity(opacity)
                    } else {
                        rgb(hex(&t.text)).opacity(0.06)
                    })
                    .border_1()
                    .border_color(if mins > 0 {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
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
                        rgb(hex(&t.muted)).opacity(0.65)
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
        let calendar_card = v_flex()
            .id("monthly-glow-calendar")
            .p_4()
            .gap_3()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.display_font())
                                    .child(if en {
                                        format!("{year}-{month:02} · Glow Calendar")
                                    } else {
                                        format!("{year} 年 {month} 月 · 微光日历")
                                    }),
                            )
                            .child(
                                div()
                                    .px_2p5()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.14))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if en {
                                        format!(
                                            "{} glowing days · {} min · {} finished",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    } else {
                                        format!(
                                            "{} 个有微光的日子 · 共 {} 分钟 · 已完读 {} 本",
                                            monthly.active_days,
                                            monthly.total_minutes,
                                            finished_books_count
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "无连续打卡压力 · 留白的日子同样美好",
                                "Zero streak pressure · Quiet days belong here too",
                            )),
                    ),
            )
            .child(day_cells);

        // Unified Mood & Journal composer (merges former standalone Mood axis + 4-7-8 Breathing Room)
        let breathing_card = if let Some(started) = self.breathing_started {
            let elapsed = started.elapsed().as_secs_f32();
            let bp = prism::breathing_phase_for(elapsed, en);
            let session_left = (60.0 - elapsed).max(0.0).ceil() as u32;
            let session_ratio = (elapsed / 60.0).clamp(0.0, 1.0);
            Some(
                v_flex()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .relative()
                    .w_full()
                    .p_5()
                    .gap_3()
                    .rounded_2xl()
                    .overflow_hidden()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.92 } else { 0.94 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .shadow_md()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(prism::prism_beam_horizontal(snap.clone(), 2.0, 2.6, false)),
                    )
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
                                    .child(self.tr(
                                        "4-7-8 呼吸引导 · 进行中",
                                        "4-7-8 Breathing · In progress",
                                    )),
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
                            .child(prism::breathing_orb_canvas(snap.clone(), elapsed))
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
            let (hud_hex, _) = self.theme_hud_palette();
            let hud_bg = rgb(hud_hex).opacity(0.72);
            Some(
                div()
                    .id("journal-breathing-card")
                    .debug_selector(|| "journal-breathing-card".into())
                    .relative()
                    .w_full()
                    .h(px(156.))
                    .rounded_2xl()
                    .overflow_hidden()
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_sm()
                    .child(
                        img(self.scene_asset())
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(prism::prism_beam_horizontal(snap, 1.5, 2.6, false)),
                    )
                    .child(
                        h_flex()
                            .absolute()
                            .left_4()
                            .right_4()
                            .bottom_4()
                            .p_3p5()
                            .justify_between()
                            .items_center()
                            .gap_3()
                            .rounded_xl()
                            .bg(hud_bg)
                            .border_1()
                            .border_color(rgb(0xffffff).opacity(0.18))
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .text_color(rgb(0xfffdf7))
                                            .child(self.tr("先不急着变好。", "No rush to feel better.")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(0xd8e4dd))
                                            .child(self.tr(
                                                "在这里坐一会儿，跟着 4-7-8 节拍放慢呼吸。",
                                                "Sit here for a quiet minute with the 4-7-8 breathing cadence.",
                                            )),
                                    ),
                            )
                            .child(
                                self.button_with_icon_id(
                                    "journal-breathing-card-start",
                                    self.tr("开始 1 分钟呼吸", "Start 1-Min Breathe"),
                                    IconName::Wind,
                                    Action::ToggleBreathing,
                                    cx,
                                )
                                .primary(),
                            ),
                    )
                    .into_any_element(),
            )
        } else {
            None
        };

        let mut quick_moods = h_flex().gap_1p5().flex_wrap().items_center();
        for m in echo::MOODS {
            quick_moods = quick_moods.child(self.mood_button(m, self.mood == *m, cx));
        }
        let input_count = self.mood_input.read(cx).value().trim().chars().count();
        let retry_pending = self.mood_unsaved.as_ref().is_some_and(|pending| {
            pending.input == self.mood_input.read(cx).value().trim() && pending.mood == self.mood
        });
        let inline_composer = div()
            .relative()
            .pt(if self.store.state.show_companions {
                px(18.)
            } else {
                px(0.)
            })
            .child(
                v_flex()
                    .p_4()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.92 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2p5()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(self.tr(
                                                "随手记下此刻心绪",
                                                "Capture a Quiet Thought",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if en {
                                                format!("{input_count} / 1000 chars")
                                            } else {
                                                format!("{input_count} / 1000 字")
                                            }),
                                    ),
                            )
                            .child(quick_moods),
                    )
                    .child(
                        Textarea::new(&self.mood_input)
                            .aria_label(self.tr("心情文字", "Mood entry"))
                            .w_full(),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .child(
                                        self.button_with_icon(
                                            if self.mood_rx.is_some() {
                                                self.tr("正在读你的文字…", "Listening to your words…")
                                            } else if retry_pending {
                                                self.tr("重试保存回答", "Retry Saving Reply")
                                            } else {
                                                self.tr("记入手账并收下微光", "Save & Receive Glow")
                                            },
                                            IconName::MessageCircleHeart,
                                            Action::SubmitMood,
                                            cx,
                                        )
                                        .primary()
                                        .disabled(self.mood_rx.is_some()),
                                    )
                                    .when(self.mood_rx.is_some(), |el| {
                                        el.child(self.button(
                                            self.tr("停止等待", "Stop Waiting"),
                                            Action::CancelMood,
                                            cx,
                                        ))
                                    })
                                    .child(
                                        self.button_with_icon_id(
                                            "journal-composer-breathing",
                                            if self.breathing_started.is_some() {
                                                self.tr("结束呼吸", "End Breathing")
                                            } else {
                                                self.tr("4-7-8 呼吸室", "4-7-8 Breathing")
                                            },
                                            IconName::Wind,
                                            Action::ToggleBreathing,
                                            cx,
                                        )
                                        .toggled(self.breathing_visible()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "仅发送本次文字与心情给已配置模型（支持本地 Ollama 离线）；绝不上传书库与过往日记",
                                        "Sends only this note to your configured LLM (supports offline Ollama); never uploads your library",
                                    )),
                            ),
                    ),
            )
            .when(self.store.state.show_companions, |el| {
                el.child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .right(px(20.))
                        .child(self.pet_dock("mood-pet", cx)),
                )
            });

        let inline_mood_reply =
            (!locked)
                .then_some(self.mood_reply.as_ref())
                .flatten()
                .map(|(input, echo)| {
                    v_flex()
                        .id("journal-mood-reply")
                        .p_5()
                        .gap_4()
                        .rounded_2xl()
                        .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.88 } else { 0.92 }))
                        .border_1()
                        .border_color(self.border_subtle())
                        .shadow_sm()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(self.tr("给你的回响", "Reflection for you")),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr(
                                            "已自动存入本地私人日记",
                                            "Saved automatically to local journal",
                                        )),
                                ),
                        )
                        .child(self.echo_card(echo, input, false, cx))
                        .into_any_element()
                });

        let rediscovery_postcard = (!locked).then(|| self.daily_rediscovery()).flatten().map(
            |(quote, source, target, total)| {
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
                    actions = actions.child(self.button_with_icon(
                        self.tr("换一封", "Another"),
                        IconName::RefreshCw,
                        Action::NextRediscovery,
                        cx,
                    ));
                }
                h_flex()
                    .id("journal-rediscovery-postcard")
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_4()
                    .p_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.88 } else { 0.94 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.32))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(240.))
                            .gap_1p5()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(IconName::Feather)
                                            .size(px(12.5))
                                            .text_color(rgb(hex(&t.accent))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(if en {
                                                format!("Postcard from Your Past Self ({source})")
                                            } else {
                                                format!("跨时空重逢 · 过去寄来的明信片（{source}）")
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_family(self.display_font())
                                    .line_height(relative(1.6))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(format!("「{quote}」")),
                            ),
                    )
                    .child(actions)
            },
        );

        let mut content = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_5()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_4()
                    .child(self.heading(
                        self.tr("", ""),
                        self.tr("那些被文字接住的时刻", "Moments Held by Words"),
                        self.tr(
                            "情绪随笔、4-7-8 呼吸、书摘与完读票根全部沉淀于此，仅保存在这台电脑。",
                            "Mood thoughts, 4-7-8 breathing, quotes, and completion tickets live here privately on this device.",
                        ),
                    ))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.paper)).opacity(0.84))
                                    .border_1()
                                    .border_color(self.border_subtle())
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if en {
                                        format!(
                                            "{} entries  ·  {} starred",
                                            self.store.state.journal.len(),
                                            fav_count
                                        )
                                    } else {
                                        format!(
                                            "共 {} 篇  ·  收藏 {} 篇",
                                            self.store.state.journal.len(),
                                            fav_count
                                        )
                                    }),
                            )
                            .child(
                                self.button_with_icon_id(
                                    "journal-header-breathing",
                                    if self.breathing_started.is_some() {
                                        self.tr("结束呼吸", "End Breathing")
                                    } else {
                                        self.tr("4-7-8 呼吸室", "4-7-8 Breathing")
                                    },
                                    IconName::Wind,
                                    Action::ToggleBreathing,
                                    cx,
                                )
                                .toggled(self.breathing_visible()),
                            )
                            .child(
                                self.button_with_icon_id(
                                    "journal-header-lock",
                                    if locked {
                                        self.tr("解锁手账", "Unlock")
                                    } else {
                                        self.tr("私密遮罩", "Privacy Lock")
                                    },
                                    IconName::Focus,
                                    Action::ToggleJournalLock,
                                    cx,
                                )
                                .toggled(locked),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("导出 Markdown", "Export MD"),
                                    IconName::Download,
                                    Action::ExportJournalMarkdown,
                                    cx,
                                )
                                .disabled(locked),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("Obsidian 笔记库", "Obsidian Vault"),
                                    IconName::ArrowUpRight,
                                    Action::ExportObsidianVault,
                                    cx,
                                )
                                .disabled(locked),
                            )
                            .child(self.button_with_icon(
                                self.tr("Notion 书单 CSV", "Notion CSV"),
                                IconName::FileText,
                                Action::ExportNotionCsv,
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("清空日记", "Clear"),
                                IconName::X,
                                Action::ClearJournal,
                                cx,
                            )),
                    ),
            )
            .when_some(breathing_card, |this, card| this.child(card))
            .child(calendar_card)
            .when_some(rediscovery_postcard, |this, card| this.child(card))
            .child(inline_composer)
            .when_some(inline_mood_reply, |this, card| this.child(card));
        if !self.store.state.journal.is_empty() {
            if locked {
                content = content.child(
                    h_flex()
                        .id("journal-locked-veil-bar")
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .px_4()
                        .py_3()
                        .rounded_2xl()
                        .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.90 }))
                        .border_1()
                        .border_color(rgb(hex(&t.accent)).opacity(0.32))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "私密遮罩已开启：搜索、筛选、导出与书摘卡已暂停，保护手账内容不被窥探。",
                                    "Privacy Lock is active: search, filters, exports, and quote cards are paused.",
                                )),
                        )
                        .child(
                            self.button_with_icon_id(
                                "journal-overlay-unlock",
                                self.tr("解锁手账", "Unlock"),
                                IconName::Focus,
                                Action::ToggleJournalLock,
                                cx,
                            )
                            .primary(),
                        ),
                );
            } else {
                content = content.child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .px_4()
                        .py_3()
                        .rounded_2xl()
                        .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.86 } else { 0.90 }))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .flex_wrap()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(self.tr("近期情绪光谱", "Recent Mood Spectrum")),
                                )
                                .child(spectrum_dots),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .flex_wrap()
                                .child(filter_bar)
                                .child(
                                    div()
                                        .w(px(220.))
                                        .child(Input::new(&self.journal_search).w_full()),
                                ),
                        ),
                );
            }
        }
        if self.store.state.journal.is_empty() {
            content = content.child(
                v_flex()
                    .w_full()
                    .py_12()
                    .items_center()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.76))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .size(px(58.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::NotebookPen)
                                    .size(px(24.))
                                    .text_color(rgb(hex(&t.accent))),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .child(self.tr("这里还很安静。", "Still quiet here.")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "下一次回响或完读票根，会替你记住那个时刻。",
                                "Your next echo or completion ticket will keep a gentle mark here.",
                            )),
                    ),
            );
        } else if filtered.is_empty() {
            content = content.child(
                v_flex()
                    .w_full()
                    .py_10()
                    .items_center()
                    .gap_2()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.76))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .child(self.tr(
                                "没有符合当前筛选条件的手账记录",
                                "No journal entries match the current filter",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "试试切换筛选标签或清空关键词。",
                                "Try switching filter tabs or clearing the search query.",
                            )),
                    ),
            );
        }
        for entry in filtered {
            let localized_mood = entry
                .mood
                .as_deref()
                .map(|m| i18n::mood_name(self.locale(), m));
            let display_input = if entry.input.trim().is_empty() {
                localized_mood
                    .map(|mood| {
                        if en {
                            format!("Mood: {mood}")
                        } else {
                            format!("此刻的心情：{mood}")
                        }
                    })
                    .unwrap_or_else(|| self.tr("此刻的心情", "Current Mood").into())
            } else {
                entry.input.clone()
            };
            let card_draft = QuoteCardDraft {
                text: display_input.clone(),
                attribution: format!(
                    "{} · {}",
                    localized_mood.unwrap_or_else(|| self.tr("阅读回响", "Reading Echo")),
                    display_time(&entry.created_at)
                ),
                note: Some(entry.echo.reply.clone()),
                style: QuoteCardStyle::from_theme_id(&t.id),
            };
            let badge_bg = mood_spectrum_color(entry.mood.as_deref());
            let badge_text = mood_badge_text_color(entry.mood.as_deref(), is_dark);
            let mut bar = h_flex()
                .gap_2()
                .pb_3()
                .border_b_1()
                .border_color(self.border_subtle())
                .items_center()
                .flex_wrap()
                .child(
                    h_flex()
                        .flex_1()
                        .gap_2p5()
                        .items_center()
                        .child(
                            div()
                                .px_2p5()
                                .py_0p5()
                                .rounded_full()
                                .bg(if locked {
                                    rgb(hex(&t.muted)).opacity(0.14)
                                } else {
                                    rgb(badge_bg).opacity(0.16)
                                })
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(if locked {
                                    rgb(hex(&t.muted))
                                } else {
                                    rgb(badge_text)
                                })
                                .child(if locked {
                                    self.tr("私密手账", "Private Entry").to_owned()
                                } else if entry.kind == "ticket" {
                                    self.tr("完读票根", "Completion Ticket").to_owned()
                                } else {
                                    localized_mood
                                        .unwrap_or_else(|| self.tr("阅读回响", "Reading Echo"))
                                        .to_owned()
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(display_time(&entry.created_at)),
                        ),
                );
            if !locked {
                if entry.kind == "ticket" {
                    bar = bar.child(self.button_with_icon_id(
                        format!("journal-entry-ticket-{}", entry.id),
                        self.tr("保存票根 PNG", "Save Ticket PNG"),
                        IconName::ImageDown,
                        Action::SaveJournalTicketPng(entry.id.clone()),
                        cx,
                    ));
                }
                bar = bar.child(self.button_with_icon_id(
                    format!("journal-entry-quote-{}", entry.id),
                    self.tr("生成书摘卡", "Quote Card"),
                    IconName::ImageDown,
                    Action::OpenQuoteCard(Box::new(card_draft)),
                    cx,
                ));
            }
            bar = bar
                .child(self.button_with_icon(
                    if entry.favorite {
                        self.tr("已收藏", "Starred")
                    } else {
                        self.tr("收藏", "Star")
                    },
                    IconName::Heart,
                    Action::Favorite(entry.id.clone()),
                    cx,
                ))
                .child(self.button_with_icon(
                    self.tr("删除", "Delete"),
                    IconName::X,
                    Action::DeleteEntry(entry.id.clone()),
                    cx,
                ));
            if let Some(loc) = &entry.location
                && self.store.state.books.iter().any(|b| b.id == loc.book_id)
            {
                let loc = loc.clone();
                bar = bar.child(
                    Button::new(SharedString::from(format!("return-{}", entry.id)))
                        .text()
                        .icon(IconName::BookOpen)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .label(self.tr("回到书中", "Return to Book"))
                        .on_click(cx.listener(move |this, _, window, cx| {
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
            let entry_body = if locked {
                div()
                    .p_5()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.68))
                    .border_1()
                    .border_color(self.border_subtle())
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "手账私密遮罩已开启 · 点击右上角「解锁手账」后阅读内容",
                        "Journal privacy lock is on · Click Unlock at top-right to read entries",
                    ))
                    .into_any_element()
            } else {
                self.echo_card(&entry.echo, &display_input, entry.kind == "selection", cx)
            };
            content = content.child(
                v_flex()
                    .id(SharedString::from(entry.id.clone()))
                    .p_5()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(self.border_subtle())
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
                    .shadow_sm()
                    .child(bar)
                    .child(entry_body),
            );
        }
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
