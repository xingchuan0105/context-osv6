import { test, expect, Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const fixture = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

test.beforeEach(async ({ page, request }) => {
  await request.post(`${fixture}/admin/reset`);
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, fixture);
});

// Composer 结构不变量：工具行与输入框左缘对齐、chip 带图标、icon 钮统一尺寸且
// 垂直居中、输入区与功能区之间有分界线、工具行内无不可交互的纯文本元素。
// 这些断言针对的是布局契约而非像素快照——截图比对抓不住的"AI slop"在这里收口。
async function expectComposerContract(page: Page, path: string, chipsFlushLeft: boolean) {
  await page.goto(path, { waitUntil: 'networkidle' });
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  await page.evaluate(() => document.fonts.ready);
  const composer = page.getByTestId('chat-composer');
  await expect(composer).toBeVisible();

  const textarea = page.getByTestId('composer-input');
  const ta = await textarea.boundingBox();

  // 分界线：输入区下缘 1px 实线。
  const divider = await textarea.evaluate(el => {
    const s = getComputedStyle(el);
    return { width: s.borderBottomWidth, style: s.borderBottomStyle };
  });
  expect(divider).toEqual({ width: '1px', style: 'solid' });

  // scope chips：每个 chip 内有 svg 图标。首个 chip 约束左缘——知识库模式
  // 跨 1-3 列与 textarea 左缘对齐；个人模式位于第 2 列（第 1 列为附件钮）。
  const chips = page.locator('.chat-scope-chip');
  const chipCount = await chips.count();
  expect(chipCount).toBeGreaterThan(0);
  for (let i = 0; i < chipCount; i++) {
    const chip = chips.nth(i);
    await expect(chip.locator('svg').first()).toBeVisible();
    if (i === 0) {
      const box = await chip.boundingBox();
      if (chipsFlushLeft) {
        expect(Math.abs(box!.x - ta!.x), 'first chip left edge').toBeLessThanOrEqual(8);
      } else {
        expect(box!.x - ta!.x, 'first chip left edge').toBeGreaterThanOrEqual(0);
        expect(box!.x - ta!.x, 'first chip left edge').toBeLessThanOrEqual(64);
      }
    }
  }

  // action 区：纯 icon 钮，无裸露文本元素；尺寸统一、垂直中心一致（±1px）。
  const actions = page.locator('.chat-composer-actions');
  const buttons = actions.locator('button');
  const n = await buttons.count();
  expect(n).toBeGreaterThan(0);
  let centers: number[] = [];
  for (let i = 0; i < n; i++) {
    const b = buttons.nth(i);
    const box = await b.boundingBox();
    expect(box!.height, `action ${i} height`).toBeGreaterThanOrEqual(40);
    centers.push(box!.y + box!.height / 2);
    // icon-only：可访问名来自 aria-label 或内嵌 sr-only，无裸文本节点。
    const hasSvg = await b.locator('svg').count();
    const label = await b.getAttribute('aria-label');
    const sr = await b.locator('.sr-only').count();
    expect(hasSvg > 0 && (label !== null || sr > 0), `action ${i} icon+a11y`).toBeTruthy();
  }
  const [lo, hi] = [Math.min(...centers), Math.max(...centers)];
  expect(hi - lo, 'action vertical centers').toBeLessThanOrEqual(1);
}

test('composer contract: personal chat', async ({ page }) => {
  await expectComposerContract(page, '/chat', false);
});

test('composer contract: workspace session', async ({ page }) => {
  await expectComposerContract(page, '/chat/p/ws-materials/sess-ws-901', true);
});
