---
title: Connect ChatWise
description: Let assistants in ChatWise query your Context OS project: cloud projects connect via a remote MCP server + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

ChatWise can connect to both remote and local MCP servers. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a remote MCP server + cloud-key header.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote server)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in ChatWise

Add a new MCP server in ChatWise settings (remote / streamable HTTP type):

- **URL**: `https://app.contextlm.top/api/v1/mcp`
- **Header**: `Authorization: Bearer <api_key>` (from the agent pack)

If your version cannot set custom headers, bridge over stdio instead:

```json
{
  "mcpServers": {
    "context-os": {
      "command": "npx",
      "args": [
        "-y", "mcp-remote",
        "https://app.contextlm.top/api/v1/mcp",
        "--header", "Authorization:Bearer ${CONTEXT_OS_API_KEY}"
      ],
      "env": {
        "CONTEXT_OS_API_KEY": "<cloud key>"
      }
    }
  }
}
```

ChatWise's UI is English; entry names follow your current version.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio server:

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

Local keys are issued by the local instance; details in [Local MCP](/integrations/mcp).

## Make the agent carry workspace_id on every call

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the assistant's system prompt or conversation context so it is carried automatically.

## Verify

Ask the assistant to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- ChatWise's MCP config location shifts across versions — follow your current version.
