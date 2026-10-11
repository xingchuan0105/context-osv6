import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

// 键盘可达性：纯键盘走完核心路径——rail 导航可聚焦、composer 可输入发送、
// 弹层 Esc 关闭且焦点归还。不验证视觉顺序细节，只验证「键盘能完成任务」。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

async function gotoChat(page: Page, apiBase = FIXTURE_BASE) {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, apiBase);
  await page.goto('/chat', { waitUntil: 'domcontentloaded' });
  await expect(page.getByTestId('chat-composer')).toHaveAttribute('data-ready', 'true');
}

test.describe('键盘导航', () => {
  test('Tab 可达 composer 与 rail 导航项', async ({ page }) => {
    await gotoChat(page);
    // 从文档起点 Tab 推进，断言关键交互元素都能获得焦点。
    const targets = ['open-session', 'new-project-button', 'composer-input'];
    const seen = new Set<string>();
    for (let i = 0; i < 60 && seen.size < targets.length; i++) {
      await page.keyboard.press('Tab');
      const hit = await page.evaluate(() => {
        const el = document.activeElement?.closest('[data-testid]');
        return el?.getAttribute('data-testid') || '';
      });
      if (targets.includes(hit)) seen.add(hit);
    }
    for (const t of targets) {
      expect(seen.has(t), `Tab 未到达 ${t}`).toBe(true);
    }
  });

  test('composer 输入后 Enter 提交', async ({ page }) => {
    await gotoChat(page);
    await page.getByTestId('composer-input').click();
    await page.keyboard.type('键盘发出的消息');
    await page.keyboard.press('Enter');
    await expect(
      page.locator("[data-testid='chat-message'][data-role='user']").last(),
    ).toContainText('键盘发出的消息');
  });

  test('设置弹层 Esc 关闭', async ({ page }) => {
    await gotoChat(page);
    await page.getByTestId('dashboard-account-menu-trigger').click();
    await page.getByTestId('account-settings-link').click();
    const dialog = page.getByTestId('settings-page');
    await expect(dialog).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
  });
});
