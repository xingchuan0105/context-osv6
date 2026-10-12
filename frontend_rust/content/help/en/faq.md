---
title: FAQ
description: Frequently asked questions about Context OS — what it is, projects and sharing, billing and API access. Details live in the topic guides.
updated: 2026-10-13
translated_from: 2026-10-13
---

## What it is

**What is Context OS?**
A personal AI knowledge base: ingest documents, then query and chat against each project — or open a project to guests and external agents (MCP / API). The product is Context OS; the brand is ContextLM. See [Getting to know Context OS](/help/getting-started/overview).

**What is an AI knowledge base / RAG, and how do I build one?**
RAG (retrieval-augmented generation) is the underlying method: retrieve the passages relevant to a question first, then have the model answer from them — reducing fabrication. With Context OS you write no retrieval code: upload files or paste URLs and the project becomes a searchable knowledge base.

## Projects & sharing

**Who pays for guest Q&A?**
The project owner (owner-pays), settled from the owner's wallet. Guests are free and need no sign-in. See [Guest Q&A and owner-pays](/help/sharing/owner-pays).

**How do plan slots relate to private projects?**
Plans control how many projects you can share at once (Free 3 / Plus 10 / Pro 100). Private, self-only projects are always free. See [How billing works](/help/billing/how-billing-works).

**Attachments vs sources?**
Attachments apply to the current turn only and are never ingested; sources stay searchable long-term. See [Chat attachments](/help/chat/attachments).

## Billing & access

**Wallet top-up vs plan?**
Independent: the wallet pays for metered model usage (jev and llm items); the plan only controls share slots. You can top up without upgrading, or do both. See [How billing works](/help/billing/how-billing-works).

**How do I plug in a custom model or voice capability?**
The platform does not host user keys: a custom model calls the product through your own agent over MCP — equivalent to your agent using the platform. See [API access](/help/api-access) and the [Agent API reference](/help/api-access/agents).

**What can a project key do — and not do?**
A project API key is scoped to one project, for source management and project retrieval (index / query permissions chosen at creation). Chat, share management and other user-session operations need a signed-in user or an agent token — a key cannot substitute. Boundaries in [API access](/help/api-access).

**What is MCP and how do I connect?**
MCP (Model Context Protocol) is an open protocol connecting AI apps to external data sources. Each project has its own MCP HTTP endpoint: create a key in the share center, copy the Agent Pack into Cursor / Claude. Steps under [Integrations](/integrations).

**Context OS vs note-AI / general RAG?**
Pick Context OS when you need project-isolated knowledge plus sharing plus external agents; a notes suite fits if you mainly write inside one product. See the neutral [comparison](/help/compare).
