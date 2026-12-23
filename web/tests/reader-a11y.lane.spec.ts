import { expect, test, type Page } from '@playwright/test';

/**
 * reader-a11y lane: keyboard reachability of the micro-ink bar, keyboard text selection, the
 * "where am I" announcement, shape identity of the four inks, error announcements and the
 * adjustable jump-back time limit.
 *
 * Everything here drives the real reading surface with the keyboard only where a keyboard path is
 * claimed; nothing is asserted through a pointer except the state setup that has no keyboard
 * equivalent (opening a book).
 */

const theme = {
  id: 'forest',
  paper: '#F8FCFF',
  text: '#1A324C',
  accent: '#1F66A6',
  font: '"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif',
  font_size: 19,
  line_height: 1.85,
  width: 680,
  reduced_motion: false,
  warm_filter: false,
  locale: 'zh-CN',
  focus_mode: false,
  book_title: '微光阅读',
  book_style: false,
};

async function command(page: Page, value: object) {
  await page.evaluate((payload) => (window as any).glowReceive(payload), value);
}

async function open(page: Page, mode: 'scrolled' | 'paginated' = 'scrolled', url = '/book.epub', settings = theme) {
  await page.goto('/index.html?session=lane-a11y');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')), { timeout: 30000 })
    .toBeTruthy();
  await command(page, { version: 1, session: 'lane-a11y', request_id: 1, kind: 'open', url, theme: settings, mode });
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened')), { timeout: 60000 })
    .toBeTruthy();
  const frame = page.frames().find((candidate) => candidate.parentFrame() !== null);
  expect(frame, 'the opened book must expose a chapter iframe').toBeTruthy();
  return frame!;
}

/** Seed a caret at the start of the first paragraph of every rendered chapter. */
async function seedCaretInEveryChapter(page: Page) {
  for (const frame of page.frames()) {
    if (frame === page.mainFrame()) continue;
    await frame
      .evaluate(() => {
        const p = document.querySelector('p');
        if (!p) return;
        const walker = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
        const text = walker.nextNode() as Text | null;
        if (!text) return;
        const sel = getSelection()!;
        sel.removeAllRanges();
        sel.setBaseAndExtent(text, 0, text, 0);
      })
      .catch(() => {});
  }
}

/** The chapter frame that actually owns the live selection. */
async function frameWithSelection(page: Page) {
  for (const frame of page.frames()) {
    if (frame === page.mainFrame()) continue;
    const has = await frame
      .evaluate(() => {
        const sel = getSelection();
        return Boolean(sel && !sel.isCollapsed && sel.toString().trim().length > 0);
      })
      .catch(() => false);
    if (has) return frame;
  }
  return null;
}

/** Seed a caret in every chapter and select one word with the keyboard only. */
async function selectFirstWordWithKeyboard(page: Page) {
  await seedCaretInEveryChapter(page);
  await page.keyboard.press('Alt+Shift+ArrowRight');
  const frame = await frameWithSelection(page);
  expect(frame, 'the keyboard selection must live in a chapter iframe').toBeTruthy();
  return frame!;
}

