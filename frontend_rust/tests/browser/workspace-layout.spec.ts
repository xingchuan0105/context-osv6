import { test, expect } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const fixture = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

test.beforeEach(async ({ page, request }) => {
  await request.post(`${fixture}/admin/reset`);
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, fixture);
});

for (const theme of ['light', 'dark']) {
for (const width of [390, 768, 1280, 1440]) {
  test(`workspace notes and chat drafts survive panel changes at ${width}px ${theme}`, async ({ page }) => {
    await page.addInitScript(theme => localStorage.setItem('avrag.ui.theme.v1', theme), theme);
    await page.setViewportSize({ width, height: 720 });
    await page.goto('/chat/p/ws-materials', {waitUntil:'networkidle'});
    await expect(page.locator('.app-context-title')).toHaveText('材料研发知识库');
    await page.evaluate(() => document.fonts.ready);
    for (const control of await page.locator('.app-context-bar button, .app-context-bar a').all()) {
      if (!await control.isVisible()) continue;
      const box = await control.boundingBox();
      expect(box!.x + box!.width, await control.getAttribute('data-testid') || 'header action').toBeLessThanOrEqual(width);
    }
    const panel = page.getByTestId('workspace-side-rail');
    await expect(page.getByTestId('workspace-open-panel')).toBeEnabled();
    // 窄屏抽屉打开后 composer 处于 inert 区，先写入草稿再开面板
    await page.getByTestId('composer-input').fill('保留工作区问题');
    // 项目上下文默认展开资料栏（≥1200px 停靠模式）；窄屏抽屉默认关闭
    if (width >= 1200) {
      await expect(panel).toBeVisible();
      // 停靠模式下面板在文档流中推挤画布，不得覆盖 composer
      const [panelBox, composerBox] = await Promise.all([
        panel.boundingBox(),
        page.getByTestId('composer-input').boundingBox(),
      ]);
      expect(composerBox!.x + composerBox!.width).toBeLessThanOrEqual(panelBox!.x + 1);
      expect(panelBox!.x + panelBox!.width).toBeLessThanOrEqual(width + 1);
    } else {
      await expect(panel).toBeHidden();
      await page.getByTestId('workspace-open-panel').click();
      await expect(panel).toBeVisible();
    }
    await page.getByTestId('tab-notes').click();
    await page.getByTestId('btn-new-note').click();
    await expect(page.getByTestId('note-dialog')).toBeVisible();
    await page.getByTestId('note-title-input').fill('未保存的笔记');
    await page.locator('.note-editor-host [contenteditable="true"]').fill('切换分区后仍保留正文。');
    await expect(page.getByTestId('note-content-input')).toBeHidden();
    // Esc 关闭笔记弹窗，草稿保留；面板可继续切 tab
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('note-dialog')).toBeHidden();
    await page.getByTestId('tab-sources').click();
    await expect(page.getByTestId('workspace-doc-item').first()).toBeVisible();
    await page.getByTestId('tab-notes').click();
    await page.getByTestId('btn-new-note').click();
    await expect(page.getByTestId('note-title-input')).toHaveValue('未保存的笔记');
    await expect(page.locator('.note-editor-host [contenteditable="true"]')).toHaveText('切换分区后仍保留正文。');
    await page.keyboard.press('Escape');
    await page.getByTestId('workspace-panel-close').click();
    await expect(panel).toBeHidden();
    await expect(page.getByTestId('composer-input')).toHaveValue('保留工作区问题');
    await expect(page.getByTestId('note-draft-indicator')).toBeVisible();
    await page.getByTestId('workspace-open-panel').click();
    await expect(panel).toBeVisible();
    await page.getByTestId('btn-new-note').click();
    await expect(page.getByTestId('note-title-input')).toHaveValue('未保存的笔记');
    await page.screenshot({ path: `/tmp/context-rust-w2-visual/notes-${width}-${theme}.png`, animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('note-dialog')).toBeHidden();
    await page.getByTestId('workspace-panel-close').click();
    await expect(panel).toBeHidden();
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
    const send = await page.getByTestId('send-button').boundingBox();
    expect(send!.y + send!.height).toBeLessThanOrEqual(720);
    await page.screenshot({ path: `/tmp/context-rust-w2-visual/closed-${width}-${theme}.png`, animations: 'disabled' });
  });
}
}

