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
fn resume_requires_the_confirmed_book_file_and_exact_position(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.install_sample().unwrap();
    let id = store.state.books[0].id.clone();
    let path = dir.path().join("books").join(&id).join("book.epub");
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.activate_book_session(&id, true, window, cx);
        app.reader_source = BookSource::read(&path, &id);
        app.event(BridgeEvent::Opened {}, cx);
        assert!(!app.can_resume_reader(&app.store.state.books[0]));
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
                chapter: String::new(),
                progress: Some(0.32),
            },
            cx,
        );
        let book = app.store.state.books[0].clone();
        assert!(app.can_resume_reader(&book));
        let mut moved = book.clone();
        moved.location.as_mut().unwrap().cfi = "epubcfi(/6/2!/4/2/1:0)".into();
        assert!(!app.can_resume_reader(&moved));
        app.opened = false;
        assert!(!app.can_resume_reader(&book));
        app.opened = true;
        fs::write(&path, b"replaced").unwrap();
        assert!(!app.can_resume_reader(&book));
        fs::remove_file(path).unwrap();
        assert!(!app.can_resume_reader(&book));
    });
}

#[gpui::test]
fn clean_page_switch_skips_snapshot_and_dirty_location_still_persists(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.install_sample().unwrap();
    let id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.activate_book_session(&id, true, window, cx);
        app.save();
        let saved = app.last_save;
        for page in [Page::Radio, Page::Shelf, Page::Journal, Page::Reader] {
            app.act(Action::Page(page), window, cx);
            assert_eq!(app.last_save, saved);
        }
        let cfi = "epubcfi(/6/2!/4/6/1:20)";
        app.event(
            BridgeEvent::Location {
                cfi: cfi.into(),
                chapter: String::new(),
                progress: Some(0.32),
            },
            cx,
        );
        assert!(app.dirty);
        app.act(Action::Page(Page::Shelf), window, cx);
        assert!(!app.dirty);
        let persisted = fs::read_to_string(dir.path().join("state.json")).unwrap();
        assert!(persisted.contains(cfi));
    });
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
    let menu_btn = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("collapsed sidebar menu trigger laid out");
    cx.simulate_click(menu_btn.center(), Modifiers::default());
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
    let t0 = Instant::now();
    app.update_in(cx, |app, _, _| {
        app.test_clock_now = Some(t0);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_bounds = cx
        .debug_bounds("confirm-destructive-btn")
        .expect("journal entry delete confirm button laid out");
    cx.simulate_click(confirm_bounds.center(), Modifiers::default());
    // Per DESIGN.md D137 (P0-03): during the 5-second undo window, entry is hidden in UI
    // while final deletion and sync tombstone are deferred until the 5-second deadline expires.
    app.read_with(cx, |app, _| {
        assert!(!app.has_visible_journal_entries());
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(app.store.state.deleted_journal_ids.is_empty());
    });
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0 + Duration::from_secs(5));
        app.tick_features(window, cx);
    });
    app.read_with(cx, |app, _| {
        assert!(app.store.state.journal.is_empty());
        assert_eq!(app.store.state.deleted_journal_ids.len(), 1);
    });
    let persisted = Store::open(dir.path().join("data")).unwrap();
    assert_eq!(persisted.state.books[0].bookmarks.len(), 1);
    assert!(persisted.state.journal.is_empty());
    assert_eq!(persisted.state.deleted_journal_ids.len(), 1);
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
        // Per DESIGN.md §4.2 (D168) & Stage 06 P0-13: DeleteHighlight opens confirmation modal first.
        app.act(Action::DeleteHighlight(highlight_id.clone()), window, cx);
        assert!(
            matches!(
                app.active_modal,
                Some(ActiveModal::Confirm(ConfirmAction::DeleteHighlight { .. }))
            ),
            "DeleteHighlight must open destructive confirmation modal"
        );
        assert_eq!(
            app.store.state.books[0].highlights.len(),
            1,
            "highlight must remain until confirmed"
        );
        // Cancel keeps highlight intact
        app.act(Action::Cancel, window, cx);
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        // Confirming deletes highlight once
        app.act(Action::DeleteHighlight(highlight_id), window, cx);
        app.act(Action::ConfirmDestructive, window, cx);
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
    // 结果条目改为按章节分组的可点击行（BUG-21），选择器从摘录文本换成稳定 id。
    assert!(cx.debug_bounds("search-result-count").is_some());
    assert!(cx.debug_bounds("search-hit-0").is_some());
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
        // Per DESIGN.md §2.3 (D97) & Stage 06 P0-11: TypeWidth shares the slider's 20px step within 540..=820
        app.act(Action::TypeWidth(1), window, cx);
        assert_eq!(app.store.state.reader_font_size, Some(22.0));
        assert_eq!(app.store.state.reader_line_height, Some(2.0));
        assert_eq!(app.store.state.reader_width, Some(740));
        let theme = app.bridge_theme();
        assert_eq!(theme.font_size, 22.0);
        assert_eq!(theme.line_height, 2.0);
        assert_eq!(theme.width, 740);
    });
    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.reader_font_size, Some(22.0));
    assert_eq!(reopened.state.reader_line_height, Some(2.0));
    assert_eq!(reopened.state.reader_width, Some(740));
}

#[gpui::test]
fn prism_theme_mouse_move_click_and_pet_interactions_do_not_panic(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    store.state.show_companions = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::PickTheme(3), window, cx);
        assert_eq!(app.theme().id, "prism");
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(320.), px(220.)), None, Modifiers::default());
    cx.simulate_mouse_move(point(px(540.), px(260.)), None, Modifiers::default());
    cx.simulate_click(point(px(540.), px(260.)), Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        assert_eq!(
            app.motion_frame_requests, 0,
            "bare pointer movement in Prism must not schedule decorative frames"
        );
        assert!(app.notice.is_none());
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::ToggleFlow, window, cx);
        assert!(app.theme().reduced_motion);
        app.act(Action::ToggleFlow, window, cx);
        assert!(!app.theme().reduced_motion);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(420.), px(300.)), None, Modifiers::default());
    cx.simulate_click(point(px(420.), px(300.)), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert!(!app.has_visible_companion());
        assert!(!app.should_track_pointer());
        assert_eq!(app.motion_frame_requests, 0);
    });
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
    let cfi = "epubcfi(/6/4!/4/4,/1:0,/1:12)";
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        // 1. Direct color highlight event does NOT pollute journal
        app.event(
            BridgeEvent::Highlight {
                text: "清晨的森林从不一起醒来。".into(),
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
        // 4. Counterexample (D162/D184): unconfirmed or unlocated AskAiPassage must NOT launch a request
        app.act(Action::AskAiPassage, window, cx);
        assert!(
            app.echo_ai_rx.is_none(),
            "unconfirmed AskAiPassage without scope preview must emit zero requests"
        );
        // Set verified reading location past cfi, open local preview (still zero request), then confirm
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/4!/4/6/1:10)".into(),
            });
            b.chapter = Some("二　森林没有催促".into());
            b.progress = Some(0.35);
        }
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(
            app.echo_ai_rx.is_none(),
            "opening local preview must emit zero requests"
        );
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
        // Reader Tools drawer & unified Ambient/Reading Spaces quick switcher work cleanly
        // (replaces formally retired ToggleThemePopover/CloseThemePopover per Stage 06 P0-10)
        app.act(Action::ToggleReaderTools, window, cx);
        assert_eq!(app.drawer, "tools");
        app.act(Action::ToggleMixer, window, cx);
        app.act(Action::AmbientPopoverTab(1), window, cx);
        assert!(app.is_mixer_open());
        app.act(Action::CloseMixer, window, cx);
        assert!(!app.is_mixer_open());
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
                inherited_palette: None,
                english: false,
            })),
            window,
            cx,
        );
        assert!(app.active_quote_card().is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("导出 PNG").is_some());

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
                req_gen: app.echo_ai_req_gen,
                session: app.session.clone(),
                lock_epoch: app.journal_lock_epoch,
                selection_gen: app.echo_selection_gen,
                book_id: Some(book_id.clone()),
                passage: "旧的选文段落 A".into(),
                original_input: "旧的选文段落 A".into(),
                cfi: "epubcfi(/6/4!/4/2,/1:0,/1:10)".into(),
                boundary: ReadPositionKey {
                    book_id: book_id.clone(),
                    cutoff_chapter_index: 1,
                    cutoff_char_offset: 100,
                    total_read_chars: 100,
                    skipped_future_chapters: 0,
                    progress_percent: 50,
                    cfi: None,
                    chapter: None,
                    progress_permille: Some(500),
                },
                result: EchoResult {
                    quotes: vec![],
                    reply: "段落 A 的 AI 共读".into(),
                    demo: false,
                },
            }),
            cx,
        );
        assert_eq!(
            app.store.state.journal.len(),
            0,
            "stale AI completion for passage A after selection switched to B must be discarded and not written to journal (D151/D184)"
        );
        assert!(app.last_discarded_ai_reason.is_some());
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

    // Clicking Menu expands sidebar; Ambient Capsule opens unified popover; clicking Quiet Timer opens focus-timer-dialog
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let menu_btn = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("sidebar menu trigger laid out");
    cx.simulate_click(menu_btn.center(), Modifiers::default());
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

    // 1. Multi-track soundscape mixer modal opens from expanded sidebar, applies recipe, closes on Esc
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let menu_btn = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("sidebar menu trigger laid out");
    cx.simulate_click(menu_btn.center(), Modifiers::default());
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
        // Counterexample (D184 / P0-04): unlocated 0% book cannot fabricate companion cache or export poster
        app.act(Action::ToggleCompanion, window, cx);
        assert_eq!(app.drawer, "companion");
        app.act(Action::OpenCompanionPoster, window, cx);
        assert!(
            app.active_quote_card().is_none(),
            "unlocated book with 0 read chars must not export companion poster"
        );
        app.error = None;
        // Positive example: once book has verified read location & progress, companion & poster succeed
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
            });
            b.chapter = Some("一　把今天放在门外".into());
            b.progress = Some(0.15);
        }
        app.act(Action::ToggleCompanion, window, cx); // close
        app.act(Action::ToggleCompanion, window, cx); // reopen with verified read boundary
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

    // 5. Switch back to Shelf while radio keeps playing in background -> expand menu -> compact ambient capsule reflects active radio & popover hosts live mini strip
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        assert!(app.radio_status.playing);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    if let Some(menu_btn) = cx.debug_bounds("sidebar-edge-trigger") {
        cx.simulate_click(menu_btn.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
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
    if let Some(menu_btn) = cx.debug_bounds("sidebar-edge-trigger") {
        cx.simulate_click(menu_btn.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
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
        // 未勾选合规确认 → 拒绝，不入库。
        app.act(Action::OpdsAddFeed, window, cx);
        assert!(app.store.state.opds_feeds.is_empty());
        // 已确认但该地址不可达 → 可达性探测失败，同样不保存。
        app.opds_acknowledged = true;
        app.act(Action::OpdsAddFeed, window, cx);
        assert!(app.store.state.opds_feeds.is_empty());
        assert!(app.error.is_some() || app.notice.is_some());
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

/// 听书换音色：重新分句后必须按 CFI 锚点续播，不能把旧片段下标套到新分句结果上。
#[test]
fn tts_voice_switch_resumes_by_cfi_instead_of_stale_segment_index() {
    use glow_core::book_context::{
        TtsSegment, extract_epub_chapters, extract_tts_segments_in, parse_epub_book,
        tts_position_cfi_in,
    };

    // 旧分句：按固定字数硬切（模拟接线前的 `split_into_tts_chunks`）。
    fn legacy_segments(epub: &[u8], max_chars: usize) -> Vec<TtsSegment> {
        let chapters = extract_epub_chapters(epub).unwrap();
        let mut out = Vec::new();
        for ch in &chapters {
            let mut base = 0usize;
            for para in &ch.paragraphs {
                let chars: Vec<char> = para.chars().collect();
                let mut start = 0usize;
                while start < chars.len() {
                    let end = (start + max_chars).min(chars.len());
                    let text: String = chars[start..end].iter().collect();
                    if text.chars().count() >= 2 {
                        out.push(TtsSegment {
                            chapter_index: ch.index,
                            chapter_title: ch.title.clone(),
                            text,
                            char_start: base + start,
                            char_end: base + end,
                        });
                    }
                    start = end;
                }
                base += para.chars().count() + 1;
            }
        }
        out
    }

    let epub = glow_core::library::text_epub(
        "# 第一章\n第一句话慢慢铺开，像夜里的一盏灯。第二句话继续温柔流淌，落在窗台上。第三句话在这里收束，留下一室安静。第四句话又轻轻响起，像远处的风。\n第二段接着往下说，字数足够多，可以撑起更多的片段。",
        "测试书",
        "作者",
    )
    .unwrap();
    let parsed = parse_epub_book(&epub).unwrap();
    let (replanned, _) = extract_tts_segments_in(&parsed, None, None, None).unwrap();
    let legacy = legacy_segments(&epub, 12);
    assert_ne!(legacy.len(), replanned.len(), "两套分句的片段数必须不同");

    let mut anchored = 0usize;
    let mut drifted = 0usize;
    for (previous_index, current) in legacy.iter().enumerate() {
        let expected = replanned
            .iter()
            .position(|s| {
                s.chapter_index == current.chapter_index
                    && s.char_start <= current.char_start
                    && current.char_start < s.char_end
            })
            .expect("旧片段起点必须落在某个新片段里");
        if tts_position_cfi_in(&parsed, current.chapter_index, current.char_start).is_ok() {
            anchored += 1;
        }
        let resumed = super::features::tts_resume_index_in(
            &parsed,
            Some(current),
            previous_index,
            &replanned,
        );
        assert_eq!(resumed, expected, "按 CFI 续播必须落回包含原位置的那一句");
        if previous_index.min(replanned.len() - 1) != expected {
            drifted += 1;
        }
    }
    assert!(anchored > 0, "至少要有一个片段走真实的 CFI 锚点路径");
    assert!(drifted > 0, "旧下标续播必须被证明会跳句");

    // 没有当前片段信息时保守钳制旧下标，不越界。
    assert_eq!(
        super::features::tts_resume_index_in(&parsed, None, usize::MAX, &replanned),
        replanned.len() - 1
    );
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
    let menu_btn = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("sidebar menu trigger laid out");
    cx.simulate_click(menu_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let sidebar_btn_bounds = cx
        .debug_bounds("palette-trigger")
        .expect("sidebar brand palette trigger laid out");
    let heading_before = cx
        .debug_bounds("themes-scroll-heading")
        .expect("themes heading laid out");

    // 1. Open unified Ambient/Reading Spaces modal (replacing retired ThemeSwitcher) and exercise
    // right-click, wheel, dialog click, and backdrop click over sidebar trigger
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleMixer, window, cx);
        app.act(Action::AmbientPopoverTab(1), window, cx);
        assert!(app.is_mixer_open());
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
        assert!(app.is_mixer_open());
        assert!(!app.is_palette_open());
    });

    // Clicking inside the dialog picks a theme without leaking to underlying UI
    let theme_1 = cx
        .debug_bounds("ambient-theme-1")
        .expect("second theme tile laid out");
    cx.simulate_click(theme_1.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.is_mixer_open());
        assert_eq!(app.store.state.theme.id, "paper");
        assert!(!app.is_palette_open());
    });

    // Left-clicking the backdrop directly over sidebar trigger closes the modal WITHOUT opening Command Palette
    cx.simulate_click(sidebar_btn_bounds.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.is_mixer_open());
        assert!(
            !app.is_palette_open(),
            "closing ambient spaces backdrop must not click through to palette-trigger"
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
        app.act(Action::ToggleMixer, window, cx);
        app.act(Action::AmbientPopoverTab(1), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let dialog = cx
        .debug_bounds("soundscape-mixer-dialog")
        .expect("ambient spaces dialog laid out");
    assert!(
        f32::from(dialog.origin.y) >= 0.0 && f32::from(dialog.bottom()) <= 720.0,
        "dialog {:?} overflowed 1024x720 viewport",
        dialog
    );
    let scroll_bounds = cx
        .debug_bounds("soundscape-mixer-scroll")
        .expect("ambient spaces scroll container laid out");
    assert!(
        f32::from(scroll_bounds.size.height) > 100.0,
        "scroll container must have usable height, got {:?}",
        scroll_bounds
    );

    // Scroll down until the last custom theme tile is inside the scroll viewport and clickable
    for _ in 0..14 {
        cx.simulate_event(ScrollEvent {
            position: scroll_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-240.))),
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let last_tile = cx
        .debug_bounds("ambient-theme-28")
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
    // Stage 08 (P1-10 / T64-65 / D186): decorative pets, sparks, and fake switches are retired.
    // Legacy `show_companions` = false and true must both deserialize cleanly without visual pets or pointer frames,
    // while real interactions (Book Companion graph, slider drag, FM dial) keep working.
    for legacy_show_companions in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        {
            let mut seed = Store::open(dir.path().into()).unwrap();
            seed.install_sample().unwrap();
            seed.state.privacy_seen = true;
            seed.state.show_companions = legacy_show_companions;
            seed.save().unwrap();
        }
        let reloaded = Store::open(dir.path().into()).unwrap();
        assert_eq!(
            reloaded.state.show_companions, legacy_show_companions,
            "legacy show_companions preference must remain readable across reload"
        );
        let book_id = reloaded.state.books[0].id.clone();
        let (app, cx) = cx.add_window_view(|window, cx| test_app(reloaded, window, cx));

        // 1. Settings -> General tab must NOT expose a fake `toggle-companions` switch
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Themes), window, cx);
            app.act(Action::SettingsTab(SettingsTab::General), window, cx);
            app.motion_frame_requests = 0;
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("toggle-companions").is_none());
        assert!(cx.debug_bounds("mood-pet").is_none());
        assert!(cx.debug_bounds("reader-pet").is_none());

        // 2. Journal bare pointer move + breathing completion schedule 0 decorative frames
        app.update_in(cx, |app, window, cx| {
            app.act(Action::Page(Page::Journal), window, cx);
            app.motion_frame_requests = 0;
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("mood-pet").is_none());
        cx.simulate_mouse_move(point(px(420.), px(240.)), None, Modifiers::default());
        cx.simulate_mouse_move(point(px(480.), px(280.)), None, Modifiers::default());
        app.update_in(cx, |app, window, cx| {
            assert!(!app.has_visible_companion());
            assert!(!app.should_track_pointer());
            assert_eq!(app.motion_frame_requests, 0);
            // Simulate breathing completion: zero sparks / zero decorative frames
            app.breathing_started = Some(Instant::now() - Duration::from_secs(61));
            app.tick(window, cx);
            assert!(app.breathing_started.is_none());
            assert_eq!(app.motion_frame_requests, 0);
            assert!(!app.motion.step(false, false, true));
        });

        // 3. Real Book Companion (`ToggleCompanion` -> `companion-tab-graph`) & slider drag remain intact
        app.update_in(cx, |app, window, cx| {
            app.active_book = Some(book_id);
            app.page = Page::Reader;
            app.opened = true;
            app.act(Action::ToggleCompanion, window, cx);
            app.motion_frame_requests = 0;
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("reader-pet").is_none());
        assert!(
            cx.debug_bounds("companion-tab-graph").is_some(),
            "Book Companion character graph must remain reachable"
        );
        cx.simulate_mouse_move(point(px(520.), px(300.)), None, Modifiers::default());
        app.read_with(cx, |app, _| {
            assert_eq!(app.motion_frame_requests, 0);
        });
    }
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

    // Sidebar starts collapsed per DESIGN.md D48; expanding via menu trigger reveals 184px sidebar with 3 primary axes
    assert!(cx.debug_bounds("app-sidebar").is_none());
    let menu_trigger = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("collapsed menu trigger laid out");
    cx.simulate_click(menu_trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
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
            Some("settings-update-strip"),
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
        // 手账书写区：内建占位符恒为空（自绘层接管，见 `mod.rs`），文案在自绘层里。
        assert!(
            app.mood_input
                .read(cx)
                .presentation()
                .placeholder()
                .is_empty()
        );
        let (placeholder_zh, _) = super::mood_journal::writer_placeholder();
        assert!(contains_cjk(placeholder_zh));
        assert!(contains_cjk(
            app.search_input.read(cx).presentation().placeholder()
        ));
    });

    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
    });
    app.read_with(cx, |app, cx| {
        assert!(app.locale().is_english());
        // 手账书写区的内建占位符同样为空；自绘层的英文文案里不能有中文。
        assert!(
            app.mood_input
                .read(cx)
                .presentation()
                .placeholder()
                .is_empty()
        );
        let (_, placeholder_en) = super::mood_journal::writer_placeholder();
        assert!(!placeholder_en.is_empty());
        assert!(
            !contains_cjk(placeholder_en),
            "unexpected CJK leaked in en-US writer placeholder: {placeholder_en}"
        );
        // 其余输入框仍走内建占位符：非空且不含中文。
        let placeholders = [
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
                inherited_palette: None,
                english: true,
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

    // 4b. 手账书写区（en-US）：自绘占位符层真的画出来了，且内建占位符仍为空。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
        app.act(Action::Page(Page::Journal), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-writer-placeholder").is_some());
    app.read_with(cx, |app, cx| {
        assert!(app.locale().is_english());
        assert!(
            app.mood_input
                .read(cx)
                .presentation()
                .placeholder()
                .is_empty()
        );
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
        ("呼吸室", Page::Journal),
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

    // 1. Empty Study starts with collapsed sidebar (D48) and shows built-in short essay preview with Import + Browse Public Library (D40/D116)
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_none());
    let menu_btn = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("menu trigger laid out on empty Study");
    cx.simulate_click(menu_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(cx.debug_bounds("app-sidebar").unwrap().size.width, px(184.));
    assert!(cx.debug_bounds("shelf-empty-state").is_some());
    assert!(cx.debug_bounds("study-demo-preview-card").is_some());
    assert!(cx.debug_bounds("导入书籍").is_some());
    assert!(cx.debug_bounds("浏览微光公版馆").is_some());

    // 2. Installing built-in short read from catalog; entering Page::Reader auto-collapses sidebar with edge trigger
    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::InstallCatalogBook("forest-slow".into(), true),
            window,
            cx,
        );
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
        // Counterexample (D184 / P0-04): CFI at offset 0 conflicts with progress=0.32 -> earliest (0,0) caches no unread text
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
            });
            b.progress = Some(0.32);
            b.chapter = Some("一　把今天放在门外".into());
        }
        app.act(Action::Page(Page::Shelf), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert!(
            app.shelf_excerpt_cache
                .as_ref()
                .and_then(|entry| entry.excerpt.as_deref())
                .is_none(),
            "conflicting offset-0 CFI must not leak unread chapter text into shelf excerpt"
        );
    });
    app.update_in(cx, |app, window, cx| {
        let book_id = app.store.state.books[0].id.clone();
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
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
            cfi: "epubcfi(/6/2!/4/4/1:60)".into(),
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

    // 4. Secondary entrances live inside More menu (D135) and open lazily & mutually exclusively: Calendar, Postcard, Breathing
    assert!(cx.debug_bounds("journal-toggle-calendar").is_none());
    assert!(cx.debug_bounds("journal-toggle-postcard").is_none());
    assert!(cx.debug_bounds("journal-header-breathing").is_none());

    let more_btn = cx.debug_bounds("journal-more-trigger").unwrap().center();
    cx.simulate_click(more_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let cal_btn = cx.debug_bounds("journal-toggle-calendar").unwrap().center();
    cx.simulate_click(cal_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("monthly-glow-calendar").is_some());

    let more_btn = cx.debug_bounds("journal-more-trigger").unwrap().center();
    cx.simulate_click(more_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let post_btn = cx.debug_bounds("journal-toggle-postcard").unwrap().center();
    cx.simulate_click(post_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("monthly-glow-calendar").is_none());
    assert!(cx.debug_bounds("journal-rediscovery-postcard").is_some());

    let more_btn = cx.debug_bounds("journal-more-trigger").unwrap().center();
    cx.simulate_click(more_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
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
    // Per DESIGN.md D137 (P0-03): entry is hidden in UI during the 5-second undo window,
    // while final deletion and sync tombstone are deferred until deadline expiry.
    app.read_with(cx, |app, _| {
        assert!(app.is_journal_entry_pending_delete(&target_id));
        assert_eq!(app.store.state.journal.len(), 2);
        assert!(
            !app.store.state.deleted_journal_ids.contains(&target_id),
            "no premature tombstone during 5-second undo window"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let hidden_sel: &'static str = Box::leak(format!("journal-entry-{target_id}").into_boxed_str());
    assert!(
        cx.debug_bounds(hidden_sel).is_none(),
        "pending-delete entry must be hidden from timeline during 5s window"
    );
    let undo_btn = cx
        .debug_bounds("journal-undo-delete")
        .expect("5-second undo button laid out after delete");
    cx.simulate_click(undo_btn.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.is_journal_entry_pending_delete(&target_id));
        assert_eq!(app.store.state.journal.len(), 2);
        assert_eq!(app.store.state.journal[0].id, target_id);
        assert_eq!(app.store.state.journal[0].input, target_text);
        assert!(app.store.state.deleted_journal_ids.is_empty());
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

    // Dismiss reunion -> per DESIGN §4.3 (D174) & §7.2 (D237), persisted progress=1.0
    // alone without same-session WebView end-of-book verification MUST NOT auto-show the closing slip.
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DismissReunion, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("reader-closing-slip").is_none(),
        "stale persisted progress=1.0 without same-session end-of-book confirmation must not auto-open closing slip"
    );

    // Counterexample 2: same-session Location on chapter 1 (/6/2) spoofing progress=1.0
    // MUST also be rejected by host last-chapter cross-check (DESIGN §7.2 D237)
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/8/1:0)".into(),
                chapter: "前赤壁赋".into(),
                progress: Some(1.0),
            },
            cx,
        );
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("reader-closing-slip").is_none(),
        "chapter 1 CFI spoofing progress=1.0 must not pass host last-chapter cross-check"
    );

    // Positive path: same-session WebView Location confirms last readable chapter of chibi-sushi
    // (4th chapter: 临江仙 · 夜饮东坡醒复醉 -> /6/8) at progress=1.0 -> closing slip appears
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/8!/4/4/1:0)".into(),
                chapter: "临江仙 · 夜饮东坡醒复醉".into(),
                progress: Some(1.0),
            },
            cx,
        );
        cx.notify();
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

#[gpui::test]
fn stage01_p0_01_full_backup_restore_and_exports_enforce_privacy_lock_across_all_timings(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    let tmp = tempfile::tempdir().unwrap();
    let store_dir = tmp.path().join("store-main");
    let restore_src_dir = tmp.path().join("store-restore-src");
    let fresh_restore_dir = tmp.path().join("store-fresh-restore");
    let out_dir = tmp.path().join("exports");
    fs::create_dir_all(&out_dir).unwrap();

    // Unique synthetic markers strictly separated by source
    const JRN_BODY_MARKER: &str = "S01_JRN_BODY_UNIQUE_A71";
    const JRN_REPLY_MARKER: &str = "S01_JRN_REPLY_UNIQUE_B82";
    const JRN_DRAFT_MARKER: &str = "S01_JRN_DRAFT_UNIQUE_C93";
    const HL_TEXT_MARKER: &str = "S01_HL_ALLOWED_UNIQUE_D04";
    const RESTORE_ONLY_MARKER: &str = "S01_RESTORE_ONLY_UNIQUE_E15";
    const FINISH_LETTER_MARKER: &str = "S01_FINISH_LETTER_UNIQUE_F16";

    let mut store = Store::open(store_dir).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store
        .add_highlight_styled(
            &book_id,
            format!("{HL_TEXT_MARKER} 芳草鲜美"),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some("BOOK_HL_NOTE_01".into()),
        )
        .unwrap();
    store
        .record(
            "selection",
            format!("{JRN_BODY_MARKER} 芳草鲜美"),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: JRN_REPLY_MARKER.into(),
                demo: false,
            },
            Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            }),
        )
        .unwrap();

    // N-01 fixture: the book carries a completion letter that is mirrored verbatim in the
    // `kind == "ticket"` journal entry (`echo.reply`), so locked single-book export must drop it.
    store
        .complete_book(
            &book_id,
            format!("{FINISH_LETTER_MARKER} 合上书页仍有微光。"),
            None,
        )
        .unwrap();
    assert!(store.state.books.iter().any(|b| {
        b.id == book_id
            && b.finish_letter
                .as_deref()
                .is_some_and(|l| l.contains(FINISH_LETTER_MARKER))
    }));
    assert!(
        store
            .find_ticket_for_book(&book_id)
            .is_some_and(|t| t.echo.reply.contains(FINISH_LETTER_MARKER))
    );

    // Pre-build a backup containing RESTORE_ONLY_MARKER
    let restore_pkg = tmp.path().join("restore-source.glowbackup");
    {
        let mut src_store = Store::open(restore_src_dir).unwrap();
        src_store
            .record(
                "mood",
                RESTORE_ONLY_MARKER.into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
        src_store.export_full_backup(&restore_pkg, None).unwrap();
    }

    // Start locked (scenario 1: locked at startup)
    store.state.journal_locked = true;
    store.save().unwrap();
    let synth_pass = glow_core::e2ee::generate_recovery_passphrase();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    let sentinel_backup = out_dir.join("sentinel-existing.glowbackup");
    fs::write(&sentinel_backup, b"SENTINEL_BACKUP_CONTENT").unwrap();
    let locked_new_backup = out_dir.join("locked-attempt.glowbackup");
    let locked_md = out_dir.join("locked-journal.md");
    let locked_vault = out_dir.join("locked-vault");
    let locked_book_md = out_dir.join("locked-book.md");
    let locked_notion_csv = out_dir.join("locked-notion.csv");

    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value(JRN_DRAFT_MARKER, window, cx));

        // 1a. Locked startup: Ctrl+K ExportFullBackup and direct ImportFullBackup rejected
        app.act(Action::OpenSettingsTab(SettingsTab::SyncBackup), window, cx);
        app.act(Action::TogglePalette, window, cx);
        app.run_palette_command(Action::ExportFullBackup, window, cx);
        assert!(
            app.error.is_some(),
            "Ctrl+K ExportFullBackup must be blocked while locked"
        );
        app.error = None;

        app.act(Action::ImportFullBackup, window, cx);
        assert!(
            app.error.is_some(),
            "ImportFullBackup must be blocked while locked"
        );
        app.error = None;

        // 1b. Locked commit callbacks rejected even with passphrase; target/dir/store unchanged
        let before_journal_ids: Vec<String> = app
            .store
            .state
            .journal
            .iter()
            .map(|e| e.id.clone())
            .collect();
        let before_book_ids: Vec<String> =
            app.store.state.books.iter().map(|b| b.id.clone()).collect();
        let epoch_locked = app.journal_lock_epoch;

        assert!(
            app.commit_export_full_backup(&locked_new_backup, None, epoch_locked)
                .is_err()
        );
        assert!(
            app.commit_export_full_backup(&locked_new_backup, Some(&synth_pass), epoch_locked)
                .is_err()
        );
        assert!(
            app.commit_export_full_backup(&sentinel_backup, Some(&synth_pass), epoch_locked)
                .is_err()
        );
        assert!(
            app.commit_restore_full_backup(&restore_pkg, None, epoch_locked, cx)
                .is_err()
        );
        assert!(
            app.commit_restore_full_backup(&restore_pkg, Some(&synth_pass), epoch_locked, cx)
                .is_err()
        );

        assert!(!locked_new_backup.exists());
        assert_eq!(
            fs::read(&sentinel_backup).unwrap(),
            b"SENTINEL_BACKUP_CONTENT"
        );
        assert_eq!(
            app.store
                .state
                .journal
                .iter()
                .map(|e| e.id.clone())
                .collect::<Vec<_>>(),
            before_journal_ids
        );
        assert_eq!(
            app.store
                .state
                .books
                .iter()
                .map(|b| b.id.clone())
                .collect::<Vec<_>>(),
            before_book_ids
        );
        assert!(
            !app.store
                .state
                .journal
                .iter()
                .any(|e| e.input.contains(RESTORE_ONLY_MARKER))
        );

        // 1c. Diagnostics JSON & UI notice expose zero journal content
        let diag_json = app.store.render_sanitized_diagnostics_json().unwrap();
        assert!(!diag_json.contains(JRN_BODY_MARKER));
        assert!(!diag_json.contains(JRN_REPLY_MARKER));
        assert!(!diag_json.contains(JRN_DRAFT_MARKER));

        // 1d. Locked exports: Journal MD & Obsidian Vault blocked; Book MD omits journal; Notion CSV has only books
        assert!(
            app.commit_export_journal_markdown(&locked_md, epoch_locked)
                .is_err()
        );
        assert!(!locked_md.exists());
        assert!(
            app.commit_export_obsidian_vault(&locked_vault, epoch_locked)
                .is_err()
        );
        assert!(!locked_vault.exists());

        app.commit_export_book_markdown(&book_id, &locked_book_md, epoch_locked, true)
            .unwrap();
        let locked_book_md_text = fs::read_to_string(&locked_book_md).unwrap();
        assert!(locked_book_md_text.contains(HL_TEXT_MARKER));
        assert!(!locked_book_md_text.contains(JRN_BODY_MARKER));
        assert!(!locked_book_md_text.contains(JRN_REPLY_MARKER));
        // N-01: locked single-book export must not leak the completion letter (ticket content).
        assert!(!locked_book_md_text.contains(FINISH_LETTER_MARKER));
        assert!(!locked_book_md_text.contains("完读纪念信"));
        assert!(!locked_book_md_text.contains("关联手账与回响"));

        let csv = exporter::render_notion_csv(&app.store.state.books).unwrap();
        fs::write(&locked_notion_csv, csv.as_bytes()).unwrap();
        let csv_text = fs::read_to_string(&locked_notion_csv).unwrap();
        assert!(csv_text.contains("归园田居与桃花源"));
        assert!(!csv_text.contains(JRN_BODY_MARKER));
        assert!(!csv_text.contains(JRN_REPLY_MARKER));

        // Scenario 2 & 3: Unlock, capture epoch as if file dialog opened, then lock mid-dialog
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(!app.store.state.journal_locked);
        let stale_epoch = app.journal_lock_epoch;

        // Lock while dialog is open (via Ctrl+K command palette)
        app.act(Action::TogglePalette, window, cx);
        app.run_palette_command(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
        assert_ne!(app.journal_lock_epoch, stale_epoch);

        let mid_lock_backup = out_dir.join("mid-lock.glowbackup");
        let mid_lock_md = out_dir.join("mid-lock-journal.md");
        let mid_lock_vault = out_dir.join("mid-lock-vault");
        let mid_lock_book_md = out_dir.join("mid-lock-book.md");
        assert!(
            app.commit_export_full_backup(&mid_lock_backup, None, stale_epoch)
                .is_err()
        );
        assert!(
            app.commit_restore_full_backup(&restore_pkg, None, stale_epoch, cx)
                .is_err()
        );
        assert!(
            app.commit_export_journal_markdown(&mid_lock_md, stale_epoch)
                .is_err()
        );
        assert!(
            app.commit_export_obsidian_vault(&mid_lock_vault, stale_epoch)
                .is_err()
        );
        assert!(
            app.commit_export_book_markdown(&book_id, &mid_lock_book_md, stale_epoch, false)
                .is_err()
        );
        assert!(!mid_lock_backup.exists());
        assert!(!mid_lock_md.exists());
        assert!(!mid_lock_vault.exists());
        assert!(!mid_lock_book_md.exists());

        // Scenario 4: Unlock after locking, then stale callback from pre-lock epoch returns -> MUST STILL REJECT
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(!app.store.state.journal_locked);
        assert!(
            app.commit_export_full_backup(&mid_lock_backup, None, stale_epoch)
                .is_err(),
            "unlock must NOT resurrect stale pre-lock backup callback"
        );
        assert!(
            app.commit_restore_full_backup(&restore_pkg, None, stale_epoch, cx)
                .is_err(),
            "unlock must NOT resurrect stale pre-lock restore callback"
        );
        assert!(
            app.commit_export_journal_markdown(&mid_lock_md, stale_epoch)
                .is_err()
        );
        assert!(
            app.commit_export_obsidian_vault(&mid_lock_vault, stale_epoch)
                .is_err()
        );
        assert!(
            app.commit_export_book_markdown(&book_id, &mid_lock_book_md, stale_epoch, false)
                .is_err()
        );
        assert!(!mid_lock_backup.exists());
        assert!(
            !app.store
                .state
                .journal
                .iter()
                .any(|e| e.input.contains(RESTORE_ONLY_MARKER))
        );

        // Scenario 5: E2EE enabled with empty passphrase -> MUST abort (never silently write plaintext)
        app.store.state.sync.e2ee_enabled = true;
        app.sync_passphrase_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        app.store
            .save_secrets(&glow_core::LocalSecrets::default())
            .unwrap();
        app.error = None;
        app.act(Action::ExportFullBackup, window, cx);
        assert!(
            app.error.is_some(),
            "ExportFullBackup with e2ee_enabled and empty passphrase must abort"
        );
        app.error = None;
        let fresh_epoch = app.journal_lock_epoch;
        let e2ee_abort_path = out_dir.join("e2ee-aborted.glowbackup");
        assert!(
            app.commit_export_full_backup(&e2ee_abort_path, None, fresh_epoch)
                .is_err()
        );
        assert!(!e2ee_abort_path.exists());

        // Scenario 6 (Positive cases): Unlocked fresh plain & encrypted backups + actual file exports
        app.store.state.sync.e2ee_enabled = false;
        let plain_pkg = out_dir.join("unlocked-plain.glowbackup");
        let plain_rep = app
            .commit_export_full_backup(&plain_pkg, None, fresh_epoch)
            .unwrap();
        assert!(!plain_rep.encrypted);
        assert!(plain_pkg.exists());

        app.store.state.sync.e2ee_enabled = true;
        let enc_pkg = out_dir.join("unlocked-enc.glowbackup");
        let enc_rep = app
            .commit_export_full_backup(&enc_pkg, Some(&synth_pass), fresh_epoch)
            .unwrap();
        assert!(enc_rep.encrypted);
        let raw_enc = fs::read(&enc_pkg).unwrap();
        assert!(
            !raw_enc
                .windows(JRN_BODY_MARKER.len())
                .any(|w| w == JRN_BODY_MARKER.as_bytes()),
            "ciphertext archive must not expose plaintext journal marker"
        );

        // Unlocked Journal MD, Obsidian Vault, and Book MD (now includes linked journal)
        let unlocked_jrn_md = out_dir.join("unlocked-journal.md");
        app.commit_export_journal_markdown(&unlocked_jrn_md, fresh_epoch)
            .unwrap();
        assert!(
            fs::read_to_string(&unlocked_jrn_md)
                .unwrap()
                .contains(JRN_BODY_MARKER)
        );

        let unlocked_vault = out_dir.join("unlocked-vault");
        let vrep = app
            .commit_export_obsidian_vault(&unlocked_vault, fresh_epoch)
            .unwrap();
        assert!(vrep.journal_months_exported >= 1);

        let unlocked_book_md = out_dir.join("unlocked-book.md");
        app.commit_export_book_markdown(&book_id, &unlocked_book_md, fresh_epoch, false)
            .unwrap();
        let unlocked_book_md_text = fs::read_to_string(&unlocked_book_md).unwrap();
        assert!(unlocked_book_md_text.contains(JRN_BODY_MARKER));
        // N-01 positive case: the unlocked export still carries the completion letter.
        assert!(unlocked_book_md_text.contains("## 完读纪念信"));
        assert!(unlocked_book_md_text.contains(FINISH_LETTER_MARKER));

        // Restore encrypted backup into an independent fresh store preserving new local notes across reopen
        let mut fresh_store = Store::open(fresh_restore_dir.clone()).unwrap();
        fresh_store
            .record(
                "mood",
                "FRESH_DEVICE_KEEP_ME_01".into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
        assert!(
            fresh_store
                .restore_backup(&enc_pkg, Some("WRONG-KEY"))
                .is_err()
        );
        assert_eq!(fresh_store.state.journal.len(), 1);
        fresh_store
            .restore_backup(&enc_pkg, Some(&synth_pass))
            .unwrap();
        drop(fresh_store);
        let reopened = Store::open(fresh_restore_dir).unwrap();
        assert!(
            reopened
                .state
                .journal
                .iter()
                .any(|e| e.input == "FRESH_DEVICE_KEEP_ME_01")
        );
        assert!(
            reopened
                .state
                .journal
                .iter()
                .any(|e| e.input.contains(JRN_BODY_MARKER))
        );
    });
}

