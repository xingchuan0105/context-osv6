import { test, expect, type Page, type BrowserContext } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

// 多标签一致性：同一浏览器上下文两个标签页，A 页产生的会话在 B 页
// 重新加载会话列表后可见（不要求实时推送同步——当前架构无跨页订阅，
// 一致性锚点是持久化 + 再拉取）。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

async function openChatTab(context: BrowserContext, apiBase = FIXTURE_BASE): Promise<Page> {
  const page = await context.newPage();
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, apiBase);
  await page.goto('/chat', { waitUntil: 'domcontentloaded' });
  await expect(page.getByTestId('chat-composer')).toHaveAttribute('data-ready', 'true');
  return page;
}

test.beforeEach(async ({ request }) => {
  await request.post(`${FIXTURE_BASE}/admin/reset`);
});

test.describe('多标签一致性', () => {
  test('A 页新会话在 B 页重载后可见', async ({ context }) => {
    // /case/feedback 流落到 sess-history（非种子 id）→ 进入动态会话列表。
    const pageA = await openChatTab(context, `${FIXTURE_BASE}/case/feedback`);
    const pageB = await openChatTab(context);

    const title = '跨标签页出现的会话';
    await pageA.getByTestId('composer-input').fill(title);
    await pageA.getByTestId('send-button').click();
    await expect(pageA).toHaveURL(/\/chat\/sess-history/, { timeout: 60_000 });
    await expect(
      pageA.locator("[data-testid='chat-message'][data-role='assistant']").last(),
    ).toContainText(/\S+/, { timeout: 60_000 });

    await pageB.reload({ waitUntil: 'networkidle' });
    await expect(
      pageB.getByTestId('session-item').filter({ hasText: title }),
    ).toBeVisible({ timeout: 30_000 });
  });
});
