---
title: Scenario: Chat with PDF and Document Q&A
description: Upload PDF documents and ask questions. Answers provide citations to check the source text. Share project links without sign-in.
updated: 2026-11-07
translated_from: 2026-11-07
---

## Scenario

You have PDF documents such as contracts, manuals, reports, or research notes.
You want answers to specific questions without reading the full document.
You need citations that point to source text for verification.

## Steps

1. Create a project and enter a project name.
2. Open the source panel, select "Add Sources", and select "File Upload" to upload your PDF file.
3. Wait for the status indicator to show "Ready".
4. Enter your question in the chat box.
5. Review the answer and click citation markers to verify the source text.

## Sample Questions

- "What are the termination conditions in section 4?"
- "Extract the revenue, cost, and profit numbers for Q3."
- "What does page 18 state about data backup intervals?"
- "Compare the warranty terms in the main body with the appendix."

## Citations and Source Verification

The system grounds answers on document content.
Each claim displays a citation marker.
Click the marker to open the source document.
The viewer highlights the exact passage; when the parser records a page, the citation shows it too.

## Limits and Boundaries

- Single file size limit: 100 MiB.
- Image-only PDFs are processed by the platform OCR service; deployments without it need a text version uploaded.
- Complex tables or low-resolution scans can reduce parse accuracy.
- Retrieval results depend on active sources inside the project.

## Try it live

- Enterprise AI industry report library (7 survey and consulting reports): [open and ask on the spot](https://app.contextlm.top/shared/kb/c405ff03-9690-4f6f-8eb8-7d15a7f05b67)

## Next Steps

- Compare multiple academic papers: [Paper library scenario](/scenarios/paper-library)
- Share a project with external readers: [Public knowledge base Q&A](/scenarios/public-kb-qa)
- Connect external agents: [Agent knowledge base](/scenarios/agent-kb)
