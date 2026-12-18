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
        let en = self.locale().is_english();
        let is_prism = self.is_prism();
        let active_mix = self.active_soundscape_mix();
        let audio_on = self.audio.is_some();
        let radio_on = self.radio_status.playing && !self.radio_status.paused;
        let mixer_open = self.is_mixer_open();
        let theme_dot_color = hex(&t.accent);

        let ambient_label = if radio_on && self.page != Page::Radio {
            if !en && !self.radio_status.station_name.is_empty() {
                self.radio_status.station_name.clone()
            } else {
                self.current_radio_station().display_name(en)
            }
        } else if audio_on {
            if let Some(recipe_id) = active_mix.recipe.as_deref() {
                crate::soundscape::MIXER_RECIPES
                    .iter()
                    .find(|(id, _, _)| *id == recipe_id)
                    .map(|(id, zh, _)| {
                        crate::soundscape::mixer_recipe_text(id, zh, "", en)
                            .0
                            .to_owned()
                    })
                    .unwrap_or_else(|| active_mix.summary_label())
            } else if en {
                SoundscapePreset::from_id(self.active_soundscape_preset().id())
                    .map(|p| p.label_for(true).to_owned())
                    .unwrap_or_else(|| active_mix.summary_label())
            } else {
                active_mix.summary_label()
            }
        } else {
            self.tr("静默氛围", "Quiet").to_owned()
        };

        let ambient_active = audio_on || (radio_on && self.page != Page::Radio) || mixer_open;
        let ambient_icon = if radio_on && self.page != Page::Radio {
            IconName::Radio
        } else if audio_on {
            IconName::Volume2
        } else {
            IconName::AudioLines
        };

        let brand_header = h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .gap_1()
            .pb_2p5()
            .child(
                h_flex()
                    .id("palette-trigger")
                    .debug_selector(|| "palette-trigger".into())
                    .role(Role::Button)
                    .aria_label(self.tr("打开快捷指令", "Open Command Palette").to_owned())
                    .cursor_pointer()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(36.))
                    .gap_1p5()
                    .items_center()
                    .px_1()
                    .py_1()
                    .rounded(px(8.))
                    .hover(|s| s.bg(self.hover_surface()))
                    .active(|s| s.bg(self.active_surface()))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::TogglePalette, window, cx);
                    }))
                    .child(
                        div()
                            .flex_shrink_0()
                            .p_0p5()
                            .rounded(px(7.))
                            .bg(rgb(hex(&t.accent)).opacity(0.12))
                            .border_1()
                            .border_color(rgb(hex(&t.accent)).opacity(0.22))
                            .child(
                                img("glow-icon.png")
                                    .size(px(22.))
                                    .object_fit(ObjectFit::Contain)
                                    .rounded(px(5.)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(if en { 14. } else { 15. }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .text_ellipsis()
                            .child(self.tr("微光阅读", "Glow")),
                    ),
            )
            .child(
                div()
                    .id("sidebar-collapse-btn")
                    .debug_selector(|| "sidebar-collapse-btn".into())
                    .role(Role::Button)
                    .aria_label(self.tr("收起菜单", "Collapse Menu").to_owned())
                    .cursor_pointer()
                    .flex_shrink_0()
                    .size(px(28.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(self.hover_surface()))
                    .active(|s| s.bg(self.active_surface()))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::ToggleSidebar, window, cx);
                    }))
                    .child(
                        Icon::new(IconName::PanelLeftClose)
                            .size(px(14.))
                            .text_color(rgb(hex(&t.muted))),
                    ),
            );

        let mut sidebar = v_flex()
            .id("app-sidebar")
            .debug_selector(|| "app-sidebar".into())
            .relative()
            .w(px(184.))
            .h_full()
            .px_2p5()
            .py_4()
            .gap_1p5()
            .flex_shrink_0()
            .bg(self.card_surface())
            .border_r_1()
            .border_color(self.border_subtle())
            .when(is_prism, |this| {
                this.child(prism::prism_rail_vertical(snap))
            })
            .child(brand_header);

        // 3 Converged Primary Axes: Study / Reader / Journal (no noisy section header)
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

        // Single Compact Bottom Ambient Status Capsule (Sound + Space Popover | Direct Late-Night Radio)
        let ambient_capsule =
            h_flex()
                .id("sidebar-ambient-capsule")
                .debug_selector(|| "sidebar-ambient-capsule".into())
                .w_full()
                .min_h(px(36.))
                .items_center()
                .rounded(px(8.))
                .bg(if ambient_active {
                    rgb(hex(&t.accent))
                        .opacity(if dark { 0.18 } else { 0.11 })
                        .into()
                } else {
                    self.subtle_surface()
                })
                .border_1()
                .border_color(if ambient_active {
                    Hsla::from(rgb(hex(&t.accent)).opacity(0.55))
                } else {
                    self.border_subtle()
                })
                .child(
                    h_flex()
                        .id("mixer-trigger")
                        .debug_selector(|| "mixer-trigger".into())
                        .role(Role::Button)
                        .aria_label(format!(
                            "{}: {}",
                            self.tr("氛围声景", "Ambient sound"),
                            ambient_label
                        ))
                        .track_focus(&self.mixer_trigger_focus)
                        .cursor_pointer()
                        .flex_1()
                        .min_w_0()
                        .min_h(px(34.))
                        .px_2()
                        .gap_1p5()
                        .items_center()
                        .rounded_l(px(7.))
                        .hover(|s| s.bg(self.hover_surface()))
                        .active(|s| s.bg(self.active_surface()))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                window.focus(&this.mixer_trigger_focus, cx);
                            }),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.act(Action::ToggleMixer, window, cx);
                        }))
                        .child(
                            div()
                                .size(px(7.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(theme_dot_color)),
                        )
                        .child(Icon::new(ambient_icon).size(px(13.)).text_color(
                            if ambient_active {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.muted))
                            },
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_ellipsis()
                                .text_color(if ambient_active {
                                    rgb(hex(&t.accent))
                                } else {
                                    rgb(hex(&t.text))
                                })
                                .child(ambient_label),
                        ),
                )
                .child(div().w(px(1.)).h(px(18.)).bg(self.border_subtle()))
                .child(
                    div()
                        .id("radio-trigger")
                        .debug_selector(|| "深夜电台".into())
                        .role(Role::Button)
                        .aria_label(self.tr("深夜电台", "Late-Night Radio").to_owned())
                        .cursor_pointer()
                        .flex_shrink_0()
                        .size(px(34.))
                        .rounded_r(px(7.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(if self.page == Page::Radio || radio_on {
                            Hsla::from(rgb(hex(&t.accent)).opacity(if dark { 0.24 } else { 0.14 }))
                        } else {
                            Hsla::transparent_black()
                        })
                        .hover(|s| s.bg(self.hover_surface()))
                        .active(|s| s.bg(self.active_surface()))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.act(Action::Page(Page::Radio), window, cx);
                        }))
                        .child(Icon::new(IconName::Radio).size(px(14.)).text_color(
                            if self.page == Page::Radio || radio_on {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.muted))
                            },
                        )),
                );

        // Single Preferences row below the capsule
        let settings_row = div()
            .id("settings-trigger")
            .debug_selector(|| "主题与设置".into())
            .role(Role::Button)
            .aria_label(self.tr("偏好设置", "Settings").to_owned())
            .cursor_pointer()
            .w_full()
            .min_h(px(34.))
            .px_2p5()
            .py_1p5()
            .rounded(px(8.))
            .flex()
            .items_center()
            .gap_2()
            .bg(if self.page == Page::Themes {
                Hsla::from(rgb(hex(&t.accent)).opacity(if dark { 0.20 } else { 0.12 }))
            } else {
                Hsla::transparent_black()
            })
            .hover(|s| s.bg(self.hover_surface()))
            .active(|s| s.bg(self.active_surface()))
            .on_click(cx.listener(|this, _, window, cx| {
                this.act(Action::Page(Page::Themes), window, cx);
            }))
            .child(Icon::new(IconName::Settings2).size(px(14.)).text_color(
                if self.page == Page::Themes {
                    rgb(hex(&t.accent))
                } else {
                    rgb(hex(&t.muted))
                },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(TEXT_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_ellipsis()
                    .text_color(if self.page == Page::Themes {
                        rgb(hex(&t.accent))
                    } else {
                        rgb(hex(&t.text))
                    })
                    .child(self.tr("偏好设置", "Settings")),
            );

        sidebar
            .child(div().flex_1())
            .child(ambient_capsule)
            .child(settings_row)
    }

    #[inline(never)]
    pub(super) fn render_sidebar_edge_trigger(
        &self,
        t: &ReadingTheme,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        v_flex()
            .id("sidebar-edge-rail")
            .debug_selector(|| "sidebar-edge-rail".into())
            .w(px(36.))
            .h_full()
            .flex_shrink_0()
            .pt_2p5()
            .items_center()
            .bg(self.card_surface())
            .border_r_1()
            .border_color(self.border_subtle())
            .child(
                div()
                    .id("sidebar-edge-trigger")
                    .debug_selector(|| "sidebar-edge-trigger".into())
                    .role(Role::Button)
                    .aria_label(self.tr("展开菜单", "Open Menu").to_owned())
                    .cursor_pointer()
                    .size(px(32.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(self.hover_surface()))
                    .active(|s| s.bg(self.active_surface()))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.act(Action::ToggleSidebar, window, cx);
                    }))
                    .child(
                        Icon::new(IconName::PanelLeftOpen)
                            .size(px(15.))
                            .text_color(rgb(hex(&t.muted))),
                    ),
            )
    }
}
