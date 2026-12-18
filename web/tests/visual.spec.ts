import { expect, test, type Page } from '@playwright/test';
import type { BridgeTheme, RadioBridgeState, RadioStationSummary } from '../src/bridge.generated';

/**
 * Visual regression baselines for the WebView surfaces.
 *
 * Determinism contract (every knob is pinned here, not inherited from defaults):
 *   - viewport + deviceScaleFactor come from the `visual` project in playwright.config.ts;
 *   - the reader opens with `reduced_motion: true`, a pinned font stack and no `font_url`;
 *   - the radio opens with `renderScale=1` (governor off), `reduced_motion: true` and a fixed
 *     `Date` so the top-bar clock cannot drift between runs;
 *   - every assertion passes `animations: 'disabled'`, `caret: 'hide'`, `scale: 'css'`,
 *     `threshold: 0.1` and `maxDiffPixelRatio: 0.01`.
 *
 * Baselines are machine-specific by design (Playwright documents that rendering depends on OS,
 * browser build, hardware and power state). Regenerate them on the same environment with
 * `npx playwright test --project=visual --update-snapshots` and review the PNG diff.
 */

const SCREENSHOT_OPTIONS = {
  animations: 'disabled',
  caret: 'hide',
  scale: 'css',
  threshold: 0.1,
  maxDiffPixelRatio: 0.01,
} as const;

/**
 * Pinned reading font. "Noto Serif SC" is installed on the baseline machine, so the stack resolves
 * to a concrete face instead of depending on whichever `serif` fallback the OS picks; the rest of
 * the stack mirrors the reader default. No `font_url` is sent, so no webfont can arrive late.
 */
const PINNED_FONT = '"Noto Serif SC","Noto Serif CJK SC","Songti SC",serif';

/**
 * Reading spaces from DESIGN.md §2.1: one classic light space, one dark space and one of the six
 * watercolor spaces (`is_scenic_space_id` in crates/desktop/src/app/theme_meta.rs).
 * The WebView bridge carries paper / text / accent only; muted and scrollbar colors are derived
 * by the reader itself.
 */
const READER_SPACES = [
  { id: 'paper', paper: '#FFFCF6', text: '#2E2B27', accent: '#8A5E3B' },
  { id: 'night', paper: '#192825', text: '#E8EFEA', accent: '#6BC29E' },
  { id: 'spirited', paper: '#FFF9F5', text: '#3B2427', accent: '#A8443C' },
] as const;

/**
 * Main-frame freeze sheet. The reader shell allows inline styles (CSP `style-src 'unsafe-inline'`),
 * so this is injected directly; the EPUB iframes are left to Playwright's `animations: 'disabled'`.
 * `#reading-progress` is hidden because its width tracks the reported CFI progress, which can
 * settle a fraction of a percent apart between runs.
 */
const READER_FREEZE_CSS = `
*, *::before, *::after { animation: none !important; transition: none !important; caret-color: transparent !important; }
#reading-progress { visibility: hidden !important; }
`;

const RADIO_SESSION = 'pw-visual-radio';

function readerTheme(space: (typeof READER_SPACES)[number], bookStyle: boolean): BridgeTheme {
  return {
    id: space.id,
    paper: space.paper,
    text: space.text,
    accent: space.accent,
    font: PINNED_FONT,
    font_size: 19,
    line_height: 1.85,
    width: 680,
    reduced_motion: true,
    warm_filter: false,
    locale: 'zh-CN',
    focus_mode: false,
    book_title: '微光阅读',
    book_style: bookStyle,
  };
}

