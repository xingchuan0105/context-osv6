# Jev 算力投放位置调研：查询时判定 vs 索引时编译（BrowseComp-Plus / VGI）

日期：2026-09-20。问题：对固定 100,195 文档的 BrowseComp-Plus 风格语料，Jev 级判断模型的算力应投在**查询时逐篇重排**（rerank）还是**索引时一次性编译成可搜索的派生结构**（实体/命题/facet/词项扩展）。约束：最终部署形态**禁用稠密向量**（向量臂退场后，实际部署臂 = tantivy 段落级 BM25 单路）。结论先行：**这不是二选一——rerank 和编译作用于不同因子（rerank 修池内排序、编译修候选池召回），而本仓实测显示 rerank 在其池内已打到天花板：hybrid 池 top-200 的 oracle 上限 recall=0.3344，Jev-mono rr200 的 @100 恰好 = 0.3344，即池内证据已被全部提进 top-100，继续加深 rerank 无法产出增量；无向量约束下 lexical 池的 @200 上限只有 0.2872。因此增量只能来自池侧——建议编译优先：先跑两个便宜 spike（① 现成的 lexical_list 上补测 Jev rerank 确定部署臂上限；② 索引时词项/命题扩展字段测 recall 增量），编译资产按"受控 schema + 每条判断带概率"落地，保留一个带门控的浅层 Jev rerank（N≈20–50）做最终约束核对——深 rerank 的钱移到索引时。**

背景锚点：语料 `documents(doc_id, body, heading, url)`，`heading` 全空、无时间戳、无文档间链接（[corpus.md](corpus.md)）；819,220,179 tokens（bge-m3 tokenizer，均 ~8.2K tok/doc）；刻意含 hard negatives，19/20 题证据跨主题（[research-non-llm-structures.md](research-non-llm-structures.md) §3/§5）；现有栈 = tantivy 段落 BM25（1,147,822 passages / 索引 565MB / 构建 82s）+ bge-m3 窗向量 + RRF(60) + Jev rerank 实验臂（[retrieval.md](retrieval.md)）。题集 = Challenge-20（20 题、~207 个 evidence 文档，[eval.md](eval.md)）。

## 1. 决策面与机制分解

把最终证据召回写成两级：**候选池召回（pool recall）× 池内排序质量（ranking）**。两条路线的作用位置不同：

- **查询时判定（rerank）**：经典 cascade——BM25 类一级检索产出 top-N 候选池，昂贵判定器只对池内重排。它能把排序修到接近完美，但**数学上无法召回池外文档**："re-ranking pipelines are inherently limited by the recall of the initial candidate pool; documents not identified as candidates cannot be conjured out of thin air"（GAR, MacAvaney et al., CIKM'22, <https://arxiv.org/abs/2208.08942>）。成本 = **每查询 × 每候选** 重复支付，且在 agentic 循环里再乘 search-call 次数。
- **索引时编译（compile）**：判断模型对全语料跑一遍，产出**新的可索引词项或谓词**（扩写词、实体 ID、命题、facet 值），进倒排索引后被所有未来查询复用。它能创造原文不存在的匹配路径（别名、约束谓词、规范化实体），即作用于 pool recall 一侧；成本 = **每文档 × 每谓词** 一次性支付，摊薄到全部查询与全部评测 sweep。
- 第三根轴：**查询依赖 vs 语料内禀**。rerank 的判断随当前查询而变（天然覆盖任意约束措辞）；编译的判断在未见查询前固化——**schema 没覆盖的约束维度对编译产物是静默丢失**（推断，见 §5）。

判别标准因此很具体：rerank 值得买的部分是"池内还有证据但没排上来"的区间；一旦 @k≈池上限，边际收益归零，剩余缺口只能靠扩池（更宽召回）或编译（新匹配路径）解决。

## 2. 本仓实测（Challenge-20 oracle，全部 label 为 本仓实测）

### 2.1 检索基线与 rerank 账本

来源：`eval-m1-vector-ab-results.md`、`retrieval.md`「rerank」节、`.vgi/jobs/*.json`。

| arm | @5 | @10 | @100 | @200 | @1000 | 备注 |
|---|---:|---:|---:|---:|---:|---|
| tantivy 段落 BM25（lexical，**部署臂**） | 0.0567 | — | 0.2169 | **0.2872** | 0.4798 | `eval --mode lexical`；@200 为本次新算的 oracle 上界（见 §2.2） |
| bge-m3 向量（约束下不可用） | 0.0528 | — | 0.2110 | 0.2968 | 0.4712 | — |
| hybrid RRF(60)（现状最强池） | 0.0523 | — | 0.2358 | **0.3344** | 0.5066 | — |
| hybrid + gte-rerank-v2 rr200 | 0.0550 | 0.0901 | 0.2683 | — | 0.5066 | 达池上限的 ~80% |
| **hybrid + Jev mono-noul rr200** | **0.1512** | **0.2192** | **0.3344** | — | 0.5066 | **@100 命中池 @200 上限** |
| hybrid + Jev 条款覆盖（jev-cov）rr200 | 0.1434 | 0.194 | 0.3294 | — | 0.5066 | 逐条切句无增量——整题判定已含条件核对 |
| hybrid + laya-noul rr200（本地 421M） | 0.0188 | 0.0576 | 0.192 | — | 0.5066 | 本地模型把排序**打坏** |
| hybrid + qwen3.5-4b-scorer rr200（本地） | 0.0106 | 0.0244 | 0.1726 | — | 0.5066 | 同上，更差 |

