import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';
const PORT = 4255;
const baseURL = `http://127.0.0.1:${PORT}`;
const server = spawn(process.execPath, ['test-server.mjs'], { cwd: path.resolve(import.meta.dirname, '..'), env: { ...process.env, GLOW_E2E_PORT: String(PORT) }, stdio: 'ignore' });
for (let i = 0; i < 80; i++) { try { const r = await fetch(`${baseURL}/index.html`); if (r.ok) break; } catch {} await new Promise((r) => setTimeout(r, 250)); }
const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const mk = (extra = {}) => ({
  locale: 'zh-CN', reduced_motion: false, font_family: 'sans-serif', playing: true, paused: false, tuning: false, connecting: false,
  fallback_offline: false, host_speaking: false, station_id: 'night-rain', station_name: 'x', frequency_mhz: 98.6, now_playing_title: '',
  current_line: 'line', source_hint: '', lamp_color: 'amber', lamp_mode: 'audio', volume: 0.7, pure_glow: false, sidebar_hidden: false,
  can_back_to_reader: true, dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false, custom_bg_url: null,
  visual: { scene: 'auto', backdrop_mode: 'pure', mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 },
  ...extra,
});
async function heavy() {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  await page.addInitScript(() => { window.ipc = { postMessage: (m) => { (window.__glowRadioEvents ??= []).push(JSON.parse(m)); } }; });
  await page.goto(`${baseURL}/radio.html?session=heavy`);
  await page.waitForFunction(() => window.__glowRadioEvents?.some((e) => e.kind === 'action' && e.action === 'ready'));
  const scenes = ['rain_glass', 'hearth_ember', 'moonlit_caustics', 'pure_glass', 'dust_particles', 'star_river', 'vinyl_orbit'];
  let req = 1;
  await page.evaluate(({ s }) => { window.glowRadioReceive({ version: 1, session: 'heavy', request_id: 1, kind: 'sync_stations', stations: [] }); window.glowRadioReceive({ version: 1, session: 'heavy', request_id: 2, kind: 'sync_state', state_rev: 1, state: s }); window.glowRadioReceive({ version: 1, session: 'heavy', request_id: 3, kind: 'set_active', active: true }); }, { s: mk() });
  for (let i = 0; i < 28; i++) {
    await page.evaluate(({ s, i }) => { window.glowRadioReceive({ version: 1, session: 'heavy', request_id: 10 + i, kind: 'sync_state', state_rev: 10 + i, state: s }); }, { s: mk({ visual: { ...mk().visual, scene: scenes[i] } }), i });
    await page.waitForTimeout(2200);
  }
  await page.context().close();
}
async function probe(tag) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  page.on('console', (m) => { if (m.type() === 'error') console.log(`[${tag}] console.error:`, m.text()); });
  page.on('requestfailed', (r) => console.log(`[${tag}] reqfail:`, r.url(), r.failure()?.errorText));
  await page.addInitScript(() => { window.ipc = { postMessage: (m) => { (window.__glowRadioEvents ??= []).push(JSON.parse(m)); } }; });
  await page.goto(`${baseURL}/radio.html?session=probe&particleDensity=0.35`);
  await page.waitForFunction(() => window.__glowRadioEvents?.some((e) => e.kind === 'action' && e.action === 'ready'));
  const state = mk({ custom_bg_url: `${baseURL}/custom-bg/mock.png`, visual: { ...mk().visual, scene: 'pure_glass', backdrop_mode: 'custom', mist: 0.25, refraction: 0.4, camera_motion: 0.2, glass_opacity: 0.5 } });
  await page.evaluate(({ s }) => { window.glowRadioReceive({ version: 1, session: 'probe', request_id: 1, kind: 'sync_stations', stations: [] }); window.glowRadioReceive({ version: 1, session: 'probe', request_id: 2, kind: 'sync_state', state_rev: 1, state: s }); window.glowRadioReceive({ version: 1, session: 'probe', request_id: 3, kind: 'set_active', active: true }); }, { s: state });
  const t0 = Date.now();
  let kind = null;
  while (Date.now() - t0 < 20000) {
    kind = await page.evaluate(() => window.__glowRadioDebug().backdropKind);
    if (kind === 'custom_image') break;
    await new Promise((r) => setTimeout(r, 200));
  }
  console.log(`[${tag}] backdropKind=${kind} after ${Date.now() - t0}ms`);
  await page.context().close();
}
await probe('cold');
await heavy();
await probe('after-heavy');
await browser.close(); server.kill();
