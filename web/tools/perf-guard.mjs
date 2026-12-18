// Dev-only low-spec guard (NOT wired into CI): measures the real frame interval of three
// representative scenes on a software rasteriser and fails when p95 exceeds the budget.
//
//   node tools/perf-guard.mjs
//
// Env:
//   GLOW_E2E_PORT        port for the bundled test server (default 4202)
//   GLOW_PERF_BUDGET_MS  p95 budget in ms (default 50)
//   GLOW_PERF_WINDOW_MS  measurement window per scene in ms (default 4000)
//   GLOW_PERF_WARMUP_MS  settle time before measuring (default 1500)
//
// Exit codes: 0 = every scene inside budget, 1 = at least one p95 over budget,
// 2 = the stage did not come up on software WebGL2 (measurement would be meaningless).
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';

const PORT = Number(process.env.GLOW_E2E_PORT ?? 4202);
const BUDGET_P95_MS = Number(process.env.GLOW_PERF_BUDGET_MS ?? 50);
const WINDOW_MS = Number(process.env.GLOW_PERF_WINDOW_MS ?? 4000);
const WARMUP_MS = Number(process.env.GLOW_PERF_WARMUP_MS ?? 1500);
const SESSION = 'perf-guard';
const baseURL = `http://127.0.0.1:${PORT}`;

// rain_glass (full-screen shader), aurora_veil (single-pass healing scene) and one point cloud
const SCENES = ['rain_glass', 'aurora_veil', 'star_river'];

function makeState(scene) {
  return {
    locale: 'zh-CN',
    reduced_motion: false,
    font_family: 'sans-serif',
    playing: true,
    paused: false,
    tuning: false,
    connecting: false,
    fallback_offline: false,
    host_speaking: false,
    station_id: 'night-rain',
    station_name: 'perf guard',
    frequency_mhz: 98.6,
    now_playing_title: '',
    current_line: 'line',
    source_hint: '',
    lamp_color: 'amber',
    lamp_mode: 'audio',
    volume: 0.7,
    pure_glow: false,
    sidebar_hidden: false,
    can_back_to_reader: false,
    dim_factor: 1.0,
    visual_slots: [],
    custom_bg_is_video: false,
    visual: {
      scene,
      backdrop_mode: 'pure',
      mood_preset: 'balanced',
      intensity: 0.68,
      mist: 0.42,
      refraction: 0.58,
      reactivity: 0.55,
      camera_motion: 0.45,
      glass_opacity: 0.52,
    },
  };
}

function percentile(sorted, p) {
  if (sorted.length === 0) return Number.NaN;
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return sorted[idx];
}

async function waitForServer() {
  for (let i = 0; i < 80; i++) {
    try {
      const res = await fetch(`${baseURL}/index.html`);
      if (res.ok) return;
    } catch {
      // server not up yet
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  throw new Error(`test server did not start on ${baseURL}`);
}

const server = spawn(process.execPath, ['test-server.mjs'], {
  cwd: path.resolve(import.meta.dirname, '..'),
  env: { ...process.env, GLOW_E2E_PORT: String(PORT) },
  stdio: 'ignore',
});

let browser;
let exitCode = 0;

try {
  await waitForServer();
  browser = await chromium.launch({
    args: [
      '--use-gl=angle',
      '--use-angle=swiftshader',
      '--enable-webgl',
      '--enable-unsafe-swiftshader',
      '--ignore-gpu-blocklist',
    ],
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  await page.goto(`${baseURL}/radio.html?session=${SESSION}`);
  await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

  const boot = await page.evaluate(() => window.__glowRadioDebug());
  if (boot.renderer !== 'webgl2' || !boot.softwareGl) {
    console.error(
      `perf-guard needs software WebGL2, got renderer=${boot.renderer} softwareGl=${boot.softwareGl}`,
    );
    exitCode = 2;
  } else {
    let requestId = 1;
    const rows = [];
    for (const scene of SCENES) {
      await page.evaluate(
        ({ session, requestId, state }) => {
          window.glowRadioReceive({ version: 1, session, request_id: requestId, kind: 'sync_state', state_rev: requestId, state });
          window.glowRadioReceive({ version: 1, session, request_id: requestId + 1, kind: 'set_active', active: true });
        },
        { session: SESSION, requestId, state: makeState(scene) },
      );
      requestId += 2;
      await page.waitForFunction((expected) => window.__glowRadioDebug().scene === expected, scene, {
        timeout: 60000,
      });
      await page.waitForTimeout(WARMUP_MS);

      const result = await page.evaluate(
        (windowMs) =>
          new Promise((resolve) => {
            const stamps = [];
            const start = performance.now();
            const tick = (now) => {
              stamps.push(now);
              if (now - start < windowMs) {
                requestAnimationFrame(tick);
                return;
              }
              const deltas = stamps.slice(1).map((v, i) => v - stamps[i]).sort((a, b) => a - b);
              resolve({ frames: deltas.length, deltas, dbg: window.__glowRadioDebug() });
            };
            requestAnimationFrame(tick);
          }),
        WINDOW_MS,
      );

      const p50 = percentile(result.deltas, 50);
      const p95 = percentile(result.deltas, 95);
      rows.push({
        scene,
        frames: result.frames,
        p50: p50.toFixed(1),
        p95: p95.toFixed(1),
        renderScale: result.dbg.renderScale.toFixed(2),
        over: p95 > BUDGET_P95_MS,
      });
    }

    console.log(`software GL frame budget: p95 <= ${BUDGET_P95_MS} ms (window ${WINDOW_MS} ms per scene)`);
    console.log('scene          frames  p50(ms)  p95(ms)  renderScale  verdict');
    for (const row of rows) {
      console.log(
        `${row.scene.padEnd(14)} ${String(row.frames).padStart(6)}  ${row.p50.padStart(7)}  ${row.p95.padStart(7)}  ${row.renderScale.padStart(11)}  ${row.over ? 'OVER BUDGET' : 'ok'}`,
      );
    }
    if (rows.some((row) => row.over)) exitCode = 1;
  }
} catch (err) {
  console.error(err instanceof Error ? err.message : String(err));
  exitCode = exitCode || 2;
} finally {
  if (browser) await browser.close();
  server.kill();
}

process.exit(exitCode);
