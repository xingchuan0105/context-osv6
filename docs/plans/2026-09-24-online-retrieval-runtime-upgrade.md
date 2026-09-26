# 线上检索运行时范式升级计划

日期：2026-09-24。状态：进行中。上游决策：用户 2026-09-24 指令（本文件 §1 为其固化记录）。

**裁决追加（2026-09-26，已实施，spec 同步修订）**：① `judge` op 删除（工具/SDK/bridge/提示词全链移除）；Jev 查询期用法改为**候选弹性重排**。② verify 不做硬闸，靠 LLM 自觉（rag 模式 verify=false 维持）。③ **Lead+Workers 保留为主运行时**（开放问题 4 落定）：网络检索与三模式仍需 Lead 分配计划；jev-wiki 置换的只是 RAG Worker 检索路径；DAG 仅 stage_document 写节点。④ 记忆目标 = 指代消解（近几轮会话 + `client.history` 主动检索）+ 用户画像（Layer3）；现状即符合，长期记忆 store 为 Noop 空实现（待后续裁决）。⑤ 合成语言纪律入 lead-base：不写黑话、不写大白话，状语（中文）/副词（英文）从紧。同日另有查询词裁决：**检索词只由 LLM subquery 生成**，数据面不引入分词器整形（`3ed2f009` 撤销 jieba 方案）。

**裁决追加二（2026-09-26 晚，jev-wiki 代码对照后拍板，已实施）**：full-149 实测（纯词法题 63% PASS 且 16 个 RETRIEVAL_MISS 全在此；route 题 93% PASS 零失手）+ llm-wiki「无页级词法索引」结论（BM25 是 CJK 召回 47% 的弱通道）→ **`lexical` 从 LLM 工具面整体移除**（SDK 注册/bridge/提示词 ~15 文件全链；数据面与宿主后备路径暂留）。召回面收敛为 jev-wiki 本形：**route 首选（头部扁平加深 limit + Jev 重排兜底）→ read 取正文；grep＝rg 词面探针（分面定区、词面定名，候选区内带 doc_ids 为标准用法）**。M3 零命中拒绝从 lexical 平移到 grep（按 pattern 键）。评测 `RETRIEVAL_TOOLS` 补 `doc_read`（read 正文计入召回）。对照物：`/home/chuan/vgi-rs` 的 wiki-explore.py / wiki-nav.md（132/149 实证实现）。

进度：W0 完成（六组本地 commit）；W1 完成（`87317a38`）；W2 完成——`llm::jev` 客户端（`JEV_*` env，HK VPS 中转）、`facet_labels`/`chunk_facet`/`doc_facet` + `rag_text_chunks.body_offset/body_len`（migration 0091）、worker `facet_compile` 阶段（每 chunk 一次 34-noul 调用、失败即停止、span+sha256 复用）、`BillableFeature::Jev` 记账。待办：部署侧需填 `JEV_BASE_URL`（中继地址）。

## 1. 决策记录（已拍板）