async function settle(page: Page): Promise<void> {
  await page.waitForFunction(() => {
    const docs: Document[] = [document];
    for (const iframe of document.querySelectorAll('iframe')) {
      try {
        if (iframe.contentDocument) docs.push(iframe.contentDocument);
      } catch {
        // Detached or inaccessible frame: nothing to wait for.
      }
    }
    return docs.every((doc) => !doc.fonts || doc.fonts.status !== 'loading');
  });
  // Two frames so the last layout and paint land before the screenshot is taken.
  await page.evaluate(() => new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
}

async function openBook(page: Page, theme: BridgeTheme): Promise<void> {
  await page.goto('/index.html?session=visual');
  await expect
    .poll(() => page.evaluate(() => ((window as any).__events ?? []).some((event: any) => event.kind === 'ready')), {
      timeout: 20000,
    })
    .toBe(true);
  await page.evaluate((command) => (window as any).glowReceive(command), {
    version: 1,
    session: 'visual',
    request_id: 1,
    kind: 'open',
    url: '/book.epub',
    theme,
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
  await expect(page.locator('#status')).toHaveText('');
  await page.addStyleTag({ content: READER_FREEZE_CSS });
  await settle(page);
}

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

function radioState(scene: string): RadioBridgeState {
  return {
    locale: 'zh-CN',
    // Reduced motion freezes the stage after one frame, which is what makes the shader output
    // reproducible under software GL.
    reduced_motion: true,
    font_family: '"Noto Serif SC", "Microsoft YaHei UI", sans-serif',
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
      scene,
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

async function openRadio(page: Page, baseURL: string, scene: string): Promise<void> {
  // The top-bar clock reads `new Date()`; pinning it keeps the baseline stable across minutes.
  await page.clock.setFixedTime(new Date('2026-01-01T21:30:00Z'));
  // renderScale=1 disables the resolution governor, particleDensity pins the point-cloud budget.
  await page.goto(`/radio.html?session=${RADIO_SESSION}&renderScale=1&particleDensity=0.35`);
  await expect
    .poll(() =>
      page.evaluate(() => ((window as any).__glowRadioEvents ?? []).map((event: any) => (event.kind === 'action' ? event.action : event.kind))),
    { timeout: 30000 },
    )
    .toContain('ready');

  const send = (requestId: number, command: object) =>
    page.evaluate(
      ({ session, requestId, command }) => (window as any).glowRadioReceive({ version: 1, session, request_id: requestId, ...command }),
      { session: RADIO_SESSION, requestId, command },
    );
  await send(1, { kind: 'sync_stations', stations: radioStations(baseURL) });
  await send(2, { kind: 'sync_state', state_rev: 1, state: radioState(scene) });
  await send(3, { kind: 'set_active', active: true });

  // The first-entry ritual hint auto-dismisses after 5s; dismiss it explicitly instead.
  await page.evaluate(() => document.getElementById('btn-dismiss-entry-hint')?.click());
  await expect(page.locator('#entry-ritual-hint')).toBeHidden();

  await page.waitForFunction(
    (expectedScene) => {
      const debug = (window as any).__glowRadioDebug?.();
      return Boolean(
        debug &&
          debug.scene === expectedScene &&
          debug.active &&
          debug.timeDelta === 0 &&
          debug.compileOk &&
          debug.linkOk &&
          debug.glError === 0 &&
          debug.backdropKind === 'station_image',
      );
    },
    scene,
  );
  // The top bar converges after 4s of idle input; wait for that resting state.
  await expect.poll(() => page.evaluate(() => document.documentElement.dataset.topIdle)).toBe('true');
  await settle(page);
}

for (const space of READER_SPACES) {
  for (const bookStyle of [true, false]) {
    const suffix = bookStyle ? 'on' : 'off';
    test(`reader ${space.id} with book_style ${suffix} matches the baseline`, async ({ page }) => {
      await openBook(page, readerTheme(space, bookStyle));
      await expect(page).toHaveScreenshot(`reader-${space.id}-book-style-${suffix}.png`, SCREENSHOT_OPTIONS);
    });
  }
}

for (const scene of ['rain_glass', 'aurora_veil']) {
  test(`radio ${scene} matches the baseline`, async ({ page, baseURL }) => {
    await openRadio(page, baseURL!, scene);
    await expect(page).toHaveScreenshot(`radio-${scene}.png`, SCREENSHOT_OPTIONS);
  });
}
