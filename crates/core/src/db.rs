use crate::model::{
    Book, Highlight, JournalEntry, ReadingSession, SessionBucket, SessionEntry, SessionWindow,
    State, format_ymd, parse_ymd, week_start, words_per_minute,
};
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::{collections::BTreeMap, path::Path};

const SCHEMA_VERSION: i64 = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryHit {
    pub entry_id: String,
    /// "highlight" | "journal"
    pub kind: String,
    pub book_id: Option<String>,
    pub book_title: String,
    pub excerpt: String,
    pub note: Option<String>,
    pub created_at: String,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlyReadingSummary {
    pub year_month: String,
    pub total_minutes: u32,
    pub active_days: usize,
    pub daily_minutes: Vec<(String, u32)>,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("无法打开本地 SQLite 数据库：{}", path.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", 5000_i64)?;
        let mut db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&mut self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS schema_meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS app_meta (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                state_header_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS books (
                id TEXT PRIMARY KEY,
                position INTEGER NOT NULL,
                title TEXT NOT NULL,
                author TEXT NOT NULL,
                format TEXT NOT NULL,
                imported_at TEXT NOT NULL,
                progress REAL,
                chapter TEXT,
                updated_at TEXT,
                book_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS highlights (
                id TEXT PRIMARY KEY,
                book_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                text TEXT NOT NULL,
                cfi TEXT NOT NULL,
                created_at TEXT NOT NULL,
                color TEXT,
                note TEXT,
                FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
            );
            CREATE INDEX IF NOT EXISTS idx_highlights_book ON highlights(book_id, position);

            CREATE TABLE IF NOT EXISTS journal_entries (
                id TEXT PRIMARY KEY,
                position INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                kind TEXT NOT NULL,
                input TEXT NOT NULL,
                mood TEXT,
                favorite INTEGER NOT NULL DEFAULT 0,
                entry_json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_journal_created ON journal_entries(position);

            CREATE TABLE IF NOT EXISTS reading_sessions (
                id TEXT PRIMARY KEY,
                book_id TEXT,
                date TEXT NOT NULL,
                minutes INTEGER NOT NULL,
                recorded_at TEXT NOT NULL,
                theme_id TEXT,
                words INTEGER NOT NULL DEFAULT 0,
                wpm INTEGER NOT NULL DEFAULT 0,
                start_cfi TEXT,
                end_cfi TEXT,
                start_chapter TEXT,
                end_chapter TEXT,
                source TEXT NOT NULL DEFAULT 'local',
                session_kind TEXT NOT NULL DEFAULT 'read'
            );
            CREATE INDEX IF NOT EXISTS idx_sessions_date ON reading_sessions(date);

            CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
                entry_id UNINDEXED,
                kind UNINDEXED,
                book_id UNINDEXED,
                book_title UNINDEXED,
                excerpt UNINDEXED,
                note UNINDEXED,
                created_at UNINDEXED,
                search_tokens,
                tokenize = 'unicode61'
            );
            ",
        )?;

        self.migrate_reading_sessions()?;

        self.conn.execute(
            "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )?;
        Ok(())
    }

    /// 旧库（schema v1）升级：为 `reading_sessions` 逐列补齐会话字段。
    /// 旧行靠 `DEFAULT` 取得默认值（字数/速度 0、来源 local、形态 read、位置为空），不丢行、不报错。
    fn migrate_reading_sessions(&self) -> Result<()> {
        let mut existing = std::collections::HashSet::new();
        {
            let mut stmt = self.conn.prepare("PRAGMA table_info(reading_sessions)")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
            for row in rows {
                existing.insert(row?);
            }
        }
        const ADDITIONS: &[(&str, &str)] = &[
            ("words", "INTEGER NOT NULL DEFAULT 0"),
            ("wpm", "INTEGER NOT NULL DEFAULT 0"),
            ("start_cfi", "TEXT"),
            ("end_cfi", "TEXT"),
            ("start_chapter", "TEXT"),
            ("end_chapter", "TEXT"),
            ("source", "TEXT NOT NULL DEFAULT 'local'"),
            ("session_kind", "TEXT NOT NULL DEFAULT 'read'"),
        ];
        for (name, decl) in ADDITIONS {
            if !existing.contains(*name) {
                self.conn.execute_batch(&format!(
                    "ALTER TABLE reading_sessions ADD COLUMN {name} {decl};"
                ))?;
            }
        }
        // 兼容手工改库或半途中断的升级：新列若存在 NULL，统一回落到默认值。
        self.conn.execute_batch(
            "UPDATE reading_sessions SET words = 0 WHERE words IS NULL;
             UPDATE reading_sessions SET wpm = 0 WHERE wpm IS NULL;
             UPDATE reading_sessions SET source = 'local' WHERE source IS NULL OR source = '';
             UPDATE reading_sessions SET session_kind = 'read' WHERE session_kind IS NULL OR session_kind = '';",
        )?;
        Ok(())
    }

    pub fn has_state(&self) -> Result<bool> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM app_meta WHERE id = 1", [], |row| {
                    row.get(0)
                })?;
        Ok(count > 0)
    }

    pub fn get_meta(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM schema_meta WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO schema_meta (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn load_state(&self) -> Result<Option<State>> {
        let header_json: Option<String> = self
            .conn
            .query_row(
                "SELECT state_header_json FROM app_meta WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let Some(header_json) = header_json else {
            return Ok(None);
        };

        let mut state: State =
            serde_json::from_str(&header_json).context("SQLite 中的应用配置数据无法解析")?;

        // Load books in display order
        let mut book_stmt = self
            .conn
            .prepare("SELECT book_json FROM books ORDER BY position ASC")?;
        let mut books = Vec::new();
        for row in book_stmt.query_map([], |row| row.get::<_, String>(0))? {
            let mut book: Book =
                serde_json::from_str(&row?).context("SQLite 中的书目记录无法解析")?;
            book.highlights.clear();
            books.push(book);
        }

        // Load highlights grouped by book_id
        let mut hl_stmt = self.conn.prepare(
            "SELECT id, book_id, text, cfi, created_at, color, note
             FROM highlights
             ORDER BY book_id ASC, position ASC",
        )?;
        let mut hl_by_book: BTreeMap<String, Vec<Highlight>> = BTreeMap::new();
        for row in hl_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(1)?,
                Highlight {
                    id: row.get(0)?,
                    text: row.get(2)?,
                    cfi: row.get(3)?,
                    created_at: row.get(4)?,
                    color: row.get(5)?,
                    note: row.get(6)?,
                },
            ))
        })? {
            let (book_id, hl) = row?;
            hl_by_book.entry(book_id).or_default().push(hl);
        }
        for book in &mut books {
            if let Some(list) = hl_by_book.remove(&book.id) {
                book.highlights = list;
            }
        }
        state.books = books;

        // Load journal entries in display order
        let mut j_stmt = self
            .conn
            .prepare("SELECT entry_json FROM journal_entries ORDER BY position ASC")?;
        let mut journal = Vec::new();
        for row in j_stmt.query_map([], |row| row.get::<_, String>(0))? {
            let entry: JournalEntry =
                serde_json::from_str(&row?).context("SQLite 中的手账记录无法解析")?;
            journal.push(entry);
        }
        state.journal = journal;

        // Load reading sessions history
        let mut s_stmt = self.conn.prepare(
            "SELECT id, book_id, date, minutes, recorded_at, theme_id, words, wpm,
                    start_cfi, end_cfi, start_chapter, end_chapter, source, session_kind
             FROM reading_sessions
             ORDER BY recorded_at ASC, id ASC",
        )?;
        let mut sessions = Vec::new();
        for row in s_stmt.query_map([], session_from_row)? {
            sessions.push(row?.normalized());
        }
        state.reading_sessions = sessions;

        Ok(Some(state))
    }

    pub fn save_state(&mut self, state: &State) -> Result<()> {
        let tx = self.conn.transaction()?;

        // Persist lightweight header (all settings/preferences/tombstones, without duplicating large arrays)
        let mut header = state.clone();
        header.books.clear();
        header.journal.clear();
        header.reading_sessions.clear();
        let header_json = serde_json::to_string(&header)?;
        let now_ts = crate::model::now();

        tx.execute(
            "INSERT OR REPLACE INTO app_meta (id, state_header_json, updated_at) VALUES (1, ?1, ?2)",
            params![header_json, now_ts],
        )?;

        tx.execute("DELETE FROM highlights", [])?;
        tx.execute("DELETE FROM books", [])?;
        tx.execute("DELETE FROM journal_entries", [])?;
        tx.execute("DELETE FROM reading_sessions", [])?;
        tx.execute("DELETE FROM memory_fts", [])?;

        {
            let mut book_ins = tx.prepare(
                "INSERT INTO books (id, position, title, author, format, imported_at, progress, chapter, updated_at, book_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            let mut hl_ins = tx.prepare(
                "INSERT INTO highlights (id, book_id, position, text, cfi, created_at, color, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut fts_ins = tx.prepare(
                "INSERT INTO memory_fts (entry_id, kind, book_id, book_title, excerpt, note, created_at, search_tokens)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;

            for (pos, book) in state.books.iter().enumerate() {
                let mut book_meta = book.clone();
                book_meta.highlights.clear();
                let book_json = serde_json::to_string(&book_meta)?;
                book_ins.execute(params![
                    book.id,
                    pos as i64,
                    book.title,
                    book.author,
                    book.format,
                    book.imported_at,
                    book.progress,
                    book.chapter,
                    book.updated_at,
                    book_json,
                ])?;

                for (hl_pos, hl) in book.highlights.iter().enumerate() {
                    hl_ins.execute(params![
                        hl.id,
                        book.id,
                        hl_pos as i64,
                        hl.text,
                        hl.cfi,
                        hl.created_at,
                        hl.color,
                        hl.note,
                    ])?;

                    let combined = format!(
                        "{} {} {}",
                        book.title,
                        hl.text,
                        hl.note.as_deref().unwrap_or_default()
                    );
                    fts_ins.execute(params![
                        hl.id,
                        "highlight",
                        book.id,
                        book.title,
                        hl.text,
                        hl.note,
                        hl.created_at,
                        tokenize_for_fts(&combined),
                    ])?;
                }
            }

            let mut j_ins = tx.prepare(
                "INSERT INTO journal_entries (id, position, created_at, kind, input, mood, favorite, entry_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for (pos, entry) in state.journal.iter().enumerate() {
                let entry_json = serde_json::to_string(entry)?;
                j_ins.execute(params![
                    entry.id,
                    pos as i64,
                    entry.created_at,
                    entry.kind,
                    entry.input,
                    entry.mood,
                    if entry.favorite { 1_i64 } else { 0_i64 },
                    entry_json,
                ])?;

                let book_id = entry.location.as_ref().map(|l| l.book_id.as_str());
                let book_title = book_id
                    .and_then(|bid| state.books.iter().find(|b| b.id == bid))
                    .map(|b| b.title.as_str())
                    .unwrap_or("微光手账");
                if let Some((fts_excerpt, fts_note, combined)) =
                    crate::echo::journal_fts_projection(entry, book_title)
                {
                    fts_ins.execute(params![
                        entry.id,
                        "journal",
                        book_id,
                        book_title,
                        fts_excerpt,
                        fts_note.as_deref(),
                        entry.created_at,
                        tokenize_for_fts(&combined),
                    ])?;
                }
            }

            let mut s_ins = tx.prepare(
                "INSERT INTO reading_sessions (id, book_id, date, minutes, recorded_at, theme_id,
                                               words, wpm, start_cfi, end_cfi, start_chapter, end_chapter,
                                               source, session_kind)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            )?;
            for session in &state.reading_sessions {
                let session = session.normalized();
                s_ins.execute(params![
                    session.id,
                    session.book_id,
                    session.date,
                    session.minutes,
                    session.recorded_at,
                    session.theme_id,
                    session.words,
                    session.wpm,
                    session.start_cfi,
                    session.end_cfi,
                    session.start_chapter,
                    session.end_chapter,
                    session.source,
                    session.session_kind,
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    /// Full-text search across personal highlights and journal entries via SQLite FTS5.
    /// Supports both CJK characters (1+ chars) and Latin/ASCII words with BM25 relevance ranking.
    pub fn search_memories(&self, query: &str, limit: usize) -> Result<Vec<MemoryHit>> {
        self.search_memories_filtered(query, limit, true)
    }

    /// Full-text search via SQLite FTS5 with lock-aware filtering applied BEFORE `LIMIT`.
    pub fn search_memories_filtered(
        &self,
        query: &str,
        limit: usize,
        include_journal: bool,
    ) -> Result<Vec<MemoryHit>> {
        let Some(fts_query) = build_fts_query(query) else {
            return Ok(vec![]);
        };
        let cap = limit.clamp(1, 50) as i64;
        let sql = if include_journal {
            "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
             FROM memory_fts
             WHERE memory_fts MATCH ?1
             ORDER BY rank ASC, created_at DESC
             LIMIT ?2"
        } else {
            "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
             FROM memory_fts
             WHERE memory_fts MATCH ?1 AND kind != 'journal'
             ORDER BY rank ASC, created_at DESC
             LIMIT ?2"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map(params![fts_query, cap], |row| {
            Ok(MemoryHit {
                entry_id: row.get(0)?,
                kind: row.get(1)?,
                book_id: row.get(2)?,
                book_title: row.get(3)?,
                excerpt: row.get(4)?,
                note: row.get(5)?,
                created_at: row.get(6)?,
                score: row.get(7)?,
            })
        })?;
        let mut hits = Vec::new();
        for row in rows {
            hits.push(row?);
        }
        Ok(hits)
    }

    /// Recalls top related past highlights & journal memories for a full reading passage
    /// using CJK 2-character phrase bigrams and significant Latin words ranked by BM25.
    pub fn recall_related_memories(&self, passage: &str, limit: usize) -> Result<Vec<MemoryHit>> {
        self.recall_related_memories_filtered(passage, limit, true, None)
    }

    /// Recalls related past highlights and (when unlocked) journal memories, pushing privacy-lock
    /// and same-book highlight exclusions into SQLite BEFORE `ORDER BY ... LIMIT`.
    pub fn recall_related_memories_filtered(
        &self,
        passage: &str,
        limit: usize,
        include_journal: bool,
        exclude_highlight_book_id: Option<&str>,
    ) -> Result<Vec<MemoryHit>> {
        let Some(fts_query) = build_related_fts_query(passage) else {
            return Ok(vec![]);
        };
        let cap = limit.clamp(1, 50) as i64;
        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<MemoryHit> {
            Ok(MemoryHit {
                entry_id: row.get(0)?,
                kind: row.get(1)?,
                book_id: row.get(2)?,
                book_title: row.get(3)?,
                excerpt: row.get(4)?,
                note: row.get(5)?,
                created_at: row.get(6)?,
                score: row.get(7)?,
            })
        };
        let mut hits = Vec::new();
        match (include_journal, exclude_highlight_book_id) {
            (true, None) => {
                let mut stmt = self.conn.prepare(
                    "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
                     FROM memory_fts
                     WHERE memory_fts MATCH ?1
                     ORDER BY rank ASC, created_at DESC
                     LIMIT ?2",
                )?;
                for row in stmt.query_map(params![fts_query, cap], map_row)? {
                    hits.push(row?);
                }
            }
            (false, None) => {
                let mut stmt = self.conn.prepare(
                    "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
                     FROM memory_fts
                     WHERE memory_fts MATCH ?1 AND kind != 'journal'
                     ORDER BY rank ASC, created_at DESC
                     LIMIT ?2",
                )?;
                for row in stmt.query_map(params![fts_query, cap], map_row)? {
                    hits.push(row?);
                }
            }
            (true, Some(book_id)) => {
                let mut stmt = self.conn.prepare(
                    "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
                     FROM memory_fts
                     WHERE memory_fts MATCH ?1 AND (kind != 'highlight' OR book_id IS NULL OR book_id != ?3)
                     ORDER BY rank ASC, created_at DESC
                     LIMIT ?2",
                )?;
                for row in stmt.query_map(params![fts_query, cap, book_id], map_row)? {
                    hits.push(row?);
                }
            }
            (false, Some(book_id)) => {
                let mut stmt = self.conn.prepare(
                    "SELECT entry_id, kind, book_id, book_title, excerpt, note, created_at, bm25(memory_fts) AS rank
                     FROM memory_fts
                     WHERE memory_fts MATCH ?1 AND kind != 'journal' AND (kind != 'highlight' OR book_id IS NULL OR book_id != ?3)
                     ORDER BY rank ASC, created_at DESC
                     LIMIT ?2",
                )?;
                for row in stmt.query_map(params![fts_query, cap, book_id], map_row)? {
                    hits.push(row?);
                }
            }
        }
        Ok(hits)
    }

    /// 本库里「尚未翻开」的示范书 id（DESIGN §3.1 v2.5）。
    /// 与 `journey::unopened_demo_book_ids` 同口径；`books.book_json` 不带划线，
    /// 划线用 `highlights` 表的计数补齐。解析不了的书按「已翻开」处理，不误删真实记录。
    fn unopened_demo_book_ids(&self) -> Result<std::collections::HashSet<String>> {
        let mut highlight_counts: std::collections::HashMap<String, i64> =
            std::collections::HashMap::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT book_id, COUNT(*) FROM highlights GROUP BY book_id")?;
            for row in stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })? {
                let (book_id, count) = row?;
                highlight_counts.insert(book_id, count);
            }
        }
        let mut ids = std::collections::HashSet::new();
        let mut stmt = self.conn.prepare("SELECT id, book_json FROM books")?;
        for row in stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })? {
            let (id, json) = row?;
            let Ok(book) = serde_json::from_str::<Book>(&json) else {
                continue;
            };
            let has_highlights = highlight_counts.get(&id).copied().unwrap_or(0) > 0;
            if crate::journey::demo_book_is_unopened_with(&book, has_highlights) {
                ids.insert(id);
            }
        }
        Ok(ids)
    }

    /// Aggregates reading sessions for a given `YYYY-MM` month for the anti-anxiety glow calendar.
    /// DESIGN §3.1 v2.5：尚未翻开的示范书不进月度静读日历；一旦翻开就按普通书计入。
    pub fn monthly_reading_summary(&self, year_month: &str) -> Result<MonthlyReadingSummary> {
        let prefix = format!("{year_month}-%");
        let unopened = self.unopened_demo_book_ids()?;
        let mut stmt = self.conn.prepare(
            "SELECT date, book_id, minutes
             FROM reading_sessions
             WHERE date LIKE ?1
             ORDER BY date ASC",
        )?;
        let mut daily: BTreeMap<String, u32> = BTreeMap::new();
        for row in stmt.query_map(params![prefix], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                session_u32(row, 2)?,
            ))
        })? {
            let (date, book_id, minutes) = row?;
            if book_id.as_deref().is_some_and(|id| unopened.contains(id)) {
                continue;
            }
            let entry = daily.entry(date).or_insert(0);
            *entry = entry.saturating_add(minutes);
        }
        let daily: Vec<(String, u32)> = daily.into_iter().filter(|(_, mins)| *mins > 0).collect();
        let total = daily
            .iter()
            .fold(0u32, |acc, (_, mins)| acc.saturating_add(*mins));
        Ok(MonthlyReadingSummary {
            year_month: year_month.to_owned(),
            total_minutes: total,
            active_days: daily.len(),
            daily_minutes: daily,
        })
    }

    /// 闭区间 `[from_date, to_date]`（`YYYY-MM-DD`，按会话的本地日历日）内的会话聚合：
    /// 逐次会话（起止章节/位置、时长、字数、速度）与日/周汇总。
    /// 不产出连续天数、目标或排名；`from_date > to_date` 时返回空窗口。
    pub fn session_window(&self, from_date: &str, to_date: &str) -> Result<SessionWindow> {
        let mut stmt = self.conn.prepare(
            "SELECT id, book_id, date, minutes, recorded_at, theme_id, words, wpm,
                    start_cfi, end_cfi, start_chapter, end_chapter, source, session_kind
             FROM reading_sessions
             WHERE date >= ?1 AND date <= ?2
             ORDER BY date ASC, recorded_at ASC, id ASC",
        )?;
        let mut sessions = Vec::new();
        let mut daily: BTreeMap<String, (usize, u64, u64)> = BTreeMap::new();
        let mut weekly: BTreeMap<String, (usize, u64, u64)> = BTreeMap::new();
        let mut total_minutes = 0u64;
        let mut total_words = 0u64;
        for row in stmt.query_map(params![from_date, to_date], session_from_row)? {
            let session = row?.normalized();
            let entry = SessionEntry::from(&session);
            let minutes = u64::from(entry.minutes);
            let words = u64::from(entry.words);
            total_minutes = total_minutes.saturating_add(minutes);
            total_words = total_words.saturating_add(words);
            for (map, key) in [
                (&mut daily, entry.date.clone()),
                (
                    &mut weekly,
                    parse_ymd(&entry.date)
                        .map(|date| format_ymd(week_start(date)))
                        .unwrap_or_else(|| entry.date.clone()),
                ),
            ] {
                let bucket = map.entry(key).or_insert((0, 0, 0));
                bucket.0 += 1;
                bucket.1 = bucket.1.saturating_add(minutes);
                bucket.2 = bucket.2.saturating_add(words);
            }
            sessions.push(entry);
        }
        let into_buckets = |map: BTreeMap<String, (usize, u64, u64)>| -> Vec<SessionBucket> {
            map.into_iter()
                .map(|(key, (count, minutes, words))| SessionBucket {
                    key,
                    sessions: count,
                    minutes,
                    words,
                    average_wpm: words_per_minute(words, minutes),
                })
                .collect()
        };
        Ok(SessionWindow {
            from: from_date.to_owned(),
            to: to_date.to_owned(),
            sessions,
            daily: into_buckets(daily),
            weekly: into_buckets(weekly),
            total_minutes,
            total_words,
            average_wpm: words_per_minute(total_words, total_minutes),
        })
    }

    pub fn integrity_check(&self) -> Result<bool> {
        let result: String = self
            .conn
            .query_row("PRAGMA quick_check", [], |row| row.get(0))?;
        Ok(result.eq_ignore_ascii_case("ok"))
    }

    pub fn journal_mode(&self) -> Result<String> {
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
        Ok(mode)
    }

    pub fn fts_row_count(&self) -> Result<usize> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM memory_fts", [], |row| row.get(0))?;
        Ok(count.max(0) as usize)
    }

    pub fn schema_version(&self) -> Result<String> {
        Ok(self
            .get_meta("schema_version")?
            .unwrap_or_else(|| SCHEMA_VERSION.to_string()))
    }

    pub fn optimize_and_rebuild_fts(&mut self, state: &State) -> Result<usize> {
        self.conn.execute_batch(
            "CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
                entry_id UNINDEXED,
                kind UNINDEXED,
                book_id UNINDEXED,
                book_title UNINDEXED,
                excerpt UNINDEXED,
                note UNINDEXED,
                created_at UNINDEXED,
                search_tokens,
                tokenize = 'unicode61'
            );",
        )?;
        self.save_state(state)?;
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        self.conn.execute_batch("VACUUM;")?;
        self.fts_row_count()
    }

    #[doc(hidden)]
    pub fn drop_memory_fts_table(&self) -> Result<()> {
        self.conn
            .execute_batch("DROP TABLE IF EXISTS memory_fts;")?;
        Ok(())
    }
}

