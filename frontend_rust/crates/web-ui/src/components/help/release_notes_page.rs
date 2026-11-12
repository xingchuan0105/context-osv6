use crate::i18n::UiLocale;
use leptos::prelude::*;

/// D-REL release notes (Grok two-column: date rail | grouped entries).
/// Discipline: every product release appends one entry here — keep newest first.
pub struct ReleaseEntry {
    pub date: &'static str,
    pub group_zh: &'static str,
    pub group_en: &'static str,
    pub items_zh: &'static [&'static str],
    pub items_en: &'static [&'static str],
}

pub const RELEASE_NOTES: &[ReleaseEntry] = &[
    ReleaseEntry {
        date: "2026-11-12",
        group_zh: "工作台视觉",
        group_en: "Workspace visual",
        items_zh: &[
            "工作台改为白底分层：页面浅灰、主区与资料面板为白色卡片，用表面与圆角区分三栏，不再用通高分割线；空态显示本项目资料预览并直接打开原文，输入框固定在底部，引用编号改为软橙底 chip，输入框下方补充“回答由 AI 生成，请核对原文引用”的说明",
        ],
        items_en: &[
            "The workspace now separates surfaces: a light grey page with the main area and source panel as white rounded cards instead of full-height dividers; the empty state lists this project's sources with one-click preview, the composer sits at the bottom, citation numbers use a soft orange chip, and a note under the composer reminds readers that answers are AI-generated and should be checked against the cited sources",
        ],
    },
    ReleaseEntry {
        date: "2026-11-11",
        group_zh: "视觉体系",
        group_en: "Visual system",
        items_zh: &[
            "应用端切换到 White AI Workspace：纯白底、Inter 500 标题层级、8px 控件与 12px 卡片、橙色主按钮；认证页改为左侧说明加右侧表单，聊天空态显示当前项目、就绪资料数与检索模式，并提供三条示例问题；产品首页去掉纸张、宋体、点阵与裁切标记，手机端以同一份真实内容的文字摘录代替缩放截图",
        ],
        items_en: &[
            "The app now uses the White AI Workspace system: pure white surfaces, Inter 500 headings, 8px controls and 12px cards, an orange primary action; sign-in splits into a short product statement and the form, the empty chat states the current project, ready sources and retrieval mode with three example prompts, and the product homepage drops paper, serif, dot pattern and crop marks, showing a text excerpt of the same real content instead of a scaled desktop screenshot on phones",
        ],
    },
    ReleaseEntry {
        date: "2026-11-10",
        group_zh: "定位与首页",
        group_en: "Positioning & homepage",
        items_zh: &[
            "首页定位改为「全能个人知识库」：主张一个项目承载全部知识工作，突出 Chat / RAG / WebSearch、MCP / 云端 API、本地 MCP 与云托管，以及公开分享与按量计费",
        ],
        items_en: &[
            "The homepage is now positioned as an all-in-one personal knowledge base: one project for all your knowledge work, with Chat / RAG / WebSearch, MCP / Cloud API, Local MCP or cloud hosting, public sharing, and pay-as-you-go pricing",
        ],
    },
    ReleaseEntry {
        date: "2026-11-10",
        group_zh: "产品站首页",
        group_en: "Product homepage",
        items_zh: &[
            "首页改版为 Evidence Studio 校样编排：首屏突出免费注册与公开示例，新增证据链、285 篇公开语料、使用方式、双轨接入与资源目录，并优化手机阅读、按钮触控尺寸和键盘焦点",
        ],
        items_en: &[
            "The homepage now uses the Evidence Studio proof-sheet layout: sign-up and the public demo lead the hero, followed by the evidence chain, the 285-source public corpus, usage paths, dual-track integrations, and a resource index; mobile reading, button touch targets, and keyboard focus are improved",
        ],
    },
    ReleaseEntry {
        date: "2026-11-10",
        group_zh: "搜索收录",
        group_en: "Search visibility",
        items_zh: &[
            "聚合索引页（/compare、/scenarios、/integrations）的浏览器标题改用带实体词的长标题，左导航与卡片仍用短标题——此前这三页的标题只有「对比」「场景方案」两个字",
            "定价页加载中/失败文案改为仅在真发生时才输出，服务端 HTML 不再常驻「套餐方案加载失败」字样",
        ],
        items_en: &[
            "The collection index pages (/compare, /scenarios, /integrations) now use entity-rich titles in the browser tab title bar while navigation and cards keep the short labels — these three pages used to ship a two-character title",
            "The pricing page's loading and failure copy is emitted only when it actually happens, so the server-rendered HTML no longer always carries \"plans could not be loaded\"",
        ],
    },
    ReleaseEntry {
        date: "2026-11-08",
        group_zh: "分享与计费",
        group_en: "Sharing & billing",
        items_zh: &[
            "公开分享的付费身份改用项目所有者本人：此前经组织级密钥创建的项目，访客提问会失败并提示「未选择文档范围」",
            "访客每日预算只统计回答与向量化花费，不再把资料入库的索引开销算进去——导入一批资料不会再让公开问答停摆 24 小时",
        ],
        items_en: &[
            "Guest questions on a shared project now bill the project owner as a person; projects created through an org-scoped key used to fail every guest question with \"no document scope selected\"",
            "The owner daily budget counts answer and embedding spend only, so importing a library no longer pauses public Q&A for 24 hours",
        ],
    },
    ReleaseEntry {
        date: "2026-11-07",
        group_zh: "定位与内容",
        group_en: "Positioning & content",
        items_zh: &[
            "全站文案重写：定位收敛为「个人 AI 知识库与文档问答软件」，首页、帮助文档、选型对比与品牌站统一口径",
            "新增场景页「文档问答与 PDF 提问」（/scenarios/pdf-qa）：单份或多份 PDF 提问、引用回到原文段落、免登录公开链接分享",
            "选型对比同步 Google 于 2026 年 7 月将 NotebookLM 更名为 Gemini Notebook，并覆盖「国产替代 / 开源替代」两类需求",
            "对比页只保留可核验维度；删去未经核实的数据导出表述，改为「资料保存在项目内、可经 API 读取原文」",
        ],
        items_en: &[
            "Rewrote the public copy end to end: the positioning is now \"personal AI knowledge base and document Q&A software\", consistent across the home page, help docs, comparisons and the brand site",
            "New scenario page for document Q&A and PDF questions (/scenarios/pdf-qa): ask about one or many PDFs, trace citations back to the source passage, and share a public link that needs no sign-in",
            "The comparison pages now record Google's July 2026 rename of NotebookLM to Gemini Notebook and cover the \"domestic\" and \"open-source\" replacement intents",
            "Comparison pages keep only verifiable dimensions: the unverified data-export claim is replaced by \"sources stay in your project and the API reads the original text\"",
        ],
    },
    ReleaseEntry {
        date: "2026-11-06",
        group_zh: "注册与登录",
        group_en: "Sign-up & sign-in",
        items_zh: &[
            "修复注册被「请先同意条款」挡住：注册表单现在会提交当前发布的用户服务协议与隐私政策版本号，勾选同意即可正常开通账号",
            "注册页支持 ?next= 回跳：登录页的「注册」与注册页的「登录」互带目标页面，成功后直达该页（默认 /chat）",
            "记录首次落地的来源：注册时一并上报首触 UTM、外部来源与落地页，只用于运营归因，不影响注册结果",
            "登录、注册、找回密码页的语言钮只切换界面语言，不再跳到不存在的 /en/login、/en/register、/en/reset-password",
            "已下线的 /desktop 与 /en/desktop 改为服务端 301 永久跳转（分别到 / 与 /en），旧链接不再返回空页面",
        ],
        items_en: &[
            "Fixed sign-up being blocked by \"please agree to the terms\": the register form now submits the currently published Terms of Service and Privacy Policy versions, so ticking the consent box actually creates the account",
            "The register page honours ?next=: the login page's \"Register\" link and the register page's \"Log in\" link carry the destination, and a successful sign-up lands there (default /chat)",
            "First-touch attribution is recorded at sign-up: landing UTM parameters, external referrer and landing path are reported for analytics only and never affect whether registration succeeds",
            "On the login, register and reset-password pages the language switch now changes the interface locale only — it no longer links to non-existent /en/login, /en/register or /en/reset-password",
            "The retired /desktop and /en/desktop URLs now answer with a server-side 301 (to / and /en), so old links no longer return an empty page",
        ],
    },
    ReleaseEntry {
        date: "2026-10-22",
        group_zh: "模型与检索",
        group_en: "Models & retrieval",
        items_zh: &[
            "全部 LLM 路由升级至 DeepSeek-V4.1-Flash-1017：问答、入库、记忆与检索编排统一到同一模型版本",
            "网页搜索后端换成 DeepSeek 官方 Search API：一次请求直接返回带相关度与权威度评分的来源，检索更快、引用更稳（新闻垂直仍走原通道）",
        ],
        items_en: &[
            "All LLM routes moved to DeepSeek-V4.1-Flash-1017, so chat, ingestion, memory and retrieval orchestration share one model build",
            "Web search now uses DeepSeek's official Search API: one request returns sources scored for relevance and authority — faster retrieval and steadier citations (the news vertical keeps its existing channel)",
        ],
    },
    ReleaseEntry {
        date: "2026-10-16",
        group_zh: "本地部署",
        group_en: "Local deployment",
        items_zh: &[
            "本地部署新增「本地文件挂载」：Agent 可通过 MCP 工具 workspace.add_local_source 把本机文件直接挂入项目——保存修改后，下一次提问自动感知并整篇重编；文件被删则同步下架，绝不引用已不存在的内容（云端默认关闭，本地设 AVRAG_LOCAL_SOURCES_ENABLED 开启）",
            "新增「本地目录挂载」：workspace.add_local_dir 把整个目录挂入项目，往里丢文件自动入库、删文件自动下架——目录即资料集（同上，仅本地部署）",
        ],
        items_en: &[
            "Local deployments gain local file mounting: agents can bind a host file into a workspace via the MCP tool workspace.add_local_source — after you save an edit, the next query detects it and recompiles the document; a deleted file is evicted so answers never cite content that no longer exists (off on cloud; enable with AVRAG_LOCAL_SOURCES_ENABLED locally)",
            "New local directory mounting: workspace.add_local_dir mounts a whole directory on a workspace — dropped files index automatically, removed files are evicted, so the directory itself acts as the document set (same flag; local deployments only)",
        ],
    },
    ReleaseEntry {
        date: "2026-10-15",
        group_zh: "分享",
        group_en: "Sharing",
        items_zh: &[
            "公开分享页新增资料勾选面板：每份资料可勾选、支持全选，提问只检索勾选范围（默认全选 = 项目全部资料）",
            "修复公开分享页问答：访客提问不再被「请先选择文档范围」拦截；资料列表与会话改为独立滚动，翻阅长列表不再顶开会话",
            "修复模型供应商下架 DeepSeek-V4-Flash 导致的问答 500：全部 LLM 路由切换至 DeepSeek-V4.1-Flash",
        ],
        items_en: &[
            "Public shared pages gain a document-scope picker: per-document checkboxes and select-all — questions retrieve only the checked documents (default: everything)",
            "Fixed public shared-workspace Q&A: visitor questions no longer hit the \"select a document scope\" dead end; the document list and chat now scroll independently",
            "Fixed the Q&A 500 caused by the provider delisting DeepSeek-V4-Flash: all LLM routes moved to DeepSeek-V4.1-Flash",
        ],
    },
    ReleaseEntry {
        date: "2026-10-15",
        group_zh: "分享",
        group_en: "Sharing",
        items_zh: &[
            "分享中心「链接与权限」新增「访客免登录提问」开关：勾选后任何拿到链接的人无需注册即可提问（对应项目公开档），可设每位访客每日问题上限（默认 10，0 为不限）",
            "修复分享中心「云端 API」页签在宽屏下的表单错位问题",
        ],
        items_en: &[
            "Share center's link tab gains a \"Guest Q&A without sign-in\" toggle: anyone with the link can ask without an account (the workspace's public level), with an optional per-visitor daily cap (default 10, 0 = unlimited)",
            "Fixed the garbled form layout on the share center's Cloud API tab at wide viewports",
        ],
    },
    ReleaseEntry {
        date: "2026-10-15",
        group_zh: "对比与场景",
        group_en: "Comparisons & scenarios",
        items_zh: &[
            "新增 4 个竞品对比页（Notion AI / NotebookLM / ima / Obsidian + AI 插件）与「场景方案」索引 /scenarios 及 3 个场景页：论文/文献库问答、对外公开知识库问答、给 Agent 接入的可检索知识库",
            "每页挂官方公开示例库（Ontology 教学/工程实践语料），打开即可现场提问；首页「现在就能看到」首卡直达该示例库",
        ],
        items_en: &[
            "Four new comparison pages (Notion AI / NotebookLM / ima / Obsidian + AI plugins) plus the /scenarios index with three playbooks: paper & literature Q&A, public knowledge-base Q&A, and an agent-facing searchable knowledge base",
            "Each page links the official public demo workspace (Ontology teaching & engineering practice corpus), askable on the spot; the homepage's first live link now goes straight to it",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "对比",
        group_en: "Comparisons",
        items_zh: &[
            "新增「对比」索引页 /compare：首篇为检索范式对比（向量检索 / 知识图谱 / PageIndex 式 vs 本产品的 Jev 编译式检索）",
        ],
        items_en: &[
            "New comparison index at /compare — first page contrasts retrieval paradigms (vector / knowledge-graph / PageIndex-style vs our compiled Jev retrieval)",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "Agent 接入",
        group_en: "Agent access",
        items_zh: &[
            "新增 `GET /api/v1/mcp/manifest`：匿名可读的能力清单端点，返回与 `tools/list` 同源的工具目录，并按 `workspace` / `account` / `user_session` 标注每个工具的凭证范围",
        ],
        items_en: &[
            "New `GET /api/v1/mcp/manifest`: an anonymous-readable capability manifest returning the same tool catalog as `tools/list`, with each tool's credential scope (`workspace` / `account` / `user_session`)",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "帮助中心",
        group_en: "Help center",
        items_zh: &[
            "新增「Agent 快速接入」（zh/en）：三步把项目接进 Agent，附可直接粘贴给 Cursor / Claude 的接入指令块",
            "站点 robots.txt 与 sitemap.xml 改由应用按文档清单生成，与帮助页同源",
        ],
        items_en: &[
            "New Agent quickstart (zh/en): connect a project to an agent in three steps, with a paste-ready instruction block for Cursor / Claude",
            "robots.txt and sitemap.xml are now generated by the app from the docs manifest, same source as the help pages",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "集成",
        group_en: "Integrations",
        items_zh: &[
            "新增 10 个客户端接入页：Trae、WorkBuddy（腾讯）、Cherry Studio、ChatWise、通义灵码，及模型厂自研 harness——Kimi Code、MiniMax Code、Qwen Code、ZCode、DeepSeek Harness；云端项目走远程 MCP / mcp-remote 桥接，本地内容走 context-os-mcp stdio",
        ],
        items_en: &[
            "Ten new client integration pages: Trae, WorkBuddy (Tencent), Cherry Studio, ChatWise, Tongyi Lingma, plus model-vendor harnesses — Kimi Code, MiniMax Code, Qwen Code, ZCode, DeepSeek Harness; cloud projects connect via remote MCP or an mcp-remote bridge, local content via context-os-mcp stdio",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "产品站",
        group_en: "Product site",
        items_zh: &[
            "首页扩为完整公开产品页：能力说明、Agent 接入双轨（云端 API / 本地 MCP）、公开内容面入口（帮助、访客问答说明、选型对比、发行说明）与显式「进入应用」入口，匿名访问即可完整浏览",
        ],
        items_en: &[
            "The homepage is now a complete public product page: capabilities, the two agent-integration tracks (Cloud API / Local MCP), entry points into the public content surface (help, guest Q&A, comparison, release notes), and an explicit app entry — fully browsable without signing in",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "通知",
        group_en: "Notifications",
        items_zh: &[
            "通知抽屉新增「全部标为已读」与「全部/未读」过滤；未读条目带蓝点与底色，已读条目降灰",
            "通知条目点击打开详情弹窗，展示完整标题、正文与时间，打开即置读；列表正文按两行预览，长文不再截断丢失",
        ],
        items_en: &[
            "The notification drawer gains Mark all as read and an All/Unread filter; unread rows carry an accent dot and tint, read rows dim",
            "Clicking a notification opens a detail dialog with the full title, body, and timestamp, and marks it read; the list previews two lines of body text instead of truncating",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "项目资料管理",
        group_en: "Project sources",
        items_zh: &[
            "资料条目新增 ⋮ 溢出菜单：「重命名来源」与「移除来源」收进同一菜单，行内不再常驻删除按钮；重命名直接生效并保存",
            "资料面板新增「按主题分组」：一次调用基于已编译的六维文档标签把资料归成可折叠的主题组，组名由 AI 生成并保存在项目上；分组后新上传的资料自动尾随平铺；点「取消分组」回到平铺列表",
            "分组支持组级勾选：组头勾选框一键圈选/取消整组检索范围，含半选态",
        ],
        items_en: &[
            "Each source row gains an overflow menu folding Rename and Remove together — the always-visible delete button is gone; renames apply and persist immediately",
            "Sources panel gains Group by topic: one call clusters sources into collapsible groups from the compiled six-axis document labels, with AI-generated names saved on the project; sources uploaded afterward trail the list ungrouped; Clear grouping returns to the flat list",
            "Groups support group-level selection: the header checkbox selects or clears an entire group's retrieval scope, with an indeterminate state",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "修复与打磨",
        group_en: "Fixes and polish",
        items_zh: &[
            "修复匿名访问定价页「套餐方案加载失败」：套餐目录改为公开数据，未登录也可查看价格",
            "修复页头折叠按钮在宽屏可见但点击无效：该按钮本属窄屏菜单，现宽屏下正确隐藏",
            "项目资料列表新增全选框：表头勾选一键全选/全取消检索范围，支持半选态；勾选框尺寸从 24px 收敛到 15px，与文件名比例协调",
        ],
        items_en: &[
            "Fixed anonymous pricing visits failing with \"plan catalog failed\": the plan catalog is now public data, so prices render before sign-up",
            "Fixed the header collapse button showing on wide screens but doing nothing: it belongs to the narrow-screen menu and is now correctly hidden there",
            "Project sources list gains a select-all header checkbox for the retrieval scope (all/none toggle with an indeterminate state); checkboxes shrink from 24px to 15px to match the filename text",
        ],
    },
    ReleaseEntry {
        date: "2026-10-14",
        group_zh: "接入方式",
        group_en: "Access tracks",
        items_zh: &[
            "外接 Agent 的接入方式按「内容在哪」拆为两条线：云端 API（内容托管云端、平台 Agent 执行查询）与本地 MCP（内容留在本机、本地实例处理，仅 Jev 评判可按需出本机且密钥可自配）",
            "分享中心页签由「API 访问」更名「云端 API」；其中签发的密钥改称「云端密钥」，本机实例签发的称「本地密钥」——不再混用「API key」一词",
            "新增本地 MCP 文档（/integrations/mcp）：context-os-mcp stdio 接入、Jev 三种凭证方式、本地内容分享须先上传云端项目",
            "接入 Cursor / Claude Desktop 改为双路径配方：云端项目填远程 MCP 地址，本机内容走 stdio 本地实例",
            "Agent API 参考（/help/api-access/agents）升级为双轨协议事实源：补充 jev.* 与 llm.forward 本地工具目录",
            "帮助壳顶栏补「定价」入口：文档页不再只有返回链，定价页两跳内可达",
        ],
        items_en: &[
            "External-agent access splits into two tracks by where content lives: Cloud API (hosted content, queries run by the platform agent) and Local MCP (content stays on your machine, a local instance does the work — only Jev verdicts may leave, with keys you choose)",
            "The share-center tab renamed from API access to Cloud API; its keys are now called cloud keys, while keys issued by your own instance are local keys — no more ambiguous \"API key\"",
            "New Local MCP guide (/integrations/mcp): context-os-mcp stdio setup, three Jev credential options, and sharing local content means uploading to a cloud project first",
            "Cursor / Claude Desktop recipes now offer both paths: remote MCP URL for cloud projects, stdio context-os-mcp for on-machine content",
            "The Agent API reference (/help/api-access/agents) is now the two-track protocol source of truth, including the jev.* and llm.forward local tool catalog",
            "Help shell gains a Pricing entry in the top bar: doc pages are no longer a dead end — pricing is within two hops",
        ],
    },
    ReleaseEntry {
        date: "2026-10-12",
        group_zh: "帮助中心",
        group_en: "Help center",
        items_zh: &[
            "帮助中心重做：所有帮助页统一为带左侧导航、面包屑、页内目录和上一篇/下一篇的文档版式，不再每页一套外框",
            "帮助搜索升级为全文搜索：Ctrl/⌘+K 呼出，搜正文而不只搜卡片标题，支持上下键选择",
            "帮助内容改由仓库 Markdown 驱动：每篇文章自动生成 .md 版本（如 /help/projects/upload.md），/llms.txt 由同一份清单生成，不再维护手写副本",
            "文档覆盖面补齐：新增快速上手、个人对话与项目的区别、附件、引用、上传资料、分享计费、用量与费用、故障排查（资料失败/缺少依据/被拦截/余额）等 19 篇",
            "修复语言切换断链：英文帮助页不再 404，缺译文章回退中文并提示；桌面客户端相关旧叙述全部移除",
            "分享中心新增「API 访问」页签：创建工作区 API 密钥（明文仅显示一次）、生成 Agent 接入包、铸造短期令牌、撤销密钥",
        ],
        items_en: &[
            "Help center rebuilt: every help page now shares one documentation layout with left navigation, breadcrumbs, an on-page TOC, and prev/next links — no more one-off shells",
            "Help search is now full-text: press Ctrl/⌘+K, search article bodies not just card titles, and pick results with the arrow keys",
            "Help content is driven by repo Markdown: every article gets a generated .md twin (e.g. /help/projects/upload.md) and /llms.txt is generated from the same manifest — no more hand-maintained copies",
            "Coverage filled out: 19 articles including quickstart, personal chat vs projects, attachments, citations, uploading, sharing billing, usage and cost, and troubleshooting (failed sources, missing evidence, blocked prompts, balance)",
            "Fixed language-switch dead links: English help pages no longer 404, untranslated articles fall back to Chinese with a notice, and all desktop-client copy is removed",
            "New API access tab in the share center: create workspace API keys (plaintext shown once), generate an Agent Pack, mint short-lived tokens, and revoke keys",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "对话体验",
        group_en: "Conversation UX",
        items_zh: &[
            "引用可点开：回答中的引用标号与底部来源卡现在显示真实文件名，点击即可在右侧资料面板打开原文预览",
            "回答下方不再出现工具原始数据：检索载荷属内部诊断信息，历史消息中残留的旧数据同步不再上屏",
            "修复滚轮上滚被拉回的问题：回答流式期间向上滚动立即解除跟随，阅读位置不再被新内容打断；滚回底部仍恢复跟随",
            "回答打字机上屏提速：流式渲染由逐字事件改为按节奏合并刷新，长回答不再逐字卡顿；网络传输的消息块同步加大",
            "修复「新对话」在项目页内点击无反应的问题：新对话按钮统一回到主对话页（全局动作）；项目内开新对话点击项目名即可",
            "引用卡收窄为单行：摘录 + 文件名·页码同行展示，整卡点击即弹出原文预览，不再需要单独按钮",
            "旧消息里的失效引用自动修复：整文阅读类引用曾把临时窗口编号当来源，现在历史会话重新打开即可正确展示与跳转",
            "工具结果卡区域整体移除：检索过程统一由「已思考」条承载",
            "消息不再显示「我」「助手」文字标签：你的提问收进右侧淡色气泡，回答保持全宽正文，靠气泡位置与底色区分说话人",
            "左侧栏记录行高统一：聊天记录与项目记录现在同样紧凑（行高、字号、间距一致），聊天区与列表之间多余的空隙一并消除",
            "项目自动命名更直观：未命名项目现在以第一份上传资料的文件名命名；自己改过名的项目不会被覆盖",
            "资料正文不再被安全标记误屏蔽：此前检索片段因文中出现提示词相关词汇被整段隐藏，导致回答声称「搜到但不可见」；现改为多信号加权判定，正常文档（含讨论 AI、代码的论文）不再误伤",
            "安全判定更聪明、更不误伤：攻击意图与内容载荷现由模型在资料入库编译时和你的提问发出时分别判定——讨论注入攻击、系统提示词写法的正常提问与文档不再被拦截，而真正的注入载荷会在入库时被标记、检索时被隔离",
            "对话区不再局促：聊天画布由固定 760px 改为弹性宽度——保证至少 960px、随窗口最大放宽到 1120px，宽屏下的两侧大块留白明显收窄，个人对话与项目对话同样生效",
            "用量统计重做：去掉订阅制留下的 5 小时/7 天限额窗口，改为按量付费视角——近 24 小时/近 7 天/近 30 天三档时段可选，按模型分列请求数、输入输出 Tokens 与真实扣费金额，并附按日堆叠用量图",
            "集成页一页双面：MCP / Cursor / Claude Desktop 接入页新增「复制 Markdown」按钮与 .md 地址（如 /integrations/mcp.md）——人读 HTML、Agent 抓 Markdown，内容与页面同源不漂移，llms.txt 已指向 Markdown 版",
        ],
        items_en: &[
            "Citations are now openable: reference numbers and source cards show the real file name, and clicking opens the source preview in the side panel",
            "Raw tool payloads no longer render under answers: retrieval output is internal diagnostics, and stale data left in older messages stops appearing too",
            "Fixed the scroll-up fight while streaming: scrolling up releases auto-follow immediately so your reading position holds; scrolling back to the bottom re-engages it",
            "Answer typing is faster: streaming render now coalesces to a cadence instead of repainting per token event, so long answers no longer stutter; streamed message chunks are larger too",
            "Fixed New chat doing nothing inside a project page: the button now always returns to the main chat page (global action); to start a chat inside a project, click the project name",
            "Citation cards are now a single line: excerpt plus file name and page side by side, and the whole card opens the source preview — no separate button needed",
            "Broken citations in older messages heal automatically: whole-document reads had stored a temporary window id as the source; reopening a past conversation restores correct display and navigation",
            "The tool-card area is removed entirely: retrieval progress is carried by the \"Thought\" bar",
            "Messages no longer show \"You\"/\"Assistant\" text labels: your questions sit in a tinted right-aligned bubble while answers stay full-width — speaker is told by bubble position and color",
            "Sidebar record rows are now uniform: chat and project records share the same compact height, font size, and spacing, and the extra gap below the chats heading is gone",
            "Project auto-naming is more intuitive: an unnamed project now takes the file name of its first uploaded source; a project you renamed yourself is never overwritten",
            "Document content no longer gets masked by the safety guard by mistake: retrieved chunks used to be hidden wholesale for merely mentioning prompt-related words, so answers claimed evidence was found but invisible; redaction now requires multiple weighted signals, sparing legitimate docs (AI and code papers included)",
            "Safety judgments are smarter and misfire less: attack intent and content payloads are now judged by the model — at document ingest compile time and when you send a question — so asking about prompt injection or system-prompt best practices works normally, while real payloads get flagged at ingest and suppressed at retrieval",
            "The conversation area is no longer cramped: the chat canvas is now fluid instead of fixed at 760px — at least 960px, widening with the window up to a readable 1120px cap, so the wide dead margins on large screens shrink; applies to personal and project chats alike",
            "Usage stats rebuilt: the subscription-era 5-hour/7-day quota windows are gone, replaced by a pay-as-you-go view — Last 24h / Last 7 days / Last 30 days presets, a per-model table of requests, input/output tokens and actual billed cost, plus a daily stacked usage chart",
            "Integration pages are now dual-sided: the MCP / Cursor / Claude Desktop guides gained a Copy Markdown button and a .md twin URL (e.g. /integrations/mcp.md) — humans read the HTML while agents fetch clean Markdown generated from the same content source, and llms.txt now points at the Markdown twins",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "检索可靠性",
        group_en: "Retrieval reliability",
        items_zh: &[
            "超长资料读不完时可接着读：整文直读因长度上限收尾后，回答下方出现「继续检索」按钮，一键从中断处续读剩余部分",
            "对勾选资料问「这篇讲了什么」「这几篇各讲什么」时，检索由语义判定改走整文顺序直读（单篇或多至四篇逐篇），不再先走标签路由，整文类提问不再绕路空转",
            "修复阅读文档正文时证据丢失的问题：检索代理读取的正文窗口此前不会计入证据，导致长文问题被误报「未找到」；现在已读内容如实进入回答并可引用",
            "检索在步数预算耗尽时不再空手而归：已读到的内容按部分覆盖交付，并在内部工作日志中标注遍历未完成",
        ],
        items_en: &[
            "Long documents can now be resumed: when a whole-document read stops at the traversal cap, a \"Continue retrieval\" button appears under the answer to pick up where it left off",
            "Asking \"what is this about\" or \"summarize each\" on selected documents now routes by a semantic verdict to a straight-through body read (one doc, or per-doc up to four) — no tag routing, so whole-document questions stop burning rounds on empty routes",
            "Fixed read-window evidence being dropped: document bodies the retrieval agent read were never counted as evidence, so long-document questions were wrongly reported as \"nothing found\"; read content now feeds the answer and stays citable",
            "Retrieval stopped by the step budget no longer returns empty-handed: collected evidence ships as partial coverage, flagged in the internal work log as an incomplete traversal",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "资料处理",
        group_en: "Source ingestion",
        items_zh: &[
            "资料处理进度改为实时推送：上传后状态与管道阶段变化即时更新，不再需要等待数秒刷新；推送通道不可用时自动退回原有刷新方式",
            "资料上传后不再只显示「处理中」：现在按管道阶段展示进展（解析校验、结构映射、分块写入、索引构建、特征编译），特征编译阶段附带完成计数（如 78/130）",
        ],
        items_en: &[
            "Ingestion progress is now pushed in real time: status and pipeline-stage changes update instantly after upload instead of waiting for periodic refresh; if the push channel is unavailable the previous refresh behavior resumes automatically",
            "Uploads no longer sit behind a bare \"Processing\": the sources panel now names the pipeline stage (parsing, structuring, chunking, indexing, facet compile) and shows a live count during facet compile (e.g. 78/130)",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "思考过程",
        group_en: "Thinking panel",
        items_zh: &[
            "修复思考过程条流式期间无法收起的问题：手动开合不再被后续事件回弹",
            "过程步骤改为概述式文案（如「正在检索项目文档」「命中 12 条」），不再上屏内部阶段标识；连续同类动作合并计数",
        ],
        items_en: &[
            "Fixed the thinking bar refusing to stay collapsed mid-stream: manual toggles no longer bounce back on the next event",
            "Progress steps now read as summaries (e.g. \"Retrieving project documents\", \"12 hits\") instead of internal stage ids; consecutive same-kind actions collapse into one counted row",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "可读性",
        group_en: "Readability",
        items_zh: &[
            "次级文字对比度提至 WCAG AA：说明、标签、侧栏分区标题等浅灰文字在明暗主题下均达到 4.5:1",
        ],
        items_en: &[
            "Secondary text contrast raised to WCAG AA: captions, labels, and rail section headers now meet 4.5:1 in both light and dark themes",
        ],
    },
    ReleaseEntry {
        date: "2026-10-11",
        group_zh: "分享中心",
        group_en: "Share center",
        items_zh: &[
            "分享中心对接真实服务契约：链接/统计/访问日志恢复读取，开链、复制、撤销全链路可用",
        ],
        items_en: &[
            "Share center now speaks the real service contract: link, analytics, and access logs load again; enable, copy, and revoke work end to end",
        ],
    },
    ReleaseEntry {
        date: "2026-10-10",
        group_zh: "对话编辑",
        group_en: "Chat editing",
        items_zh: &[
            "用户消息支持「编辑并重发」：修改后以新内容续问，其后历史在服务端真实截断（带丢弃条数确认）",
            "接口层错误提示可诊断：接口返回页面/非数据、网络不可达分别给出明确文案",
        ],
        items_en: &[
            "Edit & resend on your own messages: resend replaces the turn and truly truncates later history server-side (with a discard-count confirmation)",
            "Transport errors are now diagnosable: non-JSON endpoints and unreachable backends get distinct messages",
        ],
    },
    ReleaseEntry {
        date: "2026-10-09",
        group_zh: "界面修复与语言覆盖",
        group_en: "UI fixes & locale coverage",
        items_zh: &[
            "管理后台整面中英双语；帮助中心长文指南补齐英文版",
            "修复分享、帮助、用量等页面主内容被挤出视口的布局回归",
            "顶栏图标垂直对齐、文档名与状态行左缘对齐，分段页签与页头入口圆角收敛",
        ],
        items_en: &[
            "Admin console is fully bilingual; the long-form help guide now ships in English",
            "Fixed a layout regression that pushed main content below the viewport on share, help and usage pages",
            "Top-bar icons are vertically centered; file names align with status rows; segmented tabs and header entries use softer corners",
        ],
    },
    ReleaseEntry {
        date: "2026-09-29",
        group_zh: "信息架构与导航",
        group_en: "IA & navigation",
        items_zh: &[
            "左栏统一为项目 + 个人对话双区；通知移入底部用户菜单抽屉",
            "设置改为 Grok 式模态，覆盖在原页之上",
            "Cmd/Ctrl+K 全局搜索命令面板：分组结果、最近会话与常用命令",
            "404、定价、收银台、充值等页面统一为应用壳 / 专注壳 / 公开壳三套外框",
        ],
        items_en: &[
            "Left rail unified into Projects + personal chats; notifications moved into the bottom user-menu drawer",
            "Settings is now a Grok-style modal layered over the current page",
            "Cmd/Ctrl+K global command palette: grouped results, recent sessions and common commands",
            "404, pricing, checkout and top-up pages now use one of three shells: app, focus or public",
        ],
    },
    ReleaseEntry {
        date: "2026-09-29",
        group_zh: "对话与可达性",
        group_en: "Chat & accessibility",
        items_zh: &[
            "回答过程指示合并为一条可折叠「已思考 · 用时」条，操作行只留复制 / 重新生成 / 反馈",
            "登录、注册与重置密码：密码可切换显示 / 隐藏，注册不再要求重复输入",
            "删除会话、离开未保存笔记统一为应用内确认框",
            "触控目标全站 ≥24px，动效遵循系统减弱动效偏好",
        ],
        items_en: &[
            "Streaming progress collapses into a single \"Thought · elapsed\" bar; the action row keeps copy / regenerate / feedback only",
            "Sign-in, sign-up and reset forms: passwords can be shown or hidden; sign-up no longer asks for confirmation",
            "Deleting a conversation or leaving an unsaved note now uses in-app confirmation dialogs",
            "Touch targets are at least 24px everywhere; motion respects the reduced-motion preference",
        ],
    },
    ReleaseEntry {
        date: "2026-09-29",
        group_zh: "计费与公开页",
        group_en: "Billing & public pages",
        items_zh: &[
            "定价 / 收银台 / 充值拆分为独立页：套餐页只选档，通道与协议在收银台完成",
            "用量页展示订阅卡、钱包卡与趋势图（含坐标与悬停数值）",
            "匿名首页改为轻量产品页；桌面客户端公开入口下线",
        ],
        items_en: &[
            "Pricing, checkout and top-up are now separate pages: pick a plan first, then complete channel and terms at checkout",
            "Usage page shows subscription card, wallet card and a trend chart with axes and hover values",
            "Anonymous landing is now a lightweight product page; the desktop client entry is retired",
        ],
    },
    ReleaseEntry {
        date: "2026-09-28",
        group_zh: "分享与笔记",
        group_en: "Sharing & notes",
        items_zh: &[
            "分享中心升级为单页：开关、有效期、链接、成员邀请、访问趋势与活动记录",
            "笔记编辑器改为弹窗富文本（标题 / 加粗 / 斜体 / 列表 / 链接），支持继续编辑",
            "公开分享页与应用会话列表完全隔离",
        ],
        items_en: &[
            "Share center is now a single page: enable switch, validity, link actions, member invites, access trend and activity",
            "Note editor is now a rich-text dialog (headings, bold, italic, lists, links) with edit-in-place support",
            "Public share pages are fully isolated from private session history",
        ],
    },
    ReleaseEntry {
        date: "2026-09-28",
        group_zh: "账户与反馈",
        group_en: "Account & feedback",
        items_zh: &[
            "账户菜单新增帮助分组：帮助中心、发行说明与意见反馈",
            "意见反馈弹窗：分类（一般意见 / 报告问题）+ 描述，直达平台收件箱",
        ],
        items_en: &[
            "Account menu gains a Help group: help center, release notes and feedback",
            "New feedback dialog: category (general / bug report) plus description, delivered to the platform inbox",
        ],
    },
];

/// 帮助壳内渲染的发行说明正文（标题/导语 + 条目流）。
/// locale 由路由前缀决定，与用户偏好无关。
#[component]
pub fn ReleaseNotesBody(locale: UiLocale) -> impl IntoView {
    let t = move |key: &'static str| crate::i18n::lookup(locale, key);
    let is_en = locale == UiLocale::En;
    view! {
        <article class="help-doc release-notes" data-testid="release-notes-page">
            <header class="help-doc-head">
                <h1>{t("releaseNotes.title")}</h1>
                <p class="help-doc-lede">{t("releaseNotes.subtitle")}</p>
            </header>
            <main class="release-notes-list">
                {RELEASE_NOTES
                    .iter()
                    .map(|entry| {
                        let group = if is_en { entry.group_en } else { entry.group_zh };
                        let items: Vec<&'static str> = if is_en {
                            entry.items_en.to_vec()
                        } else {
                            entry.items_zh.to_vec()
                        };
                        view! {
                            <section class="release-entry" data-testid="release-entry">
                                <div class="release-date">{entry.date}</div>
                                <div class="release-body">
                                    <h2 class="release-group">{group}</h2>
                                    <ul class="release-items">
                                        {items
                                            .into_iter()
                                            .map(|item| view! { <li>{item}</li> })
                                            .collect::<Vec<_>>()}
                                    </ul>
                                </div>
                            </section>
                        }
                    })
                    .collect::<Vec<_>>()}
            </main>
        </article>
    }
}
