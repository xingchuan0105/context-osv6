---
title: API 访问
description: 在分享中心为项目创建 API 密钥，复制 Agent Pack 交给 Cursor / Claude 等外接 Agent；密钥限单项目 index/query 权限，可随时撤销。
updated: 2026-10-13
---

每个项目可以独立创建和撤销 API 密钥。密钥用于让外接 Agent（Cursor、Claude 等）或脚本通过 MCP / REST 读写这一个项目。

## 创建密钥

1. 在项目里打开分享中心，切到「API 访问」页签。
2. 点「创建 API 密钥」：填名称，勾选权限（`index` 入库、`query` 检索问答），可选限速（每分钟请求数）与过期时间。
3. 创建后明文密钥**只显示这一次**——立即点「复制接入包」或「复制密钥」收好；关掉就再也看不到。

## Agent Pack 是什么

「复制接入包」得到一段 JSON，包含外接 Agent 所需的全部连接参数：

| 字段 | 含义 |
| --- | --- |
| `workspace_id` | 目标项目 ID，每次调用都携带 |
| `api_base` | API 的 HTTPS 源 |
| `mcp_http` | `{api_base}/api/v1/mcp`，统一 MCP 端点 |
| `api_key` | 项目密钥，以 `Authorization: Bearer` 头发送 |
| `docs_human` / `docs_agent` | 人类与 Agent 两个文档入口 |

把整段粘贴给 Cursor / Claude，或按客户端说明把 `mcp_http` + `api_key` 填进 MCP 设置即可。分客户端步骤见[集成](/integrations)。

## 密钥的边界

- 只作用于创建它的那一个项目——跨项目调用返回 `workspace_scope_mismatch`。
- 只有 `index` / `query` 两类权限；分享管理、成员、密钥本身等用户态操作密钥无权调用（`api_key_forbidden`）。
- 泄露随时可在同一页签撤销；撤销立即生效。

## 进阶：短时用户令牌

「API 访问」页签下部的 agent-token 入口可为脚本签发短时用户级令牌（默认 2 小时，5–1440 分钟可调），用于必须用户态权限的自动化场景。日常接 Agent 用项目密钥即可，不必签发。协议与错误码细节见 [Agent API 参考](/help/api-access/agents)。
