---
module: atlas
provides: doc_meta（代码收割字段）、doc_sig（视图签名）、doc_view_vec（视图向量）、view_edge（视图邻居图）、region（多路复用层级）、atlas_doc（注入画像）、vgi atlas-* 导航命令
depends_on: [corpus]
---

# Atlas — 结构化语料画像（四视图正交版）

第二种检索范式的语料侧资产（对照 search 臂）：画像在**编译期一次性构建**、
**组织而不剪枝**——canonical 正文始终可直接 rg/read，画像只加导航入口。
形态依据 [research-atlas-profile.md](research-atlas-profile.md) §1–§4：
AtlasNav 四视图在本语料 92.05% 已验证；MVR/ComiRec 消融共同指出视图数
饱和在个位数、正交性必须由构造保证（本语料无查询分布可训练，走
AtlasNav 的内容先验路线：签名词法选段 → 独立编码）。

画像 = 收割层 + 视图层 + 层级层 + 一份注入文档：

| 层 | 内容 | 获取 |
|---|---|---|
| `doc_meta` | 语料固有字段 | **代码收割**，零模型成本 |
| `doc_sig` | 每视图选中的段落 | **确定性词法打分 + 随机回填**，无模型调用 |
| `doc_view_vec` | 每视图签名编码向量 | **qwen-flash 256d 嵌入**，逐视图批量、线性成本 |
| `view_edge` | 每视图 kNN 邻接图 | 视图向量余弦 top-k |
| `region` + `doc_region` | 多路复用层级：Topic+Identity 划大区，Episode+Relation 区内细分 | Louvain 社区发现（纯计算） |
| `atlas_doc` | 画像注入文档 | 从各层机械渲染（≤8KB），非 LLM 写正文 |

## Interface

    # 编译侧（scripts/atlas_compile.py，落 .vgi/atlas.sqlite + .vgi/atlas.md）
    harvest_meta(documents) -> doc_meta            # 纯正则/解析，无模型调用
    build_idf(bodies) -> {token: idf}              # 收割期对样本语料现算
    select_sig(doc_id, body, meta, idf) -> {view: text}  # 词法打分 + 回填 + 去重
    embed_sigs(sigs, profile=qwen-flash) -> doc_view_vec  # 批量编码，断点续跑
    # --batch：DashScope Batch File API（JSONL 分片→全量提交→轮询→入库），
    #         离线半价通道；同步路径为 20 行/请求的批量调用
    build_view_graph(store, k) -> view_edge        # 每视图余弦 kNN
    detect_regions(store) -> region + doc_region   # Louvain：父区/条件叶两级
    render_atlas(store, corpus_fp) -> atlas_doc    # 统计渲染，注入件

    # 查询侧（vgi 命令，只读 atlas.sqlite；语料正文的 rg/read 不变）
    vgi atlas-schema                       -> 打印 atlas_doc
    vgi atlas-docs [--field NAME=V]… [--limit N]   -> {matched, doc_ids}
    vgi atlas-view --view V --query Q [--k N]      -> {doc_ids, scores, regions}
    vgi atlas-views --query Q [--k N]              -> 四视图通道 RRF 融合排序
    vgi atlas-regions                              -> 区域清单（label+size+anchors）
    vgi atlas-region --id R                        -> 成员 + 锚点 + 桥
    vgi atlas-doc --doc-id D                       -> {fields, sigs, region, neighbors}

评测与融合的身份仍是 `doc_id`。字段枚举回答"哪些 doc_id 满足谓词"；
视图通道回答"该视图下离查询最近的 doc_id 排序"——两者都不碰正文。

## Semantics

### doc_meta（代码收割）

每条规则都是确定性解析，宁可留 NULL 不猜：

```sql
CREATE TABLE doc_meta (
  doc_id     TEXT PRIMARY KEY,
  title      TEXT,            -- front-matter `title:`（\A---\n…\n---\n 块内）
  date       TEXT,            -- front-matter `date:` 原串
  year       INTEGER,         -- date 里第一个四位年份；无则 NULL
  author     TEXT,            -- front-matter `author:`
  domain     TEXT,            -- url 主机名，去 `www.` 前缀
  categories TEXT,            -- JSON array：全部 `Category:` 行内容
  infobox    TEXT,            -- JSON object：front-matter 后首个 key:value 连续块
  has_table  INTEGER,         -- body 命中 `\|[^\n]*\|[^\n]*\|` 则 1
  char_len   INTEGER NOT NULL
);
```

