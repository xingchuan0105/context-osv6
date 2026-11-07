---
title: Standalone Chat vs Projects
description: Standalone chats handle single inquiries. Projects store sources for cited Q&A, public sharing, and agent integration.
updated: 2026-11-07
translated_from: 2026-11-07
---

| Dimension | Standalone chat | Project |
|---|---|---|
| Purpose | Single inquiry, web search | Durable knowledge base, scoped Q&A |
| Material | Turn attachments, no persistence | Sources and notes persist with indexes |
| Answer basis | Model knowledge + web sources + turn attachments | Project sources with citations to the original passage |
| Sharing | No external sharing | Public links with guest Q&A access |
| Agent access | Not supported | Cloud API with cloud keys and Local MCP |
| Cost | Per-token metering from wallet | Same; owner pays visitor model usage |

## How to choose

- **Use standalone chat**: Single questions, fresh information from web search, or inspection of one or two files per turn.
- **Use projects**: Knowledge collections with cited answers, public link sharing for guests, or knowledge retrieval for external agents.

A standalone chat cannot upgrade into a project.
Inside a project, selecting a subset of sources covers inquiries on specific files.
See [Attachments](/help/chat/attachments) and [Uploading sources](/help/projects/upload).