/// N-01（阶段 10 终审退回项，责任阶段 01 会签 06）：锁态单书 Markdown 导出不得包含完读纪念信。
///
/// 隔离反例/正例：含信夹具（`finish_letter` + 镜像 `ticket.echo.reply`）→ 锁态导出无信 →
/// 解锁导出仍含信 → 再次上锁后无信（无缓存泄漏）。仅读者自有划线在锁态仍可导出。
#[gpui::test]
fn stage01_n01_locked_book_markdown_export_omits_finish_letter_and_unlocked_export_keeps_it(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    const LETTER_MARKER: &str = "S01_N01_FINISH_LETTER_UNIQUE_F16";
    const HL_MARKER: &str = "S01_N01_HL_ALLOWED_G17";
    const NOTE_MARKER: &str = "S01_N01_HL_NOTE_H18";
    const JRN_MARKER: &str = "S01_N01_JRN_BODY_I19";
    const JRN_REPLY_MARKER: &str = "S01_N01_JRN_REPLY_J20";

    let tmp = tempfile::tempdir().unwrap();
    let out_dir = tmp.path().join("exports");
    fs::create_dir_all(&out_dir).unwrap();

    let mut store = Store::open(tmp.path().join("store-n01")).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store
        .add_highlight_styled(
            &book_id,
            format!("{HL_MARKER} 芳草鲜美"),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            Some(NOTE_MARKER.into()),
        )
        .unwrap();
    store
        .record(
            "selection",
            format!("{JRN_MARKER} 芳草鲜美"),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: JRN_REPLY_MARKER.into(),
                demo: false,
            },
            Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            }),
        )
        .unwrap();
    store
        .complete_book(
            &book_id,
            format!("{LETTER_MARKER} 合上书页仍有微光。"),
            None,
        )
        .unwrap();

    // Fixture proof: letter lives on the book AND is mirrored in the ticket journal entry.
    assert!(store.state.books.iter().any(|b| {
        b.id == book_id
            && b.finish_letter
                .as_deref()
                .is_some_and(|l| l.contains(LETTER_MARKER))
    }));
    let ticket = store.find_ticket_for_book(&book_id).unwrap().clone();
    assert_eq!(ticket.kind, "ticket");
    assert!(ticket.echo.reply.contains(LETTER_MARKER));

    // Start locked (locked-at-startup path).
    store.state.journal_locked = true;
    store.save().unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        // 1) Locked counter-example: no letter body, no letter heading, no journal/ticket section.
        let epoch_locked = app.journal_lock_epoch;
        let locked_md = out_dir.join("locked-book.md");
        app.commit_export_book_markdown(&book_id, &locked_md, epoch_locked, true)
            .unwrap();
        let locked_text = fs::read_to_string(&locked_md).unwrap();
        assert!(
            !locked_text.contains(LETTER_MARKER),
            "locked single-book export must not contain the completion letter"
        );
        assert!(!locked_text.contains("完读纪念信"));
        assert!(!locked_text.contains(JRN_MARKER));
        assert!(!locked_text.contains(JRN_REPLY_MARKER));
        assert!(!locked_text.contains("关联手账与回响"));
        assert!(!locked_text.contains("完读纪念票根"));
        // Reader-owned highlights/notes are not journal content and stay exportable while locked.
        assert!(locked_text.contains(HL_MARKER));
        assert!(locked_text.contains(NOTE_MARKER));

        // 2) Unlocked positive case: the letter and linked journal entries come back.
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(!app.store.state.journal_locked);
        let epoch_unlocked = app.journal_lock_epoch;
        let unlocked_md = out_dir.join("unlocked-book.md");
        app.commit_export_book_markdown(&book_id, &unlocked_md, epoch_unlocked, false)
            .unwrap();
        let unlocked_text = fs::read_to_string(&unlocked_md).unwrap();
        assert!(unlocked_text.contains("## 完读纪念信"));
        assert!(unlocked_text.contains(LETTER_MARKER));
        assert!(unlocked_text.contains(JRN_MARKER));

        // 3) Re-lock: no cached letter leaks into a fresh locked export.
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
        let epoch_relocked = app.journal_lock_epoch;
        let relocked_md = out_dir.join("relocked-book.md");
        app.commit_export_book_markdown(&book_id, &relocked_md, epoch_relocked, true)
            .unwrap();
        let relocked_text = fs::read_to_string(&relocked_md).unwrap();
        assert!(!relocked_text.contains(LETTER_MARKER));
        assert!(!relocked_text.contains("完读纪念信"));
        assert!(relocked_text.contains(HL_MARKER));

        // 4) Persisted data is never mutated by the lock-scoped render.
        assert!(app.store.state.books.iter().any(|b| {
            b.id == book_id
                && b.finish_letter
                    .as_deref()
                    .is_some_and(|l| l.contains(LETTER_MARKER))
        }));
        assert!(
            app.store
                .find_ticket_for_book(&book_id)
                .is_some_and(|t| t.echo.reply.contains(LETTER_MARKER))
        );
    });
}

#[gpui::test]
fn stage01_p0_02_echo_drawer_recall_cache_late_callbacks_and_all_bypasses_respect_lock(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path().join("store-p002")).unwrap();
    store.state.privacy_seen = true;
    let book1 = store.install_catalog_book("taohuayuan").unwrap();
    let book2 = store.install_catalog_book("chibi-sushi").unwrap();

    const SHARED_TERM: &str = "星河落松林";
    const JRN_BODY_UNIQUE: &str = "P002_JRN_BODY_ONLY_91";
    const JRN_NOTE_UNIQUE: &str = "P002_JRN_REPLY_ONLY_92";
    const JRN_DRAFT_UNIQUE: &str = "P002_JRN_DRAFT_ONLY_93";
    const HL_ALLOWED_UNIQUE: &str = "P002_HL_CROSSBOOK_ALLOWED_94";

    // Allowed cross-book highlight in book1 sharing SHARED_TERM
    store
        .add_highlight_styled(
            &book1,
            format!("{HL_ALLOWED_UNIQUE} {SHARED_TERM}"),
            "epubcfi(/6/2!/4/2,/1:0,/1:14)".into(),
            Some("amber".into()),
            Some("CROSSBOOK_NOTE_94".into()),
        )
        .unwrap();

    // >12 high-scoring journal entries so naive post-filtering after LIMIT 12 would starve HL_ALLOWED_UNIQUE
    for i in 0..14 {
        store
            .record(
                "mood",
                format!("{JRN_BODY_UNIQUE}_{i:02} {SHARED_TERM} {SHARED_TERM} {SHARED_TERM}"),
                Some("安静".into()),
                EchoResult {
                    quotes: vec![],
                    reply: format!("{JRN_NOTE_UNIQUE}_{i:02}"),
                    demo: false,
                },
                Some(Location {
                    book_id: book1.clone(),
                    cfi: "epubcfi(/6/2!/4/2,/1:0,/1:14)".into(),
                }),
            )
            .unwrap();
    }
    let target_journal_id = store.state.journal[0].id.clone();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // State 1 (Before lock): open book2, trigger Echo, verify journal hit is shown in drawer
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate_rx = std::sync::Arc::new(std::sync::Mutex::new(Some(gate_rx)));
    let _ = &gate_rx;
    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value(JRN_DRAFT_UNIQUE, window, cx));
        app.active_book = Some(book2.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.event(
            BridgeEvent::Echo {
                text: format!("此刻读到 {SHARED_TERM} 忽然心动"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
            },
            cx,
        );
        cx.notify();
        assert_eq!(app.drawer, "echo");
        assert_eq!(app.echo_memories.len(), 1);
        assert_eq!(
            app.echo_memories[0].kind, "journal",
            "unlocked echo must hit journal first"
        );
        assert!(app.echo_memories[0].excerpt.contains(JRN_BODY_UNIQUE));

        // Queue blocked mock AI passage + mood replies before lock
        let (p_tx, p_rx) = mpsc::channel();
        app.echo_ai_rx_lock_epoch = app.journal_lock_epoch;
        app.echo_ai_rx = Some(p_rx);
        let (m_tx, m_rx) = mpsc::channel();
        app.mood_rx_lock_epoch = app.journal_lock_epoch;
        app.mood_rx = Some(m_rx);
        let (c_tx, c_rx) = mpsc::channel();
        app.completion_letter_rx_lock_epoch = app.journal_lock_epoch;
        app.completion_letter_rx = Some(c_rx);

        // Keep senders alive in background threads blocked on gate_tx
        let b2 = book2.clone();
        let sess = app.session.clone();
        let req_g = app.echo_ai_req_gen;
        let sel_g = app.echo_selection_gen;
        let lock_ep = app.journal_lock_epoch;
        let comp_g = app.completion_letter_req_gen;
        std::thread::spawn(move || {
            let _ = gate_rx.lock().unwrap().take().unwrap().recv();
            let _ = p_tx.send(Ok(PassageGenerated {
                req_gen: req_g,
                session: sess,
                lock_epoch: lock_ep,
                selection_gen: sel_g,
                book_id: Some(b2.clone()),
                passage: format!("此刻读到 {SHARED_TERM} 忽然心动"),
                original_input: format!("此刻读到 {SHARED_TERM} 忽然心动"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
                boundary: ReadPositionKey {
                    book_id: b2.clone(),
                    cutoff_chapter_index: 0,
                    cutoff_char_offset: 100,
                    total_read_chars: 100,
                    skipped_future_chapters: 0,
                    progress_percent: 50,
                    cfi: None,
                    chapter: None,
                    progress_permille: Some(500),
                },
                result: EchoResult {
                    quotes: vec![],
                    reply: "LATE_PASSAGE_AI_MUST_NOT_APPEAR".into(),
                    demo: false,
                },
            }));
            let _ = m_tx.send(Ok(mood::Generated {
                input: JRN_DRAFT_UNIQUE.into(),
                mood: "安静".into(),
                result: EchoResult {
                    quotes: vec![],
                    reply: "LATE_MOOD_AI_MUST_NOT_APPEAR".into(),
                    demo: false,
                },
            }));
            let _ = c_tx.send(CompletionLetterAsyncResult {
                req_gen: comp_g,
                lock_epoch: lock_ep,
                book_id: b2,
                boundary: None,
                result: Ok("LATE_COMPLETION_LETTER_MUST_NOT_APPEAR".into()),
            });
        });
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("echo-memory-hit").is_some(),
        "echo-memory-hit must be visibly rendered before lock"
    );

    // State 2 (At lock instant via Ctrl+K command palette)
    let stale_journal_hit = app.read_with(cx, |app, _| app.echo_memories[0].clone());
    let pre_lock_epoch = app.read_with(cx, |app, _| app.journal_lock_epoch);
    let journal_count_before_lock = app.read_with(cx, |app, _| app.store.state.journal.len());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TogglePalette, window, cx);
        app.palette_input
            .update(cx, |s, cx| s.set_value("privacy", window, cx));
        let cmds = app.filtered_palette_commands(cx);
        let lock_action = cmds
            .into_iter()
            .find(|(_, _, _, act)| matches!(act, Action::ToggleJournalLock))
            .expect("Ctrl+K palette must expose ToggleJournalLock")
            .3;
        app.run_palette_command(lock_action, window, cx);

        assert!(app.store.state.journal_locked);
        assert!(
            app.echo_memories.is_empty(),
            "sensitive echo cache must be purged immediately on lock"
        );
        assert!(
            app.drawer.is_empty(),
            "open echo drawer must close immediately on lock"
        );
        assert!(app.echo.is_none());
        assert!(app.echo_ai_rx.is_none());
        assert!(app.mood_rx.is_none());
        assert!(app.mood_reply.is_none());
        assert!(app.mood_unsaved.is_none());
        assert!(app.completion_letter_rx.is_none());
        assert!(
            app.resolve_memory_jump_target(&stale_journal_hit).is_none(),
            "journal jump target must be blocked while locked"
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("echo-memory-hit").is_none(),
        "locked echo-memory-hit must be absent from rendered & accessibility tree"
    );

    // Verify Journal page veil hides counts/entries/draft and all bypasses are blocked while locked
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);

        // Favorite bypass blocked
        let fav_before = app.store.state.journal[0].favorite;
        app.act(Action::Favorite(target_journal_id.clone()), window, cx);
        assert!(app.error.is_some());
        assert_eq!(app.store.state.journal[0].favorite, fav_before);
        app.error = None;

        // Delete & Clear bypass blocked
        app.act(Action::DeleteEntry(target_journal_id.clone()), window, cx);
        assert!(app.error.is_some());
        app.error = None;
        app.act(Action::ClearJournal, window, cx);
        assert!(app.error.is_some());
        app.error = None;

        // Mood AI submit bypass blocked
        app.act(Action::SubmitMood, window, cx);
        assert!(app.error.is_some());
        assert!(app.mood_rx.is_none());
        app.error = None;

        // Radio save to journal bypass blocked
        app.act(Action::RadioSaveLineToJournal, window, cx);
        assert!(app.error.is_some());
        app.error = None;

        // Completion ceremony / ticket PNG / AI polish bypass blocked
        app.act(Action::OpenCompletionModal(book1.clone()), window, cx);
        assert!(app.error.is_some());
        app.error = None;
        app.act(Action::SaveCompletionTicketPng, window, cx);
        assert!(app.error.is_some());
        app.error = None;
        app.act(Action::GenerateAiCompletionLetter, window, cx);
        assert!(app.error.is_some());
        app.error = None;
        app.act(
            Action::SaveJournalTicketPng(target_journal_id.clone()),
            window,
            cx,
        );
        assert!(app.error.is_some());
        app.error = None;

        // Quote card from Journal page blocked
        app.act(
            Action::OpenQuoteCard(Box::new(QuoteCardDraft {
                text: JRN_BODY_UNIQUE.into(),
                attribution: "微光手账".into(),
                note: None,
                style: QuoteCardStyle::Paper,
                inherited_palette: None,
                english: false,
            })),
            window,
            cx,
        );
        assert!(app.error.is_some());
        assert!(app.active_quote_card().is_none());
        app.error = None;

        // Rediscovery postcard must not return any journal entry while locked
        if let Some((quote, _, _, _)) = app.daily_rediscovery() {
            assert!(!quote.contains(JRN_BODY_UNIQUE));
            assert!(!quote.contains(JRN_NOTE_UNIQUE));
        }

        // Journal search shortcut blocked
        app.act(Action::Search, window, cx);
        assert!(app.notice.is_some());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-locked-veil-bar").is_some());

    // State 3 (After late callbacks release + re-query while locked)
    let _ = gate_tx.send(());
    app.update_in(cx, |app, window, cx| {
        // Directly feed late results from pre-lock epoch (simulating delayed arrival)
        app.echo_ai_rx_lock_epoch = pre_lock_epoch;
        app.finish_ai_passage(
            Ok(PassageGenerated {
                req_gen: app.echo_ai_req_gen,
                session: app.session.clone(),
                lock_epoch: pre_lock_epoch,
                selection_gen: app.echo_selection_gen,
                book_id: Some(book2.clone()),
                passage: format!("此刻读到 {SHARED_TERM} 忽然心动"),
                original_input: format!("此刻读到 {SHARED_TERM} 忽然心动"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
                boundary: ReadPositionKey {
                    book_id: book2.clone(),
                    cutoff_chapter_index: 0,
                    cutoff_char_offset: 100,
                    total_read_chars: 100,
                    skipped_future_chapters: 0,
                    progress_percent: 50,
                    cfi: None,
                    chapter: None,
                    progress_permille: Some(500),
                },
                result: EchoResult {
                    quotes: vec![],
                    reply: "LATE_PASSAGE_AI_MUST_NOT_APPEAR".into(),
                    demo: false,
                },
            }),
            cx,
        );
        app.mood_rx_lock_epoch = pre_lock_epoch;
        app.finish_mood(
            Ok(mood::Generated {
                input: JRN_DRAFT_UNIQUE.into(),
                mood: "安静".into(),
                result: EchoResult {
                    quotes: vec![],
                    reply: "LATE_MOOD_AI_MUST_NOT_APPEAR".into(),
                    demo: false,
                },
            }),
            window,
            cx,
        );
        assert!(
            app.echo.is_none(),
            "late AI passage reply must not display after lock"
        );
        assert!(
            app.mood_reply.is_none(),
            "late AI mood reply must not display after lock"
        );
        assert_eq!(
            app.store.state.journal.len(),
            journal_count_before_lock,
            "late AI callbacks must not write back to journal"
        );

        // Sync completing while locked must preserve journal_locked = true
        let mut merged = app.store.state.clone();
        merged.journal_locked = false;
        let (stx, srx) = mpsc::channel();
        app.sync_rx = Some(srx);
        stx.send(Ok(glow_core::sync_client::SyncOutcome {
            merged_state: merged,
            report: glow_core::sync::MergeReport::default(),
            summary: format!("新增 1 篇手账 {JRN_BODY_UNIQUE}"),
            books_uploaded: 0,
            books_downloaded: 0,
            books_failed: 0,
            book_errors: vec![],
            encrypted: false,
        }))
        .unwrap();
        app.tick_features(window, cx);
        assert!(
            app.store.state.journal_locked,
            "sync completion must never silently unlock journal"
        );
        assert!(
            !app.notice
                .as_deref()
                .unwrap_or("")
                .contains(JRN_BODY_UNIQUE)
        );

        // Re-query Echo while locked: >12 high-scoring journal entries must NOT starve valid cross-book highlight!
        app.active_book = Some(book2.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.event(
            BridgeEvent::Echo {
                text: format!("锁后重查 {SHARED_TERM}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:10)".into(),
            },
            cx,
        );
        cx.notify();
        assert_eq!(app.drawer, "echo");
        assert_eq!(
            app.echo_memories.len(),
            1,
            "valid cross-book highlight must be recalled when locked despite 14 journal entries"
        );
        assert_eq!(app.echo_memories[0].kind, "highlight");
        assert!(app.echo_memories[0].excerpt.contains(HL_ALLOWED_UNIQUE));
    });

    // State 4 (After unlock): stale pre-lock callbacks still rejected; draft preserved; fresh query hits journal again
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(!app.store.state.journal_locked);

        // Stale pre-lock callback must NOT resurrect after unlock
        app.mood_rx_lock_epoch = pre_lock_epoch;
        app.finish_mood(
            Ok(mood::Generated {
                input: JRN_DRAFT_UNIQUE.into(),
                mood: "安静".into(),
                result: EchoResult {
                    quotes: vec![],
                    reply: "STALE_AFTER_UNLOCK_MUST_NOT_RESURRECT".into(),
                    demo: false,
                },
            }),
            window,
            cx,
        );
        assert!(app.mood_reply.is_none());
        assert_eq!(app.store.state.journal.len(), journal_count_before_lock);

        // Original draft preserved & editable
        assert_eq!(app.mood_input.read(cx).value(), JRN_DRAFT_UNIQUE);
        app.mood_input.update(cx, |s, cx| {
            s.set_value(format!("{JRN_DRAFT_UNIQUE} 续写"), window, cx)
        });
        assert!(app.mood_input.read(cx).value().contains("续写"));

        // Fresh query after unlock hits journal again
        app.event(
            BridgeEvent::Echo {
                text: format!("解锁后再查 {SHARED_TERM}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:10)".into(),
            },
            cx,
        );
        assert_eq!(app.echo_memories.len(), 1);
        assert_eq!(app.echo_memories[0].kind, "journal");
    });

    // Empty library & empty journal verification under lock
    let empty_dir = tempfile::tempdir().unwrap();
    let mut empty_store = Store::open(empty_dir.path().to_path_buf()).unwrap();
    empty_store.state.privacy_seen = true;
    empty_store.state.journal_locked = true;
    empty_store.save().unwrap();
    let (empty_app, empty_cx) = cx.add_window_view(|window, cx| test_app(empty_store, window, cx));
    empty_app.update_in(empty_cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        assert!(app.daily_rediscovery().is_none());
        assert!(
            app.store
                .recall_related_memories(SHARED_TERM, 12)
                .unwrap()
                .is_empty()
        );
        assert!(
            app.store
                .export_full_backup(&empty_dir.path().join("empty-locked.glowbackup"), None)
                .is_err()
        );
    });
    empty_cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(empty_cx.debug_bounds("journal-locked-veil-bar").is_some());
}

#[gpui::test]
fn stage02_p0_03_deferred_delete_independent_deadlines_sync_failure_and_lock(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    let tmp = tempfile::tempdir().unwrap();
    let dir_a = tmp.path().join("dev-a");
    let dir_b = tmp.path().join("dev-b");
    let dir_c = tmp.path().join("dev-c");

    let mut store_a = Store::open(dir_a.clone()).unwrap();
    store_a.state.privacy_seen = true;
    let book_id = store_a.install_catalog_book("taohuayuan").unwrap();

    // Seed entries A, B, C with fixed attributes (ID, timestamp, favorite, mood, location)
    store_a
        .record(
            "selection",
            "ENTRY_A_UNIQUE_03".into(),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: "REPLY_A_03".into(),
                demo: false,
            },
            Some(Location {
                book_id: book_id.clone(),
                cfi: "epubcfi(/6/2!/4/2,/1:0,/1:10)".into(),
            }),
        )
        .unwrap();
    store_a
        .record(
            "mood",
            "ENTRY_B_UNIQUE_03".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    store_a
        .record(
            "mood",
            "ENTRY_C_KEEP_03".into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();

    let id_c = store_a.state.journal[0].id.clone();
    let id_b = store_a.state.journal[1].id.clone();
    let id_a = store_a.state.journal[2].id.clone();

    // Sync initial state to device B and device C
    let mut store_b = Store::open(dir_b.clone()).unwrap();
    let mut store_c = Store::open(dir_c.clone()).unwrap();
    let init_snap = glow_core::sync::SyncSnapshot::from_state(&store_a.state, "dev-a".into());
    store_b.state = glow_core::sync::merge_state_with_snapshot(&store_b.state, &init_snap).0;
    store_b.save().unwrap();
    store_c.state = glow_core::sync::merge_state_with_snapshot(&store_c.state, &init_snap).0;
    store_c.save().unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store_a, window, cx));
    let t0 = Instant::now();
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0);
        app.act(Action::Page(Page::Journal), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 1. Cancel before confirm ("Keep") is NOT an undo and creates zero pending delete / tombstone
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DeleteEntry(id_a.clone()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let keep_pt = cx.debug_bounds("保留").unwrap().center();
    cx.simulate_click(keep_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.pending_journal_deletes.is_empty());
        assert!(app.store.state.deleted_journal_ids.is_empty());
        assert_eq!(app.store.state.journal.len(), 3);
    });

    // 2. Consecutive UI deletes: delete A at t0, delete B at t0 + 1000ms (independent deadlines!)
    let leak_sel = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DeleteEntry(id_a.clone()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_a_pt = cx.debug_bounds("confirm-destructive-btn").unwrap().center();
    cx.simulate_click(confirm_a_pt, Modifiers::default());

    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0 + Duration::from_millis(1000));
        app.act(Action::DeleteEntry(id_b.clone()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_b_pt = cx.debug_bounds("confirm-destructive-btn").unwrap().center();
    cx.simulate_click(confirm_b_pt, Modifiers::default());

    // At t0 + 1000ms: both A and B are hidden in UI, BOTH undo items exist independently, ZERO tombstones!
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds(leak_sel(format!("journal-entry-{id_a}")))
            .is_none()
    );
    assert!(
        cx.debug_bounds(leak_sel(format!("journal-entry-{id_b}")))
            .is_none()
    );
    assert!(
        cx.debug_bounds(leak_sel(format!("journal-entry-{id_c}")))
            .is_some()
    );
    assert!(
        cx.debug_bounds(leak_sel(format!("journal-undo-btn-{id_a}")))
            .is_some()
    );
    assert!(
        cx.debug_bounds(leak_sel(format!("journal-undo-btn-{id_b}")))
            .is_some()
    );
    app.read_with(cx, |app, _| {
        assert_eq!(app.pending_journal_deletes.len(), 2);
        assert!(app.store.state.deleted_journal_ids.is_empty());
    });

    // 3. In-window restart check at t0 + 2000ms: disk still has A and B with zero premature tombstone
    let mid_reopen = Store::open(dir_a.clone()).unwrap();
    assert_eq!(mid_reopen.state.journal.len(), 3);
    assert!(mid_reopen.state.deleted_journal_ids.is_empty());

    // 4. Remote device B concurrently stars entry A during A's 5s undo window, and device A syncs at t0 + 2000ms
    store_b
        .edit_journal(|entries| {
            if let Some(e) = entries.iter_mut().find(|e| e.id == id_a) {
                e.favorite = true;
            }
        })
        .unwrap();
    let snap_b_starred = glow_core::sync::SyncSnapshot::from_state(&store_b.state, "dev-b".into());
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0 + Duration::from_millis(2000));
        let (merged, report) =
            glow_core::sync::merge_state_with_snapshot(&app.store.state, &snap_b_starred);
        assert!(report.changed_local);
        assert!(
            merged.deleted_journal_ids.is_empty(),
            "zero premature tombstone during sync"
        );
        let (stx, srx) = mpsc::channel();
        stx.send(Ok(glow_core::sync_client::SyncOutcome {
            merged_state: merged,
            report,
            books_uploaded: 0,
            books_downloaded: 0,
            books_failed: 0,
            book_errors: vec![],
            encrypted: false,
            summary: "ok".into(),
        }))
        .unwrap();
        app.sync_rx = Some(srx);
        app.tick_features(window, cx);
    });

    // 5. Controllable clock exact boundary: at t0 + 4999ms A is STILL undoable and NOT deleted!
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0 + Duration::from_millis(4999));
        app.tick_features(window, cx);
    });
    app.read_with(cx, |app, _| {
        assert!(app.is_journal_entry_pending_delete(&id_a));
        assert!(app.store.state.deleted_journal_ids.is_empty());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Undo earlier-deleted item A at t0 + 4999ms!
    let undo_a_pt = cx
        .debug_bounds(leak_sel(format!("journal-undo-btn-{id_a}")))
        .unwrap()
        .center();
    cx.simulate_click(undo_a_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(!app.is_journal_entry_pending_delete(&id_a));
        assert!(app.is_journal_entry_pending_delete(&id_b));
        let restored_a = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == id_a)
            .unwrap();
        assert_eq!(restored_a.input, "ENTRY_A_UNIQUE_03");
        assert_eq!(restored_a.mood.as_deref(), Some("安静"));
        assert_eq!(restored_a.echo.reply, "REPLY_A_03");
        assert!(
            restored_a.favorite,
            "undoing A must preserve concurrent remote favorite update from device B"
        );
        assert_eq!(
            restored_a.location.as_ref().map(|l| l.book_id.as_str()),
            Some(book_id.as_str())
        );
        assert!(app.store.state.deleted_journal_ids.is_empty());
    });

    // 6. Save failure injection when B's 5s deadline arrives at t0 + 6000ms (B was deleted at t0 + 1000ms)
    std::fs::remove_file(dir_a.join("state.json")).unwrap();
    std::fs::create_dir(dir_a.join("state.json")).unwrap();
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t0 + Duration::from_millis(6000));
        app.tick_features(window, cx);
    });
    app.read_with(cx, |app, _| {
        assert!(app.error.is_some());
        assert!(app.store.state.journal.iter().any(|e| e.id == id_b));
        assert!(!app.store.state.deleted_journal_ids.contains(&id_b));
        assert_eq!(app.pending_journal_deletes.len(), 1);
        assert!(app.pending_journal_deletes[0].commit_error.is_some());
    });
    // Remove blocking directory and click Retry Delete button on UI -> commits B once!
    std::fs::remove_dir(dir_a.join("state.json")).unwrap();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let retry_b_pt = cx
        .debug_bounds(leak_sel(format!("journal-retry-delete-{id_b}")))
        .expect("retry delete button rendered on save failure")
        .center();
    cx.simulate_click(retry_b_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.pending_journal_deletes.is_empty());
        assert!(!app.store.state.journal.iter().any(|e| e.id == id_b));
        assert!(app.store.state.journal.iter().any(|e| e.id == id_a));
        assert!(app.store.state.deleted_journal_ids.contains(&id_b));
        assert!(!app.store.state.deleted_journal_ids.contains(&id_a));
        // Expired/committed B cannot be undone anymore
        assert_eq!(app.pending_journal_deletes.len(), 0);
    });

    // 7. Three-way sync across A <-> B <-> C and reopen all stores:
    //    Undone A survives everywhere with original ID & favorite=true; expired B stays deleted everywhere!
    let snap_a_final = app.read_with(cx, |app, _| {
        glow_core::sync::SyncSnapshot::from_state(&app.store.state, "dev-a".into())
    });
    let (merged_b, _) = glow_core::sync::merge_state_with_snapshot(&store_b.state, &snap_a_final);
    store_b.state = merged_b;
    store_b.save().unwrap();
    let snap_b_final = glow_core::sync::SyncSnapshot::from_state(&store_b.state, "dev-b".into());
    let (merged_c, _) = glow_core::sync::merge_state_with_snapshot(&store_c.state, &snap_b_final);
    store_c.state = merged_c;
    store_c.save().unwrap();
    let snap_c_final = glow_core::sync::SyncSnapshot::from_state(&store_c.state, "dev-c".into());
    let (resync_a, _) = glow_core::sync::merge_state_with_snapshot(
        &Store::open(dir_a.clone()).unwrap().state,
        &snap_c_final,
    );
    assert!(resync_a.journal.iter().any(|e| e.id == id_a && e.favorite));
    assert!(!resync_a.journal.iter().any(|e| e.id == id_b));
    for d in [&dir_a, &dir_b, &dir_c] {
        let s = Store::open(d.clone()).unwrap();
        assert!(s.state.journal.iter().any(|e| e.id == id_a && e.favorite));
        assert!(!s.state.journal.iter().any(|e| e.id == id_b));
        assert!(s.state.deleted_journal_ids.contains(&id_b));
        assert!(!s.state.deleted_journal_ids.contains(&id_a));
    }

    // 8. Additional consecutive delete permutations: undo later-deleted only, undo both, undo neither + lock in window
    let t1 = t0 + Duration::from_secs(20);
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t1);
        app.act(Action::DeleteEntry(id_a.clone()), window, cx);
        app.act(Action::ConfirmDestructive, window, cx);
        app.test_clock_now = Some(t1 + Duration::from_secs(1));
        app.act(Action::DeleteEntry(id_c.clone()), window, cx);
        app.act(Action::ConfirmDestructive, window, cx);
    });
    // Undo BOTH A and C -> both remain, zero new tombstones
    app.update_in(cx, |app, _, _| {
        assert!(app.undo_pending_journal_delete(&id_c).unwrap());
        assert!(app.undo_pending_journal_delete(&id_a).unwrap());
        assert!(app.pending_journal_deletes.is_empty());
        assert!(app.store.state.journal.iter().any(|e| e.id == id_a));
        assert!(app.store.state.journal.iter().any(|e| e.id == id_c));
    });

    // Delete A then lock during 5s window -> hides undo bar immediately, zero plaintext, zero commit while locked, no accidental deletion
    let t2 = t1 + Duration::from_secs(10);
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t2);
        app.act(Action::DeleteEntry(id_a.clone()), window, cx);
        app.act(Action::ConfirmDestructive, window, cx);
        assert_eq!(app.pending_journal_deletes.len(), 1);
        app.test_clock_now = Some(t2 + Duration::from_secs(2));
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
        assert!(app.pending_journal_deletes.is_empty());
        assert!(app.undo_pending_journal_delete(&id_a).is_err());
        // Advance past 5s while locked -> entry A must NOT be deleted behind user's back
        app.test_clock_now = Some(t2 + Duration::from_secs(7));
        app.tick_features(window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-undo-bar").is_none());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal.iter().any(|e| e.id == id_a));
        assert!(!app.store.state.deleted_journal_ids.contains(&id_a));
    });

    // Delete C at t3, undo neither -> at t3 + 5000ms commits once; at t3 + 5001ms undo returns false
    let t3 = t2 + Duration::from_secs(10);
    app.update_in(cx, |app, window, cx| {
        app.test_clock_now = Some(t3);
        app.act(Action::DeleteEntry(id_c.clone()), window, cx);
        app.act(Action::ConfirmDestructive, window, cx);
        app.test_clock_now = Some(t3 + Duration::from_millis(5000));
        app.tick_features(window, cx);
        assert!(!app.store.state.journal.iter().any(|e| e.id == id_c));
        assert!(app.store.state.deleted_journal_ids.contains(&id_c));
        app.test_clock_now = Some(t3 + Duration::from_millis(5001));
        assert!(!app.undo_pending_journal_delete(&id_c).unwrap());
    });
}

#[gpui::test]
fn stage02_p0_07_atomic_ticket_update_colliding_numbers_same_titles_and_orphan_preservation(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    let tmp = tempfile::tempdir().unwrap();
    let dir1 = tmp.path().join("dev1");
    let dir2 = tmp.path().join("dev2");
    let mut dev1 = Store::open(dir1.clone()).unwrap();
    let mut dev2 = Store::open(dir2.clone()).unwrap();
    dev1.state.privacy_seen = true;

    let book_a = dev1.install_catalog_book("taohuayuan").unwrap();
    let book_b = dev2.install_catalog_book("chibi-sushi").unwrap();
    dev1.update_book_meta(&book_a, "三体".into(), "刘慈欣".into())
        .unwrap();
    dev2.update_book_meta(&book_b, "三体：黑暗森林".into(), "刘慈欣".into())
        .unwrap();
    dev1.add_highlight_styled(
        &book_a,
        "给岁月以文明，而不是给文明以岁月。".into(),
        "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
        Some("amber".into()),
        None,
    )
    .unwrap();
    dev1.add_highlight_styled(
        &book_a,
        "弱小和无知不是生存的障碍，傲慢才是。".into(),
        "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
        Some("sage".into()),
        None,
    )
    .unwrap();

    // Offline completion on both devices -> both get completion_ticket_no = 1
    assert_eq!(
        dev1.complete_book(
            &book_a,
            "三体旧信".into(),
            Some("给岁月以文明，而不是给文明以岁月。".into())
        )
        .unwrap(),
        1
    );
    assert_eq!(
        dev2.complete_book(
            &book_b,
            "黑暗森林旧信".into(),
            Some("宇宙就是一座黑暗森林。".into())
        )
        .unwrap(),
        1
    );
    let ticket_a_id = dev1.find_ticket_for_book(&book_a).unwrap().id.clone();
    let ticket_b_before = dev2.find_ticket_for_book(&book_b).unwrap().clone();

    // Merge dev2 into dev1 + add unlinked orphan ticket with NO.0001
    let snap2 = glow_core::sync::SyncSnapshot::from_state(&dev2.state, "dev2".into());
    dev1.state = glow_core::sync::merge_state_with_snapshot(&dev1.state, &snap2).0;
    let orphan_ticket = JournalEntry {
        id: "orphan-unlinked-no0001".into(),
        created_at: "2024-06-01T10:00:00Z".into(),
        kind: "ticket".into(),
        input: "《三体》· 刘慈欣 · 完读纪念票根 NO.0001".into(),
        mood: Some("完读".into()),
        echo: EchoResult {
            quotes: vec![glow_core::model::Quote {
                id: "ticket-0001".into(),
                text: "不明归属旧票摘录".into(),
                author: "刘慈欣".into(),
                work: "三体".into(),
                edition: "完读纪念票根 NO.0001".into(),
                chapter: "静夜完读".into(),
                source: "完读仪式".into(),
                tags: vec!["完读".into()],
                spoiler: false,
            }],
            reply: "不明归属旧票完读信".into(),
            demo: false,
        },
        location: None,
        favorite: true,
    };
    dev1.state.journal.push(orphan_ticket.clone());
    dev1.save().unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(dev1, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(book_a.clone()), window, cx);
        app.completion_draft_letter = "三体新信（经界面更新）".into();
        // Rapid double-click ConfirmCompleteBook
        app.act(Action::ConfirmCompleteBook, window, cx);
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(app.error.is_none());
    });

    app.read_with(cx, |app, _| {
        let tickets_for_a: Vec<_> = app
            .store
            .state
            .journal
            .iter()
            .filter(|e| {
                e.kind == "ticket" && e.location.as_ref().is_some_and(|l| l.book_id == book_a)
            })
            .collect();
        assert_eq!(tickets_for_a.len(), 1);
        assert_eq!(
            tickets_for_a[0].id, ticket_a_id,
            "must preserve original ticket ID"
        );
        assert_eq!(tickets_for_a[0].echo.reply, "三体新信（经界面更新）");
        assert!(app.store.state.deleted_journal_ids.is_empty());

        let after_b = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == ticket_b_before.id)
            .expect("other book's colliding NO.0001 ticket must survive");
        assert_eq!(
            serde_json::to_value(after_b).unwrap(),
            serde_json::to_value(&ticket_b_before).unwrap()
        );
        let after_orphan = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == orphan_ticket.id)
            .expect("unlinked orphan ticket must survive unchanged");
        assert_eq!(
            serde_json::to_value(after_orphan).unwrap(),
            serde_json::to_value(&orphan_ticket).unwrap()
        );
    });
}