1. **Jev-wiki 范式置换为线上检索运行时**：ingestion 不再做 embedding / summary / triplet / struct_tables 四类"识别存表"；检索运行期语义由 **Jev 判定**承担，形态对齐 `docs/vgi/llm-wiki.md`（编译期分面打标 + 运行期导航 ops）。
2. **ingestion 保留文档转换**：parse（markitdown / liteparse / anydoc / office-parser / **PaddleOCR** 扫描件与图片）→ DocumentIr → 切块。转换之外的 LLM/识别产物全部删除。
3. **入库索引 = 词法索引 + Jev 分面编译**：每 chunk 1 调 Jev 六轴 noul 打标 → `chunk_facet`（全分布不落阈）；分享/入库即"传文档 → 线上转换 → 切割 → 索引"。
4. **新商业模式**：线上 = 检索 + 知识库分享；线下 = MCP 提供 Jev 接入。计费项收敛为 **jev + llm 两项**；充值通道（Creem + Alipay 钱包）不变。
5. **会话运行时 DAG 化**：先做搜索与归纳分析，形成下一阶段文档；该文档同时落库为可检索/可分享的工作区文档。
6. **Windows 客户端取消**：`desktop/`（Tauri）、`desktop_gpui/`（GPUI 对等）、Windows E2E/sandbox 线全部终止；已完成的未提交成果已按用户确认丢弃（备份 `/tmp/desktop-discard-20260924.patch` + `/tmp/desktop-untracked-20260924.tgz`）。ADR-0011 桌面段随之修订。
7. **Subtex 与 VGI 均为检索范式探索的废案，jev-wiki 为唯一主线**：Subtex（目录插件 A 线，FTS+大纲+embedding 混合范式）与 VGI（`vgi-rs` 评测轨，atlas/fused/wiki 三臂实验）的产品化探索终止；jev-wiki 的范式（Jev 编译期判定 + 运行期导航 ops + 证据台账）作为唯一检索范式进入产品。VGI 的产出以规格与实测结论形式保留（`docs/vgi/`），`vgi-rs` 不向产品移植。
8. **网页 chat 入口继续做**：在线产品面 = chat-first 网页（frontend_rust/Leptos，E0–E4 已完成、71 路由挂载）；W5 切流与 X 删 `frontend_next` 仍是目标，chat 体验叠加在新检索运行时与 DAG 之上。
9. **历史任务处置**：repository-tree PRD（Windows 独立原型 + embedding 方案）随取消线作废；`2026-08-06-ingestion-window-session-ps-merge` 的 migration 0075 不再执行；Lead+Workers 的 dense/graph 通道随运行时置换下线；subtex M1–M3 计划终止；工作树中 `subtex.grep` 已随废案丢弃（2026-09-24，备份 `/tmp/subtex-grep-discard-20260924.patch`）。

## 2. 现状盘点（置换对象）

### 2.1 Ingestion 五阶段（`bins/worker/src/pipeline/document_pipeline/mod.rs`）

| 阶段 | 内容 | 处置 |
|---|---|---|
| 1 parse+validate | 文件 → DocumentIr（含 PaddleOCR 路由） | **保留** |
| 2 ir_project | IR → blocks 投影 | **保留** |
| 2.5 struct_tables | markdown → grids → supervision → per-doc duckdb + 表级证据入 PG | **删除**（`struct-supervision`、`duckdb-store`、`STRUCT_STORE_DIR`、`stage_struct_line_map` 连带） |
| 3 materialize | chunks、assets、multimodal、toc/profile 物化 | **保留切块**；profile/toc 的 LLM 产物部分随阶段 4 一起评估删除 |
| 4 windowed_ingestion_llm | profile+summary+triplet（`windowed_llm.rs`、`triplet_extraction.rs`、`predicate_normalize.rs`） | **删除** |
| 5 index | 检索索引替换：dense 向量（Milvus/pgvector）+ graph（实体/关系）+ 词法 | **删 dense+graph**，保留并改为"词法索引 + chunk_facet" |

连带删除面：`graph_index.rs`、`prompts/pipeline/triplet-extraction.*`、`prompts/templates/triplet-extraction-*`、summary/profile 相关 prompt 与 `doc_profile` 类表、entities/relations 表、struct evidence 表、`INGESTION_TRIPLET_ENABLED`/`TRIPLET_LLM_*`/`DENSE_BACKEND` 等 env、Milvus 服务依赖（`storage-milvus`）、pgvector 向量列（`storage-pgvector`）。

### 2.2 检索运行时工具面（`rag-core/src/runtime/tools/`）

| 工具 | 处置 |
|---|---|
| `lexical`（data-plane BM25） | **保留**——新范式的词法通道 |
| `doc_grep` / `doc_scan` / `doc_metadata` / `index_lookup` | **保留**——对应 wiki 轨 `rg`/`read`/`wiki_doc` |
| `dense` / `vgrag` / `graph` / `graph_augment` | **删除**（向量与图扩展通道） |
| `struct_query` | **删除**（DuckDB 表格问答） |
| `doc_summary` / `docwiki` | **删除或改造**——summary/overview 依赖 doc_profile 产物；替代品是 wiki 源记录页形态（title + lede 机械字段） |

