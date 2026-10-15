# 发现面内容审阅稿（zh 正文汇总）

**日期**: 2026-10-15 · 全部已上线；每页另有 en 版与 `.md` twin（URL 后加 .md 可直接读纯文本）


---

## `/integrations/mcp`（线上：https://app.contextlm.top/integrations/mcp）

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

---

## `/integrations/claude-code`（线上：https://app.contextlm.top/integrations/claude-code）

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

---

## `/integrations/cursor`（线上：https://app.contextlm.top/integrations/cursor）

---
title: 接入 Cursor
description: 让 Cursor 里的 Agent 检索你的 Context OS 项目：云端项目走远程 MCP 端点 + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Cursor 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——填远程 MCP URL + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Cursor 添加远程 MCP 服务

在 Cursor 的 MCP 设置（Settings → MCP & Tools → 新建 server）中添加远程服务：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

不同版本的入口名称略有差异，以你当前版本设置为准。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，在 `mcp.json` 里加 stdio 条目：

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

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把参数粘贴给 Cursor，或写进项目规则 / 对话上下文，Agent 即可自动携带。

## 验证

让 Cursor 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。

---

## `/integrations/windsurf`（线上：https://app.contextlm.top/integrations/windsurf）

---
title: 接入 Windsurf
description: 让 Windsurf Cascade 检索你的 Context OS 项目：云端项目在 mcp_config.json 里配 serverUrl + Bearer 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-15
---

Windsurf 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——`mcp_config.json` 加一条远程 server。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：编辑 MCP 配置

Cascade 面板 → MCP 图标 → 打开原始配置（`~/.codeium/windsurf/mcp_config.json`），加入：

```json
{
  "mcpServers": {
    "context-os": {
      "serverUrl": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer ${env:CONTEXT_OS_API_KEY}" }
    }
  }
}
```

两个要点：

- 字段名是 **`serverUrl`** 不是 `url`——从别的客户端抄来的条目带 `url` 会连不上。
- 支持 `${env:VAR}` 插值：把 `CONTEXT_OS_API_KEY` 写进环境变量，密钥不落配置文件；也可以直接写 `Bearer <api_key>`。

保存后回 Cascade 的 MCP 面板启用该 server。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，同一文件里加 stdio 条目：

```json
{
  "mcpServers": {
    "context-os-local": {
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

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把它写进 Cascade 的 rules / memories 或对话上下文，Agent 即可自动携带。

## 验证

让 Cascade 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。

---

## `/integrations/cline`（线上：https://app.contextlm.top/integrations/cline）

---
title: 接入 Cline
description: 让 Cline（VS Code 扩展 / CLI）检索你的 Context OS 项目：云端项目配 streamableHttp 远程 server + Bearer 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-15
---

Cline 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——远程 server 一条 JSON。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：添加远程 server

界面方式：Cline 面板 → MCP Servers 图标 → **Remote Servers** 页签 → 填名称与 `https://app.contextlm.top/api/v1/mcp`，传输选 **Streamable HTTP** → Add Server，再补 Authorization 头。

