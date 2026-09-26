# Jev-Wiki 线上检索运行时 — 产品规格

日期：2026-09-24。状态：待评审（W0 冻结对象）。上游：`docs/plans/2026-09-24-online-retrieval-runtime-upgrade.md`（决策记录与波次）；范式来源与评测实测：`docs/vgi/llm-wiki.md`（本文件是其产品化规格，评测轨细节不重复）。

**修订（2026-09-26 用户裁决五条，已实施）**：① `judge` op 删除（工具与提示词全链移除）；Jev 的查询期用法改为**候选弹性重排**——召回无明确赢家时宿主强制按相关性重排候选（原理同 hybrid：六面筛选提供弹性，见 §3.4）。② verify 不做硬闸，靠 LLM 自觉。③ 主运行时维持 **Lead+Workers**（网络检索与三模式仍需 Lead 分配计划）；jev-wiki 置换的是 RAG Worker 检索路径，DAG 仅落地 stage_document 写节点。④ 记忆目标 = 指代消解（近几轮 + 主动检索历史）+ 用户画像。⑤ 合成加语言纪律（无黑话/无大白话，状语·副词从紧）。

本规格定义产品侧唯一检索范式：编译期 Jev 分面 + 词法索引；运行期 route/facet/rg/read 导航 + 候选弹性重排（§3.4）+ 证据台账；会话 DAG（搜索 → 归纳 → 下一阶段文档）。embedding / summary / triplet / struct_tables 不在本规格内（删除面见升级计划 §5）。

## 1. 术语与边界

- **判定单元 = chunk**：一切分面归属、路由命中、证据引用都落在段级 chunk 上，文档是聚合视图不是判定单位。
- **规范正文（canonical body）**：文档经转换管线产出的 markdown 正文，是 chunk 切分、`read` 回读、引文校验的唯一坐标系。PaddleOCR 产出同样归入该坐标系。
- **唯一知识容器 = workspace**：分面、词法、证据全部按 `owner_user_id` + `workspace_id` 作用域隔离；无第二知识容器。
- 非目标：wiki 页面物化（`d:`/`x:`/`f:` 页与 links 表是评测轨导航面，产品 v1 不物化——`facet` op 直接返回 posting list，源记录 = 既有 document 详情）、实体页、自由文本标签、第二判定供应。

## 2. 编译管线（入库路径）

```
上传/分享/ DAG 产物落库
        │
        ▼  转换（保留现有，零范式改动）
parse（markitdown / liteparse / anydoc / office-parser / PaddleOCR）
        → DocumentIr → 规范正文 markdown
        │
        ▼  切分（确定性，零模型）
chunk：段落归并 + 符号断句，≤2400 字符/块；
        每块记 body_span = (offset, len) ——规范正文的字符坐标
        │
        ├─► 词法索引：rag_text_chunks.text + search_vector（BM25，现有）
        │
        └─► Jev 分面编译：每 chunk 1 调 Jev（34 条 noul 打包）
            → chunk_facet 全分布（不落阈）→ doc_facet = MAX 派生聚合
```

### 2.1 chunk（确定性切分）

- 判定输入 = 规范正文 markdown。规则与评测轨一致：空行切块 → 贪心归并 ≤2400 字符 → 超限块内寻界（最后换行 → 最后句读符号 `。！？!?；;` → 2400 硬切）→ 去首尾空白。
- 每 chunk 必须携带 `body_span = (offset, len)`：**规范正文的字符坐标**，`read` 与引文校验的唯一依据。`source_locator`（page/bbox/paragraph_index 等）保留为 UI 回跳的格式附加信息，不承担定位语义。
- 确定性要求：同一 body 永远切出同一批 (seq, offset, len)。文档重解析（parse_run 变更）时按 span 对齐复用既有 chunk_facet 行（内容未变的段不重判）。

### 2.2 facet（Jev 分面编译）

