---
title: 本地 MCP
description: 内容留在本机、入库与检索都在本地完成的接入方式。你的 Agent 经 context-os-mcp（stdio）连本机 Context OS 实例；只有 Jev 评判与 llm.forward 可能出本机，且可自配密钥。
updated: 2026-10-14
---

**本地 MCP（Local MCP）**：内容留在本机，入库与检索都由你本机运行的 Context OS 实例完成。你的 Agent 通过 `context-os-mcp`（stdio → 本机 HTTP 网关）接入——适合数据不能上云、或希望完全自控的场景。

想让平台托管内容、由服务端 Agent 执行查询，用 [云端 API](/help/api-access) 而不是本地 MCP。

## 拓扑

```text
你的 Agent（Cursor / Claude / 其他 MCP 客户端）
   │  stdio
   ▼
context-os-mcp  ──→  POST http://127.0.0.1:18080/api/v1/mcp
                        │
                        ▼
              本机 Context OS：API + worker + PG/Redis
```

只有两类调用可能离开本机（见「Jev 与密钥」），其余 `workspace.*` 工具全部在本地闭环。

## 前置条件

1. 本机已部署并运行 Context OS 实例（API 默认监听 `127.0.0.1:18080`）。
2. 拿到 `context-os-mcp` 客户端（随仓库 `avrag-rs/bins/client` 构建，或随本地运行时提供）。`--check` 子命令可探测本机 API 与凭证就绪状态。
3. 在本机实例上创建一个项目，并为它签发**本地密钥**。

## 连接配置

在 MCP 客户端的 server 配置里加 stdio 条目（以 Cursor 的 `mcp.json` 为例）：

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

- `CONTEXT_OS_API_BASE`：本机 API 地址，默认 `http://127.0.0.1:18080`。
- `CONTEXT_OS_API_KEY`：本机实例签发的本地密钥，`index` / `query` 最小权限，作用域为单个项目。
- `CONTEXT_OS_USER_TOKEN`：可选。用户态工具（建项目、分享管理）需要它；本地密钥无权调用。

与云端 API 共用同一份 `workspace.*` 工具目录与报文形状——每次 `tools/call` 的 `arguments` 必须带 `workspace_id`。协议细节见 [Agent API 参考](/help/api-access/agents)。

## Jev 与密钥：三种自配方式

`jev.evaluate` / `jev.route` / `jev.judge` 与 `llm.forward` 由 `context-os-mcp` 在本地处理，不经过网关；它们需要外部模型凭证，按优先级解析：

| 凭证 | 走向 | 计费 |
| --- | --- | --- |
| TypeSafe 官方密钥（`TYPESAFE_API_KEY` / `JEV_API_KEY`） | 直连 `api.typesafe.ai` | 平台不经手、不计入钱包 |
| contextlm 密钥（`CONTEXT_OS_API_KEY`） | `{api_base}/api/v1/jev` 中继 | 指向云端时计入该密钥所有者的云端钱包 |
| 自带 LLM 密钥（`CONTEXT_OS_LLM_*` / `OPENAI_*`） | `llm.forward` 直连你的模型商 | 平台不经手 |

全部不配时 `jev.*` / `llm.forward` 不可用，但 `workspace.*` 本地工具不受影响。

## 分享本地内容

分享是云端能力：本机内容要对外分享，须先把资料上传到一个**云端项目**（用云端密钥调云端 `api_base` 的 `workspace.create_upload` 等工具），再在该项目生成分享链接。本地实例自己生成的链接只对能访问你机器的人可达。

## 边界与限制

- 本地密钥由你自己的实例签发与管理，与云端密钥互不通用。
- 分享、套餐额度等云端账户能力要求云端会话（`CONTEXT_OS_USER_TOKEN` 指向云端）。
- `context-os` CLI（`status` / `ingest` / `ask` / `share` 等）是同一后端的薄封装，可作脚本化备选。

接入协议的单一事实源是 [Agent API 参考](/help/api-access/agents)；若本页与其不一致，以参考页为准。
