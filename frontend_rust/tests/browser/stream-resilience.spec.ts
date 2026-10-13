import { test, expect, type Page } from '@playwright/test';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { seedNextAuth } from './auth-seed';

// 流韧性三件套：
// - 字节边界（llm-stream-tck 思路）：同一 SSE 按 n=1/3/113 字节切片，
//   断言组装结果一致——UTF-8 跨包、事件跨包只在此层暴露。
// - 确定性取消（deepseek-harness sidecar 思路）：/hang/:n 把流停在固定块位，
//   停摆→点停止→服务端 aborted=true，不依赖真实 LLM 时延。
// - 瞬时错误重试：/case/flaky 首发 503，错误面出现后重发成功。

const WEB_BASE = `http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}`;
const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;
const here = dirname(fileURLToPath(import.meta.url));

const assistantAnswer = (page: Page) =>
  page.locator("[data-testid='chat-message'][data-role='assistant']").last();
const answerBody = (page: Page) => assistantAnswer(page).locator('.chat-message-content');

async function gotoChat(page: Page, apiBase: string) {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, apiBase);
  await page.goto('/chat', { waitUntil: 'domcontentloaded' });
  await expect(page.getByTestId('chat-composer')).toHaveAttribute('data-ready', 'true');
}

async function send(page: Page, text: string) {
  await page.getByTestId('composer-input').fill(text);
  await page.getByTestId('send-button').click();
}

test.beforeEach(async ({ request }) => {
  await request.post(`${FIXTURE_BASE}/admin/reset`);
});

test.describe('SSE 字节边界一致性', () => {
  // done.payload.answer 的首尾标记：任一切片档都必须完整组装出它们。
  const HEAD_MARK = '流式数据管道的核心目标';
  const TAIL_MARK = '退化成早已演练过的常规操作';

  for (const n of [1, 3, 113]) {
    test(`n=${n} 字节切片组装出完整答案`, async ({ page }) => {
      await gotoChat(page, `${FIXTURE_BASE}/bytes/${n}`);
      await send(page, '讲一讲流式管道的工程取舍');
      await expect(answerBody(page)).toContainText(HEAD_MARK, { timeout: 120_000 });
      await expect(answerBody(page)).toContainText(TAIL_MARK);
      // 中文无空格分词：以非空白字符数衡量组装完整度（全文 3000+ 字）。
      const text = await answerBody(page).innerText();
      expect(text.replace(/\s/g, '').length).toBeGreaterThan(2000);
      await expect(page.getByTestId('live-answer')).toHaveCount(0);
    });
  }
});

test.describe('确定性流式控制', () => {
  test('停摆流在固定块位取消，服务端确认 aborted', async ({ page, request }) => {
    await gotoChat(page, `${FIXTURE_BASE}/hang/40`);
    await send(page, '挂起在第四十块');
    // 40 块之前文本仍在合法增长；收敛判据是「长度停止变化」——
    // 停摆成立时必然收敛，未停摆则始终 false 直至超时。
    const live = page.getByTestId('live-answer');
    await expect(live).toContainText(/\S{8}/, { timeout: 30_000 });
    await expect
      .poll(
        async () => {
          const a = (await live.innerText()).length;
          await page.waitForTimeout(400);
          return a === (await live.innerText()).length;
        },
        { timeout: 20_000, intervals: [500] },
      )
      .toBe(true);
    await page.getByTestId('stop-button').click();
    await expect(page.getByTestId('stop-button')).toBeHidden();
    await expect(page.getByTestId('composer-input')).toBeEnabled();
    // 客户端 AbortController 断流到 TCP close 传回夹具存在链路延迟，轮询收敛。
    await expect
      .poll(async () => {
        const state = await (await request.get(`${FIXTURE_BASE}/admin/state`)).json();
        return state.aborted;
      }, { timeout: 5_000, intervals: [200] })
      .toBe(true);
    await request.post(`${FIXTURE_BASE}/admin/resume-stream`);
  });

  test('首发 503 出错误面，重新生成走完整流', async ({ page }) => {
    await gotoChat(page, `${FIXTURE_BASE}/case/flaky`);
    await send(page, '第一次会被拒');
    await expect(page.getByTestId('live-retry-row')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('composer-input')).toBeEnabled();
    await page.getByTestId('regenerate-answer-button').click();
    await expect(answerBody(page)).toContainText('流式数据管道', { timeout: 120_000 });
    await expect(page.getByTestId('live-answer')).toHaveCount(0);
  });
});

test.describe('流式中交互', () => {
  // W0 回归：复位 Effect 曾跟随整个 model 信号，流式中每个事件都把手动态
  // 打回默认展开——用户点收起后下一事件即回弹。/steps/:ms 逐帧事件流 +
  // 拉宽节拍让「点击后仍有后续事件」这一窗口确定性成立。
  test('流式中收起进度条，后续事件不再回弹', async ({ page }) => {
    await gotoChat(page, `${FIXTURE_BASE}/steps/400`);
    await send(page, '收起后事件继续');
    const bar = page.getByTestId('thinking-bar');
    await expect(bar).toHaveAttribute('data-collapsed', 'false', { timeout: 15_000 });
    await page.getByTestId('progress-toggle').click();
    await expect(bar).toHaveAttribute('data-collapsed', 'true');
    // 之后仍有若干事件到达（400ms/帧 × 余下帧）；采样期间不得回弹，
    // 终态 Done 后 live 条卸载（count=0）即结束采样。
    for (let i = 0; i < 20; i++) {
      if ((await bar.count()) === 0) break;
      expect(await bar.getAttribute('data-collapsed')).toBe('true');
      await page.waitForTimeout(150);
    }
    // 流确实走完：终态答案出现
    await expect(answerBody(page)).toContainText('这是分步流的答案', { timeout: 15_000 });
  });
});

test.describe('录制回放', () => {
  const replayFile = join(here, '..', 'fixtures', 'replay', 'quick-chat.json');
  test.skip(!existsSync(replayFile), 'run tools/record-golden.mjs first');

  test('真实录制流按原切分点回放并落库', async ({ page }) => {
    const recorded = JSON.parse(readFileSync(replayFile, 'utf8')) as {
      chunks: string[];
      session_id: string;
      answer: string;
    };
    await gotoChat(page, `${FIXTURE_BASE}/replay/quick-chat`);
    await send(page, 'golden replay');
    await expect(answerBody(page)).toContainText(
      recorded.answer.trim().slice(0, 20),
      { timeout: 60_000 },
    );
    // 回放走 persistTurn：reload 后消息从 /messages 读回（回填链路同真后端）。
    await page.reload({ waitUntil: 'networkidle' });
    await expect(page.getByTestId('chat-canvas')).toContainText(
      recorded.answer.trim().slice(0, 20),
    );
  });
});
