import { expect, test, type Page } from '@playwright/test';
import type {
  RadioBridgeCommandEnvelope,
  RadioBridgeEventEnvelope,
  RadioBridgeState,
  RadioStationSummary,
} from '../src/bridge.generated';
import { isSoftwareRendererName } from '../src/radio/engine';
import { requiredCardMaskAlpha } from '../src/radio/ui';

const SESSION = 'pw-radio-bugs';

// Software GL plus the embedded fonts makes a radio page slow to boot, and case 8 boots two of them
// in one test. The lane project allows 180 s; radio.spec.ts allows 300 s for the same reason, and
// this file follows that convention instead of failing in teardown on a loaded machine.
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
      window.glowRadioReceive?.({ version: 1, session, request_id: requestId, ...command } as RadioBridgeCommandEnvelope);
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

/**
 * Decode a PNG screenshot inside the page (CSP allows `data:` images) and return its RGBA bytes,
 * so a measurement needs no second page.
 */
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

/**
 * Mean absolute luminance step between horizontally adjacent pixels: high for a sharp stripe
 * pattern, near zero once the backdrop is blurred by the glass.
 */
function horizontalDetail(shot: { width: number; height: number; data: number[] }): number {
  let sum = 0;
  let n = 0;
  for (let y = 0; y < shot.height; y++) {
    for (let x = 1; x < shot.width; x++) {
      const i = (y * shot.width + x) * 4;
      const j = i - 4;
      sum += Math.abs(shot.data[i] - shot.data[j]);
      n += 1;
    }
  }
  return sum / Math.max(1, n);
}

/** Brightest pixel of a screenshot region, as an sRGB triple. */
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

async function cardPaddingShot(page: Page) {
  const box = await page.locator('#lyric-card').boundingBox();
  expect(box).not.toBeNull();
  // Top padding, 14px in from the border: empty of text and outside the inset rim glow.
  const clip = {
    x: Math.round(box!.x + 40),
    y: Math.round(box!.y + 14),
    width: 160,
    height: 6,
  };
  return decodePng(page, await page.screenshot({ clip }));
}

async function cardTextColors(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    ['lyric-line', 'station-meta', 'lyric-sub', 'station-freq', 'status-badge']
      .map((id) => document.getElementById(id))
      .filter((el): el is HTMLElement => el !== null)
      .map((el) => window.getComputedStyle(el).color),
  );
}

function parseRgb(value: string): Rgb {
  const nums = value.match(/-?\d*\.?\d+/g) ?? [];
  return [Number(nums[0]), Number(nums[1]), Number(nums[2])];
}

