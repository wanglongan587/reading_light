import type { RadioBridgeState } from '../bridge.generated';
import { RADIO_TELEMETRY_INDEX } from '../bridge.generated';
import {
  AMBIENT_IDLE_MIN_INTERVAL_MS,
  AMBIENT_IDLE_TIME_SCALE,
  RadioFallback2DRenderer,
  measureBackdropLuma,
  publishBackdropLuma,
  resolveRadioScene,
  type RadioSceneKind,
} from './fallback2d';
import {
  BACKDROP_FRAG_SHADER,
  FULLSCREEN_VERT_SHADER,
  UBO_BINDING_POINT,
  UBO_BYTE_LENGTH,
  UBO_FLOAT_COUNT,
} from './shaders/common';
import {
  createPointSeedData,
  POINT_CLOUD_FRAG_SHADER,
  POINT_CLOUD_VERT_SHADER,
  DUST_VERT_SHADER,
  POINT_COMPOSITE_FRAG_SHADER,
  POINT_DEFAULT_COUNT,
  POINT_SEED_TEX_HEIGHT,
  POINT_SEED_TEX_WIDTH,
  pointPresetIndex,
} from './shaders/pointCloud';
import {
  createHearthSeedData,
  HEARTH_COMPOSITE_FRAG_SHADER,
  HEARTH_DEFAULT_COUNT,
  HEARTH_EMBER_FRAG_SHADER,
  HEARTH_EMBER_VERT_SHADER,
  HEARTH_SEED_TEX_HEIGHT,
  HEARTH_SEED_TEX_WIDTH,
} from './shaders/hearthEmber';
import { MOONLIT_CAUSTICS_FRAG_SHADER } from './shaders/moonlitCaustics';
import { RAIN_GLASS_FRAG_SHADER, RAIN_MASK_FRAG_SHADER } from './shaders/rainGlass';
import { fullscreenScene } from './scenes';

export type RadioRendererKind = 'webgl2' | 'canvas2d';

/**
 * Renderer strings that mean "no GPU": SwiftShader / llvmpipe today, and Microsoft WARP or the
 * Basic Render Driver once Chromium replaces the SwiftShader WebGL fallback (Chrome Platform
 * Status: "Remove SwiftShader fallback", desktop milestone 139, plus the Windows WARP experiment).
 * `softwareGl` only ever lowers quality, so a false positive costs glass, never correctness.
 */
const SOFTWARE_RENDERER_RE =
  /swiftshader|llvmpipe|softpipe|lavapipe|software|basic render|\bwarp\b|microsoft basic/i;

/** Pure so a test can cover the renderer strings without a live context. */
export function isSoftwareRendererName(name: string): boolean {
  return SOFTWARE_RENDERER_RE.test(name);
}

export interface RadioTextRect {
  x: number; // WebGL UV bottom-left origin [0..1]
  y: number; // WebGL UV bottom-left origin [0..1] (1.0 - domBottom / vh)
  w: number;
  h: number;
}

export interface RadioDebugSnapshot {
  renderer: RadioRendererKind;
  scene: string;
  compileOk: boolean;
  linkOk: boolean;
  glError: number;
  timeDelta: number; // elapsed animation uTime delta from previous step; 0 when reducedMotion || frozen || !active || paused-idle
  displayRms: number;
  renderScale: number;
  contextLostCount: number;
  active: boolean;
  reducedMotion: boolean;
  frozen: boolean;
  backdropKind: string;
  stateRev: number;
  /** True when WebGL runs on a software rasteriser (SwiftShader / llvmpipe / WARP): CSS glass stays in soft mode. */
  softwareGl: boolean;
  /** Raw UNMASKED_RENDERER_WEBGL string, or "unavailable" when the debug extension is blocked. */
  rendererString: string;
  /** EWMA of the GPU fence latency in ms (the governor input); 0 on the Canvas2D fallback. */
  gpuFrameMs: number;
  /** True when EXT_disjoint_timer_query_webgl2 is available and feeding the governor. */
  gpuTimerQuery: boolean;
  /** EWMA of the TIME_ELAPSED query in ms, or null when no valid sample has landed yet. */
  gpuQueryMs: number | null;
  /** Wall clock (performance.now) of the last downgrade; upgrades are locked out until it ages out. */
  lastDowngradeAt: number;
  /** 95th-percentile relative luminance of the backdrop picture, or null when none is showing. */
  backdropLuma: number | null;
  /** Read-only Stage 08 diagnostics for zero-idle & video switching verification. */
  rafCount: number;
  videoState: 'idle' | 'loading' | 'ready' | 'error';
  videoReadyState: number;
  videoCommittedReadyState: number;
  videoWidth: number;
  videoHeight: number;
  videoFramesPresented: number;
  videoErrorCode: number;
  videoLoadMs: number;
  videoEvents: string[];
}

export interface RadioRendererOptions {
  onRendererKindChange?: (kind: RadioRendererKind) => void;
  onBackdropError?: (reason: string) => void;
  particleDensityScale?: number; // default 1.0 (allows test overrides if needed)
  renderScaleLock?: number; // dev/verification only: pin the backing scale (disables the governor)
  fullDensity?: boolean; // dev/verification only: draw the full cloud + dispersion even on software GL
}

export interface RadioRenderer {
  readonly kind: RadioRendererKind;
  setState(state: RadioBridgeState, stateRev: number): void;
  /**
   * Compile and link the GPU programs for the current scene while the stage is still parked,
   * so the first visible frame does not pay the driver link cost.
   */
  warmUp(): void;
  setTelemetry(packet: ArrayLike<number>): void;
  setActive(active: boolean): void;
  setFrozen(frozen: boolean): void;
  setTextRect(rect: RadioTextRect): void;
  setParticleDensity(scale: number): void;
  /** Cheap read of the adaptive render scale (no GL round trip). */
  getRenderScale(): number;
  setPointer(px: number, py: number, down: boolean, speed: number): void; // py in WebGL bottom-left UV [0..1]
  triggerScatter(): void;
  setBackdropImage(url: string | null, isCustom: boolean): Promise<void>;
  setBackdropVideo(url: string | null): Promise<void>;
  releaseMedia(): void;
  resize(width: number, height: number, dpr: number): void;
  getDebugSnapshot(): RadioDebugSnapshot;
  destroy(): void;
}

interface LampColors {
  primary: [number, number, number];
  core: [number, number, number];
  stageBg: [number, number, number];
  fluidA: [number, number, number];
  fluidB: [number, number, number];
}

// Calibrated low-saturation sanctuary lamp colors (< 80% HSL sat) matching crates/desktop/src/prism.rs & DESIGN.md
// fluidA / fluidB are the two tones of the default dual-colour gradient fluid backdrop.
const LAMP_COLORS: Record<string, LampColors> = {
  amber: {
    primary: [0xd9 / 255, 0x94 / 255, 0x4e / 255], // #d9944e (64.7% HSL sat)
    core: [0xff / 255, 0xf1 / 255, 0xd0 / 255],
    stageBg: [0x16 / 255, 0x11 / 255, 0x0e / 255],
    fluidA: [0x10 / 255, 0x25 / 255, 0x42 / 255], // deep night blue
    fluidB: [0xbc / 255, 0x7c / 255, 0x44 / 255], // warm amber
  },
  ember: {
    primary: [0xe0 / 255, 0x6d / 255, 0x53 / 255],
    core: [0xff / 255, 0xd2 / 255, 0x9d / 255],
    stageBg: [0x15 / 255, 0x0f / 255, 0x0d / 255],
    fluidA: [0x1d / 255, 0x14 / 255, 0x30 / 255], // deep plum
    fluidB: [0xc2 / 255, 0x5a / 255, 0x42 / 255], // ember
  },
  starry: {
    primary: [0x5a / 255, 0x96 / 255, 0xbd / 255],
    core: [0xd8 / 255, 0xf3 / 255, 0xff / 255],
    stageBg: [0x0f / 255, 0x15 / 255, 0x1e / 255],
    fluidA: [0x0c / 255, 0x1a / 255, 0x34 / 255], // deep navy
    fluidB: [0x4a / 255, 0x84 / 255, 0xae / 255], // starry blue
  },
  rose: {
    primary: [0xe5 / 255, 0x98 / 255, 0x9b / 255],
    core: [0xff / 255, 0xe5 / 255, 0xec / 255],
    stageBg: [0x16 / 255, 0x11 / 255, 0x14 / 255],
    fluidA: [0x20 / 255, 0x15 / 255, 0x30 / 255], // deep plum
    fluidB: [0xbe / 255, 0x76 / 255, 0x82 / 255], // dusk rose
  },
};

const RENDER_SCALE_STEPS = [1.0, 0.85, 0.72, 0.58, 0.50] as const;
const EWMA_ALPHA = 2 / 21; // 20-frame EWMA

/** Healthy frames the governor wants in a row before it gives resolution back (was 90). */
export const GOVERNOR_UPGRADE_STREAK = 240;
/** After a downgrade the governor stays put for this long: no "up 90 frames / down 20" saw-tooth. */
export const GOVERNOR_UPGRADE_COOLDOWN_MS = 10_000;

/** Next ladder value above `current`; the governor never lands between two steps. */
export function nextRenderScaleUp(current: number): number {
  // RENDER_SCALE_STEPS is descending, so the last step above `current` is the smallest one.
  let next = 1.0;
  for (const step of RENDER_SCALE_STEPS) {
    if (step > current + 0.01) next = step;
  }
  return next;
}

/** Upgrade gate: enough healthy frames in a row, and the post-downgrade cooldown has passed. */
export function governorAllowsUpgrade(nowMs: number, lastDowngradeAtMs: number, fastStreak: number): boolean {
  return fastStreak >= GOVERNOR_UPGRADE_STREAK && nowMs - lastDowngradeAtMs > GOVERNOR_UPGRADE_COOLDOWN_MS;
}

/** The subset of EXT_disjoint_timer_query_webgl2 this renderer uses (Khronos registry, Rev 4). */
interface DisjointTimerQueryExt {
  TIME_ELAPSED_EXT: number;
  GPU_DISJOINT_EXT: number;
}

/**
 * Decodes a backdrop image so that texture row 0 is the *bottom* of the picture.
 *
 * The stage shaders sample the backdrop with a bottom-left UV origin, so the texture has to
 * be uploaded bottom-up. `UNPACK_FLIP_Y_WEBGL` is ignored for `ImageBitmap` sources, which
 * is why the flip has to happen while the bitmap is decoded; older engines without
 * `imageOrientation` fall back to a flipped canvas copy.
 */
async function decodeBackdropBitmap(blob: Blob): Promise<ImageBitmap> {
  try {
    return await createImageBitmap(blob, { imageOrientation: 'flipY' });
  } catch {
    const plain = await createImageBitmap(blob);
    try {
      const canvas = document.createElement('canvas');
      canvas.width = plain.width;
      canvas.height = plain.height;
      const ctx = canvas.getContext('2d');
      if (!ctx) {
        return plain;
      }
      ctx.translate(0, canvas.height);
      ctx.scale(1, -1);
      ctx.drawImage(plain, 0, 0);
      plain.close();
      return await createImageBitmap(canvas);
    } catch {
      return plain;
    }
  }
}

interface CompiledProgram {
  program: WebGLProgram;
  uniforms: Record<string, WebGLUniformLocation | null>;
}

class WebGL2RadioRenderer implements RadioRenderer {
  private canvas: HTMLCanvasElement;
  private readonly gl: WebGL2RenderingContext;
  private readonly options: RadioRendererOptions;
  private readonly osReducedMotionQuery: MediaQueryList | null;
  private readonly onReducedMotionChange: () => void;

  private fallback: RadioFallback2DRenderer | null = null;
  private destroyed = false;

  // Logical & backing viewport state
  private logicalWidth = 1280;
  private logicalHeight = 720;
  private dpr = 1;
  private renderScale = 1.0;
  private backingWidth = 1280;
  private backingHeight = 720;
  private resizeDebounceId: number | null = null;
  private fbosInitialized = false;
  private hasExplicitResize = false;

