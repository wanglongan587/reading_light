//! 阶段回顾「旅程」的纯本机聚合（DESIGN §2.3 零绩效 / R15 §S2）。
//!
//! 只读 `State` 里已有的 `books` / `reading_sessions` / `highlights`，不联网、不写库、
//! 不新增任何字段。全部输出都是「读者走过什么」，不含本数排名、百分比、目标进度、
//! 连续天数、断签或完读编号——河流里的每一天都画出来（0 分钟只是最淡的一档），
//! 因此缺口永远不会被呈现成「断签」。
use crate::model::{Book, State, Theme, format_ymd, parse_ymd, valid_cfi};
use crate::theme::contrast;
use std::collections::{BTreeMap, HashSet};

/// 句子卡片墙的硬上限（R15 §S2 ④：≤12 张真实划线）。
pub const JOURNEY_SENTENCE_LIMIT: usize = 12;
/// 时间河流默认回望的月份数。
pub const JOURNEY_MONTHS: usize = 12;
/// 开头句与卡片上单条划线的显示上限（超出统一用 `……`，与票根版式同规）。
pub const JOURNEY_QUOTE_CHARS: usize = 40;

/// 当日阅读分钟 → 四档墨色（R15 §S2 ③：0 / <15 / 15–45 / >45）。只表达密度，不表达连续。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DensityTier {
    /// 当天没有会话：最淡的一档，仍画出来，不留洞。
    Empty,
    /// 1–14 分钟。
    Light,
    /// 15–45 分钟。
    Steady,
    /// 46 分钟及以上。
    Deep,
}

impl DensityTier {
    pub fn of(minutes: u32) -> Self {
        match minutes {
            0 => DensityTier::Empty,
            1..=14 => DensityTier::Light,
            15..=45 => DensityTier::Steady,
            _ => DensityTier::Deep,
        }
    }

    /// 0–3 的档位序号，供渲染层取墨色深浅。
    pub fn level(self) -> u8 {
        match self {
            DensityTier::Empty => 0,
            DensityTier::Light => 1,
            DensityTier::Steady => 2,
            DensityTier::Deep => 3,
        }
    }
}

/// 书脊墙上的一本书：按读完日期排序，不带序号、不带评分。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneySpine {
    pub book_id: String,
    pub title: String,
    pub author: String,
    /// 读完日（`YYYY-MM-DD`）；`finished_at` 解析不出日期的书不进书脊墙。
    pub finished_on: String,
    /// 书脊填充色（该书阅读时所在空间的强调色，对当前纸面图形对比度 < 3.0 时回落到当前强调色）。
    pub fill: String,
    /// 书脊上的书名字色（对 `fill` ≥ 4.5:1）。
    pub ink: String,
}

/// 河流里的一天。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyDay {
    pub date: String,
    pub minutes: u32,
    pub tier: DensityTier,
}

/// 河流里的一行（一个自然月）。当月只画到今天为止，不画未来的空格子。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyMonth {
    pub year_month: String,
    pub days: Vec<JourneyDay>,
}

/// 句子卡片墙上的一条真实划线，可回原文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneySentence {
    pub highlight_id: String,
    pub book_id: String,
    pub book_title: String,
    pub cfi: String,
    pub text: String,
    /// 划线日（`YYYY-MM-DD`）。
    pub created_on: String,
}

/// 一句话开头：优先由读者自己的句子构成，其次退到「有阅读痕迹」，全空时整页留白。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JourneyOpening {
    /// 读者自己划下的最早一句（已按显示上限截断）。
    Sentence(String),
    /// 没有划线但读过：只说「时间留在这里」，不报任何数字。
    Trace,
    /// 零数据：不显示 0、不显示空图表。
    Empty,
}

/// 一页旅程的全部数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneySnapshot {
    pub opening: JourneyOpening,
    pub spines: Vec<JourneySpine>,
    pub months: Vec<JourneyMonth>,
    pub sentences: Vec<JourneySentence>,
}

impl JourneySnapshot {
    /// 零数据：桌面侧据此整页替换为留白说明。
    pub fn is_empty(&self) -> bool {
        self.opening == JourneyOpening::Empty
    }

    pub fn has_spines(&self) -> bool {
        !self.spines.is_empty()
    }

