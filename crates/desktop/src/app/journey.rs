//! 「旅程」阶段回顾页（DESIGN §2.3 零绩效 / R15 §S2）。
//!
//! 五段单列：一句话开头 → 书脊墙 → 时间河流 → 句子卡片墙 → 一句可关闭的「写给明年」。
//! 全部由本机 `State` 聚合（`glow_core::journey`），原生 GPUI 静态渲染：
//! 没有 WebView、没有着色器、没有持续帧，静止态 0 FPS。
//! 页面不出现本数排名、百分比、目标进度条、徽章、编号、连续天数或任何「缺口」呈现。
use super::*;

const JOURNEY_NOTE_FILE: &str = "journey-next-year.txt";
const JOURNEY_NOTE_MAX_CHARS: usize = 200;

/// 旅程页的会话级状态（不进 `state.json`，不参与同步）。
pub(super) struct JourneyState {
    pub(super) scroll: ScrollHandle,
    pub(super) note_input: Option<Entity<TextareaState>>,
    pub(super) note_saved: Option<String>,
    /// 「写给明年」本次进入时是否已被关闭（每次进入重置）。
    pub(super) note_dismissed: bool,
    pub(super) return_page: Page,
    pub(super) return_scroll: Point<Pixels>,
}

impl JourneyState {
    pub(super) fn new() -> Self {
        Self {
            scroll: ScrollHandle::new(),
            note_input: None,
            note_saved: None,
            note_dismissed: false,
            return_page: Page::Journal,
            return_scroll: point(px(0.), px(0.)),
        }
    }
}

#[cfg(all(test, feature = "ui-test"))]
thread_local! {
    /// 本页真实渲染出去的每一段文字（ui-test 零绩效断言用）。
    static RENDERED_JOURNEY_TEXT: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(all(test, feature = "ui-test"))]
pub(super) fn take_rendered_journey_text() -> Vec<String> {
    RENDERED_JOURNEY_TEXT.with(|cell| std::mem::take(&mut *cell.borrow_mut()))
}

fn record_text(text: &str) {
    #[cfg(all(test, feature = "ui-test"))]
    RENDERED_JOURNEY_TEXT.with(|cell| cell.borrow_mut().push(text.to_owned()));
    #[cfg(not(all(test, feature = "ui-test")))]
    let _ = text;
}

impl ReadingApp {
    fn journey_text(&self, text: impl Into<String>) -> SharedString {
        let text = text.into();
        record_text(&text);
        SharedString::from(text)
    }

    fn journey_copy(&self, zh: &'static str, en: &'static str) -> SharedString {
        let text = self.tr(zh, en).to_owned();
        self.journey_text(text)
    }

    fn journey_note_path(&self) -> PathBuf {
        self.store.root.join(JOURNEY_NOTE_FILE)
    }

