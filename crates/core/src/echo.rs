use crate::{EchoResult, JournalEntry, Quote};
use std::{collections::HashSet, sync::OnceLock};

pub const MOODS: &[&str] = &["孤独", "疲惫", "迷茫", "失落", "成长", "希望"];

const DEMO_TEMPLATE_REPLIES: &[&str] = &[
    "有些话，一时找不到可以说给谁听。你可以先把它放在这里，不必急着解释清楚。",
    "今天走到这里，也许已经用了很多力气。先歇一会儿吧，这一页会等你。",
    "还看不清方向的时候，不必马上给自己一个答案。我们可以先停在这段文字旁边。",
    "难过的感觉，不需要立刻被赶走。给它一点位置，也给自己一点时间。",
    "有些变化很轻，只有你自己知道它有多不容易。可以慢一点，按自己的步子走。",
    "不必替明天做保证。此刻有一点让你愿意抬头看的微光，就已经很好。",
    "先停在这里歇一会儿，这一页会等你。",
];

pub fn quotes() -> Vec<Quote> {
    serde_json::from_str(include_str!("../../../assets/quotes.json"))
        .expect("bundled quote corpus must be validated")
}

fn bundled_quote_ids() -> &'static HashSet<String> {
    static IDS: OnceLock<HashSet<String>> = OnceLock::new();
    IDS.get_or_init(|| quotes().into_iter().map(|q| q.id).collect())
}

fn bundled_quote_texts() -> &'static HashSet<String> {
    static TEXTS: OnceLock<HashSet<String>> = OnceLock::new();
    TEXTS.get_or_init(|| {
        quotes()
            .into_iter()
            .map(|q| q.text.trim().to_owned())
            .collect()
    })
}

/// Returns `true` if `quote` comes from the bundled classical poem demo corpus (`quotes.json`).
pub fn is_bundled_demo_quote(quote: &Quote) -> bool {
    bundled_quote_ids().contains(quote.id.as_str())
        || bundled_quote_texts().contains(quote.text.trim())
}

/// Returns `true` if `reply` matches one of the hardcoded pre-written demo reflections.
pub fn is_known_demo_template_reply(reply: &str) -> bool {
    let trimmed = reply.trim();
    DEMO_TEMPLATE_REPLIES.contains(&trimmed)
}

fn strip_system_ticket_suffix(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some((prefix, _)) = trimmed.split_once(" · 完读纪念票根") {
        return prefix.trim();
    }
    if let Some((prefix, _)) = trimmed.split_once("·完读纪念票根") {
        return prefix.trim();
    }
    trimmed
}

/// Extracts clean display `(book_title, optional_author)` for a completion ticket entry,
/// hiding system-generated `NO.0001` ticket numbers without modifying stored fields.
/// Never strips user-typed numbers from non-ticket entries.
pub fn clean_ticket_title_parts(entry: &JournalEntry, en: bool) -> (String, Option<String>) {
    if entry.kind == "ticket" {
        if let Some(q) = entry
            .echo
            .quotes
            .first()
            .filter(|q| !q.work.trim().is_empty())
        {
            let title = if en {
                q.work.trim().to_owned()
            } else {
                format!("《{}》", q.work.trim())
            };
            let author = (!q.author.trim().is_empty()).then(|| q.author.trim().to_owned());
            return (title, author);
        }
        let cleaned = strip_system_ticket_suffix(&entry.input);
        if let Some((book, author)) = cleaned.split_once('·') {
            let book_clean = book.trim();
            let title = if en {
                book_clean.trim_matches(&['《', '》'][..]).to_owned()
            } else {
                book_clean.to_owned()
            };
            let author_clean = author.trim();
            return (
                title,
                (!author_clean.is_empty()).then(|| author_clean.to_owned()),
            );
        }
        let title = if en {
            cleaned.trim_matches(&['《', '》'][..]).to_owned()
        } else {
            cleaned.to_owned()
        };
        return (title, None);
    }
    (entry.input.trim().to_owned(), None)
}

/// Returns the real chosen book excerpt / farewell line stored on a completion ticket, if any.
pub fn ticket_primary_excerpt(entry: &JournalEntry) -> Option<&str> {
    if entry.kind != "ticket" {
        return None;
    }
    entry
        .echo
        .quotes
        .first()
        .map(|q| q.text.trim())
        .filter(|s| !s.is_empty())
}

/// Returns the real, displayable/exportable/indexable reply for a journal entry.
/// - For `kind == "ticket"`: always preserves the real completion letter.
/// - For non-ticket entries: excludes `echo.demo == true` and known pre-written demo templates.
pub fn real_journal_reply(entry: &JournalEntry) -> Option<&str> {
    let reply = entry.echo.reply.trim();
    if reply.is_empty() {
        return None;
    }
    if entry.kind == "ticket" {
        return Some(reply);
    }
    if entry.echo.demo || is_known_demo_template_reply(reply) {
        return None;
    }
    Some(reply)
}

/// Returns verified real quotes for a journal entry, filtering out bundled demo poems and
/// unknown-origin quotes while preserving archived ticket excerpts (`kind == "ticket"`).
pub fn real_journal_quotes(entry: &JournalEntry) -> Vec<&Quote> {
    if entry.kind == "ticket" {
        return entry
            .echo
            .quotes
            .iter()
            .take(1)
            .filter(|q| !q.text.trim().is_empty())
            .collect();
    }
    if entry.echo.demo {
        return vec![];
    }
    entry
        .echo
        .quotes
        .iter()
        .filter(|q| {
            !q.text.trim().is_empty()
                && !q.work.trim().is_empty()
                && !q.source.trim().is_empty()
                && !is_bundled_demo_quote(q)
        })
        .collect()
}

