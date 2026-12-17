// Dev-only: measure the reader `open` path (command -> `opened` event) for a real book.
//   node tools/open-perf.mjs [bookPath] [runs]
// Env: PROBE_PORT (default 4199), PROBE_WAIT_LOCATIONS=0 to skip the locations wait
import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';

const repoRoot = path.resolve(import.meta.dirname, '../..');
const book = path.resolve(repoRoot, process.argv[2] ?? 'target/fixtures/hundred-years.epub');
const runs = Number(process.argv[3] ?? 3);
const PORT = Number(process.env.PROBE_PORT ?? 4199);
const waitLocations = process.env.PROBE_WAIT_LOCATIONS !== '0';
const baseURL = `http://127.0.0.1:${PORT}`;
const server = spawn(process.execPath, ['test-server.mjs'], {
  cwd: path.resolve(import.meta.dirname, '..'),
  env: { ...process.env, GLOW_E2E_PORT: String(PORT), GLOW_TEST_BOOK: book },
  stdio: 'ignore',
});
for (let i = 0; i < 80; i++) {
  try {
    const r = await fetch(`${baseURL}/index.html`);
    if (r.ok) break;
  } catch {}
  await new Promise((r) => setTimeout(r, 250));
}
const browser = await chromium.launch();
const theme = {
  paper: '#FAF6EA', text: '#353E35', accent: '#536A49', font: 'serif', font_size: 20,
  line_height: 1.9, width: 720, reduced_motion: true,
};
const results = [];
for (let i = 0; i < runs; i++) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  page.on('crash', () => console.log('PAGE CRASHED'));
  await page.goto(`${baseURL}/index.html?session=perf`);
  await page.waitForFunction(() => (window).__events?.some((e) => e.kind === 'ready'));
  const measured = await page.evaluate(async ({ t, waitLocations }) => {
    const events = (window).__events ?? [];
    const t0 = performance.now();
    (window).glowReceive({ version: 1, session: 'perf', request_id: 1, kind: 'open', url: '/external.epub', theme: t, mode: 'scrolled' });
    while (performance.now() - t0 < 120000) {
      await new Promise((r) => setTimeout(r, 4));
      if (events.some((e) => e.kind === 'opened' || e.kind === 'error')) break;
    }
    const openMs = +(performance.now() - t0).toFixed(1);
    if (waitLocations) {
      const t1 = performance.now();
      while (performance.now() - t1 < 90000) {
        await new Promise((r) => setTimeout(r, 20));
        const loc = events.filter((e) => e.kind === 'location').at(-1);
        if (loc && typeof loc.progress === 'number' && loc.progress > 0) break;
      }
    }
    return {
      open_ms: openMs,
      total_ms: +(performance.now() - t0).toFixed(1),
      phases: (window).__glowPhases ?? [],
      error: events.find((e) => e.kind === 'error') ?? null,
      toc: events.find((e) => e.kind === 'toc')?.entries?.length ?? 0,
      kinds: [...new Set(events.map((e) => e.kind))],
    };
  }, { t: theme, waitLocations });
  results.push(measured);
  console.log(`run ${i} open=${measured.open_ms}ms total=${measured.total_ms}ms toc=${measured.toc} phases=${JSON.stringify(measured.phases.map((p) => `${p.label}@${p.at}`))}${measured.error ? ` ERROR=${JSON.stringify(measured.error)}` : ''}`);
  await page.close();
}
const avg = (k) => +(results.reduce((a, r) => a + r[k], 0) / results.length).toFixed(1);
console.log(`AVG open_ms=${avg('open_ms')} total_ms=${avg('total_ms')}`);
await browser.close();
server.kill();