infobox 块界定：front-matter 之后、首个非 `key: value` 行之前的连续行段——
忽略前导空行，`^[A-Za-z][A-Za-z0-9_ ]{0,40}:` 行纳入（key 可含空格，
`city or region:` 这类维基式键名），首个非匹配非空行终止。

### doc_sig（四视图签名，确定性选段）

把正文（去 front-matter）按空行切成段落单元，逐单元按视图词法信号打分，
取分高者入签名，配额不满则以均匀随机回填——回填防止"选择器只看得见
自己会筛的东西"成为信息边界（AtlasNav C.1 同款）。四视图的打分信号：

| view | 语义 | 词法信号（每单元计分） |
|---|---|---|
| `topic` | 讲什么主题/域 | 标题词命中 + 罕见内容词密度（idf 加权，idf 表在收割期对样本语料现算）；首段（lede）恒入签名 |
| `identity` | 涉及哪些实体/别名/消歧 | 大写实体词计数（句首位置不计）+ infobox 值与标题实体命中 |
| `episode` | 发生什么事件/时间阶段 | 四位年份、月份名、序数与事件词（season/round/edition/first/latest/final/held/contested/released…）密度 |
| `relation` | 实体间角色与跨实体关系 | 单句内 ≥2 个实体串共现 × 连接词（of/for/vs/against/between/married/founded/played/directed…） |

配额与归属：每视图签名预算 ~2000 字符；topic ≤8 单元 + ≤8 回填，
其余 ≤12 + ≤3。单元按空行段落切分（infobox 块是天然段落单元，通常
赢 identity），超 1000 字符的段落再按句界切片——无空行的长文不允许
整篇成一个单元（实测打爆嵌入端点上下文上限）；每个单元最多进一个
视图签名——归打分最高的视图，
同分按 topic→identity→episode→relation 次序。lede（首个非纯 kv 块
单元）恒归 topic。回填从剩余单元均匀随机取（crc32(doc_id+view) 定
种子，可复现）。`doc_sig(doc_id, view, kind, text)` 每单元一行，
`kind ∈ {picked, backfill}`。打分只依赖本仓可复算的字符串特征——
全部确定性、可审计。

### doc_view_vec（视图向量）

```sql
CREATE TABLE doc_view_vec (
  doc_id TEXT NOT NULL, view TEXT NOT NULL,   -- view ∈ {topic, identity, episode, relation}
  dim    INTEGER NOT NULL, vec BLOB NOT NULL, -- fp16 little-endian
  PRIMARY KEY (doc_id, view));
```

签名文本经 `qwen3.7-text-embedding-flash`（EmbedProfileId::QwenFlash，
256d，DashScope 兼容端点，批 ≤20 行/请求）编码。**四视图不拼接不平均**
——同一篇文档在四个视图空间各占一个点，邻居各算各的。嵌入模型是编码器
不是判定器：视图正交性来自签名切分的内容先验，不来自训练约束。

### view_edge（每视图 kNN 图）

每视图独立建图：节点 = 文档，边 = 该视图向量余弦 top-k（spike 取
`GRAPH_K=8`；全量语料再按规模重调）。边权 = 余弦相似度，只保留
正相似度边（非正余弦不成边）。实现按行块分块算，不物化 N×N。
`view_edge(view, src, dst, w)`。编译期自检口径：**四视图邻居集两两
Jaccard 重叠率**——重叠高说明签名区分度不足（坍缩预警，MVR §5.2 的
无训练近似）。

### region / doc_region（多路复用层级）

AtlasNav 的角色分配（F.1 Pareto 最优）：**Topic+Identity 合流划大区，
每个大区内部再用 Episode+Relation 细分小区**。

- 父区：Topic 边权×1.0 + Identity 边权×0.75 的加权并图 → Louvain
  （局部移动式，γ=1）社区 → **碎片归并到目标量级**：反复把最小
  社区并入关联密度最高（共享边权/邻居规模）的邻居，直到
  ~100 父区（论文 ~77 同量级）。单向调分辨率到不了这个尺度：
  γ<1 出巨区+尘埃，γ≥1 模块度最优就在 ~2000——粒度须结构性
  强制，否则碎区会让查询视口退化成噪声拼盘；
