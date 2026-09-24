---
module: fused-arm
provides: fused 臂（vgi 检索系 ∪ atlas 导航系，embedding 允许）；确定性编译入口 focus；SAC_RUNTIME_V5；sac-fused.md 提示词
depends_on: [retrieval, atlas, sac, eval]
---

# Fused-Arm — 缝合怪：大入口编译管线 + 召回本位协议

agent 级评测臂 `ANSWER_EVAL_SAC=5|fused`。设计依据 [design-lessons](design-lessons.md)
统一因果模型：慢与错的主因是**记忆假设空间 ≫ 语料可核验覆盖 + 核验协议无降级出口**；
本臂把"约束基数探测→多路召回→读出"编成一条确定性大入口，把模型的自由留给拆解与变体
词生成，把"哪条腿先走"交给语料基数而非记忆。

embedding 立场：本轨**允许 embedding**（桌面可配置性是另一轨的问题），但只用**文档级**
——窗口级向量在此不承担召回主路。

## 架构

```
query
  │
  ▼
┌─ focus(query, k)  大入口（确定性编译，一次调用装完整管线）────────────┐
│ 1. atlas_route(query)        Jev 视图权重（topic/identity/episode/   │
│                              relation/lexical 概率分布）              │
│ 2. atlas_view(v, query, k)   按权重取 top 视图逐路签名近邻 → 候选池    │
│ 3. search(query) 缩小范围     文档级向量(qwen-flash 128k) + 文档级      │
│                             BM25(tantivy-docs) RRF，作用域 = 候选池   │
│                             ∪ 全库（两路都跑，避免视口漏召）           │
│ 4. rg(字面锚点) 精确定位      对幸存候选逐篇跑约束正则 → 行级证据        │
│ 返回: {route, regions, candidates[{doc_id, view_hits, search_rank,    │
│        literal_hits}], stats}                                        │
└──────────────────────────────────────────────────────────────────────┘
  │
  ▼
手动原语面仍全开（模型可脱离大入口自由编排）
```

"确定性编译"的含义：focus 内部的步序、扇出宽度、融合规则由 harness 固定写死；
模型只给 query 与可选锚点词。**模型不逐调 atlas 原语去拼路径**——618 系列的失败
证明逐步导航的每跳都是记忆填充的塌方点；一次编译完的管线没有中间决策面。

### focus 编译规则（钉死项）

`focus(query, anchors=None, k=50)` 的内部管线（`vgi focus`，单进程一次出包）：

1. `atlas_route(query)`：Jev 逐视图 Noul → `P={topic,identity,episode,relation}`。
   `confident = ∃p≥0.5`；选中视图 = `{v: p_v≥0.5}`（按 p 降序）；否则四视图全选、
   `route.mode="fallback"`（Jev 缺席同此）。
2. `qvec = qwen-flash(query)` 编码一次——视图签名与文档向量同编码器同空间，
   一次嵌入供全部后续腿。逐选中视图 `cosine_rank(k)` → 候选池 pool；
   `view_hits[d] = {view: rank}`。
3. 文档级混合检索两路执行：
   - `vlist` = qwen-flash 向量路 max_pool 后的 doc 序（≈文档级窗）；
   - `llist` = tantivy-docs BM25 doc 序（top 2000）；
   - `global = rrf_merge([vlist, llist], 60)`；
   - `scoped = rrf_merge([vlist∩pool, llist∩pool], 60)`——同一混合检索
     限域到候选池的第二次执行；
   - `order = wrrf([(global,1.0), (scoped,1.0)], k=60)`——两路等权，
     池内文档吃两路的票（缩小范围），池外文档由全库路兜底（防视口漏召）；
   - pool 内两路皆缺席的文档殿后，按 `(|view_hits| 降序, 最优视图 rank 升序,
     doc_id)` 排；`candidates = order[:k]`。
4. `rg(pattern, candidates)`：pattern = `anchors`（正则/词面锚），
   `anchors=None` 时派生 `(?i)(t1|t2|…)`——查询的 `\w{3,}` 实词去停用词
   ≤8 个；`literal_hits[d]` = 该 doc 命中行数。

返回：`{route: {mode, weights}, regions, candidates, stats}`。
`candidates` 元素 `{doc_id, view_hits, search_rank, literal_hits, leaf, parent}`；
`regions` = 候选的父区归并 `[{region_id, label, n, leaves:[{leaf_id,label,hits}]}]`
（父区按区内最优 search_rank 排序，≤10）；`stats` =
`{mode, views, weights, pool, n_global, n_scoped, anchors}`。

`search`（fused 臂内）= 文档级混合检索：`rrf_merge([qwen-flash 向量 doc 序,
tantivy-docs BM25 doc 序], 60)`，即 `vgi search --mode doc --profile qwen-flash`。
命中预览的热区在全文档上算（doc 级命中单元=整篇），`offset` = 热区起点。

## Interface（fused 臂 op 面）

    focus(query, anchors=None, k=50)
        -> {route, regions, candidates, stats}
        # 大入口。anchors 是可选正则/词面锚，喂第 4 步 rg 精确定位。
    search(query, for_=None, limit=30, terms=None)
        # 文档级向量 + 文档级 BM25 RRF。profile=qwen-flash。
        # 返回 hits/total_candidates/suppressed/term_stats/literal_check。
    grep(pattern, for_=None, limit=50)   # 全语料合取探针 + literal_check + class_enum
    rg(pattern, docs=None)               # None=全语料扫描；"candidates"=已知集；list=指定
    read(doc_id, offset=0)               # 自动窗口 + res.table 机械抽表 + nearby
    related(doc_id, k=10)                # 质心邻居（文档级向量）
    judge(targets, questions, task=None) # Jev 批量判筛/抬证据
    atlas() / atlas_docs / atlas_view / atlas_views / atlas_route
    atlas_regions / atlas_region / atlas_doc / atlas_viewport
        # 手动导航面全开——大入口之外的自由通道
    todo(text)                           # 单槽计划便签，跨轮唯一存活状态
    answer(text)                         # 仅出处闸（引用 doc_id 须已 read）

