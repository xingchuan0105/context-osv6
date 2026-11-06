import { test, expect, type Page } from '@playwright/test';

/**
 * Release A 验收：注册契约、首触归因、next 回跳、认证页语言切换、桌面 301。
 *
 * 前置条件与其它 spec 相同：已 `cargo leptos build`，playwright.config.ts 会
 * 起 web-server。注册请求在本 spec 内 route 拦截，不依赖真实后端。
 */

type Captured = { payload?: Record<string, unknown> | null };

async function stubRegister(page: Page, captured: Captured) {
  await page.route('**/api/auth/register', async (route) => {
    captured.payload = JSON.parse(route.request().postData() ?? '{}');
    await route.fulfill({
      status: 201,
      contentType: 'application/json',
      body: JSON.stringify({
        success: true,
        data: {
          token: 'attribution-token',
          user: {
            id: 'user-attribution',
            email: 'reader@example.test',
            full_name: 'Reader',
            public_profile_enabled: false,
          },
        },
      }),
    });
  });
}

async function fillAndSubmit(page: Page, email: string) {
  await page.getByTestId('register-email').fill(email);
  await page.getByTestId('register-password').fill('password123');
  await page.getByTestId('consent-checkbox').check();
  await page.getByTestId('register-submit').click();
}

test.describe('Release A · 注册归因与回跳', () => {
  test('首触 UTM 与法律版本随注册上送，成功后回跳 next', async ({ page }) => {
    const captured: Captured = {};
    await stubRegister(page, captured);
    await page.goto(
      '/register?next=/chat&utm_source=portal&utm_medium=hero&utm_campaign=signup&utm_content=hero_primary',
      { waitUntil: 'networkidle' },
    );

    await fillAndSubmit(page, `first-touch-${Date.now()}@example.test`);
    await expect.poll(() => captured.payload).toBeTruthy();

    const payload = captured.payload as Record<string, any>;
    // 后端要求两个版本号都等于当前发布版本，缺失会返回 consent_required。
    expect(payload.terms_version).toBe('2026-06-13');
    expect(payload.privacy_version).toBe('2026-06-13');
    expect(payload.marketing?.utm_source).toBe('portal');
    expect(payload.marketing?.utm_medium).toBe('hero');
    expect(payload.marketing?.utm_campaign).toBe('signup');
    expect(payload.marketing?.landing_path).toBe('/register');

    await expect(page).toHaveURL(/\/chat$/);
  });

  test('无归因的自然注册不携带 marketing', async ({ page }) => {
    const captured: Captured = {};
    await stubRegister(page, captured);
    await page.goto('/register', { waitUntil: 'networkidle' });

    await fillAndSubmit(page, `direct-${Date.now()}@example.test`);
    await expect.poll(() => captured.payload).toBeTruthy();

    const payload = captured.payload as Record<string, any>;
    expect(payload.terms_version).toBe('2026-06-13');
    expect(payload.marketing).toBeNull();
  });

  test('恶意 next 被拒绝，回落到 /chat', async ({ page }) => {
    const captured: Captured = {};
    await stubRegister(page, captured);
    await page.goto('/register?next=//evil.example.com/steal', {
      waitUntil: 'networkidle',
    });

    await fillAndSubmit(page, `evil-next-${Date.now()}@example.test`);
    await expect.poll(() => captured.payload).toBeTruthy();

    await expect(page).toHaveURL(/\/chat$/);
    expect(page.url()).not.toContain('evil.example.com');
  });

  test('登录页的注册入口携带同一个安全 next', async ({ page }) => {
    await page.goto('/login?next=/pricing', { waitUntil: 'networkidle' });
    await page.getByTestId('goto-register').click();
    await expect(page).toHaveURL(/\/register\?next=%2Fpricing$/);
  });
});

test.describe('Release A · 认证页语言切换', () => {
  test('登录页切到 EN 只换界面语言，不跳 /en/login', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'networkidle' });
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('登录 Context OS');

    await page.getByTestId('mkt-lang-en').click();

    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Sign in to Context OS');
    await expect(page).toHaveURL(/\/login$/);

    await page.getByTestId('mkt-lang-zh-CN').click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('登录 Context OS');
    await expect(page).toHaveURL(/\/login$/);
  });

  test('注册页同理：语言切换保留 path 与 query', async ({ page }) => {
    await page.goto('/register?next=/chat', { waitUntil: 'networkidle' });
    await page.getByTestId('mkt-lang-en').click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(
      'Create a Context OS account',
    );
    // 语言切换不导航：URL（含原始未编码的 query）必须原样保留。
    await expect(page).toHaveURL(/\/register\?next=\/chat$/);
  });
});

test.describe('Release A · 退役入口', () => {
  test('/desktop 与 /en/desktop 返回服务端 301', async ({ request }) => {
    const zh = await request.get('/desktop', { maxRedirects: 0 });
    expect(zh.status()).toBe(301);
    expect(zh.headers()['location']).toBe('/');

    const en = await request.get('/en/desktop', { maxRedirects: 0 });
    expect(en.status()).toBe(301);
    expect(en.headers()['location']).toBe('/en');
  });

  test('/desktop/buy 保持真实 404', async ({ request }) => {
    const response = await request.get('/desktop/buy', { maxRedirects: 0 });
    expect(response.status()).toBe(404);
  });
});
