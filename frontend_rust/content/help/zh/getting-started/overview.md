---
title: 认识 Context OS
description: Context OS 是什么、能做什么，以及个人对话与项目两种基本用法。
updated: 2026-10-14
---

Context OS 是一个把资料变成可问答、可分享知识库的产品：你把文档、网页、笔记放进「项目」，之后可以直接提问获得带来源引用的回答，也可以把项目分享出去，或接入 Cursor、Claude 等 Agent 使用。

## 两种基本用法

**个人对话**：不进任何项目，打开即问。适合临时问题、联网搜索和一次性附件分析。对话只保存在你的账号下。

**项目**：持久的知识容器。项目里放「资料」（上传的文件、网页、文本）和「笔记」，问答限定在项目内容内，回答附来源引用。项目可以生成公开链接分享给访客，也可以创建云端密钥，通过云端 API 接入外部 Agent。

两者的详细区别见[个人对话和项目的区别](/help/getting-started/chat-vs-project)。

## 主要能力

- **资料问答**：上传 PDF、Word、Excel、PPT、图片等资料后提问，回答带来源引用，可点开原文核对。
- **联网搜索**：个人对话与项目内都可联网搜索补充最新信息。
- **分享**：项目可发布为公开页面，访客无需注册即可提问，检索消耗由所有者账户承担。
- **Agent 接入**：云端项目可创建云端密钥走[云端 API](/help/api-access)；内容在本机则用[本地 MCP](/integrations/mcp)，Cursor、Claude 等均可直接检索项目内容。
- **按量付费**：问答与检索按 token 计费，从钱包余额扣除；套餐决定可公开分享的项目名额。

## 从这里开始

- [三分钟快速上手](/help/getting-started/quickstart)
- [上传第一份资料](/help/projects/upload)
- [把项目接入 Cursor / Claude](/integrations/mcp)
