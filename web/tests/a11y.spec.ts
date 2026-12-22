import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import type { BridgeTheme, RadioBridgeState, RadioStationSummary } from '../src/bridge.generated';

/**
 * axe-core accessibility gate for the two WebView surfaces.
 *
 * Scope: the reading surface after a real EPUB is open (the state a reader actually sits in) and
 * the radio page after the host pushed stations, state and activation. Rules are limited to the
 * WCAG 2.0/2.1 A+AA tags that Playwright's own accessibility guide uses, plus the `wcag22aa` tag:
 * in axe-core 4.14 the only WCAG 2.2 A&AA rule is `target-size`, and it ships disabled by default,
 * so it is switched on explicitly here instead of being silently skipped.
 *
 * axe never looks at hidden regions, and this surface keeps its densest controls in popovers and
 * hidden bars. The reading-surface gate therefore walks real states (micro-ink bar, footnote card,
 * jump-back bar, focus toolbars, margin marks) and scans each one after it is activated.
 *
 * Blocking policy: every `critical` / `serious` violation must be zero. Remaining violations
 * (`moderate` / `minor`) must each be listed in ACCEPTED_NON_BLOCKING with a written reason,
 * otherwise the suite fails — an undocumented violation is treated as a new defect. `incomplete`
 * items are printed as their own table for human review; they are never counted as a pass.
 *
 * Automated scanning cannot prove conformance; see docs/lanes/web-quality.md for what this gate
 * does and does not cover.
 */

const WCAG_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const BLOCKING_IMPACTS = ['critical', 'serious'];

type Violation = { rule: string; impact: string; help: string; targets: string[]; nodes: string[] };

/**
 * Rules switched off for a documented reason. Every entry is a real defect that this lane is not
 * allowed to fix (it owns tests and gates only); each one names the offending selector, the fix,
 * the owning lane and when the entry must be deleted.
 */
const DISABLED_RULES: { id: string; reason: string }[] = [
  // Both round-3 serious findings are fixed and the rules are enabled again:
  //  - `scrollable-region-focusable` on `.epub-container` — reader lane added tabindex=0,
  //    role="region" and a localized accessible name.
  //  - `aria-prohibited-attr` on `label.vol-icon-label` — radio lane dropped the aria-label
  //    that ui.ts wrote onto a <label>.
];

/**
 * Non-blocking violations that are knowingly accepted. `target` is a substring match against the
 * axe node target, so an accepted finding cannot silently grow to other elements.
 */
const ACCEPTED_NON_BLOCKING: { rule: string; target?: string; reason: string }[] = [];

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
  book_style: false,
};

const RADIO_SESSION = 'pw-a11y-radio';

function radioStations(baseURL: string): RadioStationSummary[] {
  return [
    {
      id: 'night-rain',
      frequency_mhz: 98.6,
      name: '雨夜书房 FM',
      subtitle: '窗外细雨与台灯暖光',
      mood_line: '窗外雨声细密，桌灯刚好照亮手边那一页。',
      kind: 'soundscape',
      badge_label: '雨声',
      scene_url: `${baseURL}/assets/scene-night.png`,
      suggested_lamp: 'amber',
      default_scene: 'rain_glass',
      is_favorite: false,
      is_custom: false,
      tags: ['雨声', '深夜'],
    },
  ];
}

function radioState(): RadioBridgeState {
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
      backdrop_mode: 'station',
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
  };
}

async function openBook(page: Page): Promise<void> {
  await page.goto('/index.html?session=a11y');
  await expect
    .poll(() => page.evaluate(() => ((window as any).__events ?? []).some((event: any) => event.kind === 'ready')), {
      timeout: 20000,
    })
    .toBe(true);
  await page.evaluate((command) => (window as any).glowReceive(command), {
    version: 1,
    session: 'a11y',
    request_id: 1,
    kind: 'open',
    url: '/book.epub',
    theme: READER_THEME,
    mode: 'scrolled',
  });
  // `opened` is emitted after the first location capture, which can take several seconds on a
  // loaded machine, so the poll gets a generous budget instead of the 5s default.
  await expect
    .poll(() => page.evaluate(() => ((window as any).__events ?? []).some((event: any) => event.kind === 'opened')), {
      timeout: 30000,
    })
    .toBe(true);
  const frame = page.frames().find((candidate) => candidate.parentFrame() !== null);
  expect(frame, 'the opened book must expose a chapter iframe').toBeTruthy();
  await expect(frame!.locator('body')).toContainText('今天有些疲惫');
}

