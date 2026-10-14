---
title: 接入 Trae
description: 让 Trae 里的智能体检索你的 Context OS 项目：云端项目走远程 MCP 端点 + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Trae（字节跳动 IDE）内置 MCP 客户端，支持 stdio 与 HTTP（SSE / Streamable HTTP）两类服务。按**内容在哪**选：

- **云端 API**：项目在云端——在 Trae 的 MCP 设置里加远程服务 + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Trae 添加 MCP 服务

1. IDE 或 Agent 窗口 → **设置 > MCP** → 「添加 > 手动添加」。
2. 选 HTTP 类型，URL 填 `https://app.contextlm.top/api/v1/mcp`，请求头加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）。
   若当前版本配置项不含自定义请求头，改用 stdio 桥接：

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

3. 项目内复用：在项目根目录建 `.trae/mcp.json` 写同样配置，可被团队共享。
4. 在要用的智能体里勾选 `context-os`（工具-MCP 区），未勾选的工具不会被调用。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，MCP 配置里加 stdio 条目：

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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机项目 ID）。把它写进智能体提示词或对话上下文，Agent 即可自动携带。

## 验证

让智能体调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- Trae 的 MCP 入口位置随版本调整，以你当前版本设置为准。
