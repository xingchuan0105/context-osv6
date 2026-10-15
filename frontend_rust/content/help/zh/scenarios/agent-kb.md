---
title: 场景：给 Agent 接入的可检索知识库
description: 把项目文档/代码库说明收成项目，外接 Agent 经云端 API 或本地 MCP 直接检索；项目密钥即最小权限边界。
updated: 2026-10-14
---

## 场景

Cursor / Claude / 各模型厂 harness 里的 agent 要读你的一份知识库——项目文档、内部规范、接口说明——又不想把整库塞进上下文，更不想把内容散到第三方。

## 方案（对应真实能力）

1. 建项目并入库资料源（上传或 URL）。
2. 在分享中心「云端 API」页签签**云端密钥**（`index`/`query` 权限），复制 **Agent Pack**。
3. Agent 端接入：支持远程 MCP 的客户端直连 `/api/v1/mcp`（Streamable HTTP + Bearer）；不支持的走 `npx mcp-remote` 桥接。各客户端逐页步骤见 [集成索引](/integrations)。
4. Agent 调用 `workspace.rag_query` 检索，回答带出处；上传编排走 `create_upload` → `complete_upload` → `document_status`。
5. 内容需留本机时改用**本地 MCP**轨：本机实例 `context-os-mcp`（stdio），密钥为本机签发；分享与对外问答仍是云端能力，需先上传云端项目。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 工程实践深库（285 份语料）：[大库现场检索](https://app.contextlm.top/shared/kb/db5ce973-a03c-4049-84f1-94900051156a)——agent 面最值得验的库规模
- 发现端点：`GET /api/v1/mcp/manifest`（匿名可读的工具目录与凭证范围）

## 适合与否

- **适合**：agent 要稳定读写一份边界清晰的知识库；要给访客/agent 同一库两种入口。
- **不适合**：要 agent 操作文档编辑器对象（页面/数据库行）——那是 Notion 类工具的面。

## 相关

- [Agent 快速接入](/help/api-access/agent-quickstart) · [Agent API 参考](/help/api-access/agents) · [本地 MCP](/integrations/mcp) · [对比索引](/compare)
