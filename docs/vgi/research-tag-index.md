# Jev 全量打标与标签索引结构调研（BrowseComp-Plus / VGI）

日期：2026-09-20。问题：能否用 Jev/TypeSafe 为固定的 100,195 文档语料离线生成足够有区分度的元数据标签以辅助 agentic 检索，以及该用什么索引结构存放、搜索这些标签。结论先行：**机制上可行且便宜（批量 Nouls/Choice，单请求摊薄 state，全语料约 $10–50、小时级），但"标签提升本语料 recall"没有任何对口实证——已有证据只支持"受控词表 + faceted 过滤在多约束实体识别任务中有价值"，不支持"自由生成标签"；索引上用 tantivy 现有的 `Facet`/`STRING`+`FAST` 字段即可，B+树只适合做词典和单值范围索引，不是 postings 的替代品，100K 文档远未到需要分布式引擎的量级。建议：先小样本 spike 测标签精度与 df 分布，再决定是否进索引；标签一律作为可选 filter / rerank feature，不做强制路由——这正好绕开 research-non-llm-structures.md 已判死的"主题聚类路由"陷阱。**

背景锚点：语料 `documents(doc_id, body, heading, url)`，`heading` 全空、无时间戳、无文档间链接（[corpus.md](corpus.md)）；现有栈 = tantivy passage BM25 + bge-m3 窗向量 + zvec doc centroid + RRF(k=60) + Jev rerank PoC（[retrieval.md](retrieval.md)）；19/20 题证据跨主题、语料刻意含 hard negatives；非 LLM 聚类/主题标签已被判定无 recall 证据（[research-non-llm-structures.md](research-non-llm-structures.md) §3）。

## 1. TypeSafe/Jev 能力核查（A）

来源统一为 docs.typesafe.ai（`llms.txt` 索引页：<https://docs.typesafe.ai/llms.txt>；各页面均为官方文档，版本以页面标注为准——hierarchical cookbook 用 `jev-1.12`，api 示例用 `jev-latest`，parallel-questions 价格标注"as of 2026-09"）。

### 1.1 原语与请求语义

- **原语**（<https://docs.typesafe.ai/primitives.md>）：`Choice` = 固定集合选一，返回所选项 + **全分布概率** + confidence；`Score` = 有序谱（≤10 级），返回概率加权均值 + confidence；`Noul` = 单条 yes/no 命题，返回一个 yes 概率（<https://docs.typesafe.ai/primitives/noul.md>，**无独立 confidence 字段**，0.5 附近即模糊）。
- **一请求多问题**：同一 `state` 下多题独立求值、按调用方 id 返回；问题应原子化；**有依赖的问题必须放到后续请求**（"Dependent questions require a later request; independent questions should be batched"——primitives.md）。一次请求的问题数受共享 token 预算约束而非固定条数上限：primitives.md 写 ~32,000 tokens / ~150,000 英文字符；models.md 对 `jev-1.13.0` 写 64k 总额 / 32k 限 state+最长单题——**以模型版本为准**。
- **批量经济学**（<https://docs.typesafe.ai/cookbooks/parallel_questions.md>）：13 题（8 Noul + 2 Choice + 3 Score）对同一 53,777 字符文档——批量 1 次 $0.000497 / 0.27s vs 13 次 $0.006090 / 2.71s，**批量便宜 12.2×、快 10.0×**，且答案无变化。文档越长摊薄越明显（state 每次重复计费）。
- **confidence 语义**（<https://docs.typesafe.ai/confidence.md>）：confidence 反映分布集中度，**不是正确率**；概率本身经 RLCD 训练标定（<https://docs.typesafe.ai/introduction/machine-learning-primer.md>："0.8 的预测应约 80% 成立"——群体层面校准，不保证单条）。

**对打标的含义**：多标签分类的自然形态 = **每文档一请求、K 个独立 Noul**（每标签一条命题，criteria 写清边界），或若干 Choice（每 facet 一题）。这正是官方 `classifying_rag_passages` cookbook 的 pattern——每条 passage 同时判 relevant / usable / contradiction / prompt-injection 四个独立 Noul 再按阈值路由（<https://docs.typesafe.ai/cookbooks/classifying_rag_passages.md>）。

### 1.2 层级分类的实际实现

<https://docs.typesafe.ai/cookbooks/hierarchical_classification.md>（`jev-1.12`，对 CPC / Shopify taxonomy / MeSH / 代码库层级做实测）：

