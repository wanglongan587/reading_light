use super::*;

impl ReadingApp {
    pub(super) fn shelf(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let cover_colors = self.theme_cover_palette();
        let query = self.shelf_search.read(cx).value().trim().to_lowercase();
        let filtered_books: Vec<(usize, &glow_core::Book)> = self
            .store
            .state
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                let status = b.effective_status();
                let status_ok = match self.shelf_filter {
                    ShelfFilter::All => true,
                    ShelfFilter::Finished => status == "finished",
                    ShelfFilter::Reading => status == "reading",
                    ShelfFilter::Unread => status == "want",
                    ShelfFilter::Paused => status == "paused",
                };
                if !status_ok {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                b.title.to_lowercase().contains(&query)
                    || b.author.to_lowercase().contains(&query)
                    || b.tags.iter().any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect();
        let mut books = h_flex().flex_wrap().gap_5().items_start();
        for (i, b) in filtered_books.iter().copied() {
            let colors = cover_colors;
            let status = b.effective_status();
            let status_text = i18n::book_status(self.locale(), status);
            let status_summary = if let Some(no) = b.completion_ticket_no {
                if self.locale().is_english() {
                    format!("Finished · #{no:03}")
                } else {
                    format!("已完读 · #{no:03}")
                }
            } else if status == "paused" {
                self.tr("已搁置", "Paused").to_owned()
            } else if let Some(progress) = b.progress {
                format!("{:.0}% · {status_text}", progress * 100.0)
            } else if let Some(chapter) = b.chapter.as_deref().filter(|c| !c.trim().is_empty()) {
                chapter.to_owned()
            } else {
                status_text.to_owned()
            };
            let cover = if let Some(name) = &b.cover {
                img(self.store.root.join("books").join(&b.id).join(name))
                    .w_full()
                    .h(px(214.))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            } else {
                v_flex()
                    .w_full()
                    .h(px(214.))
                    .p_4()
                    .pl_5()
                    .justify_center()
                    .bg(rgb(colors[i % 4]))
                    .text_color(rgb(0xfffaed))
                    .child(
                        v_flex()
                            .gap_2()
                            .py_3()
                            .border_t_1()
                            .border_b_1()
                            .border_color(rgb(0xffffff).opacity(0.18))
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.34))
                                    .child(b.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(0xe8dec8))
                                    .text_ellipsis()
                                    .child(b.author.clone()),
                            ),
                    )
                    .into_any_element()
            };
            let progress_val = b
                .progress
                .map(|p| p.clamp(0.0, 1.0))
                .unwrap_or(if b.location.is_some() { 0.06 } else { 0.0 });
            let open_book_id = b.id.clone();
            let menu_book_id = b.id.clone();
            let right_click_book_id = b.id.clone();
            let card =
                v_flex()
                    .relative()
                    .overflow_hidden()
                    .gap_2p5()
                    .w(px(214.))
                    .p_3()
                    .rounded_2xl()
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .shadow_xs()
                    .hover(|style| {
                        style
                            .border_color(rgb(hex(&t.accent)).opacity(0.58))
                            .shadow_md()
                    })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, window, cx| {
                            this.act(
                                Action::OpenBookMenu(right_click_book_id.clone()),
                                window,
                                cx,
                            );
                        }),
                    )
                    .child(
                        v_flex()
                            .id(SharedString::from(format!("book-open-{i}")))
                            .debug_selector(move || format!("book-open-{i}"))
                            .cursor_pointer()
                            .gap_2p5()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(Action::Open(open_book_id.clone()), window, cx);
                            }))
                            .child(
                                div()
                                    .relative()
                                    .rounded_xl()
                                    .overflow_hidden()
                                    .shadow_sm()
                                    .child(cover)
                                    // Hardcover spine crease
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(0.))
                                            .top(px(0.))
                                            .w(px(8.))
                                            .h_full()
                                            .bg(rgb(0x000000).opacity(0.22)),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(8.))
                                            .top(px(0.))
                                            .w(px(2.))
                                            .h_full()
                                            .bg(rgb(0xffffff).opacity(0.24)),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .px_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.ui_font())
                                            .line_height(relative(1.35))
                                            .text_color(rgb(hex(&t.text)))
                                            .text_ellipsis()
                                            .child(b.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .text_ellipsis()
                                            .child(b.author.clone()),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1p5()
                            .px_0p5()
                            .child(
                                div()
                                    .w_full()
                                    .h(px(3.))
                                    .rounded_full()
                                    .overflow_hidden()
                                    .bg(rgb(hex(&t.text)).opacity(0.10))
                                    .child(
                                        div()
                                            .w(relative(progress_val.max(
                                                if b.location.is_some() { 0.04 } else { 0.0 },
                                            )))
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(hex(&t.accent))),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .text_ellipsis()
                                            .child(status_summary),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("book-more-{i}")))
                                            .debug_selector(move || format!("book-more-{i}"))
                                            .cursor_pointer()
                                            .size(px(32.))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded_lg()
                                            .hover(|s| s.bg(self.hover_surface()))
                                            .active(|s| s.bg(self.active_surface()))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.act(
                                                    Action::OpenBookMenu(menu_book_id.clone()),
                                                    window,
                                                    cx,
                                                );
                                            }))
                                            .child(
                                                Icon::new(IconName::Ellipsis)
                                                    .size(px(15.))
                                                    .text_color(rgb(hex(&t.muted))),
                                            ),
                                    ),
                            ),
                    )
                    .when(!b.tags.is_empty(), |card_el| {
                        let mut tag_row = h_flex().gap_1().flex_wrap().px_0p5();
                        for tag in b.tags.iter().take(2) {
                            tag_row = tag_row.child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.12))
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(format!("#{tag}")),
                            );
                        }
                        card_el.child(tag_row)
                    });
            books = books.child(card);
        }
        if self.store.state.books.is_empty() {
            books = books.child(
                v_flex()
                    .id("shelf-empty-state")
                    .debug_selector(|| "shelf-empty-state".into())
                    .w_full()
                    .py_12()
                    .px_6()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .rounded_2xl()
                    .border_1()
                    .border_color(self.border_subtle())
                    .bg(self.card_surface())
                    .child(
                        div()
                            .size(px(52.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::BookOpen)
                                    .size(px(22.))
                                    .text_color(rgb(hex(&t.accent))),
                            ),
                    )
                    .child(
                        v_flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(self.tr("把第一本书带回家", "Add Your First Book")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "拖入 EPUB / PDF / MD / DOCX / TXT，或从微光公版馆选一篇开始。",
                                        "Drop EPUB, PDF, MD, DOCX, or TXT files, or browse the Public Library.",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .flex_wrap()
                            .child(
                                self.button_with_icon(
                                    self.tr("导入书籍", "Import Book"),
                                    IconName::Plus,
                                    Action::Import,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button(
                                self.tr("浏览微光公版馆", "Browse Public Library"),
                                Action::ShelfTab(ShelfTab::Catalog),
                                cx,
                            )),
                    ),
            );
        } else if filtered_books.is_empty() {
            books = books.child(
                v_flex()
                    .id("shelf-filter-empty-state")
                    .debug_selector(|| "shelf-filter-empty-state".into())
                    .w_full()
                    .py_12()
                    .px_6()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .rounded_2xl()
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .size(px(52.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(20.))
                                    .text_color(rgb(hex(&t.accent))),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr(
                                "当前筛选条件下暂无匹配书籍",
                                "No books match your current filter",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "可以清空搜索关键词或切回「全部」查看书房中的所有藏书。",
                                "Clear the search query or switch back to All to see your library.",
                            )),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("重置筛选", "Reset Filters"),
                            IconName::RefreshCw,
                            Action::ResetShelfFilter,
                            cx,
                        )
                        .primary(),
                    ),
            );
        }

        let is_late_night = is_late_night_hour();
        let resume = self
            .store
            .state
            .last_book
            .as_ref()
            .and_then(|id| self.store.state.books.iter().find(|book| &book.id == id))
            .filter(|book| book.location.is_some());
        let show_continue_strip = self.shelf_tab == ShelfTab::Library
            && self.store.state.books.len() >= 2
            && resume.is_some();
        let rediscovery = self.daily_rediscovery();
        let wide_viewport = window.viewport_size().width >= px(1240.);

        let continue_strip = if show_continue_strip && let Some(book) = resume {
            let chapter = book
                .chapter
                .as_deref()
                .filter(|chapter| !chapter.trim().is_empty())
                .unwrap_or(self.tr("上次停下的那一页", "Last page read"));
            let progress_val = book.progress.unwrap_or(0.05).clamp(0.0, 1.0);
            let mini_cover = if let Some(name) = &book.cover {
                img(self.store.root.join("books").join(&book.id).join(name))
                    .w(px(34.))
                    .h(px(46.))
                    .rounded_md()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            } else {
                div()
                    .w(px(34.))
                    .h(px(46.))
                    .rounded_md()
                    .bg(rgb(cover_colors[0]))
                    .into_any_element()
            };
            let mut row = h_flex()
                .id("continue-reading-strip")
                .debug_selector(|| "continue-reading-strip".into())
                .w_full()
                .h(px(68.))
                .px_4()
                .gap_3p5()
                .items_center()
                .justify_between()
                .rounded_2xl()
                .bg(self.card_surface())
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_3()
                        .items_center()
                        .child(div().flex_shrink_0().child(mini_cover))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .text_ellipsis()
                                        .child(book.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .text_ellipsis()
                                        .child(format!(
                                            "{} · {:.0}%",
                                            chapter,
                                            progress_val * 100.0
                                        )),
                                ),
                        ),
                );
            if wide_viewport && let Some((quote_text, source_label, target, _)) = rediscovery {
                let short_quote: String = if quote_text.chars().count() > 28 {
                    format!(
                        "{}…",
                        quote_text.chars().take(28).collect::<String>().trim_end()
                    )
                } else {
                    quote_text
                };
                let mut quote_col = v_flex()
                    .id("continue-rediscovery")
                    .max_w(px(340.))
                    .pl_3p5()
                    .border_l_1()
                    .border_color(self.border_subtle())
                    .gap_0p5()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .text_ellipsis()
                            .child(format!("“{short_quote}”")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .text_ellipsis()
                            .child(source_label),
                    );
                if let Some((book_id, cfi)) = target {
                    quote_col = quote_col.cursor_pointer().on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.act(
                                Action::OpenAt(Box::new((book_id.clone(), cfi.clone()))),
                                window,
                                cx,
                            );
                        },
                    ));
                }
                row = row.child(quote_col);
            }
            row = row.child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .items_center()
                    .when(is_late_night && !is_dark, |btns| {
                        btns.child(self.button_with_icon(
                            self.tr("切至静夜", "Night Space"),
                            IconName::Moon,
                            Action::PickTheme(2),
                            cx,
                        ))
                    })
                    .child(
                        self.button_with_icon(
                            self.tr("继续阅读", "Continue Reading"),
                            IconName::BookOpen,
                            Action::Open(book.id.clone()),
                            cx,
                        )
                        .primary(),
                    ),
            );
            Some(row)
        } else {
            None
        };

        let mut filter_segments = h_flex()
            .p_1()
            .gap_1()
            .items_center()
            .rounded_xl()
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle());
        for (idx, (label, filter)) in [
            (self.tr("全部", "All"), ShelfFilter::All),
            (self.tr("在读", "Reading"), ShelfFilter::Reading),
            (self.tr("想读", "Want"), ShelfFilter::Unread),
            (self.tr("已完读", "Finished"), ShelfFilter::Finished),
            (self.tr("搁置", "Paused"), ShelfFilter::Paused),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.shelf_filter == filter;
            filter_segments = filter_segments.child(
                div()
                    .id(SharedString::from(format!("shelf-filter-{idx}")))
                    .cursor_pointer()
                    .px_3()
                    .py_1()
                    .rounded_lg()
                    .bg(if active {
                        self.card_surface().into()
                    } else {
                        Hsla::transparent_black()
                    })
                    .text_size(px(TEXT_BODY))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .font_family(self.ui_font())
                    .text_color(if active {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.muted))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::ShelfFilter(filter), window, cx);
                    }))
                    .child(label),
            );
        }

        let mut study_tabs = h_flex().gap_5().items_end();
        for (idx, (label, tab, icon)) in [
            (
                self.tr("我的书架", "Library"),
                ShelfTab::Library,
                IconName::LibraryBig,
            ),
            (
                self.tr("微光公版馆", "Public Library"),
                ShelfTab::Catalog,
                IconName::BookOpen,
            ),
            (
                self.tr("慢读箱", "Slow Read"),
                ShelfTab::SlowRead,
                IconName::ScrollText,
            ),
            (
                self.tr("OPDS 书源", "OPDS"),
                ShelfTab::Opds,
                IconName::Download,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let active = self.shelf_tab == tab;
            study_tabs = study_tabs.child(
                v_flex()
                    .id(SharedString::from(format!("shelf-tab-{idx}")))
                    .debug_selector({
                        let label = label.to_owned();
                        move || label.clone()
                    })
                    .cursor_pointer()
                    .gap_2()
                    .pt_1()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::ShelfTab(tab), window, cx);
                    }))
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .px_1()
                            .child(Icon::new(icon).size(px(14.)).text_color(if active {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.muted))
                            }))
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .font_family(self.ui_font())
                                    .text_color(if active {
                                        rgb(hex(&t.text))
                                    } else {
                                        rgb(hex(&t.muted))
                                    })
                                    .child(label),
                            ),
                    )
                    .child(div().w_full().h(px(2.)).rounded_full().bg(if active {
                        Hsla::from(rgb(hex(&t.accent)))
                    } else {
                        Hsla::transparent_black()
                    })),
            );
        }
        let today_mins = if self.store.state.reading_minutes_date.as_deref() == Some(&today_ymd()) {
            self.store.state.reading_minutes_today
        } else {
            0
        };
        // Mood Book Picker strip ("此刻想读什么？")
        let mut mood_chips = h_flex().gap_1p5().items_center().flex_wrap();
        for mood in ["睡前", "疲惫", "独处", "迷茫", "希望"] {
            mood_chips = mood_chips.child(self.pill_button(
                i18n::mood_name(self.locale(), mood),
                None,
                self.shelf_mood_pick == mood,
                Action::ShelfMoodPick(mood.into()),
                cx,
            ));
        }
        let mut mood_picks = h_flex().gap_3().flex_wrap().items_stretch();
        for entry in catalog::recommend_for_mood(&self.shelf_mood_pick)
            .into_iter()
            .take(3)
        {
            mood_picks = mood_picks.child(
                v_flex()
                    .w(px(276.))
                    .p_3p5()
                    .gap_2()
                    .rounded_xl()
                    .bg(self.subtle_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(if self.locale().is_english() {
                                        entry.title.to_owned()
                                    } else {
                                        format!("《{}》", entry.title)
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if self.locale().is_english() {
                                        format!("~{} min", entry.minutes)
                                    } else {
                                        format!("约 {} 分钟", entry.minutes)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.5))
                            .text_color(rgb(hex(&t.muted)))
                            .child(entry.tagline),
                    )
                    .child(
                        h_flex()
                            .pt_1()
                            .gap_2()
                            .items_center()
                            .child(
                                self.button_with_icon(
                                    self.tr("翻开阅读", "Read Now"),
                                    IconName::BookOpen,
                                    Action::InstallCatalogBook(entry.id.into(), true),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(entry.author),
                            ),
                    ),
            );
        }
        let mood_picker_card = v_flex()
            .p_4()
            .gap_3()
            .rounded_2xl()
            .bg(self.card_surface())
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
                            .child(
                                Icon::new(IconName::BookOpen)
                                    .size(px(15.))
                                    .text_color(rgb(hex(&t.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(self.tr(
                                        "按此刻心绪，挑一段公版微光",
                                        "Pick a classic by your mood",
                                    )),
                            ),
                    )
                    .child(mood_chips),
            )
            .child(mood_picks);

        let import_btn = self.button_with_icon(
            self.tr("导入书籍", "Import"),
            IconName::Plus,
            Action::Import,
            cx,
        );
        let import_btn = if show_continue_strip {
            import_btn.outline()
        } else {
            import_btn.primary()
        };

        let mut root = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_4()
            .when_some(continue_strip, |el, strip| el.child(strip))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_end()
                    .gap_4()
                    .border_b_1()
                    .border_color(self.border_subtle())
                    .child(study_tabs)
                    .when(today_mins > 0, |this| {
                        this.child(
                            div()
                                .pb_2()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(if self.locale().is_english() {
                                    format!("Today {today_mins} min")
                                } else {
                                    format!("今日静读 {today_mins} 分钟")
                                }),
                        )
                    }),
            )
            .when(
                self.shelf_tab == ShelfTab::Library && !self.store.state.books.is_empty(),
                |this| {
                    this.child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_3()
                            .child(filter_segments)
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(220.))
                                            .child(Input::new(&self.shelf_search).w_full()),
                                    )
                                    .child(import_btn),
                            ),
                    )
                },
            );

        // Optional inline metadata editor card
        if self.shelf_tab == ShelfTab::Library
            && let Some(edit_id) = self.editing_book_id.clone()
        {
            root = root.child(
                v_flex()
                    .p_4()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.96))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "编辑书目信息、自定义封面与笔记导出",
                                "Edit Book Metadata, Custom Cover & Notes Export",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .flex_wrap()
                            .items_end()
                            .child(
                                div().flex_1().min_w(px(200.)).child(
                                    self.render_labeled_field(
                                        "book-meta-title-label",
                                        self.tr("书名", "Title"),
                                        Input::new(&self.book_meta_title_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(160.)).child(
                                    self.render_labeled_field(
                                        "book-meta-author-label",
                                        self.tr("作者", "Author"),
                                        Input::new(&self.book_meta_author_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(220.)).child(
                                    self.render_labeled_field(
                                        "book-meta-tags-label",
                                        self.tr("标签（逗号分隔）", "Tags (comma-separated)"),
                                        Input::new(&self.book_meta_tags_input)
                                            .w_full()
                                            .into_any_element(),
                                    ),
                                ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                self.button(
                                    self.tr("保存修改", "Save Changes"),
                                    Action::SaveBookMeta,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button_with_icon(
                                self.tr("更换封面", "Change Cover"),
                                IconName::Image,
                                Action::ReplaceBookCover(edit_id.clone()),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("导出本书笔记", "Export Notes (.md)"),
                                IconName::Download,
                                Action::ExportBookMarkdown(edit_id),
                                cx,
                            ))
                            .child(self.button(
                                self.tr("取消", "Cancel"),
                                Action::CancelBookMeta,
                                cx,
                            )),
                    ),
            );
        }

        match self.shelf_tab {
            ShelfTab::Library => {
                root = root.child(books);
            }
            ShelfTab::Catalog => {
                root = root
                    .child(mood_picker_card)
                    .child(self.shelf_catalog_view(cx));
            }
            ShelfTab::SlowRead => {
                root = root.child(self.shelf_slow_read_view(cx));
            }
            ShelfTab::Opds => {
                root = root.child(self.shelf_opds_view(cx));
            }
        }
        v_flex()
            .id("shelf-scroll")
            .overflow_y_scroll()
            .size_full()
            .px_7()
            .pt_4()
            .pb_6()
            .child(root)
            .into_any_element()
    }

    fn shelf_slow_read_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();

        // Card 1: Web Article Readability Clipper + Local Multi-Format Document Import
        let clipper_card = v_flex()
            .id("slow-read-clipper-card")
            .p_5()
            .gap_3p5()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(self.tr(
                                        "把网页好文，收进安静书房",
                                        "Bring Thoughtful Web Essays Into Your Quiet Study",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "自动剥离广告、侧边栏与弹窗，转为离线精排书页，支持划线、纸边词典、听书与跨书记忆。",
                                        "Strips ads, sidebars, and popups into a calm offline book with highlights, dictionary footnotes, and TTS.",
                                    )),
                            ),
                    )
                    .child(self.button_with_icon(
                        self.tr("导入本地 PDF / MD / DOCX", "Import Local PDF / MD / DOCX"),
                        IconName::Plus,
                        Action::Import,
                        cx,
                    )),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .items_end()
                    .child(div().flex_1().min_w(px(280.)).child(
                        self.render_labeled_field(
                            "clip-url-label",
                            self.tr("网页文章链接 (URL)", "Article URL"),
                            Input::new(&self.clip_url_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(
                        self.button_with_icon(
                            if self.clip_rx.is_some() {
                                self.tr("正在提纯正文…", "Clipping…")
                            } else {
                                self.tr("剪藏并翻开", "Clip & Read")
                            },
                            IconName::BookOpen,
                            Action::ClipWebUrl(true),
                            cx,
                        )
                        .primary()
                        .disabled(self.clip_rx.is_some()),
                    )
                    .child(
                        self.button_with_icon(
                            self.tr("仅收入书架", "Save to Shelf"),
                            IconName::Plus,
                            Action::ClipWebUrl(false),
                            cx,
                        )
                        .disabled(self.clip_rx.is_some()),
                    ),
            );

        // Card 2: RSS / Atom Slow-Read Subscriptions + Selective Weekend Digest Compiler
        let mut feed_pills = h_flex().gap_2().flex_wrap().items_center();
        for feed in &self.store.state.rss_feeds {
            let url = feed.url.clone();
            let fid = feed.id.clone();
            feed_pills = feed_pills.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.68 } else { 0.80 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(self.button_with_icon(
                        &feed.name,
                        IconName::RefreshCw,
                        Action::RssFetchFeed(url),
                        cx,
                    ))
                    .child(self.button_with_icon("", IconName::X, Action::RssRemoveFeed(fid), cx)),
            );
        }

        let selected_count = if self.rss_selected.is_empty() {
            self.rss_items.len().min(6)
        } else {
            self.rss_selected
                .iter()
                .filter(|&&i| i < self.rss_items.len())
                .count()
        };

        let mut rss_list = v_flex().gap_2p5();
        for (idx, item) in self.rss_items.iter().enumerate() {
            let checked = self.rss_selected.contains(&idx);
            rss_list = rss_list.child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .p_3p5()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.60 } else { 0.72 }))
                    .border_1()
                    .border_color(if checked {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
                    } else {
                        self.border_subtle()
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(260.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(item.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(match &item.published_at {
                                        Some(dt) => format!("{} · {}", item.author, dt),
                                        None => item.author.clone(),
                                    }),
                            )
                            .when(!item.summary.trim().is_empty(), |col| {
                                col.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .line_height(relative(1.5))
                                        .text_color(rgb(hex(&t.text)).opacity(0.82))
                                        .child(item.summary.clone()),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(
                                self.button_with_icon(
                                    if checked {
                                        self.tr("已选小报", "In Digest")
                                    } else {
                                        self.tr("选入小报", "Pick for Digest")
                                    },
                                    if checked {
                                        IconName::Check
                                    } else {
                                        IconName::Plus
                                    },
                                    Action::RssToggleSelect(idx),
                                    cx,
                                )
                                .toggled(checked),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("收入并翻开", "Add & Read"),
                                    IconName::BookOpen,
                                    Action::RssImportItem(idx, true),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button(
                                self.tr("仅收书架", "Save"),
                                Action::RssImportItem(idx, false),
                                cx,
                            )),
                    ),
            );
        }

        let digest_label = if en {
            format!("Compile Weekend Digest ({selected_count})")
        } else {
            format!("合订本周慢读小报（{selected_count} 篇）")
        };

        let rss_card = v_flex()
            .id("slow-read-rss-card")
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "订阅慢写作者，每周合订一期「周末慢读小报」",
                                "Subscribe to Slow Writers & Bind a Weekend Digest",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(self.button_with_icon(
                                self.tr("试阅离线示范慢读流", "Load Offline Demo Feed"),
                                IconName::Feather,
                                Action::LoadDemoSlowReadFeed,
                                cx,
                            ))
                            .when(!self.rss_items.is_empty(), |row| {
                                row.child(
                                    self.button_with_icon(
                                        &digest_label,
                                        IconName::ScrollText,
                                        Action::CompileWeekendDigest,
                                        cx,
                                    )
                                    .primary(),
                                )
                            }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .items_end()
                    .child(div().w(px(210.)).child(
                        self.render_labeled_field(
                            "rss-name-label",
                            self.tr("订阅名称", "Feed Name"),
                            Input::new(&self.rss_name_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(div().flex_1().min_w(px(260.)).child(
                        self.render_labeled_field(
                            "rss-url-label",
                            self.tr("RSS / Atom 地址", "Feed URL"),
                            Input::new(&self.rss_url_input).w_full().into_any_element(),
                        ),
                    ))
                    .child(
                        self.button_with_icon(
                            self.tr("添加订阅源", "Add Feed"),
                            IconName::Plus,
                            Action::RssAddFeed,
                            cx,
                        )
                        .primary(),
                    ),
            )
            .when(!self.store.state.rss_feeds.is_empty(), |card| {
                card.child(feed_pills)
            })
            .when(self.store.state.rss_feeds.is_empty() && self.rss_items.is_empty(), |card| {
                card.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "支持任意标准 RSS 2.0 与 Atom 1.0 订阅链接（如独立博客、Newsletter、技术专栏）；也可点击右上角「试阅离线示范慢读流」立即体验小报合订。",
                            "Supports any standard RSS 2.0 or Atom 1.0 feed. Click 'Load Offline Demo Feed' above to try binding a Weekend Digest immediately.",
                        )),
                )
            })
            .when(!self.rss_items.is_empty(), |card| {
                card.child(
                    v_flex()
                        .gap_2()
                        .pt_2()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(if en {
                                    format!(
                                        "Active Feed: {} ({} articles · {} selected for digest)",
                                        self.rss_active_title,
                                        self.rss_items.len(),
                                        selected_count
                                    )
                                } else {
                                    format!(
                                        "当前订阅：{}（共 {} 篇 · 已选 {} 篇合订小报）",
                                        self.rss_active_title,
                                        self.rss_items.len(),
                                        selected_count
                                    )
                                }),
                        )
                        .child(rss_list),
                )
            });

        v_flex()
            .gap_4()
            .child(clipper_card)
            .child(rss_card)
            .into_any_element()
    }

    fn shelf_catalog_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let mut cat_bar = h_flex().gap_1p5().flex_wrap().items_center();
        for cat in [
            "全部",
            "睡前故事",
            "原创散文",
            "古典诗文",
            "双语原典",
            "10分钟内",
        ] {
            cat_bar = cat_bar.child(self.pill_button(
                i18n::catalog_category(self.locale(), cat),
                None,
                self.catalog_category == cat,
                Action::CatalogCategory(cat.into()),
                cx,
            ));
        }

        let entries = catalog::filter_by_category(&self.catalog_category);
        let total_catalog = catalog::all_books().len();
        let mut grid = h_flex().flex_wrap().gap_4().items_stretch();
        for entry in &entries {
            let accent_col = self.catalog_accent_hex(entry.accent_hex);
            let existing_book_id = self
                .store
                .state
                .books
                .iter()
                .find(|b| b.title == entry.title)
                .map(|b| b.id.clone());
            let mut mood_row = h_flex().gap_1().flex_wrap();
            for m in entry.moods {
                mood_row = mood_row.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_full()
                        .bg(rgb(accent_col).opacity(0.14))
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(accent_col))
                        .child(i18n::mood_name(self.locale(), m)),
                );
            }
            grid = grid.child(
                v_flex()
                    .w(px(292.))
                    .p_5()
                    .gap_3()
                    .justify_between()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
                    .border_1()
                    .border_color(if existing_book_id.is_some() {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.42))
                    } else {
                        self.border_subtle()
                    })
                    .border_t_4()
                    .shadow_sm()
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(accent_col))
                                            .child(format!(
                                                "{} · {}",
                                                i18n::catalog_category(
                                                    self.locale(),
                                                    entry.category
                                                ),
                                                entry.era
                                            )),
                                    )
                                    .child(if existing_book_id.is_some() {
                                        h_flex()
                                            .gap_1()
                                            .items_center()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(rgb(hex(&t.accent)).opacity(0.14))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(
                                                Icon::new(IconName::Check)
                                                    .size(px(12.))
                                                    .text_color(rgb(hex(&t.accent))),
                                            )
                                            .child(self.tr("已在书架", "On Shelf"))
                                            .into_any_element()
                                    } else {
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if self.locale().is_english() {
                                                format!("~{} min", entry.minutes)
                                            } else {
                                                format!("约 {} 分钟", entry.minutes)
                                            })
                                            .into_any_element()
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .child(if self.locale().is_english() {
                                        entry.title.to_owned()
                                    } else {
                                        format!("《{}》", entry.title)
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if self.locale().is_english() {
                                        format!("{} · ~{} min", entry.author, entry.minutes)
                                    } else {
                                        format!("{} · 约 {} 分钟", entry.author, entry.minutes)
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.6))
                                    .text_color(rgb(hex(&t.text)).opacity(0.86))
                                    .child(entry.tagline),
                            )
                            .child(mood_row),
                    )
                    .child(if let Some(book_id) = existing_book_id {
                        h_flex().gap_2().pt_2().items_center().child(
                            self.button_with_icon(
                                self.tr("继续阅读", "Continue Reading"),
                                IconName::BookOpen,
                                Action::Open(book_id),
                                cx,
                            )
                            .primary()
                            .flex_1(),
                        )
                    } else {
                        h_flex()
                            .gap_2()
                            .pt_2()
                            .child(
                                self.button_with_icon(
                                    self.tr("收入并翻开", "Add & Open"),
                                    IconName::BookOpen,
                                    Action::InstallCatalogBook(entry.id.into(), true),
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button_with_icon(
                                self.tr("仅收入书架", "Add to Shelf"),
                                IconName::Plus,
                                Action::InstallCatalogBook(entry.id.into(), false),
                                cx,
                            ))
                    }),
            );
        }
        v_flex()
            .gap_4()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .child(cat_bar)
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if self.locale().is_english() {
                                format!(
                                    "Showing {} / {} built-in offline classics · highlights, TTS & footnotes ready",
                                    entries.len(),
                                    total_catalog
                                )
                            } else {
                                format!(
                                    "显示 {} / {} 部内置典藏 · 完全离线精排，支持划线、听书与纸边注脚",
                                    entries.len(),
                                    total_catalog
                                )
                            }),
                    ),
            )
            .child(grid)
            .into_any_element()
    }

    fn shelf_opds_view(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let mut feeds_bar = h_flex().gap_2().flex_wrap().items_center();
        for preset in opds::preset_feeds() {
            feeds_bar = feeds_bar.child(self.button_with_icon(
                &preset.name,
                IconName::Download,
                Action::OpdsFetchFeed(preset.url),
                cx,
            ));
        }
        for saved in &self.store.state.opds_feeds {
            feeds_bar = feeds_bar.child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.65))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(self.button(&saved.name, Action::OpdsFetchFeed(saved.url.clone()), cx))
                    .child(self.button_with_icon(
                        self.tr("移除", "Remove"),
                        IconName::X,
                        Action::OpdsRemoveFeed(saved.id.clone()),
                        cx,
                    )),
            );
        }

        let mut view = v_flex()
            .gap_4()
            .child(
                v_flex()
                    .p_5()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.88 } else { 0.94 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(self.tr(
                                "连接 OPDS 1.2 开放书源（Calibre / Komga / Kavita / 公版库）",
                                "Connect OPDS 1.2 Open Catalogs (Calibre / Komga / Kavita / Public Libraries)",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "输入你的私人书库或开放公版 OPDS 地址，即可直接浏览目录并一键下载 EPUB 至本地书架。",
                                "Enter a private server or public OPDS URL to browse catalogs and download EPUBs directly to your local shelf.",
                            )),
                    )
                    .child(feeds_bar)
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .items_end()
                            .child(div().w(px(200.)).child(
                                self.render_labeled_field(
                                    "opds-name-label",
                                    self.tr("书源名称", "Catalog Name"),
                                    Input::new(&self.opds_name_input).w_full().into_any_element(),
                                ),
                            ))
                            .child(div().flex_1().min_w(px(260.)).child(
                                self.render_labeled_field(
                                    "opds-url-label",
                                    self.tr("OPDS 1.2 入口地址", "OPDS Feed URL"),
                                    Input::new(&self.opds_url_input).w_full().into_any_element(),
                                ),
                            ))
                            .child(
                                self.button_with_icon(
                                    self.tr("添加书源", "Add Catalog"),
                                    IconName::Plus,
                                    Action::OpdsAddFeed,
                                    cx,
                                )
                                .primary(),
                            ),
                    ),
            );

        if !self.opds_entries.is_empty() {
            let mut list = v_flex().gap_2p5();
            for (idx, entry) in self.opds_entries.iter().enumerate() {
                let is_book = entry.epub_url.is_some();
                list = list.child(
                    h_flex()
                        .p_4()
                        .gap_3()
                        .justify_between()
                        .items_center()
                        .rounded_xl()
                        .bg(rgb(hex(&t.paper)).opacity(0.92))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .font_family(self.ui_font())
                                        .child(entry.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(if entry.summary.is_empty() {
                                            entry.author.clone()
                                        } else {
                                            format!("{} · {}", entry.author, entry.summary)
                                        }),
                                ),
                        )
                        .child(
                            self.button_with_icon(
                                if is_book {
                                    self.tr("下载收入书架", "Download to Shelf")
                                } else {
                                    self.tr("进入分类", "Browse")
                                },
                                if is_book {
                                    IconName::Download
                                } else {
                                    IconName::ChevronRight
                                },
                                Action::OpdsImportEntry(idx),
                                cx,
                            )
                            .primary()
                            .disabled(
                                self.opds_fetch_rx.is_some() || self.opds_import_rx.is_some(),
                            ),
                        ),
                );
            }
            view = view.child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .child(if self.locale().is_english() {
                                format!(
                                    "Catalog: {} ({} items)",
                                    self.opds_active_title,
                                    self.opds_entries.len()
                                )
                            } else {
                                format!(
                                    "当前目录：{}（{} 条）",
                                    self.opds_active_title,
                                    self.opds_entries.len()
                                )
                            }),
                    )
                    .child(list),
            );
        }
        view.into_any_element()
    }
}
