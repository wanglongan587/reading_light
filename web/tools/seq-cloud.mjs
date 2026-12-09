// Dev-only: 4-frame motion check for the point cloud stage (twinkle / flow / morph).
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';
const outDir = process.argv[2] ?? 'shots/seq-cloud';
await mkdir(outDir, { recursive: true });
const PORT = 4198;
const baseURL = `http://127.0.0.1:${PORT}`;
const server = spawn(process.execPath, ['test-server.mjs'], { cwd: path.resolve(import.meta.dirname, '..'), env: { ...process.env, GLOW_E2E_PORT: String(PORT) }, stdio: 'ignore' });
for (let i = 0; i < 80; i++) { try { const r = await fetch(`${baseURL}/index.html`); if (r.ok) break; } catch {} await new Promise((r) => setTimeout(r, 250)); }
const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
page.on('pageerror', (e) => console.log(`[pageerror] ${e.message}`));
await page.goto(`${baseURL}/radio.html?session=seq&renderScale=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');
const mk = (scene) => ({ locale: 'zh-CN', reduced_motion: false, font_family: 'sans-serif', playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false, station_id: 'night-rain', station_name: 'x', frequency_mhz: 98.6, now_playing_title: '', current_line: 'line', source_hint: '', lamp_color: 'amber', lamp_mode: 'audio', volume: 0.7, pure_glow: true, sidebar_hidden: false, can_back_to_reader: true, dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false, visual: { scene, backdrop_mode: 'pure', mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 } });
let req = 0;
const send = (state) => page.evaluate(({ state, requestId }) => window.glowRadioReceive({ version: 1, session: 'seq', request_id: requestId, kind: 'sync_state', state_rev: requestId, state }), { state, requestId: ++req });
await send(mk('star_river'));
await page.evaluate(() => window.glowRadioReceive({ version: 1, session: 'seq', request_id: 99, kind: 'set_active', active: true }));
await page.waitForTimeout(1500);
for (let i = 0; i < 3; i++) {
  await page.screenshot({ path: path.join(outDir, `river-${i}.png`), clip: { x: 200, y: 380, width: 520, height: 300 } });
  await page.waitForTimeout(900);
}
// morph: star_river -> eclipse_halo, capture mid-transition and settled
await send(mk('eclipse_halo'));
await page.waitForTimeout(450);
await page.screenshot({ path: path.join(outDir, 'morph-mid.png'), clip: { x: 200, y: 200, width: 880, height: 400 } });
await page.waitForTimeout(1800);
await page.screenshot({ path: path.join(outDir, 'morph-settled.png'), clip: { x: 200, y: 200, width: 880, height: 400 } });
const dbg = await page.evaluate(() => window.__glowRadioDebug());
console.log('scene', dbg.scene, 'ok', dbg.compileOk && dbg.linkOk);
await browser.close();
server.kill();
