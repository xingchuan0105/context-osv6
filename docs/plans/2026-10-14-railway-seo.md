# Railway 式 AI 渠道设计：公开面差距分析与分层方案（railway-seo）

**日期**: 2026-10-14 · **状态**: Plan（待执行批准）
**上游**: [`2026-08-11-contextlm-geo-seo-optimization-plan.md`](./2026-08-11-contextlm-geo-seo-optimization-plan.md)（GEO 技术基线，Phase A–D）、[`2026-09-02-contextlm-demand-surface-seo-plan.md`](./2026-09-02-contextlm-demand-surface-seo-plan.md)（需求承接面，2026-09-04 起暂停）、[`../design/2026-10-12-help-docs-system.md`](../design/2026-10-12-help-docs-system.md) + [`../adr/0014-help-docs-as-code.md`](../adr/0014-help-docs-as-code.md)（docs-as-code，已落地）
**参照系**: Railway「AI SEO」打法复盘（用户输入的 13 条清单）+ **2026-10-14 对 railway.com / docs.railway.com 的逐条核验**（§1.1）
**范围**: `app.contextlm.top` 公开面、`contextlm.top`（`~/context-os-landing`）、`blog.contextlm.top`（Ghost）、`/api/v1/mcp` agent 接入面
**非目标**: 搜索排名 / AI 引用率承诺；Ghost 编辑型长文排期；付费投放；营销仓弹药库运营（归 `contextlm-marketing`）

---

## 1. 参照系拆解：Railway 打法的四层结构

Railway 的打法是一个漏斗。模型/agent 从「提及」到「替用户完成动作」分四层，每层对应一组资产：

| 层 | 机制 | Railway 实际形态（核验后） |
|---|---|---|
| L1 语料覆盖（被提及） | 提高「X 怎么做」在语料与索引中收敛到品牌的密度 | `/deploy/<slug>` 模板页（**社区 UGC 为主**，1,800+ 市场模板，25% kickback）+ 全框架指南 + 逐竞品对比 + 周更 changelog |
| L2 机器可读（被理解对） | 降低检索到但理解错的概率 | `llms.txt` + **每类页面** `.md` 后缀（docs/deploy/agents/changelog/free-vm 全是）+ 每模板 `manifest.json` + agent UA 返回变体页 |
| L3 agent 可执行（能动手） | 推荐不止于文字，agent 能直接调用产品 | 托管 MCP（`mcp.railway.com`，OAuth）+ `railway mcp install` 自动写各 client 配置 + `railway setup agent` 一条命令 + **官方 Claude Code plugin/skills** + `/agents/` 按 agent 分页 |
| L4 无摩擦首值（转化） | 「被推荐」到「首次价值」摩擦压到近零 | `ssh railway.new` 免注册 VM（SSH key 即身份）+ `railway.com/new`/dev.new 匿名部署，**60 分钟构建 + 24 小时认领** |
| L0 渠道归因（当生意做） | 「AI 推荐」当正式获客渠道运营 | 专设 AEO Content Engineer 岗（Gauge 测 AEO 排名、Octolens 监控全网提及）+ 创始人署名的对比/listicle 内容 |

### 1.1 逐条核验（2026-10-14）

| 推文条目 | 判定 | 核验结果 |
|---|---|---|
| ① Claude Code 选 Railway 82%（Python） | 不可证 | 内部数据无从核验；机制上由官方 skills/CLAUDE.md 类资产支撑，见「推文漏报」A |
| ② 创始人把 AI 推荐当渠道 | ✅ | 专设 Growth Content Engineer 岗，JD 明写 AEO：「rank in both search and agents」，用 Gauge/Octolens 量化 |
| ③ 6,653 how-to 页 | 🟡 数字夸大、形态属实且更强 | `/deploy/n8n-on-railway.md`、`/deploy/…/manifest.json` 均在；模板市场实际 1,800+，**主体是 kickback 激励的社区产出**，非 7 人团队手写 |
| ④ 127 框架指南 | ✅ | `docs.railway.com/guides/*`（Next.js/Django/FastAPI/Laravel/… 全覆盖），每篇「如何部署 X 到 Railway」 |
| ⑤ 竞品对比 + 迁移指南 | ✅ | `docs.railway.com/platform/compare-to-{heroku,vercel,…}` + 创始人署名 listicle（"I run Railway, so I'm biased"） |
| ⑥ 帮助页 AI 可读化 | ✅ 且更深 | `docs.railway.com/llms.txt` 在；每页 `.md`；**LinkedIn 多人实测：对 agent UA 返回完全不同的首屏页**，不靠 llms.txt 单点 |
| ⑦ agent 文档区 | ✅ 且更深 | `/agents/claude.md` 按 agent 分页（markdown 原生 URL）；`railway setup agent` 一条命令装齐 CLI+skills+MCP+登录态 |
| ⑧ ChatGPT/Claude 插件 | ✅ 且更深 | `/plugin install railway@claude-plugins-official`；**Railway 亲写 Claude Code skills**（railway-new/deploy/database/environment），skill 内含决策流（"用户说 deploy → init 还是 add service"） |
| ⑨ `ssh railway new` 免注册 | ✅（实为 `ssh railway.new`） | 免注册免卡 Linux VM：SSH key 即身份、1.4s 就绪、预装 Claude Code/Codex/OpenCode/Cursor CLI/Grok + AI 额度；**agent 首连经 stderr 收 JSON manifest（预览 URL/时限/认领链接）并附可直接给 agent 的 prompt**；60min 构建 + 24h 认领 |
| ⑩ 周更 changelog | ✅（数字略夸大） | 周五周更 **222+ 周连续**（推文称 312）、~11.5 万读者/周、打开率至 50%；Notion CMS + NextJS ISR 自建管线 |
| ⑪ 新模型带注册峰 | 🟡 叙事一致不可证 | 对外口径「Agent-Native Cloud：3M 用户、10 万注册/周」，方向一致 |
| ⑫ GTM 7 人 | 🟡 | 全司 30–40 人；growth 子团队小（Founding Growth Marketer + DevRel + AEO 岗），「7 人」量级可信不可证 |
| ⑬ 前端归 Vercel | 🟡 不可证但合理 | Railway 自嘲「营销站不是 Vercel 的菜」；其对比页亦承认浏览器侧弱 |

