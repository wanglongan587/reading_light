use crate::{Book, JournalEntry, State, store::atomic_write};
use anyhow::{Result, ensure};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObsidianExportReport {
    pub books_exported: usize,
    pub journal_months_exported: usize,
    pub total_highlights: usize,
    pub files_written: usize,
}

fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r' | '\t' => ' ',
            _ => c,
        })
        .collect();
    let collapsed = cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches('.')
        .to_owned();
    let truncated: String = collapsed.chars().take(72).collect();
    if truncated.is_empty() {
        "未命名笔记".into()
    } else {
        truncated
    }
}

fn yaml_escape(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace(['\n', '\r'], " ")
    )
}

fn csv_escape(s: &str) -> String {
    let clean = s.replace(['\r', '\n'], " ");
    if clean.contains([',', '"']) {
        format!("\"{}\"", clean.replace('"', "\"\""))
    } else {
        clean
    }
}

fn highlight_callout_kind(color: Option<&str>) -> (&'static str, &'static str) {
    match color.unwrap_or("amber") {
        "sage" => ("tip", "青苔绿"),
        "rose" => ("example", "浅绯红"),
        "sky" => ("info", "晴空蓝"),
        _ => ("quote", "微光琥珀"),
    }
}

/// Scope of a single-book Markdown render.
///
/// DESIGN.md §5（D180「锁先于渲染和查询」）requires the journal privacy lock to be re-checked
/// before rendering and writing, and explicitly forbids bypassing the lock through the completion
/// ticket or export paths. The completion letter (`Book::finish_letter`) is authored in the closing
/// ritual and mirrored verbatim into the `kind == "ticket"` journal entry's `echo.reply`, so it
/// inherits the journal's lock protection even though it is redundantly stored on the book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookMarkdownScope {
    /// Journal unlocked: full document (completion letter + linked journal entries).
    Unlocked,
    /// Journal privacy lock active: completion letter omitted and journal entries ignored.
    JournalLocked,
}

/// Renders a single book's highlights, notes, bookmarks, completion letter, and related journal
/// entries into an Obsidian & Notion friendly Markdown document with YAML frontmatter.
///
/// Equivalent to [`render_book_markdown_scoped`] with [`BookMarkdownScope::Unlocked`].
pub fn render_book_markdown(book: &Book, journal: &[JournalEntry]) -> String {
    render_book_markdown_scoped(book, journal, BookMarkdownScope::Unlocked)
}

