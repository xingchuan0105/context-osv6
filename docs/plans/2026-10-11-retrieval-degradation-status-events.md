# 检索降级语义、整文路径与解析状态事件——设计计划

状态：草案（待裁决实施顺序） — 2026-10-11

关联：ADR-0012（jev-wiki 检索运行时）、ADR-0009（retrieval bridge）、
docs/plans/2026-09-24-online-retrieval-runtime-upgrade.md、
外部参照 https://holon.run/zh-CN/blog/event-driven-kernel （事件驱动内核）。

## 1. 触发证据

2026-10-11 手工验收会话 `7b56119b-10af-4a96-bc2e-5254d8df5664`，文档
`f313c902`（METR 论文 PDF，130 chunk）：

1. 用户上传 → 面板「解析中」持续 30.2s。实测拆解：上传校验 0.35s、
   解析本体 ~3s、`facet_compile` 阶段 130 次 JEV LLM 判定 26.5s。
   后端无错误；用户观感为「解析不成功」。
2. 用户问「这篇文章讲的是什么」→ 3 个 rag worker 全部
   `iteration_budget_exhausted`（rounds=3/3）；
   `route` 调用每次返回 0 chunk（泛化 query 匹配不到 facet 标签）；
   worker 退化为 `doc_read` 小窗翻页，**实际读到了 ~24 chunk 真实正文**；
   预算耗尽时证据未入 EvidencePack（`n_hits=0` ×3，insufficient ×3）；
   合成层据空包如实回答「知识库没有吐出任何正文片段」——
   与事实（已读 24 chunk）矛盾，假阴性 + 死胡同。

## 2. 问题分解

| 编号 | 问题 | 性质 |
|---|---|---|
| P1 | 解析 30s 期间 UI 只有静态「解析中」，无阶段/进度信息 | UX 反馈粒度 |
| P2 | worker 预算耗尽时丢弃已收集证据，产出空 pack | 正确性（假阴性） |
| P3 | insufficient 降级态不可续接，用户无法从断点让 agent 继续 | 产品语义 |
| P4 | 「整文理解」类 query 走 route→小窗翻页，无全量读取路径 | 检索策略缺失 |
| P5 | 思考过程条：流式期间收起无效（强制回弹）；活动项直透内部 stage id 与诊断串，推理原文全量上屏 | UX 交互 bug + 信息粒度 |

## 3. 设计决策（草案，逐项裁决）

### D1 解析进度显式化（P1，近期）— 已落地（W2）

`documents` 增加 `pipeline_stage`（五阶段：parse_validate/ir_project/
materialize/index/facet_compile）与 `pipeline_done`/`pipeline_total`
（内层计数，如 facet 编译 78/130）三列；迁移 `0098`。

写入路径：worker `run_document_pipeline` 在五个阶段边界上报
`update_document_pipeline_stage`——租约保护写（`ingestion_tasks`
lock_token + `d.status='processing'` 双条件），失锁/终态后自动 no-op；
facet_compile 内层每 8 块或末块上报一次进度。终态迁移（completed/
failed/非 processing 任何状态）在同一 UPDATE 的 CASE 里清列——
`pipeline_*` 只在 processing 期间非空，终态行天然不携带。

读取路径：所有 `map_document` 供点（3 处 RETURNING + list_documents
SELECT）补三列；`common::Document`/`contracts::Document` wire 结构
同步 `Option<…>` 字段，`skip_serializing_if` 使非 processing 文档
JSON 不出现该键。

面板：processing 行渲染本地化阶段名（`docStage.*` i18n 键映射，未知
阶段回退「处理中」）+ `done/total` 后缀；5s 轮询不变。

### D2 文档状态事件推送（P1，正确解法）

PG `LISTEN/NOTIFY`：worker 在 stage 迁移时 `pg_notify('doc_status', …)`；
API 增加 `GET /api/v1/documents/{id}/status/stream`（SSE，复用现有
transport 栈）订阅 NOTIFY 并转发；前端面板订阅替代轮询。
工作状态的推进是事件，不是被问出来的——与参照文章「中断替代忙等」一致。
D1 先行（D2 消费同一组字段），D2 落地后轮询仅作降级。

