---
title: Connect Trae
description: Let agents in Trae query your Context OS project: cloud projects connect via the remote MCP endpoint + cloud key; local content uses context-os-mcp (stdio) against a local instance.
updated: 2026-10-14
translated_from: 2026-10-14
---

Trae (ByteDance's IDE) ships a built-in MCP client supporting both stdio and HTTP (SSE / Streamable HTTP) servers. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a remote server in Trae's MCP settings with a cloud key.
- **Local MCP**: content stays on your machine — start `context-os-mcp` over stdio to reach the local instance. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key (granted `index` and `query` by default), and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the MCP server in Trae

1. IDE or agent window → **Settings > MCP** → "Add > Manual".
2. Choose HTTP type, set URL to `https://app.contextlm.top/api/v1/mcp`, and add header `Authorization: Bearer <api_key>` (from the agent pack).
   If your version's config has no custom-header field, bridge over stdio instead:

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

3. Project-level reuse: create `.trae/mcp.json` at the project root with the same config so the team can share it.
4. Tick `context-os` under the Tools-MCP section of the agent you want to use — unticked tools are never invoked.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio entry to the MCP config:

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

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud; the local project ID for local). Write it into the agent's prompt or conversation context so the agent carries it automatically.

## Verify

Ask the agent to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents and check the citations point at your documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- Trae's MCP entry location shifts across versions — follow your current build's settings.
