// 受控 SSE 测试服务器（Node 标准库，无依赖）。
// - POST /api/v1/chat            → 按 stream-long-3000 夹具分块写出真实 SSE
//   ?split=chunks（默认，字符对齐 chunk）| ?split=bytes&n=113（字节切片，制造 UTF-8 跨包）
// - POST /case/401/api/v1/chat   → 401 JSON 错误
// - POST /case/bad-json/api/v1/chat → 200 但第一帧即坏 JSON
// - POST /case/slow/api/v1/chat  → start 后慢速 token 流，永不主动结束（验证 stop/abort）
// - POST /case/markdown/api/v1/chat → 含标题/列表/恶意 HTML 的短答案（W2 Markdown）
// - POST /case/citations/api/v1/chat → 含 [[1]] marker 与 citations 事件（W2 引用）
// - POST /case/progress/api/v1/chat → 一条 activity + reasoning，短答案（W2 终态折叠）
// - POST /case/e53/api/v1/chat → 代码块/图片/工具卡/网页来源/degrade（E5.3）
// - GET  /case/sessions-empty|error|slow/api/v1/chat/sessions → 会话栏三态
// - /case/files/*                → Session files 签名上传（W2.4）
// - /case/files-busy/*           → 列表里有一条 processing，发送闸
// - POST /case/flaky/api/v1/chat → 首次返回 503 JSON 错误，随后正常（验证错误→重试链路）
// - POST /replay/<name>/api/v1/chat → 按 fixtures/replay/<name>.json 录制的真实切分点回放 SSE
// - ?hangafter=N                 → 第 N 块后停摆，POST /admin/resume-stream 继续（确定性取消）
// - GET  /admin/state            → { aborted, requests, bytesWritten, lastChatBody }
// - POST /admin/reset            → 重置上述状态
// CORS 全放行（页面与夹具不同源，Authorization 头触发预检）。
import http from 'node:http';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const fixturePath =
  process.env.FIXTURE_CHUNKS_JSON ||
  join(here, '..', 'fixtures', 'stream-long-3000.chunks.json');
const chunks = JSON.parse(readFileSync(fixturePath, 'utf8')).chunks;
const wire = chunks.join('');
const wireBytes = Buffer.from(wire, 'utf8');

const PORT = Number(process.env.FIXTURE_PORT || 3201);
const CHUNK_DELAY_MS = Number(process.env.CHUNK_DELAY_MS || 15);

const state = {
  aborted: false,
  requests: 0,
  bytesWritten: 0,
  lastAuthorization: null,
  lastChatBody: null,
};
// hangafter 停摆/恢复：流在 N 块后停笔，/admin/resume-stream 放行。
// 供「流停在确定位置再点停止」类用例脱离 LLM 时延。
let streamResumed = false;
// flaky 用例的剩余失败次数（/admin/reset 归位）。
let flakyRemaining = 1;
// 动态会话：persistTurn 落库的新会话在此登记，GET /sessions 与种子合并返回。
const liveSessions = new Map();
const filesState = { file: null, events: [] };
let secretsState = [];
let preferencesState = {
  dashboard: {
    favorite_workspace_ids: [],
    workspace_drafts: [],
    workspace_preferences: [],
    workspace_notes: [],
  },
  notifications: {
    email_enabled: true,
    product_enabled: true,
    security_enabled: true,
    weekly_digest_enabled: false,
    quiet_hours_start: null,
    quiet_hours_end: null,
  },
  agent_memory: {
    active: [],
    superseded: [],
    blocked: [],
    daily_log: [],
    last_consolidated_at: null,
  },
};
let workspacesState = [
  {
    id: 'ws-materials',
    owner_user_id: 'fixture-user',
    owner_id: 'fixture-user',
    name: '材料研发知识库',
    title: '材料研发知识库',
    description: '特种合金与复合材料',
    created_at: '2026-09-01T00:00:00Z',
    updated_at: '2026-09-04T00:00:00Z',
    last_active_at: '2026-09-04T00:00:00Z',
    document_count: 1,
    status_summary: {},
    // ws-materials 已分享：与 /api/v1/share/quota 的 used=1 保持一致。
    shared: true,
  },
];
let workspaceDocsState = [
  {
    id: 'doc-titanium',
    owner_user_id: 'fixture-user',
    owner_id: 'fixture-user',
    workspace_id: 'ws-materials',
    file_name: 'titanium-spec.pdf',
    mime_type: 'application/pdf',
    file_size: 1024,
    status: 'completed',
    chunk_count: 12,
    created_at: '2026-09-02T00:00:00Z',
    updated_at: '2026-09-02T00:00:00Z',
  },
];

// D1：processing 文档带 pipeline_* 字段——面板渲染阶段名 + N/M。
const workspaceDocsWithProcessing = [
  ...workspaceDocsState,
  {
    id: 'doc-ingest-progress',
    owner_user_id: 'fixture-user',
    owner_id: 'fixture-user',
    workspace_id: 'ws-materials',
    file_name: 'metr-eval.pdf',
    mime_type: 'application/pdf',
    file_size: 2048,
    status: 'processing',
    pipeline_stage: 'facet_compile',
    pipeline_done: 78,
    pipeline_total: 130,
    chunk_count: 0,
    created_at: '2026-09-02T00:05:00Z',
    updated_at: '2026-09-02T00:05:30Z',
  },
];
let workspaceNotesState = [
  {
    id: 'note-weekly',
    workspace_id: 'ws-materials',
    title: '周会讨论要点',
    content: '# 周会讨论\n- 重点跟进抗拉强度',
    preview: '重点跟进抗拉强度',
    created_at: '2026-09-03T00:00:00Z',
    updated_at: '2026-09-03T00:00:00Z',
  },
];

// 分享中心夹具：settings/members 可变状态，POST/PUT/DELETE 端点驱动。
// 形状对齐 avrag-rs GET /share/settings：多 token + members + 限额字段。
let shareSettingsState = {
  access_level: 'link',
  allow_download: true,
  anon_question_limit: 10,
  member_question_limit: null,
  share_tokens: [
    {
      token: 'tok-valid-123',
      access_level: 'read',
      expires_at: null,
      revoked_at: null,
      access_count: 3,
    },
  ],
  members: [],
};
let membersState = [
  {
    member_id: 'm-owner',
    user_id: 'fixture-user',
    email: 'owner@example.com',
    role: 'admin',
    status: 'accepted',
    invited_at: '2026-09-01T00:00:00Z',
  },
];

// E3.5 管理后台夹具：accounts / users / flags / change-requests / audit-logs / broadcasts。
function seedAdminState() {
  const accounts = [];
  for (let i = 1; i <= 12; i += 1) {
    const id = `ow-${i}`;
    accounts.push({
      id,
      name: i === 1 ? 'Acme 研发中心' : `测试账户 ${String(i).padStart(2, '0')}`,
      created_at: 1725148800,
      blocked: i === 2,
      user_count: i,
      document_count: i * 3,
      query_count: i * 11,
    });
  }
  return {
    accounts,
    feedback: [],
    users: {
      'ow-1': [
        { id: 'u-1', email: 'alice@acme.dev', role: 'super_admin', created_at: 1725148800 },
        { id: 'u-2', email: 'bob@acme.dev', role: 'member', created_at: 1725235200 },
      ],
      'ow-3': [
        { id: 'u-3', email: 'carol@nano.dev', role: 'member', created_at: 1725321600 },
      ],
    },
    flags: [
      {
        key: 'rag.offline',
        category: 'rag',
        description: '离线检索降级开关',
        enabled: true,
        effective_enabled: true,
        config_ready: true,
        requires_config: false,
        source: 'default',
        updated_at: null,
        has_pending_request: false,
      },
      {
        key: 'agent.heavytail',
        category: 'agent',
        description: '重尾任务专用 Agent',
        enabled: false,
        effective_enabled: false,
        config_ready: true,
        requires_config: true,
        source: 'db',
        updated_at: 1725148800,
        has_pending_request: true,
      },
    ],
    requests: [
      {
        id: 'req-1',
        flag_key: 'agent.heavytail',
        current_enabled: false,
        requested_enabled: true,
        reason: '灰度上线',
        status: 'pending',
        requested_by: 'ow-1',
        reviewed_by: null,
        review_note: null,
        created_at: 1725148800,
        reviewed_at: null,
        executed_at: null,
      },
    ],
    auditLogs: [
      {
        id: 1,
        actor_id: 'adm-1',
        action: 'account.block',
        resource_type: 'account',
        resource_id: 'ow-2',
        owner_user_id: 'ow-2',
        created_at: 1725485000,
      },
      {
        id: 2,
        actor_id: 'adm-1',
        action: 'user.delete',
        resource_type: 'user',
        resource_id: 'u-9',
        owner_user_id: 'ow-1',
        created_at: 1725484000,
      },
      {
        id: 3,
        actor_id: 'adm-2',
        action: 'flag.review',
        resource_type: 'feature_flag',
        resource_id: 'agent.heavytail',
        owner_user_id: null,
        created_at: 1720000000,
      },
    ],
    broadcasts: [],
  };
}
let adminState = seedAdminState();

function adminOk(res, data) {
  jsonOk(res, { data, ok: true });
}

function adminErr(res, status, code, message) {
  res.writeHead(status, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ data: null, error: { code, message }, ok: false }));
}

function fileEvent(kind) {
  filesState.events.push(kind);
}

function jsonOk(res, body) {
  cors(res);
  res.writeHead(200, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify(body));
}

function cors(res) {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Headers', '*');
  res.setHeader('Access-Control-Allow-Methods', 'POST, GET, PUT, PATCH, DELETE, OPTIONS');
}