> 实施修正（W5）：通知落点从「逐写点 pg_notify」改为 **DB trigger**
> （migration 0099）——`documents` 表 AFTER UPDATE 触发器在
> `status`/`pipeline_stage`/`pipeline_done`/`pipeline_total` 任一变化时
> `pg_notify('doc_status', {document_id, owner_user_id, status, pipeline_*})`。
> 一处迁移兜住全部现有与未来写路径（含 complete_upload、worker stage
> 写、reindex、删除流），避免写点遗漏。行级触发器 payload < 8K 上限。
>
> API 端点：`document_status_stream_handler` 先按既有
> `authorize_document_access` 鉴权，再 `PgListener::connect_with(pool)`
> `LISTEN doc_status`——**先 LISTEN 后读快照**，PG 会缓冲订阅窗口内的通知，
> 消除「快照与订阅间漏迁」竞态；首帧 `event: snapshot`（当前态），随后
> 按 `document_id` 服务端过滤转发 `event: status`，终态事件后发端主动
> 收流。KeepAlive 15s + `add_sse_headers` 与 chat 流一致。
>
> 前端：`web_sdk::open_document_status_stream`（fetch+ReadableStream，
> 复用 wasm_fetch 的 abort/错误映射，`SseDataParser` 通用 data 帧解析）；
> 面板为每篇非终态资料维持一条订阅，事件直接写回 `store.documents`
> 对应文档（status+pipeline_* 原地更新，不再全量 refetch）。订阅失败/
> 断流且文档仍非终态 → `sse_ok=false` → 原 5s 轮询作为降级路径接管；
> workspace 切换取消全部订阅并重置 sse_ok。

### D3 预算耗尽证据打捞（P2，最小改动最先做）

worker 在 `iteration_budget_exhausted` 收尾时：把 scratchpad 中已收集的
evidence（doc_read 返回的 chunk 均带 source 坐标）打包进 EvidencePack，
`coverage=partial`，`gaps` 注明「轮次耗尽，已读 N/M」。`apply_pack_gate`
无需放行例外——partial 本来就不是 sufficient。
效果：本例从「空包→答不出」变为「已读 24/130 块，摘要如下」。

> 实施修正（W1）：pack 本就一直由宿主从 `tool_results` 组装，不依赖
> worker 收尾轮。真实断点是 `ALIASED_TOOLS` 漏 `doc_read`，读窗证据
> 从未进入 pack；耗尽只是让它必现。另按 D3 原意补了 gaps 耗尽标记。

### D4 降级态可续接（P3）

`turn_metadata` 增加 `resume_state`：断点游标（已读 offset 列表、
覆盖区段、剩余范围、累计 token/rounds）。用户发「继续」时（新 turn），
preflight 检测上一 turn 的 resume_state → 注入 worker brief 作为
「已完成工作清单+续跑范围」，budget 记为新轮次但范围收缩为剩余部分。
合成层在 partial 回答尾部给出结构化继续点（不写进正文散文，走
progress/activity 通道，前端渲染为「继续检索」按钮或「继续」快捷输入）。
与文章的工作状态正交化同构：检索进度是持久 WorkItem，不是内存栈。

### D5 检索意图完备性框架（P4，host 侧门控）

preflight/Lead 层增加确定性意图分类（不信任模型自报，同 pack_gate 哲学）：

| 意图 | 识别特征 | 路径 |
|---|---|---|
| doc_digest 整文理解 | 单文档挂载/选择 + 泛化指代（讲什么/总结/梳理） | `doc_metadata`→`doc_read` 全窗（len≤64K 顺序读完），跳过 route |
| point_fact 定点事实 | 实体/术语明确的问句 | `route`/`lexical` → 小窗精读 |
| exhaustive 全文遍历 | 全称量词（所有/每一处） | `doc_grep` 穷举 → 聚合去重 |
| survey 跨库综述 | 无挂载或多文档 | `route` 主题扇出 |

- 分类器放 host（规则 + 可选小模型判定），不放进 worker prompt 自决。
- doc_digest 快路径可绕过 ReAct 直接编排（固定工具序列→synthesis），
  整文类问题不再消耗迭代预算。
- 兜底：分类置信度低时落回现有多 worker 路径（保持现状，不劣化）。

### D6 思考过程条的交互与粒度（P5）

**交互 bug**：`web-ui/.../chat_page.rs` 的复位 Effect 依赖整个 `model`
信号，流式期间每个事件都重跑并把 `progress_manual` 清零——用户在流式中
点收起，下一事件到达即被强制展开。修法：只在「进入 Streaming」的沿上
复位（跟踪 `is_streaming` 的布尔跳变或 `turn_generation`），不跟每次
模型变更。终态/历史侧用原生 `<details>`，已可自由开合，不动。

