use super::*;

impl ReadingApp {
    pub(super) fn all_themes(&self) -> Vec<ReadingTheme> {
        let mut list = themes();
        list.extend(self.store.state.custom_themes.clone());
        list
    }
    pub(super) fn fill_fields(&self, t: &ReadingTheme, window: &mut Window, cx: &mut App) {
        let values = vec![
            t.name.clone(),
            t.background.clone(),
            t.paper.clone(),
            t.text.clone(),
            t.muted.clone(),
            t.accent.clone(),
            t.font.clone(),
            t.font_size.to_string(),
            t.line_height.to_string(),
            t.width.to_string(),
            t.overlay.to_string(),
            t.volume.to_string(),
            String::new(),
        ];
        for (field, value) in self.fields.iter().zip(values) {
            field.update(cx, |s, cx| s.set_value(value, window, cx));
        }
    }
    pub(super) fn read_fields(&self, cx: &App) -> anyhow::Result<ReadingTheme> {
        let mut t = self.draft.clone().ok_or_else(|| {
            anyhow::anyhow!(
                "{}",
                self.tr(
                    "请先创建主题",
                    "Please create or select a theme draft first"
                )
            )
        })?;
        let v = self
            .fields
            .iter()
            .map(|f| f.read(cx).value().to_string())
            .collect::<Vec<_>>();
        t.name = v[0].clone();
        t.background = v[1].clone();
        t.paper = v[2].clone();
        t.text = v[3].clone();
        t.muted = v[4].clone();
        t.accent = v[5].clone();
        t.font = v[6].clone();
        t.font_size = v[7].parse()?;
        t.line_height = v[8].parse()?;
        t.width = v[9].parse()?;
        t.overlay = v[10].parse()?;
        t.volume = v[11].parse()?;
        Ok(t)
    }
    pub(super) fn is_dark(&self) -> bool {
        glow_core::theme::is_dark_hex(&self.theme().paper)
    }
    pub(super) fn danger_hex(&self) -> u32 {
        if self.is_dark() { 0xe68a82 } else { 0xb43d2c }
    }
    pub(super) fn success_hex(&self) -> u32 {
        if self.is_dark() { 0x78c29b } else { 0x2b6b4a }
    }
    pub(super) fn warning_hex(&self) -> u32 {
        if self.is_dark() { 0xdfac60 } else { 0x8d551a }
    }
    pub(super) fn input_border_hex(&self) -> u32 {
        let t = self.theme();
        let paper = hex(&t.paper);
        let ink = hex(&t.text);
        let preferred = if self.is_dark() {
            0x64788e
        } else if matches!(t.id.as_str(), "paper" | "spirited" | "kiki") {
            0x7b736a
        } else {
            0x6b7f94
        };
        glow_core::theme::derive_functional_border(paper, ink, preferred)
    }
    /// Adapts a public-domain catalog card accent hex so it stays WCAG AA legible (<80% sat) on both light and dark paper.
    pub(super) fn catalog_accent_hex(&self, raw_hex: &str) -> u32 {
        let t = self.theme();
        let paper = hex(&t.paper);
        let accent = hex(&t.accent);
        let raw = hex(raw_hex);
        let ok = |c: u32| {
            glow_core::theme::contrast_u32(c, paper) >= 4.5
                && glow_core::theme::hsl_saturation(c) < 0.80
        };
        if ok(raw) {
            return raw;
        }
        let target = hex(&t.text);
        for step in 1..=10 {
            let alpha = step as f32 * 0.08;
            let blended = glow_core::theme::blend_over(target, alpha, raw);
            if ok(blended) {
                return blended;
            }
        }
        accent
    }
    #[allow(dead_code)]
    pub(super) fn is_prism(&self) -> bool {
        self.theme().id == "prism"
    }
    #[cfg(all(test, feature = "ui-test"))]
    pub(super) fn is_sky(&self) -> bool {
        self.theme().id == "forest"
    }
    #[allow(dead_code)]
    pub(super) fn is_scenic_space(&self) -> bool {
        Self::is_scenic_space_id(&self.theme().id)
    }
    pub(super) fn is_scenic_space_id(id: &str) -> bool {
        matches!(
            id,
            "forest" | "totoro" | "spirited" | "howl" | "kiki" | "lantern"
        )
    }
    pub(super) fn scene_asset_for(id: &str) -> Option<&'static str> {
        match id {
            "forest" => Some("scene.png"),
            "totoro" => Some("scene-totoro.png"),
            "spirited" => Some("scene-spirited.png"),
            "howl" => Some("scene-howl.png"),
            "kiki" => Some("scene-kiki.png"),
            "lantern" => Some("scene-lantern.png"),
            "night" => Some("scene-night.png"),
            "prism" => Some("scene-prism.png"),
            _ => None,
        }
    }
    pub(super) fn theme_display_name(theme: &ReadingTheme, locale: i18n::Locale) -> String {
        if !locale.is_english() {
            return theme.name.clone();
        }
        let localized = match (theme.id.as_str(), theme.name.as_str()) {
            ("forest", "晴空旧书房" | "林间暖光") => Some("Sunlit Study"),
            ("paper", "素纸晨光" | "素纸") => Some("Morning Paper"),
            ("night", "静夜台灯" | "静夜") => Some("Night Lamp"),
            ("prism", "月夜星砂" | "星空棱镜" | "黑曜棱镜") => Some("Moonlit Slate"),
            ("totoro", "夏风樟树下" | "龙猫林荫") => Some("Camphor Shade"),
            ("spirited", "浅海晚风号" | "千寻海轨") => Some("Evening Tide"),
            ("howl", "山谷秘密花园" | "哈尔花原") => Some("Meadow Breeze"),
            ("kiki", "海港烘焙屋" | "魔女海镇") => Some("Harbor Bakery"),
            ("lantern", "雨夜灯笼巷" | "汤屋灯夜") => Some("Lantern Alley"),
            _ => None,
        };
        localized
            .map(str::to_owned)
            .unwrap_or_else(|| theme.name.clone())
    }
    pub(super) fn theme_card_meta(id: &str, locale: i18n::Locale) -> &'static str {
        if locale.is_english() {
            return match id {
                "forest" => "Bright clouds & high-window desk, clear and airy",
                "totoro" => "Ancient camphor shade & soft breeze, warm afternoon light",
                "spirited" => "Shallow twilight sea & distant lighthouse, unhurried dusk",
                "howl" => "Morning mist & alpine meadow, crisp and spacious",
                "kiki" => "Red-tile harbor & sunlit sill, warm everyday calm",
                "lantern" => "Warm lanterns on a rainy alley, cozy late-night reading",
                "paper" => "Classic warm uncoated paper, pure focus on text",
                "night" => "Low-glare deep ink night mode for quiet reading",
                "prism" => "Calm steel-blue slate sanctuary for late-night reading",
                _ => "Custom reading space crafted by you",
            };
        }
        match id {
            "forest" => "蓝天流云与高窗书桌，清澈舒展",
            "totoro" => "古樟树荫与林间晴雨，暖光午后",
            "spirited" => "浅海黄昏与远岸灯塔，卸下疲惫",
            "howl" => "晨雾花海与雪山微风，轻盈开阔",
            "kiki" => "红瓦海港与暖阳窗台，惬意日常",
            "lantern" => "暖灯雨窗与静谧暮川，夜间暖光",
            "paper" => "温润古典素纸，专注文字本身",
            "night" => "低亮度青墨夜色，静心深读",
            "prism" => "低饱和深蓝灰夜间暖光，安静沉稳",
            _ => "你亲手调制的私人阅读空间",
        }
    }
    pub(super) fn theme_cover_palette(&self) -> [u32; 4] {
        let t = self.theme();
        match t.id.as_str() {
            "forest" => [0x2b6294, 0x3b729c, 0x385e82, 0x4b6b8e],
            "paper" => [0x7a573b, 0x62584c, 0x566458, 0x6b564a],
            "totoro" => [0x365c43, 0x4b6f50, 0x5c6d4c, 0x3d5c52],
            "spirited" => [0x8c4442, 0x6b4c5e, 0x456278, 0x995d4c],
            "howl" => [0x554c82, 0x6e5a88, 0x48667d, 0x7b6078],
            "kiki" => [0x9c5739, 0x7c5a44, 0x3f6478, 0xa16f43],
            "night" => [0x284d42, 0x2d4854, 0x3c5246, 0x2f434a],
            "lantern" => [0x6e322e, 0x4d354a, 0x7a5032, 0x384359],
            "prism" => [0x2a3e54, 0x344a62, 0x2c4252, 0x394b5e],
            _ => {
                let bg = hex(&t.background);
                let paper = hex(&t.paper);
                let text = hex(&t.text);
                let accent = hex(&t.accent);
                let muted = hex(&t.muted);
                [
                    glow_core::theme::blend_over(accent, 0.72, bg),
                    glow_core::theme::blend_over(muted, 0.68, paper),
                    glow_core::theme::blend_over(text, 0.52, accent),
                    glow_core::theme::blend_over(accent, 0.55, text),
                ]
            }
        }
    }
    /// Theme-derived book spine shadow crease (replaces hardcoded pure black).
    pub(super) fn spine_shadow_color(&self) -> Hsla {
        let t = self.theme();
        let base = if self.is_dark() {
            glow_core::theme::blend_over(hex(&t.background), 0.78, 0x0a0d12)
        } else {
            hex(&t.text)
        };
        rgb(base)
            .opacity(if self.is_dark() { 0.34 } else { 0.24 })
            .into()
    }
    /// Unified theme-derived modal backdrop scrim (replaces scattered hardcoded dark overlays).
    pub(super) fn modal_scrim(&self) -> Hsla {
        let t = self.theme();
        let dark = self.is_dark();
        let scrim_rgb = if dark {
            glow_core::theme::blend_over(hex(&t.background), 0.72, 0x080b10)
        } else {
            glow_core::theme::blend_over(hex(&t.text), 0.80, hex(&t.background))
        };
        rgb(scrim_rgb)
            .opacity(if dark { 0.72 } else { 0.48 })
            .into()
    }
    #[allow(dead_code)]
    pub(super) fn theme_hud_palette(&self) -> (u32, Rgba) {
        match self.theme().id.as_str() {
            "forest" => (0x133352, rgb(0xbae6fd)),
            "totoro" => (0x183022, rgb(0xd9f2d0)),
            "spirited" => (0x361d24, rgb(0xffdfc9)),
            "howl" => (0x241f3d, rgb(0xe4dcff)),
            "kiki" => (0x382418, rgb(0xffe6bd)),
            "lantern" => (0x1a1322, rgb(0xfde2a6)),
            _ => (0x0b1512, rgb(0xf5dc9c)),
        }
    }
    pub(super) fn schedule_motion_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.frame_scheduled || self.theme().reduced_motion {
            return;
        }
        self.motion_frame_requests += 1;
        self.record_perf_motion_frame("schedule_motion_frame");
        if cfg!(test) || self.is_smoke() {
            return;
        }
        self.frame_scheduled = true;
        cx.on_next_frame(window, |this, _, cx| {
            this.frame_scheduled = false;
            cx.notify();
        });
    }
    #[allow(dead_code)]
    pub(super) fn scene_asset(&self) -> &'static str {
        Self::scene_asset_for(&self.theme().id).unwrap_or("scene.png")
    }
    pub(super) fn motion_snapshot(&self) -> MotionSnapshot {
        let t = self.theme();
        let active_mood = if self.page == Page::Journal {
            Some(self.mood.clone())
        } else {
            self.store
                .state
                .journal
                .first()
                .and_then(|entry| entry.mood.clone())
        };
        self.motion.snapshot(
            ThemeAtmosphere::from_theme_id(&t.id),
            hex(&t.accent),
            self.is_dark(),
            t.reduced_motion,
            active_mood,
        )
    }
    pub(super) fn focus_timer_progress(&self) -> Option<(f32, u32)> {
        let started = self.focus_timer_started?;
        let elapsed = started.elapsed().as_secs_f32();
        let total = (self.focus_timer_total_secs as f32).max(1.0);
        let ratio = (elapsed / total).clamp(0.0, 1.0);
        let remaining_secs = (self.focus_timer_total_secs as f32 - elapsed)
            .max(0.0)
            .ceil() as u32;
        Some((ratio, remaining_secs))
    }
    pub(super) fn overall_reading_progress(&self) -> f32 {
        if let Some((ratio, _)) = self.focus_timer_progress() {
            return ratio.clamp(0.0, 1.0);
        }
        if let Some(active_id) = self
            .active_book
            .as_ref()
            .or(self.store.state.last_book.as_ref())
            && let Some(book) = self.store.state.books.iter().find(|b| &b.id == active_id)
            && let Some(p) = book.progress
        {
            return p.clamp(0.0, 1.0);
        }
        self.store
            .state
            .books
            .iter()
            .filter_map(|b| b.progress)
            .fold(0.0_f32, f32::max)
            .clamp(0.0, 1.0)
    }
    pub(super) fn daily_rediscovery(&self) -> Option<DailyRediscovery> {
        let mut pool: Vec<RediscoveryItem> = Vec::new();
        for book in &self.store.state.books {
            for hl in &book.highlights {
                pool.push((
                    hl.text.clone(),
                    if self.locale().is_english() {
                        book.title.clone()
                    } else {
                        format!("《{}》", book.title)
                    },
                    Some((book.id.clone(), hl.cfi.clone())),
                ));
            }
        }
        if pool.is_empty() && !self.store.state.journal_locked {
            let en = self.locale().is_english();
            for entry in self
                .store
                .state
                .journal
                .iter()
                .filter(|e| e.favorite && !self.is_journal_entry_pending_delete(&e.id))
            {
                let target = entry
                    .location
                    .as_ref()
                    .filter(|loc| {
                        glow_core::model::valid_cfi(&loc.cfi)
                            && self.store.state.books.iter().any(|b| b.id == loc.book_id)
                    })
                    .map(|loc| (loc.book_id.clone(), loc.cfi.clone()));
                if entry.kind == "ticket" {
                    let (clean_title, clean_author) = echo::clean_ticket_title_parts(entry, en);
                    let text = echo::ticket_primary_excerpt(entry)
                        .or_else(|| echo::real_journal_reply(entry))
                        .map(str::to_owned);
                    let Some(text) = text else {
                        continue;
                    };
                    let source = match clean_author {
                        Some(author) => format!("{clean_title} · {author}"),
                        None => clean_title,
                    };
                    pool.push((text, source, target));
                } else {
                    let text = if !entry.input.trim().is_empty() {
                        Some(entry.input.trim().to_owned())
                    } else {
                        echo::real_journal_reply(entry).map(str::to_owned)
                    };
                    let Some(text) = text else {
                        continue;
                    };
                    let source = entry
                        .mood
                        .as_ref()
                        .filter(|m| !m.trim().is_empty())
                        .map(|m| {
                            let m_label = i18n::mood_name(self.locale(), m);
                            if en {
                                format!("Starred Mood · {m_label}")
                            } else {
                                format!("收藏心情 · {m_label}")
                            }
                        })
                        .unwrap_or_else(|| self.tr("收藏回响", "Starred Echo").into());
                    pool.push((text, source, target));
                }
            }
        }
        let total = pool.len();
        if total == 0 {
            return None;
        }
        let day = time::OffsetDateTime::now_local()
            .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
            .ordinal() as usize;
        let idx = (day + self.rediscovery_offset) % total;
        let (text, source, target) = pool.into_iter().nth(idx)?;
        Some((text, source, target, total))
    }
    pub(super) fn border_subtle(&self) -> Hsla {
        rgb(hex(&self.theme().text)).opacity(0.12).into()
    }
    pub(super) fn border_strong(&self) -> Hsla {
        rgb(hex(&self.theme().text))
            .opacity(if self.is_dark() { 0.24 } else { 0.22 })
            .into()
    }
    pub(super) fn card_surface(&self) -> Rgba {
        rgb(hex(&self.theme().paper))
    }
    pub(super) fn subtle_surface(&self) -> Hsla {
        let t = self.theme();
        if self.is_dark() {
            rgb(hex(&t.background)).opacity(0.92).into()
        } else {
            rgb(hex(&t.background)).opacity(0.85).into()
        }
    }
    pub(super) fn hover_surface(&self) -> Hsla {
        let t = self.theme();
        rgb(hex(&t.accent))
            .opacity(if self.is_dark() { 0.16 } else { 0.10 })
            .into()
    }
    pub(super) fn active_surface(&self) -> Hsla {
        let t = self.theme();
        rgb(hex(&t.accent))
            .opacity(if self.is_dark() { 0.24 } else { 0.16 })
            .into()
    }
    /// 纸面顶部的 1px 强调色高光线。
    ///
    /// 最后一个调用点是首启遮罩 `modals.rs::render_welcome`（基线 `4b65205` 的 `modals.rs:410`）；
    /// shelf-craft lane 把三步遮罩改成就地隐私便签后不再需要它。更早的「关于」「确认」两个对话框
    /// 在 `d4070de`（app.rs 拆成 app/ 子模块）时就没把调用带过来。恢复调用会改变现有对话框的渲染，
    /// 不属于本轮门禁修复的范围，因此保留实现并显式豁免；接线时应连同对话框一起改。
    #[allow(dead_code)]
    pub(super) fn specular_line(&self) -> Div {
        div()
            .w_full()
            .h(px(1.))
            .bg(rgb(hex(&self.theme().accent)).opacity(if self.is_dark() { 0.26 } else { 0.20 }))
    }
    pub(super) fn waveform_bars(&self, active: bool, heights: &[f32]) -> Div {
        if !active {
            return div();
        }
        let t = self.theme();
        let animate = !t.reduced_motion;
        let mut row = h_flex().gap_1().items_center().h(px(18.));
        for (idx, h) in heights.iter().enumerate() {
            let dyn_h = if animate {
                let wave = (self.motion.phase * 2.6 + idx as f32 * 0.78).sin() * 0.34 + 0.86;
                (*h * wave).clamp(4.0, 16.0)
            } else {
                *h
            };
            let opacity = if idx % 2 == 0 { 0.94 } else { 0.68 };
            let bar_bg: Hsla = rgb(hex(&t.accent)).opacity(opacity).into();
            row = row.child(div().w(px(3.)).h(px(dyn_h)).rounded_full().bg(bar_bg));
        }
        row
    }
    pub(super) fn breathing_visible(&self) -> bool {
        self.breathing_started.is_some() || self.journal_breathing_open
    }
    pub(super) fn render_toggle_switch(
        &self,
        id: &'static str,
        label: &str,
        checked: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme();
        h_flex()
            .id(id)
            .debug_selector({
                let id = id.to_owned();
                move || id.clone()
            })
            .cursor_pointer()
            .min_h(px(32.))
            .gap_2p5()
            .items_center()
            .px_2p5()
            .py_1p5()
            .rounded_xl()
            .hover(|s| s.bg(self.hover_surface()))
            .active(|s| s.bg(self.active_surface()))
            .on_click(cx.listener(move |this, _, window, cx| this.act(action.clone(), window, cx)))
            .child(
                div()
                    .text_size(px(TEXT_BODY))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(label.to_owned()),
            )
            .child(self.switch_pill_visual(checked))
    }
    pub(super) fn switch_pill_visual(&self, checked: bool) -> Div {
        let t = self.theme();
        let accent_hex = hex(&t.accent);
        let track_bg: Hsla = if checked {
            rgb(accent_hex).into()
        } else {
            rgb(hex(&t.background)).into()
        };
        let track_border: Hsla = if checked {
            rgb(accent_hex).into()
        } else {
            rgb(self.input_border_hex()).into()
        };
        let thumb_bg: Rgba = if checked {
            rgb(hex(&t.paper))
        } else {
            rgb(hex(&t.muted))
        };
        h_flex()
            .flex_shrink_0()
            .w(px(40.))
            .h(px(22.))
            .px(px(2.))
            .items_center()
            .justify_between()
            .rounded_full()
            .bg(track_bg)
            .border_1()
            .border_color(track_border)
            .when(!checked, |el| {
                el.child(div().size(px(18.)).rounded_full().bg(thumb_bg))
                    .child(div().w(px(16.)))
            })
            .when(checked, |el| {
                el.child(div().w(px(16.)))
                    .child(div().size(px(18.)).rounded_full().bg(thumb_bg))
            })
    }
    pub(super) fn render_switch_setting_row(
        &self,
        id: &'static str,
        title: &str,
        desc: &str,
        checked: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme();
        h_flex()
            .id(id)
            .debug_selector({
                let id = id.to_owned();
                move || id.clone()
            })
            .cursor_pointer()
            .w_full()
            .min_h(px(44.))
            .justify_between()
            .items_center()
            .gap_3()
            .p_3()
            .rounded_xl()
            .bg(rgb(hex(&t.background)).opacity(if self.is_dark() { 0.56 } else { 0.62 }))
            .border_1()
            .border_color(self.border_subtle())
            .hover(|s| {
                s.bg(self.hover_surface())
                    .border_color(rgb(hex(&t.accent)).opacity(0.45))
            })
            .active(|s| s.bg(self.active_surface()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(action.clone(), window, cx);
            }))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_0p5()
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(title.to_owned()),
                    )
                    .when(!desc.is_empty(), |col| {
                        col.child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(desc.to_owned()),
                        )
                    }),
            )
            .child(self.switch_pill_visual(checked))
    }
    pub(super) fn render_labeled_field(
        &self,
        label_selector: &'static str,
        label: &str,
        input: AnyElement,
    ) -> Div {
        let t = self.theme();
        v_flex()
            .w_full()
            .gap_1p5()
            .child(
                div()
                    .debug_selector(move || label_selector.to_owned())
                    .text_size(px(TEXT_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(label.to_owned()),
            )
            .child(input)
    }
    pub(super) fn render_segmented_control<T: Clone + PartialEq + 'static>(
        &self,
        prefix: &'static str,
        options: Vec<SegmentedOption<'_, T>>,
        current: &T,
        to_action: impl Fn(T) -> Action + Clone + 'static,
        cx: &Context<Self>,
    ) -> Div {
        let t = self.theme();
        let mut bar = h_flex()
            .p_1()
            .gap_1()
            .items_center()
            .flex_wrap()
            .rounded_xl()
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle());
        for (idx, opt) in options.into_iter().enumerate() {
            let active = &opt.value == current;
            let action = to_action(opt.value);
            let selector = opt.selector;
            let label = opt.label.to_owned();
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("{prefix}-{idx}")))
                    .debug_selector(move || selector.to_owned())
                    .aria_label(label.clone())
                    .cursor_pointer()
                    .min_h(px(32.))
                    .px_3()
                    .py_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .bg(if active {
                        self.card_surface().into()
                    } else {
                        Hsla::transparent_black()
                    })
                    .hover(|s| {
                        if active {
                            s
                        } else {
                            s.bg(self.hover_surface())
                        }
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
                        this.act(action.clone(), window, cx);
                    }))
                    .child(label),
            );
        }
        bar
    }
    pub(super) fn slider_value_from_x(&self, target: SliderTarget, x: Pixels) -> Option<f32> {
        let bounds = self.slider_bounds[target.index()]
            .lock()
            .ok()
            .and_then(|g| *g)?;
        let (min, max, step) = target.spec();
        let pad = 10.0_f32;
        let track_w = (f32::from(bounds.size.width) - pad * 2.0).max(8.0);
        let frac = ((f32::from(x) - (f32::from(bounds.origin.x) + pad)) / track_w).clamp(0.0, 1.0);
        let raw = min + frac * (max - min);
        let stepped = ((raw - min) / step).round() * step + min;
        Some(stepped.clamp(min, max))
    }
    pub(super) fn apply_slider_value(
        &mut self,
        target: SliderTarget,
        value: f32,
        commit: bool,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        let (min, max, step) = target.spec();
        let snapped = (((value.clamp(min, max) - min) / step).round() * step + min).clamp(min, max);
        match target {
            SliderTarget::ReaderFontSize => {
                let next = snapped.round().clamp(16.0, 32.0);
                let changed = self.store.state.reader_font_size != Some(next);
                self.store.state.reader_font_size = Some(next);
                if changed || commit {
                    self.configure(cx);
                }
                if commit {
                    self.save();
                }
            }
            SliderTarget::ReaderLineHeight => {
                let next = ((snapped * 10.0).round() / 10.0).clamp(1.5, 2.2);
                let changed = self.store.state.reader_line_height != Some(next);
                self.store.state.reader_line_height = Some(next);
                if changed || commit {
                    self.configure(cx);
                }
                if commit {
                    self.save();
                }
            }
            SliderTarget::ReaderWidth => {
                let next = (snapped.round() as u32).clamp(540, 820);
                let changed = self.store.state.reader_width != Some(next);
                self.store.state.reader_width = Some(next);
                if changed || commit {
                    self.configure(cx);
                }
                if commit {
                    self.save();
                }
            }
            SliderTarget::MixTrack(preset) => {
                let next = ((snapped * 20.0).round() / 20.0).clamp(0.0, 1.0);
                preset.set_mix_value(&mut self.store.state.soundscape_mix, next);
                self.store.state.soundscape_preset = Some(preset.id().into());
                if self.store.state.soundscape_mix.is_silent() {
                    self.stop_audio_smoothly();
                } else if let Some((_, _, Some(handle))) = &self.audio {
                    handle.apply_mix(&self.active_soundscape_mix());
                } else if commit {
                    self.stop_radio_if_playing();
                    let _ = self.start_audio(true);
                }
                if commit {
                    self.save();
                }
            }
            SliderTarget::MasterVolume => {
                let next = ((snapped * 20.0).round() / 20.0).clamp(0.05, 1.0);
                self.store.state.theme.volume = next;
                if let Some(preview) = &mut self.preview {
                    preview.volume = next;
                }
                if let Some((_, sink, _)) = &self.audio {
                    sink.set_volume(next);
                }
                if commit {
                    self.save();
                }
            }
            SliderTarget::DraftFontSize => {
                let next = snapped.round().clamp(14.0, 36.0);
                if let Some(d) = &mut self.draft {
                    d.font_size = next;
                }
                if let Some(win) = window {
                    self.fields[7].update(cx, |s, cx| s.set_value(format!("{next:.0}"), win, cx));
                }
            }
            SliderTarget::DraftLineHeight => {
                let next = ((snapped * 10.0).round() / 10.0).clamp(1.3, 2.6);
                if let Some(d) = &mut self.draft {
                    d.line_height = next;
                }
                if let Some(win) = window {
                    self.fields[8].update(cx, |s, cx| s.set_value(format!("{next:.1}"), win, cx));
                }
            }
            SliderTarget::DraftWidth => {
                let next = (snapped.round() as u32).clamp(400, 1100);
                if let Some(d) = &mut self.draft {
                    d.width = next;
                }
                if let Some(win) = window {
                    self.fields[9].update(cx, |s, cx| s.set_value(format!("{next}"), win, cx));
                }
            }
            SliderTarget::DraftOverlay => {
                let next = ((snapped * 20.0).round() / 20.0).clamp(0.0, 1.0);
                if let Some(d) = &mut self.draft {
                    d.overlay = next;
                }
                if let Some(win) = window {
                    self.fields[10].update(cx, |s, cx| s.set_value(format!("{next:.2}"), win, cx));
                }
            }
            SliderTarget::DraftVolume => {
                let next = ((snapped * 20.0).round() / 20.0).clamp(0.05, 1.0);
                if let Some(d) = &mut self.draft {
                    d.volume = next;
                }
                if let Some(win) = window {
                    self.fields[11].update(cx, |s, cx| s.set_value(format!("{next:.2}"), win, cx));
                }
            }
        }
    }
    pub(super) fn step_slider_via_action(
        &mut self,
        target: SliderTarget,
        delta: i8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            SliderTarget::ReaderFontSize => self.act(Action::TypeSize(delta), window, cx),
            SliderTarget::ReaderLineHeight => self.act(Action::TypeLeading(delta), window, cx),
            SliderTarget::ReaderWidth => self.act(Action::TypeWidth(delta as i16), window, cx),
            SliderTarget::MasterVolume => self.act(Action::AudioVolume(delta), window, cx),
            _ => {
                let (min, max, step) = target.spec();
                let cur = self.current_slider_value(target);
                let next_val = (cur + delta as f32 * step).clamp(min, max);
                self.apply_slider_value(target, next_val, true, Some(window), cx);
                cx.notify();
            }
        }
    }
    pub(super) fn current_slider_value(&self, target: SliderTarget) -> f32 {
        match target {
            SliderTarget::ReaderFontSize => self.effective_reader_font_size(),
            SliderTarget::ReaderLineHeight => self.effective_reader_line_height(),
            SliderTarget::ReaderWidth => self.effective_reader_width() as f32,
            SliderTarget::MixTrack(preset) => preset.mix_value(&self.store.state.soundscape_mix),
            SliderTarget::MasterVolume => self.theme().volume.clamp(0.05, 1.0),
            SliderTarget::DraftFontSize => self
                .draft
                .as_ref()
                .map(|d| d.font_size)
                .unwrap_or_else(|| self.theme().font_size),
            SliderTarget::DraftLineHeight => self
                .draft
                .as_ref()
                .map(|d| d.line_height)
                .unwrap_or_else(|| self.theme().line_height),
            SliderTarget::DraftWidth => self
                .draft
                .as_ref()
                .map(|d| d.width as f32)
                .unwrap_or_else(|| self.theme().width as f32),
            SliderTarget::DraftOverlay => self.draft.as_ref().map(|d| d.overlay).unwrap_or(0.86),
            SliderTarget::DraftVolume => self.draft.as_ref().map(|d| d.volume).unwrap_or(0.55),
        }
    }
    pub(super) fn begin_slider_drag(
        &mut self,
        target: SliderTarget,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_slider_drag = Some(target);
        if let Some(val) = self.slider_value_from_x(target, pos.x) {
            self.apply_slider_value(target, val, false, Some(window), cx);
        }
        cx.notify();
    }
    pub(super) fn update_slider_drag(
        &mut self,
        pos: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.active_slider_drag else {
            return;
        };
        if let Some(val) = self.slider_value_from_x(target, pos.x) {
            self.apply_slider_value(target, val, false, Some(window), cx);
        }
    }
    pub(super) fn finish_slider_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.active_slider_drag.take() else {
            return;
        };
        let cur = self.current_slider_value(target);
        self.apply_slider_value(target, cur, true, Some(window), cx);
        cx.notify();
    }
    pub(super) fn render_interactive_slider(
        &self,
        id: &'static str,
        target: SliderTarget,
        value: f32,
        aria_label: &str,
        window: &Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme();
        let idx = target.index();
        let (min, max, step) = target.spec();
        let frac = if max > min {
            ((value - min) / (max - min)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let is_dragging = self.active_slider_drag == Some(target);
        let focus_handle = &self.slider_focuses[idx];
        let is_focused = focus_handle.is_focused(window);
        let bounds_slot = Arc::clone(&self.slider_bounds[idx]);
        let track_bg = Hsla::from(rgb(self.input_border_hex()).opacity(0.40));
        let track_border = Hsla::from(rgb(self.input_border_hex()).opacity(0.85));
        let fill_color = Hsla::from(rgb(hex(&t.accent)));
        // 0% 的滑块拇指降到 `--muted-ink` 40%，只有非 0 才用强调色（round4 视觉·氛围浮层）。
        let thumb_color = if frac > 0.0 {
            fill_color
        } else {
            Hsla::from(rgb(hex(&t.muted)).opacity(0.40))
        };
        let thumb_halo = Hsla::from(rgb(hex(&t.paper)));
        let ring_color = Hsla::from(rgb(hex(&t.accent)).opacity(0.32));
        let focus_for_click = focus_handle.clone();

        div()
            .id(id)
            .debug_selector({
                let id = id.to_owned();
                move || id.clone()
            })
            .role(Role::Slider)
            .aria_label(aria_label.to_owned())
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(min as f64)
            .aria_max_numeric_value(max as f64)
            .aria_numeric_value_step(step as f64)
            .track_focus(focus_handle)
            .on_action(cx.listener(move |this, _: &Previous, window, cx| {
                this.step_slider_via_action(target, -1, window, cx);
            }))
            .on_action(cx.listener(move |this, _: &Next, window, cx| {
                this.step_slider_via_action(target, 1, window, cx);
            }))
            .cursor(if is_dragging {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::PointingHand
            })
            .w_full()
            .h(px(32.))
            .flex()
            .items_center()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    window.focus(&focus_for_click, cx);
                    this.begin_slider_drag(target, event.position, window, cx);
                    cx.stop_propagation();
                }),
            )
            .capture_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "left" | "down" => {
                        this.step_slider_via_action(target, -1, window, cx);
                        cx.stop_propagation();
                    }
                    "right" | "up" => {
                        this.step_slider_via_action(target, 1, window, cx);
                        cx.stop_propagation();
                    }
                    "home" => {
                        this.apply_slider_value(target, min, true, Some(window), cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                    "end" => {
                        this.apply_slider_value(target, max, true, Some(window), cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Ok(mut slot) = bounds_slot.lock() {
                            *slot = Some(bounds);
                        }
                        let ox = f32::from(bounds.origin.x);
                        let oy = f32::from(bounds.origin.y);
                        let w = f32::from(bounds.size.width).max(16.0);
                        let h = f32::from(bounds.size.height).max(16.0);
                        let pad = 10.0_f32;
                        let track_w = (w - pad * 2.0).max(8.0);
                        let cy = oy + h * 0.5;
                        let track_h = 6.0_f32;

                        // Base track (>= 3:1 visible boundary)
                        window.paint_quad(PaintQuad {
                            bounds: Bounds::new(
                                point(px(ox + pad), px(cy - track_h * 0.5)),
                                size(px(track_w), px(track_h)),
                            ),
                            corner_radii: Corners::all(px(track_h * 0.5)),
                            background: track_bg.into(),
                            border_widths: Edges::all(px(1.0)),
                            border_color: track_border,
                            border_style: BorderStyle::Solid,
                        });

                        // Active filled portion
                        let fill_w = (track_w * frac).max(0.0);
                        if fill_w > 1.0 {
                            window.paint_quad(PaintQuad {
                                bounds: Bounds::new(
                                    point(px(ox + pad), px(cy - track_h * 0.5)),
                                    size(px(fill_w), px(track_h)),
                                ),
                                corner_radii: Corners::all(px(track_h * 0.5)),
                                background: fill_color.into(),
                                border_widths: Edges::default(),
                                border_color: transparent_black(),
                                border_style: BorderStyle::default(),
                            });
                        }

                        // Visible >= 14px draggable thumb (16x16px, 18x18px while dragging)
                        let kx = ox + pad + track_w * frac;
                        let kr = if is_dragging { 9.0_f32 } else { 8.0_f32 };
                        if is_focused || is_dragging {
                            let hr = kr + 4.0;
                            window.paint_quad(PaintQuad {
                                bounds: Bounds::new(
                                    point(px(kx - hr), px(cy - hr)),
                                    size(px(hr * 2.0), px(hr * 2.0)),
                                ),
                                corner_radii: Corners::all(px(hr)),
                                background: ring_color.into(),
                                border_widths: Edges::default(),
                                border_color: transparent_black(),
                                border_style: BorderStyle::default(),
                            });
                        }
                        window.paint_quad(PaintQuad {
                            bounds: Bounds::new(
                                point(px(kx - kr), px(cy - kr)),
                                size(px(kr * 2.0), px(kr * 2.0)),
                            ),
                            corner_radii: Corners::all(px(kr)),
                            background: thumb_color.into(),
                            border_widths: Edges::all(px(2.0)),
                            border_color: thumb_halo,
                            border_style: BorderStyle::Solid,
                        });
                    },
                )
                .size_full(),
            )
    }
    #[cfg(all(test, feature = "ui-test"))]
    pub(super) fn record_rendered_button_id(&self, id: &str) {
        self.rendered_button_ids.borrow_mut().push(id.to_owned());
    }
    pub(super) fn button_with_id(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        action: Action,
        cx: &Context<Self>,
    ) -> Button {
        let id = id.into();
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(id.as_ref());
        Button::new(id)
            .label(label.to_owned())
            .ghost()
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .disabled(self.busy)
            .debug_selector({
                let label = label.to_owned();
                move || label.clone()
            })
            .on_click(cx.listener(move |this, _, window, cx| this.act(action.clone(), window, cx)))
    }
    pub(super) fn button(&self, label: &str, action: Action, cx: &Context<Self>) -> Button {
        self.button_with_id(format!("{label}-{action:?}"), label, action, cx)
    }
    pub(super) fn button_with_icon(
        &self,
        label: &str,
        icon: IconName,
        action: Action,
        cx: &Context<Self>,
    ) -> Button {
        self.button(label, action, cx).icon(icon)
    }
    pub(super) fn button_with_icon_id(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: IconName,
        action: Action,
        cx: &Context<Self>,
    ) -> Button {
        self.button_with_id(id, label, action, cx).icon(icon)
    }
    pub(super) fn pill_button(
        &self,
        label: &str,
        icon: Option<IconName>,
        active: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Div {
        let t = self.theme();
        let accent_hex = hex(&t.accent);
        let style = ButtonCustomVariant::new(cx)
            .color(if active {
                rgb(hex(&t.paper)).opacity(0.0).into()
            } else {
                rgb(hex(&t.paper)).into()
            })
            .foreground(if active {
                rgb(hex(&t.paper)).into()
            } else {
                rgb(hex(&t.text)).into()
            })
            .hover(if active {
                shift_rgb(accent_hex, if self.is_dark() { 0.08 } else { -0.07 }).into()
            } else {
                self.hover_surface()
            })
            .active(if active {
                shift_rgb(accent_hex, if self.is_dark() { -0.08 } else { -0.14 }).into()
            } else {
                self.active_surface()
            });
        let id = format!("pill-{label}-{action:?}");
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(&id);
        let mut button = Button::new(SharedString::from(id))
            .label(label.to_owned())
            .custom(style)
            .rounded(px(18.))
            .h(px(34.))
            .px_3p5()
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .toggled(active)
            .disabled(self.busy)
            .debug_selector({
                let label = label.to_owned();
                move || label.clone()
            })
            .on_click(cx.listener(move |this, _, window, cx| this.act(action.clone(), window, cx)));
        if let Some(icon) = icon {
            button = button.icon(icon);
        }
        div()
            .rounded(px(18.))
            .border_1()
            .border_color(if active {
                Hsla::from(rgb(accent_hex))
            } else {
                self.border_subtle()
            })
            .when(active, |this| this.bg(rgb(accent_hex)).shadow_xs())
            .child(button)
    }
    pub(super) fn effective_warm_filter(&self) -> bool {
        self.store.state.warm_filter
            || (self.store.state.daylight_auto && circadian_daylight_stage().1)
    }
    #[allow(dead_code)]
    pub(super) fn nav_button(
        &self,
        label: &str,
        icon: IconName,
        active: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Div {
        self.nav_button_with_selector(label, label, icon, active, action, cx)
    }
    pub(super) fn nav_button_with_selector(
        &self,
        label: &str,
        selector: &str,
        icon: IconName,
        active: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Div {
        let t = self.theme();
        let accent_hex = hex(&t.accent);
        // 选中态：文字强调色 + accent 8% 极浅底 + 1px 强调色左缘；
        // 实心填充只留给「接着读」这类唯一主操作（round4 视觉·侧栏）。
        let foreground: Hsla = if active {
            rgb(accent_hex).into()
        } else {
            rgb(hex(&t.text)).into()
        };
        let background: Hsla = rgb(hex(&t.paper)).opacity(0.0).into();
        let hover: Hsla = if active {
            rgb(accent_hex).opacity(0.12).into()
        } else {
            self.hover_surface()
        };
        let pressed: Hsla = if active {
            rgb(accent_hex).opacity(0.18).into()
        } else {
            self.active_surface()
        };
        let style = ButtonCustomVariant::new(cx)
            .color(background)
            .foreground(foreground)
            .hover(hover)
            .active(pressed);
        let id = format!("nav-{selector}-{action:?}");
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(&id);
        let button = Button::new(SharedString::from(id))
            .custom(style)
            .rounded(px(10.))
            .w_full()
            // 侧栏几何（DESIGN §1.2 v2.6）：行高 36px、图标槽 40×40；选中态样式不变。
            .h(px(36.))
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .toggled(active)
            .disabled(self.busy)
            .accessibility_label(label.to_owned())
            .debug_selector({
                let selector = selector.to_owned();
                move || selector.clone()
            })
            .on_click(cx.listener(move |this, _, window, cx| this.act(action.clone(), window, cx)))
            .child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(icon).size(px(16.)).text_color(foreground)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(label.to_owned()),
            );
        div()
            .relative()
            .w_full()
            .rounded(px(10.))
            .when(active, |this| {
                this.bg(rgb(accent_hex).opacity(0.08))
                    .border_l_1()
                    .border_color(rgb(accent_hex))
            })
            .child(button)
    }
    #[allow(dead_code)]
    pub(super) fn mood_button(&self, mood: &str, active: bool, cx: &Context<Self>) -> Div {
        let t = self.theme();
        let accent_hex = hex(&t.accent);
        let mood = mood.to_owned();
        let style = ButtonCustomVariant::new(cx)
            .color(if active {
                rgb(hex(&t.paper)).opacity(0.0).into()
            } else {
                rgb(hex(&t.paper)).into()
            })
            .foreground(if active {
                rgb(hex(&t.paper)).into()
            } else {
                rgb(hex(&t.text)).into()
            })
            .hover(if active {
                shift_rgb(accent_hex, if self.is_dark() { 0.08 } else { -0.07 }).into()
            } else {
                self.hover_surface()
            })
            .active(if active {
                shift_rgb(accent_hex, if self.is_dark() { -0.08 } else { -0.14 }).into()
            } else {
                self.active_surface()
            });
        let id = format!("mood-{mood}");
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(&id);
        let button = Button::new(SharedString::from(id))
            .label(i18n::mood_name(self.locale(), &mood).to_owned())
            .icon(IconName::Heart)
            .custom(style)
            .rounded(px(20.))
            .h(px(36.))
            .px_3p5()
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .font_weight(FontWeight::MEDIUM)
            .toggled(active)
            .disabled(self.busy)
            .debug_selector({
                let mood = mood.clone();
                move || mood.clone()
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(Action::Mood(mood.clone()), window, cx)
            }));
        div()
            .rounded(px(20.))
            .border_1()
            .border_color(if active {
                Hsla::from(rgb(accent_hex))
            } else {
                self.border_subtle()
            })
            .when(active, |this| this.bg(rgb(accent_hex)).shadow_xs())
            .child(button)
    }
    pub(super) fn heading(&self, kicker: &str, title: &str, sub: &str) -> Div {
        v_flex()
            .gap_2()
            .items_start()
            .when(!kicker.is_empty(), |this| {
                this.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&self.theme().accent)))
                        .child(kicker.to_owned()),
                )
            })
            .child(
                div()
                    .text_size(px(TEXT_DISPLAY))
                    .font_weight(FontWeight::SEMIBOLD)
                    // 同级页面标题统一用 `display_font()`（与手账、旅程、书列标题一致）。
                    .font_family(self.display_font())
                    .line_height(relative(1.28))
                    .text_color(rgb(hex(&self.theme().text)))
                    .child(title.to_owned()),
            )
            .when(!sub.is_empty(), |this| {
                this.child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.ui_font())
                        .line_height(relative(1.6))
                        .text_color(rgb(hex(&self.theme().muted)))
                        .max_w(px(640.))
                        .child(sub.to_owned()),
                )
            })
    }
}

