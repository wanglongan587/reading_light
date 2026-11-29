import Foundation
import GlowMobileFFI

// MARK: - Error & Envelope Types

public enum GlowMobileError: Error, LocalizedError {
    case openFailed(String)
    case closedHandle
    case nullResponse
    case invalidUtf8
    case coreError(String)
    case decodeError(String)

    public var errorDescription: String? {
        switch self {
        case .openFailed(let path): return "Failed to open Glow Reading store at \(path)"
        case .closedHandle: return "GlowMobileClient has already been closed"
        case .nullResponse: return "Native FFI returned a NULL string pointer"
        case .invalidUtf8: return "Native FFI returned invalid UTF-8"
        case .coreError(let msg): return msg
        case .decodeError(let msg): return "Failed to decode FFI payload: \(msg)"
        }
    }
}

private struct FfiEnvelope<T: Decodable>: Decodable {
    let ok: Bool
    let data: T?
    let error: String?
}

// MARK: - Domain Models (1:1 with glow_mobile.h / crates/mobile-ffi)

public struct GlowBookSummary: Codable, Identifiable, Sendable {
    public let id: String
    public let title: String
    public let author: String
    public let format: String
    public let status: String
    public let progress: Float?
    public let chapter: String?
    public let highlightsCount: Int
    public let tags: [String]

    enum CodingKeys: String, CodingKey {
        case id, title, author, format, status, progress, chapter, tags
        case highlightsCount = "highlights_count"
    }
}

public struct GlowInstallReceipt: Codable, Sendable {
    public let bookId: String
    enum CodingKeys: String, CodingKey {
        case bookId = "book_id"
    }
}

public struct GlowProgressReceipt: Codable, Sendable {
    public let bookId: String
    public let progress: Float
    enum CodingKeys: String, CodingKey {
        case bookId = "book_id"
        case progress
    }
}

public struct GlowTtsSegment: Codable, Identifiable, Sendable {
    public let index: Int
    public let chapterTitle: String
    public let text: String

    public var id: Int { index }

    enum CodingKeys: String, CodingKey {
        case index, text
        case chapterTitle = "chapter_title"
    }
}

public struct GlowTtsBatch: Codable, Sendable {
    public let bookId: String
    public let startIndex: Int
    public let segments: [GlowTtsSegment]

    enum CodingKeys: String, CodingKey {
        case bookId = "book_id"
        case startIndex = "start_index"
        case segments
    }
}

public struct GlowFootnote: Codable, Sendable {
    public let found: Bool
    public let headword: String?
    public let reading: String?
    public let brief: String?
    public let literaryNote: String?

    enum CodingKeys: String, CodingKey {
        case found, headword, reading, brief
        case literaryNote = "literary_note"
    }
}

public struct GlowJournalReceipt: Codable, Sendable {
    public let entryId: String
    public let createdAt: String

    enum CodingKeys: String, CodingKey {
        case entryId = "entry_id"
        case createdAt = "created_at"
    }
}

public struct GlowMemoryHit: Codable, Identifiable, Sendable {
    public let entryId: String
    public let kind: String
    public let bookId: String?
    public let bookTitle: String
    public let excerpt: String
    public let note: String?
    public let createdAt: String

    public var id: String { entryId }

    enum CodingKeys: String, CodingKey {
        case kind, excerpt, note
        case entryId = "entry_id"
        case bookId = "book_id"
        case bookTitle = "book_title"
        case createdAt = "created_at"
    }
}

public struct GlowDailyRediscovery: Codable, Sendable {
    public let available: Bool
    public let quote: String?
    public let source: String?
    public let note: String?
    public let createdAt: String?

    enum CodingKeys: String, CodingKey {
        case available, quote, source, note
        case createdAt = "created_at"
    }
}

public struct GlowRecoveryKey: Codable, Sendable {
    public let passphrase: String
}

public struct GlowEncryptedSnapshot: Codable, Sendable {
    public let envelope: String
}

public struct GlowMergeReport: Codable, Sendable {
    public let encrypted: Bool
    public let booksAdded: Int
    public let booksUpdated: Int
    public let highlightsMerged: Int
    public let journalAdded: Int
    public let summary: String