**推文漏报的关键项（比清单本身更重要）**：

- **A. Skills 是"被选中"的机制**。82% 不是模型自发偏好——Railway 官方 skill 直接写进 agent 的决策循环（何时 deploy、用 init 还是 add、失败怎么处理）。**没有对应资产，「被推荐」无从谈起。**
- **B. 语料是 UGC 飞轮**。模板作者拿 25% kickback → 自己维护和宣传模板页 → 每页自带 `.md`+manifest。Railway 的内容产能不是 7 人写出来的，是 marketplace 结构长出来的。
- **C. 匿名→认领（anonymous provisions → claim）**。`ssh railway.new` 与 dev.new 共用同一模式：先用后注册，认领时资产（VM/项目/URL）整体过户进账户。这是「免注册」与「转化」同时成立的工程解法。
- **D. 机器可读不止文档**：deploy manifest.json（TemplateCI 校验）让 agent 能程序化理解「这个模板会建什么、要哪些变量」——我们的 Agent Pack 等价物尚无 manifest 端点。
- **E. Agent UA 变体页**：检测 agent UA 返回纯信息首页（Evil Martians 等有 cloaking 争议；可选做，非核心）。

### 1.2 不可照抄的前提

Railway 的产品动作（部署）天然 agent-native；82%/6,653/312 类数字均带叙事色彩；第 ⑬ 条说明打法抢语料层与工具层，抢不动模型从训练数据继承的结构性偏好（官方框架绑定）。对本文档：L1 语料扩张继续克制，L3/L4 是全量可抄且差距最大的部分。

## 2. 现状盘点（代码核实，2026-10-14）

### 2.1 L2 机器可读 —— 最强的一层，接近 Railway 形态

| 资产 | 现状 | 位置 |
|---|---|---|
| docs-as-code 清单 | 21 篇 zh + 6 篇 en，`DOCS` 清单驱动路由/导航/搜索/产物 | `frontend_rust/crates/web-ui/src/docs/mod.rs`；`content/help/{zh,en}/` |
| `.md` twin | 每篇 `{path}.md` 与 `/en{path}.md`，`text/markdown` + `noindex` | `frontend_rust/crates/web-server/src/main.rs:116-125` |
| `llms.txt` | 同源生成：分区标题 + 每篇 title/description + `.md` 链接，中英分节 | `web_ui::docs::llms_txt()`；nginx 内联旧版已删 |
| 搜索 | 清单构建 `OnceLock` 索引，标题/描述/正文加权 | `docs/mod.rs:559-606` |
| robots / sitemap | nginx 层持有，**来源不在仓库**；R4 遗留：曾列已下线 `/desktop` | `deploy/nginx/app-contextlm.conf` |

### 2.2 L3 agent 可执行 —— 能力真实存在，接入面与 Railway 差一整代

`/api/v1/mcp` + 项目 API 密钥 + Agent Pack 已发布，工具面 14 个：`account.create_workspace`、`workspace.create_upload`/`complete_upload`/`add_url_source`/`document_status`、`workspace.rag_query`/`search_query`/`chat`、`workspace.share_*`、`account.share_quota`（`transport-http/src/mcp/catalog.rs`）。即：外部 agent 已能完成「建库 → 喂料 → 检索 → 分享」全链路。**远端 MCP + Bearer 的形态与 Railway 同代**（它 OAuth，我们密钥）。

核验后差距被拉大——Railway 在协议之上有三层我们完全没有的资产：

| 资产 | Railway | 本站 |
|---|---|---|
| **Skills（决策循环资产）** | 官方 Claude Code plugin + railway-new/deploy/database/environment skills，内含「何时 deploy、init 还是 add」决策流 | 无。**这是"被推荐"与"被选中"的差距**：模型语料里有我们，agent 的 harness 里没有我们 |
| **一条命令环境就位** | `railway setup agent`（CLI+skills+MCP+登录态）；`railway mcp install` 自动写 claude-code/cursor/copilot/codex/opencode 等配置 | 无 CLI；接入 = 人手开密钥 + 手动贴 client 配置 |
| **能力 manifest** | 每模板 `manifest.json`（TemplateCI 校验） | Agent Pack 是文档散文，无程序化能力清单端点 |
| **agent 分页** | `/agents/claude.md`（markdown 原生 URL） | 无；agents 参考是单篇参考文体 |
| **匿名路径** | `ssh railway.new` VM + `railway.com/new` 匿名部署 + 24h 认领过户 | 无；一切从注册开始 |

其余差距不变：接入文档以人为读者（参考文体非 onboarding）；集成页 3 个 client 仅 zh；无 client 目录/市场存在；无 `/.well-known` 发现端点。

### 2.3 L1 语料覆盖 —— 最大绝对缺口

| 族 | Railway（核验值） | 本站 | 缺口 |
|---|---|---|---|
| 工具/场景 how-to | 1,800+ 市场模板，**UGC 飞轮**（kickback 激励作者维护） | 0 | 无对应形态；我们的 UGC 等价物候选是分享链接库（§5.5 G-项） |
| 集成指南 | ~127 框架/语言页 | 3（仅 zh） | client 覆盖面 ≈ 2% |
| 竞品对比 | 逐竞品 docs 页 + 迁移指南 + 创始人 listicle | 1 个类目级 `/help/compare` | 无逐竞品页 |
| changelog | 222+ 周连续、11.5 万读者 | `/help/release-notes`（功能发布驱动，低频） | 频率与读者面 |
| 编辑型长文 | blog（founder-led，含"how we work"类） | Ghost 已活跃 | 归营销仓运营，不在本文档 |