pub(super) fn shift_rgb(hex_val: u32, delta: f32) -> Rgba {
    let r = ((hex_val >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex_val >> 8) & 0xff) as f32 / 255.0;
    let b = (hex_val & 0xff) as f32 / 255.0;
    let adjust = |c: f32| {
        if delta >= 0.0 {
            (c + (1.0 - c) * delta).clamp(0.0, 1.0)
        } else {
            (c * (1.0 + delta)).clamp(0.0, 1.0)
        }
    };
    Rgba {
        r: adjust(r),
        g: adjust(g),
        b: adjust(b),
        a: 1.0,
    }
}

pub(super) fn hex(s: &str) -> u32 {
    glow_core::theme::color(s).unwrap_or(0x353e35)
}

pub(super) fn highlight_color_hex(color: Option<&str>, fallback: u32) -> u32 {
    match color {
        Some("amber") => 0x9e5e16,
        Some("sage") => 0x2c7352,
        Some("rose") => 0xaf4556,
        Some("prism") => 0x4d5e91,
        _ => fallback,
    }
}

pub(super) fn highlight_color_hex_for(color: Option<&str>, fallback: u32, is_dark: bool) -> u32 {
    if is_dark {
        match color {
            Some("amber") => 0xe0a854,
            Some("sage") => 0x6cc096,
            Some("rose") => 0xdf8a97,
            Some("prism") => 0x92a8d6,
            _ => fallback,
        }
    } else {
        highlight_color_hex(color, fallback)
    }
}