/// Projects a `JournalEntry` into `(excerpt, note, combined_search_text)` for SQLite FTS5.
/// Strips system ticket numbers (`NO.0001`), demo template replies, and bundled demo poems
/// while preserving reader-authored text (including user-typed numbers/tags/poems), real ticket
/// excerpts/letters, and explicitly generated AI replies.
pub fn journal_fts_projection(
    entry: &JournalEntry,
    fallback_book_title: &str,
) -> Option<(String, Option<String>, String)> {
    if entry.kind == "ticket" {
        let (clean_title, clean_author) = clean_ticket_title_parts(entry, false);
        let real_excerpt = ticket_primary_excerpt(entry)
            .map(str::to_owned)
            .unwrap_or_else(|| clean_title.clone());
        let real_letter = real_journal_reply(entry).map(str::to_owned);
        if real_excerpt.trim().is_empty() && real_letter.is_none() {
            return None;
        }
        let combined = format!(
            "{} {} {} {} {}",
            fallback_book_title,
            clean_title,
            clean_author.as_deref().unwrap_or_default(),
            real_excerpt,
            real_letter.as_deref().unwrap_or_default()
        );
        return Some((real_excerpt, real_letter, combined));
    }

    let excerpt = entry.input.trim().to_owned();
    let note = real_journal_reply(entry).map(str::to_owned);
    if excerpt.is_empty() && note.is_none() {
        return None;
    }
    let combined = format!(
        "{} {} {} {}",
        fallback_book_title,
        entry.mood.as_deref().unwrap_or_default(),
        excerpt,
        note.as_deref().unwrap_or_default()
    );
    Some((excerpt, note, combined))
}

/// Initializes a clean, noise-free passage echo result without injecting unrelated
/// classical poems (`quotes.json`) or pre-written first-person template reflections.
/// Preserves the persisted `EchoResult` schema for full archive compatibility.
pub fn passage_echo(_text: &str) -> EchoResult {
    EchoResult {
        quotes: vec![],
        reply: String::new(),
        demo: true,
    }
}

pub fn respond(text: &str, mood: Option<&str>) -> EchoResult {
    // Passage echo (`mood == None`) never stuffs hardcoded classical poems or
    // pre-written first-person template reflections; real recall comes from local FTS5
    // memories and explicit two-click AI deep reading.
    let Some(tag) = mood.filter(|m| MOODS.contains(m)) else {
        return passage_echo(text);
    };
    let quotes = quotes()
        .into_iter()
        .filter(|q| q.tags.iter().any(|t| t == tag))
        .take(3)
        .collect();
    let reply = match tag {
        "孤独" => "有些话，一时找不到可以说给谁听。你可以先把它放在这里，不必急着解释清楚。",
        "疲惫" => "今天走到这里，也许已经用了很多力气。先歇一会儿吧，这一页会等你。",
        "迷茫" => "还看不清方向的时候，不必马上给自己一个答案。我们可以先停在这段文字旁边。",
        "失落" => "难过的感觉，不需要立刻被赶走。给它一点位置，也给自己一点时间。",
        "成长" => "有些变化很轻，只有你自己知道它有多不容易。可以慢一点，按自己的步子走。",
        "希望" => "不必替明天做保证。此刻有一点让你愿意抬头看的微光，就已经很好。",
        _ => "先停在这里歇一会儿，这一页会等你。",
    };
    EchoResult {
        quotes,
        reply: reply.into(),
        demo: true,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corpus_and_matching() {
        let all = quotes();
        assert!(all.len() >= 45);
        let ids: std::collections::HashSet<_> = all.iter().map(|q| &q.id).collect();
        assert_eq!(ids.len(), all.len());
        assert!(all.iter().all(|q| !q.text.is_empty()
            && !q.author.is_empty()
            && q.source.starts_with("https://")));
        for mood in MOODS {
            assert_eq!(respond("", Some(mood)).quotes.len(), 3);
        }
        // Passage echo must NEVER inject unrelated classical poems or pre-written template replies,
        // even when the passage contains single characters like 海/月/书 or mood keywords.
        for sample in [
            "三角形的内角和",
            "今天很疲惫",
            "岁月在回忆里缓慢流动",
            "海风吹过蓝天与白云",
            "深夜窗边的一盏微光与明月",
            "翻开这页书信与诗句",
            "温柔的相遇与告别",
            "春风吹过林间的花树",
        ] {
            let res = respond(sample, None);
            assert!(
                res.quotes.is_empty(),
                "passage echo must not stuff classical poems for: {sample}"
            );
            assert!(
                res.reply.is_empty(),
                "passage echo must not stuff template reflection for: {sample}"
            );
            assert!(res.demo);
            let direct = passage_echo(sample);
            assert!(direct.quotes.is_empty());
            assert!(direct.reply.is_empty());
            assert_eq!(res.demo, direct.demo);
        }
        // Backward compatibility: historical serialized EchoResult archives still deserialize cleanly.
        let legacy_json = r#"{"quotes":[{"id":"q1","text":"旧摘录","author":"作者","work":"书名","edition":"版次","chapter":"一","source":"https://example.com","tags":["时间"],"spoiler":false}],"reply":"旧回复","demo":true}"#;
        let parsed: EchoResult = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(parsed.quotes.len(), 1);
        assert_eq!(parsed.reply, "旧回复");
    }
}
