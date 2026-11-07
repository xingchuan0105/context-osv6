---
title: 场景：外部 Agent 与 MCP 知识库
description: 把项目文档与规范整理为知识库，供 Cursor、Claude 等外部 Agent 检索。支持云端 API 与本地 MCP 双轨，提供最小权限密钥。
updated: 2026-11-07
---

## 场景

Cursor、Claude Code 或智能体开发工具需要检索专业知识库（开发规范、接口文档、业务说明）。
避免全量文档注入上下文造成窗口溢出。
为外部 Agent 提供清晰的数据权限边界与标准协议。

## 怎么做

1. 新建项目并上传开发文档、规范或架构说明。
2. 等待资料状态显示为「就绪」。
3. 在分享中心选择「云端 API」页签，创建包含读取权限的云端密钥，复制 Agent Pack 配置。
4. 客户端配置：支持远程 MCP 的客户端填入 `/api/v1/mcp` 端点与 Bearer 密钥；其它客户端通过本地桥接工具接入（参见 [集成索引](/integrations)）。
5. Agent 端调用 `workspace.rag_query` 获取带原文出处的参考内容。
6. 本地隐私场景：运行本地实例 `context-os-mcp`，所有知识库内容留存个人设备，通过本地 MCP 协议提供检索。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 工程实践深库（285 份语料）：[大库现场检索](https://app.contextlm.top/shared/kb/db5ce973-a03c-4049-84f1-94900051156a)
- 协议发现端点：`GET /api/v1/mcp/manifest`（提供公开工具目录与凭证范围定义）

## 适合与否

- **适合**：Agent 稳定读取结构化知识库、开发者使用 Cursor 等工具检索专有代码规范、为人类读者与外部 Agent 共享同一套资料源。
- **不适合**：要求 Agent 直接操控富文本编辑器内部排版、块级对象与数据库表格。

## 相关

- [Agent 快速接入](/help/api-access/agent-quickstart) · [Agent API 参考](/help/api-access/agents) · [本地 MCP](/integrations/mcp) · [对比索引](/compare)