#[allow(dead_code)]
pub(super) fn highlight_color_name(color: Option<&str>) -> &'static str {
    highlight_color_name_for(color, false)
}

pub(super) fn highlight_color_name_for(color: Option<&str>, en: bool) -> &'static str {
    match (color, en) {
        (Some("amber"), false) => "琥珀暖黄",
        (Some("sage"), false) => "苔藓微绿",
        (Some("rose"), false) => "干枯玫瑰",
        (Some("prism"), false) => "暮蓝星砂",
        (_, false) => "原文摘录",
        (Some("amber"), true) => "Amber Highlight",
        (Some("sage"), true) => "Sage Highlight",
        (Some("rose"), true) => "Rose Highlight",
        (Some("prism"), true) => "Slate Highlight",
        (_, true) => "Original Excerpt",
    }
}

pub(super) fn mood_spectrum_color(mood: Option<&str>) -> u32 {
    match mood {
        Some("孤独") => 0x818cf8,
        Some("疲惫") => 0xf59e0b,
        Some("迷茫") => 0x38bdf8,
        Some("失落") => 0x60a5fa,
        Some("成长") => 0x34d399,
        Some("希望") => 0xfbbf24,
        _ => 0xf472b6,
    }
}

pub(super) fn mood_badge_text_color(mood: Option<&str>, is_dark: bool) -> u32 {
    if is_dark {
        mood_spectrum_color(mood)
    } else {
        match mood {
            Some("孤独") => 0x4f46e5,
            Some("疲惫") => 0xb45309,
            Some("迷茫") => 0x0369a1,
            Some("失落") => 0x1d4ed8,
            Some("成长") => 0x047857,
            Some("希望") => 0xa16207,
            _ => 0xbe185d,
        }
    }
}

