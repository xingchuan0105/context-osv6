---
title: "Scenario: a searchable knowledge base for agents"
description: Collect project docs or codebase references into a project and let external agents query it directly via the Cloud API or local MCP; the project key is the least-privilege boundary.
updated: 2026-10-14
translated_from: 2026-10-14
---

## The scenario

Agents inside Cursor / Claude / vendor harnesses need to read one of your knowledge bases — project docs, internal specs, API references — without stuffing the whole corpus into context and without scattering content across third parties.

## The approach (mapped to real capabilities)

1. Create a project and ingest sources (upload or URL).
2. In the share center's "Cloud API" tab, mint a **cloud key** (`index`/`query` permission) and copy the **Agent Pack**.
3. Agent-side integration: clients with remote-MCP support connect straight to `/api/v1/mcp` (Streamable HTTP + Bearer); those without bridge via `npx mcp-remote`. Per-client walkthroughs live in the [integrations index](/integrations).
4. The agent calls `workspace.rag_query` to retrieve; answers carry citations. Upload orchestration goes `create_upload` → `complete_upload` → `document_status`.
5. When content must stay on your machine, switch to the **local MCP** track: `context-os-mcp` (stdio) against the local instance with a locally issued key; sharing and guest Q&A remain cloud capabilities that require ingesting into a cloud project first.

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- Engineering corpus (285 sources): [query the deep library live](https://app.contextlm.top/shared/kb/db5ce973-a03c-4049-84f1-94900051156a) — the scale agents most need to verify against
- Discovery endpoint: `GET /api/v1/mcp/manifest` (anonymous-readable tool catalog with credential scopes)

## Fit or not

- **Fits**: agents needing stable read/write on a cleanly bounded knowledge base; one corpus with two entrances (visitors and agents).
- **Doesn't fit**: agents manipulating document-editor objects (pages / database rows) — that is Notion-class tooling's surface.

## Related

- [Agent quickstart](/help/api-access/agent-quickstart) · [Agent API reference](/help/api-access/agents) · [Local MCP](/integrations/mcp) · [Compare index](/compare)
