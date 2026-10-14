---
title: Agent quickstart
description: Connect a Context OS project to your agent in three steps — mint a cloud key, copy the Agent Pack, run the first query. Agents can read and execute this page directly; use Local MCP when content must stay on-device.
updated: 2026-10-14
translated_from: 2026-10-14
---

For two audiences: **humans** follow the three steps to plug a cloud project into an agent; **agents** receive the Agent Pack and execute the connection steps themselves, no UI involved. Full field, permission, and error-code reference: [Agent API reference](/help/api-access/agents).

## Step 0: pick the track

- Content hosted in the cloud (or uploadable) → **Cloud API** — this page.
- Content must stay on your machine → [Local MCP](/integrations/mcp) (`context-os-mcp` over stdio).
- Per-client UI setup (Cursor, Claude Desktop, …) → [Integrations](/integrations).

## Step 1 (human): mint a cloud key, copy the Agent Pack

1. Open the project → share center → **Cloud API** tab → **Create cloud key**; grant `index` (if the agent should ingest) and `query`.
2. Click **Copy agent pack** — the key is shown only once — and paste the JSON to your agent; or enter `mcp_http` and `api_key` in the client's MCP settings per the [client guides](/integrations).

## Step 2 (agent): connect and run the first query

With the Agent Pack (`api_base`, `api_key`, `workspace_id`, `mcp_http`):

1. `POST {mcp_http}` with JSON-RPC `initialize`; send `Authorization: Bearer {api_key}` on every request.
2. `tools/list` to fetch the catalog — project tools live under `workspace.*`; pass `arguments.workspace_id` on every call.
3. Retrieval and Q&A: `workspace.rag_query` (`query` = the user's question). When the project has no completed sources yet, orchestrate the upload: `create_upload` → HTTP PUT `upload_url` → `complete_upload` → poll `document_status` until `completed` → then `rag_query`.
4. On failure read `error.data.agent_operation_guide` in the JSON-RPC error (HTTP status stays 200), fix and retry; error codes are listed in the [Agent API reference](/help/api-access/agents).

Without a key you can still `GET {api_base}/api/v1/mcp/manifest` anonymously — the tool catalog, auth scheme, and doc entry points are all in it.

## Instruction block: hand this to your agent

The block below is self-contained — paste it into Cursor / Claude together with the Agent Pack:

```text
You have been given a Context OS Agent Pack for a cloud project (api_base, api_key, workspace_id, mcp_http).
- Call JSON-RPC at {mcp_http} with header Authorization: Bearer {api_key}; run initialize first, then tools/list to confirm the catalog.
- Use workspace.rag_query for retrieval and Q&A; arguments.workspace_id is required on every call.
- To upload sources, orchestrate create_upload → HTTP PUT upload_url → complete_upload → document_status (poll until completed), then rag_query.
- On any tools/call failure, read error.data.agent_operation_guide and adjust; if still stuck, consult {docs_agent}.
```

## Key scope in one paragraph

A cloud key binds to exactly one project and carries only `index` / `query`; share management, members, and key management are user-session operations that agent keys cannot call (use a short-lived user token when genuinely needed — see the reference). Revoke a leaked key anytime on the Cloud API tab; revocation is immediate.
