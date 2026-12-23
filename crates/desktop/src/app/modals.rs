use super::*;

/// PageUp / PageDown 在命令面板里跳的项数（R27 S1）。
const PALETTE_PAGE_STEP: usize = 5;

/// 键帽标签：GPUI 在 Windows / Linux 上把修饰键写成 `ctrl-` / `alt-` / `shift-`（带连字符），
/// 键帽里去掉连字符并把首字母大写（`Ctrl` / `Alt` / `Shift`）；macOS 的符号（`⌃ ⌥ ⌘ ⇧`）原样保留。
fn keycap_label(rendered: String) -> String {
    let word = rendered.strip_suffix('-').unwrap_or(&rendered);
    let mut chars = word.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {
            first.to_ascii_uppercase().to_string() + chars.as_str()
        }
        _ => word.to_owned(),
    }
}

/// 一个绑定渲染成的逐键键帽：修饰键在前、键在后，顺序与 GPUI 的 `display` 一致
/// （control → alt → platform → shift → key）。
///
/// 每一枚键帽都走 GPUI 的 `Keystroke::display(os)`：macOS 得 `⌃ ⌥ ⌘ ⇧ ↑ ↓ ← → ⇥ ⎋`，
/// Windows / Linux 得 `Ctrl` `Alt` `Shift` 与原样键名。键本身取 `KeybindingKeystroke` 的显示键
/// （Windows 上 `ctrl-@` 的显示键是 `2`），因此键帽与实际生效的键一致，不再手写 `"Ctrl"` / `"⌘"`。
fn keycap_chips(keystroke: &KeybindingKeystroke, os: OperatingSystem) -> Vec<String> {
    let modifiers = *keystroke.modifiers();
    let mut chips = Vec::new();
    for (on, modifier) in [
        (
            modifiers.control,
            Modifiers {
                control: true,
                ..Modifiers::none()
            },
        ),
        (
            modifiers.alt,
            Modifiers {
                alt: true,
                ..Modifiers::none()
            },
        ),
        (
            modifiers.platform,
            Modifiers {
                platform: true,
                ..Modifiers::none()
            },
        ),
        (
            modifiers.shift,
            Modifiers {
                shift: true,
                ..Modifiers::none()
            },
        ),
    ] {
        if on {
            let rendered = Keystroke {
                modifiers: modifier,
                key: String::new(),
                key_char: None,
            }
            .display(os)
            .to_string();
            chips.push(keycap_label(rendered));
        }
    }
    let key = Keystroke {
        modifiers: Modifiers::none(),
        key: keystroke.key().to_owned(),
        key_char: None,
    };
    chips.push(keycap_label(key.display(os).to_string()));
    chips
}

/// 某个动作在 `bindings()` 里**实际生效**的全部键帽组（每个绑定一组）。
/// 直接读注册进 keymap 的 `KeyBinding`，键帽与生效键位不会各写各的。
pub(super) fn binding_keycaps<A: gpui_kit::Action>(action: &A, cx: &App) -> Vec<Vec<String>> {
    let os = cx.platform_info().os;
    bindings()
        .iter()
        .filter(|binding| binding.action().partial_eq(action))
        .map(|binding| {
            binding
                .keystrokes()
                .iter()
                .flat_map(|keystroke| keycap_chips(keystroke, os))
                .collect()
        })
        .collect()
}

impl ReadingApp {
    /// 一枚键帽 chip：纸面底 + 1px 结构边线 + muted 字（DESIGN §2.2：圆角 6–8px）。
    fn keycap_chip(&self, label: String) -> AnyElement {
        let t = self.theme();
        div()
            .flex_shrink_0()
            .px_1p5()
            .py_0p5()
            .rounded(px(6.))
            .bg(rgb(hex(&t.paper)).opacity(0.92))
            .border_1()
            .border_color(self.border_subtle())
            .text_size(px(TEXT_SM))
            .font_family(self.ui_font())
            .text_color(rgb(hex(&t.muted)))
            .child(label)
            .into_any_element()
    }

