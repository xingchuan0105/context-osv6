import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

function collectPageErrors(page: Page, allow: RegExp[] = []) {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (message) => {
    if (message.type() !== 'error') return;
    const text = message.text();
    if (/favicon/.test(text)) return;
    if (allow.some((pattern) => pattern.test(text))) return;
    errors.push(`console.error: ${text}`);
  });
  return errors;
}

async function gotoApp(page: Page, path: string) {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, FIXTURE_BASE);
  await page.goto(path, { waitUntil: 'networkidle' });
}

test.describe('E5.5 i18n + responsive', () => {
  test('语言切换：cookie 预设 → English，设置-偏好 → 中文', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await expect(page.getByTestId('new-chat-button')).toHaveText('新对话');
    await expect(page.getByTestId('send-button')).toHaveText('发送');

    // B6：语言切换移至设置-偏好；预置存储与设置页写入同构（存储优先于 cookie）。
    await page.evaluate(() => localStorage.setItem('avrag.ui.locale.v1', 'en'));
    await page.context().addCookies([{ name: 'avrag.ui.locale', value: 'en', url: new URL(page.url()).origin }]);
    await page.reload({ waitUntil: 'networkidle' });

    await expect(page.getByTestId('new-chat-button')).toHaveText('New chat');
    await expect(page.getByTestId('send-button')).toHaveText('Send');
    await expect(page.getByTestId('scope-cap-rag')).toHaveCount(0);
    await expect(page.getByTestId('scope-cap-search')).toHaveAccessibleName('Web search');

    // 通过设置-偏好切回中文，验证设置页切换通道可用。
    await page.goto('/settings?tab=preferences');
    await expect(page.getByTestId('pref-locale')).toBeVisible();
    await page.getByTestId('pref-locale').selectOption('zh-CN');
    await page.goto('/chat');
    await expect(page.getByTestId('new-chat-button')).toHaveText('新对话');
    expect(errors).toEqual([]);
  });

  test('/en/pricing 全英文', async ({ page }) => {
    const errors = collectPageErrors(page, [/Failed to load resource.*404/]);
    await page.goto('/en/pricing', { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('pricing-page')).toBeVisible();
    await expect(page.getByTestId('pricing-page')).toContainText('Choose your plan');
    await expect(page.getByTestId('pricing-page')).toContainText('Monthly');
    await expect(page.getByTestId('pricing-page')).toContainText('Yearly');
    await expect(page.getByTestId('pricing-page')).toContainText('FAQ');
    await expect(page.getByTestId('pricing-page')).not.toContainText('套餐定价');
    await expect(page.getByTestId('pricing-page')).not.toContainText('按月');
    await expect(page.getByTestId('mkt-nav-enter-app')).toHaveText('Open app');
    expect(errors).toEqual([]);
  });

  test('移动视口 chat 抽屉', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    await expect(page.getByTestId('chat-rail-fab')).toBeVisible();
    await page.getByTestId('chat-rail-fab').click();
    await expect(page.getByTestId('session-list')).toBeVisible();
    await expect(page.getByTestId('new-chat-button')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('移动视口项目抽屉旅程', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await page.getByTestId('chat-rail-fab').click();
    await expect(page.getByTestId('session-list')).toBeVisible();
    await expect(page.getByTestId('rail-projects-section')).toBeVisible();
    await expect(page.getByTestId('new-project-button')).toBeVisible();
    await expect(page.getByTestId('project-item').first()).toBeVisible({ timeout: 15_000 });
    await page.getByTestId('projects-section-toggle').click();
    await expect(page.getByTestId('project-item').first()).toBeHidden();
    expect(errors).toEqual([]);
  });
});
