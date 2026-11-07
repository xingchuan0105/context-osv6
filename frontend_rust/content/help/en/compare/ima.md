---
title: Context OS vs Tencent ima Comparison
description: Compare Context OS with Tencent ima. Review where data lives, official MCP and API interfaces, browser guest access, and data privacy.
updated: 2026-11-07
translated_from: 2026-11-07
---

This table lists verifiable items.
Competitor descriptions reflect official product documentation.

## One-line positioning

- **ima (Tencent)**: A personal knowledge base with notes and AI Q&A inside the Tencent ecosystem.
- **Context OS**: A project knowledge base with citations, browser guest access, source text readable over the API, and dual-track agent interfaces.

## Fixed-dimension comparison

| Dimension | ima | Context OS |
| --- | --- | --- |
| Core object | Knowledge base and notes | Project (sources, chat, share links, keys) |
| Ingest and Q&A | Files, web pages, and WeChat articles; Q&A inside base | Files and web links; answers carry citations to source text |
| External sharing | Sharing and subscriptions require the ima app or WeChat | Public links allow guest questions in any browser without an account; owner pays |
| Agent integration | Proprietary OpenAPI; community wrappers for MCP | Cloud API with standard MCP endpoint and Local MCP track |
| Where data lives | Stored inside Tencent cloud | Sources stay in your project and the API reads the original text; Local MCP keeps content on your machine |
| Billing model | Subscription tiers inside Tencent ecosystem | Plan tier controls share slots; wallet balances cover model usage |

## Where Context OS fits

- Public knowledge bases where visitors ask questions in a browser without an account or an app installation.
- Integration with external agents via official protocol standards (MCP and JSON-RPC).
- Data ownership and local retention: sources stay in your project and Local MCP keeps content on your machine.
- On-device content privacy using the Local MCP track.

## Where ima fits

- Research and notes inside the WeChat and Tencent ecosystem.
- Existing integrations with the proprietary ima OpenAPI for basic note retrieval.

## Try it live

- Public demo project: [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- Connect external agents: [Agent quickstart](/help/api-access/agent-quickstart)

## Related

- [Category comparison](/help/compare) · [Compare index](/compare) · [Pricing](/pricing)
