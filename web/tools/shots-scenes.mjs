// Dev-only: capture every Radio scene (pure glass backdrop unless noted) for visual review.
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const outDir = process.argv[2] ?? 'shots/scenes';
const only = process.argv[3] ? process.argv[3].split(',') : null;
await mkdir(outDir, { recursive: true });
const PORT = Number(process.env.SHOT_PORT ?? 4195);
const baseURL = `http://127.0.0.1:${PORT}`;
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

const fallback = process.env.SHOT_FALLBACK === '1';
const browser = await chromium.launch({
  args: fallback
    ? ['--disable-webgl', '--disable-webgl2']
    : ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const VW = Number(process.env.SHOT_W ?? 1600);
const VH = Number(process.env.SHOT_H ?? 900);
const page = await browser.newPage({ viewport: { width: VW, height: VH }, deviceScaleFactor: 1 });
page.on('console', (m) => {
  if (m.type() === 'error') console.log(`[page:error] ${m.text()}`);
});
page.setDefaultTimeout(180000);
page.on('pageerror', (e) => console.log(`[pageerror] ${e.message}`));
await page.goto(`${baseURL}/radio.html?session=scenes&renderScale=1&fullDensity=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

const stations = [
  {
    id: 'night-rain', frequency_mhz: 98.6, name: '雨夜书房 FM', subtitle: '', mood_line: '', kind: 'soundscape',
    badge_label: '雨声', scene_url: `${baseURL}/assets/scene-night.png`, suggested_lamp: 'amber',
    default_scene: 'rain_glass', is_favorite: false, is_custom: false, tags: [],
  },
];
const base = {
  locale: 'zh-CN', reduced_motion: false, font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
  playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false,
  station_id: 'night-rain', station_name: '雨夜书房 FM', frequency_mhz: 98.6, now_playing_title: '雨声白噪音与远雷',
  current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。', source_hint: '本地声景合成', lamp_color: 'amber',
  lamp_mode: 'audio', volume: 0.72, pure_glow: false, sidebar_hidden: false, can_back_to_reader: true,
  dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false,
  visual: {
    scene: 'rain_glass', backdrop_mode: 'pure', mood_preset: 'balanced', intensity: 0.68, mist: 0.42,
    refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52,
  },
};
let req = 0;
const send = (command) =>
  page.evaluate(({ command, requestId }) => window.glowRadioReceive({ version: 1, session: 'scenes', request_id: requestId, ...command }), { command, requestId: ++req });

await send({ kind: 'sync_stations', stations });
await send({ kind: 'sync_state', state_rev: 1, state: base });
await send({ kind: 'set_active', active: true });

const telemetry = setInterval(() => {
  void page.evaluate(() => {
    const pkt = new Array(35).fill(0);
    pkt[0] = 0.42; pkt[1] = 0.5; pkt[2] = 0.38; pkt[3] = 0.3; pkt[4] = 0.35; pkt[32] = 0.5; pkt[33] = 1.0; pkt[34] = 1.0;
    for (let i = 8; i < 32; i++) pkt[i] = 0.25 + 0.5 * Math.abs(Math.sin(i * 1.7 + performance.now() / 400));
    window.glowRadioTelemetry?.(pkt);
  }).catch(() => {});
}, 90);

const shots = [
  ['01-rain-glass', 'rain_glass', 'pure'],
  ['02-star-dust', 'dust_particles', 'pure'],
  ['03-cover-mosaic', 'cover_mosaic', 'station'],
  ['04-star-river', 'star_river', 'pure'],
  ['05-eclipse-halo', 'eclipse_halo', 'pure'],
  ['06-neon-drizzle', 'neon_drizzle', 'pure'],
  ['07-prism-flock', 'prism_flock', 'pure'],
  ['08-abyssal-bloom', 'abyssal_bloom', 'pure'],
  ['09-sonic-topography', 'sonic_topography', 'pure'],
  ['09b-vinyl-orbit', 'vinyl_orbit', 'pure'],
  ['09c-tunnel-drum', 'tunnel_drum', 'pure'],
  ['09d-planet', 'planet', 'pure'],
  ['10-hearth-ember', 'hearth_ember', 'pure'],
  ['11-moonlit-caustics', 'moonlit_caustics', 'pure'],
  ['11b-moonlit-station', 'moonlit_caustics', 'station'],
  ['12-pure-glass', 'pure_glass', 'pure'],
  ['13-star-dust-fluid', 'dust_particles', 'fluid'],
  ['13b-star-river-fluid', 'star_river', 'fluid'],
  ['14-star-river-station', 'star_river', 'station'],
];

for (const [name, scene, backdrop] of shots) {
  if (only && !only.some((o) => name.includes(o))) continue;
  await send({
    kind: 'sync_state',
    state_rev: req + 1,
    state: { ...base, visual: { ...base.visual, scene, backdrop_mode: backdrop } },
  });
  await page.waitForTimeout(Number(process.env.SHOT_WAIT ?? 1800));
  await page.screenshot({ path: path.join(outDir, `${name}.png`) });
  const dbg = await page.evaluate(() => window.__glowRadioDebug());
  console.log(name, dbg.scene, dbg.backdropKind, dbg.compileOk && dbg.linkOk ? 'ok' : 'SHADER-FAIL', `scale=${dbg.renderScale}`);
}

clearInterval(telemetry);
await browser.close();
server.kill();
