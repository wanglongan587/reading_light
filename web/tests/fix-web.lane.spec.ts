import { test, expect, type Page } from '@playwright/test';
import type { BridgeTheme, RadioBridgeState } from '../src/bridge.generated';

/**
 * fix-web lane: the reading-surface and radio fixes from the round-4 reviews.
 *
 * Reading surface: no second progress indicator, first-frame veil until the CFI restore settles,
 * paper fades at the top / bottom edge, quiet scrollbar thumb, 「正在读」条 hidden in Zen, its
 * transition on the v2.5 tokens, role="timer" on the sleep readout, wrapping hint, and no
 * highlight rebuild when the host repeats the same sentence once a second (sleep timer).
 *
 * Radio page: Ctrl+K opens the palette, one back pill at a time, a labelled sidebar pill, a Ctrl
 * keycap instead of ⌘, and an idle fade that never turns #top-bar into a backdrop root.
 */

const READER_THEME: BridgeTheme = {
  id: 'forest',
  paper: '#F8FCFF',
  text: '#1A324C',
  accent: '#1F66A6',
  font: '"LXGW WenKai","Source Han Serif SC","Songti SC","Noto Serif CJK SC",serif',
  font_size: 19,
  line_height: 1.85,
  width: 680,
  reduced_motion: true,
  warm_filter: false,
  locale: 'zh-CN',
  focus_mode: false,
  book_title: '微光阅读',
  book_style: true,
};

const SENTENCE = '今天有些疲惫。';

let readerSeq = 1;
async function readerCommand(page: Page, value: Record<string, unknown>) {
  const request_id = ++readerSeq;
  await page.evaluate(
    ([payload, id]) => (window as any).glowReceive({ version: 1, session: 'fix-web', request_id: id, ...(payload as object) }),
    [value, request_id] as const,
  );
}

async function openBook(page: Page, focusMode = false, reducedMotion = true) {
  await page.goto('/index.html?session=fix-web');
  await expect.poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready'))).toBeTruthy();
  await readerCommand(page, {
    kind: 'open',
    url: '/book.epub',
    theme: { ...READER_THEME, focus_mode: focusMode, reduced_motion: reducedMotion },
    mode: 'scrolled',
  });
  await expect.poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened'))).toBeTruthy();
}

function radioState(overrides: Partial<RadioBridgeState> = {}): RadioBridgeState {
  return {
    locale: 'zh-CN',
    reduced_motion: true,
    font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
    playing: true,
    paused: false,
    tuning: false,
    connecting: false,
    fallback_offline: false,
    host_speaking: false,
    station_id: 'night-rain',
    station_name: '雨夜书房 FM',
    frequency_mhz: 98.6,
    now_playing_title: '雨声白噪音与远雷',
    current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。',
    source_hint: '本地声景合成',
    lamp_color: 'amber',
    lamp_mode: 'audio',
    volume: 0.72,
    pure_glow: false,
    sidebar_hidden: false,
    can_back_to_reader: true,
    dim_factor: 0.15,
    visual: {
      scene: 'rain_glass',
      backdrop_mode: 'pure',
      mood_preset: 'balanced',
      intensity: 0.68,
      mist: 0.42,
      refraction: 0.58,
      reactivity: 0.55,
      camera_motion: 0.45,
      glass_opacity: 0.52,
    },
    visual_slots: [],
    custom_bg_is_video: false,
    ...overrides,
  };
}

const RADIO_SESSION = 'fix-web-radio';
let radioSeq = 1;
async function radioSend(page: Page, command: object) {
  const request_id = ++radioSeq;
  await page.evaluate(
    ({ session, request_id, command }) => (window as any).glowRadioReceive({ version: 1, session, request_id, ...command }),
    { session: RADIO_SESSION, request_id, command },
  );
}

async function openRadio(page: Page, overrides: Partial<RadioBridgeState> = {}) {
  await page.goto(`/radio.html?session=${RADIO_SESSION}`);
  await expect
    .poll(() =>
      page.evaluate(() => ((window as any).__glowRadioEvents ?? []).map((e: any) => (e.kind === 'action' ? e.action : e.kind))),
    )
    .toContain('ready');
  await radioSend(page, { kind: 'sync_state', state_rev: 1, state: radioState(overrides) });
  await expect(page.locator('#station-name')).toHaveText('雨夜书房 FM');
}

