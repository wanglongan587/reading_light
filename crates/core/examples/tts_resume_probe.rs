//! 听书续播验证探针（开发期工具，不参与门禁）。
//!
//! 用法：`cargo run -p glow-core --example tts_resume_probe -- <book.epub> [legacy_max_chars] [samples]`
//!
//! 验证两件事：
//! 1. 换一套分句方式后，「按旧片段下标续播」会跳到别的句子（问题确实存在）；
//! 2. 「按 CFI 续播」总能落回包含原位置的同一句（修复有效）。
//!
//! 旧分句方式（接线前的 `split_into_tts_chunks`）在这里按原样复刻，并额外记录每个片段的
//! 章节内字符偏移，以便生成 CFI 锚点。

use glow_core::book_context::{
    ParsedEpubBook, TtsSegment, extract_epub_chapters, extract_tts_segments_in, parse_epub_book,
    tts_position_cfi_in, tts_segment_index_at, tts_segment_index_for_cfi_in,
};
use std::time::Instant;

fn trim_bounds(chars: &[char]) -> (usize, usize) {
    let start = chars.iter().take_while(|c| c.is_whitespace()).count();
    let end = chars
        .iter()
        .rposition(|c| !c.is_whitespace())
        .map(|i| i + 1)
        .unwrap_or(start);
    (start, end)
}

/// 接线前的分句逻辑（原 `split_into_tts_chunks`），额外返回片段在段落里的字符区间。
fn legacy_chunks(paragraph: &str, max_chars: usize) -> Vec<(usize, usize, String)> {
    let chars: Vec<char> = paragraph.chars().collect();
    let (lead, end) = trim_bounds(&chars);
    if lead >= end {
        return Vec::new();
    }
    let clean = &chars[lead..end];
    if clean.len() <= max_chars {
        return vec![(lead, end, clean.iter().collect())];
    }
    let mut out: Vec<(usize, usize, String)> = Vec::new();
    let mut buf: Vec<char> = Vec::new();
    let mut buf_start = 0usize;
    for (i, ch) in clean.iter().enumerate() {
        buf.push(*ch);
        let count = buf.len();
        let is_sentence_end = matches!(ch, '。' | '！' | '？' | '；' | '.' | '!' | '?' | ';');
        let is_soft_pause = matches!(ch, '，' | ',' | '：' | ':' | '、');
        if (is_sentence_end && count >= 40)
            || (is_soft_pause && count >= max_chars.saturating_sub(30))
            || count >= max_chars
        {
            let (s, e) = trim_bounds(&buf);
            if s < e {
                let text: String = buf[s..e].iter().collect();
                out.push((lead + buf_start + s, lead + buf_start + e, text));
            }
            buf.clear();
            buf_start = i + 1;
        }
    }
    if !buf.is_empty() {
        let (s, e) = trim_bounds(&buf);
        if s < e {
            let text: String = buf[s..e].iter().collect();
            if text.chars().count() < 16
                && let Some(last) = out.last_mut()
            {
                last.1 = lead + buf_start + e;
                last.2.push_str(&text);
            } else {
                out.push((lead + buf_start + s, lead + buf_start + e, text));
            }
        }
    }
    out
}

fn legacy_segments(epub: &[u8], max_chars: usize) -> Vec<TtsSegment> {
    let chapters = extract_epub_chapters(epub).expect("解析章节");
    let mut out = Vec::new();
    for ch in &chapters {
        let mut base = 0usize;
        for para in &ch.paragraphs {
            for (s, e, text) in legacy_chunks(para, max_chars) {
                if text.chars().count() >= 2 {
                    out.push(TtsSegment {
                        chapter_index: ch.index,
                        chapter_title: ch.title.clone(),
                        text,
                        char_start: base + s,
                        char_end: base + e,
                    });
                }
            }
            base += para.chars().count() + 1;
        }
    }
    out
}

fn expected_index(replanned: &[TtsSegment], seg: &TtsSegment) -> Option<usize> {
    replanned.iter().position(|s| {
        s.chapter_index == seg.chapter_index
            && s.char_start <= seg.char_start
            && seg.char_start < s.char_end
    })
}