  // Performance governor
  private governorSamples = 0;
  private fastStreak = 0;
  /** Wall clock of the last downgrade; upgrades stay locked out until the cooldown has passed. */
  private lastDowngradeAt = 0;

  // Lifecycle & state (starts inactive until host explicitly sends set_active(true))
  private active = false;
  private frozen = false;
  private stateRev = 0;
  private state: RadioBridgeState | null = null;
  private textRect: RadioTextRect = { x: 0, y: 0, w: 0, h: 0 };
  private pointer = { px: 0.5, py: 0.5, down: false, speed: 0 };
  private prevPointer = { px: 0.5, py: 0.5, hasPrev: false };

  // Timing
  private animTime = 0;
  private lastStepTimeDelta = 0;
  private lastRafAt = 0;
  private rafId: number | null = null;
  private rafCount = 0;
  private scatterAmount = 0;
  private readonly onVisibilityChange: () => void;

  // Telemetry & WCAG 2.3.1 low-pass filter
  private lastTelemetryAt = 0;
  private targetAudio = {
    rms: 0,
    bass: 0,
    mid: 0,
    treble: 0,
    onset: 0,
    voice: 0,
    piano: 0,
    crackle: 0,
    breath: 0.35,
    dim: 1.0,
    playingBit: 0,
  };
  private smoothAudio = {
    rms: 0,
    bass: 0,
    mid: 0,
    treble: 0,
    onset: 0,
    voice: 0,
    piano: 0,
    crackle: 0,
    breath: 0.35,
    dim: 1.0,
  };
  private targetBands = new Float32Array(24);
  private smoothBands = new Float32Array(24);
  private wcagLumaMod = 0;

  // Moonlit caustics 8-slot ripple ring buffer
  private ripples = new Float32Array(8 * 4);
  private rippleCursor = 0;
  private prevPiano = 0;
  private prevOnset = 0;
  private lastRippleTime = -1;

  // Backdrop state (image & MP4 video) — unified monotonic backdropToken prevents ANY stale callback clobber
  private backdropToken = 0;
  private backdropUrl: string | null = null;
  private backdropIsCustom = false;
  private backdropIsVideo = false;
  private backdropKind = 'none';
  private hasBackdropTex = false;
  private backdropAspect = 16 / 9;
  private currentBitmap: ImageBitmap | null = null;
  private fetchAbort: AbortController | null = null;

  private videoEl: HTMLVideoElement | null = null;
  private videoAbort: AbortController | null = null;
  private videoRvfcId: number | null = null;
  private videoProbeTimer: number | null = null;
  private videoReady = false;
  private videoLoading = false;
  private videoHasRvfc = false;
  private videoHasNewFrame = false;
  private videoLastTime = -1;
  private videoToken = 0;
  private videoState: 'idle' | 'loading' | 'ready' | 'error' = 'idle';
  private videoCommittedReadyState = 0;
  private videoFramesPresented = 0;
  private videoErrorCode = 0;
  private videoLoadStartedAt = 0;
  private videoLoadMs = 0;
  private videoEvents: string[] = [];

  // Context loss recovery state machine
  private contextLost = false;
  private contextLostCount = 0;
  private lossTimestamps: number[] = [];

  // Diagnostics
  private compileOk = true;
  private linkOk = true;
  private lastGlError = 0;
  private softwareGl = false;
  private rendererString = 'unavailable';
  /** 95th-percentile relative luminance of the backdrop picture behind the glass (null = none). */
  private backdropLuma: number | null = null;
  private lastVideoLumaAt = 0;

  // WebGL2 GPU resources
  private uboData = new Float32Array(UBO_FLOAT_COUNT);
  private ubo: WebGLBuffer | null = null;
  private emptyVao: WebGLVertexArrayObject | null = null;

  private progBackdrop: CompiledProgram | null = null;
  private progRainMask: CompiledProgram | null = null;
  private progRainGlass: CompiledProgram | null = null;
  private progPointCloud: CompiledProgram | null = null;
  /// Both point-cloud specialisations are kept so preset/scene cycling never re-links a shader.
  private progPointCloudVariants: { dust: CompiledProgram | null; full: CompiledProgram | null } = {
    dust: null,
    full: null,
  };
  private progPointComposite: CompiledProgram | null = null;
  private progHearthEmber: CompiledProgram | null = null;
  private progHearthComposite: CompiledProgram | null = null;
  private progMoonlitCaustics: CompiledProgram | null = null;
  /** Single-pass healing scenes (see scenes.ts), linked on first use and kept until context loss. */
  private progScene = new Map<string, CompiledProgram>();

  private imageTex: WebGLTexture | null = null;
  private backdropFbo: WebGLFramebuffer | null = null;
  private backdropTex: WebGLTexture | null = null;

  private rainMaskFbos: [WebGLFramebuffer | null, WebGLFramebuffer | null] = [null, null];
  private rainMaskTexs: [WebGLTexture | null, WebGLTexture | null] = [null, null];
  private rainMaskPing = 0;
  private maskWidth = 0;
  private maskHeight = 0;

  private pointSeedTex: WebGLTexture | null = null;
  private pointCount = POINT_DEFAULT_COUNT;
  private hearthSeedTex: WebGLTexture | null = null;
  private hearthEmberCount = HEARTH_DEFAULT_COUNT;
  private particleFbo: WebGLFramebuffer | null = null;
  private particleTex: WebGLTexture | null = null;
  private particleWidth = 0;
  private particleHeight = 0;
  private pointFbo: WebGLFramebuffer | null = null;
  private pointTex: WebGLTexture | null = null;

  // Point cloud preset morph (the same cloud re-forms into the next shape)
  private dustOnly = false;
  private firstPaintPending = true;
  private parked = false;
  private pointPreset = 0;
  private pointPrevPreset = 0;
  private pointMorph = 0;
  private pointMorphStartAt = 0;

  constructor(
    canvas: HTMLCanvasElement,
    gl: WebGL2RenderingContext,
    options: RadioRendererOptions = {}
  ) {
    this.canvas = canvas;
    this.gl = gl;
    this.options = options;

    const density = Math.max(0.05, Math.min(1.5, options.particleDensityScale ?? 1.0));
    this.pointCount = Math.max(1, Math.round(POINT_DEFAULT_COUNT * density));
    this.hearthEmberCount = Math.max(1, Math.round(HEARTH_DEFAULT_COUNT * density));
    if (options.renderScaleLock !== undefined) {
      this.renderScale = Math.max(0.25, Math.min(1.0, options.renderScaleLock));
    }

    // Seed one gentle initial ripple so moonlit_caustics begins with soft interference
    this.ripples[0] = 0.42;
    this.ripples[1] = 0.56;
    this.ripples[2] = 0.0;
    this.ripples[3] = 0.45;
    this.rippleCursor = 1;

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

    this.canvas.addEventListener('webglcontextlost', this.handleContextLost, false);
    this.canvas.addEventListener('webglcontextrestored', this.handleContextRestored, false);

    this.detectSoftwareGl();
    this.acquireTimerExt();
    this.initGpuResources();
    // Warm the GPU pipeline without drawing: link the default scene's programs and, when the
    // canvas already has a real viewport, allocate the framebuffers. A parked WebView has zero
    // area and must not allocate a desktop-sized stage, so that case is skipped.
    const initialW = Math.round(canvas.clientWidth || 0);
    const initialH = Math.round(canvas.clientHeight || 0);
    if (initialW > 0 && initialH > 0) {
      this.applyImmediateResize(initialW, initialH, Math.max(1, Math.min(2, window.devicePixelRatio || 1)));
    }
    this.warmUp(true);
  }

  private detectSoftwareGl(): void {
    try {
      const dbg = this.gl.getExtension('WEBGL_debug_renderer_info');
      const name = String(
        dbg ? this.gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : this.gl.getParameter(this.gl.RENDERER)
      );
      this.rendererString = name;
      this.softwareGl = isSoftwareRendererName(name);
    } catch {
      // The debug extension can be blocked by privacy settings: an unknown renderer is treated as
      // hardware, and the GPU-fence governor is what protects the stage in that case.
      this.rendererString = 'unavailable';
      this.softwareGl = false;
    }
  }

  /**
   * GPU timer queries (EXT_disjoint_timer_query_webgl2) measure real GPU time; without the
   * extension the governor falls back to the fence latency, which is quantised by the display
   * interval. Re-acquired after a context restore, because extension objects die with the context.
   */
  private acquireTimerExt(): void {
    this.timerExt = (this.gl.getExtension('EXT_disjoint_timer_query_webgl2') as DisjointTimerQueryExt | null) ?? null;
    this.gpuQuery = null;
    this.gpuQueryMsEwma = null;
  }

  get kind(): RadioRendererKind {
    return this.fallback ? 'canvas2d' : 'webgl2';
  }

  /**
   * Measure the backdrop picture and publish it on the stage canvas, where `ui.ts` picks it up to
   * size the lyric card mask. A picture that cannot be read is reported as "no backdrop", which
   * keeps the cheap dark-stage floor.
   */
  private publishLuma(source: CanvasImageSource | null): void {
    const luma = source ? measureBackdropLuma(source) : null;
    this.backdropLuma = luma;
    publishBackdropLuma(this.canvas, luma);
  }

  /** Backdrop modes rendered procedurally (no media texture). */
  private proceduralBackdrop(): 'fluid' | 'pure' | null {
    const mode = this.state?.visual.backdrop_mode;
    return mode === 'fluid' || mode === 'pure' ? mode : null;
  }

  private isReducedMotion(): boolean {
    return Boolean(this.state?.reduced_motion || this.osReducedMotionQuery?.matches);
  }

  /**
   * True when the audio is not playing. The stage does NOT freeze any more: a paused radio
   * keeps breathing at AMBIENT_IDLE_TIME_SCALE so the window never turns into a dead still.
   * Reduced motion, the freeze toggle, a parked stage and a hidden page still stop everything.
   */
  private isAmbientIdle(): boolean {
    if (!this.state) return true;
    const playing = Boolean(this.state.playing && !this.state.paused);
    return !playing && this.state.lamp_mode !== 'breathe_478';
  }

  private isPageHidden(): boolean {
    return typeof document !== 'undefined' && Boolean(document.hidden);
  }

  private recordVideoEvent(tag: string): void {
    this.videoEvents.push(tag);
    if (this.videoEvents.length > 24) {
      this.videoEvents.splice(0, this.videoEvents.length - 24);
    }
  }

  private getResolvedScene(): RadioSceneKind {
    return resolveRadioScene(
      this.state?.visual.scene ?? 'auto',
      this.state?.station_id ?? 'lofi-rain'
    );
  }

  private warmed = false;

  warmUp(force = false): void {
    // Only when the host really parked the stage off-screen. A visible stage must keep its
    // first-frame budget for the user, never for speculative GPU work.
    if (this.warmed || this.destroyed || this.contextLost || this.fallback) return;
    if (!force && !this.isPageHidden()) return;
    this.warmed = true;
    try {
      this.ensurePrograms(this.getResolvedScene());
      this.sampleGlError();
    } catch {
      // A failed warm-up must never break the stage: renderFrame retries lazily.
      this.warmed = false;
    }
  }

  /**
   * `gl.getError()` flushes the pipeline and round-trips to the GPU process (MDN: an effect similar
   * to `glFinish()`), so it is called only at warm-up, right after a program is linked, on context
   * restore and by the debug snapshot — never once per frame.
   */
  private sampleGlError(): void {
    if (this.contextLost || this.fallback) return;
    const err = this.gl.getError();
    this.lastGlError = err === this.gl.NO_ERROR ? 0 : err;
  }

  private getTimeScale(): number {
    if (this.isReducedMotion() || this.frozen || !this.active || this.isPageHidden() || !this.state) {
      return 0;
    }
    const preset = this.state.visual.mood_preset ?? 'balanced';
    const base = preset === 'calm' ? 0.55 : preset === 'expressive' ? 1.35 : 1.0;
    return this.isAmbientIdle() ? base * AMBIENT_IDLE_TIME_SCALE : base;
  }

