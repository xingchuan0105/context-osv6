---
module: atlas-loop
provides: atlas 臂协议（atlas/rg/read/judge/todo 生命周期/answer）；todo 上下文分区与敲除；检索日志文档
depends_on: [atlas, retrieval, eval]
---

# Atlas-Loop — 画像导航臂 + todo 上下文生命周期

agent 级评测臂 `ANSWER_EVAL_SAC=4|atlas` 的执行契约。语料入口是 **atlas
视图通道（四视图排序）+ 字段枚举 + 区域导航 + rg 全语料扫描兜底**——
无 `search`/`grep`，全文检索退场（画像导航臂，对照 rgx）。上下文不是
单调增长的成绩单：todo 是**上下文所有权单位**，子任务完成即把全部内容
蒸馏进检索日志文档、原始片段从 ReAct 消息列表敲除——治"记忆风暴"
（先验覆盖证据）与"噪声碎片"（窗口被消费过的载荷占满）两个病灶。

先例映射（[research-atlas-profile.md](research-atlas-profile.md) §4）：
findings/日志 = DR-DCI 被保留的工作区；被敲除的 span = 被丢弃的 h_t；
触发从"失败后一次"下沉到"每 todo 完成时"；标记形态同 tool-result
eviction；日志文档即 filesystem-as-context。

## Interface

`vgi_code` 内顶层 `await` 可调（组合语义同 sac.md，检索类计预算）。

开局注入两块 system 消息：`## 语料画像`（atlas.md 全文）+ `## 查询
视口`（`vgi atlas-viewport --query <题目>` 预计算结果——视口是**强制
开局件**不是可选调用，对应 AtlasNav 的初始视口；模型可再调
`atlas_viewport` 为子问题换视口）。视口的消费也是代码固定的：
全部叶 hits 直接注入候选台账（来源标 `viewport:P*`），每轮状态块
candidates 表里常驻——模型不需要"想起"视口，工作集就在那里。

    atlas()                            -> {profile: str}
    # 重取注入画像（= vgi atlas-schema 全文）。免费。

    atlas_docs(fields={}, limit=200)   -> {matched, doc_ids}
    # 收割字段谓词枚举。组合 = vgi atlas-docs --field…。matched 全量真实
    # 计数；doc_ids 截 limit——截断可见，matched 是"该谓词在语料里的 df"。

    atlas_view(view, query, k=50)      -> [{doc_id, score, parent, leaf}]
    # 单视图通道排序。view ∈ {topic, identity, episode, relation,
    # lexical}——通道语义由画像文档给出，agent 按题意自选（无路由器，
    # 见非目标）；lexical = BM25 池化文档序，字面命中保底。

    atlas_views(query, k=50)           -> [{doc_id, score, …}]
    # 五通道 RRF 融合（四视图×1/8 + 词法×1/2）——不知道该走哪个
    # 视图时的宽入口。

    atlas_route(query)                 -> {weights: {view: prob}}
    # Jev 判定路由：对四视图各发一个 Noul（"回答此问是否需要 X 类
    # 证据"），返回概率图。agent 可选——把 weights 当 atlas_views 的
    # 通道权重用，或只当第二意见对照自选通道；不替代模型按画像自选，
    # 价值在路由决策可回放（低置信 = prob 全低 → 权重自然趋平）。
    # 计一次判定调用。

    atlas_viewport(query, k=200)       -> {weights, parents}
    # 查询相关视口（AtlasNav 的初始视口对应物）：Jev 路由权重加权
    # 五通道 RRF → 文档优先级 max-pool 到叶、再父区 → top-10 父区
    # × ≤3 叶，叶带对比标签/锚点标题/驱动命中 doc。语义题的开局
    # 地图：回答"这条查询最该先看哪几个区"。内部含一次 Jev 判定；
    # Jev 不可用或四概率全低 → 均匀语义+词法 1:1 回退（同 atlas_views
    # 配比）。计一次检索调用。

    atlas_regions()                    -> [{region_id, label, n_docs, anchors}]
    # 大区清单：对比标签 + 规模 + 锚点标题。先圈区再开文档的粗粒度入口。

    atlas_region(region_id)            -> {label, members, anchors, bridges}
    # 单区成员与锚点/桥（跨叶区的最强关联边）。

    atlas_doc(doc_id)                  -> {fields, sigs, region, neighbors}
    # 单篇画像卡：收割字段 + 签名头 + parent–leaf 地址 + 各视图 top 邻居。

    rg(pattern, docs=None)             -> {matched, hits, doc_ids, matches}
    # 同 rgx：docs=None 全语料扫描（永不衰减的直达通道）；doc_id 列表或
    # "candidates" 限域。per_doc 计数永不截断。

    read(doc_id, offset=0)             -> {text, coverage, table?, note?, ...}
    # 同 rgx 自动窗口语义。

    judge(targets, questions, task=None) -> {results, usage}
    # 同 rgx：批量判定委托，≤300 targets/次。

    todo(id, text)                     -> {todo: {id, text, status}}
    # 开项/聚焦：id 不存在则创建并入栈成为当前项；已存在则把焦点切给它。
    # 免费。栈顶 = 唯一活跃 todo；后续 SDK 事件的上下文归它所有。

    done(id, findings)                 -> {closed, log_entry}
    # 收项：id 必须是栈顶（否则 hint，不收）。findings 是蒸馏结论
    # （含 doc_id@offset 证据指针）——它与该 todo 名下全部原始上下文
    # 一起追加进检索日志文档，随后该 span 从消息列表敲除。

    drop(id, reason)                   -> {closed, log_entry}
    # 弃项：同 done 的日志+敲除，status=dropped，findings 记放弃理由。

    log(offset=0, limit=4000)          -> {text, total_chars}
    # 读检索日志文档（敲除后唯一的取证回读通道）。

    answer(text)                       -> {submitted}
    # 交付通道，语义同 sac.md。