    pub fn has_river(&self) -> bool {
        !self.months.is_empty()
    }

    pub fn has_sentences(&self) -> bool {
        !self.sentences.is_empty()
    }
}

/// 随程序附带的示范短篇：标题命中内置示范条目（`forest-slow` / `lantern-bilingual-notes`）
/// 且作者以「微光阅读」开头（`install_sample()` 装入的那本与公版馆里的同一本）。
/// 读者自己导入的同名书不会命中（作者不同）。
pub fn is_bundled_demo_book(book: &Book) -> bool {
    book.author.trim().starts_with("微光阅读")
        && crate::catalog::CATALOG_BOOKS
            .iter()
            .filter(|entry| matches!(entry.id, "forest-slow" | "lantern-bilingual-notes"))
            .any(|entry| entry.title == book.title)
}

/// 示范书是否「尚未真正翻开」：没有真实阅读位置、进度、划线，也没有读完。
/// DESIGN §3.1 v2.5：翻开之前不计入阅读史、旅程与任何统计；一旦翻开就按普通书处理。
pub fn demo_book_is_unopened(book: &Book) -> bool {
    demo_book_is_unopened_with(book, !book.highlights.is_empty())
}

/// 与 [`demo_book_is_unopened`] 同口径，但划线由调用方告知：数据库侧的 `books.book_json`
/// 不带划线（划线在 `highlights` 表里），月度静读日历按该表的计数补齐这一项。
pub fn demo_book_is_unopened_with(book: &Book, has_highlights: bool) -> bool {
    is_bundled_demo_book(book)
        && book.location.is_none()
        && book.progress.is_none()
        && !has_highlights
        && book.finished_at.is_none()
}

/// 本库里「尚未翻开」的示范书 id（旅程五段与阅读记录据此排除）。
pub fn unopened_demo_book_ids(state: &State) -> HashSet<String> {
    state
        .books
        .iter()
        .filter(|book| demo_book_is_unopened(book))
        .map(|book| book.id.clone())
        .collect()
}

/// 读者是否留下过任何可回望的痕迹（会话、划线或读完的书）。
pub fn has_reading_trace(state: &State) -> bool {
    let unopened = unopened_demo_book_ids(state);
    state.reading_sessions.iter().any(|session| {
        !session
            .book_id
            .as_deref()
            .is_some_and(|id| unopened.contains(id))
    }) || state.books.iter().any(|book| {
        !unopened.contains(book.id.as_str())
            && (!book.highlights.is_empty() || book.finished_at.is_some())
    })
}

/// 取时间戳前 10 个字符作为本地日期；不是 `YYYY-MM-DD` 时返回 `None`。
fn date_prefix(stamp: &str) -> Option<String> {
    let candidate = stamp.trim().get(..10)?;
    parse_ymd(candidate).map(|_| candidate.to_owned())
}

/// 统一省略：超出上限时截断并接 `……`（与票根版式同规），不做中间截字。
pub fn clip_quote(text: &str, limit: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= limit {
        return trimmed.to_owned();
    }
    let head: String = trimmed.chars().take(limit).collect();
    format!("{head}……")
}

/// 书脊配色：优先用该书阅读时所在空间的强调色；该色对当前纸面不足 3:1（图形门槛）时
/// 回落到当前空间的强调色，保证书脊永远可辨、书名永远 ≥ 4.5:1。
fn spine_colors(source: Option<&Theme>, current: &Theme) -> (String, String) {
    let Some(source) = source else {
        return (current.accent.clone(), current.paper.clone());
    };
    if contrast(&source.accent, &current.paper) >= 3.0 {
        let ink = if contrast(&source.paper, &source.accent) >= 4.5 {
            source.paper.clone()
        } else {
            current.paper.clone()
        };
        (source.accent.clone(), ink)
    } else {
        // 回落分支同样复核对比度：当前强调色对纸面不足 3:1 时退到纯墨色，
        // 书名再按 4.5:1 取纸色或墨色（round4 P2-2）。
        let fill = if contrast(&current.accent, &current.paper) >= 3.0 {
            current.accent.clone()
        } else {
            current.text.clone()
        };
        let ink = if contrast(&current.paper, &fill) >= 4.5 {
            current.paper.clone()
        } else {
            current.text.clone()
        };
        (fill, ink)
    }
}