- **taxonomy 放应用侧**（state/code 里的数据结构），不是模型资产；每层的兄弟节点集合构成一道 **Choice** 的 criteria（选项 = 该父节点的直接子节点）。
- **层间依赖 → 层间请求**：选了父节点才知道下一层的子节点集，所以深度优先展开时每层一次调用；同一 beam 内多条路径的兄弟选择可以并行进同一请求。
- **greedy 会不可恢复地走错**：beam-3 在示例中找回 4/4 目标叶节点，greedy 只有 2/4；路径分 = 各边概率的几何均值 `prod(p_i)^(1/d)`。
- 该 cookbook 的目标是**单叶路径分类**，不是多标签打标——树状 taxonomy 下的 multi-label 需要"每层允许多分支"的变体，官方没有现成方案（推断/无对口证据）。

**对本任务的含义**：若要层级标签（如 entity_type 二级体系），taxonomy 我们自己持有、逐层 Choice；若只要 flat facets，直接并行 Noul/Choice 更简单——**不建议让 Jev 自由生成 taxonomy 路径字符串**（理由见 §2.3）。

### 1.3 "打标/enrichment"专题 cookbook 盘点

`llms.txt` 列出的 cookbook 中**没有**通用"tagging / metadata enrichment"页面；最接近的三个：

- `autoresearch_feature_discovery`（<https://docs.typesafe.ai/cookbooks/autoresearch_feature_discovery.md>）：LLM **提议问题**、Jev 对每行文本回答、答案成数值特征列喂 CatBoost——2,000 条 wine review × 38 题（29 Score + 9 Noul）→ 67 列特征，held-out RMSE 3.09（均值基线）→1.77。这是"问题即特征"的闭环先例，等价于受控 tagger 的离线生成。
- `semantic_find`（<https://docs.typesafe.ai/cookbooks/semantic_find.md>）：Choice 可对有限候选集（示例 = GitHub ToS 切成 **218 行 id**）做概率排序，但**概率和为 1 → 需要独立 Noul 判"答案是否存在"**；同一页面注明 **Choice 单题上限 255 个选项**（更大集合需两级 Choice）；阈值必须在自己的数据上调。
- `hierarchical_classification`（上节）。

另注意 `pre_parsed_value_extraction`、`date_extraction` 等"从文本抽结构化值"的 cookbook 存在——Jev 被设计成**从 state 抽受控值**，不是生成自由文本（与 §1.1 的原语语义一致）。

### 1.4 API、限流、计费

- `POST https://api.typesafe.ai/v1/systemone`，body = `{state, model, questions[]}`；响应含 `usage.input_tokens / output_tokens`（<https://docs.typesafe.ai/api.md>）。错误：401 / 422 / **429（rate limit）** / 529（overloaded）。
- Python SDK：`TypeSafeClient` / `AsyncTypeSafeClient`，读 `TYPESAFE_API_KEY` 等环境变量，支持 retry（<https://docs.typesafe.ai/sdk/python/usage.md>）；models.md 注明 SDK 默认按 `retry-after` 退避。
- 计费与限额（<https://docs.typesafe.ai/models.md>，`jev-1.13.0` 标价）：**$0.042 / 1M input tokens，output 免费**；限流 **1,200 requests/min 且 250,000 tokens/s**，超限回 429；上下文 **64k tokens/请求总额**，且 **state + 最长单题 ≤32k**；页面明写"rate limits are adjusting dynamically"，数值可能变动。另有 `model-jaggedness/jev-1.13` 页提示 accuracy 随 state 增长而波动——**state 截断不只是省钱问题，也影响标签精度**。

## 2. 标签体系设计（B）

### 2.1 受控词表标准

- **ANSI/NISO Z39.19-2005(R2010)**（<https://www.niso.org/publications/ansiniso-z3919-2005-r2010>；PDF：<https://groups.niso.org/higherlogic/ws/public/download/12591>）：受控词表构建标准，覆盖 lists / synonym rings / taxonomies / thesauri；核心是**等价关系**（synonym→preferred term）、**层级关系**（generic / instance / whole-part / polyhierarchy）、**关联关系**，目的即"content description 的一致性 + 改进检索"。
- **ISO 25964**（<https://niso.org/schemas/iso25964>；Part 2 <https://www.iso.org/standard/53658.html>）：检索用 thesauri 与词表互操作，明确包含 **facet analysis**、概念关系、维护、映射。
- facet 谱系：Ranganathan 的 PMEST 五范畴（Personality/Matter/Energy/Space/Time）与 Colon Classification（ISKO IEKO：<https://www.isko.org/cyclo/colon_classification-10.htm>）；facet analysis 的方法论综述见 Hjørland（<https://www.isko.org/cyclo/facet_analysis>）与 Hudon（<https://www.isko.org/cyclo/facet.htm>）——**facet = 正交的属性维度，每个维度独立取值、组合成约束**，这是与"单轴主题树"的本质区别。
- faceted search 作为检索范式：Tunkelang《Faceted Search》（Morgan & Claypool 2009；Springer 2022 重刊，doi:10.1007/978-3-031-02262-3）将其定义为对多个独立属性维做导航式过滤，并总结用户研究显示其信息搜寻支持优于纯 best-first 排序——它是电商/站内搜索的主流形态，说明"facet 约束下钻"在**人机交互式**多约束检索中是成熟机制。

