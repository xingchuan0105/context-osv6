import {test, expect, type Page, type APIRequestContext} from '@playwright/test';
import {LIVE_API_BASE, obtainLiveJwt} from './live-auth';
import {cleanupRunData, trackWorkspace} from './live-scope';
import {seedNextAuth} from './auth-seed';
import {mkdirSync} from 'node:fs';

test.skip(process.env.LIVE_BACKEND !== '1', 'Real backend requires explicit opt-in');

// 本批创建的工作区/会话在收尾删除：共享测试账号上的残留会污染计数断言。
test.afterAll(async ({request}) => {
  await cleanupRunData(request);
});

// Done 后答案由 appended message 承载（live-answer 仅在流式/取消/错误时存在）。
const assistantAnswer = (page: Page) =>
  page.locator("[data-testid='chat-message'][data-role='assistant']").last();
const evidence = '/tmp/context-rust-real-journey';
test.beforeEach(async ({page}) => {
  mkdirSync(evidence, {recursive:true});
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, LIVE_API_BASE);
});
async function signIn(page:Page, request:APIRequestContext) {
  await seedNextAuth(page, await obtainLiveJwt(request));
}
async function newWorkspace(page:Page, request:APIRequestContext) {
  await signIn(page, request);
  await page.goto('/chat', {waitUntil:'networkidle'});
  await page.getByTestId('new-project-button').click();
  await expect(page).toHaveURL(/\/chat\/p\/[0-9a-f-]+/);
  await expect(page.locator('.app-context-title')).not.toHaveText('');
  const url = page.url();
  trackWorkspace(url);
  return url;
}

test('real UI login and Excel/PPT attachments enter only the current turn', async ({page, request}) => {
  await obtainLiveJwt(request);
  await page.goto('/login', {waitUntil:'networkidle'});
  await page.getByTestId('login-email').fill(process.env.E2E_TEST_USER_EMAIL || 'e2e-test@example.com');
  await page.getByTestId('login-password').fill(process.env.E2E_TEST_USER_PASSWORD || 'E2eTest123!');
  await page.getByTestId('login-submit').click();
  await expect(page).toHaveURL(/\/chat$/);
  await expect(page.getByTestId('scope-cap-rag')).toHaveCount(0);
  const indexRequests:string[] = [];
  page.on('request', req => { if (/\/documents|\/reindex|\/files(?:\/|$)/.test(new URL(req.url()).pathname)) indexRequests.push(req.url()); });
  await page.getByTestId('turn-attachment-input').setInputFiles(['../fixtures/live-office/inventory.xlsx', '../fixtures/live-office/delivery.pptx']);
  await expect(page.getByTestId('turn-attachment-item')).toHaveCount(2, {timeout:60000});
  await expect(page.getByTestId('turn-attachment-error')).toBeHidden();
  const sent = page.waitForRequest(req => req.method() === 'POST' && req.url().includes('/chat') && !!req.postDataJSON()?.attachments);
  await page.getByTestId('composer-input').fill('Read both attachments. What are the Cedar units and the delivery label?');
  await page.getByTestId('send-button').click();
  const body = (await sent).postDataJSON();
  expect(body.capabilities).toEqual([]);
  expect(body.attachments).toHaveLength(2);
  expect(JSON.stringify(body.attachments)).toContain('137');
  expect(JSON.stringify(body.attachments)).toContain('Violet Harbor');
  await expect(assistantAnswer(page)).toContainText('137', {timeout:120000});
  await expect(assistantAnswer(page)).toContainText('Violet Harbor');
  await expect(page.getByTestId('turn-attachment-item')).toHaveCount(0);
  expect(indexRequests).toEqual([]);
  await page.screenshot({path:`${evidence}/office-answer.png`});
  const next = page.waitForRequest(req => req.method() === 'POST' && req.url().includes('/chat') && !!req.postDataJSON()?.query);
  await page.getByTestId('composer-input').fill('Reply with OK.');
  await page.getByTestId('send-button').click();
  expect((await next).postDataJSON().attachments ?? []).toEqual([]);
  await expect(page.getByTestId('live-answer')).toHaveCount(0, {timeout:120000});
  await expect(assistantAnswer(page)).toContainText('OK');
});