另有一个 L1 前置问题：**品牌词稀释**。`Context OS` 同名项目密集（GitHub ContextOS、arXiv ContextLM、ContextLM.ai 等），2026-09 英文预检品牌问引用 0/4，仅全限定问（`contextlm.top`）能召回双域。语料投放在品牌可识别之前效率折半。

### 2.4 L4 无摩擦首值 —— Railway 的「匿名→认领」模式给出工程答案

Railway 的模式不是「试用」，是**匿名供给 + 认领过户**：`ssh railway.new`（SSH key 即身份）与 `railway.com/new` 匿名部署，产物 60 分钟可构建、24 小时内凭认领链接过户进正式账户，资产原样保留。agent 侧专门设计：首连 stderr 发 JSON manifest + 可直接转给 agent 的 prompt。

本站现状：首个价值（个人知识问答）需注册 + 建项目 + 上传；agent 接入还要人手发密钥。但有一个 Railway 没有的资产：**分享链接访客问答**（owner-pays，ADR-0010）——访客点开分享链接即可对知识库提问，无需注册。它是面向人的「先体验」，不是面向 agent 的「先跑通」；且未当获客入口经营（分享者主页文档尚缺、无对外叙事、无公开示例位）。

### 2.5 L0 渠道运营 —— 有测量基础，无渠道指标

GSC 已接、GEOHub diagnose 流程成熟（warning=0 基线）、D2 抽检协议就绪但未执行、GSC 目录分组基线模板未填。**缺「agent 推荐率」这个 Railway 式北极星**（见 §6 指标）。

## 3. Gap 清单（核验后修订）

| # | 缺口 | 层 | 证据 |
|---|---|---|---|
| G1 | agent 接入文档以人为读者，无「给 agent 的最小接入」 | L3 | `content/help/zh/api-access/agents.md` 为参考文体 |
| G2 | MCP client 覆盖 3 个且仅 zh；无 client 目录存在 | L3 | `DOCS` 清单 integrations 族 |
| G3 | 一切价值动作需注册；无「匿名→认领」路径 | L4 | 账户体系现状；对照 §2.4 Railway 模式 |
| G4 | 分享链接访客问答未当获客入口（无分享者主页文档、无对外叙事、无公开示例位） | L4 | 清单无 `sharing/profile-page` |
| G5 | 无逐竞品对比页 | L1 | 仅类目级 `/help/compare` |
| G6 | sitemap/robots 不入库，已发生过漂移（列 `/desktop`） | L2 | help-docs-system §12-R4 |
| G7 | en 覆盖 6/21 | L2 | `DOCS` 清单 `en:` 字段 |
| G8 | 品牌词「Context OS」同名稀释 | L1 前置 | 上游 §19.2、E3.3 预检 |
| G9 | 无「agent 推荐率/接通率」指标；D2 未例行 | L0 | 上游 §16.3、E1.5 |
| G10 | release-notes 非独立 changelog 面（低频、应用壳内） | L1 | `release_notes_page.rs` |
| **G11** | **无 agent 决策循环资产**：没有官方 skill/plugin 进入各 harness 的推荐逻辑；Railway「被选中」靠的就是这层，不是语料 | L3 | §2.2 表；对照 railway-new/deploy skills |
| **G12** | **无一条命令接入**：无人手开密钥+贴配置以外的路径；无 `mcp install` 等价物、无 client 配置自动生成 | L3 | §2.2 表 |
| **G13** | **无能力 manifest**：Agent Pack 是散文，无程序化工具清单/能力描述端点（`.well-known` 或 manifest.json） | L3/L2 | §2.2 表 |
| **G14** | **无 UGC/公开示范语料**：Railway 语料主体是社区模板页；本站分享链接均为 noindex 私域，无「公开 workspace 画廊」等价物 | L1 | §2.3/§2.4 |
| **G15** | 无按 agent 分页的入口页（`/agents/<agent>.md` 形态）；agent 抓取 landing 看到的是人读首页 | L3/L2 | §2.2 表 |
| **G16** | **产品站无公开阵地**：匿名访 `/` 只见薄摘要 + 进应用 CTA，公开树只有 help/integrations/legal 散点，不构成承接 Railway 式内容的载体 | 阵地 | `app.rs:63` `/` = PublicLayout+HomePage（薄页） |
| **G17** | **场景→解决方案族缺位**：无 `场景→方案` 页族承接非品牌需求；历次 GEO 对齐卡点（内容丰度与质量）的根源是内容没有可锚定的真实产物 | L1 | §5.4 方法见下 |

## 4. 取舍判断：哪些不照抄 Railway

