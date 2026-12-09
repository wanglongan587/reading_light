// Dev-only: rAF frame interval for a given scene/backdrop under the current build.
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';
const scene = process.env.PROBE_SCENE ?? 'star_river';
const backdrop = process.env.PROBE_BACKDROP ?? 'pure';
const PORT = Number(process.env.PROBE_PORT ?? 4199);
const baseURL = `http://127.0.0.1:${PORT}`;
const server = spawn(process.execPath, ['test-server.mjs'], { cwd: path.resolve(import.meta.dirname, '..'), env: { ...process.env, GLOW_E2E_PORT: String(PORT) }, stdio: 'ignore' });
for (let i = 0; i < 80; i++) { try { const r = await fetch(`${baseURL}/index.html`); if (r.ok) break; } catch {} await new Promise((r) => setTimeout(r, 250)); }
const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
await page.goto(`${baseURL}/radio.html?session=perf&renderScale=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');
const state = { locale: 'zh-CN', reduced_motion: false, font_family: 'sans-serif', playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false, station_id: 'night-rain', station_name: 'x', frequency_mhz: 98.6, now_playing_title: '', current_line: 'line', source_hint: '', lamp_color: 'amber', lamp_mode: 'audio', volume: 0.7, pure_glow: false, sidebar_hidden: false, can_back_to_reader: true, dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false, visual: { scene, backdrop_mode: backdrop, mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 } };
await page.evaluate(({ state }) => { window.glowRadioReceive({ version: 1, session: 'perf', request_id: 1, kind: 'sync_state', state_rev: 1, state }); window.glowRadioReceive({ version: 1, session: 'perf', request_id: 2, kind: 'set_active', active: true }); }, { state });
await page.waitForTimeout(1500);
const result = await page.evaluate(() => new Promise((resolve) => {
  const stamps = []; const start = performance.now();
  const tick = (now) => { stamps.push(now); if (now - start < 4000) requestAnimationFrame(tick); else { const d = stamps.slice(1).map((v, i) => v - stamps[i]).sort((a, b) => a - b); resolve({ frames: d.length, mean: +(d.reduce((a, b) => a + b, 0) / d.length).toFixed(1), p50: +d[Math.floor(d.length / 2)].toFixed(1), dbg: window.__glowRadioDebug() }); } };
  requestAnimationFrame(tick);
}));
console.log(scene, backdrop, JSON.stringify(result));
await browser.close();
server.kill();
