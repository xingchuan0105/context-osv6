---
title: Context OS 与腾讯 ima
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。ima 是腾讯系个人知识库产品（有官方 OpenAPI），Context OS 强调项目边界、访客免登录问答与双轨 Agent 接入。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 ima 官方文档当前表述为准。

## 一句话定位

- **ima（腾讯）**：个人知识库 + 笔记 + AI 问答，腾讯生态内分发（App / 小程序），有官方 OpenAPI。
- **Context OS**：以「项目」为单位的可检索知识库，对外分享问答与双轨 Agent 接入是一等能力。

## 固定维度对照

| 维度 | ima | Context OS |
| --- | --- | --- |
| 核心对象 | 知识库 + 笔记 | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 文件/网页/微信文章入库，库内问答 | 上传文件或 URL；回答带出处证据 |
| 对外分享 | 知识库可分享/订阅，消费在 ima App 或小程序内 | 库级分享链接：访客浏览器打开即可免登录问答，费用由所有者承担 |
| 外接 Agent | 官方 OpenAPI（`ima.qq.com/agent-interface` 签发 Client ID/Key）；社区 MCP 封装可用 | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP 双轨，官方一等面 |
| 计费模型 | 订阅/容量档（腾讯生态） | 套餐（分享名额）与钱包（平台模型用量）分离 |
| 数据归属 | 云端（腾讯） | 云端项目或本机实例（本地 MCP 轨内容不出本机） |

## Context OS 的适用点

- 访客**不装 App、不登录**就能对公开知识库提问——ima 的分享消费在其生态客户端内完成。
- 同一个库既给人用也给 agent 用，且 agent 走官方协议面（MCP/JSON-RPC），项目密钥即最小权限。
- 需要内容留本机时走本地 MCP 轨；ima 无本机形态。

## 什么时候 ima 更合适

- 个人资料收集 + 问答，腾讯/微信生态内的分发与订阅关系。
- 已有 ima OpenAPI 接入，仅需读库与笔记管理。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)
