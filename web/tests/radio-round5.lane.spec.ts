import { expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';
import {
  GOVERNOR_UPGRADE_COOLDOWN_MS,
  GOVERNOR_UPGRADE_STREAK,
  governorAllowsUpgrade,
  nextRenderScaleUp,
} from '../src/radio/engine';

const SESSION = 'pw-radio-round5';

// Software GL plus the embedded 27.8 MB fonts makes the first frame of the radio page slow; the
// lane project allows 180 s, and radio.spec.ts allows 300 s for the same reason.
test.describe.configure({ timeout: 300000 });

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
    volume: 0.7,
    pure_glow: false,
    sidebar_hidden: false,
    can_back_to_reader: true,
    dim_factor: 1.0,
    visual: {
      scene: 'pure_glass',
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
  command: Omit<RadioBridgeCommandEnvelope, 'version' | 'session' | 'request_id'>,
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

async function bootRadio(page: Page, baseURL: string, query = ''): Promise<void> {
  await installHarness(page);
  await page.goto(`/radio.html?session=${SESSION}${query}`);
  await page.waitForFunction(() => typeof window.__glowRadioDebug === 'function');
  await sendCommand(page, 1, { kind: 'sync_stations', stations: makeStations(baseURL) });
  await sendCommand(page, 2, { kind: 'sync_state', state_rev: 1, state: makeState() });
  await sendCommand(page, 3, { kind: 'set_active', active: true });
}

function events(page: Page, kind: string) {
  return page.evaluate(
    (k) => (window.__glowRadioEvents ?? []).filter((e) => e.kind === k),
    kind,
  );
}

async function clearEvents(page: Page) {
  await page.evaluate(() => {
    if (window.__glowRadioEvents) window.__glowRadioEvents.length = 0;
  });
}

type Rgb = [number, number, number];

function relativeLuminance([r, g, b]: Rgb): number {
  const lin = (c: number) => {
    const v = Math.min(1, Math.max(0, c / 255));
    return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

function contrastRatio(a: number, b: number): number {
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

function parseRgb(value: string): Rgb {
  const nums = value.match(/-?\d*\.?\d+/g) ?? [];
  return [Number(nums[0]), Number(nums[1]), Number(nums[2])];
}

/** Decode a PNG screenshot inside the page (CSP allows `data:` images). */
async function decodePng(page: Page, png: Buffer): Promise<{ width: number; height: number; data: number[] }> {
  return page.evaluate(async (b64) => {
    const img = new Image();
    img.src = `data:image/png;base64,${b64}`;
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = img.width;
    canvas.height = img.height;
    const ctx = canvas.getContext('2d')!;
    ctx.drawImage(img, 0, 0);
    return {
      width: img.width,
      height: img.height,
      data: Array.from(ctx.getImageData(0, 0, img.width, img.height).data),
    };
  }, png.toString('base64'));
}

function brightestPixel(shot: { width: number; height: number; data: number[] }): Rgb {
  let best: Rgb = [0, 0, 0];
  let bestLuma = -1;
  for (let i = 0; i < shot.data.length; i += 4) {
    const rgb: Rgb = [shot.data[i], shot.data[i + 1], shot.data[i + 2]];
    const luma = relativeLuminance(rgb);
    if (luma > bestLuma) {
      bestLuma = luma;
      best = rgb;
    }
  }
  return best;
}

test.describe('radio round-5 lane', () => {
  test('1: right toolbar rides the glass floor solver (>= 0.62 on a bright picture, icons >= 3:1)', async ({
    page,
    baseURL,
  }) => {
    await bootRadio(page, baseURL!);

    // Dark procedural stage: the historical recipe is untouched.
    expect(
      await page.evaluate(() =>
        Number(document.documentElement.style.getPropertyValue('--toolbar-glass-floor')),
      ),
    ).toBeCloseTo(0.38, 3);

    // A bright picture behind the glass: the engine measures it and publishes the luminance.
    await sendCommand(page, 4, {
      kind: 'sync_state',
      state_rev: 2,
      state: makeState({
        custom_bg_url: `${baseURL}/assets/orientation-probe.png`,
        visual: { ...makeState().visual, backdrop_mode: 'custom' },
      }),
    });
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind, { timeout: 120000 })
      .toBe('custom_image');
    await expect
      .poll(
        async () => page.evaluate(() => document.getElementById('radio-canvas')?.dataset.backdropLuma ?? ''),
        { timeout: 120000 },
      )
      .not.toBe('');

    const floor = await page.evaluate(() =>
      Number(document.documentElement.style.getPropertyValue('--toolbar-glass-floor')),
    );
    expect(floor, 'bright backdrop floor').toBeGreaterThanOrEqual(0.62);

    // Real composite: force pure white behind the shell and read the glass itself (a gap between
    // two rail buttons, far from the inset rim glow).
    await sendCommand(page, 5, { kind: 'set_active', active: false });
    await page.evaluate(() => {
      const white = document.createElement('div');
      white.id = '__white';
      white.style.cssText = 'position:fixed;inset:0;z-index:5;background:#fff;';
      document.body.appendChild(white);
    });
    const gap = await page.evaluate(() => {
      const prev = document.getElementById('btn-prev-station')!.getBoundingClientRect();
      const next = document.getElementById('btn-next-station')!.getBoundingClientRect();
      const bar = document.getElementById('right-toolbar')!.getBoundingClientRect();
      return { x: bar.left + bar.width / 2, y: (prev.bottom + next.top) / 2 };
    });
    const shot = await decodePng(
      page,
      await page.screenshot({ clip: { x: Math.round(gap.x) - 3, y: Math.round(gap.y) - 1, width: 6, height: 2 } }),
    );
    const glass = brightestPixel(shot);
    const iconColor = await page.evaluate(
      () => window.getComputedStyle(document.getElementById('btn-prev-station')!).color,
    );
    const ratio = contrastRatio(relativeLuminance(parseRgb(iconColor)), relativeLuminance(glass));
    expect(ratio, `icon ${iconColor} on rgb(${glass.join(',')})`).toBeGreaterThanOrEqual(3);

    // The shared rim is still on the rail (the floor only owns the mask colour).
    const rim = await page.evaluate(() => window.getComputedStyle(document.getElementById('right-toolbar')!).boxShadow);
    expect([...rim.matchAll(/rgba\(255, 255, 255, ([\d.]+)\)/g)].map((m) => Number(m[1]))).toHaveLength(2);

    await page.evaluate(() => document.getElementById('__white')?.remove());
  });

  test('2: wheel previews and commits once; a press without movement never jumps the dial', async ({ page, baseURL }) => {
    await bootRadio(page, baseURL!);
    const dial = page.locator('#fm-dial');
    const box = (await dial.boundingBox())!;
    const y = box.y + box.height / 2;

    // Press + release without moving: no jump, no commit.
    await clearEvents(page);
    await page.mouse.move(box.x + box.width * 0.25, y);
    await page.mouse.down();
    await page.mouse.up();
    expect(await events(page, 'tune_mhz')).toHaveLength(0);
    expect(await dial.getAttribute('aria-valuenow')).toBe('98.6');

    // Five notches in a row: the preview moves, nothing is committed while the wheel is turning.
    // The burst is dispatched inside one task and read back in the same task. Each
    // `page.mouse.wheel` round-trip waits for a software-GL frame, so five separate round-trips land
    // 80-300 ms apart on a loaded machine — wider than the 150 ms "input stopped" window, and a
    // commit between two notches would then be correct behaviour rather than a bug.
    await clearEvents(page);
    await page.mouse.move(box.x + box.width * 0.5, y);
    const commitsWhileTurning = await page.evaluate(() => {
      const dial = document.getElementById('fm-dial')!;
      for (let i = 0; i < 5; i++) {
        dial.dispatchEvent(new WheelEvent('wheel', { deltaY: 120, bubbles: true, cancelable: true }));
      }
      // Same task as the notches: the 150 ms commit timer cannot have fired yet.
      return (window.__glowRadioEvents ?? []).filter((e) => e.kind === 'tune_mhz').length;
    });
    expect(commitsWhileTurning, 'no commit while the wheel is turning').toBe(0);
    const preview = Number(await dial.getAttribute('aria-valuenow'));
    expect(preview).toBeCloseTo(99.6, 1);

    // 150 ms after the last notch exactly one commit lands, carrying the previewed frequency.
    await expect.poll(async () => (await events(page, 'tune_mhz')).length, { timeout: 5000 }).toBe(1);
    const committed = await events(page, 'tune_mhz');
    expect((committed[0] as { mhz: number }).mhz).toBeCloseTo(preview, 1);

    // Relative drag: the needle moves by the distance travelled, not to the pointer position.
    await clearEvents(page);
    await page.mouse.move(box.x + box.width * 0.2, y);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.2 + 40, y, { steps: 4 });
    const dragged = Number(await dial.getAttribute('aria-valuenow'));
    expect(Math.abs(dragged - preview), 'relative drag, not a jump to the pointer').toBeLessThan(2.5);
    await page.mouse.up();
    expect(await events(page, 'tune_mhz')).toHaveLength(1);
  });

  test('3: ArrowUp / ArrowDown move the volume by 5 %, the dial keeps its arrows, and M does nothing', async ({
    page,
    baseURL,
  }) => {
    await bootRadio(page, baseURL!);
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await clearEvents(page);

    await page.keyboard.press('ArrowUp');
    let volumes = (await events(page, 'set_volume')) as Array<{ volume: number }>;
    expect(volumes).toHaveLength(1);
    expect(volumes[0].volume).toBeCloseTo(0.75, 2);
    await expect(page.locator('#volume-readout')).toHaveText('75%');

    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('ArrowDown');
    volumes = (await events(page, 'set_volume')) as Array<{ volume: number }>;
    expect(volumes).toHaveLength(3);
    expect(volumes[2].volume).toBeCloseTo(0.65, 2);
    await expect(page.locator('#volume-slider')).toHaveAttribute('aria-valuetext', '65%');

    // M is not wired this round: the frozen v1 bridge has no mute event and the host clamps volume
    // to >= 0.05, so a fake mute would lie (see docs/lanes/radio.md 「需要别人配合」).
    await clearEvents(page);
    await page.keyboard.press('m');
    await page.keyboard.press('M');
    expect(await page.evaluate(() => window.__glowRadioEvents?.length ?? 0)).toBe(0);
    await expect(page.locator('#volume-readout')).toHaveText('65%');

    // Focus on the dial: the arrows tune, they do not touch the volume.
    await clearEvents(page);
    await page.locator('#fm-dial').focus();
    await page.keyboard.press('ArrowUp');
    expect(await events(page, 'set_volume')).toHaveLength(0);
    expect(Number(await page.locator('#fm-dial').getAttribute('aria-valuenow'))).toBeCloseTo(98.7, 1);
  });

  test('4: the clock lives inside the sleep pill, the bottom bar has one metaphor, sliders are 32px', async ({
    page,
    baseURL,
  }) => {
    await bootRadio(page, baseURL!);

    const top = await page.evaluate(() => {
      const clock = document.getElementById('top-clock')!;
      const pill = document.getElementById('btn-sleep-timer')!;
      return {
        parent: clock.parentElement?.id,
        inPill: pill.contains(clock),
        standalone: document.querySelectorAll('#top-bar > .top-group > #top-clock').length,
        hiddenFromName: clock.getAttribute('aria-hidden'),
        separator: window.getComputedStyle(clock, '::before').content,
        label: document.getElementById('sleep-label')!.textContent,
      };
    });
    expect(top.standalone, 'no bare time node in the top bar').toBe(0);
    expect(top.inPill).toBe(true);
    expect(top.parent).toBe('btn-sleep-timer');
    expect(top.hiddenFromName).toBe('true');
    expect(top.separator).toContain('·');
    expect(top.label).toBe('定时关闭');
    await expect(page.locator('#top-clock')).toHaveText(/^\d{2}:\d{2}$/);

    // Bottom bar: ticks + pointer + readout only. No station dots, no glowing amber head.
    expect(await page.locator('#fm-station-dots').count()).toBe(0);
    expect(await page.locator('.fm-station-dot').count()).toBe(0);
    expect(await page.locator('#fm-ticks').count()).toBe(1);
    expect(await page.locator('#fm-needle').count()).toBe(1);
    expect(await page.locator('#fm-readout').count()).toBe(1);
    expect(
      await page.evaluate(() => window.getComputedStyle(document.getElementById('fm-needle')!, '::before').boxShadow),
    ).toBe('none');

    // Range hit area: 32px (DESIGN §2.3 desktop minimum), visual track unchanged.
    const volumeBox = (await page.locator('#volume-slider').boundingBox())!;
    expect(volumeBox.height, 'volume slider hit height').toBeGreaterThanOrEqual(32);
    await page.locator('#btn-fx-console').click();
    await expect(page.locator('#fx-popover')).toBeVisible();
    // The popover scales in over 180 ms, so measure once it has settled.
    await expect
      .poll(async () => (await page.locator('#slider-intensity').boundingBox())?.height ?? 0, { timeout: 5000 })
      .toBeGreaterThanOrEqual(32);
    // The visible track stays 4px: count the accent rows in a vertical strip at the filled end.
    const strip = await decodePng(
      page,
      await page.screenshot({
        clip: { x: Math.round(volumeBox.x) + 3, y: Math.round(volumeBox.y), width: 2, height: Math.round(volumeBox.height) },
      }),
    );
    let accentRows = 0;
    for (let y = 0; y < strip.height; y++) {
      const i = y * strip.width * 4;
      const [r, g, b] = [strip.data[i], strip.data[i + 1], strip.data[i + 2]];
      if (r > 150 && g > 90 && g < 190 && b < 130) accentRows += 1;
    }
    expect(accentRows, 'accent track rows inside the 32px hit area').toBeGreaterThan(0);
    expect(accentRows, 'accent track rows inside the 32px hit area').toBeLessThanOrEqual(8);
  });

  test('5: gl.getError stays out of the frame path and the governor exposes its hysteresis inputs', async ({
    page,
    baseURL,
  }) => {
    // Pure governor rules (no context needed).
    expect(nextRenderScaleUp(0.72), 'upgrade lands on the ladder, not on +0.1').toBe(0.85);
    expect(nextRenderScaleUp(0.58)).toBe(0.72);
    expect(nextRenderScaleUp(1.0)).toBe(1.0);
    expect(GOVERNOR_UPGRADE_STREAK).toBeGreaterThan(90);
    expect(GOVERNOR_UPGRADE_COOLDOWN_MS).toBeGreaterThanOrEqual(10_000);
    const now = 100_000;
    expect(governorAllowsUpgrade(now, now - 1_000, 10_000), 'cooldown after a downgrade').toBe(false);
    expect(governorAllowsUpgrade(now, now - 11_000, 90), '90 fast frames are no longer enough').toBe(false);
    expect(governorAllowsUpgrade(now, now - 11_000, GOVERNOR_UPGRADE_STREAK)).toBe(true);

    await page.addInitScript(() => {
      const w = window as unknown as { __glErrors: number; __rafs: number };
      w.__glErrors = 0;
      w.__rafs = 0;
      const proto = WebGL2RenderingContext.prototype as unknown as { getError: () => number };
      const orig = proto.getError;
      proto.getError = function () {
        w.__glErrors += 1;
        return orig.call(this);
      };
      const raf = window.requestAnimationFrame.bind(window);
      window.requestAnimationFrame = ((cb: FrameRequestCallback) => {
        w.__rafs += 1;
        return raf(cb);
      }) as typeof window.requestAnimationFrame;
    });
    await bootRadio(page, baseURL!);
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).rafCount, { timeout: 120000 })
      .toBeGreaterThan(1);

    const read = () =>
      page.evaluate(() => {
        const w = window as unknown as { __glErrors: number; __rafs: number };
        const dbg = window.__glowRadioDebug!();
        return {
          frames: dbg.rafCount,
          rafs: w.__rafs,
          glErrors: w.__glErrors,
          gpuTimerQuery: dbg.gpuTimerQuery,
          gpuQueryMs: dbg.gpuQueryMs,
          lastDowngradeAt: dbg.lastDowngradeAt,
        };
      });
    const before = await read();
    expect(typeof before.gpuTimerQuery).toBe('boolean');
    expect(typeof before.lastDowngradeAt).toBe('number');

    await expect
      .poll(async () => page.evaluate(() => (window as unknown as { __rafs: number }).__rafs), { timeout: 120000 })
      .toBeGreaterThan(before.rafs + 20);
    const after = await read();
    expect(after.rafs - before.rafs).toBeGreaterThan(20);
    expect(after.glErrors - before.glErrors, 'gl.getError must not be called per frame').toBeLessThanOrEqual(2);
  });

  test('6: 「不自动换句」 holds the line and the card says why it is not updating', async ({ page, baseURL }) => {
    await bootRadio(page, baseURL!);
    const line = page.locator('#lyric-line');
    const reason = page.locator('#lyric-reason');
    await expect(line).toHaveAttribute('aria-live', 'polite');
    await expect(reason).toBeHidden();

    // Offline: the line stays, the reason line appears.
    await sendCommand(page, 4, {
      kind: 'sync_state',
      state_rev: 2,
      state: makeState({ fallback_offline: true, current_line: '离线时不该换的一句。' }),
    });
    await expect(reason).toBeVisible();
    expect((await reason.textContent())?.length).toBeGreaterThan(0);
    await expect(line).not.toHaveText('离线时不该换的一句。');

    // No segment at all: still a reason, never a blank card.
    await sendCommand(page, 5, {
      kind: 'sync_state',
      state_rev: 3,
      state: makeState({ current_line: '' }),
    });
    await expect(reason).toBeVisible();

    // The switch: on -> no auto update and the line leaves the polite live region.
    await sendCommand(page, 6, { kind: 'sync_state', state_rev: 4, state: makeState() });
    await expect(reason).toBeHidden();
    const held = (await line.textContent())!;
    await page.locator('#btn-fx-console').click();
    await page.locator('#btn-lyric-hold').click();
    await expect(page.locator('#btn-lyric-hold')).toHaveAttribute('aria-checked', 'true');
    await expect(line).toHaveAttribute('aria-live', 'off');
    await expect(reason).toBeVisible();

    await sendCommand(page, 7, {
      kind: 'sync_state',
      state_rev: 5,
      state: makeState({ current_line: '开关打开时不该自动换的一句。' }),
    });
    await page.waitForTimeout(400);
    expect(await line.textContent()).toBe(held);

    // Off again: the line the host moved on to is shown.
    await page.locator('#btn-lyric-hold').click();
    await expect(page.locator('#btn-lyric-hold')).toHaveAttribute('aria-checked', 'false');
    await expect(line).toHaveAttribute('aria-live', 'polite');
    await expect(line).toHaveText('开关打开时不该自动换的一句。');
    await expect(reason).toBeHidden();
  });
});
