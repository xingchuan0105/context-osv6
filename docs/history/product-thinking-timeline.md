# 产品思路历程（2026-05 → 2026-10）

本文件是**蒸馏稿**：把 2026-05 至 2026-10 期间约 290 份计划 / 审查 / 交接文档，压缩成「时代 → 当时的判断 → 做了什么 → 为什么转向 → 留下了什么」。

读法：

- 原始文档一律已从工作树移除，逐份索引见 [`plan-ledger.md`](./plan-ledger.md)（含可 `git show` 的删除前提交号）。
- **ADR 是唯一保留的原始决策记录**（`docs/adr/`、`avrag-rs/docs/adr/`），本文提到决策时优先指向 ADR。
- 本文写的是「当时的想法」，不是当前规范。当前规范在 `AGENTS.md`、`docs/agent/`、`docs/design/`、`docs/vgi/`。
- 不与当前版本一致的历史判断**照样保留**——它们解释了为什么现在的形态是这样。

---

## E1 · 2026-03～06（更早的 03–05 为初始设计稿）　起步与代码质量治理

**当时的判断**：拿 Perplexity 的 Search-as-Code 当主要参照，先把 harness 立起来。

**做了什么**：Agent Harness 升级实施计划；SaC 借鉴分析与改造计划。

**转向**：6 月连续 20+ 份 Brooks 审计（健康度 / 技术债 / 架构 / 测试质量）把注意力从「加功能」拉到「减结构债」，并形成后来的 Solo Engineering Discipline——单人 + agent 协作要靠纪律而不是流程替代。

**留下**：`docs/engineering/SOLO_DISCIPLINE.md`、`docs/engineering/TEST_PYRAMID_DEDUP_MAP.md`。

## E2 · 2026-07 上半　RAG 质量、工程纪律、商业化

**当时的判断**：检索质量是产品核心；工程上「删复杂度」优于「再贴一层」。

**做了什么**：

- 检索：Graph 通道分析、LLM Prefix Cache、Vector Graph RAG、谓词归一化、Full116 离线诊断
- 结构：Thermo-Nuclear 多轮代码质量审查、拆 `StorageContext`、测试金字塔整顿、Product App 架构迁移（Composition Root + 用例服务）、**移除 org 概念 → workspace 成为唯一可复用容器**
- 商业：DeepSeek 风格用量计费、移除 Stripe、支付宝当面付
- 契约：Unified synthesis contract（`internal_answer_unified_v1`）定稿

**转向**：契约思路「LLM 写散文、服务端剥壳挂标」本身成了后续答案面设计的前提；但它**从未在任何 mode 启用**，2026-10-23 作为死代码删除（见文末教训）。

**留下**：`WORKSPACE_RENAME_DECISIONS_2026-07-09.md`、`INGESTION_AND_ORG_REMOVAL_UNIFIED_PLAN_2026-07-10.md`、`PRODUCT_APP_RESIDUAL_CLEANUP_PLAN_2026-07-10.md`。

## E3 · 2026-07 下半　编排器时代，以及它的自我否决

**当时的判断**：单条 ReAct 太浅，需要 Orchestrator + 通道子 agent + 共享证据库。

**做了什么**：Orchestrator O1 修复（引用 / 进度 i18n / worker 卫生）、ReAct Orchestrator + Shared Evidence Store（V2）、Option D「统一 Product Agent」两阶段、提示词工程优化、通道级持久 Worker、token 主预算。

**转向（07-30 定稿）**：**SaC SDK + 单 Agent** 取代编排器。多 agent 带来的提示词叠层、不可定位的失败、与 Option D 替身方案并存的漂移，超过它带来的分工收益。产品路径回到单 agent + 代码式检索；编排器代码随后物理删除（commit `7f2d182d`）。

**教训**：层数不等于能力；新旧范式并存期的漂移成本最高。

## E4 · 2026-08 上半　SaC 单 agent、质检台、Lead+Workers

**当时的判断**：终答质量靠「结构门」而不是更长的提示词。

**做了什么**：提示词工程重构、终答质检台标准化、运行时动态质检（题型卡 + 分层埋点 + 证据闸）、`struct-query`（DuckDB 表格查询）、ingestion 提速与解析管线（markitdown / anydoc / liteparse）、SiliconFlow embedding 迁移、Evidence Pool × Notes × model-visible clearing、短名单×长名单邻并检索、检索 → 合成 → 短 Judge 三环、证据敲除。

**转向（08-10/11）**：**Lead + RAG/Web Workers** 落地——检索与合成彻底分离，Lead 只写终答，宿主执行结构门；Search 模式瘦身（host 直调 web + 薄 synthesis）。**这就是当前线上形态。**

**留下**：`docs/engineering/2026-08-11-quality-gates-lead-workers-对照表.md` 的结论已并入 `docs/agent/product-apps.md`；Lead+Workers 由 ADR 记录。

## E5 · 2026-08 下半　安全、并发、桌面端

**做了什么**：AI 产品安全审查与修补（W0–W5）、抗并发改造（W1–W6，含 W6 回归挂死）、Windows 桌面客户端打包与 E2E、桌面云登录门 + 官方 key 走余额、Windows 沙箱 bridge 移植（TCP + Job Object）、retrieve/synthesis 分模型与 facets 子检索。

**隐含转向**：桌面端投入在 8–9 月达到峰值（Tauri → GPUI 全量对等），但它是**唯一一条最终被整体取消的产品线**，取消发生在 E6 之后（2026-10 确认，代码于 10-23 清理时删除）。

## E6 · 2026-09　前端 Rust 化、Chat-first、Subtex 与 VGI

**当时的判断**：Next.js + Rust 双栈维护成本过高；对话应是产品主轴。