    /// 一行键帽：每个绑定一组，组间用「·」分隔（组合键之间不写「+」，用间距表达）；
    /// `path` 是跟在键帽后面的面板路径说明（如「→ 声景」）。
    fn keycaps_row(&self, groups: Vec<Vec<String>>, path: Option<String>) -> AnyElement {
        let t = self.theme();
        let mut row = h_flex().flex_shrink_0().gap_1().items_center();
        for (index, chips) in groups.into_iter().enumerate() {
            if index > 0 {
                row = row.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child("·"),
                );
            }
            for chip in chips {
                row = row.child(self.keycap_chip(chip));
            }
        }
        if let Some(path) = path {
            row = row.child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(path),
            );
        }
        row.into_any_element()
    }

    /// 选中项滚入视口，上下各留 8px（cmdk 的 `scroll-padding-block: 8px`）。
    /// 列表还没布局（拿不到子项几何）时退回 GPUI 的 `scroll_to_item`。
    fn scroll_palette_selection_into_view(&self, index: usize) {
        const SCROLL_PADDING: f32 = 8.0;
        let handle = &self.palette_scroll;
        let Some(item) = handle.bounds_for_item(index) else {
            handle.scroll_to_item(index);
            return;
        };
        let viewport = handle.bounds();
        let mut offset = handle.offset();
        let item_top = item.top() + offset.y;
        let item_bottom = item.bottom() + offset.y;
        let view_top = viewport.top() + px(SCROLL_PADDING);
        let view_bottom = viewport.bottom() - px(SCROLL_PADDING);
        if item_top < view_top {
            offset.y += view_top - item_top;
        } else if item_bottom > view_bottom {
            offset.y -= item_bottom - view_bottom;
        } else {
            return;
        }
        let max = handle.max_offset();
        if max.y < px(0.) {
            offset.y = offset.y.clamp(max.y, px(0.));
        }
        handle.set_offset(offset);
    }

    /// 书摘卡模态的单选组键盘操作：←/→（与 ↑/↓）切换版式，导出仍是唯一主操作。
    /// 走应用级拦截器：模态里没有可聚焦控件，元素级 `capture_key_down` 拿不到键，
    /// 而根绑定把 ←/→ 当翻页。
    pub(super) fn intercept_quote_card_keys(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.active_modal, Some(ActiveModal::QuoteCard(_))) {
            return;
        }
        let modifiers = keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.shift {
            return;
        }
        if keystroke.is_ime_in_progress() {
            return;
        }
        let forward = match keystroke.key.as_str() {
            "right" | "down" => true,
            "left" | "up" => false,
            _ => return,
        };
        let long_available = self.quote_card_long_draft.is_some();
        let mut next = self.quote_card_export.step(forward);
        for _ in 0..QuoteCardExport::ALL.len() {
            if !matches!(next, QuoteCardExport::LongImage) || long_available {
                break;
            }
            next = next.step(forward);
        }
        self.select_quote_card_export(next, cx);
        cx.stop_propagation();
    }

    /// 命令面板打开期间的 Home / End / PageUp / PageDown（R27 #4）。
    ///
    /// 必须走应用级拦截器：keymap 派发先于元素级 `capture_key_down`，而搜索框的 `Input` 上下文
    /// 绑定了这四个键（`home` / `end` / `pageup` / `pagedown`），根绑定又把 PageUp / PageDown 当翻页。
    /// 拦截器在 keymap 派发之前运行，吃掉这四个键后不再向后传播。
    pub(super) fn intercept_palette_navigation_key(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) {
        if !self.is_palette_open() {
            return;
        }
        let modifiers = keystroke.modifiers;
        if modifiers.control || modifiers.alt || modifiers.platform || modifiers.shift {
            return;
        }
        // 输入法未完成时不抢键。
        if keystroke.is_ime_in_progress() {
            return;
        }
        if !matches!(
            keystroke.key.as_str(),
            "home" | "end" | "pageup" | "pagedown"
        ) {
            return;
        }
        let len = self.filtered_palette_commands(cx).len();
        if len == 0 {
            return;
        }
        let current = self.palette_selected.min(len - 1);
        let target = match keystroke.key.as_str() {
            "home" => 0,
            "end" => len - 1,
            "pagedown" => (current + PALETTE_PAGE_STEP).min(len - 1),
            _ => current.saturating_sub(PALETTE_PAGE_STEP),
        };
        self.palette_selected = target;
        self.scroll_palette_selection_into_view(target);
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn render_floating_toast(
        &self,
        t: &ReadingTheme,
        webview_visible: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let is_err = self.error.is_some();
        let message = self.error.as_ref().or(self.notice.as_ref())?.clone();
        let accent_hex = if is_err {
            self.danger_hex()
        } else {
            hex(&t.accent)
        };
        let dark = self.is_dark();
        let dismiss_action = if is_err {
            Action::DismissError
        } else {
            Action::DismissNotice
        };
        let bottom_offset = if webview_visible { px(5.) } else { px(20.) };
        Some(
            div()
                .id("global-floating-toast-layer")
                .absolute()
                .bottom(bottom_offset)
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .px_6()
                .child(
                    h_flex()
                        .id("global-floating-toast")
                        .debug_selector(|| "global-floating-toast".into())
                        .occlude()
                        .max_w(px(640.))
                        .gap_2p5()
                        .items_center()
                        .px_4()
                        .py_2()
                        .rounded_xl()
                        .bg(rgb(hex(&t.paper)).opacity(0.98))
                        .border_1()
                        .border_color(rgb(accent_hex).opacity(if is_err { 0.65 } else { 0.36 }))
                        .shadow_lg()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            Icon::new(if is_err {
                                IconName::CircleAlert
                            } else {
                                IconName::Check
                            })
                            .size(px(15.))
                            .text_color(rgb(accent_hex)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(if is_err {
                                    rgb(accent_hex)
                                } else {
                                    rgb(hex(&t.text))
                                })
                                .child(message),
                        )
                        .child(
                            div()
                                .id("toast-dismiss-btn")
                                .debug_selector(|| "toast-dismiss-btn".into())
                                .cursor_pointer()
                                .flex_shrink_0()
                                .size(px(28.))
                                .rounded_lg()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|s| {
                                    s.bg(rgb(accent_hex).opacity(if dark { 0.20 } else { 0.12 }))
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.act(dismiss_action.clone(), window, cx);
                                }))
                                .child(
                                    Icon::new(IconName::X)
                                        .size(px(13.))
                                        .text_color(rgb(hex(&t.muted))),
                                ),
                        ),
                )
                .into_any_element(),
        )
    }

    pub(super) fn modal_inline_error(&self) -> Option<AnyElement> {
        let err = self.modal_error.as_ref()?;
        let danger = self.danger_hex();
        Some(
            h_flex()
                .id("modal-inline-error")
                .debug_selector(|| "modal-inline-error".into())
                .gap_2()
                .items_center()
                .px_3()
                .py_2()
                .rounded_lg()
                .bg(rgb(danger).opacity(if self.is_dark() { 0.18 } else { 0.10 }))
                .border_1()
                .border_color(rgb(danger).opacity(0.38))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size(px(14.))
                        .text_color(rgb(danger)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(12.5))
                        .font_family(self.ui_font())
                        .text_color(rgb(danger))
                        .child(err.clone()),
                )
                .into_any_element(),
        )
    }

    /// 首启的就地隐私说明（不阻塞）。
    ///
    /// 首屏即书房：进入程序就看到书房与示范短篇，这条说明只是书房右上角一张可关闭的便签，
    /// 不盖住内容、不阻断点击。点「知道了」写入 `privacy_seen`（跳过语义与状态迁移不变）。
    /// 只在书房页、且没有弹层时出现；正在读书或开着弹层时不打扰。
    #[inline(never)]
    pub(super) fn render_welcome(&self, t: &ReadingTheme, cx: &Context<Self>) -> AnyElement {
        if self.page != Page::Shelf || self.active_modal.is_some() {
            return div().into_any_element();
        }
        v_flex()
            .id("first-run-privacy-note")
            .debug_selector(|| "first-run-privacy-note".into())
            .absolute()
            .top_6()
            .right_6()
            .w(px(320.))
            .max_w_full()
            .p_4()
            .gap_2p5()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(0.98))
            .border_1()
            .border_color(self.border_strong())
            .shadow_lg()
            .child(
                div()
                    .text_size(px(TEXT_BODY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.tr("本地优先", "Local-First")),
            )
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .line_height(relative(1.6))
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "书库、划线、手账和检索都存在这台电脑上。只有你主动触发 AI 共读、纸边释义或完读信时，才把当次那一小段发给你的模型。",
                        "Library, highlights, journal, and search stay on this machine. Only when you trigger AI reading, a footnote, or a completion letter is that one passage sent to your model.",
                    )),
            )
            .child(
                h_flex().w_full().justify_end().child(
                    self.button_with_icon(
                        self.tr("知道了", "Got it"),
                        IconName::Check,
                        Action::Privacy,
                        cx,
                    )
                    .primary(),
                ),
            )
            .into_any_element()
    }
    #[inline(never)]
    pub(super) fn render_confirm(
        &self,
        t: &ReadingTheme,
        confirm: &ConfirmAction,
        cx: &Context<Self>,
    ) -> AnyElement {
        let (title, body, danger_verb): (&'static str, String, &'static str) = match confirm {
            ConfirmAction::ClearJournal => (
                self.tr("清空全部私人手账？", "Clear all journal entries?"),
                self.tr(
                    "清空后 5 秒内可撤销。你的书籍与阅读进度不会受到影响。",
                    "You can undo within 5 seconds. Your books and reading progress stay safe.",
                )
                .to_owned(),
                self.tr("清空全部手账", "Clear All Journal"),
            ),
            ConfirmAction::RemoveBook(_) => (
                self.tr("把这本书移出书架？", "Remove this book from your library?"),
                self.tr(
                    "原磁盘文件不会被删除，已经留下的手账笔记仍会保留。",
                    "Your original file on disk will not be deleted, and journal notes remain intact.",
                )
                .to_owned(),
                self.tr("移出书架", "Remove Book"),
            ),
            ConfirmAction::DeleteJournalEntry(_) => (
                self.tr("删除这篇手账？", "Delete this journal entry?"),
                self.tr(
                    "删除后 5 秒内可撤销，其余手账与划线不受影响。",
                    "You can undo within 5 seconds. Other notes and highlights stay intact.",
                )
                .to_owned(),
                self.tr("删除这篇手账", "Delete Entry"),
            ),
            ConfirmAction::DeleteHighlight { excerpt, note, .. } => {
                let snippet: String = excerpt.trim().chars().take(64).collect();
                let en = self.locale().is_english();
                let scope_body = match note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
                    Some(n) => {
                        let note_preview: String = n.chars().take(48).collect();
                        if en {
                            format!(
                                "Original line: “{snippet}”\nAssociated margin note (“{note_preview}”) will also be removed from this book and sync. Previously appended journal drafts stay untouched."
                            )
                        } else {
                            format!(
                                "原文：「{snippet}」\n将一并删除这条划线及其关联批注（“{note_preview}”）并同步移除；此前已追加到手账草稿的内容不会被追改。"
                            )
                        }
                    }
                    None => {
                        if en {
                            format!(
                                "Original line: “{snippet}”\nThis highlight will be removed from the book and synced. Previously appended journal drafts stay untouched."
                            )
                        } else {
                            format!(
                                "原文：「{snippet}」\n将删除这条划线并同步移除，书页原文与已追加的手账草稿不受影响。"
                            )
                        }
                    }
                };
                (
                    self.tr("删除这条划线？", "Delete this highlight?"),
                    scope_body,
                    self.tr("删除这条划线", "Delete Highlight"),
                )
            }
            ConfirmAction::DeleteCustomTheme(_) => (
                self.tr("删除这个自定义阅读空间？", "Delete this custom reading space?"),
                self.tr(
                    "主题配置与随附本地素材将被移除；如果当前正在使用，将切回默认「晴空旧书房」。",
                    "This theme and its local assets will be removed. If active, Glow switches back to Sunlit Study.",
                )
                .to_owned(),
                self.tr("删除这个主题", "Delete Theme"),
            ),
            ConfirmAction::RemoveCustomRadioStation(_) => (
                self.tr("移除这个自定义电台？", "Remove this custom station?"),
                self.tr(
                    "该电台将从你的刻度尺与收藏列表中移出，随时可以重新添加。",
                    "This station will be removed from your dial and favorites. You can re-add it anytime.",
                )
                .to_owned(),
                self.tr("移除这个电台", "Remove Station"),
            ),
        };
        let danger = self.danger_hex();
        v_flex()
            .id("confirm-modal-overlay")
            .debug_selector(|| "confirm-modal-overlay".into())
            .occlude()
            .absolute()
            .inset_0()
            .size_full()
            .p_6()
            .items_center()
            .justify_center()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::Cancel, window, cx);
            }))
            .child(
                v_flex()
                    .id("confirm-modal-dialog")
                    .debug_selector(|| "confirm-modal-dialog".into())
                    .occlude()
                    .w(px(480.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(rgb(danger).opacity(0.45))
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .gap_2p5()
                            .items_center()
                            .child(
                                Icon::new(IconName::CircleAlert)
                                    .size(px(20.))
                                    .text_color(rgb(danger)),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&t.text)))
                                    .child(title),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_family(self.ui_font())
                            .line_height(relative(1.65))
                            .text_color(rgb(hex(&t.muted)))
                            .child(body),
                    )
                    .when_some(self.modal_inline_error(), |el, err| el.child(err))
                    .child(
                        h_flex()
                            .pt_1()
                            .gap_2p5()
                            .justify_end()
                            .child(
                                self.button(self.tr("保留", "Keep"), Action::Cancel, cx)
                                    .outline(),
                            )
                            .child({
                                let confirm_clone = confirm.clone();
                                if matches!(
                                    confirm_clone,
                                    ConfirmAction::DeleteJournalEntry(_)
                                        | ConfirmAction::ClearJournal
                                ) {
                                    let btn_id = format!("confirm-{danger_verb}");
                                    #[cfg(all(test, feature = "ui-test"))]
                                    self.record_rendered_button_id(&btn_id);
                                    Button::new(SharedString::from(btn_id))
                                        .label(danger_verb.to_owned())
                                        .danger()
                                        .font_family(self.ui_font())
                                        .text_size(px(TEXT_BODY))
                                        .disabled(self.busy)
                                        .debug_selector(|| "confirm-destructive-btn".into())
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            if this.store.state.journal_locked {
                                                this.set_error(this.tr(
                                                    "手账私密锁已开启，请先解锁手账后再删除。",
                                                    "Journal Privacy Lock is active. Unlock your journal first.",
                                                ));
                                                this.close_modal(window, cx);
                                                cx.notify();
                                                return;
                                            }
                                            match this.confirm_journal_delete_action(
                                                &confirm_clone,
                                                window,
                                                cx,
                                            ) {
                                                Ok(()) => this.close_modal(window, cx),
                                                Err(err) => this.set_error(err.to_string()),
                                            }
                                            cx.notify();
                                        }))
                                } else {
                                    self.button(danger_verb, Action::ConfirmDestructive, cx)
                                        .danger()
                                        .debug_selector(|| "confirm-destructive-btn".into())
                                }
                            }),
                    ),
            )
            .into_any_element()
    }
    #[inline(never)]
    pub(super) fn quote_card_modal(
        &self,
        draft: &QuoteCardDraft,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let en = self.locale().is_english();
        let accent_hex = hex(&t.accent);
        let mut style_row = h_flex().gap_2().flex_wrap();
        style_row = style_row.child(self.pill_button(
            QuoteCardStyle::Active.label_for(en),
            None,
            draft.style == QuoteCardStyle::Active,
            Action::QuoteCardStyle(QuoteCardStyle::Active),
            cx,
        ));
        for style in QuoteCardStyle::ALL {
            style_row = style_row.child(self.pill_button(
                style.label_for(en),
                None,
                draft.style == style,
                Action::QuoteCardStyle(style),
                cx,
            ));
        }
        // 预览：与导出走同一条渲染路径的真实 PNG（选中变化时重渲一次，不逐帧重渲）。
        let preview = match self.quote_card_preview.clone() {
            Some(image) => img(image)
                .max_w(px(360.))
                .max_h(px(440.))
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .w(px(360.))
                .p_5()
                .rounded(px(8.))
                .border_1()
                .border_color(self.border_subtle())
                .text_size(px(TEXT_SM))
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(
                    self.quote_card_preview_error
                        .clone()
                        .unwrap_or_else(|| self.tr("预览生成中…", "Rendering preview…").to_owned()),
                )
                .into_any_element(),
        };
        // 版式单选组：逐键 chip 之外的第二个键盘可操作控件（←/→ 切换、点击选择、导出是唯一主操作）。
        let long_available = self.quote_card_long_draft.is_some();
        let mut export_group = v_flex().gap_1p5();
        for (idx, option) in QuoteCardExport::ALL.into_iter().enumerate() {
            let selected = option == self.quote_card_export;
            let disabled = matches!(option, QuoteCardExport::LongImage) && !long_available;
            let dot = div()
                .size(px(14.))
                .rounded_full()
                .border_1()
                .border_color(rgb(accent_hex).opacity(if disabled { 0.35 } else { 0.9 }))
                .flex()
                .items_center()
                .justify_center()
                .when(selected, |this| {
                    this.child(div().size(px(7.)).rounded_full().bg(rgb(accent_hex)))
                });
            let mut row = div()
                .id(SharedString::from(format!("quote-card-export-{idx}")))
                .debug_selector(move || format!("quote-card-export-{idx}"))
                .flex()
                .items_center()
                .gap_2()
                .px_2p5()
                .py_1p5()
                .rounded(px(6.))
                .border_1()
                .border_color(if selected {
                    rgb(accent_hex).opacity(0.55)
                } else {
                    self.border_subtle().into()
                })
                .bg(if selected {
                    rgb(accent_hex).opacity(0.10)
                } else {
                    rgb(0x000000).opacity(0.0)
                })
                .child(dot)
                .child(
                    div()
                        .text_size(px(TEXT_BODY))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)).opacity(if disabled { 0.45 } else { 1.0 }))
                        .child(option.label_for(en)),
                );
            if !disabled {
                row = row
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::QuoteCardExport(option), window, cx);
                    }));
            }
            export_group = export_group.child(row);
        }
        div()
            .id("quote-card-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CloseQuoteCard, window, cx);
            }))
            .child(
                v_flex()
                    .id("quote-card-dialog")
                    .occlude()
                    .w(px(740.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_5()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(self.tr("微光书摘卡", "Quote card")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(self.tr(
                                                "把这一句做成一张书摘卡",
                                                "Turn this excerpt into a quote card",
                                            )),
                                    ),
                            )
                            .child(self.button_with_icon(
                                self.tr("关闭", "Close"),
                                IconName::X,
                                Action::CloseQuoteCard,
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_6()
                            .items_start()
                            .flex_wrap()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(preview)
                                    .when_some(
                                        self.quote_card_preview_note.clone(),
                                        |this, note| {
                                            this.child(
                                                div()
                                                    .max_w(px(360.))
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .line_height(relative(1.5))
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(note),
                                            )
                                        },
                                    ),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w(px(240.))
                                    .gap_4()
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(self.tr("选择版式", "Choose a layout")),
                                            )
                                            .child(export_group)
                                            .when(!long_available, |this| {
                                                this.child(
                                                    div()
                                                        .text_size(px(TEXT_SM))
                                                        .font_family(self.ui_font())
                                                        .line_height(relative(1.5))
                                                        .text_color(rgb(hex(&t.muted)))
                                                        .child(self.tr(
                                                            "长图需要同一本书的 3–8 条划线。",
                                                            "A long image needs 3–8 highlights from one book.",
                                                        )),
                                                )
                                            }),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(self.tr("配色空间", "Color space")),
                                            )
                                            .child(style_row),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .line_height(relative(1.65))
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr(
                                                "导出为高清 PNG 图片，100% 本地绘制、不上传任何内容。",
                                                "Exported locally as a high-resolution PNG. Zero network uploads.",
                                            )),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(
                                                self.button_with_icon(
                                                    self.tr("导出 PNG", "Export PNG"),
                                                    IconName::ImageDown,
                                                    Action::SaveQuoteCardPng,
                                                    cx,
                                                )
                                                .primary()
                                                .w_full(),
                                            )
                                            .child(
                                                self.button_with_icon(
                                                    self.tr("复制文字摘录", "Copy Excerpt"),
                                                    IconName::Copy,
                                                    Action::CopyQuoteCardText,
                                                    cx,
                                                )
                                                .outline()
                                                .w_full(),
                                            ),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
    pub(super) fn filtered_palette_commands(
        &self,
        cx: &App,
    ) -> Vec<(&'static str, &'static str, IconName, Action)> {
        struct PaletteItem {
            zh_title: &'static str,
            en_title: &'static str,
            zh_desc: &'static str,
            en_desc: &'static str,
            keywords: &'static str,
            icon: IconName,
            action: Action,
        }

        let en = self.locale().is_english();
        let query = self.palette_input.read(cx).value().trim().to_lowercase();
        let mut entries = vec![
            PaletteItem {
                zh_title: "主题 · 晴空旧书房（蓝天流云）",
                en_title: "Theme · Sunlit Study",
                zh_desc: "原创晴空流云与高窗书桌手绘主题",
                en_desc: "Open sky daylight theme with quiet reading paper",
                keywords: "theme space sky sunlit clouds light",
                icon: IconName::Cloud,
                action: Action::PickTheme(0),
            },
            PaletteItem {
                zh_title: "主题 · 夏风樟树下（林荫晴雨）",
                en_title: "Theme · Camphor Grove",
                zh_desc: "原创古樟树荫与林间晴雨 · 柔和绿荫",
                en_desc: "Soft forest canopy green with a shaded, quiet page",
                keywords: "theme space green forest totoro leaf",
                icon: IconName::Leaf,
                action: Action::PickTheme(4),
            },
            PaletteItem {
                zh_title: "主题 · 浅海晚风号（浅海黄昏）",
                en_title: "Theme · Evening Tide",
                zh_desc: "原创浅海黄昏与远岸灯塔 · 温柔暖杏玫红",
                en_desc: "Warm coastal dusk with amber and rose tones",
                keywords: "theme space sea twilight dusk",
                icon: IconName::Sun,
                action: Action::PickTheme(5),
            },
            PaletteItem {
                zh_title: "主题 · 山谷秘密花园（晨雾花海）",
                en_title: "Theme · Secret Meadow",
                zh_desc: "原创山谷花海与雪山微风 · 柔和丁香紫",
                en_desc: "Mist-soft lilac meadow for relaxed reading",
                keywords: "theme space meadow wind lilac flower",
                icon: IconName::Wind,
                action: Action::PickTheme(6),
            },
            PaletteItem {
                zh_title: "主题 · 海港烘焙屋（海风暖阳）",
                en_title: "Theme · Harbor Bakery",
                zh_desc: "原创红瓦海港与暖阳窗台 · 温柔陶土金",
                en_desc: "Sunlit terracotta paper with warm sea breeze",
                keywords: "theme space harbor warm gold amber",
                icon: IconName::Sun,
                action: Action::PickTheme(7),
            },
            PaletteItem {
                zh_title: "主题 · 雨夜灯笼巷（暖灯夜读）",
                en_title: "Theme · Lantern Alley",
                zh_desc: "原创暖灯雨窗与暮川萤火 · 深色治愈夜读",
                en_desc: "Warm lantern glow on dark evening paper",
                keywords: "theme space dark night lantern warm",
                icon: IconName::Flame,
                action: Action::PickTheme(8),
            },
            PaletteItem {
                zh_title: "主题 · 素纸晨光",
                en_title: "Theme · Warm Paper",
                zh_desc: "温润古典纸页",
                en_desc: "Classic ivory parchment with crisp charcoal ink",
                keywords: "theme space paper light ivory",
                icon: IconName::Sun,
                action: Action::PickTheme(1),
            },
            PaletteItem {
                zh_title: "主题 · 静夜台灯",
                en_title: "Theme · Midnight Lamp",
                zh_desc: "低亮度柔和深色夜读",
                en_desc: "Low-glare charcoal theme for late-night pages",
                keywords: "theme space dark night lamp",
                icon: IconName::Moon,
                action: Action::PickTheme(2),
            },
            PaletteItem {
                zh_title: "主题 · 月夜星砂",
                en_title: "Theme · Moonlit Slate",
                zh_desc: "低饱和深蓝灰暗夜空间",
                en_desc: "Muted slate blue dark theme for late-night pages",
                keywords: "theme space slate prism dark night",
                icon: IconName::Moon,
                action: Action::PickTheme(3),
            },
            PaletteItem {
                zh_title: if self.audio.is_some() {
                    "声景 · 关闭环境音"
                } else {
                    "声景 · 开启环境音"
                },
                en_title: if self.audio.is_some() {
                    "Soundscape · Mute Ambient"
                } else {
                    "Soundscape · Play Ambient"
                },
                zh_desc: "切换微光原生程序化自然声景",
                en_desc: "Toggle built-in procedural ambient soundscape",
                keywords: "soundscape audio rain ambient mute play",
                icon: if self.audio.is_some() {
                    IconName::VolumeX
                } else {
                    IconName::AudioLines
                },
                action: Action::Audio,
            },
            PaletteItem {
                zh_title: "声景 · 天空细雨",
                en_title: "Soundscape · Soft Rain",
                zh_desc: "柔润粉红噪声与细微雨滴",
                en_desc: "Soft pink rain with gentle eaves droplets",
                keywords: "soundscape rain audio",
                icon: IconName::CloudRain,
                action: Action::Soundscape(SoundscapePreset::Rain),
            },
            PaletteItem {
                zh_title: "声景 · 壁炉微光",
                en_title: "Soundscape · Hearth Fire",
                zh_desc: "深沉暖流与柔和木柴轻响",
                en_desc: "Warm fireplace crackle and soft amber rumble",
                keywords: "soundscape fireplace hearth audio",
                icon: IconName::Flame,
                action: Action::Soundscape(SoundscapePreset::Fireplace),
            },
            PaletteItem {
                zh_title: "声景 · 静夜微风",
                en_title: "Soundscape · Night Breeze",
                zh_desc: "缓慢林风与远景夜鸣",
                en_desc: "Forest breeze and distant night insects",
                keywords: "soundscape breeze wind audio",
                icon: IconName::Wind,
                action: Action::Soundscape(SoundscapePreset::Breeze),
            },
            PaletteItem {
                zh_title: "声景 · 黑曜星穹",
                en_title: "Soundscape · Night Sky",
                zh_desc: "空灵和谐持续音与水晶风铃",
                en_desc: "Dreamy ninth chords with delicate wind chimes",
                keywords: "soundscape cosmos sky sleep chime audio",
                icon: IconName::Moon,
                action: Action::Soundscape(SoundscapePreset::Cosmos),
            },
            PaletteItem {
                zh_title: "声景 · 浅海电车",
                en_title: "Soundscape · Sea Tram",
                zh_desc: "铁轨轻律与浅海潮汐浪声",
                en_desc: "Soft coastal rail rhythm with gentle tides",
                keywords: "soundscape train tram sea wave audio",
                icon: IconName::CloudRain,
                action: Action::Soundscape(SoundscapePreset::Train),
            },
            PaletteItem {
                zh_title: "声景 · 治愈琴韵",
                en_title: "Soundscape · Gentle Piano",
                zh_desc: "温柔电钢轻缓五声琶音",
                en_desc: "Slow pentatonic electric piano harmonies",
                keywords: "soundscape piano music audio",
                icon: IconName::AudioLines,
                action: Action::Soundscape(SoundscapePreset::Piano),
            },
            PaletteItem {
                zh_title: "声景 · 打开 6 轨多轨混音台",
                en_title: "Soundscape · Open 6-Track Mixer",
                zh_desc: "自由叠加细雨、壁炉、浅海电车与治愈琴韵",
                en_desc: "Blend rain, hearth, coastal tram, and piano live",
                keywords: "mixer soundscape tracks audio",
                icon: IconName::Settings2,
                action: Action::ToggleMixer,
            },
            PaletteItem {
                zh_title: "AI · 打开防剧透前情提要与人物图谱",
                en_title: "AI · Spoiler-Free Story Companion",
                zh_desc: "仅依据当前已读章节梳理故事脉络与关系星座图",
                en_desc: "Review story arcs and characters up to your current page",
                keywords: "ai companion recap characters map spoiler",
                icon: IconName::WandSparkles,
                action: Action::ToggleCompanion,
            },
            PaletteItem {
                zh_title: "听书 · 打开双轨合规语音听书台",
                en_title: "Audio · Open Read-Aloud Drawer",
                zh_desc: "支持本机离线系统语音与 OpenAI 兼容神经语音服务，自动压低背景声景",
                en_desc: "Offline system speech and OpenAI-compatible voice narration",
                keywords: "tts read aloud speech voice narration audio",
                icon: IconName::AudioLines,
                action: Action::ToggleTtsDrawer,
            },
            PaletteItem {
                zh_title: "同步 · 立即执行多端双向同步",
                en_title: "Sync · Run Bidirectional Sync",
                zh_desc: "支持零知识 AES-256-GCM 端到端加密与冲突无损合并",
                en_desc: "Zero-knowledge encrypted multi-device sync",
                keywords: "sync backup cloud webdav",
                icon: IconName::RefreshCw,
                action: Action::RunSyncNow,
            },
            PaletteItem {
                zh_title: "备份 · 导出完整备份包 (.glowbackup)",
                en_title: "Backup · Export Full Archive (.glowbackup)",
                zh_desc: "打包全部书库、划线、手账与主题（已设密钥时自动端到端加密）",
                en_desc: "Bundle library, highlights, journal, and themes safely",
                keywords: "backup export archive",
                icon: IconName::Download,
                action: Action::ExportFullBackup,
            },
            PaletteItem {
                zh_title: "诊断 · 重建记忆索引并优化本地数据库",
                en_title: "Diagnostics · Rebuild Search Index & Vacuum",
                zh_desc: "运行 SQLite 完整性校验、FTS5 重建、VACUUM 与冗余目录清理",
                en_desc: "Run SQLite integrity check, FTS5 rebuild, and cleanup",
                keywords: "diagnostics sqlite fts5 index repair vacuum",
                icon: IconName::ShieldCheck,
                action: Action::RepairDatabase,
            },
            PaletteItem {
                zh_title: "帮助 · 键盘快捷键速查表 (Ctrl+/ · F1)",
                en_title: "Help · Keyboard Shortcuts Cheat-Sheet",
                zh_desc: "查看全局导航、阅读翻页、全书检索与专注模式快捷键",
                en_desc: "Browse global navigation, reader, and focus shortcuts",
                keywords: "shortcuts keyboard help keybindings",
                icon: IconName::Command,
                action: Action::ToggleShortcuts,
            },
            PaletteItem {
                zh_title: "版本 · 手动检查新版本 (latest.json)",
                en_title: "Updates · Check for New Version",
                zh_desc: "静默拉取官方发布清单，无弹窗打扰、零隐私上报",
                en_desc: "Fetch the official release manifest quietly with zero tracking",
                keywords: "update version release check",
                icon: IconName::RefreshCw,
                action: Action::CheckForUpdates,
            },
            PaletteItem {
                zh_title: if self.breathing_started.is_some() {
                    "仪式 · 结束呼吸引导"
                } else {
                    "仪式 · 启动呼吸引导（1 分钟）"
                },
                en_title: if self.breathing_started.is_some() {
                    "Ritual · Stop Breathing Guide"
                } else {
                    "Ritual · Start Breathing Guide (1 min)"
                },
                zh_desc: "前往手账页，只帮你把呼吸放慢",
                en_desc: "In your Journal. It only helps you slow your breathing down",
                keywords: "breathing slow calm mood ritual",
                icon: IconName::Wind,
                action: Action::ToggleBreathing,
            },
            PaletteItem {
                zh_title: "仪式 · 设置静读光瓶时长（支持自定义分钟）",
                en_title: "Ritual · Custom Focus Reading Timer",
                zh_desc: "打开静读计时面板，自由设定 1 至 180 分钟",
                en_desc: "Set a 1 to 180 minute quiet reading session",
                keywords: "timer focus jar pomodoro reading ritual",
                icon: IconName::Timer,
                action: Action::ToggleTimerPicker,
            },
            PaletteItem {
                zh_title: "仪式 · 开启 25 分钟静读光瓶",
                en_title: "Ritual · Start 25-Min Focus Timer",
                zh_desc: "温和沙漏陪伴，结束时轻声风铃",
                en_desc: "Gentle countdown with soft bell chime on finish",
                keywords: "timer 25 focus reading",
                icon: IconName::Hourglass,
                action: Action::StartFocusTimer(25),
            },
            PaletteItem {
                zh_title: "阅读 · 切换夜间暖光滤镜",
                en_title: "Reader · Toggle Warm Paper Tint",
                zh_desc: "柔和过滤冷蓝光",
                en_desc: "Softly reduces harsh blue light",
                keywords: "warm filter blue light eye tint reader",
                icon: IconName::Sun,
                action: Action::ToggleWarmFilter,
            },
            PaletteItem {
                zh_title: "阅读 · 切换禅意专注模式",
                en_title: "Reader · Toggle Zen Focus Mode",
                zh_desc: "隐匿边栏与工具栏，沉浸书页",
                en_desc: "Hide sidebar and chrome for distraction-free reading",
                keywords: "zen focus fullscreen reader",
                icon: IconName::Focus,
                action: Action::Focus,
            },
            PaletteItem {
                zh_title: "交互 · 切换减少动效 / 静谧模式",
                en_title: "Motion · Toggle Reduced Motion",
                zh_desc: "全局减少动态开关",
                en_desc: "Disable transitions and ambient motion effects",
                keywords: "motion reduced calm accessibility",
                icon: IconName::Moon,
                action: Action::ToggleFlow,
            },
            PaletteItem {
                zh_title: "导航 · 前往我的书架",
                en_title: "Navigate · Library",
                zh_desc: "藏书、检索与今日重逢",
                en_desc: "View books, search highlights, and daily rediscovery",
                keywords: "shelf library books home",
                icon: IconName::LibraryBig,
                action: Action::Page(Page::Shelf),
            },
            PaletteItem {
                zh_title: "手账 · 打开呼吸室与此刻心情",
                en_title: "Journal · Open Breathing Room & Mood",
                zh_desc: "在手账页写下此刻心绪或进入呼吸引导",
                en_desc: "Capture a reflection or begin calm breathing in Journal",
                keywords: "mood journal breathing slow calm",
                icon: IconName::MessageCircleHeart,
                action: Action::OpenBreathingRoom,
            },
            PaletteItem {
                zh_title: "手账 · 阅读旅程",
                en_title: "Journal · Reading Journey",
                zh_desc: "回望读过的时间、读完的书与停下的句子",
                en_desc: "Look back at time read, finished books, and lines you stopped at",
                keywords: "journey look back review recap 回望 旅程",
                icon: IconName::BookOpen,
                action: Action::OpenJourney,
            },
            PaletteItem {
                zh_title: "导航 · 前往深夜电台（Glow FM）",
                en_title: "Navigate · Late-Night Radio",
                zh_desc: "暖光呼吸灯 · 复古刻度尺 · 温柔夜话与治愈电台",
                en_desc: "Warm breathing lamp, analog dial, and late-night audio",
                keywords: "radio fm music lamp night audio",
                icon: IconName::AudioLines,
                action: Action::Page(Page::Radio),
            },
            PaletteItem {
                zh_title: "电台 · 播放 / 暂停深夜电台",
                en_title: "Radio · Play / Pause Station",
                zh_desc: "支持切回阅读后台轻声伴听",
                en_desc: "Continue soft playback while reading",
                keywords: "radio play pause audio",
                icon: IconName::Moon,
                action: Action::RadioTogglePlay,
            },
            PaletteItem {
                zh_title: "电台 · 切换纯享呼吸灯模式",
                en_title: "Radio · Toggle Pure Glow Lamp",
                zh_desc: "隐去多余控件，只留床头呼吸暖光",
                en_desc: "Minimal bedside breathing lamp view",
                keywords: "radio pure glow lamp bedside",
                icon: IconName::Sun,
                action: Action::RadioTogglePureGlow,
            },
            PaletteItem {
                zh_title: "导航 · 前往私人微光手账",
                en_title: "Navigate · Personal Journal",
                zh_desc: "素纸随笔、书摘回响与完读纸签",
                en_desc: "Paper notes, book echoes, and closing slips",
                keywords: "journal diary notes spectrum",
                icon: IconName::NotebookPen,
                action: Action::Page(Page::Journal),
            },
            PaletteItem {
                zh_title: "导航 · 前往偏好设置（空间 / AI / 同步）",
                en_title: "Navigate · Preferences & Spaces",
                zh_desc: "阅读空间配色、AI、听书、同步与快捷键",
                en_desc: "Themes, AI companion, TTS, sync, and shortcuts",
                keywords: "settings preferences themes fonts",
                icon: IconName::Settings2,
                action: Action::OpenSettingsTab(SettingsTab::Spaces),
            },
            PaletteItem {
                zh_title: "手账 · 导出 Markdown 手账",
                en_title: "Journal · Export Markdown",
                zh_desc: "把本地日记导出为 .md 文件",
                en_desc: "Save your journal notes as a clean Markdown file",
                keywords: "export markdown journal notes",
                icon: IconName::Download,
                action: Action::ExportJournalMarkdown,
            },
            PaletteItem {
                zh_title: "手账 · 切换手账私密遮罩",
                en_title: "Journal · Toggle Privacy Lock",
                zh_desc: "一键隐藏或解锁私人手账正文内容",
                en_desc: "Conceal or reveal private journal entries quickly",
                keywords: "journal lock privacy veil",
                icon: IconName::Focus,
                action: Action::ToggleJournalLock,
            },
            PaletteItem {
                zh_title: "书房 · 打开微光公版馆",
                en_title: "Library · Open Public Classics",
                zh_desc: "内置精排公版经典与原创散文，离线一键直读",
                en_desc: "Built-in offline classics and essays ready to open",
                keywords: "catalog classics builtin books",
                icon: IconName::BookOpen,
                action: Action::ShelfTab(ShelfTab::Catalog),
            },
            PaletteItem {
                zh_title: "书房 · 连接 OPDS 1.2 书源",
                en_title: "Library · Connect OPDS 1.2 Feed",
                zh_desc: "接入 Calibre / Komga / 公版库开放书源",
                en_desc: "Connect Calibre, Komga, or public EPUB catalogs",
                keywords: "opds calibre library source",
                icon: IconName::Download,
                action: Action::ShelfTab(ShelfTab::Opds),
            },
            PaletteItem {
                zh_title: "书房 · 打开书海",
                en_title: "Library · Open Book Sea",
                zh_desc: "在已登记的官方书源里找书，看清来源与许可再收进书房",
                en_desc: "Search registered official sources, check provenance, then shelve",
                keywords: "online book sea search sources provenance",
                icon: IconName::Search,
                action: Action::ShelfTab(ShelfTab::Online),
            },
            PaletteItem {
                zh_title: "同步 · 切换未核验来源的在线书",
                en_title: "Sync · Toggle Unverified Online Sources",
                zh_desc: "开启后，来自第三方在线书源且未核验的书也会进入同步与备份",
                en_desc: "When on, books from unverified third-party online sources also join sync and backup",
                keywords: "sync backup unverified online source provenance toggle",
                // `Database` 不在图标资产里（渲染为空）；与偏好设置同名标签一致用同步图标。
                icon: IconName::RefreshCw,
                action: Action::ToggleSyncUnverifiedSources,
            },
            PaletteItem {
                zh_title: "光影 · 切换昼夜自然光影随动",
                en_title: "Display · Toggle Circadian Daylight",
                zh_desc: "依本地晨光/晴午/暮色/深夜自动调节暖光",
                en_desc: "Adapts paper warmth gently to time of day",
                keywords: "daylight circadian auto warm light",
                icon: IconName::Sun,
                action: Action::ToggleDaylightAuto,
            },
        ];
        if let Some(book_id) = self.active_book.clone() {
            entries.insert(
                0,
                PaletteItem {
                    zh_title: "仪式 · 打开当前书籍的完读仪式",
                    en_title: "Ritual · Open Completion Ceremony",
                    zh_desc: "生成完读纪念票根与完读私信",
                    en_desc: "Create completion ticket and reflection letter",
                    keywords: "completion finish ceremony ticket",
                    // `Bookmark` 不在图标资产里（渲染为空）；用资产里有的纸签图标。
                    icon: IconName::ScrollText,
                    action: Action::OpenCompletionModal(book_id),
                },
            );
            entries.insert(
                0,
                PaletteItem {
                    zh_title: "导航 · 回到当前阅读",
                    en_title: "Navigate · Resume Active Book",
                    zh_desc: "继续停下的书页",
                    en_desc: "Return directly to your current reading page",
                    keywords: "resume reader open active book",
                    icon: IconName::BookOpen,
                    action: Action::Page(Page::Reader),
                },
            );
        }
        // 命中分级（标题优先于描述）：标题完全匹配 > 标题前缀 > 标题包含 > 描述 / 关键词包含。
        // 同级保持声明顺序（`sort_by_key` 稳定），空查询不重排。
        let rank_of = |item: &PaletteItem| -> Option<u8> {
            if query.is_empty() {
                return Some(0);
            }
            let zh_title = item.zh_title.to_lowercase();
            let en_title = item.en_title.to_lowercase();
            if zh_title == query || en_title == query {
                return Some(1);
            }
            if zh_title.starts_with(&query) || en_title.starts_with(&query) {
                return Some(2);
            }
            if zh_title.contains(&query) || en_title.contains(&query) {
                return Some(3);
            }
            let in_desc_or_keywords = item.en_desc.to_lowercase().contains(&query)
                || item.zh_desc.to_lowercase().contains(&query)
                || item.keywords.contains(&query);
            in_desc_or_keywords.then_some(4)
        };
        let mut ranked: Vec<(u8, PaletteItem)> = entries
            .into_iter()
            .filter_map(|item| rank_of(&item).map(|rank| (rank, item)))
            .collect();
        ranked.sort_by_key(|(rank, _)| *rank);
        ranked
            .into_iter()
            .map(|(_, item)| {
                if en {
                    (item.en_title, item.en_desc, item.icon, item.action)
                } else {
                    (item.zh_title, item.zh_desc, item.icon, item.action)
                }
            })
            .collect()
    }
    pub(super) fn run_palette_command(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette_selected = 0;
        self.close_modal(window, cx);
        if matches!(action, Action::ToggleBreathing) && self.page != Page::Journal {
            self.act(Action::Page(Page::Journal), window, cx);
        } else if matches!(
            action,
            Action::ToggleCompanion | Action::ToggleTtsDrawer | Action::Focus
        ) && self.page != Page::Reader
        {
            self.act(Action::Page(Page::Reader), window, cx);
            if self.page != Page::Reader {
                return;
            }
        } else if matches!(action, Action::ShelfTab(_)) && self.page != Page::Shelf {
            // 先到书房，再展开找书并选中目标标签（含书海）。
            self.act(Action::Page(Page::Shelf), window, cx);
        }
        self.act(action, window, cx);
    }
    pub(super) fn defer_palette_command(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            if let Some(entity) = view.upgrade() {
                entity.update(cx, |this, cx| {
                    this.run_palette_command(action, window, cx);
                });
            }
        });
    }
    pub(super) fn defer_selected_palette_command(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let commands = self.filtered_palette_commands(cx);
        if commands.is_empty() {
            return;
        }
        let idx = self.palette_selected.min(commands.len() - 1);
        let action = commands[idx].3.clone();
        self.defer_palette_command(action, window, cx);
    }
    #[allow(dead_code)]
    pub(super) fn execute_selected_palette_command(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let commands = self.filtered_palette_commands(cx);
        if commands.is_empty() {
            return;
        }
        let idx = self.palette_selected.min(commands.len() - 1);
        let action = commands[idx].3.clone();
        self.run_palette_command(action, window, cx);
    }
    #[inline(never)]
    pub(super) fn focus_timer_modal(&self, snap: MotionSnapshot, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let dark = self.is_dark();
        let en = self.locale().is_english();
        let focus_status = self.focus_timer_progress();
        let chapter_end_active = self.sleep_chapter_end.is_some();
        let chapter_end_remaining = self.chapter_end_sleep_remaining_secs();
        let tts_active = self.tts_status.active;
        let vial_ratio = self.overall_reading_progress();
        let custom_raw = self.focus_timer_input.read(cx).value().trim().to_owned();
        let custom_mins = custom_raw
            .parse::<u32>()
            .ok()
            .filter(|m| (1..=180).contains(m));
        let active_preset = self.active_soundscape_preset();
        let mut preset_pills = h_flex().gap_2().flex_wrap();
        for &(mins, label_zh, label_en, hint_zh, hint_en) in &[
            (10u32, "10 分钟", "10 min", "小憩片刻", "Short pause"),
            (15, "15 分钟", "15 min", "睡前几页", "Bedtime pages"),
            (25, "25 分钟", "25 min", "标准静读", "Steady focus"),
            (45, "45 分钟", "45 min", "深度沉浸", "Deep session"),
            (60, "60 分钟", "60 min", "长卷慢读", "Long read"),
        ] {
            let label = if en { label_en } else { label_zh };
            let hint = if en { hint_en } else { hint_zh };
            let selected = custom_mins == Some(mins);
            preset_pills = preset_pills.child(
                v_flex()
                    .id(SharedString::from(format!("timer-preset-{mins}")))
                    .cursor_pointer()
                    .px_3()
                    .py_2()
                    .gap_0p5()
                    .rounded_xl()
                    .bg(if selected {
                        rgb(hex(&t.accent)).opacity(0.16)
                    } else {
                        rgb(hex(&t.background)).opacity(if dark { 0.62 } else { 0.72 })
                    })
                    .border_1()
                    .border_color(if selected {
                        Hsla::from(rgb(hex(&t.accent)).opacity(0.70))
                    } else {
                        self.border_subtle()
                    })
                    .hover(|s| {
                        s.bg(rgb(hex(&t.accent)).opacity(0.18))
                            .border_color(rgb(hex(&t.accent)).opacity(0.65))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::StartFocusTimer(mins), window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(TEXT_BODY))
                            .font_family(self.ui_font())
                            .text_color(if selected {
                                rgb(hex(&t.accent))
                            } else {
                                rgb(hex(&t.text))
                            })
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(hint),
                    ),
            );
        }
        let cta_label = if let Some(m) = custom_mins {
            if focus_status.is_some() {
                if en {
                    format!("Reset to {m} Min Focus")
                } else {
                    format!("重新设定为 {m} 分钟静读")
                }
            } else if en {
                format!("Start {m} Min Focus")
            } else {
                format!("开始 {m} 分钟静读")
            }
        } else {
            self.tr("开始自定义静读", "Start Custom Focus").to_owned()
        };
        div()
            .id("focus-timer-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CloseTimerPicker, window, cx);
            }))
            .child(
                v_flex()
                    .id("focus-timer-dialog")
                    .debug_selector(|| "focus-timer-dialog".into())
                    .occlude()
                    .w(px(500.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_5()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_start()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.accent)))
                                            .child(self.tr("静读计时", "Focus timer")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .child(self.tr(
                                                "为这一段阅读，留一点安静时间",
                                                "Set aside a quiet window for this chapter",
                                            )),
                                    ),
                            )
                            .child(self.button_with_icon(
                                self.tr("关闭", "Close"),
                                IconName::X,
                                Action::CloseTimerPicker,
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .items_center()
                            .justify_between()
                            .p_4()
                            .rounded_xl()
                            .bg(rgb(hex(&t.background)).opacity(if dark { 0.65 } else { 0.72 }))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                h_flex()
                                    .gap_3p5()
                                    .items_center()
                                    .child(prism::light_vial_canvas(snap, vial_ratio))
                                    .child(
                                        v_flex()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_HEADING))
                                                    .font_family(self.display_font())
                                                    .text_color(rgb(hex(&t.text)))
                                                    .child(if let Some(rem) = chapter_end_remaining {
                                                        if en {
                                                            format!(
                                                                "Stopping at chapter end · about {:02}:{:02} left",
                                                                rem / 60,
                                                                rem % 60
                                                            )
                                                        } else {
                                                            format!(
                                                                "读到本章末 · 约剩 {:02}:{:02}",
                                                                rem / 60,
                                                                rem % 60
                                                            )
                                                        }
                                                    } else if chapter_end_active {
                                                        self.tr(
                                                            "读到本章末 · 等待朗读",
                                                            "Chapter-end timer · waiting for playback",
                                                        )
                                                        .to_owned()
                                                    } else if let Some((_, rem)) = focus_status {
                                                        if en {
                                                            format!(
                                                                "Focusing · {:02}:{:02} left",
                                                                rem / 60,
                                                                rem % 60
                                                            )
                                                        } else {
                                                            format!(
                                                                "正在静读 · 剩余 {:02}:{:02}",
                                                                rem / 60,
                                                                rem % 60
                                                            )
                                                        }
                                                    } else if let Some(m) = custom_mins {
                                                        if en {
                                                            format!("Ready · {m} min session")
                                                        } else {
                                                            format!("准备静读 · {m} 分钟")
                                                        }
                                                    } else {
                                                        self.tr("输入 1 至 180 分钟", "Enter 1 to 180 min")
                                                            .to_owned()
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_SM))
                                                    .font_family(self.ui_font())
                                                    .text_color(rgb(hex(&t.muted)))
                                                    .child(self.tr(
                                                        "结束时以轻柔三音风铃提醒，并自动记录静读时长",
                                                        "Plays a soft three-note bell chime when the session ends",
                                                    )),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr("快捷时长（点击即刻开始）", "Quick Durations (click to start)")),
                            )
                            .child(preset_pills),
                    )
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "听书定时 · 读完当前章即停",
                                        "Listening timer · stop when this chapter ends",
                                    )),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .child(self.pill_button(
                                        self.tr("读到本章末", "End of Chapter"),
                                        Some(IconName::Moon),
                                        chapter_end_active,
                                        Action::ToggleChapterEndSleepTimer,
                                        cx,
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if tts_active {
                                                self.tr(
                                                    "读到本章末即渐弱停播；与静读计时互斥",
                                                    "Fades out and stops at the chapter end",
                                                )
                                            } else {
                                                self.tr(
                                                    "开始听书后可用",
                                                    "Available while listening",
                                                )
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(self.tr(
                                        "自定义时长（支持输入 1 至 180 分钟，按回车开始）",
                                        "Custom Duration (1 to 180 min, press Enter to start)",
                                    )),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(self.button("−5", Action::StepCustomTimer(-5), cx).outline())
                                    .child(self.button("−1", Action::StepCustomTimer(-1), cx).outline())
                                    .child(div().w(px(110.)).child(Input::new(&self.focus_timer_input)))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(self.tr("分钟", "min")),
                                    )
                                    .child(self.button("+1", Action::StepCustomTimer(1), cx).outline())
                                    .child(self.button("+5", Action::StepCustomTimer(5), cx).outline()),
                            ),
                    )
                    .when(self.audio.is_none(), |this| {
                        this.child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .child(self.pill_button(
                                    &if en {
                                        format!(
                                            "Play \"{}\" soundscape when timer starts",
                                            active_preset.label_for(true)
                                        )
                                    } else {
                                        format!(
                                            "开始静读时同步开启「{}」环境声",
                                            active_preset.label()
                                        )
                                    },
                                    Some(IconName::AudioLines),
                                    self.focus_timer_with_audio,
                                    Action::ToggleTimerWithAudio,
                                    cx,
                                )),
                        )
                    })
                    .when_some(self.modal_inline_error(), |this, err| this.child(err))
                    .child(
                        h_flex()
                            .gap_2p5()
                            .justify_end()
                            .items_center()
                            .when(focus_status.is_some() || chapter_end_active, |this| {
                                this.child(
                                    self.button_with_icon(
                                        self.tr("结束当前静读", "Stop Session"),
                                        IconName::X,
                                        Action::StopFocusTimer,
                                        cx,
                                    )
                                    .outline(),
                                )
                            })
                            .child(
                                self.button_with_icon(
                                    &cta_label,
                                    IconName::Hourglass,
                                    Action::StartCustomFocusTimer,
                                    cx,
                                )
                                .primary(),
                            ),
                    ),
            )
            .into_any_element()
    }
    #[inline(never)]
    pub(super) fn command_palette_modal(
        &self,
        snap: MotionSnapshot,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let commands = self.filtered_palette_commands(cx);
        let count = commands.len();
        let selected_idx = if count == 0 {
            0
        } else {
            self.palette_selected.min(count - 1)
        };
        let mut list = v_flex()
            .id("palette-list")
            .debug_selector(|| "palette-list".into())
            .track_scroll(&self.palette_scroll)
            .overflow_y_scroll()
            .max_h(px(360.))
            .gap_1();
        for (idx, (title, desc, icon, action)) in commands.into_iter().enumerate() {
            let is_selected = idx == selected_idx;
            let action_clone = action.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("cmd-{}", idx + 1)))
                    .debug_selector(move || format!("palette-cmd-{idx}"))
                    .cursor_pointer()
                    // 行不压缩：超出列表高度时纵向滚动，而不是把行高压到盖不住描述行
                    // （round4 视觉·命令面板）。高亮框就是整行，因此与内容等高。
                    .flex_shrink_0()
                    .min_h(px(36.))
                    .px_3()
                    .py_2()
                    .rounded_xl()
                    .bg(if is_selected {
                        rgb(hex(&t.accent)).opacity(0.16)
                    } else {
                        rgb(0x000000).opacity(0.0)
                    })
                    .border_1()
                    .border_color(if is_selected {
                        rgb(hex(&t.accent)).opacity(0.45)
                    } else {
                        rgb(0x000000).opacity(0.0)
                    })
                    .hover(|s| s.bg(rgb(hex(&t.accent)).opacity(0.18)))
                    // 指针**移动**才改选中（不是 hover / enter），点击才执行（cmdk 的 onPointerMove 约定）。
                    .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, _, cx| {
                        if this.palette_selected != idx {
                            this.palette_selected = idx;
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.defer_palette_command(action_clone.clone(), window, cx);
                    }))
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_3()
                                    .items_center()
                                    .child(
                                        Icon::new(icon)
                                            .size(px(15.))
                                            .text_color(rgb(hex(&t.accent))),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .text_size(px(TEXT_BODY))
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
                            .when(is_selected, |this| {
                                this.child(
                                    div()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded(px(5.))
                                        .bg(rgb(hex(&t.accent)).opacity(0.18))
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child("Enter"),
                                )
                            }),
                    ),
            );
        }
        if count == 0 {
            list = list.child(
                div()
                    .p_5()
                    .text_size(px(12.5))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(self.tr(
                        "没有匹配的快捷指令，试试搜“主题”、“声景”、“呼吸”或“静读”。",
                        "No matching commands. Try \"theme\", \"soundscape\", \"timer\", or \"focus\".",
                    )),
            );
        }
        // 列表底部留 8px：选中项滚到末项时底边不贴视口边（cmdk 的 `scroll-padding-block: 8px`）。
        list = list.child(div().flex_shrink_0().h(px(8.)));
        // 命令面板的遮罩降到约 30%（通用模态遮罩是 48% / 72%，在暖纸面上偏重）。
        let palette_scrim = Hsla {
            a: 0.30,
            ..self.modal_scrim()
        };
        div()
            .id("palette-overlay")
            .debug_selector(|| "palette-overlay".into())
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(px(64.))
            .pb_6()
            .px_6()
            .bg(palette_scrim)
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::ClosePalette, window, cx);
            }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let len = this.filtered_palette_commands(cx).len();
                if len == 0 {
                    return;
                }
                let current = this.palette_selected.min(len - 1);
                let target = match event.keystroke.key.as_str() {
                    "down" => (current + 1) % len,
                    "up" => {
                        if current == 0 {
                            len - 1
                        } else {
                            current - 1
                        }
                    }
                    _ => return,
                };
                this.palette_selected = target;
                this.scroll_palette_selection_into_view(target);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                v_flex()
                    .id("palette-dialog")
                    .occlude()
                    .relative()
                    .overflow_hidden()
                    .w(px(560.))
                    .max_w_full()
                    .max_h_full()
                    .p_4()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(prism::prism_beam_horizontal(snap, 2.0, 0.5, false)),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                // 键帽直接读 `bindings()` 里实际生效的绑定（Windows 是 Ctrl，macOS 是 ⌘）。
                                self.keycaps_row(binding_keycaps(&Palette, cx), None),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .child(Input::new(&self.palette_input).w_full()),
                            )
                            .child(
                                // 只留「×」，可访问名称走 aria 标签（不要「× 关闭」重复）。
                                Button::new("palette-close")
                                    .icon(IconName::X)
                                    .accessibility_label(self.tr("关闭", "Close").to_owned())
                                    .ghost()
                                    .font_family(self.ui_font())
                                    .text_size(px(TEXT_BODY))
                                    .debug_selector(|| "palette-close".into())
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::ClosePalette, window, cx)
                                    })),
                            ),
                    )
                    .child(list)
                    .child(
                        div()
                            .pt_1()
                            .border_t_1()
                            .border_color(self.border_subtle())
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr(
                                "↑ ↓ 选择 · Home / End 首末 · PgUp / PgDn 跳 5 项 · Enter 执行 · Esc 或点击空白处关闭",
                                "↑ ↓ Select · Home / End · PgUp / PgDn jump 5 · Enter Run · Esc or click outside",
                            )),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn render_completion_ritual_panel(
        &self,
        book_id: &str,
        inline: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();
        let book = self.store.state.books.iter().find(|b| b.id == book_id);
        let title = book
            .map(|b| b.title.as_str())
            .unwrap_or_else(|| self.tr("微光藏书", "Glow Book"));
        let author = book
            .map(|b| b.author.as_str())
            .unwrap_or_else(|| self.tr("佚名", "Unknown"));
        let locked = self.store.state.journal_locked;
        if locked {
            return v_flex()
                .id("completion-ceremony-locked-card")
                .debug_selector(|| "completion-ceremony-locked-card".into())
                .w_full()
                .gap(px(12.))
                .p(if inline { px(16.) } else { px(24.) })
                .rounded_lg()
                .bg(rgb(hex(&t.paper)))
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_family(self.ui_font())
                                .text_color(rgb(hex(&t.text)))
                                .child(self.tr(
                                    "手账私密锁已开启，请先解锁手账后再查看、更新或导出完读纸签。",
                                    "Journal Privacy Lock is active. Unlock your journal to view, update, or export closing slips.",
                                )),
                        )
                        .child(self.button_with_icon_id(
                            "completion-close-btn",
                            self.tr("收起", "Close"),
                            IconName::X,
                            Action::CloseCompletionModal,
                            cx,
                        )),
                )
                .into_any_element();
        }
        let already_archived = book.and_then(|b| b.completion_ticket_no).is_some()
            || self.store.find_ticket_for_book(book_id).is_some();
        let highlights: Vec<(String, String)> = book
            .map(|b| {
                b.highlights
                    .iter()
                    .rev()
                    .map(|h| (h.id.clone(), h.text.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let has_highlights = !highlights.is_empty();
        let ui = self.completion_ui_state(book_id);
        let chosen_quote = self.resolve_completion_quote(book_id, cx);
        let date = self.resolve_completion_date(book_id);
        let book_id_owned = book_id.to_owned();

        let quote_picker_section: AnyElement = if has_highlights && !ui.custom_mode {
            let mut list = v_flex()
                .id("completion-highlight-list")
                .max_h(if inline { px(116.) } else { px(148.) })
                .overflow_y_scroll()
                .gap_1p5();
            for (idx, (hl_id, hl_text)) in highlights.iter().enumerate() {
                let selected = ui.selected_highlight_id.as_deref() == Some(hl_id.as_str())
                    || (ui.selected_highlight_id.is_none() && idx == 0);
                let bid = book_id_owned.clone();
                let hid = hl_id.clone();
                let preview: String = hl_text.trim().chars().take(120).collect();
                list = list.child(
                    div()
                        .id(SharedString::from(format!("completion-pick-hl-{idx}")))
                        .debug_selector(move || format!("completion-pick-hl-{idx}"))
                        .cursor_pointer()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(if selected {
                            rgb(hex(&t.accent)).opacity(if is_dark { 0.18 } else { 0.10 })
                        } else {
                            rgb(hex(&t.background)).opacity(if is_dark { 0.45 } else { 0.56 })
                        })
                        .border_1()
                        .border_color(if selected {
                            Hsla::from(rgb(hex(&t.accent)).opacity(0.65))
                        } else {
                            self.border_subtle()
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut next = this.completion_ui_state(&bid);
                            next.selected_highlight_id = Some(hid.clone());
                            next.custom_mode = false;
                            this.set_completion_ui_state(next);
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_start()
                                .child(
                                    div()
                                        .flex_1()
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.editorial_font())
                                        .line_height(relative(1.55))
                                        .text_color(rgb(hex(&t.text)))
                                        .child(if en {
                                            format!("“{preview}”")
                                        } else {
                                            format!("「{preview}」")
                                        }),
                                )
                                .when(selected, |el| {
                                    el.child(
                                        Icon::new(IconName::Check)
                                            .size(px(14.))
                                            .text_color(rgb(hex(&t.accent))),
                                    )
                                }),
                        ),
                );
            }
            let bid_toggle = book_id_owned.clone();
            let toggle_id = SharedString::from("completion-toggle-custom");
            #[cfg(all(test, feature = "ui-test"))]
            self.record_rendered_button_id(toggle_id.as_ref());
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
                                .text_color(rgb(hex(&t.muted)))
                                .child(self.tr(
                                    "从本书划线中点选一句留作纸签",
                                    "Pick a highlight from this book",
                                )),
                        )
                        .child(
                            Button::new(toggle_id)
                                .ghost()
                                .icon(IconName::PenLine)
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .label(self.tr("手写一句告别", "Write your own line"))
                                .debug_selector(|| "completion-toggle-custom".into())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let mut next = this.completion_ui_state(&bid_toggle);
                                    next.custom_mode = true;
                                    this.set_completion_ui_state(next);
                                    cx.notify();
                                })),
                        ),
                )
                .child(list)
                .into_any_element()
        } else {
            let bid_toggle = book_id_owned.clone();
            let mut box_el = v_flex().gap_2().child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(if has_highlights {
                                self.tr(
                                    "手写一句完读寄语（将印在纪念票根上）",
                                    "Write a closing line for your commemorative ticket",
                                )
                            } else {
                                self.tr(
                                    "本书还没有划线，手写一句完读寄语留作纪念吧",
                                    "No highlights yet — write a closing line to keep with this book",
                                )
                            }),
                    )
                    .when(has_highlights, |el| {
                        let toggle_id = SharedString::from("completion-toggle-custom");
                        #[cfg(all(test, feature = "ui-test"))]
                        self.record_rendered_button_id(toggle_id.as_ref());
                        el.child(
                            Button::new(toggle_id)
                                .ghost()
                                .icon(IconName::Feather)
                                .font_family(self.ui_font())
                                .text_size(px(TEXT_SM))
                                .label(self.tr("从划线中点选", "Pick a highlight"))
                                .debug_selector(|| "completion-toggle-custom".into())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let mut next = this.completion_ui_state(&bid_toggle);
                                    next.custom_mode = false;
                                    this.set_completion_ui_state(next);
                                    cx.notify();
                                })),
                        )
                    }),
            );
            box_el = box_el.child(
                Textarea::new(&self.highlight_note_input)
                    .aria_label(self.tr("完读寄语", "Closing line"))
                    .w_full(),
            );
            box_el.into_any_element()
        };

        v_flex()
            .id("completion-ceremony-card")
            .debug_selector(|| "completion-ceremony-card".into())
            .w_full()
            .gap(if inline { px(10.) } else { px(14.) })
            .p(if inline { px(16.) } else { px(24.) })
            .rounded_lg()
            .bg(rgb(hex(&t.paper)))
            .border_1()
            .border_color(self.border_subtle())
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .gap_3()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&t.accent)))
                                    .child(
                                        self.tr("合上书，留一句话", "Close the book, leave a line"),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2p5()
                                    .items_baseline()
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.editorial_font())
                                            .text_color(rgb(hex(&t.text)))
                                            .child(if en {
                                                title.to_owned()
                                            } else {
                                                format!("《{title}》")
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&t.muted)))
                                            .child(if en {
                                                format!("{author} · Finished {date}")
                                            } else {
                                                format!("{author} · 完读于 {date}")
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .when(already_archived, |el| {
                                el.child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded(px(6.))
                                        .bg(rgb(hex(&t.accent)).opacity(0.14))
                                        .text_size(px(TEXT_SM))
                                        .font_family(self.ui_font())
                                        .text_color(rgb(hex(&t.accent)))
                                        .child(self.tr("已收进手账", "Archived")),
                                )
                            })
                            .child(self.button_with_icon_id(
                                "completion-close-btn",
                                self.tr("收起", "Close"),
                                IconName::X,
                                Action::CloseCompletionModal,
                                cx,
                            )),
                    ),
            )
            .child(quote_picker_section)
            .child(
                v_flex()
                    .p_3p5()
                    .gap_1p5()
                    .rounded_lg()
                    .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.45 } else { 0.56 }))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(self.tr("完读信", "Closing Letter")),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .line_height(relative(1.68))
                            .text_color(rgb(hex(&t.text)).opacity(0.92))
                            .child(self.completion_draft_letter.clone()),
                    ),
            )
            .when(locked, |el| {
                el.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "手账私密锁已开启，请先解锁手账后再珍藏完读纸签。",
                            "Journal Privacy Lock is active. Unlock Journal before archiving.",
                        )),
                )
            })
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        self.button_with_icon_id(
                            "completion-archive-btn",
                            if already_archived {
                                self.tr("更新手账中的完读纸签", "Update Archived Slip")
                            } else {
                                self.tr("珍藏至手账", "Archive to Journal")
                            },
                            IconName::Bookmark,
                            Action::ConfirmCompleteBook,
                            cx,
                        )
                        .primary()
                        .debug_selector(|| "completion-archive-btn".into())
                        .disabled(chosen_quote.is_none() || locked),
                    )
                    .child(
                        self.button_with_icon_id(
                            "completion-save-png-btn",
                            self.tr("保存纪念票根 PNG", "Save Ticket PNG"),
                            IconName::ImageDown,
                            Action::SaveCompletionTicketPng,
                            cx,
                        )
                        .debug_selector(|| "completion-save-png-btn".into())
                        .disabled(chosen_quote.is_none() || locked),
                    )
                    .child(
                        self.button_with_icon_id(
                            "completion-ai-polish-btn",
                            if self.completion_letter_rx.is_some() {
                                self.tr("正在润色完读信…", "Polishing Letter…")
                            } else {
                                self.tr("AI 润色完读信", "Polish with AI")
                            },
                            IconName::WandSparkles,
                            Action::GenerateAiCompletionLetter,
                            cx,
                        )
                        .debug_selector(|| "completion-ai-polish-btn".into())
                        .disabled(self.completion_letter_rx.is_some() || locked),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn completion_ceremony_modal(
        &self,
        book_id: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        div()
            .id("completion-ceremony-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CloseCompletionModal, window, cx);
            }))
            .child(
                div()
                    .id("completion-modal-scroll")
                    .w(px(600.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(self.render_completion_ritual_panel(book_id, false, cx)),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn theme_preview_modal(
        &self,
        preview: &glow_core::theme::ThemePackagePreview,
        cx: &Context<Self>,
    ) -> AnyElement {
        let active = self.theme();
        let pt = &preview.theme;
        let size_kb = preview.archive_bytes.div_ceil(1024);
        let contrast_grade = if preview.text_contrast >= 7.0 {
            self.tr("WCAG AAA 对比度", "WCAG AAA Contrast")
        } else {
            self.tr("WCAG AA 达标", "WCAG AA Compliant")
        };

        let mut asset_badges = h_flex().gap_1p5().flex_wrap().items_center();
        if preview.has_image {
            asset_badges = asset_badges.child(
                div()
                    .px_2p5()
                    .py_0p5()
                    .rounded_full()
                    .bg(rgb(hex(&active.accent)).opacity(0.14))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&active.accent)))
                    .child(self.tr("含背景图片", "Includes Backdrop")),
            );
        }
        if preview.has_font {
            asset_badges = asset_badges.child(
                div()
                    .px_2p5()
                    .py_0p5()
                    .rounded_full()
                    .bg(rgb(hex(&active.accent)).opacity(0.14))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&active.accent)))
                    .child(self.tr("含定制字体", "Includes Custom Font")),
            );
        }
        if preview.has_audio {
            asset_badges = asset_badges.child(
                div()
                    .px_2p5()
                    .py_0p5()
                    .rounded_full()
                    .bg(rgb(hex(&active.accent)).opacity(0.14))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&active.accent)))
                    .child(self.tr("含环境音素材", "Includes Soundscape")),
            );
        }
        if !preview.has_image && !preview.has_font && !preview.has_audio {
            asset_badges = asset_badges.child(
                div()
                    .px_2p5()
                    .py_0p5()
                    .rounded_full()
                    .bg(rgb(hex(&active.background)).opacity(0.75))
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&active.muted)))
                    .child(self.tr("纯配色与排版主题包", "Palette & Typography Only")),
            );
        }

        let mut swatch_row = h_flex().gap_2().flex_wrap().items_center();
        for (label_zh, label_en, value) in [
            ("底色", "BG", &pt.background),
            ("纸面", "Paper", &pt.paper),
            ("正文", "Ink", &pt.text),
            ("次要", "Muted", &pt.muted),
            ("强调", "Accent", &pt.accent),
        ] {
            let label = self.tr(label_zh, label_en);
            swatch_row = swatch_row.child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .px_2()
                    .py_1()
                    .rounded_lg()
                    .bg(rgb(hex(&active.background)).opacity(0.66))
                    .border_1()
                    .border_color(self.border_subtle())
                    .child(
                        div()
                            .size(px(11.))
                            .rounded_full()
                            .bg(rgb(hex(value)))
                            .border_1()
                            .border_color(self.border_strong()),
                    )
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&active.muted)))
                            .child(format!("{label} {value}")),
                    ),
            );
        }

        div()
            .id("theme-preview-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CancelImportThemePackage, window, cx);
            }))
            .child(
                v_flex()
                    .id("theme-preview-dialog")
                    .debug_selector(|| "theme-preview-dialog".into())
                    .occlude()
                    .w(px(560.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_6()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&active.paper)).opacity(0.98))
                    .border_1()
                    .border_color(rgb(hex(&active.accent)).opacity(0.45))
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(TEXT_HEADING))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .font_family(self.display_font())
                                    .text_color(rgb(hex(&active.text)))
                                    .child(self.tr("主题包导入预检", "Theme package preview")),
                            )
                            .child(self.button_with_icon(
                                self.tr("取消", "Cancel"),
                                IconName::X,
                                Action::CancelImportThemePackage,
                                cx,
                            )),
                    )
                    // Miniature live reading room mockup styled in the incoming theme's exact colors
                    .child(
                        v_flex()
                            .p_4()
                            .gap_3()
                            .rounded_2xl()
                            .bg(rgb(hex(&pt.background)))
                            .border_1()
                            .border_color(rgb(hex(&pt.text)).opacity(0.16))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&pt.muted)))
                                            .child(if self.locale().is_english() {
                                                format!("Preview Space · {}", pt.name)
                                            } else {
                                                format!("预览空间 · {}", pt.name)
                                            }),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(rgb(hex(&pt.accent)))
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&pt.paper)))
                                            .child(if self.locale().is_english() {
                                                format!("Size {:.0}px", pt.font_size)
                                            } else {
                                                format!("字号 {:.0}px", pt.font_size)
                                            }),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .p_4()
                                    .gap_2()
                                    .rounded_xl()
                                    .bg(rgb(hex(&pt.paper)))
                                    .border_1()
                                    .border_color(rgb(hex(&pt.text)).opacity(0.10))
                                    .child(div().w(px(36.)).h(px(2.5)).rounded_full().bg(rgb(hex(&pt.accent))))
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_family(self.display_font())
                                            .line_height(relative(1.65))
                                            .text_color(rgb(hex(&pt.text)))
                                            .child(self.tr(
                                                "山风吹过微黄纸页，把白日的喧嚣轻轻搁在窗外。",
                                                "Evening breeze across warm paper, leaving the noise of the day outside.",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&pt.muted)))
                                            .child(if self.locale().is_english() {
                                                format!(
                                                    "Font: {}  ·  Line {:.1}  ·  Width {}px",
                                                    pt.font.split(',').next().unwrap_or("Serif").trim(),
                                                    pt.line_height,
                                                    pt.width
                                                )
                                            } else {
                                                format!(
                                                    "字体：{}  ·  行距 {:.1}  ·  正文宽 {}px",
                                                    pt.font.split(',').next().unwrap_or("衬线体").trim(),
                                                    pt.line_height,
                                                    pt.width
                                                )
                                            }),
                                    ),
                            ),
                    )
                    .child(swatch_row)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .p_3()
                            .rounded_xl()
                            .bg(rgb(hex(&active.background)).opacity(0.55))
                            .border_1()
                            .border_color(self.border_subtle())
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        Icon::new(IconName::ShieldCheck)
                                            .size(px(14.))
                                            .text_color(rgb(hex(&active.accent))),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(TEXT_SM))
                                            .font_family(self.ui_font())
                                            .text_color(rgb(hex(&active.text)))
                                            .child(if self.locale().is_english() {
                                                format!(
                                                    "Text contrast {:.1}:1 ({contrast_grade}) · Accent {:.1}:1",
                                                    preview.text_contrast, preview.accent_contrast
                                                )
                                            } else {
                                                format!(
                                                    "正文对比度 {:.1}:1（{contrast_grade}） · 强调对比度 {:.1}:1",
                                                    preview.text_contrast, preview.accent_contrast
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .text_color(rgb(hex(&active.muted)))
                                    .child(if self.locale().is_english() {
                                        format!("Package ~{size_kb} KB")
                                    } else {
                                        format!("包体约 {size_kb} KB")
                                    }),
                            ),
                    )
                    .child(asset_badges)
                    .child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&active.muted)))
                            .child(self.tr(
                                "已通过安全清单与对比度校验，导入后将保存至「我的私藏主题」，不会影响你的藏书和日记。",
                                "Passed manifest safety & contrast checks. Importing adds it to Personal Themes without altering your books or journal.",
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_2p5()
                            .items_center()
                            .child(
                                self.button_with_icon(
                                    self.tr("确认导入并启用", "Import & Apply"),
                                    IconName::Check,
                                    Action::ConfirmImportThemePackage,
                                    cx,
                                )
                                .primary(),
                            )
                            .child(self.button(
                                self.tr("暂不导入", "Cancel"),
                                Action::CancelImportThemePackage,
                                cx,
                            )),
                    ),
            )
            .into_any_element()
    }

    #[inline(never)]
    pub(super) fn shortcuts_modal(&self, snap: MotionSnapshot, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let is_dark = self.is_dark();
        let en = self.locale().is_english();

        /// 速查表一行：键帽组（来自 `bindings()` 里实际生效的绑定）+ 可选面板路径 + 动作说明。
        struct ShortcutRow {
            keys: Vec<Vec<String>>,
            path: Option<String>,
            desc: String,
        }

        let row = |keys: Vec<Vec<String>>, path: Option<String>, desc: String| ShortcutRow {
            keys,
            path,
            desc,
        };

        let render_group = |title: String, items: Vec<ShortcutRow>| {
            let mut card = v_flex()
                .flex_1()
                .min_w(px(240.))
                .p_3p5()
                .gap_2()
                .rounded_xl()
                .bg(rgb(hex(&t.background)).opacity(if is_dark { 0.62 } else { 0.72 }))
                .border_1()
                .border_color(self.border_subtle())
                .child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.display_font())
                        .text_color(rgb(hex(&t.accent)))
                        .child(title),
                );
            for item in items {
                card = card.child(
                    h_flex()
                        .w_full()
                        .min_w_0()
                        .justify_between()
                        .items_start()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(TEXT_SM))
                                .font_family(self.ui_font())
                                .line_height(relative(1.4))
                                .text_color(rgb(hex(&t.text)))
                                .child(item.desc),
                        )
                        .child(self.keycaps_row(item.keys, item.path)),
                );
            }
            card
        };

        let palette_keys = binding_keycaps(&Palette, cx);
        let palette_path = |target: &str| Some(format!("→ {target}"));

        let nav_group = render_group(
            self.tr("全局与命令面板", "Global & Command Palette").into(),
            vec![
                row(
                    palette_keys.clone(),
                    None,
                    self.tr("打开 / 关闭命令面板", "Toggle Command Palette")
                        .into(),
                ),
                row(
                    binding_keycaps(&Shortcuts, cx),
                    None,
                    self.tr("打开快捷键速查表", "Open Shortcuts Cheat-Sheet")
                        .into(),
                ),
                row(
                    binding_keycaps(&Import, cx),
                    None,
                    self.tr("快速导入本地书籍", "Import Local Books").into(),
                ),
                row(
                    binding_keycaps(&Escape, cx),
                    None,
                    self.tr(
                        "关闭当前弹窗 / 抽屉 / 专注模式",
                        "Close Modal / Drawer / Focus",
                    )
                    .into(),
                ),
            ],
        );

        let reader_group = render_group(
            self.tr("沉浸阅读与检索", "Immersive Reading & Search")
                .into(),
            vec![
                row(
                    binding_keycaps(&Search, cx),
                    None,
                    self.tr("全书关键词检索", "Search Inside Book").into(),
                ),
                row(
                    binding_keycaps(&Previous, cx),
                    None,
                    self.tr("上一页", "Previous Page").into(),
                ),
                row(
                    binding_keycaps(&Next, cx),
                    None,
                    self.tr("下一页", "Next Page").into(),
                ),
                row(
                    vec![vec![self.tr("拖入文件", "Drag & Drop").into()]],
                    None,
                    self.tr(
                        "导入 EPUB / TXT / PDF / DOCX / MD",
                        "Import EPUB / TXT / PDF / DOCX / MD",
                    )
                    .into(),
                ),
            ],
        );

        let sound_group = render_group(
            self.tr("声景、听书与手账", "Soundscapes, TTS & Journal")
                .into(),
            vec![
                row(
                    palette_keys.clone(),
                    palette_path(self.tr("声景", "Soundscape")),
                    self.tr("一键开启/切换 6 轨自然声景", "Toggle 6-Track Soundscapes")
                        .into(),
                ),
                row(
                    palette_keys.clone(),
                    palette_path(self.tr("听书", "Audio")),
                    self.tr("开启或暂停双轨伴听", "Play / Pause Dual-Track TTS")
                        .into(),
                ),
                row(
                    palette_keys.clone(),
                    palette_path(self.tr("备份", "Backup")),
                    self.tr(
                        "导出加密完整备份 (.glowbackup)",
                        "Export Encrypted Backup (.glowbackup)",
                    )
                    .into(),
                ),
                row(
                    palette_keys,
                    palette_path(self.tr("呼吸", "Breathing")),
                    self.tr(
                        "启动呼吸引导或静读光瓶",
                        "Start the Breathing Guide or Focus Jar",
                    )
                    .into(),
                ),
            ],
        );

        div()
            .id("shortcuts-backdrop")
            .debug_selector(|| "shortcuts-backdrop".into())
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CloseShortcuts, window, cx);
            }))
            .child(
                v_flex()
                    .id("shortcuts-dialog")
                    .debug_selector(|| "shortcuts-dialog".into())
                    .occlude()
                    .relative()
                    .w(px(660.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_5()
                    .gap_4()
                    .rounded_2xl()
                    .bg(rgb(hex(&t.paper)).opacity(0.98))
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .child(prism::prism_beam_horizontal(snap, 2.0, 0.5, false)),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_size(px(TEXT_HEADING))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .font_family(self.display_font())
                                            .child(self.tr(
                                                "微光键盘快捷键",
                                                "Glow Reading Keyboard Shortcuts",
                                            )),
                                    ),
                            )
                            .child(self.button_with_icon(
                                self.tr("关闭", "Close"),
                                IconName::X,
                                Action::CloseShortcuts,
                                cx,
                            )),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .flex_wrap()
                            .items_stretch()
                            .child(nav_group)
                            .child(reader_group),
                    )
                    .child(sound_group)
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .justify_between()
                            .items_center()
                            .gap_3()
                            .flex_wrap()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(260.))
                                    .text_size(px(TEXT_SM))
                                    .font_family(self.ui_font())
                                    .line_height(relative(1.45))
                                    .text_color(rgb(hex(&t.muted)))
                                    .child(if en {
                                        format!(
                                            "Glow Reading v{} · Tip: press Esc anytime to return to quiet reading.",
                                            env!("CARGO_PKG_VERSION")
                                        )
                                    } else {
                                        format!(
                                            "微光阅读 v{} · 提示：随时按 Esc 退回安静阅读界面。",
                                            env!("CARGO_PKG_VERSION")
                                        )
                                    }),
                            )
                            .child(
                                self.button_with_icon(
                                    self.tr("打开命令面板", "Open Command Palette"),
                                    IconName::Command,
                                    Action::TogglePalette,
                                    cx,
                                )
                                .outline(),
                            ),
                    ),
            )
            .into_any_element()
    }

    /// Clean book action context menu modal (triggered via card `···` button or right-click).
    pub(super) fn book_action_menu_modal(&self, book_id: &str, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let Some(book) = self.store.state.books.iter().find(|b| b.id == book_id) else {
            return div().into_any_element();
        };
        let status = book.effective_status();
        let status_label = i18n::book_status(self.locale(), status);
        let id = book.id.clone();

        let menu_row = |key: &'static str,
                        label: String,
                        icon: IconName,
                        danger: bool,
                        action: Action,
                        cx: &Context<Self>| {
            let fg = if danger {
                rgb(self.danger_hex())
            } else {
                rgb(hex(&t.text))
            };
            let icon_color = if danger { fg } else { rgb(hex(&t.accent)) };
            div()
                .id(SharedString::from(format!("book-menu-{key}")))
                .debug_selector(move || key.to_owned())
                .cursor_pointer()
                .w_full()
                .px_3()
                .py_2p5()
                .rounded_xl()
                .hover(|s| {
                    s.bg(if danger {
                        rgb(self.danger_hex())
                            .opacity(if self.is_dark() { 0.22 } else { 0.10 })
                            .into()
                    } else {
                        self.hover_surface()
                    })
                })
                .active(|s| s.bg(self.active_surface()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.active_modal = None;
                    this.act(action.clone(), window, cx);
                }))
                .child(
                    h_flex()
                        .gap_2p5()
                        .items_center()
                        .child(Icon::new(icon).size(px(15.)).text_color(icon_color))
                        .child(
                            div()
                                .text_size(px(TEXT_BODY))
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(self.ui_font())
                                .text_color(fg)
                                .child(label),
                        ),
                )
        };

        div()
            .id("book-menu-backdrop")
            .debug_selector(|| "book-menu-backdrop".into())
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::CloseBookMenu, window, cx);
            }))
            .child(
                v_flex()
                    .id("book-menu-dialog")
                    .debug_selector(|| "book-menu-dialog".into())
                    .occlude()
                    .w(px(332.))
                    .max_w_full()
                    .max_h_full()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_1()
                    .rounded_2xl()
                    .bg(self.card_surface())
                    .border_1()
                    .border_color(self.border_strong())
                    .shadow_lg()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_down(MouseButton::Right, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_down(MouseButton::Middle, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        h_flex()
                            .pb_3()
                            .mb_1()
                            .border_b_1()
                            .border_color(self.border_subtle())
                            .justify_between()
                            .items_start()
                            .gap_2()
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
                                            .child(book.author.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("book-menu-close")
                                    .cursor_pointer()
                                    .p_1()
                                    .rounded_lg()
                                    .hover(|s| s.bg(self.hover_surface()))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.act(Action::CloseBookMenu, window, cx);
                                    }))
                                    .child(
                                        Icon::new(IconName::X)
                                            .size(px(15.))
                                            .text_color(rgb(hex(&t.muted))),
                                    ),
                            ),
                    )
                    .child(menu_row(
                        "open",
                        if book.location.is_some() {
                            self.tr("继续阅读", "Continue Reading").to_owned()
                        } else {
                            self.tr("打开这本书", "Open Book").to_owned()
                        },
                        IconName::BookOpen,
                        false,
                        Action::Open(id.clone()),
                        cx,
                    ))
                    .child(menu_row(
                        "status",
                        if self.locale().is_english() {
                            format!("Cycle Status ({status_label})")
                        } else {
                            format!("切换阅读状态（{status_label}）")
                        },
                        IconName::RefreshCw,
                        false,
                        Action::CycleBookStatus(id.clone()),
                        cx,
                    ))
                    .child(menu_row(
                        "edit",
                        self.tr("编辑书目与标签", "Edit Title, Author & Tags")
                            .to_owned(),
                        IconName::PenLine,
                        false,
                        Action::EditBookMeta(id.clone()),
                        cx,
                    ))
                    .child(menu_row(
                        "cover",
                        self.tr("更换自定义封面", "Replace Cover Image").to_owned(),
                        IconName::Image,
                        false,
                        Action::ReplaceBookCover(id.clone()),
                        cx,
                    ))
                    .child(menu_row(
                        "finish",
                        self.tr("完读仪式与纪念票根", "Completion Ceremony")
                            .to_owned(),
                        IconName::Bookmark,
                        false,
                        Action::OpenCompletionModal(id.clone()),
                        cx,
                    ))
                    .child(menu_row(
                        "export",
                        self.tr("导出单书 Markdown", "Export Book Markdown")
                            .to_owned(),
                        IconName::Download,
                        false,
                        Action::ExportBookMarkdown(id.clone()),
                        cx,
                    ))
                    .child(div().my_1p5().h(px(1.)).bg(self.border_subtle()))
                    .child(menu_row(
                        "remove",
                        self.tr("移出书架", "Remove from Library").to_owned(),
                        IconName::X,
                        true,
                        Action::Remove(id),
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// 来源笺里的披露文案（渲染与 ui-test 共用）：只出现名称，不出现域名 / 路径 / 外链。
    pub(super) fn online_disclosure_texts(&self) -> (&'static str, &'static str) {
        (
            self.tr("Z-Library：不提供接入", "Z-Library: not offered"),
            self.tr(
                "核查记录（2026-12-18）：该站及其镜像不提供可程序化使用的官方接口，且分发内容存在版权风险；本应用不抓取、不镜像、不提供任何入口。",
                "Review note (2026-12-18): that site and its mirrors offer no official programmatic interface and distribute material with copyright risk; this app does not scrape, mirror, or link to it.",
            ),
        )
    }

    /// 来源笺（modal）：当前来源与切换 + 完整替代源列表 + 快照 provenance + 可复制 OPDS 纯文本
    /// + Z-Library 不可聚焦纯文本披露（无域名、无外链、无 details/summary、无可聚焦入口）。
    pub(super) fn online_source_sheet(&self, cx: &Context<Self>) -> AnyElement {
        let t = self.theme();
        let sources = self.online_sources();
        let mut panel = v_flex()
            .id("online-source-sheet")
            .debug_selector(|| "online-source-sheet".into())
            .key_context(ONLINE_LAYER_CONTEXT)
            .on_action(cx.listener(|this, _: &OnlineLayerTab, window, cx| {
                this.cycle_online_layer_focus(true, window, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &OnlineLayerTabPrev, window, cx| {
                this.cycle_online_layer_focus(false, window, cx);
                cx.stop_propagation();
            }))
            .role(Role::Dialog)
            .aria_label(self.tr("书源与许可", "Sources & licenses").to_owned())
            .a11y_synthetic_children(|builder| {
                builder.parent_node().set_modal();
            })
            .occlude()
            .w(px(560.))
            .max_w_full()
            .max_h_full()
            .p_5()
            .gap_3()
            .rounded(px(8.))
            .bg(rgb(hex(&t.paper)).opacity(0.98))
            .border_1()
            .border_color(self.border_strong())
            .overflow_y_scroll()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                h_flex()
                    .w_full()
                    .gap_3()
                    .items_start()
                    .justify_between()
                    .child(
                        div()
                            .id("online-sheet-title")
                            .role(Role::Heading)
                            .aria_level(2)
                            .aria_label(self.tr("书源与许可", "Sources & licenses").to_owned())
                            .track_focus(&self.online_focus.sheet_title)
                            .flex_1()
                            .min_w_0()
                            .text_size(px(TEXT_HEADING))
                            .font_weight(FontWeight::SEMIBOLD)
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.text)))
                            .child(self.tr("书源与许可", "Sources & licenses")),
                    )
                    .child(self.online_button(
                        "online-sheet-close",
                        self.tr("关闭", "Close"),
                        Some(IconName::X),
                        false,
                        Some(&self.online_focus.sheet_close),
                        Action::OnlineCloseSourceSheet,
                        cx,
                    )),
            );

        // ① 当前来源与切换（再次选中同一书源 = 恢复全部已登记书源）。
        panel = panel.child(
            div()
                .id("online-sheet-current")
                .text_size(px(TEXT_SM))
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(format!(
                    "{} {}",
                    self.tr("当前检索范围：", "Current scope:"),
                    match self
                        .online_source_id
                        .as_ref()
                        .and_then(|id| { sources.iter().find(|source| &source.id == id) })
                    {
                        Some(source) => source.source_name.clone(),
                        None => self
                            .tr("全部已登记书源", "All registered sources")
                            .to_owned(),
                    }
                )),
        );

        let mut option_idx = 0usize;
        for source in &sources {
            let Some(focus) = self.online_focus.sheet_sources.get(option_idx).cloned() else {
                break;
            };
            let selected = self.online_source_id.as_ref() == Some(&source.id);
            let how = self.online_acquisition_note(source);
            panel = panel.child(self.online_source_option(
                option_idx,
                &source.source_name,
                &how,
                &source.license,
                &source.docs_url,
                &source.tos_reviewed_at,
                selected,
                &focus,
                Action::OnlineSelectSource(source.id.clone()),
                cx,
            ));
            option_idx += 1;
        }
        if let Some(focus) = self.online_focus.sheet_sources.get(option_idx).cloned() {
            panel = panel.child(self.online_source_option(
                option_idx,
                self.tr("本地导入", "Local import"),
                self.tr(
                    "用「导入」把本地 EPUB / TXT / PDF 收入书房",
                    "Use Import to bring local EPUB / TXT / PDF files into your library",
                ),
                self.tr("由你自己提供文件", "You provide the file"),
                "",
                "",
                false,
                &focus,
                Action::Import,
                cx,
            ));
        }

        // ② 快照 provenance：来源名 / 来源地址（纯文本）/ 取得日期 / 许可 / 可重算 SHA-256 / 商标。
        let snapshot = self.online_snapshot_provenance();
        let mut block = v_flex()
            .id("online-sheet-snapshot")
            .gap_1()
            .p_3()
            .rounded(px(8.))
            .bg(self.subtle_surface())
            .border_1()
            .border_color(self.border_subtle())
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(self.tr("目录快照 provenance", "Catalog snapshot provenance")),
            );
        match snapshot {
            Some(record) => {
                for (label, value) in [
                    (self.tr("来源名", "Source"), record.source_name.clone()),
                    (self.tr("来源地址", "Source URL"), record.source_url.clone()),
                    (self.tr("取得日期", "Fetched at"), record.fetched_at.clone()),
                    (self.tr("许可", "License"), record.license.clone()),
                    (self.tr("SHA-256", "SHA-256"), record.sha256.clone()),
                    (
                        self.tr("商标声明", "Trademark"),
                        record.trademark_notice.clone(),
                    ),
                ] {
                    block = block.child(
                        div()
                            .text_size(px(TEXT_SM))
                            .font_family(self.ui_font())
                            .text_color(rgb(hex(&t.muted)))
                            .child(format!("{label}：{value}")),
                    );
                }
            }
            None => {
                block = block.child(
                    div()
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(self.tr(
                            "本地还没有目录快照；首次检索该书源时才会下载并登记。",
                            "No local snapshot yet; it is downloaded and recorded on the first search of that source.",
                        )),
                );
            }
        }
        block = block.child(self.online_button(
            "online-sheet-verify",
            self.tr("重算 SHA-256 比对", "Recompute SHA-256 and compare"),
            Some(IconName::RefreshCw),
            false,
            Some(&self.online_focus.sheet_copy),
            Action::OnlineRecomputeSnapshotSha,
            cx,
        ));
        if let Some(note) = &self.online_snapshot_note {
            block = block.child(
                div()
                    .id("online-sheet-verify-note")
                    .role(Role::Status)
                    .aria_label(note.clone())
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(note.clone()),
            );
        }
        panel = panel.child(block);

        // ③ 可复制 OPDS 纯文本地址（复制按钮，非链接）+ 导入指引。
        let primary_feed = self
            .store
            .state
            .opds_feeds
            .first()
            .map(|feed| (feed.name.clone(), feed.url.clone()))
            .or_else(|| {
                opds::preset_feeds()
                    .into_iter()
                    .next()
                    .map(|feed| (feed.name, feed.url))
            });
        if let Some((name, url)) = primary_feed {
            panel =
                panel.child(self.online_copyable_opds_line("online-sheet-opds", &name, &url, cx));
        }
        panel = panel.child(
            div()
                .text_size(px(TEXT_SM))
                .font_family(self.ui_font())
                .text_color(rgb(hex(&t.muted)))
                .child(self.tr(
                    "导入指引：在「找书 → OPDS 书源」里勾选合规确认后添加自建书源，或直接用「导入」收入本地文件。",
                    "How to import: tick the compliance confirmation under Find Books → OPDS to add a self-hosted catalog, or use Import for local files.",
                )),
        );

        // ④ Z-Library：不可聚焦纯文本「不提供接入」+ 不可聚焦纯文本核查记录（无域名、无外链）。
        let (disclosure_title, disclosure_note) = self.online_disclosure_texts();
        panel = panel.child(
            v_flex()
                .id("online-sheet-disclosure")
                .gap_1()
                .child(
                    div()
                        .id("online-sheet-disclosure-title")
                        .debug_selector(|| "online-sheet-disclosure-title".into())
                        .role(Role::Paragraph)
                        .aria_label(disclosure_title.to_owned())
                        .text_size(px(TEXT_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.text)))
                        .child(disclosure_title),
                )
                .child(
                    div()
                        .id("online-sheet-disclosure-note")
                        .debug_selector(|| "online-sheet-disclosure-note".into())
                        .role(Role::Paragraph)
                        .aria_label(disclosure_note.to_owned())
                        .text_size(px(TEXT_SM))
                        .font_family(self.ui_font())
                        .text_color(rgb(hex(&t.muted)))
                        .child(disclosure_note),
                ),
        );

        div()
            .id("online-sheet-scrim")
            .debug_selector(|| "online-sheet-scrim".into())
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .bg(self.modal_scrim())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.act(Action::OnlineCloseSourceSheet, window, cx);
            }))
            .child(panel)
            .into_any_element()
    }

    /// 来源笺里的一个替代源（可聚焦；选中态用文字 + 边框，不只靠颜色）。
    #[allow(clippy::too_many_arguments)]
    fn online_source_option(
        &self,
        idx: usize,
        title: &str,
        how: &str,
        license: &str,
        docs_url: &str,
        tos_reviewed_at: &str,
        selected: bool,
        focus: &FocusHandle,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let t = self.theme();
        let accent: Hsla = rgb(hex(&t.accent)).into();
        let mut meta = format!("{how} ｜ {} {license}", self.tr("许可：", "License:"));
        if !docs_url.trim().is_empty() {
            meta.push_str(&format!(" ｜ {} {docs_url}", self.tr("文档：", "Docs:")));
        }
        if !tos_reviewed_at.trim().is_empty() {
            meta.push_str(&format!(
                " ｜ {} {tos_reviewed_at}",
                self.tr("条款审查：", "Terms reviewed:")
            ));
        }
        let aria = if selected {
            format!("{}（{}） · {meta}", title, self.tr("已选中", "selected"))
        } else {
            format!("{title} · {meta}")
        };
        div()
            .id(SharedString::from(format!("online-sheet-source-{idx}")))
            .role(Role::Button)
            .aria_label(aria)
            .track_focus(focus)
            .w_full()
            .min_h(px(44.))
            .p_3()
            .gap_1()
            .rounded(px(8.))
            .bg(if selected {
                self.subtle_surface()
            } else {
                Hsla::from(rgb(hex(&t.paper)).opacity(0.92))
            })
            .border_1()
            .border_color(if selected {
                accent
            } else {
                self.border_subtle()
            })
            .focus_visible(|style| style.border_color(accent))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(action.clone(), window, cx);
            }))
            .child(
                div()
                    .text_size(px(TEXT_BODY))
                    .font_weight(FontWeight::MEDIUM)
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.text)))
                    .child(if selected {
                        format!("{title}（{}）", self.tr("已选中", "selected"))
                    } else {
                        title.to_owned()
                    }),
            )
            .child(
                div()
                    .text_size(px(TEXT_SM))
                    .font_family(self.ui_font())
                    .text_color(rgb(hex(&t.muted)))
                    .child(meta),
            )
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod tests {
    use super::*;
    use core::prelude::v1::test;

    fn test_app(store: Store, window: &mut Window, cx: &mut Context<ReadingApp>) -> ReadingApp {
        let mut app = ReadingApp::new(store, window, cx);
        app.custom_mood_worker_override = true;
        app.mood_worker = |text, _| {
            Ok(EchoResult {
                quotes: vec![],
                reply: format!("测试回答：{text}"),
                demo: false,
            })
        };
        app
    }

    /// 命令面板（round4 视觉 §7）：行不压缩——超出列表高度时纵向滚动，行高锁定为内容高度，
    /// 选中高亮框就是整行，因此与标题 + 描述等高。
    #[gpui::test]
    fn palette_rows_keep_their_height_and_scroll_instead_of_compressing(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::TogglePalette, window, cx);
            assert!(app.is_palette_open());
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let count = app.read_with(cx, |app, cx| app.filtered_palette_commands(cx).len());
        assert!(count >= 7, "未筛选时至少 7 项，实际 {count}");
        let list = cx
            .debug_bounds("palette-list")
            .expect("palette list laid out");
        let row0 = cx.debug_bounds("palette-cmd-0").expect("first row");
        let row1 = cx.debug_bounds("palette-cmd-1").expect("second row");
        let row_h = f32::from(row0.size.height);
        let list_h = f32::from(list.size.height);
        eprintln!("palette: count={count} row_h={row_h} list_h={list_h}");
        // 行高锁定为内容高度（标题 + 描述 + 上下内边距 + 边框），不随项数压缩。
        assert!(row_h >= 52.0, "行被压缩到 {row_h}px，高亮框盖不住描述行");
        // 行与行不重叠。
        assert!(
            f32::from(row1.origin.y) >= f32::from(row0.bottom()),
            "压缩后两行重叠"
        );
        // 内容超出列表高度时列表自己滚动，而不是压行。
        assert!(
            list_h < row_h * count as f32,
            "列表高度 {list_h} 应当小于内容总高 {}（可纵向滚动）",
            row_h * count as f32
        );
    }

    /// 排序回归（主会话实测缺陷）：搜「手账」时第一条必须是标题命中的手账命令；
    /// 只在描述里含「手账」的「备份 · 导出完整备份包」不能因为声明顺序靠前而排到第一。
    #[gpui::test]
    fn palette_ranks_title_matches_above_description_matches(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::TogglePalette, window, cx);
            app.palette_input
                .update(cx, |s, cx| s.set_value("手账", window, cx));
        });
        app.read_with(cx, |app, cx| {
            let cmds = app.filtered_palette_commands(cx);
            assert!(!cmds.is_empty(), "搜「手账」必须有命中");
            let hit_title =
                |title: &str| title.contains("手账") || title.to_lowercase().contains("journal");
            let (first_title, _, _, first_action) = &cmds[0];
            assert!(
                !matches!(first_action, Action::ExportFullBackup),
                "备份导出只是描述里含「手账」，不能排第一：{first_title}"
            );
            assert!(
                hit_title(first_title),
                "第一条必须是标题命中手账的命令，实际是 {first_title}"
            );
            // 描述命中的备份命令仍然留在结果里（不丢命中），但排在所有标题命中之后。
            if let Some(pos) = cmds
                .iter()
                .position(|(_, _, _, action)| matches!(action, Action::ExportFullBackup))
            {
                for (title, _, _, _) in &cmds[..pos] {
                    assert!(
                        hit_title(title),
                        "标题未命中的命令排到了标题命中之前：{title}"
                    );
                }
            }
        });
    }

    /// 隐私说明是就地便签：只在书房页、没有弹层时出现；点「知道了」写入 `privacy_seen`。
    #[gpui::test]
    fn privacy_note_is_in_place_dismissible_and_never_blocks(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().into()).unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

        // 首启：便签在书房里，没有遮罩；书房内容照常可点。
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("first-run-privacy-note").is_some());
        assert!(cx.debug_bounds("welcome-onboarding-overlay").is_none());
        assert!(cx.debug_bounds("shelf-empty-state").is_some());

        // 开着弹层时不打扰：命令面板照常打开（首启不再锁住外壳）。
        app.update_in(cx, |app, window, cx| {
            app.act(Action::TogglePalette, window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("palette-overlay").is_some());
        assert!(cx.debug_bounds("first-run-privacy-note").is_none());
        app.update_in(cx, |app, window, cx| {
            app.act(Action::TogglePalette, window, cx);
        });

        // 跳过语义不变：Action::Privacy 写入 privacy_seen，便签消失。
        app.update_in(cx, |app, window, cx| {
            assert!(!app.store.state.privacy_seen);
            app.act(Action::Privacy, window, cx);
            assert!(app.store.state.privacy_seen);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("first-run-privacy-note").is_none());
    }

    /// ① 键帽统一：键帽由 `bindings()` 里**实际生效**的绑定经 GPUI 的
    /// `KeybindingKeystroke` / `Keystroke::display(os)` 渲染，Windows 是 `Ctrl`、macOS 是 `⌘`；
    /// 不再出现手写的 `"Ctrl"` / `"⌘"` / `"Ctrl + K"`。
    #[gpui::test]
    fn keycaps_render_from_the_registered_bindings_per_os(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().into()).unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.read_with(cx, |_, cx| {
            let os = cx.platform_info().os;
            let expected_mod = if os == OperatingSystem::Mac {
                "⌘"
            } else {
                "Ctrl"
            };
            let palette = binding_keycaps(&Palette, cx);
            assert!(!palette.is_empty(), "命令面板必须有生效的绑定");
            assert!(
                palette
                    .iter()
                    .any(|chips| chips.iter().map(String::as_str).collect::<Vec<_>>()
                        == [expected_mod, "K"]),
                "命令面板键帽必须是 [{expected_mod}, K]，实际 {palette:?}"
            );
            // 修饰键与键逐个成 chip：不写「+」，不写带连字符的 `ctrl-`。
            for chips in binding_keycaps(&Shortcuts, cx)
                .into_iter()
                .chain(binding_keycaps(&ToggleSidebar, cx))
                .chain(binding_keycaps(&Escape, cx))
            {
                assert!(!chips.is_empty(), "每个绑定至少一个键帽");
                for chip in &chips {
                    assert!(!chip.contains('+'), "键帽里不得手写「+」：{chip}");
                    assert!(
                        !chip.ends_with('-'),
                        "键帽里不得残留 GPUI 的 `ctrl-` 写法：{chip}"
                    );
                    assert!(!chip.is_empty(), "键帽不得为空");
                }
            }
            // 速查表在 Windows 上同时注册了 `ctrl-/` 与 `f1` 两个绑定。
            let shortcuts = binding_keycaps(&Shortcuts, cx);
            assert!(
                shortcuts
                    .iter()
                    .any(|chips| chips.last().map(String::as_str) == Some("F1")),
                "F1 绑定必须单独成一组：{shortcuts:?}"
            );
        });
    }

    /// ② 面板键盘导航：Home / End 到首末项、PageUp / PageDown 跳 5 项且不越界，
    /// 面板打开期间 PageDown 被面板吃掉（根绑定是翻页），指针**移动**才改选中、点击才执行。
    #[gpui::test]
    fn palette_home_end_page_keys_and_pointer_move_selection(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            cx.bind_keys(bindings());
        });
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Reader), window, cx);
            app.act(Action::TogglePalette, window, cx);
            assert!(app.is_palette_open());
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let count = app.read_with(cx, |app, cx| app.filtered_palette_commands(cx).len());
        assert!(
            count > PALETTE_PAGE_STEP + 1,
            "命令数不足以验证翻页：{count}"
        );
        let page_before = app.read_with(cx, |app, _| app.page.clone());

        cx.simulate_keystrokes("end");
        app.read_with(cx, |app, _| assert_eq!(app.palette_selected, count - 1));
        cx.simulate_keystrokes("home");
        app.read_with(cx, |app, _| assert_eq!(app.palette_selected, 0));
        cx.simulate_keystrokes("pagedown");
        app.read_with(cx, |app, _| {
            assert_eq!(app.palette_selected, PALETTE_PAGE_STEP)
        });
        cx.simulate_keystrokes("pageup");
        app.read_with(cx, |app, _| assert_eq!(app.palette_selected, 0));
        // 到底不越界。
        for _ in 0..(count / PALETTE_PAGE_STEP + 2) {
            cx.simulate_keystrokes("pagedown");
        }
        app.read_with(cx, |app, _| {
            assert_eq!(app.palette_selected, count - 1);
            assert!(app.is_palette_open(), "PageDown 不得关闭面板");
            assert_eq!(app.page, page_before, "面板打开期间 PageDown 不得翻页");
        });
        // 选中项滚入视口且上下各留 8px（cmdk 的 `scroll-padding-block: 8px`）。
        cx.update(|window, cx| window.draw(cx).clear(cx));
        app.read_with(cx, |app, _| {
            let handle = &app.palette_scroll;
            let item = handle
                .bounds_for_item(count - 1)
                .expect("末项必须有布局几何");
            let viewport = handle.bounds();
            let offset = handle.offset();
            assert!(
                item.bottom() + offset.y <= viewport.bottom() - px(8.),
                "末项底边 {} 超出视口底边减 8px {}",
                item.bottom() + offset.y,
                viewport.bottom() - px(8.)
            );
        });
        // 向上滚：选中项顶边同样留 8px。
        cx.simulate_keystrokes("pageup");
        cx.update(|window, cx| window.draw(cx).clear(cx));
        app.read_with(cx, |app, _| {
            let handle = &app.palette_scroll;
            let index = app.palette_selected;
            let item = handle.bounds_for_item(index).expect("选中项几何");
            let viewport = handle.bounds();
            let offset = handle.offset();
            assert!(
                item.top() + offset.y >= viewport.top() + px(8.),
                "选中项顶边 {} 未留 8px（视口顶边 {}）",
                item.top() + offset.y,
                viewport.top()
            );
        });

        // 指针移动改选中，但不执行（先回到列表顶部，让第 3 行落在可视区内）。
        cx.simulate_keystrokes("home");
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let row2 = cx.debug_bounds("palette-cmd-2").expect("third row");
        cx.simulate_mouse_move(row2.center(), None, Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        app.read_with(cx, |app, _| {
            assert_eq!(app.palette_selected, 2, "指针移动必须改选中");
            assert!(app.is_palette_open(), "指针移动不得执行命令");
        });
    }

    /// 「Esc 退子页」的 DESIGN 裁决（§1.2「`Esc` 每次只退一层」）：命令面板没有子页 ——
    /// 它是顶层单层弹层（`active_modal` 单值；执行命令先关面板再跳转）。
    /// 所以不需要也不新造子页：按 Esc 就关闭面板，且不连带退掉下层（侧栏 / 专注）；
    /// 再按一次才轮到下一层。
    #[gpui::test]
    fn palette_escape_backs_out_one_layer_without_touching_lower_layers(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            cx.bind_keys(bindings());
        });
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        store.install_sample().unwrap();
        let book_id = store.state.books[0].id.clone();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.activate_book_session(&book_id, true, window, cx);
            app.page = Page::Reader;
            app.opened = true;
            app.focus_mode = true;
            app.reader_sidebar_open = true;
            app.act(Action::TogglePalette, window, cx);
            app.palette_input
                .update(cx, |s, cx| s.set_value("主题", window, cx));
            assert!(app.is_palette_open());
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_keystrokes("escape");
        app.read_with(cx, |app, _| {
            assert!(
                !app.is_palette_open(),
                "Esc 必须关闭命令面板（单层弹层，没有子页要退）"
            );
            assert_eq!(app.page, Page::Reader, "Esc 退面板不得连带跳页");
            assert!(app.reader_sidebar_open, "Esc 只退一层：下层侧栏不动");
            assert!(app.focus_mode, "Esc 只退一层：下层专注不动");
        });
        cx.simulate_keystrokes("escape");
        app.read_with(cx, |app, _| {
            assert!(!app.reader_sidebar_open, "第二次 Esc 才退下一层（侧栏）");
            assert!(app.focus_mode);
        });
        cx.simulate_keystrokes("escape");
        app.read_with(cx, |app, _| assert!(!app.focus_mode, "第三次 Esc 退专注"));
    }

    /// 书摘卡接线专属 ui-test（lane/quotecard-ui 登记的最大验证缺口）：
    /// 开模态 → 默认信笺的真实预览非空 → ←/→ 切版式（`quote_card_export` 跟着变 + 预览重渲，不翻页）
    /// → 长图只在当前书 3–8 条划线时可选、否则跳过 → 导出锁口径（锁态 / epoch 不符拒绝且不写文件）。
    #[gpui::test]
    fn quote_card_wiring_switches_layouts_by_keyboard_and_gates_long_image_and_lock(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            cx.bind_keys(bindings());
        });
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        store.state.privacy_seen = true;
        store.install_sample().unwrap();
        let book_id = store.state.books[0].id.clone();
        // 只有 1 条划线：不足长图 3 条下限。
        store
            .add_highlight(
                &book_id,
                "第一句划线".into(),
                "epubcfi(/6/2!/4/2/1:0)".into(),
            )
            .unwrap();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
        app.update_in(cx, |app, window, cx| {
            app.activate_book_session(&book_id, true, window, cx);
            app.opened = true;
            let draft = QuoteCardDraft::from_active_theme(
                app.theme(),
                "夜里的一盏灯，照见眼前这一页。".into(),
                "《夜读》".into(),
                Some("批注一行".into()),
                false,
            );
            app.act(Action::OpenQuoteCard(Box::new(draft)), window, cx);
            assert!(matches!(app.active_modal, Some(ActiveModal::QuoteCard(_))));
            assert_eq!(
                app.quote_card_export,
                QuoteCardExport::Template(QuoteCardTemplate::Classic)
            );
            assert!(
                app.quote_card_preview.is_some(),
                "开模态就必须渲出真实 PNG 预览"
            );
            assert!(app.quote_card_preview_error.is_none());
            assert!(
                app.quote_card_long_draft.is_none(),
                "1 条划线不足长图 3 条下限"
            );
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));

        // 版式单选组键盘切换（←/→ 走应用级拦截器，不能被根绑定当翻页）。
        let expected_without_long = [
            (
                "right",
                QuoteCardExport::Template(QuoteCardTemplate::PaperSlip),
            ),
            (
                "right",
                QuoteCardExport::Template(QuoteCardTemplate::Postcard),
            ),
            (
                "right",
                QuoteCardExport::Template(QuoteCardTemplate::Nightfall),
            ),
            ("right", QuoteCardExport::Template(QuoteCardTemplate::Wide)),
            // 长图不可用：从宽幅再向右跳过长图回到信笺。
            (
                "right",
                QuoteCardExport::Template(QuoteCardTemplate::Classic),
            ),
            ("left", QuoteCardExport::Template(QuoteCardTemplate::Wide)),
        ];
        for (key, expected) in expected_without_long {
            cx.simulate_keystrokes(key);
            app.update_in(cx, |app, _, _| {
                assert_eq!(app.quote_card_export, expected, "按键 {key} 后选中项");
                assert!(
                    app.quote_card_preview.is_some(),
                    "每次切换版式都要重渲出预览"
                );
                assert!(app.quote_card_preview_error.is_none());
                assert_eq!(app.page, Page::Reader, "书摘卡里的 ←/→ 不得翻页");
                assert!(
                    matches!(app.active_modal, Some(ActiveModal::QuoteCard(_))),
                    "切版式不得关闭模态"
                );
            });
        }

        // 补齐到 3 条划线后重开：长图可用，→ 可选中长图并渲出长图预览。
        app.update_in(cx, |app, window, cx| {
            app.act(Action::CloseQuoteCard, window, cx);
            assert!(app.active_modal.is_none());
            assert!(app.quote_card_preview.is_none());
            assert!(app.quote_card_long_draft.is_none());
            app.store
                .add_highlight(
                    &book_id,
                    "第二句划线".into(),
                    "epubcfi(/6/2!/4/2/1:2)".into(),
                )
                .unwrap();
            app.store
                .add_highlight(
                    &book_id,
                    "第三句划线".into(),
                    "epubcfi(/6/2!/4/2/1:4)".into(),
                )
                .unwrap();
            let draft = QuoteCardDraft::from_active_theme(
                app.theme(),
                "夜里的一盏灯，照见眼前这一页。".into(),
                "《夜读》".into(),
                None,
                false,
            );
            app.act(Action::OpenQuoteCard(Box::new(draft)), window, cx);
            assert!(app.quote_card_long_draft.is_some(), "3 条划线应让长图可用");
        });
        for _ in 0..5 {
            cx.simulate_keystrokes("right");
        }
        app.update_in(cx, |app, _, _| {
            assert_eq!(app.quote_card_export, QuoteCardExport::LongImage);
            assert!(app.quote_card_preview.is_some(), "长图预览也必须非空");
            assert!(app.quote_card_preview_error.is_none());
            assert_eq!(app.page, Page::Reader, "切到长图不得翻页");
        });

        // 导出锁口径：手账来源锁态 / epoch 不符均拒绝且不写文件；正常时写出真实 PNG。
        let out = dir.path().join("quote-card.png");
        app.update_in(cx, |app, _, _| {
            let draft = QuoteCardDraft::from_active_theme(
                app.theme(),
                "手账摘录一句。".into(),
                "《手账》".into(),
                None,
                false,
            );
            let epoch = app.journal_lock_epoch;
            app.store.state.journal_locked = true;
            let err = app
                .commit_save_quote_card_export(
                    QuoteCardExport::Template(QuoteCardTemplate::Classic),
                    &draft,
                    None,
                    true,
                    &out,
                    epoch,
                )
                .unwrap_err();
            assert!(err.to_string().contains("私密锁"), "{err}");
            assert!(!out.exists(), "锁态下不得写出任何文件");
            app.store.state.journal_locked = false;
            let err = app
                .commit_save_quote_card_export(
                    QuoteCardExport::Template(QuoteCardTemplate::Classic),
                    &draft,
                    None,
                    true,
                    &out,
                    epoch.wrapping_add(1),
                )
                .unwrap_err();
            assert!(err.to_string().contains("已取消"), "{err}");
            assert!(!out.exists(), "epoch 不符不得写出任何文件");
            app.commit_save_quote_card_export(
                QuoteCardExport::Template(QuoteCardTemplate::Classic),
                &draft,
                None,
                true,
                &out,
                epoch,
            )
            .unwrap();
            assert!(
                out.exists() && std::fs::metadata(&out).unwrap().len() > 1024,
                "正常导出应写出真实 PNG"
            );
        });
    }
}
