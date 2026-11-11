# Product IA v2 — Context-OS（Chat-first 登录后 + 营销完成页）

**状态**: 现行权威（Chat-first，2026-09-02；承接 Path A）
**范围**: SaaS 登录后产品、营销转化页、客户端发现；不含 Admin 后台细部。  
**关联**: ADR-0010 商业模式 · `frontend_rust/crates/web-ui/src/routes.rs` 的 `ROUTE_FAMILIES`/`dest`（**登录后 + 营销 canonical 目的地单一数据源**；Next nav-config.ts 已随 frontend_next 退役）· T7 Workspace 唯一跨会话复用/管理/分享的持久知识容器 · `docs/plans/2026-09-02-chat-first-conversation-workspace-design.md`

**规则**: 改 `frontend_rust` 主导航 / 全局入口 / 计费完成页前，**必须先改本文**再改代码。禁止新增「第三完成页」。

**2026-11-11 视觉方向修订（用户拍板）**：公开站、认证页与登录后 Web App 统一采用 **White AI Workspace**。默认纯白背景、现代无衬线、8px 控件 / 12px 卡片与克制边框，不再使用 Cream、纸张、校样、点阵、裁切、构造线、宋体、3px 控件或墨黑 band。视觉提升以真实产品内容、信息层级、间距和可用性为依据；此前 Evidence Studio 方向废止，唯一视觉源规范为 `STYLE_BASELINE.md`，实施规范为 `2026-11-10-white-ai-workspace-visual-direction.md`。此决定不改变已上线的全能个人知识库定位与真实内容。

**2026-11-10 首页主张修订（已实施）**：定位改为「全能个人知识库」，主 H1 为「一个项目，装下你的全部知识工作」，英文为「One project for all your knowledge work」。主叙事用能力广度证明“全能”：Chat / RAG / WebSearch、MCP / 云端 API、本地 MCP 与云托管、公开分享与按量计费；Jev 编译式检索继续作为机制差异，引用承担证据与可信度，不再作为唯一 headline。不得把未经公开评测验证的召回率、准确率写成量化承诺；本地侧只使用现行 Local MCP 口径，不恢复已下线的桌面客户端叙事。

**2026-11-06 获客定位、退役入口与首触归因（Release A；已实施）**：

- **当前获客定位**：品类入口保留「AI 知识库」，主叙事收敛为四类可复现事实——带引用的资料问答、免登录只读分享、Agent 接入（本地 MCP / 云端 API）、所有者付费。品牌站 `contextlm.top` 与产品站公开面使用同一组事实与同一主 CTA（`/register?next=/chat`）；不再出现客户端下载、BYOK 或无法持续核验的竞品能力表。
- **退役入口**：`/desktop`、`/en/desktop` 由 `web-server` 直接返回 301（目标 `/`、`/en`），不再进 Leptos 路由表——否则 SSR 会先回 200 空壳让搜索引擎收录；`/desktop/buy` 保持 404。禁止恢复客户端下载入口或客户端 CTA。
- **认证语言**：只有存在 `/en/*` 镜像的公开内容页（`/`、`/pricing`、`/help*`、`/integrations*`、`/compare*`、`/scenarios*`、`/legal*`）用切 URL 换语言。登录、注册、找回密码、分享与 App 内页面没有英文镜像，页头语言钮只切换界面 locale 并保留当前 path 与 query，不得生成 `/en/login`、`/en/register`、`/en/reset-password`；历史错误 URL 返回真实 404，不建兼容路由。
- **首触归因口径**：`?next=` 只接受站内绝对路径（拒绝 `//host`、`https://`、反斜杠），登录与注册页共用同一判据，成功后回跳目标、缺省 `/chat`。营销上下文只在浏览器首次「带归因信号」（任一 UTM 或外部 referrer）的公开页访问时保存一次，字段仅 `utm_source/medium/campaign/content/term`、referrer 的 origin、公开营销页的 `landing_path`；同源 referrer 与含凭证的路径（如 `/shared/kb/:token`）不入库。注册成功即清理，失败保留待重试。上述字段只进 `user_registered` 事件 metadata，不改变注册结果。

**2026-10-14 接入方式双轨命名（优先于下文冲突条款；已实施）**：对外接入按「内容在哪」分两条产品线：**云端 API / Cloud API**——内容托管云端、查询由平台 Agent 执行，凭证为**云端密钥 / Cloud key**（分享中心「云端 API」页签签发，单项目 `index`/`query`）；**本地 MCP / Local MCP**——内容留在本机、入库与检索由本机 Context OS 实例完成，Agent 经 `context-os-mcp`（stdio→本机网关）接入，仅 `jev.*`/`llm.forward` 可按需出本机（TypeSafe 官方密钥直连、contextlm 密钥经 `/api/v1/jev` 中继计云端钱包、或自带 LLM 密钥），凭证为**本地密钥 / Local key**（本机实例签发）。两轨共用 `workspace.*` 工具目录与 `/api/v1/mcp` 报文形状；云端 `/api/v1/mcp` 端点归类为「云端 API 的 MCP 兼容面」，不复用「MCP」作产品名。分享均为云端能力：云端项目直接生成链接，本地内容须先上传云端项目。营销页头与用户菜单的接入入口改称「本地 MCP」，指向 `/integrations/mcp`；分享中心页签改称「云端 API」。