// 消息 turn_metadata 对齐线上形状（golden: capabilities + context_snapshot）。
const TURN_METADATA = {
  capabilities: [],
  context_snapshot: {
    conversation_history_boundary: { persisted_messages: 0 },
    created_at: '2026-09-04T00:00:00Z',
    effective_model: 'fixture-model',
    effective_provider: 'fixture',
    model_role: 'quick_chat',
    session_binding_versions: [],
    snapshot_id: 'snap-fixture',
    thinking_enabled: false,
    web_enabled: false,
    workspace_binding_versions: [],
    workspace_id_at_send: null,
  },
};

// 编辑并重发夹具：会话消息按 session 持久（GET 读取、truncate 真删）。
// /admin/reset 一并清空。
const truncateState = new Map();

function seedHistoryMessages(id) {
  return [
    {
      id: 101,
      session_id: id,
      role: 'user',
      content: '用户历史提问',
      answer_blocks: [],
      agent_id: null,
      agent_name: null,
      agent_icon: null,
      citations: [],
      tool_results: [],
      turn_metadata: TURN_METADATA,
      created_at: '2026-09-04T00:00:00Z',
    },
    {
      id: 102,
      session_id: id,
      role: 'assistant',
      content: '这是历史助手的完整回答内容。',
      answer_blocks: [],
      agent_id: null,
      agent_name: null,
      agent_icon: null,
      tool_results: [],
      turn_metadata: TURN_METADATA,
      citations: [
        {
          citation_id: 1,
          doc_id: 'doc-del',
          doc_name: '已下线文档',
          citation_status: 'source_deleted',
          preview: '旧文档残片',
          score: 0.8,
        },
      ],
      created_at: '2026-09-04T00:00:01Z',
    },
    {
      id: 103,
      session_id: id,
      role: 'user',
      content: '第二轮历史提问',
      answer_blocks: [],
      agent_id: null,
      agent_name: null,
      agent_icon: null,
      tool_results: [],
      turn_metadata: TURN_METADATA,
      citations: [],
      created_at: '2026-09-04T00:00:02Z',
    },
    {
      id: 104,
      session_id: id,
      role: 'assistant',
      content: '第二轮历史回答。',
      answer_blocks: [],
      agent_id: null,
      agent_name: null,
      agent_icon: null,
      tool_results: [],
      turn_metadata: TURN_METADATA,
      citations: [],
      created_at: '2026-09-04T00:00:03Z',
    },
  ];
}

function sessionMessagesFor(id, withHistory) {
  if (!truncateState.has(id)) {
    truncateState.set(id, withHistory ? seedHistoryMessages(id) : []);
  }
  return truncateState.get(id);
}

function sessionWithHistory(id) {
  return id === 'sess-history';
}

// 成功轮次落库：新发消息要能被 GET /messages 读到（前端流落终后按此回填 id）。
// 用户消息 id 走独立计数器，助手 id 沿用事件里发出的 message_id（前后一致）。
let nextMessageId = 900;

function persistTurn(sessionId, assistantId, assistantContent) {
  const query = state.lastChatBody && state.lastChatBody.query;
  if (sessionId && !liveSessions.has(sessionId) && !SESSION_SEED_IDS.has(sessionId)) {
    liveSessions.set(sessionId, {
      ...sessionJson(sessionId, typeof query === 'string' ? query.slice(0, 40) : null),
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    });
  }
  const list = sessionMessagesFor(sessionId, sessionWithHistory(sessionId));
  const now = new Date().toISOString();
  list.push({
    id: nextMessageId++,
    session_id: sessionId,
    role: 'user',
    content: typeof query === 'string' ? query : '',
    answer_blocks: [],
    agent_id: null,
    agent_name: null,
    agent_icon: null,
    citations: [],
    tool_results: [],
    turn_metadata: TURN_METADATA,
    created_at: now,
  });
  list.push({
    id: assistantId,
    session_id: sessionId,
    role: 'assistant',
    content: assistantContent,
    answer_blocks: [],
    agent_id: null,
    agent_name: null,
    agent_icon: null,
    tool_results: [],
    turn_metadata: TURN_METADATA,
    citations: [],
    created_at: now,
  });
}

// 罐装流的 done 元数据（session/message_id/answer）从 wire 解析一次，供落库用。
const fixtureDone = (() => {
  const m = /event: done\ndata: (.+)\n/.exec(wire);
  try {
    return JSON.parse(m[1]);
  } catch {
    return null;
  }
})();

function sessionJson(id, title) {
  return {
    id,
    owner_user_id: 'fixture-user',
    scope_kind: 'personal',
    title: title || null,
    agent_type: 'chat',
    model_role: 'quick_chat',
    pinned: false,
    created_at: '2026-09-04T00:00:00Z',
    updated_at: '2026-09-04T00:00:00Z',
  };
}

function seedSessions() {
  return [
    sessionJson('sess-900', '夹具会话'),
    sessionJson('sess-md-1', 'Markdown 渲染会话'),
    {
      ...sessionJson('sess-ws-901', '合金强度分析'),
      workspace_id: 'ws-materials',
      workspace_name: '材料研发',
      scope_kind: 'workspace',
      agent_type: 'rag',
      model_role: 'agent',
    },
  ];
}
const SESSION_SEED_IDS = new Set(['sess-900', 'sess-md-1', 'sess-ws-901']);

function busyFileRow() {
  return {
    binding_id: 'bind-busy-1',
    document_id: 'doc-busy-1',
    file_name: 'busy.pdf',
    mime_type: 'application/pdf',
    file_size: 12,
    status: 'processing',
    created_at: '2026-09-04T00:00:00Z',
  };
}

function readBody(req) {
  return new Promise((resolve) => {
    const chunks = [];
    req.on('data', (chunk) => chunks.push(chunk));
    req.on('end', () => resolve(Buffer.concat(chunks)));
  });
}

function sseHead(res) {
  cors(res);
  res.writeHead(200, {
    'Content-Type': 'text/event-stream',
    'Cache-Control': 'no-cache',
    Connection: 'keep-alive',
  });
}

function writePiece(res, piece) {
  const buf = Buffer.isBuffer(piece) ? piece : Buffer.from(piece, 'utf8');
  state.bytesWritten += buf.length;
  res.write(buf);
}

function watchAbort(req, res, isDone) {
  // 请求体读完后 IncomingMessage 可能已经 close；客户端停流要看响应/socket。
  const mark = () => {
    if (!isDone()) state.aborted = true;
  };
  res.on('close', mark);
  res.on('error', mark);
  req.on('aborted', mark);
}

// stream=steps：每条 SSE 完整成帧的短流，配合 ?tick= 拉宽事件窗口，
// 供「流式中交互」（如进度条收起不得回弹）做确定性断言。
function stepsPieces() {
  const ev = (o) => `event: ${o.event}\ndata: ${JSON.stringify(o)}\n\n`;
  const answer = '这是分步流的答案。';
  return [
    ev({ event: 'start', request_id: 'req-steps-1', session_id: 'sess-steps-1' }),
    ev({ event: 'activity', request_id: 'req-steps-1', phase: 'accept:understand', title: 'progress.understand', detail: '收起回归', counts: {}, sources_preview: [], timestamp: null }),
    ev({ event: 'activity', request_id: 'req-steps-1', phase: 'act:retrieve_semantic', title: 'progress.retrieve_semantic.running', detail: '主题', counts: {}, sources_preview: [], timestamp: null }),
    ev({ event: 'activity', request_id: 'req-steps-1', phase: 'act:retrieve_semantic', title: 'progress.retrieve_semantic.done', detail: '主题', counts: { hits: 12 }, sources_preview: [], timestamp: null }),
    ev({ event: 'activity', request_id: 'req-steps-1', phase: 'act:delegate_rag', title: 'progress.delegate_rag', detail: '整理要点', counts: {}, sources_preview: [], timestamp: null }),
    ev({ event: 'reasoning_summary_delta', request_id: 'req-steps-1', message_id: 71, content: '先检索相关片段。' }),
    ev({ event: 'reasoning_summary_delta', request_id: 'req-steps-1', message_id: 71, content: '再组织答案。' }),
    ev({ event: 'answer_start', request_id: 'req-steps-1', session_id: 'sess-steps-1', message_id: 71, agent_type: 'chat' }),
    ev({ event: 'token', request_id: 'req-steps-1', message_id: 71, content: '这是' }),
    ev({ event: 'token', request_id: 'req-steps-1', message_id: 71, content: '分步流的答案。' }),
    ev({ event: 'done', request_id: 'req-steps-1', session_id: 'sess-steps-1', message_id: 71, payload: { session_id: 'sess-steps-1', message_id: 71, agent_type: 'chat', answer, final_message: answer, answer_blocks: [{ type: 'text', text: answer, citations: [] }], citations: [], sources: [], trace: { mode: 'chat' }, degrade_trace: [], tool_results: [] } }),
  ].map((s) => Buffer.from(s, 'utf8'));
}

