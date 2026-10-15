---
title: What is Context OS
description: What Context OS is and does, plus the two basic modes — standalone chats and projects.
updated: 2026-10-14
translated_from: 2026-10-14
---

Context OS turns your material into a question-answering, shareable knowledge base: put documents, web pages, and notes into a **project**, then ask questions and get answers with source citations — or share the project publicly, or plug it into agents like Cursor and Claude.

## Two basic modes

**Standalone chat**: ask immediately, no project needed. Good for one-off questions, web search, and throwaway file analysis. Chats are visible only to you.

**Project**: a durable knowledge container. A project holds **sources** (uploaded files, web pages, pasted text) and notes; answers are grounded in the project's content with source citations. A project can be published as a public link for visitors, or exposed to external agents through the Cloud API with a cloud key.

The detailed difference: [Standalone chat vs projects](/help/getting-started/chat-vs-project).

## Core capabilities

- **Source-grounded Q&A**: upload PDFs, Word, Excel, PPT, images, then ask — answers carry citations you can open to verify against the original.
- **Web search**: available in both standalone chats and projects for fresh information.
- **Sharing**: publish a project as a public page; visitors ask without registering, and retrieval costs are paid by the owner.
- **Agent integration**: cloud projects mint cloud keys for the [Cloud API](/help/api-access); content that stays on your machine uses [Local MCP](/integrations/mcp) — Cursor, Claude, and others can query the project directly.
- **Metered billing**: Q&A and retrieval bill per token from your wallet balance; your plan tier controls how many projects you can share publicly.

## Start here

- [Three-minute quickstart](/help/getting-started/quickstart)
- [Upload your first source](/help/projects/upload)
- [Connect a project to Cursor / Claude](/integrations/mcp)
