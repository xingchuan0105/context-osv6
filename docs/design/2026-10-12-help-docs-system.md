# 2026-10-12 帮助文档系统重构设计（v1 · 已确认，待开发）

依据用户 2026-10-12 指示：检查帮助文档在产品定位与用户旅程下的跳转衔接、页面布局与按钮逻辑、中英文文字的存放与编辑方式；参考 Command Code 文档站。本文记录现状审计（§2）、外部依据（§3）、四项裁决（§4）与目标设计（§5–§8），按 §9 分期实施。

- `PRODUCT_IA.md` 已同步：文首「2026-10-12 帮助文档系统重构」修订条，及 §3.1、§4、§5、§6、§7 相关条目。
- 内容模型决策见 [ADR-0014](../adr/0014-help-docs-as-code.md)。
- **开发须等用户下达执行指令。**

证据：

- 参考：`E:\OneDrive\桌面\ScreenShot_2026-10-12_184510_904.png`（Command Code 文档站：左侧搜索与分区导航、顶部栏目、正文与「Copy Page」、右侧 On this page）。
- 现状：本地 `:3200`，桌面 1440 与手机 390 各一轮，覆盖 12 条帮助相关路由（截图为临时产物，未入库）；线上 `app.contextlm.top` 的 `/llms.txt`、`/robots.txt`、`/sitemap.xml` 以只读 GET 核对。

---

## 1. 范围

| 纳入 | 不纳入 |
|---|---|
| `/help`、`/help/*`、`/integrations*`、`/en/help/*` 的外壳、导航、版式与内容 | 法律条款正文（需法务口径修订，§12-R5 只登记问题） |
| 帮助入口：用户菜单帮助 flyout、设置「帮助」、营销页头与页脚、产品地图 | 营销首页、定价页的版式 |
| 帮助内容的存放、多语言流程、机器可读产物（`.md`、`llms.txt`） | 产品地图弹窗内部内容（只调整其指向） |

## 2. 现状审计

### 2.1 路由、外壳与内容来源

| 路由 | 外壳 | 内容来源 | 英文 |
|---|---|---|---|
| `/help` | 应用壳（聊天左栏） | `help_page.rs` 卡片表 + `messages.json` | 随界面偏好切换；无 `/en` 路由 |
| `/help/write` | 应用壳 | `messages.json`，长文切为句子级词条（`helpWrite.s1l1`…） | 同上 |
| `/help/release-notes` | 应用壳 | `release_notes_page.rs` 的 `RELEASE_NOTES` | 同上 |
| `/help/faq`、`/help/compare`、`/help/api-access` | 营销页头 | `public_content.rs` 常量结构体（中英各一份） | `/en/help/*` |
| `/help/api-access/agents` | 营销页头 | `assets/docs/api-access-for-agents.md`（英文） | 中英路由同一英文正文 |
| `/integrations`、`/integrations/{mcp,cursor,claude-desktop}` | 营销页头 | `public_content.rs` 的 `IntegrationDoc`（仅中文） | 无；页头 EN 切换 404 |
| `/legal/*` | 法律壳 | `assets/legal/**/*.md` | `/en/legal/*` |

路径约定：组件省略前缀 `frontend_rust/crates/web-ui/src/components/`，样式省略 `frontend_rust/assets/style/`；`assets/…` 相对 `frontend_rust/`，`deploy/…` 相对仓库根。

### 2.2 跳转衔接与信息架构

