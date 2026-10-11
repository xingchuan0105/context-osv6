import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

// 视觉回归：对稳定页面比对基线截图。首次/有意更新时跑 --update-snapshots。
// 只覆盖静态壳层（landing/login/chat 空态/设置弹层）；会话流等动态内容不进基线。
// animations:disabled + 固定视口/语言 保证可复现。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

const SHOT = { animations: 'disabled' as const, maxDiffPixelRatio: 0.02 };

async function lockLocale(page: Page) {
  await page.addInitScript(() => {
    window.localStorage.setItem('avrag.ui.locale.v1', 'zh-CN');
    window.localStorage.setItem('avrag.ui.theme.v1', 'light');
  });
}

test.describe('视觉基线', () => {
  test.beforeEach(async ({ page }) => {
    await lockLocale(page);
    await page.setViewportSize({ width: 1280, height: 900 });
  });

  test('/ 公开首页', async ({ page }) => {
    await page.goto('/', { waitUntil: 'networkidle' });
    await expect(page).toHaveScreenshot('home.png', SHOT);
  });

  test('/login 登录页', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'networkidle' });
    await expect(page.getByTestId('login-submit')).toBeVisible();
    await expect(page).toHaveScreenshot('login.png', SHOT);
  });

  test('/chat 空态壳', async ({ page }) => {
    await seedNextAuth(page, 'poc-test-token');
    await page.addInitScript((base) => {
      (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
    }, FIXTURE_BASE);
    await page.goto('/chat', { waitUntil: 'networkidle' });
    await expect(page.getByTestId('composer-input')).toBeVisible();
    await expect(page).toHaveScreenshot('chat-empty.png', SHOT);
  });
});