新增 ops（命名待定，对齐 llm-wiki Navigator）：
- `route`：query 六轴 expected-answer 判定（1 调 Jev/题）→ chunk 级软匹配内积+idf → 段坐标候选
- `facet`：标签 posting list（θ 查询期旋钮）
- `rg`/`read`：原文兜底与段坐标读取（复用 `doc_grep`/`doc_scan` 的实现面）
- `judge`：sufficiency 判定（证据齐不齐）
- 证据台账：note/answer 逐字引文登记 + 出处机械校验（llm-wiki harness 机制产品化为 citation 层）

### 2.3 计费（`app-core/src/billing_domain.rs`、`app-billing`）

`BillableFeature` 现为 {Summary, Planner, Answer, Search, Chat, GraphExtraction}。收敛为 **{Jev, Llm}**：Jev = 分面编译 + route + judge 的 TypeSafe System One 调用；Llm = 会话/归纳/文档生成等其余模型调用。`map_feature` 全部重映射；钱包 hold/debit、用量流水结构不变；用量 UI 显示两项。

### 2.4 MCP 面（`transport-http/src/mcp/`）

现有：account / ingest / query / share / subtex（本机 opt-in `AVRAG_SUBTEX=1`）。升级后：
- **线下 MCP = Jev 接入层**：本机部署的 MCP 暴露 jev 能力（route/judge 判定 ops 与 llm 转发）。凭据双轨（规格 §6）：TypeSafe 官方 key = BYOK 本地直连不计费；contextlm 账户 key = 打平台 Jev 端点，验 key → 扣钱包 → 换官方 key → relay 出官方（contextlm 只中转 Jev，不接其他 LLM）。subtex 目录插件线已判为废案（§1-7），其 MCP plumbing（gateway/dispatch/工具注册）可复用为线下 MCP 的壳，检索范式不延续。
- 线上 MCP（workspace.*）随新运行时同步换底。

### 2.5 商业模式（ADR-0010 修订点）

- 保留：Workspace 为唯一持久知识容器；分享链接 → 公开 KB 问答；钱包充值（Creem + Alipay）。
- 修订：分享触发"上传 → 转换 → 切割 → 索引"（即新 ingestion）；计费项 = jev + llm；代购×1.5 叙述收敛为"官方模型代付"统一进 llm 项；分享名额/邀请制产品语义保留与否待 §6 问题 3。

## 3. 目标架构

```
上传/分享触发                     查询/会话触发
      │                                │
      ▼                                ▼
 parse → IR → chunks ──► 词法索引(BM25)   route/facet/rg/read ─┐
                     └─► Jev 分面编译 ──► chunk_facet          │ 证据台账
                                        judge(sufficiency) ──┘
                                                   │
                              ┌────────────────────┤
                              ▼                    ▼
                       归纳分析 (llm)        下一阶段文档
                              └────► 落库为 workspace 文档 → 回到检索面
```

- **编译期唯一模型调用 = Jev 分面**（~3.3K tok/篇量级，记 jev 项）；**查询期 Jev = route + judge**（记 jev 项）；**归纳/文档生成 = llm 项**。
- 证据纪律沿用 llm-wiki 评测结论：逐字引文 + 出处机械校验接入产品 citation 层；`gold_read → PASS` 的相关性说明**召回即天花板**——route/facet/rg 的池质量是第一优先级。

## 4. 波次计划与门禁

