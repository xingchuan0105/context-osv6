---
title: Source failed or stuck processing
description: What to check when a source stays at "failed/error" or never reaches "ready" — encryption and scans, corrupt files, oversize files, and how to re-upload.
updated: 2026-10-13
translated_from: 2026-10-13
---

After upload a source moves through "Queued → Processing → Indexing → Ready". If it stalls mid-way or lands on "Failed/Error", check the following.

## Common failure causes

- **Encrypted or password-protected files**: remove the access password and re-upload.
- **Image-only scans**: the platform OCR service handles them; if it is not enabled or the scan is rejected, convert to a text version first.
- **Corrupt files**: confirm it opens locally before uploading; an export-and-resave usually repairs it.
- **Over the limit**: single files over 100 MiB are refused; split and upload separately.

## Stuck at "Processing / Indexing"

Large files and complex layouts take longer, usually finishing within minutes. No change after half an hour: delete the source and re-upload once; if it stalls again, submit the file name and upload time via the feedback channel.

## Re-uploading after failure

Failed entries never participate in retrieval — delete and re-upload a clean file. If a historical answer cited it, the re-uploaded file is ingested as a new entry and citations point at the new one (see [Citations](/help/chat/citations)).
