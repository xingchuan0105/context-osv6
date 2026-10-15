---
title: Local MCP
description: The integration track where content stays on your machine and ingestion + retrieval run locally. Your agent connects through context-os-mcp (stdio) to a local Context OS instance; only Jev evaluation and llm.forward may leave the machine, and you can bring your own credentials.
updated: 2026-10-14
translated_from: 2026-10-14
---

**Local MCP**: content stays on your machine; ingestion and retrieval are performed by the Context OS instance running locally. Your agent connects via `context-os-mcp` (stdio → local HTTP gateway) — the right track when data cannot leave the machine or you want full self-custody.

If you want the platform to host content and let the server-side agent answer queries, use the [Cloud API](/help/api-access) instead of local MCP.

## Topology

```text
Your agent (Cursor / Claude / other MCP clients)
   │  stdio
   ▼
context-os-mcp  ──→  POST http://127.0.0.1:18080/api/v1/mcp
                        │
                        ▼
              Local Context OS: API + worker + PG/Redis
```

Only two kinds of calls can leave the machine (see "Jev and credentials"); every other `workspace.*` tool closes the loop locally.

## Prerequisites

1. A Context OS instance deployed and running locally (API listens on `127.0.0.1:18080` by default).
2. The `context-os-mcp` client (built from `avrag-rs/bins/client` in the repo, or shipped with the local runtime). The `--check` subcommand probes whether the local API and credentials are ready.
3. A project created on the local instance, with a **local key** issued for it.

## Connection config

Add a stdio entry to your MCP client's server config (Cursor's `mcp.json` shown here):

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

- `CONTEXT_OS_API_BASE`: local API address; defaults to `http://127.0.0.1:18080`.
- `CONTEXT_OS_API_KEY`: local key issued by your instance; least privilege `index` / `query`, scoped to a single project.
- `CONTEXT_OS_USER_TOKEN`: optional. User-session tools (create projects, manage shares) require it; local keys cannot call them.

The same `workspace.*` tool catalog and message shapes are shared with the Cloud API — every `tools/call` must carry `workspace_id` in `arguments`. Protocol details live in the [Agent API reference](/help/api-access/agents).

## Jev and credentials: three tracks

`jev.evaluate` / `jev.route` / `jev.judge` and `llm.forward` are handled inside `context-os-mcp` locally, never through the gateway. They need external model credentials, resolved in this order:

| Credential | Route | Billing |
| --- | --- | --- |
| TypeSafe official key (`TYPESAFE_API_KEY` / `JEV_API_KEY`) | Direct to `api.typesafe.ai` | Not touched by the platform, not charged to your wallet |
| ContextLM key (`CONTEXT_OS_API_KEY`) | Relayed via `{api_base}/api/v1/jev` | Charged to the key owner's cloud wallet when pointed at cloud |
| Your own LLM key (`CONTEXT_OS_LLM_*` / `OPENAI_*`) | `llm.forward` calls your provider directly | Not touched by the platform |

With none configured, `jev.*` / `llm.forward` are unavailable; `workspace.*` local tools are unaffected.

## Sharing local content

Sharing is a cloud capability: to expose local content you must first ingest it into a **cloud project** (call `workspace.create_upload` etc. on the cloud `api_base` with a cloud key), then create the share link there. Links issued by a local instance are only reachable by people who can reach your machine.

## Boundaries

- Local keys are issued and managed by your own instance; they are not interchangeable with cloud keys.
- Cloud-account capabilities like sharing and plan quotas require a cloud session (`CONTEXT_OS_USER_TOKEN` pointed at the cloud).
- The `context-os` CLI (`status` / `ingest` / `ask` / `share`) is a thin wrapper over the same backend and works as a scriptable alternative.

The single source of truth for the wire protocol is the [Agent API reference](/help/api-access/agents); where this page diverges, the reference wins.
