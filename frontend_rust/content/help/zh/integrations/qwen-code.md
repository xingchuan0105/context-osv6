---
title: 接入 Qwen Code
description: 让 Qwen Code 检索你的 Context OS 项目：云端项目走 http 远程 MCP + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Qwen Code（阿里开源编码 CLI）支持 stdio / sse / http 三种 MCP 传输，`settings.json` 里 `mcpServers` 配置，远程服务可带自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——`qwen mcp add` 一条命令加远程服务。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Qwen Code 添加远程服务

一条命令（默认写入 user 作用域的 `settings.json`）：

```sh
qwen mcp add context-os --transport http https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

等价的 `settings.json` 写法（`mcpServers` 下）：

```json
{
  "context-os": {
    "httpUrl": "https://app.contextlm.top/api/v1/mcp",
    "headers": {
      "Authorization": "Bearer <api_key>"
    }
  }
}
```

项目内复用时把同样内容写进项目根的 `.qwen/settings.json`。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```sh
qwen mcp add context-os --transport stdio -- context-os-mcp
```

环境变量 `CONTEXT_OS_API_BASE`（默认 `http://127.0.0.1:18080`）与 `CONTEXT_OS_API_KEY`（本机密钥）用 `-e KEY=value` 传入或写进 `env` 字段。

## 让 Agent 每次调用带上 workspace_id

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进项目根的 `QWEN.md` 或对话上下文，Agent 即可自动携带。

## 验证

让 Qwen Code 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- Qwen Code 的命令与配置字段随版本调整，以 `qwen mcp --help` 当前输出为准。
