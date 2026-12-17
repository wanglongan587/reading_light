// Dev-only probe: load the radio stage, apply one scene, dump debug + screenshot.
//   node tools/probe-scene.mjs <scene> [backdropMode] [out.png] [waitMs]
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';
import { mkdir } from 'node:fs/promises';

const scene = process.argv[2] ?? 'rain_glass';
const backdrop = process.argv[3] ?? 'station';
const out = process.argv[4] ?? `shots/probe/${scene}.png`;
const waitMs = Number(process.argv[5] ?? 2500);
const PORT = Number(process.env.PROBE_PORT ?? 4291);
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
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 });
page.setDefaultTimeout(60000);
page.on('pageerror', (e) => console.log(`pageerror ${e.message}`));
page.on('console', (m) => {
  if (m.type() === 'error' || m.type() === 'warning') console.log(`console.${m.type()} ${m.text()}`);
});
await page.goto(`${baseURL}/radio.html?session=probe&renderScale=1&fullDensity=1`);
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
  visual: { scene, backdrop_mode: backdrop, mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 },
};
let req = 0;
const send = (command) =>
  page.evaluate(({ command, requestId }) => window.glowRadioReceive({ version: 1, session: 'probe', request_id: requestId, ...command }), { command, requestId: ++req });
await send({ kind: 'sync_stations', stations: [station] });
await send({ kind: 'sync_state', state_rev: 1, state });
await send({ kind: 'set_active', active: true });
const tel = setInterval(
  () =>
    page.evaluate(() => {
      const p = new Array(35).fill(0);
      p[0] = 0.4; p[1] = 0.45; p[2] = 0.35; p[3] = 0.3; p[33] = 1; p[34] = 1;
      for (let i = 8; i < 32; i++) p[i] = 0.3;
      window.glowRadioTelemetry?.(p);
    }).catch(() => {}),
  60,
);
await page.waitForTimeout(waitMs);
const dbg = await page.evaluate(() => window.__glowRadioDebug());
console.log(JSON.stringify(dbg));
try {
  await page.screenshot({ path: out, timeout: 30000 });
  console.log(`shot ${out}`);
} catch (err) {
  console.log(`screenshot failed: ${err.message}`);
}
clearInterval(tel);
await browser.close();
server.kill();
