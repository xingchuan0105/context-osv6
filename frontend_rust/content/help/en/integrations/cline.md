---
title: Connect Cline
description: Let Cline (VS Code extension / CLI) query your Context OS project — cloud projects via a streamableHttp remote server + Bearer cloud key; local content via context-os-mcp (stdio) to your local instance.
updated: 2026-10-15
translated_from: 2026-10-15
---

Cline supports both tracks — pick by **where your content lives**:

- **Cloud API**: the project is hosted and the platform agent runs queries — one remote server entry.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio against your local instance. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: prepare a cloud key

Register and sign in at `app.contextlm.top`, create a project, and ingest files or URLs. In the project, open the share center's **Cloud API** tab and create a cloud key (default permissions `index` and `query`), then click **Copy agent pack**. The pack carries `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server

Via the UI: Cline panel → MCP Servers icon → **Remote Servers** tab → enter a name and `https://app.contextlm.top/api/v1/mcp`, choose **Streamable HTTP** → Add Server, then add the Authorization header.

Or edit `cline_mcp_settings.json` directly (open via "Configure MCP Servers" in the panel; the CLI stores it under `~/.cline/data/settings/`):

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamableHttp",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer <api_key>" },
      "disabled": false,
      "autoApprove": []
    }
  }
}
```

Watch out: `"type"` must be **camelCase `streamableHttp`** — omitting it or writing `streamable-http` silently falls back to SSE transport and fails with a 405.

## Track B: local content (Local MCP)

With a Context OS instance running on your machine, add a stdio entry in the same file (an entry with `command` is treated as stdio):

```json
{
  "mcpServers": {
    "context-os-local": {
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<local key>"
      }
    }
  }
}
```

The local key is issued by your local instance; credential options for Jev judging and `llm.forward` are documented in [Local MCP](/integrations/mcp).

## Carry workspace_id on every call

Under either track, every `tools/call` must carry `workspace_id` in `arguments` (from the Agent Pack for cloud; your local instance's project ID for local). Put it in `.clinerules` or conversation context so the agent carries it automatically.

## Verify

Have Cline call `workspace.list_sources` to list your sources; then ask a question answerable only from your documents and check that citations point at them. For `api_key_forbidden` or `workspace_scope_mismatch`, see the error table in the [Agent API reference](/help/api-access/agents).

## Boundaries

- A cloud key carries `index` / `query` permission on a single project; sharing and key-management tools are user-session only.
- The free tier covers this entire page; plan tiers affect share slots, not connectivity.