/// 该书最近一次会话所在的空间（内置九套 + 读者自定义），找不到时为 `None`。
/// 会话行不保证有序，按（日期, 记录时间）取最大的一条。
fn source_space(state: &State, book_id: &str) -> Option<Theme> {
    let theme_id = state
        .reading_sessions
        .iter()
        .filter(|session| session.book_id.as_deref() == Some(book_id))
        .filter_map(|session| {
            session
                .theme_id
                .as_deref()
                .map(|id| (session.date.as_str(), session.recorded_at.as_str(), id))
        })
        .max_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)))
        .map(|(_, _, id)| id.to_owned())?;
    state
        .custom_themes
        .iter()
        .find(|theme| theme.id == theme_id)
        .cloned()
        .or_else(|| {
            crate::model::themes()
                .into_iter()
                .find(|theme| theme.id == theme_id)
        })
}

/// 书脊墙：只有真实落库了 `finished_at` 的书才算读完；按读完日期升序（先读完的在前）。
/// 不排本数、不显示序号；`finished_at` 解析不出日期的书不进书脊墙（不伪造读完日）。
pub fn finished_spines(state: &State, current: &Theme) -> Vec<JourneySpine> {
    let unopened = unopened_demo_book_ids(state);
    let mut spines: Vec<JourneySpine> = state
        .books
        .iter()
        .filter(|book| !unopened.contains(book.id.as_str()))
        .filter_map(|book: &Book| {
            let finished_on = date_prefix(book.finished_at.as_deref()?)?;
            let (fill, ink) = spine_colors(source_space(state, &book.id).as_ref(), current);
            Some(JourneySpine {
                book_id: book.id.clone(),
                title: book.title.clone(),
                author: book.author.clone(),
                finished_on,
                fill,
                ink,
            })
        })
        .collect();
    spines.sort_by(|a, b| {
        a.finished_on
            .cmp(&b.finished_on)
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.book_id.cmp(&b.book_id))
    });
    spines
}

/// 时间河流：从最早一次会话所在月到今天所在月，逐日画出密度档位。
/// 每个月都补齐全部日期（含 0 分钟），因此不存在「空格子 = 断签」的呈现；
/// 当月只画到今天为止。没有任何会话时返回空（桌面侧不渲染空图表）。
pub fn reading_river(state: &State, today: &str, months: usize) -> Vec<JourneyMonth> {
    let today_date = match parse_ymd(today) {
        Some(date) => date,
        None => return Vec::new(),
    };
    let mut daily: BTreeMap<String, u32> = BTreeMap::new();
    let unopened = unopened_demo_book_ids(state);
    for session in &state.reading_sessions {
        if parse_ymd(&session.date).is_none() {
            continue;
        }
        if session
            .book_id
            .as_deref()
            .is_some_and(|id| unopened.contains(id))
        {
            continue;
        }
        let entry = daily.entry(session.date.clone()).or_insert(0);
        *entry = entry.saturating_add(session.minutes);
    }
    let Some((first_date, _)) = daily.iter().next() else {
        return Vec::new();
    };
    let Some(first) = parse_ymd(first_date) else {
        return Vec::new();
    };

    // 起点 = 最早会话所在月，但不早于「今天所在月 − (months − 1)」。
    let mut start = first;
    let floor = subtract_months(today_date, months.saturating_sub(1));
    if start < floor {
        start = floor;
    }

    let mut rows = Vec::new();
    let mut cursor = first_of_month(start);
    while cursor <= today_date {
        let year = cursor.year();
        let month = cursor.month();
        let length = month.length(year);
        let mut days = Vec::with_capacity(usize::from(length));
        for day in 1..=length {
            let date = match time::Date::from_calendar_date(year, month, day) {
                Ok(date) => date,
                Err(_) => continue,
            };
            if date > today_date {
                break;
            }
            let key = format_ymd(date);
            let minutes = daily.get(&key).copied().unwrap_or(0);
            days.push(JourneyDay {
                date: key,
                minutes,
                tier: DensityTier::of(minutes),
            });
        }
        if !days.is_empty() {
            rows.push(JourneyMonth {
                year_month: format!("{:04}-{:02}", year, u8::from(month)),
                days,
            });
        }
        cursor = match next_month(cursor) {
            Some(next) => next,
            None => break,
        };
    }
    rows
}

