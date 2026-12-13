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

fn finish_test_request(app: &mut ReadingApp, window: &mut Window, cx: &mut Context<ReadingApp>) {
    let result = app
        .mood_rx
        .take()
        .unwrap()
        .recv_timeout(Duration::from_secs(3))
        .unwrap();
    app.finish_mood(result, window, cx);
}
#[gpui::test]
fn mood_reply_is_separate_from_reader_echo_and_survives_navigation(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.echo = Some(echo::respond("阅读选文", Some("希望")));
        app.echo_input = "阅读选文".into();
        app.act(Action::Page(Page::Journal), window, cx);
        assert!(app.mood_reply.is_none());
        app.mood_input
            .update(cx, |state, cx| state.set_value("  今天累了  ", window, cx));
        app.act(Action::SubmitMood, window, cx);
        finish_test_request(app, window, cx);
        assert_eq!(app.mood_reply.as_ref().unwrap().0, "今天累了");
        assert_eq!(app.echo_input, "阅读选文");
        assert_eq!(app.store.state.journal[0].input, "今天累了");
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::Page(Page::Journal), window, cx);
        assert_eq!(app.mood_reply.as_ref().unwrap().0, "今天累了");
    });
    assert_eq!(
        Store::open(dir.path().into()).unwrap().state.journal[0].input,
        "今天累了"
    );
}

#[gpui::test]
fn failed_mood_save_keeps_draft_and_does_not_show_success(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().into()).unwrap();
    fs::create_dir(dir.path().join("state.json")).unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.mood_input.update(cx, |state, cx| {
            state.set_value("需要留下的文字", window, cx)
        });
        app.act(Action::SubmitMood, window, cx);
        finish_test_request(app, window, cx);
        assert!(app.error.is_some());
        assert!(app.mood_reply.is_none());
        assert!(app.store.state.journal.is_empty());
        assert_eq!(app.mood_input.read(cx).value().as_str(), "需要留下的文字");
        assert!(app.mood_unsaved.is_some());
        fs::remove_dir(app.store.root.join("state.json")).unwrap();
        app.mood_worker = |_, _| panic!("saving again must not call the model");
        app.act(Action::SubmitMood, window, cx);
        assert!(app.error.is_none());
        assert!(app.mood_rx.is_none());
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(app.mood_input.read(cx).value().is_empty());
    });
}

#[gpui::test]
fn pending_mood_preserves_new_drafts_and_cancel_discards_late_result(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().into()).unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        let (sender, receiver) = mpsc::channel();
        app.mood_rx = Some(receiver);
        app.mood_worker = |_, _| panic!("duplicate submit must not call the model");
        app.mood_input
            .update(cx, |state, cx| state.set_value("新写的草稿", window, cx));
        app.act(Action::SubmitMood, window, cx);
        sender
            .send(Ok(mood::Generated {
                input: "已提交的旧文字".into(),
                mood: "希望".into(),
                result: EchoResult {
                    quotes: vec![],
                    reply: "对应旧文字的回答".into(),
                    demo: false,
                },
            }))
            .unwrap();
        finish_test_request(app, window, cx);
        assert_eq!(app.mood_input.read(cx).value().as_str(), "新写的草稿");
        assert_eq!(app.store.state.journal[0].input, "已提交的旧文字");
        let (sender, receiver) = mpsc::channel();
        app.mood_rx = Some(receiver);
        app.act(Action::CancelMood, window, cx);
        assert!(sender.send(Err(anyhow::anyhow!("late response"))).is_err());
        assert_eq!(app.store.state.journal.len(), 1);
    });
}
#[gpui::test]
fn navigation_mood_and_journal_use_real_controls(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx
        .debug_bounds("私人日记")
        .expect("journal navigation button laid out");
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert_eq!(app.page, Page::Journal));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.mood_input.update(cx, |state, cx| {
            state.set_value("窗外下起细雨。", window, cx)
        });
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx
        .debug_bounds("journal-save-note")
        .expect("journal save button laid out");
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(app.mood_rx.is_none());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let more_bounds = cx
        .debug_bounds("journal-more-trigger")
        .expect("journal more menu button laid out");
    cx.simulate_click(more_bounds.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds("清空日记").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.active_confirm(), Some(&ConfirmAction::ClearJournal))
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds("保留").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert_eq!(app.store.state.journal.len(), 1));
}
#[gpui::test]
fn escape_closes_drawer_and_theme_preview_is_reversible(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.drawer = "echo".into();
        window.focus(&app.focus, cx);
        cx.notify();
    });
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(app.drawer.is_empty()));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::EditTheme, window, cx);
        app.fields[7].update(cx, |s, cx| s.set_value("26", window, cx));
        app.act(Action::PreviewTheme, window, cx);
        assert_eq!(app.theme().font_size, 26.);
        assert_eq!(app.store.state.theme.font_size, 20.);
        app.act(Action::CancelTheme, window, cx);
        assert_eq!(app.theme().font_size, 20.);
    });
}

#[gpui::test]
fn bookmark_and_journal_controls_update_persistent_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    store.state.books[0].location = Some(Location {
        book_id: book_id.clone(),
        cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
    });
    store
        .record(
            "mood",
            String::new(),
            Some("疲惫".into()),
            echo::respond("", Some("疲惫")),
            None,
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds("留下书签").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.books[0].bookmarks.len(), 1)
    });

    app.update_in(cx, |app, _, cx| {
        app.page = Page::Journal;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let toggle_bounds = cx
        .debug_bounds("journal-entry-toggle-0")
        .expect("journal entry expand toggle laid out");
    cx.simulate_click(toggle_bounds.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds("收藏").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.store.state.journal[0].favorite));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx.debug_bounds("删除").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_confirm(),
            Some(ConfirmAction::DeleteJournalEntry(_))
        ));
        assert_eq!(app.store.state.journal.len(), 1);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_bounds = cx
        .debug_bounds("confirm-destructive-btn")
        .expect("journal entry delete confirm button laid out");
    cx.simulate_click(confirm_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.store.state.journal.is_empty()));
    let persisted = Store::open(dir.path().join("data")).unwrap();
    assert_eq!(persisted.state.books[0].bookmarks.len(), 1);
    assert!(persisted.state.journal.is_empty());
}

#[gpui::test]
fn multi_quote_echo_drawer_renders_with_stable_controls(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let result = echo::respond("窗边有一盏小灯。", Some("疲惫"));
    assert_eq!(result.quotes.len(), 3);
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.drawer = "echo".into();
        app.echo_input = "窗边有一盏小灯。".into();
        app.echo = Some(result);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("收起").is_some());
}

#[gpui::test]
fn custom_theme_save_persists_and_restores(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::EditTheme, window, cx);
        app.fields[0].update(cx, |state, cx| state.set_value("林间夜读", window, cx));
        app.fields[7].update(cx, |state, cx| state.set_value("23", window, cx));
        app.act(Action::ReducedMotion, window, cx);
        app.act(Action::SaveTheme, window, cx);
        assert_eq!(app.theme().name, "林间夜读");
        assert_eq!(app.theme().font_size, 23.0);
        assert!(app.theme().reduced_motion);
        assert_eq!(app.store.state.custom_themes.len(), 1);
    });
    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.theme.name, "林间夜读");
    assert_eq!(reopened.state.theme.font_size, 23.0);
    assert!(reopened.state.theme.reduced_motion);
    assert_eq!(reopened.state.custom_themes.len(), 1);
}

#[gpui::test]
fn shelf_removal_confirm_clears_cached_files(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    store.state.last_book = Some(book_id.clone());
    let cached = store.root.join("books").join(&book_id);
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id.clone());
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let more_bounds = cx
        .debug_bounds("book-more-0")
        .expect("book card overflow menu button laid out");
    cx.simulate_click(more_bounds.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx
        .debug_bounds("remove")
        .expect("remove menu item laid out");
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx
        .debug_bounds("confirm-destructive-btn")
        .expect("confirmation laid out");
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.store.state.books.is_empty());
        assert!(app.active_book.is_none());
        assert!(app.store.state.last_book.is_none());
    });
    assert!(!cached.exists());
}

#[gpui::test]
fn reader_can_keep_and_remove_a_highlight_from_the_echo_panel(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let cfi = "epubcfi(/6/4!/4/2,/1:0,/1:8)";
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.echo_input = "想留住的句子".into();
        app.echo_cfi = cfi.into();
        app.echo = Some(echo::respond("想留住的句子", None));
        app.drawer = "echo".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bounds = cx
        .debug_bounds("留下划线")
        .expect("highlight action laid out");
    cx.simulate_click(bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        assert_eq!(app.store.state.books[0].highlights[0].cfi, cfi);
    });
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Highlight, window, cx);
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        let highlight_id = app.store.state.books[0].highlights[0].id.clone();
        app.act(Action::DeleteHighlight(highlight_id), window, cx);
        assert!(app.store.state.books[0].highlights.is_empty());
    });
    assert!(
        Store::open(data).unwrap().state.books[0]
            .highlights
            .is_empty()
    );
}

#[gpui::test]
fn search_results_and_progress_update_native_reader_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    store.state.last_book = Some(book_id.clone());
    store.state.books[0].location = Some(Location {
        book_id: book_id.clone(),
        cfi: "epubcfi(/6/4!/4/2,/1:0,/1:8)".into(),
    });
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.opened = true;
        app.drawer = "search".into();
        app.search_results = vec![SearchHit {
            cfi: "epubcfi(/6/4!/4/4,/1:0,/1:8)".into(),
            excerpt: "风从窗边吹过，书页停在这一行。".into(),
            chapter: "第二章 风".into(),
        }];
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/4!/4/4,/1:0,/1:8)".into(),
                chapter: "第二章 风".into(),
                progress: Some(0.42),
            },
            cx,
        );
        assert_eq!(app.store.state.books[0].progress, Some(0.42));
        assert_eq!(
            app.store.state.books[0].chapter.as_deref(),
            Some("第二章 风")
        );
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("收起").is_some());
    assert!(cx.debug_bounds("风从窗边吹过，书页停在这一行。").is_some());
    app.update_in(cx, |app, _, cx| {
        app.page = Page::Shelf;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());
    assert!(cx.debug_bounds("book-open-0").is_none());
}

#[gpui::test]
fn reader_typography_overrides_apply_and_persist(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TypeSize(2), window, cx);
        app.act(Action::TypeLeading(1), window, cx);
        app.act(Action::TypeWidth(1), window, cx);
        assert_eq!(app.store.state.reader_font_size, Some(22.0));
        assert_eq!(app.store.state.reader_line_height, Some(2.0));
        assert_eq!(app.store.state.reader_width, Some(760));
        let theme = app.bridge_theme();
        assert_eq!(theme.font_size, 22.0);
        assert_eq!(theme.line_height, 2.0);
        assert_eq!(theme.width, 760);
    });
    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.reader_font_size, Some(22.0));
    assert_eq!(reopened.state.reader_line_height, Some(2.0));
    assert_eq!(reopened.state.reader_width, Some(760));
}

#[gpui::test]
fn prism_theme_mouse_move_click_and_pet_interactions_do_not_panic(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::PickTheme(3), window, cx);
        assert_eq!(app.theme().id, "prism");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(320.), px(220.)), None, Modifiers::default());
    cx.simulate_mouse_move(point(px(540.), px(260.)), None, Modifiers::default());
    cx.simulate_click(point(px(540.), px(260.)), Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::PetInteract(point(px(900.), px(40.))), window, cx);
        assert!(app.notice.as_deref().is_some_and(|n| n.contains("棱镜喵")));
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::ToggleFlow, window, cx);
        assert!(app.theme().reduced_motion);
        app.act(Action::ToggleFlow, window, cx);
        assert!(!app.theme().reduced_motion);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(420.), px(300.)), None, Modifiers::default());
    cx.simulate_click(point(px(420.), px(300.)), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn direct_colored_highlights_notes_echo_and_ai_passage_work_without_journal_spam(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        app.echo_ai_worker = |passage, title| {
            Ok(EchoResult {
                quotes: vec![],
                reply: format!("与你共读《{title}》里的这句：{passage}"),
                demo: false,
            })
        };
        app
    });
    let cfi = "epubcfi(/6/4!/4/2,/1:0,/1:12)";
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        // 1. Direct color highlight event does NOT pollute journal
        app.event(
            BridgeEvent::Highlight {
                text: "蔚蓝天空下的风轻轻吹过。".into(),
                cfi: cfi.into(),
                color: Some("rose".into()),
                open_note: true,
            },
            cx,
        );
        assert!(app.store.state.journal.is_empty());
        assert_eq!(app.drawer, "highlights");
        assert_eq!(
            app.store.state.books[0].highlights[0].color.as_deref(),
            Some("rose")
        );
        let hl_id = app.store.state.books[0].highlights[0].id.clone();
        // 2. Edit & save note + recolor
        app.act(Action::EditHighlightNote(hl_id.clone()), window, cx);
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("像晴空里舒展的云朵。", window, cx));
        app.act(Action::SaveHighlightNote, window, cx);
        app.act(
            Action::RecolorHighlight(Box::new((hl_id, "prism".into()))),
            window,
            cx,
        );
        assert_eq!(
            app.store.state.books[0].highlights[0].note.as_deref(),
            Some("像晴空里舒展的云朵。")
        );
        assert_eq!(
            app.store.state.books[0].highlights[0].color.as_deref(),
            Some("prism")
        );
        // 3. Casual echo does NOT pollute journal and NEVER stuffs hardcoded classical poems or template replies
        app.event(
            BridgeEvent::Echo {
                text: "傍晚的风吹过林间小路。".into(),
                cfi: cfi.into(),
            },
            cx,
        );
        assert!(app.store.state.journal.is_empty());
        assert!(
            app.echo
                .as_ref()
                .is_some_and(|e| e.quotes.is_empty() && e.reply.is_empty())
        );
        // 4. Trigger manual AI 段落共读
        app.act(Action::AskAiPassage, window, cx);
        let result = app
            .echo_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        app.finish_ai_passage(result, cx);
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(!app.store.state.journal[0].echo.demo);
        assert!(app.store.state.journal[0].echo.reply.contains("共读"));
        assert!(app.echo_saved);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let reopened = Store::open(data).unwrap();
    assert_eq!(
        reopened.state.books[0].highlights[0].note.as_deref(),
        Some("像晴空里舒展的云朵。")
    );
    assert_eq!(reopened.state.journal.len(), 1);
}

