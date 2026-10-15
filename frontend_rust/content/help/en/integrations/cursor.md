---
title: Connect Cursor
description: Let the agent in Cursor query your Context OS project: cloud projects connect via the remote MCP endpoint + cloud key; local content uses context-os-mcp (stdio) against a local instance.
updated: 2026-10-14
translated_from: 2026-10-14
---

Cursor supports two integration tracks — choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud and the platform agent runs queries — fill in the remote MCP URL + cloud key.
- **Local MCP**: content stays on your machine — start `context-os-mcp` over stdio to reach the local instance. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Sign up and log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key (granted `index` and `query` by default), and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote MCP server in Cursor

In Cursor's MCP settings (Settings → MCP & Tools → new server), add a remote server:

- **URL**: `https://app.contextlm.top/api/v1/mcp`
- **Header**: `Authorization: Bearer <api_key>` (from the agent pack)

Entry names differ slightly across versions — follow your current build's settings.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio entry to `mcp.json`:

```json
{
  "mcpServers": {
    "context-os": {
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<local key>"
      }
    }
  }
}
```

Local keys are issued by your own instance; credential options for Jev evaluation and `llm.forward` are covered in [Local MCP](/integrations/mcp).

## Make the agent carry workspace_id on every call

Under both tracks, `arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud; the project ID on the local instance for local). Paste it into Cursor or write it into project rules / conversation context so the agent carries it automatically.

## Verify

Ask Cursor to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents and check that citations point at your documents. If you hit `api_key_forbidden` or `workspace_scope_mismatch`, consult the error table in the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session tools such as sharing and key management are unavailable to keys.
- The free tier covers this whole flow; plan tiers affect how many shares you can open, not connectivity itself.