#[allow(dead_code)]
pub(super) fn is_late_night_hour() -> bool {
    let hour = time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .hour();
    !(5..=20).contains(&hour)
}

/// Localize provider labels that originate from the core TTS runtime.
pub(super) fn localized_engine_label(raw: &str, en: bool) -> String {
    if !en {
        return raw.to_owned();
    }
    match raw.trim() {
        "本机离线系统语音" | "纯离线系统语音" => "Offline System Voice",
        "本地神经语音服务" => "Local Neural Voice",
        "合规云端语音服务" | "合规云端神经语音" => "Cloud Speech",
        other => other,
    }
    .to_owned()
}

pub(super) fn today_ymd() -> String {
    let dt = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    format!("{:04}-{:02}-{:02}", dt.year(), dt.month() as u8, dt.day())
}

pub(super) fn current_ym() -> (String, i32, u8) {
    let dt = time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
    let year = dt.year();
    let month = dt.month() as u8;
    (format!("{year:04}-{month:02}"), year, month)
}

pub(super) fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Returns `(stage_label, should_enable_warm_evening_tint)` based on local clock hour.
pub(super) fn circadian_daylight_stage() -> (&'static str, bool) {
    circadian_daylight_stage_for(false)
}

pub(super) fn circadian_daylight_stage_for(en: bool) -> (&'static str, bool) {
    let hour = time::OffsetDateTime::now_local()
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .hour();
    match (hour, en) {
        (5..=10, false) => ("晨光", false),
        (11..=16, false) => ("晴午", false),
        (17..=20, false) => ("暮色", true),
        (_, false) => ("深夜", true),
        (5..=10, true) => ("Morning", false),
        (11..=16, true) => ("Daylight", false),
        (17..=20, true) => ("Dusk", true),
        (_, true) => ("Night", true),
    }
}