1. **不做内容农场，但要有 UGC 等价物。** Railway 的语料主体不是员工写的，是 kickback 激励的社区模板页。我们没有模板市场，但分享链接是同构资产——每个用户分享的知识库天然是一页「真实内容 + 现场演示」。UGC 路线走「公开分享画廊」（§5.5），不走自建农场；自建只限两个真实密度族（§5.4）。
2. **接入双轨叙事（2026-10-14 PRODUCT_IA 修订，已实施）。** 对外接入按「内容在哪」分两轨：**云端 API**（托管内容、云端密钥、`/api/v1/mcp` 兼容面）与**本地 MCP**（`context-os-mcp` stdio 接本机实例、本地密钥、内容不出本机）。所有对外接入内容按此双轨写；桌面客户端 UI 叙事仍下线（ADR-0013），但本机 MCP 运行时是正式产品轨，勿再写成"已删"。
3. **品牌词防御先于语料扩张。** G8 不解决，L1 投放效率折半。延续上游 E3 全称实体策略（`Context OS by ContextLM`），不另起品牌。
4. **MCP 是本站的 Railway 时刻，但协议本身只是入场券。** Railway 赢在「agent 能直接部署」之上还有 skills/plugin/manifest/匿名接入一整层。本站远端 MCP 已存在且类目内无对手（Notion AI、NotebookLM、ima 均无对个人开放的 agent 面），差距全部集中在协议以上的接入资产与 L4 无摩擦层。优先级：L3 接入资产（含 G11 skills）> L4 匿名路径 > L2 补齐 > L1 克制扩张。
5. **Agent UA 变体页不做。** 对 agent UA 返回不同页面有 cloaking 争议，且我们 `.md` twin + llms.txt 已覆盖同一场景，收益/风险不对等。

## 5. 分层设计

### 5.0 阵地架构：产品站公开层 + 品牌站两路（2026-10-14 用户裁决）

**既往卡点定位**：前几轮 GEO 对齐没有停在技术层（Phase A–D 早已 warning=0），卡在**内容丰度与质量**——没有方法深入对比竞品、穷举场景→方案；也没有载体：帮助文档是支持性内容（调性与导航深度都不承担获客叙事），Ghost 博客是编辑型叙事且域名分离，app 首页是薄摘要。

**裁决：主站分两路。**

| 路 | 站点 | 职责 | 内容调性 |
|---|---|---|---|
| 品牌站 | `contextlm.top`（`~/context-os-landing`）+ `blog.contextlm.top`（Ghost） | 品牌叙事、定位、编辑型获客内容、创始人口吻——「让人想进来」 | 观点/故事/榜单，链向产品站 |
| 产品站公开层 | `app.contextlm.top` 的公开面 | **Railway 式内容的主阵地**：产品事实、agent 面、场景方案、对比、可现场演示的示例——「让人/agent 验证并动手」 | 事实可核验、机器可读（`.md`/`llms.txt`/manifest 同源） |

**产品站不能直达应用**：匿名访 `/` 不再是「摘要 + 跳走」，而是完整产品页（产品是什么 → 现场 demo → agent 面 → 文档/集成/场景/对比入口 → 定价），「进入应用」是显式 CTA；登录态访 `/` 显示「回到工作台」。应用层（`/chat` 等）不动。对照 Railway：`railway.com` 是公开阵地，dashboard 在其后。

**产品站公开层的目标树**（新增项需先落 PRODUCT_IA §3.1，IA-before-pages 红线不变）：

```text
/                    产品页（扩写为完整公开面首页，非薄摘要）
/help/**             文档体系（已有，清单驱动）
/integrations/**     client 承接页（已有 3 → 扩，兼任按 agent 分页）
/compare             类目级对比（已有）
/compare/:slug       逐竞品下钻页（新族）
/scenarios           场景→方案索引（新族）
/scenarios/:slug     场景页（新族，每页挂可现场问答的公开 workspace）
/explore             公开分享画廊（D-c，若获批；/shared/kb/:token、/shared/u/:userId 之上建索引层）
/pricing · /legal/** · /help/release-notes
llms.txt · {path}.md · /api/v1/mcp · manifest 端点
```

**内容丰度与质量的解法**（卡点正面回应）：

- **丰度来自矩阵穷举而非关键词猜测**：场景 = 资料形态（PDF/网页/文本/论文/合同/会议记录/代码库…）× 消费者（自己/团队成员/外部访客/agent）× 动作（建库/问答/写作/分享/接入），按 `catalog.rs` 14 个真实工具核对可立项格。每格先问「能不能挂一个真实可问的工作区」，能则立项——写不出真实方案的格不上。
- **质量与深度由 demo 承载，不由字数承载**：每个场景页/竞品页挂一个公开分享 workspace（`/shared/kb/:token`），访客打开即可现场提问。Railway 每页背后是真 template，我们每页背后是真知识库——这比「现场演示」更强，是可交互的证据。
- **竞品深度法**：逐竞品页用固定维度表（数据归属 / agent 接入开放度 / 分享模型 / 计费 / 检索形态），只写可核验项 + 我们的现场 demo；不试测对手、不编数据。
- **首批示例库来源**：D-c 未获批前，官方先做 3–5 个公开示例 workspace（公开论文集、开源项目文档集、法规/标准库等天然可公开语料）支撑场景页 demo 位。

### 5.1 L3a — agent-facing onboarding（最高杠杆，小改动）

目标：一个 coding agent 拿到文档 URL 后，无人工干预完成首次 `workspace.rag_query`。

- 新写一篇 **「Agent 快速接入」**（`/help/api-access/quickstart`，清单新条目）：面向 agent 读者的文体——一段能贴进 client 的配置块（URL + Bearer 占位）、密钥获取的唯一路径（人在产品里点一次）、三个验证调用（`account.list_workspaces` → `workspace.rag_query` → 错误码表锚链）。与 agents 参考文档分工：quickstart 管 0→1，参考管全量。
- 每篇头部加 **agent 指令块约定**：文档首屏即「如果你是 agent，直接执行以下配置」，这是 Railway「docs written for agents」的对应物。
- 验收：真机抽检——把 quickstart URL 喂给 Claude Code / Cursor，观察能否无追问完成 rag_query（§5.7 指标 I2）。

### 5.2 L3b — client 覆盖扩展（真实步骤族）

在既有 integrations 模板（真实步骤 + 边界如实 + 证据链 + 三链 CTA）上扩展，每页一个 client，只写有远程 MCP 支持且能核到官方文档的。这些页同时兼任 G15 的「按 agent 分页」入口（每页自带 `.md` twin，url 即 markdown）。

