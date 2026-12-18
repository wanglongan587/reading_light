mod setup;
mod stub_servers;

use glow_core::{AiSettings, LocalSecrets, book_context::build_spoiler_safe_context, mood};
use serde_json::json;
use setup::GlowTestSetup;
use std::fs;
use stub_servers::FaultAction;

#[test]
fn ai_companion_strictly_truncates_future_unread_chapters_across_chat_and_responses() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();

    let epub = setup.sample_multi_chapter_epub().unwrap();
    let mut store = setup.open_store().unwrap();
    let book_id = store.import_epub_bytes(epub.clone()).unwrap();
    let book = store.state.books.iter().find(|b| b.id == book_id).unwrap();

    // Counterexample (D184 / P0-04): at 45% progress, the unread tail of Chapter 2 must NOT leak
    let early_ctx = build_spoiler_safe_context(
        &epub,
        &book.title,
        &book.author,
        None,
        Some("第二章 钟楼旧影"),
        Some(0.45),
    )
    .unwrap();
    assert_eq!(early_ctx.cutoff_chapter_index, 1);
    assert_eq!(early_ctx.skipped_future_chapters, 2);
    assert!(early_ctx.excerpt.contains("MARKER_CH1_PAST_SECRET"));
    assert!(!early_ctx.excerpt.contains("却不知暗处有人正在注视"));

    // Positive example: Reader has read past MARKER_CH2_CURRENT_READ in Chapter 2 (~48% progress)
    let ctx = build_spoiler_safe_context(
        &epub,
        &book.title,
        &book.author,
        None,
        Some("第二章 钟楼旧影"),
        Some(0.48),
    )
    .unwrap();
    assert_eq!(ctx.cutoff_chapter_index, 1);
    assert_eq!(ctx.skipped_future_chapters, 2);
    assert!(ctx.excerpt.contains("MARKER_CH1_PAST_SECRET"));
    assert!(ctx.excerpt.contains("MARKER_CH2_CURRENT_READ"));
    assert!(!ctx.excerpt.contains("却不知暗处有人正在注视"));
    assert!(!ctx.excerpt.contains("SPOILER_CH3_VILLAIN_MAYOR"));
    assert!(!ctx.excerpt.contains("SPOILER_CH4_FINAL_ENDING"));

    let companion_json = json!({
        "headline": "雾港钟楼的午夜悬念",
        "story_summary": "陈默收到神秘来信后，与苏晴一同前往老钟楼追寻十年前的线索。",
        "open_threads": ["林岚留下的钥匙究竟能打开哪里"],
        "resume_moment": "午夜两点，两人在钟楼发现暗处有人注视。",
        "characters": [
            {
                "name": "陈默",
                "aliases": [],
                "role": "来信调查者",
                "traits": ["警觉", "执着"],
                "status": "身处老钟楼",
                "first_seen": "第一章 雾港来信"
            },
            {
                "name": "苏晴",
                "aliases": [],
                "role": "同行伙伴",
                "traits": ["细心"],
                "status": "协同查案",
                "first_seen": "第二章 钟楼旧影"
            }
        ],
        "relations": [
            {
                "from": "陈默",
                "to": "苏晴",
                "label": "调查同伴",
                "tone": "bond"
            }
        ]
    })
    .to_string();

    // 1. Test against Chat Completions (/v1 -> /v1/chat/completions)
    stub.enqueue_chat_reply(companion_json.clone());
    let chat_settings = AiSettings {
        provider: "custom".into(),
        base_url: stub.url("/v1"),
        model: "qwen2.5:7b".into(),
    };
    let cache_chat =
        mood::generate_book_companion(&chat_settings, &LocalSecrets::default(), &epub, &ctx)
            .unwrap();
    assert!(cache_chat.is_ai);
    assert_eq!(cache_chat.skipped_future_chapters, 2);
    assert_eq!(cache_chat.characters.len(), 2);

    let chat_reqs = stub.recorded_requests_for("/v1/chat/completions");
    assert_eq!(chat_reqs.len(), 1);
    let chat_body_str = chat_reqs[0].body_str();
    assert!(chat_body_str.contains("MARKER_CH1_PAST_SECRET"));
    assert!(chat_body_str.contains("MARKER_CH2_CURRENT_READ"));
    assert!(!chat_body_str.contains("SPOILER_CH3_VILLAIN_MAYOR"));
    assert!(!chat_body_str.contains("SPOILER_CH4_FINAL_ENDING"));
    assert!(!chat_body_str.contains("第三章"));
    assert!(!chat_body_str.contains("第四章"));

    // 2. Test against OpenAI Responses API (/v1/responses)
    stub.clear_requests();
    stub.enqueue_responses_reply(companion_json);
    let resp_settings = AiSettings {
        provider: "custom".into(),
        base_url: stub.url("/v1/responses"),
        model: "gpt-4.1-mini-2025-04-14".into(),
    };
    let resp_secrets = LocalSecrets {
        ai_api_key: "sk-e2e-test-key".into(),
        ..Default::default()
    };
    let cache_resp =
        mood::generate_book_companion(&resp_settings, &resp_secrets, &epub, &ctx).unwrap();
    assert!(cache_resp.is_ai);
    assert_eq!(cache_resp.skipped_future_chapters, 2);

    let resp_reqs = stub.recorded_requests_for("/v1/responses");
    assert_eq!(resp_reqs.len(), 1);
    let resp_json = resp_reqs[0].body_json().unwrap();
    assert_eq!(resp_json["store"], false);
    let resp_body_str = resp_reqs[0].body_str();
    assert!(resp_body_str.contains("MARKER_CH1_PAST_SECRET"));
    assert!(resp_body_str.contains("MARKER_CH2_CURRENT_READ"));
    assert!(!resp_body_str.contains("SPOILER_CH3_VILLAIN_MAYOR"));
    assert!(!resp_body_str.contains("SPOILER_CH4_FINAL_ENDING"));
    assert!(!resp_body_str.contains("第三章"));
    assert!(!resp_body_str.contains("第四章"));
}

