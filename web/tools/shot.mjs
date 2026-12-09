// Dev-only visual capture harness for the Radio stage (not part of the shipped bundle).
// Usage: node tools/shot.mjs [outDir] [--url=...] [--w=1600 --h=900] [--wait=2500]
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const args = process.argv.slice(2);
const outDir = args.find((a) => !a.startsWith('--')) ?? 'shots';
const opt = Object.fromEntries(
  args.filter((a) => a.startsWith('--')).map((a) => {
    const [k, ...v] = a.slice(2).split('=');
    return [k, v.join('=') || 'true'];
  }),
);
const PORT = Number(opt.port ?? 4188);
const W = Number(opt.w ?? 1600);
const H = Number(opt.h ?? 900);
const WAIT = Number(opt.wait ?? 2500);
const baseURL = `http://127.0.0.1:${PORT}`;

await mkdir(outDir, { recursive: true });

const server = spawn(process.execPath, ['test-server.mjs'], {
  cwd: path.resolve(import.meta.dirname, '..'),
  env: { ...process.env, GLOW_E2E_PORT: String(PORT) },
  stdio: ['ignore', 'pipe', 'pipe'],
});
server.stderr.on('data', (d) => process.stderr.write(`[server] ${d}`));

async function waitForServer() {
  for (let i = 0; i < 80; i++) {
    try {
      const r = await fetch(`${baseURL}/index.html`);
      if (r.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error('test server did not start');
}

await waitForServer();

const browser = await chromium.launch({
  args: opt.fallback
    ? ['--disable-webgl', '--disable-webgl2']
    : ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const page = await browser.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: 1 });
page.on('console', (m) => {
  if (m.type() === 'error' || m.type() === 'warning') console.log(`[page:${m.type()}] ${m.text()}`);
});
page.on('pageerror', (e) => console.log(`[pageerror] ${e.message}`));

await page.goto(`${baseURL}/radio.html?session=shot&renderScale=1`);
await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');

const stations = [
  {
    id: 'night-rain',
    frequency_mhz: 98.6,
    name: '雨夜书房 FM',
    subtitle: '窗外细雨与台灯暖光',
    mood_line: '窗外雨声细密，桌灯刚好照亮手边那一页。',
    kind: 'soundscape',
    badge_label: '雨声',
    scene_url: `${baseURL}/assets/scene-night.png`,
    suggested_lamp: 'amber',
    default_scene: 'rain_glass',
    is_favorite: false,
    is_custom: false,
    tags: ['雨声', '深夜'],
  },
  {
    id: 'lantern-dust',
    frequency_mhz: 102.4,
    name: '灯笼巷夜话',
    subtitle: '旧木桌与微尘浮光',
    mood_line: '老街转角的灯笼晃着光，空气里有纸墨气味。',
    kind: 'soundscape',
    badge_label: '夜话',
    scene_url: `${baseURL}/assets/scene-lantern.png`,
    suggested_lamp: 'ember',
    default_scene: 'dust_particles',
    is_favorite: true,
    is_custom: false,
    tags: ['微尘', '静读'],
  },
];

const baseState = {
  locale: 'zh-CN',
  reduced_motion: false,
  font_family: '"LXGW WenKai", "Microsoft YaHei UI", sans-serif',
  playing: true,
  paused: false,
  tuning: false,
  connecting: false,
  fallback_offline: false,
  host_speaking: false,
  station_id: 'night-rain',
  station_name: '雨夜书房 FM',
  frequency_mhz: 98.6,
  now_playing_title: '雨声白噪音与远雷',
  current_line: '窗外雨声细密，桌灯刚好照亮手边那一页。',
  source_hint: '本地声景合成',
  lamp_color: 'amber',
  lamp_mode: 'audio',
  volume: 0.72,
  pure_glow: false,
  sidebar_hidden: false,
  can_back_to_reader: true,
  dim_factor: 1.0,
  visual: {
    scene: 'rain_glass',
    backdrop_mode: 'fluid',
    mood_preset: 'balanced',
    intensity: 0.68,
    mist: 0.42,
    refraction: 0.58,
    reactivity: 0.55,
    camera_motion: 0.45,
    glass_opacity: 0.52,
  },
  visual_slots: [],
  custom_bg_is_video: false,
};

let req = 0;
const send = async (command) => {
  await page.evaluate(
    ({ command, session, requestId }) => window.glowRadioReceive({ version: 1, session, request_id: requestId, ...command }),
    { command, session: 'shot', requestId: ++req },
  );
};

await send({ kind: 'sync_stations', stations });
await send({ kind: 'sync_state', state_rev: 1, state: baseState });
await send({ kind: 'set_active', active: true });

const feedTelemetry = async (level = 0.35) => {
  await page.evaluate((lvl) => {
    const pkt = new Array(35).fill(0);
    pkt[0] = lvl;
    pkt[1] = lvl * 0.9;
    pkt[2] = lvl * 0.8;
    pkt[3] = lvl * 0.6;
    pkt[32] = 0.5;
    pkt[33] = 1.0;
    pkt[34] = 1.0;
    for (let i = 8; i < 32; i++) pkt[i] = lvl;
    window.glowRadioTelemetry?.(pkt);
  }, level);
};

const telemetryTimer = setInterval(() => void feedTelemetry(0.3), 60);

const snap = async (name, wait = WAIT) => {
  await page.waitForTimeout(wait);
  const file = path.join(outDir, `${name}.png`);
  await page.screenshot({ path: file });
  const dbg = await page.evaluate(() => window.__glowRadioDebug?.());
  console.log(`saved ${file}`, JSON.stringify(dbg));
};

// 1. default fluid backdrop
await snap('01-fluid-default', 1500);

// 2. station artwork backdrop
await send({
  kind: 'sync_state',
  state_rev: 2,
  state: { ...baseState, visual: { ...baseState.visual, backdrop_mode: 'station' } },
});
await snap('02-station', 1500);

// 3. high rain / high fog
await send({
  kind: 'sync_state',
  state_rev: 3,
  state: { ...baseState, visual: { ...baseState.visual, backdrop_mode: 'station', intensity: 1.0, mist: 0.8, refraction: 0.8 } },
});
await snap('03-heavy', 1500);

// 4. clean glass (no fog, light rain)
await send({
  kind: 'sync_state',
  state_rev: 4,
  state: { ...baseState, visual: { ...baseState.visual, backdrop_mode: 'station', intensity: 0.35, mist: 0.05, refraction: 0.58 } },
});
await snap('04-light', 1500);

// 5. fx console open
await page.locator('#btn-fx-console').click();
await snap('05-console', 700);
await page.locator('#btn-close-fx').click();

// 6-8. other lamp tones on the default fluid
for (const [idx, color] of [[6, 'starry'], [7, 'ember'], [8, 'rose']]) {
  await send({
    kind: 'sync_state',
    state_rev: idx,
    state: { ...baseState, lamp_color: color },
  });
  await snap(`0${idx}-fluid-${color}`, 900);
}

// 9. custom image backdrop
await send({
  kind: 'sync_state',
  state_rev: 9,
  state: {
    ...baseState,
    custom_bg_url: `${baseURL}/custom-bg/mock.png`,
    visual: { ...baseState.visual, backdrop_mode: 'custom' },
  },
});
await snap('09-custom-image', 1200);

// 10. custom MP4 video backdrop
await send({
  kind: 'sync_state',
  state_rev: 10,
  state: {
    ...baseState,
    custom_bg_url: `${baseURL}/custom-bg/mock.mp4`,
    custom_bg_is_video: true,
    visual: { ...baseState.visual, backdrop_mode: 'custom' },
  },
});
await snap('10-custom-video', 1500);

// 11. wipe the fog with a pointer stroke on the station artwork
await send({
  kind: 'sync_state',
  state_rev: 11,
  state: { ...baseState, visual: { ...baseState.visual, backdrop_mode: 'station', mist: 0.8 } },
});
await page.waitForTimeout(600);
await page.mouse.move(260, 620);
await page.mouse.down();
for (let i = 1; i <= 24; i++) {
  await page.mouse.move(260 + i * 34, 620 - Math.sin(i / 4) * 150, { steps: 2 });
  await page.waitForTimeout(25);
}
await page.mouse.up();
await snap('11-wipe', 120);

// 12. pure glow (no lyric card)
await send({
  kind: 'sync_state',
  state_rev: 12,
  state: { ...baseState, pure_glow: true },
});
await snap('12-pure-glow', 900);

clearInterval(telemetryTimer);
await browser.close();
server.kill();