**粒度收敛**（对齐 coding agent 惯例——用户面只报「在做什么」，不报
内部调度细节）：

- `phase` 当前直透内部 stage id（`accept:understand`、`act:delegate_rag`、
  `budget_exhausted`、`synthesis_held_for_judge` 等）。前端建立
  stage→本地化文案映射表（i18n 键），未登记的阶段归并为通用标签；
  内部标识不再上屏。
- `detail` 默认不渲染；仅白名单 phase（如检索命中数、读取进度）允许
  以「已读 24/130 块」式的计数行出现。诊断细节留在 `Trace`/`Audit`
  通道（现有，`emit_debug_trace` 已隔离），不进 Activity。
- 连续同相活动在前端合并为一行加计数（「检索 ×3」），替代目前的
  仅相邻完全去重（`activities_for_display`）。
- `reasoning_summary` 保留在折叠区内，默认合拢；终态摘要不写正文、
  不写答案，仅服务「想看看它怎么想的」的主动展开。

后端事件协议（`AgentEvent::Activity` / `ChatEvent::Activity`）不改形状——
阶段 taxonomy 已是稳定枚举，收敛只发生在视图层与 i18n。

## 4. 实施阶段（每阶段独立可验收）

- **W0（小，已落地 2026-10-11）**：D6 交互 bug（Effect 沿复位）+ stage→文案映射 + detail
  白名单 + 同相合并；纯 web-ui/web-sdk 改动，配 progress 单测。
  实施发现：后端 `progress.*` i18n 键与 `progress.detail.*` 组合模板早已就绪，
  tee 亦已过滤诊断文本——本阶段只补了视图层消费与交互 bug 修复。
- **W1（小，已落地 2026-10-11）**：D3 打捞 + 合成层 partial 汇报 + agent-loop 单测。
  实施发现根因比原计划更窄：pack 本就由宿主从 `tool_results` 组装，
  但 `ALIASED_TOOLS` 白名单漏了 `doc_read`——读窗结果（顶层 `text` +
  无正文的 `chunks` 坐标行）整体被证据提取跳过，与是否耗尽无关。
  修复：`doc_read` 入白名单（覆盖块真实 chunk_id 并入 `#n` 别名流，
  `alias_chunk_ids_in_order` 与 evidence 提取共享同一枚举保持一致）；
  `evidence_from_tool_results` 为读窗产单条窗口证据（content=窗口
  正文、alias=首个覆盖块别名、provenance=首个覆盖块 chunk_id）；
  `worker_pack_gaps` 在 BudgetExhaustion 时追加
  `budget_exhausted:traversal_incomplete`（worklog「缺口」行与 pack
  JSON 同步呈给 Lead，配合既有 coverage_gotcha_synth 如实汇报）。
  验收：`agent-loop --lib` 453/453，新增 4 用例（窗口证据、别名消耗、
  解析流一致、gaps 标记）。
- **W2（中）**：D1 进度字段 + 面板阶段文案。**已落地**。
- **W3（中）**：D5 意图分类门控 + doc_digest 全读路径 + e2e 用例
  （「这篇文章讲什么」对单挂载文档应走全读、不触 route）。**已落地**。
  实现：首版短语表分类器（f8df7a18）被驳回后改为 **JEV `noul` 批量裁决**
  ——`prompts/jev/intent-verdict.md` 七题资产（scope_single/multi、
  grain_whole/partial/exhaustive、channel_web、scope_conversation）由
  facet 同款判定器一次打分；host 持事实（`doc_scope` 挂载数、
  caps.search 通道权限）做裁决映射：`grain_whole≥θ` → 单篇 `DocDigest`
  /2–4 篇 `PerDocDigest`（各 pack 独立 sub_task_id 合流）/超上限回落
  survey；`web_needed && web 通道激活` 时整文需求留全编排路（digest 会
  跳过 web 腿），未激活则 digest 包落 `needs_web_channel:inactive` 缺口；
  `web_needed` 还驱动 plan 通道合并提示观察（`intent-verdict-web.tmpl.md`）。
  判定器缺席/出错/沉默 → General，永不劣于原路径。裁决规则：whole 过线
  即直读，partial 不否决（双高多读不漏，用户裁决）。
  `run_doc_digest_read` 顺序 `doc_read` 窗口（64K×8 上限）不变；
  `doc_read` 属 SaC 专属面，host 直读走 `deps.dispatch_rag_fallback`。
  验收：`agent-loop --lib` 464/464（判定器逐格驱动 8 用例 + 检索腿 e2e
  双窗顺序读断言零 route/facet/bm25 触面 + 定点问句回归
  `doc_digest_path=false`）。
