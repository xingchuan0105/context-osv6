---
title: "Retrieval paradigms compared: vectors / knowledge graphs / PageIndex / Jev compiled"
description: Four retrieval paradigms side by side — substrate, decision mechanism, failure semantics, and cost structure. Context OS uses Jev compiled retrieval: at ingest time every chunk is compiled into a readable faceted coordinate; at query time a router navigates rather than similarity-recalling.
updated: 2026-10-14
translated_from: 2026-10-14
---

This page compares four retrieval paradigms — the mechanism, not specific products. Context OS embeds the fourth one in-product (Jev compiled retrieval; spec lives in the product retrieval design docs). This page explains how it differs from the first three and where each paradigm's boundary sits.

## One-line distinction

| Paradigm | Retrieval substrate | Decision at query time |
| --- | --- | --- |
| Vector retrieval | an embedding vector per chunk | nearest neighbors to the query vector |
| Knowledge-graph retrieval | entity–relation graph (often with community summaries) | graph traversal + model synthesis along relations |
| PageIndex-style | tree-shaped document index | model reasons its way down the tree |
| **Jev compiled** | a **faceted judgment distribution** per chunk (produced at compile time) | query routed to a facet coordinate → soft matching → evidence ledger |

## Dimension-by-dimension

| Dimension | Vector | Knowledge graph | PageIndex-style | Jev compiled |
| --- | --- | --- | --- | --- |
| Ingest cost | low: one embedding pass | high: entity/relation extraction + graph build | medium: tree build | medium-high: one judgment call per chunk, yields the full fixed-axis distribution |
| Decision explicitness | implicit: similarity scores are unreadable | semi-explicit: relations readable, synthesis opaque | explicit in the path: you can see why this section was opened | **explicit in judgments**: every chunk carries an auditable probability per facet label |
| Query cost | low: one ANN lookup | high: multi-hop traversal + large-context synthesis | high: per-level model reasoning | low: one routing judgment + lexical/facet soft match |
| Failure shape | **silent**: near-miss recall returns wrong-without-error | missing edges at build time → missing chains | wrong branch can fail silently | **explicit**: failed compile = not ready, never degrades to a "good enough" state |
| Update cost | re-embed the chunk | local graph edits, hard to keep consistent | local tree edits | recompile the chunk's facets |
| Explainable to end users | weak (distances carry no semantics) | medium (relation chains readable) | medium (paths readable) | strong (facet labels are human-readable judgments) |

## How Jev compiled retrieval works (this product)

1. **Compile time**: after chunking, each chunk gets a Jev judgment pass — across fixed facet axes (subject / domain / form / time etc.) it produces a probability for every label, stored as a facet distribution; a BM25 lexical index is built in parallel. If any compile step fails, the document never enters "ready" — there is no degraded "lexical-only" fallback.
2. **Run time**: the query goes through one routing judgment to land on a facet coordinate; candidates are scored by soft matching (per-axis judgment probabilities weighted, no hard intersections); optional re-ranking follows; the answer carries an evidence ledger traceable to specific document chunks.
3. **Boundaries, stated plainly**: compile time has a judgment-call cost; corpus changes need recompilation; this optimizes for "read the question, produce the source" QA retrieval — it is not a general relevance experiment platform.

## How to choose

- You want **cheap approximate recall**, a very large corpus, and can tolerate silent misses: vector retrieval is sufficient and inexpensive.
- The problem is essentially **multi-entity relational reasoning** (who relates to whom, global structure): a knowledge graph fits better.
- Documents are strongly structured and you want **table-of-contents-style** level-by-level navigation: PageIndex-style works.
- You want **auditable QA retrieval** — every chunk compiled into a readable coordinate at ingest, answers that must land on an evidence ledger: that is Context OS's choice. It trades the "throw anything in, get fuzzy hits" convenience for "hit or miss, there is always an explicit judgment to inspect".

## Related

- [Product-category comparison](/help/compare) · [Agent API reference](/help/api-access/agents) · [Connect an agent fast](/help/api-access/agent-quickstart)
