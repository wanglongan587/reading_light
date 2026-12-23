// 静止态 0 FPS 只读探针：量「转场结束、无输入后 N 秒内，页面自己申请了多少帧」。
//
// 为什么是只读的：DESIGN.md §6.1 / §6.3 要求静止态严格 0 FPS，而 R-06 又禁止「用计数器代替实际帧」。
// 本探针不替页面申请任何帧——它只在页面**自己**调用 requestAnimationFrame / setTimeout / setInterval 时记账，
// 再加上浏览器侧的只读指标（LoAF 长动画帧条目、CDP Performance 计数），量完就退出。
// 「计数器 ≠ 实际帧」仍然成立：本探针给的是「怎么量」的方法与一条可复跑的基线，不代替人工看静止画面。
//
// 测量窗口内不做任何页面交互（不用 waitForFunction / expect.poll，它们默认按 rAF 轮询，会自己产帧）：
// 窗口起点读一次计数 → Node 侧 sleep → 终点再读一次，只比较增量。
//
// 退出码：0 = 窗口内 rAF 申请增量与 LoAF 条目增量都是 0；1 = 有增量（静止态在产帧）；2 = 探针自身失败。
//
// 用法：node web/tools/idle-frames.mjs [--page reader|radio] [--url <url>] [--seconds 10] [--settle 3000] [--port 4188] [--json]
//   reader（默认）：打开 /index.html 并用 glowReceive 打开 /book.epub（需要 target/fixtures，先跑 `task fixtures`）
//   radio：打开 /radio.html 且不注入 active 状态（停放态；DESIGN §6.3 的「前台暂停呼吸」是唯一例外，不在此测）
//   --url：直接量任意页面，不发任何桥接指令

import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import path from 'node:path';

const WEB_ROOT = path.resolve(import.meta.dirname, '..');

function parseArgs(argv) {
  const options = { page: 'reader', url: null, seconds: 10, settle: 3000, port: 4188, json: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    const next = () => {
      const value = argv[i + 1];
      if (!value) throw new Error(`${arg} 需要一个参数`);
      i += 1;
      return value;
    };
    if (arg === '--json') options.json = true;
    else if (arg === '--page') options.page = next();
    else if (arg === '--url') options.url = next();
    else if (arg === '--seconds') options.seconds = Number(next());
    else if (arg === '--settle') options.settle = Number(next());
    else if (arg === '--port') options.port = Number(next());
    else throw new Error(`未知参数：${arg}`);
  }
  if (!['reader', 'radio'].includes(options.page)) throw new Error(`--page 只支持 reader / radio：${options.page}`);
  if (!Number.isFinite(options.seconds) || options.seconds <= 0) throw new Error('--seconds 必须是正数');
  if (!Number.isFinite(options.settle) || options.settle < 0) throw new Error('--settle 必须是非负数');
  if (!Number.isInteger(options.port) || options.port <= 0 || options.port > 65535) throw new Error('--port 非法');
  return options;
}

/** 注入页面的记账器：只包一层计数，不申请帧、不改行为。 */
function installProbe() {
  const probe = { rafRequests: 0, timeouts: 0, intervals: 0, loaf: 0, loafSupported: false };
  window.__idleProbe = probe;

  const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (callback) => {
    probe.rafRequests += 1;
    return raf(callback);
  };
  const setTimeoutNative = window.setTimeout.bind(window);
  window.setTimeout = (handler, timeout, ...rest) => {
    probe.timeouts += 1;
    return setTimeoutNative(handler, timeout, ...rest);
  };
  const setIntervalNative = window.setInterval.bind(window);
  window.setInterval = (handler, timeout, ...rest) => {
    probe.intervals += 1;
    return setIntervalNative(handler, timeout, ...rest);
  };

  try {
    new PerformanceObserver((list) => {
      probe.loaf += list.getEntries().length;
    }).observe({ type: 'long-animation-frame', buffered: false });
    probe.loafSupported = true;
  } catch {
    probe.loafSupported = false; // 运行时不支持 LoAF：只报不判
  }
}

async function readCounters(page, cdp) {
  const pageCounters = await page.evaluate(() => {
    const probe = window.__idleProbe ?? null;
    const radio = typeof window.__glowRadioDebug === 'function' ? window.__glowRadioDebug() : null;
    return {
      rafRequests: probe?.rafRequests ?? null,
      timeouts: probe?.timeouts ?? null,
      intervals: probe?.intervals ?? null,
      loaf: probe?.loaf ?? null,
      loafSupported: probe?.loafSupported ?? false,
      radioRafCount: radio?.rafCount ?? null,
      hidden: document.hidden,
    };
  });
  const { metrics } = await cdp.send('Performance.getMetrics');
  const picked = Object.fromEntries(
    metrics
      .filter((metric) => ['LayoutCount', 'RecalcStyleCount', 'LayoutDuration', 'RecalcStyleDuration', 'ScriptDuration', 'TaskDuration'].includes(metric.name))
      .map((metric) => [metric.name, metric.value]),
  );
  return { ...pageCounters, metrics: picked };
}