test('reading surface: one progress indicator, veiled first frame, paper edge fades, quiet scrollbar', async ({ page }) => {
  await openBook(page);

  // The whole-book progress lives in the host footer only (DESIGN §1.2 / AGENTS §5.2).
  await expect(page.locator('progress')).toHaveCount(0);
  await expect(page.locator('#reading-progress')).toHaveCount(0);

  // The veil is lifted once the restore has settled, and it really hides the surface while it is on.
  await expect(page.locator('#reader')).toHaveAttribute('data-boot', 'no');
  await page.evaluate(() => ((document.querySelector('#reader') as HTMLElement).dataset.boot = 'yes'));
  await expect(page.locator('#reader')).toBeHidden();
  await page.evaluate(() => ((document.querySelector('#reader') as HTMLElement).dataset.boot = 'no'));
  await expect(page.locator('#reader')).toBeVisible();

  // 12px paper fades at the top and bottom edge, so a line scrolled against the host bars dims
  // into the paper instead of being cut through its glyphs.
  const fades = await page.evaluate(() => {
    const before = getComputedStyle(document.body, '::before');
    const after = getComputedStyle(document.body, '::after');
    return {
      topHeight: before.blockSize,
      bottomHeight: after.blockSize,
      topPosition: before.position,
      bottomPosition: after.position,
    };
  });
  expect(fades.topPosition).toBe('fixed');
  expect(fades.bottomPosition).toBe('fixed');
  expect(parseFloat(fades.topHeight)).toBe(12);
  expect(parseFloat(fades.bottomHeight)).toBe(12);

  // The scrollbar thumb is an ink wash, not the accent, and the native arrow buttons are gone.
  const thumb = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--sb-thumb'));
  expect(thumb).toContain('color-mix');
  expect(thumb).toContain('22%');
  const css = await page.evaluate(() =>
    Array.from(document.styleSheets)
      .flatMap((sheet) => Array.from(sheet.cssRules))
      .map((rule) => rule.cssText)
      .join('\n'),
  );
  expect(css).toContain('::-webkit-scrollbar-button');

  // Every paragraph is indented, the opening one included (one indent convention per section).
  const indents = await page.evaluate(() => {
    const doc = document.querySelector('iframe')!.contentDocument!;
    return Array.from(doc.querySelectorAll('p'))
      .slice(0, 4)
      .map((p) => getComputedStyle(p).textIndent);
  });
  expect(indents.length).toBeGreaterThan(0);
  const em = 19; // READER_THEME.font_size
  for (const indent of indents) expect(Math.round(parseFloat(indent))).toBe(2 * em);
});

test('「正在读」条: hidden in Zen, v2.5 tokens, timer role, wrapping hint, no rebuild on a repeated sentence', async ({ page }) => {
  // Motion on: the reduced-motion theme switches every transition off, and this test reads the
  // transition tokens.
  await openBook(page, false, false);

  await readerCommand(page, {
    kind: 'tts_highlight',
    text: SENTENCE,
    chapter: '第一章 窗边',
    index: 1,
    total: 111,
    state: 'playing',
    rate: 1,
    hint: '有一句没能合成，已跳过，继续往下读；下一句正在准备，请稍候。',
    sleep_remaining_secs: 90,
  });
  await expect(page.locator('#tts-bar')).toBeVisible();

  // Enter / exit follow the v2.5 token table (100ms out, 140ms in), not a hardcoded 180ms.
  const durations = await page.evaluate(() => {
    const bar = document.querySelector('#tts-bar') as HTMLElement;
    bar.classList.remove('is-visible');
    const out = getComputedStyle(bar).transitionDuration;
    bar.classList.add('is-visible');
    const into = getComputedStyle(bar).transitionDuration;
    return { out, into };
  });
  expect(durations.out).toContain('0.1s');
  expect(durations.into).toContain('0.14s');

  // The sleep readout is a timer, and the hint may wrap instead of being clipped at 26ch.
  await expect(page.locator('#tts-bar-sleep')).toHaveAttribute('role', 'timer');
  const hint = await page.evaluate(() => {
    const el = document.querySelector('#tts-bar-hint') as HTMLElement;
    const style = getComputedStyle(el);
    // 26ch in this font, the width the hint used to be capped at.
    const probe = document.createElement('span');
    probe.style.cssText = 'position:absolute;visibility:hidden;white-space:nowrap;font:inherit';
    probe.textContent = '0'.repeat(26);
    el.parentElement!.appendChild(probe);
    const old26ch = probe.getBoundingClientRect().width;
    probe.remove();
    return {
      whiteSpace: style.whiteSpace,
      maxWidth: style.maxWidth,
      text: el.textContent ?? '',
      clipped: el.scrollWidth > el.clientWidth + 1,
      old26ch,
    };
  });
  expect(hint.whiteSpace).toBe('normal');
  expect(hint.text.length).toBeGreaterThan(20);
  // 44ch, not the old 26ch that clipped a ~36ch Chinese hint.
  expect(parseFloat(hint.maxWidth.replace('min(', ''))).toBeGreaterThan(hint.old26ch * 1.4);
  expect(hint.clipped, 'the hint must wrap instead of being clipped').toBe(false);

  // Sleep timer on: the host repeats the same sentence every second with a new remaining time.
  // The highlight must not be rebuilt (same SVG node), only the readout may change.
  await page.evaluate(() => {
    const mark = document.querySelector('g.glow-tts-active');
    (window as any).__ttsMark = mark;
  });
  expect(await page.evaluate(() => Boolean((window as any).__ttsMark))).toBe(true);
  await readerCommand(page, {
    kind: 'tts_highlight',
    text: SENTENCE,
    chapter: '第一章 窗边',
    index: 1,
    total: 111,
    state: 'playing',
    rate: 1,
    sleep_remaining_secs: 89,
  });
  await expect(page.locator('#tts-bar-sleep')).toHaveText('01:29');
  const sameNode = await page.evaluate(() => document.querySelector('g.glow-tts-active') === (window as any).__ttsMark);
  expect(sameNode, 'an unchanged sentence must not rebuild the highlight').toBe(true);

  // Zen focus mode keeps only the text and the single progress: the bar is gone.
  await readerCommand(page, { kind: 'configure', theme: { ...READER_THEME, focus_mode: true }, mode: 'scrolled' });
  await expect(page.locator('html')).toHaveAttribute('data-focus', 'yes');
  await expect(page.locator('#tts-bar')).toBeHidden();
});

