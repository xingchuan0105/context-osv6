---
title: Connect Lingma (Qoder)
description: Let the agent in Lingma / Qoder query your Context OS project: cloud projects connect through an mcp-remote bridge to the remote endpoint + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

Lingma supports STDIO and SSE MCP servers — installable in one click from the ModelScope MCP marketplace or configured manually. Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a STDIO bridge entry pointing at the remote MCP endpoint.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over STDIO. See [Local MCP](/integrations/mcp).

## Track A: cloud project (bridged via mcp-remote)

Lingma's SSE type accepts only a server URL — no custom headers — while the Cloud API requires `Authorization: Bearer`. Bridge over STDIO with `mcp-remote` (requires Node/npx locally):

1. Mint a cloud key in Context OS first: project → share center "Cloud API" tab → create cloud key → "Copy agent pack".
2. IDE top-right avatar → Personal Settings → "MCP Services" → "Add Service" → Manual, paste:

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

3. The service icon showing connected means it works; on startup failure first check `npx` is on PATH.
4. Switch the conversation to **agent mode** before asking — MCP tools are not invoked in plugin mode.

## Track B: local content (local MCP)

With a Context OS instance running locally, connect directly over STDIO:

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

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the agent's rules or conversation context so it is carried automatically.

## Verify

Ask the agent to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- Lingma's MCP panel and field names change across versions — follow your current version.
