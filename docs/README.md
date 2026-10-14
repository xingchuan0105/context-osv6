# docs/ 文档索引

本索引是文档体系的入口：告诉你哪些文档是**当前权威**、哪些是**历史记录**。
维护规则：新增现行参考文档时登记到「当前权威」；带日期戳的计划/审计/复盘属于时间点快照，无需登记，也无需随架构演进更新内容；文档被取代时在文首加 SUPERSEDED 横幅并在「已被取代」一节登记。（索引建立于 2026-08-02 文档体系梳理）

## 现行架构基线（2026-09-02 更新）

- **Agent-lane 现行：Lead + RAG/Web Workers**（显式 `capabilities[]`；Workers 只回 EvidencePack；Lead 合成与覆盖度裁决；无独立 verify 环；host 结构 re-brief≤1；每通道 1 Brief）。设计：`plans/2026-08-11-lead-rag-web-workers-design.md`（W0–W4 + 审查收尾已进 `agent-loop`）
- **SaC SDK** 下沉为 **RAG Worker** 短程执行引擎（dense/lexical/grep 等仍走沙箱）；2026-07-30 单 agent A2「无 worker」在 agent-lane **被本设计取代**
- **Product Apps + AppState 组合根**：T1–T8 法则生效。见根 `../AGENTS.md` + `agent/product-apps.md`
- **Workspace 是唯一可复用、可管理、可分享的持久知识容器**；Conversation 可直接归用户且 `workspace_id` 为空；无 org（T7/T8）。（Subtex 目录插件线 2026-09-24 判废案，PRD 仅作历史）
- **计费**：B2C 用户级；渠道 **Creem + Alipay**（Stripe 已移除）；**现行商业模式见 ADR-0010**（可分享 Workspace 名额 + 代购储值）；旧 token 滚动套餐 / 桌面买断见已取代 ADR-0004
- **检索桥**：沙箱↔宿主 fd 管道 RPC（`adr/0009-retrieval-bridge.md`）
- **代码情报工具**：code-review-graph（graphify 已退役，`agent/code-review-graph.md`）
- **UI 目标态（2026-09-24 修订）**：在线 Leptos + Axum（chat-first 网页为唯一产品面）；桌面线全部取消（Windows/GPUI 终止，ADR-0011 桌面段失效）。Next.js `frontend_next` 已随 W5 切流 + X 波删除。

## 当前权威文档（living references）

