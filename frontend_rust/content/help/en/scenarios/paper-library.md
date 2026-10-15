---
title: "Scenario: paper / literature library Q&A"
description: Collect a batch of papers or literature into a project so you and your visitors can ask directly; answers carry cited evidence, and external agents can query the same base.
updated: 2026-10-14
translated_from: 2026-10-14
---

## The scenario

A pile of PDF papers, industry reports, or literature scattered everywhere, and you need: fast answers for yourself, read-only questions for colleagues/readers without registration, and external agents querying the same corpus.

## The approach (mapped to real capabilities)

1. Create a project and upload the PDFs one by one (or attach online versions via `workspace.add_url_source`).
2. Wait for ingestion to complete (`document_status` → `completed`; this product compiles at ingest — facet compilation is done by the time a source is ready).
3. Ask yourself: `rag_query` inside the project; answers carry an evidence ledger traceable to specific document chunks.
4. Share outward: open a project-level share link and visitors can ask without logging in; the owner pays, and the plan tier controls share slots.
5. For agents: project key + Agent Pack — the same `workspace.*` tools over `/api/v1/mcp`; see [Agent quickstart](/help/api-access/agent-quickstart).

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## Fit or not

- **Fits**: literature Q&A must land on specific sources; outward read-only Q&A without issuing accounts; agents and humans share one corpus.
- **Doesn't fit**: fine-grained full-text annotation or collaborative writing flows — that is document tooling's home ground.

## Related

- [Projects and uploads](/help/projects/upload) · [Sharing billing model](/help/sharing/owner-pays) · [Cloud API](/help/api-access)
