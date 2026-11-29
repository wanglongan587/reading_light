/// Dart / Flutter `dart:ffi` binding for `crates/mobile-ffi` (`include/glow_mobile.h`).
///
/// Requires Flutter's official `ffi` package (`dependencies: { ffi: ^2.1.3 }`)
/// for UTF-8 C-string conversion (`Utf8`, `toNativeUtf8`, `toDartString`).
import 'dart:convert';
import 'dart:ffi';
import 'dart:io';

import 'package:ffi/ffi.dart';

// MARK: - Native Opaque Handle & C Signatures

final class GlowMobileHandle extends Opaque {}

typedef _OpenNative = Pointer<GlowMobileHandle> Function(Pointer<Utf8>);
typedef _OpenDart = Pointer<GlowMobileHandle> Function(Pointer<Utf8>);

typedef _CloseNative = Void Function(Pointer<GlowMobileHandle>);
typedef _CloseDart = void Function(Pointer<GlowMobileHandle>);

typedef _FreeStringNative = Void Function(Pointer<Utf8>);
typedef _FreeStringDart = void Function(Pointer<Utf8>);

typedef _HandleOnlyNative = Pointer<Utf8> Function(Pointer<GlowMobileHandle>);
typedef _HandleOnlyDart = Pointer<Utf8> Function(Pointer<GlowMobileHandle>);

typedef _HandleStrNative = Pointer<Utf8> Function(Pointer<GlowMobileHandle>, Pointer<Utf8>);
typedef _HandleStrDart = Pointer<Utf8> Function(Pointer<GlowMobileHandle>, Pointer<Utf8>);

typedef _UpdateProgressNative = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  Pointer<Utf8>,
  Float,
  Pointer<Utf8>,
);
typedef _UpdateProgressDart = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  Pointer<Utf8>,
  double,
  Pointer<Utf8>,
);

typedef _HandleStrU32Native = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  Uint32,
);
typedef _HandleStrU32Dart = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  int,
);

typedef _StrOnlyNative = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _StrOnlyDart = Pointer<Utf8> Function(Pointer<Utf8>);

typedef _VoidStrNative = Pointer<Utf8> Function();
typedef _VoidStrDart = Pointer<Utf8> Function();

typedef _HandleTwoStrNative = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  Pointer<Utf8>,
);
typedef _HandleTwoStrDart = Pointer<Utf8> Function(
  Pointer<GlowMobileHandle>,
  Pointer<Utf8>,
  Pointer<Utf8>,
);

// MARK: - Error & Domain Models

class GlowMobileException implements Exception {
  final String message;
  const GlowMobileException(this.message);

  @override
  String toString() => 'GlowMobileException: $message';
}

class GlowBookSummary {
  final String id;
  final String title;
  final String author;
  final String format;
  final String status;
  final double? progress;
  final String? chapter;
  final int highlightsCount;
  final List<String> tags;

  const GlowBookSummary({
    required this.id,
    required this.title,
    required this.author,
    required this.format,
    required this.status,
    this.progress,
    this.chapter,
    required this.highlightsCount,
    required this.tags,
  });

  factory GlowBookSummary.fromJson(Map<String, dynamic> j) => GlowBookSummary(
        id: j['id'] as String,
        title: j['title'] as String,
        author: j['author'] as String,
        format: j['format'] as String,
        status: j['status'] as String,
        progress: (j['progress'] as num?)?.toDouble(),
        chapter: j['chapter'] as String?,
        highlightsCount: (j['highlights_count'] as num?)?.toInt() ?? 0,
        tags: (j['tags'] as List<dynamic>? ?? const []).cast<String>(),
      );
}

class GlowTtsSegment {
  final int index;
  final String chapterTitle;
  final String text;

  const GlowTtsSegment({
    required this.index,
    required this.chapterTitle,
    required this.text,
  });

  factory GlowTtsSegment.fromJson(Map<String, dynamic> j) => GlowTtsSegment(
        index: (j['index'] as num).toInt(),
        chapterTitle: j['chapter_title'] as String,
        text: j['text'] as String,
      );
}

class GlowTtsBatch {
  final String bookId;
  final int startIndex;
  final List<GlowTtsSegment> segments;

  const GlowTtsBatch({
    required this.bookId,
    required this.startIndex,
    required this.segments,
  });

  factory GlowTtsBatch.fromJson(Map<String, dynamic> j) => GlowTtsBatch(
        bookId: j['book_id'] as String,
        startIndex: (j['start_index'] as num).toInt(),
        segments: (j['segments'] as List<dynamic>)
            .map((e) => GlowTtsSegment.fromJson(e as Map<String, dynamic>))
            .toList(),
      );
}