**2026-10-14 产品站公开层阵地（railway-seo S0；已确认，分批实施）**：主站分两路——品牌站 `contextlm.top` 承担叙事与编辑型获客；`app.contextlm.top` 公开面承担产品事实与 agent 接入（railway 式内容的主阵地），**产品站不直达应用**：匿名访 `/` 是完整公开产品页（能力 → 现场可看 → agent 面 → 公开树入口 → 定价），「进入应用」是显式 CTA；登录态访 `/` 经会话 cookie 跳 `/chat`（沿用现状）。§3.1 新增三个公开族：逐竞品 `/compare/:slug`（自 `/help/compare` 下钻，固定维度表、只写可核验项）；场景→方案 `/scenarios` + `/scenarios/:slug`（选题按「资料形态 × 消费者 × 动作」矩阵对照 `catalog.rs` 工具核格，每页须挂可现场问答的公开分享 `/shared/kb/:token`，挂不出真实 demo 的格不上）；`/explore` 公开分享画廊（属 D-c 产品决策，未批不实现，仅登记意向位）。canonical 约束沿用 integrations 既定：深入口页只链 canonical（`/pricing`、`/chat`、`/help/api-access/agents`、公开分享链接），不得出现第二结账/下载路径；族页面沿用 docs-as-code 清单驱动或等价 SSR，公开可索引、附 `.md`。设计全文：`docs/plans/2026-10-14-railway-seo.md` §5.0。

**2026-10-12 帮助文档系统重构（优先于下文冲突条款；已确认，待实施）**：`/help`、`/help/*`、`/integrations*` 及对应 `/en/*` 统一使用「帮助壳」：顶栏（品牌 · 帮助中心 / 搜索 / 语言 / 登录态「← 回到 {label}」、匿名态「登录 · 进入应用」）+ 左侧帮助导航 + 正文 + 右侧本页目录；登录与匿名同一布局，不渲染业务左栏（帮助导航只在帮助壳内出现，不构成 §7 反模式 1）。`/help` 改为公开、可索引的帮助首页，取代原「noindex 不进 sitemap」约定。帮助正文改为仓库内 Markdown（ADR-0014），每篇附 `{path}.md`；`llms.txt` 由应用按清单生成，删除 nginx 内联副本。外部契约 URL 不变：`/help/faq`、`/help/compare`、`/help/api-access`、`/help/api-access/agents`、`/help/release-notes`、`/integrations`、`/integrations/:client`；`/help/write` 拆入新文章后删除。营销页头增「帮助」。设计全文：`docs/design/2026-10-12-help-docs-system.md`。

**2026-09-10 GPUI 本机服务入口**：聊天上下文顶栏的“本机服务”打开原生服务面板，可返回原聊天并保留草稿与历史。此入口属于 J7 的本机运行管理，显示实际连接与生命周期状态，不占用工作区主导航位置，也不创建第二套业务设置或云端登录入口。

**2026-09-10 GPUI D3 知识路径**：原生左栏按「个人聊天」「工作区」排列，工作区入口先到总览；进入对象后展示该工作区会话和「工作区新对话」。顶栏「资料」「笔记」直接打开对应面板，「添加资料」直接选择文件，取消不展开。资料按上传/处理中/可检索/失败显示，问答限定当前工作区，个人聊天不携带工作区或 RAG 能力。资料面板收起保留任务和笔记草稿；离开未保存笔记时确认。引用在回答旁有可打开的来源入口，使用现有鉴权接口读取原文。原生页面复用已有 Workspace API，不新增知识容器或业务接口。

**2026-09-29 IA 拓扑重构（优先于下文冲突条款；已确认，待实施）**：rail 顶部只留 logo 图形 + 搜索/折叠，底部为「首字头像 + 用户名」触发的用户菜单（通知抽屉 · 用量查询 · 分享管理 · 帮助 ▸ · 设置 · 退出登录），主题/语言只在设置-偏好；通知铃与「上手」移出顶栏（上手进帮助 flyout），个人聊天页不渲染顶栏。设置模态 tab = 个人资料/偏好/安全/数据管理/法律与条款，不含计费与用量。新增 `/usage`（订阅卡【升级】→`/pricing`、钱包卡【充值】→`/topup`，两条独立结账线）、`/shares`（分享总览）、`/checkout`（订阅分栏收银台）、`/topup`（钱包充值，取代 `/pricing#topup`）。`/pricing` 为月付/年付 + 三档卡，登录态全屏专注。分享总览与分享中心共用「分享壳」：左栏为分享功能导航（总览 + 项目 + 项目内标签），不是工作区左栏。深层页返回「← 回到 {最近工作区}」。设计全文：`docs/design/2026-09-29-ia-topology-redesign.md`。

