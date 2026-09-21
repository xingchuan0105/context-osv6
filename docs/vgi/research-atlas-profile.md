# 语料画像（corpus atlas）架构调研：编译式可导航画像的最佳实践与泛化边界（BrowseComp-Plus / VGI）

日期：2026-09-21。问题：**是否存在足够泛化的"结构化文档库画像"架构**——一次性把语料编译成可导航的结构化表示，检索任务到达时注入画像，agent 沿画像的字段/标签导航而非每次重建检索空间；以及"todo 关联上下文、完成即记档敲除"这一侧有无对口先例。结论先行：**有。收敛形态是"编译一次的多视图/多层级语料组织 + 查询时保留直达通道的导航"——最强对口证据是 AtlasNav 在同一 100,195 文档语料上的 Corpus Atlas（Topic/Identity/Episode/Relation 四视图签名 → 独立邻接图 → multiplex 层级 + 锚点 + 桥，92.05% strict acc，在线成本 -30.2% vs 动态工作区 SOTA），泛化性有 PhantomWiki 10K–1M 受控缩放与企业语料迁移背书。泛化的关键不是"有没有画像"，而是"画像的组织轴数"：单轴主题树（Corpus2Skill）在开放域事实池上输给扁平检索——与本仓 kmeans 树实测判死完全同因；多视图正交组织（AtlasNav）在同一池上反而赢。敲除一侧有已发表近似（DR-DCI 的 workspace-preserving context reset：保留物化证据、丢弃推理历史，+2.05pp）与成型工程原语（tool-result eviction、filesystem-as-context、增量 playbook），但"todo 生命周期绑定上下文分区、完成即蒸馏入档并敲除"未找到完全同形系统——属可辩护的新组合。**

背景锚点：语料 `documents(doc_id, body, heading, url)`，100,195 篇、819M tokens、刻意含 hard negatives、19/20 题证据跨主题（[research-non-llm-structures.md](research-non-llm-structures.md)）；单轴主题树路由已被本仓实测判死（2 级球面 kmeans 逐档劣于 flat，[log.md](log.md)）；失败桶 ≈4/20 未检索、~4/20 检到未读、~5/20 读了答不出；调研结论"编译优先"已由 [research-jev-placement.md](research-jev-placement.md) 给出（rerank 在 hybrid 池饱和）。本调研只回答"画像架构怎么设计才泛化"与"敲除怎么设计才有先例"。

## 1. 画像形态谱系（按组织结构的自由度排）

| 系统 | 编译产物 | 导航形态 | 直达通道 | 语料/成绩 | 对本设计的教训 |
|---|---|---|---|---|---|
| **AtlasNav**（arXiv:2608.24764，2026-08） | Corpus Atlas：每文档 4 个视图签名（Topic/Identity/Episode/Relation）→ 各视图独立 HNSW 邻接图 → multiplex Leiden（Topic+Identity 合 77 父区，Episode+Relation 细分 443 叶）；每区存对比标签、代表锚点（中心性+MMR）、跨区桥 | 查询侧 4 语义通道 + BM25 经语料自训线性路由器加权 RRF → 文档优先级投影到区 → 初始视口 ~8.3KB（10 父区 × ≤3 叶锚点）；agent 可扩区、列成员、区内/跨区搜、改路由、开原文 | **保留**全语料 BM25 与直接 read——atlas 只加组织不限制访问 | **BrowseComp-Plus 92.05%**（vs DR-DCI 73.3%），成本 -30.2%；PhantomWiki 10K–1M 缩放稳定；EnterpriseRAG-Bench 迁移有效 | 多视图是正交通道不是分区；视图签名是**确定性词法筛选**选出的段落（非自由生成）；uniform backfill 防选择器造成信息边界 |
| **DR-DCI**（arXiv:2606.14885，前 SOTA） | 无持久画像——每查询动态把工作区拉进本地 | agent 用 `pull` 把候选物化进演化工作区，工作区内做终端式 DCI（rg/grep/find/read） | 语料级 pull + 工作区内 DCI | BrowseComp-Plus 71.2%（+reset 73.25%）；100K→10M 缩放稳定 | 动态工作区每题重建组织——AtlasNav 论文里它正是"每查询重付组织成本"的对照组 |
| **Corpus2Skill**（arXiv:2604.14572，EMNLP'26 Findings，有代码） | 嵌入→层级 kmeans 聚类→LLM 写每节点 SKILL.md/INDEX.md → 技能树 | 只 preload 技能名+一行描述，逐层下钻 INDEX.md 到叶文档 | **serve 端无检索**（无 embedding/BM25） | WixQA 企业客服语料全胜五个基线；但 11 数据集研究：**开放域事实池与同构表格语料上输/平** | **scope 判例**：可恢复主题分类法 + 单域语料才值得树化；本语料（跨主题 hard negatives）正落在它的败区——单树画像不泛化 |
| **LLM-Wiki**（arXiv:2605.25480） | 文档编译成结构化 wiki 页 + 双向链接 + Error Book（结构性自纠台账） | search + read + 沿链接走 | 保留 search/read | HotpotQA/MuSiQue/2Wiki 超 HippoRAG2/LightRAG/GraphRAG 2.0–8.1 F1 | "页 + 显式链"是视图结构的另一形态；Error Book ≈ 本设计的检索日志文档的先例 |
| **ISC**（"RAG Deserves an Index"，arXiv:2608.20845） | 增量维护的 embedding + **编译时校验过出处的原子命题**底物，当一等数据库对象 | 命题作检索载荷 | 保留向量 | 500 篇访谈转写上 85.2% vs 72.5%（读者 token 省 7.4×） | "索引时解释一次 vs 查询时重复解释"的经济学论证；命题底物对应 tag-index 调研里 DenseX/谓词一支 |
| 图家族（GraphRAG/LightRAG/HippoRAG/LazyGraphRAG） | 实体图 + 社区摘要 / 键值向量 | 实体入口 + 扩散/双级检索 | 依赖向量 | — | [research-jev-placement.md](research-jev-placement.md) §4.5 已评：检索层内嵌稠密，约束下只剩"实体/谓词进词法字段"可借鉴 |

