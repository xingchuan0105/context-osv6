---
title: 接入 Kimi Code
description: 让 Kimi Code CLI 检索你的 Context OS 项目：云端项目走 HTTP 远程 MCP + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Kimi Code（Moonshot 终端 Agent）是完整 MCP 客户端，支持 stdio / HTTP / SSE，HTTP 服务可带自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——`kimi mcp add` 一条命令加远程服务。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Kimi Code 添加远程服务

一条命令（默认写入 `~/.kimi/mcp.json`）：

```sh
kimi mcp add --transport http context-os https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

也可以在 TUI 里运行 `/mcp-config` 交互式添加；加完用 `/mcp` 查看连接状态。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```sh
kimi mcp add --transport stdio context-os -- context-os-mcp
```

环境变量 `CONTEXT_OS_API_BASE`（本机实例地址，默认 `http://127.0.0.1:18080`）与 `CONTEXT_OS_API_KEY`（本机密钥）随客户端环境传入，或写进 `~/.kimi/mcp.json` 的 `env` 字段。

## 让 Agent 每次调用带上 workspace_id

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机项目 ID）。把它写进项目内的 `AGENTS.md` 或对话上下文，Agent 即可自动携带。

## 验证

让 Kimi 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- Kimi Code 的命令与配置文件结构随版本调整，以 `kimi mcp --help` 当前输出为准。
