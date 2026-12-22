import http from 'node:http';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import JSZip from 'jszip';
import { deflateSync } from 'node:zlib';

// Orientation probe: the top half is white, the bottom half black. The radio stage must draw
// it upright (a flipped texture is the classic WebGL ImageBitmap mistake).
function buildOrientationProbePng(width = 320, height = 180) {
  const crcTable = new Uint32Array(256).map((_, n) => {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });
  const crc32 = (buf) => {
    let c = 0xffffffff;
    for (const byte of buf) c = crcTable[(c ^ byte) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  };
  const chunk = (type, data) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(data.length, 0);
    head.write(type, 4, 4, 'ascii');
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), data])), 0);
    return Buffer.concat([head, data, crc]);
  };
  const stride = width * 4 + 1;
  const raw = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const row = y * stride;
    raw[row] = 0;
    const v = y < height / 2 ? 255 : 0;
    for (let x = 0; x < width; x++) {
      const i = row + 1 + x * 4;
      raw[i] = v;
      raw[i + 1] = v;
      raw[i + 2] = v;
      raw[i + 3] = 255;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const orientationProbePng = buildOrientationProbePng();
const lateTallProbePng = buildOrientationProbePng(320, 960);

// Minimal valid TrueType font with tall/wide metrics (unitsPerEm=1000, ascent=2800, descent=-800, advanceWidth=2200)
// covering ASCII + CJK ranges so delayed webfont arrival triggers a deterministic real layout shift in Chromium.
function buildSyntheticTallTtf() {
  const pad4 = (buf) => {
    const rem = buf.length % 4;
    return rem === 0 ? buf : Buffer.concat([buf, Buffer.alloc(4 - rem)]);
  };
  const checksum = (buf) => {
    const p = pad4(buf);
    let sum = 0;
    for (let i = 0; i < p.length; i += 4) sum = (sum + p.readUInt32BE(i)) >>> 0;
    return sum;
  };
  const u16 = (v) => { const b = Buffer.alloc(2); b.writeUInt16BE(v & 0xffff, 0); return b; };
  const s16 = (v) => { const b = Buffer.alloc(2); b.writeInt16BE(v, 0); return b; };
  const u32 = (v) => { const b = Buffer.alloc(4); b.writeUInt32BE(v >>> 0, 0); return b; };

  // 1. glyf: glyph 0 empty (.notdef), glyph 1 simple 4-point rectangle (100,0)-(2000,2000)
  const g1 = pad4(Buffer.concat([
    s16(1), s16(100), s16(0), s16(2000), s16(2000), // numberOfContours=1, bbox
    u16(3), // endPtsOfContours[0]=3
    u16(0), // instructionLength=0
    Buffer.from([0x01, 0x01, 0x01, 0x01]), // flags: all on-curve, 16-bit deltas
    s16(100), s16(1900), s16(0), s16(-1900), // x deltas: 100, 2000, 2000, 100
    s16(0), s16(0), s16(2000), s16(0), // y deltas: 0, 0, 2000, 2000
  ]));
  const glyf = g1;
  const loca = Buffer.concat([u32(0), u32(0), u32(g1.length)]);

  // 2. head (54 bytes, checkSumAdjustment patched later)
  const head = Buffer.alloc(54);
  head.writeUInt32BE(0x00010000, 0); // version
  head.writeUInt32BE(0x00010000, 4); // fontRevision
  head.writeUInt32BE(0, 8); // checkSumAdjustment
  head.writeUInt32BE(0x5f0f3cf5, 12); // magicNumber
  head.writeUInt16BE(0x000b, 16); // flags
  head.writeUInt16BE(1000, 18); // unitsPerEm
  head.writeInt16BE(0, 36); // xMin
  head.writeInt16BE(0, 38); // yMin
  head.writeInt16BE(2000, 40); // xMax
  head.writeInt16BE(2000, 42); // yMax
  head.writeUInt16BE(0, 44); // macStyle
  head.writeUInt16BE(8, 46); // lowestRecPPEM
  head.writeInt16BE(2, 48); // fontDirectionHint
  head.writeInt16BE(1, 50); // indexToLocFormat (long)
  head.writeInt16BE(0, 52); // glyphDataFormat

  // 3. hhea (36 bytes)
  const hhea = Buffer.alloc(36);
  hhea.writeUInt32BE(0x00010000, 0);
  hhea.writeInt16BE(2800, 4); // ascender
  hhea.writeInt16BE(-800, 6); // descender
  hhea.writeInt16BE(0, 8); // lineGap
  hhea.writeUInt16BE(2200, 10); // advanceWidthMax
  hhea.writeInt16BE(0, 12); // minLeftSideBearing
  hhea.writeInt16BE(0, 14); // minRightSideBearing
  hhea.writeInt16BE(2000, 16); // xMaxExtent
  hhea.writeInt16BE(1, 18); // caretSlopeRise
  hhea.writeUInt16BE(2, 34); // numberOfHMetrics

  // 4. hmtx (2 glyphs * 4 bytes)
  const hmtx = Buffer.concat([u16(600), s16(0), u16(2200), s16(100)]);

  // 5. maxp (32 bytes)
  const maxp = Buffer.alloc(32);
  maxp.writeUInt32BE(0x00010000, 0);
  maxp.writeUInt16BE(2, 4); // numGlyphs
  maxp.writeUInt16BE(4, 6); // maxPoints
  maxp.writeUInt16BE(1, 8); // maxContours
  maxp.writeUInt16BE(2, 14); // maxZones

  // 6. OS/2 (version 4, 96 bytes)
  const os2 = Buffer.alloc(96);
  os2.writeUInt16BE(4, 0); // version
  os2.writeInt16BE(2200, 2); // xAvgCharWidth
  os2.writeUInt16BE(400, 4); // usWeightClass
  os2.writeUInt16BE(5, 6); // usWidthClass
  os2.writeInt16BE(650, 10);
  os2.writeInt16BE(600, 12);
  os2.writeInt16BE(0, 14);
  os2.writeInt16BE(75, 16);
  os2.writeInt16BE(650, 18);
  os2.writeInt16BE(600, 20);
  os2.writeInt16BE(0, 22);
  os2.writeInt16BE(350, 24);
  os2.writeInt16BE(50, 26);
  os2.writeInt16BE(300, 28);
  os2.write('GLOW', 58, 4, 'ascii');
  os2.writeUInt16BE(0x0040, 62); // fsSelection REGULAR
  os2.writeUInt16BE(0x0020, 64); // usFirstCharIndex
  os2.writeUInt16BE(0xffef, 66); // usLastCharIndex
  os2.writeInt16BE(2800, 68); // sTypoAscender
  os2.writeInt16BE(-800, 70); // sTypoDescender
  os2.writeInt16BE(0, 72); // sTypoLineGap
  os2.writeUInt16BE(2800, 74); // usWinAscent
  os2.writeUInt16BE(800, 76); // usWinDescent
  os2.writeUInt32BE(1, 78); // ulCodePageRange1
  os2.writeInt16BE(1400, 86); // sxHeight
  os2.writeInt16BE(2000, 88); // sCapHeight
  os2.writeUInt16BE(0, 90); // usDefaultChar
  os2.writeUInt16BE(0x0020, 92); // usBreakChar
  os2.writeUInt16BE(0, 94); // usMaxContext

  // 7. cmap: format 4 (Windows BMP, ASCII 0x0020..0x007E -> glyph 1) + format 13 (Windows Full, ASCII + CJK -> glyph 1)
  const fmt4GlyphIds = Buffer.alloc((0x007e - 0x0020 + 1) * 2);
  for (let i = 0; i < fmt4GlyphIds.length; i += 2) fmt4GlyphIds.writeUInt16BE(1, i);
  const f4Len = 14 + 4 + 2 + 4 + 4 + 4 + fmt4GlyphIds.length;
  const f4 = Buffer.concat([
    u16(4), u16(f4Len), u16(0),
    u16(4), u16(4), u16(1), u16(0),
    u16(0x007e), u16(0xffff),
    u16(0),
    u16(0x0020), u16(0xffff),
    s16(0), s16(1),
    u16(4), u16(0),
    fmt4GlyphIds,
  ]);
  const f13Groups = [
    [0x0020, 0x007e, 1],
    [0x3000, 0x303f, 1],
    [0x4e00, 0x9fff, 1],
    [0xff00, 0xffef, 1],
  ];
  const f13 = Buffer.concat([
    u16(13), u16(0), u32(16 + f13Groups.length * 12), u32(0), u32(f13Groups.length),
    ...f13Groups.flatMap(([s, e, g]) => [u32(s), u32(e), u32(g)]),
  ]);
  const cmapHeaderLen = 4 + 2 * 8;
  const cmap = Buffer.concat([
    u16(0), u16(2),
    u16(3), u16(1), u32(cmapHeaderLen),
    u16(3), u16(10), u32(cmapHeaderLen + f4.length),
    f4, f13,
  ]);

  // 8. name (minimal UTF-16BE Windows English records)
  const utf16be = (str) => {
    const b = Buffer.alloc(str.length * 2);
    for (let i = 0; i < str.length; i++) b.writeUInt16BE(str.charCodeAt(i), i * 2);
    return b;
  };
  const nameEntries = [
    [1, 'GlowLateFont'],
    [2, 'Regular'],
    [4, 'GlowLateFont Regular'],
    [6, 'GlowLateFont-Regular'],
  ];
  let strOff = 0;
  const strBufs = [];
  const recBufs = [];
  for (const [id, text] of nameEntries) {
    const sb = utf16be(text);
    recBufs.push(Buffer.concat([u16(3), u16(1), u16(0x0409), u16(id), u16(sb.length), u16(strOff)]));
    strBufs.push(sb);
    strOff += sb.length;
  }
  const name = Buffer.concat([u16(0), u16(nameEntries.length), u16(6 + nameEntries.length * 12), ...recBufs, ...strBufs]);

  // 9. post (format 3.0, 32 bytes)
  const post = Buffer.alloc(32);
  post.writeUInt32BE(0x00030000, 0);

  const tables = [
    ['OS/2', os2],
    ['cmap', cmap],
    ['glyf', glyf],
    ['head', head],
    ['hhea', hhea],
    ['hmtx', hmtx],
    ['loca', loca],
    ['maxp', maxp],
    ['name', name],
    ['post', post],
  ].sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));

  const numTables = tables.length;
  const entrySel = Math.floor(Math.log2(numTables));
  const sr = (1 << entrySel) * 16;
  const rs = numTables * 16 - sr;
  const dirHeader = Buffer.concat([u32(0x00010000), u16(numTables), u16(sr), u16(entrySel), u16(rs)]);
  let offset = 12 + numTables * 16;
  const dirEntries = [];
  const tableBodies = [];
  let headOffset = 0;
  for (const [tag, raw] of tables) {
    const padded = pad4(raw);
    if (tag === 'head') headOffset = offset;
    dirEntries.push(Buffer.concat([Buffer.from(tag, 'ascii'), u32(checksum(raw)), u32(offset), u32(raw.length)]));
    tableBodies.push(padded);
    offset += padded.length;
  }
  const fontBuf = Buffer.concat([dirHeader, ...dirEntries, ...tableBodies]);
  const wholeCheck = (0xb1b0afba - checksum(fontBuf)) >>> 0;
  fontBuf.writeUInt32BE(wholeCheck, headOffset + 8);
  return fontBuf;
}