async function openRadio(page: Page, baseURL: string): Promise<void> {
  await page.goto(`/radio.html?session=${RADIO_SESSION}`);
  await expect
    .poll(() =>
      page.evaluate(() => ((window as any).__glowRadioEvents ?? []).map((event: any) => (event.kind === 'action' ? event.action : event.kind))),
    )
    .toContain('ready');
  const send = (requestId: number, command: object) =>
    page.evaluate(
      ({ session, requestId, command }) => (window as any).glowRadioReceive({ version: 1, session, request_id: requestId, ...command }),
      { session: RADIO_SESSION, requestId, command },
    );
  await send(1, { kind: 'sync_stations', stations: radioStations(baseURL) });
  await send(2, { kind: 'sync_state', state_rev: 1, state: radioState() });
  await send(3, { kind: 'set_active', active: true });
  await expect(page.locator('#station-name')).toHaveText('雨夜书房 FM');
  await expect(page.locator('#lyric-line')).toHaveText('窗外雨声细密，桌灯刚好照亮手边那一页。');
}

async function scan(page: Page, name: string) {
  // `options()` overrides `withTags()` wholesale, so the tag list has to live inside runOnly.
  const rules: Record<string, { enabled: boolean }> = { 'target-size': { enabled: true } };
  for (const rule of DISABLED_RULES) {
    rules[rule.id] = { enabled: false };
    console.log(`[a11y] ${name}: rule disabled — ${rule.id}: ${rule.reason}`);
  }
  const builder = new AxeBuilder({ page }).options({
    runOnly: { type: 'tag', values: WCAG_TAGS },
    rules,
  });
  const results = await builder.analyze();
  await test.info().attach(`axe-${name}`, {
    body: JSON.stringify(results, null, 2),
    contentType: 'application/json',
  });
  return results;
}

/**
 * epub.js renders each chapter into an iframe created with `sandbox="allow-same-origin"`, so no
 * script can run inside it and axe never reaches the book text on its own. The parent document can
 * still read that document, so the chapter body is scanned from here with the axe instance the
 * previous `scan()` injected. Call it after `scan()`.
 */
async function scanChapterFrame(page: Page, name: string) {
  const rules: Record<string, { enabled: boolean }> = { 'target-size': { enabled: true } };
  for (const rule of DISABLED_RULES) rules[rule.id] = { enabled: false };
  const results = await page.evaluate(
    async ({ tags, rules }) => {
      const frame = document.querySelector('#reader iframe') as HTMLIFrameElement | null;
      const doc = frame?.contentDocument;
      const axe = (window as any).axe;
      if (!doc?.body || !axe) return null;
      return await axe.run({ include: [doc.body] }, { runOnly: { type: 'tag', values: tags }, rules });
    },
    { tags: WCAG_TAGS, rules },
  );
  if (!results) return null;
  await test.info().attach(`axe-frame-${name}`, {
    body: JSON.stringify(results, null, 2),
    contentType: 'application/json',
  });
  return results as Awaited<ReturnType<typeof scan>>;
}

/** Number of nodes axe actually evaluated, so an empty scan can never pass silently. */
function evaluatedNodeCount(results: Awaited<ReturnType<typeof scan>>): number {
  return [...results.violations, ...results.passes, ...results.incomplete].reduce((sum, rule) => sum + rule.nodes.length, 0);
}

/** Every rule id axe actually evaluated, so a gate can prove that a rule was not skipped. */
function evaluatedRuleIds(results: Awaited<ReturnType<typeof scan>>): Set<string> {
  return new Set(
    [...results.violations, ...results.passes, ...results.incomplete, ...results.inapplicable].map((rule) => rule.id),
  );
}