class GlowFootnote {
  final bool found;
  final String? headword;
  final String? reading;
  final String? brief;
  final String? literaryNote;

  const GlowFootnote({
    required this.found,
    this.headword,
    this.reading,
    this.brief,
    this.literaryNote,
  });

  factory GlowFootnote.fromJson(Map<String, dynamic> j) => GlowFootnote(
        found: j['found'] as bool? ?? false,
        headword: j['headword'] as String?,
        reading: j['reading'] as String?,
        brief: j['brief'] as String?,
        literaryNote: j['literary_note'] as String?,
      );
}

class GlowMemoryHit {
  final String entryId;
  final String kind;
  final String? bookId;
  final String bookTitle;
  final String excerpt;
  final String? note;
  final String createdAt;

  const GlowMemoryHit({
    required this.entryId,
    required this.kind,
    this.bookId,
    required this.bookTitle,
    required this.excerpt,
    this.note,
    required this.createdAt,
  });

  factory GlowMemoryHit.fromJson(Map<String, dynamic> j) => GlowMemoryHit(
        entryId: j['entry_id'] as String,
        kind: j['kind'] as String,
        bookId: j['book_id'] as String?,
        bookTitle: j['book_title'] as String,
        excerpt: j['excerpt'] as String,
        note: j['note'] as String?,
        createdAt: j['created_at'] as String,
      );
}

class GlowDailyRediscovery {
  final bool available;
  final String? quote;
  final String? source;
  final String? note;
  final String? createdAt;

  const GlowDailyRediscovery({
    required this.available,
    this.quote,
    this.source,
    this.note,
    this.createdAt,
  });

  factory GlowDailyRediscovery.fromJson(Map<String, dynamic> j) =>
      GlowDailyRediscovery(
        available: j['available'] as bool? ?? false,
        quote: j['quote'] as String?,
        source: j['source'] as String?,
        note: j['note'] as String?,
        createdAt: j['created_at'] as String?,
      );
}

class GlowMergeReport {
  final bool encrypted;
  final int booksAdded;
  final int booksUpdated;
  final int highlightsMerged;
  final int journalAdded;
  final String summary;

  const GlowMergeReport({
    required this.encrypted,
    required this.booksAdded,
    required this.booksUpdated,
    required this.highlightsMerged,
    required this.journalAdded,
    required this.summary,
  });

  factory GlowMergeReport.fromJson(Map<String, dynamic> j) => GlowMergeReport(
        encrypted: j['encrypted'] as bool,
        booksAdded: (j['books_added'] as num).toInt(),
        booksUpdated: (j['books_updated'] as num).toInt(),
        highlightsMerged: (j['highlights_merged'] as num).toInt(),
        journalAdded: (j['journal_added'] as num).toInt(),
        summary: j['summary'] as String,
      );
}

// MARK: - Low-Level Native Loader & High-Level Flutter Client

class _GlowSymbols {
  final _OpenDart open;
  final _CloseDart close;
  final _FreeStringDart freeString;
  final _HandleOnlyDart listBooks;
  final _HandleStrDart installCatalogBook;
  final _UpdateProgressDart updateProgress;
  final _HandleStrU32Dart ttsSegments;
  final _StrOnlyDart lookupFootnote;
  final _HandleTwoStrDart addJournalNote;
  final _HandleStrU32Dart searchMemories;
  final _HandleOnlyDart dailyRediscovery;
  final _VoidStrDart generateRecoveryKey;
  final _HandleStrDart exportE2eeSnapshot;
  final _HandleTwoStrDart mergeE2eeSnapshot;
  final _HandleOnlyDart health;