- 判定语义：每轴每标签一条 noul ——「`<label>` 是否为该段的 PRIMARY characteristic（中心特征而非顺带提及）」；轴内标签独立为真（多选合法），轴空集 = 该分面不适用（合法空槽，非失败）。
- 判定输入 = {doc title, chunk 原文, part=seq/n}。无任何前置抽取；编译期唯一模型调用是 Jev。
- 存储：`chunk_facet` 存 34 行原始概率全分布（不落阈）；`doc_facet` = 按 doc 取 `MAX(p)` 的派生聚合，供文档详情与 facet 概览展示，非独立判定产物。
- 失败策略：**编译失败即停止，不降级**——分面是该范式的判定底物，无分面的「将就绪」文档不成立（2026-09-24 拍板，否决降级方案）。可重试类错误（5xx/超时/限流）随任务重试机制重跑，终态失败文档不就绪、不产生 jev 计费扣款。
- Jev 供应形态：OpenAI 兼容端点经**香港 VPS 中转**（`JEV_BASE_URL` 指向中转地址，无直连、无代码侧代理逻辑）；判定质量不达标不引入第二供应。

**六轴标签集（闭集，规格锁定，34 标签）**：

| axis | 通用问题 | 标签集 |
|---|---|---|
| subject | 段落中心是什么实体形态 | person · organization · place · work · event |
| domain | 属于哪个知识域 | politics · sports · arts · science · history · business · health · media · religion |
| form | 文本是什么体裁 | narrative · record · commentary · news · reference · guide |
| time | 时间结构 | point · span · series · lifespan |
| space | 地理适用范围 | local · regional · national · international · global |
| relation | 主导关系形态 | enumeration · comparison · lineage · transaction · contest |

标签文案与 noul 题面是 LLM-facing 资产，落 `avrag-rs/prompts/jev/facet-labels.md`（新增）；代码只读闭集定义。

### 2.3 Schema（PG，`storage-pgvector` 演进）

```sql
facet_labels(axis TEXT, label TEXT, PRIMARY KEY (axis, label));  -- 34 行闭集

chunk_facet(
    chunk_id      UUID NOT NULL REFERENCES rag_text_chunks(chunk_id),
    owner_user_id UUID NOT NULL,
    workspace_id  UUID,
    axis          TEXT NOT NULL,
    label         TEXT NOT NULL,
    p             REAL NOT NULL,
    parse_run_id  UUID NOT NULL,          -- span 对齐复用的判定键
    PRIMARY KEY (chunk_id, axis, label)
);
CREATE INDEX chunk_facet_posting
    ON chunk_facet (owner_user_id, workspace_id, axis, label, p DESC);

doc_facet(                                   -- chunk_facet 的 MAX 派生
    doc_id UUID NOT NULL, owner_user_id UUID NOT NULL, workspace_id UUID,
    axis TEXT NOT NULL, label TEXT NOT NULL, p REAL NOT NULL,
    PRIMARY KEY (doc_id, axis, label)
);
```

- `rag_text_chunks` 增列 `body_offset BIGINT`、`body_len BIGINT`（替代 char-span 缺位；`source_locator` 照旧）。`text_dense` 列与 HNSW 索引、以及 `rag_kg_*`/`rag_graph_passages`/`rag_multimodal_chunks.multimodal_dense` 随升级计划 §5 删除——本规格不包含它们。
- `documents.status` 既有语义承载 readiness（见 §5），不新增 `facet_state` 列——失败即停止下没有需要单独声明的分面子状态。

## 3. 运行期 ops（检索工具面）

工具面映射：新增 `route`、`facet`；`rg`/`read` 复用 `doc_grep`/`doc_scan` 实现面。**无独立 BM25 词法工具**（2026-09-26 裁决，对齐 llm-wiki「无页级词法索引」结论——BM25 层是实测弱通道，词面定位归 `grep`＝rg，语义召回归 `route`；产品侧 lexical 通道从 LLM 面移除，数据面实现留作宿主内部件）。dense/vgrag/graph/struct_query/doc_summary/docwiki 全部删除（升级计划 §2.2）。~~新增 judge~~（2026-09-26 裁决：judge 不作为模型可用 op 存在，其查询期角色由 §3.4 候选弹性重排承担）。

### 3.1 `route(query, theta=0.5, limit=50)` — 分面路由

