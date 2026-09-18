---
module: sac
provides: locate, traverse, verify（类型化三操作）；op 校验；harness 权威台账
depends_on: [retrieval, eval]
---

# SAC — Search-as-Code 类型化操作协议

agent 级评测臂 `ANSWER_EVAL_SAC` 的执行契约。模型在 `vgi_code` 块里写的不是任意检索调用，而是**六个类型化操作的组合**；harness 负责结构（校验、候选集、台账），模型负责判断（查询词、证据选择、下一步走向）。

菜单来自全臂 ~1500 次真实调用的轨迹归纳：`search → open → find` 是全部观测动作的内核（KNN/traverse/related 在每一臂每一配置下零调用——实体跳的真实实现是 `search(实体名)`）；`judge`/`submit` 式的断言抽象从未被自发使用——读到的内容直接进参数化推理。本协议因此把菜单收敛到自然动词，把约束标签（`for_`）作为贯穿 search→候选表→cite 的分组键保留，使「枚举场次靠脑内回忆」「搜索 20 次零读正文」这类结构错误在机制层不可能发生，同时把「读了什么」「标了什么证据」「答案引了什么」变成可审计的槽位数据。

## Interface

模型代码块内可调用的检索面是七个类型化操作——每个对应一个可泛化的检索动作，动作名即自然动词；原语是底层工具的组合编排。观察（search/open/find/grep）与断言（cite/answer）分离：判断只能在观察之后。

    search(query: str, for_: str | None = None, limit: int = 30)
           -> {hits, total_candidates, suppressed}
    # 语义：搜——把一条可检索约束投影成查询，落候选片段。组合 = retrieval.search。
    # for_ 是可选的约束标签：候选表按它分组，同一 doc 可出现在多个组。
    # 已展示候选抑制：返回前过滤掉 known_docs 中已有 doc_id——每次 search 只见
    # 新候选，反复检索的噪声不重复占位；suppressed 记本次深池中被抑制的已见数，
    # suppressed 大且 hits 少 = 该方向的候选已被挖尽。

    open(doc_id: str, hint: str = "", offset: int = 0, limit: int = 4000)
         -> {text, offset, char_len, nearby}
    # 语义：开——读候选正文，只观察。组合 = rg(doc, hint) 命中定位
    # → 按 char_offset 起读窗口（hint 为空或零命中则从 offset 读）；
    # char_len 暴露窗口覆盖率。doc_id 须 ∈ known_docs。

    find(docs: str | list[str], pattern: str) -> {matched, hits}
    # 语义：找——文档内命中定位（rg 直面）。docs 接受单个 doc_id、doc_id
    # 列表或字面量 "candidates"（全部已知候选）——一次调用筛整个候选表，
    # hits = {doc_id: 命中数} 即「哪篇值得 open」的机械排序依据；
    # 长文档里先探段再决定 open 的窗口。doc_id 须 ∈ known_docs。

    grep(pattern: str, for_: str | None = None, limit: int = 50)
         -> {matched, doc_ids}
    # 语义：探——语料级精确枚举：返回正文含 pattern 全部词条（AND）的文档
    # 数与前 limit 个 doc_id。组合 = lexical Must 查询。matched=0 即语料
    # 不含——缺席信号，记忆猜测的机械判死；pattern 粒度是精确词条不是
    # 主题词，写全限定名（含年份/编号）才有判别力。doc_ids 入候选集
    # （带 for_ 标签）。

    cite(doc_id: str, for_: str) -> {recorded}
    # 语义：引——标记该文档为约束 for_ 的证据。doc_id 须 ∈ read_docs——
    # 引用只能在开过之后。verdict 三态被砍掉：cite 就是 supports 断言；
    # refutes 不进证据集，模型用 notes 自由记。写进台账的证据集，
    # 候选表上该 doc 记为已引。

    notes(constraints=None, hypothesis=None)
    # 语义：记——约束清单与假设的自由字段。约束条目可携带可选 terms 字段：
    # {id, condition, terms:[≤6 个可枚举关键词]}——harness 收到台账时对每条
    # 带 terms 的约束自动执行 AND-grep 枚举，命中 doc_ids 直接登记进该
    # for_ 组的候选表（免费，harness 簿记）。枚举是登记的副作用——模型
    # 只须列关键词，不需要发明约束形查询。terms 缺省时从 condition 提取
    # 英文词（≤5）兜底，全中文条件跳过。

    answer(text: str, cite: list[str]) -> {submitted}
    # 语义：答——答案交付的唯一通道。门控：cite 非空且 ⊆ read_docs——
    # 引用的必须是开过的文档。cite() 提前标证据仍可选（写台账、候选表
    # 记已引），但不是交付前置——一步交付是常态路径。记忆交卷不被接受。

