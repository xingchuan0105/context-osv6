import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const WEB_BASE = `http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}`;
const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

async function seed(page: Page, token?: string) {
  if (token) await seedNextAuth(page, token);
  await page.addInitScript(base => {
    (window as any).__POC_CHAT_API_BASE__ = base;
  }, FIXTURE_BASE);
}

async function gotoFocus(page: Page, path: string) {
  await page.goto(`${WEB_BASE}${path}`, { waitUntil: 'domcontentloaded' });
}

test.describe('B9 定价页', () => {
  test('月付/年付过滤 + 年付折算月价 + 登录态 FocusShell', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await gotoFocus(page, '/pricing');
    // 登录态：专注壳返回链
    await expect(page.getByTestId('focus-back')).toBeVisible();
    await expect(page.getByTestId('pricing-page')).toBeVisible();
    // 月付档
    await expect(page.getByTestId('plan-plus')).toBeVisible();
    await expect(page.getByTestId('plan-pro')).toBeVisible();
    await expect(page.getByTestId('plan-plus-year')).toHaveCount(0);
    // 年付档
    await page.getByTestId('interval-year').click();
    await expect(page.getByTestId('plan-plus-year')).toBeVisible();
    await expect(page.getByTestId('plan-pro-year')).toBeVisible();
    await expect(page.getByTestId('plan-plus')).toHaveCount(0);
    // free 档在年付视图仍保留
    await expect(page.getByTestId('plan-free')).toBeVisible();
    // 年付卡显示折算月价（fixture：plus-year ¥390/年 ↔ plus ¥39/月）
    await expect(page.getByTestId('plan-plus-year').getByTestId('plan-month-equiv')).toContainText('39');
  });

  test('CTA 四态：当前档禁用 / 低档无 CTA / 可购档链到 /checkout', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await gotoFocus(page, '/pricing');
    // fixture：free 为当前档 → 禁用「当前计划」
    const freeCta = page.getByTestId('plan-free').getByTestId('subscribe-plan');
    await expect(freeCta).toBeVisible();
    await expect(freeCta).toBeDisabled();
    // plus/pro 可购 → CTA 指向 /checkout
    await expect(page.getByTestId('plan-plus').getByTestId('subscribe-plan'))
      .toHaveAttribute('href', '/checkout?plan=plus');
    await expect(page.getByTestId('plan-pro').getByTestId('subscribe-plan'))
      .toHaveAttribute('href', '/checkout?plan=pro');
  });

  test('低档卡无升级 CTA；checkout_available=false 显示禁用与说明', async ({ page }) => {
    await seed(page, 'poc-test-token');
    // 覆盖 fixture：pro 为当前档、plus 停售
    await page.route('**/api/v1/billing/plans', route => route.fulfill({ json: {
      plans: [
        { plan_id: 'free', name: '免费体验版', description: '', price_label_cny: '¥0', price_label_usd: '$0', interval: 'month', checkout_available: false, current: false },
        { plan_id: 'plus', name: 'Plus 进阶版', description: '', price_label_cny: '¥39/月', price_label_usd: '$5.9', interval: 'month', checkout_available: false, current: false },
        { plan_id: 'pro', name: 'Pro 专业版', description: '', price_label_cny: '¥99/月', price_label_usd: '$14.9', interval: 'month', checkout_available: true, current: true },
      ],
      current_plan_id: 'pro',
    }}));
    await gotoFocus(page, '/pricing');
    // 当前档 pro：禁用「当前计划」
    await expect(page.getByTestId('plan-pro').getByTestId('subscribe-plan')).toBeDisabled();
    // 低档 plus：不显示升级 CTA（checkout_available=false 但属低档，优先不展示）
    await expect(page.getByTestId('plan-plus').getByTestId('subscribe-plan')).toHaveCount(0);
    await expect(page.getByTestId('plan-free').getByTestId('subscribe-plan')).toHaveCount(0);
  });

  test('checkout_available=false 的非低档卡显示禁用与说明', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await page.route('**/api/v1/billing/plans', route => route.fulfill({ json: {
      plans: [
        { plan_id: 'free', name: '免费体验版', description: '', price_label_cny: '¥0', price_label_usd: '$0', interval: 'month', checkout_available: false, current: true },
        { plan_id: 'plus', name: 'Plus 进阶版', description: '', price_label_cny: '¥39/月', price_label_usd: '$5.9', interval: 'month', checkout_available: true, current: false },
        { plan_id: 'pro', name: 'Pro 专业版', description: '', price_label_cny: '¥99/月', price_label_usd: '$14.9', interval: 'month', checkout_available: false, current: false },
      ],
      current_plan_id: 'free',
    }}));
    await gotoFocus(page, '/pricing');
    const proCta = page.getByTestId('plan-pro').getByTestId('subscribe-plan');
    await expect(proCta).toBeDisabled();
    await expect(page.getByTestId('plan-pro').getByTestId('plan-unavailable-note')).toBeVisible();
  });

  test('匿名态：公开页头 + CTA 指向登录回跳', async ({ page }) => {
    await seed(page);
    await gotoFocus(page, '/pricing');
    // 匿名无 focus-back，有公开页头
    await expect(page.getByTestId('focus-back')).toHaveCount(0);
    await expect(page.getByTestId('marketing-chrome')).toBeVisible();
    const cta = page.getByTestId('plan-plus').getByTestId('subscribe-plan');
    await expect(cta).toHaveAttribute('href', '/login?next=/pricing');
  });
});

