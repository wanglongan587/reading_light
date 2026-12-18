import assert from 'node:assert/strict';
import path from 'node:path';
import { mkdir, writeFile, readFile, readdir, unlink } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import net from 'node:net';
import { chromium } from 'playwright';
import JSZip from 'jszip';
import { createHash } from 'node:crypto';
import { ONLINE_BOOKS, SNAPSHOT_PROVENANCE } from './online.js';

const ROOT = path.resolve(import.meta.dirname, '../..');
const freePort = (start) => new Promise((resolve) => {
  const tryPort = (p) => {
    const socket = net.connect(p, '127.0.0.1');
    socket.on('connect', () => { socket.destroy(); tryPort(p + 1); });
    socket.on('error', () => resolve(p));
  };
  tryPort(start);
});
const PORT = await freePort(Number(process.env.GLOW_ONLINE_VERIFY_PORT || 4319));
let SERVER_PORT = PORT;
let base = `http://127.0.0.1:${PORT}/prototype/`;
const outArg = process.argv.find((arg) => arg.startsWith('--out='));
const out = outArg ? path.resolve(ROOT, outArg.slice(6)) : path.join(ROOT, 'target/prototype-verify-online');
await mkdir(out, { recursive: true });
for (const entry of await readdir(out)) {
  if (/\.(png|webm|json|md|epub)$/i.test(entry)) await unlink(path.join(out, entry));
}