1. query 打同构六轴判定（1 调 Jev/题），措辞为 **expected-answer**：判「能回答此问题的段落长什么样」，不是「这段文字关于什么」。
2. **软匹配非硬交集**：`score(chunk) = Σ_axis Σ_label qprob·chunk_p·idf(label)`；`idf` 分母为作用域内 chunk 总数。硬交集禁止——编译侧与查询侧对边际标签判定不可能逐点一致，每多一条硬约束多一个误杀面（评测轨实测教训）。
3. 候选池 = 作用域（workspace/doc_scope）内 ≥1 个 θ 命中标签的 chunk；按 score 降序返回 `{chunk_id, doc_id, offset, len, head, rank}`，扁平区段加深 `limit` 再翻。

### 3.2 `facet(axis, label, theta=0.5)` — posting list

返回作用域内该标签 p≥θ 的成员（doc+chunk 级，按 p 降序）。θ 是查询期旋钮（评测轨全量工作点 0.7；物化视图用 0.5），不落库。

### 3.3 `rg(pattern, doc_ids?)` / `read(doc_id, offset, len)` — 原文兜底

- `rg`：规范正文的字面/正则扫描；带 `doc_ids` 在 route 候选区内逐篇核验是标准用法；无 doc_ids 的全域扫描限量返回并声明截断。
- `read`：按 `body_span` 直取段原文，返回逐字文本 + 出处（doc_id、offset/len、`source_locator` 的 page/bbox 供 UI 回跳）。

### 3.4 候选弹性重排（Jev rerank，2026-09-26 裁决取代 judge op）

jev-wiki 无 hybrid 检索，但六面筛选可以提供 hybrid 同款的弹性：**route 候选头部无明确赢家时，宿主强制用 Jev 按相关性对候选重排**。触发与语义：

- 触发：route 软匹配候选 ≥2 且头部分数形态无明显赢家（adaptive-k 非陡峭）。
- 动作：一次 Jev 调用携带 N 个候选（1 调 N 问，候选正文按其 (doc_id, offset) 坐标取 400 字符摘要在 state 内），按相关性降序重排后回传；每条候选附 `rerank_p`。
- 失败语义：**fail-open 降级分面原序**——这是查询期增强，不是编译期底物，与 §2.2 的 fail-stop 相反。feature 计 `jev` 项（`jev_rerank`）。
- 与 wiki 轨的「头部扁平加深 limit 再翻 + rg 词面锁定」互补：提示词层保留加深指引，宿主层重排兜底；不触发重排（有明确赢家）不调 Jev。

### 3.5 证据台账（citation 层的产品契约）

- 每次 route/facet/rg/read 输出自动登记 `{eid, op, params, doc_id, chunk_id, span}`，eid 盖在每条工具输出首行。
- `note(eid, quote)`：quote 必须是该 eid 原文的**逐字片段**（空白折叠比对），机械校验拒绝非逐字——挡住记忆冒充证据。
- `answer(conclusion, claims)`：每条 claim 挂 note_ids 或内联 `{eid, quote}`；产品 citation 对象 = note 行的持久化投影（chunk_id + span + quote）。
- 协议条款：**sufficiency-before-efficiency**——召回相不施加成本压力，证据集齐后才谈效率；**信任编译结构**——分面是语料的穷尽坐标系（轴可空缺即合法），候选集即完整答案域，证据充分时直接作答，不对全语料过度核查。

## 4. 会话运行时 DAG

```
搜索节点                归纳分析节点              下一阶段文档节点
route/facet/rg/read  →  llm 综合（claims+台账）→  stage_document 落库
台账登记 + judge 门        │                        │
        └── 缺口回喂 ──────┘                        ▼
                                          走 §2 管线 → 可检索/可分享
```

- **搜索节点**：route 起手，facet 收窄，rg/read 取证据入台账；不足则带缺口回喂（有轮次/deadline 上限，超时按已有证据进归纳）。不设硬性 verify/judge 闸（2026-09-26 裁决②：靠模型自觉）。
- **归纳分析节点**：llm 调用（记 llm 项），输入 = 台账 + claims，输出结构化分析稿。
- **下一阶段文档节点**：分析稿落库为 workspace 文档（普通 document + `origin=dag_stage` 元数据标记），经 §2 管线切分编译——成为可检索、可分享的普通文档。DAG 产物与用户上传文档同权。
- DAG 与既有 Lead+Workers 会话的边界见 §8 开放问题；本规格只锁定 DAG 节点的输入输出契约。

## 5. Readiness 语义