### 2.2 自由打标 vs 受控词表

- **自由词表的固有缺陷**：Furnas et al. 1987（CACM, doi:10.1145/32206.32212）实测：两人对同一对象选同一词的概率 **<0.20**——自由生成标签必然产生同义碎片化、粒度漂移；folksonomy 实证（Golder & Huberman, arXiv:cs/0508082；J. Information Science 2006）显示 tag 频率呈幂律、分布会稳定，但稳定的是**群体统计**，不是**单文档的一致性**；Bischoff et al. CIKM'08（doi:10.1145/1458082.1458112）把 del.icio.us/last.fm/Flickr 标签分类，发现相当部分是 factual-topic，但也有大量 personal/非检索向标签。
- **LLM 自由生成 taxonomy 不可靠**：TaxoGlimpse（arXiv:2406.11131）在 10 个 taxonomy 上测 18 个 LLM，结论是 LLM 对**专用领域和叶级节点**的分类知识仍然薄弱——自由生成路径标签会把幻觉写进索引。
- **受控词表 + 模型指派是已验证的产业形态**：MEDLINE 每篇引文平均 ~13 个 MeSH descriptor（MeSH ~29K 主 heading；KenMeSH, ACL 2022, doi:10.18653/v1/2022.acl-long.210），且 NLM 自 2022 年起用 MTIX 神经模型做**自动标引 + 人工抽检**（NLM FAQ：<https://support.nlm.nih.gov/knowledgebase/article/KA-05326/en-us>）——"模型在封闭词表上打标"是生产级先例，本任务只是把人工词表换成我们自己设计的 facet schema。
- **混合策略**：封闭词表保证可过滤性；开放词表只在"词表构建期"有用（LLM 提议候选 facet/值 → 人审 → 固化成 criteria）。这与 Jev 的形态天然吻合：Choice criteria / Noul criteria 本身就是受控词表的载体。

### 2.3 标签的过滤价值与数量证据

- **df 区间无标准答案**（推断/无对口证据）：IR 文献没有"标签 df 应在 X–Y% 才有用"的对口结论；能引用的只有机制层面——idf 使高频词贡献趋零（IIR §6.2.1, <https://nlp.stanford.edu/IR-book/html/htmledition/inverse-document-frequency-1.html>），而过滤场景里 df≈N 的标签等价于无操作、df≈1 的标签只命中孤例。**工程推断**：有用标签的 df 大致在 0.1%–30% 之间（100–30K 文档），低于 0.1% 是事实抽取而非 facet，高于 30% 则过滤收益薄——此为启发式推断，需以本语料实测分布校准。
- **每文档标签数的实证锚点**：MEDLINE ≈13 descriptor/篇（上引 KenMeSH）；MTI 自动推荐 ~25 个 MH 供人审（Europe PMC, PMC3243198）；folksonomy 侧每资源标签数为个位数量级且分布长尾（Golder & Huberman；具体均值随系统变，推断）。**推断**：本语料每文档 5–20 个有效 facet 值是合理设计目标，对应 20–60 个 Noul 判断（含负例）。
- **标签对全文的增量**是关键的负面约束：Heymann et al. WSDM'08（doi:10.1145/1341531.1341558）发现 del.icio.us 标签 **>50% 已出现在被标注页面正文里**，只有 ~20% 的标签是正文+锚文本+外链都未覆盖的——**如果 Jev 标签只是复述正文已写的词，BM25/embedding 本来就能命中，增量≈0**。标签必须有"正文不一定明说"的维度才值钱（如实体类型、地理范围、时间约束、属性关系）。
- **多约束实体检索的对口证据**：TREC Entity track 2009–2011 的 REF 任务 = "给定类型 + 关系叙述 → 找实体"（Balog et al., overview: <https://trec.nist.gov/pubs/trec20/papers/ENTITY.OVERVIEW.pdf> 及 krisztianbalog.com 的 2009/2010 版）——题型与 BrowseComp"多重约束定位实体"同构；STaRK（NeurIPS D&B 2024, arXiv:2404.13207）是 semi-structured KB 上的多约束实体检索 benchmark：其 Table 6 显示 ada-002 向量检索 Hit@1 在三个 KB 上仅 0.39 / 0.29 / 0.13，BM25 0.45 / 0.26 / 0.13，LLM reranker / agentic 方法（VSS+Claude3 0.45 Hit@1，榜首 AvaTaR ~0.58/0.33/0.33）显著更高——**直接证据：单靠全文表征打不动多约束题，结构化谓词/迭代判定是必要成分**。
- **metadata-filtered 检索已是主流机制**：Filtered-DiskANN（Simhadri et al., WWW'23, <https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf>）证明 label-filter×ANN 需要 filter-aware 索引；VLDB'25 survey（<https://www.vldb.org/pvldb/vol18/p5488-caminal.pdf>）系统化了该领域；Multi-Meta-RAG（arXiv，经 "Probe, Don't Prompt" arXiv:2607.03929 复核）用查询侧抽取的 metadata 过滤向量库提升多跳 QA；RAG 侧 metadata 增强的受控实验（arXiv:2512.05411、arXiv:2601.11863）显示 metadata prefix/unified-embedding 一致优于纯文本基线；Anthropic Contextual Retrieval（<https://www.anthropic.com/engineering/contextual-retrieval>）用 LLM 生成 chunk 级上下文，top-20 检索失败率 -49%（加 rerank -67%）——**"LLM 生成元数据 → 提升检索"有正例，但全是 embedding 增强或现成字段过滤，不是"Jev facet 标签 + BM25"的直接证据**（推断/无对口证据：本语料上的效果只能实测）。