Jev-mono 成本（本仓实测，`jev-mono-rerank-challenge20.json`）：N=200 ≈ 200 req/题、25–30s/题（8 并发）、~$0.008/题输入费、20 题 sweep 合计 3.81M input tokens。已有门控（retrieval.md）：s1<0.61 跳过（oracle：s1≤0.607 的 7 题池内证据为 0，判了白判）；s1≥0.68 且 s1−s10≥0.10 → 浅判 N=50。

### 2.2 新算 oracle：rerank 的池天花板

`search-lists-challenge20.json` 存有每题 `vector_list` / `lexical_list` / `hybrid_list` 深排序列表（每题每路数千 doc_id；协议 window_k=10000 / passage_k=20000 / rrf_k=60）。对 gold `evidence_ids` 直接算各深度的**池召回上界**（本仓实测，新算）：

| pool | R@20 | R@50 | R@100 | R@200 | R@500 | R@1000 |
|---|---:|---:|---:|---:|---:|---:|
| lexical（部署臂） | 0.1074 | 0.1579 | 0.2169 | **0.2872** | 0.3953 | 0.4798 |
| vector | 0.0894 | 0.1534 | 0.2110 | 0.2968 | 0.3943 | 0.4712 |
| hybrid | 0.1296 | 0.1827 | 0.2358 | **0.3344** | 0.4384 | 0.5066 |

三个推论：

1. **Jev 在 hybrid 池上已饱和**：rr200 后 @100=0.3344 = 池自身 R@200。池内全部 20 题的证据被提进 top-100，rerank 一侧在 k≤N 区间已无剩余可挖——**"更深/更聪明的 rerank"在该池上的增量为 0**，除非 N>200（N=500 上限 0.4384，代价线性）。
2. **无向量约束下上限下降**：lexical 池 R@200=0.2872 < hybrid 0.3344；10/20 题 lexical@200 证据数少于 hybrid@200。Jev rerank 在 lexical 池上的 @100 上限 ≈0.287（**待实测**，见 spike-A）——向量臂退场同时带走了 rerank 能触及的一部分证据。
3. **@5 仍有排序余量**：每题均 ~10 个证据文档，@5 理论上限 ~0.5，Jev 实测 0.1512——池内细粒度排序还有空间，但这属于精度而非召回。

### 2.3 失败桶与 agentic 乘数（本仓实测 + 榜外证据）

- 失败桶（research-non-llm-structures.md §5）：~4/20 未检索、~4/20 检到未读、~5/20 读了答不出——**rerank 只治第二桶的一部分**。
- Agent 级：5 轮预算 hybrid+rr200 0.175 → 放宽 20 轮后 0.350；vector 放宽同分 0.350（[eval-m1-vector-ab-results.md](eval-m1-vector-ab-results.md)）——预算放开后检索臂差异在答题级不转化，两臂通过题集互补（并集 45%）。
- **search-call 乘数**（榜外证据）：gpt-5 平均 21.7 calls/题、oss-20b low→high ~1.9→23.9 calls（arXiv:2508.06600 Table 1/4）；爱丁堡 oss-20b+BM25 27.6–31.0 calls、GLM-4.7-Flash 63–77 calls（arXiv:2602.21456 Table 8/9）。**若每次 search 调用都内嵌 Jev rerank，判定成本要乘 20–70 倍**——N=200/次意味着单题 4,000–14,000 req；这正是"rerank 嵌进工具面"与"rerank 只在最终候选上跑一次"的成本分界线。

## 3. 查询时判定路线：文献证据

### 3.1 收益确凿、上限明确

