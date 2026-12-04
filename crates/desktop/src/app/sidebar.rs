use super::*;

impl ReadingApp {
    #[inline(never)]
    pub(super) fn render_sidebar(
        &self,
        t: &ReadingTheme,
        snap: MotionSnapshot,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let dark = self.is_dark();
        let is_prism = self.is_prism();
        let active_mix = self.active_soundscape_mix();
        let focus_status = self.focus_timer_progress();
        let audio_on = self.audio.is_some();
        let radio_on = self.radio_status.playing && !self.radio_status.paused;
        let mixer_open = self.is_mixer_open();
        let timer_open = self.is_timer_picker_open();
        let theme_popover_open = self.is_theme_popover_open();
        let theme_dot_color = hex(&t.accent);

        let mut sidebar = v_flex()
            .id("app-sidebar")
            .debug_selector(|| "app-sidebar".into())
            .relative()
            .w(px(228.))
            .h_full()
            .px_3p5()
            .py_5()
            .gap_2()
            .flex_shrink_0()
            .bg(self.card_surface())
            .border_r_1()
            .border_color(self.border_subtle())
            .when(is_prism, |this| {
                this.child(prism::prism_rail_vertical(snap))
            })
            // Brand Wordmark (32px mark + 17px SemiBold title)
            .child(
                h_flex()
                    .gap_2p5()
                    .items_center()
                    .px_1p5()
                    .pt_0p5()
                    .pb_3()
                    .child(
                        div()
                            .p_0p5()
                            .rounded_xl()
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .border_1()
                            .border_color(rgb(hex(&t.accent)).opacity(0.24))
                            .child(
                                img("glow-icon.png")
                                    .size(px(32.))
                                    .object_fit(ObjectFit::Contain)
                                    .rounded_lg(),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("微光阅读", "Glow Reading")),
                    ),
            );

        // 3 Converged Primary Axes Only: Study / Reader / Journal
        sidebar = sidebar.child(
            div()
                .px_2()
                .pb_0p5()
                .text_size(px(TEXT_SM))
                .font_weight(FontWeight::MEDIUM)
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(self.tr("书房主轴", "Reading axes")),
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

        // Single clean Command Palette trigger (Ctrl+K)
        sidebar = sidebar.child(
            div()
                .id("palette-trigger")
                .debug_selector(|| "palette-trigger".into())
                .cursor_pointer()
                .min_h(px(36.))
                .mt_2()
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
                                        .text_size(px(TEXT_BODY))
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
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child("Ctrl+K"),
                        ),
                ),
        );