/// 真实续播路径的耗时：解析一次 + 重新分句 + 一个锚点 + 严格解析回片段下标。
fn resume_cost(parsed: &ParsedEpubBook, replanned: &[TtsSegment], anchor: &TtsSegment) -> u128 {
    let t = Instant::now();
    let cfi =
        tts_position_cfi_in(parsed, anchor.chapter_index, anchor.char_start).expect("锚点应可生成");
    let idx = tts_segment_index_for_cfi_in(parsed, replanned, &cfi).expect("按 CFI 续播应可解析");
    assert!(idx < replanned.len());
    t.elapsed().as_millis()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .expect("用法：tts_resume_probe <book.epub> [legacy_max_chars] [samples]");
    let legacy_max: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(200);
    let samples: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(40);
    let bytes = std::fs::read(&path).expect("读取 EPUB");

    let t0 = Instant::now();
    let parsed = parse_epub_book(&bytes).expect("解析 EPUB");
    let parse_ms = t0.elapsed().as_millis();
    let chapters = extract_epub_chapters(&bytes).expect("提取章节").len();

    let t1 = Instant::now();
    let (replanned, _) = extract_tts_segments_in(&parsed, None, None, None).expect("分句（新）");
    let plan_ms = t1.elapsed().as_millis();

    let legacy = legacy_segments(&bytes, legacy_max);

    println!("== {path}");
    println!("章节数：{chapters}　parse_epub_book：{parse_ms} ms　重新分句：{plan_ms} ms");
    println!(
        "片段数：旧分句 {} 段（max_chars={legacy_max}） / 新分句 {} 段",
        legacy.len(),
        replanned.len()
    );

    // 1) 全量统计：按旧下标续播会跳句多少段（只比偏移，不生成锚点）。
    let mut drifted = 0usize;
    let mut mapped = 0usize;
    for (legacy_idx, seg) in legacy.iter().enumerate() {
        let Some(expected) = expected_index(&replanned, seg) else {
            continue;
        };
        mapped += 1;
        if legacy_idx.min(replanned.len().saturating_sub(1)) != expected {
            drifted += 1;
        }
    }
    println!(
        "可映射的旧片段：{mapped} / {}；按旧下标续播会跳句：{drifted} 段（{:.1}%）",
        legacy.len(),
        if mapped == 0 {
            0.0
        } else {
            drifted as f64 * 100.0 / mapped as f64
        }
    );

    // 2) 抽样验证：按 CFI 续播必须落回同一句。
    let step = (legacy.len() / samples.max(1)).max(1);
    let mut checked = 0usize;
    let mut anchored = 0usize;
    let mut offset_fallback = 0usize;
    let mut worst_ms = 0u128;
    let mut shown = 0usize;
    for (legacy_idx, seg) in legacy.iter().enumerate().step_by(step) {
        let Some(expected) = expected_index(&replanned, seg) else {
            continue;
        };
        checked += 1;
        let by_index = legacy_idx.min(replanned.len().saturating_sub(1));
        match tts_position_cfi_in(&parsed, seg.chapter_index, seg.char_start) {
            Ok(cfi) => {
                let by_cfi = tts_segment_index_for_cfi_in(&parsed, &replanned, &cfi)
                    .expect("按 CFI 续播应可解析");
                assert_eq!(by_cfi, expected, "按 CFI 续播必须回到同一句");
                anchored += 1;
                worst_ms = worst_ms.max(resume_cost(&parsed, &replanned, seg));
            }
            Err(_) => {
                let by_offset = tts_segment_index_at(&replanned, seg.chapter_index, seg.char_start);
                assert_eq!(by_offset, Some(expected), "偏移回退也必须回到同一句");
                offset_fallback += 1;
            }
        }
        if by_index != expected && shown < 5 {
            println!(
                "  旧下标 {legacy_idx}：旧片段「{}」→ 旧下标续播落在「{}」，按 CFI 续播落在「{}」",
                head(&seg.text),
                head(&replanned[by_index].text),
                head(&replanned[expected].text),
            );
            shown += 1;
        }
    }
    println!(
        "抽样 {checked} 段：CFI 锚点 {anchored} 段全部回到同一句；锚点不可生成 {offset_fallback} 段（偏移回退同样回到同一句）；单次续播最慢 {worst_ms} ms"
    );
}

fn head(text: &str) -> String {
    let trimmed: String = text.chars().take(16).collect();
    format!("{trimmed}…")
}
