//! Sentence-level speech planning for read-aloud (听书) highlighting and click-to-seek.
//!
//! Pure text logic with no network or platform dependency, so it is available in every
//! build configuration; [`crate::tts`] re-exports it under the historical
//! `crate::tts::plan_segments` path.

/// Role of a planned unit. Chosen from the last meaningful character of the segment, so a
/// merged short fragment keeps the kind of the punctuation it ends with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TtsSegmentKind {
    /// Ends at sentence-final punctuation (`。！？；…` / `.!?;`), possibly followed by
    /// closing quotes, brackets and whitespace that belong to the same sentence.
    Sentence,
    /// Ends at a soft pause (`，`, `、`, `,`) because the sentence exceeded `max_chars`.
    Clause,
    /// Has no terminal punctuation: a hard split at `max_chars`, an unterminated tail,
    /// or whitespace-only leftover text.
    Remainder,
}

/// One speakable unit produced by [`plan_segments`].
///
/// `char_start` / `char_end` are **character** indices (not bytes, not UTF-16) into the
/// original text, with `char_end` exclusive. `text` is the exact original slice, so
/// concatenating every segment in order restores the input character for character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TtsSegment {
    pub text: String,
    pub char_start: usize,
    pub char_end: usize,
    pub kind: TtsSegmentKind,
}

/// Segments with fewer non-whitespace characters than this are merged into a neighbour.
const MIN_SEGMENT_CHARS: usize = 6;

/// Western abbreviations whose trailing period must never end a sentence.
const ABBREVIATIONS: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "etc", "no", "fig", "jr", "sr", "inc", "ltd",
    "co", "approx", "dept", "est", "al", "cf",
];

/// Quote / bracket pairs that suppress splitting while they stay open.
const DELIMITER_PAIRS: &[(char, char)] = &[
    ('「', '」'),
    ('『', '』'),
    ('“', '”'),
    ('‘', '’'),
    ('（', '）'),
    ('(', ')'),
    ('《', '》'),
    ('〈', '〉'),
    ('【', '】'),
    ('[', ']'),
];

fn is_cjk_sentence_end(c: char) -> bool {
    matches!(c, '。' | '！' | '？' | '；')
}

fn is_western_sentence_end(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | ';')
}

fn is_soft_break(c: char) -> bool {
    matches!(c, '，' | '、' | ',')
}

fn is_closing_delimiter(c: char) -> bool {
    DELIMITER_PAIRS.iter().any(|(_, close)| *close == c) || c == '"'
}

fn opener_for(closer: char) -> Option<char> {
    DELIMITER_PAIRS
        .iter()
        .find(|(_, close)| *close == closer)
        .map(|(open, _)| *open)
}

fn is_opening_delimiter(c: char) -> bool {
    DELIMITER_PAIRS.iter().any(|(open, _)| *open == c)
}

fn is_ellipsis_char(c: char) -> bool {
    c == '.' || c == '…'
}

/// `i` belongs to a run of two or more `.` / `…` characters, i.e. an ellipsis that must
/// never be read as a sentence end. A lone `…` still counts as a sentence end.
fn in_ellipsis_run(chars: &[char], i: usize) -> bool {
    (i > 0 && is_ellipsis_char(chars[i - 1]))
        || chars.get(i + 1).is_some_and(|&c| is_ellipsis_char(c))
}

/// Western terminators only end a sentence when nothing word-like follows directly.
fn next_allows_terminator(chars: &[char], i: usize) -> bool {
    match chars.get(i + 1) {
        None => true,
        Some(&c) => {
            c.is_whitespace()
                || is_closing_delimiter(c)
                || is_western_sentence_end(c)
                || is_cjk_sentence_end(c)
                || c == '…'
        }
    }
}

/// The period at `i` closes an abbreviation (`Mr.`, `etc.`) or an initial (`U.S.`, `e.g.`).
fn is_abbreviation(chars: &[char], i: usize) -> bool {
    let mut start = i;
    while start > 0 && chars[start - 1].is_ascii_alphabetic() {
        start -= 1;
    }
    let len = i - start;
    if len == 0 {
        return false;
    }
    if len == 1 {
        return true;
    }
    let token: String = chars[start..i]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    ABBREVIATIONS.contains(&token.as_str())
}