**KNN/related 不作为导航原语**：可靠性未验证的全局理解辅助——以 `nearby` 字段被动注入 open 的返回（该 doc 的质心近邻 top-3 doc_id 提示），模型可用可弃，不占预算、不进闭包记账。

`search` / `read` / `rg` / `related` 原始函数**不再暴露**（`open`/`find` 是 SAC 观察原语，非底层直面）。`asyncio` / `json` / `re` 仍预导入，`asyncio.gather` 可用——同原语多实例并发（如 gather 多个 open）是合法且鼓励的。

## Semantics

### 校验（执行前，AST 级）

`vgi_code` 收到代码后先走 AST 校验，不通过则不执行、直接返回 `op_error` 反馈（不计检索预算，与语法错误同通道）：

1. **调用白名单**：可调用名 ∈ {`search`, `open`, `find`, `grep`, `cite`, `notes`, `answer`} ∪ `asyncio.*` ∪ **安全内建清单**：
   `print len str int float bool list dict set tuple range enumerate zip sorted min max sum abs round any all isinstance repr format join`。
   显式拒绝 `eval exec compile __import__ getattr setattr delattr globals locals vars dir`（`getattr` 动态分发可静态绕过白名单）；危险模块照旧由审计屏障在事件层兜底。内建 `open` 与 `open` 原语同名冲突是安全的：原语在代码块命名空间遮蔽内建，任何 `open(...)` 只走到原语（doc_id 闭包拒绝未知值）。出现 `locate`/`read`/`rg`/`related`/`judge`/`submit` 等未暴露函数 → `op_error: invalid op 'read'; allowed: search, open, find, grep, cite, notes, answer`。
2. **doc_id 闭包**：`open`/`find` 的 doc_id 参数（字面量或静态可解）必须 ∈ `known_docs`——harness 从历次 `search`/`grep` 返回事件自动维护的候选集。`find` 的 docs 参数接受 doc_id、doc_id 列表（逐元素检查）或字面量 `"candidates"`（豁免，运行时展开为当前 known_docs）。引用未见过的 id → `op_error: unknown doc_id '99999'`。动态 doc_id（变量）在运行时逐调用检查，同样拒绝。
3. **读闭包**：`cite` 的 doc_id 必须 ∈ `read_docs`——历次 `open` 返回事件维护的已读集合。未读先引 → `op_error: doc '99999' not read yet`；引用只能在开过之后。
4. **answer 闭包**：`answer(text, cite=[...])` 的 cite 列表（字面量或静态可解）必须 ⊆ `read_docs`——历次 `open` 事件维护的已读集合。引用未开过的 id → `op_error: doc '99999' not opened yet`。

校验失败是**给模型的反馈信号**，不是惩罚：返回 `{"error": "op_error ...", "allowed_ops": [...]}`，模型下一轮可修正。

### 台账（harness 权威）

- harness 维护 `constraints`：模型经 `notes(constraints=[...])` 登记条目（沿用现有宽容归一化）。
- 每次 `cite(doc_id, for_)` 把 doc_id 追加到该约束的 `evidence` 列表；**同一约束可有多篇证据**。
- **auto-upsert**：cite 引用的 `for_` 未登记过 → 自动建条目——不要求先 notes 登记再 cite。
- 约束 status 简化：`evidence` 非空 → `cited`，否则 `open`——没有 verdict 三态，cite 即 supports 断言。
- 每轮回显不变：台账非空时渲染 system 消息钉在尾部。deadline 兜底照旧用 `hypothesis`。

模型自由文本记账（`notes(hypothesis=...)`）保留，用于假设和候选备注——结构性字段（证据集）只由 cite 写。

### 候选表与答案交付

