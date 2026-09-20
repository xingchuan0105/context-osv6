---
module: sac
provides: search, read, rg, grep, todo, answer（底层直面原语+自写计划）；op 校验；harness 侧富反馈
depends_on: [retrieval, eval]
---

# SAC — Search-as-Code 最小原语协议

agent 级评测臂 `ANSWER_EVAL_SAC` 的执行契约。模型在 `vgi_code` 块里写的是**底层检索工具的直接组合**——五个动词与 vgi 命令一一对应，外加 `todo`（agent 自写计划便签，非簿记原语——harness 只存不判）；无路径闭包；harness 负责**反馈**（候选表、抑制、屏幕、提示），模型负责全部判断与编排。

设计溯源：~19 跑迭代证明——被采纳的永远是有信息回报的具体动词；簿记原语（notes/cite/ledger）与强闭包（候选→读→引→答）采纳不稳定且可被语义造假绕过。原语因此收敛到底层直面：`open`/`find` 不再是原语，hint 定位与批筛由模型用 `rg`+`read` 自己编排——原语与底层工具不是一一对应而是组合编排。

## Interface

    search(query: str, for_: str | None = None, limit: int = 30,
           terms: list[str] | None = None)
           -> {hits, total_candidates, suppressed, term_stats}
    # 语义：搜——约束投影成查询，落候选片段。组合 = retrieval.search。
    # for_ 是可选约束标签：候选表按它分组，同一 doc 可出现在多个组。
    # 已展示候选抑制：返回前过滤掉已知 doc_id——每次 search 只见新候选；
    # suppressed 记本次深池中被抑制的已见数，suppressed 大且 hits 少 =
    # 该方向候选已挖尽。
    # term_stats = {词条: 语料命中 passage 数}——每个查询词的语料频率：
    # 稀有词往往是猜测成分（"saudi"），常见词往往是约束成分
    # （"collision"）——模型据此机械判断查询哪半在干活。
    # terms = 词法锚点（对齐 zg 的 fts）：向量路仍跑 query 语义，
    # 词法路改用 terms 独立排序（ranked Should），两路 RRF 融合——
    # "意图"与"硬条件"分离入参，语义里不再稀释锚词。

    read(doc_id: str, offset: int = 0)
         -> {text, offset, char_len, coverage, table, note?, nearby}
    # 语义：读——读文档正文。组合 = retrieval.read。无显式 limit：
    # 自动窗口按文档总长取——≤16000 字符整篇返回，否则首窗口；
    # coverage="已读/总字符"、note 提示续读 offset——欠账显式化。
    # table = 机械抽出的 classification 表行（优先含 Time/Retired 列的
    # 正赛表）——成员判定的输入是结构化数据而非待解析的 prose。
    # nearby 为质心近邻 top-3 doc_id 被动提示（可靠性未验证的全局
    # 理解信号，可用可弃，不占预算）。

    rg(pattern: str, docs: str | list[str]) -> {matched, hits, matches}
    # 语义：找——文档内/跨文档正则扫描。组合 = retrieval.rg。
    # docs 接受单个 doc_id、doc_id 列表或字面量 "candidates"（全部已知
    # 候选）——一次调用筛整个候选表，hits = {doc_id: 命中数} 即「哪篇
    # 值得 read」的机械排序依据；对单文档它是正文定位器（拿 char_offset
    # 再 read 定点读）。

    grep(pattern: str, for_: str | None = None, limit: int = 50)
         -> {matched, doc_ids}
    # 语义：探——语料级精确枚举：返回正文含 pattern 全部词条（AND）的
    # 命中数与前 limit 个 doc_id。组合 = lexical Must 查询。
    # matched=0 即语料不含——缺席信号，记忆猜测的机械判死；pattern 粒度
    # 是精确词条不是主题词。返回 doc_ids 入候选集（带 for_ 标签）。

    todo(text: str) -> {plan}
    # 语义：记——agent 自写计划便签。harness 存原文、每轮渲染回上下文；
    # 唯一跨轮次存活的状态（变量不跨轮）。免费操作，不占检索预算。
    # 与已废弃的 notes 簿记原语不同：内容完全由 agent 自写，
    # harness 不解析不约束——它的价值是"自写承诺 + 工作记忆外化"。

    answer(text: str) -> {submitted}
    # 语义：答——答案交付的唯一通道。无门控：text 即交付内容。
    # 记忆交卷的风险由 trace 审计与 warning 反馈承担，不由门拦截。

