import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;
async function setup(page: Page) {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, BASE);
}
test.beforeEach(async ({ page, request }) => {
  await request.post(`${BASE}/admin/reset`);
  await setup(page);
});

test('membership checkout uses the selected real plan and never a topup pack', async ({ page }) => {
  let body: any;
  await page.route('**/api/v1/billing/checkout-session', async route => {
    body = route.request().postDataJSON();
    await route.fulfill({ json: { url: 'https://example.com/pay', session_id: 'checkout', order_id: 'ord_test_888' } });
  });
  await page.route('**/api/v1/billing/orders/*', route =>
    route.fulfill({ json: { order_id: 'ord_test_888', status: 'pending', plan_id: 'pro' } }));
  await page.goto('/checkout?plan=pro');
  const buy = page.getByTestId('checkout-submit');
  await expect(buy).toBeEnabled();
  await buy.click();
  // B9：支付宝原位等待支付面板（非弹窗）
  await expect(page.getByTestId('checkout-qr')).toBeVisible();
  expect(body).toMatchObject({ kind: 'subscription', plan_id: 'pro', provider: 'alipay' });
  expect(body.topup_pack_id ?? null).toBeNull();
});

test('failed price and wallet reads do not fabricate prices or zero balance', async ({ page }) => {
  await page.route('**/api/v1/billing/plans', route => route.fulfill({ status: 503, body: 'plans unavailable' }));
  await page.goto('/pricing');
  await expect(page.getByTestId('plans-fallback')).toBeVisible();
  await expect(page.getByTestId('plan-pro')).toHaveCount(0);
  await expect(page.getByTestId('pricing-retry')).toBeEnabled();
  // 钱包读失败同样不造假余额（B9 起余额在 /topup）
  await page.route('**/api/v1/billing/wallet', route => route.fulfill({ status: 503, body: 'wallet unavailable' }));
  await page.goto('/topup');
  await expect(page.getByTestId('topup-balance')).not.toContainText('¥0');
});

test('workspace load failure is recoverable and does not claim an empty knowledge base', async ({ page }) => {
  let fail = true;
  await page.route('**/api/v1/documents?workspace_id=ws-materials', route => fail
    ? route.fulfill({ status: 503, body: 'documents unavailable' }) : route.continue());
  await page.goto('/chat/p/ws-materials?panel=sources');
  await expect(page.getByTestId('workbench-load-error')).toBeVisible();
  await expect(page.getByTestId('sources-empty')).not.toBeVisible();
  fail = false;
  await page.getByTestId('workbench-load-error').getByRole('button').click();
  await expect(page.getByTestId('workspace-doc-item').first()).toBeVisible();
  await expect(page.getByTestId('workbench-load-error')).not.toBeVisible();
});

test('document preview opens actual content and Escape restores focus', async ({ page }) => {
  await page.route('**/api/v1/documents/*/content', route => route.fulfill({ json: { content: 'A real document preview', summary: null } }));
  await page.goto('/chat/p/ws-materials');
  const open = page.getByTestId('preview-doc').first();
  await page.getByTestId('tab-sources').click();
  await open.click();
  await expect(page).toHaveURL(/source=/);
  const dialog = page.getByTestId('source-preview');
  await expect(dialog).toContainText('A real document preview');
  await page.keyboard.press('Tab');
  // The browser may move to its own chrome after the last control; it must not
  // focus controls in the inert page behind the native dialog.
  expect(await dialog.evaluate(el => document.activeElement === document.body || el.contains(document.activeElement))).toBe(true);
  await open.focus();
  await expect(open).not.toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog).not.toBeVisible();
  await expect(open).toBeFocused();
});

test('failed source import keeps the dialog and text for retry', async ({ page }) => {
  await page.route('**/api/v1/workspaces/ws-materials/sources/url', route => route.fulfill({ status: 503, body: 'import failed' }));
  await page.goto('/chat/p/ws-materials');
  await page.getByTestId('preview-doc').first().waitFor();
  await page.getByTestId('workspace-add-source').click();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  await page.getByTestId('upload-chip-url').click();
  await page.getByTestId('workspace-url-input').fill('https://example.com/keep-this-source');
  await page.getByTestId('workspace-url-submit').click();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  await expect(page.getByTestId('upload-dialog').getByRole('alert')).toContainText('import failed');
  await expect(page.getByTestId('workspace-url-input')).toHaveValue('https://example.com/keep-this-source');
});