function streamFixture(req, res, url) {
  const mode = url.searchParams.get('split') || 'chunks';
  const n = Math.max(1, Number(url.searchParams.get('n') || 113));
  const hangAt = url.searchParams.has('hangafter')
    ? Math.max(0, Number(url.searchParams.get('hangafter')))
    : null;
  const stepsMode = url.searchParams.get('stream') === 'steps';
  const pieces = stepsMode
    ? stepsPieces()
    : mode === 'bytes'
      ? (() => {
          const out = [];
          for (let i = 0; i < wireBytes.length; i += n) out.push(wireBytes.subarray(i, i + n));
          return out;
        })()
      : chunks.map((c) => Buffer.from(c, 'utf8'));
  const doneMeta = stepsMode
    ? { session_id: 'sess-steps-1', message_id: 71, payload: { answer: '这是分步流的答案。' } }
    : fixtureDone;

  sseHead(res);
  streamResumed = false;
  let finished = false;
  watchAbort(req, res, () => finished);
  // 字节档按块宽缩放节拍：n=1 全流 2 万余块，固定 15ms 要 5 分钟，
  // 压到 1ms 地板；n=113 与历史节奏一致（≈15ms）。?tick=ms 覆盖节拍，
  // 供「流式中交互」类用例拉宽事件窗口。
  const tickOverride = url.searchParams.has('tick')
    ? Math.max(1, Number(url.searchParams.get('tick')))
    : CHUNK_DELAY_MS;
  const tickMs = mode === 'bytes' ? Math.max(1, Math.round((tickOverride * n) / 113)) : tickOverride;
  let i = 0;
  const timer = setInterval(() => {
    if (res.writableEnded || res.destroyed) {
      clearInterval(timer);
      return;
    }
    if (hangAt !== null && i >= hangAt && !streamResumed) {
      return;
    }
    if (i >= pieces.length) {
      finished = true;
      clearInterval(timer);
      if (doneMeta) {
        persistTurn(doneMeta.session_id, doneMeta.message_id, doneMeta.payload.answer);
      }
      res.end();
      return;
    }
    writePiece(res, pieces[i]);
    i += 1;
    if (i >= pieces.length) {
      // chunks.json 末事件故意无结尾空行（覆盖 EOF flush）。Next 解析器
      // 不会把无换行的残留 buffer 当成 data 字段，done 不会落地、pending
      // 一直为 true。这里补一帧结束符，两边都看到完整 last event。
      writePiece(res, '\n\n');
    }
  }, tickMs);
}

// 按 fixtures/replay/<name>.json 回放真实录制流：chunks 保留录制时的 TCP
// 切分点（base64），done 元数据用于落库回填，与真实后端行为对齐。
function streamReplay(req, res, name) {
  let file;
  try {
    file = JSON.parse(readFileSync(join(here, '..', 'fixtures', 'replay', `${name}.json`), 'utf8'));
  } catch {
    res.writeHead(404, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ error: 'replay_missing', message: `no recorded stream: ${name}` }));
    return;
  }
  const pieces = (file.chunks || []).map((c) => Buffer.from(c, 'base64'));
  sseHead(res);
  let finished = false;
  watchAbort(req, res, () => finished);
  let i = 0;
  const timer = setInterval(() => {
    if (res.writableEnded || res.destroyed) {
      clearInterval(timer);
      return;
    }
    if (i >= pieces.length) {
      finished = true;
      clearInterval(timer);
      if (file.session_id && file.message_id && typeof file.answer === 'string') {
        persistTurn(file.session_id, file.message_id, file.answer);
      }
      res.end();
      return;
    }
    writePiece(res, pieces[i]);
    i += 1;
  }, CHUNK_DELAY_MS);
}

function streamMarkdown(req, res) {
  sseHead(res);
  const body = [
    '# 标题',
    '',
    '- 一项',
    '',
    '<script>alert(1)</script>',
    '<img src=x onerror="alert(1)">',
    '[xss](javascript:alert(1))',
    '',
    '安全段落。',
  ].join('\n');
  writePiece(
    res,
    `event: start\ndata: ${JSON.stringify({ request_id: 'req-md-1', session_id: 'sess-md-1' })}\n\n`,
  );
  writePiece(
    res,
    `event: answer_start\ndata: ${JSON.stringify({
      request_id: 'req-md-1',
      session_id: 'sess-md-1',
      message_id: 41,
      agent_type: 'chat',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: token\ndata: ${JSON.stringify({
      request_id: 'req-md-1',
      message_id: 41,
      content: body,
    })}\n\n`,
  );
  // Done 的 answer 会覆盖流式文本；必须带同一份 Markdown，不能写成 "ok"。
  writePiece(
    res,
    `event: done\ndata: ${JSON.stringify({
      request_id: 'req-md-1',
      session_id: 'sess-md-1',
      message_id: 41,
      payload: {
        answer: body,
        answer_blocks: [],
        session_id: 'sess-md-1',
        agent_type: 'chat',
        sources: [],
        citations: [],
        trace: { mode: 'chat' },
        degrade_trace: [],
      },
    })}\n\n`,
  );
  persistTurn('sess-md-1', 41, body);
  res.end();
}

function streamShortOk(req, res, sessionId) {
  sseHead(res);
  writePiece(
    res,
    `event: start\ndata: ${JSON.stringify({ request_id: 'req-scope-1', session_id: sessionId })}\n\n`,
  );
  writePiece(
    res,
    `event: answer_start\ndata: ${JSON.stringify({
      request_id: 'req-scope-1',
      session_id: sessionId,
      message_id: 51,
      agent_type: 'chat',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: token\ndata: ${JSON.stringify({
      request_id: 'req-scope-1',
      message_id: 51,
      content: '已收到。',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: done\ndata: ${JSON.stringify({
      request_id: 'req-scope-1',
      session_id: sessionId,
      message_id: 51,
      payload: {
        answer: '已收到。',
        answer_blocks: [],
        session_id: sessionId,
        agent_type: 'chat',
        sources: [],
        citations: [],
        trace: { mode: 'chat' },
        degrade_trace: [],
      },
    })}\n\n`,
  );
  persistTurn(sessionId, 51, '已收到。');
  res.end();
}

function streamProgress(req, res) {
  sseHead(res);
  const body = '短答案。';
  writePiece(
    res,
    `event: start\ndata: ${JSON.stringify({ request_id: 'req-prog-1', session_id: 'sess-prog-1' })}\n\n`,
  );
  writePiece(
    res,
    `event: answer_start\ndata: ${JSON.stringify({
      request_id: 'req-prog-1',
      session_id: 'sess-prog-1',
      message_id: 61,
      agent_type: 'chat',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: activity\ndata: ${JSON.stringify({
      request_id: 'req-prog-1',
      phase: 'compose:compose_answer',
      title: 'progress.compose_answer',
      detail: '先列要点',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: reasoning_summary_delta\ndata: ${JSON.stringify({
      request_id: 'req-prog-1',
      message_id: 61,
      content: '因果链已对齐。',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: token\ndata: ${JSON.stringify({
      request_id: 'req-prog-1',
      message_id: 61,
      content: body,
    })}\n\n`,
  );
  writePiece(
    res,
    `event: done\ndata: ${JSON.stringify({
      request_id: 'req-prog-1',
      session_id: 'sess-prog-1',
      message_id: 61,
      payload: {
        answer: body,
        answer_blocks: [],
        session_id: 'sess-prog-1',
        agent_type: 'chat',
        sources: [],
        citations: [],
        trace: { mode: 'chat' },
        degrade_trace: [],
      },
    })}\n\n`,
  );
  persistTurn('sess-prog-1', 61, body);
  res.end();
}

function streamCitations(req, res) {
  sseHead(res);
  const body = '结论见 [[1]]。\n\n<script>alert(1)</script>\n\n安全段落。';
  const citations = [
    {
      citation_id: 1,
      doc_id: 'doc-handbook',
      chunk_id: 'chunk-a',
      doc_name: '手册',
      preview: '背压与窗口',
      score: 0.6,
    },
  ];
  writePiece(
    res,
    `event: start\ndata: ${JSON.stringify({ request_id: 'req-cite-1', session_id: 'sess-cite-1' })}\n\n`,
  );
  writePiece(
    res,
    `event: answer_start\ndata: ${JSON.stringify({
      request_id: 'req-cite-1',
      session_id: 'sess-cite-1',
      message_id: 51,
      agent_type: 'chat',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: citations\ndata: ${JSON.stringify({
      request_id: 'req-cite-1',
      message_id: 51,
      citations,
    })}\n\n`,
  );
  writePiece(
    res,
    `event: token\ndata: ${JSON.stringify({
      request_id: 'req-cite-1',
      message_id: 51,
      content: body,
    })}\n\n`,
  );
  writePiece(
    res,
    `event: done\ndata: ${JSON.stringify({
      request_id: 'req-cite-1',
      session_id: 'sess-cite-1',
      message_id: 51,
      payload: {
        answer: body,
        answer_blocks: [],
        session_id: 'sess-cite-1',
        agent_type: 'chat',
        sources: [],
        citations,
        trace: { mode: 'chat' },
        degrade_trace: [],
      },
    })}\n\n`,
  );
  persistTurn('sess-cite-1', 51, body);
  res.end();
}

function streamE53(req, res) {
  sseHead(res);
  const body = [
    '见代码。',
    '',
    '```rust',
    'fn main() {}',
    '```',
    '',
    '![示意图](https://ok.example/a.png)',
  ].join('\n');
  const citations = [
    {
      citation_id: 1,
      doc_id: 'https://example.com/alloy',
      doc_name: 'Alloy handbook',
      preview: 'titanium grade 5',
      score: 0.8,
      source_locator: { url: 'https://example.com/alloy' },
    },
  ];
  writePiece(
    res,
    `event: start\ndata: ${JSON.stringify({ request_id: 'req-e53-1', session_id: 'sess-e53-1' })}\n\n`,
  );
  writePiece(
    res,
    `event: answer_start\ndata: ${JSON.stringify({
      request_id: 'req-e53-1',
      session_id: 'sess-e53-1',
      message_id: 71,
      agent_type: 'search',
    })}\n\n`,
  );
  writePiece(
    res,
    `event: citations\ndata: ${JSON.stringify({
      request_id: 'req-e53-1',
      message_id: 71,
      citations,
    })}\n\n`,
  );
  writePiece(
    res,
    `event: token\ndata: ${JSON.stringify({
      request_id: 'req-e53-1',
      message_id: 71,
      content: body,
    })}\n\n`,
  );
  writePiece(
    res,
    `event: done\ndata: ${JSON.stringify({
      request_id: 'req-e53-1',
      session_id: 'sess-e53-1',
      message_id: 71,
      payload: {
        answer: body,
        answer_blocks: [],
        session_id: 'sess-e53-1',
        agent_type: 'search',
        sources: [],
        citations,
        trace: { mode: 'search' },
        degrade_trace: [
          { stage: 'retrieve', reason: 'no_retrieval_evidence', impact: 'quality' },
        ],
        guard_report: {
          blocked: true,
          input_results: [],
          output_results: [],
          degrade_trace: [],
        },
        tool_results: [
          {
            tool: 'web_search',
            version: 'v1',
            status: 'ok',
            data: { query: 'alloy', hits: 2 },
          },
        ],
      },
    })}\n\n`,
  );
  persistTurn('sess-e53-1', 71, body);
  res.end();
}

