---
title: 接入 DeepSeek Harness
description: 让 DeepSeek Harness（dsh）的 Agent 检索你的 Context OS 项目：云端项目经 cordis.yml 插件条目走 streamable-http + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

DeepSeek Harness（`dsh`，开发者预览版）基于 Cordis 插件系统，外部 MCP 服务经 `@deepseek-ai/dsh-mcp-client` 插件接入，支持 stdio 与 streamable-http（可带 `headers`）。按**内容在哪**选：

- **云端 API**：项目在云端——cordis.yml 里加一个 streamable-http 插件实例 + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 cordis.yml 加 MCP 客户端插件

一个插件实例对应一个 MCP 服务器，在 `cordis.yml`（或 preset patch）里加：

```yaml
- id: mcp-context-os
  name: '@deepseek-ai/dsh-mcp-client'
  config:
    serverName: context-os
    transport: streamable-http
    url: https://app.contextlm.top/api/v1/mcp
    headers:
      Authorization: 'Bearer <api_key>'
```

接入后工具以 `mcp__context-os__<tool>` 命名空间并入工具表；重名改名规则、重连与超时字段见 DeepSeek Harness 的 MCP 集成文档。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，用 stdio 传输起 `context-os-mcp`：

```yaml
- id: mcp-context-os
  name: '@deepseek-ai/dsh-mcp-client'
  config:
    serverName: context-os
    transport: stdio
    command: context-os-mcp
    env:
      CONTEXT_OS_API_BASE: 'http://127.0.0.1:18080'
      CONTEXT_OS_API_KEY: '<本地密钥>'
```

本地密钥由本机实例签发；细节见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进 preset 的指令或对话上下文，Agent 即可自动携带。

## 验证

让 Agent 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- DeepSeek Harness 处于开发者预览期，插件名与配置字段以 `deepseek-ai/deepseek-harness` 仓库当前版本为准。