## 2. AtlasNav 深挖——同一语料上的画像解剖

来源：arXiv:2608.24764（HTML 全文，2026-08-25）。代码与轨迹"将放出"，撰写时未公开。

**视图签名（C.1）**：每文档四次抽取——Topic 签名取强调主题结构的段落（上限 8 选 + 8 随机回填）；Identity/Episode/Relation 各取强调实体别名/事件阶段/角色关系的段落（12+3）；签名间 token 集 Jaccard <0.68 强制去重。**关键是签名选择器是确定性词法打分，不是 LLM 生成**——编译成本主要是编码；回填样本防止"选择器只看见什么"成为信息边界。

**编码与图**：qwen3.7-text-embedding 2560 维 → PCA 192 维（50K 样本拟合）；**四视图不拼接不平均**，各自诱导稀疏 kNN 图（HNSW k=48）。

**层级**：multiplex Leiden——Topic(1.0)+Identity(0.75) 合成 77 个父区；每父区内部用 Episode+Relation 细分出 443 个条件叶。分辨率从冻结网格按跨种子稳定性、区大小均衡、区内边增益、可导航性选取。

**区域载荷**：稳定 ID、对比标签、代表锚点（图中心性 + 多视图质心近度 + MMR 多样性惩罚）、跨叶 Episode/Relation 强桥（桥不改变主属关系）。100,195/100,195 文档拿到唯一 parent–leaf 地址。

**导航语义（C.3）**：查询编码进同四视图 + BM25 = 5 通道；路由器（语料自产任务训练：1,913 单文档 + 4,300 对 + 950 三元组任务，4,902 参数线性三头，父区哈希分裂防泄漏）出通道权重 → 加权 RRF(κ=60) → 文档优先级 max-pool 到叶再父区 → 初始视口 ≈8.3KB。**安全校准：低置信时权重回退到均匀语义 + 1:1 语义/词法质量。**

**Evidence Blindness 分阶**（过程级诊断框架，比本仓"失败桶"更细的口径）：Construction（证据可达）→ Surface（被呈现）→ Open（被打开）→ **Locate**（决定性片段被读到——为此构建了 fragment-level Qrel）。前 SOTA 的错误里 77.34% 在 Locate 前就丢证据。映射本仓失败桶：未检索=Surface 失败、检到未读=Open 失败、读了答不出≈Locate/推理失败。

**机制分析（F.1–F.3）**：层级视图分配、早期区域多样性（初始视口覆盖多父区而非一个局部区）、"多视图何时重要"——多跳证据链的不同环节挂在不同视图邻域上，单视图会把有限观测集中在一个局部相关区。

## 3. 泛化边界——画像什么时候成立

