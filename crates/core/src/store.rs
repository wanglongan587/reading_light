use crate::{
    db::{Database, MemoryHit, MonthlyReadingSummary},
    model::*,
};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const CURRENT_STATE_VERSION: u32 = 2;
const META_SNAPSHOT_SHA256: &str = "last_snapshot_sha256";

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub struct Store {
    pub root: PathBuf,
    pub state: State,
    db: Mutex<Database>,
}

/// 规范化 OPDS 书源的「额外下载主机」：去空白、小写、去重、丢弃空项。
///
/// 只接受主机名字符集（与 [`crate::netguard::parse_remote_url`] 的主机规则一致），
/// 不允许带协议、路径或凭据。
fn normalize_extra_download_hosts(hosts: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for raw in hosts {
        let host = raw.trim().to_ascii_lowercase();
        if host.is_empty() {
            continue;
        }
        ensure!(
            host.chars().all(|c| c.is_ascii_alphanumeric()
                || c == '.'
                || c == '-'
                || c == '_'
                || c == ':'),
            "额外下载主机「{raw}」不是合法的主机名（请只填写主机名，不要带协议、路径或端口以外的字符）"
        );
        if !out.iter().any(|existing| existing == &host) {
            out.push(host);
        }
    }
    Ok(out)
}