### 2.4 facet 过滤 ≠ 主题聚类（与 §3 负面结论的和解）

机制区别（部分推断，以各自定义为准）：

- **聚类/树路由**：按相似度把文档**预先**划进（近似的）互斥分区，查询时**必须选边**；跨簇证据天然丢失——这正是本语料 19/20 跨主题证据被 2-level kmeans 打爆的原因（research-non-llm-structures.md §3；Voorhees SIGIR'85 的 cluster-hypothesis 反例，doi:10.1145/253495.253524）。
- **facet 标签**：每文档独立打一组**正交维度上的谓词**（type=person ∧ geo=europe ∧ has_award…），查询时**可选**地用作 filter / boost / 候选生成；同一文档同时属于多个 facet 值的交集，没有"被分到哪个簇"的排他性；且不过滤时索引不损失任何东西。
- 换句话说：聚类是 **partition**（结构），facet 是 **predicate**（标注）。前者赌"相关文档彼此相似"，后者只回答"这篇文档是否满足查询显式给出的约束"。**推断**：本语料 hard negatives 的存在反而有利于 facet 语义——"主题近似但缺某约束"正是 facet filter 能区分、BM25/embedding 难区分的情形。

### 2.5 面向 BrowseComp 题型的候选 facet 设计

基于题型（多约束实体识别）与上述证据，建议的 facet schema（推断/无对口证据，需 spike 验证）：

| facet | 形态 | 示例值 | 理由 |
|---|---|---|---|
| `entity_type` | Choice（1 次） | person / org / place / work / event / product / other | TREC Entity REF 的"target type"维；近似人工实体类型词表 |
| `domain` | Choice（1 次，可加 other） | science / politics / arts / sports / business / … | 粗粒度领域，取代被判死的 topic-cluster 角色 |
| `geo` | Noul×K 或多值 facet | continent/country 粒度 | 约束常含地理 |
| `time` | Noul×K | century/decade/era 命题 | 约束常含时间 |
| `attr_*` | Noul×K | "文档提到某人获得过某类奖项/头衔/纪录"等谓词 | BrowseComp 约束的主体是属性断言 |
| `doc_role` | Choice | biography / listicle / news / reference / table-heavy | 文档形态，辅助 verify |

要点：facet 值集合**预先人工定义**（受控词表），Jev 只做"这篇文档是否属于值 v"的判断；**每值一条 Noul 带显式 criteria**（参照 noul.md 的 `criteria.true/false` 边界写法）；概率写入 fast field 供下游加权，不过滤语义不参与索引。

### 2.6 verdict（B）

**facet 打标是有先例、机制对口、但本语料无直接证据的方向**：受控词表 + per-facet Choice/Noul 是唯一值得做的形态；自由文本标签不做。标签价值集中在"正文不明说的约束维"，必须用 df/精度实测决定保留哪些 facet——**先 500 文档 × 20 题的 spike，量"标签精度 × 查询约束命中率"，再谈索引**。

## 3. 索引结构概念核查（C）

### 3.1 B+树是什么

