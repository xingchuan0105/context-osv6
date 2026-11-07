# 关键热词与需求证据：个人知识库 / 文档问答品类（中英双圈）

**日期**：2026-11-07
**方法**：五路证据——①本机实采 autocomplete（Google zh/en、Bing zh/en、百度，33 个种子）；②第一方 API（Apple iTunes、GitHub、Wikipedia）；③第三方估算数据（Ahrefs via Ethora、Brandwave、Semrush via Aikiwi、Crusdata、Shipsite）；④厂商与行业报告（腾讯、Frost & Sullivan、TBRC）；⑤仓库内既有语料（2026-08-29 三引擎词库 982 词、2026-10-15 VOC 报告、2026-09-04 流量快照）。
**证据口径**：autocomplete 只证明「表达存在、多引擎可复现」，**不是搜索量**；搜索量一律标注来源与月份，第三方估算与厂商口径分开写。所有数字可在文末「来源」逐条回查。
**原始数据**：`docs/research/2026-11-07-keyword-autocomplete-raw.json`、`docs/research/2026-11-07-keyword-phrasing-en-raw.json`。

---

## 0. 一句话结论

品类需求真实存在，但**六个簇的性质完全不同**：NotebookLM 是 24.5M/月品牌搜索的绝对头部（86.2% 的 AI PDF 工具搜索份额）且已改名 Gemini Notebook；ima 是 1,300 万 MAU 的国产头部，搜索以导航为主；PDF 问答是流量大、单价低、被压抑的成熟红海；"个人工作台"和 "talk to your data" 是**词义陷阱**，写着热闹，搜的人不是我们的用户。

对 Context OS 真正可争的是三条窄赛道：**中文「个人知识库 + 软件/搭建/哪个好用」**、**「NotebookLM / Gemini Notebook 替代」**、**「论文/文献 AI 问答 + 文档问答」**。

---

## 0.1 热词速览（先看这张表）

| 簇 | 真正值得抢的词 | 数据锚点 | 一句话判断 |
|---|---|---|---|
| 个人知识库 | `个人知识库软件`、`个人知识库搭建`、`个人知识库软件哪个最好用`、（英）`personal knowledge base software` | 5 引擎交叉；市场 21.6 亿美元/2026、CAGR 30.3% | **中文唯一"高意图×可争"的簇，优先建页** |
| 类 NotebookLM | `notebooklm 替代 / 平替 / alternatives free`、`gemini notebook`（新名）、`notebooklm 国产替代 / 开源替代` | 品牌 24.5M/月、份额 60.8%；替代词占本簇 40% | **低量高意图，做承接页，不争 head** |
| 类 ima | `腾讯ima`、`ima知识库`、`ima 导出 / api / mcp` | MAU 1,300 万；46/139 是导航词 | **导航词别抢，打"导出/接口"缺口** |
| 文档问答 | `文档问答`、`论文 AI`、`文献 AI`、（英）`chat with pdf / ask pdf` | `pdf ai` 仅 1,900/月；`chat with pdf` CPC $0.76 | **流量大、词面脏，靠"引用可核对"差异取胜** |
| Talk to RAG | `rag知识库 是什么/搭建`、`mcp server`、`document qa` | rag 42K 美/335K 全球、KD 78；mcp server 46K | **开发者词，只服务 Agent 接入页** |
| 个人 AI 工作台 | （不抢）`个人工作台`、`ai workspace`、`second brain` | 4 引擎命中"UI/模板/页面"；AI workspace ≈3.2K/月 | **词义是后台看板，不是知识问答** |

---

## 1. 证据分级与已知局限

| 级别 | 证据类型 | 本次覆盖 | 可信度 |
|---|---|---|---|
| A | 第一方 API 可直接观测 | Apple App Store 评分数、GitHub star/search、Wikipedia pageviews | 高（可复现） |
| B | 第三方估算，有方法论 | Ahrefs 搜索量（经 Ethora 引用）、Brandwave 品牌搜索、Semrush 访问量（经 Aikiwi） | 中（估算，非实测） |
| C | 厂商自述 | 腾讯 ima 的 MAU/内容量、Google 的 30M 用户 | 中（有立场） |
| D | Autocomplete 实采 | 6 簇 924 个唯一词（簇内合计 937）、33 个种子、5 个引擎端点 | 中（证明表达与意图，不证明量） |
| E | 行业报告 | Frost & Sullivan + LeadLeo、TBRC | 中（付费报告摘要） |

