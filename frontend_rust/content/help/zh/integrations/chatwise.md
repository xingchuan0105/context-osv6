---
title: 接入 ChatWise
description: 让 ChatWise 里的助手检索你的 Context OS 项目：云端项目走远程 MCP 服务 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

ChatWise 支持连接远程与本地 MCP 服务。按**内容在哪**选：

- **云端 API**：项目在云端——添加远程 MCP 服务 + 云端密钥请求头。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程服务）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 ChatWise 添加远程服务

在 ChatWise 设置中新增 MCP 服务（remote/streamable HTTP 类型）：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

若当前版本不支持自定义请求头，改用 stdio 桥接：

```json
{
  "mcpServers": {
    "context-os": {
      "command": "npx",
      "args": [
        "-y", "mcp-remote",
        "https://app.contextlm.top/api/v1/mcp",
        "--header", "Authorization:Bearer ${CONTEXT_OS_API_KEY}"
      ],
      "env": {
        "CONTEXT_OS_API_KEY": "<云端密钥>"
      }
    }
  }
}
```

ChatWise 界面为英文，入口名称以你当前版本为准。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```json
{
  "mcpServers": {
    "context-os": {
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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进助手的系统提示或对话上下文，Agent 即可自动携带。

## 验证

让助手调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- ChatWise 的 MCP 配置位置随版本调整，以你当前版本为准。