| 文档 | 内容 |
|---|---|
| `design/2026-09-24-jev-wiki-runtime-spec.md` | **检索运行时产品规格**（W0 冻结对象：编译管线 / chunk_facet schema / route·facet·rg·read·judge / 证据台账 / DAG / readiness / 计费映射 / 锚点 A1–A8） |
| ~~`plans/2026-09-06-directory-plugin-prd.md`~~ | Subtex 目录插件 PRD（2026-09-24 判废案，仅作历史记录） |
| `../AGENTS.md` | 仓库法则（优先级、prompt 规则、T1–T8、验证默认） |
| `agent/product-apps.md` | T1–T8 / workspace / org 完整条文 |
| `agent/code-review-graph.md` | code-review-graph 查询与更新规则 |
| `agent/wsl-services.md` | 服务、端口、VPS 假设 |
| `agent/rust-resources.md` | WSL cargo jobs/target 策略 |
| `agent/coding-behavior.md` | 长文行为准则（人类参考） |
| `engineering/SOLO_DISCIPLINE.md` | solo 本地主干纪律 |
| `engineering/frontend-visual-debt.md` | 前端视觉债登记册 |
| `engineering/TEST_PYRAMID_DEDUP_MAP.md` | 测试去重原则与标准语料约定 |
| `engineering/PROFILE_MEMORY_SCOPE_CHAT_SEARCH.md` | 产品决策：profile memory 仅 Chat+Search |
| `engineering/DEEPSEEK_STYLE_USAGE_BILLING_DESIGN_2026-07-13.md` | 旧 token 套餐用量语义（frozen）；**主商品已由 ADR-0010 翻转**，事件/计量可复用为钱包流水 |
| `adr/0010-share-service-business-model.md` | **现行商业模式**（可分享 Workspace、代购、邀请码；计费项叙述待按 ADR-0012 修订为 jev+llm 两项） |
| `adr/0011-rust-web-gpui-desktop.md` | **部分取代**（ADR-0012）：桌面段失效（客户端取消）；在线 Leptos 段继续有效 |
| `adr/0012-jev-wiki-retrieval-runtime.md` | **检索运行时范式**：Jev-wiki 唯一主线（无 embedding/summary/triplet/struct_tables；jev+llm 两项计费；会话 DAG） |
| `adr/0013-web-desktop-surface-removal.md` | **Web 下线桌面客户端公开面**（路由/入口/文案；`/desktop` 301→`/`；2026-09-29） |
| `adr/0014-help-docs-as-code.md` | **帮助文档内容模型**：仓库内 Markdown 中英成对、清单定义导航，HTML / `.md` / `llms.txt` / 搜索同源生成（2026-10-12） |
| `design/2026-10-12-help-docs-system.md` | **帮助文档系统重构设计**（现状审计、帮助壳、内容树、版式规格、P1/P2 分期；待执行） |
| `plans/2026-09-29-frontend-ia-ux-overhaul-plan.md` | **前端 IA/UX 重构开发计划**（B0–B13 批次；待执行） |
| ~~`plans/2026-09-04-rust-web-first-gpui-parity-roadmap.md`~~ | 路线图（轨道 D 桌面已取消；轨道 W 网页部分并入 09-05 执行队列） |
| `design/STYLE_BASELINE.md` | 现行视觉基线（Slate × Indigo，Canonical） |
| `design/PRODUCT_IA.md` | **登录后产品信息架构 v2 · Chat-first**（Jobs / Sitemap / Canonical / Shell；改导航前必读） |
| `design/PRODUCT_IA_AUDIT.md` | 产品 IA 审计（Path A 历史基线 + Chat-first v2 增补） |
| `plans/2026-09-02-chat-first-conversation-workspace-design.md` | **Chat-first 定稿**：普通 Conversation、会话文件、Workspace 升级、quick_chat/BYOK、引用与保留策略；W0–W1 实施交接见 `plans/2026-09-02-chat-first-w0-w1-handoff.md`；**W2 实施编排**（Artifact/Binding、会话级 RAG、Snapshot/Evidence、完整删除）见 `plans/2026-09-02-chat-first-w2-implementation-plan.md` |
| `desktop/RELEASE-AND-DOWNLOAD.md` | 桌面端构建/签名/发布 runbook（**v0.2+ 免费客户端**） |
| `desktop/VERSIONING.md` | 桌面 SemVer 与云端 API 兼容矩阵 |
| `desktop/SUPPORT-AND-SLA.md` | 桌面 vs 云端支持边界 |
| `desktop/SMOKE_CHECKLIST.md` | 客户端安装与本机栈冒烟清单（无激活墙） |
| `desktop/2026-08-10-v0.2.0-free-client-release.md` | **v0.2.0 免费客户端打包设计**（ADR-0010 对齐） |
| `desktop/2026-08-10-workspace-publish-b3b-design.md` | **Publish B3b 设计门禁**（本地→云；未全量实现） |
| `desktop/2026-08-04-portable-runtime-design.md` | **便携 PG+pgvector+Redis 捆绑设计**（装进 NSIS，无 Docker） |
| `desktop/LOCAL-CLIENT-MCP-CLI-AGENT-ACCESS.md` | **本机客户端 × Coding Agent**：MCP/CLI 能力矩阵、鉴权边界、P0/P1（建库/解析/问答/分享） |
| `release/desktop/2026-08-10-v0.2.0.md` | Desktop v0.2.0 release notes |
| `specs/usage-export-and-retention.md` | 用量导出与保留规格（Draft，与 ADR-0006 一致） |
| `../avrag-rs/docs/e2e-gates.md` | L1/L2/L3 E2E 门径语义（本目录外，生效中） |
| `engineering/2026-08-11-quality-gates-lead-workers-对照表.md` | **质量门禁对照表**：单 agent/three-loop → Lead+Workers（PackGate / Lead / verify 关 / 离线 eval） |
| `../avrag-rs/prompts/README.md` | prompt CDS 布局与撰写规则 |
| `../avrag-rs/prompts/loop/README.md` | loop 观察消息加载路径与规则 |
| `plans/2026-08-11-lead-rag-web-workers-design.md` | **Lead + Workers 定稿**（agent-lane 编排权威） |
| `plans/2026-08-11-contextlm-geo-seo-optimization-plan.md` | **Context LM 公开站 GEO/SEO 优化方案**（GEOHub 实测 + 分阶段 backlog） |
| `plans/geo-seo-briefs/` | GEOHub diagnose/seo/discover 复跑 brief（JSON） |

## 近期审计快照（时间点；未吸收进 AGENTS 前非强制）