    enum CodingKeys: String, CodingKey {
        case encrypted, summary
        case booksAdded = "books_added"
        case booksUpdated = "books_updated"
        case highlightsMerged = "highlights_merged"
        case journalAdded = "journal_added"
    }
}

// MARK: - Thread-Safe Swift Companion Client

/// Thread-safe Swift wrapper over `GlowMobileHandle` (`libglow_mobile_ffi.a` / `.xcframework`).
/// Suitable for iOS Companion Apps, WidgetKit extensions, and CarPlay / Commute Audiobook playback.
public final class GlowMobileClient: @unchecked Sendable {
    private let lock = NSLock()
    private var handle: OpaquePointer?

    /// Opens or initializes a local Glow Reading data directory (e.g. App Group container URL).
    public init(dataDir: URL) throws {
        let path = dataDir.path
        let ptr = path.withCString { cPath in
            glow_mobile_open(cPath)
        }
        guard let valid = ptr else {
            throw GlowMobileError.openFailed(path)
        }
        self.handle = valid
    }

    deinit {
        close()
    }

    /// Flushes SQLite WAL state and releases the native handle. Safe to call multiple times.
    public func close() {
        lock.lock()
        defer { lock.unlock() }
        if let h = handle {
            glow_mobile_close(h)
            handle = nil
        }
    }

    // MARK: - Stateless Offline Utilities (No Handle Required)

    /// Instant offline lookup against the built-in 112-entry literary & philosophical dictionary.
    public static func lookupFootnote(selection: String) throws -> GlowFootnote {
        let ptr = selection.withCString { glow_mobile_lookup_footnote_json($0) }
        return try decodeAndFree(ptr, as: GlowFootnote.self)
    }

    /// Generates a 24-char CSPRNG E2EE recovery key (`GLOW-XXXX-XXXX-XXXX-XXXX`).
    public static func generateRecoveryKey() throws -> String {
        let ptr = glow_mobile_generate_recovery_key()
        return try decodeAndFree(ptr, as: GlowRecoveryKey.self).passphrase
    }

    // MARK: - Shelf, Progress & Commute Audiobook TTS

    public func listBooks() throws -> [GlowBookSummary] {
        try withHandle { h in
            try Self.decodeAndFree(glow_mobile_list_books_json(h), as: [GlowBookSummary].self)
        }
    }

    public func installCatalogBook(catalogId: String) throws -> String {
        try withHandle { h in
            let ptr = catalogId.withCString { glow_mobile_install_catalog_book(h, $0) }
            return try Self.decodeAndFree(ptr, as: GlowInstallReceipt.self).bookId
        }
    }

    public func updateProgress(
        bookId: String,
        cfi: String? = nil,
        progress: Float,
        chapter: String? = nil
    ) throws -> GlowProgressReceipt {
        try withHandle { h in
            let ptr: UnsafeMutablePointer<CChar>? = bookId.withCString { cBook in
                Self.withOptionalCString(cfi) { cCfi in
                    Self.withOptionalCString(chapter) { cChap in
                        glow_mobile_update_progress(h, cBook, cCfi, progress, cChap)
                    }
                }
            }
            return try Self.decodeAndFree(ptr, as: GlowProgressReceipt.self)
        }
    }

    public func ttsSegments(bookId: String, maxSegments: UInt32 = 40) throws -> GlowTtsBatch {
        try withHandle { h in
            let ptr = bookId.withCString { glow_mobile_tts_segments_json(h, $0, maxSegments) }
            return try Self.decodeAndFree(ptr, as: GlowTtsBatch.self)
        }
    }

    // MARK: - Journal, FTS5 Cross-Book Memory & WidgetKit Rediscovery

    public func addJournalNote(mood: String?, note: String) throws -> GlowJournalReceipt {
        try withHandle { h in
            let ptr: UnsafeMutablePointer<CChar>? = Self.withOptionalCString(mood) { cMood in
                note.withCString { cNote in
                    glow_mobile_add_journal_note(h, cMood, cNote)
                }
            }
            return try Self.decodeAndFree(ptr, as: GlowJournalReceipt.self)
        }
    }

