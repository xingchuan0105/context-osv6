---
title: 接入 MiniMax Code
description: 让 MiniMax Code（mcode）的 Agent 检索你的 Context OS 项目：云端项目走 streamable-http 远程 MCP + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

MiniMax Code（`mcode`）在插件管理里内置 MCP Servers 配置，支持 stdio / http / streamable-http，远程服务可带自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——加 streamable-http 远程服务 + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 MiniMax Code 添加远程服务

打开插件管理入口切到 MCP Servers，新增服务（表单或 JSON 均可）：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamable-http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

配置落在本机 `~/.minimax/mcp.json`，也可直接编辑该文件。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "stdio",
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<本地密钥>"
      }
    }
  }
}
```

本地密钥由本机实例签发；细节见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进项目规则或对话上下文，Agent 即可自动携带。

## 验证

让 Agent 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- MiniMax Code 的 MCP 面板与字段名随版本调整，以 `mcode --help` 与你当前版本为准。
