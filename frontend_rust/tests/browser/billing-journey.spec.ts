import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const WEB_BASE = `http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}`;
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

async function gotoBilling(page: Page, path: string, token?: string) {
  if (token) {
    await seedNextAuth(page, token);
  }
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, FIXTURE_BASE);
  await page.goto(path, { waitUntil: 'domcontentloaded' });
}

test.describe('套餐定价与按需充值（E3.4/B9）', () => {
  test('定价页展示套餐卡片；充值走 /topup 独立页', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoBilling(page, '/pricing', 'poc-test-token');

    // 1. 套餐卡片展示（三档：free / plus 推荐 / pro）；B9 起定价页不再内嵌充值区
    await expect(page.getByTestId('pricing-page')).toBeVisible();
    await expect(page.getByTestId('plan-free')).toBeVisible();
    await expect(page.getByTestId('plan-plus')).toBeVisible();
    await expect(page.getByTestId('plan-pro')).toBeVisible();
    await expect(page.getByTestId('plan-pro')).toContainText('¥99');
    // plus 档推荐徽标 + USD 价 + 滚动限额行
    await expect(page.getByTestId('plan-plus')).toContainText('推荐');
    await expect(page.getByTestId('plan-plus')).toContainText('$5.9');
    await expect(page.getByTestId('plan-plus').locator('.pricing-plan-features li').first()).toContainText('600K');
    // 无企业档
    await expect(page.getByTestId('plan-enterprise')).toHaveCount(0);
    // B9：定价页无内嵌支付/充值区
    await expect(page.getByTestId('btn-start-topup')).toHaveCount(0);
    await expect(page.getByTestId('wallet-balance')).toHaveCount(0);

    // 2. /topup：余额呈现 + 充值包选择 + 发起结账
    let topupBody: any;
    await page.route('**/api/v1/billing/checkout-session', async route => {
      topupBody = route.request().postDataJSON();
      const json = await (await route.fetch()).json().catch(() => null);
      await route.fulfill({ json: json ?? { url: 'http://127.0.0.1:3201/mock-pay?session=cs_test_999', session_id: 'cs_test_999', order_id: 'ord_test_888' } });
    });
    await gotoBilling(page, '/topup', 'poc-test-token');
    await expect(page.getByTestId('topup-page')).toBeVisible();
    const balance = page.getByTestId('topup-balance');
    await expect(balance).toBeVisible({ timeout: 15_000 });
    await expect(balance).toContainText('¥25.00');

    await page.getByTestId('pack-100').click();
    await expect(page.getByTestId('topup-total')).toContainText('¥100');

    // 3. 支付宝提交：订单创建后进入等待支付态（原位提示 + 支付链接），轮询到账
    await page.getByTestId('topup-submit').click();
    await expect(page.getByTestId('topup-qr')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('topup-pay-link')).toBeVisible();
    // 充值请求体用 topup_pack_id，不带 plan_id（与订阅负载区分）
    expect(topupBody).toMatchObject({ kind: 'wallet_topup', topup_pack_id: 'topup_100', provider: 'alipay' });
    expect(topupBody).not.toHaveProperty('plan_id');
    // fixture 订单状态返回 paid → 余额刷新并显示已到账
    await expect(page.getByTestId('topup-paid')).toBeVisible({ timeout: 15_000 });

    expect(errors).toEqual([]);
  });
});

test.describe('拦截墙与支付成功回跳（E3.4）', () => {
  test('拦截墙展示升级说明与通道；成功页正确呈现订单号并引导返回对话', async ({ page }) => {
    const errors = collectPageErrors(page);

    // 1. 访问拦截墙
    await gotoBilling(page, '/upgrade/paywall');
    await expect(page.getByTestId('paywall-page')).toBeVisible();
    await expect(page.getByTestId('goto-pricing-btn')).toBeVisible();
    await expect(page.getByTestId('goto-topup-btn')).toBeVisible();

    // 2. 访问支付成功回调页
    await gotoBilling(page, '/upgrade/success?order_id=ord_test_888', 'poc-test-token');
    await expect(page.getByTestId('upgrade-success-page')).toBeVisible();
    const orderId = page.getByTestId('success-order-id');
    await expect(orderId).toBeVisible();
    await expect(orderId).toContainText('ord_test_888');
    await expect(page.getByTestId('back-to-chat-btn')).toBeVisible();

    expect(errors).toEqual([]);
  });
});

