import { test, expect, Page } from '@playwright/test';

// 听书「正在读」条与逐句跟随（lane tts）。
// 宿主 → WebView：tts_highlight（可选 index/total/state/rate/hint/sleep_remaining_secs）、tts_clear。
// WebView → 宿主：tts_control（play_pause / prev / next / rate_up / rate_down / close）。

const theme = {
  paper: '#FAF6EA',
  text: '#353E35',
  accent: '#536A49',
  font: 'serif',
  font_size: 20,
  line_height: 1.9,
  width: 720,
  reduced_motion: true,
};

// 第 90 段在首屏之外：命中它就必须滚动才能进视口。
const FAR_PARAGRAPH_ID = 'p90';
const FAR_SENTENCE = '第 90 段：一个人也可以慢慢读书。';

let requestSeq = 1;
async function command(page: Page, value: Record<string, unknown>) {
  const request_id = ++requestSeq;
  await page.evaluate(
    ([payload, id]) => (window as any).glowReceive({ version: 1, session: 'test', request_id: id, ...(payload as object) }),
    [value, request_id] as const,
  );
}

async function open(page: Page, locale: 'zh-CN' | 'en-US' = 'zh-CN', focusMode = false) {
  await page.goto('/index.html?session=test');
  await expect.poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready'))).toBeTruthy();
  await command(page, { kind: 'open', url: '/book.epub', theme: { ...theme, locale, focus_mode: focusMode }, mode: 'scrolled' });
  await expect.poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened'))).toBeTruthy();
}

async function events(page: Page, kind: string) {
  return page.evaluate((target) => ((window as any).__events ?? []).filter((e: any) => e.kind === target), kind);
}

/** 段落相对宿主阅读容器的可见性（正文在 iframe 里，坐标要折回宿主文档）。 */
async function paragraphOnScreen(page: Page, id: string) {
  return page.evaluate((paraId) => {
    const frame = document.querySelector('iframe');
    const doc = frame?.contentDocument;
    const el = doc?.getElementById(paraId);
    const container = document.querySelector('#reader');
    if (!frame || !el || !container) return { found: false, visible: false, top: 0, bottom: 0 };
    const frameRect = frame.getBoundingClientRect();
    const rect = el.getBoundingClientRect();
    const containerRect = container.getBoundingClientRect();
    const top = frameRect.top + rect.top;
    const bottom = frameRect.top + rect.bottom;
    const visible = bottom > containerRect.top && top < containerRect.bottom;
    const fullyInside = top >= containerRect.top && bottom <= containerRect.bottom;
    return { found: true, visible, fullyInside, top, bottom };
  }, id);
}

async function iframeSelectionText(page: Page) {
  return page.evaluate(() => document.querySelector('iframe')?.contentDocument?.getSelection()?.toString() ?? '');
}

test('收到 tts_highlight 后逐句高亮出现，并把该句滚入视口', async ({ page }) => {
  await open(page);

  const before = await paragraphOnScreen(page, FAR_PARAGRAPH_ID);
  expect(before.found).toBe(true);
  expect(before.visible).toBe(false);

  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'playing',
    rate: 1,
  });

  // 高亮墨痕（epub.js 注解渲染在宿主文档的 SVG 里）
  await expect.poll(() => page.evaluate(() => Boolean(document.querySelector('g.glow-tts-active')))).toBe(true);
  // 逐句跟随：该段被滚进阅读容器
  await expect.poll(async () => (await paragraphOnScreen(page, FAR_PARAGRAPH_ID)).visible).toBe(true);
});

test('「正在读」条只在听书时出现，控件把 tts_control 发给宿主，键盘可达，Esc 关闭', async ({ page }) => {
  await open(page);
  await expect(page.locator('#tts-bar')).toBeHidden();

  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'playing',
    rate: 1.25,
    hint: '合成稍慢，这一句正在准备…',
    sleep_remaining_secs: 90,
  });

  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar-text')).toHaveText(FAR_SENTENCE);
  await expect(page.locator('#tts-bar-rate')).toHaveText('1.25×');
  await expect(page.locator('#tts-bar-sleep')).toHaveText('01:30');
  await expect(page.locator('#tts-bar-hint')).toHaveText('合成稍慢，这一句正在准备…');

  // 可访问名称只显示当前语言（zh-CN）：名称与 title 都由 applyLocale() 写入，不并列双语。
  await expect(page.locator('#tts-bar')).toHaveAttribute('aria-label', '正在读');
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('aria-label', '暂停朗读');
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('title', '暂停朗读');
  await expect(page.locator('#tts-bar-prev')).toHaveAttribute('aria-label', '上一句');
  await expect(page.locator('#tts-bar-next')).toHaveAttribute('aria-label', '下一句');
  await expect(page.locator('#tts-bar-rate-down')).toHaveAttribute('aria-label', '减慢语速');
  await expect(page.locator('#tts-bar-rate-up')).toHaveAttribute('aria-label', '加快语速');
  await expect(page.locator('#tts-bar-close')).toHaveAttribute('aria-label', '停止朗读');
  await expect(page.locator('#tts-bar-sleep')).toHaveAttribute('role', 'timer');
  const zhNames = await page.locator('#tts-bar [aria-label], #tts-bar[aria-label]').evaluateAll((els) =>
    els.map((el) => `${el.getAttribute('aria-label')}|${el.getAttribute('title') ?? ''}`),
  );
  expect(zhNames.length).toBeGreaterThan(0);
  for (const name of zhNames) expect(name).not.toMatch(/[A-Za-z]{3,}/);

  // 控件 → 宿主上行事件
  await page.locator('#tts-bar-play').click();
  await page.locator('#tts-bar-next').click();
  await page.locator('#tts-bar-prev').click();
  await page.locator('#tts-bar-rate-up').click();
  await page.locator('#tts-bar-rate-down').click();
  await expect
    .poll(async () => (await events(page, 'tts_control')).map((e: any) => e.action))
    .toEqual(['play_pause', 'next', 'prev', 'rate_up', 'rate_down']);

  // 键盘可达：条内按钮可以用 Tab 依次走到
  await page.locator('#tts-bar-play').focus();
  await expect(page.locator('#tts-bar-play')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.locator('#tts-bar-next')).toBeFocused();

  // Esc 关闭（停止朗读），且不再叠加宿主 escape
  await page.keyboard.press('Escape');
  await expect(page.locator('#tts-bar')).toBeHidden();
  await expect.poll(async () => (await events(page, 'tts_control')).at(-1)?.action).toBe('close');
  expect((await events(page, 'escape')).length).toBe(0);
});

