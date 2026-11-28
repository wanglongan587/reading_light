#ifndef GLOW_MOBILE_H
#define GLOW_MOBILE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Opaque thread-safe handle to a local Glow Reading Store (SQLite + FTS5 + E2EE).
 * All JSON-returning functions allocate a UTF-8 C string envelope:
 *   {"ok": true,  "data": <payload>}
 *   {"ok": false, "error": "<human-readable message>"}
 * Callers MUST release every returned char* with glow_mobile_free_string().
 */
typedef struct GlowMobileHandle GlowMobileHandle;

/** Opens or initializes a local Glow Reading data directory. Returns NULL on failure. */
GlowMobileHandle* glow_mobile_open(const char* data_dir);

/** Flushes SQLite state and releases the opaque handle. Safe to call with NULL. */
void glow_mobile_close(GlowMobileHandle* handle);

/** Frees any UTF-8 string returned by glow_mobile_* functions. Safe to call with NULL. */
void glow_mobile_free_string(char* ptr);

/** Lists all books on the shelf (id, title, author, progress, chapter, status, highlights_count). */
char* glow_mobile_list_books_json(GlowMobileHandle* handle);

/** Installs a built-in Glow Public Classics catalog entry by ID and returns the new book_id. */
char* glow_mobile_install_catalog_book(GlowMobileHandle* handle, const char* catalog_id);

/** Updates reading progress, CFI position, and chapter title for a book (for bedtime resume). */
char* glow_mobile_update_progress(
    GlowMobileHandle* handle,
    const char* book_id,
    const char* cfi,
    float progress,
    const char* chapter
);

/** Extracts ordered audiobook TTS narration segments from the book's current reading position. */
char* glow_mobile_tts_segments_json(
    GlowMobileHandle* handle,
    const char* book_id,
    uint32_t max_segments
);

/** Performs an instant offline literary footnote lookup (no handle required). */
char* glow_mobile_lookup_footnote_json(const char* selection);

/** Appends a quick mood/voice-transcribed journal entry into SQLite + FTS5. */
char* glow_mobile_add_journal_note(
    GlowMobileHandle* handle,
    const char* mood,
    const char* note
);

/** Searches cross-book highlights & journal notes via local SQLite FTS5 (CJK Bigram + BM25). */
char* glow_mobile_search_memories_json(
    GlowMobileHandle* handle,
    const char* query,
    uint32_t limit
);

/** Returns a deterministic daily Cross-Time Rediscovery quote for iOS/Android Home Screen widgets. */
char* glow_mobile_daily_rediscovery_json(GlowMobileHandle* handle);

/** Generates a 24-char CSPRNG recovery passphrase (`GLOW-XXXX-XXXX-XXXX-XXXX`). */
char* glow_mobile_generate_recovery_key(void);

/** Exports the current store state as a Zero-Knowledge AES-256-GCM encrypted sync envelope JSON. */
char* glow_mobile_export_e2ee_snapshot(GlowMobileHandle* handle, const char* passphrase);

/** Decrypts and losslessly 3-way merges a remote E2EE (or legacy plain) sync snapshot into SQLite. */
char* glow_mobile_merge_e2ee_snapshot(
    GlowMobileHandle* handle,
    const char* envelope_json,
    const char* passphrase
);

/** Returns privacy-safe local SQLite/FTS5/storage health diagnostics JSON. */
char* glow_mobile_health_json(GlowMobileHandle* handle);

#ifdef __cplusplus
}
#endif

#endif /* GLOW_MOBILE_H */