test.describe('B9 收银台 /checkout', () => {
  test('分栏布局：订单摘要 + 邮箱 + 支付方式；CNY→支付宝 / USD→Creem', async ({ page }) => {
    let body: any;
    await seed(page, 'poc-test-token');
    await page.route('**/api/v1/billing/checkout-session', async route => {
      body = route.request().postDataJSON();
      await route.fulfill({ json: { url: 'http://127.0.0.1:3201/mock-pay?session=s1', session_id: 's1', order_id: 'ord_test_888' } });
    });
    // Creem 托管页跳转目标（fixture /mock-pay 兜底即可）
    await page.route('**/api/v1/billing/orders/*', route =>
      route.fulfill({ json: { order_id: 'ord_test_888', status: 'pending', plan_id: 'plus' } }));
    await gotoFocus(page, '/checkout?plan=plus');
    await expect(page.getByTestId('checkout-page')).toBeVisible();
    await expect(page.getByTestId('focus-back')).toBeVisible();
    await expect(page.getByTestId('checkout-plan-name')).toContainText('Plus');
    await expect(page.getByTestId('checkout-email')).toContainText('@');
    // CNY 默认 → 支付宝选中 → 提交后原位等待支付面板
    await page.getByTestId('checkout-submit').click();
    await expect(page.getByTestId('checkout-qr')).toBeVisible({ timeout: 15_000 });
    expect(body).toMatchObject({ kind: 'subscription', plan_id: 'plus', provider: 'alipay' });
    // USD 切换 → Creem 托管跳转（重载页面复位等待态；币种切换是事件绑定，
    // 需等水合完成再点击）
    body = undefined;
    await page.reload({ waitUntil: 'domcontentloaded' });
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    await page.getByTestId('currency-usd').click();
    await page.getByTestId('checkout-submit').click();
    await page.waitForURL(/mock-pay/, { timeout: 15_000 });
    expect(body).toMatchObject({ kind: 'subscription', plan_id: 'plus', provider: 'creem' });
  });

  test('支付成功轮询后跳 /upgrade/success', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await page.route('**/api/v1/billing/orders/*', route =>
      route.fulfill({ json: { order_id: 'ord_test_888', status: 'paid', plan_id: 'plus' } }));
    await gotoFocus(page, '/checkout?plan=plus');
    await page.getByTestId('checkout-submit').click();
    await expect(page.getByTestId('checkout-qr')).toBeVisible({ timeout: 15_000 });
    await expect(page).toHaveURL(/\/upgrade\/success\?order_id=ord_test_888/, { timeout: 20_000 });
  });

  test('订单失败显示失败态', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await page.route('**/api/v1/billing/orders/*', route =>
      route.fulfill({ json: { order_id: 'ord_test_888', status: 'failed', plan_id: 'plus' } }));
    await gotoFocus(page, '/checkout?plan=plus');
    await page.getByTestId('checkout-submit').click();
    await expect(page.getByTestId('checkout-failed')).toBeVisible({ timeout: 15_000 });
  });

  test('未登录访问 /checkout 重定向登录并带回跳', async ({ page }) => {
    await seed(page);
    await gotoFocus(page, '/checkout?plan=plus');
    await expect(page).toHaveURL(/\/login\?next=/, { timeout: 15_000 });
  });
});

test.describe('B9 充值 /topup', () => {
  test('分栏：余额 + 充值包 + 币种联动合计', async ({ page }) => {
    await seed(page, 'poc-test-token');
    await gotoFocus(page, '/topup');
    await expect(page.getByTestId('topup-page')).toBeVisible();
    await expect(page.getByTestId('topup-balance')).toContainText('¥25.00');
    await page.getByTestId('pack-200').click();
    await expect(page.getByTestId('topup-total')).toContainText('¥200');
    // USD 切换影响合计与支付渠道
    await page.getByTestId('currency-usd').click();
    await expect(page.getByTestId('topup-total')).toContainText('$');
  });
});

test.describe('B9 兼容清理', () => {
  test('站内无 #topup 锚点引用', async ({ page }) => {
    await seed(page, 'poc-test-token');
    for (const path of ['/chat', '/usage', '/pricing', '/upgrade/paywall']) {
      await gotoFocus(page, path);
      const bad = await page.$$eval('a[href*="#topup"]', nodes => nodes.length);
      expect(bad, `${path} contains #topup link`).toBe(0);
    }
  });
});