pub(super) fn format_journal_markdown(entries: &[JournalEntry]) -> String {
    let mut out = String::from("# 微光手账 · Glow Reading Journal\n\n");
    for entry in entries {
        let star = if entry.favorite { " ★" } else { "" };
        if entry.kind == "ticket" {
            let (clean_title, clean_author) = echo::clean_ticket_title_parts(entry, false);
            let title_line = match clean_author {
                Some(author) => format!("{clean_title} · {author}"),
                None => clean_title,
            };
            out.push_str(&format!(
                "## {} · 完读纸签{}\n\n",
                display_time(&entry.created_at),
                star
            ));
            if !title_line.trim().is_empty() {
                out.push_str(&format!("### {title_line}\n\n"));
            }
            if let Some(excerpt) = echo::ticket_primary_excerpt(entry) {
                out.push_str(&format!("> {}\n\n", excerpt.replace('\n', "\n> ")));
            }
            if let Some(letter) = echo::real_journal_reply(entry) {
                out.push_str(letter);
                out.push_str("\n\n");
            }
            out.push_str("---\n\n");
            continue;
        }
        let tag = entry
            .mood
            .as_deref()
            .filter(|m| !m.trim().is_empty())
            .unwrap_or(if entry.kind == "selection" {
                "阅读回响"
            } else {
                "随笔"
            });
        out.push_str(&format!(
            "## {} · {}{}\n\n",
            display_time(&entry.created_at),
            tag,
            star
        ));
        if !entry.input.trim().is_empty() {
            out.push_str(&format!(
                "> {}\n\n",
                entry.input.trim().replace('\n', "\n> ")
            ));
        }
        let real_quotes = echo::real_journal_quotes(entry);
        for q in &real_quotes {
            out.push_str(&format!(
                "- 「{}」—— {}《{}》\n",
                q.text.trim(),
                q.author,
                q.work
            ));
        }
        if !real_quotes.is_empty() {
            out.push('\n');
        }
        if let Some(reply) = echo::real_journal_reply(entry) {
            out.push_str(reply);
            out.push_str("\n\n");
        }
        out.push_str("---\n\n");
    }
    out
}

pub(super) fn display_time(raw: &str) -> String {
    let Ok(parsed) =
        time::OffsetDateTime::parse(raw, &time::format_description::well_known::Rfc3339)
    else {
        return raw.to_owned();
    };
    let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    parsed
        .to_offset(offset)
        .format(&time::macros::format_description!(
            "[year].[month].[day] [hour]:[minute]"
        ))
        .unwrap_or_else(|_| raw.to_owned())
}
