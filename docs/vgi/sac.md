---
module: sac
provides: locate, traverse, verify（类型化三操作）；op 校验；harness 权威台账
depends_on: [retrieval, eval]
---

# SAC — Search-as-Code 类型化操作协议

agent 级评测臂 `ANSWER_EVAL_SAC` 的执行契约。模型在 `vgi_code` 块里写的不是任意检索调用，而是**三个类型化操作的组合**；harness 负责结构（校验、候选集、台账），模型负责判断（查询词、verdict、下一步走向）。

设计动机见 §约束分诊：830 题归纳出的 Locate–Traverse–Verify 三原语是检索推理的最小内核；本协议把三原语变成可调用的接口，使「枚举场次靠脑内回忆」「搜索 20 次零读正文」这类结构错误在机制层不可能发生。

## Interface

模型代码块内可调用的检索面是七个类型化操作——**原语是底层工具的组合编排，不是一一对应的包装**。观察（locate/read/traverse/probe）与断言（judge/submit）分离：判断只能在观察之后。

    locate(query: str, limit: int = 30) -> {hits, total_candidates, suppressed}
    # Candidate = {doc_id, rank, offset, snippet}
    # 语义：把一条可检索约束投影成查询，落候选文档。组合 = retrieval.search。
    # 已展示候选抑制：返回前过滤掉 known_docs 中已有 doc_id——每次 locate 只见
    # 新候选，反复检索的噪声不重复占位；suppressed 记本次深池中被抑制的已见数，
    # suppressed 大且 hits 少 = 该方向的候选已被挖尽。

    read(doc_id: str, hint: str = "", offset: int = 0, limit: int = 4000)
         -> {text, offset, char_len}
    # 语义：读候选正文——观察，不判断。组合 = rg(doc, hint) 命中定位
    # → 按 char_offset 起读窗口（hint 为空或零命中则从 offset 读）；
    # char_len 暴露窗口覆盖率。doc_id 须 ∈ known_docs。
    # 读过的文档在候选表上记 pending（已读未判）。

    judge(doc_id: str, constraint: str, verdict: str, note: str = "")
    # 语义：对已读候选写约束判定——断言。verdict ∈ {supports, refutes, unclear}，
    # 调用即写 check。doc_id 须 ∈ read_docs（本次任务中 read 过的文档）——
    # 判断只能在观察之后，读闭包强制这一顺序。

    traverse(doc_id: str, target: str, limit: int = 10) -> {mentions, hits}
    # 语义：从该文档走向 target 实体——组合 = rg(doc, target) 取提及上下文
    # + search(target) 取目标文档候选，一跳两个面。
    # doc_id 须 ∈ known_docs；target 是模型从正文读出的实体名。

    probe(doc_id: str, pattern: str) -> {matched, matches}
    # 语义：文档内命中定位（rg 直面）——长文档里先探段再决定 read 的窗口。
    # doc_id 须 ∈ known_docs。

    submit(doc_id: str, constraint: str, answer: str) -> {submitted}
    # 语义：答案交付的唯一通道。门控：doc_id ∈ 候选集 且该 (doc_id, constraint)
    # 已有 verdict=supports 的 check——答案必须锚定到已核候选，记忆交卷不被接受。

    ledger(constraints=None, hypothesis=None)    # 保留：假设/候选备注的自由字段

**KNN/related 不作为导航原语**：它是可靠性未验证的全局理解辅助——以 `nearby` 字段被动注入 read/traverse 的返回（该 doc 的质心近邻 top-3 doc_id 提示），模型可用可弃，不占预算、不进闭包记账。

`search` / `rg` / `related` 原始函数**不再暴露**（`read` 是 SAC 观察原语，非底层 read 直面）。`asyncio` / `json` / `re` 仍预导入，`asyncio.gather` 可用——同原语多实例并发（如 gather 多个 read）是合法且鼓励的。

## Semantics

### 校验（执行前，AST 级）

`vgi_code` 收到代码后先走 AST 校验，不通过则不执行、直接返回 `op_error` 反馈（不计检索预算，与语法错误同通道）：

1. **调用白名单**：可调用名 ∈ {`locate`, `traverse`, `read`, `probe`, `judge`, `submit`, `ledger`} ∪ `asyncio.*` ∪ **安全内建清单**：
   `print len str int float bool list dict set tuple range enumerate zip sorted min max sum abs round any all isinstance repr format join`。
   显式拒绝 `open eval exec compile __import__ getattr setattr delattr globals locals vars dir`（`getattr` 动态分发可静态绕过白名单）；危险模块照旧由审计屏障在事件层兜底。出现 `search`/`rg`/`related` 等未暴露函数 → `op_error: invalid op 'search'; allowed: locate, traverse, read, probe, judge, submit, ledger`。
