---
module: atlas
provides: doc_meta（代码收割字段）、doc_tags（Jev facet 判定）、atlas_doc（注入画像）、vgi atlas-* 导航命令
depends_on: [corpus]
---

# Atlas — 结构化语料画像

第二种检索范式的语料侧资产（对照 search 臂）：画像在**编译期一次性构建**、
**组织而不剪枝**——canonical 正文始终可直接 rg/read，画像只加导航入口。
形态依据 [research-atlas-profile.md](research-atlas-profile.md)：多视图正交
组织（AtlasNav 四视图在本语料 92.05% 已验证），非单轴树（本语料判死两次）。

画像 = 两层存储 + 一份注入文档：

| 层 | 内容 | 获取 |
|---|---|---|
| `doc_meta` | 语料固有字段 | **代码收割**，零判定成本 |
| `doc_tags` | 受控 facet 判定 | **Jev** Choice/Noul，每条带概率 |
| `atlas_doc` | 画像注入文档 | 从两层机械渲染（≤8KB），非 LLM 写正文 |

## Interface

    # 编译侧（scripts/atlas_compile.py，落 .vgi/atlas.sqlite + .vgi/atlas.md）
    harvest_meta(documents) -> doc_meta          # 纯正则/解析，无模型调用
    judge_tags(doc_ids, facet_schema) -> doc_tags  # Jev 批量判定，断点续跑
    render_atlas(store) -> atlas_doc             # 统计渲染，注入件

    # 查询侧（vgi 命令，只读 atlas.sqlite；语料正文的 rg/read 不变）
    vgi atlas-schema                      -> 打印 atlas_doc
    vgi atlas-docs [--tag F=V]… [--field NAME=V]… [--min-prob τ] [--limit N]
        -> {matched, doc_ids}             # 全部条件 AND 交集
    vgi atlas-doc <doc_id>                -> {fields, tags}

评测与融合的身份仍是 `doc_id`；atlas 只回答"哪些 doc_id 满足谓词"，不排序。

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
抽样实测（2026-09-21，3000 篇粗口径）：front-matter ~99.7%、Category ~8%。

### doc_tags（Jev 受控判定）

```sql
CREATE TABLE doc_tags (
  doc_id TEXT NOT NULL, facet TEXT NOT NULL,
  value  TEXT NOT NULL, prob   REAL NOT NULL,
  PRIMARY KEY (doc_id, facet, value));
CREATE INDEX doc_tags_fv ON doc_tags(facet, value, prob DESC);
```

每 facet 一条 Choice 问题（值集合互斥、受控），`prob` 存所选项概率；阈值不进
索引，`--min-prob`（默认 0.5）查询时定——重设阈值不重建资产。Jev 请求的
`state` = `{title, date, author, domain, categories, infobox, excerpt}`，
excerpt = `body` 去 front-matter/infobox 后前 2000 字符——收割字段先给判定
器看到，减少它在结构化信息上的猜测。

facet schema v1（对应 AtlasNav 四视图的符号化；criteria 全文挂载在
`vgi-rs/prompts/atlas-facets.md`，改词表只改该文件）：

| facet | 视图 | vocab（Choice） |
|---|---|---|
| `entity_type` | Identity | person / org / place / work / event / product / concept / other |
| `doc_form` | —（形态维） | biography / reference / listicle / news / forum / academic / catalog / other |
| `domain` | Topic | arts / sports / science / politics / business / tech / history / society / other |
| `era` | Episode | ancient / pre-1900 / 1900-1949 / 1950-1979 / 1980-1999 / 2000-2009 / 2010-2019 / 2020s / timeless / mixed |
| `geo` | —（地理维） | north-america / south-america / europe / africa / middle-east / asia / oceania / global / none |

Relation 视图不由 Jev 填——infobox kv 已收割进 `doc_meta.infobox`，谓词断言
（jev_triple_poc 管线）属后续 spike 判断，不进 v1。

### atlas_doc（注入画像）

`render_atlas` 的输出是**机械渲染的统计文档**，不含任何文档正文摘录：

    # 语料画像（compile 时间、语料 fp、n_docs）
    ## 字段（收割）       —— 字段名 + 覆盖率 + top 值示例（domain 列表等）
    ## 标签（判定）       —— 每 facet：值 → df、df/N 百分比，按 df 降序
    ## 导航方式          —— atlas_docs/atlas_doc/rg/read 的语义段（描述性）