**必须说清的三条局限**：

1. **拿不到 Keyword Planner / 百度指数原始导出**。所有"月搜索量"都是第三方估算，且多为美国市场。
2. **Autocomplete 有日间漂移**，且受种子影响。本次 33 个种子是刻意覆盖六簇的，不代表全品类词库。
3. **旧词库有种子偏差**：2026-08-29 的 982 词只以「AI 知识库 / MCP / RAG」为种子，因此 notebooklm 仅 2 条、ima 0 条、pdf 0 条、工作台 0 条。**不能用它证明这几簇没需求**，本次已重采。

---

## 2. 六簇逐一

### 2.1 个人 AI 工作台 —— 词义陷阱，不做主词

**实采**：156 个唯一词、50 个 ≥2 引擎、22 个 ≥3 引擎。四个引擎同时给出的最强化词是：

```
个人工作台页面 / 个人工作台设计 / 个人工作台ui / 个人工作台ui设计 / 个人工作台搭建 / 个人工作台提示词
ai工作台 / ai工作台模板 / ai工作台ui / ai工作台是什么软件 / ai工作台卸载
second brain ai / second brain ai tool / second brain ai agent / second brain ai obsidian
```

**判断**：中文「个人工作台」的搜索者要的是**后台/看板/低代码模板**（页面、UI、模板、提示词），不是知识问答。英文侧 `AI workspace` 由 Notion 在 2024-10 带火（ChatGPT Canvas、Perplexity Spaces 同月），第三方估算月搜索量约 **3.2K**（EarlyTerms，2026-08-09，标注为 Google Trends + 校准估算），属于**品类标签词而非需求词**。`second brain` 侧更活跃的是社区与自建（reddit/obsidian/github），不是购买意图。

**结论**：首页可以出现"工作台"作为解释性名词，**不作为标题词、不建独立页**。

---

### 2.2 类 NotebookLM / Gemini Notebook —— 品牌头部已被占据，但"替代"意图极强

**改名事实**：Google 于 **2026-07-15** 宣布 NotebookLM 更名为 **Gemini Notebook**（CNET、TNW、News18 同日报道），官方口径 3,000 万用户、60 万组织。英文维基条目已重定向到 `Gemini Notebook`（本次用 Wikipedia API 核实，2026-11-07）。

**品牌搜索量（Brandwave，2026-09，全球估算）**：

| 指标 | 数值 |
|---|---|
| NotebookLM 品牌搜索 | **24.5M/月**，11 个月 +77%（13.8M → 24.5M） |
| 占「AI research tools」搜索份额 | **60.8%**（第 1 / 7） |
| 占「AI PDF tools」份额 | **86.2%**（第 1 / 7） |
| 占「AI summarisation tools」份额 | **98.4%**（第 1 / 5） |
| 同期 Perplexity | 29.5M → 13.4M（−54.4%） |

**替代意图（本机实采）**：146 个唯一词里 **58 个**含"替代/平替/alternative/代替"（40%），是六簇中替代意图最集中的一簇：

```
notebooklm 替代品 [5 引擎] / notebooklm 替代 [4] / notebooklm 平替 [4] / notebooklm alternatives free [4]
notebooklm alternatives for studying [3]
notebooklm 国产替代 / notebooklm 国内替代 / notebooklm 开源替代 / notebooklm 香港替代
```

**同一簇还有 22 个下载/官网类词**（找官方而非替代）、**11 个开源/自建词**（`notebooklm open source`、`notebooklm github`）。

**竞争观察（第一方）**：App Store 美国区 `Gemini Notebook` 评分 **4.9 / 64,620 人**；GitHub 上以 notebooklm 为关键词的仓库 **12,361 个**，最高 star 的是第三方客户端 `teng-lin/notebooklm-py`（**20,150**）与 `MODSetter/SurfSense`（16,796）——**用户在为"没有官方 API/导出"自建工具**，这与 VOC 报告里"快给 NotebookLM 加个 API"一致。

