---
module: retrieval
provides: rrf_merge, max_pool, search_vector, search_lexical, read, rg
depends_on: [corpus, token-batch, embed]
---

# Retrieval identity

M1 实现向量路 + read + rg；M2 接词法路（段落级 BM25）+ hybrid。禁止 18M `chunk_id` 和全库目录树 rg。

## Interface

    RankedList = [(doc_id, rank)]   # rank 从 1
    WindowHit = {uid, score}
    max_pool(hits: [WindowHit]) -> [(doc_id, score)]
    # 每文档取 max(score)；排序：score 降序，同分则 doc_id UTF-8 升序

    search_vector(query, window_k=10000) -> RankedList
    # 查询一条向量；ANN 取 window_k 个窗；max_pool；身份是 doc_id

    search_lexical(query, passage_k=20000) -> RankedList
    # 段落级 BM25；passage 分数 max_pool 到 doc_id（M2）

    rrf_merge(lists: [RankedList], k=60) -> [doc_id]   # 好到差；M1 不调用

    search(query, mode="vector"|"lexical"|"hybrid", rerank=0, rerank_backend="gte") -> RankedList
    # hybrid = rrf_merge([search_vector(q), search_lexical(q)], k=60)（M2）
    # rerank=N：对 RankedList 前 N 个 doc 做外部 rerank 重排（M2 后追加）
    # rerank_backend="jev"：同一 top-N 池改由 TypeSafe Jev 逐篇判定排序（实验臂）

    read(doc_id, char_offset, char_limit) -> {doc_id, offset, text, heading, url, char_len}

    rg(pattern, doc_ids: [doc_id], byte_budget) -> [Hit]
    Hit = {doc_id, char_offset, line, text}

    SearchHit = {doc_id, offset, lines, snippet}   # offset/lines/snippet 见「命中定位」（M4）
    search_hits(query, mode, rerank) -> [SearchHit]
    # search 的定位版：同序同集，每 doc 附带其最强命中单元的 char 位置与 ~600 字符片段

    related(doc_id, k=10) -> [{doc_id, score, url, snippet}]   # kNN 关联边（M4）
    # snippet = body 前 ~160 字符；score 越大越相似

评测与融合的身份永远是 `doc_id`。向量窗 `doc_id#batch` 先按文档聚合（默认 **max**），再进入排序或 RRF。

## Semantics

**max_pool.** 同一 `doc_id` 多窗只留最高分。排序：score 降序，同分 `doc_id` UTF-8。

**search_vector (M1).** 只走向量。`window_k` 默认 10000，保证 max_pool 后仍能填满 recall@1000。zvec cosine 的 `get_score` 是距离（越小越近）；入库 `max_pool` 前取负，当作相似度。

**RRF.** 对每个出现过的 `doc_id`：`score = Σ 1/(k + rank_L)`，只加它出现过的列表。排序：`score` 降序；同分则列表命中数降序；再则向量列表中的 rank 升序（不在向量列表则视为 +∞）；再则 `doc_id` UTF-8。

**search_lexical (M2).** 检索单元是 passage，不是整篇：对 `body` 的 raw token 流（`(?u)\b\w\w+\b`，含停用词）做滑窗，W=512、stride=448（重叠 64）；起点为 0, 448, 896, …，持续至 `start < max(n_tokens − 64, 1)`；passage 覆盖 raw token `[start, start+512)` 截到 n，落回原文 char 区间（首 token 起点到末 token 终点）。引擎 **tantivy**（进程内）：`doc_id` STRING stored，passage 文本 TEXT indexed-not-stored（默认分词，lowercase）；BM25 打分 k1=1.2、b=0.75（Lucene/tantivy 默认）。取 BM25 前 `passage_k`（默认 20000）个 passage，按 doc 取 max(score) 后排序：score 降序，同分 `doc_id` UTF-8——与 `max_pool` 同规则。索引目录 `.vgi/tantivy-passage/`。官方预构建 BM25 oracle 以 bm25s lucene 同参数在 Python 层标定（`scripts/bm25s_passage_oracle.py`），冻结对照见 `fixtures/challenge20-prior-frozen.json`。

**search hybrid (M2).** `rrf_merge([search_vector(q), search_lexical(q)], k=60)`。M2 门：Challenge-20 上 hybrid ≥ 本系统单路最优（bm25s 层预测：@100 0.237 > vector 0.211）。

**rerank（追加阶段）.** `rerank=N>0` 时：取 RankedList 前 N 个 `doc_id`，每 doc 送 `body` 前 1500 字符的摘要到 Bailian `gte-rerank-v2`（`POST …/services/rerank/text-rerank/text-rerank`，key 读 `DASHSCOPE_API_KEY`；按 ~90k 字符/请求分块），按 `relevance_score` 降序重排（同分保原序），N 之后的文档原序拼接。语义：只在 top-N 内重排——recall@k 仅当 k≤N 或 N>k 时可变（N=200 时 @100 可变、@1000 不变）。oracle 实测（`rerank-oracle-search-lists-challenge20.json`，N=200）：hybrid @100 0.236→0.268、vector @100 0.211→0.247；@5 基本持平——它修的是 100–200 区间的证据上浮，不救已错的头部。

