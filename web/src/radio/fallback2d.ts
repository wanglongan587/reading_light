import type { RadioBridgeState } from '../bridge.generated';
import { RADIO_TELEMETRY_INDEX } from '../bridge.generated';
import type {
  RadioDebugSnapshot,
  RadioRenderer,
  RadioRendererOptions,
  RadioTextRect,
} from './engine';

export type RadioSceneKind =
  | 'rain_glass'
  | 'dust_particles'
  | 'cover_mosaic'
  | 'star_river'
  | 'eclipse_halo'
  | 'neon_drizzle'
  | 'prism_flock'
  | 'abyssal_bloom'
  | 'sonic_topography'
  | 'vinyl_orbit'
  | 'tunnel_drum'
  | 'planet'
  | 'pure_glass'
  | 'hearth_ember'
  | 'moonlit_caustics'
  | 'aurora_veil'
  | 'firefly_glade'
  | 'mist_shafts'
  | 'snowfall_hush'
  | 'ink_wash_hills'
  | 'tide_lull'
  | 'jellyfish_drift'
  | 'sakura_drift'
  | 'leaf_shadows'
  | 'tea_steam'
  | 'candle_screen';

/** Scenes rendered by the shared point cloud (see shaders/pointCloud.ts). */
export const POINT_CLOUD_SCENES: readonly RadioSceneKind[] = [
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
];

/** Single-pass healing scenes (see scenes.ts, shaders/healing.ts and shaders/indoorLight.ts). */
export const HEALING_SCENE_KINDS: readonly RadioSceneKind[] = [
  'aurora_veil',
  'firefly_glade',
  'mist_shafts',
  'snowfall_hush',
  'ink_wash_hills',
  'tide_lull',
  'jellyfish_drift',
  'sakura_drift',
  'leaf_shadows',
  'tea_steam',
  'candle_screen',
];

interface LampPalette2D {
  primary: string;
  primaryRgb: [number, number, number];
  coreRgb: [number, number, number];
  bgTop: string;
  bgBottom: string;
  fluidA: string;
  fluidB: string;
}

const LAMP_PALETTES_2D: Record<string, LampPalette2D> = {
  amber: {
    primary: '#d9944e',
    primaryRgb: [217, 148, 78],
    coreRgb: [255, 241, 208],
    bgTop: '#16110e',
    bgBottom: '#1f1610',
    fluidA: '#102542',
    fluidB: '#bc7c44',
  },
  ember: {
    primary: '#e06d53',
    primaryRgb: [224, 109, 83],
    coreRgb: [255, 210, 157],
    bgTop: '#150f0d',
    bgBottom: '#211310',
    fluidA: '#1d1430',
    fluidB: '#c25a42',
  },
  starry: {
    primary: '#5a96bd',
    primaryRgb: [90, 150, 189],
    coreRgb: [216, 243, 255],
    bgTop: '#0f151e',
    bgBottom: '#161f2b',
    fluidA: '#0c1a34',
    fluidB: '#4a84ae',
  },
  rose: {
    primary: '#c97b84',
    primaryRgb: [201, 123, 132],
    coreRgb: [255, 229, 236],
    bgTop: '#161114',
    bgBottom: '#21171c',
    fluidA: '#201530',
    fluidB: '#be7682',
  },
};

interface Particle2D {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  alpha: number;
  phase: number;
}

interface RainDrop2D {
  x: number;
  y: number;
  r: number;
  phase: number;
  rank: number;
  slide: number; // 0 = lingering bead, >0 = sliding drop column speed factor
}

interface Ripple2D {
  cx: number;
  cy: number;
  birthTime: number;
  strength: number;
}

// Keep this list and its order in sync with station_default_scene() in crates/desktop/src/radio.rs
const SCENE_POOL: readonly RadioSceneKind[] = [
  'rain_glass',
  'dust_particles',
  'star_river',
  'eclipse_halo',
  'vinyl_orbit',
  'tunnel_drum',
  'planet',
  'hearth_ember',
  'moonlit_caustics',
];

/**
 * Paused audio: the stage keeps breathing at this fraction of the normal time scale instead of
 * freezing into a still (DESIGN §6.3). Shared by both renderers so Canvas2D and WebGL2 pause alike.
 */
export const AMBIENT_IDLE_TIME_SCALE = 0.45;
/** Paused audio: repaint at most this often (20 fps) so a paused radio stays cheap (DESIGN §6.3). */
export const AMBIENT_IDLE_MIN_INTERVAL_MS = 50;

/** WCAG relative luminance of an sRGB triple, as specified in DESIGN §2.2. */
export function relativeLuminance(rgb: readonly [number, number, number]): number {
  const linear = (channel: number): number => {
    const c = Math.min(1, Math.max(0, channel / 255));
    return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2]);
}

/** WCAG contrast ratio of two relative luminances (order-independent). */
export function contrastRatio(a: number, b: number): number {
  const lighter = Math.max(a, b);
  const darker = Math.min(a, b);
  return (lighter + 0.05) / (darker + 0.05);
}

/**
 * 95th-percentile relative luminance of a backdrop picture, or null when it cannot be read
 * (tainted source, allocation failure). The radio chrome publishes it on the stage canvas so the
 * lyric card can raise its mask to whatever the picture behind it actually needs.
 */
export function measureBackdropLuma(source: CanvasImageSource): number | null {
  try {
    const probe = document.createElement('canvas');
    probe.width = 32;
    probe.height = 18;
    const ctx = probe.getContext('2d', { willReadFrequently: true });
    if (!ctx) return null;
    ctx.drawImage(source, 0, 0, probe.width, probe.height);
    const data = ctx.getImageData(0, 0, probe.width, probe.height).data;
    const samples: number[] = [];
    for (let i = 0; i < data.length; i += 4) {
      samples.push(relativeLuminance([data[i], data[i + 1], data[i + 2]]));
    }
    if (samples.length === 0) return null;
    samples.sort((a, b) => a - b);
    return samples[Math.min(samples.length - 1, Math.floor(samples.length * 0.95))];
  } catch {
    return null;
  }
}

/**
 * Publish (or clear) the measured backdrop luminance on the stage canvas. `ui.ts` observes the
 * attribute instead of polling, so no timer is involved.
 */
export function publishBackdropLuma(canvas: HTMLCanvasElement, luma: number | null): void {
  if (luma === null || !Number.isFinite(luma)) {
    delete canvas.dataset.backdropLuma;
    return;
  }
  canvas.dataset.backdropLuma = luma.toFixed(3);
}

