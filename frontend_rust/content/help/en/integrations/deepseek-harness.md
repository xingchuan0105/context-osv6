---
title: Connect DeepSeek Harness
description: Let the agent in DeepSeek Harness (dsh) query your Context OS project: cloud projects connect through a cordis.yml plugin entry over streamable-http + cloud key; local content uses context-os-mcp (stdio).
updated: 2026-10-14
translated_from: 2026-10-14
---

DeepSeek Harness (`dsh`, developer preview) builds on the Cordis plugin system; external MCP servers attach through the `@deepseek-ai/dsh-mcp-client` plugin, supporting stdio and streamable-http (with `headers`). Choose by **where the content lives**:

- **Cloud API**: the project is hosted in the cloud — add a streamable-http plugin instance in cordis.yml + cloud key.
- **Local MCP**: content stays on your machine — launch `context-os-mcp` over stdio. See [Local MCP](/integrations/mcp).

## Track A: cloud project (remote MCP)

### Step 1: mint a cloud key

Log in to `app.contextlm.top`, create a project, and finish ingestion by uploading files or pasting URLs. Inside the project, open the share center's "Cloud API" tab, create a cloud key, and click "Copy agent pack". The pack carries four values: `workspace_id`, `api_base`, `mcp_http`, and `api_key`.

### Step 2: add the MCP client plugin in cordis.yml

One plugin instance maps to one MCP server — add to `cordis.yml` (or a preset patch):

```yaml
- id: mcp-context-os
  name: '@deepseek-ai/dsh-mcp-client'
  config:
    serverName: context-os
    transport: streamable-http
    url: https://app.contextlm.top/api/v1/mcp
    headers:
      Authorization: 'Bearer <api_key>'
```

Once attached, tools join the tool table under the `mcp__context-os__<tool>` namespace; rename rules for collisions plus reconnect and timeout fields are covered in DeepSeek Harness's MCP integration docs.

## Track B: local content (local MCP)

With a Context OS instance running locally, start `context-os-mcp` over stdio transport:

```yaml
- id: mcp-context-os
  name: '@deepseek-ai/dsh-mcp-client'
  config:
    serverName: context-os
    transport: stdio
    command: context-os-mcp
    env:
      CONTEXT_OS_API_BASE: 'http://127.0.0.1:18080'
      CONTEXT_OS_API_KEY: '<local key>'
```

Local keys are issued by the local instance; details in [Local MCP](/integrations/mcp).

## Make the agent carry workspace_id on every call

`arguments` of every `tools/call` must include `workspace_id` (from the agent pack for cloud). Write it into the preset's instructions or conversation context so it is carried automatically.

## Verify

Ask the agent to call `workspace.list_sources` to enumerate sources; then ask a question answerable only from in-corpus documents. On `api_key_forbidden` or `workspace_scope_mismatch`, consult the [Agent API reference](/help/api-access/agents).

## Boundaries

- Cloud keys hold only `index` / `query` on a single project; user-session operations like share management are unavailable to keys.
- DeepSeek Harness is in developer preview — plugin names and config fields follow the current `deepseek-ai/deepseek-harness` repository.