function streamSlow(req, res) {
  sseHead(res);
  let finished = false;
  watchAbort(req, res, () => finished);
  writePiece(
    res,
    'event: start\ndata: {"request_id":"req-slow-1","session_id":"sess-slow-1"}\n\n',
  );
  writePiece(
    res,
    'event: answer_start\ndata: {"request_id":"req-slow-1","session_id":"sess-slow-1","message_id":31,"agent_type":"chat"}\n\n',
  );
  let count = 0;
  const timer = setInterval(() => {
    if (res.writableEnded || res.destroyed) {
      clearInterval(timer);
      return;
    }
    count += 1;
    writePiece(
      res,
      `event: token\ndata: {"request_id":"req-slow-1","message_id":31,"content":"慢速片段 ${count}。"}\n\n`,
    );
  }, 180);
}

function handleAdminGet(pathname, url, res) {
  if (pathname.endsWith('/api/v1/admin/accounts')) {
    adminOk(res, adminState.accounts);
    return;
  }
  const accountMatch = pathname.match(/\/api\/v1\/admin\/accounts\/([^/]+)$/);
  if (accountMatch) {
    const id = decodeURIComponent(accountMatch[1]);
    const acc = adminState.accounts.find((a) => a.id === id);
    if (!acc) {
      adminErr(res, 404, 'admin_not_found', 'account not found');
      return;
    }
    adminOk(res, acc);
    return;
  }
  if (pathname.endsWith('/api/v1/admin/users')) {
    const owner = url.searchParams.get('owner_user_id') || '';
    adminOk(res, adminState.users[owner] || []);
    return;
  }
  if (pathname.endsWith('/api/v1/admin/usage')) {
    adminOk(res, {
      owner_user_id: url.searchParams.get('owner_user_id') || 'ow-1',
      period: url.searchParams.get('period') || '30d',
      query_count: 120,
      document_count: 34,
      chunk_count: 512,
      storage_bytes: 1048576,
    });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/health')) {
    adminOk(res, { status: 'ok', version: '0.4.2', uptime_secs: 86400 });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/billing')) {
    adminOk(res, {
      active_subscriptions: 5,
      past_due_subscriptions: 1,
      unpaid_subscriptions: 0,
      canceled_subscriptions: 2,
    });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/rag-health')) {
    adminOk(res, {
      failed_documents: 1,
      queued_tasks: 2,
      processing_tasks: 3,
      dead_letter_tasks: 0,
      recent_guard_events: 4,
    });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/system/workers')) {
    adminOk(res, {
      runtime_mode: 'standalone',
      queued_tasks: 2,
      processing_tasks: 1,
      dead_letter_tasks: 0,
      failed_documents: 3,
    });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/system/degradation')) {
    adminOk(res, { failed_documents: 0, recent_guard_events: 1, share_access_events: 7 });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/feature-flags/change-requests')) {
    const status = url.searchParams.get('status');
    const list = status
      ? adminState.requests.filter((r) => r.status === status)
      : adminState.requests;
    adminOk(res, list);
    return;
  }
  if (pathname.endsWith('/api/v1/admin/feature-flags')) {
    adminOk(res, adminState.flags);
    return;
  }
  if (pathname.endsWith('/api/v1/admin/feedback')) {
    adminOk(res, { feedback: adminState.feedback });
    return;
  }
  if (pathname.endsWith('/api/v1/admin/audit-logs')) {
    const like = (value) => (value || '').toLowerCase();
    const q = like(url.searchParams.get('query'));
    const action = url.searchParams.get('action') || '';
    const resourceType = url.searchParams.get('resource_type') || '';
    const actor = url.searchParams.get('actor') || '';
    const window = url.searchParams.get('window') || '';
    const cutoffs = { '24h': 1725484800, '7d': 1724880000, '30d': 1722633600, '90d': 1717276800 };
    const cutoff = cutoffs[window] || 0;
    const filtered = adminState.auditLogs.filter((entry) => {
      if (entry.created_at < cutoff) return false;
      if (action && entry.action !== action) return false;
      if (resourceType && entry.resource_type !== resourceType) return false;
      if (actor && entry.actor_id !== actor) return false;
      if (q) {
        const haystack = like(
          `${entry.action} ${entry.resource_id} ${entry.actor_id || ''} ${entry.owner_user_id || ''}`,
        );
        if (!haystack.includes(q)) return false;
      }
      return true;
    });
    if (url.searchParams.get('format') === 'csv') {
      cors(res);
      res.writeHead(200, { 'Content-Type': 'text/csv' });
      const rows = filtered.map(
        (e) =>
          `"${e.id}","${e.action}","${e.resource_type}","${e.resource_id}","${e.actor_id || ''}","${e.owner_user_id || ''}","${e.created_at}"`,
      );
      res.end(['id,action,resource_type,resource_id,actor_id,owner_user_id,created_at', ...rows].join('\n'));
      return;
    }
    const page = Math.max(1, Number(url.searchParams.get('page') || 1));
    const perPage = Math.min(200, Math.max(1, Number(url.searchParams.get('per_page') || 50)));
    adminOk(res, {
      items: filtered.slice((page - 1) * perPage, page * perPage),
      total: filtered.length,
      page,
      per_page: perPage,
    });
    return;
  }
  adminErr(res, 404, 'admin_not_found', 'unknown admin endpoint');
}

