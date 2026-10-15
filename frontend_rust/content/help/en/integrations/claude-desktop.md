---
title: Connect Claude Desktop
description: Let Claude query your Context OS project: cloud projects connect via a custom connector + cloud key; local content uses context-os-mcp (stdio) against a local instance.
updated: 2026-10-14
translated_from: 2026-10-14
---

Choose the integration track by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud and the platform agent runs queries — add a remote MCP connector with URL + cloud key.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio in the desktop config. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote connector)

### Step 1: mint a cloud key

Sign up and log in to `app.contextlm.top`, create a project, and ingest sources. Inside the project, open the share center's "Cloud API" tab, create a cloud key (granted `index` and `query` by default), and click "Copy agent pack" to get `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the remote MCP connector

Claude Desktop / Web custom connectors accept remote MCP servers:

- **URL**: `https://app.contextlm.top/api/v1/mcp`
- **Header**: `Authorization: Bearer <api_key>` (from the agent pack)

The connector entry's name and placement vary slightly by client version — follow your current version's settings.

## Track B: local content (local MCP)

With a Context OS instance running locally, add a stdio entry in Claude Desktop's MCP config (`claude_desktop_config.json`):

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

Local keys are issued by your own instance; credential options for Jev evaluation and `llm.forward` are covered in [Local MCP](/integrations/mcp).

## Make the agent carry workspace_id on every call

`arguments` of every tool call must include `workspace_id` (from the agent pack for cloud; the project ID on the local instance for local). Paste it into the conversation or write it into `CLAUDE.md` / project memory so Claude carries it automatically when calling `workspace.rag_query` and friends.

## Verify

First ask "what sources does this project contain?" (should trigger `workspace.list_sources`); then ask a question answerable only from in-corpus documents and verify the answer cites your documents. Error codes are explained in the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session tools such as sharing and key management are unavailable to keys.
- The free tier covers this whole flow; plan tiers affect how many shares you can open, not connectivity itself.
