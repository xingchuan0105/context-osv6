# Release B 文案改写简报

> 这份简报决定"改成什么样"。逐条读完再动手；`README.md` 讲的是"怎么交回"。
> 所有硬规则都会被 `scripts/content_rewrite.py apply` 自动校验，不合规的条目会被整条拒绝。

---

## 1. 产品事实（只能在这些事实上写，不得新增能力）

**Context OS** 是 ContextLM 旗下的产品：把私有资料变成**可提问、答案带引用**的知识库。

三个真实动作：

1. **资料问答**：把 PDF / Word / Markdown / 网页导入「项目」，在项目内提问；回答里的结论能回到原文具体位置核对。检索是编译式（入库即完成分面编译），不是"每次现算向量"。
2. **只读分享**：项目可生成公开链接，访客**免登录**浏览与提问；问答费用由项目所有者承担，可设访客每日提问上限；链接可撤销。
3. **Agent 接入**：同一个项目可被外部 Agent 检索，分两条线——
   - **云端 API**：内容托管云端，分享中心签发**云端密钥**，Agent 经 MCP 兼容端点（`/api/v1/mcp`）完成入库、检索、问答；
   - **本地 MCP**：内容留在本机，`context-os-mcp`（stdio→本机网关）暴露本机项目，凭证为**本地密钥**。

计费：免费档、Plus、Pro 三档 + 钱包充值；访客提问记在库所有者账上。

**已下线、禁止提及**：桌面客户端、Windows 下载、BYOK（自带密钥计价）、客户端买断。

**不要在文案里写具体价格或额度数字**——它们来自运行时配置（`/pricing` 会实时展示）。现有文案里的金额若出现，必须原样保留。

---

## 2. 读者

- 主：需要反复查资料的独立研究者、研究生、小型团队（法务/咨询/产品）。
- 次：要把资料接进 Cursor / Claude Code 的开发者。
- 三：有手册/FAQ/文档、想让读者自助提问的团队。

他们不关心"AI 工作台""内容经济"这类词，只关心：**我能不能把这份资料问明白，答案能不能核对，别人能不能直接用。**

---

## 3. 叙事原则

1. **一个页面一个任务，一个主 CTA。** 不要把首页写成功能清单，也不要在场景页里塞全面介绍。
2. **先给结论再给机制。** 每段第一句说读者能做到什么，第二句才解释怎么做到。
3. **用可核验的事实代替形容词。** 不写"最准""最佳""全面替代""颠覆"；不写"业界领先"。
4. **竞品只写可核验差异。** 已存在的竞品页可以保留比较维度，但不得新增未经核实的对方能力判断；不确定就写成"各自适合的场景"。
5. **不承诺结果。** 不写排名、收录、准确率、节省多少时间。
6. **中文与英文各自成立。** 英文不是逐字直译：同样的意思，英文用更短句、主动语态。

---

## 4. 每页意图（改写时守住这个意图，不要串台）

| 页面 | 目标查询 | 页面要回答的问题 | 主 CTA |
|---|---|---|---|
| `/`（首页） | AI 知识库 / personal AI knowledge base | 这是什么、能做什么、凭什么可信 | 进入应用 |
| `/scenarios/pdf-qa` | chat with PDF / PDF AI | 上传 PDF 后怎么问、引用怎么看 | 免费注册 |
| `/scenarios/paper-library` | 多论文问答 / literature review | 一批论文怎么比较、分歧怎么定位 | 免费注册 |
| `/scenarios/public-kb-qa` | AI knowledge base chatbot / 免登录问答 | 访客怎么不用注册就能问 | 免费注册 |
| `/scenarios/agent-kb` | RAG API / MCP knowledge base | Agent 怎么接、两条线怎么选 | Agent 文档 |
| `/compare/notebooklm` | NotebookLM alternative | 与 NotebookLM 的差异与适用面 | 免费注册 |
| `/compare/*`（其余） | 对应竞品替代 | 固定维度对照，不贬低对方 | 免费注册 |
| `/integrations/*` | 客户端接入 | 每个客户端怎么配、凭证从哪来 | Agent 文档 |
| `/help/*` | 支持型查询 | 具体怎么用、怎么排障 | 页内下一步 |

**注意**：`/scenarios/pdf-qa` 是本次新建页，素材库中暂无该文件——它会在改写回填后由我按同一结构创建；如需先写，请单独给出该页正文。

---

## 5. 硬规则（会被自动拒绝）

1. 禁止出现三个词：**工作区**、**会员**、**BYOK**。产品对外的说法是「项目」「套餐档位」「自有密钥不计价」。
2. 占位符（`{label}`、`{error}` 这类）必须原样保留，数量与名字都不能变。
3. 代码块数量不能增减；代码块内的命令、参数、URL 一律不改，只能改它们周围的说明文字。
4. 金额（`¥99/月`、`$12`）出现时必须原样保留。
5. 文章 `title` / `description` 不能为空。
6. 英文文章正文里不要出现 `/en/` 开头的站内链接（渲染器会自动加前缀）。
7. frontmatter 的键名（`title`、`description`、`updated`、`translated_from`）不能改名，也不要加新键。

## 6. 锁定内容（本包内没有，也不要自行补写）

- 法律文档正文（用户协议、隐私政策、开源声明）——只能由法务确认后单独改。
- 发行说明（`release_notes_page.rs`）——历史记录，不改写。
- 代码、路由、URL、产品名 `Context OS` / `ContextLM`、域名。
- 分享示例链接里的 token（`/shared/kb/<uuid>` 原样保留）。
- 工具名（`workspace.rag_query` 等）与端点路径（`/api/v1/mcp`）。

---

## 7. 写作要求（中文）

- 标题 ≤ 20 字；描述 ≤ 80 字；正文段落 ≤ 3 句。
- 小标题用动词短语（"上传一次，问一整批"），不用名词堆叠（"资料管理与检索能力"）。
- 少用破折号；不用"赋能、抓手、闭环、生态位"这类词。
- 引用与示例要给可核对的落点（文件名、页码、章节），不要写"某文档"。
- 中文标点用全角；中英文之间不空格；专有名词保持官方写法。

## 8. Writing requirements (English)

- Plain, concrete, active voice. Cut hedges ("seamlessly", "powerful", "revolutionary").
- One idea per sentence; no marketing triads.
- Keep product nouns identical to the Chinese source of truth: project, source, cloud key, local key, guest Q&A, owner-paid.
- British/American spelling: pick one per file and stay consistent (default American).
- No claims about competitors that are not in the current source text.

---

## 9. 质量自检（交回前逐条过）

- [ ] 每页仍只有一个主 CTA，且指向 `/chat`、`/pricing` 或对应 Agent 文档。
- [ ] 删掉所有"最/第一/唯一/彻底"类断言。
- [ ] 没有新增未经核实的能力（例如"支持 50 种格式""自动生成综述"）。
- [ ] 中英文信息量一致：英文不是把中文逐字翻过去，但也没有丢信息。
- [ ] 读起来像人写的：没有连续的"我们致力于…"。
