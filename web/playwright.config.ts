import { defineConfig } from '@playwright/test';

const rawPort = process.env.GLOW_E2E_PORT?.trim();
const port = rawPort ? Number(rawPort) : 4178;
if (!Number.isInteger(port) || port <= 0 || port > 65535) {
  throw new Error(`Invalid GLOW_E2E_PORT: ${process.env.GLOW_E2E_PORT}`);
}
const baseURL = `http://127.0.0.1:${port}`;
const chromiumPath = process.env.PW_CHROMIUM_PATH?.trim();

function launchWithArgs(args: string[] = []) {
  return chromiumPath
    ? { executablePath: chromiumPath, args }
    : args.length > 0
      ? { args }
      : {};
}

export default defineConfig({
  testDir: 'tests',
  timeout: 30000,
  fullyParallel: false,
  workers: 1,
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? 'github' : 'list',
  // Visual baselines live under web/tests/__screenshots__/<project>/<name>-<platform>.png so a
  // baseline is only ever compared against the platform that produced it.
  snapshotPathTemplate: '{testDir}/__screenshots__/{projectName}/{arg}-{platform}{ext}',
  use: {
    channel: chromiumPath ? undefined : process.env.PLAYWRIGHT_CHANNEL || undefined,
    launchOptions: launchWithArgs(),
    baseURL,
    viewport: { width: 900, height: 680 },
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
    video: 'retain-on-failure',
  },
  projects: [
    {
      name: 'reader',
      testMatch: /reader\.spec\.ts/,
      // 60 s: the reopen/resize cases render several chapter iframes with the embedded 27.8 MB
      // fonts served over HTTP by the test server (the desktop shell serves the same bytes from
      // memory), which pushed the slowest case to ~29.5 s against the old 30 s budget.
      timeout: 60000,
      use: {
        launchOptions: launchWithArgs(),
      },
    },
    {
      name: 'radio-webgl',
      testMatch: /radio\.spec\.ts/,
      timeout: 300000, // software GL on a loaded machine needs more than 2 minutes for the full 4-scene walk
      use: {
        viewport: { width: 1280, height: 800 },
        launchOptions: launchWithArgs([
          '--use-gl=angle',
          '--use-angle=swiftshader',
          '--enable-webgl',
          '--enable-unsafe-swiftshader',
          '--ignore-gpu-blocklist',
        ]),
      },
    },
    {
      name: 'radio-fallback',
      testMatch: /radio-fallback\.spec\.ts/,
      timeout: 60000,
      use: {
        viewport: { width: 1280, height: 800 },
        launchOptions: launchWithArgs(['--disable-webgl', '--disable-webgl2']),
      },
    },
    {
      // Per-lane specs written as web/tests/<lane>.lane.spec.ts. Software GL is enabled so a lane
      // spec can exercise either the reading surface or the radio stage.
      name: 'lane',
      testMatch: /\.lane\.spec\.ts$/,
      timeout: 180000,
      use: {
        viewport: { width: 1280, height: 800 },
        launchOptions: launchWithArgs([
          '--use-gl=angle',
          '--use-angle=swiftshader',
          '--enable-webgl',
          '--enable-unsafe-swiftshader',
          '--ignore-gpu-blocklist',
        ]),
      },
    },
    {
      // axe-core WCAG gate over the reading surface and the radio page (see tests/a11y.spec.ts).
      name: 'a11y',
      testMatch: /a11y\.spec\.ts/,
      timeout: 90000,
      use: {
        viewport: { width: 1280, height: 800 },
        launchOptions: launchWithArgs([
          '--use-gl=angle',
          '--use-angle=swiftshader',
          '--enable-webgl',
          '--enable-unsafe-swiftshader',
          '--ignore-gpu-blocklist',
        ]),
      },
    },
    {
      // Screenshot baselines under web/tests/__screenshots__ (see tests/visual.spec.ts).
      // Viewport, deviceScaleFactor and the software-GL flags are pinned so a baseline only
      // compares against the same rendering environment that produced it.
      name: 'visual',
      testMatch: /visual\.spec\.ts/,
      timeout: 180000,
      use: {
        viewport: { width: 1024, height: 720 },
        deviceScaleFactor: 1,
        launchOptions: launchWithArgs([
          '--use-gl=angle',
          '--use-angle=swiftshader',
          '--enable-webgl',
          '--enable-unsafe-swiftshader',
          '--ignore-gpu-blocklist',
        ]),
      },
    },
  ],
  webServer: {
    command: 'node test-server.mjs',
    url: `${baseURL}/index.html`,
    reuseExistingServer: false,
    env: {
      GLOW_E2E_PORT: String(port),
    },
  },
});
