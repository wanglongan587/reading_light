use super::*;

impl ReadingApp {
    pub(super) fn book_away_over_72h_at(
        book: &glow_core::Book,
        now_utc: time::OffsetDateTime,
    ) -> bool {
        let Some(raw) = book
            .updated_at
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return false;
        };
        let Ok(last_read) =
            time::OffsetDateTime::parse(raw, &time::format_description::well_known::Rfc3339)
        else {
            return false;
        };
        let elapsed = now_utc - last_read;
        elapsed > time::Duration::hours(72)
    }

    pub(super) fn is_reunion_eligible(&self, book: &glow_core::Book) -> bool {
        let resumable = book
            .location
            .as_ref()
            .is_some_and(|l| !l.cfi.trim().is_empty())
            || book.progress.unwrap_or(0.0) > 0.0;
        let unfinished = book.finished_at.is_none()
            && book.completion_ticket_no.is_none()
            && book.shelf_status.as_deref() != Some("finished");
        if !resumable || !unfinished {
            return false;
        }
        if self
            .spoilers
            .contains(&format!("__reunion_manual:{}", book.id))
            || self
                .spoilers
                .contains(&format!("__reunion_eligible:{}", book.id))
        {
            return true;
        }
        if self
            .spoilers
            .contains(&format!("__reunion_checked:{}", book.id))
        {
            return false;
        }
        Self::book_away_over_72h_at(book, self.app_utc_now())
    }

    pub(super) fn shared_memory_terms(
        passage: &str,
        excerpt: &str,
        note: Option<&str>,
    ) -> Vec<String> {
        const ZH_STOP: &[&str] = &[
            "一个", "我们", "自己", "什么", "没有", "可以", "已经", "不是", "但是", "因为", "所以",
            "这样", "那样", "如果", "时候", "这里", "那里", "这个", "那个", "他们", "她们", "它们",
            "这些", "那些", "一种", "一下", "一直", "只是", "就是", "还是",
        ];
        const EN_STOP: &[&str] = &[
            "the", "and", "for", "that", "with", "this", "from", "have", "were", "been", "into",
            "your", "they", "them", "their", "what", "when", "where", "which", "about", "would",
            "could", "should", "there", "here", "then", "than", "some", "very", "just",
        ];
        let is_cjk = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c);
        let target_raw = match note {
            Some(n) if !n.trim().is_empty() => format!("{excerpt} {n}"),
            _ => excerpt.to_owned(),
        };
        let target_lower = target_raw.to_ascii_lowercase();
        let mut found = Vec::new();
        let mut seen = HashSet::new();

        // 1. CJK meaningful >=2-char bigrams
        let chars: Vec<char> = passage.chars().collect();
        for w in chars.windows(2) {
            if is_cjk(w[0]) && is_cjk(w[1]) {
                let bigram: String = w.iter().collect();
                if !ZH_STOP.contains(&bigram.as_str())
                    && target_raw.contains(&bigram)
                    && seen.insert(bigram.clone())
                {
                    found.push(bigram);
                    if found.len() >= 3 {
                        return found;
                    }
                }
            }
        }

        // 2. Meaningful Latin words (>=3 chars)
        let target_words: HashSet<String> = target_lower
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| w.len() >= 3)
            .map(str::to_owned)
            .collect();
        for word in passage
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| w.len() >= 3 && !EN_STOP.contains(w))
        {
            if target_words.contains(word) && seen.insert(word.to_owned()) {
                found.push(word.to_owned());
                if found.len() >= 3 {
                    break;
                }
            }
        }
        found
    }

    pub(super) fn resolve_memory_jump_target(&self, hit: &MemoryHit) -> Option<(String, String)> {
        if hit.kind == "highlight" {
            let target_book_id = hit.book_id.as_deref()?;
            let book = self
                .store
                .state
                .books
                .iter()
                .find(|b| b.id == target_book_id)?;
            let hl = book
                .highlights
                .iter()
                .find(|h| h.id == hit.entry_id)
                .or_else(|| {
                    book.highlights
                        .iter()
                        .find(|h| h.text.trim() == hit.excerpt.trim())
                })?;
            if glow_core::model::valid_cfi(&hl.cfi) {
                return Some((book.id.clone(), hl.cfi.clone()));
            }
            return None;
        }
        if hit.kind == "journal" && !self.store.state.journal_locked {
            let entry = self
                .store
                .state
                .journal
                .iter()
                .find(|e| e.id == hit.entry_id)?;
            if let Some(loc) = entry.location.as_ref()
                && glow_core::model::valid_cfi(&loc.cfi)
                && self.store.state.books.iter().any(|b| b.id == loc.book_id)
            {
                return Some((loc.book_id.clone(), loc.cfi.clone()));
            }
        }
        None
    }

    pub(super) fn reader_stage_backdrop(&self) -> AnyElement {
        let t = self.theme();
        // 模态（氛围浮层 / 命令面板 / 确认 …）打开时，原生 EPUB WebView 必须让位给 GPUI 浮层
        // （`mod.rs` 的 `visible` 会 `view.hide()`），底下不能露出加载骨架与「正在铺开书页…」——
        // 那会谎称正文正在重载。模态期间只给一层素纸，不出现任何骨架 / 占位。
        //
        // 已知限制（未修，见 docs/review/round4-fix-report.md）：WebView2 是父窗口上的原生子窗口，
        // GPUI 浮层画不到它上面，所以模态期间正文本身不可见；关闭模态后 WebView 直接 `show()`，
        // DOM、滚动位置与 CFI 原样保留（不重载、不闪）。
        if self.active_modal.is_some() {
            return div()
                .id("reader-stage-covered")
                .debug_selector(|| "reader-stage-covered".into())
                .absolute()
                .size_full()
                .bg(rgb(hex(&t.paper)))
                .into_any_element();
        }
        let is_dark = self.is_dark();
        let book = self
            .store
            .state
            .books
            .iter()
            .find(|b| Some(&b.id) == self.active_book.as_ref());
        let chapter = book
            .and_then(|b| b.chapter.as_deref())
            .filter(|c| !c.trim().is_empty());
        let font_size = self
            .store
            .state
            .reader_font_size
            .unwrap_or(t.font_size)
            .clamp(16.0, 32.0);
        let leading = self
            .store
            .state
            .reader_line_height
            .unwrap_or(t.line_height)
            .clamp(1.5, 2.2);
        let width = self
            .store
            .state
            .reader_width
            .unwrap_or(t.width)
            .clamp(540, 820) as f32;
        let skel_bg = rgb(hex(&t.text)).opacity(if is_dark { 0.10 } else { 0.07 });
        let skeleton_line = |ratio: f32, h_px: f32| {
            div()
                .w(relative(ratio))
                .h(px(h_px))
                .rounded_full()
                .bg(skel_bg)
        };
        let line_gap = px((leading * 4.5).clamp(6.0, 12.0));
        let bar_h = px((font_size * 0.52).clamp(9.0, 14.0));
        let skeleton_body = v_flex()
            .id("reader-loading-skeleton")
            .debug_selector(|| "reader-loading-skeleton".into())
            .gap(line_gap)
            .child(skeleton_line(0.95, f32::from(bar_h)))
            .child(skeleton_line(0.90, f32::from(bar_h)))
            .child(skeleton_line(0.78, f32::from(bar_h)))
            .child(div().h(px(10.)))
            .child(skeleton_line(0.94, f32::from(bar_h)))
            .child(skeleton_line(0.86, f32::from(bar_h)))
            .child(skeleton_line(0.64, f32::from(bar_h)));
        v_flex()
            .absolute()
            .size_full()
            .items_center()
            .justify_center()
            .px_6()
            .py_6()
            .bg(rgb(hex(&t.paper)))
            .child(
                v_flex()
                    .w(px(width))
                    .max_w_full()
                    .gap_4()
                    .when_some(chapter, |this, ch| {
                        this.child(
                            div()
                                .text_size(px(TEXT_HEADING))
                                .font_family(self.editorial_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(ch.to_owned()),
                        )
                    })
                    .child(skeleton_body)
                    .child(
                        div()
                            .pt_2()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if self.opened {
                                ""
                            } else {
                                self.tr("正在铺开书页…", "Opening page…")
                            }),
                    ),
            )
            .into_any_element()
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
        let echo_open = self.drawer == "echo";
        let tools_expanded = !echo_open
            && (self.spoilers.contains("__reader_tools_open")
                || self.zen_reveal_top
                || (!self.drawer.is_empty() && self.drawer != "echo"));
        let chrome_opacity = if echo_open { 0.84 } else { 1.0 };

        // Default quiet header: Return to Study + Book Title / Chapter + on-demand Tools trigger
        let header_meta = match chapter {
            Some(ch) => format!("{title}  ·  {ch}"),
            None => title.to_owned(),
        };
        let quiet_header = h_flex()
            .id("reader-header")
            .debug_selector(|| "reader-header".into())
            .relative()
            .h(px(40.))
            .px_4()
            .gap_3()
            .items_center()
            .justify_between()
            .bg(rgb(hex(&t.paper)))
            .border_b_1()
            .border_color(self.border_subtle())
            .opacity(chrome_opacity)
            .child(self.button_with_icon(
                self.tr("返回书房", "Study"),
                IconName::ChevronLeft,
                Action::Page(Page::Shelf),
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_center()
                    .text_size(px(TEXT_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .text_ellipsis()
                    .child(header_meta),
            )
            .child(
                self.button_with_icon(
                    if tools_expanded {
                        self.tr("收起工具", "Hide Tools")
                    } else {
                        self.tr("工具", "Tools")
                    },
                    IconName::Settings2,
                    Action::RevealSpoiler("__reader_tools_toggle".into()),
                    cx,
                )
                .toggled(tools_expanded)
                .debug_selector(|| "reader-tools-trigger".into()),
            );

        // On-demand top edge tools bar (TOC, Search Ctrl+F, Typography, Highlights, TTS, Companion, Focus, More)
        let top_tools_bar = h_flex()
            .id("reader-top-tools-bar")
            .debug_selector(|| "reader-top-tools-bar".into())
            .w_full()
            .px_4()
            .py_1p5()
            .gap_1()
            .flex_wrap()
            .items_center()
            .justify_center()
            .bg(rgb(hex(&t.paper)))
            .border_b_1()
            .border_color(self.border_subtle())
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
                    self.tr("划线", "Highlights"),
                    IconName::Feather,
                    Action::Highlights,
                    cx,
                )
                .toggled(self.drawer == "highlights"),
            )
            .child(
                self.button_with_icon(
                    if tts_live {
                        self.tr("听书中", "Listening")
                    } else {
                        self.tr("听书", "Audio")
                    },
                    IconName::AudioLines,
                    Action::ToggleTtsDrawer,
                    cx,
                )
                .toggled(self.drawer == "tts" || tts_live),
            )
            .child(
                self.button_with_icon(
                    self.tr("伴读", "Companion"),
                    IconName::WandSparkles,
                    Action::ToggleCompanion,
                    cx,
                )
                .toggled(self.drawer == "companion"),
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
                    self.tr("更多", "More"),
                    IconName::Bookmark,
                    Action::ToggleReaderTools,
                    cx,
                )
                .toggled(matches!(self.drawer.as_str(), "tools" | "bookmarks")),
            );

        let narrow = self.is_narrow_reader(window);
        let narrow_type_sheet = narrow && self.drawer == "type";
        let echo_side_by_side = echo_open && self.echo_side_by_side(window);
        let echo_bottom = echo_open && !echo_side_by_side;
        let show_stage = self.drawer.is_empty() || !narrow || narrow_type_sheet || echo_open;
        let mut stage_wrap_opt = if show_stage {
            let mut stage_wrap = div()
                .id("reader-stage-wrap")
                .debug_selector(|| "reader-stage-wrap".into())
                .relative()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(self.reader_stage_backdrop());
            if echo_bottom {
                stage_wrap = stage_wrap.w_full();
            } else {
                stage_wrap = stage_wrap.h_full();
            }
            if let Some(view) = &self.webview {
                stage_wrap = stage_wrap.child(view.clone());
            }
            Some(stage_wrap)
        } else {
            None
        };
        let drawer_fade = if t.reduced_motion || cfg!(test) || self.is_smoke() {
            1.0
        } else {
            let raw = (self.drawer_opened_at.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
            0.86 + 0.14 * (1.0 - (1.0 - raw).powi(3))
        };
        let body = if echo_bottom {
            // Tier 2 narrow layout (W < 916px): keep reader stage visible above and dock
            // right-aligned <=300px echo slip below with max 40% available height & independent scroll.
            let slip = div()
                .id("echo-margin-slip")
                .debug_selector(|| "echo-margin-slip".into())
                .h_full()
                .min_h_0()
                .w(px(300.))
                .max_w_full()
                .flex_shrink_0()
                .opacity(drawer_fade)
                .bg(rgb(hex(&t.paper)))
                .border_l_1()
                .border_t_1()
                .border_color(self.border_subtle())
                .child(self.reader_drawer(window, cx));
            let slip_dock = h_flex()
                .id("echo-bottom-dock")
                .w_full()
                .h(relative(0.40))
                .min_h_0()
                .flex_shrink_0()
                .justify_end()
                .bg(rgb(hex(&t.paper)))
                .child(slip);
            let mut col = v_flex().flex_1().min_h_0().w_full().bg(rgb(hex(&t.paper)));
            if let Some(stage_wrap) = stage_wrap_opt.take() {
                col = col.child(stage_wrap);
            }
            col.child(slip_dock)
        } else {
            let mut row = h_flex().flex_1().min_h_0().w_full().bg(rgb(hex(&t.paper)));
            if echo_side_by_side {
                row = row.gap(px(16.));
            }
            if let Some(stage_wrap) = stage_wrap_opt.take() {
                row = row.child(stage_wrap);
            }
            if !self.drawer.is_empty() && !narrow_type_sheet {
                if echo_side_by_side {
                    // Tier 2 side-by-side (W >= 916px): reader >= 600px, 16px gap, 300px margin slip.
                    let slip = div()
                        .id("echo-margin-slip")
                        .debug_selector(|| "echo-margin-slip".into())
                        .h_full()
                        .min_h_0()
                        .w(px(300.))
                        .max_w_full()
                        .flex_shrink_0()
                        .opacity(drawer_fade)
                        .bg(rgb(hex(&t.paper)))
                        .border_l_1()
                        .border_color(self.border_subtle())
                        .child(self.reader_drawer(window, cx));
                    row = row.child(slip);
                } else {
                    let panel = div().h_full().min_h_0().opacity(drawer_fade);
                    let panel = if narrow {
                        panel.flex_1().min_w_0().bg(self.card_surface())
                    } else {
                        panel
                            .w(px(356.))
                            .flex_shrink_0()
                            .bg(self.card_surface())
                            .border_l_1()
                            .border_color(self.border_subtle())
                    };
                    row = row.child(panel.child(self.reader_drawer(window, cx)));
                }
            }
            row
        };
        // Subtle borderless footer: Prev/Next + single tabular-nums percentage progress + quiet bookmark (NO pixel pet!)
        let mut bottom = h_flex()
            .id("reader-footer")
            .debug_selector(|| "reader-footer".into())
            .h(px(38.))
            .px_4()
            .gap_2()
            .items_center()
            .bg(rgb(hex(&t.paper)))
            .border_t_1()
            .border_color(self.border_subtle())
            .opacity(chrome_opacity)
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
                div()
                    .id("reader-footer-progress")
                    .debug_selector(|| "reader-footer-progress".into())
                    .min_w(px(44.))
                    .text_center()
                    .text_size(px(TEXT_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(if progress >= 0.9999 {
                        "100%".to_owned()
                    } else {
                        format!("{}%", (progress * 100.0).round().min(99.0) as u32)
                    }),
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
        let inline_completion_book = book.and_then(|active| {
            (self.inline_completion_book_id().as_deref() == Some(active.id.as_str()))
                .then_some(active.id.as_str())
        });
        let reunion_visible = show_top
            && !self.focus_mode
            && !self.reunion_dismissed
            && inline_completion_book.is_none()
            && self.drawer != "companion"
            && book.is_some_and(|active_book| self.is_reunion_eligible(active_book));
        let mut stage = v_flex().relative().size_full().bg(rgb(hex(&t.paper)));
        if show_top {
            stage = stage.child(quiet_header);
            if tools_expanded {
                stage = stage.child(top_tools_bar);
            }
        }
        // Quiet, collapsible plain-paper spoiler-free reunion slip at top of chapter (away > 72h)
        if reunion_visible && let Some(active_book) = book {
            let preview = self
                .shelf_excerpt_cache
                .as_ref()
                .filter(|entry| entry.book_id == active_book.id);
            let verified = preview.and_then(|entry| entry.context.as_ref());
            let pct = verified
                .map(|ctx| ctx.progress_percent as u32)
                .unwrap_or_else(|| (active_book.progress.unwrap_or(0.0) * 100.0).floor() as u32);
            let reunion_hint = verified
                .filter(|ctx| ctx.total_read_chars > 0)
                .and_then(|ctx| {
                    self.validated_companion_cache_for_book(active_book, ctx)
                        .map(|c| c.resume_moment.trim().to_owned())
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            preview
                                .and_then(|entry| entry.latest)
                                .and_then(|index| active_book.highlights.get(index))
                                .map(|h| {
                                    let quote: String = h.text.chars().take(42).collect();
                                    if self.locale().is_english() {
                                        format!("Last highlight: “{quote}”")
                                    } else {
                                        format!("上次划下的句子：「{quote}」")
                                    }
                                })
                        })
                })
                .unwrap_or_else(|| {
                    let ch = verified
                        .map(|ctx| ctx.cutoff_chapter_title.as_str())
                        .or(chapter)
                        .unwrap_or_else(|| self.tr("上次停下的页面", "your last page"));
                    if self.locale().is_english() {
                        format!("Last read at {ch} ({pct}%). Spoiler-free recap available.")
                    } else {
                        format!("上次停在 {ch}（已读 {pct}%），可查看不剧透的前情提要。")
                    }
                });
            stage = stage.child(
                h_flex()
                    .id("reunion-banner")
                    .debug_selector(|| "reunion-banner".into())
                    .px_5()
                    .py_2()
                    .gap_3()
                    .items_center()
                    .justify_between()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.44 } else { 0.52 }))
                    .border_b_1()
                    .border_color(self.border_subtle())
                    .border_l_2()
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2p5()
                            .items_center()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(self.tr("久别重逢", "Welcome Back")),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_ellipsis()
                                    .text_color(rgb(hex(&t.text)).opacity(0.86))
                                    .child(reunion_hint),
                            ),
                    )
                    .child(
                        h_flex()
                            .flex_shrink_0()
                            .gap_1p5()
                            .items_center()
                            .child(self.button_with_icon(
                                self.tr("前情唤醒", "Story Recap"),
                                IconName::BookOpen,
                                Action::ToggleCompanion,
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("收起前情", "Dismiss"),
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
        // Inline End-of-Book Closing Paper Slip (strictly outside WebView rect; one slip at a time)
        if !self.focus_mode && !narrow_type_sheet {
            if !self.store.state.journal_locked
                && let Some(closing_book_id) = inline_completion_book
            {
                stage =
                    stage.child(
                        div()
                            .id("reader-inline-completion")
                            .debug_selector(|| "reader-inline-completion".into())
                            .w_full()
                            .max_h(px(372.))
                            .overflow_y_scroll()
                            .flex_shrink_0()
                            .px_6()
                            .py_4()
                            .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.72 } else { 0.80 }))
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .child(div().w_full().max_w(px(720.)).mx_auto().child(
                                self.render_completion_ritual_panel(closing_book_id, true, cx),
                            )),
                    );
            } else if !reunion_visible
                && let Some(active_book) = book
                && self.session_end_reached_book.as_deref() == Some(active_book.id.as_str())
                && active_book.location.is_some()
                && active_book.progress.is_some_and(|p| p >= 0.9999)
                && !self
                    .spoilers
                    .contains(&format!("__closing_dismissed:{}", active_book.id))
            {
                let book_id_open = active_book.id.clone();
                let book_id_dismiss = active_book.id.clone();
                let dismiss_id = SharedString::from("reader-close-book-dismiss");
                #[cfg(all(test, feature = "ui-test"))]
                self.record_rendered_button_id(dismiss_id.as_ref());
                stage = stage.child(
                    h_flex()
                        .id("reader-closing-slip")
                        .debug_selector(|| "reader-closing-slip".into())
                        .w_full()
                        .flex_shrink_0()
                        .px_6()
                        .py_3()
                        .gap_3()
                        .items_center()
                        .justify_between()
                        .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.48 } else { 0.56 }))
                        .border_t_1()
                        .border_color(self.border_subtle())
                        .child(
                            h_flex()
                                .gap_2p5()
                                .items_center()
                                .child(
                                    Icon::new(IconName::Feather)
                                        .size(px(14.))
                                        .text_color(rgb(hex(&t.accent))),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.editorial_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(self.tr(
                                            "读到全书末页了，合上书前留下一句话吧。",
                                            "You reached the final page. Leave a line before closing the book.",
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_1p5()
                                .items_center()
                                .child(
                                    self.button_with_icon_id(
                                        "reader-close-book-open",
                                        self.tr("合上书，留一句话", "Close the Book"),
                                        IconName::Bookmark,
                                        Action::OpenCompletionModal(book_id_open),
                                        cx,
                                    )
                                    .primary()
                                    .debug_selector(|| "reader-close-book-open".into()),
                                )
                                .child(
                                    Button::new(dismiss_id)
                                        .ghost()
                                        .icon(IconName::X)
                                        .font_family(self.ui_font())
                                        .text_size(px(TEXT_SM))
                                        .label(self.tr("暂不", "Later"))
                                        .debug_selector(|| "reader-close-book-dismiss".into())
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.spoilers.insert(format!(
                                                "__closing_dismissed:{book_id_dismiss}"
                                            ));
                                            cx.notify();
                                        })),
                                ),
                        ),
                );
            }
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
        let size = self.effective_reader_font_size();
        let leading = self.effective_reader_line_height();
        let width = self.effective_reader_width();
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
            _ => self.tr("夹书旧纸条", "Margin Slip"),
        };
        let is_echo = self.drawer == "echo";
        let mut content = v_flex()
            .id("reader-drawer")
            .overflow_y_scroll()
            .overflow_x_hidden()
            .size_full()
            .w_full()
            .min_w_0()
            .p(if is_echo { px(16.) } else { px(20.) })
            .gap(if is_echo { px(14.) } else { px(18.) })
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .pb_2p5()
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
                    let total = self.search_results.len();
                    content =
                        content.child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .id("search-result-count")
                                        .debug_selector(|| "search-result-count".into())
                                        .text_size(px(TEXT_SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(if self.locale().is_english() {
                                            format!("{total} results")
                                        } else {
                                            format!("共 {total} 条")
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
                    let query = self.search_query.clone();
                    for (group_idx, (chapter, hit_indices)) in
                        group_search_hits_by_chapter(&self.search_results)
                            .into_iter()
                            .enumerate()
                    {
                        let chapter_label = if chapter.trim().is_empty() {
                            self.tr("书中位置", "Passage").to_owned()
                        } else {
                            chapter
                        };
                        let mut group = v_flex()
                            .id(SharedString::from(format!("search-group-{group_idx}")))
                            .debug_selector(move || format!("search-group-{group_idx}"))
                            .w_full()
                            .min_w_0()
                            .gap_0()
                            .child(
                                div()
                                    .w_full()
                                    .pt_2()
                                    .pb_1()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .text_ellipsis()
                                    .child(chapter_label),
                            );
                        for idx in hit_indices {
                            let hit = &self.search_results[idx];
                            let excerpt = search_result_excerpt(&hit.excerpt, &query);
                            let segments = split_excerpt_by_query(&excerpt, &query);
                            let aria_excerpt = excerpt.clone();
                            let cfi = hit.cfi.clone();
                            let cfi_for_key = cfi.clone();
                            let pulse_query = query.clone();
                            let pulse_query_for_key = query.clone();
                            let mut text = div()
                                .w_full()
                                .min_w_0()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.display_font())
                                .line_height(relative(1.6))
                                .text_color(rgb(hex(&t.text)));
                            for (piece, matched) in segments {
                                text = text.child(
                                    div()
                                        .when(matched, |el| {
                                            el.font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(hex(&t.accent)))
                                        })
                                        .child(piece),
                                );
                            }
                            group = group.child(
                                div()
                                    .id(SharedString::from(format!("search-hit-{idx}")))
                                    .debug_selector(move || format!("search-hit-{idx}"))
                                    .role(Role::Button)
                                    .aria_label(aria_excerpt)
                                    .tab_index(0)
                                    .cursor_pointer()
                                    .w_full()
                                    .min_w_0()
                                    .px_2()
                                    .py_2()
                                    // 条目之间只用一条 12% 结构线分隔，不做嵌套描边卡片。
                                    .border_b_1()
                                    .border_color(self.border_subtle())
                                    .hover(|style| style.bg(self.hover_surface()))
                                    .focus_visible(|style| style.border_color(rgb(hex(&t.accent))))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.act_locate_with_pulse(
                                            cfi.clone(),
                                            Some(pulse_query.clone()),
                                            window,
                                            cx,
                                        );
                                    }))
                                    .on_key_down(cx.listener(
                                        move |this, event: &KeyDownEvent, window, cx| {
                                            if matches!(
                                                event.keystroke.key.as_str(),
                                                "enter" | "space"
                                            ) {
                                                this.act_locate_with_pulse(
                                                    cfi_for_key.clone(),
                                                    Some(pulse_query_for_key.clone()),
                                                    window,
                                                    cx,
                                                );
                                                cx.stop_propagation();
                                            }
                                        },
                                    ))
                                    .child(text),
                            );
                        }
                        content = content.child(group);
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
                        // 书签只存标签与位置：脉冲取落在同一位置上的划线原文，没有则不带脉冲。
                        let jump_cfi = mark.location.cfi.clone();
                        let jump_pulse = actions::bookmark_pulse_text(b, &mark.location.cfi);
                        let jump_id = SharedString::from(format!("bookmark-jump-{idx}"));
                        #[cfg(all(test, feature = "ui-test"))]
                        self.record_rendered_button_id(jump_id.as_ref());
                        let jump_button = Button::new(jump_id)
                            .label(mark.label.clone())
                            .icon(IconName::Bookmark)
                            .ghost()
                            .font_family(self.ui_font())
                            .text_size(px(TEXT_BODY))
                            .disabled(self.busy)
                            .debug_selector({
                                let label = mark.label.clone();
                                move || label.clone()
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.act_locate_with_pulse(
                                    jump_cfi.clone(),
                                    jump_pulse.clone(),
                                    window,
                                    cx,
                                )
                            }));
                        content = content.child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .py_1()
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(self.border_subtle())
                                .child(div().flex_1().min_w_0().child(jump_button))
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
            for (idx, highlight) in book.highlights.iter().rev().enumerate() {
                let excerpt = highlight.text.chars().take(180).collect::<String>();
                let hl_hex = highlight_color_hex_for(
                    highlight.color.as_deref(),
                    hex(&t.accent),
                    self.is_dark(),
                );
                let hl_label = highlight_color_name_for(highlight.color.as_deref(), en);
                let is_editing =
                    self.highlight_note_target.as_deref() == Some(highlight.id.as_str());
                let mut color_dots = h_flex()
                    .gap_1p5()
                    .flex_wrap()
                    .items_center()
                    .flex_shrink_0();
                for cid in ["amber", "sage", "rose", "prism"] {
                    let chex = highlight_color_hex_for(Some(cid), hex(&t.accent), self.is_dark());
                    let selected = highlight.color.as_deref() == Some(cid);
                    let dot_name = highlight_color_name_for(Some(cid), en);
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
                            .tooltip(move |window, cx| {
                                gpui_kit::component::tooltip::Tooltip::new(dot_name)
                                    .build(window, cx)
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
                let card_draft = QuoteCardDraft::from_active_theme(
                    t,
                    highlight.text.clone(),
                    if self.locale().is_english() {
                        format!("{} · {}", book.title, book.author)
                    } else {
                        format!("《{}》 · {}", book.title, book.author)
                    },
                    highlight.note.clone(),
                    self.locale().is_english(),
                );
                let mut hl_card =
                    v_flex()
                        .id(SharedString::from(format!("highlight-card-{idx}")))
                        .debug_selector(move || format!("highlight-card-{idx}"))
                        .w_full()
                        .min_w_0()
                        .p_4()
                        .gap_3()
                        .rounded_xl()
                        .bg(rgb(hex(&t.background)).opacity(0.62))
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap_1p5()
                                .child(
                                    h_flex()
                                        .w_full()
                                        .min_w_0()
                                        .flex_wrap()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .debug_selector(move || {
                                                    format!("highlight-color-label-{idx}")
                                                })
                                                .flex_shrink_0()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(rgb(hl_hex).opacity(0.18))
                                                .text_size(px(TEXT_SM))
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hl_hex))
                                                .child(hl_label),
                                        )
                                        .child(color_dots.debug_selector(move || {
                                            format!("highlight-dots-{idx}")
                                        })),
                                )
                                .child(
                                    div()
                                        .debug_selector(move || format!("highlight-time-{idx}"))
                                        .w_full()
                                        .min_w_0()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(display_time(&highlight.created_at)),
                                ),
                        )
                        .child(
                            div()
                                .debug_selector(move || format!("highlight-excerpt-{idx}"))
                                .w_full()
                                .min_w_0()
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
                let has_note = highlight
                    .note
                    .as_deref()
                    .is_some_and(|n| !n.trim().is_empty());
                let mut actions_row = h_flex()
                    .debug_selector(move || format!("highlight-actions-{idx}"))
                    .w_full()
                    .min_w_0()
                    .gap_1p5()
                    .flex_wrap()
                    .child(self.button(
                        self.tr("回到原文", "Go to Passage"),
                        Action::Locate(highlight.cfi.clone()),
                        cx,
                    ))
                    .child(self.button_with_icon(
                        if has_note {
                            self.tr("编辑批注", "Edit Note")
                        } else {
                            self.tr("批注", "Add Note")
                        },
                        IconName::PenLine,
                        Action::EditHighlightNote(highlight.id.clone()),
                        cx,
                    ));
                if has_note {
                    actions_row = actions_row.child(
                        self.button(
                            self.tr("删除批注", "Delete Note"),
                            Action::ClearHighlightNote(highlight.id.clone()),
                            cx,
                        )
                        .debug_selector(move || format!("highlight-clear-note-{idx}")),
                    );
                }
                actions_row = actions_row
                    .child(self.button_with_icon(
                        self.tr("书摘卡", "Quote Card"),
                        IconName::ImageDown,
                        Action::OpenQuoteCard(Box::new(card_draft)),
                        cx,
                    ))
                    .child(
                        self.button(
                            self.tr("删除", "Delete"),
                            Action::DeleteHighlight(highlight.id.clone()),
                            cx,
                        )
                        .debug_selector(move || format!("highlight-delete-{idx}")),
                    );
                hl_card = hl_card.child(actions_row);
                list = list.child(hl_card);
            }
        }
        list.into_any_element()
    }
    #[inline(never)]
    pub(super) fn drawer_type(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let size = self.effective_reader_font_size();
        let leading = self.effective_reader_line_height();
        let width = self.effective_reader_width();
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
        let en = self.locale().is_english();
        let is_dark = self.is_dark();
        let mut box_el = v_flex().gap_3p5();
        if let Some(echo) = &self.echo {
            let book_ref = self
                .store
                .state
                .books
                .iter()
                .find(|book| Some(&book.id) == self.active_book.as_ref());
            let existing_hl = book_ref.and_then(|book| {
                book.highlights
                    .iter()
                    .find(|highlight| highlight.cfi == self.echo_cfi)
            });
            let already_kept = existing_hl.is_some();
            let book_attr = book_ref
                .map(|b| {
                    if en {
                        format!("{} · {}", b.title, b.author)
                    } else {
                        format!("《{}》 · {}", b.title, b.author)
                    }
                })
                .unwrap_or_else(|| self.tr("微光阅读", "Glow Reading").to_owned());
            let card_draft = QuoteCardDraft::from_active_theme(
                t,
                self.echo_input.clone(),
                book_attr,
                existing_hl.and_then(|h| h.note.clone()),
                en,
            );
            let excerpt_preview: String = self.echo_input.trim().chars().take(160).collect();

            // 1. Selected passage excerpt (calm uncoated paper rule)
            box_el = box_el.child(
                v_flex()
                    .pl_3()
                    .py_1()
                    .gap_1()
                    .border_l_2()
                    .border_color(rgb(hex(&t.accent)).opacity(0.75))
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.62))
                            .text_color(rgb(hex(&t.text)))
                            .child(if en {
                                format!("“{excerpt_preview}”")
                            } else {
                                format!("「{excerpt_preview}」")
                            }),
                    )
                    .when_some(
                        existing_hl
                            .and_then(|h| h.note.as_deref())
                            .filter(|n| !n.trim().is_empty()),
                        |this, note| {
                            this.child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.5))
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if en {
                                        format!("Saved note: {note}")
                                    } else {
                                        format!("已有批注：{note}")
                                    }),
                            )
                        },
                    ),
            );

            // 2. Top-1 highest-relevance cross-book highlight/journal memory (zero FTS5 jargon, zero quotes.json)
            if let Some(hit) = self
                .echo_memories
                .iter()
                .find(|hit| !(self.store.state.journal_locked && hit.kind == "journal"))
            {
                let date = hit.created_at.get(..10).unwrap_or(&hit.created_at);
                let snippet: String = hit.excerpt.chars().take(78).collect();
                let source_label = if hit.kind == "journal" {
                    if en {
                        format!("Journal · {date}")
                    } else {
                        format!("手账 · {date}")
                    }
                } else if en {
                    format!("{} · {date}", hit.book_title)
                } else {
                    format!("《{}》 · {date}", hit.book_title)
                };
                let shared_terms =
                    Self::shared_memory_terms(&self.echo_input, &hit.excerpt, hit.note.as_deref());
                let reason_text = if shared_terms.is_empty() {
                    self.tr("过往阅读记录重逢", "Past reading echo").to_owned()
                } else {
                    let joined = shared_terms.join(if en { ", " } else { "、" });
                    if en {
                        format!("Connected by “{joined}”")
                    } else {
                        format!("因「{joined}」重逢")
                    }
                };
                let jump_target = self.resolve_memory_jump_target(hit);
                let mut mem_card = v_flex()
                    .id("echo-memory-hit")
                    .debug_selector(|| "echo-memory-hit".into())
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.56 } else { 0.62 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(reason_text),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(source_label),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.55))
                            .text_color(rgb(hex(&t.text)).opacity(0.92))
                            .child(if en {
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
                                    .child(if en {
                                        format!("Note: {note}")
                                    } else {
                                        format!("当时批注：{note}")
                                    }),
                            )
                        },
                    );
                if let Some((target_book, target_cfi)) = jump_target {
                    mem_card = mem_card.child(
                        self.button_with_icon(
                            self.tr("回到原书", "Open in Book"),
                            IconName::BookOpen,
                            Action::OpenAt(Box::new((target_book, target_cfi))),
                            cx,
                        )
                        .debug_selector(|| "echo-memory-jump".into()),
                    );
                } else if hit.kind == "journal" && !self.store.state.journal_locked {
                    mem_card = mem_card.child(
                        self.button_with_icon(
                            self.tr("查看原条目", "View in Journal"),
                            IconName::NotebookPen,
                            Action::OpenJournalEntry(hit.entry_id.clone()),
                            cx,
                        )
                        .debug_selector(|| "echo-memory-jump".into()),
                    );
                }
                box_el = box_el.child(mem_card);
            } else if let EchoMemoryLookupState::Failed(_) = &self.echo_memory_state {
                box_el = box_el.child(
                    v_flex()
                        .id("echo-memory-error")
                        .debug_selector(|| "echo-memory-error".into())
                        .px_3()
                        .py_2p5()
                        .gap_2()
                        .rounded_lg()
                        .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.45 } else { 0.52 }))
                        .border_1()
                        .border_color(rgb(self.danger_hex()).opacity(0.45))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(self.tr(
                                    "暂时无法查找过往记忆，可离线重试；下方批注不受影响。",
                                    "Unable to search past memories right now. Retry offline; margin notes still work.",
                                )),
                        )
                        .child(
                            self.button_with_icon(
                                self.tr("重试查找", "Retry"),
                                IconName::RefreshCw,
                                Action::RetryEchoMemoryLookup,
                                cx,
                            )
                            .debug_selector(|| "echo-memory-retry".into()),
                        ),
                );
            } else {
                box_el = box_el.child(
                    div()
                        .id("echo-first-encounter")
                        .debug_selector(|| "echo-first-encounter".into())
                        .px_3()
                        .py_2p5()
                        .rounded_lg()
                        .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.40 } else { 0.45 }))
                        .border_1()
                        .border_color(self.border_subtle())
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(
                            self.tr("第一次与这句话相遇", "Meeting this line for the first time"),
                        ),
                );
            }

            // 3. Inline margin note input (safe draft-append to Journal) + Quote Card & Highlight controls
            let mut color_row = h_flex().gap_1().items_center();
            for cid in ["amber", "sage", "rose", "prism"] {
                let chex = highlight_color_hex_for(Some(cid), hex(&t.accent), is_dark);
                let selected = existing_hl.and_then(|h| h.color.as_deref()) == Some(cid);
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
                        .border_color(if selected {
                            rgb(chex)
                        } else {
                            rgb(chex).opacity(0.32)
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::HighlightColor(cid.into()), window, cx);
                        }))
                        .child(div().size(px(14.)).rounded_full().bg(rgb(chex))),
                );
            }
            let note_val_empty = self.highlight_note_input.read(cx).value().trim().is_empty();
            box_el = box_el.child(
                v_flex()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "保存批注并追加到手账草稿",
                                "Save note & append to journal draft",
                            )),
                    )
                    .child(
                        Textarea::new(&self.highlight_note_input)
                            .aria_label(self.tr("页边批注", "Margin note"))
                            .w_full(),
                    )
                    .when_some(
                        self.pending_echo_note_save
                            .as_ref()
                            .filter(|p| p.cfi == self.echo_cfi && p.step2_error.is_some()),
                        |this, _| {
                            this.child(
                                v_flex()
                                    .id("echo-note-step2-pending")
                                    .debug_selector(|| "echo-note-step2-pending".into())
                                    .px_2p5()
                                    .py_2()
                                    .gap_1p5()
                                    .rounded_lg()
                                    .bg(rgb(hex(&t.accent)).opacity(0.10))
                                    .border_1()
                                    .border_color(rgb(hex(&t.accent)).opacity(0.35))
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .child(self.tr(
                                                "批注已保存，草稿待追加",
                                                "Note saved; draft append pending",
                                            )),
                                    )
                                    .child(
                                        self.button_with_icon(
                                            self.tr("重试追加草稿", "Retry Draft Append"),
                                            IconName::RefreshCw,
                                            Action::SaveHighlightNote,
                                            cx,
                                        )
                                        .disabled(self.store.state.journal_locked)
                                        .debug_selector(|| "echo-retry-draft-append".into()),
                                    ),
                            )
                        },
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .items_center()
                            .child(
                                self.button_with_icon(
                                    self.tr("保存批注", "Save Note"),
                                    IconName::Check,
                                    Action::SaveHighlightNote,
                                    cx,
                                )
                                .primary()
                                .disabled(note_val_empty || self.store.state.journal_locked)
                                .debug_selector(|| "echo-save-note-btn".into()),
                            )
                            .child(self.button_with_icon(
                                self.tr("书摘卡", "Quote Card"),
                                IconName::ImageDown,
                                Action::OpenQuoteCard(Box::new(card_draft)),
                                cx,
                            ))
                            .child(
                                self.button_with_icon(
                                    if self.echo_saved {
                                        self.tr("已存手账", "Saved")
                                    } else {
                                        self.tr("存入手账", "Save Echo")
                                    },
                                    IconName::NotebookPen,
                                    Action::SaveEchoToJournal,
                                    cx,
                                )
                                .disabled(self.echo_saved || self.store.state.journal_locked),
                            ),
                    )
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
                    ),
            );

            // 4. Inline 112-entry paper-margin footnote row (zero auto-AI)
            let local_dict = dictionary::lookup(&self.echo_input);
            let fn_expanded = self.spoilers.contains("__echo_footnote_open");
            let mut fn_box = v_flex()
                .gap_1p5()
                .pt_2()
                .border_t_1()
                .border_color(self.border_subtle())
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(self.button_with_icon(
                            self.tr("纸边注脚", "Paper Footnote"),
                            IconName::BookOpen,
                            Action::RevealSpoiler("__echo_footnote_toggle".into()),
                            cx,
                        ))
                        .when(local_dict.is_some(), |this| {
                            this.child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(local_dict.unwrap().headword),
                            )
                        }),
                );
            if fn_expanded {
                if let Some(entry) = local_dict {
                    fn_box = fn_box.child(
                        v_flex()
                            .p_2p5()
                            .gap_1()
                            .rounded_lg()
                            .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.48 } else { 0.56 }))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.editorial_font())
                                    .child(format!("{}  {}", entry.headword, entry.reading)),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.55))
                                    .child(entry.brief),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(entry.literary_note),
                            ),
                    );
                } else {
                    fn_box = fn_box.child(
                        v_flex()
                            .p_2p5()
                            .gap_1p5()
                            .rounded_lg()
                            .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.42 } else { 0.48 }))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "离线词典未收录该词条。",
                                        "Not found in the offline glossary.",
                                    )),
                            )
                            .child(self.button_with_icon(
                                self.tr("打开注脚详情", "Open Footnote Detail"),
                                IconName::BookOpen,
                                Action::OpenFootnote(self.echo_input.clone()),
                                cx,
                            )),
                    );
                }
            }
            box_el = box_el.child(fn_box);

            // 5. Real AI Passage Reply (ONLY when explicitly requested & !echo.demo; NEVER renders quotes.json or demo templates)
            if !echo.demo && !echo.reply.trim().is_empty() {
                box_el = box_el.child(self.reply_card(&echo.reply));
            }

            // 6. Bottom Two-Click Spoiler-Free AI Co-Reading & Dynamic Character Graph
            let ai_preview_open = self.spoilers.contains("__echo_ai_preview");
            let ai_running = self.echo_ai_rx.is_some();
            let mut ai_section = v_flex()
                .gap_2()
                .pt_2p5()
                .border_t_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "仅发送本段与已读前文（截断未来章节）",
                            "Sends only this passage & read context (future chapters shielded)",
                        )),
                );
            if ai_running {
                ai_section = ai_section.child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.accent)))
                                .child(self.tr("正在细读本段…", "Reading passage…")),
                        )
                        .child(self.button(self.tr("停止", "Stop"), Action::CancelAiPassage, cx)),
                );
            } else if ai_preview_open {
                let (cutoff_desc, can_send) = match self.echo_ai_preview.as_ref() {
                    Some(EchoAiPreviewState::Authorized(auth)) => {
                        let ctx = &auth.scope.context;
                        let passage_chars = auth.scope.allowed_passage.chars().count();
                        let ctx_chars = ctx.excerpt.chars().count().min(2400);
                        let clip_note = if auth.scope.truncated_selection {
                            self.tr("（选区越界部分已截断）", " (unread tail clipped)")
                        } else {
                            ""
                        };
                        let desc = if en {
                            format!(
                                "Scope: allowed passage ({passage_chars} chars){clip_note} + read context up to “{}” ({}%, {ctx_chars} chars), {} future chapters shielded. Cross-book memories & journal excluded.",
                                ctx.cutoff_chapter_title,
                                ctx.progress_percent,
                                ctx.skipped_future_chapters
                            )
                        } else {
                            format!(
                                "发送范围：仅含允许本段（{passage_chars} 字）{clip_note}与已读至「{}」（{}%，前文 {ctx_chars} 字），已截断后续 {} 章，不含跨书命中与手账。",
                                ctx.cutoff_chapter_title,
                                ctx.progress_percent,
                                ctx.skipped_future_chapters
                            )
                        };
                        (desc, true)
                    }
                    Some(EchoAiPreviewState::Blocked(reason)) => (
                        if en {
                            format!("Cannot send: {reason}")
                        } else {
                            format!("无法发送：{reason}")
                        },
                        false,
                    ),
                    None => (
                        self.tr(
                            "发送范围已失效，请重新点击「问问微光」确认当前已读范围。",
                            "Scope preview expired. Re-open Ask Glow to confirm the current read scope.",
                        )
                        .to_owned(),
                        false,
                    ),
                };
                let model_desc = format!(
                    "{} · {}",
                    self.store.state.ai.provider, self.store.state.ai.model
                );
                let mut preview_actions = h_flex().gap_1p5().flex_wrap();
                if can_send {
                    preview_actions = preview_actions.child(
                        self.button_with_icon(
                            self.tr("发送本段", "Send Passage"),
                            IconName::WandSparkles,
                            Action::AskAiPassage,
                            cx,
                        )
                        .primary()
                        .debug_selector(|| "echo-ai-confirm-send".into()),
                    );
                }
                preview_actions = preview_actions
                    .child(self.button(
                        self.tr("取消", "Cancel"),
                        Action::RevealSpoiler("__echo_ai_preview_close".into()),
                        cx,
                    ))
                    .child(self.button(
                        self.tr("模型设置", "AI Settings"),
                        Action::OpenSettingsTab(SettingsTab::Ai),
                        cx,
                    ));
                ai_section = ai_section.child(
                    v_flex()
                        .id("echo-ai-scope-preview")
                        .debug_selector(|| "echo-ai-scope-preview".into())
                        .p_3()
                        .gap_2()
                        .rounded_lg()
                        .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.56 } else { 0.64 }))
                        .border_1()
                        .border_color(rgb(hex(&t.accent)).opacity(0.35))
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .line_height(relative(1.5))
                                .text_color(rgb(hex(&t.text)))
                                .child(cutoff_desc),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(if en {
                                    format!("Model: {model_desc}")
                                } else {
                                    format!("当前模型：{model_desc}")
                                }),
                        )
                        .child(preview_actions),
                );
            } else {
                ai_section = ai_section.child(
                    self.button_with_icon(
                        self.tr("问问微光（防剧透 AI 共读）", "Ask Glow (Spoiler-Free AI)"),
                        IconName::WandSparkles,
                        Action::RevealSpoiler("__echo_ai_preview".into()),
                        cx,
                    )
                    .debug_selector(|| "echo-ai-preview-btn".into()),
                );
            }
            ai_section = ai_section.child(
                self.button_with_icon(
                    self.tr("动态人物关系图谱", "Character Relationship Graph"),
                    IconName::ListTree,
                    Action::CompanionTab(1),
                    cx,
                )
                .debug_selector(|| "echo-character-graph-btn".into()),
            );
            box_el = box_el.child(ai_section);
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
        let fn_preview_open = self.spoilers.contains("__footnote_ai_preview");
        let en = self.locale().is_english();
        if self.footnote_ai_rx.is_some() {
            view = view.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("正在生成防剧透注脚…", "Generating spoiler-free note…")),
                    )
                    .child(self.button(
                        self.tr("停止", "Stop"),
                        Action::RevealSpoiler("__footnote_ai_cancel".into()),
                        cx,
                    ))
                    .child(self.button_with_icon(
                        self.tr("关闭注脚", "Close Footnote"),
                        IconName::X,
                        Action::CloseFootnote,
                        cx,
                    )),
            );
        } else if fn_preview_open {
            let (fn_desc, can_send) = match self.footnote_ai_preview.as_ref() {
                Some(FootnoteAiPreviewState::Authorized(auth)) => {
                    let ctx = &auth.scope.context;
                    let ctx_chars = ctx.recent_tail.chars().count().min(800);
                    let desc = if en {
                        format!(
                            "Scope: term “{}” + read context up to “{}” ({}%, {ctx_chars} chars), {} future chapters shielded.",
                            auth.term,
                            ctx.cutoff_chapter_title,
                            ctx.progress_percent,
                            ctx.skipped_future_chapters
                        )
                    } else {
                        format!(
                            "发送范围：仅含词句「{}」与已读至「{}」（{}%，前文 {ctx_chars} 字），已截断后续 {} 章，不含手账与跨书命中。",
                            auth.term,
                            ctx.cutoff_chapter_title,
                            ctx.progress_percent,
                            ctx.skipped_future_chapters
                        )
                    };
                    (desc, true)
                }
                Some(FootnoteAiPreviewState::Blocked(reason)) => (
                    if en {
                        format!("Cannot send: {reason}")
                    } else {
                        format!("无法发送：{reason}")
                    },
                    false,
                ),
                None => (
                    self.tr(
                        "范围预览已失效，请重新点击「请求 AI 释义」确认范围。",
                        "Preview expired. Re-open AI Note to confirm scope.",
                    )
                    .to_owned(),
                    false,
                ),
            };
            let mut fn_actions = h_flex().gap_2().items_center().flex_wrap();
            if can_send {
                fn_actions = fn_actions.child(
                    self.button_with_icon(
                        self.tr("发送释义请求", "Send Footnote Request"),
                        IconName::WandSparkles,
                        Action::AskAiFootnote,
                        cx,
                    )
                    .primary()
                    .debug_selector(|| "footnote-ai-confirm-send".into()),
                );
            }
            fn_actions = fn_actions
                .child(self.button(
                    self.tr("取消", "Cancel"),
                    Action::RevealSpoiler("__footnote_ai_preview_close".into()),
                    cx,
                ))
                .child(self.button_with_icon(
                    self.tr("关闭注脚", "Close Footnote"),
                    IconName::X,
                    Action::CloseFootnote,
                    cx,
                ));
            view = view.child(
                v_flex()
                    .id("footnote-ai-scope-preview")
                    .debug_selector(|| "footnote-ai-scope-preview".into())
                    .p_3()
                    .gap_2()
                    .rounded_lg()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.56 } else { 0.64 }))
                    .border_1()
                    .border_color(rgb(hex(&t.accent)).opacity(0.35))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.5))
                            .text_color(rgb(hex(&t.text)))
                            .child(fn_desc),
                    )
                    .child(fn_actions),
            );
        } else {
            view = view.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        self.button_with_icon(
                            self.tr("请求 AI 释义", "Spoiler-Free AI Note"),
                            IconName::WandSparkles,
                            Action::RevealSpoiler("__footnote_ai_preview".into()),
                            cx,
                        )
                        .primary()
                        .debug_selector(|| "footnote-ai-preview-btn".into())
                        .disabled(self.footnote_term.is_empty()),
                    )
                    .child(self.button_with_icon(
                        self.tr("关闭注脚", "Close Footnote"),
                        IconName::X,
                        Action::CloseFootnote,
                        cx,
                    )),
            );
        }
        view.into_any_element()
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
        let mut view = v_flex().gap_3();
        if !input.trim().is_empty() {
            view = view.child(
                v_flex()
                    .p_3()
                    .gap_1()
                    .rounded_lg()
                    .border_l_2()
                    .border_color(rgb(hex(&t.accent)))
                    .bg(rgb(hex(&t.background)).opacity(0.48))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if is_passage {
                                self.tr("书中摘录", "Book excerpt")
                            } else {
                                self.tr("你的记录", "Your note")
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.62))
                            .text_color(rgb(hex(&t.text)).opacity(0.92))
                            .child(input.chars().take(250).collect::<String>()),
                    ),
            );
        }
        // Never render hardcoded classical poems (`quotes.json`) or pre-written first-person template
        // reflections when `echo.demo == true`. Real AI replies and archived completion tickets
        // (`echo.demo == false`) continue to render cleanly.
        if !echo.demo {
            for q in echo
                .quotes
                .iter()
                .filter(|q| !q.text.trim().is_empty() && !echo::is_bundled_demo_quote(q))
            {
                let mut quote = v_flex()
                    .p_3p5()
                    .gap_2()
                    .rounded_lg()
                    .bg(rgb(hex(&t.background)).opacity(0.56))
                    .border_1()
                    .border_color(self.border_subtle());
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
                            .text_size(px(TEXT_BODY))
                            .font_family(self.editorial_font())
                            .line_height(relative(1.6))
                            .child(q.text.clone()),
                    );
                }
                quote = quote.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(format!("{} ·《{}》", q.author, q.work)),
                );
                view = view.child(quote);
            }
            if !echo.reply.trim().is_empty() && !echo::is_known_demo_template_reply(&echo.reply) {
                view = view.child(self.reply_card(&echo.reply));
            }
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
            let accessible_name = title.clone();
            div()
                .id(SharedString::from(format!("reader-tool-{id}")))
                .debug_selector(move || id.to_owned())
                .role(Role::Button)
                .aria_label(accessible_name)
                .aria_description(desc.clone())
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
                        "reunion",
                        self.tr("久别重逢", "Welcome Back Recap").to_owned(),
                        self.tr(
                            "重新展开页首前情纸签（本地安全预览，不自动请求 AI）",
                            "Reopen top welcome-back paper slip locally without calling AI",
                        )
                        .to_owned(),
                        IconName::BookOpen,
                        false,
                        Action::RevealSpoiler("__reunion_reopen".into()),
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