**做了什么**：

- Chat-first Conversation × Workspace 定稿 + W0–W2（会话文件闭环、会话级 RAG、Snapshot/Evidence）
- Next.js → Leptos/Axum 全栈 Rust 迁移：Gate 0 同机对照（护栏改观察）、E0–E4 路由族逐族切换、Tiptap 编辑器集成评估
- Subtex 目录插件层（PRD v0.2/v0.3、M1–M3、仓库树原型、credits 耗材账本）
- GPUI D1–D3 与原生界面收口
- **VGI-RAG**：Hard-60 候选集、Challenge-20、模块化原型、树消融、Rust 重写设计

**转向**：9 月中重心从「客户端」移到「检索研究」（VGI-RAG），10 月确认桌面产品线取消。

**留下**：`docs/vgi/**`（VGI 文档即事实源）、`docs/plans/2026-09-06-directory-plugin-prd.md`（Subtex PRD，仍在 `docs/agent/product-apps.md` 中被引用）。

## E7 · 2026-10　线上范式升级与清理

**做了什么**：线上检索运行时范式升级、前端 IA/UX 重构、检索降级语义与整文路径解析状态事件、通知改版、Railway 式 AI 渠道公开面方案。

**10-23 清理（本文即其产物）**，四件事：

| 范围 | 内容 | 量级 |
|---|---|---|
| 历史资产 | `archive/`（4 棵历史前端实验树）、`osv7/`（Go 项目）、`docs-recovered-from-grok/`、`research/`、`design-md/`、根目录遗留 | −609 文件 |
| 误提交产物 | `osv7/bin` 下 11 个 Go 二进制 | −135 MB |
| 废弃代码 | `crates/storage-local`、`bins/client`（context-os-mcp）、`react_loop::message_queue`、`product_contract` 兼容层、三套 structured synthesis 契约、desktop 全树 + 11 个脚本；6 个零引用函数；17 个死 env 键 | −约 3 千行 |
| 环境资产 | VPS：3 个僵尸容器、4 个退役镜像、1 个死 systemd 单元、9 份 env 备份（2 份 644 含密钥）；本地：`dist/`(2.4G)、`output/`(672M)、`.worktrees/` | VPS 镜像 15→6；本地 −3.0 GB |

**明确保留**：ADR（不可改写）、线上发布的桌面安装包（`/releases/desktop`）、`docs/vgi/`、`docs/design/`、`docs/articles/`、`_reports/` 与 `spike/` 实测证据。

**结果**：git 跟踪 3515 → 2325 文件、约 202 MB → 31 MB；`cargo check --workspace` 干净，agent-loop 452 / app-chat 95 测试通过，线上零报错。

---

## 关键转折速查

| # | 时间 | 从 → 到 | 为什么 |
|---|---|---|---|
| 1 | 06-上 | 功能推进 → 结构债治理 | 20+ 份 Brooks 审计显示结构复杂度已成为主风险 |
| 2 | 07-10 | org 概念 → workspace 唯一容器 | org 与 workspace 语义重叠，权限与分享绕不清 |
| 3 | 07-13 | Stripe → DeepSeek 用量计费 + 支付宝 | 支付路径与计费口径要贴合真实 LLM 成本 |
| 4 | 07-30 | 多 agent 编排器 → SaC 单 agent | 提示词叠层与不可定位性 > 分工收益 |
| 5 | 08-07 | 单 agent → 检索/合成/短 Judge 三环 | 让「回答质量」可被结构门约束 |
| 6 | 08-11 | three-loop → Lead + Workers | 检索与合成分离后门禁可独立执行 |
| 7 | 09-03 | Next.js → Leptos/Axum | 双栈维护成本；先 Gate 0 实测再切 |
| 8 | 09-10 | 客户端为先 → 检索研究为先 | 桌面产品线在 10 月被取消，VGI-RAG 成为主线 |

## 已被删除的机制，与它们留下的教训

| 机制 | 周期 | 结局 | 教训 |
|---|---|---|---|
| Unified synthesis contract（`internal_answer_unified_v1` 等三套） | 07-15 设计 → 10-23 删除 | 从未有任何 mode 选择（`prose_only` 恒定） | 契约类机制落地时就接线；长期休眠的路径会被当成信仰而不敢删 |
| Orchestrator + 通道子 agent | 07-16 实施 → 07-30 否决 → 08-01 物理删除 | 被 SaC 单 agent 取代 | 层数不等于能力；并存期漂移最贵 |
| 桌面端（Tauri → GPUI） | 07-14 起步 → 10 取消 → 10-23 删除 | 源码含 25.7 MB mingw DLL 长期留在 git | 产品线取消要同步清理仓库资产，否则仓库膨胀 |
| Milvus 数据面 | 早期 → 08 迁 pgvector | 容器 9 天未清 | 引擎迁移要把运维资产一起收尾 |
| 引用标记的多种方言 | 各期 | 宿主改为全方言归一 + 兜底披露 | 不要让协议只活在提示词里 |

## 仍在生效的历史判断（别当历史一起丢掉）

- workspace 是唯一可复用 / 可管理 / 可分享的持久知识容器，不允许引入 notebook / 全局 KB 替身（E2）。
- LLM 面向的散文只写在 `prompts/**/*.md`，代码只负责装载与组装（E3 起）。
- 终答由结构门约束形态，而不是靠更长的提示词（E4）。
- 检索与合成分离，Lead 只写终答（E4）。
- 单人 + agent 协作靠纪律：本地 trunk、本地提交、部署只走 `scripts/deploy-*.sh`（E1）。
- VGI 以文档为事实源，代码从文档再生（E6）。
