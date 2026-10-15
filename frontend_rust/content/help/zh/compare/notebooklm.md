---
title: Context OS 与 NotebookLM
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。NotebookLM 是围绕笔记本的资料研读助手，Context OS 是可分享、可被外接 Agent 检索的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 Google 官方文档当前表述为准。

## 一句话定位

- **NotebookLM**：围绕单个笔记本的资料研读助手（来源、笔记、音频概览）。
- **Context OS**：以「项目」为单位的可检索知识库，强调对外分享问答与外接 Agent 接入。

## 固定维度对照

| 维度 | NotebookLM | Context OS |
| --- | --- | --- |
| 核心对象 | 笔记本（sources + notes + 生成物） | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 上传/Google 云盘来源，问答限定笔记本内 | 上传文件或 URL；回答带出处证据 |
| 对外分享 | 可发布公开笔记本；访客查看与提问**需要 Google 账号登录**（消费账号限定；Workspace/教育版受限） | 库级分享链接：访客免登录问答，费用由所有者承担，套餐控制分享名额 |
| 外接 Agent | 无公开 API / MCP（第三方库均为 cookie 逆向，非官方面） | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP 双轨 |
| 计费模型 | 免费 + 订阅加量（Google 生态内） | 套餐（分享名额）与钱包（平台模型用量）分离 |

## Context OS 的适用点

- 访客不登录就能提问的公开知识库——NotebookLM 公开笔记本仍要求访客登录 Google 账号。
- Agent 需要以**官方支持的协议面**接入（标准 MCP / JSON-RPC），而不是逆向 cookie 会话。
- 知识库要对内部成员与外部访客采用同一套项目边界与配额语义。

## 什么时候 NotebookLM 更合适

- 研读场景为主：围绕几份资料做笔记、摘要、音频概览，且不对外分享。
- 全在 Google 生态内（云盘来源、账号体系统一）。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/93464e20-56e2-4fec-aa80-ef8a234d52c9)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)