/// 读取会话的整数字段：NULL / 负值 / 超界值都回落到安全范围，不让脏行阻断整库读取。
fn session_u32(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<u32> {
    let value: Option<i64> = row.get(index)?;
    Ok(value.unwrap_or(0).clamp(0, i64::from(u32::MAX)) as u32)
}

/// 统一的会话行映射（`load_state` 与 `session_window` 共用同一列序）。
fn session_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReadingSession> {
    Ok(ReadingSession {
        id: row.get(0)?,
        book_id: row.get(1)?,
        date: row.get(2)?,
        minutes: session_u32(row, 3)?,
        recorded_at: row.get(4)?,
        theme_id: row.get(5)?,
        words: session_u32(row, 6)?,
        wpm: session_u32(row, 7)?,
        start_cfi: row.get(8)?,
        end_cfi: row.get(9)?,
        start_chapter: row.get(10)?,
        end_chapter: row.get(11)?,
        source: row.get::<_, Option<String>>(12)?.unwrap_or_default(),
        session_kind: row.get::<_, Option<String>>(13)?.unwrap_or_default(),
    })
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0x3040..=0x30FF
            | 0xAC00..=0xD7AF
    )
}

/// Inserts spaces around CJK ideographs while preserving ASCII/Latin words so SQLite's
/// built-in `unicode61` FTS5 tokenizer matches Chinese phrases accurately with zero extensions.
pub(crate) fn tokenize_for_fts(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    let mut last_was_space = true;
    for ch in input.chars() {
        if is_cjk(ch) {
            if !last_was_space {
                out.push(' ');
            }
            out.push(ch);
            out.push(' ');
            last_was_space = true;
        } else if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            last_was_space = false;
        } else if !last_was_space {
            out.push(' ');
            last_was_space = true;
        }
    }
    out.trim().to_owned()
}

