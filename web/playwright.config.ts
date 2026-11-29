import { defineConfig } from '@playwright/test';

const rawPort = process.env.GLOW_E2E_PORT?.trim();
const port = rawPort ? Number(rawPort) : 4178;
if (!Number.isInteger(port) || port <= 0 || port > 65535) {
  throw new Error(`Invalid GLOW_E2E_PORT: ${process.env.GLOW_E2E_PORT}`);
}
const baseURL = `http://127.0.0.1:${port}`;
const chromiumPath = process.env.PW_CHROMIUM_PATH?.trim();

export default defineConfig({
  testDir: 'tests',
  timeout: 30000,
  fullyParallel: false,
  workers: 1,
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? 'github' : 'list',
  use: {
    channel: chromiumPath ? undefined : process.env.PLAYWRIGHT_CHANNEL || undefined,
    launchOptions: chromiumPath ? { executablePath: chromiumPath } : {},
    baseURL,
    viewport: { width: 900, height: 680 },
    screenshot: 'only-on-failure',
    trace: 'retain-on-failure',
    video: 'retain-on-failure',
  },
  webServer: {
    command: 'node test-server.mjs',
    url: `${baseURL}/index.html`,
    reuseExistingServer: false,
    env: {
      GLOW_E2E_PORT: String(port),
    },
  },
});
