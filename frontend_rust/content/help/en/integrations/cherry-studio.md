---
title: Connect Cherry Studio
description: Let assistants in Cherry Studio query your Context OS project: cloud projects connect via a streamable HTTP remote server + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

Cherry Studio supports MCP natively with three server types: STDIO / SSE / streamableHTTP. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a streamableHTTP remote server + cloud-key header.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over STDIO. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote server)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in Cherry Studio

1. Settings → "MCP Servers" → "Add Server".
2. Choose type **streamableHTTP**, set the server URL to `https://app.contextlm.top/api/v1/mcp`, and add header `Authorization: Bearer <api_key>`.
   You can also write the JSON directly via "Edit MCP Configuration":

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamableHttp",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

3. Back in a conversation, enable `context-os` below the input area and pick a model that supports MCP tool calls — the server has no effect if the model cannot call tools.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a STDIO server:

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

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the assistant's prompt or conversation context so it is carried automatically.

## Verify

Ask the assistant to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- Cherry Studio's MCP config field names change across versions — follow your current version.
