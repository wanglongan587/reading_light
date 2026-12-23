use super::*;

/// 通用页迁移提示的本机标记文件；只存在于数据目录，不进 state.json / 同步 / 备份。
const SPACES_MOVE_NOTICE_MARKER: &str = "settings-spaces-move.dismissed";

pub(super) fn spaces_move_notice_marker_path(root: &std::path::Path) -> PathBuf {
    root.join(SPACES_MOVE_NOTICE_MARKER)
}

impl ReadingApp {
    fn spaces_move_notice_visible(&self) -> bool {
        !spaces_move_notice_marker_path(&self.store.root).exists()
    }

    fn spaces_move_notice(&self, cx: &Context<Self>) -> Stateful<Div> {
        let t = self.theme();
        h_flex()
            .id("spaces-move-notice")
            .debug_selector(|| "spaces-move-notice".into())
            .w_full()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_3()
            .p_3()
            .rounded(px(8.))
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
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
                            .child(self.tr(
                                "护眼与动效已移至「阅读空间」",
                                "Eye comfort & motion moved to Spaces",
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "昼夜节律、护眼暖光滤镜与减少动态开关现在位于「偏好设置 → 阅读空间」，在线书源 UA 联系方式也在那里。",
                                "Daylight rhythm, warm tint, reduced motion, and the online source UA contact now live in Preferences → Spaces.",
                            )),
                    ),
            )
            .child(
                Button::new("dismiss-spaces-move-notice")
                    .label(self.tr("知道了", "Got it"))
                    .ghost()
                    .rounded(px(6.))
                    .font_family(self.ui_font())
                    .text_size(px(TEXT_BODY))
                    .debug_selector(|| "dismiss-spaces-move-notice".into())
                    .on_click(cx.listener(|this, _, _window, cx| {
                        let path = spaces_move_notice_marker_path(&this.store.root);
                        match glow_core::store::atomic_write(&path, b"dismissed\n") {
                            Ok(()) => cx.notify(),
                            Err(err) => {
                                let message = this.tr(
                                    "无法保存提示状态。",
                                    "Could not save notice state.",
                                );
                                this.set_error(format!("{message} {err}"));
                                cx.notify();
                            }
                        }
                    })),
            )
    }

    /// 护眼开关行：与 `render_switch_setting_row` 相同的既有视觉语言，但以 Button 承载，
    /// 让这三个控件进入 Tab 顺序并支持 Enter / Space 激活。
    #[allow(clippy::too_many_arguments)]
    fn comfort_switch_row(
        &self,
        id: &'static str,
        title: &str,
        desc: &str,
        checked: bool,
        action: Action,
        focus: &FocusHandle,
        cx: &Context<Self>,
    ) -> Button {
        let t = self.theme();
        let is_dark = self.is_dark();
        let button_id = format!("settings-{id}");
        #[cfg(all(test, feature = "ui-test"))]
        self.record_rendered_button_id(&button_id);
        let variant = ButtonCustomVariant::new(cx)
            .color(
                rgb(hex(&t.background))
                    .opacity(if is_dark { 0.56 } else { 0.62 })
                    .into(),
            )
            .foreground(rgb(hex(&t.text)).into())
            .hover(self.hover_surface())
            .active(self.active_surface());
        let title_text = title.to_owned();
        let desc_text = desc.to_owned();
        Button::new(SharedString::from(button_id))
            .track_focus(focus)
            .custom(variant)
            .w_full()
            .min_h(px(44.))
            .p_3()
            .rounded_xl()
            .border_1()
            .border_color(self.border_subtle())
            .font_family(self.ui_font())
            .text_size(px(TEXT_BODY))
            .toggled(checked)
            .accessibility_label(title.to_owned())
            .debug_selector(move || id.to_owned())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(action.clone(), window, cx);
            }))
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .justify_between()
                    .items_center()
                    .gap_3()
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
                                    .child(title_text),
                            )
                            .when(!desc.is_empty(), |col| {
                                col.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.muted)))
                                        .child(desc_text),
                                )
                            }),
                    )
                    .child(self.switch_pill_visual(checked)),
            )
    }

    pub(super) fn theme_card(
        &self,
        i: usize,
        t: &ReadingTheme,
        active_theme: &ReadingTheme,
        _is_dark: bool,
        is_custom: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let active = active_theme.id == t.id;
        let mood_note = Self::theme_card_meta(&t.id, self.locale());
        let preview_h = px(162.);
        let en = self.locale().is_english();
        let display_name = Self::theme_display_name(t, self.locale());
        let gallery_key = Self::gallery_image_key_for_theme(t);
        let gallery_state = gallery_key
            .as_deref()
            .and_then(|k| self.gallery_images.get(k));

        let paper_placeholder = |status_hint: Option<&str>| -> AnyElement {
            v_flex()
                .w_full()
                .h(preview_h)
                .p_4()
                .justify_between()
                .bg(rgb(hex(&t.paper)))
                .border_b_1()
                .border_color(rgb(hex(&t.text)).opacity(0.10))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .w(px(36.))
                                .h(px(4.))
                                .rounded_full()
                                .bg(rgb(hex(&t.accent))),
                        )
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(rgb(hex(&t.background)))
                                .text_size(px(12.))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.muted)))
                                .child(status_hint.unwrap_or(&display_name).to_owned()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.editorial_font())
                        .line_height(relative(1.55))
                        .text_color(rgb(hex(&t.text)))
                        .child(self.tr(
                            "风吹过微黄纸页，\n把心绪轻轻放下。",
                            "Soft daylight on calm paper,\nroom for quiet reading.",
                        )),
                )
                .into_any_element()
        };

        let preview_inner = match (&gallery_key, gallery_state) {
            (Some(_), Some(GalleryImageState::Ready(render_img))) => div()
                .relative()
                .w_full()
                .h(preview_h)
                .bg(rgb(hex(&t.paper)))
                .debug_selector(move || format!("theme-card-image-ready-{i}"))
                .child(
                    img(render_img.clone())
                        .w_full()
                        .h(preview_h)
                        .object_fit(ObjectFit::Cover),
                )
                .into_any_element(),
            (Some(key), Some(GalleryImageState::Failed(_))) => {
                let retry_key = key.clone();
                let danger = if glow_core::theme::is_dark_hex(&t.paper) {
                    0xe68a82u32
                } else {
                    0xb43d2cu32
                };
                v_flex()
                    .w_full()
                    .h(preview_h)
                    .p_4()
                    .justify_between()
                    .bg(rgb(hex(&t.paper)))
                    .border_1()
                    .border_color(rgb(danger).opacity(0.45))
                    .debug_selector(move || format!("theme-card-image-failed-{i}"))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(Icon::new(IconName::CircleAlert).size(px(15.)).text_color(rgb(danger)))
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(danger))
                                    .child(self.tr("预览图加载失败", "Preview failed to load")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "已保留当前主题纸色预览，仍可直接切换空间或重试加载。",
                                "Paper color preview preserved. You can still select this space or retry.",
                            )),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("theme-card-retry-{i}")))
                            .debug_selector(move || format!("theme-card-retry-{i}"))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.retry_gallery_image(&retry_key, cx);
                            }))
                            .px_2p5()
                            .py_1()
                            .rounded_lg()
                            .bg(rgb(hex(&t.background)))
                            .border_1()
                            .border_color(rgb(hex(&t.accent)).opacity(0.55))
                            .text_size(px(12.))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(if en { "Retry preview" } else { "重试加载预览" }),
                    )
                    .into_any_element()
            }
            (Some(_), Some(GalleryImageState::Loading)) => div()
                .w_full()
                .h(preview_h)
                .debug_selector(move || format!("theme-card-placeholder-{i}"))
                .child(paper_placeholder(Some(if en {
                    "Preparing preview…"
                } else {
                    "正在铺开预览…"
                })))
                .into_any_element(),
            (Some(_), None) => {
                if let Some(image) = &t.image {
                    let path = self.store.root.join("themes").join(&t.id).join(image);
                    div()
                        .relative()
                        .w_full()
                        .h(preview_h)
                        .bg(rgb(hex(&t.paper)))
                        .debug_selector(move || format!("theme-card-placeholder-{i}"))
                        .child(paper_placeholder(None))
                        .child(
                            div().absolute().inset_0().child(
                                img(path).w_full().h(preview_h).object_fit(ObjectFit::Cover),
                            ),
                        )
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .h(preview_h)
                        .debug_selector(move || format!("theme-card-placeholder-{i}"))
                        .child(paper_placeholder(None))
                        .into_any_element()
                }
            }
            (None, _) => div()
                .w_full()
                .h(preview_h)
                .debug_selector(move || format!("theme-card-paper-preview-{i}"))
                .child(paper_placeholder(None))
                .into_any_element(),
        };

        // 四颗色点里最浅的两颗加 1px `--muted-ink` 描边（round4 视觉·偏好设置）：
        // 否则浅色点在卡底上实测只有 1.0–1.2:1，「四色」读成两色。
        let swatch_colors = [
            hex(&t.background),
            hex(&t.paper),
            hex(&t.accent),
            hex(&t.text),
        ];
        let mut by_lightness = [0usize, 1, 2, 3];
        by_lightness.sort_by(|a, b| {
            let la = glow_core::theme::relative_luminance(swatch_colors[*a]);
            let lb = glow_core::theme::relative_luminance(swatch_colors[*b]);
            lb.partial_cmp(&la).unwrap_or(std::cmp::Ordering::Equal)
        });
        let lightest = [by_lightness[0], by_lightness[1]];
        let muted_ink = rgb(hex(&active_theme.muted));
        let swatches =
            h_flex()
                .gap_1p5()
                .items_center()
                .children(swatch_colors.iter().enumerate().map(|(index, color)| {
                    let dot = div().size(px(12.)).rounded_full().bg(rgb(*color));
                    if lightest.contains(&index) {
                        dot.border_1().border_color(muted_ink)
                    } else {
                        dot.border_1().border_color(self.border_subtle())
                    }
                }));

        let mut footer_row = h_flex()
            .justify_between()
            .items_center()
            .gap_2()
            .pt_1()
            .child(swatches);
        if is_custom {
            footer_row = footer_row.child(
                h_flex()
                    .id(SharedString::from(format!("theme-custom-actions-{}", t.id)))
                    .gap_1()
                    .items_center()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(self.button(
                        self.tr("编辑", "Edit"),
                        Action::EditCustomTheme(t.id.clone()),
                        cx,
                    ))
                    .child(self.button(
                        self.tr("导出", "Export"),
                        Action::ExportCustomTheme(t.id.clone()),
                        cx,
                    ))
                    .child(self.button(
                        self.tr("删除", "Delete"),
                        Action::DeleteCustomTheme(t.id.clone()),
                        cx,
                    )),
            );
        }

        v_flex()
            .id(SharedString::from(format!("theme-card-{i}")))
            .debug_selector(move || format!("theme-card-{i}"))
            .cursor_pointer()
            .relative()
            .overflow_hidden()
            .w(px(288.))
            .p_3p5()
            .gap_3()
            .rounded_2xl()
            .bg(self.card_surface())
            .border_2()
            .border_color(if active {
                Hsla::from(rgb(hex(&active_theme.accent)))
            } else {
                self.border_subtle()
            })
            .shadow_xs()
            .hover(|style| {
                style
                    .border_color(rgb(hex(&active_theme.accent)).opacity(0.68))
                    .shadow_md()
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(Action::PickTheme(i), window, cx);
            }))
            .child(
                div()
                    .w_full()
                    .rounded_xl()
                    .overflow_hidden()
                    .child(preview_inner),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active_theme.text)))
                                    .text_ellipsis()
                                    .child(Self::theme_display_name(t, self.locale())),
                            )
                            .when(active, |row| {
                                row.child(
                                    Icon::new(IconName::Check)
                                        .size(px(16.))
                                        .text_color(rgb(hex(&active_theme.accent))),
                                )
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&active_theme.muted)))
                            .text_ellipsis()
                            .child(mood_note),
                    ),
            )
            .child(footer_row)
    }
    fn draft_font_preset_family(raw: &str) -> &'static str {
        if raw.contains("LXGW WenKai") {
            "LXGW WenKai"
        } else if raw.contains("Newsreader") {
            "Newsreader"
        } else if raw.contains("Noto Sans") || raw.contains("Microsoft YaHei UI") {
            if cfg!(target_os = "windows") {
                "Microsoft YaHei UI"
            } else if cfg!(target_os = "macos") {
                "PingFang SC"
            } else {
                "Noto Sans CJK SC"
            }
        } else if cfg!(target_os = "windows") {
            "Noto Serif SC"
        } else if cfg!(target_os = "macos") {
            "Songti SC"
        } else {
            "Noto Serif CJK SC"
        }
    }

    pub(super) fn theme_page(&self, cx: &Context<Self>) -> AnyElement {
        let active_theme = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let tabs = [
            (
                SettingsTab::Spaces,
                "settings-tab-spaces",
                self.tr("阅读空间", "Spaces"),
                IconName::Palette,
            ),
            (
                SettingsTab::Ai,
                "settings-tab-ai",
                self.tr("AI 共读", "AI Companion"),
                IconName::Sparkles,
            ),
            (
                SettingsTab::Tts,
                "settings-tab-tts",
                self.tr("听书语音", "Audiobook TTS"),
                IconName::Volume2,
            ),
            (
                SettingsTab::SyncBackup,
                "settings-tab-sync",
                self.tr("同步与备份", "Sync & Backup"),
                IconName::RefreshCw,
            ),
            (
                SettingsTab::General,
                "settings-tab-general",
                self.tr("通用与快捷键", "General & Keys"),
                IconName::Settings,
            ),
        ];

        let mut tab_strip = h_flex()
            .id("settings-tab-strip")
            .w_full()
            .gap_1()
            .flex_wrap()
            .border_b_1()
            .border_color(self.border_subtle());
        for (tab, sel, label, icon) in tabs {
            let active = self.settings_tab == tab;
            let tab_btn = Button::new(SharedString::from(sel))
                .label(label)
                .icon(icon)
                .custom(
                    ButtonCustomVariant::new(cx)
                        .color(Hsla::transparent_black())
                        .foreground(if active {
                            rgb(hex(&active_theme.accent)).into()
                        } else {
                            rgb(hex(&active_theme.muted)).into()
                        })
                        .hover(self.hover_surface())
                        .active(self.active_surface()),
                )
                .rounded_lg()
                .min_h(px(36.))
                .px_3()
                .font_family(self.ui_font())
                .text_size(px(TEXT_BODY))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .debug_selector(move || sel.into())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(Action::SettingsTab(tab), window, cx)
                }));
            tab_strip = tab_strip.child(
                v_flex()
                    .pb_1()
                    .border_b_2()
                    .border_color(if active {
                        Hsla::from(rgb(hex(&active_theme.accent)))
                    } else {
                        Hsla::transparent_black()
                    })
                    .child(tab_btn),
            );
        }

        let mut inner = v_flex()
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
                    .child(
                        div()
                            .debug_selector(|| "themes-scroll-heading".into())
                            .child(self.heading(
                                "",
                                self.tr("偏好设置", "Preferences & Spaces"),
                                self.tr(
                                    "按模块收拢阅读空间、AI 共读、听书语音、加密同步与快捷键，全部数据安安静静留在本机。",
                                    "Organized spaces, AI companion, audiobook TTS, encrypted sync, and keyboard shortcuts, all stored privately on your device.",
                                ),
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            // 页眉补一颗「返回 / 完成」（round4 视觉·偏好设置）。
                            .child(
                                self.button_with_icon_id(
                                    "settings-back",
                                    self.tr("完成", "Done"),
                                    IconName::ArrowLeft,
                                    Action::Page(Page::Shelf),
                                    cx,
                                )
                                .ghost()
                                .debug_selector(|| "settings-back".into()),
                            )
                            .child(
                                h_flex()
                            .gap_2()
                            .items_center()
                            .px_3()
                            .py_1p5()
                            .rounded_full()
                            .bg(rgb(hex(&active_theme.accent)).opacity(0.12))
                            .child(
                                Icon::new(IconName::ShieldCheck)
                                    .size(px(14.))
                                    .text_color(rgb(hex(&active_theme.accent))),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    // 徽标文字用 --ink：强调色对胶囊底只有 4.01:1，不过 AA。
                                    .text_color(rgb(hex(&active_theme.text)))
                                    .child({
                                        let report = glow_core::theme::audit_theme(active_theme);
                                        let ratio = report.text_on_paper;
                                        if en {
                                            format!("Text contrast {ratio:.1}:1 · AAA ≥ 7.0:1")
                                        } else {
                                            format!("当前正文对比度 {ratio:.1}:1 · AAA ≥ 7.0:1")
                                        }
                                    }),
                            ),
                    ),
            ),
            )
            .child(tab_strip);

        match self.settings_tab {
            SettingsTab::Spaces => {
                let all = self.all_themes();
                let mut scenic_row = h_flex().gap_4().flex_wrap();
                let mut classic_row = h_flex().gap_4().flex_wrap();
                let mut custom_row = h_flex().gap_4().flex_wrap();
                let mut custom_count = 0usize;
                for (i, t) in all.iter().enumerate() {
                    let is_scenic = Self::is_scenic_space_id(&t.id);
                    let is_classic = matches!(t.id.as_str(), "paper" | "night" | "prism");
                    let is_custom = !is_scenic && !is_classic;
                    let card = self.theme_card(i, t, active_theme, is_dark, is_custom, cx);
                    if is_scenic {
                        scenic_row = scenic_row.child(card);
                    } else if is_classic {
                        classic_row = classic_row.child(card);
                    } else {
                        custom_count += 1;
                        custom_row = custom_row.child(card);
                    }
                }
                inner = inner
                    .child(
                        v_flex()
                            .gap_3()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_end()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&active_theme.text)))
                                            .child(self.tr("微光空间画廊", "Glow Space Gallery")),
                                    ),
                            )
                            .child(scenic_row),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .pt_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active_theme.text)))
                                    .child(self.tr("经典与光影空间", "Classic & Night Spaces")),
                            )
                            .child(classic_row),
                    );
                if custom_count > 0 {
                    inner = inner.child(
                        v_flex()
                            .gap_3()
                            .pt_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active_theme.text)))
                                    .child(self.tr("我的私藏主题", "My Custom Themes")),
                            )
                            .child(custom_row),
                    );
                }
                inner = inner.child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .p_4()
                        .rounded_2xl()
                        .bg(self.card_surface())
                        .border_1()
                        .border_color(self.border_subtle())
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&active_theme.text)))
                                        .child(self.tr(
                                            "微调专属空间或共享主题包",
                                            "Customize a personal space or share packages",
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&active_theme.muted)))
                                        .child(self.tr(
                                            "可在独立工坊内实时调节配色、字号、字体与行距，主题包绝不包含书籍或日记。",
                                            "Open the standalone Theme Workshop for live typography and swatch editing.",
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .flex_wrap()
                                .items_center()
                                .child(self.button_with_icon(
                                    self.tr("导入主题包", "Import Theme"),
                                    IconName::Plus,
                                    Action::ImportTheme,
                                    cx,
                                ))
                                .child(self.button_with_icon(
                                    self.tr("导出当前主题", "Export Theme"),
                                    IconName::ArrowUpRight,
                                    Action::ExportTheme,
                                    cx,
                                ))
                                .child(
                                    self.button_with_icon(
                                        self.tr("自定义 / 另存主题", "Customize Theme"),
                                        IconName::Feather,
                                        Action::EditTheme,
                                        cx,
                                    )
                                    .primary(),
                                ),
                        ),
                );
                inner = inner
                    .child(self.settings_reading_card(cx))
                    .child(self.settings_metrics_card(cx))
                    .child(self.settings_comfort_card(cx));
            }
            SettingsTab::Ai => {
                inner = inner.child(self.settings_ai_card(cx));
            }
            SettingsTab::Tts => {
                inner = inner.child(self.settings_tts_card(cx));
            }
            SettingsTab::SyncBackup => {
                inner = inner
                    .child(self.settings_sync_card(cx))
                    .child(self.settings_diagnostics_card(cx));
            }
            SettingsTab::General => {
                inner = inner.child(self.settings_general_card(cx));
            }
        }

        v_flex()
            .id("themes-scroll")
            .overflow_y_scroll()
            .track_scroll(&self.themes_scroll)
            .size_full()
            .px_7()
            .py_6()
            .child(inner)
            .into_any_element()
    }

    fn settings_general_card(&self, cx: &Context<Self>) -> AnyElement {
        let active_theme = self.theme();
        let en = self.locale().is_english();
        let zh_active = !en;
        let notice = self
            .spaces_move_notice_visible()
            .then(|| self.spaces_move_notice(cx));
        v_flex()
            .id("settings-general-card")
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(self.card_surface())
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&active_theme.text)))
                                    .child(self.tr("通用与快捷键", "General & Shortcuts")),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active_theme.muted)))
                                    .child(self.tr(
                                        "界面语言、键盘快捷速查及静默更新检查。",
                                        "Interface language, keyboard cheat-sheet, and manual update checks.",
                                    )),
                            ),
                    )
                    .child(
                        h_flex()
                            .p_1()
                            .gap_1()
                            .items_center()
                            .rounded_xl()
                            .bg(self.subtle_surface())
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                div()
                                    .id("locale-zh")
                                    .debug_selector(|| "locale-zh".into())
                                    .cursor_pointer()
                                    .min_h(px(32.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded_lg()
                                    .bg(if zh_active {
                                        self.card_surface().into()
                                    } else {
                                        Hsla::transparent_black()
                                    })
                                    .text_size(px(TEXT_SM))
                                    .font_weight(if zh_active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .font_family(self.ui_font())
                                    .text_color(if zh_active {
                                        rgb(hex(&active_theme.accent))
                                    } else {
                                        rgb(hex(&active_theme.muted))
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::SetLocale("zh-CN".into()), window, cx);
                                    }))
                                    .child("简体中文"),
                            )
                            .child(
                                div()
                                    .id("locale-en")
                                    .debug_selector(|| "locale-en".into())
                                    .cursor_pointer()
                                    .min_h(px(32.))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .rounded_lg()
                                    .bg(if !zh_active {
                                        self.card_surface().into()
                                    } else {
                                        Hsla::transparent_black()
                                    })
                                    .text_size(px(TEXT_SM))
                                    .font_weight(if !zh_active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .font_family(self.ui_font())
                                    .text_color(if !zh_active {
                                        rgb(hex(&active_theme.accent))
                                    } else {
                                        rgb(hex(&active_theme.muted))
                                    })
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::SetLocale("en-US".into()), window, cx);
                                    }))
                                    .child("English"),
                            ),
                    ),
            )
            .when_some(notice, |el, notice| el.child(notice))
            .child(
                h_flex()
                    .gap_2p5()
                    .flex_wrap()
                    .items_center()
                    .pt_1()
                    .child(self.button_with_icon(
                        self.tr("快捷键速查 (Ctrl+/)", "Shortcuts (Ctrl+/)"),
                        IconName::Keyboard,
                        Action::ToggleShortcuts,
                        cx,
                    ))
                    .child(self.button_with_icon(
                        self.tr("打开命令面板 (Ctrl+K)", "Command Palette (Ctrl+K)"),
                        IconName::Command,
                        Action::TogglePalette,
                        cx,
                    )),
            )
            .child(
                v_flex()
                    .id("settings-update-strip")
                    .debug_selector(|| "settings-update-strip".into())
                    .pt_3()
                    .gap_2()
                    .border_t_1()
                    .border_color(self.border_subtle())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_BODY))
                                            .font_family(self.display_font())
                                            .text_color(rgb(hex(&active_theme.text)))
                                            .child(if en {
                                                format!(
                                                    "Version & Quiet Update Check · v{}",
                                                    env!("CARGO_PKG_VERSION")
                                                )
                                            } else {
                                                format!(
                                                    "版本与静默检查更新 · 当前 v{}",
                                                    env!("CARGO_PKG_VERSION")
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&active_theme.muted)))
                                            .child(self.tr(
                                                "完全按需手动检查，启动时绝不弹窗打扰，也不发送任何设备标识。",
                                                "Manual on-demand check only. Never nags on startup and sends zero device telemetry.",
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        self.button_with_icon(
                                            if self.update_rx.is_some() {
                                                self.tr("检查中…", "Checking…")
                                            } else {
                                                self.tr("检查更新", "Check for Updates")
                                            },
                                            IconName::RefreshCw,
                                            Action::CheckForUpdates,
                                            cx,
                                        )
                                        .outline()
                                        .disabled(self.update_rx.is_some()),
                                    )
                                    .when_some(
                                        self.update_outcome
                                            .as_ref()
                                            .filter(|o| o.has_update),
                                        |el, outcome| {
                                            let label = if en {
                                                format!("Download v{}", outcome.latest_version)
                                            } else {
                                                format!("前往下载 v{}", outcome.latest_version)
                                            };
                                            el.child(
                                                self.button_with_icon(
                                                    &label,
                                                    IconName::Download,
                                                    Action::OpenUpdateDownload,
                                                    cx,
                                                )
                                                .primary(),
                                            )
                                        },
                                    ),
                            ),
                    )
                    .when_some(self.update_note.as_ref(), |el, note| {
                        el.child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&active_theme.accent)))
                                .child(note.clone()),
                        )
                    }),
            )
            .into_any_element()
    }

    /// 偏好设置 → 阅读空间：护眼与动效开关 + 在线书源 UA 联系方式。
    ///
    /// 与 `settings_reading_card` 同属「阅读空间」流程，排在它之后，保证滚动到底即可触达。
    /// 偏好设置 → 阅读空间：阅读记录的三项指标开关 + 书海窗景的节气换季。
    /// 每一项单独可关（R01 #2）；阅读速度默认关闭；关闭后阅读记录里显示「这一项已关闭」。
    fn settings_metrics_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        v_flex()
            .id("settings-metrics-card")
            .debug_selector(|| "settings-metrics-card".into())
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("阅读记录与窗景", "Reading log & window scene")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("指标与窗景", "Metrics & window scene")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "三项指标逐项可关，关闭后显示「这一项已关闭」；书海窗景按本机日期的节气换季。",
                                "Each metric can be turned off on its own and then reads \"This one is off\"; the Book Sea window scene follows the solar term of the local date.",
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap_2p5()
                    .child(self.render_switch_setting_row(
                        "toggle-metric-weekly",
                        self.tr("周快照", "Weekly snapshot"),
                        self.tr(
                            "手账阅读记录里的近 7 天 / 近 30 天汇总与月度静读日历。",
                            "The last-7-days and last-30-days summaries and the monthly calendar in the journal reading log.",
                        ),
                        self.store.state.show_weekly_snapshot,
                        Action::ToggleReadingMetric(ReadingMetric::WeeklySnapshot),
                        cx,
                    ))
                    .child(self.render_switch_setting_row(
                        "toggle-metric-words",
                        self.tr("字数", "Word count"),
                        self.tr(
                            "阅读记录里的字数。",
                            "Word counts in the reading log.",
                        ),
                        self.store.state.show_word_count,
                        Action::ToggleReadingMetric(ReadingMetric::WordCount),
                        cx,
                    ))
                    .child(self.render_switch_setting_row(
                        "toggle-metric-pace",
                        self.tr("阅读速度", "Reading pace"),
                        self.tr(
                            "阅读记录里的阅读速度（字 / 分钟）。默认关闭，关闭后不进入任何导出、PNG 与分享。",
                            "Reading pace (words per minute) in the reading log. Off by default; when off it never enters any export, PNG, or share.",
                        ),
                        self.store.state.show_reading_pace,
                        Action::ToggleReadingMetric(ReadingMetric::ReadingPace),
                        cx,
                    ))
                    .child(self.render_switch_setting_row(
                        "toggle-seasonal-window-scene",
                        self.tr("节气窗景", "Solar-term window scene"),
                        {
                            let base = self.tr(
                                "书海窗景随二十四节气换季。只按本机日期，不联网、不取位置。",
                                "The Book Sea window scene changes with the 24 solar terms. Local date only: no network, no location.",
                            );
                            match shelf::solar_term_today() {
                                Some(term) if self.store.state.seasonal_window_scene => format!(
                                    "{base} {}：{}",
                                    self.tr("当前节气", "Current solar term"),
                                    term.name(self.locale().is_english())
                                ),
                                _ => base.to_owned(),
                            }
                        }
                        .as_str(),
                        self.store.state.seasonal_window_scene,
                        Action::ToggleSeasonalWindowScene,
                        cx,
                    )),
            )
            .into_any_element()
    }

    fn settings_comfort_card(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        v_flex()
            .id("settings-comfort-card")
            .debug_selector(|| "settings-comfort-card".into())
            .anchor_scroll(Some(self.settings_comfort_anchor.clone()))
            .p_5()
            .gap_4()
            .rounded_2xl()
            .bg(rgb(hex(&t.paper)).opacity(if is_dark { 0.90 } else { 0.94 }))
            .border_1()
            .border_color(self.border_subtle())
            .shadow_sm()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.accent)))
                            .child(self.tr("护眼与动效", "Eye comfort & motion")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_HEADING))
                            .font_family(self.display_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("阅读舒适度", "Reading Comfort")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "昼夜节律、暖光滤镜与动效开关，以及在线书源 UA 联系方式。",
                                "Daylight rhythm, warm tint and motion switches, plus the online source UA contact.",
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap_2p5()
                    .child(self.comfort_switch_row(
                        "toggle-daylight-auto",
                        self.tr("昼夜节律自动换纸", "Daylight Auto Palette"),
                        self.tr(
                            "在清晨至日落与夜晚之间柔和切换明暗空间，减少刺眼反差。",
                            "Automatically shifts between day and evening reading spaces around dusk.",
                        ),
                        self.store.state.daylight_auto,
                        Action::ToggleDaylightAuto,
                        &self.comfort_daylight_focus,
                        cx,
                    ))
                    .child(self.comfort_switch_row(
                        "toggle-warm-filter",
                        self.tr("护眼暖光滤镜", "Warm Eye-Care Tint"),
                        self.tr(
                            "在阅读页与全屏模式下叠加低饱和琥珀柔光，夜间久读更舒适。",
                            "Adds a soft low-glare amber veil across the reading stage at night.",
                        ),
                        self.store.state.warm_filter,
                        Action::ToggleWarmFilter,
                        &self.comfort_warm_focus,
                        cx,
                    ))
                    .child(self.comfort_switch_row(
                        "toggle-reduced-motion",
                        self.tr("减少动态与粒子", "Reduced Motion"),
                        self.tr(
                            "关闭呼吸光环与微光动效，所有页面静止零帧率消耗。",
                            "Disables animated breathing rings and motion effects for pure still-paper focus.",
                        ),
                        t.reduced_motion,
                        Action::ToggleFlow,
                        &self.comfort_reduced_motion_focus,
                        cx,
                    )),
            )
            // 在线书源 UA 联系方式（可选）：仅存本机专用文件，不进 state.json / 同步 / 备份。
            .child(
                v_flex()
                    .id("settings-online-contact")
                    .debug_selector(|| "settings-online-contact".into())
                    .gap_2()
                    .pt_1()
                    .child(self.render_labeled_field(
                        "online-contact-label",
                        self.tr(
                            "在线书源联系邮箱或网址（可选，用于 User-Agent）",
                            "Online source contact email or URL (optional, used in the User-Agent)",
                        ),
                        div()
                            .w_full()
                            .debug_selector(|| "settings-online-contact-input".into())
                            .child(Input::new(&self.online_contact_input).w_full())
                            .into_any_element(),
                    ))
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "Wikimedia / Open Library 的 UA 政策要求可联系方式；留空或格式无效时使用默认 UA，应用不会编造联系方式。",
                                "Wikimedia / Open Library UA policies ask for a reachable contact; when left blank or invalid the default UA is used, and the app never invents a contact.",
                            )),
                    )
                    .child(
                        h_flex().gap_2().items_center().child(
                            self.button_with_icon(
                                self.tr("保存联系方式", "Save contact"),
                                IconName::Check,
                                Action::SaveOnlineContact,
                                cx,
                            )
                            .track_focus(&self.contact_save_focus),
                        ),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn theme_editor_modal(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let active_theme = self.theme();
        let en = self.locale().is_english();
        let Some(draft) = &self.draft else {
            return div().into_any_element();
        };

        let pick_hex = |idx: usize, fallback: &str| -> (String, bool) {
            let raw = self.fields[idx].read(cx).value().trim().to_owned();
            if glow_core::theme::color(&raw).is_some() {
                (raw, true)
            } else {
                (fallback.to_owned(), false)
            }
        };
        let live_name = {
            let raw = self.fields[0].read(cx).value().trim().to_owned();
            if raw.is_empty() {
                draft.name.clone()
            } else {
                raw
            }
        };
        let (live_bg, bg_valid) = pick_hex(1, &draft.background);
        let (live_paper, paper_valid) = pick_hex(2, &draft.paper);
        let (live_text, text_valid) = pick_hex(3, &draft.text);
        let (live_muted, muted_valid) = pick_hex(4, &draft.muted);
        let (live_accent, accent_valid) = pick_hex(5, &draft.accent);
        let live_font_raw = self.fields[6].read(cx).value().trim().to_owned();
        let live_font_family = Self::draft_font_preset_family(if live_font_raw.is_empty() {
            &draft.font
        } else {
            &live_font_raw
        });
        let live_size = self.fields[7]
            .read(cx)
            .value()
            .trim()
            .parse::<f32>()
            .unwrap_or(draft.font_size)
            .clamp(14.0, 36.0);
        let live_leading = self.fields[8]
            .read(cx)
            .value()
            .trim()
            .parse::<f32>()
            .unwrap_or(draft.line_height)
            .clamp(1.3, 2.6);
        let live_width = self.fields[9]
            .read(cx)
            .value()
            .trim()
            .parse::<f32>()
            .unwrap_or(draft.width as f32)
            .clamp(400.0, 1100.0);
        let live_overlay = self.fields[10]
            .read(cx)
            .value()
            .trim()
            .parse::<f32>()
            .unwrap_or(draft.overlay)
            .clamp(0.0, 1.0);
        let live_volume = self.fields[11]
            .read(cx)
            .value()
            .trim()
            .parse::<f32>()
            .unwrap_or(draft.volume)
            .clamp(0.05, 1.0);

        let live_probe_theme = ReadingTheme {
            background: live_bg.clone(),
            paper: live_paper.clone(),
            text: live_text.clone(),
            muted: live_muted.clone(),
            accent: live_accent.clone(),
            ..draft.clone()
        };
        let live_report = glow_core::theme::audit_theme(&live_probe_theme);
        let live_contrast = live_report.text_on_paper;
        let live_failures = live_report.failing_pairs(en);
        let live_pass = live_report.is_passing()
            && bg_valid
            && paper_valid
            && text_valid
            && muted_valid
            && accent_valid;
        let preview_paper_w = ((live_width - 400.0) / 700.0 * 240.0 + 280.0).clamp(260.0, 560.0);

        type ColorSpec<'a> = (usize, &'a str, &'a str, &'a str, bool, &'a [&'a str]);
        let color_specs: &[ColorSpec<'_>] = &[
            (
                1,
                "label-theme-bg",
                "界面底色 #RRGGBB",
                "Backdrop #RRGGBB",
                bg_valid,
                &["#F6F2EB", "#EDE4D3", "#182028", "#0F1722"],
            ),
            (
                2,
                "label-theme-paper",
                "纸面颜色 #RRGGBB",
                "Paper #RRGGBB",
                paper_valid,
                &["#FFFCF6", "#FAF6EE", "#222B35", "#1C2430"],
            ),
            (
                3,
                "label-theme-text",
                "正文颜色 #RRGGBB",
                "Ink #RRGGBB",
                text_valid,
                &["#24282C", "#1E2A24", "#E2DACE", "#D6DDE8"],
            ),
            (
                4,
                "label-theme-muted",
                "次要文字 #RRGGBB",
                "Muted #RRGGBB",
                muted_valid,
                &["#61676F", "#5E6B64", "#9BA7B4", "#8D9AA8"],
            ),
            (
                5,
                "label-theme-accent",
                "强调色 #RRGGBB",
                "Accent #RRGGBB",
                accent_valid,
                &["#B66634", "#2E6F5E", "#D9A35F", "#7AA2F7"],
            ),
        ];
        let live_colors = [&live_bg, &live_paper, &live_text, &live_muted, &live_accent];
        let mut color_grid = h_flex().flex_wrap().gap_3();
        for (slot, &(field_idx, sel, zh_lbl, en_lbl, valid, swatches)) in
            color_specs.iter().enumerate()
        {
            let cur_hex = live_colors[slot];
            let mut swatch_row = h_flex().gap_1().items_center();
            for &swatch_hex in swatches {
                let is_curr = cur_hex.eq_ignore_ascii_case(swatch_hex);
                let sh_owned = swatch_hex.to_string();
                swatch_row = swatch_row.child(
                    div()
                        .id(SharedString::from(format!(
                            "draft-swatch-{field_idx}-{swatch_hex}"
                        )))
                        .debug_selector(move || {
                            format!(
                                "draft-swatch-{field_idx}-{}",
                                swatch_hex.trim_start_matches('#')
                            )
                        })
                        .cursor_pointer()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_1()
                        .border_color(if is_curr {
                            Hsla::from(rgb(hex(&active_theme.accent)))
                        } else {
                            Hsla::transparent_black()
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(
                                Action::SetDraftSwatch(field_idx, sh_owned.clone()),
                                window,
                                cx,
                            )
                        }))
                        .child(
                            div()
                                .size(px(14.))
                                .rounded_full()
                                .bg(rgb(hex(swatch_hex)))
                                .border_1()
                                .border_color(self.border_strong()),
                        ),
                );
            }
            color_grid = color_grid.child(
                v_flex()
                    .w(px(240.))
                    .gap_1p5()
                    .p_2p5()
                    .rounded_xl()
                    .bg(self.subtle_surface())
                    .border_1()
                    .border_color(if valid {
                        self.border_subtle()
                    } else {
                        Hsla::from(rgb(self.danger_hex()))
                    })
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .debug_selector(move || sel.into())
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active_theme.muted)))
                                    .child(self.tr(zh_lbl, en_lbl)),
                            )
                            .when(!valid, |el| {
                                el.child(
                                    div()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(self.danger_hex()))
                                        .child(self.tr("需 #RRGGBB", "Need #RRGGBB")),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .size(px(28.))
                                    .rounded_lg()
                                    .bg(rgb(hex(cur_hex)))
                                    .border_1()
                                    .border_color(self.border_strong())
                                    .flex_shrink_0(),
                            )
                            .child(div().flex_1().child(Input::new(&self.fields[field_idx]))),
                    )
                    .child(swatch_row),
            );
        }

        let font_presets: &[(&str, &str, &str, &str)] = &[
            (
                "lxgw",
                "霞鹜文楷",
                "LXGW WenKai",
                "LXGW WenKai, Source Han Serif SC, Noto Serif SC, serif",
            ),
            (
                "serif",
                "思源明朝",
                "Source Han Serif",
                "Noto Serif SC, Source Han Serif SC, FangSong, Noto Serif CJK SC, serif",
            ),
            (
                "sans",
                "雅黑 / 苹方",
                "System Sans",
                "Microsoft YaHei UI, PingFang SC, Noto Sans CJK SC, sans-serif",
            ),
            (
                "newsreader",
                "Newsreader 衬线",
                "Newsreader Serif",
                "Newsreader, Source Han Serif SC, Noto Serif SC, serif",
            ),
        ];
        let mut font_chips = h_flex().gap_2().flex_wrap().items_center();
        for &(pid, zh_label, en_label, stack) in font_presets {
            let label = if en { en_label } else { zh_label };
            let active = live_font_raw.contains(stack.split(',').next().unwrap_or("").trim());
            let stack_owned = stack.to_string();
            font_chips = font_chips.child(
                Button::new(SharedString::from(format!("draft-font-{pid}")))
                    .label(label)
                    .outline()
                    .toggled(active)
                    .rounded_lg()
                    .min_h(px(32.))
                    .px_3()
                    .font_family(self.ui_font())
                    .text_size(px(TEXT_SM))
                    .debug_selector(move || format!("draft-font-{pid}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::SelectDraftFont(stack_owned.clone()), window, cx)
                    })),
            );
        }

        let labeled_slider = |label: &str, val_text: String, slider: Stateful<Div>| -> Div {
            v_flex()
                .flex_1()
                .min_w(px(180.))
                .gap_0p5()
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&active_theme.muted)))
                                .child(label.to_owned()),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&active_theme.text)))
                                .child(val_text),
                        ),
                )
                .child(slider)
        };

        let typography_sliders = v_flex()
            .w(px(304.))
            .flex_shrink_0()
            .gap_2()
            .p_3()
            .rounded_xl()
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
            .child(labeled_slider(
                self.tr("正文字号", "Font Size"),
                format!("{live_size:.0} px"),
                self.render_interactive_slider(
                    "draft-slider-size",
                    SliderTarget::DraftFontSize,
                    live_size,
                    self.tr("正文字号 (14–36px)", "Font Size (14–36px)"),
                    window,
                    cx,
                ),
            ))
            .child(labeled_slider(
                self.tr("段落行距", "Line Height"),
                format!("{live_leading:.1}"),
                self.render_interactive_slider(
                    "draft-slider-leading",
                    SliderTarget::DraftLineHeight,
                    live_leading,
                    self.tr("段落行距 (1.3–2.6)", "Line Height (1.3–2.6)"),
                    window,
                    cx,
                ),
            ))
            .child(labeled_slider(
                self.tr("版心宽度", "Page Width"),
                format!("{live_width:.0} px"),
                self.render_interactive_slider(
                    "draft-slider-width",
                    SliderTarget::DraftWidth,
                    live_width,
                    self.tr("版心宽度 (400–1100px)", "Page Width (400–1100px)"),
                    window,
                    cx,
                ),
            ));

        let ambient_sliders = h_flex()
            .gap_4()
            .flex_wrap()
            .p_3()
            .rounded_xl()
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
            .child(labeled_slider(
                self.tr("背景遮罩浓度", "Backdrop Scrim"),
                format!("{}%", (live_overlay * 100.0).round() as u32),
                self.render_interactive_slider(
                    "draft-slider-overlay",
                    SliderTarget::DraftOverlay,
                    live_overlay,
                    self.tr("背景遮罩浓度", "Backdrop Scrim"),
                    window,
                    cx,
                ),
            ))
            .child(labeled_slider(
                self.tr("默认环境音量", "Ambient Volume"),
                format!("{}%", (live_volume * 100.0).round() as u32),
                self.render_interactive_slider(
                    "draft-slider-volume",
                    SliderTarget::DraftVolume,
                    live_volume,
                    self.tr("默认环境音量", "Ambient Volume"),
                    window,
                    cx,
                ),
            ));

        div()
            .id("theme-editor-modal")
            .debug_selector(|| "theme-editor-modal".into())
            .occlude()
            .absolute()
            .inset_0()
            .bg(self.modal_scrim())
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.act(Action::RequestCloseThemeEditor, window, cx)
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if this.active_slider_drag.is_some() {
                    if event.pressed_button == Some(MouseButton::Left) {
                        this.update_slider_drag(event.position, window, cx);
                    } else {
                        this.finish_slider_drag(window, cx);
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_slider_drag(window, cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.finish_slider_drag(window, cx);
                }),
            )
            .child(
                v_flex()
                    .id("theme-editor-dialog")
                    .w(px(960.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&active_theme.paper)))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                h_flex()
                                    .gap_2p5()
                                    .items_center()
                                    .child(
                                        Icon::new(IconName::Palette)
                                            .size(px(18.))
                                            .text_color(rgb(hex(&active_theme.accent))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(hex(&active_theme.text)))
                                            .child(self.tr(
                                                "编辑这个阅读空间",
                                                "Customize This Reading Space",
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        h_flex()
                                            .gap_1p5()
                                            .items_center()
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .bg(if live_pass {
                                                rgb(hex(&active_theme.accent)).opacity(0.14)
                                            } else {
                                                rgb(self.danger_hex()).opacity(0.16)
                                            })
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(if live_pass {
                                                rgb(hex(&active_theme.accent))
                                            } else {
                                                rgb(self.danger_hex())
                                            })
                                            .child(if live_pass {
                                                if en {
                                                    format!("Contrast {live_contrast:.1}:1 · AAA Pass")
                                                } else {
                                                    format!("对比度 {live_contrast:.1}:1 · 全部达标")
                                                }
                                            } else if !live_failures.is_empty() {
                                                live_failures[0].clone()
                                            } else if en {
                                                "Invalid #RRGGBB color".to_owned()
                                            } else {
                                                "存在无效 #RRGGBB 颜色".to_owned()
                                            }),
                                    )
                                    .child(
                                        Button::new("close-theme-editor-x")
                                            .icon(IconName::X)
                                            .ghost()
                                            .size(px(32.))
                                            .rounded_lg()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.act(
                                                    Action::RequestCloseThemeEditor,
                                                    window,
                                                    cx,
                                                )
                                            })),
                                    ),
                            ),
                    )
                    .when(self.theme_editor_confirm_discard, |el| {
                        el.child(
                            h_flex()
                                .id("theme-editor-unsaved-banner")
                                .debug_selector(|| "theme-editor-unsaved-banner".into())
                                .justify_between()
                                .items_center()
                                .flex_wrap()
                                .gap_3()
                                .px_4()
                                .py_3()
                                .rounded_xl()
                                .bg(rgb(self.danger_hex()).opacity(0.12))
                                .border_1()
                                .border_color(rgb(self.danger_hex()).opacity(0.42))
                                .child(
                                    div()
                                        .text_size(px(TEXT_BODY))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&active_theme.text)))
                                        .child(self.tr(
                                            "你有尚未保存的配色或排版改动，关闭将会放弃修改。",
                                            "You have unsaved palette or typography changes.",
                                        )),
                                )
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(self.button(
                                            self.tr("继续编辑", "Keep Editing"),
                                            Action::KeepEditingTheme,
                                            cx,
                                        ))
                                        .child(
                                            Button::new("confirm-discard-theme")
                                                .label(self.tr("放弃更改", "Discard"))
                                                .outline()
                                                .min_h(px(32.))
                                                .px_3()
                                                .text_color(rgb(self.danger_hex()))
                                                .debug_selector(|| "confirm-discard-theme".into())
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.act(Action::CancelTheme, window, cx)
                                                })),
                                        ),
                                ),
                        )
                    })
                    .when_some(self.modal_error.as_ref(), |el, err| {
                        el.child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_xl()
                                .bg(rgb(self.danger_hex()).opacity(0.12))
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .text_color(rgb(self.danger_hex()))
                                .child(err.clone()),
                        )
                    })
                    // Side-by-side Live Reading Preview + Typography Sliders (instant feedback without scrolling)
                    .child(
                        h_flex()
                            .w_full()
                            .gap_4()
                            .items_stretch()
                            .flex_wrap()
                            .child(
                                v_flex()
                                    .id("theme-editor-live-preview")
                                    .debug_selector(|| "theme-editor-live-preview".into())
                                    .flex_1()
                                    .min_w(px(340.))
                                    .p_4()
                                    .items_center()
                                    .justify_center()
                                    .rounded_xl()
                                    .bg(rgb(hex(&live_bg)))
                                    .border_1()
                                    .border_color(rgb(hex(&live_text)).opacity(0.16))
                                    .child(
                                        v_flex()
                                            .w(px(preview_paper_w))
                                            .max_w_full()
                                            .p_4()
                                            .gap_2()
                                            .rounded_xl()
                                            .bg(rgb(hex(&live_paper)))
                                            .shadow_sm()
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .items_center()
                                                    .flex_wrap()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .text_size(px(TEXT_SM))
                                                            .font_family(self.ui_font())
                                                            .text_color(rgb(hex(&live_muted)))
                                                            .child(if en {
                                                                format!(
                                                                    "Live preview · {live_name} · {live_size:.0}px · {live_leading:.2}× · {live_width:.0}px"
                                                                )
                                                            } else {
                                                                format!(
                                                                    "实时纸面预览 · {live_name} · {live_size:.0}px · 行距 {live_leading:.2} · 版心 {live_width:.0}px"
                                                                )
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .px_2()
                                                            .py_0p5()
                                                            .rounded_full()
                                                            .bg(rgb(hex(&live_accent)))
                                                            .text_size(px(TEXT_SM))
                                                            .font_family(self.ui_font())
                                                            .text_color(rgb(hex(&live_paper)))
                                                            .child(self.tr("微光书签", "Glow Mark")),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("theme-editor-preview-sample")
                                                    .debug_selector(|| {
                                                        "theme-editor-preview-sample".into()
                                                    })
                                                    .text_size(px(live_size.min(28.0)))
                                                    .font_family(SharedString::from(
                                                        live_font_family,
                                                    ))
                                                    .line_height(relative(live_leading))
                                                    .text_color(rgb(hex(&live_text)))
                                                    .child(self.tr(
                                                        "灯光不必照亮整片原野，只要足够照见眼前这一页。你调节字号、字体、行距与版心宽度时，纸面会随之安静舒展。",
                                                        "A lamp need not light the whole valley, only the page before you, settling quietly as you tune type, leading, and measure.",
                                                    )),
                                            ),
                                    ),
                            )
                            .child(typography_sliders),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .items_end()
                            .flex_wrap()
                            .child(
                                div().w(px(240.)).child(self.render_labeled_field(
                                    "label-theme-name",
                                    self.tr("主题名称", "Theme Name"),
                                    Input::new(&self.fields[0]).into_any_element(),
                                )),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(280.))
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_weight(FontWeight::MEDIUM)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&active_theme.muted)))
                                            .child(self.tr("正文字体栈", "Reading Font Stack")),
                                    )
                                    .child(font_chips)
                                    .child(Input::new(&self.fields[6])),
                            ),
                    )
                    .child(color_grid)
                    .child(ambient_sliders)
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .items_center()
                            .child(self.button_with_icon(
                                self.tr("选择背景图片", "Choose Backdrop"),
                                IconName::Image,
                                Action::Asset("background".into()),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("选择字体文件", "Choose Font File"),
                                IconName::AArrowDown,
                                Action::Asset("font".into()),
                                cx,
                            ))
                            .child(self.button_with_icon(
                                self.tr("选择环境音", "Choose Soundscape"),
                                IconName::AudioLines,
                                Action::Asset("audio".into()),
                                cx,
                            ))
                            .child(self.render_toggle_switch(
                                "draft-reduced-motion",
                                self.tr("减少动态", "Reduced motion"),
                                draft.reduced_motion,
                                Action::ReducedMotion,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&active_theme.muted)))
                            .child(if en {
                                format!(
                                    "Backdrop: {}  /  Font asset: {}  /  Audio: {}",
                                    draft.image.as_deref().unwrap_or("Built-in"),
                                    draft.font_asset.as_deref().unwrap_or("System"),
                                    draft.audio.as_deref().unwrap_or("None")
                                )
                            } else {
                                format!(
                                    "背景：{}  /  字体文件：{}  /  声音：{}",
                                    draft.image.as_deref().unwrap_or("内置"),
                                    draft.font_asset.as_deref().unwrap_or("系统"),
                                    draft.audio.as_deref().unwrap_or("未选择")
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .items_center()
                            .child(self.button_with_icon(
                                self.tr("应用预览", "Apply Preview"),
                                IconName::Eye,
                                Action::PreviewTheme,
                                cx,
                            ))
                            .child(
                                self.button_with_icon(
                                    self.tr("保存主题", "Save Theme"),
                                    IconName::Check,
                                    Action::SaveTheme,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button(
                                self.tr("恢复默认", "Reset Defaults"),
                                Action::ResetTheme,
                                cx,
                            ))
                            .child(self.button(
                                self.tr("取消", "Cancel"),
                                Action::RequestCloseThemeEditor,
                                cx,
                            )),
                    ),
            )
            .into_any_element()
    }
}