/// Renders a single book's Markdown under an explicit privacy-lock scope.
///
/// Under [`BookMarkdownScope::JournalLocked`] the completion letter section is omitted entirely
/// (no `## 完读纪念信` heading and no letter body) and the journal slice is ignored, so a locked
/// single-book export can never re-expose ticket/journal content through the book record.
pub fn render_book_markdown_scoped(
    book: &Book,
    journal: &[JournalEntry],
    scope: BookMarkdownScope,
) -> String {
    let locked = scope == BookMarkdownScope::JournalLocked;
    let mut out = String::new();
    let status = book.effective_status();
    let status_label = Book::status_label(status);
    let progress_pct = (book.progress.unwrap_or(0.0) * 100.0).round() as u32;

    out.push_str("---\n");
    out.push_str(&format!("title: {}\n", yaml_escape(&book.title)));
    out.push_str(&format!("author: {}\n", yaml_escape(&book.author)));
    out.push_str(&format!("format: {}\n", yaml_escape(&book.format)));
    out.push_str(&format!("status: {}\n", yaml_escape(status_label)));
    out.push_str(&format!("progress: {progress_pct}%\n"));
    out.push_str(&format!(
        "reading_minutes: {}\n",
        book.total_reading_minutes
    ));
    if let Some(finished) = &book.finished_at {
        out.push_str(&format!(
            "finished_at: {}\n",
            yaml_escape(finished.get(..10).unwrap_or(finished))
        ));
    }
    out.push_str("source: glow-reading\n");
    out.push_str("tags:\n  - 微光阅读\n");
    for tag in &book.tags {
        out.push_str(&format!("  - {}\n", yaml_escape(tag)));
    }
    out.push_str("---\n\n");

    out.push_str(&format!("# 《{}》\n\n", book.title));
    out.push_str(&format!(
        "> 作者：**{}**  ·  状态：**{}**  ·  阅读进度：**{}%**  ·  静读时长：**{} 分钟**\n\n",
        book.author, status_label, progress_pct, book.total_reading_minutes
    ));

    if !locked
        && let Some(letter) = book
            .finish_letter
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        out.push_str("## 完读纪念信\n\n");
        out.push_str("> [!abstract] 合上书页的余韵\n");
        for line in letter.lines() {
            out.push_str(&format!("> {}\n", line.trim()));
        }
        out.push('\n');
    }

    if !book.highlights.is_empty() {
        out.push_str(&format!(
            "## 书页划线与批注（{} 条）\n\n",
            book.highlights.len()
        ));
        for h in &book.highlights {
            let (callout, color_name) = highlight_callout_kind(h.color.as_deref());
            let date = h.created_at.get(..10).unwrap_or(&h.created_at);
            out.push_str(&format!("> [!{callout}] {color_name} · {date}\n"));
            for line in h.text.trim().lines() {
                out.push_str(&format!("> {}\n", line.trim()));
            }
            if let Some(note) = h.note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                out.push_str(">\n");
                out.push_str(&format!("> **批注**：{note}\n"));
            }
            out.push('\n');
        }
    }

    if !book.bookmarks.is_empty() {
        out.push_str(&format!("## 书签（{} 处）\n\n", book.bookmarks.len()));
        for bm in &book.bookmarks {
            out.push_str(&format!("- **{}**\n", bm.label.trim()));
        }
        out.push('\n');
    }

    let linked_entries: Vec<&JournalEntry> = if locked {
        Vec::new()
    } else {
        journal
            .iter()
            .filter(|e| {
                e.location
                    .as_ref()
                    .is_some_and(|loc| loc.book_id == book.id)
            })
            .collect()
    };
    if !linked_entries.is_empty() {
        out.push_str(&format!(
            "## 关联手账与回响（{} 篇）\n\n",
            linked_entries.len()
        ));
        for entry in linked_entries {
            let date = entry.created_at.get(..10).unwrap_or(&entry.created_at);
            if entry.kind == "ticket" {
                let (clean_title, clean_author) =
                    crate::echo::clean_ticket_title_parts(entry, false);
                let heading = match clean_author {
                    Some(author) => format!("{clean_title} · {author}"),
                    None => clean_title,
                };
                out.push_str(&format!("### {date} · {heading}\n\n"));
                if let Some(excerpt) = crate::echo::ticket_primary_excerpt(entry) {
                    out.push_str(&format!("> {}\n\n", excerpt.replace('\n', "\n> ")));
                }
            } else {
                let trimmed_input = entry.input.trim();
                if !trimmed_input.is_empty() {
                    out.push_str(&format!("### {date} · {trimmed_input}\n\n"));
                } else {
                    out.push_str(&format!("### {date}\n\n"));
                }
            }
            if let Some(reply) = crate::echo::real_journal_reply(entry) {
                out.push_str(&format!("{reply}\n\n"));
            }
        }
    }

    out
}

