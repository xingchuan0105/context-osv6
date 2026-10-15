---
title: Connect WorkBuddy
description: Let Tencent WorkBuddy's agent query your Context OS project: cloud projects connect through an mcp-remote bridge to the remote endpoint + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

WorkBuddy (Tencent Cloud's CodeBuddy-family office agent) has built-in MCP configuration with user-level and project-level config files. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a stdio bridge entry pointing at the remote MCP endpoint.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (bridged via mcp-remote)

WorkBuddy's MCP config takes `command`-style entries; bridging the remote endpoint over stdio uses `mcp-remote` (requires Node/npx locally):

1. Mint a cloud key in Context OS first: project → share center "Cloud API" tab → create cloud key → "Copy agent pack".
2. WorkBuddy sidebar "Plugins" → top-right "MCP Servers" → "Configure MCP", paste:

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

3. After saving, a green status dot means connected; red means check the key and the npx environment.

Config levels: for cross-project use write user-level `~/.workbuddy/mcp.json`; for one project only write `<project dir>/.workbuddy/mcp.json`.

## Track B: local content (local MCP)

With a Context OS instance running locally, connect directly over stdio — no bridge needed:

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

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the agent's skill/rule config or conversation context so it is carried automatically.

## Verify

Ask WorkBuddy to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- WorkBuddy's MCP panel and config structure change across versions — follow your current version.