- **候选表**（harness 维护）：`search`/`grep` 返回的 doc_id 自动登记为候选行，`for_` 参数作为组标签——台账按约束组织、候选表按 `for_` 分组组织，同一 doc 可出现在多个组。
- 台账回显追加候选段：按 `for_` 分组渲染——`coach: 已引 11557 | 已读 34500 | 未读 22248 25772`。「某约束候选枯竭」「某约束有候选未读」「读了未引」每轮可见——**未打 for_ 的候选归入 `_` 组**。
- **answer 门控**：`answer(text, cite=[...])` 要求 cite 非空且 ⊆ `read_docs`（历次 open 的已读集合）。不满足 → `op_error` 反馈并列出已开文档；满足 → 运行结束，answer 锁定为交付答案。
- **未锚定文本答复**：循环内出现无工具调用的自然语言答复且未先 answer → 不计为交卷，注入「答案须经 answer(text, cite=[doc_ids]) 交付且须引用已标证据」反馈，循环继续。
- **最后一轮**：预算/轮次/时间耗尽触发 closeout 提示，模型得到**最后一个正常动作轮**——可读、可引、可交卷（工具不剥离，模型被显式告知这是最后一轮，好让它来得及锚定交付）；该轮结束后运行终止。
- **答案交付** = answer() 交付的 text；无 → 台账 `hypothesis`（未锚定）；再无 → 弃权（空答案）。`anchored` 字段记录答案是否经 answer 交付——无免锚定文本通道。
- `open`/`find` 的 doc_id 受候选闭包约束；`cite` 受读闭包约束；`answer` 的 cite 受读闭包约束。

### 查询形态引导（harness 侧枚举）

答案不可命名但约束可枚举时（"哪场/哪位/哪个"型问题），正确路径是**约束形枚举**：对约束特征词 AND-grep，返回该文档类的全部 doc_id，再 `find` 批筛、`open` 定点。实体形猜测（`search("猜的答案名")`）只在实体已知时有效——记忆驱动的猜测枚举是空转。

枚举**不要求模型发明查询形态**——`notes()` 约束条目的 `terms` 字段是枚举的输入：模型写约束时顺手列可枚举关键词（与其 search 查询的关键词串同形），harness 自动对每条带 terms 的约束执行 grep，命中 doc_ids 以该约束 id 为 for_ 标签入候选表、在台账回显以「枚举 N → doc_ids」呈现。模型需要的只是「写约束时附关键词」这个已有习惯；语料枚举由环境完成。terms 缺省时从 condition 提取英文词（≤5）兜底。

次级提示（可观测信号）：连续 ≥3 次 `search`/`grep` 调用之间没有任何 `open` 事件 → 下一轮上下文消息追加枚举提示（每段空转 streak 触发一次，open 后重新计数）。信号零语义判断，行为证据即触发条件。

### 被动候选屏幕

模型的 search 查询天然是约束词与猜测名的混合——猜的部分失败无害，约束部分应该自动干活。**每次 `search` 返回后，harness 自动把查询的全部内容词条（≥3 字符，去重，≤12）做成 OR-regex，对本次返回的候选 doc_id 跑一次 rg 扫描**，per-doc 命中数累计进 `cand_scores`（取历次最大值）。候选表未读档按命中数排序渲染：`未读 79680×9 43901×6`——「读哪篇」变成选最大数的机械题，场次报告在约束词上天然高分，教练 bio 不会。免费（harness 簿记），不要求模型任何新习惯。

### 预算与并发

- 每个检索原语计 1 次调用——组合内部多底层调用不另计（open = rg+read 算 1 次）。`find` 计 1 次。`cite`/`notes`/`answer`/`nearby` 注入免费。
- `op_error` 不耗检索预算但**消耗轮次**（MAX_ROUNDS 自然约束刷屏）。
- 枚举密集型题（需 N×read）可能顶到预算——这是设计意图：预算压力逼模型优先用锚点而非全枚举。
- 块内上限 `CODE_MAX_CALLS=12`、全局 `MAX_TOOL_CALLS`、超时、审计屏障、`main` 自动调用、stderr_tail 回传——全部沿用既有 SAC 运行时语义不变。
- `asyncio.gather(search(a), search(b), search(c))` 合法：同原语并发扇出。

### 阶段机：**不设**

操作顺序无强制。顺序自由度靠闭包引导而非硬闸：

- `known_docs` 闭包让 open/find 跟随 search，`read_docs` 闭包让 cite 跟随 open，`cited_docs` 闭包让 answer 跟随 cite——引用只能在开过之后、交付只能引用标过的证据；
- 台账回显持续暴露「未决约束」与按 `for_` 分组的候选缺口，构成行为梯度。

### 组合模式：枚举物化