`asyncio` / `json` / `re` 预导入，`asyncio.gather` 可用——同原语多实例并发（如 gather 多个 read）合法且鼓励。

## Semantics

### 校验（执行前，AST 级）

`vgi_code` 收到代码后先走 AST 校验，不通过则不执行、直接返回 `op_error` 反馈（不计检索预算，与语法错误同通道）：

1. **调用白名单**：可调用名 ∈ {`search`, `read`, `rg`, `grep`, `todo`, `answer`} ∪ `asyncio.*` ∪ **安全内建清单**：
   `print len str int float bool list dict set tuple range enumerate zip sorted min max sum abs round any all isinstance repr format join`。
   显式拒绝 `eval exec compile __import__ getattr setattr delattr globals locals vars dir`；危险模块由审计屏障在事件层兜底。出现 `locate`/`open`/`find`/`cite`/`notes`/`judge`/`submit`/`related` 等未暴露函数 → `op_error: invalid op 'open'; allowed: search, read, rg, grep, todo, answer`。
2. **无路径闭包**：read/rg 的 doc_id 不做"须先见候选"限制——不存在的 doc_id 由底层工具自然报错（`error`/空结果），模型自校正。

校验失败是**给模型的反馈信号**，不是惩罚：返回 `{"error": "op_error ...", "allowed_ops": [...]}`，模型下一轮可修正。

### 候选表（harness 维护，纯反馈）

- `search`/`grep` 返回的 doc_id 自动登记为候选行，`for_` 参数作为组标签，未打标签归 `_` 组；`read` 成功的 doc_id 记为已读。
- 每轮 system 消息按组渲染：`coach: 已读 11557 | 未读 22248×3 25772`——「有候选未读」「哪篇约束词命中高」每轮可见。
- **查询历史**：候选表附最近 ≤6 条查询词——重复枚举与查询形态自己可见：`已查: "X", "Y", …`。

### 本批命中（线程隔离）

跨查询的 `cand_scores` 累计 max 会被**早发查询线程污染**（教练查询刷高 bio 文档，永远压住后枚举出的场次文档）。候选表首行渲染**最近一次 search/grep 自己命中文档的本次词覆盖排序**：`本批 "查询": 79680×4 43901×3`——枚举产出立刻有自己的排行榜，读选择不再被历史线程劫持。

### trace 观测

`inner_calls` 每条带 `res` 摘要：search→`{hits,total,top5}`；grep→`{matched,ids[:8]}`；rg→`{matched,top5}`；read→`{doc_id,len,char_len}`——评测诊断能看到每次调用的实际返回，不再猜模型看见了什么。

### 被动候选屏幕

模型的 search/grep 查询天然是约束词与猜测名的混合——猜的部分失败无害，约束部分自动干活。**每次 `search`/`grep` 返回后，harness 自动把查询的全部内容词条（≥3 字符、非纯数字、去重、≤12）做成 OR-regex，对本次返回的候选 doc_id 跑一次 rg 扫描**，per-doc 分数 = **命中的去重词数**（从返回命中行提取词条覆盖，非行数——行数会被词密度灌爆，词覆盖面才是判别度），累计进 `cand_scores` 取历次最大值。候选表未读档按分数排序渲染：`未读 79680×5 43901×3`——「读哪篇」变成选最大数的机械题。免费（harness 簿记），不要求模型任何新习惯。

### 空转提示（可观测信号）

连续 ≥3 次 `search`/`grep` 调用之间没有任何 `read` 事件 → 每轮注入 `hint-enum` fewshot（见下节——披露枚举棋步）。read 后 streak 归零，提示自然停止。

### 滞留高分提示（否决同级制）

**淘汰判断与肯定判断同级——都需要语料证据**。最高分未读候选（分数 ≥2）连续 ≥2 轮滞留未读且模型仍在查询 → 追加提示：「最高分未读 X×N 已滞留 M 轮——若推理中已排除它，请用 rg 核对排除依据（记忆否决不计数）；否则按命中数 read 定点」。每篇文档每段滞留期触发一次；最高分易主或该 doc 被读后重新计数。模型要么 rg 验证其记忆否决（否决理由与正文冲突即崩溃），要么读最高分文档——两条路径都收敛到证据。

### rgx 臂（无语义索引 SDK：rg + read + judge）

