package studio.glowreading.mobile

import com.sun.jna.Library
import com.sun.jna.Native
import com.sun.jna.Pointer
import org.json.JSONArray
import org.json.JSONObject
import java.io.Closeable

/**
 * Exception raised when `libglow_mobile_ffi.so` returns `{"ok": false, "error": "..."}`
 * or fails to initialize the local SQLite store.
 */
class GlowMobileException(message: String) : RuntimeException(message)

// MARK: - Domain Models (1:1 with glow_mobile.h / crates/mobile-ffi)

data class GlowBookSummary(
    val id: String,
    val title: String,
    val author: String,
    val format: String,
    val status: String,
    val progress: Float?,
    val chapter: String?,
    val highlightsCount: Int,
    val tags: List<String>,
)

data class GlowProgressReceipt(
    val bookId: String,
    val progress: Float,
)

data class GlowTtsSegment(
    val index: Int,
    val chapterTitle: String,
    val text: String,
)

data class GlowTtsBatch(
    val bookId: String,
    val startIndex: Int,
    val segments: List<GlowTtsSegment>,
)

data class GlowFootnote(
    val found: Boolean,
    val headword: String?,
    val reading: String?,
    val brief: String?,
    val literaryNote: String?,
)

data class GlowJournalReceipt(
    val entryId: String,
    val createdAt: String,
)

data class GlowMemoryHit(
    val entryId: String,
    val kind: String,
    val bookId: String?,
    val bookTitle: String,
    val excerpt: String,
    val note: String?,
    val createdAt: String,
)

data class GlowDailyRediscovery(
    val available: Boolean,
    val quote: String?,
    val source: String?,
    val note: String?,
    val createdAt: String?,
)

data class GlowMergeReport(
    val encrypted: Boolean,
    val booksAdded: Int,
    val booksUpdated: Int,
    val highlightsMerged: Int,
    val journalAdded: Int,
    val summary: String,
)

/**
 * Low-level JNA mapping to `libglow_mobile_ffi.so` (`crates/mobile-ffi/include/glow_mobile.h`).
 * Add `net.java.dev.jna:jna:5.15.0@aar` in Android `build.gradle.kts`.
 */
internal interface GlowMobileNative : Library {
    fun glow_mobile_open(dataDir: String): Pointer?
    fun glow_mobile_close(handle: Pointer?)
    fun glow_mobile_free_string(ptr: Pointer?)

    fun glow_mobile_list_books_json(handle: Pointer): Pointer?
    fun glow_mobile_install_catalog_book(handle: Pointer, catalogId: String): Pointer?
    fun glow_mobile_update_progress(
        handle: Pointer,
        bookId: String,
        cfi: String?,
        progress: Float,
        chapter: String?,
    ): Pointer?
    fun glow_mobile_tts_segments_json(
        handle: Pointer,
        bookId: String,
        maxSegments: Int,
    ): Pointer?
    fun glow_mobile_lookup_footnote_json(selection: String): Pointer?
    fun glow_mobile_add_journal_note(
        handle: Pointer,
        mood: String?,
        note: String,
    ): Pointer?
    fun glow_mobile_search_memories_json(
        handle: Pointer,
        query: String,
        limit: Int,
    ): Pointer?
    fun glow_mobile_daily_rediscovery_json(handle: Pointer): Pointer?
    fun glow_mobile_generate_recovery_key(): Pointer?
    fun glow_mobile_export_e2ee_snapshot(handle: Pointer, passphrase: String): Pointer?
    fun glow_mobile_merge_e2ee_snapshot(
        handle: Pointer,
        envelopeJson: String,
        passphrase: String?,
    ): Pointer?
    fun glow_mobile_health_json(handle: Pointer): Pointer?

    companion object {
        val INSTANCE: GlowMobileNative by lazy {
            Native.load("glow_mobile_ffi", GlowMobileNative::class.java)
        }
    }
}

/**
 * Thread-safe Kotlin companion wrapper over `GlowMobileHandle`.
 * Always call [close] (or use `.use { ... }`) to flush SQLite and release native memory.
 */
class GlowMobileClient(dataDir: String) : Closeable {
    private val lock = Any()
    private var handle: Pointer? = GlowMobileNative.INSTANCE.glow_mobile_open(dataDir)
        ?: throw GlowMobileException("Failed to open Glow Reading store at $dataDir")

    override fun close() {
        synchronized(lock) {
            val h = handle ?: return
            GlowMobileNative.INSTANCE.glow_mobile_close(h)
            handle = null
        }
    }

    // MARK: - Shelf, Progress & Commute Audiobook TTS

