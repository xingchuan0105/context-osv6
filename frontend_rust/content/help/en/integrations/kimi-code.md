---
title: Connect Kimi Code
description: Let Kimi Code CLI query your Context OS project: cloud projects connect via the HTTP remote MCP endpoint + cloud key; local content uses context-os-mcp (stdio) against a local instance.
updated: 2026-10-14
translated_from: 2026-10-14
---

Kimi Code (Moonshot's terminal agent) is a full MCP client supporting stdio / HTTP / SSE, and HTTP servers accept custom headers. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — a single `kimi mcp add` command adds the remote server.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote server in Kimi Code

One command (writes to `~/.kimi/mcp.json` by default):

```sh
kimi mcp add --transport http context-os https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

You can also add interactively via `/mcp-config` in the TUI; check connection state with `/mcp` afterwards.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio server:

```sh
kimi mcp add --transport stdio context-os -- context-os-mcp
```

The env vars `CONTEXT_OS_API_BASE` (local instance address, default `http://127.0.0.1:18080`) and `CONTEXT_OS_API_KEY` (local key) are inherited from the client environment, or written into the `env` field of `~/.kimi/mcp.json`.

## Make the agent carry workspace_id on every call

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud; the local project ID for local). Write it into the project's `AGENTS.md` or conversation context so it is carried automatically.

## Verify

Ask Kimi to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents and check citations point at your documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- Kimi Code's commands and config structure change across versions — follow `kimi mcp --help` output for your build.