- 定义（CMU 15-445 讲义，<https://15445.courses.cs.cmu.edu/fall2025/notes/08-indexes1.pdf>）：m-way 平衡搜索树，**内节点只放路由 key（guide post）不存值，值全在叶节点**，叶节点按 key 有序且兄弟互链；O(log_m n) 点查/插入/删除；为磁盘页设计（把随机 I/O 变顺序 I/O），"几乎所有支持 order-preserving index 的现代 DBMS 都用它"。
- 原始文献：Bayer & McCreight 1972（*Organization and Maintenance of Large Ordered Indexes*，Acta Informatica；复杂度 log_k I、存储利用率 ≥50%）；Comer 1979 综述（*The Ubiquitous B-Tree*, ACM CSUR, doi:10.1145/356770.356776："B-tree 已成为数据库索引的事实标准"）。
- 真实实现锚点：SQLite 文件格式——table b-tree 用 64-bit int key、**数据全在叶子**；index b-tree 任意 key、不存数据；内页 = K keys + K+1 child 指针（<https://sqlite.org/fileformat.html> §1.6）。PostgreSQL：**默认 index 类型就是 B-tree**，处理 `<=<>=` 等序比较（<https://www.postgresql.org/docs/18/indexes-types.html>）。InnoDB：聚簇索引即表数据本身存于 B-tree 叶页，二级索引叶页存 PK（<https://dev.mysql.com/doc/refman/8.4/en/innodb-index-types.html>；页 16KB，<https://dev.mysql.com/doc/refman/8.4/en/innodb-physical-structure.html>）。
- **它解决的是"有序 key → 位置"的点查/范围扫描**，不是"集合交集 + 打分"。

### 3.2 为什么 B+树不能直接当全文索引

关键区分：**倒排索引是数据模型（term → 有序 docID 列表 + 统计量），B+树只是一种词典/存储实现**。两者不互斥：

- 教科书明确把词典实现列为"hash 或 search tree（含 B-tree）"（IIR §3.1, <https://nlp.stanford.edu/IR-book/html/htmledition/search-structures-for-dictionaries-1.html>）——B-tree 当 term dictionary 完全合法。
- PostgreSQL 自己给出最干净的范例：**GIN = Generalized Inverted Index**，"存 (key, posting list) 对"，内部就是"keys 上的 B-tree + 每个 key 下的 posting list / posting tree"（<https://www.postgresql.org/docs/18/gin.html>）——**倒排语义在上层，B-tree 只做 key→posting 的定位**。
- "term 有序的 B+树存词→文档"的真正缺陷（推断/无对口证据，由机制推出）：① postings 是按 docID 排序、需要 tf/positions 载荷、变长、要被**合并遍历**的结构，塞进 B-tree 叶值意味着大 value 溢出页/反复分页；② 多词查询的工作量是 postings 集合操作（intersect/union/WAND 推进），按 term 排序的树对此无帮助——你仍要逐词拉出整条 list 再合并；③ BM25 需要 df/cf/avgdl 全局统计与增量解码，B-tree 页模型不提供。
- 一句话：**B+树是"词→指针"的好结构、不是"词→打分集合"的引擎**；GIN 证明了正确分工。

### 3.3 倒排索引的组成部分

- **模型**：dictionary（term→postings 指针+df）+ postings list（docID 序列，带 tf、positions）；Boolean 查询 = 按 docID 归并求交/并（IIR §1–2：<https://nlp.stanford.edu/IR-book/html/htmledition/boolean-retrieval-1.html>、<https://nlp.stanford.edu/IR-book/html/htmledition/the-term-vocabulary-and-postings-lists-1.html>）。
- **跳表**加速交集（IIR §2.3 skip pointers）；positional postings 支持短语（§2.4）。
- **打分**：tf-idf/BM25（IIR §6；Okapi BM25 见 §11.4.3）；parametric/zone index 把**字段值当可排序维参与检索**（IIR §6.1：<https://nlp.stanford.edu/IR-book/html/htmledition/parametric-and-zone-indexes-1.html>——这是"metadata 字段进检索"的教科书形态，即本任务 facet 字段的理论位置）。
- **top-k 剪枝**：WAND/Weak AND（Broder et al., CIKM 2003, doi:10.1145/956863.956944——两级评估 + 动态剪枝，减少 >90% 完整打分）；MaxScore（Turtle & Flood 1995, IP&M, doi:10.1016/0306-4573(95)00020-H）；champion lists / impact ordering / tiered indexes（IIR §7）。
- **压缩**：VB/gamma（IIR §5）；SIMD-BP128/SIMD-FastPFOR（Lemire & Boytsov 2015, SPE 45(1), arXiv:1209.2137）；Roaring bitmap（Lemire et al., SPE 2016/2018, doi:10.1002/spe.2402——Lucene/Spark/Druid 实际采用）。
- **词典实现**：Lucene 用 **FST** 存 term dict——term→{docFreq, postings 文件指针} 的 compact automaton（FSTTermsWriter javadoc：<https://lucene.apache.org/core/10_5_1/codecs/org/apache/lucene/codecs/memory/FSTTermsWriter.html>）；tantivy 同样依赖 `tantivy-fst`（docs.rs/tantivy crate 依赖列表）。**FST ≠ 倒排本体，只是词典的内存紧凑形态**。

