---
title: How billing works
description: Context OS has two independent meters — the plan controls how many projects you can share at once, and wallet balance bills actual model usage (jev and llm classes). Visitor Q&A also bills to the owner's wallet.
updated: 2026-10-14
translated_from: 2026-10-14
---

Context OS splits billing into two independent parts; you can use either alone.

## Plan: controls share slots

The plan's main commodity is "how many projects may be shared at once":

| Tier | Share slots |
| --- | --- |
| Free | 3 |
| Plus | 10 |
| Pro | 100 |

- Private projects used only by you are always free, regardless of slots.
- Annual pricing is 10× the monthly price.
- Upgrading only adds share slots — it includes no model quota; usage bills through the wallet separately.

## Wallet: pay per model usage

Wallet balance is debited for actual model calls; the bill is reconciled daily on the [usage page](/help/billing/usage). Two billing classes:

- **jev**: the platform's main model for retrieval and answering (includes retrieval orchestration).
- **llm**: other model calls (including retrieval sub-agents).

Document ingestion, retrieval, and visitor Q&A (owner-pays) all meter against the wallet. The free tier covers the core flow; top up on the [top-up page](/topup) as needed — independent of upgrading your plan.

> [!NOTE]
> The platform doesn't host your own model keys — there is no bring-your-own-key option. To use a custom model, have your own agent call the product over MCP and integrate the model on your agent side — see [Cloud API](/help/api-access) and [Local MCP](/integrations/mcp).

## Common combinations

- **Solo use**: free plan + wallet top-ups as needed.
- **Sharing**: an upgraded plan + sufficient balance — both are required.
- **Agents**: cloud keys are free to mint; agent calls count toward the corresponding model usage and settle to the owner's wallet as usual.