| # | 问题 | 证据 |
|---|---|---|
| F1 | **三套外壳割裂。** 帮助中心（应用壳）进入 FAQ（营销页头）即换壳，左栏消失。营销页头只有「定价 · MCP 接入 · 法律」，无「帮助」；FAQ、选型对比页没有返回帮助中心的链接，只能用浏览器返回。法律页把站点页头嵌进 768px 正文容器，页头宽度与其他公开页不一致，且站点 `<header>` 落在 `<main>` 内 | `shell/public_site_header.rs:45-78`；`legal/legal_pages.rs:53, 293-297` |
| F2 | **以按钮行代替导航。** 各页顶部 3–5 枚胶囊按钮，组合各不相同（FAQ：选型对比/API 接入/定价；API 访问：返回帮助中心/Agent 文档/FAQ/选型对比/集成；Agent 页：Human guide/FAQ/Compare/Integrations/Help）；文末「证据与进一步阅读」再列一遍；API 访问页「打开 Agent API 文档」出现两次 | `help/help_faq_page.rs:50-85`；`help/help_api_access_page.rs:47-78` |
| F3 | **分组按页面来源而非用户任务。** 「项目与资料」卡片指向 `/chat`（不是文档）；「套餐与钱包充值」指向销售页；「选型对比」归在「接入与集成」 | `help/help_page.rs:58-117` |
| F4 | **核心旅程无文档**（见下表） | — |
| F5 | **重复与命名漂移。** MCP 接入在 `/integrations/mcp`、`/help/api-access`、`/help/api-access/agents` 与 FAQ 三条中各写一遍，细节不一致；FAQ 卡片写「账号、项目、资料与分享」，正文无账号问题；「更新日志」（卡片）与「发行说明」（菜单、页名）并存；「API 接入」与「API 访问」并存 | `messages.json` 的 `help.faqDesc`、`help.releaseTitle` |
| F6 | **与 ADR-0013、ADR-0012 和术语表冲突。** `public_content.rs` 有 24 行本地客户端、`127.0.0.1:18080`、`context-os-mcp`、stdio 叙事（集成三页的「方式 A」、API 访问页步骤、英文 FAQ "The client … always free"）；Agent 文档保留 "Local desktop client" 段；FAQ 余额条目仍写「向量检索」「向量模型」（ADR-0012：无 embedding，jev + llm 两项计费）；中文正文夹英文界面名「Share → API Access」「Copy full agent pack」 | `help/public_content.rs:100, 287-294, 374, 380, 388, 423-425, 466-479, 537-579, 697, 822-826`；`assets/docs/api-access-for-agents.md:15, 25, 51-79` |
| F7 | **机器可读入口失控。** 线上 `/llms.txt` 由 nginx `location = /llms.txt` 内联返回一份旧文本，仍列已下线的桌面客户端、BYOK、「会员」「可本地部署」，并覆盖应用自带路由——提交 `3b104090` 对 `assets/site/llms.txt` 的修改在线上不生效。线上 `sitemap.xml` 仍列 `/desktop`、`/en/desktop`，`robots.txt` 仍有 `/activate`，二者来源不在仓库内。B4 验收项「sitemap 与 llms.txt 不含桌面条目」线上未达成 | `deploy/nginx/app-contextlm.conf:38-73` |
| F8 | **语言路由断裂。** 集成页 EN 切换跳到 `/en/integrations/*`，返回 404；英文 FAQ 的按钮与证据链接全部指向中文路由；`/help/api-access/agents` 中文路由显示英文正文和英文按钮；`/help`、`/help/write`、发行说明无 `/en` | `help/help_faq_page.rs:50-85`；`help/help_agent_api_page.rs:44-52` |
| F9 | **入口与检索不足。** 帮助中心搜索只过滤 9 张卡片的标题与描述，不检索正文；公开页无搜索；Cmd/Ctrl+K 只含项目与会话；产品界面无就地帮助（上传、分享计费、用量、拦截提示）。拓扑设计要求公开页登录态显示「← 回到 {label}」，B5 规定公开页头含「帮助」并在 ≤768px 收为菜单，均未落地 | `help/help_page.rs:127-136`；[overhaul plan](../plans/2026-09-29-frontend-ia-ux-overhaul-plan.md) B5 |

旅程覆盖（PRODUCT_IA §1 Jobs）：

| 旅程 | 现有帮助内容 |
|---|---|
| J0 个人快速对话、当轮附件 | 无 |
| J1 项目持久知识库 | 一张卡片（指向 `/chat`）+ 写作建议页 |
| J3 余额与模型调用 | FAQ 两条 |
| J4 对外分享 / J5 分享数据 | FAQ 一条 / 无 |
| J6 升级可分享名额 | FAQ 一条 |
| J8 账户与安全 | 无 |
| 故障排查 | 无 |
| MCP / API 接入 | 4 个页面 + FAQ 3 条（互相重复） |

### 2.3 版式、元素与按钮

| # | 问题 | 证据 |
|---|---|---|
| L1 | 缺少文档页骨架：分区导航、面包屑、本页目录、上一篇/下一篇均无；只有法律页有目录 | 截图 |
| L2 | 底色三层：白色页面上一条 1120px 灰带（`.public-layout .pub-shell` + `--cos-bg-secondary`），灰带内再放白色卡片 | `settings.css:18`；`public.css:196-200, 263-271` |
| L3 | 正文装进卡片：整篇文章一个边框盒；`/help/write` 每节一张卡，读感接近仪表盘 | `public.css:164-172` |
| L4 | 版心不一：48rem（多数页）、64rem（API 访问）、法律页页头 768px | `public.css:202-212` |
| L5 | 页首堆叠：眉题 + H1 +「页面说明更新日期」+「说明基于本站公开能力…（来源：…）」——GEO 依据句暴露给读者 | `help/public_common.rs:33-46` |
| L6 | 应用壳页：顶栏标题与 H1 重复；写作建议、发行说明两条返回链接（「← 回到 聊天」「← 返回帮助中心」）上下叠放 | `help/help_write_page.rs:13-16`；`help/release_notes_page.rs:237-241` |
| L7 | 按钮逻辑：跳转与动作同用按钮样式并排；集成页 md 与 sm 两种尺寸同排、底边不齐；集成页代码块无复制按钮（Agent 文档有） | `integrations/integration_doc_page.rs:81-94, 146-153` |
| L8 | 缺常规元素：统一的「最后更新」、复制页面（仅集成页有）、「这篇有帮助吗」、相关文档、提示框 | — |
| L9 | 移动端：营销页头折成两行约 100px；正文被页面内边距与卡片内边距压缩两次；顶部按钮折 2–3 行 | 截图 |
| L10 | `.pub-shell { min-height: 100vh }` 叠加 52px 页头，短页也出现滚动条 | `public.css:196-200` |