**结论**：
- 品牌词（notebooklm / gemini notebook）只做**对比页与承接段落**，不去争 head。
- **"替代"是这一簇唯一可打的商业意图**，且必须同时覆盖旧名与新名、国产与开源两个修饰。
- `notebooklm alternative` 的绝对量并不大：第三方 SEO 文档估算全球非美市场仅 **2,160/月**（SurfSense 公开 SEO 计划，2026-11-02，低权威，仅作量级参考）——说明这是**低量高意图**词，适合承接页，不适合当增长主引擎。

---

### 2.3 类 ima（腾讯 AI 知识管家）—— 导航词为主，缺口在"导出/API"

**产品事实（腾讯自述）**：2026-03-17 首次公布 **MAU 1,300 万+**、知识库文件总量 **4.2 亿**；2026-10-29 披露已管理 **12 亿+ 知识内容**、20+ 领域 **5.2 亿** 知识共享、被 WorkBuddy/元宝调用 **2 亿+ 次**，自我定位"第二大脑"，开放形态含原生嵌入 / **MCP** / **Skill**。

**第一方**：App Store 中国区 `ima - 腾讯AI知识管家` 评分 **4.8 / 32,392 人**（同区 `WorkBuddy` 3.4/1,456、`语雀` 3.3/175、`flomo` 4.9/52,965 作对比）。

**实采**：139 个唯一词，**46 个**是官网/下载/登录类导航词（33%），**只有 5 个**是替代类：

```
腾讯ima / 腾讯ima知识库 / ima知识库 [3 引擎]
ima电脑版官网下载入口 / ima电脑版官网登录入口 / ima电脑版下载官网最新版 [3]
ima知识库 导出 / ima知识库批量下载助手 / ima知识库 api / ima知识库 mcp
ima notebooklm [3]
```

**判断**：ima 的品牌词几乎全是导航，硬抢没有意义；但 **"导出 / 批量下载 / api / mcp"** 这四类长尾词出现在 autocomplete 里，说明用户对**数据可携带与外部调用**有明确不满——这正是 Context OS 的差异点（导出、MCP、云端 API）。**"ima notebooklm"** 也被多引擎联想，说明用户在两者之间比价。

**结论**：`/compare/ima` 作为承接页保留；内容重点写"导出/接口/数据主权"，不写功能对轰。

---

### 2.4 个人知识库 / PKM —— 中文最强的商业簇

**实采**：165 个唯一词、56 个 ≥2 引擎、19 个 ≥3 引擎；意图分布里"个人/我的"占 **83/165**：

```
个人知识库软件 [5 引擎] / 个人知识库搭建 [5] / 个人知识库怎么建立 / 个人知识库软件哪个最好用
个人知识管理系统 [4] / 个人知识管理 [4] / 个人知识管理工具有哪些
ai知识库 / ai知识库是什么 / ai知识库怎么搭建 / 搭建本地ai知识库 / ai知识库十大排名
personal knowledge base software [4] / personal knowledge base template / personal knowledge base apps
```

**市场侧**：个人知识库 AI 市场 **16.5 亿美元（2025）→ 21.6 亿美元（2026），CAGR 30.3% → 2030 年 61.5 亿美元**（TBRC，经 GII 2026-03 发布）。中国企业级 AI 知识库已进入"Agentic 知识"阶段（Frost & Sullivan + LeadLeo，2026-10-22），定位从"文档检索工具"升级为"员工、Agent 与业务系统共同调用的知识基础设施"。

**英文侧陷阱**：`personal knowledge base` 在英文里被学术/身份词严重稀释（实采里同簇出现 `personal identity`、`personal knowledge based on individual experiences…`），干净的变体是 `personal knowledge base software / template / apps`；`PKM` 在英文被 `pkm airsoft` 污染，中文 `pkm` 则干净。PKM 概念本身很小：英文维基 `Personal knowledge management` 月浏览约 **5.6K**（Wikipedia API，2026-10）。

**结论**：这是中文侧**唯一同时具备商业意图与可争空间**的簇；英文侧要绕开 `personal knowledge base` 裸词，用 `personal knowledge base software` 一类限定词。

---

### 2.5 Talk to PDF —— 流量大、单价低、词面污染重