### 3.4 分布式全文引擎什么时候才需要

- **两种切法**（IIR §20.3, <https://nlp.stanford.edu/IR-book/html/htmledition/distributing-indexes-1.html>）：term-partitioned（global index，按词切，多词查询要跨节点搬 postings，负载均衡随查询分布漂移，实际很少用）vs **document-partitioned**（local index，按文档切，广播+归并 top-k，主流）；注意 **idf 等全局统计必须跨全语料计算**，分片后要后台进程同步。
- Elasticsearch 官方语义：index 拆成 shard，**每个 shard 是独立完整的 Lucene index**；primary+replica；查询 = 广播到每 shard 的一份拷贝、本地建 `from+size` 优先队列、协调节点归并（nodes-shards 文档 <https://www.elastic.co/guide/en/elasticsearch/reference/8.19/nodes-shards.html>；query phase <https://github.com/elastic/elasticsearch-definitive-guide/blob/a10d6678/060_Distributed_Search/05_Query_phase.asciidoc>）。
- **分片的经济学**：官方建议 shard 10–50GB / ≤200M docs（<https://www.elastic.co/guide/en/elasticsearch/reference/8.19/size-your-shards.html>）——**分片是为容量/吞吐/容灾买的单，不是检索质量的组件**。
- **本语料量级**：819M tokens 的语料原文约 3–4GB（按英文 ~4 chars/token 粗估，推断/无对口证据）；倒排索引经压缩后更小——**单 shard 的 Elasticsearch 建议下限（10GB）都够不着**，单进程 tantivy/Lucene 完全够；分布式只会在 QPS 或可用性有要求时才谈，且那时切的也是文档分区。

### 3.5 概念辨析速查

| 结构 | 回答的问题 | 在本栈的位置 |
|---|---|---|
| B+树 | 有序 key 点查/范围扫 | 不当文本索引；可当词典/单值字段索引（GIN 内部即是） |
| 倒排索引 | term→docs+tf/pos，Boolean 归并+BM25 | passage BM25 现状；facet 值可作为 term 进它 |
| FST | 词典的 compact map | tantivy term dict 内部实现 |
| forward index / doc values / fast field | doc→field value（列存） | tantivy `FAST`，存标签概率/数值特征 |
| HNSW/ANN | 向量近邻 | bge-m3 窗向量 + zvec centroid，现状不动 |
| 分布式 shards | 容量/吞吐/容灾 | 本量级不需要 |

## 4. 落到本栈（D）

### 4.1 tantivy 里标签怎么存

tantivy schema（docs.rs/tantivy 0.26.x）给的三种可用形态：

- **`Facet` 字段**（`add_facet_field`）：层级路径如 `/entity_type/person`、`/geo/europe`；**隐含祖先归属**（打上 `/a/b/c` 就同时属于 `/a/b`、`/a`）；永远 indexed + 存成 fast field；`FacetCollector` 对某 root 的**直接子节点**计 df；一个文档可挂任意多 facet——**这就是受控词表的原生容器**（FacetCollector javadoc + Facet javadoc：<https://docs.rs/tantivy/latest/tantivy/collector/struct.FacetCollector.html>、<https://docs.rs/tantivy/latest/tantivy/schema/struct.Facet.html>）。
- **`STRING`/`TEXT` 字段**：`STRING` = 整值单 term（适合精确过滤、不进 BM25 语义）；`TEXT` = tokenize + 可 BM25。**标签若只想做 filter，用 `Facet` 或 `STRING`，不要塞进正文 `TEXT`**（否则标签词污染 tf-idf）。
- **`FAST` 字段**（u64/i64/f64）：列存 doc→value，对应 Lucene DocValues（schema 模块文档：<https://docs.rs/tantivy/latest/tantivy/schema/index.html>）——**存每条标签的 Jev 概率 / confidence**，供 rerank 加权或阈值复查，索引进文本字段的那一份只留"达标与否"的布尔语义。

建议形态（推断）：一个 `tags` Facet 字段挂全部受控路径；每个 facet 的 raw probability 进一个 `f64 FAST` 字段（命名 `tag_prob_<facet>`）或外挂 sqlite 表（`doc_id, facet, value, prob`）；阈值选择留在查询时而非索引时（索引里写死 p≥τ 的"已达标"值会丢掉重设阈值的自由）。

### 4.2 查询形态