- **Corpus2Skill 的 scope 结论（EMNLP'26 评审后版本收敛）**：语料导航"不是检索的普遍替代"——单域 + 可恢复主题分类法上稳定赢；**开放域事实池、同构表格语料上扁平检索更好**。本语料恰是开放域事实池 + hard negatives。
- **AtlasNav 在同一个开放域事实池上反而赢**——差异不在"画像 vs 无画像"，在**组织轴数**：单轴主题树把跨主题证据切散（Voorhees'85 聚类假设不成立 + 本仓 kmeans 实测 + Corpus2Skill scope 判例，三处互证）；多视图让每个文档在不同轴上有不同邻域，跨主题证据链的各环节各归各的视图通道，不被任何一个分区切走。
- **共同不变量**：画像**组织而不剪枝**——AtlasNav 保留全语料 BM25+read、canonical 文档永远可直接打开；Corpus2Skill 的败区恰发生在"树是唯一入口"的形态里。对本设计（纯画像导航臂）的含义：**无搜索不等于无枚举**——rg 全语料扫描（rgx 臂已证可行）就是"永不衰减的直达通道"，画像只负责给它优先级。
- **泛化答案**：足够泛化的画像架构存在，其形态是 **multi-view 正交组织 + 保留直达访问**；单轴树不泛化。本设计的符号化变体（受控字段/标签 + rg + read）把"视图"从语义空间换成可判定谓词——机制同构，入口从向量通道换成枚举谓词。

## 4. 敲除/外置记忆一侧的先例

| 先例 | 机制 | 与本设计的关系 |
|---|---|---|
| **DR-DCI workspace-preserving context reset**（arXiv:2606.14885 §3.4/A.4） | 检索状态（物化工作区 W_t）与推理上下文（历史 h_t）分离；轨迹落入高风险桶（置信 ≤70 + 弃权式表述）→ 保留 W_t、丢弃 h_t、新 agent 在保留工作区上重跑 | 已发表最近邻：**"敲除推理上下文但保留检索成果"在 BrowseComp-Plus 上 +2.05pp**（71.2→73.25，49 例触发前 0/49）。它是每轨迹一次的反应式恢复；本设计是每 todo 一次的主动式分区——从"失败时重置"前置为"完成即归档" |
| **Tool-Result Eviction**（agentpatternscatalog.org） | 工具原始输出消费后替换为一行标记（做了什么+结论），回收 token 不丢"调用发生过"的记录 | 敲除的标记形态先例：evict ≠ delete，留指针 |
| **Filesystem-as-Context**（同上） | 计划/笔记/大工具输出写文件、掉出活窗口、按需重读 | 本设计检索日志文档的先例——"内容记文档"即此外置工作记忆 |
| **Deep Agents / Claude Code / Codex 卸载规则**（marktechpost 2026-09-12 综述） | Deep Agents：工具结果 >20K token 落盘换路径+前 10 行预览；上下文 >85% 窗口时旧 write/edit 结果截成指针；Claude Code auto-memory 帽 200 行/25KB | 阈值式卸载是容量触发的兜底；本设计是语义触发（todo 边界）的主动敲除——阈值规则可作下限保险叠加 |
| **MemGPT**（arXiv:2310.08560） | 虚拟上下文管理：分层内存 + 自编辑换页 | 泛化先例：上下文当可分页内存——本设计的 todo 是分区粒度 |
| **ACE**（arXiv:2510.04618，ICLR'26） | 上下文当演化 playbook：生成/反思/策展三角，结构化增量 delta 更新防 collapse | "日志文档"的对口形态：增量条目（带 helpful/harmful 计数）而非整段重写——检索日志按 todo 追加条目正好是这个形状 |
| **sac.md `todo` 便签**（本仓现状） | harness 只存不判，每轮回显原文 | 本设计把它升级为生命周期原语：open/done 绑定上下文分区与敲除——**todo 从备忘变成上下文所有权单位** |

## 5. 落到本设计（映射判定）

**画像（atlas 资产）= 多视图正交组织的符号化变体**：

| AtlasNav 视图 | 本仓符号化落法 | 依据 |
|---|---|---|
| Topic（主题/域） | `domain`/`doc_form` facet（Jev Choice）+ url domain（代码收割） | research-tag-index §2.5 facet schema |
| Identity（实体/消歧） | `title`/infobox `name`/`Category:` 行（代码收割，实测覆盖 ~99%/~49%/~8%）+ `entity_type` facet（Jev） | corpus 结构实测（2026-09-21 抽 3000） |
| Episode（事件/时间） | `date` front-matter（收割，~97%）+ `era`/`event` facet（Jev） | 同上 |
| Relation（角色/跨实体关系） | infobox kv（收割）→ 谓词字段；Jev 谓词判定按 spike 表现决定 | jev_triple_poc.py 枚举+判定管线已有 |
| 区域锚点/标签 | atlas 文档内的 facet 值 df 表 + 导航语义段（机械生成，非 LLM 写正文） | 画像注入件必须紧凑（~KB 级） |
| 跨区桥 | 第一版不做（kNN 关联边 oracle 实测只覆盖 44/207，retrieval.md M4 已判低收益方向） | 本仓实测 |
| 查询侧路由器 | **不训**——纯画像导航臂由模型自己选字段/标签组合；路由器是 AtlasNav 用 embedding 通道才需要的组件 | 用户决议：纯画像导航 |