/// Exports the entire Glow Reading library & journal into an Obsidian-ready folder structure:
/// - `微光书房总览.md` (MOC index with `[[wikilinks]]`)
/// - `书籍/<书名>.md` (per-book YAML frontmatter + callouts + completion letter)
/// - `手账/<YYYY-MM>.md` (monthly grouped journal archives)
pub fn export_obsidian_vault(state: &State, target_dir: &Path) -> Result<ObsidianExportReport> {
    ensure!(
        !state.journal_locked,
        "手账私密锁已开启，已拒绝导出 Obsidian 笔记库；请先解锁手账后再试。"
    );
    let books_dir = target_dir.join("书籍");
    let journal_dir = target_dir.join("手账");
    fs::create_dir_all(&books_dir)?;
    fs::create_dir_all(&journal_dir)?;

    let mut files_written = 0usize;
    let mut total_highlights = 0usize;
    let mut used_names: BTreeMap<String, usize> = BTreeMap::new();
    let mut moc = String::from(
        "---\ntitle: \"微光书房总览\"\nsource: glow-reading\ntags:\n  - 微光阅读\n  - MOC\n---\n\n# 微光书房总览\n\n",
    );
    moc.push_str(&format!(
        "共藏书 **{} 本** · 手账档案 **{} 篇**\n\n## 我的藏书\n\n| 书名 | 作者 | 状态 | 进度 | 划线数 |\n| :--- | :--- | :--- | :---: | :---: |\n",
        state.books.len(),
        state.journal.len()
    ));

    for book in &state.books {
        let base_name = sanitize_filename(&book.title);
        let counter = used_names.entry(base_name.clone()).or_insert(0);
        *counter += 1;
        let file_stem = if *counter == 1 {
            base_name
        } else {
            format!("{base_name} ({})", *counter)
        };
        let md = render_book_markdown(book, &state.journal);
        atomic_write(&books_dir.join(format!("{file_stem}.md")), md.as_bytes())?;
        files_written += 1;
        total_highlights += book.highlights.len();
        let pct = (book.progress.unwrap_or(0.0) * 100.0).round() as u32;
        moc.push_str(&format!(
            "| [[书籍/{file_stem}\\|{}]] | {} | {} | {}% | {} |\n",
            book.title.replace('|', " "),
            book.author.replace('|', " "),
            Book::status_label(book.effective_status()),
            pct,
            book.highlights.len()
        ));
    }

    // Group journal entries by YYYY-MM
    let mut by_month: BTreeMap<String, Vec<&JournalEntry>> = BTreeMap::new();
    for entry in &state.journal {
        let ym = entry
            .created_at
            .get(..7)
            .filter(|s| s.len() == 7 && s.as_bytes()[4] == b'-')
            .unwrap_or("未归档")
            .to_owned();
        by_month.entry(ym).or_default().push(entry);
    }

    if !by_month.is_empty() {
        moc.push_str("\n## 月度手账档案\n\n");
    }
    for (ym, entries) in &by_month {
        let mut month_md = format!(
            "---\ntitle: \"微光手账 {ym}\"\nsource: glow-reading\ntags:\n  - 微光手账\n---\n\n# 微光手账 · {ym}\n\n"
        );
        for entry in entries {
            let date = entry.created_at.get(..10).unwrap_or(&entry.created_at);
            let kind_tag = match entry.kind.as_str() {
                "ticket" => "#完读票根",
                "mood" => "#心情",
                _ => "#阅读回响",
            };
            let fav = if entry.favorite { " ★" } else { "" };
            month_md.push_str(&format!("## {date}{fav} {kind_tag}\n\n"));
            if let Some(m) = entry.mood.as_deref().filter(|s| !s.is_empty()) {
                month_md.push_str(&format!("- 情绪波段：`{m}`\n"));
            }
            if entry.kind == "ticket" {
                let (clean_title, clean_author) =
                    crate::echo::clean_ticket_title_parts(entry, false);
                let heading = match clean_author {
                    Some(author) => format!("{clean_title} · {author}"),
                    None => clean_title,
                };
                if !heading.trim().is_empty() {
                    month_md.push_str(&format!("\n> {heading}\n"));
                }
                if let Some(excerpt) = crate::echo::ticket_primary_excerpt(entry) {
                    month_md.push_str(&format!("\n> {}\n", excerpt.replace('\n', "\n> ")));
                }
                if let Some(letter) = crate::echo::real_journal_reply(entry) {
                    month_md.push_str(&format!("\n{letter}\n\n"));
                } else {
                    month_md.push('\n');
                }
            } else {
                if !entry.input.trim().is_empty() {
                    month_md.push_str(&format!(
                        "\n> {}\n",
                        entry.input.trim().replace('\n', "\n> ")
                    ));
                }
                if let Some(reply) = crate::echo::real_journal_reply(entry) {
                    month_md.push_str(&format!("\n{reply}\n\n"));
                } else {
                    month_md.push('\n');
                }
                for q in crate::echo::real_journal_quotes(entry) {
                    month_md.push_str(&format!(
                        "> [!quote] 《{}》 · {}\n> {}\n\n",
                        q.work,
                        q.author,
                        q.text.trim()
                    ));
                }
            }
            month_md.push_str("---\n\n");
        }
        atomic_write(&journal_dir.join(format!("{ym}.md")), month_md.as_bytes())?;
        files_written += 1;
        moc.push_str(&format!(
            "- [[手账/{ym}|微光手账 {ym}]]（{} 篇）\n",
            entries.len()
        ));
    }

    atomic_write(&target_dir.join("微光书房总览.md"), moc.as_bytes())?;
    files_written += 1;

    Ok(ObsidianExportReport {
        books_exported: state.books.len(),
        journal_months_exported: by_month.len(),
        total_highlights,
        files_written,
    })
}

