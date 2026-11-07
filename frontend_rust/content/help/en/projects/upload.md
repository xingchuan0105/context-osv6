---
title: Uploading sources
description: Three ways to add project sources (files, web URLs, pasted text), supported formats and size limits, what processing states mean, and when an upload becomes retrievable.
updated: 2026-10-13
translated_from: 2026-10-13
---

Sources are a project's knowledge supply. Manage them in the sources panel on the right of the project chat: click **Add source** and pick a method.

## Three ways to add

| Method | Best for |
| --- | --- |
| File upload | PDFs, Office documents, text and data files (≤ 100 MiB each) |
| Web URL | Public pages you want in the base — the body text is fetched automatically |
| Pasted text | Notes, minutes, snippets — paste directly |

## Supported file formats

`.pdf .doc .docx .ppt .pptx .xls .xlsx .txt .md .csv .json .toml .yaml .yml .rst`

Per-file limit is 100 MiB. Image-only PDFs are processed by the platform OCR service; deployments without it need a text version uploaded.

## Processing states

After upload a source moves through states shown in the list:

- **Queued / Processing / Indexing**: background parsing and indexing — usually tens of seconds to a few minutes (longer for large files).
- **Ready**: retrievable — questions can now cite it.
- **Failed / Error**: parsing didn't succeed; common causes are encrypted files, corrupt files, or image-only scans. Re-uploading in another format usually fixes it — see [Source processing failed](/help/troubleshooting/source-failed).

> [!NOTE]
> A source is only retrievable once it reaches "Ready". Asking right after upload returns no grounding — check the state first.

## After uploading

- To use only some sources in a question, tick them in the sources panel first.
- To retire a source, remove it from the panel — citations in historical answers get marked "source deleted" (see [Citations](/help/chat/citations)).
- How sources are written affects retrieval quality — see [Organizing sources](/help/projects/organize).
