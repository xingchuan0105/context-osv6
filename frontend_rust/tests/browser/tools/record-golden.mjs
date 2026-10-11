#!/usr/bin/env node
// 契约 golden + SSE 回放录制（record 侧；回放/校验见 contract.spec.ts / stream-resilience.spec.ts）。
//
// 打真实后端，把前端消费的 REST 端点响应体落到 tests/fixtures/golden/<name>.json，
// 并把一条真实 chat SSE 按 TCP 切分点录到 tests/fixtures/replay/quick-chat.json。
// contract.spec.ts 在 fixture 模式下把 fixture 响应与这些 golden 做形状比对——
// 后端契约漂移或 fixture 腐化都会在该 spec 里爆掉，不再等 live 验收才发现。
//
// 用法：
//   LIVE_API_BASE=http://127.0.0.1:8080 node tools/record-golden.mjs
// 账号：E2E_TEST_USER_EMAIL / E2E_TEST_USER_PASSWORD（与 live 套件同套环境变量）。
// 录制创建的临时工作区与会话在结尾删除。
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const goldenDir = join(here, '..', '..', 'fixtures', 'golden');
const replayDir = join(here, '..', '..', 'fixtures', 'replay');
mkdirSync(goldenDir, { recursive: true });
mkdirSync(replayDir, { recursive: true });

const API = (process.env.LIVE_API_BASE || 'http://127.0.0.1:8080').replace(/\/$/, '');
const EMAIL = process.env.E2E_TEST_USER_EMAIL || 'e2e-test@example.com';
const PASSWORD = process.env.E2E_TEST_USER_PASSWORD || 'E2eTest123!';
// fixture 侧的等价资源 id：golden 按此改写 fixturePath。
const FIXTURE_WS = 'ws-materials';
const FIXTURE_SESSION = 'sess-history';

async function api(path, init = {}) {
  const res = await fetch(`${API}${path}`, {
    ...init,
    headers: { Authorization: `Bearer ${TOKEN}`, 'Content-Type': 'application/json', ...(init.headers || {}) },
  });
  const text = await res.text();
  let body;
  try {
    body = JSON.parse(text);
  } catch {
    body = { __nonJson: text.slice(0, 200) };
  }
  if (!res.ok) {
    throw new Error(`${init.method || 'GET'} ${path} → HTTP ${res.status}: ${text.slice(0, 200)}`);
  }
  return body;
}

let TOKEN;
async function authenticate() {
  const login = await fetch(`${API}/api/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ email: EMAIL, password: PASSWORD }),
  });
  const body = await login.json().catch(() => ({}));
  if (login.ok && body.data?.token) {
    TOKEN = body.data.token;
    return;
  }
  if (body.error !== 'account_not_registered') {
    throw new Error(`login failed: HTTP ${login.status} ${JSON.stringify(body)}`);
  }
  const reg = await fetch(`${API}/api/auth/register`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      email: EMAIL,
      password: PASSWORD,
      full_name: 'E2E Golden Recorder',
      terms_version: '2026-06-13',
      privacy_version: '2026-06-13',
    }),
  });
  const regBody = await reg.json().catch(() => ({}));
  if (!reg.ok || !regBody.data?.token) {
    throw new Error(`register failed: HTTP ${reg.status} ${JSON.stringify(regBody)}`);
  }
  TOKEN = regBody.data.token;
}

function saveGolden(name, endpoint, fixturePath, body) {
  writeFileSync(
    join(goldenDir, `${name}.json`),
    JSON.stringify({ endpoint, fixturePath, recordedAt: new Date().toISOString(), body }, null, 2),
  );
  console.log(`  golden ${name} ← ${endpoint}`);
}

// 真实 SSE 按到达切分录制；done 元数据用于回放后的持久化回填。
async function recordChatStream() {
  const res = await fetch(`${API}/api/v1/chat`, {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${TOKEN}`,
      'Content-Type': 'application/json',
      // 后端按 Accept 分流：无此头返回一次性 JSON 响应，带此头才是 SSE。
      Accept: 'text/event-stream',
    },
    body: JSON.stringify({ query: 'Reply with exactly: golden ok', capabilities: [] }),
  });
  if (!res.ok || !res.body) {
    throw new Error(`chat stream failed: HTTP ${res.status}`);
  }
  const chunks = [];
  for await (const piece of res.body) {
    chunks.push(Buffer.from(piece).toString('base64'));
  }
  const text = Buffer.concat(chunks.map((c) => Buffer.from(c, 'base64'))).toString('utf8');
  let done = null;
  let answer = '';
  for (const line of text.split('\n')) {
    if (!line.startsWith('data:')) continue;
    let event;
    try {
      event = JSON.parse(line.slice(5));
    } catch {
      continue;
    }
    if (event.event === 'done') done = event;
    if (event.event === 'token' && typeof event.content === 'string') answer += event.content;
  }
  if (!done) throw new Error('recorded stream missing done event');
  writeFileSync(
    join(replayDir, 'quick-chat.json'),
    JSON.stringify(
      {
        recordedAt: new Date().toISOString(),
        session_id: done.session_id || done.payload?.session_id || null,
        message_id: done.message_id ?? null,
        answer: done.payload?.answer || answer,
        chunks,
      },
      null,
      2,
    ),
  );
  console.log(`  replay quick-chat ← ${chunks.length} chunks`);
  return done.session_id || done.payload?.session_id;
}

