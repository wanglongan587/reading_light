use super::*;

impl ReadingApp {
    pub(super) fn reader_stage_backdrop(&self) -> Div {
        let t = self.theme();
        let is_dark = self.is_dark();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let title = book
            .map(|b| b.title.as_str())
            .unwrap_or_else(|| self.tr("在林间，慢慢来", "Slowly, Among Trees"));
        let author = book
            .map(|b| b.author.as_str())
            .unwrap_or_else(|| self.tr("微光阅读 · 原创示例", "Glow Reading · Sample"));
        let chapter = book
            .and_then(|b| b.chapter.as_deref())
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| self.tr("正文 · 慢读频道", "Chapter · Quiet Reading"));
        let font_size = self
            .store
            .state
            .reader_font_size
            .unwrap_or(t.font_size)
            .clamp(15.0, 26.0);
        let leading = self
            .store
            .state
            .reader_line_height
            .unwrap_or(t.line_height)
            .clamp(1.4, 2.3);
        let width = self
            .store
            .state
            .reader_width
            .unwrap_or(t.width)
            .clamp(480, 920) as f32;
        let real_excerpt = if !self.echo_input.trim().is_empty() {
            Some(self.echo_input.trim().to_owned())
        } else {
            book.and_then(|b| b.highlights.last())
                .map(|hl| hl.text.clone())
        };
        let skel_bg = rgb(hex(&t.text)).opacity(if is_dark { 0.11 } else { 0.08 });
        let skeleton_line = |ratio: f32, h_px: f32| {
            div()
                .w(relative(ratio))
                .h(px(h_px))
                .rounded_full()
                .bg(skel_bg)
        };
        let line_gap = px((leading * 4.5).clamp(5.0, 12.0));
        let bar_h = px((font_size * 0.56).clamp(9.0, 14.0));
        let mut skeleton_body = v_flex()
            .id("reader-loading-skeleton")
            .debug_selector(|| "reader-loading-skeleton".into())
            .gap(line_gap)
            .child(skeleton_line(0.96, f32::from(bar_h)))
            .child(skeleton_line(0.91, f32::from(bar_h)))
            .child(skeleton_line(0.76, f32::from(bar_h)));
        if let Some(excerpt_text) = real_excerpt {
            skeleton_body = skeleton_body.child(
                v_flex()
                    .my_2()
                    .p_4()
                    .gap_2()
                    .rounded_xl()
                    .bg(rgb(hex(&t.accent)).opacity(if is_dark { 0.16 } else { 0.10 }))
                    .border_l_3()
                    .border_color(rgb(hex(&t.accent)))
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(
                                Icon::new(IconName::BookOpen)
                                    .size(px(12.))
                                    .text_color(rgb(hex(&t.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("最近划线段落", "Recent Highlight")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(font_size))
                            .font_family(self.display_font())
                            .line_height(relative(leading))
                            .text_color(rgb(hex(&t.text)))
                            .child(excerpt_text.chars().take(190).collect::<String>()),
                    ),
            );
        } else {
            skeleton_body = skeleton_body.child(
                v_flex()
                    .my_2()
                    .p_4()
                    .gap(line_gap)
                    .rounded_xl()
                    .bg(rgb(hex(&t.accent)).opacity(if is_dark { 0.10 } else { 0.06 }))
                    .border_l_3()
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
                    .child(skeleton_line(0.86, f32::from(bar_h)))
                    .child(skeleton_line(0.64, f32::from(bar_h))),
            );
        }
        skeleton_body = skeleton_body
            .child(skeleton_line(0.95, f32::from(bar_h)))
            .child(skeleton_line(0.89, f32::from(bar_h)))
            .child(skeleton_line(0.62, f32::from(bar_h)));
        v_flex()
            .absolute()
            .size_full()
            .items_center()
            .justify_center()
            .px_6()
            .py_4()
            .bg(rgb(hex(&t.paper)))
            .child(
                v_flex()
                    .w(px(width))
                    .max_w_full()
                    .h_full()
                    .px_8()
                    .py_6()
                    .justify_between()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.24 } else { 0.32 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .pb_3()
                            .border_b_1()
                            .border_color(self.border_subtle())
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(IconName::BookOpen)
                                            .size(px(13.))
                                            .text_color(rgb(hex(&t.accent))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(format!("{title}  ·  {chapter}")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if self.locale().is_english() {
                                        format!(
                                            "{:.0} pt  ·  Line {:.1}  ·  {} px",
                                            font_size, leading, width as u32
                                        )
                                    } else {
                                        format!(
                                            "{:.0} pt  ·  行距 {:.1}  ·  {} px",
                                            font_size, leading, width as u32
                                        )
                                    }),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_4()
                            .py_2()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_DISPLAY))
                                            .font_family(self.display_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .child(chapter.to_owned()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(author.to_owned()),
                                    ),
                            )
                            .child(skeleton_body),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .pt_3()
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if self.opened {
                                        self.tr("书页已就绪", "Page ready")
                                    } else {
                                        self.tr("正在铺开书页…", "Opening page…")
                                    }),
                            ),
                    ),
            )
    }
    pub(super) fn reader(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let title = book
            .map(|b| b.title.as_str())
            .unwrap_or_else(|| self.tr("还没有打开书籍", "No book open yet"));
        let chapter = book
            .and_then(|b| b.chapter.as_deref())
            .filter(|c| !c.trim().is_empty());
        let progress = book
            .and_then(|book| book.progress)
            .map(|progress| progress.clamp(0.0, 1.0));
        let tts_live = self.tts_status.active && !self.tts_status.paused;
        let radio_live = self.radio_status.playing && !self.radio_status.paused;
        let mut controls = h_flex().gap_1().items_center();
        if tts_live {
            controls = controls.child(
                self.button_with_icon(
                    self.tr("听书中", "Listening"),
                    IconName::AudioLines,
                    Action::ToggleTtsDrawer,
                    cx,
                )
                .toggled(true),
            );
        } else if radio_live {
            controls = controls.child(
                self.button_with_icon(
                    self.tr("电台中", "On Air"),
                    IconName::Moon,
                    Action::Page(Page::Radio),
                    cx,
                )
                .toggled(true),
            );
        }
        controls = controls
            .child(
                self.button_with_icon(self.tr("目录", "TOC"), IconName::ListTree, Action::Toc, cx)
                    .toggled(self.drawer == "toc"),
            )
            .child(
                self.button_with_icon(
                    self.tr("搜索", "Search"),
                    IconName::Search,
                    Action::Search,
                    cx,
                )
                .toggled(self.drawer == "search"),
            )
            .child(
                self.button_with_icon(
                    self.tr("排版", "Type"),
                    IconName::AArrowDown,
                    Action::Typography,
                    cx,
                )
                .toggled(self.drawer == "type"),
            )
            .child(
                self.button_with_icon(
                    self.tr("划线", "Notes"),
                    IconName::Feather,
                    Action::Highlights,
                    cx,
                )
                .toggled(self.drawer == "highlights"),
            )
            .child(
                self.button_with_icon(
                    if self.focus_mode {
                        self.tr("退出专注", "Exit Zen")
                    } else {
                        self.tr("专注", "Focus")
                    },
                    if self.focus_mode {
                        IconName::Minimize2
                    } else {
                        IconName::Focus
                    },
                    Action::Focus,
                    cx,
                )
                .toggled(self.focus_mode),
            )
            .child(
                self.button_with_icon(
                    self.tr("更多", "Tools"),
                    IconName::Settings2,
                    Action::ToggleReaderTools,
                    cx,
                )
                .toggled(matches!(
                    self.drawer.as_str(),
                    "tools" | "companion" | "tts" | "bookmarks"
                )),
            );
        let toolbar = h_flex()
            .relative()
            .h(px(54.))
            .px_3p5()
            .gap_2()
            .items_center()
            .bg(self.card_surface())
            .border_b_1()
            .border_color(self.border_subtle())
            .child(self.button_with_icon(
                self.tr("书架", "Study"),
                IconName::ChevronLeft,
                Action::Page(Page::Shelf),
                cx,
            ))
            .child(div().w(px(1.)).h(px(22.)).bg(self.border_subtle()))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .min_w_0()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .text_ellipsis()
                            .child(title.to_owned()),
                    )
                    .when_some(chapter, |this, ch| {
                        this.child(
                            div()
                                .id("reader-chapter-pill")
                                .max_w(px(140.))
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(self.subtle_surface())
                                .border_1()
                                .border_color(self.border_subtle())
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .text_ellipsis()
                                .child(ch.to_owned()),
                        )
                    }),
            )
            .child(controls.flex_shrink_0());
        let narrow = self.is_narrow_reader(window);
        let narrow_type_sheet = narrow && self.drawer == "type";
        let mut body = h_flex().flex_1().min_h_0().w_full();
        if self.drawer.is_empty() || !narrow || narrow_type_sheet {
            let mut stage_wrap = div()
                .relative()
                .flex_1()
                .h_full()
                .min_w_0()
                .child(self.reader_stage_backdrop());
            if let Some(view) = &self.webview {
                stage_wrap = stage_wrap.child(view.clone());
            }
            body = body.child(stage_wrap);
        }
        if !self.drawer.is_empty() && !narrow_type_sheet {
            let drawer_fade = if t.reduced_motion || cfg!(test) || self.is_smoke() {
                1.0
            } else {
                let raw = (self.drawer_opened_at.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
                0.84 + 0.16 * (1.0 - (1.0 - raw).powi(3))
            };
            let panel = div().h_full().opacity(drawer_fade);
            let panel = if narrow {
                panel.flex_1().min_w_0().bg(self.card_surface())
            } else {
                panel
                    .w(px(364.))
                    .flex_shrink_0()
                    .bg(self.card_surface())
                    .border_l_1()
                    .border_color(self.border_subtle())
            };
            body = body.child(panel.child(self.reader_drawer(window, cx)));
        }
        let mut bottom = h_flex()
            .h(px(46.))
            .px_4()
            .gap_2()
            .items_center()
            .bg(self.card_surface())
            .border_t_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_1()
                    .items_center()
                    .child(self.button_with_icon(
                        self.tr("上一页", "Prev"),
                        IconName::ChevronLeft,
                        Action::Prev,
                        cx,
                    ))
                    .child(self.button_with_icon(
                        self.tr("下一页", "Next"),
                        IconName::ChevronRight,
                        Action::Next,
                        cx,
                    )),
            )
            .child(div().flex_1().min_w(px(8.)));
        if let Some(progress) = progress {
            bottom = bottom.child(
                h_flex()
                    .flex_shrink_0()
                    .gap_2()
                    .items_center()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(self.subtle_surface())
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .w(px(88.))
                            .h(px(4.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(rgb(hex(&t.text)).opacity(0.12))
                            .child(
                                div()
                                    .w(relative(progress.max(0.03)))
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
                            .text_color(rgb(hex(&t.accent)))
                            .child(format!("{:.0}%", progress * 100.0)),
                    ),
            );
        }
        bottom = bottom.child(div().flex_1().min_w(px(8.)));
        let mut bottom_right = h_flex().flex_shrink_0().gap_1p5().items_center();
        if let Some((_, rem)) = self.focus_timer_progress() {
            let timer_label = format!("{:02}:{:02}", rem / 60, rem % 60);
            bottom_right = bottom_right.child(
                self.button_with_icon(&timer_label, IconName::Timer, Action::ToggleTimerPicker, cx)
                    .toggled(true),
            );
        }
        if self.store.state.show_companions {
            bottom_right = bottom_right.child(self.pet_dock("reader-pet", cx));
        }
        bottom_right = bottom_right.child(self.button_with_icon(
            self.tr("留下书签", "Bookmark"),
            IconName::Bookmark,
            Action::Bookmark,
            cx,
        ));
        bottom = bottom.child(bottom_right);
        // True zero-reflow focus mode: hide GPUI bars completely (WebView handles pure-CSS edge hover bar)
        let show_top = !self.focus_mode || !self.drawer.is_empty();
        let show_bottom = !self.focus_mode;
        let mut stage = v_flex().relative().size_full().bg(rgb(hex(&t.paper)));
        if show_top {
            stage = stage.child(toolbar);
        }
        // Spoiler-free reunion welcome strip when returning to a book already in progress
        if show_top
            && !self.reunion_dismissed
            && let Some(active_book) = book
            && active_book.progress.unwrap_or(0.0) >= 0.02
            && active_book.progress.unwrap_or(0.0) < 0.99
        {
            let pct = (active_book.progress.unwrap_or(0.0) * 100.0).round() as u32;
            let reunion_hint = active_book
                .companion
                .as_ref()
                .map(|c| c.resume_moment.clone())
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    active_book.highlights.last().map(|h| {
                        let quote: String = h.text.chars().take(38).collect();
                        if self.locale().is_english() {
                            format!("Last highlight: \"{quote}\"")
                        } else {
                            format!("上次留下的句子：「{quote}」")
                        }
                    })
                })
                .unwrap_or_else(|| {
                    let ch = chapter.unwrap_or_else(|| self.tr("上次停下的页面", "your last page"));
                    if self.locale().is_english() {
                        format!(
                            "Previously at {ch} ({pct}% read). Click right to refresh memory without spoilers."
                        )
                    } else {
                        format!(
                            "上次读至 {ch}（已读 {pct}%），点击右侧可 3 秒唤醒防剧透前情。"
                        )
                    }
                });
            stage = stage.child(
                h_flex()
                    .id("reunion-banner")
                    .px_5()
                    .py_2()
                    .gap_3()
                    .items_center()
                    .justify_between()
                    .bg(rgb(hex(&t.accent)).opacity(if is_dark { 0.14 } else { 0.09 }))
                    .border_b_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.24))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.18))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(
                                        self.tr("久别重逢 · 防剧透", "Welcome Back · Spoiler-Free"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_ellipsis()
                                    .text_color(rgb(hex(&t.text)).opacity(0.88))
                                    .child(reunion_hint),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(self.button_with_icon(
                                self.tr("前情唤醒", "Story Recap"),
                                IconName::WandSparkles,
                                Action::ToggleCompanion,
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("收起提示", "Dismiss"),
                                IconName::X,
                                Action::DismissReunion,
                                cx,
                            )),
                    ),
            );
        }
        stage = stage.child(body);
        if narrow_type_sheet {
            stage = stage.child(self.compact_typography_sheet(window, cx));
        }
        if show_bottom {
            stage = stage.child(bottom);
        }
        stage.into_any_element()
    }
    #[inline(never)]
    pub(super) fn compact_typography_sheet(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let size = self
            .store
            .state
            .reader_font_size
            .unwrap_or_else(|| self.theme().font_size);
        let leading = self
            .store
            .state
            .reader_line_height
            .unwrap_or_else(|| self.theme().line_height);
        let width = self
            .store
            .state
            .reader_width
            .unwrap_or_else(|| self.theme().width);
        v_flex()
            .id("compact-typography-sheet")
            .debug_selector(|| "compact-typography-sheet".into())
            .w_full()
            .max_h(px(164.))
            .flex_shrink_0()
            .px_4()
            .py_2p5()
            .gap_2()
            .bg(self.card_surface())
            .border_t_1()
            .border_color(self.border_strong())
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr(
                                "实时排版调节（书页同步可见）",
                                "Live Typography (Page Visible)",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(self.render_toggle_switch(
                                "compact-warm-filter",
                                self.tr("护眼暖光", "Warm"),
                                self.store.state.warm_filter,
                                Action::ToggleWarmFilter,
                                cx,
                            ))
                            .child(self.button(
                                self.tr("恢复默认", "Reset"),
                                Action::ResetTypography,
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("收起", "Close"),
                                IconName::X,
                                Action::Typography,
                                cx,
                            )),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(format!("{} {size:.0}pt", self.tr("字号", "Size"))),
                            )
                            .child(self.render_interactive_slider(
                                "compact-slider-size",
                                SliderTarget::ReaderFontSize,
                                size,
                                self.tr("字号", "Size"),
                                window,
                                cx,
                            )),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(format!("{} {leading:.1}", self.tr("行距", "Leading"))),
                            )
                            .child(self.render_interactive_slider(
                                "compact-slider-leading",
                                SliderTarget::ReaderLineHeight,
                                leading,
                                self.tr("行距", "Leading"),
                                window,
                                cx,
                            )),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(format!("{} {width}px", self.tr("版心", "Width"))),
                            )
                            .child(self.render_interactive_slider(
                                "compact-slider-width",
                                SliderTarget::ReaderWidth,
                                width as f32,
                                self.tr("版心", "Width"),
                                window,
                                cx,
                            )),
                    ),
            )
            .into_any_element()
    }
    #[inline(never)]
    pub(super) fn reader_drawer(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let title = match self.drawer.as_str() {
            "tools" => self.tr("阅读工具箱", "Reading Tools"),
            "companion" => self.tr("防剧透 AI 共读", "Spoiler-Free AI Companion"),
            "tts" => self.tr("微光双轨听书", "Dual-Track Audiobook"),
            "footnote" => self.tr("纸边注脚", "Paper-Margin Footnote"),
            "toc" => self.tr("沿着目录走", "Table of Contents"),
            "search" => self.tr("在书里找一句话", "Search in Book"),
            "highlights" => self.tr("划过的地方", "Highlights"),
            "type" => self.tr("把这一页调舒服", "Typography & Comfort"),
            "bookmarks" => self.tr("留过的记号", "Bookmarks"),
            _ => self.tr("文字的回响", "Text Echoes"),
        };
        let mut content = v_flex()
            .id("reader-drawer")
            .overflow_y_scroll()
            .size_full()
            .p_5()
            .gap_5()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .pb_3()
                    .border_b_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.display_font())
                            .child(title),
                    )
                    .child(self.button_with_icon(
                        self.tr("收起", "Close"),
                        IconName::X,
                        Action::CloseEcho,
                        cx,
                    )),
            );
        match self.drawer.as_str() {
            "tools" => {
                content = content.child(self.drawer_tools(cx));
            }
            "companion" => {
                content = content.child(self.drawer_companion(cx));
            }
            "tts" => {
                content = content.child(self.drawer_tts(cx));
            }
            "footnote" => {
                content = content.child(self.drawer_footnote(cx));
            }
            "toc" => {
                if self.toc.is_empty() {
                    content = content.child(
                        v_flex()
                            .p_5()
                            .gap_3()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(0.62))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                Icon::new(IconName::ListTree)
                                    .size(px(22.))
                                    .text_color(rgb(hex(&t.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_BODY))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.6))
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if self.opened {
                                        self.tr(
                                            "这本书没有提供可读取的目录，可以继续滚动阅读。",
                                            "This book does not contain a chapter outline. You can keep reading smoothly.",
                                        )
                                    } else {
                                        self.tr(
                                            "目录正在整理，书页就绪后会自动出现在这里。",
                                            "Preparing table of contents… it will appear once the pages finish loading.",
                                        )
                                    }),
                            ),
                    );
                } else {
                    for item in &self.toc {
                        content = content.child(
                            v_flex()
                                .w_full()
                                .rounded_lg()
                                .border_b_1()
                                .border_color(self.border_subtle())
                                .child(self.button_with_icon(
                                    &item.label,
                                    IconName::ChevronRight,
                                    Action::Locate(item.href.clone()),
                                    cx,
                                )),
                        );
                    }
                }
            }
            "search" => {
                content = content.child(
                    v_flex()
                        .p_3p5()
                        .gap_3()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.55))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(Input::new(&self.search_input).w_full())
                        .child(
                            self.button_with_icon(
                                if self.searching {
                                    self.tr("正在翻找…", "Searching…")
                                } else {
                                    self.tr("搜索全书", "Search Book")
                                },
                                IconName::Search,
                                Action::SubmitSearch,
                                cx,
                            )
                            .primary()
                            .disabled(self.searching),
                        ),
                );
                if self.searching {
                    content = content.child(
                        div()
                            .p_5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(0.62))
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "一页一页找过去，找到会停在这里。",
                                "Scanning pages quietly; matches will appear here.",
                            )),
                    );
                } else if self.search_results.is_empty() {
                    content = content.child(
                        div()
                            .p_5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(0.62))
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .line_height(relative(1.65))
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "可以搜人物、地点，或只记得的半句话。",
                                "Search for a character, place, or a half-remembered line.",
                            )),
                    );
                } else {
                    content =
                        content.child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    div()
                                        .px_2p5()
                                        .py_0p5()
                                        .rounded_full()
                                        .bg(rgb(hex(&t.accent)).opacity(0.12))
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(if self.locale().is_english() {
                                            format!("{} matches", self.search_results.len())
                                        } else {
                                            format!("找到 {} 处", self.search_results.len())
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr(
                                            "点击直接跳转到对应段落",
                                            "Click to jump to passage",
                                        )),
                                ),
                        );
                    for hit in &self.search_results {
                        let chapter = if hit.chapter.is_empty() {
                            self.tr("书中位置", "Passage").to_owned()
                        } else {
                            hit.chapter.clone()
                        };
                        let excerpt = hit.excerpt.chars().take(86).collect::<String>();
                        content = content.child(
                            v_flex()
                                .w_full()
                                .gap_1p5()
                                .p_3()
                                .rounded_xl()
                                .bg(rgb(hex(&t.background)).opacity(0.56))
                                .border_1()
                                .border_color(self.border_subtle())
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(chapter),
                                )
                                .child(self.button_with_icon(
                                    &excerpt,
                                    IconName::ChevronRight,
                                    Action::Locate(hit.cfi.clone()),
                                    cx,
                                )),
                        );
                    }
                }
            }
            "highlights" => {
                content = content.child(self.drawer_highlights(cx));
            }
            "type" => {
                content = content.child(self.drawer_type(window, cx));
            }
            "bookmarks" => {
                if let Some(b) = self
                    .store
                    .state
                    .books
                    .iter()
                    .find(|b| Some(&b.id) == self.active_book.as_ref())
                {
                    if b.bookmarks.is_empty() {
                        content = content.child(
                            v_flex()
                                .p_5()
                                .gap_3()
                                .rounded_xl()
                                .bg(rgb(hex(&t.background)).opacity(0.62))
                                .border_1()
                                .border_color(self.border_subtle())
                                .child(
                                    Icon::new(IconName::Bookmark)
                                        .size(px(22.))
                                        .text_color(rgb(hex(&t.accent))),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(self.tr(
                                            "读到喜欢的地方，可以留一个记号。",
                                            "Leave a bookmark whenever a page makes you pause.",
                                        )),
                                )
                                .child(
                                    self.button_with_icon(
                                        self.tr("留下当前页书签", "Bookmark This Page"),
                                        IconName::Bookmark,
                                        Action::Bookmark,
                                        cx,
                                    )
                                    .primary(),
                                ),
                        );
                    }
                    for (idx, mark) in b.bookmarks.iter().enumerate() {
                        let cfi = mark.location.cfi.clone();
                        content = content.child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .py_1()
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(self.border_subtle())
                                .child(div().flex_1().min_w_0().child(self.button_with_icon(
                                    &mark.label,
                                    IconName::Bookmark,
                                    Action::Locate(mark.location.cfi.clone()),
                                    cx,
                                )))
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "bookmark-delete-{idx}"
                                    )))
                                    .icon(IconName::Trash)
                                    .ghost()
                                    .size(px(32.))
                                    .rounded_lg()
                                    .text_color(rgb(self.danger_hex()))
                                    .tooltip(self.tr("移除书签", "Delete Bookmark"))
                                    .debug_selector(move || format!("bookmark-delete-{idx}"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.act(Action::DeleteBookmark(cfi.clone()), window, cx)
                                    })),
                                ),
                        );
                    }
                }
            }
            _ => {
                content = content.child(self.drawer_echo(cx));
            }
        }
        content.into_any_element()
    }
    #[inline(never)]
    pub(super) fn drawer_highlights(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let mut list = v_flex().gap_4();
        if let Some(book) = self
            .store
            .state
            .books
            .iter()
            .find(|book| Some(&book.id) == self.active_book.as_ref())
        {
            if book.highlights.is_empty() {
                list = list.child(
                    v_flex()
                        .p_5()
                        .gap_3()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.62))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            Icon::new(IconName::Feather)
                                .size(px(22.))
                                .text_color(rgb(hex(&t.accent))),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .line_height(relative(1.65))
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "选中喜欢的句子后，在悬浮微光条里点任意色点即可直接划线并写下批注。",
                                    "Select any passage and pick a color dot on the floating pill to highlight or add a note.",
                                )),
                        ),
                );
            }
            let en = self.locale().is_english();
            for highlight in book.highlights.iter().rev() {
                let excerpt = highlight.text.chars().take(180).collect::<String>();
                let hl_hex = highlight_color_hex_for(
                    highlight.color.as_deref(),
                    hex(&t.accent),
                    self.is_dark(),
                );
                let hl_label = highlight_color_name_for(highlight.color.as_deref(), en);
                let is_editing =
                    self.highlight_note_target.as_deref() == Some(highlight.id.as_str());
                let mut color_dots = h_flex().gap_1p5().items_center();
                for cid in ["amber", "sage", "rose", "prism"] {
                    let chex = highlight_color_hex_for(Some(cid), hex(&t.accent), self.is_dark());
                    let selected = highlight.color.as_deref() == Some(cid);
                    let hid = highlight.id.clone();
                    color_dots = color_dots.child(
                        div()
                            .id(SharedString::from(format!("hl-dot-{}-{cid}", highlight.id)))
                            .cursor_pointer()
                            .size(px(32.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border_1()
                            .border_color(if selected {
                                rgb(chex)
                            } else {
                                rgb(0x000000).opacity(0.0)
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act(
                                    Action::RecolorHighlight(Box::new((hid.clone(), cid.into()))),
                                    window,
                                    cx,
                                );
                            }))
                            .child(div().size(px(14.)).rounded_full().bg(rgb(chex))),
                    );
                }
                let card_draft = QuoteCardDraft {
                    text: highlight.text.clone(),
                    attribution: format!("《{}》 · {}", book.title, book.author),
                    note: highlight.note.clone(),
                    style: QuoteCardStyle::from_theme_id(&t.id),
                };
                let mut hl_card = v_flex()
                    .w_full()
                    .p_4()
                    .gap_3()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.62))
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
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(rgb(hl_hex).opacity(0.18))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hl_hex))
                                            .child(hl_label),
                                    )
                                    .child(color_dots),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(display_time(&highlight.created_at)),
                            ),
                    )
                    .child(
                        div()
                            .pl_3()
                            .border_l_3()
                            .border_color(rgb(hl_hex))
                            .text_size(px(TEXT_BODY))
                            .font_family(self.display_font())
                            .line_height(relative(1.6))
                            .child(excerpt),
                    );
                if is_editing {
                    let note_chars = self
                        .highlight_note_input
                        .read(cx)
                        .value()
                        .trim()
                        .chars()
                        .count();
                    hl_card = hl_card.child(
                        v_flex()
                            .gap_2()
                            .p_2p5()
                            .rounded_lg()
                            .bg(rgb(hex(&t.paper)).opacity(0.92))
                            .border_1()
                            .border_color(rgb(hl_hex).opacity(0.45))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hl_hex))
                                            .child(self.tr("写下读时批注", "Write Margin Note")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(if note_chars > 1000 {
                                                self.danger_hex()
                                            } else {
                                                hex(&t.muted)
                                            }))
                                            .child(if en {
                                                format!("{note_chars} / 1000 chars")
                                            } else {
                                                format!("{note_chars} / 1000 字")
                                            }),
                                    ),
                            )
                            .child(
                                Textarea::new(&self.highlight_note_input)
                                    .aria_label(self.tr("划线批注", "Highlight Note"))
                                    .w_full(),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        self.button_with_icon(
                                            self.tr("保存批注", "Save Note"),
                                            IconName::Check,
                                            Action::SaveHighlightNote,
                                            cx,
                                        )
                                        .primary(),
                                    )
                                    .child(self.button(
                                        self.tr("取消", "Cancel"),
                                        Action::CancelHighlightNote,
                                        cx,
                                    )),
                            ),
                    );
                } else if let Some(note) =
                    highlight.note.as_deref().filter(|n| !n.trim().is_empty())
                {
                    hl_card = hl_card.child(
                        v_flex()
                            .p_2p5()
                            .gap_1()
                            .rounded_lg()
                            .bg(rgb(hex(&t.paper)).opacity(0.75))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hl_hex))
                                    .child(self.tr("读时批注", "Margin note")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.6))
                                    .text_color(rgb(hex(&t.text)).opacity(0.9))
                                    .child(note.to_owned()),
                            ),
                    );
                }
                hl_card = hl_card.child(
                    h_flex()
                        .gap_1p5()
                        .flex_wrap()
                        .child(self.button(
                            self.tr("回到原文", "Go to Passage"),
                            Action::Locate(highlight.cfi.clone()),
                            cx,
                        ))
                        .child(self.button_with_icon(
                            if highlight.note.is_some() {
                                self.tr("编辑批注", "Edit Note")
                            } else {
                                self.tr("批注", "Add Note")
                            },
                            IconName::PenLine,
                            Action::EditHighlightNote(highlight.id.clone()),
                            cx,
                        ))
                        .child(self.button_with_icon(
                            self.tr("书摘卡", "Quote Card"),
                            IconName::ImageDown,
                            Action::OpenQuoteCard(Box::new(card_draft)),
                            cx,
                        ))
                        .child(self.button(
                            self.tr("删除", "Delete"),
                            Action::DeleteHighlight(highlight.id.clone()),
                            cx,
                        )),
                );
                list = list.child(hl_card);
            }
        }
        list.into_any_element()
    }
    #[inline(never)]
    pub(super) fn drawer_type(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let size = self
            .store
            .state
            .reader_font_size
            .unwrap_or_else(|| self.theme().font_size);
        let leading = self
            .store
            .state
            .reader_line_height
            .unwrap_or_else(|| self.theme().line_height);
        let width = self
            .store
            .state
            .reader_width
            .unwrap_or_else(|| self.theme().width);
        v_flex()
            .gap_4()
            .child(
                v_flex()
                    .p_4()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.background)).opacity(0.62))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        v_flex()
                            .gap_1p5()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_baseline()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("正文字号", "Font size")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(format!("{size:.0} pt")),
                                    ),
                            )
                            .child(self.render_interactive_slider(
                                "reader-slider-size",
                                SliderTarget::ReaderFontSize,
                                size,
                                self.tr("正文字号", "Font size"),
                                window,
                                cx,
                            )),
                    )
                    .child(
                        v_flex()
                            .gap_1p5()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_baseline()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("行距呼吸感", "Line height")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(format!("{leading:.1}")),
                                    ),
                            )
                            .child(self.render_interactive_slider(
                                "reader-slider-leading",
                                SliderTarget::ReaderLineHeight,
                                leading,
                                self.tr("行距呼吸感", "Line height"),
                                window,
                                cx,
                            )),
                    )
                    .child(
                        v_flex()
                            .gap_1p5()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_baseline()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("版心宽度", "Measure")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(format!("{width} px")),
                                    ),
                            )
                            .child(self.render_interactive_slider(
                                "reader-slider-width",
                                SliderTarget::ReaderWidth,
                                width as f32,
                                self.tr("版心宽度", "Measure"),
                                window,
                                cx,
                            )),
                    ),
            )
            .child(self.render_switch_setting_row(
                "reader-warm-filter",
                self.tr("护眼暖光滤镜", "Warm Eye-Care Filter"),
                self.tr(
                    "柔和滤去屏幕冷蓝光，久读不累",
                    "Softens harsh blue light for comfortable night reading",
                ),
                self.store.state.warm_filter,
                Action::ToggleWarmFilter,
                cx,
            ))
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.65))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "调整会立即同步至当前书页，并对之后打开的书保留。",
                        "Changes apply immediately to this page and persist for future books.",
                    )),
            )
            .child(self.button(
                self.tr("恢复主题默认", "Reset to Theme Defaults"),
                Action::ResetTypography,
                cx,
            ))
            .into_any_element()
    }
    #[inline(never)]
    pub(super) fn drawer_echo(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let mut box_el = v_flex().gap_4();
        if let Some(echo) = &self.echo {
            let book_ref = self
                .store
                .state
                .books
                .iter()
                .find(|book| Some(&book.id) == self.active_book.as_ref());
            let already_kept = book_ref.is_some_and(|book| {
                book.highlights
                    .iter()
                    .any(|highlight| highlight.cfi == self.echo_cfi)
            });
            let book_attr = book_ref
                .map(|b| format!("《{}》 · {}", b.title, b.author))
                .unwrap_or_else(|| self.tr("微光阅读", "Glow Reading").to_owned());
            let card_draft = QuoteCardDraft {
                text: self.echo_input.clone(),
                attribution: book_attr,
                note: None,
                style: QuoteCardStyle::from_theme_id(&t.id),
            };
            let mut color_row = h_flex().gap_1p5().items_center();
            for cid in ["amber", "sage", "rose", "prism"] {
                let chex = highlight_color_hex_for(Some(cid), hex(&t.accent), self.is_dark());
                color_row = color_row.child(
                    div()
                        .id(SharedString::from(format!("echo-color-{cid}")))
                        .cursor_pointer()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(chex).opacity(0.45))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::HighlightColor(cid.into()), window, cx);
                        }))
                        .child(div().size(px(14.)).rounded_full().bg(rgb(chex))),
                );
            }
            box_el = box_el.child(
                v_flex()
                    .gap_2()
                    .p_2p5()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.55))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .items_center()
                            .child(
                                self.button_with_icon(
                                    if already_kept {
                                        self.tr("已留下划线", "Highlighted")
                                    } else {
                                        self.tr("留下划线", "Highlight")
                                    },
                                    IconName::Feather,
                                    Action::Highlight,
                                    cx,
                                )
                                .disabled(already_kept),
                            )
                            .child(color_row),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .child(
                                self.button_with_icon(
                                    if self.echo_saved {
                                        self.tr("已存入日记", "Saved to Journal")
                                    } else {
                                        self.tr("存入日记", "Save to Journal")
                                    },
                                    IconName::NotebookPen,
                                    Action::SaveEchoToJournal,
                                    cx,
                                )
                                .disabled(self.echo_saved),
                            )
                            .child(self.button_with_icon(
                                self.tr("书摘卡", "Quote Card"),
                                IconName::ImageDown,
                                Action::OpenQuoteCard(Box::new(card_draft)),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("纸边注脚", "Footnote"),
                                IconName::BookOpen,
                                Action::OpenFootnote(self.echo_input.clone()),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("所有划线", "All Highlights"),
                                IconName::Bookmark,
                                Action::Highlights,
                                cx,
                            )),
                    ),
            );
            // Cross-book local FTS5 personal memory resonance (100% offline & zero cost!)
            if !self.echo_memories.is_empty() {
                let mut mem_card = v_flex()
                    .gap_2p5()
                    .p_3p5()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(if self.is_dark() { 0.68 } else { 0.78 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.32))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if self.locale().is_english() {
                                        format!(
                                            "Cross-Book Memory Recall · {} echoes",
                                            self.echo_memories.len()
                                        )
                                    } else {
                                        format!(
                                            "跨书记忆重逢 · 本地召回 {} 条",
                                            self.echo_memories.len()
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr("SQLite FTS5 离线检索", "Offline SQLite FTS5")),
                            ),
                    );
                for hit in &self.echo_memories {
                    let date = hit.created_at.get(..10).unwrap_or(&hit.created_at);
                    let snippet: String = hit.excerpt.chars().take(74).collect();
                    let label = if hit.kind == "journal" {
                        if self.locale().is_english() {
                            format!("Journal · {date}")
                        } else {
                            format!("手账 · {date}")
                        }
                    } else if self.locale().is_english() {
                        format!("{} · {date}", hit.book_title)
                    } else {
                        format!("《{}》 · {date}", hit.book_title)
                    };
                    mem_card = mem_card.child(
                        v_flex()
                            .p_2p5()
                            .gap_1()
                            .rounded_lg()
                            .bg(rgb(hex(&t.paper)).opacity(0.84))
                            .border_l_2()
                            .border_color(rgb(hex(&t.accent)).opacity(0.65))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.display_font())
                                    .line_height(relative(1.5))
                                    .text_color(rgb(hex(&t.text)).opacity(0.90))
                                    .child(if self.locale().is_english() {
                                        format!("“{snippet}”")
                                    } else {
                                        format!("「{snippet}」")
                                    }),
                            )
                            .when_some(
                                hit.note.as_deref().filter(|n| !n.trim().is_empty()),
                                |this, note| {
                                    this.child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if self.locale().is_english() {
                                                format!("Your note: {note}")
                                            } else {
                                                format!("当时批注：{note}")
                                            }),
                                    )
                                },
                            ),
                    );
                }
                box_el = box_el.child(mem_card);
            }
            box_el = box_el
                .child(
                    v_flex()
                        .gap_2()
                        .p_3()
                        .rounded_xl()
                        .bg(rgb(hex(&t.accent)).opacity(if self.is_dark() { 0.14 } else { 0.09 }))
                        .border_1()
                        .border_color(rgb(hex(&t.accent)).opacity(0.28))
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_2()
                                .child(
                                    self.button_with_icon(
                                        if self.echo_ai_rx.is_some() {
                                            self.tr("正在细读这段文字…", "Reading passage closely…")
                                        } else if !self.echo_memories.is_empty() {
                                            self.tr(
                                                "结合过往记忆 · AI 深度共读",
                                                "Deep AI Reflection with Past Echoes",
                                            )
                                        } else {
                                            self.tr(
                                                "问问微光（AI 深度共读）",
                                                "Ask Glow (AI Deep Reading)",
                                            )
                                        },
                                        IconName::WandSparkles,
                                        Action::AskAiPassage,
                                        cx,
                                    )
                                    .primary()
                                    .disabled(self.echo_ai_rx.is_some()),
                                )
                                .when(self.echo_ai_rx.is_some(), |this| {
                                    this.child(self.button(
                                        self.tr("停止", "Stop"),
                                        Action::CancelAiPassage,
                                        cx,
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .line_height(relative(1.5))
                                .text_color(rgb(hex(&t.muted)))
                                .child(if self.echo_memories.is_empty() {
                                    self.tr(
                                        "手动触发：仅发送本段选文与书名给已配置的 AI 模型，不上传整本书或日记。",
                                        "Manual trigger: sends only this excerpt and title to your configured AI model, never the whole book or journal.",
                                    )
                                } else {
                                    self.tr(
                                        "手动触发：仅发送本段选文与上方召回的少量关联片段，绝不上传整个书库。",
                                        "Manual trigger: sends only this excerpt and the recalled snippets above, never your full library.",
                                    )
                                }),
                        ),
                )
                .child(self.echo_card(echo, &self.echo_input, true, cx));
        }
        box_el.into_any_element()
    }
    #[inline(never)]
    pub(super) fn drawer_footnote(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let mut view = v_flex().gap_4().child(
            v_flex()
                .p_4()
                .gap_2()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.65 } else { 0.76 }))
                .border_l_3()
                .border_color(rgb(hex(&t.accent)))
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.accent)))
                        .child(self.tr("选中的词句", "Selected term")),
                )
                .child(
                    div()
                        .text_size(px(TEXT_HEADING))
                        .font_family(self.display_font())
                        .line_height(relative(1.45))
                        .child(if self.footnote_term.is_empty() {
                            self.tr("尚未选中词句", "No term selected").to_owned()
                        } else {
                            self.footnote_term.clone()
                        }),
                ),
        );
        if let Some(entry) = self.footnote_dict {
            view = view.child(
                v_flex()
                    .p_4()
                    .gap_2p5()
                    .rounded_xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.94))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.32))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_baseline()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .child(entry.headword),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(entry.reading),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .line_height(relative(1.65))
                            .child(entry.brief),
                    )
                    .child(
                        div()
                            .pt_2()
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.6))
                            .text_color(rgb(hex(&t.muted)))
                            .child(entry.literary_note),
                    ),
            );
        } else {
            view = view.child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(rgb(hex(&t.background)).opacity(0.56))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.65))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "离线文学词典暂未收录该词条，可点击下方按钮请求 AI 给出克制的防剧透纸边释义。",
                        "Not found in the offline literary glossary. Click below for a calm, spoiler-free AI margin note.",
                    )),
            );
        }
        if let Some(reply) = &self.footnote_ai_reply {
            view = view.child(self.reply_card(reply));
        }
        view.child(
            h_flex()
                .gap_2()
                .items_center()
                .flex_wrap()
                .child(
                    self.button_with_icon(
                        if self.footnote_ai_rx.is_some() {
                            self.tr("正在生成注脚…", "Generating Footnote…")
                        } else {
                            self.tr("AI 防剧透释义", "Spoiler-Free AI Note")
                        },
                        IconName::WandSparkles,
                        Action::AskAiFootnote,
                        cx,
                    )
                    .primary()
                    .disabled(self.footnote_ai_rx.is_some() || self.footnote_term.is_empty()),
                )
                .child(self.button_with_icon(
                    self.tr("关闭注脚", "Close Footnote"),
                    IconName::X,
                    Action::CloseFootnote,
                    cx,
                )),
        )
        .into_any_element()
    }
    #[inline(never)]
    pub(super) fn echo_card(
        &self,
        echo: &EchoResult,
        input: &str,
        is_passage: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let mut view = v_flex()
            .gap_4()
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .px_2p5()
                                    .py_0p5()
                                    .rounded_full()
                                    .bg(rgb(hex(&t.accent)).opacity(0.14))
                                    .border_1()
                                    .border_color(rgb(hex(&t.accent)).opacity(0.28))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(if echo.demo {
                                        self.tr("示例回响", "Sample Echo")
                                    } else if is_passage {
                                        self.tr("AI 段落共读", "AI Passage Note")
                                    } else {
                                        self.tr("AI 心情回复", "AI Reflection")
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if echo.demo {
                                        self.tr("精选原文 · 预写回复", "Curated Passage · Sample")
                                    } else if is_passage {
                                        self.tr(
                                            "段落深度共读 · 模型生成",
                                            "Deep Passage Reading · Model",
                                        )
                                    } else {
                                        self.tr(
                                            "根据本次文字生成 · 模型",
                                            "Generated from your note · Model",
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .line_height(relative(1.32))
                            .child(if echo.demo {
                                self.tr("这段话，也让我想起", "This reminds me too")
                            } else if is_passage {
                                self.tr("陪你细读这一段", "Reading Closer With You")
                            } else {
                                self.tr("写给此刻的你", "A Note for This Moment")
                            }),
                    ),
            )
            .child(
                v_flex()
                    .p_3p5()
                    .gap_1p5()
                    .rounded_xl()
                    .border_l_3()
                    .border_color(rgb(hex(&t.accent)))
                    .bg(rgb(hex(&t.background)).opacity(0.52))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("你留下的文字", "Your Highlight / Words")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .line_height(relative(1.62))
                            .text_color(rgb(hex(&t.text)).opacity(0.88))
                            .child(input.chars().take(250).collect::<String>()),
                    ),
            );
        for (index, q) in echo.quotes.iter().enumerate() {
            let mut quote = v_flex()
                .p_4()
                .gap_3()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(0.68))
                .border_1()
                .border_color(self.border_subtle());
            quote = quote.child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(TEXT_DISPLAY))
                            .line_height(relative(0.75))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.accent)).opacity(0.75))
                            .child("“"),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("典籍回声", "Literary resonance")),
                    ),
            );
            if q.spoiler && !self.spoilers.contains(&q.id) {
                quote = quote.child(self.button_with_icon(
                    self.tr("可能涉及剧情 · 展开", "May contain spoilers · Reveal"),
                    IconName::ChevronRight,
                    Action::RevealSpoiler(q.id.clone()),
                    cx,
                ));
            } else {
                quote = quote.child(
                    div()
                        .text_size(px(TEXT_HEADING))
                        .font_family(self.display_font())
                        .line_height(relative(1.6))
                        .child(q.text.clone()),
                );
            }
            let source = q.source.clone();
            quote = quote
                .child(div().h(px(1.)).w_full().bg(self.border_subtle()))
                .child(
                    h_flex()
                        .justify_between()
                        .items_end()
                        .gap_2()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(format!("{} ·《{}》", q.author, q.work)),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .line_height(relative(1.5))
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(format!("{} · {}", q.chapter, q.edition)),
                                ),
                        )
                        .child(
                            Button::new(SharedString::from(format!("source-{}", q.id)))
                                .flex_shrink_0()
                                .ghost()
                                .label(self.tr("核对出处", "Verify Source"))
                                .text_color(rgb(hex(&t.accent)))
                                .on_click(move |_, _, cx| cx.open_url(&source)),
                        ),
                );
            view = view.child(quote);
            if index == 0 {
                view = view.child(self.reply_card(&echo.reply));
            }
        }
        if echo.quotes.is_empty() {
            view = view.child(self.reply_card(&echo.reply));
        }
        view.into_any_element()
    }
    pub(super) fn reply_card(&self, reply: &str) -> Div {
        let t = self.theme();
        v_flex()
            .gap_2p5()
            .p_4()
            .rounded_xl()
            .bg(rgb(hex(&t.accent)).opacity(if self.is_dark() { 0.16 } else { 0.11 }))
            .border_1()
            .border_color(rgb(hex(&t.accent)).opacity(0.32))
            .border_l_3()
            .child(
                h_flex().justify_between().items_center().child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            Icon::new(IconName::Feather)
                                .size(px(15.))
                                .text_color(rgb(hex(&t.accent))),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(self.tr("一束微光", "A note for you")),
                        ),
                ),
            )
            .child(
                div()
                    .text_size(px(TEXT_BODY))
                    .font_family(self.ui_font())
                    .line_height(relative(1.72))
                    .child(reply.to_owned()),
            )
    }

    /// WebView2-safe right-side Reader Tools Drawer grouping secondary reading features cleanly.
    pub(super) fn drawer_tools(&self, cx: &Context<Self>) -> Div {
        let t = self.theme();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let is_scrolled = self.store.state.mode == "scrolled";
        let tts_active = self.tts_status.active && !self.tts_status.paused;
        let radio_active = self.radio_status.playing && !self.radio_status.paused;

        let tool_item = |id: &'static str,
                         title: String,
                         desc: String,
                         icon: IconName,
                         active: bool,
                         action: Action,
                         cx: &Context<Self>| {
            div()
                .id(SharedString::from(format!("reader-tool-{id}")))
                .debug_selector(move || id.to_owned())
                .cursor_pointer()
                .w_full()
                .p_3()
                .rounded_xl()
                .bg(if active {
                    rgb(hex(&t.accent)).opacity(if self.is_dark() { 0.22 } else { 0.12 })
                } else {
                    rgb(hex(&t.background)).opacity(if self.is_dark() { 0.85 } else { 0.72 })
                })
                .border_1()
                .border_color(if active {
                    Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                } else {
                    self.border_subtle()
                })
                .hover(|s| {
                    s.bg(self.hover_surface())
                        .border_color(rgb(hex(&t.accent)).opacity(0.55))
                })
                .active(|s| s.bg(self.active_surface()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(action.clone(), window, cx);
                }))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(
                            div()
                                .size(px(32.))
                                .flex_shrink_0()
                                .rounded_lg()
                                .bg(rgb(hex(&t.accent)).opacity(0.14))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(icon)
                                        .size(px(16.))
                                        .text_color(rgb(hex(&t.accent))),
                                ),
                        )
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
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(desc),
                                ),
                        ),
                )
        };

        let mut panel = v_flex()
            .gap_4()
            // Group 1: Companion & Audio
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("共读与伴听", "Companion & audio")),
                    )
                    .child(tool_item(
                        "companion",
                        self.tr("防剧透 AI 共读", "Spoiler-Free AI Companion")
                            .to_owned(),
                        self.tr(
                            "按已读进度生成前情提要与人物图谱",
                            "Recap & character graph without spoilers",
                        )
                        .to_owned(),
                        IconName::WandSparkles,
                        false,
                        Action::ToggleCompanion,
                        cx,
                    ))
                    .child(tool_item(
                        "tts",
                        if tts_active {
                            self.tr("听书中 · 控制面板", "Audiobook Playing").to_owned()
                        } else {
                            self.tr("双轨听书朗读", "Audiobook Reader").to_owned()
                        },
                        self.tr(
                            "离线系统语音或云端/Kokoro 逐句同步",
                            "Offline or custom TTS with sentence sync",
                        )
                        .to_owned(),
                        IconName::AudioLines,
                        tts_active,
                        Action::ToggleTtsDrawer,
                        cx,
                    ))
                    .child(tool_item(
                        "radio",
                        if radio_active {
                            self.tr("深夜电台 · 播放中", "Late-Night FM · On Air")
                                .to_owned()
                        } else {
                            self.tr("深夜电台", "Late-Night FM").to_owned()
                        },
                        self.tr(
                            "前往治愈电台与白噪音调频",
                            "Open ambient radio & local streams",
                        )
                        .to_owned(),
                        IconName::Moon,
                        radio_active,
                        Action::Page(Page::Radio),
                        cx,
                    )),
            )
            // Group 2: Layout, Bookmarks & Focus Timer
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("页面与记号", "Reading mode & marks")),
                    )
                    .child(tool_item(
                        "mode",
                        if is_scrolled {
                            self.tr(
                                "阅读方式：连续滚动（点此切翻页）",
                                "Mode: Scroll (Switch to Paged)",
                            )
                            .to_owned()
                        } else {
                            self.tr(
                                "阅读方式：分页翻阅（点此切滚动）",
                                "Mode: Paged (Switch to Scroll)",
                            )
                            .to_owned()
                        },
                        self.tr(
                            "随时在瀑布流滚动与仿真分栏翻页间切换",
                            "Switch between continuous scroll and paged",
                        )
                        .to_owned(),
                        if is_scrolled {
                            IconName::ScrollText
                        } else {
                            IconName::Columns2
                        },
                        false,
                        Action::Mode,
                        cx,
                    ))
                    .child(tool_item(
                        "bookmarks",
                        self.tr("查看全部书签", "View Bookmarks").to_owned(),
                        self.tr(
                            "管理与快速跳转本书留下的书签",
                            "Jump to saved reading marks",
                        )
                        .to_owned(),
                        IconName::Bookmark,
                        false,
                        Action::Bookmarks,
                        cx,
                    ))
                    .child(tool_item(
                        "timer",
                        self.tr("静读计时器", "Quiet Focus Timer").to_owned(),
                        self.tr(
                            "设定专注时长与睡前柔缓熄灯",
                            "Set quiet session timer & gentle fade",
                        )
                        .to_owned(),
                        IconName::Timer,
                        self.focus_timer_started.is_some(),
                        Action::ToggleTimerPicker,
                        cx,
                    )),
            );

        if let Some(active_id) = self.active_book.clone() {
            panel = panel.child(
                v_flex()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("纪念与文档", "Ceremony & format")),
                    )
                    .child(tool_item(
                        "finish",
                        self.tr("完读仪式与纪念票根", "Completion Ceremony")
                            .to_owned(),
                        self.tr(
                            "生成高清完读票根 PNG 与私人完读信",
                            "Generate completion ticket & reflection",
                        )
                        .to_owned(),
                        IconName::Bookmark,
                        false,
                        Action::OpenCompletionModal(active_id),
                        cx,
                    )),
            );
        }

        if book.is_some_and(|b| b.format == "txt") {
            panel = panel.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .pt_1()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("TXT 文本编码：", "TXT Encoding:")),
                    )
                    .child(
                        self.button("UTF-8", Action::Encoding("UTF-8".into()), cx)
                            .outline(),
                    )
                    .child(
                        self.button("GB18030", Action::Encoding("GB18030".into()), cx)
                            .outline(),
                    ),
            );
        }

        panel
    }
}
