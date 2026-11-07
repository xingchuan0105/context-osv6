use crate::components::help::json_ld::{OrganizationJsonLd, SoftwareApplicationJsonLd};
use crate::components::ui::{CosButton};
use crate::components::legal::legal_pages::LegalFooterLinks;
use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

struct HomeCopy {
    seo_title: &'static str,
    seo_description: &'static str,
    h1: &'static str,
    subtitle: &'static str,
    updated: &'static str,
    /// 能力分区标题 + (小节标题, 正文)
    capabilities_title: &'static str,
    capabilities: &'static [(&'static str, &'static str)],
    /// Agent 接入双轨分区标题 + (轨名, 说明, 链接文案, href)
    agent_title: &'static str,
    agent_lead: &'static str,
    agent_tracks: &'static [(&'static str, &'static str, &'static str, &'static str)],
    /// 公开面入口分区标题 + (链接文案, href, 一句说明)
    live_title: &'static str,
    live_links: &'static [(&'static str, &'static str, &'static str)],
    cta_enter: &'static str,
    cta_pricing: &'static str,
    cta_help: &'static str,
    canonical: &'static str,
}

const HOME_ZH: HomeCopy = HomeCopy {
    seo_title: "Context OS（ContextLM 旗下）— 个人 AI 知识库与文档问答软件",
    seo_description: "个人知识库软件：导入文档直接提问，答案附带原文出处（PDF 文档附页码）；项目可生成免登录公开链接供访客提问；支持 Cursor、Claude 等 Agent 经 API 与 MCP 接入。",
    h1: "Context OS（ContextLM 旗下）— 个人 AI 知识库与文档问答软件",
    subtitle: "将分散的资料构建为个人知识库：自主提问核对原文，开放公开链接供访客免登录问答，或接入 Cursor、Claude 等外部 Agent。",
    updated: "页面说明更新日期：2026-11-07",
    capabilities_title: "核心功能",
    capabilities: &[
        ("文档入库与资料问答", "上传 PDF、Office 文档或粘贴网页链接；提问限定在项目范围内检索，回答标注原文段落引用。"),
        ("项目分享与免登录问答", "项目支持生成公开链接，访客免登录浏览与提问；问答费用由项目所有者承担，支持设置每日提问限额。"),
        ("外部 Agent 接入", "将项目接入 Cursor、Claude Code 等编程工具：云端项目调用云端 API，本地资料调用本地 MCP。"),
        ("差异化特点", "文档入库即完成分面编译索引，同一项目同时服务个人研究、公开访客与外部 Agent。"),
    ],
    agent_title: "接入外部 Agent：双轨支持",
    agent_lead: "依据资料存储位置选择接入方式，两轨共用项目工具接口。",
    agent_tracks: &[
        ("云端 API", "项目托管云端，在分享中心创建云端密钥，Agent 通过标准 MCP 端点完成入库、检索与问答。", "云端 API 接入指南", "/help/api-access"),
        ("本地 MCP", "资料留存个人设备：运行 context-os-mcp 向外部 Agent 开放本机项目，仅模型调用出本机。", "本地 MCP 接入指南", "/integrations/mcp"),
        ("Agent API 参考", "面向外部 Agent 的工具目录、鉴权机制与错误码完整规范。", "Agent API 文档", "/help/api-access/agents"),
    ],
    live_title: "公开示例与体验",
    live_links: &[
        ("官方公开示例项目", "/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f", "工程实践语料公开项目：打开即可浏览、免登录现场提问。"),
        ("工程实践深库（285 篇）", "/shared/kb/db5ce973-a03c-4049-84f1-94900051156a", "大规模工程实践资料库：285 份语料支持全量勾选，现场验证检索覆盖度与引用密度。"),
        ("帮助中心", "/help", "本站文档体系即为结构化内容范例：每篇文档提供 Markdown 原文。"),
        ("访客问答机制", "/help/sharing/owner-pays", "项目所有者承担模型费用，外部访客免登录即可对公开项目提问。"),
        ("选型对比", "/compare", "固定维度选型参考：涵盖 NotebookLM、腾讯 ima 等竞品对比与编译式检索范式说明。"),
        ("场景方案", "/scenarios", "覆盖单篇与多篇 PDF 文档问答、论文库横向对比、公开免登录知识库与 Agent 接入方案。"),
        ("发行说明", "/help/release-notes", "记录产品各版本的功能更新与改进项。"),
    ],
    cta_enter: "进入应用",
    cta_pricing: "查看定价",
    cta_help: "浏览帮助中心",
    canonical: "/",
};

