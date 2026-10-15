---
title: Usage and spend
description: How to read the usage page — wallet balance, per-model request and token counts, a daily stacked-spend chart, and the 24-hour / 7-day / 30-day range switch.
updated: 2026-10-13
translated_from: 2026-10-13
---

The "Usage" page in the sidebar consolidates wallet balance and model usage — the place to reconcile spend.

## Page structure

- **Current plan and wallet balance**: plan tier, remaining balance, and the top-up entry.
- **Usage stats**: spend and token count for the period; below, a per-model table with request count, input/output tokens, and spend; a daily stacked bar chart at the bottom, colored by model.

## Time range

Three ranges at the top of the stats area: **last 24 hours / 7 days / 30 days** (default 30). Switching updates both the model table and the chart. "Last 24 hours" rolls from the last full day, not from midnight.

## Reading the model table

- One row per model: request count, input tokens, output tokens, and spend.
- Spend comes from billing records, broken out per model; the rare metering event missing an amount shows as 0 rather than being hidden.

## Limits and protection

The limit card at the bottom shows protective thresholds over rolling windows: tripping one rate-limits rather than bills you — it's anti-abuse protection and doesn't affect settled charges. See [Insufficient balance and rate limits](/help/troubleshooting/balance) for low-balance behavior.
