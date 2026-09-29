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

async function gotoApp(page: Page, path: string, token = 'poc-test-token', apiBase = FIXTURE_BASE) {
  if (token) {
    await seedNextAuth(page, token);
  }
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, apiBase);
  await page.goto(path, { waitUntil: 'networkidle' });
}

test.describe('G5 PRODUCT_IA §1 旅程（fixture）', () => {
  test.beforeEach(async ({ request }) => {
    await request.post(`${FIXTURE_BASE}/admin/reset`);
  });

  test('J0 无库直聊含本轮附件', async ({ page, request }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat', 'poc-test-token', `${FIXTURE_BASE}/case/files`);
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    await expect(page.getByTestId('chat-hero')).toBeVisible();
    await page.route('**/chat/attachments/parse?*', route => route.fulfill({json:{filename:'notes.txt', mime_type:'text/plain', text:'hello'}}));
    const fileInput = page.getByTestId('turn-attachment-input');
    await fileInput.setInputFiles({
      name: 'notes.txt',
      mimeType: 'text/plain',
      buffer: Buffer.from('hello'),
    });
    await expect(page.getByTestId('turn-attachment-item')).toBeVisible();
    await page.getByTestId('composer-input').fill('文件已就绪');
    await page.getByTestId('send-button').click();
    // Done 后 live 气泡卸载，答案移交 appended 消息
    await expect(
      page.locator("[data-testid='chat-message'][data-role='assistant']").last(),
    ).toBeVisible({ timeout: 15_000 });
    const state = await request.get(`${FIXTURE_BASE}/admin/state`).then((r) => r.json());
    expect(state.lastChatBody?.capabilities).toEqual([]);
    expect(state.lastChatBody?.attachments).toEqual([expect.objectContaining({filename:'notes.txt', text:'hello'})]);
    await expect(page.getByTestId('turn-attachment-item')).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test('J1 建项目并进入项目页', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await expect(page.getByTestId('project-item').filter({ hasText: '材料研发' })).toBeVisible({
      timeout: 15_000,
    });
    await page.getByTestId('new-project-button').click();
    await expect(page).toHaveURL(/\/chat\/p\/ws-/);
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    await expect(page.getByTestId('workspace-side-rail')).toBeVisible();
    await page.getByTestId('workspace-panel-close').click();
    await expect(page.getByTestId('workspace-side-rail')).toBeHidden();
    await page.getByTestId('workspace-open-panel').click();
    await expect(page.getByTestId('workspace-side-rail')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('J2 设置页无 providers 入口（BYOK 已退役）', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/login?next=/settings', '');
    await page.getByTestId('login-email').fill('dave@example.com');
    await page.getByTestId('login-password').fill('pass123456');
    await page.getByTestId('login-submit').click();
    await expect(page).toHaveURL(/\/settings$/);
    await expect(page.getByTestId('tab-providers')).toHaveCount(0);
    // B7：计费 tab 已移除，法律 tab 存在
    await expect(page.getByTestId('tab-billing')).toHaveCount(0);
    await expect(page.getByTestId('tab-legal')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('J3 充值/升级', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/pricing');
    await expect(page.getByTestId('plan-free')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('plan-pro')).toBeVisible();
    // B9：充值独立成 /topup 页
    await gotoApp(page, '/topup');
    await expect(page.getByTestId('topup-page')).toBeVisible();
    await page.getByTestId('topup-submit').click();
    await expect(page.getByTestId('topup-qr')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('topup-pay-link')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('J4 分享开链 + 访客页', async ({ page }) => {
    const errors = collectPageErrors(page, [/Failed to load resource.*404/]);
    await gotoApp(page, '/dashboard/ws-materials/share');
    await expect(page.getByTestId('workspace-share-page')).toBeVisible();
    await expect(page.getByTestId('share-active-box')).toBeVisible();
    await page.goto('/shared/kb/tok-valid-123', { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('shared-kb-page')).toBeVisible();
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('J5 分享效果查看', async ({ page }) => {
    const errors = collectPageErrors(page);
    // 旧 analytics 子路由重定向到单页分享中心（含趋势/活动区块）。
    await gotoApp(page, '/dashboard/ws-materials/share/analytics');
    await expect(page).toHaveURL(/\/dashboard\/ws-materials\/share\?tab=insights$/, { timeout: 15_000 });
    await expect(page.getByTestId('share-insights-section')).toContainText('总访问次数', { timeout: 15_000 });
    await expect(page.getByTestId('share-total-views')).toHaveText('45');
    expect(errors).toEqual([]);
  });

  test('J8 设置与安全', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/settings?tab=profile');
    await expect(page.getByTestId('profile-panel')).toBeVisible();
    await page.getByTestId('tab-security').click();
    await expect(page.getByTestId('security-panel')).toBeVisible();
    await page.getByTestId('settings-logout').click();
    await expect(page).toHaveURL(/\/login$/);
    expect(errors).toEqual([]);
  });

  test('管理台巡检', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/admin');
    await expect(page.getByTestId('admin-overview')).toBeVisible();
    await expect(page.getByTestId('admin-overview-grid')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('admin-entry-accounts')).toBeVisible();
    await expect(page.getByTestId('admin-entry-audit-logs')).toBeVisible();
    expect(errors).toEqual([]);
  });
});
