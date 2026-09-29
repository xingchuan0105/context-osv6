import { test, expect } from '@playwright/test';
import { seedNextAuth } from './auth-seed';
const fixture = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

test.beforeEach(async ({ page, request }) => {
  await request.post(`${fixture}/admin/reset`);
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, fixture);
});

for (const width of [390, 1280]) {
  for (const theme of ['light', 'dark']) {
    test(`settings categories and deep links ${width} ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await page.addInitScript(theme => localStorage.setItem('avrag.ui.theme.v1', theme), theme);
      await page.goto('/settings');
      // Grok 式模态层：左分组导航 + 右内容区（窄屏上下堆叠），Esc/遮罩回 /chat。
      const nav = page.locator('.settings-modal-nav');
      await expect(nav).toBeVisible();
      await expect(page.locator('.settings-modal-content')).toBeVisible();
      await page.getByTestId('tab-preferences').click();
      await expect(page).toHaveURL(/tab=preferences/);
      await expect(page.locator('.settings-modal-content')).toBeVisible();
      const navBox = await nav.boundingBox();
      const contentBox = await page.locator('.settings-modal-content').boundingBox();
      if (width < 768) {
        expect(contentBox!.y).toBeGreaterThan(navBox!.y);
      } else {
        expect(contentBox!.x).toBeGreaterThan(navBox!.x + navBox!.width - 1);
      }
      // B7：设置内无订阅/充值入口，法律分区直达各文档（新标签页）
      await page.goto('/settings?tab=legal');
      await expect(page.getByTestId('legal-panel')).toBeVisible();
      await expect(page.getByTestId('legal-link-terms')).toHaveAttribute('target', '_blank');
      await expect(page.getByTestId('tab-billing')).toHaveCount(0);
      await expect(page.getByTestId('settings-page')).not.toContainText('/pricing');
      await page.goto('/settings?tab=data');
      await expect(page.getByTestId('data-panel')).toBeVisible();
      await page.goto('/settings?tab=security');
      await expect(page.locator('.settings-modal-content')).toBeVisible();
      await expect(page.getByTestId('tab-security')).toHaveAttribute('aria-current', 'page');
      // Escape 监听在水合后才挂上；重按是幂等的，等 URL 变化为止
      await expect(async () => {
        await page.keyboard.press('Escape');
        expect(page.url()).toMatch(/\/chat(\?.*)?$/);
      }).toPass({intervals: [200, 400, 800]});
      await page.goto('/settings');
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
      await page.screenshot({path:`/tmp/context-rust-w3-visual/settings-${width}-${theme}.png`, animations:'disabled'});
      await page.goto('/usage');
      await expect(page.getByTestId('usage-page')).toBeVisible();
      await expect(page.getByTestId('back-to-context')).toBeVisible();
      await page.getByTestId('usage-plan').waitFor();
      await expect(page.locator('.settings-usage-card').first()).toHaveCSS('opacity', '1');
      await page.screenshot({path:`/tmp/context-rust-w3-visual/usage-${width}-${theme}.png`, animations:'disabled'});
    });

    test(`share categories retain workspace return path ${width} ${theme}`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await page.addInitScript(theme => localStorage.setItem('avrag.ui.theme.v1', theme), theme);
      await page.goto('/dashboard/ws-materials/share');
      await expect(page.getByTestId('workspace-share-page')).toBeVisible();
      await expect(page.getByTestId('share-active-box')).toBeVisible();
      // 分享中心四标签：旧子路由重定向到对应 tab，rail 为分享变体（无会话区段）。
      await expect(page.getByTestId('rail-chats-section')).toHaveCount(0);
      await expect(page.getByTestId('share-rail-shared')).toHaveCount(1);
      await page.goto('/dashboard/ws-materials/share?tab=members');
      await expect(page.getByTestId('share-invite-section')).toBeVisible();
      await page.goto('/dashboard/ws-materials/share/access-logs');
      await expect(page).toHaveURL(/\/dashboard\/ws-materials\/share\?tab=activity$/);
      await expect(page.getByTestId('share-activity-section')).toBeVisible();
      await page.goto('/dashboard/ws-materials/share/analytics');
      await expect(page).toHaveURL(/\/dashboard\/ws-materials\/share\?tab=insights$/);
      await expect(page.getByTestId('share-trend-section')).toBeVisible();
      await page.screenshot({path:`/tmp/context-rust-w3-visual/share-${width}-${theme}.png`, animations:'disabled'});
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
      await page.locator('.settings-back-link').click();
      await expect(page).toHaveURL(/\/chat\/p\/ws-materials(\?.*)?$/);
    });
  }
}

test('public pages use a light header without private navigation requests', async ({page}) => {
  const privateReads: string[] = [];
  page.on('request', request => { if (/\/api\/v1\/(sessions|chat\/sessions)(\?|$)/.test(request.url())) privateReads.push(request.url()); });
  for (const width of [390, 1280]) {
  await page.setViewportSize({width, height:800});
  for (const path of ['/shared/kb/tok-valid-123', '/shared/kb/tok-expired', '/shared/u/u-materials-lead', '/invite/ws-materials/mem-99']) {
    await page.goto(path);
    await expect(page.locator('.mkt-chrome')).toBeVisible();
    await expect(page.getByTestId('session-list')).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
    await page.screenshot({path:`/tmp/context-rust-w3-visual/public-${path.replaceAll('/', '_')}-${width}.png`, animations:'disabled'});
  }
  }
  expect(privateReads).toEqual([]);
});

test('an unknown settings tab selects the visible profile category', async ({page}) => {
  await page.goto('/settings?tab=unknown');
  await expect(page.getByTestId('tab-profile')).toHaveAttribute('aria-current', 'page');
  await expect(page.locator('.settings-modal-content')).toBeVisible();
  await expect(page.locator('.settings-modal-content')).not.toBeEmpty();
});

test('signed-out settings provide login instead of a logout action', async ({browser}) => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}/settings?tab=profile`);
  await expect(page.getByTestId('settings-logout')).toBeHidden();
  await expect(page.getByTestId('settings-login-required')).toHaveAttribute('href', '/login?next=/settings');
  await expect(page.getByTestId('settings-login-required')).toHaveText('登录后管理账户设置');
  await context.close();
});
