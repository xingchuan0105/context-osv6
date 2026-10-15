---
title: Context OS vs Obsidian + AI plugins
description: Fixed-dimension comparison — core object, ingest & Q&A, external sharing, external agents, billing model. Obsidian is a local Markdown vault plus community AI plugins; Context OS is a project knowledge base with direct guest Q&A sharing and an official dual-track agent surface.
updated: 2026-10-14
translated_from: 2026-10-14
---

The table only lists verifiable items; plugin capabilities are stated as per each community plugin's current docs.

## One-line positioning

- **Obsidian + AI plugins**: a local Markdown vault whose AI capability comes from community plugins (e.g., Copilot for Obsidian, Smart Connections).
- **Context OS**: a per-project searchable knowledge base — shareable in the cloud, runnable locally — with agent integration as an official capability.

## Fixed-dimension comparison

| Dimension | Obsidian + AI plugins | Context OS |
| --- | --- | --- |
| Core object | local Markdown files and bidirectional links | project: sources, Q&A, shares, keys all hang off the project |
| Ingest & Q&A | in-plugin vault QA (embedding retrieval) or file search | uploaded files or URLs become sources; answers carry cited evidence (Jev compiled retrieval — see [retrieval paradigms](/compare/retrieval-paradigms)) |
| External sharing | official Publish (paid static publishing) or manual export; no built-in guest Q&A surface | project-level share links: guests ask without login, the owner pays |
| External agents | community-plugin-level MCP (e.g., vault MCP servers); no first-class official surface | dual track: Cloud API (project key + `/api/v1/mcp`) and local MCP (`context-os-mcp` stdio), official |
| Billing model | plugins bill through your own LLM keys; Publish subscription separate | plan (share slots) and wallet (platform model usage) are separate |
| Data residence | local files (full user custody) | cloud project, or a local instance via local MCP (content never leaves the machine) |

## Where Context OS fits

- Turn a knowledge base into a public surface **anyone can open and ask** — Obsidian Publish ships static content with no guest Q&A.
- Agent integration on an **officially maintained protocol surface**, not community-plugin patchwork.
- Both tracks at once: local content that never leaves (local MCP) and cloud-shareable projects (Cloud API).

## Where Obsidian fits better

- Everything must be local Markdown with byte-level custody.
- Note-writing and link graphs are the main scenario; the plugin ecosystem invites free assembly.
- No external Q&A surface or hosted retrieval needed.

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- Wire it up yourself: [Agent quickstart](/help/api-access/agent-quickstart)

## Related

- [Category-level comparison](/help/compare) · [Compare index](/compare) · [Pricing](/pricing)