    fun listBooks(): List<GlowBookSummary> = withHandle { h ->
        val arr = unwrapDataArray(GlowMobileNative.INSTANCE.glow_mobile_list_books_json(h))
        buildList(arr.length()) {
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                val tagsJson = obj.optJSONArray("tags") ?: JSONArray()
                val tags = (0 until tagsJson.length()).map { tagsJson.getString(it) }
                add(
                    GlowBookSummary(
                        id = obj.getString("id"),
                        title = obj.getString("title"),
                        author = obj.getString("author"),
                        format = obj.getString("format"),
                        status = obj.getString("status"),
                        progress = if (obj.isNull("progress")) null else obj.getDouble("progress").toFloat(),
                        chapter = obj.optNullableString("chapter"),
                        highlightsCount = obj.optInt("highlights_count", 0),
                        tags = tags,
                    ),
                )
            }
        }
    }

    fun installCatalogBook(catalogId: String): String = withHandle { h ->
        val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_install_catalog_book(h, catalogId))
        obj.getString("book_id")
    }

    fun updateProgress(
        bookId: String,
        cfi: String? = null,
        progress: Float,
        chapter: String? = null,
    ): GlowProgressReceipt = withHandle { h ->
        val obj = unwrapDataObject(
            GlowMobileNative.INSTANCE.glow_mobile_update_progress(h, bookId, cfi, progress, chapter),
        )
        GlowProgressReceipt(
            bookId = obj.getString("book_id"),
            progress = obj.getDouble("progress").toFloat(),
        )
    }

    fun ttsSegments(bookId: String, maxSegments: Int = 40): GlowTtsBatch = withHandle { h ->
        val obj = unwrapDataObject(
            GlowMobileNative.INSTANCE.glow_mobile_tts_segments_json(h, bookId, maxSegments),
        )
        val segsArr = obj.optJSONArray("segments") ?: JSONArray()
        val segments = (0 until segsArr.length()).map { idx ->
            val item = segsArr.getJSONObject(idx)
            GlowTtsSegment(
                index = item.getInt("index"),
                chapterTitle = item.getString("chapter_title"),
                text = item.getString("text"),
            )
        }
        GlowTtsBatch(
            bookId = obj.getString("book_id"),
            startIndex = obj.getInt("start_index"),
            segments = segments,
        )
    }

    // MARK: - Journal, FTS5 Cross-Book Memory & Android Glance Widget

    fun addJournalNote(mood: String?, note: String): GlowJournalReceipt = withHandle { h ->
        val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_add_journal_note(h, mood, note))
        GlowJournalReceipt(
            entryId = obj.getString("entry_id"),
            createdAt = obj.getString("created_at"),
        )
    }

    fun searchMemories(query: String, limit: Int = 12): List<GlowMemoryHit> = withHandle { h ->
        val arr = unwrapDataArray(GlowMobileNative.INSTANCE.glow_mobile_search_memories_json(h, query, limit))
        (0 until arr.length()).map { i ->
            val obj = arr.getJSONObject(i)
            GlowMemoryHit(
                entryId = obj.getString("entry_id"),
                kind = obj.getString("kind"),
                bookId = obj.optNullableString("book_id"),
                bookTitle = obj.getString("book_title"),
                excerpt = obj.getString("excerpt"),
                note = obj.optNullableString("note"),
                createdAt = obj.getString("created_at"),
            )
        }
    }

    fun dailyRediscovery(): GlowDailyRediscovery = withHandle { h ->
        val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_daily_rediscovery_json(h))
        GlowDailyRediscovery(
            available = obj.optBoolean("available", false),
            quote = obj.optNullableString("quote"),
            source = obj.optNullableString("source"),
            note = obj.optNullableString("note"),
            createdAt = obj.optNullableString("created_at"),
        )
    }

    // MARK: - Zero-Knowledge E2EE Sync & Sanitized Health Diagnostics

    fun exportE2eeSnapshot(passphrase: String): String = withHandle { h ->
        val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_export_e2ee_snapshot(h, passphrase))
        obj.getString("envelope")
    }

    fun mergeE2eeSnapshot(envelopeJson: String, passphrase: String?): GlowMergeReport = withHandle { h ->
        val obj = unwrapDataObject(
            GlowMobileNative.INSTANCE.glow_mobile_merge_e2ee_snapshot(h, envelopeJson, passphrase),
        )
        GlowMergeReport(
            encrypted = obj.getBoolean("encrypted"),
            booksAdded = obj.getInt("books_added"),
            booksUpdated = obj.getInt("books_updated"),
            highlightsMerged = obj.getInt("highlights_merged"),
            journalAdded = obj.getInt("journal_added"),
            summary = obj.getString("summary"),
        )
    }

    fun healthDiagnosticsJson(): JSONObject = withHandle { h ->
        unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_health_json(h))
    }

    private fun <T> withHandle(block: (Pointer) -> T): T = synchronized(lock) {
        val h = handle ?: throw GlowMobileException("GlowMobileClient has already been closed")
        block(h)
    }

    companion object {
        /** Instant offline lookup against the 112-entry literary dictionary (no handle required). */
        fun lookupFootnote(selection: String): GlowFootnote {
            val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_lookup_footnote_json(selection))
            return GlowFootnote(
                found = obj.optBoolean("found", false),
                headword = obj.optNullableString("headword"),
                reading = obj.optNullableString("reading"),
                brief = obj.optNullableString("brief"),
                literaryNote = obj.optNullableString("literary_note"),
            )
        }

        /** Generates a 24-char CSPRNG E2EE recovery passphrase (`GLOW-XXXX-XXXX-XXXX-XXXX`). */
        fun generateRecoveryKey(): String {
            val obj = unwrapDataObject(GlowMobileNative.INSTANCE.glow_mobile_generate_recovery_key())
            return obj.getString("passphrase")
        }

        private fun takeEnvelope(ptr: Pointer?): JSONObject {
            if (ptr == null) {
                throw GlowMobileException("Native FFI returned NULL")
            }
            val raw = try {
                ptr.getString(0, "UTF-8")
            } finally {
                GlowMobileNative.INSTANCE.glow_mobile_free_string(ptr)
            }
            val envelope = JSONObject(raw)
            if (!envelope.optBoolean("ok", false)) {
                throw GlowMobileException(envelope.optString("error", "Unknown Glow Mobile FFI error"))
            }
            return envelope
        }

        private fun unwrapDataObject(ptr: Pointer?): JSONObject =
            takeEnvelope(ptr).getJSONObject("data")

        private fun unwrapDataArray(ptr: Pointer?): JSONArray =
            takeEnvelope(ptr).getJSONArray("data")

        private fun JSONObject.optNullableString(key: String): String? =
            if (isNull(key)) null else optString(key, null)
    }
}