**2026-09-27 Chat 唯一入口与项目侧栏修订（优先于 2026-09-08 双壳模型）**：`/chat` 成为登录后唯一入口壳。左栏改为混排两段式——「项目」分区在上（项目行可折叠，展开嵌套该项目会话；项目按最近活跃排序），「聊天」分区在下（仅个人会话，即 `workspace_id` 为空者）。工作区在 UI 文案中改称「项目」（实体不变，T7 不动）。点击项目进入 `/chat/p/:projectId` 项目上下文并打开右侧「内容源/笔记」面板；`/dashboard` 总览页退役并入侧栏（重定向 `/chat`），`/dashboard/:id` 工作台退役（重定向 `/chat/p/:id`），分享中心 `/dashboard/:id/share` 保持 canonical。rail 头部放全局搜索图标（等价 Cmd/Ctrl+K）。个人聊天附件语义不变（仅当轮上下文、不索引）。设计全文见 `docs/design/2026-09-27-chat-single-entry-project-rail.md`。

**2026-09-08 用户意图修订（优先于旧 Chat-first 会话文件方案）**：个人 `/chat` 是快速聊天，不提供知识库检索。附件保留，但只作为当前轮的直接上下文，不进入检索索引、不自动作为后续轮资料。持久知识库问答在工作区完成。以下为目标产品契约；Rust 现有实现仍有差异，见 `docs/design/2026-09-08-rust-product-intent-audit.md`，不能以旧交互测试通过视为已对齐。

---

## 1. Jobs（用户意图）

| Job ID | 意图（用户语言） | 成功态 |
|--------|------------------|--------|
| J0 | 不建工作区，快速提问或本轮带文件 | 直接聊天，可选联网；附件内容只进入本轮上下文，不展示知识库开关，不索引、不自动跨轮携带、不自动进入工作区 |
| J1 | 建立持久知识库并持续提问 | 工作区内有可管理资料 + 多个对话共享这些资料并得到 grounded 回答 |
| J2 | 用自己的模型/语音能力 | 自定义能力经自有 Agent（MCP）接入；平台不托管用户密钥 |
| J3 | 用平台模型 / 访客问答不断供 | 余额足够 |
| J4 | 对外分享知识库 | 分享开启；访客可浏览/提问（Owner-pays）。**桌面本机库**：同一完成页，须先「发布到云端」向量平移（不重灌库）后再开云端分享 |
| J5 | 看分享效果 | 汇总或单库访问趋势 |
| J6 | 升级可分享名额 | 档位生效，配额提高 |
| J7 | 本机私有 / 给桌面 Agent 用 | 【已下线 ADR-0013：桌面产品取消，此 J 不再驱动 Web 面】 |
| J8 | 管理账户与安全 | 设置完成目标项 |

分组原则：**按意图，不按内部表或团队**。

---

## 2. Object model

```text
User（所有权 / RLS 根）
 ├─ Wallet（余额 · 充值包）
 ├─ Subscription（Free / Plus / Pro · 可分享名额）
 ├─ Conversation[]（用户可见「对话」；workspace_id 可空）
 │    ├─ model_role（与上下文范围解耦）
 │    ├─ TurnContextSnapshot[]（每轮冻结的可用范围与模型事实）
 │    └─ 本轮附件记录（直接上下文；历史记录不等于后续轮检索资料）
 └─ Workspace[]（唯一可复用、可管理、可分享的持久知识容器 · T7）
      ├─ Workspace DocumentBinding[]（跨对话共享）
      ├─ Notes + associated Conversation[]
      ├─ Share settings + public surface
      └─ Share analytics（对象级）
Workspace DocumentArtifact（用户所有的不可变原件/解析版本/索引）
 └─ DocumentBinding[] → Workspace(workspace_id)
Client (desktop) — 【已下线 ADR-0013：桌面产品线取消（09-24 起）；本段仅作历史记录，不再驱动界面】
```

**T7 精确定义**：Workspace 是唯一可跨会话复用、管理、分享的持久知识容器。个人聊天附件的历史展示不授予检索或跨轮使用权；后续轮不自动重新注入附件原文。显式加入工作区才进入工作区的解析/索引流程。禁止新增会话知识库、notebook 或全局内容库绕过 Workspace 成为另一套持久知识真相。附件原件保留时长和格式/大小/上下文上限另行定义，不由 UI 隐式承诺。

**2026-09-08 Rust 修正实现边界（本地构建与回归已通过，未部署）**：个人附件复用既有 PDF / Office（含 Excel、PPT）/ 文本 / 图片 OCR 解析器，走独立 parse-only 请求；不创建原件入库副本、DocumentBinding 或索引任务。前端在发送前持有提取文字；发送后仅保留当前轮重试所需内容，下一新轮替换；服务端会话历史只保留文件名。刷新后重用文件需要重新添加。解析器临时文件按既有解析器生命周期清理；外部 OCR 的数据处理遵循该服务配置，不能将本地无入库等同于外部服务零留存。办公文档以提取文字为上下文，不承诺内嵌图像的完整视觉理解。真实 Office 解析已测试，外部图片 OCR、真实模型和线上验证码尚未验收。