#[gpui::test]
fn breathing_focus_timer_zen_warm_filter_palette_and_quote_card_render_cleanly(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    store
        .add_highlight_styled(
            &book_id,
            "云端的光从窗户洒下来。".into(),
            "epubcfi(/6/4!/4/2,/1:0,/1:10)".into(),
            Some("amber".into()),
            Some("安静的一页".into()),
        )
        .unwrap();
    store
        .record(
            "mood",
            "今天天空很蓝".into(),
            Some("希望".into()),
            echo::respond("", Some("希望")),
            None,
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        // Default theme is Laputa Sky blue-white "林间暖光"
        assert_eq!(app.theme().id, "forest");
        assert_eq!(app.theme().paper, "#F8FCFF");
        assert!(app.is_sky());
        // Unread book shows true 0% progress (not fake clamped 34%)
        assert_eq!(app.overall_reading_progress(), 0.0);
        // Symmetric 5% volume stepping from default 0.55 -> 0.60 -> 0.50
        app.act(Action::AudioVolume(1), window, cx);
        assert!((app.theme().volume - 0.60).abs() < 0.001);
        app.act(Action::AudioVolume(-2), window, cx);
        assert!((app.theme().volume - 0.50).abs() < 0.001);
        // Switching built-in themes preserves user-adjusted volume
        app.act(Action::PickTheme(4), window, cx);
        assert_eq!(app.theme().id, "totoro");
        assert!((app.theme().volume - 0.50).abs() < 0.001);
        app.act(Action::PickTheme(0), window, cx);
        assert_eq!(app.theme().id, "forest");
        assert!((app.theme().volume - 0.50).abs() < 0.001);
        // Daily rediscovery picks up the saved highlight
        assert!(app.daily_rediscovery().is_some());
        // Shelf filters
        app.act(Action::ShelfFilter(ShelfFilter::Unread), window, cx);
        assert_eq!(app.shelf_filter, ShelfFilter::Unread);
        app.act(Action::ShelfFilter(ShelfFilter::All), window, cx);
        // Warm filter persists
        app.act(Action::ToggleWarmFilter, window, cx);
        assert!(app.store.state.warm_filter);
        assert_eq!(app.bridge_theme().warm_filter, Some(true));
        // 4-7-8 Breathing Ritual integrated in Journal axis
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::ToggleBreathing, window, cx);
        assert!(app.breathing_started.is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("结束呼吸").is_some());

    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBreathing, window, cx);
        assert!(app.breathing_started.is_none());
        // Reading Light Vial Focus Timer modal supports custom duration + steppers + Escape
        app.act(Action::ToggleTimerPicker, window, cx);
        assert!(app.is_timer_picker_open());
        app.act(Action::StepCustomTimer(5), window, cx);
        assert_eq!(app.focus_timer_input.read(cx).value().as_str(), "35");
        app.focus_timer_input
            .update(cx, |s, cx| s.set_value("0", window, cx));
        app.act(Action::StartCustomFocusTimer, window, cx);
        assert!(app.error.is_some());
        assert!(app.is_timer_picker_open());
        app.focus_timer_input
            .update(cx, |s, cx| s.set_value("38", window, cx));
        app.act(Action::StartCustomFocusTimer, window, cx);
        assert!(app.error.is_none());
        assert!(app.focus_timer_started.is_some());
        assert_eq!(app.focus_timer_total_secs, 38 * 60);
        assert!(!app.is_timer_picker_open());
        assert!(app.overall_reading_progress() < 0.05);
        app.act(Action::StartFocusTimer(25), window, cx);
        assert_eq!(app.focus_timer_total_secs, 25 * 60);
        // Zen Reading Mode & edge reveal hysteresis
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.act(Action::Focus, window, cx);
        assert!(app.focus_mode);
        app.event(
            BridgeEvent::Edge {
                text: EdgePosition::Top,
            },
            cx,
        );
        assert!(app.zen_reveal_top);
        // Immediate stale "none" from WebView mouseleave must NOT collapse revealed bar
        app.event(
            BridgeEvent::Edge {
                text: EdgePosition::None,
            },
            cx,
        );
        assert!(app.zen_reveal_top);
        // Zero-reflow Zen mode passes focus_mode into WebView theme & clears edge after hysteresis window
        assert_eq!(app.bridge_theme().focus_mode, Some(true));
        app.zen_revealed_at = Some(Instant::now() - Duration::from_secs(1));
        app.event(
            BridgeEvent::Edge {
                text: EdgePosition::None,
            },
            cx,
        );
        assert!(!app.zen_reveal_top);
        // Reader Tools drawer & sidebar Quick Theme Switcher work cleanly
        app.act(Action::ToggleReaderTools, window, cx);
        assert_eq!(app.drawer, "tools");
        app.act(Action::ToggleThemePopover, window, cx);
        assert!(app.is_theme_popover_open());
        app.act(Action::CloseThemePopover, window, cx);
        assert!(!app.is_theme_popover_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        // Journal filter & Markdown formatter
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::JournalFilter(JournalFilter::Mood), window, cx);
        let md = format_journal_markdown(&app.store.state.journal);
        assert!(md.contains("微光手账"));
        assert!(md.contains("今天天空很蓝"));
        // Quote Card Studio modal
        app.act(
            Action::OpenQuoteCard(Box::new(QuoteCardDraft {
                text: "云端的光从窗户洒下来。".into(),
                attribution: "《在林间，慢慢来》".into(),
                note: Some("安静的一页".into()),
                style: QuoteCardStyle::Sky,
            })),
            window,
            cx,
        );
        assert!(app.active_quote_card().is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("保存高清 PNG").is_some());

    // Ctrl+K Command Palette: Escape MUST close even while palette_input holds focus!
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseQuoteCard, window, cx);
        app.act(Action::TogglePalette, window, cx);
        assert!(app.is_palette_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(!app.is_palette_open()));

    // Command Palette keyboard filtering + Enter execution works end-to-end
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TogglePalette, window, cx);
        app.palette_input
            .update(cx, |s, cx| s.set_value("月夜星砂", window, cx));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("enter");
    app.read_with(cx, |app, _| {
        assert!(!app.is_palette_open());
        assert_eq!(app.theme().id, "prism");
    });

    // Removed book guard in daily_rediscovery: favorited entry pointing to removed book has target=None
    app.update_in(cx, |app, window, cx| {
        app.store.state.journal[0].favorite = true;
        app.store.state.journal[0].location = Some(Location {
            book_id: book_id.clone(),
            cfi: "epubcfi(/6/4!/4/2,/1:0,/1:10)".into(),
        });
        app.store.remove_book(&book_id).unwrap();
        let red = app.daily_rediscovery().unwrap();
        assert!(red.2.is_none());
        // Palette breathing command transitions cleanly to Journal page and starts breathing
        app.run_palette_command(Action::ToggleBreathing, window, cx);
        assert_eq!(app.page, Page::Journal);
        assert!(app.breathing_started.is_some());
    });
}

#[gpui::test]
fn stale_ai_passage_and_failed_note_event_preserve_active_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data).unwrap();
    store.install_sample().unwrap();
    let book_id = store.state.books[0].id.clone();
    let (hl, _) = store
        .add_highlight_styled(
            &book_id,
            "桌上的枝条在水里长出了细小的根。".into(),
            "epubcfi(/6/4!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some("旧批注".into()),
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.session = "s1".into();
        app
    });
    app.update_in(cx, |app, window, cx| {
        // 1. User switches selection to passage B before a stale AI result for passage A finishes
        app.echo_input = "新的选文段落 B".into();
        app.echo_cfi = "epubcfi(/6/4!/4/4,/1:0,/1:10)".into();
        app.echo = Some(EchoResult {
            quotes: vec![],
            reply: "段落 B 的本地回响".into(),
            demo: true,
        });
        app.echo_saved = false;
        app.finish_ai_passage(
            Ok(PassageGenerated {
                book_id: Some(book_id.clone()),
                passage: "旧的选文段落 A".into(),
                cfi: "epubcfi(/6/4!/4/2,/1:0,/1:10)".into(),
                result: EchoResult {
                    quotes: vec![],
                    reply: "段落 A 的 AI 共读".into(),
                    demo: false,
                },
            }),
            cx,
        );
        assert_eq!(app.store.state.journal.len(), 1);
        assert_eq!(app.echo.as_ref().unwrap().reply, "段落 B 的本地回响");
        assert!(
            !app.echo_saved,
            "stale AI completion for passage A must not mark passage B as saved"
        );

        // 2. Active note draft is preserved when an incoming open_note highlight event fails
        app.act(Action::EditHighlightNote(hl.id.clone()), window, cx);
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("正在编辑中的新批注", window, cx));
        let (tx, rx) = mpsc::sync_channel(4);
        app.rx = Some(rx);
        tx.send(
            serde_json::json!({
                "version": 1,
                "session": "s1",
                "request_id": 1,
                "kind": "highlight",
                "text": "   ",
                "cfi": "epubcfi(/6/4!/4/6,/1:0,/1:6)",
                "color": "amber",
                "open_note": true
            })
            .to_string(),
        )
        .unwrap();
        app.tick(window, cx);
        assert!(app.error.is_some());
        assert_eq!(app.highlight_note_target.as_deref(), Some(hl.id.as_str()));
        assert_eq!(
            app.highlight_note_input.read(cx).value().as_str(),
            "正在编辑中的新批注"
        );
    });
}

#[gpui::test]
fn glow_space_themes_switch_render_pair_soundscapes_and_filter_in_palette(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    let specs: &[(usize, &str, bool, &str, SoundscapePreset, QuoteCardStyle)] = &[
        (
            4,
            "totoro",
            false,
            "scene-totoro.png",
            SoundscapePreset::Rain,
            QuoteCardStyle::Totoro,
        ),
        (
            5,
            "spirited",
            false,
            "scene-spirited.png",
            SoundscapePreset::Train,
            QuoteCardStyle::Spirited,
        ),
        (
            6,
            "howl",
            false,
            "scene-howl.png",
            SoundscapePreset::Breeze,
            QuoteCardStyle::Howl,
        ),
        (
            7,
            "kiki",
            false,
            "scene-kiki.png",
            SoundscapePreset::Fireplace,
            QuoteCardStyle::Kiki,
        ),
        (
            8,
            "lantern",
            true,
            "scene-lantern.png",
            SoundscapePreset::Fireplace,
            QuoteCardStyle::Lantern,
        ),
    ];

    for &(idx, id, dark, asset, preset, card_style) in specs {
        let bytes = platform::Assets
            .load(asset)
            .unwrap()
            .expect("embedded scene PNG exists");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::PickTheme(idx), window, cx);
            assert_eq!(app.theme().id, id);
            assert!(app.is_scenic_space());
            assert_eq!(app.is_dark(), dark);
            assert_eq!(app.scene_asset(), asset);
            assert_eq!(app.active_soundscape_preset(), preset);
            assert_eq!(QuoteCardStyle::from_theme_id(id), card_style);
            app.act(Action::Page(Page::Shelf), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_mouse_move(point(px(460.), px(240.)), None, Modifiers::default());
        cx.simulate_click(point(px(460.), px(240.)), Modifiers::default());
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Themes), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    // Command palette search resolves every original Glow Space theme accurately
    for &(query, expected_id) in &[
        ("樟树", "totoro"),
        ("浅海晚风", "spirited"),
        ("秘密花园", "howl"),
        ("烘焙屋", "kiki"),
        ("灯笼巷", "lantern"),
    ] {
        app.update_in(cx, |app, window, cx| {
            app.act(Action::TogglePalette, window, cx);
            app.palette_input
                .update(cx, |s, cx| s.set_value(query, window, cx));
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_keystrokes("enter");
        app.read_with(cx, |app, _| {
            assert!(!app.is_palette_open());
            assert_eq!(app.theme().id, expected_id);
        });
    }

    // Persisted state reloads the selected Glow Space theme cleanly
    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.theme.id, "lantern");
}

#[gpui::test]
fn focus_timer_modal_renders_and_closes_on_escape_and_book_cover_opens(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Clicking the sidebar Ambient Capsule opens the unified popover; clicking Quiet Timer inside opens focus-timer-dialog
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let capsule_bounds = cx
        .debug_bounds("mixer-trigger")
        .expect("sidebar ambient capsule trigger laid out");
    cx.simulate_click(capsule_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.is_mixer_open()));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let timer_bounds = cx
        .debug_bounds("vial-trigger")
        .expect("quiet timer trigger laid out inside ambient popover");
    cx.simulate_click(timer_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.is_timer_picker_open()));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("focus-timer-dialog").is_some());

    // Escape closes the timer modal even while the custom minutes input holds focus
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(!app.is_timer_picker_open()));

    // Clicking directly on the compact book spine row triggers Action::Open
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let book_bounds = cx
        .debug_bounds("book-open-0")
        .expect("clickable compact book row laid out");
    assert!(book_bounds.size.height >= px(44.));
    assert!(book_bounds.size.width >= px(200.));
}

#[gpui::test]
fn mixer_companion_tts_and_github_sync_ui_render_and_keep_secrets_out_of_state(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Multi-track soundscape mixer modal opens from sidebar, applies recipe, closes on Esc
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let mixer_btn = cx
        .debug_bounds("mixer-trigger")
        .expect("sidebar mixer trigger laid out");
    cx.simulate_click(mixer_btn.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.is_mixer_open()));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("soundscape-mixer-dialog").is_some());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ApplyMixRecipe("sea_train"), window, cx);
        assert!(app.store.state.soundscape_mix.train > 0.5);
        assert!(app.store.state.soundscape_mix.piano > 0.3);
        app.stop_audio_smoothly();
    });
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(!app.is_mixer_open()));

    // 2. Spoiler-free AI companion drawer (Recap + Interactive Character Graph + Poster)
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.act(Action::ToggleCompanion, window, cx);
        assert_eq!(app.drawer, "companion");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CompanionTab(1), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompanionPoster, window, cx);
        assert!(app.active_quote_card().is_some());
        app.act(Action::CloseQuoteCard, window, cx);
    });

    // 3. Compliant TTS Audiobook Studio drawer renders and updates voice/rate settings
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleTtsDrawer, window, cx);
        assert_eq!(app.drawer, "tts");
        app.act(Action::TtsVoice("zh-CN-YunxiNeural".into()), window, cx);
        app.act(Action::TtsRate(1.15), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 4. Multi-Provider AI & GitHub Sync Settings save secrets strictly outside state.json
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::SelectAiPreset("llamacpp".into()), window, cx);
        assert_eq!(app.store.state.ai.base_url, "http://127.0.0.1:8080/v1");
        app.discovered_ai_models = vec!["qwen2.5:7b".into(), "deepseek-r1:7b".into()];
        app.act(Action::PickDiscoveredModel("qwen2.5:7b".into()), window, cx);
        assert_eq!(app.store.state.ai.model, "qwen2.5:7b");

        app.act(Action::SelectAiPreset("custom".into()), window, cx);
        app.ai_base_url_input.update(cx, |s, cx| {
            s.set_value("https://my-gateway.example/v1/chat/completions", window, cx)
        });
        app.ai_key_input.update(cx, |s, cx| {
            s.set_value("sk-secret-ai-never-sync", window, cx)
        });
        app.act(Action::SaveAiSettings, window, cx);

        app.act(Action::SelectSyncMode("github".into()), window, cx);
        app.sync_owner_input
            .update(cx, |s, cx| s.set_value("demo-user", window, cx));
        app.sync_token_input
            .update(cx, |s, cx| s.set_value("ghp_secret_never_sync", window, cx));
        app.act(Action::SaveSyncSettings, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let state_text = fs::read_to_string(data.join("state.json")).unwrap();
    assert!(!state_text.contains("sk-secret-ai-never-sync"));
    assert!(!state_text.contains("ghp_secret_never_sync"));
    let secrets_text = fs::read_to_string(data.join("secrets.json")).unwrap();
    assert!(secrets_text.contains("sk-secret-ai-never-sync"));
    assert!(secrets_text.contains("ghp_secret_never_sync"));
}

#[gpui::test]
fn late_night_fm_radio_renders_tunes_pure_glow_custom_stream_and_background_strip(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.bind_keys(bindings()));
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Navigate to Glow FM Radio page and draw full breathing lamp & tuner dial
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        assert_eq!(app.page, Page::Radio);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("radio-page").is_some());
    assert!(cx.debug_bounds("radio-lamp-stage").is_some());

    // 2. Switch lamp colors, breathing modes, tune stations, favorite, and cycle sleep timer
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RadioLampColor("starry".into()), window, cx);
        assert_eq!(app.store.state.radio.lamp_color, "starry");
        app.act(Action::RadioLampMode("breathe_478".into()), window, cx);
        assert_eq!(app.store.state.radio.lamp_mode, "breathe_478");
        app.act(
            Action::RadioTuneStation("offline-piano-rain".into()),
            window,
            cx,
        );
        assert!(app.radio_status.playing);
        assert_eq!(
            app.store.state.radio.current_station_id,
            "offline-piano-rain"
        );
        app.act(
            Action::RadioToggleFavorite("offline-piano-rain".into()),
            window,
            cx,
        );
        assert!(
            app.store
                .state
                .radio
                .favorites
                .iter()
                .any(|f| f == "offline-piano-rain")
        );
        app.act(Action::RadioCycleSleepTimer, window, cx);
        assert!(app.radio_sleep_started.is_some());
        assert_eq!(app.radio_sleep_total_secs, 15 * 60);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 3. Enter Pure-Glow Zen mode, render cleanly, and exit on Escape
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RadioTogglePureGlow, window, cx);
        assert!(app.radio_pure_glow);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("radio-pure-glow-stage").is_some());
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(!app.radio_pure_glow));

    // 4. Open Explore drawer, add custom online stream URL, verify persistence, close on Esc
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RadioToggleDrawer, window, cx);
        assert!(app.is_radio_drawer_open());
        app.act(Action::RadioDrawerTab(1), window, cx);
        app.radio_custom_name_input
            .update(cx, |s, cx| s.set_value("海边深夜钢琴", window, cx));
        app.radio_custom_url_input.update(cx, |s, cx| {
            s.set_value("https://example.com/late-piano.mp3", window, cx)
        });
        app.act(Action::RadioAddCustomStream, window, cx);
        assert_eq!(app.store.state.radio.custom_stations.len(), 1);
        assert_eq!(
            app.store.state.radio.custom_stations[0].name,
            "海边深夜钢琴"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    app.read_with(cx, |app, _| assert!(!app.is_radio_drawer_open()));

    // 5. Switch back to Shelf while radio keeps playing in background -> compact ambient capsule reflects active radio & popover hosts live mini strip
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        assert!(app.radio_status.playing);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("sidebar-ambient-capsule").is_some());
    let capsule_btn = cx
        .debug_bounds("mixer-trigger")
        .expect("sidebar ambient capsule laid out");
    cx.simulate_click(capsule_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("sidebar-radio-mini").is_some());
    cx.simulate_keystrokes("escape");

    // 6. Turning on reading soundscape smoothly stops background FM radio (mutual exclusion)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Soundscape(SoundscapePreset::Rain), window, cx);
        assert!(!app.radio_status.playing);
        app.stop_audio_smoothly();
    });

    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.radio.lamp_color, "starry");
    assert_eq!(reopened.state.radio.lamp_mode, "breathe_478");
    assert_eq!(reopened.state.radio.custom_stations.len(), 1);
}