- 第一批（2026-10-14 按用户裁决改为中文高占有优先，已落地 10 页）：IDE/平台类 **Trae**（字节，设置>MCP，stdio/HTTP）、**WorkBuddy**（腾讯 CodeBuddy 系，`~/.workbuddy/mcp.json` 两级）、**Cherry Studio**、**ChatWise**、**通义灵码**（个人设置>MCP 服务）；模型厂自研 harness **Kimi Code**（`kimi mcp add --transport http`）、**MiniMax Code**（`~/.minimax/mcp.json`）、**Qwen Code**（`qwen mcp add --transport http`）、**ZCode**（智谱系 IDE，设置>MCP 服务器，headers）、**DeepSeek Harness**（cordis.yml `@deepseek-ai/dsh-mcp-client` 插件，streamable-http）。全部核实官方文档有真实 MCP 客户端面。**豆包核实无 MCP 客户端面**（消费端不开放自定义接入）不做页；远程鉴权不可行的客户端（WorkBuddy/灵码等）用 `npx mcp-remote` stdio 桥接，其余直连带 `Authorization` 头。
- 第二批（远程 MCP 成熟，英文向）：Claude Code（`claude mcp add`）、Cline、VS Code Copilot（`mcp.json`）、Windsurf、Zed。
- 每页必须过既有验收线：GEOHub warning=0、就绪度 ≥90、无 JS 正文 ≥500 字；事实锚定 agents 参考与目标 client 官方文档，不确定处写「以客户端当前版本为准」。
- en 翻译随 P2 补齐节奏走，不阻塞 zh 上线。

### 5.2b L3c — 决策循环资产：官方 skill（核验后新增，G11/G12）

Railway「被选中」的机制不是语料，是写进 agent harness 的 skill。对应物：

- **`context-os` skill（SKILL.md）**：一个公共仓库资产，内容 = 何时使用 + 如何接入 + 决策流（有密钥+`workspace_id` 才可动；无项目→人在 UI 先建（项目密钥不能 `account.*`）；问知识→`rag_query`；有文件→上传编排四步；加 URL→`add_url_source`；分享面→`share_*` 属用户态、项目密钥无权）+ 失败处理（`error.data.agent_operation_guide` 优先）。按本仓规则它本质是提示资产，文字走 markdown，不进产品 prompt 管线。当前暂存 `packages/context-os-skill/`（plugin.json + skills/context-os/SKILL.md + README），待 Q4 仓归属裁决后整包提取。
- **分发**：GitHub 公共仓（可索引、可被各 harness 的 skill 生态发现）；Claude Code plugin 结构（参照 `railway@claude-plugins-official` 目录制）；各 client 文档页给「装这个 skill」入口。**不自建 CLI**——用 `claude mcp add` / client 原生命令承载安装，skill 仓内给逐 client 命令块。
- **验收**：干净环境装 skill 后问「把我的 PDF 放进去，然后问它问题」，agent 应无提示地走向 Context OS 工具而非泛泛回答（并入指标 I2）。

### 5.3 L3d — 发现与能力端点（工程项）

- **能力 manifest（G13）**：`mcp catalog` 已有机器可读工具表（`catalog.rs`）；暴露 `/api/v1/mcp/manifest`（或 `/.well-known/…`，按届时通行约定）输出产品能力 JSON——工具清单、鉴权方式、密钥获取 URL、文档链接。对照 Railway 每模板 `manifest.json`。
- **目录收录**：调研 Claude connectors 目录、Cursor/VS Code MCP 列表、各 harness skill 市场的收录条件；满足则提交，不满足记录条件，不硬凑。
- **不**做「一键安装到 client」deeplink，除非目标 client 有官方 deeplink 协议。

### 5.4 L1 — 克制的语料扩张（阵地族落位 §5.0）

| 族 | 落位 | 规模 | 选题依据 |
|---|---|---|---|
| 逐竞品对比 | `/compare/:slug`（下钻自类目页） | 首批 4–6 页 | 用户真实会比的：Notion AI、NotebookLM、ima.copilot、Obsidian+AI 插件、Glean（en）、腾讯/飞书知识问答。固定维度表 + 我们的现场 demo，无编造竞品数据，不确定即不写 |
| 场景→方案 | `/scenarios/:slug` | 首批 3–5 页（矩阵穷举法选题） | §5.0 矩阵：资料形态 × 消费者 × 动作，每页挂公开示例 workspace 供现场问答 |
| 「如何给 X 接知识库」 | `/integrations/:client` | 随 5.2 每 client 页天然覆盖 | 不另建族 |
| changelog | `/help/release-notes` | 维持产品内节奏；**不**伪造周更 | G10 关闭条件：发行说明条目本身是公开 URL 即已可引用，频率随真实发布 |

编辑型长文（什么是 RAG、第二大脑选型）继续归品牌站/Ghost，不挤占产品事实面。

### 5.5 L4 — 无摩擦首值：匿名→认领模式 + 分享面经营

核验后 Railway 给了具体工程范式（§2.4），不再是抽象「做试用」：

- **决策项 D-a（匿名→认领）——已裁决（2026-10-14）：拆三档，批两档，否一档**：
  - **D-a1 官方示例语料（批准，随 S3）**：官方账号建 3–5 个公开分享 workspace，`/shared/kb/:token` 访客免登录问答即现场 demo。零新基建（owner-pays 下平台自当 owner，成本随场景页流量有界，进 I3 月度复核）。场景页与 `/`「现在就能看到」位由其供弹药。
  - **D-a2 agent 可达演示（批准，随 S2 验证）**：确认分享链接访客问答面可被 agent 经 HTTP 触达（或补最小入口），写进 skill/quickstart「先体验再接」段。
  - **D-a3 真·匿名供给+认领（本期否决）**：上传+问答+认领过户是全路线图单项最大工程（匿名会话身份/配额/过户事务/TTL 回收/UGC 审核/IP 限频皆净增），且守的是转化漏斗最底层——上游匿名流量现为零，先建流量再修转化。**重启触发**：S5 首份月度指标后，若场景/demo 页有实际匿名流量且注册转化是实测瓶颈，限定范围重开；中间档优先评估「一次性沙箱免认领」（砍过户事务）。Railway 模式参照留存：60min/24h claim、IP 限频+每日额度、认领前不可公开、`workspaceGuardIntervened` 对匿名同用。