    /// 进入旅程页：记住来路与手账滚动位置，供 Esc 原路返回。
    pub(super) fn open_journey(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Journey {
            return;
        }
        if self.page == Page::Reader {
            self.flush_reader_session();
        }
        self.journey.return_page = self.page.clone();
        self.journey.return_scroll = self.mood_scroll.offset();
        self.journey.note_dismissed = false;
        self.journey.scroll.set_offset(point(px(0.), px(0.)));
        if self.store.state.journal_locked {
            // DESIGN §5「在取数、显示、异步返回与写出前复查当前锁」：锁态下只渲染锁态面，
            // 不读盘、不建输入框、不取数。
            self.journey.note_saved = None;
            self.journey.note_input = None;
            self.enter_journey_page(window, cx);
            return;
        }
        if self.journey.note_input.is_none() {
            let en = self.locale().is_english();
            let input = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .placeholder(if en {
                        "A line for next year (optional)"
                    } else {
                        "写给明年的一句话（可留空）"
                    })
                    .auto_grow(2, 4)
            });
            cx.observe(&input, |_, _, cx| cx.notify()).detach();
            self.journey.note_input = Some(input);
        }
        // 本机封存的一句；文件不存在即空，不报错、不提示。
        let saved = fs::read_to_string(self.journey_note_path())
            .ok()
            .map(|text| {
                text.trim()
                    .chars()
                    .take(JOURNEY_NOTE_MAX_CHARS)
                    .collect::<String>()
            })
            .filter(|text| !text.is_empty());
        if let Some(input) = self.journey.note_input.clone() {
            let value = saved.clone().unwrap_or_default();
            input.update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.journey.note_saved = saved;
        self.enter_journey_page(window, cx);
    }

    fn enter_journey_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Journey;
        self.pending_page_report = Some(Page::Journey);
        self.page_transition_at = Instant::now();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Esc / 「返回」：回到来路，并恢复手账滚动位置。
    pub(super) fn return_from_journey(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let origin = self.journey.return_page.clone();
        let scroll = self.journey.return_scroll;
        let _ = self.perform(Action::Page(origin.clone()), window, cx);
        if self.page == Page::Journal {
            self.mood_scroll.set_offset(scroll);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn save_journey_note(&mut self, cx: &mut Context<Self>) {
        if self.store.state.journal_locked {
            // 写出前复查锁（DESIGN §5）：锁态下不读输入框、不落盘。
            return;
        }
        let Some(input) = self.journey.note_input.clone() else {
            return;
        };
        let raw = input.read(cx).value().to_string();
        let text: String = raw.trim().chars().take(JOURNEY_NOTE_MAX_CHARS).collect();
        if text.is_empty() {
            self.set_error(
                self.tr(
                    "这一句还是空的，写点什么再收下。",
                    "Still empty. Write a line first.",
                )
                .to_owned(),
            );
            cx.notify();
            return;
        }
        match glow_core::store::atomic_write(&self.journey_note_path(), text.as_bytes()) {
            Ok(()) => {
                self.journey.note_saved = Some(text);
                self.set_notice(self.tr("已收下这一句。", "Saved.").to_owned());
            }
            Err(err) => {
                let message = self
                    .tr("这一句没能存下。", "Could not save this line.")
                    .to_owned();
                self.set_error(format!("{message} {err}"));
            }
        }
        cx.notify();
    }

    /// 河流 1–3 档墨色（实心格）：必须对纸面 ≥ 3:1（DESIGN §2.2 必要图形门槛），
    /// 不足时按 0.04 步长加浓直到达标。0 档不填色，见 `journey_tier_line`。
    fn journey_tier_color(&self, level: u8) -> Rgba {
        rgb(self.journey_tier_hex(level))
    }

    /// 1–3 档实心格的实际色值（对比度实算与单测共用）。
    fn journey_tier_hex(&self, level: u8) -> u32 {
        let t = self.theme();
        let paper = glow_core::theme::color(&t.paper).unwrap_or(0xFF_FF_FF);
        let ink = glow_core::theme::color(&t.text).unwrap_or(0x00_00_00);
        let mut alpha = [0.0_f32, 0.34, 0.62, 0.92][usize::from(level.clamp(1, 3))];
        while alpha < 1.0
            && glow_core::theme::contrast_u32(
                glow_core::theme::blend_over(ink, alpha, paper),
                paper,
            ) < 3.0
        {
            alpha += 0.04;
        }
        glow_core::theme::blend_over(ink, alpha, paper)
    }

    /// 河流 0 档（「这一天存在过」）：不填色，只画 1px 的 12% 墨色结构线，
    /// 与 1–3 档的实心格在形态上就能区分（round4 P1-7）。
    fn journey_tier_line(&self) -> Rgba {
        rgb(self.journey_tier_line_hex())
    }

    fn journey_tier_line_hex(&self) -> u32 {
        let t = self.theme();
        let paper = glow_core::theme::color(&t.paper).unwrap_or(0xFF_FF_FF);
        let ink = glow_core::theme::color(&t.text).unwrap_or(0x00_00_00);
        glow_core::theme::blend_over(ink, 0.12, paper)
    }

    fn journey_section_title(&self, zh: &'static str, en: &'static str) -> Div {
        let t = self.theme();
        div()
            .text_size(px(TEXT_HEADING))
            .font_weight(FontWeight::SEMIBOLD)
            .font_family(self.display_font())
            .text_color(rgb(hex(&t.text)))
            .child(self.journey_copy(zh, en))
    }

    /// ① 一句话开头：由读者自己的句子构成；没有划线时退到中性的一句。
    fn journey_opening(&self, snapshot: &glow_core::journey::JourneySnapshot) -> AnyElement {
        let t = self.theme();
        let line = match &snapshot.opening {
            glow_core::journey::JourneyOpening::Sentence(quote) => {
                if self.locale().is_english() {
                    format!("This stretch began with a line of your own: “{quote}”.")
                } else {
                    format!("这一程，是从这一句开始的：「{quote}」。")
                }
            }
            glow_core::journey::JourneyOpening::Trace => self
                .tr(
                    "读过的时间，都留在这条河里。",
                    "The time you read is all here in this river.",
                )
                .to_owned(),
            glow_core::journey::JourneyOpening::Empty => String::new(),
        };
        div()
            .id("journey-opening")
            .debug_selector(|| "journey-opening".into())
            .w_full()
            .text_size(px(19.))
            .font_family(self.editorial_font())
            .text_color(rgb(hex(&t.text)))
            .child(self.journey_text(line))
            .into_any_element()
    }

    /// ② 书脊墙：按读完日期排序；不显示本数、序号与评分。
    fn journey_spines(&self, snapshot: &glow_core::journey::JourneySnapshot) -> AnyElement {
        let t = self.theme();
        let mut wall = h_flex()
            .id("journey-spines")
            .debug_selector(|| "journey-spines".into())
            .w_full()
            .gap_2()
            .flex_wrap()
            .items_end();
        for (index, spine) in snapshot.spines.iter().enumerate() {
            let title = spine.title.trim().to_owned();
            let mut chars: Vec<char> = title.chars().collect();
            if chars.len() > 8 {
                chars.truncate(7);
                chars.push('…');
            }
            let height = (chars.len() as f32 * 15.0 + 24.0).clamp(96.0, 150.0);
            let selector = format!("journey-spine-{index}");
            // 整条书名先记一次（ui-test 零绩效断言看到的是完整书名，而不是逐字）。
            let _ = self.journey_text(title.clone());
            let mut column = v_flex()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector.clone())
                .w(px(36.))
                .h(px(height))
                .py_2()
                .gap_0()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(rgb(hex(&spine.fill)));
            for ch in chars {
                column = column.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&spine.ink)))
                        .child(ch.to_string()),
                );
            }
            wall = wall.child(column);
        }
        v_flex()
            .w_full()
            .gap_3()
            .child(self.journey_section_title("读完的书", "Books finished"))
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.journey_copy(
                        "按读完的先后排着，没有别的意思。",
                        "In the order you finished them. Nothing else.",
                    )),
            )
            .child(wall)
            .into_any_element()
    }

    /// ③ 时间河流：只画密度档位。每一天都画，0 分钟只留一圈 1px 结构线，不留洞、不标断签。
    fn journey_river(&self, snapshot: &glow_core::journey::JourneySnapshot) -> AnyElement {
        let t = self.theme();
        let colors = [
            self.journey_tier_color(1),
            self.journey_tier_color(2),
            self.journey_tier_color(3),
        ];
        let line = self.journey_tier_line();
        let mut rows = v_flex()
            .id("journey-river")
            .debug_selector(|| "journey-river".into())
            .w_full()
            .gap_1p5();
        for (month_index, month) in snapshot.months.iter().enumerate() {
            let (year, month_number) = month
                .year_month
                .split_once('-')
                .map(|(y, m)| (y.to_owned(), m.to_owned()))
                .unwrap_or_else(|| (month.year_month.clone(), String::new()));
            let label = if self.locale().is_english() {
                format!("{year}-{month_number}")
            } else {
                format!("{year} 年 {month_number} 月")
            };
            let mut cells = h_flex().gap(px(2.)).items_center();
            for (day_index, day) in month.days.iter().enumerate() {
                let selector = format!("journey-river-{month_index}-{day_index}");
                let level = usize::from(day.tier.level());
                let mut cell = div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector.clone())
                    .w(px(8.))
                    .h(px(20.))
                    .rounded(px(2.));
                cell = if level == 0 {
                    // 0 档：不填色，只画 1px 结构线。
                    cell.border_1().border_color(line)
                } else {
                    cell.bg(colors[level.min(3) - 1])
                };
                cells = cells.child(cell);
            }
            rows = rows.child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        div()
                            .w(px(96.))
                            .flex_shrink_0()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.journey_text(label)),
                    )
                    .child(cells),
            );
        }
        v_flex()
            .w_full()
            .gap_3()
            .child(self.journey_section_title("时间河流", "River of time"))
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.journey_copy(
                        "墨色越深，那一天读得越久。",
                        "Darker ink means a longer day of reading.",
                    )),
            )
            .child(rows)
            .into_any_element()
    }

    /// ④ 句子卡片墙：最近 12 条真实划线，点击回原文。
    fn journey_sentences(
        &self,
        snapshot: &glow_core::journey::JourneySnapshot,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let mut wall = h_flex()
            .id("journey-sentences")
            .debug_selector(|| "journey-sentences".into())
            .w_full()
            .gap_3()
            .flex_wrap()
            .items_start();
        for (index, sentence) in snapshot.sentences.iter().enumerate() {
            let selector = format!("journey-sentence-{index}");
            let book_id = sentence.book_id.clone();
            let cfi = sentence.cfi.clone();
            let card_book_id = sentence.book_id.clone();
            let card_cfi = sentence.cfi.clone();
            let meta = if sentence.created_on.is_empty() {
                sentence.book_title.clone()
            } else {
                format!("{} · {}", sentence.book_title, sentence.created_on)
            };
            let card = v_flex()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector.clone())
                .w(px(300.))
                .p_4()
                .gap_3()
                .rounded(px(8.))
                .bg(rgb(hex(&t.paper)))
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(16.))
                        .font_family(self.editorial_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(self.journey_text(sentence.text.clone())),
                )
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.journey_text(meta)),
                )
                .child(
                    Button::new(SharedString::from(format!("journey-sentence-open-{index}")))
                        .label(self.journey_copy("回原文", "Back to the page"))
                        .ghost()
                        .font_family(self.ui_font())
                        .text_size(px(TEXT_SM))
                        .debug_selector(move || format!("journey-sentence-open-{index}"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.act(
                                Action::OpenAt(Box::new((book_id.clone(), cfi.clone()))),
                                window,
                                cx,
                            );
                        })),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(
                        Action::OpenAt(Box::new((card_book_id.clone(), card_cfi.clone()))),
                        window,
                        cx,
                    );
                }));
            wall = wall.child(card);
        }
        v_flex()
            .w_full()
            .gap_3()
            .child(self.journey_section_title("你停下的句子", "Lines you stopped at"))
            .child(wall)
            .into_any_element()
    }

    /// ⑤ 一句可关闭的「写给明年」：本机封存，不设目标、不追问、不提醒。
    fn journey_next_year(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.journey.note_dismissed {
            return None;
        }
        let t = self.theme();
        let input = self.journey.note_input.clone()?;
        let saved = self.journey.note_saved.clone();
        let mut section = v_flex()
            .id("journey-next-year")
            .debug_selector(|| "journey-next-year".into())
            .w_full()
            .gap_3()
            .child(self.journey_section_title("写给明年", "A line for next year"))
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.journey_copy(
                        "只存在这台电脑上，不会提醒你。",
                        "Kept on this device only. No reminders.",
                    )),
            );
        if let Some(text) = saved {
            section = section.child(
                div()
                    .id("journey-next-year-saved")
                    .debug_selector(|| "journey-next-year-saved".into())
                    .w_full()
                    .p_4()
                    .rounded(px(8.))
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .text_size(px(16.))
                    .font_family(self.editorial_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.journey_text(text)),
            );
        }
        section = section.child(
            Textarea::new(&input)
                .aria_label(self.tr("写给明年", "A line for next year"))
                .w_full(),
        );
        let mut actions = h_flex().gap_2().items_center();
        actions = actions.child(
            Button::new("journey-next-year-save")
                .label(self.journey_copy("收下", "Keep it"))
                .font_family(self.ui_font())
                .text_size(px(TEXT_BODY))
                .debug_selector(|| "journey-next-year-save".into())
                .on_click(cx.listener(|this, _, _window, cx| this.save_journey_note(cx))),
        );
        actions = actions.child(
            Button::new("journey-next-year-dismiss")
                .label(self.journey_copy("不再显示", "Hide"))
                .ghost()
                .font_family(self.ui_font())
                .text_size(px(TEXT_BODY))
                .debug_selector(|| "journey-next-year-dismiss".into())
                .on_click(cx.listener(|this, _, _window, cx| {
                    this.journey.note_dismissed = true;
                    cx.notify();
                })),
        );
        Some(section.child(actions).into_any_element())
    }

    pub(super) fn journey(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let header = h_flex()
            .w_full()
            .justify_between()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_size(px(TEXT_DISPLAY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .font_family(self.display_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.journey_copy("阅读旅程", "Reading Journey")),
            )
            .child(
                Button::new("journey-back")
                    .label(self.journey_copy("返回", "Back"))
                    .ghost()
                    .font_family(self.ui_font())
                    .text_size(px(TEXT_BODY))
                    .debug_selector(|| "journey-back".into())
                    .on_click(
                        cx.listener(|this, _, window, cx| this.return_from_journey(window, cx)),
                    ),
            );

        let mut content = v_flex()
            .w_full()
            .max_w(px(1160.))
            .mx_auto()
            .gap_8()
            .child(header);

        // DESIGN §5「锁先于渲染和查询」：手账上锁时不聚合、不渲染任何阅读数据。
        if self.store.state.journal_locked {
            content = content.child(
                v_flex()
                    .id("journey-locked")
                    .debug_selector(|| "journey-locked".into())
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
                            .child(self.journey_copy("手账已上锁", "Journal is locked")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.journey_copy(
                                "解锁后才能回望读过的时间。",
                                "Unlock to look back at what you read.",
                            )),
                    ),
            );
            return v_flex()
                .id("journey-scroll")
                .track_scroll(&self.journey.scroll)
                .overflow_y_scroll()
                .size_full()
                .px_7()
                .py_6()
                .child(content)
                .into_any_element();
        }

        let snapshot = glow_core::journey::build_journey(
            &self.store.state,
            &today_ymd(),
            glow_core::journey::JOURNEY_MONTHS,
            self.theme(),
        );

        if snapshot.is_empty() {
            // 零数据：整页留白说明，不显示 0、不显示空图表。
            content = content.child(
                v_flex()
                    .id("journey-empty")
                    .debug_selector(|| "journey-empty".into())
                    .w_full()
                    .py_12()
                    .px_6()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.journey_copy("这里还留着白", "Nothing here yet")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.journey_copy(
                                "读过的时间、读完的书和停下的句子，会在你翻开书之后慢慢出现在这里。",
                                "Time read, finished books, and lines you stopped at will appear here once you open a book.",
                            )),
                    ),
            );
            return v_flex()
                .id("journey-scroll")
                .track_scroll(&self.journey.scroll)
                .overflow_y_scroll()
                .size_full()
                .px_7()
                .py_6()
                .child(content)
                .into_any_element();
        }

        content = content.child(self.journey_opening(&snapshot));
        if snapshot.has_spines() {
            content = content.child(self.journey_spines(&snapshot));
        }
        if snapshot.has_river() {
            content = content.child(self.journey_river(&snapshot));
        }
        if snapshot.has_sentences() {
            content = content.child(self.journey_sentences(&snapshot, cx));
        }
        if let Some(section) = self.journey_next_year(cx) {
            content = content.child(section);
        }

        v_flex()
            .id("journey-scroll")
            .track_scroll(&self.journey.scroll)
            .overflow_y_scroll()
            .size_full()
            .px_7()
            .py_6()
            .child(content)
            .into_any_element()
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod journey_ui_tests {
    use super::*;
    use core::prelude::v1::test;

    /// 零绩效硬约束（R15 §S2 / DESIGN §2.3）：整页渲染出去的文字里不得出现这些词。
    const FORBIDDEN: [&str; 12] = [
        "连续",
        "排名",
        "徽章",
        "编号",
        "断签",
        "超过",
        "目标",
        "进度",
        "%",
        "％",
        "第 1 本",
        "streak",
    ];

    fn journey_test_book(id: &str, title: &str, finished_at: Option<&str>) -> glow_core::Book {
        glow_core::Book {
            id: id.into(),
            title: title.into(),
            author: "作者".into(),
            format: "epub".into(),
            imported_at: "2026-01-01T00:00:00Z".into(),
            cover: None,
            location: None,
            bookmarks: vec![],
            highlights: vec![],
            progress: None,
            chapter: None,
            encoding: None,
            updated_at: None,
            companion: None,
            shelf_status: None,
            tags: vec![],
            finished_at: finished_at.map(str::to_owned),
            finish_letter: None,
            completion_ticket_no: None,
            total_reading_minutes: 0,
            source: None,
        }
    }

    fn journey_test_session(date: &str, minutes: u32, book_id: &str) -> glow_core::ReadingSession {
        glow_core::ReadingSession {
            id: format!("s-{date}"),
            book_id: Some(book_id.into()),
            date: date.into(),
            minutes,
            recorded_at: format!("{date}T20:00:00Z"),
            theme_id: Some("forest".into()),
            words: 0,
            wpm: 0,
            start_cfi: None,
            end_cfi: None,
            start_chapter: None,
            end_chapter: None,
            source: "local".into(),
            session_kind: "read".into(),
        }
    }

    fn journey_test_highlight(id: &str, text: &str, created_at: &str) -> glow_core::Highlight {
        glow_core::Highlight {
            id: id.into(),
            text: text.into(),
            cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
            created_at: created_at.into(),
            color: None,
            note: None,
        }
    }

    fn journey_store_with_data(dir: &std::path::Path) -> Store {
        let mut store = Store::open(dir.to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let mut finished =
            journey_test_book("b-finished", "旧日的书", Some("2026-11-02T09:00:00Z"));
        finished.highlights = vec![
            journey_test_highlight("h1", "第一句真实划线", "2026-10-01T09:00:00Z"),
            journey_test_highlight("h2", "第二句真实划线", "2026-11-01T09:00:00Z"),
        ];
        let mut reading = journey_test_book("b-reading", "在读的书", None);
        reading.highlights = vec![journey_test_highlight(
            "h3",
            "第三句真实划线",
            "2026-12-01T09:00:00Z",
        )];
        store.state.books = vec![finished, reading];
        store.state.reading_sessions = vec![
            journey_test_session("2026-10-01", 20, "b-finished"),
            journey_test_session("2026-11-01", 60, "b-finished"),
            journey_test_session("2026-12-01", 10, "b-reading"),
        ];
        store
    }

    fn assert_no_performance_text() {
        let rendered = take_rendered_journey_text();
        assert!(!rendered.is_empty(), "旅程页应当真的渲染出文字");
        for text in &rendered {
            for token in FORBIDDEN {
                assert!(
                    !text.contains(token),
                    "旅程页不得出现绩效词 `{token}`：{text}"
                );
            }
        }
    }

    #[gpui::test]
    fn journey_page_opens_and_renders_all_five_sections(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = journey_store_with_data(dir.path());
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            app.act(Action::OpenJourney, window, cx);
            assert_eq!(app.page, Page::Journey);
        });
        let _ = take_rendered_journey_text();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        for selector in [
            "journey-opening",
            "journey-spines",
            "journey-river",
            "journey-sentences",
            "journey-next-year",
        ] {
            assert!(
                cx.debug_bounds(selector).is_some(),
                "五段都应渲染：{selector}"
            );
        }
        assert!(cx.debug_bounds("journey-spine-0").is_some());
        assert!(cx.debug_bounds("journey-sentence-0").is_some());
        assert_no_performance_text();
        app.read_with(cx, |app, _| {
            assert_eq!(app.page, Page::Journey);
        });
    }

    #[gpui::test]
    fn empty_journey_shows_a_blank_note_without_empty_charts(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
            assert_eq!(app.page, Page::Journey);
        });
        let _ = take_rendered_journey_text();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("journey-empty").is_some());
        for selector in ["journey-spines", "journey-river", "journey-sentences"] {
            assert!(
                cx.debug_bounds(selector).is_none(),
                "零数据不得渲染空图表：{selector}"
            );
        }
        assert_no_performance_text();
    }

    #[gpui::test]
    fn locked_journal_renders_no_reading_data_on_the_journey_page(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = journey_store_with_data(dir.path());
        store.state.journal_locked = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
        });
        let _ = take_rendered_journey_text();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("journey-locked").is_some());
        for selector in ["journey-spines", "journey-river", "journey-sentences"] {
            assert!(
                cx.debug_bounds(selector).is_none(),
                "锁态不得查询或渲染：{selector}"
            );
        }
    }

    #[gpui::test]
    fn locked_journal_never_touches_the_next_year_file_on_entry(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = journey_store_with_data(dir.path());
        store.state.journal_locked = true;
        let note_path = dir.path().join(JOURNEY_NOTE_FILE);
        fs::write(&note_path, "去年写给明年的一句。").unwrap();
        let before = fs::metadata(&note_path).unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
            assert_eq!(app.page, Page::Journey);
            assert!(
                app.journey.note_input.is_none(),
                "锁态不得创建输入框（建框即取数）"
            );
            assert!(
                app.journey.note_saved.is_none(),
                "锁态不得把磁盘内容取进内存"
            );
        });
        let after = fs::metadata(&note_path).unwrap();
        assert_eq!(
            before.modified().ok(),
            after.modified().ok(),
            "锁态进入旅程页不得触碰 journey-next-year.txt"
        );
        assert_eq!(
            fs::read_to_string(&note_path).unwrap(),
            "去年写给明年的一句。",
            "锁态进入旅程页不得改写磁盘内容"
        );
        let _ = take_rendered_journey_text();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("journey-locked").is_some());
        assert!(
            cx.debug_bounds("journey-next-year").is_none(),
            "锁态不得渲染「写给明年」区"
        );
        let rendered = take_rendered_journey_text();
        for text in &rendered {
            for leaked in ["第一句真实划线", "旧日的书", "在读的书", "去年写给明年"]
            {
                assert!(
                    !text.contains(leaked),
                    "锁态不得渲染任何阅读数据：`{leaked}` 出现在 `{text}`"
                );
            }
        }
    }

    #[gpui::test]
    fn locking_the_journal_drops_journey_and_journal_derived_caches(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = journey_store_with_data(dir.path());
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
            assert!(app.journey.note_input.is_some());
            app.journey.note_saved = Some("写给明年的一句。".into());
            *app.journal_prompt_line.borrow_mut() = Some(None);
            *app.journal_draft_disk.borrow_mut() = Some("写了一半的话".into());
            app.invalidate_sensitive_state_on_lock(window, cx);
            assert!(app.journey.note_saved.is_none(), "上锁即清 note_saved");
            assert!(app.journey.note_input.is_none(), "上锁即弃输入框");
            assert!(
                app.journal_prompt_line.borrow().is_none(),
                "上锁即清派生提示"
            );
            assert!(
                app.journal_draft_disk.borrow().is_none(),
                "上锁即清草稿磁盘缓存"
            );
        });
    }

    #[gpui::test]
    fn locked_journal_refuses_to_save_a_line_for_next_year(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = journey_store_with_data(dir.path());
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
            let input = app.journey.note_input.clone().expect("未锁时建输入框");
            input.update(cx, |state, cx| {
                state.set_value("锁上之后不许写。", window, cx)
            });
            app.store.state.journal_locked = true;
            app.save_journey_note(cx);
            assert!(app.journey.note_saved.is_none(), "锁态不得落盘");
        });
        assert!(
            !dir.path().join(JOURNEY_NOTE_FILE).exists(),
            "锁态不得写出 journey-next-year.txt"
        );
    }

    #[gpui::test]
    fn river_tiers_meet_the_graphical_contrast_floor(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.read_with(cx, |app, _| {
            let paper = glow_core::theme::color(&app.theme().paper).unwrap();
            for level in 1..=3u8 {
                let ratio = glow_core::theme::contrast_u32(app.journey_tier_hex(level), paper);
                assert!(
                    ratio >= 3.0,
                    "{level} 档对纸面只有 {ratio:.2}:1，不得低于 3:1"
                );
            }
            // 0 档不填色：1px 结构线不承载数据，不参与图形对比度门槛。
            let line = glow_core::theme::contrast_u32(app.journey_tier_line_hex(), paper);
            assert!(line < 3.0, "0 档应当是结构线而不是实心墨色（{line:.2}:1）");
        });
    }

    #[gpui::test]
    fn escape_returns_to_the_journal_and_restores_the_scroll_position(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            cx.bind_keys(bindings());
        });
        let dir = tempfile::tempdir().unwrap();
        let mut store = journey_store_with_data(dir.path());
        // 手账时间线要有足够多的条目才会真的可滚动；条目太少时布局会把偏移钳回 0，
        // 「恢复滚动位置」就无从测起。直接写 state（与 journey_store_with_data 一样不落盘：
        // 这份夹具的书 id 不是 64 位十六进制，过不了 save() 的校验）。
        for i in 0..40 {
            store.state.journal.push(glow_core::model::JournalEntry {
                id: format!("journey-journal-{i}"),
                created_at: format!("2026-12-{:02}T12:00:00Z", (i % 28) + 1),
                kind: "mood".into(),
                mood: None,
                input: format!("第 {i} 条手账，写长一点，让时间线超出窗口高度。"),
                echo: glow_core::echo::respond("写长一点，让时间线超出窗口高度。", None),
                location: None,
                favorite: false,
            });
        }
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        app.update_in(cx, |app, window, cx| {
            app.mood_scroll.set_offset(point(px(0.), px(-42.)));
            assert_eq!(
                app.mood_scroll.offset(),
                point(px(0.), px(-42.)),
                "手账页必须真的能滚到这个位置，否则本用例测不到恢复"
            );
            app.act(Action::OpenJourney, window, cx);
            assert_eq!(app.page, Page::Journey);
            window.focus(&app.focus, cx);
            cx.notify();
        });
        cx.simulate_keystrokes("escape");
        app.read_with(cx, |app, _| {
            assert_eq!(app.page, Page::Journal, "Esc 必须原路返回手账");
            assert_eq!(app.mood_scroll.offset(), point(px(0.), px(-42.)));
        });
    }

    #[gpui::test]
    fn keeping_a_line_for_next_year_writes_it_to_the_local_data_dir(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = journey_store_with_data(dir.path());
        let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OpenJourney, window, cx);
            let input = app.journey.note_input.clone().expect("入口应创建输入框");
            input.update(cx, |state, cx| {
                state.set_value("明年也慢慢读。", window, cx)
            });
            app.save_journey_note(cx);
            assert_eq!(app.journey.note_saved.as_deref(), Some("明年也慢慢读。"));
        });
        let saved = fs::read_to_string(dir.path().join(JOURNEY_NOTE_FILE)).unwrap();
        assert_eq!(saved.trim(), "明年也慢慢读。");
        // 重新进入时原样取回，不弹任何提醒。
        app.update_in(cx, |app, window, cx| {
            app.return_from_journey(window, cx);
            app.open_journey(window, cx);
            assert_eq!(app.journey.note_saved.as_deref(), Some("明年也慢慢读。"));
        });
    }
}