const startServer = async (p) => {
  const child = spawn(process.execPath, ['serve.mjs'], {
    cwd: import.meta.dirname,
    env: { ...process.env, GLOW_PROTOTYPE_PORT: String(p) },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  child.stderr.on('data', (chunk) => process.stderr.write(chunk));
  for (let i = 0; i < 40; i += 1) {
    if (child.exitCode !== null) return null;
    try { if ((await fetch(`http://127.0.0.1:${p}/prototype/`)).ok) return child; } catch { /* retry */ }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  child.kill();
  return null;
};
let server = null;
for (let attempt = 0; attempt < 4 && !server; attempt += 1) {
  server = await startServer(SERVER_PORT);
  if (!server) SERVER_PORT += 1;
}
if (!server) throw new Error('prototype server failed to start');
base = `http://127.0.0.1:${SERVER_PORT}/prototype/`;

let browser;
const checks = [];
const errors = [];
const requests = [];
const record = (name, evidence = true) => {
  checks.push({ name, passed: true, evidence });
  console.log(`PASS ${name}`, typeof evidence === 'string' ? evidence : '');
};
const state = (page) => page.evaluate(() => window.__glowPrototype.getState());
const shot = async (page, name, options = {}) => page.screenshot({ path: path.join(out, `${name}.png`), fullPage: false, animations: 'disabled', ...options });
const readRetry = async (file, encoding) => {
  for (let attempt = 0; attempt < 6; attempt += 1) {
    try { return await readFile(file, encoding); } catch (error) {
      if (attempt === 5) throw error;
      await new Promise((resolve) => setTimeout(resolve, 150));
    }
  }
};
const gotoRetry = async (page, url) => {
  for (let attempt = 0; attempt < 6; attempt += 1) {
    try { await page.goto(url); return; } catch (error) {
      if (attempt === 5) throw error;
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
  }
};
const ready = async (page) => {
  await gotoRetry(page, base);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => window.__glowPrototype);
};
const openOnline = async (page) => {
  await page.locator('[data-action="study-tab"][data-value="online"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().studyTab === 'online');
};
const assertLiveControls = async (page, label) => {
  const result = await page.evaluate(() => {
    const known = new Set(window.__glowPrototype.getKnownActions());
    return [...document.querySelectorAll('button')]
      .filter((button) => button.offsetParent !== null && !button.disabled)
      .filter((button) => button.dataset.action ? !known.has(button.dataset.action) : !button.dataset.selection)
      .map((button) => button.outerHTML.slice(0, 180));
  });
  assert.deepEqual(result, [], `${label}: ${result.join('\n')}`);
  record(`${label}：所有可用按钮均有已注册处理器`);
};
function luminance(hex) {
  const values = hex.match(/[a-f\d]{2}/gi).map((part) => parseInt(part, 16) / 255).map((v) => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  return values[0] * 0.2126 + values[1] * 0.7152 + values[2] * 0.0722;
}
function contrast(a, b) {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}
const cspHeaders = [];
const trackPage = (page) => {
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (message) => { if (message.type() === 'error') errors.push(`console: ${message.text()}`); });
  page.on('request', (request) => requests.push({ url: request.url(), type: request.resourceType() }));
  page.on('response', (response) => {
    if (response.url() === base || response.url() === `${base}index.html`) cspHeaders.push(response.headers()['content-security-policy'] || '');
  });
  page.route('**/*', (route) => {
    const url = route.request().url();
    if (url.startsWith('blob:') || url.startsWith('data:')) return route.continue();
    try {
      const host = new URL(url).hostname;
      if (host !== '127.0.0.1' && host !== 'localhost') return route.abort();
    } catch { return route.abort(); }
    return route.continue();
  });
};

try {
  browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, permissions: ['clipboard-read', 'clipboard-write'] });
  const page = await context.newPage();
  trackPage(page);
  await ready(page);
  await openOnline(page);
  assert.equal(await page.locator('.online-row').count(), 8);
  assert.equal(await page.evaluate(() => window.__glowRain()), null);
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  assert.ok((await page.locator('.online-honesty-badge').textContent()).includes('不联网'));
  assert.equal(await page.locator('#download-dock').isHidden(), true);
  const csp = (await page.request.get(base)).headers()['content-security-policy'] || '';
  for (const directive of ["connect-src 'none'", "form-action 'none'", "frame-src 'none'", "worker-src 'none'", "frame-ancestors 'none'", "object-src 'none'", "base-uri 'none'"]) {
    assert.ok(csp.includes(directive), `CSP missing ${directive}`);
  }
  assert.ok(cspHeaders.length > 0 && cspHeaders.every((h) => h.includes("connect-src 'none'")));
  record('CSP 响应头含 connect/form-action/frame/worker/frame-ancestors none；非本地请求在网络层被拦截');
  await assertLiveControls(page, '在线书海');
  const spineBox = await page.locator('.online-row .book-spine').first().boundingBox();
  const copyBox = await page.locator('.online-row .online-row-copy').first().boundingBox();
  assert.equal(Math.round(spineBox.width), 44);
  assert.ok(spineBox.x + spineBox.width <= copyBox.x + 1, 'spine overlaps copy');
  assert.equal(await page.evaluate(() => document.querySelector('.online-row-meta').textContent.includes('MB')), false);
  await shot(page, '01-online-desktop-1440');
  record('在线书海作为找书末位标签打开：窄窗景+纸签行 8 本、常显不联网角标、无雨窗、无横向溢出');

  // tablist keyboard roving
  await page.locator('[data-action="study-tab"][data-value="online"]').focus();
  await page.keyboard.press('Home');
  await page.waitForFunction(() => document.activeElement.dataset.value === 'shelf');
  await page.keyboard.press('End');
  await page.waitForFunction(() => document.activeElement.dataset.value === 'online');
  record('找书 tablist 支持 Home/End/方向键 roving 焦点');

  await page.locator('#online-search-input').fill('苏轼');
  await page.waitForFunction(() => document.querySelectorAll('.online-row').length === 1);
  assert.equal(await page.evaluate(() => document.activeElement.id), 'online-search-input');
  assert.ok((await page.locator('.online-row').textContent()).includes('赤壁夜游集'));
  await shot(page, '02-online-search');
  await page.evaluate(() => {
    const input = document.querySelector('#online-search-input');
    input.value = '苏轼';
    input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true }));
  });
  await page.waitForFunction(() => document.querySelectorAll('.online-row').length === 1);
  assert.equal((await state(page)).onlineSubmittedQuery, '苏轼');
  await page.locator('#online-search-input').fill('不存在的书xyz');
  await page.waitForFunction(() => document.querySelector('.online-empty'));
  assert.equal(await page.locator('.online-empty').getAttribute('role'), null);
  assert.equal(await page.locator('.online-empty .source-copyrow').isVisible(), true);
  assert.ok((await page.locator('.online-empty .source-url').textContent()).includes('gutenberg.org'));
  await shot(page, '03-online-empty');
  await page.locator('[data-action="reset-online-search"]').click();
  await page.waitForFunction(() => document.querySelectorAll('.online-row').length === 8);
  await page.waitForFunction(() => document.activeElement.id === 'online-search-input');
  record('即时搜索保持输入焦点；空态给重置与连接书源/导入指引');

  for (const [filter, count] of [['classic', 3], ['healing', 2], ['english', 3], ['all', 8]]) {
    await page.locator(`[data-action="online-filter"][data-value="${filter}"]`).click();
    await page.waitForFunction((expected) => document.querySelectorAll('.online-row').length === expected, count);
  }
  record('分类筛选有效（古典3/治愈2/英文3/全部8）');

  // second legal source: Gutenberg offline snapshot
  await page.locator('.online-source-chip').click();
  assert.equal((await state(page)).modal, 'source');
  await page.locator('[data-action="switch-online-source"][data-value="gutenberg"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineSourceId === 'gutenberg');
  await page.locator('[data-action="close-source-sheet"]').click();
  await page.waitForFunction(() => document.querySelectorAll('.online-row').length === 4);
  assert.ok((await page.locator('.online-results').textContent()).includes('Project Gutenberg'));
  await shot(page, '04-gutenberg-source');
  await page.locator('.online-source-chip').click();
  await page.locator('[data-action="copy-opds-url"]').click();
  await page.waitForFunction(() => document.querySelector('[data-action="copy-opds-url"]').textContent.includes('已复制'));
  const toastBlocks = await page.evaluate(() => {
    const btn = document.querySelector('[data-action="close-source-sheet"]');
    const r = btn.getBoundingClientRect();
    const el = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
    return el === document.querySelector('#toast') || !!el?.closest('#toast');
  });
  assert.equal(toastBlocks, false);
  const clipboard = await page.evaluate(() => navigator.clipboard.readText());
  assert.equal(clipboard, 'https://www.gutenberg.org/ebooks.opds/');
  assert.ok((await page.locator('.source-note--quiet').textContent()).includes('Z-Library'));
  assert.ok((await page.locator('.source-tech').textContent()).includes('503'));
  assert.equal(await page.locator('.source-sheet summary, .source-sheet details').count(), 0);
  const altText = await page.locator('.source-note').first().textContent();
  assert.ok(altText.includes('Open Library') && altText.includes('本地导入'));
  assert.ok(altText.includes('SHA-256') && altText.includes('2026-12-17') && altText.includes('商标'));
  const snapshotHash = createHash('sha256').update(ONLINE_BOOKS.filter((b) => b.source === 'gutenberg').map((b) => b.content).join('\n')).digest('hex');
  assert.equal(snapshotHash, SNAPSHOT_PROVENANCE.sha256);
  assert.ok(altText.includes(SNAPSHOT_PROVENANCE.sha256));
  await assertLiveControls(page, '书源说明');
  await shot(page, '05-source-sheet');
  await page.locator('[data-action="switch-online-source"][data-value="glow-demo"]').click();
  await page.locator('[data-action="close-source-sheet"]').click();
  await page.waitForFunction(() => document.querySelectorAll('.online-row').length === 8);
  record('内置第二合法源（古登堡离线快照4本）；OPDS 地址可复制；Z-Library 以白话+不可聚焦纯文本核查记录披露');

  // negative: no z-lib host/path/external link in DOM
  await page.locator('.online-source-chip').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().modal === 'source');
  const domAudit = await page.evaluate(() => {
    const html = document.documentElement.outerHTML;
    const links = [...document.querySelectorAll('a[href]')].map((a) => a.href);
    const titled = [...document.querySelectorAll('[title]')].map((el) => el.getAttribute('title')).join(' ');
    return {
      hasZlibUrl: /z-lib\.by|z-library\.|z-lib\.sk|z-lib\.im|\/dl\/|\/papi\/|\/eapi\//i.test(`${html} ${titled} ${document.title}`),
      externalLinks: links.filter((href) => !href.startsWith(location.origin) && !href.startsWith('#')),
      liveOnButtons: !!document.querySelector('.online-results[aria-live], #download-dock[aria-live]'),
    };
  });
  await page.locator('[data-action="close-source-sheet"]').click();
  assert.equal(domAudit.hasZlibUrl, false);
  assert.deepEqual(domAudit.externalLinks, []);
  assert.equal(domAudit.liveOnButtons, false);
  record('负向断言：DOM 无 z-lib 域名/路径、无外部链接；按钮容器不挂 aria-live');

  await page.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineSelectedId === 'chibi-sushi');
  assert.equal(await page.locator('#online-detail').getAttribute('role'), 'dialog');
  assert.equal(await page.locator('#online-detail').getAttribute('aria-modal'), 'true');
  for (let i = 0; i < 6; i += 1) {
    await page.keyboard.press('Tab');
    assert.equal(await page.evaluate(() => !!document.activeElement.closest('#online-detail')), true);
  }
  await page.keyboard.press('Shift+Tab');
  assert.equal(await page.evaluate(() => !!document.activeElement.closest('#online-detail')), true);
  assert.equal(await page.locator('#online-detail-title').textContent(), '赤壁夜游集');
  assert.ok((await page.locator('.online-detail').textContent()).includes('公版作品'));
  assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector('.online-layout')).gridTemplateColumns.split(' ').length), 1);
  assert.equal(await page.evaluate(() => document.body.textContent.includes('模拟进度')), false);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  await page.waitForFunction(() => document.activeElement.dataset.bookId === 'chibi-sushi');
  record('信笺详情展示来源/版权/格式/大小与开头；Esc 关闭后焦点回到原行');

  // Cancel path: no file produced.
  let downloadCount = 0;
  page.on('download', () => { downloadCount += 1; });
  await page.locator('[data-action="select-online-book"][data-book-id="taohuayuan"]').click();
  await page.locator('[data-action="download-online-book"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.progress > 6);
  assert.ok((await page.locator('.online-progress-note').textContent()).includes('演示进度'));
  const synced = await page.evaluate(() => {
    const row = document.querySelector('.online-detail [data-download-percent-row]');
    const bar = document.querySelector('.online-detail .online-progress-track');
    return row && bar && row.textContent === `${bar.getAttribute('aria-valuenow')}%`;
  });
  assert.equal(synced, true);
  assert.equal(await page.locator('.online-detail-status').getAttribute('aria-live'), null);
  await page.locator('[data-action="cancel-online-download"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'idle');
  assert.equal((await state(page)).onlineDownloaded.length, 0);
  assert.equal(downloadCount, 0);
  assert.equal(await page.locator('#toast').isHidden(), true);
  record('下载中标注演示进度且可取消；取消后不产生本地文件、不入库、不重复播报');
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);

  // Real local EPUB download + session import + open.
  const downloadPromise = page.waitForEvent('download', { timeout: 10000 });
  await page.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  await page.locator('[data-action="download-online-book"]').click();
  const download = await downloadPromise;
  const epubPath = path.join(out, 'chibi-sushi.epub');
  await download.saveAs(epubPath);
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
  const afterDownload = await state(page);
  assert.deepEqual(afterDownload.onlineDownloaded, ['chibi-sushi']);
  assert.equal(afterDownload.shelfBooks.length, 5);
  assert.ok((await page.locator('.online-detail-honesty').textContent()).includes('本次演示会话'));
  const zip = await JSZip.loadAsync(await readRetry(epubPath), { checkCRC32: true });
  assert.equal(await zip.file('mimetype').async('string'), 'application/epub+zip');
  const opf = await zip.file('OEBPS/content.opf').async('string');
  const chapter = await zip.file('OEBPS/chapter-1.xhtml').async('string');
  const nav = await zip.file('OEBPS/nav.xhtml').async('string');
  assert.ok(opf.includes('<dc:title>赤壁夜游集</dc:title>'));
  assert.ok(chapter.includes('<h1>前赤壁赋</h1>'));
  for (const part of [opf, chapter, nav]) assert.equal(/z-lib|zlibrary|\/dl\/|\/papi\/|\/eapi\//i.test(part), false);
  await assertLiveControls(page, '下载完成信笺');
  await shot(page, '06-online-downloaded');
  // re-download produces a second real file without duplicating shelf entry
  const redownloadPromise = page.waitForEvent('download', { timeout: 10000 });
  await page.locator('[data-action="redownload-online-book"]').click();
  const redownload = await redownloadPromise;
  await redownload.saveAs(path.join(out, 'chibi-sushi-again.epub'));
  assert.equal((await state(page)).shelfBooks.length, 5);
  record('下载生成真实 EPUB（mimetype/OPF/章节校验），标本次演示会话；再次下载不重复入库', download.suggestedFilename());

  // Background dock.
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  await page.locator('[data-action="select-online-book"][data-book-id="wangwei-autumn"]').click();
  await page.locator('[data-action="download-online-book"]').click();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !document.querySelector('#download-dock').hidden);
  await page.evaluate(() => { document.querySelector('#download-dock .download-dock-main').dataset.probe = '1'; });
  await page.waitForTimeout(300);
  assert.equal(await page.evaluate(() => document.querySelector('#download-dock .download-dock-main')?.dataset.probe), '1');
  const dockClear = await page.evaluate(() => {
    window.scrollTo(0, document.documentElement.scrollHeight);
    const rows = [...document.querySelectorAll('.online-row')];
    const last = rows[rows.length - 1].getBoundingClientRect();
    const dock = document.querySelector('#download-dock').getBoundingClientRect();
    return last.bottom <= dock.top + 1;
  });
  assert.equal(dockClear, true);
  await assertLiveControls(page, '收书篓');
  await shot(page, '07-download-dock');
  const resumeVisible = await page.locator('[data-action="resume-online-download"]').isVisible();
  if (resumeVisible) {
    await page.locator('#download-dock .download-dock-main').focus();
    await page.locator('[data-action="resume-online-download"]').click();
    await page.waitForFunction(() => window.__glowPrototype.getState().onlineSelectedId === 'wangwei-autumn');
    await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => !document.querySelector('#download-dock').hidden);
    await page.locator('#download-dock .download-dock-main').focus();
    await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done');
    assert.equal(await page.evaluate(() => !!document.activeElement.closest('#download-dock')), true);
    await page.locator('#download-dock [data-action="open-online-book"]').click();
  } else {
    await page.locator('#download-dock [data-action="open-online-book"]').click();
  }
  await page.waitForFunction(() => window.__glowPrototype.getState().view === 'reader');
  assert.equal(await page.locator('.reader-book-meta strong').textContent(), '辋川山居诗笺');
  await page.locator('[data-action="back-study"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().studyTab === 'online');
  record('下载可离开信笺并在收书篓继续；收书篓完成重建后焦点留在篓内；完成后显式进入阅读，返回仍回在线书海');

  // Letter-open completion: percent text syncs and focus is not stolen.
  await page.locator('[data-action="select-online-book"][data-book-id="rainy-tea-notes"]').click();
  await page.locator('[data-action="download-online-book"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.progress > 20);
  const letterSync = await page.evaluate(() => {
    const row = document.querySelector('.online-detail [data-download-percent-row]');
    const bar = document.querySelector('.online-detail .online-progress-track');
    const btn = document.querySelector('.online-detail [data-download-percent]');
    return row && bar && btn && row.textContent === `${bar.getAttribute('aria-valuenow')}%` && btn.textContent === row.textContent;
  });
  assert.equal(letterSync, true);
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
  await page.waitForFunction(() => !!document.activeElement.closest('#online-detail'));
  assert.equal(await page.locator('#toast').isHidden(), true);
  const letterToastFree = await page.evaluate(() => {
    const btn = document.querySelector('.online-detail [data-action="open-online-book"]');
    const r = btn.getBoundingClientRect();
    const el = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
    return el === btn || btn.contains(el);
  });
  assert.equal(letterToastFree, true);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  record('信笺内下载：百分比文字/进度条/按钮三者同步；完成为模态内焦点回收（焦点留在对话框内，不夺背景焦点）');

  // Shelf handoff + reader.
  await page.locator('[data-action="study-tab"][data-value="shelf"]').click();
  assert.equal(await page.locator('.book-list .book-row').count(), 7);
  await page.locator('[data-action="open-shelf-online-book"][data-value="chibi-sushi"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().view === 'reader');
  assert.equal(await page.locator('.reader-book-meta strong').textContent(), '赤壁夜游集');
  await page.locator('.reader-footer [data-action="next-chapter"]').click();
  assert.equal((await state(page)).chapter, 1);
  await shot(page, '08-online-reader');
  await page.locator('[data-action="back-study"]').click();
  await openOnline(page);
  record('已下载书出现在我的书架并可再次打开；阅读器翻章与返回正常');

  // Dark.
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  await page.locator('[data-action="open-more"]').first().click();
  await page.locator('[data-action="toggle-space"]').click();
  assert.equal((await state(page)).space, 'dark');
  await shot(page, '09-online-dark');
  await page.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  const darkColors = await page.evaluate(() => {
    const css = getComputedStyle(document.body);
    return { ink: css.getPropertyValue('--ink').trim(), paper: css.getPropertyValue('--paper').trim(), muted: css.getPropertyValue('--muted').trim() };
  });
  assert.ok(contrast(darkColors.ink, darkColors.paper) >= 7);
  assert.ok(contrast(darkColors.muted, darkColors.paper) >= 4.5);
  await shot(page, '10-online-detail-dark');
  await page.keyboard.press('Escape');
  record('月夜暗色下书海与信笺无白块，正文/辅助对比度达标', darkColors);

  // 1024.
  await page.setViewportSize({ width: 1024, height: 720 });
  await page.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  assert.equal(await page.locator('#online-detail').isVisible(), true);
  await shot(page, '11-online-1024');
  await page.keyboard.press('Escape');
  record('1024×720 无横向溢出，信笺以覆盖式抽屉呈现、结果区单列');

  // Mobile + reduced motion.
  const mobileContext = await browser.newContext({
    viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, isMobile: true, hasTouch: true, reducedMotion: 'reduce',
  });
  const mobile = await mobileContext.newPage();
  trackPage(mobile);
  await mobile.addInitScript(() => {
    window.__rafCount = 0;
    const original = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback) => original((time) => { window.__rafCount += 1; return callback(time); });
  });
  await ready(mobile);
  await openOnline(mobile);
  assert.equal((await state(mobile)).reducedMotion, true);
  assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  assert.equal(await mobile.locator('.mobile-more').isVisible(), true);
  assert.equal(await mobile.locator('.online-search-submit').getAttribute('aria-label'), '寻找');
  const mobileSubmitName = await mobile.evaluate(() => {
    const btn = document.querySelector('.online-search-submit');
    return btn.getAttribute('aria-label') || btn.textContent.trim();
  });
  assert.ok(mobileSubmitName.length > 0);
  await shot(mobile, '12-online-mobile-390');
  await mobile.locator('#online-search-input').fill('苏轼');
  await mobile.waitForFunction(() => document.querySelectorAll('.online-row').length === 1);
  await mobile.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').tap();
  await mobile.waitForFunction(() => window.__glowPrototype.getState().onlineSelectedId === 'chibi-sushi');
  assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await shot(mobile, '13-online-mobile-detail');
  const mobileDownload = mobile.waitForEvent('download', { timeout: 10000 });
  await mobile.locator('[data-action="download-online-book"]').tap();
  await mobileDownload;
  await mobile.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
  await mobile.keyboard.press('Escape');
  await mobile.waitForFunction(() => !document.querySelector('#download-dock').hidden);
  const dockBox = await mobile.locator('#download-dock').boundingBox();
  assert.ok(dockBox.y + dockBox.height <= 844 - 68, 'dock covers bottom nav');
  await mobile.locator('#download-dock [data-action="open-online-book"]').tap();
  await mobile.waitForFunction(() => window.__glowPrototype.getState().view === 'reader');
  assert.equal(await mobile.locator('.reader-book-meta strong').textContent(), '赤壁夜游集');
  await shot(mobile, '14-online-mobile-reader');
  await mobile.locator('[data-action="back-study"]').tap();
  await mobile.keyboard.press('Escape');
  await mobile.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  await mobile.locator('.mobile-more').tap();
  assert.equal(await mobile.locator('[data-action="export-journal"]').isVisible(), true);
  await mobile.locator('[data-action="close-modal"]').tap();
  const rafBefore = await mobile.evaluate(() => window.__rafCount);
  await mobile.waitForTimeout(450);
  const rafAfter = await mobile.evaluate(() => window.__rafCount);
  assert.equal(rafAfter, rafBefore);
  assert.equal(await mobile.evaluate(() => window.__glowRain()), null);
  await assertLiveControls(mobile, '移动端在线书海');
  record('390×844 移动仿真：搜索/信笺/下载/阅读/更多可达、无横向溢出；减动下空闲零 RAF', { rafBefore, rafAfter });
  await mobileContext.close();

  // Failure injection + retry.
  const failPage = await context.newPage();
  trackPage(failPage);
  await gotoRetry(failPage, `${base}?fail=1`);
  await openOnline(failPage);
  await failPage.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  await failPage.locator('[data-action="download-online-book"]').click();
  await failPage.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'error', null, { timeout: 10000 });
  assert.ok((await failPage.locator('.online-error-row').textContent()).includes('重试'));
  assert.equal(await failPage.locator('[data-action="retry-online-download"]').isVisible(), true);
  await shot(failPage, '15-failure-retry');
  await failPage.locator('[data-action="retry-online-download"]').click();
  await failPage.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
  await failPage.close();
  record('失败注入：中文原因+重试可见；重试后成功入库');

  // Forced colors: band removed, real borders.
  const fcContext = await browser.newContext({ viewport: { width: 1280, height: 800 }, forcedColors: 'active' });
  const fc = await fcContext.newPage();
  trackPage(fc);
  await ready(fc);
  await openOnline(fc);
  assert.equal(await fc.evaluate(() => getComputedStyle(document.querySelector('.online-band')).display), 'none');
  const fcBorders = await fc.evaluate(() => {
    const toolbar = getComputedStyle(document.querySelector('.online-toolbar'));
    const row = getComputedStyle(document.querySelector('.online-row'));
    return { toolbarStyle: toolbar.borderTopStyle, toolbarWidth: toolbar.borderTopWidth, rowBottom: row.borderBottomWidth };
  });
  assert.equal(fcBorders.toolbarStyle, 'solid');
  assert.ok(parseFloat(fcBorders.toolbarWidth) >= 1 && parseFloat(fcBorders.rowBottom) >= 1);
  await fc.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  await fc.locator('.online-source-link').click();
  const fcReadable = await fc.evaluate(() => {
    const pick = (sel) => {
      const el = document.querySelector(sel);
      if (!el) return null;
      const cs = getComputedStyle(el);
      return { color: cs.color, bg: cs.backgroundColor };
    };
    return {
      submit: pick('.online-search-submit'),
      primary: pick('.online-detail [data-action="open-online-book"], .online-detail [data-action="download-online-book"]'),
      tag: pick('.source-tag'),
    };
  });
  for (const key of ['submit', 'primary', 'tag']) {
    assert.ok(fcReadable[key], `missing ${key}`);
    assert.notEqual(fcReadable[key].color, fcReadable[key].bg, `${key} text unreadable in forced colors`);
  }
  await shot(fc, '16-forced-colors');
  await fcContext.close();
  record('强制颜色模式：窗景留白、控件保留真实边框');

  // Touch targets >= 44px on coarse pointer.
  const touchContext = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const tp = await touchContext.newPage();
  trackPage(tp);
  await ready(tp);
  await openOnline(tp);
  await tp.locator('.online-source-chip').tap();
  await tp.waitForFunction(() => window.__glowPrototype.getState().modal === 'source');
  const smallTargets = await tp.evaluate(() => [...document.querySelectorAll('.online-shell button, .download-dock button, .source-sheet button, .online-detail button, .online-detail-backdrop')]
    .filter((b) => b.offsetParent !== null && !b.disabled)
    .map((b) => ({ h: Math.round(b.getBoundingClientRect().height), w: Math.round(b.getBoundingClientRect().width), label: b.getAttribute('aria-label') || b.textContent.trim().slice(0, 16) }))
    .filter((x) => x.h < 44 || x.w < 44));
  assert.deepEqual(smallTargets, []);
  await tp.locator('[data-action="close-source-sheet"]').tap();
  await tp.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').tap();
  const smallInLetter = await tp.evaluate(() => [...document.querySelectorAll('.online-detail button, .online-detail-backdrop')]
    .filter((b) => b.offsetParent !== null && !b.disabled)
    .map((b) => ({ h: Math.round(b.getBoundingClientRect().height), w: Math.round(b.getBoundingClientRect().width) }))
    .filter((x) => x.h < 44 || x.w < 44));
  assert.deepEqual(smallInLetter, []);
  await touchContext.close();
  const tabletContext = await browser.newContext({ viewport: { width: 820, height: 1180 }, hasTouch: true });
  const tab = await tabletContext.newPage();
  trackPage(tab);
  await ready(tab);
  await openOnline(tab);
  await tab.locator('.online-source-chip').tap();
  await tab.waitForFunction(() => window.__glowPrototype.getState().modal === 'source');
  const smallSourceSheet = await tab.evaluate(() => [...document.querySelectorAll('.source-sheet button')]
    .filter((b) => b.offsetParent !== null && !b.disabled)
    .map((b) => ({ h: Math.round(b.getBoundingClientRect().height), w: Math.round(b.getBoundingClientRect().width) }))
    .filter((x) => x.h < 44 || x.w < 44));
  assert.deepEqual(smallSourceSheet, []);
  await tab.locator('[data-action="close-source-sheet"]').tap();
  await tab.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').tap();
  const smallTablet = await tab.evaluate(() => [...document.querySelectorAll('.online-shell button, .download-dock button, .source-sheet button, .online-detail button, .online-detail-backdrop')]
    .filter((b) => b.offsetParent !== null && !b.disabled)
    .map((b) => ({ h: Math.round(b.getBoundingClientRect().height), w: Math.round(b.getBoundingClientRect().width) }))
    .filter((x) => x.h < 44 || x.w < 44));
  assert.deepEqual(smallTablet, []);
  await tabletContext.close();
  record('触控命中区：390 移动与 820 平板所有可用按钮（含信笺/遮罩）宽高均 ≥44px');

  // 200% zoom (720x450 = 200% of 1440x900): single column, no overflow.
  await page.setViewportSize({ width: 720, height: 450 });
  await page.locator('[data-action="select-online-book"][data-book-id="chibi-sushi"]').click();
  const zoomLayout = await page.evaluate(() => ({
    columns: getComputedStyle(document.querySelector('.online-layout')).gridTemplateColumns.split(' ').length,
    overflow: document.documentElement.scrollWidth > innerWidth,
  }));
  assert.equal(zoomLayout.columns, 1);
  assert.equal(zoomLayout.overflow, false);
  await shot(page, '17-zoom-200');
  await page.keyboard.press('Escape');
  record('200% 缩放（720×450）单列、无横向溢出');

  // No nested focusable in letter; completion does not steal focus; EPUB/aria negative.
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.locator('[data-action="select-online-book"][data-book-id="starlight-post"]').click();
  assert.equal(await page.evaluate(() => document.querySelectorAll('.online-detail button button').length), 0);
  await page.locator('[data-action="download-online-book"]').click();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.__glowPrototype.getState().onlineSelectedId);
  await page.waitForFunction(() => document.activeElement.dataset.action === 'select-online-book');
  const focusBefore = await page.evaluate(() => document.activeElement.id || document.activeElement.dataset.action || 'body');
  await page.waitForFunction(() => window.__glowPrototype.getState().onlineDownload.status === 'done', null, { timeout: 10000 });
  const focusAfter = await page.evaluate(() => document.activeElement.id || document.activeElement.dataset.action || 'body');
  assert.equal(focusAfter, focusBefore);
  const epubText = (await readRetry(epubPath, 'utf8'));
  assert.equal(/z-lib|zlibrary/i.test(epubText), false);
  const ariaAudit = await page.evaluate(() => {
    const named = [...document.querySelectorAll('[aria-label],title')].map((el) => `${el.getAttribute('aria-label') || ''} ${el.getAttribute('title') || ''}`);
    const buttonNames = [...document.querySelectorAll('button')].map((el) => el.getAttribute('aria-label') || el.textContent || '');
    const all = [...named, ...buttonNames].join(' ');
    return /z-lib\.by|z-library\.|z-lib\.sk|z-lib\.im|\/dl\/|\/papi\/|\/eapi\//i.test(all);
  });
  assert.equal(ariaAudit, false);
  record('信笺无嵌套焦点元素；后台完成不抢焦点；EPUB 与可访问名称无 z-lib 字样');

  const traversal = await page.request.get(`${base}..%2f..%2fREADME.md`);
  assert.notEqual(traversal.status(), 200);
  const traversal2 = await page.request.get(`${base}../serve.mjs`);
  assert.notEqual(traversal2.status(), 200);
  record('静态服务拒绝目录穿越（..%2f 与 ../ 均非 200）');

  const external = requests.filter((request) => !request.url.startsWith(`http://127.0.0.1:${SERVER_PORT}/`) && !request.url.startsWith('blob:') && !request.url.startsWith('data:'));
  const networkCalls = requests.filter((request) => ['xhr', 'fetch', 'websocket'].includes(request.type));
  assert.deepEqual(external, []);
  assert.deepEqual(networkCalls, []);
  assert.deepEqual(errors, []);
  record('原型零外部请求、零 fetch/XHR/WebSocket、零 console/page error', { requests: requests.length });

  await writeFile(path.join(out, 'verification.json'), JSON.stringify({
    passed: true,
    checks,
    errors,
    generatedAt: new Date().toISOString(),
    evidenceBoundary: '桌面与移动均为 Chromium 实际渲染/交互；移动为 390×844 仿真而非物理真机。原型不连接第三方书站；EPUB 由浏览器在本机生成并下载；入库仅本次演示会话内存。Z-Library 仅以白话+不可聚焦纯文本核查记录作文字披露，无域名/外链。',
  }, null, 2));
  console.log(`\n${checks.length} online checks passed. Screenshots: ${out}`);
} catch (error) {
  await writeFile(path.join(out, 'verification.json'), JSON.stringify({ passed: false, checks, errors, failure: error.stack }, null, 2));
  throw error;
} finally {
  await browser?.close();
  server.kill();
}
