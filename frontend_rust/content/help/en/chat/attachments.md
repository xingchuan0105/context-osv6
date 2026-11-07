---
title: Chat attachments
description: Files attached ad hoc to a single turn — used only for that turn, never added to project sources. Limits: 5 files per turn, 20 MiB each, 64 KiB total extracted text.
updated: 2026-10-13
translated_from: 2026-10-13
---

An attachment brings a file into one question temporarily — for "take a look at this file" one-offs. That's a different job from project sources, which are retrievable long-term.

## Attachments vs project sources

| | Attachment | Project source |
| --- | --- | --- |
| Scope | Current turn only | Retrievable inside the project long-term |
| Persistence | Not saved; gone next turn | Available after ingestion |
| Fit | Read once, ask once | Content cited repeatedly |

For content you'll query repeatedly, upload it to a project — see [Uploading sources](/help/projects/upload).

## How to use

1. Click the attachment button in the composer and pick files.
2. Attachments appear in the tray above the input area; text extraction runs per file.
3. On send, the question plus extracted text goes to the model; a new turn needs fresh attachments.

## Formats and limits

- **Count**: up to 5 non-empty files per turn.
- **Per file**: ≤ 20 MiB.
- **Total text**: question plus all extracted attachment text ≤ 64 KiB — drop attachments or shorten the question when over.
- **Formats**: `.pdf .doc .docx .xls .xlsx .xlsm .xlsb .ppt .pptx .pptm .txt .md .csv .tsv .json .png .jpg .jpeg .webp .gif .bmp .odt .ods .odp .rtf`. Images go to the model visually; everything else is text-extracted.

> [!NOTE]
> Attachments are not written into project sources and never appear in citations — they are input to this turn, not retrievable material.

## Troubleshooting

- **Extraction fails**: retry in another format (e.g., export a scanned PDF as text); encrypted documents can't be text-extracted; image-only scans go through platform OCR, or need a text version where OCR is not enabled.
- **Over the limit**: prefer uploading as a project source (per-file limit 100 MiB), or split across turns.