初始容量上限：每轮 5 个非空文件、每文件 20 MiB；问题与提取文字的请求上下文上限 64 KiB，服务端同时校验序列化上下文大小。超出上限明确报错，不截断、不转检索。工作区资料勾选表示本次问答限定范围；未勾选表示整个当前工作区的已就绪资料，非就绪资料不可勾选。工作区使用自身会话列表，复用聊天画布不重复展示个人会话侧栏。分享问答使用独立会话状态、分享 token 和分享所属工作区，不导航到访客的个人会话。

---

## 3. Sitemap（树）

### 3.1 营销 / 发现（Marketing shell）

```text
/                      产品站公开层首页（PublicLayout；公开 SSR 产品页，匿名完整可读；登录态经会话 cookie → /chat；显式「进入应用」CTA；2026-10-14 起从薄摘要扩为阵地首页）
/pricing                 会员档位（月付/年付；canonical 订阅入口；充值已拆至 /topup）
/compare/:slug          逐竞品对比（计划中；自 /help/compare 下钻，固定维度表 + 只写可核验项）
/scenarios              场景→方案索引（计划中）
/scenarios/:slug        场景页（计划中；每页须挂公开分享 /shared/kb/:token 现场 demo）
/explore                公开分享画廊（计划中；D-c 决策项，未批不实现）
/desktop                 【下线，见 ADR-0013】桌面产品线已取消；web-server 直接 301 → /
/en/desktop              【下线，见 ADR-0013】英文旧链；web-server 直接 301 → /en
/desktop/buy             【下线，见 ADR-0013】404
/legal/*                 法律
/help                    帮助首页（帮助壳；公开 SSR，可索引；2026-10-12 取代原应用壳 + noindex 约定）
/help/:section/:slug     帮助文章（帮助壳；仓库内 Markdown 单一来源，ADR-0014；每篇附 {path}.md）
/help/release-notes      发行说明（帮助壳；数据仍在 release_notes_page.rs）
/help/api-access         云端 API 接入（帮助壳；公开 SSR，未登录可读；2026-08-11 GEO A3；2026-10-14 起改述云端轨）
/help/api-access/agents  Agent 可读 API 文档（帮助壳；公开 SSR；英文原文；双轨协议事实源）
/help/faq                产品事实 FAQ（帮助壳；公开 SSR；MCP / 密钥 / 名额 / 定价）
/help/compare            选型对比（帮助壳；公开 SSR；Context OS vs 笔记 AI / 第二大脑 / 通用 RAG；中立、无编造竞品数据）
/integrations            集成承接索引（帮助壳；Phase E 2026-09-02 已实现）
/integrations/:client    客户端集成承接页：Cursor / Claude Desktop 双路径配方（云端远程 MCP + 本地 stdio）与 /integrations/mcp 本地 MCP 总入口（帮助壳；公开 SSR 产品事实页；接入步骤单一事实源在 /help/api-access/agents，本页只承接需求 + 锚链，CTA 仅链 /pricing、/help/api-access/agents——左侧帮助导航不计为 CTA；/desktop 已下线）
```

多站点 hub/blog/tools → 见 `site-map.ts` + `docs/engineering/MULTI_SITE_IA_INTEGRATION_PLAN_2026-07-14.md`。  
编辑型长文/系列文仍可走 `blog.contextlm.top`（Ghost）；**产品事实型 FAQ 与可引用对比表** 以 app 公开 SSR 为 canonical（GEO Phase C，2026-08-12）。  
**不要**把 family nav 写进登录后 App shell。

**integrations 承接页（Phase E，2026-09-02）**：需求承接 deep entry——入口仅 footer 帮助组与 help 族互链，不进主 nav / `nav-config.ts`（Help ≠ primary nav）。产品事实型集成页以 app 公开 SSR 为 canonical；每页须真实可复现接入步骤，写不出则不上。方案：`docs/plans/2026-09-02-contextlm-demand-surface-seo-plan.md`。

**英文公开面（2026-09-01）**：上述公开页的英文版本走 `/en/*` 静态段（如 `/en/help/faq`），与 zh 页一一对应、hreflang 双向；登录后 App 不 URL 化。法律文档（terms / privacy）英文版位于 `frontend_rust/assets/legal/en/`，路由 `/en/legal/terms`、`/en/legal/privacy`，以中文版为准。方案见 `docs/plans/2026-09-01-contextlm-english-public-surface-plan.md`。帮助文章英文版走 `/en/help/*`，与中文同 slug；缺译页面回退中文正文并提示，不输出 en hreflang（2026-10-12，ADR-0014）。

### 3.2 认证

```text
/login · /register · /reset-password/*
登录 / 注册成功 → ?next 指定的站内路径，缺省 /chat（不是 /dashboard）
页头语言钮 → 只切界面 locale；无 /en 镜像，不生成 /en/login、/en/register、/en/reset-password
桌面壳内云登录门            【已下线 ADR-0013】
```

### 3.3 登录后 App（无永久「百科侧栏」）

