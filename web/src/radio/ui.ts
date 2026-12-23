import type {
  RadioBridgeEvent,
  RadioBridgeState,
  RadioStationSummary,
  RadioUiAction,
  RadioVisualParams,
  RadioVisualSlot,
} from '../bridge.generated';
import { applyLocale, getCopy, normalizeLocale, type RadioLocale } from '../shared/i18n';
import type { RadioRendererKind, RadioTextRect } from './engine';
import {
  POINT_CLOUD_SCENES,
  contrastRatio,
  relativeLuminance,
  resolveRadioScene,
} from './fallback2d';
import { createGlass, type GlassController } from './glass';

const BANNED_FONTS = new Set([
  'serif',
  'inter',
  'simsun',
  'times new roman',
  'georgia',
  'garamond',
  'palatino',
]);

const DEFAULT_VISUAL: RadioVisualParams = {
  scene: 'auto',
  backdrop_mode: 'pure',
  mood_preset: 'balanced',
  intensity: 0.68,
  mist: 0.42,
  refraction: 0.58,
  reactivity: 0.55,
  camera_motion: 0.45,
  glass_opacity: 0.52,
};

const MOOD_CURVES: Record<'calm' | 'balanced' | 'expressive', { reactivity: number; camera_motion: number }> = {
  calm: { reactivity: 0.25, camera_motion: 0.18 },
  balanced: { reactivity: 0.55, camera_motion: 0.45 },
  expressive: { reactivity: 0.9, camera_motion: 0.8 },
};

const FM_MIN = 88.0;
const FM_MAX = 108.0;

/** Final-minute window for the sleep-timer ending hint (host refreshes the state every second here). */
const SLEEP_HINT_WINDOW_SECS = 60;
const SLEEP_EXTEND_MINUTES = 15;
/** Coalesces bursts of lyric updates so the polite live region speaks one line, not every tick. */
const LYRIC_DEBOUNCE_MS = 200;
/** Matches the CSS fade of the dial cheat-sheet before it leaves the accessibility tree. */
const DIAL_HINT_FADE_MS = 200;

/** Lyric card mask colour; keep in sync with the rgba() in radio.css. */
const CARD_MASK_RGB: readonly [number, number, number] = [16, 12, 10];
/** Mask alpha the dark procedural stages have always used (and the Canvas2D fallback's denser card). */
const CARD_MASK_FLOOR_PROCEDURAL = 0.38;
const CARD_MASK_FLOOR_CANVAS2D = 0.58;
const CARD_MASK_MAX = 0.94;
/** WCAG 1.4.3 body text; the margin absorbs the neutral-grey approximation of a colour backdrop. */
const CARD_CONTRAST_TARGET = 4.6;
/** Right-toolbar icons are necessary graphics (DESIGN §2.2: >= 3:1), not body text. */
const TOOLBAR_CONTRAST_TARGET = 3.0;
/** Mask alpha the right toolbar has always used on the near-black procedural stages. */
const TOOLBAR_MASK_FLOOR_PROCEDURAL = 0.38;
/** Behind a bright station artwork or custom picture the toolbar is never lighter than this. */
const TOOLBAR_MASK_FLOOR_BRIGHT = 0.62;
/** Wheel tuning previews while it turns and commits once, this long after the last notch. */
const DIAL_WHEEL_COMMIT_MS = 150;
/** Global ArrowUp / ArrowDown volume step (5 %). */
const VOLUME_KEY_STEP = 0.05;
/** Mask alpha the top pills / pure-glow pill / entry hint have always used on the dark stages. */
const PILL_MASK_FLOOR_PROCEDURAL = 0.54;
/** Muted: the slider parks at its minimum and both the readout and the value text say 0 %. */
const MUTED_SLIDER_VALUE = '0.05';

/**
 * Lane-local strings for the controls this lane added (the shared copy table in
 * `web/src/shared/i18n.ts` belongs to another lane). Only the current locale is ever shown.
 */
const RADIO_LOCAL_COPY: Record<
  RadioLocale,
  {
    lyricHold: string;
    lyricHoldOn: string;
    lyricReasonOffline: string;
    lyricReasonEmpty: string;
    volumeAnnouncement: (pct: number) => string;
    mute: string;
    unmute: string;
    announcedMuted: string;
    announcedUnmuted: string;
  }
> = {
  'zh-CN': {
    lyricHold: '不自动换句',
    lyricHoldOn: '已停止自动换句',
    lyricReasonOffline: '离线中，金句暂不更新。',
    lyricReasonEmpty: '这一台暂时没有可显示的段落。',
    volumeAnnouncement: (pct) => `音量 ${pct}%`,
    mute: '静音',
    unmute: '取消静音',
    announcedMuted: '已静音',
    announcedUnmuted: '已取消静音',
  },
  'en-US': {
    lyricHold: 'Keep the current line',
    lyricHoldOn: 'Line updates are paused',
    lyricReasonOffline: 'Offline, so the line stays as it is.',
    lyricReasonEmpty: 'This station has no line to show right now.',
    volumeAnnouncement: (pct) => `Volume ${pct}%`,
    mute: 'Mute',
    unmute: 'Unmute',
    announcedMuted: 'Muted',
    announcedUnmuted: 'Unmuted',
  },
};

function parseCssColor(value: string): [number, number, number] | null {
  const nums = value.match(/-?\d*\.?\d+/g);
  if (!nums || nums.length < 3) return null;
  const rgb: [number, number, number] = [Number(nums[0]), Number(nums[1]), Number(nums[2])];
  return rgb.every((c) => Number.isFinite(c)) ? rgb : null;
}

/** sRGB channel of the neutral grey whose WCAG relative luminance is `luma`. */
function greyChannelForLuminance(luma: number): number {
  const c = luma <= 0.0031308 ? luma * 12.92 : 1.055 * Math.pow(luma, 1 / 2.4) - 0.055;
  return Math.min(255, Math.max(0, c * 255));
}

/**
 * Smallest mask alpha that keeps every given colour at or above `target`, given the relative
 * luminance of the picture behind the glass.
 *
 * `colors` are computed `color` values (CSS colours, so the lamp accent is covered). The backdrop
 * is modelled as a neutral grey at `backdropLuma` plus headroom: the stage tone-maps and blurs the
 * picture, so the measured value is a lower bound. Returns `CARD_MASK_MAX` when a colour cannot be
 * read, because an unknown colour must never be trusted.
 */
function requiredMaskAlpha(backdropLuma: number, colors: readonly string[], target: number): number {
  const parsed = colors.map(parseCssColor);
  if (parsed.length === 0 || parsed.some((c) => c === null)) return CARD_MASK_MAX;
  const textLuma = (parsed as [number, number, number][]).map(relativeLuminance);
  const luma = Math.min(1, Math.max(0, backdropLuma) * 1.15 + 0.02);
  const backdrop = greyChannelForLuminance(luma);
  for (let step = 0; step <= 100; step++) {
    const alpha = step / 100;
    const composite: [number, number, number] = [0, 1, 2].map(
      (i) => backdrop * (1 - alpha) + CARD_MASK_RGB[i] * alpha
    ) as [number, number, number];
    const bgLuma = relativeLuminance(composite);
    if (textLuma.every((t) => contrastRatio(t, bgLuma) >= target)) {
      return alpha;
    }
  }
  return CARD_MASK_MAX;
}

/** Lyric-card text: WCAG 1.4.3 body text (4.5:1 plus a small margin for the grey approximation). */
export function requiredCardMaskAlpha(backdropLuma: number, textColors: readonly string[]): number {
  return requiredMaskAlpha(backdropLuma, textColors, CARD_CONTRAST_TARGET);
}

/**
 * Same solver for the right toolbar, whose icons only have to clear the 3:1 necessary-graphics
 * ratio (DESIGN §2.2). The card's 4.5:1 target would make the rail heavier than the card.
 */
export function requiredToolbarMaskAlpha(backdropLuma: number, iconColors: readonly string[]): number {
  return requiredMaskAlpha(backdropLuma, iconColors, TOOLBAR_CONTRAST_TARGET);
}

type GlassMode = 'dispersion' | 'soft';
type DensityMode = 'fine' | 'balanced' | 'eco';

const DENSITY_SCALE: Record<DensityMode, number> = {
  fine: 1.0,
  balanced: 0.6,
  eco: 0.32,
};

const FX_PREFS_KEY = 'glowRadioFxPrefs';

function clamp(v: number, min: number, max: number): number {
  return Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : min;
}

function roundMhz(mhz: number): number {
  return Math.round(clamp(mhz, FM_MIN, FM_MAX) * 10) / 10;
}