或直接编辑 `cline_mcp_settings.json`（面板里「Configure MCP Servers」打开；CLI 在 `~/.cline/data/settings/`）：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamableHttp",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer <api_key>" },
      "disabled": false,
      "autoApprove": []
    }
  }
}
```

要点：`"type"` 必须是**驼峰 `streamableHttp`**——省略或写成 `streamable-http` 会静默回退到 SSE 传输，报 405 连不上。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，同一文件里加 stdio 条目（有 `command` 即按 stdio 处理）：

```json
{
  "mcpServers": {
    "context-os-local": {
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

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把它写进 `.clinerules` 或对话上下文，Agent 即可自动携带。

## 验证

让 Cline 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。

---

## `/integrations/codex-cli`（线上：https://app.contextlm.top/integrations/codex-cli）

---
title: 接入 Codex CLI
description: 让 OpenAI Codex 检索你的 Context OS 项目：云端项目在 config.toml 里配 url + bearer_token_env_var 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-15
---

Codex 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——`config.toml` 加一个 streamable HTTP server。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：写进 config.toml

编辑 `~/.codex/config.toml`（或受信任项目根的 `.codex/config.toml`）：

```toml
[mcp_servers.context-os]
url = "https://app.contextlm.top/api/v1/mcp"
bearer_token_env_var = "CONTEXT_OS_API_KEY"
```

然后在 shell 环境里设 `export CONTEXT_OS_API_KEY=<api_key>`——**密钥读环境变量，不落配置文件**，这是 Codex 推荐的凭证姿势（同配置在 ChatGPT 桌面端与 IDE 扩展间共享）。命令行等价写法：`codex mcp add context-os --url https://app.contextlm.top/api/v1/mcp --bearer-token-env-var CONTEXT_OS_API_KEY`。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，config.toml 里加 stdio 条目：

```toml
[mcp_servers.context-os-local]
command = "context-os-mcp"
env = { "CONTEXT_OS_API_BASE" = "http://127.0.0.1:18080", "CONTEXT_OS_API_KEY" = "<本地密钥>" }
```

本地密钥由你的本机实例签发；Jev 评判与 `llm.forward` 的凭证选项见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把它写进 `AGENTS.md` 或对话上下文，Agent 即可自动携带。

## 验证

让 Codex 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。

---

## `/integrations/gemini-cli`（线上：https://app.contextlm.top/integrations/gemini-cli）

---
title: 接入 Gemini CLI
description: 让 Gemini CLI 检索你的 Context OS 项目：云端项目在 settings.json 里配 httpUrl + Bearer 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-15
---

Gemini CLI 支持两种接入，按**内容在哪**选：

- **云端 API**：项目在云端、由平台 Agent 执行查询——`settings.json` 的 `mcpServers` 加一条。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp` 连本机实例。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

免费注册并登录 `app.contextlm.top`，创建一个项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥（默认含 `index` 与 `query` 权限），点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：编辑 settings.json

编辑 `~/.gemini/settings.json`：

```json
{
  "mcpServers": {
    "context-os": {
      "httpUrl": "https://app.contextlm.top/api/v1/mcp",
      "headers": { "Authorization": "Bearer <api_key>" }
    }
  }
}
```

要点：字段是 **`httpUrl`**（流式 HTTP）；`url` 在 Gemini CLI 里指 SSE 端点，不要混用。改完重启会话生效。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，同一文件里加 stdio 条目：

```json
{
  "mcpServers": {
    "context-os-local": {
      "command": "context-os-mcp",
      "env": {
        "CONTEXT_OS_API_BASE": "http://127.0.0.1:18080",
        "CONTEXT_OS_API_KEY": "<本地密钥>"
      }
    }
  }
}
```

`env` 值支持 `${VAR}` 插值，密钥可以走环境变量。本地密钥由你的本机实例签发；Jev 评判与 `llm.forward` 的凭证选项见[本地 MCP](/integrations/mcp)。

## 让 Agent 每次调用带上 workspace_id

两种路径下 `tools/call` 的 `arguments` 都必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机实例上的项目 ID）。把它写进 `GEMINI.md` 或对话上下文，Agent 即可自动携带。

## 验证

会话里跑 `/mcp list` 应看到 `context-os` 及其工具；再让它调用 `workspace.list_sources`，然后问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。若出现 `api_key_forbidden` 或 `workspace_scope_mismatch`，对照 [Agent API 参考](/help/api-access/agents)的常见错误表排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享与密钥管理等用户会话工具对密钥不可用。
- 免费档即可完成本页全流程；套餐档位影响的是可分享名额，不影响接入本身。

---

## `/integrations/claude-desktop`（线上：https://app.contextlm.top/integrations/claude-desktop）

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

---

## `/integrations/trae`（线上：https://app.contextlm.top/integrations/trae）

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

---

## `/integrations/workbuddy`（线上：https://app.contextlm.top/integrations/workbuddy）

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

---

## `/integrations/cherry-studio`（线上：https://app.contextlm.top/integrations/cherry-studio）

---
title: 接入 Cherry Studio
description: 让 Cherry Studio 的助手检索你的 Context OS 项目：云端项目走 streamable HTTP 远程服务 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

Cherry Studio 原生支持 MCP，提供 STDIO / SSE / streamableHTTP 三种服务类型。按**内容在哪**选：

- **云端 API**：项目在云端——加 streamableHTTP 远程服务 + 云端密钥请求头。
- **本地 MCP**：内容留在本机——STDIO 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程服务）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Cherry Studio 添加远程服务

1. 设置 → 「MCP 服务器」→「添加服务器」。
2. 类型选 **streamableHTTP**，服务地址填 `https://app.contextlm.top/api/v1/mcp`，请求头加 `Authorization: Bearer <api_key>`。
   界面也可以直接「编辑 MCP 配置」写 JSON：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamableHttp",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

3. 回到对话，在输入区下方启用 `context-os`，并选一个支持 MCP 工具调用的模型——模型不支持工具调用时服务不会生效。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，添加 STDIO 服务：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "stdio",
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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进助手的提示词或对话上下文，Agent 即可自动携带。

## 验证

让助手调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- Cherry Studio 的 MCP 配置字段名随版本调整，以你当前版本为准。

---

## `/integrations/chatwise`（线上：https://app.contextlm.top/integrations/chatwise）

---
title: 接入 ChatWise
description: 让 ChatWise 里的助手检索你的 Context OS 项目：云端项目走远程 MCP 服务 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

ChatWise 支持连接远程与本地 MCP 服务。按**内容在哪**选：

- **云端 API**：项目在云端——添加远程 MCP 服务 + 云端密钥请求头。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程服务）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 ChatWise 添加远程服务

在 ChatWise 设置中新增 MCP 服务（remote/streamable HTTP 类型）：

- **URL** 填 `https://app.contextlm.top/api/v1/mcp`
- **请求头**加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）

若当前版本不支持自定义请求头，改用 stdio 桥接：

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

ChatWise 界面为英文，入口名称以你当前版本为准。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进助手的系统提示或对话上下文，Agent 即可自动携带。

## 验证

让助手调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- ChatWise 的 MCP 配置位置随版本调整，以你当前版本为准。

---

## `/integrations/lingma`（线上：https://app.contextlm.top/integrations/lingma）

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

---

## `/integrations/kimi-code`（线上：https://app.contextlm.top/integrations/kimi-code）

---
title: 接入 Kimi Code
description: 让 Kimi Code CLI 检索你的 Context OS 项目：云端项目走 HTTP 远程 MCP + 云端密钥；本地内容走 context-os-mcp（stdio）连本机实例。
updated: 2026-10-14
---

Kimi Code（Moonshot 终端 Agent）是完整 MCP 客户端，支持 stdio / HTTP / SSE，HTTP 服务可带自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——`kimi mcp add` 一条命令加远程服务。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 Kimi Code 添加远程服务

一条命令（默认写入 `~/.kimi/mcp.json`）：

```sh
kimi mcp add --transport http context-os https://app.contextlm.top/api/v1/mcp \
  --header "Authorization: Bearer <api_key>"
```

也可以在 TUI 里运行 `/mcp-config` 交互式添加；加完用 `/mcp` 查看连接状态。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```sh
kimi mcp add --transport stdio context-os -- context-os-mcp
```

环境变量 `CONTEXT_OS_API_BASE`（本机实例地址，默认 `http://127.0.0.1:18080`）与 `CONTEXT_OS_API_KEY`（本机密钥）随客户端环境传入，或写进 `~/.kimi/mcp.json` 的 `env` 字段。

## 让 Agent 每次调用带上 workspace_id

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里；本地是本机项目 ID）。把它写进项目内的 `AGENTS.md` 或对话上下文，Agent 即可自动携带。

## 验证

让 Kimi 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题，检查引用是否指向你的文档。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- Kimi Code 的命令与配置文件结构随版本调整，以 `kimi mcp --help` 当前输出为准。

---

## `/integrations/minimax-code`（线上：https://app.contextlm.top/integrations/minimax-code）

---
title: 接入 MiniMax Code
description: 让 MiniMax Code（mcode）的 Agent 检索你的 Context OS 项目：云端项目走 streamable-http 远程 MCP + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

MiniMax Code（`mcode`）在插件管理里内置 MCP Servers 配置，支持 stdio / http / streamable-http，远程服务可带自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——加 streamable-http 远程服务 + 云端密钥。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 MiniMax Code 添加远程服务

打开插件管理入口切到 MCP Servers，新增服务（表单或 JSON 均可）：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "streamable-http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

配置落在本机 `~/.minimax/mcp.json`，也可直接编辑该文件。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "stdio",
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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进项目规则或对话上下文，Agent 即可自动携带。

## 验证

让 Agent 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- MiniMax Code 的 MCP 面板与字段名随版本调整，以 `mcode --help` 与你当前版本为准。

---

## `/integrations/qwen-code`（线上：https://app.contextlm.top/integrations/qwen-code）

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

---

## `/integrations/zcode`（线上：https://app.contextlm.top/integrations/zcode）

---
title: 接入 ZCode
description: 让 ZCode（智谱 Z.ai 系 IDE）的 Agent 检索你的 Context OS 项目：云端项目走远程 MCP 服务 + 云端密钥；本地内容走 context-os-mcp（stdio）。
updated: 2026-10-14
---

ZCode 在设置里统一管理 MCP 服务（表单或 JSON 两种写法），支持自定义请求头。按**内容在哪**选：

- **云端 API**：项目在云端——加远程服务 + 云端密钥请求头。
- **本地 MCP**：内容留在本机——stdio 启动 `context-os-mcp`。详见[本地 MCP](/integrations/mcp)。

## 路径 A：云端项目（远程 MCP）

### 第一步：准备一个云端密钥

登录 `app.contextlm.top`，创建项目并上传文件或粘贴 URL 完成入库。在项目里打开分享中心「云端 API」页签，创建云端密钥，点「复制接入包」。包里有 `workspace_id`、`api_base`、`mcp_http` 和 `api_key` 四个关键值。

### 第二步：在 ZCode 添加远程服务

1. 设置 → 「MCP 服务器」→「添加 MCP 服务器」。
2. 类型选 HTTP，URL 填 `https://app.contextlm.top/api/v1/mcp`，`headers` 加 `Authorization: Bearer <api_key>`（值来自 Agent Pack）。切到 JSON 写法时：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "http",
      "url": "https://app.contextlm.top/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer <api_key>"
      }
    }
  }
}
```

3. 保存并启用；在列表里看连接状态。ZCode 会按作用域分组管理配置，只在当前项目用时选项目作用域，避免污染其它工程。

## 路径 B：本机内容（本地 MCP）

本机已运行 Context OS 实例时，加 stdio 服务：

```json
{
  "mcpServers": {
    "context-os": {
      "type": "stdio",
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

`tools/call` 的 `arguments` 必须带 `workspace_id`（云端在 Agent Pack 里）。把它写进项目规则文件或对话上下文，Agent 即可自动携带。

## 验证

让 ZCode Agent 调用 `workspace.list_sources` 列出资料；再问一个只有库内文档才能回答的问题。出现 `api_key_forbidden` 或 `workspace_scope_mismatch` 时对照 [Agent API 参考](/help/api-access/agents)排查。

## 边界与限制

- 云端密钥只有单项目的 `index` / `query` 权限；分享管理等用户态操作密钥无权调用。
- ZCode 的 MCP 面板与作用域规则随版本调整，以你当前版本为准。

---

## `/integrations/deepseek-harness`（线上：https://app.contextlm.top/integrations/deepseek-harness）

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

---

## `/compare/ima`（线上：https://app.contextlm.top/compare/ima）

---
title: Context OS 与腾讯 ima
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。ima 是腾讯系个人知识库产品（有官方 OpenAPI），Context OS 强调项目边界、访客免登录问答与双轨 Agent 接入。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 ima 官方文档当前表述为准。

## 一句话定位

- **ima（腾讯）**：个人知识库 + 笔记 + AI 问答，腾讯生态内分发（App / 小程序），有官方 OpenAPI。
- **Context OS**：以「项目」为单位的可检索知识库，对外分享问答与双轨 Agent 接入是一等能力。

## 固定维度对照

| 维度 | ima | Context OS |
| --- | --- | --- |
| 核心对象 | 知识库 + 笔记 | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 文件/网页/微信文章入库，库内问答 | 上传文件或 URL；回答带出处证据 |
| 对外分享 | 知识库可分享/订阅，消费在 ima App 或小程序内 | 库级分享链接：访客浏览器打开即可免登录问答，费用由所有者承担 |
| 外接 Agent | 官方 OpenAPI（`ima.qq.com/agent-interface` 签发 Client ID/Key）；社区 MCP 封装可用 | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP 双轨，官方一等面 |
| 计费模型 | 订阅/容量档（腾讯生态） | 套餐（分享名额）与钱包（平台模型用量）分离 |
| 数据归属 | 云端（腾讯） | 云端项目或本机实例（本地 MCP 轨内容不出本机） |

## Context OS 的适用点

- 访客**不装 App、不登录**就能对公开知识库提问——ima 的分享消费在其生态客户端内完成。
- 同一个库既给人用也给 agent 用，且 agent 走官方协议面（MCP/JSON-RPC），项目密钥即最小权限。
- 需要内容留本机时走本地 MCP 轨；ima 无本机形态。

## 什么时候 ima 更合适

- 个人资料收集 + 问答，腾讯/微信生态内的分发与订阅关系。
- 已有 ima OpenAPI 接入，仅需读库与笔记管理。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)

---

## `/compare/notebooklm`（线上：https://app.contextlm.top/compare/notebooklm）

---
title: Context OS 与 NotebookLM
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。NotebookLM 是围绕笔记本的资料研读助手，Context OS 是可分享、可被外接 Agent 检索的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 Google 官方文档当前表述为准。

## 一句话定位

- **NotebookLM**：围绕单个笔记本的资料研读助手（来源、笔记、音频概览）。
- **Context OS**：以「项目」为单位的可检索知识库，强调对外分享问答与外接 Agent 接入。

## 固定维度对照

| 维度 | NotebookLM | Context OS |
| --- | --- | --- |
| 核心对象 | 笔记本（sources + notes + 生成物） | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 上传/Google 云盘来源，问答限定笔记本内 | 上传文件或 URL；回答带出处证据 |
| 对外分享 | 可发布公开笔记本；访客查看与提问**需要 Google 账号登录**（消费账号限定；Workspace/教育版受限） | 库级分享链接：访客免登录问答，费用由所有者承担，套餐控制分享名额 |
| 外接 Agent | 无公开 API / MCP（第三方库均为 cookie 逆向，非官方面） | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP 双轨 |
| 计费模型 | 免费 + 订阅加量（Google 生态内） | 套餐（分享名额）与钱包（平台模型用量）分离 |

## Context OS 的适用点

- 访客不登录就能提问的公开知识库——NotebookLM 公开笔记本仍要求访客登录 Google 账号。
- Agent 需要以**官方支持的协议面**接入（标准 MCP / JSON-RPC），而不是逆向 cookie 会话。
- 知识库要对内部成员与外部访客采用同一套项目边界与配额语义。

## 什么时候 NotebookLM 更合适

- 研读场景为主：围绕几份资料做笔记、摘要、音频概览，且不对外分享。
- 全在 Google 生态内（云盘来源、账号体系统一）。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)

---

## `/compare/notion-ai`（线上：https://app.contextlm.top/compare/notion-ai）

---
title: Context OS 与 Notion AI
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。Notion 是文档协作平台加内嵌 AI，Context OS 是可分享、可被外接 Agent 检索的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；竞品能力以 Notion 官方文档当前表述为准。

## 一句话定位

- **Notion AI**：文档协作平台（页面/数据库/Wiki）上的内嵌 AI，服务写作与整理流。
- **Context OS**：以「项目」为单位的可检索知识库，强调对外分享问答与外接 Agent 接入。

## 固定维度对照

| 维度 | Notion AI | Context OS |
| --- | --- | --- |
| 核心对象 | 页面 / 数据库 / Wiki，AI 为文档内能力 | 项目：资料、问答、分享、密钥都挂在项目上 |
| 入库与问答 | 在已有文档/库上问答与写作 | 上传文件或 URL 成资料源，回答带出处证据 |
| 对外分享 | 公开页面为静态发布；协作以成员/访客账号为单位 | 库级分享链接：访客免登录问答，费用由所有者承担，套餐控制分享名额 |
| 外接 Agent | 官方 hosted MCP（`mcp.notion.com`，OAuth），操作页面/数据库对象 | 云端 API（项目密钥 + `/api/v1/mcp` JSON-RPC）与本地 MCP 双轨，工具面为项目检索/入库/分享 |
| 计费模型 | 席位订阅，AI 能力随套餐档 | 套餐（分享名额）与钱包（平台模型用量）分离 |

## Context OS 的适用点

- 需要**把知识库直接暴露给匿名访客提问**（公开分享链接，访客不注册、不问主人付费）。
- 需要**外接 Agent 按项目边界读写知识库**（上传编排、`rag_query` 检索），而非让 agent 操作文档编辑器。
- 知识需要本地化保存、Agent 走本机 MCP 的场景（本地 MCP 轨）。

## 什么时候 Notion 更合适

- 主需求是文档协作、Wiki、项目管理，AI 是辅助写作。
- 团队已在 Notion 深度沉淀，知识形态以页面/数据库为主。
- 需要官方 MCP 操作页面与数据库对象（移动块、改数据库行）——这不是 Context OS 的能力面。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)

