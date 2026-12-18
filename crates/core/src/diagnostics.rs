use crate::{
    e2ee,
    library::{pack, safe_path},
    model::now,
    store::{Store, atomic_write},
    sync::{SyncSnapshot, merge_state_with_snapshot},
};
use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{Cursor, Read},
    path::Path,
};
use zip::ZipArchive;

pub const BACKUP_FORMAT: &str = "glow-backup-v1";
const BACKUP_MANIFEST_FILE: &str = "manifest.json";
const BACKUP_SNAPSHOT_PLAIN: &str = "snapshot.json";
const BACKUP_SNAPSHOT_ENC: &str = "snapshot.glowenc";
const MAX_BACKUP_BOOK_BYTES: u64 = 64 * 1024 * 1024;
const MAX_BACKUP_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HealthReport {
    pub db_ok: bool,
    pub db_bytes: u64,
    pub schema_version: String,
    pub fts_indexed_count: usize,
    pub book_count: usize,
    pub highlight_count: usize,
    pub journal_count: usize,
    pub session_count: usize,
    pub custom_theme_count: usize,
    pub books_bytes: u64,
    pub tts_cache_files: usize,
    pub tts_cache_bytes: u64,
    pub themes_bytes: u64,
    pub total_bytes: u64,
    pub missing_book_titles: Vec<String>,
    pub orphan_book_dirs: Vec<String>,
    pub reclaimable_bytes: u64,
    pub e2ee_enabled: bool,
    pub has_sync_passphrase: bool,
    pub sync_mode: String,
}

impl HealthReport {
    pub fn is_healthy(&self) -> bool {
        self.db_ok && self.missing_book_titles.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub db_ok: bool,
    pub fts_indexed_count: usize,
    pub orphans_removed: usize,
    pub reclaimed_bytes: u64,
    pub db_bytes_after: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupManifest {
    pub format: String,
    pub app_version: String,
    pub created_at: String,
    pub encrypted: bool,
    pub book_count: usize,
    pub journal_count: usize,
    pub highlight_count: usize,
    pub book_files_included: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReport {
    pub path: String,
    pub encrypted: bool,
    pub archive_bytes: u64,
    pub book_count: usize,
    pub book_files_included: usize,
    pub journal_count: usize,
    pub highlight_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    pub encrypted: bool,
    pub books_added: usize,
    pub books_updated: usize,
    pub highlights_merged: usize,
    pub journal_added: usize,
    pub themes_added: usize,
    pub book_files_restored: usize,
    pub summary: String,
}

fn dir_stats(root: &Path) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let Ok(entries) = fs::read_dir(root) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                files += 1;
                bytes = bytes.saturating_add(meta.len());
            } else if meta.is_dir() {
                let (sub_f, sub_b) = dir_stats(&path);
                files += sub_f;
                bytes = bytes.saturating_add(sub_b);
            }
        }
    }
    (files, bytes)
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{} KB", bytes.div_ceil(1024))
    } else {
        format!("{bytes} B")
    }
}

impl Store {
    /// Runs a fast, read-only local storage & SQLite health audit.
    pub fn health_report(&self) -> Result<HealthReport> {
        let (db_ok, fts_indexed_count, schema_version) = self.db_health_metrics()?;

        let db_bytes = fs::metadata(self.root.join("glow.db"))
            .map(|m| m.len())
            .unwrap_or(0)
            + fs::metadata(self.root.join("glow.db-wal"))
                .map(|m| m.len())
                .unwrap_or(0);

        let books_root = self.root.join("books");
        let (_, books_bytes) = dir_stats(&books_root);
        let (tts_cache_files, tts_cache_bytes) = dir_stats(&self.root.join("tts_cache"));
        let (_, themes_bytes) = dir_stats(&self.root.join("themes"));

        let active_ids: HashSet<&str> = self.state.books.iter().map(|b| b.id.as_str()).collect();

        let mut missing_book_titles = Vec::new();
        let mut highlight_count = 0usize;
        for book in &self.state.books {
            highlight_count += book.highlights.len();
            if !books_root.join(&book.id).join("book.epub").exists() {
                missing_book_titles.push(book.title.clone());
            }
        }

        let mut orphan_book_dirs = Vec::new();
        let mut reclaimable_bytes = 0u64;
        if let Ok(entries) = fs::read_dir(&books_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && !active_ids.contains(name)
                {
                    let (_, bytes) = dir_stats(&path);
                    reclaimable_bytes = reclaimable_bytes.saturating_add(bytes);
                    orphan_book_dirs.push(name.to_owned());
                }
            }
        }
        orphan_book_dirs.sort();

