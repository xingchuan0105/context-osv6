---
title: API Access for Agents
description: Agent-readable reference for project-scoped access in both tracks — Cloud API (hosted content) and Local MCP (self-hosted instance via context-os-mcp). Agent Pack fields, MCP endpoint, tool catalog, REST surface, error codes.
updated: 2026-10-14
translated_from: 2026-10-14
---

This page is the agent-readable entry point for **project-scoped** API access. Human readers may prefer the [Cloud API guide](/help/api-access) or the [Local MCP guide](/integrations/mcp).

## Two tracks — pick by where content lives

| Track | Content | Query runs on | Entry point |
| --- | --- | --- | --- |
| **Cloud API** | Hosted on `app.contextlm.top` | Platform agent | `POST {api_base}/api/v1/mcp` or REST; key = cloud key |
| **Local MCP** | Stays on the user's machine | The local Context OS instance | `context-os-mcp` (stdio) → `http://127.0.0.1:18080`; key = local key |

Both tracks expose the **same `workspace.*` tool catalog** over the same JSON-RPC envelope. Local MCP additionally resolves `jev.*` / `llm.forward` locally (see below). Sharing local content requires uploading it to a cloud project first — share links are a cloud capability.

## Cloud API — connection (minimum)

A human creates a **cloud key** in the product (share center → Cloud API tab), then pastes the **Agent Pack** into the client. The pack includes:

| Field | Meaning |
| --- | --- |
| `workspace_id` | Target project UUID (required on every `tools/call`) |
| `api_base` | HTTPS origin of the API |
| `mcp_http` | `{api_base}/api/v1/mcp` — cloud API's MCP-compatible endpoint |
| `api_key` | Cloud key; send as `Authorization: Bearer <api_key>` |
| `docs_human` | `{origin}/help/api-access` |
| `docs_agent` | `{origin}/help/api-access/agents` (this page) |

## Scope

- `workspace` maps to `workspace_id` — one key, one project.
- Prefer the **unified MCP** entry point at `POST /api/v1/mcp`.
- REST/SSE remains available for UI, streaming, and binary uploads.

## Typical workflow

1. The human creates a project in the product UI.
2. On that project's **Cloud API** tab, they create a **cloud key** (`index` and/or `query`).
3. They click **Copy agent pack** once and paste it into Cursor / Claude / another agent.
4. The agent uses that key plus `workspace_id` for upload, indexing, and RAG.

Agents do **not** need an account-level key for normal use.

## Authentication