- `engineering/2026-08-19-updates-since-0810.md` — **08-10～08-18 升级更新总览**（Lead+Workers、桌面 0.2→0.3、qwen_web、安全 W0–W5、relay/计费）
- `engineering/2026-08-18-security-audit-ai-product.md` — AI 产品安全审查（L0–L6）；修补编排见 `plans/2026-08-18-security-remediation-plan.md`
- `engineering/2026-08-10-harness-llm-user-channel-philosophy-diagnosis.md` — **Harness / LLM / 用户三角信道** vs 现网出站；主审复核通过；**§17 方案补丁**（verify 面 / ceiling 分叉 / 次数阈值）闭合后可开 P0

## 待评审设计

（仓库树系列于 2026-09-24 整体作废：Windows 客户端取消 + embedding 范式被 jev-wiki 取代；下列文档保留为历史记录）

- [仓库树产品 PRD v0.3](plans/2026-09-10-repository-tree-prd-v0.3.md) — 规则归档、原文树和 chunk 续读；Windows 原生、在线 embedding；先行原型已运行，正式能力待验收。
- [仓库树开发计划](plans/2026-09-10-repository-tree-development-plan.md) — W0–W8 首发、W9/P1 与 W10/P2；按用户要求先交付独立原型，正式 W0/V0 尚未关闭。
- [仓库树原型交付记录](plans/2026-09-10-repository-tree-prototype.md) — Windows 独立工程、启动入口、真实实现和验证证据、后续范围。
- [仓库树 128 题纯 RAG 评测](plans/2026-09-10-repository-tree-rag128.md) — 128/128 完成、123 PASS；含历史完整 SaC 对照，分开报告 128 题历史成绩与 119 道未变更题，披露引用和裁判差异。
- [普通 Agent 与仓库树对照实验](plans/2026-09-10-repository-tree-controlled-experiment.md) — 真实 grep／向量混合检索 × 平铺／树导航，典型 20 题各三次、共 240 个答案；四路各并发 2、总上限 8。独立 Windows 原型已完成240答案、统一评分和72例AI独立复核；尚未证实树导航有稳定质量增益，详见结论与指标。
- [仓库树独立版 PRD v0.2（前序方案）](plans/2026-09-10-repository-tree-prd-v0.2.md) — 独立技术选型、发布快照、chunk 顺序与续读契约；v0.3 将自动归档从非目标提升为核心功能，本稿保留供对照。
- [仓库树 PRD 独立技术评审](reviews/2026-09-10-repository-tree-prd-independent-review.md) — 11 项发现、SVD 评分退化推导、开源组件对比与 v0.2 修订依据。
- [Subtex 仓库树 PRD v0.1（前序集成方案）](plans/2026-09-10-subtex-repository-tree-prd.md) — 原稿保留供评审对照；其项目复用选型不构成 v0.2 独立技术决策。

## 进行中的计划

- `plans/2026-10-14-railway-seo.md` — **Railway 式 AI 渠道设计**：公开面四层 gap 分析（语料/机器可读/agent 可执行/无摩擦首值）+ 分期切片；接续 08-11 GEO 计划与 09-02 需求承接面（暂停）
- `plans/2026-09-24-online-retrieval-runtime-upgrade.md` — **线上检索运行时范式升级**（Jev-wiki 置换 embedding/summary/triplet/struct_tables；ingestion 只保留转换+词法+分面编译；计费收敛 jev+llm；会话 DAG；Windows 客户端取消）；产品规格 `design/2026-09-24-jev-wiki-runtime-spec.md`
- `vgi/README.md` — **VGI-RAG 设计文档 DAG**（docs 为源、代码再生）。过程：`vgi/AGENTS.md`。**2026-09-24 用户裁定：VGI 属检索范式探索废案，jev-wiki 范式进产品；本 DAG 不再推进，文档保留为规格与实测记录**
- ~~`plans/2026-09-07-subtex-m2-m3-dev-plan.md`~~ — **Subtex M2/M3 切片**（2026-09-24 裁定：Subtex 属检索范式探索废案，计划终止）
- ~~`plans/2026-09-06-subtex-m1-dev-plan.md`~~ — **Subtex M1 开发计划**（同上终止；上游 PRD `plans/2026-09-06-directory-plugin-prd.md` 同判废案）