/** `incomplete` needs a human decision, so it gets its own table and never counts as a pass. */
function printIncompleteTable(results: Awaited<ReturnType<typeof scan>>, surface: string): void {
  const rows = results.incomplete.flatMap((rule) =>
    rule.nodes.map((node) => ({
      rule: rule.id,
      impact: rule.impact ?? 'unknown',
      target: node.target.map((part) => (Array.isArray(part) ? part.join(' ') : part)).join(' '),
      why: (node.any[0]?.message ?? rule.help).replace(/\s+/g, ' ').trim(),
    })),
  );
  console.log(`[a11y] ${surface}: INCOMPLETE table — ${rows.length} item(s) need human review and are NOT a pass`);
  console.log(`[a11y] ${surface}: | rule | impact | target | why |`);
  if (!rows.length) {
    console.log(`[a11y] ${surface}: | (none) | | | |`);
    return;
  }
  for (const row of rows) {
    console.log(`[a11y] ${surface}: | ${row.rule} | ${row.impact} | ${row.target} | ${row.why} |`);
  }
}

function describeViolations(results: Awaited<ReturnType<typeof scan>>): Violation[] {
  return results.violations.map((violation) => ({
    rule: violation.id,
    impact: violation.impact ?? 'unknown',
    help: violation.help,
    targets: violation.nodes.map((node) => node.target.join(' ')),
    nodes: violation.nodes.map((node) => `${node.target.join(' ')} :: ${node.failureSummary?.replace(/\s+/g, ' ').trim() ?? ''}`),
  }));
}

function assertGate(results: Awaited<ReturnType<typeof scan>>, surface: string): void {
  const violations = describeViolations(results);
  // Reported, never gated on their own: axe cannot decide `incomplete` items automatically
  // (animated canvas backdrops, blend layers, …). Everything is attached above for review.
  for (const violation of violations) {
    for (const node of violation.nodes) {
      console.log(`[a11y] ${surface}: ${violation.impact} ${violation.rule} — ${node}`);
    }
  }
  console.log(`[a11y] ${surface}: ${violations.length} violation(s), ${results.passes.length} passing rule checks`);
  printIncompleteTable(results, surface);
  const blocking = violations.filter((violation) => BLOCKING_IMPACTS.includes(violation.impact));
  expect(blocking, `${surface}: critical/serious axe violations must be zero`).toEqual([]);

  const undocumented = violations
    .filter((violation) => !BLOCKING_IMPACTS.includes(violation.impact))
    .filter(
      (violation) =>
        !ACCEPTED_NON_BLOCKING.some(
          (accepted) =>
            accepted.rule === violation.rule &&
            (accepted.target === undefined || violation.targets.some((target) => target.includes(accepted.target!))),
        ),
    );
  expect(
    undocumented,
    `${surface}: non-blocking axe violations must be listed in ACCEPTED_NON_BLOCKING with a reason`,
  ).toEqual([]);
}

test('reading surface with an open book has no blocking axe violations', async ({ page }) => {
  await openBook(page);
  const results = await scan(page, 'reader');
  assertGate(results, 'reading surface');
  expect(evaluatedRuleIds(results), 'the WCAG 2.2 target-size rule must actually run').toContain('target-size');

  // The chapter iframe is sandboxed, so it gets its own scan driven from the parent document.
  const frameResults = await scanChapterFrame(page, 'reader');
  expect(frameResults, 'the chapter iframe must be readable from the parent document').toBeTruthy();
  assertGate(frameResults!, 'chapter iframe');
  expect(evaluatedNodeCount(frameResults!), 'axe must have evaluated the book text inside the iframe').toBeGreaterThan(0);
});

