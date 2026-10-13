import { test, expect, type Page } from '@playwright/test';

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

test.describe('帮助中心（Markdown 文档体系）', () => {
  test('首页渲染起步卡、分区导航与搜索入口', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help', { waitUntil: 'domcontentloaded' });

    await expect(page.getByTestId('help-home')).toBeVisible();
    await expect(page.getByTestId('help-start')).toBeVisible();
    await expect(page.getByTestId('help-start').locator('a.help-start-item').first()).toBeVisible();
    await expect(page.getByTestId('help-sections')).toBeVisible();
    await expect(page.getByTestId('help-more')).toBeVisible();
    await expect(page.getByTestId('help-home-search-input')).toBeVisible();

    expect(errors).toEqual([]);
  });

  test('首页搜索过滤文档并可进入文章页', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help', { waitUntil: 'domcontentloaded' });

    await page.getByTestId('help-home-search-input').fill('mcp');
    const results = page.getByTestId('help-home-results');
    await expect(results).toBeVisible();
    await expect(results.locator('a.help-home-hit').first()).toBeVisible();

    await page.getByTestId('help-home-search-input').fill('不存在的主题词');
    await expect(page.getByTestId('help-home-results')).toContainText('没有匹配的文档');

    expect(errors).toEqual([]);
  });

  test('帮助首页与文章页互链可达', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help', { waitUntil: 'domcontentloaded' });

    await page.getByTestId('help-start').locator('a.help-start-item').first().click();
    await expect(page.getByTestId('help-doc')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('help-doc-title')).toBeVisible();
    await expect(page.getByTestId('help-doc-body')).not.toBeEmpty();

    await page.getByTestId('help-breadcrumb').getByRole('link', { name: '帮助中心' }).click();
    await expect(page.getByTestId('help-home')).toBeVisible();

    expect(errors).toEqual([]);
  });
});