test('状态条随播放状态刷新，tts_clear 收起状态条并清掉临时高亮', async ({ page }) => {
  await open(page);
  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'playing',
    rate: 1,
  });
  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar-sleep')).toBeHidden();

  // 暂停：只换状态，不重新滚动
  const before = await paragraphOnScreen(page, FAR_PARAGRAPH_ID);
  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'paused',
    rate: 1,
  });
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('aria-label', '播放朗读');
  const after = await paragraphOnScreen(page, FAR_PARAGRAPH_ID);
  expect(after.visible).toBe(before.visible);

  await command(page, { kind: 'tts_clear' });
  await expect(page.locator('#tts-bar')).toBeHidden();
  await expect.poll(() => page.evaluate(() => Boolean(document.querySelector('g.glow-tts-active')))).toBe(false);
});

test('en-US locale 下状态条的可访问名称与提示只显示英文', async ({ page }) => {
  await open(page, 'en-US');
  await expect(page.locator('html')).toHaveAttribute('lang', 'en-US');

  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'playing',
    rate: 1,
    sleep_remaining_secs: 90,
  });

  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar')).toHaveAttribute('aria-label', 'Now reading');
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('aria-label', 'Pause reading');
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('title', 'Pause reading');
  await expect(page.locator('#tts-bar-prev')).toHaveAttribute('aria-label', 'Previous sentence');
  await expect(page.locator('#tts-bar-next')).toHaveAttribute('aria-label', 'Next sentence');
  await expect(page.locator('#tts-bar-rate-down')).toHaveAttribute('aria-label', 'Slower');
  await expect(page.locator('#tts-bar-rate-up')).toHaveAttribute('aria-label', 'Faster');
  await expect(page.locator('#tts-bar-close')).toHaveAttribute('aria-label', 'Stop reading');
  await expect(page.locator('#tts-bar-sleep')).toHaveAttribute('aria-label', 'Sleep timer remaining');

  const enNames = await page.locator('#tts-bar [aria-label], #tts-bar[aria-label]').evaluateAll((els) =>
    els.map((el) => `${el.getAttribute('aria-label')}|${el.getAttribute('title') ?? ''}`),
  );
  expect(enNames.length).toBeGreaterThan(0);
  for (const name of enNames) expect(name).not.toMatch(/[\u4e00-\u9fff]/);

  // 暂停态同样只显示英文
  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'paused',
    rate: 1,
  });
  await expect(page.locator('#tts-bar-play')).toHaveAttribute('aria-label', 'Play reading');
});

test('用户正在选区时不打断：不滚动、不换页、选区保留', async ({ page }) => {
  await open(page);

  await page.evaluate(() => {
    const doc = document.querySelector('iframe')!.contentDocument!;
    const para = doc.getElementById('p1')!;
    const range = doc.createRange();
    range.selectNodeContents(para);
    const selection = doc.getSelection()!;
    selection.removeAllRanges();
    selection.addRange(range);
  });
  const selectedBefore = await iframeSelectionText(page);
  expect(selectedBefore.length).toBeGreaterThan(0);

  await command(page, {
    kind: 'tts_highlight',
    text: FAR_SENTENCE,
    chapter: '第一章 窗边',
    index: 90,
    total: 111,
    state: 'playing',
    rate: 1,
  });

  // 高亮仍然跟上，但不滚动、不换页
  await expect.poll(() => page.evaluate(() => Boolean(document.querySelector('g.glow-tts-active')))).toBe(true);
  expect((await paragraphOnScreen(page, FAR_PARAGRAPH_ID)).visible).toBe(false);
  expect(await iframeSelectionText(page)).toBe(selectedBefore);
});