```text
/chat                             唯一入口壳 · 新对话（登录默认；左栏=项目+聊天混排）
/chat/:sessionId                  继续个人对话
/chat/p/:projectId                项目上下文（项目新对话 + 右侧内容源/笔记面板）
/chat/p/:projectId/:sessionId     项目内指定对话
/chat/p/:projectId?panel=sources|notes   项目并打开指定面板 tab
/dashboard                        → redirect 至 /chat（总览并入侧栏，2026-09-27）
/dashboard/analytics               → redirect 至 /chat（跨库汇总由 /shares 承担，2026-09-29）
/dashboard/:id                     → redirect 至 /chat/p/:id（工作台并入 chat 壳）
/dashboard/:id?session=:sid        → redirect 至 /chat/p/:id/:sid（旧链兼容）
/dashboard/:id?source=:src         → redirect 至 /chat/p/:id?panel=sources&source=:src（文档 viewer 在面板内打开；打开后剥离 query）
/shares                            分享总览（分享壳；跨项目分享状态 + 名额 → 升级）（2026-09-29）
/dashboard/:id/share               分享中心 = 单库分享设置（canonical 对象级；分享壳内）+「分享者主页」全局开关（owner 级，控制 /shared/u/:userId 与分享页入口）
/dashboard/:id/share?tab=link|members|insights|activity   链接与权限（默认）/ 成员 / 访问数据 / 访客活动
/dashboard/:id/share/analytics     → redirect 至 share?tab=insights（兼容旧链）
/dashboard/:id/share/access-logs   → redirect 至 share?tab=activity（兼容旧链）
/dashboard/:id/analyze             → redirect 至 share（兼容旧链；禁止再实现第二套分析页）
/settings                          模态；默认 tab=profile
/settings?tab=…                   设置（profile|preferences|security|data|legal）；未知 tab 回落 profile
/usage                             用量查询：订阅卡【升级】+ 钱包卡【充值】+ 用量窗口/趋势（2026-09-29，取代 /settings/usage）
/checkout?plan=:plan_id            订阅收银台（左订单摘要 / 右支付；CNY↔支付宝、USD↔Creem）
/topup                             钱包充值（同分栏视觉，独立页面与订单）
```

### 3.4 旁路 surface（非主导航）

| Surface | 角色 |
|---------|------|
| 升级弹窗 | **说明**会员 vs 充值 → 升级进 `/pricing`、充值进 `/topup` |
| 通知抽屉 | 用户菜单「通知」打开，自 rail 右缘滑出；未读以头像圆点提示（2026-09-29） |
| **产品地图弹窗** | **上手 / 模块关系（onboarding）**，**不是** primary nav；入口在用户菜单帮助 flyout「上手指南」 |
| 分享公开页 `/shared/kb/:token` | 访客 |
| 分享者公开主页 `/shared/u/:userId` | 访客；仅当所有者在分享中心开启「分享者主页」开关后可访问，否则 404 |
| Paywall `/upgrade/*` | 限速恢复路径 → 链回 pricing/settings |

---

## 4. Canonical routes（任务 → 唯一完成页）

| 任务 | Canonical | 允许的入口（只 deep-link） |
|------|-----------|---------------------------|
| 新建对话 | `/chat`（个人）或 `/chat/p/:id`（项目内，顶部「新对话」按上下文归属） | 登录成功、品牌、rail「新对话」、空状态 |
| 继续个人对话 | `/chat/:sessionId` | 聊天分区、rail 搜索面板、Cmd/Ctrl+K |
| 新建项目 | rail「项目」分区「+ 新建」 | 侧栏头部按钮；可空名创建，首 query 自动命名，溢出菜单改名 |
| 进入项目 | `/chat/p/:id` | rail 项目行、搜索面板、Cmd/Ctrl+K；进入即开右栏内容源 tab |
| 继续项目对话 | `/chat/p/:id/:sid` | 项目行展开嵌套会话、搜索面板、Cmd/Ctrl+K |
| 管理项目内容源/笔记 | `/chat/p/:id?panel=sources|notes`（右侧面板） | 项目行点击默认开 sources；面板内切 tab |
| 移动对话到项目 | 会话行溢出菜单「移动到项目」 | 只影响后续轮次归属，不自动入库附件（P2，见设计文档 §11） |
| 聊天附件 | 仅当轮上下文（J0 不变） | 不提供「加入项目资料」快捷动作——入库唯一入口是项目面板上传（2026-09-27 已决） |
| 用量查询 | `/usage` | 用户菜单「用量查询」 |
| 升级会员 | `/pricing` → `/checkout?plan=` | `/usage` 订阅卡「升级」、`/shares` 名额「升级」、升级弹窗、paywall、分享转化「升级」；与余额充值分别结账 |
| 充值余额 | `/topup` | `/usage` 钱包卡「充值」、升级弹窗充值 CTA、分享转化充值、产品地图 |
| ~~下载/了解客户端~~ | ~~`/desktop`~~ | 【已下线，ADR-0013】各入口随之下线 |
| 按 client 接入知识库（搜索承接） | `/integrations/:client`（Phase E 2026-09-02 已实现） | footer 帮助组、help 族互链、llms.txt；页内只链 `/help/api-access/agents` 与 `/pricing`，不得实现第二 checkout/下载路径 |
| 开分享 | `/dashboard/:id/share` | 项目内「分享」、转化条、分享壳左栏（桌面发布通道已随客户端下线） |
| 分享管理（汇总） | `/shares` | 用户菜单「分享管理」（`/dashboard/analytics` 现为重定向 `/chat`，不再作为汇总页） |
| 分享数据（单库） | `/dashboard/:id/share?tab=insights|activity` | 分享壳左栏、`/shares` 下钻、旧 `/analyze` 与 `/share/analytics`、`/share/access-logs` |
| 云端密钥管理（云端 API） | `/dashboard/:id/share`（云端 API 页签；一种分享方法） | 分享弹窗内同一区块 |
| 上手 / 产品地图 | **弹窗** 或 `/help/getting-started/*` | 用户菜单帮助 flyout「上手指南」、空状态 |
| 查阅帮助文档 | `/help`、`/help/:section/:slug`（英文 `/en/help/*`） | 用户菜单帮助 flyout「帮助中心」（按界面语言）、设置「帮助」、营销页头与页脚「帮助」、产品地图；P2：产品内就地帮助、Cmd/Ctrl+K「帮助文档」组（2026-10-12） |
| 快速跳转 | **Cmd/Ctrl+K** 命令面板（rail 头部搜索图标等价入口） | 登录后 App shell；条目仅链到本节 Canonical；个人会话 → `/chat/:sid`；项目 → `/chat/p/:id`；项目会话 → `/chat/p/:id/:sid`；文档 → `?source=`（打开后剥离） |

