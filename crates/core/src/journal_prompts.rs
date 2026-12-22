//! 手账空态提示：只从读者本机的 SQLite FTS5 索引（`memory_fts`）里最近的真实划线取一句。
//!
//! 口径（R14 §S2、DESIGN §3.3 / §5）：派生只用本地检索，不联网、不调用模型、不预写安慰；
//! 没有划线就返回空，调用方不得补一句通用问题。锁态是否可读由调用方判定，本模块只读不写。

use anyhow::Result;
use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use std::time::Duration;

use crate::model::parse_ymd;

/// 一次取多少条候选（按时间倒序）：够去重与过滤即可，不做全库扫描。
pub const RECENT_HIGHLIGHT_LIMIT: usize = 8;

/// 提示里最多显示多少个字；超长时优先在句末标点收尾，不腰斩句子。
pub const PROMPT_LINE_MAX_CHARS: usize = 60;

/// 一条可用于空态提示的真实划线。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptLine {
    pub entry_id: String,
    /// 划线原文（读者自己的材料）。
    pub excerpt: String,
    pub book_title: String,
    /// 划线时间（RFC3339）。
    pub created_at: String,
}

/// 从本机 `glow.db` 的 FTS5 索引里按时间倒序取最近的划线。
///
/// 只读连接、不建表、不写库；库文件缺失或索引表不存在时返回空列表。
pub fn recent_highlight_lines(db_path: &Path, limit: usize) -> Result<Vec<PromptLine>> {
    if !db_path.is_file() {
        return Ok(Vec::new());
    }
    let conn = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(2000))?;
    let cap = limit.clamp(1, 50) as i64;
    let mut stmt = conn.prepare(
        "SELECT entry_id, excerpt, book_title, created_at
         FROM memory_fts
         WHERE kind = 'highlight'
         ORDER BY created_at DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map([cap], |row| {
        Ok(PromptLine {
            entry_id: row.get(0)?,
            excerpt: row.get(1)?,
            book_title: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;
    let mut lines = Vec::new();
    for row in rows {
        lines.push(row?);
    }
    Ok(lines)
}

/// 去掉重复、已提示过（`seen`）与不成句的候选，保持时间倒序。
///
/// 质量判据按「标点完整性 + 最小字数」双判，不按字符数阈值单判，
/// 以免把中文短句系统性过滤掉（R15 §A8 的官方误判教训）。
pub fn usable_lines(candidates: &[PromptLine], seen: &[String]) -> Vec<PromptLine> {
    let mut taken: Vec<String> = Vec::new();
    let mut out: Vec<PromptLine> = Vec::new();
    for candidate in candidates {
        let key = dedupe_key(&candidate.excerpt);
        if key.is_empty() || !is_usable_sentence(&candidate.excerpt) {
            continue;
        }
        if taken.contains(&key) || seen.iter().any(|s| dedupe_key(s) == key) {
            continue;
        }
        taken.push(key);
        out.push(candidate.clone());
    }
    out
}

/// 一次一条：取时间上最近的一条合格且未提示过的划线。
pub fn pick_prompt_line(candidates: &[PromptLine], seen: &[String]) -> Option<PromptLine> {
    usable_lines(candidates, seen).into_iter().next()
}

/// 「你昨天划的那一句：……」；日期不可解析时不编造「昨天」。
pub fn prompt_line_text(line: &PromptLine, today_ymd: &str, en: bool) -> String {
    let excerpt = clip_line(&line.excerpt);
    let quoted = if en {
        format!("“{excerpt}”")
    } else {
        format!("「{excerpt}」")
    };
    let fallback = || {
        if en {
            format!("A line you highlighted: {quoted}")
        } else {
            format!("你划过的这一句：{quoted}")
        }
    };
    let Some(created) = line.created_at.get(..10).and_then(parse_ymd) else {
        return fallback();
    };
    let Some(today) = parse_ymd(today_ymd) else {
        return fallback();
    };
    let days = (today - created).whole_days();
    match days {
        0 if en => format!("The line you highlighted today: {quoted}"),
        0 => format!("你今天划的那一句：{quoted}"),
        1 if en => format!("The line you highlighted yesterday: {quoted}"),
        1 => format!("你昨天划的那一句：{quoted}"),
        d if d > 1 && en => format!(
            "The line you highlighted on {}/{}: {quoted}",
            created.month() as u8,
            created.day()
        ),
        d if d > 1 => format!(
            "你在 {} 月 {} 日划的那一句：{quoted}",
            created.month() as u8,
            created.day()
        ),
        _ => fallback(),
    }
}

/// 折叠空白并限长；超长时优先在句末标点处收尾。
pub fn clip_line(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = collapsed.chars().collect();
    if chars.len() <= PROMPT_LINE_MAX_CHARS {
        return collapsed;
    }
    let window = &chars[..PROMPT_LINE_MAX_CHARS];
    if let Some(pos) = window
        .iter()
        .rposition(|c| matches!(c, '。' | '！' | '？' | '…' | '.' | '!' | '?'))
    {
        return window[..=pos].iter().collect();
    }
    let mut out: String = window.iter().collect();
    out.push_str("……");
    out
}

fn dedupe_key(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_usable_sentence(text: &str) -> bool {
    let trimmed = text.trim();
    let chars = trimmed.chars().count();
    if chars < 4 {
        return false;
    }
    let has_terminal = trimmed.chars().last().is_some_and(|c| {
        matches!(
            c,
            '。' | '！' | '？' | '…' | '.' | '!' | '?' | '”' | '」' | '』' | '）' | ')'
        )
    });
    has_terminal || chars >= 12
}