const sessionId = await (async () => {
  await authenticate();
  console.log(`recording against ${API} as ${EMAIL}`);

  const ws = await api('/api/v1/workspaces', {
    method: 'POST',
    body: JSON.stringify({ name: `e2e-golden-${Date.now().toString(36)}`, description: 'contract golden scratch' }),
  });
  const wsId = ws.id || ws.data?.id || ws.workspace?.id;
  if (!wsId) throw new Error(`workspace create returned ${JSON.stringify(ws).slice(0, 200)}`);
  console.log(`  scratch workspace ${wsId}`);

  try {
    await api(`/api/v1/workspaces/${wsId}/share/settings`, {
      method: 'PUT',
      body: JSON.stringify({ access_level: 'link' }),
    });
    const sid = await recordChatStream();

    const forFixture = (p) => p.replaceAll(wsId, FIXTURE_WS).replaceAll(sid, FIXTURE_SESSION);
    const surfaces = [
      ['auth-me', '/api/auth/me'],
      ['auth-preferences', '/api/auth/preferences'],
      ['chat-sessions', '/api/v1/chat/sessions'],
      ['chat-messages', `/api/v1/chat/sessions/${sid}/messages`],
      ['workspaces', '/api/v1/workspaces'],
      ['workspace-documents', `/api/v1/documents?workspace_id=${wsId}`],
      ['workspace-notes', `/api/v1/workspaces/${wsId}/notes`],
      ['workspace-members', `/api/v1/workspaces/${wsId}/members`],
      ['share-settings', `/api/v1/workspaces/${wsId}/share/settings`],
      ['share-analytics', `/api/v1/workspaces/${wsId}/share/analytics`],
      ['share-access-logs', `/api/v1/workspaces/${wsId}/share/access-logs`],
      ['share-quota', '/api/v1/share/quota'],
      ['billing-wallet', '/api/v1/billing/wallet'],
      ['billing-plans', '/api/v1/billing/plans'],
      ['billing-usage-window', '/api/v1/billing/usage/window'],
      ['notifications', '/api/v1/notifications'],
    ];
    for (const [name, path] of surfaces) {
      try {
        saveGolden(name, `GET ${path}`, forFixture(path), await api(path));
      } catch (error) {
        console.warn(`  skip ${name}: ${error.message}`);
      }
    }
    return sid;
  } finally {
    await api(`/api/v1/workspaces/${wsId}`, { method: 'DELETE' }).catch((e) =>
      console.warn(`  cleanup workspace: ${e.message}`),
    );
  }
})().catch((error) => {
  console.error(`record-golden failed: ${error.message}`);
  process.exitCode = 1;
  return null;
});

if (sessionId) {
  await api(`/api/v1/chat/sessions/${sessionId}`, { method: 'DELETE' }).catch((e) =>
    console.warn(`  cleanup session: ${e.message}`),
  );
}
console.log('done.');
