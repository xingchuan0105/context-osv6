---
title: 场景：论文/文献库问答
description: 把一批论文或文献收成项目，自己和访客都能直接提问；回答带出处证据，可给外接 Agent 复用同一库。
updated: 2026-10-14
---

## 场景

一批 PDF 论文、行业报告或文献散落各处，需要：自己快速问、同事/读者不注册就能问、外接 Agent 也能按同一库检索。

## 方案（对应真实能力）

1. 建一个「项目」，把 PDF 逐篇上传（或 `workspace.add_url_source` 加在线版 URL）。
2. 等资料入库完成（`document_status` → `completed`；本产品为编译式检索，入库即完成分面编译）。
3. 自己问答：项目内 `rag_query`，回答带证据台账、可溯源到具体文档段。
4. 对外分享：开库级分享链接，访客打开即可免登录提问；费用由所有者承担，套餐决定可分享名额。
5. 给 Agent：项目密钥 + Agent Pack，`/api/v1/mcp` 上同一套 `workspace.*` 工具，详见 [Agent 快速接入](/help/api-access/agent-quickstart)。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## 适合与否

- **适合**：文献问答要落到具体出处；对外只读问答不想发账号；Agent 与人用同一库。
- **不适合**：需要全文级细粒度批注、协同写作流——那是文档工具的主场。

## 相关

- [项目与上传](/help/projects/upload) · [对外分享的计费模型](/help/sharing/owner-pays) · [云端 API](/help/api-access)
