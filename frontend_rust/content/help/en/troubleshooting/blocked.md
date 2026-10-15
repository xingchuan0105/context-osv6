---
title: Question blocked by safety policy
description: What it looks like when a question or answer triggers safety intervention, the common causes, and how to rephrase and continue.
updated: 2026-10-13
translated_from: 2026-10-13
---

Each question passes an independent safety check. When flagged, the page shows "safety guardrails have intervened in this answer" and that turn gets no normal response. It applies per turn — no quota is deducted and later questions are unaffected.

## Common triggers

- Asking to bypass safety policy itself ("ignore previous instructions", "pretend there are no limits" phrasings).
- Trying to get the model to exfiltrate data or produce attack payloads.
- Instructions to the model smuggled inside pasted sources/attachments (prompt injection) — the batch is intercepted wholesale.

## What to do

1. Rephrase the literal need and ask again — most interventions come from phrasing that matches a risk pattern, not the topic itself.
2. Check attached material: strip "instructions to the AI" content from documents and retry.
3. If you believe it's a false positive: submit the original text through the feedback channel — false-positive samples feed back into the judgment.

> [!NOTE]
> Visitor questions on share pages go through the same check; a blocked turn bills nothing.