### 2.4 内容存放与多语言

| 存放方式 | 用于 | 问题 |
|---|---|---|
| `messages.json` 句子级词条（帮助相关约 104 条） | 帮助中心卡片、写作建议、产品地图 | 长文拆成句子，翻译丢失上下文；增删一句要改组件结构 |
| Rust 常量结构体，中英两份 | FAQ、选型对比、API 访问 | 字段即版式（`button_compare`、`evidence_prefix`…），新增一条 FAQ 要改 Rust；中英两份无对应校验 |
| Rust 常量结构体，仅中文 | 集成三页 | 无英文；另需 `doc_to_markdown` 序列化器维护 `.md` 版本 |
| Markdown 文件（`include_str!`） | Agent API 文档、法律 | 方式正确；Agent 文档仅英文 |
| Rust 常量 | 发行说明 | 受 AGENTS.md 发行说明纪律约束，本次不迁移 |
| 组件内硬编码 | SEO 标题与描述（`match` 分支）、Agent 页英文按钮 | 文案散落，不进任何清单 |

后果：全部在编译期写入；改一个错字需要改 Rust、重编 WASM、发版；中英漂移无法发现；文章缺少统一元数据（更新日期、类型、相关文章）。

## 3. 外部依据

| 来源 | 采纳要点 |
|---|---|
| [Diátaxis](https://diataxis.fr/) | 文档分四类：教程（学习）、操作指南（完成目标）、参考（查事实）、概念说明（理解原因）；每篇只承担一类目的 |
| [NN/g 启发式 #10](https://www.nngroup.com/articles/help-and-documentation/) | 帮助须可搜索、面向任务、给出具体步骤、篇幅克制；尽量在使用情境中提供；排障类内容要完整，不只给概述 |
| [Primer 导航模式](https://primer-docs-preview.github.com/product/ui-patterns/navigation/)、[docmd 布局分区](https://docs.docmd.io/configuration/layout-ui/) | 顶部跨域栏目 + 左侧分区导航（不超过 2–3 层）+ 正文 + 右侧本页目录；子页可回到父级（面包屑）；每个标题有锚点，URL 即状态 |
| [Intercom 帮助中心](https://www.intercom.com/help/en/articles/7234211-optimize-your-help-center-collections) | 按用户任务或问题主题分组；搜索命中权重为标题 > 描述 > 正文；描述约 140 字符以内 |
| [Docusaurus i18n](https://docusaurus.io/docs/i18n/introduction) | Markdown 整篇翻译以保留上下文；界面文字走词条文件；译文与原文同名同路径对应 |
| [Starlight i18n](https://starlight.astro.build/guides/i18n/) | 缺译页面回退默认语言并提示「尚未翻译」；回退页不进 hreflang 与 sitemap |
| 参考截图（Command Code）、Mintlify | 每页「复制页面」（Markdown）+ `llms.txt` 索引 |

## 4. 已确认裁决（2026-10-12）

用户在评审后回复「落成文档」，未对推荐项提出异议；以下四项按推荐项确认。如需改动，在本节修订并同步 PRODUCT_IA。

| # | 议题 | 裁决 | 理由 |
|---|---|---|---|
| D1 | 内容编辑模型 | 仓库内 Markdown（docs-as-code）；后台编辑留作升级路径 | 见 ADR-0014 |
| D2 | `/help` 可索引性 | 公开、可索引，取代 PRODUCT_IA「`/help` noindex 不进 sitemap」 | 帮助内容不含私有数据，属 GEO 资产 |
| D3 | 登录态外壳 | 统一帮助壳，不保留聊天左栏；右上「← 回到 {label}」 | SSR 不知登录态（凭据在 localStorage），双布局会在水合时跳变；阅读帮助是专注任务 |
| D4 | `llms.txt` | 由 web-server 按清单生成；删除 nginx 内联副本与 `assets/site/llms.txt` | 单一来源，消除 F7 |

## 5. 信息架构

### 5.1 帮助壳

适用路由：`/help`、`/help/*`、`/integrations`、`/integrations/*`，及对应 `/en/*`。登录与匿名同一布局；SSR 首帧渲染匿名态右上角，水合后替换（沿用 `BackToContext` 的做法）。

```
┌ ◉ Context OS 帮助中心   [搜索文档…   Ctrl K]           中文 / EN   ← 回到 {label} ┐
├──────────────┬────────────────────────────────────────┬──────────────────────┤
│ 开始使用      │ 帮助中心 / 项目与资料                    │ 本页目录               │
│ 对话          │ 上传资料                    [复制页面 ▾] │  支持的格式            │
│ ▾ 项目与资料  │ 把文件或网页加入项目，供该项目的对话检索。 │  大小与数量上限         │
│   创建与管理  │ 最后更新 2026-10-12                      │  处理状态              │
│   上传资料 ●  │ ──────────────────────────────         │  处理失败怎么办         │
│   …           │ ## 支持的格式                            │                      │
│ 分享          │ …（正文不装卡片）                         │                      │
│ 接入与 API    │ ← 上一篇：创建与管理项目   下一篇：笔记 →   │                      │
│ 套餐与计费    │ 这篇文档有帮助吗？ [有帮助] [没帮助]        │                      │
│ 账户与安全 …  │ 相关文档：引用与来源预览 · 用量与费用        │                      │
└──────────────┴────────────────────────────────────────┴──────────────────────┘
```

- 顶栏：品牌图形 +「帮助中心」（链 `/help`）；搜索框（Ctrl/⌘ K 聚焦）；语言切换（指向同一文章的另一语言路由）；右侧登录态「← 回到 {最近上下文}」，匿名态「登录」「进入应用」。
- 左栏：帮助导航。分区可折叠，当前分区默认展开，当前文章高亮；只列帮助文章，不列项目与会话（不构成 PRODUCT_IA 反模式 1）。
- 右栏：本页目录（h2/h3），滚动时高亮当前节。
- 页脚：一行版权与法律链接，不重复全站页脚。

### 5.2 文章页结构

1. 面包屑：帮助中心 / {分区} / {文章}
2. H1，右侧「复制页面 ▾」（复制 Markdown · 查看 .md）
3. 导语（frontmatter `description`）
4. 元信息：最后更新 {updated}；英文缺译时显示回退提示
5. 正文
6. 相关文档（frontmatter `related`，不超过 4 篇）
7. 上一篇 / 下一篇（按清单顺序）
8. 「这篇文档有帮助吗？」：有帮助 / 没帮助；选「没帮助」展开一行说明框，经 `submit_user_feedback(kind = "doc", message, page_url, locale)` 进入现有反馈收件箱。接口要求登录时，匿名态只显示「登录后反馈」

### 5.3 帮助首页 `/help`

- 搜索区：H1「帮助中心」+ 大搜索框（与顶栏共用索引）。
- 分区卡片（3 列）：分区名 + 一句说明 + 3 篇代表文章。
- 「从这里开始」：快速上手 · 上传资料 · 分享项目 · 计费方式。
- 「仍需帮助」：意见反馈（登录态打开反馈弹窗）· 最新一条发行说明 · 法律与条款。

### 5.4 内容树与 URL

类型：教 = 教程，操 = 操作指南，参 = 参考，概 = 概念说明。状态：迁 = 迁移现有内容，新 = 新写；P1/P2 为分期（§9）。

| 分区 | 文章 | 类型 | URL | 状态 | 事实来源（写作前核对） |
|---|---|---|---|---|---|
| 开始使用 | 认识 Context OS | 概 | `/help/getting-started/overview` | 新 P2 | PRODUCT_IA §1–§2 |
| | 快速上手 | 教 | `/help/getting-started/quickstart` | 新 P1 | PRODUCT_IA §4（新建项目、上传、提问、引用） |
| | 个人对话与项目的区别 | 概 | `/help/getting-started/chat-vs-project` | 新 P1 | PRODUCT_IA §1 J0/J1、§2 T7 |
| 对话 | 会话管理与搜索 | 操 | `/help/chat/conversations` | 新 P2 | PRODUCT_IA §4；`shell/search_palette.rs` |
| | 对话附件 | 操/参 | `/help/chat/attachments` | 新 P1 | PRODUCT_IA §2「初始容量上限」 |
| | 联网搜索 | 操 | `/help/chat/web-search` | 新 P2 | 输入区能力开关 |
| | 引用与来源预览 | 操 | `/help/chat/citations` | 新 P1 | 引用卡与资料面板预览（发行说明 2026-10-11） |
| | 提问技巧 | 操 | `/help/chat/prompting` | 迁 P1 | `/help/write` 第 2–3 节 |
| 项目与资料 | 创建与管理项目 | 操 | `/help/projects/manage` | 新 P2 | PRODUCT_IA §4；项目自动命名 |
| | 上传资料 | 操/参 | `/help/projects/upload` | 新 P1 | `project/project_panel.rs`；词条 `workbench.dropTypes`、`workspaceRightRail.sourceStatus.*` |
| | 网页与文本资料 | 操 | `/help/projects/web-and-text` | 新 P2 | 资料面板链接 / 粘贴文本页签 |
| | 限定资料范围提问 | 操 | `/help/projects/scope` | 新 P2 | PRODUCT_IA §2 资料勾选规则 |
| | 笔记 | 操 | `/help/projects/notes` | 新 P2 | 笔记面板（含转为资料） |
| | 资料组织建议 | 操 | `/help/projects/organize` | 迁 P1 | `/help/write` 第 1 节 |
| 分享 | 分享项目：链接与权限 | 操 | `/help/sharing/link` | 新 P2 | PRODUCT_IA §3.3 `share?tab=link`、`/shares` |
| | 成员与邀请 | 操 | `/help/sharing/members` | 新 P2 | `tab=members`、`/invite/*` |
| | 访客问答与所有者付费 | 概 | `/help/sharing/owner-pays` | 新 P1 | ADR-0010；现 FAQ 条目 |
| | 访问数据与访客活动 | 操 | `/help/sharing/insights` | 新 P2 | `tab=insights`、`tab=activity` |
| | 分享者主页 | 操 | `/help/sharing/profile-page` | 新 P2 | PRODUCT_IA §3.4 |
| 接入与 API | 集成总览 | 参 | `/integrations` | 迁 P1 | 现集成索引 |
| | MCP 接入 | 参 | `/integrations/mcp` | 迁 P1 | Agent API 参考；删本机叙事 |
| | Cursor | 操 | `/integrations/cursor` | 迁 P1 | 删「方式 A：本地 stdio」；Cursor 当前官方文档 |
| | Claude Desktop | 操 | `/integrations/claude-desktop` | 迁 P1 | 删「方式 A」；远程连接器鉴权方式需核实（§12-R2） |
| | 项目 API 密钥与 Agent Pack | 操 | `/help/api-access` | 迁 P1（重写） | 分享中心 API 区块 |
| | Agent API 参考 | 参（英文原文） | `/help/api-access/agents` | 迁 P1 | 删 Local desktop 段 |
| 套餐与计费 | 计费方式 | 概 | `/help/billing/how-billing-works` | 新 P1 | ADR-0010；ADR-0012（jev + llm 两项计费） |
| | 用量与费用 | 操/参 | `/help/billing/usage` | 新 P1 | `/usage`（`settings/usage_page.rs`）；`GET /api/v1/billing/usage/summary` |
| | 充值与支付方式 | 操 | `/help/billing/topup` | 新 P2 | `/topup`；PRODUCT_IA §3.3（CNY↔支付宝、USD↔Creem） |
| | 套餐与年付 | 操 | `/help/billing/plans` | 新 P2 | `/pricing`、`/checkout`；年付 = 月付 × 10；名额按套餐定义核对 |
| 账户与安全 | 个人资料与偏好 | 操 | `/help/account/profile` | 新 P2 | 设置 profile / preferences |
| | 密码与登录 | 操 | `/help/account/security` | 新 P2 | 设置 security；`/reset-password` |
| | 数据导出与删除 | 操 | `/help/account/data` | 新 P2 | 设置 data |
| | 通知 | 操 | `/help/account/notifications` | 新 P2 | 通知抽屉 |
| 故障排查 | 资料处理失败或长时间处理中 | 操 | `/help/troubleshooting/source-failed` | 新 P2 | 资料状态 failed / error；重新索引 |
| | 回答缺少依据 | 操 | `/help/troubleshooting/no-evidence` | 迁 P1 | `/help/write` 第 4 节 |
| | 提问被安全策略拦截 | 概 | `/help/troubleshooting/blocked` | 新 P1 | 提问侧 Jev 安全判定（提交 `bc71b81c`）；词条 `workspaceGuardIntervened` |
| | 余额不足与限速 | 操 | `/help/troubleshooting/balance` | 新 P2 | `/upgrade/paywall`；用量硬保护 |
| 参考 | 常见问题 | 参 | `/help/faq` | 迁 P1 | 按主题分组；与专题文章重复的条目改为链接 |
| | 选型对比 | 概 | `/help/compare` | 迁 P1 | 现文 |
| | 发行说明 | 参 | `/help/release-notes` | 换壳 P1 | 数据仍在 `release_notes_page.rs` |
| | 键盘快捷键 | 参 | `/help/reference/shortcuts` | 新 P2 | 搜索面板、输入区快捷键 |
| | 法律与条款 | — | 链向 `/legal` | — | — |

- 外部契约 URL 不变（已被收录或写入 llms.txt）：`/help/faq`、`/help/compare`、`/help/api-access`、`/help/api-access/agents`、`/help/release-notes`、`/integrations`、`/integrations/:client`。
- `/help/write` 为 noindex 内部页，内容拆入「提问技巧」「资料组织建议」「回答缺少依据」后删除，不留重定向。

### 5.5 入口

| 入口 | 目标 | 变更 |
|---|---|---|
| 用户菜单 帮助 ▸ 帮助中心 | `/help`；界面为英文时 `/en/help` | 按界面语言 |
| 用户菜单 帮助 ▸ MCP 接入 / 发行说明 | `/integrations/mcp` / `/help/release-notes` | 不变 |
| 设置模态「帮助」、公开页脚「帮助」 | `/help` | 不变 |
| 营销页头 | 增「帮助」（定价 · MCP 接入 · 帮助 · 法律）；登录态右侧「← 回到 {label}」；≤768px 收为菜单 | 延续 B5 未落地项 |
| 产品地图「完整帮助」 | `/help/getting-started/quickstart` | 改指向 |
| 产品内就地帮助（P2） | 上传面板 → 上传资料；分享弹窗 → 访客问答与所有者付费；`/usage` → 用量与费用；拦截提示 → 提问被安全策略拦截；API 密钥区块 → MCP 接入 | 新增 |
| Cmd/Ctrl+K（P2） | 搜索面板增「帮助文档」组 | 新增 |

## 6. 版式规格

### 6.1 尺寸与断点

| 区域 | ≥1280px | 768–1279px | <768px |
|---|---|---|---|
| 顶栏 | 56px，单行 | 同左 | 56px；导航开关 + 搜索图标 |
| 帮助导航 | 260px，独立滚动 | 240px | 抽屉 |
| 正文 | ≤760px | ≤760px，自适应 | 全宽，左右 16px |
| 本页目录 | 220px，粘性 | 折叠于正文标题下方 | 折叠于正文标题下方 |

### 6.2 视觉

- 单一底色 `--cos-bg`；删除 1120px 灰带与正文卡片；区域分隔用发丝线。
- 字级：H1 28px；H2 20px（上间距 40px，悬停显示锚点）；H3 16px；正文 15px，行高 1.75。标题与选中导航字重 500，禁用 ≥600。
- 行内代码等宽加浅底；代码块带复制按钮与语言标签；表格表头浅底，标识符列等宽。
- 提示框：说明（信息色）与警告（危险色）两种，左边框加浅底；Markdown 写法 `> [!NOTE]` / `> [!WARNING]`。
- 截图可选：带边框与图注，必须有替代文本。

### 6.3 按钮与链接

- 跳转一律用链接：导航、面包屑、相关文档、上一篇/下一篇、正文内链。按钮只承担动作：复制页面、反馈、展开目录、打开抽屉。
- 同一目的地在一页内只出现在一个区域（导航除外）。
- 删除各页顶部按钮行与「证据与进一步阅读」列表；GEO 依据改由 JSON-LD（`dateModified` 等）承载，不上屏。
- 同排按钮尺寸一致。

### 6.4 状态

| 场景 | 表现 |
|---|---|
| 未知文章 | 帮助壳内「未找到这篇文档」+ 搜索框 + 返回帮助中心；HTTP 404 |
| 搜索无结果 | 「没有找到相关文档」+ 意见反馈入口 |
| 英文缺译 | 顶部提示「本页尚未翻译，以下为中文原文」；正文以 `lang="zh-CN"` 标注 |
| 复制页面 | 成功：「已复制」2 秒；失败：「复制失败，请打开 .md 手动复制」 |
| 反馈 | 提交中禁用按钮；成功显示致谢；失败显示原因与重试 |

## 7. 内容模型与多语言（ADR-0014）

### 7.1 目录

```
frontend_rust/content/help/
├── zh/<分区>/<slug>.md      中文原文
├── en/<分区>/<slug>.md      英文译文（与中文同名同路径）
└── _assets/                 截图
```

### 7.2 Frontmatter

| 字段 | 必填 | 说明 |
|---|---|---|
| `title` | 是 | ≤20 字（英文 ≤60 字符）；搜索最高权重 |
| `description` | 是 | ≤120 字；用作导语、meta description、llms.txt 摘要 |
| `type` | 是 | `tutorial` / `how-to` / `reference` / `explanation` |
| `updated` | 是 | `YYYY-MM-DD`；内容变化即更新 |
| `related` | 否 | 相关文章 id 列表（≤4） |
| `translation_of` | 译文必填 | 所依据原文正文的 sha256 前 12 位 |

### 7.3 清单

- `help/docs_manifest.rs`：每篇一行，含 id（如 `projects/upload`）、分区、URL、中文正文 `include_str!`、英文正文 `Option`。清单顺序即导航顺序与上一篇/下一篇顺序。
- 分区名等界面文字走 `messages.json`（`help.section.*`）。
- 改文字只改 Markdown；新增文章为新文件加清单一行。

> ponytail：清单逐篇 `include_str!`。文章超过约 100 篇，或需要不改代码即可新增文章时，改为 `build.rs` 扫描目录生成清单。

### 7.4 渲染

- 复用 `legal/legal_markdown.rs` 的标题锚点与目录提取（迁入帮助模块，法律页共用）、`legal/legal_pages.rs` 的 `strip_frontmatter`、`web_sdk::render_assistant_markdown`（代码块复制）。
- 正文内链统一写中文路径（`/help/...`）；英文页渲染时，目标有英文版则改写为 `/en/help/...`。
- 提示框语法依赖 pulldown-cmark 0.13 的 GFM 引用块类型；实施时核对 `render_assistant_markdown` 的解析选项。

### 7.5 机器可读产物（同源生成）

| 产物 | 生成方式 |
|---|---|
| `{URL}.md` | 原始 Markdown 去 frontmatter，前置 H1，文末来源行；`text/markdown; charset=utf-8` + `X-Robots-Tag: noindex`；web-server 启动时按清单注册路由 |
| `/llms.txt` | web-server 按清单生成：产品一句话 + 每篇标题、描述与 `.md` 链接，中英分节 |
| `sitemap.xml`、`robots.txt` | P2：按清单与公开路由生成并入库（现网文件来源不在仓库，见 §12-R4） |

退役：`IntegrationDoc`、`IntegrationsShared`、`FaqCopy`、`CompareCopy`、`ApiAccessCopy` 及其常量；`doc_to_markdown`；`assets/site/llms.txt`；`deploy/nginx/app-contextlm.conf` 的 `location = /llms.txt` 块；帮助相关的句子级词条（`helpWrite.*` 与旧卡片描述）。

### 7.6 翻译流程

- 中文为原文。Agent API 参考以英文为原文：中文路由显示英文正文并提示「本页为英文参考文档」，页头与导航保持中文。
- 译文 `translation_of` 与原文当前摘要不一致即为过期译文。过期清单由独立测试输出（默认不阻断构建），P2 接入发布前检查。
- 缺译：英文路由回退中文正文并提示；该页不输出 `hreflang="en"`，不进 sitemap 英文段。
- 界面文字（分区名、本页目录、上一篇/下一篇、复制页面、有帮助吗）走 `messages.json`。

### 7.7 写作规范

- 每篇声明一种文档类型，只做一件事；操作指南用编号步骤，一步一个动作。
- 术语遵循 PRODUCT_IA §6：项目、资料、套餐、余额、发行说明。用户向正文禁止「工作区」「会员」「知识库」（营销品类语境除外）「BYOK」「本地部署」「127.0.0.1」；API 标识符（`workspace_id`、`workspace.rag_query`）以代码格式保留，属开发者文档例外。
- 界面元素名用当前中文界面文字，不夹英文界面名。
- 事实核验：上限、价格、格式、状态等数据，写作前按 §5.4「事实来源」核对代码；Cursor、Claude Desktop 等外部产品的设置路径按其当前官方文档核实，不确定处注明「以客户端当前版本为准」。
- 不写营销话术与无依据的比较。
- Agent 指令块约定（2026-10-14，railway-seo S1）：agent 面向文档用 `text` 围栏代码块承载「直接粘贴给 Agent」的自包含指令——变量以 `{api_key}` 等占位，首行说明已给定的上下文（如 Agent Pack 字段），步骤按可执行顺序排列，结尾指向参考文档；见 `api-access/agent-quickstart`「指令块」节。这类块是给人复制转交用的运行指令，不是界面截图式示例。

## 8. 搜索

- 索引：首次使用时由清单构建（`OnceLock`），每篇记录 URL、标题、分区、h2/h3 与纯文本，按语言分开。
- 匹配：小写与全半角归一后的子串匹配；权重为标题 3、小标题 2、正文 1；返回前 10 条及命中片段。
- 交互：顶栏与首页搜索框共用；Ctrl/⌘ K 聚焦；↑↓ 选择，Enter 打开，Esc 关闭。
- P2：应用内搜索面板增「帮助文档」组，复用同一索引。

> ponytail：纯子串匹配，不分词、不做同义词。文章过百或检索质量不足时，再引入索引库。

## 9. 实施分期

### P1：一个完整可验证的切片

1. 文档先行：PRODUCT_IA 修订、ADR-0014（本次已完成）。
2. 帮助壳、文章页、帮助首页与 §6.4 各状态。
3. 清单与渲染模块（迁出 `legal_markdown` 公共部分，法律页改用）。
4. 迁移并修正现有内容：FAQ（按主题分组）、选型对比、API 访问（重写）、Agent API 参考（删桌面段）、集成四页（删本地 stdio 方式与英文界面名）；`/help/write` 拆分后删除。
5. 新写 9 篇：快速上手、个人对话与项目的区别、对话附件、上传资料、引用与来源预览、访客问答与所有者付费、计费方式、用量与费用、提问被安全策略拦截。
6. `.md` 路由按清单注册；`/llms.txt` 改为生成；删除 §7.5 所列退役项。
7. 营销页头增「帮助」与登录态返回；用户菜单「帮助中心」按界面语言。
8. 英文：已有英文的页面（FAQ、选型对比、API 访问、Agent API 参考）迁为译文；其余英文路由走回退；帮助壳界面词条中英齐全。
9. 发行说明条目（中英）。
10. 部署：nginx 配置变更随正式部署脚本发布，需用户批准。

### P2

其余文章与英文补齐；应用内搜索面板「帮助文档」组；产品内就地帮助链接；管理后台反馈列表按 `kind = doc` 筛选；sitemap / robots 入库生成；法律页版式并入帮助壳（条款正文不动）；过期译文检查接入发布脚本。

### 与既有计划的关系

对照 [前端 IA/UX 重构开发计划](../plans/2026-09-29-frontend-ia-ux-overhaul-plan.md)：

| 批次条目 | 关系 |
|---|---|
| B3「`/help`、`/help/release-notes` 迁入 AppShell」 | 被本设计取代（D3） |
| B4 验收「sitemap 与 llms.txt 不含桌面条目」 | 线上未达成（F7），由 P1 第 6 项与 P2 sitemap 收口 |
| B5 公开页头「定价 · MCP 接入 · 帮助」、登录态返回、≤768px 菜单 | 未落地，并入 P1 第 7 项 |
| B12「帮助中心整卡可点 + 分组 + 搜索」 | 被 §5.3 帮助首页取代 |

## 10. 验证门禁

| 层 | 检查 |
|---|---|
| 单元（web-ui） | 清单：URL 唯一；每篇有原文；frontmatter 必填字段齐全；`related` 指向存在的 id |
| | 内链：正文内链全部命中清单 URL 或已知路由；英文正文不链中文路由 |
| | 术语：用户向正文无 §7.7 禁用词 |
| | 渲染：锚点唯一、目录层级正确（沿用 `legal_markdown` 现有测试） |
| | 产物：`.md` 与 `llms.txt` 覆盖全部清单条目 |
| 集成（web-server） | `{URL}.md` 返回 `text/markdown` + `noindex`；未知路径 404；`/llms.txt` 含全部条目 |
| 浏览器（Playwright） | 首页 → 文章 → 导航切换 → 上一篇/下一篇全程不依赖浏览器返回；面包屑回首页；语言切换无 404；手机抽屉；复制页面；搜索命中正文；`tests/browser/ux-audit.mjs` 增帮助壳路由（字重、触控尺寸、禁用词） |
| 构建 | `cargo leptos build`；记录 WASM 体积增量 |

## 11. 回滚

P1 以相邻的一组提交落地，回滚即 revert；URL 不变，外部链接不受影响；nginx 变更随部署脚本回滚。

## 12. 风险与未决

| # | 事项 | 处理 |
|---|---|---|
| R1 | 内容编写量：目标约 40 篇 | P1 只承诺迁移与 9 篇新文 |
| R2 | Claude Desktop 远程连接器是否支持自定义 `Authorization` 请求头 | 写作前按 Anthropic 当前文档核实；不支持则改写接入方式或写明限制，不沿用现文 |
| R3 | 帮助正文编入 WASM | 现产物 br 3.7 MB，P1 增量预计不足 100 KB；正文总量超过约 1 MB 时，改为仅服务端渲染正文 |
| R4 | 线上 `robots.txt`、`sitemap.xml` 来源不在仓库，sitemap 仍列 `/desktop` | 经部署脚本核实来源后，P2 改为应用生成 |
| R5 | 用户协议仍写「桌面客户端」「工作区」 | 需法务口径修订，另立任务；本设计不改条款 |
| R6 | 帮助首页改为可索引 | 现网 `robots.txt` 未禁止 `/help`，无需改动；sitemap 在 P2 补齐 |