const syntheticLateFontTtf = buildSyntheticTallTtf();

const routes = {
  '/index.html': ['dist/index.html', 'text/html; charset=utf-8'],
  '/reader.js': ['dist/reader.js', 'text/javascript; charset=utf-8'],
  '/reader.css': ['dist/reader.css', 'text/css; charset=utf-8'],
  '/radio.html': ['dist/radio.html', 'text/html; charset=utf-8'],
  '/radio.js': ['dist/radio.js', 'text/javascript; charset=utf-8'],
  '/radio.css': ['dist/radio.css', 'text/css; charset=utf-8'],
  '/book.epub': ['../target/fixtures/book.epub', 'application/epub+zip'],
};

const publicBook = process.env.GLOW_TEST_BOOK
  ? path.resolve(process.env.GLOW_TEST_BOOK)
  : fileURLToPath(new URL('../target/fixtures/legacy-spine.epub', import.meta.url));
const brokenSpineBook = process.env.GLOW_TEST_BROKEN_SPINE
  ? path.resolve(process.env.GLOW_TEST_BROKEN_SPINE)
  : fileURLToPath(new URL('../target/fixtures/broken-spine.epub', import.meta.url));

const frontmatterBook = await (async () => {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  zip.file(
    'OEBPS/content.opf',
    '<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">frontmatter-test</dc:identifier><dc:title>前置页测试</dc:title><dc:language>zh-CN</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/><item id="title" href="text/title.xhtml" media-type="application/xhtml+xml"/><item id="ch1" href="text/chapter1.xhtml" media-type="application/xhtml+xml"/><item id="ch2" href="text/chapter2.xhtml" media-type="application/xhtml+xml"/></manifest><spine toc="ncx"><itemref idref="title"/><itemref idref="ch1"/><itemref idref="ch2"/></spine></package>',
  );
  zip.file(
    'OEBPS/nav.xhtml',
    '<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>目录</title></head><body><nav epub:type="toc" xmlns:epub="http://www.idpf.org/2007/ops"><ol><li><a href="text/title.xhtml">版权信息</a></li><li><a href="text/chapter1.xhtml">第一章 开始</a></li><li><a href="text/chapter2.xhtml">第二章 后来</a></li></ol></nav></body></html>',
  );
  zip.file(
    'OEBPS/toc.ncx',
    '<?xml version="1.0" encoding="UTF-8"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head/><docTitle><text>前置页测试</text></docTitle><navMap><navPoint id="n1" playOrder="1"><navLabel><text>版权信息</text></navLabel><content src="text/title.xhtml"/></navPoint><navPoint id="n2" playOrder="2"><navLabel><text>第一章 开始</text></navLabel><content src="text/chapter1.xhtml"/></navPoint><navPoint id="n3" playOrder="3"><navLabel><text>第二章 后来</text></navLabel><content src="text/chapter2.xhtml"/></navPoint></navMap></ncx>',
  );
  zip.file(
    'OEBPS/text/title.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>版权信息</title></head><body><h1>版权信息</h1><p>前置页不应作为第一阅读页。</p></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter1.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>第一章</title></head><body><h1>第一章 开始</h1><p>正文从这里开始。窗外的光落在书页上。</p></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter2.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>第二章</title></head><body><h1>第二章 后来</h1><p>故事继续向前。</p></body></html>',
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
})();

const animationBook = await (async () => {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  zip.file(
    'OEBPS/content.opf',
    '<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">animation-test</dc:identifier><dc:title>动画测试</dc:title><dc:language>zh-CN</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="ch1" href="text/chapter1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch1"/></spine></package>',
  );
  zip.file(
    'OEBPS/nav.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目录</title></head><body><nav epub:type="toc"><ol><li><a href="text/chapter1.xhtml">第一章 动画</a></li></ol></nav></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter1.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml"><head><title>第一章</title><style>@keyframes glow-pulse{from{opacity:1}to{opacity:.6}}p{animation:glow-pulse 2s infinite}</style></head><body><h1>第一章 动画</h1><p>这一页带有书内动画，用来检查减少动态设置。</p></body></html>',
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
})();

// Book-style + chapter-remaining-time fixture. Chapter 1 covers every paragraph shape the book
// body style must keep flush (heading, opening paragraph, centred paragraphs, block quote, list);
// chapter 2 carries a deterministic CJK volume for the remaining-time estimate.
const styleSampleBook = await (async () => {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  zip.file(
    'OEBPS/content.opf',
    '<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">glow-style-sample</dc:identifier><dc:title>体例样本</dc:title><dc:language>zh-CN</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="ch1" href="text/chapter1.xhtml" media-type="application/xhtml+xml"/><item id="ch2" href="text/chapter2.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch1"/><itemref idref="ch2"/></spine></package>',
  );
  zip.file(
    'OEBPS/nav.xhtml',
    '<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目录</title></head><body><nav epub:type="toc"><ol><li><a href="text/chapter1.xhtml">第一章 体例样本</a></li><li><a href="text/chapter2.xhtml">第二章 长夜</a></li></ol></nav></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter1.xhtml',
    '<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>第一章 体例样本</title><style>p.centered{text-align:center}</style></head><body><h1 id="h-title">第一章 体例样本</h1><p id="p-first">首段不缩进：窗外的细雨落在青石阶上。</p><p id="p-second">第二段应当缩进两个字，并且两端对齐。</p><p id="p-inline-center" style="text-align:center">行内居中段落不缩进。</p><p id="p-class-center" class="centered">样式表居中段落不缩进。</p><blockquote id="bq"><p id="p-quote">块引用里的段落不缩进。</p></blockquote><ul id="list"><li id="li-item"><p id="p-li">列表项里的段落不缩进。</p></li></ul><p id="p-last">末段保持缩进与两端对齐。</p></body></html>',
  );
  const longPara = '窗外的细雨落在青石阶上，台灯照着慢慢展开的书页，微光让人安心。';
  const longParas = Array.from({ length: 30 }, (_, i) => `<p id="lp${i}">${longPara}</p>`).join('');
  zip.file(
    'OEBPS/text/chapter2.xhtml',
    `<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>第二章 长夜</title></head><body><h1 id="h-long">第二章 长夜</h1>${longParas}</body></html>`,
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
})();

const brokenChapterZip = await JSZip.loadAsync(frontmatterBook);
brokenChapterZip.remove('OEBPS/text/chapter1.xhtml');
const brokenChapterBook = await brokenChapterZip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE' });

// Regression fixture for the Chromium XML parser change: a DOCTYPE whose root name runs
// straight into the internal subset (`<!DOCTYPE html[...]>`) is well-formed XML, but Chromium's
// Rust parser rejects it and epub.js would render the chapter as a parse-error page.
const doctypeSubsetBook = await (async () => {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  zip.file(
    'OEBPS/content.opf',
    '<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">doctype-subset-test</dc:identifier><dc:title>DOCTYPE 子集测试</dc:title><dc:language>zh-CN</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="ch1" href="text/chapter1.xhtml" media-type="application/xhtml+xml"/><item id="ch2" href="text/chapter2.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch1"/><itemref idref="ch2"/></spine></package>',
  );
  zip.file(
    'OEBPS/nav.xhtml',
    '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目录</title></head><body><nav epub:type="toc"><ol><li><a href="text/chapter1.xhtml">第一章 雨夜</a></li><li><a href="text/chapter2.xhtml">第二章 清晨</a></li></ol></nav></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter1.xhtml',
    '<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE html[<!ENTITY glow "微光">]>\n<html xmlns="http://www.w3.org/1999/xhtml"><head><title>第一章</title></head><body><h1>第一章 雨夜</h1><p>雨落在&glow;的窗上，屋里只剩翻页的声音。</p></body></html>',
  );
  zip.file(
    'OEBPS/text/chapter2.xhtml',
    '<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE html>\n<html xmlns="http://www.w3.org/1999/xhtml"><head><title>第二章</title></head><body><h1>第二章 清晨</h1><p>天亮得很慢，光先落在杯沿上。</p></body></html>',
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
})();

async function buildTextEpubFromMarkdown(rawText, title, id, extraChapter2Img = false) {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  const chapters = [];
  let cur = null;
  for (const rawLine of rawText.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) continue;
    if (line.startsWith('# ')) {
      if (cur) chapters.push(cur);
      cur = { title: line.slice(2).trim(), paras: [] };
    } else {
      if (!cur) cur = { title, paras: [] };
      cur.paras.push(line);
    }
  }
  if (cur) chapters.push(cur);
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const manifestItems = [
    '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>',
  ];
  if (extraChapter2Img) {
    zip.file('probe.png', orientationProbePng);
    manifestItems.push('<item id="img0" href="probe.png" media-type="image/png"/>');
  }
  const spineItems = [];
  const navItems = [];
  chapters.forEach((ch, idx) => {
    const href = `c${idx}.xhtml`;
    manifestItems.push(`<item id="c${idx}" href="${href}" media-type="application/xhtml+xml"/>`);
    spineItems.push(`<itemref idref="c${idx}"/>`);
    navItems.push(`<li><a href="${href}">${esc(ch.title)}</a></li>`);
    const bodyParas = ch.paras
      .map((p, pi) => `<p id="p${pi}">${esc(p)}</p>`)
      .join('');
    const imgHtml = extraChapter2Img && idx === 1 ? '<p id="pimg"><img src="probe.png" alt="probe" width="320" height="180"/></p>' : '';
    zip.file(
      href,
      `<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>${esc(ch.title)}</title></head><body><h1>${esc(ch.title)}</h1>${imgHtml}${bodyParas}</body></html>`,
    );
  });
  zip.file(
    'nav.xhtml',
    `<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目录</title></head><body><nav epub:type="toc"><ol>${navItems.join('')}</ol></nav></body></html>`,
  );
  zip.file(
    'book.opf',
    `<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">${esc(id)}</dc:identifier><dc:title>${esc(title)}</dc:title><dc:language>zh-CN</dc:language></metadata><manifest>${manifestItems.join('')}</manifest><spine>${spineItems.join('')}</spine></package>`,
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
}

const sampleShortText = await readFile(fileURLToPath(new URL('../assets/sample.txt', import.meta.url)), 'utf8');
const sampleShortBook = await buildTextEpubFromMarkdown(sampleShortText, '在林间，慢慢来', 'glow-sample-short');

const longChapterSource = [
  '# 第一章　窗边的长夜',
  ...Array.from({ length: 18 }, (_, i) => `第一章第${i + 1}段：窗外的细雨落在青石阶上，台灯照着慢慢展开的书页，微光让人想起孤独也可以被温柔安放。`),
  '# 第二章　山谷里的回声',
  ...Array.from({ length: 22 }, (_, i) => `第二章第${i + 1}段：沿着松林小路往前走，风吹过枝叶发出沙沙轻响，中段锚点句S2P${i}清晰地记录着此刻的步调与呼吸。`),
  '# 第三章　抵达海边的清晨',
  ...Array.from({ length: 20 }, (_, i) =>
    i === 19
      ? '第三章终章末行：天光彻底亮起，海面归于平静，这一卷漫长的旅途终于在此刻轻轻合上书页。'
      : `第三章第${i + 1}段：潮水沿着岸线缓缓退去，远处的灯塔还在闪烁，晨雾里浮现出清晰而安静的轮廓，留待读者慢慢走完最后几页。`,
  ),
].join('\n');
const sampleLongBook = await buildTextEpubFromMarkdown(longChapterSource, '漫长山海录', 'glow-sample-long', true);

const rawPort = process.env.GLOW_E2E_PORT?.trim();
const port = rawPort ? Number(rawPort) : 4178;
if (!Number.isInteger(port) || port <= 0 || port > 65535) {
  throw new Error(`Invalid GLOW_E2E_PORT: ${process.env.GLOW_E2E_PORT}`);
}

async function buildLateAssetLongBook() {
  const zip = new JSZip();
  zip.file('mimetype', 'application/epub+zip', { compression: 'STORE' });
  zip.file(
    'META-INF/container.xml',
    '<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>',
  );
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  const chapters = [
    {
      title: '第一章　窗边的长夜',
      paras: Array.from({ length: 18 }, (_, i) => `第一章第${i + 1}段：窗外的细雨落在青石阶上，台灯照着慢慢展开的书页，微光让人想起孤独也可以被温柔安放。`),
    },
    {
      title: '第二章　迟到资源与锚点',
      paras: Array.from({ length: 22 }, (_, i) => `第二章第${i + 1}段：沿着松林小路往前走，风吹过枝叶发出沙沙轻响，中段锚点句S2P${i}清晰地记录着此刻的步调与呼吸。`),
    },
    {
      title: '第三章　抵达海边的清晨',
      paras: Array.from({ length: 20 }, (_, i) =>
        i === 19
          ? '第三章终章末行：天光彻底亮起，海面归于平静，这一卷漫长的旅途终于在此刻轻轻合上书页。'
          : `第三章第${i + 1}段：潮水沿着岸线缓缓退去，远处的灯塔还在闪烁，晨雾里浮现出清晰而安静的轮廓，留待读者慢慢走完最后几页。`,
      ),
    },
  ];
  const manifestItems = [
    '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>',
  ];
  const spineItems = [];
  const navItems = [];
  chapters.forEach((ch, idx) => {
    const href = `c${idx}.xhtml`;
    manifestItems.push(`<item id="c${idx}" href="${href}" media-type="application/xhtml+xml"/>`);
    spineItems.push(`<itemref idref="c${idx}"/>`);
    navItems.push(`<li><a href="${href}">${esc(ch.title)}</a></li>`);
    const bodyParas = ch.paras.map((p, pi) => `<p id="p${pi}">${esc(p)}</p>`).join('');
    // Chapter 2 includes an unsized late-loading upstream image hydrated after initial settle so iframe.onload does not block
    const lateImgHtml =
      idx === 1
        ? `<p id="pimg"><img id="late-img" data-late-src="http://127.0.0.1:${port}/late-tall.png" alt="late-probe"/></p>`
        : '';
    zip.file(
      href,
      `<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>${esc(ch.title)}</title></head><body><h1>${esc(ch.title)}</h1>${lateImgHtml}${bodyParas}</body></html>`,
    );
  });
  zip.file(
    'nav.xhtml',
    `<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>目录</title></head><body><nav epub:type="toc"><ol>${navItems.join('')}</ol></nav></body></html>`,
  );
  zip.file(
    'book.opf',
    `<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="bookid">glow-sample-long-late</dc:identifier><dc:title>迟到资源长章样本</dc:title><dc:language>zh-CN</dc:language></metadata><manifest>${manifestItems.join('')}</manifest><spine>${spineItems.join('')}</spine></package>`,
  );
  return zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', mimeType: 'application/epub+zip' });
}

const sampleLongLateBook = await buildLateAssetLongBook();

const assetsDir = fileURLToPath(new URL('../assets', import.meta.url));
const fontsDir = fileURLToPath(new URL('./dist/fonts', import.meta.url));

class H264BitWriter {
  constructor() {
    this.bits = [];
  }
  writeBit(b) {
    this.bits.push(b ? 1 : 0);
  }
  writeBits(val, n) {
    for (let i = n - 1; i >= 0; i--) this.writeBit((val >>> i) & 1);
  }
  writeUE(val) {
    const code = val + 1;
    const len = 32 - Math.clz32(code);
    for (let i = 0; i < len - 1; i++) this.writeBit(0);
    this.writeBits(code, len);
  }
  writeSE(val) {
    this.writeUE(val <= 0 ? -2 * val : 2 * val - 1);
  }
  alignByte() {
    while (this.bits.length % 8 !== 0) this.writeBit(0);
  }
  finishRBSP() {
    this.writeBit(1);
    this.alignByte();
    const out = Buffer.alloc(this.bits.length / 8);
    for (let i = 0; i < this.bits.length; i++) {
      if (this.bits[i]) out[i >> 3] |= 1 << (7 - (i & 7));
    }
    return out;
  }
}

function mp4Box(type, ...parts) {
  const body = Buffer.concat(parts);
  const hdr = Buffer.alloc(8);
  hdr.writeUInt32BE(8 + body.length, 0);
  hdr.write(type, 4, 4, 'ascii');
  return Buffer.concat([hdr, body]);
}

function mp4FullBox(type, version, flags, ...parts) {
  const vf = Buffer.alloc(4);
  vf.writeUInt32BE(((version & 0xff) << 24) | (flags & 0xffffff), 0);
  return mp4Box(type, vf, ...parts);
}

function u16be(v) {
  const b = Buffer.alloc(2);
  b.writeUInt16BE(v & 0xffff, 0);
  return b;
}

function u32be(v) {
  const b = Buffer.alloc(4);
  b.writeUInt32BE(v >>> 0, 0);
  return b;
}

function buildSyntheticH264Mp4() {
  const sps = new H264BitWriter();
  sps.writeBits(0x67, 8);
  sps.writeBits(66, 8);
  sps.writeBits(0xc0, 8);
  sps.writeBits(10, 8);
  sps.writeUE(0);
  sps.writeUE(0);
  sps.writeUE(0);
  sps.writeUE(0);
  sps.writeUE(0);
  sps.writeBit(0);
  sps.writeUE(0);
  sps.writeUE(0);
  sps.writeBit(1);
  sps.writeBit(0);
  sps.writeBit(0);
  sps.writeBit(0);
  const spsBytes = sps.finishRBSP();

  const pps = new H264BitWriter();
  pps.writeBits(0x68, 8);
  pps.writeUE(0);
  pps.writeUE(0);
  pps.writeBit(0);
  pps.writeBit(0);
  pps.writeUE(0);
  pps.writeUE(0);
  pps.writeUE(0);
  pps.writeBit(0);
  pps.writeBits(0, 2);
  pps.writeSE(0);
  pps.writeSE(0);
  pps.writeSE(0);
  pps.writeBit(0);
  pps.writeBit(0);
  pps.writeBit(0);
  const ppsBytes = pps.finishRBSP();

  const makeIdrSample = (yBias, cbVal, crVal) => {
    const sl = new H264BitWriter();
    sl.writeBits(0x65, 8);
    sl.writeUE(0);
    sl.writeUE(7);
    sl.writeUE(0);
    sl.writeBits(0, 4);
    sl.writeUE(0);
    sl.writeBits(0, 4);
    sl.writeBit(0);
    sl.writeBit(0);
    sl.writeSE(0);
    sl.writeUE(25);
    sl.alignByte();
    for (let y = 0; y < 16; y++) {
      for (let x = 0; x < 16; x++) {
        sl.writeBits(yBias + ((x * 5 + y * 3) & 0x3f), 8);
      }
    }
    for (let i = 0; i < 64; i++) sl.writeBits(cbVal + (i & 7), 8);
    for (let i = 0; i < 64; i++) sl.writeBits(crVal - (i & 7), 8);
    const idrBytes = sl.finishRBSP();
    return Buffer.concat([u32be(idrBytes.length), idrBytes]);
  };

  const sample1 = makeIdrSample(96, 92, 168);
  const sample2 = makeIdrSample(118, 108, 152);
  const mdatPayload = Buffer.concat([sample1, sample2]);

  const avcc = mp4Box(
    'avcC',
    Buffer.concat([
      Buffer.from([1, spsBytes[1], spsBytes[2], spsBytes[3], 0xff, 0xe1]),
      u16be(spsBytes.length),
      spsBytes,
      Buffer.from([1]),
      u16be(ppsBytes.length),
      ppsBytes,
    ]),
  );
  const avc1 = mp4Box(
    'avc1',
    Buffer.concat([
      Buffer.alloc(6),
      u16be(1),
      Buffer.alloc(16),
      u16be(16),
      u16be(16),
      u32be(0x00480000),
      u32be(0x00480000),
      u32be(0),
      u16be(1),
      Buffer.alloc(32),
      u16be(24),
      u16be(0xffff),
      avcc,
    ]),
  );
  const stsd = mp4FullBox('stsd', 0, 0, u32be(1), avc1);
  const stts = mp4FullBox('stts', 0, 0, u32be(1), u32be(2), u32be(500));
  const stsc = mp4FullBox('stsc', 0, 0, u32be(1), u32be(1), u32be(2), u32be(1));
  const stsz = mp4FullBox('stsz', 0, 0, u32be(0), u32be(2), u32be(sample1.length), u32be(sample2.length));
  const stco = mp4FullBox('stco', 0, 0, u32be(1), u32be(0));
  const stbl = mp4Box('stbl', stsd, stts, stsc, stsz, stco);
  const vmhd = mp4FullBox('vmhd', 0, 1, Buffer.alloc(8));
  const url = mp4FullBox('url ', 0, 1);
  const dref = mp4FullBox('dref', 0, 0, u32be(1), url);
  const dinf = mp4Box('dinf', dref);
  const minf = mp4Box('minf', vmhd, dinf, stbl);
  const mdhd = mp4FullBox('mdhd', 0, 0, u32be(0), u32be(0), u32be(1000), u32be(1000), u16be(0x55c4), u16be(0));
  const hdlr = mp4FullBox('hdlr', 0, 0, u32be(0), Buffer.from('vide'), Buffer.alloc(12), Buffer.from('VideoHandler\0'));
  const mdia = mp4Box('mdia', mdhd, hdlr, minf);
  const tkhd = mp4FullBox(
    'tkhd',
    0,
    3,
    u32be(0),
    u32be(0),
    u32be(1),
    u32be(0),
    u32be(1000),
    Buffer.alloc(8),
    u16be(0),
    u16be(0),
    u16be(0),
    u16be(0),
    u32be(0x00010000),
    u32be(0),
    u32be(0),
    u32be(0),
    u32be(0x00010000),
    u32be(0),
    u32be(0),
    u32be(0),
    u32be(0x40000000),
    u32be(16 << 16),
    u32be(16 << 16),
  );
  const trak = mp4Box('trak', tkhd, mdia);
  const mvhd = mp4FullBox(
    'mvhd',
    0,
    0,
    u32be(0),
    u32be(0),
    u32be(1000),
    u32be(1000),
    u32be(0x00010000),
    u16be(0x0100),
    Buffer.alloc(10),
    u32be(0x00010000),
    u32be(0),
    u32be(0),
    u32be(0),
    u32be(0x00010000),
    u32be(0),
    u32be(0),
    u32be(0),
    u32be(0x40000000),
    Buffer.alloc(24),
    u32be(2),
  );
  const ftyp = mp4Box('ftyp', Buffer.from('isom'), u32be(512), Buffer.from('isomiso2avc1mp41'));
  const moov = mp4Box('moov', mvhd, trak);
  const prefix = Buffer.concat([ftyp, moov]);
  const mdatOffset = prefix.length + 8;
  const stcoIdx = prefix.indexOf(Buffer.from('stco'));
  prefix.writeUInt32BE(mdatOffset, stcoIdx + 12);
  const mdat = mp4Box('mdat', mdatPayload);
  return Buffer.concat([prefix, mdat]);
}

const syntheticMp4Bytes = buildSyntheticH264Mp4();

function parseByteRange(rangeHeader, total) {
  if (!rangeHeader || !rangeHeader.startsWith('bytes=')) return null;
  const spec = rangeHeader.slice('bytes='.length).split(',')[0].trim();
  const dash = spec.indexOf('-');
  if (dash < 0) return { invalid: true };
  const startStr = spec.slice(0, dash).trim();
  const endStr = spec.slice(dash + 1).trim();
  if (startStr === '' && endStr === '') return { invalid: true };
  let start = 0;
  let end = total - 1;
  if (startStr === '') {
    const suffix = Number(endStr);
    if (!Number.isInteger(suffix) || suffix <= 0) return { invalid: true };
    start = Math.max(0, total - suffix);
  } else {
    start = Number(startStr);
    if (!Number.isInteger(start) || start < 0) return { invalid: true };
    if (endStr !== '') {
      end = Number(endStr);
      if (!Number.isInteger(end) || end < 0) return { invalid: true };
    }
  }
  if (start >= total || start > end) return { invalid: true };
  return { invalid: false, start, end: Math.min(end, total - 1) };
}

function mimeForExt(filePath) {
  const ext = path.extname(filePath).toLowerCase();
  switch (ext) {
    case '.png':
      return 'image/png';
    case '.jpg':
    case '.jpeg':
      return 'image/jpeg';
    case '.webp':
      return 'image/webp';
    case '.svg':
      return 'image/svg+xml';
    case '.mp4':
      return 'video/mp4';
    case '.json':
      return 'application/json; charset=utf-8';
    case '.ttf':
      return 'font/ttf';
    default:
      return 'application/octet-stream';
  }
}

function corsHeaders(req, contentType) {
  const origin = req.headers.origin || `http://127.0.0.1:${port}`;
  return {
    'Content-Type': contentType,
    'Access-Control-Allow-Origin': origin,
    Vary: 'Origin',
    'Access-Control-Expose-Headers': 'Content-Range, Content-Length, Accept-Ranges',
    'X-Content-Type-Options': 'nosniff',
    'Cache-Control': 'no-store',
  };
}

http
  .createServer(async (req, res) => {
    const pathname = new URL(req.url, 'http://localhost').pathname;

    if (req.method === 'OPTIONS') {
      res.writeHead(204, corsHeaders(req, 'text/plain'));
      res.end();
      return;
    }

    if (pathname.startsWith('/assets/')) {
      const name = pathname.slice('/assets/'.length);
      if (!name || name.includes('/') || name.includes('\\') || name.includes('..')) {
        res.writeHead(404).end();
        return;
      }
      const target = path.join(assetsDir, name);
      try {
        const bytes = name === 'orientation-probe.png' ? orientationProbePng : await readFile(target);
        res.writeHead(200, corsHeaders(req, mimeForExt(target)));
        if (req.method === 'HEAD') {
          res.end();
        } else {
          res.end(bytes);
        }
      } catch {
        res.writeHead(404).end();
      }
      return;
    }

    if (pathname.startsWith('/fonts/')) {
      // The reading surface asks for fonts/<file>.ttf (web/src/reader.css @font-face, and
      // reader.ts resolves the same relative URL against the page base). The desktop shell serves
      // the embedded fonts from its own protocol; the test server mirrors that from the built
      // bundle so every project renders with the real fonts instead of a 404 system fallback.
      const name = pathname.slice('/fonts/'.length);
      if (!name || name.includes('/') || name.includes('\\') || name.includes('..')) {
        res.writeHead(404).end();
        return;
      }
      const target = path.join(fontsDir, name);
      try {
        const bytes = await readFile(target);
        // Test-only long cache: one browser context renders several chapter iframes and reopens the
        // book, and re-reading 27.8 MB of embedded fonts per iframe pushed the reopen path past the
        // 30 s reader-project timeout. The desktop shell serves the same bytes from memory.
        res.writeHead(200, { ...corsHeaders(req, mimeForExt(target)), 'cache-control': 'public, max-age=3600' });
        if (req.method === 'HEAD') {
          res.end();
        } else {
          res.end(bytes);
        }
      } catch {
        res.writeHead(404).end();
      }
      return;
    }

    if (pathname.startsWith('/custom-bg/')) {
      const name = pathname.slice('/custom-bg/'.length);
      if (!name || name.includes('/') || name.includes('\\') || name.includes('..')) {
        res.writeHead(404).end();
        return;
      }
      try {
        let bytes;
        let contentType;
        if (name === 'mock.mp4' || name === 'mock-alt.mp4') {
          bytes = syntheticMp4Bytes;
          contentType = 'video/mp4';
        } else if (name === 'fail-500.mp4') {
          res.writeHead(500, corsHeaders(req, 'text/plain'));
          res.end('simulated upstream error');
          return;
        } else if (name === 'bad.mp4') {
          bytes = Buffer.from('not-a-valid-mp4');
          contentType = 'video/mp4';
        } else {
          const mockTarget =
            name === 'mock.png' ? path.join(assetsDir, 'scene-lantern.png') : path.join(assetsDir, name);
          bytes = await readFile(mockTarget);
          contentType = mimeForExt(mockTarget);
        }

        const total = bytes.byteLength;
        const baseHeaders = {
          ...corsHeaders(req, contentType),
          'Accept-Ranges': 'bytes',
        };
        if (req.method === 'HEAD') {
          res.writeHead(200, { ...baseHeaders, 'Content-Length': String(total) });
          res.end();
          return;
        }
        const range = parseByteRange(req.headers.range, total);
        if (range) {
          if (range.invalid) {
            res.writeHead(416, {
              ...baseHeaders,
              'Content-Range': `bytes */${total}`,
            });
            res.end();
            return;
          }
          const slice = bytes.subarray(range.start, range.end + 1);
          res.writeHead(206, {
            ...baseHeaders,
            'Content-Range': `bytes ${range.start}-${range.end}/${total}`,
            'Content-Length': String(slice.byteLength),
          });
          res.end(slice);
          return;
        }
        res.writeHead(200, { ...baseHeaders, 'Content-Length': String(total) });
        res.end(bytes);
      } catch {
        res.writeHead(404).end();
      }
      return;
    }

    const route =
      pathname === '/external.epub' && publicBook
        ? [publicBook, 'application/epub+zip']
        : pathname === '/broken-spine.epub' && brokenSpineBook
          ? [brokenSpineBook, 'application/epub+zip']
          : routes[pathname];
    if (pathname === '/frontmatter.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(frontmatterBook);
      return;
    }
    if (pathname === '/animation.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(animationBook);
      return;
    }
    if (pathname === '/broken-chapter.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(brokenChapterBook);
      return;
    }
    if (pathname === '/doctype-subset.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(doctypeSubsetBook);
      return;
    }
    if (pathname === '/style-sample.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(styleSampleBook);
      return;
    }
    if (pathname === '/sample-short.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(sampleShortBook);
      return;
    }
    if (pathname === '/sample-long.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(sampleLongBook);
      return;
    }
    if (pathname === '/sample-long-late.epub') {
      res.writeHead(200, { 'Content-Type': 'application/epub+zip' });
      res.end(sampleLongLateBook);
      return;
    }
    if (pathname === '/late-tall.png') {
      res.writeHead(200, corsHeaders(req, 'image/png'));
      res.end(lateTallProbePng);
      return;
    }
    if (pathname === '/late-font.ttf') {
      res.writeHead(200, corsHeaders(req, 'font/ttf'));
      res.end(syntheticLateFontTtf);
      return;
    }
    if (!route) {
      res.writeHead(404).end();
      return;
    }
    try {
      const bytes = await readFile(
        route[0].startsWith('/') || /^[A-Za-z]:[\\/]/.test(route[0])
          ? route[0]
          : fileURLToPath(new URL(route[0], import.meta.url)),
      );
      if (!res.headersSent) res.writeHead(200, corsHeaders(req, route[1]));
      res.end(bytes);
    } catch (error) {
      console.error('TEST_SERVER_READ_FAILED', route[0], error.message);
      if (!res.headersSent) res.writeHead(500);
      res.end();
    }
  })
  .listen(port, '127.0.0.1');