"全集约束"（all/top-N/each）逐元素核对的成本是 N×open。当语料存在枚举型文档（历届名单、集合列表）时，模式为 `search(枚举文档, for_=c) → open 读入 → 块内集合运算 → cite`：1 次读替代 N 次逐元素核对，成员判定在代码内完成、零检索成本。谓词排序同理：多条约束作用同一候选集时，先核区分度高且便宜者，贵谓词只应用到幸存者。

### 非目标

- 不是安全沙箱：校验 + 审计钩子是评测完整性屏障，逃逸尝试会留在 trace 的 code 字段。
- cite 的真实性是模型判断，harness 只保证「引的是开过的文档」。把教练文档引给场次约束是合法但语义造假——会进台账与 trace，那是测量对象，不是 bug。
- 不要求模型预先写好完整计划；允许 search 结果驱动后续。
- 本协议只管 SAC 臂；JSON 工具臂保持不变（对照组）。
- `Candidate.snippet` 沿用 search 返回的 ~600 字符截断；`search` limit 上限 30。
- anchor 测试在 `docs/vgi/anchors/`，被测实现在 `vgi-rs/scripts/challenge20-answer-eval.py`——anchor 以 subprocess/`importlib` 方式加载该脚本调用 `tool_code`。

## Worked example — 一题的执行轨迹

题：`在哪场 F1 大奖赛前 11 名完赛者都赢过大奖赛（截至 2023.12）？其中一位车手的表现教练在私人健身房工作、持运动科学硕士。`

    r0 模型块:
      notes(constraints=[{id:"coach", condition:"教练=私人健身房+硕",
                          terms:["performance coach","private gym"]},
                         {id:"race", condition:"场次:前11全胜者+碰撞+罚时",
                          terms:["Grand Prix","lap 1","collision"]}])
      cs = await search("performance coach private gym motorsport Master's Sport Exercise", for_="coach")
      print(cs)
    → 合法（白名单内），执行；search 计 1 次；known_docs += {11557, 96544, 65404, ...}；候选 coach 组登记
    → harness 自动枚举：coach.terms → grep → 6 篇入 coach 组；race.terms → grep("Grand Prix lap 1 collision") → matched 434，doc_ids [79680, 43901, ...] 入 race 组；台账回显「race: 枚举 434 → 79680 43901 …」

    r1:
      t = await open("11557", hint="private gym")
      print(t["text"][:2000])
      await cite("11557", "coach")
    → doc_id 11557 ∈ known_docs → rg 定位 → open 执行；计 1 次；read_docs += 11557
    → 11557 ∈ read_docs → cite 合法；台账 coach.evidence=[11557]，候选表 coach 组标已引

    r2:  # 场次候选已由枚举备好 → 批筛定点
      s = await find("candidates", "lap 1|collision|penalty")
      # s["hits"] = {79680: 12, 43901: 3, ...} → 按命中数定点 open
    → 合法；计 1 次

    r3:
      t = await open("79680", hint="lap 1")
      await answer("2020 Portuguese Grand Prix", cite=["79680"])
    → cite ⊆ read_docs 门控通过，作答锁定

对照违规：

    r_x: await locate("x")                     → op_error: invalid op 'locate'
    r_y: await open("12345")                   → op_error: unknown doc_id '12345'
    r_z: await cite("99999", "c")              → op_error: doc '99999' not read yet
    r_w: await answer("x", cite=["99999"])     → op_error: doc '99999' not opened yet

## Anchor

**Input:** 代码块 `await locate("x")`。
**Expected:** `op_error`，未执行，不计预算。
**Enforced by:** `docs/vgi/anchors/test_anchors.py::test_sac_op_whitelist`

**Input:** `open("不在known_docs的id")`。
**Expected:** `op_error`，未执行。
**Enforced by:** `test_anchors.py::test_sac_docid_closure`

**Input:** `cite("未读过的id", "c")`。
**Expected:** `op_error`（读闭包），未执行。
**Enforced by:** `test_anchors.py::test_sac_cite_read_closure`

**Input:** `search(...)` 命中含 11557 → `open("11557")` → `cite("11557", "c")`。
**Expected:** 台账 `c` 状态 `cited`、evidence 含 `11557`；块内计数 = 2。
**Enforced by:** `test_anchors.py::test_sac_cite_writes_ledger`

**Input:** `answer("x", cite=["未开过的id"])`。
**Expected:** `op_error`（answer 读闭包），未执行。
**Enforced by:** `test_anchors.py::test_sac_answer_read_closure`
