# 历史计划台账（已蒸馏归档）

本表逐份登记**已从工作树移除**的原始文档；蒸馏后的叙事见 [`product-thinking-timeline.md`](./product-thinking-timeline.md)。


### E1 2026-05～06（含更早的 03–04 设计稿） · 起步与代码质量治理

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 0000-00-00 | Code quality reviews (archive) | `avrag-rs/docs/reviews/README.md` |
| 2 | 0000-00-00 | Thermo-Nuclear Code Quality Audit — `contracts` crate | `avrag-rs/docs/reviews/CONTRACTS_THERMO_NUCLEAR_AUDIT.md` |
| 3 | 2026-00-00 | Model Provider Matrix | `avrag-rs/docs/model-provider-matrix-2026-03.md` |
| 4 | 2026-00-00 | Product E2E 测试修复计划 | `avrag-rs/docs/e2e-fix-plan-2026-06.md` |
| 5 | 2026-00-00 | 归档索引：已被 ADR-0007 取代或部分取代的文档 | `avrag-rs/docs/agents/ARCHIVE-superseded-by-adr-0007.md` |
| 6 | 2026-03-22 | RAG Answer Prompt 优化实施计划 | `avrag-rs/docs/superpowers/plans/2026-03-22-rag-answer-prompt-optimization-plan.md` |
| 7 | 2026-03-22 | RAG Answer Prompt 优化设计 | `avrag-rs/docs/superpowers/specs/2026-03-22-rag-answer-prompt-optimization-design.md` |
| 8 | 2026-03-24 | 文件解析路由与检索召回优化实施计划 | `avrag-rs/docs/superpowers/plans/2026-03-24-ingestion-routing-and-retrieval-implementation-plan.md` |
| 9 | 2026-03-25 | RAG 检索标准化改造计划 | `avrag-rs/docs/superpowers/plans/2026-03-25-rag-retrieval-standardization-plan.md` |
| 10 | 2026-04-22 | ingestion worker 改造清单（双 collection / 双模型版） | `avrag-rs/docs/superpowers/specs/2026-04-22-ingestion-worker-refactor-design.md` |
| 11 | 2026-04-22 | 文档解析 backend 协议设计（EdgeParse + Office Parser + MinerU） | `avrag-rs/docs/superpowers/specs/2026-04-22-parser-backend-api-design.md` |
| 12 | 2026-04-22 | 文档解析统一 IR 设计（双向量空间版） | `avrag-rs/docs/superpowers/specs/2026-04-22-document-ir-schema-design.md` |
| 13 | 2026-04-23 | Main Agent 与 RAG 工具后端改造实施方案 | `avrag-rs/docs/superpowers/plans/2026-04-23-main-agent-and-rag-tool-backend-implementation-plan.md` |
| 14 | 2026-04-23 | Main Agent 与 RAG 工具后端架构设计 | `avrag-rs/docs/superpowers/specs/2026-04-23-main-agent-and-rag-tool-backend-design.md` |
| 15 | 2026-04-23 | RAG 工具后端与主控 Agent 边界讨论纪要 | `avrag-rs/docs/superpowers/specs/2026-04-23-rag-tool-backend-and-agent-control-discussion.md` |
| 16 | 2026-04-25 | Main Agent 记忆层与业务场景适配方案 | `avrag-rs/docs/superpowers/specs/2026-04-25-main-agent-memory-and-context-design.md` |
| 17 | 2026-04-26 | Main Agent + RAG API + Milvus 检索数据面实施计划 | `avrag-rs/docs/superpowers/plans/2026-04-26-rag-milvus-graph-implementation-plan.md` |
| 18 | 2026-04-26 | 当前产品架构：UnifiedAgentService + 三独立 Agent + RAG API + Milvus 检索数据面 | `avrag-rs/docs/superpowers/specs/2026-04-26-current-product-rag-architecture.md` |
| 19 | 2026-05-09 | Runtime 工具分发架构：从 monolithic plan 到 tool-call 范式 | `avrag-rs/docs/superpowers/specs/2026-05-09-runtime-tool-dispatch-architecture.md` |
| 20 | 2026-05-10 | Codebase Gap Review (2026-05-10) | `avrag-rs/docs/superpowers/specs/2026-05-10-codebase-gap-review.md` |
| 21 | 2026-05-12 | Agent Harness 三项升级设计 (2026-05-12) | `avrag-rs/docs/superpowers/specs/2026-05-12-agent-harness-upgrades.md` |
| 22 | 2026-05-12 | Agent Harness 升级实施计划 (2026-05-12) | `avrag-rs/docs/plans/2026-05-12-agent-harness-upgrade-implementation.md` |
| 23 | 2026-05-12 | avrag-rs 产品架构基准版（2026-05-12） | `avrag-rs/docs/superpowers/specs/2026-05-12-architecture-baseline.md` |
| 24 | 2026-05-13 | P0 Prompt Injection Fixes — Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-05-13-p0-prompt-injection-fixes.md` |
| 25 | 2026-05-22 | ActivationPhase Gaps Fix Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-05-22-activation-phase-gaps.md` |
| 26 | 2026-05-22 | ActivationPhase Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-05-22-activation-phase.md` |
| 27 | 2026-05-22 | ActivationPhase 缺口修复：EvaluateOutput + Eval 工具目录 + Dead Code 清理 | `avrag-rs/docs/superpowers/specs/2026-05-22-activation-phase-gaps-design.md` |
| 28 | 2026-05-22 | ActivationPhase：工具/技能按阶段分类加载 | `avrag-rs/docs/superpowers/specs/2026-05-22-activation-phase-design.md` |
| 29 | 2026-05-23 | E2E State Machine + Progressive Disclosure Validation Design | `docs/superpowers/specs/2026-05-23-e2e-state-machine-prompt-validation-design.md` |
| 30 | 2026-05-26 | 写作风格库 + Brainstorming + 多轮记忆 + 三问题修复 实施计划 | `avrag-rs/docs/superpowers/plans/2026-05-26-writing-style-conversation-memory-plan.md` |
| 31 | 2026-05-26 | 写作风格库 + Brainstorming 技能 + Agent 自治多轮对话记忆 设计文档 | `avrag-rs/docs/superpowers/specs/2026-05-26-writing-style-conversation-memory-design.md` |
| 32 | 2026-05-27 | E2E Test Upgrade Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-05-27-e2e-test-upgrade-plan.md` |
| 33 | 2026-05-27 | E2E 测试升级设计：分层专用测试套件 + Playwright 截图 + 回归报告 | `avrag-rs/docs/superpowers/specs/2026-05-27-e2e-test-upgrade-design.md` |
| 34 | 2026-05-28 | E2E Analysis Framework Design | `avrag-rs/docs/superpowers/specs/2026-05-28-e2e-analysis-framework-design.md` |
| 35 | 2026-05-28 | E2E Analysis Framework Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-05-28-e2e-analysis-framework.md` |
| 36 | 2026-06-02 | Perplexity Search-as-Code (SaC) 借鉴分析 | `avrag-rs/docs/plans/perplexity-sac-learnings-2026-06-02.md` |
| 37 | 2026-06-02 | SaC 改造实施计划（开发计划版） | `avrag-rs/docs/plans/sa-c-impl-plan-2026-06-02.md` |
| 38 | 2026-06-07 | E2E 测试组件重构设计（适配 v6 架构） | `docs/superpowers/specs/2026-06-07-e2e-test-rearchitecture-for-v6-design.md` |
| 39 | 2026-06-07 | Pricing Tiers Revamp & Frontend Display Logic — Design Spec | `docs/superpowers/specs/2026-06-07-pricing-tiers-revamp-design.md` |
| 40 | 2026-06-07 | Pricing Tiers Revamp Implementation Plan | `docs/superpowers/plans/2026-06-07-pricing-tiers-revamp-plan.md` |
| 41 | 2026-06-10 | Brooks 健康度与架构审计结论 — 2026-06-10 | `avrag-rs/docs/archive/brooks-health-architecture-audit-2026-06-10.md` |
| 42 | 2026-06-10 | 视觉 PDF 入库与检索改造 —— 需求整理（2026-06-10） | `avrag-rs/docs/archive/visual-pdf-ingest-requirements-2026-06-10.md` |
| 43 | 2026-06-11 | AppState Decomposition Phase 2–4 Implementation Plan | `avrag-rs/docs/compose/plans/2026-06-11-appstate-decomposition-phase2-4.md` |
| 44 | 2026-06-11 | Ingestion Routing v2 — Implementation Plan | `avrag-rs/docs/compose/plans/2026-06-11-ingestion-routing-v2.md` |
| 45 | 2026-06-12 | Brooks PR 代码审查 — 2026-06-12 | `avrag-rs/docs/archive/brooks-pr-review-2026-06-12-v1.md` |
| 46 | 2026-06-12 | Brooks 四维审计合并修复计划 — 2026-06-12（v3 第三轮） | `avrag-rs/docs/archive/brooks-merged-fix-plan-2026-06-12-v3.md` |
| 47 | 2026-06-12 | Brooks 技术债评估 — 2026-06-12 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-12-v1.md` |
| 48 | 2026-06-12 | Brooks 测试质量审查 — 2026-06-12 | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-12-round1.md` |
| 49 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-architecture-audit-2026-06-12-v1.md` |
| 50 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-architecture-audit-2026-06-12-v2.md` |
| 51 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-architecture-audit-2026-06-12-v3.md` |
| 52 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-pr-review-2026-06-12-v2.md` |
| 53 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-pr-review-2026-06-12-v3.md` |
| 54 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-pr-review-2026-06-12-v4.md` |
| 55 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-12-round2.md` |
| 56 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-12-round3.md` |
| 57 | 2026-06-12 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-12-round4.md` |
| 58 | 2026-06-12 | Brooks-Lint Review — 技术债深度评估 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-12-v2.md` |
| 59 | 2026-06-12 | Brooks-Lint Review — 技术债深度评估 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-12-v3.md` |
| 60 | 2026-06-12 | Brooks-Lint Review — 技术债深度评估 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-12-v4.md` |
| 61 | 2026-06-13 | Brooks 四维审计合并修复计划 — 2026-06-13（v6 · P4 后满分冲刺） | `avrag-rs/docs/archive/brooks-merged-fix-plan-2026-06-13-v6.md` |
| 62 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-architecture-audit-2026-06-13-v4.md` |
| 63 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-architecture-audit-2026-06-13-v5.md` |
| 64 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-pr-review-2026-06-13-v5.md` |
| 65 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-pr-review-2026-06-13-v6.md` |
| 66 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-13-round5.md` |
| 67 | 2026-06-13 | Brooks-Lint Review | `avrag-rs/docs/archive/brooks-test-quality-review-2026-06-13-round6.md` |
| 68 | 2026-06-13 | Brooks-Lint Review — 技术债深度评估 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-13-v5.md` |
| 69 | 2026-06-13 | Brooks-Lint Review — 技术债深度评估 | `avrag-rs/docs/archive/brooks-tech-debt-assessment-2026-06-13-v6.md` |
| 70 | 2026-06-13 | P4 前 MinerU / Shadow / 灰度迁移说明（历史） | `avrag-rs/docs/archive/p4-mineru-shadow-migration-historical.md` |
| 71 | 2026-06-25 | Learning Loop 教学模式设计 (2026-06-25) | `avrag-rs/docs/superpowers/specs/2026-06-25-learning-loop-mode-design.md` |
| 72 | 2026-06-26 | E2E 准上线补测开发文档 | `avrag-rs/docs/plans/2026-06-26-e2e-launch-readiness-plan.md` |

### E2 2026-07 上半 · RAG 质量、工程纪律、商业化

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-07-01 | RAG 优化待办总表（2026-07-01） | `avrag-rs/docs/plans/2026-07-01-rag-optimization-todo.md` |
| 2 | 2026-07-04 | Graph 检索通道分析与改进路线（2026-07-04） | `avrag-rs/docs/plans/2026-07-04-graph-channel-analysis.md` |
| 3 | 2026-07-04 | LLM Prefix Cache 优化方案（2026-07-04） | `avrag-rs/docs/plans/2026-07-04-llm-prefix-cache-optimization.md` |
| 4 | 2026-07-04 | Vector Graph RAG 升级方案：抽取质量 + 图增强双路检索（2026-07-04） | `avrag-rs/docs/plans/2026-07-04-vector-graph-rag-upgrade.md` |
| 5 | 2026-07-04 | 谓词归一化两阶段设计：registry 文档 + 入库前归一化 pass（2026-07-04） | `avrag-rs/docs/plans/2026-07-04-predicate-normalization-design.md` |
| 6 | 2026-07-05 | Full116 Observable 批跑离线诊断（2026-07-05） | `avrag-rs/docs/plans/2026-07-05-full116-observable-diag.md` |
| 7 | 2026-07-05 | Full116 Rerun3 离线评分 & 挂题深析交接（2026-07-05） | `avrag-rs/docs/plans/2026-07-05-full116-rerun3-handoff.md` |
| 8 | 2026-07-05 | LLM Usage Exit-Point Metering — Design Spec (v2) | `avrag-rs/docs/superpowers/specs/2026-07-05-llm-usage-exit-metering-design.md` |
| 9 | 2026-07-06 | HeavyTail Writer Design | `avrag-rs/docs/superpowers/specs/2026-07-06-heavytail-writer-design.md` |
| 10 | 2026-07-06 | HeavyTail Writer v2 — Feedback-First Design | `avrag-rs/docs/superpowers/specs/2026-07-06-heavytail-writer-v2-design.md` |
| 11 | 2026-07-06 | HeavyTail Writer v2 — Implementation Plan | `avrag-rs/docs/superpowers/plans/2026-07-06-heavytail-writer-v2-implementation-plan.md` |
| 12 | 2026-07-06 | RAG Agent 问答校正 & 多轮记忆测试总结（2026-07-06） | `avrag-rs/docs/plans/2026-07-06-rag-answer-reporter-and-multiturn-tests.md` |
| 13 | 2026-07-07 | WriteRefine Agent Loop — 变更文档 | `avrag-rs/docs/plans/2026-07-07-write-refine-agent-loop.md` |
| 14 | 2026-07-07 | 人格层（Persona Layer）设计 — 斯坦尼体系嵌入写作 Agent Loop | `avrag-rs/docs/plans/2026-07-07-persona-layer-design.md` |
| 15 | 2026-07-08 | Thermo-Nuclear Code Quality Review — 2026-07-08 | `avrag-rs/docs/reviews/THERMO_NUCLEAR_REVIEW_2026-07-08.md` |
| 16 | 2026-07-08 | Thermo-Nuclear Code Quality Review — 2026-07-08 (Session 2, Post M0-M2) | `avrag-rs/docs/reviews/THERMO_NUCLEAR_REVIEW_2026-07-08_S2.md` |
| 17 | 2026-07-08 | Write 模式上线计划 — API + 最小 UI + 产品文档 | `avrag-rs/docs/plans/2026-07-08-write-mode-launch-plan.md` |
| 18 | 2026-07-08 | 交接文档: Thermo-Nuclear Code Quality Review | `avrag-rs/docs/reviews/HANDOFF_TN_REVIEW.md` |
| 19 | 2026-07-08 | 交接文档: Thermo-Nuclear Code Quality Review (Session 2) | `avrag-rs/docs/reviews/HANDOFF_TN_REVIEW_S2.md` |
| 20 | 2026-07-08 | 修复执行计划 — Thermo-Nuclear Review 2026-07-08 | `avrag-rs/docs/reviews/TN_REVIEW_PLAN.md` |
| 21 | 2026-07-08 | 延迟项与长尾项详细计划 — Thermo-Nuclear Review S2 后续 | `avrag-rs/docs/reviews/TN_REVIEW_REMAINING.md` |
| 22 | 2026-07-09 | DEFERRED-2 (W4e) — Decompose `StorageContext` | `avrag-rs/docs/plans/2026-07-09-storage-context-decomposition-plan.md` |
| 23 | 2026-07-09 | TN 代码质量整改交接文档（2026-07-09） | `docs/engineering/TN_REMEDIATION_HANDOFF_2026-07-09.md` |
| 24 | 2026-07-09 | TN-3 Plan：P0–P5 结构债 + 测试金字塔重整 | `docs/engineering/TN3_P0_P5_AND_TEST_PYRAMID_PLAN_2026-07-09.md` |
| 25 | 2026-07-09 | Thermo-Nuclear Code Quality Review — 2026-07-09 | `avrag-rs/docs/reviews/THERMO_NUCLEAR_REVIEW_2026-07-09.md` |
| 26 | 2026-07-09 | Thermo-Nuclear Code Quality Review — 2026-07-09 (post WIP merge) | `avrag-rs/docs/reviews/THERMO_NUCLEAR_REVIEW_2026-07-09_POST_WIP.md` |
| 27 | 2026-07-09 | Thermo-Nuclear 代码质量整改方案（2026-07-09） | `docs/engineering/TN_CODE_QUALITY_REMEDIATION_2026-07-09.md` |
| 28 | 2026-07-09 | 测试金字塔 Inventory（P5 完成稿） | `docs/engineering/TEST_PYRAMID_INVENTORY_2026-07-09.md` |
| 29 | 2026-07-10 | Context-OS 统一视觉体系 + 多站点升级计划 | `docs/engineering/VISUAL_SYSTEM_AND_MULTI_SITE_UPGRADE_PLAN_2026-07-10.md` |
| 30 | 2026-07-10 | E2E / 契约失败修复计划（全量诊断后） | `docs/engineering/E2E_TEST_FAILURE_REMEDIATION_PLAN_2026-07-10.md` |
| 31 | 2026-07-10 | E2E Hardening 修复计划（审查后） | `docs/engineering/E2E_HARDENING_PLAN_2026-07-10.md` |
| 32 | 2026-07-10 | E2E 覆盖修复交接文档（2026-07-10） | `docs/engineering/E2E_COVERAGE_REMEDIATION_HANDOFF_2026-07-10.md` |
| 33 | 2026-07-10 | E2E 覆盖修复计划（产品功能 × 分层） | `docs/engineering/E2E_COVERAGE_REMEDIATION_PLAN_2026-07-10.md` |
| 34 | 2026-07-10 | L3 测试整合与标准灌库复用计划 | `docs/engineering/L3_TEST_INTEGRATION_AND_CORPUS_PLAN_2026-07-10.md` |
| 35 | 2026-07-10 | PDF Ingestion 卡住诊断与交接（2026-07-10） | `docs/engineering/INGESTION_PDF_STUCK_DIAGNOSIS_2026-07-10.md` |
| 36 | 2026-07-10 | Product App TN 修复计划（删复杂度，不是再贴一层） | `docs/engineering/PRODUCT_APP_TN_REMEDIATION_PLAN_2026-07-10.md` |
| 37 | 2026-07-10 | Product App TN 收口计划（删 execute 包装层 + 重复门禁） | `docs/engineering/PRODUCT_APP_TN_WRAPPER_SLIM_PLAN_2026-07-10.md` |
| 38 | 2026-07-10 | Real LLM 薄采样诊断（四模式） | `docs/engineering/E2E_LLM_REAL_SAMPLE_DIAGNOSIS_2026-07-10.md` |
| 39 | 2026-07-10 | 产品 App 架构迁移计划（Composition Root + 用例服务） | `docs/engineering/PRODUCT_APP_ARCHITECTURE_MIGRATION_PLAN_2026-07-10.md` |
| 40 | 2026-07-10 | 全量测试诊断报告（2026-07-10） | `docs/engineering/E2E_FULL_TEST_DIAGNOSIS_2026-07-10.md` |
| 41 | 2026-07-10 | 门禁收口诊断（L2 官方 + full integration + L3 smoke） | `docs/engineering/E2E_GATE_CLOSEOUT_DIAGNOSIS_2026-07-10.md` |
| 42 | 2026-07-10 | 验收金字塔稳定化计划（准部署 · 可分层定位） | `docs/engineering/ACCEPTANCE_PYRAMID_STABILIZATION_PLAN_2026-07-10.md` |
| 43 | 2026-07-13 | Agent 工作过程披露（四模式 WorkFact）设计 | `docs/engineering/AGENT_PROGRESS_DISCLOSURE_DESIGN_2026-07-13.md` |
| 44 | 2026-07-13 | DeepSeek 用量计费 — 开发计划 | `docs/engineering/DEEPSEEK_USAGE_BILLING_DEV_PLAN_2026-07-13.md` |
| 45 | 2026-07-13 | DeepSeek 风格用量计费设计（输入 / 输出 / 缓存命中） | `docs/engineering/DEEPSEEK_STYLE_USAGE_BILLING_DESIGN_2026-07-13.md` |
| 46 | 2026-07-13 | Journey 失败修复计划（Ingest RLS · 测试契约 · Org 残留） | `docs/engineering/JOURNEY_INGEST_RLS_AND_E2E_FIX_PLAN_2026-07-13.md` |
| 47 | 2026-07-13 | Product UI Chrome + 账单收口 — 开发计划 | `docs/engineering/PRODUCT_UI_CHROME_AND_BILLING_DEV_PLAN_2026-07-13.md` |
| 48 | 2026-07-13 | Product UI Chrome 系统审计（Dashboard / Workspace / Settings） | `docs/engineering/PRODUCT_UI_CHROME_AUDIT_2026-07-13.md` |
| 49 | 2026-07-13 | Stripe 支付方案移除（产品硬切） | `docs/engineering/STRIPE_BILLING_REMOVAL_2026-07-13.md` |
| 50 | 2026-07-14 | AVRag Desktop：网页下载安装开发计划 | `docs/engineering/DESKTOP_WEB_DOWNLOAD_INSTALL_PLAN_2026-07-14.md` |
| 51 | 2026-07-14 | Context-OS 客户端：用户旅程与本地化能力差距审计 | `docs/engineering/DESKTOP_CLIENT_JOURNEY_GAP_AUDIT_2026-07-14.md` |
| 52 | 2026-07-14 | Milvus Lite 兼容性审计（向量知识图谱） | `docs/engineering/MILVUS_LITE_COMPAT_AUDIT_2026-07-14.md` |
| 53 | 2026-07-14 | Writing Style MCP 设计 — Persona Skill + 统计指纹 Tools | `avrag-rs/docs/plans/2026-07-14-writing-style-mcp-design.md` |
| 54 | 2026-07-14 | 品牌 Mark / 标签页 Icon 全站审计清单 | `docs/engineering/BRAND_MARK_FAVICON_AUDIT_2026-07-14.md` |
| 55 | 2026-07-14 | 品牌壳 · 文案 · 多语言修复计划 | `docs/engineering/BRAND_COPY_I18N_FIX_PLAN_2026-07-14.md` |
| 56 | 2026-07-14 | 多站点 / 多页面信息架构与集成方案 | `docs/engineering/MULTI_SITE_IA_INTEGRATION_PLAN_2026-07-14.md` |
| 57 | 2026-07-15 | Capability Multiselect + Write Offline + `user_context` Implementation Plan | `docs/engineering/CAPABILITIES_MULTISELECT_AND_USER_CONTEXT_PLAN_2026-07-15.md` |
| 58 | 2026-07-15 | Design: Capability Multiselect, Write Offline, and `user_context` | `docs/engineering/CAPABILITIES_MULTISELECT_AND_USER_CONTEXT_DESIGN_2026-07-15.md` |
| 59 | 2026-07-15 | Unified synthesis contract (`internal_answer_unified_v1`) | `docs/engineering/UNIFIED_SYNTHESIS_CONTRACT_2026-07-15.md` |

### E3 2026-07 下半 · 编排器时代及其否决

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-07-16 | Design: Orchestrator Agent + Channel Subagents + Chat Exit | `docs/engineering/ORCHESTRATOR_SUBAGENT_CHAT_DESIGN_2026-07-16.md` |
| 2 | 2026-07-16 | Orchestrator + Channel Workers + Chat Exit — Implementation Plan | `docs/engineering/ORCHESTRATOR_SUBAGENT_CHAT_PLAN_2026-07-16.md` |
| 3 | 2026-07-17 | Orchestrator O1 Fix Plan — Citations, Progress i18n, Worker Hygiene | `docs/engineering/ORCHESTRATOR_O1_FIX_PLAN_2026-07-17.md` |
| 4 | 2026-07-17 | 支付宝当面付集成（F2F / alipay.trade.precreate） | `docs/engineering/ALIPAY_F2F_INTEGRATION_2026-07-17.md` |
| 5 | 2026-07-18 | Design: ReAct Orchestrator + Shared Evidence Store (V2) | `docs/engineering/ORCHESTRATOR_V2_REACT_EVIDENCE_STORE_DESIGN_2026-07-18.md` |
| 6 | 2026-07-18 | Handoff: Agent 编排器（Orchestrator + Subagents + 共享证据库） | `docs/engineering/ORCHESTRATOR_HANDOFF_2026-07-18.md` |
| 7 | 2026-07-19 | 状态：黄金测试集（Orchestrator 新范式 + 能力分组）扩充任务 | `docs/engineering/GOLDEN_SET_ORCHESTRATOR_STATUS_2026-07-19.md` |
| 8 | 2026-07-20 | Option D 测试集对齐：缺口与漂移清单 | `avrag-rs/docs/plans/2026-07-20-option-d-test-gap-and-drift.md` |
| 9 | 2026-07-20 | Option D：统一 Product Agent（Dispatch / Answer 两阶段） | `avrag-rs/docs/plans/2026-07-20-unified-product-agent-option-d.md` |
| 10 | 2026-07-20 | 编排 / 能力 提示词工程优化（2026-07-20） | `avrag-rs/docs/plans/2026-07-20-orchestrator-prompt-engineering-optimization.md` |
| 11 | 2026-07-20 | 诊断说明：Option D 主路径提示词叠层与可精简项 | `avrag-rs/docs/plans/2026-07-20-prompt-stack-diagnosis-post-full-eval.md` |
| 12 | 2026-07-23 | pgvector Vector Graph RAG 方案（移植自 Milvus 数据面） | `avrag-rs/docs/plans/2026-07-23-pgvector-vector-graph-rag-design.md` |
| 13 | 2026-07-23 | 词法图增强与得分落差截断（Canonical） | `avrag-rs/docs/plans/2026-07-23-lexical-graph-augment-scoring-design.md` |
| 14 | 2026-07-24 | RAG Eval v2 — LLM-as-Judge 行业对齐设计 | `avrag-rs/docs/plans/2026-07-24-rag-eval-judge-v2-design.md` |
| 15 | 2026-07-27 | Agent 输出契约三层架构：灰度表达 · 输出编译器 · 质检边界 | `avrag-rs/docs/plans/2026-07-27-agent-output-compiler-gray-zone.md` |
| 16 | 2026-07-28 | 交接文档：RAG 评测体系与 Agent 架构大修（2026-07-24 → 2026-07-28） | `avrag-rs/docs/engineering/2026-07-28-handover.md` |
| 17 | 2026-07-28 | 表格感知灌库解析设计（Table-aware Ingestion） | `avrag-rs/docs/plans/2026-07-28-table-aware-ingestion-design.md` |
| 18 | 2026-07-28 | 证据平面：检索日志 + 自适应 top-k 设计 | `avrag-rs/docs/plans/2026-07-28-evidence-plane-retrieval-log-adaptive-k.md` |
| 19 | 2026-07-28 | 通道级持久 Worker 设计（Channel-scoped Persistent Worker） | `avrag-rs/docs/plans/2026-07-28-channel-persistent-worker-design.md` |
| 20 | 2026-07-29 | markitdown 产出物实证 + grep toolcall / 语法校验器设计说明 | `avrag-rs/docs/plans/2026-07-29-markitdown-grep-toolcall-spec.md` |
| 21 | 2026-07-29 | pi 最佳实践对照：Agent 架构代码现实与优化建议 | `avrag-rs/docs/plans/2026-07-29-pi-informed-agent-architecture-optimization.md` |
| 22 | 2026-07-29 | 交接文档：markitdown 全量基线 · 三层诊断 · 记分对齐 · 无 chunk 硬闸（2026-07-29 → 07-30） | `avrag-rs/docs/engineering/2026-07-29-markitdown-hard-gate-handover.md` |
| 23 | 2026-07-30 | Prompt Cache 优化策略 | `docs/plans/2026-07-30-prompt-cache-strategy.md` |
| 24 | 2026-07-30 | SaC SDK + 单 Agent 开发计划 | `docs/plans/2026-07-30-sac-sdk-single-agent-dev-plan.md` |
| 25 | 2026-07-30 | SaC 黄金集 6 错题修复计划（待评审） | `docs/plans/2026-07-30-sac-six-fail-fix-plan.md` |
| 26 | 2026-07-30 | Search as Code SDK + 单 Agent 架构设计（决策定稿） | `docs/plans/2026-07-30-sac-sdk-single-agent-design.md` |
| 27 | 2026-07-30 | 交接文档：token 主预算落地 · 全量 149 · 非 PASS 过程诊断（2026-07-30） | `avrag-rs/docs/engineering/2026-07-30-full149-process-budget-handover.md` |
| 28 | 2026-07-30 | 编排计划：Retrieve 预算从「轮次」改为「Token 为主」 | `avrag-rs/docs/plans/2026-07-30-token-budget-orchestration.md` |
| 29 | 2026-07-31 | OCR 审查修复计划（2026-07-31） | `docs/plans/2026-07-31-ocr-review-fix-plan.md` |
| 30 | 2026-07-31 | SaC knowledge-base skill — fail-6 regression harness (P2) | `avrag-rs/docs/engineering/2026-07-31-sac-skill-fail6-reg.md` |
| 31 | 2026-07-31 | SaC prompt pack — context-engineering audit | `avrag-rs/docs/engineering/2026-07-31-sac-prompt-context-engineering-audit.md` |
| 32 | 2026-07-31 | SaC vs orchestrator isolation (2026-07-31, updated 2026-08-01) | `avrag-rs/docs/engineering/2026-07-31-sac-orchestrator-isolation.md` |
| 33 | 2026-07-31 | loop 终答契约修复完成交接（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-loop-terminal-answer-done-handoff.md` |
| 34 | 2026-07-31 | loop 终答契约（P2 首件）交接文档（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-loop-terminal-answer-handoff.md` |
| 35 | 2026-07-31 | struct-query P2 开工文档（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-p2-handoff.md` |
| 36 | 2026-07-31 | struct-query W1 观察窗口记录（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-w1-observation.md` |
| 37 | 2026-07-31 | struct-query W2 S4 收尾窗口交接：本地验收门 + 退役收尾（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-w2-s4-final-handoff.md` |
| 38 | 2026-07-31 | struct-query W2 S4 第二窗口交接：markitdown 唯一解析器 + 表格阶段挂接（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-w2-s4-window2-handoff.md` |
| 39 | 2026-07-31 | struct-query W2（S4 ingestion 挂接）首窗口交接（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-w2-s4-progress.md` |
| 40 | 2026-07-31 | struct-query W4/W6 交接：双栏检测 + 行级证据（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-w4-w6-handoff.md` |
| 41 | 2026-07-31 | struct-query fts 表内值发现交接（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-fts-handoff.md` |
| 42 | 2026-07-31 | struct-query 后 P2 开发计划（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-post-p2-dev-plan.md` |
| 43 | 2026-07-31 | struct-query 数值规整（finetype）交接：探针否决 + 项关闭（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-finetype-handoff.md` |
| 44 | 2026-07-31 | struct-query 线代码审查报告：BUG / DRIFT / GAP + 退役残留 + 另案诊断（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-code-review.md` |
| 45 | 2026-07-31 | struct_query P1c 交接文档（2026-07-31） | `avrag-rs/docs/plans/2026-07-31-struct-query-p1c-handoff.md` |
| 46 | 2026-07-31 | 文档关系面：表格存储 + DuckDB 查询（struct_query）落地计划 | `avrag-rs/docs/plans/2026-07-31-struct-query-virtual-tables.md` |

### E4 2026-08 上半 · SaC 单 agent、质检台、Lead+Workers 决断

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-08-01 | LLM ProviderPool 路由策略层 — 验收指示 | `avrag-rs/docs/engineering/2026-08-01-llm-providerpool-acceptance.md` |
| 2 | 2026-08-01 | 三任务独立验收报告：ProviderPool / skillopt / cache-compression（2026-08-01） | `avrag-rs/docs/plans/2026-08-01-three-tasks-acceptance.md` |
| 3 | 2026-08-01 | 全量 149 双轮回归 — SaC 结构大改后验收(2026-08-01) | `avrag-rs/docs/engineering/2026-08-01-full149-dual-run-regression.md` |
| 4 | 2026-08-01 | 全量 149 最近一轮(094826)26 题非 PASS 推理诊断(2026-08-01) | `avrag-rs/docs/engineering/2026-08-01-full149-094826-26fail-reasoning.md` |
| 5 | 2026-08-01 | 全量回归剩余 9 题根因分析(2026-08-01) | `avrag-rs/docs/engineering/2026-08-01-full149-remnant9-root-cause.md` |
| 6 | 2026-08-01 | 六轨修复审核报告（2026-08-01） | `avrag-rs/docs/plans/2026-08-01-fix-audit.md` |
| 7 | 2026-08-01 | 提示词工程体系重构 · 实施文档（2026-08-01） | `avrag-rs/docs/plans/2026-08-01-prompt-system-refactor-impl.md` |
| 8 | 2026-08-01 | 真失败 11 题推理过程分解——出错步骤定位(2026-08-01) | `avrag-rs/docs/engineering/2026-08-01-11fail-reasoning-steps.md` |
| 9 | 2026-08-01 | 问答场景缓存与压缩补齐（①-⑤）验收指示 | `avrag-rs/docs/plans/2026-08-01-qa-cache-compression-ACCEPTANCE.md` |
| 10 | 2026-08-02 | SkillOpt 分层训练改造 · 全量落地编排（2026-08-02） | `avrag-rs/docs/plans/2026-08-02-skillopt-layered-training-landing.md` |
| 11 | 2026-08-02 | SkillOpt 分层训练改造 · 实施方案（2026-08-02） | `avrag-rs/docs/plans/2026-08-02-skillopt-layered-training-impl.md` |
| 12 | 2026-08-02 | 全量 149 并发 8 · LLM 行为全面诊断（2026-08-02） | `avrag-rs/docs/engineering/2026-08-02-golden149-concurrency8-full-behavior-diagnosis.md` |
| 13 | 2026-08-02 | 全量 149 并发 8 · 根因深探（2026-08-02） | `avrag-rs/docs/engineering/2026-08-02-golden149-concurrency8-root-cause-deep-dive.md` |
| 14 | 2026-08-02 | 全量 149 并发 8 首跑 · 12 题非 PASS 诊断（2026-08-02） | `avrag-rs/docs/engineering/2026-08-02-golden149-concurrency8-nonpass-diagnosis.md` |
| 15 | 2026-08-02 | 全量 149 黄金集 · LLM 行为分析报告（2026-08-02） | `avrag-rs/docs/engineering/2026-08-02-golden149-llm-behavior-report.md` |
| 16 | 2026-08-02 | 全量黄金集回归诊断报告（2026-08-02） | `avrag-rs/docs/engineering/2026-08-02-golden149-regression-report.md` |
| 17 | 2026-08-02 | 架构加深优化计划（2026-08-02） | `docs/plans/2026-08-02-architecture-deepening-plan.md` |
| 18 | 2026-08-02 | 终答质检台标准化 · 实施文档（2026-08-02） | `avrag-rs/docs/plans/2026-08-02-final-answer-checkpoint-impl.md` |
| 19 | 2026-08-02 | 终答质检台标准化 · 验收指令（另开窗口） | `avrag-rs/docs/plans/2026-08-02-final-answer-checkpoint-acceptance.md` |
| 20 | 2026-08-02 | 解析管线重构：Office 直读 + PDF liteparse + markitdown 兜底 | `avrag-rs/docs/plans/2026-08-02-parser-pipeline-direct-readers.md` |
| 21 | 2026-08-03 | 2026-08-03 — 运行时动态质检：题型卡 + 分层埋点 + 证据闸 + salvage 重渲染 | `avrag-rs/docs/plans/2026-08-03-runtime-query-card-qc.md` |
| 22 | 2026-08-03 | Ingestion 提速改造：Qwen Responses 合一会话 + struct_tables 纯代码化 + Pandoc docx 源头控制 | `avrag-rs/docs/plans/2026-08-03-ingestion-gemini-session-struct-codeonly.md` |
| 23 | 2026-08-03 | Vector Graph RAG 评测体系设计（graph81 + 六基线） | `avrag-rs/docs/engineering/2026-08-03-vector-graph-rag-eval-design.md` |
| 24 | 2026-08-03 | 交接文档：SiliconFlow embedding/rerank 四件套迁移（2026-08-03） | `avrag-rs/docs/engineering/2026-08-03-siliconflow-migration-handover.md` |
| 25 | 2026-08-03 | 交接：Full149（bge-m3 重灌）行为诊断 + 已确认修改 | `avrag-rs/docs/engineering/2026-08-03-full149-bge-m3-behavior-and-fixes-handover.md` |
| 26 | 2026-08-03 | 迁移后未竟事项收口计划：密钥卫生 / 工作区提交 / review 欠账 | `avrag-rs/docs/plans/2026-08-03-post-migration-cleanup-plan.md` |
| 27 | 2026-08-04 | VGRAG 正式验收 + 未落地任务合并计划 + SkillOpt 分层训练就绪 | `avrag-rs/docs/engineering/2026-08-04-vgrag-accept-and-skillopt-merged-plan.md` |
| 28 | 2026-08-04 | pgvector 图 hop 验证门禁规格（G1 为主） | `avrag-rs/docs/engineering/2026-08-04-pgvector-graph-hop-g1-spec.md` |
| 29 | 2026-08-04 | 关 MM 检索 + VLM 插图文本化（2026-08-04） | `avrag-rs/docs/engineering/2026-08-04-mm-off-vlm-figure-text-plan.md` |
| 30 | 2026-08-05 | 2026-08-05 波次文档审查（遗漏 / BUG / 缺口 / 漂移） | `avrag-rs/docs/engineering/2026-08-05-wave-doc-review.md` |
| 31 | 2026-08-05 | S+L 邻并 × 多轮 P1+：冲突分析与统一方案 | `avrag-rs/docs/engineering/2026-08-05-s-plus-l-vs-p1-plus-conflict-and-unification.md` |
| 32 | 2026-08-05 | eval v2 标签：CORRECT_UNGROUNDED（结果合格、路径不合 RAG 规范） | `avrag-rs/docs/engineering/2026-08-05-eval-v2-correct-ungrounded-label-design.md` |
| 33 | 2026-08-05 | eval v2：`eval_gate=retrieval_primary`（开放综合 / 双读法） | `avrag-rs/docs/engineering/2026-08-05-eval-v2-retrieval-primary-gate.md` |
| 34 | 2026-08-05 | 多轮检索上下文管理：Evidence Pool × Notes × Model-visible Clearing | `avrag-rs/docs/engineering/2026-08-05-multi-round-retrieval-context-management-design.md` |
| 35 | 2026-08-05 | 架构加深计划 1–7（2026-08-05） | `docs/plans/2026-08-05-architecture-deepening-1-7-plan.md` |
| 36 | 2026-08-05 | 检索短名单 × 长名单邻接合并（cursor 邻域）设计 | `avrag-rs/docs/engineering/2026-08-05-retrieval-adjacent-shortlist-merge-design.md` |
| 37 | 2026-08-05 | 表计数多口径：揭露差异，不裁决唯一整数 | `avrag-rs/docs/engineering/2026-08-05-multi-caliber-table-count-policy.md` |
| 38 | 2026-08-05 | 解析管线：anydoc 广覆盖（除 PDF）+ liteparse PDF + 文本/代码兜底 | `avrag-rs/docs/plans/2026-08-05-parser-pipeline-anydoc.md` |
| 39 | 2026-08-06 | 2026-08-06 — Rerank style 粘连修复 + query-card 计算题 vs 文档数字题 | `avrag-rs/docs/plans/2026-08-06-rerank-style-sticky-and-querycard-calc.md` |
| 40 | 2026-08-06 | ADR-0010 前端叙事翻转与交互重构 — 开发文档 | `docs/plans/2026-08-06-adr0010-ui-overhaul-dev-doc.md` |
| 41 | 2026-08-06 | ADR-0010 本地测试问题记录( UI / 文案 / 页面逻辑) | `docs/plans/2026-08-06-adr0010-local-test-ui-issues.md` |
| 42 | 2026-08-06 | Ingestion 管线改造：原文均切窗口会话 + PS 合一 + Triplet 同链 + SaC 去 profile | `avrag-rs/docs/plans/2026-08-06-ingestion-window-session-ps-merge.md` |
| 43 | 2026-08-07 | 检索 → 合成 → verify 三环编排 | `avrag-rs/docs/engineering/2026-08-07-retrieve-synthesis-verify-loop-design.md` |
| 44 | 2026-08-07 | 检索 → 合成 → 短 Judge 三环编排 | `avrag-rs/docs/engineering/2026-08-07-retrieve-synthesis-judge-loop-design.md` |
| 45 | 2026-08-07 | 知识库 Skill 硬化 + 上下文保留（强制留存 / 宿主驱逐） | `avrag-rs/docs/engineering/2026-08-07-kb-skill-hardening-and-evidence-working-set-design.md` |
| 46 | 2026-08-07 | 证据敲除（Evidence Knockout） | `avrag-rs/docs/engineering/2026-08-07-evidence-knockout-design.md` |
| 47 | 2026-08-10 | 诊断：Harness / LLM / 用户 三角信道 vs 现网实现 | `docs/engineering/2026-08-10-harness-llm-user-channel-philosophy-diagnosis.md` |
| 48 | 2026-08-11 | B1 实测：DeepSeek 原生联网 vs 现网 Brave `client.web` | `docs/engineering/2026-08-11-deepseek-native-web-search-b1-probe.md` |
| 49 | 2026-08-11 | B2：DeepSeek web_search 接入 `client.web` | `docs/engineering/2026-08-11-deepseek-web-search-b2.md` |
| 50 | 2026-08-11 | CRW auto-scrape：DeepSeek web 后宿主读页 | `docs/engineering/2026-08-11-crw-auto-scrape.md` |
| 51 | 2026-08-11 | Context LM / Context OS — GEO & SEO 优化方案 | `docs/plans/2026-08-11-contextlm-geo-seo-optimization-plan.md` |
| 52 | 2026-08-11 | L0：检索 harness MCP 化 × 摄入契约开放 —— 设计草案 | `docs/plans/2026-08-11-harness-mcp-open-l0-design.md` |
| 53 | 2026-08-11 | Lead Agent + RAG/Web Workers 设计评估与迁移决断 | `docs/plans/2026-08-11-lead-rag-web-workers-design.md` |
| 54 | 2026-08-11 | Retrieve 效率：软基线回合 + 同块扇出引导 | `docs/engineering/2026-08-11-retrieve-pace-baseline-and-fanout.md` |
| 55 | 2026-08-11 | Search 模式瘦身：Host 直调 web + 薄 synthesis（RAG/dual 不变） | `docs/engineering/2026-08-11-search-mode-host-web-thin-loop.md` |
| 56 | 2026-08-11 | osv7 总体设计：Go 后端 × pi 核心 × 检索/摄入 MCP | `docs/plans/2026-08-11-osv7-go-rewrite-design.md` |
| 57 | 2026-08-11 | 交接：Search 延迟诊断 + Agent Loop 减轮次优化（进行中） | `docs/engineering/2026-08-11-search-latency-and-loop-efficiency-handoff.md` |
| 58 | 2026-08-11 | 减少 Agent Loop 轮次：产品落地（对照主流最佳实践） | `docs/engineering/2026-08-11-agent-loop-fewer-rounds-best-practices.md` |
| 59 | 2026-08-11 | 质量门禁对照表 — 单 agent / three-loop → Lead+Workers | `docs/engineering/2026-08-11-quality-gates-lead-workers-对照表.md` |

### E5 2026-08 下半 · 安全、并发、桌面端

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-08-12 | Google Search Console 接入清单（Context LM / Context OS） | `docs/plans/2026-08-12-gsc-onboarding-checklist.md` |
| 2 | 2026-08-12 | 百度搜索资源平台接入清单（Context LM / Context OS） | `docs/plans/2026-08-12-baidu-ziyuan-checklist.md` |
| 3 | 2026-08-13 | Windows 桌面客户端打包本机 E2E 方案 | `docs/plans/2026-08-13-windows-desktop-client-e2e-journey-design.md` |
| 4 | 2026-08-14 | Windows 桌面客户端 E2E PR-3 交接 | `docs/plans/2026-08-14-windows-desktop-client-e2e-pr3-handoff.md` |
| 5 | 2026-08-14 | Windows 桌面客户端 PR-4 产品对齐（Layer A） | `docs/plans/2026-08-14-windows-desktop-client-pr4-product-alignment.md` |
| 6 | 2026-08-14 | Windows 桌面客户端 产品对齐 + 真机验收 交接 | `docs/plans/2026-08-14-windows-desktop-client-acceptance-handoff.md` |
| 7 | 2026-08-15 | Desktop 云登录门 + 官方 Key 走余额 + 设置抽屉重设计 | `docs/plans/2026-08-15-desktop-cloud-login-official-keys.md` |
| 8 | 2026-08-15 | GEOHub 复检（2026-08-15）— 新发现缺口修复方案 | `docs/plans/2026-08-15-geohub-rediagnosis-fixes.md` |
| 9 | 2026-08-15 | Windows 沙箱 bridge 移植（TCP transport + Job Object）交接 | `docs/plans/2026-08-15-windows-sandbox-bridge-port-handoff.md` |
| 10 | 2026-08-16 | 交接：retrieve/synthesis 分模型 + lead_workers 事件日志 + facets 子检索（2026-08-16/17） | `docs/engineering/2026-08-16-retrieve-split-event-log-handoff.md` |
| 11 | 2026-08-18 | AI 产品安全修补计划（2026-08-18） | `docs/plans/2026-08-18-security-remediation-plan.md` |
| 12 | 2026-08-18 | AI 产品安全审查 — 框架与发现（2026-08-18） | `docs/engineering/2026-08-18-security-audit-ai-product.md` |
| 13 | 2026-08-18 | W0–W5 审查修复计划（2026-08-18） | `docs/plans/2026-08-18-security-review-fixes.md` |
| 14 | 2026-08-18 | 抗并发改造交接（W1–W5 已落地，W6 回归挂死未决） | `docs/engineering/2026-08-18-concurrency-hardening-handoff.md` |
| 15 | 2026-08-19 | 自 2026-08-10 以来的升级更新 | `docs/engineering/2026-08-19-updates-since-0810.md` |
| 16 | 2026-08-28 | 交接:ingestion/triplet 三模型基准 —— markitdown 保留决策 + 稳定 runner(2026-08-28) | `docs/engineering/2026-08-28-triplet-benchmark-markitdown-handoff.md` |
| 17 | 2026-08-31 | SUPERSEDED — Workspace「快聊」标签页（历史稿，不实施） | `docs/plans/2026-08-31-workspace-quickchat-tab-design.md` |

### E6 2026-09 · 前端 Rust 化、Chat-first、Subtex 与 VGI

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-09-01 | Context OS 英文公开面方案（English public surface） | `docs/plans/2026-09-01-contextlm-english-public-surface-plan.md` |
| 2 | 2026-09-01 | GEO/SEO 测量闭环 Runbook（D2 / D3） | `docs/plans/geo-seo-measurement-runbook.md` |
| 3 | 2026-09-01 | 法律文档英文翻译交接单（terms / privacy） | `docs/plans/2026-09-01-legal-en-translation-handoff.md` |
| 4 | 2026-09-02 | Chat-first Conversation × Workspace — 定稿设计 | `docs/plans/2026-09-02-chat-first-conversation-workspace-design.md` |
| 5 | 2026-09-02 | Chat-first W0–W1 实施交接（W0–W1 已完成，P0 尚未上线） | `docs/plans/2026-09-02-chat-first-w0-w1-handoff.md` |
| 6 | 2026-09-02 | Chat-first W2 实施编排（Session 文件闭环：Artifact/Binding、会话级 RAG、Snapshot/Evidence、完整删除） | `docs/plans/2026-09-02-chat-first-w2-implementation-plan.md` |
| 7 | 2026-09-02 | Context LM — 需求承接面 SEO 方案（Phase E · Demand Surface） | `docs/plans/2026-09-02-contextlm-demand-surface-seo-plan.md` |
| 8 | 2026-09-03 | Phase 0 可行性验证基准评估修正报告（Gate 0 审计重置） | `docs/plans/2026-09-03-phase-0-benchmark-report.md` |
| 9 | 2026-09-03 | Rust 前端迁移可行性与分层切换设计（Next.js → Leptos/Axum） | `docs/plans/2026-09-03-frontend-rust-migration-design.md` |
| 10 | 2026-09-03 | 前端全栈 Rust 迁移 PoC 现状审计与整改报告 | `docs/plans/2026-09-03-frontend-rust-migration-final-handoff.md` |
| 11 | 2026-09-03 | 前端全栈 Rust 迁移实施编排计划（Next.js → Leptos/Axum） | `docs/plans/2026-09-03-frontend-rust-migration-implementation-plan.md` |
| 12 | 2026-09-04 | Gate 0 benchmark charter（冻结口径；闸门已改观察） | `docs/plans/2026-09-04-frontend-rust-phase-0-gate0-benchmark-charter.md` |
| 13 | 2026-09-04 | Rust 前端 Phase 0：Browser Fetch/SSE + Leptos `/chat` 垂直切片任务 | `docs/plans/2026-09-04-frontend-rust-phase-0-browser-vertical-slice-task.md` |
| 14 | 2026-09-04 | Rust 前端 Phase 0：Gate 0 Next 同机对照（第一采集） | `docs/plans/2026-09-04-frontend-rust-phase-0-gate0-next-contrast-task.md` |
| 15 | 2026-09-04 | Rust 前端 Phase 0：Gate 0 release-like 再采 | `docs/plans/2026-09-04-frontend-rust-phase-0-gate0-release-collect-task.md` |
| 16 | 2026-09-04 | Rust 前端 Phase 0：Gate 0 同机性能对照（第一采集） | `docs/plans/2026-09-04-frontend-rust-phase-0-gate0-perf-task.md` |
| 17 | 2026-09-04 | Rust 前端 Phase 0：Gate 0 护栏改观察 + 整体对照 + 30 分钟堆 | `docs/plans/2026-09-04-frontend-rust-phase-0-gate0-overall-task.md` |
| 18 | 2026-09-04 | Rust 前端 Phase 0：Tauri 垂直切片 | `docs/plans/2026-09-04-frontend-rust-phase-0-tauri-vertical-slice-task.md` |
| 19 | 2026-09-04 | Rust 前端 Phase 0：live backend smoke | `docs/plans/2026-09-04-frontend-rust-phase-0-live-backend-smoke-task.md` |
| 20 | 2026-09-04 | Rust 前端 Phase 0：会话列表 + 历史加载 | `docs/plans/2026-09-04-frontend-rust-phase-0-session-history-task.md` |
| 21 | 2026-09-04 | Rust 前端 Phase 0：浏览器垂直切片交接文档 | `docs/plans/2026-09-04-frontend-rust-phase-0-browser-slice-handoff.md` |
| 22 | 2026-09-04 | 在线 Rust + 桌面 GPUI 交接（下一棒任务入口） | `docs/plans/2026-09-04-rust-web-gpui-desktop-handoff.md` |
| 23 | 2026-09-04 | 在线 Rust 优先 + 桌面 GPUI 全量对等 — 路线图与下一刀 | `docs/plans/2026-09-04-rust-web-first-gpui-parity-roadmap.md` |
| 24 | 2026-09-04 | 桌面 GPUI 第一刀：夹具 → 共用 reducer → 窗口 | `docs/plans/2026-09-04-desktop-gpui-chat-slice-task.md` |
| 25 | 2026-09-05 | D0.1 任务记录：桌面流解析修复与最小宿主库抽离 (`desktop/core`) | `docs/plans/2026-09-05-d0-1-desktop-stream-parsing-task.md` |
| 26 | 2026-09-05 | D0.2 任务记录:本地数据栈/产品生命周期/本地会话抽库 (desktop/core) | `docs/plans/2026-09-05-d0-2-host-extraction-task.md` |
| 27 | 2026-09-05 | D0.3 任务记录:documents/REST 代理/上传安全边界抽库 (desktop/core) | `docs/plans/2026-09-05-d0-3-api-documents-extraction-task.md` |
| 28 | 2026-09-05 | E0 任务记录：W2.4–W2.5 会话文件与 Scope 能力收尾 | `docs/plans/2026-09-05-e0-w2-files-scope-task.md` |
| 29 | 2026-09-05 | E1 任务记录：W1 验收补齐、全量路由矩阵盘点与编辑器风险分析 | `docs/plans/2026-09-05-e1-w1-acceptance-route-matrix-task.md` |
| 30 | 2026-09-05 | E3.1 任务记录：账号认证与设置路由族 (`/login`, `/register`, `/reset-password/*`, `/settings`) | `docs/plans/2026-09-05-e3-1-auth-settings-task.md` |
| 31 | 2026-09-05 | E3.2 任务记录：工作区控制台与持久知识库管理 (`/dashboard/*`) | `docs/plans/2026-09-05-e3-2-dashboard-workspace-task.md` |
| 32 | 2026-09-05 | E3.3 任务记录：分享中心、公开分享、分享者主页与工作区邀请 (`/share/*`, `/shared/*`, `/invite/*`) | `docs/plans/2026-09-05-e3-3-share-invite-task.md` |
| 33 | 2026-09-05 | E3.4 任务记录：商业交易、定价、充值、拦截墙与成功页面 (`/pricing`, `/upgrade/*`, `/desktop/buy`) | `docs/plans/2026-09-05-e3-4-billing-pricing-task.md` |
| 34 | 2026-09-05 | E3.5 任务记录：管理后台运维与应用内帮助 (`/admin/*`, `/help`, `/help/write`) | `docs/plans/2026-09-05-e3-5-admin-help-task.md` |
| 35 | 2026-09-05 | E4.1 任务记录：公开帮助与集成生态路由族 (`/help/faq`, `/help/compare`, `/help/api-access*`, `/int | `docs/plans/2026-09-05-e4-1-public-help-integrations-task.md` |
| 36 | 2026-09-05 | E4.2 任务记录：桌面产品与法务公开族 (`/desktop`, `/activate`, `/setup`, `/legal*`) | `docs/plans/2026-09-05-e4-2-desktop-legal-task.md` |
| 37 | 2026-09-05 | E4.3 任务记录：首页产品根、JSON-LD 与抓取协议 (`/`, `/llms.txt`, 百度站长验证) | `docs/plans/2026-09-05-e4-3-home-crawl-protocol-task.md` |
| 38 | 2026-09-05 | E4.4 任务记录:`/en/*` 英文公共站(13 端点,E4 收官) | `docs/plans/2026-09-05-e4-4-en-public-site-task.md` |
| 39 | 2026-09-05 | Rust 前端与桌面宿主库交接文档 (E0–E4.4 交付与下一棒指引) | `docs/plans/2026-09-05-e3-frontend-rust-handoff.md` |
| 40 | 2026-09-05 | Rust 在线优先与 GPUI 对等：开发执行计划 | `docs/plans/2026-09-05-development-execution-plan.md` |
| 41 | 2026-09-05 | Tiptap 富文本/Markdown 编辑器在 Leptos (Rust Web) 下的集成方案与风险评估 | `docs/engineering/2026-09-05-tiptap-editor-leptos-integration-analysis.md` |
| 42 | 2026-09-05 | W2.6 任务记录：model_role 与 Quick Chat BYOK 状态读取与切换 | `docs/plans/2026-09-05-w2-6-model-role-byok-task.md` |
| 43 | 2026-09-05 | W2.7 任务记录：Feedback 状态持久化、回答操作与引用补齐 | `docs/plans/2026-09-05-w2-7-feedback-actions-citations-task.md` |
| 44 | 2026-09-05 | W2.8 任务记录：Workspace 最小 Shell 内复用 ChatCanvas 与 Scope 增量叠加 | `docs/plans/2026-09-05-w2-8-workspace-chatcanvas-shell-task.md` |
| 45 | 2026-09-05 | W2.9 任务记录：会话/文件归属动作收尾与 Chat-first Gate 2 (G2) 达成 | `docs/plans/2026-09-05-w2-9-chat-first-gate2-task.md` |
| 46 | 2026-09-06 | Subtex M1 开发计划 —— 目录插件层首版闭环 | `docs/plans/2026-09-06-subtex-m1-dev-plan.md` |
| 47 | 2026-09-06 | frontend_rust 呈现层对齐（E5）：开发计划 | `docs/plans/2026-09-06-frontend-rust-ui-parity-plan.md` |
| 48 | 2026-09-07 | Subtex M2 / M3 —— 收件箱确认制 + credits 耗材账本 | `docs/plans/2026-09-07-subtex-m2-m3-dev-plan.md` |
| 49 | 2026-09-08 | Rust 前端 UI 升级：聊天首轮实施方案 | `docs/plans/2026-09-08-rust-ui-upgrade-plan.md` |
| 50 | 2026-09-09 | GPUI D1 聊天首批 | `docs/plans/2026-09-09-gpui-chat-task.md` |
| 51 | 2026-09-10 | GPUI D2 本机服务 | `docs/plans/2026-09-10-gpui-service-task.md` |
| 52 | 2026-09-10 | GPUI D3 知识路径 | `docs/plans/2026-09-10-gpui-workspace-task.md` |
| 53 | 2026-09-10 | GPUI 原生界面收口 | `docs/plans/2026-09-10-gpui-ui-finish.md` |
| 54 | 2026-09-10 | PRD v0.2：独立仓库树与 Agent 文档检索服务 | `docs/plans/2026-09-10-repository-tree-prd-v0.2.md` |
| 55 | 2026-09-10 | PRD v0.3：规则归档、仓库树与 Agent 文档检索服务 | `docs/plans/2026-09-10-repository-tree-prd-v0.3.md` |
| 56 | 2026-09-10 | PRD：Subtex 仓库树与 Agent 文档检索 | `docs/plans/2026-09-10-subtex-repository-tree-prd.md` |
| 57 | 2026-09-10 | VGI-RAG Hard-60 候选集准备记录 | `docs/plans/2026-09-10-vgi-rag-hard-benchmark-preparation.md` |
| 58 | 2026-09-10 | VGI-RAG 高难度测试集：现成基准调研与设计 | `docs/plans/2026-09-10-vgi-rag-hard-benchmark-research.md` |
| 59 | 2026-09-10 | VGI-RAG：新增 F 组产线 SAC 系统对照 | `docs/plans/2026-09-10-vgi-rag-sac-baseline-interface.md` |
| 60 | 2026-09-10 | 仓库树 PRD 独立技术评审 | `docs/reviews/2026-09-10-repository-tree-prd-independent-review.md` |
| 61 | 2026-09-10 | 仓库树先行原型交付记录 | `docs/plans/2026-09-10-repository-tree-prototype.md` |
| 62 | 2026-09-10 | 仓库树原型：128 题纯 RAG 评测 | `docs/plans/2026-09-10-repository-tree-rag128.md` |
| 63 | 2026-09-10 | 仓库树开发计划：基于 PRD v0.3 | `docs/plans/2026-09-10-repository-tree-development-plan.md` |
| 64 | 2026-09-10 | 仓库树语义图：20题增量实验方案 | `docs/plans/2026-09-10-repository-tree-semantic-graph-experiment.md` |
| 65 | 2026-09-10 | 仓库树＋语义图四组实验结论 | `docs/plans/2026-09-10-repository-tree-semantic-graph-results.md` |
| 66 | 2026-09-10 | 普通 Agent 与仓库树：典型 20 题对照实验方案 | `docs/plans/2026-09-10-repository-tree-controlled-experiment.md` |
| 67 | 2026-09-11 | VGI-RAG 分层检索与模块化消融交接（阶段二） | `docs/plans/2026-09-11-vgi-rag-layered-retrieval-handoff.md` |
| 68 | 2026-09-11 | VGI-RAG 原型与 Hard-60 评测交接 | `docs/plans/2026-09-11-vgi-rag-handoff.md` |
| 69 | 2026-09-11 | VGI-RAG 新原型：模块化设计与开发完成度检查 | `docs/plans/2026-09-11-vgi-rag-modular-prototype-audit.md` |
| 70 | 2026-09-11 | VGI-RAG 模块化原型实施记录 | `docs/plans/2026-09-11-vgi-rag-modular-implementation.md` |
| 71 | 2026-09-12 | VGI-RAG Challenge-20 题集交接 | `docs/plans/2026-09-12-vgi-rag-challenge20.md` |
| 72 | 2026-09-13 | Challenge-20 文档级 BM25 评审 | `docs/reviews/2026-09-13-challenge20-bm25-review.md` |
| 73 | 2026-09-13 | Challenge-20 文档语义树构建评审 | `docs/reviews/2026-09-13-challenge20-semantic-tree-build-review.md` |
| 74 | 2026-09-13 | Design Document Review: VGI-RAG Rust 重写设计（zg 对齐版） | `docs/reviews/2026-09-13-vgi-rag-rust-zg-aligned-design-review.md` |
| 75 | 2026-09-13 | VGI-RAG Challenge-20 树消融 run-9 正式分析 | `docs/plans/2026-09-13-vgi-rag-challenge20-tree-run9-analysis.md` |
| 76 | 2026-09-13 | VGI-RAG Rust 重写设计（zg 对齐版） | `docs/plans/2026-09-13-vgi-rag-rust-zg-aligned-design.md` |
| 77 | 2026-09-24 | 站群搜索平台接入与 AI 引用观测手册（2026-09-24） | `docs/plans/2026-09-24-search-platform-onboarding-runbook.md` |
| 78 | 2026-09-24 | 线上检索运行时范式升级计划 | `docs/plans/2026-09-24-online-retrieval-runtime-upgrade.md` |
| 79 | 2026-09-29 | 2026-09-29 前端 IA / UX 重构开发计划 | `docs/plans/2026-09-29-frontend-ia-ux-overhaul-plan.md` |

### E7 2026-10 · 线上范式升级与清理

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-10-11 | 检索降级语义、整文路径与解析状态事件——设计计划 | `docs/plans/2026-10-11-retrieval-degradation-status-events.md` |
| 2 | 2026-10-14 | 2026-10-14 通知改版发布物料与站点挂载审计 | `docs/plans/2026-10-14-notification-release-promo-and-site-mount-audit.md` |
| 3 | 2026-10-14 | Railway 式 AI 渠道设计：公开面差距分析与分层方案（railway-seo） | `docs/plans/2026-10-14-railway-seo.md` |
| 4 | 2026-10-23 | 废弃代码与资产清理计划（2026-10-23） | `docs/plans/2026-10-23-dead-code-and-drift-cleanup.md` |

### E8 2026-11 · White AI Workspace、官方示例与 GEO

| # | 日期 | 标题 | 原路径 |
|---|---|---|---|
| 1 | 2026-11-11 | 应用端 White AI Workspace 落地计划与执行记录 | `docs/plans/2026-11-11-app-white-ai-workspace-rollout.md` |
| 2 | 2026-11-12 | GLP-1 论文对比示例与 30 篇 CC BY 语料 | `docs/plans/2026-11-12-paper-comparison-demo.md` |
| 3 | 2026-11-12 | 视觉改版、官方示例与 SEO/GEO 交接 | `docs/plans/2026-11-12-visual-seo-handover.md`（**现行交接**，未删除） |

## 如何取回原文

移除前的原文保存在提交 `ed46af42` 中：

```bash
git show ed46af42:<原路径>      # 读取原文
git log --follow -- <原路径>  # 变更历史
```

删除范围可用 `git show --stat ed46af42` 复核。