test.describe('radio-bugs lane', () => {
  test('1: no backdrop root above the glass, and the glass really blurs while the stage is inactive', async ({
    page,
    baseURL,
  }) => {
    await bootRadio(page, baseURL!);
    await sendCommand(page, 4, { kind: 'set_active', active: false });
    await expect(page.locator('html')).toHaveAttribute('data-active', 'false');

    const ancestors = await page.evaluate(() => {
      const out: Array<{ id: string; opacity: string; filter: string; mask: string; willChange: string }> = [];
      let el: HTMLElement | null = document.getElementById('lyric-card');
      while (el) {
        const cs = window.getComputedStyle(el);
        out.push({
          id: el.id || el.tagName,
          opacity: cs.opacity,
          filter: cs.filter,
          mask: cs.maskImage,
          willChange: cs.willChange,
        });
        el = el.parentElement;
      }
      return out;
    });
    for (const a of ancestors) {
      expect(Number(a.opacity), `${a.id} opacity`).toBe(1);
      expect(a.filter, `${a.id} filter`).toBe('none');
      expect(a.mask, `${a.id} mask`).toBe('none');
      expect(a.willChange, `${a.id} will-change`).not.toContain('opacity');
    }

    // Functional probe: a hard stripe pattern behind the shell must come out blurred.
    await page.evaluate(() => {
      const stripes = document.createElement('div');
      stripes.id = '__stripes';
      stripes.style.cssText =
        'position:fixed;inset:0;z-index:5;background:repeating-linear-gradient(90deg,#fff 0 6px,#000 6px 12px);';
      document.body.appendChild(stripes);
    });
    const box = await page.locator('#lyric-card').boundingBox();
    const clip = { x: Math.round(box!.x + 40), y: Math.round(box!.y + 14), width: 160, height: 6 };
    const blurred = horizontalDetail(await decodePng(page, await page.screenshot({ clip })));
    expect(blurred, 'inactive stage: the glass must still blur the stripes').toBeLessThan(6);

    // Control: the old bug (opacity on the shell) is detectable by this probe.
    await page.evaluate(() => {
      document.getElementById('stage-shell')!.style.opacity = '0.92';
    });
    const sharp = horizontalDetail(await decodePng(page, await page.screenshot({ clip })));
    expect(sharp, 'a backdrop root must show the stripes sharp').toBeGreaterThan(blurred * 3);
  });

  test('2: the 词卡透光 slider changes the computed card background', async ({ page, baseURL }) => {
    await bootRadio(page, baseURL!);
    const read = (alpha: string) =>
      page.evaluate((value) => {
        document.documentElement.style.setProperty('--card-glass-alpha', value);
        return window.getComputedStyle(document.getElementById('lyric-card')!).backgroundColor;
      }, alpha);
    const low = await read('0');
    const high = await read('1');
    expect(low).not.toBe(high);
    const alphaOf = (value: string) => Number((value.match(/rgba?\([^)]*?,\s*([\d.]+)\)/) ?? [])[1]);
    expect(alphaOf(high)).toBeGreaterThan(alphaOf(low));
    // The floor still holds at both ends of the slider.
    expect(alphaOf(low)).toBeGreaterThanOrEqual(0.38);

    // And through the real control, not only the custom property.
    await page.locator('#btn-fx-console').click();
    await page.evaluate(() => {
      const slider = document.getElementById('slider-glass-opacity') as HTMLInputElement;
      slider.value = '0.1';
      slider.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const viaSlider = await page.evaluate(
      () => window.getComputedStyle(document.getElementById('lyric-card')!).backgroundColor,
    );
    expect(viaSlider).not.toBe(low);
    expect(viaSlider).not.toBe(high);
  });

  test('3: worst case (pure white behind the card) keeps every card text colour at 4.5:1', async ({
    page,
    baseURL,
  }) => {
    // Pure function: white backdrop needs a dense mask, a dark one needs almost none.
    const colors = ['rgb(244, 235, 221)', 'rgb(196, 176, 157)', 'rgb(217, 148, 78)'];
    expect(requiredCardMaskAlpha(1, colors)).toBeGreaterThanOrEqual(0.8);
    expect(requiredCardMaskAlpha(0.02, colors)).toBeLessThan(0.38);

    await bootRadio(page, baseURL!);
    // The dark procedural stage (the default) is far above the threshold.
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).rafCount, { timeout: 60000 })
      .toBeGreaterThan(1);
    await sendCommand(page, 4, { kind: 'set_active', active: false });
    const darkBg = brightestPixel(await cardPaddingShot(page));
    for (const color of await cardTextColors(page)) {
      const ratio = contrastRatio(relativeLuminance(parseRgb(color)), relativeLuminance(darkBg));
      expect(ratio, `${color} on the procedural stage`).toBeGreaterThanOrEqual(4.5);
    }

    // A white picture behind the glass: the engine measures it and publishes the luminance.
    await sendCommand(page, 5, { kind: 'set_active', active: true });
    await sendCommand(page, 6, {
      kind: 'sync_state',
      state_rev: 2,
      state: makeState({
        custom_bg_url: `${baseURL}/assets/orientation-probe.png`,
        visual: { ...makeState().visual, backdrop_mode: 'custom' },
      }),
    });
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).backdropKind, { timeout: 60000 })
      .toBe('custom_image');
    await expect
      .poll(
        async () => page.evaluate(() => document.getElementById('radio-canvas')?.dataset.backdropLuma ?? ''),
        { timeout: 60000 },
      )
      .not.toBe('');
    const floor = await page.evaluate(() =>
      Number(document.documentElement.style.getPropertyValue('--card-glass-floor')),
    );
    expect(floor).toBeGreaterThanOrEqual(0.8);

    // Real composite: force a pure white backdrop under the shell and read the pixels.
    await sendCommand(page, 7, { kind: 'set_active', active: false });
    await page.evaluate(() => {
      const white = document.createElement('div');
      white.id = '__white';
      white.style.cssText = 'position:fixed;inset:0;z-index:5;background:#fff;';
      document.body.appendChild(white);
    });
    const bg = brightestPixel(await cardPaddingShot(page));
    const textColors = await cardTextColors(page);
    expect(textColors.length).toBeGreaterThanOrEqual(4);
    for (const color of textColors) {
      const ratio = contrastRatio(relativeLuminance(parseRgb(color)), relativeLuminance(bg));
      expect(ratio, `${color} on rgb(${bg.join(',')})`).toBeGreaterThanOrEqual(4.5);
    }
    await page.evaluate(() => document.getElementById('__white')?.remove());
  });

  test('4: dispersion glass keeps a blur in its filter chain', async ({ page, baseURL }) => {
    await bootRadio(page, baseURL!, '&glass=dispersion');
    const filter = await page.evaluate(
      () => window.getComputedStyle(document.getElementById('lyric-card')!).backdropFilter,
    );
    expect(filter).toContain('url(');
    expect(filter).toMatch(/blur\(/);
  });

  test('5+6+7: no per-frame gl.getError, GPU-fence governor input, and the documented context attributes', async ({
    page,
    baseURL,
  }) => {
    await page.addInitScript(() => {
      const w = window as unknown as { __glErrors: number; __ctxAttrs: unknown; __rafs: number };
      w.__glErrors = 0;
      w.__rafs = 0;
      w.__ctxAttrs = null;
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
      const getContext = HTMLCanvasElement.prototype.getContext as (...args: unknown[]) => unknown;
      HTMLCanvasElement.prototype.getContext = function (type: string, attrs?: unknown) {
        if (type === 'webgl2') w.__ctxAttrs = attrs ?? null;
        return getContext.call(this, type, attrs);
      } as typeof HTMLCanvasElement.prototype.getContext;
    });
    await bootRadio(page, baseURL!);
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).rafCount, { timeout: 120000 })
      .toBeGreaterThan(0);
    const read = () =>
      page.evaluate(() => {
        const w = window as unknown as { __glErrors: number; __rafs: number; __ctxAttrs: Record<string, unknown> };
        const dbg = window.__glowRadioDebug!();
        return { frames: dbg.rafCount, rafs: w.__rafs, glErrors: w.__glErrors, attrs: w.__ctxAttrs, gpuFrameMs: dbg.gpuFrameMs };
      });
    const before = await read();
    expect(before.frames).toBeGreaterThan(0);
    expect(before.gpuFrameMs).toBeGreaterThan(0);
    expect(before.attrs).toMatchObject({ alpha: true, powerPreference: 'default', preserveDrawingBuffer: true });

    // Let the stage render a good number of frames, then check that the error queue was not
    // sampled once per frame (warm-up, program links and the debug snapshot are the only callers).
    await expect
      .poll(
        async () => page.evaluate(() => (window as unknown as { __rafs: number }).__rafs),
        { timeout: 120000 },
      )
      .toBeGreaterThan(before.rafs + 20);
    const after = await read();
    expect(after.rafs - before.rafs).toBeGreaterThan(20);
    expect(after.glErrors - before.glErrors, 'gl.getError must not be called per frame').toBeLessThanOrEqual(2);
  });

  test('8: software renderer strings (incl. WARP) and a failed WebGL2 context fall back to Canvas2D', async ({
    page,
    baseURL,
  }) => {
    expect(isSoftwareRendererName('ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) ...))')).toBe(true);
    expect(isSoftwareRendererName('ANGLE (Microsoft, Microsoft Basic Render Driver Direct3D11 vs_5_0 ps_5_0)')).toBe(true);
    expect(isSoftwareRendererName('ANGLE (Microsoft, D3D11 WARP device)')).toBe(true);
    expect(isSoftwareRendererName('llvmpipe (LLVM 15.0.7, 256 bits)')).toBe(true);
    expect(isSoftwareRendererName('ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0)')).toBe(false);

    await bootRadio(page, baseURL!);
    const dbg = await page.evaluate(() => window.__glowRadioDebug!());
    expect(dbg.renderer).toBe('webgl2');
    expect(dbg.rendererString.length).toBeGreaterThan(0);
    expect(dbg.softwareGl).toBe(true);

    // WebGL2 context creation failure must land on the Canvas2D stage, not on a black window.
    const noGl = await page.context().newPage();
    await noGl.addInitScript(() => {
      const getContext = HTMLCanvasElement.prototype.getContext as (...args: unknown[]) => unknown;
      HTMLCanvasElement.prototype.getContext = function (type: string, ...rest: unknown[]) {
        if (type === 'webgl2') return null;
        return getContext.call(this, type, ...rest);
      } as typeof HTMLCanvasElement.prototype.getContext;
    });
    await bootRadio(noGl, baseURL!);
    const fb = await noGl.evaluate(() => window.__glowRadioDebug!());
    expect(fb.renderer).toBe('canvas2d');
    await expect(noGl.locator('html')).toHaveAttribute('data-renderer', 'canvas2d');
    const painted = await noGl.evaluate(() => {
      const canvas = document.getElementById('radio-canvas') as HTMLCanvasElement;
      const ctx = canvas.getContext('2d')!;
      const px = ctx.getImageData(0, 0, Math.min(64, canvas.width), Math.min(64, canvas.height)).data;
      let lit = 0;
      for (let i = 0; i < px.length; i += 16) {
        if (px[i] > 4 || px[i + 1] > 4 || px[i + 2] > 4) lit += 1;
      }
      return lit;
    });
    expect(painted, 'Canvas2D fallback must paint, never a black stage').toBeGreaterThan(0);
    await noGl.close();
  });

  test('9: freeze stops the clock and makes the lyric swap instant', async ({ page, baseURL }) => {
    await page.addInitScript(() => {
      const w = window as unknown as { __intervals: Map<number, number> };
      w.__intervals = new Map();
      const set = window.setInterval.bind(window);
      const clear = window.clearInterval.bind(window);
      window.setInterval = ((fn: TimerHandler, ms?: number, ...rest: unknown[]) => {
        const id = set(fn as () => void, ms, ...(rest as []));
        w.__intervals.set(id, Number(ms));
        return id;
      }) as typeof window.setInterval;
      window.clearInterval = ((id?: number) => {
        if (typeof id === 'number') w.__intervals.delete(id);
        return clear(id);
      }) as typeof window.clearInterval;
    });
    await bootRadio(page, baseURL!);
    const clockTimers = () =>
      page.evaluate(() => Array.from((window as unknown as { __intervals: Map<number, number> }).__intervals.values()));
    expect(await clockTimers()).toContain(15000);

    await page.locator('#btn-freeze').click();
    await expect(page.locator('html')).toHaveAttribute('data-frozen', 'true');
    expect(await clockTimers()).not.toContain(15000);
    const transitions = await page.evaluate(() =>
      ['lyric-stage', 'lyric-card', 'lyric-line'].map(
        (id) => window.getComputedStyle(document.getElementById(id)!).transitionDuration,
      ),
    );
    for (const duration of transitions) expect(duration).toBe('0s');

    // Frozen: the line changes at once (no 200 ms debounce, no transition).
    const immediate = await page.evaluate(({ session, state }) => {
      window.glowRadioReceive!({
        version: 1,
        session,
        request_id: 10,
        kind: 'sync_state',
        state_rev: 2,
        state,
      } as RadioBridgeCommandEnvelope);
      return document.getElementById('lyric-line')!.textContent;
    }, { session: SESSION, state: makeState({ current_line: '冻结时立刻换句。' }) });
    expect(immediate).toBe('冻结时立刻换句。');

    // Unfrozen: the same update is debounced, so the DOM still shows the previous line.
    await page.locator('#btn-freeze').click();
    await expect(page.locator('html')).toHaveAttribute('data-frozen', 'false');
    expect(await clockTimers()).toContain(15000);
    const debounced = await page.evaluate(({ session, state }) => {
      window.glowRadioReceive!({
        version: 1,
        session,
        request_id: 11,
        kind: 'sync_state',
        state_rev: 3,
        state,
      } as RadioBridgeCommandEnvelope);
      return document.getElementById('lyric-line')!.textContent;
    }, { session: SESSION, state: makeState({ current_line: '未冻结时稍后才换句。' }) });
    expect(debounced).toBe('冻结时立刻换句。');
    await expect(page.locator('#lyric-line')).toHaveText('未冻结时稍后才换句。');
  });

  test('9b: the Canvas2D fallback breathes while paused (like WebGL2) and stops when frozen', async ({
    page,
    baseURL,
  }) => {
    await page.addInitScript(() => {
      const getContext = HTMLCanvasElement.prototype.getContext as (...args: unknown[]) => unknown;
      HTMLCanvasElement.prototype.getContext = function (type: string, ...rest: unknown[]) {
        if (type === 'webgl2') return null;
        return getContext.call(this, type, ...rest);
      } as typeof HTMLCanvasElement.prototype.getContext;
    });
    await installHarness(page);
    await page.goto(`/radio.html?session=${SESSION}`);
    await page.waitForFunction(() => typeof window.__glowRadioDebug === 'function');
    // Boot straight into a paused radio so the fallback never has to run at full speed first.
    await sendCommand(page, 1, {
      kind: 'sync_state',
      state_rev: 1,
      state: makeState({ playing: false, paused: true }),
    });
    await sendCommand(page, 2, { kind: 'set_active', active: true });
    const a = await page.evaluate(() => window.__glowRadioDebug!());
    await expect
      .poll(async () => (await page.evaluate(() => window.__glowRadioDebug!())).rafCount, { timeout: 60000 })
      .toBeGreaterThan(a.rafCount);
    const b = await page.evaluate(() => window.__glowRadioDebug!());
    expect(b.renderer).toBe('canvas2d');
    expect(b.timeDelta).toBeGreaterThan(0);

    await page.locator('#btn-freeze').click();
    const c = await page.evaluate(() => window.__glowRadioDebug!());
    await page.waitForTimeout(500);
    const d = await page.evaluate(() => window.__glowRadioDebug!());
    expect(d.frozen).toBe(true);
    expect(d.timeDelta).toBe(0);
    expect(d.rafCount).toBe(c.rafCount);
  });
});