/// Renders the entire shelf into a clean RFC-4180 CSV ready for direct Notion Reading Database import.
pub fn render_notion_csv(books: &[Book]) -> Result<String> {
    ensure!(!books.is_empty(), "书架目前为空，暂时没有可导出的书目");
    let mut csv = String::from(
        "\u{feff}Title,Author,Format,Status,Progress,Tags,Highlights,ReadingMinutes,FinishedAt,LastHighlight\n",
    );
    for b in books {
        let progress = format!("{:.0}%", b.progress.unwrap_or(0.0) * 100.0);
        let tags = b.tags.join("; ");
        let finished = b
            .finished_at
            .as_deref()
            .and_then(|s| s.get(..10))
            .unwrap_or("");
        let last_highlight = b.highlights.last().map(|h| h.text.as_str()).unwrap_or("");
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            csv_escape(&b.title),
            csv_escape(&b.author),
            csv_escape(&b.format.to_uppercase()),
            csv_escape(Book::status_label(b.effective_status())),
            csv_escape(&progress),
            csv_escape(&tags),
            b.highlights.len(),
            b.total_reading_minutes,
            csv_escape(finished),
            csv_escape(last_highlight),
        ));
    }
    Ok(csv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Store;

    #[test]
    fn exports_obsidian_vault_and_notion_csv_with_frontmatter_and_callouts() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let book_id = store.install_catalog_book("starlight-post").unwrap();
        store
            .add_highlight_styled(
                &book_id,
                "灯光不必照亮整片原野，只要足够照见眼前这一页。".into(),
                "epubcfi(/6/2!/4/2,/1:0,/1:18)".into(),
                Some("sage".into()),
                Some("读到这句忽然松弛下来".into()),
            )
            .unwrap();
        store
            .complete_book(&book_id, "今晚与慢邮局一起安稳入眠。".into(), None)
            .unwrap();

        let vault = dir.path().join("obsidian_export");
        let report = export_obsidian_vault(&store.state, &vault).unwrap();
        assert_eq!(report.books_exported, 1);
        assert_eq!(report.total_highlights, 1);
        assert_eq!(report.journal_months_exported, 1);
        assert!(vault.join("微光书房总览.md").exists());

        let book_md = fs::read_to_string(vault.join("书籍/星灯与慢邮局.md")).unwrap();
        assert!(book_md.contains("source: glow-reading"));
        assert!(book_md.contains("> [!tip] 青苔绿"));
        assert!(book_md.contains("读到这句忽然松弛下来"));
        // Per DESIGN.md §5 (D186) & Stage 06 P1-07: system ticket numbers (NO.0001) are hidden in readable exports
        // while preserving completion letter, underlying `completion_ticket_no`, and archive fields.
        assert!(book_md.contains("## 完读纪念信"));
        assert!(book_md.contains("今晚与慢邮局一起安稳入眠。"));
        assert!(!book_md.contains("NO.0001"));
        assert!(!book_md.contains("ticket_no:"));
        assert_eq!(store.state.books[0].completion_ticket_no, Some(1));

        let csv = render_notion_csv(&store.state.books).unwrap();
        assert!(csv.contains("Title,Author,Format,Status"));
        assert!(csv.contains("星灯与慢邮局"));
        assert!(csv.contains(Book::status_label("finished")));
    }

    #[test]
    fn stage06_p1_07_exports_filter_system_ticket_no_and_demo_templates_while_preserving_user_text()
    {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let book_id = store.install_catalog_book("starlight-post").unwrap();
        store
            .complete_book(
                &book_id,
                "真实完读旧信：合上书页仍有微光。".into(),
                Some("灯光不必照亮整片原野".into()),
            )
            .unwrap();
        // Legacy demo entry with pre-written reflection + bundled poem (quotes.json)
        let demo_echo = crate::echo::respond("月", Some("疲惫"));
        assert!(demo_echo.demo);
        assert!(!demo_echo.quotes.is_empty());
        let demo_poem_text = demo_echo.quotes[0].text.clone();
        let demo_reply_text = demo_echo.reply.clone();
        store
            .record(
                "mood",
                "今天窗外有月光".into(),
                Some("疲惫".into()),
                demo_echo,
                None,
            )
            .unwrap();
        // User-written note intentionally containing NO.0001, #tag, and a real poem + explicitly authorized AI reply
        store
            .record(
                "mood",
                "笔记编号 NO.0001 #读书摘录 床前明月光，疑是地上霜。".into(),
                None,
                crate::EchoResult {
                    quotes: vec![],
                    reply: "明确授权模型回复：月光与霜影映出静夜心境。".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        let vault = dir.path().join("vault");
        export_obsidian_vault(&store.state, &vault).unwrap();
        let book_md = fs::read_to_string(vault.join("书籍/星灯与慢邮局.md")).unwrap();
        assert!(!book_md.contains("完读纪念票根 NO.0001"));
        assert!(!book_md.contains("ticket_no:"));
        assert!(book_md.contains("真实完读旧信：合上书页仍有微光。"));
        assert!(book_md.contains("灯光不必照亮整片原野"));

        let ym = &store.state.journal[0].created_at[..7];
        let month_md = fs::read_to_string(vault.join(format!("手账/{ym}.md"))).unwrap();
        // System ticket number & demo template/poem must NOT leak into readable Obsidian export
        assert!(!month_md.contains("完读纪念票根 NO.0001"));
        assert!(!month_md.contains(&demo_reply_text));
        assert!(!month_md.contains(&demo_poem_text));
        // Real user text (including user-typed NO.0001, #tag, user poem), real AI reply, and real ticket excerpt/letter ARE preserved
        assert!(month_md.contains("笔记编号 NO.0001 #读书摘录 床前明月光，疑是地上霜。"));
        assert!(month_md.contains("明确授权模型回复：月光与霜影映出静夜心境。"));
        assert!(month_md.contains("真实完读旧信：合上书页仍有微光。"));
        assert!(month_md.contains("灯光不必照亮整片原野"));
        // Underlying persisted store fields remain 100% untouched for archive/backup compatibility
        assert_eq!(store.state.books[0].completion_ticket_no, Some(1));
        assert!(
            store
                .state
                .journal
                .iter()
                .any(|e| e.kind == "ticket" && e.input.contains("NO.0001"))
        );
    }

    /// N-01（阶段 10 终审退回项，责任阶段 01 会签 06）：锁态单书 Markdown 导出不得包含完读纪念信。
    ///
    /// 完读信由完读仪式（票根流程）生成，并逐字镜像于 `kind == "ticket"` 手账条目的 `echo.reply`；
    /// 依 DESIGN §5（D180）禁止经「票根 / 导出」绕过隐私锁，锁态导出必须过滤该字段。
    #[test]
    fn stage01_n01_locked_book_markdown_omits_finish_letter_while_unlocked_export_keeps_it() {
        const LETTER_MARKER: &str = "S01_N01_FINISH_LETTER_UNIQUE_F16";
        const HL_MARKER: &str = "S01_N01_HL_ALLOWED_G17";
        const NOTE_MARKER: &str = "S01_N01_HL_NOTE_H18";

        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open(dir.path().join("data")).unwrap();
        let book_id = store.install_catalog_book("starlight-post").unwrap();
        store
            .add_highlight_styled(
                &book_id,
                format!("{HL_MARKER} 灯光不必照亮整片原野。"),
                "epubcfi(/6/2!/4/2,/1:0,/1:18)".into(),
                Some("sage".into()),
                Some(NOTE_MARKER.into()),
            )
            .unwrap();
        store
            .complete_book(
                &book_id,
                format!("{LETTER_MARKER} 合上书页仍有微光。"),
                None,
            )
            .unwrap();

        // Fixture proof: the letter is redundantly stored on the book AND mirrored in the ticket entry.
        let book = store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap()
            .clone();
        assert!(
            book.finish_letter
                .as_deref()
                .is_some_and(|l| l.contains(LETTER_MARKER))
        );
        let ticket = store.find_ticket_for_book(&book_id).unwrap().clone();
        assert_eq!(ticket.kind, "ticket");
        assert!(ticket.echo.reply.contains(LETTER_MARKER));

        // 1) Locked counter-example: no letter body, no letter heading, no journal/ticket section.
        let locked = render_book_markdown_scoped(
            &book,
            &store.state.journal,
            BookMarkdownScope::JournalLocked,
        );
        assert!(!locked.contains(LETTER_MARKER));
        assert!(!locked.contains("完读纪念信"));
        assert!(!locked.contains("关联手账与回响"));
        assert!(!locked.contains("完读纪念票根"));
        // Reader-owned highlights/notes and bibliographic frontmatter stay available while locked.
        assert!(locked.contains(HL_MARKER));
        assert!(locked.contains(NOTE_MARKER));
        assert!(locked.contains("source: glow-reading"));
        assert!(locked.contains("finished_at:"));

        // 2) Unlocked positive case: letter and linked journal/ticket entries are still rendered.
        let unlocked =
            render_book_markdown_scoped(&book, &store.state.journal, BookMarkdownScope::Unlocked);
        assert!(unlocked.contains("## 完读纪念信"));
        assert!(unlocked.contains(LETTER_MARKER));
        assert!(unlocked.contains("关联手账与回响"));
        assert_eq!(render_book_markdown(&book, &store.state.journal), unlocked);

        // 3) Vault export remains blocked while locked and keeps the letter once unlocked.
        let vault = dir.path().join("vault");
        let mut locked_state = store.state.clone();
        locked_state.journal_locked = true;
        assert!(export_obsidian_vault(&locked_state, &vault).is_err());
        assert!(!vault.exists());
        export_obsidian_vault(&store.state, &vault).unwrap();
        let book_md = fs::read_to_string(vault.join("书籍/星灯与慢邮局.md")).unwrap();
        assert!(book_md.contains("## 完读纪念信"));
        assert!(book_md.contains(LETTER_MARKER));

        // 4) Rendering never mutates persisted data (compatibility red line).
        let persisted = store
            .state
            .books
            .iter()
            .find(|b| b.id == book_id)
            .unwrap()
            .finish_letter
            .clone();
        assert!(persisted.is_some_and(|l| l.contains(LETTER_MARKER)));
        assert!(
            store
                .state
                .journal
                .iter()
                .any(|e| e.kind == "ticket" && e.echo.reply.contains(LETTER_MARKER))
        );
    }
}