- **决策项 D-b**：分享链接访客问答页加「建你自己的」转化入口；示例分享链接进对外叙事（integrations/compare 页第四链）。
- **决策项 D-c（公开分享画廊，G14）**：分享设置加 opt-in「收录到公开示例」，被收录的分享获得可索引公开页（标题/简介由所有者写，默认仍 noindex）。这是 Railway 模板市场的 UGC 等价物——每页是真实内容 + 现场问答演示 + 「built with Context OS」。隐私敏感：默认不收录、可随时撤出、收录页不显示私有原文只显示所有者自填简介。需产品决策。

### 5.6 L2 — 补齐收口

- sitemap.xml / robots.txt 按 `DOCS` 清单 + 公开路由表生成并入库（help-docs-system P2 项提前，关 G6；沿用 nginx `Cache-Control: max-age=300`）。
- en 翻译补齐：优先 agent 面（quickstart、agents 参考已有 en、integrations 族）与 compare/faq（已有）之外的高流量页；缺译回退机制不变。
- JSON-LD：`DOCS` 文章页补 `TechArticle`/`dateModified`/`author`（设计 §6.3 已定「GEO 依据由 JSON-LD 承载」，核实落地情况）。

### 5.7 L0 — 渠道指标与节奏

| 指标 | 口径 | 频率 |
|---|---|---|
| I1 agent 推荐率 | 种子问「怎么给 {client} 接一个自己的知识库 / 让 {client} 查我的文档」×3 client，在 Claude Code / Cursor / Perplexity 匿名会话记录品牌是否出现 | 月度（沿用 D2 bundle 协议） |
| I2 agent 端到端接通率 | 两个口径：(a) 仅给 quickstart URL，能否无干预完成 rag_query；(b) 装 skill 后给任务（「把我的 PDF 放进去再问它」），agent 是否自主走向 Context OS 工具。分 client 记录 | 每次 agent 面变更后 + 月度 |
| I3 GSC 目录四指标 | `gsc-directory-baseline-template.md` 分组（新增 `/help/api-access/*`、`/integrations/*` 行） | 月度 |
| I4 diagnose 健康度 | 公开面 warning=0、就绪度 ≥90 | 每次发布新页 |

工具参照：Railway 用 Gauge 做 AEO 排名监测、Octolens 做全网提及监控。本站继续 GEOHub（diagnose/measure）+ GSC + 人工录制，不引新栈；I1/I2 的 observation bundle 协议可复用。

不设排名/引用率 KPI；I1/I2 记录趋势，连续两月无改善回 diagnose 复检 + 定位强化（同上游判读逻辑）。

## 6. 分期切片

| 片 | 内容 | 验收门 |
|---|---|---|
| S0 | **阵地就位（G16）**：PRODUCT_IA §3.1 增 `/compare/:slug`、`/scenarios`、`/explore` 条目与 canonical 约束；`/` 扩写为完整产品页（demo 位 + agent 面 + 公开树入口 + 显式「进入应用」CTA） | PRODUCT_IA diff 可审；`/` 无 JS 正文 ≥500 字、H1=1、diagnose warning=0 |
| S1 | L3a quickstart（zh+en）+ agent 指令块约定 + G6 sitemap/robots 入库 | 清单新条目上线；I2(a) 抽检 2 client 记录基线；sitemap/robots 由应用生成且线上 200 |
| S2 | **L3c `context-os` skill 仓 + plugin 结构 + L3b 第一批 5 个 client 页（zh）** | I2(b) 干净环境抽检：agent 自主选用 Context OS 工具；每页过既有验收线；`llms.txt`/sitemap 自动收录 |
| S3 | L3d 能力 manifest 端点 + L1 首批内容页（逐竞品 4 页 + 场景 3 页，各挂官方示例 `/shared/kb/:token` demo）+ L4 分享入口叙事（含 D-b 若获批） | manifest 200 且与 `catalog.rs` 一致；竞品/场景页验收线（warning=0、≥90、≥500 字 + 每页 demo 可现场问答）；compare 下钻与 scenarios 索引上线 |
| S4 | 目录收录调研/提交（Claude connectors、Cursor/VS Code 列表、skill 市场） | 提交回执或条件记录归档 |
| S5 | en 补齐（agent 面优先）+ L0 指标首次月度记录 + 按 §5.5 触发条件评估 D-a3/D-c | en 覆盖 ≥12/全部 agent 面；I1–I3 首份基线归档 |

注：场景页 demo 不依赖 D-c——`/shared/kb/:token` 分享链接已是公开面，官方示例库直接生成链接即可挂页；D-c 画廊只是其上的索引/发现层。

**S4 调研结论（2026-10-15，提交动作待办）**：收录面分两层——官方 MCP Registry 是事实源头（registry.modelcontextprotocol.io，社区运营，`mcp-publisher` CLI 发布 `server.json`，命名空间需验证），下游目录（Glama、PulseMCP、GitHub MCP Registry→VS Code 扩展面板）从它爬取。分层建议：