/// 搜索结果按章节分组（保持首次出现顺序），返回 `(章节名, 命中下标)`。
/// 章节名为空的结果归入同一个空组，渲染层再补「书中位置」兜底文案。
pub(super) fn group_search_hits_by_chapter(hits: &[SearchHit]) -> Vec<(String, Vec<usize>)> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (idx, hit) in hits.iter().enumerate() {
        match groups
            .iter_mut()
            .find(|(chapter, _)| *chapter == hit.chapter)
        {
            Some((_, indices)) => indices.push(idx),
            None => groups.push((hit.chapter.clone(), vec![idx])),
        }
    }
    groups
}

/// 结果条摘录窗口：以首个命中为中心截取，超长时两侧加省略号（不再硬截断到固定前 86 字）。
pub(super) fn search_result_excerpt(excerpt: &str, query: &str) -> String {
    const MAX_CHARS: usize = 96;
    const LEAD_CHARS: usize = 32;
    let chars: Vec<char> = excerpt.chars().collect();
    if chars.len() <= MAX_CHARS {
        return excerpt.to_owned();
    }
    let match_start = first_query_match_start(&chars, query).unwrap_or(0);
    let start = match_start.saturating_sub(LEAD_CHARS);
    let end = (start + MAX_CHARS).min(chars.len());
    let mut out = String::new();
    if start > 0 {
        out.push('…');
    }
    out.extend(chars[start..end].iter());
    if end < chars.len() {
        out.push('…');
    }
    out
}