- **可选 filter**（硬约束）：agent 从题目抽约束 → `Facet` term 过滤 + BM25/向量正常跑——对应 STaRK/Multi-Meta-RAG 的模式，但**默认不做强制过滤**：过滤错了直接丢金标文档，hard negatives 语料上这是双刃。先做"过滤前后 recall 对照"的 eval 钩。
- **候选生成 / 扩召回**：facet 命中的文档可补进 RRF 一路（低权重），不依赖 BM25/向量已经命中。
- **rerank feature**：top-200 文档的 facet 命中数 / 概率和作为 Jev rerank 的额外 feature（现有 rr200 PoC 的输入 augmentation）。
- **不要做的**：按 facet 做预路由（= 聚类换皮，已判死）；把标签文本拼进 body 参与 BM25（= 改写语料，且 Heymann 证明多半冗余）；用 facet 当唯一的检索通道。

### 4.3 全量打标成本估算

参数：N=100,195 文档；corpus 总 token 819,220,179（bge-m3 tokenizer，[overnight-report](overnight-report.md)——**Jev tokenizer 不同，实际以 API `usage.input_tokens` 为准**，此处做数量级估算）；单价 $0.042/1M input tok、output 免费（models.md 的 `jev-1.13.0` 标价）；每请求问题数受 64k 总额 / 32k state+最长单题预算限（models.md）。

模型：`total_input_tokens ≈ Σ_docs (state_tokens + Σ_q (question+criteria tokens))`，文档正文每请求只付一次（parallel_questions 的 12.2× 结论）。

| 方案 | state/req | 问题/req | 每 req ≈ | 全库 input ≈ | 费用 ≈ | 下限时间* |
|---|---|---|---|---|---|---|
| A. excerpt 摘要态 | ~500 tok（body 截 1500 字符） | 40 Noul ≈ 150 tok/题 | ~6.5K | 6.5×10⁸ | **~$27** | req-bound |
| B. 全文态 | ~8.2K tok（均值） | 20 Noul | ~11.2K | 1.12×10⁹ | **~$47** | 两者同级 |
| C. 最小 facet | ~300 tok | 12（1 Choice+11 Noul） | ~2.1K | 2.1×10⁸ | **~$9** | req-bound |

\* 时间下界 = max(N/req_rate, total_tokens/tok_rate)。按 models.md 标注的 jev-1.13.0 限额（1,200 req/min；250K tok/s；页面注明动态调整）：req-bound ≈ 100195/1200 ≈ **84 min**；方案 B 的 token-bound ≈ 1.12×10⁹/2.5×10⁵ ≈ 75 min——同量级，瓶颈在请求速率。**真实数字必须从小批量实测 `usage` 与 429 行为反推**（限额会动态调整，SDK 默认 retry-after 退避）。

对照现有账本：retrieval.md 的 rerank PoC 形态是每 query 对 top-200 文档各做一条 Noul 判断（Challenge-20 全量 ≈ 20 query × 200 doc = 4,000 判断，且每次评测重复付费）；全量打标 = 100,195 × K 判断，**一次性**成本换永久索引资产——量级 $10–50 完全在可 spike 范围。

### 4.4 建议推进顺序

1. **spike-0（不建索引）**：500 文档 × 候选 facet 集 → 人工/程序核 50 文档标签精度；看 df 分布是否落在可用区间（§2.3）。
2. **spike-1（索引不动，查询侧模拟）**：Challenge-20 上人工把题目约束翻译成 facet filter，量"filter 后金标文档存活率"——这是标签能否用于过滤的决定性指标。
3. **进索引**：spike-1 存活率够高才 `add_facet_field` 重建索引（索引 schema 变更需重建 segment，属于一次性重建）。
4. 全程把 `usage` 记账写进 eval 台账，单价以当次响应为准。

## 对比表 / 判定

| 方向 | 证据强度 | 本语料适配 | 成本 | 判定 |
|---|---|---|---|---|
| 每文档 K 个独立 Noul/Choice → 受控 facet 标签 | 机制对口（TREC Entity/STaRK/Multi-Meta-RAG/Contextual Retrieval）；本语料无直接数据 | 直击"多约束实体识别"题型；避开聚类路由陷阱 | $10–50 一次性 + 小时级 | **spike 后定**（spike-0/1 先行） |
| Jev 自由文本标签 / 自由 taxonomy 路径 | 负面：Furnas <0.20 一致率、TaxoGlimpse 叶级不可靠、folksonomy 碎片化 | 词表会漂，过滤不可用 | 同量级但产出差 | **不做** |
| 层级 taxonomy 打标（beam over Choice） | 官方 cookbook 完整方案（beam-3 = 4/4 vs greedy 2/4） | 层级维护成本与收益不匹配 100K 规模 | 多轮请求 ×N | **暂不做**（flat facet 优先） |
| B+树当"词→文档"索引 | 教科书+GIN 双重证明它只是词典/存储层 | 缺 postings 语义 | — | **不需要**（tantivy 已解决） |
| 分布式全文引擎 | ES/IIR 明确：为容量/吞吐/容灾 | 100K/GB 级远低于分片阈值 | 运维负担 | **不做** |
| tantivy `Facet` + `f64 FAST` 存标签 | API 原生支持，FacetCollector 直接给 df | 与现有 BM25/向量/RRF 正交叠加 | 一次索引重建 | **采用**（若 spike 通过） |