- 叶区：逐父区取 Episode+Relation 边并图 → Louvain 子社区（γ=1 细
  粒底）→ 同法归并到 ~每父区 `n_members/225` 叶（总量 ~450，
  论文 ~443 同量级）；
- 每篇文档得唯一 `parent–leaf` 地址（`doc_region`）；父区内无叶边
  的孤立文档落残余叶 `PxLm`，不留裸 parent 地址。完全无签名
  （父图无该节点）的文档落残余父区（序数续排，label=uncovered）。
- `region(region_id, parent_id, kind, label, n_docs)`：label 为**对比词项**
  （区内高频 vs 语料频率比值最高的实体串/内容词，top-3），不请 LLM 撰文。
- 锚点：区内边权和最高的文档 + 视图向量 MMR 多样性补充（每区 ≤3 篇；
  父区用 Topic+Identity 并图边权，叶区用 Episode+Relation 边权；
  残余叶无叶边，退用父图边权）；
- 桥：跨叶区的最强 Episode/Relation 边（每叶 ≤3 条），记最强关联——
  证据链跨区时给 agent 的现成跳板。

### atlas_doc（注入画像）

`render_atlas` 的输出是**机械渲染的统计文档**，不含正文摘录：

    # 语料画像（compile 时间、语料 fp、n_docs）
    ## 字段（收割）        —— 字段名 + 覆盖率 + 枚举型字段 top 值示例
    ## 视图与区域          —— 每视图一句话语义 + 大区清单：label、规模、锚点标题
    ## 导航方式            —— atlas-*/rg/read 的语义段（描述性，非指令）

规模上限 8KB：大区按规模降序列至上限（全量清单经 `vgi atlas-regions`），
每区一行 `label（n_docs）：锚点标题`。
画像的语义是**地图**：区域标签告诉调用方"哪个方向有什么"，锚点给入口
文档——不是内容复述。

### 导航命令

`vgi atlas-docs --field …`：收割字段的谓词枚举（year/has_table/domain
等值，title/author/categories/infobox 子串），`matched` 全量计数 +
`doc_ids` 截 limit——df 真实、载荷截断。

`vgi atlas-view --view V --query Q`：查询文本经同一编码器编码 →
对该视图全部向量余弦排序 → 返回 `{doc_id, score, parent, leaf}` top-k。
`--view lexical` 是词法伪通道：tantivy 段落级 BM25 命中池化到文档级
（同 `search_lexical` 排序），供"必须字面命中"的证据面。

`--view all` 或 `vgi atlas-views`：**五通道 RRF 融合**——四视图各以
权重 1/8、词法通道 1/2 计入（论文路由器的低置信回退配比：均匀语义 +
1:1 语义/词法质量；词法做保底通道）。**调用方自己选通道**：画像
文档里写清视图语义，由 agent 按题意选（语料自训路由器不在本里程碑；
Jev 判定路由是 atlas-loop 臂的可选 op，见 atlas-loop.md）。

`vgi atlas-viewport --query Q`：**查询相关视口**——AtlasNav 初始视口
对应物。Jev 路由权重归一化到语义总质量 1/2（词法固定 1/2）加权五通道
RRF 得文档优先级，max-pool doc→leaf→parent，返回 top-10 父区 × ≤3 叶
（叶带 label/锚点标题/驱动命中）。Jev 不可用或四概率全低回退均匀配比。
与静态画像分工：atlas.md 是语料的固定地图，viewport 是该查询的入口
建议——先圈区再开文档。

`vgi atlas-regions` / `atlas-region`：区域清单与成员——"先圈区再开文档"
的粗粒度入口。

`vgi atlas-schema`：重取注入文档全文（敲除上下文后拉回地图本身）。

`vgi atlas-doc`：单篇画像卡 `{fields, sigs, region, neighbors}`——
签名头、parent–leaf 地址、四视图 top 邻居。用于"这篇在画像里是什么样"
的核对与画像错误归因。

### 不变量

- 画像**组织而不剪枝**：`rg` 不传 docs 仍是全语料扫描兜底；atlas 通道
  与 rg/read 不互斥——画像错编一篇不会使它从语料消失。
