---
title: Connect Windsurf
description: Let Windsurf Cascade query your Context OS project — cloud projects via serverUrl + Bearer cloud key in mcp_config.json; local content via context-os-mcp (stdio) to your local instance.
updated: 2026-10-15
translated_from: 2026-10-15
---

Windsurf supports both tracks — pick by **where your content lives**:

- **Cloud API**: the project is hosted and the platform agent runs queries — add one remote server to `mcp_config.json`.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio against your local instance. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: prepare a cloud key

Register and sign in at `app.contextlm.top`, create a project, and ingest files or URLs. In the project, open the share center's **Cloud API** tab and create a cloud key (default permissions `index` and `query`), then click **Copy agent pack**. The pack carries `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: edit the MCP config

Cascade panel → MCP icon → open the raw config (`~/.codeium/windsurf/mcp_config.json`) and add:

```json
{
  "mcpServers": {
    "context-os": {
      "serverUrl": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer ${env:CONTEXT_OS_API_KEY}" }
    }
  }
}
```

Two things to note:

- The field is **`serverUrl`**, not `url` — an entry copied from another client that uses `url` won't connect.
- `${env:VAR}` interpolation is supported: put `CONTEXT_OS_API_KEY` in the environment and the key never lands in the config file; a literal `Bearer <api_key>` also works.

Save, then enable the server back in Cascade's MCP panel.

## Track B: local content (Local MCP)

With a Context OS instance running on your machine, add a stdio entry in the same file:

```json
{
  "mcpServers": {
    "context-os-local": {
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<local key>"
      }
    }
  }
}
```

The local key is issued by your local instance; credential options for Jev judging and `llm.forward` are documented in [Local MCP](/integrations/mcp).

## Carry workspace_id on every call

Under either track, every `tools/call` must carry `workspace_id` in `arguments` (from the Agent Pack for cloud; your local instance's project ID for local). Put it in Cascade's rules / memories or conversation context so the agent carries it automatically.

## Verify

Have Cascade call `workspace.list_sources` to list your sources; then ask a question answerable only from your documents and check that citations point at them. For `api_key_forbidden` or `workspace_scope_mismatch`, see the error table in the [Agent API reference](/help/api-access/agents).

## Boundaries

- A cloud key carries `index` / `query` permission on a single project; sharing and key-management tools are user-session only.
- The free tier covers this entire page; plan tiers affect share slots, not connectivity.
