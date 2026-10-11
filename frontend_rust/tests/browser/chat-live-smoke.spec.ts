import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';
import { LIVE_API_BASE, obtainLiveJwt } from './live-auth';
import { cleanupRunData } from './live-scope';

const LIVE_ENABLED = process.env.LIVE_BACKEND === '1';
const API_BASE = LIVE_API_BASE;

test.skip(!LIVE_ENABLED, 'set LIVE_BACKEND=1 to run against a live context-os-api');

// Quick Chat 会产生真实会话，本批数据收尾清理。
test.afterAll(async ({ request }) => {
  await cleanupRunData(request);
});

async function gotoChat(page: Page, apiBase: string, path = '/chat') {
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ =
      base;
  }, apiBase);
  await page.goto(path, { waitUntil: 'domcontentloaded' });
  await expect(page.getByTestId('chat-canvas')).toBeVisible();
}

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

test.describe('live backend smoke', () => {
  test('无 token 时 composer 显示登录门控', async ({ page }) => {
    const errors = collectPageErrors(page, [/Failed to load resource.*401/]);
    await gotoChat(page, API_BASE);

    await expect(page.getByTestId('composer-auth-gate')).toBeVisible();
    await expect(page.getByTestId('composer-signin-link')).toBeVisible();

    expect(errors).toEqual([]);
  });

  test('Next 同键存储走一轮真实 Quick Chat', async ({ page, request }) => {
    const errors = collectPageErrors(page);
    const token = await obtainLiveJwt(request);
    await seedNextAuth(page, token);
    await gotoChat(page, API_BASE);

    // 需要足够长的回答让 live-answer 流式窗口可观测：
    // 「只回答：pong」会在首个 token 与 done 间极速完成，轮询只能见到空气泡。
    await page.getByTestId('composer-input').fill('用三句话解释为什么会下雨。');
    await page.getByTestId('send-button').click();

    await expect(page).toHaveURL(/\/chat\/[0-9a-fA-F-]{8,}$/, { timeout: 60_000 });

    // 流式中途 live-answer 有内容；Done 后卸载，答案移入 appended 消息
    const liveAnswer = page.getByTestId('live-answer');
    await expect(liveAnswer).not.toHaveText('', { timeout: 120_000 });
    const answerText = ((await liveAnswer.textContent()) || '').trim();
    expect(answerText.length).toBeGreaterThan(0);

    const doneAnswer = page
      .locator("[data-testid='chat-message'][data-role='assistant']")
      .last();
    // B10：live 气泡卸载 + 答案移交 appended message 即完成
    await expect(doneAnswer).toContainText(answerText.slice(0, 16), {
      timeout: 120_000,
    });

    const thinking = doneAnswer.locator('.chat-thinking');
    if (await thinking.isVisible()) {
      const thinkingText = ((await thinking.textContent()) || '').trim();
      if (thinkingText.length > 0) {
        const answerBody = doneAnswer.locator('.chat-message-content');
        for (const step of thinkingText.split('\n').filter((s) => s.trim().length > 3)) {
          await expect(answerBody).not.toContainText(step.trim());
        }
      }
    }
    await expect(doneAnswer).not.toContainText('[retrieval_summary]');
    await expect(doneAnswer).not.toContainText('DSML');

    expect(errors).toEqual([]);
  });
});