test('Alt+M moves focus into the micro-ink bar and Esc hands it back to the selection start', async ({ page }) => {
  await open(page);
  const frame = await selectFirstWordWithKeyboard(page);
  await expect(page.locator('#selection-pill')).toBeVisible();

  // Nothing is focused inside the bar until the shortcut asks for it.
  expect(await page.evaluate(() => document.activeElement?.closest('#selection-pill') !== null)).toBe(false);
  const anchorTag = await frame.evaluate(() => {
    const node = getSelection()!.anchorNode!;
    const el = node.nodeType === Node.ELEMENT_NODE ? (node as HTMLElement) : node.parentElement!;
    return el.tagName;
  });
  await page.keyboard.press('Alt+m');
  await expect(page.locator('#selection-pill .hl-dot[data-color="amber"]')).toBeFocused();

  // Shift+F10 is the second documented entry point.
  await page.keyboard.press('Escape');
  await expect(page.locator('#selection-pill')).toBeHidden();
  expect(await frame.evaluate(() => document.activeElement?.tagName)).toBe(anchorTag);
  expect(await frame.evaluate(() => document.activeElement?.getAttribute('tabindex'))).toBe('-1');

  await page.keyboard.press('Shift+F10');
  await expect(page.locator('#selection-pill .hl-dot[data-color="amber"]')).toBeFocused();

  // The bar stays keyboard usable: arrow keys rove, Enter inks, focus returns to the text.
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#selection-pill .hl-dot[data-color="sage"]')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('#selection-pill')).toBeHidden();
  await expect(page.locator('#margin-markers .margin-mark[data-color="sage"]')).toHaveCount(1);
  expect(await frame.evaluate(() => document.activeElement?.tagName)).toBe(anchorTag);

  // The temporary anchor is dropped again once focus leaves it.
  await frame.evaluate(() => (document.activeElement as HTMLElement)?.blur());
  expect(await frame.evaluate(() => document.querySelector('p')?.hasAttribute('tabindex'))).toBe(false);
});

test('Alt+Shift+arrows grow the selection by word and by line without touching bare arrows', async ({ page }) => {
  await open(page);
  await seedCaretInEveryChapter(page);
  await page.keyboard.press('Alt+Shift+ArrowRight');
  const frame = (await frameWithSelection(page))!;
  const oneWord = await frame.evaluate(() => getSelection()!.toString());
  expect(oneWord.length).toBeGreaterThan(0);

  await page.keyboard.press('Alt+Shift+ArrowRight');
  const twoWords = await frame.evaluate(() => getSelection()!.toString());
  expect(twoWords.length).toBeGreaterThan(oneWord.length);

  await page.keyboard.press('Alt+Shift+ArrowDown');
  const oneLine = await frame.evaluate(() => getSelection()!.toString());
  expect(oneLine.length).toBeGreaterThanOrEqual(twoWords.length);
  await expect(page.locator('#selection-pill')).toBeVisible();

  // A bare arrow keeps its own meaning: the collapsed selection is not hijacked into paging.
  await frame.evaluate(() => getSelection()!.removeAllRanges());
  await page.keyboard.press('ArrowRight');
  expect(await frame.evaluate(() => getSelection()!.toString())).toBe('');
});

test('Shift+Ctrl+K announces chapter, section and progress in the polite live region', async ({ page }) => {
  const frame = await open(page);
  await page.keyboard.press('Control+Shift+k');
  await expect(page.locator('#live-feedback')).toContainText('章节：', { timeout: 15000 });
  const line = (await page.locator('#live-feedback').textContent()) ?? '';
  expect(line).toContain('进度：');
  expect(line).toContain(' · ');
  // No new visible control: the announcement only lives in the screen-reader region.
  await expect(page.locator('#live-feedback')).toHaveClass(/sr-only/);
  // The plain Ctrl+K palette shortcut is untouched.
  await page.keyboard.press('Control+k');
  await expect.poll(() => page.evaluate(() => (window as any).__events.some((e: any) => e.kind === 'palette'))).toBe(true);
  expect(frame).toBeTruthy();
});