        let secrets = self.load_secrets();
        let total_bytes = db_bytes
            .saturating_add(books_bytes)
            .saturating_add(tts_cache_bytes)
            .saturating_add(themes_bytes);

        Ok(HealthReport {
            db_ok,
            db_bytes,
            schema_version,
            fts_indexed_count,
            book_count: self.state.books.len(),
            highlight_count,
            journal_count: self.state.journal.len(),
            session_count: self.state.reading_sessions.len(),
            custom_theme_count: self.state.custom_themes.len(),
            books_bytes,
            tts_cache_files,
            tts_cache_bytes,
            themes_bytes,
            total_bytes,
            missing_book_titles,
            orphan_book_dirs,
            reclaimable_bytes,
            e2ee_enabled: self.state.sync.e2ee_enabled,
            has_sync_passphrase: !secrets.sync_passphrase.trim().is_empty(),
            sync_mode: self.state.sync.mode.clone(),
        })
    }

    /// Rebuilds the SQLite FTS5 memory index, runs WAL checkpoint + VACUUM, and safely removes
    /// unreferenced orphan folders inside `books/` (never touching active books or user originals).
    pub fn repair_and_optimize(&mut self) -> Result<RepairReport> {
        let (db_ok, fts_indexed_count) = self.db_optimize_and_rebuild()?;

        let active_ids: HashSet<String> = self.state.books.iter().map(|b| b.id.clone()).collect();
        let books_root = self.root.join("books");
        let mut orphans_removed = 0usize;
        let mut reclaimed_bytes = 0u64;
        if let Ok(entries) = fs::read_dir(&books_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir()
                    && let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && !active_ids.contains(name)
                {
                    let (_, bytes) = dir_stats(&path);
                    if fs::remove_dir_all(&path).is_ok() {
                        orphans_removed += 1;
                        reclaimed_bytes = reclaimed_bytes.saturating_add(bytes);
                    }
                }
            }
        }

        let db_bytes_after = fs::metadata(self.root.join("glow.db"))
            .map(|m| m.len())
            .unwrap_or(0);

        Ok(RepairReport {
            db_ok,
            fts_indexed_count,
            orphans_removed,
            reclaimed_bytes,
            db_bytes_after,
        })
    }

    /// Exports a portable `.glowbackup` full archive containing the secret-free snapshot plus
    /// book EPUBs and custom covers. When `passphrase` is provided, both snapshot and book assets
    /// are AEAD-encrypted with `AES-256-GCM` (`glow-e2ee-v1`).
    pub fn export_full_backup(
        &self,
        dest: &Path,
        passphrase: Option<&str>,
    ) -> Result<BackupReport> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，已拒绝导出包含手账的完整备份包；请先解锁手账后再试。"
        );
        let pass = passphrase.map(str::trim).filter(|s| !s.is_empty());
        ensure!(
            !(self.state.sync.e2ee_enabled && pass.is_none()),
            "已开启端到端加密但未提供同步密钥，已中止完整备份导出。"
        );
        let encrypted = pass.is_some();

        let snapshot = SyncSnapshot::from_state(&self.state, "GlowBackup".into());
        let snap_plain = serde_json::to_vec_pretty(&snapshot)?;

        let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        if let Some(p) = pass {
            let enc = e2ee::encrypt_bytes(&snap_plain, p, e2ee::AAD_BACKUP_SNAPSHOT)?;
            files.insert(BACKUP_SNAPSHOT_ENC.into(), enc);
        } else {
            files.insert(BACKUP_SNAPSHOT_PLAIN.into(), snap_plain);
        }

        let mut book_files_included = 0usize;
        let mut running_total = 0u64;
        let books_root = self.root.join("books");
        // 与快照保持一致：未核验来源的书既不进快照，也不进备份包（brief §2.5）。
        let included_book_ids: HashSet<&str> =
            snapshot.books.iter().map(|book| book.id.as_str()).collect();
        for book in &self.state.books {
            if !included_book_ids.contains(book.id.as_str()) {
                continue;
            }
            let book_dir = books_root.join(&book.id);
            let epub_path = book_dir.join("book.epub");
            if let Ok(meta) = fs::metadata(&epub_path)
                && meta.is_file()
                && meta.len() <= MAX_BACKUP_BOOK_BYTES
                && running_total.saturating_add(meta.len()) <= MAX_BACKUP_TOTAL_BYTES
            {
                let raw = fs::read(&epub_path)?;
                running_total = running_total.saturating_add(raw.len() as u64);
                let rel = format!("books/{}/book.epub", book.id);
                if let Some(p) = pass {
                    let enc = e2ee::encrypt_bytes(&raw, p, &e2ee::backup_asset_aad(&rel))?;
                    files.insert(format!("{rel}.glowenc"), enc);
                } else {
                    files.insert(rel, raw);
                }
                book_files_included += 1;
            }
            if let Some(cover_name) = &book.cover
                && !cover_name.contains('/')
                && !cover_name.contains('\\')
                && !cover_name.contains("..")
            {
                let cover_path = book_dir.join(cover_name);
                if let Ok(meta) = fs::metadata(&cover_path)
                    && meta.is_file()
                    && meta.len() <= 8 * 1024 * 1024
                {
                    let raw = fs::read(&cover_path)?;
                    let rel = format!("books/{}/{}", book.id, cover_name);
                    if let Some(p) = pass {
                        let enc = e2ee::encrypt_bytes(&raw, p, &e2ee::backup_asset_aad(&rel))?;
                        files.insert(format!("{rel}.glowenc"), enc);
                    } else {
                        files.insert(rel, raw);
                    }
                }
            }
        }

        let highlight_count: usize = snapshot.books.iter().map(|b| b.highlights.len()).sum();
        let manifest = BackupManifest {
            format: BACKUP_FORMAT.into(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            created_at: now(),
            encrypted,
            book_count: snapshot.books.len(),
            journal_count: self.state.journal.len(),
            highlight_count,
            book_files_included,
        };
        files.insert(
            BACKUP_MANIFEST_FILE.into(),
            serde_json::to_vec_pretty(&manifest)?,
        );

        let archive_bytes = pack(&files)?;
        atomic_write(dest, &archive_bytes)?;

        Ok(BackupReport {
            path: dest.to_string_lossy().into_owned(),
            encrypted,
            archive_bytes: archive_bytes.len() as u64,
            book_count: manifest.book_count,
            book_files_included,
            journal_count: manifest.journal_count,
            highlight_count,
        })
    }

    /// Reads only the unencrypted `manifest.json` header of a `.glowbackup` file.
    pub fn inspect_backup(src: &Path) -> Result<BackupManifest> {
        let raw = fs::read(src).context("无法读取备份文件")?;
        let mut archive =
            ZipArchive::new(Cursor::new(raw)).context("备份文件不是有效的 ZIP 归档")?;
        let entry = archive
            .by_name(BACKUP_MANIFEST_FILE)
            .map_err(|_| anyhow!("该文件缺少微光备份清单 manifest.json"))?;
        let mut buf = Vec::new();
        entry.take(256 * 1024).read_to_end(&mut buf)?;
        let manifest: BackupManifest =
            serde_json::from_slice(&buf).context("备份清单 manifest.json 格式损坏")?;
        ensure!(
            manifest.format == BACKUP_FORMAT,
            "不支持的备份版本：{}",
            manifest.format
        );
        Ok(manifest)
    }

    /// Losslessly restores a `.glowbackup` archive into this store by merging snapshots and
    /// restoring any missing EPUB / cover files, then persisting to SQLite + FTS5.
    pub fn restore_backup(
        &mut self,
        src: &Path,
        passphrase: Option<&str>,
    ) -> Result<RestoreReport> {
        ensure!(
            !self.state.journal_locked,
            "手账私密锁已开启，已拒绝恢复完整备份包；请先解锁手账后再试。"
        );
        let raw = fs::read(src).context("无法读取备份文件")?;
        ensure!(
            raw.len() as u64 <= MAX_BACKUP_TOTAL_BYTES,
            "备份文件体积超出安全上限（512 MB）"
        );
        let mut archive =
            ZipArchive::new(Cursor::new(raw)).context("备份文件不是有效的 ZIP 归档")?;

        let mut entries: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut total_unpacked = 0u64;
        for i in 0..archive.len() {
            let file = archive.by_index(i)?;
            let name = file.name().to_owned();
            if file.is_dir() {
                continue;
            }
            ensure!(safe_path(&name), "备份包包含非法路径，已拒绝恢复");
            let mut buf = Vec::new();
            file.take(MAX_BACKUP_BOOK_BYTES + 1024 * 1024)
                .read_to_end(&mut buf)?;
            total_unpacked = total_unpacked.saturating_add(buf.len() as u64);
            ensure!(
                total_unpacked <= MAX_BACKUP_TOTAL_BYTES,
                "备份解压后总体积超出安全上限"
            );
            entries.insert(name, buf);
        }

        let manifest_bytes = entries
            .get(BACKUP_MANIFEST_FILE)
            .ok_or_else(|| anyhow!("备份包缺少 manifest.json"))?;
        let manifest: BackupManifest =
            serde_json::from_slice(manifest_bytes).context("备份清单格式损坏")?;
        ensure!(
            manifest.format == BACKUP_FORMAT,
            "不支持的备份版本：{}",
            manifest.format
        );

        let pass = passphrase.map(str::trim).filter(|s| !s.is_empty());
        let snapshot: SyncSnapshot = if manifest.encrypted
            || entries.contains_key(BACKUP_SNAPSHOT_ENC)
        {
            let p = pass.ok_or_else(|| {
                anyhow!("该备份已开启零知识端到端加密，请先在同步设置中填写您的同步密钥后再恢复。")
            })?;
            let enc = entries
                .get(BACKUP_SNAPSHOT_ENC)
                .ok_or_else(|| anyhow!("加密备份包缺少 snapshot.glowenc"))?;
            let plain = e2ee::decrypt_bytes(enc, p, e2ee::AAD_BACKUP_SNAPSHOT)?;
            serde_json::from_slice(&plain).context("解密后的备份快照损坏")?
        } else {
            let plain = entries
                .get(BACKUP_SNAPSHOT_PLAIN)
                .ok_or_else(|| anyhow!("备份包缺少 snapshot.json"))?;
            serde_json::from_slice(plain).context("备份快照格式损坏")?
        };

        let (merged_state, merge_report) = merge_state_with_snapshot(&self.state, &snapshot);

        // Restore book EPUBs and covers for any active books in the merged state
        let valid_book_ids: HashSet<&str> =
            merged_state.books.iter().map(|b| b.id.as_str()).collect();
        let mut book_files_restored = 0usize;
        for (name, bytes) in &entries {
            if !name.starts_with("books/") {
                continue;
            }
            let (rel_plain, is_enc) = if let Some(stripped) = name.strip_suffix(".glowenc") {
                (stripped, true)
            } else {
                (name.as_str(), false)
            };
            let parts: Vec<&str> = rel_plain.split('/').collect();
            if parts.len() != 3 || !valid_book_ids.contains(parts[1]) {
                continue;
            }
            let book_id = parts[1];
            let file_name = parts[2];
            if file_name != "book.epub" && !file_name.starts_with("cover.") {
                continue;
            }
            let target = self.root.join("books").join(book_id).join(file_name);
            if target.exists() {
                continue;
            }
            let final_bytes = if is_enc {
                let p = pass.ok_or_else(|| anyhow!("缺少端到端解密密钥"))?;
                e2ee::decrypt_bytes(bytes, p, &e2ee::backup_asset_aad(rel_plain))?
            } else {
                bytes.clone()
            };
            atomic_write(&target, &final_bytes)?;
            if file_name == "book.epub" {
                book_files_restored += 1;
            }
        }

        self.state = merged_state;
        self.save()?;

        let mut summary = merge_report.summary();
        if book_files_restored > 0 {
            summary.push_str(&format!("（恢复电子书文件 {book_files_restored} 本）"));
        }

        Ok(RestoreReport {
            encrypted: manifest.encrypted,
            books_added: merge_report.books_added,
            books_updated: merge_report.books_updated,
            highlights_merged: merge_report.highlights_merged,
            journal_added: merge_report.journal_added,
            themes_added: merge_report.themes_added,
            book_files_restored,
            summary,
        })
    }

    /// Generates a strictly privacy-safe, sanitized JSON diagnostic report suitable for
    /// troubleshooting support tickets: contains ONLY aggregate counts, OS/arch, SQLite/FTS5
    /// health, storage footprint, and redacted crash log tail — NEVER book titles, notes,
    /// journal content, personal file paths, API keys, tokens, or sync passphrases.
    pub fn render_sanitized_diagnostics_json(&self) -> Result<String> {
        let report = self.health_report()?;
        let root_str = self.root.to_string_lossy().into_owned();
        let crash_tail = fs::read_to_string(self.root.join("last-crash.log"))
            .ok()
            .map(|raw| {
                let redacted = raw.replace(&root_str, "<GLOW_DATA_DIR>");
                redacted
                    .lines()
                    .rev()
                    .take(20)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .filter(|s| !s.trim().is_empty());

        let payload = serde_json::json!({
            "format": "glow-diagnostics-v1",
            "generated_at": now(),
            "app_version": env!("CARGO_PKG_VERSION"),
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "locale": self.state.locale,
            "sqlite": {
                "integrity_ok": report.db_ok,
                "schema_version": report.schema_version,
                "db_bytes": report.db_bytes,
                "fts_indexed_count": report.fts_indexed_count,
            },
            "storage": {
                "total_bytes": report.total_bytes,
                "books_bytes": report.books_bytes,
                "tts_cache_files": report.tts_cache_files,
                "tts_cache_bytes": report.tts_cache_bytes,
                "themes_bytes": report.themes_bytes,
                "orphan_dir_count": report.orphan_book_dirs.len(),
                "missing_book_file_count": report.missing_book_titles.len(),
                "reclaimable_bytes": report.reclaimable_bytes,
            },
            "counts": {
                "books": report.book_count,
                "highlights": report.highlight_count,
                "journal_entries": report.journal_count,
                "reading_sessions": report.session_count,
                "custom_themes": report.custom_theme_count,
                "opds_feeds": self.state.opds_feeds.len(),
                "rss_feeds": self.state.rss_feeds.len(),
            },
            "features": {
                "ai_provider": self.state.ai.provider,
                "tts_provider": self.state.tts.provider,
                "sync_mode": report.sync_mode,
                "e2ee_enabled": report.e2ee_enabled,
                "has_sync_passphrase": report.has_sync_passphrase,
                "journal_locked": self.state.journal_locked,
            },
            "last_crash_tail_redacted": crash_tail,
        });
        serde_json::to_string_pretty(&payload).context("序列化脱敏诊断报告失败")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EchoResult;

    #[test]
    fn sanitized_diagnostics_json_contains_zero_titles_notes_paths_or_secrets() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        let book_id = store.install_catalog_book("taohuayuan").unwrap();
        store
            .add_highlight_styled(
                &book_id,
                "绝密私人划线内容".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:8)".into(),
                None,
                Some("绝密批注".into()),
            )
            .unwrap();
        store
            .save_secrets(&crate::model::LocalSecrets {
                ai_api_key: "sk-never-leak-ai".into(),
                github_token: "ghp-never-leak-gh".into(),
                sync_passphrase: "GLOW-NEVER-LEAK-KEY".into(),
            })
            .unwrap();
        fs::write(
            dir.path().join("last-crash.log"),
            format!("panic at {}/glow.db", dir.path().display()),
        )
        .unwrap();

        let json = store.render_sanitized_diagnostics_json().unwrap();
        assert!(json.contains("\"glow-diagnostics-v1\""));
        assert!(json.contains("<GLOW_DATA_DIR>/glow.db"));
        assert!(!json.contains("归园田居与桃花源"));
        assert!(!json.contains("绝密私人划线内容"));
        assert!(!json.contains("绝密批注"));
        assert!(!json.contains("sk-never-leak-ai"));
        assert!(!json.contains("ghp-never-leak-gh"));
        assert!(!json.contains("GLOW-NEVER-LEAK-KEY"));
        assert!(!json.contains(&dir.path().to_string_lossy().to_string()));
    }

    #[test]
    fn health_diagnostics_detects_orphans_and_repairs_sqlite_and_fts5() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().to_path_buf()).unwrap();
        let book_id = store.install_catalog_book("taohuayuan").unwrap();
        store
            .add_highlight_styled(
                &book_id,
                "林尽水源，便得一山。".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:10)".into(),
                Some("amber".into()),
                Some("初入桃花源".into()),
            )
            .unwrap();

        // Create a leftover orphan directory inside books/
        let orphan_dir = dir.path().join("books").join("orphan-deleted-id");
        fs::create_dir_all(&orphan_dir).unwrap();
        fs::write(orphan_dir.join("stale.bin"), vec![0x42u8; 4096]).unwrap();

        let report = store.health_report().unwrap();
        assert!(report.db_ok);
        assert!(report.is_healthy());
        assert_eq!(report.book_count, 1);
        assert_eq!(report.highlight_count, 1);
        assert!(report.fts_indexed_count >= 1);
        assert_eq!(report.orphan_book_dirs, vec!["orphan-deleted-id"]);
        assert_eq!(report.reclaimable_bytes, 4096);

        let repair = store.repair_and_optimize().unwrap();
        assert!(repair.db_ok);
        assert_eq!(repair.orphans_removed, 1);
        assert_eq!(repair.reclaimed_bytes, 4096);
        assert!(!orphan_dir.exists());

        let after = store.health_report().unwrap();
        assert!(after.orphan_book_dirs.is_empty());
        assert!(
            dir.path()
                .join("books")
                .join(&book_id)
                .join("book.epub")
                .exists()
        );
    }

    #[test]
    fn encrypted_full_backup_rejects_wrong_passphrase_and_restores_losslessly() {
        let tmp = tempfile::tempdir().unwrap();
        let dir_a = tmp.path().join("device-a");
        let dir_b = tmp.path().join("device-b");
        let backup_path = tmp.path().join("my-study.glowbackup");

        let mut store_a = Store::open(dir_a).unwrap();
        let book_id = store_a.install_catalog_book("chibi-sushi").unwrap();
        store_a
            .add_highlight_styled(
                &book_id,
                "惟江上之清风，与山间之明月。".into(),
                "epubcfi(/6/2!/4/4,/1:0,/1:12)".into(),
                Some("sage".into()),
                Some("江上清风笔记".into()),
            )
            .unwrap();
        store_a
            .record(
                "mood",
                "夜雨读书很安心".into(),
                Some("平静".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "慢慢来".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        let pass = e2ee::generate_recovery_passphrase();
        let exported = store_a
            .export_full_backup(&backup_path, Some(&pass))
            .unwrap();
        assert!(exported.encrypted);
        assert_eq!(exported.book_count, 1);
        assert_eq!(exported.book_files_included, 1);
        assert_eq!(exported.journal_count, 1);
        assert_eq!(exported.highlight_count, 1);

        let manifest = Store::inspect_backup(&backup_path).unwrap();
        assert!(manifest.encrypted);
        assert_eq!(manifest.book_count, 1);

        // Fresh device B already has its own local journal entry -> restore must merge without losing it!
        let mut store_b = Store::open(dir_b.clone()).unwrap();
        store_b
            .record(
                "mood",
                "新设备自己的笔记".into(),
                Some("希望".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "欢迎回来".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        // Missing or wrong passphrase must fail safely
        assert!(store_b.restore_backup(&backup_path, None).is_err());
        assert!(
            store_b
                .restore_backup(&backup_path, Some("WRONG-KEY-1234"))
                .is_err()
        );
        assert_eq!(store_b.state.books.len(), 0);
        assert_eq!(store_b.state.journal.len(), 1);

        // Correct passphrase restores EPUB + merges highlights + keeps both journal entries + indexes FTS5
        let restored = store_b.restore_backup(&backup_path, Some(&pass)).unwrap();
        assert!(restored.encrypted);
        assert_eq!(restored.books_added, 1);
        assert_eq!(restored.journal_added, 1);
        assert_eq!(restored.book_files_restored, 1);
        assert_eq!(store_b.state.books.len(), 1);
        assert_eq!(store_b.state.journal.len(), 2);
        assert!(
            dir_b
                .join("books")
                .join(&book_id)
                .join("book.epub")
                .exists()
        );

        // Verify FTS5 immediately searches restored Chinese highlight!
        let hits = store_b.search_memories("江上清风", 5).unwrap();
        assert!(!hits.is_empty());
    }

    #[test]
    fn backup_excludes_radio_bg_and_webview_radio() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("data");
        let mut store = Store::open(root.clone()).unwrap();
        store.state.radio.custom_bg_file = Some("secret-rain.png".into());
        store.save().unwrap();

        fs::create_dir_all(root.join("radio_bg")).unwrap();
        fs::write(root.join("radio_bg").join("secret-rain.png"), b"PNGDATA").unwrap();
        fs::create_dir_all(root.join("webview_radio").join("EBWebView")).unwrap();
        fs::write(
            root.join("webview_radio")
                .join("EBWebView")
                .join("cache.bin"),
            b"CACHE",
        )
        .unwrap();
        fs::create_dir_all(root.join("webview")).unwrap();
        fs::write(root.join("webview").join("reader_cache.bin"), b"RCACHE").unwrap();

        let backup_path = temp.path().join("export.glowbackup");
        store.export_full_backup(&backup_path, None).unwrap();

        let bytes = fs::read(&backup_path).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut names = Vec::new();
        for idx in 0..archive.len() {
            let mut file = archive.by_index(idx).unwrap();
            let name = file.name().to_owned();
            assert!(!name.contains("radio_bg"), "unexpected entry: {name}");
            assert!(!name.contains("webview_radio"), "unexpected entry: {name}");
            assert!(!name.contains("webview"), "unexpected entry: {name}");
            if name == BACKUP_SNAPSHOT_PLAIN {
                let mut snap = String::new();
                file.read_to_string(&mut snap).unwrap();
                assert!(!snap.contains("secret-rain.png"));
            }
            names.push(name);
        }
        assert!(names.contains(&BACKUP_MANIFEST_FILE.to_string()));
        assert!(names.contains(&BACKUP_SNAPSHOT_PLAIN.to_string()));
    }

    #[test]
    fn privacy_lock_blocks_full_backup_export_restore_and_requires_passphrase_when_e2ee_enabled() {
        let tmp = tempfile::tempdir().unwrap();
        let dir_a = tmp.path().join("device-a");
        let dir_src = tmp.path().join("restore-source");
        let dir_fresh = tmp.path().join("fresh-device");
        let out_dir = tmp.path().join("out");
        fs::create_dir_all(&out_dir).unwrap();

        let mut store_a = Store::open(dir_a).unwrap();
        let book_id = store_a.install_catalog_book("taohuayuan").unwrap();
        store_a
            .add_highlight_styled(
                &book_id,
                "HL_CORE_MARKER_P001".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:8)".into(),
                Some("amber".into()),
                Some("HL_NOTE_P001".into()),
            )
            .unwrap();
        store_a
            .record(
                "mood",
                "JRN_CORE_SECRET_P001".into(),
                Some("安静".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "JRN_CORE_REPLY_P001".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        // Build a valid external backup containing a restore-only marker
        let restore_pkg = tmp.path().join("external.glowbackup");
        let mut store_src = Store::open(dir_src).unwrap();
        store_src
            .record(
                "mood",
                "RESTORE_ONLY_CORE_P001".into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
        store_src.export_full_backup(&restore_pkg, None).unwrap();

        // Lock store_a and place a sentinel target file
        store_a.state.journal_locked = true;
        store_a.save().unwrap();
        let sentinel_target = out_dir.join("existing.glowbackup");
        fs::write(&sentinel_target, b"SENTINEL_BYTES_UNCHANGED").unwrap();
        let fresh_target = out_dir.join("should-not-exist.glowbackup");

        let before_ids: Vec<String> = store_a.state.journal.iter().map(|e| e.id.clone()).collect();
        let before_books: Vec<String> = store_a.state.books.iter().map(|b| b.id.clone()).collect();
        let synth_pass = e2ee::generate_recovery_passphrase();

        // Locked: reject export (plain AND with passphrase) and never touch target or output dir
        assert!(store_a.export_full_backup(&fresh_target, None).is_err());
        assert!(
            store_a
                .export_full_backup(&fresh_target, Some(&synth_pass))
                .is_err()
        );
        assert!(store_a.export_full_backup(&sentinel_target, None).is_err());
        assert!(!fresh_target.exists());
        assert_eq!(
            fs::read(&sentinel_target).unwrap(),
            b"SENTINEL_BYTES_UNCHANGED"
        );
        let out_entries: Vec<_> = fs::read_dir(&out_dir).unwrap().flatten().collect();
        assert_eq!(
            out_entries.len(),
            1,
            "no new archive or temporary plaintext files may be left in output dir"
        );

        // Locked: reject restore (plain AND with passphrase) and leave store untouched
        assert!(store_a.restore_backup(&restore_pkg, None).is_err());
        assert!(
            store_a
                .restore_backup(&restore_pkg, Some(&synth_pass))
                .is_err()
        );
        assert_eq!(
            store_a
                .state
                .journal
                .iter()
                .map(|e| e.id.clone())
                .collect::<Vec<_>>(),
            before_ids
        );
        assert_eq!(
            store_a
                .state
                .books
                .iter()
                .map(|b| b.id.clone())
                .collect::<Vec<_>>(),
            before_books
        );
        assert!(
            !store_a
                .state
                .journal
                .iter()
                .any(|e| e.input.contains("RESTORE_ONLY_CORE_P001"))
        );

        // Unlock, enable E2EE without passphrase -> MUST abort plaintext export
        store_a.state.journal_locked = false;
        store_a.state.sync.e2ee_enabled = true;
        store_a.save().unwrap();
        let e2ee_no_pass_target = out_dir.join("e2ee-no-pass.glowbackup");
        assert!(
            store_a
                .export_full_backup(&e2ee_no_pass_target, None)
                .is_err()
        );
        assert!(
            store_a
                .export_full_backup(&e2ee_no_pass_target, Some("   "))
                .is_err()
        );
        assert!(!e2ee_no_pass_target.exists());

        // Unlocked with passphrase -> encrypted archive hides plaintext marker
        let enc_pkg = out_dir.join("unlocked-enc.glowbackup");
        let enc_report = store_a
            .export_full_backup(&enc_pkg, Some(&synth_pass))
            .unwrap();
        assert!(enc_report.encrypted);
        let raw_enc = fs::read(&enc_pkg).unwrap();
        assert!(
            !raw_enc
                .windows(b"JRN_CORE_SECRET_P001".len())
                .any(|w| w == b"JRN_CORE_SECRET_P001"),
            "encrypted backup bytes must not contain plaintext journal marker"
        );
        let mut zip = ZipArchive::new(Cursor::new(&raw_enc)).unwrap();
        assert!(zip.by_name(BACKUP_SNAPSHOT_ENC).is_ok());
        assert!(zip.by_name(BACKUP_SNAPSHOT_PLAIN).is_err());

        // Restore encrypted archive into isolated fresh store preserving local notes across reopen
        let mut fresh = Store::open(dir_fresh.clone()).unwrap();
        fresh
            .record(
                "mood",
                "FRESH_LOCAL_NOTE_P001".into(),
                None,
                EchoResult {
                    quotes: vec![],
                    reply: String::new(),
                    demo: false,
                },
                None,
            )
            .unwrap();
        assert!(fresh.restore_backup(&enc_pkg, Some("WRONG-PASS")).is_err());
        assert_eq!(fresh.state.journal.len(), 1);
        fresh.restore_backup(&enc_pkg, Some(&synth_pass)).unwrap();
        assert_eq!(fresh.state.journal.len(), 2);
        drop(fresh);
        let reopened = Store::open(dir_fresh).unwrap();
        assert!(
            reopened
                .state
                .journal
                .iter()
                .any(|e| e.input == "FRESH_LOCAL_NOTE_P001")
        );
        assert!(
            reopened
                .state
                .journal
                .iter()
                .any(|e| e.input == "JRN_CORE_SECRET_P001")
        );

        // Unlocked plain backup (e2ee_enabled = false) includes snapshot.json with marker
        store_a.state.sync.e2ee_enabled = false;
        store_a.save().unwrap();
        let plain_pkg = out_dir.join("unlocked-plain.glowbackup");
        let plain_report = store_a.export_full_backup(&plain_pkg, None).unwrap();
        assert!(!plain_report.encrypted);
        let mut plain_zip = ZipArchive::new(Cursor::new(fs::read(&plain_pkg).unwrap())).unwrap();
        let mut snap = String::new();
        plain_zip
            .by_name(BACKUP_SNAPSHOT_PLAIN)
            .unwrap()
            .read_to_string(&mut snap)
            .unwrap();
        assert!(snap.contains("JRN_CORE_SECRET_P001"));
    }
}