- **Tier 1（先做）**：官方 MCP Registry——远端 server `https://app.contextlm.top/api/v1/mcp`（Streamable HTTP + Bearer 项目密钥）可发布为 `top.contextlm/context-os` 反域名空间，验证需 DNS TXT 或 HTTP challenge（需域名控制权，属用户动作）；skills.sh（Vercel 的 skill 目录，~55 agent 支持、有安装量计量）——依赖 Q4 skill 仓公开；Anthropic Connectors 目录（审核期长，值得早递）。
- **Tier 2**：PulseMCP（人工日审）、Smithery（需 `smithery.yaml`）。
- **Tier 3（跳过）**：mcp.so / Glama / mcpmarket / awesome 列表（无客户端集成、纯计数）；ClawHub（有恶意包记录）。
- **零成本项**：Cursor deeplink 可在 integrations/cursor 页直接加，无需收录审批——但配置含每用户密钥，deeplink 只能预填端点，价值打折，暂不做。

S4 执行门槛：官方 Registry 发布需要 DNS 验证（用户动作）或 io.github.* 命名空间（需公共 GitHub 组织 `contextlm`——与 Q4 skill 仓同源，建议一并裁决）。

**S3 进度（2026-10-15）**：`GET /api/v1/mcp/manifest` 已落地（含 `public_share_qa` 块：匿名 `POST /api/v1/chat` + `source_type=share`+`source_token`，owner-pays、访客日限额、Turnstile 条件启用）；前端管线就绪（`DocKind::CollectionIndex` + `/compare`、`/scenarios` 及 en 镜像路由）。官方示例库到位：`/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f`（Ontology 教学/工程实践语料，全部源 completed，owner-pays 演示面）。7 页已填链接并注册清单：竞品页 notion-ai / notebooklm / ima / obsidian-ai，场景页 paper-library / public-kb-qa / agent-kb，加 `/scenarios` 索引；首页「现在就能看到」首卡即该示例库。**上线前还差一步用户动作：该分享链接的「访客问答」开关未开（实测匿名提问返回 `login_required`），需在分享设置中开启，部署前复验匿名 `POST /api/v1/chat` 返回 200**。部署待全部就绪后统一走 `deploy-frontend.sh` + 后端发布。

**S4 进度（2026-10-15）**：命名空间裁决已落——建公共 GitHub 组织 `contextlm`（同时解 Q4 skill 仓归属），Registry 发布用 `top.contextlm/context-os` 域名空间（DNS TXT 验证），`io.github.contextlm` 备用身份；`server.json` 已备在仓根，待组织创建与 DNS 记录后跑 `mcp-publisher`。

**S4 Registry 已发布（2026-10-15）**：`top.contextlm/context-os` v1.0.0 已上架 registry.modelcontextprotocol.io（`GET /v0/servers?search=contextlm` 可检索）。执行实录：
- 域名验证走 HTTP challenge 而非 DNS：`contextlm.top/.well-known/mcp-registry-auth`（文件在 `~/context-os-landing/public/.well-known/`，landing 仓已提交），签名密钥对 `~/.config/mcp-publisher/key.pem`（ed25519，勿泄露、勿删除——republish/更新版本时复用）。
- GitHub 组织实为 `contextlm-zy`（`xingchuan0105` 是 admin）；skill 仓已推 `github.com/contextlm-zy/context-os-skill`，本机发布副本在 `~/repos/context-os-skill`（源文件仍在 `packages/context-os-skill/`，后续同步用 rsync 到副本仓再 push）。
- **Registry 限制**：remote URL 全局唯一，`api/v1/mcp` 端点只能挂一个命名空间——`top.contextlm/context-os` 为 canonical 条目，`io.github.*` 组织空间放弃发布（同名点无法并存）。
- **已知 bug**：v1.8.x 设备流登录拿不到组织角色（registry issue #1468）；republish/验证组织空间须用 PAT 登录：`mcp-publisher login github --token "$(gh auth token)"`（gh token 自带 read:org）。域名空间 republish 走 `mcp-publisher login http --domain contextlm.top --private-key <hex>`（hex 由 key.pem 提取：`openssl pkey -in key.pem -noout -text | grep -A3 'priv:' | tail -n +2 | tr -d ' :\n'`）。
- 组织成员可见性：Registry 校验组织空间要求成员身份 public，已把 `xingchuan0105` 在 `contextlm-zy` 的成员身份设为 public。

**S4 分发面落地（2026-10-15）**：
- **Smithery**：`smithery.ai/servers/contextlm/context-os` 已发布（namespace `contextlm` 已认领）。远端端点经其 gateway `context-os--contextlm.run.tools` 代理；configSchema 要求 `workspaceApiKey`。坑点：扫描器对鉴权端点按 OAuth 探测会卡死——解法是自托管 `/.well-known/mcp/server-card.json`（SEP-1649 静态卡片，web-server 端点，内容镜像 manifest 16 工具，**工具变更时需同步刷新该文件**）。CLI：`npx @smithery/cli`（登录态存于本机）。
- **skills.sh**：无提交入口——目录靠 `npx skills add` 安装遥测自动收录；`npx skills add contextlm-zy/context-os-skill --list` 已验证仓内 `skills/context-os/SKILL.md` 可解析。收录随真实安装出现。
- **PulseMCP**：提交暂停（管线重构公告），恢复后自动从官方 Registry 拉取——已覆盖，无需动作。
- **Anthropic Connectors 目录**：表单审核制（周期长），需提交方主体信息——待用户决定是否发起。