- **monoT5**（Nogueira et al., <https://arxiv.org/abs/2003.06713>）：MS MARCO dev MRR@10 BM25 0.184 → T5-3B 0.382（rerank top-1k）；zero-shot Robust04 MAP 0.253→0.364。确立"词法一级 + 判定式重排"的经典形态。
- **爱丁堡 deep-research 复现**（Meng et al., <https://arxiv.org/abs/2602.21456>，SIGIR'26，BrowseComp-Plus 段落语料，**最对口的外部证据**）：oss-20b agent + BM25 无 rerank recall 0.616 / acc 0.572 → +monoT5-3B d=50 recall **0.716** / acc **0.689**、search calls 30.97→27.57（+16.2% recall、+20.4% acc、−11% calls）；20B agent + BM25 + 3B reranker 逼近 GPT-5+Qwen3-Embed-8B 的 0.701。同池加深 rerank 后：SPLADE-v3 0.545/0.516 → 0.702/0.643（Rank1 d50）/ 0.689/0.646（monoT5 d50）。GLM-4.7-Flash 上 BM25+monoT5 d50 recall 0.581→0.696。**深度收益递减**：d10→d20 recall +6.2%、d20→d50 仅 +2.1%。文档级 BM25 默认参数 acc 仅 0.259；调参 k1=10/b=1 到 0.506、只索引前 512 token 也有 0.513——**长度归一是文档级词法检索的主要失分项，段落粒度 + rerank 才是有效形态**——与本仓 tantivy 段落索引同构。
- **Rerank-Before-You-Reason**（Sharifymoghaddam & Lin, <https://arxiv.org/abs/2601.14224>，ACL'26 Findings，BrowseComp-Plus）：提出 Effective Token Cost（ETC = 输入 + α·缓存输入 + β·输出）。结论：① **rerank 深度是第一收益轴**——一次性设置 QE8B top-100 → oss-120b-med d50 把 Recall@5 14.91→32.17；② **收益随推理档收敛**——low 档 +rerank 收益最大，medium/high 档递减；③ **搜索调用数几乎不受 rerank 影响**（rerank 修质量不修次数）；④ medium 推理 + 深 rerank 以更低 ETC 追平 high 推理 + 浅 rerank。局限自陈：检索用稠密 QE8B、固定 top-d、同族模型。
- **判定器家族**（都在"池内重排"范畴内）：UPR 零样本问题生成似然重排 +6–18% 绝对 top-20（<https://arxiv.org/abs/2204.07496>）；RankGPT 指示型 LLM 重排 + 置换蒸馏 440M>3B（<https://arxiv.org/abs/2304.09542>）；RankZephyr 开源 7B listwise ≈/>GPT-4（<https://arxiv.org/abs/2312.02724>）；PRP  pairwise Flan-UL2-20B 在 BEIR-7 上超 175B InstructGPT >10% nDCG@10（<https://arxiv.org/abs/2306.17563>）；Setwise 在 pairwise 的成本与 pointwise 的弱效果之间取中（<https://arxiv.org/abs/2310.09497>）；细粒度标签优于二元 yes/no（<https://arxiv.org/abs/2310.14122>，对口 Jev `score` 原语）；Rank1 推理式 reranker 蒸馏 R1 轨迹（<https://arxiv.org/abs/2502.18418>）——但爱丁堡 Table 10 给出反例：Rank1 把 agent 关键词查询里的独立词当语义单元误判，**推理型 reranker 在自然语言问题上训练、对 web-search 风格查询不匹配**。
- **扩池而非重排的备选**：GAR 用语料相似度图在 rerank 中把"与高分候选相似"的池外文档拉进来，MS MARCO 上 BM25+monoT5 nDCG +8%（arXiv:2208.08942）——机制上等价于 rerank 期间动态建池；依赖近邻图（通常向量建），**词法版可用 BM25/MLT 相似边替代（推断/无对口证据）**。

### 3.2 成本结构与降本手段

- 成本 = N（池深）× 每判定成本 × 查询数 × **search-call 乘数**。降本手段都有先例：门控（本仓 s1 规则；Mallen et al. Adaptive Retrieval 按置信度决定是否检索，<https://arxiv.org/abs/2212.10511>——同构的门控思想）；浅 N（爱丁堡 d10→d50 收益递减 + ETC 收敛 → **N=20–50 是甜点**）；小模型替代（RankGPT 蒸馏 440M、RankZephyr 7B、monoT5-3B）——但本仓实测本地小模型把排序打坏（§2.1），**判定质量是第一约束，吞吐不是**。
- 延迟：rerank 嵌在 agent 循环里时每次 search 增加 25–30s（N=200）不可接受；N=50 ≈ 6–8s；**编译产物对查询延迟贡献 ≈0**（倒排查照常跑）。

### 3.3 判定粒度与 hard negatives

- 本语料刻意含"主题近似但非证据"的 hard negatives：top-200 里全是同主题干扰项，需要的是**约束核对**而非主题相似度——Jev mono-noul @5 0.052→0.151（×2.9）正是这种判定的价值；逐条切句（jev-cov）反而略差（0.329<0.334）说明约束交互要整体判。
- FollowIR（<https://arxiv.org/abs/2403.15246>）：现有检索器普遍把长指令压成关键词，不遵循 narrative 约束——**约束满足度不会从 BM25 里自己长出来**，要么靠查询时判定，要么靠索引时把约束维编译成字段。
- Jev 概率经 RLCD 校准、confidence 是分布集中度非正确率（docs.typesafe.ai/{confidence,machine-learning-primer}.md，转引 [research-tag-index.md](research-tag-index.md) §1）——校准概率使"按概率门控 rerank 深度 / 按阈值过滤编译字段"都有意义。

## 4. 索引时编译路线：文献证据

按"产物的词表自由度"从窄到宽排：

### 4.1 词项扩展（doc2query 家族）——最便宜的编译形态，证据最直接