fn first_of_month(date: time::Date) -> time::Date {
    time::Date::from_calendar_date(date.year(), date.month(), 1).unwrap_or(date)
}

fn next_month(date: time::Date) -> Option<time::Date> {
    let (year, month) = if u8::from(date.month()) == 12 {
        (date.year() + 1, time::Month::January)
    } else {
        (date.year(), date.month().next())
    };
    time::Date::from_calendar_date(year, month, 1).ok()
}

fn subtract_months(date: time::Date, months: usize) -> time::Date {
    let mut year = date.year();
    let mut month = i32::from(u8::from(date.month())) - months as i32;
    while month <= 0 {
        month += 12;
        year -= 1;
    }
    let month = time::Month::try_from(month as u8).unwrap_or(time::Month::January);
    time::Date::from_calendar_date(year, month, 1).unwrap_or(date)
}

/// 句子卡片墙：最近 `limit` 条真实划线（按划线时间倒序），可回原文。
/// 不做「质量过滤」——Readwise 的官方教训是按字符数过滤会系统性误伤中文短句
/// （R15 §A8），这里只要求文本非空且 CFI 可用。
pub fn recent_sentences(state: &State, limit: usize) -> Vec<JourneySentence> {
    let mut all: Vec<JourneySentence> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let unopened = unopened_demo_book_ids(state);
    for book in &state.books {
        if unopened.contains(book.id.as_str()) {
            continue;
        }
        for highlight in &book.highlights {
            let text = highlight.text.trim();
            if text.is_empty() || !valid_cfi(&highlight.cfi) {
                continue;
            }
            // 同一本书里的同一句话只出现一次（同步 / 重复导入会产生同文不同 ID 的行）。
            if !seen.insert((book.id.clone(), text.to_owned())) {
                continue;
            }
            all.push(JourneySentence {
                highlight_id: highlight.id.clone(),
                book_id: book.id.clone(),
                book_title: book.title.clone(),
                cfi: highlight.cfi.clone(),
                text: clip_quote(text, JOURNEY_QUOTE_CHARS),
                created_on: date_prefix(&highlight.created_at).unwrap_or_default(),
            });
        }
    }
    all.sort_by(|a, b| {
        b.created_on
            .cmp(&a.created_on)
            .then_with(|| a.book_id.cmp(&b.book_id))
            .then_with(|| a.highlight_id.cmp(&b.highlight_id))
    });
    all.truncate(limit);
    all
}

/// 一句话开头：优先用读者自己最早划下的一句（不是模板、不是模型生成）；
/// 没有划线但读过时退到中性的一句；零数据时为 `Empty`。
pub fn opening(state: &State) -> JourneyOpening {
    if !has_reading_trace(state) {
        return JourneyOpening::Empty;
    }
    let earliest = state
        .books
        .iter()
        .filter(|book| !demo_book_is_unopened(book))
        .flat_map(|book| {
            book.highlights.iter().filter_map(move |highlight| {
                let text = highlight.text.trim();
                (!text.is_empty() && valid_cfi(&highlight.cfi))
                    .then(|| (highlight.created_at.clone(), text.to_owned()))
            })
        })
        .min_by(|a, b| a.0.cmp(&b.0));
    match earliest {
        Some((_, text)) => JourneyOpening::Sentence(clip_quote(&text, JOURNEY_QUOTE_CHARS)),
        None => JourneyOpening::Trace,
    }
}

