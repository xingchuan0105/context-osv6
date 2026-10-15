---
title: Connect Qwen Code
description: Let Qwen Code query your Context OS project: cloud projects connect via the http remote MCP endpoint + cloud key; local content uses context-os-mcp (stdio) against a local instance.
updated: 2026-10-14
translated_from: 2026-10-14
---

Qwen Code (Alibaba's open-source coding CLI) supports three MCP transports — stdio / sse / http — configured under `mcpServers` in `settings.json`, and remote servers accept custom headers. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — a single `qwen mcp add` command adds the remote server.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in Qwen Code

One command (writes to the user-scoped `settings.json` by default):

```sh
qwen mcp add context-os --transport http https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

Equivalent `settings.json` form (under `mcpServers`):

```json
{
  "context-os": {
    "httpUrl": "https://app.contextlm.top/api/v1/mcp",
    "headers": {
      "Authorization": "Bearer <api_key>"
    }
  }
}
```

For project-level reuse, write the same block into `.qwen/settings.json` at the project root.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio server:

```sh
qwen mcp add context-os --transport stdio -- context-os-mcp
```

Pass env vars `CONTEXT_OS_API_BASE` (default `http://127.0.0.1:18080`) and `CONTEXT_OS_API_KEY` (local key) via `-e KEY=value` or the `env` field.

## Make the agent carry workspace_id on every call

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into `QWEN.md` at the project root or into conversation context so it is carried automatically.

## Verify

Ask Qwen Code to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- Qwen Code's commands and config fields change across versions — follow `qwen mcp --help` output for your build.
