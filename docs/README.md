# docs/ 文档索引

本索引是文档体系的入口：告诉你哪些文档**当前权威**、哪些是**历史**。

## 维护规则

1. **现行参考**登记到「当前权威」；改动现行文档时同步更新本表。
2. **计划 / 审计 / 交接 / 复盘**属于时间点记录，**完成即蒸馏**：
   - 把结论、转向原因、教训写进 [`history/product-thinking-timeline.md`](history/product-thinking-timeline.md) 对应时代；
   - 在 [`history/plan-ledger.md`](history/plan-ledger.md) 登记一行（日期 / 标题 / 原路径）；
   - 原始文件随后从工作树移除——git 历史即原文存档，台账里的提交号可随时 `git show` 取回。
3. **ADR 不改写**（`adr/`、`../avrag-rs/docs/adr/`）：决策凭据；被推翻时新增 ADR 并在文首标注取代关系。
4. 历史文档**不与当前版本冲突就改写**——冲突也要保留，因为它是转向的依据；只在文首标 `SUPERSEDED` 并指向新文档。

## 当前权威文档（living references）

| 文档 | 内容 |
|---|---|
| [`../AGENTS.md`](../AGENTS.md) | 仓库法则（优先级、prompt 规则、边界、验证默认） |
| [`agent/product-apps.md`](agent/product-apps.md) | T1–T8 / workspace / org 完整条文 |
| [`agent/llm-guidance.md`](agent/llm-guidance.md) | 提示词与 LLM 面向散文的撰写约束 |
| [`agent/wsl-services.md`](agent/wsl-services.md) | 服务、端口、VPS 假设与部署纪律 |
| [`agent/rust-resources.md`](agent/rust-resources.md) | WSL cargo jobs / target 策略 |
| [`agent/code-review-graph.md`](agent/code-review-graph.md) | 代码图谱查询与更新规则 |
| [`agent/coding-behavior.md`](agent/coding-behavior.md) | 长文行为准则（人类参考） |
| [`design/PRODUCT_IA.md`](design/PRODUCT_IA.md) | **登录后产品信息架构 · Chat-first**（改导航前必读） |
| [`design/STYLE_BASELINE.md`](design/STYLE_BASELINE.md) | 现行视觉基线 |
| [`design/ROUTE_MIGRATION_MATRIX.md`](design/ROUTE_MIGRATION_MATRIX.md) | 路由迁移矩阵（Next → Leptos） |
| [`design/2026-10-12-help-docs-system.md`](design/2026-10-12-help-docs-system.md) | 帮助文档系统重构设计（待执行） |
| [`specs/usage-export-and-retention.md`](specs/usage-export-and-retention.md) | 用量导出与保留规格（Draft） |
| [`engineering/SOLO_DISCIPLINE.md`](engineering/SOLO_DISCIPLINE.md) | solo 本地主干纪律 |
| [`engineering/TEST_PYRAMID_DEDUP_MAP.md`](engineering/TEST_PYRAMID_DEDUP_MAP.md) | 测试去重原则与语料约定 |
| [`engineering/PROFILE_MEMORY_SCOPE_CHAT_SEARCH.md`](engineering/PROFILE_MEMORY_SCOPE_CHAT_SEARCH.md) | profile memory 仅 Chat+Search |
| [`engineering/frontend-visual-debt.md`](engineering/frontend-visual-debt.md) | 前端视觉债登记册 |
| [`plans/2026-11-12-visual-seo-handover.md`](plans/2026-11-12-visual-seo-handover.md) | **现行交接**：White AI Workspace 改版、官方示例、SEO/GEO 现状 |
| [`engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md`](engineering/LOCAL_VPS_ALIGNMENT_PLAN_2026-07-14.md) | 本地 ↔ VPS 对齐口径 |
| [`engineering/WORKSPACE_RENAME_DECISIONS_2026-07-09.md`](engineering/WORKSPACE_RENAME_DECISIONS_2026-07-09.md) | workspace 命名决策（org 移除前身） |
| [`engineering/INGESTION_AND_ORG_REMOVAL_UNIFIED_PLAN_2026-07-10.md`](engineering/INGESTION_AND_ORG_REMOVAL_UNIFIED_PLAN_2026-07-10.md) | ingestion 修复 + org 硬切 |
| [`engineering/PRODUCT_APP_RESIDUAL_CLEANUP_PLAN_2026-07-10.md`](engineering/PRODUCT_APP_RESIDUAL_CLEANUP_PLAN_2026-07-10.md) | Product App 残留清理 |
| [`plans/2026-09-06-directory-plugin-prd.md`](plans/2026-09-06-directory-plugin-prd.md) | Subtex 目录插件 PRD（**2026-09-24 判废案**，仅作对照） |
| [`vgi/README.md`](vgi/README.md) | VGI-RAG 设计文档 DAG（**2026-09-24 判为探索废案**；文档保留为规格与实测记录） |
| [`../avrag-rs/docs/e2e-gates.md`](../avrag-rs/docs/e2e-gates.md) | L1/L2/L3 E2E 门径语义（生效中） |
| [`../avrag-rs/prompts/README.md`](../avrag-rs/prompts/README.md) | prompt CDS 布局与撰写规则 |
| [`../avrag-rs/prompts/loop/README.md`](../avrag-rs/prompts/loop/README.md) | loop 观察消息加载路径与规则 |

