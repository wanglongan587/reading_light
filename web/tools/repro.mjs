// Dev-only: reproduce the reported radio stage issues (station backdrop + auto scene) and
// capture full-page screenshots for visual review.
//   node tools/repro.mjs <outDir> [caseName ...]
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir } from 'node:fs/promises';
import path from 'node:path';

const outDir = process.argv[2] ?? 'shots/repro';
const only = process.argv.slice(3);
await mkdir(outDir, { recursive: true });

const PORT = Number(process.env.SHOT_PORT ?? 4199);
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

const station = (id, name, mhz, asset, defaultScene, line) => ({
  id,
  frequency_mhz: mhz,
  name,
  subtitle: '',
  mood_line: '',
  kind: 'ambient_synth',
  badge_label: '助眠',
  scene_url: `${baseURL}/assets/${asset}`,
  suggested_lamp: 'amber',
  default_scene: defaultScene,
  is_favorite: false,
  is_custom: false,
  tags: [],
  line,
});

const CASES = [
  {
    key: 'deep-space-planet',
    station: station('deep-space-sleep', '深空星眠声景', 101.4, 'scene-prism.png', 'planet'),
    line: '没有急促的鼓点，只有缓慢浮动的星尘和弦，像漂在安静的夜海里。',
    backdrop: 'station',
    scene: 'auto',
  },
  {
    key: 'midnight-hearth',
    station: station('midnight-jazz', '午夜壁炉微光', 91.2, 'scene-lantern.png', 'hearth_ember'),
    line: '昏黄台灯下，听壁炉里柴火轻轻作响，慢慢把紧绷放下。',
    backdrop: 'station',
    scene: 'auto',
  },
  {
    key: 'deep-space-pure',
    station: station('deep-space-sleep', '深空星眠声景', 101.4, 'scene-prism.png', 'planet'),
    line: '没有急促的鼓点，只有缓慢浮动的星尘和弦，像漂在安静的夜海里。',
    backdrop: 'pure',
    scene: 'auto',
  },
];

for (const c of CASES) {
  if (only.length && !only.includes(c.key)) continue;
  const page = await browser.newPage({ viewport: { width: VW, height: VH }, deviceScaleFactor: 1 });
  page.setDefaultTimeout(180000);
  page.on('pageerror', (e) => console.log(`[${c.key}] pageerror ${e.message}`));
  page.on('console', (m) => {
    if (m.type() === 'error') console.log(`[${c.key}] console.error ${m.text()}`);
  });
  await page.goto(`${baseURL}/radio.html?session=${c.key}&renderScale=1&fullDensity=1`);
  await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');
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
    station_id: c.station.id,
    station_name: c.station.name,
    frequency_mhz: c.station.frequency_mhz,
    now_playing_title: c.station.name,
    current_line: c.line,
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
      scene: c.scene,
      backdrop_mode: c.backdrop,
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
      ({ command, requestId, session }) =>
        window.glowRadioReceive({ version: 1, session, request_id: requestId, ...command }),
      { command, requestId: ++req, session: c.key },
    );
  await send({ kind: 'sync_stations', stations: [c.station] });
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
  await page.waitForTimeout(2600);
  await page.screenshot({ path: path.join(outDir, `${c.key}.png`) });
  const dbg = await page.evaluate(() => window.__glowRadioDebug());
  console.log(c.key, JSON.stringify(dbg));
  clearInterval(tel);
  await page.close();
}

await browser.close();
server.kill();