- **Agents (external automation):** `Authorization: Bearer <api_key>` on `POST /api/v1/mcp` and scoped REST routes. Permission checks apply to the key (`index`, `query`).
- **Human UI (interactive sessions):** user JWT. Signed-in users are not subject to API-key permission strings.
- **Cloud keys** (scoped to one `workspace_id` on the hosted deployment): default permissions `index`, `query` when omitted at creation — call `workspace.*` MCP tools only.
- **Local keys** (scoped to a `workspace_id` on the user's own instance): same permission model, issued by that instance.
- **Short-lived user tokens:** `POST /api/auth/agent-token` with a session JWT mints a user-scoped token (`ttl_minutes` 5–1440, default 120) for automation that genuinely needs user-level calls. Not available to API keys.

Create cloud keys (product path): `POST /api/v1/workspaces/{workspace_id}/api-keys` (signed-in user session only; managed from the Cloud API tab).

## Unified MCP

| Method | Path | Purpose |
| --- | --- | --- |
| `POST` | `/api/v1/mcp` | JSON-RPC: `initialize`, `tools/list`, `tools/call` |
| `GET` | `/api/v1/mcp` | SSE `ready` event with tool catalog summary |
| `GET` | `/api/v1/mcp/manifest` | Anonymous-readable capability manifest — full tool catalog with `auth_scope` (`workspace` / `account` / `user_session`), auth scheme, and doc links; derived from the same catalog as `tools/list` |

### Project tools (require `arguments.workspace_id`)

| Tool | Permission | Purpose |
| --- | --- | --- |
| `workspace.create_upload` | `index` | Start file upload → returns `upload_url` |
| `workspace.complete_upload` | `index` | Finalize after HTTP PUT |
| `workspace.document_status` | `index` or `query` | Poll until `completed` |
| `workspace.add_url_source` | `index` | Add URL source |
| `workspace.list_sources` | `query` | List sources |
| `workspace.rag_query` | `query` | RAG |
| `workspace.search_query` | `query` | Web search (native tools) |
| `workspace.chat` | `query` | Legacy alias for RAG |

### User-session share tools (require user JWT / agent token — **not** project keys)

| Tool | Purpose |
| --- | --- |
| `workspace.share_create_link` | Create share link; enables share slot |
| `workspace.share_get_settings` | Settings, tokens, members |
| `workspace.share_update_settings` | `access_level` private\|link\|public, download, daily limits |
| `workspace.share_revoke_link` | Revoke token |
| `workspace.share_invite_member` | Invite member by email |
| `account.share_quota` | Owner used/max/plan share slots |

Project keys receive `api_key_forbidden` on these tools.

### Local-only tools (Local MCP track — resolved inside `context-os-mcp`, never reach the gateway)

| Tool | Credential | Purpose |
| --- | --- | --- |
| `jev.evaluate` | TypeSafe official key (direct, unbilled) or contextlm key (relayed via `{api_base}/api/v1/jev`, billed to that key owner's cloud wallet) | Run Jev System One noul questions over a caller-supplied state |
| `jev.route` | same | Jev routing verdicts |
| `jev.judge` | same | Jev judging verdicts |
| `llm.forward` | own LLM key only (`CONTEXT_OS_LLM_*` / `OPENAI_*`) | Forward to your own model provider; the platform does not relay other providers |

Example `tools/call`:

```json
{
  "jsonrpc": "2.0",
  "id": "1",
  "method": "tools/call",
  "params": {
    "name": "workspace.rag_query",
    "arguments": {
      "workspace_id": "11111111-1111-1111-1111-111111111111",
      "query": "Summarize the indexed docs"
    }
  }
}
```

### Upload orchestration (MCP + HTTP)

1. `workspace.create_upload` → `document_id`, `upload_url`
2. `HTTP PUT` bytes to `upload_url`
3. `workspace.complete_upload`
4. Poll `workspace.document_status` until `completed`
5. `workspace.rag_query`

## Public share Q&A (no key required)

A public share link (`/shared/kb/<token>`) is itself an agent-callable surface when the owner enabled visitor Q&A:

```
POST {api_base}/api/v1/chat
{ "query": "<question>", "source_type": "share", "source_token": "<token>" }
```

No `Authorization` header. Answers bill to the share owner; per-visitor daily caps may apply; a Turnstile token may be required if the deployment configures it (`turnstile_required`).

## REST endpoints (advanced / UI)

REST routes enforce the **same project scope and permission rules** as MCP. A project key cannot access another project's resources. UI-only routes (share, members, notes, notifications, key management) require a **user session** — project keys receive `403 api_key_forbidden`.

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/api/v1/sources?workspace_id={workspace_id}` | List sources |
| `POST` | `/api/v1/workspaces/{workspace_id}/documents` | Create file upload |
| `POST` | `/api/v1/documents/{document_id}/complete-upload` | Finish upload |
| `POST` | `/api/v1/chat` | REST/SSE chat (`capabilities`: `rag` / `search`) |
| `GET` | `/api/v1/agent/operation-guides/{mode}` | Prefetch guide (`rag`, `search`, `index`, `workspace.create`) |

## Deprecated MCP path

- `POST /mcp/workspaces/{workspace_id}` — legacy; injects `workspace_id` from URL. Migrate to `/api/v1/mcp`.

## Progressive disclosure (`agent_operation_guide`)

Every MCP `tools/call` success includes `agent_operation_guide` in `structuredContent`. On failure the HTTP status is still **200**; the body is a JSON-RPC envelope with `error.data.agent_operation_guide` (and `error.data.error` for the business error code). Modes: `rag`, `search`, `index`, `workspace.create`.

REST endpoints keep flat JSON errors with normal HTTP status codes (403/400/etc.).

## Common errors

### MCP `tools/call` (HTTP 200, JSON-RPC `error`)

- `org_key_cannot_call_workspace_tools`: account-scoped credential called a project tool (use a project key)
- `workspace_key_cannot_call_org_tools`: project key called an internal provisioning tool (create the project in the UI first)
- `workspace_scope_mismatch`: key used for wrong `workspace_id`
- `missing_permission`: key lacks required permission
- `docscope_required`: RAG with no completed documents
- `rag_runtime_not_configured`: RAG backend not configured in test/dev environments

### REST (HTTP 403/400 flat JSON)

- `api_key_forbidden`: project key attempted a user-only endpoint (key management, profile, preferences, message feedback)
- `workspace_access_required`: signed-in user lacks access to this project
- `workspace_key_cannot_call_org_tools`, `workspace_scope_mismatch`, `missing_permission`: same semantics as MCP