| 波次 | 范围 | 门禁 |
|---|---|---|
| W0 | 工作树收尾（用户逐项确认后按主题 commit）；本计划落 docs/README「进行中的计划」；产品规格冻结 `docs/design/2026-09-24-jev-wiki-runtime-spec.md` | 工作树干净、无夹带；规格锚点 A1–A8 可执行 |
| W1 | Ingestion 删识别层：stage 2.5/3.5/4 与 index 的 dense/graph 写入下线；管线收敛为 parse→IR→chunks(+词法)；相关 prompt/env/表清理 | `cargo test -p ingestion -p worker --lib` 绿；上传文档走完 ready；死表/死 env 清单核对 |
| W2 | Jev 客户端（复用 `ModelProviderConfig`，env `JEV_*` 指香港 VPS 中转）+ `chunk_facet`/`doc_facet`/`facet_labels` schema + `rag_text_chunks` 增 `body_offset`/`body_len` + worker 分面编译阶段（**失败即停止**，已拍板 §6-1） | 单篇文档编译出 chunk_facet 行；usage 台账正确记 jev |
| W3 | 运行时置换：route/facet/judge ops 落地；dense/vgrag/graph/graph_augment/struct_query/doc_summary/docwiki 删除；EvidencePack/citation 改吃段坐标+逐字引文 | 会话内 RAG 问答端到端可用；引用可回跳原文段 |
| W4 | 会话 DAG：搜索节点（route+rg+read+台账）→ 归纳分析节点 → 下一阶段文档节点（落库为 workspace 文档） | 一轮 DAG 产出文档且该文档可被 route 命中 |
| W5 | 计费收敛：`BillableFeature` → {Jev, Llm}；map_feature 重映射；用量展示两项 | 计费测试绿；老 feature 标签无残留路径 |
| W6 | 线下 MCP：jev 接入 tools（route/judge/llm 转发）+ 平台 Jev 端点（规格 §6.1 P0：contextlm key 鉴权→钱包扣费→换官方 key→relay；按 key 计费/调用/并发队列/会话区隔；`llm_usage_events + api_key_id`）+ BYOK 官方 key 直连路径；subtex 废案组件处置（§5） | MCP contract 测试绿；contextlm key 调用产生按 key 归属的 jev 流水（A9），BYOK 调用不经平台 |
| W7 | 服务与迁移：Milvus/pgvector 退役与部署面更新；存量文档处置（重索引或懒重建）；ADR-0012（本范式）+ ADR-0011/0010 修订 + docs/README 更新 | migration 测试；`docs/agent/wsl-services.md` 一致 |

横切约束：

- **不保留兼容层**：旧工具/表/env 随各波次直接删除（根 AGENTS「无向后兼容税」）。
- **prompt 纪律**：nav/judge/归纳等 LLM-facing 文案只落 `avrag-rs/prompts/**/*.md`，第三人称环境陈述。
- **每波次验证**：受影响 crate `cargo test -p <pkg> --lib`（jobs=2）；波尾 `scripts/test-l1.sh`（先报耗时获批）。
- **检索质量门禁**：产品 golden set（E2E-149 题集）在新运行时上重跑——llm-wiki 旧编译产物上为 132/149；本范式以**不低于该线**为合格线，且报告 gold_read 相关分解。
- **图谱**：结构改动当会话内 `code-review-graph update`。

## 5. 删除清单（跨波次汇总，执行时逐项核销）

- crates：`storage-milvus`、`duckdb-store`、`struct-supervision`、`storage-pgvector`（向量列部分）；`subtex-core`/`subtex-index`/`subtex-store-sqlite`/`subtexd` 与 `subtex.*` 工具面（废案线，W6 时核销：可复用的仅 MCP plumbing）
- worker：`graph_index.rs`、`windowed_llm.rs`、`triplet_extraction.rs`、`triplet_semantic_lint.rs`、`predicate_normalize.rs`、`document_pipeline/profile.rs`、`struct_stage.rs`（及 `remove_struct_store_files` 调用点）
- rag-core tools：`dense`、`vgrag`、`graph`、`graph_augment`、`struct_query`、`doc_summary`、`docwiki`（改造删除）
- prompts：`pipeline/triplet-extraction.system.md`、`templates/triplet-extraction-*`、summary/profile 相关、graph/struct/dense 工具描述
- 数据面：entities/relations、doc_profile/摘要文本、struct evidence、向量集合；STRUCT_STORE_DIR；Milvus 部署项
- env：`TRIPLET_LLM_*`、`INGESTION_TRIPLET_ENABLED`、`DENSE_BACKEND`、embedding/rerank 相关（保留期另有规定的除外）
- 前端：依赖 summary/graph 的文档卡片与工具展示（随 W3/W4 换形）
- 桌面线：`desktop/`、`desktop_gpui/`、Windows 脚本与 docs 段（已按 §1-6 处置，整删另批）

