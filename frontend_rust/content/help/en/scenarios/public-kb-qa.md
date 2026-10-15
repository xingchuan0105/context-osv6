---
title: "Scenario: public knowledge-base Q&A"
description: Collect product manuals, FAQs, and regulatory documents into a project and open a public share — visitors ask directly without logging in; the owner pays and quotas are controllable.
updated: 2026-10-14
translated_from: 2026-10-14
---

## The scenario

You want to give external users an "open and ask" knowledge surface — product manuals, onboarding FAQs, compliance/regulatory text — without issuing everyone an account and without standing up a support-QA system yourself.

## The approach (mapped to real capabilities)

1. Create a project and import sources: `add_url_source` for manual pages, the upload orchestration for documents (`create_upload` → PUT → `complete_upload` → `document_status`).
2. Open a project-level share: set `access_level` to link/public and take the `/shared/kb/<token>` link; a per-visitor daily question cap is configurable.
3. Hang the link on your site or docs — visitors open and ask, no registration required.
4. Cost and quota: guest Q&A counts toward the owner's plan and wallet; share slots are plan-controlled and overage is handled per the rules.
5. Operational recovery: revoking links and adjusting access level or limits all happen in share settings (`workspace.share_update_settings` / `workspace.share_revoke_link`, user-session scope).

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## Fit or not

- **Fits**: help-center-style Q&A, outward manuals, bid/compliance clause lookup.
- **Doesn't fit**: per-visitor permissioned answers (a public share is a single public surface); ticket routing rather than Q&A.

## Related

- [Sharing billing model](/help/sharing/owner-pays) · [Cloud API](/help/api-access) · [Compare index](/compare)
