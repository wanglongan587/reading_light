use glow_core::{
    EchoResult, Location, Store, book_context, dictionary, e2ee,
    model::now,
    sync::{SyncSnapshot, merge_state_with_snapshot},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString},
    fs,
    os::raw::c_char,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::Mutex,
};

/// Opaque thread-safe handle owned by iOS (Swift), Android (Kotlin/JNI), or Flutter (`dart:ffi`).
pub struct GlowMobileHandle {
    store: Mutex<Store>,
}

#[derive(Serialize)]
struct MobileBookSummary {
    id: String,
    title: String,
    author: String,
    format: String,
    status: String,
    progress: Option<f32>,
    chapter: Option<String>,
    highlights_count: usize,
    tags: Vec<String>,
}

#[derive(Serialize)]
struct MobileTtsSegment {
    index: usize,
    chapter_title: String,
    text: String,
}

#[derive(Serialize)]
struct MobileMemoryHit {
    entry_id: String,
    kind: String,
    book_id: Option<String>,
    book_title: String,
    excerpt: String,
    note: Option<String>,
    created_at: String,
}

fn c_str_to_string(ptr: *const c_char) -> Result<String, String> {
    if ptr.is_null() {
        return Err("null string argument".into());
    }
    // SAFETY: Caller passes a valid NUL-terminated UTF-8 C string per `glow_mobile.h`.
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| "invalid UTF-8 string argument".to_owned())?;
    Ok(s.to_owned())
}

fn c_str_opt(ptr: *const c_char) -> Result<Option<String>, String> {
    if ptr.is_null() {
        return Ok(None);
    }
    let s = c_str_to_string(ptr)?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed.to_owned()))
    }
}

fn into_c_json(payload: Value) -> *mut c_char {
    let text = serde_json::to_string(&payload)
        .unwrap_or_else(|_| r#"{"ok":false,"error":"json serialization failed"}"#.into());
    let sanitized = text.replace('\0', "");
    CString::new(sanitized)
        .unwrap_or_else(|_| {
            CString::new(r#"{"ok":false,"error":"cstring failed"}"#).expect("valid")
        })
        .into_raw()
}

fn ok_json<T: Serialize>(data: T) -> *mut c_char {
    match serde_json::to_value(data) {
        Ok(v) => into_c_json(json!({ "ok": true, "data": v })),
        Err(e) => err_json(format!("serialization error: {e}")),
    }
}

fn err_json(msg: impl Into<String>) -> *mut c_char {
    into_c_json(json!({ "ok": false, "error": msg.into() }))
}

fn ffi_guard(f: impl FnOnce() -> Result<Value, String>) -> *mut c_char {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(val)) => ok_json(val),
        Ok(Err(msg)) => err_json(msg),
        Err(_) => err_json("internal panic intercepted at FFI boundary"),
    }
}

fn with_store<R>(
    handle: *mut GlowMobileHandle,
    f: impl FnOnce(&mut Store) -> Result<R, String>,
) -> Result<R, String> {
    if handle.is_null() {
        return Err("null GlowMobileHandle".into());
    }
    // SAFETY: Caller passes a live handle created by `glow_mobile_open`.
    let handle_ref = unsafe { &*handle };
    let mut guard = handle_ref
        .store
        .lock()
        .map_err(|_| "store mutex poisoned".to_owned())?;
    f(&mut guard)
}

/// Opens or initializes a local Glow Reading data directory. Returns `NULL` on failure.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_open(data_dir: *const c_char) -> *mut GlowMobileHandle {
    let res = catch_unwind(|| -> Option<*mut GlowMobileHandle> {
        let path_str = c_str_to_string(data_dir).ok()?;
        if path_str.trim().is_empty() {
            return None;
        }
        let store = Store::open(PathBuf::from(path_str)).ok()?;
        let boxed = Box::new(GlowMobileHandle {
            store: Mutex::new(store),
        });
        Some(Box::into_raw(boxed))
    });
    res.ok().flatten().unwrap_or(std::ptr::null_mut())
}

