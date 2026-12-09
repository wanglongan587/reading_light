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
      timeout: 30000,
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
