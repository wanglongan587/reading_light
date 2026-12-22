import { expect, test, type Page } from '@playwright/test';
import { mkdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * Lane `typo`: the reading surface and the radio stage must render with the embedded fonts
 * (assets/fonts) on every machine, and the body copy must carry the typographic discipline from
 * docs/research/round3/R08-typography-font-engineering.md.
 *
 * The static test server does not serve /fonts/ yet (see docs/lanes/typo.md, "需要别人配合"), so
 * this spec fulfils those requests from assets/fonts itself — the same bytes the desktop shell
 * serves from its custom protocol.
 *
 * GLOW_TYPO_SHOTS=<dir>  also writes page screenshots into <dir>.
 * GLOW_TYPO_BEFORE=yes   captures the pre-change surface (run against a build without this lane's
 *                        changes) and skips the assertions.
 */
const FONT_DIR = fileURLToPath(new URL('../../assets/fonts/', import.meta.url));
const FONT_FILES = [
  'LXGWWenKaiLite-Regular.ttf',
  'LXGWWenKaiLite-Medium.ttf',
  'Newsreader16pt-Regular.ttf',
  'Newsreader16pt-Medium.ttf',
];
const SHOT_DIR = process.env.GLOW_TYPO_SHOTS?.trim();
const BEFORE = process.env.GLOW_TYPO_BEFORE === 'yes';
const SAMPLE = '微光阅读 Glow';
// The stack the desktop shell sends by default (crates/core/src/model.rs).
const HOST_FONT =
  'LXGW WenKai, Source Han Serif SC, Noto Serif SC, STZhongsong, FangSong, Songti SC, Noto Serif CJK SC, serif';
const theme = {
  paper: '#FAF6EA',
  text: '#353E35',
  accent: '#536A49',
  font: HOST_FONT,
  font_size: 19,
  line_height: 1.85,
  width: 680,
  reduced_motion: true,
};

async function serveFonts(page: Page) {
  await page.route('**/fonts/*.ttf', async (route) => {
    const url = new URL(route.request().url());
    const name = url.pathname.split('/').pop() ?? '';
    if (!FONT_FILES.includes(name)) {
      await route.fulfill({ status: 404, contentType: 'text/plain', body: 'no such font' });
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: 'font/ttf',
      headers: { 'Access-Control-Allow-Origin': url.origin, 'Cache-Control': 'no-store' },
      body: await readFile(path.join(FONT_DIR, name)),
    });
  });
}

async function shoot(page: Page, name: string) {
  if (!SHOT_DIR) return;
  await mkdir(SHOT_DIR, { recursive: true });
  await page.screenshot({ path: path.join(SHOT_DIR, `${name}.png`) });
}

async function command(page: Page, value: object) {
  await page.evaluate((v) => (window as any).glowReceive(v), value);
}

async function openReader(page: Page) {
  // Other lanes run their own Playwright projects on this machine, so the open path can be slow.
  const poll = { timeout: 90_000 };
  await page.goto('/index.html?session=typo');
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'ready')), poll)
    .toBeTruthy();
  await command(page, {
    version: 1,
    session: 'typo',
    request_id: 1,
    kind: 'open',
    url: '/book.epub',
    theme,
    mode: 'scrolled',
  });
  await expect
    .poll(() => page.evaluate(() => (window as any).__events?.some((e: any) => e.kind === 'opened')), poll)
    .toBeTruthy();
}

function chapterFrame(page: Page) {
  return page.frames().find((frame) => frame !== page.mainFrame())!;
}