function sanitizeFontStack(raw: string | undefined, extraFamily?: string): string {
  const parts = (raw || '')
    .split(',')
    .map((p) => p.trim())
    .filter((p) => {
      const unquoted = p.replace(/^['"]|['"]$/g, '').trim().toLowerCase();
      return unquoted.length > 0 && !BANNED_FONTS.has(unquoted);
    });
  if (extraFamily) {
    const cleanExtra = `"${extraFamily.replace(/["\\]/g, '')}"`;
    if (!parts.some((p) => p.replace(/^['"]|['"]$/g, '').toLowerCase() === extraFamily.toLowerCase())) {
      parts.unshift(cleanExtra);
    }
  }
  if (parts.length === 0) {
    return '"LXGW WenKai", "Source Han Serif SC", "Noto Serif SC", "Songti SC", "Noto Serif CJK SC", "Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC", sans-serif';
  }
  if (!parts.some((p) => p.toLowerCase() === 'sans-serif')) {
    parts.push('sans-serif');
  }
  return parts.join(', ');
}

export interface RadioUiCallbacks {
  onEmit: (event: RadioBridgeEvent) => void;
  onLocalVisualChange: (params: RadioVisualParams) => void;
  onLocalLampChange: (color?: string, mode?: string) => void;
  onLocalFreezeChange: (frozen: boolean) => void;
  onTextRectChange: (rect: RadioTextRect) => void;
  onScatter: () => void;
  onQualityChange?: (densityScale: number) => void;
  getDebugSnapshot?: () => { softwareGl: boolean };
}

export class RadioUiController {
  private readonly callbacks: RadioUiCallbacks;
  private locale: RadioLocale = 'zh-CN';
  private state: RadioBridgeState | null = null;
  private stations: RadioStationSummary[] = [];
  private visual: RadioVisualParams = { ...DEFAULT_VISUAL };
  private lampColor = 'amber';
  private lampMode = 'audio';
  private frozen = false;
  private localPureGlow = false;
  private loadedFontUrl: string | null = null;
  private loadedFontFamily: string | null = null;
  private fontLoadGen = 0;
  private visualSlots: RadioVisualSlot[] = [];
  private entryRitualDone = false;
  private entryRitualTimers: number[] = [];
  private topIdleTimer: number | undefined;
  private visualThrottleTimer: number | undefined;
  private pendingVisualEmit = false;
  private activeDialPointerId: number | null = null;
  private dialDragging = false;
  private dialDragStartX = 0;
  private dialDragStartMhz = FM_MIN;
  private dialWheelTimer: number | undefined;
  private dialWheelPending = false;
  /** Last MHz the host was told about; a commit that would not change it is not sent. */
  private dialCommittedMhz = 98.6;
  private previewMhz = 98.6;
  private lastDialKeyChanged = false;
  private clockTimer: number | undefined;
  private sleepHintShown = false;
  private sleepHintText = '';
  private lyricTimer: number | undefined;
  private pendingLyricText: string | null = null;
  private lastLyricText = '';
  /** 「不自动换句」: the line stops updating on its own and leaves the polite live region. */
  private lyricHold = false;
  private lastLyricReason = '';
  private rendererKind: RadioRendererKind = 'webgl2';
  private backdropLuma: number | null = null;
  private backdropLumaObserver: MutationObserver | null = null;
  private lastAnnounced = '';
  /** Host-owned mute (`state.muted`); flipped optimistically and corrected by the next sync. */
  private muted = false;
  private dialHintDismissed = false;
  private dialHintWanted = false;
  private dialHintTimer: number | undefined;

  // DOM refs
  private readonly root = document.documentElement;
  private readonly stageCanvas = document.getElementById('radio-canvas');
  private readonly topBar = document.getElementById('top-bar')!;
  private readonly lyricCard = document.getElementById('lyric-card')!;
  private readonly stationFreq = document.getElementById('station-freq')!;
  private readonly stationName = document.getElementById('station-name')!;
  private readonly statusBadge = document.getElementById('status-badge')!;
  private readonly lyricLine = document.getElementById('lyric-line')!;
  private readonly lyricReason = document.getElementById('lyric-reason')!;
  private readonly btnLyricHold = document.getElementById('btn-lyric-hold') as HTMLButtonElement;
  private readonly nowPlayingTitle = document.getElementById('now-playing-title')!;
  private readonly sourceHint = document.getElementById('source-hint')!;
  private readonly streamMeta = document.getElementById('stream-meta')!;
  private readonly pureGlowPill = document.getElementById('pure-glow-pill')!;
  private readonly sleepLabel = document.getElementById('sleep-label')!;
  private readonly topClock = document.getElementById('top-clock')!;
  private readonly rightToolbar = document.getElementById('right-toolbar')!;
  private readonly fxPopover = document.getElementById('fx-popover')!;
  private readonly stationPopover = document.getElementById('station-popover')!;
  private readonly stationList = document.getElementById('station-list')!;
  private readonly fmDial = document.getElementById('fm-dial')!;
  private readonly fmNeedle = document.getElementById('fm-needle')!;
  private readonly fmReadout = document.getElementById('fm-readout')!;
  private readonly volumeSlider = document.getElementById('volume-slider') as HTMLInputElement;
  private readonly volumeReadout = document.getElementById('volume-readout')!;
  private readonly volumeWrap = document.getElementById('volume-wrap')!;
  private readonly btnMute = document.getElementById('btn-mute') as HTMLButtonElement;
  private readonly toastRegion = document.getElementById('toast-region')!;
  private readonly srLive = document.getElementById('sr-live')!;
  private readonly sleepHint = document.getElementById('sleep-hint')!;
  private readonly sleepHintExtend = document.getElementById('sleep-hint-extend') as HTMLButtonElement;
  private readonly fmRibbon = document.getElementById('fm-ribbon')!;
  private readonly fmDialHint = document.getElementById('fm-dial-hint')!;

  private readonly btnBackShelf = document.getElementById('btn-back-shelf') as HTMLButtonElement;
  private readonly btnBackReader = document.getElementById('btn-back-reader') as HTMLButtonElement;
  private readonly btnToggleSidebar = document.getElementById('btn-toggle-sidebar') as HTMLButtonElement;
  private readonly btnSleepTimer = document.getElementById('btn-sleep-timer') as HTMLButtonElement;
  private readonly btnFreeze = document.getElementById('btn-freeze') as HTMLButtonElement;
  private readonly btnPureGlow = document.getElementById('btn-pure-glow') as HTMLButtonElement;
  private readonly btnExitPureGlow = document.getElementById('btn-exit-pure-glow') as HTMLButtonElement;
  private readonly btnFavorite = document.getElementById('btn-favorite') as HTMLButtonElement;
  private readonly btnPlayPause = document.getElementById('btn-play-pause') as HTMLButtonElement;
  private readonly btnPrevStation = document.getElementById('btn-prev-station') as HTMLButtonElement;
  private readonly btnNextStation = document.getElementById('btn-next-station') as HTMLButtonElement;
  private readonly btnNextSegment = document.getElementById('btn-next-segment') as HTMLButtonElement;
  private readonly btnSaveJournal = document.getElementById('btn-save-journal') as HTMLButtonElement;
  private readonly btnFxConsole = document.getElementById('btn-fx-console') as HTMLButtonElement;
  private readonly btnStationList = document.getElementById('btn-station-list') as HTMLButtonElement;
  private readonly btnExploreDrawer = document.getElementById('btn-explore-drawer') as HTMLButtonElement;
  private readonly btnPalette = document.getElementById('btn-palette') as HTMLButtonElement;
  private readonly btnCloseFx = document.getElementById('btn-close-fx') as HTMLButtonElement;
  private readonly btnCloseStations = document.getElementById('btn-close-stations') as HTMLButtonElement;
  private readonly btnPickBackdrop = document.getElementById('btn-pick-backdrop') as HTMLButtonElement;
  private readonly btnClearBackdrop = document.getElementById('btn-clear-backdrop') as HTMLButtonElement;
  private readonly btnOpenExploreFromList = document.getElementById('btn-open-explore-from-list') as HTMLButtonElement;
  private readonly slotNameInput = document.getElementById('slot-name-input') as HTMLInputElement;
  private readonly entryRitualHint = document.getElementById('entry-ritual-hint') as HTMLElement;
  private readonly btnDismissEntryHint = document.getElementById('btn-dismiss-entry-hint') as HTMLButtonElement;

  private readonly sceneButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-scene]'));
  private readonly moodButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-mood]'));
  private readonly lampColorButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-lamp-color]'));
  private readonly lampModeButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-lamp-mode]'));
  private readonly backdropButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-backdrop-mode]'));
  private readonly glassButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-glass]'));
  private readonly densityButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-density]'));
  private readonly paramSliders = Array.from(document.querySelectorAll<HTMLInputElement>('input[data-param]'));
  private readonly slotApplyButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-slot-apply]'));
  private readonly slotSaveButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-slot-save]'));

  private glass: GlassController | null = null;
  private glassMode: GlassMode = 'dispersion';
  private densityMode: DensityMode = 'fine';
  private autoSoftGlass = false;
  private glassForced = false;

  constructor(callbacks: RadioUiCallbacks) {
    this.callbacks = callbacks;
    this.loadFxPrefs();
    this.applyLanguage('zh-CN');
    this.applyLyricHoldState();
    this.bindActions();
    this.bindToolbarFocusgroupFallback();
    this.bindPopovers();
    this.bindSliders();
    this.bindFmDial();
    this.bindSleepHintExtend();
    this.bindDialHint();
    this.bindTopIdle();
    this.bindTextRectObserver();
    this.bindGlobalShortcuts();
    this.initStaggerFallback();
    this.initGlass();
    this.bindBackdropLuma();
    this.updateClock();
    this.syncRangeVisuals();
    this.scheduleFontWarmup();
  }

  /**
   * The embedded 13.8 MB CJK face is only needed by the lyric card, and parsing + rasterizing it
   * stalls the main thread for 20-25 s under software GL. Warming it up before the first frame
   * (a <link rel="preload"> used to do exactly that) pushed that stall in front of `ready`, so the
   * warm-up waits for the first painted frame and then for an idle slot. The lyric line keeps
   * font-display: swap, so it paints in the fallback face and swaps once the face has landed.
   */
  private scheduleFontWarmup(): void {
    const warm = () => {
      const fonts = document.fonts as FontFaceSet | undefined;
      if (!fonts?.load) return;
      const sample = getCopy(this.locale).defaultLyricLine;
      void fonts.load(`500 20px "LXGW WenKai"`, sample).catch(() => undefined);
      void fonts.load(`400 20px "LXGW WenKai"`, sample).catch(() => undefined);
    };
    const afterFirstFrame = () => {
      const idle = (window as Window & { requestIdleCallback?: (cb: () => void, opts?: { timeout: number }) => number })
        .requestIdleCallback;
      if (typeof idle === 'function') idle(warm, { timeout: 4000 });
      else window.setTimeout(warm, 1200);
    };
    requestAnimationFrame(() => requestAnimationFrame(afterFirstFrame));
  }

  private loadFxPrefs(): void {
    try {
      const raw = window.localStorage.getItem(FX_PREFS_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw) as { glass?: string; density?: string; holdLyric?: boolean };
      if (parsed.glass === 'soft' || parsed.glass === 'dispersion') this.glassMode = parsed.glass;
      if (parsed.density === 'fine' || parsed.density === 'balanced' || parsed.density === 'eco') {
        this.densityMode = parsed.density;
      }
      if (typeof parsed.holdLyric === 'boolean') this.lyricHold = parsed.holdLyric;
    } catch {
      // storage may be unavailable under the custom protocol origin; defaults apply
    }
  }

  private saveFxPrefs(): void {
    try {
      window.localStorage.setItem(
        FX_PREFS_KEY,
        JSON.stringify({ glass: this.glassMode, density: this.densityMode, holdLyric: this.lyricHold })
      );
    } catch {
      // ignore
    }
  }

  private initGlass(): void {
    const reduced =
      typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    this.glass = createGlass(this.root);
    // Low-spec doctrine: software rasterisers and reduced-motion sessions start in soft mode
    const software = this.callbacks.getDebugSnapshot?.().softwareGl ?? false;
    if (reduced || !this.glass.supported || software) {
      this.glassMode = 'soft';
      this.autoSoftGlass = software;
    }
    // Verification-only override (?glass=dispersion): lets a software-GL test machine render
    // the real SVG displacement glass so it can be inspected; never set by the host.
    if (this.glass.supported && new URLSearchParams(window.location.search).get('glass') === 'dispersion') {
      this.glassMode = 'dispersion';
      this.autoSoftGlass = false;
      this.glassForced = true;
    }
    this.applyGlassMode();
    this.applyDensityMode();
  }

  private applyGlassMode(): void {
    const effective: GlassMode = this.autoSoftGlass ? 'soft' : this.glassMode;
    this.glass?.setMode(effective);
    for (const btn of this.glassButtons) {
      // The pressed state always shows what is actually on screen
      btn.setAttribute('aria-pressed', String(btn.dataset.glass === effective));
      const unavailable = btn.dataset.glass === 'dispersion' && (!this.glass?.supported || this.autoSoftGlass);
      btn.disabled = unavailable;
      btn.title = unavailable ? getCopy(this.locale).glassSoft : '';
    }
  }

  private applyDensityMode(): void {
    for (const btn of this.densityButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.density === this.densityMode));
    }
    this.callbacks.onQualityChange?.(DENSITY_SCALE[this.densityMode]);
  }

  /** Low-spec doctrine: when the render governor has to scale down, drop the SVG glass first. */
  public setPerformancePressure(pressure: boolean): void {
    if (this.glassForced || this.autoSoftGlass === pressure) return;
    this.autoSoftGlass = pressure;
    this.applyGlassMode();
  }

  public setRendererKind(kind: RadioRendererKind): void {
    this.rendererKind = kind;
    this.root.dataset.renderer = kind;
    this.applyCardGlassFloor();
  }

  public setActive(active: boolean): void {
    this.root.dataset.active = active ? 'true' : 'false';
    if (active && !document.hidden) {
      this.syncClockTimer();
    } else {
      this.stopClockTimer();
      if (this.topIdleTimer !== undefined) {
        clearTimeout(this.topIdleTimer);
        this.topIdleTimer = undefined;
      }
    }
  }

  /**
   * The top clock only ticks while the stage is live: parked, hidden or frozen (静帧暖光) it stops,
   * so a frozen stage has no self-updating text left (WCAG 2.2.2).
   */
  private syncClockTimer(): void {
    if (this.frozen || this.root.dataset.active === 'false' || document.hidden) {
      this.stopClockTimer();
      return;
    }
    this.updateClock();
    if (this.clockTimer === undefined) {
      this.clockTimer = window.setInterval(() => this.updateClock(), 15000);
    }
  }

  private stopClockTimer(): void {
    if (this.clockTimer !== undefined) {
      clearInterval(this.clockTimer);
      this.clockTimer = undefined;
    }
  }

  /** 静帧暖光 freezes the stage; the chrome follows so nothing keeps moving on its own. */
  private applyFrozenState(): void {
    this.root.dataset.frozen = this.frozen ? 'true' : 'false';
    this.syncClockTimer();
  }

  /**
   * The stage publishes the measured luminance of the backdrop picture on its canvas; watch the
   * attribute (no polling, no timer) and re-size the lyric card mask when it changes.
   */
  private bindBackdropLuma(): void {
    const canvas = this.stageCanvas;
    if (!canvas || typeof MutationObserver !== 'function') return;
    const read = () => {
      const raw = canvas.dataset.backdropLuma;
      const next = raw === undefined || raw === '' ? null : Number(raw);
      this.backdropLuma = next !== null && Number.isFinite(next) ? next : null;
      this.applyCardGlassFloor();
    };
    this.backdropLumaObserver = new MutationObserver(read);
    this.backdropLumaObserver.observe(canvas, {
      attributes: true,
      attributeFilter: ['data-backdrop-luma'],
    });
    read();
  }

  /** Computed text colours on the lyric card (the lamp accent included). */
  private cardTextColors(): string[] {
    const colors: string[] = [];
    for (const id of ['lyric-line', 'station-meta', 'lyric-sub', 'station-freq', 'status-badge']) {
      const el = document.getElementById(id);
      if (!el) continue;
      const color = window.getComputedStyle(el).color;
      if (color) colors.push(color);
    }
    return colors;
  }

  /**
   * Computed icon colours of the right toolbar. The primary play button is excluded: it paints its
   * own accent fill, so its glyph is read against that fill and not against the glass.
   */
  private toolbarIconColors(): string[] {
    const colors = new Set<string>();
    for (const el of Array.from(
      this.rightToolbar.querySelectorAll<HTMLElement>('.tool-btn:not(.tool-btn-primary)'),
    )) {
      const color = window.getComputedStyle(el).color;
      if (color) colors.add(color);
    }
    return [...colors];
  }

  /**
   * Computed text and icon colours of the top pills, the pure-glow pill and the entry hint. The
   * pills carry labels (body text) and glyphs, and every descendant can override the inherited
   * colour, so every node inside those surfaces is read.
   */
  private pillTextColors(): string[] {
    const colors = new Set<string>();
    const roots = Array.from(
      document.querySelectorAll<HTMLElement>('.top-btn, #pure-glow-pill, #entry-ritual-hint'),
    );
    for (const root of roots) {
      for (const el of [root, ...Array.from(root.querySelectorAll<HTMLElement>('*'))]) {
        const color = window.getComputedStyle(el).color;
        if (color) colors.add(color);
      }
    }
    return [...colors];
  }

  /**
   * The 词卡透光 slider owns the card density; this floor owns readability. On the procedural
   * (near-black) stages it stays at the historical recipe. Behind a station artwork or a custom
   * picture it rises to whatever keeps every text colour on the card at 4.5:1 against the measured
   * backdrop luminance.
   *
   * The right toolbar rides the same solver at the 3:1 necessary-graphics ratio, with a hard
   * bright-backdrop minimum of `TOOLBAR_MASK_FLOOR_BRIGHT` (alpha 0.38 was ~2.1:1 over white).
   */
  private applyCardGlassFloor(): void {
    const mode = this.visual.backdrop_mode;
    const mediaBackdrop = mode === 'station' || mode === 'custom';
    const base =
      this.rendererKind === 'canvas2d' ? CARD_MASK_FLOOR_CANVAS2D : CARD_MASK_FLOOR_PROCEDURAL;
    const needed =
      mediaBackdrop && this.backdropLuma !== null
        ? requiredCardMaskAlpha(this.backdropLuma, this.cardTextColors())
        : base;
    const floor = Math.min(CARD_MASK_MAX, Math.max(base, needed));
    this.root.style.setProperty('--card-glass-floor', floor.toFixed(3));

    const solvedToolbar =
      mediaBackdrop && this.backdropLuma !== null
        ? requiredToolbarMaskAlpha(this.backdropLuma, this.toolbarIconColors())
        : TOOLBAR_MASK_FLOOR_PROCEDURAL;
    const toolbarFloor = mediaBackdrop
      ? Math.min(CARD_MASK_MAX, Math.max(TOOLBAR_MASK_FLOOR_BRIGHT, solvedToolbar))
      : TOOLBAR_MASK_FLOOR_PROCEDURAL;
    this.root.style.setProperty('--toolbar-glass-floor', toolbarFloor.toFixed(3));

    // Top pills / pure-glow pill / entry hint: same solver, same 3:1 necessary-graphics target and
    // the same bright-backdrop minimum (R08 §2: 0.54 left a white label short of 3:1 on a bright
    // picture and only survived on its text-shadow).
    const solvedPills =
      mediaBackdrop && this.backdropLuma !== null
        ? requiredToolbarMaskAlpha(this.backdropLuma, this.pillTextColors())
        : PILL_MASK_FLOOR_PROCEDURAL;
    const pillFloor = mediaBackdrop
      ? Math.min(CARD_MASK_MAX, Math.max(TOOLBAR_MASK_FLOOR_BRIGHT, solvedPills))
      : PILL_MASK_FLOOR_PROCEDURAL;
    this.root.style.setProperty('--pill-glass-floor', pillFloor.toFixed(3));
  }

  public syncStations(stations: RadioStationSummary[]): void {
    this.stations = stations;
    this.renderStationList();
  }

  public syncState(state: RadioBridgeState): void {
    const prevState = this.state;
    const prevStationId = prevState?.station_id;
    this.state = state;
    this.localPureGlow = state.pure_glow;
    this.syncPureGlowChrome();
    this.visual = { ...state.visual };
    this.visualSlots = (state.visual_slots ?? []).slice(0, 3);
    this.lampColor = state.lamp_color || 'amber';
    this.lampMode = state.lamp_mode || 'audio';

    const nextLocale = normalizeLocale(state.locale);
    if (nextLocale !== this.locale || !prevState) {
      this.applyLanguage(nextLocale);
    }

    this.root.dataset.reducedMotion = state.reduced_motion ? 'true' : 'false';
    this.root.dataset.pureGlow = state.pure_glow ? 'true' : 'false';
    this.root.dataset.lampColor = state.lamp_color || 'amber';
    this.root.dataset.scene = state.visual.scene || 'auto';
    this.root.style.setProperty('--card-glass-alpha', String(clamp(state.visual.glass_opacity, 0, 1)));
    this.applyCardGlassFloor();

    this.pureGlowPill.hidden = !state.pure_glow;
    // Two "back" pills side by side read as the same control twice. With a book open the primary
    // back goes to the reader; the shelf stays reachable from the native sidebar and the palette.
    this.btnBackReader.hidden = !state.can_back_to_reader;
    this.btnBackShelf.hidden = state.can_back_to_reader;
    this.btnToggleSidebar.setAttribute('aria-pressed', String(state.sidebar_hidden));
    this.btnPureGlow.setAttribute('aria-pressed', String(state.pure_glow));
    this.btnPlayPause.setAttribute('aria-pressed', String(state.playing && !state.paused));

    const copy = getCopy(this.locale);
    const isPlaying = state.playing && !state.paused;
    this.btnPlayPause.setAttribute('aria-label', isPlaying ? copy.pause : copy.play);
    this.btnPlayPause.title = isPlaying ? copy.pause : copy.play;
    const sidebarLabel = state.sidebar_hidden ? copy.showSidebar : copy.hideSidebar;
    this.btnToggleSidebar.setAttribute('aria-label', sidebarLabel);
    this.btnToggleSidebar.title = sidebarLabel;
    // The pill carries its label on screen (WCAG 2.5.3: the accessible name contains the visible
    // text), so it can never read as an unlabelled round button.
    const sidebarText = this.btnToggleSidebar.querySelector('.btn-text');
    if (sidebarText && sidebarText.textContent !== sidebarLabel) sidebarText.textContent = sidebarLabel;

    if (typeof state.sleep_remaining_secs === 'number' && state.sleep_remaining_secs > 0) {
      const mins = Math.max(1, Math.ceil(state.sleep_remaining_secs / 60));
      this.sleepLabel.textContent = copy.sleepRemaining(mins);
      this.btnSleepTimer.setAttribute('aria-pressed', 'true');
    } else {
      this.sleepLabel.textContent = copy.sleepOff;
      this.btnSleepTimer.setAttribute('aria-pressed', 'false');
    }

    const activeStation = this.stations.find((s) => s.id === state.station_id);
    const isFav = Boolean(activeStation?.is_favorite);
    this.btnFavorite.setAttribute('aria-pressed', String(isFav));
    this.btnFavorite.setAttribute('aria-label', isFav ? copy.favoriteRemove : copy.favoriteAdd);
    this.btnFavorite.title = isFav ? copy.favoriteRemove : copy.favoriteAdd;

    this.stationFreq.textContent = `${state.frequency_mhz.toFixed(1)} MHz`;
    this.stationName.textContent = state.station_name || copy.noStationSelected;
    // Offline or no segment: the line stays as it is and #lyric-sub says why, instead of a card
    // that silently stops moving (R08 #4). 「不自动换句」 is the same pause, on request.
    const lineAvailable = Boolean(state.current_line) && !state.fallback_offline;
    if (lineAvailable && !this.lyricHold) {
      this.syncLyricLine(state.current_line);
    }
    this.syncLyricReason(state, lineAvailable);
    this.nowPlayingTitle.textContent = state.now_playing_title || '';
    this.sourceHint.textContent = state.source_hint || '';
    this.streamMeta.textContent = state.stream_meta || '';
    this.streamMeta.hidden = !state.stream_meta;

    const statusText = this.resolveStatusBadge(state);
    this.statusBadge.textContent = statusText;
    this.statusBadge.hidden = statusText.length === 0;

    this.dialCommittedMhz = roundMhz(state.frequency_mhz);
    if (!this.dialDragging && !this.dialWheelPending) {
      this.previewMhz = this.dialCommittedMhz;
      this.renderFmDial(this.previewMhz);
    }

    const vol = clamp(state.volume, 0.05, 1.0);
    this.muted = state.muted === true;
    this.applyMuteChrome();
    if (this.muted) {
      this.showMutedVolume();
    } else {
      this.volumeSlider.value = vol.toFixed(2);
      this.volumeReadout.textContent = `${Math.round(vol * 100)}%`;
      this.syncVolumeValueText(vol);
    }
    this.syncSleepHint(state);

    this.syncVisualControls(state.visual, this.lampColor, this.lampMode, Boolean(state.custom_bg_url));
    this.syncParamLabels();
    this.renderVisualSlots();
    this.syncRangeVisuals();
    this.renderStationList();
    void this.syncFont(state.font_url, state.font_family);

    if (!this.entryRitualDone) {
      this.maybeRunFirstEntryRitual(state);
    }

    if (prevStationId && prevStationId !== state.station_id) {
      this.callbacks.onScatter();
      this.announce(
        getCopy(this.locale).announcedStationLocked(state.frequency_mhz.toFixed(1), state.station_name),
      );
    }

    requestAnimationFrame(() => this.reportTextRect());
  }

  public showToast(message: string, isError: boolean): void {
    const toast = document.createElement('div');
    toast.className = 'radio-toast';
    toast.dataset.error = isError ? 'true' : 'false';
    toast.setAttribute('role', isError ? 'alert' : 'status');
    toast.textContent = message;
    this.toastRegion.appendChild(toast);
    window.setTimeout(() => {
      toast.remove();
    }, isError ? 4800 : 3200);
  }

  public isFrozen(): boolean {
    return this.frozen;
  }

  public destroy(): void {
    if (this.topIdleTimer !== undefined) clearTimeout(this.topIdleTimer);
    if (this.visualThrottleTimer !== undefined) clearTimeout(this.visualThrottleTimer);
    if (this.clockTimer !== undefined) clearInterval(this.clockTimer);
    if (this.lyricTimer !== undefined) clearTimeout(this.lyricTimer);
    if (this.dialHintTimer !== undefined) clearTimeout(this.dialHintTimer);
    if (this.dialWheelTimer !== undefined) clearTimeout(this.dialWheelTimer);
    this.lyricTimer = undefined;
    this.dialHintTimer = undefined;
    this.dialWheelTimer = undefined;
    this.backdropLumaObserver?.disconnect();
    this.backdropLumaObserver = null;
    for (const id of this.entryRitualTimers) clearTimeout(id);
    this.entryRitualTimers = [];
    this.glass?.destroy();
    this.glass = null;
  }

  private resolveStatusBadge(state: RadioBridgeState): string {
    const copy = getCopy(this.locale);
    if (this.frozen) return copy.statusFrozen;
    if (state.tuning) return copy.statusTuning;
    if (state.connecting) return copy.statusConnecting;
    if (state.fallback_offline) return copy.statusOffline;
    if (state.host_speaking) return copy.statusHostSpeaking;
    if (state.paused || !state.playing) return copy.statusPaused;
    return '';
  }

  private applyLanguage(rawLocale: string): void {
    this.locale = applyLocale(this.root, rawLocale);
    const copy = getCopy(this.locale);

    this.topBar.setAttribute('aria-label', copy.topBarLabel);
    this.rightToolbar.setAttribute('aria-label', copy.toolbarLabel);
    document.getElementById('lyric-stage')?.setAttribute('aria-label', copy.stageLabel);
    document.getElementById('fm-ribbon')?.setAttribute('aria-label', copy.fmRibbonLabel);
    this.fmDial.setAttribute('aria-label', copy.fmSliderLabel);
    this.volumeSlider.setAttribute('aria-label', copy.volumeLabel);
    this.applyMuteChrome();

    for (const el of Array.from(document.querySelectorAll<HTMLElement>('[data-i18n-text]'))) {
      const key = el.dataset.i18nText as keyof typeof copy | undefined;
      if (!key) continue;
      const val = copy[key];
      if (typeof val === 'string') {
        const span = el.querySelector('.btn-text');
        if (span) {
          span.textContent = val;
        } else {
          el.textContent = val;
        }
      }
    }

    for (const el of Array.from(document.querySelectorAll<HTMLElement>('[data-i18n-aria]'))) {
      const key = el.dataset.i18nAria as keyof typeof copy | undefined;
      if (!key) continue;
      const val = copy[key];
      if (typeof val === 'string') {
        el.setAttribute('aria-label', val);
      }
    }

    for (const el of Array.from(document.querySelectorAll<HTMLElement>('[data-i18n-title]'))) {
      const key = el.dataset.i18nTitle as keyof typeof copy | undefined;
      if (!key) continue;
      const val = copy[key];
      if (typeof val === 'string') {
        el.setAttribute('title', val);
      }
    }

    // A control that doubles as its own shortcut hint names the shortcut in its title and in its
    // accessible name (the visible keycap text has to be part of the name, WCAG 2.5.3). Both were
    // just rewritten from the copy above, so the suffix can never accumulate.
    for (const el of Array.from(document.querySelectorAll<HTMLElement>('[data-shortcut]'))) {
      const shortcut = el.dataset.shortcut;
      if (!shortcut) continue;
      const title = el.getAttribute('title');
      if (title) el.setAttribute('title', `${title}（${shortcut}）`);
      const aria = el.getAttribute('aria-label');
      if (aria) el.setAttribute('aria-label', `${aria}（${shortcut}）`);
    }

    this.slotNameInput.placeholder = copy.visualSlotNamePlaceholder;
    const localCopy = RADIO_LOCAL_COPY[this.locale] ?? RADIO_LOCAL_COPY['zh-CN'];
    const holdText = this.btnLyricHold.querySelector('.switch-text');
    if (holdText) holdText.textContent = localCopy.lyricHold;
    this.updateFreezeButtonLabel();
    this.syncParamLabels();
    this.renderVisualSlots();
    if (this.state) {
      this.syncSleepHint(this.state);
      this.syncLyricReason(this.state, Boolean(this.state.current_line) && !this.state.fallback_offline);
    }
  }

  private resolvedScene(): string {
    return resolveRadioScene(this.visual.scene || 'auto', this.state?.station_id ?? 'lofi-rain');
  }

  // Scene-aware vocabulary: rain -> 雨势 / 雾气 / 折射率, point cloud -> 星点亮度 / 光晕 / 色散
  private syncParamLabels(): void {
    const copy = getCopy(this.locale);
    const scene = this.resolvedScene();
    const variant = scene === 'rain_glass' ? 'rain' : (POINT_CLOUD_SCENES as readonly string[]).includes(scene) ? 'cloud' : 'base';
    for (const el of Array.from(document.querySelectorAll<HTMLElement>('[data-i18n-rain]'))) {
      const key = (
        variant === 'rain'
          ? el.dataset.i18nRain
          : variant === 'cloud'
            ? el.dataset.i18nCloud
            : el.dataset.i18nText
      ) as keyof typeof copy | undefined;
      if (!key) continue;
      const val = copy[key];
      if (typeof val === 'string') {
        el.textContent = val;
      }
    }
  }

  private updateFreezeButtonLabel(): void {
    const copy = getCopy(this.locale);
    const text = this.frozen ? copy.unfreezeFrame : copy.freezeFrame;
    const span = this.btnFreeze.querySelector('.btn-text');
    if (span) span.textContent = text;
    this.btnFreeze.title = text;
    this.btnFreeze.setAttribute('aria-pressed', String(this.frozen));
  }

  private async syncFont(fontUrl: string | undefined, fontFamily: string): Promise<void> {
    const gen = ++this.fontLoadGen;
    if (fontUrl && fontUrl !== this.loadedFontUrl) {
      try {
        const family = 'GlowRadioEditorial';
        const face = new FontFace(family, `url("${fontUrl}")`);
        await face.load();
        if (gen !== this.fontLoadGen) return;
        (document.fonts as unknown as { add: (f: FontFace) => void }).add(face);
        this.loadedFontUrl = fontUrl;
        this.loadedFontFamily = family;
      } catch {
        if (gen !== this.fontLoadGen) return;
        this.loadedFontFamily = null;
      }
    } else if (!fontUrl) {
      this.loadedFontUrl = null;
      this.loadedFontFamily = null;
    }
    if (gen !== this.fontLoadGen) return;
    const safeStack = sanitizeFontStack(fontFamily, this.loadedFontFamily ?? undefined);
    this.root.style.setProperty('--font-editorial', safeStack);
  }

  private syncVisualControls(
    visual: RadioVisualParams,
    lampColor: string,
    lampMode: string,
    hasCustomBg: boolean,
  ): void {
    for (const btn of this.sceneButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.scene === visual.scene));
    }
    for (const btn of this.moodButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.mood === visual.mood_preset));
    }
    for (const btn of this.lampColorButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.lampColor === lampColor));
    }
    for (const btn of this.lampModeButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.lampMode === lampMode));
    }
    for (const btn of this.backdropButtons) {
      btn.setAttribute('aria-pressed', String(btn.dataset.backdropMode === visual.backdrop_mode));
    }
    this.btnClearBackdrop.hidden = !hasCustomBg;

    for (const slider of this.paramSliders) {
      const key = slider.dataset.param as keyof RadioVisualParams | undefined;
      if (!key) continue;
      const val = Number(visual[key]);
      if (Number.isFinite(val)) {
        slider.value = val.toFixed(2);
        const out = document.querySelector<HTMLOutputElement>(`output[for="${slider.id}"]`);
        if (out) out.textContent = `${Math.round(val * 100)}%`;
      }
    }
  }

  private syncRangeVisuals(): void {
    for (const input of Array.from(document.querySelectorAll<HTMLInputElement>('input[type="range"]'))) {
      const min = Number(input.min || 0);
      const max = Number(input.max || 1);
      const val = Number(input.value || 0);
      const pct = max > min ? clamp(((val - min) / (max - min)) * 100, 0, 100) : 0;
      input.style.setProperty('--slider-progress', `${pct.toFixed(1)}%`);
    }
  }

  /**
   * Lyric updates stay immediate for the eye but are coalesced for assistive technology: a burst
   * of state syncs writes the DOM once, so the polite live region speaks one line instead of
   * interrupting itself with every intermediate value.
   */
  private syncLyricLine(text: string): void {
    if (text === this.lastLyricText) return;
    this.lastLyricText = text;
    if (this.frozen) {
      // 静帧暖光 is a WCAG 2.2.2 pause: the line still changes, but instantly — no debounce window
      // and no card transition (see html[data-frozen] in radio.css).
      this.pendingLyricText = null;
      if (this.lyricTimer !== undefined) {
        clearTimeout(this.lyricTimer);
        this.lyricTimer = undefined;
      }
      this.lyricLine.textContent = text;
      return;
    }
    this.pendingLyricText = text;
    if (this.lyricTimer !== undefined) return;
    this.lyricTimer = window.setTimeout(() => {
      this.lyricTimer = undefined;
      const next = this.pendingLyricText;
      this.pendingLyricText = null;
      if (next !== null) this.lyricLine.textContent = next;
    }, LYRIC_DEBOUNCE_MS);
  }

  /**
   * 「不自动换句」 (fx panel): a WCAG 2.2.2 pause for the line. While it is on the card keeps the
   * sentence it has, and `#lyric-line` leaves the polite live region so nothing is announced.
   */
  private applyLyricHoldState(): void {
    this.btnLyricHold.setAttribute('aria-checked', String(this.lyricHold));
    this.lyricLine.setAttribute('aria-live', this.lyricHold ? 'off' : 'polite');
    if (this.lyricHold && this.lyricTimer !== undefined) {
      // The card keeps the sentence it has: a debounced update that is still in flight must not
      // land after the switch. `lastLyricText` follows the DOM again so releasing the hold can
      // still apply the line the host has moved on to.
      clearTimeout(this.lyricTimer);
      this.lyricTimer = undefined;
      this.pendingLyricText = null;
      this.lastLyricText = this.lyricLine.textContent ?? '';
    }
  }

  /** Reason line under the lyric: why the card is not updating (never a blank card). */
  private syncLyricReason(state: RadioBridgeState, lineAvailable: boolean): void {
    const copy = RADIO_LOCAL_COPY[this.locale] ?? RADIO_LOCAL_COPY['zh-CN'];
    let reason = '';
    if (state.fallback_offline) reason = copy.lyricReasonOffline;
    else if (!lineAvailable) reason = copy.lyricReasonEmpty;
    else if (this.lyricHold) reason = copy.lyricHoldOn;
    if (reason === this.lastLyricReason) return;
    this.lastLyricReason = reason;
    this.lyricReason.textContent = reason;
    this.lyricReason.hidden = reason.length === 0;
  }

  /**
   * Sleep-timer ending hint: a status line on the stage during the final minute. It never opens a
   * dialog, never takes focus and never covers the lyric card. The node stays in the accessibility
   * tree with empty text while idle, so only a real change is announced.
   */
  private syncSleepHint(state: RadioBridgeState): void {
    const remaining = typeof state.sleep_remaining_secs === 'number' ? state.sleep_remaining_secs : 0;
    const show = remaining > 0 && remaining <= SLEEP_HINT_WINDOW_SECS;
    const text = show ? getCopy(this.locale).sleepEndingHint : '';
    if (text !== this.sleepHintText) {
      this.sleepHintText = text;
      this.sleepHint.textContent = text;
    }
    if (show !== this.sleepHintShown) {
      this.sleepHintShown = show;
      this.sleepHint.dataset.visible = show ? 'true' : 'false';
      this.sleepHintExtend.hidden = !show;
    }
    if (show) this.positionSleepHintExtend();
  }

  /** Keep the extend button just under the hint, whatever height the hint wraps to. */
  private positionSleepHintExtend(): void {
    const rect = this.sleepHint.getBoundingClientRect();
    if (rect.height <= 0) return;
    this.sleepHintExtend.style.insetBlockStart = `${Math.round(rect.bottom + 8)}px`;
  }

  /** The volume readout is a percentage, so the slider must speak a percentage too. */
  private syncVolumeValueText(vol: number): void {
    this.volumeSlider.setAttribute('aria-valuetext', `${Math.round(vol * 100)}%`);
  }

  /** Pure glow hides the chrome with opacity alone; inert keeps it out of the focus order and the AX tree. */
  private syncPureGlowChrome(): void {
    const inert = this.localPureGlow;
    this.topBar.toggleAttribute('inert', inert);
    this.rightToolbar.toggleAttribute('inert', inert);
    this.fmRibbon.toggleAttribute('inert', inert);
  }

  private emitAction(action: RadioUiAction): void {
    this.callbacks.onEmit({ kind: 'action', action });
  }

  private bindSleepHintExtend(): void {
    this.sleepHintExtend.addEventListener('click', () => {
      // Adds time on top of whatever is left; the host never switches the timer off this way.
      this.callbacks.onEmit({
        kind: 'action',
        action: { extend_sleep_timer: { minutes: SLEEP_EXTEND_MINUTES } },
      });
    });
  }

  private bindActions(): void {
    this.btnBackShelf.addEventListener('click', () => this.emitAction('back_to_shelf'));
    this.btnBackReader.addEventListener('click', () => this.emitAction('back_to_reader'));
    this.btnToggleSidebar.addEventListener('click', () => this.emitAction('toggle_sidebar'));
    this.btnSleepTimer.addEventListener('click', () => this.emitAction('cycle_sleep_timer'));

    this.btnFreeze.addEventListener('click', () => {
      this.frozen = !this.frozen;
      this.updateFreezeButtonLabel();
      this.applyFrozenState();
      this.callbacks.onLocalFreezeChange(this.frozen);
      if (this.state) {
        const badge = this.resolveStatusBadge(this.state);
        this.statusBadge.textContent = badge;
        this.statusBadge.hidden = badge.length === 0;
      }
      const copy = getCopy(this.locale);
      this.announce(this.frozen ? copy.announcedFrozen : copy.announcedUnfrozen);
    });

    const handlePureGlowToggle = () => {
      this.localPureGlow = !this.localPureGlow;
      this.root.dataset.pureGlow = this.localPureGlow ? 'true' : 'false';
      this.pureGlowPill.hidden = !this.localPureGlow;
      this.btnPureGlow.setAttribute('aria-pressed', String(this.localPureGlow));
      this.syncPureGlowChrome();
      this.reportTextRect();
      this.emitAction('toggle_pure_glow');
      const copy = getCopy(this.locale);
      this.announce(this.localPureGlow ? copy.announcedPureGlowOn : copy.announcedPureGlowOff);
    };

    this.btnPureGlow.addEventListener('click', handlePureGlowToggle);
    this.btnExitPureGlow.addEventListener('click', handlePureGlowToggle);

    this.btnFavorite.addEventListener('click', () => {
      const stationId = this.state?.station_id;
      if (stationId) {
        this.callbacks.onEmit({ kind: 'toggle_favorite', station_id: stationId });
      }
    });

    this.btnPlayPause.addEventListener('click', () => this.emitAction('toggle_play'));
    this.btnPrevStation.addEventListener('click', () => this.emitAction('prev_station'));
    this.btnNextStation.addEventListener('click', () => this.emitAction('next_station'));
    this.btnNextSegment.addEventListener('click', () => this.emitAction('next_segment'));
    this.btnSaveJournal.addEventListener('click', () => this.emitAction('save_line_to_journal'));
    this.btnExploreDrawer.addEventListener('click', () => this.emitAction('open_explore_drawer'));
    this.btnOpenExploreFromList.addEventListener('click', () => {
      this.closePopover(this.stationPopover);
      this.emitAction('open_explore_drawer');
    });
    this.btnPalette.addEventListener('click', () => this.emitAction('open_palette'));

    this.btnPickBackdrop.addEventListener('click', () => this.emitAction('pick_custom_backdrop'));
    this.btnClearBackdrop.addEventListener('click', () => this.emitAction('clear_custom_backdrop'));

    for (const btn of this.sceneButtons) {
      btn.addEventListener('click', () => {
        const scene = btn.dataset.scene;
        if (!scene) return;
        this.visual = { ...this.visual, scene };
        this.root.dataset.scene = scene;
        this.syncParamLabels();
        this.applyVisualUpdate(true);
      });
    }

    for (const btn of this.moodButtons) {
      btn.addEventListener('click', () => {
        const mood = btn.dataset.mood as 'calm' | 'balanced' | 'expressive' | undefined;
        if (!mood || !(mood in MOOD_CURVES)) return;
        const curve = MOOD_CURVES[mood];
        this.visual = {
          ...this.visual,
          mood_preset: mood,
          reactivity: curve.reactivity,
          camera_motion: curve.camera_motion,
        };
        this.applyVisualUpdate(true);
      });
    }

    for (const btn of this.lampColorButtons) {
      btn.addEventListener('click', () => {
        const color = btn.dataset.lampColor;
        if (!color) return;
        this.lampColor = color;
        this.root.dataset.lampColor = color;
        this.applyCardGlassFloor();
        for (const other of this.lampColorButtons) {
          other.setAttribute('aria-pressed', String(other === btn));
        }
        this.callbacks.onLocalLampChange(color, undefined);
        this.callbacks.onEmit({ kind: 'set_lamp', color });
      });
    }

    for (const btn of this.lampModeButtons) {
      btn.addEventListener('click', () => {
        const mode = btn.dataset.lampMode;
        if (!mode) return;
        this.lampMode = mode;
        for (const other of this.lampModeButtons) {
          other.setAttribute('aria-pressed', String(other === btn));
        }
        this.callbacks.onLocalLampChange(undefined, mode);
        this.callbacks.onEmit({ kind: 'set_lamp', mode });
      });
    }

    for (const btn of this.backdropButtons) {
      btn.addEventListener('click', () => {
        const mode = btn.dataset.backdropMode;
        if (!mode) return;
        this.visual = { ...this.visual, backdrop_mode: mode };
        this.applyVisualUpdate(true);
      });
    }

    for (const btn of this.glassButtons) {
      btn.addEventListener('click', () => {
        const mode = btn.dataset.glass as GlassMode | undefined;
        // Low-spec doctrine: the dispersion glass is unavailable while the governor is
        // holding the stage in soft mode (button disabled + tooltip explains why)
        if (!mode || (mode === 'dispersion' && (!this.glass?.supported || this.autoSoftGlass))) return;
        this.glassMode = mode;
        // autoSoftGlass belongs to the low-spec doctrine (software GL / render pressure) and
        // clears only when the governor reports a healthy stage again
        this.saveFxPrefs();
        this.applyGlassMode();
      });
    }

    for (const btn of this.densityButtons) {
      btn.addEventListener('click', () => {
        const mode = btn.dataset.density as DensityMode | undefined;
        if (!mode || !(mode in DENSITY_SCALE)) return;
        this.densityMode = mode;
        this.saveFxPrefs();
        this.applyDensityMode();
      });
    }

    for (const btn of this.slotApplyButtons) {
      btn.addEventListener('click', () => {
        const idx = Number(btn.dataset.slotApply);
        const slot = Number.isInteger(idx) ? this.visualSlots[idx] : undefined;
        if (!slot) return;
        this.lampColor = slot.lamp_color;
        this.lampMode = slot.lamp_mode;
        this.visual = { ...slot.params };
        this.root.dataset.lampColor = this.lampColor;
        this.root.dataset.scene = this.visual.scene || 'auto';
        this.root.style.setProperty('--card-glass-alpha', String(clamp(this.visual.glass_opacity, 0, 1)));
        this.applyCardGlassFloor();
        this.syncVisualControls(this.visual, this.lampColor, this.lampMode, Boolean(this.state?.custom_bg_url));
        this.syncParamLabels();
        this.syncRangeVisuals();
        this.renderVisualSlots();
        this.callbacks.onLocalLampChange(this.lampColor, this.lampMode);
        this.callbacks.onLocalVisualChange({ ...this.visual });
        this.callbacks.onEmit({ kind: 'apply_visual_slot', index: idx });
        this.announce(getCopy(this.locale).visualSlotApply(slot.name));
      });
    }

    for (const btn of this.slotSaveButtons) {
      btn.addEventListener('click', () => {
        const rawIdx = Number(btn.dataset.slotSave);
        if (!Number.isInteger(rawIdx) || rawIdx < 0 || rawIdx > 2) return;
        const targetIdx = Math.min(rawIdx, this.visualSlots.length);
        const copy = getCopy(this.locale);
        const rawName = this.slotNameInput.value.replace(/[\u0000-\u001f\u007f]/g, '').trim();
        const fallbackName = copy.visualSlotDefaultName(targetIdx, this.sceneLabelFor(this.visual.scene));
        const name = Array.from(rawName || fallbackName)
          .slice(0, 40)
          .join('');
        this.slotNameInput.value = '';
        const nextSlot: RadioVisualSlot = {
          name,
          lamp_color: this.lampColor,
          lamp_mode: this.lampMode,
          params: { ...this.visual },
        };
        const updated = [...this.visualSlots];
        if (targetIdx < updated.length) {
          updated[targetIdx] = nextSlot;
        } else {
          updated.push(nextSlot);
        }
        this.visualSlots = updated.slice(0, 3);
        this.renderVisualSlots();
        this.callbacks.onEmit({ kind: 'save_visual_slot', index: targetIdx, name });
        this.announce(copy.visualSlotSavedNotice(name));
      });
    }

    this.btnDismissEntryHint.addEventListener('click', () => this.dismissEntryHint());

    this.btnMute.addEventListener('click', () => this.toggleMuted());

    this.btnLyricHold.addEventListener('click', () => {
      this.lyricHold = !this.lyricHold;
      this.saveFxPrefs();
      this.applyLyricHoldState();
      if (!this.state) return;
      const lineAvailable = Boolean(this.state.current_line) && !this.state.fallback_offline;
      // Releasing the hold shows the line the host has moved on to in the meantime.
      if (!this.lyricHold && lineAvailable) this.syncLyricLine(this.state.current_line);
      this.syncLyricReason(this.state, lineAvailable);
    });
  }

  private sceneLabelFor(scene: string): string {
    const copy = getCopy(this.locale);
    switch (scene) {
      case 'rain_glass':
        return copy.sceneRainGlass;
      case 'dust_particles':
        return copy.sceneDustParticles;
      case 'cover_mosaic':
        return copy.sceneCoverMosaic;
      case 'star_river':
        return copy.sceneStarRiver;
      case 'eclipse_halo':
        return copy.sceneEclipseHalo;
      case 'neon_drizzle':
        return copy.sceneNeonDrizzle;
      case 'prism_flock':
        return copy.scenePrismFlock;
      case 'abyssal_bloom':
        return copy.sceneAbyssalBloom;
      case 'sonic_topography':
        return copy.sceneSonicTopography;
      case 'vinyl_orbit':
        return copy.sceneVinylOrbit;
      case 'tunnel_drum':
        return copy.sceneTunnelDrum;
      case 'planet':
        return copy.scenePlanet;
      case 'pure_glass':
        return copy.scenePureGlass;
      case 'hearth_ember':
        return copy.sceneHearthEmber;
      case 'moonlit_caustics':
        return copy.sceneMoonlitCaustics;
      case 'aurora_veil':
        return copy.sceneAuroraVeil;
      case 'firefly_glade':
        return copy.sceneFireflyGlade;
      case 'mist_shafts':
        return copy.sceneMistShafts;
      case 'snowfall_hush':
        return copy.sceneSnowfallHush;
      case 'ink_wash_hills':
        return copy.sceneInkWashHills;
      case 'tide_lull':
        return copy.sceneTideLull;
      case 'jellyfish_drift':
        return copy.sceneJellyfishDrift;
      case 'sakura_drift':
        return copy.sceneSakuraDrift;
      case 'leaf_shadows':
        return copy.sceneLeafShadows;
      case 'tea_steam':
        return copy.sceneTeaSteam;
      case 'candle_screen':
        return copy.sceneCandleScreen;
      default:
        return copy.sceneAuto;
    }
  }

  private lampLabelFor(color: string): string {
    const copy = getCopy(this.locale);
    switch (color) {
      case 'ember':
        return copy.lampEmber;
      case 'starry':
        return copy.lampStarry;
      case 'rose':
        return copy.lampRose;
      default:
        return copy.lampAmber;
    }
  }

  private matchesVisualSlot(slot: RadioVisualSlot): boolean {
    const eps = 0.015;
    return (
      slot.lamp_color === this.lampColor &&
      slot.lamp_mode === this.lampMode &&
      slot.params.scene === this.visual.scene &&
      slot.params.backdrop_mode === this.visual.backdrop_mode &&
      Math.abs(slot.params.intensity - this.visual.intensity) < eps &&
      Math.abs(slot.params.mist - this.visual.mist) < eps &&
      Math.abs(slot.params.refraction - this.visual.refraction) < eps &&
      Math.abs(slot.params.reactivity - this.visual.reactivity) < eps &&
      Math.abs(slot.params.camera_motion - this.visual.camera_motion) < eps &&
      Math.abs(slot.params.glass_opacity - this.visual.glass_opacity) < eps
    );
  }

  private renderVisualSlots(): void {
    const copy = getCopy(this.locale);
    for (let i = 0; i < 3; i++) {
      const applyBtn = this.slotApplyButtons[i];
      const saveBtn = this.slotSaveButtons[i];
      const slot = this.visualSlots[i];
      if (applyBtn) {
        const titleEl = applyBtn.querySelector('.slot-title');
        const subEl = applyBtn.querySelector('.slot-sub');
        if (slot) {
          applyBtn.disabled = false;
          if (titleEl) titleEl.textContent = slot.name;
          if (subEl) subEl.textContent = `${this.sceneLabelFor(slot.params.scene)}, ${this.lampLabelFor(slot.lamp_color)}`;
          applyBtn.setAttribute('aria-pressed', String(this.matchesVisualSlot(slot)));
          const applyLabel = copy.visualSlotApply(slot.name);
          applyBtn.setAttribute('aria-label', applyLabel);
          applyBtn.title = applyLabel;
        } else {
          applyBtn.disabled = true;
          if (titleEl) titleEl.textContent = copy.visualSlotEmpty;
          if (subEl) subEl.textContent = '';
          applyBtn.setAttribute('aria-pressed', 'false');
          applyBtn.removeAttribute('aria-label');
          applyBtn.removeAttribute('title');
        }
      }
      if (saveBtn) {
        const targetIdx = Math.min(i, this.visualSlots.length);
        const saveLabel = copy.visualSlotSave(targetIdx);
        saveBtn.setAttribute('aria-label', saveLabel);
        saveBtn.title = saveLabel;
      }
    }
  }

  private initStaggerFallback(): void {
    if (window.CSS?.supports?.('animation-delay: calc(sibling-index() * 0.1s)')) {
      return;
    }
    const buttons = Array.from(this.rightToolbar.querySelectorAll<HTMLButtonElement>('.tool-btn'));
    buttons.forEach((btn, idx) => {
      btn.style.setProperty('--sibling-index', String(idx));
    });
  }

  private maybeRunFirstEntryRitual(state: RadioBridgeState): void {
    this.entryRitualDone = true;
    const osReduced =
      typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (state.reduced_motion || osReduced) {
      return;
    }
    try {
      if (window.sessionStorage.getItem('glowRadioEntryDone') === '1') {
        return;
      }
      window.sessionStorage.setItem('glowRadioEntryDone', '1');
    } catch {
      // sessionStorage may be restricted under custom protocol origins; in-memory guard still applies
    }

    // 1. 1.2s ease-out FM needle sweep from 88.0 MHz to active station frequency
    const targetMhz = roundMhz(state.frequency_mhz);
    this.fmNeedle.classList.remove('fm-needle-sweep');
    this.fmNeedle.style.setProperty('--needle-ratio', '0');
    void this.fmNeedle.offsetWidth;
    this.fmNeedle.classList.add('fm-needle-sweep');
    requestAnimationFrame(() => {
      this.renderFmDial(targetMhz);
    });
    this.entryRitualTimers.push(
      window.setTimeout(() => {
        this.fmNeedle.classList.remove('fm-needle-sweep');
      }, 1260),
    );

    // 2. 600ms staggered toolbar fade-in
    this.root.dataset.entryRitual = 'true';
    this.entryRitualTimers.push(
      window.setTimeout(() => {
        delete this.root.dataset.entryRitual;
      }, 680),
    );

    // 3. 5s auto-dismiss bilingual hint (long enough to read, short enough to stay out of the way)
    this.entryRitualHint.hidden = false;
    requestAnimationFrame(() => {
      this.entryRitualHint.dataset.visible = 'true';
      this.entryRitualTimers.push(
        window.setTimeout(() => {
          this.dismissEntryHint();
        }, 5000),
      );
    });
  }

  private dismissEntryHint(): void {
    if (this.entryRitualHint.hidden) return;
    this.entryRitualHint.dataset.visible = 'false';
    this.entryRitualTimers.push(
      window.setTimeout(() => {
        this.entryRitualHint.hidden = true;
      }, 200),
    );
  }

  private applyVisualUpdate(immediate: boolean): void {
    this.syncVisualControls(
      this.visual,
      this.lampColor,
      this.lampMode,
      Boolean(this.state?.custom_bg_url),
    );
    this.renderVisualSlots();
    this.syncRangeVisuals();
    this.root.style.setProperty('--card-glass-alpha', String(clamp(this.visual.glass_opacity, 0, 1)));
    this.applyCardGlassFloor();
    this.callbacks.onLocalVisualChange({ ...this.visual });

    if (immediate) {
      if (this.visualThrottleTimer !== undefined) {
        clearTimeout(this.visualThrottleTimer);
        this.visualThrottleTimer = undefined;
      }
      this.pendingVisualEmit = false;
      this.callbacks.onEmit({ kind: 'update_visual', params: { ...this.visual } });
      return;
    }

    this.pendingVisualEmit = true;
    if (this.visualThrottleTimer === undefined) {
      this.visualThrottleTimer = window.setTimeout(() => {
        this.visualThrottleTimer = undefined;
        if (this.pendingVisualEmit) {
          this.pendingVisualEmit = false;
          this.callbacks.onEmit({ kind: 'update_visual', params: { ...this.visual } });
        }
      }, 60);
    }
  }

  private bindSliders(): void {
    for (const slider of this.paramSliders) {
      const key = slider.dataset.param as keyof RadioVisualParams | undefined;
      if (!key) continue;
      slider.addEventListener('input', () => {
        const val = clamp(Number(slider.value), 0, 1);
        const next: RadioVisualParams = { ...this.visual, [key]: val } as RadioVisualParams;
        if (key === 'reactivity' || key === 'camera_motion') {
          next.mood_preset = 'custom';
        }
        this.visual = next;
        this.applyVisualUpdate(false);
      });
      slider.addEventListener('change', () => {
        const val = clamp(Number(slider.value), 0, 1);
        const next: RadioVisualParams = { ...this.visual, [key]: val } as RadioVisualParams;
        if (key === 'reactivity' || key === 'camera_motion') {
          next.mood_preset = 'custom';
        }
        this.visual = next;
        this.applyVisualUpdate(true);
      });
    }

    this.volumeSlider.addEventListener('input', () => {
      const vol = clamp(Number(this.volumeSlider.value), 0.05, 1.0);
      this.volumeReadout.textContent = `${Math.round(vol * 100)}%`;
      this.syncVolumeValueText(vol);
      this.syncRangeVisuals();
    });
    this.volumeSlider.addEventListener('change', () => {
      const vol = clamp(Number(this.volumeSlider.value), 0.05, 1.0);
      // Adjusting the volume cancels the mute and adopts the new level (host side does the same).
      if (this.muted) {
        this.muted = false;
        this.applyMuteChrome();
      }
      this.callbacks.onEmit({ kind: 'set_volume', volume: vol });
    });
  }

  private bindToolbarFocusgroupFallback(): void {
    if ('focusGroup' in HTMLElement.prototype) return;

    const getItems = () =>
      Array.from(this.rightToolbar.querySelectorAll<HTMLButtonElement>('button')).filter(
        (btn) => !btn.hidden && !btn.disabled,
      );

    const items = getItems();
    items.forEach((btn, idx) => {
      btn.tabIndex = idx === 0 ? 0 : -1;
    });

    this.rightToolbar.addEventListener('focusin', (event) => {
      const target = event.target;
      if (!(target instanceof HTMLButtonElement)) return;
      const liveItems = getItems();
      if (!liveItems.includes(target)) return;
      for (const item of liveItems) {
        item.tabIndex = item === target ? 0 : -1;
      }
    });

    this.rightToolbar.addEventListener('keydown', (event) => {
      const liveItems = getItems();
      if (liveItems.length === 0) return;
      const current = document.activeElement instanceof HTMLButtonElement ? document.activeElement : liveItems[0];
      const index = liveItems.indexOf(current);
      if (index < 0) return;

      let nextIndex: number | null = null;
      if (event.key === 'ArrowDown') {
        nextIndex = (index + 1) % liveItems.length;
      } else if (event.key === 'ArrowUp') {
        nextIndex = (index - 1 + liveItems.length) % liveItems.length;
      } else if (event.key === 'Home') {
        nextIndex = 0;
      } else if (event.key === 'End') {
        nextIndex = liveItems.length - 1;
      }

      if (nextIndex !== null) {
        event.preventDefault();
        const target = liveItems[nextIndex];
        for (const item of liveItems) {
          item.tabIndex = item === target ? 0 : -1;
        }
        target.focus();
      }
    });
  }

  private supportsTopLayerExit(): boolean {
    return Boolean(
      window.CSS?.supports?.('overlay', 'auto') &&
        window.CSS?.supports?.('transition-behavior', 'allow-discrete'),
    );
  }

  private async closePopover(pop: HTMLElement): Promise<void> {
    if (!pop.matches(':popover-open')) return;
    if (!this.supportsTopLayerExit()) {
      pop.setAttribute('data-closing', '');
      const animations = pop.getAnimations({ subtree: true });
      if (animations.length > 0) {
        await Promise.race([
          Promise.allSettled(animations.map((a) => a.finished)),
          new Promise<void>((resolve) => window.setTimeout(resolve, 400)),
        ]);
      }
      pop.removeAttribute('data-closing');
    }
    try {
      if (pop.matches(':popover-open')) {
        (pop as HTMLElement & { hidePopover: () => void }).hidePopover();
      }
    } catch {
      // ignore if already closed
    }
  }

  private bindPopovers(): void {
    this.btnCloseFx.addEventListener('click', () => {
      void this.closePopover(this.fxPopover);
    });
    this.btnCloseStations.addEventListener('click', () => {
      void this.closePopover(this.stationPopover);
    });

    const wireToggle = (pop: HTMLElement, trigger: HTMLButtonElement, labelKey: 'fxConsole' | 'stationSwitcher') => {
      pop.addEventListener('toggle', (ev) => {
        const isOpen = (ev as ToggleEvent).newState === 'open';
        trigger.setAttribute('aria-expanded', String(isOpen));
        const copy = getCopy(this.locale);
        const name = copy[labelKey];
        this.announce(isOpen ? copy.announcedPanelOpened(name) : copy.announcedPanelClosed(name));
      });
    };

    wireToggle(this.fxPopover, this.btnFxConsole, 'fxConsole');
    wireToggle(this.stationPopover, this.btnStationList, 'stationSwitcher');
  }

  private renderStationList(): void {
    this.stationList.replaceChildren();
    const copy = getCopy(this.locale);
    if (this.stations.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'station-empty';
      empty.textContent = copy.stationsEmpty;
      this.stationList.appendChild(empty);
      return;
    }

    const activeId = this.state?.station_id;
    for (const station of this.stations) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'station-item';
      btn.setAttribute('role', 'option');
      btn.setAttribute('aria-selected', String(station.id === activeId));

      const main = document.createElement('span');
      main.className = 'station-item-main';

      const title = document.createElement('span');
      title.className = 'station-item-title';
      title.textContent = station.name;

      const sub = document.createElement('span');
      sub.className = 'station-item-sub';
      sub.textContent = station.subtitle || station.mood_line;

      main.append(title, sub);

      const freq = document.createElement('span');
      freq.className = 'station-item-freq';
      freq.textContent = `${station.frequency_mhz.toFixed(1)} MHz`;

      btn.append(main, freq);
      btn.addEventListener('click', () => {
        this.callbacks.onEmit({ kind: 'tune_station', station_id: station.id });
        void this.closePopover(this.stationPopover);
      });
      this.stationList.appendChild(btn);
    }
  }

  private renderFmDial(mhz: number): void {
    const ratio = clamp((mhz - FM_MIN) / (FM_MAX - FM_MIN), 0, 1);
    this.fmNeedle.style.setProperty('--needle-ratio', ratio.toFixed(4));
    const text = `${mhz.toFixed(1)} MHz`;
    this.fmReadout.textContent = text;
    this.fmDial.setAttribute('aria-valuenow', mhz.toFixed(1));
    // Screen readers get the station name too, otherwise the dial only speaks a number.
    const near = this.nearestStation(mhz);
    this.fmDial.setAttribute(
      'aria-valuetext',
      near ? getCopy(this.locale).dialValueWithStation(mhz.toFixed(1), near.name) : text,
    );
  }

  /** Closest station within the 0.6 MHz snap radius, or undefined when the dial is between stations. */
  private nearestStation(mhz: number): RadioStationSummary | undefined {
    let best: RadioStationSummary | undefined;
    let bestDistance = Number.POSITIVE_INFINITY;
    for (const station of this.stations) {
      const distance = Math.abs(station.frequency_mhz - mhz);
      if (distance < bestDistance) {
        bestDistance = distance;
        best = station;
      }
    }
    return bestDistance <= 0.6 ? best : undefined;
  }

  /** Next station above (dir = 1) or below (dir = -1) the current dial position. */
  private stepStation(dir: 1 | -1): number | null {
    if (this.stations.length === 0) return null;
    const freqs = [...new Set(this.stations.map((s) => s.frequency_mhz))].sort((a, b) => a - b);
    if (dir > 0) {
      const next = freqs.find((f) => f > this.previewMhz + 0.05);
      return next ?? freqs[freqs.length - 1];
    }
    const prev = [...freqs].reverse().find((f) => f < this.previewMhz - 0.05);
    return prev ?? freqs[0];
  }

  /**
   * Relative drag (R08 #1): pressing the ruler never jumps the needle to the pointer. The dial
   * moves by the distance the pointer travels at the ruler's own scale (band width / track width).
   */
  private mhzFromDragDelta(clientX: number): number {
    const rect = this.fmDial.getBoundingClientRect();
    if (rect.width <= 1) return this.previewMhz;
    const delta = ((clientX - this.dialDragStartX) / rect.width) * (FM_MAX - FM_MIN);
    return roundMhz(this.dialDragStartMhz + delta);
  }

  /** Commit the previewed frequency once, and only when it differs from what the host already has. */
  private commitDialPreview(): void {
    if (this.previewMhz === this.dialCommittedMhz) return;
    this.dialCommittedMhz = this.previewMhz;
    this.callbacks.onEmit({ kind: 'tune_mhz', mhz: this.previewMhz });
  }

  private bindFmDial(): void {
    this.fmDial.addEventListener('pointerdown', (event) => {
      if (event.button !== 0) return;
      this.dismissDialHint();
      this.activeDialPointerId = event.pointerId;
      this.dialDragging = true;
      this.fmDial.setPointerCapture(event.pointerId);
      this.dialDragStartX = event.clientX;
      this.dialDragStartMhz = this.previewMhz;
    });

    this.fmDial.addEventListener('pointermove', (event) => {
      if (!this.dialDragging || event.pointerId !== this.activeDialPointerId) return;
      this.previewMhz = this.mhzFromDragDelta(event.clientX);
      this.renderFmDial(this.previewMhz);
    });

    const finishPointer = (event: PointerEvent, commit: boolean) => {
      if (!this.dialDragging || event.pointerId !== this.activeDialPointerId) return;
      this.dialDragging = false;
      this.activeDialPointerId = null;
      if (this.fmDial.hasPointerCapture(event.pointerId)) {
        this.fmDial.releasePointerCapture(event.pointerId);
      }
      if (commit) {
        this.previewMhz = this.mhzFromDragDelta(event.clientX);
        this.renderFmDial(this.previewMhz);
        this.commitDialPreview();
      }
    };

    this.fmDial.addEventListener('pointerup', (event) => finishPointer(event, true));
    this.fmDial.addEventListener('pointercancel', (event) => finishPointer(event, false));

    this.fmDial.addEventListener('keydown', (event) => {
      let delta = 0;
      let target: number | null = null;
      switch (event.key) {
        case 'ArrowLeft':
        case 'ArrowDown':
          delta = -0.1;
          break;
        case 'ArrowRight':
        case 'ArrowUp':
          delta = 0.1;
          break;
        case 'PageDown': {
          const station = this.stepStation(-1);
          if (station !== null) target = station;
          else delta = -1.0;
          break;
        }
        case 'PageUp': {
          const station = this.stepStation(1);
          if (station !== null) target = station;
          else delta = 1.0;
          break;
        }
        case 'Home':
          target = FM_MIN;
          break;
        case 'End':
          target = FM_MAX;
          break;
        default:
          return;
      }
      event.preventDefault();
      this.previewMhz = target !== null ? target : roundMhz(this.previewMhz + delta);
      this.renderFmDial(this.previewMhz);
      this.lastDialKeyChanged = true;
      this.dismissDialHint();
    });

    this.fmDial.addEventListener('keyup', () => {
      if (!this.lastDialKeyChanged) return;
      this.lastDialKeyChanged = false;
      this.commitDialPreview();
    });

    this.fmDial.addEventListener(
      'wheel',
      (event) => {
        event.preventDefault();
        const dir = event.deltaY > 0 || event.deltaX > 0 ? 0.2 : -0.2;
        this.previewMhz = roundMhz(this.previewMhz + dir);
        this.renderFmDial(this.previewMhz);
        this.dismissDialHint();
        // Wheel, drag and keyboard share one commit rule: preview while the input lasts, commit
        // once it stops (150 ms of silence for the wheel, which has no release event).
        this.dialWheelPending = true;
        if (this.dialWheelTimer !== undefined) clearTimeout(this.dialWheelTimer);
        this.dialWheelTimer = window.setTimeout(() => {
          this.dialWheelTimer = undefined;
          this.dialWheelPending = false;
          this.commitDialPreview();
        }, DIAL_WHEEL_COMMIT_MS);
      },
      { passive: false },
    );
  }

  /**
   * First-focus cheat-sheet: the dial shows its keyboard map when focus did not come from a
   * pointer, fades out on blur, and the first real operation retires it for the session.
   */
  private bindDialHint(): void {
    this.fmDial.addEventListener('focus', () => {
      if (this.dialHintDismissed) return;
      this.showDialHint();
    });
    this.fmDial.addEventListener('blur', () => this.hideDialHint());
  }

  private showDialHint(): void {
    if (this.dialHintTimer !== undefined) {
      clearTimeout(this.dialHintTimer);
      this.dialHintTimer = undefined;
    }
    this.dialHintWanted = true;
    this.fmDialHint.hidden = false;
    requestAnimationFrame(() => {
      if (this.dialHintWanted) this.fmDialHint.dataset.visible = 'true';
    });
  }

  private hideDialHint(): void {
    this.dialHintWanted = false;
    if (this.fmDialHint.hidden) return;
    this.fmDialHint.dataset.visible = 'false';
    if (this.dialHintTimer !== undefined) clearTimeout(this.dialHintTimer);
    this.dialHintTimer = window.setTimeout(() => {
      this.dialHintTimer = undefined;
      if (!this.dialHintWanted) this.fmDialHint.hidden = true;
    }, DIAL_HINT_FADE_MS);
  }

  private dismissDialHint(): void {
    this.dialHintDismissed = true;
    this.hideDialHint();
  }

  private bindTopIdle(): void {
    const bump = () => {
      this.root.dataset.topIdle = 'false';
      if (this.topIdleTimer !== undefined) clearTimeout(this.topIdleTimer);
      this.topIdleTimer = window.setTimeout(() => {
        const hasOpenPopover =
          this.fxPopover.matches(':popover-open') || this.stationPopover.matches(':popover-open');
        const hasFocus = this.topBar.contains(document.activeElement);
        if (!hasOpenPopover && !hasFocus) {
          this.root.dataset.topIdle = 'true';
        }
      }, 4000);
    };
    window.addEventListener('pointermove', bump, { passive: true });
    window.addEventListener('pointerdown', bump, { passive: true });
    window.addEventListener('keydown', bump, { passive: true });
    this.topBar.addEventListener('focusin', bump);
    bump();
  }

  private bindTextRectObserver(): void {
    const observer = new ResizeObserver(() => this.reportTextRect());
    observer.observe(this.lyricCard);
    window.addEventListener('resize', () => this.reportTextRect());
  }

  private reportTextRect(): void {
    if (this.localPureGlow) {
      this.callbacks.onTextRectChange({ x: 0, y: 0, w: 0, h: 0 });
      return;
    }
    const rect = this.lyricCard.getBoundingClientRect();
    const vw = Math.max(1, window.innerWidth);
    const vh = Math.max(1, window.innerHeight);
    if (rect.width <= 0 || rect.height <= 0) {
      this.callbacks.onTextRectChange({ x: 0, y: 0, w: 0, h: 0 });
      return;
    }
    const x = clamp(rect.left / vw, 0, 1);
    const y = clamp(1.0 - rect.bottom / vh, 0, 1);
    const w = clamp(rect.width / vw, 0, 1 - x);
    const h = clamp(rect.height / vh, 0, 1 - y);
    this.callbacks.onTextRectChange({ x, y, w, h });
  }

  private bindGlobalShortcuts(): void {
    window.addEventListener('keydown', (event) => {
      const target = event.target as HTMLElement | null;
      const inEditable =
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        Boolean(target?.isContentEditable);

      if (event.key === 'Escape') {
        if (!this.entryRitualHint.hidden) {
          this.dismissEntryHint();
        }
        if (this.fxPopover.matches(':popover-open')) {
          event.preventDefault();
          void this.closePopover(this.fxPopover);
          return;
        }
        if (this.stationPopover.matches(':popover-open')) {
          event.preventDefault();
          void this.closePopover(this.stationPopover);
          return;
        }
        if (this.localPureGlow) {
          event.preventDefault();
          this.btnExitPureGlow.click();
          return;
        }
        this.emitAction('escape');
        return;
      }

      // Ctrl+K opens the command palette from the radio page too (DESIGN §1: every page is
      // reachable from the keyboard). It is handled before the editable guard so it also works
      // while a text field has focus, exactly like the reading surface does.
      if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        this.emitAction('open_palette');
        return;
      }

      if (inEditable) return;

      if ((event.key === 'p' || event.key === 'P') && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        this.btnPureGlow.click();
        return;
      }

      // M mutes the stage (DESIGN §6.4). It is a state, not a volume: the host keeps the
      // remembered level and the sinks go to 0.
      if ((event.key === 'm' || event.key === 'M') && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        this.toggleMuted();
        return;
      }

      // Mineradio-style effect hotkeys: [ ] cycle presets, G toggles glass dispersion
      if (!event.ctrlKey && !event.metaKey && !event.altKey && (event.key === '[' || event.key === ']')) {
        event.preventDefault();
        this.cycleScene(event.key === ']' ? 1 : -1);
        return;
      }

      if ((event.key === 'g' || event.key === 'G') && !event.ctrlKey && !event.metaKey && !event.altKey) {
        if (!this.glass?.supported || (this.autoSoftGlass && !this.glassForced)) return;
        event.preventDefault();
        this.glassMode = this.glassMode === 'dispersion' ? 'soft' : 'dispersion';
        this.saveFxPrefs();
        this.applyGlassMode();
        this.announce(getCopy(this.locale)[this.glassMode === 'dispersion' ? 'glassDispersion' : 'glassSoft']);
        return;
      }

      // Global volume: ArrowUp / ArrowDown move the volume slider by 5 %. The FM dial owns the
      // arrow keys while it has focus (§6.4), the toolbar owns them for roving focus and the
      // station list is a listbox; a focused range input or text field already handles them.
      const arrowsOwnedElsewhere =
        target === this.fmDial ||
        (target instanceof HTMLElement &&
          (this.rightToolbar.contains(target) || this.stationList.contains(target)));
      if (!arrowsOwnedElsewhere && !event.ctrlKey && !event.metaKey && !event.altKey) {
        if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
          event.preventDefault();
          this.nudgeVolume(event.key === 'ArrowUp' ? VOLUME_KEY_STEP : -VOLUME_KEY_STEP);
          return;
        }
      }

      if (event.key === ' ' && !(target instanceof HTMLButtonElement) && target !== this.fmDial) {
        event.preventDefault();
        this.emitAction('toggle_play');
      }
    });

    const stageShell = document.getElementById('stage-shell');
    stageShell?.addEventListener('dblclick', (ev) => {
      if (ev.target === stageShell) {
        this.btnPureGlow.click();
      }
    });
  }

  private cycleScene(step: number): void {
    const order = this.sceneButtons.map((btn) => btn.dataset.scene).filter((s): s is string => Boolean(s));
    if (order.length === 0) return;
    const current = order.indexOf(this.visual.scene || 'auto');
    const next = order[(current + step + order.length) % order.length];
    this.visual = { ...this.visual, scene: next };
    this.root.dataset.scene = next;
    this.syncParamLabels();
    this.applyVisualUpdate(true);
    this.announce(this.sceneLabelFor(next));
  }

  private updateClock(): void {
    const now = new Date();
    const hh = String(now.getHours()).padStart(2, '0');
    const mm = String(now.getMinutes()).padStart(2, '0');
    this.topClock.textContent = `${hh}:${mm}`;
  }

  /** Global ArrowUp / ArrowDown: same clamp and same event as the volume slider itself. */
  private nudgeVolume(delta: number): void {
    // While muted the slider parks at its minimum, so the step has to start from the level the
    // host remembers; unmuting then returns to that level plus the step.
    const base =
      this.muted && this.state
        ? clamp(this.state.volume, 0.05, 1.0)
        : clamp(Number(this.volumeSlider.value), 0.05, 1.0);
    const next = clamp(Math.round((base + delta) * 100) / 100, 0.05, 1.0);
    this.volumeSlider.value = next.toFixed(2);
    this.volumeReadout.textContent = `${Math.round(next * 100)}%`;
    this.syncVolumeValueText(next);
    this.syncRangeVisuals();
    if (this.muted) {
      this.muted = false;
      this.applyMuteChrome();
    }
    this.callbacks.onEmit({ kind: 'set_volume', volume: next });
    const copy = RADIO_LOCAL_COPY[this.locale] ?? RADIO_LOCAL_COPY['zh-CN'];
    this.announce(copy.volumeAnnouncement(Math.round(next * 100)));
  }

  /** Mute is a state, not a volume: the button says so and the volume row is marked as muted. */
  private applyMuteChrome(): void {
    const copy = RADIO_LOCAL_COPY[this.locale] ?? RADIO_LOCAL_COPY['zh-CN'];
    const label = this.muted ? copy.unmute : copy.mute;
    this.btnMute.setAttribute('aria-pressed', String(this.muted));
    this.btnMute.setAttribute('aria-label', label);
    this.btnMute.title = label;
    this.volumeWrap.dataset.muted = String(this.muted);
  }

  /** Muted: the slider parks at its minimum and both the readout and the value text say 0 %. */
  private showMutedVolume(): void {
    this.volumeSlider.value = MUTED_SLIDER_VALUE;
    this.volumeReadout.textContent = '0%';
    this.syncVolumeValueText(0);
  }

  private toggleMuted(): void {
    const next = !this.muted;
    this.muted = next;
    this.applyMuteChrome();
    if (next) {
      this.showMutedVolume();
    } else {
      const vol = clamp(this.state?.volume ?? Number(this.volumeSlider.value), 0.05, 1.0);
      this.volumeSlider.value = vol.toFixed(2);
      this.volumeReadout.textContent = `${Math.round(vol * 100)}%`;
      this.syncVolumeValueText(vol);
    }
    this.syncRangeVisuals();
    this.emitMuted(next);
    const copy = RADIO_LOCAL_COPY[this.locale] ?? RADIO_LOCAL_COPY['zh-CN'];
    this.announce(next ? copy.announcedMuted : copy.announcedUnmuted);
  }

  /**
   * The one place that sends the mute state: the optional `set_muted` bridge variant (DESIGN §7.1:
   * never sent by an old page, dropped whole by an old host). The frozen v1 bridge also carries
   * `set_volume`, but the host clamps volume to >= 0.05, so a mute built on it would still be
   * audible and would lie in the UI.
   */
  private emitMuted(muted: boolean): void {
    this.callbacks.onEmit({ kind: 'set_muted', muted });
  }

  private announce(message: string): void {
    // The same sentence twice in a row must not be spoken again (a repeated state sync would
    // otherwise re-announce an unchanged station, panel or mode).
    if (message === this.lastAnnounced) return;
    this.lastAnnounced = message;
    this.srLive.textContent = message;
  }
}
