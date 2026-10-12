---
title: 接入 Claude Desktop
description: 让 Claude 桌面端经远程 MCP 连接器查询你的项目：自定义连接器填 URL 与 Bearer 请求头，回答可溯源到库内文档。
updated: 2026-10-13
---

目标：让 Claude 桌面端通过 MCP 查询指定 Context OS 项目，回答基于库内文档并可溯源。

## 第一步：准备一个项目密钥

免费注册并登录 `app.contextlm.top`，创建项目并入库资料。在项目里打开分享中心「API 访问」页签，创建密钥（默认含 `index` 与 `query`），点「复制接入包」拿到 `workspace_id`、`api_base`、`mcp_http` 与 `api_key`。

## 第二步：添加远程 MCP 连接器

Claude Desktop / Web 的自定义连接器（Custom Connectors）支持添加远程 MCP 服务器：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

连接器入口的名称与位置随客户端版本略有差异，以你当前版本的设置为准。

## 让 Agent 每次调用带上 workspace_id

工具调用的 `arguments` 必须带 `workspace_id`。把 Agent Pack 内容粘贴进对话，或写入 `CLAUDE.md` / 项目记忆，Claude 即可在调用 `workspace.rag_query` 等工具时自动携带。

## 验证

先问「这个项目里有哪些资料？」（应触发 `workspace.list_sources`）；再问一个只有库内文档才能回答的问题，核对回答是否引用你的文档。错误码含义见 [Agent API 参考](/help/api-access/agents)的常见错误表。

## 边界与限制

- 密钥只有单项目 `index` / `query` 权限；分享管理类调用需要用户会话，密钥会收到 `api_key_forbidden`。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响 API 接入。