  _GlowSymbols(DynamicLibrary lib)
      : open = lib.lookupFunction<_OpenNative, _OpenDart>('glow_mobile_open'),
        close = lib.lookupFunction<_CloseNative, _CloseDart>('glow_mobile_close'),
        freeString = lib.lookupFunction<_FreeStringNative, _FreeStringDart>(
            'glow_mobile_free_string'),
        listBooks = lib.lookupFunction<_HandleOnlyNative, _HandleOnlyDart>(
            'glow_mobile_list_books_json'),
        installCatalogBook = lib.lookupFunction<_HandleStrNative, _HandleStrDart>(
            'glow_mobile_install_catalog_book'),
        updateProgress = lib.lookupFunction<_UpdateProgressNative, _UpdateProgressDart>(
            'glow_mobile_update_progress'),
        ttsSegments = lib.lookupFunction<_HandleStrU32Native, _HandleStrU32Dart>(
            'glow_mobile_tts_segments_json'),
        lookupFootnote = lib.lookupFunction<_StrOnlyNative, _StrOnlyDart>(
            'glow_mobile_lookup_footnote_json'),
        addJournalNote = lib.lookupFunction<_HandleTwoStrNative, _HandleTwoStrDart>(
            'glow_mobile_add_journal_note'),
        searchMemories = lib.lookupFunction<_HandleStrU32Native, _HandleStrU32Dart>(
            'glow_mobile_search_memories_json'),
        dailyRediscovery = lib.lookupFunction<_HandleOnlyNative, _HandleOnlyDart>(
            'glow_mobile_daily_rediscovery_json'),
        generateRecoveryKey = lib.lookupFunction<_VoidStrNative, _VoidStrDart>(
            'glow_mobile_generate_recovery_key'),
        exportE2eeSnapshot = lib.lookupFunction<_HandleStrNative, _HandleStrDart>(
            'glow_mobile_export_e2ee_snapshot'),
        mergeE2eeSnapshot = lib.lookupFunction<_HandleTwoStrNative, _HandleTwoStrDart>(
            'glow_mobile_merge_e2ee_snapshot'),
        health = lib.lookupFunction<_HandleOnlyNative, _HandleOnlyDart>(
            'glow_mobile_health_json');

  static DynamicLibrary loadDefaultLibrary() {
    if (Platform.isIOS) return DynamicLibrary.process();
    if (Platform.isMacOS) return DynamicLibrary.open('libglow_mobile_ffi.dylib');
    if (Platform.isWindows) return DynamicLibrary.open('glow_mobile_ffi.dll');
    return DynamicLibrary.open('libglow_mobile_ffi.so');
  }
}

/// High-level Flutter / Dart FFI client wrapping `GlowMobileHandle`.
class GlowMobileClient {
  static final _GlowSymbols _defaultSymbols =
      _GlowSymbols(_GlowSymbols.loadDefaultLibrary());

  final _GlowSymbols _sym;
  Pointer<GlowMobileHandle>? _handle;

  GlowMobileClient._(this._sym, Pointer<GlowMobileHandle> handle) : _handle = handle;

  /// Opens or initializes a local Glow Reading store at [dataDir].
  factory GlowMobileClient.open(String dataDir, {DynamicLibrary? library}) {
    final sym = library != null ? _GlowSymbols(library) : _defaultSymbols;
    final cDir = dataDir.toNativeUtf8();
    try {
      final h = sym.open(cDir);
      if (h == nullptr) {
        throw GlowMobileException('Failed to open Glow Reading store at $dataDir');
      }
      return GlowMobileClient._(sym, h);
    } finally {
      calloc.free(cDir);
    }
  }

  /// Flushes SQLite and releases the native handle. Safe to call repeatedly.
  void dispose() {
    final h = _handle;
    if (h != null && h != nullptr) {
      _sym.close(h);
      _handle = null;
    }
  }

  // MARK: - Stateless Offline Helpers

  static GlowFootnote lookupFootnote(String selection, {DynamicLibrary? library}) {
    final sym = library != null ? _GlowSymbols(library) : _defaultSymbols;
    final cSel = selection.toNativeUtf8();
    try {
      final data = _unwrap(sym, sym.lookupFootnote(cSel)) as Map<String, dynamic>;
      return GlowFootnote.fromJson(data);
    } finally {
      calloc.free(cSel);
    }
  }

  static String generateRecoveryKey({DynamicLibrary? library}) {
    final sym = library != null ? _GlowSymbols(library) : _defaultSymbols;
    final data = _unwrap(sym, sym.generateRecoveryKey()) as Map<String, dynamic>;
    return data['passphrase'] as String;
  }

  // MARK: - Shelf, Progress & Commute Audiobook TTS

  List<GlowBookSummary> listBooks() {
    final h = _requireHandle();
    final list = _unwrap(_sym, _sym.listBooks(h)) as List<dynamic>;
    return list
        .map((e) => GlowBookSummary.fromJson(e as Map<String, dynamic>))
        .toList();
  }

  String installCatalogBook(String catalogId) {
    final h = _requireHandle();
    final cId = catalogId.toNativeUtf8();
    try {
      final data = _unwrap(_sym, _sym.installCatalogBook(h, cId)) as Map<String, dynamic>;
      return data['book_id'] as String;
    } finally {
      calloc.free(cId);
    }
  }

