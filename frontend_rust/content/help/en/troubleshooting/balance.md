---
title: Insufficient balance and rate limits
description: What happens when the wallet runs low or platform rate-limit protection trips — where to top up, how plans differ, and why limits are rolling-window protection rather than charges.
updated: 2026-10-13
translated_from: 2026-10-13
---

## Insufficient balance

When the wallet runs dry, model-dependent operations (asking, visitor Q&A, indexing) report insufficient balance and point you to top up:

- Top up on the [top-up page](/topup); it takes effect immediately.
- Visitor Q&A on shared projects draws on the owner's balance too: when it's insufficient, visitor questions fail — no debt accrues — and resume automatically after top-up.
- Balance only affects model usage; share slots are a plan concept — balance can't fix an exhausted slot count, that needs a [plan upgrade](/pricing).

## Platform rate limiting

Abnormal usage growth over a short window trips rolling-window rate-limit protection (5-hour / 7-day windows). Requests are throttled while tripped; accrued usage still settles normally, and usage resumes once the window rolls past or the pace eases. It's anti-abuse protection, not a billing item.

## Reconciling spend

The [usage page](/help/billing/usage) shows per-model requests, tokens, and spend by day; visitor Q&A on shared projects lands in the owner's bill too, cross-checkable against visitor counts in "Visitor insights".