/** Loads both faces of the composite family and reports what the document actually has. */
async function fontReport() {
  const sample = '微光阅读 Glow';
  await document.fonts.load('19px "LXGW WenKai"', sample);
  await document.fonts.load('19px "Newsreader"', sample);
  const faces = [...document.fonts].map((f) => ({
    family: f.family.replace(/"/g, ''),
    weight: f.weight,
    status: f.status,
    unicodeRange: f.unicodeRange,
  }));
  const canvas = document.createElement('canvas').getContext('2d')!;
  const width = (family: string) => {
    canvas.font = `19px ${family}`;
    return canvas.measureText('Glow reading').width;
  };
  return {
    check: document.fonts.check('19px "LXGW WenKai"'),
    checkWithText: document.fonts.check('19px "LXGW WenKai"', sample),
    faces,
    latinWidthInKai: width('"LXGW WenKai"'),
    latinWidthInNewsreader: width('"Newsreader"'),
    latinWidthInMono: width('monospace'),
  };
}

test('reading surface: embedded fonts are loaded in the top document and in the chapter iframe', async ({
  page,
}) => {
  test.setTimeout(180_000);
  if (!BEFORE) await serveFonts(page);
  await openReader(page);
  await page.waitForFunction(() => {
    const frame = [...document.querySelectorAll('iframe')].find((f) => f.contentDocument?.body?.textContent?.trim());
    return Boolean(frame);
  });
  const frame = chapterFrame(page);

  const top = await page.evaluate(fontReport);
  const inner = await frame.evaluate(fontReport);
  const typo = await frame.evaluate(() => {
    const s = getComputedStyle(document.body);
    return {
      fontFamily: s.fontFamily,
      lineBreak: s.lineBreak,
      textSpacingTrim: s.textSpacingTrim,
      fontSynthesis: s.fontSynthesis,
      fontKerning: s.fontKerning,
      fontFeatureSettings: s.fontFeatureSettings,
      overflowWrap: s.overflowWrap,
      textWrap: s.textWrap,
    };
  });
  await shoot(page, BEFORE ? 'reader-before' : 'reader-after');

  if (BEFORE) return;

  for (const [label, report] of [
    ['top document', top],
    ['chapter iframe', inner],
  ] as const) {
    expect(report.check, `${label}: document.fonts.check`).toBe(true);
    expect(report.checkWithText, `${label}: check with sample text`).toBe(true);
    const loaded = report.faces.filter((f) => f.status === 'loaded');
    expect(
      loaded.some((f) => f.family === 'LXGW WenKai' && f.weight === '400'),
      `${label}: 400-weight 霞鹜文楷 face loaded (${JSON.stringify(report.faces)})`,
    ).toBe(true);
    expect(
      loaded.some((f) => f.family === 'LXGW WenKai' && f.unicodeRange.includes('4E00')),
      `${label}: CJK face of the composite family loaded`,
    ).toBe(true);
    expect(
      loaded.some((f) => f.family === 'Newsreader' && f.weight === '400'),
      `${label}: Newsreader face loaded`,
    ).toBe(true);
    // Latin inside the "LXGW WenKai" family must be shaped by Newsreader, not by the kai Latin.
    expect(report.latinWidthInKai).toBeCloseTo(report.latinWidthInNewsreader, 3);
    expect(report.latinWidthInKai).not.toBeCloseTo(report.latinWidthInMono, 1);
  }

  // Chromium serialises a single-word family name without quotes, so compare the first family token.
  const firstFamily = typo.fontFamily.split(',')[0].trim().replace(/^["']|["']$/g, '');
  expect(firstFamily).toBe('Newsreader');
  expect(typo.fontFamily).toContain('"LXGW WenKai"');
  expect(typo.lineBreak).toBe('strict');
  expect(typo.textSpacingTrim).toBe('space-all');
  expect(typo.fontSynthesis).toBe('none');
  expect(typo.fontKerning).toBe('normal');
  expect(typo.fontFeatureSettings).toContain('chws');
  expect(typo.overflowWrap).toBe('break-word');
  expect(typo.textWrap).toBe('pretty');
});

test('radio stage: the lyric card uses the embedded fonts on the WebGL2 stage', async ({ page, baseURL }) => {
  if (!BEFORE) await serveFonts(page);
  await page.addInitScript(() => {
    const w = window as any;
    w.__glowRadioEvents = [];
    w.ipc = { postMessage: (msg: string) => w.__glowRadioEvents.push(JSON.parse(msg)) };
  });
  const session = 'typo-radio';
  await page.goto(`/radio.html?session=${session}`);
  await page.waitForFunction(() => (window as any).__glowRadioDebug?.().renderer === 'webgl2', undefined, {
    timeout: 120_000,
  });
  // The host sends the sanitised theme stack, which names only "LXGW WenKai".
  await page.evaluate(
    ({ session, fontFamily }) => {
      (window as any).glowRadioReceive?.({
        version: 1,
        session,
        request_id: 1,
        kind: 'sync_state',
        state_rev: 1,
        state: {
          locale: 'zh-CN',
          reduced_motion: false,
          font_family: fontFamily,
          playing: false,
          paused: true,
          tuning: false,
          connecting: false,
          fallback_offline: false,
          host_speaking: false,
          station_id: 'night-rain',
          station_name: '雨夜书房 FM',
          frequency_mhz: 98.6,
          now_playing_title: '雨声白噪音与远雷',
          current_line: '窗外雨声细密，Glow 的桌灯刚好照亮手边那一页。',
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
        },
      });
    },
    { session, fontFamily: HOST_FONT.replace(/, serif$/, '') },
  );
  await page.waitForTimeout(400);
  const report = await page.evaluate(fontReport);
  const lyric = await page.evaluate(() => {
    const line = document.getElementById('lyric-line')!;
    return {
      fontFamily: getComputedStyle(line).fontFamily,
      fontWeight: getComputedStyle(line).fontWeight,
      renderer: (window as any).__glowRadioDebug?.().renderer,
    };
  });
  await shoot(page, BEFORE ? 'radio-before' : 'radio-after');

  if (BEFORE) return;

  expect(lyric.renderer).toBe('webgl2');
  expect(lyric.fontFamily).toContain('"LXGW WenKai"');
  expect(report.check).toBe(true);
  expect(report.checkWithText).toBe(true);
  const loaded = report.faces.filter((f) => f.status === 'loaded');
  expect(loaded.some((f) => f.family === 'LXGW WenKai' && f.weight === '500')).toBe(true);
  expect(loaded.some((f) => f.family === 'LXGW WenKai' && f.unicodeRange.includes('4E00'))).toBe(true);
  expect(report.latinWidthInKai).toBeCloseTo(report.latinWidthInNewsreader, 3);
  expect(baseURL).toBeTruthy();
});