**Jev 的两处职责**：(a) 视窗路由——`atlas_route`/`atlas_viewport` 内的逐视图需求判定；
(b) 抬证据——`judge` 对候选池做批量支撑判定，把"值得读"的浮上来。
Jev 不裁决最终答案的真假——交付侧只有出处闸。

## 无敲除无证据本

- todo = 单槽文本计划（sac.md 的 `todo(text)` 形态），跨轮回显于状态块；
- **无 done/drop/log/span eviction**——618g 的"findings 是不是我写的"来源怀疑循环
  已证该机制双刃；
- **无 note/记事本**——证据簿记被证可被语义造假绕过，且与召回本位职责不符。

## 提示词（`prompts/sac-fused.md`）与旧臂的纠偏点

| typed/atlas 旧写法 | fused 写法 |
|---|---|
| "判定一律以 read 正文为准""凭记忆复述不算证据" | 召回职责：约束是检索向导；judge/read 是筛选与取出 |
| 候选→read→核验强闭包 | 拆解前置：每约束先探语料基数（matched/谓词命中/签名命中），基数最小的核验基底先行 |
| — | 语料定义候选空间：先枚举语料里存在什么类（atlas_docs/rg 结构签名/atlas_regions），记忆只当假设生成器 |
| 零命中换同义词再扫 | 漂移预案：零命中自动附 class_enum；另走 atlas_doc 同区文档、related 邻居——同事件证据跨体裁分布 |
| 未核验=不能交 | 降级交付合法：核验基底缺席时交"已证片段+盲区声明"，优先于超时白卷 |

## 编译产物

| 产物 | 状态 |
|---|---|
| `.vgi/zvec-docs-qwen-flash/`（101,677 窗 ≈ 文档级） | 已存在，只读复用为文档级向量路 |
| `.vgi/tantivy-docs/` 文档级 BM25 倒排 | **新建**：全文档无切块字段索引（title+text） |
| `.vgi/atlas.sqlite` 视图签名向量/区域 | 已存在，只读复用 |

## 与既有臂的边界

- harness `scripts/challenge20-answer-eval.py`：`SAC_FUSED` flag、`_SAC_SDK_V5`
  runtime、`_FUSED_OPS` 白名单、dispatch 接线、画像+视口注入扩展——已部分就位；
- `search` 的 `--profile` 目前硬编码 `bge-m3`，fused 需参数化为 `qwen-flash`
  （env `ANSWER_EVAL_PROFILE`，默认回退 bge-m3）；
- 事件/状态块/候选台账/判官全复用，不加新机制；
- 与 atlas 臂（SAC=4）并存互不干扰：不同 flag、不同 runtime、不同提示词文件。

## Worked example — focus 融合序

pool={B, C}（视图命中 B:topic#2、C:topic#5）；文档级两腿
`vlist=[A,B,C,D]`、`llist=[B,D,A]`，k=60：

    global = rrf([vlist, llist])
      A=1/61+1/63=0.0322664  B=1/62+1/61=0.0325224
      C=1/63=0.0158730       D=1/64+1/62=0.0317540
      → [B, A, D, C]
    scoped = rrf([[B,C], [B]])          # 两腿限域 pool
      B=1/61+1/61=0.0327868  C=1/62=0.0161290
      → [B, C]
    order = wrrf([(global,1), (scoped,1)])
      B=1/61+1/61=0.0327868  C=1/64+1/62=0.0317540
      A=1/62=0.0161290       D=1/63=0.0158730

**candidates = [B, C, A, D]**——C 因池内身份（scoped 第 2 票）压过全局
第 2 的 A：候选池收窄 + 全库兜底的语义由这个序表达。

## Anchor

**Input:** 上例两腿与 pool。  
**Expected:** `order=[B,C,A,D]`；`view_hits={B:{topic:2}, C:{topic:5}}`；
`search_rank` B=1、C=2、A=3、D=4。  
**Enforced by:** `test_anchors.py::test_fused_wrrf_order`

**Input:** 模型代码 `await focus("q", anchors="lap 1|collision")`。  
**Expected:** 计 1 次检索调用；返回包 `candidates` 的 doc_id 全部入候选
集（标签 `focus`）；`op_error` 名单不含 focus。  
**Enforced by:** `test_anchors.py::test_fused_focus_op`

**Input:** fused 臂代码 `await done("t1","f")` / `await note("x")`。  
**Expected:** `op_error`（本臂无 done/drop/log/note）。  
**Enforced by:** `test_anchors.py::test_fused_removed_ops`

## Eval 门

- Challenge-20 全题集（不止 618——其漏斗有调参污染）；arm label `sac-fused`；
- 对照组：sac-typed（SAC=2）、atlas（SAC=4）同模型同预算；
- 报告指标除答案正确率外，新增召回覆盖统计：evidence_ids 命中数 / read 数 /
  focus 首包命中率——本臂的评价重点是召回行为而非裁决行为。

## Open questions

- ~~`focus` 内 search 作用域的策略~~：已定——global/scoped 两次执行
  等权 wrrf（见编译规则 §3），配比留作调参面；
- 文档级 BM25 是否需要字段 boost（title 加权）——先用平权，看 618 类结构词题表现；
- judge 判筛深度 N：建议 20–50；
- 冒烟题：618 有对照轨迹但有污染——建议换一道全臂未中题做干净冒烟。