impl Store {
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("books"))?;
        fs::create_dir_all(root.join("themes"))?;

        let db_path = root.join("glow.db");
        let json_path = root.join("state.json");
        let mut db = Database::open(&db_path)?;

        let db_has_state = db.has_state()?;
        let last_hash = db.get_meta(META_SNAPSHOT_SHA256)?;
        let json_bytes = if json_path.exists() {
            Some(fs::read(&json_path).context("本地数据无法读取；原文件已保留，请先备份后修复。")?)
        } else {
            None
        };

        let mut migrated_from_json = false;
        let mut state: State = match (db_has_state, json_bytes.as_deref()) {
            (true, Some(bytes)) if last_hash.as_deref() == Some(sha256_hex(bytes).as_str()) => {
                db.load_state()?.unwrap_or_default()
            }
            (true, None) => db.load_state()?.unwrap_or_default(),
            (_, Some(bytes)) => {
                // Either migrating legacy state.json -> glow.db, or state.json was edited externally.
                migrated_from_json = !db_has_state;
                serde_json::from_slice(bytes)
                    .context("本地数据无法读取；原文件已保留，请先备份后修复。")?
            }
            (false, None) => State::default(),
        };

        let is_legacy_forest = state.theme.id == "forest"
            && ((state.theme.background.eq_ignore_ascii_case("#E8EDE6")
                && state.theme.paper.eq_ignore_ascii_case("#FAF7EE")
                && state.theme.accent.eq_ignore_ascii_case("#3B664C"))
                || (state.theme.background.eq_ignore_ascii_case("#EDEEE5")
                    && state.theme.paper.eq_ignore_ascii_case("#FAF6EA")
                    && state.theme.accent.eq_ignore_ascii_case("#536A49")));
        if is_legacy_forest {
            let refreshed = Theme::default();
            state.theme.background = refreshed.background;
            state.theme.paper = refreshed.paper;
            state.theme.text = refreshed.text;
            state.theme.muted = refreshed.muted;
            state.theme.accent = refreshed.accent;
        }
        migrate_legacy_theme_name(&mut state.theme);
        for custom in &mut state.custom_themes {
            migrate_legacy_theme_name(custom);
        }

        let pre_repair_bytes = if Self::needs_recoverable_repair(&state) {
            Some(match json_bytes.as_deref() {
                Some(bytes) => bytes.to_vec(),
                None => serde_json::to_vec_pretty(&state).unwrap_or_default(),
            })
        } else {
            None
        };
        let repaired = Self::repair_recoverable_state(&mut state);

        state.radio.visual = state.radio.visual.sanitized();
        for slot in &mut state.radio.visual_slots {
            *slot = slot.sanitized();
        }
        state.radio.visual_slots.truncate(3);
        for session in &mut state.reading_sessions {
            *session = session.normalized();
        }
        if state.version == 1 {
            state.version = CURRENT_STATE_VERSION;
        }

        Self::validate_state(&state)?;

        if repaired {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let mut backup = root.join(format!("state.json.recovered-{ts}"));
            let mut suffix = 1u32;
            while backup.exists() {
                backup = root.join(format!("state.json.recovered-{ts}-{suffix}"));
                suffix += 1;
            }
            if let Some(raw) = pre_repair_bytes.as_deref() {
                let _ = atomic_write(&backup, raw);
            }
            let repaired_bytes = serde_json::to_vec_pretty(&state)?;
            atomic_write(&json_path, &repaired_bytes)?;
            db.save_state(&state)?;
            db.set_meta(META_SNAPSHOT_SHA256, &sha256_hex(&repaired_bytes))?;
        } else {
            if migrated_from_json {
                let backup = root.join("state.json.v1.bak");
                if !backup.exists()
                    && let Some(bytes) = json_bytes.as_deref()
                {
                    let _ = atomic_write(&backup, bytes);
                }
            }
            if !db_has_state || json_bytes.is_some() {
                db.save_state(&state)?;
                if let Some(bytes) = json_bytes.as_deref() {
                    db.set_meta(META_SNAPSHOT_SHA256, &sha256_hex(bytes))?;
                }
            }
        }

        Ok(Self {
            root,
            state,
            db: Mutex::new(db),
        })
    }

    fn is_recoverable_empty_online_station(station: &CustomRadioStation) -> bool {
        station.kind == "online" && station.stream_url.trim().is_empty()
    }

    fn needs_recoverable_repair(state: &State) -> bool {
        state
            .radio
            .custom_stations
            .iter()
            .any(Self::is_recoverable_empty_online_station)
            || state.books.iter().any(|book| {
                book.chapter
                    .as_deref()
                    .is_some_and(|ch| !crate::model::valid_chapter(ch))
                    || book
                        .progress
                        .is_some_and(|p| !crate::model::valid_progress(p))
                    || book
                        .location
                        .as_ref()
                        .is_some_and(|loc| !crate::model::valid_cfi(&loc.cfi))
            })
    }

    fn repair_recoverable_state(state: &mut State) -> bool {
        let mut repaired = false;
        let before_stations = state.radio.custom_stations.len();
        state
            .radio
            .custom_stations
            .retain(|st| !Self::is_recoverable_empty_online_station(st));
        if state.radio.custom_stations.len() != before_stations {
            repaired = true;
        }
        for book in &mut state.books {
            if let Some(ch) = book.chapter.as_deref()
                && !crate::model::valid_chapter(ch)
            {
                book.chapter = Some(crate::model::truncate_chapter(ch));
                repaired = true;
            }
            if let Some(p) = book.progress
                && !crate::model::valid_progress(p)
            {
                book.progress = if p.is_finite() {
                    Some(p.clamp(0.0, 1.0))
                } else {
                    None
                };
                repaired = true;
            }
            if let Some(loc) = &book.location
                && !crate::model::valid_cfi(&loc.cfi)
            {
                book.location = None;
                repaired = true;
            }
        }
        repaired
    }

    pub fn validate_state(state: &State) -> Result<()> {
        ensure!(
            (1..=CURRENT_STATE_VERSION).contains(&state.version),
            "不支持的本地数据版本"
        );
        ensure!(
            state
                .soundscape_preset
                .as_deref()
                .is_none_or(crate::model::valid_soundscape_preset),
            "声景频道设置损坏"
        );
        ensure!(
            crate::model::valid_radio_lamp_color(&state.radio.lamp_color)
                && crate::model::valid_radio_lamp_mode(&state.radio.lamp_mode)
                && (0.05..=1.0).contains(&state.radio.volume),
            "深夜电台设置损坏"
        );
        ensure!(state.radio.visual.is_valid(), "深夜电台视觉舞台设置损坏");
        ensure!(
            state.radio.visual_slots.len() <= 3
                && state
                    .radio
                    .visual_slots
                    .iter()
                    .all(RadioVisualSlot::is_valid),
            "深夜电台视觉预设槽位损坏"
        );
        ensure!(
            state
                .radio
                .custom_bg_file
                .as_deref()
                .is_none_or(crate::model::valid_radio_bg_file),
            "深夜电台自定义背景文件名无效"
        );
        for station in &state.radio.custom_stations {
            ensure!(
                crate::model::valid_custom_radio_station(station),
                "自定义电台配置损坏"
            );
        }
        ensure!(
            state
                .reader_font_size
                .is_none_or(|value| (14.0..=36.0).contains(&value))
                && state
                    .reader_line_height
                    .is_none_or(|value| (1.3..=2.6).contains(&value))
                && state
                    .reader_width
                    .is_none_or(|value| (400..=1100).contains(&value)),
            "阅读排版设置损坏"
        );
        crate::theme::validate(&state.theme)?;
        for theme in &state.custom_themes {
            crate::theme::validate(theme)?;
        }
        for book in &state.books {
            ensure!(
                book.id.len() == 64 && book.id.chars().all(|c| c.is_ascii_hexdigit()),
                "书籍标识损坏"
            );
            if let Some(cover) = &book.cover {
                ensure!(crate::library::safe_path(cover), "封面路径损坏");
            }
            crate::model::validate_book_progress_fields(
                book.progress,
                book.location.as_ref().map(|loc| loc.cfi.as_str()),
                book.chapter.as_deref(),
            )?;
            for highlight in &book.highlights {
                ensure!(
                    !highlight.id.is_empty()
                        && highlight.id.len() <= 80
                        && !highlight.text.trim().is_empty()
                        && highlight.text.len() <= 16_384
                        && crate::model::valid_cfi(&highlight.cfi)
                        && highlight
                            .color
                            .as_deref()
                            .is_none_or(crate::model::valid_highlight_color)
                        && highlight
                            .note
                            .as_ref()
                            .is_none_or(|note| note.chars().count() <= 1000),
                    "划线数据损坏"
                );
            }
        }
        Ok(())
    }

    pub fn default_root() -> Result<PathBuf> {
        if let Some(path) = std::env::var_os("GLOW_DATA_DIR") {
            return Ok(path.into());
        }
        Ok(
            directories::ProjectDirs::from("studio", "GlowReading", "GlowReading")
                .context("无法获取本地应用数据目录")?
                .data_local_dir()
                .to_owned(),
        )
    }

    pub fn save(&self) -> Result<()> {
        Self::validate_state(&self.state)?;
        let mut persisted = self.state.clone();
        persisted.version = CURRENT_STATE_VERSION;
        let json_bytes = serde_json::to_vec_pretty(&persisted)?;
        let snapshot_hash = sha256_hex(&json_bytes);
        atomic_write(&self.root.join("state.json"), &json_bytes)?;
        let mut db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.save_state(&persisted)?;
        db.set_meta(META_SNAPSHOT_SHA256, &snapshot_hash)?;
        Ok(())
    }

    /// Searches personal highlights and (when unlocked) journal entries using local SQLite FTS5.
    pub fn search_memories(&self, query: &str, limit: usize) -> Result<Vec<MemoryHit>> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.search_memories_filtered(query, limit, !self.state.journal_locked)
    }

    /// Recalls related past highlights and (when unlocked) journal entries for a full selected passage via CJK bigrams + BM25.
    pub fn recall_related_memories(&self, passage: &str, limit: usize) -> Result<Vec<MemoryHit>> {
        self.recall_related_memories_for_book(passage, limit, None)
    }

    /// Recalls related past highlights and (when unlocked) journal entries, excluding journal rows
    /// when locked and same-book highlights before `LIMIT` inside SQLite FTS5.
    pub fn recall_related_memories_for_book(
        &self,
        passage: &str,
        limit: usize,
        exclude_book_id: Option<&str>,
    ) -> Result<Vec<MemoryHit>> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.recall_related_memories_filtered(
            passage,
            limit,
            !self.state.journal_locked,
            exclude_book_id,
        )
    }

    /// Returns monthly reading totals and daily breakdown from `reading_sessions`.
    pub fn monthly_reading_summary(&self, year_month: &str) -> Result<MonthlyReadingSummary> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.monthly_reading_summary(year_month)
    }

    /// 闭区间 `[from_date, to_date]` 的会话聚合（逐次会话 + 日/周汇总）。
    pub fn session_window(&self, from_date: &str, to_date: &str) -> Result<SessionWindow> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.session_window(from_date, to_date)
    }

    /// 近 `days` 天（含 `today`）的会话聚合，供「会话即叙事」呈现。
    /// 只汇总已发生的会话，不补签、不合并、不产出连续天数。
    pub fn recent_session_window(&self, days: u32, today: &str) -> Result<SessionWindow> {
        let today_date = parse_ymd(today).context("日期格式无效（需为 YYYY-MM-DD）")?;
        let span = i64::from(days.clamp(1, 365)) - 1;
        let from_date = today_date
            .checked_sub(time::Duration::days(span))
            .context("日期超出可计算范围")?;
        self.session_window(&format_ymd(from_date), today)
    }

    #[doc(hidden)]
    pub fn drop_memory_fts_for_test(&self) -> Result<()> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.drop_memory_fts_table()
    }

    pub fn db_journal_mode(&self) -> Result<String> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        db.journal_mode()
    }

    pub(crate) fn db_health_metrics(&self) -> Result<(bool, usize, String)> {
        let db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        Ok((
            db.integrity_check()?,
            db.fts_row_count()?,
            db.schema_version()?,
        ))
    }

    pub(crate) fn db_optimize_and_rebuild(&mut self) -> Result<(bool, usize)> {
        let mut db = self
            .db
            .lock()
            .map_err(|_| anyhow::anyhow!("本地数据库锁已损坏"))?;
        let fts_count = db.optimize_and_rebuild_fts(&self.state)?;
        let ok = db.integrity_check()?;
        Ok((ok, fts_count))
    }

    pub fn load_secrets(&self) -> LocalSecrets {
        let path = self.root.join("secrets.json");
        fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LocalSecrets>(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save_secrets(&self, secrets: &LocalSecrets) -> Result<()> {
        atomic_write(
            &self.root.join("secrets.json"),
            &serde_json::to_vec_pretty(secrets)?,
        )
    }

    pub fn record(
        &mut self,
        kind: &str,
        input: String,
        mood: Option<String>,
        echo: EchoResult,
        location: Option<Location>,
    ) -> Result<()> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，请先解锁手账后再写入。"
        );
        self.state.journal.insert(
            0,
            JournalEntry {
                id: uuid::Uuid::new_v4().to_string(),
                created_at: now(),
                kind: kind.into(),
                input,
                mood,
                echo,
                location,
                favorite: false,
            },
        );
        if let Err(error) = self.save() {
            self.state.journal.remove(0);
            return Err(error);
        }
        Ok(())
    }

    pub fn remove_book(&mut self, id: &str) -> Result<()> {
        let cached = (id.len() == 64 && id.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| self.root.join("books").join(id));
        let previous_books = self.state.books.clone();
        let previous_last_book = self.state.last_book.clone();
        let previous_deleted = self.state.deleted_book_ids.clone();
        let removed = self.state.books.iter().any(|book| book.id == id);
        self.state.books.retain(|b| b.id != id);
        if self.state.last_book.as_deref() == Some(id) {
            self.state.last_book = None;
        }
        if removed && !self.state.deleted_book_ids.iter().any(|d| d == id) {
            self.state.deleted_book_ids.push(id.to_owned());
            if self.state.deleted_book_ids.len() > 500 {
                let drain = self.state.deleted_book_ids.len() - 500;
                self.state.deleted_book_ids.drain(0..drain);
            }
        }
        if let Err(error) = self.save() {
            self.state.books = previous_books;
            self.state.last_book = previous_last_book;
            self.state.deleted_book_ids = previous_deleted;
            return Err(error);
        }
        if removed
            && let Some(cached) = cached
            && cached.exists()
        {
            fs::remove_dir_all(&cached)
                .with_context(|| "书籍已移出书架，但本地缓存未能清理".to_string())?;
        }
        Ok(())
    }

    pub fn update_journal_entry_reply(&mut self, entry_id: &str, echo: EchoResult) -> Result<bool> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，已拒绝写入手账回复；请先解锁手账后再试。"
        );
        let Some(idx) = self.state.journal.iter().position(|e| e.id == entry_id) else {
            return Ok(false);
        };
        let previous = self.state.journal.clone();
        self.state.journal[idx].echo = echo;
        if let Err(error) = self.save() {
            self.state.journal = previous;
            return Err(error);
        }
        Ok(true)
    }

    pub fn edit_journal(&mut self, edit: impl FnOnce(&mut Vec<JournalEntry>)) -> Result<()> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，请先解锁手账后再修改手账。"
        );
        let previous = self.state.journal.clone();
        let previous_deleted = self.state.deleted_journal_ids.clone();
        edit(&mut self.state.journal);
        for old in &previous {
            if !self.state.journal.iter().any(|cur| cur.id == old.id)
                && !self.state.deleted_journal_ids.iter().any(|d| d == &old.id)
            {
                self.state.deleted_journal_ids.push(old.id.clone());
            }
        }
        // Keep invariant: an entry present in local journal must not simultaneously carry a local tombstone.
        self.state
            .deleted_journal_ids
            .retain(|deleted_id| !self.state.journal.iter().any(|cur| cur.id == *deleted_id));
        if self.state.deleted_journal_ids.len() > 500 {
            let drain = self.state.deleted_journal_ids.len() - 500;
            self.state.deleted_journal_ids.drain(0..drain);
        }
        if let Err(error) = self.save() {
            self.state.journal = previous;
            self.state.deleted_journal_ids = previous_deleted;
            return Err(error);
        }
        Ok(())
    }

    /// Atomically and idempotently deletes specific journal entries by ID and writes their sync tombstones.
    /// Returns the number of entries actually removed. If none matched, performs no write.
    pub fn delete_journal_entries(&mut self, ids: &[String]) -> Result<usize> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，请先解锁手账后再删除手账。"
        );
        if ids.is_empty() {
            return Ok(0);
        }
        let target_set: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
        let removed_ids: Vec<String> = self
            .state
            .journal
            .iter()
            .filter(|entry| target_set.contains(entry.id.as_str()))
            .map(|entry| entry.id.clone())
            .collect();
        if removed_ids.is_empty() {
            return Ok(0);
        }
        let previous = self.state.journal.clone();
        let previous_deleted = self.state.deleted_journal_ids.clone();
        self.state
            .journal
            .retain(|entry| !target_set.contains(entry.id.as_str()));
        for id in &removed_ids {
            if !self.state.deleted_journal_ids.iter().any(|d| d == id) {
                self.state.deleted_journal_ids.push(id.clone());
            }
        }
        if self.state.deleted_journal_ids.len() > 500 {
            let drain = self.state.deleted_journal_ids.len() - 500;
            self.state.deleted_journal_ids.drain(0..drain);
        }
        if let Err(error) = self.save() {
            self.state.journal = previous;
            self.state.deleted_journal_ids = previous_deleted;
            return Err(error);
        }
        Ok(removed_ids.len())
    }

    pub fn add_highlight(
        &mut self,
        book_id: &str,
        text: String,
        cfi: String,
    ) -> Result<(crate::model::Highlight, bool)> {
        self.add_highlight_styled(book_id, text, cfi, None, None)
    }

    pub fn add_highlight_styled(
        &mut self,
        book_id: &str,
        text: String,
        cfi: String,
        color: Option<String>,
        note: Option<String>,
    ) -> Result<(crate::model::Highlight, bool)> {
        let text = text.trim().to_owned();
        ensure!(!text.is_empty(), "请先选择要划线的文字");
        ensure!(text.chars().count() <= 4000, "划线文字过长");
        ensure!(crate::model::valid_cfi(&cfi), "阅读位置无效");
        let color = color.filter(|c| !c.trim().is_empty());
        if let Some(c) = &color {
            ensure!(crate::model::valid_highlight_color(c), "不支持的划线颜色");
        }
        let note = note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
        if let Some(n) = &note {
            ensure!(n.chars().count() <= 1000, "批注请控制在 1000 字以内");
        }
        let previous = {
            let book = self
                .state
                .books
                .iter()
                .find(|book| book.id == book_id)
                .context("书籍已不在书架中")?;
            book.highlights.clone()
        };
        let (highlight, inserted) = {
            let book = self
                .state
                .books
                .iter_mut()
                .find(|book| book.id == book_id)
                .context("书籍已不在书架中")?;
            if let Some(existing) = book
                .highlights
                .iter_mut()
                .find(|highlight| highlight.cfi == cfi)
            {
                let mut changed = false;
                if let Some(new_color) = color
                    && existing.color.as_deref() != Some(new_color.as_str())
                {
                    existing.color = Some(new_color);
                    changed = true;
                }
                if let Some(new_note) = note
                    && existing.note.as_deref() != Some(new_note.as_str())
                {
                    existing.note = Some(new_note);
                    changed = true;
                }
                if !changed {
                    return Ok((existing.clone(), false));
                }
                (existing.clone(), false)
            } else {
                let highlight = crate::model::Highlight {
                    id: uuid::Uuid::new_v4().to_string(),
                    text,
                    cfi,
                    created_at: now(),
                    color,
                    note,
                };
                book.highlights.push(highlight.clone());
                (highlight, true)
            }
        };
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) {
                book.highlights = previous;
            }
            return Err(error);
        }
        Ok((highlight, inserted))
    }

    pub fn update_highlight(
        &mut self,
        book_id: &str,
        highlight_id: &str,
        color: Option<Option<String>>,
        note: Option<Option<String>>,
    ) -> Result<Option<crate::model::Highlight>> {
        if let Some(Some(ref c)) = color {
            ensure!(crate::model::valid_highlight_color(c), "不支持的划线颜色");
        }
        let normalized_note = match note {
            Some(Some(raw)) => {
                let trimmed = raw.trim().to_owned();
                ensure!(trimmed.chars().count() <= 1000, "批注请控制在 1000 字以内");
                Some(if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                })
            }
            Some(None) => Some(None),
            None => None,
        };
        let previous = {
            let Some(book) = self.state.books.iter().find(|book| book.id == book_id) else {
                return Ok(None);
            };
            book.highlights.clone()
        };
        let updated = {
            let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) else {
                return Ok(None);
            };
            let Some(item) = book
                .highlights
                .iter_mut()
                .find(|highlight| highlight.id == highlight_id)
            else {
                return Ok(None);
            };
            if let Some(next_color) = color {
                item.color = next_color;
            }
            if let Some(next_note) = normalized_note {
                item.note = next_note;
            }
            item.clone()
        };
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) {
                book.highlights = previous;
            }
            return Err(error);
        }
        Ok(Some(updated))
    }

    pub fn add_reading_minutes(&mut self, minutes: u32, today: &str) -> Result<u32> {
        let book_id = self.state.last_book.clone();
        let theme_id = Some(self.state.theme.id.clone());
        self.record_reading_session(book_id, minutes, today, theme_id)
    }

    pub fn record_reading_session(
        &mut self,
        book_id: Option<String>,
        minutes: u32,
        today: &str,
        theme_id: Option<String>,
    ) -> Result<u32> {
        self.record_session(SessionDraft {
            book_id,
            date: today.to_owned(),
            minutes,
            theme_id,
            ..SessionDraft::default()
        })
    }

    /// 写入一条完整会话（字数、起止位置/章节、来源、形态）。
    /// 速度由字数与时长计算，不估算；0 分钟不入库（与既有分钟级语义一致）。
    pub fn record_session(&mut self, draft: SessionDraft) -> Result<u32> {
        let prev_mins = self.state.reading_minutes_today;
        let prev_date = self.state.reading_minutes_date.clone();
        let prev_sessions_len = self.state.reading_sessions.len();
        let prev_book_minutes = draft.book_id.as_deref().and_then(|id| {
            self.state
                .books
                .iter()
                .find(|b| b.id == id)
                .map(|b| (id.to_owned(), b.total_reading_minutes))
        });
        let minutes = draft.minutes;
        let today = draft.date.as_str();
        if self.state.reading_minutes_date.as_deref() != Some(today) {
            self.state.reading_minutes_today = 0;
            self.state.reading_minutes_date = Some(today.to_owned());
        }
        self.state.reading_minutes_today = self.state.reading_minutes_today.saturating_add(minutes);
        if minutes > 0 {
            if let Some(ref bid) = draft.book_id
                && let Some(book) = self.state.books.iter_mut().find(|b| &b.id == bid)
            {
                book.total_reading_minutes = book.total_reading_minutes.saturating_add(minutes);
                if book.shelf_status.is_none() || book.shelf_status.as_deref() == Some("want") {
                    book.shelf_status = Some("reading".into());
                }
            }
            self.state
                .reading_sessions
                .push(ReadingSession::from_draft(draft));
        }
        if let Err(error) = self.save() {
            self.state.reading_minutes_today = prev_mins;
            self.state.reading_minutes_date = prev_date;
            self.state.reading_sessions.truncate(prev_sessions_len);
            if let Some((bid, old_mins)) = prev_book_minutes
                && let Some(book) = self.state.books.iter_mut().find(|b| b.id == bid)
            {
                book.total_reading_minutes = old_mins;
            }
            return Err(error);
        }
        Ok(self.state.reading_minutes_today)
    }

    pub fn set_book_status(&mut self, book_id: &str, status: &str) -> Result<()> {
        ensure!(crate::model::valid_shelf_status(status), "不支持的书架状态");
        let previous = self
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .cloned()
            .context("书籍已不在书架中")?;
        if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
            book.shelf_status = Some(status.to_owned());
            if status == "finished" && book.finished_at.is_none() {
                book.finished_at = Some(now());
            }
            book.updated_at = Some(now());
        }
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
                *book = previous;
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn set_book_tags(&mut self, book_id: &str, tags: Vec<String>) -> Result<()> {
        let mut clean = Vec::new();
        for tag in tags {
            let trimmed = tag.trim().to_owned();
            if !trimmed.is_empty()
                && trimmed.chars().count() <= 24
                && !clean.iter().any(|existing| existing == &trimmed)
            {
                clean.push(trimmed);
                if clean.len() >= 12 {
                    break;
                }
            }
        }
        let previous = self
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .cloned()
            .context("书籍已不在书架中")?;
        if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
            book.tags = clean;
            book.updated_at = Some(now());
        }
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
                *book = previous;
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn update_book_meta(&mut self, book_id: &str, title: String, author: String) -> Result<()> {
        let title = title.trim().to_owned();
        let author = author.trim().to_owned();
        ensure!(
            !title.is_empty() && title.chars().count() <= 160,
            "书名不能为空且不超过 160 字"
        );
        ensure!(author.chars().count() <= 120, "作者名请控制在 120 字以内");
        let previous = self
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .cloned()
            .context("书籍已不在书架中")?;
        if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
            book.title = title;
            book.author = if author.is_empty() {
                "佚名".into()
            } else {
                author
            };
            book.updated_at = Some(now());
        }
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
                *book = previous;
            }
            return Err(error);
        }
        Ok(())
    }

    fn parse_legacy_ticket_title(entry: &JournalEntry) -> Option<String> {
        if let Some(q) = entry.echo.quotes.first() {
            let work = q.work.trim();
            if !work.is_empty() {
                return Some(work.to_owned());
            }
        }
        let raw = entry.input.trim();
        let (prefix, _) = raw.split_once(" · 完读纪念票根")?;
        let book_part = prefix
            .split_once('·')
            .map(|(title, _)| title)
            .unwrap_or(prefix)
            .trim()
            .trim_matches(&['《', '》'][..])
            .trim();
        (!book_part.is_empty()).then(|| book_part.to_owned())
    }

    /// Resolves the single unambiguous completion ticket entry index in `state.journal` owned by `book_id`.
    ///
    /// Ownership rules (shared by core updates, shelf/reader/end-of-book reopen, and journal PNG export):
    /// 1. Primary: `entry.location.book_id == book_id` (stable book identity; never matches other books).
    /// 2. Legacy unlinked fallback (`entry.location.is_none()` ONLY): matches ONLY when no other book
    ///    shares `completion_ticket_no` or `title`, AND exact title + exact ticket number + exact
    ///    `finished_at`/`finish_letter` match a single unlinked ticket. Ambiguous legacy tickets are
    ///    never bound, mutated, or deleted.
    pub fn find_ticket_index_for_book(state: &State, book_id: &str) -> Option<usize> {
        if let Some((idx, _)) = state.journal.iter().enumerate().find(|(_, entry)| {
            entry.kind == "ticket"
                && entry
                    .location
                    .as_ref()
                    .is_some_and(|loc| loc.book_id == book_id)
        }) {
            return Some(idx);
        }

        let book = state.books.iter().find(|b| b.id == book_id)?;
        let ticket_no = book.completion_ticket_no?;
        let book_title = book.title.trim();
        if book_title.is_empty() {
            return None;
        }
        let ticket_no_collides = state
            .books
            .iter()
            .any(|other| other.id != book_id && other.completion_ticket_no == Some(ticket_no));
        let title_collides = state
            .books
            .iter()
            .any(|other| other.id != book_id && other.title.trim() == book_title);
        if ticket_no_collides || title_collides {
            return None;
        }

        let finished_at = book.finished_at.as_deref()?;
        let finish_letter = book.finish_letter.as_deref()?;
        let marker_id = format!("ticket-{ticket_no:04}");
        let marker_suffix = format!("NO.{ticket_no:04}");

        let matches: Vec<usize> = state
            .journal
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| {
                if entry.kind != "ticket" || entry.location.is_some() {
                    return None;
                }
                let exact_title =
                    Self::parse_legacy_ticket_title(entry).is_some_and(|title| title == book_title);
                if !exact_title {
                    return None;
                }
                let exact_ticket_no = entry.echo.quotes.first().is_some_and(|q| q.id == marker_id)
                    || entry.input.ends_with(&marker_suffix);
                if !exact_ticket_no {
                    return None;
                }
                if entry.created_at == finished_at && entry.echo.reply == finish_letter {
                    Some(idx)
                } else {
                    None
                }
            })
            .collect();

        if matches.len() == 1 {
            Some(matches[0])
        } else {
            None
        }
    }

    pub fn find_ticket_for_book(&self, book_id: &str) -> Option<&JournalEntry> {
        Self::find_ticket_index_for_book(&self.state, book_id)
            .and_then(|idx| self.state.journal.get(idx))
    }

    /// Resolves the book unambiguously associated with a completion ticket entry (if still in library).
    pub fn find_book_for_ticket<'a>(state: &'a State, entry: &JournalEntry) -> Option<&'a Book> {
        if entry.kind != "ticket" {
            return None;
        }
        if let Some(loc) = entry.location.as_ref() {
            return state.books.iter().find(|b| b.id == loc.book_id);
        }
        state.books.iter().find(|b| {
            Self::find_ticket_index_for_book(state, &b.id)
                .and_then(|idx| state.journal.get(idx))
                .is_some_and(|matched| matched.id == entry.id)
        })
    }

    /// Completes a book with a numbered ticket stub and completion letter, atomically creating
    /// or updating its owned ticket in Journal without ever deleting other books' tickets.
    pub fn complete_book(
        &mut self,
        book_id: &str,
        letter: String,
        favorite_quote: Option<String>,
    ) -> Result<u32> {
        self.complete_book_with_target(book_id, letter, favorite_quote, None)
            .map(|(ticket_no, _)| ticket_no)
    }

    /// Atomically creates or updates the completion ticket for `book_id`, optionally targeting a
    /// verified `target_entry_id` owned by `book_id`. Preserves original entry ID, original
    /// completion timestamp (`finished_at` / `created_at`), `completion_ticket_no`, and `next_ticket_no`.
    pub fn complete_book_with_target(
        &mut self,
        book_id: &str,
        letter: String,
        favorite_quote: Option<String>,
        target_entry_id: Option<&str>,
    ) -> Result<(u32, String)> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，请先解锁手账后再归档完读票根。"
        );
        let letter = letter.trim().to_owned();
        ensure!(!letter.is_empty(), "完读纪念信内容不能为空");
        let previous_book = self
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .cloned()
            .context("书籍已不在书架中")?;
        let previous_next_ticket = self.state.next_ticket_no;
        let previous_journal = self.state.journal.clone();

        let resolved_idx = Self::find_ticket_index_for_book(&self.state, book_id);
        let existing_idx = target_entry_id
            .and_then(|eid| {
                self.state
                    .journal
                    .iter()
                    .enumerate()
                    .find(|(idx, entry)| {
                        entry.id == eid
                            && entry.kind == "ticket"
                            && (entry
                                .location
                                .as_ref()
                                .is_some_and(|loc| loc.book_id == book_id)
                                || resolved_idx == Some(*idx))
                    })
                    .map(|(idx, _)| idx)
            })
            .or(resolved_idx);

        let ticket_no = previous_book
            .completion_ticket_no
            .unwrap_or_else(|| self.state.next_ticket_no.max(1));
        if previous_book.completion_ticket_no.is_none() {
            self.state.next_ticket_no = ticket_no.saturating_add(1);
        }

        let updated_at = now();
        let original_finished_at = existing_idx
            .and_then(|idx| self.state.journal.get(idx))
            .map(|entry| entry.created_at.clone())
            .filter(|ts| !ts.trim().is_empty())
            .or_else(|| {
                previous_book
                    .finished_at
                    .clone()
                    .filter(|ts| !ts.trim().is_empty())
            })
            .unwrap_or_else(|| updated_at.clone());

        let (title, author, minutes, book_location) = {
            let book = self
                .state
                .books
                .iter_mut()
                .find(|b| b.id == book_id)
                .context("书籍已不在书架中")?;
            book.shelf_status = Some("finished".into());
            book.progress = Some(1.0);
            book.finished_at = Some(original_finished_at.clone());
            book.finish_letter = Some(letter.clone());
            book.completion_ticket_no = Some(ticket_no);
            book.updated_at = Some(updated_at);
            (
                book.title.clone(),
                book.author.clone(),
                book.total_reading_minutes,
                book.location.clone(),
            )
        };

        let existing_location = existing_idx
            .and_then(|idx| self.state.journal.get(idx))
            .and_then(|entry| entry.location.clone())
            .filter(|loc| loc.book_id == book_id);
        let ticket_location =
            Some(
                book_location
                    .or(existing_location)
                    .unwrap_or_else(|| Location {
                        book_id: book_id.to_owned(),
                        cfi: String::new(),
                    }),
            );

        let quote_snippet = favorite_quote
            .map(|q| q.trim().to_owned())
            .filter(|q| !q.is_empty());
        let quotes = quote_snippet
            .map(|text| {
                vec![Quote {
                    id: format!("ticket-{ticket_no:04}"),
                    text,
                    author: author.clone(),
                    work: title.clone(),
                    edition: format!("完读纪念票根 NO.{ticket_no:04}"),
                    chapter: if minutes > 0 {
                        format!("共静读 {minutes} 分钟")
                    } else {
                        "静夜完读".into()
                    },
                    source: "完读仪式".into(),
                    tags: vec!["完读".into()],
                    spoiler: false,
                }]
            })
            .unwrap_or_default();

        let formatted_input = format!("《{title}》· {author} · 完读纪念票根 NO.{ticket_no:04}");
        let entry_id = if let Some(idx) = existing_idx {
            let entry = &mut self.state.journal[idx];
            entry.input = formatted_input;
            entry.mood = Some("完读".into());
            entry.echo = EchoResult {
                quotes,
                reply: letter,
                demo: false,
            };
            entry.location = ticket_location;
            entry.id.clone()
        } else {
            let new_id = uuid::Uuid::new_v4().to_string();
            self.state.journal.insert(
                0,
                JournalEntry {
                    id: new_id.clone(),
                    created_at: original_finished_at,
                    kind: "ticket".into(),
                    input: formatted_input,
                    mood: Some("完读".into()),
                    echo: EchoResult {
                        quotes,
                        reply: letter,
                        demo: false,
                    },
                    location: ticket_location,
                    favorite: true,
                },
            );
            new_id
        };

        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|b| b.id == book_id) {
                *book = previous_book;
            }
            self.state.next_ticket_no = previous_next_ticket;
            self.state.journal = previous_journal;
            return Err(error);
        }
        Ok((ticket_no, entry_id))
    }

    /// 保存 OPDS 书源。**未确认使用条款的书源不会保存**（合规确认）。
    pub fn add_opds_feed(&mut self, name: String, url: String) -> Result<OpdsFeedConfig> {
        let _ = (name, url);
        anyhow::bail!(
            "请先勾选「我已确认该书源允许程序化访问（已阅读其 robots.txt 与使用条款）」后再保存；未确认的书源不会入库。"
        )
    }

    /// 保存 OPDS 书源：必须显式确认使用条款，并走加固通道做可达性探测。
    ///
    /// 等价于 `add_opds_feed_acknowledged_with_hosts(..., Vec::new())`（旧行为零变化）。
    pub fn add_opds_feed_acknowledged(
        &mut self,
        name: String,
        url: String,
        acknowledged: bool,
    ) -> Result<OpdsFeedConfig> {
        self.add_opds_feed_acknowledged_with_hosts(name, url, acknowledged, Vec::new())
    }

    /// 并列入口：在确认条款之外，登记该书源把 EPUB 放在**另一台主机**（CDN / 下载服务器）
    /// 时的额外下载主机。登记后这些主机会进入 `user-opds` provider 的 `allowed_hosts`；
    /// 未登记的下载主机会被 `resolve_download` 的主机白名单拒绝。
    pub fn add_opds_feed_acknowledged_with_hosts(
        &mut self,
        name: String,
        url: String,
        acknowledged: bool,
        extra_download_hosts: Vec<String>,
    ) -> Result<OpdsFeedConfig> {
        let name = name.trim().to_owned();
        let url = url.trim().to_owned();
        ensure!(
            !name.is_empty() && name.chars().count() <= 80,
            "书源名称请控制在 1–80 字"
        );
        ensure!(
            crate::model::valid_radio_stream_url(&url),
            "OPDS 书源地址必须以 http:// 或 https:// 开头"
        );
        ensure!(
            acknowledged,
            "请先勾选「我已确认该书源允许程序化访问（已阅读其 robots.txt 与使用条款）」后再保存；未确认的书源不会入库。"
        );
        let extra_download_hosts = normalize_extra_download_hosts(&extra_download_hosts)?;
        if let Some(index) = self.state.opds_feeds.iter().position(|f| f.url == url) {
            if extra_download_hosts.is_empty() {
                return Ok(self.state.opds_feeds[index].clone());
            }
            // 已存在的书源：把新登记的下载主机并入（去重）后保存。
            let previous = self.state.opds_feeds.clone();
            let feed = &mut self.state.opds_feeds[index];
            for host in extra_download_hosts {
                if !feed.extra_download_hosts.iter().any(|h| h == &host) {
                    feed.extra_download_hosts.push(host);
                }
            }
            let updated = feed.clone();
            if let Err(error) = self.save() {
                self.state.opds_feeds = previous;
                return Err(error);
            }
            return Ok(updated);
        }
        // 用户已显式确认的自建书源：只放宽这一台主机（家庭 LAN 的 Calibre-Web / Komga / Kavita），
        // 跳到其它主机仍一律拒绝。书海的在线 provider 不走这条策略。
        let policy = crate::netguard::NetworkPolicy::for_user_feed(&url)
            .map_err(|err| anyhow::anyhow!("{err}"))?;
        crate::netguard::validate_remote_url(&url, &policy)
            .map_err(|err| anyhow::anyhow!("{err}"))?;
        crate::opds::probe_feed_with_policy(&url, policy)?;
        let feed = OpdsFeedConfig {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            url,
            acknowledged: true,
            extra_download_hosts,
        };
        let previous = self.state.opds_feeds.clone();
        self.state.opds_feeds.push(feed.clone());
        if let Err(error) = self.save() {
            self.state.opds_feeds = previous;
            return Err(error);
        }
        Ok(feed)
    }

    pub fn remove_opds_feed(&mut self, id: &str) -> Result<()> {
        let previous = self.state.opds_feeds.clone();
        self.state.opds_feeds.retain(|f| f.id != id);
        if let Err(error) = self.save() {
            self.state.opds_feeds = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn add_rss_feed(&mut self, name: String, url: String) -> Result<RssFeedConfig> {
        let name = name.trim().to_owned();
        let url = url.trim().to_owned();
        ensure!(
            !name.is_empty() && name.chars().count() <= 80,
            "慢读订阅名称请控制在 1–80 字"
        );
        ensure!(
            crate::model::valid_radio_stream_url(&url),
            "RSS 订阅地址必须以 http:// 或 https:// 开头"
        );
        if let Some(existing) = self.state.rss_feeds.iter().find(|f| f.url == url) {
            return Ok(existing.clone());
        }
        let feed = RssFeedConfig {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            url,
            added_at: now(),
        };
        let previous = self.state.rss_feeds.clone();
        self.state.rss_feeds.push(feed.clone());
        if let Err(error) = self.save() {
            self.state.rss_feeds = previous;
            return Err(error);
        }
        Ok(feed)
    }

    pub fn remove_rss_feed(&mut self, id: &str) -> Result<()> {
        let previous = self.state.rss_feeds.clone();
        self.state.rss_feeds.retain(|f| f.id != id);
        if let Err(error) = self.save() {
            self.state.rss_feeds = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn set_locale(&mut self, code: &str) -> Result<crate::i18n::Locale> {
        let locale = crate::i18n::Locale::from_code(code);
        let prev = self.state.locale.clone();
        self.state.locale = locale.code().into();
        if let Err(error) = self.save() {
            self.state.locale = prev;
            return Err(error);
        }
        Ok(locale)
    }

    pub fn remove_highlight(
        &mut self,
        book_id: &str,
        highlight_id: &str,
    ) -> Result<Option<crate::model::Highlight>> {
        let (index, removed) = {
            let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) else {
                return Ok(None);
            };
            let Some(index) = book
                .highlights
                .iter()
                .position(|highlight| highlight.id == highlight_id)
            else {
                return Ok(None);
            };
            (index, book.highlights.remove(index))
        };
        let previous_deleted = self.state.deleted_highlight_ids.clone();
        if !self
            .state
            .deleted_highlight_ids
            .iter()
            .any(|d| d == &removed.id)
        {
            self.state.deleted_highlight_ids.push(removed.id.clone());
            if self.state.deleted_highlight_ids.len() > 500 {
                let drain = self.state.deleted_highlight_ids.len() - 500;
                self.state.deleted_highlight_ids.drain(0..drain);
            }
        }
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) {
                book.highlights.insert(index, removed);
            }
            self.state.deleted_highlight_ids = previous_deleted;
            return Err(error);
        }
        Ok(Some(removed))
    }

    pub fn add_bookmark(&mut self, book_id: &str, location: Location) -> Result<bool> {
        let Some(pos) = self.state.books.iter().position(|b| b.id == book_id) else {
            return Ok(false);
        };
        if self.state.books[pos]
            .bookmarks
            .iter()
            .any(|m| m.location == location)
        {
            return Ok(false);
        }
        let next_idx = self.state.books[pos].bookmarks.len() + 1;
        let tombstone_key = bookmark_tombstone_key(book_id, &location.cfi);
        let prev_deleted = self.state.deleted_bookmark_keys.clone();
        self.state
            .deleted_bookmark_keys
            .retain(|k| k != &tombstone_key);
        self.state.books[pos].bookmarks.push(Bookmark {
            label: format!("书签 {next_idx}"),
            location,
        });
        if let Err(error) = self.save() {
            self.state.books[pos].bookmarks.pop();
            self.state.deleted_bookmark_keys = prev_deleted;
            return Err(error);
        }
        Ok(true)
    }

    pub fn remove_bookmark(&mut self, book_id: &str, cfi: &str) -> Result<Option<Bookmark>> {
        let (index, removed) = {
            let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) else {
                return Ok(None);
            };
            let Some(index) = book
                .bookmarks
                .iter()
                .position(|bookmark| bookmark.location.cfi == cfi)
            else {
                return Ok(None);
            };
            (index, book.bookmarks.remove(index))
        };
        let key = bookmark_tombstone_key(book_id, cfi);
        let previous_deleted = self.state.deleted_bookmark_keys.clone();
        if !self.state.deleted_bookmark_keys.iter().any(|k| k == &key) {
            self.state.deleted_bookmark_keys.push(key);
            if self.state.deleted_bookmark_keys.len() > 500 {
                let drain = self.state.deleted_bookmark_keys.len() - 500;
                self.state.deleted_bookmark_keys.drain(0..drain);
            }
        }
        if let Err(error) = self.save() {
            if let Some(book) = self.state.books.iter_mut().find(|book| book.id == book_id) {
                book.bookmarks.insert(index, removed);
            }
            self.state.deleted_bookmark_keys = previous_deleted;
            return Err(error);
        }
        Ok(Some(removed))
    }
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("缺少父目录")?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_journal_write_does_not_leave_an_unsaved_entry() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.save().unwrap();
        fs::remove_file(dir.path().join("state.json")).unwrap();
        fs::create_dir(dir.path().join("state.json")).unwrap();
        assert!(
            store
                .record(
                    "mood",
                    "我的文字".into(),
                    None,
                    crate::echo::respond("", Some("疲惫")),
                    None
                )
                .is_err()
        );
        assert!(store.state.journal.is_empty());
    }
    #[test]
    fn failed_delete_retains_journal_and_library() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.install_sample().unwrap();
        let book_id = store.state.books[0].id.clone();
        store.state.last_book = Some(book_id.clone());
        store
            .record(
                "mood",
                "保留我的日记".into(),
                None,
                crate::echo::respond("", Some("希望")),
                None,
            )
            .unwrap();
        fs::remove_file(dir.path().join("state.json")).unwrap();
        fs::create_dir(dir.path().join("state.json")).unwrap();
        assert!(store.edit_journal(Vec::clear).is_err());
        assert_eq!(store.state.journal[0].input, "保留我的日记");
        assert!(store.remove_book(&book_id).is_err());
        assert_eq!(store.state.books[0].id, book_id);
        assert_eq!(store.state.last_book.as_deref(), Some(book_id.as_str()));
    }
    #[test]
    fn overwrite_restart_and_delete() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store.save().unwrap();
        store.state.privacy_seen = true;
        store
            .record(
                "mood",
                "今天".into(),
                Some("疲惫".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "慢慢来".into(),
                    demo: true,
                },
                None,
            )
            .unwrap();
        let mut reopened = Store::open(dir.path().into()).unwrap();
        assert!(reopened.state.privacy_seen);
        assert_eq!(reopened.state.journal.len(), 1);
        reopened.state.journal.clear();
        reopened.save().unwrap();
        assert!(
            Store::open(dir.path().into())
                .unwrap()
                .state
                .journal
                .is_empty()
        );
    }
    #[test]
    fn corrupt_state_is_not_silently_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("state.json"), b"invalid").unwrap();
        assert!(Store::open(dir.path().into()).is_err());
        assert_eq!(fs::read(dir.path().join("state.json")).unwrap(), b"invalid");
    }

    #[test]
    fn removing_a_book_clears_cached_files_but_keeps_the_source() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("我的书.txt");
        fs::write(&source, "第一章\n这是只应留在原处的文字。").unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let id = store.import_book(&source, None).unwrap();
        let cached = store.root.join("books").join(&id);
        assert!(cached.join("book.epub").exists());
        assert!(cached.join("original.txt").exists());
        store.remove_book(&id).unwrap();
        assert!(store.state.books.is_empty());
        assert!(!cached.exists());
        assert!(source.exists());
    }

    #[test]
    fn highlights_are_deduplicated_persisted_and_removable() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        store.install_sample().unwrap();
        let book_id = store.state.books[0].id.clone();
        let cfi = "epubcfi(/6/4!/4/2,/1:0,/1:8)";
        let (highlight, inserted) = store
            .add_highlight(&book_id, "  留住的文字  ".into(), cfi.into())
            .unwrap();
        assert!(inserted);
        assert_eq!(highlight.text, "留住的文字");
        let (same, inserted) = store
            .add_highlight(&book_id, "重复".into(), cfi.into())
            .unwrap();
        assert!(!inserted);
        assert_eq!(same.id, highlight.id);
        assert_eq!(store.state.books[0].highlights.len(), 1);

        let reopened = Store::open(root).unwrap();
        assert_eq!(reopened.state.books[0].highlights[0].text, "留住的文字");
        let removed = store
            .remove_highlight(&book_id, &highlight.id)
            .unwrap()
            .unwrap();
        assert_eq!(removed.cfi, cfi);
        assert!(store.state.books[0].highlights.is_empty());
    }

    #[test]
    fn bookmarks_are_deduplicated_persisted_and_removable() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        store.install_sample().unwrap();
        let book_id = store.state.books[0].id.clone();
        let cfi = "epubcfi(/6/4!/4/2/1:0)";
        let loc = Location {
            book_id: book_id.clone(),
            cfi: cfi.into(),
        };
        assert!(store.add_bookmark(&book_id, loc.clone()).unwrap());
        assert!(!store.add_bookmark(&book_id, loc.clone()).unwrap());
        assert_eq!(store.state.books[0].bookmarks.len(), 1);

        let removed = store.remove_bookmark(&book_id, cfi).unwrap().unwrap();
        assert_eq!(removed.location.cfi, cfi);
        assert!(store.state.books[0].bookmarks.is_empty());
        assert!(
            store
                .state
                .deleted_bookmark_keys
                .contains(&bookmark_tombstone_key(&book_id, cfi))
        );

        let mut reopened = Store::open(root).unwrap();
        assert!(reopened.state.books[0].bookmarks.is_empty());
        assert!(reopened.add_bookmark(&book_id, loc).unwrap());
        assert!(
            !reopened
                .state
                .deleted_bookmark_keys
                .contains(&bookmark_tombstone_key(&book_id, cfi))
        );
    }

    #[test]
    fn legacy_state_deserializes_and_migrates_forest_palette_and_supports_colored_notes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        fs::create_dir_all(&root).unwrap();
        let book_id = "0".repeat(64);
        let legacy_json = serde_json::json!({
            "version": 1,
            "books": [{
                "id": book_id,
                "title": "旧版书",
                "author": "作者",
                "format": "epub",
                "imported_at": "2026-01-01T00:00:00Z",
                "cover": null,
                "location": null,
                "bookmarks": [],
                "highlights": [{
                    "id": "hl-legacy",
                    "text": "旧版无颜色划线",
                    "cfi": "epubcfi(/6/2!/4/2,/1:0,/1:6)",
                    "created_at": "2026-01-01T00:00:00Z"
                }]
            }],
            "journal": [],
            "theme": {
                "version": 1,
                "id": "forest",
                "name": "林间暖光",
                "background": "#E8EDE6",
                "paper": "#FAF7EE",
                "text": "#26332B",
                "muted": "#5A6B60",
                "accent": "#3B664C",
                "font": "serif",
                "font_size": 21.0,
                "line_height": 1.9,
                "width": 720,
                "overlay": 0.86,
                "volume": 0.35,
                "reduced_motion": false
            },
            "custom_themes": [],
            "mode": "scrolled",
            "last_book": null,
            "privacy_seen": true
        });
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&legacy_json).unwrap(),
        )
        .unwrap();

        let mut store = Store::open(root.clone()).unwrap();
        assert_eq!(store.state.theme.paper, "#F8FCFF");
        assert_eq!(store.state.theme.accent, "#1F66A6");
        assert_eq!(store.state.theme.font_size, 21.0);
        assert_eq!(store.state.books[0].highlights[0].color, None);
        assert_eq!(store.state.books[0].highlights[0].note, None);
        assert!(!store.state.warm_filter);
        assert_eq!(store.state.reading_minutes_today, 0);

        let updated = store
            .update_highlight(
                &book_id,
                "hl-legacy",
                Some(Some("amber".into())),
                Some(Some("  读到这里突然安静下来  ".into())),
            )
            .unwrap()
            .unwrap();
        assert_eq!(updated.color.as_deref(), Some("amber"));
        assert_eq!(updated.note.as_deref(), Some("读到这里突然安静下来"));
        assert!(
            store
                .update_highlight(&book_id, "hl-legacy", Some(Some("neon".into())), None)
                .is_err()
        );
        assert!(
            store
                .update_highlight(&book_id, "hl-legacy", None, Some(Some("字".repeat(1001))))
                .is_err()
        );
        assert_eq!(store.add_reading_minutes(25, "2026-11-25").unwrap(), 25);
        assert_eq!(store.add_reading_minutes(15, "2026-11-25").unwrap(), 40);
        assert_eq!(store.add_reading_minutes(10, "2026-11-26").unwrap(), 10);

        let reopened = Store::open(root).unwrap();
        assert_eq!(
            reopened.state.books[0].highlights[0].color.as_deref(),
            Some("amber")
        );
        assert_eq!(
            reopened.state.books[0].highlights[0].note.as_deref(),
            Some("读到这里突然安静下来")
        );
        assert_eq!(reopened.state.reading_minutes_today, 10);

        // v0.1.5 initial forest palette (#EDEEE5 / #FAF6EA / #536A49) also migrates,
        // while a user-customized forest palette is left untouched.
        let v015_root = dir.path().join("v015");
        fs::create_dir_all(&v015_root).unwrap();
        let mut v015_json = legacy_json.clone();
        v015_json["theme"]["background"] = serde_json::json!("#EDEEE5");
        v015_json["theme"]["paper"] = serde_json::json!("#FAF6EA");
        v015_json["theme"]["accent"] = serde_json::json!("#536A49");
        fs::write(
            v015_root.join("state.json"),
            serde_json::to_vec_pretty(&v015_json).unwrap(),
        )
        .unwrap();
        let migrated_v015 = Store::open(v015_root).unwrap();
        assert_eq!(migrated_v015.state.theme.paper, "#F8FCFF");
        assert_eq!(migrated_v015.state.theme.accent, "#1F66A6");

        let custom_root = dir.path().join("custom-forest");
        fs::create_dir_all(&custom_root).unwrap();
        let mut custom_json = legacy_json;
        custom_json["theme"]["accent"] = serde_json::json!("#1F5A44");
        fs::write(
            custom_root.join("state.json"),
            serde_json::to_vec_pretty(&custom_json).unwrap(),
        )
        .unwrap();
        let kept_custom = Store::open(custom_root).unwrap();
        assert_eq!(kept_custom.state.theme.accent, "#1F5A44");
    }

    #[test]
    fn radio_settings_default_on_legacy_state_and_validate_custom_stations() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut store = Store::open(root.clone()).unwrap();
        assert_eq!(store.state.radio.current_station_id, "glow-night-talk");
        assert_eq!(store.state.radio.lamp_color, "amber");
        assert_eq!(store.state.radio.lamp_mode, "audio");

        store.state.radio.lamp_color = "starry".into();
        store.state.radio.lamp_mode = "breathe_478".into();
        store.state.radio.custom_stations.push(CustomRadioStation {
            id: "custom-1".into(),
            name: "午夜星海".into(),
            subtitle: "自定义测试流".into(),
            frequency_mhz: 95.6,
            kind: "online".into(),
            stream_url: "https://example.com/stream.mp3".into(),
            tags: vec!["ambient".into()],
        });
        store.save().unwrap();

        let reopened = Store::open(root.clone()).unwrap();
        assert_eq!(reopened.state.radio.lamp_color, "starry");
        assert_eq!(reopened.state.radio.custom_stations.len(), 1);

        // Invalid custom URL must be rejected cleanly on open
        let mut bad = reopened.state.clone();
        bad.radio.custom_stations[0].stream_url = "file:///etc/passwd".into();
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&bad).unwrap(),
        )
        .unwrap();
        assert!(Store::open(root).is_err());
    }

    #[test]
    fn sqlite_migrates_legacy_json_backs_up_and_supports_fts5_cjk_memory_search_and_sessions() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        fs::create_dir_all(&root).unwrap();
        let book_id = "a".repeat(64);
        let legacy = serde_json::json!({
            "version": 1,
            "books": [{
                "id": book_id,
                "title": "瓦尔登湖",
                "author": "梭罗",
                "format": "epub",
                "imported_at": "2026-10-01T00:00:00Z",
                "cover": null,
                "location": null,
                "bookmarks": [],
                "highlights": [{
                    "id": "hl-walden",
                    "text": "我步入丛林，因为我希望生活得有意义 Walden",
                    "cfi": "epubcfi(/6/4!/4/2,/1:0,/1:20)",
                    "created_at": "2026-10-15T12:00:00Z",
                    "color": "amber",
                    "note": "那天加班后读到这句突然慢下来"
                }]
            }],
            "journal": [{
                "id": "j-rain",
                "created_at": "2026-11-02T22:10:00Z",
                "kind": "mood",
                "input": "雨夜读完一小节，肩膀终于放松了",
                "mood": "疲惫",
                "echo": {
                    "quotes": [],
                    "reply": "允许自己慢慢来，今晚的丛林微光一直都在。",
                    "demo": false
                },
                "location": null,
                "favorite": true
            }],
            "theme": {
                "version": 1,
                "id": "totoro",
                "name": "龙猫林荫",
                "background": "#E1ECDF",
                "paper": "#F9FCF6",
                "text": "#1F3626",
                "muted": "#4E6B56",
                "accent": "#3D7A52",
                "font": "serif",
                "font_size": 20.0,
                "line_height": 1.9,
                "width": 720,
                "overlay": 0.86,
                "volume": 0.55,
                "reduced_motion": false
            },
            "custom_themes": [],
            "mode": "scrolled",
            "last_book": null,
            "privacy_seen": true
        });
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let mut store = Store::open(root.clone()).unwrap();
        assert!(root.join("glow.db").exists());
        assert!(root.join("state.json.v1.bak").exists());
        assert_eq!(store.state.theme.name, "夏风樟树下");

        // FTS5 search matches CJK phrases across highlights & journal AND English words
        let cjk_hits = store.search_memories("丛林", 10).unwrap();
        assert_eq!(cjk_hits.len(), 2);
        assert!(cjk_hits.iter().any(|h| h.kind == "highlight"));
        assert!(cjk_hits.iter().any(|h| h.kind == "journal"));

        let eng_hits = store.search_memories("walden", 5).unwrap();
        assert_eq!(eng_hits.len(), 1);
        assert_eq!(eng_hits[0].book_title, "瓦尔登湖");

        // Record reading sessions across multiple days and aggregate monthly calendar
        store
            .record_reading_session(
                Some(book_id.clone()),
                25,
                "2026-11-10",
                Some("forest".into()),
            )
            .unwrap();
        store
            .record_reading_session(
                Some(book_id.clone()),
                15,
                "2026-11-10",
                Some("forest".into()),
            )
            .unwrap();
        store
            .record_reading_session(Some(book_id), 30, "2026-11-27", Some("lantern".into()))
            .unwrap();

        // Removing state.json still reloads intact from glow.db!
        fs::remove_file(root.join("state.json")).unwrap();
        let reopened = Store::open(root).unwrap();
        assert_eq!(reopened.state.books.len(), 1);
        assert_eq!(reopened.state.books[0].highlights.len(), 1);
        assert_eq!(reopened.state.journal.len(), 1);
        assert_eq!(reopened.state.reading_sessions.len(), 3);

        let summary = reopened.monthly_reading_summary("2026-11").unwrap();
        assert_eq!(summary.total_minutes, 70);
        assert_eq!(summary.active_days, 2);
        assert_eq!(
            summary.daily_minutes,
            vec![("2026-11-10".to_owned(), 40), ("2026-11-27".to_owned(), 30)]
        );
    }

    #[test]
    fn book_lifecycle_completion_ceremony_and_opds_feeds_persist() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        let book_id = store.install_catalog_book("wangwei-autumn").unwrap();
        assert_eq!(store.state.books[0].effective_status(), "want");

        store
            .record_reading_session(Some(book_id.clone()), 18, "2026-11-27", None)
            .unwrap();
        assert_eq!(store.state.books[0].total_reading_minutes, 18);
        assert_eq!(store.state.books[0].effective_status(), "reading");

        store.set_book_status(&book_id, "paused").unwrap();
        assert_eq!(store.state.books[0].effective_status(), "paused");
        store
            .set_book_tags(&book_id, vec!["睡前必读".into(), "唐诗".into()])
            .unwrap();
        store
            .update_book_meta(&book_id, "辋川山居诗笺 · 精校".into(), "王维".into())
            .unwrap();

        let ticket_no = store
            .complete_book(
                &book_id,
                "这七首山水诗陪你度过了一个安静的夜晚。".into(),
                Some("明月松间照，清泉石上流。".into()),
            )
            .unwrap();
        assert_eq!(ticket_no, 1);
        assert_eq!(store.state.next_ticket_no, 2);
        assert_eq!(store.state.books[0].effective_status(), "finished");
        assert_eq!(store.state.journal[0].kind, "ticket");
        assert!(store.state.journal[0].favorite);

        // 未确认使用条款的书源不会保存（brief §2.4 合规确认）。
        assert!(
            store
                .add_opds_feed("Calibre".into(), "https://books.example.com/opds".into())
                .is_err()
        );
        assert!(
            store
                .add_opds_feed_acknowledged(
                    "Calibre".into(),
                    "https://books.example.com/opds".into(),
                    false
                )
                .is_err()
        );
        assert!(
            store
                .add_opds_feed_acknowledged("坏源".into(), "file:///etc/passwd".into(), true)
                .is_err()
        );
        // 可达性探测失败（内网/保留地址）同样不保存。
        assert!(
            store
                .add_opds_feed_acknowledged(
                    "内网源".into(),
                    "https://127.0.0.1:9/opds".into(),
                    true
                )
                .is_err()
        );
        assert!(store.state.opds_feeds.is_empty());

        let feed = OpdsFeedConfig {
            id: "feed-1".into(),
            name: "Calibre".into(),
            url: "https://books.example.com/opds".into(),
            acknowledged: true,
            extra_download_hosts: vec![],
        };
        store.state.opds_feeds.push(feed.clone());
        store.save().unwrap();

        let reopened = Store::open(root).unwrap();
        assert_eq!(reopened.state.books[0].title, "辋川山居诗笺 · 精校");
        assert_eq!(reopened.state.books[0].completion_ticket_no, Some(1));
        assert_eq!(reopened.state.books[0].tags, vec!["睡前必读", "唐诗"]);
        assert_eq!(reopened.state.opds_feeds.len(), 1);
        assert_eq!(reopened.state.opds_feeds[0].id, feed.id);
    }

    /// 额外下载主机（目录与 EPUB 不同主机的部署）：归一化、去重、持久化、非法值拒绝。
    #[cfg(feature = "network")]
    #[test]
    fn opds_feed_extra_download_hosts_are_normalized_and_persisted() {
        use crate::netguard::stub::{StubResponse, StubServer};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let feed_xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom"><title>自建书库</title></feed>"#;
        let server = StubServer::start(vec![(
            "/opds".into(),
            StubResponse::ok("application/atom+xml", feed_xml.as_bytes().to_vec()),
        )]);
        let mut store = Store::open(root.clone()).unwrap();

        // 旧签名行为不变：没有额外下载主机。
        let plain = store
            .add_opds_feed_acknowledged("自建书库".into(), server.url("/opds"), true)
            .unwrap();
        assert!(plain.extra_download_hosts.is_empty());

        // 并列入口：去空白、小写、去重，并入已存在的同一书源。
        let updated = store
            .add_opds_feed_acknowledged_with_hosts(
                "自建书库".into(),
                server.url("/opds"),
                true,
                vec![
                    " CDN.Example.COM ".into(),
                    "cdn.example.com".into(),
                    "  ".into(),
                ],
            )
            .unwrap();
        assert_eq!(updated.extra_download_hosts, vec!["cdn.example.com"]);
        assert_eq!(store.state.opds_feeds.len(), 1);

        let reopened = Store::open(root).unwrap();
        assert_eq!(
            reopened.state.opds_feeds[0].extra_download_hosts,
            vec!["cdn.example.com"]
        );

        // 非法主机名（带协议/路径）被拒绝，且不新增书源。
        assert!(
            store
                .add_opds_feed_acknowledged_with_hosts(
                    "另一个源".into(),
                    server.url("/opds-2"),
                    true,
                    vec!["https://cdn.example.com/books".into()],
                )
                .is_err()
        );
        assert_eq!(store.state.opds_feeds.len(), 1);

        // 旧 JSON 无该字段时仍可读（不升 CURRENT_STATE_VERSION）。
        let legacy: OpdsFeedConfig = serde_json::from_str(
            r#"{"id":"x","name":"n","url":"https://example.com/opds","acknowledged":true}"#,
        )
        .unwrap();
        assert!(legacy.extra_download_hosts.is_empty());
        assert_eq!(CURRENT_STATE_VERSION, 2);
    }

    #[test]
    fn save_rejects_online_station_with_empty_stream_url() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut store = Store::open(root.clone()).unwrap();
        store.save().unwrap();
        let before_json = fs::read(root.join("state.json")).unwrap();
        let before_db = fs::read(root.join("glow.db")).unwrap();

        store.state.radio.custom_stations.push(CustomRadioStation {
            id: "lofi-rain".into(),
            name: "雨夜书房声景".into(),
            subtitle: "离线微光琴房 · 0 kbps".into(),
            frequency_mhz: 88.6,
            kind: "online".into(),
            stream_url: String::new(),
            tags: vec!["lofi".into(), "rain".into()],
        });

        let res = store.save();
        assert!(
            res.is_err(),
            "Store::save must reject online station with empty stream_url"
        );
        assert_eq!(
            fs::read(root.join("state.json")).unwrap(),
            before_json,
            "state.json must not be modified on failed save"
        );
        assert_eq!(
            fs::read(root.join("glow.db")).unwrap(),
            before_db,
            "glow.db must not be modified on failed save"
        );
    }

    #[test]
    fn store_open_recovers_from_illegal_custom_station() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut store = Store::open(root.clone()).unwrap();
        let b1 = store.install_catalog_book("wangwei-autumn").unwrap();
        let b2 = store.install_catalog_book("taohuayuan").unwrap();
        let b3 = store.install_catalog_book("chibi-sushi").unwrap();
        store
            .add_highlight(
                &b1,
                "明月松间照，清泉石上流。".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
            )
            .unwrap();
        store
            .record(
                "mood",
                "雨夜读书很安心".into(),
                Some("平静".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "晚安".into(),
                    demo: true,
                },
                None,
            )
            .unwrap();

        // Simulate M5.3.10 bricked state persisted to BOTH state.json and glow.db
        let mut bricked = store.state.clone();
        bricked.radio.custom_stations.push(CustomRadioStation {
            id: "lofi-rain".into(),
            name: "雨夜书房声景".into(),
            subtitle: "离线微光琴房 · 0 kbps".into(),
            frequency_mhz: 88.6,
            kind: "online".into(),
            stream_url: String::new(),
            tags: vec!["lofi".into(), "rain".into()],
        });
        let raw_bricked = serde_json::to_vec_pretty(&bricked).unwrap();
        fs::write(root.join("state.json"), &raw_bricked).unwrap();
        {
            let mut db = store.db.lock().unwrap();
            db.save_state(&bricked).unwrap();
            db.set_meta(META_SNAPSHOT_SHA256, &sha256_hex(&raw_bricked))
                .unwrap();
        }
        drop(store);

        // 1. Opening the bricked directory must recover cleanly with zero data loss
        let recovered = Store::open(root.clone())
            .expect("Store::open must recover from empty-url online station");
        assert!(
            recovered.state.radio.custom_stations.is_empty(),
            "illegal custom station entry must be removed"
        );
        assert_eq!(recovered.state.books.len(), 3);
        assert!(recovered.state.books.iter().any(|b| b.id == b1));
        assert!(recovered.state.books.iter().any(|b| b.id == b2));
        assert!(recovered.state.books.iter().any(|b| b.id == b3));
        assert_eq!(
            recovered
                .state
                .books
                .iter()
                .find(|b| b.id == b1)
                .unwrap()
                .highlights
                .len(),
            1
        );
        assert_eq!(recovered.state.journal.len(), 1);

        let has_backup = fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("state.json.recovered-")
            });
        assert!(
            has_backup,
            "recovery must write a state.json.recovered-* backup"
        );

        // 2. Deleting state.json afterwards must still reopen cleanly from glow.db
        drop(recovered);
        fs::remove_file(root.join("state.json")).unwrap();
        let reopened_db =
            Store::open(root).expect("reopen from glow.db after recovery must succeed");
        assert!(reopened_db.state.radio.custom_stations.is_empty());
        assert_eq!(reopened_db.state.books.len(), 3);
    }

    #[test]
    fn store_open_repairs_oversized_chapter() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut store = Store::open(root.clone()).unwrap();
        let book_id = store.install_catalog_book("wangwei-autumn").unwrap();

        // Simulate M7.1.2 bricked 399-byte (133 CJK chars) chapter in state.json & glow.db
        let mut bricked = store.state.clone();
        bricked
            .books
            .iter_mut()
            .find(|b| b.id == book_id)
            .unwrap()
            .chapter = Some("章".repeat(133)); // 399 bytes
        let raw_bricked = serde_json::to_vec_pretty(&bricked).unwrap();
        fs::write(root.join("state.json"), &raw_bricked).unwrap();
        {
            let mut db = store.db.lock().unwrap();
            db.save_state(&bricked).unwrap();
            db.set_meta(META_SNAPSHOT_SHA256, &sha256_hex(&raw_bricked))
                .unwrap();
        }
        drop(store);

        let recovered =
            Store::open(root.clone()).expect("Store::open must repair oversized chapter");
        let ch = recovered
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap()
            .chapter
            .as_deref()
            .expect("chapter should be truncated, not erased");
        assert!(ch.chars().count() <= 100, "chapter chars must be <= 100");
        assert!(ch.len() <= 300, "chapter bytes must be <= 300");
        assert!(!ch.is_empty());
        let has_backup = fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("state.json.recovered-")
            });
        assert!(
            has_backup,
            "recovery must create state.json.recovered-* backup"
        );

        // Second open from clean state must succeed without error
        drop(recovered);
        let reopened = Store::open(root).expect("subsequent Store::open must succeed");
        assert_eq!(reopened.state.books.len(), 1);
    }

    #[test]
    fn radio_visual_params_sanitizes_nan_and_truncates_slots_to_three() {
        let dirty = RadioVisualParams {
            scene: "liquid_vinyl".into(),
            backdrop_mode: "unknown".into(),
            mood_preset: "neon".into(),
            intensity: f32::NAN,
            mist: -0.5,
            refraction: 2.5,
            reactivity: f32::INFINITY,
            camera_motion: f32::NEG_INFINITY,
            glass_opacity: 0.77,
        };
        let clean = dirty.sanitized();
        let def = RadioVisualParams::default();
        assert_eq!(clean.scene, "auto");
        assert_eq!(clean.backdrop_mode, "pure");
        assert_eq!(clean.mood_preset, "balanced");
        assert_eq!(clean.intensity, def.intensity);
        assert_eq!(clean.mist, 0.0);
        assert_eq!(clean.refraction, 1.0);
        assert_eq!(clean.reactivity, def.reactivity);
        assert_eq!(clean.camera_motion, def.camera_motion);
        assert!((clean.glass_opacity - 0.77).abs() < 1e-6);
        assert!(clean.is_valid());

        let slot_def = RadioVisualSlot::default();
        assert_eq!(slot_def.lamp_color, "amber");
        assert_eq!(slot_def.lamp_mode, "audio");

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().to_path_buf();
        let mut raw_state = State::default();
        raw_state.radio.visual.scene = "invalid_scene".into();
        raw_state.radio.visual.intensity = 9.0;
        raw_state.radio.visual_slots = (1..=5)
            .map(|idx| RadioVisualSlot {
                name: format!("  Slot {idx} {}  ", "x".repeat(45)),
                lamp_color: "neon_purple".into(),
                lamp_mode: "strobe".into(),
                params: RadioVisualParams {
                    mist: -2.0,
                    refraction: 4.0,
                    ..RadioVisualParams::default()
                },
            })
            .collect();
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&raw_state).unwrap(),
        )
        .unwrap();

        let store = Store::open(root).expect("Store::open should sanitize and truncate slots");
        assert_eq!(store.state.radio.visual.scene, "auto");
        assert_eq!(store.state.radio.visual.intensity, 1.0);
        assert_eq!(store.state.radio.visual_slots.len(), 3);
        for slot in &store.state.radio.visual_slots {
            assert_eq!(slot.lamp_color, "amber");
            assert_eq!(slot.lamp_mode, "audio");
            assert!(slot.name.chars().count() <= 40);
            assert_eq!(slot.params.mist, 0.0);
            assert_eq!(slot.params.refraction, 1.0);
            assert!(slot.is_valid());
        }
    }

    #[test]
    fn state_v1_migrates_to_v2_and_rejects_unknown_future_version() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().to_path_buf();
        let legacy_v1 = serde_json::json!({
            "version": 1,
            "books": [],
            "journal": [],
            "theme": Theme::default(),
            "custom_themes": [],
            "mode": "scrolled",
            "last_book": null,
            "privacy_seen": true,
            "radio": {
                "current_station_id": "lofi-rain",
                "lamp_color": "ember",
                "lamp_mode": "steady",
                "volume": 0.65,
                "favorites": ["lofi-rain"],
                "custom_stations": [],
                "local_audio_folder": null,
                "host_voice": "zh-CN-XiaoxiaoNeural"
            }
        });
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&legacy_v1).unwrap(),
        )
        .unwrap();

        let store = Store::open(root.clone()).expect("v1 state must migrate cleanly");
        assert_eq!(store.state.version, CURRENT_STATE_VERSION);
        assert_eq!(store.state.radio.current_station_id, "lofi-rain");
        assert_eq!(store.state.radio.lamp_color, "ember");
        assert_eq!(store.state.radio.visual, RadioVisualParams::default());
        assert!(store.state.radio.visual_slots.is_empty());
        assert_eq!(store.state.radio.custom_bg_file, None);

        store.save().expect("save after v1->v2 migration");
        let saved_json: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("state.json")).unwrap()).unwrap();
        assert_eq!(saved_json["version"], CURRENT_STATE_VERSION);

        // Reject future version 3 and version 0
        for bad_ver in [0u32, CURRENT_STATE_VERSION + 1] {
            let bad_dir = tempfile::tempdir().unwrap();
            let mut bad_json = legacy_v1.clone();
            bad_json["version"] = serde_json::json!(bad_ver);
            fs::write(
                bad_dir.path().join("state.json"),
                serde_json::to_vec_pretty(&bad_json).unwrap(),
            )
            .unwrap();
            assert!(
                Store::open(bad_dir.path().to_path_buf()).is_err(),
                "version {bad_ver} must be rejected"
            );
        }
    }

    #[test]
    fn valid_radio_bg_file_and_magic_bytes_reject_traversal_and_forged_headers() {
        assert!(valid_radio_bg_file("bg-170000.png"));
        assert!(valid_radio_bg_file("window_rain.JPEG"));
        assert!(valid_radio_bg_file("loop.Mp4"));
        assert!(valid_radio_bg_file("cover.webp"));
        assert!(!valid_radio_bg_file(""));
        assert!(!valid_radio_bg_file(".hidden.png"));
        assert!(!valid_radio_bg_file("../escape.png"));
        assert!(!valid_radio_bg_file("dir/file.png"));
        assert!(!valid_radio_bg_file("dir\\file.png"));
        assert!(!valid_radio_bg_file("bad\0.png"));
        assert!(!valid_radio_bg_file("clip.webm"));
        assert!(!valid_radio_bg_file(&format!("{}.png", "a".repeat(125))));

        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];
        let jpg = [0xFF, 0xD8, 0xFF, 0xE0, 0, 0];
        let webp = *b"RIFF\x24\x00\x00\x00WEBPVP8 ";
        let mp4 = *b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00";

        assert_eq!(sniff_radio_bg_media(&png), Some(RadioBgKind::Png));
        assert_eq!(sniff_radio_bg_media(&jpg), Some(RadioBgKind::Jpeg));
        assert_eq!(sniff_radio_bg_media(&webp), Some(RadioBgKind::Webp));
        assert_eq!(sniff_radio_bg_media(&mp4), Some(RadioBgKind::Mp4));

        assert!(RadioBgKind::Png.matches_extension("PNG"));
        assert!(!RadioBgKind::Jpeg.matches_extension("png"));
        assert!(RadioBgKind::Mp4.is_video());
        assert_eq!(RadioBgKind::Mp4.max_bytes(), 64 * 1024 * 1024);

        // Forged / unsupported headers
        assert_eq!(sniff_radio_bg_media(b"RIFF\x24\x00\x00\x00AVI "), None);
        assert_eq!(sniff_radio_bg_media(b"\x00\x00\x00\x18ftypwebm"), None);
        assert_eq!(sniff_radio_bg_media(b"<svg></svg>"), None);
        assert_eq!(sniff_radio_bg_media(&[0xFF, 0xD8]), None);
    }

    #[test]
    fn privacy_lock_filters_fts5_before_limit_and_blocks_journal_writes() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        let book1 = store.install_catalog_book("taohuayuan").unwrap();
        let book2 = store.install_catalog_book("chibi-sushi").unwrap();

        store
            .add_highlight_styled(
                &book1,
                "HL_RECALL_ALLOWED_02 星河落松林".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
                Some("amber".into()),
                Some("HL_NOTE_02".into()),
            )
            .unwrap();
        // Same-book highlight in book2 that should be excluded when reading book2
        store
            .add_highlight_styled(
                &book2,
                "SAME_BOOK_HL_02 星河落松林".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:12)".into(),
                Some("sage".into()),
                None,
            )
            .unwrap();
        // >12 high-scoring journal entries matching the same query term
        for i in 0..15 {
            store
                .record(
                    "mood",
                    format!("JRN_HIGH_SCORE_{i:02} 星河落松林 星河落松林 星河落松林"),
                    Some("安静".into()),
                    EchoResult {
                        quotes: vec![],
                        reply: format!("JRN_REPLY_{i:02}"),
                        demo: false,
                    },
                    None,
                )
                .unwrap();
        }

        // Unlocked: journal entries are recalled
        let unlocked_hits = store
            .recall_related_memories_for_book("星河落松林", 12, Some(&book2))
            .unwrap();
        assert!(unlocked_hits.iter().any(|h| h.kind == "journal"));

        // Lock: SQLite FTS5 excludes kind='journal' BEFORE LIMIT 12, so book1 highlight is NOT starved
        store.state.journal_locked = true;
        store.save().unwrap();

        let locked_recall = store
            .recall_related_memories_for_book("星河落松林", 12, Some(&book2))
            .unwrap();
        assert!(!locked_recall.is_empty());
        assert!(locked_recall.iter().all(|h| h.kind != "journal"));
        assert!(
            locked_recall
                .iter()
                .all(|h| h.book_id.as_deref() != Some(book2.as_str()))
        );
        assert!(
            locked_recall
                .iter()
                .any(|h| h.excerpt.contains("HL_RECALL_ALLOWED_02")),
            "valid cross-book highlight must be recalled despite >12 high-scoring locked journal entries"
        );

        let locked_search = store.search_memories("星河落松林", 12).unwrap();
        assert!(!locked_search.is_empty());
        assert!(locked_search.iter().all(|h| h.kind != "journal"));

        // Locked: writes and Obsidian vault export are rejected at core layer
        assert!(
            store
                .record(
                    "mood",
                    "BLOCKED_WRITE".into(),
                    None,
                    EchoResult {
                        quotes: vec![],
                        reply: String::new(),
                        demo: false,
                    },
                    None,
                )
                .is_err()
        );
        assert!(store.edit_journal(Vec::clear).is_err());
        assert!(store.complete_book(&book1, "letter".into(), None).is_err());
        let vault_dir = dir.path().join("blocked-vault");
        assert!(crate::exporter::export_obsidian_vault(&store.state, &vault_dir).is_err());
        assert!(!vault_dir.exists());
    }

    #[test]
    fn stage02_p0_03_delete_journal_entries_is_atomic_idempotent_and_keeps_tombstone_invariant() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().into()).unwrap();
        store
            .record(
                "mood",
                "ENTRY_A".into(),
                Some("安静".into()),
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
                "mood",
                "ENTRY_B".into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
        let entry_b = store.state.journal[0].clone();
        let entry_a = store.state.journal[1].clone();

        // Direct delete + reinsert via edit_journal clears local tombstone invariant
        store
            .edit_journal(|entries| entries.retain(|e| e.id != entry_a.id))
            .unwrap();
        assert!(store.state.deleted_journal_ids.contains(&entry_a.id));
        store
            .edit_journal(|entries| entries.push(entry_a.clone()))
            .unwrap();
        assert!(
            !store.state.deleted_journal_ids.contains(&entry_a.id),
            "reinserting entry locally must clear local tombstone"
        );

        // Save failure during delete_journal_entries rolls back both journal and tombstones
        fs::remove_file(dir.path().join("state.json")).unwrap();
        fs::create_dir(dir.path().join("state.json")).unwrap();
        assert!(
            store
                .delete_journal_entries(std::slice::from_ref(&entry_a.id))
                .is_err()
        );
        assert!(store.state.journal.iter().any(|e| e.id == entry_a.id));
        assert!(!store.state.deleted_journal_ids.contains(&entry_a.id));
        fs::remove_dir(dir.path().join("state.json")).unwrap();

        // Successful commit deletes exactly once, records tombstone, and leaves entry_b intact
        assert_eq!(
            store
                .delete_journal_entries(std::slice::from_ref(&entry_a.id))
                .unwrap(),
            1
        );
        assert_eq!(
            store
                .delete_journal_entries(std::slice::from_ref(&entry_a.id))
                .unwrap(),
            0
        );
        assert!(!store.state.journal.iter().any(|e| e.id == entry_a.id));
        assert!(store.state.journal.iter().any(|e| e.id == entry_b.id));
        assert_eq!(
            store
                .state
                .deleted_journal_ids
                .iter()
                .filter(|id| *id == &entry_a.id)
                .count(),
            1
        );

        // Reopen SQLite confirms persistence
        let reopened = Store::open(dir.path().into()).unwrap();
        assert!(!reopened.state.journal.iter().any(|e| e.id == entry_a.id));
        assert!(reopened.state.journal.iter().any(|e| e.id == entry_b.id));
        assert!(reopened.state.deleted_journal_ids.contains(&entry_a.id));
    }

    #[test]
    fn stage02_p0_07_and_p0_08_atomic_ticket_update_preserves_other_books_orphans_id_and_date() {
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let mut dev1 = Store::open(dir1.path().into()).unwrap();
        let mut dev2 = Store::open(dir2.path().into()).unwrap();

        let book_a = dev1.install_catalog_book("taohuayuan").unwrap();
        let book_b = dev2.install_catalog_book("chibi-sushi").unwrap();
        dev1.update_book_meta(&book_a, "三体".into(), "刘慈欣".into())
            .unwrap();
        dev2.update_book_meta(&book_b, "三体：黑暗森林".into(), "刘慈欣".into())
            .unwrap();

        // Both finish offline as their first book -> colliding ticket_no = 1, even with book.location == None!
        let tno_a = dev1
            .complete_book(
                &book_a,
                "三体初版完读信".into(),
                Some("给岁月以文明".into()),
            )
            .unwrap();
        let tno_b = dev2
            .complete_book(
                &book_b,
                "黑暗森林完读信".into(),
                Some("宇宙就是一座黑暗森林".into()),
            )
            .unwrap();
        assert_eq!(tno_a, 1);
        assert_eq!(tno_b, 1);
        let ticket_a_orig_id = dev1.state.journal[0].id.clone();
        let ticket_b_orig = dev2.state.journal[0].clone();
        assert_eq!(
            dev1.state.journal[0]
                .location
                .as_ref()
                .map(|l| l.book_id.as_str()),
            Some(book_a.as_str()),
            "book completed without reading CFI must still carry stable book_id in ticket location"
        );

        // Add two same-title different-ID books (小王子) on dev1 and dev2
        let book_c1 = dev1.install_catalog_book("wangwei-autumn").unwrap();
        let book_c2 = dev2.install_catalog_book("walden-solitude").unwrap();
        dev1.update_book_meta(&book_c1, "小王子".into(), "圣埃克苏佩里".into())
            .unwrap();
        dev2.update_book_meta(&book_c2, "小王子".into(), "圣埃克苏佩里".into())
            .unwrap();
        dev1.complete_book(&book_c1, "小王子一版信".into(), Some("驯服一只狐狸".into()))
            .unwrap();
        dev2.complete_book(&book_c2, "小王子二版信".into(), Some("玫瑰独一无二".into()))
            .unwrap();
        let ticket_c1_orig = dev1
            .find_ticket_for_book(&book_c1)
            .cloned()
            .expect("c1 ticket linked");
        let ticket_c2_orig = dev2
            .find_ticket_for_book(&book_c2)
            .cloned()
            .expect("c2 ticket linked");

        // Merge dev2 into dev1
        let snap2 = crate::sync::SyncSnapshot::from_state(&dev2.state, "dev2".into());
        let (merged12, _) = crate::sync::merge_state_with_snapshot(&dev1.state, &snap2);
        dev1.state = merged12;

        // Backdate book_a's original completion date and insert an unlinked orphan legacy ticket (location: None)
        if let Some(t) = dev1
            .state
            .journal
            .iter_mut()
            .find(|e| e.id == ticket_a_orig_id)
        {
            t.created_at = "2025-05-01T10:00:00Z".into();
        }
        if let Some(b) = dev1.state.books.iter_mut().find(|b| b.id == book_a) {
            b.finished_at = Some("2025-05-01T10:00:00Z".into());
        }
        let orphan_ticket = JournalEntry {
            id: "legacy-orphan-ticket-0001".into(),
            created_at: "2024-01-01T08:00:00Z".into(),
            kind: "ticket".into(),
            input: "《三体》· 刘慈欣 · 完读纪念票根 NO.0001".into(),
            mood: Some("完读".into()),
            echo: EchoResult {
                quotes: vec![Quote {
                    id: "ticket-0001".into(),
                    text: "旧孤立票根原文".into(),
                    author: "刘慈欣".into(),
                    work: "三体".into(),
                    edition: "完读纪念票根 NO.0001".into(),
                    chapter: "静夜完读".into(),
                    source: "完读仪式".into(),
                    tags: vec!["完读".into()],
                    spoiler: false,
                }],
                reply: "旧孤立票根信件".into(),
                demo: false,
            },
            location: None,
            favorite: true,
        };
        dev1.state.journal.push(orphan_ticket.clone());
        dev1.save().unwrap();

        let next_ticket_before = dev1.state.next_ticket_no;

        // Inject real save failure on update -> atomic rollback, zero duplicates, zero tombstones
        fs::remove_file(dir1.path().join("state.json")).unwrap();
        fs::create_dir(dir1.path().join("state.json")).unwrap();
        assert!(
            dev1.complete_book(&book_a, "失败不应落盘".into(), Some("不应写入".into()))
                .is_err()
        );
        assert_eq!(
            dev1.find_ticket_for_book(&book_a).unwrap().echo.reply,
            "三体初版完读信"
        );
        assert!(dev1.state.deleted_journal_ids.is_empty());
        fs::remove_dir(dir1.path().join("state.json")).unwrap();

        // Retry + rapid double-update on book_a
        let (u1_no, u1_id) = dev1
            .complete_book_with_target(
                &book_a,
                "三体修订完读信".into(),
                Some("不要回答！".into()),
                Some(&ticket_a_orig_id),
            )
            .unwrap();
        let (u2_no, u2_id) = dev1
            .complete_book_with_target(
                &book_a,
                "三体终版完读信".into(),
                Some("给时光以生命".into()),
                Some(&u1_id),
            )
            .unwrap();
        assert_eq!(u1_no, 1);
        assert_eq!(u2_no, 1);
        assert_eq!(u1_id, ticket_a_orig_id);
        assert_eq!(u2_id, ticket_a_orig_id);
        assert_eq!(dev1.state.next_ticket_no, next_ticket_before);
        assert!(
            dev1.state.deleted_journal_ids.is_empty(),
            "updating a ticket must never write tombstones"
        );

        // Verify book_a has exactly 1 ticket, original ID, original date 2025-05-01, updated content
        let book_a_tickets: Vec<_> = dev1
            .state
            .journal
            .iter()
            .filter(|e| {
                e.kind == "ticket" && e.location.as_ref().is_some_and(|l| l.book_id == book_a)
            })
            .collect();
        assert_eq!(book_a_tickets.len(), 1);
        assert_eq!(book_a_tickets[0].id, ticket_a_orig_id);
        assert_eq!(book_a_tickets[0].created_at, "2025-05-01T10:00:00Z");
        assert_eq!(book_a_tickets[0].echo.reply, "三体终版完读信");
        assert_eq!(book_a_tickets[0].echo.quotes[0].text, "给时光以生命");

        // Verify book_b, book_c1, book_c2, and orphan_ticket are 100% untouched field-for-field
        let after_b = dev1
            .state
            .journal
            .iter()
            .find(|e| e.id == ticket_b_orig.id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(after_b).unwrap(),
            serde_json::to_value(&ticket_b_orig).unwrap()
        );
        let after_c1 = dev1
            .state
            .journal
            .iter()
            .find(|e| e.id == ticket_c1_orig.id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(after_c1).unwrap(),
            serde_json::to_value(&ticket_c1_orig).unwrap()
        );
        let after_c2 = dev1
            .state
            .journal
            .iter()
            .find(|e| e.id == ticket_c2_orig.id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(after_c2).unwrap(),
            serde_json::to_value(&ticket_c2_orig).unwrap()
        );
        let after_orphan = dev1
            .state
            .journal
            .iter()
            .find(|e| e.id == orphan_ticket.id)
            .unwrap();
        assert_eq!(
            serde_json::to_value(after_orphan).unwrap(),
            serde_json::to_value(&orphan_ticket).unwrap()
        );

        // Sync dev1 back to dev2 and reopen both stores
        let snap1 = crate::sync::SyncSnapshot::from_state(&dev1.state, "dev1".into());
        let (merged21, report21) = crate::sync::merge_state_with_snapshot(&dev2.state, &snap1);
        assert!(report21.changed_local);
        dev2.state = merged21;
        dev2.save().unwrap();

        let reopen1 = Store::open(dir1.path().into()).unwrap();
        let reopen2 = Store::open(dir2.path().into()).unwrap();
        for store in [&reopen1, &reopen2] {
            let ta = store.find_ticket_for_book(&book_a).unwrap();
            assert_eq!(ta.id, ticket_a_orig_id);
            assert_eq!(ta.created_at, "2025-05-01T10:00:00Z");
            assert_eq!(ta.echo.reply, "三体终版完读信");
            assert_eq!(ta.echo.quotes[0].text, "给时光以生命");
            let tb = store.find_ticket_for_book(&book_b).unwrap();
            assert_eq!(tb.id, ticket_b_orig.id);
            assert_eq!(tb.echo.reply, ticket_b_orig.echo.reply);
            assert!(store.state.journal.iter().any(|e| e.id == orphan_ticket.id));
            assert!(store.state.deleted_journal_ids.is_empty());
        }
    }

    #[test]
    fn stage06_p1_07_and_p1_08_fts_excludes_demo_and_ticket_no_and_surfaces_fault_until_repaired() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let mut store = Store::open(data.clone()).unwrap();
        let book_id = store.install_catalog_book("starlight-post").unwrap();
        // Ticket with NO.0001 in stored input, real excerpt & real letter
        store
            .complete_book(
                &book_id,
                "旧票真信：灯火与晚风相伴。".into(),
                Some("星光落在木桌的纸页上".into()),
            )
            .unwrap();
        // Legacy demo entry with pre-written reflection & poem
        let demo_echo = crate::echo::respond("月", Some("疲惫"));
        let demo_phrase = "今天走到这里";
        assert!(demo_echo.reply.contains(demo_phrase));
        store
            .record(
                "mood",
                "雨声停了".into(),
                Some("疲惫".into()),
                demo_echo,
                None,
            )
            .unwrap();
        // User-written text with user NO.0001, #tag, real poem & authorized AI reply
        store
            .record(
                "mood",
                "自编序列 NO.0001 #星夜 举头望明月低头思故乡".into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: "授权回信：月色清澈如水。".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        // Demo pre-written reflection MUST NOT be recalled by FTS
        let demo_hits = store.search_memories(demo_phrase, 10).unwrap();
        assert!(
            demo_hits.is_empty(),
            "demo template reply must not be indexed in memory_fts: {demo_hits:?}"
        );
        // Ticket system NO.0001 MUST NOT match the ticket row; only the user-authored NO.0001 note matches
        let no_hits = store.search_memories("NO.0001", 10).unwrap();
        assert_eq!(no_hits.len(), 1);
        assert!(no_hits[0].excerpt.contains("自编序列 NO.0001"));
        // Real ticket excerpt & completion letter ARE indexed cleanly without NO.0001
        let ticket_hits = store.search_memories("星光落在木桌", 10).unwrap();
        assert_eq!(ticket_hits.len(), 1);
        assert!(!ticket_hits[0].excerpt.contains("NO.0001"));
        assert_eq!(
            ticket_hits[0].note.as_deref(),
            Some("旧票真信：灯火与晚风相伴。")
        );
        // Rebuilding FTS preserves exact same clean index
        store.db_optimize_and_rebuild().unwrap();
        assert!(store.search_memories(demo_phrase, 10).unwrap().is_empty());
        assert_eq!(store.search_memories("星光落在木桌", 10).unwrap().len(), 1);

        // P1-08: Real FTS fault injection surfaces Err instead of silent empty Vec, and repair recovers
        store.drop_memory_fts_for_test().unwrap();
        assert!(
            store
                .recall_related_memories_for_book("星光落在木桌的纸页上", 12, None)
                .is_err()
        );
        store.db_optimize_and_rebuild().unwrap();
        let recovered = store
            .recall_related_memories_for_book("星光落在木桌的纸页上", 12, None)
            .unwrap();
        assert!(!recovered.is_empty());

        // P0-12: update_journal_entry_reply updates target entry only, respects lock, and persists
        let target_id = store.state.journal[0].id.clone();
        let other_id = store.state.journal[1].id.clone();
        let other_before = store.state.journal[1].echo.reply.clone();
        store.state.journal_locked = true;
        assert!(
            store
                .update_journal_entry_reply(
                    &target_id,
                    EchoResult {
                        quotes: vec![],
                        reply: "锁态不可写".into(),
                        demo: false,
                    }
                )
                .is_err()
        );
        store.state.journal_locked = false;
        assert!(
            store
                .update_journal_entry_reply(
                    &target_id,
                    EchoResult {
                        quotes: vec![],
                        reply: "更新后的单条心情回复".into(),
                        demo: false,
                    }
                )
                .unwrap()
        );
        let reopened = Store::open(data).unwrap();
        assert_eq!(
            reopened
                .state
                .journal
                .iter()
                .find(|e| e.id == target_id)
                .unwrap()
                .echo
                .reply,
            "更新后的单条心情回复"
        );
        assert_eq!(
            reopened
                .state
                .journal
                .iter()
                .find(|e| e.id == other_id)
                .unwrap()
                .echo
                .reply,
            other_before
        );
    }
    #[test]
    fn record_session_persists_rich_fields_and_recent_windows() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        let book_id = store.install_catalog_book("wangwei-autumn").unwrap();

        store
            .record_session(SessionDraft {
                book_id: Some(book_id.clone()),
                date: "2026-12-18".into(),
                minutes: 40,
                words: 4400,
                start_cfi: Some("epubcfi(/6/2!/4/2/1:0)".into()),
                end_cfi: Some("epubcfi(/6/4!/4/2/1:0)".into()),
                start_chapter: Some("山居秋暝".into()),
                end_chapter: Some("终南别业".into()),
                source: "local".into(),
                session_kind: "read".into(),
                theme_id: Some("forest".into()),
            })
            .unwrap();
        // 0 分钟不入库（与既有分钟级语义一致），也不产生除零。
        store
            .record_session(SessionDraft {
                book_id: Some(book_id.clone()),
                date: "2026-12-18".into(),
                ..SessionDraft::default()
            })
            .unwrap();
        assert_eq!(store.state.reading_sessions.len(), 1);
        // 旧入口保持可用，新字段取默认值。
        store
            .record_reading_session(Some(book_id.clone()), 20, "2026-12-19", None)
            .unwrap();
        // 8 天前的会话：只在 30 天窗口内。
        store
            .record_reading_session(Some(book_id.clone()), 10, "2026-12-11", None)
            .unwrap();

        let reopened = Store::open(root).unwrap();
        assert_eq!(reopened.state.reading_sessions.len(), 3);
        let first = &reopened.state.reading_sessions[0];
        assert_eq!(first.words, 4400);
        assert_eq!(first.wpm, 110);
        assert_eq!(first.start_cfi.as_deref(), Some("epubcfi(/6/2!/4/2/1:0)"));
        assert_eq!(first.end_cfi.as_deref(), Some("epubcfi(/6/4!/4/2/1:0)"));
        assert_eq!(first.start_chapter.as_deref(), Some("山居秋暝"));
        assert_eq!(first.end_chapter.as_deref(), Some("终南别业"));
        assert_eq!(first.source, "local");
        assert_eq!(first.session_kind, "read");
        let legacy = &reopened.state.reading_sessions[1];
        assert_eq!((legacy.words, legacy.wpm), (0, 0));
        assert_eq!(legacy.source, "local");
        assert_eq!(legacy.session_kind, "read");

        // 近 7 天（含今天）：2026-12-13..=2026-12-19。
        let week = reopened.recent_session_window(7, "2026-12-19").unwrap();
        assert_eq!(
            (week.from.as_str(), week.to.as_str()),
            ("2026-12-13", "2026-12-19")
        );
        assert_eq!(week.sessions.len(), 2);
        assert_eq!(week.total_minutes, 60);
        assert_eq!(week.total_words, 4400);
        assert_eq!(week.average_wpm, 73);
        assert_eq!(week.daily.len(), 2);
        assert_eq!(week.daily[0].key, "2026-12-18");
        assert_eq!(week.daily[0].average_wpm, 110);
        assert_eq!(week.daily[1].key, "2026-12-19");
        assert_eq!(week.daily[1].words, 0);
        assert_eq!(week.weekly.len(), 1);
        assert_eq!(week.weekly[0].key, "2026-12-14");

        // 近 30 天把更早的会话一并纳入；周桶按周一归档。
        let month = reopened.recent_session_window(30, "2026-12-19").unwrap();
        assert_eq!(month.from, "2026-11-20");
        assert_eq!(month.sessions.len(), 3);
        assert_eq!(month.total_minutes, 70);
        assert_eq!(
            month
                .weekly
                .iter()
                .map(|b| b.key.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-12-07", "2026-12-14"]
        );

        // 非法日期不静默返回空窗口。
        assert!(reopened.recent_session_window(7, "2026-13-01").is_err());
        assert!(reopened.recent_session_window(7, "not-a-date").is_err());
    }

    #[test]
    fn legacy_session_rows_without_new_fields_load_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        fs::create_dir_all(&root).unwrap();
        let legacy = serde_json::json!({
            "version": 2,
            "reading_sessions": [{
                "id": "legacy-1",
                "book_id": null,
                "date": "2026-12-14",
                "minutes": 25,
                "recorded_at": "2026-12-14T21:00:00Z"
            }]
        });
        fs::write(
            root.join("state.json"),
            serde_json::to_vec_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let store = Store::open(root).unwrap();
        let session = &store.state.reading_sessions[0];
        assert_eq!((session.words, session.wpm), (0, 0));
        assert_eq!(session.start_cfi, None);
        assert_eq!(session.end_chapter, None);
        assert_eq!(session.source, "local");
        assert_eq!(session.session_kind, "read");

        let window = store.session_window("2026-12-01", "2026-12-31").unwrap();
        assert_eq!(window.sessions.len(), 1);
        assert_eq!(window.sessions[0].minutes, 25);
        assert_eq!(window.sessions[0].source, "local");
        // 月度静读日历（契约 24）口径不变。
        let monthly = store.monthly_reading_summary("2026-12").unwrap();
        assert_eq!(monthly.total_minutes, 25);
        assert_eq!(monthly.active_days, 1);
    }
}