fn is_sentence_boundary(chars: &[char], depths: &[usize], i: usize) -> bool {
    if depths[i] > 0 {
        return false;
    }
    let c = chars[i];
    if c == '…' {
        return !in_ellipsis_run(chars, i);
    }
    if is_cjk_sentence_end(c) {
        return true;
    }
    if !is_western_sentence_end(c) || !next_allows_terminator(chars, i) {
        return false;
    }
    if c == '.' {
        if in_ellipsis_run(chars, i) {
            return false;
        }
        let decimal = i > 0
            && chars[i - 1].is_ascii_digit()
            && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit());
        if decimal || is_abbreviation(chars, i) {
            return false;
        }
    }
    true
}

/// `depths[i]` is the number of still-open quotes / brackets in front of index `i`.
/// A straight double quote is only honoured when the text contains an even number of them,
/// so a stray `"` cannot silence sentence splitting for the rest of the text.
fn delimiter_depths(chars: &[char]) -> Vec<usize> {
    let balanced_double_quotes = chars.iter().filter(|c| **c == '"').count() % 2 == 0;
    let mut depths = Vec::with_capacity(chars.len());
    let mut stack: Vec<char> = Vec::new();
    let mut double_quote_open = false;
    for &c in chars {
        depths.push(stack.len() + usize::from(double_quote_open));
        if c == '"' {
            if balanced_double_quotes {
                double_quote_open = !double_quote_open;
            }
        } else if is_opening_delimiter(c) {
            stack.push(c);
        } else if let Some(open) = opener_for(c)
            && let Some(pos) = stack.iter().rposition(|&o| o == open)
        {
            stack.remove(pos);
        }
    }
    depths
}

/// Extend a boundary forward over repeated terminators, closing quotes / brackets and
/// whitespace, so the next segment starts on readable text.
fn absorb_terminator(chars: &[char], from: usize, limit: usize) -> usize {
    let mut end = from;
    while end < limit {
        let c = chars[end];
        if is_cjk_sentence_end(c)
            || is_western_sentence_end(c)
            || c == '…'
            || is_closing_delimiter(c)
            || c.is_whitespace()
        {
            end += 1;
        } else {
            break;
        }
    }
    end
}

fn content_chars(prefix: &[usize], start: usize, end: usize) -> usize {
    prefix[end] - prefix[start]
}

/// Cut `[start, end)` into pieces no longer than `limit` non-whitespace characters,
/// preferring soft pauses (`，、,`) outside quotes, then whitespace, then a hard cut.
fn split_overlong(
    chars: &[char],
    depths: &[usize],
    prefix: &[usize],
    start: usize,
    end: usize,
    limit: usize,
) -> Vec<(usize, usize)> {
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    let mut from = start;
    while content_chars(prefix, from, end) > limit {
        let mut soft_best: Option<usize> = None;
        let mut soft_any: Option<usize> = None;
        let mut whitespace_cut: Option<usize> = None;
        let mut idx = from;
        while idx < end && content_chars(prefix, from, idx + 1) <= limit {
            if chars[idx].is_whitespace() {
                whitespace_cut = Some(idx + 1);
            } else if depths[idx] == 0 && is_soft_break(chars[idx]) {
                soft_any = Some(idx + 1);
                if content_chars(prefix, idx + 1, end) >= MIN_SEGMENT_CHARS {
                    soft_best = Some(idx + 1);
                }
            }
            idx += 1;
        }
        let cut = soft_best
            .or(soft_any)
            .or(whitespace_cut)
            .unwrap_or(idx)
            .max(from + 1)
            .min(end);
        let mut piece_end = cut;
        while piece_end < end && chars[piece_end].is_whitespace() {
            piece_end += 1;
        }
        pieces.push((from, piece_end));
        from = piece_end;
    }
    pieces.push((from, end));

    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(pieces.len());
    for (idx, &(piece_start, piece_end)) in pieces.iter().enumerate() {
        let short = idx > 0 && content_chars(prefix, piece_start, piece_end) < MIN_SEGMENT_CHARS;
        if short && let Some(last) = merged.last_mut() {
            last.1 = piece_end;
        } else {
            merged.push((piece_start, piece_end));
        }
    }
    merged
}

