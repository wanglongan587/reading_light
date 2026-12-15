import {
  RADIO_TELEMETRY_INDEX,
  RADIO_TELEMETRY_LEN,
  type RadioBridgeCommandEnvelope,
  type RadioBridgeEvent,
  type RadioBridgeEventEnvelope,
  type RadioBridgeState,
  type RadioStationSummary,
  type RadioVisualParams,
} from '../bridge.generated';
import { createRadioRenderer, type RadioDebugSnapshot, type RadioRenderer } from './engine';
import { RadioUiController } from './ui';

declare global {
  interface Window {
    __GLOW_RADIO_SESSION__?: string;
    __glowRadioEvents?: RadioBridgeEventEnvelope[];
    ipc?: { postMessage: (msg: string) => void };
    glowRadioReceive?: (env: RadioBridgeCommandEnvelope) => void;
    glowRadioTelemetry?: (arr: ArrayLike<number>) => void;
    __glowRadioDebug?: () => RadioDebugSnapshot;
  }
}

const ZERO_TELEMETRY = new Float32Array(RADIO_TELEMETRY_LEN);
ZERO_TELEMETRY[RADIO_TELEMETRY_INDEX.breath_factor] = 0.35;
ZERO_TELEMETRY[RADIO_TELEMETRY_INDEX.dim_factor] = 1.0;

function resolveSession(): string {
  if (typeof window.__GLOW_RADIO_SESSION__ === 'string' && window.__GLOW_RADIO_SESSION__.length > 0) {
    return window.__GLOW_RADIO_SESSION__;
  }
  const querySession = new URLSearchParams(window.location.search).get('session');
  if (querySession && querySession.length > 0) {
    return querySession;
  }
  const metaSession = document.querySelector<HTMLMetaElement>('meta[name="glow-session"]')?.content;
  if (metaSession && metaSession.length > 0) {
    return metaSession;
  }
  return 'test';
}

function parseDensityScale(): number | undefined {
  const raw = new URLSearchParams(window.location.search).get('particleDensity');
  if (!raw) return undefined;
  const parsed = Number(raw);
  return Number.isFinite(parsed) && parsed > 0 && parsed <= 1 ? parsed : undefined;
}

// Dev/verification only: ?renderScale=1 pins the backing resolution (disables the perf governor)
function parseRenderScaleLock(): number | undefined {
  const raw = new URLSearchParams(window.location.search).get('renderScale');
  if (!raw) return undefined;
  const parsed = Number(raw);
  return Number.isFinite(parsed) && parsed >= 0.25 && parsed <= 1 ? parsed : undefined;
}

// Dev/verification only: ?fullDensity=1 draws the full cloud on software GL (what a real GPU shows)
function parseFullDensity(): boolean {
  return new URLSearchParams(window.location.search).get('fullDensity') === '1';
}