test('note draft recovers after leaving and returning to its workspace', async ({ page }) => {
  await page.goto('/chat/p/ws-materials');
  await page.getByTestId('tab-notes').click();
  await page.getByTestId('btn-new-note').click();
  await page.getByTestId('note-title-input').fill('恢复笔记');
  await page.locator('.note-editor-host [contenteditable="true"]').fill('属于材料工作区');
  await page.keyboard.press('Escape');
  await page.getByTestId('app-topbar-brand').click();
  // 应用内确认框接管离开确认：先拦截，确认后才导航。
  await expect(page.getByTestId('unsaved-note-dialog')).toBeVisible();
  await page.getByTestId('unsaved-note-leave').click();
  await expect(page).toHaveURL(/\/chat$/);
  await page.goBack();
  await expect(page.getByTestId('note-title-input')).toHaveValue('恢复笔记');
  await expect(page.locator('.note-editor-host [contenteditable="true"]')).toHaveText('属于材料工作区');
  await page.getByTestId('submit-note-btn').click();
  await page.getByTestId('tab-notes').click();
  await expect(page.getByTestId('workspace-note-item').filter({ hasText: '恢复笔记' })).toBeVisible();
  await page.getByTestId('workspace-panel-close').click();
  await expect(page.getByTestId('note-draft-indicator')).toBeHidden();
});

test('editing a note saves through PUT and does not duplicate', async ({ page }) => {
  let putBody: any = null;
  let posts = 0;
  await page.route('**/api/v1/workspaces/ws-materials/notes', route => {
    if (route.request().method() === 'POST') { posts++; }
    return route.continue();
  });
  await page.route('**/api/v1/workspaces/ws-materials/notes/*', route => {
    if (route.request().method() === 'PUT') { putBody = route.request().postDataJSON(); }
    return route.continue();
  });
  await page.goto('/chat/p/ws-materials');
  await page.getByTestId('tab-notes').click();
  const item = page.getByTestId('workspace-note-item').filter({ hasText: '周会讨论要点' });
  await item.getByTestId('edit-note').click();
  await expect(page.getByTestId('note-dialog')).toBeVisible();
  await expect(page.getByTestId('note-title-input')).toHaveValue('周会讨论要点');
  await page.getByTestId('note-title-input').fill('周会讨论要点（修订）');
  await page.getByTestId('submit-note-btn').click();
  await expect(page.getByTestId('note-dialog')).toBeHidden();
  await expect(page.getByTestId('workspace-note-item').filter({ hasText: '周会讨论要点（修订）' })).toBeVisible({ timeout: 15_000 });
  expect(putBody?.title).toBe('周会讨论要点（修订）');
  expect(posts).toBe(0);
});

test('cancelling the file chooser keeps the upload dialog open', async ({ page }) => {
  await page.goto('/chat/p/ws-materials');
  await page.getByTestId('workspace-add-source').click();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  // 系统文件选择器弹出后用户点击取消：不触发 change、不上传、弹窗与路由都不变
  const [chooser] = await Promise.all([
    page.waitForEvent('filechooser'),
    page.getByTestId('upload-chip-file').click(),
  ]);
  expect(chooser).toBeTruthy();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  await expect(page.getByTestId('source-dropzone')).toBeVisible();
  await expect(page).toHaveURL(/\/chat\/p\/ws-materials/);
  expect(await page.getByTestId('workspace-file-input').evaluate((el: HTMLInputElement) => el.files?.length ?? 0)).toBe(0);
});

test('add source dialog accepts file selection and preserves transfer errors', async ({ page }) => {
  let completed = 0;
  await page.route('**/upload/*', route => route.fulfill({ status: 503, body: 'transfer failed' }));
  await page.route('**/api/v1/documents/*/complete-upload', route => { completed++; return route.continue(); });
  await page.goto('/chat/p/ws-materials');
  await expect(page.getByTestId('workspace-side-rail')).toBeVisible();
  await page.getByTestId('workspace-add-source').click();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  await expect(page.getByTestId('source-dropzone')).toBeVisible();
  await page.getByTestId('workspace-file-input').setInputFiles({ name: 'workspace.txt', mimeType: 'text/plain', buffer: Buffer.from('Persistent workspace source') });
  // 选择文件即开始上传；传输失败保留弹窗供重试
  await expect(page.getByTestId('project-action-error')).toContainText('transfer failed');
  expect(completed).toBe(0);
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
});