`asyncio`/`json`/`re` 等预导入与安全内建白名单沿用 sac.md 校验器；
`_TYPED_OPS` 换成本臂操作集。

## Semantics

### todo 栈与上下文分区

- harness 给每条 assistant/tool 消息打**归属标记**：插入时刻的栈顶 todo id
  （栈空归 `_root`——永不敲除，模型不开项则全上下文存活，退化为 rgx 行为）。
- 栈规则：同刻至多一个活跃 todo。`todo(id)` 在另一项活跃时**切焦不并栈**——
  原项保持 open，新项（或已有项）成为栈顶；嵌套子任务靠"在父项内开子项、
  子项 done 后再收父项"表达，父项 span 自然含子项已折叠的标记。
- `done`/`drop` 只许收栈顶。收非栈顶项返回 hint：`op_hint: t_x 非当前项；
  当前 t_y——先收/弃 t_y，或先 todo(t_x) 不切栈的乱序收项不支持`。免费，
  不耗预算——收序约束是敲除粒度正确的前提，不是惩罚。

### 敲除（eviction）

**当前默认关闭**（`ANSWER_EVAL_EVICT=1` 才开）——618g 实测：敲除
正常生效后模型花 ~5 轮审计"这条归档 findings 是不是我自己写的"
（来源怀疑循环），收益没盖住这个副作用。记档（步骤 1）始终执行；
步骤 2/3 的敲除+标记仅 EVICT 开启时生效。以下协议按开启态描述：

`done(id, findings)` 触发，发生在**下一次 LLM 调用前的消息装配点**：

1. **记档**：检索日志文档 `log-{qid}.md` 追加一节——`## {id} {text}`
   + findings 原文 + 该 todo 名下 span 的原始载荷（工具返回全文、按调用
   序）。"所有的内容记文档"= 蒸馏结论 + 原始 span 都落盘，敲除不丢信息。
2. **敲除**：该 todo 归属的全部消息从消息列表移除，原位插入一行标记：
   `〔todo {id} 已归档 → log#{entry}；findings 见日志〕`。标记归属父项。
3. **回显**：每轮的 system 状态块渲染——todo 清单（id+status+text 全列）
   + 日志头（各条 findings 行，按条目截到总量 ≤2000 字符）+ 候选/已读
   状态（沿用 sac.md 的渲染管线）。蒸馏记忆活着，原料死亡。

敲除的单位是消息不是 token：assistant tool_call 消息与其 tool 响应同进退；
块内并发（gather）产生的消息同归插入时刻栈顶。`_root` 段（todo 之前的探索）
不敲——它是模型的自由热身区，容量兜底由既有轮次/预算机制负责。

### 检索日志文档

`.eval/<out>/log-{qid}.md`，harness 写、模型经 `log()` 读：

    # 检索日志 {qid}
    ## t1 枚举场次类    [done]
    findings: …（doc_id@offset 指针）
    <details>span 原始载荷（N 次调用）…</details>
    ## t2 验证成绩表    [dropped]
    findings: 放弃理由…