### 当前生效的 ADR

| ADR | 主题 |
|---|---|
| [`adr/0009-retrieval-bridge.md`](adr/0009-retrieval-bridge.md) | 沙箱 ↔ 宿主 fd 管道检索桥 |
| [`adr/0010-share-service-business-model.md`](adr/0010-share-service-business-model.md) | 现行商业模式（可分享 Workspace / 代购 / 邀请码） |
| [`adr/0011-rust-web-gpui-desktop.md`](adr/0011-rust-web-gpui-desktop.md) | 在线 Leptos 段有效；**桌面段已被 0012/0013 取代** |
| [`adr/0012-jev-wiki-retrieval-runtime.md`](adr/0012-jev-wiki-retrieval-runtime.md) | 检索运行时范式（Jev-wiki 主线） |
| [`adr/0013-web-desktop-surface-removal.md`](adr/0013-web-desktop-surface-removal.md) | Web 下线桌面公开面 |
| [`adr/0014-help-docs-as-code.md`](adr/0014-help-docs-as-code.md) | 帮助文档 as code |
| [`adr/0015-local-source-freshness.md`](adr/0015-local-source-freshness.md) | 本地挂载源的保鲜语义 |

历史 ADR（0001–0008）保留在 [`adr/`](adr/) 与 [`../avrag-rs/docs/adr/`](../avrag-rs/docs/adr/)，被取代者在文首标注。

## 历史与产品历程

2026-05 → 2026-10 的计划 / 审计 / 交接文档已蒸馏为可追溯的历程，入口：[`history/README.md`](history/README.md)。

| 文件 | 内容 |
|---|---|
| [`history/product-thinking-timeline.md`](history/product-thinking-timeline.md) | 七个时代：当时的判断、做了什么、为何转向、留下什么；8 个关键转折；已删机制的教训 |
| [`history/plan-ledger.md`](history/plan-ledger.md) | 逐份台账（约 300 行），可按原路径取回任意原文 |

## 目录一览

| 目录 | 用途 |
|---|---|
| `agent/` | 生效中的 agent / 运维 / 工具规则 |
| `adr/` | 架构决策记录（不可改写） |
| `design/` | 产品 IA、视觉基线、进行中的设计稿 |
| `engineering/` | 仍在生效的工程约定 + `_reports/`（前端对齐与图检索实测证据） |
| `history/` | 已蒸馏的产品与工程历程 + 台账 |
| `plans/` | 仍在使用中的计划稿与 `geo-seo-briefs/`（GEOHub 复跑输入） |
| `specs/` | 规格草案 |
| `vgi/` | VGI-RAG 设计文档 DAG（判废案，保留为规格与实测记录） |
| `articles/`、`posts/`、`marketing/` | 对外内容与营销物料 |
| `research/` | 外部基准与调研（选型依据） |
| `copy-catalog/` | 全站文案与 i18n 总索引 |

## 本目录之外的文档位置

- [`../avrag-rs/docs/`](../avrag-rs/docs/) — 后端文档，有自己的索引 [`../avrag-rs/docs/README.md`](../avrag-rs/docs/README.md)
- [`../avrag-rs/prompts/`](../avrag-rs/prompts/) — LLM 面向散文（唯一合法位置）
