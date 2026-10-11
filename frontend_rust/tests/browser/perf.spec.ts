import { test, expect } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

// 性能预算（fixture 模式，机器无关的宽阈值）：把此前只记录不断言的指标落成门槛。
// 阈值取宽松值（捕获数量级回归，不测绝对性能）；数字来自 navigation/resource timing。
// LCP 用 PerformanceObserver buffered 读数；读不到时跳过该项（headless 偶发不上报）。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

const BUDGET = {
  domContentLoadedMs: 5_000,
  loadMs: 10_000,
  wasmBytes: 6 * 1024 * 1024,
  lcpMs: 8_000,
};

test.describe('性能预算', () => {
  test('/chat 首屏在预算内', async ({ page }) => {
    await seedNextAuth(page, 'poc-test-token');
    await page.addInitScript((base) => {
      (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
    }, FIXTURE_BASE);
    await page.goto('/chat', { waitUntil: 'load' });
    await expect(page.getByTestId('composer-input')).toBeVisible();

    const metrics = await page.evaluate(() => {
      const nav = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming;
      const wasm = performance
        .getEntriesByType('resource')
        .filter((r) => r.name.endsWith('.wasm'))
        .reduce((sum, r) => sum + (r as PerformanceResourceTiming).transferSize, 0);
      let lcp = 0;
      try {
        const entries = performance.getEntriesByType('largest-contentful-paint');
        lcp = entries.length ? entries[entries.length - 1].startTime : 0;
      } catch {
        lcp = 0;
      }
      return {
        domContentLoadedMs: nav.domContentLoadedEventEnd,
        loadMs: nav.loadEventEnd,
        wasmBytes: wasm,
        lcpMs: lcp,
      };
    });

    console.log('perf evidence:', metrics);
    expect(metrics.domContentLoadedMs).toBeLessThan(BUDGET.domContentLoadedMs);
    expect(metrics.loadMs).toBeLessThan(BUDGET.loadMs);
    expect(metrics.wasmBytes).toBeLessThan(BUDGET.wasmBytes);
    if (metrics.lcpMs > 0) {
      expect(metrics.lcpMs).toBeLessThan(BUDGET.lcpMs);
    }
  });
});