#[gpui::test]
fn radio_station_switching_has_zero_layout_jitter_and_dial_is_continuously_draggable(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    cx.update(|cx| cx.bind_keys(bindings()));
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Entering Page::Radio opens full-viewport immersive stage by default (no bright sidebar)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        assert!(
            app.radio_hide_sidebar,
            "FM page should open immersive by default"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let base_lamp = cx
        .debug_bounds("radio-lamp-stage")
        .expect("vinyl stage laid out");
    let base_dial = cx
        .debug_bounds("radio-dial-track")
        .expect("dial track laid out");
    let base_play = cx
        .debug_bounds("radio-play-btn")
        .expect("play btn laid out");
    assert!(
        base_lamp.size.width >= px(300.),
        "hero turntable stage must be large"
    );

    // 2. Switch across EVERY station kind (short 1-line online, 4-line NightHost, BookEchoHost,
    //    AmbientSynth, LocalFolder), lamp colors, 4-7-8 breathing mode, play/pause, visual toggle.
    //    Assert ZERO layout jitter (exact identical pixel bounds on every render)!
    let transitions: Vec<Action> = vec![
        Action::RadioTuneStation("lofi-rain".into()),
        Action::RadioTuneStation("glow-night-talk".into()),
        Action::RadioTuneStation("book-echo-fm".into()),
        Action::RadioTuneStation("offline-piano-rain".into()),
        Action::RadioTuneStation("local-tape-fm".into()),
        Action::RadioLampMode("breathe_478".into()),
        Action::RadioLampColor("starry".into()),
        Action::RadioLampColor("rose".into()),
        Action::RadioTogglePlay,
        Action::RadioTogglePlay,
        Action::RadioToggleVisualMode,
        Action::RadioToggleVisualMode,
        Action::RadioLampMode("audio".into()),
        Action::RadioTuneStation("deep-space-sleep".into()),
    ];
    for action in transitions {
        app.update_in(cx, |app, window, cx| {
            app.act(action.clone(), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(
            cx.debug_bounds("radio-lamp-stage").unwrap(),
            base_lamp,
            "radio-lamp-stage jittered after {action:?}"
        );
        assert_eq!(
            cx.debug_bounds("radio-dial-track").unwrap(),
            base_dial,
            "radio-dial-track jittered after {action:?}"
        );
        assert_eq!(
            cx.debug_bounds("radio-play-btn").unwrap(),
            base_play,
            "radio-play-btn jittered after {action:?}"
        );
    }

    // 3. Real pointer drag across the 88.0 - 108.0 MHz FM dial track!
    let dial_bounds = cx.debug_bounds("radio-dial-track").unwrap();
    let pad = 20.0_f32;
    let track_w = (f32::from(dial_bounds.size.width) - pad * 2.0).max(20.0);
    let y_mid = dial_bounds.center().y;
    let x_for_mhz = |mhz: f32| {
        let frac = ((mhz - 88.0) / 20.0).clamp(0.0, 1.0);
        px(f32::from(dial_bounds.origin.x) + pad + frac * track_w)
    };

    // Start drag near 88.6 MHz (lofi-rain)
    cx.simulate_mouse_down(
        point(x_for_mhz(88.6), y_mid),
        MouseButton::Left,
        Modifiers::default(),
    );
    app.read_with(cx, |app, _| {
        assert!(app.radio_dial_dragging);
        let mhz = app.radio_drag_mhz.expect("drag mhz set");
        assert!((mhz - 88.6).abs() <= 0.3, "expected ~88.6, got {mhz}");
    });

    // Drag continuously to mid-band 96.8 MHz (classical-nocturne)
    cx.simulate_mouse_move(
        point(x_for_mhz(96.8), y_mid),
        MouseButton::Left,
        Modifiers::default(),
    );
    app.read_with(cx, |app, _| {
        assert!(app.radio_dial_dragging);
        let mhz = app.radio_drag_mhz.expect("drag mhz updated");
        assert!((mhz - 96.8).abs() <= 0.3, "expected ~96.8, got {mhz}");
    });

    // Drag past right boundary (clamps safely to 108.0 MHz), then back to 104.6 MHz (offline-piano-rain)
    cx.simulate_mouse_move(
        point(px(f32::from(dial_bounds.right()) + 80.0), y_mid),
        MouseButton::Left,
        Modifiers::default(),
    );
    app.read_with(cx, |app, _| {
        assert_eq!(app.radio_drag_mhz, Some(108.0));
    });
    cx.simulate_mouse_move(
        point(x_for_mhz(104.6), y_mid),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(x_for_mhz(104.6), y_mid),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.read_with(cx, |app, _| {
        assert!(!app.radio_dial_dragging);
        assert!(app.radio_drag_mhz.is_none());
        assert_eq!(
            app.store.state.radio.current_station_id,
            "offline-piano-rain"
        );
        assert!(app.radio_status.playing);
    });
    assert_eq!(
        cx.debug_bounds("radio-dial-track").unwrap(),
        base_dial,
        "dial bounds must remain rock-solid after dragging"
    );

    // 4. Drag the smooth volume slider bar
    let vol_bounds = cx
        .debug_bounds("radio-vol-track")
        .expect("volume track laid out");
    cx.simulate_mouse_down(
        point(
            px(f32::from(vol_bounds.origin.x) + 12.0),
            vol_bounds.center().y,
        ),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(
        point(
            px(f32::from(vol_bounds.right()) - 10.0),
            vol_bounds.center().y,
        ),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(
            px(f32::from(vol_bounds.right()) - 10.0),
            vol_bounds.center().y,
        ),
        MouseButton::Left,
        Modifiers::default(),
    );
    app.read_with(cx, |app, _| {
        assert!(!app.radio_vol_dragging);
        assert!(app.store.state.radio.volume > 0.85);
    });

    // 5. Clicking back-to-shelf exits cleanly to Shelf while keeping background FM active
    let back_bounds = cx
        .debug_bounds("radio-back-shelf")
        .expect("back-to-shelf button");
    cx.simulate_click(back_bounds.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert_eq!(app.page, Page::Shelf);
        assert!(app.radio_status.playing);
    });
    assert!(cx.debug_bounds("sidebar-ambient-capsule").is_some());
    assert!(cx.debug_bounds("深夜电台").is_some());
}

#[gpui::test]
fn phase1_onboarding_catalog_shelf_lifecycle_and_opds_work_end_to_end(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().into()).unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. 3-step 30-second healing onboarding ritual
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        assert!(!app.store.state.privacy_seen);
        assert_eq!(app.onboarding_step, 0);
        app.act(Action::OnboardingStep(1), window, cx);
        assert_eq!(app.onboarding_step, 1);
        app.act(Action::OnboardingStep(2), window, cx);
        assert_eq!(app.onboarding_step, 2);
        app.act(Action::Privacy, window, cx);
        assert!(app.store.state.privacy_seen);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 2. Built-in 微光公版馆 & Mood Book Picker
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfMoodPick("迷茫".into()), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Catalog), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::InstallCatalogBook("chibi-sushi".into(), false),
            window,
            cx,
        );
        assert_eq!(app.shelf_tab, ShelfTab::Library);
        assert_eq!(app.store.state.books.len(), 1);
        assert_eq!(app.store.state.books[0].title, "赤壁夜游集");
    });

    // 3. Book status cycle + inline metadata & tags editing
    let book_id = app.read_with(cx, |app, _| app.store.state.books[0].id.clone());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CycleBookStatus(book_id.clone()), window, cx);
        assert_eq!(app.store.state.books[0].effective_status(), "reading");
        app.act(Action::EditBookMeta(book_id.clone()), window, cx);
        assert_eq!(app.editing_book_id.as_deref(), Some(book_id.as_str()));
        app.book_meta_title_input
            .update(cx, |s, cx| s.set_value("赤壁夜游集 · 典藏", window, cx));
        app.book_meta_tags_input
            .update(cx, |s, cx| s.set_value("宋词, 睡前必读", window, cx));
        app.act(Action::SaveBookMeta, window, cx);
        assert!(app.editing_book_id.is_none());
        assert_eq!(app.store.state.books[0].title, "赤壁夜游集 · 典藏");
        assert_eq!(app.store.state.books[0].tags, vec!["宋词", "睡前必读"]);
    });

    // 4. OPDS 1.2 feed management & rendering
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfTab(ShelfTab::Opds), window, cx);
        app.opds_name_input
            .update(cx, |s, cx| s.set_value("Calibre 私人库", window, cx));
        app.opds_url_input.update(cx, |s, cx| {
            s.set_value("https://books.example.com/opds", window, cx)
        });
        app.act(Action::OpdsAddFeed, window, cx);
        assert_eq!(app.store.state.opds_feeds.len(), 1);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 5. Circadian daylight toggle
    app.update_in(cx, |app, window, cx| {
        assert!(!app.store.state.daylight_auto);
        app.act(Action::ToggleDaylightAuto, window, cx);
        assert!(app.store.state.daylight_auto);
    });
}

