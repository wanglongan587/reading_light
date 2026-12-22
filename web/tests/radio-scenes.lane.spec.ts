import { chromium, expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';

/**
 * radio-scenes lane: the three scenes added in this round (leaf_shadows / tea_steam /
 * candle_screen) must resolve, compile, paint a non-empty frame, raise no console error and
 * behave like every other stage under pause (slow breathing), explicit freeze and
 * reduced motion (one complete static frame, then no frame requests).
 */

const SESSION = 'pw-radio-scenes-lane';
const NEW_SCENES = ['leaf_shadows', 'tea_steam', 'candle_screen'] as const;

function makeStations(baseURL: string): RadioStationSummary[] {
  return [
    {
      id: 'glow-night-talk',
      frequency_mhz: 94.2,
      name: '微光深夜夜话',
      subtitle: '雨夜电钢伴读夜话',
      mood_line: '夜深了，慢慢听。',
      kind: 'night_host',
      badge_label: '夜话',
      scene_url: `${baseURL}/assets/scene-spirited.png`,
      suggested_lamp: 'amber',
      default_scene: 'rain_glass',
      is_favorite: true,
      is_custom: false,
      tags: ['夜话'],
    },
  ];
}

function makeState(overrides: Partial<RadioBridgeState> = {}): RadioBridgeState {
  return {
    locale: 'zh-CN',
    reduced_motion: false,
    font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
    playing: true,
    paused: false,
    tuning: false,
    connecting: false,
    fallback_offline: false,
    host_speaking: false,
    station_id: 'glow-night-talk',
    station_name: '微光深夜夜话',
    frequency_mhz: 94.2,
    now_playing_title: '雨夜电钢伴读夜话',
    current_line: '夜深了，慢慢听。',
    source_hint: '本地声景合成',
    lamp_color: 'amber',
    lamp_mode: 'audio',
    volume: 0.4,
    pure_glow: false,
    sidebar_hidden: false,
    can_back_to_reader: true,
    dim_factor: 1.0,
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

function withScene(scene: string, overrides: Partial<RadioBridgeState> = {}): RadioBridgeState {
  const base = makeState(overrides);
  return { ...base, visual: { ...base.visual, scene } };
}

async function installHarness(page: Page) {
  await page.addInitScript(() => {
    const w = window as unknown as {
      __glowRadioEvents?: RadioBridgeEventEnvelope[];
      ipc?: { postMessage: (msg: string) => void };
    };
    w.ipc = {
      postMessage(msg: string) {
        (w.__glowRadioEvents ??= []).push(JSON.parse(msg) as RadioBridgeEventEnvelope);
      },
    };
  });
}

async function sendCommand(
  page: Page,
  requestId: number,
  command: RadioBridgeCommandEnvelope extends infer U
    ? Omit<U, 'version' | 'session' | 'request_id'>
    : never,
) {
  await page.evaluate(
    ({ session, requestId, command }) => {
      window.glowRadioReceive?.({
        version: 1,
        session,
        request_id: requestId,
        ...command,
      } as RadioBridgeCommandEnvelope);
    },
    { session: SESSION, requestId, command },
  );
}

async function sampleCanvasGrid(page: Page) {
  return page.evaluate(
    async () =>
      new Promise<{ nonBlackCount: number; uniqueColors: number; securityError: string | null }>(
        (resolve) => {
          requestAnimationFrame(() => {
            requestAnimationFrame(() => {
              const canvas = document.getElementById('radio-canvas') as HTMLCanvasElement;
              const off = document.createElement('canvas');
              off.width = 64;
              off.height = 64;
              const ctx = off.getContext('2d')!;
              ctx.drawImage(canvas, 0, 0, 64, 64);
              const pixels = ctx.getImageData(0, 0, 64, 64).data;
              let nonBlackCount = 0;
              const seen = new Set<string>();
              for (let y = 4; y < 64; y += 8) {
                for (let x = 4; x < 64; x += 8) {
                  const idx = (y * 64 + x) * 4;
                  const r = pixels[idx];
                  const g = pixels[idx + 1];
                  const b = pixels[idx + 2];
                  if (r > 6 || g > 6 || b > 6) nonBlackCount++;
                  seen.add(`${r >> 2},${g >> 2},${b >> 2}`);
                }
              }
              let securityError: string | null = null;
              try {
                canvas.toDataURL('image/png');
              } catch (err) {
                securityError = err instanceof Error ? err.message : String(err);
              }
              resolve({ nonBlackCount, uniqueColors: seen.size, securityError });
            });
          });
        },
      ),
  );
}

const debug = (page: Page) => page.evaluate(() => window.__glowRadioDebug!());

test.describe('radio-scenes lane', () => {
  for (const scene of NEW_SCENES) {
    test(`${scene}: resolves, compiles, paints, breathes when paused, stops on freeze and reduced motion`, async ({
      page,
      baseURL,
    }) => {
      const errors: string[] = [];
      page.on('console', (m) => {
        if (m.type() === 'error') errors.push(m.text());
      });
      page.on('pageerror', (e) => errors.push(`pageerror ${e.message}`));

      await installHarness(page);
      await page.goto(`/radio.html?session=${SESSION}&renderScale=1`);
      await page.waitForFunction(() => window.__glowRadioDebug?.().renderer === 'webgl2');
      await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(baseURL!) });
      await sendCommand(page, 2, { kind: 'sync_state', state_rev: 1, state: withScene(scene) });
      await sendCommand(page, 3, { kind: 'set_active', active: true });

      await expect.poll(async () => (await debug(page)).scene).toBe(scene);
      const dbg = await debug(page);
      expect(dbg.compileOk, `${scene} shader compile`).toBe(true);
      expect(dbg.linkOk, `${scene} shader link`).toBe(true);
      expect(dbg.glError, `${scene} gl error`).toBe(0);
      const playing = await sampleCanvasGrid(page);
      expect(playing.securityError).toBeNull();
      expect(playing.nonBlackCount, `${scene} paints`).toBeGreaterThan(0);

      // Paused audio: the stage keeps breathing slowly instead of freezing.
      await sendCommand(page, 4, {
        kind: 'sync_state',
        state_rev: 2,
        state: withScene(scene, { playing: false, paused: true }),
      });
      await expect.poll(async () => (await debug(page)).stateRev).toBe(2);
      const pausedA = await debug(page);
      await page.waitForTimeout(1500);
      const pausedB = await debug(page);
      expect(pausedB.timeDelta, `${scene} keeps breathing while paused`).toBeGreaterThan(0);
      expect(pausedB.rafCount).toBeGreaterThan(pausedA.rafCount);

      // Explicit freeze: one frame, then no frame requests at all.
      await page.locator('#btn-freeze').click();
      await expect.poll(async () => (await debug(page)).frozen).toBe(true);
      await page.waitForTimeout(300);
      const frozenA = await debug(page);
      await page.waitForTimeout(900);
      const frozenB = await debug(page);
      expect(frozenB.timeDelta).toBe(0);
      expect(frozenB.rafCount, `${scene} stops requesting frames when frozen`).toBe(frozenA.rafCount);
      expect((await sampleCanvasGrid(page)).nonBlackCount).toBeGreaterThan(0);
      await page.locator('#btn-freeze').click();
      await expect.poll(async () => (await debug(page)).frozen).toBe(false);

      // Reduced motion: one complete static frame, then no frame requests.
      await sendCommand(page, 5, {
        kind: 'sync_state',
        state_rev: 3,
        state: withScene(scene, { reduced_motion: true }),
      });
      await expect.poll(async () => (await debug(page)).reducedMotion).toBe(true);
      await page.waitForTimeout(300);
      const rmA = await debug(page);
      await page.waitForTimeout(900);
      const rmB = await debug(page);
      expect(rmB.timeDelta).toBe(0);
      expect(rmB.rafCount, `${scene} stops requesting frames under reduced motion`).toBe(rmA.rafCount);
      const still = await sampleCanvasGrid(page);
      expect(still.nonBlackCount, `${scene} reduced-motion frame is a complete picture`).toBeGreaterThan(0);

      expect(errors, `${scene} raised no console error`).toEqual([]);
    });
  }

  test('console lists the three new scenes in the healing group with localized labels', async ({
    page,
    baseURL,
  }) => {
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}`);
    await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(baseURL!) });
    await sendCommand(page, 2, { kind: 'sync_state', state_rev: 1, state: makeState() });

    const listed = await page.evaluate(() =>
      Array.from(document.querySelectorAll<HTMLElement>('#scene-group [data-scene]')).map(
        (btn) => btn.dataset.scene ?? '',
      ),
    );
    for (const scene of NEW_SCENES) {
      expect(listed).toContain(scene);
    }
    // The healing group stays ahead of the particle group and the existing order is untouched.
    expect(listed.slice(0, 12)).toEqual([
      'auto',
      'rain_glass',
      'aurora_veil',
      'firefly_glade',
      'mist_shafts',
      'snowfall_hush',
      'sakura_drift',
      'ink_wash_hills',
      'tide_lull',
      'jellyfish_drift',
      'leaf_shadows',
      'tea_steam',
    ]);
    await expect(page.locator('#scene-group [data-scene="leaf_shadows"] .pc-name')).toHaveText('叶影窗光');
    await expect(page.locator('#scene-group [data-scene="tea_steam"] .pc-name')).toHaveText('茶烟');
    await expect(page.locator('#scene-group [data-scene="candle_screen"] .pc-name')).toHaveText('烛影屏风');
  });

  test('canvas2d fallback paints the three new scenes', async ({ baseURL }) => {
    const browser = await chromium.launch({ args: ['--disable-webgl', '--disable-webgl2'] });
    try {
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
      const errors: string[] = [];
      page.on('console', (m) => {
        if (m.type() === 'error') errors.push(m.text());
      });
      page.on('pageerror', (e) => errors.push(`pageerror ${e.message}`));
      await installHarness(page);
      await page.goto(`${baseURL}/radio.html?session=${SESSION}`);
      await page.waitForFunction(() => window.__glowRadioDebug?.().renderer === 'canvas2d');
      await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(baseURL!) });
      await sendCommand(page, 2, { kind: 'sync_state', state_rev: 1, state: withScene(NEW_SCENES[0]) });
      await sendCommand(page, 3, { kind: 'set_active', active: true });

      let requestId = 4;
      let rev = 2;
      for (const scene of NEW_SCENES) {
        await sendCommand(page, requestId++, {
          kind: 'sync_state',
          state_rev: rev++,
          state: withScene(scene),
        });
        await expect.poll(async () => (await debug(page)).scene).toBe(scene);
        const sample = await sampleCanvasGrid(page);
        expect(sample.nonBlackCount, `${scene} paints in the Canvas2D fallback`).toBeGreaterThan(0);
      }
      expect(errors, 'fallback raised no console error').toEqual([]);
      await page.close();
    } finally {
      await browser.close();
    }
  });
});
