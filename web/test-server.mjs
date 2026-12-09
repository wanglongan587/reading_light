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

const brokenChapterZip = await JSZip.loadAsync(frontmatterBook);
brokenChapterZip.remove('OEBPS/text/chapter1.xhtml');
const brokenChapterBook = await brokenChapterZip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE' });

const rawPort = process.env.GLOW_E2E_PORT?.trim();
const port = rawPort ? Number(rawPort) : 4178;
if (!Number.isInteger(port) || port <= 0 || port > 65535) {
  throw new Error(`Invalid GLOW_E2E_PORT: ${process.env.GLOW_E2E_PORT}`);
}

const assetsDir = fileURLToPath(new URL('../assets', import.meta.url));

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

    if (pathname.startsWith('/custom-bg/')) {
      const name = pathname.slice('/custom-bg/'.length);
      if (!name || name.includes('/') || name.includes('\\') || name.includes('..')) {
        res.writeHead(404).end();
        return;
      }
      try {
        let bytes;
        let contentType;
        if (name === 'mock.mp4') {
          bytes = syntheticMp4Bytes;
          contentType = 'video/mp4';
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
