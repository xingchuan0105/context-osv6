---
title: Agent 快速接入
description: 三步把 Context OS 项目接进 Agent：创建云端密钥、复制 Agent Pack、跑通第一次检索。本页可直接交给 Agent 阅读执行；内容须留在本机时走本地 MCP。
updated: 2026-10-14
---

面向两类读者：**人**按三步把云端项目接进 Agent；**Agent** 拿到 Agent Pack 后按「接入步骤」自行执行，无需界面操作。字段、权限与错误码的完整说明见 [Agent API 参考](/help/api-access/agents)。

## 第 0 步：选接入方式

- 内容托管云端（或愿意上传）→ **云端 API**，即本文流程。
- 内容须留在本机 → [本地 MCP](/integrations/mcp)（`context-os-mcp` stdio 接入）。
- 逐客户端的界面配置（Cursor、Claude Desktop 等）→ [集成](/integrations)。

## 第 1 步（人）：创建云端密钥，复制 Agent Pack

1. 打开目标项目 → 分享中心 →「云端 API」页签 →「创建云端密钥」，按需要勾选 `index`（要让 Agent 喂资料）与 `query`。
2. 点「复制接入包」——密钥明文只显示这一次——把整段 JSON 发给 Agent；或按[客户端说明](/integrations)把 `mcp_http` 与 `api_key` 填进 MCP 配置。

## 第 2 步（Agent）：连通并跑通第一次检索

拿到 Agent Pack（`api_base`、`api_key`、`workspace_id`、`mcp_http`）后按序执行：

1. 向 `{mcp_http}` 发 JSON-RPC `initialize`；此后所有请求带 `Authorization: Bearer {api_key}`。
2. `tools/list` 拉取工具目录——项目工具统一在 `workspace.*` 下，每次调用在 `arguments.workspace_id` 填目标项目 ID。
3. 检索与问答：`workspace.rag_query`（`query` = 用户问题）。项目尚无就绪资料时按上传编排：`create_upload` → HTTP PUT `upload_url` → `complete_upload` → `document_status` 轮询至 `completed` → 再 `rag_query`。
4. 调用失败时读 JSON-RPC `error.data.agent_operation_guide`（HTTP 状态仍为 200），按其指引修正后重试；错误码对照见 [Agent API 参考](/help/api-access/agents)。

没有密钥时也可先 `GET {api_base}/api/v1/mcp/manifest` 匿名读取能力清单——工具目录、鉴权方式与文档入口都在其中。

## 指令块：直接交给 Agent

下面这段是自包含指令，连同 Agent Pack 一起粘贴给 Cursor / Claude 即可执行：

```text
你已获得 Context OS 云端项目的 Agent Pack（含 api_base、api_key、workspace_id、mcp_http）。
- 所有调用走 {mcp_http} 的 JSON-RPC，请求头携带 Authorization: Bearer {api_key}；先 initialize，再 tools/list 确认工具目录。
- 检索与问答调用 workspace.rag_query，arguments.workspace_id 必填。
- 需要上传资料时按 create_upload → HTTP PUT upload_url → complete_upload → document_status（轮询至 completed）的顺序编排，然后再 rag_query。
- 任何 tools/call 失败先读 error.data.agent_operation_guide 并据此修正；仍不通时查阅 {docs_agent}。
```

## 密钥边界速记

一个云端密钥只绑一个项目，仅 `index` / `query` 两类权限；分享管理、成员、密钥管理属用户态操作，Agent 侧默认无权调用（需要时另走短时用户令牌，见参考文档）。密钥泄露可在「云端 API」页签随时撤销，立即生效。