/// 把摘录切成 `(文本, 是否命中)` 片段，用于命中词高亮；大小写不敏感，无命中时整段返回。
pub(super) fn split_excerpt_by_query(text: &str, query: &str) -> Vec<(String, bool)> {
    let needle = query.trim();
    if needle.is_empty() {
        return vec![(text.to_owned(), false)];
    }
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = chars.iter().map(|c| lowercase_char(*c)).collect();
    let needle_chars: Vec<char> = needle.chars().map(lowercase_char).collect();
    let mut segments: Vec<(String, bool)> = Vec::new();
    let mut cursor = 0usize;
    let mut from = 0usize;
    while from + needle_chars.len() <= lower.len() {
        let Some(start) = (from..=lower.len() - needle_chars.len())
            .find(|&i| lower[i..i + needle_chars.len()] == needle_chars[..])
        else {
            break;
        };
        let end = start + needle_chars.len();
        if start > cursor {
            segments.push((chars[cursor..start].iter().collect(), false));
        }
        segments.push((chars[start..end].iter().collect(), true));
        cursor = end;
        from = end;
    }
    if cursor < chars.len() {
        segments.push((chars[cursor..].iter().collect(), false));
    }
    if segments.is_empty() {
        segments.push((text.to_owned(), false));
    }
    segments
}

fn lowercase_char(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn first_query_match_start(chars: &[char], query: &str) -> Option<usize> {
    let needle = query.trim();
    if needle.is_empty() || chars.is_empty() {
        return None;
    }
    let lower: Vec<char> = chars.iter().map(|c| lowercase_char(*c)).collect();
    let needle_chars: Vec<char> = needle.chars().map(lowercase_char).collect();
    if needle_chars.len() > lower.len() {
        return None;
    }
    (0..=lower.len() - needle_chars.len())
        .find(|&i| lower[i..i + needle_chars.len()] == needle_chars[..])
}
