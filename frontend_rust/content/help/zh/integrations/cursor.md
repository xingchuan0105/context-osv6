---
title: 接入 Cursor
description: 让 Cursor 里的 Agent 检索你的 Context OS 项目：云端项目走远程 MCP 端点 + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Cursor 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——填远程 MCP URL + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Cursor 添加远程 MCP 服务

在 Cursor 的 MCP 设置（Settings → MCP & Tools → 新建 server）中添加远程服务：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

不同版本的入口名称略有差异，以你当前版本设置为准。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，在 `mcp.json` 里加 stdio 条目：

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

本地密钥由你的本机实例签发；Jev 评判与 `llm.forward` 的凭证选项见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把参数粘贴给 Cursor，或写进项目规则 / 对话上下文，Agent 即可自动携带。

## 验证

让 Cursor 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。
