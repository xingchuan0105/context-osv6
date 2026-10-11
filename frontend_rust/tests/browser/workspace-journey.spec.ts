import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const WEB_BASE = `http://127.0.0.1:${Number(process.env.POC_WEB_PORT || 3200)}`;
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

async function gotoDashboard(page: Page, path = '/chat') {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, FIXTURE_BASE);
  await page.goto(path, { waitUntil: 'domcontentloaded' });
  // SSR 壳先于水合可见；交互前先等事件绑定完成。
  await page.waitForSelector('html[data-hydrated="1"]');
}

test.describe('项目分区与创建（E3.2）', () => {
  test.beforeEach(async ({ request }) => {
    await request.post(`${FIXTURE_BASE}/admin/reset`);
  });

  test('侧栏展示项目行，新建项目直达项目页并打开资料面板', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoDashboard(page, '/chat');

    // 1. 项目分区展示既有项目
    const item = page.getByTestId('project-item').filter({ hasText: '材料研发' });
    await expect(item).toBeVisible({ timeout: 15_000 });
    await expect(item).toContainText('材料研发知识库');

    // 2. 新建项目：自动命名占位，直达 /chat/p/:id?panel=sources
    await page.getByTestId('new-project-button').click();
    await expect(page).toHaveURL(/\/chat\/p\/ws-/);
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    await expect(page.getByTestId('workspace-side-rail')).toBeVisible();

    expect(errors).toEqual([]);
  });
});

test.describe('项目工作台控制台与持久资料/笔记（E3.2）', () => {
  test.beforeEach(async ({ request }) => {
    await request.post(`${FIXTURE_BASE}/admin/reset`);
  });

  test('按需打开资料与笔记，支持删除文档与添加笔记', async ({ page }) => {
    const errors = collectPageErrors(page);
    await gotoDashboard(page, '/chat/p/ws-materials');

    // 1. 验证 chat 外壳与项目侧栏
    await expect(page.getByTestId('chat-canvas')).toBeVisible();
    // 项目上下文默认展开资料栏
    await expect(page.getByTestId('workspace-side-rail')).toBeVisible();

    // 2. 验证持久文件列表与删除操作
    const docItem = page.getByTestId('workspace-doc-item').filter({ hasText: 'titanium-spec.pdf' });
    await expect(docItem).toBeVisible({ timeout: 15_000 });
    await expect(docItem).toHaveAttribute('data-status', 'completed');
    await expect(docItem).toContainText('就绪');

    await docItem.hover();
    await docItem.getByTestId('delete-doc-btn').click();
    await expect(page.getByTestId('workspace-doc-item')).toHaveCount(0, { timeout: 15_000 });

    // 3. 切换到工作区笔记 Tab
    await page.getByTestId('tab-notes').click();
    const noteItem = page.getByTestId('workspace-note-item').filter({ hasText: '周会讨论要点' });
    await expect(noteItem).toBeVisible();

    // 4. 添加新工作区笔记
    await page.getByTestId('btn-new-note').click();
    await page.getByTestId('note-title-input').fill('材料选型备忘');
    await page.locator('.note-editor-host [contenteditable="true"]').fill('优先选用 TC4 钛合金棒材。');
    await page.getByTestId('submit-note-btn').click();

    const newNoteItem = page.getByTestId('workspace-note-item').filter({ hasText: '材料选型备忘' });
    await expect(newNoteItem).toBeVisible({ timeout: 15_000 });

    expect(errors).toEqual([]);
  });

  // D1：processing 文档展示管道阶段 + 进度，而非裸「处理中」。
  test('processing document shows pipeline stage and progress', async ({ page, request }) => {
    await request.post(`${FIXTURE_BASE}/admin/docs-processing`);
    await gotoDashboard(page, '/chat/p/ws-materials');
    await page.getByTestId('tab-sources').click();
    const item = page.getByTestId('workspace-doc-item').filter({ hasText: 'metr-eval.pdf' });
    await expect(item).toBeVisible({ timeout: 15_000 });
    await expect(item).toHaveAttribute('data-status', 'processing');
    const status = item.locator('.rail-doc-status');
    await expect(status).toContainText('特征编译');
    await expect(status).toContainText('78/130');
    // processing 中文档不可勾选进检索范围
    await expect(item.getByTestId('doc-select')).toBeDisabled();
  });
});

test.describe('旧 dashboard 路由重定向（E3.2）', () => {
  test('/dashboard/:id/analyze 与 /dashboard/analytics 归入新 IA', async ({ page }) => {
    const errors = collectPageErrors(page);

    // 1. 旧 /dashboard/:id/analyze 重定向到项目页
    await gotoDashboard(page, '/dashboard/ws-materials/analyze');
    await expect(page).toHaveURL(/\/chat\/p\/ws-materials(\?.*)?$/, { timeout: 15_000 });

    // 2. 旧全局分析页并入 chat
    await gotoDashboard(page, '/dashboard/analytics');
    await expect(page).toHaveURL(/\/chat$/, { timeout: 15_000 });

    expect(errors).toEqual([]);
  });
});
