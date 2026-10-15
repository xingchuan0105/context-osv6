---
title: Connect ZCode
description: Let the agent in ZCode (Zhipu's Z.ai-family IDE) query your Context OS project: cloud projects connect via a remote MCP server + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

ZCode manages MCP servers centrally in settings (form or JSON both supported) with custom-header support. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a remote server + cloud-key header.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in ZCode

1. Settings → "MCP Servers" → "Add MCP Server".
2. Choose type HTTP, set URL to `https://app.contextlm.top/api/v1/mcp`, and add `Authorization: Bearer <api_key>` (from the agent pack) to `headers`. In JSON form:

```json
{
  "mcpServers": {
    "context-os": {
      "type": "http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

3. Save and enable; check connection status in the list. ZCode groups config by scope — pick project scope when it is only for the current project so other workspaces stay clean.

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

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the project's rules file or conversation context so it is carried automatically.

## Verify

Ask the ZCode agent to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- ZCode's MCP panel and scope rules change across versions — follow your current version.