/// 一次构建整页数据；`current` 是当前空间（用于书脊配色回落与对比度门槛）。
pub fn build_journey(
    state: &State,
    today: &str,
    months: usize,
    current: &Theme,
) -> JourneySnapshot {
    JourneySnapshot {
        opening: opening(state),
        spines: finished_spines(state, current),
        months: reading_river(state, today, months),
        sentences: recent_sentences(state, JOURNEY_SENTENCE_LIMIT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Book, Highlight, ReadingSession};

    fn book(id: &str, title: &str, finished_at: Option<&str>) -> Book {
        Book {
            id: id.into(),
            title: title.into(),
            author: "作者".into(),
            format: "epub".into(),
            imported_at: "2026-01-01T00:00:00Z".into(),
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
            finished_at: finished_at.map(str::to_owned),
            finish_letter: None,
            completion_ticket_no: None,
            total_reading_minutes: 0,
            source: None,
        }
    }

    fn session(
        date: &str,
        minutes: u32,
        book_id: Option<&str>,
        theme_id: Option<&str>,
    ) -> ReadingSession {
        ReadingSession {
            id: format!("s-{date}-{minutes}"),
            book_id: book_id.map(str::to_owned),
            date: date.into(),
            minutes,
            recorded_at: format!("{date}T20:00:00Z"),
            theme_id: theme_id.map(str::to_owned),
            words: 0,
            wpm: 0,
            start_cfi: None,
            end_cfi: None,
            start_chapter: None,
            end_chapter: None,
            source: "local".into(),
            session_kind: "read".into(),
        }
    }

    fn highlight(id: &str, text: &str, created_at: &str) -> Highlight {
        Highlight {
            id: id.into(),
            text: text.into(),
            cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
            created_at: created_at.into(),
            color: None,
            note: None,
        }
    }

    fn state_with(books: Vec<Book>, sessions: Vec<ReadingSession>) -> State {
        State {
            books,
            reading_sessions: sessions,
            ..State::default()
        }
    }

    #[test]
    fn empty_state_reports_empty_opening_and_no_sections() {
        let state = State::default();
        let snapshot = build_journey(&state, "2026-12-19", JOURNEY_MONTHS, &Theme::default());
        assert!(snapshot.is_empty());
        assert!(!snapshot.has_spines());
        assert!(!snapshot.has_river());
        assert!(!snapshot.has_sentences());
        assert!(!has_reading_trace(&state));
    }

    #[test]
    fn sessions_without_any_finished_book_still_build_a_river_and_no_spines() {
        let state = state_with(
            vec![book("b1", "在读的书", None)],
            vec![
                session("2026-12-10", 20, Some("b1"), Some("forest")),
                session("2026-12-11", 60, Some("b1"), Some("forest")),
            ],
        );
        let snapshot = build_journey(&state, "2026-12-19", JOURNEY_MONTHS, &Theme::default());
        assert!(!snapshot.is_empty());
        assert_eq!(snapshot.opening, JourneyOpening::Trace);
        assert!(!snapshot.has_spines(), "未读完的书不进书脊墙");
        assert!(snapshot.has_river());
        assert!(!snapshot.has_sentences());
        assert_eq!(snapshot.months.len(), 1);
        assert_eq!(snapshot.months[0].year_month, "2026-12");
        assert_eq!(snapshot.months[0].days.len(), 19, "当月只画到今天");
    }

    #[test]
    fn finished_books_are_ordered_by_finished_date_not_by_count() {
        let mut late = book("b-late", "后读完", Some("2026-11-02T09:00:00Z"));
        late.highlights = vec![];
        let early = book("b-early", "先读完", Some("2026-03-09T09:00:00Z"));
        let unparsable = book("b-bad", "日期坏掉", Some("not-a-date"));
        let mut state = state_with(
            vec![late, early, unparsable],
            vec![session("2026-03-01", 30, Some("b-early"), None)],
        );
        state.books[0]
            .highlights
            .push(highlight("h1", "一句", "2026-11-02T09:00:00Z"));
        let spines = finished_spines(&state, &Theme::default());
        assert_eq!(spines.len(), 2, "解析不出读完日期的书不进书脊墙");
        assert_eq!(spines[0].book_id, "b-early");
        assert_eq!(spines[0].finished_on, "2026-03-09");
        assert_eq!(spines[1].book_id, "b-late");
        assert_eq!(spines[1].finished_on, "2026-11-02");
    }

    #[test]
    fn river_draws_every_day_so_gaps_never_read_as_broken_streaks() {
        let state = state_with(
            vec![],
            vec![
                session("2026-12-01", 10, None, None),
                session("2026-12-02", 30, None, None),
                session("2026-12-19", 90, None, None),
            ],
        );
        let rows = reading_river(&state, "2026-12-19", JOURNEY_MONTHS);
        assert_eq!(rows.len(), 1);
        let days = &rows[0].days;
        assert_eq!(days.len(), 19);
        // 12-03 … 12-18 之间没有任何会话，但每天都画出来了（Empty 档），没有缺格。
        let empty_days: Vec<&str> = days
            .iter()
            .filter(|day| day.tier == DensityTier::Empty)
            .map(|day| day.date.as_str())
            .collect();
        assert_eq!(empty_days.len(), 16);
        assert!(empty_days.contains(&"2026-12-03"));
        assert!(empty_days.contains(&"2026-12-18"));
        assert_eq!(days[0].tier, DensityTier::Light);
        assert_eq!(days[1].tier, DensityTier::Steady);
        assert_eq!(days[18].tier, DensityTier::Deep);
        // 连续性语义不存在：没有任何字段能表达「断了几天」。
        for day in days {
            assert!(day.minutes == 0 || day.tier != DensityTier::Empty);
        }
    }

    #[test]
    fn density_tiers_follow_the_four_step_scale() {
        assert_eq!(DensityTier::of(0), DensityTier::Empty);
        assert_eq!(DensityTier::of(1), DensityTier::Light);
        assert_eq!(DensityTier::of(14), DensityTier::Light);
        assert_eq!(DensityTier::of(15), DensityTier::Steady);
        assert_eq!(DensityTier::of(45), DensityTier::Steady);
        assert_eq!(DensityTier::of(46), DensityTier::Deep);
        assert_eq!(DensityTier::Empty.level(), 0);
        assert_eq!(DensityTier::Deep.level(), 3);
    }

    #[test]
    fn river_never_starts_before_the_month_window() {
        let state = state_with(
            vec![],
            vec![
                session("2024-05-04", 30, None, None),
                session("2026-12-18", 30, None, None),
            ],
        );
        let rows = reading_river(&state, "2026-12-19", 3);
        assert_eq!(rows.first().unwrap().year_month, "2026-10");
        assert_eq!(rows.last().unwrap().year_month, "2026-12");
    }

    #[test]
    fn sentence_wall_keeps_the_twelve_most_recent_real_highlights() {
        let mut book = book("b1", "书", None);
        for day in 1..=15 {
            book.highlights.push(highlight(
                &format!("h{day}"),
                &format!("第 {day} 句"),
                &format!("2026-12-{day:02}T09:00:00Z"),
            ));
        }
        book.highlights.push(Highlight {
            id: "blank".into(),
            text: "   ".into(),
            cfi: "epubcfi(/6/2!/4/6/1:20)".into(),
            created_at: "2026-12-16T09:00:00Z".into(),
            color: None,
            note: None,
        });
        book.highlights.push(Highlight {
            id: "bad-cfi".into(),
            text: "没有可回原文的位置".into(),
            cfi: "not-a-cfi".into(),
            created_at: "2026-12-17T09:00:00Z".into(),
            color: None,
            note: None,
        });
        let state = state_with(vec![book], vec![]);
        let sentences = recent_sentences(&state, JOURNEY_SENTENCE_LIMIT);
        assert_eq!(sentences.len(), JOURNEY_SENTENCE_LIMIT);
        assert_eq!(sentences[0].highlight_id, "h15");
        assert_eq!(sentences[0].created_on, "2026-12-15");
        assert!(sentences.iter().all(|s| s.cfi.starts_with("epubcfi(")));
        assert!(sentences.iter().all(|s| !s.text.trim().is_empty()));
    }

    #[test]
    fn opening_is_built_from_the_readers_own_earliest_sentence() {
        let mut book = book("b1", "书", None);
        book.highlights
            .push(highlight("old", "最早的一句", "2026-01-02T09:00:00Z"));
        book.highlights
            .push(highlight("new", "后来的一句", "2026-06-02T09:00:00Z"));
        let state = state_with(vec![book], vec![]);
        assert_eq!(
            opening(&state),
            JourneyOpening::Sentence("最早的一句".into())
        );
    }

    #[test]
    fn long_quotes_are_clipped_with_the_shared_ellipsis() {
        let long = "一".repeat(JOURNEY_QUOTE_CHARS + 5);
        let clipped = clip_quote(&long, JOURNEY_QUOTE_CHARS);
        assert!(clipped.ends_with("……"));
        assert_eq!(clipped.chars().count(), JOURNEY_QUOTE_CHARS + 2);
        assert_eq!(clip_quote("短句", 40), "短句");
    }

    #[test]
    fn spine_colors_keep_ink_readable_against_the_fill() {
        let current = Theme::default();
        let mut spine = book("b1", "书", Some("2026-01-02T09:00:00Z"));
        spine.id = "b1".into();
        let state = state_with(
            vec![spine],
            vec![session("2026-01-02", 30, Some("b1"), Some("lantern"))],
        );
        let spines = finished_spines(&state, &current);
        assert_eq!(spines.len(), 1);
        let ratio = contrast(&spines[0].ink, &spines[0].fill);
        assert!(ratio >= 4.5, "书名字色对书脊填充必须 ≥4.5:1，实测 {ratio}");
        assert!(
            contrast(&spines[0].fill, &current.paper) >= 3.0,
            "书脊对当前纸面必须 ≥3:1"
        );
    }

    fn bundled_demo(id: &str) -> Book {
        let mut demo = book(id, "在林间，慢慢来", None);
        demo.author = "微光阅读 · 原创示例".into();
        demo
    }

    /// DESIGN §3.1 v2.5：示范书翻开之前不计入阅读史与旅程五段；翻开之后按普通书处理。
    #[test]
    fn unopened_demo_book_leaves_no_trace_until_it_is_really_opened() {
        let mut state = state_with(
            vec![bundled_demo("demo")],
            vec![session("2026-12-10", 20, Some("demo"), None)],
        );
        assert!(is_bundled_demo_book(&state.books[0]));
        assert!(demo_book_is_unopened(&state.books[0]));
        assert!(!has_reading_trace(&state), "未翻开的示范书不留痕迹");
        let snapshot = build_journey(&state, "2026-12-19", JOURNEY_MONTHS, &Theme::default());
        assert!(snapshot.is_empty(), "五段全空：{snapshot:?}");
        assert!(!snapshot.has_river());
        assert!(!snapshot.has_spines());
        assert!(!snapshot.has_sentences());

        // 真正翻开（产生真实阅读位置）之后照常计入。
        state.books[0].location = Some(crate::model::Location {
            book_id: "demo".into(),
            cfi: "epubcfi(/6/2!/4/6/1:0)".into(),
        });
        assert!(!demo_book_is_unopened(&state.books[0]));
        assert!(has_reading_trace(&state));
        let snapshot = build_journey(&state, "2026-12-19", JOURNEY_MONTHS, &Theme::default());
        assert_eq!(snapshot.opening, JourneyOpening::Trace);
        assert!(snapshot.has_river());
        assert_eq!(snapshot.months[0].days[9].minutes, 20);
    }

    /// 读者自己导入的同名书（作者不同）不是示范书，照常计入。
    #[test]
    fn a_readers_own_book_with_the_demo_title_is_not_treated_as_the_demo() {
        let mut own = book("own", "在林间，慢慢来", None);
        own.author = "某位作者".into();
        let state = state_with(
            vec![own],
            vec![session("2026-12-10", 20, Some("own"), None)],
        );
        assert!(!is_bundled_demo_book(&state.books[0]));
        assert!(!demo_book_is_unopened(&state.books[0]));
        assert!(has_reading_trace(&state));
    }

    /// 旧 `state.json`（没有四个新开关）照常读取：周快照 / 字数 / 节气窗景默认开，速度默认关。
    #[test]
    fn legacy_state_without_metric_switches_keeps_reading_pace_off() {
        let legacy = serde_json::json!({
            "version": 2,
            "books": [],
            "journal": [],
            "theme": Theme::default(),
            "custom_themes": [],
            "mode": "scrolled",
            "last_book": null,
            "privacy_seen": true,
        });
        let state: State = serde_json::from_value(legacy).expect("旧 state.json 必须照常读取");
        assert!(state.show_weekly_snapshot);
        assert!(state.show_word_count);
        assert!(!state.show_reading_pace, "阅读速度默认不外泄");
        assert!(state.seasonal_window_scene);
    }
}