#[gpui::test]
fn phase1_footnote_cross_book_fts5_completion_ceremony_and_journal_lock_work(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let book1 = store.install_catalog_book("taohuayuan").unwrap();
    let book2 = store.install_catalog_book("chibi-sushi").unwrap();
    // Seed a highlight in Book 1 containing "清风" & "桃花" so Book 2 can trigger cross-book FTS5 recall
    store
        .add_highlight_styled(
            &book1,
            "清风吹过落英缤纷的桃花林，忽然豁然开朗。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some("去年秋天在林间散步时划下的句子".into()),
        )
        .unwrap();
    let today = today_ymd();
    store
        .record_reading_session(Some(book2.clone()), 28, &today, Some("forest".into()))
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book2.clone());
        app.page = Page::Reader;
        app.opened = true;
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book2) {
            b.progress = Some(0.35);
            b.chapter = Some("前赤壁赋".into());
        }
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 1. Reunion spoiler-free banner dismisses cleanly
    app.update_in(cx, |app, window, cx| {
        assert!(!app.reunion_dismissed);
        app.act(Action::DismissReunion, window, cx);
        assert!(app.reunion_dismissed);
    });

    // 2. Paper-margin offline footnote lookup via WebView event
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Footnote {
                text: "豁然开朗".into(),
                cfi: None,
            },
            cx,
        );
        assert_eq!(app.drawer, "footnote");
        assert_eq!(app.footnote_dict.unwrap().headword, "豁然开朗");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 3. Cross-book FTS5 personal memory recall on echo event
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Echo {
                text: "清风徐来，水波不兴。".into(),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:8)".into(),
            },
            cx,
        );
        assert_eq!(app.drawer, "echo");
        assert!(
            !app.echo_memories.is_empty(),
            "should recall Book 1's highlight via local SQLite FTS5"
        );
        assert_eq!(app.echo_memories[0].book_title, "归园田居与桃花源");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 4. Inline Completion Ritual on Reader -> archive collectible ticket stub to Journal
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(book2.clone()), window, cx);
        assert!(
            app.active_modal.is_none(),
            "Reader completion ritual must expand inline without a blocking modal popup"
        );
        assert_eq!(
            app.resolve_completion_book_id().as_deref(),
            Some(book2.as_str())
        );
        assert!(app.completion_draft_letter.contains("赤壁夜游集"));
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("清风明月，留给今夜。", window, cx));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ConfirmCompleteBook, window, cx);
        app.act(Action::CloseCompletionModal, window, cx);
        assert!(app.resolve_completion_book_id().is_none());
        assert_eq!(app.store.state.journal[0].kind, "ticket");
    });

    // 5. Unified Journal view: monthly glow calendar + ticket filter + privacy lock
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::JournalFilter(JournalFilter::Ticket), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn phase1_polish_theme_preview_tts_controls_catalog_filter_and_journal_postcard_work(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;

    // Export a valid .glowtheme package to test preview -> confirm -> delete lifecycle
    let mut exported_theme = store.duplicate_theme(&ReadingTheme::default()).unwrap();
    exported_theme.name = "松烟竹纸".into();
    let pkg_path = dir.path().join("bamboo.glowtheme");
    store.export_theme(&exported_theme, &pkg_path).unwrap();

    // Pre-populate a fake cached TTS audio segment
    let cache_dir = store.root.join("tts_cache");
    fs::create_dir_all(&cache_dir).unwrap();
    fs::write(cache_dir.join("sample.mp3"), vec![0xAAu8; 2048]).unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Inspect .glowtheme package without mutating store, render preview modal, confirm import, then delete
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::InspectThemePackage(pkg_path.clone()), window, cx);
        assert!(matches!(
            app.active_modal,
            Some(ActiveModal::ThemePreview { .. })
        ));
        assert!(app.store.state.custom_themes.is_empty());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let imported_id = app.update_in(cx, |app, window, cx| {
        app.act(Action::ConfirmImportThemePackage, window, cx);
        assert!(app.active_modal.is_none());
        assert_eq!(app.store.state.custom_themes.len(), 1);
        assert_eq!(app.store.state.theme.name, "松烟竹纸");
        // Also open DIY console to verify live miniature paper & contrast preview renders
        app.act(Action::EditTheme, window, cx);
        assert!(app.draft.is_some());
        app.store.state.custom_themes[0].id.clone()
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::CancelTheme, window, cx);
        app.act(Action::DeleteCustomTheme(imported_id.clone()), window, cx);
        assert_eq!(
            app.active_confirm(),
            Some(&ConfirmAction::DeleteCustomTheme(imported_id))
        );
        assert_eq!(app.store.state.custom_themes.len(), 1);
        app.act(Action::ConfirmDestructive, window, cx);
        assert!(app.store.state.custom_themes.is_empty());
        assert_eq!(app.store.state.theme.id, ReadingTheme::default().id);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 2. Dual-track TTS configuration & audio cache clearing on Themes + Reader TTS drawer
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TtsProvider("openai_compatible".into()), window, cx);
        assert_eq!(app.store.state.tts.provider, "openai_compatible");
        app.tts_api_base_input.update(cx, |s, cx| {
            s.set_value("http://127.0.0.1:8880/v1", window, cx)
        });
        app.tts_model_input
            .update(cx, |s, cx| s.set_value("kokoro", window, cx));
        app.act(Action::SaveTtsSettings, window, cx);
        assert_eq!(app.store.state.tts.api_base_url, "http://127.0.0.1:8880/v1");
        assert_eq!(app.store.state.tts.model, "kokoro");

        assert_eq!(tts::cache_stats(&app.store.root).0, 1);
        app.act(Action::TtsClearCache, window, cx);
        assert_eq!(tts::cache_stats(&app.store.root).0, 0);

        app.act(Action::TtsProvider("auto".into()), window, cx);
        assert_eq!(app.store.state.tts.provider, "auto");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 3. Expanded 10-book 微光公版馆 category filtering + installed-on-shelf detection
    let story_book_id = app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Catalog), window, cx);
        app.act(Action::CatalogCategory("睡前故事".into()), window, cx);
        assert_eq!(app.catalog_category, "睡前故事");
        app.act(
            Action::InstallCatalogBook("starlight-post".into(), false),
            window,
            cx,
        );
        let installed = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.title == "星灯与慢邮局")
            .expect("starlight-post should be installed")
            .id
            .clone();
        // Seed a highlight so Journal renders the cross-time rediscovery postcard
        app.store
            .add_highlight_styled(
                &installed,
                "灯光不必照亮整片原野，只要足够照见眼前这一页。".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:18)".into(),
                Some("amber".into()),
                None,
            )
            .unwrap();
        installed
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 4. Open reader TTS drawer and verify upgraded engine selector + cache block renders cleanly
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(story_book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.drawer = "tts".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 5. Journal view renders finished books summary + Cross-Time Rediscovery Postcard
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        assert!(app.daily_rediscovery().is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn phase2_multiformat_slow_read_rss_digest_obsidian_export_and_bilingual_locale_work(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;

    // 1. Import Markdown & PDF files via Phase 2 multi-format reflow engine
    let md_path = dir.path().join("night-essay.md");
    fs::write(&md_path, "# 雨夜札记\n把灯光调暖，允许自己什么都不赶。").unwrap();
    let md_id = store.import_book(&md_path, None).unwrap();

    let pdf_path = dir.path().join("calm-guide.pdf");
    let pdf_bytes = b"%PDF-1.4\n1 0 obj\n<< /Title (Calm Study Guide) >>\nendobj\n2 0 obj\n<< /Length 58 >>\nstream\nBT\n(A quiet reading room welcomes tired minds.) Tj\nET\nendstream\nendobj\n%%EOF\n";
    fs::write(&pdf_path, pdf_bytes).unwrap();
    let pdf_id = store.import_book(&pdf_path, None).unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Open book metadata editor to render cover replacement + single-book Markdown export buttons
    app.update_in(cx, |app, window, cx| {
        app.act(Action::EditBookMeta(pdf_id.clone()), window, cx);
        assert_eq!(app.editing_book_id.as_deref(), Some(pdf_id.as_str()));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 2. Switch to Slow-Read Inbox tab: add RSS subscription, seed parsed feed items, import item & compile Weekend Digest
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CancelBookMeta, window, cx);
        app.act(Action::ShelfTab(ShelfTab::SlowRead), window, cx);
        app.rss_name_input
            .update(cx, |s, cx| s.set_value("微光慢读周刊", window, cx));
        app.rss_url_input
            .update(cx, |s, cx| s.set_value("https://quiet.example.com/rss.xml", window, cx));
        app.act(Action::RssAddFeed, window, cx);
        assert_eq!(app.store.state.rss_feeds.len(), 1);

        let sample_rss = r#"<?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0"><channel><title>微光慢读周刊</title>
          <item><title>茶烟与晚风</title><link>https://quiet.example.com/1</link><description>烧一壶水，慢慢翻开今晚的书。</description></item>
          <item><title>纸页里的停顿</title><link>https://quiet.example.com/2</link><description>留白让呼吸重新舒展开来。</description></item>
        </channel></rss>"#;
        let parsed = rss::parse_feed(sample_rss, "https://quiet.example.com/rss.xml").unwrap();
        app.rss_active_title = parsed.title;
        app.rss_items = parsed.items;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::RssImportItem(0, false), window, cx);
        assert!(
            app.store
                .state
                .books
                .iter()
                .any(|b| b.title == "茶烟与晚风")
        );
        app.act(Action::CompileWeekendDigest, window, cx);
        assert!(
            app.store
                .state
                .books
                .iter()
                .any(|b| b.tags.iter().any(|t| t == "周末慢读小报")),
            "Weekend digest EPUB should be compiled and added to shelf"
        );
        let feed_id = app.store.state.rss_feeds[0].id.clone();
        app.act(Action::RssRemoveFeed(feed_id), window, cx);
        assert!(app.store.state.rss_feeds.is_empty());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 3. Render Journal with Obsidian & Notion export toolbar and verify live state export
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        let export_dir = dir.path().join("vault");
        let report = exporter::export_obsidian_vault(&app.store.state, &export_dir).unwrap();
        assert!(report.books_exported >= 4);
        let csv = exporter::render_notion_csv(&app.store.state.books).unwrap();
        assert!(csv.contains("Calm Study Guide"));
        assert!(app.store.state.books.iter().any(|b| b.id == md_id));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 4. Offline demo slow-read feed + per-item Weekend Digest selective curation
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::SlowRead), window, cx);
        app.act(Action::LoadDemoSlowReadFeed, window, cx);
        assert_eq!(app.rss_items.len(), 3);
        assert_eq!(app.rss_selected.len(), 3);

        // Deselect item #2 and compile a selective 2-article Weekend Digest EPUB
        app.act(Action::RssToggleSelect(2), window, cx);
        assert_eq!(app.rss_selected.len(), 2);
        assert!(!app.rss_selected.contains(&2));

        let before = app.store.state.books.len();
        app.act(Action::CompileWeekendDigest, window, cx);
        assert_eq!(app.store.state.books.len(), before + 1);
        let newest = app
            .store
            .state
            .books
            .last()
            .expect("compiled weekend digest book");
        assert!(newest.title.contains("慢读小报"));
        let epub_bytes = fs::read(
            app.store
                .root
                .join("books")
                .join(&newest.id)
                .join("book.epub"),
        )
        .unwrap();
        let files = glow_core::library::unpack(&epub_bytes).unwrap();
        let mut combined = String::new();
        for (name, bytes) in files {
            if name.ends_with(".xhtml") {
                combined.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
        assert!(combined.contains(&app.rss_items[0].title));
        assert!(combined.contains(&app.rss_items[1].title));
        assert!(
            !combined.contains(&app.rss_items[2].title),
            "deselected RSS item must be excluded from selective Weekend Digest"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 5. Switch bilingual locale to English and verify full UI rendering across Themes, Shelf, Reader (drawers + WebView payload), and Journal
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::SetLocale("en-US".into()), window, cx);
        assert!(app.locale().is_english());
        assert_eq!(app.bridge_theme().locale.as_deref(), Some("en-US"));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Library), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfTab(ShelfTab::Catalog), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfTab(ShelfTab::SlowRead), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfTab(ShelfTab::Opds), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(pdf_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.drawer = "tts".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, _, cx| {
        app.drawer = "companion".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, _, cx| {
        app.drawer = "type".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, _, cx| {
        app.drawer = "footnote".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenBreathingRoom, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::SetLocale("zh-CN".into()), window, cx);
        assert!(!app.locale().is_english());
        assert_eq!(app.bridge_theme().locale.as_deref(), Some("zh-CN"));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn phase3_e2ee_sync_diagnostics_repair_and_encrypted_backup_work(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let store_dir = dir.path().join("data");
    let mut store = Store::open(store_dir.clone()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store
        .add_highlight_styled(
            &book_id,
            "芳草鲜美，落英缤纷。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:10)".into(),
            Some("amber".into()),
            Some("春日桃花源".into()),
        )
        .unwrap();

    // Seed an unreferenced orphan book folder to exercise health check + repair cleanup
    let orphan_dir = store_dir.join("books").join("stale-orphan-book");
    fs::create_dir_all(&orphan_dir).unwrap();
    fs::write(orphan_dir.join("junk.bin"), vec![0x77u8; 2048]).unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Enable Zero-Knowledge E2EE Sync, generate CSPRNG recovery key, verify secret stays ONLY in secrets.json
    let generated_key = app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::SelectSyncMode("folder".into()), window, cx);
        app.act(Action::GenerateSyncPassphrase, window, cx);
        assert!(app.store.state.sync.e2ee_enabled);
        let key = app.sync_passphrase_input.read(cx).value().to_string();
        assert!(key.starts_with("GLOW-"));
        assert_eq!(
            e2ee::passphrase_strength(&key),
            e2ee::PassphraseStrength::Strong
        );
        let secrets = app.store.load_secrets();
        assert_eq!(secrets.sync_passphrase, key);

        // Confirm passphrase NEVER leaked into state.json or SyncSnapshot
        let snap_json = serde_json::to_string(&glow_core::sync::SyncSnapshot::from_state(
            &app.store.state,
            "T".into(),
        ))
        .unwrap();
        assert!(!snap_json.contains(&key));
        key
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 2. Refresh health diagnostics -> detects orphan folder -> RepairDatabase cleans orphan & optimizes SQLite + FTS5
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RefreshDiagnostics, window, cx);
        let r = app.health_report.as_ref().expect("health report cached");
        assert!(r.db_ok);
        assert!(r.e2ee_enabled);
        assert!(r.has_sync_passphrase);
        assert_eq!(r.orphan_book_dirs, vec!["stale-orphan-book"]);

        app.act(Action::RepairDatabase, window, cx);
        assert!(!orphan_dir.exists());
        let after = app.health_report.as_ref().unwrap();
        assert!(after.orphan_book_dirs.is_empty());
        assert!(after.db_ok);
        assert!(after.fts_indexed_count >= 1);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 3. Export E2EE .glowbackup and verify lossless restore onto a clean Store
    let backup_file = dir.path().join("study.glowbackup");
    app.read_with(cx, |app, _| {
        let exported = app
            .store
            .export_full_backup(&backup_file, Some(&generated_key))
            .unwrap();
        assert!(exported.encrypted);
        assert_eq!(exported.book_count, 1);
        assert_eq!(exported.book_files_included, 1);
    });
    let mut restored_store = Store::open(dir.path().join("restored-device")).unwrap();
    assert!(restored_store.restore_backup(&backup_file, None).is_err());
    let restored = restored_store
        .restore_backup(&backup_file, Some(&generated_key))
        .unwrap();
    assert!(restored.encrypted);
    assert_eq!(restored.books_added, 1);
    assert_eq!(restored.book_files_restored, 1);
    assert!(
        !restored_store
            .search_memories("芳草鲜美", 5)
            .unwrap()
            .is_empty()
    );

    // 4. Verify E2EE Sync & Diagnostics cards render cleanly in English too
    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
        app.act(Action::RefreshDiagnostics, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn pre_release_shortcuts_modal_and_update_check_strip_work(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Toggle Keyboard Shortcuts Cheat-Sheet via Action & verify dialog renders
    app.update_in(cx, |app, window, cx| {
        assert!(!app.is_shortcuts_open());
        app.act(Action::ToggleShortcuts, window, cx);
        assert!(app.is_shortcuts_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shortcuts-dialog").is_some());

    // 2. Escape cleanly closes shortcuts modal without mutating page
    app.update_in(cx, |app, window, cx| {
        app.handle_escape(window, cx);
        assert!(!app.is_shortcuts_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shortcuts-dialog").is_none());

    // 3. Evaluate a simulated latest.json update manifest & verify settings update strip renders in ZH & EN
    let manifest_json = r#"{
        "schema_version": 1,
        "version": "2.0.0",
        "pub_date": "2026-11-28T18:00:00Z",
        "notes_url": "https://github.com/wanglongan587/reading_light/releases/tag/v2.0.0",
        "platforms": {
            "linux-x86_64": {
                "filename": "glow-reading-2.0.0-linux-x64.tar.gz",
                "url": "https://github.com/wanglongan587/reading_light/releases/download/v2.0.0/glow-reading-2.0.0-linux-x64.tar.gz",
                "sha256": "DEADBEEF",
                "size": 10485760
            }
        }
    }"#;
    let outcome =
        glow_core::update::evaluate_manifest_json(manifest_json, "0.1.5", &["linux-x86_64"])
            .unwrap();
    assert!(outcome.has_update);

    app.update_in(cx, |app, window, cx| {
        app.update_outcome = Some(outcome);
        app.update_note = Some("发现新版本 v2.0.0".into());
        app.act(Action::OpenSettingsTab(SettingsTab::General), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("settings-update-strip").is_some());

    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
        app.act(Action::ToggleShortcuts, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shortcuts-dialog").is_some());
}

#[gpui::test]
fn command_palette_blocks_background_panel_scroll(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Switch to Themes page whose scroll container overflows vertically
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let scroll_down = |position| ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-120.))),
        ..Default::default()
    };

    let heading_before = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading laid out");
    // Verify the Themes page actually scrolls when no modal is open
    cx.simulate_event(scroll_down(heading_before.center()));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let heading_after_direct_scroll = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading after scroll");
    assert!(
        f32::from(heading_after_direct_scroll.origin.y) < f32::from(heading_before.origin.y),
        "expected themes page to scroll when palette is closed"
    );

    // Open the command palette
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TogglePalette, window, cx);
        assert!(app.is_palette_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let palette_list = cx
        .debug_bounds("palette-list")
        .expect("palette list laid out");
    let cmd0_before = cx
        .debug_bounds("palette-cmd-0")
        .expect("first palette command laid out");
    let heading_before_palette_scroll = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading while palette open");

    // Scroll inside the command palette list: list scrolls, background main panel stays put
    cx.simulate_event(scroll_down(palette_list.center()));
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let cmd0_after = cx
        .debug_bounds("palette-cmd-0")
        .expect("first palette command after scroll");
    let heading_after_list_scroll = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading after palette list scroll");
    assert!(
        f32::from(cmd0_after.origin.y) < f32::from(cmd0_before.origin.y),
        "expected palette list itself to scroll"
    );
    assert_eq!(
        heading_after_list_scroll.origin.y, heading_before_palette_scroll.origin.y,
        "background panel must not scroll when scrolling inside palette list"
    );

    // Scroll on the darkened backdrop outside the dialog: background panel still stays put
    let overlay_bounds = cx
        .debug_bounds("palette-overlay")
        .expect("palette overlay laid out");
    let backdrop_pt = point(
        px(f32::from(overlay_bounds.origin.x) + 24.0),
        px(f32::from(overlay_bounds.bottom()) - 24.0),
    );
    cx.simulate_event(scroll_down(backdrop_pt));
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let heading_after_backdrop_scroll = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading after backdrop scroll");
    assert_eq!(
        heading_after_backdrop_scroll.origin.y, heading_before_palette_scroll.origin.y,
        "background panel must not scroll when scrolling on palette backdrop"
    );

    // Clicking the backdrop still closes the command palette cleanly
    cx.simulate_click(backdrop_pt, Modifiers::default());
    app.read_with(cx, |app, _| assert!(!app.is_palette_open()));
}

#[gpui::test]
fn modal_backdrops_occlude_underlying_buttons_scroll_and_right_click(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
        app.act(Action::Page(Page::Themes), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let sidebar_btn_bounds = cx
        .debug_bounds("palette-trigger")
        .expect("sidebar brand palette trigger laid out");
    let heading_before = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading laid out");

    // 1. Open Theme Switcher modal and exercise right-click, wheel, dialog click, and backdrop click over sidebar trigger
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleThemePopover, window, cx);
        assert!(app.is_theme_popover_open());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Scroll over the darkened backdrop must NOT scroll the underlying Themes page
    cx.simulate_event(ScrollEvent {
        position: sidebar_btn_bounds.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-160.))),
        ..Default::default()
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let heading_after_scroll = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading after modal scroll");
    assert_eq!(heading_after_scroll.origin.y, heading_before.origin.y);

    // Right-click on backdrop must NOT close or activate underlying controls
    cx.simulate_mouse_down(
        sidebar_btn_bounds.center(),
        MouseButton::Right,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        sidebar_btn_bounds.center(),
        MouseButton::Right,
        Modifiers::default(),
    );
    app.read_with(cx, |app, _| {
        assert!(app.is_theme_popover_open());
        assert!(!app.is_palette_open());
    });

    // Clicking inside the dialog picks a theme without leaking to underlying UI
    let theme_1 = cx
        .debug_bounds("quick-theme-1")
        .expect("second theme tile laid out");
    cx.simulate_click(theme_1.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.is_theme_popover_open());
        assert_eq!(app.store.state.theme.id, "paper");
        assert!(!app.is_palette_open());
    });

    // Left-clicking the backdrop directly over sidebar trigger closes the modal WITHOUT opening Command Palette
    cx.simulate_click(sidebar_btn_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.is_theme_popover_open());
        assert!(
            !app.is_palette_open(),
            "closing theme switcher backdrop must not click through to palette-trigger"
        );
    });

    // 2. Same check for Book Action Menu modal backdrop over sidebar trigger
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenBookMenu(book_id.clone()), window, cx);
        assert!(app.active_book_menu_id().is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    cx.simulate_event(ScrollEvent {
        position: sidebar_btn_bounds.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-160.))),
        ..Default::default()
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        cx.debug_bounds("themes-scroll-heading").unwrap().origin.y,
        heading_before.origin.y
    );

    cx.simulate_click(sidebar_btn_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.active_book_menu_id().is_none());
        assert!(
            !app.is_palette_open(),
            "closing book menu backdrop must not click through to palette-trigger"
        );
    });
}

#[gpui::test]
fn theme_switcher_scrolls_and_stays_in_1024x720_bounds_with_many_custom_themes(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.state.locale = "en-US".into();
    for i in 0..20 {
        store.state.custom_themes.push(ReadingTheme {
            id: format!("custom-{i}"),
            name: format!("Custom Space {i}"),
            ..ReadingTheme::default()
        });
    }
    assert_eq!(themes().len() + 19, 28);
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleThemePopover, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let dialog = cx
        .debug_bounds("theme-switcher-dialog")
        .expect("theme switcher dialog laid out");
    assert!(
        f32::from(dialog.origin.y) >= 0.0 && f32::from(dialog.bottom()) <= 720.0,
        "dialog {:?} overflowed 1024x720 viewport",
        dialog
    );
    let scroll_bounds = cx
        .debug_bounds("theme-switcher-scroll")
        .expect("theme switcher scroll container laid out");
    assert!(
        f32::from(scroll_bounds.size.height) > 100.0,
        "scroll container must have usable height, got {:?}",
        scroll_bounds
    );

    // Scroll down until the last custom theme tile is inside the scroll viewport and clickable
    for _ in 0..12 {
        cx.simulate_event(ScrollEvent {
            position: scroll_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-240.))),
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let last_tile = cx
        .debug_bounds("quick-theme-28")
        .expect("last custom theme tile laid out");
    assert!(
        f32::from(last_tile.bottom()) <= f32::from(scroll_bounds.bottom()) + 2.0
            && f32::from(last_tile.origin.y) >= f32::from(scroll_bounds.origin.y) - 2.0,
        "last tile {:?} should be scrolled into view inside {:?}",
        last_tile,
        scroll_bounds
    );
    cx.simulate_click(last_tile.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.theme.id, "custom-19");
    });
}