**S5 进度（2026-10-15）**：en 覆盖达标——agent 面 21 篇全部翻译并注册 `DOCS.en`（13 integrations + 5 compare + 3 scenarios），en 条目 6→27；译文约定：frontmatter 带 `translated_from`、内链写 canonical 路径由渲染器加 `/en`。首份月度基线归档 `geo-seo-briefs/gsc-directory-baseline-2026-10.md`：I4 已跑（GEOHub diagnose 两批，内容页 Struct/Extr 100；`/shared/kb/:token` 的 warning 属 JS 应用壳设计内）；I2 机器面已验（manifest/server-card/initialize 行为正确）；I1/I2(b)/I3 的会话采样与 GSC 导出为用户动作。en 译文随 rev `f4a4d44b` 已部署，`/en/integrations/*`、`/en/compare/*`、`/en/scenarios/*` 抽检 200；rev `dffbac47` 补 `TechArticle` JSON-LD（dateModified/publisher，对 Freshness 52 缺口）并修 `rewrite_links_en` 漏 `/compare`、`/scenarios` 导致 en 内链跳 zh 的问题。

**S5 追加（2026-10-15 晚）**：集成页第三批 zh+en 上线（rev `eabf4c9d`）——Claude Code / Windsurf / Cline / Codex CLI / Gemini CLI，客户端配置格式均以官方文档现查为准（Cline `streamableHttp` 驼峰必填、Windsurf 用 `serverUrl`、Codex `bearer_token_env_var`）。同日发现并修复远端 nginx 遗留静态 `/llms.txt` 规则——该文件此前为手工旧版，未含 S2 之后全部新页；`ONLY_NGINX=1 NGINX_CONFS=app-contextlm.conf` 同步后恢复清单驱动生成（68 条目）。en 覆盖随后收官（rev `0a804f9f`）：剩余 14 篇用户文档（getting-started/chat/projects/sharing/billing/troubleshooting）全部译出，46 个文章条目 en 覆盖 100%。

依赖与边界：S0 为 IA + 前端小刀（`/` 扩写、新增族路由沿用 docs-as-code 管线）；S1–S3 为内容+小刀工程（新增=md 文件+清单一行）；S2 的 skill 仓为独立公共仓库（非本仓产物）；S3 manifest 需后端小刀；部署走 `scripts/deploy-frontend.sh`，nginx 变更需用户批准；S5 含人工录制（I1/D2）。D-a/D-c 获批前不动工。

## 7. 与既有计划的关系

| 既有 | 关系 |
|---|---|
| 2026-08-11 GEO 计划（Phase A–D 已关） | 本文为下一增长段；其遗留项（D2 未例行、marketing www→apex、GSC 基线未填）并入 §5.7/§6 S5 |
| 2026-09-02 需求承接面计划（暂停中） | 其 Slice 2「integrations 选题」被 §5.2 取代并扩面；其暂停口径（先验证高意图资产）与本文档 S1 优先 L3 一致——先验证「agent 能接通」这一高意图资产再扩语料；其遗留的「TOFU/MOFU 承接面缺位」由 §5.0 阵地架构正面回应 |
| PRODUCT_IA §3.1 | S0 需先在 §3.1 落 `/compare/:slug`、`/scenarios`、`/explore` 条目；2026-10-14 双轨修订（云端 API / 本地 MCP）为本文档接入叙事的命名依据 |
| help-docs-system P2 | sitemap/robots 入库项在本文档提前至 S1；其余 P2 项（就地帮助、搜索组）不动 |
| 营销仓弹药库 | 编辑型内容、分发节奏仍归其管；本文档只定产品事实面与 agent 面 |

## 8. 风险

| 风险 | 缓解 |
|---|---|
| MCP client 目录收录条件变动/不开放 | S4 先调研后承诺；收录失败退回文档面方案 |
| 竞品对比页事实漂移（对手改价/改能力） | 每页 frontmatter `updated` + 维度表只写可核验项；月度随 I3 复查 |
| agent quickstart 文档被模型误执行（提示注入面） | 文档不含密钥、不引导破坏性操作；密钥步骤始终要求人在产品内完成 |
| 品牌词稀释持续 | E3 全称实体策略延续；I1 种子问含全限定与裸品牌两口径，分开记录 |
| 逐竞品页被指不中立 | 沿用「无编造竞品数据、不确定即不写」；对比维度聚焦产品事实（agent 接入/分享/计费） |
| skill 仓与产品能力漂移 | skill 的决策流只引用 `catalog.rs` 既有工具名与文档 URL；工具名清单变化时同步 skill 仓（列入发版前检查候选） |
| 公开画廊被滥用（SEO 垃圾/不当内容被收录） | opt-in + 所有者自填简介 + 可随时撤出；上线前定义审核与下架流程（D-c 获批才启动） |
| 匿名供给被薅（D-a3 重启时适用） | Railway 参照：IP 限频 + 每日额度 + 限时限额 + 认领前不可公开；滥用指标进 I3 月度复核 |

## 9. 开放问题（需用户裁决）

1. ~~D-a 匿名→认领~~ **已裁决（2026-10-14）**：a1 官方示例语料、a2 agent 可达演示批准随片落地；a3 匿名写+认领本期否决，重启条件见 §5.5。
2. **D-b 分享链接转化位**：访客问答页是否加「建你自己的」入口？
3. **D-c 公开分享画廊（G14）**：是否做 opt-in 的可索引公开分享页（默认 noindex，所有者自填简介）？涉隐私边界，需明确授权模型。
4. **skill 仓归属**：`context-os` skill 放哪个公共仓（本 monorepo GitHub 即 `xingchuan0105/context-osv6` 已可被引用；还是独立 `contextlm/context-os-skill` 仓）？
5. **逐竞品首批名单**：§5.4 的 4–6 个对象是否认可（或指定对手）？
6. ~~client 优先级~~ **已裁决（2026-10-14，用户）**：中文高占有优先——首批 10 页已上线（IDE/平台 5 + 模型厂 harness 5：Kimi Code、MiniMax Code、Qwen Code、ZCode、DeepSeek Harness）；豆包无 MCP 客户端面不做页；英文一线转第二批。