  private pushRipple(cx: number, cy: number, strength: number): void {
    const base = this.rippleCursor * 4;
    this.ripples[base] = Math.max(0.04, Math.min(0.96, cx));
    this.ripples[base + 1] = Math.max(0.04, Math.min(0.96, cy));
    this.ripples[base + 2] = this.animTime;
    this.ripples[base + 3] = Math.max(0.15, Math.min(1.0, strength));
    this.rippleCursor = (this.rippleCursor + 1) % 8;
    this.lastRippleTime = this.animTime;
  }

  setState(state: RadioBridgeState, stateRev: number): void {
    if (this.fallback) {
      this.fallback.setState(state, stateRev);
      return;
    }
    const prevStation = this.state?.station_id;
    this.state = state;
    this.stateRev = stateRev;

    if (prevStation && prevStation !== state.station_id && !this.isReducedMotion()) {
      this.triggerScatter();
    }

    const dim = Number(state.dim_factor);
    if (Number.isFinite(dim) && dim > 0) {
      this.targetAudio.dim = Math.max(0.08, Math.min(1.0, dim));
      this.smoothAudio.dim = this.targetAudio.dim;
    }

    if (state.visual.backdrop_mode === 'fluid' || state.visual.backdrop_mode === 'pure') {
      this.backdropKind = state.visual.backdrop_mode;
    } else if (this.hasBackdropTex) {
      this.backdropKind = this.backdropIsVideo
        ? 'custom_video'
        : this.backdropIsCustom
          ? 'custom_image'
          : 'station_image';
    } else if (!this.videoLoading) {
      this.backdropKind = 'none';
    }

    this.syncLoopState();
    this.syncVideoPlayback();
  }

