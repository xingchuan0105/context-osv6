---
name: knowledge-base
description: >-
  Knowledge-base document retrieval via Python sandbox APIs
  (client.lexical / grep). Use when the task needs facts,
  numbers, or citations from mounted knowledge-base documents.
  Not for pure chat without a knowledge base, and not for web-only questions
  (use web / search when only internet is mounted).
disclose_at: retrieve
atomic: true
applicable_modes: [rag]
version: "7.0"
---

## 证据（硬句）

知识库文档侧事实的权威来源 = 本轮及历史轮次 **宿主执行回传**（`<code_execution_result>` 等）中实际出现的内容。回传未覆盖的断言处于 **未知 / 未覆盖**（≠ 语料一定不存在）。覆盖以回传正文为准：`lexical` 的 chunk 正文与 `grep` 命中行同权。题干并置「文档内概念」与「业界框架」时两侧各一主张槽。行级/计数结论需要行级回传（常见于 `grep` 的 `total_hits`）。大段 `print` 会占满回传窗口。

沙箱入口、首块执行、并行 `gather` 见本轮沙箱环境段（不在此复述）。本 skill 检索入口是 **`client.方法名(...)`**；同名点选式原生工具不在此沙箱契约内。

**docscope** 是 skill_request 注入的文档清单/画像（拿 `doc_id`），不是沙箱方法。

## 可用方法（签名卡）

| 作用 | 调用 | 适用 / 局限 |
|------|------|-------------|
| 词面 | `await client.lexical(query)` | BM25 关键词检索；多主张/多实体宜拆多次并行，勿整句单一种子；同义改写可能 0 命中 |
| 行级 | `await client.grep(pattern, doc_ids=None, regex=False, context=0, max_hits=50)` | 行定位/计数；pattern 字面匹配优先，字面 0 命中且含正则元字符（`|` `.*` 等）时宿主自动按正则重试一次，`matched_by` 标注实际语义；`total_hits`=命中**行**数，`chunks[]`=命中行所属 chunk 全文 |
| 分面路由 | `await client.route(query, theta=0.5, doc_ids=None, limit=50)` | 查询侧六轴分面判定 + 软匹配打分；返回 `candidates[{rank, chunk_id, doc_id, offset, len, score, head}]`——**坐标不是正文**，正文走 `read` |
| 分面清单 | `await client.facet(axis, label, theta=0.5, doc_ids=None, limit=100)` | 已知 `(axis,label)` 的 posting list；六轴 subject/domain/form/time/space/relation、34 标签闭集 |
| 段读 | `await client.read(doc_id, offset, len=0)` | canonical body 字符窗；直接消费 route/facet 的 `(offset,len)` 坐标，`len=0` 自动窗口；证据只认这里与 grep 的逐字回传 |
| 充分性判定 | `await client.judge(targets, questions, task=None)` | 每个 target 一次判定；targets=`[{"doc_id":..,"offset":..?}]` 或 `[{"text":..}]`，questions=`{qid: 问句}` 或 `{qid: {"instructions":..,"true":..,"false":..}}`；单点失败回 `{target,error}` 不拖垮整批 |
| 台账 | `await client.ledger()` | 本轮证据台账：route/facet/grep/read 输出自动登记 `{eid, op, args, doc_ids, excerpt}` + 已登记 notes；拿不准出处先回查 |
| 登记 | `await client.note(eid, quote, supports="")` | 把台账条目的原文登记为支撑：`eid` 印在每条取证工具返回的 `eid` 字段；`quote` 必须是该条目内容里的**逐字片段**（≥20 字符，空白折叠比对，不得凭记忆改写）；返回 `ok nN` |
| 交付闸 | `await client.answer(conclusion, claims)` | 校验闸不是交付通道：每条 claim 须挂 `note_ids`（已登记）或 `evidence[{eid,quote}]`（内联逐字校验，通过即登记）；校验通过后由你向用户交付 |
| 阶段文档 | `await client.stage_document(title, markdown)` | 把归纳分析稿落库为工作区文档（`origin=dag_stage`，存为 `{title}.md`）：走标准管线切分/索引/分面编译后与普通上传文档同权，可检索可分享；每轮 DAG 至多一次，workspace 取自会话 scope，无工作区会话会报错 |
| 跨块 | `await client.save(path, data)` / `await client.load(path)` | 仅相对路径 |

无 `top_k`；无 `client.dense` / `client.graph` / `client.struct_*` / `client.doc_summary`（已退役）。换面检索 = 换 query 措辞（术语/同义/缩略）、换 `grep` pattern、换 `facet` 轴标签；实体拆分与并行形态见 **strategies**。

**返回形状：** `lexical` → list[dict]（`chunk_id`/`content`/`doc_id`/`score`/`alias`）；`grep` → `{total_hits, matched_by, hits[], chunks[], truncated}`；`route` → `{query, qfacets, pool_size, candidates[]}`；`facet` → `{facet, theta, n_chunks, chunks[]}`；`read` → `{doc_id, offset, char_len, total_chars, text}`；`judge` → `{results[{target, answers|error}], usage}`。取证四法（route/facet/grep/read）的返回均带 `eid` 字段。

分面流转常见形态：`route(query)` 拿段坐标 → `read(doc_id, offset, len)` 取逐字段落 → `note(eid, quote)` 登记支撑 → `judge` 判充分 → `answer(conclusion, claims)` 校验交付 → 有归纳产出时 `stage_document(title, markdown)` 落库回检索面。

空结果 / 截断 / 失败对照表、回传块格式：见 **api-detail**（首轮或沙箱错误后披露；也可 `{"skill_request":["knowledge-base/api-detail"]}`）。

## 写码形态（FS-C1）

虚构域，只说明形态。

**情境**：核验「北麓茶庄」的注册地字段。  
**观察**：代码块内为 `hits = await client.lexical("北麓茶庄 注册地")`，再 `print` 命中条数与前几条 id/短摘；同块未见 `import os`、`top_k=`、`dense_search`。  
**读出**：stderr 空且宿主 observation 出现 lexical Ok 时，本轮至少完成了契约内检索。

## KEEP（工作集）

多轮工作集：

```text
KEEP: #3, #7
```

（可选 `KEEP_DROP: #5`。）无 KEEP 时宿主 sticky 上一工作集。本通道不写用户终答。

## 策略

首轮默认薄层 **strategies**（覆盖清单、拆分并行、终止观察）。长 spoke 按需：`{"skill_request":["knowledge-base/strategies-…"]}`。