`ANSWER_EVAL_SAC=3|rgx`：原语收缩为 `rg/read/judge/todo/answer`——无 embedding 无倒排索引，**rg 全语料扫描就是枚举工具**（`rg(pattern)` 不传 docs → 流式全表扫）。CLI `rg` 输出 `{hits, per_doc, elided}`：`per_doc` 计数覆盖整个扫描、永不截断（枚举漏网是唯一不可逆错误）；`hits` 行载荷受 byte_budget 限，`elided` 记未携带的命中数，SDK 以 `note` 回显。全语料 rg 计入 streak/已查历史（等价于 search/grep 的查询动作）。`judge` 是批量判定委托：

- 签名：`judge(targets, questions, task=None)` → `{"results": [{"target", "answers": {qid: ...}}], "usage"}`；targets ≤300/次。
- targets：`[doc_id]` | `"candidates"` | `{"doc_id":d,"offset":o}`（判 rg 命中区 ±750 字符）| `{"text":...}`；**裸字符串一律是 doc_id**（文首 ~1500 字符），内联文本只走 `{"text"}`。锚点：`judge(["79680"])` 与 `judge([{"doc_id":"79680"}])` 判定值相同。
- questions 由模型写（`noul|choice|score` + instructions + criteria），harness 不预制语义——判定质量 = 判定器 × 问题质量。
- 记账：1 次调用不随扇出计；trace `res.judged` 记 `{doc: {qid: p}}`；候选表未读行渲染 `[qid✓/?/✗]已判`。
- 视野边界是模型要知道的："false" = 该窗内不成立，非全文不含。

### 渐进式披露 fewshot（漏斗脚本教学）

v37-v41 实证：删掉提示裸奔 → 模型从未枚举出金标类；逐轮探针式调用不是"检索提示"的必然——funnel 形态可教。两条触发器，payload 都是**完成体程序**不是单步棋：

| 提示 | 触发条件 | 内容 |
|---|---|---|
| 漏斗 `hint-funnel` | 连续 ≥3 次 search/grep 无 read | 完整漏斗脚本：最宽类签名枚举（**一切约束只进记分不进枚举边界**——"as of 2023"这类截止条件误配成枚举边界会漏答案）→ `rg` 逐约束**软记分**排序（字面措辞会漂移，硬过滤会全灭）→ 读幸存者 → `res["table"]` 抽行 → ⊆ 判定 → answer |
| 成员判定 `hint-membership` | 有已读且无 answer | `res.table` 行→车手名集合→逐名 rg 胜者名单页→`set ⊆`→answer |

### 渐进式披露 fewshot（历史形态）

查询形态是纯生成问题：模型枚举不出正确的特征词交集，靠规则文字教不会（22 跑验证）——用 **fewshot 约束概率分布**。本题正确路径拆成三阶片段，每阶只在模型**即将缺那一步**时经可观测信号披露；触发不依赖模型自知困难：

| 阶 | 触发（全部机械信号） | 披露的棋步 |
|---|---|---|
| 枚举 `hint-enum` | 连续 ≥3 次 search/grep 无 read | `grep("Grand Prix lap 1 collision")`——特征词交集枚举场次报告类；含「赛名并集≈全量匹配，无效」反例 |
| 批筛 `hint-screen` | 候选表非空且从未 rg | `rg(约束词, "candidates")` 打全表分 + `rg("Time/Retired|表头字面量", ...)` 结构签名二筛（词密度会顶起提到词的长文，表头只命中真有表的页） |
| 成员判定 `hint-membership` | 轮次过半且有已读且无 answer | 成绩表抽前11 + 名单页抽胜者集 + `set(top11) ⊆ winners` 包含判定 |

条件成立期间**每轮重复注入**（不是一次性提示）——未行动即持续可见，行动后条件消失自然停止。fewshot 文案挂载在 `prompts/sac-typed.md` 的 `hint-enum|hint-screen|hint-membership` 节。

### 答案交付与最后一轮

- `answer(text)` → 运行结束，text 锁定为交付答案。
- **未锚定文本答复**：循环内出现无工具调用的自然语言答复且未先 answer → 不计为交卷，注入「答案须经 answer(text) 交付」反馈，循环继续。
- **最后一轮**：预算/轮次/时间耗尽触发 closeout 提示，模型得到最后一个正常动作轮——可读、可查、可交卷（工具不剥离，显式告知最后一轮，附已读文档清单）；该轮结束后运行终止。无 answer → 弃权（空答案）。`anchored` 字段记录答案是否经 answer 交付。

### 预算与并发