- **doc2query**（<https://arxiv.org/abs/1904.08375>）：seq2seq 生成"该文档可能回答的问题"拼进原文入倒排；MS MARCO passage MRR@10 0.184→0.218。**docTTTTTquery**（T5 版，<https://cs.uwaterloo.ca/~jimmylin/publications/Nogueira_Lin_2019_docTTTTTquery-v2.pdf>；repo <https://github.com/castorini/docTTTTTquery>）：8.8M 文档 ×5 queries ≈ 40 TPU-hours——**外推到 100K 文档 ≈ 0.5 TPU-hour，量级可忽略**。pyserini 2CR 回归数（<https://github.com/castorini/pyserini/blob/master/pyserini/2cr/msmarco-v1-passage.yaml>）：BM25-tuned R@1K 0.8573 → +d2q-T5 **0.9506**（+11pp 绝对）——**"索引时生成词项修一级召回"有 quantified 先例**，且正是修 vocabulary mismatch 的机制。
- 查询侧对偶：**query2doc**（<https://arxiv.org/abs/2303.07678>）生成伪文档扩查询，BM25 +3–15%——证明"往词法匹配里注入生成词项"两头都有效；**Contextual Retrieval**（Anthropic，<https://www.anthropic.com/engineering/contextual-retrieval>）：LLM 给每 chunk 生成上下文，top-20 检索失败率 −49%（加 rerank −67%）。
- 对本语料的适配：文档均长 ~8.2K tok，生成器要吃全文（Jev state ≤32k tok/题，models.md）；Jev 是判定模型不是生成器，词项扩展应走**本地 seq2seq/LM 或抽取式关键词**路径，Jev 只做谓词判定（推断）。

### 4.2 检索粒度与命题单元

- **DenseX**（<https://arxiv.org/abs/2312.06648>；repo github.com/ct123098/factoid-wiki）：把维基切成**命题**（原子、自含的事实句）做检索单元，无监督检索器上平均 Recall@5 +12.0（SimCSE）/+9.3（Contriever），且跨任务泛化更好；6M 页 → ~41M 命题（**~7 命题/页**，索引体积参考）。注意：评测全是稠密通道——**命题进 BM25 是纯推断**（更短、自含的单元对长度归一友好、对关键词约束命中友好，机制上成立但无对口证据）。
- 爱丁堡已证**段落级 > 文档级**（BM25 文档调参后 acc 0.506 vs 段落 0.572）：命题是比段落更细的下一档；本仓 passage 索引已吃到了粒度收益的主体。

### 4.3 实体索引与谓词（面向多约束实体识别）

- **TREC Entity track**（Balog et al. overview <https://trec.nist.gov/pubs/trec20/papers/ENTITY.OVERVIEW.pdf>；专著 *Entity-Oriented Search* doi:10.1007/978-3-319-93935-3）：REF 任务 ="目标类型 + 关系叙述 → 实体"，与 BrowseComp 题型同构；**实体中心索引**（文档挂规范实体 ID、查询做实体链接）是该谱系的正典。Entity-DuET（<https://arxiv.org/abs/1805.07591>）：词+实体双通道匹配提升神经排序泛化——**实体 ID 是"原文没写的词项"**：查询别名的实体可命中只用了另一称呼的文档，这正是 BM25 永远造不出的召回路径。
- 抽取器是成熟件：REL（<https://arxiv.org/abs/2006.01969>，开源 toolkit）、GENRE 自回归实体检索（<https://arxiv.org/abs/2010.00904>）、ELQ 端到端问句实体链接（<https://arxiv.org/abs/2010.02413>，CPU 1.57 ex/s）、DyGIE++ 联合实体/关系抽取（aclanthology.org/D19-1085）、REBEL seq2seq 关系抽取覆盖 200+ 关系类型（<https://aclanthology.org/2021.findings-emnlp.204>）。
- **警告（关键）**：这些抽取器几乎都在维基/新闻上训练——本语料是刻意混入 hard negatives 的 web 快照，**长尾实体的链接覆盖率与开放域谓词抽取精度在本语料上无对口证据**（推断：noise 会写进索引且不可按查询纠正）。这正是 spike 要测的。
- 半结构化多约束检索的对口 benchmark：**STaRK**（<https://arxiv.org/abs/2404.13207>）——"文本属性 + 关系约束"查实体。BM25 Hit@1 仅 0.43/0.28/0.14（Amazon/MAG/Prime）；榜首 **AvaTaR**（<https://arxiv.org/abs/2406.11200>，repo github.com/zou-group/avatar）靠 ~28 个关系型 API 工具 + LLM 校验做到 Hit@1 0.499/0.444/0.184——**直接证据：多约束题单靠全文表征打不动，结构化谓词 + 迭代判定是必要成分**。但 STaRK 有现成关系型 KB，与本语料"flat 文本、结构要自建"不同——间接类比。

### 4.4 受控 facet（承 tag-index 结论）

