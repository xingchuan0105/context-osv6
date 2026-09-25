---
name: knowledge-base-api-detail
description: >-
  L2 runtime detail for knowledge-base: empty/truncate/fail tables, minimal
  success code shapes, SELECTED/KEEP full tables, citation markers and
  code_execution_result line format. Disclosed on first retrieve round or after
  sandbox error; not every-round always-on.
---

## 并行与依赖（KB 侧）

相互独立的 `client.*` 调用在**同一代码块**内并行发出是默认形态（同块 `asyncio.gather`）。同块内各方法空/非空彼此独立；存在依赖时（如 `grep` 的 `doc_ids` 来自 docscope）按顺序 await。

宿主 `<loop_budget round baseline_rounds max_rounds>` 描述 retrieve 回合进度：常见基线 2 为软参考（如进度 3/2 表示已超过基线）；不依赖前序回传的 lexical/grep 适合首块一次扇出，有依赖链的步骤再进下一回合。

## 最小可成功首块（示例形态）

**A. 独立检索同块并行（无依赖）**

```python
import asyncio
chunks, hits = await asyncio.gather(
    client.lexical("实体名 属性槽"),
    client.grep("关键编号或金额字面"),
)
print("lexical n=", len(chunks), "grep total=", hits.get("total_hits"))
for c in chunks[:3]:
    print(c.get("alias"), (c.get("content") or c.get("text") or "")[:120])
```

**B. 关系型：双端 lexical 并行**

```python
import asyncio
side_a, side_b = await asyncio.gather(
    client.lexical("实体甲"),
    client.lexical("实体乙"),
)
print("side_a n=", len(side_a), "| side_b n=", len(side_b))
```

**C. 有依赖：docscope 先拿 doc_id 再 grep**

```python
# doc_id 来自 docscope 注入或上一轮回传后再 grep（勿对未知 doc_id 盲调）
hits = await client.grep("注册号", doc_ids=["<doc_id>"])
print(hits.get("total_hits"))
```

## 空结果、截断与失败

| 观察 | 含义 |
|------|------|
| `lexical` 返回 `[]` | 该 query 下无片段入选；换措辞/换方法后可能仍有结果 |
| `route`：`candidates=[]` | `qfacets` 全低于 theta 或该 scope 无对应分面行；换 theta/换词面/换轴面 |
| `route`：`qfacets` 有高分但 pool=0 | 查询侧判定成立而语料侧无对应分面——主题在库内可能真的稀薄 |
| `facet`：`n_chunks=0` | 该 `(axis,label)` 在 scope 内无 p≥theta 行；标签属闭集，写错轴/标签会被拒 |
| `read`：`char_len < len` 或空 text | 窗口越过 body 末尾或坐标不命中；`total_chars` 是 body 全长 |
| `judge`：`results[i].error` | 该 target 解析或判定失败（越界 doc_id、坏 questions 形态）；单点失败不影响其他 target |
| `note`：`error: quote not verbatim` | quote 非该 eid 条目的逐字片段——回该条目输出原文逐字复制（≥20 字符，空白折叠比对） |
| `note`：`error: no ledger entry` | eid 未登记；eid 印在每条 route/facet/grep/read 返回的 `eid` 字段，或先 `ledger()` 回查 |
| `answer`：`claim lacks note_ids/evidence` | 该 claim 无支撑；先 `note` 登记或在 claim 内联 `evidence[{eid,quote}]` |
| `stage_document`：`workspace_required` | 会话无工作区 scope——阶段文档只落工作区；纯个人会话不能调 |
| `stage_document`：`stage_failed` | 落库或入队失败（工作区不存在、对象存储写入失败）；分析稿还在，可换 title 重试 |
| `grep`：`total_hits=0` | 该 pattern 无行命中；pattern 形态（如 `\| 值 \|`）常影响结果 |
| `grep`：`matched_by=regex_fallback` | 字面 0 命中后宿主按正则重试命中；计数口径以该语义为准 |
| `truncated=true` 或 hits 达 `max_hits` | 回传是样本，不是全库枚举；计数结论以 `total_hits` 为准，**已见** hits/content 仍是有效证据 |
| list 非空但无目标字段 | 主题相关 ≠ 主张已覆盖 |
| content 已含条目，却称「被截断无法作答」 | 与 observation 不一致：已见正文覆盖状态仍为已覆盖 |
| `stderr` 非空 | 执行失败；下一轮可给修正后的同一形式代码块 |
| 未调用某方法 | 该方法下的证据状态仍为未知，不是 0 命中 |
| 连续轮次新 alias = 0 | 同一查询形态下检索面已饱和；收窄或定稿是常见下一步。未试角度不受此推断 |

同块并行多种方法时，各方法的空/非空彼此独立。

## SELECTED / KEEP 细则

命中常带 **`alias`**（如 `#1`）。下列只补 KEEP 与工作集（本通道不写用户终答）：

| KEEP 观察 | 含义 |
|-----------|------|
| 前缀 | `KEEP` 或 `保留`，后接 `:` / `：` |
| 条目 | **`#alias`**（不是 chunk_id） |
| 无 KEEP / 空列表且无法解析 | 宿主**保持**上一轮工作集（sticky） |
| demote | `KEEP_DROP: #5`（或 `保留删除`） |
| 与后续合成 | KEEP 过的 alias 供合成选用；本通道不写文末 `SELECTED` |

出现 `KEEP` 后下一轮主上下文带 `[ews_active]`；进入合成前宿主末端再注 `[evidence_reread]`。  
**KNOCKOUT** 硬抑制已关闭。离开检索前的覆盖闭合见薄层 **strategies**。

## 引用标记与回传块格式

- `[[cite:<chunk_id>]]` —— 终答文档块引用；只圈 cite 不圈 alias 时引用状态与 SELECTED 无关。
- `[[image:<chunk_id>]]` —— 内联图片块引用。
- `[[web:n]]` —— 联网引用索引。

`<code_execution_result>` 内部为逐块观察行：

`[block N] stdout: …\nstderr: …`

- 成功块固定 `stdout:` / `stderr:`；失败块为 `[block N] Execution failed: …`。
- 证据判定按块内 stdout 是否携带 chunk 载体（uuid 形 id）；占位输出不算证据。