fn build_fts_query(raw: &str) -> Option<String> {
    let mut clauses = Vec::new();
    for segment in raw.split_whitespace() {
        let tokenized = tokenize_for_fts(segment);
        let parts: Vec<&str> = tokenized.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        if parts.len() == 1 {
            let clean = parts[0].replace('"', "");
            if !clean.is_empty() {
                clauses.push(format!("\"{clean}\""));
            }
        } else {
            let phrase = parts
                .iter()
                .map(|p| p.replace('"', ""))
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            if !phrase.is_empty() {
                clauses.push(format!("\"{phrase}\""));
            }
        }
    }
    if clauses.is_empty() {
        None
    } else {
        Some(clauses.join(" AND "))
    }
}

fn build_related_fts_query(passage: &str) -> Option<String> {
    const EN_STOP: &[&str] = &[
        "the", "and", "for", "with", "that", "this", "from", "have", "were", "been", "they",
        "their", "into", "when", "what", "will", "would", "there", "about", "which",
    ];
    let mut clauses: Vec<String> = Vec::new();
    let mut cjk_run: Vec<char> = Vec::new();
    let mut word_run = String::new();

    let flush_cjk = |run: &mut Vec<char>, out: &mut Vec<String>| {
        if run.len() >= 2 {
            for pair in run.windows(2) {
                let clause = format!("\"{} {}\"", pair[0], pair[1]);
                if !out.contains(&clause) {
                    out.push(clause);
                }
                if out.len() >= 18 {
                    break;
                }
            }
        }
        run.clear();
    };
    let flush_word = |run: &mut String, out: &mut Vec<String>| {
        if run.len() >= 4 && !EN_STOP.contains(&run.as_str()) {
            let clean = run.replace('"', "");
            let clause = format!("\"{clean}\"");
            if !out.contains(&clause) {
                out.push(clause);
            }
        }
        run.clear();
    };

    for ch in passage.chars() {
        if clauses.len() >= 18 {
            break;
        }
        if is_cjk(ch) {
            flush_word(&mut word_run, &mut clauses);
            cjk_run.push(ch);
        } else if ch.is_ascii_alphanumeric() {
            flush_cjk(&mut cjk_run, &mut clauses);
            word_run.push(ch.to_ascii_lowercase());
        } else {
            flush_cjk(&mut cjk_run, &mut clauses);
            flush_word(&mut word_run, &mut clauses);
        }
    }
    flush_cjk(&mut cjk_run, &mut clauses);
    flush_word(&mut word_run, &mut clauses);

    if clauses.is_empty() {
        build_fts_query(passage)
    } else {
        Some(clauses.join(" OR "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, date: &str, minutes: u32, words: u32, kind: &str) -> ReadingSession {
        ReadingSession {
            id: id.into(),
            book_id: Some("book-1".into()),
            date: date.into(),
            minutes,
            recorded_at: format!("{date}T21:00:00Z"),
            theme_id: None,
            words,
            wpm: words_per_minute(u64::from(words), u64::from(minutes)),
            start_cfi: Some("epubcfi(/6/2!/4/2/1:0)".into()),
            end_cfi: Some("epubcfi(/6/4!/4/2/1:0)".into()),
            start_chapter: Some("第一章".into()),
            end_chapter: Some("第二章".into()),
            source: "local".into(),
            session_kind: kind.into(),
        }
    }

    /// 建一个 schema v1 的旧库：`reading_sessions` 只有分钟级六列。
    fn legacy_v1_db(path: &Path) {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO schema_meta (key, value) VALUES ('schema_version', '1');
             CREATE TABLE reading_sessions (
                id TEXT PRIMARY KEY,
                book_id TEXT,
                date TEXT NOT NULL,
                minutes INTEGER NOT NULL,
                recorded_at TEXT NOT NULL,
                theme_id TEXT
             );
             INSERT INTO reading_sessions VALUES ('legacy-a', 'book-1', '2026-12-14', 25, '2026-12-14T21:00:00Z', 'forest');
             INSERT INTO reading_sessions VALUES ('legacy-b', NULL, '2026-12-20', 40, '2026-12-20T22:30:00Z', NULL);",
        )
        .unwrap();
    }

    #[test]
    fn legacy_v1_reading_sessions_upgrade_to_v2_without_losing_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("glow.db");
        legacy_v1_db(&path);

        let db = Database::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), "2");

        let window = db.session_window("2026-12-01", "2026-12-31").unwrap();
        assert_eq!(window.sessions.len(), 2);
        let first = &window.sessions[0];
        assert_eq!(first.id, "legacy-a");
        assert_eq!(first.book_id.as_deref(), Some("book-1"));
        assert_eq!(first.date, "2026-12-14");
        assert_eq!(first.minutes, 25);
        assert_eq!(first.recorded_at, "2026-12-14T21:00:00Z");
        assert_eq!(first.theme_id.as_deref(), Some("forest"));
        // 旧行补默认值：字数/速度为 0，位置为空，来源 local、形态 read。
        assert_eq!((first.words, first.wpm), (0, 0));
        assert_eq!(first.start_cfi, None);
        assert_eq!(first.end_cfi, None);
        assert_eq!(first.start_chapter, None);
        assert_eq!(first.end_chapter, None);
        assert_eq!(first.source, "local");
        assert_eq!(first.session_kind, "read");
        assert_eq!(window.sessions[1].book_id, None);
        assert_eq!(window.total_minutes, 65);
        assert_eq!(window.total_words, 0);
        assert_eq!(window.average_wpm, 0);

        // 迁移幂等：重复打开不报错、不丢行。
        drop(db);
        let reopened = Database::open(&path).unwrap();
        let again = reopened.session_window("2026-12-01", "2026-12-31").unwrap();
        assert_eq!(again.sessions.len(), 2);
        assert_eq!(again.sessions[1].minutes, 40);
    }

    #[test]
    fn session_window_aggregates_sessions_daily_and_weekly() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let state = State {
            reading_sessions: vec![
                session("s1", "2026-12-14", 30, 3000, "read"),
                session("s2", "2026-12-14", 15, 900, "listen"),
                session("s3", "2026-12-20", 45, 4500, "focus"),
                session("s4", "2026-12-21", 20, 2000, "read"),
                session("outside", "2026-12-05", 60, 6000, "read"),
            ],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        // 2026-12-14 是周一，2026-12-20 是同周周日，2026-12-21 属下一周。
        let window = db.session_window("2026-12-14", "2026-12-20").unwrap();
        assert_eq!(
            window
                .sessions
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            vec!["s1", "s2", "s3"]
        );
        assert_eq!(window.sessions[0].start_chapter.as_deref(), Some("第一章"));
        assert_eq!(window.sessions[0].end_chapter.as_deref(), Some("第二章"));
        assert_eq!(
            window.sessions[0].start_cfi.as_deref(),
            Some("epubcfi(/6/2!/4/2/1:0)")
        );
        assert_eq!(window.sessions[0].wpm, 100);
        assert_eq!(window.sessions[1].session_kind, "listen");
        assert_eq!(window.sessions[2].session_kind, "focus");

        assert_eq!(
            window.daily,
            vec![
                SessionBucket {
                    key: "2026-12-14".into(),
                    sessions: 2,
                    minutes: 45,
                    words: 3900,
                    average_wpm: 86,
                },
                SessionBucket {
                    key: "2026-12-20".into(),
                    sessions: 1,
                    minutes: 45,
                    words: 4500,
                    average_wpm: 100,
                },
            ]
        );
        assert_eq!(
            window.weekly,
            vec![SessionBucket {
                key: "2026-12-14".into(),
                sessions: 3,
                minutes: 90,
                words: 8400,
                average_wpm: 93,
            }]
        );
        assert_eq!(window.total_minutes, 90);
        assert_eq!(window.total_words, 8400);
        assert_eq!(window.average_wpm, 93);

        // 窗口边界是闭区间：2026-12-21 起属下一周，不再计入。
        let next_week = db.session_window("2026-12-21", "2026-12-27").unwrap();
        assert_eq!(next_week.sessions.len(), 1);
        assert_eq!(next_week.weekly[0].key, "2026-12-21");
        assert_eq!(next_week.total_minutes, 20);
    }

    #[test]
    fn session_window_handles_empty_db_and_boundary_sessions() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();

        // 空库：空窗口、零汇总，不报错。
        let empty = db.session_window("2026-12-01", "2026-12-31").unwrap();
        assert!(empty.sessions.is_empty());
        assert!(empty.daily.is_empty());
        assert!(empty.weekly.is_empty());
        assert_eq!(
            (empty.total_minutes, empty.total_words, empty.average_wpm),
            (0, 0, 0)
        );

        let state = State {
            reading_sessions: vec![
                // 跨天：23:50 开始、次日 00:20 结束，整段计入开始日，不拆分、不惩罚。
                ReadingSession {
                    recorded_at: "2026-12-15T00:20:00Z".into(),
                    ..session("cross-midnight", "2026-12-14", 30, 3000, "read")
                },
                // 0 字：速度为 0，不除零。
                session("zero-words", "2026-12-14", 10, 0, "listen"),
                // 超长会话：分钟与字数都顶到 u32 上限，汇总不溢出。
                session("marathon", "2026-12-15", u32::MAX, u32::MAX, "focus"),
                // 窗口外：边界日之前不入窗。
                session("before", "2026-12-13", 5, 500, "read"),
            ],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let window = db.session_window("2026-12-14", "2026-12-15").unwrap();
        // 同日按 recorded_at 排序：跨天会话的记录时间落在次日 UTC，因此排在 0 字会话之后。
        assert_eq!(
            window
                .sessions
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            vec!["zero-words", "cross-midnight", "marathon"]
        );
        assert_eq!(window.sessions[0].words, 0);
        assert_eq!(window.sessions[0].wpm, 0);
        assert_eq!(window.sessions[1].date, "2026-12-14");
        assert_eq!(window.sessions[1].recorded_at, "2026-12-15T00:20:00Z");
        assert_eq!(window.sessions[1].wpm, 100);
        assert_eq!(window.sessions[2].wpm, 1);

        assert_eq!(window.daily.len(), 2);
        assert_eq!(window.daily[0].key, "2026-12-14");
        assert_eq!(window.daily[0].sessions, 2);
        assert_eq!(window.daily[0].minutes, 40);
        assert_eq!(window.daily[0].words, 3000);
        assert_eq!(window.daily[0].average_wpm, 75);
        assert_eq!(window.daily[1].key, "2026-12-15");
        assert_eq!(window.daily[1].minutes, u64::from(u32::MAX));
        assert_eq!(window.daily[1].words, u64::from(u32::MAX));
        assert_eq!(window.total_minutes, u64::from(u32::MAX) + 40);
        assert_eq!(window.total_words, u64::from(u32::MAX) + 3000);

        // 起止倒置：空窗口而非报错。
        let inverted = db.session_window("2026-12-16", "2026-12-14").unwrap();
        assert!(inverted.sessions.is_empty());
        assert_eq!(inverted.total_minutes, 0);
    }

    /// 随程序附带的示范短篇（与 `journey::is_bundled_demo_book` 同口径）。
    fn demo_book(id: &str) -> Book {
        Book {
            id: id.into(),
            title: "在林间，慢慢来".into(),
            author: "微光阅读 · 原创示例".into(),
            format: "epub".into(),
            imported_at: "2026-12-01T00:00:00Z".into(),
            cover: None,
            location: None,
            bookmarks: vec![],
            highlights: vec![],
            progress: None,
            chapter: None,
            encoding: None,
            updated_at: None,
            companion: None,
            shelf_status: None,
            tags: vec![],
            finished_at: None,
            finish_letter: None,
            completion_ticket_no: None,
            total_reading_minutes: 0,
            source: None,
        }
    }

    fn own_book(id: &str) -> Book {
        Book {
            title: "自己的书".into(),
            author: "某位作者".into(),
            ..demo_book(id)
        }
    }

    fn session_on(id: &str, book_id: &str, date: &str, minutes: u32) -> ReadingSession {
        ReadingSession {
            id: id.into(),
            book_id: Some(book_id.into()),
            date: date.into(),
            minutes,
            recorded_at: format!("{date}T21:00:00Z"),
            ..session("unused", date, minutes, 0, "read")
        }
    }

    /// DESIGN §3.1 v2.5：尚未翻开的示范书不进月度静读日历。
    #[test]
    fn unopened_demo_book_sessions_stay_out_of_the_monthly_calendar() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let state = State {
            books: vec![demo_book("demo"), own_book("own")],
            reading_sessions: vec![
                session_on("demo-1", "demo", "2026-12-14", 25),
                session_on("own-1", "own", "2026-12-14", 30),
                session_on("demo-2", "demo", "2026-12-20", 40),
            ],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let monthly = db.monthly_reading_summary("2026-12").unwrap();
        assert_eq!(monthly.total_minutes, 30, "未翻开示范书的会话不得计入");
        assert_eq!(monthly.active_days, 1);
        assert_eq!(
            monthly.daily_minutes,
            vec![("2026-12-14".to_owned(), 30)],
            "只剩读者自己那本书的会话"
        );
    }

    /// 真正翻开之后（有真实阅读位置）照常计入。
    #[test]
    fn opened_demo_book_sessions_count_in_the_monthly_calendar() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let mut demo = demo_book("demo");
        demo.location = Some(crate::model::Location {
            book_id: "demo".into(),
            cfi: "epubcfi(/6/2!/4/6/1:0)".into(),
        });
        let state = State {
            books: vec![demo],
            reading_sessions: vec![
                session_on("demo-1", "demo", "2026-12-14", 25),
                session_on("demo-2", "demo", "2026-12-20", 40),
            ],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let monthly = db.monthly_reading_summary("2026-12").unwrap();
        assert_eq!(monthly.total_minutes, 65);
        assert_eq!(monthly.active_days, 2);
        assert_eq!(
            monthly.daily_minutes,
            vec![("2026-12-14".to_owned(), 25), ("2026-12-20".to_owned(), 40)]
        );
    }

    /// 划线存在 `highlights` 表里（不在 `book_json` 里）：示范书只要真划过线就算翻开了。
    #[test]
    fn demo_book_with_a_real_highlight_counts_as_opened_in_the_monthly_calendar() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let mut demo = demo_book("demo");
        demo.highlights = vec![Highlight {
            id: "h1".into(),
            text: "一句。".into(),
            cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
            created_at: "2026-12-14T09:00:00Z".into(),
            color: None,
            note: None,
        }];
        let state = State {
            books: vec![demo],
            reading_sessions: vec![session_on("demo-1", "demo", "2026-12-14", 25)],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let monthly = db.monthly_reading_summary("2026-12").unwrap();
        assert_eq!(monthly.total_minutes, 25, "真划过线的示范书照常计入");
        assert_eq!(monthly.active_days, 1);
    }

    /// 没有归属书的会话（`book_id` 为 NULL）与已删书留下的孤儿会话照常计入，不被误删。
    #[test]
    fn sessions_without_a_book_or_with_a_missing_book_still_count() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let state = State {
            books: vec![],
            reading_sessions: vec![
                ReadingSession {
                    book_id: None,
                    ..session_on("orphan", "gone", "2026-12-14", 20)
                },
                session_on("missing", "gone", "2026-12-15", 10),
            ],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let monthly = db.monthly_reading_summary("2026-12").unwrap();
        assert_eq!(monthly.total_minutes, 30);
        assert_eq!(monthly.active_days, 2);
    }

    #[test]
    fn unknown_session_source_and_kind_fall_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("glow.db")).unwrap();
        let state = State {
            reading_sessions: vec![ReadingSession {
                source: "wechat".into(),
                session_kind: "skim".into(),
                start_cfi: Some("not-a-cfi".into()),
                end_chapter: Some("章".repeat(400)),
                ..session("imported", "2026-12-14", 12, 1200, "read")
            }],
            ..State::default()
        };
        db.save_state(&state).unwrap();

        let window = db.session_window("2026-12-01", "2026-12-31").unwrap();
        let entry = &window.sessions[0];
        assert_eq!(entry.source, "local");
        assert_eq!(entry.session_kind, "read");
        assert_eq!(entry.start_cfi, None);
        assert_eq!(
            entry.end_chapter.as_deref().map(|c| c.chars().count()),
            Some(crate::model::MAX_CHAPTER_CHARS)
        );
        // 归一化不动字数、速度与日期。
        assert_eq!((entry.words, entry.wpm, entry.minutes), (1200, 100, 12));
    }
}
