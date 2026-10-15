---
title: 接入 Claude Code
description: 让 Claude Code 检索你的 Context OS 项目：云端项目走远程 MCP（HTTP transport + Bearer 云端密钥）；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-15
---

Claude Code 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——`claude mcp add` 一条命令挂远程端点。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：一条命令挂进 Claude Code

```bash
claude mcp add --transport http context-os https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

默认写 local scope（仅当前项目生效）；要所有项目都可用加 `--scope user`。

也可以写进项目根的 `.mcp.json`（适合随仓库共享给团队）：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer <api_key>" }
    }
  }
}
```

注意 `type` 必填——缺省会被当成 stdio 条目跳过并报错。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，stdio 直连：

```bash
claude mcp add context-os --env CONTEXT_OS_API_BASE=http://127.0.0.1:18080 \
  --env CONTEXT_OS_API_KEY=<本地密钥> -- context-os-mcp
```

本地密钥由你的本机实例签发；Jev 评判与 `llm.forward` 的凭证选项见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把它写进项目 `CLAUDE.md` 或对话上下文，Agent 即可自动携带。

## 验证

跑 `claude mcp list` 应显示 `context-os` 为 `✔ Connected`（`! Needs authentication` 说明 header 没生效）；再让会话调用 `workspace.list_sources`，然后问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。