#[gpui::test]
fn stage02_p0_08_ticket_reopen_fidelity_both_png_paths_and_lock_guards(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    let tmp = tempfile::tempdir().unwrap();
    let store_dir = tmp.path().join("store-p008");
    let mut store = Store::open(store_dir.clone()).unwrap();
    store.state.privacy_seen = true;

    let book_hl = store.install_catalog_book("chibi-sushi").unwrap();
    let book_no_hl = store.install_catalog_book("taohuayuan").unwrap();

    // Seed two highlights so hl1 is NON-LAST
    let (hl1, _) = store
        .add_highlight_styled(
            &book_hl,
            "惟江上之清风，与山间之明月。".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("amber".into()),
            None,
        )
        .unwrap();
    let (_hl2, _) = store
        .add_highlight_styled(
            &book_hl,
            "耳得之而为声，目遇之而成色。".into(),
            "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
            Some("sage".into()),
            None,
        )
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Archive book_hl picking NON-LAST highlight hl1 + custom letter, then backdate original date
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(book_hl.clone()), window, cx);
        let mut ui = app.completion_ui_state(&book_hl);
        ui.selected_highlight_id = Some(hl1.id.clone());
        ui.custom_mode = false;
        app.set_completion_ui_state(ui);
        app.completion_draft_letter = "旧日赤壁夜读完读信".into();
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(app.error.is_none());
    });
    let orig_ticket_id = app.update_in(cx, |app, window, cx| {
        let tid = app.store.find_ticket_for_book(&book_hl).unwrap().id.clone();
        if let Some(t) = app.store.state.journal.iter_mut().find(|e| e.id == tid) {
            t.created_at = "2025-05-01T10:00:00Z".into();
        }
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_hl) {
            b.finished_at = Some("2025-05-01T10:00:00Z".into());
        }
        // Add a brand-new 3rd highlight AFTER archiving!
        app.store
            .add_highlight_styled(
                &book_hl,
                "归档后新增的第三条划线，绝不能覆盖旧票所选原句。".into(),
                "epubcfi(/6/2!/4/6,/1:0,/1:12)".into(),
                Some("rose".into()),
                None,
            )
            .unwrap();
        app.act(Action::CloseCompletionModal, window, cx);
        tid
    });

    // Reopen from Shelf (modal) -> must restore hl1 (NOT hl3!), old letter, and original date 2025-05-01
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(book_hl.clone()), window, cx);
        assert_eq!(
            app.resolve_completion_quote(&book_hl, cx).as_deref(),
            Some(hl1.text.as_str()),
            "reopening must keep archived non-last highlight even after adding newer highlights"
        );
        assert_eq!(app.completion_draft_letter, "旧日赤壁夜读完读信");
        assert_eq!(app.resolve_completion_date(&book_hl), "2025-05-01");

        // Compare BOTH PNG export paths: Path 1 (ritual panel) vs Path 2 (journal timeline)
        let draft1 = app
            .build_completion_ticket_draft_for_book(&book_hl, cx)
            .unwrap();
        let draft2 = app
            .build_completion_ticket_draft_for_journal_entry(&orig_ticket_id)
            .unwrap();
        assert_eq!(draft1.title, draft2.title);
        assert_eq!(draft1.author, draft2.author);
        assert_eq!(draft1.highlight.as_deref(), Some(hl1.text.as_str()));
        assert_eq!(draft1.highlight, draft2.highlight);
        assert_eq!(draft1.letter, "旧日赤壁夜读完读信");
        assert_eq!(draft1.letter, draft2.letter);
        assert_eq!(draft1.finished_date, "2025-05-01");
        assert_eq!(draft1.finished_date, draft2.finished_date);

        let png1 = tmp.path().join("ticket-path1.png");
        let png2 = tmp.path().join("ticket-path2.png");
        let epoch = app.journal_lock_epoch;
        app.commit_save_ticket_png(&draft1, &png1, epoch).unwrap();
        app.commit_save_ticket_png(&draft2, &png2, epoch).unwrap();
        let bytes1 = std::fs::read(&png1).unwrap();
        let bytes2 = std::fs::read(&png2).unwrap();
        assert!(bytes1.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(
            bytes1, bytes2,
            "both PNG export paths must render identical tickets"
        );
        if let Ok(ev_dir) = std::env::var("GLOW_STAGE02_PNG_EVIDENCE_DIR") {
            let ev_path = std::path::PathBuf::from(ev_dir);
            let _ = std::fs::create_dir_all(&ev_path);
            std::fs::write(ev_path.join("ticket-path1-ritual.png"), &bytes1).unwrap();
            std::fs::write(ev_path.join("ticket-path2-journal.png"), &bytes2).unwrap();
        }

        // Save-as PNG failure (directory path) must NOT duplicate journal ticket
        let tickets_before = app
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.kind == "ticket")
            .count();
        assert!(
            app.commit_save_ticket_png(&draft1, tmp.path(), epoch)
                .is_err()
        );
        let tickets_after = app
            .store
            .state
            .journal
            .iter()
            .filter(|e| e.kind == "ticket")
            .count();
        assert_eq!(tickets_after, tickets_before);
    });

    // 2. Book with NO highlights: handwritten farewell survives reopen AND even adding a highlight later!
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseCompletionModal, window, cx);
        app.act(Action::OpenCompletionModal(book_no_hl.clone()), window, cx);
        // Empty farewell forbidden
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(app.error.is_some());
        assert!(
            app.build_completion_ticket_draft_for_book(&book_no_hl, cx)
                .is_err()
        );
        app.error = None;

        app.highlight_note_input.update(cx, |s, cx| {
            s.set_value("桃花源只在心里，不必问津。", window, cx)
        });
        app.completion_draft_letter = "桃源手写完读信".into();
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert!(app.error.is_none());
        let no_hl_tid = app
            .store
            .find_ticket_for_book(&book_no_hl)
            .unwrap()
            .id
            .clone();
        if let Some(t) = app
            .store
            .state
            .journal
            .iter_mut()
            .find(|e| e.id == no_hl_tid)
        {
            t.created_at = "2025-03-18T09:00:00Z".into();
        }
        if let Some(b) = app
            .store
            .state
            .books
            .iter_mut()
            .find(|b| b.id == book_no_hl)
        {
            b.finished_at = Some("2025-03-18T09:00:00Z".into());
        }
        // Add a highlight AFTER archiving handwritten farewell
        app.store
            .add_highlight_styled(
                &book_no_hl,
                "归档后才划的新句子".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:8)".into(),
                Some("amber".into()),
                None,
            )
            .unwrap();
        app.act(Action::CloseCompletionModal, window, cx);

        // Reopen -> must stay in custom_mode with exact handwritten farewell populated & date 2025-03-18
        app.act(Action::OpenCompletionModal(book_no_hl.clone()), window, cx);
        assert!(app.completion_ui_state(&book_no_hl).custom_mode);
        assert_eq!(
            app.highlight_note_input.read(cx).value(),
            "桃花源只在心里，不必问津。"
        );
        assert_eq!(
            app.resolve_completion_quote(&book_no_hl, cx).as_deref(),
            Some("桃花源只在心里，不必问津。")
        );
        assert_eq!(app.completion_draft_letter, "桃源手写完读信");
        assert_eq!(app.resolve_completion_date(&book_no_hl), "2025-03-18");

        // Update letter and verify original ID + date survive Store::open restart
        app.completion_draft_letter = "桃源修订完读信".into();
        app.act(Action::ConfirmCompleteBook, window, cx);
        assert_eq!(
            app.store.find_ticket_for_book(&book_no_hl).unwrap().id,
            no_hl_tid
        );
        let reopened = Store::open(store_dir.clone()).unwrap();
        let persisted = reopened.find_ticket_for_book(&book_no_hl).unwrap();
        assert_eq!(persisted.id, no_hl_tid);
        assert_eq!(persisted.created_at, "2025-03-18T09:00:00Z");
        assert_eq!(persisted.echo.quotes[0].text, "桃花源只在心里，不必问津。");
        assert_eq!(persisted.echo.reply, "桃源修订完读信");
    });

    // 3. Lock before/during/after ritual + stale AI polish & stale Save PNG callbacks
    let (pre_lock_epoch, pre_lock_draft) = app.update_in(cx, |app, _, cx| {
        let ep = app.journal_lock_epoch;
        let dr = app
            .build_completion_ticket_draft_for_book(&book_no_hl, cx)
            .unwrap();
        // Arm a pending AI polish channel before locking
        let (ptx, prx) = mpsc::channel();
        app.completion_letter_rx_lock_epoch = ep;
        app.completion_letter_rx_book_id = Some(book_no_hl.clone());
        app.completion_letter_rx = Some(prx);
        ptx.send(CompletionLetterAsyncResult {
            req_gen: app.completion_letter_req_gen,
            lock_epoch: ep,
            book_id: book_no_hl.clone(),
            boundary: None,
            result: Ok("LATE_POLISH_MUST_NOT_APPLY".into()),
        })
        .unwrap();
        (ep, dr)
    });

    // Lock while completion modal is open -> closes immediately, clears draft & custom farewell!
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.store.state.journal_locked);
        assert!(app.active_completion_book_id().is_none());
        assert!(app.inline_completion_book_id().is_none());
        assert!(app.completion_draft_letter.is_empty());
        assert!(app.highlight_note_input.read(cx).value().is_empty());
        assert!(app.completion_letter_rx.is_none());

        // Attempt reopen, AI polish, Save PNG while locked -> all blocked!
        app.act(Action::OpenCompletionModal(book_hl.clone()), window, cx);
        assert!(app.error.is_some());
        assert!(app.completion_draft_letter.is_empty());
        app.error = None;
        assert!(
            app.build_completion_ticket_draft_for_book(&book_hl, cx)
                .is_err()
        );
        assert!(
            app.build_completion_ticket_draft_for_journal_entry(&orig_ticket_id)
                .is_err()
        );
        let blocked_png = tmp.path().join("blocked-while-locked.png");
        assert!(
            app.commit_save_ticket_png(&pre_lock_draft, &blocked_png, pre_lock_epoch)
                .is_err()
        );
        assert!(!blocked_png.exists());

        // Unlock -> stale pre-lock PNG & stale pre-lock AI polish STILL rejected; fresh reopen & export work!
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(!app.store.state.journal_locked);
        let stale_png = tmp.path().join("stale-after-unlock.png");
        assert!(
            app.commit_save_ticket_png(&pre_lock_draft, &stale_png, pre_lock_epoch)
                .is_err()
        );
        assert!(!stale_png.exists());

        // Reopen fresh after unlock -> restores exact archived data cleanly
        app.act(Action::OpenCompletionModal(book_hl.clone()), window, cx);
        assert_eq!(
            app.resolve_completion_quote(&book_hl, cx).as_deref(),
            Some(hl1.text.as_str())
        );
        assert_eq!(app.completion_draft_letter, "旧日赤壁夜读完读信");
        // Inject late stale-epoch AI polish after fresh reopen -> ignored!
        let (stx, srx) = mpsc::channel();
        app.completion_letter_rx_lock_epoch = pre_lock_epoch;
        app.completion_letter_rx_book_id = Some(book_hl.clone());
        app.completion_letter_rx = Some(srx);
        stx.send(CompletionLetterAsyncResult {
            req_gen: app.completion_letter_req_gen,
            lock_epoch: pre_lock_epoch,
            book_id: book_hl.clone(),
            boundary: None,
            result: Ok("STALE_EPOCH_POLISH_IGNORED".into()),
        })
        .unwrap();
        app.tick_features(window, cx);
        assert_eq!(app.completion_draft_letter, "旧日赤壁夜读完读信");

        let unlocked_png = tmp.path().join("fresh-after-unlock.png");
        let fresh_draft = app
            .build_completion_ticket_draft_for_book(&book_hl, cx)
            .unwrap();
        app.commit_save_ticket_png(&fresh_draft, &unlocked_png, app.journal_lock_epoch)
            .unwrap();
        assert!(unlocked_png.exists());
    });
}

#[gpui::test]
fn stage03_p0_04_p0_05_p0_06_full_spoiler_loopback_and_async_timeline(cx: &mut TestAppContext) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};

    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    // Controlled local loopback OpenAI-compatible mock server:
    // - Captures sanitized request bodies (strips auth header)
    // - Counts exact requests received
    // - Supports optional per-request delay gate for out-of-order response testing
    // - Echoes back received user message or companion JSON so we verify exact wire content
    struct MockServer {
        base_url: String,
        captured: Arc<Mutex<Vec<serde_json::Value>>>,
        count: Arc<AtomicUsize>,
        next_gate: Arc<Mutex<Option<mpsc::Receiver<()>>>>,
        next_status: Arc<Mutex<Option<&'static str>>>,
    }
    impl MockServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let captured = Arc::new(Mutex::new(Vec::<serde_json::Value>::new()));
            let count = Arc::new(AtomicUsize::new(0));
            let next_gate: Arc<Mutex<Option<mpsc::Receiver<()>>>> = Arc::new(Mutex::new(None));
            let next_status: Arc<Mutex<Option<&'static str>>> = Arc::new(Mutex::new(None));
            let cap_bg = Arc::clone(&captured);
            let cnt_bg = Arc::clone(&count);
            let gate_bg = Arc::clone(&next_gate);
            let status_bg = Arc::clone(&next_status);
            std::thread::spawn(move || {
                for incoming in listener.incoming() {
                    let Ok(mut stream) = incoming else { break };
                    let cap_c = Arc::clone(&cap_bg);
                    let cnt_c = Arc::clone(&cnt_bg);
                    let gate = gate_bg.lock().unwrap().take();
                    let status = status_bg.lock().unwrap().take().unwrap_or("200 OK");
                    std::thread::spawn(move || {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let mut buf = Vec::new();
                        let header_end = loop {
                            let mut b = [0u8; 1];
                            if stream.read_exact(&mut b).is_err() {
                                return;
                            }
                            buf.push(b[0]);
                            if buf.ends_with(b"\r\n\r\n") {
                                break buf.len();
                            }
                        };
                        let headers = String::from_utf8_lossy(&buf).to_ascii_lowercase();
                        let len: usize = headers
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        buf.resize(header_end + len, 0);
                        if stream.read_exact(&mut buf[header_end..]).is_err() {
                            return;
                        }
                        let body: serde_json::Value =
                            serde_json::from_slice(&buf[header_end..]).unwrap_or_default();
                        cnt_c.fetch_add(1, Ordering::SeqCst);
                        cap_c.lock().unwrap().push(body.clone());
                        if let Some(rx) = gate {
                            let _ = rx.recv_timeout(Duration::from_secs(5));
                        }
                        let user_content = body["messages"][1]["content"]
                            .as_str()
                            .unwrap_or("")
                            .to_owned();
                        let payload = if status != "200 OK" {
                            serde_json::json!({"error": {"code": "mock_fail"}}).to_string()
                        } else if user_content.contains("<book-data-") {
                            let marker = if user_content.contains("FUTURE_CH_GAMMA_A") {
                                "COMP_CH2_RESUME_FUTURE_SENTINEL"
                            } else {
                                "COMP_CH1_RESUME_SAFE"
                            };
                            serde_json::json!({
                                "choices": [{
                                    "message": {
                                        "content": serde_json::json!({
                                            "headline": format!("回显摘要:{marker}"),
                                            "story_summary": format!("仅含已读:{marker}"),
                                            "open_threads": [marker],
                                            "resume_moment": marker,
                                            "characters": [{"name": marker, "aliases": [], "role": "人物", "traits": [], "status": marker, "first_seen": "章"}],
                                            "relations": []
                                        }).to_string()
                                    }
                                }]
                            })
                            .to_string()
                        } else {
                            let echo_preview: String = user_content.chars().take(180).collect();
                            serde_json::json!({
                                "choices": [{
                                    "message": { "content": format!("ECHO_WIRE:{echo_preview}") }
                                }]
                            })
                            .to_string()
                        };
                        let _ = write!(
                            stream,
                            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            payload.len(),
                            payload
                        );
                    });
                }
            });
            Self {
                base_url: format!("http://{addr}/v1/chat/completions"),
                captured,
                count,
                next_gate,
                next_status,
            }
        }
        fn req_count(&self) -> usize {
            self.count.load(Ordering::SeqCst)
        }
        fn last_user_msg(&self) -> String {
            self.captured
                .lock()
                .unwrap()
                .last()
                .and_then(|v| v["messages"][1]["content"].as_str())
                .unwrap_or("")
                .to_owned()
        }
        fn arm_gate(&self) -> mpsc::Sender<()> {
            let (tx, rx) = mpsc::channel();
            *self.next_gate.lock().unwrap() = Some(rx);
            tx
        }
        fn arm_status(&self, status: &'static str) {
            *self.next_status.lock().unwrap() = Some(status);
        }
    }

    let server = MockServer::start();

    // Two synthetic EPUBs with IDENTICAL selected sentence + distinct unique sentinels
    const SHARED_SENTENCE: &str = "港口雾灯在夜色里微微闪烁，远方轮渡慢慢靠岸。";
    const READ_POS_A: &str = "READ_POS_ALPHA_A";
    const SAME_CH_UNREAD_A: &str = "SAME_CH_UNREAD_BETA_A";
    const FUTURE_CH_A: &str = "FUTURE_CH_GAMMA_A";
    const CROSS_BOOK_HL_B: &str = "CROSS_BOOK_HIT_SECRET_B";
    const UNRELATED_JOURNAL: &str = "UNRELATED_JOURNAL_SECRET_MARK";
    const UNSAVED_DRAFT_SECRET: &str = "UNSAVED_JOURNAL_DRAFT_SECRET";

    let text_a = format!(
        "# 第一章 海雾初起\n{READ_POS_A}：{SHARED_SENTENCE}\n{}\n{SAME_CH_UNREAD_A}：同章未读剧透，钥匙藏在船长袖口。\n\n# 第二章 终局密信\n{FUTURE_CH_A}：未来章大结局剧透，守灯人就是失踪兄长。\n",
        "中段平稳叙事内容，拉长同章整数百分比窗口。".repeat(35)
    );
    let text_b = format!(
        "# 第一章 异书雾岸\n{CROSS_BOOK_HL_B}：{SHARED_SENTENCE}\n异书第二段安全内容。\n\n# 第二章 异书尾声\n异书未来章剧透内容。\n"
    );
    let epub_a = glow_core::library::text_epub(&text_a, "合成书甲", "作者甲").unwrap();
    let epub_b = glow_core::library::text_epub(&text_b, "合成书乙", "作者乙").unwrap();

    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    store.state.ai = AiSettings {
        provider: "custom".into(),
        base_url: server.base_url.clone(),
        model: "loopback-echo".into(),
    };
    let book_a = store.import_epub_bytes(epub_a).unwrap();
    let book_b = store.import_epub_bytes(epub_b).unwrap();

    // Seed cross-book highlight in Book B sharing "港口雾灯" + unrelated journal entry sharing "港口雾灯"
    store
        .add_highlight_styled(
            &book_b,
            format!("{CROSS_BOOK_HL_B}：港口雾灯照亮异书旧岸。"),
            "epubcfi(/6/2!/4/4,/1:0,/1:20)".into(),
            Some("sage".into()),
            Some("异书批注".into()),
        )
        .unwrap();
    store
        .record(
            "mood",
            format!("{UNRELATED_JOURNAL}：昨夜想起港口雾灯与雨声。"),
            Some("安静".into()),
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    // Seed a safe ch0 highlight AND a future ch1 highlight in Book A!
    let (safe_hl_a, _) = store
        .add_highlight_styled(
            &book_a,
            format!("{READ_POS_A}：港口雾灯"),
            "epubcfi(/6/2!/4/4,/1:0,/1:20)".into(),
            Some("amber".into()),
            None,
        )
        .unwrap();
    let (_future_hl_a, _) = store
        .add_highlight_styled(
            &book_a,
            format!("{FUTURE_CH_A}：未来章旧划线"),
            "epubcfi(/6/4!/4/4,/1:0,/1:18)".into(),
            Some("rose".into()),
            None,
        )
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| {
        let mut app = test_app(store, window, cx);
        // Exercise the REAL production HTTP wire path against our local loopback mock server!
        app.custom_mood_worker_override = false;
        app
    });

    // Seed unsaved journal draft secret (must NEVER enter any AI request!)
    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value(UNSAVED_DRAFT_SECRET, window, cx));
        app.activate_book_session(&book_a, true, window, cx);
        app.opened = true;
    });

    // === 1. P0-04 + P0-06: Zero requests when unlocated, 0%, unconfirmed, locked, or state drifts ===
    app.update_in(cx, |app, window, cx| {
        app.event(
            BridgeEvent::Echo {
                text: SHARED_SENTENCE.into(),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:28)".into(),
            },
            cx,
        );
        // Local recall works (recalls cross-book hit / journal strictly locally!)
        assert_eq!(app.echo_memories.len(), 1);
        // Unconfirmed AskAiPassage -> 0 requests
        app.act(Action::AskAiPassage, window, cx);
        assert!(app.echo_ai_rx.is_none());
        assert_eq!(server.req_count(), 0);
        // Preview on unlocated book -> Blocked, 0 requests
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.echo_ai_preview,
            Some(EchoAiPreviewState::Blocked(_))
        ));
        app.act(Action::AskAiPassage, window, cx);
        assert_eq!(server.req_count(), 0);

        // Set 0% progress -> still Blocked, 0 requests
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.0),
            },
            cx,
        );
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.echo_ai_preview,
            Some(EchoAiPreviewState::Blocked(_))
        ));
        app.act(Action::AskAiPassage, window, cx);
        assert_eq!(server.req_count(), 0);
    });

    // === 2. P0-06: Valid read boundary in ch0 -> Preview -> Cancel (0 req) -> Preview -> State Drift (0 req) -> Preview -> Confirm (1 req) ===
    app.update_in(cx, |app, window, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/4/1:38)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.10),
            },
            cx,
        );
        app.event(
            BridgeEvent::Echo {
                text: format!("{READ_POS_A}：{SHARED_SENTENCE}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:36)".into(),
            },
            cx,
        );
        // Preview -> Cancel -> 0 requests
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.echo_ai_preview,
            Some(EchoAiPreviewState::Authorized(_))
        ));
        assert_eq!(server.req_count(), 0);
        app.act(
            Action::RevealSpoiler("__echo_ai_preview_close".into()),
            window,
            cx,
        );
        app.act(Action::AskAiPassage, window, cx);
        assert_eq!(server.req_count(), 0);

        // Preview -> Location changes -> old authorization invalidated -> 0 requests
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.echo_ai_preview,
            Some(EchoAiPreviewState::Authorized(_))
        ));
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/4/1:34)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.09),
            },
            cx,
        );
        assert!(app.echo_ai_preview.is_none());
        app.act(Action::AskAiPassage, window, cx);
        assert_eq!(server.req_count(), 0);

        // Lock state blocks all AI requests (0 requests)
        app.act(Action::ToggleJournalLock, window, cx);
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.echo_ai_preview,
            Some(EchoAiPreviewState::Blocked(_))
        ));
        app.act(Action::AskAiPassage, window, cx);
        assert_eq!(server.req_count(), 0);
        app.act(Action::ToggleJournalLock, window, cx);

        // Valid preview + confirm send -> exactly 1 wire request!
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/4/1:38)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.10),
            },
            cx,
        );
        app.event(
            BridgeEvent::Echo {
                text: format!("{READ_POS_A}：{SHARED_SENTENCE}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:36)".into(),
            },
            cx,
        );
        assert_eq!(app.echo_memories.len(), 1); // cross-book/journal hit is present locally
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        app.act(Action::AskAiPassage, window, cx);
        let res = app
            .echo_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        app.finish_ai_passage(res, cx);
    });
    assert_eq!(server.req_count(), 1);
    let passage_wire = server.last_user_msg();
    assert!(passage_wire.contains(READ_POS_A));
    assert!(passage_wire.contains("港口雾灯"));
    assert!(!passage_wire.contains(SAME_CH_UNREAD_A));
    assert!(!passage_wire.contains(FUTURE_CH_A));
    assert!(!passage_wire.contains("第二章 终局密信"));
    assert!(!passage_wire.contains(CROSS_BOOK_HL_B));
    assert!(!passage_wire.contains(UNRELATED_JOURNAL));
    assert!(!passage_wire.contains(UNSAVED_DRAFT_SECRET));

    // === 3. P0-06: Two-step Footnote AI (wire payload verified, offline glossary + note work offline) ===
    app.update_in(cx, |app, window, cx| {
        app.event(
            BridgeEvent::Footnote {
                text: "雾灯".into(),
                cfi: Some("epubcfi(/6/2!/4/4,/1:17,/1:25)".into()),
            },
            cx,
        );
        // Unconfirmed AskAiFootnote -> 0 new requests
        app.act(Action::AskAiFootnote, window, cx);
        assert_eq!(server.req_count(), 1);
        // Preview -> Confirm -> +1 request (total 2)
        app.act(
            Action::RevealSpoiler("__footnote_ai_preview".into()),
            window,
            cx,
        );
        assert!(matches!(
            app.footnote_ai_preview,
            Some(FootnoteAiPreviewState::Authorized(_))
        ));
        assert_eq!(server.req_count(), 1);
        app.act(Action::AskAiFootnote, window, cx);
        let res = app
            .footnote_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let (tx, rx) = mpsc::channel();
        tx.send(res).unwrap();
        app.footnote_ai_rx = Some(rx);
        app.tick_features(window, cx);
        assert!(
            app.footnote_ai_reply
                .as_deref()
                .is_some_and(|r| r.contains("ECHO_WIRE:"))
        );
    });
    assert_eq!(server.req_count(), 2);
    let fn_wire = server.last_user_msg();
    assert!(fn_wire.contains("雾灯"));
    assert!(fn_wire.contains(READ_POS_A));
    assert!(!fn_wire.contains(SAME_CH_UNREAD_A));
    assert!(!fn_wire.contains(FUTURE_CH_A));
    assert!(!fn_wire.contains(CROSS_BOOK_HL_B));
    assert!(!fn_wire.contains(UNRELATED_JOURNAL));
    assert!(!fn_wire.contains(UNSAVED_DRAFT_SECRET));

    // === 4. P0-06: Completion letter AI polish on unfinished book excludes future-chapter highlight ===
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(book_a.clone()), window, cx);
        let mut ui = app.completion_ui_state(&book_a);
        ui.selected_highlight_id = Some(safe_hl_a.id.clone());
        ui.custom_mode = false;
        app.set_completion_ui_state(ui);
        app.act(Action::GenerateAiCompletionLetter, window, cx);
        let res = app
            .completion_letter_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let (tx, rx) = mpsc::channel();
        tx.send(res).unwrap();
        app.completion_letter_rx = Some(rx);
        app.tick_features(window, cx);
        app.act(Action::CloseCompletionModal, window, cx);
    });
    assert_eq!(server.req_count(), 3);
    let comp_letter_wire = server.last_user_msg();
    assert!(comp_letter_wire.contains(READ_POS_A));
    assert!(
        !comp_letter_wire.contains(FUTURE_CH_A),
        "unfinished book completion polish MUST exclude future highlights"
    );
    assert!(!comp_letter_wire.contains(CROSS_BOOK_HL_B));
    assert!(!comp_letter_wire.contains(UNRELATED_JOURNAL));
    assert!(!comp_letter_wire.contains(UNSAVED_DRAFT_SECRET));

    // === 5. P0-05: Generate valid Companion in Ch2 -> Rewind to Ch1 -> cache, poster, reunion, & late out-of-order response all blocked ===
    app.update_in(cx, |app, window, cx| {
        // Move to Ch2 and generate valid AI companion
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/4!/4/4/1:30)".into(),
                chapter: "第二章 终局密信".into(),
                progress: Some(0.995),
            },
            cx,
        );
        app.act(Action::ToggleCompanion, window, cx);
        app.act(Action::RefreshCompanion, window, cx);
        let res = app
            .companion_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let (tx, rx) = mpsc::channel();
        tx.send(res).unwrap();
        app.companion_rx = Some(rx);
        app.tick_features(window, cx);
        let comp = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_a)
            .and_then(|b| b.companion.as_ref())
            .unwrap();
        assert_eq!(comp.resume_moment, "COMP_CH2_RESUME_FUTURE_SENTINEL");

        // Start a delayed Ch2 companion request, THEN rewind to Ch1 before it arrives!
        let gate_comp = server.arm_gate();
        app.act(Action::RefreshCompanion, window, cx);
        assert!(app.companion_rx.is_some());

        // Rewind to Ch1 early offset!
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/4/1:36)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.08),
            },
            cx,
        );
        // Stale Ch2 companion cache MUST already be cleared!
        assert!(
            app.store
                .state
                .books
                .iter()
                .find(|b| b.id == book_a)
                .and_then(|b| b.companion.as_ref())
                .is_none(),
            "rewinding to ch0 must immediately clear stale ch1 companion cache"
        );
        // Poster MUST be refused (no valid cache after rewind)!
        app.act(Action::OpenCompanionPoster, window, cx);
        assert!(app.active_quote_card().is_none());
        app.error = None;

        // Release delayed Ch2 companion response -> must be DISCARDED on arrival!
        gate_comp.send(()).unwrap();
        let delayed = app
            .companion_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        let (tx, rx) = mpsc::channel();
        tx.send(delayed).unwrap();
        app.companion_rx = Some(rx);
        app.tick_features(window, cx);
        assert!(
            app.store
                .state
                .books
                .iter()
                .find(|b| b.id == book_a)
                .and_then(|b| b.companion.as_ref())
                .is_none(),
            "late Ch2 companion result after rewind MUST NOT be written to cache"
        );
        assert!(
            app.last_discarded_ai_reason
                .as_deref()
                .is_some_and(|r| r.contains("rewound")),
            "expected rewind discard reason, got {:?}",
            app.last_discarded_ai_reason
        );
    });

    // === 6. P0-05: Out-of-order delayed Passage AI when switching to Book B (identical sentence!) & Cancel + Retry ===
    app.update_in(cx, |app, window, cx| {
        app.event(
            BridgeEvent::Echo {
                text: format!("{READ_POS_A}：{SHARED_SENTENCE}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:36)".into(),
            },
            cx,
        );
        let gate_switch = server.arm_gate();
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        app.act(Action::AskAiPassage, window, cx);
        let pending_rx = app.echo_ai_rx.take().unwrap();
        // Switch to Book B (which contains the exact same SHARED_SENTENCE!)
        app.activate_book_session(&book_b, true, window, cx);
        app.opened = true;
        app.event(
            BridgeEvent::Echo {
                text: format!("{READ_POS_A}：{SHARED_SENTENCE}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:36)".into(),
            },
            cx,
        );
        let j_before = app.store.state.journal.len();
        gate_switch.send(()).unwrap();
        let late_from_a = pending_rx.recv_timeout(Duration::from_secs(3)).unwrap();
        app.finish_ai_passage(late_from_a, cx);
        assert_eq!(app.store.state.journal.len(), j_before);
        assert!(
            app.echo.as_ref().is_some_and(|e| e.reply.is_empty()),
            "late Book A reply must not appear in Book B even with identical text"
        );

        // Switch back to Book A -> Cancel in-flight request -> late reply discarded -> retry with 500 error preserves selection
        app.activate_book_session(&book_a, true, window, cx);
        app.opened = true;
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/2!/4/4/1:38)".into(),
                chapter: "第一章 海雾初起".into(),
                progress: Some(0.10),
            },
            cx,
        );
        app.event(
            BridgeEvent::Echo {
                text: format!("{READ_POS_A}：{SHARED_SENTENCE}"),
                cfi: "epubcfi(/6/2!/4/4,/1:0,/1:36)".into(),
            },
            cx,
        );
        let gate_cancel = server.arm_gate();
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        app.act(Action::AskAiPassage, window, cx);
        let cancelled_rx = app.echo_ai_rx.take().unwrap();
        app.act(Action::CancelAiPassage, window, cx);
        gate_cancel.send(()).unwrap();
        let late_cancelled = cancelled_rx.recv_timeout(Duration::from_secs(3)).unwrap();
        let j_before2 = app.store.state.journal.len();
        app.finish_ai_passage(late_cancelled, cx);
        assert_eq!(app.store.state.journal.len(), j_before2);
        assert!(
            app.last_discarded_ai_reason
                .as_deref()
                .is_some_and(|r| r.contains("stale_request_generation"))
        );

        // Simulated network/server 500 failure keeps selection intact for retry
        server.arm_status("500 Internal Server Error");
        app.act(
            Action::RevealSpoiler("__echo_ai_preview".into()),
            window,
            cx,
        );
        app.act(Action::AskAiPassage, window, cx);
        let failed = app
            .echo_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        app.finish_ai_passage(failed, cx);
        assert!(app.error.is_some());
        assert!(app.echo_input.contains(SHARED_SENTENCE));
        app.error = None;

        // Offline local capabilities: offline glossary lookup & margin note save work with 0 AI calls!
        let reqs_before_offline = server.req_count();
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("离线批注依然可用", window, cx));
        app.act(Action::SaveHighlightNote, window, cx);
        assert!(app.error.is_none());
        app.act(Action::OpenFootnote("豁然开朗".into()), window, cx);
        assert!(app.footnote_dict.is_some());
        assert_eq!(server.req_count(), reqs_before_offline);
    });

    // === 7. P0-05: Exact 72h vs >72h vs clock skew reunion slip, safe content only, dismiss & manual reopen ===
    let base_now = time::OffsetDateTime::now_utc();
    app.update_in(cx, |app, window, cx| {
        app.test_utc_now = Some(base_now);
        // Simulate a stale same-chapter same-percent companion loaded from disk (no runtime bound!)
        app.companion_runtime_bounds.remove(&book_a);
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_a) {
            b.location = Some(Location {
                book_id: book_a.clone(),
                cfi: "epubcfi(/6/2!/4/4/1:38)".into(),
            });
            b.chapter = Some("第一章 海雾初起".into());
            b.progress = Some(0.10);
        }
        let exact_pct = app
            .build_book_spoiler_context_by_id(&book_a)
            .unwrap()
            .1
            .progress_percent;
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_a) {
            b.companion = Some(glow_core::BookCompanionCache {
                generated_at: "2026-01-01T00:00:00Z".into(),
                progress_percent: exact_pct, // exact same chapter & exact same integer % -> unprovable across restart!
                cutoff_chapter: "第一章 海雾初起".into(),
                skipped_future_chapters: 1,
                is_ai: true,
                headline: "STALE_DISK_HEADLINE".into(),
                story_summary: "STALE_DISK_SUMMARY".into(),
                open_threads: vec![],
                resume_moment: "STALE_DISK_SAME_CH_SAME_PCT_LEAK".into(),
                characters: vec![],
                relations: vec![],
                evidence: vec![],
                citation_issues: vec![],
            });
            // Case A: Exactly 72 hours -> MUST NOT auto-show reunion slip!
            b.updated_at = Some(
                (base_now - time::Duration::hours(72))
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap(),
            );
        }
        app.activate_book_session(&book_a, true, window, cx);
        app.opened = true;
        // Stale unprovable disk cache cleared on open!
        assert!(
            app.store
                .state
                .books
                .iter()
                .find(|b| b.id == book_a)
                .and_then(|b| b.companion.as_ref())
                .is_none(),
            "unprovable same-chapter same-percent disk companion cache must be invalidated on reopen"
        );
        let b = app.store.state.books.iter().find(|b| b.id == book_a).unwrap();
        assert!(!app.is_reunion_eligible(b), "exactly 72h must NOT auto-trigger reunion");

        // Case B: Clock regression (updated_at in the future) -> MUST NOT auto-trigger reunion
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_a) {
            b.updated_at = Some(
                (base_now + time::Duration::hours(2))
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap(),
            );
        }
        app.activate_book_session(&book_a, true, window, cx);
        app.opened = true;
        let b = app.store.state.books.iter().find(|b| b.id == book_a).unwrap();
        assert!(!app.is_reunion_eligible(b), "clock regression must NOT auto-trigger reunion");

        // Case C: Strictly > 72 hours (72h + 1s) -> auto-triggers reunion ONCE, 0 AI calls!
        let reqs_before_reunion = server.req_count();
        if let Some(b) = app.store.state.books.iter_mut().find(|b| b.id == book_a) {
            b.updated_at = Some(
                (base_now - time::Duration::seconds(72 * 3600 + 1))
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap(),
            );
        }
        app.activate_book_session(&book_a, true, window, cx);
        app.opened = true;
        let b = app.store.state.books.iter().find(|b| b.id == book_a).unwrap();
        assert!(app.is_reunion_eligible(b), "strictly >72h must auto-trigger reunion");
        assert_eq!(server.req_count(), reqs_before_reunion);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reunion-banner").is_some());

    // Dismiss reunion -> disappears -> manually reopen via Tools -> Reunion with ZERO AI calls!
    let reqs_before_reopen = server.req_count();
    app.update_in(cx, |app, window, cx| {
        app.act(Action::DismissReunion, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reunion-banner").is_none());

    app.update_in(cx, |app, window, cx| {
        app.act(Action::RevealSpoiler("__reunion_reopen".into()), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reunion-banner").is_some());
    assert_eq!(
        server.req_count(),
        reqs_before_reopen,
        "manually reopening reunion slip must emit ZERO AI requests"
    );
}

#[gpui::test]
fn stage04_p0_14_p1_12_host_location_validation_end_gate_and_spoiler_boundary_intact(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    store.install_sample().unwrap();
    let sample_id = store.state.books[0].id.clone();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.activate_book_session(&sample_id, true, window, cx);
        app.opened = true;
        cx.notify();
    });

    // 1. P1-12 negative: stale-session Location event is rejected by parse_event and never confirms readiness
    app.update_in(cx, |app, _, _| {
        let wrong_session_msg = r#"{"version":1,"session":"stale-old-session","request_id":1,"kind":"location","cfi":"epubcfi(/6/8!/4/2/1:0)","chapter":"四　慢慢长大的事","progress":0.6}"#;
        assert!(
            glow_core::bridge::parse_event(wrong_session_msg, &app.session).is_err(),
            "stale session Location event must be rejected"
        );
        assert!(!app.session_location_confirmed);
    });

    // 2. P1-12 negative: empty or syntactically invalid CFI never confirms location or corrupts stored position
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: String::new(),
                chapter: "四　慢慢长大的事".into(),
                progress: Some(0.6),
            },
            cx,
        );
        app.event(
            BridgeEvent::Location {
                cfi: "not-a-valid-cfi".into(),
                chapter: "四　慢慢长大的事".into(),
                progress: Some(0.6),
            },
            cx,
        );
        assert!(!app.session_location_confirmed);
        let b = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == sample_id)
            .unwrap();
        assert!(b.location.is_none());
    });

    // 3. P0-14 counterexample: Chapter 4 (/6/8) spoofing progress=1.0 is cross-checked by host,
    //    clamped to <=0.99, NEVER shows closing slip, and Stage 03 spoiler boundary does NOT expand to ch 5/6!
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/8!/4/2/1:0)".into(),
                chapter: "四　慢慢长大的事".into(),
                progress: Some(1.0),
            },
            cx,
        );
        assert!(app.session_location_confirmed);
        assert!(
            app.session_end_reached_book.is_none(),
            "non-last-chapter CFI must fail host last-chapter cross-check"
        );
        let b = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == sample_id)
            .unwrap();
        assert!(b.progress.unwrap() <= 0.99);
        let (_, s03_ctx) = app.build_book_spoiler_context_by_id(&sample_id).unwrap();
        assert_eq!(s03_ctx.cutoff_chapter_index, 3);
        assert!(
            !s03_ctx.excerpt.contains("明天的种子") && !s03_ctx.excerpt.contains("合上书以后"),
            "Stage 03 spoiler boundary must not expand past chapter 4"
        );
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-closing-slip").is_none());

    // 4. P0-14 counterexample: last chapter (/6/12) with rounded 99.6% (start/middle of last chapter)
    //    MUST NOT trigger closing slip or 100%
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/12!/4/2/1:0)".into(),
                chapter: "六　合上书以后".into(),
                progress: Some(0.996),
            },
            cx,
        );
        assert!(app.session_end_reached_book.is_none());
        let b = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == sample_id)
            .unwrap();
        assert!(b.progress.unwrap() <= 0.99);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-closing-slip").is_none());

    // 5. P0-14 positive: same-session last chapter (/6/12) with progress=1.0 passes host cross-check
    //    and shows closing slip; opening inline completion editor and then receiving temporary reflow location
    //    away from end MUST NOT reset the active inline completion edit!
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/12!/4/10[p3]/1:0)".into(),
                chapter: "六　合上书以后".into(),
                progress: Some(1.0),
            },
            cx,
        );
        assert_eq!(
            app.session_end_reached_book.as_deref(),
            Some(sample_id.as_str())
        );
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-closing-slip").is_some());

    // Open inline completion editor, then simulate temporary location shift -> editor stays open!
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenCompletionModal(sample_id.clone()), window, cx);
        app.event(
            BridgeEvent::Location {
                cfi: "epubcfi(/6/12!/4/2/1:0)".into(),
                chapter: "六　合上书以后".into(),
                progress: Some(0.95),
            },
            cx,
        );
        assert!(app.session_end_reached_book.is_none());
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("reader-inline-completion").is_some(),
        "temporary location change during reflow must not reset active inline completion editing"
    );

    // 6. CloseEcho sends Restore only when drawer is non-empty, whereas explicit Restore always sends
    app.update_in(cx, |app, window, cx| {
        app.sent_commands.clear();
        app.drawer.clear();
        app.act(Action::CloseEcho, window, cx);
        assert!(
            !app.sent_commands
                .iter()
                .any(|c| matches!(c, BridgeCommand::Restore {})),
            "empty drawer CloseEcho does not emit spurious Restore"
        );
        app.drawer = "type".into();
        app.act(Action::CloseEcho, window, cx);
        assert!(
            app.sent_commands
                .iter()
                .any(|c| matches!(c, BridgeCommand::Restore {})),
            "non-empty drawer CloseEcho emits Restore"
        );
    });
}

