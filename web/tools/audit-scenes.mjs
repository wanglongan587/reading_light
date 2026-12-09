// Dev-only: audit every scene preset against a station image backdrop.
//   node tools/audit-scenes.mjs <outDir> [asset] [backdropMode]
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const outDir = process.argv[2] ?? 'shots/audit';
const asset = process.argv[3] ?? 'scene-prism.png';
const backdrop = process.argv[4] ?? 'station';
await mkdir(outDir, { recursive: true });

const PORT = Number(process.env.SHOT_PORT ?? 4198);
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

const browser = await chromium.launch({
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const VW = Number(process.env.SHOT_W ?? 1900);
const VH = Number(process.env.SHOT_H ?? 950);
const SCENES = [
  'rain_glass',
  'dust_particles',
  'cover_mosaic',
  'star_river',
  'eclipse_halo',
  'neon_drizzle',
  'prism_flock',
  'abyssal_bloom',
  'sonic_topography',
  'vinyl_orbit',
  'tunnel_drum',
  'planet',
  'hearth_ember',
  'moonlit_caustics',
  'pure_glass',
];
const only = process.env.SCENES ? process.env.SCENES.split(',') : SCENES;

const page = await browser.newPage({ viewport: { width: VW, height: VH }, deviceScaleFactor: 1 });
page.setDefaultTimeout(180000);
page.on('pageerror', (e) => console.log(`pageerror ${e.message}`));
page.on('console', (m) => {
  if (m.type() === 'error') console.log(`console.error ${m.text()}`);
});
await page.goto(`${baseURL}/radio.html?session=audit&renderScale=1&fullDensity=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

const station = {
  id: 'deep-space-sleep',
  frequency_mhz: 101.4,
  name: '深空星眠声景',
  subtitle: '',
  mood_line: '',
  kind: 'ambient_synth',
  badge_label: '助眠',
  scene_url: `${baseURL}/assets/${asset}`,
  suggested_lamp: 'amber',
  default_scene: 'planet',
  is_favorite: false,
  is_custom: false,
  tags: [],
};
const state = {
  locale: 'zh-CN',
  reduced_motion: false,
  font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
  playing: true,
  paused: false,
  tuning: false,
  connecting: false,
  fallback_offline: false,
  host_speaking: false,
  station_id: station.id,
  station_name: station.name,
  frequency_mhz: station.frequency_mhz,
  now_playing_title: station.name,
  current_line: '没有急促的鼓点，只有缓慢浮动的星尘和弦，像漂在安静的夜海里。',
  source_hint: '100% 原创合成 · 漂浮星尘与助眠和弦',
  lamp_color: 'amber',
  lamp_mode: 'audio',
  volume: 0.4,
  pure_glow: false,
  sidebar_hidden: false,
  can_back_to_reader: true,
  dim_factor: 1.0,
  visual_slots: [],
  custom_bg_is_video: false,
  visual: {
    scene: 'auto',
    backdrop_mode: backdrop,
    mood_preset: 'balanced',
    intensity: 0.68,
    mist: 0.42,
    refraction: 0.58,
    reactivity: 0.55,
    camera_motion: 0.45,
    glass_opacity: 0.52,
  },
};
let req = 0;
const send = (command) =>
  page.evaluate(
    ({ command, requestId }) => window.glowRadioReceive({ version: 1, session: 'audit', request_id: requestId, ...command }),
    { command, requestId: ++req },
  );
await send({ kind: 'sync_stations', stations: [station] });
await send({ kind: 'sync_state', state_rev: 1, state });
await send({ kind: 'set_active', active: true });
const tel = setInterval(
  () =>
    page
      .evaluate(() => {
        const p = new Array(35).fill(0);
        p[0] = 0.4;
        p[1] = 0.45;
        p[2] = 0.35;
        p[3] = 0.3;
        p[33] = 1;
        p[34] = 1;
        for (let i = 8; i < 32; i++) p[i] = 0.3;
        window.glowRadioTelemetry?.(p);
      })
      .catch(() => {}),
  60,
);
let rev = 1;
for (const scene of only) {
  rev += 1;
  await send({ kind: 'sync_state', state_rev: rev, state: { ...state, visual: { ...state.visual, scene } } });
  await page.waitForTimeout(2200);
  await page.screenshot({ path: path.join(outDir, `${scene}.png`) });
  const dbg = await page.evaluate(() => window.__glowRadioDebug());
  console.log(scene, dbg.scene, dbg.backdropKind, dbg.glError);
}
clearInterval(tel);
await browser.close();
server.kill();
