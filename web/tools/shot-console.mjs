// Dev-only: capture the fx console (preset grid) with dispersion glass forced on.
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';
const outDir = process.argv[2] ?? 'shots/console';
await mkdir(outDir, { recursive: true });
const PORT = Number(process.env.SHOT_PORT ?? 4196);
const baseURL = `http://127.0.0.1:${PORT}`;
const server = spawn(process.execPath, ['test-server.mjs'], { cwd: path.resolve(import.meta.dirname, '..'), env: { ...process.env, GLOW_E2E_PORT: String(PORT) }, stdio: 'ignore' });
for (let i = 0; i < 80; i++) { try { const r = await fetch(`${baseURL}/index.html`); if (r.ok) break; } catch {} await new Promise((r) => setTimeout(r, 250)); }
const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const VW = Number(process.env.SHOT_W ?? 1600);
const VH = Number(process.env.SHOT_H ?? 900);
const page = await browser.newPage({ viewport: { width: VW, height: VH }, deviceScaleFactor: 1 });
page.setDefaultTimeout(180000);
page.on('pageerror', (e) => console.log(`[pageerror] ${e.message}`));
await page.goto(`${baseURL}/radio.html?session=console&renderScale=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');
const state = { locale: 'zh-CN', reduced_motion: false, font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif', playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false, station_id: 'night-rain', station_name: '雨夜书房 FM', frequency_mhz: 98.6, now_playing_title: '雨声白噪音与远雷', current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。', source_hint: '本地声景合成', lamp_color: 'amber', lamp_mode: 'audio', volume: 0.72, pure_glow: false, sidebar_hidden: false, can_back_to_reader: true, dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false, visual: { scene: 'star_river', backdrop_mode: 'pure', mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 } };
await page.evaluate(({ state }) => {
  window.glowRadioReceive({ version: 1, session: 'console', request_id: 1, kind: 'sync_stations', stations: [{ id: 'night-rain', frequency_mhz: 98.6, name: '雨夜书房 FM', subtitle: '', mood_line: '', kind: 'soundscape', badge_label: '', scene_url: location.origin + '/assets/scene-night.png', suggested_lamp: 'amber', default_scene: 'rain_glass', is_favorite: false, is_custom: false, tags: [] }] });
  window.glowRadioReceive({ version: 1, session: 'console', request_id: 2, kind: 'sync_state', state_rev: 1, state });
  window.glowRadioReceive({ version: 1, session: 'console', request_id: 3, kind: 'set_active', active: true });
}, { state });
await page.waitForTimeout(1500);
await page.locator('#btn-fx-console').click();
await page.waitForTimeout(500);
await page.locator('[data-glass="dispersion"]').click();
await page.waitForTimeout(1200);
await page.screenshot({ path: path.join(outDir, 'console-dispersion.png') });
await page.locator('[data-scene="eclipse_halo"]').click();
await page.locator('#btn-close-fx').click();
await page.waitForTimeout(1500);
await page.screenshot({ path: path.join(outDir, 'halo-dispersion.png') });
console.log('saved', outDir);
await browser.close();
server.kill();
