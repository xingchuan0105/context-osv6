---
title: Connect Claude Code
description: Let Claude Code query your Context OS project — cloud projects via remote MCP (HTTP transport + Bearer cloud key); local content via context-os-mcp (stdio) to your local instance.
updated: 2026-10-15
translated_from: 2026-10-15
---

Claude Code supports both tracks — pick by **where your content lives**:

- **Cloud API**: the project is hosted and the platform agent runs queries — one `claude mcp add` command attaches the remote endpoint.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio against your local instance. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: prepare a cloud key

Register and sign in at `app.contextlm.top`, create a project, and ingest files or URLs. In the project, open the share center's **Cloud API** tab and create a cloud key (default permissions `index` and `query`), then click **Copy agent pack**. The pack carries `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: attach it with one command

```bash
claude mcp add --transport http context-os https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

The default is local scope (current project only); add `--scope user` to make it available in every project.

Or write it into the project-root `.mcp.json` (handy for sharing with the team via the repo):

```json
{
  "mcpServers": {
    "context-os": {
      "type": "http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer <api_key>" }
    }
  }
}
```

`type` is required — an entry without it is read as stdio, gets skipped, and reports an error.

## Track B: local content (Local MCP)

With a Context OS instance running on your machine, connect over stdio:

```bash
claude mcp add context-os --env CONTEXT_OS_API_BASE=http://127.0.0.1:18080 \
  --env CONTEXT_OS_API_KEY=<local key> -- context-os-mcp
```

The local key is issued by your local instance; credential options for Jev judging and `llm.forward` are documented in [Local MCP](/integrations/mcp).

## Carry workspace_id on every call

Under either track, every `tools/call` must carry `workspace_id` in `arguments` (from the Agent Pack for cloud; your local instance's project ID for local). Put it in the project `CLAUDE.md` or conversation context so the agent carries it automatically.

## Verify

`claude mcp list` should show `context-os` as `✔ Connected` (`! Needs authentication` means the header didn't take). Then have the session call `workspace.list_sources`, and ask a question answerable only from your sources — check that citations point at your documents. For `api_key_forbidden` or `workspace_scope_mismatch`, see the error table in the [Agent API reference](/help/api-access/agents).

## Boundaries

- A cloud key carries `index` / `query` permission on a single project; sharing and key-management tools are user-session only.
- The free tier covers this entire page; plan tiers affect share slots, not connectivity.