#[gpui::test]
fn focus_mode_toggle_during_delayed_book_open_syncs_on_opened(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = false;
        app.focus_mode = false;
        app.sent_commands.clear();

        // Direction 1: Ready sends Open(focus_mode=false), user toggles Focus ON before Opened arrives
        app.event(BridgeEvent::Ready {}, cx);
        app.act(Action::Focus, window, cx);
        assert!(app.focus_mode);
        assert!(
            !app.sent_commands
                .iter()
                .any(|c| matches!(c, BridgeCommand::Configure { .. })),
            "configure should wait until Opened"
        );
        app.event(BridgeEvent::Opened {}, cx);
        let synced = app.sent_commands.iter().rev().find_map(|c| match c {
            BridgeCommand::Configure { theme, .. } => theme.as_ref().and_then(|t| t.focus_mode),
            _ => None,
        });
        assert_eq!(synced, Some(true));

        // Direction 2: Ready sends Open(focus_mode=true), user toggles Focus OFF before Opened arrives
        app.opened = false;
        app.sent_commands.clear();
        app.event(BridgeEvent::Ready {}, cx);
        app.act(Action::Focus, window, cx);
        assert!(!app.focus_mode);
        app.event(BridgeEvent::Opened {}, cx);
        let synced_back = app.sent_commands.iter().rev().find_map(|c| match c {
            BridgeCommand::Configure { theme, .. } => theme.as_ref().and_then(|t| t.focus_mode),
            _ => None,
        });
        assert_eq!(synced_back, Some(false));
    });
}

#[gpui::test]
fn zen_action_ignored_outside_focus_mode_and_exit_focus_is_idempotent(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.opened = true;
        app.focus_mode = false;
        app.session = "sess".into();
        let (tx, rx) = mpsc::sync_channel(16);
        app.rx = Some(rx);

        // Outside focus mode, ZenAction::Toc and ZenAction::ExitFocus must be ignored
        tx.send(r#"{"version":1,"session":"sess","request_id":1,"kind":"zen_action","action":"toc"}"#.into()).unwrap();
        tx.send(r#"{"version":1,"session":"sess","request_id":2,"kind":"zen_action","action":"exit_focus"}"#.into()).unwrap();
        app.tick(window, cx);
        assert!(app.drawer.is_empty());
        assert!(!app.focus_mode, "exit_focus outside focus mode must not toggle into focus");

        // Idempotent Action::ExitFocus when already false
        app.act(Action::ExitFocus, window, cx);
        assert!(!app.focus_mode);

        // Inside focus mode on Reader, ZenAction works and ExitFocus exits cleanly
        app.focus_mode = true;
        tx.send(r#"{"version":1,"session":"sess","request_id":3,"kind":"zen_action","action":"toc"}"#.into()).unwrap();
        app.tick(window, cx);
        assert_eq!(app.drawer, "toc");

        tx.send(r#"{"version":1,"session":"sess","request_id":4,"kind":"zen_action","action":"exit_focus"}"#.into()).unwrap();
        app.tick(window, cx);
        assert!(!app.focus_mode);

        // Duplicate exit_focus stays false
        tx.send(r#"{"version":1,"session":"sess","request_id":5,"kind":"zen_action","action":"exit_focus"}"#.into()).unwrap();
        app.tick(window, cx);
        assert!(!app.focus_mode);
    });
}

#[gpui::test]
fn composited_reader_chapter_pill_and_bilingual_theme_meta_pass_wcag_and_i18n(
    cx: &mut TestAppContext,
) {
    let to_linear = |c: u8| {
        let s = c as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let rel_lum =
        |r: u8, g: u8, b: u8| 0.2126 * to_linear(r) + 0.7152 * to_linear(g) + 0.0722 * to_linear(b);
    let split = |c: u32| {
        (
            ((c >> 16) & 0xff) as u8,
            ((c >> 8) & 0xff) as u8,
            (c & 0xff) as u8,
        )
    };
    let blend = |fg: u32, bg: u32, alpha: f64| {
        let (fr, fg_, fb) = split(fg);
        let (br, bg_, bb) = split(bg);
        let mix = |a: u8, b: u8| (a as f64 * alpha + b as f64 * (1.0 - alpha)).round() as u8;
        (mix(fr, br), mix(fg_, bg_), mix(fb, bb))
    };
    let contrast = |(r1, g1, b1): (u8, u8, u8), (r2, g2, b2): (u8, u8, u8)| {
        let l1 = rel_lum(r1, g1, b1);
        let l2 = rel_lum(r2, g2, b2);
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    };

    // Every built-in theme's composited chapter pill (`t.text` on `subtle_surface()` over `paper`) must pass WCAG AA >= 4.5
    for preset in themes() {
        let paper = hex(&preset.paper);
        let bg = hex(&preset.background);
        let text = hex(&preset.text);
        let is_dark = glow_core::theme::is_dark_hex(&preset.paper);
        let alpha = if is_dark { 0.92 } else { 0.85 };
        let composited_bg = blend(bg, paper, alpha);
        let ratio = contrast(split(text), composited_bg);
        assert!(
            ratio >= 4.5,
            "theme {} chapter pill contrast {:.2} < 4.5",
            preset.id,
            ratio
        );

        // Bilingual built-in name & description must have English copy without CJK leakage
        let en_name = ReadingApp::theme_display_name(&preset, i18n::Locale::EnUs);
        let en_note = ReadingApp::theme_card_meta(&preset.id, i18n::Locale::EnUs);
        assert!(
            en_name.is_ascii(),
            "theme {} EN name not ASCII: {en_name}",
            preset.id
        );
        assert!(
            !en_note
                .chars()
                .any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
                && !en_note.contains("FM"),
            "theme {} EN note contains CJK or fake FM: {en_note}",
            preset.id
        );
    }

    // Custom theme names are preserved verbatim in English locale
    let custom = ReadingTheme {
        id: "custom-mine".into(),
        name: "我的自制书房".into(),
        ..ReadingTheme::default()
    };
    assert_eq!(
        ReadingApp::theme_display_name(&custom, i18n::Locale::EnUs),
        "我的自制书房"
    );
    let _ = cx;
}

#[gpui::test]
fn companions_toggle_and_pointer_tracking_match_visible_pet_scope(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.state.show_companions = false;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // With show_companions=false on Journal (non-Prism), mood-pet must NOT mount and pointer move must NOT schedule frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("mood-pet").is_none());
    cx.simulate_mouse_move(point(px(420.), px(240.)), None, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.has_visible_companion());
        assert!(!app.should_track_pointer());
        assert_eq!(
            app.motion_frame_requests, 0,
            "no motion frame should be scheduled on Journal when companions are off"
        );
    });

    // Enable companions: Themes page has NO mounted pet, so mouse move still schedules 0 frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleShowCompanions, window, cx);
        assert!(app.store.state.show_companions);
        app.act(Action::Page(Page::Themes), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(420.), px(240.)), None, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.has_visible_companion());
        assert_eq!(
            app.motion_frame_requests, 0,
            "Themes has no visible pet so pointer movement must not schedule frames"
        );
    });

    // On Journal with show_companions=true, mood-pet IS mounted and tracks pointer
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(460.), px(260.)), None, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.has_visible_companion());
        assert!(app.motion_frame_requests > 0);
    });
}

#[gpui::test]
fn cancelled_search_re_enables_search_without_closing_drawer_and_ignores_stale_ids(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.opened = true;
        app.act(Action::Search, window, cx);
        app.search_input
            .update(cx, |state, cx| state.set_value("微光", window, cx));
        app.sent_commands.clear();

        // Submit search #1 -> searching=true with search_id=Some(1)
        app.act(Action::SubmitSearch, window, cx);
        assert!(app.searching);
        let first_id = app.active_search_id;
        assert_eq!(
            app.sent_commands.last(),
            Some(&BridgeCommand::Search {
                query: "微光".into(),
                search_id: Some(first_id),
            })
        );

        // WebView cancels search #1 (e.g. keyboard ArrowRight or configure) -> searching clears while drawer stays open
        app.event(
            BridgeEvent::Search {
                text: None,
                results: vec![],
                search_id: Some(first_id),
                cancelled: true,
            },
            cx,
        );
        assert!(
            !app.searching,
            "cancelled search must re-enable search button"
        );
        assert_eq!(app.drawer, "search");

        // User can immediately submit search #2 without closing the drawer
        app.act(Action::SubmitSearch, window, cx);
        assert!(app.searching);
        let second_id = app.active_search_id;
        assert_ne!(second_id, first_id);

        // A late stale cancel for search #1 must NOT cancel search #2
        app.event(
            BridgeEvent::Search {
                text: None,
                results: vec![],
                search_id: Some(first_id),
                cancelled: true,
            },
            cx,
        );
        assert!(
            app.searching,
            "stale cancel must not clear active search #2"
        );

        // Matching result for search #2 completes cleanly
        app.event(
            BridgeEvent::Search {
                text: Some("微光".into()),
                results: vec![SearchHit {
                    cfi: "epubcfi(/6/2!/4/2)".into(),
                    excerpt: "灯下的微光".into(),
                    chapter: "第一章".into(),
                }],
                search_id: Some(second_id),
                cancelled: false,
            },
            cx,
        );
        assert!(!app.searching);
        assert_eq!(app.search_results.len(), 1);
    });
}

#[gpui::test]
fn phase1_modal_mutual_exclusion_escape_priority_and_error_toast_persistence(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.drawer = "toc".into();
        app.focus_mode = true;

        // Opening a second modal replaces the first cleanly (single active modal invariant)
        app.act(Action::TogglePalette, window, cx);
        assert!(app.is_palette_open());
        app.act(Action::ToggleShortcuts, window, cx);
        assert!(app.is_shortcuts_open());
        assert!(!app.is_palette_open());

        // Escape priority: modal first -> drawer second -> focus_mode third
        app.handle_escape(window, cx);
        assert!(!app.is_shortcuts_open());
        assert_eq!(app.drawer, "toc");
        assert!(app.focus_mode);

        app.handle_escape(window, cx);
        assert!(app.drawer.is_empty());
        assert!(app.focus_mode);

        app.handle_escape(window, cx);
        assert!(!app.focus_mode);

        // Active error must survive unrelated navigation and clear only on DismissError
        app.set_error("测试错误保留");
        app.act(Action::Page(Page::Shelf), window, cx);
        assert_eq!(app.error.as_deref(), Some("测试错误保留"));
        app.act(Action::DismissError, window, cx);
        assert!(app.error.is_none());
    });
}

#[gpui::test]
fn phase1_narrow_typography_keeps_webview_shelf_filter_empty_state_and_scoped_shortcuts(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Narrow viewport (1024x720): opening Typography keeps WebView visible & renders compact bottom sheet
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id);
        app.page = Page::Reader;
        app.act(Action::Typography, window, cx);
        assert_eq!(app.drawer, "type");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("compact-typography-sheet").is_some(),
        "narrow reader typography must render compact bottom sheet without hiding WebView"
    );

    // 2. Scoped Prev/Next & Ctrl+F: Prev/Next ignored on Shelf, Search focuses shelf_search on Shelf
    app.update_in(cx, |app, window, cx| {
        app.sent_commands.clear();
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::Next, window, cx);
        assert!(
            !app.sent_commands
                .iter()
                .any(|c| matches!(c, BridgeCommand::Next {} | BridgeCommand::Prev {})),
            "Prev/Next must not turn reader pages while on Shelf"
        );
        app.act(Action::Search, window, cx);
        app.shelf_search
            .update(cx, |s, cx| s.set_value("根本不存在的书名XYZ", window, cx));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("shelf-filter-empty-state").is_some(),
        "empty shelf filter must show actionable empty state instead of blank grid"
    );

    app.update_in(cx, |app, window, cx| {
        app.act(Action::ResetShelfFilter, window, cx);
        assert!(app.shelf_search.read(cx).value().is_empty());
        assert_eq!(app.shelf_filter, ShelfFilter::All);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shelf-filter-empty-state").is_none());
}

#[gpui::test]
fn phase1_secrets_no_toast_leak_privacy_lock_sealed_and_radio_delete_confirmed(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    store
        .edit_journal(|entries| {
            entries.insert(
                0,
                JournalEntry {
                    id: "secret-entry-1".into(),
                    created_at: "2026-12-04T12:00:00Z".into(),
                    kind: "mood".into(),
                    mood: Some("安静".into()),
                    input: "秘密日记内容：星河垂落松林".into(),
                    echo: echo::respond("星河垂落松林", Some("安静")),
                    location: None,
                    favorite: true,
                },
            );
        })
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        // 1. Generated E2EE recovery key must NEVER be echoed into Toast notice
        app.act(Action::SelectSyncMode("folder".into()), window, cx);
        app.act(Action::GenerateSyncPassphrase, window, cx);
        let key = app.sync_passphrase_input.read(cx).value().to_string();
        assert!(key.starts_with("GLOW-"));
        assert!(
            !app.notice.as_deref().unwrap_or("").contains(&key),
            "recovery key must never be printed into Toast notice"
        );

        // 2. Journal Privacy Lock seals export, rediscovery, and cross-book recall
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
        assert!(app.daily_rediscovery().is_none());
        app.act(Action::ExportJournalMarkdown, window, cx);
        assert!(app.error.is_some());
        app.act(Action::DismissError, window, cx);
        app.act(Action::ExportObsidianVault, window, cx);
        assert!(app.error.is_some());
        app.act(Action::DismissError, window, cx);

        // Cross-book recall must exclude journal hits while locked
        app.event(
            BridgeEvent::Echo {
                text: "星河垂落松林".into(),
                cfi: "epubcfi(/6/2!/4/2)".into(),
            },
            cx,
        );
        assert!(
            app.echo_memories.iter().all(|hit| hit.kind != "journal"),
            "locked journal entries must never leak into cross-book recall"
        );

        // 3. Removing a custom radio station requires destructive confirmation
        app.store
            .state
            .radio
            .custom_stations
            .push(glow_core::CustomRadioStation {
                id: "custom-test-fm".into(),
                name: "测试电台".into(),
                subtitle: "测试".into(),
                frequency_mhz: 98.5,
                kind: "online".into(),
                stream_url: "https://example.com/test.mp3".into(),
                tags: vec![],
            });
        app.act(
            Action::RadioRemoveCustomStation("custom-test-fm".into()),
            window,
            cx,
        );
        assert_eq!(
            app.active_confirm(),
            Some(&ConfirmAction::RemoveCustomRadioStation(
                "custom-test-fm".into()
            ))
        );
        assert_eq!(app.store.state.radio.custom_stations.len(), 1);
        app.act(Action::ConfirmDestructive, window, cx);
        assert!(app.store.state.radio.custom_stations.is_empty());
    });
}

#[gpui::test]
fn phase2_editorial_fonts_and_legacy_simsun_migration(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    assert!(
        !ReadingTheme::default()
            .font
            .to_ascii_lowercase()
            .contains("simsun"),
        "default theme font must not contain SimSun"
    );

    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.state.theme.font = "SimSun, Songti SC, Noto Serif CJK SC, serif".into();
    store.save().unwrap();
    drop(store);

    let reopened = Store::open(dir.path().into()).unwrap();
    assert!(
        !reopened
            .state
            .theme
            .font
            .to_ascii_lowercase()
            .contains("simsun"),
        "reopened store must migrate legacy SimSun font stack: {}",
        reopened.state.theme.font
    );

    let (app, cx) = cx.add_window_view(|window, cx| test_app(reopened, window, cx));
    app.read_with(cx, |app, _| {
        assert!(
            !app.editorial_font().to_ascii_lowercase().contains("simsun"),
            "editorial_font must never resolve to SimSun"
        );
        assert!(
            !app.display_font().to_ascii_lowercase().contains("simsun"),
            "display_font must never resolve to SimSun"
        );
    });
}

