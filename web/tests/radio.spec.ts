import { expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';

const SESSION = 'pw-radio-session';

function makeStations(baseURL: string): RadioStationSummary[] {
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
    {
      id: 'lantern-dust',
      frequency_mhz: 102.4,
      name: '灯笼巷夜话',
      subtitle: '旧木桌与微尘浮光',
      mood_line: '老街转角的灯笼晃着光，空气里有纸墨气味。',
      kind: 'soundscape',
      badge_label: '夜话',
      scene_url: `${baseURL}/assets/scene-lantern.png`,
      suggested_lamp: 'ember',
      default_scene: 'dust_particles',
      is_favorite: true,
      is_custom: false,
      tags: ['微尘', '静读'],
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
    ...overrides,
  };
}

async function installHarness(page: Page) {
  await page.addInitScript(() => {
    const w = window as unknown as {
      __cspViolations?: string[];
      __glowRadioEvents?: RadioBridgeEventEnvelope[];
      ipc?: { postMessage: (msg: string) => void };
    };
    w.__cspViolations = [];
    document.addEventListener('securitypolicyviolation', (ev) => {
      w.__cspViolations!.push(`${ev.violatedDirective}:${ev.blockedURI}`);
    });
    w.ipc = {
      postMessage(msg: string) {
        (w.__glowRadioEvents ??= []).push(JSON.parse(msg) as RadioBridgeEventEnvelope);
      },
    };
  });
}

async function sendCommand(page: Page, requestId: number, command: RadioBridgeCommandEnvelope extends infer U ? Omit<U, 'version' | 'session' | 'request_id'> : never) {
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
  return page.evaluate(async () => {
    return new Promise<{
      nonBlackCount: number;
      uniqueColors: number;
      dataUrlPrefix: string;
      securityError: string | null;
    }>((resolve) => {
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
          let dataUrlPrefix = '';
          let securityError: string | null = null;
          try {
            dataUrlPrefix = canvas.toDataURL('image/png').slice(0, 24);
          } catch (err) {
            securityError = err instanceof Error ? err.message : String(err);
          }
          resolve({
            nonBlackCount,
            uniqueColors: seen.size,
            dataUrlPrefix,
            securityError,
          });
        });
      });
    });
  });
}
// The H.264 backdrop becomes visible only after the fetch, decode and texture upload finish, and
// software GL runs every page through one shared GPU process, so the first committed frame can
// land well after the stage already flipped over to the new state. Wait on the media pipeline's own
// readiness (the final state_rev is applied and its own frame is committed) and let the assertions
// below check the derived backdropKind/counters strictly.
async function waitForVideoBackdrop(page: Page, stateRev: number) {
  await expect
    .poll(
      async () => {
        const dbg = await page.evaluate(() => window.__glowRadioDebug!());
        const settled =
          dbg.stateRev === stateRev &&
          dbg.videoState === 'ready' &&
          dbg.videoCommittedReadyState >= 2 &&
          dbg.videoFramesPresented >= 1;
        return `stateRev=${dbg.stateRev}/${stateRev} video=${dbg.videoState} committed=${dbg.videoCommittedReadyState} frames=${dbg.videoFramesPresented} kind=${dbg.backdropKind} settled=${settled}`;
      },
      { timeout: 30000 },
    )
    .toContain('settled=true');
}

type MediaResponseLog = Array<{
  url: string;
  status: number;
  range: string | null;
  contentRange: string | null;
  bytes: number;
}>;

// The PNG backdrop is only displayed once its request is served, decoded to an ImageBitmap and
// uploaded as a texture; the commit is what flips backdropKind to custom_image. Those three stages
// fail for different reasons, so wait for each one in order instead of polling the derived field:
// the response proves the fetch was issued and served, stateRev proves the command was applied, and
// the commit covers decode plus the CPU-side texture upload that software GL shares with the stage.
// Measured commit latency for /custom-bg/mock.png (1.2 MB scene-lantern.png): 0.2-0.6 s idle,
// 0.9 s at 4x CPU throttle, 4.4 s at 8x CPU throttle, 0.2-1.5 s with three suites plus CPU load
// running. The commit bound is therefore far above the measured decode/upload chain; it only absorbs
// a stalled shared GPU process (watchdog scale), and a product state that never commits still fails
// with the stateRev/kind pair in the message.
async function waitForCustomImageBackdrop(page: Page, stateRev: number, mediaLog: MediaResponseLog) {
  await expect
    .poll(
      () => mediaLog.some((m) => m.url.includes('/custom-bg/mock.png') && m.status === 200 && m.bytes > 0),
      { timeout: 20000 },
    )
    .toBe(true);
  await expect
    .poll(
      async () => {
        const dbg = await page.evaluate(() => window.__glowRadioDebug!());
        const settled = dbg.stateRev === stateRev && dbg.backdropKind === 'custom_image';
        return `stateRev=${dbg.stateRev}/${stateRev} kind=${dbg.backdropKind} settled=${settled}`;
      },
      { timeout: 60000 },
    )
    .toContain('settled=true');
}