#[test]
fn mood_failure_retry_and_unsaved_draft_persistence_in_store() {
    let setup = GlowTestSetup::with_stubs().unwrap();
    let stub = setup.stubs();
    let mut store = setup.open_store().unwrap();

    let settings = AiSettings {
        provider: "custom".into(),
        base_url: stub.url("/v1/responses"),
        model: "gpt-4.1-mini-2025-04-14".into(),
    };
    let secrets = LocalSecrets {
        ai_api_key: "sk-e2e-mood-secret".into(),
        ..Default::default()
    };

    // Queue HTTP 500, then HTTP 429 insufficient_quota (with secret-leak text that must NOT surface), then 200 OK
    stub.fail_next(
        "/v1/responses",
        1,
        FaultAction::text_status(500, "upstream crash"),
    );
    stub.fail_next(
        "/v1/responses",
        1,
        FaultAction::json_status(
            429,
            json!({
                "error": {
                    "code": "insufficient_quota",
                    "message": "secret-leak-payload-do-not-expose"
                }
            }),
        ),
    );
    stub.enqueue_responses_reply("今晚已经很努力了，先合上电脑喝杯热茶吧。");

    let user_text = "今天加班很晚，心里有些闷，想安静读几页散文。";
    let user_mood = "疲惫";

    // Attempt 1 -> 500 error, journal stays empty
    let err1 = mood::generate_with_settings(&settings, &secrets, user_text, user_mood).unwrap_err();
    assert!(err1.to_string().contains("文字已保留"));
    assert!(store.state.journal.is_empty());

    // Attempt 2 -> 429 quota error, sanitized message without secret leak
    let err2 = mood::generate_with_settings(&settings, &secrets, user_text, user_mood).unwrap_err();
    let err2_msg = err2.to_string();
    assert!(err2_msg.contains("额度不足"));
    assert!(!err2_msg.contains("secret-leak-payload"));
    assert!(store.state.journal.is_empty());

    // Attempt 3 -> succeeds
    let echo = mood::generate_with_settings(&settings, &secrets, user_text, user_mood).unwrap();
    assert!(echo.reply.contains("喝杯热茶"));

    // Simulate Store::record disk failure (state.json obstructed by a directory) -> draft is retained
    let state_json_path = setup.data_dir().join("state.json");
    if state_json_path.exists() {
        fs::remove_file(&state_json_path).unwrap();
    }
    fs::create_dir(&state_json_path).unwrap();

    let mut mood_unsaved: Option<mood::Generated> = None;
    let generated = mood::Generated {
        input: user_text.into(),
        mood: user_mood.into(),
        result: echo,
    };
    assert!(mood::try_save_mood_draft(&mut store, &mut mood_unsaved, generated).is_err());
    assert!(store.state.journal.is_empty());
    let retained = mood_unsaved
        .as_ref()
        .expect("failed save must retain mood_unsaved draft");
    assert_eq!(retained.input, user_text);
    assert_eq!(retained.mood, user_mood);

    // Clear obstruction and retry saving via take_matching_draft + try_save_mood_draft without duplicate HTTP call
    fs::remove_dir(&state_json_path).unwrap();
    let req_count_before = stub.recorded_requests_for("/v1/responses").len();
    assert_eq!(req_count_before, 3);

    let pending = mood::take_matching_draft(&mut mood_unsaved, user_text, user_mood)
        .expect("matching draft must be taken");
    let saved = mood::try_save_mood_draft(&mut store, &mut mood_unsaved, pending).unwrap();
    assert_eq!(saved.input, user_text);
    assert!(mood_unsaved.is_none());
    assert_eq!(
        stub.recorded_requests_for("/v1/responses").len(),
        req_count_before,
        "retrying draft save must NOT send duplicate AI HTTP requests"
    );

    // Reopen Store and confirm FTS5 indexes the persisted journal entry
    let reopened = setup.open_store().unwrap();
    assert_eq!(reopened.state.journal.len(), 1);
    assert_eq!(reopened.state.journal[0].input, user_text);
    let hits = reopened.search_memories("加班", 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].kind, "journal");
}
