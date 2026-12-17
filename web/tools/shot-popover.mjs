// Dev-only: screenshot the radio console (fx popover) with the scene list.
//   node tools/shot-popover.mjs <out.png> [w] [h] [locale]
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';
import { mkdir } from 'node:fs/promises';

const out = process.argv[2] ?? 'shots/probe/popover.png';
const W = Number(process.argv[3] ?? 1280);
const H = Number(process.argv[4] ?? 800);
const PORT = Number(process.env.PROBE_PORT ?? 4293);
const baseURL = `http://127.0.0.1:${PORT}`;

await mkdir(path.dirname(out), { recursive: true });
const server = spawn(process.execPath, ['test-server.mjs'], {
  cwd: path.resolve(import.meta.dirname, '..'),
  env: { ...process.env, GLOW_E2E_PORT: String(PORT) },
  stdio: 'ignore',
});
for (let i = 0; i < 80; i++) {
  try {
    const r = await fetch(`${baseURL}/index.html`);
    if (r.ok) break;
  } catch {}
  await new Promise((r) => setTimeout(r, 250));
}

const browser = await chromium.launch({
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const page = await browser.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: 1 });
page.setDefaultTimeout(60000);
await page.goto(`${baseURL}/radio.html?session=popover&renderScale=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

const station = {
  id: 'deep-space-sleep', frequency_mhz: 101.4, name: '深空星眠声景', subtitle: '', mood_line: '',
  kind: 'ambient_synth', badge_label: '助眠', scene_url: `${baseURL}/assets/scene-prism.png`,
  suggested_lamp: 'amber', default_scene: 'planet', is_favorite: false, is_custom: false, tags: [],
};
const state = {
  locale: 'zh-CN', reduced_motion: false, font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
  playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false,
  station_id: station.id, station_name: station.name, frequency_mhz: station.frequency_mhz,
  now_playing_title: station.name,
  current_line: '没有急促的鼓点，只有慢慢浮动的星尘和弦，像漂在安静的夜海里。',
  source_hint: '100% 原创合成 · 漂浮星尘与助眠和弦', lamp_color: 'amber', lamp_mode: 'audio', volume: 0.4,
  pure_glow: false, sidebar_hidden: false, can_back_to_reader: true, dim_factor: 1.0, visual_slots: [],
  custom_bg_is_video: false, custom_bg_url: null,
  visual: { scene: 'aurora_veil', backdrop_mode: 'station', mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 },
};
let req = 0;
const send = (command) =>
  page.evaluate(({ command, requestId }) => window.glowRadioReceive({ version: 1, session: 'popover', request_id: requestId, ...command }), { command, requestId: ++req });
await send({ kind: 'sync_stations', stations: [station] });
await send({ kind: 'sync_state', state_rev: 1, state });
await send({ kind: 'set_active', active: true });
await page.waitForTimeout(1200);
await page.click('#btn-fx-console');
await page.waitForTimeout(900);
await send({ kind: 'set_active', active: false });
await page.waitForTimeout(400);
await page.screenshot({ path: out, timeout: 45000 });
console.log('wrote', out);
await browser.close();
server.kill();
