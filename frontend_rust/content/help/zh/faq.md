---
title: 常见问题
description: Context OS 常见问题：产品定位、项目与分享、计费与接入三组问答；细节问题见各专题文档。
updated: 2026-10-14
---

## 产品是什么

**Context OS 是什么？**
个人 AI 知识库：文档入库后可按库检索问答，也可把项目开放给访客或外接 Agent（云端 API / 本地 MCP 两种接入）。产品名 Context OS，品牌 ContextLM。入门见[认识 Context OS](/help/getting-started/overview)。

**AI 知识库 / RAG 是什么、怎么搭？**
RAG（检索增强生成）是底层方法：先检索出与问题相关的片段，再让模型基于片段作答，减少凭空编造。用 Context OS 不需要自己写检索代码：上传文件或粘贴 URL 即成可检索知识库。

## 项目与分享

**访客提问谁付费？**
项目所有者（Owner-pays），从所有者钱包结算，访客免费且免登录。详见[访客问答与所有者付费](/help/sharing/owner-pays)。

**套餐名额和私有项目的关系？**
套餐控制「可同时分享的项目数量」（免费 3 / Plus 10 / Pro 100）；仅自用的私有项目始终免费。见[计费方式](/help/billing/how-billing-works)。

**附件和资料有什么区别？**
附件只作用于当轮提问、不入库；资料长期可检索。见[对话附件](/help/chat/attachments)。

## 计费与接入

**余额充值与套餐有何区别？**
两者独立：钱包按模型用量计费（jev 与 llm 两类），套餐只管可分享名额。可只充值不升级，也可以两者都要。见[计费方式](/help/billing/how-billing-works)。

**如何接入自定义模型或语音能力？**
平台不托管用户密钥：自定义模型由你自己的 Agent 调产品，等价于你的 Agent 使用平台。接入见[云端 API](/help/api-access)、[本地 MCP](/integrations/mcp)与 [Agent API 参考](/help/api-access/agents)。

**云端密钥和本地密钥有什么区别？**
云端密钥在 `app.contextlm.top` 的分享中心签发，查云端项目；本地密钥由你自己运行的 Context OS 实例签发，查本机项目。两者都是单项目 `index` / `query` 权限，互不通用。边界见[云端 API](/help/api-access)与[本地 MCP](/integrations/mcp)。

**云端 API 和本地 MCP 怎么选？**
按内容在哪选：内容可以托管在云端、想由平台 Agent 执行查询，用云端 API（REST 或 MCP 协议均可）；内容必须留在本机、查询也在本地跑，用本地 MCP（`context-os-mcp` 连本机实例，仅 Jev 评判可按需出本机）。客户端步骤见[集成](/integrations)。

**和笔记 AI / 通用 RAG 怎么选？**
需要「按项目隔离 + 可分享 + 外接 Agent」选 Context OS；主要在单一笔记产品内写作可考虑笔记套件。中立对照见[选型对比](/help/compare)。