---

## `/compare/obsidian-ai`（线上：https://app.contextlm.top/compare/obsidian-ai）

---
title: Context OS 与 Obsidian + AI 插件
description: 按固定维度对照：核心对象、入库问答、对外分享、外接 Agent、计费模型。Obsidian 是本地 Markdown 库加社区 AI 插件，Context OS 是可直接对外分享问答、官方双轨 Agent 接入的项目知识库。
updated: 2026-10-14
---

下表只写可核验项；插件能力以各社区插件当前文档为准。

## 一句话定位

- **Obsidian + AI 插件**：本地 Markdown 库，AI 能力来自社区插件（如 Copilot for Obsidian、Smart Connections）。
- **Context OS**：以「项目」为单位的可检索知识库，云端可分享、本机可运行，Agent 接入为官方能力。

## 固定维度对照

| 维度 | Obsidian + AI 插件 | Context OS |
| --- | --- | --- |
| 核心对象 | 本地 Markdown 文件与双链 | 项目：资料、问答、分享、密钥挂在项目上 |
| 入库与问答 | 插件内 Vault QA（embedding 检索）或文件检索 | 上传文件或 URL 成资料源；回答带出处证据（Jev 编译式检索，见[检索范式对比](/compare/retrieval-paradigms)） |
| 对外分享 | 官方 Publish（付费静态发布）或手工导出；无内置访客问答面 | 库级分享链接：访客免登录问答，费用由所有者承担 |
| 外接 Agent | 社区插件级 MCP（如 vault MCP server）；无一等官方面 | 云端 API（项目密钥 + `/api/v1/mcp`）与本地 MCP（`context-os-mcp` stdio）官方双轨 |
| 计费模型 | 插件自带 LLM 密钥自费；Publish 订阅另计 | 套餐（分享名额）与钱包（平台模型用量）分离 |
| 数据归属 | 本机文件（用户全权） | 云端项目，或本机实例经本地 MCP（内容不出本机） |