- `plans/2026-09-05-development-execution-plan.md` — **当前执行队列**（2026-09-24 起部分失效：GPUI/桌面对等线已取消；chat-first/Leptos 网页与 W5 切流、X 删 Next 继续）
- ~~`plans/2026-09-04-rust-web-first-gpui-parity-roadmap.md`~~ — 在线 Rust + 桌面 GPUI 路线图（2026-09-24 起轨道 D 取消：Windows 客户端不做；轨道 W 的网页部分并入 09-05 执行队列继续）
- ~~`plans/2026-08-13-windows-desktop-client-e2e-journey-design.md`~~ — Windows 桌面客户端 E2E（2026-09-24 随客户端取消终止）
- `plans/2026-08-18-security-remediation-plan.md` — **AI 产品安全修补**（W0–W5 代码在工作区；P2-14 延期）
- `plans/2026-08-18-security-review-fixes.md` — **W0–W5 审查修复**（F1–F3 已落地；`--lib` 已过）
- ~~`plans/2026-08-15-windows-sandbox-bridge-port-handoff.md`~~ — Windows 沙箱 bridge 移植（2026-09-24 随客户端取消终止）
- `plans/2026-08-02-architecture-deepening-plan.md` — 架构深化 5 波（C1 doc-scope / C2 profile memory / C3 Alipay / C4 llm / C5 citations 等）
- ~~`../avrag-rs/docs/plans/2026-08-06-ingestion-window-session-ps-merge.md`~~ — ingestion 窗口会话 + PS/triplet 合链（2026-09-24 起作废：PS/triplet 随新范式整体删除，migration 0075 不执行）
- `../avrag-rs/docs/plans/2026-08-06-rerank-style-sticky-and-querycard-calc.md` — **Rerank style 粘连 + P-calc-ok + 外推/截断/天气/元数据提示**（2026-08-06 **已落地**）

## ADR 决策记录

| 文件 | 标题（文内编号） | 真实状态 |
|---|---|---|
| `adr/0001-user-level-billing-b2c.md` | 用户级计费 B2C | **现行**（Stripe 描述已过期，文首有注释） |
| `adr/0002-agent-decision-model-messenger-first.md` | messenger-first 决策模型 | **现行**（尾部两个 Related 链接已失效，已就地标注） |
| `adr/0003-router-policy-removal-and-auto-mode-subagents.md` | RouterPolicy 移除 | **部分取代**：删除决定有效；orchestrator+subagents 前瞻方向已被 SaC 单 agent 取代（文首有横幅） |
| `adr/0004-desktop-hybrid-business-model.md` | （文内题 "ADR 0003"）桌面混合商业模式 | **已被 ADR-0010 取代**（客户端买断 + SaaS token） |
| `adr/0010-share-service-business-model.md` | 分享服务商业模式 | **现行** Accepted（2026-08-05） |
| `adr/0011-rust-web-gpui-desktop.md` | 在线 Rust 前端 + 桌面全平台 GPUI | **部分取代**（ADR-0012，2026-09-24）：桌面段失效、在线段现行 |
| `adr/0012-jev-wiki-retrieval-runtime.md` | 检索运行时 = Jev-Wiki 范式 | **现行** Accepted（2026-09-24） |
| `adr/0013-web-desktop-surface-removal.md` | Web 前端下线桌面客户端公开面 | **现行** Accepted（2026-09-29） |
| `adr/0014-help-docs-as-code.md` | 帮助文档采用仓库内 Markdown（docs-as-code） | **现行** Accepted（2026-10-12） |
| `adr/0005-llm-provider-protocol-architecture.md` | （文内题 "ADR 0004"）LLM 四轴协议架构 | **现行**，Accepted（已实施） |
| `adr/0006-product-architecture-decisions-post-tn.md` | TN 后 13 条产品/架构裁决 | **现行**，最常被引用的决策文档 |
| `adr/0006-execute-plan-removal-inventory.md` | execute-plan 删除清单 | 已完成快照 |
| `adr/0006-write-heavytail-crate-split-plan.md` | write-core/heavytail 拆分 | 已完成快照 |
| `adr/0007-product-apps-composition-root.md` | Product Apps 组合根 | **现行**（Phase A/B 已落地） |
| `adr/0009-retrieval-bridge.md` | 检索桥（fd 管道 RPC） | **现行**（已落地） |

### ADR 编号已知问题（刻意保留，不要"修"）

- 存在三个编号 0006 的文件（post-tn / execute-plan / write-heavytail）。
- `0004-desktop-*.md` 文内标题为 "ADR 0003"、`0005-llm-*.md` 文内标题为 "ADR 0004"：历史编号碰撞，e2e 语料与审计文档引用了 "ADR-0004"，改名会破坏引用，故保留（决策见 `plans/2026-08-02-architecture-deepening-plan.md` §5）。
- 无 0008。
- `0010-share-service-business-model.md` 已占用；`0011` 已用于在线 Rust + GPUI 桌面；`0012`–`0014` 已用。新增 ADR 请使用 **0015** 起的编号。

## 已被取代（文首有 SUPERSEDED 横幅，仅作历史记录）