/// Flushes SQLite state and releases the opaque handle. Safe to call with `NULL`.
///
/// # Safety
/// `handle` must either be `NULL` or a live pointer previously returned by `glow_mobile_open`
/// that has not yet been closed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn glow_mobile_close(handle: *mut GlowMobileHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Takes back ownership of the Box allocated by `glow_mobile_open`.
        let boxed = unsafe { Box::from_raw(handle) };
        if let Ok(store) = boxed.store.lock() {
            let _ = store.save();
        }
    }));
}

/// Frees any UTF-8 C string returned by `glow_mobile_*` functions. Safe to call with `NULL`.
///
/// # Safety
/// `ptr` must either be `NULL` or a C string pointer previously returned by a `glow_mobile_*`
/// function that has not yet been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn glow_mobile_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Reclaims the raw CString allocated by `into_c_json`.
        let _ = unsafe { CString::from_raw(ptr) };
    }));
}

/// Lists all books on the shelf as a JSON array.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_list_books_json(handle: *mut GlowMobileHandle) -> *mut c_char {
    ffi_guard(|| {
        with_store(handle, |store| {
            let list: Vec<MobileBookSummary> = store
                .state
                .books
                .iter()
                .map(|b| MobileBookSummary {
                    id: b.id.clone(),
                    title: b.title.clone(),
                    author: b.author.clone(),
                    format: b.format.clone(),
                    status: b.effective_status().to_owned(),
                    progress: b.progress,
                    chapter: b.chapter.clone(),
                    highlights_count: b.highlights.len(),
                    tags: b.tags.clone(),
                })
                .collect();
            serde_json::to_value(list).map_err(|e| e.to_string())
        })
    })
}

/// Installs a built-in Glow Public Classics catalog entry by ID.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_install_catalog_book(
    handle: *mut GlowMobileHandle,
    catalog_id: *const c_char,
) -> *mut c_char {
    ffi_guard(|| {
        let cid = c_str_to_string(catalog_id)?;
        with_store(handle, |store| {
            let book_id = store
                .install_catalog_book(cid.trim())
                .map_err(|e| e.to_string())?;
            Ok(json!({ "book_id": book_id }))
        })
    })
}

/// Updates reading progress, CFI position, and chapter title for a book.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_update_progress(
    handle: *mut GlowMobileHandle,
    book_id: *const c_char,
    cfi: *const c_char,
    progress: f32,
    chapter: *const c_char,
) -> *mut c_char {
    ffi_guard(|| {
        let bid = c_str_to_string(book_id)?;
        let cfi_opt = c_str_opt(cfi)?;
        let chapter_opt = c_str_opt(chapter)?;
        glow_core::model::validate_book_progress_fields(
            Some(progress),
            cfi_opt.as_deref(),
            chapter_opt.as_deref(),
        )
        .map_err(|e| e.to_string())?;
        with_store(handle, |store| {
            let idx = store
                .state
                .books
                .iter()
                .position(|b| b.id == bid)
                .ok_or_else(|| format!("book not found: {bid}"))?;
            let previous = store.state.books[idx].clone();
            {
                let book = &mut store.state.books[idx];
                book.progress = Some(progress);
                if let Some(c) = cfi_opt {
                    book.location = Some(Location {
                        book_id: bid.clone(),
                        cfi: c,
                    });
                }
                if let Some(ch) = chapter_opt {
                    book.chapter = Some(ch);
                }
                if book.shelf_status.as_deref() != Some("finished") {
                    book.shelf_status = Some("reading".into());
                }
                book.updated_at = Some(now());
            }
            if let Err(err) = store.save() {
                store.state.books[idx] = previous;
                return Err(err.to_string());
            }
            Ok(json!({ "book_id": bid, "progress": progress }))
        })
    })
}