**禁止**: 在 `/topup` 之外再实现第二套充值 checkout；在 `/checkout` 之外再实现第二套订阅 checkout（两页可共用分栏布局组件，页面与订单独立）。  
**禁止**: 在设置模态内放订阅/充值入口（2026-09-29）。  
**禁止**: 升级弹窗内完成支付（仅营销说明 + 跳转 canonical）。

---

## 5. Shell rules

### 2026-09-10 GPUI 界面收口

GPUI 原生壳沿用下述已确认布局尺寸与功能边界。全局导航为个人聊天、工作区总览，新对话是独立动作；历史仅显示当前个人/工作区作用域。768px 以下导航使用 Kit 原生模态抽屉，768–1199px 默认 60px 短文字导航，1200px 起默认 248px，桌面折叠偏好与明暗外观本机保存。资料 1200px 以下使用原生抽屉，宽屏 336px 并排；资料/笔记直达、添加文件、未保存保护不变。服务状态只有页头一个入口；外观在导航底部。不用假账户、假模型选择或失效工具按钮填充尚未实现的功能。实施与验证范围见 [本批计划](../history/product-thinking-timeline.md)。

### 2026-09-08 Rust 布局验收决策

侧栏可辨识性修订：折叠导航仍显示图标及短文字，不以无文字的加号表示聊天目的地；第二个全局入口固定为「工作区」，进入 `/dashboard` 总览，具体工作区不从聊天历史推导成主导航。聊天目的地与「新对话」动作分别命名；工作区内创建会话标为「工作区新对话」。历史会话作为独立分区，工作区总览在该对象的局部导航之前。

用户已验收 W0 样稿；以下规则覆盖下表中 Rust 的旧壳规定，Next 本轮不改。Rust 应用采用 248px/60px 左导航、52px 上下文顶栏；账户位于导航底部，通知只出现一次。个人聊天顶栏不放分享/营销菜单，主阅读区上限 760px，输入区采用文本加单工具栏，个人聊天没有知识库入口。

768px 以下导航为抽屉，768–1199px 默认折叠，1200px 起可展开并保存桌面折叠偏好。工作区资料默认收起，资料/笔记入口直接打开对应分区；顶栏添加资料直接选择文件，选定后展开处理状态，取消选择不展开。收起面板不取消上传或清除笔记草稿；离开有未保存笔记的工作区时确认。现有笔记创建、列表、预览、删除能力保留。

设置/分享采用分类加内容布局，手机采用分类详情；公开、认证、管理、文档按任务适配。此决策按 W1–W5 分批落实，未迁移页不代表已完成；唯一完成路径仍遵循 §4。

W3 实施规则：设置桌面左分类右内容，手机 `/settings` 为分类列表、`?tab=` 为分类详情；`/settings/usage` 归入同一分类导航。未知 tab 显示个人资料，已有 billing 等深链有效。分享中心、访问日志、分析共用对象内分类导航，并保留返回该工作区的入口。公开知识库、作者、邀请采用轻量公共页头，不请求私人会话列表。会员/充值仍只跳转 `/pricing` 与 `#topup`。（本段设置、`/settings/usage`、分享中心导航与充值锚点条款已被 2026-09-29 IA 拓扑重构取代。）

W4 实施规则：管理页使用应用壳、局部管理导航和宽数据区，移动端局部导航可横向滚动；帮助首页与写作说明使用应用壳，其余公开说明、集成、认证、激活、配置及付款结果使用轻量公共壳。商业和法律页保留双语公共站点页头；应用中不保留旧 AppTopBar、全局分享菜单或营销页脚。有效路由和对象路径不变。（帮助首页、写作说明与集成的外壳条款已被 2026-10-12 帮助壳取代。）