const server = http.createServer((req, res) => {
  cors(res);
  if (req.method === 'OPTIONS') {
    res.writeHead(204);
    res.end();
    return;
  }
  const url = new URL(req.url, `http://127.0.0.1:${PORT}`);

  // B9：Creem 托管支付跳转目标兜底页（测试内真实导航落点）。
  if (req.method === 'GET' && url.pathname === '/mock-pay') {
    res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end('<html><body><p>mock hosted payment page</p></body></html>');
    return;
  }
  if (req.method === 'GET' && url.pathname === '/admin/state') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ ...state, filesEvents: filesState.events, hasFile: Boolean(filesState.file) }));
    return;
  }
  if (req.method === 'GET') {
    const pathname = url.pathname;
    if (pathname.endsWith('/api/auth/me')) {
      const auth = req.headers.authorization || '';
      if (!auth.startsWith('Bearer ') || auth.length <= 7) {
        res.writeHead(401, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ success: false, data: null, error: 'unauthorized' }));
        return;
      }
      jsonOk(res, {
        success: true,
        data: {
          token: '',
          user: {
            id: 'fixture-user',
            email: 'poc@example.com',
            full_name: 'PoC',
            public_profile_enabled: false,
          },
          reset_ticket: null,
        },
        error: null,
      });
      return;
    }
    if (pathname.includes('/api/v1/admin/')) {
      if (pathname.includes('/case/403-admin/')) {
        adminErr(res, 403, 'admin_access_denied', 'admin access denied');
        return;
      }
      handleAdminGet(pathname, url, res);
      return;
    }
    if (pathname.endsWith('/api/v1/notifications')) {
      jsonOk(res, {
        notifications: [
          { id: 'ntf-1', owner_user_id: 'fixture-user', user_id: 'fixture-user', event_type: 'share.view', title: '分享链接被访问', body: '材料研发知识库的分享页有新的访客。', data: { workspace_id: 'ws-materials' }, read_at: null, created_at: '2026-09-29T08:00:00Z', updated_at: '2026-09-29T08:00:00Z' },
          { id: 'ntf-2', owner_user_id: 'fixture-user', user_id: 'fixture-user', event_type: 'system', title: '索引完成', body: '合金强度报告的索引已完成。', data: { workspace_id: 'ws-materials' }, read_at: '2026-09-28T10:00:00Z', created_at: '2026-09-28T10:00:00Z', updated_at: '2026-09-28T10:00:00Z' },
        ],
      });
      return;
    }
    const filesMatch = pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)\/files$/);
    if (filesMatch) {
      if (pathname.includes('/case/files-busy/')) {
        jsonOk(res, { files: [busyFileRow()] });
        return;
      }
      if (pathname.includes('/case/files/') && filesState.file) {
        fileEvent('list');
        jsonOk(res, { files: [filesState.file] });
        return;
      }
      jsonOk(res, { files: [] });
      return;
    }
    const sharedKbMatch = pathname.match(/\/api\/shared\/kb\/([^/]+)$/);
    if (sharedKbMatch) {
      const tok = decodeURIComponent(sharedKbMatch[1]);
      if (tok === 'tok-expired') {
        jsonOk(res, {success:false, error:'Invalid or expired share token'});
        return;
      }
      jsonOk(res, {
        success: true,
        data: {
        knowledge_base: {
          id: 'ws-materials',
          title: '公开材料知识库',
          description: '公开分享的特种金属资料',
        },
        share: {
          permission: 'read_only',
          expires_at: null,
          allow_download: true,
          scope: 'full',
        },
        sources: [
          {
            id: 's-shared-1',
            file_name: 'titanium-guide.pdf',
            status: 'completed',
          },
        ],
        owner: {
          display_name: '公开分享者',
          bio: '材料科学专家',
          profile_enabled: true,
        },
        },
      });
      return;
    }
    const publicUserMatch = pathname.match(/\/api\/public\/users\/([^/]+)\/shares$/);
    if (publicUserMatch) {
      const uid = decodeURIComponent(publicUserMatch[1]);
      if (uid === 'u-disabled') {
        // 未开启公开主页：真实后端回 404
        res.writeHead(404, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ success: false, data: null, error: 'not_found' }));
        return;
      }
      jsonOk(res, {
        success: true,
        data: {
          owner: {
            display_name: '李工',
            bio: '高级材料工程师',
            avatar_url: null,
            profile_enabled: true,
          },
          shares: [
            {
              workspace_id: 'ws-materials',
              title: '材料学资料库',
              description: '公开材料文档',
              share_token: 'tok-materials',
              access_level: 'read',
              allow_download: false,
              source_count: 12,
            },
          ],
        },
      });
      return;
    }
    const billingOrderMatch = pathname.match(/\/api\/v1\/billing\/orders\/([^/]+)$/);
    if (billingOrderMatch) {
      const oid = decodeURIComponent(billingOrderMatch[1]);
      jsonOk(res, {
        order_id: oid,
        status: 'paid',
        plan_id: 'pro',
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/plans')) {
      jsonOk(res, {
        ok: true,
        data: {
        current_plan_id: 'free',
        plans: [
          {
            plan_id: 'free',
            name: '免费体验版',
            description: '个人基础问答',
            price_label: 'Free',
            price_label_cny: '¥0',
            price_label_usd: '$0',
            interval: 'month',
            checkout_available: false,
            current: true,
            max_shared_workspaces: 3,
            quotas: [{ metric_type: 'chunk_count', soft_limit: 30000, hard_limit: 800000 }],
          },
          {
            plan_id: 'plus',
            name: 'Plus 进阶版',
            description: '更高频次的检索与写作',
            price_label_cny: '¥39/月',
            price_label_usd: '$5.9/月',
            interval: 'month',
            price_label: 'paid',
            max_shared_workspaces: 30,
            quotas: [{ metric_type: 'chunk_count', soft_limit: 300000, hard_limit: 8000000 }],
            checkout_available: true,
            current: false,
          },
          {
            plan_id: 'pro',
            name: 'Pro 专业版',
            description: '深度知识库与高速 Agent',
            price_label_cny: '¥99/月',
            price_label_usd: '$14.9/月',
            interval: 'month',
            price_label: 'paid',
            max_shared_workspaces: 30,
            quotas: [{ metric_type: 'chunk_count', soft_limit: 300000, hard_limit: 8000000 }],
            checkout_available: true,
            current: false,
          },
          {
            plan_id: 'plus-year',
            name: 'Plus 进阶版（年付）',
            description: '更高频次的检索与写作',
            price_label_cny: '¥390/年',
            price_label_usd: '$59/年',
            interval: 'year',
            price_label: 'paid',
            max_shared_workspaces: 30,
            quotas: [{ metric_type: 'chunk_count', soft_limit: 300000, hard_limit: 8000000 }],
            checkout_available: true,
            current: false,
          },
          {
            plan_id: 'pro-year',
            name: 'Pro 专业版（年付）',
            description: '深度知识库与高速 Agent',
            price_label_cny: '¥990/年',
            price_label_usd: '$149/年',
            interval: 'year',
            price_label: 'paid',
            max_shared_workspaces: 30,
            quotas: [{ metric_type: 'chunk_count', soft_limit: 300000, hard_limit: 8000000 }],
            checkout_available: true,
            current: false,
          },
        ],
        },
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/wallet')) {
      jsonOk(res, {
        ok: true,
        data: {
          user_id: 'fixture-user',
          balance_fen: 2500,
          lifetime_paid_topup_fen: 5000,
        },
      });
      return;
    }
    if (pathname.endsWith('/api/v1/share/quota')) {
      // free 档名额 3；fixture 项目 ws-materials 已分享 → used=1。
      jsonOk(res, { used: 1, max: 3, plan_id: 'free' });
      return;
    }
    const orderMatch = pathname.match(/\/api\/v1\/billing\/orders\/([^/]+)$/);
    if (orderMatch) {
      jsonOk(res, { order_id: decodeURIComponent(orderMatch[1]), status: 'paid', plan_id: 'plus' });
      return;
    }
    if (pathname.endsWith('/api/auth/preferences')) {
      jsonOk(res, preferencesState);
      return;
    }
    if (pathname.endsWith('/api/v1/billing/usage/summary')) {
      jsonOk(res, {
        ok: true,
        data: {
          days: 7,
          total_tokens: 4200,
          total_cost_fen: 35,
          by_model: [
            {
              provider: 'typesafe',
              model: 'jev-lite',
              requests: 12,
              prompt_tokens: 3000,
              completion_tokens: 1200,
              cached_tokens: 0,
              total_tokens: 4200,
              cost_fen: 35,
            },
          ],
          daily: [
            { date: '2026-10-12', model: 'jev-lite', tokens: 2400, cost_fen: 20 },
            { date: '2026-10-13', model: 'jev-lite', tokens: 1800, cost_fen: 15 },
          ],
        },
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/usage/window')) {
      jsonOk(res, {
        ok: true,
        data: {
        plan_id: 'free',
        margin_multiplier: 2,
        rolling_5h: {
          used: 120,
          limit: 1000,
          used_tokens_approx: 120,
          limit_tokens_approx: 1000,
          percentage: 12,
          reset_at: '2026-09-08T12:00:00Z',
        },
        rolling_7d: {
          used: 800,
          limit: 8000,
          used_tokens_approx: 800,
          limit_tokens_approx: 8000,
          percentage: 10,
          reset_at: '2026-09-14T00:00:00Z',
        },
        soft_limit_hit: { rolling_5h: false, rolling_7d: false },
        hard_limit_hit: { rolling_5h: false, rolling_7d: false },
        },
      });
      return;
    }
    if (pathname.includes('/api/v1/billing/usage/history')) {
      jsonOk(res, {
        daily: [
          { date: '2026-09-01', tokens: 100 },
          { date: '2026-09-02', tokens: 140 },
          { date: '2026-09-03', tokens: 90 },
        ],
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/usage/forecast')) {
      jsonOk(res, {
        current_plan: 'free',
        avg_30d_tokens: 110,
        projected_30d_tokens: 3300,
        current_limit_7d: 8000,
        upgrade_recommended: false,
        suggestion_zh: '用量平稳',
        suggestion_en: 'stable',
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/wallet/topup-packs')) {
      jsonOk(res, [
        { pack_id: 'topup_50', amount_fen: 5000, amount_yuan: 50, label_cny: '50元' },
        { pack_id: 'topup_100', amount_fen: 10000, amount_yuan: 100, label_cny: '100元' },
        { pack_id: 'topup_200', amount_fen: 20000, amount_yuan: 200, label_cny: '200元' },
      ]);
      return;
    }
    const shareSettingsMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share\/settings$/);
    if (shareSettingsMatch) {
      jsonOk(res, shareSettingsState);
      return;
    }
    const membersGetMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/members$/);
    if (membersGetMatch) {
      jsonOk(res, { members: membersState });
      return;
    }
    const shareLogsMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share\/access-logs$/);
    if (shareLogsMatch) {
      jsonOk(res, [
        {
          id: 'l1',
          workspace_id: 'ws-materials',
          share_token: 'tok-valid-123',
          action: 'view',
          accessed_at: 1756965600,
        },
      ]);
      return;
    }
    const shareAnalyticsMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share\/analytics$/);
    if (shareAnalyticsMatch) {
      jsonOk(res, [
        { token: 'tok-valid-123', access_level: 'read', total_views: 20, last_accessed_at: 1757224800, created_at: '2026-09-03T00:00:00Z' },
        { token: 'tok-old-2', access_level: 'read', total_views: 15, last_accessed_at: 1756886400, created_at: '2026-09-02T00:00:00Z' },
        { token: 'tok-old-1', access_level: 'read', total_views: 10, last_accessed_at: 1756800000, created_at: '2026-09-01T00:00:00Z' },
      ]);
      return;
    }
    if (pathname.endsWith('/api/v1/documents') && url.searchParams.has('workspace_id')) {
      jsonOk(res, { documents: workspaceDocsState });
      return;
    }
    // D2：非终态资料的状态推送流。发一条 snapshot（当前态）后保持连接；
    // 浏览器导航或测试结束时客户端自行断开。
    const docStreamMatch = pathname.match(/\/api\/v1\/documents\/([^/]+)\/status\/stream$/);
    if (docStreamMatch) {
      const docId = decodeURIComponent(docStreamMatch[1]);
      const doc = workspaceDocsState.find((d) => d.id === docId);
      if (!doc) {
        res.writeHead(404, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ success: false, data: null, error: 'document not found' }));
        return;
      }
      res.writeHead(200, {
        'Content-Type': 'text/event-stream',
        'Cache-Control': 'no-cache',
        Connection: 'keep-alive',
      });
      const payload = { document_id: doc.id, status: doc.status };
      if (doc.pipeline_stage) {
        payload.pipeline_stage = doc.pipeline_stage;
        payload.pipeline_done = doc.pipeline_done;
        payload.pipeline_total = doc.pipeline_total;
      }
      res.write(`event: snapshot\ndata: ${JSON.stringify(payload)}\n\n`);
      return;
    }
    const wsNotesMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/notes$/);
    if (wsNotesMatch) {
      jsonOk(res, { notes: workspaceNotesState });
      return;
    }
    const wsSingleMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)$/);
    if (wsSingleMatch) {
      const wid = decodeURIComponent(wsSingleMatch[1]);
      const found = workspacesState.find((w) => w.id === wid) || {
        id: wid,
        owner_user_id: 'fixture-user',
        owner_id: 'fixture-user',
        name: '材料研发知识库',
        title: '材料研发知识库',
        description: '工作区描述',
        created_at: '2026-09-01T00:00:00Z',
        updated_at: '2026-09-04T00:00:00Z',
        document_count: workspaceDocsState.length,
        status_summary: {},
        shared: true,
      };
      jsonOk(res, { workspace: found });
      return;
    }
    if (pathname.endsWith('/api/v1/workspaces')) {
      jsonOk(res, { workspaces: workspacesState });
      return;
    }
    if (pathname.endsWith('/api/v1/settings/provider-secrets')) {
      const hasByok = pathname.includes('/case/byok');
      const baseSecrets = hasByok
        ? [
            {
              id: 'sec-quick-1',
              purpose: 'quick_chat',
              provider: 'bailian',
              model_hint: 'qwen3.8-flash',
              is_active: true,
            },
          ]
        : [];
      jsonOk(res, {
        secrets: [...baseSecrets, ...secretsState],
      });
      return;
    }
    if (pathname.endsWith('/api/v1/chat/sessions')) {
      if (pathname.includes('/case/sessions-error/')) {
        res.writeHead(500, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ error: 'sessions_unavailable', message: 'fixture list failed' }));
        return;
      }
      if (pathname.includes('/case/sessions-empty/')) {
        jsonOk(res, { sessions: [] });
        return;
      }
      if (pathname.includes('/case/sessions-slow/')) {
        setTimeout(() => {
          jsonOk(res, { sessions: [] });
        }, 2500);
        return;
      }
      const authed = Boolean(req.headers.authorization);
      jsonOk(res, {
        sessions: authed
          ? [...liveSessions.values()].reverse().concat(seedSessions())
          : [],
      });
      return;
    }
    const messagesMatch = pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)\/messages$/);
    if (messagesMatch) {
      const id = decodeURIComponent(messagesMatch[1]);
      const withHistory = pathname.includes('/case/feedback') || id === 'sess-history';
      jsonOk(res, { messages: sessionMessagesFor(id, withHistory) });
      return;
    }
    const sessionMatch = pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)$/);
    if (sessionMatch) {
      const id = decodeURIComponent(sessionMatch[1]);
      const isWs = id === 'sess-ws-901' || pathname.includes('/case/workspace/');
      jsonOk(res, {
        id,
        owner_user_id: 'fixture-user',
        workspace_id: isWs ? 'ws-materials' : null,
        workspace_name: isWs ? '材料研发' : null,
        scope_kind: isWs ? 'workspace' : 'personal',
        agent_type: isWs ? 'rag' : 'chat',
        model_role: isWs ? 'agent' : 'quick_chat',
        created_at: '2026-09-04T00:00:00Z',
        updated_at: '2026-09-04T00:00:00Z',
      });
      return;
    }
  }
  if (req.method === 'POST' && url.pathname === '/admin/resume-stream') {
    streamResumed = true;
    jsonOk(res, { resumed: true });
    return;
  }
  // D1：让 ws-materials 资料列表带上一条 facet_compile 中的 processing 文档。
  if (req.method === 'POST' && url.pathname === '/admin/docs-processing') {
    workspaceDocsState = workspaceDocsWithProcessing.map((d) => ({ ...d }));
    res.writeHead(200, { 'content-type': 'application/json' });
    res.end('{"ok":true}');
    return;
  }
  if (req.method === 'POST' && url.pathname === '/admin/flaky') {
    readBody(req).then((body) => {
      try {
        flakyRemaining = Math.max(0, Number(JSON.parse(body.toString('utf8') || '{}').n ?? 1));
      } catch {
        flakyRemaining = 1;
      }
      jsonOk(res, { flakyRemaining });
    });
    return;
  }
  if (req.method === 'POST' && url.pathname === '/admin/reset') {
    state.aborted = false;
    truncateState.clear();
    nextMessageId = 900;
    streamResumed = false;
    flakyRemaining = 1;
    liveSessions.clear();
    state.requests = 0;
    state.bytesWritten = 0;
    state.lastAuthorization = null;
    state.lastChatBody = null;
    filesState.file = null;
    filesState.events = [];
    secretsState = [];
    adminState = seedAdminState();
    workspacesState = [
      {
        id: 'ws-materials',
        owner_user_id: 'fixture-user',
        owner_id: 'fixture-user',
        name: '材料研发知识库',
        title: '材料研发知识库',
        description: '特种合金与复合材料',
        created_at: '2026-09-01T00:00:00Z',
        updated_at: '2026-09-04T00:00:00Z',
        last_active_at: '2026-09-04T00:00:00Z',
        document_count: 1,
        status_summary: {},
        shared: true,
      },
    ];
    workspaceDocsState = [
      {
        id: 'doc-titanium',
        owner_user_id: 'fixture-user',
        owner_id: 'fixture-user',
        workspace_id: 'ws-materials',
        file_name: 'titanium-spec.pdf',
        mime_type: 'application/pdf',
        file_size: 1024,
        status: 'completed',
        chunk_count: 12,
        created_at: '2026-09-02T00:00:00Z',
        updated_at: '2026-09-02T00:00:00Z',
      },
    ];
    workspaceNotesState = [
      {
        id: 'note-weekly',
        workspace_id: 'ws-materials',
        title: '周会讨论要点',
        content: '# 周会讨论\n- 重点跟进抗拉强度',
        preview: '重点跟进抗拉强度',
        created_at: '2026-09-03T00:00:00Z',
        updated_at: '2026-09-03T00:00:00Z',
      },
    ];
    shareSettingsState = {
      access_level: 'link',
      allow_download: true,
      anon_question_limit: 10,
      member_question_limit: null,
      share_tokens: [
        {
          token: 'tok-valid-123',
          access_level: 'read',
          expires_at: null,
          revoked_at: null,
          access_count: 3,
        },
      ],
      members: [],
    };
    membersState = [
      {
        member_id: 'm-owner',
        user_id: 'fixture-user',
        email: 'owner@example.com',
        role: 'admin',
        status: 'accepted',
        invited_at: '2026-09-01T00:00:00Z',
      },
    ];
    res.writeHead(204);
    res.end();
    return;
  }

  if (req.method === 'PUT' && /\/upload\//.test(url.pathname)) {
    fileEvent('put');
    req.resume();
    req.on('end', () => {
      cors(res);
      res.writeHead(204);
      res.end();
    });
    return;
  }

  if (req.method === 'PUT' && url.pathname.endsWith('/api/auth/preferences')) {
    readBody(req).then((buf) => {
      try {
        preferencesState = JSON.parse(buf.toString('utf8') || '{}');
      } catch {
        preferencesState = preferencesState;
      }
      jsonOk(res, preferencesState);
    });
    return;
  }

  if (req.method === 'PATCH') {
    const wsMatch = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)$/);
    if (wsMatch) {
      const wid = decodeURIComponent(wsMatch[1]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const found = workspacesState.find((w) => w.id === wid);
        if (found) {
          if (body.name) found.name = body.name;
          if (body.description != null) found.description = body.description;
          found.updated_at = '2026-09-08T00:00:00Z';
          jsonOk(res, { workspace: found });
          return;
        }
        jsonOk(res, {
          workspace: {
            id: wid,
            owner_user_id: 'fixture-user',
            owner_id: 'fixture-user',
            name: body.name || '工作区',
            title: body.name || '工作区',
            description: body.description || '',
            created_at: '2026-09-01T00:00:00Z',
            updated_at: '2026-09-08T00:00:00Z',
            document_count: 0,
            status_summary: {},
            shared: false,
          },
        });
      });
      return;
    }
    const sessionMatch = url.pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)$/);
    if (sessionMatch) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        jsonOk(res, {
          id: decodeURIComponent(sessionMatch[1]),
          owner_user_id: 'fixture-user',
          workspace_id: 'ws-materials',
          scope_kind: 'workspace',
          title: body.title || '会话',
          pinned: Boolean(body.pinned),
          agent_type: 'rag',
          model_role: 'agent',
          created_at: '2026-09-04T00:00:00Z',
          updated_at: '2026-09-08T00:00:00Z',
        });
      });
      return;
    }
    const noteMatch = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/notes\/([^/]+)$/);
    if (noteMatch) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        jsonOk(res, {
          note: {
            id: decodeURIComponent(noteMatch[2]),
            workspace_id: decodeURIComponent(noteMatch[1]),
            title: body.title || '笔记',
            content: body.content || '',
            preview: (body.content || '').slice(0, 40),
            created_at: '2026-09-03T00:00:00Z',
            updated_at: '2026-09-08T00:00:00Z',
          },
        });
      });
      return;
    }
  }

  if (req.method === 'PUT') {
    const shareSettingsPut = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share\/settings$/);
    if (shareSettingsPut) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        if (body.access_level !== undefined) shareSettingsState.access_level = body.access_level;
        if (body.allow_download !== undefined) shareSettingsState.allow_download = body.allow_download;
        jsonOk(res, shareSettingsState);
      });
      return;
    }
    const noteUpdateMatch = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/notes\/([^/]+)$/);
    if (noteUpdateMatch) {
      const noteId = decodeURIComponent(noteUpdateMatch[2]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const note = workspaceNotesState.find((n) => n.id === noteId);
        if (!note) { jsonOk(res, { error: 'not found' }); return; }
        if (body.title !== undefined) note.title = body.title;
        if (body.content !== undefined) { note.content = body.content; note.preview = body.content.slice(0, 50); }
        note.updated_at = new Date().toISOString();
        jsonOk(res, { note });
      });
      return;
    }
  }

  if (req.method === 'PUT' && url.pathname.endsWith('/api/v1/settings/provider-secrets')) {
    readBody(req).then((buf) => {
      const body = JSON.parse(buf.toString('utf8') || '{}');
      const newSec = {
        id: `sec-${Date.now()}`,
        provider: body.provider,
        purpose: body.purpose,
        model_hint: body.model_hint,
        is_active: true,
      };
      secretsState = secretsState.filter((s) => s.purpose !== body.purpose);
      secretsState.push(newSec);
      jsonOk(res, { success: true, data: newSec });
    });
    return;
  }

  if (req.method === 'DELETE') {
    const adminUserMatch = url.pathname.match(/\/api\/v1\/admin\/users\/([^/]+)$/);
    if (adminUserMatch) {
      const userId = decodeURIComponent(adminUserMatch[1]);
      for (const owner of Object.keys(adminState.users)) {
        adminState.users[owner] = adminState.users[owner].filter((u) => u.id !== userId);
      }
      adminOk(res, null);
      return;
    }
    const shareTokenDelete = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share\/([^/]+)$/);
    if (shareTokenDelete) {
      // 后端 revoke 语义：标记 revoked_at；无存活 token 时 access_level 回落 private。
      const tok = decodeURIComponent(shareTokenDelete[2]);
      for (const t of shareSettingsState.share_tokens) {
        if (t.token === tok) t.revoked_at = new Date().toISOString();
      }
      if (!shareSettingsState.share_tokens.some((t) => t.revoked_at === null)) {
        shareSettingsState.access_level = 'private';
      }
      jsonOk(res, {});
      return;
    }
    const memberDelete = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/members\/([^/]+)$/);
    if (memberDelete) {
      const memberId = decodeURIComponent(memberDelete[2]);
      membersState = membersState.filter((m) => m.member_id !== memberId);
      jsonOk(res, {});
      return;
    }
    const wsDelete = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)$/);
    if (wsDelete && !url.pathname.includes('/documents') && !url.pathname.includes('/notes') && !url.pathname.includes('/share')) {
      const wid = decodeURIComponent(wsDelete[1]);
      workspacesState = workspacesState.filter((w) => w.id !== wid);
      res.writeHead(204);
      res.end();
      return;
    }
    const sessionDelete = url.pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)$/);
    if (sessionDelete && !url.pathname.includes('/files') && !url.pathname.includes('/messages')) {
      res.writeHead(204);
      res.end();
      return;
    }
    const wsDocMatch = url.pathname.match(/\/api\/v1\/documents\/([^/]+)$/);
    if (wsDocMatch) {
      const docId = decodeURIComponent(wsDocMatch[1]);
      workspaceDocsState = workspaceDocsState.filter((d) => d.id !== docId);
      res.writeHead(204);
      res.end();
      return;
    }
    const wsNoteMatch = url.pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/notes\/([^/]+)$/);
    if (wsNoteMatch) {
      const noteId = decodeURIComponent(wsNoteMatch[2]);
      workspaceNotesState = workspaceNotesState.filter((n) => n.id !== noteId);
      res.writeHead(204);
      res.end();
      return;
    }
    const secMatch = url.pathname.match(/\/api\/v1\/settings\/provider-secrets\/([^/]+)$/);
    if (secMatch) {
      const secId = decodeURIComponent(secMatch[1]);
      secretsState = secretsState.filter((s) => s.id !== secId);
      jsonOk(res, { success: true, data: {} });
      return;
    }
    const delMatch = url.pathname.match(/\/api\/v1\/chat\/sessions\/[^/]+\/files\/([^/]+)$/);
    if (delMatch) {
      const bindingId = decodeURIComponent(delMatch[1]);
      if (filesState.file && filesState.file.binding_id === bindingId) {
        filesState.file = null;
      }
      jsonOk(res, { status: 'deleted' });
      return;
    }
  }

  if (req.method === 'POST') {
    const pathname = url.pathname;
    const truncateMatch = pathname.match(
      /\/api\/v1\/chat\/sessions\/([^/]+)\/messages\/truncate$/,
    );
    if (truncateMatch) {
      const id = decodeURIComponent(truncateMatch[1]);
      readBody(req).then((buf) => {
        let from = null;
        try {
          from = JSON.parse(buf.toString('utf8') || '{}').from_message_id;
        } catch {}
        const messages = sessionMessagesFor(id, id === 'sess-history');
        const pos = messages.findIndex((m) => m.id === from);
        if (pos === -1) {
          cors(res);
          res.writeHead(404, { 'Content-Type': 'application/json' });
          res.end(JSON.stringify({ error: 'not_found', message: 'message not found' }));
          return;
        }
        if (messages[pos].role !== 'user') {
          cors(res);
          res.writeHead(400, { 'Content-Type': 'application/json' });
          res.end(
            JSON.stringify({
              error: 'truncate_from_non_user',
              message: 'truncate target must be a user message',
            }),
          );
          return;
        }
        const deleted = messages.length - pos;
        messages.splice(pos);
        jsonOk(res, { deleted });
      });
      return;
    }
    if (/\/api\/v1\/notifications\/[^/]+\/read$/.test(pathname)) {
      jsonOk(res, { ok: true });
      return;
    }
    const shareCreateMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/share$/);
    if (shareCreateMatch) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const token = `tok-${Date.now()}`;
        // 后端 create_share_link 只追加 token；access_level 由后续 PUT settings 设置。
        shareSettingsState.share_tokens.push({
          token,
          access_level: 'read',
          expires_at: body.expires_at || null,
          revoked_at: null,
          access_count: 0,
        });
        jsonOk(res, { share_token: token });
      });
      return;
    }
    const memberInviteMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/members\/invite$/);
    if (memberInviteMatch) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const member = {
          member_id: `m-${Date.now()}`,
          user_id: '',
          email: body.email || '',
          role: body.role === 'editor' ? 'write' : 'read',
          status: 'pending',
          invited_at: new Date().toISOString(),
        };
        membersState.push(member);
        jsonOk(res, member);
      });
      return;
    }
    if (pathname.endsWith('/api/v1/workspaces')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const newWs = {
          id: `ws-${Date.now()}`,
          owner_user_id: 'fixture-user',
          owner_id: 'fixture-user',
          name: body.name || '新工作区',
          title: body.name || '新工作区',
          description: body.description || '',
          created_at: '2026-09-05T00:00:00Z',
          updated_at: '2026-09-05T00:00:00Z',
          last_active_at: '2026-09-05T00:00:00Z',
          document_count: 0,
          status_summary: {},
          shared: false,
        };
        workspacesState.push(newWs);
        jsonOk(res, { workspace: newWs });
      });
      return;
    }
    const wsDocCreate = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/documents$/);
    if (wsDocCreate) {
      const wid = decodeURIComponent(wsDocCreate[1]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const id = `doc-${Date.now()}`;
        workspaceDocsState.push({
          id,
          owner_user_id: 'fixture-user',
          owner_id: 'fixture-user',
          workspace_id: wid,
          file_name: body.filename || 'upload.txt',
          mime_type: body.mime_type || 'text/plain',
          file_size: body.file_size || 1,
          status: 'completed',
          chunk_count: 1,
          created_at: '2026-09-08T00:00:00Z',
          updated_at: '2026-09-08T00:00:00Z',
        });
        jsonOk(res, {
          document_id: id,
          upload_url: `http://127.0.0.1:${PORT}/upload/${id}`,
          status: 'pending',
        });
      });
      return;
    }
    const sourceUrlMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/sources\/url$/);
    if (sourceUrlMatch) {
      jsonOk(res, {
        document_id: `doc-url-${Date.now()}`,
        upload_url: '',
        status: 'completed',
      });
      return;
    }
    const createNoteMatch = pathname.match(/\/api\/v1\/workspaces\/([^/]+)\/notes$/);
    if (createNoteMatch) {
      const wid = decodeURIComponent(createNoteMatch[1]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const newNote = {
          id: `note-${Date.now()}`,
          workspace_id: wid,
          title: body.title || '无标题笔记',
          content: body.content || '',
          preview: (body.content || '').slice(0, 50),
          created_at: '2026-09-05T00:00:00Z',
          updated_at: '2026-09-05T00:00:00Z',
        };
        workspaceNotesState.push(newNote);
        jsonOk(res, { note: newNote });
      });
      return;
    }
    if (pathname.endsWith('/api/v1/billing/checkout-session')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        jsonOk(res, {
          url: `http://127.0.0.1:${PORT}/mock-pay?session=cs_test_999`,
          session_id: 'cs_test_999',
          order_id: 'ord_test_888',
        });
      });
      return;
    }
    if (pathname.endsWith('/api/v1/admin/billing/block')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const acc = adminState.accounts.find((a) => a.id === body.owner_user_id);
        if (!acc) {
          adminErr(res, 404, 'admin_not_found', 'account not found');
          return;
        }
        acc.blocked = Boolean(body.blocked);
        adminOk(res, null);
      });
      return;
    }
    if (pathname.endsWith('/api/v1/feedback')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        if (!body.message || !String(body.message).trim()) {
          res.writeHead(400, { 'content-type': 'application/json' });
          res.end(JSON.stringify({ error: 'feedback_message_empty', message: 'message must not be empty' }));
          return;
        }
        const row = {
          id: `fb-${Date.now()}`,
          owner_user_id: 'fixture-user',
          user_id: 'fixture-user',
          kind: body.kind === 'bug' ? 'bug' : 'general',
          message: String(body.message),
          page_url: body.page_url || '',
          locale: body.locale || '',
          app_version: body.app_version || '',
          created_at: new Date().toISOString(),
        };
        adminState.feedback.unshift(row);
        res.writeHead(201, { 'content-type': 'application/json' });
        res.end(JSON.stringify(row));
      });
      return;
    }
    if (pathname.endsWith('/api/v1/admin/notifications/broadcast')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        adminState.broadcasts.push({
          event_type: body.event_type || 'admin.broadcast',
          title: body.title,
          body: body.body,
        });
        adminOk(res, { created: adminState.broadcasts.length });
      });
      return;
    }
    const flagReqReview = pathname.match(
      /\/api\/v1\/admin\/feature-flags\/change-requests\/([^/]+)\/review$/,
    );
    if (flagReqReview) {
      const reqId = decodeURIComponent(flagReqReview[1]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const request = adminState.requests.find((r) => r.id === reqId);
        if (!request) {
          adminErr(res, 404, 'admin_not_found', 'change request not found');
          return;
        }
        request.status = body.approved ? 'approved' : 'rejected';
        request.reviewed_by = 'fixture-user';
        request.review_note = body.review_note || null;
        request.reviewed_at = 1725485100;
        if (body.approved) {
          request.executed_at = 1725485100;
          const flag = adminState.flags.find((f) => f.key === request.flag_key);
          if (flag) {
            flag.enabled = request.requested_enabled;
            flag.effective_enabled = request.requested_enabled;
            flag.has_pending_request = false;
          }
        }
        adminOk(res, request);
      });
      return;
    }
    const flagReqCreate = pathname.match(/\/api\/v1\/admin\/feature-flags\/([^/]+)\/change-requests$/);
    if (flagReqCreate) {
      const flagKey = decodeURIComponent(flagReqCreate[1]);
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        const flag = adminState.flags.find((f) => f.key === flagKey);
        if (!flag) {
          adminErr(res, 404, 'admin_not_found', 'flag not found');
          return;
        }
        const request = {
          id: `req-${adminState.requests.length + 1}-${Date.now()}`,
          flag_key: flagKey,
          current_enabled: flag.enabled,
          requested_enabled: Boolean(body.enabled),
          reason: body.reason || '',
          status: 'pending',
          requested_by: 'fixture-user',
          reviewed_by: null,
          review_note: null,
          created_at: 1725485000,
          reviewed_at: null,
          executed_at: null,
        };
        adminState.requests.push(request);
        flag.has_pending_request = true;
        adminOk(res, request);
      });
      return;
    }
    if (pathname.endsWith('/api/auth/login')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        if (body.password === 'wrong') {
          res.writeHead(401, { 'Content-Type': 'application/json' });
          res.end(JSON.stringify({ success: false, data: null, error: '账号或密码错误' }));
          return;
        }
        jsonOk(res, {
          success: true,
          data: {
            token: 'test-login-token-999',
            user: {
              id: 'user-auth-1',
              email: body.email || 'user@example.com',
              full_name: '测试用户',
              public_profile_enabled: false,
            },
            reset_ticket: null,
          },
          error: null,
        });
      });
      return;
    }
    if (pathname.endsWith('/api/auth/register')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        jsonOk(res, {
          success: true,
          data: {
            token: 'test-reg-token-888',
            user: {
              id: 'user-reg-1',
              email: body.email,
              full_name: body.full_name || '新注册用户',
              public_profile_enabled: false,
            },
            reset_ticket: null,
          },
          error: null,
        });
      });
      return;
    }
    if (pathname.endsWith('/api/auth/reset/send-code')) {
      readBody(req).then(() => {
        jsonOk(res, { success: true, data: {}, error: null });
      });
      return;
    }
    if (pathname.endsWith('/api/auth/reset/verify-code')) {
      readBody(req).then((buf) => {
        const body = JSON.parse(buf.toString('utf8') || '{}');
        if (body.code === '000000') {
          res.writeHead(400, { 'Content-Type': 'application/json' });
          res.end(JSON.stringify({ success: false, data: null, error: '验证码无效' }));
          return;
        }
        jsonOk(res, {
          success: true,
          data: {
            token: '',
            user: { id: '', email: body.email, full_name: '' },
            reset_ticket: 'valid-reset-ticket-123',
          },
          error: null,
        });
      });
      return;
    }
    if (pathname.endsWith('/api/auth/reset/confirm')) {
      readBody(req).then(() => {
        jsonOk(res, { success: true, data: {}, error: null });
      });
      return;
    }
    if (pathname.endsWith('/api/v1/chat/sessions')) {
      req.resume();
      req.on('end', () => {
        const id = pathname.includes('/case/files/') ? 'sess-file-1' : 'sess-900';
        jsonOk(res, sessionJson(id, '夹具会话'));
      });
      return;
    }
    const createFile = pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)\/files$/);
    if (createFile) {
      readBody(req).then((buf) => {
        let filename = 'notes.txt';
        let mimeType = 'text/plain';
        let fileSize = 5;
        try {
          const parsed = JSON.parse(buf.toString('utf8') || '{}');
          filename = parsed.filename || filename;
          mimeType = parsed.mime_type || mimeType;
          fileSize = Number(parsed.file_size || fileSize);
        } catch {
          // keep defaults
        }
        fileEvent('presign');
        filesState.file = {
          binding_id: 'bind-file-1',
          document_id: 'doc-file-1',
          file_name: filename,
          mime_type: mimeType,
          file_size: fileSize,
          status: 'pending',
          created_at: '2026-09-04T00:00:00Z',
        };
        jsonOk(res, {
          document_id: 'doc-file-1',
          upload_url: `http://127.0.0.1:${PORT}${pathname.includes('/case/files/') ? '/case/files' : ''}/upload/doc-file-1`,
          status: 'pending',
        });
      });
      return;
    }
    const completeMatch = pathname.match(/\/api\/v1\/documents\/([^/]+)\/complete-upload$/);
    if (completeMatch) {
      req.resume();
      req.on('end', () => {
        fileEvent('complete');
        if (filesState.file && filesState.file.document_id === decodeURIComponent(completeMatch[1])) {
          filesState.file = { ...filesState.file, status: 'completed' };
        }
        jsonOk(res, { status: 'completed' });
      });
      return;
    }
    const reindexMatch = pathname.match(/\/api\/v1\/documents\/([^/]+)\/reindex$/);
    if (reindexMatch) {
      req.resume();
      req.on('end', () => {
        if (filesState.file && filesState.file.document_id === decodeURIComponent(reindexMatch[1])) {
          filesState.file = { ...filesState.file, status: 'completed' };
        }
        jsonOk(res, { status: 'queued' });
      });
      return;
    }
    const feedbackMatch = pathname.match(/\/api\/v1\/chat\/sessions\/([^/]+)\/messages\/([^/]+)\/feedback$/);
    if (feedbackMatch) {
      readBody(req).then(() => {
        if (pathname.includes('/case/feedback-fail/')) {
          res.writeHead(500, { 'Content-Type': 'application/json' });
          res.end(JSON.stringify({ error: 'internal_error', message: 'feedback failed' }));
          return;
        }
        jsonOk(res, {});
      });
      return;
    }

    // 读出 chat JSON，供 scope bar 断言 capabilities / agent_type
    readBody(req).then((buf) => {
      try {
        state.lastChatBody = JSON.parse(buf.toString('utf8') || '{}');
      } catch {
        state.lastChatBody = null;
      }
      state.requests += 1;
      state.lastAuthorization = req.headers.authorization || null;
      if (url.pathname === '/case/401/api/v1/chat') {
        res.writeHead(401, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ error: 'unauthorized', message: 'invalid or missing token' }));
        return;
      }
      if (url.pathname === '/case/bad-json/api/v1/chat') {
        sseHead(res);
        writePiece(res, 'event: token\ndata: {not-valid-json\n\n');
        res.end();
        return;
      }
      if (url.pathname === '/case/slow/api/v1/chat') {
        streamSlow(req, res);
        return;
      }
      if (url.pathname === '/case/markdown/api/v1/chat') {
        streamMarkdown(req, res);
        return;
      }
      if (url.pathname === '/case/citations/api/v1/chat') {
        streamCitations(req, res);
        return;
      }
      if (url.pathname === '/case/progress/api/v1/chat') {
        streamProgress(req, res);
        return;
      }
      if (url.pathname === '/case/e53/api/v1/chat') {
        streamE53(req, res);
        return;
      }
      if (url.pathname === '/case/files/api/v1/chat') {
        streamShortOk(req, res, 'sess-file-1');
        return;
      }
      if (url.pathname === '/case/feedback/api/v1/chat') {
        streamShortOk(req, res, 'sess-history');
        return;
      }
      if (url.pathname === '/case/flaky/api/v1/chat') {
        if (flakyRemaining > 0) {
          flakyRemaining -= 1;
          res.writeHead(503, { 'Content-Type': 'application/json' });
          res.end(JSON.stringify({ error: 'service_unavailable', message: 'server busy, retry later' }));
          return;
        }
        streamFixture(req, res, url);
        return;
      }
      const replayMatch = url.pathname.match(/^\/replay\/([a-z0-9-]+)\/api\/v1\/chat$/);
      if (replayMatch) {
        streamReplay(req, res, replayMatch[1]);
        return;
      }
      if (url.pathname === '/api/v1/chat') {
        streamFixture(req, res, url);
        return;
      }
      // /bytes/:n/api/v1/chat — 字节切片模式（UTF-8 跨包），query 无法放在 base URL 里
      const bytesMatch = url.pathname.match(/^\/bytes\/(\d+)\/api\/v1\/chat$/);
      if (bytesMatch) {
        const byteUrl = new URL(`${url.origin}/api/v1/chat?split=bytes&n=${bytesMatch[1]}`);
        streamFixture(req, res, byteUrl);
        return;
      }
      // /hang/:n/api/v1/chat — 第 n 块后停摆，POST /admin/resume-stream 放行
      const hangMatch = url.pathname.match(/^\/hang\/(\d+)\/api\/v1\/chat$/);
      if (hangMatch) {
        const hangUrl = new URL(`${url.origin}/api/v1/chat?hangafter=${hangMatch[1]}`);
        streamFixture(req, res, hangUrl);
        return;
      }
      // /tick/:ms/api/v1/chat — 每块间隔 ms 毫秒，供流式中交互用例
      const tickMatch = url.pathname.match(/^\/tick\/(\d+)\/api\/v1\/chat$/);
      if (tickMatch) {
        const tickUrl = new URL(`${url.origin}/api/v1/chat?tick=${tickMatch[1]}`);
        streamFixture(req, res, tickUrl);
        return;
      }
      // /steps/:ms/api/v1/chat — 分步事件流（完整 SSE 帧 + tick 间隔）
      const stepsMatch = url.pathname.match(/^\/steps\/(\d+)\/api\/v1\/chat$/);
      if (stepsMatch) {
        const stepsUrl = new URL(`${url.origin}/api/v1/chat?stream=steps&tick=${stepsMatch[1]}`);
        streamFixture(req, res, stepsUrl);
        return;
      }
      res.writeHead(404, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify({ error: 'not_found' }));
    });
    return;
  }

  res.writeHead(404, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ error: 'not_found' }));
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`fixture-sse-server listening on http://127.0.0.1:${PORT}`);
});