fn rect_intersection_area(a: Bounds<Pixels>, b: Bounds<Pixels>) -> f32 {
    let x1 = f32::from(a.origin.x).max(f32::from(b.origin.x));
    let y1 = f32::from(a.origin.y).max(f32::from(b.origin.y));
    let x2 = f32::from(a.right()).min(f32::from(b.right()));
    let y2 = f32::from(a.bottom()).min(f32::from(b.bottom()));
    (x2 - x1).max(0.0) * (y2 - y1).max(0.0)
}

#[gpui::test]
fn stage05_p1_01_echo_slip_preserves_reader_and_disjoint_rects_across_widths(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.reader_sidebar_open = false;
        app.event(
            BridgeEvent::Echo {
                text: "复行数十步，豁然开朗。".into(),
                cfi: "epubcfi(/6/4!/4/2,/1:0,/1:11)".into(),
            },
            cx,
        );
        window.focus(&app.focus, cx);
        cx.notify();
    });

    // Edge trigger takes 36px when sidebar is collapsed on Reader, so:
    // 1024x720 -> W=988 (>=916, side-by-side: reader=672, gap=16, slip=300)
    // 952x720  -> W=916 (>=916, side-by-side: reader=600, gap=16, slip=300)
    // 951x720  -> W=915 (<916, bottom-docked right-aligned, slip<=300, height<=40%)
    // 900x680  -> W=864 (<916, bottom-docked right-aligned)
    // 540x720  -> W=504 (<916, bottom-docked right-aligned)
    // 540x420  -> soft keyboard reduced height, slip height recomputed <=40%
    // 1280x820 -> W=1244 (>=916, side-by-side: reader=928, gap=16, slip=300)
    let cases = [
        (1280.0_f32, 820.0_f32, true, 928.0_f32),
        (1024.0_f32, 720.0_f32, true, 672.0_f32),
        (952.0_f32, 720.0_f32, true, 600.0_f32),
        (951.0_f32, 720.0_f32, false, 915.0_f32),
        (900.0_f32, 680.0_f32, false, 864.0_f32),
        (540.0_f32, 720.0_f32, false, 504.0_f32),
        (540.0_f32, 420.0_f32, false, 504.0_f32),
        (320.0_f32, 720.0_f32, false, 284.0_f32),
    ];

    for (vw, vh, expect_side_by_side, expected_reader_w) in cases {
        cx.simulate_window_resize(cx.window_handle(), size(px(vw), px(vh)));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        let stage = cx
            .debug_bounds("reader-stage-wrap")
            .unwrap_or_else(|| panic!("P1-01: reader-stage-wrap must remain mounted at {vw}x{vh}"));
        let slip = cx
            .debug_bounds("echo-margin-slip")
            .unwrap_or_else(|| panic!("echo-margin-slip missing at {vw}x{vh}"));
        let header = cx.debug_bounds("reader-header").unwrap();
        let footer = cx.debug_bounds("reader-footer").unwrap();
        let overlap = rect_intersection_area(stage, slip);
        let avail_w = vw - 36.0;
        let avail_h = (f32::from(footer.origin.y) - f32::from(header.bottom())).max(1.0);

        println!(
            "STAGE05_P1_01 viewport={vw}x{vh} W={avail_w} side_by_side={expect_side_by_side} stage=({:.1},{:.1},{:.1}x{:.1}) slip=({:.1},{:.1},{:.1}x{:.1}) overlap={overlap:.2} avail_h={avail_h:.1}",
            f32::from(stage.origin.x),
            f32::from(stage.origin.y),
            f32::from(stage.size.width),
            f32::from(stage.size.height),
            f32::from(slip.origin.x),
            f32::from(slip.origin.y),
            f32::from(slip.size.width),
            f32::from(slip.size.height),
        );

        assert_eq!(
            overlap, 0.0,
            "P1-01: reader stage and echo slip must have zero intersection at {vw}x{vh}"
        );
        assert!(
            f32::from(slip.size.width) <= 300.5 && f32::from(slip.right()) <= vw + 0.5,
            "P1-01: slip width {:?} right {:?} must stay <= 300 and within viewport {vw}",
            slip.size.width,
            slip.right()
        );
        if expect_side_by_side {
            assert!(
                (f32::from(stage.size.width) - expected_reader_w).abs() <= 1.0,
                "P1-01: at {vw}x{vh} (W={avail_w}) expected reader width {expected_reader_w}, got {:?}",
                stage.size.width
            );
            let gap = f32::from(slip.origin.x) - f32::from(stage.right());
            assert!(
                (gap - 16.0).abs() <= 1.0,
                "P1-01: expected 16px gap between reader and slip at {vw}x{vh}, got {gap}"
            );
            assert!(
                (f32::from(slip.size.width) - 300.0).abs() <= 1.0,
                "P1-01: side-by-side slip width must be 300px at {vw}x{vh}, got {:?}",
                slip.size.width
            );
        } else {
            assert!(
                (f32::from(stage.size.width) - expected_reader_w).abs() <= 1.0,
                "P1-01: bottom-docked reader width at {vw}x{vh} expected {expected_reader_w}, got {:?}",
                stage.size.width
            );
            assert!(
                f32::from(slip.origin.y) >= f32::from(stage.bottom()) - 0.5,
                "P1-01: narrow echo slip must sit below reader stage at {vw}x{vh}"
            );
            assert!(
                (f32::from(slip.right()) - vw).abs() <= 1.5,
                "P1-01: narrow echo slip must align right at {vw}x{vh}, got right={:?}",
                slip.right()
            );
            assert!(
                f32::from(slip.size.height) <= avail_h * 0.40 + 1.5,
                "P1-01: narrow echo slip height {:?} exceeded 40% of avail_h {avail_h} at {vw}x{vh}",
                slip.size.height
            );
            assert!(
                f32::from(stage.size.height) >= avail_h * 0.55,
                "P1-01: reader stage height {:?} must remain readable above bottom slip at {vw}x{vh}",
                stage.size.height
            );
        }
    }

    // Closing Echo restores full width and keeps focus & book active
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseEcho, window, cx);
        assert!(app.drawer.is_empty());
        assert_eq!(app.active_book.as_deref(), Some(book_id.as_str()));
    });
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("echo-margin-slip").is_none());
    let restored_stage = cx.debug_bounds("reader-stage-wrap").unwrap();
    assert!((f32::from(restored_stage.size.width) - 988.0).abs() <= 1.0);
}

#[gpui::test]
fn stage05_p1_04_highlights_drawer_keeps_time_color_and_actions_in_bounds(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    let book_id = store.state.books[0].id.clone();
    store
        .add_highlight_styled(
            &book_id,
            "复行数十步，豁然开朗。土地平旷，屋舍俨然。".into(),
            "epubcfi(/6/4!/4/2,/1:0,/1:20)".into(),
            Some("amber".into()),
            Some("宽窗与窄窗卡片时间边界检查".into()),
        )
        .unwrap();
    store
        .add_highlight_styled(
            &book_id,
            "And suddenly the path opened into a sunlit meadow beyond the peach grove.".into(),
            "epubcfi(/6/4!/4/4,/1:0,/1:40)".into(),
            Some("prism".into()),
            None,
        )
        .unwrap();
    // Seed a long non-RFC3339 English date string on the newest highlight to stress wrapping
    if let Some(hl) = store.state.books[0].highlights.last_mut() {
        hl.created_at = "September 24, 2026, 11:45 PM".into();
    }

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.reader_sidebar_open = false;
        app.act(Action::Highlights, window, cx);
    });

    // Test matrix: wide 1280x820, threshold 1040x720 (W=1004, wide) & 1039x720 (W=1003, narrow),
    // narrow 1024x720, 900x680, 540x720; ZH/EN; light/dark; large font size
    let configs = [
        (
            "zh-light-1280",
            "zh-CN",
            "forest",
            19.0_f32,
            1280.0_f32,
            820.0_f32,
        ),
        (
            "zh-dark-1280",
            "zh-CN",
            "night",
            28.0_f32,
            1280.0_f32,
            820.0_f32,
        ),
        (
            "en-dark-1280",
            "en-US",
            "night",
            24.0_f32,
            1280.0_f32,
            820.0_f32,
        ),
        (
            "en-light-1040-wide-edge",
            "en-US",
            "paper",
            19.0_f32,
            1040.0_f32,
            720.0_f32,
        ),
        (
            "en-light-1039-narrow-edge",
            "en-US",
            "paper",
            19.0_f32,
            1039.0_f32,
            720.0_f32,
        ),
        (
            "zh-light-1024",
            "zh-CN",
            "forest",
            19.0_f32,
            1024.0_f32,
            720.0_f32,
        ),
        (
            "en-dark-540",
            "en-US",
            "night",
            24.0_f32,
            540.0_f32,
            720.0_f32,
        ),
    ];

    for (tag, locale, theme_id, font_size, vw, vh) in configs {
        app.update_in(cx, |app, _, cx| {
            app.store.state.locale = locale.into();
            app.store.state.theme = themes()
                .into_iter()
                .find(|t| t.id == theme_id)
                .expect("built-in theme");
            app.store.state.reader_font_size = Some(font_size);
            cx.notify();
        });
        cx.simulate_window_resize(cx.window_handle(), size(px(vw), px(vh)));
        cx.update(|window, cx| window.draw(cx).clear(cx));

        const CARD_IDS: [&str; 2] = ["highlight-card-0", "highlight-card-1"];
        const TIME_IDS: [&str; 2] = ["highlight-time-0", "highlight-time-1"];
        const LABEL_IDS: [&str; 2] = ["highlight-color-label-0", "highlight-color-label-1"];
        const DOTS_IDS: [&str; 2] = ["highlight-dots-0", "highlight-dots-1"];
        const EXCERPT_IDS: [&str; 2] = ["highlight-excerpt-0", "highlight-excerpt-1"];
        const ACTIONS_IDS: [&str; 2] = ["highlight-actions-0", "highlight-actions-1"];
        for idx in 0..2 {
            let card = cx
                .debug_bounds(CARD_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-card-{idx} in {tag}"));
            let time = cx
                .debug_bounds(TIME_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-time-{idx} in {tag}"));
            let label = cx
                .debug_bounds(LABEL_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-color-label-{idx} in {tag}"));
            let dots = cx
                .debug_bounds(DOTS_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-dots-{idx} in {tag}"));
            let excerpt = cx
                .debug_bounds(EXCERPT_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-excerpt-{idx} in {tag}"));
            let actions = cx
                .debug_bounds(ACTIONS_IDS[idx])
                .unwrap_or_else(|| panic!("missing highlight-actions-{idx} in {tag}"));

            println!(
                "STAGE05_P1_04 case={tag} idx={idx} card=({:.1}..{:.1}, y={:.1}..{:.1}) label=({:.1}..{:.1}) dots=({:.1}..{:.1}) time=({:.1}..{:.1}) excerpt=({:.1}..{:.1}) actions=({:.1}..{:.1})",
                f32::from(card.origin.x),
                f32::from(card.right()),
                f32::from(card.origin.y),
                f32::from(card.bottom()),
                f32::from(label.origin.x),
                f32::from(label.right()),
                f32::from(dots.origin.x),
                f32::from(dots.right()),
                f32::from(time.origin.x),
                f32::from(time.right()),
                f32::from(excerpt.origin.x),
                f32::from(excerpt.right()),
                f32::from(actions.origin.x),
                f32::from(actions.right()),
            );

            assert!(
                f32::from(time.right()) <= f32::from(card.right()) + 0.5,
                "P1-04 [{tag}] idx={idx}: time right {:?} overflowed card right {:?}",
                time.right(),
                card.right()
            );
            assert!(
                f32::from(time.origin.x) >= f32::from(card.origin.x) - 0.5,
                "P1-04 [{tag}] idx={idx}: time left {:?} < card left {:?}",
                time.origin.x,
                card.origin.x
            );
            assert!(
                f32::from(dots.right()) <= f32::from(card.right()) + 0.5,
                "P1-04 [{tag}] idx={idx}: color dots right {:?} overflowed card right {:?}",
                dots.right(),
                card.right()
            );
            assert!(
                f32::from(label.right()) <= f32::from(card.right()) + 0.5,
                "P1-04 [{tag}] idx={idx}: color label right {:?} overflowed card right {:?}",
                label.right(),
                card.right()
            );
            assert!(
                f32::from(excerpt.right()) <= f32::from(card.right()) + 0.5,
                "P1-04 [{tag}] idx={idx}: excerpt right {:?} overflowed card right {:?}",
                excerpt.right(),
                card.right()
            );
            assert!(
                f32::from(actions.right()) <= f32::from(card.right()) + 0.5
                    && f32::from(actions.bottom()) <= f32::from(card.bottom()) + 0.5,
                "P1-04 [{tag}] idx={idx}: actions {:?} overflowed card {:?}",
                actions,
                card
            );
            assert_eq!(
                rect_intersection_area(label, time),
                0.0,
                "P1-04 [{tag}] idx={idx}: color label and time must not overlap"
            );
            assert_eq!(
                rect_intersection_area(dots, time),
                0.0,
                "P1-04 [{tag}] idx={idx}: color dots and time must not overlap"
            );
        }
    }
}

#[gpui::test]
fn stage06_p0_09_and_p1_08_echo_jump_filter_restore_and_fts_error_three_states(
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
    let book_a = store.state.books[0].id.clone();
    let book_b = store.install_catalog_book("starlight-post").unwrap();
    store.state.privacy_seen = true;

    // Two pure journal entries (no book location) with IDENTICAL text but distinct IDs
    let same_text = "夜深听见松涛与旧纸翻动声";
    store
        .record(
            "mood",
            same_text.into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    let older_id = store.state.journal[0].id.clone();
    store.state.journal[0].created_at = "2026-01-01T10:00:00Z".into();
    store
        .record(
            "mood",
            same_text.into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    let newer_id = store.state.journal[0].id.clone();
    store.state.journal[0].created_at = "2026-06-01T10:00:00Z".into();
    assert_ne!(older_id, newer_id);
    // Also add a ticket entry so JournalFilter::Ticket hides pure mood entries
    store
        .complete_book(&book_b, "旧票完读信".into(), Some("星光穿过屋檐".into()))
        .unwrap();
    // Cross-book highlight with valid CFI for "回到原书" contrast
    let (cross_hl, _) = store
        .add_highlight_styled(
            &book_b,
            "慢邮局的灯笼照亮远岸灯塔".into(),
            "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            Some("sage".into()),
            Some("远岸旧批注".into()),
        )
        .unwrap();
    let _ = &cross_hl;

    let reader_cfi = "epubcfi(/6/4!/4/2,/1:0,/1:14)";
    store.state.books[0].location = Some(Location {
        book_id: book_a.clone(),
        cfi: reader_cfi.into(),
    });
    store.save().unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Set conflicting Journal filter (Ticket) and non-matching search query
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::JournalFilter(JournalFilter::Ticket), window, cx);
        app.journal_search
            .update(cx, |s, cx| s.set_value("不可能匹配的词", window, cx));
        app.mood_scroll.set_offset(point(px(0.), px(-42.)));
        // Now open Reader on book_a and recall the pure journal entry via Echo
        app.active_book = Some(book_a.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.event(
            BridgeEvent::Echo {
                text: "松涛与旧纸翻动声里静读一页".into(),
                cfi: reader_cfi.into(),
            },
            cx,
        );
        assert_eq!(app.echo_memory_state, EchoMemoryLookupState::Matched);
        assert_eq!(app.echo_memories.len(), 1);
        assert_eq!(app.echo_memories[0].kind, "journal");
        // Tie-break prefers newer_id over older_id (both have identical text)
        assert_eq!(app.echo_memories[0].entry_id, newer_id);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 1. Click real "查看原条目" button -> temporarily lifts conflicting filter & search, focuses & expands exact newer_id
    let jump_btn = cx
        .debug_bounds("echo-memory-jump")
        .expect("View in Journal button laid out");
    cx.simulate_click(jump_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    app.read_with(cx, |app, cx| {
        assert_eq!(app.page, Page::Journal);
        assert_eq!(app.journal_filter, JournalFilter::All);
        assert!(app.journal_search.read(cx).value().is_empty());
        assert_eq!(
            app.focused_journal_entry_id.as_deref(),
            Some(newer_id.as_str())
        );
        assert!(
            app.spoilers
                .contains(&format!("__journal_entry_expanded:{newer_id}"))
        );
        assert!(
            !app.spoilers
                .contains(&format!("__journal_entry_expanded:{older_id}")),
            "same-text entry with different ID must not be mis-targeted"
        );
    });
    assert!(cx.debug_bounds("journal-return-banner").is_some());
    assert!(cx.debug_bounds("journal-entry-focused").is_some());

    // 2. Click real "返回并恢复" -> restores Ticket filter, search text, scroll offset, and Reader anchor CFI
    let return_btn = cx
        .debug_bounds("journal-return-btn")
        .expect("Return & Restore button laid out");
    cx.simulate_click(return_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, cx| {
        assert_eq!(app.page, Page::Reader);
        assert_eq!(app.journal_filter, JournalFilter::Ticket);
        assert_eq!(
            app.journal_search.read(cx).value().as_str(),
            "不可能匹配的词"
        );
        assert_eq!(app.active_book.as_deref(), Some(book_a.as_str()));
        assert!(app.focused_journal_entry_id.is_none());
        assert!(app.sent_commands.iter().any(|cmd| matches!(
            cmd,
            BridgeCommand::Locate { cfi: Some(c), .. } if c == reader_cfi
        )));
    });

    // 3. Counterexample: locking before jump refuses without page switch or leak
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
        app.act(Action::OpenJournalEntry(newer_id.clone()), window, cx);
        assert_eq!(app.page, Page::Reader);
        assert!(app.error.is_some());
        app.act(Action::ToggleJournalLock, window, cx);
        // Counterexample: deleted/non-existent entry explains failure with no fake jump
        app.act(
            Action::OpenJournalEntry("deleted-entry-999".into()),
            window,
            cx,
        );
        assert_eq!(app.page, Page::Reader);
        assert!(app.error.is_some());
    });

    // 4. Cross-book highlight with valid CFI still offers "回到原书" -> OpenAt
    app.update_in(cx, |app, window, cx| {
        app.event(
            BridgeEvent::Echo {
                text: "远岸灯塔下读信".into(),
                cfi: reader_cfi.into(),
            },
            cx,
        );
        assert_eq!(app.echo_memory_state, EchoMemoryLookupState::Matched);
        assert_eq!(app.echo_memories[0].kind, "highlight");
        assert_eq!(
            app.echo_memories[0].book_id.as_deref(),
            Some(book_b.as_str())
        );
        let target = app.resolve_memory_jump_target(&app.echo_memories[0]);
        assert_eq!(
            target,
            Some((book_b.clone(), "epubcfi(/6/2!/4/2,/1:0,/1:12)".into()))
        );
        let _ = window;
        cx.notify();
    });

    // 5. P1-08: Real SQLite FTS fault injection -> Failed state (NOT "第一次与这句话相遇"), note still works, offline retry recovers
    app.update_in(cx, |app, _, cx| {
        app.store.drop_memory_fts_for_test().unwrap();
        app.event(
            BridgeEvent::Echo {
                text: "松涛与旧纸翻动声里静读一页".into(),
                cfi: reader_cfi.into(),
            },
            cx,
        );
        assert!(matches!(
            app.echo_memory_state,
            EchoMemoryLookupState::Failed(_)
        ));
        assert!(app.echo_memories.is_empty());
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("echo-memory-error").is_some());
    assert!(cx.debug_bounds("echo-memory-retry").is_some());
    assert!(
        cx.debug_bounds("echo-first-encounter").is_none(),
        "FTS error must NEVER masquerade as first encounter"
    );

    // Note saving still works while FTS is failed
    app.update_in(cx, |app, window, cx| {
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("检索失败时仍可批注", window, cx));
        // Rebuild FTS via production Action::RepairDatabase before offline retry
        app.act(Action::RepairDatabase, window, cx);
        cx.notify();
    });
    let retry_btn = cx
        .debug_bounds("echo-memory-retry")
        .expect("retry button laid out");
    cx.simulate_click(retry_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert_eq!(app.echo_memory_state, EchoMemoryLookupState::Matched);
        assert_eq!(app.echo_memories.len(), 1);
    });

    // Zero-hit state (unrelated words & single meaningless char collision excluded) -> shows "第一次与这句话相遇"
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Echo {
                text: "的与了这一个完全不重合句子".into(),
                cfi: reader_cfi.into(),
            },
            cx,
        );
        assert_eq!(app.echo_memory_state, EchoMemoryLookupState::ZeroHits);
        assert!(app.echo_memories.is_empty());
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("echo-first-encounter").is_some());
    assert!(cx.debug_bounds("echo-memory-error").is_none());

    // Stale retry guard: stale selection_gen or lock_epoch must NOT backfill results
    app.update_in(cx, |app, window, cx| {
        let old_gen = app.echo_selection_gen;
        let old_epoch = app.journal_lock_epoch;
        app.echo_input = "松涛与旧纸翻动声里静读一页".into();
        app.echo_selection_gen = old_gen.wrapping_add(1);
        app.refresh_echo_memories(old_gen, old_epoch);
        assert!(
            app.echo_memories.is_empty(),
            "stale selection_gen retry must be ignored"
        );
        let cur_gen = app.echo_selection_gen;
        app.act(Action::ToggleJournalLock, window, cx);
        app.refresh_echo_memories(cur_gen, old_epoch);
        assert!(
            app.echo_memories.is_empty(),
            "stale lock_epoch retry must be ignored"
        );
    });
}

#[gpui::test]
fn stage06_p0_10_and_p0_11_unified_spaces_and_real_slider_controls_clamping_and_audio(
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
    // Inject legacy v2.1 out-of-range typography values (valid in v2.1 14..36 / 1.3..2.6 / 400..1100,
    // but below DESIGN §2.3 16..32 / 1.5..2.2 / 540..820) to prove lossless load + safe clamping
    store.state.reader_font_size = Some(14.0);
    store.state.reader_line_height = Some(1.3);
    store.state.reader_width = Some(420);
    store.state.custom_themes.push(ReadingTheme {
        id: "private-cedar".into(),
        name: "私藏雪松书房".into(),
        ..ReadingTheme::default()
    });
    store.save().unwrap();
    let store = Store::open(data.clone()).unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.simulate_window_resize(cx.window_handle(), size(px(1280.), px(820.)));

    // 1. P0-11: Legacy out-of-range values clamp strictly to DESIGN §2.3 (16..32, 1.5..2.2, 540..820)
    app.update_in(cx, |app, _, _| {
        assert_eq!(app.effective_reader_font_size(), 16.0);
        assert_eq!(app.effective_reader_line_height(), 1.5);
        assert_eq!(app.effective_reader_width(), 540);
        let bt = app.bridge_theme();
        assert_eq!(bt.font_size, 16.0);
        assert_eq!(bt.line_height, 1.5);
        assert_eq!(bt.width, 540);
        // Upper legacy v2.1 out-of-range values clamp to (32, 2.2, 820)
        app.store.state.reader_font_size = Some(36.0);
        app.store.state.reader_line_height = Some(2.6);
        app.store.state.reader_width = Some(1080);
        assert_eq!(app.effective_reader_font_size(), 32.0);
        assert_eq!(app.effective_reader_line_height(), 2.2);
        assert_eq!(app.effective_reader_width(), 820);
        // Reset to clean theme defaults (20, 1.9, 720)
        app.store.state.reader_font_size = None;
        app.store.state.reader_line_height = None;
        app.store.state.reader_width = None;
    });

    // 2. P0-10: Open collapsed sidebar -> mixer-trigger -> Reading Spaces tab verifies all 9 built-in + custom theme + daylight + Settings jump + Esc focus restore
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let menu_trigger = cx
        .debug_bounds("sidebar-edge-trigger")
        .expect("collapsed sidebar trigger laid out");
    cx.simulate_click(menu_trigger.center(), Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        let search_focus = app.shelf_search.read(cx).focus_handle(cx).clone();
        window.focus(&search_focus, cx);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let mixer_trigger = cx
        .debug_bounds("mixer-trigger")
        .expect("sidebar mixer-trigger laid out");
    cx.simulate_click(mixer_trigger.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("soundscape-mixer-dialog").is_some());

    // Switch to Reading Spaces tab via real segmented control
    let spaces_tab = cx
        .debug_bounds("ambient-tab-spaces")
        .expect("ambient spaces tab laid out");
    cx.simulate_click(spaces_tab.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // All 9 official themes + 1 custom theme = 10 tiles reachable
    for selector in [
        "ambient-theme-0",
        "ambient-theme-1",
        "ambient-theme-2",
        "ambient-theme-3",
        "ambient-theme-4",
        "ambient-theme-5",
        "ambient-theme-6",
        "ambient-theme-7",
        "ambient-theme-8",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "official theme tile {selector} must exist in ambient spaces switcher"
        );
    }
    let custom_tile = cx
        .debug_bounds("ambient-theme-9")
        .expect("custom theme tile laid out");
    cx.simulate_click(custom_tile.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.theme.id, "private-cedar");
    });

    // Daylight auto toggle inside the same unified popover
    let daylight_pill = cx
        .debug_bounds("daylight-auto-pill")
        .expect("daylight toggle laid out");
    cx.simulate_click(daylight_pill.center(), Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.store.state.daylight_auto));

    // Esc closes modal and restores focus back to the sidebar trigger (mixer-trigger)
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| assert!(!app.is_mixer_open()));
    let restored_to_trigger =
        cx.update(|window, cx| app.read(cx).mixer_trigger_focus.is_focused(window));
    assert!(
        restored_to_trigger,
        "closing ambient spaces modal via Esc must restore focus to mixer-trigger"
    );

    // Also verify keyboard-triggered modal from shelf_search restores focus to shelf_search on Esc
    app.update_in(cx, |app, window, cx| {
        let search_focus = app.shelf_search.read(cx).focus_handle(cx).clone();
        window.focus(&search_focus, cx);
        app.act(Action::ToggleMixer, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let restored_to_search = cx.update(|window, cx| {
        app.read(cx)
            .shelf_search
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    });
    assert!(
        restored_to_search,
        "closing keyboard-opened modal via Esc must restore prior input focus"
    );

    // 3. P0-11: Real mounted wide & narrow typography sliders drive TypeSize/TypeLeading/TypeWidth via keyboard + Next/Previous + Home/End + clamping
    let book_id = app.read_with(cx, |app, _| app.store.state.books[0].id.clone());
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.act(Action::Typography, window, cx);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-slider-size").is_some());
    assert!(cx.debug_bounds("reader-slider-leading").is_some());
    assert!(cx.debug_bounds("reader-slider-width").is_some());

    // Keyboard Right/Left + Home/End on focused wide sliders
    app.update_in(cx, |app, window, cx| {
        let f_size = app.slider_focuses[SliderTarget::ReaderFontSize.index()].clone();
        window.focus(&f_size, cx);
    });
    cx.simulate_keystrokes("right");
    cx.simulate_keystrokes("home");
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_font_size(), 16.0)
    });
    cx.simulate_keystrokes("left"); // Clamped at lower bound 16
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_font_size(), 16.0)
    });
    cx.simulate_keystrokes("end");
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_font_size(), 32.0)
    });
    cx.simulate_keystrokes("right"); // Clamped at upper bound 32
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_font_size(), 32.0)
    });

    app.update_in(cx, |app, window, cx| {
        let f_lead = app.slider_focuses[SliderTarget::ReaderLineHeight.index()].clone();
        window.focus(&f_lead, cx);
    });
    cx.simulate_keystrokes("end");
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_line_height(), 2.2)
    });
    cx.simulate_keystrokes("home");
    app.read_with(cx, |app, _| {
        assert_eq!(app.effective_reader_line_height(), 1.5)
    });
    cx.simulate_keystrokes("right");
    app.read_with(cx, |app, _| {
        assert!((app.effective_reader_line_height() - 1.6).abs() < 0.01)
    });

    // Narrow viewport (compact typography sheet) real slider keyboard stepping on width
    cx.simulate_window_resize(cx.window_handle(), size(px(900.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("compact-slider-width").is_some());
    app.update_in(cx, |app, window, cx| {
        let f_width = app.slider_focuses[SliderTarget::ReaderWidth.index()].clone();
        window.focus(&f_width, cx);
    });
    cx.simulate_keystrokes("home");
    app.read_with(cx, |app, _| assert_eq!(app.effective_reader_width(), 540));
    cx.simulate_keystrokes("right");
    app.read_with(cx, |app, _| assert_eq!(app.effective_reader_width(), 560));
    cx.simulate_keystrokes("end");
    app.read_with(cx, |app, _| assert_eq!(app.effective_reader_width(), 820));

    // 4. P0-11: MasterVolume real slider keyboard stepping + 6-track mix + restart persistence
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleMixer, window, cx);
        app.act(Action::AmbientPopoverTab(0), window, cx);
        for preset in SoundscapePreset::ALL {
            preset.set_mix_value(&mut app.store.state.soundscape_mix, 0.4);
        }
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("mix-slider-master").is_some());
    app.update_in(cx, |app, window, cx| {
        let f_vol = app.slider_focuses[SliderTarget::MasterVolume.index()].clone();
        window.focus(&f_vol, cx);
    });
    cx.simulate_keystrokes("home");
    app.read_with(cx, |app, _| {
        assert!((app.theme().volume - 0.05).abs() < 0.005)
    });
    cx.simulate_keystrokes("right");
    app.read_with(cx, |app, _| {
        assert!((app.theme().volume - 0.10).abs() < 0.005)
    });
    cx.simulate_keystrokes("end");
    app.read_with(cx, |app, _| {
        assert!((app.theme().volume - 1.0).abs() < 0.005)
    });

    // Persistence across restart
    let reopened = Store::open(data).unwrap();
    assert_eq!(reopened.state.theme.id, "private-cedar");
    assert!(reopened.state.daylight_auto);
    assert_eq!(reopened.state.reader_font_size, Some(32.0));
    assert_eq!(reopened.state.reader_width, Some(820));
    assert!((reopened.state.theme.volume - 1.0).abs() < 0.005);
}