**市场（第三方估算，互相印证）**：

| 工具 | 月访问量 | 来源 |
|---|---|---|
| PDF Guru | 12M | Semrush via Aikiwi，2026-10-15 |
| PDFgear | 3.5M | 同上 |
| pdf.net | 1.8M | 同上 |
| ChatPDF | **1.0M–1.8M** | Aikiwi 2026-10 / Crustdata 2026-05（1.8M）/ Shipsite 2026-06（1.7M） |
| PDF.ai | 467K–1.38M | seektool / Shipsite |
| AskYourPDF | 152K–667K | seektool / Shipsite |
| ChatWithPDF | 262.6K | seektool |

注意：**访问量第一的是 PDF Guru（转换/编辑），不是问答工具**——"AI PDF"类目的大流量其实被"PDF 工具"吃掉。

**关键词面**：Shipsite 拆解（DataForSEO，2026-06）：`pdf ai` 月搜索 **1,900**、`chat with pdf` 的 CPC 仅 **$0.76**（对照 `research paper summarizer` 的 $7.70，学术段广告价值更高）。Brandwave 侧 ChatPDF 品牌搜索 **246K/月**，只占 AI PDF 工具搜索的 **0.87%**。

**中文词面**：实采 186 个唯一词，最干净的英文变体是 `chat with pdf`、`ask pdf`、`pdf ai reader`；中文侧**污染严重**：

- `pdf问答` 被书名占据：`段永平投资问答录pdf`、`民事审判实务问答pdf`、`海德堡要理问答pdf`、`建筑结构设计问答及分析第四版pdf`。
- `pdf ai` 被 `pdf aid`（美国援助机构）与 `pdf ai detector / checker`（AI 检测）占据。
- `和pdf聊天` 在 Google 中文无反查（0 条联想），说明中文用户不这么表达。

**结论**：不做 `pdf ai` 这种 head；中文侧用 **「文档问答」「论文 AI」「文献 AI」**，英文侧用 **`chat with pdf` / `ask pdf` / `chat with your pdf`**，并且要靠"引用可核对"与"免登录分享"做差异，而不是拼流量。

---

### 2.6 Talk to RAG / 文档问答 —— 开发者词 + 企业词，不是个人词

**搜索量（Ahrefs via Ethora，2026-08，美国）**：

| 词 | 美国/月 | 全球/月 | KD | CPC |
|---|---:|---:|---:|---:|
| rag | **42,000** | **335,000** | 78 | $1.5 |
| retrieval augmented generation | 3,300 | 23,000 | 85 | $2.5 |
| mcp server | **46,000** | 157,000 | 69 | $3.0 |
| model context protocol | 13,000 | 38,000 | 81 | $1.4 |
| vector database | 10,000 | 35,000 | 51 | $3.0 |
| enterprise ai chatbot | 600 | 1,100 | 5 | $9.0 |
| self hosted ai | 500 | 1,300 | 5 | $2.5 |

三年趋势（同源）：`mcp server` 自 2023-01 增长 **12,623 倍**、`ai agents` **736 倍**、`rag` **1.7 倍**（23,399 → 40,631）。

**中文侧**：实采 145 个唯一词，`rag知识库` 系列（是什么/搭建/构建/项目）与 **`企业知识库问答`**（含"系统/java/助手/agent"）是主体；`document qa`、`chat with your documents` 在英文侧干净且技术向。

**生态（第一方，2026-11-07）**：GitHub 搜索 `rag` 相关仓库 **601,309** 个；头部 `langgenius/dify` **160,583** star、`open-webui/open-webui` **157,962**、`infiniflow/ragflow` **93,704**、`Mintplex-Labs/anything-llm` **68,017**；`chat with your documents` 相关 **950** 个仓库，头部 `Cinnamon/kotaemon` **25,871**。

**结论**：`rag` / `mcp server` 是**开发者与企业**的高强度词，KD 高、竞争是框架与云厂商；个人用户不会搜 RAG。Context OS 的 RAG 相关内容只对 **Agent 接入页**负责，不拿来做个人获客主词。

---

## 3. 热词总表（按可操作性排序）

> "证据"列：A=第一方 API；B=第三方估算；C=厂商自述；D=autocomplete 实采；E=行业报告。

