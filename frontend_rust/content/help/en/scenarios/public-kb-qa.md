---
title: "Scenario: Public Knowledge Base Q&A"
description: Publish product manuals and documentation behind a public link. Visitors ask questions without sign-in; the owner covers model usage.
updated: 2026-11-07
translated_from: 2026-11-07
---

## The scenario

Teams need to share documentation, user guides, or compliance rules with external readers.
They want visitors to ask questions in a browser without account registration.
They want to avoid the engineering burden of custom support infrastructure.

## The approach

1. Create a project and upload documentation files or paste web links.
2. Wait for the status indicator to show "Ready".
3. Select Share, enable the public link, and set a per-visitor question limit per day.
4. Copy the public link (format: `/shared/kb/<token>`) and embed the link on your site.
5. Visitors open the link in any browser and enter questions.
6. Manage settings in the share panel: check usage, adjust caps, or revoke access.

## Cost and billing

- Visitor questions bill to the owner account and wallet balance.
- The subscription plan tier controls total public share slots.
- When visitor questions exceed the cap per day, the interface shows an explicit notice.

## Fit or not

- **Fits**: Help centers, public product documentation, compliance reference, customer reference desks.
- **Does not fit**: Role-based permissions per visitor or customer support ticket escalation.

## Try it live

- Official public example library (Ontology teaching / engineering-practice corpus): [open and ask on the spot](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## Related

- [Sharing billing model](/help/sharing/owner-pays) · [Cloud API](/help/api-access) · [Compare index](/compare)
