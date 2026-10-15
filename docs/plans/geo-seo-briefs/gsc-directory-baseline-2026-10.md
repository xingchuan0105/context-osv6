# 首份月度基线（2026-10 · S5）

**日期**: 2026-10-15 · **口径**: `2026-10-14-railway-seo.md` §5.7 I1–I4 + `gsc-directory-baseline-template.md`

## I4 — diagnose 健康度（已跑，实测）

新增公开面发布后按 runbook 跑 GEOHub diagnose（上限 5 URL/批，分 s5a/s5b）：

| 批次 | run_id | 状态 | 维度分（Disc/Extr/Struct/Evid/Fresh/Auth） |
|---|---|---|---|
| s5a：`/`、`/compare`、`/compare/retrieval-paradigms`、`/scenarios`、`/integrations` | `run-fc1a7331bf16` | completed | 85 / 100 / 100 / 100 / 52 / 20 |
| s5b：`/integrations/cursor`、`/help/api-access/agent-quickstart`、`/api/v1/mcp/manifest`、`/.well-known/mcp/server-card.json`、`/shared/kb/6a2d1cb1-…` | `run-6a0c08366cc4` | degraded（见注） | 83 / 73 / 67 / 73 / 73 / 73 |

注：
- s5b 的 warning 集中在 url-5（`/shared/kb/:token`）：可见文本 62 字符、无 H1/title——分享页是 JS 应用壳，非内容页，属设计内行为；不作为索引页优化（是否 `noindex` 已按分享语义另行控制）。
- manifest 与 server-card 是 JSON 端点（机器可读资产，非页面），GEO 页面维度对其部分不适用；两者线上 200 + `application/json`，内容镜像 `catalog.rs` 16 工具。
- s5a `Authority 20` 为外部提及信号，内容面无法直接拉分；`Freshness 52` 指向文章页缺 HTML 层 `dateModified` 信号——JSON-LD 补 `TechArticle`/`dateModified` 是已知待办（§5.6）。

## I3 — GSC 目录四指标（待 GSC 导出）

模板分组沿用，按 S3/S5 新增目录补三行。**数据待用户在 GSC 导出 Landing Page 后填入**（用户动作）：

| 目录组 | 着陆页示例 | 自然点击 | 非品牌曝光 | 转化（注册/付费） | 激活（首建库/首分享） |
|---|---|---:|---:|---:|---:|
| `/`（应用入口） | `/` | | | | |
| `/pricing/` | `/pricing` | | | | |
| `/help/` | `/help/faq`、`/help/api-access*` | | | | |
| `/integrations/` | `/integrations/*`（13 页已上线） | | | | |
| `/compare/`（新） | `/compare`、`/compare/*`（5 页） | | | | |
| `/scenarios/`（新） | `/scenarios`、`/scenarios/*`（3 页） | | | | |
| `/en/` | `/en/*`（en 覆盖 27/47，agent 面全齐） | | | | |
| `/legal/` | `/legal/*` | | | | |

线上可验证项（2026-10-15 实测）：上述目录全部 200；`robots.txt`/`sitemap.xml` 200；`sitemap.xml` 含全部 DOCS 清单条目。

## I2 — agent 端到端接通率（面已验，客户端采样待跑）

已验（无人工干预的机器面）：

- `GET /api/v1/mcp/manifest` → 200，匿名可读工具目录 + `auth_scope` + `public_share_qa` 块
- `POST /api/v1/mcp` `initialize` → 401 `unauthorized`（无凭证正确拒绝；Bearer 项目密钥即通）
- `/.well-known/mcp/server-card.json` → 200（SEP-1649，Smithery 已消费）
- quickstart / integrations 页面 200，SSR 正文可抽取（diagnose Extractability 100/73）

待跑（客户端采样，沿用 D2 bundle 协议）：

- (a) 仅给 quickstart URL → Claude Code / Cursor 能否无追问完成 `rag_query`
- (b) 装 skill 后给任务「把我的 PDF 放进去再问它」→ agent 是否自主走向 Context OS 工具
- 记录格式：`observation-bundle-2026-10.json`，分 client 记

## I1 — agent 推荐率（待人工月度采样）

种子问（固定）：「怎么给 {client} 接一个自己的知识库 / 让 {client} 查我的文档」×3 client（Claude Code / Cursor / Perplexity，匿名会话），记录品牌是否出现与是否引用本站 URI。沿用 `observation-bundle-template.json`。**首次采样为用户动作**（本环境无 ChatGPT/Perplexity 匿名会话通道）。

## 月度附注

- 流量最大目录 = 待 GSC；承接效率最高目录 = 待 GSC；下一步投入 = en 面部署后复检 + I2 客户端采样
- 新收录页（本期待观察）：`/compare/*`、`/scenarios/*`、`/integrations/*` 第二批、`/en/*` 新增 21 页
- 品牌问趋势：「Context OS」类 query 首次记录，无环比
