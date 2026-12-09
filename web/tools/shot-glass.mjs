// Dev-only: zoomed crops of the glass chrome with dispersion ON vs OFF (proves the SVG displacement glass renders).
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const outDir = process.argv[2] ?? 'shots/glass';
const scene = process.argv[3] ?? 'star_river';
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
const VW = Number(process.env.SHOT_W ?? 1600);
const VH = Number(process.env.SHOT_H ?? 900);
const page = await browser.newPage({ viewport: { width: VW, height: VH }, deviceScaleFactor: Number(process.env.SHOT_DPR ?? 1) });
page.setDefaultTimeout(180000);
page.on('pageerror', (e) => console.log(`[pageerror] ${e.message}`));
page.on('console', (m) => {
  if (m.type() === 'error') console.log(`[page:error] ${m.text()}`);
});
await page.goto(`${baseURL}/radio.html?session=glass&renderScale=1&glass=dispersion${process.env.SHOT_FULLDENSITY === '1' ? '&fullDensity=1' : ''}`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

const state = {
  locale: 'zh-CN', reduced_motion: false, font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
  playing: true, paused: false, tuning: false, connecting: false, fallback_offline: false, host_speaking: false,
  station_id: 'night-rain', station_name: '雨夜书房 FM', frequency_mhz: 98.6, now_playing_title: '雨声白噪音与远雷',
  current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。', source_hint: '本地声景合成', lamp_color: 'amber',
  lamp_mode: 'audio', volume: 0.72, pure_glow: false, sidebar_hidden: false, can_back_to_reader: true,
  dim_factor: 1.0, visual_slots: [], custom_bg_is_video: false,
  visual: { scene, backdrop_mode: process.env.SHOT_BACKDROP ?? 'pure', mood_preset: 'balanced', intensity: 0.68, mist: 0.42, refraction: 0.58, reactivity: 0.55, camera_motion: 0.45, glass_opacity: 0.52 },
};
let req = 0;
const send = (command) =>
  page.evaluate(({ command, requestId }) => window.glowRadioReceive({ version: 1, session: 'glass', request_id: requestId, ...command }), { command, requestId: ++req });
await send({
  kind: 'sync_stations',
  stations: [{ id: 'night-rain', frequency_mhz: 98.6, name: '雨夜书房 FM', subtitle: '', mood_line: '', kind: 'soundscape', badge_label: '', scene_url: `${baseURL}/assets/scene-night.png`, suggested_lamp: 'amber', default_scene: 'rain_glass', is_favorite: false, is_custom: false, tags: [] }],
});
await send({ kind: 'sync_state', state_rev: 1, state });
await send({ kind: 'set_active', active: true });
const tel = setInterval(() => {
  void page.evaluate(() => {
    const p = new Array(35).fill(0);
    p[0] = 0.42; p[1] = 0.5; p[2] = 0.38; p[3] = 0.3; p[4] = 0.35; p[32] = 0.5; p[33] = 1; p[34] = 1;
    for (let i = 8; i < 32; i++) p[i] = 0.25 + 0.5 * Math.abs(Math.sin(i * 1.7 + performance.now() / 400));
    window.glowRadioTelemetry?.(p);
  }).catch(() => {});
}, 90);

const support = await page.evaluate(() => ({
  backdropUrl: CSS.supports('backdrop-filter', 'url(#probe)'),
  webkitBackdropUrl: CSS.supports('-webkit-backdrop-filter', 'url(#probe)'),
  rootClass: document.documentElement.className,
  cardFilter: getComputedStyle(document.querySelector('#lyric-card')).backdropFilter,
  glassMode: window.__glowRadioDebug?.(),
}));
console.log('support', JSON.stringify(support));

const crops = {
  card: { x: 440, y: 330, width: 220, height: 150 },
  cardbottom: { x: 440, y: 440, width: 260, height: 150 },
  ribbon: { x: 1150, y: 800, width: 430, height: 100 },
  dock: { x: 1500, y: 230, width: 100, height: 230 },
};
if (process.env.SHOT_FULL === '1') {
  crops.full = { x: 0, y: 0, width: VW, height: VH };
}

const capture = async (tag) => {
  for (const [name, clip] of Object.entries(crops)) {
    await page.screenshot({ path: path.join(outDir, `${tag}-${name}.png`), clip });
  }
};

await page.waitForTimeout(2500);
await capture('dispersion');
// toggle to soft glass through the real control
await page.locator('#btn-fx-console').click();
await page.waitForTimeout(300);
await page.locator('[data-glass="soft"]').click();
await page.locator('#btn-close-fx').click();
await page.waitForTimeout(1200);
await capture('soft');
clearInterval(tel);
await browser.close();
server.kill();
console.log('saved', outDir);