| Shell | 何时 | 内容 |
|-------|------|------|
| **Marketing chrome** | pricing / legal / 首页 / 认证页 | 定价 · 本地 MCP · 帮助 · 法律 · 语言 · 进入应用（登录态换为「← 回到 {label}」；≤768px 收为菜单；客户端入口已下线 ADR-0013）；integrations 自 2026-10-12 归帮助壳 |
| **App top bar** | 仅项目上下文 `/chat/p/*` | 项目名 · 分享 · 资料/笔记面板开关；个人聊天页不渲染顶栏（窄屏只留 rail 开关）；通知与账户统一在 rail 底部用户菜单（2026-09-29） |
| **Chat shell** | `/chat*` | 左：全局「新对话」+ 最近（普通/工作区混排并标来源）+ Workspaces；中：快速聊天与本轮附件，无知识库开关；右：默认无持久栏 |
| **Dashboard main** | `/dashboard*` | 工作区总览；筛选 tab（全部/我的/收藏）；横切「分享访问」与「客户端」入口在工具栏；可复用 Chat shell 的业务栏，**无**百科主侧栏 |
| **Workspace chrome** | `/dashboard/:id*` | 左：该工作区 Sessions；中：同一个 Chat Canvas；右：工作区资料/笔记 + 本会话文件；标题 · 新建 · **分享**（T0 单胶囊单行为）· 通知 · 账户 |
| **Settings** | `/settings` | 模态（遮罩压暗+模糊；× 属于框体）；左导航分组「账户：个人资料/偏好/安全」「数据与信息：数据管理/法律与条款」+ 底部退出登录；右内容无内层卡片 |
| **深层工具页** | `/usage` | 应用壳，保留工作区左栏 + 页首「← 回到 {最近工作区}」（sessionStorage 记忆，缺省 `/chat`）（2026-09-29，取代旧 AppTopBar 规则；`/help` 与发行说明自 2026-10-12 归帮助壳） |
| **帮助壳** | `/help*`、`/integrations*`、`/en/help*` | 顶栏：品牌 · 帮助中心 / 搜索（Ctrl/⌘ K）/ 语言 / 登录态「← 回到 {label}」、匿名态「登录 · 进入应用」；左：帮助导航（分区可折叠）；中：正文 ≤760px；右：本页目录（≥1280px）；登录与匿名同一布局，不渲染业务左栏；<768px 帮助导航收为抽屉（2026-10-12） |
| **分享壳** | `/shares`、`/dashboard/:id/share` | 左栏 = 分享功能导航（← 回到 {最近工作区} · 分享总览 · 已分享项目/未分享项目，当前项目展开四个标签），**不是工作区左栏**；窄屏收为项目下拉 + 横向标签条 |
| **专注页** | `/pricing`（登录态）、`/checkout`、`/topup` | 无左栏无页头；定价右上 ×，收银台/充值左上「← 返回」 |
| **用户菜单** | rail 底部 | 首字头像（或 `avatar_url`）+ 用户名触发；头部邮箱；通知 · 用量查询 · 分享管理 · 帮助 ▸（帮助中心/本地 MCP/发行说明/上手指南/意见反馈）· 设置 · 退出登录；统一图标 + 左对齐；无 Admin |
| **Onboarding map** | 按需 | 弹窗；入口为用户菜单帮助 flyout「上手指南」+ 空状态，不占业务侧栏 |
| **Desktop shell** | 客户端 | 打开 → 云登录门（无 cloud_session 时）→ 工作台；抽屉「客户端设置」= 账户（云账户/余额）· 模型来源 · 数据 · 关于；栈管道诊断折叠收起，顶栏不设「已激活」胶囊。顶栏「账户」菜单 = **云身份**（名字/邮箱取 cloud session，不显示本机 B2C 内部账户，不显示订阅徽章）；退出登录 = `cloudLogout` + 回云登录门（不走 web `/login`，本机数据面会话不面向用户）；订阅/管理台探测仅 web |

**Rail pattern（Grok 式）**：多分区的设置/功能 surface 统一「左导航 + 右内容」——设置页、设置快开弹窗、分享弹窗、分享中心共用 `components/ui/nav-rail.tsx`（`NavRail`）+ AppModal `size="xl" bodyVariant="rail"`；单用途页（usage/analytics/help 长文）不强制。分享中心深链 `/share#api` 选中对应分区。

**Wayfinding**

- 顶栏品牌与全局「新对话」回 `/chat`；工作区总览由业务栏 Workspaces 进入。
- Chat Canvas 顶部用轻量上下文胶囊区分「本对话」与具体 Workspace，不使用 Quick/Workspace segmented mode。
- 全局最近混排普通与工作区对话；普通会话链 `/chat/:sid`，工作区会话链 `/dashboard/:id?session=:sid`。
- 工作区内应能感知「在某个 Workspace」；移动会话后时间线记录从哪一轮开始获得工作区上下文。
- 设置用 tab active；营销用 nav active。  
- 深度页优先对象内 sub-nav，不把设置项塞进业务 tab。

**顶级全局动作建议 ≤5 可见**: 分享 · 通知 · 账户（+ 可选「上手」弱样式）。客户端/升级不占顶栏——分别在 Dashboard 工具栏与分享组菜单。

