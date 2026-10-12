---
title: 接入 Claude Desktop
description: 让 Claude 检索你的 Context OS 项目：云端项目走自定义连接器 + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

按**内容在哪**选接入方式：

- **云端 API**：项目在云端、由平台 Agent 执行查询——添加远程 MCP 连接器，填 URL 与云端密钥。
- **本地 MCP**：内容留在本机——在桌面端配置里以 stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程连接器）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建项目并入库资料。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query`），点「复制接入包」拿到 `workspace_id`、`api_base`、`mcp_http` 与 `api_key`。

### 第二步：添加远程 MCP 连接器

Claude Desktop / Web 的自定义连接器（Custom Connectors）支持添加远程 MCP 服务器：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

连接器入口的名称与位置随客户端版本略有差异，以你当前版本的设置为准。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，在 Claude Desktop 的 MCP 配置（`claude_desktop_config.json`）里加 stdio 条目：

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

工具调用的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把参数粘贴进对话，或写入 `CLAUDE.md` / 项目记忆，Claude 即可在调用 `workspace.rag_query` 等工具时自动携带。

## 验证

先问「这个项目里有哪些资料？」（应触发 `workspace.list_sources`）；再问一个只有库内文档才能回答的问题，核对回答是否引用你的文档。错误码含义见 [Agent API 参考](/help/api-access/agents)的常见错误表。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。