- **W4（中）**：D4 resume_state + 续接入 + 「继续检索」UX。**已落地**。
  实现：`intent-verdict.md` 第八题 `action_resume`；`run_doc_digest_read`
  加 `start_offset`，截断/耗尽时 `WorkerOutcome.resume_cursor`
  （doc_id+title+next_offset）经 `Evaluation` 事件 `signals.resume_state`
  透传——sink 记录 Evaluation 进 `progress_events`，snapshot 提取进
  `turn_metadata` 顶层持久化。消费缝：`resolve_agent_messages` 返回上一
  assistant turn 的 `resume_state`，`build_agent_request` 注入
  `request.metadata`；续接轮空挂载时以游标恢复 scope（跨挂载校验），
  digest 从 `next_offset` 续读，否则 `resume.tmpl.md` 观察注入 Lead
  通道汇报剩余范围。契约：`ChatResponse.resume_state`
  （Option+serde default）由 `service_postprocess` 从
  `assistant_turn_metadata` 透传。前端：`ChatTurnState.resume_state`
  → `ConversationMessage`（live Done 载荷 + 历史 turn_metadata 双源），
  最后一条助手消息渲染「继续检索」按钮，绕过 composer 直发本地化续接
  query（`chat.resumeQuery`）。
  真链修补（960K 文档两轮验证暴露）：① clarify 门让行——
  `last_assistant_resume_state`（仅 docs 非空游标）绕过「请选择资料」；
  ② `AgentKind::Rag` 的 missing_doc_scope 门——`build_agent_request`
  用游标 docs 恢复 `doc_scope` 事实；③ JEV 判定序——`action_resume`
  先于 `scope_conversation`（「继续」天然带对话域分 0.57，后置否决必截胡）；
  ④ 游标归属——clarify/错误轮无 `progress` 键不遮蔽游标，最近的
  agent 轮才拥有它；⑤ 锚点结转——worker 路径续接未完成时 incoming
  cursor 的 docs 向新游标结转（走完的文档才脱离锚点）。
  验收：`agent-loop --lib` 467/467；web-ui reducer fixture +2 用例；
  `app-chat --lib` 95/95；`contracts chat_json` 12/12；真链两轮
  （960K 文档截断@512K→「继续」空挂载续读 512K→960K 完成，
  resume_state 正确消费为 null）。
- **W5（中-大）**：D2 NOTIFY→SSE 推送，面板去轮询化。
  验收：`transport-http --lib` 93/93（+2：事件载荷形状、终态集）；
  `web-sdk --lib` 8/8（+3：SSE 帧解析、分块/UTF-8 边界、多行 data）；
  web-ui wasm32 check 通过；真链上传观察——snapshot(pending) →
  queued → processing → parse_validate → ir_project → materialize →
  index → facet_compile(0→46/46) → completed，终态后服务端收流，
  全程无轮询。

建议按 W1→W2→W3→W4→W5 顺序；W1/W2 可同批。

## 5. 开放问题

- D5 分类器的判定面：~~纯规则还是小模型~~ → 已决：JEV `noul` 批量
  裁决（复用 facet 判定器），host 管事实校验与路由派发。穷举档
  （grain_exhaustive）已识别但尚无确定性 `doc_grep` 直读路径——
  判定命中后仍落 Lead+worker 弹性路径，待真需求再开。
- D4 的「继续」是显式按钮还是自然语言「继续」也要识别？
  倾向两者都要：按钮发固定 payload；自然语言靠 preflight 匹配上条
  resume_state。
- facet_compile 26.5s/130chunk 本身是否值得降本（批量判定/并发限流）？
  属 worker 侧优化，独立任务，不在本计划内。

## 6. 不做的事

- 不动 ToolCatalog 工具集（doc_read/doc_scan/doc_grep 已够用）。
- 不动 route/JEV 标签体系本身；本计划是路由层之上加意图门控。
- 不为「继续」引入跨会话的 agent 常驻进程；断点状态存 turn_metadata。