## Context OS 的适用点

- 需要把知识库变成**任何人点开就能问**的公开面——Obsidian Publish 发布的是静态内容，没有访客问答。
- Agent 接入要**官方维护的协议面**而非社区插件拼图。
- 既要本地内容不外流（本地 MCP），又要云端可分享（云端 API）的双轨。

## 什么时候 Obsidian 更合适

- 一切以本机 Markdown 为准、要自己掌控每个字节。
- 笔记写作与双链网络是主场景，插件生态可自由拼装。
- 不需要对外问答面与托管检索。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 自己接入跑通：[Agent 快速接入](/help/api-access/agent-quickstart)

## 相关

- [选型对比（类目级）](/help/compare) · [对比索引](/compare) · [定价](/pricing)

---

## `/compare/retrieval-paradigms`（线上：https://app.contextlm.top/compare/retrieval-paradigms）

---
title: 检索范式对比：向量 / 图谱 / PageIndex / Jev 编译式
description: 四种检索范式的底物、判定方式、失败语义与成本结构对照——Context OS 采用 Jev 编译式检索：入库时把每段内容编译成可读的分面坐标，查询期路由导航而非相似度召回。
updated: 2026-10-14
---

本页对照四种检索范式，对象是「检索机制」而非具体产品。Context OS 当前产品内嵌的是第四种——Jev 编译式检索（规格见产品内检索设计），本页说明它与前三类的实际差异与各自边界。