    public func searchMemories(query: String, limit: UInt32 = 12) throws -> [GlowMemoryHit] {
        try withHandle { h in
            let ptr = query.withCString { glow_mobile_search_memories_json(h, $0, limit) }
            return try Self.decodeAndFree(ptr, as: [GlowMemoryHit].self)
        }
    }

    public func dailyRediscovery() throws -> GlowDailyRediscovery {
        try withHandle { h in
            try Self.decodeAndFree(
                glow_mobile_daily_rediscovery_json(h),
                as: GlowDailyRediscovery.self
            )
        }
    }

    // MARK: - Zero-Knowledge E2EE Sync & Sanitized Health Diagnostics

    public func exportE2eeSnapshot(passphrase: String) throws -> String {
        try withHandle { h in
            let ptr = passphrase.withCString { glow_mobile_export_e2ee_snapshot(h, $0) }
            return try Self.decodeAndFree(ptr, as: GlowEncryptedSnapshot.self).envelope
        }
    }

    public func mergeE2eeSnapshot(
        envelopeJson: String,
        passphrase: String?
    ) throws -> GlowMergeReport {
        try withHandle { h in
            let ptr: UnsafeMutablePointer<CChar>? = envelopeJson.withCString { cEnv in
                Self.withOptionalCString(passphrase) { cPass in
                    glow_mobile_merge_e2ee_snapshot(h, cEnv, cPass)
                }
            }
            return try Self.decodeAndFree(ptr, as: GlowMergeReport.self)
        }
    }

    /// Returns the raw sanitized diagnostics JSON object string (zero titles, notes, paths, or secrets).
    public func healthDiagnosticsJson() throws -> String {
        try withHandle { h in
            let raw = try Self.takeRawJsonAndFree(glow_mobile_health_json(h))
            guard let data = raw.data(using: .utf8),
                  let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let ok = obj["ok"] as? Bool else {
                throw GlowMobileError.decodeError("Malformed diagnostics envelope")
            }
            if !ok {
                throw GlowMobileError.coreError(obj["error"] as? String ?? "Unknown diagnostics error")
            }
            guard let payload = obj["data"],
                  let payloadData = try? JSONSerialization.data(withJSONObject: payload),
                  let payloadStr = String(data: payloadData, encoding: .utf8) else {
                throw GlowMobileError.decodeError("Missing diagnostics payload")
            }
            return payloadStr
        }
    }

    // MARK: - Internal Helpers

    private func withHandle<R>(_ body: (OpaquePointer) throws -> R) throws -> R {
        lock.lock()
        defer { lock.unlock() }
        guard let h = handle else {
            throw GlowMobileError.closedHandle
        }
        return try body(h)
    }

    private static func withOptionalCString<R>(
        _ value: String?,
        _ body: (UnsafePointer<CChar>?) -> R
    ) -> R {
        if let value {
            return value.withCString { body($0) }
        }
        return body(nil)
    }

    private static func takeRawJsonAndFree(_ ptr: UnsafeMutablePointer<CChar>?) throws -> String {
        guard let ptr else {
            throw GlowMobileError.nullResponse
        }
        defer { glow_mobile_free_string(ptr) }
        guard let str = String(validatingUTF8: ptr) else {
            throw GlowMobileError.invalidUtf8
        }
        return str
    }

    private static func decodeAndFree<T: Decodable>(
        _ ptr: UnsafeMutablePointer<CChar>?,
        as type: T.Type
    ) throws -> T {
        let raw = try takeRawJsonAndFree(ptr)
        guard let data = raw.data(using: .utf8) else {
            throw GlowMobileError.invalidUtf8
        }
        let envelope: FfiEnvelope<T>
        do {
            envelope = try JSONDecoder().decode(FfiEnvelope<T>.self, from: data)
        } catch {
            throw GlowMobileError.decodeError(error.localizedDescription)
        }
        if !envelope.ok {
            throw GlowMobileError.coreError(envelope.error ?? "Unknown Glow Mobile FFI error")
        }
        guard let payload = envelope.data else {
            throw GlowMobileError.decodeError("Envelope returned ok=true with null data")
        }
        return payload
    }
}