---

## 6. Taxonomy（对外词）

| 用 | 不用（用户可见） |
|----|------------------|
| 对话 / 新对话 | 把默认入口叫「快聊模式」「轻量模式」 |
| **项目**（界面文案；实体仍是 Workspace） | 工作区（界面文案停用，仅开发者文档与 API）、notebook、org、资料库、工作台（2026-09-29） |
| **资料**（项目内文件） | 来源、内容源、文档库、持久资料库（2026-09-29） |
| 本会话文件 / 项目笔记 | 临时知识库、Quick 文件库、全局内容库、工作区笔记 |
| 基于本轮实际引用 | 用当前 UI 选择倒推历史回答范围 |
| 可分享名额 / **套餐档位** | 「token 套餐」作主商品（已废除）；「会员」停用（2026-09-29） |
| 充值 / 余额 | 仅写「模型调用余额」却链到设置且无法付 |
| 自有 Agent（云端 API / 本地 MCP）接入自定义能力 | 平台托管用户密钥（已废除 BYOK） |
| **云端 API**（内容托管云端、平台 Agent 查询）/ **本地 MCP**（内容本机、本地实例查询） | 把云端 `/api/v1/mcp` 端点单独叫「MCP 接入」造成双轨混淆（2026-10-14） |
| **云端密钥**（云端签发）/ **本地密钥**（本机实例签发） | 笼统称「API key」致两轨混淆（2026-10-14） |
| 官方模型（走余额） | 「平台 key」「代购 key」等内部词 |
| 分享访问 / 独立访客 | 代理、墙钟、RAG（中英不一致处改掉） |
| 所有者付费 | 裸 Owner-pays 无解释 |
| 上手 / 产品说明 | 把帮助标成「主导航」 |
| **帮助中心** / 帮助文章 | 文档中心、百科（入口文案）（2026-10-12） |
| **发行说明** | 更新日志、Changelog（中文界面）（2026-10-12） |

完整文案债见 `docs/copy-catalog/00-diagnosis.md`。
**品牌名（2026-09-29）**：产品名统一 `Context OS`；`Context-OS`（连字符）停用；`ContextLM` 仅指品牌/域名。应用内黑名单词：工作区、知识库（营销品类语境除外）、资料库、工作台、会员、承接——由 i18n 守卫与 `ux-audit` 执行。

---

## 7. Anti-patterns（本产品禁止）

1. **Help 伪装 Primary nav** — 百科主题常驻业务侧栏。（帮助壳内的帮助导航只在帮助页出现，不属此列，2026-10-12）  
2. **第三完成页** — 同任务第二套 checkout/支付 UI。  
3. **孤立页** — 有 route 无发现入口且不在 sitemap。  
4. **设置混进业务 tab** — 如把「账单」放进工作区主 tab。  
5. **无当前位置** — 弹窗连环无「返回/完整页」出口（AppModal fullPage 已是最低要求）。  
6. **按表建导航** — 按 DB 表或内部服务名生成用户菜单。  
7. **客户端买断主推** — 与 ADR-0010「客户端免费」冲突的主 CTA。  
8. **改导航不改本文** — Agent/人直接画入口。
9. **聊天前强制建 Workspace** — 把持久知识容器当成首问门禁。
10. **两套 Chat Canvas / quickchat AgentKind** — 用页面或执行管线复制来表达上下文差异。
11. **自动入库 / 自动搬家** — 未经显式确认把会话文件变成 Workspace 资料。
12. **模型与上下文捆绑** — 因移动会话、上传文件或开启联网而偷偷切主回答模型。
13. **用开关伪装能力边界** — 个人快速聊天展示知识库入口；工作区知识问答却以会话附件数决定是否可检索。
14. **成功提示代替业务结果** — 保存、接受邀请、支付到账、复制完成必须对应真实动作结果；页面跳转或按钮文字变化不代表任务完成。

---

## 8. 产品地图（onboarding）正确形态

| 项 | 规定 |
|----|------|
| 是什么 | 模块关系 + 上手步骤 + 链到 canonical |
| 不是什么 | App 信息架构的 primary sidebar |
| UI | `ProductGuideModal`；用户菜单帮助 flyout「上手指南」+ 空状态；完整说明可沉 `/help` |
| 主题 | 总览 · 先对话 · 会话文件 · 工作区持久知识 · 两种 LLM · 分享 · 客户端 · 用量查询（升级/充值） · 设置 · 相关入口 |

---

## 9. 变更流程

1. 改 §3–§5 与 §4 Canonical。  
2. 同步 `PRODUCT_IA_AUDIT.md` 若关闭审计项。  
3. 再改 `frontend_rust` 入口。  
4. 验证：每个新按钮的 `href` 落在 §4 表。
5. Chat-first 结构实现遵循 `docs/plans/2026-09-02-chat-first-conversation-workspace-design.md`；不得恢复已取代的 Workspace「快聊」tab。

**维护人**: 改导航的作者（solo 主干）。  
**下一修订触发**: Chat-first P0 实现反馈、全局最近信息密度验证，或合并单库分析路由时。