test('failed file transfer never calls upload completion or reports success', async ({ page }) => {
  let completed = 0;
  await page.route('**/upload/*', route => route.fulfill({ status: 503, body: 'transfer failed' }));
  await page.route('**/api/v1/documents/*/complete-upload', route => { completed++; return route.continue(); });
  await page.goto('/chat/p/ws-materials');
  await page.getByTestId('preview-doc').first().waitFor();
  await page.getByTestId('workspace-add-source').click();
  // 选择文件即自动开始上传；传输失败不触发 complete-upload，也不报成功
  await page.getByTestId('workspace-file-input').setInputFiles({ name: 'sample.txt', mimeType: 'text/plain', buffer: Buffer.from('Sample text') });
  await expect(page.getByTestId('upload-dialog').getByRole('alert')).toContainText('transfer failed');
  expect(completed).toBe(0);
  await expect(page.getByTestId('app-toast')).not.toBeVisible();
});

test('notification failure has retry, not an empty inbox message', async ({ page }) => {
  await page.route('**/api/v1/notifications', route => route.fulfill({ status: 503, body: 'notifications unavailable' }));
  await page.goto('/chat/p/ws-materials');
  await expect(page.getByTestId('workspace-open-panel')).toBeEnabled();
  // SSR 按钮在水合前已可点；菜单依赖事件绑定，先等水合。
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  // B6：通知从用户菜单进入抽屉
  await page.getByTestId('dashboard-account-menu-trigger').click();
  await page.getByTestId('account-notifications').click();
  await expect(page.getByTestId('notification-drawer')).toBeVisible();
  await expect(page.getByTestId('notification-error')).toBeVisible();
  await expect(page.getByTestId('notification-empty')).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('dashboard-account-menu-trigger')).toBeFocused();
});

test('share analytics failure displays unknown rather than zero', async ({ page }) => {
  await page.route('**/api/v1/workspaces/ws-materials/share/analytics', route => route.fulfill({ status: 503, body: 'statistics unavailable' }));
  await page.goto('/dashboard/ws-materials/share/analytics');
  await expect(page).toHaveURL(/\/dashboard\/ws-materials\/share\?tab=insights$/);
  await expect(page.getByRole('alert')).toContainText('statistics unavailable');
  await expect(page.getByTestId('share-total-views')).toHaveText('--');
});

test('pin waits for the write and refreshes only after the server confirms it', async ({ page }) => {
  let pinned = false;
  let storedSession: any;
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  await page.route('**/api/v1/chat/sessions', async route => {
    const response = await route.fetch();
    const json = await response.json();
    const data = json.data ?? json;
    data.sessions = data.sessions.map((session: any) => ({ ...session, pinned: session.id === 'sess-ws-901' && pinned }));
    storedSession = data.sessions.find((session: any) => session.id === 'sess-ws-901');
    await route.fulfill({ json });
  });
  await page.route('**/api/v1/chat/sessions/sess-ws-901', async route => {
    if (route.request().method() === 'PATCH' || route.request().method() === 'PUT') {
      await gate;
      pinned = true;
      await route.fulfill({ json: { ...storedSession, pinned: true } });
    } else await route.continue();
  });
  await page.goto('/chat/p/ws-materials');
  const row = page.locator('.rail-project-sessions').getByTestId('session-item').filter({ hasText: '合金强度分析' });
  await row.hover();
  const pin = row.getByTestId('pin-session');
  await pin.click();
  await expect(pin).toBeDisabled();
  expect(pinned).toBe(false);
  release();
  await expect(row.getByTestId('open-session').locator('.rail-session-pin')).toBeVisible();
});

test('sharing labels follow the account language setting', async ({ page }) => {
  await setup(page);
  // B6：语言切换移至设置-偏好；预置存储等价（存储优先于 cookie）。
  await page.addInitScript(() => localStorage.setItem('avrag.ui.locale.v1', 'en'));
  await page.context().addCookies([{ name: 'avrag.ui.locale', value: 'en', url: 'http://127.0.0.1:3200' }]);
  await page.goto('/dashboard/ws-materials/share');
  await expect(page.getByTestId('share-active-box')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Share & track', exact: true })).toBeVisible();
  await expect(page.getByTestId('share-switch')).toHaveAttribute('aria-checked', 'true');
  await expect(page.locator('.share-status-badge')).toHaveText('Live');
});

test('旧全局分析路由并入 chat', async ({ page }) => {
  await page.goto('/dashboard/analytics');
  await expect(page).toHaveURL(/\/chat$/);
  await expect(page.getByTestId('chat-canvas')).toBeVisible();
});
