import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

// 会话中途过期：页面已正常加载（会话列表、composer 就绪），发送时 401——
// 断言错误面出现且 composer 恢复可用，而不是卡死在流式态或白屏。
// 现状语义是「错误面 + 重新生成」，不是强制跳登录；若以后改为跳登录，
// 本用例的失败形态会精确指出行为分叉点。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

test.describe('会话中途过期', () => {
  test('已加载页面发送遇 401 出错误面', async ({ page }) => {
    await seedNextAuth(page, 'poc-test-token');
    // /case/401 前缀：GET 走通用分支（正常），仅 POST /chat 返回 401。
    await page.addInitScript((base) => {
      (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
    }, `${FIXTURE_BASE}/case/401`);
    await page.goto('/chat', { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('chat-composer')).toHaveAttribute('data-ready', 'true');
    await expect(page.getByTestId('session-item').first()).toBeVisible();

    await page.getByTestId('composer-input').fill('此刻 token 已失效');
    await page.getByTestId('send-button').click();
    await expect(page.getByTestId('live-retry-row')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('composer-input')).toBeEnabled();
  });
});
