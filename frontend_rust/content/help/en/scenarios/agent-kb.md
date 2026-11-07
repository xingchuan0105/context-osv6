---
title: "Scenario: Agent and MCP Knowledge Base"
description: Organize documentation into projects for agents like Cursor and Claude. Connect via Cloud API or Local MCP with least-privilege keys.
updated: 2026-11-07
translated_from: 2026-11-07
---

## The scenario

Agents in Cursor, Claude Code, or custom frameworks need access to private documentation.
Teams want to query project specifications and internal guidelines without prompt context overflow.
Teams need strict data boundaries and standard access protocols.

## The approach

1. Create a project and upload specification files or paste web links.
2. Wait for the status indicator to show "Ready".
3. Open the Cloud API tab in the share center, create a project key with read permissions, and copy the Agent Pack.
4. Client setup: Clients with remote MCP support connect to `/api/v1/mcp` with Bearer authentication; other clients use the bridge tool (see [Integrations](/integrations)).
5. The agent calls `workspace.rag_query` to retrieve content with citations.
6. Local privacy track: Run `context-os-mcp` on your device; project content stays on your machine and communicates over standard MCP.

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- Engineering corpus (285 sources): [query the large corpus](https://app.contextlm.top/shared/kb/db5ce973-a03c-4049-84f1-94900051156a)
- Discovery endpoint: `GET /api/v1/mcp/manifest` (anonymous tool catalog and credential scope)

## Fit or not

- **Fits**: Agents that read structured knowledge bases with citations; teams that provide twin access for humans and agents.
- **Does not fit**: Agents that manipulate rich-text block editors or database rows.

## Related

- [Agent quickstart](/help/api-access/agent-quickstart) · [Agent API reference](/help/api-access/agents) · [Local MCP](/integrations/mcp) · [Compare index](/compare)