function diff(before, after) {
  const delta = {};
  for (const key of ['rafRequests', 'timeouts', 'intervals', 'loaf', 'radioRafCount']) {
    if (before[key] === null || after[key] === null) {
      delta[key] = null;
      continue;
    }
    delta[key] = after[key] - before[key];
  }
  delta.metrics = {};
  for (const key of Object.keys(after.metrics)) {
    delta.metrics[key] = +(after.metrics[key] - (before.metrics[key] ?? 0)).toFixed(4);
  }
  return delta;
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const baseURL = `http://127.0.0.1:${options.port}`;
  const target = options.url ?? (options.page === 'reader' ? `${baseURL}/index.html?session=idle` : `${baseURL}/radio.html?session=idle`);

  let server = null;
  if (!options.url) {
    server = spawn(process.execPath, ['test-server.mjs'], {
      cwd: WEB_ROOT,
      env: { ...process.env, GLOW_E2E_PORT: String(options.port) },
      stdio: 'ignore',
    });
    let ready = false;
    for (let i = 0; i < 80 && !ready; i += 1) {
      try {
        const response = await fetch(`${baseURL}/index.html`);
        ready = response.ok;
      } catch {
        await new Promise((resolve) => setTimeout(resolve, 250));
      }
    }
    if (!ready) throw new Error(`测试服务器未就绪：${baseURL}`);
  }

  const executablePath = process.env.PW_CHROMIUM_PATH?.trim() || undefined;
  const launchArgs = options.page === 'radio' && !options.url
    ? ['--use-gl=angle', '--use-angle=swiftshader', '--enable-webgl', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
    : [];
  const browser = await chromium.launch({ executablePath, args: launchArgs });
  try {
    const context = await browser.newContext({ viewport: { width: 1024, height: 720 } });
    await context.addInitScript(installProbe);
    const page = await context.newPage();
    await page.goto(target);

    if (!options.url && options.page === 'reader') {
      await page.waitForFunction(() => (window.__events ?? []).some((event) => event.kind === 'ready'));
      await page.evaluate(() => {
        window.glowReceive({
          version: 1,
          session: 'idle',
          request_id: 1,
          kind: 'open',
          url: '/book.epub',
          theme: { paper: '#FAF6EA', text: '#353E35', accent: '#536A49', font: 'serif', font_size: 20, line_height: 1.9, width: 720, reduced_motion: false },
          mode: 'scrolled',
        });
      });
      await page.waitForFunction(() => (window.__events ?? []).some((event) => event.kind === 'opened'));
    } else if (!options.url) {
      await page.waitForFunction(() => typeof window.glowRadioReceive === 'function');
    }

    // 转场与字体加载收口：这段等待里页面可以产帧，计数从窗口起点才清零比较。
    await new Promise((resolve) => setTimeout(resolve, options.settle));

    const cdp = await context.newCDPSession(page);
    await cdp.send('Performance.enable');
    const before = await readCounters(page, cdp);
    // 测量窗口：Node 侧 sleep，期间不向页面发任何指令（waitForFunction / expect.poll 会按 rAF 轮询）。
    await new Promise((resolve) => setTimeout(resolve, options.seconds * 1000));
    const after = await readCounters(page, cdp);
    const delta = diff(before, after);

    const report = {
      target,
      page: options.url ? 'custom' : options.page,
      seconds: options.seconds,
      settleMs: options.settle,
      loafSupported: after.loafSupported,
      hidden: after.hidden,
      before,
      after,
      delta,
    };

    const framesRequested = (delta.rafRequests ?? 0) + (delta.radioRafCount ?? 0);
    const loafEntries = delta.loaf ?? 0;
    const verdict = framesRequested === 0 && loafEntries === 0 ? 'idle' : 'producing-frames';

    if (options.json) {
      console.log(JSON.stringify({ ...report, verdict }, null, 2));
    } else {
      console.log(
        `[idle-frames] ${target} · 静止 ${options.seconds}s（收口 ${options.settle}ms）· 页面隐藏=${after.hidden} · LoAF 支持=${after.loafSupported}`,
      );
      console.log(
        `[idle-frames] rAF 申请 ${before.rafRequests} → ${after.rafRequests}（Δ ${delta.rafRequests}）；` +
          `电台 rafCount Δ ${delta.radioRafCount ?? 'n/a'}；LoAF 条目 Δ ${delta.loaf}；` +
          `setTimeout Δ ${delta.timeouts}；setInterval Δ ${delta.intervals}`,
      );
      console.log(`[idle-frames] CDP 增量 ${JSON.stringify(delta.metrics)}`);
      console.log(`[idle-frames] 判定：${verdict === 'idle' ? '静止态零帧申请（OK）' : '静止态仍在申请帧（FAIL）'}`);
    }

    process.exitCode = verdict === 'idle' ? 0 : 1;
  } finally {
    await browser.close();
    if (server) server.kill();
  }
}

try {
  await main();
} catch (error) {
  console.error(`[idle-frames] 探针失败：${error.message}`);
  process.exit(2);
}