2. **doc_id 闭包**：`read`/`traverse`/`probe`/`submit` 的 doc_id 参数（字面量或静态可解）必须 ∈ `known_docs`——harness 从历次 `locate`/`traverse` 返回事件自动维护的候选集。引用未见过的 id → `op_error: unknown doc_id '99999'; not in located candidates`。动态 doc_id（变量）在运行时逐调用检查，同样拒绝。
3. **读闭包**：`judge` 的 doc_id 必须 ∈ `read_docs`——历次 `read` 返回事件维护的已读集合。未读先判 → `op_error: doc '99999' not read yet`；判断只能在观察之后。

校验失败是**给模型的反馈信号**，不是惩罚：返回 `{"error": "op_error ...", "allowed_ops": [...]}`，模型下一轮可修正。

### 台账（harness 权威）

约束状态不再依赖模型自报格式——`judge` 的参数即台账写入：

- harness 维护 `constraints`：模型首次 `ledger(constraints=[...])` 登记条目（沿用现有宽容归一化：字符串/位置列表/dict 映射都收）。
- 每次 `judge(doc_id, constraint, verdict, note)` 向该约束追加一条 per-doc check `{doc_id, verdict, note}`；**同一约束可对多篇候选各记一条**（枚举核对场景）。
- 约束 status 聚合 checks：`supports→verified`（任一 supports 即 verified）/ 全部 `refutes→refuted` / 其余 open。`evidence` 取最近一条 supports 的 doc_id。
- **auto-upsert**：judge 引用的 constraint 未登记过 → 自动建条目（condition 缺省取 constraint 文本）——不要求先 ledger 登记再 judge。
- 每轮回显不变：台账非空时渲染 system 消息钉在尾部。deadline 兜底照旧用 `hypothesis`。

模型自由文本记账（`ledger(hypothesis=...)`）保留，用于假设和候选备注——结构性字段（约束状态）只由 judge 写。

### 候选表与答案交付

- **候选表**（harness 维护）：`locate`/`traverse` 返回的 doc_id 自动登记为候选行；judge 的 check 按 `(doc_id, constraint)` 挂到行上。台账按约束组织、候选表按文档组织——同一批 check 的两个视图。
- 台账回显追加候选段：已判候选逐行列其约束判定（`11557：coach=supports; race=refutes`）；**已读未判**候选单列（pending 欠账可见）；未读候选合并为一行 id 列表——「候选枯竭」「有候选未读」「读了未判」每轮可见。
- **submit 门控**：`submit(doc_id, constraint, answer)` 要求该 `(doc_id, constraint)` 在 checks 里有 `supports` 记录。不满足 → `op_error` 反馈并列出该候选已有的 supports 约束；满足 → 运行结束，answer 锁定为交付答案。
- **未锚定文本答复**：循环内出现无工具调用的自然语言答复且未先 submit → 不计为交卷，注入「答案须经 submit(doc_id, constraint, answer) 交付且须锚定已核候选」反馈，循环继续。
- **最后一轮**：预算/轮次/时间耗尽触发 closeout 提示，模型得到**最后一个正常动作轮**——可读、可判、可交卷（工具不剥离，模型被显式告知这是最后一轮，好让它来得及锚定交付）；该轮结束后运行终止。
- **答案交付** = submitted 答案；无 submitted → 台账 `hypothesis`（未锚定）；再无 → 弃权（空答案）。`anchored` 字段记录答案是否经 submit 交付——无免锚定文本通道。
- `submit`/`probe` 的 doc_id 受候选闭包约束；`judge` 受读闭包约束。

### 预算与并发

- 每个检索原语计 1 次调用——组合内部多底层调用不另计（traverse = rg+search、read = rg+read 各算 1 次）。`probe` 计 1 次。`judge`/`submit`/`ledger`/`nearby` 注入免费（judge 只写台账不检索）。
- `op_error` 不耗检索预算但**消耗轮次**（MAX_ROUNDS 自然约束刷屏）。
- 枚举密集型题（需 N×read）可能顶到预算——这是设计意图：预算压力逼模型优先用锚点而非全枚举。
- 块内上限 `CODE_MAX_CALLS=12`、全局 `MAX_TOOL_CALLS`、超时、审计屏障、`main` 自动调用、stderr_tail 回传——全部沿用既有 SAC 运行时语义不变。
- `asyncio.gather(locate(a), locate(b), locate(c))` 合法：同原语并发扇出。

### 阶段机：**不设**

