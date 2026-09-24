# ADR 0012: 检索运行时 = Jev-Wiki 范式（无 embedding/summary/triplet/struct_tables）

## Status

**Accepted** — 2026-09-24 业主拍板（指令原文见升级计划 §1 固化记录）。

- 计划：[`plans/2026-09-24-online-retrieval-runtime-upgrade.md`](../plans/2026-09-24-online-retrieval-runtime-upgrade.md)（W0–W7 波次与删除清单）
- 规格：[`design/2026-09-24-jev-wiki-runtime-spec.md`](../design/2026-09-24-jev-wiki-runtime-spec.md)（编译管线、schema、运行期 ops、DAG、锚点）
- 范式来源与实测：`docs/vgi/llm-wiki.md`、`docs/vgi/research-jev-placement.md`

**Supersedes：**

- ingestion 的 embedding / doc summary·profile / triplet·graph / struct_tables 四类「识别存表」产物及其检索通道（dense/vgrag/graph/graph_augment/struct_query/doc_summary/docwiki）
- `avrag-rs/docs/plans/2026-08-06-ingestion-window-session-ps-merge.md`（PS/triplet 合链计划作废，migration 0075 不执行）
- Subtex 目录插件与 VGI 评测轨作为检索范式的产品化探索（均判废案；Subtex 仅 MCP plumbing 可复用）
- 仓库树 PRD 系列（Windows 独立原型 + embedding 方案，随客户端取消作废）
- ADR-0011 的桌面段（见下）；`docs/adr/0010-share-service-business-model.md` 的计费项叙述（修订另批，见升级计划 §6-3）

**Does not supersede：**

- ingestion 文档转换层（markitdown/liteparse/anydoc/office-parser + PaddleOCR）与确定性切块
- Workspace 唯一知识容器、`owner_user_id` 归属、Creem + Alipay 充值、钱包 hold/debit 结构
- 在线 Leptos 网页 chat 路线（ADR-0011 在线段继续；W5 切流与删 `frontend_next` 仍是目标）

## Context

1. **旧范式的成本-收益失衡**：四类注入产物（embedding/summary/triplet/struct_tables）在编译期消耗大量模型调用与存储，但评测轨实测（`docs/vgi/llm-wiki.md`，E2E-149）显示：导航层召回即答案天花板——`gold_read → PASS = 11/11`，答案侧核验已不是主瓶颈。语义产物没能把召回抬过词法+导航的组合。
2. **llm-wiki 评测轨证据**：无向量的 Jev 编译范式（段级六轴分面 + route/facet/rg/read/judge + 证据台账）在仅文档侧工具下拿到 132/149（88.6%）；历史最佳 141 的差值集中在能力边界题（纯 web/时间/通用知识）而非语料内检索。
3. **产品形态收敛**：Windows 客户端取消后，产品面 = 线上检索/知识库分享 + 线下 MCP（Jev 接入）+ 网页 chat。embedding 的本地部署约束随之消失，但范式本身的召回质量与成本结构（编译 ~$14/10 万篇、route ~$0.00004/题）在线上同样占优。
4. **计费简化**：旧 `BillableFeature` 六项（Chat/Search/Answer/Summary/Planner/GraphExtraction）是旧产物 taxonomy 的映射；新范式下模型调用只有两类语义——Jev 判定与其余 LLM，计费收敛为 {jev, llm} 两项。

## Decision

1. **检索运行时 = Jev-Wiki 范式，唯一主线**。编译期：每 chunk 1 调 Jev 六轴 noul 分面（34 标签闭集，全分布落 `chunk_facet` 不落阈）；词法索引（BM25）并行。运行期：`route`（expected-answer 软匹配内积+idf）/ `facet`（posting list）/ `rg` / `read`（body_span 段坐标）/ `judge`（sufficiency）+ 证据台账（逐字引文 + 出处机械校验）。
2. **ingestion 收敛为转换管线**：parse → DocumentIr → chunks(+body_span) → 词法 + 分面编译。四类识别存表及其表/prompt/env/工具面随波次直接删除，不留兼容层。
3. **会话运行时 DAG 化**：搜索节点（route/facet/rg/read + 台账 + judge 门）→ 归纳分析（llm）→ 下一阶段文档落库为普通 workspace 文档（`origin=dag_stage`），走同一管线回到检索面。
4. **商业模式**：线上 = 检索 + 知识库分享（分享触发 = 入库触发，走同一管线）；线下 = MCP Jev 接入层（route/judge ops + llm 转发，账户凭据计费）。`BillableFeature` 收敛为 `{Jev, Llm}`；充值通道不变。
5. **Subtex、VGI 判废案**。`subtex-*`/`subtexd`/`subtex.*` 工具面与 `vgi-rs` 不向产品移植；MCP gateway/dispatch 壳可复用。VGI 文档（`docs/vgi/`）保留为规格与实测记录。
6. **Windows 客户端取消**。`desktop/`、`desktop_gpui/`、Windows E2E/sandbox 线终止；未提交成果已丢弃（备份 `/tmp/desktop-discard-20260924.*`）。ADR-0011 桌面段随之失效，在线 Leptos 段继续有效。

## Consequences

- 模型调用语义收敛为两类，计费/用量/代购叙述全部重映射；`map_feature` 与用量 UI 需同步。
- `chunk_facet` 成为新的结构依赖：Jev 供应（TYPESAFE_API_KEY）是检索质量的上游依赖；降级路径 = `facet_state=degraded` 仅词法就绪，不引入弱判定模型。
- 证据纪律（逐字引文 + 机械校验）产品化为 citation 层契约——这是新范式相对旧注入范式的核心质量资产，不得弱化为自由文本引用。
- 向量基础设施（`storage-milvus`、`storage-pgvector` 向量列/HNSW、`rag_kg_*`、`rag_graph_passages`、DuckDB struct store）随 W1/W7 退役；存量文档重索引或懒重建待定（升级计划 §6-5）。
- 召回质量门 = E2E-149 golden set 重跑 ≥132/149（旧产物基线），附 gold_read→PASS 分解。

## Non-goals

- 不物化 wiki 页面/双向链接（`d:`/`x:`/`f:` 页与 links 表是评测轨导航面；产品 v1 `facet` op 直返 posting list，源记录 = document 详情）。
- 不引入第二判定供应或本地小模型降级（评测结论：弱判定质量不合格）。
- 不为 Subtex/VGI 留产品兼容层或双轨检索。
- 不在本 ADR 批准 `frontend_next` 删除时点（随 W5 切流另批）。