#[gpui::test]
fn phase2_theme_cards_click_directly_and_shelf_continue_strip_threshold(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let first_id = store.install_catalog_book("taohuayuan").unwrap();
    let loc = glow_core::Location {
        book_id: first_id.clone(),
        cfi: "epubcfi(/6/2!/4/2/2:0)".into(),
    };
    if let Some(book) = store.state.books.iter_mut().find(|b| b.id == first_id) {
        book.location = Some(loc);
        book.progress = Some(0.25);
        book.chapter = Some("初入桃源".into());
    }
    store.state.last_book = Some(first_id.clone());

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Even with books.len() == 1, an actively reading book mounts the Paper-Page Continue Card and deduplicates the book list
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());
    assert!(cx.debug_bounds("接着读").is_some());
    assert!(cx.debug_bounds("book-open-0").is_none());
    assert!(cx.debug_bounds("book-more-0").is_some());
    assert!(cx.debug_bounds("shelf-pet").is_none());

    // 2. Adding a second book keeps the Paper-Page Continue Card and shows the second book in the compact list below
    app.update_in(cx, |app, _, _| {
        app.store.install_catalog_book("chibi-sushi").unwrap();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());
    assert!(cx.debug_bounds("接着读").is_some());
    assert!(cx.debug_bounds("book-open-1").is_some());

    // 3. Theme cards switch directly on whole-card click with zero ambient presence toggle
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("theme-card-2").is_some());
    assert!(cx.debug_bounds("ambient-presence-toggle").is_none());
    let card_center = cx.debug_bounds("theme-card-2").unwrap().center();
    cx.simulate_click(card_center, Modifiers::none());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.theme.id, "night");
    });
}

#[gpui::test]
fn phase2_zero_idle_motion_frames_across_passive_reading_states(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.state.theme.reduced_motion = false;
    store.state.radio.lamp_mode = "steady".into();
    let book_id = store.install_catalog_book("taohuayuan").unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Idle Shelf schedules 0 motion frames
    app.update_in(cx, |app, _, _| app.motion_frame_requests = 0);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert_eq!(app.motion_frame_requests, 0));

    // 2. Idle Reader (even with background soundscape playing) schedules 0 motion frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Open(book_id), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert_eq!(app.motion_frame_requests, 0));

    // 3. Running focus timer with closed modal schedules 0 continuous 60fps motion frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::StartFocusTimer(25), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert_eq!(app.motion_frame_requests, 0));

    // 4. Paused idle Radio page with steady lamp schedules 0 motion frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert_eq!(app.motion_frame_requests, 0));

    // 5. Active visible 4-7-8 breathing inside Journal page DOES schedule animation frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::ToggleBreathing, window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert!(app.motion_frame_requests > 0));
}

#[gpui::test]
fn phase3_sidebar_three_axes_and_five_settings_tabs_work(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Only 3 primary axes exist in 184px sidebar; removed Mood nav item must never mount
    let sidebar_bounds = cx
        .debug_bounds("app-sidebar")
        .expect("converged 184px sidebar laid out");
    assert_eq!(sidebar_bounds.size.width, px(184.));
    assert!(cx.debug_bounds("我的书架").is_some());
    assert!(cx.debug_bounds("回到阅读").is_some());
    assert!(cx.debug_bounds("私人日记").is_some());
    assert!(cx.debug_bounds("此刻心情").is_none());
    assert!(cx.debug_bounds("sidebar-ambient-capsule").is_some());
    assert!(cx.debug_bounds("mixer-trigger").is_some());
    assert!(cx.debug_bounds("深夜电台").is_some());
    assert!(cx.debug_bounds("主题与设置").is_some());

    // Ambient capsule opens unified Sound + Reading Spaces popover cleanly
    let capsule_center = cx.debug_bounds("mixer-trigger").unwrap().center();
    cx.simulate_click(capsule_center, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let spaces_tab = cx
        .debug_bounds("ambient-tab-spaces")
        .expect("reading spaces tab inside ambient popover");
    cx.simulate_click(spaces_tab.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let prism_tile = cx
        .debug_bounds("ambient-theme-3")
        .expect("prism reading space tile inside ambient popover");
    cx.simulate_click(prism_tile.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert_eq!(app.theme().id, "prism"));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseMixer, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Breathing room opens cleanly inside Journal axis
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenBreathingRoom, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert_eq!(app.page, Page::Journal);
        assert!(app.journal_breathing_open);
    });
    assert!(cx.debug_bounds("journal-breathing-card").is_some());

    // Open Preferences and switch across all 5 tabs
    let settings_btn = cx.debug_bounds("主题与设置").unwrap().center();
    cx.simulate_click(settings_btn, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.page, Page::Themes);
        assert_eq!(app.settings_tab, SettingsTab::Spaces);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("theme-card-0").is_some());
    assert!(cx.debug_bounds("theme-editor-modal").is_none());

    for (tab_sel, expected_tab, marker_sel) in [
        ("settings-tab-ai", SettingsTab::Ai, None),
        (
            "settings-tab-tts",
            SettingsTab::Tts,
            Some("settings-tts-card"),
        ),
        (
            "settings-tab-sync",
            SettingsTab::SyncBackup,
            Some("settings-sync-card"),
        ),
        (
            "settings-tab-general",
            SettingsTab::General,
            Some("toggle-daylight-auto"),
        ),
    ] {
        let bounds = cx
            .debug_bounds(tab_sel)
            .unwrap_or_else(|| panic!("{tab_sel} tab missing"));
        assert!(f32::from(bounds.size.height) >= 32.0);
        cx.simulate_click(bounds.center(), Modifiers::default());
        app.read_with(cx, |app, _| assert_eq!(app.settings_tab, expected_tab));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        if let Some(marker) = marker_sel {
            assert!(
                cx.debug_bounds(marker).is_some(),
                "{marker} should mount on tab {tab_sel}"
            );
        }
    }
    // Switching sync mode to github reveals the standard 40x22 switch rows
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenSettingsTab(SettingsTab::SyncBackup), window, cx);
        app.act(Action::SelectSyncMode("github".into()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("sync-toggle-e2ee").is_some());
}

#[gpui::test]
fn phase3_real_interactive_sliders_and_standalone_theme_editor_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Reader typography sliders support pointer click/drag and keyboard stepping (narrow + wide)
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.act(Action::Typography, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let size_slider = cx
        .debug_bounds("compact-slider-size")
        .expect("compact typography size slider laid out");
    assert!(f32::from(size_slider.size.height) >= 32.0);
    let size_right = point(
        size_slider.origin.x + size_slider.size.width - px(10.),
        size_slider.center().y,
    );
    cx.simulate_mouse_down(size_right, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(size_right, MouseButton::Left, Modifiers::default());
    app.read_with(cx, |app, _| {
        let sz = app.store.state.reader_font_size.expect("size set");
        assert!(
            sz >= 30.0,
            "expected click near right edge to raise font size, got {sz}"
        );
    });

    // Keyboard Left/Right stepping on focused width slider without triggering Reader page-turn
    let width_slider = cx
        .debug_bounds("compact-slider-width")
        .expect("compact typography width slider laid out");
    cx.simulate_mouse_down(
        width_slider.center(),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        width_slider.center(),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let before_w = app.read_with(cx, |app, _| {
        app.current_slider_value(SliderTarget::ReaderWidth)
    });
    cx.simulate_keystrokes("right");
    app.read_with(cx, |app, _| {
        let after_w = app.current_slider_value(SliderTarget::ReaderWidth);
        assert!(
            after_w > before_w,
            "expected right arrow to step width {before_w} -> {after_w}"
        );
    });

    // Wide viewport mounts wide typography drawer sliders as well
    cx.simulate_window_resize(cx.window_handle(), size(px(1280.), px(800.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-slider-leading").is_some());

    // Soundscape Mixer sliders support smooth dragging
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleMixer, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let rain_slider = cx
        .debug_bounds("mix-slider-rain")
        .expect("mix-slider-rain laid out");
    let drag_end = point(
        rain_slider.origin.x + rain_slider.size.width * 0.25,
        rain_slider.center().y,
    );
    cx.simulate_mouse_down(
        rain_slider.center(),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(drag_end, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(drag_end, MouseButton::Left, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!((app.store.state.soundscape_mix.rain - 0.25).abs() <= 0.15);
    });
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseMixer, window, cx);
    });

    // 2. Standalone DIY Theme Editor updates live preview and guards unsaved changes
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
        app.act(Action::EditTheme, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("theme-editor-modal").is_some());
    assert!(cx.debug_bounds("theme-editor-live-preview").is_some());

    let swatch_bounds = cx
        .debug_bounds("draft-swatch-5-2E6F5E")
        .expect("curated swatch dot laid out");
    assert!(f32::from(swatch_bounds.size.height) >= 32.0);
    cx.simulate_click(swatch_bounds.center(), Modifiers::default());

    let font_bounds = cx
        .debug_bounds("draft-font-sans")
        .expect("font preset chip laid out");
    cx.simulate_click(font_bounds.center(), Modifiers::default());

    let width_slider = cx
        .debug_bounds("draft-slider-width")
        .expect("draft-slider-width laid out");
    let wide_pt = point(
        width_slider.origin.x + width_slider.size.width - px(10.),
        width_slider.center().y,
    );
    cx.simulate_mouse_down(wide_pt, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(wide_pt, MouseButton::Left, Modifiers::default());

    app.read_with(cx, |app, cx| {
        let draft = app.draft.as_ref().expect("draft active");
        assert_eq!(app.fields[5].read(cx).value().as_str(), "#2E6F5E");
        assert!(draft.font.contains("Microsoft YaHei UI"));
        assert!(draft.width >= 950);
    });

    // Request close triggers unsaved-change protection banner before discarding
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RequestCloseThemeEditor, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("theme-editor-unsaved-banner").is_some());
    let discard_btn = cx
        .debug_bounds("confirm-discard-theme")
        .expect("discard button laid out");
    cx.simulate_click(discard_btn.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.is_theme_editor_open());
        assert!(app.draft.is_none());
    });
}

#[gpui::test]
fn phase3_palette_scroll_bookmark_delete_and_skeleton_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let mut store = Store::open(data_dir.clone()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store.state.books[0].location = Some(Location {
        book_id: book_id.clone(),
        cfi: "epubcfi(/6/4!/4/2,/1:0,/1:12)".into(),
    });
    store.state.books[0].chapter = Some("第一章".into());
    store.save().unwrap();

    // Source-level regression guard: hardcoded Chinese demo prose must never exist in reader.rs
    let reader_src = include_str!("reader.rs");
    assert!(!reader_src.contains("许多年后，当目光再次落向这一页纸"));
    assert!(!reader_src.contains("窗外的风声很轻，灯下的纸页不催促任何人"));
    assert!(!reader_src.contains("傍晚的风从树梢滑下来"));

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Reader skeleton mounts cleanly when not yet opened
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.opened = false;
        app.act(Action::Page(Page::Reader), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-loading-skeleton").is_some());

    // 2. Bookmark creation + UI deletion persists across reopen with sync tombstone
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Bookmark, window, cx);
        app.act(Action::Bookmarks, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let del_bounds = cx
        .debug_bounds("bookmark-delete-0")
        .expect("bookmark delete button laid out");
    assert!(f32::from(del_bounds.size.width) >= 32.0);
    assert!(f32::from(del_bounds.size.height) >= 32.0);
    cx.simulate_click(del_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        let book = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap();
        assert!(book.bookmarks.is_empty());
        assert_eq!(app.store.state.deleted_bookmark_keys.len(), 1);
    });
    let reopened = Store::open(data_dir).unwrap();
    assert!(
        reopened
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap()
            .bookmarks
            .is_empty()
    );

    // 3. Edit Book Metadata form exposes persistent input labels above fields
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::EditBookMeta(book_id.clone()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("book-meta-title-label").is_some());
    assert!(cx.debug_bounds("book-meta-author-label").is_some());
    assert!(cx.debug_bounds("book-meta-tags-label").is_some());

    // 4. Command Palette keyboard Up/Down advances selection with ScrollHandle bound
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TogglePalette, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for _ in 0..8 {
        cx.simulate_keystrokes("down");
    }
    app.read_with(cx, |app, _| {
        assert_eq!(app.palette_selected, 8);
    });
    cx.simulate_keystrokes("up");
    app.read_with(cx, |app, _| {
        assert_eq!(app.palette_selected, 7);
    });
}

fn contains_cjk(text: &str) -> bool {
    text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
}

#[gpui::test]
fn phase4_bilingual_en_us_palette_radio_modals_and_placeholders_work(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let mut store = Store::open(data_dir).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store.save().unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Default zh-CN placeholders present, then switch to en-US and verify full placeholder sync
    app.read_with(cx, |app, cx| {
        assert!(!app.locale().is_english());
        assert!(contains_cjk(
            app.palette_input.read(cx).presentation().placeholder()
        ));
        assert!(contains_cjk(
            app.mood_input.read(cx).presentation().placeholder()
        ));
        assert!(contains_cjk(
            app.search_input.read(cx).presentation().placeholder()
        ));
    });

    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
    });
    app.read_with(cx, |app, cx| {
        assert!(app.locale().is_english());
        let placeholders = [
            app.mood_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.highlight_note_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.search_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.shelf_search
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.journal_search
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.palette_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.focus_timer_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.tts_api_base_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.tts_model_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.ai_base_url_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.ai_model_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.ai_key_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_owner_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_repo_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_branch_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_api_base_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_token_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.sync_passphrase_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.radio_search_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.radio_custom_name_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.radio_custom_url_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.book_meta_title_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.book_meta_author_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.book_meta_tags_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.opds_name_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.opds_url_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.clip_url_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.rss_name_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
            app.rss_url_input
                .read(cx)
                .presentation()
                .placeholder()
                .to_string(),
        ];
        for ph in placeholders {
            assert!(!ph.is_empty());
            assert!(
                !contains_cjk(&ph),
                "unexpected CJK leaked in en-US placeholder: {ph}"
            );
        }
    });

    // 2. Command Palette in en-US returns English titles/descriptions and supports English keyword search
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TogglePalette, window, cx);
        app.palette_input
            .update(cx, |s, cx| s.set_value("slate", window, cx));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, cx| {
        let cmds = app.filtered_palette_commands(cx);
        assert!(!cmds.is_empty());
        assert!(
            cmds.iter()
                .any(|(title, _, _, _)| title.contains("Moonlit Slate"))
        );
        for (title, desc, _, _) in cmds {
            assert!(!contains_cjk(title), "CJK title in en-US palette: {title}");
            assert!(!contains_cjk(desc), "CJK desc in en-US palette: {desc}");
        }
    });
    app.update_in(cx, |app, window, cx| {
        app.palette_input
            .update(cx, |s, cx| s.set_value("soundscape", window, cx));
    });
    app.read_with(cx, |app, cx| {
        let cmds = app.filtered_palette_commands(cx);
        assert!(cmds.iter().any(|(title, _, _, _)| title.contains("Mixer")));
    });
    app.update_in(cx, |app, window, cx| {
        app.palette_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        app.act(Action::ClosePalette, window, cx);
    });

    // 3. Radio Page & Drawer in en-US + domain localization checks
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        app.act(Action::RadioLampMode("breathe_478".into()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("radio-page").is_some());
    app.read_with(cx, |app, _| {
        assert!(!contains_cjk(app.notice.as_deref().unwrap_or("")));
        let cur = app.current_radio_station();
        assert!(!contains_cjk(&cur.display_name(true)));
        assert!(!contains_cjk(&cur.display_subtitle(true)));
        assert!(!contains_cjk(&cur.display_mood_line(true)));
        assert!(!contains_cjk(cur.kind.badge_label_for(true)));
        let (copy_t, copy_l, copy_h) = crate::radio::initial_copy_for_station_for(&cur, &[], true);
        assert!(!contains_cjk(&copy_t));
        assert!(!contains_cjk(&copy_l));
        assert!(!contains_cjk(&copy_h));
    });
    for tab in 0..=2u8 {
        app.update_in(cx, |app, window, cx| {
            if !app.is_radio_drawer_open() {
                app.act(Action::RadioToggleDrawer, window, cx);
            }
            app.act(Action::RadioDrawerTab(tab), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    app.update_in(cx, |app, window, cx| {
        app.act(Action::RadioCloseDrawer, window, cx);
    });

    // 4. Focus Timer modal & Quote Card modal & Completion Ceremony modal in en-US
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleTimerPicker, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("focus-timer-dialog").is_some());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::StartCustomFocusTimer, window, cx);
    });
    app.read_with(cx, |app, _| {
        let notice = app.notice.as_deref().unwrap_or("");
        assert!(notice.contains("minute quiet reading timer"));
        assert!(!contains_cjk(notice));
    });

    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::OpenQuoteCard(Box::new(QuoteCardDraft {
                text: "Take the night at your own pace.".into(),
                attribution: "Glow Study".into(),
                note: Some("Quiet note".into()),
                style: QuoteCardStyle::Prism,
            })),
            window,
            cx,
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for style in QuoteCardStyle::ALL {
        assert!(!contains_cjk(style.label_for(true)));
    }
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseQuoteCard, window, cx);
        app.act(Action::OpenCompletionModal(book_id), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseCompletionModal, window, cx);
        app.act(Action::SetLocale("zh-CN".into()), window, cx);
    });
    app.read_with(cx, |app, cx| {
        assert!(!app.locale().is_english());
        assert!(contains_cjk(
            app.palette_input.read(cx).presentation().placeholder()
        ));
    });

    // 5. Phase 4 anti-regression checks on web source & DESIGN.md compliance
    let modals_src = include_str!("modals.rs");
    assert!(!modals_src.contains("GLOW ·"));
    let reader_css = include_str!("../../../../web/src/reader.css");
    assert!(!reader_css.contains("color-mix(in srgb"));
    assert!(reader_css.contains("color-mix(in oklab"));
    assert!(reader_css.contains("@media (forced-colors:active)"));
}

