---
title: MCP 接入总入口
description: 统一 MCP HTTP 端点、项目工具目录、鉴权边界与调用示例——任何 MCP 客户端都从这里开始。
updated: 2026-10-13
---

Context OS 为每个项目提供统一的 MCP HTTP 端点：`POST {api_base}/api/v1/mcp`，走 JSON-RPC 2.0（`initialize` / `tools/list` / `tools/call`）。项目密钥按项目隔离，权限只有 `index`（入库）与 `query`（检索问答）两种。

## 连接参数（来自 Agent Pack）

在项目的分享中心「API 访问」页签创建密钥后，点「复制接入包」即得以下字段；把它们填进任意 MCP 客户端即可连通。

| 字段 | 含义 |
| --- | --- |
| `workspace_id` | 目标项目 ID；每次 `tools/call` 都必须携带 |
| `api_base` | API 的 HTTPS 源（`https://app.contextlm.top`） |
| `mcp_http` | `{api_base}/api/v1/mcp` |
| `api_key` | 项目密钥；以 `Authorization: Bearer <api_key>` 头发送 |
| `docs_agent` | `/help/api-access/agents`（协议事实源） |

## 项目工具目录

以下工具对项目密钥可用（权限列即所需 key 权限）：

| 工具 | 权限 | 用途 |
| --- | --- | --- |
| `workspace.rag_query` | `query` | 对库做检索问答（RAG） |
| `workspace.search_query` | `query` | 联网检索（原生工具） |
| `workspace.list_sources` | `query` | 列出库内资料 |
| `workspace.create_upload` / `complete_upload` | `index` | 文件上传入库（返回 `upload_url` 后 HTTP PUT） |
| `workspace.add_url_source` | `index` | 把 URL 加入资料 |
| `workspace.document_status` | `index` 或 `query` | 轮询解析状态直到 `completed` |

## 调用示例

检索问答一次 `tools/call` 的报文形状如下（注意 `arguments` 必须带 `workspace_id`）：

```json
{
  "jsonrpc": "2.0",
  "id": "1",
  "method": "tools/call",
  "params": {
    "name": "workspace.rag_query",
    "arguments": {
      "workspace_id": "<workspace_id>",
      "query": "总结库里已入库的文档"
    }
  }
}
```

## 边界与限制

- 密钥限定单项目：跨项目使用返回 `workspace_scope_mismatch`。
- 分享管理类工具（`share_create_link`、`share_update_settings` 等）需要用户会话；项目密钥调用会收到 `api_key_forbidden`。
- 建项目在产品界面完成；Agent 凭据不做账号级操作（返回 `workspace_key_cannot_call_org_tools`）。
- 旧路径 `POST /mcp/workspaces/{workspace_id}` 已弃用，请迁移到 `/api/v1/mcp`。

接入协议的单一事实源是 [Agent API 参考](/help/api-access/agents)；若本页与文档不一致，以文档为准。