## 来源清单（首次出现顺序）

TypeSafe 官方文档：<https://docs.typesafe.ai/llms.txt>；primitives.md；primitives/{noul,choice,score}.md；confidence.md；cookbooks/{parallel_questions,hierarchical_classification,classifying_rag_passages,semantic_find,autoresearch_feature_discovery}.md；api.md；sdk/python/usage.md；introduction/machine-learning-primer.md；models.md。

词表与 facet：<https://www.niso.org/publications/ansiniso-z3919-2005-r2010>；<https://groups.niso.org/higherlogic/ws/public/download/12591>；<https://niso.org/schemas/iso25964>；<https://www.iso.org/standard/53658.html>；<https://www.isko.org/cyclo/colon_classification-10.htm>；<https://www.isko.org/cyclo/facet_analysis>；<https://www.isko.org/cyclo/facet.htm>；doi:10.1145/32206.32212（Furnas 1987）；arXiv:cs/0508082（Golder & Huberman）；doi:10.1145/1458082.1458112（Bischoff CIKM'08）；doi:10.1145/1341531.1341558（Heymann WSDM'08）；arXiv:2406.11131（TaxoGlimpse）；doi:10.18653/v1/2022.acl-long.210（KenMeSH）；<https://support.nlm.nih.gov/knowledgebase/article/KA-05326/en-us>（NLM 自动标引）；PMC3243198（MTI）。

多约束/元数据检索：<https://trec.nist.gov/pubs/trec20/papers/ENTITY.OVERVIEW.pdf>（TREC Entity 2011）；krisztianbalog.com 的 2009/2010 overview；arXiv:2404.13207（STaRK）；<https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf>；<https://www.vldb.org/pvldb/vol18/p5488-caminal.pdf>；arXiv:2607.03929（Probe-Don't-Prompt/Multi-Meta-RAG）；arXiv:2512.05411；arXiv:2601.11863；<https://www.anthropic.com/engineering/contextual-retrieval>。

索引结构：<https://15445.courses.cs.cmu.edu/fall2025/notes/08-indexes1.pdf>；Bayer & McCreight 1972（Acta Inf. 1:173–189）；doi:10.1145/356770.356776（Comer 1979）；<https://sqlite.org/fileformat.html> §1.6；<https://www.postgresql.org/docs/18/indexes-types.html>；<https://www.postgresql.org/docs/18/gin.html>；<https://dev.mysql.com/doc/refman/8.4/en/innodb-index-types.html>；<https://dev.mysql.com/doc/refman/8.4/en/innodb-physical-structure.html>；IIR 书 §1/2/3.1/4.4/5/6.1/7/20.3（nlp.stanford.edu/IR-book/htmledition 各节）；doi:10.1145/1132956.1132959（Zobel & Moffat 2006）；doi:10.1145/956863.956944（WAND）；doi:10.1016/0306-4573(95)00020-H（MaxScore）；arXiv:1209.2137（SIMD-BP128）；doi:10.1002/spe.2402（Roaring）；<https://lucene.apache.org/core/10_5_1/codecs/org/apache/lucene/codecs/memory/FSTTermsWriter.html>；<https://www.elastic.co/guide/en/elasticsearch/reference/8.19/nodes-shards.html>；<https://github.com/elastic/elasticsearch-definitive-guide/blob/a10d6678/060_Distributed_Search/05_Query_phase.asciidoc>；<https://www.elastic.co/guide/en/elasticsearch/reference/8.19/size-your-shards.html>。

tantivy：<https://docs.rs/tantivy/latest/tantivy/schema/index.html>；<https://docs.rs/tantivy/latest/tantivy/schema/struct.Facet.html>；<https://docs.rs/tantivy/latest/tantivy/schema/struct.FacetOptions.html>；<https://docs.rs/tantivy/latest/tantivy/collector/struct.FacetCollector.html>。

本仓内部：[corpus.md](corpus.md)、[retrieval.md](retrieval.md)、[research-non-llm-structures.md](research-non-llm-structures.md)、[overnight-report.md](overnight-report.md)、[deferred.md](deferred.md)。