操作顺序无强制。第一轮可以 locate 也可以直接 traverse——链式题的入口本来就是弱锚点。顺序自由度靠两样软信号引导而非硬闸：

- `known_docs` 闭包让 read/traverse 跟随 locate，`read_docs` 闭包让 judge 跟随 read——判断只能在观察之后；
- 台账回显持续暴露「未决约束」，构成行为梯度。

### 组合模式：枚举物化（非第八原语）

"全集约束"（all/top-N/each）逐元素核对的成本是 N×read。当语料存在枚举型文档（历届名单、集合列表）时，模式为 `locate(枚举文档) → read 读入 → 块内集合运算 → judge`：1 次读替代 N 次逐元素核对，成员判定在代码内完成、零检索成本。该模式**不构成新原语**：检索面与 read 完全一致（doc_id∈known_docs → 正文），差别仅在下游消费方式——枚举文档作为约束的证据载体，note 字段可承载抽取的集合。谓词排序同理：多条约束作用同一候选集时，先核区分度高且便宜者，贵谓词只应用到幸存者。

### 非目标

- 不是安全沙箱：校验 + 审计钩子是评测完整性屏障，逃逸尝试会留在 trace 的 code 字段。
- verdict 的真实性是模型判断，harness 只保证「填了槽」。判错的约束会进台账——那是测量对象，不是 bug。
- 不要求模型预先写好完整计划；允许 locate 结果驱动后续。
- 本协议只管 SAC 臂；JSON 工具臂保持不变（对照组）。
- `Candidate.snippet` 沿用 search 返回的 ~600 字符截断；`locate` limit 上限 30 同 search。
- anchor 测试在 `docs/vgi/anchors/`，被测实现在 `vgi-rs/scripts/challenge20-answer-eval.py`——anchor 以 subprocess/`importlib` 方式加载该脚本调用 `tool_code`。

## Worked example — 一题的执行轨迹

题：`在哪场 F1 大奖赛前 11 名完赛者都赢过大奖赛（截至 2023.12）？其中一位车手的表现教练在私人健身房工作、持运动科学硕士。`

    r0 模型块:
      ledger(constraints=[{id:"coach", condition:"教练=私人健身房+硕", ...},
                          {id:"race", condition:"场次:前11全胜者+碰撞+罚时", ...}])
      cs = await locate("performance coach private gym motorsport Master's Sport Exercise")
      print(cs)
    → 合法（白名单内），执行；locate 计 1 次；known_docs += {11557, 96544, 65404, ...}

    r1:
      t = await read("11557", hint="private gym")
      print(t["text"][:2000])
    → doc_id 11557 ∈ known_docs → rg 定位 → read 执行；计 1 次；read_docs += 11557
      await judge("11557", "coach", "supports", note="Tom Clark 是 Ocon 表现教练")
    → 11557 ∈ read_docs → 合法；台账 coach→verified(11557)

    r2:  # read 的正文提到 Ocon → traverse 一跳：rg(11557,"Ocon") 取提及
        # + search("Esteban Ocon") 取目标文档候选
      rs = await traverse("11557", "Esteban Ocon")
    → 合法；计 1 次；known_docs += rs.hits 的候选

    r3:
      t = await read("79680", hint="lap 1")
      await judge("79680", "race", "supports", note="前11皆胜者+lap1 T4碰撞")
      await submit("79680", "race", "2020 Portuguese Grand Prix")
    → 台账 race→verified(79680)；submit 门控通过，作答锁定

对照违规：

    r_x: await verify("79680", ...)            → op_error: invalid op 'verify'
    r_y: await read("12345")                   → op_error: unknown doc_id '12345'
    r_z: await judge("99999", "c", "supports") → op_error: doc '99999' not read yet

## Anchor

**Input:** 代码块 `await search("x")`。
**Expected:** `op_error`，未执行，不计预算。
**Enforced by:** `docs/vgi/anchors/test_anchors.py::test_sac_op_whitelist`

**Input:** `read("不在known_docs的id")`。
**Expected:** `op_error`，未执行。
**Enforced by:** `test_anchors.py::test_sac_docid_closure`

**Input:** `judge("未读过的id", "c", "supports")`。
**Expected:** `op_error`（读闭包），未执行。
**Enforced by:** `test_anchors.py::test_sac_judge_read_closure`

**Input:** `locate(...)` 命中含 11557 → `read("11557")` → `judge("11557", "c", "supports")`。
**Expected:** 台账 `c` 状态 `verified`、evidence=`11557`；块内计数 = 2。
**Enforced by:** `test_anchors.py::test_sac_judge_writes_ledger`
