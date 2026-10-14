---
title: 接入通义灵码
description: 让通义灵码（Lingma / Qoder）的智能体检索你的 Context OS 项目：云端项目经 mcp-remote 桥接远程端点 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

通义灵码支持 STDIO 与 SSE 两类 MCP 服务，可从魔搭 MCP 广场一键安装，也可手动配置。按**内容在哪**选：

- **云端 API**：项目在云端——加一条 STDIO 桥接条目连远程 MCP 端点。
- **本地 MCP**：内容留在本机——STDIO 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（经 mcp-remote 桥接）

灵码的 SSE 类型只填服务地址、不带自定义请求头，而云端 API 需要 `Authorization: Bearer` 鉴权，所以用 `mcp-remote` 做 STDIO 桥（需要本机有 Node/npx）：

1. 先在 Context OS 备好云端密钥：项目 → 分享中心「云端 API」页签 → 创建云端密钥 → 「复制接入包」。
2. IDE 右上角头像 → 个人设置 → 「MCP 服务」→「添加服务」→ 手动添加，粘贴：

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

3. 服务图标显示连接成功即可用；启动异常先检查 npx 是否在 PATH。
4. 对话切到**智能体模式**后再提问——插件模式下不会调用 MCP 工具。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时直接 STDIO 接入：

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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进智能体的规则或对话上下文，Agent 即可自动携带。

## 验证

让智能体调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- 灵码的 MCP 面板与字段名随版本调整，以你当前版本为准。
