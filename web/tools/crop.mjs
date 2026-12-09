// Dev-only: crop & upscale a region of a PNG for close inspection.
import { chromium } from 'playwright';
import { readFile } from 'node:fs/promises';
const [src, out, x, y, w, h, scale = '3'] = process.argv.slice(2);
const b64 = (await readFile(src)).toString('base64');
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: Math.round(w * scale), height: Math.round(h * scale) }, deviceScaleFactor: 1 });
await page.setContent(`<body style="margin:0;overflow:hidden;background:#000"><img src="data:image/png;base64,${b64}" style="position:absolute;left:${-x * scale}px;top:${-y * scale}px;transform-origin:0 0;transform:scale(${scale});image-rendering:auto"></body>`);
await page.screenshot({ path: out });
await browser.close();
console.log('wrote', out);