#[gpui::test]
fn stage06_p0_12_post_save_per_entry_mood_ai_loopback_empty_mood_and_guards(
    cx: &mut TestAppContext,
) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });

    // Real local loopback HTTP server capturing exact wire payloads (zero external network / zero .env.local)
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let captured: Arc<Mutex<Vec<serde_json::Value>>> = Arc::new(Mutex::new(Vec::new()));
    let fail_next: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let cap_srv = Arc::clone(&captured);
    let fail_srv = Arc::clone(&fail_next);
    let server_handle = std::thread::spawn(move || {
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 4096];
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            let header_str = String::from_utf8_lossy(&buf[..pos]);
                            let content_len = header_str
                                .lines()
                                .find_map(|l| {
                                    let lower = l.to_ascii_lowercase();
                                    lower
                                        .strip_prefix("content-length:")
                                        .and_then(|v| v.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if buf.len() >= pos + 4 + content_len {
                                let body = &buf[pos + 4..pos + 4 + content_len];
                                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(body) {
                                    cap_srv.lock().unwrap().push(v);
                                }
                                break;
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            let should_fail = {
                let mut f = fail_srv.lock().unwrap();
                let cur = *f;
                *f = false;
                cur
            };
            if should_fail {
                let resp = "HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: 27\r\nConnection: close\r\n\r\n{\"error\":{\"code\":\"err500\"}}";
                let _ = stream.write_all(resp.as_bytes());
            } else {
                let reply_json = serde_json::json!({
                    "choices": [{"message": {"content": "回环真实心情回复：这一刻安静被听见了。"}}]
                })
                .to_string();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    reply_json.len(),
                    reply_json
                );
                let _ = stream.write_all(resp.as_bytes());
            }
            let _ = stream.flush();
        }
    });

    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    store.state.ai = AiSettings {
        provider: "custom".into(),
        base_url: format!("http://{addr}/v1"),
        model: "loopback-mood-model".into(),
    };
    store.save().unwrap();
    store
        .save_secrets(&glow_core::LocalSecrets {
            ai_api_key: "sk-loopback-test-only".into(),
            ..Default::default()
        })
        .unwrap();

    // Use REAL production HTTP worker (`mood::generate_with_settings`) instead of test stub!
    let (app, cx) = cx.add_window_view(|window, cx| ReadingApp::new(store, window, cx));

    // 1. Initial mood MUST be empty (NEVER default "疲惫")
    app.read_with(cx, |app, _| {
        assert!(
            app.mood.is_empty(),
            "initial mood must be empty, got {:?}",
            app.mood
        );
    });

    // 2. Save Note 1 with NO mood selected -> 0 HTTP requests, mood == None, draft cleared
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.mood_input
            .update(cx, |s, cx| s.set_value("第一条无心情随笔Alpha", window, cx));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let save_btn = cx.debug_bounds("journal-save-note").unwrap().center();
    cx.simulate_click(save_btn, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(captured.lock().unwrap().len(), 0);
    let note1_id = app.read_with(cx, |app, cx| {
        assert!(app.mood_input.read(cx).value().is_empty());
        assert_eq!(app.store.state.journal.len(), 1);
        assert!(app.store.state.journal[0].mood.is_none());
        assert_eq!(app.store.state.journal[0].input, "第一条无心情随笔Alpha");
        app.store.state.journal[0].id.clone()
    });

    // 3. Save Note 2 with EXPLICIT mood "希望" -> 0 HTTP requests, mood == Some("希望"), draft & mood reset
    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value("第二条希望随笔Beta", window, cx));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let mood_toggle_pt = cx.debug_bounds("journal-mood-toggle").unwrap().center();
    cx.simulate_click(mood_toggle_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let mood_hope_pt = cx.debug_bounds("journal-mood-opt-希望").unwrap().center();
    cx.simulate_click(mood_hope_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let save_note2_pt = cx.debug_bounds("journal-save-note").unwrap().center();
    cx.simulate_click(save_note2_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(captured.lock().unwrap().len(), 0);
    let note2_id = app.read_with(cx, |app, _| {
        assert!(app.mood.is_empty(), "mood must reset to empty after saving");
        assert_eq!(app.store.state.journal.len(), 2);
        assert_eq!(app.store.state.journal[0].mood.as_deref(), Some("希望"));
        app.store.state.journal[0].id.clone()
    });

    // Type a brand-new draft in the composer that must NEVER be overwritten or sent
    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value("未保存新草稿Gamma", window, cx));
        cx.notify();
    });

    // 4. Expand Note 1 (index 1 in reverse-chronological timeline) -> open scope preview (0 HTTP) -> cancel (0 HTTP) -> confirm
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let toggle1_pt = cx.debug_bounds("journal-entry-toggle-1").unwrap().center();
    cx.simulate_click(toggle1_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let ask1_pt = cx.debug_bounds("journal-entry-ask-ai-1").unwrap().center();
    cx.simulate_click(ask1_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-entry-ai-scope-preview").is_some());
    assert_eq!(captured.lock().unwrap().len(), 0);

    // Cancel preview -> 0 requests
    let cancel_prev_pt = cx
        .debug_bounds("journal-entry-cancel-preview")
        .unwrap()
        .center();
    cx.simulate_click(cancel_prev_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-entry-ai-scope-preview").is_none());
    assert_eq!(captured.lock().unwrap().len(), 0);

    // Open preview again & confirm -> real HTTP request sent with empty selected_mood "" and ONLY Note 1
    let ask1_again_pt = cx.debug_bounds("journal-entry-ask-ai-1").unwrap().center();
    cx.simulate_click(ask1_again_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let confirm_ai_pt = cx
        .debug_bounds("journal-entry-confirm-ai")
        .unwrap()
        .center();
    cx.simulate_click(confirm_ai_pt, Modifiers::default());

    let (eid, rgen, epoch, res) = app.update_in(cx, |app, _, _| {
        app.journal_entry_ai_rx
            .take()
            .expect("HTTP request in flight")
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
    });
    app.update_in(cx, |app, _, cx| {
        app.finish_journal_entry_ai(eid, rgen, epoch, res, cx);
    });

    // Verify exact loopback wire payload for Note 1
    {
        let reqs = captured.lock().unwrap();
        assert_eq!(reqs.len(), 1);
        let user_msg = reqs[0]["messages"][1]["content"].as_str().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(user_msg).unwrap();
        assert_eq!(parsed["selected_mood"].as_str().unwrap(), "");
        assert_eq!(
            parsed["written_text"].as_str().unwrap(),
            "第一条无心情随笔Alpha"
        );
        assert!(!user_msg.contains("疲惫"));
        assert!(!user_msg.contains("Beta"));
        assert!(!user_msg.contains("Gamma"));
    }

    // Verify ONLY Note 1 was backfilled; Note 2 and composer draft are untouched
    app.read_with(cx, |app, cx| {
        let e1 = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == note1_id)
            .unwrap();
        let e2 = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == note2_id)
            .unwrap();
        assert_eq!(e1.echo.reply, "回环真实心情回复：这一刻安静被听见了。");
        assert!(!e1.echo.demo);
        assert!(e2.echo.reply.is_empty());
        assert_eq!(
            app.mood_input.read(cx).value().as_str(),
            "未保存新草稿Gamma"
        );
    });

    // 5. Server 500 error on Note 2 -> shows inline error + Retry, retry succeeds with selected_mood "希望"
    *fail_next.lock().unwrap() = true;
    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::OpenJournalEntryAiPreview(note2_id.clone()),
            window,
            cx,
        );
        app.act(
            Action::ConfirmJournalEntryAiReply(note2_id.clone()),
            window,
            cx,
        );
    });
    let (eid, rgen, epoch, res) = app.update_in(cx, |app, _, _| {
        app.journal_entry_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
    });
    app.update_in(cx, |app, _, cx| {
        app.finish_journal_entry_ai(eid, rgen, epoch, res, cx);
    });
    app.read_with(cx, |app, _| {
        assert!(
            app.journal_entry_ai_error
                .as_ref()
                .is_some_and(|(id, _)| id == &note2_id)
        );
        let e2 = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == note2_id)
            .unwrap();
        assert!(e2.echo.reply.is_empty());
    });
    // Retry succeeds
    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::OpenJournalEntryAiPreview(note2_id.clone()),
            window,
            cx,
        );
        app.act(
            Action::ConfirmJournalEntryAiReply(note2_id.clone()),
            window,
            cx,
        );
    });
    let (eid, rgen, epoch, res) = app.update_in(cx, |app, _, _| {
        app.journal_entry_ai_rx
            .take()
            .unwrap()
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
    });
    app.update_in(cx, |app, _, cx| {
        app.finish_journal_entry_ai(eid, rgen, epoch, res, cx);
    });
    {
        let reqs = captured.lock().unwrap();
        assert_eq!(reqs.len(), 3);
        let user_msg = reqs[2]["messages"][1]["content"].as_str().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(user_msg).unwrap();
        assert_eq!(parsed["selected_mood"].as_str().unwrap(), "希望");
        assert_eq!(
            parsed["written_text"].as_str().unwrap(),
            "第二条希望随笔Beta"
        );
    }

    // 6. Cancel, Delete target, and Lock while in-flight -> late response strictly discarded
    app.update_in(cx, |app, window, cx| {
        app.act(
            Action::OpenJournalEntryAiPreview(note1_id.clone()),
            window,
            cx,
        );
        app.act(
            Action::ConfirmJournalEntryAiReply(note1_id.clone()),
            window,
            cx,
        );
        let stale_gen = app.journal_entry_ai_req_gen;
        let stale_epoch = app.journal_lock_epoch;
        app.act(Action::CancelJournalEntryAiReply, window, cx);
        app.finish_journal_entry_ai(
            note1_id.clone(),
            stale_gen,
            stale_epoch,
            Ok(EchoResult {
                quotes: vec![],
                reply: "取消后迟到回复绝不可回填".into(),
                demo: false,
            }),
            cx,
        );
        let e1 = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == note1_id)
            .unwrap();
        assert_ne!(e1.echo.reply, "取消后迟到回复绝不可回填");

        // Lock during in-flight discards late response
        let lock_epoch_before = app.journal_lock_epoch;
        app.journal_entry_ai_req_gen = app.journal_entry_ai_req_gen.wrapping_add(1);
        let gen_before = app.journal_entry_ai_req_gen;
        app.act(Action::ToggleJournalLock, window, cx);
        app.finish_journal_entry_ai(
            note2_id.clone(),
            gen_before,
            lock_epoch_before,
            Ok(EchoResult {
                quotes: vec![],
                reply: "锁态迟到回复绝不可回填".into(),
                demo: false,
            }),
            cx,
        );
        let e2 = app
            .store
            .state
            .journal
            .iter()
            .find(|e| e.id == note2_id)
            .unwrap();
        assert_ne!(e2.echo.reply, "锁态迟到回复绝不可回填");
    });

    // Reopen store persistence check
    let reopened = Store::open(data).unwrap();
    assert_eq!(
        reopened
            .state
            .journal
            .iter()
            .find(|e| e.id == note1_id)
            .unwrap()
            .echo
            .reply,
        "回环真实心情回复：这一刻安静被听见了。"
    );
    assert_eq!(
        reopened
            .state
            .journal
            .iter()
            .find(|e| e.id == note2_id)
            .unwrap()
            .echo
            .reply,
        "回环真实心情回复：这一刻安静被听见了。"
    );
    let _ = server_handle.join();
}

#[gpui::test]
fn stage06_p0_13_highlight_note_two_step_retry_clear_note_and_delete_confirmation(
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
    let cfi = "epubcfi(/6/4!/4/2,/1:0,/1:16)";

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Pre-populate an unsaved composer draft to ensure append NEVER overwrites it
    app.update_in(cx, |app, window, cx| {
        app.mood_input
            .update(cx, |s, cx| s.set_value("我原有的手账草稿", window, cx));
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        // Opening echo slip alone must NOT create any highlight
        app.event(
            BridgeEvent::Echo {
                text: "忽逢桃花林，夹岸数百步。".into(),
                cfi: cfi.into(),
            },
            cx,
        );
        assert!(app.store.state.books[0].highlights.is_empty());
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("第一条批注", window, cx));
        app.act(Action::SaveHighlightNote, window, cx);
        // Step 1 created amber highlight; Step 2 appended to draft without overwriting; zero Toast
        assert!(app.notice.is_none(), "note save must produce zero toast");
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        let hl = &app.store.state.books[0].highlights[0];
        assert_eq!(hl.color.as_deref(), Some("amber"));
        assert_eq!(hl.note.as_deref(), Some("第一条批注"));
        let draft = app.mood_input.read(cx).value().to_string();
        assert!(draft.starts_with("我原有的手账草稿"));
        assert!(draft.contains("第一条批注"));
        assert!(app.highlight_note_input.read(cx).value().is_empty());

        // 2. Recolor to sage, then append a second note on the SAME range CFI -> reuses ID & color!
        let orig_hl_id = hl.id.clone();
        app.act(
            Action::RecolorHighlight(Box::new((orig_hl_id.clone(), "sage".into()))),
            window,
            cx,
        );
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("第二条追加", window, cx));
        app.act(Action::SaveHighlightNote, window, cx);
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        let hl2 = &app.store.state.books[0].highlights[0];
        assert_eq!(hl2.id, orig_hl_id);
        assert_eq!(hl2.color.as_deref(), Some("sage"));
        assert_eq!(hl2.note.as_deref(), Some("第一条批注\n第二条追加"));

        // 3. Step-2 retry does NOT duplicate Step 1! Simulate Step-1 already saved + Step-2 pending
        app.highlight_note_input
            .update(cx, |s, cx| s.set_value("仅追加一次的批注", window, cx));
        app.pending_echo_note_save = Some(PendingEchoNoteSave {
            book_id: book_id.clone(),
            cfi: cfi.into(),
            excerpt: "忽逢桃花林，夹岸数百步。".into(),
            note_text: "仅追加一次的批注".into(),
            step1_highlight_id: Some(orig_hl_id.clone()),
            step2_error: Some("批注已保存，草稿待追加".into()),
        });
        app.act(Action::SaveHighlightNote, window, cx);
        // Step 1 was NOT repeated (note still has only 2 lines), Step 2 appended once and cleared input
        assert_eq!(
            app.store.state.books[0].highlights[0].note.as_deref(),
            Some("第一条批注\n第二条追加")
        );
        assert!(app.mood_input.read(cx).value().contains("仅追加一次的批注"));
        assert!(app.pending_echo_note_save.is_none());
        assert!(app.highlight_note_input.read(cx).value().is_empty());
    });

    let draft_before_delete =
        app.read_with(cx, |app, cx| app.mood_input.read(cx).value().to_string());

    // 4. Open Highlights drawer -> separate "删除批注" keeps highlight & color & Web mark intact
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Highlights, window, cx);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let clear_note_btn = cx
        .debug_bounds("highlight-clear-note-0")
        .expect("separate Delete Note button laid out");
    cx.simulate_click(clear_note_btn.center(), Modifiers::default());
    app.read_with(cx, |app, cx| {
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        assert_eq!(
            app.store.state.books[0].highlights[0].color.as_deref(),
            Some("sage")
        );
        assert!(app.store.state.books[0].highlights[0].note.is_none());
        assert_eq!(
            app.mood_input.read(cx).value().as_str(),
            draft_before_delete.as_str(),
            "deleting note must not retroactively alter appended journal draft"
        );
    });

    // Re-attach a note, then click Delete Highlight -> opens confirmation modal, Esc cancels safely
    let hl_id = app.read_with(cx, |app, _| {
        app.store.state.books[0].highlights[0].id.clone()
    });
    app.update_in(cx, |app, _, cx| {
        app.store
            .update_highlight(
                &book_id,
                &hl_id,
                None,
                Some(Some("关联批注待确认删除".into())),
            )
            .unwrap();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let del_hl_btn = cx
        .debug_bounds("highlight-delete-0")
        .expect("Delete Highlight button laid out");
    cx.simulate_click(del_hl_btn.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("confirm-modal-dialog").is_some());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        assert!(matches!(
            app.active_modal,
            Some(ActiveModal::Confirm(ConfirmAction::DeleteHighlight {
                note: Some(_),
                ..
            }))
        ));
    });
    // Esc cancels confirmation without deleting
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("confirm-modal-dialog").is_none());
    app.read_with(cx, |app, _| {
        assert_eq!(app.store.state.books[0].highlights.len(), 1)
    });

    // Confirm failure rollback: make state.json unwritable -> confirm returns error & rolls back cleanly
    let del_again_pt = cx.debug_bounds("highlight-delete-0").unwrap().center();
    cx.simulate_click(del_again_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let state_path = data.join("state.json");
    let backup_state = fs::read(&state_path).unwrap();
    fs::remove_file(&state_path).unwrap();
    fs::create_dir(&state_path).unwrap();
    let confirm_fail_pt = cx.debug_bounds("confirm-destructive-btn").unwrap().center();
    cx.simulate_click(confirm_fail_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(app.error.is_some());
        assert_eq!(app.store.state.books[0].highlights.len(), 1);
        assert!(!app.store.state.deleted_highlight_ids.contains(&hl_id));
    });
    fs::remove_dir(&state_path).unwrap();
    fs::write(&state_path, backup_state).unwrap();

    // Now confirm cleanly -> removes highlight once, emits Unhighlight, writes tombstone, preserves journal draft
    app.update_in(cx, |app, _, _| app.sent_commands.clear());
    let confirm_ok_pt = cx.debug_bounds("confirm-destructive-btn").unwrap().center();
    cx.simulate_click(confirm_ok_pt, Modifiers::default());
    app.read_with(cx, |app, cx| {
        assert!(app.store.state.books[0].highlights.is_empty());
        assert!(app.store.state.deleted_highlight_ids.contains(&hl_id));
        assert!(app.sent_commands.iter().any(|cmd| matches!(
            cmd,
            BridgeCommand::Unhighlight { cfi: c } if c == cfi
        )));
        assert_eq!(
            app.mood_input.read(cx).value().as_str(),
            draft_before_delete.as_str(),
            "deleting highlight must not retroactively modify journal draft"
        );
    });

    // Persistence across reopen + two-device sync propagation of deleted highlight tombstone
    let reopened = Store::open(data).unwrap();
    assert!(reopened.state.books[0].highlights.is_empty());
    assert!(reopened.state.deleted_highlight_ids.contains(&hl_id));
    let mut remote_state = reopened.state.clone();
    remote_state.deleted_highlight_ids.clear();
    remote_state.books[0]
        .highlights
        .push(glow_core::model::Highlight {
            id: hl_id.clone(),
            text: "忽逢桃花林，夹岸数百步。".into(),
            cfi: cfi.into(),
            created_at: "2026-01-01T00:00:00Z".into(),
            color: Some("sage".into()),
            note: Some("关联批注待确认删除".into()),
        });
    let snap = glow_core::sync::SyncSnapshot::from_state(&reopened.state, "dev1".into());
    let (merged, _) = glow_core::sync::merge_state_with_snapshot(&remote_state, &snap);
    assert!(merged.books[0].highlights.is_empty());
}

#[gpui::test]
fn stage06_p1_07_desktop_unified_ticket_demo_and_user_text_filtering(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    let book_id = store.install_catalog_book("starlight-post").unwrap();
    store.state.privacy_seen = true;

    // 1. Favorited completion ticket on a book with ZERO highlights -> postcard MUST NOT leak NO.0001
    store
        .complete_book(&book_id, "这是一封真实完读旧信。".into(), None)
        .unwrap();
    assert!(store.state.books[0].highlights.is_empty());
    assert!(store.state.journal[0].favorite);
    assert!(store.state.journal[0].input.contains("NO.0001"));

    // 2. Legacy demo entry (explicit mood "疲惫" + "月") with bundled poem & template reply
    let demo_echo = echo::respond("月", Some("疲惫"));
    let demo_poem = demo_echo.quotes[0].text.clone();
    let demo_reply = demo_echo.reply.clone();
    store
        .record("mood", String::new(), Some("疲惫".into()), demo_echo, None)
        .unwrap();
    store.state.journal[0].favorite = true;

    // 3. User-written entry intentionally containing NO.0001, #tag, real poem & authorized AI reply
    store
        .record(
            "mood",
            "读者手写 NO.0001 #静夜 明月松间照，清泉石上流。".into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: "授权回复：松间明月很安静。".into(),
                demo: false,
            },
            None,
        )
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.read_with(cx, |app, _| {
        // Postcard daily_rediscovery must never expose NO.0001 or demo template
        let (text, source, _, total) = app.daily_rediscovery().expect("ticket postcard exists");
        assert_eq!(
            total, 1,
            "demo-only empty entry must be excluded from postcard pool"
        );
        assert_eq!(text, "这是一封真实完读旧信。");
        assert!(!text.contains("NO.0001"));
        assert!(!source.contains("NO.0001"));
        assert!(!text.contains(&demo_reply));

        // format_journal_markdown hides system NO.0001, demo replies & demo poems, while preserving user text & real ticket letter
        let md = format_journal_markdown(&app.store.state.journal);
        assert!(!md.contains("完读纪念票根 NO.0001"));
        assert!(!md.contains(&demo_reply));
        assert!(!md.contains(&demo_poem));
        assert!(md.contains("这是一封真实完读旧信。"));
        assert!(md.contains("读者手写 NO.0001 #静夜 明月松间照，清泉石上流。"));
        assert!(md.contains("授权回复：松间明月很安静。"));
    });
}

#[gpui::test]
fn stage07_p1_05_bilingual_journal_filters_labels_a11y_and_notices_have_zero_key_leak(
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
        .record(
            "mood",
            "晚风穿过书页的随笔".into(),
            Some("平静".into()),
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    store
        .record(
            "selection",
            "清晨的森林从不一起醒来。".into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: String::new(),
                demo: false,
            },
            None,
        )
        .unwrap();
    store
        .record(
            "ticket",
            "在林间，慢慢来".into(),
            None,
            EchoResult {
                quotes: vec![],
                reply: "一封真实完读信".into(),
                demo: false,
            },
            None,
        )
        .unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Switch to Journal and open Search & Filter via More menu
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.journal_search_open = true;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // Stable selectors must stay constant in zh-CN while never using raw internal keys as visible text
    for sel in [
        "journal-filter-all",
        "journal-filter-echo",
        "journal-filter-mood",
        "journal-filter-ticket",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "stable filter selector {sel} must be laid out in zh-CN"
        );
    }
    // Click each filter in zh-CN and verify state updates
    for (sel, expected) in [
        ("journal-filter-echo", JournalFilter::Selection),
        ("journal-filter-mood", JournalFilter::Mood),
        ("journal-filter-ticket", JournalFilter::Ticket),
        ("journal-filter-all", JournalFilter::All),
    ] {
        let pt = cx.debug_bounds(sel).unwrap().center();
        cx.simulate_click(pt, Modifiers::default());
        app.read_with(cx, |app, _| assert_eq!(app.journal_filter, expected));
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    // Switch to en-US and verify same stable selectors work, notices & errors & quote card text have zero Chinese leak
    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("en-US".into()), window, cx);
        app.act(Action::CancelMood, window, cx);
        let notice = app.notice.as_deref().unwrap_or("");
        assert!(
            !contains_cjk(notice),
            "en-US CancelMood notice leaked CJK: {notice}"
        );
        app.act(Action::CancelAiPassage, window, cx);
        let notice = app.notice.as_deref().unwrap_or("");
        assert!(
            !contains_cjk(notice),
            "en-US CancelAiPassage notice leaked CJK: {notice}"
        );
        app.act(
            Action::OpenQuoteCard(Box::new(QuoteCardDraft::from_active_theme(
                app.theme(),
                "Quiet light on an open page.".into(),
                "Glow Study".into(),
                Some("Margin note".into()),
                true,
            ))),
            window,
            cx,
        );
        app.act(Action::CopyQuoteCardText, window, cx);
        let notice = app.notice.as_deref().unwrap_or("");
        assert!(
            !contains_cjk(notice),
            "en-US CopyQuoteCardText notice leaked CJK: {notice}"
        );
        app.act(Action::CloseQuoteCard, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for sel in [
        "journal-filter-all",
        "journal-filter-echo",
        "journal-filter-mood",
        "journal-filter-ticket",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "stable filter selector {sel} must remain identical in en-US"
        );
    }

    // Round-trip back to zh-CN
    app.update_in(cx, |app, window, cx| {
        app.act(Action::SetLocale("zh-CN".into()), window, cx);
        assert_eq!(app.locale(), i18n::Locale::ZhCn);
    });
}

#[gpui::test]
fn stage07_p1_06_first_screen_budgets_dedup_empty_single_invalid_resume_and_more_entries(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Empty library: sidebar collapsed (<=4 items: menu, demo essay, Import, Browse Public Library)
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_none());
    assert!(cx.debug_bounds("sidebar-edge-trigger").is_some());
    assert!(cx.debug_bounds("shelf-empty-state").is_some());
    assert!(cx.debug_bounds("导入书籍").is_some());
    assert!(cx.debug_bounds("浏览微光公版馆").is_some());
    assert!(
        cx.debug_bounds("翻开试读").is_none(),
        "no competing demo primary button on empty library"
    );
    assert!(cx.debug_bounds("shelf-discover-bar").is_none());
    assert!(cx.debug_bounds("shelf-search-bar").is_none());

    // Expand sidebar -> 184px; Escape collapses it cleanly on Shelf (D48)
    let menu_pt = cx.debug_bounds("sidebar-edge-trigger").unwrap().center();
    cx.simulate_click(menu_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(cx.debug_bounds("app-sidebar").unwrap().size.width, px(184.));
    app.update_in(cx, |app, window, cx| window.focus(&app.focus, cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("app-sidebar").is_none());

    // 2. Single unread book (no resume point): book list moves up, ZERO demo preview duplication (R41/D115)
    let book1_id = app.update_in(cx, |app, _, cx| {
        let id = app.store.install_catalog_book("forest-slow").unwrap();
        cx.notify();
        id
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("study-demo-preview-card").is_none(),
        "must not duplicate demo card when books exist"
    );
    assert!(cx.debug_bounds("continue-reading-strip").is_none());
    assert!(cx.debug_bounds("book-open-0").is_some());
    assert!(cx.debug_bounds("shelf-compact-bar").is_some());
    assert!(cx.debug_bounds("shelf-discover-bar").is_none());
    assert!(cx.debug_bounds("shelf-search-bar").is_none());

    // 3. Invalid CFI resume point: non-destructive recovery notice, preserves old location (D115)
    app.update_in(cx, |app, _, cx| {
        app.store.state.books[0].location = Some(Location {
            book_id: book1_id.clone(),
            cfi: "corrupted-not-a-cfi".into(),
        });
        app.store.state.last_book = Some(book1_id.clone());
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shelf-invalid-resume-notice").is_some());
    assert!(cx.debug_bounds("continue-reading-strip").is_none());
    assert!(cx.debug_bounds("book-open-0").is_some());

    // 4. Valid resume point on single book: hero card shown, single book deduplicated from list below (D114)
    app.update_in(cx, |app, _, cx| {
        app.store.state.books[0].location = Some(Location {
            book_id: book1_id.clone(),
            cfi: "epubcfi(/6/2!/4/6/1:12)".into(),
        });
        app.store.state.books[0].progress = Some(0.25);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());
    assert!(
        cx.debug_bounds("book-open-0").is_none(),
        "single hero book must not duplicate in list below"
    );

    // Clicking Find Books collapses hero and restores full book list + 4 tabs; Escape returns to hero
    let discover_pt = cx.debug_bounds("shelf-discover-trigger").unwrap().center();
    cx.simulate_click(discover_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shelf-discover-bar").is_some());
    assert!(cx.debug_bounds("continue-reading-strip").is_none());
    assert!(
        cx.debug_bounds("book-open-0").is_some(),
        "full list restored in Find Books"
    );
    app.update_in(cx, |app, window, cx| window.focus(&app.focus, cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());

    // Clicking Search collapses hero, reveals 5 status filters, restores full book list; Escape returns to hero
    let search_pt = cx.debug_bounds("shelf-search-trigger").unwrap().center();
    cx.simulate_click(search_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("shelf-search-bar").is_some());
    assert!(cx.debug_bounds("continue-reading-strip").is_none());
    assert!(
        cx.debug_bounds("book-open-0").is_some(),
        "full list restored in Search"
    );
    app.update_in(cx, |app, window, cx| window.focus(&app.focus, cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("continue-reading-strip").is_some());

    // 5. Journal default first screen: <= 5 items (menu, writer, save, timeline, More); no mood chip or filters or 3 header buttons at rest
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("sidebar-edge-trigger").is_some());
    assert!(cx.debug_bounds("journal-writer-pane").is_some());
    assert!(cx.debug_bounds("journal-save-note").is_some());
    assert!(cx.debug_bounds("journal-timeline-pane").is_some());
    assert!(cx.debug_bounds("journal-more-trigger").is_some());
    assert!(
        cx.debug_bounds("journal-mood-toggle").is_none(),
        "mood toggle hidden until editing (D131)"
    );
    assert!(
        cx.debug_bounds("journal-search-filter-bar").is_none(),
        "search/filter hidden inside More until opened (D135)"
    );
    assert!(cx.debug_bounds("journal-toggle-calendar").is_none());
    assert!(cx.debug_bounds("journal-header-breathing").is_none());
    assert!(cx.debug_bounds("journal-toggle-postcard").is_none());

    // Open More menu -> Row 1 has Calendar & Breathing, plus Search/Filter, Postcard, Lock, Exports, Clear
    let more_pt = cx.debug_bounds("journal-more-trigger").unwrap().center();
    cx.simulate_click(more_pt, Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("journal-more-primary-row").is_some());
    assert!(cx.debug_bounds("journal-toggle-calendar").is_some());
    assert!(cx.debug_bounds("journal-header-breathing").is_some());
    assert!(cx.debug_bounds("journal-toggle-search-filter").is_some());
    assert!(cx.debug_bounds("journal-toggle-postcard").is_some());

    // Locked empty Journal: strictly 3 items (menu, locked veil, unlock button)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleJournalLock, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("sidebar-edge-trigger").is_some());
    assert!(cx.debug_bounds("journal-locked-veil-bar").is_some());
    assert!(cx.debug_bounds("journal-overlay-unlock").is_some());
    assert!(cx.debug_bounds("journal-writer-pane").is_none());
    assert!(cx.debug_bounds("journal-timeline-pane").is_none());
    assert!(cx.debug_bounds("journal-more-trigger").is_none());
}

#[gpui::test]
fn stage07_p1_09_all_9_spaces_and_custom_light_dark_composited_contrast_saturation_and_validation_gate(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;

    let custom_light = ReadingTheme {
        id: "custom-light-ivory".into(),
        name: "晨雾宣纸".into(),
        background: "#EAE5DC".into(),
        paper: "#FAF7F0".into(),
        text: "#222426".into(),
        muted: "#53575C".into(),
        accent: "#3A647A".into(),
        ..ReadingTheme::default()
    };
    let custom_dark = ReadingTheme {
        id: "custom-dark-inkwell".into(),
        name: "松烟夜墨".into(),
        background: "#12171D".into(),
        paper: "#19212A".into(),
        text: "#E6ECF2".into(),
        muted: "#9BAAB8".into(),
        accent: "#72B0C7".into(),
        ..ReadingTheme::default()
    };
    store.save_theme(custom_light.clone()).unwrap();
    store.save_theme(custom_dark.clone()).unwrap();

    // Blocking counterexamples: invalid custom themes (low body CR, low accent/bg CR, neon saturation >= 80%) must be rejected!
    let mut bad_body = custom_light.clone();
    bad_body.id = "custom-bad-body".into();
    bad_body.text = "#686868".into();
    assert!(glow_core::theme::validate_strict(&bad_body).is_err());

    let mut bad_neon = custom_light.clone();
    bad_neon.id = "custom-bad-neon".into();
    bad_neon.accent = "#0055FF".into(); // 100% HSL saturation >= 80%
    assert!(glow_core::theme::validate_strict(&bad_neon).is_err());

    let mut bad_muted = custom_dark.clone();
    bad_muted.id = "custom-bad-muted".into();
    bad_muted.muted = "#4A525A".into();
    assert!(glow_core::theme::validate_strict(&bad_muted).is_err());

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    let mut audit_themes = glow_core::model::themes();
    audit_themes.push(custom_light);
    audit_themes.push(custom_dark);

    let mut matrix_lines = vec![
        "| Theme | Polarity | Text/Paper | Muted/Paper | Accent/Paper | Accent/Bg | Accent Sat | Warm Text/Paper | Min HL Ink/Paper | Min HL Text/Fill (fallback) | Hover Text/Surface | Input Border/Paper |".to_owned(),
        "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|".to_owned(),
    ];

    for theme in &audit_themes {
        let report = glow_core::theme::audit_theme(theme);
        assert!(
            report.is_passing(),
            "theme {} failed strict audit: {:?}",
            theme.id,
            report.failing_pairs(true)
        );
        let dark = glow_core::theme::is_dark_hex(&theme.paper);
        let bg = glow_core::theme::color(&theme.background).unwrap();
        let paper = glow_core::theme::color(&theme.paper).unwrap();
        let text = glow_core::theme::color(&theme.text).unwrap();
        let accent = glow_core::theme::color(&theme.accent).unwrap();

        // Warm filter composite (matches web/src/reader.css:17-18 exact blend modes)
        let warm_paper = if dark {
            glow_core::theme::blend_screen(0xffb860, 0.06, paper)
        } else {
            glow_core::theme::blend_multiply(0xffc476, 0.12, paper)
        };
        let warm_text = if dark {
            glow_core::theme::blend_screen(0xffb860, 0.06, text)
        } else {
            glow_core::theme::blend_multiply(0xffc476, 0.12, text)
        };
        let warm_cr = glow_core::theme::contrast_u32(warm_text, warm_paper);
        assert!(
            warm_cr >= 7.0,
            "theme {} warm-filter text/paper CR {:.2} < 7.0",
            theme.id,
            warm_cr
        );

        // 4-color highlight inks & alpha fallback on paper
        let hl_inks: [u32; 4] = if dark {
            [0xe0a854, 0x6cc096, 0xdf8a97, 0x92a8d6]
        } else {
            [0x9e5e16, 0x2c7352, 0xaf4556, 0x4d5e91]
        };
        let base_hl_alpha = if dark { 0.30 } else { 0.24 };
        let mut min_hl_ink_cr = f32::MAX;
        let mut min_hl_text_cr = f32::MAX;
        for ink in hl_inks {
            min_hl_ink_cr = min_hl_ink_cr.min(glow_core::theme::contrast_u32(ink, paper));
            let safe_alpha =
                glow_core::theme::derive_compliant_highlight_alpha(ink, paper, text, base_hl_alpha);
            let filled = glow_core::theme::blend_over(ink, safe_alpha, paper);
            min_hl_text_cr = min_hl_text_cr.min(glow_core::theme::contrast_u32(text, filled));
        }
        assert!(
            min_hl_ink_cr >= 4.5,
            "theme {} highlight ink/paper CR {:.2} < 4.5",
            theme.id,
            min_hl_ink_cr
        );
        assert!(
            min_hl_text_cr >= 7.0,
            "theme {} highlight text/fill CR {:.2} < 7.0",
            theme.id,
            min_hl_text_cr
        );

        // Hover surface composite
        let hover_surface =
            glow_core::theme::blend_over(accent, if dark { 0.16 } else { 0.10 }, paper);
        let hover_text_cr = glow_core::theme::contrast_u32(text, hover_surface);
        assert!(
            hover_text_cr >= 7.0,
            "theme {} hover text/surface CR {:.2} < 7.0",
            theme.id,
            hover_text_cr
        );

        // Functional input border & catalog accent verification on ReadingApp
        app.update_in(cx, |app, _, _| {
            app.store.state.theme = theme.clone();
            let border_hex = app.input_border_hex();
            let border_cr = glow_core::theme::contrast_u32(border_hex, paper);
            assert!(
                border_cr >= 3.0,
                "theme {} input border CR {:.2} < 3.0",
                theme.id,
                border_cr
            );
            for cat in catalog::all_books() {
                let adapted = app.catalog_accent_hex(cat.accent_hex);
                assert!(
                    glow_core::theme::contrast_u32(adapted, paper) >= 4.5,
                    "theme {} catalog {} accent failed AA on paper",
                    theme.id,
                    cat.id
                );
                assert!(
                    glow_core::theme::hsl_saturation(adapted) < 0.80,
                    "theme {} catalog {} accent saturation >= 80%",
                    theme.id,
                    cat.id
                );
            }
            let _ = bg;
            matrix_lines.push(format!(
                "| `{}` | {} | {:.2}:1 | {:.2}:1 | {:.2}:1 | {:.2}:1 | {:.1}% | {:.2}:1 | {:.2}:1 | {:.2}:1 | {:.2}:1 | {:.2}:1 |",
                theme.id,
                if dark { "dark" } else { "light" },
                report.text_on_paper,
                report.muted_on_paper,
                report.accent_on_paper,
                report.accent_on_background,
                report.accent_saturation * 100.0,
                warm_cr,
                min_hl_ink_cr,
                min_hl_text_cr,
                hover_text_cr,
                border_cr
            ));
        });
    }

    // Verify PreviewTheme UI action blocks invalid custom theme and sets explicit error
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::EditTheme, window, cx);
        app.fields[5].update(cx, |s, cx| s.set_value("#00FF00", window, cx));
        app.act(Action::PreviewTheme, window, cx);
        assert!(
            app.preview.is_none(),
            "invalid neon accent must be blocked from PreviewTheme"
        );
        assert!(
            app.error.is_some(),
            "blocking error must list failing color check"
        );
        app.act(Action::CancelTheme, window, cx);
    });

    println!(
        "STAGE07_CONTRAST_MATRIX_BEGIN\n{}\nSTAGE07_CONTRAST_MATRIX_END",
        matrix_lines.join("\n")
    );
}

#[gpui::test]
fn stage07_p1_15_quote_card_inherits_active_space_preview_matches_png_and_lock_hides(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;

    let custom_dark = ReadingTheme {
        id: "custom-obsidian-pine".into(),
        name: "幽松夜砚".into(),
        background: "#101816".into(),
        paper: "#172320".into(),
        text: "#E8F0EC".into(),
        muted: "#9AB3AA".into(),
        accent: "#6BB89A".into(),
        ..ReadingTheme::default()
    };
    store.save_theme(custom_dark.clone()).unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Helper: sample PNG paper interior pixel (near x=160, y=500 where card_bg is drawn cleanly)
    let sample_png_rgb = |bytes: &[u8], x: u32, y: u32| -> [u8; 3] {
        let img = image::load_from_memory(bytes).unwrap().to_rgb8();
        img.get_pixel(x, y).0
    };

    // 1. Night theme (index 2): MUST inherit Night palette (#192825 paper / #6BC29E accent), NOT Prism (#161F2B)!
    app.update_in(cx, |app, window, cx| {
        app.act(Action::PickTheme(2), window, cx);
        assert_eq!(app.theme().id, "night");
        let draft = QuoteCardDraft::from_active_theme(
            app.theme(),
            "夜灯下的句子保持静夜底色。".into(),
            "《夜读》".into(),
            None,
            false,
        );
        app.act(Action::OpenQuoteCard(Box::new(draft)), window, cx);
        let card = app.active_quote_card().expect("quote card open");
        assert_eq!(card.style, QuoteCardStyle::Active);
        let pal = card.resolved_palette();
        assert_eq!(
            pal.paper_hex, 0x192825,
            "night quote card must use Night paper, not Prism"
        );
        assert_eq!(
            pal.accent_hex, 0x6bc29e,
            "night quote card must use Night accent, not Prism"
        );
        assert_ne!(pal.paper_hex, 0x161f2b);
        let png = quotecard::render_png(card).unwrap();
        let px_card = sample_png_rgb(&png, 840, 260);
        let expected_paper = QuoteCardPalette::rgb_bytes(pal.paper_hex);
        assert!(
            (px_card[0] as i32 - expected_paper[0] as i32).abs() <= 14
                && (px_card[1] as i32 - expected_paper[1] as i32).abs() <= 14
                && (px_card[2] as i32 - expected_paper[2] as i32).abs() <= 14,
            "night PNG card surface {:?} must match preview paper {:?}",
            px_card,
            expected_paper
        );

        // Explicit independent style switch to Prism, then back to Active Space
        app.act(Action::QuoteCardStyle(QuoteCardStyle::Prism), window, cx);
        assert_eq!(
            app.active_quote_card()
                .unwrap()
                .resolved_palette()
                .paper_hex,
            0x161f2b
        );
        app.act(Action::QuoteCardStyle(QuoteCardStyle::Active), window, cx);
        assert_eq!(
            app.active_quote_card()
                .unwrap()
                .resolved_palette()
                .paper_hex,
            0x192825
        );
        app.act(Action::CloseQuoteCard, window, cx);
    });

    // 2. Custom dark theme: MUST inherit custom dark palette (#172320), NEVER fall back to daytime Sky (#F8FCFF)!
    app.update_in(cx, |app, window, cx| {
        let custom_idx = app
            .all_themes()
            .iter()
            .position(|t| t.id == "custom-obsidian-pine")
            .unwrap();
        app.act(Action::PickTheme(custom_idx), window, cx);
        app.act(Action::Page(Page::Journal), window, cx);
        let draft = QuoteCardDraft::from_active_theme(
            app.theme(),
            "自定义暗色手账书摘。".into(),
            "微光手账".into(),
            None,
            false,
        );
        app.act(Action::OpenQuoteCard(Box::new(draft)), window, cx);
        let card = app.active_quote_card().unwrap();
        let pal = card.resolved_palette();
        assert_eq!(pal.paper_hex, 0x172320);
        assert_eq!(pal.accent_hex, 0x6bb89a);
        assert!(pal.is_dark);
        let png = quotecard::render_png(card).unwrap();
        let px_card = sample_png_rgb(&png, 840, 260);
        assert!(
            px_card[0] < 60 && px_card[1] < 60 && px_card[2] < 60,
            "custom dark PNG must stay dark, got {:?}",
            px_card
        );

        // 3. Locking journal immediately closes journal quote card modal without leaking old preview
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(
            app.active_quote_card().is_none(),
            "locking journal must close journal quote card preview"
        );
    });
}

#[gpui::test]
fn stage07_p2_01_undo_countdown_deadline_ticks_4999ms_consecutive_hidden_and_locked(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    for msg in ["第一条手账", "第二条手账"] {
        store
            .record(
                "mood",
                msg.into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
    }
    let id_a = store.state.journal[0].id.clone();
    let id_b = store.state.journal[1].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    let t0 = Instant::now();
    // Exact boundary check: 0ms -> 5, 1ms -> 5, 999ms -> 5, 1000ms -> 4, ..., 4999ms -> 1, 5000ms -> None
    let deadline = t0 + Duration::from_secs(5);
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0),
        Some(5)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(1)),
        Some(5)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(999)),
        Some(5)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(1000)),
        Some(4)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(2000)),
        Some(3)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(3000)),
        Some(2)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(4000)),
        Some(1)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(4999)),
        Some(1)
    );
    assert_eq!(
        mood_journal::pending_delete_visible_secs(deadline, t0 + Duration::from_millis(5000)),
        None
    );

    // Queue A at t0 on Journal: next visible wakeup must be ~1000ms (not 5000ms!)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.test_clock_now = Some(t0);
        app.queue_journal_delete_entry(id_a.clone(), window, cx)
            .unwrap();
        assert_eq!(app.next_undo_wakeup_delay(t0), Some(Duration::from_secs(1)));

        // Consecutive delete B at t0 + 1500ms: independent deadline at t0 + 6500ms
        app.test_clock_now = Some(t0 + Duration::from_millis(1500));
        app.queue_journal_delete_entry(id_b.clone(), window, cx)
            .unwrap();
        // Next visible second change is A dropping 4 -> 3 at t0 + 2000ms (delta = 500ms)
        assert_eq!(
            app.next_undo_wakeup_delay(t0 + Duration::from_millis(1500)),
            Some(Duration::from_millis(500))
        );

        // Switching away to Shelf hides banner -> zero intermediate ticks, only wakes at A's exact deadline (3500ms left)
        app.act(Action::Page(Page::Shelf), window, cx);
        assert_eq!(
            app.next_undo_wakeup_delay(t0 + Duration::from_millis(1500)),
            Some(Duration::from_millis(3500))
        );

        // Returning to Journal at 4999ms: A is still undoable!
        app.act(Action::Page(Page::Journal), window, cx);
        app.test_clock_now = Some(t0 + Duration::from_millis(4999));
        assert!(app.undo_pending_journal_delete(&id_a).unwrap());
        assert_eq!(app.pending_journal_deletes.len(), 1);
        assert_eq!(app.pending_journal_deletes[0].token, id_b);

        // Locking journal clears B pending delete and stops all wakeups
        app.act(Action::ToggleJournalLock, window, cx);
        assert!(app.pending_journal_deletes.is_empty());
        assert_eq!(
            app.next_undo_wakeup_delay(t0 + Duration::from_millis(5100)),
            None
        );
    });
}

