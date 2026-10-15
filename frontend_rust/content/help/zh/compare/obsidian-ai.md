---
title: Context OS 与 Obsidian + AI 插件
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。Obsidian 是本地 Markdown 库加社区 AI 插件，Context OS 是可直接对外分享问答、官方双轨 Agent 接入的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；插件能力以各社区插件当前文档为准。

## 一句话定位

- **Obsidian + AI 插件**：本地 Markdown 库，AI 能力来自社区插件（如 Copilot for Obsidian、Smart Connections）。
- **Context OS**：以「项目」为单位的可检索知识库，云端可分享、本机可运行，Agent 接入为官方能力。

## 固定维度对照

| 维度 | Obsidian + AI 插件 | Context OS |
| --- | --- | --- |
| 核心对象 | 本地 Markdown 文件与双链 | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 插件内 Vault QA（embedding 检索）或文件检索 | 上传文件或 URL 成资料源；回答带出处证据（Jev 编译式检索，见[检索范式对比](/compare/retrieval-paradigms)） |
| 对外分享 | 官方 Publish（付费静态发布）或手工导出；无内置访客问答面 | 库级分享链接：访客免登录问答，费用由所有者承担 |
| 外接 Agent | 社区插件级 MCP（如 vault MCP server）；无一等官方面 | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP（`context-os-mcp` stdio）官方双轨 |
| 计费模型 | 插件自带 LLM 密钥自费；Publish 订阅另计 | 套餐（分享名额）与钱包（平台模型用量）分离 |
| 数据归属 | 本机文件（用户全权） | 云端项目，或本机实例经本地 MCP（内容不出本机） |

## Context OS 的适用点

- 需要把知识库变成**任何人点开就能问**的公开面——Obsidian Publish 发布的是静态内容，没有访客问答。
- Agent 接入要**官方维护的协议面**而非社区插件拼图。
- 既要本地内容不外流（本地 MCP），又要云端可分享（云端 API）的双轨。

## 什么时候 Obsidian 更合适

- 一切以本机 Markdown 为准、要自己掌控每个字节。
- 笔记写作与双链网络是主场景，插件生态可自由拼装。
- 不需要对外问答面与托管检索。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)