| # | 词 | 语言 | 证据 | 强度 | 意图 | 建议 |
|---|---|---|---|---|---|---|
| 1 | 个人知识库软件 / 个人知识库 哪个好用 | zh | D(5 引擎) + E | 高 | 商业 | **建页** |
| 2 | 个人知识库搭建 / 怎么建立 | zh | D(5 引擎) | 高 | 行动 | **建页/段落** |
| 3 | notebooklm 替代 / 平替 | zh/en | D(4–5 引擎) + B(2,160/月非美) | 中 | 商业 | **建页**（承接） |
| 4 | gemini notebook / notebooklm 改名后词 | en/zh | A(维基重定向) + B(24.5M 品牌) | 高 | 导航+商业 | **同页覆盖** |
| 5 | 文档问答 / 向文档提问 | zh | D + GitHub 生态 | 中 | 信息 | **建页**（功能页） |
| 6 | 论文 AI / 文献 AI | zh | D(3 引擎) + B(CPC $7.7) | 中 | 信息+商业 | **建页** |
| 7 | chat with pdf / ask pdf / chat with your pdf | en | D(4 引擎) + B(红海) | 高 | 信息+商业 | **承接页**，不做 head |
| 8 | ai 知识库 / AI知识库搭建 | zh | D(5 引擎) + C(ima 占位) | 高 | 信息+行动 | **首页+段落** |
| 9 | rag知识库 是什么/搭建 | zh | D(4 引擎) + B(rag 42K US) | 高 | 信息 | **Agent 文档** |
| 10 | mcp server / model context protocol | en | B(46K US) | 高 | 信息 | **既有页强化** |
| 11 | enterprise ai chatbot / 企业知识库问答 | en/zh | B(600 US) + D | 中 | 商业(企业) | **不做**（B 端错位） |
| 12 | 个人工作台 / ai workspace | zh/en | D(UI 语义) + B(3.2K) | 低 | 错位 | **不做主词** |
| 13 | talk to your data / chat with your data | en | D(BI 语义) | 低 | 错位 | **不做** |
| 14 | pdf ai / pdf问答 | en/zh | B(1,900 US) + D(污染) | 高量低质 | 错位 | **不做 head** |

---

## 4. 词义陷阱清单（本次实采直接证据）

| 词 | 实际搜的是什么 | 证据 |
|---|---|---|
| 个人工作台 | 后台/看板/模板/UI | "个人工作台ui设计""ai工作台模板""ai工作台卸载" 4 引擎 |
| pdf问答 | 书名 | "段永平投资问答录pdf""民事审判实务问答pdf" |
| pdf ai | pdf aid（机构）+ AI 检测 | "pdfaid""pdf ai detector""pdf ai checker" |
| talk to your data | BI / 数仓 | "talk to your database""snowflake""power bi" |
| chat with your data | 微软解决方案 | "chat with your data in a day microsoft" |
| knowledge base (en) | 客服帮助中心 | 英文侧与 Intercom/Zendesk 共用词面 |
| pkm (en) | 生存游戏装备 | "pkm airsoft" |
| personal knowledge base (en) | 学术/身份概念 | "personal identity""personal knowledge based on individual experiences…" |
| notebooklm | 仍指产品，但**已改名** | 维基条目重定向到 Gemini Notebook |

---

## 5. 优先级矩阵（对 Context OS 而言）

| 象限 | 词簇 | 动作 |
|---|---|---|
| **高意图 × 可争** | 中文个人知识库（软件/搭建/哪个好用）；notebooklm/gemini notebook 替代 | 建 2 个页：`/scenarios/pdf-qa` 之外的「个人知识库」承接页 + `/compare/notebooklm` 深化（双名覆盖） |
| **高意图 × 难争** | chat with pdf / ask pdf；ai 知识库 | 只做承接与差异（引用可核对、免登录分享），不拼 head |
| **低意图 × 有价值** | rag知识库、mcp server、document qa | 并入 Agent 接入文档，不单独立页 |
| **高量 × 错位** | pdf ai、个人工作台、talk to your data | 不碰；出现也只作解释性段落 |

**与当前页面映射的差异**（相对原计划 §4.3）：