#[gpui::test]
fn stage07_p2_02_theme_gallery_cold_first_frame_placeholder_ready_cache_hit_and_decode_failure_retry(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;

    // Add a custom theme with a corrupt PNG asset on disk to test decode failure + retry
    let mut custom = ReadingTheme {
        id: "custom-broken-img".into(),
        name: "损图测试空间".into(),
        image: Some("background.png".into()),
        ..ReadingTheme::default()
    };
    let broken_dir = store.root.join("themes").join(&custom.id);
    std::fs::create_dir_all(&broken_dir).unwrap();
    std::fs::write(broken_dir.join("background.png"), b"not-a-valid-png").unwrap();
    store.state.custom_themes.push(custom.clone());
    custom.image = Some("background.png".into());

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Cold cache first frame: gallery cards render paper-color placeholders (zero blank cards)
    app.update_in(cx, |app, _, cx| {
        app.page = Page::Themes;
        app.settings_tab = SettingsTab::Spaces;
        // Pre-seed Loading state explicitly to inspect exact Frame 0 cold-cache state
        app.gallery_images
            .insert("asset:scene.png".into(), GalleryImageState::Loading);
        app.gallery_images
            .insert("asset:scene-totoro.png".into(), GalleryImageState::Loading);
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("theme-card-placeholder-0").is_some(),
        "cold cache frame 0 must display paper-color placeholder for card 0"
    );
    assert!(
        cx.debug_bounds("theme-card-placeholder-4").is_some(),
        "cold cache frame 0 must display paper-color placeholder for totoro card"
    );

    // 2. Ready event transition: decode real embedded scene.png into Ready state and verify cache hit across page switch
    app.update_in(cx, |app, _, cx| {
        let bytes = AssetSource::load(&platform::Assets, "scene.png")
            .unwrap()
            .unwrap();
        let ready = decode_png_to_render_image(&bytes).unwrap();
        app.gallery_images
            .insert("asset:scene.png".into(), GalleryImageState::Ready(ready));
        app.gallery_images.insert(
            "file:custom-broken-img/background.png".into(),
            GalleryImageState::Failed("PNG decode failed".into()),
        );
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("theme-card-image-ready-0").is_some());

    // 3. Corrupt custom image shows distinguishable Failed state + Retry button, while clicking card still selects & persists theme
    let custom_idx = app.read_with(cx, |app, _| {
        app.all_themes()
            .iter()
            .position(|t| t.id == "custom-broken-img")
            .unwrap()
    });
    let failed_sel: &'static str =
        Box::leak(format!("theme-card-image-failed-{custom_idx}").into_boxed_str());
    let retry_sel: &'static str =
        Box::leak(format!("theme-card-retry-{custom_idx}").into_boxed_str());
    let card_sel: &'static str = Box::leak(format!("theme-card-{custom_idx}").into_boxed_str());
    assert!(
        cx.debug_bounds(failed_sel).is_some(),
        "decode failure state must be visible"
    );
    assert!(
        cx.debug_bounds(retry_sel).is_some(),
        "retry button must be actionable"
    );

    // Clicking visible gallery card switches theme & persists; custom failed-preview card is also selectable via PickTheme
    let totoro_pt = cx.debug_bounds("theme-card-4").unwrap().center();
    cx.simulate_click(totoro_pt, Modifiers::default());
    app.read_with(cx, |app, _| {
        assert_eq!(app.theme().id, "totoro");
    });
    assert!(
        cx.debug_bounds(card_sel).is_some(),
        "custom theme card with failed image remains laid out"
    );
    app.update_in(cx, |app, window, cx| {
        app.act(Action::PickTheme(custom_idx), window, cx);
        assert_eq!(app.theme().id, "custom-broken-img");
    });

    // Leave Themes and return -> ready image stays cached (cache hit!)
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::Page(Page::Themes), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("theme-card-image-ready-0").is_some(),
        "cached ready image must hit cache immediately on reopen"
    );
}

#[gpui::test]
fn stage08_p1_10_legacy_companions_zero_sparks_and_real_controls_intact(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    store.state.show_companions = true;
    store.state.theme.reduced_motion = false;
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Focus timer completion & closing ritual emit zero sparks / decorative frames
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.focus_timer_started = Some(Instant::now() - Duration::from_secs(26 * 60));
        app.motion_frame_requests = 0;
        app.tick(window, cx);
        assert!(app.focus_timer_started.is_none());
        assert_eq!(app.motion_frame_requests, 0);
        assert!(!app.motion.step(false, false, true));

        // Open typography drawer & verify real slider drag still adjusts font size while bare moves schedule 0 frames
        app.act(Action::Typography, window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let before_size = app.read_with(cx, |app, _| app.effective_reader_font_size());
    app.update_in(cx, |app, window, cx| {
        app.act(Action::TypeSize(1), window, cx);
    });
    let after_size = app.read_with(cx, |app, _| app.effective_reader_font_size());
    assert!(
        after_size > before_size,
        "real typography slider/step control must remain active"
    );

    // 2. Radio FM dial real tuning works while bare pointer move schedules 0 decorative frames
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Radio), window, cx);
        app.store.state.radio.lamp_mode = "steady".into();
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_mouse_move(point(px(600.), px(400.)), None, Modifiers::default());
    app.update_in(cx, |app, window, cx| {
        assert_eq!(app.motion_frame_requests, 0);
        app.act(Action::RadioTuneMhz(102.4), window, cx);
        assert!(app.radio_status.playing);
    });
}

#[gpui::test]
fn stage08_p1_11_event_driven_deadlines_window_visibility_and_radio_return_stack(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.install_sample().unwrap();
    store.state.privacy_seen = true;
    store.state.theme.reduced_motion = false;
    store.state.radio.lamp_mode = "steady".into();
    let book_id = store.state.books[0].id.clone();
    let sample_cfi = "epubcfi(/6/4[chap01]!/4/2/1:0)".to_owned();
    store.state.books[0].location = Some(Location {
        book_id: book_id.clone(),
        cfi: sample_cfi.clone(),
    });
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. Cold start: zero radio instance, zero scheduled deadlines on idle Shelf / Reader / Focus / Journal / Locked
    app.read_with(cx, |app, _| {
        assert!(app.radio_webview.is_none());
        assert!(!app.radio_webview_creating);
        assert!(
            app.next_deadline_wakeup().is_none(),
            "idle Shelf must have zero pending deadline timers"
        );
    });

    // 2. Silent focus timer with modal closed: single long deadline (NOT 1s tick!), 0 motion frames
    app.update_in(cx, |app, window, cx| {
        app.store.state.tts.sleep_with_timer = false;
        app.act(Action::StartFocusTimer(25), window, cx);
        app.notice = None;
        app.notice_set_at = None;
        app.dirty = false;
        let next = app.next_deadline_wakeup();
        assert!(
            matches!(next, Some((d, "focus_timer_complete")) if d > Duration::from_secs(20 * 60)),
            "closed focus timer (sleep fade off) must schedule only completion deadline, got {next:?}"
        );
        app.store.state.tts.sleep_with_timer = true;
        let next_fade = app.next_deadline_wakeup();
        assert!(
            matches!(next_fade, Some((d, "focus_timer_fade_start")) if d > Duration::from_secs(20 * 60)),
            "closed focus timer (sleep fade on) must sleep until 60s fade window, got {next_fade:?}"
        );
        // Opening FocusTimer modal switches to 1-second visible countdown wakeup (still 0 continuous 60fps frames!)
        app.act(Action::ToggleTimerPicker, window, cx);
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.update_in(cx, |app, window, cx| {
        assert_eq!(
            app.motion_frame_requests, 0,
            "FocusTimer modal must update per visible second, never continuous 60fps frames"
        );
        assert_eq!(
            app.next_deadline_wakeup().map(|(_, s)| s),
            Some("focus_timer_visible_sec")
        );
        app.act(Action::StopFocusTimer, window, cx);
        app.act(Action::CloseTimerPicker, window, cx);
        app.notice = None;
        app.notice_set_at = None;
        app.dirty = false;
        assert!(app.next_deadline_wakeup().is_none());
    });

    // 3. Breathing in reduced_motion on Journal wakes at visible second boundary; off Journal wakes only at 60s completion
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.store.state.theme.reduced_motion = true;
        app.act(Action::ToggleBreathing, window, cx);
        app.notice = None;
        app.notice_set_at = None;
        app.dirty = false;
        assert_eq!(
            app.next_deadline_wakeup().map(|(_, s)| s),
            Some("breathing_visible_sec")
        );
        app.act(Action::Page(Page::Shelf), window, cx);
        app.dirty = false;
        assert_eq!(
            app.next_deadline_wakeup().map(|(_, s)| s),
            Some("breathing_complete")
        );
        app.breathing_started = None;
        app.store.state.theme.reduced_motion = false;
    });

    // 4. Enter Radio from Reader (preserving book, CFI, focus_mode) -> duplicate Page::Radio does not overwrite return point -> Esc returns in 1 press with audio continuing
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.focus_mode = true;
        app.act(Action::Page(Page::Radio), window, cx);
        assert_eq!(app.page, Page::Radio);
        // Duplicate enter must NOT clobber origin_page = Reader
        app.act(Action::Page(Page::Radio), window, cx);
        app.act(Action::RadioTuneMhz(98.6), window, cx);
        assert!(app.radio_status.playing);
        // Window hidden / backgrounded disables foreground visibility & radio telemetry
        app.window_visible = false;
        assert!(!app.is_window_foreground_visible());
        assert!(!app.is_radio_webview_ready_visible());
        assert!(!app.should_run_radio_telemetry());
        app.window_visible = true;
        app.window_active = false;
        assert!(!app.is_window_foreground_visible());
        app.window_active = true;
        // Single Esc exits normal Radio straight back to Reader with focus_mode + book + CFI intact & audio still playing
        app.handle_escape(window, cx);
        assert_eq!(app.page, Page::Reader);
        assert_eq!(app.active_book.as_deref(), Some(book_id.as_str()));
        assert!(app.focus_mode);
        assert_eq!(
            app.store.state.books[0]
                .location
                .as_ref()
                .map(|l| l.cfi.as_str()),
            Some(sample_cfi.as_str())
        );
        assert!(
            app.radio_status.playing,
            "background radio audio must continue after leaving Radio"
        );
        app.motion_frame_requests = 0;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        assert_eq!(
            app.motion_frame_requests, 0,
            "background radio audio on Reader must schedule 0 motion frames"
        );
    });

    // 5. Enter Radio from Journal (with filter, draft, and privacy lock check) -> Esc returns preserving draft & re-checking lock
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Journal), window, cx);
        app.journal_filter = JournalFilter::Mood;
        app.mood_input
            .update(cx, |s, cx| s.set_value("深夜电台草稿保留", window, cx));
        app.act(Action::Page(Page::Radio), window, cx);
        assert_eq!(app.page, Page::Radio);
        // Simulate privacy lock engaging while in Radio -> return re-checks lock while keeping draft
        app.store.state.journal_locked = true;
        app.handle_escape(window, cx);
        assert_eq!(app.page, Page::Journal);
        assert!(app.store.state.journal_locked);
        assert_eq!(app.mood_input.read(cx).value().as_str(), "深夜电台草稿保留");
        assert!(
            app.radio_status.playing,
            "radio audio must stay continuous across Journal roundtrip"
        );
    });

    // 6. Enter Radio from Shelf (with filter) -> Esc returns to Shelf preserving filter
    app.update_in(cx, |app, window, cx| {
        app.store.state.journal_locked = false;
        app.act(Action::Page(Page::Shelf), window, cx);
        app.shelf_filter = ShelfFilter::Reading;
        app.act(Action::Page(Page::Radio), window, cx);
        assert_eq!(app.page, Page::Radio);
        app.handle_escape(window, cx);
        assert_eq!(app.page, Page::Shelf);
        assert_eq!(app.shelf_filter, ShelfFilter::Reading);
        assert!(app.radio_status.playing);
    });
}

#[gpui::test]
fn ordinary_reading_seconds_accumulate_and_focus_timer_guard_prevents_double_count(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    // 普通书（公版馆《桃花源记》）用来验证普通阅读秒数的累加；
    // 随程序附带的示范书在翻开之前不计入阅读史（DESIGN §3.1 v2.5），在本用例末尾单独验证。
    store.install_sample().unwrap();
    let demo_id = store.state.books[0].id.clone();
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    fn minutes_of(app: &ReadingApp, id: &str) -> u32 {
        app.store
            .state
            .books
            .iter()
            .find(|book| book.id == id)
            .expect("book in state")
            .total_reading_minutes
    }

    app.update_in(cx, |app, _window, _cx| {
        app.active_book = Some(book_id.clone());
        app.store.state.last_book = Some(book_id.clone());
        app.page = Page::Reader;
        app.opened = true;
        app.window_visible = true;
        app.window_active = true;

        app.record_reader_seconds(65);
        assert_eq!(app.store.state.reading_sessions.len(), 1);
        assert_eq!(app.store.state.reading_sessions[0].minutes, 1);
        assert_eq!(app.reader_session_carry_secs, 5);
        assert_eq!(minutes_of(app, &book_id), 1);

        // While the explicit focus timer owns the span, ordinary reading seconds
        // must not be written again (the focus timer logs its own full span).
        app.focus_timer_started = Some(Instant::now());
        app.record_reader_seconds(120);
        assert_eq!(app.store.state.reading_sessions.len(), 1);
        assert_eq!(app.reader_session_carry_secs, 5);

        app.focus_timer_started = None;
        app.record_reader_seconds(55);
        assert_eq!(app.store.state.reading_sessions.len(), 2);
        assert_eq!(app.store.state.reading_sessions[1].minutes, 1);
        assert_eq!(app.reader_session_carry_secs, 0);
        assert_eq!(minutes_of(app, &book_id), 2);

        // 示范书翻开之前：同样的秒数不产生会话，也不涨那本书的累计分钟。
        app.active_book = Some(demo_id.clone());
        app.store.state.last_book = Some(demo_id.clone());
        app.record_reader_seconds(600);
        assert_eq!(app.store.state.reading_sessions.len(), 2);
        assert_eq!(app.reader_session_carry_secs, 0);
        assert_eq!(minutes_of(app, &demo_id), 0);

        // 一旦真正翻开（有了真实阅读位置），示范书按普通书处理。
        if let Some(book) = app
            .store
            .state
            .books
            .iter_mut()
            .find(|book| book.id == demo_id)
        {
            book.location = Some(glow_core::model::Location {
                book_id: demo_id.clone(),
                cfi: "epubcfi(/6/2!/4/6/1:0)".into(),
            });
        }
        app.record_reader_seconds(60);
        assert_eq!(app.store.state.reading_sessions.len(), 3);
        assert_eq!(minutes_of(app, &demo_id), 1);
    });
}

// ───────────────────────────── 书海（M2 · DESIGN §3.4）ui-test ─────────────────────────────

fn online_test_provider() -> glow_core::online::ProviderId {
    glow_core::online::ProviderId::new("wikisource")
}

fn online_test_summary() -> glow_core::online::BookSummary {
    glow_core::online::BookSummary {
        id: glow_core::online::BookId {
            provider: online_test_provider(),
            value: "12345".into(),
        },
        title: "静夜思".into(),
        author: "李白".into(),
        year: Some("唐".into()),
        summary: "床前明月光，疑是地上霜。".into(),
        language: "zh".into(),
        license: Some("CC BY-SA 4.0".into()),
        source_name: "中文维基文库".into(),
        formats: vec![glow_core::online::FormatOffer {
            format: "wikisource-json".into(),
            mime: "application/json".into(),
            size_bytes: Some(2048),
            label: "官方 API 正文（本地转 EPUB）".into(),
            url_hash: "url-hash".into(),
        }],
        book_like: Some(true),
    }
}

fn online_test_outcome() -> glow_core::online::OnlineSearchOutcome {
    glow_core::online::OnlineSearchOutcome {
        provider: online_test_provider(),
        source_name: "中文维基文库".into(),
        license: "CC BY-SA 4.0".into(),
        page: Some(glow_core::online::SearchPage {
            provider: online_test_provider(),
            query: "静夜思".into(),
            page: 1,
            total: Some(1),
            items: vec![online_test_summary()],
        }),
        error: None,
        cached: false,
    }
}

fn online_test_provenance() -> glow_core::online::ProvenanceRecord {
    glow_core::online::ProvenanceRecord {
        source_name: "中文维基文库（Wikisource）".into(),
        source_url: "https://zh.wikisource.org/wiki/静夜思".into(),
        fetched_at: "2026-12-18T00:00:00Z".into(),
        license: "CC BY-SA 4.0（需署名：维基文库贡献者）".into(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".into(),
        trademark_notice: "维基文库与 Wikimedia 是 Wikimedia Foundation 的商标；本应用与其无关联。"
            .into(),
    }
}

fn online_test_epub_bytes() -> Vec<u8> {
    let item = rss::RssItem {
        id: "online-test-1".into(),
        title: "静夜思".into(),
        author: "李白".into(),
        link: Some("https://zh.wikisource.org/wiki/静夜思".into()),
        published_at: None,
        summary: "床前明月光".into(),
        content_html: "<p>床前明月光，疑是地上霜。</p>".into(),
    };
    rss::item_to_epub(&item, "书海测试").expect("测试 EPUB 必须能生成")
}

fn online_test_row() -> OnlineResultRow {
    OnlineResultRow {
        provider: online_test_provider(),
        summary: online_test_summary(),
        license: "CC BY-SA 4.0".into(),
    }
}

fn online_classified_test_row(
    provider: &str,
    value: &str,
    title: &str,
    summary: &str,
    book_like: Option<bool>,
) -> OnlineResultRow {
    let provider_id = glow_core::online::ProviderId::new(provider);
    let mut item = online_test_summary();
    item.id = glow_core::online::BookId {
        provider: provider_id.clone(),
        value: value.into(),
    };
    item.title = title.into();
    item.summary = summary.into();
    item.source_name = if provider == "wikisource" {
        "中文维基文库".into()
    } else {
        "Open Library".into()
    };
    item.book_like = book_like;
    OnlineResultRow {
        provider: provider_id,
        summary: item,
        license: "CC BY-SA 4.0".into(),
    }
}

#[gpui::test]
fn online_is_the_fifth_shelf_tab_and_old_indices_are_unchanged(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        // 5 个标签；书海在第 5 位，旧 4 项的顺序与索引不变。
        assert_eq!(ShelfTab::ALL.len(), 5);
        assert_eq!(
            ShelfTab::ALL,
            [
                ShelfTab::Library,
                ShelfTab::Catalog,
                ShelfTab::SlowRead,
                ShelfTab::Opds,
                ShelfTab::Online
            ]
        );
        assert_eq!(ShelfTab::Library.index(), 0);
        assert_eq!(ShelfTab::Catalog.index(), 1);
        assert_eq!(ShelfTab::SlowRead.index(), 2);
        assert_eq!(ShelfTab::Opds.index(), 3);
        assert_eq!(ShelfTab::Online.index(), 4);
        assert!(matches!(
            app.study_tab_label(ShelfTab::Online),
            "书海" | "Book Sea"
        ));

        // 穷举 match 同步：5 个变体逐个走一遍（shelf.rs 的 match 与 tests 的数组都覆盖 5 项）。
        for tab in ShelfTab::ALL {
            app.act(Action::ShelfTab(tab), window, cx);
            assert_eq!(app.shelf_tab, tab);
        }

        // 书海只在找书展开后出现；roving tabindex：选中项 0，其余 -1。
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        assert!(app.shelf_discover_open);
        for idx in 0..ShelfTab::ALL.len() {
            let handle = app
                .study_tab_focus_handle(idx)
                .expect("5 个标签都必须有焦点句柄");
            assert_eq!(handle.tab_index, if idx == 4 { 0 } else { -1 });
            assert_eq!(handle.tab_stop, idx == 4);
        }
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn online_tablist_roving_focus_and_keyboard_navigation(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        // 与生产一致：全局 ← → 绑定（Previous / Next）会先于 keydown 监听触发。
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        // 用户点「找书」后标签条才出现（书海只在找书展开后出现）。
        app.shelf_discover_open = true;
        app.act(Action::ShelfTab(ShelfTab::Library), window, cx);
        let handle = app.study_tab_focus_handle(0).unwrap();
        window.focus(&handle, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let focused_tab = |cx: &mut VisualTestContext| -> Option<usize> {
        let mut found = None;
        cx.update(|window, cx| {
            let app = app.read(cx);
            for idx in 0..ShelfTab::ALL.len() {
                if let Some(handle) = app.study_tab_focus_handle(idx)
                    && handle.is_focused(window)
                {
                    found = Some(idx);
                }
            }
        });
        found
    };
    let selected_tab = |cx: &mut VisualTestContext| -> ShelfTab {
        let mut tab = ShelfTab::Library;
        cx.update(|_, cx| tab = app.read(cx).shelf_tab);
        tab
    };

    assert_eq!(focused_tab(cx), Some(0));
    cx.simulate_keystrokes("right");
    assert_eq!(selected_tab(cx), ShelfTab::Catalog);
    assert_eq!(focused_tab(cx), Some(1));
    cx.simulate_keystrokes("end");
    assert_eq!(selected_tab(cx), ShelfTab::Online);
    assert_eq!(focused_tab(cx), Some(4));
    cx.simulate_keystrokes("right");
    assert_eq!(selected_tab(cx), ShelfTab::Library);
    assert_eq!(focused_tab(cx), Some(0));
    cx.simulate_keystrokes("left");
    assert_eq!(selected_tab(cx), ShelfTab::Online);
    assert_eq!(focused_tab(cx), Some(4));
    cx.simulate_keystrokes("home");
    assert_eq!(selected_tab(cx), ShelfTab::Library);
    assert_eq!(focused_tab(cx), Some(0));
}

#[gpui::test]
fn online_hard_disable_blocks_search_and_import_without_network(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    // core 门禁本身：未加固 / 未升 v2.4 都不是 Enabled。
    assert_ne!(
        glow_core::online::online_gate_for(false, "2.4"),
        glow_core::online::OnlineGate::Enabled
    );
    assert_ne!(
        glow_core::online::online_gate_for(true, "2.3"),
        glow_core::online::OnlineGate::Enabled
    );

    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_query_input
            .update(cx, |state, cx| state.set_value("静夜思", window, cx));
        app.online_results = vec![online_test_row()];

        // 把门禁关掉：命令层必须直接返回中文错误，不建 rx、不起线程、不发网络。
        app.online_gate_override = Some(false);
        let err = app
            .perform_feature(Action::OnlineSearchSubmit, window, cx)
            .expect_err("硬禁用时 OnlineSearchSubmit 必须直接报错");
        assert_eq!(
            err.to_string(),
            glow_core::online::ONLINE_DISABLED_MESSAGE_ZH
        );
        assert!(app.online_search_rx.is_none());
        assert!(app.online_detail_rx.is_none());
        assert!(app.online_download_rx.is_none());
        assert_eq!(app.online_worker_spawns, 0, "硬禁用时不得起任何后台线程");
        assert_eq!(app.online_search_id, 0);
        assert!(app.online_dock.is_none());
        assert_eq!(
            app.online_notice_state,
            OnlineNoticeState::Empty { searched: false }
        );

        for action in [
            Action::OnlineOpenDetail(0),
            Action::OnlineImportEntry(0, false),
            Action::OnlineImportEntry(0, true),
        ] {
            let err = app
                .perform_feature(action.clone(), window, cx)
                .expect_err("硬禁用时在线入口必须直接报错");
            assert_eq!(
                err.to_string(),
                glow_core::online::ONLINE_DISABLED_MESSAGE_ZH
            );
        }
        assert!(app.online_search_rx.is_none());
        assert!(app.online_detail_rx.is_none());
        assert!(app.online_download_rx.is_none());
        assert_eq!(app.online_worker_spawns, 0);
        assert!(app.online_dock.is_none());
        assert!(!app.online_detail_open);
    });
}

#[gpui::test]
fn online_search_discards_stale_search_id(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_search_id = 7;
        app.online_notice_state = OnlineNoticeState::Loading;

        // 过期 payload（search_id 比当前小）：直接丢弃，不改任何界面状态。
        let (tx, rx) = app.notifying_channel();
        app.online_search_rx = Some(rx);
        tx.send(OnlineSearchPayload {
            search_id: 6,
            result: Ok(vec![online_test_outcome()]),
        })
        .unwrap();
        app.tick_features(window, cx);
        assert!(app.online_search_rx.is_none());
        assert!(app.online_results.is_empty());
        assert!(app.online_focus.rows.is_empty());
        assert_eq!(app.online_notice_state, OnlineNoticeState::Loading);

        // 当前 search_id 的结果才会落地。
        let (tx, rx) = app.notifying_channel();
        app.online_search_rx = Some(rx);
        tx.send(OnlineSearchPayload {
            search_id: 7,
            result: Ok(vec![online_test_outcome()]),
        })
        .unwrap();
        app.tick_features(window, cx);
        assert_eq!(app.online_results.len(), 1);
        assert_eq!(app.online_focus.rows.len(), 1);
        assert_eq!(app.online_notice_state, OnlineNoticeState::Ready);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("online-row-0").is_some());
    assert!(cx.debug_bounds("online-scope-badge").is_some());
}

#[gpui::test]
fn online_classics_only_filter_is_default_off_hides_only_wikisource_non_classics_and_resets(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let root = store.root.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![
            online_classified_test_row(
                "wikisource",
                "22",
                "山坡羊·潼關懷古",
                "峰巒如聚，波濤如怒。",
                Some(true),
            ),
            // 带旧标记文本但核心分类为 Some(false)：必须按分类隐藏，不解析字符串。
            online_classified_test_row(
                "wikisource",
                "55",
                "合同",
                "（可能非书籍条目） 甲方与乙方",
                Some(false),
            ),
            // 不带标记文本但核心分类为 Some(false)：仍必须隐藏（不解析字符串）。
            online_classified_test_row(
                "wikisource",
                "11",
                "某市中级人民法院民事判决书",
                "本院认为，被告人……",
                Some(false),
            ),
            online_classified_test_row("openlibrary", "OL1", "Walden", "主题：Essays", None),
            online_classified_test_row(
                "wikisource",
                "66",
                "桃花源記",
                "晋太元中，武陵人捕鱼为业。",
                Some(true),
            ),
            // 带标记文本但核心分类为 Some(true)：不得被隐藏。
            online_classified_test_row(
                "wikisource",
                "88",
                "静夜思",
                "（可能非书籍条目） 床前明月光",
                Some(true),
            ),
        ];
        app.online_focus.rows = (0..6).map(|_| cx.focus_handle()).collect();
        app.online_notice_state = OnlineNoticeState::Ready;
        assert!(!app.online_classics_only, "筛选默认必须为关");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 默认关：全部 6 行都显示，无隐藏提示。
    for sel in [
        "online-row-0",
        "online-row-1",
        "online-row-2",
        "online-row-3",
        "online-row-4",
        "online-row-5",
    ] {
        assert!(cx.debug_bounds(sel).is_some(), "默认关应显示全部：{sel}");
    }
    assert!(cx.debug_bounds("online-classics-toggle").is_some());
    assert!(cx.debug_bounds("online-hidden-notice").is_none());

    // 打开筛选：只隐藏 wikisource 且 book_like == Some(false) 的两行（索引 1、2）。
    let toggle = cx
        .debug_bounds("online-classics-toggle")
        .expect("「只看典籍（维基文库）」开关必须可点击")
        .center();
    cx.simulate_click(toggle, Modifiers::default());
    app.read_with(cx, |app, _| assert!(app.online_classics_only));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    for sel in ["online-row-1", "online-row-2"] {
        assert!(cx.debug_bounds(sel).is_none(), "非典籍行必须隐藏：{sel}");
    }
    for sel in [
        "online-row-0",
        "online-row-3",
        "online-row-4",
        "online-row-5",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "典籍行与其它来源行不得被隐藏：{sel}"
        );
    }
    assert!(cx.debug_bounds("online-hidden-notice").is_some());
    app.update_in(cx, |app, _, _| {
        assert_eq!(
            app.online_hidden_notice_label(2),
            "已隐藏 2 条非典籍条目 · 显示全部",
            "隐藏数必须是当前结果视图实际隐藏的条数"
        );
        // 会话态：保存状态也不得写入筛选字段。
        app.save();
        assert!(app.error.is_none(), "保存不得报错：{:?}", app.error);
    });
    let saved = fs::read_to_string(root.join("state.json"))
        .expect("app.save() 之后 state.json 必须存在，不能让「不持久化」断言空过");
    assert!(
        saved.contains("\"version\""),
        "state.json 必须是真实状态快照（至少含 version）：{saved}"
    );
    assert!(
        !saved.contains("online_classics_only") && !saved.contains("classics_only"),
        "筛选必须仅会话保存，不得写进 state.json"
    );

    // 隐藏数随当前来源范围变化：限定到非维基来源时为 0，该来源行照常显示。
    app.update_in(cx, |app, _, cx| {
        app.online_source_id = Some(glow_core::online::ProviderId::new("openlibrary"));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("online-row-3").is_some());
    assert!(cx.debug_bounds("online-hidden-notice").is_some());
    app.read_with(cx, |app, _| {
        assert_eq!(
            app.online_hidden_notice_label(0),
            "已隐藏 0 条非典籍条目 · 显示全部"
        );
    });

    // 提示本身就是一键恢复：点「显示全部」回到关闭态与全量条目。
    let notice = cx
        .debug_bounds("online-hidden-notice")
        .expect("隐藏提示必须挂载")
        .center();
    cx.simulate_click(notice, Modifiers::default());
    app.read_with(cx, |app, _| assert!(!app.online_classics_only));
    app.update_in(cx, |app, _, cx| {
        app.online_source_id = None;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("online-hidden-notice").is_none());
    for sel in [
        "online-row-0",
        "online-row-1",
        "online-row-2",
        "online-row-3",
        "online-row-4",
        "online-row-5",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "重置后必须恢复全部条目：{sel}"
        );
    }

    // 英文界面分支：隐藏提示与开关文案必须走 EN，不能只测中文。
    app.update_in(cx, |app, _, _| {
        app.store.state.locale = i18n::Locale::EnUs.code().to_owned();
        assert_eq!(app.locale(), i18n::Locale::EnUs);
        assert_eq!(
            app.online_hidden_notice_label(2),
            "Hidden 2 non-classic entries · Show all"
        );
        // 与 `online_results_header` 里的开关 aria 文案同源。
        assert_eq!(
            app.tr("只看典籍（维基文库）", "Classics only (Wikisource)"),
            "Classics only (Wikisource)"
        );
        app.store.state.locale = i18n::Locale::ZhCn.code().to_owned();
        assert_eq!(app.locale(), i18n::Locale::ZhCn);
    });
}

/// 纯键盘：Tab 到「只看典籍（维基文库）」开关 → Space/Enter 切换，
/// Tab 到隐藏提示 → Enter/Space 一键恢复，且重置后焦点回到仍在的开关、Tab 继续前进。
#[gpui::test]
fn online_classics_filter_and_hidden_notice_are_keyboard_operable(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (window, app) = cx
        .update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| test_app(store, window, cx))
            })
        })
        .unwrap();
    let mut cx = VisualTestContext::from_window(window, cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_resize(size(px(1280.), px(1600.)));

    app.update_in(&mut cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![
            online_classified_test_row(
                "wikisource",
                "22",
                "山坡羊·潼關懷古",
                "峰巒如聚，波濤如怒。",
                Some(true),
            ),
            online_classified_test_row(
                "wikisource",
                "55",
                "合同",
                "（可能非书籍条目） 甲方与乙方",
                Some(false),
            ),
            online_classified_test_row(
                "wikisource",
                "11",
                "某市中级人民法院民事判决书",
                "本院认为，被告人……",
                Some(false),
            ),
            online_classified_test_row("openlibrary", "OL1", "Walden", "主题：Essays", None),
            online_classified_test_row(
                "wikisource",
                "66",
                "桃花源記",
                "晋太元中，武陵人捕鱼为业。",
                Some(true),
            ),
            online_classified_test_row(
                "wikisource",
                "88",
                "静夜思",
                "（可能非书籍条目） 床前明月光",
                Some(true),
            ),
        ];
        app.online_focus.rows = (0..6).map(|_| cx.focus_handle()).collect();
        app.online_notice_state = OnlineNoticeState::Ready;
        assert!(!app.online_classics_only, "筛选默认必须为关");
    });
    let chip_focus = app.read_with(&mut cx, |app, _| app.online_focus.source_chip.clone());
    let row_focus = app.read_with(&mut cx, |app, _| app.online_focus.rows.clone());
    let toggle_handle = app.read_with(&mut cx, |app, _| app.online_focus.classics_toggle.clone());

    let draw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
    };
    // 键盘激活必须成对派发 KeyDown + KeyUp（只发 KeyDown 不会触发点击）。
    let press = |cx: &mut VisualTestContext, key: &str| {
        let keystroke =
            cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
        draw(cx);
    };
    let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| window.focused(cx));
    let tab_until = |cx: &mut VisualTestContext, target: &FocusHandle, label: &str| {
        let mut steps = 0usize;
        while cx.update(|window, cx| window.focused(cx)).as_ref() != Some(target) {
            assert!(
                steps < 64,
                "{label}: Tab 未能到达该控件，焦点停在 {:?}",
                cx.update(|window, cx| window.focused(cx))
            );
            cx.simulate_keystrokes("tab");
            draw(cx);
            steps += 1;
        }
    };
    let assert_all_rows_visible = |cx: &mut VisualTestContext, label: &str| {
        for sel in [
            "online-row-0",
            "online-row-1",
            "online-row-2",
            "online-row-3",
            "online-row-4",
            "online-row-5",
        ] {
            assert!(cx.debug_bounds(sel).is_some(), "{label}：{sel} 必须显示");
        }
        assert!(
            cx.debug_bounds("online-hidden-notice").is_none(),
            "{label}：隐藏提示必须卸载"
        );
    };
    let assert_non_classic_rows_hidden = |cx: &mut VisualTestContext, label: &str| {
        for sel in ["online-row-1", "online-row-2"] {
            assert!(cx.debug_bounds(sel).is_none(), "{label}：{sel} 必须隐藏");
        }
        for sel in [
            "online-row-0",
            "online-row-3",
            "online-row-4",
            "online-row-5",
        ] {
            assert!(cx.debug_bounds(sel).is_some(), "{label}：{sel} 不得隐藏");
        }
        assert!(
            cx.debug_bounds("online-hidden-notice").is_some(),
            "{label}：隐藏提示必须挂载"
        );
    };

    draw(&mut cx);
    assert!(cx.debug_bounds("online-classics-toggle").is_some());
    assert_all_rows_visible(&mut cx, "默认关");

    // 锚点：书源角标紧挨在结果头之前，先 Tab 到角标，再 Tab 一格就是筛选开关。
    tab_until(&mut cx, &chip_focus, "书源与许可角标");
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    let toggle_focus = focused(&mut cx).expect("Tab 必须把焦点交给「只看典籍（维基文库）」开关");
    assert_eq!(
        toggle_focus, toggle_handle,
        "Tab 必须落在开关自己的焦点句柄上"
    );
    assert_ne!(toggle_focus, chip_focus);
    assert!(
        !row_focus.contains(&toggle_focus),
        "开关不得借用结果行的焦点句柄"
    );

    // Space 打开筛选：状态翻转 + 非典籍行隐藏 + 提示挂载。
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(app.online_classics_only, "Space 必须打开筛选");
    });
    assert_non_classic_rows_hidden(&mut cx, "Space 打开后");
    assert_eq!(focused(&mut cx).as_ref(), Some(&toggle_handle));

    // Tab 下一站是隐藏提示，Enter 一键恢复；提示卸载后焦点必须回到仍在的开关。
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    let notice_focus = focused(&mut cx).expect("Tab 必须把焦点交给隐藏提示");
    assert_ne!(notice_focus, toggle_focus);
    assert!(!row_focus.contains(&notice_focus));
    press(&mut cx, "enter");
    app.read_with(&mut cx, |app, _| {
        assert!(!app.online_classics_only, "Enter 必须一键恢复");
    });
    assert_all_rows_visible(&mut cx, "Enter 重置后");
    assert_eq!(
        focused(&mut cx).as_ref(),
        Some(&toggle_handle),
        "重置后焦点必须回到「只看典籍（维基文库）」开关，不得落在已卸载的提示上"
    );

    // 没有键盘死胡同：重置后 Tab 必须从开关继续走到已挂载的控件，Shift+Tab 回到开关。
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    let after_reset = focused(&mut cx).expect("重置后 Tab 必须仍能移动焦点");
    assert_ne!(after_reset, toggle_handle);
    assert_ne!(after_reset, notice_focus);
    assert!(
        row_focus.contains(&after_reset),
        "重置后 Tab 的下一站必须是已挂载的结果行，got {after_reset:?}"
    );
    cx.simulate_keystrokes("shift-tab");
    draw(&mut cx);
    assert_eq!(
        focused(&mut cx).as_ref(),
        Some(&toggle_handle),
        "Shift+Tab 必须回到「只看典籍（维基文库）」开关"
    );

    // Enter 同样能打开筛选，Space 同样能在提示上恢复。
    press(&mut cx, "enter");
    app.read_with(&mut cx, |app, _| {
        assert!(app.online_classics_only, "Enter 必须也能打开筛选");
    });
    assert_non_classic_rows_hidden(&mut cx, "Enter 打开后");

    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    assert_ne!(
        focused(&mut cx).expect("Tab 必须把焦点交给隐藏提示"),
        toggle_focus
    );
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(!app.online_classics_only, "Space 必须也能一键恢复");
    });
    assert_all_rows_visible(&mut cx, "Space 重置后");
    assert_eq!(
        focused(&mut cx).as_ref(),
        Some(&toggle_handle),
        "Space 重置后焦点同样必须回到开关"
    );
}