  setTelemetry(packet: ArrayLike<number>): void {
    if (this.fallback) {
      this.fallback.setTelemetry(packet);
      return;
    }
    if (packet.length < 35) return;
    this.lastTelemetryAt = performance.now();

    const clamp01 = (v: number) => (Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0);
    this.targetAudio.rms = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.rms]));
    this.targetAudio.bass = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.bass]));
    this.targetAudio.mid = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.mid]));
    this.targetAudio.treble = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.treble]));
    this.targetAudio.onset = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.onset]));
    this.targetAudio.voice = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.voice]));
    this.targetAudio.piano = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.piano_pulse]));
    this.targetAudio.crackle = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.crackle_pulse]));
    this.targetAudio.breath = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.breath_factor]));
    const pktDim = Number(packet[RADIO_TELEMETRY_INDEX.dim_factor]);
    if (Number.isFinite(pktDim) && pktDim > 0) {
      this.targetAudio.dim = Math.max(0.08, Math.min(1.0, pktDim));
    }
    this.targetAudio.playingBit = Number(packet[RADIO_TELEMETRY_INDEX.playing_bit]) > 0.5 ? 1 : 0;

    for (let i = 0; i < 24; i++) {
      this.targetBands[i] = clamp01(Number(packet[RADIO_TELEMETRY_INDEX.bands_start + i]));
    }

    // Trigger moonlit_caustics ripple on piano_pulse or onset rising edges
    const piano = this.targetAudio.piano;
    const onset = this.targetAudio.onset;
    const pianoEdge = (piano > 0.24 && this.prevPiano <= 0.24) || piano - this.prevPiano > 0.16;
    const onsetEdge = (onset > 0.36 && this.prevOnset <= 0.36) || onset - this.prevOnset > 0.22;
    if ((pianoEdge || onsetEdge) && this.animTime - this.lastRippleTime > 0.18) {
      const seed = (this.rippleCursor * 1664525 + Math.floor(this.animTime * 120)) >>> 0;
      const cx = 0.18 + ((seed & 0xff) / 255) * 0.64;
      const cy = 0.20 + (((seed >>> 8) & 0xff) / 255) * 0.60;
      this.pushRipple(cx, cy, Math.max(piano, onset * 0.85));
    }
    this.prevPiano = piano;
    this.prevOnset = onset;
  }

  setActive(active: boolean): void {
    if (this.fallback) {
      this.fallback.setActive(active);
      return;
    }
    this.active = active;
    this.parked = !active;
    if (!active) {
      // Parked: link the current scene's programs now so the next activation only paints.
      this.warmUp();
      this.lastStepTimeDelta = 0;
      if (this.rafId !== null) cancelAnimationFrame(this.rafId);
      this.rafId = null;
    } else {
      this.syncLoopState();
    }
    this.syncVideoPlayback();
  }

  setFrozen(frozen: boolean): void {
    if (this.fallback) {
      this.fallback.setFrozen(frozen);
      return;
    }
    this.frozen = frozen;
    if (frozen) {
      this.lastStepTimeDelta = 0;
    }
    this.syncLoopState();
    this.syncVideoPlayback();
  }

  getRenderScale(): number {
    return this.renderScale;
  }

  setParticleDensity(scale: number): void {
    const density = Math.max(0.05, Math.min(1.5, scale));
    this.pointCount = Math.max(1, Math.round(POINT_DEFAULT_COUNT * density));
    this.hearthEmberCount = Math.max(1, Math.round(HEARTH_DEFAULT_COUNT * density));
    if (this.isReducedMotion() || this.frozen) this.syncLoopState();
  }

  setTextRect(rect: RadioTextRect): void {
    if (this.fallback) {
      this.fallback.setTextRect(rect);
      return;
    }
    this.textRect = {
      x: Number.isFinite(rect.x) ? rect.x : 0,
      y: Number.isFinite(rect.y) ? rect.y : 0,
      w: Number.isFinite(rect.w) ? rect.w : 0,
      h: Number.isFinite(rect.h) ? rect.h : 0,
    };
    if (this.isReducedMotion() || this.frozen) this.syncLoopState();
  }

  setPointer(px: number, py: number, down: boolean, speed: number): void {
    if (this.fallback) {
      this.fallback.setPointer(px, py, down, speed);
      return;
    }
    const clampedPx = Math.max(0, Math.min(1, px));
    const clampedPy = Math.max(0, Math.min(1, py));
    const justPressed = down && !this.pointer.down;

    if (!down) {
      this.prevPointer.hasPrev = false;
    } else if (this.pointer.down) {
      this.prevPointer = { px: this.pointer.px, py: this.pointer.py, hasPrev: true };
    } else {
      this.prevPointer = { px: clampedPx, py: clampedPy, hasPrev: true };
    }
    this.pointer = {
      px: clampedPx,
      py: clampedPy,
      down,
      speed: Math.max(0, speed),
    };

    if (justPressed || (down && speed > 0.7 && this.animTime - this.lastRippleTime > 0.14)) {
      this.pushRipple(clampedPx, clampedPy, justPressed ? 0.90 : 0.58);
    }
  }

  triggerScatter(): void {
    if (this.fallback) {
      this.fallback.triggerScatter();
      return;
    }
    if (!this.isReducedMotion()) {
      this.scatterAmount = 1.0;
    }
  }

  async setBackdropImage(url: string | null, isCustom: boolean): Promise<void> {
    const token = ++this.backdropToken;
    this.backdropUrl = url;
    this.backdropIsCustom = isCustom;
    this.backdropIsVideo = false;

    if (this.fallback) {
      await this.fallback.setBackdropImage(url, isCustom);
      return;
    }

    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;

    if (!url) {
      this.currentBitmap?.close();
      this.currentBitmap = null;
      this.hasBackdropTex = false;
      this.backdropKind = this.proceduralBackdrop() ?? 'none';
      this.uploadFallbackImagePixel();
      this.publishLuma(null);
      this.syncLoopState();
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
      const bmp = await decodeBackdropBitmap(blob);
      if (token !== this.backdropToken || controller.signal.aborted || this.destroyed) {
        bmp.close();
        return;
      }

      this.currentBitmap?.close();
      this.currentBitmap = bmp;
      this.backdropAspect = bmp.width / Math.max(1, bmp.height);
      this.hasBackdropTex = true;
      this.backdropKind =
        this.proceduralBackdrop() ??
        (isCustom ? 'custom_image' : 'station_image');

      if (!this.contextLost && !this.fallback) {
        this.uploadBitmapToTexture(bmp);
      }
      this.publishLuma(bmp);
      this.syncLoopState();
    } catch (err) {
      if (
        token !== this.backdropToken ||
        controller.signal.aborted ||
        this.destroyed ||
        (err as { name?: string })?.name === 'AbortError'
      ) {
        return;
      }
      this.currentBitmap?.close();
      this.currentBitmap = null;
      this.hasBackdropTex = false;
      this.backdropKind = 'none';
      this.uploadFallbackImagePixel();
      this.publishLuma(null);
      this.options.onBackdropError?.(err instanceof Error ? err.message : String(err));
      this.syncLoopState();
    }
  }

  async setBackdropVideo(url: string | null): Promise<void> {
    const bdToken = ++this.backdropToken;
    this.backdropUrl = url;
    this.backdropIsCustom = Boolean(url);
    this.backdropIsVideo = Boolean(url);

    if (this.fallback) {
      await this.fallback.setBackdropVideo(url);
      return;
    }

    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;
    this.currentBitmap?.close();
    this.currentBitmap = null;

    if (!url) {
      this.hasBackdropTex = false;
      this.backdropKind = this.proceduralBackdrop() ?? 'none';
      this.videoState = 'idle';
      this.videoCommittedReadyState = 0;
      this.videoErrorCode = 0;
      this.uploadFallbackImagePixel();
      this.publishLuma(null);
      this.syncLoopState();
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
    this.videoLoading = true;
    this.videoState = 'loading';
    this.videoCommittedReadyState = 0;
    this.videoErrorCode = 0;
    this.videoLoadStartedAt = performance.now();
    this.videoLoadMs = 0;
    this.videoHasNewFrame = false;
    this.videoLastTime = -1;
    this.videoHasRvfc = typeof video.requestVideoFrameCallback === 'function';
    this.recordVideoEvent(`start:${token}`);

    // Pause heavy software-GL RAF while media pipeline decodes the first frame so SwiftShader
    // cannot starve Chromium's H.264 decoder / texImage2D upload.
    if (this.softwareGl) {
      this.syncLoopState();
    }

    const failVideo = (reason: string, errCode = 0) => {
      if (!isCurrent()) return;
      this.recordVideoEvent(`error:${errCode}:${reason.slice(0, 48)}`);
      this.releaseVideoElement();
      this.backdropIsVideo = false;
      this.backdropIsCustom = false;
      this.hasBackdropTex = false;
      this.backdropKind = 'none';
      this.videoState = 'error';
      this.videoErrorCode = errCode;
      this.videoLoadMs = Math.round(performance.now() - this.videoLoadStartedAt);
      this.uploadFallbackImagePixel();
      this.publishLuma(null);
      this.options.onBackdropError?.(reason);
      this.syncLoopState();
    };

    // 10-second readiness probe fallback
    this.videoProbeTimer = window.setTimeout(() => {
      if (!this.videoReady && isCurrent()) {
        failVideo('Video backdrop readiness probe timed out after 10s', video.error?.code ?? 0);
      }
    }, 10000);

    const tryCommitFirstFrame = (eventName: string) => {
      if (!isCurrent() || this.videoReady) return;
      if (video.readyState < 2) {
        this.recordVideoEvent(`${eventName}:rs${video.readyState}`);
        return;
      }
      const vw = video.videoWidth || 0;
      const vh = video.videoHeight || 0;
      // <= 1080p resolution guard (supports both landscape 1920x1080 and portrait 1080x1920)
      if (vw <= 0 || vh <= 0 || Math.max(vw, vh) > 1920 || Math.min(vw, vh) > 1080) {
        failVideo(`Video backdrop resolution exceeds 1080p guard (${vw}x${vh})`, 0);
        return;
      }
      if (!this.uploadVideoToTexture(video)) {
        return;
      }
      if (this.videoProbeTimer !== null) {
        clearTimeout(this.videoProbeTimer);
        this.videoProbeTimer = null;
      }
      this.videoReady = true;
      this.videoLoading = false;
      this.videoState = 'ready';
      this.videoCommittedReadyState = video.readyState;
      this.videoErrorCode = 0;
      this.videoLoadMs = Math.round(performance.now() - this.videoLoadStartedAt);
      this.videoFramesPresented += 1;
      this.backdropAspect = vw / Math.max(1, vh);
      this.hasBackdropTex = true;
      this.backdropKind = this.proceduralBackdrop() ?? 'custom_video';
      this.videoLastTime = video.currentTime;
      this.videoHasNewFrame = false;
      this.publishLuma(video);
      this.lastVideoLumaAt = performance.now();
      this.recordVideoEvent(`ready:${eventName}:${vw}x${vh}:${this.videoLoadMs}ms`);
      this.syncLoopState();
      this.syncVideoPlayback();
    };

    video.addEventListener(
      'error',
      () => {
        const code = video.error?.code ?? 0;
        failVideo(`Video backdrop failed to load or decode (code=${code})`, code);
      },
      { signal: abort.signal }
    );

    video.addEventListener(
      'loadedmetadata',
      () => {
        if (!isCurrent()) return;
        this.recordVideoEvent(`meta:${video.videoWidth}x${video.videoHeight}`);
        if (video.readyState >= 2) {
          tryCommitFirstFrame('loadedmetadata');
        }
      },
      { signal: abort.signal }
    );

    video.addEventListener('loadeddata', () => tryCommitFirstFrame('loadeddata'), {
      signal: abort.signal,
    });
    video.addEventListener('canplay', () => tryCommitFirstFrame('canplay'), {
      signal: abort.signal,
    });
    video.addEventListener('canplaythrough', () => tryCommitFirstFrame('canplaythrough'), {
      signal: abort.signal,
    });
    video.addEventListener('playing', () => tryCommitFirstFrame('playing'), {
      signal: abort.signal,
    });

    video.src = url;
    video.load();
    // Kick muted play() immediately so Chromium's media pipeline prioritizes decoding frame 0;
    // tryCommitFirstFrame() immediately calls syncVideoPlayback() which pauses if reduced/frozen/paused/inactive.
    void video.play().catch(() => {
      // Autoplay/abort errors are harmless here; load/error listeners report real media failures.
    });
    if (video.readyState >= 2) {
      tryCommitFirstFrame('sync');
    }
  }

  private startVideoRvfc(): void {
    const video = this.videoEl;
    if (
      !video ||
      !this.videoReady ||
      !this.videoHasRvfc ||
      this.videoRvfcId !== null ||
      typeof video.requestVideoFrameCallback !== 'function'
    ) {
      return;
    }
    const token = this.videoToken;
    const stepRvfc = () => {
      this.videoRvfcId = null;
      if (token !== this.videoToken || this.destroyed || !this.videoEl) return;
      this.videoHasNewFrame = true;
      this.videoFramesPresented += 1;
      if (!this.contextLost && !this.fallback && this.rafId === null && this.videoReady) {
        if (this.uploadVideoToTexture(this.videoEl)) {
          this.timedFrame(0);
        }
      }
      if (this.shouldPlayVideo()) {
        this.videoRvfcId = this.videoEl.requestVideoFrameCallback(stepRvfc);
      }
    };
    this.videoRvfcId = video.requestVideoFrameCallback(stepRvfc);
  }

  private stopVideoRvfc(): void {
    const video = this.videoEl;
    if (
      video &&
      this.videoRvfcId !== null &&
      typeof video.cancelVideoFrameCallback === 'function'
    ) {
      video.cancelVideoFrameCallback(this.videoRvfcId);
    }
    this.videoRvfcId = null;
  }

  private shouldPlayVideo(): boolean {
    return (
      this.active &&
      !this.isPageHidden() &&
      !this.frozen &&
      !this.isReducedMotion() &&
      !this.isAmbientIdle()
    );
  }

  private syncVideoPlayback(): void {
    const video = this.videoEl;
    if (!video || !this.videoReady) return;
    if (this.shouldPlayVideo()) {
      void video.play().catch(() => {
        // Ignored if headless/autoplay blocked; decoded frame remains on texture
      });
      this.startVideoRvfc();
    } else {
      video.pause();
      this.stopVideoRvfc();
    }
  }

  private releaseVideoElement(): void {
    this.videoToken += 1;
    this.videoLoading = false;
    if (this.videoProbeTimer !== null) {
      clearTimeout(this.videoProbeTimer);
      this.videoProbeTimer = null;
    }
    this.stopVideoRvfc();
    this.videoAbort?.abort();
    this.videoAbort = null;
    const video = this.videoEl;
    this.videoEl = null;
    this.videoReady = false;
    this.videoHasNewFrame = false;
    this.videoLastTime = -1;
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
    this.currentBitmap?.close();
    this.currentBitmap = null;
    this.backdropIsVideo = false;
    this.hasBackdropTex = false;
    this.backdropKind = this.proceduralBackdrop() ?? 'none';
    if (this.fallback) {
      this.fallback.releaseMedia();
    } else if (!this.contextLost) {
      this.uploadFallbackImagePixel();
      this.publishLuma(null);
    }
  }

  resize(width: number, height: number, dpr: number): void {
    if (this.fallback) {
      this.fallback.resize(width, height, dpr);
      return;
    }
    if (width <= 0 || height <= 0) return;
    const nextW = Math.max(1, Math.round(width));
    const nextH = Math.max(1, Math.round(height));
    const nextDpr = Math.max(1, Math.min(2, dpr || 1));

    if (!this.fbosInitialized || !this.hasExplicitResize) {
      this.hasExplicitResize = true;
      this.applyImmediateResize(nextW, nextH, nextDpr);
      this.syncLoopState();
      return;
    }

    if (nextW === this.logicalWidth && nextH === this.logicalHeight && nextDpr === this.dpr) {
      return;
    }
    this.logicalWidth = nextW;
    this.logicalHeight = nextH;
    this.dpr = nextDpr;

    if (this.resizeDebounceId !== null) {
      window.clearTimeout(this.resizeDebounceId);
    }
    this.resizeDebounceId = window.setTimeout(() => {
      this.resizeDebounceId = null;
      if (!this.destroyed && !this.contextLost && !this.fallback) {
        this.applyImmediateResize(this.logicalWidth, this.logicalHeight, this.dpr);
        this.syncLoopState();
      }
    }, 100);
  }

  getDebugSnapshot(): RadioDebugSnapshot {
    if (this.fallback) {
      return this.fallback.getDebugSnapshot();
    }
    this.applyTelemetryWatchdog(performance.now(), 0);
    this.sampleGlError();
    const stopped =
      this.isReducedMotion() ||
      this.frozen ||
      !this.active ||
      this.isPageHidden();
    return {
      renderer: 'webgl2',
      scene: this.getResolvedScene(),
      compileOk: this.compileOk,
      linkOk: this.linkOk,
      glError: this.lastGlError,
      timeDelta: stopped ? 0 : this.lastStepTimeDelta,
      displayRms: this.smoothAudio.rms,
      renderScale: this.renderScale,
      contextLostCount: this.contextLostCount,
      active: this.active,
      reducedMotion: this.isReducedMotion(),
      frozen: this.frozen,
      backdropKind: this.backdropKind,
      stateRev: this.stateRev,
      softwareGl: this.softwareGl,
      rendererString: this.rendererString,
      gpuFrameMs: this.gpuFrameMsEwma,
      gpuTimerQuery: this.timerExt !== null,
      gpuQueryMs: this.gpuQueryMsEwma,
      lastDowngradeAt: this.lastDowngradeAt,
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
    if (this.resizeDebounceId !== null) {
      window.clearTimeout(this.resizeDebounceId);
      this.resizeDebounceId = null;
    }
    this.osReducedMotionQuery?.removeEventListener('change', this.onReducedMotionChange);
    if (typeof document !== 'undefined') {
      document.removeEventListener('visibilitychange', this.onVisibilityChange);
    }
    this.canvas.removeEventListener('webglcontextlost', this.handleContextLost);
    this.canvas.removeEventListener('webglcontextrestored', this.handleContextRestored);

    this.releaseMedia();
    if (this.fallback) {
      this.fallback.destroy();
      this.fallback = null;
    } else {
      this.disposeGpuResources();
    }
  }

  // --- Context Loss & Recovery ---

  private resetGpuHandles(): void {
    this.fbosInitialized = false;
    this.progScene.clear();
    this.gpuFence = null;
    // Queries and extension objects belong to the lost context as well.
    this.gpuQuery = null;
    this.gpuQueryMsEwma = null;
    this.timerExt = null;
    this.maskWidth = 0;
    this.maskHeight = 0;
    this.particleWidth = 0;
    this.particleHeight = 0;
    this.ubo = null;
    this.emptyVao = null;
    this.progBackdrop = null;
    this.progRainMask = null;
    this.progRainGlass = null;
    this.progPointCloud = null;
    this.progPointCloudVariants = { dust: null, full: null };
    this.progPointComposite = null;
    this.progHearthEmber = null;
    this.progHearthComposite = null;
    this.progMoonlitCaustics = null;
    this.imageTex = null;
    this.backdropTex = null;
    this.backdropFbo = null;
    this.rainMaskTexs = [null, null];
    this.rainMaskFbos = [null, null];
    this.pointSeedTex = null;
    this.hearthSeedTex = null;
    this.particleTex = null;
    this.particleFbo = null;
    this.pointTex = null;
    this.pointFbo = null;
  }

  private handleContextLost = (e: Event): void => {
    e.preventDefault();
    this.contextLost = true;
    this.contextLostCount += 1;
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    this.resetGpuHandles();

    const now = Date.now();
    this.lossTimestamps.push(now);
    this.lossTimestamps = this.lossTimestamps.filter((ts) => now - ts <= 60_000);

    if (this.lossTimestamps.length >= 3) {
      this.switchToPermanentFallback2d();
    }
  };

  private handleContextRestored = (): void => {
    if (this.destroyed || this.fallback) return;
    this.contextLost = false;
    this.fbosInitialized = false;
    this.acquireTimerExt();
    this.initGpuResources();
    this.applyImmediateResize(this.logicalWidth, this.logicalHeight, this.dpr);
    if (this.videoEl && this.videoReady) {
      this.uploadVideoToTexture(this.videoEl);
    } else if (this.currentBitmap) {
      this.uploadBitmapToTexture(this.currentBitmap);
    }
    this.sampleGlError();
    this.syncLoopState();
  };

  private switchToPermanentFallback2d(): void {
    if (this.fallback) return;
    if (this.resizeDebounceId !== null) {
      window.clearTimeout(this.resizeDebounceId);
      this.resizeDebounceId = null;
    }
    this.canvas.removeEventListener('webglcontextlost', this.handleContextLost);
    this.canvas.removeEventListener('webglcontextrestored', this.handleContextRestored);

    this.releaseVideoElement();
    this.fetchAbort?.abort();
    this.fetchAbort = null;
    this.currentBitmap?.close();
    this.currentBitmap = null;
    this.resetGpuHandles();

    const fresh = this.canvas.cloneNode(false) as HTMLCanvasElement;
    this.canvas.replaceWith(fresh);
    this.canvas = fresh;
    // cloneNode copies attributes: the fresh canvas must not inherit the previous picture's luma.
    this.publishLuma(null);

    const fb = new RadioFallback2DRenderer(fresh, this.options, this.contextLostCount);
    this.fallback = fb;
    if (this.state) {
      fb.setState(this.state, this.stateRev);
    }
    fb.setTextRect(this.textRect);
    fb.setActive(this.active);
    fb.setFrozen(this.frozen);
    fb.resize(this.logicalWidth, this.logicalHeight, this.dpr);
    if (this.backdropUrl) {
      if (this.backdropIsVideo) {
        void fb.setBackdropVideo(this.backdropUrl);
      } else {
        void fb.setBackdropImage(this.backdropUrl, this.backdropIsCustom);
      }
    }
    this.options.onRendererKindChange?.('canvas2d');
  }

  // --- WebGL2 Resource Management ---

  private compileShader(type: number, source: string, label: string): WebGLShader | null {
    const gl = this.gl;
    const shader = gl.createShader(type);
    if (!shader) {
      this.compileOk = false;
      return null;
    }
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(shader) || 'unknown shader error';
      console.error(`[RadioWebGL2] Shader compile failed (${label}): ${log}`);
      this.compileOk = false;
      gl.deleteShader(shader);
      return null;
    }
    return shader;
  }

  private buildProgram(
    vertSrc: string,
    fragSrc: string,
    uniformNames: string[],
    label: string
  ): CompiledProgram | null {
    const gl = this.gl;
    const vs = this.compileShader(gl.VERTEX_SHADER, vertSrc, `${label}.vert`);
    const fs = this.compileShader(gl.FRAGMENT_SHADER, fragSrc, `${label}.frag`);
    if (!vs || !fs) {
      if (vs) gl.deleteShader(vs);
      if (fs) gl.deleteShader(fs);
      this.linkOk = false;
      return null;
    }

    const program = gl.createProgram();
    if (!program) {
      gl.deleteShader(vs);
      gl.deleteShader(fs);
      this.linkOk = false;
      return null;
    }
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    gl.deleteShader(vs);
    gl.deleteShader(fs);

    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      const log = gl.getProgramInfoLog(program) || 'unknown link error';
      console.error(`[RadioWebGL2] Program link failed (${label}): ${log}`);
      this.linkOk = false;
      gl.deleteProgram(program);
      return null;
    }
    this.sampleGlError();

    const blockIdx = gl.getUniformBlockIndex(program, 'RadioUniforms');
    if (blockIdx !== gl.INVALID_INDEX) {
      gl.uniformBlockBinding(program, blockIdx, UBO_BINDING_POINT);
    }

    const uniforms: Record<string, WebGLUniformLocation | null> = {};
    for (const name of uniformNames) {
      uniforms[name] = gl.getUniformLocation(program, name);
    }
    return { program, uniforms };
  }

  // Link only the passes used by the current scene. Keep them until context loss.
  private ensurePrograms(scene: RadioSceneKind): void {
    this.progBackdrop ??= this.buildProgram(
      FULLSCREEN_VERT_SHADER,
      BACKDROP_FRAG_SHADER,
      ['uImageTex'],
      'backdrop'
    );
    const fullscreen = fullscreenScene(scene);
    if (fullscreen) {
      if (!this.progScene.has(scene)) {
        const built = this.buildProgram(
          FULLSCREEN_VERT_SHADER,
          fullscreen.frag,
          [...fullscreen.uniforms],
          `scene:${scene}`
        );
        if (built) this.progScene.set(scene, built);
      }
      if (fullscreen.usesMask) {
        this.progRainMask ??= this.buildProgram(FULLSCREEN_VERT_SHADER, RAIN_MASK_FRAG_SHADER,
          ['uPrevMaskTex', 'uPrevPointer'], 'rainMask');
      }
      return;
    }
    if (scene === 'rain_glass') {
      this.progRainMask ??= this.buildProgram(FULLSCREEN_VERT_SHADER, RAIN_MASK_FRAG_SHADER,
        ['uPrevMaskTex', 'uPrevPointer'], 'rainMask');
      this.progRainGlass ??= this.buildProgram(FULLSCREEN_VERT_SHADER, RAIN_GLASS_FRAG_SHADER,
        ['uBackdropTex', 'uMaskTex'], 'rainGlass');
    } else if (scene === 'hearth_ember') {
      this.progHearthEmber ??= this.buildProgram(HEARTH_EMBER_VERT_SHADER, HEARTH_EMBER_FRAG_SHADER,
        ['uParticleSeedTex', 'uSeedTexWidth'], 'hearthEmber');
      this.progHearthComposite ??= this.buildProgram(FULLSCREEN_VERT_SHADER, HEARTH_COMPOSITE_FRAG_SHADER,
        ['uBackdropTex', 'uParticleTex'], 'hearthComposite');
    } else if (scene === 'moonlit_caustics') {
      this.progMoonlitCaustics ??= this.buildProgram(FULLSCREEN_VERT_SHADER, MOONLIT_CAUSTICS_FRAG_SHADER,
        ['uBackdropTex', 'uRipples[0]', 'uRipples', 'uBreathe478'], 'moonlitCaustics');
    } else {
      if (scene !== 'pure_glass') {
        const dust = scene === 'dust_particles' && this.pointPreset === 0 && this.pointMorph === 0;
        const slot = dust ? 'dust' : 'full';
        if (!this.progPointCloudVariants[slot]) {
          this.progPointCloudVariants[slot] = this.buildProgram(
            dust ? DUST_VERT_SHADER : POINT_CLOUD_VERT_SHADER,
            POINT_CLOUD_FRAG_SHADER,
            ['uParticleSeedTex', 'uBackdropTex', 'uSeedTexWidth', 'uStride', 'uPreset', 'uPrevPreset', 'uMorph'],
            dust ? 'pointCloudDust' : 'pointCloudFull');
        }
        this.dustOnly = dust;
        this.progPointCloud = this.progPointCloudVariants[slot];
      }
      this.progPointComposite ??= this.buildProgram(FULLSCREEN_VERT_SHADER, POINT_COMPOSITE_FRAG_SHADER,
        ['uBackdropTex', 'uPointTex', 'uPointParams'], 'pointComposite');
    }
  }

  /** Half-res RG8 ping-pong persistent wipe/wetness mask (shared by the rain and snow panes). */
  private renderWipeMaskPass(): void {
    const gl = this.gl;
    const readIdx = this.rainMaskPing;
    const writeIdx = 1 - readIdx;
    const readTex = this.rainMaskTexs[readIdx];
    const writeFbo = this.rainMaskFbos[writeIdx];
    if (!this.progRainMask || !readTex || !writeFbo) return;
    gl.bindFramebuffer(gl.FRAMEBUFFER, writeFbo);
    gl.viewport(0, 0, this.maskWidth, this.maskHeight);
    gl.useProgram(this.progRainMask.program);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, readTex);
    gl.uniform1i(this.progRainMask.uniforms.uPrevMaskTex, 0);
    gl.uniform4f(
      this.progRainMask.uniforms.uPrevPointer,
      this.prevPointer.px,
      this.prevPointer.py,
      this.prevPointer.hasPrev ? 1.0 : 0.0,
      0.0
    );
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    this.rainMaskPing = writeIdx;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  private initGpuResources(): void {
    const gl = this.gl;
    this.compileOk = true;
    this.linkOk = true;
    while (gl.getError() !== gl.NO_ERROR) {
      // clear queue
    }

    this.emptyVao = gl.createVertexArray();
    gl.bindVertexArray(this.emptyVao);

    // UBO (288 bytes)
    this.ubo = gl.createBuffer();
    gl.bindBuffer(gl.UNIFORM_BUFFER, this.ubo);
    gl.bufferData(gl.UNIFORM_BUFFER, UBO_BYTE_LENGTH, gl.DYNAMIC_DRAW);
    gl.bindBufferBase(gl.UNIFORM_BUFFER, UBO_BINDING_POINT, this.ubo);
    gl.bindBuffer(gl.UNIFORM_BUFFER, null);

    // Source image/video texture (with 1x1 warm walnut fallback pixel)
    this.imageTex = gl.createTexture();
    this.uploadFallbackImagePixel();

    // Point cloud RGBA32F vertex seed texture (36,864)
    this.pointSeedTex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.pointSeedTex);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      gl.RGBA32F,
      POINT_SEED_TEX_WIDTH,
      POINT_SEED_TEX_HEIGHT,
      0,
      gl.RGBA,
      gl.FLOAT,
      createPointSeedData(POINT_SEED_TEX_WIDTH, POINT_SEED_TEX_HEIGHT)
    );

    // Hearth ember RGBA32F vertex seed texture (3,200)
    this.hearthSeedTex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.hearthSeedTex);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      gl.RGBA32F,
      HEARTH_SEED_TEX_WIDTH,
      HEARTH_SEED_TEX_HEIGHT,
      0,
      gl.RGBA,
      gl.FLOAT,
      createHearthSeedData(HEARTH_SEED_TEX_WIDTH, HEARTH_SEED_TEX_HEIGHT)
    );
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  private uploadFallbackImagePixel(): void {
    if (!this.imageTex || this.contextLost) return;
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.imageTex);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      gl.RGBA8,
      1,
      1,
      0,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      new Uint8Array([22, 17, 14, 255])
    );
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  private uploadBitmapToTexture(bmp: ImageBitmap): void {
    if (!this.imageTex || this.contextLost) return;
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.imageTex);
    // The bitmap is already flipped at decode time (see decodeBackdropBitmap): WebGL ignores
    // UNPACK_FLIP_Y_WEBGL for ImageBitmap sources, so the pixel-store flip would be a no-op
    // and the backdrop would render upside down.
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, bmp);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  private uploadVideoToTexture(video: HTMLVideoElement): boolean {
    if (!this.imageTex || this.contextLost) return false;
    if (video.readyState < 2 || video.videoWidth <= 0 || video.videoHeight <= 0) {
      return false;
    }
    const gl = this.gl;
    try {
      gl.bindTexture(gl.TEXTURE_2D, this.imageTex);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, video);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.bindTexture(gl.TEXTURE_2D, null);
      return true;
    } catch (err) {
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.bindTexture(gl.TEXTURE_2D, null);
      this.releaseVideoElement();
      this.backdropIsVideo = false;
      this.backdropIsCustom = false;
      this.hasBackdropTex = false;
      this.backdropKind = 'none';
      this.uploadFallbackImagePixel();
      this.options.onBackdropError?.(err instanceof Error ? err.message : String(err));
      return false;
    }
  }

  private createColorFbo(
    width: number,
    height: number,
    internalFormat: number,
    format: number,
    minFilter: number
  ): { fbo: WebGLFramebuffer | null; tex: WebGLTexture | null } {
    const gl = this.gl;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, minFilter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, internalFormat, width, height, 0, format, gl.UNSIGNED_BYTE, null);
    if (minFilter === gl.LINEAR_MIPMAP_LINEAR) {
      gl.generateMipmap(gl.TEXTURE_2D);
    }

    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    return { fbo, tex };
  }

  private applyImmediateResize(width: number, height: number, dpr: number): void {
    this.logicalWidth = Math.max(1, width);
    this.logicalHeight = Math.max(1, height);
    this.dpr = Math.max(1, Math.min(2, dpr));
    const bw = Math.max(1, Math.round(this.logicalWidth * this.dpr * this.renderScale));
    const bh = Math.max(1, Math.round(this.logicalHeight * this.dpr * this.renderScale));

    this.backingWidth = bw;
    this.backingHeight = bh;
    this.canvas.width = bw;
    this.canvas.height = bh;

    this.rebuildFramebuffers(bw, bh);
    this.fbosInitialized = true;
  }

  private rebuildFramebuffers(bw: number, bh: number): void {
    if (this.contextLost) return;
    const gl = this.gl;

    // 1. Backdrop FBO (RGBA8 + native NPOT Mipmap)
    if (this.backdropFbo) gl.deleteFramebuffer(this.backdropFbo);
    if (this.backdropTex) gl.deleteTexture(this.backdropTex);
    const bd = this.createColorFbo(bw, bh, gl.RGBA8, gl.RGBA, gl.LINEAR_MIPMAP_LINEAR);
    this.backdropFbo = bd.fbo;
    this.backdropTex = bd.tex;

    // 2. Half-res ember FBO (RGBA8 premultiplied)
    const halfW = Math.max(1, Math.floor(bw * 0.5));
    const halfH = Math.max(1, Math.floor(bh * 0.5));
    if (this.particleFbo) gl.deleteFramebuffer(this.particleFbo);
    if (this.particleTex) gl.deleteTexture(this.particleTex);
    const dp = this.createColorFbo(halfW, halfH, gl.RGBA8, gl.RGBA, gl.LINEAR);
    this.particleFbo = dp.fbo;
    this.particleTex = dp.tex;
    this.particleWidth = halfW;
    this.particleHeight = halfH;

    // 2b. Full-res additive point cloud FBO (crisp 1-3px stars)
    if (this.pointFbo) gl.deleteFramebuffer(this.pointFbo);
    if (this.pointTex) gl.deleteTexture(this.pointTex);
    const pc = this.createColorFbo(bw, bh, gl.RGBA8, gl.RGBA, gl.LINEAR);
    this.pointFbo = pc.fbo;
    this.pointTex = pc.tex;

    // 3. Half-res RG8 ping-pong rain trail mask FBO (preserve existing trails across resize via blit!)
    const prevMaskFbo = this.rainMaskFbos[this.rainMaskPing];
    const prevMaskW = this.maskWidth;
    const prevMaskH = this.maskHeight;
    const otherIdx = 1 - this.rainMaskPing;
    if (this.rainMaskFbos[otherIdx]) gl.deleteFramebuffer(this.rainMaskFbos[otherIdx]);
    if (this.rainMaskTexs[otherIdx]) gl.deleteTexture(this.rainMaskTexs[otherIdx]);

    const newA = this.createColorFbo(halfW, halfH, gl.RG8, gl.RG, gl.LINEAR);
    const newB = this.createColorFbo(halfW, halfH, gl.RG8, gl.RG, gl.LINEAR);

    if (prevMaskFbo && prevMaskW > 0 && prevMaskH > 0 && newA.fbo) {
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, prevMaskFbo);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, newA.fbo);
      gl.blitFramebuffer(
        0,
        0,
        prevMaskW,
        prevMaskH,
        0,
        0,
        halfW,
        halfH,
        gl.COLOR_BUFFER_BIT,
        gl.LINEAR
      );
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
    }

    if (this.rainMaskFbos[this.rainMaskPing]) gl.deleteFramebuffer(this.rainMaskFbos[this.rainMaskPing]);
    if (this.rainMaskTexs[this.rainMaskPing]) gl.deleteTexture(this.rainMaskTexs[this.rainMaskPing]);

    this.rainMaskFbos = [newA.fbo, newB.fbo];
    this.rainMaskTexs = [newA.tex, newB.tex];
    this.rainMaskPing = 0;
    this.maskWidth = halfW;
    this.maskHeight = halfH;
  }

  private disposeGpuResources(): void {
    const gl = this.gl;
    if (this.gpuFence) {
      gl.deleteSync(this.gpuFence);
      this.gpuFence = null;
    }
    if (this.ubo) gl.deleteBuffer(this.ubo);
    if (this.emptyVao) gl.deleteVertexArray(this.emptyVao);
    for (const p of [
      this.progBackdrop,
      this.progRainMask,
      this.progRainGlass,
      this.progPointCloud,
      this.progPointCloudVariants.dust,
      this.progPointCloudVariants.full,
      this.progPointComposite,
      this.progHearthEmber,
      this.progHearthComposite,
      this.progMoonlitCaustics,
      ...this.progScene.values(),
    ]) {
      if (p?.program) gl.deleteProgram(p.program);
    }
    for (const tex of [
      this.imageTex,
      this.backdropTex,
      this.rainMaskTexs[0],
      this.rainMaskTexs[1],
      this.pointSeedTex,
      this.hearthSeedTex,
      this.particleTex,
      this.pointTex,
    ]) {
      if (tex) gl.deleteTexture(tex);
    }
    for (const fbo of [
      this.backdropFbo,
      this.rainMaskFbos[0],
      this.rainMaskFbos[1],
      this.particleFbo,
      this.pointFbo,
    ]) {
      if (fbo) gl.deleteFramebuffer(fbo);
    }
    this.ubo = null;
    this.progScene.clear();
    this.emptyVao = null;
    this.gpuQuery = null;
    this.gpuQueryMsEwma = null;
    this.timerExt = null;
    this.progBackdrop = null;
    this.progRainMask = null;
    this.progRainGlass = null;
    this.progPointCloud = null;
    this.progPointCloudVariants = { dust: null, full: null };
    this.progPointComposite = null;
    this.progHearthEmber = null;
    this.progHearthComposite = null;
    this.progMoonlitCaustics = null;
    this.imageTex = null;
    this.backdropTex = null;
    this.backdropFbo = null;
    this.rainMaskTexs = [null, null];
    this.rainMaskFbos = [null, null];
    this.pointSeedTex = null;
    this.hearthSeedTex = null;
    this.particleTex = null;
    this.particleFbo = null;
    this.pointTex = null;
    this.pointFbo = null;
  }

  // --- Animation Loop & Governor ---

  /** Fence of the frame currently in the GPU pipeline (null when the pipeline is idle). */
  private gpuFence: WebGLSync | null = null;
  /** Wall clock at which the current fence was issued (start of the GPU frame-time sample). */
  private fenceIssuedAt = 0;
  /** EWMA of the GPU fence latency in ms: how long the GPU needed to finish a submitted frame. */
  private gpuFrameMsEwma = 16.0;
  /** EXT_disjoint_timer_query_webgl2 when the runtime exposes it, otherwise null (fence fallback). */
  private timerExt: DisjointTimerQueryExt | null = null;
  /** Pending TIME_ELAPSED query; only one may be active at a time. */
  private gpuQuery: WebGLQuery | null = null;
  private gpuQueryIssuedAt = 0;
  /** EWMA of TIME_ELAPSED in ms; null until a valid sample lands, and after every resize. */
  private gpuQueryMsEwma: number | null = null;
  /** EWMA of the animation-frame interval in ms (the display cadence the stage must keep up with). */
  private rafIntervalMs = 16.7;
  private lastPollAt = 0;
  /** Wall clock of the last frame rendered while the audio was paused (ambient throttle). */
  private lastAmbientFrameAt = 0;

  /**
   * True while the previous frame is still in the GPU pipeline. The first poll that sees the fence
   * signalled closes the sample: the elapsed time since the fence was issued is the GPU frame time
   * the governor needs (JS submission time says nothing about a GPU-bound stage).
   */
  private gpuBusy(): boolean {
    if (!this.gpuFence) return false;
    const gl = this.gl;
    const status = gl.clientWaitSync(this.gpuFence, 0, 0);
    if (status === gl.TIMEOUT_EXPIRED) return true;
    gl.deleteSync(this.gpuFence);
    this.gpuFence = null;
    const ms = performance.now() - this.fenceIssuedAt;
    // A hidden or parked stage stops polling altogether, so a stale fence would report the whole
    // away time as one frame: only a sample taken while the stage is really animating counts.
    if (
      ms > 0 &&
      ms < 500 &&
      this.active &&
      !this.frozen &&
      !this.isReducedMotion() &&
      !this.isPageHidden()
    ) {
      this.gpuFrameMsEwma = this.gpuFrameMsEwma * (1 - EWMA_ALPHA) + ms * EWMA_ALPHA;
    }
    return false;
  }

  private markGpuFrame(): void {
    if (this.contextLost || this.fallback) return;
    const gl = this.gl;
    if (this.gpuFence) gl.deleteSync(this.gpuFence);
    this.gpuFence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    this.fenceIssuedAt = performance.now();
    gl.flush();
  }

  /** Open a TIME_ELAPSED query around one frame; false when the extension or a pending query says no. */
  private beginGpuTimer(): boolean {
    if (!this.timerExt || this.gpuQuery || this.contextLost || this.fallback) return false;
    const gl = this.gl;
    const query = gl.createQuery();
    if (!query) return false;
    gl.beginQuery(this.timerExt.TIME_ELAPSED_EXT, query);
    this.gpuQuery = query;
    this.gpuQueryIssuedAt = performance.now();
    return true;
  }

  private endGpuTimer(): void {
    if (!this.gpuQuery || !this.timerExt) return;
    this.gl.endQuery(this.timerExt.TIME_ELAPSED_EXT);
  }

  /**
   * Poll the pending TIME_ELAPSED query without ever blocking. A result only becomes available
   * after the browser has had the GPU process back, so a sample can land several frames later; a
   * disjoint result is discarded, as the Khronos extension requires. A query that never reports is
   * dropped after 2 s so the governor cannot stall behind it.
   */
  private pollGpuTimer(): void {
    const query = this.gpuQuery;
    if (!query || !this.timerExt) return;
    const gl = this.gl;
    if (!gl.getQueryParameter(query, gl.QUERY_RESULT_AVAILABLE)) {
      if (performance.now() - this.gpuQueryIssuedAt > 2000) {
        gl.deleteQuery(query);
        this.gpuQuery = null;
      }
      return;
    }
    const disjoint = Boolean(gl.getParameter(this.timerExt.GPU_DISJOINT_EXT));
    if (!disjoint) {
      const ns = Number(gl.getQueryParameter(query, gl.QUERY_RESULT));
      const ms = ns / 1e6;
      if (Number.isFinite(ms) && ms >= 0 && ms < 500) {
        this.gpuQueryMsEwma =
          this.gpuQueryMsEwma === null ? ms : this.gpuQueryMsEwma * (1 - EWMA_ALPHA) + ms * EWMA_ALPHA;
      }
    }
    gl.deleteQuery(query);
    this.gpuQuery = null;
  }

  /** renderFrame wrapped in a GPU timer query, so every call site measures the same way. */
  private timedFrame(dt: number): void {
    const timing = this.beginGpuTimer();
    try {
      this.renderFrame(dt);
    } finally {
      if (timing) this.endGpuTimer();
    }
  }

  private syncLoopState(): void {
    if (this.destroyed || this.contextLost || this.fallback) return;
    if (!this.state || !this.fbosInitialized || this.parked || this.isPageHidden() || (this.softwareGl && this.videoLoading)) {
      this.lastStepTimeDelta = 0;
      if (this.rafId !== null) cancelAnimationFrame(this.rafId);
      this.rafId = null;
      return;
    }
    // State, layout and media callbacks can all invalidate the same frame.
    // Even a paused stage needs just one composite of the latest inputs.
    if (this.rafId === null) {
      this.lastRafAt = performance.now();
      this.rafId = requestAnimationFrame(this.onRaf);
    }
  }

  private onRaf = (now: number): void => {
    this.rafId = null;
    if (this.destroyed || this.contextLost || this.fallback) return;
    const videoStarvationGuard = this.softwareGl && this.videoLoading;
    if (this.parked || this.isPageHidden() || videoStarvationGuard) return;
    // Display cadence: the fence is polled once per animation frame, so this is the unit the GPU
    // frame time is compared against.
    if (this.lastPollAt > 0) {
      const interval = now - this.lastPollAt;
      if (interval > 0 && interval < 250) {
        this.rafIntervalMs = this.rafIntervalMs * (1 - EWMA_ALPHA) + interval * EWMA_ALPHA;
      }
    }
    this.lastPollAt = now;
    if (this.firstPaintPending) {
      // Allow the station text and controls to paint before the GPU driver
      // links the first scene. Some Windows drivers block the JS thread here.
      this.firstPaintPending = false;
      this.rafId = requestAnimationFrame(this.onRaf);
      return;
    }
    // GPU back-pressure: never queue a new frame while the previous one is still rendering.
    // Without this a slow (or software) rasteriser accumulates an unbounded command backlog and
    // the whole WebView stops presenting.
    if (this.gpuBusy()) {
      this.rafId = requestAnimationFrame(this.onRaf);
      return;
    }
    // Paused audio: keep the window breathing, but at ~20 fps. lastRafAt is deliberately not
    // touched here, so the next rendered frame integrates the whole elapsed interval.
    if (this.isAmbientIdle() && now - this.lastAmbientFrameAt < AMBIENT_IDLE_MIN_INTERVAL_MS) {
      this.rafId = requestAnimationFrame(this.onRaf);
      return;
    }
    this.lastAmbientFrameAt = now;
    if (!this.active || this.frozen || this.isReducedMotion()) {
      this.lastStepTimeDelta = 0;
      this.timedFrame(0);
      this.markGpuFrame();
      this.pollGpuTimer();
      return;
    }

    this.rafCount += 1;
    const dt = Math.min(0.05, Math.max(0.001, (now - this.lastRafAt) / 1000));
    this.lastRafAt = now;

    const timeScale = this.getTimeScale();
    const animDelta = dt * timeScale;
    this.animTime += animDelta;
    this.lastStepTimeDelta = animDelta;

    if (this.scatterAmount > 0.001) {
      this.scatterAmount *= Math.exp(-dt * 3.8);
      if (this.scatterAmount < 0.002) this.scatterAmount = 0;
    }

    this.applyTelemetryWatchdog(now, dt);

    this.timedFrame(dt);
    this.markGpuFrame();
    this.pollGpuTimer();
    this.stepPerformanceGovernor();

    if (
      !this.destroyed &&
      this.active &&
      !this.isPageHidden() &&
      !this.frozen &&
      !this.isReducedMotion() &&
      !(this.softwareGl && this.videoLoading)
    ) {
      this.rafId = requestAnimationFrame(this.onRaf);
    }
  };

  /**
   * Render-scale governor. Its input is real GPU time when EXT_disjoint_timer_query_webgl2 is
   * available, otherwise the GPU fence latency (`gpuFrameMsEwma`): a GPU-bound stage submits in
   * 1-3 ms of JS and the JS time says nothing. The fence is polled once per animation frame, so a
   * healthy GPU reads at least one display interval and both thresholds are expressed relative to
   * the measured cadence.
   *
   * Hysteresis (R22 #2): every change rebuilds six FBOs, the mipmap chain and one full-screen
   * redraw, so a downgrade now locks upgrades out for `GOVERNOR_UPGRADE_COOLDOWN_MS` and an upgrade
   * lands on the next ladder value instead of +0.1.
   */
  private stepPerformanceGovernor(): void {
    if (this.options.renderScaleLock !== undefined) return;
    this.governorSamples += 1;
    const gpuMs = this.gpuQueryMsEwma ?? this.gpuFrameMsEwma;
    const now = performance.now();

    if (gpuMs > Math.max(24.0, this.rafIntervalMs * 1.5)) {
      // Extremely slow frames (software GL, overloaded GPU) converge in a few frames, not 20
      const urgent = gpuMs > 80 || this.softwareGl;
      const needed = urgent ? 3 : gpuMs > 40 ? 8 : 20;
      if (this.governorSamples < needed) {
        return;
      }
      const steps = urgent ? 2 : 1;
      let idx = RENDER_SCALE_STEPS.findIndex((s) => s < this.renderScale - 0.01);
      if (idx !== -1) {
        idx = Math.min(RENDER_SCALE_STEPS.length - 1, idx + steps - 1);
        this.renderScale = RENDER_SCALE_STEPS[idx];
        this.gpuFrameMsEwma = this.rafIntervalMs;
        this.gpuQueryMsEwma = null;
        this.governorSamples = 0;
        this.fastStreak = 0;
        this.lastDowngradeAt = now;
        this.applyImmediateResize(this.logicalWidth, this.logicalHeight, this.dpr);
        // Resizing the canvas clears the drawing buffer: repaint now so no black frame is shown
        this.timedFrame(0);
      }
      return;
    }

    // GPU finishes inside one display frame: safe to give resolution back, conservatively.
    if (gpuMs < this.rafIntervalMs * 1.25) {
      this.fastStreak += 1;
      if (this.renderScale < 1.0 && governorAllowsUpgrade(now, this.lastDowngradeAt, this.fastStreak)) {
        this.renderScale = nextRenderScaleUp(this.renderScale);
        this.fastStreak = 0;
        this.gpuFrameMsEwma = this.rafIntervalMs;
        this.gpuQueryMsEwma = null;
        this.applyImmediateResize(this.logicalWidth, this.logicalHeight, this.dpr);
        this.timedFrame(0);
      }
    } else {
      this.fastStreak = 0;
    }
  }

  private applyTelemetryWatchdog(now: number, dt: number): void {
    if (this.lastTelemetryAt === 0) {
      this.zeroAllAudio();
      return;
    }
    const elapsed = now - this.lastTelemetryAt;
    if (elapsed > 145) {
      this.zeroAllAudio();
    } else if (elapsed > 120) {
      const decay = Math.max(0, 1 - (elapsed - 120) / 25);
      this.smoothAudio.rms = this.targetAudio.rms * decay;
      this.smoothAudio.bass = this.targetAudio.bass * decay;
      this.smoothAudio.mid = this.targetAudio.mid * decay;
      this.smoothAudio.treble = this.targetAudio.treble * decay;
      this.smoothAudio.onset = this.targetAudio.onset * decay;
      this.smoothAudio.voice = this.targetAudio.voice * decay;
      this.smoothAudio.piano = this.targetAudio.piano * decay;
      this.smoothAudio.crackle = this.targetAudio.crackle * decay;
      for (let i = 0; i < 24; i++) {
        this.smoothBands[i] = this.targetBands[i] * decay;
      }
    } else {
      const k = dt > 0 ? 1 - Math.exp(-dt * 18.0) : 1.0;
      const lerp = (a: number, b: number) => a + (b - a) * k;
      this.smoothAudio.rms = lerp(this.smoothAudio.rms, this.targetAudio.rms);
      this.smoothAudio.bass = lerp(this.smoothAudio.bass, this.targetAudio.bass);
      this.smoothAudio.mid = lerp(this.smoothAudio.mid, this.targetAudio.mid);
      this.smoothAudio.treble = lerp(this.smoothAudio.treble, this.targetAudio.treble);
      this.smoothAudio.onset = lerp(this.smoothAudio.onset, this.targetAudio.onset);
      this.smoothAudio.voice = lerp(this.smoothAudio.voice, this.targetAudio.voice);
      this.smoothAudio.piano = lerp(this.smoothAudio.piano, this.targetAudio.piano);
      this.smoothAudio.crackle = lerp(this.smoothAudio.crackle, this.targetAudio.crackle);
      this.smoothAudio.breath = lerp(this.smoothAudio.breath, this.targetAudio.breath);
      this.smoothAudio.dim = lerp(this.smoothAudio.dim, this.targetAudio.dim);
      for (let i = 0; i < 24; i++) {
        this.smoothBands[i] = lerp(this.smoothBands[i], this.targetBands[i]);
      }
    }

    // WCAG 2.3.1 low-pass filter <= 0.7 Hz, clamped strictly to +/- 12%
    const rawLumaTarget =
      (this.smoothAudio.rms * 0.08 + (this.smoothAudio.breath - 0.5) * 0.08) *
      (this.state?.visual.reactivity ?? 0.55);
    const lpfAlpha = dt > 0 ? 1 - Math.exp(-2 * Math.PI * 0.7 * dt) : 0;
    this.wcagLumaMod += (rawLumaTarget - this.wcagLumaMod) * lpfAlpha;
    this.wcagLumaMod = Math.max(-0.12, Math.min(0.12, this.wcagLumaMod));
  }

  private zeroAllAudio(): void {
    this.targetAudio.rms = 0;
    this.targetAudio.bass = 0;
    this.targetAudio.mid = 0;
    this.targetAudio.treble = 0;
    this.targetAudio.onset = 0;
    this.targetAudio.voice = 0;
    this.targetAudio.piano = 0;
    this.targetAudio.crackle = 0;
    this.targetAudio.playingBit = 0;
    this.targetBands.fill(0);

    this.smoothAudio.rms = 0;
    this.smoothAudio.bass = 0;
    this.smoothAudio.mid = 0;
    this.smoothAudio.treble = 0;
    this.smoothAudio.onset = 0;
    this.smoothAudio.voice = 0;
    this.smoothAudio.piano = 0;
    this.smoothAudio.crackle = 0;
    this.smoothBands.fill(0);
    this.wcagLumaMod = 0;
  }

  private updateUbo(dt: number): void {
    const gl = this.gl;
    const d = this.uboData;
    const v = this.state?.visual;
    const lamp = LAMP_COLORS[this.state?.lamp_color ?? 'amber'] ?? LAMP_COLORS.amber;
    const reducedFlag = this.isReducedMotion() ? 1.0 : 0.0;
    const timeScale = this.getTimeScale();

    const intensity = v?.intensity ?? 0.68;
    const mist = v?.mist ?? 0.42;
    const refraction = v?.refraction ?? 0.58;
    const reactivity = v?.reactivity ?? 0.55;
    const cameraMotion = v?.camera_motion ?? 0.45;
    const glassOpacity = v?.glass_opacity ?? 0.52;
    const backdropModeStr = v?.backdrop_mode ?? 'pure';
    const backdropModeNum =
      backdropModeStr === 'fluid' ? 1.0 : backdropModeStr === 'custom' ? 2.0 : backdropModeStr === 'pure' ? 3.0 : 0.0;
    const fogHealSec = Math.max(6.0, Math.min(14.0, 14.0 - mist * 8.0));

    // [0..4] uViewport
    d[0] = this.backingWidth;
    d[1] = this.backingHeight;
    d[2] = this.backingWidth / Math.max(1, this.backingHeight);
    d[3] = this.renderScale;

    // [4..8] uTiming
    d[4] = this.animTime;
    d[5] = timeScale;
    d[6] = dt;
    d[7] = reducedFlag;

    // [8..12] uParamsA
    d[8] = intensity;
    d[9] = mist;
    d[10] = refraction;
    d[11] = reactivity;

    // [12..16] uParamsB
    d[12] = cameraMotion;
    d[13] = glassOpacity;
    d[14] = this.scatterAmount;
    d[15] = this.targetAudio.playingBit;

    // [16..20] uAudioA
    d[16] = this.smoothAudio.rms;
    d[17] = this.smoothAudio.bass;
    d[18] = this.smoothAudio.mid;
    d[19] = this.smoothAudio.treble;

    // [20..24] uAudioB
    d[20] = this.smoothAudio.onset;
    d[21] = this.smoothAudio.voice;
    d[22] = this.smoothAudio.piano;
    d[23] = this.smoothAudio.crackle;

    // [24..28] uBreathDim
    d[24] = this.smoothAudio.breath;
    d[25] = this.smoothAudio.dim;
    d[26] = this.hasBackdropTex ? 1.0 : 0.0;
    d[27] = this.backdropAspect;

    // [28..32] uLampPrimary
    d[28] = lamp.primary[0];
    d[29] = lamp.primary[1];
    d[30] = lamp.primary[2];
    d[31] = fogHealSec;

    // [32..36] uLampCore
    d[32] = lamp.core[0];
    d[33] = lamp.core[1];
    d[34] = lamp.core[2];
    d[35] = this.wcagLumaMod;

    // [36..40] uStageBg
    d[36] = lamp.stageBg[0];
    d[37] = lamp.stageBg[1];
    d[38] = lamp.stageBg[2];
    d[39] = backdropModeNum;

    // [40..44] uTextRect (bottom-left UV [0..1])
    d[40] = this.textRect.x;
    d[41] = this.textRect.y;
    d[42] = this.textRect.w;
    d[43] = this.textRect.h;

    // [44..48] uPointer (bottom-left UV [0..1])
    d[44] = this.pointer.px;
    d[45] = this.pointer.py;
    d[46] = this.pointer.down ? 1.0 : 0.0;
    d[47] = this.pointer.speed;

    // [48..52] uFluidA / [52..56] uFluidB (dual-colour gradient fluid tones)
    d[48] = lamp.fluidA[0];
    d[49] = lamp.fluidA[1];
    d[50] = lamp.fluidA[2];
    d[51] = this.softwareGl ? 1.0 : 0.0;
    d[52] = lamp.fluidB[0];
    d[53] = lamp.fluidB[1];
    d[54] = lamp.fluidB[2];
    d[55] = 0.0;

    // [56..80] uBands[6]
    for (let i = 0; i < 24; i++) {
      d[56 + i] = this.smoothBands[i];
    }

    gl.bindBuffer(gl.UNIFORM_BUFFER, this.ubo);
    gl.bufferSubData(gl.UNIFORM_BUFFER, 0, d);
    gl.bindBuffer(gl.UNIFORM_BUFFER, null);
  }

  private renderFrame(dt: number): void {
    if (this.contextLost || this.fallback || !this.fbosInitialized) return;
    if (!this.compileOk || !this.linkOk) return;
    const gl = this.gl;

    // Upload newly decoded video frame (via RVFC or currentTime fallback) before Pass 1
    if (this.videoEl && this.videoReady && !this.proceduralBackdrop()) {
      const shouldUpload = this.videoHasRvfc
        ? this.videoHasNewFrame
        : this.videoEl.readyState >= 2 && this.videoEl.currentTime !== this.videoLastTime;
      if (shouldUpload) {
        this.videoHasNewFrame = false;
        this.videoLastTime = this.videoEl.currentTime;
        this.uploadVideoToTexture(this.videoEl);
        // A video can brighten after its first frame; re-measure at most every 2 s so the card
        // mask follows the picture without turning the probe into per-frame work.
        const nowMs = performance.now();
        if (nowMs - this.lastVideoLumaAt > 2000) {
          this.lastVideoLumaAt = nowMs;
          this.publishLuma(this.videoEl);
        }
      }
    }

    this.updateUbo(dt);

    // Point cloud preset morph: the same cloud re-forms into the next shape (~0.9s)
    const scene = this.getResolvedScene();
    const fullscreen = fullscreenScene(scene);
    this.ensurePrograms(scene);
    if (!this.compileOk || !this.linkOk) return;
    if (!fullscreen && scene !== 'rain_glass' && scene !== 'hearth_ember' && scene !== 'moonlit_caustics') {
      const target = scene === 'pure_glass' ? this.pointPreset : pointPresetIndex(scene);
      if (target !== this.pointPreset) {
        this.pointPrevPreset = this.pointPreset;
        this.pointPreset = target;
        this.pointMorph = this.isReducedMotion() ? 0 : 1;
        this.pointMorphStartAt = performance.now();
      }
    }
    if (this.pointMorph > 0) {
      // Wall-clock based so slow frames do not stretch the transition
      this.pointMorph = Math.max(0, 1 - (performance.now() - this.pointMorphStartAt) / 900);
    }

    gl.bindVertexArray(this.emptyVao);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.BLEND);

    // Pass 1: Render backdrop (image/video cover or Monet fluid) -> uBackdropFBO -> native NPOT Mipmap
    if (this.progBackdrop && this.backdropFbo && this.backdropTex && this.imageTex) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.backdropFbo);
      gl.viewport(0, 0, this.backingWidth, this.backingHeight);
      gl.useProgram(this.progBackdrop.program);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.imageTex);
      gl.uniform1i(this.progBackdrop.uniforms.uImageTex, 0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.bindTexture(gl.TEXTURE_2D, null);
    }

    if (fullscreen) {
      // Single-pass healing scene: optional shared wipe mask, then one full-screen draw.
      if (fullscreen.usesMask) this.renderWipeMaskPass();
      const prog = this.progScene.get(scene);
      if (prog && this.backdropTex) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.useProgram(prog.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(prog.uniforms.uBackdropTex, 0);
        if (fullscreen.usesMask) {
          const maskTex = this.rainMaskTexs[this.rainMaskPing];
          if (maskTex) {
            gl.activeTexture(gl.TEXTURE1);
            gl.bindTexture(gl.TEXTURE_2D, maskTex);
            gl.uniform1i(prog.uniforms.uMaskTex, 1);
          }
        }
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
      }
    } else if (scene === 'rain_glass') {
      // Pass 1b: Half-res RG8 ping-pong persistent rain wipe/wetness mask
      this.renderWipeMaskPass();

      // Pass 3: Rainy night glass composite
      const activeMaskTex = this.rainMaskTexs[this.rainMaskPing];
      if (this.progRainGlass && this.backdropTex && activeMaskTex) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.useProgram(this.progRainGlass.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(this.progRainGlass.uniforms.uBackdropTex, 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, activeMaskTex);
        gl.uniform1i(this.progRainGlass.uniforms.uMaskTex, 1);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
      }
    } else if (scene === 'hearth_ember') {
      // Pass 2: Half-res 3,200 instanced quad rising embers (premultiplied alpha, NO gl.POINTS)
      if (
        this.progHearthEmber &&
        this.particleFbo &&
        this.hearthSeedTex
      ) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.particleFbo);
        gl.viewport(0, 0, this.particleWidth, this.particleHeight);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

        gl.useProgram(this.progHearthEmber.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.hearthSeedTex);
        gl.uniform1i(this.progHearthEmber.uniforms.uParticleSeedTex, 0);
        gl.uniform1i(this.progHearthEmber.uniforms.uSeedTexWidth, HEARTH_SEED_TEX_WIDTH);

        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, this.hearthEmberCount);

        gl.disable(gl.BLEND);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      }

      // Pass 3: Hearth ember composite + convective heat distortion + optical glass card
      if (this.progHearthComposite && this.backdropTex && this.particleTex) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.useProgram(this.progHearthComposite.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(this.progHearthComposite.uniforms.uBackdropTex, 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, this.particleTex);
        gl.uniform1i(this.progHearthComposite.uniforms.uParticleTex, 1);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
      }
    } else if (scene === 'moonlit_caustics') {
      // Pass 3: Moonlit caustics, 8-slot ripple interference, fluted glass & 4-7-8 tidal ring
      if (this.progMoonlitCaustics && this.backdropTex) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.useProgram(this.progMoonlitCaustics.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(this.progMoonlitCaustics.uniforms.uBackdropTex, 0);

        const ripplesLoc =
          this.progMoonlitCaustics.uniforms['uRipples[0]'] ??
          this.progMoonlitCaustics.uniforms.uRipples;
        if (ripplesLoc) {
          gl.uniform4fv(ripplesLoc, this.ripples);
        }
        const breatheLoc = this.progMoonlitCaustics.uniforms.uBreathe478;
        if (breatheLoc) {
          gl.uniform1f(breatheLoc, this.state?.lamp_mode === 'breathe_478' ? 1.0 : 0.0);
        }

        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
      }
    } else {
      // Point cloud stage (8 presets) and the pure glass stage share one composite
      const preset = scene === 'pure_glass' ? -1 : pointPresetIndex(scene);
      const isMosaic = preset === 1;
      // Low-spec doctrine: software rasterisers draw a thinner cloud without dispersion
      const softThin = this.softwareGl && !this.options.fullDensity;
      const stride = softThin ? 6 : this.renderScale < 0.75 ? 2 : 1;

      // Pass 2: full-res instanced quad point cloud (additive, NO gl.POINTS)
      if (this.progPointCloud && this.pointFbo && this.pointSeedTex && this.backdropTex && preset >= 0) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.pointFbo);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE);

        gl.useProgram(this.progPointCloud.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.pointSeedTex);
        gl.uniform1i(this.progPointCloud.uniforms.uParticleSeedTex, 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(this.progPointCloud.uniforms.uBackdropTex, 1);
        gl.uniform1i(this.progPointCloud.uniforms.uSeedTexWidth, POINT_SEED_TEX_WIDTH);
        gl.uniform1i(this.progPointCloud.uniforms.uStride, stride);
        gl.uniform1i(this.progPointCloud.uniforms.uPreset, this.pointPreset);
        gl.uniform1i(this.progPointCloud.uniforms.uPrevPreset, this.pointPrevPreset);
        gl.uniform1f(this.progPointCloud.uniforms.uMorph, this.pointMorph);

        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, Math.max(1, Math.floor(this.pointCount / stride)));

        gl.disable(gl.BLEND);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      }

      // Pass 3: stage + points (chromatic split) + optical glass card + clean tone map
      if (this.progPointComposite && this.backdropTex && this.pointTex) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.viewport(0, 0, this.backingWidth, this.backingHeight);
        gl.useProgram(this.progPointComposite.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, this.backdropTex);
        gl.uniform1i(this.progPointComposite.uniforms.uBackdropTex, 0);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, this.pointTex);
        gl.uniform1i(this.progPointComposite.uniforms.uPointTex, 1);
        const refraction = this.state?.visual.refraction ?? 0.58;
        // Media backdrops are shown as authored (the artwork is the hero); only the mosaic
        // dims the stage, because it rebuilds the picture from points.
        const dimOf = (p: number) => (p === 1 ? 0.07 : 1.0);
        const m = this.pointMorph;
        const stageDim = preset < 0 ? 1.0 : m > 0 ? dimOf(this.pointPrevPreset) * m + dimOf(this.pointPreset) * (1 - m) : dimOf(this.pointPreset);
        gl.uniform4f(
          this.progPointComposite.uniforms.uPointParams,
          stageDim, // the mosaic rebuilds the image from points, so the stage is dimmed
          preset < 0 ? 0.0 : 1.5, // point gain
          softThin ? 0.0 : refraction * 0.9, // dispersion in px (kept under the point size)
          0.0
        );
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, null);
      }
    }
  }
}