日志头 = 各节 findings 行（不含 details 折叠体），每轮回显；`log()` 返回
全文窗口用于回看。judge 的 `context` = 日志 findings 行 + 存活 span 的
原始 context（与既有 eval 口径兼容：裁判看到的是"已读证据+蒸馏结论"）。

### 答案与预算

`answer`、`closeout`、拦截未锚定答复、deadline 回退语义全部沿用 sac.md；
`submitted` 后经 `answer` 交付。`answer` 双闸：**出处闸**（沿 sac.md
_cite_gate——引用的 doc_id 必须已读，否则拒收）+ **蕴含闸**（被引且
已读的 docs 各发一次 Jev noul"该文档是否支撑此断言"，max p ≥ 0.5 放行；
拒收时 per-doc 概率打印 stdout 供下一轮修正）。无引用文本（诚实
"不确定"式交卷）放行。预算记账：atlas_docs/atlas_view/
atlas_views/atlas_regions/atlas_region/atlas_doc/rg/read/judge 计检索
调用；atlas/todo/done/drop/log/answer 免费——**answer 内含的蕴含判定
按 1 次 judge 计账**（真实 token，防闸滥用）。op 校验失败走 op_error
同通道。

### 非目标

- 不训查询路由器（AtlasNav 的路由器给视图通道配权重；本臂由模型按画像
  里的视图语义自择通道，`atlas_views` 的全通道融合是兜底入口）。
  `atlas_route` 是可选的判定辅助，不是替代路由器的等价物。
- 不做 span 内的部分敲除/摘要重写——敲除是原子操作，findings 质量是
  模型职责（写差的 findings 会被日志欠账暴露）。
- 不验证 findings 与 span 内容的一致性——与 sac.md 同：形式保证归
  harness，语义忠实是测量对象。

## Worked example — 一题的 todo 生命周期

题：F1 约束满足类（同 sac.md 例）。

    r0 块:
      await todo("t1", "枚举大奖赛成绩报告类文档")
      d = await atlas_view("episode", "Grand Prix race results first lap",
                           k=200)
      print(len(d), [x["doc_id"] for x in d[:10]])
    → 200 条按 episode 通道排序的候选；登记候选集；消息归 t1

    r1:
      s = await rg(r"\|\s*Time/Retired\s*\|", [x["doc_id"] for x in d])
      sc = await rg(r"(?is)(lap 1|first lap).{0,400}(collision|contact)",
                    list(s["hits"]))
      await done("t1", f"成绩表页 {len(s['hits'])} 篇；lap1 事故 "
                       f"{sc['hits']}；幸存首位 {max(sc['hits'],key=sc['hits'].get)}")
    → 日志追加 t1 节（findings + 两次 rg 原始返回）；r0/r1 的 atlas/rg
      消息从上下文移除，留标记行。计 3 次检索调用。

    r2:  # 上下文只剩：system×3 + question + 状态块 + t1 标记行
      await todo("t2", "验证幸存场次前 11 名身份")
      r = await read("79680")
      rows = [x.split(" | ") for x in (r.get("table") or [])]
      top11 = [c[2].strip("†* ") for c in rows if c and c[0].isdigit()][:11]
      await done("t2", "79680 前11名=" + ",".join(top11))
    → 同上敲除。

    r3:
      # 成员判定：胜者名单页经 atlas/rg 定位后 read，⊆ 在代码里做
      …
      await answer("2020 Portuguese Grand Prix")
    → 交付。

对照违规：

    done("t1", …) 而栈顶是 t2   → op_hint，不收不敲除，下轮可修正
    todo 从未调用              → 全部消息归 _root，永不敲除（行为=rgx）

## Anchor

**Input:** 消息列表 [sys, q, a1(search,t1), t1out, a2(read,t1), t2out,
todo(t1)→done(t1,"f")]，归属 {a1,t1out,a2,t2out}→t1。
**Expected:** done 后消息 = [sys, q, marker(t1)]；log-{qid}.md 含 t1 节、
findings "f"、span 原始载荷；状态块回显 t1=done。
**Enforced by:** `test_anchors.py::test_atlas_eviction`

**Input:** 栈 [t1, t2]（t2 顶），done("t1", "f")。
**Expected:** op_hint 返回；t1 仍 open，无敲除无日志追加。
**Enforced by:** `test_anchors.py::test_atlas_done_order`

**Input:** 全程不开 todo 的事件流。
**Expected:** 消息列表不敲除任何项；标记全部归 `_root`。
**Enforced by:** `test_anchors.py::test_atlas_root_no_evict`