fn classify(chars: &[char], start: usize, end: usize) -> TtsSegmentKind {
    let mut i = end;
    while i > start && (chars[i - 1].is_whitespace() || is_closing_delimiter(chars[i - 1])) {
        i -= 1;
    }
    if i == start {
        return TtsSegmentKind::Remainder;
    }
    let c = chars[i - 1];
    if is_cjk_sentence_end(c) || is_western_sentence_end(c) || c == '…' {
        TtsSegmentKind::Sentence
    } else if is_soft_break(c) {
        TtsSegmentKind::Clause
    } else {
        TtsSegmentKind::Remainder
    }
}

/// Plan speakable units for sentence-level highlighting and click-to-seek.
///
/// The whole input is covered by contiguous segments, so concatenating `text` in order
/// restores the original string exactly (whitespace and newlines included). Offsets are
/// character indices, never byte offsets, so no segment can split a multi-byte character.
///
/// `max_chars` bounds the non-whitespace length of a segment; it is clamped to
/// [`MIN_SEGMENT_CHARS`] so an overlong sentence split at `，、,` can never produce a
/// fragment shorter than the minimum segment length. The tail of a hard split may be
/// merged back into the previous piece, which can exceed `max_chars` slightly.
pub fn plan_segments(text: &str, max_chars: usize) -> Vec<TtsSegment> {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total == 0 {
        return Vec::new();
    }
    let limit = max_chars.max(MIN_SEGMENT_CHARS);
    let depths = delimiter_depths(&chars);
    let mut prefix = Vec::with_capacity(total + 1);
    prefix.push(0usize);
    let mut running = 0usize;
    for c in &chars {
        running += usize::from(!c.is_whitespace());
        prefix.push(running);
    }

    // 1. Sentence boundaries, never inside quotes / brackets.
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < total {
        if is_sentence_boundary(&chars, &depths, i) {
            let end = absorb_terminator(&chars, i + 1, total);
            ranges.push((start, end));
            start = end;
            i = end;
        } else {
            i += 1;
        }
    }
    if start < total {
        ranges.push((start, total));
    }

    // 2. Merge fragments shorter than MIN_SEGMENT_CHARS into a neighbour.
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    let mut idx = 0usize;
    while idx < ranges.len() {
        let (range_start, mut range_end) = ranges[idx];
        while content_chars(&prefix, range_start, range_end) < MIN_SEGMENT_CHARS
            && idx + 1 < ranges.len()
        {
            idx += 1;
            range_end = ranges[idx].1;
        }
        merged.push((range_start, range_end));
        idx += 1;
    }
    if merged.len() > 1 {
        let last = merged.len() - 1;
        if content_chars(&prefix, merged[last].0, merged[last].1) < MIN_SEGMENT_CHARS {
            let tail_end = merged[last].1;
            merged[last - 1].1 = tail_end;
            merged.pop();
        }
    }

    // 3. Split overlong sentences at soft pauses.
    let mut planned: Vec<(usize, usize)> = Vec::with_capacity(merged.len());
    for (range_start, range_end) in merged {
        planned.extend(split_overlong(
            &chars,
            &depths,
            &prefix,
            range_start,
            range_end,
            limit,
        ));
    }

    planned
        .into_iter()
        .map(|(seg_start, seg_end)| TtsSegment {
            text: chars[seg_start..seg_end].iter().collect(),
            char_start: seg_start,
            char_end: seg_end,
            kind: classify(&chars, seg_start, seg_end),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(segments: &[TtsSegment]) -> String {
        segments.iter().map(|s| s.text.as_str()).collect()
    }

    fn texts(segments: &[TtsSegment]) -> Vec<&str> {
        segments.iter().map(|s| s.text.as_str()).collect()
    }

    /// Every segment must be addressable by its character offsets, and the concatenation
    /// must restore the original text exactly.
    fn assert_restores(text: &str, segments: &[TtsSegment]) {
        assert_eq!(joined(segments), text, "segments must restore the original");
        let mut cursor = 0usize;
        for seg in segments {
            assert_eq!(seg.char_start, cursor, "segments must be contiguous");
            let slice: String = text
                .chars()
                .skip(seg.char_start)
                .take(seg.char_end - seg.char_start)
                .collect();
            assert_eq!(slice, seg.text, "char offsets must address the same text");
            cursor = seg.char_end;
        }
        assert_eq!(cursor, text.chars().count(), "segments must cover the text");
    }

    #[test]
    fn plan_segments_splits_at_chinese_and_western_sentence_ends() {
        let text = "今晚慢慢来，不必着急。明天再说吧！这样真的好吗？先歇一歇再说；明天见。\
                    Take your time. Are you sure? Yes; indeed.";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "今晚慢慢来，不必着急。",
                "明天再说吧！",
                "这样真的好吗？",
                "先歇一歇再说；",
                "明天见。Take your time. ",
                "Are you sure? ",
                "Yes; indeed.",
            ]
        );
        assert!(segments.iter().all(|s| s.kind == TtsSegmentKind::Sentence));
    }

    #[test]
    fn plan_segments_never_splits_inside_quotes_or_brackets() {
        let text = "他说：「今天很好。」然后离开了。（见附录）Done (see note).";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "他说：「今天很好。」然后离开了。",
                "（见附录）Done (see note)."
            ]
        );
    }

    #[test]
    fn closing_quote_stays_with_the_previous_sentence() {
        let text = "今天真的很累了。”她说完就走了。";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec!["今天真的很累了。”", "她说完就走了。"]
        );
        assert_eq!(segments[0].kind, TtsSegmentKind::Sentence);

        // A sentence ending inside a quote is not a boundary at all.
        let quoted = "他轻轻地说：“晚安。”然后关上了灯。";
        let quoted_segments = plan_segments(quoted, 60);
        assert_restores(quoted, &quoted_segments);
        assert_eq!(texts(&quoted_segments), vec![quoted]);
    }

    #[test]
    fn plan_segments_keeps_abbreviations_decimals_and_ellipses() {
        let text = "Mr. Smith paid 3.14 dollars in the U.S. He bought milk, eggs, etc. \
                    He waited... then left…… finally.";
        let segments = plan_segments(text, 120);
        assert_restores(text, &segments);
        assert_eq!(texts(&segments), vec![text]);

        let ellipsis = "他犹豫了很久……然后还是走了。";
        assert_eq!(texts(&plan_segments(ellipsis, 60)), vec![ellipsis]);

        // A lone … is a sentence end, a …… run is not.
        let lone = "他犹豫了很久…然后还是走了。";
        let lone_segments = plan_segments(lone, 60);
        assert_restores(lone, &lone_segments);
        assert_eq!(
            texts(&lone_segments),
            vec!["他犹豫了很久…", "然后还是走了。"]
        );
    }

    #[test]
    fn short_fragments_merge_into_a_neighbouring_sentence() {
        let head = "好。今天天气很好，我们出去走走。";
        assert_eq!(texts(&plan_segments(head, 60)), vec![head]);

        let tail = "今天天气很好，我们出去走走。好。";
        assert_eq!(texts(&plan_segments(tail, 60)), vec![tail]);

        let middle = "第一句话在这里。第二句。好。第三句话也在这里。";
        let segments = plan_segments(middle, 60);
        assert_restores(middle, &segments);
        assert_eq!(
            texts(&segments),
            vec!["第一句话在这里。", "第二句。好。", "第三句话也在这里。"]
        );
    }

    #[test]
    fn overlong_sentence_splits_into_clauses_at_soft_breaks() {
        let text = "他慢慢地走在回家的路上，路灯一盏一盏亮起来，远处的狗叫了两声。";
        let segments = plan_segments(text, 12);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "他慢慢地走在回家的路上，",
                "路灯一盏一盏亮起来，",
                "远处的狗叫了两声。"
            ]
        );
        assert_eq!(
            segments.iter().map(|s| s.kind).collect::<Vec<_>>(),
            vec![
                TtsSegmentKind::Clause,
                TtsSegmentKind::Clause,
                TtsSegmentKind::Sentence
            ]
        );

        // No soft pause available: hard split, still restorable and still bounded.
        let plain = "这是一段没有任何标点符号的很长的文字需要被切开";
        let plain_segments = plan_segments(plain, 6);
        assert_restores(plain, &plain_segments);
        assert!(plain_segments.len() > 1);
        assert!(
            plain_segments
                .iter()
                .all(|s| s.kind == TtsSegmentKind::Remainder)
        );
    }

    #[test]
    fn overlong_western_text_prefers_commas_then_whitespace() {
        let text = "alpha beta gamma, delta epsilon zeta, eta theta iota";
        let segments = plan_segments(text, 20);
        assert_restores(text, &segments);
        assert_eq!(
            texts(&segments),
            vec![
                "alpha beta gamma, ",
                "delta epsilon zeta, ",
                "eta theta iota"
            ]
        );
        assert_eq!(
            segments.iter().map(|s| s.kind).collect::<Vec<_>>(),
            vec![
                TtsSegmentKind::Clause,
                TtsSegmentKind::Clause,
                TtsSegmentKind::Remainder
            ]
        );

        // Without a soft pause the hard cut falls back to whitespace, never mid-word.
        let plain = "this sentence has no commas at all and keeps going for a while";
        let plain_segments = plan_segments(plain, 20);
        assert_restores(plain, &plain_segments);
        assert!(plain_segments.len() > 1);
        assert!(
            plain_segments[..plain_segments.len() - 1]
                .iter()
                .all(|s| s.text.ends_with(' '))
        );
    }

    #[test]
    fn concatenation_restores_original_whitespace_and_newlines() {
        for text in [
            "  开头有空白。\n\n第二段在这里。\t制表符也在。",
            "月亮🌙很美。夜深了。",
            "中英 mixed 混排。OK? fine; ok.",
            "……",
            "   ",
            "no punctuation at all",
            "CRLF\r\n换行也保留。",
            "（括号里不能切。）外面可以。",
        ] {
            for max_chars in [1usize, 6, 12, 60, 200] {
                let segments = plan_segments(text, max_chars);
                assert_restores(text, &segments);
            }
        }
    }

    #[test]
    fn char_offsets_are_character_indices_and_utf8_safe() {
        let text = "月亮🌙很美。夜深了，灯还亮着。";
        let segments = plan_segments(text, 60);
        assert_restores(text, &segments);
        assert_eq!(texts(&segments), vec!["月亮🌙很美。", "夜深了，灯还亮着。"]);
        assert_eq!(segments[0].char_start, 0);
        assert_eq!(segments[0].char_end, 6);
        assert_eq!(segments[1].char_start, 6);
        assert_eq!(segments[1].char_end, 15);

        let byte_offsets: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        for seg in &segments {
            let start_byte = byte_offsets[seg.char_start];
            let end_byte = byte_offsets
                .get(seg.char_end)
                .copied()
                .unwrap_or(text.len());
            assert!(text.is_char_boundary(start_byte));
            assert!(text.is_char_boundary(end_byte));
            assert_eq!(&text[start_byte..end_byte], seg.text);
        }
    }

    #[test]
    fn kinds_cover_sentence_clause_and_remainder() {
        let sentence = plan_segments("今天天气很好。", 60);
        assert_eq!(sentence[0].kind, TtsSegmentKind::Sentence);

        let clause = plan_segments("他慢慢地走在回家的路上，路灯一盏一盏亮起来。", 12);
        assert!(clause.iter().any(|s| s.kind == TtsSegmentKind::Clause));

        let remainder = plan_segments("这段文字没有句末标点", 60);
        assert_eq!(remainder[0].kind, TtsSegmentKind::Remainder);

        let blank = plan_segments("  \n ", 60);
        assert_eq!(blank.len(), 1);
        assert_eq!(blank[0].kind, TtsSegmentKind::Remainder);
        assert_restores("  \n ", &blank);
    }

    #[test]
    fn degenerate_inputs_terminate_and_restore() {
        assert!(plan_segments("", 60).is_empty());

        let text = "短。";
        assert_restores(text, &plan_segments(text, 0));
        assert_restores(text, &plan_segments(text, 1));

        let long = "一二三四五六七八九十".repeat(20);
        for max_chars in [0usize, 1, 3, 6, 7] {
            let segments = plan_segments(&long, max_chars);
            assert_restores(&long, &segments);
            assert!(!segments.is_empty());
        }
    }
}