test.describe('Living Sanctuary Radio WebGL2 M1+M2', () => {
  test('launch skips placeholder GPU passes and coalesces paused state updates', async ({ page, baseURL }) => {
    await installHarness(page);
    await page.addInitScript(() => {
      const proto = WebGL2RenderingContext.prototype;
      const draw = proto.drawArrays;
      (window as any).passes = 0;
      proto.drawArrays = function (...args) {
        (window as any).passes++;
        return draw.apply(this, args);
      };
    });
    const passes = () => page.evaluate(() => (window as any).passes as number);
    await page.goto(`/radio.html?session=${SESSION}`);
    await page.waitForFunction(() => window.__glowRadioDebug?.().renderer === 'webgl2');
    expect(await passes()).toBe(0);
    await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(baseURL!) });
    const state = makeState({ playing: false, paused: true });
    await sendCommand(page, 2, { kind: 'sync_state', state_rev: 1, state });
    await sendCommand(page, 3, { kind: 'set_active', active: true });
    await page.waitForFunction(() => window.__glowRadioDebug?.().backdropKind === 'station_image');
    expect((await sampleCanvasGrid(page)).nonBlackCount).toBeGreaterThan(0);
    // Paused audio now keeps the window breathing, so the coalescing check freezes the stage
    // (reduced motion) first: four rapid state updates must still collapse into one frame.
    const frozen = { ...state, reduced_motion: true };
    await sendCommand(page, 4, { kind: 'sync_state', state_rev: 2, state: frozen });
    await page.waitForFunction(() => window.__glowRadioDebug?.().timeDelta === 0);
    await page.waitForTimeout(300);
    const first = await passes();
    await page.evaluate(({ state, session }) => {
      for (let i = 5; i <= 8; i++) {
        window.glowRadioReceive!({ version: 1, session, request_id: i, kind: 'sync_state', state_rev: i, state: { ...state, dim_factor: i / 10 } });
      }
    }, { state: frozen, session: SESSION });
    await sampleCanvasGrid(page);
    // One rain frame has a backdrop, a wetness mask and a glass composite. Four state updates
    // must never produce four frames: at most two repaints (the second one comes from the UI
    // re-measuring the lyric card), each exactly three passes.
    const delta = (await passes()) - first;
    expect(delta % 3).toBe(0);
    expect(delta).toBeGreaterThan(0);
    expect(delta).toBeLessThanOrEqual(6);
  });
  test('renders all 4 WebGL2 M2 scenes, loads CORS-clean image & MP4 backdrops, supports 3 preset slots & D6 ritual, obeys CSP & watchdog', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}&particleDensity=0.35`);

    // Wait for Ready event
    await expect
      .poll(async () => {
        return page.evaluate(() => window.__glowRadioEvents?.map((e) => (e.kind === 'action' ? e.action : e.kind)) ?? []);
      })
      .toContain('ready');

    // Assertion #1: WebGL2 active
    const initDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(initDebug.renderer).toBe('webgl2');

    // Sync stations & active state -> triggers D6 first-entry ritual
    await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(resolvedBase) });
    await sendCommand(page, 2, {
      kind: 'sync_state',
      state_rev: 1,
      state: makeState(),
    });

    // D6 first-entry ritual hint appears and dismisses cleanly.
    // The hint auto-dismisses after 5s, so the close button is triggered through the DOM
    // instead of Playwright's actionability wait (which can outlast the hint on a loaded
    // software-GL machine).
    await expect(page.locator('#entry-ritual-hint')).toBeVisible();
    await page.evaluate(() => document.getElementById('btn-dismiss-entry-hint')?.click());
    await expect(page.locator('#entry-ritual-hint')).toBeHidden();

    await sendCommand(page, 3, { kind: 'set_active', active: true });

    // Assertion #2 & #3 for Scene 1: rain_glass with /assets/scene-night.png
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind)
      .toBe('station_image');
    const rainDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(rainDebug.compileOk).toBe(true);
    expect(rainDebug.linkOk).toBe(true);
    expect(rainDebug.glError).toBe(0);
    expect(rainDebug.scene).toBe('rain_glass');

    const rainSample = await sampleCanvasGrid(page);
    expect(rainSample.securityError).toBeNull();
    expect(rainSample.dataUrlPrefix).toContain('data:image/png');
    expect(rainSample.nonBlackCount).toBeGreaterThan(4);
    expect(rainSample.uniqueColors).toBeGreaterThan(3);

    // Scene 2: dust_particles + custom mock image (/custom-bg/mock.png)
    await sendCommand(page, 4, {
      kind: 'sync_state',
      state_rev: 2,
      state: makeState({
        station_id: 'lantern-dust',
        station_name: '灯笼巷夜话',
        frequency_mhz: 102.4,
        custom_bg_url: `${resolvedBase}/custom-bg/mock.png`,
        visual: {
          scene: 'dust_particles',
          backdrop_mode: 'custom',
          mood_preset: 'expressive',
          intensity: 0.78,
          mist: 0.35,
          refraction: 0.5,
          reactivity: 0.9,
          camera_motion: 0.8,
          glass_opacity: 0.52,
        },
      }),
    });

    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind)
      .toBe('custom_image');
    const dustDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(dustDebug.compileOk).toBe(true);
    expect(dustDebug.linkOk).toBe(true);
    expect(dustDebug.glError).toBe(0);
    expect(dustDebug.scene).toBe('dust_particles');

    const dustSample = await sampleCanvasGrid(page);
    expect(dustSample.securityError).toBeNull();
    expect(dustSample.dataUrlPrefix).toContain('data:image/png');
    expect(dustSample.nonBlackCount).toBeGreaterThan(4);
    expect(dustSample.uniqueColors).toBeGreaterThan(3);

    // Scene 3: hearth_ember + crackle telemetry pulse
    await sendCommand(page, 5, {
      kind: 'sync_state',
      state_rev: 3,
      state: makeState({
        station_id: 'midnight-jazz',
        station_name: '午夜轻爵士',
        frequency_mhz: 91.2,
        lamp_color: 'ember',
        visual: {
          scene: 'hearth_ember',
          backdrop_mode: 'station',
          mood_preset: 'balanced',
          intensity: 0.74,
          mist: 0.4,
          refraction: 0.62,
          reactivity: 0.75,
          camera_motion: 0.5,
          glass_opacity: 0.52,
        },
      }),
    });
    await page.evaluate(() => {
      const pkt = new Array<number>(35).fill(0);
      pkt[0] = 0.52;
      pkt[1] = 0.62;
      pkt[4] = 0.78;
      pkt[7] = 0.92; // crackle_pulse
      pkt[32] = 0.78;
      pkt[33] = 1.0;
      pkt[34] = 1.0;
      for (let i = 8; i < 32; i++) pkt[i] = 0.35;
      window.glowRadioTelemetry?.(pkt);
    });
    const hearthDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(hearthDebug.compileOk).toBe(true);
    expect(hearthDebug.linkOk).toBe(true);
    expect(hearthDebug.glError).toBe(0);
    expect(hearthDebug.scene).toBe('hearth_ember');
    const hearthSample = await sampleCanvasGrid(page);
    expect(hearthSample.securityError).toBeNull();
    expect(hearthSample.dataUrlPrefix).toContain('data:image/png');
    expect(hearthSample.nonBlackCount).toBeGreaterThan(4);
    expect(hearthSample.uniqueColors).toBeGreaterThan(3);

    // Scene 4: moonlit_caustics + piano_pulse ripple + A6 MP4 video backdrop
    await sendCommand(page, 6, {
      kind: 'sync_state',
      state_rev: 4,
      state: makeState({
        station_id: 'classical-nocturne',
        station_name: '古典夜曲',
        frequency_mhz: 96.8,
        lamp_color: 'starry',
        lamp_mode: 'breathe_478',
        custom_bg_url: `${resolvedBase}/custom-bg/mock.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'moonlit_caustics',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.72,
          mist: 0.55,
          refraction: 0.64,
          reactivity: 0.8,
          camera_motion: 0.45,
          glass_opacity: 0.5,
        },
      }),
    });

    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind, {
        timeout: 8000,
      })
      .toBe('custom_video');

    await page.evaluate(() => {
      const pkt = new Array<number>(35).fill(0);
      pkt[0] = 0.48;
      pkt[2] = 0.58;
      pkt[4] = 0.85;
      pkt[6] = 0.95; // piano_pulse
      pkt[32] = 0.82;
      pkt[33] = 1.0;
      pkt[34] = 1.0;
      for (let i = 8; i < 32; i++) pkt[i] = 0.3;
      window.glowRadioTelemetry?.(pkt);
    });
    const moonlitDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(moonlitDebug.compileOk).toBe(true);
    expect(moonlitDebug.linkOk).toBe(true);
    expect(moonlitDebug.glError).toBe(0);
    expect(moonlitDebug.scene).toBe('moonlit_caustics');

    const moonlitSample = await sampleCanvasGrid(page);
    expect(moonlitSample.securityError).toBeNull();
    expect(moonlitSample.dataUrlPrefix).toContain('data:image/png');
    expect(moonlitSample.nonBlackCount).toBeGreaterThan(4);
    expect(moonlitSample.uniqueColors).toBeGreaterThan(3);

    // Verify Range 206 / 416 + CORS Vary headers on /custom-bg/mock.mp4
    const range206 = await page.request.get(`${resolvedBase}/custom-bg/mock.mp4`, {
      headers: { Range: 'bytes=0-127', Origin: resolvedBase },
    });
    expect(range206.status()).toBe(206);
    expect(range206.headers()['content-range']).toMatch(/^bytes 0-127\/\d+$/);
    expect(range206.headers()['access-control-allow-origin']).toBe(resolvedBase);
    expect(range206.headers()['vary']).toContain('Origin');

    const range416 = await page.request.get(`${resolvedBase}/custom-bg/mock.mp4`, {
      headers: { Range: 'bytes=9999999-' },
    });
    expect(range416.status()).toBe(416);

    // Assertion #7: telemetry packet updates displayRms, and >150ms silence zeroes it
    const liveTelDebug = await page.evaluate(() => {
      const pkt = new Array<number>(35).fill(0);
      pkt[0] = 0.65;
      pkt[1] = 0.55;
      pkt[2] = 0.45;
      pkt[3] = 0.35;
      pkt[32] = 0.72;
      pkt[33] = 1.0;
      pkt[34] = 1.0;
      for (let i = 8; i < 32; i++) pkt[i] = 0.4;
      window.glowRadioTelemetry?.(pkt);
      return window.__glowRadioDebug!();
    });
    expect(liveTelDebug.displayRms).toBeGreaterThan(0.05);

    await page.waitForTimeout(220);
    const zeroedTelDebug = await page.evaluate(() => window.__glowRadioDebug!());
    expect(zeroedTelDebug.displayRms).toBe(0);

    // Assertion #6: FM ruler pointerdown -> pointermove x5 -> pointerup emits tune_mhz exactly once on pointerup
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    const dialBox = await page.locator('#fm-dial').boundingBox();
    expect(dialBox).not.toBeNull();
    const y = dialBox!.y + dialBox!.height / 2;
    const xStart = dialBox!.x + dialBox!.width * 0.25;
    await page.mouse.move(xStart, y);
    await page.mouse.down();
    for (let step = 1; step <= 5; step++) {
      await page.mouse.move(xStart + step * 24, y);
    }
    const eventsBeforeUp = await page.evaluate(
      () => (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'tune_mhz').length,
    );
    expect(eventsBeforeUp).toBe(0);
    await page.mouse.up();
    const tuneEvents = await page.evaluate(() =>
      (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'tune_mhz'),
    );
    expect(tuneEvents).toHaveLength(1);

    // Verify FX console popover opens, exposes 4 scenes + auto (no liquid_vinyl), and 3 visual preset slots work
    await page.locator('#btn-fx-console').click();
    await expect(page.locator('#fx-popover')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="hearth_ember"]')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="moonlit_caustics"]')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="liquid_vinyl"]')).toHaveCount(0);

    await page.locator('#slot-name-input').fill('Warm Hearth Study');
    await page.locator('[data-slot-save="0"]').click();
    await expect
      .poll(async () =>
        page.evaluate(() =>
          (window.__glowRadioEvents ?? []).find((e) => e.kind === 'save_visual_slot'),
        ),
      )
      .toMatchObject({ kind: 'save_visual_slot', index: 0, name: 'Warm Hearth Study' });

    await page.locator('[data-slot-apply="0"]').click();
    await expect
      .poll(async () =>
        page.evaluate(() =>
          (window.__glowRadioEvents ?? []).find((e) => e.kind === 'apply_visual_slot'),
        ),
      )
      .toMatchObject({ kind: 'apply_visual_slot', index: 0 });

    await page.locator('#btn-close-fx').click();

    // Verify corrupt MP4 emits backdrop_error cleanly
    await sendCommand(page, 7, {
      kind: 'sync_state',
      state_rev: 5,
      state: makeState({
        custom_bg_url: `${resolvedBase}/custom-bg/bad.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'moonlit_caustics',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.72,
          mist: 0.55,
          refraction: 0.64,
          reactivity: 0.8,
          camera_motion: 0.45,
          glass_opacity: 0.5,
        },
      }),
    });
    await expect
      .poll(
        async () =>
          page.evaluate(() => (window.__glowRadioEvents ?? []).some((e) => e.kind === 'backdrop_error')),
        { timeout: 6000 },
      )
      .toBe(true);

    // Assertion #4: zero CSP violations
    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });

  test('station artwork is drawn upright (a flipped texture would put the sky at the bottom)', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    page.on('pageerror', (e) => console.log(`[upright] pageerror ${e.message}`));
    page.on('console', (m) => {
      if (m.type() === 'error') console.log(`[upright] console.error ${m.text()}`);
    });
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}&renderScale=1`);
    // Same stall as the custom-backdrop test below (the embedded CJK face still blocks the main
    // thread under software GL even without the preload), so this deadline is unchanged.
    await expect
      .poll(
        async () => {
          return page.evaluate(() => window.__glowRadioEvents?.map((e) => (e.kind === 'action' ? e.action : e.kind)) ?? []);
        },
        { timeout: 120_000 },
      )
      .toContain('ready');

    // /assets/orientation-probe.png is white on its top half and black on its bottom half
    const stations = makeStations(resolvedBase);
    stations[0] = { ...stations[0], scene_url: `${resolvedBase}/assets/orientation-probe.png` };
    await sendCommand(page, 1, { kind: 'sync_stations', stations });
    await sendCommand(page, 2, {
      kind: 'sync_state',
      state_rev: 1,
      state: makeState({
        dim_factor: 1.0,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'station',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.42,
          refraction: 0.58,
          reactivity: 0.55,
          camera_motion: 0.0,
          glass_opacity: 0.52,
        },
      }),
    });

    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind, {
        timeout: 60_000,
      })
      .toBe('station_image');

    const rows = await page.evaluate(async () => {
      return new Promise<{ top: number; bottom: number }>((resolve) => {
        requestAnimationFrame(() => {
          requestAnimationFrame(() => {
            const canvas = document.getElementById('radio-canvas') as HTMLCanvasElement;
            const off = document.createElement('canvas');
            off.width = 32;
            off.height = 32;
            const ctx = off.getContext('2d')!;
            ctx.drawImage(canvas, 0, 0, 32, 32);
            const px = ctx.getImageData(0, 0, 32, 32).data;
            const avg = (y0: number, y1: number, x0: number, x1: number) => {
              let sum = 0;
              let n = 0;
              for (let y = y0; y < y1; y++) {
                for (let x = x0; x < x1; x++) {
                  const i = (y * 32 + x) * 4;
                  sum += (px[i] + px[i + 1] + px[i + 2]) / 3;
                  n += 1;
                }
              }
              return sum / n;
            };
            // Sample the left strip: the lyric card and the right toolbar never cover it
            resolve({ top: avg(2, 12, 1, 10), bottom: avg(20, 30, 1, 10) });
          });
        });
      });
    });

    expect(rows.top, 'top of the stage must show the top of the picture').toBeGreaterThan(150);
    expect(rows.bottom, 'bottom of the stage must show the bottom of the picture').toBeLessThan(60);
  });

  test('reduced_motion freezes animation step (timeDelta === 0) while playing and skips D6 ritual', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await page.goto(`/radio.html?session=${SESSION}&particleDensity=0.35`);

    await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(resolvedBase) });
    await sendCommand(page, 2, {
      kind: 'sync_state',
      state_rev: 1,
      state: makeState({ reduced_motion: true, playing: true }),
    });
    await sendCommand(page, 3, { kind: 'set_active', active: true });

    await page.waitForTimeout(500);
    const dbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(dbg.reducedMotion).toBe(true);
    expect(dbg.timeDelta).toBe(0);
    await expect(page.locator('#entry-ritual-hint')).toBeHidden();

    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });

  test('every console preset compiles, resolves and paints on the pure glass stage; auto follows the station; [ ] cycle scenes and density tiers persist', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}&particleDensity=0.35`);
    await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(resolvedBase) });
    await sendCommand(page, 2, {
      kind: 'sync_state',
      state_rev: 1,
      state: makeState({
        dim_factor: 1.0,
        visual: {
          scene: 'dust_particles',
          backdrop_mode: 'pure',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.42,
          refraction: 0.58,
          reactivity: 0.55,
          camera_motion: 0.45,
          glass_opacity: 0.52,
        },
      }),
    });
    await sendCommand(page, 3, { kind: 'set_active', active: true });

    // The console lists auto + every built-in preset (rain, 11 healing scenes, 11 point clouds,
    // hearth, caustics, void)
    const scenes = await page.evaluate(() =>
      Array.from(document.querySelectorAll<HTMLElement>('#scene-group [data-scene]')).map(
        (btn) => btn.dataset.scene ?? '',
      ),
    );
    expect(scenes).toEqual([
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
      'candle_screen',
      'dust_particles',
      'cover_mosaic',
      'star_river',
      'eclipse_halo',
      'neon_drizzle',
      'prism_flock',
      'abyssal_bloom',
      'sonic_topography',
      'vinyl_orbit',
      'tunnel_drum',
      'planet',
      'hearth_ember',
      'moonlit_caustics',
      'pure_glass',
    ]);

    let req = 4;
    let rev = 2;
    for (const scene of scenes.filter((s) => s !== 'auto')) {
      await sendCommand(page, req++, {
        kind: 'sync_state',
        state_rev: rev++,
        state: makeState({
          dim_factor: 1.0,
          visual: {
            scene,
            // the mosaic rebuilds the station artwork from points; everything else sits on pure glass
            backdrop_mode: scene === 'cover_mosaic' ? 'station' : 'pure',
            mood_preset: 'balanced',
            intensity: 0.68,
            mist: 0.42,
            refraction: 0.58,
            reactivity: 0.55,
            camera_motion: 0.45,
            glass_opacity: 0.52,
          },
        }),
      });
      await expect
        .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).scene)
        .toBe(scene);
      const dbg = await page.evaluate(() => window.__glowRadioDebug!());
      expect(dbg.compileOk, `${scene} shader compile`).toBe(true);
      expect(dbg.linkOk, `${scene} shader link`).toBe(true);
      expect(dbg.glError, `${scene} gl error`).toBe(0);
      const sample = await sampleCanvasGrid(page);
      expect(sample.securityError).toBeNull();
      expect(sample.nonBlackCount, `${scene} paints`).toBeGreaterThan(0);
    }

    // "auto" follows the station (must stay aligned with station_default_scene() in radio.rs)
    const autoCases: Array<[string, string]> = [
      ['local-tape-fm', 'vinyl_orbit'],
      ['deep-space-sleep', 'planet'],
      ['glow-night-talk', 'rain_glass'],
      ['lofi-rain', 'rain_glass'],
    ];
    for (const [stationId, expected] of autoCases) {
      await sendCommand(page, req++, {
        kind: 'sync_state',
        state_rev: rev++,
        state: makeState({
          station_id: stationId,
          dim_factor: 1.0,
          visual: {
            scene: 'auto',
            backdrop_mode: 'pure',
            mood_preset: 'balanced',
            intensity: 0.68,
            mist: 0.42,
            refraction: 0.58,
            reactivity: 0.55,
            camera_motion: 0.45,
            glass_opacity: 0.52,
          },
        }),
      });
      await expect
        .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).scene)
        .toBe(expected);
    }

    // Mineradio-style hotkeys: ] and [ walk the preset list, G toggles the dispersion glass
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await page.locator('#stage-shell').click({ position: { x: 240, y: 420 } });
    await page.keyboard.press(']');
    await expect
      .poll(async () =>
        page.evaluate(
          () =>
            (window.__glowRadioEvents ?? [])
              .filter((e) => e.kind === 'update_visual')
              .map((e) => (e.kind === 'update_visual' ? e.params.scene : ''))
              .at(-1) ?? '',
        ),
      )
      .toBe('rain_glass');
    await page.keyboard.press('[');
    await expect
      .poll(async () =>
        page.evaluate(
          () =>
            (window.__glowRadioEvents ?? [])
              .filter((e) => e.kind === 'update_visual')
              .map((e) => (e.kind === 'update_visual' ? e.params.scene : ''))
              .at(-1) ?? '',
        ),
      )
      .toBe('auto');

    // Glass density tiers are persisted locally and the dispersion toggle stays available
    await page.locator('#btn-fx-console').click();
    await expect(page.locator('#fx-popover')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="vinyl_orbit"]')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="tunnel_drum"]')).toBeVisible();
    await expect(page.locator('#scene-group [data-scene="planet"]')).toBeVisible();
    await page.locator('[data-density="eco"]').click();
    await expect(page.locator('[data-density="eco"]')).toHaveAttribute('aria-pressed', 'true');
    await expect
      .poll(async () =>
        page.evaluate(() => window.localStorage.getItem('glowRadioFxPrefs') ?? ''),
      )
      .toContain('eco');
    await page.locator('#btn-close-fx').click();

    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });

  test('P1-13: custom image -> H.264 MP4 -> other backdrop -> MP4 -> exit, plus failure/retry/rapid-switch/reduced-motion/paused-idle', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    const mediaLog: MediaResponseLog = [];
    page.on('response', async (resp) => {
      const url = resp.url();
      if (url.includes('/custom-bg/')) {
        const headers = resp.headers();
        mediaLog.push({
          url,
          status: resp.status(),
          range: resp.request().headers()['range'] ?? null,
          contentRange: headers['content-range'] ?? null,
          bytes: Number(headers['content-length'] ?? 0),
        });
      }
    });

    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}&particleDensity=0.35`);
    // Deadline only, the assertion is unchanged. The <link rel="preload"> for the embedded 13.8 MB
    // CJK face is gone and ui.ts warms the face up after the first painted frame, but that does NOT
    // remove the stall: measured on this machine (2026-12-22, software GL, radio-webgl project)
    // `ready` still needs more than 15 s here, because a `page.evaluate` that only reads the event
    // list is blocked while the face is parsed and the lyric line is re-rasterized. A 15 s deadline
    // failed; the 60 s one stays until the face is subsetted or the lyric line stops using it.
    await expect
      .poll(
        async () =>
          page.evaluate(() => window.__glowRadioEvents?.map((e) => (e.kind === 'action' ? e.action : e.kind)) ?? []),
        { timeout: 60000 },
      )
      .toContain('ready');

    // Before set_active(true), renderer stays inactive (zero continuous RAF frames)
    const preActiveA = await page.evaluate(() => window.__glowRadioDebug!());
    expect(preActiveA.active).toBe(false);
    await page.waitForTimeout(350);
    const preActiveB = await page.evaluate(() => window.__glowRadioDebug!());
    expect(preActiveB.rafCount).toBe(preActiveA.rafCount);

    let req = 1;
    let rev = 1;
    await sendCommand(page, req++, { kind: 'sync_stations', stations: makeStations(resolvedBase) });
    const imageRev = rev++;
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: imageRev,
      state: makeState({
        dim_factor: 1.0,
        custom_bg_url: `${resolvedBase}/custom-bg/mock.png`,
        custom_bg_is_video: false,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    await sendCommand(page, req++, { kind: 'set_active', active: true });

    // Step 1: Custom image ready
    await waitForCustomImageBackdrop(page, imageRev, mediaLog);
    const imageDbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(imageDbg.backdropKind).toBe('custom_image');
    expect(imageDbg.stateRev).toBe(imageRev);

    // Step 2: Custom image -> H.264 MP4 video #1
    const rev1 = rev++;
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev1,
      state: makeState({
        dim_factor: 1.0,
        custom_bg_url: `${resolvedBase}/custom-bg/mock.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    await waitForVideoBackdrop(page, rev1);
    const vid1 = await page.evaluate(() => window.__glowRadioDebug!());
    expect(vid1.backdropKind).toBe('custom_video');
    expect(vid1.videoState).toBe('ready');
    expect(vid1.videoCommittedReadyState).toBeGreaterThanOrEqual(2);
    expect(vid1.videoWidth).toBeGreaterThan(0);
    expect(vid1.videoHeight).toBeGreaterThan(0);
    expect(vid1.videoFramesPresented).toBeGreaterThanOrEqual(1);
    expect(vid1.videoErrorCode).toBe(0);
    expect(vid1.compileOk).toBe(true);
    expect(vid1.linkOk).toBe(true);
    expect(vid1.glError).toBe(0);
    const vid1Sample = await sampleCanvasGrid(page);
    expect(vid1Sample.securityError).toBeNull();
    expect(vid1Sample.nonBlackCount).toBeGreaterThan(4);

    // Step 3: Video -> Other backdrop (fluid) -> Video #2 (re-entry)
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        visual: {
          scene: 'rain_glass',
          backdrop_mode: 'fluid',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.4,
          refraction: 0.5,
          reactivity: 0.55,
          camera_motion: 0.3,
          glass_opacity: 0.5,
        },
      }),
    });
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind, { timeout: 6000 })
      .toBe('fluid');

    const rev2 = rev++;
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev2,
      state: makeState({
        dim_factor: 1.0,
        custom_bg_url: `${resolvedBase}/custom-bg/mock-alt.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'moonlit_caustics',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.72,
          mist: 0.4,
          refraction: 0.55,
          reactivity: 0.6,
          camera_motion: 0.3,
          glass_opacity: 0.5,
        },
      }),
    });
    await waitForVideoBackdrop(page, rev2);
    const vid2 = await page.evaluate(() => window.__glowRadioDebug!());
    expect(vid2.backdropKind).toBe('custom_video');
    expect(vid2.videoState).toBe('ready');
    expect(vid2.videoFramesPresented).toBeGreaterThan(vid1.videoFramesPresented);
    const vid2Sample = await sampleCanvasGrid(page);
    expect(vid2Sample.nonBlackCount).toBeGreaterThan(4);

    // Step 4: Invalid file (bad.mp4) & HTTP 500 failure (fail-500.mp4) degrade cleanly, then valid retry recovers
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        custom_bg_url: `${resolvedBase}/custom-bg/bad.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    await expect
      .poll(
        async () => page.evaluate(() => (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'backdrop_error').length),
        { timeout: 6000 },
      )
      .toBeGreaterThanOrEqual(1);
    const badDbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(badDbg.backdropKind).toBe('none');
    expect(badDbg.videoState).toBe('error');

    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        custom_bg_url: `${resolvedBase}/custom-bg/fail-500.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    await expect
      .poll(
        async () => page.evaluate(() => (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'backdrop_error').length),
        { timeout: 6000 },
      )
      .toBeGreaterThanOrEqual(2);

    // Step 5: Rapid switching (bad -> image -> video -> station -> video) — stale callbacks ignored, final video wins
    const rapidSteps = [
      { url: `${resolvedBase}/custom-bg/bad.mp4`, isVid: true, mode: 'custom' },
      { url: `${resolvedBase}/custom-bg/mock.png`, isVid: false, mode: 'custom' },
      { url: `${resolvedBase}/custom-bg/mock.mp4`, isVid: true, mode: 'custom' },
      { url: undefined, isVid: false, mode: 'station' },
      { url: `${resolvedBase}/custom-bg/mock.mp4`, isVid: true, mode: 'custom' },
    ].map((step) => ({ ...step, stateRev: rev++ }));
    for (const step of rapidSteps) {
      await sendCommand(page, req++, {
        kind: 'sync_state',
        state_rev: step.stateRev,
        state: makeState({
          dim_factor: 1.0,
          custom_bg_url: step.url,
          custom_bg_is_video: step.isVid,
          visual: {
            scene: 'pure_glass',
            backdrop_mode: step.mode,
            mood_preset: 'balanced',
            intensity: 0.68,
            mist: 0.25,
            refraction: 0.4,
            reactivity: 0.55,
            camera_motion: 0.2,
            glass_opacity: 0.5,
          },
        }),
      });
    }
    await waitForVideoBackdrop(page, rapidSteps.at(-1)!.stateRev);
    const rapidDbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(rapidDbg.backdropKind).toBe('custom_video');
    expect(rapidDbg.videoState).toBe('ready');
    const rapidSample = await sampleCanvasGrid(page);
    expect(rapidSample.nonBlackCount).toBeGreaterThan(4);

    // Step 6: Reduced motion & Paused-idle stop continuous RAF while preserving real video frame
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        reduced_motion: true,
        custom_bg_url: `${resolvedBase}/custom-bg/mock.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    const rmA = await page.evaluate(() => window.__glowRadioDebug!());
    await page.waitForTimeout(450);
    const rmB = await page.evaluate(() => window.__glowRadioDebug!());
    expect(rmB.backdropKind).toBe('custom_video');
    expect(rmB.timeDelta).toBe(0);
    expect(rmB.rafCount).toBe(rmA.rafCount);

    // Paused audio (playing: false, paused: true, lamp_mode: audio): the window keeps
    // breathing at the ambient time scale instead of freezing into a still, while the video
    // backdrop itself stays paused.
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        reduced_motion: false,
        playing: false,
        paused: true,
        lamp_mode: 'audio',
        custom_bg_url: `${resolvedBase}/custom-bg/mock.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    const pauseA = await page.evaluate(() => window.__glowRadioDebug!());
    await page.waitForTimeout(450);
    const pauseB = await page.evaluate(() => window.__glowRadioDebug!());
    expect(pauseB.timeDelta).toBeGreaterThan(0);
    expect(pauseB.rafCount).toBeGreaterThan(pauseA.rafCount);

    // Step 7: Exit (set_active: false) stops all frames, then re-enter (set_active: true) resumes cleanly
    await sendCommand(page, req++, { kind: 'set_active', active: false });
    const exitA = await page.evaluate(() => window.__glowRadioDebug!());
    await page.waitForTimeout(450);
    const exitB = await page.evaluate(() => window.__glowRadioDebug!());
    expect(exitB.active).toBe(false);
    expect(exitB.timeDelta).toBe(0);
    expect(exitB.rafCount).toBe(exitA.rafCount);

    // Re-enter active & playing -> video frame still ready and stage animates again
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({
        dim_factor: 1.0,
        reduced_motion: false,
        playing: true,
        paused: false,
        custom_bg_url: `${resolvedBase}/custom-bg/mock.mp4`,
        custom_bg_is_video: true,
        visual: {
          scene: 'pure_glass',
          backdrop_mode: 'custom',
          mood_preset: 'balanced',
          intensity: 0.68,
          mist: 0.25,
          refraction: 0.4,
          reactivity: 0.55,
          camera_motion: 0.2,
          glass_opacity: 0.5,
        },
      }),
    });
    await sendCommand(page, req++, { kind: 'set_active', active: true });
    // rafCount only advances on a rendered frame, and software GL defers the next frame until the
    // previous GPU fence is signalled, so a backlogged rasteriser can hold the first frame after
    // re-entry well past a couple of seconds. Gate on the engine reporting the active, non-reduced
    // loop first, then require the counter to move.
    await expect
      .poll(
        async () => {
          const dbg = await page.evaluate(() => window.__glowRadioDebug!());
          const advanced = dbg.active && !dbg.reducedMotion && !dbg.frozen && dbg.rafCount > exitB.rafCount;
          return `active=${dbg.active} reduced=${dbg.reducedMotion} frozen=${dbg.frozen} raf=${dbg.rafCount}>${exitB.rafCount} advanced=${advanced}`;
        },
        { timeout: 20000 },
      )
      .toContain('advanced=true');
    const reentered = await page.evaluate(() => window.__glowRadioDebug!());
    expect(reentered.active).toBe(true);
    expect(reentered.rafCount).toBeGreaterThan(exitB.rafCount);
    // Final exit before context teardown
    await sendCommand(page, req++, { kind: 'set_active', active: false });

    const outDir = process.env.GLOW_STAGE08_VIDEO_DIR;
    if (outDir) {
      const fs = await import('node:fs/promises');
      const path = await import('node:path');
      await fs.mkdir(outDir, { recursive: true });
      await page.screenshot({ path: path.join(outDir, 'video-first-frame.png') });
      await fs.writeFile(
        path.join(outDir, 'video-trace.json'),
        JSON.stringify({ vid1, vid2, badDbg, mediaLog }, null, 2),
      );
    }

    expect(mediaLog.some((m) => m.url.includes('mock.mp4') && (m.status === 200 || m.status === 206) && m.bytes > 0)).toBe(true);
    expect(mediaLog.some((m) => m.url.includes('fail-500.mp4') && m.status === 500)).toBe(true);
  });

  test('sleep ending hint and dial first-focus cheat-sheet behave the same on the WebGL2 stage', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}&particleDensity=0.35`);
    await page.waitForFunction(() => window.__glowRadioDebug?.().renderer === 'webgl2');

    let req = 1;
    let rev = 1;
    await sendCommand(page, req++, { kind: 'sync_stations', stations: makeStations(resolvedBase) });
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({ sleep_remaining_secs: 180 }),
    });
    await sendCommand(page, req++, { kind: 'set_active', active: true });

    // Final minute: a status line on the stage, no dialog, no focus stealing
    const sleepHint = page.locator('#sleep-hint');
    await expect(sleepHint).toHaveAttribute('data-visible', 'false');
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({ sleep_remaining_secs: 45 }),
    });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    await expect(sleepHint).toContainText('还有一分钟就要安静了');
    expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);

    // Pause / resume never touches the timer
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await page.locator('#btn-play-pause').click();
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({ playing: false, paused: true, sleep_remaining_secs: 30 }),
    });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    await page.locator('#btn-play-pause').click();
    await sendCommand(page, req++, {
      kind: 'sync_state',
      state_rev: rev++,
      state: makeState({ playing: true, paused: false, sleep_remaining_secs: 12 }),
    });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    expect(
      await page.evaluate(() =>
        (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'action' && e.action === 'cycle_sleep_timer').length,
      ),
    ).toBe(0);

    // Timer off: the hint leaves the stage
    await sendCommand(page, req++, { kind: 'sync_state', state_rev: rev++, state: makeState() });
    await expect(sleepHint).toHaveAttribute('data-visible', 'false');
    expect(await sleepHint.textContent()).toBe('');

    // Dial cheat-sheet: first keyboard focus shows it, blur hides it, the first operation retires it
    const dialHint = page.locator('#fm-dial-hint');
    await expect(dialHint).toBeHidden();
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeVisible();
    await expect(dialHint).toContainText('PageUp/PageDown');
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await expect(dialHint).toBeHidden();
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await expect(dialHint).toBeHidden();
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeHidden();
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());

    // Volume speaks the percentage the readout shows
    await expect(page.locator('#volume-slider')).toHaveAttribute('aria-valuetext', '72%');
    // aria-prohibited-attr: a <label> is not nameable, the slider carries its own aria-label
    expect(
      await page.evaluate(() => document.querySelectorAll('label[aria-label]').length),
    ).toBe(0);
    await expect(page.locator('#volume-slider')).toHaveAttribute('aria-label', '电台音量');

    await sendCommand(page, req++, { kind: 'set_active', active: false });

    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });
});