- VGI-RAG zg 对齐设计（被 `vgi/` DAG 取代，2026-09-14）：
  - `plans/2026-09-13-vgi-rag-rust-zg-aligned-design.md`
- Chat-first 定稿取代 Workspace 内「快聊」tab 提案（2026-09-02）：
  - `plans/2026-08-31-workspace-quickchat-tab-design.md`
  - `plans/mockups/2026-08-31-workspace-quickchat-tab.html`
- 商业模式（被 ADR-0010 分享服务取代，2026-08-05）：
  - `adr/0004-desktop-hybrid-business-model.md`（桌面买断 + SaaS token 托管）
  - 主商品意义上的 token 三档：`superpowers/specs/2026-06-07-pricing-tiers-revamp-design.md`（及 plan）；`engineering/DEEPSEEK_STYLE_USAGE_BILLING_DESIGN_2026-07-13.md` 仅保留计量公式参考
- orchestrator 时代（被 2026-07-30 SaC 单 agent 设计取代）：
  - `engineering/ORCHESTRATOR_SUBAGENT_CHAT_DESIGN_2026-07-16.md`
  - `engineering/ORCHESTRATOR_SUBAGENT_CHAT_PLAN_2026-07-16.md`
  - `engineering/ORCHESTRATOR_O1_FIX_PLAN_2026-07-17.md`
  - `engineering/ORCHESTRATOR_V2_REACT_EVIDENCE_STORE_DESIGN_2026-07-18.md`
  - `engineering/ORCHESTRATOR_HANDOFF_2026-07-18.md`
  - `engineering/GOLDEN_SET_ORCHESTRATOR_STATUS_2026-07-19.md`
  - `plans/2026-07-30-sac-six-fail-fix-plan.md`（关注点已被后续计划吸收）
- superpowers 旧架构：`superpowers/specs/2026-05-23-e2e-state-machine-prompt-validation-design.md`（v5 状态机已移除）、`superpowers/specs/2026-06-07-e2e-test-rearchitecture-for-v6-design.md`（notebook-first 被 T7 取代）
- superpowers 定价对（配额模型被 ADR-0006 #1 部分取代）：`superpowers/specs/2026-06-07-pricing-tiers-revamp-design.md`、`superpowers/plans/2026-06-07-pricing-tiers-revamp-plan.md`
- 根目录散件：`../DESIGN.md`（被 `design/STYLE_BASELINE.md` 取代）、`../CONTEXT.md`（自称 source-of-truth，已过期）

## 部分过期（主体仍有效，文首有注释）

- `engineering/CAPABILITIES_MULTISELECT_AND_USER_CONTEXT_DESIGN_2026-07-15.md` / `..._PLAN_2026-07-15.md` — 产品面有效；Runtime follow-on 指向已删除的 orchestrator
- `engineering/AGENT_PROGRESS_DISCLOSURE_DESIGN_2026-07-13.md` — WorkFact 机制有效；"四种模式" 中的 Write 已移除
- `design/UI_REVIEW_AND_VIBRANT_COLOR_PROPOSAL_2026-07-21.md` — 提案已被采纳（头部状态已更新）

## 历史记录区（dated snapshots，内容不随架构演进更新）

以下均为已完成的时间点记录，保留原样：测试金字塔/E2E 修复系列（2026-07-09～13）、TN 整改与 Product App 迁移系列（07-09～10）、WORKSPACE_RENAME_DECISIONS、org 移除与 ingestion 系列、计费实施记录（STRIPE_BILLING_REMOVAL / DEEPSEEK_USAGE_BILLING_DEV_PLAN / ALIPAY_F2F_INTEGRATION）、品牌/多站点/桌面 journey/视觉系统系列（07-10～14）、`_reports/`、`agent/ocr-review-2026-07-31*.md`、`plans/2026-07-30-prompt-cache-strategy.md`、`plans/2026-07-31-ocr-review-fix-plan.md`、`plans/2026-07-30-sac-sdk-single-agent-dev-plan.md`（执行记录，状态行已更新为已落地）、`engineering/UNIFIED_SYNTHESIS_CONTRACT_2026-07-15.md`（机制仍在代码中生效）。

## 本目录之外的文档位置

- `../avrag-rs/docs/` — 后端文档，有自己的索引 [`../avrag-rs/docs/README.md`](../avrag-rs/docs/README.md)（2026-08-02 已随本索引同步重写）
- `../docs-recovered-from-grok/` — 历史恢复档案（自称非当前决策依据）

## 文案总索引

- [`docs/copy-catalog/`](./copy-catalog/) — 产品 UI i18n 全文 + prompts 清单 + 内联/后端硬编码线索（集中改文案用）