[research-tag-index.md](research-tag-index.md) 已完整核查：Jev 的 Choice/Noul 原语 = 受控词表的原生载体；全量打标 $9–47 一次性、小时级（1,200 req/min 限额）；facet 是正交谓词不是聚类分区（19/20 跨主题证据语料上聚类路由已被实测判死）；tantivy `Facet`/`STRING`/`FAST` 字段原生支持；自由文本标签不做（Furnas 一致率 <0.20，doi:10.1145/32206.32212）。**本文不再展开，spike-0/1 直接复用其验收口径**。

### 4.5 图编译家族（间接类比，全部有约束警告）

| 系统 | 编译产物 | 检索形态 | 对本语料的警告 |
|---|---|---|---|
| **HippoRAG**（<https://arxiv.org/abs/2405.14831>；repo github.com/OSU-NLP-Group/HippoRAG） | OpenIE 抽 (NP, relation, NP) 三元组建无 schema KG；稠密编码短语；同义边 | 查询→NER→匹配实体→PPR 扩散；比 IRCoT 在线检索便宜 10–30× | 实体匹配与同义边**依赖稠密 embedding**——无向量约束下实体定位退化为词法别名表+PPR，精度存疑 |
| **HippoRAG2**（<https://arxiv.org/abs/2502.14802>） | OpenIE 三元组 + passage 节点直连 + 上下位/同义边 | 查询→entity→passage→triple 三源 seed 的 PPR | 同上依赖稠密；README 称索引成本低于 GraphRAG/RAPTOR/LightRAG |
| **GraphRAG**（<https://arxiv.org/abs/2404.16130>；官方博客 microsoft.com/en-us/research/blog/graphrag-unlocking-llm-discovery-on-narrative-private-data/） | LLM 抽实体图 + Leiden 社区 + **社区摘要** | 全局 sensemaking 问答（非文档检索） | 目标任务是"全语料主题问答"不是证据检索；索引重 LLM 密集调用 |
| **LazyGraphRAG**（微软官方博客 microsoft.com/en-us/research/blog/lazygraphrag-setting-a-new-standard-for-quality-and-cost/） | **NLP 名词短语抽取 + 共现图（索引期不用 LLM）** | LLM 全部推迟到查询时（best-first 图扩展） | **索引成本 = GraphRAG 的 0.1%、与向量 RAG 同量级**——"编译产物不一定要 LLM 造"的最强证据 |
| **LightRAG**（<https://arxiv.org/abs/2410.05779>；repo github.com/HKUDS/LightRAG；ACL 2025.findings-emnlp.568） | 实体/关系图 + 键值对向量库，增量更新 | dual-level 检索（局部实体 + 全局关系），**向量相似度是内件** | 检索层内嵌向量——约束下只剩"实体/关系字段可被词法索引"的部分可借鉴 |
| **ToG**（<https://arxiv.org/abs/2307.07697>） | 无——遍历**现成 KG**（Freebase/Wikidata） | LLM 在图上 beam-search 推理路径 | 本语料没有预建 KG；只证明"LLM 沿关系遍历"有效，不证明"从 flat 语料编译图"有效 |

共同教训：图法真正创造的价值是**显式实体节点与谓词边**（新匹配路径、跨文档跳接），而它们的检索层普遍靠稠密匹配找入口节点。无向量约束下可保留的部分 = 实体 ID/谓词进词法字段（§4.3）或 facet（§4.4）；图遍历本身（PPR/beam）在本语料属未验证区。本仓 flat kNN 关联边 oracle 实测 top-200 命中的 top-30 邻居覆盖 44/207 证据（retrieval.md M4）——相似度邻居是"同主题加强"，不是"约束方向扩展"。

### 4.6 learned sparse 边界（SPLADE / DeepImpact / uniCOIL / TILDE）

落在倒排索引里的**神经稀疏**方法——产出仍是 term→postings，查询时无向量运算，但词项与权重由神经编码器生成，**在"无稠密 embedding"约束下属边界件**：

- SPLADE v2（<https://arxiv.org/abs/2109.10086>）学到词项扩展+稀疏化，TREC DL'19 nDCG@10 +9%；SPLADE-v3 在 pyserini 2CR 上 MS MARCO R@1K **0.9868**（vs BM25 0.8526、BGE-base 稠密 0.9788）——说明"索引时神经编码"对一级召回的拉伸幅度是当前所有方法里最大的。
- DeepImpact（<https://arxiv.org/abs/2104.12016>）学文档词项权重，叠加 docT5query 扩展再 +17%；uniCOIL（<https://arxiv.org/abs/2106.14807>）term 加权无扩展；TILDEv2（<https://arxiv.org/abs/2108.08513>）CPU <100ms 重排千段。
- 判定：若约束解读为"无向量相似度计算"，SPLADE 类是合规捷径且效果上限最高；若解读为"无神经编码"，则只剩 §4.1–4.4 的符号路径。**本文建议按后者（纯符号）设计 spike，SPLADE 类记为备选但标注边界属性**——它们同时需要训练/微调与 GPU 编码，工程量与 Jev 编译不同量级。

## 5. 风险面：覆盖衰减、误报固化、校准