## 一句话区分

| 范式 | 检索底物 | 查询时的判定 |
| --- | --- | --- |
| 向量检索 | 每段内容的 embedding 向量 | 与问题向量的相似度近邻 |
| 知识图谱检索 | 实体—关系图（常叠加社区摘要） | 图遍历 + 模型沿关系综合 |
| PageIndex 式 | 文档树形目录索引 | 模型沿树逐层推理导航 |
| **Jev 编译式** | 每段内容的**分面判定分布**（编译期产出） | 问题路由到分面坐标 → 软匹配 → 证据台账 |

## 维度对照

| 维度 | 向量检索 | 知识图谱 | PageIndex 式 | Jev 编译式 |
| --- | --- | --- | --- | --- |
| 入库成本 | 低：一次 embedding | 高：实体/关系抽取与图构建 | 中：目录树构建 | 中高：每段一次判定调用，产出固定维度全分布 |
| 判定显式性 | 隐式：相似度分数不可读 | 半显式：关系可读、综合靠模型 | 显式在路径：可解释「为什么翻到这一节」 | **显式在判定**：每段每个分面标签都有判定概率，可审计 |
| 查询期成本 | 低：一次近似近邻 | 高：多跳遍历 + 大上下文综合 | 高：逐层模型推理 | 低：路由一次判定 + 词法/分面软匹配 |
| 失败形态 | **静默**：召回近似但不命中时无报错 | 构建不全即漏链 | 导航走错分支可能静默 | **显式**：编译失败即不就绪，不降级为「将就的可用」 |
| 变更代价 | 重嵌入该段 | 局部图更新，一致性难维护 | 树局部更新 | 重编译该段的分面 |
| 可解释给终端用户 | 弱（距离值无语义） | 中（关系链可读） | 中（路径可读） | 强（分面标签是给人读的判定） |