**rerank_backend="jev"（追加阶段，实验臂）.** 同一 top-N 池不改摘录、不改拼接规则，只换判定器：每 doc 一次 `POST {JEV_ENDPOINT｜api.typesafe.ai/v1/systemone}`，`state={question, document_excerpt=body[:1500]}`，单问 `evidence` Noul（「该摘录是否含回答此问题的证据」；true=含可用于作答的信息，false=无关或仅同主题），按返回 `noul` 概率降序重排（同分保原序；判定失败的 doc 沉到已判块尾、内部相对序不变），N 之后原序拼接。key 读 `TYPESAFE_API_KEY`，模型 `jev-latest`（=jev-1.13.0）。并发 `JEV_WORKERS`（默认 8）线程分片调 HTTP。
  混合门——读向量臂 max_pool 分数（s1=榜首 cosine、s10=第 10 名）；mode=lexical 或 `--fake` 无可靠信号时恒判 N：
    s1 < 0.61 → 跳过（判了也白判：oracle 实测 s1≤0.607 的 7 题 recall@100 全为 0，证据不在池中）
    s1 ≥ 0.68 且 s1−s10 ≥ 0.10 → 浅判：有效 N 收紧为 `JEV_SHALLOW_N`（默认 50；头部已分出胜负，只验证不深排）
    否则 → 判满 N
  oracle 实测（`jev-mono-rerank-challenge20.json`，hybrid N=200、无门控）：@5 0.052→0.151、@10 0.078→0.219、@100 0.236→0.334、@1000 不变 0.507；优于同池 gte（@100 0.268），逐条切句的覆盖版无增量（@100 0.329）——整题判定已含条件核对。代价：每篇一请求，N=200 ≈ 200 req/题、25–30s/题（8 并发）、~$0.008/题输入费——评测工具口径。rerank 不产召回：门控跳过与池外证据是同一缺口，归召回侧。

**read.** 切在 `documents.body` 的 Unicode 标量偏移上：`chars().skip(offset).take(limit)`。越界得到前缀或空串，不是错误。未知 `doc_id` 失败。没有 `chunk_id`。`char_len` = 整篇 `body` 的字符数——窗口外还有多少正文对调用方可见。

**rg.** `doc_ids` 必填、非空。对列出的 `body` 做内存正则（等价于 scoped ripgrep）。`char_offset` 是匹配起点的 Unicode 标量下标；`line` 是该行（不含 `\n`）。累计 `line` 字节达到 `byte_budget` 则停。全库扫没有入口。

**紧凑命中.** `doc_id` + 短片段 + `char_offset` + `corpus_fp`，不是整篇 body。

**命中定位（M4，行级对齐 zg + 热区锚定）.** `search` 的每个返回 doc 附带 `offset`/`lines`/`snippet`：offset 是该 doc 最强命中单元在 `body` 里的 Unicode 标量起点；`lines` = 命中单元所在窗口在 doc 中的 1-based 行区间（窗口边界由 `window_offsets` 的 char_start 链推出，end = 下一窗口起点）；snippet = 行号化预览，锚定**窗口内查询词密度最高的 ~10 行块**（逐行统计去重词覆盖，滑窗取最大；单窗文档退化为全文最密区——否则预览永远是文档头），rank ≤9 时若热区不在文首则前置头 4 行 + `…`（身份锚点）；**上下文宽按 rank 放宽**（rank 0-2：前 4 后 10、上限 44 行；rank 3-9：前 1 后 5、上限 18 行；rank ≥10：仅热区前 5 行）。单元粒度各路不同——向量路：命中窗 `doc_id#batch` 的 `batch` 映射到 char 起点；词法路：passage 的 char 起点（`off`）；hybrid：取两路中排名更靠前一路的最佳单元，并列取向量路。**覆盖度重排**：hit 构建时对每文档的**命中窗口内**跑查询词覆盖计数（复用 qres），最终排序修正为 `1/(60+fused_pos) + 3.0·cov/词总数/60`——窗口内词覆盖等效两张 rank-0 票。动机：约束式查询的判别属性不在正文文本（"前 11 名全是胜者"是成绩表的性质），主题相似度排不到它，金标实测 #38→#9。窗口内计数而非全文档——长文档不能靠体积多吃词。doc **集合**与 `search` 一致，但 hits 序列为覆盖度修正后序（`search`/`eval` 保持基础融合序）。

