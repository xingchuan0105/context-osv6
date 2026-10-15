---
title: Connect MiniMax Code
description: Let the agent in MiniMax Code (mcode) query your Context OS project: cloud projects connect via a streamable-http remote MCP server + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

MiniMax Code (`mcode`) ships MCP Servers management inside its plugin settings, supporting stdio / http / streamable-http, and remote servers accept custom headers. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a streamable-http remote server + cloud key.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in MiniMax Code

Open the plugin management entry, switch to MCP Servers, and add a server (form or JSON both work):

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamable-http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

Config lands in `~/.minimax/mcp.json`; you can also edit that file directly.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio server:

```json
{
  "mcpServers": {
    "context-os": {
      "type": "stdio",
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<local key>"
      }
    }
  }
}
```

Local keys are issued by the local instance; details in [Local MCP](/integrations/mcp).

## Make the agent carry workspace_id on every call

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into project rules or conversation context so it is carried automatically.

## Verify

Ask the agent to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- MiniMax Code's MCP panel and field names change across versions — follow `mcode --help` and your current build.
