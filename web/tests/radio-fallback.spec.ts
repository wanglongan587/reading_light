import { expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';
import {
  SNOWFALL_DENSITY_CAP,
  SNOWFALL_HUSH_FRAG_SHADER,
  SNOWFALL_TIERS,
} from '../src/radio/shaders/healing';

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
    expect(allScenes).toHaveLength(27);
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

  test('sleep ending hint, dial first-focus cheat-sheet and aria state stay consistent', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}`);

    let requestId = 1;
    let stateRev = 1;
    const syncStations = async (stations: RadioStationSummary[]) => {
      await page.evaluate(
        ({ session, requestId, stations }) => {
          window.glowRadioReceive?.({ version: 1, session, request_id: requestId, kind: 'sync_stations', stations });
        },
        { session: SESSION, requestId: requestId++, stations },
      );
    };
    const syncState = async (overrides: Partial<RadioBridgeState> = {}) => {
      await page.evaluate(
        ({ session, requestId, stateRev, state }) => {
          window.glowRadioReceive?.({
            version: 1,
            session,
            request_id: requestId,
            kind: 'sync_state',
            state_rev: stateRev,
            state,
          });
        },
        { session: SESSION, requestId: requestId++, stateRev: stateRev++, state: makeState(overrides) },
      );
    };

    await syncStations(makeStations(resolvedBase));
    await syncState({ sleep_remaining_secs: 180 });

    // ---- 1. Sleep-timer ending hint -------------------------------------------------
    const sleepHint = page.locator('#sleep-hint');
    await expect(sleepHint).toHaveAttribute('role', 'status');
    await expect(sleepHint).toHaveAttribute('aria-live', 'polite');
    // Far from the deadline: nothing on the stage, and the live region stays silent.
    await expect(sleepHint).toHaveAttribute('data-visible', 'false');
    expect(await sleepHint.textContent()).toBe('');

    await syncState({ sleep_remaining_secs: 45 });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    await expect(sleepHint).toContainText('还有一分钟就要安静了');
    // No dialog, no focus stealing, no overlap with the lyric card.
    expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);
    const overlapsLyricCard = await page.evaluate(() => {
      const hint = document.getElementById('sleep-hint')!.getBoundingClientRect();
      const card = document.getElementById('lyric-card')!.getBoundingClientRect();
      return !(hint.right <= card.left || hint.left >= card.right || hint.bottom <= card.top || hint.top >= card.bottom);
    });
    expect(overlapsLyricCard).toBe(false);
    await expect(page.locator('#btn-sleep-timer')).toHaveAttribute('aria-pressed', 'true');

    // The extend button appears with the hint and asks the host for 15 more minutes without
    // ever cycling (cycling could switch the timer off at the 60-minute step).
    const extendBtn = page.locator('#sleep-hint-extend');
    await expect(extendBtn).toBeVisible();
    await expect(extendBtn).toHaveText('再听 15 分钟');
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await extendBtn.click();
    expect(
      await page.evaluate(() =>
        (window.__glowRadioEvents ?? []).some(
          (ev) =>
            ev.kind === 'action' &&
            typeof ev.action === 'object' &&
            ev.action !== null &&
            'extend_sleep_timer' in ev.action &&
            (ev.action as { extend_sleep_timer: { minutes: number } }).extend_sleep_timer.minutes === 15,
        ),
      ),
    ).toBe(true);

    // Pause and resume must not touch the timer: no sleep event is emitted and the countdown
    // keeps running (the host keeps sending a shrinking sleep_remaining_secs).
    await page.evaluate(() => {
      if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
    });
    await page.locator('#btn-play-pause').click();
    await syncState({ playing: false, paused: true, sleep_remaining_secs: 32 });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    await page.locator('#btn-play-pause').click();
    await syncState({ playing: true, paused: false, sleep_remaining_secs: 18 });
    await expect(sleepHint).toHaveAttribute('data-visible', 'true');
    expect(
      await page.evaluate(() =>
        (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'action' && e.action === 'cycle_sleep_timer').length,
      ),
    ).toBe(0);

    // Timer finished / switched off: the hint leaves the stage and the live region empties.
    await syncState({ sleep_remaining_secs: undefined });
    await expect(sleepHint).toHaveAttribute('data-visible', 'false');
    expect(await sleepHint.textContent()).toBe('');
    await expect(page.locator('#btn-sleep-timer')).toHaveAttribute('aria-pressed', 'false');

    // ---- 2. Dial first-focus cheat-sheet --------------------------------------------
    const dialHint = page.locator('#fm-dial-hint');
    await expect(dialHint).toBeHidden();

    // reduced motion: the hint appears in place, without a transition
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await syncState({ reduced_motion: true });
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeVisible();
    await expect(dialHint).toHaveAttribute('data-visible', 'true');
    expect(
      await page.evaluate(() => getComputedStyle(document.getElementById('fm-dial-hint')!).transitionDuration),
    ).toBe('0s');
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await expect(dialHint).toBeHidden();

    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await syncState({ reduced_motion: false });
    await expect(dialHint).toBeHidden();
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeVisible();
    await expect(dialHint).toContainText('0.1 MHz');
    await expect(dialHint).toContainText('PageUp/PageDown');
    await expect(dialHint).toContainText('Home/End');
    // Blur fades it out again
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await expect(dialHint).toBeHidden();
    // Still there on the next keyboard focus, until the first real operation
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeVisible();
    await page.keyboard.press('ArrowRight');
    await expect(dialHint).toBeHidden();
    await page.locator('#fm-dial').focus();
    await expect(dialHint).toBeHidden();
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());

    // ---- 3. Accessibility state consistency -----------------------------------------
    // Volume speaks the same percentage the readout shows
    await expect(page.locator('#volume-slider')).toHaveAttribute('aria-valuetext', '65%');
    // aria-prohibited-attr: a <label> is not nameable, the slider carries its own aria-label
    expect(
      await page.evaluate(() => document.querySelectorAll('label[aria-label]').length),
    ).toBe(0);
    await expect(page.locator('#volume-slider')).toHaveAttribute('aria-label', '电台音量');
    // Scene group carries the visible label as its accessible name
    await expect(page.locator('#scene-group')).toHaveAttribute('aria-labelledby', 'scene-group-label');
    await expect(page.locator('#scene-group-label')).toHaveText('意境窗景');

    // Favorite button follows the real station state (label + title + pressed)
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-pressed', 'false');
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-label', '收藏电台');
    const favStations = makeStations(resolvedBase);
    favStations[0] = { ...favStations[0], is_favorite: true };
    await syncStations(favStations);
    await syncState();
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-label', '取消收藏');
    await expect(page.locator('#btn-favorite')).toHaveAttribute('title', '取消收藏');

    // Freeze frame keeps label, title and pressed state in step
    await expect(page.locator('#btn-freeze')).toHaveAttribute('aria-pressed', 'false');
    await page.locator('#btn-freeze').click();
    await expect(page.locator('#btn-freeze')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#btn-freeze')).toHaveAttribute('title', '恢复动态');
    await expect(page.locator('#btn-freeze .btn-text')).toHaveText('恢复动态');
    await page.locator('#btn-freeze').click();
    await expect(page.locator('#btn-freeze')).toHaveAttribute('aria-pressed', 'false');

    // Lyric line: polite live region, debounced so a burst of syncs speaks one line
    await expect(page.locator('#lyric-line')).toHaveAttribute('aria-live', 'polite');
    await page.evaluate(() => {
      const w = window as unknown as { __mutations?: Record<string, number> };
      w.__mutations = { lyric: 0, sr: 0 };
      const observe = (id: string, key: string) =>
        new MutationObserver((records) => {
          w.__mutations![key] += records.length;
        }).observe(document.getElementById(id)!, { childList: true, characterData: true, subtree: true });
      observe('lyric-line', 'lyric');
      observe('sr-live', 'sr');
    });
    const burst = ['第一句', '第二句', '第三句'].map((current_line) => makeState({ current_line }));
    await page.evaluate(
      ({ session, startId, states }) => {
        states.forEach((state, idx) => {
          window.glowRadioReceive?.({
            version: 1,
            session,
            request_id: startId + idx,
            kind: 'sync_state',
            state_rev: startId + idx,
            state,
          });
        });
      },
      { session: SESSION, startId: requestId, states: burst },
    );
    requestId += burst.length;
    stateRev += burst.length;
    await expect(page.locator('#lyric-line')).toHaveText('第三句');
    expect(await page.evaluate(() => (window as unknown as { __mutations: Record<string, number> }).__mutations.lyric)).toBe(1);

    // #sr-live never repeats the same sentence: applying the same preset twice speaks once
    await page.locator('#btn-fx-console').click();
    await expect(page.locator('#fx-popover')).toBeVisible();
    await page.locator('[data-slot-save="0"]').click();
    await expect(page.locator('[data-slot-apply="0"]')).toBeEnabled();
    await page.evaluate(() => {
      (window as unknown as { __mutations: Record<string, number> }).__mutations.sr = 0;
    });
    await page.locator('[data-slot-apply="0"]').click();
    await page.locator('[data-slot-apply="0"]').click();
    await expect
      .poll(async () => page.evaluate(() => (window as unknown as { __mutations: Record<string, number> }).__mutations.sr))
      .toBe(1);
    await expect(page.locator('#sr-live')).toContainText('应用配方');
    await page.locator('#btn-close-fx').click();

    // Pure glow hides the chrome: it must also leave the focus order and the AX tree
    await page.locator('#btn-pure-glow').click();
    await expect(page.locator('#btn-pure-glow')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#top-bar')).toHaveAttribute('inert', '');
    await expect(page.locator('#right-toolbar')).toHaveAttribute('inert', '');
    await expect(page.locator('#fm-ribbon')).toHaveAttribute('inert', '');
    await page.locator('#btn-exit-pure-glow').click();
    await expect(page.locator('#btn-pure-glow')).toHaveAttribute('aria-pressed', 'false');
    expect(await page.evaluate(() => document.getElementById('top-bar')!.hasAttribute('inert'))).toBe(false);

    // Zero CSP violations
    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });

  test('visual review: dial hit area >= 32px, glass rim <= 22% white, bookmark favourite, snowfall density ceiling', async ({
    page,
    baseURL,
  }) => {
    const resolvedBase = baseURL || 'http://127.0.0.1:4178';
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}`);

    // ---- M5: the dial is the only frequency entry (DESIGN §6.4) and must meet §2.3 (32x32) ----
    const dialBox = await page.locator('#fm-dial').boundingBox();
    expect(dialBox).not.toBeNull();
    expect(dialBox!.height).toBeGreaterThanOrEqual(32);
    expect(dialBox!.width).toBeGreaterThanOrEqual(32);
    // The whole box takes the pointer: 1px inside the top and bottom edge still lands on the dial.
    expect(
      await page.evaluate(() => {
        const dial = document.getElementById('fm-dial')!;
        const rect = dial.getBoundingClientRect();
        const cx = rect.left + rect.width / 2;
        return [rect.top + 1, rect.bottom - 1].every((y) => dial.contains(document.elementFromPoint(cx, y)));
      }),
    ).toBe(true);

    // ---- A7: the white inner glow is the brightest layer on a dark stage -------------------
    // The token itself and a surface that paints it (the lyric card swaps its shadow on the
    // Canvas2D stage, the toolbar keeps the shared glass recipe on both stages).
    const rim = await page.evaluate(() => ({
      token: getComputedStyle(document.documentElement).getPropertyValue('--glass-rim'),
      toolbar: getComputedStyle(document.getElementById('right-toolbar')!).boxShadow,
    }));
    const whiteAlphas = (value: string) =>
      [...value.matchAll(/rgba\(255, 255, 255, ([\d.]+)\)/g)].map((m) => Number(m[1]));
    for (const [name, value] of Object.entries(rim)) {
      const alphas = whiteAlphas(value);
      expect(alphas, `${name} white rim layers`).toHaveLength(2);
      expect(Math.max(...alphas), `${name} brightest rim layer`).toBeLessThanOrEqual(0.22);
      expect(Math.min(...alphas), `${name} softest rim layer`).toBeGreaterThanOrEqual(0.08);
    }

    // ---- A9: the favourite control is a linear bookmark, never a heart (§3.4.3) ------------
    const favPaths = await page
      .locator('#btn-favorite svg path')
      .evaluateAll((els) => els.map((el) => el.getAttribute('d') ?? ''));
    expect(favPaths).toEqual(['m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z']);
    expect(await page.evaluate(() => document.querySelectorAll('svg path[d^="M19 14c1.49"]').length)).toBe(0);

    // aria-pressed and the existing i18n keys keep their meaning with the new icon
    const favStations = makeStations(resolvedBase);
    await page.evaluate(
      ({ session, stations, state }) => {
        window.glowRadioReceive?.({ version: 1, session, request_id: 1, kind: 'sync_stations', stations });
        window.glowRadioReceive?.({ version: 1, session, request_id: 2, kind: 'sync_state', state_rev: 1, state });
      },
      { session: SESSION, stations: favStations, state: makeState() },
    );
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-pressed', 'false');
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-label', '收藏电台');
    favStations[0] = { ...favStations[0], is_favorite: true };
    await page.evaluate(
      ({ session, stations, state }) => {
        window.glowRadioReceive?.({ version: 1, session, request_id: 3, kind: 'sync_stations', stations });
        window.glowRadioReceive?.({ version: 1, session, request_id: 4, kind: 'sync_state', state_rev: 2, state });
      },
      { session: SESSION, stations: favStations, state: makeState() },
    );
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('#btn-favorite')).toHaveAttribute('aria-label', '取消收藏');

    // ---- A10: snowfall_hush default density ceiling and size / speed tiers ------------------
    expect(SNOWFALL_DENSITY_CAP).toBe(0.6);
    expect(SNOWFALL_HUSH_FRAG_SHADER).toContain(
      `const float HZ_SNOW_DENSITY_CAP = ${SNOWFALL_DENSITY_CAP.toFixed(2)};`,
    );
    expect(SNOWFALL_TIERS).toHaveLength(3);
    // Largest on-screen radius per tier (cell units / cells per pane height) and fall speed
    const sizes = SNOWFALL_TIERS.map((tier) => tier.radius[1] / tier.cells);
    const speeds = SNOWFALL_TIERS.map((tier) => tier.fall);
    for (let i = 1; i < SNOWFALL_TIERS.length; i++) {
      expect(sizes[i], `tier ${i} is smaller than tier ${i - 1}`).toBeLessThan(sizes[i - 1]);
      expect(speeds[i], `tier ${i} is slower than tier ${i - 1}`).toBeLessThan(speeds[i - 1]);
    }
    // The spread has to be visible: the nearest flake is at least twice the farthest one and
    // falls at least twice as fast.
    expect(sizes[0]).toBeGreaterThanOrEqual(sizes[2] * 2);
    expect(speeds[0]).toBeGreaterThanOrEqual(speeds[2] * 2);
    // Every tier is wired into the fragment program
    for (const tier of SNOWFALL_TIERS) {
      expect(SNOWFALL_HUSH_FRAG_SHADER).toContain(
        `hzSnowLayer(p, t, ${tier.cells.toFixed(1)}, ${tier.fall.toFixed(3)}`,
      );
    }

    // Zero CSP violations
    const violations = await page.evaluate(
      () => (window as unknown as { __cspViolations?: string[] }).__cspViolations ?? [],
    );
    expect(violations).toEqual([]);
  });
});
