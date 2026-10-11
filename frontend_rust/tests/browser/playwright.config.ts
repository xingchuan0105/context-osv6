import { defineConfig } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const frontendRustRoot = join(here, '..', '..');

// 端口：web-server 3200（SSR + hydrate 产物），fixture SSE 3201
const WEB_PORT = Number(process.env.POC_WEB_PORT || 3200);
const FIXTURE_PORT = Number(process.env.POC_FIXTURE_PORT || 3201);
const WEB_BASE = `http://127.0.0.1:${WEB_PORT}`;
const FIXTURE_BASE = `http://127.0.0.1:${FIXTURE_PORT}`;

const CI = Boolean(process.env.CI);

export default defineConfig({
  testDir: '.',
  testMatch: '**/*.spec.ts',
  testIgnore: [
    'real-journey.spec.ts',
    'chat-live-smoke.spec.ts',
    'gate0-perf.spec.ts',
    'g5-live-smoke.spec.ts',
    'g5-screenshots.spec.ts',
  ],
  timeout: 120_000,
  // CI 上两次重试挡瞬时抖动；本地保持 0 让真回归立刻显形。
  retries: CI ? 2 : 0,
  // fixture 侧用例天然隔离（context 独立），CI 可并行；本地串行便于读输出。
  workers: CI ? 4 : 1,
  reporter: CI ? [['list'], ['html', { open: 'never' }]] : [['list']],
  use: {
    baseURL: WEB_BASE,
    headless: true,
    actionTimeout: 15_000,
    navigationTimeout: 30_000,
    // 首重试留 trace，失败留截图/视频——CI 工件按 7–14 天留存策略上传。
    trace: 'on-first-retry',
    screenshot: 'only-on-failure',
    video: 'retain-on-failure',
  },
  // 默认 chromium；BROWSERS=all 时 CI 追加 firefox/webkit。
  projects: [
    { name: 'chromium', use: { browserName: 'chromium' } },
    ...(process.env.BROWSERS === 'all'
      ? [
          { name: 'firefox', use: { browserName: 'firefox' as const } },
          { name: 'webkit', use: { browserName: 'webkit' as const } },
        ]
      : []),
  ],
  webServer: [
    {
      command: `node fixture-sse-server.mjs`,
      cwd: here,
      url: `${FIXTURE_BASE}/admin/state`,
      reuseExistingServer: true,
      env: { ...process.env, FIXTURE_PORT: String(FIXTURE_PORT) },
      timeout: 15_000,
    },
    {
      // 前置条件：已执行 `cargo leptos build`（产出 target/debug/web-server
      // 与 target/site/pkg 的 wasm 包）。直接跑二进制避免在测试内重复编译。
      command: join(frontendRustRoot, 'target', 'debug', 'web-server'),
      cwd: frontendRustRoot,
      url: `${WEB_BASE}/healthz`,
      reuseExistingServer: true,
      env: {
        ...process.env,
        LEPTOS_SITE_ADDR: `127.0.0.1:${WEB_PORT}`,
        LEPTOS_SITE_ROOT: join(frontendRustRoot, 'target', 'site'),
        LEPTOS_HASH_FILES: 'true',
      },
      timeout: 30_000,
    },
  ],
});
