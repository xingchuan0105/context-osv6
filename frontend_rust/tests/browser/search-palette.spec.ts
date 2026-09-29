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

test.describe('B11 搜索命令面板', () => {
  test('空查询：最近会话 + 命令组 + 键位提示', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await page.getByTestId('navigation-search').click();
    await expect(page.getByTestId('search-palette-input')).toBeVisible();

    // 空查询：fixture 3 条会话全列（不足 5 条即列全部），无项目区
    const items = page.getByTestId('search-palette-item');
    await expect(items).toHaveCount(3 + 5, { timeout: 15_000 });
    const groups = page.locator('.search-palette-group');
    await expect(groups).toHaveCount(2);
    await expect(groups.nth(0)).toHaveText('最近');
    await expect(groups.nth(1)).toHaveText('命令');
    // 项目内会话带所属项目副标题
    await expect(
      items.filter({ hasText: '合金强度分析' }).getByTestId('search-palette-sub'),
    ).toHaveText('材料研发知识库');
    // 命令组五项
    for (const label of ['新对话', '新建项目', '设置', '用量查询', '分享管理']) {
      await expect(items.filter({ hasText: label })).toHaveCount(1);
    }
    // 键位提示 footer
    await expect(page.locator('.search-palette-footer')).toContainText('Esc');
    expect(errors).toEqual([]);
  });

  test('有结果：三组分区与 canonical 跳转；Esc 关闭归还焦点', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await page.getByTestId('navigation-search').click();
    const input = page.getByTestId('search-palette-input');
    await expect(input).toBeVisible();

    // 命令名也参与过滤：「材料」命中项目+项目内会话（会话副标题同含项目名，
    // 用 label 元素区分两类命中）
    await input.fill('材料');
    const items = page.getByTestId('search-palette-item');
    await expect(
      page.locator('.search-palette-item-label', { hasText: '材料研发知识库' }),
    ).toHaveCount(1);
    await expect(items.filter({ hasText: '合金强度分析' })).toHaveCount(1);
    await expect(page.locator('.search-palette-group').nth(0)).toHaveText('项目');

    // 键盘：↓ 移到第二项（项目内会话），Enter 打开 canonical 路由
    await input.press('ArrowDown');
    await expect(items.nth(1)).toHaveAttribute('data-active', 'true');
    await input.press('Enter');
    // 项目上下文进入时自动开资料面板（canonical 允许 ?panel=sources）
    await expect(page).toHaveURL(/\/chat\/p\/ws-materials\/sess-ws-901/);
    await expect(page.getByTestId('search-palette')).toBeHidden();

    // Esc 关闭并把焦点归还触发图标
    await page.getByTestId('navigation-search').click();
    await expect(input).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('search-palette')).toBeHidden();
    await expect(page.getByTestId('navigation-search')).toBeFocused();
    expect(errors).toEqual([]);
  });

  test('无结果态与命令跳转（设置 / 用量 / 分享管理落在 canonical）', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/chat');
    await page.getByTestId('navigation-search').click();
    const input = page.getByTestId('search-palette-input');
    await input.fill('不存在的项目xyz');
    // 命令也不匹配 → 空态
    await expect(page.getByTestId('search-empty')).toBeVisible();
    await expect(page.getByTestId('search-palette-item')).toHaveCount(0);

    // 命令项可被查询命中并跳转 canonical 路由
    await input.fill('用量');
    await page.getByTestId('search-palette-item').filter({ hasText: '用量查询' }).click();
    await expect(page).toHaveURL(/\/usage$/);
    await expect(page.getByTestId('usage-page')).toBeVisible({ timeout: 15_000 });
    expect(errors).toEqual([]);
  });

  test('深层页（AppShell）rail 图标可唤起；Cmd+K 全局唤起', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/usage');
    await expect(page.getByTestId('usage-page')).toBeVisible({ timeout: 15_000 });
    await page.getByTestId('navigation-search').click();
    await expect(page.getByTestId('search-palette-input')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('search-palette')).toBeHidden();

    // Cmd/Ctrl+K 唤起（Esc 后焦点已归还触发器，处于非输入控件上下文）
    await page.keyboard.press('ControlOrMeta+k');
    await expect(page.getByTestId('search-palette-input')).toBeVisible();
    expect(errors).toEqual([]);
  });
});
