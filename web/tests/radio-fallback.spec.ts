import { expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';

const SESSION = 'pw-radio-fallback';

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
      tags: ['雨声'],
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
      tags: ['微尘'],
    },
  ];
}

function makeState(overrides: Partial<RadioBridgeState> = {}): RadioBridgeState {
  return {
    locale: 'zh-CN',
    reduced_motion: false,
    font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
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
    current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。',
    source_hint: '本地声景合成',
    lamp_color: 'amber',
    lamp_mode: 'audio',
    volume: 0.65,
    pure_glow: false,
    sidebar_hidden: false,
    can_back_to_reader: false,
    dim_factor: 0.1,
    visual: {
      scene: 'auto',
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

test.describe('Living Sanctuary Radio Canvas2D Fallback', () => {
  test('falls back to canvas2d when WebGL is disabled and supports playback, tuning, i18n, and keyboard toolbar', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}`);

    // Assertion #8: Canvas2D fallback active
    const dbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(dbg.renderer).toBe('canvas2d');
    await expect(page.locator('html')).toHaveAttribute('data-renderer', 'canvas2d');

    await page.evaluate(
      ({ session, stations, state }) => {
        window.glowRadioReceive?.({
          version: 1,
          session,
          request_id: 1,
          kind: 'sync_stations',
          stations,
        });
        window.glowRadioReceive?.({
          version: 1,
          session,
          request_id: 2,
          kind: 'sync_state',
          state_rev: 1,
          state,
        });
        window.glowRadioReceive?.({
          version: 1,
          session,
          request_id: 3,
          kind: 'set_active',
          active: true,
        });
      },
      { session: SESSION, stations: makeStations(resolvedBase), state: makeState() },
    );

    // Playback toggle emits toggle_play
    await page.locator('#btn-play-pause').click();
    await expect
      .poll(async () =>
        page.evaluate(() =>
          (window.__glowRadioEvents ?? []).some((e) => e.kind === 'action' && e.action === 'toggle_play'),
        ),
      )
      .toBe(true);

    // Keyboard toolbar navigation (ArrowDown moves focus in vertical toolbar)
    await page.locator('#btn-play-pause').focus();
    await page.keyboard.press('ArrowDown');
    await expect(page.locator('#btn-prev-station')).toBeFocused();

    // Keyboard tuning on FM dial emits tune_mhz on keyup
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await page.locator('#fm-dial').focus();
    await page.keyboard.press('ArrowRight');
    await expect
      .poll(async () =>
        page.evaluate(() => (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'tune_mhz').length),
      )
      .toBe(1);

    // Switch locale to en-US and verify UI translates cleanly without hardcoded ZH
    await page.evaluate(
      ({ session, state }) => {
        window.glowRadioReceive?.({
          version: 1,
          session,
          request_id: 4,
          kind: 'sync_state',
          state_rev: 2,
          state,
        });
      },
      {
        session: SESSION,
        state: makeState({
          locale: 'en-US',
          playing: true,
          paused: false,
          station_name: 'Rainy Study FM',
          current_line: 'Soft rain gathers on the windowpane.',
        }),
      },
    );

    await expect(page.locator('#btn-back-shelf .btn-text')).toHaveText('Back to Study');
    await expect(page.locator('#btn-freeze .btn-text')).toHaveText('Freeze frame');

    // Verify every console preset paints in the Canvas2D fallback (pure glass + fluid backdrops)
    const allScenes = await page.evaluate(() =>
      Array.from(document.querySelectorAll<HTMLElement>('#scene-group [data-scene]')).map(
        (btn) => btn.dataset.scene ?? '',
      ),
    );
    expect(allScenes).toHaveLength(24);
    const scenes = allScenes.filter((s) => s !== 'auto');
    for (let i = 0; i < scenes.length; i++) {
      const scene = scenes[i];
      await page.evaluate(
        ({ session, state, reqId, rev }) => {
          window.glowRadioReceive?.({
            version: 1,
            session,
            request_id: reqId,
            kind: 'sync_state',
            state_rev: rev,
            state,
          });
        },
        {
          session: SESSION,
          reqId: 10 + i,
          rev: 10 + i,
          state: makeState({
            playing: true,
            paused: false,
            visual: {
              scene,
              backdrop_mode: i % 2 === 0 ? 'pure' : 'fluid',
              mood_preset: 'balanced',
              intensity: 0.72,
              mist: 0.45,
              refraction: 0.58,
              reactivity: 0.6,
              camera_motion: 0.45,
              glass_opacity: 0.52,
            },
          }),
        },
      );
      await expect
        .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).scene)
        .toBe(scene);

      const nonBlack = await page.evaluate(() => {
        const canvas = document.getElementById('radio-canvas') as HTMLCanvasElement;
        const ctx = canvas.getContext('2d')!;
        const px = ctx.getImageData(0, 0, Math.min(64, canvas.width), Math.min(64, canvas.height)).data;
        let count = 0;
        for (let idx = 0; idx < px.length; idx += 16) {
          if (px[idx] > 4 || px[idx + 1] > 4 || px[idx + 2] > 4) count++;
        }
        return count;
      });
      expect(nonBlack, `${scene} paints in fallback`).toBeGreaterThan(0);
    }

    // Verify 3 visual slots UI works in fallback mode
    await page.locator('#btn-fx-console').click();
    await expect(page.locator('#fx-popover')).toBeVisible();
    await page.locator('[data-slot-save="0"]').click();
    await expect(page.locator('[data-slot-apply="0"]')).toBeEnabled();
    await page.locator('#btn-close-fx').click();

    // Freeze frame toggle updates debug snapshot
    await page.locator('#btn-freeze').click();
    const frozenDbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(frozenDbg.frozen).toBe(true);

    // Zero CSP violations
    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });
});