| 状态 | 含义 |
|---|---|
| `processing` | 管线进行中（切块/词法/分面编译任一阶段） |
| `ready` | 切块 + 词法索引 + `chunk_facet` 编译全部完成，全部 ops 可用 |
| `failed` | 任一阶段失败（含 Jev 编译失败），按错误类别重试或终态失败 |

失败即停止：不存在「仅词法将就绪」的文档形态；route/facet 只作用于 `ready` 文档。`ready` 文档被路由命中即隐式声明分面已编译，工具面不做降级声明分支。

## 6. 计费映射（`BillableFeature` → {Jev, Llm}）

| 调用 | 计费项 |
|---|---|
| facet 编译（每 chunk 1 调）、route 判定（每题 1 调）、候选弹性重排（`jev_rerank`） | **jev** |
| 归纳分析、文档生成、会话作答、其余模型调用 | **llm** |

钱包 hold/debit、Creem/Alipay 充值、用量流水结构不变；`map_feature` 把旧标签（search/rag/chat/summary/…）全量重映射到两项，无第三桶。

**付费面按入口分两轨**（2026-09-24 拍板）：

- **线上产品**：对话维度扣费——会话内发生的 LLM 与 Jev 调用统一从宿主钱包扣，与上表映射一致。
- **线下 MCP**：`jev` 接入可配置两种 API key 二选一——
  - **TypeSafe 官方 key（BYOK）**：本地直连 `api.typesafe.ai`，平台不经手、不计费；
  - **contextlm 账户 key**（注册生成、可充值）：MCP 调用打向平台 Jev 端点，服务端验 key → 扣钱包 → 换平台官方 key → 经 loopback relay 出官方。**contextlm 只中转 Jev 这一项**，不提供其他 LLM 的中转接入。

### 6.1 平台 Jev 端点：按 key 区分（P0）

平台 Jev 端点对 contextlm key 必须实现四维区分；复用现有件，缺口见括号。

- **鉴权**：`Authorization: Bearer <contextlm key>` → `validate_workspace_api_key` 产 `AuthContext{owner_user_id, actor_id=key_id, rate_limit_rpm, permissions}`。TypeSafe 官方 key 格式（`apikey_*`）在本端点一律拒绝——官方 key 只配 BYOK 直连用途，平台不承认其为账户凭据。
- **计费**：流水与扣款归属 key 的 `owner_user_id` 钱包；`llm_usage_events` 增 `api_key_id` 列（actor 维度），同账户多 key 的用量可分 key 核算；`credential_source` 对该端点恒为 `official`（平台 key 出口）。
- **并发与队列**：每 key 在途并发帽 = 2（2026-09-24 拍板）+ 有界等待队列（超时上限）→ 队满或超时回 `429 + Retry-After`；另设全局上游并发帽护住 TypeSafe 侧。RPM 窗口沿用 `rate_limit_rpm`（Redis fixed-window 已有）。
- **会话区隔**：隔离边界 = key → `owner_user_id`——MCP 会话上下文、usage 流水 `session_id`/`api_key_id` 归属、可访问资源（workspace 作用域）均以 key 为边。不同 key 间无共享会话状态；同账户不同 key 共享钱包但流水按 `api_key_id` 可拆。Jev 转发本身无跨调用服务端状态。

## 7. 分享、入库与线下 MCP

- **分享触发 = 入库触发**：上传文档 → §2 管线 → `ready`（含分面编译）→ 可分享。分享链接的公开问答走同一运行期 ops（workspace 作用域换成 share 作用域），jev/llm 流水记分享宿主账户。
- **线下 MCP = Jev 接入层**：暴露 route/judge 判定 ops 与 llm 转发；不复制本规格的数据面（不建本地第二语料/分面库），本地调用转发线上运行时。凭据双轨见 §6：官方 key 直连不计费；contextlm key 经平台端点鉴权扣钱包。
- **Jev 出口**：服务端到 `api.typesafe.ai` 的统一出口是 VPS loopback nginx relay（`deploy/nginx/jev-relay.conf`，127.0.0.1:8091，不持 key、透传 Authorization）。平台官方 key 只存在于 `/etc/avrag-rs/avrag.env`，由服务端在转发时注入；contextlm key 永不直连官方。

## 8. 验收锚点

