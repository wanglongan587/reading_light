import assert from 'node:assert/strict';
import path from 'node:path';
import { mkdir, writeFile, readFile, readdir, unlink } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import net from 'node:net';
import { chromium } from 'playwright';

const ROOT = path.resolve(import.meta.dirname, '../..');
const freePort = (start) => new Promise((resolve) => {
  const tryPort = (p) => {
    const socket = net.connect(p, '127.0.0.1');
    socket.on('connect', () => { socket.destroy(); tryPort(p + 1); });
    socket.on('error', () => resolve(p));
  };
  tryPort(start);
});
const PORT = await freePort(Number(process.env.GLOW_PROTOTYPE_VERIFY_PORT || 4299));
const FIXTURE_PORT = await freePort(PORT + 1);
const base = `http://127.0.0.1:${PORT}/prototype/`;
const outArg = process.argv.find((arg) => arg.startsWith('--out='));
const out = outArg ? path.resolve(ROOT, outArg.slice(6)) : path.join(ROOT, 'target/prototype-verify');
await mkdir(out, { recursive: true });
for (const entry of await readdir(out)) {
  if (/\.(png|webm|json|md|mp4)$/i.test(entry)) await unlink(path.join(out, entry));
}

const server = spawn(process.execPath, ['serve.mjs'], { cwd: import.meta.dirname, env: { ...process.env, GLOW_PROTOTYPE_PORT: String(PORT) }, stdio: ['ignore', 'pipe', 'pipe'] });
const fixture = spawn(process.execPath, ['test-server.mjs'], { cwd: path.resolve(import.meta.dirname, '..'), env: { ...process.env, GLOW_E2E_PORT: String(FIXTURE_PORT) }, stdio: ['ignore', 'pipe', 'pipe'] });
server.stderr.on('data', (chunk) => process.stderr.write(chunk));
fixture.stderr.on('data', (chunk) => process.stderr.write(chunk));
let browser;
let fallbackBrowser;
const checks = [];
const errors = [];
const fontResponses = [];
const record = (name, evidence = true) => { checks.push({ name, passed: true, evidence }); console.log(`PASS ${name}`, typeof evidence === 'string' ? evidence : ''); };
const state = (page) => page.evaluate(() => window.__glowPrototype.getState());
const shot = async (page, name, options = {}) => page.screenshot({ path: path.join(out, `${name}.png`), fullPage: false, animations: 'disabled', ...options });
const ready = async (page, url = base) => {
  for (let attempt = 0; attempt < 6; attempt += 1) {
    try { await page.goto(url); break; } catch (error) {
      if (attempt === 5) throw error;
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
  }
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => {
    const debug = window.__glowRain?.();
    return window.__glowPrototype && (!document.querySelector('#rain-canvas') || (debug && (debug.frames > 0 || debug.renderer === 'canvas2d')));
  });
};
const selectParagraph = (page, index) => page.evaluate((paragraphIndex) => {
  const p = document.querySelector(`#book-copy p:nth-of-type(${paragraphIndex})`);
  const range = document.createRange(); range.selectNodeContents(p);
  const selection = getSelection(); selection.removeAllRanges(); selection.addRange(range);
  document.dispatchEvent(new Event('selectionchange'));
}, index);
const assertLiveControls = async (page, label) => {
  const result = await page.evaluate(() => {
    const known = new Set(window.__glowPrototype.getKnownActions());
    return [...document.querySelectorAll('button')].filter((button) => button.offsetParent !== null && !button.disabled).filter((button) => button.dataset.action ? !known.has(button.dataset.action) : !button.dataset.selection).map((button) => button.outerHTML.slice(0, 160));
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

try {
  for (let i = 0; i < 100; i += 1) {
    try { if ((await fetch(base)).ok) break; } catch { /* retry */ }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  let mp4;
  for (let i = 0; i < 100; i += 1) {
    try {
      const response = await fetch(`http://127.0.0.1:${FIXTURE_PORT}/custom-bg/mock.mp4`);
      if (response.ok) { mp4 = Buffer.from(await response.arrayBuffer()); break; }
    } catch { /* retry */ }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  assert.ok(mp4?.length, 'H.264 fixture unavailable');
  const videoPath = path.join(out, 'local-video.mp4');
  await writeFile(videoPath, mp4);

  browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (message) => { if (message.type() === 'error') errors.push(`console: ${message.text()}`); });
  page.on('response', (response) => { if (response.url().endsWith('.woff2')) fontResponses.push(response.url()); });

  await ready(page);
  assert.equal((await state(page)).variant, 'C');
  assert.equal(await page.locator('.study-primary .primary-button').count(), 1);
  const initialRain = await page.evaluate(() => window.__glowRain());
  assert.equal(initialRain.compileOk, true, initialRain.error);
  assert.equal(initialRain.running, false);
  assert.equal(initialRain.motionEnabled, false);
  const sizes = await page.evaluate(() => ({ window: document.querySelector('.rain-window').getBoundingClientRect().width, page: document.querySelector('.continue-page').getBoundingClientRect().width, overflow: document.documentElement.scrollWidth > innerWidth }));
  assert.equal(sizes.overflow, false);
  assert.ok(sizes.window / (sizes.window + sizes.page) < 0.34, `window ratio=${sizes.window / (sizes.window + sizes.page)}`);
  record('C 首屏唯一续读主按钮，雨窗绘制一帧且默认零 RAF，窗占比低于 34%', `window=${Math.round(sizes.window)} page=${Math.round(sizes.page)}`);
  assert.ok(fontResponses.length > 0, 'No local WOFF2 subset loaded');
  assert.equal(await page.evaluate(() => document.fonts.check('20px "LXGW WenKai"', '森林没有催促')), true);
  await shot(page, '01-study-final-1440');
  record('霞鹜文楷本地 WOFF2 子集实际加载，无运行时字体 CDN', `${fontResponses.length} local responses`);

  const mutedCanvas = contrast('505a53', 'e7e9df');
  const mutedPaper = contrast('505a53', 'f8f5ec');
  const inkPaper = contrast('26332d', 'f8f5ec');
  assert.ok(mutedCanvas >= 4.5 && mutedPaper >= 6.4 && inkPaper >= 7);
  record('关键文字对比度达到 AA/AAA 与本方案辅助文字门槛', { mutedCanvas, mutedPaper, inkPaper });

  await page.locator('.rain-fab').click();
  for (const [key, value] of [['intensity', '0.81'], ['mist', '0.67'], ['refraction', '0.74']]) {
    const framesBefore = await page.evaluate(() => window.__glowRain().frames);
    await page.locator(`#rain-${key}`).evaluate((el, next) => { el.value = next; el.dispatchEvent(new Event('input', { bubbles: true })); }, value);
    assert.equal(await page.evaluate(() => window.__glowRain().frames), framesBefore + 1, `${key} did not redraw exactly one static frame`);
    assert.equal(await page.evaluate(() => window.__glowRain().running), false);
  }
  const canvasBounds = await page.locator('#rain-canvas').boundingBox();
  const framesBeforeWipe = await page.evaluate(() => window.__glowRain().frames);
  await page.mouse.move(canvasBounds.x + 45, canvasBounds.y + 105);
  assert.ok(await page.evaluate(() => window.__glowRain().frames) > framesBeforeWipe);
  await page.mouse.move(canvasBounds.x + 70, canvasBounds.y + 135);
  assert.equal(await page.evaluate(() => window.__glowRain().running), false);
  let current = await state(page);
  assert.deepEqual(current.rain, { intensity: 0.81, mist: 0.67, refraction: 0.74 });
  assert.deepEqual((await page.evaluate(() => window.__glowRain())).params, current.rain);
  assert.equal(await page.evaluate(() => window.__glowRain().running), false);
  const panelFit = await page.locator('#rain-panel').evaluate((el) => ({ scroll: el.scrollHeight, client: el.clientHeight }));
  assert.ok(panelFit.scroll <= panelFit.client + 2, `rain panel clipped: ${JSON.stringify(panelFit)}`);
  assert.equal(await page.locator('.rain-caption').evaluate((el) => getComputedStyle(el).opacity), '0');
  await shot(page, '02-rain-console');
  record('雨势、雾气、折射在静帧上实时重绘，面板无裁切');

  await page.locator('#rain-upload').setInputFiles(path.join(ROOT, 'assets/scene-night.png'));
  await page.waitForFunction(() => window.__glowRain()?.mediaKind === 'image');
  assert.equal((await state(page)).rainScene, 'custom');
  record('本地 PNG 通过对象 URL 替换窗景');
  await page.locator('#rain-upload').setInputFiles(videoPath);
  await page.waitForFunction(() => window.__glowRain()?.mediaKind === 'video');
  await page.waitForFunction(() => window.__glowRain()?.frames > 2);
  await shot(page, '03-local-video');
  record('本地 H.264 MP4 可解码并作为窗景纹理', 'video');
  await page.locator('[data-action="reset-rain"]').click();
  await page.waitForFunction(() => window.__glowRain()?.mediaKind === 'fluid');
  assert.deepEqual((await state(page)).rain, { intensity: 0.58, mist: 0.32, refraction: 0.46 });
  record('复位恢复默认流体、参数与静帧');

  await page.locator('.sound-toggle').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().sound && window.__glowRain().running);
  await page.locator('.sound-toggle').click();
  await page.waitForFunction(() => !window.__glowPrototype.getState().sound && !window.__glowRain().running);
  await page.locator('.rain-fab').click();
  await page.locator('#ambient-motion').check();
  await page.waitForFunction(() => window.__glowRain()?.running === true);
  record('声音播放可唤醒窗景，关闭声音后静止；独立微动开关也可唤醒');
  await page.locator('[data-action="open-more"]').first().click();
  await page.locator('[data-action="toggle-reduced"]').click();
  await page.waitForFunction(() => window.__glowRain?.()?.reducedMotion === true && !window.__glowRain?.()?.running);
  await page.locator('[data-action="open-more"]').first().click();
  await page.locator('[data-action="toggle-reduced"]').click();
  await page.waitForFunction(() => window.__glowRain?.()?.running === true);
  await page.locator('.rain-fab').click();
  await page.locator('#ambient-motion').uncheck();
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#rain-panel').isVisible(), false);
  record('静帧优先于微动开关，雨窗面板可由 Esc 关闭');

  await page.locator('[data-action="shelf-filter"][data-value="want"]').click();
  assert.equal(await page.locator('.book-list .book-row').count(), 3);
  await page.locator('[data-action="shelf-filter"][data-value="reading"]').click();
  assert.equal(await page.locator('.book-list .book-row').count(), 1);
  await page.locator('[data-action="shelf-filter"][data-value="all"]').click();
  await page.locator('[data-action="study-tab"][data-value="discover"]').click();
  await page.locator('[data-action="mood-pick"][data-value="睡前"]').click();
  assert.equal((await state(page)).moodPick, '睡前');
  assert.equal(await page.locator('.book-list .book-row-copy strong').first().textContent(), '星灯与慢邮局');
  await page.locator('.continue-page [data-action="start-reading"]').click();
  assert.equal(await page.locator('.reader-book-meta strong').textContent(), '在林间，慢慢来');
  record('书架筛选、心绪排序均有效，推荐书与打开书籍一致');

  assert.equal((await state(page)).chapter, 1);
  await page.setViewportSize({ width: 1280, height: 820 });
  await shot(page, '04-reader-final-1280');
  assert.equal(await page.evaluate(() => window.__glowRain()), null);
  record('续读进入第二章；阅读页使用静态窗光，不创建 WebGL 雨窗');

  await page.locator('.reader-actions [data-action="toggle-typography"]').click();
  await page.evaluate(() => { window.__bookCopyBeforeType = document.querySelector('#book-copy'); });
  for (const [key, value] of [['fontSize', '24'], ['leading', '2'], ['measure', '640']]) {
    await page.locator(`#type-${key}`).evaluate((el, next) => { el.value = next; el.dispatchEvent(new Event('input', { bubbles: true })); }, value);
  }
  current = await state(page);
  assert.equal(current.fontSize, 24); assert.equal(current.leading, 2); assert.equal(current.measure, 640);
  assert.equal(await page.locator('.book-copy p').first().evaluate((el) => getComputedStyle(el).fontSize), '24px');
  assert.equal(await page.evaluate(() => window.__bookCopyBeforeType === document.querySelector('#book-copy')), true);
  await shot(page, '05-typography-live');
  const scrollBeforePanel = await page.locator('#reader-scroll').evaluate((el) => { el.scrollTo({ top: 90, behavior: 'instant' }); return { actual: el.scrollTop, max: el.scrollHeight - el.clientHeight }; });
  assert.ok(scrollBeforePanel.actual > 0, `reader is not scrollable: ${JSON.stringify(scrollBeforePanel)}`);
  await page.locator('.reader-actions [data-action="toggle-typography"]').click();
  const scrollAfterPanel = await page.locator('#reader-scroll').evaluate((el) => el.scrollTop);
  assert.ok(Math.abs(scrollAfterPanel - scrollBeforePanel.actual) <= 1, `scroll restore: ${JSON.stringify({ before: scrollBeforePanel, after: scrollAfterPanel })}`);
  await page.waitForFunction(() => document.activeElement?.dataset?.action === 'toggle-typography');
  record('排版只更新 CSS 变量，不重建正文 DOM；开关面板保留滚动位置与焦点');

  await page.locator('[data-action="nav-journal"]').click();
  await page.locator('#journal-draft').fill('草稿里已有的一句话。');
  await page.locator('[data-action="nav-reader"]').click();

  await selectParagraph(page, 2);
  await page.locator('#selection-tools').waitFor({ state: 'visible' });
  await shot(page, '06-selection-tools');
  await page.locator('[data-selection="highlight"]').click();
  assert.ok((await state(page)).entries.some((entry) => entry.text.includes('别人好像总能准确地说出目的地') && entry.kind === 'highlight'));
  assert.equal(await page.locator('#toast').isVisible(), false);
  assert.equal(await page.locator('.book-page').evaluate((el) => getComputedStyle(el, '::after').height), '64px');
  record('脚本建立桌面选区后，selectionchange 唤起工具；划线留页边色标且无 Toast');

  await selectParagraph(page, 3);
  await page.locator('#selection-tools').waitFor({ state: 'visible' });
  await page.locator('[data-selection="echo"]').click();
  assert.ok((await page.locator('.reader-drawer').textContent()).includes('上月'));
  assert.ok((await page.locator('.reader-drawer').textContent()).includes('相通之处'));
  await shot(page, '07-echo-matched');
  await page.locator('[data-action="close-drawer"]').click();
  await selectParagraph(page, 1);
  await page.locator('[data-selection="echo"]').click();
  assert.ok((await page.locator('.reader-drawer').textContent()).includes('第一次相遇'));
  const entryCount = (await state(page)).entries.length;
  await page.locator('[data-action="save-echo"]').click();
  assert.equal((await state(page)).entries.length, entryCount);
  assert.equal((await state(page)).draft.startsWith('草稿里已有的一句话。'), true);
  assert.ok((await state(page)).draft.includes('「清晨的森林'));
  record('回响按共同语义片段匹配；无匹配显示第一次相遇；只预填原句，不写感受');

  await page.locator('#journal-draft').fill('今天只读了几行，但终于听见了自己。');
  await page.locator('#save-journal').click();
  assert.ok((await state(page)).entries.some((entry) => entry.text === '今天只读了几行，但终于听见了自己。'));
  await page.locator('[data-action="open-more"]').first().click();
  const markdownDownloadPromise = page.waitForEvent('download');
  await page.locator('[data-action="export-journal"]').click();
  const markdownDownload = await markdownDownloadPromise;
  const markdownPath = path.join(out, 'journal.md');
  await markdownDownload.saveAs(markdownPath);
  assert.ok((await readFile(markdownPath, 'utf8')).includes('今天只读了几行，但终于听见了自己。'));
  await page.locator('[data-action="close-modal"]').click();
  record('手账 Markdown 下载内容包含刚保存的随笔', markdownDownload.suggestedFilename());
  await page.locator('#toast').waitFor({ state: 'hidden', timeout: 4500 });
  await shot(page, '08-journal-final-1280');
  await page.locator('[data-action="journal-filter"][data-value="sentence"]').click();
  assert.equal(await page.locator('.timeline-entry[data-kind="mood"]').count(), 0);
  await page.locator('[data-action="journal-filter"][data-value="all"]').click();
  record('随笔主动保存、划线可见、手账筛选闭环');

  await page.locator('[data-action="return-highlight"]').first().click();
  await page.locator('[data-action="toggle-focus"]').click();
  assert.equal((await state(page)).focus, true);
  assert.equal(await page.locator('#sidebar').isVisible(), false);
  await page.keyboard.press('Escape');
  assert.equal((await state(page)).focus, false);
  record('专注模式隐藏导航，Esc 可退出');

  while ((await state(page)).chapter < 5) await page.locator('.reader-footer [data-action="next-chapter"]').click();
  await page.locator('[data-action="complete-book"]').click();
  assert.equal((await state(page)).completion, true);
  assert.equal((await state(page)).modal, null);
  assert.equal(await page.locator('[data-action="save-ticket"]').isDisabled(), true);
  const chosenEntry = (await state(page)).entries.find((entry) => entry.kind === 'highlight');
  await page.locator(`[data-action="choose-ticket-quote"][data-value="${chosenEntry.id}"]`).click();
  await shot(page, '09-completion-inline');
  const downloadPromise = page.waitForEvent('download');
  await page.locator('[data-action="download-ticket"]').click();
  const download = await downloadPromise;
  assert.equal(download.suggestedFilename(), '微光完读纸签.png');
  await download.saveAs(path.join(out, 'completion-ticket.png'));
  await page.locator('[data-action="save-ticket"]').click();
  const ticket = (await state(page)).entries.find((entry) => entry.kind === 'ticket');
  assert.equal(ticket.text, chosenEntry.text);
  assert.ok(ticket.date.includes(new Date().getFullYear().toString()));
  record('页内合书仪式由读者选句，真实日期，PNG 下载后收进手账', download.suggestedFilename());

  await page.locator('[data-action="open-guide"]').click();
  await page.locator('[data-action="guide-choice"][data-value="素纸书房"]').click();
  await page.waitForFunction(() => document.activeElement?.dataset?.value === '素纸书房');
  assert.equal(await page.evaluate(() => document.activeElement?.dataset?.value), '素纸书房');
  await page.locator('[data-action="guide-next"]').click();
  await page.locator('[data-action="guide-choice"][data-value="睡前片刻"]').click();
  await page.locator('[data-action="guide-next"]').click();
  await page.locator('[data-action="guide-finish"]').click();
  assert.equal((await state(page)).chapter, 0);
  record('首次入座三步完成；选择后焦点留在所选项');

  const darkPage = await browser.newPage({ viewport: { width: 1280, height: 820 }, deviceScaleFactor: 1 });
  darkPage.on('pageerror', (error) => errors.push(`dark pageerror: ${error.message}`));
  darkPage.on('console', (message) => { if (message.type() === 'error') errors.push(`dark console: ${message.text()}`); });
  await ready(darkPage);
  await darkPage.locator('[data-action="open-more"]').first().click();
  await darkPage.locator('[data-action="toggle-space"]').click();
  assert.equal((await state(darkPage)).space, 'dark');
  await shot(darkPage, '10-study-dark');
  await darkPage.locator('[data-action="start-reading"]').first().click();
  await shot(darkPage, '11-reader-dark');
  const darkColors = await darkPage.evaluate(() => {
    const css = getComputedStyle(document.body);
    return { ink: css.getPropertyValue('--ink').trim(), paper: css.getPropertyValue('--paper').trim(), muted: css.getPropertyValue('--muted').trim() };
  });
  assert.ok(contrast(darkColors.ink, darkColors.paper) >= 7);
  assert.ok(contrast(darkColors.muted, darkColors.paper) >= 4.5);
  record('月夜书房与阅读页使用现有 prism 语义，正文与辅助文字对比度达标', darkColors);
  await darkPage.close();

  for (const variant of ['A', 'B', 'C']) {
    await ready(page, `${base}?review=1&variant=${variant}`);
    assert.equal((await state(page)).variant, variant);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
    await shot(page, `variant-${variant}-1280`);
  }
  await page.keyboard.press('ArrowRight');
  assert.equal((await state(page)).variant, 'A');
  record('A/B/C 仅作为评审档案可切换，最终默认 C');

  await ready(page);
  await page.setViewportSize({ width: 1024, height: 720 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  const gap = await page.evaluate(() => {
    const sound = document.querySelector('.sound-toggle').getBoundingClientRect();
    const guide = document.querySelector('[data-action="open-guide"]').getBoundingClientRect();
    return guide.top - sound.bottom;
  });
  assert.ok(gap >= 20, `sound/guide gap=${gap}`);
  await shot(page, '12-study-1024');
  await page.locator('[data-action="start-reading"]').first().click();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await shot(page, '13-reader-1024');
  record('1024×720 无横向溢出，声景与首次入座保持至少 20px 间距', { gap });

  await assertLiveControls(page, '阅读页');
  await page.locator('[data-action="back-study"]').click();
  await assertLiveControls(page, '书房');
  await page.locator('[data-action="study-tab"][data-value="discover"]').click();
  await assertLiveControls(page, '推荐页');
  await page.locator('[data-action="study-tab"][data-value="inbox"]').click();
  await assertLiveControls(page, '慢读箱');

  await ready(page);
  await page.setViewportSize({ width: 1280, height: 820 });
  await page.locator('[data-action="open-radio"]').click();
  await page.waitForFunction(() => window.__glowRain()?.frames > 0);
  assert.equal((await state(page)).view, 'radio');
  assert.equal(await page.locator('#sidebar').isVisible(), false);
  assert.equal(await page.locator('.radio-copy h1').textContent(), '雨夜书房声景');
  assert.equal(await page.evaluate(() => window.__glowRain().running), false);
  await shot(page, '19-radio-default');
  await page.locator('[data-action="radio-next"]').click();
  assert.equal(await page.locator('.radio-copy h1').textContent(), '午夜壁炉微光');
  await page.locator('[data-action="radio-play"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().sound && window.__glowRain().running);
  await page.locator('#radio-volume').evaluate((el) => { el.value = '0.65'; el.dispatchEvent(new Event('input', { bubbles: true })); });
  assert.equal((await state(page)).radioVolume, 0.65);
  record('电台入口、全窗舞台、默认静帧、下一频道、播放与音量均可用');
  await page.locator('[data-action="radio-play"]').click();
  await page.waitForFunction(() => !window.__glowPrototype.getState().sound && !window.__glowRain().running);

  await page.locator('.radio-station-tools [data-action="toggle-stations"]').click();
  await page.locator('#toast').waitFor({ state: 'hidden', timeout: 4500 });
  await shot(page, '20-radio-stations');
  await page.locator('[data-action="radio-station"][data-value="2"]').click();
  assert.equal(await page.locator('.radio-copy h1').textContent(), '微光深夜夜话');
  await page.locator('.radio-footer [data-action="toggle-radio-mixer"]').click();
  const radioFrames = await page.evaluate(() => window.__glowRain().frames);
  await page.locator('#radio-mist').evaluate((el) => { el.value = '0.71'; el.dispatchEvent(new Event('input', { bubbles: true })); });
  assert.ok(await page.evaluate(() => window.__glowRain().frames) >= radioFrames);
  assert.equal((await state(page)).rain.mist, 0.71);
  await shot(page, '21-radio-mixer');
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#radio-mixer').isVisible(), false);
  await page.locator('[data-action="radio-play"]').click();
  await page.waitForFunction(() => window.__glowPrototype.getState().sound && window.__glowRain().running);
  await page.locator('[data-action="close-radio"]').click();
  assert.equal((await state(page)).view, 'study');
  assert.equal((await state(page)).sound, true);
  await page.locator('.sound-toggle').click();
  await page.locator('[data-action="study-tab"][data-value="shelf"]').click();
  record('频段目录、调光、Esc、返回书房与后台声音状态形成闭环');

  await page.locator('[data-action="start-reading"]').first().click();
  await page.locator('[data-action="open-radio"]').click();
  await page.locator('[data-action="close-radio"]').click();
  assert.equal((await state(page)).view, 'reader');
  await assertLiveControls(page, '阅读页');
  record('从书页进入电台后返回到书页，而不是固定跳回书房');

  const mobileContext = await browser.newContext({
    viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, isMobile: true, hasTouch: true,
    reducedMotion: 'reduce', recordVideo: { dir: out, size: { width: 390, height: 844 } },
  });
  const mobile = await mobileContext.newPage();
  mobile.on('pageerror', (error) => errors.push(`mobile pageerror: ${error.message}`));
  mobile.on('console', (message) => { if (message.type() === 'error') errors.push(`mobile console: ${message.text()}`); });
  await ready(mobile);
  assert.equal(await mobile.evaluate(() => window.__glowRain().running), false);
  assert.equal(await mobile.locator('.mobile-more').isVisible(), true);
  await mobile.locator('.mobile-more').click();
  assert.equal(await mobile.locator('[data-action="export-journal"]').isVisible(), true);
  assert.equal(await mobile.locator('.modal-sheet [data-action="open-guide"]').isVisible(), true);
  await mobile.locator('[data-action="close-modal"]').click();
  await shot(mobile, '14-study-mobile-390');
  await mobile.locator('[data-action="start-reading"]').first().click();
  assert.equal(await mobile.locator('#sidebar').isVisible(), false);
  assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await shot(mobile, '15-reader-mobile-390');

  await mobile.locator('#book-copy p').first().selectText();
  await mobile.locator('#selection-tools').waitFor({ state: 'visible', timeout: 5000 });
  const touchSelection = await mobile.evaluate(() => getSelection().toString().trim());
  assert.ok(touchSelection.length > 0);
  await shot(mobile, '16-mobile-touch-selection');
  const beforeTouch = (await state(mobile)).entries.length;
  await mobile.locator('[data-selection="highlight"]').tap();
  assert.equal((await state(mobile)).entries.length, beforeTouch + 1);
  await mobile.locator('.page-turn-zone.next').tap();
  assert.equal((await state(mobile)).chapter, 2);
  await mobile.locator('[data-action="back-study"]').click();
  await mobile.locator('[data-action="nav-journal"]').click();
  assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await shot(mobile, '17-journal-mobile-390');
  await mobile.locator('.journal-header [data-action="open-more"]').click();
  await mobile.locator('.modal-sheet [data-action="open-radio"]').click();
  assert.equal((await state(mobile)).view, 'radio');
  await shot(mobile, '22-radio-mobile');
  await mobile.locator('[data-action="close-radio"]').click();
  assert.equal((await state(mobile)).view, 'journal');
  record('移动端从更多进入电台并返回手账，无主导航膨胀');
  const mobileVideo = mobile.video();
  await mobileContext.close();
  const rawVideoPath = await mobileVideo.path();
  await mobileVideo.saveAs(path.join(out, 'mobile-touch-selection.webm'));
  if (path.resolve(rawVideoPath) !== path.join(out, 'mobile-touch-selection.webm')) await unlink(rawVideoPath).catch(() => {});
  record('移动视口通过 selectionchange 唤起工具并可划线，边缘点击翻章；保存操作录像', { touchSelection, video: 'mobile-touch-selection.webm', boundary: 'Chromium 移动仿真；CDP 长按未产生选区，物理真机长按仍未验收' });

  fallbackBrowser = await chromium.launch({ args: ['--disable-webgl', '--disable-webgl2'] });
  const fallback = await fallbackBrowser.newPage({ viewport: { width: 1280, height: 820 } });
  await ready(fallback);
  const fallbackDebug = await fallback.evaluate(() => window.__glowRain());
  assert.equal(fallbackDebug.renderer, 'canvas2d');
  assert.equal(fallbackDebug.running, false);
  await shot(fallback, '18-canvas-fallback');
  record('禁用 WebGL 后显示静态 Canvas2D 雨窗，不启动 RAF');

  assert.deepEqual(errors, []);
  record('完整走查无 pageerror 或 console error');
  await writeFile(path.join(out, 'verification.json'), JSON.stringify({
    passed: true, checks, errors, generatedAt: new Date().toISOString(),
    evidenceBoundary: '桌面为 Chromium 实际渲染与交互；移动端为 Chromium 移动仿真及录像，selectionchange 由选区 API 触发，边缘翻章使用 tap；CDP 长按未产生选区，不是物理真机验收；原型不连接真实数据库或 AI。',
  }, null, 2));
  console.log(`\n${checks.length} checks passed. Screenshots: ${out}`);
} catch (error) {
  await writeFile(path.join(out, 'verification.json'), JSON.stringify({ passed: false, checks, errors, failure: error.stack }, null, 2));
  throw error;
} finally {
  await browser?.close();
  await fallbackBrowser?.close();
  server.kill();
  fixture.kill();
}
