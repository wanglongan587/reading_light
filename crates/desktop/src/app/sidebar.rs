use super::*;

impl ReadingApp {
    #[inline(never)]
    pub(super) fn render_sidebar(
        &self,
        t: &ReadingTheme,
        snap: MotionSnapshot,
        cx: &Context<Self>,
    ) -> Div {
        let dark = self.is_dark();
        let is_prism = self.is_prism();
        let active_mix = self.active_soundscape_mix();
        let focus_status = self.focus_timer_progress();

        let mut sidebar = v_flex()
            .relative()
            .w(px(236.))
            .h_full()
            .px_4()
            .py_5()
            .gap_1p5()
            .flex_shrink_0()
            .bg(self.card_surface())
            .border_r_1()
            .border_color(self.border_subtle())
            .when(is_prism, |this| {
                this.child(prism::prism_rail_vertical(snap.clone()))
            })
            // Clean Brand Header (no 8px micro text or noisy FM badges)
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .px_2()
                    .pt_0p5()
                    .pb_4()
                    .child(
                        div()
                            .p_0p5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .border_1()
                            .border_color(rgb(hex(&t.accent)).opacity(0.24))
                            .child(
                                img("glow-icon.png")
                                    .size(px(34.))
                                    .object_fit(ObjectFit::Contain)
                                    .rounded_lg(),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(self.tr("微光阅读", "Glow Reading")),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr("静读 · 藏书 · 手账", "Quiet Local Study")),
                            ),
                    ),
            );

        // Section 1: Reading Core
        sidebar = sidebar.child(
            div()
                .px_2p5()
                .pb_1()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(self.tr("阅读", "READING")),
        );
        for (label, selector, page, icon) in [
            (
                self.tr("书房", "Study"),
                "我的书架",
                Page::Shelf,
                IconName::LibraryBig,
            ),
            (
                self.tr("书页", "Reader"),
                "回到阅读",
                Page::Reader,
                IconName::BookOpen,
            ),
            (
                self.tr("手账", "Journal"),
                "私人日记",
                Page::Journal,
                IconName::NotebookPen,
            ),
        ] {
            let active = self.page == page;
            sidebar = sidebar.child(self.nav_button_with_selector(
                label,
                selector,
                icon,
                active,
                Action::Page(page),
                cx,
            ));
        }

        // Subtle divider between Reading Core and Ambient Companion
        sidebar = sidebar
            .child(div().my_2().mx_2().h(px(1.)).bg(self.border_subtle()))
            .child(
                div()
                    .px_2p5()
                    .pb_1()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr("陪伴与空间", "COMPANION & SPACE")),
            );

        // Section 2: Full-width 13.5px crisp navigation rows (replaces cramped 10px 3-col mini row)
        for (label, selector, page, icon) in [
            (
                self.tr("深夜电台", "Late-Night FM"),
                "深夜电台",
                Page::Radio,
                IconName::AudioLines,
            ),
            (
                self.tr("此刻心绪", "Mood Echo"),
                "此刻心情",
                Page::Mood,
                IconName::MessageCircleHeart,
            ),
            (
                self.tr("空间设置", "Spaces & Settings"),
                "主题与设置",
                Page::Themes,
                IconName::Settings2,
            ),
        ] {
            let active = self.page == page;
            sidebar = sidebar.child(self.nav_button_with_selector(
                label,
                selector,
                icon,
                active,
                Action::Page(page),
                cx,
            ));
        }

        // Clean Command Palette Trigger (12.5px, standard on_click)
        sidebar = sidebar.child(
            div()
                .id("palette-trigger")
                .cursor_pointer()
                .mt_2p5()
                .px_3()
                .py_2()
                .rounded_xl()
                .bg(self.subtle_surface())
                .border_1()
                .border_color(self.border_subtle())
                .hover(|s| {
                    s.bg(self.hover_surface())
                        .border_color(rgb(hex(&t.accent)).opacity(0.45))
                })
                .active(|s| s.bg(self.active_surface()))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.act(Action::TogglePalette, window, cx);
                }))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    Icon::new(IconName::Command)
                                        .size(px(14.))
                                        .text_color(rgb(hex(&t.accent))),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.text)))
                                        .child(self.tr("快捷指令", "Commands")),
                                ),
                        )
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded(px(6.))
                                .bg(self.card_surface())
                                .border_1()
                                .border_color(self.border_subtle())
                                .text_size(px(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child("Ctrl+K"),
                        ),
                ),
        );

        let theme_dot_color = if t.id == "prism" {
            0x9b87ff
        } else {
            hex(&t.accent)
        };
        let audio_on = self.audio.is_some();

        // Compact 2-Row Ambient Control Capsule (every label >= 11.5px, zero micro clutter)
        let compact_capsule = v_flex()
            .p_2p5()
            .gap_2()
            .rounded_2xl()
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
            .when(
                self.radio_status.playing && self.page != Page::Radio,
                |el| el.child(self.render_sidebar_radio_mini(t, cx)),
            )
            // Row 1: Soundscape Play/Stop + Mixer Entry
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .id("sidebar-audio-toggle")
                            .debug_selector(|| {
                                if audio_on {
                                    "关闭环境音".into()
                                } else {
                                    "开启环境音".into()
                                }
                            })
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .px_2p5()
                            .py_2()
                            .rounded_xl()
                            .bg(if audio_on {
                                rgb(hex(&t.accent)).opacity(if dark { 0.24 } else { 0.15 })
                            } else {
                                rgb(hex(&t.paper))
                            })
                            .border_1()
                            .border_color(if audio_on {
                                Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                            } else {
                                self.border_subtle()
                            })
                            .hover(|s| {
                                s.bg(self.hover_surface())
                                    .border_color(rgb(hex(&t.accent)).opacity(0.55))
                            })
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::Audio, window, cx);
                            }))
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        Icon::new(if audio_on {
                                            IconName::Volume2
                                        } else {
                                            IconName::AudioLines
                                        })
                                        .size(px(14.))
                                        .text_color(
                                            if audio_on {
                                                rgb(hex(&t.accent))
                                            } else {
                                                rgb(hex(&t.muted))
                                            },
                                        ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .font_family(self.ui_font())
                                            .text_ellipsis()
                                            .text_color(if audio_on {
                                                rgb(hex(&t.accent))
                                            } else {
                                                rgb(hex(&t.text))
                                            })
                                            .child(if audio_on {
                                                active_mix.summary_label()
                                            } else {
                                                self.tr("自然声景", "Soundscape").to_owned()
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("mixer-trigger")
                            .debug_selector(|| "mixer-trigger".into())
                            .cursor_pointer()
                            .px_2p5()
                            .py_2()
                            .rounded_xl()
                            .bg(if self.mixer_open {
                                rgb(hex(&t.accent)).opacity(0.22)
                            } else {
                                rgb(hex(&t.paper))
                            })
                            .border_1()
                            .border_color(if self.mixer_open {
                                Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                            } else {
                                self.border_subtle()
                            })
                            .hover(|s| {
                                s.bg(self.hover_surface())
                                    .border_color(rgb(hex(&t.accent)).opacity(0.55))
                            })
                            .active(|s| s.bg(self.active_surface()))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(if self.mixer_open {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.text))
                            })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleMixer, window, cx);
                            }))
                            .child(self.tr("调音", "Mix")),
                    ),
            )
            // Row 2: Focus Timer + Quick Theme Space Switcher
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .id("vial-trigger")
                            .debug_selector(|| "vial-trigger".into())
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .px_2p5()
                            .py_2()
                            .rounded_xl()
                            .bg(if focus_status.is_some() || self.focus_timer_picker_open {
                                rgb(hex(&t.accent)).opacity(if dark { 0.24 } else { 0.15 })
                            } else {
                                rgb(hex(&t.paper))
                            })
                            .border_1()
                            .border_color(
                                if focus_status.is_some() || self.focus_timer_picker_open {
                                    Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                                } else {
                                    self.border_subtle()
                                },
                            )
                            .hover(|s| {
                                s.bg(self.hover_surface())
                                    .border_color(rgb(hex(&t.accent)).opacity(0.55))
                            })
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleTimerPicker, window, cx);
                            }))
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .min_w_0()
                                    .child(Icon::new(IconName::Timer).size(px(13.5)).text_color(
                                        if focus_status.is_some() {
                                            rgb(hex(&t.accent))
                                        } else {
                                            rgb(hex(&t.muted))
                                        },
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .font_family(self.ui_font())
                                            .text_ellipsis()
                                            .text_color(if focus_status.is_some() {
                                                rgb(hex(&t.accent))
                                            } else {
                                                rgb(hex(&t.text))
                                            })
                                            .child(if let Some((_, rem)) = focus_status {
                                                format!("{:02}:{:02}", rem / 60, rem % 60)
                                            } else {
                                                self.tr("静读", "Timer").to_owned()
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("theme-switcher-trigger")
                            .debug_selector(|| "theme-switcher-trigger".into())
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .px_2p5()
                            .py_2()
                            .rounded_xl()
                            .bg(if self.theme_popover_open {
                                rgb(hex(&t.accent)).opacity(0.18)
                            } else {
                                rgb(hex(&t.paper))
                            })
                            .border_1()
                            .border_color(if self.theme_popover_open {
                                Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                            } else {
                                self.border_subtle()
                            })
                            .hover(|s| {
                                s.bg(self.hover_surface())
                                    .border_color(rgb(hex(&t.accent)).opacity(0.55))
                            })
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleThemePopover, window, cx);
                            }))
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .size(px(9.))
                                            .flex_shrink_0()
                                            .rounded_full()
                                            .bg(rgb(theme_dot_color)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .font_family(self.ui_font())
                                            .text_ellipsis()
                                            .text_color(rgb(hex(&t.text)))
                                            .child(Self::theme_display_name(t, self.locale())),
                                    ),
                            ),
                    ),
            );

        // Clean utility footer row (11.5px, crisp contrast, zero 8px text)
        let utility_footer = h_flex()
            .pt_1p5()
            .px_1()
            .justify_between()
            .items_center()
            .child(
                div()
                    .id("daylight-auto-pill")
                    .debug_selector(|| "daylight-auto-pill".into())
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_lg()
                    .bg(if self.store.state.daylight_auto {
                        self.subtle_surface()
                    } else {
                        Hsla::from(rgb(0x000000).opacity(0.0))
                    })
                    .when(self.store.state.daylight_auto, |el| {
                        el.border_1().border_color(self.border_subtle())
                    })
                    .hover(|s| s.bg(self.hover_surface()))
                    .active(|s| s.bg(self.active_surface()))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(if self.store.state.daylight_auto {
                        rgb(hex(&t.text))
                    } else {
                        rgb(hex(&t.muted))
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::ToggleDaylightAuto, window, cx);
                    }))
                    .child(format!(
                        "{}{}",
                        self.tr("昼夜护眼", "Daylight"),
                        if self.store.state.daylight_auto {
                            " ✓"
                        } else {
                            ""
                        }
                    )),
            )
            .child(
                div()
                    .id("shortcuts-help-pill")
                    .debug_selector(|| "shortcuts-help-pill".into())
                    .cursor_pointer()
                    .px_2()
                    .py_1()
                    .rounded_lg()
                    .hover(|s| s.bg(self.hover_surface()))
                    .active(|s| s.bg(self.active_surface()))
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::ToggleShortcuts, window, cx);
                    }))
                    .child(self.tr("快捷键 ?", "Keys ?")),
            );

        sidebar
            .child(div().flex_1())
            .child(compact_capsule)
            .child(utility_footer)
    }
}