| # | Input | Expected | Enforced by |
|---|---|---|---|
| A1 | 同一规范正文两次切分 | 相同 (seq, offset, len) 序列；每块 ≤2400 字符、块界在段落/符号边界 | worker chunk 单测 |
| A2 | facet 编译 1 chunk | `chunk_facet` 恰 34 行原始 p；`doc_facet` 为 MAX 派生；空轴不写行但轴空集合法 | worker facet 单测 |
| A3 | route 命中 | 返回 `{chunk_id, doc_id, offset, len, head, rank}`；`read` 按 span 回读与原文逐字一致 | rag-core 契约测试 |
| A4 | `note(eid, quote)` | quote 非该 eid 原文逐字片段（空白折叠比对）→ 校验拒绝 | citation 契约测试 |
| A5 | Jev 编译失败 | ingestion 任务失败（可重试类随重试重跑）；文档不进入 `ready`；失败调用不扣钱包 | worker facet 失败测试 |
| A6 | DAG 一轮 | stage_document 落库并经 §2 管线后可被 route 命中 | 会话 DAG 集成测试 |
| A7 | 质量门 | E2E-149 golden set 在新运行时 ≥132/149，附 gold_read→PASS 分解（llm-wiki 旧产物基线） | E2E 评测（长任务，需批准） |
| A8 | 计费 | facet/route/rerank 调用产生 jev 流水；归纳/作答产生 llm 流水；无第三类 feature 残留 | app-billing 测试 |
| A9 | 按 key 区分（P0） | contextlm key 调平台 Jev 端点：流水带 `api_key_id` 归属 owner 钱包；官方 `apikey_*` key 被拒；并发帽内 N+1 调排队、溢出 429+Retry-After；key A 的会话/资源对 key B 不可见 | transport-http 契约测试 + app-billing 测试 |

## 9. Worked example — workspace 内三篇文档

    文档 A：「Oliver Mtukudzi 生平」人物稿（workspace W，doc_id=dA）
    文档 B：「2020 Portuguese Grand Prix」赛果页（doc_id=dB）
    文档 C：论坛帖，正文顺带提及 Oliver Mtukudzi（doc_id=dC）

- 切分：A → chunks {dA:0 (offset=0,len=1820), dA:1 (offset=1820,len=940)}；body_span 切片是正文连续非空覆盖。
- 假定编译判定（p 为原始分布）：dA:0 → subject:{person:.9,event:.1}, domain:{arts:.8}, form:{reference:.7}, time:{lifespan:.8}；dB:0 → {event:.95, sports:.9, reference:.7, point:.85, contest:.8}；dC:0 → {person:.6, arts:.5, commentary:.8}。`chunk_facet` 各存 34 行全分布；`doc_facet(dA)` 取各块 MAX。
- `route("津巴布韦音乐家的生平")`：expected-answer 判定点亮 {subject:person, domain:arts, form:reference|narrative, time:lifespan} → 软匹配排序 dA:0 居首 → `read(dA, 0, 1820)` 取段 → `note(e1, "…逐字引文…")` 登记 → judge 判充分 → 归纳作答，citation 回跳 (dA, offset 0)。
- `facet(domain, arts, 0.5)` 在 W 作用域返回成员 {dA:0, dC:0, …}（dB 不在域内）；`rg("Mtukudzi", [dA,dC])` 在候选区做名称级锁定。
- C 篇分面弱（仅 person:.6）但 rg 兜底仍能名称级命中——wiki 是增益层，rg 是合法兜底。

## 10. 开放问题（随实现拍板，不阻塞 W0 冻结）

1. ~~DAG 与 Lead+Workers 的关系~~：**已裁决（2026-09-26）**——Lead+Workers 保留为主运行时（网络检索与三模式仍需 Lead 分配计划）；jev-wiki 置换的是 RAG Worker 检索路径，DAG 仅落地 `stage_document` 写节点，不建独立 DAG 执行运行时。
2. 存量文档迁移：一次性 reindex 批任务（倾向）vs 懒重建（升级计划 §6-5）。
3. stage_document 的 UI/分享语义细节（类型标记已锁定，展示形态待定）。
4. ~~Jev 供应降级口径~~：**已定**——失败即停止，不降级、无第二判定供应；Jev 端点走香港 VPS 中转。
5. ADR-0010 分享名额/邀请码语义在两项计费下的最终叙述。
