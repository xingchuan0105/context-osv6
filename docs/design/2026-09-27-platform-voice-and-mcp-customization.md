# 平台化语音 + 自定义能力收敛到 MCP（去 BYOK）

日期：2026-09-27 · 状态：已批准方向，切片实施中

## 决策

产品语音输入接入**平台托管的百炼 ASR**（`qwen3-asr-flash`，平台 `DASHSCOPE_API_KEY`），与 LLM 同一计费率：平台出 key、统一计量、用户无感。同时**下线 BYOK**（用户自带 provider key），所有自定义模型/外部能力收敛为一条路径：**用户自己的 agent 经 MCP 调用本平台 workspace**。

等价关系（用户侧自定义 → 平台侧能力）：

| 用户自定义诉求 | 旧路径（废除） | 新路径 |
|---|---|---|
| 自定义 LLM | BYOK provider-secret 托管 | 用户 agent 自带 LLM，经 MCP 调用 workspace（ingest/query/chat） |
| jev 知识源 | jev endpoint/凭据托管 | 用户侧自配，或经 SaaS 中转的 jev 连接器 |
| 语音模型 | 平台加 BYOK ASR 配置 | 用户 agent 线下集成自有 ASR，平台只提供默认可计费 ASR |

原则复述：平台内只留**默认可计费能力**；一切"我要用自己的 X"都发生在用户 agent 侧，平台对它是普通 MCP 客户端。

## 切片 1：平台 ASR（本文档配套实现）

### 接口选型

- 模型：`qwen3-asr-flash`（同步，≤10MB 短音频，适配 composer 听写）
- 端点：DashScope OpenAI-compatible `POST /compatible-mode/v1/chat/completions`，`input_audio` content part 支持 base64
- **不用** `qwen3-asr-flash-filetrans`（asr-filetrans 那条路）——异步批量、需要公网 URL 托管，是离线长音频场景
- 凭据：复用 `.env` `DASHSCOPE_API_KEY` 与 llm crate 的 `dashscope` provider profile（base_url 已在 provider_profiles.rs:108）

### API

```
POST /api/v1/asr
Authorization: Bearer <session token>
Content-Type: application/json
{ "audio_base64": "...", "format": "webm", "language": "zh" }

200 { "text": "..." }
errors: validation(unsupported_format/empty_audio) / upstream(asr_failed)
```

限制：body ≤ 10MB（对应约几分钟 webm/opus 64kbps）；audio 不落库、不过夜。

### 计费

新增 `CostEventName::AsrUsageMetered`，`usage_units` = 音频毫秒数，provider=`dashscope`，model=`qwen3-asr-flash`，feature=`chat_voice_input`，source=`asr`。与 `LlmUsageMetered` 同通道入账。

### 前端

`speech_input.rs` 重写：`MediaRecorder`（webm/opus）采集 → 停止时 POST base64 → transcript 追加进 composer `value`。浏览器 SR 路径删除（单一路径，统一计费）。UI 行为不变：mic 按钮、listening 脉冲、streaming/locked 禁用；不支持的浏览器（无 MediaRecorder）隐藏按钮。

## 切片 2：BYOK 下线（已执行）

删除面（后端 ~1300 行 + 前端 settings 页 + contracts 字段，实际落地与初稿两处偏差见末）：

- `app-core/src/provider_secret_store.rs`、`provider_secret_domain.rs`、`byok_crypto.rs`（连同 `ProviderSecretPurpose`/`ResolvedProviderSecret`/`ProviderSecretStorePort` 导出）
- `app-bootstrap/src/adapters/pg_provider_secret_store.rs` + `lib.rs` 组装根中的 store 构建与 agent/billing 注入
- `billing/src/provider_secrets.rs`（533 行）+ `BillingApp`/`BillingContext` 的 secret 持有与 `with_provider_secrets`
- `transport-http/src/routes/settings.rs`（整个文件即 BYOK 端点，连路由注册一并删）
- `app-chat`：`unified/mod.rs` 的 `resolve_byok_llm`/`resolve_quick_chat_credential`/`bind_byok_client`、`service.rs`/`pipeline.rs`/`writer` 的 purpose 解析与 BYOK 分支（余额闸保留）
- `llm/src/client/mod.rs` 的 `with_user_credentials` BYOK rebuild、`usage_observer.rs` 的 `CredentialSource`
- `app-billing`：`PgUsageObserver::with_skip_wallet_debit` 整体机制（零生产调用）、`ensure_payer_can_spend_for`/`place_usage_hold_for_estimate_for` 的 purpose 参数
- `contracts::chat`/`agent-loop`/`transport-http` 的 `credential_source` 字段端到端删除（偏差 ①：原计划字段保留只发 `official`，落地为字段连同 `llm_usage_events.credential_source` 列一并删除——无兼容包袱原则）
- `web-sdk/src/providers.rs` + `providers_tests.rs` + `BrowserRestClient` 三个 provider 方法；settings providers 面板/tab/导航项；`has_byok` 信号链与 `ModelRoleBadge` BYOK 分支
- 前端 BYOK 文案面：messages.json 删除 89 键（providers.*/settingsProvider*/byok*），FAQ/JSON-LD/pricing/productGuide/PRODUCT_IA 同步改写
- DB：迁移 `0096_retire_byok_provider_secrets` drop `user_provider_secrets`、`provider_secret_audit`、`llm_usage_events.credential_source`（存量用户 key 随表销毁——决策性删除，历史 migration 文件不动）
- worker 索引闸收敛为纯余额闸（`MeteringDeps.provider_secrets` 删除）
- 偏差 ②：settings providers 区域未替换为 MCP 指引——tab 直接移除；MCP 接入说明已有 `/help/api-access*` 与 `/integrations` 承接，FAQ 补自定义能力条目

`ensure_payer_can_spend` 保留：纯余额闸（unified billing 落点）。保留面：`bins/client` 用户侧 agent 的自有 key 直调（Jev direct）、desktop relay、Jev 平台端点——这些是"用户自己的 agent"语义，非平台密钥托管。

## 切片 3：自定义能力的 MCP 等价（文档性，无新代码）

MCP gateway（`unified_mcp_*_handler` + `mcp/tools/`）已暴露 workspace 操作（account.*/ingest/query/share）。用户 agent 接入 = API key + MCP 客户端，其内部用任何 LLM/ASR/jev 与平台无关。settings 页给接入指引；不在平台侧加自定义 provider 配置面。

## 验收

- ASR：composer mic → 说话 → 文字流入 → 发送；停用中状态可见；不支持浏览器无按钮
- 计费：ASR 调用在 cost events 里出现 `asr_usage_metered`
- BYOK：下线后 providers 设置页消失，chat 路径无 credential_source 分支，`mbx test -p app-chat -p app-billing` 绿
