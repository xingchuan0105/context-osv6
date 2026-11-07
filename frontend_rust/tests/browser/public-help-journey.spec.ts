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

test.describe('公开帮助页（E4.1）', () => {
  test('FAQ 页渲染问答内容，SEO 头包含 canonical', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help/faq', { waitUntil: 'domcontentloaded' });

    await expect(page.getByTestId('help-doc')).toBeVisible();
    await expect(page.getByTestId('help-doc-title')).toContainText('常见问题');
    await expect(page.getByTestId('help-doc-body')).toContainText('Context OS 是什么？');
    await expect(page.getByTestId('help-doc-body')).toContainText('云端密钥和本地密钥有什么区别？');

    const canonical = page.locator('link[rel="canonical"]');
    await expect(canonical).toHaveAttribute('href', '/help/faq');
    await expect(page.locator('link[rel="alternate"][hreflang="en"]')).toHaveAttribute(
      'href',
      '/en/help/faq',
    );
    expect(await page.title()).toContain('常见问题');

    expect(errors).toEqual([]);
  });

  test('对比页渲染能力对照表与下一步互链', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help/compare', { waitUntil: 'domcontentloaded' });

    await expect(page.getByTestId('help-doc')).toBeVisible();
    await expect(page.getByTestId('help-doc-body')).toContainText('能力对照');
    await expect(
      page.getByTestId('help-doc-body').locator('table').first(),
    ).toBeVisible();
    await expect(page.getByTestId('help-doc-body')).toContainText('费用由所有者承担');
  });

  test('新增 PDF 场景页可访问且带中英镜像', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/scenarios/pdf-qa', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { level: 1 })).toContainText('文档问答');
    await expect(page.getByTestId('help-doc-body')).toContainText('100 MiB');
    const canonical = page.locator('link[rel="canonical"]');
    await expect(canonical).toHaveAttribute('href', '/scenarios/pdf-qa');

    await page.goto('/en/scenarios/pdf-qa', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Chat with PDF');
    expect(errors).toEqual([]);

    expect(errors).toEqual([]);
  });

  test('API 接入页与 Agent 文档页互链可达', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help/api-access', { waitUntil: 'domcontentloaded' });

    await expect(page.getByTestId('help-doc')).toBeVisible();
    await expect(page.getByTestId('help-doc-body')).toContainText('云端密钥');

    await page.getByRole('link', { name: 'Agent API 参考' }).click();
    await expect(page.getByTestId('help-doc')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('help-doc-body')).toContainText('workspace.rag_query');
    await expect(page.getByTestId('help-doc-body').locator('table').first()).toBeVisible();

    expect(errors).toEqual([]);
  });
});

test.describe('集成承接页（E4.1）', () => {
  test('索引页三张承接卡与证据互链', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/integrations', { waitUntil: 'domcontentloaded' });

    const index = page.getByTestId('integrations-page');
    await expect(index).toBeVisible();
    await expect(index.getByRole('link', { name: /本地 MCP/ })).toBeVisible();
    await expect(index.getByRole('link', { name: /接入 Cursor/ })).toBeVisible();
    await expect(index.getByRole('link', { name: /接入 Claude Desktop/ })).toBeVisible();
    await expect(index.getByRole('link', { name: '先创建云端密钥 →' })).toBeVisible();

    expect(errors).toEqual([]);
  });

  test('Cursor 承接页渲染双路径与配置代码块', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/integrations', { waitUntil: 'domcontentloaded' });

    await page
      .getByTestId('integrations-page')
      .getByRole('link', { name: /接入 Cursor/ })
      .click();
    await expect(page.getByTestId('help-doc')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('help-doc-body')).toContainText('路径 A：云端项目（远程 MCP）');
    await expect(page.getByTestId('help-doc-body')).toContainText('CONTEXT_OS_API_BASE');
    await expect(
      page.getByTestId('help-doc-body').locator('pre code').first(),
    ).toBeVisible();

    const canonical = page.locator('link[rel="canonical"]');
    await expect(canonical).toHaveAttribute('href', '/integrations/cursor');

    expect(errors).toEqual([]);
  });

  test('FAQ 证据区可到达集成承接页，形成公开站互链闭环', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help/faq', { waitUntil: 'domcontentloaded' });

    await page
      .getByTestId('help-doc-body')
      .getByRole('link', { name: '本地 MCP', exact: true })
      .first()
      .click();
    await expect(page).toHaveURL(/\/integrations\/mcp$/, { timeout: 15_000 });
    await expect(page.getByTestId('help-doc-title')).toContainText('本地 MCP');
    await expect(page.getByTestId('help-doc-body')).toContainText('context-os-mcp');

    expect(errors).toEqual([]);
  });
});
