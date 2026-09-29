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

test.describe('B12 表单与打磨', () => {
  test('注册页无确认密码字段，显示/隐藏切换可键盘操作', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/register', { waitUntil: 'networkidle' });

    await expect(page.getByTestId('register-confirm-password')).toHaveCount(0);

    const password = page.getByTestId('register-password');
    const toggle = page.getByTestId('register-password-toggle');
    await expect(password).toHaveAttribute('type', 'password');
    await expect(toggle).toHaveAttribute('aria-pressed', 'false');

    // 键盘可达：聚焦切换钮并按 Enter
    await toggle.focus();
    await page.keyboard.press('Enter');
    await expect(password).toHaveAttribute('type', 'text');
    await expect(toggle).toHaveAttribute('aria-pressed', 'true');

    await toggle.press('Enter');
    await expect(password).toHaveAttribute('type', 'password');

    expect(errors).toEqual([]);
  });

  test('失焦校验：邮箱格式与密码长度在 blur 时给字段级提示', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/register', { waitUntil: 'networkidle' });

    // 未触碰时不显示错误
    await expect(page.getByTestId('register-email-error')).toHaveCount(0);
    await expect(page.getByTestId('register-password-error')).toHaveCount(0);

    await page.getByTestId('register-email').fill('not-an-email');
    await page.getByTestId('register-email').blur();
    await expect(page.getByTestId('register-email-error')).toBeVisible();
    await expect(page.getByTestId('register-email')).toHaveAttribute('aria-invalid', 'true');

    // 改正后错误消失（输入即清）
    await page.getByTestId('register-email').fill('a@b.co');
    await expect(page.getByTestId('register-email-error')).toHaveCount(0);

    await page.getByTestId('register-password').fill('short');
    await page.getByTestId('register-password').blur();
    await expect(page.getByTestId('register-password-error')).toBeVisible();
    await page.getByTestId('register-password').fill('longenough1');
    await expect(page.getByTestId('register-password-error')).toHaveCount(0);

    expect(errors).toEqual([]);
  });

  test('登录页密码可见性切换存在且默认可聚焦', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'networkidle' });
    const toggle = page.getByTestId('login-password-toggle');
    await expect(toggle).toBeVisible();
    await expect(page.getByTestId('login-password')).toHaveAttribute('type', 'password');
    await toggle.click();
    await expect(page.getByTestId('login-password')).toHaveAttribute('type', 'text');
  });

  test('帮助中心分组渲染、整卡可点、搜索过滤', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoApp(page, '/help');

    await expect(page.getByTestId('help-group-guides')).toBeVisible();
    await expect(page.getByTestId('help-group-integrations')).toBeVisible();
    await expect(page.getByTestId('help-group-account')).toBeVisible();

    // 整卡可点：卡片描述区点击命中 stretched-link 覆盖层（::after 属主链接）
    await page.getByTestId('help-card-write').locator('.help-card-desc').click({ force: true });
    await expect(page).toHaveURL(/\/help\/write$/);
    await page.goBack();
    await expect(page.getByTestId('help-page')).toBeVisible();

    // 搜索过滤：命中标题/描述，未命中卡隐藏，组随成员显隐
    await page.getByTestId('help-search-input').fill('mcp');
    await expect(page.getByTestId('help-card-mcp')).toBeVisible();
    await expect(page.getByTestId('help-card-write')).toBeHidden();
    await expect(page.getByTestId('help-group-guides')).toBeHidden(); // 组内卡片全部隐藏时整组隐藏
    await expect(page.getByTestId('help-empty')).toBeHidden();

    await page.getByTestId('help-search-input').fill('不存在的主题词');
    await expect(page.getByTestId('help-empty')).toBeVisible();

    expect(errors).toEqual([]);
  });

  test('删除会话先弹确认框，确认后才发删除请求；取消不发', async ({ page }) => {
    const errors = collectPageErrors(page);
    let deleteCalls = 0;
    await page.route('**/api/v1/chat/sessions/*', (route) => {
      if (route.request().method() === 'DELETE') deleteCalls++;
      return route.continue();
    });
    await gotoApp(page, '/chat');
    const item = page.getByTestId('session-item').filter({ hasText: '夹具会话' });
    await expect(item).toBeVisible({ timeout: 15_000 });
    await item.hover();
    await item.getByTestId('delete-session').click();

    // 确认框打开，未发请求
    await expect(page.getByTestId('delete-session-dialog')).toBeVisible();
    expect(deleteCalls).toBe(0);

    // 取消：框关闭、无请求
    await page.getByTestId('delete-session-dialog').getByRole('button', { name: '取消' }).click();
    await expect(page.getByTestId('delete-session-dialog')).toBeHidden();
    expect(deleteCalls).toBe(0);

    // 再次打开并确认：发出 DELETE
    await item.hover();
    await item.getByTestId('delete-session').click();
    await page.getByTestId('delete-session-confirm').click();
    await expect.poll(() => deleteCalls).toBe(1);
    await expect(page.getByTestId('delete-session-dialog')).toBeHidden();

    expect(errors).toEqual([]);
  });
});