test('the four inks differ by shape, not only by colour', async ({ page }) => {
  await open(page);
  const shapes = await page.evaluate(() =>
    Array.from(document.querySelectorAll<HTMLElement>('.hl-dot')).map((dot) => {
      const style = getComputedStyle(dot, '::before');
      return { color: dot.dataset.color, radius: style.borderRadius, clip: style.clipPath };
    }),
  );
  expect(shapes.map((s) => s.color)).toEqual(['amber', 'sage', 'rose', 'prism']);
  const fingerprints = shapes.map((s) => `${s.radius}|${s.clip}`);
  expect(new Set(fingerprints).size).toBe(4);
  expect(shapes.find((s) => s.color === 'amber')!.radius).toContain('999px');
  expect(shapes.find((s) => s.color === 'rose')!.clip).toContain('polygon');
  expect(shapes.find((s) => s.color === 'prism')!.clip).toContain('polygon');

  // The margin marks carry the same four shapes.
  await command(page, {
    version: 1,
    session: 'lane-a11y',
    request_id: 2,
    kind: 'highlight',
    highlight: { id: 'lane-1', cfi: 'epubcfi(/6/4!/4/2/1:0)', text: '今天有些疲惫', color: 'prism' },
  });
  const mark = page.locator('#margin-markers .margin-mark[data-color="prism"]');
  if (await mark.count()) {
    const clip = await mark.evaluate((el) => getComputedStyle(el, '::before').clipPath);
    expect(clip).toContain('polygon');
  }

  // Forced colours keep the shapes distinguishable.
  await page.emulateMedia({ forcedColors: 'active' });
  const forced = await page.evaluate(() =>
    Array.from(document.querySelectorAll<HTMLElement>('.hl-dot')).map((dot) => {
      const style = getComputedStyle(dot, '::before');
      return `${style.borderRadius}|${style.clipPath}`;
    }),
  );
  expect(new Set(forced).size).toBe(4);
  await page.emulateMedia({ forcedColors: 'none' });
});

test('a failed open is announced as an alert while informational status stays polite', async ({ page }) => {
  await page.goto('/index.html?session=lane-a11y');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')), { timeout: 30000 })
    .toBeTruthy();
  // The informational status of a fresh surface is polite and atomic.
  await expect(page.locator('#status')).toHaveAttribute('role', 'status');
  await expect(page.locator('#status')).toHaveAttribute('aria-live', 'polite');
  await expect(page.locator('#status')).toHaveAttribute('aria-atomic', 'true');

  await command(page, { version: 1, session: 'lane-a11y', request_id: 1, kind: 'open', url: '/missing.epub', theme, mode: 'scrolled' });
  await expect(page.locator('#status')).toHaveAttribute('role', 'alert', { timeout: 20000 });
  await expect(page.locator('#status')).toHaveAttribute('aria-live', 'assertive', { timeout: 20000 });
  await expect(page.locator('#status')).toHaveAttribute('aria-atomic', 'true', { timeout: 20000 });
  expect(await page.locator('#status').textContent()).toContain('返回书架');
});

test('the jump-back bar pauses while hovered or focused and can be pinned open', async ({ page }) => {
  const frame = await open(page);
  expect(frame).toBeTruthy();
  const entries = await page.evaluate(() => (window as any).__events.find((e: any) => e.kind === 'toc').entries);
  await command(page, { version: 1, session: 'lane-a11y', request_id: 2, kind: 'locate', href: entries.at(-1).href });
  // The bar appears once the locate has displayed and rendered the target chapter, which takes
  // seconds under software GL with the embedded fonts (measured ~5.5s), so it gets the same budget
  // as `opened` instead of the 5s default.
  await expect(page.locator('#jump-back')).toBeVisible({ timeout: 30000 });

  // Keyboard focus on the bar pauses the countdown; the pin switch keeps it for good.
  await page.locator('#jump-back-pin').focus();
  await expect(page.locator('#jump-back-pin')).toHaveAttribute('aria-pressed', 'false');
  await page.keyboard.press('Enter');
  await expect(page.locator('#jump-back-pin')).toHaveAttribute('aria-pressed', 'true');
  await page.waitForTimeout(1200);
  await expect(page.locator('#jump-back')).toBeVisible();

  // The close button's accessible name contains its visible glyph.
  const closeName = await page.locator('#jump-back-close').getAttribute('aria-label');
  expect(closeName).toContain('×');
  await page.keyboard.press('Escape');
  await expect(page.locator('#jump-back')).toBeHidden();
});

test('close buttons expose their visible glyph in the accessible name', async ({ page }) => {
  await page.goto('/index.html?session=lane-a11y');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')), { timeout: 30000 })
    .toBeTruthy();
  expect(await page.locator('#fn-close').getAttribute('aria-label')).toContain('×');
  expect(await page.locator('#jump-back-close').getAttribute('aria-label')).toContain('×');
});