const HOME_EN: HomeCopy = HomeCopy {
    seo_title: "Context OS by ContextLM — a personal AI knowledge base that agents can query",
    seo_description: "Personal knowledge base software: ingest documents and receive answers cited to source; share projects for guest questions without account sign-in; connect agents via Cloud API or Local MCP.",
    h1: "Context OS by ContextLM — searchable, shareable personal knowledge base software",
    subtitle: "Turn scattered documents into a project knowledge base: ask questions with citations, share public links for guest questions without sign-in, or connect external agents.",
    updated: "Page copy last updated: 2026-11-07",
    capabilities_title: "What it does",
    capabilities: &[
        ("Document ingestion and Q&A", "Upload files or web links as sources; questions search inside a project and answers cite original text."),
        ("Project sharing and guest Q&A", "Generate a public link for a project; guests browse and ask questions without an account; the owner covers model usage."),
        ("Connect external agents", "Connect projects to agents like Cursor or Claude: hosted content uses Cloud API; on-device content uses Local MCP."),
        ("Core differences", "Ingested documents form a structured retrieval surface; one project serves personal research, guest readers, and external agents (see comparisons)."),
    ],
    agent_title: "Connect your agent: two tracks",
    agent_lead: "Select an integration path by content location; both tracks share the project tool catalog.",
    agent_tracks: &[
        ("Cloud API", "Projects live in the cloud. Create a cloud key in the share center; agents call the standard MCP endpoint to ingest and query.", "Cloud API guide", "/en/help/api-access"),
        ("Local MCP", "Content stays on your machine: context-os-mcp exposes local projects to agents; model calls use external APIs as configured.", "Local MCP guide", "/en/integrations/mcp"),
        ("Agent API reference", "Tool catalog, authentication, and error codes for agents.", "Agent API docs", "/en/help/api-access/agents"),
    ],
    live_title: "See it live",
    live_links: &[
        ("Public demo project", "/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f", "An open project on engineering practice: open and ask questions on the spot."),
        ("Engineering corpus (285 sources)", "/shared/kb/db5ce973-a03c-4049-84f1-94900051156a", "Large engineering corpus: 285 sources; verify retrieval coverage and citation density."),
        ("Help center", "/en/help", "The documentation site is a working instance: each page includes a Markdown twin."),
        ("How guest Q&A works", "/en/help/sharing/owner-pays", "The project owner pays and guests ask questions without an account."),
        ("Comparison", "/en/compare", "Fixed-dimension comparisons across competitors and retrieval paradigms."),
        ("Scenarios", "/en/scenarios", "Scenario guides for documents, users, and tasks; each page links to a live demo project."),
        ("Release notes", "/en/help/release-notes", "Recent product changes tracked per release."),
    ],
    cta_enter: "Open the app",
    cta_pricing: "View pricing",
    cta_help: "Browse help center",
    canonical: "/en",
};

/// `/`（zh）与 `/en`（en）产品站公开层首页：完整公开产品页（能力 → Agent
/// 双轨 → 公开面入口 → CTA），SSR 输出可被抓取。登录态经会话 cookie 跳
/// `/chat`（PRODUCT_IA 2026-10-14 阵地修订）。
#[component]
pub fn ProductHomePage(locale: &'static str) -> impl IntoView {
    let t = if locale == "en" { &HOME_EN } else { &HOME_ZH };
    #[cfg(target_arch = "wasm32")]
    let navigate = use_navigate();

    // 登录态进 /chat；匿名留在本页浏览（进入应用由 auth guard 负责跳登录）。
    Effect::new(move |_| {
        #[cfg(target_arch = "wasm32")]
        {
            let has_session = js_sys::eval(
                "document.cookie.split('; ').some((p) => p === 'avrag.auth.session=1')",
            )
            .ok()
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
            if has_session {
                navigate("/chat", leptos_router::NavigateOptions::default());
            }
        }
    });

    view! {
        <Title text=t.seo_title/>
        <Meta name="description" content=t.seo_description/>
        <Link rel="canonical" href=t.canonical/>
        <Link rel="alternate" hreflang="zh-CN" href="/"/>
        {(locale == "en").then(|| {
            view! { <Link rel="alternate" hreflang="en" href="/en"/> }.into_any()
        })}
        <Link rel="alternate" hreflang="x-default" href="/"/>
        <OrganizationJsonLd locale=locale/>
        <SoftwareApplicationJsonLd locale=locale/>
        <main class="pub-shell" data-testid="home-page">
            <div class="pub-center">
                <header class="pub-header">
                    <h1 class="pub-title">{t.h1}</h1>
                    <p class="pub-subtitle">{t.subtitle}</p>
                    <p class="pub-muted">{t.updated}</p>
                </header>

                <section class="pub-section" data-testid="home-capabilities">
                    <h2 class="pub-h2">{t.capabilities_title}</h2>
                    {t.capabilities
                        .iter()
                        .map(|(title, body)| {
                            view! {
                                <p class="pub-p"><strong>{*title}</strong>{"："}{*body}</p>
                            }
                        })
                        .collect_view()}
                </section>

                <section class="pub-section" data-testid="home-agent-tracks">
                    <h2 class="pub-h2">{t.agent_title}</h2>
                    <p class="pub-muted">{t.agent_lead}</p>
                    {t.agent_tracks
                        .iter()
                        .map(|(name, body, link_label, href)| {
                            view! {
                                <div class="pub-card">
                                    <p class="pub-p"><strong>{*name}</strong>{"："}{*body}</p>
                                    <a class="pub-muted" href=*href>{*link_label}{" →"}</a>
                                </div>
                            }
                        })
                        .collect_view()}
                </section>

                <section class="pub-section" data-testid="home-live">
                    <h2 class="pub-h2">{t.live_title}</h2>
                    <ul class="pub-list">
                        {t.live_links
                            .iter()
                            .map(|(label, href, desc)| {
                                view! {
                                    <li><a href=*href>{*label}</a>{" — "}{*desc}</li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </section>

                <div class="cos-btn-row">
                    <CosButton href="/chat">{t.cta_enter}</CosButton>
                    <CosButton href=if locale == "en" { "/en/pricing" } else { "/pricing" }>
                        {t.cta_pricing}
                    </CosButton>
                    <CosButton href=if locale == "en" { "/en/help" } else { "/help" }>
                        {t.cta_help}
                    </CosButton>
                </div>
            </div>
            <LegalFooterLinks locale=locale/>
        </main>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    view! { <ProductHomePage locale="zh"/> }
}

#[component]
pub fn EnHomePage() -> impl IntoView {
    view! { <ProductHomePage locale="en"/> }
}