## Jev 编译式具体怎么工作（本产品）

1. **编译期**：文档切块后，每段做一次 Jev 判定——对固定分面轴（主体/领域/形式/时间等）的全部标签产出判定概率，存为分面分布；BM25 词法索引并行建立。任何一步编译失败，文档不进入「就绪」，不存在「只有词法索引的将就版本」。
2. **运行期**：问题先经一次路由判定定位到分面坐标；候选集按软匹配评分（各轴判定概率加权，不做硬交集）；随后可弹性重排；回答携带证据台账，可溯源到具体文档段。
3. **边界诚实列出**：编译期有判定调用成本；语料更新需要重编译；它优化的是「读完问题能给出处」的问答检索，不是任意形态的相关性实验平台。

## 怎么选

- 要的是**低成本近似召回**、语料极大且容忍静默不命中：向量检索够用且便宜。
- 问题本质是**多实体关系推理**（谁和谁什么关系、全局脉络）：知识图谱更贴。
- 文档结构强、希望**像人翻目录一样**逐层定位：PageIndex 式合适。
- 要的是**可审计的问答检索**——每段内容在入库时被编译成可读坐标，回答必须落到证据台账：这是 Context OS 的选择。它牺牲了「随便丢进去就能模糊命中」的便利，换「命中与否都有显式判定可查」。

