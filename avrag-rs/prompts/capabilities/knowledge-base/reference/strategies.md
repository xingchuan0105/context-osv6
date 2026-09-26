# 检索策略层（knowledge-base/strategies）

首轮随 knowledge-base 披露的**薄层**：覆盖清单、拆分并行原则、**唯一** spoke 目录（含加载触发）、默认路径、终止观察、短 gotcha。  
Few-shot 与长 gotcha 默认在场景 spoke 中，按需 `skill_request` 加载。最小检索可执行形态（FS-C1）在 knowledge-base skill 常驻。

## 多主张覆盖（轻量清单）

用户问题含 **多个可独立核验的主张**（多个数字、多个阶段、两篇文档对照、知识库+联网各一侧等）时，常见覆盖形态：

```
Claim checklist (copy and tick against returns):
- [ ] claim A — 回传中出现支撑字段/数字/行
- [ ] claim B — 同上
- [ ] …（按问题拆）
- [ ] 联合结论 — 仅在 A/B… 均有回传支撑时写出；缺侧标「当前回传未覆盖」
```

- 只覆盖部分主张时，未覆盖侧保持 **未知**，不拿已覆盖侧的叙述填补。
- 双源（知识库 + 联网）时，两侧证据分源引用；一侧未取回传则该侧未知。
- 装配 pack 前，清单上仍为未勾的项写入 `gaps`（「回传未覆盖」），而非「语料一定没有」。

## 拆分与换面（原则）

召回入口是 `client.route`（六轴软匹配）——命中依赖 query 措辞与分面判定的贴合度。沙箱无 `client.dense`/`client.graph`/`client.lexical`；可控的是 query 粒度、措辞与并行次数。

| 问题形态 | 常见形态 | 读出的机制 |
|----------|----------|------------|
| 单主张、单实体 | `route("实体名 属性槽")` → `read` | 一方向 |
| 关系型（A 与 B） | 同块两次 `route`，query 各贴一端 | 两侧候选各自成池 |
| 多主张 | 每主张一次 `route`，同块并行 | 清单可分项打勾 |
| 跨文档 | 每侧实体各一次 + `facet` 收窄 | 避免一侧淹没另一侧 |
| 定名 / 属性核验 | `grep(pattern, doc_ids=[候选区])` | 分面定区、词面定名 |
| 已知分面轴标签 | `facet(axis,label)` → `read` | posting list，p 降序 |

- route 排序对措辞敏感：同一约束换措辞重发即投票；头部扁平把 `limit` 加深再翻。
- 同 query 同义改写饱和时，换术语口径（全称/缩略/中英）或换 `grep` 字面 pattern 通常比再改写有效。
- `route`/`facet` 回的是**段坐标**（`doc_id`/`offset`/`len`/`head`），不是正文——正文用 `read` 按坐标取；只有 `read`/`grep` 的逐字回传可作证据，`head` 是候选展示不是证据。
- 行级计数、编号、日期、金额、表内字面 → `grep` 优先；`total_hits` 是行级权威计数。

## 场景 spoke 目录（按需加载 · 本包唯一全表）

| spoke | 内容 | 加载触发（题干或本轮计划中出现） | skill_request 例 |
|-------|------|----------------------------------|------------------|
| `knowledge-base/strategies-grounding` | 结构人数≠访谈、跨文档、未覆盖边界 | 调研人数、跨文档联系、半截覆盖、业界对照槽 | `["knowledge-base/strategies-grounding"]` |
| `knowledge-base/strategies-codegen` | 依赖链 gather、大段 print 占窗 | 沙箱报错、并行空回、print 占窗 | `["knowledge-base/strategies-codegen"]` |
| `knowledge-base/api-detail` | 空/截断/失败对照、回传块格式 | 沙箱错误后、返回形状疑问 | `["knowledge-base/api-detail"]` |
| `knowledge-base/strategies` | 重载本薄层 | 需重新置顶薄层清单时 | `["knowledge-base/strategies"]` |

一次可并请求多个 spoke；环境不默认塞入全部 few-shot。

## 默认路径（一屏）

- **行级/计数/表内字面** → `grep`；`total_hits` / `matched_by` 是权威口径。
- **金额/编号/专名** → `lexical` 贴近原文术语；不中再换措辞或 `grep` 字面。
- **主题型「哪几段在讲 X」** → `route`；已确认 `qfacets` 中某轴标签后也可直接 `facet` 拉 posting list。
- **取证据段落** → `read(doc_id, offset, len)`；route/facet 坐标直接传入，引用以逐字回传为准。
- **元数据 Date/Status** → 中英双词并行探测。
- **同一主张上** `lexical` 命中的精确数字与 `grep` 行级计数并存时，行级/精确字面侧通常是更硬的回传支撑。
- **证据** → 取证四法（route/facet/grep/read）回传带 `eid`；`note(eid, quote)` 登记支撑时 quote 取该条目**逐字片段**（≥20 字符）；交付前 `answer` 闸校验每条 claim 挂 note；收入 pack 的条目同时指向本轮 observation / alias；本通道不写用户终答。
- **多轮工作集** → 检索后输出 `KEEP: #n,#m`（支撑当前主张的命中）；宿主优先注入工作集并折叠更早轮正文（协议见 skill「KEEP」）。
- **多口径 / 干扰** → 各口径 alias 都收入 evidence / KEEP；不依赖 chunk 可见面敲除。

## 离开检索前的观察条件（终止 checklist）

下列在回传上**同时可读出**时，停止继续写代码、交宿主装配 pack 是环境中的常见收束点——不是第二套 host 硬闸：

1. Brief 拆出的**每个独立主张**均已有覆盖状态：回传已支撑 / `gaps` 已写明「当前回传未覆盖」。
2. **且** 下列之一成立：
   - 最近 1–2 次**已换方法或换措辞**的检索，未再出现新的高价值 alias；或
   - 未覆盖侧已在 gaps 中显式落边界（不把未知写成「语料不存在」）。

**仅试过单一检索通道且 0 命中/弱命中，不构成上述收束点**——先换通道（`route` 分面 / `grep` 行级 / `facet` 轴标签）或把种子词拆短再判；换过通道仍无覆盖才写入 gaps。
3. 采用的文档命中带 alias，写入 evidence；本通道不写用户终答，也不写文末 `SELECTED`。

仍有未试过的实体面 / 英文面 / 行级面时，「新 alias≈0」只描述**已试查询形态**的饱和，不自动等于全库穷尽。

## 通用 gotcha（最短提醒）

| 现象 | 回传实际含义 | 常见误读 |
|------|--------------|----------|
| `lexical` 高分只有概念叙述 | 主题相关；目标数字可能仍未知 | 从叙述「推」出未出现数字 |
| `lexical` 0 命中 | 词面未命中 ≠ 语料缺席 | 读成「语料不存在」而收工——应换 `route`/`grep`/`facet` 或拆短种子词 |
| 连续轮次新 alias≈0 | 该查询形态饱和 | 同义重扫却期待新覆盖 |
| 零轮 `client.*` 即停止 | 文档侧均未覆盖 | 常识当库内已检索 |
| `stderr` 非空 | 检索面未更新 | 读成「语料不存在」 |

拒答与跨文档边界 → **strategies-grounding**。沙箱报错形态见本轮 `[sandbox_error]`。最小 lexical 写码形态见 knowledge-base skill（FS-C1）；依赖链 / print 噪声 → `{"skill_request": ["knowledge-base/strategies-codegen"]}`。