- `atlas.sqlite` 是派生品：`corpus_fp` 写进 atlas_doc 头，语料变则重编译。
- 签名坍缩是可见错误不是隐性失败：四视图邻居重叠度写入编译报告，
  重叠高的视图在 atlas_doc 里标注，不静默通过。
- 区域是软组织不是硬路由：agent 可以无视区域直接通道排序或字段枚举。

## Worked example — 签名、视图与渲染

三篇文档：

    A: front-matter {title: "Oliver Mtukudzi", date: "2018-01-24", author: "Reuters"}
       随后 infobox 行 `name: Oliver Mtukudzi` / `birth_place: Harare`
       url=https://www.bbc.com/news/…   body 含 `Category: Zimbabwean musicians`
    B: front-matter {title: "2020 Portuguese Grand Prix", date: "2020-10-25"}
       url=https://en.wikipedia.org/wiki/…   body 含成绩表 `| Pos | Driver |`
       与段落 "The race was held on 25 October 2020 at Portimão…"
    C: 无 front-matter；url=https://www.reddit.com/r/…   无 Category

`harvest_meta` →

    A: {title:"Oliver Mtukudzi", date:"2018-01-24", year:2018, author:"Reuters",
        domain:"bbc.com", categories:["Zimbabwean musicians"],
        infobox:{name:"Oliver Mtukudzi", birth_place:"Harare"}, has_table:0}
    B: {title:"2020 Portuguese Grand Prix", …, year:2020, author:NULL,
        domain:"en.wikipedia.org", categories:[], has_table:1}
    C: {title:NULL,…, domain:"reddit.com", categories:[], infobox:{}, has_table:0}

`select_sig` 示意：

    A.identity ← infobox 行与实体密集段（"Oliver Mtukudzi""Harare"命中多）
    A.episode  ← 含 2018/年份与逝世事件词的段
    B.episode  ← "held on 25 October 2020" 段（年份+held）
    B.relation ← "…by …"式实体共现段

`build_view_graph`（人造向量验证）：若 identity 视图中 A 与另一篇 Zimbabwe
人物页向量最近，则 view_edge(identity, A, 那篇) 成立；topic 视图中 B 的
邻居应是别的赛事页而非 A——**同一文档在不同视图邻居不同**即正交性成立。

`detect_regions`：Topic+Identity 并图上，体育类文档聚成一个父区、人物
页聚成另一个；父区内部按 Episode+Relation 再分叶。区标签取对比词项
（如 "Grand Prix / Formula" vs "musicians / Zimbabwe"）。

`atlas-docs --field domain=bbc.com` → `{matched:1, doc_ids:["A"]}`；
`atlas-view --view identity --query "Zimbabwean musician"` 的 top-1 应为 A。

atlas_doc 渲染节选：

    ## 视图与区域
    ### 大区
    - grand-prix-formula-race（12）——锚点：2020 Portuguese Grand Prix…
    - musicians-oliver-album（8）——锚点：Oliver Mtukudzi…

## Anchor

**Input:** 上例三篇 body+url。
**Expected:** doc_meta 字段如上表（含 year 提取、domain 去 www、categories
数组、has_table 判定）；`atlas-docs --field` 查询的 doc_ids 如上。
**Enforced by:** `test_anchors.py::test_atlas_meta_harvest`、`test_atlas_query`

**Input:** 含实体段/事件段的文档体。
**Expected:** `select_sig` 的 identity 签名取实体密度最高单元，episode 取
含年份/事件词单元；同一单元不重复计入两视图（Jaccard 去重）。
**Enforced by:** `test_anchors.py::test_atlas_sig_select`

**Input:** 人造四视图向量（两簇分明）+ 一篇无签名文档。
**Expected:** `build_view_graph` top-k 邻居正确；`detect_regions` 把两簇
分成两个父区且成员一致；无签名文档落残余父区（uncovered）。
**Enforced by:** `test_anchors.py::test_atlas_graph_regions`

**Input:** 填满的 store。
**Expected:** atlas_doc 含视图名与大区标签行、每区 `label（n）：锚点`；
渲染 ≤8192 字符。
**Enforced by:** `test_anchors.py::test_atlas_render`