test('real long answer grows before completion and survives history reload', async ({page, request}) => {
  await signIn(page, request);
  await page.goto('/chat', {waitUntil:'networkidle'});
  await page.getByTestId('composer-input').fill('Write a detailed 2000 word explanation of how rain forms.');
  const started = Date.now();
  const response = page.waitForResponse(res => res.request().method() === 'POST' && res.headers()['content-type']?.includes('text/event-stream'));
  await page.getByTestId('send-button').click();
  const stream = await response;
  expect(stream.status()).toBe(200);
  await expect(page.getByTestId('live-answer')).toContainText(/\S{8}/, {timeout:30000});
  const firstTextMs = Date.now()-started;
  await expect(page.getByTestId('stop-button')).toBeVisible();
  const firstLength = (await page.getByTestId('live-answer').innerText()).length;
  await expect.poll(async () => (await page.getByTestId('live-answer').innerText()).length, {timeout:20000}).toBeGreaterThan(firstLength+80);
  await expect(page.getByTestId('stop-button')).toBeVisible();
  await expect(page.getByTestId('live-answer')).toHaveCount(0, {timeout:150000});
  // 只取正文容器：innerText 含角色名/操作行（复制/赞/踩/重新生成），
  // 而 reload 后操作行的拼接形式不同，会污染尾部切片断言。
  const answer = await assistantAnswer(page).locator('.chat-message-content').innerText();
  expect(answer.split(/\s+/).length).toBeGreaterThan(1000);
  const events = (await stream.text()).split('\n').filter(line => line.startsWith('data:')).map(line => JSON.parse(line.slice(5)));
  expect(events.filter(event => event.event === 'error')).toEqual([]);
  expect(events.some(event => event.event === 'done')).toBe(true);
  expect(events.filter(event => event.event === 'token').length).toBeGreaterThan(2);
  expect(answer).not.toMatch(/final_answer|DSML|<code language|skill_request/);
  console.log('Long answer evidence:', {firstTextMs, elapsedMs:Date.now()-started, words:answer.split(/\s+/).length,
    answerDeltas:events.filter(event => event.event === 'token').length});
  await page.screenshot({path:`${evidence}/long-answer.png`});
  const ending = answer.trim().slice(-100);
  await page.reload({waitUntil:'networkidle'});
  await expect(page.getByTestId('chat-canvas')).toContainText(ending);
});

test('real generation stops after visible answer text', async ({page, request}) => {
  await signIn(page, request);
  await page.goto('/chat', {waitUntil:'networkidle'});
  await page.getByTestId('composer-input').fill('Write a detailed 2000 word explanation of how rain forms.');
  await page.getByTestId('send-button').click();
  await expect(page.getByTestId('live-answer')).toContainText(/\S{8}/, {timeout:30000});
  await page.getByTestId('stop-button').click();
  await expect(page.getByTestId('stop-button')).toBeHidden();
  await expect(page.getByTestId('composer-input')).toBeEnabled();
  await expect(page.getByTestId('regenerate-answer-button')).toBeVisible();
  const partial = await page.getByTestId('live-answer').innerText();
  expect(partial.trim().length).toBeGreaterThan(0);
  await expect(page.getByTestId('live-answer')).toHaveText(partial);
  await page.screenshot({path:`${evidence}/stopped-after-text.png`});
});

test('real in-flight generation can be stopped before the answer arrives', async ({page, request}) => {
  await signIn(page, request);
  await page.goto('/chat', {waitUntil:'networkidle'});
  await page.getByTestId('composer-input').fill('Write a detailed 2000 word explanation of how rain forms.');
  const response = page.waitForResponse(res => res.request().method() === 'POST' && res.headers()['content-type']?.includes('text/event-stream'));
  await page.getByTestId('send-button').click();
  expect((await response).status()).toBe(200);
  await page.getByTestId('stop-button').click();
  await expect(page.getByTestId('stop-button')).toBeHidden();
  await expect(page.getByTestId('composer-input')).toBeEnabled();
  await expect(page.getByTestId('regenerate-answer-button')).toBeVisible();
  await page.screenshot({path:`${evidence}/stopped.png`});
});

