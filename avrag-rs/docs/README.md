# avrag-rs 文档索引

> 全仓库总索引见根 [`docs/README.md`](../../docs/README.md)；产品与工程历史见 [`docs/history/`](../../docs/history/README.md)。

## 维护规则

1. 当前权威文档登记到下方表格；改动时同步更新。
2. **计划 / 交接 / 报告**属时间点记录：完成后蒸馏进根 `docs/history/`（叙事 + 台账），原文从工作树移除，git 历史即存档。
3. **ADR 不改写**（`adr/`）：被推翻时新增 ADR 并在文首标取代关系。

## 现行架构基线

- **Agent lane：Lead + RAG/Web Workers**（显式 `capabilities[]`；Workers 只回 EvidencePack；Lead 合成与覆盖度裁决；宿主结构门 re-brief ≤1）。规则见根 [`docs/agent/product-apps.md`](../../docs/agent/product-apps.md)、[`docs/agent/llm-guidance.md`](../../docs/agent/llm-guidance.md)。
- **检索运行时：Jev-wiki 主线**（[`adr/0012` 对应产品规格](../../docs/adr/0012-jev-wiki-retrieval-runtime.md)）：编译管线 + facet + 证据台账；embedding/summary/triplet/struct_tables 逐步退出计费与主链路。
- **检索桥**：沙箱 ↔ 宿主 fd 管道 RPC（[`adr/0009-codegen-sandbox-retrieval-bridge.md`](adr/0009-codegen-sandbox-retrieval-bridge.md)）。
- **Product Apps + AppState 组合根**：T1–T8；Workspace 是唯一可复用/管理/分享的持久知识容器，无 org（根 [`docs/adr/0007`](../../docs/adr/0007-product-apps-composition-root.md)）。
- **计费**：用户级，Creem + Alipay；商业模式见 [`docs/adr/0010`](../../docs/adr/0010-share-service-business-model.md)，计量与配额规则见根 [`docs/agent/product-apps.md`](../../docs/agent/product-apps.md)。
- **Prompts**：全部 LLM 面向文案在 [`../prompts/`](../prompts/)（CDS，第三人称观察文体），规则见 [`../prompts/README.md`](../prompts/README.md)、[`../prompts/loop/README.md`](../prompts/loop/README.md)。
- **解析/入库**：按格式分工——PDF→liteparse；Office/ODF/RTF/EPUB/CSV 等→anydoc；文本/代码/表格→markitdown；图片→PaddleOCR；表格查询走 struct_query。运维见 [`runbooks/worker-dev.md`](runbooks/worker-dev.md)。
- **评测**：分轨记分卡（[`adr/0011`](adr/0011-evaluation-decoupled-scorecard.md)）+ judge-first 生成层（[`adr/0012-rag-eval-v2-judge-first.md`](adr/0012-rag-eval-v2-judge-first.md)）。
- **代码情报**：code-review-graph（graphify 已退役），规则见 [`docs/agent/code-review-graph.md`](../../docs/agent/code-review-graph.md)。

## 当前权威文档（living references）

| 文档 | 内容 |
|---|---|
| [`e2e-gates.md`](e2e-gates.md) | L1/L2/L3 E2E 门径语义 |
| [`e2e-test-registry.yaml`](e2e-test-registry.yaml) | TEAF 机器可读注册表（脚本可再生） |
| [`full-functional-e2e-guide.md`](full-functional-e2e-guide.md) | 全功能 E2E 覆盖手册 |
| [`e2e-analysis-framework.md`](e2e-analysis-framework.md) | TEAF 五平面分析框架 |
| [`product-e2e-plan.md`](product-e2e-plan.md) | 产品级 E2E 覆盖范围 |
| [`code-review-checklist.md`](code-review-checklist.md) | 提交级审查清单（ACL / 出处 / SSE parity 等不变量） |
| [`api/m1-m2-contract.md`](api/m1-m2-contract.md) | M1/M2 接口契约 |
| [`runbooks/local-dev.md`](runbooks/local-dev.md) | 本地开发 runbook |
| [`runbooks/worker-dev.md`](runbooks/worker-dev.md) | 入库 / worker 运维 |
| [`runbooks/visual-regression-testing.md`](runbooks/visual-regression-testing.md) | 视觉回归 |
| [`runbooks/figma-parity-gate.md`](runbooks/figma-parity-gate.md) | 设计对齐门（Figma parity） |
| [`agents/`](agents/) | agent 文档写作与技能开发规范（`cds-v1.1`、`skill-development-guide`、`domain`、`issue-tracker`、`triage-labels`、`progressive-disclosure-framework`） |
| [`spike/`](spike/) | 解析层 PoC 实测证据（phase0 指标、Paddle 基线） |

## ADR（`adr/`，不可改写）

| ADR | 状态 |
|---|---|
| `0001`–`0006`（含 revised / `_` 副本） | 已被取代（文首有横幅；`_` 前缀为打标前副本，属历史沿革） |
| `0007-react-phased-context-disclosure.md` | 部分被 SaC 取代；codegen 单一检索入口等机制仍有效 |
| `0008-query-normalization-and-answer-contract.md` | 部分现行（§3 废止→`0010`；§4/§5 有效） |
| `0009-codegen-sandbox-retrieval-bridge.md` | **现行**：沙箱检索桥 |
| `0010-remove-server-side-query-normalization.md` | **现行** |
| `0011-evaluation-decoupled-scorecard.md` | 部分现行（生成层门禁由 `0012` 接手） |
| `0012-rag-eval-v2-judge-first.md` | **现行**：judge-first 评测 |
| `appstate-decomposition-phase2-5.md` | 完成快照（Product Apps 前身） |

新增后端 ADR 从 `0013` 起编号。

## 历史

2026-03 → 2026-10 的计划 / 交接 / 审查文档已蒸馏：叙事见 [`../../docs/history/product-thinking-timeline.md`](../../docs/history/product-thinking-timeline.md)，逐份台账见 [`../../docs/history/plan-ledger.md`](../../docs/history/plan-ledger.md)。

## 目录一览

| 目录 | 用途 |
|---|---|
| `adr/` | 架构决策记录 |
| `agents/` | agent 文档与技能写作规范 |
| `api/` | 接口契约 |
| `runbooks/` | 运维手册 |
| `spike/` | 解析层 PoC 证据 |
| `plans/writing-style-mcp/` | 写作风格 MCP 的技能与说明（仍在用） |
