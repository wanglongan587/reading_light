use super::*;

fn extract_demo_first_paragraph(content: &str, english: bool) -> String {
    let mut lines = Vec::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("——") {
            continue;
        }
        if english {
            let is_cjk = line.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
            if is_cjk {
                continue;
            }
        }
        lines.push(line);
        if lines.iter().map(|s| s.chars().count()).sum::<usize>() >= 120 || lines.len() >= 2 {
            break;
        }
    }
    let joined = lines.join(" ");
    if joined.chars().count() > 180 {
        format!(
            "{}…",
            joined.chars().take(180).collect::<String>().trim_end()
        )
    } else {
        joined
    }
}

fn truncate_excerpt(raw: &str, max_chars: usize) -> String {
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() > max_chars {
        format!(
            "{}…",
            clean.chars().take(max_chars).collect::<String>().trim_end()
        )
    } else {
        clean
    }
}

impl ReadingApp {
    fn prepare_reader_on_hover(
        &mut self,
        hovered: &bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        #[cfg(all(target_os = "windows", not(test)))]
        if *hovered
            && self.page == Page::Shelf
            && self.active_book.is_none()
            && self.reader_shell.is_none()
            && self.webview.is_none()
            && self.reader_prewarm.is_none()
            && self.store.state.privacy_seen
            && self.active_modal.is_none()
            && !self.busy
        {
            // Only prepare the empty renderer on intent. No book access or state writes.
            let _ = self.start_reader_shell(window, cx);
        }
        #[cfg(any(not(target_os = "windows"), test))]
        let _ = (hovered, window, cx);
    }

