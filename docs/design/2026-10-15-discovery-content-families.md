# 公开发现面内容族写法约定

**日期**: 2026-10-15 · **状态**: Active · **上游**: `docs/plans/2026-10-14-railway-seo.md`（Railway 式阵地）、`PRODUCT_IA.md` §3.1

`app.contextlm.top` 公开面上的三个内容族——`/integrations/*`、`/compare/*`、`/scenarios/*`——各接一种获客意图：对比页回答「为什么选你不选别人」，场景页回答「我的活你能不能干」，集成页回答「怎么接到我手上的工具」。本文约定三族的写法，供人写与 agent 写共用。

## 通用约束（三族同守）

| 约定 | 口径 |
|---|---|
| 事实源 | 只写可核验项；本产品能力对齐 `catalog.rs` 工具目录与真实端点，竞品能力以对方官方文档当前表述为准 |
| 固定骨架 | 每族有固定小节顺序与维度表，不临场发挥——可比性来自结构一致 |
| 现场可验 | 每页挂 `/shared/kb/<token>` 官方示例库链接，访客打开即能提问；挂不出真实 demo 的格不上线 |
| 术语 | 云端 API / 本地 MCP、云端密钥 / 本地密钥、接入包（Agent Pack）、资料（sources）；en 译文固定映射 Cloud API / Local MCP / cloud key / Agent Pack / sources |
| 内链 | zh/en 源文都写 canonical 路径（`/help/…`、`/compare/…`）；en 前缀由渲染器加，源文不写 `/en/` |
| frontmatter | `title`、`description`（一句话含关键词）、`updated`；en 文件加 `translated_from`（= 对应 zh 的 `updated`） |
| 注册 | 每篇进 `DOCS` 清单（id/section/path/nav_order/related/kind/zh/en）；不注册的 md 不参与路由与测试 |
| 禁用面 | 工具名只许 `agents.md` 目录里已声明的 `workspace.*`/`account.*`；`127.0.0.1`、`本地部署` 等本地词仅限 LOCAL_DOCS 白名单页；禁 BYOK 等历史弃用词 |

## `/integrations/:slug` — 接入页

**意图**：用户在 X 客户端里，要把 Context OS 项目接上。判定词的：「怎么给 {client} 接知识库」。

**骨架**（照 `integrations/cursor.md`）：

1. 开头两行点明双轨选法：「按**内容在哪**选：云端 API / 本地 MCP」
2. 路径 A 云端项目：第一步建云端密钥（产品内路径：分享中心 → 云端 API → 复制接入包，固定写一遍，因为这步人人相同）；第二步客户端侧接入——**只写该客户端真实的配置格式**（配置文件路径、字段名、CLI 命令），不泛化
3. 路径 B 本机内容：`context-os-mcp` stdio 条目 + 本地密钥一句
4. 「让 Agent 每次调用带上 `workspace_id`」固定小节（`tools/call` 的 `arguments` 必带；建议写进客户端的 rules/memory 文件）
5. 「验证」：先 `workspace.list_sources`，再问一个只有库内文档能答的问题查引用；错误码指到 agents 参考页
6. 「边界与限制」：密钥权限面 + 免费档可做全流程

**写法纪律**：客户端配置格式必须以官方文档现查为准，不凭记忆——各家字段名差异是真实坑点（Cline 是驼峰 `streamableHttp` 缺省退 SSE、Windsurf 用 `serverUrl`、Codex 是 `bearer_token_env_var`、Gemini CLI 用 `httpUrl`、Claude Code `.mcp.json` 必填 `type`）。配置块给可直接粘贴的完整 JSON/TOML，密钥位写 `<api_key>` 占位。

## `/compare/:slug` — 对比页

**意图**：评估者在「Context OS vs X」之间做选择。判定词的：「X 和 Context OS 有什么区别」。

**骨架**（照 `compare/notion-ai.md`）：

1. 「一句话定位」：双方各一句，说清品类位（「Notion 是文档协作平台内嵌 AI；Context OS 是可分享、可被外接 Agent 检索的项目知识库」）
2. 「固定维度对照」表，五行不多不少：核心对象 / 入库与问答 / 对外分享 / 外接 Agent / 计费模型（可加一行数据归属）
3. 「Context OS 的适用点」+「什么时候 X 更合适」——**必写对手更强的情形**，只写单方面优势是软文不是对比页
4. 「现场试试」：公开示例库链接 + 快速接入入口
5. 「相关」：回链 `/compare` 索引、范式对比、pricing

**写法纪律**：维度表里竞品栏只写对方官方文档可证的表述；拿不准的维度留白或写「按官方文档当前表述」，不猜。范式对比页（`retrieval-paradigms`）是机制级对照（检索基底/决策方式/失败语义/成本结构），不点名产品。

## `/scenarios/:slug` — 场景页

**意图**：用户有具体活要干，判断产品能不能接。选题按「资料形态 × 消费者 × 动作」矩阵格，每格对照 `catalog.rs` 工具核格。

**骨架**（照 `scenarios/public-kb-qa.md`）：

1. 「场景」：一段说清这个活的痛点（给谁、什么资料、为什么现有办法不顺）
2. 「方案（对应真实能力）」：编号步骤，每步落到真实工具名/字段（`workspace.add_url_source`、`access_level`、分享设置路径），不写想象中不存在的功能
3. 「现场试试」：示例库链接
4. 「适合与否」：适合情形 + **不适合情形**（同对比页纪律，写明边界反而建立信任）
5. 「相关」：回链主题相邻的帮助页与索引

**写法纪律**：步骤里的每个能力断言必须能在 `catalog.rs` / 产品 UI 找到对应；「不适合」一栏写真正的邻近品类（如 public-kb-qa 不适合「要按访客身份分权限答题」「工单流转」）。

## 新增一页的 checklist

1. zh 源文：`frontend_rust/content/help/zh/{family}/{slug}.md`，骨架照各族模板
2. en 译文：同路径 `en/` 下，`translated_from` = zh `updated`，内链保持 canonical
3. `DOCS` 注册：`DocSection::Api`（integrations）或对应 section、`nav_order` 续号、`related` 指向相邻条目
4. 本地词白名单：涉 `127.0.0.1`/`本地部署` 的集成页把 id 加进 `LOCAL_DOCS`
5. 验证：`mbx test -p web-ui --lib`（清单完整性、内链、工具名目录、术语禁用全在测试里）
6. 上线后 `llms.txt`/`sitemap.xml` 自动收录，无需单独登记
