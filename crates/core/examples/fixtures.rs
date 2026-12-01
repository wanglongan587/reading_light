use flate2::{Compression, write::ZlibEncoder};
use glow_core::library::{pack, text_epub, unpack};
use std::{fs, io::Write, path::PathBuf};

/// Deterministic spine-regression samples (issue #11).
///
/// Both fixtures start from the exact bytes of `text_epub` (same input text,
/// same metadata) so they are byte-for-byte reproducible on every platform.
/// The container/OPF/nav files are rebuilt with the `text_epub` structure and
/// only the spine shape differs:
/// - `legacy-spine.epub`: first spine item is a full-screen cover page (large
///   image, short caption), followed by the five readable body chapters.
/// - `broken-spine.epub`: first spine item points at a manifest entry whose
///   file is missing from the archive; navigation still lists all chapters.
fn main() -> anyhow::Result<()> {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or("target/fixtures".into()));
    fs::create_dir_all(&dir)?;
    let mut text = String::from("# 第一章 窗边\n今天有些疲惫。让文字陪你坐一会儿。\n");
    for i in 0..110 {
        text.push_str(&format!("第 {i} 段：一个人也可以慢慢读书。The light falls gently across the page. 字体、行距和窗口可以变化，故事里的位置应该被记住。\n"));
    }
    text.push_str("# 第二章 明天\n希望像一粒种子，不必急着开花。\n");
    fs::write(
        dir.join("book.epub"),
        glow_core::library::text_epub(&text, "测试阅读", "微光测试")?,
    )?;
    let mut external = String::new();
    for (index, heading) in ["CHAPTER I", "CHAPTER II", "CHAPTER III", "CHAPTER IV"]
        .iter()
        .enumerate()
    {
        external.push_str(&format!(
            "# {heading}\nThe light falls gently across page {}.\nReading should remain in place.\n\n",
            index + 1
        ));
    }
    fs::write(
        dir.join("external.epub"),
        glow_core::library::text_epub(&external, "External Fixture", "Test Author")?,
    )?;

    // Five original (non-copyrighted) chapters: the first one is deliberately
    // long so the sample exercises multi-page pagination and whole-book search.
    let mut legacy_text = String::from("# 第一章 灯塔来信\n");
    for i in 0..40 {
        legacy_text.push_str(&format!(
            "第 {i} 段：守塔人把旧信摊在窗台上，海风翻页的声音像有人在低声朗读。The keeper reread the letter while the lamp turned slowly above the quiet harbor.\n"
        ));
    }
    for (heading, body) in [
        ("第二章 雾中钟声", "钟声穿过浓雾，船影在港口外停了一夜。"),
        (
            "第三章 旧书店",
            "书店主人把钥匙留在柜台下，等一个愿意听故事的人。",
        ),
        (
            "第四章 星图",
            "星图上的墨迹已经褪色，航线却还记得每一座岛。",
        ),
        (
            "第五章 归航",
            "归航的汽笛响起时，灯塔的光正好落在信封的落款上。",
        ),
    ] {
        legacy_text.push_str(&format!("# {heading}\n{body}\n"));
        legacy_text
            .push_str("海浪把这一段故事轻轻推向下一页，读者可以慢慢翻页，也可以搜索任何一句话。\n");
    }
    let title = "灯塔来信";
    let author = "微光测试集";
    let base = text_epub(&legacy_text, title, author)?;

    // Legacy full-screen cover spine: prepend a cover manifest item + spine
    // entry whose page is a single large image and one short caption line.
    let mut legacy = unpack(&base)?;
    let opf = String::from_utf8(legacy["book.opf"].clone())?;
    let opf = opf
        .replace(
            "<manifest>",
            "<manifest><item id=\"cover-image\" href=\"cover.png\" media-type=\"image/png\"/>",
        )
        .replace(
            "<item id=\"c0\"",
            "<item id=\"cover\" href=\"cover.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"c0\"",
        )
        .replace("<spine>", "<spine><itemref idref=\"cover\"/>");
    legacy.insert("book.opf".into(), opf.into_bytes());
    let nav = String::from_utf8(legacy["nav.xhtml"].clone())?;
    let nav = nav.replace("<ol>", "<ol><li><a href=\"cover.xhtml\">封面</a></li>");
    legacy.insert("nav.xhtml".into(), nav.into_bytes());
    legacy.insert(
        "cover.xhtml".into(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>封面</title></head><body><p><img src=\"cover.png\" alt=\"封面插图\"/></p><p>封面</p></body></html>"
            .as_bytes()
            .to_vec(),
    );
    legacy.insert("cover.png".into(), cover_png(900, 1200)?);
    fs::write(dir.join("legacy-spine.epub"), pack(&legacy)?)?;

    // Broken first spine item: the manifest entry exists but the XHTML file
    // is absent from the archive, so opening must fall back to navigation.
    let mut broken = unpack(&base)?;
    let opf = String::from_utf8(broken["book.opf"].clone())?;
    let opf = opf.replace(
        "<manifest>",
        "<manifest><item id=\"missing\" href=\"missing.xhtml\" media-type=\"application/xhtml+xml\"/>",
    );
    let opf = opf.replace("<spine>", "<spine><itemref idref=\"missing\"/>");
    broken.insert("book.opf".into(), opf.into_bytes());
    assert!(!broken.contains_key("missing.xhtml"));
    fs::write(dir.join("broken-spine.epub"), pack(&broken)?)?;
    Ok(())
}

/// Deterministic PNG (8-bit RGB, no interlace), zlib level 0 so the archive
/// stays byte-stable across platforms and flate2/zlib versions.
fn cover_png(width: u32, height: u32) -> anyhow::Result<Vec<u8>> {
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in data {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        crc ^ 0xFFFF_FFFF
    }
    fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(data.len() + 12);
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc_input = kind.to_vec();
        crc_input.extend_from_slice(data);
        out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
        out
    }
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
    let mut raw = Vec::with_capacity((width as usize * 3 + 1) * height as usize);
    for y in 0..height {
        raw.push(0); // filter: none
        for x in 0..width {
            raw.extend_from_slice(&[
                83,
                (106 + y / 16).min(255) as u8,
                (73 + x / 16).min(255) as u8,
            ]);
        }
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::none());
    encoder.write_all(&raw)?;
    let idat = encoder.finish()?;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(b"IHDR", &ihdr));
    png.extend(chunk(b"IDAT", &idat));
    png.extend(chunk(b"IEND", &[]));
    Ok(png)
}