## 6. 开放问题（执行前逐项拍板）

1. ~~分面失败降级~~：**已定（2026-09-24）**——编译失败即停止，不降级；文档不就绪，可重试类错误随任务重试。
2. ~~**词法底物**~~（已核实，2026-09-24）：`data_plane.search_bm25` 底物在 `storage-pgvector`（PG 侧实现，含 CJK LIKE 回退路径）——词法通道复用、`chunk_facet` 落 PG 即可；遗留项仅是 crate 内向量列/向量索引的清理。
3. **ADR-0010 修订幅度**：分享名额/邀请码/代购叙述在 jev+llm 两项下的最终语义（建议：分享容器语义保留，计费只认两项流水）。
4. **Lead+Workers 去留**：W3 先换工具面（Lead 合成层保留）；W4 DAG 是否取代 Lead 的覆盖度裁决，还是 DAG 作为新 agent_type 与既有会话并存？（§1-5 倾向：DAG 为知识工作流主形态）
5. **存量文档**：删除语义产物后，已有文档是触发全量重索引（新管线重跑 parse→chunk→facet）还是懒重建？倾向提供一次性 reindex 批任务，复用既有 reindex 路径。
6. **「下一阶段文档」形态**：DAG 产物的类型（普通 document / 专门 stage_document 标记）与分享语义。
7. ~~**Jev 供应**~~：**已定（2026-09-24）**——OpenAI 兼容端点经香港 VPS 中转（`JEV_BASE_URL` 指中转地址）；不引入第二判定供应，失败即停止。配额/限流容量随实测复核。
8. ~~**工作树 `subtex.grep` 处置**~~：**已定（2026-09-24）——随废案丢弃**。工作树改动已回退，未跟踪文件已删除（备份 `/tmp/subtex-grep-discard-20260924.patch` + `/tmp/subtex-grep-untracked-20260924.tgz`）。wiki 运行时的 `rg` 兜底复用服务端 `doc_grep` 实现面，不依赖该组件。

## 7. 关联文档

- **产品规格**：`docs/design/2026-09-24-jev-wiki-runtime-spec.md`（W0 冻结对象：编译管线、schema、运行期 ops、DAG、readiness、计费映射、锚点 A1–A8）
- 范式来源与实测：`docs/vgi/llm-wiki.md`（编译管线、运行期 ops、评测数字）、`docs/vgi/research-jev-placement.md`（编译 vs rerank 决策）、`docs/vgi/research-tag-index.md`
- 被取代/修订：`docs/adr/0010-share-service-business-model.md`（计费项）、`docs/adr/0011-rust-web-gpui-desktop.md`（桌面段）、`docs/plans/2026-08-11-lead-rag-web-workers-design.md`（运行时编排）、`avrag-rs/docs/plans/2026-08-06-ingestion-window-session-ps-merge.md`（PS/triplet 合并，作废）
- 商业输入：`research/` 5 份 GTM 简报
- 现状依据：`avrag-rs/bins/worker/src/pipeline/document_pipeline/mod.rs`、`avrag-rs/crates/rag-core/src/runtime/tools/`、`avrag-rs/crates/app-core/src/billing_domain.rs`、`avrag-rs/crates/transport-http/src/mcp/catalog.rs`
