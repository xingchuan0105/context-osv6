---
title: API access
description: Create a project API key in the share center, copy the Agent Pack into Cursor / Claude; keys are scoped to one project with index/query permissions and can be revoked anytime.
updated: 2026-10-13
translated_from: 2026-10-13
---

Each project can create and revoke its own API keys. A key lets an external agent (Cursor, Claude, …) or a script read and write that one project over MCP / REST.

## Create a key

1. Open the project's share center and switch to the **API access** tab.
2. Click **Create API key**: set a name, pick permissions (`index` for ingest, `query` for retrieval), optionally a rate limit (requests/minute) and an expiry.
3. The plaintext key is shown **once** — click **Copy agent pack** or **Copy key** immediately; it is never shown again.

## What the Agent Pack contains

**Copy agent pack** produces a JSON block with every field an external agent needs:

| Field | Meaning |
| --- | --- |
| `workspace_id` | Target project ID, sent on every call |
| `api_base` | HTTPS origin of the API |
| `mcp_http` | `{api_base}/api/v1/mcp`, the unified MCP endpoint |
| `api_key` | The project key, sent as `Authorization: Bearer` |
| `docs_human` / `docs_agent` | Human and agent documentation entry points |

Paste the whole block into Cursor / Claude, or fill `mcp_http` + `api_key` into the client's MCP settings. Per-client steps: [Integrations](/integrations).

## Key boundaries

- Scoped to the project it was created in — cross-project calls return `workspace_scope_mismatch`.
- Only `index` / `query` permissions; share management, members and key management itself are user-session operations and return `api_key_forbidden`.
- Leaked keys can be revoked on the same tab; revocation takes effect immediately.

## Advanced: short-lived user tokens

The agent-token control on the same tab mints a short-lived user-scoped token (default 2 hours, adjustable 5–1440 minutes) for automation that genuinely needs user-level calls. For everyday agent access a project key is enough. Protocol and error codes: [Agent API reference](/help/api-access/agents).