规模上限 8KB：facet 值全列（受控词表本来小），字段节截 top-20 值。
画像的语义是**地图**：各值后挂的是语料中的文档数（df），不是内容复述——
df≈N 的值无判别度、df 小的值是窄入口，这个区分对调用方可见。

### 导航命令

`vgi atlas-docs`：条件全部 AND——`--tag entity_type=person --tag era=2000s`
= 两 facet 值交集；`--field` 的匹配按字段定：`year`/`has_table` 等值，
`domain` 等值，`title`/`author`/`categories`/`infobox` 子串（大小写不敏感）。
返回 `matched` 全量计数与 `doc_ids`（UTF-8 升序截 limit，默认 200；`matched`
永远真实，截断只截载荷——枚举漏网是唯一不可逆错误）。

`vgi atlas-doc`：单篇画像卡 `{fields, tags}`——`fields` 是 doc_meta 全行，
`tags` 是该篇全部 facet 判定（value+prob）。用于"这篇文档在画像里是什么样"
的核对与画像错误的归因。

`vgi atlas-schema`：stdout 打印 `.vgi/atlas.md` 全文——注入文档的可重取通道
（agent 敲除上下文后仍能拉回地图本身）。

### 不变量

- 画像**组织而不剪枝**：`rg` 不传 docs 仍是全语料扫描兜底（rgx 臂已证），
  atlas 枚举与 rg/read 不互斥——画像错标一篇不会使它从语料消失。
- `atlas.sqlite` 是派生品：`corpus_fp` 写进 atlas_doc 头，语料变则重编译。
- 判定误差是资产的一部分：prob 入库、低 prob 值随阈值暴露，不静默修正。

## Worked example — 收割与渲染

三篇文档：

    A: front-matter {title: "Oliver Mtukudzi", date: "2018-01-24", author: "Reuters"}
       随后 infobox 行 `name: Oliver Mtukudzi` / `birth_place: Harare`
       url=https://www.bbc.com/news/…   body 含 `Category: Zimbabwean musicians`
    B: front-matter {title: "2020 Portuguese Grand Prix", date: "2020-10-25"}
       url=https://en.wikipedia.org/wiki/…   body 含成绩表 `| Pos | Driver |`
    C: 无 front-matter；url=https://www.reddit.com/r/…   无 Category

`harvest_meta` →

    A: {title:"Oliver Mtukudzi", date:"2018-01-24", year:2018, author:"Reuters",
        domain:"bbc.com", categories:["Zimbabwean musicians"],
        infobox:{name:"Oliver Mtukudzi", birth_place:"Harare"}, has_table:0}
    B: {title:"2020 Portuguese Grand Prix", …, year:2020, author:NULL,
        domain:"en.wikipedia.org", categories:[], has_table:1}
    C: {title:NULL,…, domain:"reddit.com", categories:[], infobox:{}, has_table:0}

`doc_tags` 判定（示意）：A entity_type=person(0.97) domain=arts(0.9)；
B entity_type=event(0.98) domain=sports(0.95)；C entity_type=concept(0.6)。

`atlas-docs --tag entity_type=person` → `{matched:1, doc_ids:["A"]}`；
`--tag domain=sports --field has_table=1` → `[B]`；`--field domain=bbc.com` → `[A]`。

atlas_doc 渲染节选：

    ## 标签（判定）
    ### entity_type
    - person 33.3%（1）· event 33.3%（1）· concept 33.3%（1）
    ### domain
    - arts 33.3%（1）· sports 33.3%（1）

## Anchor

**Input:** 上例三篇 body+url。
**Expected:** doc_meta 字段如上表（含 year 提取、domain 去 www、categories 数组、
has_table 判定）；`atlas-docs` 三个条件查询的 doc_ids 如上。
**Enforced by:** `test_anchors.py::test_atlas_meta_harvest`、`test_atlas_query`

**Input:** 上例 doc_tags。
**Expected:** atlas_doc 含 `entity_type` 节、`person 33.3%`、df 降序；
渲染输出 ≤8KB。
**Enforced by:** `test_anchors.py::test_atlas_render`