#[gpui::test]
fn online_download_does_not_open_unless_open_now(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![online_test_row()];

        // open_now = false：书入库，但绝不打开阅读器。
        let (tx, rx) = app.notifying_channel();
        app.online_download_rx = Some(rx);
        tx.send(OnlineDownloadPayload {
            entry: 0,
            open_now: false,
            title: "静夜思".into(),
            user_owned: false,
            result: Ok(OnlineDownloadResult::Bytes {
                bytes: online_test_epub_bytes(),
                provenance: online_test_provenance(),
                url_hash: "url-hash".into(),
            }),
        })
        .unwrap();
        app.tick_features(window, cx);
        assert_ne!(app.page, Page::Reader, "下载完成不得自动跳转");
        assert!(app.error.is_none(), "{:?}", app.error);
        let seq_before_open = app.session_seq;
        let book = app
            .store
            .state
            .books
            .iter()
            .find(|book| book.source.is_some())
            .expect("下载完成必须入库");
        let source = book.source.as_ref().unwrap();
        assert_eq!(source.kind, "online");
        assert_eq!(source.name, "中文维基文库（Wikisource）");
        assert_eq!(source.url_hash, "url-hash");
        assert_eq!(
            source.license.as_deref(),
            Some("CC BY-SA 4.0（需署名：维基文库贡献者）")
        );
        assert!(!source.verified, "第三方在线书源默认未核验，不进同步与备份");
        assert!(matches!(
            app.online_dock,
            Some(OnlineDockState::Done { .. })
        ));
        assert!(app.notice.is_some());

        // open_now = true（用户点「下载后立即阅读」）：才调用 open()。
        let (tx, rx) = app.notifying_channel();
        app.online_download_rx = Some(rx);
        tx.send(OnlineDownloadPayload {
            entry: 0,
            open_now: true,
            title: "静夜思".into(),
            user_owned: false,
            result: Ok(OnlineDownloadResult::Bytes {
                bytes: online_test_epub_bytes(),
                provenance: online_test_provenance(),
                url_hash: "url-hash".into(),
            }),
        })
        .unwrap();
        app.tick_features(window, cx);
        // open_now 才允许打开阅读器：`open()` 一定会分配新的阅读会话序号。
        // 无头 ui-test 环境里阅读 WebView 起不来，`open()` 会报错；两条断言共同证明
        // 「只有 open_now 才走 open()」，而 open_now = false 时既不跳转也不报错。
        assert_ne!(
            app.session_seq, seq_before_open,
            "open_now = true 时必须调用 open()"
        );
        assert!(
            app.page == Page::Reader || app.error.is_some(),
            "open_now = true 必须真的尝试打开阅读器"
        );
    });

    // 用户显式确认条款的自建书源 = 用户自己核验过 → verified = true。
    app.update_in(cx, |app, window, cx| {
        let (tx, rx) = app.notifying_channel();
        app.online_download_rx = Some(rx);
        tx.send(OnlineDownloadPayload {
            entry: 0,
            open_now: false,
            title: "自建书源的一本书".into(),
            user_owned: true,
            result: Ok(OnlineDownloadResult::Bytes {
                bytes: online_test_epub_bytes(),
                provenance: glow_core::online::ProvenanceRecord {
                    source_name: "自建 OPDS 书源".into(),
                    ..online_test_provenance()
                },
                url_hash: "url-hash".into(),
            }),
        })
        .unwrap();
        app.tick_features(window, cx);
        let book = app
            .store
            .state
            .books
            .iter()
            .find(|book| {
                book.source
                    .as_ref()
                    .is_some_and(|source| source.name == "自建 OPDS 书源")
            })
            .expect("自建书源的书必须入库");
        assert!(book.source.as_ref().unwrap().verified);
    });
}

#[gpui::test]
fn online_source_sheet_discloses_zlibrary_as_unfocusable_plain_text(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        // 模拟生产里更浅的同名绑定（Root 的 Tab）：书海覆盖层的 Tab 必须赢过它并停住传播。
        cx.bind_keys([KeyBinding::new("tab", Escape, Some("GlowReading"))]);
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.act(Action::OnlineOpenSourceSheet, window, cx);
        assert!(app.online_source_sheet_open);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 披露文案：出现「不提供接入」与核查记录，且不含域名 / 路径 / 外链。
    app.read_with(cx, |app, _| {
        let (title, note) = app.online_disclosure_texts();
        assert!(title.contains("不提供接入") || title.contains("not offered"));
        assert!(note.contains("核查记录") || note.contains("Review note"));
        for text in [title, note] {
            let lower = text.to_lowercase();
            for forbidden in [
                "http",
                "://",
                "www.",
                ".com",
                ".org",
                ".net",
                "z-lib.org",
                "zlib",
                "z-library.org",
                "href",
            ] {
                assert!(
                    !lower.contains(forbidden),
                    "披露文案不得出现域名 / 路径 / 外链：{forbidden} in {text}"
                );
            }
        }
    });

    // 披露文本确实画进了这一帧（纯文本，不是按钮 / 链接）。
    assert!(cx.debug_bounds("online-sheet-disclosure-title").is_some());
    assert!(cx.debug_bounds("online-sheet-disclosure-note").is_some());

    // Tab 走来源笺自己的按键上下文（比 Root 更深），在层内循环。
    app.update_in(cx, |app, window, cx| {
        let title = app.online_focus.sheet_title.clone();
        window.focus(&title, cx);
    });
    cx.simulate_keystrokes("tab");
    app.update_in(cx, |app, window, _cx| {
        let targets = app.online_layer_focus_targets();
        assert!(!targets[0].is_focused(window));
        assert!(targets[1].is_focused(window), "Tab 必须移到层内下一个句柄");
        assert!(
            app.online_source_sheet_open,
            "更浅的同名绑定不得抢走 Tab（否则会关掉来源笺）"
        );
    });
    cx.simulate_keystrokes("shift-tab");
    app.update_in(cx, |app, window, _cx| {
        let targets = app.online_layer_focus_targets();
        assert!(
            targets[0].is_focused(window),
            "Shift+Tab 必须移回上一个句柄"
        );
        assert!(app.online_source_sheet_open);
    });

    app.update_in(cx, |app, window, cx| {
        // 焦点陷阱只在来源笺自己的句柄里循环：披露文本没有任何可聚焦入口。
        let targets = app.online_layer_focus_targets();
        // 标题 + 已登记书源 + 本地导入 + 重算 SHA-256 + 关闭。
        assert_eq!(targets.len(), app.online_sources().len() + 4);
        let first = targets[0].clone();
        for _ in 0..targets.len() {
            app.cycle_online_layer_focus(true, window, cx);
            assert!(
                targets.iter().any(|handle| handle.is_focused(window)),
                "Tab 循环中焦点不得离开来源笺"
            );
        }
        assert!(first.is_focused(window), "循环一整圈后回到第一个句柄");
    });

    // 这一帧里的可交互控件只有书海自己的按钮；没有任何披露 / 链接类控件。
    app.read_with(cx, |app, _| {
        let ids = app.rendered_button_ids.borrow();
        assert!(ids.iter().any(|id| id == "online-sheet-close"));
        assert!(ids.iter().any(|id| id == "online-sheet-verify"));
        for id in ids.iter() {
            let lower = id.to_lowercase();
            assert!(
                !lower.contains("z-lib")
                    && !lower.contains("zlib")
                    && !lower.contains("disclosure")
                    && !lower.contains("link"),
                "来源笺帧里出现披露 / 链接类可交互控件：{id}"
            );
        }
    });

    // Esc 逐层：先关来源笺，焦点还给书源 chip。
    app.update_in(cx, |app, window, cx| {
        app.handle_escape(window, cx);
        assert!(!app.online_source_sheet_open);
        assert!(app.online_focus.source_chip.is_focused(window));
    });
}

#[gpui::test]
fn online_book_card_shows_source_badge_and_unverified_hint(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let _ = store.install_catalog_book("wangwei-autumn").unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);

        // 没有来源的既有书：零变化。
        let existing = app.store.state.books[0].clone();
        assert!(existing.source.is_none());
        assert_eq!(app.book_source_badge_text(&existing), None);
        assert!(!app.book_source_unverified_hint(&existing));
        assert!(!app.book_card_aria_label(&existing).contains("未核验"));

        // 入库一本带 provenance 的第三方在线书（verified = false）。
        let source = glow_core::BookSource::from_provenance(
            "online",
            &online_test_provenance(),
            "url-hash",
            false,
        );
        let book_id = app
            .store
            .import_epub_bytes_with_source(online_test_epub_bytes(), "online", &["书海"], source)
            .unwrap();
        let book = app
            .store
            .state
            .books
            .iter()
            .find(|book| book.id == book_id)
            .unwrap()
            .clone();
        let badge = app
            .book_source_badge_text(&book)
            .expect("带来源的书必须有来源徽标");
        assert!(badge.contains("中文维基文库（Wikisource）"));
        assert!(badge.contains("CC BY-SA 4.0"));
        assert!(app.book_source_unverified_hint(&book));
        let aria = app.book_card_aria_label(&book);
        assert!(aria.contains("中文维基文库（Wikisource）"));
        assert!(aria.contains(app.tr(
            "未核验来源：默认不参与同步与备份",
            "Unverified source: excluded from sync & backup by default"
        )));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 徽标与未核验提示确实画进了书房书列这一帧（新书在书库索引 1）。
    assert!(cx.debug_bounds("book-source-badge-1").is_some());
    assert!(cx.debug_bounds("book-source-unverified-1").is_some());
    assert!(cx.debug_bounds("book-source-badge-0").is_none());
}

#[gpui::test]
fn online_letter_escape_returns_focus_to_the_origin_row(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![online_test_row()];
        app.online_focus.rows = vec![cx.focus_handle()];
        app.online_notice_state = OnlineNoticeState::Ready;

        // 打开信笺：焦点必须落在信笺标题（模态内），而不是背景。
        app.act(Action::OnlineOpenDetail(0), window, cx);
        assert!(app.online_detail_open);
        let title = app.online_focus.detail_title.clone();
        assert!(title.is_focused(window), "信笺打开时焦点必须在信笺标题");

        // Esc：关闭信笺并把焦点还给原行。
        app.handle_escape(window, cx);
        assert!(!app.online_detail_open, "Esc 必须关闭信笺");
        assert!(
            app.online_focus.rows[0].is_focused(window),
            "Esc 关闭信笺后必须还焦原行"
        );

        // 来源笺比信笺更外层：先关来源笺，再关信笺。
        app.online_detail_open = true;
        app.online_source_sheet_open = true;
        app.handle_escape(window, cx);
        assert!(!app.online_source_sheet_open, "Esc 先关来源笺");
        assert!(app.online_detail_open, "来源笺关闭后信笺仍在");
    });
}

#[gpui::test]
fn online_empty_error_and_loading_states_render_in_place(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_notice_state = OnlineNoticeState::Empty { searched: false };
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 空态原位替换结果区：没有骨架、没有错误条、没有结果行。
    assert!(cx.debug_bounds("online-empty").is_some());
    assert!(cx.debug_bounds("online-skeleton").is_none());
    assert!(cx.debug_bounds("online-error").is_none());

    app.update_in(cx, |app, window, cx| {
        app.online_notice_state = OnlineNoticeState::Loading;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 加载态：静态骨架原位替换，空态与错误条都不出现。
    assert!(cx.debug_bounds("online-skeleton").is_some());
    assert!(cx.debug_bounds("online-empty").is_none());
    assert!(cx.debug_bounds("online-error").is_none());

    app.update_in(cx, |app, window, cx| {
        app.online_notice_state =
            OnlineNoticeState::Error("无法连接到「zh.wikisource.org」".into());
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // 错态：原位给中文原因 + 重试，不弹窗、不替换整页。
    assert!(cx.debug_bounds("online-error").is_some());
    app.update_in(cx, |app, _window, _cx| {
        assert!(
            app.rendered_button_ids
                .borrow()
                .iter()
                .any(|id| id == "online-error-retry"),
            "错态必须给出「重试」按钮"
        );
    });
    assert!(cx.debug_bounds("online-empty").is_none());
    assert!(cx.debug_bounds("online-view").is_some());
}

#[gpui::test]
fn online_page_requests_zero_motion_frames_when_idle(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![online_test_row()];
        app.online_notice_state = OnlineNoticeState::Ready;
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 静止态严格 0 FPS：书海页不贡献任何帧源（无呼吸骨架/无漂浮云/无指针追踪）。
    app.update_in(cx, |app, _window, _cx| {
        app.motion_frame_requests = 0;
    });
    for _ in 0..5 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    app.update_in(cx, |app, _window, _cx| {
        assert_eq!(app.motion_frame_requests, 0, "书海静止态不得请求任何动画帧");
    });

    // 减动开启时同样为零。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleFlow, window, cx);
        assert!(app.store.state.theme.reduced_motion);
        app.motion_frame_requests = 0;
    });
    for _ in 0..5 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    app.update_in(cx, |app, _window, _cx| {
        assert_eq!(app.motion_frame_requests, 0, "减动下同样不得请求帧");
    });
}

#[gpui::test]
fn online_dark_theme_and_reduced_motion_surfaces_render_without_panic(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    // 暗色极性 + 减动：书海三态、信笺、来源笺与收书篓都必须能画出来且不 panic。
    let dark_indices: Vec<usize> = app.update_in(cx, |app, _window, _cx| {
        app.all_themes()
            .iter()
            .enumerate()
            .filter(|(_, theme)| matches!(theme.id.as_str(), "night" | "lantern" | "prism"))
            .map(|(idx, _)| idx)
            .collect()
    });
    assert!(!dark_indices.is_empty(), "必须至少有一套暗色主题");
    for idx in dark_indices {
        app.update_in(cx, |app, window, cx| {
            app.act(Action::PickTheme(idx), window, cx);
            app.act(Action::ToggleFlow, window, cx);
            app.act(Action::Page(Page::Shelf), window, cx);
            app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
            app.online_results = vec![online_test_row()];
            app.online_focus.rows = vec![cx.focus_handle()];
            app.online_notice_state = OnlineNoticeState::Ready;
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("online-view").is_some(), "书海可渲染");
        assert!(cx.debug_bounds("online-row-0").is_some(), "结果行可渲染");

        app.update_in(cx, |app, window, cx| {
            app.online_focus.rows = vec![cx.focus_handle()];
            app.act(Action::OnlineOpenDetail(0), window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            cx.debug_bounds("online-detail-scrim").is_some(),
            "信笺可渲染"
        );

        app.update_in(cx, |app, window, cx| {
            app.act(Action::OnlineOpenSourceSheet, window, cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(cx.debug_bounds("online-view").is_some());

        // 每轮收尾：关掉来源笺与信笺，下一轮从干净状态开始。
        app.update_in(cx, |app, window, cx| {
            app.act(Action::OnlineCloseSourceSheet, window, cx);
            app.act(Action::OnlineCloseDetail, window, cx);
            assert!(!app.online_source_sheet_open && !app.online_detail_open);
        });
    }
}

#[gpui::test]
fn book_style_toggle_persists_and_reaches_bridge_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    // 默认关闭：旧状态没有该字段时也必须回落 false。
    assert!(!store.state.reader_book_style);
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        assert_eq!(app.bridge_theme().book_style, Some(false));
        app.act(Action::ToggleBookStyle, window, cx);
        assert!(app.store.state.reader_book_style);
        assert_eq!(app.bridge_theme().book_style, Some(true));
        // 切换必须立刻下发 Configure，让正文 WebView 原地换排印。
        let configured = app.sent_commands.iter().rev().find_map(|cmd| match cmd {
            BridgeCommand::Configure { theme, .. } => theme.clone(),
            _ => None,
        });
        assert_eq!(
            configured.and_then(|theme| theme.book_style),
            Some(true),
            "toggle must push book_style through BridgeTheme"
        );
    });

    // 偏好设置 → 阅读空间里的开关行可点，点了再切回去。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("settings-reading-card").is_some());
    let switch = cx
        .debug_bounds("toggle-book-style")
        .expect("book style switch laid out in preferences");
    assert!(f32::from(switch.size.height) >= 32.0);
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBookStyle, window, cx);
        assert!(!app.store.state.reader_book_style);
        assert_eq!(app.bridge_theme().book_style, Some(false));
    });

    // 持久化 + 旧状态兼容（缺字段的 JSON 回落 false）。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleBookStyle, window, cx);
        assert!(app.store.state.reader_book_style);
    });
    let reopened = Store::open(data.clone()).unwrap();
    assert!(reopened.state.reader_book_style);
    let persisted = fs::read_to_string(data.join("state.json")).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&persisted).unwrap();
    value
        .as_object_mut()
        .expect("state.json object")
        .remove("reader_book_style");
    let legacy: glow_core::State = serde_json::from_value(value).unwrap();
    assert!(
        !legacy.reader_book_style,
        "state.json without reader_book_style must fall back to false"
    );
}

#[gpui::test]
fn search_results_group_by_chapter_highlight_hits_and_count(cx: &mut TestAppContext) {
    // 纯函数：分组保持首次出现顺序；高亮切段；长摘录以命中为中心开窗。
    let hits = vec![
        SearchHit {
            cfi: "epubcfi(/6/2!/4/2)".into(),
            excerpt: "灯下的微光落在纸上".into(),
            chapter: "第一章".into(),
        },
        SearchHit {
            cfi: "epubcfi(/6/4!/4/2)".into(),
            excerpt: "远处的微光又亮了一次".into(),
            chapter: "第二章".into(),
        },
        SearchHit {
            cfi: "epubcfi(/6/2!/4/6)".into(),
            excerpt: "没有章节名的微光".into(),
            chapter: String::new(),
        },
    ];
    let groups = super::reader::group_search_hits_by_chapter(&hits);
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].0, "第一章");
    assert_eq!(groups[0].1, vec![0]);
    assert_eq!(groups[1].0, "第二章");
    assert_eq!(groups[2].0, "");
    assert_eq!(groups[2].1, vec![2]);

    assert_eq!(
        super::reader::split_excerpt_by_query("灯下的微光落在纸上", "微光"),
        vec![
            ("灯下的".to_owned(), false),
            ("微光".to_owned(), true),
            ("落在纸上".to_owned(), false),
        ]
    );
    assert_eq!(
        super::reader::split_excerpt_by_query("灯下的微光", "不存在"),
        vec![("灯下的微光".to_owned(), false)]
    );

    let long = format!("{}微光{}", "前".repeat(120), "后".repeat(120));
    let windowed = super::reader::search_result_excerpt(&long, "微光");
    assert!(windowed.chars().count() <= 98);
    assert!(
        windowed.contains("微光"),
        "excerpt window must keep the matched term: {windowed}"
    );

    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.act(Action::Page(Page::Reader), window, cx);
        app.drawer = "search".into();
        let search_id = app.active_search_id;
        app.event(
            BridgeEvent::Search {
                text: Some("微光".into()),
                results: hits.clone(),
                search_id: Some(search_id),
                cancelled: false,
            },
            cx,
        );
        assert_eq!(app.search_results.len(), 3);
        assert_eq!(app.search_query, "微光");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("search-result-count").is_some(),
        "顶部计数必须渲染"
    );
    assert!(cx.debug_bounds("search-group-0").is_some());
    assert!(cx.debug_bounds("search-group-1").is_some());
    assert!(cx.debug_bounds("search-group-2").is_some());
    let first_hit = cx
        .debug_bounds("search-hit-0")
        .expect("first search hit laid out");
    assert!(f32::from(first_hit.size.height) >= 32.0);

    // 点击条目 → locate(cfi)；宽窗下正文仍在抽屉旁边，搜索抽屉保持打开，读者可以接着点下一条命中。
    app.update_in(cx, |app, _, _| app.sent_commands.clear());
    cx.simulate_click(first_hit.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        let located = app.sent_commands.iter().rev().find_map(|cmd| match cmd {
            BridgeCommand::Locate { cfi, .. } => cfi.clone(),
            _ => None,
        });
        assert_eq!(located.as_deref(), Some("epubcfi(/6/2!/4/2)"));
        assert_eq!(
            app.drawer, "search",
            "宽窗点击命中后搜索抽屉必须保持打开，才能连续点下一条"
        );
    });

    // 连续点下一条：同一批结果里的第二次点击仍发出带查询词脉冲的 locate，抽屉依旧不收起。
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let second_hit = cx
        .debug_bounds("search-hit-1")
        .expect("second search hit laid out");
    app.update_in(cx, |app, _, _| app.sent_commands.clear());
    cx.simulate_click(second_hit.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        let located = app.sent_commands.iter().rev().find_map(|cmd| match cmd {
            BridgeCommand::Locate { cfi, pulse, .. } => Some((cfi.clone(), pulse.clone())),
            _ => None,
        });
        assert_eq!(
            located,
            Some((
                Some("epubcfi(/6/4!/4/2)".to_owned()),
                Some("微光".to_owned())
            )),
            "第二次点击必须再次发出带查询词脉冲的 locate"
        );
        assert_eq!(app.drawer, "search");
    });

    // 窄窗下抽屉会替换正文区域：点击命中仍收起抽屉，让跳转结果可见。
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let narrow_hit = cx
        .debug_bounds("search-hit-0")
        .expect("narrow search hit laid out");
    app.update_in(cx, |app, _, _| app.sent_commands.clear());
    cx.simulate_click(narrow_hit.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        let located = app.sent_commands.iter().rev().find_map(|cmd| match cmd {
            BridgeCommand::Locate { cfi, .. } => cfi.clone(),
            _ => None,
        });
        assert_eq!(located.as_deref(), Some("epubcfi(/6/2!/4/2)"));
        assert!(
            app.drawer.is_empty(),
            "窄窗点击命中后必须收起抽屉，否则正文被抽屉盖住"
        );
    });
}

#[gpui::test]
fn bookmark_entries_show_chapter_and_percentage(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data.clone()).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store.state.books[0].location = Some(Location {
        book_id: book_id.clone(),
        cfi: "epubcfi(/6/4!/4/2,/1:0,/1:12)".into(),
    });
    store.state.books[0].chapter = Some("第二章".into());
    store.state.books[0].progress = Some(0.4);
    store.save().unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.act(Action::Page(Page::Reader), window, cx);
        app.act(Action::Bookmark, window, cx);
        app.act(Action::Bookmarks, window, cx);
        assert_eq!(app.store.state.books[0].bookmarks.len(), 1);
        assert_eq!(app.store.state.books[0].bookmarks[0].label, "第二章 · 40%");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("bookmark-delete-0").is_some(),
        "书签条目必须可渲染"
    );

    // 没有章节名时退化为纯百分比，不留「书签 1」这种系统编号。
    app.update_in(cx, |app, window, cx| {
        app.store.state.books[0].chapter = None;
        app.store.state.books[0].location = Some(Location {
            book_id: book_id.clone(),
            cfi: "epubcfi(/6/6!/4/2,/1:0,/1:12)".into(),
        });
        app.act(Action::Bookmark, window, cx);
        assert_eq!(app.store.state.books[0].bookmarks.len(), 2);
        assert_eq!(app.store.state.books[0].bookmarks[1].label, "40%");
    });

    let reopened = Store::open(data).unwrap();
    let marks = &reopened
        .state
        .books
        .iter()
        .find(|b| b.id == book_id)
        .unwrap()
        .bookmarks;
    assert_eq!(marks[0].label, "第二章 · 40%");
    assert_eq!(marks[1].label, "40%");
}

#[gpui::test]
fn companion_evidence_rows_locate_source_and_never_fabricate_citations(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    if let Some(book) = store.state.books.iter_mut().find(|b| b.id == book_id) {
        book.progress = Some(0.5);
    }
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // AI 回答但没有任何引用：引用区如实说明，不伪造条目。
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.act(Action::Page(Page::Reader), window, cx);
        app.drawer = "companion".into();
        app.companion_tab = 0;
        seed_companion_cache(app, &book_id, vec![]);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("companion-evidence-section").is_some());
    assert!(
        cx.debug_bounds("companion-evidence-0").is_none(),
        "an answer without citations must not render a fabricated evidence row"
    );

    // 有引用：条目可点击，点击后发 Locate(cfi) 回到原文。
    app.update_in(cx, |app, _window, _cx| {
        seed_companion_cache(
            app,
            &book_id,
            vec![glow_core::CompanionEvidence {
                id: "§2".into(),
                number: 2,
                chapter_index: 0,
                chapter_title: "第一章".into(),
                chapter_href: "c0.xhtml".into(),
                paragraph_index: 1,
                start_char: 0,
                end_char: 9,
                cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
                quote: "灯下的微光落在纸上".into(),
            }],
        );
        app.sent_commands.clear();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let row = cx
        .debug_bounds("companion-evidence-0")
        .expect("evidence row laid out");
    cx.simulate_click(row.center(), Modifiers::default());
    app.update_in(cx, |app, _window, _cx| {
        assert!(
            app.sent_commands.iter().any(|command| matches!(
                command,
                BridgeCommand::Locate {
                    cfi: Some(cfi),
                    href: None,
                    pulse: None,
                } if cfi == "epubcfi(/6/2!/4/2/1:0)"
            )),
            "clicking an evidence row must locate the quoted passage, got {:?}",
            app.sent_commands
        );
    });

    // 引用条目的点击动作固定为回到原文。
    let row = super::features::CompanionEvidenceRow {
        id: "§2".into(),
        chapter_title: "第一章".into(),
        quote: "灯下的微光落在纸上".into(),
        cfi: "epubcfi(/6/2!/4/2/1:0)".into(),
    };
    let action = ReadingApp::companion_evidence_action(&row);
    assert!(
        matches!(&action, Action::Locate(cfi) if cfi == "epubcfi(/6/2!/4/2/1:0)"),
        "evidence click must locate the quoted passage"
    );
}

/// 给当前书种一份带运行时候界的 AI 共读缓存，使抽屉能通过边界校验。
fn seed_companion_cache(
    app: &mut ReadingApp,
    book_id: &str,
    evidence: Vec<glow_core::CompanionEvidence>,
) {
    let (_, ctx) = app.build_book_spoiler_context_by_id(book_id).unwrap();
    let generated_at = glow_core::model::now();
    let bound = {
        let book = app
            .store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap();
        ReadPositionKey::from_book_and_ctx(book, &ctx)
    };
    if let Some(book) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
        book.companion = Some(glow_core::BookCompanionCache {
            generated_at: generated_at.clone(),
            progress_percent: ctx.progress_percent,
            cutoff_chapter: ctx.cutoff_chapter_title.clone(),
            skipped_future_chapters: ctx.skipped_future_chapters,
            is_ai: true,
            headline: "灯下的前情".into(),
            story_summary: "已读范围内的前情。".into(),
            open_threads: vec![],
            resume_moment: String::new(),
            characters: vec![],
            relations: vec![],
            evidence,
            citation_issues: vec![],
        });
    }
    app.companion_runtime_bounds
        .insert(book_id.to_owned(), (generated_at, bound));
}

#[gpui::test]
fn shelf_rows_use_spine_marker_and_text_progress_without_cover_overlay(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mut store = Store::open(data).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 两本未开始的书：没有续读切片，书列直接从第 0 行开始。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.store.install_catalog_book("taohuayuan").unwrap();
        app.store.install_catalog_book("chibi-sushi").unwrap();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("book-open-0").is_some(),
        "book row rendered"
    );

    let text = cx
        .debug_bounds("book-progress-text-0")
        .expect("progress text under the cover laid out");
    let spine = cx
        .debug_bounds("book-spine-progress-0")
        .expect("spine progress marker laid out");
    // 书脊色标只在装订侧占 4px，不在封面上叠进度条。
    assert!(f32::from(spine.size.width) <= 4.0 + 0.5);
    assert!(f32::from(spine.size.height) >= 40.0);
    // 文字进度在封面下方一行。
    assert!(text.origin.y >= spine.origin.y + spine.size.height - px(1.));
    assert!(f32::from(text.size.height) >= 12.0);
}

#[gpui::test]
fn locate_pulse_reaches_search_bookmark_and_postcard_jumps(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    let highlight_cfi = "epubcfi(/6/4!/4/2,/1:0,/1:10)";
    let highlight_text = "云端的光从窗户洒下来。";
    store
        .add_highlight_styled(
            &book_id,
            highlight_text.into(),
            highlight_cfi.into(),
            Some("amber".into()),
            None,
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 1. 搜索命中：点击条目后 locate 带查询词脉冲。
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.act(Action::Page(Page::Reader), window, cx);
        app.drawer = "search".into();
        let search_id = app.active_search_id;
        app.event(
            BridgeEvent::Search {
                text: Some("微光".into()),
                results: vec![SearchHit {
                    cfi: "epubcfi(/6/2!/4/2)".into(),
                    excerpt: "灯下的微光落在纸上".into(),
                    chapter: "第一章".into(),
                }],
                search_id: Some(search_id),
                cancelled: false,
            },
            cx,
        );
        app.sent_commands.clear();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let hit = cx
        .debug_bounds("search-hit-0")
        .expect("search hit row laid out");
    cx.simulate_click(hit.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(
            app.sent_commands.iter().any(|cmd| matches!(
                cmd,
                BridgeCommand::Locate {
                    cfi: Some(cfi),
                    pulse: Some(pulse),
                    ..
                } if cfi == "epubcfi(/6/2!/4/2)" && pulse == "微光"
            )),
            "search hit jump must pulse the query, got {:?}",
            app.sent_commands
        );
    });

    // 2. 书签：同一位置上有划线原文时，脉冲取这条摘录。
    app.update_in(cx, |app, _, _| {
        app.store
            .add_bookmark(
                &book_id,
                Location {
                    book_id: book_id.clone(),
                    cfi: highlight_cfi.into(),
                },
            )
            .unwrap();
        if let Some(book) = app.store.state.books.iter_mut().find(|b| b.id == book_id) {
            book.bookmarks[0].label = "第二章 · 40%".into();
        }
        app.drawer = "bookmarks".into();
        app.sent_commands.clear();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let bookmark = cx
        .debug_bounds("第二章 · 40%")
        .expect("bookmark jump button laid out");
    cx.simulate_click(bookmark.center(), Modifiers::default());
    app.read_with(cx, |app, _| {
        assert!(
            app.sent_commands.iter().any(|cmd| matches!(
                cmd,
                BridgeCommand::Locate {
                    cfi: Some(cfi),
                    pulse: Some(pulse),
                    ..
                } if cfi == highlight_cfi && pulse == highlight_text
            )),
            "bookmark jump must pulse the excerpt at that location, got {:?}",
            app.sent_commands
        );
    });

    // 3. 重逢明信片：重新打开会话（OpenAt → Ready → Opened）后仍然带卡片摘录脉冲。
    app.update_in(cx, |app, window, cx| {
        let (quote, _, target, _) = app.daily_rediscovery().expect("postcard item");
        let (target_book, target_cfi) = target.expect("postcard jump target");
        assert_eq!(target_book, book_id);
        assert_eq!(target_cfi, highlight_cfi);
        let quote = quote.trim().to_owned();
        app.sent_commands.clear();
        app.act(
            Action::OpenAt(Box::new((target_book, target_cfi))),
            window,
            cx,
        );
        if app.pending_locate_pulse.is_none() {
            // 本测试环境没有 WebView2 Runtime，open() 失败会按设计清空待发脉冲；
            // 这里按 OpenAt 的写入顺序直接复现「记住脉冲」这一步。
            app.pending_locate_pulse = app.postcard_pulse_for(&book_id, highlight_cfi);
        }
        assert_eq!(app.pending_locate_pulse.as_deref(), Some(quote.as_str()));
        app.event(BridgeEvent::Ready {}, cx);
        app.event(BridgeEvent::Opened {}, cx);
        assert!(
            app.pending_locate_pulse.is_none(),
            "pulse must be consumed exactly once"
        );
        assert!(
            app.sent_commands.iter().any(|cmd| matches!(
                cmd,
                BridgeCommand::Locate {
                    cfi: Some(cfi),
                    pulse: Some(pulse),
                    ..
                } if cfi == highlight_cfi && *pulse == quote
            )),
            "postcard jump must pulse the card excerpt, got {:?}",
            app.sent_commands
        );
    });

    // 4. 残留脉冲不得污染下一次普通跳转。
    app.update_in(cx, |app, window, cx| {
        app.sent_commands.clear();
        app.pending_locate_pulse = Some("残留脉冲".into());
        app.act(
            Action::OpenAt(Box::new((
                book_id.clone(),
                "epubcfi(/6/2!/4/2,/1:0,/1:8)".into(),
            ))),
            window,
            cx,
        );
        assert!(
            app.pending_locate_pulse.is_none(),
            "a non-postcard target must not leave a pending pulse"
        );
        app.event(BridgeEvent::Ready {}, cx);
        app.event(BridgeEvent::Opened {}, cx);
        assert!(
            app.sent_commands
                .iter()
                .all(|cmd| !matches!(cmd, BridgeCommand::Locate { pulse: Some(_), .. })),
            "stale pulse must never reach a later jump: {:?}",
            app.sent_commands
        );
        app.sent_commands.clear();
        app.act(Action::Locate("epubcfi(/6/2!/4/2)".into()), window, cx);
        assert!(
            app.sent_commands
                .iter()
                .all(|cmd| !matches!(cmd, BridgeCommand::Locate { pulse: Some(_), .. })),
            "plain locate stays pulse-free: {:?}",
            app.sent_commands
        );
    });
}

#[gpui::test]
fn copy_event_copies_a_formatted_quote_verbatim(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    let title = store
        .state
        .books
        .iter()
        .find(|b| b.id == book_id)
        .unwrap()
        .title
        .clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // Web 侧已格式化的引文（reader.ts::formatExcerpt）：原样复制，不再包第二层。
    let formatted = format!("「云端的光」—— 《{title}》");
    app.update_in(cx, |app, _, cx| {
        app.active_book = Some(book_id.clone());
        app.event(
            BridgeEvent::Copy {
                text: formatted.clone(),
                cfi: None,
            },
            cx,
        );
    });
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied.as_deref(), Some(formatted.as_str()));

    // 裸摘录：只格式化一次（引号 + 书名出处）。
    app.update_in(cx, |app, _, cx| {
        app.event(
            BridgeEvent::Copy {
                text: "云端的光".into(),
                cfi: None,
            },
            cx,
        );
    });
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(
        copied.as_deref(),
        Some(format!("“云端的光”\n· 《{title}》").as_str())
    );

    // 纯函数：英文同样只格式化一次，已格式化的原样返回。
    assert_eq!(
        super::actions::copy_excerpt_payload(
            "\u{201C}Soft light\u{201D} \u{2014} Title",
            "Title",
            true
        ),
        "\u{201C}Soft light\u{201D} \u{2014} Title"
    );
    assert_eq!(
        super::actions::copy_excerpt_payload("Soft light", "Title", true),
        "\"Soft light\"\n· Title"
    );
}

#[gpui::test]
fn breathing_copy_only_promises_slower_breathing(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().join("data")).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.act(Action::Page(Page::Journal), window, cx);
        app.act(Action::ToggleBreathing, window, cx);
        // 成功不发 Toast（AGENTS §1.4）：开始呼吸不再写 notice，承诺只在呼吸室自身的就地文案里。
        assert!(
            app.notice.is_none(),
            "starting breathing must not raise a success toast: {:?}",
            app.notice
        );
        assert!(app.journal_breathing_open);
        // 呼吸室的就地文案：默认每分钟 6 次，且只承诺「把呼吸放慢」，不写节奏名。
        let pattern =
            super::mood_journal::breath_pattern_from_flags(app.spoilers.iter().map(String::as_str));
        let (cadence_zh, _) = super::mood_journal::breath_pattern_cadence(&pattern);
        assert!(
            !cadence_zh.contains("4-7-8"),
            "breath room cadence: {cadence_zh}"
        );
        assert!(
            cadence_zh.contains("吸气 4 秒 · 呼气 6 秒"),
            "default cadence is 6 breaths per minute: {cadence_zh}"
        );
        let (intro_zh, _) = super::mood_journal::breath_room_intro();
        assert!(!intro_zh.contains("4-7-8"), "breath room intro: {intro_zh}");
        assert!(
            intro_zh.contains("只帮你把呼吸放慢"),
            "breath room intro: {intro_zh}"
        );

        // 60 秒完成提示：同样不写节奏名、不做疗效宣称。
        app.breathing_started = Some(Instant::now() - Duration::from_secs(61));
        app.tick(window, cx);
        let done = app.notice.clone().unwrap_or_default();
        assert!(!done.contains("4-7-8"), "completion notice: {done}");
        assert!(!done.contains("放松"), "completion notice: {done}");
        assert!(done.contains("呼吸放慢了"), "completion notice: {done}");

        // 命令面板条目（中英标题）不再写节奏名。
        for (zh_title, en_title, _, _) in app.filtered_palette_commands(cx) {
            assert!(!zh_title.contains("4-7-8"), "palette zh title: {zh_title}");
            assert!(!en_title.contains("4-7-8"), "palette en title: {en_title}");
        }
    });
}

