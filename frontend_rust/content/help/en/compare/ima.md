---
title: Context OS vs Tencent ima
description: Fixed-dimension comparison — core object, ingest & Q&A, external sharing, external agents, billing model. ima is Tencent's personal knowledge-base product (with an official OpenAPI); Context OS emphasizes project boundaries, guest login-free Q&A, and a dual-track agent surface.
updated: 2026-10-14
translated_from: 2026-10-14
---

The table only lists verifiable items; competitor capabilities are stated as per ima's current official docs.

## One-line positioning

- **ima (Tencent)**: personal knowledge base + notes + AI Q&A, distributed inside the Tencent ecosystem (app / mini-program), with an official OpenAPI.
- **Context OS**: a per-project searchable knowledge base where external share Q&A and dual-track agent integration are first-class capabilities.

## Fixed-dimension comparison

| Dimension | ima | Context OS |
| --- | --- | --- |
| Core object | knowledge base + notes | project: sources, Q&A, shares, keys all hang off the project |
| Ingest & Q&A | files / web pages / WeChat articles ingested; in-base Q&A | uploaded files or URLs; answers carry cited evidence |
| External sharing | bases can be shared/subscribed; consumption happens inside the ima app or mini-program | project-level share links: guests open a browser link and ask without login; owner pays |
| External agents | official OpenAPI (Client ID/Key issued at `ima.qq.com/agent-interface`); community MCP wrappers exist | dual track: Cloud API (project key + `/api/v1/mcp`) and local MCP, as official first-class surfaces |
| Billing model | subscription / capacity tiers (Tencent ecosystem) | plan (share slots) and wallet (platform model usage) are separate |
| Data residence | Tencent cloud | cloud project, or a local instance via local MCP (content never leaves the machine) |

## Where Context OS fits

- Guests can ask a public knowledge base **without installing an app or signing in** — ima's shared consumption happens inside its ecosystem clients.
- One base serves both humans and agents, with agents on an official protocol surface (MCP/JSON-RPC) and project keys as least-privilege credentials.
- When content must stay local, the local MCP track covers it; ima has no local form.

## Where ima fits better

- Personal collection + Q&A with distribution/subscription inside the Tencent/WeChat ecosystem.
- You already have an ima OpenAPI integration and only need base reads and note management.

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- Wire it up yourself: [Agent quickstart](/help/api-access/agent-quickstart)

## Related

- [Category-level comparison](/help/compare) · [Compare index](/compare) · [Pricing](/pricing)