- 原计划把 `PDF AI / chat with PDF` 作为 `/scenarios/pdf-qa` 的主查询——**数据支持它流量大，但词面污染重、CPC 低**，建议该页主查询改为 **「文档问答 / 论文 AI」**，`chat with pdf` 只作英文承接。
- 原计划没有单独的个人知识库页——**中文侧这是唯一"高意图 × 可争"的簇**，建议新增一个承接页（可挂在 `/scenarios` 下或新建 `/personal-knowledge-base`）。
- 原计划把 `MCP knowledge base / RAG API` 交给既有页——数据支持，**RAG 的 KD 78 不适合新站硬碰**。

---

## 6. 待核验

1. **搜索量缺中美之外的分布**：Brandwave 只有全球估算，Aikiwi/Semrush 只有访问量。中文侧没有任何可引用的月搜索量，需 5118/百度指数导出。
2. **NotebookLM 改名后的词量迁移**：品牌搜索仍在涨（+77%），但不知道 "gemini notebook" 独立搜索量占比；需 Google Trends 对照。
3. **ima 的搜索份额**：腾讯未公布搜索侧数据，只能从 App Store 排名与 MAU 推断。
4. **`notebooklm alternative` 的 2,160/月** 来自竞品公开 SEO 文档，需要 Ahrefs/Semrush 直查复核。
5. **中文「个人知识库」的竞争强度**：需要看该词 SERP 前 10 是产品页、榜单页还是知乎问答，本次未做 SERP 抓取（环境搜索受限）。

---

## 来源

- NotebookLM 改名：CNET <https://www.cnet.com/tech/services-and-software/google-renames-notebooklm-to-gemini-notebook/>（2026-07-15）；TNW <https://thenextweb.com/news/google-notebooklm-gemini-notebook-rebrand>（2026-07-16）
- 品牌搜索份额：Brandwave <https://gobrandwave.com/demand/global-en/brands/notebooklm>（2026-09 数据，访问 2026-11-07）
- ChatPDF vs NotebookLM：Brandwave <https://gobrandwave.com/demand/global-en/compare/chatpdf-vs-notebooklm>
- Rag / MCP 搜索量与趋势：Ethora（Ahrefs Keywords Explorer，2026-08）<https://ethora.com/research/state-of-conversational-ai-2026-q3/data/search-demand-2026.html>
- ChatPDF 拆解（pdf ai 1,900/月、CPC）：Shipsite <https://shipsite.ai/radar/109-chatpdf>（2026-06-30）
- ChatPDF 访问量：Crustdata <https://profiles.crustdata.com/company/chatpdf>（2026-05）
- PDF 工具访问量排名（Semrush via Aikiwi）：<https://aikiwi.com/fr/classement/ia/?categorie=texte&sous=pdf&tri=visites>（2026-10-15）
- 同类工具流量对比：seektool <https://seektool.ai/cn/ai/chatpdf-com/alternatives>
- ima MAU 1,300 万：36氪 <https://www.36kr.com/newsflashes/3728324231478404>（2026-03-18）
- ima 12 亿知识内容：极客公园 <https://www.geekpark.net/news/373155>（2026-10-29）
- 个人知识库 AI 市场规模：TBRC via GII <https://www.gii.tw/report/tbrc1982704-personal-knowledge-base-artificial-intelligence-ai.html>（2026-03）
- 中国企业级 AI 知识库报告：Frost & Sullivan + LeadLeo <https://www.frostchina.com/content/insight/detail/6adaf1d49121551301db9f70>（2026-10-22）
- 英文维基条目重定向：Wikipedia API（2026-11-07 实查，`NotebookLM` → `Gemini Notebook`）
- App Store 评分：Apple iTunes Search API（2026-11-07 实查，country=cn/us）
- GitHub star / 搜索量：GitHub REST API（2026-11-07 实查）
- PKM 维基浏览：Wikimedia Pageviews API（2026-10）
- 旧词库：`/home/chuan/contextlm-marketing/docs/2026-08-29-keyword-research.md`（982 词，三引擎）
- VOC：`docs/plans/geo-seo-briefs/voc-report-2026-10-15.md`
- 流量快照：`docs/research/2026-09-04-product-site-traffic-snapshot.md`