**文档质心与 related（M4）.** `doc_centroid(d)` = 该 doc 全部 bge-m3 窗向量 fp16→f32 的均值，L2 归一化。存 zvec 集合 `zvec-centroids`（pk=doc_id，cosine），`vgi index --centroids` 从 `window_vectors` 派生重建，派生可弃。`related(doc_id, k)`：取该 doc 质心查 `zvec-centroids` top-(k+1)，**剔除自身**，score=−distance；返回 {doc_id, score, url, snippet(前 160 字符)}。语义是**平铺相似度关联边**（1 跳扩展），不做任何路由/层级——oracle 依据：`graph_oracle.py` 实测 top-200 命中的 top-30 邻居能覆盖 44/207 证据文档。

## Worked example — max_pool

    A#0 0.90, A#1 0.40, B#0 0.80, C#0 0.80

    A=0.90, B=0.80, C=0.80 → 顺序 A, B, C（B < C 于 UTF-8）

## Worked example — four documents

    vector ranks: A=1, B=2, C=3
    bm25   ranks: B=1, A=2, D=3
    k = 60

    score(A) = 1/61 + 1/62 = 0.032522474881015
    score(B) = 1/62 + 1/61 = 0.032522474881015
    score(C) = 1/63         = 0.015873015873016
    score(D) = 1/63         = 0.015873015873016

A 与 B 同分、都命中 2 列表；A 的向量 rank 更小 → A 在 B 前。C 在向量列表、D 不在 → C 在 D 前。

**结果顺序：A, B, C, D。**

read(`A`, offset=0, limit=5) 在 body=`hello` 上返回 `hello`；offset=1, limit=2 返回 `el`。rg 不带 `doc_ids` 被拒绝。pattern `ell` 在 `hello` 上：`char_offset=1`，`line=hello`。

## Worked example — 段落窗与 lexical pool

body 的 raw token 数 n=600：起点 0、448（448 < 600−64=536；896 ≥ 536 停）→ passage `[0,512)`、`[448,600)`，共 2 个。n=512 只有 `[0,512)`；n=513 为 `[0,512)`、`[448,513)`。

BM25 打分锚（Lucene 公式，k1=1.2、b=0.75，avgdl=13/3≈4.3333）：三篇文档 A=`machine learning is fun`（4 词）、B=`deep learning uses neural networks`（5 词）、C=`vector databases store embeddings`（4 词），查询 `learning`（df=2，N=3 → idf=ln(1+1.5/2.5)=0.4700036）：

    A: tf·(k1+1)/(tf + k1·(1−b+b·dl/avgdl)) = 2.2/2.13077 = 1.03249 → score 0.48527451
    B: 2.2/2.33846 = 0.94079                                    → score 0.44217447

**顺序 A, B**（同 tf 下短文档赢）。passage→doc 聚合复用 max_pool 规则：A#p0 12.0、A#p1 9.5、B#p0 11.0 → A=12.0、B=11.0 → `A,B`。

## Worked example — 命中定位与 related（M4）

passage char 偏移：body = `"aa "×600`（每个 raw token 3 字符，token i 起点 = 3i）：passage_spans(600)=`[(0,512),(448,600)]` → 两 passage 的 `off` = 0 与 **1344**（448×3）。

向量窗偏移：`batch` 映射 token 下标 `batch×7116`；`offset` = 该 token 重 encode 后的 char 起点。batch=2 → token 14232。

hybrid 命中来源：doc D 向量路 rank=3、词法路 rank=1 → hit 取词法路单元；若两路 rank 相等取向量路。

related：A 的窗向量 `[1,0,0,0]`、`[0,1,0,0]` → centroid = normalize([0.5,0.5,0,0]) = `[0.7071,0.7071,0,0]`；查询结果必剔除 A 自身。

## Anchor

**Input:** max_pool 上例。 **Expected:** `A,B,C`。  
**Input:** RRF 两路排名。 **Expected:** `["A","B","C","D"]`。  
**Input:** read hello 1,2。 **Expected:** `el`。  
**Input:** rg 空 `doc_ids`。 **Expected:** error。  
**Input:** passage 窗 n=600 / n=513。 **Expected:** `[(0,512),(448,600)]` / `[(0,512),(448,513)]`。  
**Input:** BM25 三文档查询 `learning`。 **Expected:** 顺序 `A,B`，score(A)≈0.48527451、score(B)≈0.44217447。  
**Input:** `"aa "×600` 的 passage char_off。 **Expected:** `[0, 1344]`。  
**Input:** batch=2 的 token 下标。 **Expected:** `14232`。  
**Input:** A 窗 `[1,0,0,0]`+`[0,1,0,0]` 的 centroid。 **Expected:** `[0.7071,0.7071,0,0]`；related(A) 不含 A。  
**Enforced by:** `test_anchors.py::test_max_pool_three_docs`, `test_rrf_four_docs`, `test_read_char_window`, `test_rg_requires_doc_ids`, `test_passage_windows`, `test_bm25_lucene_three_docs`, `test_passage_char_offsets`, `test_window_token_offset`, `test_centroid_related`