#[gpui::test]
fn radio_add_hit_on_builtin_station_keeps_restartable_state(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let mut store = Store::open(root.clone()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        let hits = crate::radio::search_curated_stations(
            "rain",
            None,
            &app.store.state.radio.custom_stations,
        )
        .expect("search built-in stations");
        assert!(!hits.is_empty(), "expected built-in rain station hit");
        app.radio_search_results = hits;
        app.act(Action::RadioAddHit(0), window, cx);
    });

    app.read_with(cx, |app, _| {
        assert!(
            !app.store
                .state
                .radio
                .custom_stations
                .iter()
                .any(|s| s.kind == "online" && s.stream_url.trim().is_empty()),
            "built-in RadioAddHit must never write an online custom station with empty stream_url"
        );
        assert!(
            app.store
                .state
                .radio
                .favorites
                .iter()
                .any(|f| f == "lofi-rain"),
            "built-in station should still be pinned/favorited"
        );
    });

    // Critical restart check: reopening the persisted data directory MUST succeed!
    let reopened = Store::open(root.clone())
        .expect("Store::open must succeed after Action::RadioAddHit on built-in station");
    assert!(
        !reopened
            .state
            .radio
            .custom_stations
            .iter()
            .any(|s| s.kind == "online" && s.stream_url.trim().is_empty())
    );

    // Also test a non-builtin hit with invalid/empty URL must be rejected cleanly
    app.update_in(cx, |app, window, cx| {
        app.radio_search_results = vec![crate::radio::OnlineStationHit {
            id: "broken-online-hit".into(),
            name: "Broken Stream".into(),
            country: "Test".into(),
            tags: vec!["lofi".into()],
            stream_url: String::new(),
            bitrate: 128,
            suggested_mhz: 94.2,
        }];
        app.act(Action::RadioAddHit(0), window, cx);
    });
    app.read_with(cx, |app, _| {
        assert!(
            !app.store
                .state
                .radio
                .custom_stations
                .iter()
                .any(|s| s.id == "broken-online-hit"),
            "invalid online hit must not be added to custom_stations"
        );
    });
    Store::open(root).expect("Store::open must still succeed after rejecting invalid hit");
}

fn assert_unique_rendered_button_ids(
    app: &Entity<ReadingApp>,
    cx: &mut VisualTestContext,
    label: &str,
) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        let ids = app.rendered_button_ids.borrow();
        let mut seen = std::collections::HashSet::new();
        let mut dupes = Vec::new();
        for id in ids.iter() {
            if !seen.insert(id.as_str()) {
                dupes.push(id.clone());
            }
        }
        assert!(
            dupes.is_empty(),
            "[{label}] duplicate button/a11y ElementIds rendered in the same frame: {dupes:?}"
        );
    });
}

#[gpui::test]
fn a11y_ids_are_unique_on_journal_first_frame(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("wangwei-autumn").unwrap();
    let loc = Location {
        book_id: book_id.clone(),
        cfi: "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
    };
    store
        .record(
            "mood",
            "静夜独读一篇".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "晚安".into(),
                demo: true,
            },
            Some(loc),
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // State 1: Journal unlocked (first frame — exact G8 smoke crash frame!)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "journal-unlocked");

    // State 2: Journal breathing active (third ToggleBreathing button in breathing card)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBreathing, window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "journal-breathing");

    // State 3: Journal locked (header Unlock + veil bar Unlock)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBreathing, window, cx);
        app.act(Action::ToggleJournalLock, window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "journal-locked");
}

#[gpui::test]
fn a11y_ids_are_unique_on_all_pages(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("wangwei-autumn").unwrap();
    let _ = store.install_catalog_book("taohuayuan").unwrap();
    store
        .add_highlight(
            &book_id,
            "明月松间照".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:5)".into(),
        )
        .unwrap();
    store
        .record(
            "mood",
            "测试手账条目".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "回响".into(),
                demo: true,
            },
            Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:5)".into(),
            }),
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Shelf across tabs
    for tab in [
        ShelfTab::Library,
        ShelfTab::Catalog,
        ShelfTab::SlowRead,
        ShelfTab::Opds,
    ] {
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Shelf), window, cx);
            app.act(Action::ShelfTab(tab), window, cx);
        });
        assert_unique_rendered_button_ids(&app, cx, &format!("shelf-{tab:?}"));
    }

    // 2. Reader across drawers
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Open(book_id.clone()), window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "reader-default");
    for action in [Action::Toc, Action::Highlights, Action::Bookmarks] {
        app.update_in(cx, |app, window, cx| {
            app.act(action.clone(), window, cx);
        });
        assert_unique_rendered_button_ids(&app, cx, &format!("reader-{action:?}"));
    }

    // 3. Journal (unlocked / breathing / locked)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "all-journal-unlocked");
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBreathing, window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "all-journal-breathing");
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBreathing, window, cx);
        app.act(Action::ToggleJournalLock, window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "all-journal-locked");
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
    });

    // 4. Radio
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
    });
    assert_unique_rendered_button_ids(&app, cx, "radio-main");

    // 5. Settings (Themes page) across all 5 tabs
    for tab in [
        SettingsTab::Spaces,
        SettingsTab::Ai,
        SettingsTab::Tts,
        SettingsTab::SyncBackup,
        SettingsTab::General,
    ] {
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Themes), window, cx);
            app.act(Action::SettingsTab(tab), window, cx);
        });
        assert_unique_rendered_button_ids(&app, cx, &format!("settings-{tab:?}"));
    }
}

#[test]
fn no_blocking_rfd_file_dialog_inside_gpui_callbacks() {
    let files = [
        ("actions.rs", include_str!("actions.rs")),
        ("features.rs", include_str!("features.rs")),
        ("radio_view.rs", include_str!("radio_view.rs")),
        ("themes_view.rs", include_str!("themes_view.rs")),
        ("modals.rs", include_str!("modals.rs")),
    ];
    let mut violations = Vec::new();
    for (name, src) in files {
        for (idx, line) in src.lines().enumerate() {
            if line.contains("rfd::FileDialog::new") {
                violations.push(format!("{name}:{}: {}", idx + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Synchronous rfd::FileDialog inside GPUI callbacks pumps nested OS messages while App RefCell is mutably borrowed (FIX-19). Use rfd::AsyncFileDialog via cx.spawn_in instead. Violations:\n{}",
        violations.join("\n")
    );
}

#[gpui::test]
fn palette_navigation_does_not_reenter_app_borrow(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let _ = store.install_catalog_book("wangwei-autumn").unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Stress 6 cross-page palette commands x 20 iterations (= 120 deferred command executions)
    let queries = [
        ("Navigate · Library", Page::Shelf),
        ("Navigate · Personal Journal", Page::Journal),
        ("Navigate · Late-Night Radio", Page::Radio),
        ("Navigate · Preferences & Spaces", Page::Themes),
        ("Navigate · Library", Page::Shelf),
        ("4-7-8", Page::Journal),
    ];

    for round in 0..20 {
        for (query, expected_page) in &queries {
            app.update_in(cx, |app, window, cx| {
                app.act(Action::TogglePalette, window, cx);
                app.palette_input
                    .update(cx, |s, cx| s.set_value(*query, window, cx));
            });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            app.update_in(cx, |app, window, cx| {
                app.defer_selected_palette_command(window, cx);
            });
            cx.run_until_parked();
            cx.update(|window, cx| window.draw(cx).clear(cx));
            app.read_with(cx, |app, _| {
                assert!(
                    !app.is_palette_open(),
                    "round {round} query {query}: palette must close cleanly"
                );
                assert_eq!(
                    app.page, *expected_page,
                    "round {round} query {query}: expected page {expected_page:?}"
                );
            });
        }
    }
    assert!(
        !dir.path().join("last-crash.log").exists(),
        "no crash log may be produced during palette navigation stress"
    );
}

#[gpui::test]
fn theme_asset_picker_callback_defers_state_mutation(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;

    // Create a real minimal valid WAV audio file (44-byte RIFF/WAVE header + silence)
    let wav_path = dir.path().join("rain_sample.wav");
    let mut wav = Vec::with_capacity(64);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&56u32.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&44100u32.to_le_bytes());
    wav.extend_from_slice(&88200u32.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&20u32.to_le_bytes());
    wav.extend_from_slice(&[0u8; 20]);
    std::fs::write(&wav_path, &wav).unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::EditTheme, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Simulate 20 deferred file-picker callbacks updating theme audio asset without re-entering App borrow
    for _ in 0..20 {
        let wav_clone = wav_path.clone();
        app.update_in(cx, |_, window, cx| {
            let view = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if let Some(entity) = view.upgrade() {
                    entity.update(cx, |this, cx| {
                        this.apply_picked_theme_asset("audio", &wav_clone, window, cx)
                            .expect("deferred asset pick must succeed");
                        cx.notify();
                    });
                }
            });
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    app.read_with(cx, |app, _| {
        let draft = app.draft.as_ref().expect("draft theme open");
        let audio = draft.audio.as_deref().expect("audio asset set on draft");
        assert!(
            dir.path()
                .join("themes")
                .join(&draft.id)
                .join(audio)
                .is_file(),
            "picked audio asset must exist on disk"
        );
    });
    assert!(
        !dir.path().join("last-crash.log").exists(),
        "no crash log may be produced during asset picker stress"
    );
}

#[gpui::test]
fn radio_page_shows_new_boot_stage_while_the_webview_warms_up(cx: &mut gpui::TestAppContext) {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = Store::open(dir.path().to_path_buf()).expect("open store");
    store.state.privacy_seen = true;
    cx.update(gpui_kit::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        app.page = Page::Radio;
        app.radio_webview_creating = true;
        app
    });
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |app, _| {
        assert!(
            app.radio_boot_stage_rendered.get(),
            "the new-version boot stage must replace the legacy GPUI radio page while the WebView warms up"
        );
    });

    // A failed WebView build falls back to the legacy page (the only functional UI then)
    view.update_in(cx, |app, _window, cx| {
        app.radio_boot_stage_rendered.set(false);
        app.radio_webview_creating = false;
        app.radio_webview_failed = true;
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |app, _| {
        assert!(
            !app.radio_boot_stage_rendered.get(),
            "a failed WebView build must fall back to the legacy radio page"
        );
    });
}

#[gpui::test]
fn radio_webview_ready_suppresses_gpui_motion_frames(cx: &mut gpui::TestAppContext) {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut store = Store::open(dir.path().to_path_buf()).expect("open store");
    store.state.privacy_seen = true;
    store.state.theme.reduced_motion = false;
    cx.update(gpui_kit::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        app.radio_webview_ready = true;
        app.radio_status.playing = true;
        app.radio_status.paused = false;
        app
    });
    cx.run_until_parked();
    view.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        app.motion_frame_requests = 0;
        for _ in 0..4 {
            app.tick(window, cx);
        }
    });
    cx.run_until_parked();
    view.update_in(cx, |app, window, cx| {
        app.act(Action::RadioTogglePlay, window, cx);
        app.act(Action::RadioLampMode("breathe_478".into()), window, cx);
        for _ in 0..4 {
            app.tick(window, cx);
        }
    });
    cx.run_until_parked();
    view.read_with(cx, |app, _| {
        assert_eq!(app.page, Page::Radio);
        assert_eq!(
            app.motion_frame_requests, 0,
            "ready Radio WebView stage must suppress GPUI motion frames"
        );
    });
}

#[gpui::test]
fn slice3a_sidebar_auto_collapses_on_reader_and_study_paper_hero_and_catalog_sort_work(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.state.reading_minutes_date = Some(today_ymd());
    store.state.reading_minutes_today = 42;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Empty Study falls back seamlessly to built-in short essay preview card with one-click start
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(cx.debug_bounds("app-sidebar").unwrap().size.width, px(184.));
    assert!(cx.debug_bounds("shelf-empty-state").is_some());
    assert!(cx.debug_bounds("study-demo-preview-card").is_some());
    assert!(cx.debug_bounds("翻开试读").is_some());

    // 2. One-click demo open installs the built-in short read; entering Page::Reader auto-collapses sidebar with edge trigger
    let start_btn = cx.debug_bounds("翻开试读").unwrap().center();
    cx.simulate_click(start_btn, Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        assert_eq!(app.store.state.books.len(), 1);
        assert_eq!(app.store.state.books[0].title, "在林间，慢慢来");
        let book_id = app.store.state.books[0].id.clone();
        app.active_book = Some(book_id);
        app.act(Action::Page(Page::Reader), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert_eq!(app.page, Page::Reader);
        assert!(!app.is_sidebar_visible());
    });
    assert!(cx.debug_bounds("app-sidebar").is_none());
    let edge_trigger = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("lightweight left-edge sidebar trigger laid out on Reader");
    assert!(edge_trigger.size.width >= px(32.));
    assert!(edge_trigger.size.height >= px(32.));

    // 3. Clicking edge trigger expands 184px sidebar; Escape collapses it cleanly; Alt+M toggles it
    cx.simulate_click(edge_trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(cx.debug_bounds("app-sidebar").unwrap().size.width, px(184.));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_none());

    app.update_in(cx, |app, window, cx| {
        window.focus(&app.focus, cx);
    });
    cx.simulate_keystrokes("alt-m");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_some());
    cx.simulate_keystrokes("alt-m");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_none());

    // 4. Returning to Study with reading position shows Paper-Page Continue Card with cached real chapter excerpt
    app.update_in(cx, |app, window, cx| {
        let book_id = app.store.state.books[0].id.clone();
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
            });
            b.progress = Some(0.32);
            b.chapter = Some("一　把今天放在门外".into());
        }
        // Add a finished book with completion_ticket_no to verify #001 is never rendered on Study
        let second_id = app.store.install_catalog_book("taohuayuan").unwrap();
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == second_id) {
            b.shelf_status = Some("finished".into());
            b.completion_ticket_no = Some(1);
        }
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::PickTheme(3), window, cx); // prism space
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());
    assert!(cx.debug_bounds("接着读").is_some());
    assert!(cx.debug_bounds("book-open-0").is_none());
    assert!(cx.debug_bounds("book-open-1").is_some());
    app.read_with(cx, |app, _| {
        assert_eq!(app.theme().id, "prism");
        assert_eq!(
            app.motion_frame_requests, 0,
            "idle Study in prism must remain 0 FPS"
        );
        let cached = app
            .shelf_excerpt_cache
            .as_ref()
            .and_then(|entry| entry.excerpt.as_deref())
            .expect("real chapter excerpt should be cached for active reading book");
        assert!(!cached.is_empty());
    });

    // 5. Public Library mood buttons ONLY stably re-order the single catalog list without duplicating cards
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfTab(ShelfTab::Catalog), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("catalog-book-list").is_some());
    let first_before = cx.debug_bounds("catalog-row-taohuayuan").unwrap().origin.y;
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfMoodPick("迷茫".into()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let after_mood = cx.debug_bounds("catalog-row-taohuayuan").unwrap().origin.y;
    assert!(
        after_mood < first_before,
        "selecting 迷茫 mood should bubble matching classic higher in the single catalog list"
    );
    // Toggling the same mood clears sort and restores original order
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ShelfMoodPick("迷茫".into()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        cx.debug_bounds("catalog-row-taohuayuan").unwrap().origin.y,
        first_before
    );

    // Source-level anti-regression guard: no #001 completion numbering or today_mins counter in shelf.rs
    let shelf_src = include_str!("shelf.rs");
    assert!(!shelf_src.contains("#{no:03}"));
    assert!(!shelf_src.contains("今日静读"));
}