/// Extracts ordered audiobook TTS narration segments starting from the book's current chapter.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_tts_segments_json(
    handle: *mut GlowMobileHandle,
    book_id: *const c_char,
    max_segments: u32,
) -> *mut c_char {
    ffi_guard(|| {
        let bid = c_str_to_string(book_id)?;
        let cap = (max_segments as usize).clamp(1, 500);
        with_store(handle, |store| {
            let book = store
                .state
                .books
                .iter()
                .find(|b| b.id == bid)
                .ok_or_else(|| format!("book not found: {bid}"))?;
            let epub_path = store.root.join("books").join(&book.id).join("book.epub");
            let bytes =
                fs::read(&epub_path).map_err(|e| format!("failed to read book EPUB: {e}"))?;
            let (all_segments, start_idx) = book_context::extract_tts_segments(
                &bytes,
                book.location.as_ref().map(|l| l.cfi.as_str()),
                book.chapter.as_deref(),
                book.progress,
            )
            .map_err(|e| e.to_string())?;

            let slice: Vec<MobileTtsSegment> = all_segments
                .into_iter()
                .enumerate()
                .skip(start_idx)
                .take(cap)
                .map(|(idx, seg)| MobileTtsSegment {
                    index: idx,
                    chapter_title: seg.chapter_title,
                    text: seg.text,
                })
                .collect();
            Ok(json!({
                "book_id": bid,
                "start_index": start_idx,
                "segments": slice,
            }))
        })
    })
}

/// Instant offline literary footnote lookup (no Store handle needed).
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_lookup_footnote_json(selection: *const c_char) -> *mut c_char {
    ffi_guard(|| {
        let text = c_str_to_string(selection)?;
        if let Some(entry) = dictionary::lookup(&text) {
            Ok(json!({
                "found": true,
                "headword": entry.headword,
                "reading": entry.reading,
                "brief": entry.brief,
                "literary_note": entry.literary_note,
            }))
        } else {
            Ok(json!({ "found": false }))
        }
    })
}

/// Appends a quick mood or voice-transcribed journal note into SQLite + FTS5.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_add_journal_note(
    handle: *mut GlowMobileHandle,
    mood: *const c_char,
    note: *const c_char,
) -> *mut c_char {
    ffi_guard(|| {
        let mood_opt = c_str_opt(mood)?;
        let text = c_str_to_string(note)?;
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("journal note cannot be empty".into());
        }
        with_store(handle, |store| {
            store
                .record(
                    "mood",
                    trimmed.to_owned(),
                    mood_opt,
                    EchoResult {
                        quotes: vec![],
                        reply: "已安静收进你的微光手账。".into(),
                        demo: false,
                    },
                    None,
                )
                .map_err(|e| e.to_string())?;
            let (entry_id, created_at) = store
                .state
                .journal
                .first()
                .map(|e| (e.id.clone(), e.created_at.clone()))
                .unwrap_or_default();
            Ok(json!({ "entry_id": entry_id, "created_at": created_at }))
        })
    })
}

/// Searches personal highlights & journal entries via local SQLite FTS5 (CJK Bigram + BM25).
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_search_memories_json(
    handle: *mut GlowMobileHandle,
    query: *const c_char,
    limit: u32,
) -> *mut c_char {
    ffi_guard(|| {
        let q = c_str_to_string(query)?;
        let cap = (limit as usize).clamp(1, 50);
        with_store(handle, |store| {
            let hits: Vec<MobileMemoryHit> = store
                .search_memories(&q, cap)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|h| MobileMemoryHit {
                    entry_id: h.entry_id,
                    kind: h.kind,
                    book_id: h.book_id,
                    book_title: h.book_title,
                    excerpt: h.excerpt,
                    note: h.note,
                    created_at: h.created_at,
                })
                .collect();
            serde_json::to_value(hits).map_err(|e| e.to_string())
        })
    })
}

