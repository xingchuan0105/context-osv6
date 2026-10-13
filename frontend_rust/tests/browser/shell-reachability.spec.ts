import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const WEB_BASE = `http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}`;
const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

const CANONICAL = [
  '/chat',
  '/settings',
  '/pricing',
  '/topup',
  '/help',
  '/help/api-access',
  '/legal',
  '/legal/terms',
  '/legal/privacy',
  '/legal/licenses',
];

async function collectHrefs(page: Page): Promise<Set<string>> {
  const hrefs = await page.$$eval('a[href]', (nodes) =>
    nodes
      .map((node) => node.getAttribute('href') || '')
      .filter((href) => href.startsWith('/')),
  );
  return new Set(hrefs.map((href) => href.split('?')[0]));
}

async function collectChromeHrefs(page: Page): Promise<Set<string>> {
  // SSR 顶栏在水合前就可见；菜单依赖事件绑定，需先等 data-hydrated。
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  const hrefs = await collectHrefs(page);
  // 设置页是模态层（D-SETTINGS）：顶栏菜单被遮罩挡住属预期，模态内链接已收集。
  if (await page.locator('.settings-modal-layer').count()) {
    return hrefs;
  }
  const share = page.getByTestId('app-topbar-share-menu');
  if (await share.count()) {
    await share.click();
    await expect(page.getByTestId('app-topbar-share-menu-panel')).toBeVisible();
    for (const href of await collectHrefs(page)) hrefs.add(href);
    await page.keyboard.press('Escape');
    const dismiss = page.locator('.app-menu-dismiss').first();
    if (await dismiss.isVisible()) await dismiss.click();
  }
  const account = page.getByTestId('dashboard-account-menu-trigger');
  if (await account.count()) {
    await account.click();
    await expect(page.getByTestId('dashboard-account-menu')).toBeVisible();
    for (const href of await collectHrefs(page)) hrefs.add(href);
    // 帮助 flyout：帮助中心/发行说明链在展开后才进 DOM。
    const helpToggle = page.getByTestId('account-help-toggle');
    if (await helpToggle.count()) {
      await helpToggle.click();
      await expect(page.getByTestId('account-help-menu')).toBeVisible();
      for (const href of await collectHrefs(page)) hrefs.add(href);
    }
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('dashboard-account-menu')).toBeHidden();
  }
  return hrefs;
}

test.describe('E5.2 全局壳可达性', () => {
  test('/chat 无顶栏、项目页顶栏含分享与面板入口', async ({ page }) => {
    await seedNextAuth(page, 'fixture-token');
    await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, FIXTURE_BASE);
    await page.goto(`${WEB_BASE}/chat`, { waitUntil: 'networkidle' });
    // D7：个人聊天页不渲染顶栏；移动抽屉由浮动开关承担。
    await expect(page.getByTestId('app-top-bar')).toHaveCount(0);
    await expect(page.getByTestId('rail-projects-section')).toBeVisible();
    await expect(page.getByTestId('rail-chats-section')).toBeVisible();
    await expect(page.getByTestId('navigation-search')).toBeVisible();
    await page.goto(`${WEB_BASE}/chat/p/ws-materials`, { waitUntil: 'networkidle' });
    await expect(page.getByTestId('app-top-bar')).toBeVisible();
    await expect(page.getByTestId('goto-share')).toBeVisible();
    await expect(page.getByTestId('workspace-open-panel')).toBeVisible();
    await page.goto(`${WEB_BASE}/chat`, { waitUntil: 'networkidle' });
    await expect(page.getByTestId('rail-projects-section')).toBeVisible();
    await expect(page.getByTestId('rail-chats-section')).toBeVisible();
    await expect(page.getByTestId('navigation-search')).toBeVisible();
    await expect(page.getByTestId('app-topbar-share-menu')).toHaveCount(0);
    await page.getByTestId('dashboard-account-menu-trigger').click();
    await expect(page.getByTestId('account-settings-link')).toHaveAttribute('href', '/settings');
    // D-ADMIN: 产品内零 admin 入口
    await expect(page.getByTestId('account-admin-link')).toHaveCount(0);
    // D-FB/D-REL: 帮助 flyout → 帮助中心 / 发行说明 / 反馈
    await page.getByTestId('account-help-toggle').click();
    await expect(page.getByTestId('account-help-link')).toHaveAttribute('href', '/help');
    await expect(page.getByTestId('account-release-notes-link')).toHaveAttribute('href', '/help/release-notes');
    await page.getByTestId('account-feedback-item').click();
    await expect(page.getByTestId('feedback-dialog')).toBeVisible();
    await page.getByTestId('feedback-kind').selectOption('bug');
    await page.getByTestId('feedback-message').fill('页面按钮点击无响应');
    await page.getByTestId('feedback-submit').click();
    await expect(page.getByTestId('feedback-sent')).toBeVisible();
  });

  test('产品页与营销页都能在两跳内到达 canonical 目的地', async ({ page }) => {
    await seedNextAuth(page, 'fixture-token');
    const starts = [
      '/chat',
      '/chat/p/ws-materials',
      '/settings',
      '/help',
      '/usage',
    ];
    for (const start of starts) {
      await page.goto(`${WEB_BASE}${start}`, { waitUntil: 'domcontentloaded' });
      if (start === '/chat') {
        // B6：个人聊天页无顶栏，壳层导航由 rail 承担。
        await expect(page.getByTestId('session-list')).toBeVisible();
      } else {
        await expect(page.getByTestId('app-top-bar')).toBeVisible();
      }
      const first = await collectChromeHrefs(page);
      const missing = CANONICAL.filter((href) => {
        const path = href.split('#')[0];
        return ![...first].some((got) => got === path || got === href);
      });
      if (missing.length === 0) {
        continue;
      }
      // 设置模态以 ?tab= 区分分区（锚点 href 完整携带查询串）；法律与条款
      // 页签是法律页在产品内的唯一入口，按 ?tab=legal 直达采集。
      const hops = ['/chat', '/help', '/settings', '/settings?tab=legal', '/legal', '/usage', '/pricing']
        .filter((href) => first.has(href.split('?')[0]));
      expect(hops.length, `no second-hop from ${start}`).toBeGreaterThan(0);
      const union = new Set(first);
      for (const hop of hops) {
        await page.goto(`${WEB_BASE}${hop}`, { waitUntil: 'domcontentloaded' });
        for (const href of await collectChromeHrefs(page)) union.add(href);
      }
      for (const href of missing) {
        const path = href.split('#')[0];
        expect(
          [...union].some((got) => got === path || got === href),
          `${start}: ${href} not reachable in ≤2 hops`,
        ).toBeTruthy();
      }
    }
  });

  test('深层页顶栏存在，返回链不再是唯一出口', async ({ page }) => {
    await seedNextAuth(page, 'fixture-token');
    await page.goto(`${WEB_BASE}/usage`, { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('app-top-bar')).toBeVisible();
    await expect(page.getByTestId('back-to-context')).toHaveCount(1);
    await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
    await page.getByTestId('dashboard-account-menu-trigger').click();
    await expect(page.getByTestId('account-settings-link')).toBeVisible();
  });
});