  double updateProgress({
    required String bookId,
    String? cfi,
    required double progress,
    String? chapter,
  }) {
    final h = _requireHandle();
    final cBook = bookId.toNativeUtf8();
    final cCfi = cfi != null ? cfi.toNativeUtf8() : nullptr;
    final cChap = chapter != null ? chapter.toNativeUtf8() : nullptr;
    try {
      final data = _unwrap(
        _sym,
        _sym.updateProgress(h, cBook, cCfi, progress, cChap),
      ) as Map<String, dynamic>;
      return (data['progress'] as num).toDouble();
    } finally {
      calloc.free(cBook);
      if (cCfi != nullptr) calloc.free(cCfi);
      if (cChap != nullptr) calloc.free(cChap);
    }
  }

  GlowTtsBatch ttsSegments(String bookId, {int maxSegments = 40}) {
    final h = _requireHandle();
    final cBook = bookId.toNativeUtf8();
    try {
      final data =
          _unwrap(_sym, _sym.ttsSegments(h, cBook, maxSegments)) as Map<String, dynamic>;
      return GlowTtsBatch.fromJson(data);
    } finally {
      calloc.free(cBook);
    }
  }

  // MARK: - Journal, FTS5 Cross-Book Memory & Home-Screen Widget

  Map<String, String> addJournalNote({String? mood, required String note}) {
    final h = _requireHandle();
    final cMood = mood != null ? mood.toNativeUtf8() : nullptr;
    final cNote = note.toNativeUtf8();
    try {
      final data =
          _unwrap(_sym, _sym.addJournalNote(h, cMood, cNote)) as Map<String, dynamic>;
      return {
        'entry_id': data['entry_id'] as String,
        'created_at': data['created_at'] as String,
      };
    } finally {
      if (cMood != nullptr) calloc.free(cMood);
      calloc.free(cNote);
    }
  }

  List<GlowMemoryHit> searchMemories(String query, {int limit = 12}) {
    final h = _requireHandle();
    final cQuery = query.toNativeUtf8();
    try {
      final list = _unwrap(_sym, _sym.searchMemories(h, cQuery, limit)) as List<dynamic>;
      return list
          .map((e) => GlowMemoryHit.fromJson(e as Map<String, dynamic>))
          .toList();
    } finally {
      calloc.free(cQuery);
    }
  }

  GlowDailyRediscovery dailyRediscovery() {
    final h = _requireHandle();
    final data = _unwrap(_sym, _sym.dailyRediscovery(h)) as Map<String, dynamic>;
    return GlowDailyRediscovery.fromJson(data);
  }

  // MARK: - Zero-Knowledge E2EE Sync & Health Diagnostics

  String exportE2eeSnapshot(String passphrase) {
    final h = _requireHandle();
    final cPass = passphrase.toNativeUtf8();
    try {
      final data =
          _unwrap(_sym, _sym.exportE2eeSnapshot(h, cPass)) as Map<String, dynamic>;
      return data['envelope'] as String;
    } finally {
      calloc.free(cPass);
    }
  }

  GlowMergeReport mergeE2eeSnapshot(String envelopeJson, {String? passphrase}) {
    final h = _requireHandle();
    final cEnv = envelopeJson.toNativeUtf8();
    final cPass = passphrase != null ? passphrase.toNativeUtf8() : nullptr;
    try {
      final data =
          _unwrap(_sym, _sym.mergeE2eeSnapshot(h, cEnv, cPass)) as Map<String, dynamic>;
      return GlowMergeReport.fromJson(data);
    } finally {
      calloc.free(cEnv);
      if (cPass != nullptr) calloc.free(cPass);
    }
  }

  Map<String, dynamic> healthDiagnostics() {
    final h = _requireHandle();
    return _unwrap(_sym, _sym.health(h)) as Map<String, dynamic>;
  }

  // MARK: - Internal Helpers

  Pointer<GlowMobileHandle> _requireHandle() {
    final h = _handle;
    if (h == null || h == nullptr) {
      throw const GlowMobileException('GlowMobileClient has already been disposed');
    }
    return h;
  }

  static dynamic _unwrap(_GlowSymbols sym, Pointer<Utf8> ptr) {
    if (ptr == nullptr) {
      throw const GlowMobileException('Native FFI returned NULL');
    }
    final raw = ptr.toDartString();
    sym.freeString(ptr);
    final envelope = jsonDecode(raw) as Map<String, dynamic>;
    if (envelope['ok'] != true) {
      throw GlowMobileException(
        envelope['error'] as String? ?? 'Unknown Glow Mobile FFI error',
      );
    }
    return envelope['data'];
  }
}
