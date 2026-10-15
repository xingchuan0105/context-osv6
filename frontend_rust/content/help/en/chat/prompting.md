---
title: Prompting tips
description: How to ask more reliably — one thing per turn, name the source scope, give constraints and an output format, and ask the model to separate "stated in sources" from "model inference".
updated: 2026-10-13
translated_from: 2026-10-13
---

## Decide who you're asking first

- General questions unrelated to your own material: just ask.
- Questions that should be grounded in project material: ask inside the project, optionally ticking sources to narrow the scope.
- Small one-off files go in as [attachments](/help/chat/attachments); content cited repeatedly belongs in [project sources](/help/projects/upload).

## A stable question shape

A reliable prompt usually has four parts, in order:

1. **Role and goal**: who the assistant should be and what outcome you want.
2. **Constraints and boundaries**: what not to do, hard requirements like length and language.
3. **Material and provenance**: paste or point at the source passages to rely on.
4. **Output format**: name the structure (headings, lists, tables) so the result is directly usable.

For factual answers, ask the model to restate the key constraints first, cite its sources, and separate "stated in the sources" from "inferred by the model" — this noticeably reduces drift and confabulation.

## Tips for pasting long text

- Lead with a one-line summary before the full text — the model latches onto the point faster.
- Pasting suits one-off discussion; factual content reused across sessions belongs in project sources, where retrieval quality is more stable.