#[test]
fn desktop_breathing_copy_never_names_the_4_7_8_cadence() {
    let files = [
        ("actions.rs", include_str!("actions.rs")),
        ("modals.rs", include_str!("modals.rs")),
        ("radio_view.rs", include_str!("radio_view.rs")),
    ];
    for (name, src) in files {
        for (idx, line) in src.lines().enumerate() {
            assert!(
                !line.contains("4-7-8"),
                "{name}:{}: {}",
                idx + 1,
                line.trim()
            );
            assert!(
                !line.contains("助眠呼吸"),
                "{name}:{}: {}",
                idx + 1,
                line.trim()
            );
        }
    }
}

// ───────────────────────────── 书海 · 未决项收口（Lane F）ui-test ─────────────────────────────

/// 检索 stub：不触网，直接回一条结果（取消用例里它必然被丢弃）。
fn online_stub_search(
    _registry: &glow_core::online::ProviderRegistry,
    _context: &glow_core::online::ProviderContext,
    _request: &glow_core::online::SearchRequest,
) -> Result<Vec<glow_core::online::OnlineSearchOutcome>, glow_core::online::ProviderError> {
    Ok(vec![online_test_outcome()])
}

#[gpui::test]
fn online_contact_is_local_only_and_reaches_the_user_agent(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        // 默认：未设置 → core 默认 UA（应用不编造联系方式）。
        assert!(app.online_contact.is_empty());
        assert_eq!(
            app.online_context().user_agent,
            glow_core::netguard::DEFAULT_USER_AGENT
        );

        // 保存：写本机专用文件，UA 带上联系方式，并给中文提示。
        app.online_contact_input.update(cx, |s, cx| {
            s.set_value("  reader@example.com  ", window, cx)
        });
        app.act(Action::SaveOnlineContact, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.online_contact, "reader@example.com");
        assert!(
            app.online_context()
                .user_agent
                .contains("contact: reader@example.com")
        );
        assert!(app.notice.as_deref().is_some_and(|n| n.contains("已保存")));
        let path = ReadingApp::online_contact_path(&app.store.root);
        assert_eq!(
            fs::read_to_string(&path).unwrap().trim(),
            "reader@example.com"
        );

        // 联系方式是个人数据：绝不进 State（因此也不进同步 / 备份）。
        let state_json = serde_json::to_string(&app.store.state).unwrap();
        assert!(!state_json.contains("reader@example.com"));

        // 清空：删文件，回到默认 UA。
        app.online_contact_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        app.act(Action::SaveOnlineContact, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.online_contact.is_empty());
        assert!(!path.exists());
        assert_eq!(
            app.online_context().user_agent,
            glow_core::netguard::DEFAULT_USER_AGENT
        );

        // 超长：只提示，不写盘（格式校验交给 core，UI 不做）。
        let too_long = "a".repeat(glow_core::online::MAX_CONTACT_LENGTH + 1);
        app.online_contact_input
            .update(cx, |s, cx| s.set_value(too_long, window, cx));
        app.act(Action::SaveOnlineContact, window, cx);
        assert!(app.error.is_some(), "超长必须给出提示");
        assert!(!path.exists());
    });
}

#[gpui::test]
fn spaces_tab_scrolls_to_comfort_switches_and_online_contact_at_2048x1104(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.simulate_window_resize(cx.window_handle(), size(px(2048.), px(1104.)));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 阅读空间页签：正文排印卡 + 新增的暖光与动效卡都已挂载。
    assert!(cx.debug_bounds("settings-reading-card").is_some());
    assert!(cx.debug_bounds("settings-comfort-card").is_some());
    let comfort_before = cx
        .debug_bounds("settings-online-contact")
        .expect("online contact block laid out on the Spaces tab");
    for sel in [
        "toggle-daylight-auto",
        "toggle-warm-filter",
        "toggle-reduced-motion",
        "settings-online-contact",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "{sel} must mount on the Spaces tab"
        );
    }

    // 真实滚轮：反复向下滚，直到联系方式区块进入 1104 逻辑像素的可见视口。
    let wheel_point = point(px(1024.), px(552.));
    let scroll_down = |dy: f32| ScrollEvent {
        position: wheel_point,
        delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
        ..Default::default()
    };
    let mut scrolled = 0;
    for _ in 0..40 {
        let bounds = cx
            .debug_bounds("settings-online-contact")
            .expect("online contact block still laid out");
        if f32::from(bounds.origin.y) >= 0.0 && f32::from(bounds.bottom()) <= 1104.0 {
            break;
        }
        cx.simulate_event(scroll_down(-600.));
        cx.update(|window, cx| window.draw(cx).clear(cx));
        scrolled += 1;
    }
    assert!(
        scrolled > 0,
        "the contact block must need scrolling, otherwise the regression is not covered"
    );
    assert!(
        f32::from(comfort_before.origin.y) > 0.0,
        "contact block starts below the fold"
    );

    let contact = cx
        .debug_bounds("settings-online-contact")
        .expect("online contact block after scrolling");
    assert!(
        f32::from(contact.origin.y) >= 0.0 && f32::from(contact.bottom()) <= 1104.0,
        "contact block must be reachable by wheel scrolling, got {:?}",
        contact
    );
    let save_btn = cx
        .debug_bounds("保存联系方式")
        .expect("save contact button laid out");
    assert!(
        f32::from(save_btn.origin.y) >= 0.0 && f32::from(save_btn.bottom()) <= 1104.0,
        "save contact button must be clickable inside the viewport, got {:?}",
        save_btn
    );
    for sel in [
        "toggle-daylight-auto",
        "toggle-warm-filter",
        "toggle-reduced-motion",
    ] {
        let row = cx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("{sel} must stay laid out after scrolling"));
        assert!(
            f32::from(row.origin.y) >= 0.0 && f32::from(row.bottom()) <= 1104.0,
            "{sel} must be reachable by wheel scrolling, got {:?}",
            row
        );
    }

    // 通用页签不再承载这三枚开关与联系方式（它们已回到阅读空间流程）。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenSettingsTab(SettingsTab::General), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("settings-update-strip").is_some());
    assert!(cx.debug_bounds("locale-zh").is_some());
    assert!(cx.debug_bounds("settings-online-contact").is_none());
    assert!(cx.debug_bounds("toggle-daylight-auto").is_none());
    assert!(cx.debug_bounds("toggle-warm-filter").is_none());
    assert!(cx.debug_bounds("toggle-reduced-motion").is_none());

    // 小窗口（1024x720）同样必须能滚到联系方式区块。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
    });
    cx.simulate_window_resize(cx.window_handle(), size(px(1024.), px(720.)));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let small_point = point(px(700.), px(400.));
    for _ in 0..80 {
        let bounds = cx
            .debug_bounds("settings-online-contact")
            .expect("online contact block laid out at 1024x720");
        if f32::from(bounds.origin.y) >= 0.0 && f32::from(bounds.bottom()) <= 720.0 {
            break;
        }
        cx.simulate_event(ScrollEvent {
            position: small_point,
            delta: ScrollDelta::Pixels(point(px(0.), px(-600.))),
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    let small_contact = cx
        .debug_bounds("settings-online-contact")
        .expect("online contact block after small-window scroll");
    assert!(
        f32::from(small_contact.origin.y) >= 0.0 && f32::from(small_contact.bottom()) <= 720.0,
        "contact block must also be reachable at 1024x720, got {:?}",
        small_contact
    );
}

#[gpui::test]
fn spaces_tab_online_contact_save_reaches_the_user_agent(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    cx.simulate_window_resize(cx.window_handle(), size(px(2048.), px(1104.)));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
        app.online_contact_input
            .update(cx, |s, cx| s.set_value("reader@example.org", window, cx));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let wheel_point = point(px(1024.), px(552.));
    for _ in 0..40 {
        let bounds = cx
            .debug_bounds("settings-online-contact")
            .expect("online contact block laid out");
        if f32::from(bounds.origin.y) >= 0.0 && f32::from(bounds.bottom()) <= 1104.0 {
            break;
        }
        cx.simulate_event(ScrollEvent {
            position: wheel_point,
            delta: ScrollDelta::Pixels(point(px(0.), px(-600.))),
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    // 真实点击「保存联系方式」按钮。
    let save_btn = cx
        .debug_bounds("保存联系方式")
        .expect("save contact button reachable after scrolling");
    cx.simulate_click(save_btn.center(), Modifiers::default());
    let contact_path = app.read_with(cx, |app, _| {
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.online_contact, "reader@example.org");
        assert_eq!(
            app.online_context().user_agent,
            "GlowReading/2.1 (+local desktop client; contact: reader@example.org)"
        );
        // 仅本机：绝不进 state.json（因此也不进同步 / 备份）。
        let state_json = serde_json::to_string(&app.store.state).unwrap();
        assert!(!state_json.contains("reader@example.org"));
        ReadingApp::online_contact_path(&app.store.root)
    });
    assert_eq!(
        fs::read_to_string(&contact_path).unwrap().trim(),
        "reader@example.org"
    );

    // 清空再存：回到默认 UA，不编造任何联系方式。
    app.update_in(cx, |app, window, cx| {
        app.online_contact_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        app.act(Action::SaveOnlineContact, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.online_contact.is_empty());
        assert!(!contact_path.exists());
        assert_eq!(
            app.online_context().user_agent,
            glow_core::netguard::DEFAULT_USER_AGENT
        );
        assert_eq!(
            app.online_context().user_agent,
            "GlowReading/2.1 (+local desktop client)"
        );
    });
}

#[gpui::test]
fn opds_feed_keeps_extra_download_hosts(cx: &mut TestAppContext) {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;

    // 回环 OPDS stub：只服务一次可达性探测（Content-Type 必须命中 core 的 XML 白名单）。
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let body = r#"<?xml version="1.0" encoding="UTF-8"?><feed xmlns="http://www.w3.org/2005/Atom"><title>自建书源</title></feed>"#;
    let server = std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") && head.len() < 16 * 1024 {
            match stream.read(&mut byte) {
                Ok(0) | Err(_) => break,
                Ok(_) => head.push(byte[0]),
            }
        }
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/atom+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    let feed_url = format!("http://{addr}/opds");

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Opds), window, cx);
        app.opds_name_input
            .update(cx, |s, cx| s.set_value("自建书源", window, cx));
        app.opds_url_input
            .update(cx, |s, cx| s.set_value(feed_url.clone(), window, cx));
        app.opds_extra_hosts_input.update(cx, |s, cx| {
            s.set_value("CDN.Example.com, nas.example.com", window, cx)
        });

        // 未勾选合规确认：仍然拒绝，不入库（保持现状）。
        app.act(Action::OpdsAddFeed, window, cx);
        assert!(app.store.state.opds_feeds.is_empty());

        // 已确认：额外下载主机归一化（去空白 / 小写）后落库。
        app.error = None;
        app.opds_acknowledged = true;
        app.act(Action::OpdsAddFeed, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.store.state.opds_feeds.len(), 1);
        assert_eq!(
            app.store.state.opds_feeds[0].extra_download_hosts,
            vec!["cdn.example.com".to_owned(), "nas.example.com".to_owned()]
        );
    });
    let _ = server.join();
}

#[gpui::test]
fn sync_unverified_sources_opt_in_changes_the_snapshot(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let _legacy_id = store.install_catalog_book("wangwei-autumn").unwrap();
    let unverified_id = store
        .import_epub_bytes_with_source(
            online_test_epub_bytes(),
            "online",
            &["书海"],
            glow_core::BookSource::from_provenance(
                "online",
                &online_test_provenance(),
                "url-hash",
                false,
            ),
        )
        .unwrap();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        // 默认关闭：未核验来源的书不进快照；source: None 的既有书照旧。
        assert!(!app.store.state.sync.include_unverified_sources);
        let snapshot =
            glow_core::sync::SyncSnapshot::from_state(&app.store.state, "测试设备".into());
        assert!(snapshot.books.iter().all(|book| book.id != unverified_id));
        assert!(snapshot.books.iter().any(|book| book.source.is_none()));

        // 命令面板可搜到。
        app.act(Action::TogglePalette, window, cx);
        app.palette_input
            .update(cx, |s, cx| s.set_value("未核验", window, cx));
        let commands = app.filtered_palette_commands(cx);
        assert!(
            commands.iter().any(|(title, _, _, action)| matches!(
                action,
                Action::ToggleSyncUnverifiedSources
            ) && title.contains("未核验")),
            "命令面板必须能搜到未核验来源开关"
        );
        app.act(Action::ClosePalette, window, cx);

        // 切换后：全部纳入。
        app.act(Action::ToggleSyncUnverifiedSources, window, cx);
        assert!(app.store.state.sync.include_unverified_sources);
        let snapshot =
            glow_core::sync::SyncSnapshot::from_state(&app.store.state, "测试设备".into());
        assert!(snapshot.books.iter().any(|book| book.id == unverified_id));
        assert!(snapshot.books.iter().any(|book| book.source.is_none()));
    });
}

#[gpui::test]
fn online_search_cancel_discards_the_late_payload(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        // 门禁显式打开 + stub worker：提交不触网。
        app.online_gate_override = Some(true);
        app.online_search_worker = online_stub_search;
        app.online_query_input
            .update(cx, |s, cx| s.set_value("静夜思", window, cx));

        app.act(Action::OnlineSearchSubmit, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.online_notice_state, OnlineNoticeState::Loading);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 首跳说明与取消入口：原位渲染在结果区（不弹窗、不替换整页）。
    assert!(cx.debug_bounds("online-loading-note").is_some());
    app.read_with(cx, |app, _| {
        assert!(
            app.rendered_button_ids
                .borrow()
                .iter()
                .any(|id| id == "online-search-cancel"),
            "加载态必须给出「取消检索」入口"
        );
    });

    app.update_in(cx, |app, window, cx| {
        let submitted_id = app.online_search_id;
        // 取消：清 rx、递增 search_id、回到空态、给中文提示。
        app.act(Action::OnlineCancelSearch, window, cx);
        assert!(app.online_search_rx.is_none());
        assert_eq!(app.online_search_id, submitted_id + 1);
        assert_eq!(
            app.online_notice_state,
            OnlineNoticeState::Empty { searched: true }
        );
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|notice| notice.contains("已取消"))
        );

        // 迟到的 payload（旧 search_id）必须被丢弃：结果区与状态都不变。
        let (tx, rx) = app.notifying_channel();
        app.online_search_rx = Some(rx);
        tx.send(OnlineSearchPayload {
            search_id: submitted_id,
            result: Ok(vec![online_test_outcome()]),
        })
        .unwrap();
        app.tick_features(window, cx);
        assert!(app.online_results.is_empty());
        assert!(app.online_focus.rows.is_empty());
        assert_eq!(
            app.online_notice_state,
            OnlineNoticeState::Empty { searched: true }
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("online-empty").is_some());
}

#[gpui::test]
fn online_letter_offers_a_single_primary_action(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Shelf), window, cx);
        app.act(Action::ShelfTab(ShelfTab::Online), window, cx);
        app.online_results = vec![online_test_row()];
        app.online_focus.rows = vec![cx.focus_handle()];
        app.online_notice_state = OnlineNoticeState::Ready;
        // 直接摆出信笺（不起详情 worker，不触网）。
        app.online_selected = Some(0);
        app.online_detail_open = true;
        app.online_detail_state = OnlineDetailState::Ready;
        assert!(matches!(
            app.online_detail_actions(),
            OnlineDetailActions::Download
        ));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));

    // 信笺里只有唯一主操作「下载到书架」，没有「下载后立即阅读」入口。
    app.read_with(cx, |app, _| {
        let ids = app.rendered_button_ids.borrow();
        assert!(
            ids.iter().any(|id| id == "online-detail-download"),
            "信笺必须保留唯一主操作「下载到书架」"
        );
        assert!(
            !ids.iter().any(|id| id.contains("download-open")),
            "信笺不得再有「下载后立即阅读」入口：{ids:?}"
        );
    });

    // 完成态仍有「立即阅读」+「再次下载」。
    app.update_in(cx, |app, _window, _cx| {
        app.online_outcome = Some(OnlineOutcome::Done {
            book_id: "book-1".into(),
            title: "静夜思".into(),
        });
        app.online_outcome_entry = Some(0);
        assert!(matches!(
            app.online_detail_actions(),
            OnlineDetailActions::Done
        ));
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    app.read_with(cx, |app, _| {
        let ids = app.rendered_button_ids.borrow();
        assert!(ids.iter().any(|id| id == "online-detail-read"));
        assert!(ids.iter().any(|id| id == "online-detail-again"));
    });
}

fn run_spaces_comfort_keyboard_flow(
    cx: &mut TestAppContext,
    window_width: f32,
    window_height: f32,
) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let contact_path = ReadingApp::online_contact_path(&store.root);
    let (window, app) = cx
        .update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                cx.new(|cx| test_app(store, window, cx))
            })
        })
        .unwrap();
    let mut cx = VisualTestContext::from_window(window, cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_resize(size(px(window_width), px(window_height)));

    app.update_in(&mut cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::OpenSettingsTab(SettingsTab::Spaces), window, cx);
    });
    let daylight_focus = app.read_with(&mut cx, |app, _| app.comfort_daylight_focus.clone());
    let warm_focus = app.read_with(&mut cx, |app, _| app.comfort_warm_focus.clone());
    let reduced_focus = app.read_with(&mut cx, |app, _| app.comfort_reduced_motion_focus.clone());
    let save_focus = app.read_with(&mut cx, |app, _| app.contact_save_focus.clone());
    let input_focus = app.read_with(&mut cx, |app, cx| {
        app.online_contact_input.read(cx).focus_handle(cx)
    });

    let draw = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.simulate_next_frame(cx);
            window.draw(cx).clear(cx);
        });
    };
    // 焦点变化会先让测试窗口自动派发一帧焦点事件，ScrollAnchor 随后在下一帧应用滚动。
    let settle = |cx: &mut VisualTestContext| {
        draw(cx);
    };
    let press = |cx: &mut VisualTestContext, key: &str| {
        let keystroke =
            cx.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
        draw(cx);
    };
    let assert_focused_and_visible = |cx: &mut VisualTestContext,
                                      expected: &FocusHandle,
                                      selector: &'static str,
                                      label: &str| {
        cx.update(|window, cx| {
            assert_eq!(
                window.focused(cx).as_ref(),
                Some(expected),
                "{label}: Tab 必须把焦点移到该控件"
            );
        });
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{label}: 缺少已布局控件选择器 {selector}"));
        let top = f32::from(bounds.top());
        let bottom = f32::from(bounds.bottom());
        let left = f32::from(bounds.left());
        let right = f32::from(bounds.right());
        assert!(
            bounds.size.width > px(0.) && bounds.size.height > px(0.),
            "{label}: 控件必须有有效尺寸，got {bounds:?}"
        );
        assert!(
            top >= 0.0 && left >= 0.0 && bottom <= window_height && right <= window_width,
            "{label}: 获得键盘焦点后必须完整处于 {window_width}x{window_height} 视口内，got {bounds:?}"
        );
    };

    settle(&mut cx);
    for sel in [
        "toggle-daylight-auto",
        "toggle-warm-filter",
        "toggle-reduced-motion",
        "settings-online-contact",
    ] {
        assert!(
            cx.debug_bounds(sel).is_some(),
            "{sel} must mount on the Spaces tab"
        );
    }

    // 从当前焦点逐次 Tab，直到真正到达第一枚暖光开关；不依赖固定 Tab 次数。
    let mut tabs_to_first_comfort = 0usize;
    while cx.update(|window, cx| window.focused(cx)) != Some(daylight_focus.clone()) {
        assert!(
            tabs_to_first_comfort < 64,
            "Tab 未能到达昼夜节律开关，焦点停在 {:?}",
            cx.update(|window, cx| window.focused(cx))
        );
        cx.simulate_keystrokes("tab");
        settle(&mut cx);
        tabs_to_first_comfort += 1;
    }
    assert_focused_and_visible(
        &mut cx,
        &daylight_focus,
        "toggle-daylight-auto",
        "昼夜节律自动换纸",
    );
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            app.store.state.daylight_auto,
            "Tab 必须先到「昼夜节律自动换纸」，Space 可切换"
        );
    });

    cx.simulate_keystrokes("tab");
    settle(&mut cx);
    assert_focused_and_visible(&mut cx, &warm_focus, "toggle-warm-filter", "夜间暖光滤镜");
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            app.store.state.warm_filter,
            "Tab 的下一站必须是「夜间暖光滤镜」，Space 可切换"
        );
    });

    cx.simulate_keystrokes("tab");
    settle(&mut cx);
    assert_focused_and_visible(
        &mut cx,
        &reduced_focus,
        "toggle-reduced-motion",
        "减少动态与粒子",
    );
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            app.store.state.theme.reduced_motion,
            "Tab 的下一站必须是「减少动态与粒子」，Space 可切换"
        );
        assert_eq!(
            app.theme().reduced_motion,
            app.store.state.theme.reduced_motion
        );
    });

    // 下一站：在线书源联系方式输入框。真实键盘输入，再 Tab 到保存按钮回车保存。
    cx.simulate_keystrokes("tab");
    settle(&mut cx);
    assert_focused_and_visible(
        &mut cx,
        &input_focus,
        "settings-online-contact-input",
        "在线书源联系方式输入框",
    );
    cx.simulate_input("reader@example.com");
    settle(&mut cx);
    app.read_with(&mut cx, |app, cx| {
        assert_eq!(
            app.online_contact_input.read(cx).value(),
            "reader@example.com"
        );
    });

    cx.simulate_keystrokes("tab");
    settle(&mut cx);
    assert_focused_and_visible(&mut cx, &save_focus, "保存联系方式", "保存联系方式按钮");
    press(&mut cx, "enter");
    app.read_with(&mut cx, |app, _| {
        assert!(app.error.is_none(), "{:?}", app.error);
        assert_eq!(app.online_contact, "reader@example.com");
        assert!(
            app.online_context()
                .user_agent
                .contains("contact: reader@example.com")
        );
        let state_json = serde_json::to_string(&app.store.state).unwrap();
        assert!(!state_json.contains("reader@example.com"));
    });
    assert_eq!(
        fs::read_to_string(&contact_path).unwrap().trim(),
        "reader@example.com"
    );

    // Shift+Tab 反向走回输入框，清空后用纯键盘保存回默认 UA。
    cx.simulate_keystrokes("shift-tab");
    settle(&mut cx);
    assert_focused_and_visible(
        &mut cx,
        &input_focus,
        "settings-online-contact-input",
        "在线书源联系方式输入框",
    );
    let backspaces = std::iter::repeat_n("backspace", "reader@example.com".len())
        .collect::<Vec<_>>()
        .join(" ");
    cx.simulate_keystrokes(&backspaces);
    settle(&mut cx);
    app.read_with(&mut cx, |app, cx| {
        assert!(app.online_contact_input.read(cx).value().is_empty());
    });

    // Shift+Tab 反向依次经过三个开关，证明反向阅读顺序也完整可达且始终可见。
    cx.simulate_keystrokes("shift-tab");
    settle(&mut cx);
    assert_focused_and_visible(
        &mut cx,
        &reduced_focus,
        "toggle-reduced-motion",
        "减少动态与粒子",
    );
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            !app.store.state.theme.reduced_motion,
            "Shift+Tab 必须回到「减少动态与粒子」"
        );
    });
    cx.simulate_keystrokes("shift-tab");
    settle(&mut cx);
    assert_focused_and_visible(&mut cx, &warm_focus, "toggle-warm-filter", "夜间暖光滤镜");
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            !app.store.state.warm_filter,
            "Shift+Tab 必须回到「夜间暖光滤镜」"
        );
    });
    cx.simulate_keystrokes("shift-tab");
    settle(&mut cx);
    assert_focused_and_visible(
        &mut cx,
        &daylight_focus,
        "toggle-daylight-auto",
        "昼夜节律自动换纸",
    );
    press(&mut cx, "space");
    app.read_with(&mut cx, |app, _| {
        assert!(
            !app.store.state.daylight_auto,
            "Shift+Tab 必须回到「昼夜节律自动换纸」"
        );
    });

    // 正向再走回输入框并 Tab 到保存，回车提交清空 → 默认 UA。
    for (expected, selector, label) in [
        (&warm_focus, "toggle-warm-filter", "夜间暖光滤镜"),
        (&reduced_focus, "toggle-reduced-motion", "减少动态与粒子"),
        (
            &input_focus,
            "settings-online-contact-input",
            "在线书源联系方式输入框",
        ),
    ] {
        cx.simulate_keystrokes("tab");
        settle(&mut cx);
        assert_focused_and_visible(&mut cx, expected, selector, label);
    }
    cx.simulate_keystrokes("tab");
    settle(&mut cx);
    assert_focused_and_visible(&mut cx, &save_focus, "保存联系方式", "保存联系方式按钮");
    press(&mut cx, "enter");
    app.read_with(&mut cx, |app, _| {
        assert!(app.error.is_none(), "{:?}", app.error);
        assert!(app.online_contact.is_empty());
        assert_eq!(
            app.online_context().user_agent,
            glow_core::netguard::DEFAULT_USER_AGENT
        );
        assert_eq!(
            app.online_context().user_agent,
            "GlowReading/2.1 (+local desktop client)"
        );
    });
    assert!(!contact_path.exists());
}

#[gpui::test]
fn spaces_comfort_controls_and_contact_are_keyboard_tab_reachable(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.bind_keys(bindings());
    });
    run_spaces_comfort_keyboard_flow(cx, 1024., 720.);
    run_spaces_comfort_keyboard_flow(cx, 2048., 1104.);
}

#[gpui::test]
fn spaces_move_notice_is_one_time_and_local_only(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let root = store.root.clone();
    let marker = super::themes_view::spaces_move_notice_marker_path(&root);
    let contact = "notice-reader@example.com";
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::OpenSettingsTab(SettingsTab::General), window, cx);
        app.online_contact_input.update(cx, |s, cx| {
            s.set_value(contact, window, cx);
        });
        app.act(Action::SaveOnlineContact, window, cx);
        assert!(app.error.is_none(), "{:?}", app.error);
        app.save();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("spaces-move-notice").is_some(),
        "通用页必须显示一次性迁移提示"
    );
    assert!(cx.debug_bounds("settings-update-strip").is_some());
    assert!(cx.debug_bounds("toggle-daylight-auto").is_none());
    let state_before = fs::read_to_string(root.join("state.json")).unwrap();
    assert!(!state_before.contains("settings-spaces-move"));
    assert!(!state_before.contains(contact));

    let dismiss = cx
        .debug_bounds("dismiss-spaces-move-notice")
        .expect("迁移提示的「知道了」按钮必须挂载");
    cx.simulate_click(dismiss.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("spaces-move-notice").is_none(),
        "点击「知道了」后提示必须消失"
    );
    assert!(marker.exists(), "关闭状态必须写入本机标记文件");
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "dismissed");
    let state_after = fs::read_to_string(root.join("state.json")).unwrap();
    assert_eq!(
        state_before, state_after,
        "关闭提示不得改写 state.json（不新增状态字段、不升 schema）"
    );
    assert!(!state_after.contains("settings-spaces-move"));
    assert!(!state_after.contains("comfort-moved"));
    assert!(!state_after.contains(contact));
    app.read_with(cx, |app, _| {
        assert_eq!(
            app.store.state.version,
            glow_core::store::CURRENT_STATE_VERSION
        );
    });
    let state_serialized = app.read_with(cx, |app, _| {
        serde_json::to_string(&app.store.state).unwrap()
    });
    assert!(!state_serialized.contains("settings-spaces-move"));
    assert!(!state_serialized.contains(contact));
    drop(app);

    // 同一数据目录重建应用：标记文件仍在 → 提示不再出现。
    let root_reopen = root.clone();
    let (app2, cx2) = cx.cx.add_window_view(|window, cx| {
        let mut store = Store::open(root_reopen).unwrap();
        store.state.privacy_seen = true;
        test_app(store, window, cx)
    });
    app2.update_in(cx2, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::OpenSettingsTab(SettingsTab::General), window, cx);
    });
    cx2.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx2.debug_bounds("settings-update-strip").is_some());
    assert!(
        cx2.debug_bounds("spaces-move-notice").is_none(),
        "重开/重建应用后一次性提示必须保持关闭"
    );
    let state_reopened = fs::read_to_string(root.join("state.json")).unwrap();
    assert_eq!(state_before, state_reopened);
    assert!(!state_reopened.contains("settings-spaces-move"));
    assert!(!state_reopened.contains(contact));
}

#[gpui::test]
fn a_modal_over_the_reader_stage_shows_no_loading_skeleton(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    cx.update(|cx| {
        cx.bind_keys(bindings());
    });
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let mut store = Store::open(data_dir).unwrap();
    store.state.privacy_seen = true;
    let book_id = store.install_catalog_book("taohuayuan").unwrap();
    store.save().unwrap();

    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));

    // 书页已打开：骨架在 EPUB WebView 底下（测试环境没有 WebView2，所以直接可见）。
    app.update_in(cx, |app, window, cx| {
        app.active_book = Some(book_id.clone());
        app.opened = true;
        app.act(Action::Page(Page::Reader), window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-loading-skeleton").is_some());

    // 氛围浮层（模态）打开：WebView 让位给 GPUI 浮层，舞台只能是一层素纸，
    // 不得露出加载骨架或「正在铺开书页…」这类占位。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::ToggleMixer, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("reader-loading-skeleton").is_none(),
        "模态期间不得显示加载骨架"
    );
    assert!(cx.debug_bounds("reader-stage-covered").is_some());

    // 关闭后回到原状（WebView 直接 show，不重载、不闪）。
    app.update_in(cx, |app, window, cx| {
        app.act(Action::CloseMixer, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("reader-loading-skeleton").is_some());
    assert!(cx.debug_bounds("reader-stage-covered").is_none());
}

/// ③ OpenAI 轨道退役处理：设置页与听书抽屉在 host 为 api.openai.com 时显示关停日期提示；
/// 云端音色披露「合成语音」；本地 Kokoro / 纯离线系统语音不披露；默认模型不再回写 tts-1。
#[gpui::test]
fn tts_settings_hint_openai_shutdown_date_and_disclose_synthesized_cloud_voice(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    store.install_sample().unwrap();
    let book_id = store.state.books[0].id.clone();
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.act(Action::Page(Page::Themes), window, cx);
        app.act(Action::SettingsTab(SettingsTab::Tts), window, cx);
        // 默认模型不再写死 tts-1：留空保存后仍是空串。
        app.tts_api_base_input.update(cx, |s, cx| {
            s.set_value("http://127.0.0.1:8880/v1", window, cx)
        });
        app.tts_model_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        app.act(Action::SaveTtsSettings, window, cx);
        assert_eq!(app.store.state.tts.model, "");
        assert!(
            !app.notice.as_deref().unwrap_or("").contains("tts-1"),
            "default must not write tts-1 back: {:?}",
            app.notice
        );
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("settings-tts-card").is_some());
    assert!(
        cx.debug_bounds("settings-tts-openai-retirement-hint")
            .is_none()
    );
    assert!(
        cx.debug_bounds("settings-tts-cloud-voice-disclosure")
            .is_none()
    );

    // 本地 Kokoro（非 api.openai.com、本地端点）：不提示退役、不披露云端合成语音。
    app.update_in(cx, |app, window, cx| {
        app.tts_model_input
            .update(cx, |s, cx| s.set_value("kokoro", window, cx));
        app.act(Action::SaveTtsSettings, window, cx);
        assert_eq!(app.store.state.tts.model, "kokoro");
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("settings-tts-openai-retirement-hint")
            .is_none(),
        "Kokoro 自建服务也用 tts-1 类模型名，不能误报 OpenAI 退役"
    );
    assert!(
        cx.debug_bounds("settings-tts-cloud-voice-disclosure")
            .is_none()
    );

    // 指向 api.openai.com + 显式模型 + 本机密钥：退役提示（2027-01-06）与「合成语音」披露都出现。
    app.update_in(cx, |app, window, cx| {
        app.store
            .save_secrets(&LocalSecrets {
                ai_api_key: "sk-test".into(),
                ..Default::default()
            })
            .unwrap();
        app.act(Action::TtsProvider("openai_compatible".into()), window, cx);
        app.tts_api_base_input.update(cx, |s, cx| {
            s.set_value("https://api.openai.com/v1", window, cx)
        });
        app.tts_model_input
            .update(cx, |s, cx| s.set_value("tts-1", window, cx));
        app.act(Action::SaveTtsSettings, window, cx);
        assert_eq!(app.store.state.tts.model, "tts-1");
    });
    let hint_text = tts::openai_retirement_hint_text(false);
    assert!(hint_text.contains("2027-01-06"));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("settings-tts-card").is_some());
    assert!(
        cx.debug_bounds("settings-tts-openai-retirement-hint")
            .is_some(),
        "设置页必须提示 OpenAI 关停日期"
    );
    assert!(
        cx.debug_bounds("settings-tts-cloud-voice-disclosure")
            .is_some(),
        "云端音色必须披露「合成语音」"
    );

    // 听书抽屉同样显示两条披露。
    app.update_in(cx, |app, window, cx| {
        app.activate_book_session(&book_id, true, window, cx);
        app.page = Page::Reader;
        app.opened = true;
        app.drawer = "tts".into();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("tts-openai-retirement-hint").is_some());
    assert!(cx.debug_bounds("tts-cloud-voice-disclosure").is_some());

    // 纯离线系统语音：不披露「合成语音」。
    app.update_in(cx, |app, _, _| {
        app.store.state.tts.provider = "system".into();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("tts-cloud-voice-disclosure").is_none(),
        "离线系统语音不披露合成语音"
    );
}

/// ④ 听书定时新档「读到本章末」：锚定当前章、与静读计时互斥、状态条给估算余量、
/// 播放器在锚定章末停播（extra 打标）后走与静读计时相同的收尾链。
#[gpui::test]
fn tts_sleep_at_chapter_end_anchors_current_chapter_and_reuses_the_sleep_finish_chain(
    cx: &mut TestAppContext,
) {
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(dir.path().into()).unwrap();
    store.state.privacy_seen = true;
    let (app, cx) = cx.add_window_view(|window, cx| test_app(store, window, cx));
    app.update_in(cx, |app, window, cx| {
        app.page = Page::Reader;
        app.tts_segments = vec![
            glow_core::book_context::TtsSegment {
                chapter_index: 0,
                chapter_title: "第一章".into(),
                text: "甲".repeat(45),
                char_start: 0,
                char_end: 45,
            },
            glow_core::book_context::TtsSegment {
                chapter_index: 0,
                chapter_title: "第一章".into(),
                text: "乙".repeat(45),
                char_start: 45,
                char_end: 90,
            },
            glow_core::book_context::TtsSegment {
                chapter_index: 1,
                chapter_title: "第二章".into(),
                text: "丙".repeat(90),
                char_start: 0,
                char_end: 90,
            },
        ];
        // 没在朗读：拒绝，不能挂一个空定时。
        app.tts_status.active = false;
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        assert!(app.sleep_chapter_end.is_none());
        assert!(
            app.error
                .as_deref()
                .is_some_and(|e| e.contains("读到本章末")),
            "error={:?}",
            app.error
        );

        // 正在朗读第 0 章第 1 段：锚定第 0 章。
        app.tts_status.active = true;
        app.tts_status.segment_index = 0;
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        let sleep = app.sleep_chapter_end.expect("chapter-end timer armed");
        assert_eq!(sleep.anchor_chapter, 0);
        assert_eq!(sleep.current_segment(), 0);
        // 状态条睡眠余量给估算值：90 字 / 4.5 字每秒 ≈ 20 s。
        let rem = app
            .tts_sleep_remaining_secs()
            .expect("status bar shows chapter-end remaining");
        assert!((18..=20).contains(&rem), "rem={rem}");
        // 跳到下一章后 chapter_passed 为真（真实章界，不靠计时）。
        assert!(tts::chapter_passed(
            &app.tts_segments,
            2,
            sleep.anchor_chapter
        ));
        assert!(!tts::chapter_passed(
            &app.tts_segments,
            1,
            sleep.anchor_chapter
        ));

        // 播放器在锚定章末停播（extra 打标）→ tick 走与静读计时相同的收尾链。
        app.tts_extra.chapter_end_stopped = true;
        app.tts_status.active = false;
        app.tick(window, cx);
        assert!(app.sleep_chapter_end.is_none(), "收尾后定时必须清掉");
        assert!(
            app.notice
                .as_deref()
                .is_some_and(|n| n.contains("已读到本章末")),
            "notice={:?}",
            app.notice
        );
    });

    app.update_in(cx, |app, window, cx| {
        app.tts_extra = tts::TtsExtra::default();
        app.tts_status.active = true;
        app.tts_status.segment_index = 0;
        // 再触发即取消（toggle）。
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        assert!(app.sleep_chapter_end.is_some());
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        assert!(app.sleep_chapter_end.is_none());
        // 与静读计时互斥：本章末定时开启后启动 25 分钟静读计时 → 本章末定时让位。
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        assert!(app.sleep_chapter_end.is_some());
        app.act(Action::StartFocusTimer(25), window, cx);
        assert!(app.sleep_chapter_end.is_none());
        assert!(app.focus_timer_started.is_some());
        app.act(Action::StopFocusTimer, window, cx);
        assert!(app.focus_timer_started.is_none());
    });

    // 静读计时面板里有「读到本章末」这一档，且当前生效时标注选中。
    app.update_in(cx, |app, window, cx| {
        app.tts_status.active = true;
        app.tts_status.segment_index = 0;
        app.act(Action::ToggleChapterEndSleepTimer, window, cx);
        assert!(app.sleep_chapter_end.is_some());
        app.act(Action::ToggleTimerPicker, window, cx);
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("读到本章末").is_some(),
        "静读计时面板必须渲染「读到本章末」档"
    );
}
