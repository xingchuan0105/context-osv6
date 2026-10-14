---
title: 接入 WorkBuddy
description: 让腾讯 WorkBuddy 的 Agent 检索你的 Context OS 项目：云端项目经 mcp-remote 桥接远程端点 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

WorkBuddy（腾讯云 CodeBuddy 系办公 Agent）在界面内置 MCP 配置，支持用户级与项目级两级配置文件。按**内容在哪**选：

- **云端 API**：项目在云端——加一条 stdio 桥接条目连远程 MCP 端点。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（经 mcp-remote 桥接）

WorkBuddy 的 MCP 配置是 `command` 型条目；连接云端远程端点用 `mcp-remote` 做 stdio 桥（需要本机有 Node/npx）：

1. 先在 Context OS 备好云端密钥：项目 → 分享中心「云端 API」页签 → 创建云端密钥 → 「复制接入包」。
2. WorkBuddy 侧边栏「插件」→ 右上角「MCP 服务器」→「配置 MCP」，粘贴：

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

3. 保存后看 MCP Server 状态为绿色即连通；红色检查密钥与 npx 环境。

配置级别：跨项目常用写用户级 `~/.workbuddy/mcp.json`；仅当前项目用写 `<项目目录>/.workbuddy/mcp.json`。

## 路径 B：本机内容（本地 MCP）

本机运行 Context OS 实例时直接 stdio 接入，无需桥：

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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进 Agent 的技能/规则配置或对话上下文，Agent 即可自动携带。

## 验证

让 WorkBuddy 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- WorkBuddy 的 MCP 面板与配置结构随版本调整，以你当前版本为准。