- **覆盖衰减（编译侧独有）**：编译产物只对 schema 内的查询维度有效。对策按词表自由度排序：facet（最窄、最准）< 受控谓词三元组 < 命题/扩写词项（schema-free）。REBEL 的 200+ 关系类型、DenseX 的"原子自含事实"都是往宽 schema 方向走。**spike 必须量"Challenge-20 约束被各 schema 覆盖的比例"**——覆盖不足时编译是负资产（索引体积 + 假路径）。
- **误报固化**：rerank 判错只错一题一次；编译判错会写进索引、对所有未来查询生效且无法按查询纠正（推断）。缓解：每条编译断言存 Jev 概率进 FAST 字段（tag-index §4.1 建议形态），阈值查询时可调；谓词判定用"机械枚举候选 + Jev 判"而非自由生成（本仓已有 PoC：`/home/chuan/vgi-rs/scripts/jev_triple_poc.py`——regex 枚举实体候选 → Noul 判实体 → 同句实体对 Choice 判谓词）。
- **校准**：Jev 概率群体校准（RLCD），confidence 是分布集中度非正确率（tag-index §1.1）——编译断言用概率阈值而非 confidence；rerank 侧同理（s1 门控已用池内信号）。
- **hard negatives 双刃**：对 rerank 是"判定点"（整题判定 ×2.9 @5）；对编译是"schema 要细到能区分近似非证据"——facet 语义恰好对口（tag-index §2.4），但自由文本扩写词项可能被 hard negatives 的主题词稀释。
- **抽取噪声**：OpenIE/REBEL 在维基上训练，web 噪声语料 + 长尾实体的精度无对口证据；自由生成式抽取（GraphRAG 式 prompt）会把幻觉写进索引（TaxoGlimpse 叶级不可靠，arXiv:2406.11131）——**判定式编译（枚举+判）比生成式编译抗噪**（推断，本仓 PoC 同向）。

## 6. 经济学核算（本仓实测 + 官方价目）

| 项 | 量级 | 备注 |
|---|---|---|
| Jev-mono rr200，单查询 | ~200 req / ~$0.008 / 25–30s | 本仓实测 |
| 同上 × 20 题 sweep | 4,000 req / ~$0.16 / 3.81M tok | 每次评测重付 |
| 同上 × agentic（30 calls/题 × N=50） | ~1,500 req/题 / ~$0.06/题 | 嵌进工具面的成本 |
| 830 题全量评测 × 上述 | ~$50/sweep | 每次迭代重付 |
| **索引时编译：facet 打标** | **$9–47 一次性 / 小时级** | tag-index §4.3 |
| 索引时编译：doc2query 式扩写 | ~0.5 TPU-hr 量级 | docTTTTTquery 40h/8.8M 外推 |
| 索引时编译：命题/三元组（1.15M passages × ~1–2 判定） | ~$50–150（Jev）或 ~14 GPU-h（Laya 45ms/call） | 判定式枚举 PoC 已有 |
| 本地替代：Laya 421M | 免费 / ~45ms/call（小 state）；rerank 1200 字符 state 实测 p50 495ms | **rerank 实测降点**（0.192<0.236）——质量不合格 |
| 本地候选：heman10x/rlcd-modernbert-151m | 8k 窗口 / Apache-2.0 / RLCD 校准 | 唯一窗口+license+校准三者兼备，**未在本栈实测** |

结论：**编译的一次性成本（$10–150）≈ rerank 的 1–3 次全量评测 sweep**。查询量越大、评测迭代越多、search-call 乘数越高，编译摊得越薄；反之若永远只有 20 题人工评测，rerank 总账也不大。**真正的决策变量不是钱，是 §2.2 的天花板：rerank 已饱和，增量只能来自池侧。**

## 7. 混合设计与计算配比（verdict 展开）

推荐形态（在 spike 验收通过的前提下）：

    索引时（一次性）：  段落正文 + 扩写词项字段（doc2query 式 / 关键词抽取）
                      + 命题或谓词断言（判定式枚举，带 Jev 概率进 FAST 字段）
                      + 受控 facet 字段（Facet/STRING，可选过滤，不做路由）
    查询时（每次）：   tantivy BM25 全字段召回（可选 facet filter 收窄）
                      → 门控浅层 Jev rerank（s1 门 + N=20–50）做约束核对
                      → 返回 doc_id + passage snippet + offset

配比逻辑：编译吃**大头**——它买的是池召回（rerank 触不到的部分）且一次性付清；rerank 只留**浅层**——池内排序在 N≤50 区间仍有收益（爱丁堡 d10→d20 增益区间），而 d>50 的边际收益（+2.1% recall）不配 N×calls×sweeps 的成本。约束核对的不可替代性由本仓实测背书（hard negatives 语料上 Jev @5 ×2.9）；schema 未覆盖的约束由 rerank 兜底——两者各管一层失败模式，不是替代关系。若 spike-B/C 失败（编译产物在本语料不涨 recall），回退到"lexical 池 + 门控 N=50 rerank + PRF"基线，编译预算只损失 spike 成本。

## 对比表 / 判定