test('radio page: Ctrl+K, one back pill, labelled sidebar pill, Ctrl keycap, idle fade without a backdrop root', async ({ page }) => {
  await openRadio(page);

  // Ctrl+K opens the command palette from the radio page (DESIGN §1 keyboard reachability).
  await page.keyboard.press('Control+k');
  await expect
    .poll(() =>
      page.evaluate(() =>
        ((window as any).__glowRadioEvents ?? []).filter((e: any) => e.kind === 'action').map((e: any) => e.action),
      ),
    )
    .toContain('open_palette');

  // With a book open the primary back goes to the reader; the shelf pill is not shown next to it.
  await expect(page.locator('#btn-back-reader')).toBeVisible();
  await expect(page.locator('#btn-back-shelf')).toBeHidden();
  await radioSend(page, { kind: 'sync_state', state_rev: 2, state: radioState({ can_back_to_reader: false }) });
  await expect(page.locator('#btn-back-shelf')).toBeVisible();
  await expect(page.locator('#btn-back-reader')).toBeHidden();

  // The sidebar pill carries its label on screen and the accessible name contains it.
  const sidebar = await page.evaluate(() => {
    const btn = document.querySelector('#btn-toggle-sidebar') as HTMLElement;
    return {
      label: btn.querySelector('.btn-text')?.textContent ?? '',
      aria: btn.getAttribute('aria-label') ?? '',
      width: btn.getBoundingClientRect().width,
      height: btn.getBoundingClientRect().height,
    };
  });
  expect(sidebar.label.length).toBeGreaterThan(0);
  expect(sidebar.aria).toBe(sidebar.label);
  // A pill, not a circle.
  expect(sidebar.width).toBeGreaterThan(sidebar.height);

  // No macOS glyph on a Windows build: the palette button is an icon whose name and title carry the
  // real shortcut.
  await expect(page.locator('#btn-palette svg')).toHaveCount(1);
  await expect(page.locator('#btn-palette .tool-keycap')).toHaveCount(0);
  const palettePath = await page.evaluate(
    () => document.querySelector('#btn-palette svg path')?.getAttribute('d') ?? '',
  );
  expect(palettePath).not.toContain('a3 3 0 1 0 3-3');
  await expect(page.locator('#btn-palette')).toHaveAttribute('title', /Ctrl\+K/);
  await expect(page.locator('#btn-palette')).toHaveAttribute('aria-label', /Ctrl\+K/);

  // Idle fade: #top-bar must stay at opacity 1 (a backdrop root would kill the glass below it).
  await page.evaluate(() => ((document.documentElement as HTMLElement).dataset.topIdle = 'true'));
  await expect
    .poll(() => page.evaluate(() => getComputedStyle(document.querySelector('#top-bar')!).opacity))
    .toBe('1');
  await expect
    .poll(() => page.evaluate(() => getComputedStyle(document.querySelector('#btn-freeze .btn-text')!).opacity))
    .toBe('0.8');

  // The stage column keeps the toolbar's width, so the lyric card is centred on one basis.
  const columns = await page.evaluate(() => getComputedStyle(document.querySelector('#stage-shell')!).gridTemplateColumns);
  expect(columns.split(' ').length).toBe(2);
  expect(parseFloat(columns.split(' ')[1])).toBeGreaterThanOrEqual(84);
});