    /// Pointer intent on a specific book: after a short dwell, warm that book in the background.
    pub(super) fn note_hovered_book(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.hovered_book.as_ref().map(|(b, _)| b.as_str()) == Some(id) {
            return;
        }
        let target = id.to_owned();
        self.hovered_book = Some((target.clone(), Instant::now()));
        cx.spawn_in(window, async move |this, cx| {
            futures_timer::Delay::new(Duration::from_millis(280)).await;
            let _ = this.update_in(cx, |app, window, cx| {
                if app.hovered_book.as_ref().is_some_and(|(b, _)| *b == target) {
                    app.maybe_prewarm_reader(window, cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn shelf(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let cover_colors = self.theme_cover_palette();
        let query = self.shelf_search.read(cx).value().trim().to_lowercase();
        let is_filtering = !query.is_empty() || self.shelf_filter != ShelfFilter::All;
        let is_searching = self.shelf_search_open || is_filtering;
        let is_discovering = self.shelf_discover_open || self.shelf_tab != ShelfTab::Library;
        let narrow_viewport = window.viewport_size().width < px(760.);
        let empty_library = self.store.state.books.is_empty();

        let resume_entry = self.current_study_resume_book();
        let invalid_resume_entry = if resume_entry.is_none() {
            self.invalid_study_resume_book()
        } else {
            None
        };
        let show_hero_area =
            self.shelf_tab == ShelfTab::Library && !is_searching && !is_discovering;
        let hero_book_id = if show_hero_area {
            resume_entry.map(|(_, b)| b.id.as_str())
        } else {
            None
        };

        let filtered_books: Vec<(usize, &glow_core::Book)> = self
            .store
            .state
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                if let Some(hid) = hero_book_id
                    && b.id == hid
                {
                    return false;
                }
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

        // Hero surface: either the Paper-Page Continue Reading Card or Built-in Short Essay Preview
        let hero_card: Option<AnyElement> = if show_hero_area {
            if let Some((orig_idx, book)) = resume_entry {
                let chapter = book
                    .chapter
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .unwrap_or_else(|| self.tr("上次停下的那一页", "Last reading position"));
                let progress_val = book.progress.map(|p| p.clamp(0.0, 1.0));
                let bar_fill =
                    progress_val.unwrap_or(if book.location.is_some() { 0.04 } else { 0.0 });
                let status_label = match book.effective_status() {
                    "finished" => self.tr("已完读", "Finished").to_owned(),
                    "paused" => self.tr("已搁置", "Paused").to_owned(),
                    _ => {
                        if let Some(p) = progress_val {
                            format!("{:.0}%", p * 100.0)
                        } else {
                            i18n::book_status(self.locale(), book.effective_status()).to_owned()
                        }
                    }
                };

                // Real excerpt: boundary-verified highlight -> cached current chapter text -> verified companion summary
                let preview = self
                    .shelf_excerpt_cache
                    .as_ref()
                    .filter(|entry| entry.book_id == book.id);
                let safe_highlight = preview
                    .and_then(|entry| entry.nonempty)
                    .and_then(|index| book.highlights.get(index));
                let safe_companion = preview
                    .and_then(|entry| entry.context.as_ref())
                    .and_then(|ctx| self.validated_companion_cache_for_book(book, ctx));
                let preview_block: Option<(&str, String)> = if let Some(hl) = safe_highlight {
                    Some((
                        self.tr("最近划线", "Recent highlight"),
                        truncate_excerpt(&hl.text, 176),
                    ))
                } else if let Some(cached) = preview
                    && let Some(excerpt) = cached.excerpt.as_deref()
                    && !excerpt.trim().is_empty()
                {
                    Some((chapter, excerpt.to_owned()))
                } else if let Some(comp) = safe_companion {
                    let snippet = if !comp.resume_moment.trim().is_empty() {
                        comp.resume_moment.trim()
                    } else {
                        comp.story_summary.trim()
                    };
                    if snippet.is_empty() {
                        None
                    } else {
                        Some((
                            self.tr("章节摘要", "Chapter summary"),
                            truncate_excerpt(snippet, 176),
                        ))
                    }
                } else {
                    None
                };

                let cover_thumb = if let Some(name) = &book.cover {
                    img(self.store.root.join("books").join(&book.id).join(name))
                        .w(px(40.))
                        .h(px(56.))
                        .rounded(px(4.))
                        .object_fit(ObjectFit::Cover)
                        .into_any_element()
                } else {
                    div()
                        .relative()
                        .w(px(40.))
                        .h(px(56.))
                        .rounded(px(4.))
                        .overflow_hidden()
                        .bg(rgb(cover_colors[orig_idx % 4]))
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .top_0()
                                .w(px(5.))
                                .h_full()
                                .bg(self.spine_shadow_color()),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(5.))
                                .top_0()
                                .w(px(1.))
                                .h_full()
                                .bg(self.spine_highlight_color()),
                        )
                        .into_any_element()
                };

                let menu_book_id = book.id.clone();
                let right_click_book_id = book.id.clone();
                let open_book_id = book.id.clone();
                let author_line = if book.author.trim().is_empty() {
                    chapter.to_owned()
                } else {
                    format!("{} · {}", book.author, chapter)
                };

                let mut paper_card = v_flex()
                    .id("continue-reading-strip")
                    .debug_selector(|| "continue-reading-strip".into())
                    .on_hover(cx.listener(Self::prepare_reader_on_hover))
                    .relative()
                    .overflow_hidden()
                    .w_full()
                    .px_6()
                    .py_5()
                    .gap_4()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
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
                    // Binding-side shallow crease (<= 4% opacity, outside text)
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(4.))
                            .bg(rgb(hex(&t.text)).opacity(0.04)),
                    )
                    // Book identity & overflow menu
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_start()
                            .gap_3()
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_3p5()
                                    .items_center()
                                    .child(div().flex_shrink_0().child(cover_thumb))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_size(px(20.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .font_family(self.editorial_font())
                                                    .line_height(relative(1.3))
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
                                                    .child(author_line),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("book-more-{orig_idx}")))
                                    .debug_selector(move || format!("book-more-{orig_idx}"))
                                    .aria_label(self.tr("书目更多操作", "Book options").to_owned())
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .size(px(32.))
                                    .rounded(px(6.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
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
                    );

                if let Some((source_label, excerpt_text)) = preview_block {
                    paper_card = paper_card.child(
                        v_flex()
                            .w_full()
                            .max_w(px(680.))
                            .pl_3p5()
                            .py_1()
                            .gap_1p5()
                            .border_l_2()
                            .border_color(rgb(hex(&t.accent)).opacity(0.45))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(source_label.to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_family(self.editorial_font())
                                    .line_height(relative(1.8))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(excerpt_text),
                            ),
                    );
                }

                paper_card = paper_card.child(
                    h_flex()
                        .w_full()
                        .pt_2()
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w(px(180.))
                                .gap_3()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(140.))
                                        .h(px(3.))
                                        .rounded_full()
                                        .overflow_hidden()
                                        .bg(rgb(hex(&t.text)).opacity(0.10))
                                        .child(
                                            div()
                                                .w(relative(bar_fill))
                                                .h_full()
                                                .rounded_full()
                                                .bg(rgb(hex(&t.accent))),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(status_label),
                                ),
                        )
                        .child(
                            self.button_with_icon(
                                self.tr("接着读", "Continue"),
                                IconName::BookOpen,
                                Action::Open(open_book_id),
                                cx,
                            )
                            .primary(),
                        ),
                );

                Some(paper_card.into_any_element())
            } else if empty_library {
                // Empty library: built-in readable short essay first paragraph + single primary Import + Browse Public Library (D40/D116)
                let demo_id = if en {
                    "lantern-bilingual-notes"
                } else {
                    "forest-slow"
                };
                let demo = catalog::find(demo_id).unwrap_or(&catalog::CATALOG_BOOKS[0]);
                let demo_excerpt = extract_demo_first_paragraph(demo.content, en);
                let demo_title = if en {
                    "Quiet Hours".to_owned()
                } else {
                    demo.title.to_owned()
                };
                let demo_author = if en {
                    "Glow Reading · Short Essay".to_owned()
                } else {
                    demo.author.to_owned()
                };

                let demo_actions = h_flex()
                    .gap_2p5()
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
                    .child(
                        self.button(
                            self.tr("浏览微光公版馆", "Browse Public Library"),
                            Action::ShelfTab(ShelfTab::Catalog),
                            cx,
                        )
                        .outline(),
                    );

                let preview_card = v_flex()
                    .id("shelf-empty-state")
                    .debug_selector(|| "shelf-empty-state".into())
                    .relative()
                    .overflow_hidden()
                    .w_full()
                    .px_6()
                    .py_5()
                    .gap_4()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(4.))
                            .bg(rgb(hex(&t.text)).opacity(0.04)),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.editorial_font())
                                    .line_height(relative(1.3))
                                    .text_color(rgb(hex(&t.text)))
                                    .child(demo_title),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(demo_author),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .max_w(px(680.))
                            .text_size(px(16.))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.85))
                            .text_color(rgb(hex(&t.text)))
                            .child(demo_excerpt),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .pt_2()
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "内置示范短篇 · 拖入 EPUB / PDF / MD / DOCX / TXT 即可开始阅读",
                                        "Built-in short read · Drop EPUB, PDF, MD, DOCX, or TXT to begin",
                                    )),
                            )
                            .child(demo_actions),
                    )
                    .child(
                        div()
                            .id("study-demo-preview-card")
                            .debug_selector(|| "study-demo-preview-card".into())
                            .h(px(0.)),
                    );
                Some(preview_card.into_any_element())
            } else if let Some((_, inv_book)) = invalid_resume_entry {
                // Invalid resume CFI recovery banner preserving old location (D115)
                let retry_id = inv_book.id.clone();
                let toc_id = inv_book.id.clone();
                let inv_card = h_flex()
                    .id("shelf-invalid-resume-notice")
                    .debug_selector(|| "shelf-invalid-resume-notice".into())
                    .w_full()
                    .px_5()
                    .py_3p5()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(rgb(self.warning_hex()).opacity(0.45))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(220.))
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(if en {
                                        format!("Saved reading spot for \"{}\" could not be resolved", inv_book.title)
                                    } else {
                                        format!("《{}》上次的续读位置暂时失效", inv_book.title)
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "已保留原位置记录，可重试打开或进入目录重新定位。",
                                        "Original position preserved. Retry opening or jump via Table of Contents.",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                self.button_with_icon_id(
                                    "shelf-invalid-resume-retry",
                                    self.tr("重试打开", "Retry"),
                                    IconName::RefreshCw,
                                    Action::Open(retry_id),
                                    cx,
                                )
                                .outline(),
                            )
                            .child(
                                self.button_with_icon_id(
                                    "shelf-invalid-resume-toc",
                                    self.tr("从目录定位", "Open TOC"),
                                    IconName::ListTree,
                                    Action::Open(toc_id),
                                    cx,
                                )
                                .primary(),
                            ),
                    );
                Some(inv_card.into_any_element())
            } else {
                // Non-empty library without a resumable position: move book list straight up (D115, zero duplicate demo card)
                None
            }
        } else {
            None
        };

        // Compact low-radius spine book rows
        let mut books = v_flex()
            .id("shelf-book-list")
            .debug_selector(|| "shelf-book-list".into())
            .w_full()
            .gap_2();
        for (i, b) in filtered_books.iter().copied() {
            let status = b.effective_status();
            let status_text = i18n::book_status(self.locale(), status);
            let status_summary = if status == "finished" {
                self.tr("已完读", "Finished").to_owned()
            } else if status == "paused" {
                self.tr("已搁置", "Paused").to_owned()
            } else if let Some(progress) = b.progress {
                format!("{:.0}% · {status_text}", progress.clamp(0.0, 1.0) * 100.0)
            } else if let Some(chapter) = b.chapter.as_deref().filter(|c| !c.trim().is_empty()) {
                chapter.to_owned()
            } else {
                status_text.to_owned()
            };

            let cover = if let Some(name) = &b.cover {
                img(self.store.root.join("books").join(&b.id).join(name))
                    .w(px(38.))
                    .h(px(52.))
                    .rounded(px(4.))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .w(px(38.))
                    .h(px(52.))
                    .rounded(px(4.))
                    .overflow_hidden()
                    .bg(rgb(cover_colors[i % 4]))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(px(5.))
                            .h_full()
                            .bg(self.spine_shadow_color()),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(5.))
                            .top_0()
                            .w(px(1.))
                            .h_full()
                            .bg(self.spine_highlight_color()),
                    )
                    .into_any_element()
            };

            let progress_val = b
                .progress
                .map(|p| p.clamp(0.0, 1.0))
                .unwrap_or(if b.location.is_some() { 0.04 } else { 0.0 });
            let show_progress_bar = progress_val > 0.0 && status != "finished";
            let open_book_id = b.id.clone();
            let menu_book_id = b.id.clone();
            let right_click_book_id = b.id.clone();

            let mut meta_line = h_flex().gap_2().items_center().min_w_0().child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .text_ellipsis()
                    .child(b.author.clone()),
            );
            for tag in b.tags.iter().take(2) {
                meta_line = meta_line.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .child(format!("#{tag}")),
                );
            }

            let row = h_flex()
                .w_full()
                .min_h(px(64.))
                .px_3()
                .py_2()
                .gap_3()
                .items_center()
                .rounded(px(8.))
                .bg(self.card_surface())
                .border_1()
                .border_color(self.border_subtle())
                .hover(|style| {
                    style
                        .border_color(rgb(hex(&t.accent)).opacity(0.50))
                        .bg(self.hover_surface())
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
                    h_flex()
                        .id(SharedString::from(format!("book-open-{i}")))
                        .debug_selector(move || format!("book-open-{i}"))
                        .on_hover(cx.listener(Self::prepare_reader_on_hover))
                        .on_mouse_move(cx.listener({
                            let hover_id = open_book_id.clone();
                            move |this, _, window, cx| {
                                this.note_hovered_book(&hover_id, window, cx);
                            }
                        }))
                        .cursor_pointer()
                        .flex_1()
                        .min_w_0()
                        .min_h(px(52.))
                        .gap_3()
                        .items_center()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::Open(open_book_id.clone()), window, cx);
                        }))
                        .child(div().flex_shrink_0().child(cover))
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
                                        .line_height(relative(1.35))
                                        .text_color(rgb(hex(&t.text)))
                                        .text_ellipsis()
                                        .child(b.title.clone()),
                                )
                                .child(meta_line),
                        )
                        .child(
                            h_flex()
                                .flex_shrink_0()
                                .gap_2p5()
                                .items_center()
                                .when(show_progress_bar && !narrow_viewport, |el| {
                                    el.child(
                                        div()
                                            .w(px(56.))
                                            .h(px(3.))
                                            .rounded_full()
                                            .overflow_hidden()
                                            .bg(rgb(hex(&t.text)).opacity(0.10))
                                            .child(
                                                div()
                                                    .w(relative(progress_val))
                                                    .h_full()
                                                    .rounded_full()
                                                    .bg(rgb(hex(&t.accent))),
                                            ),
                                    )
                                })
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(status_summary),
                                ),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("book-more-{i}")))
                        .debug_selector(move || format!("book-more-{i}"))
                        .aria_label(self.tr("书目更多操作", "Book options").to_owned())
                        .cursor_pointer()
                        .flex_shrink_0()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.))
                        .hover(|s| s.bg(self.hover_surface()))
                        .active(|s| s.bg(self.active_surface()))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::OpenBookMenu(menu_book_id.clone()), window, cx);
                        }))
                        .child(
                            Icon::new(IconName::Ellipsis)
                                .size(px(15.))
                                .text_color(rgb(hex(&t.muted))),
                        ),
                );
            books = books.child(row);
        }

        if !self.store.state.books.is_empty() && filtered_books.is_empty() && is_filtering {
            books = books.child(
                v_flex()
                    .id("shelf-filter-empty-state")
                    .debug_selector(|| "shelf-filter-empty-state".into())
                    .w_full()
                    .py_10()
                    .px_6()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .rounded(px(8.))
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .size(px(44.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(18.))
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

        let mut filter_segments = h_flex()
            .p_1()
            .gap_1()
            .items_center()
            .rounded(px(8.))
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
                    .min_h(px(30.))
                    .px_2p5()
                    .py_1()
                    .rounded(px(6.))
                    .bg(if active {
                        self.card_surface().into()
                    } else {
                        Hsla::transparent_black()
                    })
                    .text_size(px(TEXT_SM))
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

        let import_btn = self.button_with_icon(
            self.tr("导入书籍", "Import"),
            IconName::Plus,
            Action::Import,
            cx,
        );
        let import_btn = if hero_card.is_some() {
            import_btn.outline()
        } else {
            import_btn.primary()
        };

        // Compact Study bar at rest: Search trigger, Import, Find Books (strictly within D §1.2 <= 6 budget)
        let compact_study_bar = h_flex()
            .id("shelf-compact-bar")
            .debug_selector(|| "shelf-compact-bar".into())
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("shelf-search-trigger")
                            .ghost()
                            .icon(IconName::Search)
                            .label(self.tr("搜索", "Search"))
                            .font_family(self.ui_font())
                            .text_size(px(TEXT_SM))
                            .debug_selector(|| "shelf-search-trigger".into())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.shelf_tab = ShelfTab::Library;
                                this.shelf_search_open = true;
                                let focus = this.shelf_search.read(cx).focus_handle(cx).clone();
                                window.focus(&focus, cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("shelf-discover-trigger")
                            .ghost()
                            .icon(IconName::BookOpen)
                            .label(self.tr("找书", "Find Books"))
                            .font_family(self.ui_font())
                            .text_size(px(TEXT_SM))
                            .debug_selector(|| "shelf-discover-trigger".into())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.shelf_discover_open = true;
                                this.shelf_search_open = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(import_btn);

        let mut root = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_4()
            .when_some(hero_card, |el, card| el.child(card));

        if is_discovering {
            root = root.child(
                h_flex()
                    .id("shelf-discover-bar")
                    .debug_selector(|| "shelf-discover-bar".into())
                    .w_full()
                    .justify_between()
                    .items_end()
                    .flex_wrap()
                    .gap_4()
                    .border_b_1()
                    .border_color(self.border_subtle())
                    .child(study_tabs)
                    .child(
                        div().pb_1().child(
                            Button::new("shelf-discover-close")
                                .ghost()
                                .icon(IconName::X)
                                .label(self.tr("收起找书", "Done"))
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .debug_selector(|| "shelf-discover-close".into())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.shelf_discover_open = false;
                                    this.shelf_tab = ShelfTab::Library;
                                    window.focus(&this.focus, cx);
                                    cx.notify();
                                })),
                        ),
                    ),
            );
        } else if !empty_library && !is_searching {
            root = root.child(compact_study_bar);
        }

        if self.shelf_tab == ShelfTab::Library && !empty_library && is_searching {
            root = root.child(
                h_flex()
                    .id("shelf-search-bar")
                    .debug_selector(|| "shelf-search-bar".into())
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
                            .child(
                                Button::new("shelf-search-close")
                                    .ghost()
                                    .icon(IconName::X)
                                    .label(self.tr("收起搜索", "Close"))
                                    .font_family(self.ui_font())
                                    .text_size(px(TEXT_SM))
                                    .debug_selector(|| "shelf-search-close".into())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.shelf_search_open = false;
                                        this.shelf_filter = ShelfFilter::All;
                                        this.shelf_search
                                            .update(cx, |s, cx| s.set_value("", window, cx));
                                        window.focus(&this.focus, cx);
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        }

        // Optional inline metadata editor card
        if self.shelf_tab == ShelfTab::Library
            && let Some(edit_id) = self.editing_book_id.clone()
        {
            root = root.child(
                v_flex()
                    .p_4()
                    .gap_3()
                    .rounded(px(8.))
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
                if !filtered_books.is_empty()
                    || (is_filtering && !self.store.state.books.is_empty())
                {
                    root = root.child(books);
                }
            }
            ShelfTab::Catalog => {
                root = root.child(self.shelf_catalog_view(cx));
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
            .px(if narrow_viewport { px(16.) } else { px(28.) })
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
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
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
                                        "Bring thoughtful web essays into your quiet study",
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
                    .rounded(px(8.))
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
                    .rounded(px(8.))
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
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.95 }))
            .border_1()
            .border_color(self.border_subtle())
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
                                "Subscribe to slow writers & bind a Weekend Digest",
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
            .when(
                self.store.state.rss_feeds.is_empty() && self.rss_items.is_empty(),
                |card| {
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
                },
            )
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
        let en = self.locale().is_english();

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

        // Mood pills ONLY stably re-order the single catalog list (zero duplicate book cards!)
        let active_mood = self.shelf_mood_pick.trim();
        let mut mood_bar = h_flex()
            .id("catalog-mood-sort-bar")
            .debug_selector(|| "catalog-mood-sort-bar".into())
            .gap_1p5()
            .flex_wrap()
            .items_center()
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr("按心绪排序：", "Sort by mood:")),
            );
        for mood in ["睡前", "疲惫", "独处", "迷茫", "希望"] {
            mood_bar = mood_bar.child(self.pill_button(
                i18n::mood_name(self.locale(), mood),
                None,
                active_mood == mood,
                Action::ShelfMoodPick(mood.into()),
                cx,
            ));
        }

        let mut entries = catalog::filter_by_category(&self.catalog_category);
        if !active_mood.is_empty() {
            entries.sort_by_key(|entry| {
                if entry.moods.contains(&active_mood) {
                    0u8
                } else {
                    1u8
                }
            });
        }
        let total_catalog = catalog::all_books().len();

        let mut list = v_flex()
            .id("catalog-book-list")
            .debug_selector(|| "catalog-book-list".into())
            .gap_2p5();
        for (idx, entry) in entries.iter().enumerate() {
            let accent_col = self.catalog_accent_hex(entry.accent_hex);
            let existing_book_id = self
                .store
                .state
                .books
                .iter()
                .find(|b| b.title == entry.title)
                .map(|b| b.id.clone());
            let mood_matched = !active_mood.is_empty() && entry.moods.contains(&active_mood);
            let meta_line = if en {
                format!(
                    "{} · {} · ~{} min",
                    entry.author,
                    i18n::catalog_category(self.locale(), entry.category),
                    entry.minutes
                )
            } else {
                format!(
                    "{} · {} · 约 {} 分钟",
                    entry.author,
                    i18n::catalog_category(self.locale(), entry.category),
                    entry.minutes
                )
            };

            list = list.child(
                h_flex()
                    .id(SharedString::from(format!("catalog-row-{idx}")))
                    .debug_selector(move || format!("catalog-row-{}", entry.id))
                    .w_full()
                    .p_4()
                    .gap_4()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.96 }))
                    .border_1()
                    .border_color(if existing_book_id.is_some() || mood_matched {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.45))
                    } else {
                        self.border_subtle()
                    })
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w(px(280.))
                            .gap_3p5()
                            .items_start()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .mt_1()
                                    .w(px(4.))
                                    .h(px(44.))
                                    .rounded_full()
                                    .bg(rgb(accent_col)),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_HEADING))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.text)))
                                                    .child(if en {
                                                        entry.title.to_owned()
                                                    } else {
                                                        format!("《{}》", entry.title)
                                                    }),
                                            )
                                            .when(existing_book_id.is_some(), |row| {
                                                row.child(
                                                    div()
                                                        .text_size(px(TEXT_SM))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .font_family(self.ui_font())
                                                        .text_color(rgb(hex(&t.accent)))
                                                        .child(self.tr("已在书架", "On Shelf")),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(meta_line),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .font_family(self.ui_font())
                                            .line_height(relative(1.55))
                                            .text_color(rgb(hex(&t.text)).opacity(0.86))
                                            .child(entry.tagline),
                                    ),
                            ),
                    )
                    .child(if let Some(book_id) = existing_book_id {
                        h_flex().flex_shrink_0().gap_2().items_center().child(
                            self.button_with_icon(
                                self.tr("接着读", "Continue"),
                                IconName::BookOpen,
                                Action::Open(book_id),
                                cx,
                            )
                            .primary(),
                        )
                    } else {
                        h_flex()
                            .flex_shrink_0()
                            .gap_2()
                            .items_center()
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
            .gap_3p5()
            .child(
                v_flex()
                    .gap_2p5()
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
                                    .child(if en {
                                        format!(
                                            "{} / {} offline classics",
                                            entries.len(),
                                            total_catalog
                                        )
                                    } else {
                                        format!(
                                            "显示 {} / {} 部内置典藏",
                                            entries.len(),
                                            total_catalog
                                        )
                                    }),
                            ),
                    )
                    .child(mood_bar),
            )
            .child(list)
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
                    .rounded(px(8.))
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
                    .rounded(px(8.))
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
                                "Connect OPDS 1.2 open catalogs (Calibre / Komga / Kavita / public libraries)",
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
                        .rounded(px(8.))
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