/// Returns a deterministic daily Cross-Time Rediscovery quote for mobile home-screen widgets.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_daily_rediscovery_json(handle: *mut GlowMobileHandle) -> *mut c_char {
    ffi_guard(|| {
        with_store(handle, |store| {
            let mut pool: Vec<(String, String, Option<String>, String)> = Vec::new();
            for book in &store.state.books {
                for hl in &book.highlights {
                    if !hl.text.trim().is_empty() {
                        pool.push((
                            hl.text.trim().to_owned(),
                            book.title.clone(),
                            hl.note.clone(),
                            hl.created_at.clone(),
                        ));
                    }
                }
            }
            if !store.state.journal_locked {
                for entry in &store.state.journal {
                    if !entry.input.trim().is_empty() {
                        pool.push((
                            entry.input.trim().to_owned(),
                            "微光手账".into(),
                            entry.mood.clone(),
                            entry.created_at.clone(),
                        ));
                    }
                }
            }
            if pool.is_empty() {
                return Ok(json!({ "available": false }));
            }
            let day_seed: usize = now().bytes().take(10).fold(0usize, |acc, b| {
                acc.wrapping_mul(31).wrapping_add(b as usize)
            });
            let (quote, source, note, created_at) = &pool[day_seed % pool.len()];
            Ok(json!({
                "available": true,
                "quote": quote,
                "source": source,
                "note": note,
                "created_at": created_at,
            }))
        })
    })
}

/// Generates a 24-char CSPRNG recovery passphrase (`GLOW-XXXX-XXXX-XXXX-XXXX`).
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_generate_recovery_key() -> *mut c_char {
    ffi_guard(|| Ok(json!({ "passphrase": e2ee::generate_recovery_passphrase() })))
}

/// Exports the current store state as a Zero-Knowledge AES-256-GCM encrypted sync envelope JSON.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_export_e2ee_snapshot(
    handle: *mut GlowMobileHandle,
    passphrase: *const c_char,
) -> *mut c_char {
    ffi_guard(|| {
        let pass = c_str_to_string(passphrase)?;
        with_store(handle, |store| {
            let snap = SyncSnapshot::from_state(&store.state, "GlowMobile".into());
            let env_bytes = e2ee::encrypt_snapshot(&snap, &pass).map_err(|e| e.to_string())?;
            let env_str = String::from_utf8(env_bytes).map_err(|e| e.to_string())?;
            Ok(json!({ "envelope": env_str }))
        })
    })
}

/// Decrypts and losslessly 3-way merges a remote E2EE (or legacy plain) sync snapshot into SQLite.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_merge_e2ee_snapshot(
    handle: *mut GlowMobileHandle,
    envelope_json: *const c_char,
    passphrase: *const c_char,
) -> *mut c_char {
    ffi_guard(|| {
        let raw_env = c_str_to_string(envelope_json)?;
        let pass_opt = c_str_opt(passphrase)?;
        with_store(handle, |store| {
            let (remote_snap, was_encrypted) =
                e2ee::decrypt_or_parse_snapshot(raw_env.as_bytes(), pass_opt.as_deref())
                    .map_err(|e| e.to_string())?;
            let (merged, report) = merge_state_with_snapshot(&store.state, &remote_snap);
            store.state = merged;
            store.save().map_err(|e| e.to_string())?;
            Ok(json!({
                "encrypted": was_encrypted,
                "books_added": report.books_added,
                "books_updated": report.books_updated,
                "highlights_merged": report.highlights_merged,
                "journal_added": report.journal_added,
                "summary": report.summary(),
            }))
        })
    })
}