function bootstrap(): void {
  const canvas = document.getElementById('radio-canvas') as HTMLCanvasElement | null;
  if (!canvas) return;

  let session = resolveSession();
  let requestCounter = 0;
  let lastCommandId = 0;
  let lastStateRev = 0;
  let stations: RadioStationSummary[] = [];
  let lastState: RadioBridgeState | null = null;
  let lastBackdropKey = '';
  let watchdogTimer: number | undefined;

  const emitEvent = (event: RadioBridgeEvent): void => {
    if (
      event.kind === 'action' &&
      (event.action === 'pick_custom_backdrop' || event.action === 'clear_custom_backdrop')
    ) {
      renderer.releaseMedia();
      lastBackdropKey = '';
    } else if (event.kind === 'backdrop_error') {
      lastBackdropKey = '';
    }
    const envelope: RadioBridgeEventEnvelope = {
      version: 1,
      session,
      request_id: ++requestCounter,
      ...event,
    };
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      window.ipc.postMessage(JSON.stringify(envelope));
    } else {
      const list = (window.__glowRadioEvents ??= []);
      list.push(envelope);
      if (list.length > 200) {
        list.splice(0, list.length - 200);
      }
    }
  };

  let ui: RadioUiController;

  const renderer: RadioRenderer = createRadioRenderer(canvas, {
    particleDensityScale: parseDensityScale(),
    renderScaleLock: parseRenderScaleLock(),
    fullDensity: parseFullDensity(),
    onRendererKindChange: (kind) => {
      ui?.setRendererKind(kind);
    },
    onBackdropError: (reason) => {
      emitEvent({ kind: 'backdrop_error', reason: reason.slice(0, 512) });
    },
  });

  ui = new RadioUiController({
    onEmit: emitEvent,
    onLocalVisualChange: (params: RadioVisualParams) => {
      if (!lastState) return;
      lastState = { ...lastState, visual: params };
      renderer.setState(lastState, lastStateRev);
      syncBackdrop(lastState);
    },
    onLocalLampChange: (color?: string, mode?: string) => {
      if (!lastState) return;
      lastState = {
        ...lastState,
        lamp_color: color ?? lastState.lamp_color,
        lamp_mode: mode ?? lastState.lamp_mode,
      };
      renderer.setState(lastState, lastStateRev);
    },
    onLocalFreezeChange: (frozen: boolean) => {
      renderer.setFrozen(frozen);
    },
    onTextRectChange: (rect) => {
      renderer.setTextRect(rect);
    },
    onScatter: () => {
      renderer.triggerScatter();
    },
    onQualityChange: (densityScale: number) => {
      renderer.setParticleDensity(densityScale);
    },
    getDebugSnapshot: () => renderer.getDebugSnapshot(),
  });

  // Dev/verification override: ?particleDensity=0.35 wins over the stored density preference
  const urlDensity = parseDensityScale();
  if (urlDensity !== undefined) {
    renderer.setParticleDensity(urlDensity);
  }

  // Low-spec doctrine: run governor pressure check ONLY while active and visible (zero idle timers)
  let stageActive = false;
  let perfTimer: number | undefined;
  const syncPerfTimer = (): void => {
    const shouldRun = stageActive && !document.hidden && renderer.kind === 'webgl2';
    if (shouldRun && perfTimer === undefined) {
      perfTimer = window.setInterval(() => {
        if (renderer.kind !== 'webgl2') return;
        ui.setPerformancePressure(renderer.getRenderScale() < 0.8);
      }, 2000);
    } else if (!shouldRun && perfTimer !== undefined) {
      window.clearInterval(perfTimer);
      perfTimer = undefined;
    }
  };
  document.addEventListener('visibilitychange', syncPerfTimer);

  ui.setRendererKind(renderer.kind);

  const syncBackdrop = (state: RadioBridgeState): void => {
    const mode = state.visual.backdrop_mode;
    let targetUrl: string | null = null;
    let isCustom = false;
    let isVideo = false;

    if (mode === 'fluid' || mode === 'pure') {
      targetUrl = null;
      isCustom = false;
      isVideo = false;
    } else if (mode === 'custom' && state.custom_bg_url) {
      targetUrl = state.custom_bg_url;
      isCustom = true;
      isVideo = Boolean(state.custom_bg_is_video) || targetUrl.toLowerCase().endsWith('.mp4');
    } else {
      const station = stations.find((s) => s.id === state.station_id);
      targetUrl = station?.scene_url || null;
      isCustom = false;
      isVideo = false;
    }

    const nextKey = `${isVideo ? 'v' : isCustom ? '1' : '0'}:${targetUrl ?? ''}`;
    if (nextKey === lastBackdropKey) return;
    lastBackdropKey = nextKey;

    const handleBackdropErr = (err: unknown) => {
      const msg = err instanceof Error ? err.message : String(err);
      emitEvent({ kind: 'backdrop_error', reason: msg.slice(0, 512) });
    };

    if (isVideo && renderer.setBackdropVideo) {
      void renderer.setBackdropVideo(targetUrl).catch(handleBackdropErr);
    } else {
      void renderer.setBackdropImage(targetUrl, isCustom).catch(handleBackdropErr);
    }
  };

  const handleResize = (): void => {
    renderer.resize(window.innerWidth, window.innerHeight, window.devicePixelRatio || 1);
  };
  handleResize();
  window.addEventListener('resize', handleResize);

  let pointerDown = false;
  let lastPx = 0.5;
  let lastPy = 0.5;
  let lastPointerTs = performance.now();

  const forwardPointer = (clientX: number, clientY: number, down: boolean): void => {
    const vw = Math.max(1, window.innerWidth);
    const vh = Math.max(1, window.innerHeight);
    const px = Math.min(1, Math.max(0, clientX / vw));
    const py = Math.min(1, Math.max(0, 1.0 - clientY / vh));
    const now = performance.now();
    const dt = Math.max(1, now - lastPointerTs) / 1000;
    const dist = Math.hypot(px - lastPx, py - lastPy);
    const speed = Math.min(10, dist / dt);
    lastPx = px;
    lastPy = py;
    lastPointerTs = now;
    renderer.setPointer(px, py, down, speed);
  };

  const stageShell = document.getElementById('stage-shell') ?? canvas;

  stageShell.addEventListener(
    'pointerdown',
    (ev) => {
      if (ev.target === stageShell || ev.target === canvas) {
        pointerDown = true;
        forwardPointer(ev.clientX, ev.clientY, true);
      }
    },
    { passive: true },
  );
  stageShell.addEventListener(
    'pointermove',
    (ev) => {
      forwardPointer(ev.clientX, ev.clientY, pointerDown);
    },
    { passive: true },
  );
  stageShell.addEventListener(
    'pointerup',
    (ev) => {
      if (pointerDown) {
        pointerDown = false;
        forwardPointer(ev.clientX, ev.clientY, false);
      }
    },
    { passive: true },
  );
  stageShell.addEventListener(
    'pointercancel',
    (ev) => {
      if (pointerDown) {
        pointerDown = false;
        forwardPointer(ev.clientX, ev.clientY, false);
      }
    },
    { passive: true },
  );

  window.glowRadioReceive = (env: RadioBridgeCommandEnvelope) => {
    if (!env || typeof env !== 'object' || env.version !== 1) return;
    if (typeof env.session === 'string' && env.session.length > 0) {
      if (session === 'test') {
        session = env.session;
      } else if (env.session !== session) {
        return;
      }
    }
    if (typeof env.request_id === 'number') {
      if (env.request_id <= lastCommandId) return;
      lastCommandId = env.request_id;
    }

    switch (env.kind) {
      case 'sync_stations': {
        stations = env.stations;
        ui.syncStations(stations);
        if (lastState) {
          syncBackdrop(lastState);
        }
        break;
      }
      case 'sync_state': {
        lastStateRev = env.state_rev;
        lastState = env.state;
        renderer.setState(env.state, env.state_rev);
        ui.syncState(env.state);
        syncBackdrop(env.state);
        break;
      }
      case 'set_active': {
        stageActive = env.active;
        if (!env.active && watchdogTimer !== undefined) {
          clearTimeout(watchdogTimer);
          watchdogTimer = undefined;
          renderer.setTelemetry(ZERO_TELEMETRY);
        }
        renderer.setActive(env.active);
        ui.setActive(env.active);
        syncPerfTimer();
        break;
      }
      case 'toast': {
        ui.showToast(env.message, env.is_error);
        break;
      }
    }
  };

  window.glowRadioTelemetry = (packet: ArrayLike<number>) => {
    if (!packet || packet.length < RADIO_TELEMETRY_LEN) return;
    if (watchdogTimer !== undefined) {
      clearTimeout(watchdogTimer);
    }
    renderer.setTelemetry(packet);
    watchdogTimer = window.setTimeout(() => {
      watchdogTimer = undefined;
      renderer.setTelemetry(ZERO_TELEMETRY);
    }, 120);
  };

  window.__glowRadioDebug = () => renderer.getDebugSnapshot();

  window.addEventListener('pagehide', () => {
    if (watchdogTimer !== undefined) clearTimeout(watchdogTimer);
    if (perfTimer !== undefined) {
      window.clearInterval(perfTimer);
      perfTimer = undefined;
    }
    document.removeEventListener('visibilitychange', syncPerfTimer);
    ui.destroy();
    renderer.destroy();
  });

  emitEvent({ kind: 'action', action: 'ready' });
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', bootstrap, { once: true });
} else {
  bootstrap();
}