function stableFnv1a32(s: string): number {
  let hash = 2166136261;
  for (let i = 0; i < s.length; i++) {
    hash ^= s.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

export function resolveRadioScene(scene: string, stationId: string): RadioSceneKind {
  if (
    scene === 'rain_glass' ||
    scene === 'dust_particles' ||
    scene === 'cover_mosaic' ||
    scene === 'star_river' ||
    scene === 'eclipse_halo' ||
    scene === 'neon_drizzle' ||
    scene === 'prism_flock' ||
    scene === 'abyssal_bloom' ||
    scene === 'sonic_topography' ||
    scene === 'vinyl_orbit' ||
    scene === 'tunnel_drum' ||
    scene === 'planet' ||
    scene === 'pure_glass' ||
    scene === 'hearth_ember' ||
    scene === 'moonlit_caustics' ||
    scene === 'aurora_veil' ||
    scene === 'firefly_glade' ||
    scene === 'mist_shafts' ||
    scene === 'snowfall_hush' ||
    scene === 'ink_wash_hills' ||
    scene === 'tide_lull' ||
    scene === 'jellyfish_drift' ||
    scene === 'sakura_drift' ||
    scene === 'leaf_shadows' ||
    scene === 'tea_steam' ||
    scene === 'candle_screen'
  ) {
    return scene;
  }

  // "auto" station mapping aligned with crates/desktop/src/radio.rs
  if (stationId === 'lofi-rain' || stationId === 'offline-piano-rain') {
    return 'rain_glass';
  }
  if (stationId === 'glow-night-talk') {
    return 'rain_glass';
  }
  if (stationId === 'deep-space-sleep') {
    return 'planet';
  }
  if (stationId === 'local-tape-fm') {
    return 'vinyl_orbit';
  }
  if (stationId === 'midnight-jazz') {
    return 'hearth_ember';
  }
  if (stationId === 'classical-nocturne' || stationId === 'book-echo-fm') {
    return 'moonlit_caustics';
  }

  return SCENE_POOL[stableFnv1a32(stationId) % SCENE_POOL.length];
}

export function resolveM1Scene(scene: string, stationId: string): RadioSceneKind {
  return resolveRadioScene(scene, stationId);
}

export class RadioFallback2DRenderer implements RadioRenderer {
  readonly kind = 'canvas2d' as const;

  private readonly canvas: HTMLCanvasElement;
  private readonly ctx: CanvasRenderingContext2D | null;
  private readonly options: RadioRendererOptions;
  private readonly osReducedMotionQuery: MediaQueryList | null;
  private readonly onReducedMotionChange: () => void;

  private width = 1280;
  private height = 720;
  private dpr = 1;
  private active = false;
  private frozen = false;
  private stateRev = 0;
  private state: RadioBridgeState | null = null;
  private textRect: RadioTextRect = { x: 0, y: 0, w: 0, h: 0 };
  private pointer = { px: 0.5, py: 0.5, down: false, speed: 0 };

  private animTime = 0;
  private lastStepTimeDelta = 0;
  private lastRafAt = 0;
  /** Wall clock of the last frame drawn while the audio was paused (ambient throttle). */
  private lastAmbientFrameAt = 0;
  private rafId: number | null = null;
  private rafCount = 0;
  private destroyed = false;
  private readonly onVisibilityChange: () => void;

  private lastTelemetryAt = 0;
  private targetRms = 0;
  private displayRms = 0;
  private bass = 0;
  private onset = 0;
  private pianoPulse = 0;
  private cracklePulse = 0;
  private prevPiano = 0;
  private prevOnset = 0;
  private lastRippleTime = -1;
  private breathFactor = 0.35;
  private dimFactor = 1.0;
  private bands = new Float32Array(24);

  private backdropToken = 0;
  private backdropKind = 'none';
  private bitmap: ImageBitmap | null = null;
  private fetchAbort: AbortController | null = null;

  private videoEl: HTMLVideoElement | null = null;
  private videoAbort: AbortController | null = null;
  private videoReady = false;
  private videoProbeTimer: number | null = null;
  private videoToken = 0;
  private videoState: 'idle' | 'loading' | 'ready' | 'error' = 'idle';
  private videoCommittedReadyState = 0;
  private videoFramesPresented = 0;
  private videoErrorCode = 0;
  private videoLoadStartedAt = 0;
  private videoLoadMs = 0;
  private videoEvents: string[] = [];

  private contextLostCount = 0;
  /** 95th-percentile relative luminance of the backdrop picture behind the glass (null = none). */
  private backdropLuma: number | null = null;
  private densityScale = 1.0;
  private particles: Particle2D[] = [];
  private rainDrops: RainDrop2D[] = [];
  private mosaicCache: { key: string; data: Uint8ClampedArray | null } | null = null;
  private ripples: Ripple2D[] = Array.from({ length: 8 }, () => ({
    cx: 0.5,
    cy: 0.5,
    birthTime: 0,
    strength: 0,
  }));
  private rippleCursor = 0;

  constructor(
    canvas: HTMLCanvasElement,
    options: RadioRendererOptions = {},
    initialContextLostCount = 0
  ) {
    this.canvas = canvas;
    this.options = options;
    this.contextLostCount = initialContextLostCount;
    this.ctx = canvas.getContext('2d', { alpha: false });

    this.osReducedMotionQuery =
      typeof window !== 'undefined' && typeof window.matchMedia === 'function'
        ? window.matchMedia('(prefers-reduced-motion: reduce)')
        : null;
    this.onReducedMotionChange = () => {
      this.syncLoopState();
      this.syncVideoPlayback();
    };
    this.osReducedMotionQuery?.addEventListener('change', this.onReducedMotionChange);
    this.onVisibilityChange = () => {
      this.syncLoopState();
      this.syncVideoPlayback();
    };
    if (typeof document !== 'undefined') {
      document.addEventListener('visibilitychange', this.onVisibilityChange);
    }

    this.initParticles();
    this.initRainDrops();
    this.ripples[0] = { cx: 0.42, cy: 0.55, birthTime: 0, strength: 0.45 };
    this.resize(canvas.clientWidth || 1280, canvas.clientHeight || 720, window.devicePixelRatio || 1);
    this.drawFrame(0);
  }

  private initParticles(): void {
    const count = Math.max(24, Math.round(96 * this.densityScale));
    this.particles = [];
    for (let i = 0; i < count; i++) {
      const seed = (i * 2654435761) >>> 0;
      const r1 = (seed & 0xffff) / 65536;
      const r2 = ((seed >>> 16) & 0xffff) / 65536;
      const r3 = (((i + 7) * 1597334677) >>> 16) / 65536;
      this.particles.push({
        x: r1,
        y: r2,
        vx: (r3 - 0.5) * 0.02,
        vy: 0.015 + r1 * 0.04,
        size: 1.5 + r3 * 4.5,
        alpha: 0.08 + r2 * 0.22,
        phase: r1 * Math.PI * 2,
      });
    }
  }

  // Jittered-grid drop pool for the Canvas2D rain fallback (Heartfelt-style beads + sliders)
  private initRainDrops(): void {
    const cols = 30;
    const rows = 17;
    const drops: RainDrop2D[] = [];
    let seed = 0x2f6e2b1;
    const rnd = () => {
      seed = (seed + 0x6d2b79f5) >>> 0;
      let t = seed;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    for (let row = 0; row < rows; row++) {
      for (let col = 0; col < cols; col++) {
        drops.push({
          x: (col + 0.15 + rnd() * 0.7) / cols,
          y: (row + 0.15 + rnd() * 0.7) / rows,
          r: 2.6 + Math.pow(rnd(), 1.6) * 6.0,
          phase: rnd(),
          rank: rnd(),
          slide: rnd() > 0.93 ? 0.6 + rnd() * 0.8 : 0,
        });
      }
    }
    this.rainDrops = drops;
  }

  private pushRipple(cx: number, cy: number, strength: number): void {
    this.ripples[this.rippleCursor] = {
      cx: Math.max(0.05, Math.min(0.95, cx)),
      cy: Math.max(0.05, Math.min(0.95, cy)),
      birthTime: this.animTime,
      strength: Math.max(0.15, Math.min(1.0, strength)),
    };
    this.rippleCursor = (this.rippleCursor + 1) % 8;
    this.lastRippleTime = this.animTime;
  }

  /**
   * Measure the backdrop picture and publish it on the stage canvas, where `ui.ts` picks it up to
   * size the lyric card mask (same contract as the WebGL2 stage).
   */
  private publishLuma(source: CanvasImageSource | null): void {
    const luma = source ? measureBackdropLuma(source) : null;
    this.backdropLuma = luma;
    publishBackdropLuma(this.canvas, luma);
  }

  private isReducedMotion(): boolean {
    return Boolean(this.state?.reduced_motion || this.osReducedMotionQuery?.matches);
  }

  /**
   * True when the audio is not playing. Like the WebGL2 stage (DESIGN §6.3) the Canvas2D fallback
   * does not freeze on a paused radio: it keeps breathing at AMBIENT_IDLE_TIME_SCALE, with audio
   * drive and video backdrops switched off. Reduced motion, the freeze toggle, a parked stage and
   * a hidden page still stop everything.
   */
  private isAmbientIdle(): boolean {
    if (!this.state) return true;
    const playing = Boolean(this.state.playing && !this.state.paused);
    return !playing && this.state.lamp_mode !== 'breathe_478';
  }

  private isPageHidden(): boolean {
    return typeof document !== 'undefined' && Boolean(document.hidden);
  }

  private getResolvedScene(): RadioSceneKind {
    return resolveRadioScene(
      this.state?.visual.scene ?? 'auto',
      this.state?.station_id ?? 'lofi-rain'
    );
  }

  private getTimeScale(): number {
    if (this.isReducedMotion() || this.frozen || !this.active || this.isPageHidden()) {
      return 0;
    }
    const preset = this.state?.visual.mood_preset ?? 'balanced';
    const base = preset === 'calm' ? 0.55 : preset === 'expressive' ? 1.35 : 1.0;
    return this.isAmbientIdle() ? base * AMBIENT_IDLE_TIME_SCALE : base;
  }

  setState(state: RadioBridgeState, stateRev: number): void {
    this.state = state;
    this.stateRev = stateRev;
    this.dimFactor = Math.max(0.08, Math.min(1.0, state.dim_factor ?? 1.0));
    if (state.visual.backdrop_mode === 'fluid') {
      this.backdropKind = 'fluid';
    } else if (this.videoEl && this.videoReady) {
      this.backdropKind = 'custom_video';
    } else if (!this.bitmap) {
      this.backdropKind = 'none';
    }
    this.syncLoopState();
    this.syncVideoPlayback();
    if (this.isReducedMotion() || this.frozen || !this.active) {
      this.lastStepTimeDelta = 0;
      if (!this.isPageHidden()) {
        this.drawFrame(0);
      }
    }
  }

  setTelemetry(packet: ArrayLike<number>): void {
    if (packet.length < 35) return;
    this.lastTelemetryAt = performance.now();
    this.targetRms = Math.max(0, Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.rms]) || 0));
    this.bass = Math.max(0, Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.bass]) || 0));
    this.onset = Math.max(0, Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.onset]) || 0));
    this.pianoPulse = Math.max(
      0,
      Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.piano_pulse]) || 0)
    );
    this.cracklePulse = Math.max(
      0,
      Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.crackle_pulse]) || 0)
    );
    this.breathFactor = Math.max(
      0,
      Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.breath_factor]) || 0)
    );
    const pktDim = Number(packet[RADIO_TELEMETRY_INDEX.dim_factor]);
    if (Number.isFinite(pktDim) && pktDim > 0) {
      this.dimFactor = Math.max(0.08, Math.min(1.0, pktDim));
    }
    for (let i = 0; i < 24; i++) {
      this.bands[i] = Math.max(
        0,
        Math.min(1, Number(packet[RADIO_TELEMETRY_INDEX.bands_start + i]) || 0)
      );
    }

    const pianoEdge = this.pianoPulse > 0.24 && this.prevPiano <= 0.24;
    const onsetEdge = this.onset > 0.36 && this.prevOnset <= 0.36;
    if ((pianoEdge || onsetEdge) && this.animTime - this.lastRippleTime > 0.18) {
      const seed = (this.rippleCursor * 1664525 + Math.floor(this.animTime * 100)) >>> 0;
      const cx = 0.2 + ((seed & 0xff) / 255) * 0.6;
      const cy = 0.22 + (((seed >>> 8) & 0xff) / 255) * 0.56;
      this.pushRipple(cx, cy, Math.max(this.pianoPulse, this.onset * 0.85));
    }
    this.prevPiano = this.pianoPulse;
    this.prevOnset = this.onset;

    if (!this.isReducedMotion() && !this.frozen) {
      this.displayRms = this.targetRms;
    }
  }

  setActive(active: boolean): void {
    this.active = active;
    this.syncLoopState();
    this.syncVideoPlayback();
  }

  setFrozen(frozen: boolean): void {
    this.frozen = frozen;
    if (frozen) {
      this.lastStepTimeDelta = 0;
    }
    this.syncLoopState();
    this.syncVideoPlayback();
  }

  getRenderScale(): number {
    return 1.0;
  }

  setParticleDensity(scale: number): void {
    this.densityScale = Math.max(0.05, Math.min(1.5, scale));
    this.initParticles();
    this.initRainDrops();
  }

  setTextRect(rect: RadioTextRect): void {
    this.textRect = { ...rect };
    if (this.isReducedMotion() || this.frozen) {
      this.drawFrame(0);
    }
  }

  setPointer(px: number, py: number, down: boolean, speed: number): void {
    const justPressed = down && !this.pointer.down;
    this.pointer = { px, py, down, speed };
    if (justPressed || (down && speed > 0.7 && this.animTime - this.lastRippleTime > 0.14)) {
      this.pushRipple(px, py, justPressed ? 0.85 : 0.55);
    }
  }

  triggerScatter(): void {
    for (const p of this.particles) {
      p.x = (p.x + Math.cos(p.phase) * 0.12 + 1) % 1;
      p.y = (p.y + Math.sin(p.phase) * 0.12 + 1) % 1;
    }
  }

  async setBackdropImage(url: string | null, isCustom: boolean): Promise<void> {
    const token = ++this.backdropToken;
    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;
    if (!url) {
      this.bitmap?.close();
      this.bitmap = null;
      this.backdropKind = this.state?.visual.backdrop_mode === 'fluid' ? 'fluid' : 'none';
      this.publishLuma(null);
      this.drawFrame(0);
      return;
    }

    const controller = new AbortController();
    this.fetchAbort = controller;
    try {
      const resp = await fetch(url, { mode: 'cors', signal: controller.signal });
      if (token !== this.backdropToken || controller.signal.aborted || this.destroyed) {
        return;
      }
      if (!resp.ok) {
        throw new Error(`HTTP ${resp.status}`);
      }
      const blob = await resp.blob();
      if (token !== this.backdropToken || controller.signal.aborted || this.destroyed) {
        return;
      }
      const bmp = await createImageBitmap(blob);
      if (token !== this.backdropToken || controller.signal.aborted || this.destroyed) {
        bmp.close();
        return;
      }
      this.bitmap?.close();
      this.bitmap = bmp;
      this.backdropKind = isCustom ? 'custom_image' : 'station_image';
      this.publishLuma(bmp);
      this.drawFrame(0);
    } catch (err) {
      if (
        token !== this.backdropToken ||
        controller.signal.aborted ||
        this.destroyed ||
        (err as { name?: string })?.name === 'AbortError'
      ) {
        return;
      }
      this.bitmap?.close();
      this.bitmap = null;
      this.backdropKind = 'none';
      this.publishLuma(null);
      this.options.onBackdropError?.(err instanceof Error ? err.message : String(err));
    }
  }

  async setBackdropVideo(url: string | null): Promise<void> {
    const bdToken = ++this.backdropToken;
    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;
    this.bitmap?.close();
    this.bitmap = null;

    if (!url) {
      this.backdropKind = this.state?.visual.backdrop_mode === 'fluid' ? 'fluid' : 'none';
      this.publishLuma(null);
      this.drawFrame(0);
      return;
    }

    const token = ++this.videoToken;
    const isCurrent = () =>
      token === this.videoToken && bdToken === this.backdropToken && !this.destroyed;
    const abort = new AbortController();
    this.videoAbort = abort;
    const video = document.createElement('video');
    video.crossOrigin = 'anonymous';
    video.muted = true;
    video.loop = true;
    video.playsInline = true;
    video.preload = 'auto';
    this.videoEl = video;
    this.videoReady = false;
    this.videoState = 'loading';
    this.videoCommittedReadyState = 0;
    this.videoErrorCode = 0;
    this.videoLoadStartedAt = performance.now();
    this.videoLoadMs = 0;

    const failVideo = (reason: string, errCode = 0) => {
      if (!isCurrent()) return;
      this.releaseVideoElement();
      this.backdropKind = 'none';
      this.videoState = 'error';
      this.videoErrorCode = errCode;
      this.publishLuma(null);
      this.videoLoadMs = Math.round(performance.now() - this.videoLoadStartedAt);
      this.options.onBackdropError?.(reason);
      this.drawFrame(0);
    };

    this.videoProbeTimer = window.setTimeout(() => {
      if (!this.videoReady && isCurrent()) {
        failVideo('Video backdrop readiness probe timed out after 10s', video.error?.code ?? 0);
      }
    }, 10000);

    const tryCommit = () => {
      if (!isCurrent() || this.videoReady) return;
      if (video.readyState < 2) return;
      if (video.videoWidth <= 0 || video.videoHeight <= 0 || Math.max(video.videoWidth, video.videoHeight) > 1920 || Math.min(video.videoWidth, video.videoHeight) > 1080) {
        failVideo(`Video backdrop exceeds 1080p (${video.videoWidth}x${video.videoHeight})`);
        return;
      }
      if (this.videoProbeTimer !== null) {
        clearTimeout(this.videoProbeTimer);
        this.videoProbeTimer = null;
      }
      this.videoReady = true;
      this.videoState = 'ready';
      this.videoCommittedReadyState = video.readyState;
      this.videoLoadMs = Math.round(performance.now() - this.videoLoadStartedAt);
      this.videoFramesPresented += 1;
      this.backdropKind =
        this.state?.visual.backdrop_mode === 'fluid' ? 'fluid' : 'custom_video';
      this.publishLuma(video);
      this.syncVideoPlayback();
      this.drawFrame(0);
    };

    video.addEventListener(
      'error',
      () => {
        failVideo('Video backdrop failed to load or decode', video.error?.code ?? 0);
      },
      { signal: abort.signal }
    );
    video.addEventListener('loadeddata', tryCommit, { signal: abort.signal });
    video.addEventListener('canplay', tryCommit, { signal: abort.signal });

    video.src = url;
    video.load();
    if (video.readyState >= 2) {
      tryCommit();
    }
  }

  private syncVideoPlayback(): void {
    const video = this.videoEl;
    if (!video || !this.videoReady) return;
    if (this.active && !this.isPageHidden() && !this.frozen && !this.isReducedMotion() && !this.isAmbientIdle()) {
      void video.play().catch(() => {
        // Autoplay restriction ignored for muted loop; first decoded frame still renders
      });
    } else {
      video.pause();
    }
  }

  private releaseVideoElement(): void {
    this.videoToken += 1;
    if (this.videoProbeTimer !== null) {
      clearTimeout(this.videoProbeTimer);
      this.videoProbeTimer = null;
    }
    this.videoAbort?.abort();
    this.videoAbort = null;
    const video = this.videoEl;
    this.videoEl = null;
    this.videoReady = false;
    if (video) {
      video.pause();
      video.removeAttribute('src');
      video.load();
    }
  }

  releaseMedia(): void {
    this.backdropToken += 1;
    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;
    this.bitmap?.close();
    this.bitmap = null;
    this.backdropKind = this.state?.visual.backdrop_mode === 'fluid' ? 'fluid' : 'none';
    this.publishLuma(null);
  }

  resize(width: number, height: number, dpr: number): void {
    this.width = Math.max(1, Math.round(width));
    this.height = Math.max(1, Math.round(height));
    this.dpr = Math.max(1, Math.min(2, dpr || 1));
    this.canvas.width = Math.max(1, Math.round(this.width * this.dpr));
    this.canvas.height = Math.max(1, Math.round(this.height * this.dpr));
    this.drawFrame(0);
  }

  /** Canvas2D has no shader programs to link; nothing to pre-build. */
  warmUp(): void {}

  getDebugSnapshot(): RadioDebugSnapshot {
    this.applyTelemetryWatchdog(performance.now());
    const stopped =
      this.isReducedMotion() ||
      this.frozen ||
      !this.active ||
      this.isPageHidden();
    return {
      renderer: 'canvas2d',
      scene: this.getResolvedScene(),
      compileOk: true,
      linkOk: true,
      glError: 0,
      timeDelta: stopped ? 0 : this.lastStepTimeDelta,
      displayRms: this.displayRms,
      renderScale: 1.0,
      contextLostCount: this.contextLostCount,
      active: this.active,
      reducedMotion: this.isReducedMotion(),
      frozen: this.frozen,
      backdropKind: this.backdropKind,
      stateRev: this.stateRev,
      softwareGl: true,
      rendererString: 'canvas2d',
      gpuFrameMs: 0,
      gpuTimerQuery: false,
      gpuQueryMs: null,
      lastDowngradeAt: 0,
      backdropLuma: this.backdropLuma,
      rafCount: this.rafCount,
      videoState: this.videoState,
      videoReadyState: this.videoEl?.readyState ?? 0,
      videoCommittedReadyState: this.videoCommittedReadyState,
      videoWidth: this.videoEl?.videoWidth ?? 0,
      videoHeight: this.videoEl?.videoHeight ?? 0,
      videoFramesPresented: this.videoFramesPresented,
      videoErrorCode: this.videoErrorCode,
      videoLoadMs: this.videoLoadMs,
      videoEvents: this.videoEvents.slice(),
    };
  }

  destroy(): void {
    this.destroyed = true;
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    this.osReducedMotionQuery?.removeEventListener('change', this.onReducedMotionChange);
    if (typeof document !== 'undefined') {
      document.removeEventListener('visibilitychange', this.onVisibilityChange);
    }
    this.releaseMedia();
  }

  private syncLoopState(): void {
    if (this.destroyed) return;
    // A paused radio is not a frozen radio (DESIGN §6.3): only reduced motion, the freeze toggle,
    // a parked stage, a hidden page and a state-less stage stop the loop.
    const shouldAnimate =
      this.state !== null &&
      this.active &&
      !this.isPageHidden() &&
      !this.frozen &&
      !this.isReducedMotion();
    if (!shouldAnimate) {
      this.lastStepTimeDelta = 0;
      if (this.rafId !== null) {
        cancelAnimationFrame(this.rafId);
        this.rafId = null;
      }
      if (!this.isPageHidden()) {
        this.drawFrame(0);
      }
      return;
    }
    if (this.rafId === null) {
      this.lastRafAt = performance.now();
      this.rafId = requestAnimationFrame(this.onRaf);
    }
  }

  private onRaf = (now: number): void => {
    this.rafId = null;
    if (
      this.destroyed ||
      !this.active ||
      this.isPageHidden() ||
      this.frozen ||
      this.isReducedMotion() ||
      this.state === null
    ) {
      this.lastStepTimeDelta = 0;
      return;
    }
    // Paused audio: keep the window breathing, but at ~20 fps (same throttle as the WebGL2 stage).
    if (this.isAmbientIdle() && now - this.lastAmbientFrameAt < AMBIENT_IDLE_MIN_INTERVAL_MS) {
      this.rafId = requestAnimationFrame(this.onRaf);
      return;
    }
    this.lastAmbientFrameAt = now;
    this.rafCount += 1;
    const dt = Math.min(0.05, Math.max(0.001, (now - this.lastRafAt) / 1000));
    this.lastRafAt = now;

    this.applyTelemetryWatchdog(now);
    const delta = dt * this.getTimeScale();
    this.animTime += delta;
    this.lastStepTimeDelta = delta;

    this.drawFrame(dt);
    this.rafId = requestAnimationFrame(this.onRaf);
  };

  private applyTelemetryWatchdog(now: number): void {
    if (this.lastTelemetryAt === 0) {
      this.displayRms = 0;
      return;
    }
    const elapsed = now - this.lastTelemetryAt;
    if (elapsed > 145) {
      this.targetRms = 0;
      this.displayRms = 0;
      this.bass = 0;
      this.onset = 0;
      this.pianoPulse = 0;
      this.cracklePulse = 0;
      this.bands.fill(0);
    } else if (elapsed > 120) {
      const k = Math.max(0, 1 - (elapsed - 120) / 25);
      this.displayRms = this.targetRms * k;
    } else if (!this.isReducedMotion() && !this.frozen) {
      this.displayRms += (this.targetRms - this.displayRms) * 0.25;
    }
  }

  private drawCoverMedia(
    ctx: CanvasRenderingContext2D,
    media: ImageBitmap | HTMLVideoElement,
    mediaW: number,
    mediaH: number,
    w: number,
    h: number,
    alpha = 1,
    blurPx = 0
  ): void {
    const imgAspect = mediaW / Math.max(1, mediaH);
    const viewAspect = w / Math.max(1, h);
    let dw = w;
    let dh = h;
    let dx = 0;
    let dy = 0;
    if (viewAspect > imgAspect) {
      dh = w / imgAspect;
      dy = (h - dh) * 0.5;
    } else {
      dw = h * imgAspect;
      dx = (w - dw) * 0.5;
    }
    ctx.save();
    ctx.globalAlpha = alpha;
    if (blurPx > 0.5 && 'filter' in ctx) {
      ctx.filter = `blur(${blurPx.toFixed(1)}px)`;
    }
    ctx.drawImage(media, dx, dy, dw, dh);
    ctx.restore();
  }

  // Dual-tone light field: the same two tones as the WebGL2 stage, as low washes over a
  // near-black floor (light behind smoked glass, never two opaque fills)
  private drawFluid(
    ctx: CanvasRenderingContext2D,
    w: number,
    h: number,
    palette: LampPalette2D
  ): void {
    const t = this.animTime * 0.05;
    const big = Math.max(w, h);
    ctx.fillStyle = '#050609';
    ctx.fillRect(0, 0, w, h);

    const blob = (cx: number, cy: number, radius: number, rgb: string, alpha: number) => {
      const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, radius);
      g.addColorStop(0, `rgba(${rgb}, ${alpha})`);
      g.addColorStop(0.55, `rgba(${rgb}, ${(alpha * 0.42).toFixed(3)})`);
      g.addColorStop(1, `rgba(${rgb}, 0)`);
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, w, h);
    };

    const deep = palette.fluidA.replace('#', '');
    const glow = palette.fluidB.replace('#', '');
    const rgbOf = (hex: string) =>
      `${parseInt(hex.slice(0, 2), 16)}, ${parseInt(hex.slice(2, 4), 16)}, ${parseInt(hex.slice(4, 6), 16)}`;
    const deepRgb = rgbOf(deep);
    const glowRgb = rgbOf(glow);

    blob(w * (0.24 + 0.07 * Math.sin(t)), h * (0.30 + 0.06 * Math.cos(t * 0.8)), big * 0.70, glowRgb, 0.26);
    blob(w * (0.82 + 0.06 * Math.cos(t * 0.7)), h * (0.76 + 0.07 * Math.sin(t * 0.9)), big * 0.62, glowRgb, 0.20);
    blob(w * (0.78 + 0.06 * Math.sin(t * 0.6)), h * (0.22 + 0.05 * Math.cos(t)), big * 0.66, deepRgb, 0.40);
    blob(w * (0.18 + 0.06 * Math.cos(t * 0.5)), h * (0.82 + 0.05 * Math.sin(t * 0.7)), big * 0.58, deepRgb, 0.34);
  }

  // Pure glass stage: near-black pane with one soft lamp glow and a slow glass sheen
  private drawPureStage(
    ctx: CanvasRenderingContext2D,
    w: number,
    h: number,
    palette: LampPalette2D
  ): void {
    ctx.fillStyle = '#050609';
    ctx.fillRect(0, 0, w, h);
    const big = Math.max(w, h);
    const t = this.animTime * 0.045;
    const gx = w * 0.24;
    const gy = h * 0.30;
    const glow = ctx.createRadialGradient(gx, gy, 0, gx, gy, big * 0.62);
    glow.addColorStop(0, `rgba(${palette.primaryRgb[0]}, ${palette.primaryRgb[1]}, ${palette.primaryRgb[2]}, 0.10)`);
    glow.addColorStop(1, 'rgba(0, 0, 0, 0)');
    ctx.fillStyle = glow;
    ctx.fillRect(0, 0, w, h);
    // Diagonal glass sheen
    const sheen = ctx.createLinearGradient(0, h, w * 0.9, 0);
    const pos = 0.5 + Math.sin(t) * 0.12;
    sheen.addColorStop(Math.max(0, pos - 0.28), 'rgba(220, 235, 255, 0)');
    sheen.addColorStop(pos, 'rgba(220, 235, 255, 0.022)');
    sheen.addColorStop(Math.min(1, pos + 0.28), 'rgba(220, 235, 255, 0)');
    ctx.fillStyle = sheen;
    ctx.fillRect(0, 0, w, h);
  }

  // Simplified Canvas2D point cloud (crisp squares, additive look) mirroring the WebGL2 presets
  private drawPointCloud(
    ctx: CanvasRenderingContext2D,
    w: number,
    h: number,
    scene: RadioSceneKind,
    palette: LampPalette2D,
    intensity: number
  ): void {
    const t = this.animTime;
    const aspect = w / Math.max(1, h);
    const count = Math.max(240, Math.round(1500 * this.densityScale));
    const [cr, cg, cb] = palette.coreRgb;
    const [pr, pg, pb] = palette.primaryRgb;
    const hash = (n: number) => {
      const x = Math.sin(n * 12.9898) * 43758.5453;
      return x - Math.floor(x);
    };
    const twinkle = (seed: number, rate: number) => Math.pow(0.5 + 0.5 * Math.sin(t * rate + seed * 6.2831), 6);
    const px = Math.max(1.5, 2.0 * this.dpr);
    // Side-placed shapes park left of the lyric card (same rule as the WebGL2 presets)
    const hasCard = this.textRect.w > 0.002 && this.textRect.h > 0.002;
    const cardLeft = hasCard ? (this.textRect.x - 0.5) * aspect : 0;
    const cardMidY = hasCard ? 1 - (this.textRect.y + this.textRect.h * 0.5) : 0.52;
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';

    if (scene === 'cover_mosaic') {
      // Sample the media into a coarse grid once, then paint it as points
      const cols = 96;
      const rows = 54;
      const key = `${this.bitmap ? 'b' + this.bitmap.width : this.videoEl ? 'v' : 'n'}`;
      if (!this.mosaicCache || this.mosaicCache.key !== key) {
        const off = document.createElement('canvas');
        off.width = cols;
        off.height = rows;
        const octx = off.getContext('2d');
        if (octx) {
          octx.fillStyle = '#050609';
          octx.fillRect(0, 0, cols, rows);
          try {
            if (this.videoEl && this.videoReady) {
              octx.drawImage(this.videoEl, 0, 0, cols, rows);
            } else if (this.bitmap) {
              octx.drawImage(this.bitmap, 0, 0, cols, rows);
            }
          } catch {
            // media not ready: dark mosaic
          }
          this.mosaicCache = { key, data: octx ? octx.getImageData(0, 0, cols, rows).data : null };
        }
      }
      const data = this.mosaicCache?.data;
      const cw = w / cols;
      const ch = h / rows;
      for (let i = 0; i < cols * rows; i++) {
        const x = i % cols;
        const y = Math.floor(i / cols);
        const r = data ? data[i * 4] : 8;
        const g = data ? data[i * 4 + 1] : 9;
        const b = data ? data[i * 4 + 2] : 12;
        const luma = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
        const a = 0.42 + 0.5 * luma;
        const s = Math.max(1.5, Math.min(cw, ch) * (0.22 + 0.16 * luma));
        ctx.fillStyle = `rgba(${r}, ${g}, ${b}, ${a.toFixed(3)})`;
        ctx.fillRect((x + 0.5) * cw - s / 2, (y + 0.5) * ch - s / 2, s, s);
      }
      ctx.restore();
      return;
    }

    for (let i = 0; i < count; i++) {
      const u = hash(i * 1.13 + 0.1);
      const v = hash(i * 2.71 + 1.7);
      const d = hash(i * 3.97 + 4.1);
      const r = hash(i * 5.31 + 9.2);
      let x = u;
      let y = v;
      let a = 0;
      let s = px;
      let col = `${cr}, ${cg}, ${cb}`;

      if (scene === 'dust_particles') {
        const cx = ((u + t * 0.011 * (0.55 + 0.45 * (1 - d)) + 0.5) % 1) - 0.5;
        const cy = v - 0.5;
        const bandY = -0.10 + Math.sin(cx * 2.6 + t * 0.07) * 0.085 + Math.sin(cx * 5.3 - t * 0.05) * 0.03;
        const current = Math.exp(-Math.pow((cy - bandY) / (0.085 + 0.05 * d), 2));
        if (r > 0.15 + intensity * 0.22 + current * 0.46) continue;
        x = 0.5 + cx * 1.1 + Math.sin(t * 0.05 + r * 20) * 0.01;
        y = 0.5 - cy * 1.1 + Math.cos(t * 0.04 + r * 17) * 0.01;
        a = 0.30 + 0.70 * twinkle(r, 0.5 + d * 1.4);
        s = px * (0.8 + Math.pow(d, 2.8) * 0.75);
      } else if (scene === 'star_river') {
        const lane = Math.floor(v * 6);
        if (lane < 5) {
          const flow = (hash(i * 7.7 + 3.3) + t * (0.026 + d * 0.05 + lane * 0.005)) % 1;
          x = 0.5 + (flow - 0.5) * 1.08;
          const lanePhase = lane * 1.31 + d * 0.42;
          const curve = Math.sin(flow * 6.2831 * (0.9 + lane * 0.07) + lanePhase + t * 0.22);
          const sway = Math.sin(flow * 12.566 + lanePhase * 1.7 - t * 0.13) * 0.22;
          y = 0.63 + (lane - 2) * 0.099 + (curve + sway) * (0.039 + lane * 0.0055) + (v * 6 - lane - 0.5) * 0.027 + (r - 0.5) * 0.009;
          a = Math.min(1, flow / 0.18) * Math.min(1, (1 - flow) / 0.18) * (0.34 + 0.66 * twinkle(r, 0.9 + d * 0.7));
        } else {
          x = u;
          y = 0.08 + v * 0.42;
          a = d < 0.3 + 0.4 * intensity ? 0.22 + 0.62 * twinkle(r, 0.4 + d) : 0;
        }
      } else if (scene === 'eclipse_halo') {
        const ring = Math.floor(v * 8);
        const ringN = (ring + 0.5) / 8;
        const local = v * 8 - ring;
        const theta = u * 6.2831 + ring * 0.47 + t * (0.035 + ringN * 0.026);
        const radius = (0.92 + ringN * 3.18 + (local - 0.5) * 0.24 + this.bass * 0.2) * 0.112;
        const ex = Math.cos(theta) * radius * (1.18 + ringN * 0.1);
        const ey = Math.sin(theta) * radius * (0.49 + ringN * 0.2);
        x = 0.5 + ex / aspect;
        y = 0.52 - ey;
        const ridge = Math.exp(-Math.pow((local - 0.5) / 0.2, 2));
        a = 0.22 + ridge * 0.78;
        col = ringN > 0.5 ? '238, 184, 97' : '122, 209, 255';
      } else if (scene === 'neon_drizzle') {
        const column = Math.floor(u * 52);
        const local = v * 29 - Math.floor(v * 29);
        const seed = hash(Math.floor(v * 29) * 13.7 + column * 3.3);
        const fall = (seed + t * (0.2 + hash(column * 7.31) * 0.38) * 0.42) % 1;
        x = (column + 0.5) / 52 + Math.sin(fall * 9 + column * 1.7) * 0.004;
        y = 0.60 - fall * 1.2 + local * (0.045 + d * 0.075);
        a = (1 - local) * (0.26 + 0.58 * (1 - local) + 0.2 * twinkle(r, 1.2 + seed));
        col = seed > 0.84 ? '255, 184, 77' : seed > 0.4 ? '255, 66, 161' : '51, 224, 255';
      } else if (scene === 'prism_flock') {
        const flock = Math.floor(v * 12);
        const fs = hash(flock * 23.73 + 4);
        const gx = (flock % 4) - 1.5;
        const gy = Math.floor(flock / 4) - 1;
        const mig = t * (0.018 + fs * 0.018);
        const cx = (gx * 2.42 + Math.sin(mig + fs * 8) * 0.48) * 0.2;
        const cy = (gy * 2.1 + Math.cos(mig * 0.83 + fs * 9) * 0.36) * 0.2;
        const side = u < 0.5 ? -1 : 1;
        const wingX = Math.abs(((u * 2) % 1) - 0.5) * 2;
        const row = v * 12 - flock;
        const flap = Math.sin(t * (0.72 + fs * 0.35) + flock * 1.7) * 0.34;
        const wx = side * wingX * (0.9 + 0.1 * row);
        const wy = wingX * (0.28 + flap * 0.55) * (1 - row * 0.85) - row * 0.1;
        const heading = -0.2 + (fs - 0.5) * 0.7;
        const rx = wx * Math.cos(heading) - wy * Math.sin(heading);
        const ry = wx * Math.sin(heading) + wy * Math.cos(heading);
        x = 0.5 + (cx + rx * 0.165) / aspect;
        y = 0.5 - (cy + ry * 0.165);
        a = 0.3 + 0.6 * Math.min(1, wingX * 3) * (1 - row);
        col = side < 0 ? '107, 240, 209' : '245, 158, 235';
      } else if (scene === 'abyssal_bloom') {
        const rr = Math.pow(v, 0.72);
        const theta = u * 6.2831 + rr * 0.72 + t * 0.018;
        const petal = 0.5 + 0.5 * Math.cos(theta * 9 - rr * 3.8);
        const radius = rr * (3.3 + this.bass * 0.3) * (0.78 + petal * 0.34) * 0.118;
        x = 0.5 + (Math.cos(theta) * radius) / aspect;
        y = 0.52 - Math.sin(theta) * radius * 0.82;
        a = (0.3 + petal * 0.4) * Math.min(1, rr / 0.1);
        col = rr > 0.64 ? '219, 247, 242' : rr > 0.3 ? '107, 92, 235' : '13, 51, 87';
      } else if (scene === 'sonic_topography') {
        const row = v;
        const band = Math.min(23, Math.floor(u * 24));
        const energy = (this.bands[band] ?? 0) * 0.6;
        const persp = 1 - row * 0.46;
        x = 0.5 + ((u - 0.5) * 1.7 * persp) / aspect;
        y = 0.86 - row * 0.44 - energy * 0.34 * (1 - row * 0.55);
        a = 0.38 + energy * 0.62;
        col = energy > 0.35 ? '255, 77, 36' : '13, 122, 255';
      } else if (scene === 'vinyl_orbit') {
        const R = 0.30;
        const k = R / 0.405;
        const vcx = Math.max(cardLeft - R * 0.8, -0.5 * aspect + R + 0.02);
        const vcy = cardMidY + 0.035;
        if (v < 0.045) {
          // Tonearm
          x = 0.5 + (vcx + 0.335 + (R * 0.86 - 0.335) * u) / aspect;
          y = vcy - (0.205 + (R * 0.13 - 0.205) * u);
          a = 0.30 + 0.34 * Math.max(0, (u - 0.9) * 10);
          s = px * (0.9 + 0.7 * Math.max(0, (u - 0.9) * 10));
        } else {
          const theta = u * 6.2831 + t * 0.26;
          let radius: number;
          if (v < 0.27) {
            radius = Math.sqrt(0.0004 + 0.0152 * ((v - 0.045) / 0.225)) * k;
            const print = 0.5 + 0.5 * Math.sin(radius * 520 + Math.sin(theta * 3) * 1.6);
            col = `${Math.round(pr + (cr - pr) * (0.25 + 0.55 * print))}, ${Math.round(pg + (cg - pg) * (0.25 + 0.55 * print))}, ${Math.round(pb + (cb - pb) * (0.25 + 0.55 * print))}`;
            a = 0.34 + 0.44 * print;
          } else {
            radius = (0.142 + (0.405 - 0.142) * (Math.floor(((v - 0.27) / 0.705) * 46) + 0.5) / 46) * k;
            const gr = radius / k;
            if ((gr > 0.214 && gr < 0.226) || (gr > 0.306 && gr < 0.318)) continue;
            const sheen = Math.pow(Math.abs(Math.cos(theta - 0.95)), 4);
            const pulse = Math.exp(-Math.pow((gr - ((t * 0.42) % 1) * 0.46) / 0.016, 2)) * this.bass;
            a = 0.22 + 0.70 * sheen + pulse * 0.5;
            col = sheen > 0.5 ? '236, 228, 214' : '153, 168, 199';
          }
          const fx = Math.cos(theta) * radius;
          const fy = Math.sin(theta) * radius * 0.42;
          const ct = Math.cos(-0.24);
          const st = Math.sin(-0.24);
          x = 0.5 + (vcx + fx * ct - fy * st) / aspect;
          y = vcy - (fx * st + fy * ct);
        }
      } else if (scene === 'tunnel_drum') {
        const ring = Math.floor(v * 20);
        const travel = ((ring + 0.5) / 20 + t * 0.05) % 1;
        const sc = 0.055 + (1.28 - 0.055) * travel;
        const theta = u * 6.2831 + ring * 0.24 + t * 0.05;
        x = 0.5 + (Math.cos(theta) * sc) / aspect;
        y = 0.5 - Math.sin(theta) * sc * 0.94;
        const arc = Math.pow(0.5 + 0.5 * Math.cos(theta - ring * 0.9 - t * 0.42), 2);
        a = Math.min(1, travel / 0.14) * Math.min(1, (1 - travel) / 0.16) * (0.34 + 0.66 * arc);
        s = px * (0.9 + 0.8 * travel);
        col = travel > 0.55 ? `${cr}, ${cg}, ${cb}` : '150, 168, 205';
      } else if (scene === 'planet') {
        const R = 0.168;
        const pcx = Math.max(cardLeft - R - 0.03, -0.5 * aspect + R + 0.07);
        const pcy = cardMidY - 0.05;
        const ct = Math.cos(0.36);
        const st = Math.sin(0.36);
        if (v < 0.6) {
          const lat = Math.asin(Math.max(-0.999, Math.min(0.999, (v / 0.6) * 2 - 1)));
          const lon = u * 6.2831 + t * 0.14;
          const nx = Math.cos(lat) * Math.cos(lon);
          const ny = Math.sin(lat);
          const nz = Math.cos(lat) * Math.sin(lon);
          const rx = nx * ct - ny * st;
          const ry = nx * st + ny * ct;
          const lambert = rx * -0.74 + ry * 0.44 + nz * 0.5;
          const lit = Math.max(0, Math.min(1, (lambert + 0.1) / 0.72));
          const band = 0.5 + 0.5 * Math.sin(lat * 13 + Math.sin(lon * 2 + t * 0.17) * 0.45);
          if (nz < -0.25) continue;
          x = 0.5 + (pcx + rx * R) / aspect;
          y = pcy - ry * R;
          a = (0.05 + 0.8 * lit) * (0.55 + 0.45 * band);
          col = band > 0.5 ? '237, 204, 153' : '102, 133, 184';
        } else {
          const uu = (v - 0.6) / 0.4;
          const theta = u * 6.2831 + t * (0.09 - 0.035 * uu);
          const rho = (1.34 + (2.22 - 1.34) * Math.pow(uu, 0.85)) * R;
          if (rho > 1.9 * R && rho < 1.965 * R) continue;
          const qx = Math.cos(theta) * rho;
          const qz = Math.sin(theta) * rho;
          const py = -qz * Math.sin(0.4);
          const pz = qz * Math.cos(0.4);
          const rx = qx * ct - py * st;
          const ry = qx * st + py * ct;
          if (pz < 0 && Math.hypot(rx, ry) < R) continue;
          x = 0.5 + (pcx + rx) / aspect;
          y = pcy - ry;
          a = 0.2 + 0.62 * Math.pow(Math.abs(Math.cos(theta - 0.55)), 2);
          col = '204, 230, 255';
        }
      }

      if (a <= 0.01) continue;
      ctx.fillStyle = `rgba(${col}, ${Math.min(1, a * (0.55 + 0.45 * intensity)).toFixed(3)})`;
      ctx.fillRect(x * w - s / 2, y * h - s / 2, s, s);
    }
    ctx.restore();
  }

  // One water bead: translucent body, thin dark meniscus, pinpoint lamp glint
  private drawBead(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    r: number,
    alpha: number
  ): void {
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.fillStyle = `rgba(255, 255, 255, ${(0.09 * alpha).toFixed(3)})`;
    ctx.fill();
    ctx.lineWidth = Math.max(0.6, r * 0.13);
    ctx.strokeStyle = `rgba(6, 8, 12, ${(0.30 * alpha).toFixed(3)})`;
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(x - r * 0.34, y - r * 0.34, Math.max(0.5, r * 0.20), 0, Math.PI * 2);
    ctx.fillStyle = `rgba(255, 255, 255, ${(0.45 * alpha).toFixed(3)})`;
    ctx.fill();
  }

  private drawRain(
    ctx: CanvasRenderingContext2D,
    w: number,
    h: number,
    intensity: number,
    palette: LampPalette2D
  ): void {
    const t = this.animTime * 0.2;
    const minDim = Math.min(w, h);
    const visible = 0.22 + intensity * 0.78;
    const [cr, cg, cb] = palette.coreRgb;

    for (const d of this.rainDrops) {
      if (d.rank > visible) continue;
      const life = (t + d.phase) % 1;
      const fade = Math.min(1, life / 0.03) * Math.min(1, (1 - life) / 0.03);
      if (fade <= 0.02) continue;

      const r = d.r * this.dpr * (0.65 + 0.35 * intensity);
      let x = d.x * w;
      let y = d.y * h;

      if (d.slide > 0) {
        // Linger, then slide: slow creep for 85% of the cycle, quick drop for the rest
        const creep = life < 0.85 ? life / 0.85 : 1 - (life - 0.85) / 0.15;
        const eased = creep * creep * (3 - 2 * creep);
        y = ((d.y + eased * 0.14 * d.slide) % 1) * h;
        x += Math.sin((y / minDim) * 20 + d.phase * 6.2832) * 3.5 * this.dpr;

        // Tapered wiped trail above the drop
        const trailLen = minDim * 0.05 * d.slide;
        const grad = ctx.createLinearGradient(x, y - r, x, y - r - trailLen);
        grad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${(0.09 * fade).toFixed(3)})`);
        grad.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
        ctx.strokeStyle = grad;
        ctx.lineWidth = Math.max(1, r * 0.42);
        ctx.beginPath();
        ctx.moveTo(x, y - r);
        ctx.lineTo(x, y - r - trailLen);
        ctx.stroke();
      }

      this.drawBead(ctx, x, y, r, fade);
    }
  }

  // Canvas2D stand-ins for the single-pass healing scenes (WebGL2 is the real renderer).
  private drawHealingScene(
    ctx: CanvasRenderingContext2D,
    w: number,
    h: number,
    scene: RadioSceneKind,
    palette: LampPalette2D,
    intensity: number
  ): void {
    const t = this.animTime;
    const [cr, cg, cb] = palette.coreRgb;
    const hash = (n: number) => {
      const x = Math.sin(n * 12.9898) * 43758.5453;
      return x - Math.floor(x);
    };
    const minDim = Math.min(w, h);
    ctx.save();
    ctx.globalCompositeOperation = 'lighter';

    if (scene === 'aurora_veil') {
      for (let i = 0; i < 4; i++) {
        const cx = w * (0.2 + 0.2 * i + 0.05 * Math.sin(t * 0.05 + i));
        const top = h * (0.08 + 0.05 * Math.sin(t * 0.05 + i * 2));
        const bandW = w * 0.36;
        const a = (0.10 + 0.08 * intensity) * (1 - 0.2 * i);
        const grad = ctx.createLinearGradient(0, top, 0, top + h * 0.55);
        grad.addColorStop(0, `rgba(60, 190, 160, ${a.toFixed(3)})`);
        grad.addColorStop(0.55, `rgba(112, 96, 190, ${(a * 0.6).toFixed(3)})`);
        grad.addColorStop(1, 'rgba(60, 190, 160, 0)');
        ctx.fillStyle = grad;
        ctx.fillRect(cx - bandW / 2, top, bandW, h * 0.55);
        for (let j = 0; j < 18; j++) {
          const rx = cx - bandW / 2 + (j / 18) * bandW;
          ctx.fillStyle = `rgba(150, 230, 210, ${Math.max(0.01, 0.03 + 0.04 * Math.sin(t * 0.12 + j + i)).toFixed(3)})`;
          ctx.fillRect(rx, top, Math.max(1.5, w * 0.003), h * 0.34);
        }
      }
    } else if (scene === 'firefly_glade') {
      for (let i = 0; i < 48; i++) {
        const u = hash(i * 1.13 + 0.1);
        const v = hash(i * 2.71 + 1.7);
        const r = hash(i * 3.97 + 4.1);
        const x = (u + 0.05 * Math.sin(t * 0.11 + i)) * w;
        const y = h * (0.35 + 0.6 * v);
        const breathe = Math.max(0.05, Math.pow(0.5 + 0.5 * Math.sin(t * (0.35 + 0.25 * r) + i), 2));
        const rad = (3 + 6 * r) * this.dpr;
        const g = ctx.createRadialGradient(x, y, 0, x, y, rad);
        g.addColorStop(0, `rgba(190, 225, 120, ${(0.55 * breathe).toFixed(3)})`);
        g.addColorStop(1, 'rgba(190, 225, 120, 0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(x, y, rad, 0, Math.PI * 2);
        ctx.fill();
      }
    } else if (scene === 'mist_shafts') {
      for (let i = 0; i < 6; i++) {
        const ang = 0.15 + i * 0.11 + 0.03 * Math.sin(t * 0.02 + i);
        const a = (0.07 + 0.05 * intensity) * (0.6 + 0.4 * Math.sin(t * 0.05 + i * 1.7));
        const grad = ctx.createLinearGradient(0, 0, w * 0.9, h * 0.9);
        grad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${a.toFixed(3)})`);
        grad.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.lineTo(Math.cos(ang) * w * 1.4, Math.sin(ang) * w * 1.4);
        ctx.lineTo(Math.cos(ang + 0.07) * w * 1.4, Math.sin(ang + 0.07) * w * 1.4);
        ctx.closePath();
        ctx.fill();
      }
      for (let i = 0; i < 2; i++) {
        const gx = w * (0.35 + 0.3 * i + 0.05 * Math.sin(t * 0.012 + i));
        const gy = h * (0.42 + 0.18 * i);
        const g = ctx.createRadialGradient(gx, gy, 0, gx, gy, minDim * 0.55);
        g.addColorStop(0, 'rgba(205, 220, 235, 0.06)');
        g.addColorStop(1, 'rgba(205, 220, 235, 0)');
        ctx.fillStyle = g;
        ctx.fillRect(0, 0, w, h);
      }
    } else if (scene === 'snowfall_hush') {
      for (let i = 0; i < 90; i++) {
        const u = hash(i * 1.13 + 0.1);
        const v = hash(i * 2.71 + 1.7);
        const d = hash(i * 3.97 + 4.1);
        const speed = 0.035 + 0.05 * d;
        const y = ((v + t * speed) % 1) * h;
        const x = (u + 0.02 * Math.sin(t * 0.5 + i)) * w;
        const rad = (1.5 + 3.5 * (1 - d)) * this.dpr;
        ctx.fillStyle = `rgba(225, 235, 255, ${(0.20 + 0.45 * (1 - d)).toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(x, y, rad, 0, Math.PI * 2);
        ctx.fill();
      }
      for (const [cx, cy] of [[0, 0], [w, 0], [0, h], [w, h]] as const) {
        const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, minDim * 0.6);
        g.addColorStop(0, 'rgba(200, 220, 255, 0.09)');
        g.addColorStop(1, 'rgba(200, 220, 255, 0)');
        ctx.fillStyle = g;
        ctx.fillRect(0, 0, w, h);
      }
    } else if (scene === 'ink_wash_hills') {
      for (let layer = 0; layer < 4; layer++) {
        const near = layer / 3;
        const base = h * (0.34 + 0.5 * near);
        const amp = h * (0.04 + 0.09 * near);
        const f1 = 0.006 - 0.003 * near;
        const grad = ctx.createLinearGradient(0, base - amp, 0, base + h * 0.22);
        const a = 0.16 + 0.36 * near;
        grad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${a.toFixed(3)})`);
        grad.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
        ctx.fillStyle = grad;
        ctx.beginPath();
        ctx.moveTo(0, h);
        for (let x = 0; x <= w; x += Math.max(4, w / 120)) {
          const s = layer * 2.3;
          const y = base + amp * (Math.sin(x * f1 + s) + 0.5 * Math.sin(x * f1 * 2.3 + 2 * s) + 0.25 * Math.sin(x * f1 * 4.7 + 3 * s));
          ctx.lineTo(x, y);
        }
        ctx.lineTo(w, h);
        ctx.closePath();
        ctx.fill();
      }
    } else if (scene === 'tide_lull') {
      const sea = ctx.createLinearGradient(0, h * 0.52, 0, h);
      sea.addColorStop(0, 'rgba(8, 12, 20, 0.32)');
      sea.addColorStop(1, 'rgba(8, 12, 20, 0.16)');
      ctx.globalCompositeOperation = 'source-over';
      ctx.fillStyle = sea;
      ctx.fillRect(0, h * 0.52, w, h * 0.48);
      ctx.globalCompositeOperation = 'lighter';
      for (let i = 0; i < 3; i++) {
        const ph = (t * 0.07 + i * 0.37) % 1;
        const eased = ph * ph * (3 - 2 * ph);
        const y = h * (0.92 - 0.30 * eased);
        const amp = 0.35 + 0.65 * Math.sin(ph * Math.PI);
        ctx.strokeStyle = `rgba(215, 230, 245, ${(0.08 + 0.14 * amp).toFixed(3)})`;
        ctx.lineWidth = 2 * this.dpr;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.quadraticCurveTo(w * 0.5, y + 6 * this.dpr * Math.sin(t * 0.3 + i), w, y);
        ctx.stroke();
      }
    } else if (scene === 'jellyfish_drift') {
      for (let i = 0; i < 3; i++) {
        const u = hash(i * 7.13 + 0.5);
        const v = hash(i * 3.31 + 1.9);
        const pulse = 0.5 + 0.5 * Math.sin(t * (1.05 + 0.15 * u) + i * 1.9);
        const r = minDim * (0.06 + 0.09 * v);
        const x = w * (0.2 + 0.6 * u) + 0.03 * w * Math.sin(t * 0.07 + i);
        const y = ((v + t * (0.012 + 0.008 * u)) % 1) * h;
        ctx.save();
        ctx.translate(x, y);
        ctx.scale(1 + 0.18 * pulse, 1);
        const g = ctx.createRadialGradient(0, 0, r * 0.2, 0, 0, r);
        g.addColorStop(0, 'rgba(150, 220, 235, 0.08)');
        g.addColorStop(1, 'rgba(150, 220, 235, 0.34)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(0, 0, r, Math.PI, 0);
        ctx.quadraticCurveTo(0, r * 0.35, -r, 0);
        ctx.fill();
        ctx.strokeStyle = 'rgba(150, 220, 235, 0.22)';
        ctx.lineWidth = 1.2 * this.dpr;
        for (let k = 0; k < 4; k++) {
          const kx = (k - 1.5) * r * 0.32;
          ctx.beginPath();
          ctx.moveTo(kx, r * 0.1);
          ctx.quadraticCurveTo(kx + r * 0.2 * Math.sin(t * 0.8 + k + i), r * 0.9, kx + r * 0.1, r * 1.6);
          ctx.stroke();
        }
        ctx.restore();
      }
    } else if (scene === 'sakura_drift') {
      for (let i = 0; i < 60; i++) {
        const u = hash(i * 1.13 + 0.1);
        const v = hash(i * 2.71 + 1.7);
        const r = hash(i * 3.97 + 4.1);
        const fall = 0.03 + 0.04 * r;
        const x = (((u - t * 0.008 + 0.03 * Math.sin(t * 0.2 + i)) % 1) + 1) % 1 * w;
        const y = ((v + t * fall) % 1) * h;
        const ang = t * (0.25 + 0.35 * r) + r * 6.2831;
        const flip = 0.35 + 0.65 * Math.abs(Math.sin(t * (0.3 + 0.25 * r) + u * 20));
        const rad = (3 + 5 * (1 - r)) * this.dpr;
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(ang);
        ctx.scale(1, flip);
        ctx.fillStyle = `rgba(250, 214, 222, ${(0.22 + 0.3 * (1 - r)).toFixed(3)})`;
        ctx.beginPath();
        ctx.ellipse(0, 0, rad, rad * 0.62, 0, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }
    } else if (scene === 'leaf_shadows') {
      // A slanted patch of window light, then the leaves that block it (source-over so they can
      // darken the patch; the WebGL2 scene carves the same patch with thresholded noise).
      const patchGrad = ctx.createLinearGradient(w * 0.10, h * 0.06, w * 0.80, h * 0.90);
      const pa = 0.07 + 0.08 * intensity;
      patchGrad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${pa.toFixed(3)})`);
      patchGrad.addColorStop(0.6, `rgba(${cr}, ${cg}, ${cb}, ${(pa * 0.5).toFixed(3)})`);
      patchGrad.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
      ctx.fillStyle = patchGrad;
      ctx.fillRect(0, 0, w, h);
      ctx.globalCompositeOperation = 'source-over';
      for (let i = 0; i < 22; i++) {
        const u = hash(i * 1.13 + 0.1);
        const v = hash(i * 2.71 + 1.7);
        const r = hash(i * 3.97 + 4.1);
        const x = w * (0.14 + 0.62 * u) + Math.sin(t * 0.05 + i) * w * 0.006;
        const y = h * (0.10 + 0.70 * v) + Math.cos(t * 0.045 + i * 1.3) * h * 0.006;
        const rad = minDim * (0.035 + 0.050 * r);
        ctx.fillStyle = `rgba(8, 7, 6, ${(0.16 + 0.16 * r).toFixed(3)})`;
        ctx.beginPath();
        ctx.ellipse(x, y, rad, rad * 0.55, 0.4 + r * 1.6, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalCompositeOperation = 'lighter';
    } else if (scene === 'tea_steam') {
      // Three strands of steam rising from a cup low and left of the lyric card.
      const srcX = w * 0.5 - 0.34 * h;
      const srcY = h * 0.76;
      for (let s = 0; s < 3; s++) {
        const lean = [0.10, -0.06, 0.02][s];
        const seed = [1.3, 4.7, 8.9][s];
        const weight = [1.0, 0.8, 0.6][s];
        for (let k = 0; k < 20; k++) {
          const rise = k / 19;
          const wob = Math.sin(rise * 5.2 - t * 0.11 + seed) * (0.03 + 0.26 * rise);
          const x = srcX + (lean * rise + wob * 0.35) * h + (s - 1) * h * 0.035;
          const y = srcY - rise * h * 0.86;
          const rad = (0.018 + 0.115 * rise) * h;
          const a = weight * Math.exp(-rise * 1.7) * (0.12 + 0.14 * intensity);
          const g = ctx.createRadialGradient(x, y, 0, x, y, rad);
          g.addColorStop(0, `rgba(220, 230, 238, ${a.toFixed(3)})`);
          g.addColorStop(1, 'rgba(220, 230, 238, 0)');
          ctx.fillStyle = g;
          ctx.fillRect(x - rad, y - rad, rad * 2, rad * 2);
        }
      }
      const cup = ctx.createRadialGradient(srcX, srcY, 0, srcX, srcY, minDim * 0.07);
      cup.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, 0.16)`);
      cup.addColorStop(1, `rgba(${cr}, ${cg}, ${cb}, 0)`);
      ctx.fillStyle = cup;
      ctx.fillRect(srcX - minDim * 0.07, srcY - minDim * 0.025, minDim * 0.14, minDim * 0.05);
    } else if (scene === 'candle_screen') {
      // One candle behind a slatted screen: the glow is additive, the slats occlude it.
      const cx = w * 0.5 - 0.20 * h;
      const cy = h * 0.70;
      const flicker = 1 + 0.07 * Math.sin(t * 4.4) + 0.04 * Math.sin(t * 1.9 + 1.3);
      const rad = Math.max(w, h) * 0.62;
      const glow = ctx.createRadialGradient(cx, cy, 0, cx, cy, rad);
      const a = (0.12 + 0.12 * intensity) * flicker;
      glow.addColorStop(0, `rgba(255, 190, 110, ${a.toFixed(3)})`);
      glow.addColorStop(0.5, `rgba(230, 140, 70, ${(a * 0.35).toFixed(3)})`);
      glow.addColorStop(1, 'rgba(230, 140, 70, 0)');
      ctx.fillStyle = glow;
      ctx.fillRect(0, 0, w, h);
      ctx.globalCompositeOperation = 'source-over';
      const pitch = h / 11;
      ctx.fillStyle = 'rgba(8, 6, 5, 0.55)';
      for (let i = -6; i <= 6; i++) {
        ctx.fillRect(w * 0.5 + i * pitch - pitch * 0.11, 0, pitch * 0.22, h);
      }
      ctx.fillRect(0, h * 0.44 - h * 0.006, w, h * 0.012);
      ctx.globalCompositeOperation = 'lighter';
    }
    ctx.restore();
  }

  private drawFrame(dt: number): void {
    const ctx = this.ctx;
    if (!ctx) return;

    const w = this.canvas.width;
    const h = this.canvas.height;
    const palette = LAMP_PALETTES_2D[this.state?.lamp_color ?? 'amber'] ?? LAMP_PALETTES_2D.amber;
    const scene = this.getResolvedScene();
    const isRain = scene === 'rain_glass';
    const intensity = Math.max(0, Math.min(1, this.state?.visual.intensity ?? 0.68));
    const mist = Math.max(0, Math.min(1, this.state?.visual.mist ?? 0.42));
    const hasMedia = Boolean(
      (this.videoEl && this.videoReady) || this.bitmap
    );
    const backdropMode = this.state?.visual.backdrop_mode ?? 'pure';
    const isPointCloud = (POINT_CLOUD_SCENES as readonly string[]).includes(scene);
    const isMosaic = scene === 'cover_mosaic';
    const isHealing = HEALING_SCENE_KINDS.includes(scene);

    // 1. Backdrop: pure glass (default), dual-tone fluid, or cover-fitted media
    if (backdropMode === 'pure' || (!hasMedia && backdropMode !== 'fluid')) {
      this.drawPureStage(ctx, w, h, palette);
    } else if (backdropMode === 'fluid' || !hasMedia) {
      this.drawFluid(ctx, w, h, palette);
    } else {
      // Rain fogs the pane; the mosaic hides the photo and rebuilds it from points; the healing
      // scenes dim the artwork so the effect stays the hero (same rule as the WebGL2 stage).
      const blurPx = isRain ? mist * 9 * this.dpr : 0;
      const mediaAlpha = Math.max(0.08, Math.min(1, this.dimFactor));
      const alpha = isMosaic ? 0.07 * this.dimFactor : isHealing ? mediaAlpha * 0.62 : mediaAlpha;
      if (this.videoEl && this.videoReady && this.videoEl.readyState >= 2) {
        try {
          this.drawCoverMedia(
            ctx,
            this.videoEl,
            this.videoEl.videoWidth || w,
            this.videoEl.videoHeight || h,
            w,
            h,
            alpha,
            blurPx
          );
        } catch (err) {
          this.releaseVideoElement();
          this.backdropKind = 'none';
          this.options.onBackdropError?.(err instanceof Error ? err.message : String(err));
        }
      } else if (this.bitmap) {
        this.drawCoverMedia(ctx, this.bitmap, this.bitmap.width, this.bitmap.height, w, h, alpha, blurPx);
      }
    }

    // 2. Soft warm desk lamp halo (kept off the rain pane so the glass stays clean)
    const [pr, pg, pb] = palette.primaryRgb;
    const [cr, cg, cb] = palette.coreRgb;
    if (!isRain && !isPointCloud && scene !== 'pure_glass') {
      const lx = w * 0.28;
      const ly = h * 0.32;
      const rad = Math.max(w, h) * (0.48 + 0.05 * this.breathFactor);
      const halo = ctx.createRadialGradient(lx, ly, 0, lx, ly, rad);
      const haloAlpha = (0.20 + this.displayRms * 0.08) * this.dimFactor;
      halo.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${(haloAlpha * 0.65).toFixed(3)})`);
      halo.addColorStop(0.45, `rgba(${pr}, ${pg}, ${pb}, ${haloAlpha.toFixed(3)})`);
      halo.addColorStop(1, `rgba(${pr}, ${pg}, ${pb}, 0)`);
      ctx.fillStyle = halo;
      ctx.fillRect(0, 0, w, h);
    }

    // 4. Scene-specific Canvas2D layers
    ctx.save();
    if (scene === 'hearth_ember') {
      // Lower hearth glow bed
      const hRad = Math.max(w, h) * 0.44;
      const hearthGrad = ctx.createRadialGradient(w * 0.5, h * 0.98, 0, w * 0.5, h * 0.98, hRad);
      const pulse = Math.min(0.2, (this.cracklePulse * 0.14 + this.onset * 0.08));
      const hAlpha = (0.24 + pulse) * this.dimFactor;
      hearthGrad.addColorStop(0, `rgba(${cr}, ${cg}, ${cb}, ${(hAlpha * 0.7).toFixed(3)})`);
      hearthGrad.addColorStop(0.45, `rgba(224, 109, 83, ${hAlpha.toFixed(3)})`);
      hearthGrad.addColorStop(1, 'rgba(224, 109, 83, 0)');
      ctx.fillStyle = hearthGrad;
      ctx.fillRect(0, 0, w, h);

      // Rising convective ember sparks
      const draftSpeed = 1 + this.cracklePulse * 0.8 + this.onset * 0.4;
      for (const p of this.particles) {
        if (dt > 0) {
          p.x = (p.x + Math.sin(this.animTime * 1.1 + p.phase + p.y * 5) * 0.025 * dt + 1) % 1;
          p.y = (p.y - p.vy * 1.15 * draftSpeed * dt + 1) % 1;
        }
        const life = Math.sin(p.y * Math.PI);
        const alpha = Math.max(0.03, p.alpha * 1.3 * life);
        ctx.fillStyle = p.phase > 3.1 ? `rgba(${cr}, ${cg}, ${cb}, ${alpha.toFixed(3)})` : `rgba(224, 118, 72, ${alpha.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(p.x * w, p.y * h, Math.max(1.2, p.size * 0.72) * this.dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    } else if (scene === 'moonlit_caustics') {
      // Vertical fluted / reeded glass ribs (长虹玻璃)
      const mist = this.state?.visual.mist ?? 0.42;
      const fluteCount = Math.round(24 + mist * 18);
      const fluteW = w / fluteCount;
      for (let i = 0; i < fluteCount; i++) {
        ctx.fillStyle = i % 2 === 0 ? 'rgba(130, 168, 206, 0.045)' : 'rgba(22, 17, 14, 0.05)';
        ctx.fillRect(i * fluteW, 0, fluteW * 0.55, h);
      }

      // Ripples or 4-7-8 calm tidal ring
      const isBreathe478 = this.state?.lamp_mode === 'breathe_478';
      if (isBreathe478) {
        const tidalR = Math.min(w, h) * (0.16 + 0.16 * this.breathFactor);
        ctx.strokeStyle = `rgba(148, 184, 218, ${(0.22 + 0.12 * this.breathFactor).toFixed(3)})`;
        ctx.lineWidth = 2.0 * this.dpr;
        ctx.beginPath();
        ctx.arc(w * 0.5, h * 0.5, tidalR, 0, Math.PI * 2);
        ctx.stroke();
      } else {
        for (const rp of this.ripples) {
          if (rp.strength <= 0.001) continue;
          const age = this.animTime - rp.birthTime;
          if (age < 0 || age > 5.5) continue;
          const radPx = (0.03 + age * 0.24) * Math.min(w, h);
          const alpha = Math.max(0, Math.exp(-age * 0.6) * 0.24 * rp.strength);
          if (alpha > 0.005) {
            ctx.strokeStyle = `rgba(148, 184, 218, ${alpha.toFixed(3)})`;
            ctx.lineWidth = 1.4 * this.dpr;
            ctx.beginPath();
            ctx.arc(rp.cx * w, (1 - rp.cy) * h, radPx, 0, Math.PI * 2);
            ctx.stroke();
          }
        }
      }
    } else if (isRain) {
      this.drawRain(ctx, w, h, intensity, palette);
    } else if (isHealing) {
      this.drawHealingScene(ctx, w, h, scene, palette, intensity);
    } else if (isPointCloud) {
      this.drawPointCloud(ctx, w, h, scene, palette, intensity);
    } else {
      for (const p of this.particles) {
        if (dt > 0) {
          p.x = (p.x + (p.vx + Math.sin(this.animTime * 0.5 + p.phase) * 0.01) * dt + 1) % 1.0;
          p.y = (p.y - p.vy * 0.35 * dt + 1) % 1.0;
        }
        const px = p.x * w;
        const py = p.y * h;
        ctx.fillStyle = `rgba(${pr}, ${pg}, ${pb}, ${p.alpha.toFixed(3)})`;
        ctx.beginPath();
        ctx.arc(px, py, p.size * this.dpr, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    // Gentle audio-reactive arcs (skipped on the rain pane)
    if (!isRain && !isPointCloud && scene !== 'pure_glass' && this.displayRms > 0.005) {
      ctx.strokeStyle = `rgba(${pr}, ${pg}, ${pb}, ${(0.12 + this.displayRms * 0.14).toFixed(3)})`;
      ctx.lineWidth = 1.2 * this.dpr;
      for (let i = 0; i < 3; i++) {
        const r = Math.min(w, h) * (0.16 + i * 0.08 + this.displayRms * 0.04);
        ctx.beginPath();
        ctx.arc(w * 0.5, h * 0.5, r, -0.35 * Math.PI, 0.35 * Math.PI);
        ctx.stroke();
      }
    }
    ctx.restore();

    // 5. High-contrast warm walnut glass card backdrop over textRect
    if (this.textRect.w > 0.002 && this.textRect.h > 0.002) {
      const rx = this.textRect.x * w;
      const ry = (1 - this.textRect.y - this.textRect.h) * h;
      const rw = this.textRect.w * w;
      const rh = this.textRect.h * h;
      const radius = Math.min(18 * this.dpr, rw * 0.1, rh * 0.1);
      ctx.save();
      ctx.beginPath();
      ctx.roundRect(rx, ry, rw, rh, radius);
      ctx.fillStyle = `rgba(22, 17, 14, ${(0.56 + (this.state?.visual.glass_opacity ?? 0.52) * 0.24).toFixed(2)})`;
      ctx.fill();
      ctx.strokeStyle = `rgba(${pr}, ${pg}, ${pb}, 0.28)`;
      ctx.lineWidth = Math.max(1, this.dpr);
      ctx.stroke();
      ctx.restore();
    }
  }
}