/// Returns privacy-safe local SQLite/FTS5/storage health diagnostics JSON.
#[unsafe(no_mangle)]
pub extern "C" fn glow_mobile_health_json(handle: *mut GlowMobileHandle) -> *mut c_char {
    ffi_guard(|| {
        with_store(handle, |store| {
            let raw = store
                .render_sanitized_diagnostics_json()
                .map_err(|e| e.to_string())?;
            serde_json::from_str(&raw).map_err(|e| e.to_string())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_json(ptr: *mut c_char) -> Value {
        assert!(!ptr.is_null());
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_owned();
        unsafe { glow_mobile_free_string(ptr) };
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn mobile_ffi_end_to_end_lifecycle_tts_footnotes_widget_and_e2ee_sync_work() {
        let dir_desktop = tempfile::tempdir().unwrap();
        let dir_mobile = tempfile::tempdir().unwrap();

        let p_desktop = CString::new(dir_desktop.path().to_str().unwrap()).unwrap();
        let p_mobile = CString::new(dir_mobile.path().to_str().unwrap()).unwrap();

        let h_desktop = glow_mobile_open(p_desktop.as_ptr());
        let h_mobile = glow_mobile_open(p_mobile.as_ptr());
        assert!(!h_desktop.is_null());
        assert!(!h_mobile.is_null());

        // 1. Offline literary footnote lookup (zero handle required)
        let term = CString::new("a luminous palimpsest").unwrap();
        let footnote = take_json(glow_mobile_lookup_footnote_json(term.as_ptr()));
        assert_eq!(footnote["ok"], true);
        assert_eq!(footnote["data"]["found"], true);
        assert_eq!(footnote["data"]["headword"], "palimpsest");

        // 2. Install built-in catalog classic, update bedtime progress, extract TTS segments
        let cid = CString::new("taohuayuan").unwrap();
        let installed = take_json(glow_mobile_install_catalog_book(h_desktop, cid.as_ptr()));
        assert_eq!(installed["ok"], true);
        let book_id = installed["data"]["book_id"].as_str().unwrap().to_owned();
        let c_bid = CString::new(book_id.clone()).unwrap();
        let c_cfi = CString::new("epubcfi(/6/2!/4/2,/1:0,/1:8)").unwrap();
        let c_chap = CString::new("桃花源记").unwrap();
        let prog = take_json(glow_mobile_update_progress(
            h_desktop,
            c_bid.as_ptr(),
            c_cfi.as_ptr(),
            0.42,
            c_chap.as_ptr(),
        ));
        assert_eq!(prog["ok"], true);

        let tts = take_json(glow_mobile_tts_segments_json(h_desktop, c_bid.as_ptr(), 10));
        assert_eq!(tts["ok"], true);
        assert!(!tts["data"]["segments"].as_array().unwrap().is_empty());

        // 3. Add a quick mood note on desktop & verify FTS5 search + daily widget quote
        let mood = CString::new("平静").unwrap();
        let note = CString::new("睡前读了十分钟桃花源记，心安了许多。").unwrap();
        let added = take_json(glow_mobile_add_journal_note(
            h_desktop,
            mood.as_ptr(),
            note.as_ptr(),
        ));
        assert_eq!(added["ok"], true);

        let q = CString::new("桃花源").unwrap();
        let hits = take_json(glow_mobile_search_memories_json(h_desktop, q.as_ptr(), 5));
        assert_eq!(hits["ok"], true);
        assert!(!hits["data"].as_array().unwrap().is_empty());

        let widget = take_json(glow_mobile_daily_rediscovery_json(h_desktop));
        assert_eq!(widget["ok"], true);
        assert_eq!(widget["data"]["available"], true);

        // 4. Generate recovery key, export E2EE snapshot from desktop, merge into mobile handle
        let key_resp = take_json(glow_mobile_generate_recovery_key());
        let pass = key_resp["data"]["passphrase"].as_str().unwrap().to_owned();
        let c_pass = CString::new(pass).unwrap();

        let exported = take_json(glow_mobile_export_e2ee_snapshot(h_desktop, c_pass.as_ptr()));
        assert_eq!(exported["ok"], true);
        let env_str = exported["data"]["envelope"].as_str().unwrap();
        assert!(!env_str.contains("睡前读了十分钟"));

        let c_env = CString::new(env_str).unwrap();
        let wrong_pass = CString::new("WRONG-KEY-1234").unwrap();
        let bad_merge = take_json(glow_mobile_merge_e2ee_snapshot(
            h_mobile,
            c_env.as_ptr(),
            wrong_pass.as_ptr(),
        ));
        assert_eq!(bad_merge["ok"], false);

        let good_merge = take_json(glow_mobile_merge_e2ee_snapshot(
            h_mobile,
            c_env.as_ptr(),
            c_pass.as_ptr(),
        ));
        assert_eq!(good_merge["ok"], true);
        assert_eq!(good_merge["data"]["encrypted"], true);
        assert_eq!(good_merge["data"]["books_added"], 1);
        assert_eq!(good_merge["data"]["journal_added"], 1);

        let mobile_books = take_json(glow_mobile_list_books_json(h_mobile));
        assert_eq!(mobile_books["data"].as_array().unwrap().len(), 1);
        assert_eq!(mobile_books["data"][0]["id"], book_id);

        // 5. Privacy-safe health diagnostics JSON over FFI
        let health = take_json(glow_mobile_health_json(h_mobile));
        assert_eq!(health["ok"], true);
        assert_eq!(health["data"]["sqlite"]["integrity_ok"], true);
        assert_eq!(health["data"]["counts"]["books"], 1);

        unsafe {
            glow_mobile_close(h_desktop);
            glow_mobile_close(h_mobile);
            glow_mobile_close(std::ptr::null_mut());
            glow_mobile_free_string(std::ptr::null_mut());
        }
    }

    #[test]
    fn update_progress_rejects_oversized_chapter_and_reopen_succeeds() {
        let dir = tempfile::tempdir().unwrap();
        let c_dir = CString::new(dir.path().to_string_lossy().as_ref()).unwrap();
        let handle = glow_mobile_open(c_dir.as_ptr());
        assert!(!handle.is_null());

        let cid = CString::new("taohuayuan").unwrap();
        let installed = take_json(glow_mobile_install_catalog_book(handle, cid.as_ptr()));
        assert_eq!(installed["ok"], true);
        let book_id = installed["data"]["book_id"].as_str().unwrap().to_owned();
        let c_bid = CString::new(book_id.clone()).unwrap();
        let c_cfi = CString::new("epubcfi(/6/2!/4/2,/1:0,/1:8)").unwrap();

        // 399 bytes (133 CJK chars) — exact M7.1.2 bricking payload
        let long_cjk = CString::new("章".repeat(133)).unwrap();
        let resp_cjk = take_json(glow_mobile_update_progress(
            handle,
            c_bid.as_ptr(),
            c_cfi.as_ptr(),
            0.42,
            long_cjk.as_ptr(),
        ));
        assert_eq!(
            resp_cjk["ok"], false,
            "399-byte chapter must be rejected by FFI"
        );

        // 101 ASCII chars (> 100 char limit)
        let long_ascii = CString::new("a".repeat(101)).unwrap();
        let resp_ascii = take_json(glow_mobile_update_progress(
            handle,
            c_bid.as_ptr(),
            c_cfi.as_ptr(),
            0.42,
            long_ascii.as_ptr(),
        ));
        assert_eq!(
            resp_ascii["ok"], false,
            "101-char chapter must be rejected by FFI"
        );

        // 76 4-byte emoji chars = 304 bytes (> 300 byte limit, even though <= 100 chars)
        let long_bytes = CString::new("📖".repeat(76)).unwrap();
        let resp_bytes = take_json(glow_mobile_update_progress(
            handle,
            c_bid.as_ptr(),
            c_cfi.as_ptr(),
            0.42,
            long_bytes.as_ptr(),
        ));
        assert_eq!(
            resp_bytes["ok"], false,
            "304-byte chapter must be rejected by FFI"
        );

        unsafe { glow_mobile_close(handle) };

        // State file must NOT contain the oversized chapter and reopening MUST succeed
        let state_text = fs::read_to_string(dir.path().join("state.json")).unwrap();
        assert!(!state_text.contains(&"章".repeat(133)));
        assert!(!state_text.contains(&"a".repeat(101)));

        let reopened = glow_mobile_open(c_dir.as_ptr());
        assert!(
            !reopened.is_null(),
            "glow_mobile_open must succeed after rejected oversized chapter"
        );
        unsafe { glow_mobile_close(reopened) };
        let core_store =
            Store::open(dir.path().to_path_buf()).expect("desktop Store::open must succeed");
        assert_eq!(core_store.state.books.len(), 1);
    }

    #[test]
    fn update_progress_rejects_non_finite_progress_and_invalid_cfi() {
        let dir = tempfile::tempdir().unwrap();
        let c_dir = CString::new(dir.path().to_string_lossy().as_ref()).unwrap();
        let handle = glow_mobile_open(c_dir.as_ptr());
        assert!(!handle.is_null());

        let cid = CString::new("taohuayuan").unwrap();
        let installed = take_json(glow_mobile_install_catalog_book(handle, cid.as_ptr()));
        let book_id = installed["data"]["book_id"].as_str().unwrap().to_owned();
        let c_bid = CString::new(book_id).unwrap();
        let c_cfi = CString::new("epubcfi(/6/2!/4/2,/1:0,/1:8)").unwrap();
        let c_chap = CString::new("第一章").unwrap();
        let before_state = fs::read(dir.path().join("state.json")).unwrap();

        for bad_progress in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.05, 1.05] {
            let resp = take_json(glow_mobile_update_progress(
                handle,
                c_bid.as_ptr(),
                c_cfi.as_ptr(),
                bad_progress,
                c_chap.as_ptr(),
            ));
            assert_eq!(
                resp["ok"], false,
                "invalid progress {bad_progress:?} must be rejected"
            );
        }

        let bad_cfi = CString::new("javascript:alert(1)").unwrap();
        let resp_cfi = take_json(glow_mobile_update_progress(
            handle,
            c_bid.as_ptr(),
            bad_cfi.as_ptr(),
            0.5,
            c_chap.as_ptr(),
        ));
        assert_eq!(resp_cfi["ok"], false, "invalid CFI must be rejected");

        assert_eq!(
            fs::read(dir.path().join("state.json")).unwrap(),
            before_state,
            "state.json must not be modified on invalid progress/CFI"
        );
        unsafe { glow_mobile_close(handle) };
    }

    #[test]
    fn validate_state_and_ffi_progress_validation_stay_in_sync() {
        let dir = tempfile::tempdir().unwrap();
        let c_dir = CString::new(dir.path().to_string_lossy().as_ref()).unwrap();
        let handle = glow_mobile_open(c_dir.as_ptr());
        assert!(!handle.is_null());

        let cid = CString::new("taohuayuan").unwrap();
        let installed = take_json(glow_mobile_install_catalog_book(handle, cid.as_ptr()));
        let book_id = installed["data"]["book_id"].as_str().unwrap().to_owned();
        let c_bid = CString::new(book_id.clone()).unwrap();

        let base_store = Store::open(dir.path().to_path_buf()).unwrap();
        let cases: Vec<(f32, &str, String)> = vec![
            (0.0, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "a".repeat(100)),
            (1.0, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "章".repeat(100)), // 100 chars, 300 bytes -> valid
            (0.5, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "a".repeat(101)),  // 101 chars -> invalid
            (0.5, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "章".repeat(101)), // 303 bytes -> invalid
            (0.5, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "📖".repeat(75)),  // 75 chars, 300 bytes -> valid
            (0.5, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "📖".repeat(76)), // 76 chars, 304 bytes -> invalid
            (f32::NAN, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "第一章".into()),
            (
                f32::INFINITY,
                "epubcfi(/6/2!/4/2,/1:0,/1:4)",
                "第一章".into(),
            ),
            (-0.01, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "第一章".into()),
            (1.01, "epubcfi(/6/2!/4/2,/1:0,/1:4)", "第一章".into()),
            (0.5, "invalid-cfi", "第一章".into()),
        ];

        for (prog, cfi, chapter) in cases {
            let mut candidate = base_store.state.clone();
            let b = candidate
                .books
                .iter_mut()
                .find(|b| b.id == book_id)
                .unwrap();
            b.progress = Some(prog);
            b.location = Some(Location {
                book_id: book_id.clone(),
                cfi: cfi.to_owned(),
            });
            b.chapter = Some(chapter.clone());
            let core_ok = Store::validate_state(&candidate).is_ok();

            let c_cfi = CString::new(cfi).unwrap();
            let c_ch = CString::new(chapter.as_str()).unwrap();
            let ffi_resp = take_json(glow_mobile_update_progress(
                handle,
                c_bid.as_ptr(),
                c_cfi.as_ptr(),
                prog,
                c_ch.as_ptr(),
            ));
            let ffi_ok = ffi_resp["ok"] == true;
            assert_eq!(
                core_ok,
                ffi_ok,
                "Store::validate_state and FFI disagreed on prog={prog:?} cfi={cfi:?} chapter_chars={} chapter_bytes={}",
                chapter.chars().count(),
                chapter.len()
            );
        }

        unsafe { glow_mobile_close(handle) };
    }

    #[test]
    fn mobile_ffi_respects_journal_privacy_lock_for_search_rediscovery_and_writes() {
        let dir = tempfile::tempdir().unwrap();
        {
            let mut store = Store::open(dir.path().to_path_buf()).unwrap();
            let book_id = store.install_catalog_book("taohuayuan").unwrap();
            store
                .add_highlight_styled(
                    &book_id,
                    "MOBILE_ALLOWED_HL 星河松风".into(),
                    "epubcfi(/6/2!/4/2,/1:0,/1:10)".into(),
                    Some("amber".into()),
                    None,
                )
                .unwrap();
            for i in 0..14 {
                store
                    .record(
                        "mood",
                        format!("MOBILE_LOCKED_JRN_{i:02} 星河松风 星河松风"),
                        Some("安静".into()),
                        EchoResult {
                            quotes: vec![],
                            reply: String::new(),
                            demo: false,
                        },
                        None,
                    )
                    .unwrap();
            }
            store.state.journal_locked = true;
            store.save().unwrap();
        }

        let path = CString::new(dir.path().to_string_lossy().as_ref()).unwrap();
        let handle = glow_mobile_open(path.as_ptr());
        assert!(!handle.is_null());

        let q = CString::new("星河松风").unwrap();
        let hits = take_json(glow_mobile_search_memories_json(handle, q.as_ptr(), 12));
        assert_eq!(hits["ok"], true);
        let arr = hits["data"].as_array().unwrap();
        assert!(!arr.is_empty());
        assert!(arr.iter().all(|h| h["kind"] != "journal"));
        assert!(arr.iter().any(|h| {
            h["excerpt"]
                .as_str()
                .unwrap_or("")
                .contains("MOBILE_ALLOWED_HL")
        }));

        let rediscovery = take_json(glow_mobile_daily_rediscovery_json(handle));
        assert_eq!(rediscovery["ok"], true);
        assert!(
            !rediscovery["data"]["quote"]
                .as_str()
                .unwrap_or("")
                .contains("MOBILE_LOCKED_JRN_")
        );

        let mood = CString::new("平静").unwrap();
        let note = CString::new("SHOULD_BE_BLOCKED").unwrap();
        let add_res = take_json(glow_mobile_add_journal_note(
            handle,
            mood.as_ptr(),
            note.as_ptr(),
        ));
        assert_eq!(add_res["ok"], false);

        unsafe { glow_mobile_close(handle) };
    }
}
