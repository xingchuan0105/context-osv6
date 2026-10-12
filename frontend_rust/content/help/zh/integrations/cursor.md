---
title: 接入 Cursor
description: 让 Cursor 里的 Agent 经云端 MCP HTTP 检索你的项目：从 Agent Pack 拿连接参数，在 MCP 设置里加远程服务即可。
updated: 2026-10-13
---

目标：让 Cursor 里的 Agent 能对指定 Context OS 项目做检索问答（`workspace.rag_query` / `workspace.search_query`），答案溯源到库内文档。

## 第一步：准备一个项目密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「API 访问」页签，创建 API 密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

## 第二步：在 Cursor 添加远程 MCP 服务

在 Cursor 的 MCP 设置（Settings → MCP & Tools → 新建 server）中添加远程服务：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

不同版本的入口名称略有差异，以你当前版本设置为准。

## 让 Agent 每次调用带上 workspace_id

每个 `tools/call` 的 `arguments` 都需要 `workspace_id`（Agent Pack 里有）。把 Pack 内容粘贴给 Cursor，或把 `workspace_id` 写进项目规则 / 对话上下文，Agent 即可在调用时自动携带。

## 验证

让 Cursor 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响 API 接入。