| 路线 | 作用因子 | 证据强度 | 本语料适配 | 成本结构 | 判定 |
|---|---|---|---|---|---|
| Jev rerank（现状 N=200 无门控） | 池内排序 | **本仓实测已饱和**（@100=池@200 上限） | hard negatives 对口；@5 仍有空间 | 每查询×N×calls 重复付 | **降为浅层门控臂**（N≈20–50 + s1 门） |
| Jev rerank on lexical 池（部署臂） | 池内排序 | 上限 0.2872 已算；rerank 后实测**待补** | 无向量约束下的真实部署形态 | 同上 | **spike-A 必跑**（列表已存，零索引成本） |
| 词项扩展编译（doc2query/Contextual） | 池召回（vocab 路径） | 强（R@1K +11pp、−49% 失败率），外部语料 | 直击 vocabulary mismatch；schema-free | ~0.5 TPU-hr 或低 LLM 费，一次 | **spike-B 优先** |
| 命题单元索引 | 池召回+粒度 | 中（DenseX 只在稠密验证） | 比段落更细；BM25 上未验证 | ~$50–150 或本地 GPU-h | **spike-B 合并测** |
| 受控 facet/谓词编译 | 池召回+可过滤约束 | 机制对口（TREC Entity/STaRK）；本语料无直接数据 | 多约束题型天然对口；正交不聚类 | $9–47 一次 | **spike-C**（tag-index spike-0/1 口径） |
| 实体 ID 索引 | 池召回（别名路径） | 中（EDRM/REL 谱系） | web 长尾实体链接覆盖率未知 | 本地抽取器为主 | 并入 spike-C |
| 图遍历（PPR/beam） | 召回扩展 | 间接（HippoRAG/ToG 依赖向量或现成 KG） | 证据跨主题、无现成图 | 高 | **不做**（同 M3 判死逻辑） |
| learned sparse（SPLADE-v3 等） | 池召回（最大上限） | 强（R@1K 0.9868） | 约束边界件——倒排但神经编码 | 训练+编码管线 | **备选**，按约束解读定 |
| 本地小模型 rerank/编译 | 成本项 | **本仓实测负**（laya 0.192、qwen35 0.173） | 判定质量不达标 | 免费但无用 | **不做**（除非 rlcd-151m spike 翻案） |

## spike 计划（按优先级，均有可测验收线）

1. **spike-A：Jev rerank on lexical 池**（零索引成本）。`search-lists-challenge20.json` 的 `lexical_list` top-200 × jev_mono_rerank 同一脚本。验收：@100 相对 0.2872 上限的达成率、@5/@10 提升、与 hybrid 池 0.3344 的差距——**量化"向量臂退场后 rerank 还剩多少"**。
2. **spike-B：词项/命题扩展字段**（索引时）。100–500 文档子集：passage 级关键词/问题扩写（本地生成器或抽取式）+ 可选命题句索引，另建 tantivy 索引（重建 82s 级，便宜）。验收：lexical R@100/R@200/R@1000 增量（目标 @200 >0.32 即超过 hybrid 池上限）、扩写字段对 gold 文档的新增命中数、索引膨胀率。
3. **spike-C：facet/谓词编译**（tag-index spike-0/1 口径）。500 文档 × 候选 facet → 50 文档人工核精度；Challenge-20 题目约束人工翻译成 facet filter → **金标文档存活率**（决定性指标）；df 分布落区检查。谓词侧复用 `jev_triple_poc.py` 枚举式判定，量三元组精度与 schema 覆盖率。
4. **spike-D：编译池 × 浅层门控 rerank**。最优编译池上跑 Jev N∈{20,50} + s1 门。验收：@100 相对 spike-A 的增量（编译+浅 rerank 是否 ≥ 无编译+深 rerank 的 0.334）、每题 Jev req 数（目标 ≤50/题）、延迟/题。
5. 台账指标（贯穿）：gold 存活率、recall@{5,10,100,200,1000}、候选池覆盖率、$/文档编译成本、Jev calls/题、查询延迟、错误分类（假阳性断言/漏抽/错链/约束未覆盖）、校准曲线（概率桶×命中率）。

## 未能核实的说法（本调研内）

- Jev rerank 在 **lexical 池**上的实际增量（上限 0.2872 已算，rerank 后实测未跑——spike-A）。
- 扩写/命题/facet 任一编译产物在**本语料**上的 recall 增量（全部正例来自 MS MARCO/维基/稠密设置）。
- 命题单元在 **BM25**（非稠密）下的收益（DenseX 只评了稠密通道）。
- web 噪声语料上实体链接/谓词抽取的覆盖率与精度（REL/REBEL 均维基系训练）。
- heman10x/rlcd-modernbert-151m 在本栈 rerank/编译判定上的质量（未实测）。
- 编译增益与 rerank 增益是否可加（机制上互补、未实测）。
- 词法相似度边的 GAR 式扩池（原法用向量近邻图）。
- Jev 全量编译的真实时延与限流行为（models.md 限额标注"动态调整"，需小批量实测 usage）。
- 官方榜外口径差异：爱丁堡/BrowseComp-Plus 的 recall 定义（跨 search calls 的证据文档比例）与本仓 `recall_at_k`（单次排序 top-k）不同，外部数字只做形态参照不做绝对对比。

