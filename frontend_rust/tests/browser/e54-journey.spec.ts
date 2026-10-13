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

test.describe('E5.4 业务页真数据与交互件', () => {
  test('用量页绑定 API 并绘制趋势图', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/usage');
    await expect(page.getByTestId('usage-page')).toBeVisible();
    // 套餐卡：当前套餐 + 可分享名额
    await expect(page.getByTestId('usage-plan')).toContainText('免费体验版', { timeout: 15_000 });
    await expect(page.getByTestId('usage-share-quota')).toContainText('1');
    // 钱包卡：余额 + 充值入口
    await expect(page.getByTestId('usage-wallet-balance')).toContainText('¥25');
    // 用量区：时段 chips + 合计 + 按模型表 + 趋势图
    await expect(page.getByTestId('usage-period-7')).toBeVisible();
    await expect(page.getByTestId('usage-period-tokens')).toContainText('4.2K');
    await expect(page.getByTestId('usage-model-table')).toContainText('jev-lite');
    await expect(page.getByTestId('usage-trend-chart')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('项目分区 / 全局搜索面板 / 折叠态', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await expect(page.getByTestId('rail-projects-section')).toBeVisible();
    await expect(page.getByTestId('project-item').first()).toBeVisible({ timeout: 15_000 });
    await page.getByTestId('projects-section-toggle').click();
    await expect(page.getByTestId('project-item').first()).toBeHidden();
    await page.getByTestId('projects-section-toggle').click();
    await expect(page.getByTestId('project-item').first()).toBeVisible();
    await page.getByTestId('navigation-search').click();
    await expect(page.getByTestId('search-palette-input')).toBeVisible();
    await page.getByTestId('search-palette-input').fill('材料');
    await expect(page.getByTestId('search-palette-item').first()).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('search-palette')).toBeHidden();
    expect(errors).toEqual([]);
  });

  test('添加来源弹窗：dropzone 与 URL 入口', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat/p/ws-materials');
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    await page.getByTestId('workspace-add-source').click();
    await expect(page.getByTestId('upload-dialog')).toBeVisible();
    await expect(page.getByTestId('source-dropzone')).toBeVisible();
    await page.getByTestId('upload-chip-url').click();
    await expect(page.getByTestId('workspace-url-input')).toBeVisible();
    // 粘贴入口已下线（后端无对应来源类型）
    await expect(page.getByTestId('upload-tab-paste')).toHaveCount(0);
    await expect(page.getByTestId('workspace-paste-body')).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test('设置页 legal / security / profile 面板', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/settings?tab=profile');
    await expect(page.getByTestId('profile-panel')).toBeVisible();
    await page.getByTestId('tab-legal').click();
    await expect(page.getByTestId('legal-panel')).toBeVisible();
    await page.getByTestId('tab-security').click();
    await expect(page.getByTestId('security-panel')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('定价页绑定 API 套餐且含 FAQ', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/pricing');
    await expect(page.getByTestId('plan-free')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('plan-pro')).toBeVisible();
    await expect(page.getByTestId('pricing-faq')).toBeVisible();
    // B9：同意勾选与内嵌充值已移除（结账在 /checkout）
    await expect(page.getByTestId('pricing-agree')).toHaveCount(0);
    expect(errors).toEqual([]);
  });
});