test('real workspace note persists and uploaded source becomes searchable', async ({page, request}) => {
  const url = await newWorkspace(page, request);
  console.log('Acceptance workspace:', url);
  await page.getByTestId('tab-notes').click();
  await page.getByTestId('btn-new-note').click();
  await page.getByTestId('note-title-input').fill('Acceptance note');
  await page.locator('.note-editor-host [contenteditable="true"]').fill('The note belongs to this workspace.');
  await page.getByTestId('submit-note-btn').click();
  await expect(page.getByTestId('workspace-note-item')).toContainText('Acceptance note');
  await page.reload({waitUntil:'networkidle'});
  await page.getByTestId('tab-notes').click();
  await expect(page.getByTestId('workspace-note-item')).toContainText('Acceptance note');
  await page.getByTestId('tab-sources').click();
  await page.getByTestId('workspace-add-source').click();
  await expect(page.getByTestId('upload-dialog')).toBeVisible();
  const chooser = page.waitForEvent('filechooser');
  await page.getByTestId('upload-chip-file').click();
  await (await chooser).setFiles({name:'cedar-reference.txt', mimeType:'text/plain', buffer:Buffer.from('Cedar equipment acceptance record. The inspection location is Amber Dock. The accepted unit count is 137. This is a synthetic test document.')});
  const doc = page.getByTestId('workspace-doc-item').filter({hasText:'cedar-reference.txt'});
  await expect(doc).toHaveAttribute('data-status','completed',{timeout:120000});
  await doc.getByTestId('doc-select').check();
  await page.getByTestId('workspace-panel-close').click();
  await page.getByTestId('composer-input').fill('According to the source, where was the Cedar equipment inspected?');
  await page.getByTestId('send-button').click();
  await expect(assistantAnswer(page)).toContainText('Amber Dock', {timeout:120000});
  // .rail-project-sessions 每个项目各渲染一份（折叠的列表只是 hidden，
  // 子项仍在 DOM）。按 data-project-id 收窄到本工作区的嵌套列表。
  const workspaceId = new URL(url).pathname.split('/').at(-1)!;
  const nested = page.locator(`.rail-project[data-project-id="${workspaceId}"] .rail-project-sessions`);
  await expect(nested.getByTestId('session-item')).toHaveCount(1);
  await page.screenshot({path:`${evidence}/workspace-answer.png`});
  await page.reload({waitUntil:'networkidle'});
  await expect(nested.getByTestId('session-item')).toHaveCount(1);
  await expect(page.getByTestId('chat-canvas')).toContainText('Amber Dock');
});

test('real share opens anonymously and revocation invalidates the link', async ({page, request, browser}) => {
  const workspace = await newWorkspace(page, request);
  console.log('Acceptance share workspace:', workspace);
  const workspaceId = new URL(workspace).pathname.split('/').at(-1);
  try {
  await page.goto(`/dashboard/${workspaceId}/share`, {waitUntil:'networkidle'});
  await page.getByTestId('share-switch').click();
  await expect(page.getByTestId('share-url')).toContainText('/shared/kb/');
  const share = await page.getByTestId('share-url').innerText();
  const visitor = await browser.newContext();
  await visitor.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, LIVE_API_BASE);
  const anonymous = await visitor.newPage();
  try {
    await anonymous.goto(share, {waitUntil:'networkidle'});
    await expect(anonymous.getByTestId('shared-kb-header')).toBeVisible();
    await expect(anonymous.getByTestId('session-list')).toHaveCount(0);
    await anonymous.screenshot({path:`${evidence}/public-share.png`});
  } finally {
    await page.getByTestId('share-switch').click();
    await expect(page.getByTestId('share-switch')).toHaveAttribute('aria-checked', 'false');
    await anonymous.reload({waitUntil:'networkidle'});
    await expect(anonymous.getByTestId('share-expired')).toBeVisible();
    await visitor.close();
  }
  } finally {
    // Revoking a token does not release the workspace's enabled-share slot.
    // Only this test's newly created workspace is restored to private.
    const id = new URL(workspace).pathname.split('/').at(-1);
    const restored = await request.put(`${LIVE_API_BASE}/api/v1/workspaces/${id}/share/settings`, {
      headers:{Authorization:`Bearer ${await obtainLiveJwt(request)}`},
      data:{access_level:'private'},
    });
    expect(restored.ok()).toBe(true);
  }
});
