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
    seo_title: "Context OS（ContextLM 旗下）— 可检索、可分享、可被 Agent 调用的个人 AI 知识库",
    seo_description: "个人 AI 知识库：文档入库即问答，答案引用到原文；项目可分享给访客免登录提问；Agent 经云端 API 或本地 MCP 接入检索。",
    h1: "Context OS（ContextLM 旗下）— 可检索、可分享的个人 AI 知识库",
    subtitle: "把分散的文档变成可检索、可分享、可被 Agent 调用的知识库：自己问答，把项目开放给访客免登录提问，或接入你正在用的 AI 助手。",
    updated: "页面说明更新日期：2026-10-14",
    capabilities_title: "它能做什么",
    capabilities: &[
        ("文档入库与问答", "上传文件或粘贴链接即成资料；提问限定在项目内检索，回答附引用、可回到原文。"),
        ("项目分享与访客问答", "项目可开公开链接，访客免登录浏览并提问；问答费用由项目所有者承担，分享范围与访问数据可控可查。"),
        ("外接 Agent", "把项目接进 Cursor、Claude Code 等你正在用的 Agent：内容托管云端走云端 API，留在本机走本地 MCP。"),
        ("差异化定位", "文档入库即成结构化检索面，同一项目可同时服务本人、访客与外部 Agent（详见选型对比）。"),
    ],
    agent_title: "接入你的 Agent：两条路",
    agent_lead: "按「内容在哪」选接入方式，两轨共用同一套项目工具目录。",
    agent_tracks: &[
        ("云端 API", "项目托管云端，分享中心签发云端密钥，Agent 经 MCP 兼容端点完成入库、检索与问答。", "云端 API 接入说明", "/help/api-access"),
        ("本地 MCP", "内容留在本机：context-os-mcp 把本机项目暴露给 Agent，仅模型调用按需出本机。", "本地 MCP 接入", "/integrations/mcp"),
        ("Agent API 参考", "面向 Agent 的工具目录、鉴权与错误码完整参考（英文原文）。", "Agent API 文档", "/help/api-access/agents"),
    ],
    live_title: "现在就能看到",
    live_links: &[
        ("官方公开示例库", "/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f", "Ontology 教学/工程实践语料的公开项目：打开即浏览、现场可提问——分享即演示。"),
        ("工程实践深库（285 篇）", "/shared/kb/db5ce973-a03c-4049-84f1-94900051156a", "同领域的工程实践大库：285 份语料全量可勾选，跨大资料量的检索覆盖与引用密度现场验证。"),
        ("帮助中心", "/help", "本站的文档体系本身就是这套机器可读内容面的实例：每篇附 Markdown 版，llms.txt 同源生成。"),
        ("访客问答如何工作", "/help/sharing/owner-pays", "所有者付费、访客免登录即可对公开项目提问。"),
        ("选型对比", "/compare", "按固定维度核验的对比面：逐竞品页 + 向量/图谱/PageIndex 与本产品编译式检索的范式对照。"),
        ("场景方案", "/scenarios", "按资料形态、使用者、动作穷举的方案页，每页挂可现场问答的公开示例库。"),
        ("发行说明", "/help/release-notes", "产品最近改了什么，按版本持续记录。"),
    ],
    cta_enter: "进入应用",
    cta_pricing: "查看定价",
    cta_help: "浏览帮助中心",
    canonical: "/",
};

const HOME_EN: HomeCopy = HomeCopy {
    seo_title: "Context OS by ContextLM — a personal AI knowledge base that agents can query",
    seo_description: "A personal AI knowledge base: ingest documents and get answers cited to source; share projects so guests can ask without signing in; connect agents via Cloud API or Local MCP.",
    h1: "Context OS by ContextLM — a searchable, shareable personal AI knowledge base",
    subtitle: "Turn scattered documents into a knowledge base you can query, share with guests — no sign-in needed — and plug into the agents you already use.",
    updated: "Page copy last updated: 2026-10-14",
    capabilities_title: "What it does",
    capabilities: &[
        ("Documents in, answers out", "Upload files or paste links as sources; questions are scoped to a project and answers cite back to the original text."),
        ("Shared projects & guest Q&A", "Open a public link for a project and guests can browse and ask without an account; the owner pays for guest questions, with sharing scope and visit data under your control."),
        ("Plug into your agents", "Connect projects to agents like Cursor or Claude Code: hosted content goes over Cloud API, on-device content over Local MCP."),
        ("Why it's different", "Ingested documents become a structured retrieval surface that serves you, your guests, and external agents at once (see the comparison)."),
    ],
    agent_title: "Connect your agent: two tracks",
    agent_lead: "Pick by where your content lives; both tracks share the same workspace tool catalog.",
    agent_tracks: &[
        ("Cloud API", "Projects hosted in the cloud. Mint a cloud key in the share center; agents call the MCP-compatible endpoint to ingest, retrieve, and query.", "Cloud API guide", "/en/help/api-access"),
        ("Local MCP", "Content stays on your machine: context-os-mcp exposes local projects to agents; only model calls leave the device when needed.", "Local MCP guide", "/en/integrations/mcp"),
        ("Agent API reference", "Full tool catalog, authentication, and error codes for agents (original English doc).", "Agent API docs", "/en/help/api-access/agents"),
    ],
    live_title: "See it live",
    live_links: &[
        ("Public demo workspace", "/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f", "An open project on Ontology teaching and engineering practice: browse it and ask on the spot — sharing is the demo."),
        ("Engineering corpus (285 sources)", "/shared/kb/db5ce973-a03c-4049-84f1-94900051156a", "The deeper engineering-practice corpus in the same domain: 285 sources, all selectable — verify retrieval coverage and citation density at scale."),
        ("Help center", "/en/help", "This site's doc surface is itself a working instance: every page ships a Markdown twin and llms.txt is generated from the same manifest."),
        ("How guest Q&A works", "/en/help/sharing/owner-pays", "Owners pay, guests ask without an account — sharing is the demo."),
        ("Comparison", "/en/compare", "Fixed-dimension comparisons: per-competitor pages plus vector/graph/PageIndex vs our compiled retrieval."),
        ("Scenarios", "/en/scenarios", "Scenario playbooks across content shapes, audiences, and actions, each backed by a live public demo workspace."),
        ("Release notes", "/en/help/release-notes", "What changed recently, tracked per release."),
    ],
    cta_enter: "Open the app",
    cta_pricing: "View pricing",
    cta_help: "Browse the help center",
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