/** Select the first paragraph the way a pointer does, so the micro-ink bar opens. */
async function selectFirstParagraph(page: Page): Promise<void> {
  const frame = page.frames().find((candidate) => candidate.parentFrame() !== null)!;
  await frame.evaluate(() => {
    const p = document.querySelector('p')!;
    const range = document.createRange();
    range.selectNodeContents(p);
    const sel = getSelection()!;
    sel.removeAllRanges();
    sel.addRange(range);
    p.dispatchEvent(new MouseEvent('mouseup', { bubbles: true }));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
}

/**
 * axe never tests hidden regions, and this surface keeps its densest controls in a popover, a
 * popover card and hidden bars. Every state is activated first and scanned afterwards, so the
 * hidden layers can no longer hide a violation. The native drawers live in the Rust shell and are
 * out of this WebView's reach; the page-margin marker layer is scanned in their place.
 */
test('state-driven axe scan over every hidden reading-surface layer', async ({ page }) => {
  // Twelve axe runs (six states x parent + chapter iframe) on top of opening the book.
  test.setTimeout(240000);
  await openBook(page);
  const scanned: string[] = [];
  const scanState = async (name: string) => {
    const results = await scan(page, name);
    assertGate(results, `state ${name}`);
    const frameResults = await scanChapterFrame(page, name);
    expect(frameResults, `state ${name}: the chapter iframe must be readable from the parent document`).toBeTruthy();
    assertGate(frameResults!, `state ${name} chapter iframe`);
    expect(evaluatedNodeCount(frameResults!), `state ${name}: the book text must be scanned`).toBeGreaterThan(0);
    scanned.push(name);
  };
  const send = (requestId: number, command: object) =>
    page.evaluate(({ requestId, command }) => (window as any).glowReceive({ version: 1, session: 'a11y', request_id: requestId, ...command }), {
      requestId,
      command,
    });

  // 1. Micro-ink bar (popover="manual").
  await selectFirstParagraph(page);
  await scanState('selection-pill');

  // 2. Page-margin markers for a persisted highlight.
  const selection = await page.evaluate(() => ((window as any).__events ?? []).filter((e: any) => e.kind === 'selection').at(-1));
  expect(selection?.cfi, 'a selection must have been reported to the host').toBeTruthy();
  await send(2, { kind: 'highlight', highlight: { id: 'a11y-state', cfi: selection.cfi, text: selection.text, color: 'amber' } });
  await expect(page.locator('#margin-markers .margin-mark')).toHaveCount(1);
  await scanState('margin-markers');

  // 3. Offline footnote card (popover="manual"). The button is aria-disabled for a word the
  // offline glossary does not know, but it still opens the "not in the glossary" card.
  await page.locator('#footnote-btn').click({ force: true });
  await expect(page.locator('#footnote-card')).toBeVisible();
  await scanState('footnote-card');
  await page.keyboard.press('Escape');
  await expect(page.locator('#footnote-card')).toBeHidden();

  // 4. Jump-back bar (hidden until a jump).
  const entries = await page.evaluate(() => (window as any).__events.find((e: any) => e.kind === 'toc').entries);
  await send(3, { kind: 'locate', href: entries.at(-1).href });
  await expect(page.locator('#jump-back')).toBeVisible();
  await scanState('jump-back');

  // 5. 「正在读」条 (hidden until the host pushes a tts_highlight). It is the largest control
  // cluster on the reading surface and used to sit outside every axe run because axe skips
  // hidden regions; it is now scanned in its real listening state (sleep timer + hint visible).
  await send(5, {
    kind: 'tts_highlight',
    text: '今天有些疲惫。',
    chapter: '第一章 窗边',
    index: 1,
    total: 111,
    state: 'playing',
    rate: 1.25,
    hint: '有一句没能合成，已跳过，继续往下读。',
    sleep_remaining_secs: 90,
  });
  await expect(page.locator('#tts-bar')).toBeVisible();
  await expect(page.locator('#tts-bar-sleep')).toBeVisible();
  await scanState('tts-bar');

  // 6. Focus-mode toolbars (hidden + inert until Zen). The tts bar is display:none in Zen, so it
  // is deliberately not part of this state.
  await send(6, { kind: 'configure', theme: { ...READER_THEME, focus_mode: true }, mode: 'scrolled' });
  await expect(page.locator('#zen-bar')).toBeVisible();
  await expect(page.locator('#zen-bottom-bar')).toBeVisible();
  await expect(page.locator('#tts-bar')).toBeHidden();
  await scanState('zen-bars');

  expect(scanned).toEqual(['selection-pill', 'margin-markers', 'footnote-card', 'jump-back', 'tts-bar', 'zen-bars']);
});

test('radio page has no blocking axe violations', async ({ page, baseURL }) => {
  await openRadio(page, baseURL!);
  assertGate(await scan(page, 'radio'), 'radio page');
});