        // Bottom Persistent Ambient Capsule
        let ambient_capsule =
            v_flex()
                .id("sidebar-ambient-capsule")
                .debug_selector(|| "sidebar-ambient-capsule".into())
                .p_2()
                .gap_2()
                .rounded_2xl()
                .bg(self.subtle_surface())
                .border_1()
                .border_color(self.border_subtle())
                .when(
                    self.radio_status.playing && self.page != Page::Radio,
                    |el| el.child(self.render_sidebar_radio_mini(t, cx)),
                )
                // Row 1: Soundscape Play/Pause + Mixer (`调音`) + Late-Night Radio (`电台`)
                .child(
                    h_flex()
                        .gap_1()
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
                                .min_h(px(34.))
                                .px_2()
                                .py_1p5()
                                .rounded_xl()
                                .flex()
                                .items_center()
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
                                        .gap_1p5()
                                        .items_center()
                                        .min_w_0()
                                        .child(
                                            Icon::new(if audio_on {
                                                IconName::Volume2
                                            } else {
                                                IconName::AudioLines
                                            })
                                            .size(px(14.))
                                            .text_color(if audio_on {
                                                rgb(hex(&t.accent))
                                            } else {
                                                rgb(hex(&t.muted))
                                            }),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(TEXT_SM))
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
                                                    self.tr("声景", "Sound").to_owned()
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id("mixer-trigger")
                                .debug_selector(|| "mixer-trigger".into())
                                .cursor_pointer()
                                .flex_shrink_0()
                                .min_h(px(34.))
                                .px_2()
                                .py_1p5()
                                .rounded_xl()
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(if mixer_open {
                                    rgb(hex(&t.accent)).opacity(0.22)
                                } else {
                                    rgb(hex(&t.paper))
                                })
                                .border_1()
                                .border_color(if mixer_open {
                                    Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                                } else {
                                    self.border_subtle()
                                })
                                .hover(|s| {
                                    s.bg(self.hover_surface())
                                        .border_color(rgb(hex(&t.accent)).opacity(0.55))
                                })
                                .active(|s| s.bg(self.active_surface()))
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(if mixer_open {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.text))
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::ToggleMixer, window, cx);
                                }))
                                .child(self.tr("调音", "Mix")),
                        )
                        .child(
                            div()
                                .id("radio-trigger")
                                .debug_selector(|| "深夜电台".into())
                                .cursor_pointer()
                                .flex_shrink_0()
                                .min_h(px(34.))
                                .px_2()
                                .py_1p5()
                                .rounded_xl()
                                .flex()
                                .items_center()
                                .gap_1()
                                .bg(if self.page == Page::Radio || radio_on {
                                    rgb(hex(&t.accent)).opacity(if dark { 0.24 } else { 0.15 })
                                } else {
                                    rgb(hex(&t.paper))
                                })
                                .border_1()
                                .border_color(if self.page == Page::Radio || radio_on {
                                    Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                                } else {
                                    self.border_subtle()
                                })
                                .hover(|s| {
                                    s.bg(self.hover_surface())
                                        .border_color(rgb(hex(&t.accent)).opacity(0.55))
                                })
                                .active(|s| s.bg(self.active_surface()))
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(if self.page == Page::Radio || radio_on {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.text))
                                })
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.act(Action::Page(Page::Radio), window, cx);
                                }))
                                .child(Icon::new(IconName::Radio).size(px(13.)).text_color(
                                    if self.page == Page::Radio || radio_on {
                                        rgb(hex(&t.accent))
                                    } else {
                                        rgb(hex(&t.muted))
                                    },
                                ))
                                .child(self.tr("电台", "FM")),
                        ),
                )
                // Row 2: Full-width untruncated Reading Space Switcher
                .child(
                    div()
                        .id("theme-switcher-trigger")
                        .debug_selector(|| "theme-switcher-trigger".into())
                        .cursor_pointer()
                        .w_full()
                        .min_h(px(36.))
                        .px_2p5()
                        .py_2()
                        .rounded_xl()
                        .bg(if theme_popover_open {
                            rgb(hex(&t.accent)).opacity(0.18)
                        } else {
                            rgb(hex(&t.paper))
                        })
                        .border_1()
                        .border_color(if theme_popover_open {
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
                                .w_full()
                                .justify_between()
                                .items_center()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .size(px(10.))
                                                .flex_shrink_0()
                                                .rounded_full()
                                                .bg(rgb(theme_dot_color)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(TEXT_SM))
                                                .font_weight(FontWeight::MEDIUM)
                                                .font_family(self.ui_font())
                                                .text_color(rgb(hex(&t.text)))
                                                .child(Self::theme_display_name(t, self.locale())),
                                        ),
                                )
                                .child(
                                    Icon::new(IconName::ChevronRight)
                                        .size(px(13.))
                                        .text_color(rgb(hex(&t.muted))),
                                ),
                        ),
                );

        // Minimal Utility Footer (>= 32px targets): Focus Timer, Daylight Auto, Preferences, Shortcuts
        let utility_footer = v_flex()
            .pt_1()
            .gap_1()
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .id("vial-trigger")
                            .debug_selector(|| "vial-trigger".into())
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(32.))
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .bg(if focus_status.is_some() || timer_open {
                                Hsla::from(rgb(hex(&t.accent)).opacity(if dark {
                                    0.22
                                } else {
                                    0.14
                                }))
                            } else {
                                Hsla::transparent_black()
                            })
                            .hover(|s| s.bg(self.hover_surface()))
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleTimerPicker, window, cx);
                            }))
                            .child(Icon::new(IconName::Timer).size(px(13.)).text_color(
                                if focus_status.is_some() {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.muted))
                                },
                            ))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(if focus_status.is_some() {
                                        rgb(hex(&t.accent))
                                    } else {
                                        rgb(hex(&t.muted))
                                    })
                                    .child(if let Some((_, rem)) = focus_status {
                                        format!("{:02}:{:02}", rem / 60, rem % 60)
                                    } else {
                                        self.tr("静读", "Timer").to_owned()
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("daylight-auto-pill")
                            .debug_selector(|| "daylight-auto-pill".into())
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(32.))
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .bg(if self.store.state.daylight_auto {
                                Hsla::from(rgb(hex(&t.accent)).opacity(if dark {
                                    0.20
                                } else {
                                    0.12
                                }))
                            } else {
                                Hsla::transparent_black()
                            })
                            .hover(|s| s.bg(self.hover_surface()))
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleDaylightAuto, window, cx);
                            }))
                            .child(Icon::new(IconName::Sun).size(px(13.)).text_color(
                                if self.store.state.daylight_auto {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.muted))
                                },
                            ))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(if self.store.state.daylight_auto {
                                        rgb(hex(&t.accent))
                                    } else {
                                        rgb(hex(&t.muted))
                                    })
                                    .child(self.tr("昼夜护眼", "Daylight")),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .id("settings-trigger")
                            .debug_selector(|| "主题与设置".into())
                            .cursor_pointer()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(32.))
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .bg(if self.page == Page::Themes {
                                Hsla::from(rgb(hex(&t.accent)).opacity(if dark {
                                    0.20
                                } else {
                                    0.12
                                }))
                            } else {
                                Hsla::transparent_black()
                            })
                            .hover(|s| s.bg(self.hover_surface()))
                            .active(|s| s.bg(self.active_surface()))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::Page(Page::Themes), window, cx);
                            }))
                            .child(Icon::new(IconName::Settings2).size(px(13.)).text_color(
                                if self.page == Page::Themes {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.muted))
                                },
                            ))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(if self.page == Page::Themes {
                                        rgb(hex(&t.accent))
                                    } else {
                                        rgb(hex(&t.text))
                                    })
                                    .child(self.tr("偏好设置", "Settings")),
                            ),
                    )
                    .child(
                        div()
                            .id("shortcuts-help-pill")
                            .debug_selector(|| "shortcuts-help-pill".into())
                            .cursor_pointer()
                            .min_w(px(32.))
                            .min_h(px(32.))
                            .px_2()
                            .py_1()
                            .rounded_lg()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .hover(|s| s.bg(self.hover_surface()))
                            .active(|s| s.bg(self.active_surface()))
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.act(Action::ToggleShortcuts, window, cx);
                            }))
                            .child(
                                Icon::new(IconName::Keyboard)
                                    .size(px(13.))
                                    .text_color(rgb(hex(&t.muted))),
                            )
                            .child("?"),
                    ),
            );

        sidebar
            .child(div().flex_1())
            .child(ambient_capsule)
            .child(utility_footer)
    }
}