**循环（atlas-loop 臂）= todo 生命周期绑定上下文分区**：todo `open→done(findings)` 划定上下文 span；done 时 findings 蒸馏进检索日志文档（持久、每轮回显其头），span 内原始工具输出从消息列表敲除换一行指针标记。保留项：todo 清单（状态）、日志头、画像注入、系统消息。口径映射 DR-DCI：findings/日志 = 被保留的工作区，span 原始上下文 = 被丢弃的 h_t——但触发从"失败后"挪到"每个子任务完成时"，从反应式恢复变主动式卫生。

**判定**：画像架构的泛化形态已验证（多视图正交 + 直达保留）；本设计是把该形态符号化（受控标签替语义通道）+ 把敲除从轨迹级下沉到 todo 级。两个新意都在文献无完全同形先例但各自有相邻先例的位置——值得按 spike-0/1 口径（tag-index 调研）推进。

## 6. 对比表 / 判定

|| 形态 | 证据强度 | 本语料适配 | 判定 |
|---|---|---|---|---|
| 多视图正交画像（4 视图+多路复用） | **同语料 92.05% 已验证** | 直击跨主题证据+多约束题型 | **采用为组织骨架**（视图→facet/字段） |
| 单轴主题树画像 | 开放域事实池负证据（Corpus2Skill）+ 本仓实测 | 已判死两次 | **不做** |
| 画像 + 保留直达枚举（rg 全语料扫） | AtlasNav"组织不剪枝"+rgx 臂已证 | 无搜索臂的覆盖兜底 | **采用** |
| todo 级联敲除 + 检索日志 | DR-DCI reset +2.05pp（轨迹级近似）；工程原语成型 | 治"记忆风暴/噪声碎片"的直接机制 | **采用（新机制）** |
| 语料自训路由器 | AtlasNav 组件 | 需要 embedding 通道才有意义 | **不做**（纯符号臂） |
| 画像注入=文档而非索引结构 | Corpus2Skill preload 形态 | 画像必须紧凑可读（~KB 级 atlas doc） | **采用** |
| 签名确定性词法筛选 + 回填 | AtlasNav C.1 | 编译成本大头留给判定维，收割字段免费 | **采用原则** |

## 未能核实（本调研内）

- AtlasNav 代码未公开——视图签名的确定性打分细则、multiplex Leiden 参数只能按论文描述映射，不能逐行对照。
- AtlasNav 92.05% 依赖四通道语义排序 + 自训路由器；纯符号（标签枚举 + rg）臂能达到多少无对口数据——正是 spike 要测的。
- todo 级敲除 vs 阈值式卸载（20K token/85% 窗）的相互作用未实测——下限保险规则暂定叠加，不做等效假设。
- DR-DCI 的 reset 是 confidence 触发的轨迹级机制；todo 完成触发的分区级敲除对解题率的净效应无对口证据。
- 本语料 front-matter/infobox/Category 的**全量**覆盖率（3000 篇抽样外推）。

## 来源清单（首次出现顺序）

- AtlasNav：<https://arxiv.org/abs/2608.24764>（HTML 全文含 §4.2 视图构造、C.1–C.3 实现表、EB 分阶）。
- DR-DCI：<https://arxiv.org/html/2606.14885>（§3.4 workspace-preserving context reset、A.4 触发桶表）。
- Corpus2Skill：<https://arxiv.org/abs/2604.14572> + <https://github.com/dukesun99/Corpus2Skill>（EMNLP'26 Findings；scope 判例与 serve 端无检索形态）。
- LLM-Wiki：<https://arxiv.org/abs/2605.25480>。
- ISC：<https://arxiv.org/html/2608.20845>。
- ACE：<https://arxiv.org/abs/2510.04618>（ICLR'26）。
- 上下文工程模式：<https://www.agentpatternscatalog.org/patterns/tool-result-eviction/>、<https://www.agentpatternscatalog.org/patterns/filesystem-as-context/>；<https://www.marktechpost.com/2026/09/12/context-engineering-inside-the-harness-4-mechanisms-that-beat-context-overflow-and-goal-loss-on-long-horizon-tasks/>（Deep Agents/Claude Code/Codex 阈值）。
- MemGPT：<https://arxiv.org/abs/2310.08560>。
- 本仓：`research-jev-placement.md`、`research-tag-index.md`、`research-non-llm-structures.md`、`sac.md`、`retrieval.md`、`log.md`。