- 每个检索原语计 1 次调用——组合内部多底层调用不另计。`answer`/`nearby`/反馈注入免费。
- `op_error` 不耗检索预算但消耗轮次。
- 块内上限 `CODE_MAX_CALLS=12`、全局 `MAX_TOOL_CALLS`、超时、审计屏障、`main` 自动调用、stderr_tail 回传——沿用既有 SAC 运行时语义不变。
- `asyncio.gather(rg(a,p), rg(b,p), read(c))` 合法：同原语并发扇出。

### 阶段机：**不设**

操作顺序完全自由——无任何闭包。行为梯度只来自反馈：候选表的未读欠账、命中数排序、空转提示、查询历史、已读覆盖事实。

### 非目标

- 不是安全沙箱：校验 + 审计钩子是评测完整性屏障，逃逸尝试会留在 trace 的 code 字段。
- 不验证答案正确性与证据语义契合——harness 只保证形式（调了什么、读了什么、答了什么）；参数记忆 vs 文档事实的冲突、文档间冲突由 trace 与反馈呈现，是测量对象不是 bug。
- 不要求预先写好完整计划；允许 search 结果驱动后续。
- 本协议只管 SAC 臂；JSON 工具臂保持不变（对照组）。
- anchor 测试在 `docs/vgi/anchors/`，被测实现在 `vgi-rs/scripts/challenge20-answer-eval.py`。
- typed 臂的全部模型可见文案挂载在 `vgi-rs/prompts/sac-typed.md`（`## system|closeout|hint-*|intercept` 分节，`__CODE_MAX_CALLS__` 等占位符由加载器填充；`ANSWER_EVAL_TYPED_PROMPT` 可覆盖路径）——prompt 迭代只改该文件。

## Worked example — 一题的执行轨迹

题：`在哪场 F1 大奖赛前 11 名完赛者都赢过大奖赛（截至 2023.12）？其中一位车手的表现教练在私人健身房工作、持运动科学硕士。`

    r0 模型块:
      cs = await search("performance coach private gym motorsport Master's Sport Exercise", for_="coach")
      print(cs["hits"][:5], cs["term_stats"])
    → 执行；计 1 次；候选 coach 组登记；term_stats 显示 private/gym 稀有、coach 常见

    r1:
      h = await rg("private gym", "11557")          # 定位 → char_offset
      t = await read("11557", offset=h["matches"][0]["char_offset"])
    → 组合编排：rg 定位 + read 定点；计 2 次；read_docs += 11557

    r2:  # 场次不可命名 → 约束形枚举
      g = await grep("Grand Prix lap 1 collision", for_="race")
      # {matched: 434, doc_ids: [79680, 43901, ...]} → 候选 race 组登记
      s = await rg("lap 1|collision|penalty", g["doc_ids"][:20])
      # s["hits"] = {79680: 12, 43901: 3} → 按命中数定点
    → 合法；计 2 次

    r3:
      t = await read("79680", offset=7000)
      await answer("2020 Portuguese Grand Prix")
    → 交付，运行结束

对照违规：

    r_x: await open("11557")   → op_error: invalid op 'open'; allowed: search, read, rg, grep, answer
    r_y: await read("99999")   → 底层报错（doc 不存在），自然反馈

## Anchor

**Input:** 代码块 `await open("x")` / `await cite("x","c")` / `await notes(...)`。
**Expected:** `op_error`（白名单），未执行，不计预算。
**Enforced by:** `test_anchors.py::test_sac_op_whitelist`

**Input:** `search` 返回含 11557 → `read("11557")`。
**Expected:** read_docs 收 11557；候选表该 doc 记已读；块内计数 = 2。
**Enforced by:** `test_anchors.py::test_sac_read_marks_candidate`

**Input:** `rg("x", ["11557","79680"])` / `rg("x", "candidates")`。
**Expected:** per-doc 命中数 {11557:1, 79680:2}；"candidates" 展开为已知集。
**Enforced by:** `test_anchors.py::test_sac_rg_batch`

**Input:** `search("lap one collision")` 命中两篇。
**Expected:** 被动屏幕 cand_scores={11557:1,79680:2}；候选表渲染「79680×2」。
**Enforced by:** `test_anchors.py::test_sac_passive_screen`

**Input:** `search` 返回 `term_stats`。
**Expected:** 每词条携带语料命中数。
**Enforced by:** `test_anchors.py::test_sac_term_stats`

**Input:** 两次 search + 一次 read。
**Expected:** 候选表回显含查询历史。
**Enforced by:** `test_anchors.py::test_sac_query_history`