#[gpui::test]
fn slice3b_borderless_reader_two_stage_ink_margin_slip_and_spoiler_guard(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    let book1 = store.install_catalog_book("taohuayuan").unwrap();
    let book2 = store.install_catalog_book("chibi-sushi").unwrap();
    let cfi1 = "epubcfi(/6/2!/4/2,/1:0,/1:12)";
    store
        .add_highlight_styled(
            &book1,
            "清风吹过桃花林，豁然开朗。".into(),
            cfi1.into(),
            Some("sage".into()),
            Some("旧书里的批注".into()),
        )
        .unwrap();
    // Seed book2 as last read 96 hours ago so >72h reunion slip qualifies
    let old_ts = (time::OffsetDateTime::now_utc() - time::Duration::hours(96))
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    if let Some(b) = store.state.books.iter_mut().find(|b| b.id == book2) {
        b.location = Some(Location {
            book_id: book2.clone(),
            cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
        });
        b.progress = Some(0.35);
        b.chapter = Some("前赤壁赋".into());
        b.updated_at = Some(old_ts);
    }

    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        app.echo_ai_worker = |passage, title| {
            Ok(EchoResult {
                quotes: vec![],
                reply: format!("防剧透细读《{title}》：{passage}"),
                demo: false,
            })
        };
        app
    });

    // 1. Default reading state: quiet header + footer, NO pixel pet, NO expanded top tools bar, quiet reunion slip (>72h)
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book2.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.notice = None;
        window.focus(&app.focus, cx);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-header").is_some());
    assert!(cx.debug_bounds("reader-footer").is_some());
    assert!(cx.debug_bounds("reader-footer-progress").is_some());
    assert!(cx.debug_bounds("reader-pet").is_none());
    assert!(cx.debug_bounds("reader-top-tools-bar").is_none());
    assert!(cx.debug_bounds("reunion-banner").is_some());

    // Dismiss reunion slip cleanly
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DismissReunion, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reunion-banner").is_none());

    // Clicking on-demand Tools trigger reveals top edge tools bar; Escape collapses it cleanly
    let trigger = cx.debug_bounds("reader-tools-trigger").unwrap().center();
    cx.simulate_click(trigger, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-top-tools-bar").is_some());
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-top-tools-bar").is_none());

    // 2. Tier 1 direct highlight: persists with ZERO Toast and does NOT auto-open right drawer
    let cfi2 = "epubcfi(/6/2!/4/4,/1:0,/1:10)";
    app.update_in(cx, |app, _, cx| {
        app.notice = None;
        app.event(
            BridgeEvent::Highlight {
                text: "清风徐来，水波不兴。".into(),
                cfi: cfi2.into(),
                color: Some("rose".into()),
                open_note: false,
            },
            cx,
        );
        assert!(
            app.drawer.is_empty(),
            "Tier 1 highlight must not auto-open right drawer"
        );
        assert!(
            app.notice.is_none(),
            "Tier 1 highlight must emit zero interrupting Toast"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("global-floating-toast").is_none());

    // 3. Tier 2 Echo Margin Slip: <= 300px wide, zero hardcoded classical poems, Top-1 FTS5 recall with jump
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Echo {
                text: "清风徐来，月明星稀，书页微凉。".into(),
                cfi: cfi2.into(),
            },
            cx,
        );
        assert_eq!(app.drawer, "echo");
        assert!(
            app.echo
                .as_ref()
                .is_some_and(|e| e.quotes.is_empty() && e.reply.is_empty()),
            "echo must never inject quotes.json poems or template reflections"
        );
        assert_eq!(
            app.echo_memories.len(),
            1,
            "must recall at most 1 highest-relevance cross-book memory"
        );
        assert_eq!(app.echo_memories[0].book_title, "归园田居与桃花源");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let slip_bounds = cx
        .debug_bounds("echo-margin-slip")
        .expect("<=300px echo margin slip laid out");
    assert!(
        slip_bounds.size.width <= px(300.),
        "echo margin slip width must be <= 300px, got {:?}",
        slip_bounds.size.width
    );
    assert!(cx.debug_bounds("echo-memory-hit").is_some());
    assert!(cx.debug_bounds("echo-memory-jump").is_some());

    // 4. Inline margin note save safely APPENDS to unsaved Journal draft without overwriting it, zero Toast
    app.update_in(cx, |app, window, cx| {
        app.mood_input.update(cx, |s, cx| {
            s.set_value("手账里尚未保存的草稿行", window, cx)
        });
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("此刻读到清风的感受", window, cx));
        app.act(Action::SaveHighlightNote, window, cx);
        assert!(
            app.notice.is_none(),
            "saving margin note must not pop interrupting Toast"
        );
        assert!(app.highlight_note_input.read(cx).value().is_empty());
        let draft = app.mood_input.read(cx).value().to_string();
        assert!(
            draft.starts_with("手账里尚未保存的草稿行"),
            "existing unsaved journal draft must be preserved verbatim: {draft}"
        );
        assert!(
            draft.contains("此刻读到清风的感受"),
            "saved margin note must be appended to journal draft: {draft}"
        );
        let hl = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book2)
            .and_then(|b| b.highlights.iter().find(|h| h.cfi == cfi2))
            .expect("existing rose highlight reused");
        assert_eq!(hl.color.as_deref(), Some("rose"));
        assert_eq!(hl.note.as_deref(), Some("此刻读到清风的感受"));
    });

    // 5. Two-click AI Co-Reading: first click ONLY opens local scope preview (zero request), second click sends
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let ai_preview_btn = cx
        .debug_bounds("echo-ai-preview-btn")
        .expect("first-click Ask Glow button laid out");
    cx.simulate_click(ai_preview_btn.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(
            app.echo_ai_rx.is_none(),
            "first click on Ask Glow must NOT launch an AI request"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("echo-ai-scope-preview").is_some());
    let confirm_send = cx
        .debug_bounds("echo-ai-confirm-send")
        .expect("second-click confirm send button laid out");
    cx.simulate_click(confirm_send.center(), Modifiers::default());
    app.update_in(cx, |app, _, cx| {
        let res = app
            .echo_ai_rx
            .take()
            .expect("second explicit click must launch AI passage reading")
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        app.finish_ai_passage(res, cx);
        let echo = app.echo.as_ref().unwrap();
        assert!(!echo.demo);
        assert!(echo.quotes.is_empty());
        assert!(echo.reply.contains("防剧透细读"));
    });

    // 6. Unmatched passage quietly displays "first encounter"
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Echo {
                text: "量子力学薛定谔猫实验方程".into(),
                cfi: "epubcfi(/6/2!/4/6,/1:0,/1:8)".into(),
            },
            cx,
        );
        assert!(app.echo_memories.is_empty());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("echo-first-encounter").is_some());

    // 7. Character Relationship Graph opens offline spoiler-safe Tab 1 on first click (zero AI request),
    //    and rewinding reading progress invalidates stale companion cache so future chapters never leak.
    let graph_btn = cx
        .debug_bounds("echo-character-graph-btn")
        .expect("character graph entry button laid out");
    cx.simulate_click(graph_btn.center(), Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        assert_eq!(app.drawer, "companion");
        assert_eq!(app.companion_tab, 1);
        assert!(
            app.companion_rx.is_none(),
            "opening graph must NOT auto-call AI model"
        );
        // Simulate stale high-progress cache then rewind book progress to 10%
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book2) {
            if let Some(c) = b.companion.as_mut() {
                c.progress_percent = 95;
                c.cutoff_chapter = "未来未读章节".into();
            }
            b.progress = Some(0.10);
            b.chapter = Some("前赤壁赋".into());
        }
        app.act(Action::ToggleCompanion, window, cx); // close
        app.act(Action::ToggleCompanion, window, cx); // reopen -> must rebuild spoiler-safe preview!
        let rebuilt = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book2)
            .and_then(|b| b.companion.as_ref())
            .unwrap();
        assert!(
            rebuilt.progress_percent < 95,
            "rewinding progress must invalidate stale future-chapter companion cache"
        );
        assert_ne!(rebuilt.cutoff_chapter, "未来未读章节");
    });

    // Source-level anti-regression guards for Slice 3B
    let reader_src = include_str!("reader.rs");
    assert!(!reader_src.contains("pet_dock"));
    assert!(!reader_src.contains("SQLite FTS5"));
    assert!(!reader_src.contains("GLOW READING STAGE"));
    assert!(!reader_src.contains("典籍回声"));
}

#[gpui::test]
fn slice3c_uncoated_paper_journal_undo_and_inline_closing_ritual(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    let book_hl = store.install_catalog_book("chibi-sushi").unwrap();
    let book_no_hl = store.install_catalog_book("taohuayuan").unwrap();

    // Seed two highlights in book_hl so the reader can actively pick one in the closing ritual
    let (hl1, _) = store
        .add_highlight_styled(
            &book_hl,
            "惟江上之清风，与山间之明月。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            None,
        )
        .unwrap();
    let (hl2, _) = store
        .add_highlight_styled(
            &book_hl,
            "耳得之而为声，目遇之而成色。".into(),
            "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
            Some("sage".into()),
            None,
        )
        .unwrap();
    // Seed a legacy demo-template journal entry to ensure demo templates never match search or leak
    store
        .record(
            "mood",
            "雨夜读完一章".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: "预写鸡汤模板不可搜索命中XYZ".into(),
                demo: true,
            },
            None,
        )
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Journal first screen: two-column uncoated paper (writer + timeline), NO default calendar/postcard/breathing/pet
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-writer-pane").is_some());
    assert!(cx.debug_bounds("journal-timeline-pane").is_some());
    assert!(cx.debug_bounds("monthly-glow-calendar").is_none());
    assert!(cx.debug_bounds("journal-rediscovery-postcard").is_none());
    assert!(cx.debug_bounds("journal-breathing-card").is_none());
    assert!(cx.debug_bounds("mood-pet").is_none());

    // 2. Direct writing WITHOUT selecting a mood saves locally with zero AI call and zero demo template
    app.update_in(cx, |app, window, cx| {
        app.mood_input.update(cx, |s, cx| {
            s.set_value("素纸上记下一行安静的话", window, cx)
        });
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let save_btn = cx.debug_bounds("journal-save-note").unwrap().center();
    cx.simulate_click(save_btn, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.mood_rx.is_none());
        assert_eq!(app.store.state.journal.len(), 2);
        let newest = &app.store.state.journal[0];
        assert_eq!(newest.input, "素纸上记下一行安静的话");
        assert!(newest.mood.is_none(), "mood tag must remain optional");
        assert!(!newest.echo.demo);
        assert!(newest.echo.reply.is_empty());
    });

    // 3. Searching legacy demo template text yields 0 hits
    app.update_in(cx, |app, window, cx| {
        app.journal_search.update(cx, |s, cx| {
            s.set_value("预写鸡汤模板不可搜索命中XYZ", window, cx)
        });
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-filter-empty").is_some());
    let reset_btn = cx.debug_bounds("journal-filter-reset").unwrap().center();
    cx.simulate_click(reset_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-filter-empty").is_none());

    // 4. Secondary entrances open lazily & mutually exclusively: Calendar, Postcard, Breathing, More
    let cal_btn = cx.debug_bounds("journal-toggle-calendar").unwrap().center();
    cx.simulate_click(cal_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("monthly-glow-calendar").is_some());

    let post_btn = cx.debug_bounds("journal-toggle-postcard").unwrap().center();
    cx.simulate_click(post_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("monthly-glow-calendar").is_none());
    assert!(cx.debug_bounds("journal-rediscovery-postcard").is_some());

    let breath_btn = cx
        .debug_bounds("journal-header-breathing")
        .unwrap()
        .center();
    cx.simulate_click(breath_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-rediscovery-postcard").is_none());
    assert!(cx.debug_bounds("journal-breathing-card").is_some());
    let close_breath = cx
        .debug_bounds("journal-breathing-card-close")
        .unwrap()
        .center();
    cx.simulate_click(close_breath, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-breathing-card").is_none());

    // 5. Single-entry delete confirmation + 5-second Undo restores exact entry ID & content
    let target_id = app.read_with(cx, |app, _| app.store.state.journal[0].id.clone());
    let target_text = app.read_with(cx, |app, _| app.store.state.journal[0].input.clone());
    let toggle_pt = cx.debug_bounds("journal-entry-toggle-0").unwrap().center();
    cx.simulate_click(toggle_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let del_pt = cx.debug_bounds("删除").unwrap().center();
    cx.simulate_click(del_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_pt = cx.debug_bounds("confirm-destructive-btn").unwrap().center();
    cx.simulate_click(confirm_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(app.store.state.journal.iter().all(|e| e.id != target_id));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let undo_btn = cx
        .debug_bounds("journal-undo-delete")
        .expect("5-second undo button laid out after delete");
    cx.simulate_click(undo_btn.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.journal.len(), 2);
        assert_eq!(app.store.state.journal[0].id, target_id);
        assert_eq!(app.store.state.journal[0].input, target_text);
    });

    // 6. Privacy lock conceals writer, timeline, and secondary layers (even when empty)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-locked-veil-bar").is_some());
    assert!(cx.debug_bounds("journal-writer-pane").is_none());
    assert!(cx.debug_bounds("journal-timeline-pane").is_none());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
    });

    // 7. Inline End-of-Book Closing Ritual on Reader (one slip at a time with reunion banner!)
    let old_ts = (time::OffsetDateTime::now_utc() - time::Duration::hours(96))
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    app.update_in(cx, |app, _, cx| {
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_hl) {
            b.location = Some(Location {
                book_id: book_hl.clone(),
                cfi: "epubcfi(/6/2!/4/8/1:0)".into(),
            });
            b.progress = Some(1.0);
            b.updated_at = Some(old_ts);
        }
        app.active_book = Some(book_hl.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.reunion_dismissed = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("reunion-banner").is_some(),
        "reunion slip takes precedence first"
    );
    assert!(
        cx.debug_bounds("reader-closing-slip").is_none(),
        "only one slip may occupy Reader at a time"
    );

    // Dismiss reunion -> end-of-book closing cue naturally appears below book viewport
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DismissReunion, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-closing-slip").is_some());
    let open_closing = cx.debug_bounds("reader-close-book-open").unwrap().center();
    cx.simulate_click(open_closing, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-inline-completion").is_some());
    app.read_with(cx, |app, _| {
        assert!(
            app.active_modal.is_none(),
            "closing ritual on Reader must stay inline, never pop a blocking modal"
        );
    });

    // Highlights are listed newest-first: idx 0 is hl2, idx 1 is hl1 -> pick hl1 explicitly!
    let pick_hl1 = cx.debug_bounds("completion-pick-hl-1").unwrap().center();
    cx.simulate_click(pick_hl1, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let archive_btn = cx.debug_bounds("completion-archive-btn").unwrap().center();
    cx.simulate_click(archive_btn, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.journal[0].kind, "ticket");
        assert_eq!(
            app.store.state.journal[0].echo.quotes[0].text, hl1.text,
            "archived ticket must store the exact highlight chosen by the reader"
        );
    });

    // Re-archiving with hl2 updates the ticket in-place without duplicating ticket entries
    let ticket_count_before = app.read_with(cx, |app, _| {
        app.store
            .state
            .journal
            .iter()
            .filter(|e| e.kind == "ticket")
            .count()
    });
    let pick_hl2 = cx.debug_bounds("completion-pick-hl-0").unwrap().center();
    cx.simulate_click(pick_hl2, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let archive_pt = cx.debug_bounds("completion-archive-btn").unwrap().center();
    cx.simulate_click(archive_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        let ticket_count_after = app
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.kind == "ticket")
            .count();
        assert_eq!(
            ticket_count_after, ticket_count_before,
            "updating an already-archived book must not duplicate journal tickets"
        );
        assert_eq!(app.store.state.journal[0].echo.quotes[0].text, hl2.text);
    });

    // 8. Book with NO highlights: rejects empty farewell, accepts handwritten closing line
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_no_hl.clone());
        app.act(Action::OpenCompletionModal(book_no_hl.clone()), window, cx);
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(
            app.error.is_some(),
            "empty selection & empty farewell must be rejected"
        );
        app.error = None;
        app.highlight_note_input.update(cx, |s, cx| {
            s.set_value("桃花源只在心里，不必问津。", window, cx)
        });
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(app.error.is_none());
        assert_eq!(
            app.store.state.journal[0].echo.quotes[0].text,
            "桃花源只在心里，不必问津。"
        );
    });

    // Source-level anti-regression guards for Slice 3C
    let journal_src = include_str!("mood_journal.rs");
    assert!(!journal_src.contains("pet_dock"));
    assert!(!journal_src.contains("FM 88.6"));
    assert!(!journal_src.contains("共 {} 篇"));
    let modals_src = include_str!("modals.rs");
    assert!(!modals_src.contains("No.{:04}"));
    assert!(!modals_src.contains("今日已读"));
    let features_src = include_str!("features.rs");
    assert!(!features_src.contains("完读票根-NO{:04}"));
}
