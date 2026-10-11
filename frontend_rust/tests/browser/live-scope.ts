import type { APIRequestContext } from '@playwright/test';
import { LIVE_API_BASE, obtainLiveJwt } from './live-auth';

// Live 套件数据隔离：共享测试账号里计数类断言会被残留数据污染
//（嵌套会话计数、资料列表长度等）。约定：
// - 工作区按本批创建的 id 精确删除；
// - 会话按 created_at >= runStartedAt 清理——只删本批，不动历史数据。
// 清理失败不挂套件（best-effort）；接口本身坏了时各用例早已先红。
export const runStartedAt = new Date().toISOString();

const createdWorkspaceIds: string[] = [];

export function trackWorkspace(urlOrId: string) {
  const id = urlOrId.includes('/')
    ? urlOrId.split('/').filter(Boolean).at(-1)!
    : urlOrId;
  createdWorkspaceIds.push(id);
  return id;
}

async function tryDelete(request: APIRequestContext, path: string, auth: Record<string, string>) {
  await request.delete(`${LIVE_API_BASE}${path}`, { headers: auth }).catch(() => {});
}

export async function cleanupRunData(request: APIRequestContext) {
  const token = await obtainLiveJwt(request);
  const auth = { Authorization: `Bearer ${token}` };

  for (const id of createdWorkspaceIds) {
    await tryDelete(request, `/api/v1/workspaces/${id}`, auth);
  }
  createdWorkspaceIds.length = 0;

  const res = await request
    .get(`${LIVE_API_BASE}/api/v1/chat/sessions`, { headers: auth })
    .catch(() => null);
  if (!res || !res.ok()) return;
  const body = (await res.json().catch(() => ({}))) as {
    sessions?: { id?: string; created_at?: string }[];
    data?: { sessions?: { id?: string; created_at?: string }[] };
  };
  const sessions = body.sessions ?? body.data?.sessions ?? [];
  for (const session of sessions) {
    if (session.id && session.created_at && session.created_at >= runStartedAt) {
      await tryDelete(request, `/api/v1/chat/sessions/${session.id}`, auth);
    }
  }
}
