// Dev-only: 2x2 montage of PNGs for motion comparison.
import { chromium } from 'playwright';
import { readFile } from 'node:fs/promises';
const [out, ...files] = process.argv.slice(2);
const imgs = await Promise.all(files.map(async (f) => `data:image/png;base64,${(await readFile(f)).toString('base64')}`));
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 760 } });
await page.setContent(`<body style="margin:0;background:#111;display:grid;grid-template-columns:1fr 1fr;gap:4px">${imgs.map((s, i) => `<div style="position:relative"><img src="${s}" style="width:100%;display:block"><span style="position:absolute;left:6px;top:4px;color:#fff;font:12px monospace;background:#0008;padding:1px 4px">f${i}</span></div>`).join('')}</body>`);
await page.screenshot({ path: out });
await browser.close();
console.log('wrote', out);