export function createRadioRenderer(
  canvas: HTMLCanvasElement,
  options: RadioRendererOptions = {}
): RadioRenderer {
  // Context attributes, checked against MDN's WebGL best practices:
  //  - alpha: true. MDN asks for this ("Avoid alpha:false, which can be expensive") because an RGB
  //    back buffer may have to be emulated on an RGBA surface. Every pass that draws to the canvas
  //    writes alpha 1.0 (shaders/*.ts final passes; only the FBO-only particle and mask passes write
  //    0.0), so the stage stays a full-window opaque surface.
  //  - preserveDrawingBuffer: true, kept on purpose. Nothing in the product reads the WebGL buffer
  //    (the host captures the native window), but the verification harness samples the canvas from a
  //    later animation frame; with `false` the buffer is already cleared there and every probe reads
  //    black. The cost is a copy per presented frame, which MDN does not list as a hot spot.
  //  - powerPreference: 'default', not 'high-performance'. The stage is a healing backdrop that can
  //    run for hours and mostly idles at 20 fps; asking for the discrete GPU would trade battery for
  //    nothing. Degradation is the governor's job (GPU fence latency -> renderScale).
  let gl: WebGL2RenderingContext | null = null;
  try {
    gl = canvas.getContext('webgl2', {
      alpha: true,
      antialias: false,
      depth: false,
      stencil: false,
      preserveDrawingBuffer: true,
      powerPreference: 'default',
    });
  } catch {
    gl = null;
  }

  // Chromium is removing the automatic SwiftShader fallback (Chrome Platform Status, milestone
  // 139), so context creation can simply fail on a machine without a GPU: the Canvas2D renderer is
  // then the only stage, never a black window.
  if (!gl) {
    options.onRendererKindChange?.('canvas2d');
    return new RadioFallback2DRenderer(canvas, options, 0);
  }

  try {
    const renderer = new WebGL2RadioRenderer(canvas, gl, options);
    options.onRendererKindChange?.('webgl2');
    return renderer;
  } catch (err) {
    // A context that exists but cannot be initialised (allocation failure, driver quirk) must not
    // take the whole page down with it. A canvas keeps its first context type forever, so the
    // Canvas2D stage needs a fresh element in the same place.
    console.error('[RadioWebGL2] WebGL2 stage init failed, falling back to Canvas2D', err);
    const fresh = canvas.cloneNode(false) as HTMLCanvasElement;
    canvas.replaceWith(fresh);
    options.onRendererKindChange?.('canvas2d');
    return new RadioFallback2DRenderer(fresh, options, 0);
  }
}