## 相关

- [选型对比（产品类目级）](/help/compare) · [Agent API 参考](/help/api-access/agents) · [快速接入 Agent](/help/api-access/agent-quickstart)

---

## `/scenarios/agent-kb`（线上：https://app.contextlm.top/scenarios/agent-kb）

---
title: 场景：给 Agent 接入的可检索知识库
description: 把项目文档/代码库说明收成项目，外接 Agent 经云端 API 或本地 MCP 直接检索；项目密钥即最小权限边界。
updated: 2026-10-14
---

## 场景

Cursor / Claude / 各模型厂 harness 里的 agent 要读你的一份知识库——项目文档、内部规范、接口说明——又不想把整库塞进上下文，更不想把内容散到第三方。

## 方案（对应真实能力）

1. 建项目并入库资料源（上传或 URL）。
2. 在分享中心「云端 API」页签签**云端密钥**（`index`/`query` 权限），复制 **Agent Pack**。
3. Agent 端接入：支持远程 MCP 的客户端直连 `/api/v1/mcp`（Streamable HTTP + Bearer）；不支持的走 `npx mcp-remote` 桥接。各客户端逐页步骤见 [集成索引](/integrations)。
4. Agent 调用 `workspace.rag_query` 检索，回答带出处；上传编排走 `create_upload` → `complete_upload` → `document_status`。
5. 内容需留本机时改用**本地 MCP**轨：本机实例 `context-os-mcp`（stdio），密钥为本机签发；分享与对外问答仍是云端能力，需先上传云端项目。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)
- 工程实践深库（285 份语料）：[大库现场检索](https://app.contextlm.top/shared/kb/db5ce973-a03c-4049-84f1-94900051156a)——agent 面最值得验的库规模
- 发现端点：`GET /api/v1/mcp/manifest`（匿名可读的工具目录与凭证范围）

## 适合与否

- **适合**：agent 要稳定读写一份边界清晰的知识库；要给访客/agent 同一库两种入口。
- **不适合**：要 agent 操作文档编辑器对象（页面/数据库行）——那是 Notion 类工具的面。

## 相关

- [Agent 快速接入](/help/api-access/agent-quickstart) · [Agent API 参考](/help/api-access/agents) · [本地 MCP](/integrations/mcp) · [对比索引](/compare)

---

## `/scenarios/paper-library`（线上：https://app.contextlm.top/scenarios/paper-library）

---
title: 场景：论文/文献库问答
description: 把一批论文或文献收成项目，自己和访客都能直接提问；回答带出处证据，可给外接 Agent 复用同一库。
updated: 2026-10-14
---

## 场景

一批 PDF 论文、行业报告或文献散落各处，需要：自己快速问、同事/读者不注册就能问、外接 Agent 也能按同一库检索。

## 方案（对应真实能力）

1. 建一个「项目」，把 PDF 逐篇上传（或 `workspace.add_url_source` 加在线版 URL）。
2. 等资料入库完成（`document_status` → `completed`；本产品为编译式检索，入库即完成分面编译）。
3. 自己问答：项目内 `rag_query`，回答带证据台账、可溯源到具体文档段。
4. 对外分享：开库级分享链接，访客打开即可免登录提问；费用由所有者承担，套餐决定可分享名额。
5. 给 Agent：项目密钥 + Agent Pack，`/api/v1/mcp` 上同一套 `workspace.*` 工具，详见 [Agent 快速接入](/help/api-access/agent-quickstart)。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## 适合与否

- **适合**：文献问答要落到具体出处；对外只读问答不想发账号；Agent 与人用同一库。
- **不适合**：需要全文级细粒度批注、协同写作流——那是文档工具的主场。

## 相关

- [项目与上传](/help/projects/upload) · [对外分享的计费模型](/help/sharing/owner-pays) · [云端 API](/help/api-access)

---

## `/scenarios/public-kb-qa`（线上：https://app.contextlm.top/scenarios/public-kb-qa）

---
title: 场景：对外公开知识库问答
description: 把产品手册、FAQ、规范文档收成项目并开公开分享，访客免登录直接提问；所有者付费、配额可控。
updated: 2026-10-14
---

## 场景

要给外部用户一个「点开就能问」的知识面——产品手册、接入 FAQ、合规/规范条文——又不想给每人发账号，也不想自己扛一套客服问答系统。

## 方案（对应真实能力）

1. 建项目，导入资料源：手册页面用 `add_url_source`，文档用上传编排（`create_upload` → PUT → `complete_upload` → `document_status`）。
2. 开库级分享：`access_level` 设为 link/public，拿到 `/shared/kb/<token>` 链接；可设访客每日问题上限。
3. 把链接挂到你的站点/文档里——访客打开即问，无需注册。
4. 费用与配额：访客问答计入所有者套餐与钱包；分享名额由套餐控制，超量按规则提示。
5. 运营回收：撤销链接、调整访问级别与限额都走分享设置（`workspace.share_update_settings` / `workspace.share_revoke_link`，用户态）。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## 适合与否

- **适合**：帮助中心式问答、对外手册、投标/合规条文查询。
- **不适合**：需要按访客身份分权限答题（公开分享是单一公开面）；需要工单流转而非问答。

## 相关

- [对外分享的计费模型](/help/sharing/owner-pays) · [云端 API](/help/api-access) · [对比索引](/compare)
