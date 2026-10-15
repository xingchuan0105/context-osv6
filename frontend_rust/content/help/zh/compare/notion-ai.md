---
title: Context OS 与 Notion AI
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。Notion 是文档协作平台加内嵌 AI，Context OS 是可分享、可被外接 Agent 检索的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 Notion 官方文档当前表述为准。

## 一句话定位

- **Notion AI**：文档协作平台（页面/数据库/Wiki）上的内嵌 AI，服务写作与整理流。
- **Context OS**：以「项目」为单位的可检索知识库，强调对外分享问答与外接 Agent 接入。

## 固定维度对照

| 维度 | Notion AI | Context OS |
| --- | --- | --- |
| 核心对象 | 页面 / 数据库 / Wiki，AI 为文档内能力 | 项目：资料、问答、分享、密钥都挂在项目上 |
| 入库与问答 | 在已有文档/库上问答与写作 | 上传文件或 URL 成资料源，回答带出处证据 |
| 对外分享 | 公开页面为静态发布；协作以成员/访客账号为单位 | 库级分享链接：访客免登录问答，费用由所有者承担，套餐控制分享名额 |
| 外接 Agent | 官方 hosted MCP（`mcp.notion.com`，OAuth），操作页面/数据库对象 | 云端 API（项目密钥 + `/api/v1/mcp` JSON-RPC）与本地 MCP 双轨，工具面为项目检索/入库/分享 |
| 计费模型 | 席位订阅，AI 能力随套餐档 | 套餐（分享名额）与钱包（平台模型用量）分离 |

## Context OS 的适用点

- 需要**把知识库直接暴露给匿名访客提问**（公开分享链接，访客不注册、不问主人付费）。
- 需要**外接 Agent 按项目边界读写知识库**（上传编排、`rag_query` 检索），而非让 agent 操作文档编辑器。
- 知识需要本地化保存、Agent 走本机 MCP 的场景（本地 MCP 轨）。

## 什么时候 Notion 更合适

- 主需求是文档协作、Wiki、项目管理，AI 是辅助写作。
- 团队已在 Notion 深度沉淀，知识形态以页面/数据库为主。
- 需要官方 MCP 操作页面与数据库对象（移动块、改数据库行）——这不是 Context OS 的能力面。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/93464e20-56e2-4fec-aa80-ef8a234d52c9)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)