## 来源清单（首次出现顺序）

本仓：`corpus.md`、`retrieval.md`、`eval.md`、`eval-m1-vector-ab-results.md`、`research-non-llm-structures.md`、`research-tag-index.md`、`fixtures/challenge20-questions.json`；`/home/chuan/vgi-rs/.vgi/jobs/{search-lists,jev-mono-rerank,jev-cov-rerank,laya-mono-rerank,qwen35-mono-rerank,rerank-oracle-search-lists}-challenge20.json`；`/home/chuan/vgi-rs/scripts/{jev_mono_rerank,jev_cov_rerank,jev_triple_poc,jev_noise_gate,laya_mono_rerank,qwen_scorer_rerank,dump_search_lists}.py`、`/home/chuan/vgi-rs/scripts/laya-local.md`。

查询时判定：<https://arxiv.org/abs/2003.06713>（monoT5）；<https://arxiv.org/abs/2602.21456>（爱丁堡 deep-research 排序复现）；<https://arxiv.org/abs/2601.14224>（ETC/rerank-vs-reasoning，ACL'26 Findings）；<https://arxiv.org/abs/2204.07496>（UPR）；<https://arxiv.org/abs/2304.09542>（RankGPT）；<https://arxiv.org/abs/2312.02724>（RankZephyr）；<https://arxiv.org/abs/2306.17563>（PRP）；<https://arxiv.org/abs/2310.09497>（Setwise）；<https://arxiv.org/abs/2310.14122>（细粒度标签）；<https://arxiv.org/abs/2502.18418>（Rank1）；<https://arxiv.org/abs/2208.08942>（GAR 池天花板+扩池）；<https://arxiv.org/abs/2212.10511>（Adaptive Retrieval 门控）；<https://arxiv.org/abs/2403.15246>（FollowIR）。

索引时编译：<https://arxiv.org/abs/1904.08375>（doc2query）；<https://cs.uwaterloo.ca/~jimmylin/publications/Nogueira_Lin_2019_docTTTTTquery-v2.pdf> + <https://github.com/castorini/docTTTTTquery>（docTTTTTquery）；<https://github.com/castorini/pyserini/blob/master/pyserini/2cr/msmarco-v1-passage.yaml>（2CR 回归数：BM25/d2q-T5/SPLADE-v3）；<https://arxiv.org/abs/2303.07678>（query2doc）；<https://www.anthropic.com/engineering/contextual-retrieval>（Contextual Retrieval）；<https://arxiv.org/abs/2312.06648>（DenseX 命题单元）；<https://arxiv.org/abs/2109.10086>（SPLADE v2）；<https://arxiv.org/abs/2104.12016>（DeepImpact）；<https://arxiv.org/abs/2106.14807>（uniCOIL）；<https://arxiv.org/abs/2108.08513>（TILDEv2）。

实体/结构化：<https://trec.nist.gov/pubs/trec20/papers/ENTITY.OVERVIEW.pdf>（TREC Entity）；doi:10.1007/978-3-319-93935-3（Balog, Entity-Oriented Search）；<https://arxiv.org/abs/1805.07591>（Entity-DuET）；<https://arxiv.org/abs/2006.01969>（REL）；<https://arxiv.org/abs/2010.00904>（GENRE）；<https://arxiv.org/abs/2010.02413>（ELQ）；<https://aclanthology.org/D19-1085>（DyGIE++）；<https://aclanthology.org/2021.findings-emnlp.204>（REBEL）；<https://arxiv.org/abs/2404.13207>（STaRK）；<https://arxiv.org/abs/2406.11200>（AvaTaR）。

图编译家族：<https://arxiv.org/abs/2405.14831>（HippoRAG）；<https://arxiv.org/abs/2502.14802>（HippoRAG2）；<https://arxiv.org/abs/2404.16130>（GraphRAG）；<https://www.microsoft.com/en-us/research/blog/graphrag-unlocking-llm-discovery-on-narrative-private-data/>（GraphRAG 博客）；<https://www.microsoft.com/en-us/research/blog/lazygraphrag-setting-a-new-standard-for-quality-and-cost/>（LazyGraphRAG：索引期无 LLM、成本 0.1%）；<https://arxiv.org/abs/2410.05779> + <https://github.com/HKUDS/LightRAG> + <https://aclanthology.org/2025.findings-emnlp.568/>（LightRAG）；<https://arxiv.org/abs/2307.07697>（ToG）。

基准与本地模型：<https://arxiv.org/abs/2508.06600>（BrowseComp-Plus）；<https://arxiv.org/abs/2504.12516>（BrowseComp）；<https://docs.typesafe.ai/models.md>（Jev 价目/限额）；<https://huggingface.co/convaiinnovations/laya>（Laya）；<https://huggingface.co/heman10x/rlcd-modernbert-151m>（rlcd-modernbert-151m）。
