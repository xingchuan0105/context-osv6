---
module: sac
provides: locate, traverse, verify（类型化三操作）；op 校验；harness 权威台账
depends_on: [retrieval, eval]
---

# SAC — Search-as-Code 类型化操作协议

agent 级评测臂 `ANSWER_EVAL_SAC` 的执行契约。模型在 `vgi_code` 块里写的不是任意检索调用，而是**三个类型化操作的组合**；harness 负责结构（校验、候选集、台账），模型负责判断（查询词、verdict、下一步走向）。

设计动机见 §约束分诊：830 题归纳出的 Locate–Traverse–Verify 三原语是检索推理的最小内核；本协议把三原语变成可调用的接口，使「枚举场次靠脑内回忆」「搜索 20 次零读正文」这类结构错误在机制层不可能发生。

## Interface

模型代码块内可调用的检索面只有：

    locate(query: str, limit: int = 10) -> [Candidate]
    # Candidate = {doc_id, rank, offset, snippet}
    # 语义：把一条可检索约束投影成查询，落候选文档。底层 = retrieval.search。

    traverse(doc_id: str, expect: str = "") -> [Candidate]
    # 语义：沿 doc_id 的引用/邻域走一跳，expect 提示想找什么类型的实体。
    # 底层 = retrieval.related + 该 doc 的窗口片段回传。

    verify(doc_id: str, constraint: str, verdict: str, note: str = "") -> DocText
    # verdict ∈ {"supports", "refutes", "unclear"}
    # 语义：读正文核对一条不可检索约束；verdict 由模型判断，harness 记台账。
    # 底层 = retrieval.read；返回值即正文窗口。

    ledger(constraints=None, hypothesis=None)    # 保留：假设/候选备注的自由字段

`search` / `read` / `rg` / `related` 原始函数**不再暴露**。`asyncio` / `json` / `re` 仍预导入，`asyncio.gather` 可用——同原语多实例并发（如 gather 多个 verify）是合法且鼓励的。

## Semantics

### 校验（执行前，AST 级）

`vgi_code` 收到代码后先走 AST 校验，不通过则不执行、直接返回 `op_error` 反馈（不计检索预算，与语法错误同通道）：

1. **调用白名单**：顶层/嵌套的函数调用名 ∈ {`locate`, `traverse`, `verify`, `ledger`} ∪ 内建 ∪ `asyncio.*`。出现 `search`/`read`/`rg`/`related`/`open`/`import` 危险模块等 → `op_error: invalid op 'search'; allowed: locate, traverse, verify, ledger`。
2. **doc_id 闭包**：`verify`/`traverse` 的 doc_id 参数（字面量或静态可解）必须 ∈ `known_docs`——harness 从历次 `locate`/`traverse` 返回事件自动维护的候选集。引用未见过的 id → `op_error: unknown doc_id '99999'; not in located candidates`。动态 doc_id（变量）在运行时逐调用检查，同样拒绝。

校验失败是**给模型的反馈信号**，不是惩罚：返回 `{"error": "op_error ...", "allowed_ops": [...]}`，模型下一轮可修正。

### 台账（harness 权威）

约束状态不再依赖模型自报格式——`verify` 的参数即台账写入：

- harness 维护 `constraints`：模型首次 `ledger(constraints=[...])` 登记条目（id/condition/status=open）。
- 每次 `verify(doc_id, constraint, verdict, note)` 把该约束的 status 更新为 `supports→verified` / `refutes→refuted` / `unclear→open`，并自动记 `evidence = f"{doc_id}"`、note 落 `note` 字段。
- 每轮回显不变：台账非空时渲染 system 消息钉在尾部。deadline 兜底照旧用 `hypothesis`。

模型自由文本记账（`ledger(hypothesis=...)`）保留，用于假设和候选备注——结构性字段（约束状态）只由 verify 写。

### 预算与并发

- `locate` / `traverse` / `verify` 各计 1 次检索调用（traverse 底层 related+片段读取合并计 1）。`ledger` 免费。
- 块内上限 `CODE_MAX_CALLS=12`、全局 `MAX_TOOL_CALLS`、超时、审计屏障、`main` 自动调用、stderr_tail 回传——全部沿用既有 SAC 运行时语义不变。
- `asyncio.gather(locate(a), locate(b), locate(c))` 合法：同原语并发扇出。

### 阶段机：**不设**

操作顺序无强制。第一轮可以 locate 也可以直接 traverse——链式题的入口本来就是弱锚点。顺序自由度靠两样软信号引导而非硬闸：

- `known_docs` 闭包天然让 verify/traverse 跟随 locate 的结果；
- 台账回显持续暴露「未决约束」，构成行为梯度。

### 非目标

- 不是安全沙箱：校验 + 审计钩子是评测完整性屏障，逃逸尝试会留在 trace 的 code 字段。
- verdict 的真实性是模型判断，harness 只保证「填了槽」。判错的约束会进台账——那是测量对象，不是 bug。
- 不要求模型预先写好完整计划；允许 locate 结果驱动后续。

## Worked example — 一题的执行轨迹

题：`在哪场 F1 大奖赛前 11 名完赛者都赢过大奖赛（截至 2023.12）？其中一位车手的表现教练在私人健身房工作、持运动科学硕士。`

    r0 模型块:
      ledger(constraints=[{id:"coach", condition:"教练=私人健身房+硕", ...},
                          {id:"race", condition:"场次:前11全胜者+碰撞+罚时", ...}])
      cs = await locate("performance coach private gym motorsport Master's Sport Exercise")
      print(cs)
    → 合法（白名单内），执行；locate 计 1 次；known_docs += {11557, 96544, 65404, ...}

    r1:
      t = await verify("11557", constraint="coach", verdict="supports",
                       note="Tom Clark 是 Ocon 表现教练")
      print(t[:2000])
    → doc_id 11557 ∈ known_docs → 执行；计 1 次；台账 coach→verified(11557)

    r2:
      rs = await asyncio.gather(traverse("11557", expect="racer team"),
                                locate("Esteban Ocon 2020 Portugal Grand Prix result"))
    → 合法；计 2 次；known_docs += 新候选

    r3:
      await verify("79680", constraint="race", verdict="supports", note="前11皆胜者+lap1 T4碰撞")
    → 台账 race→verified(79680)；模型作答 2020 Portuguese GP

对照违规：

    r_x: d = await read("79680")            → op_error: invalid op 'read'
    r_y: await verify("12345", ...)          → op_error: unknown doc_id '12345'

## Anchor

**Input:** 代码块 `await search("x")`。
**Expected:** `op_error`，未执行，不计预算。
**Enforced by:** `docs/vgi/anchors/test_anchors.py::test_sac_op_whitelist`

**Input:** `verify("不在known_docs的id", ...)`。
**Expected:** `op_error`，未执行。
**Enforced by:** `test_anchors.py::test_sac_docid_closure`

**Input:** `locate(...)` 命中含 11557 → `verify("11557", constraint="c", verdict="supports")`。
**Expected:** 台账 `c` 状态 `verified`、evidence=`11557`；块内计数 = 2。
**Enforced by:** `test_anchors.py::test_sac_verify_writes_ledger`
