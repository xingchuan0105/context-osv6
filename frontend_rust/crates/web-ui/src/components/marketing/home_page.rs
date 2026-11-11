use crate::components::help::json_ld::{OrganizationJsonLd, SoftwareApplicationJsonLd};
use crate::components::legal::legal_pages::LegalFooterLinks;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
#[cfg(target_arch = "wasm32")]
use leptos_router::hooks::use_navigate;

struct TrackCopy {
    name: &'static str,
    location: &'static str,
    credential: &'static str,
    path: &'static str,
    endpoint: &'static str,
    guide_label: &'static str,
    guide_href: &'static str,
}

struct HomeCopy {
    seo_title: &'static str,
    seo_description: &'static str,
    h1_lines: [&'static str; 2],
    subtitle: &'static str,
    register: &'static str,
    open_demo: &'static str,
    hero_facts: [&'static str; 3],
    answer_alt: &'static str,
    answer_caption: &'static str,
    /// 手机端替代缩放截图的可读摘录（公开示例真实回答）。
    answer_excerpt: &'static str,
    source_alt: &'static str,
    source_caption: &'static str,
    /// 手机端替代缩放截图的可读摘录（同一引用的公开原文）。
    source_excerpt: &'static str,
    chain_title: &'static str,
    chain_lead: &'static str,
    chain_steps: &'static [(&'static str, &'static str)],
    corpus_unit: &'static str,
    corpus_title: &'static str,
    corpus_body: &'static str,
    corpus_projects: &'static [(&'static str, &'static str, &'static str)],
    ways_title: &'static str,
    ways_lead: &'static str,
    ways: &'static [(&'static str, &'static str, &'static str, &'static str)],
    agent_title: &'static str,
    agent_lead: &'static str,
    location_label: &'static str,
    credential_label: &'static str,
    path_label: &'static str,
    agent_tracks: &'static [TrackCopy],
    agent_reference: &'static str,
    agent_reference_href: &'static str,
    directory_title: &'static str,
    directory_lead: &'static str,
    directory_links: &'static [(&'static str, &'static str, &'static str)],
    closing_title: &'static str,
    closing_body: &'static str,
    pricing: &'static str,
    enter_app: &'static str,
    updated: &'static str,
    canonical: &'static str,
}

const PUBLIC_DEMO: &str = "/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f";
const ENGINEERING_CORPUS: &str = "/shared/kb/db5ce973-a03c-4049-84f1-94900051156a";
const REGISTER: &str = "/register?next=/chat";

const HOME_ZH: HomeCopy = HomeCopy {
    seo_title: "Context OS（ContextLM 旗下）— 全能个人 AI 知识库",
    seo_description: "全能个人 AI 知识库：Chat / RAG / WebSearch、MCP / 云端 API、本地 MCP 与云托管，支持公开分享与按量计费。",
    h1_lines: ["一个项目", "装下你的全部知识工作"],
    subtitle: "全能个人知识库：Chat / RAG / WebSearch，MCP / 云端 API，本地 MCP 与云托管自由选择。公开分享，按量计费。",
    register: "免费注册",
    open_demo: "打开公开示例",
    hero_facts: ["Chat / RAG / WebSearch", "本地 MCP / 云托管", "MCP / 云端 API"],
    answer_alt: "公开示例中包含引用编号的真实回答截图",
    answer_caption: "公开示例：回答与引用",
    answer_excerpt: "问：Ontology 的核心构成要素有哪些？\n答：这批资料里 Ontology 有三种用法，构成要素随视角不同；三套词汇可以对齐，但不要混成一个词。",
    source_alt: "与公开示例回答引用对应的真实原文段落截图",
    source_caption: "对应原文段落",
    source_excerpt: "「领域里有哪些类型的事物、它们如何相连」的蓝图——是数据的形状，不是数据本身。三块积木：实体类型、属性、关系。",
    chain_title: "每一个答案，都有回去的路",
    chain_lead: "从问题到原文，引用不是答案末尾的装饰，而是可以逐条核对的证据链。",
    chain_steps: &[
        ("提问", "问题限定在当前项目与所选资料范围。"),
        ("回答", "模型依据检索到的资料组织答案。"),
        ("引用", "回答附原文段落引用，可逐条打开。"),
        ("原文", "回到对应资料核对上下文，不停留在摘要。"),
    ],
    corpus_unit: "篇工程实践语料",
    corpus_title: "一座可以现场核对的资料库",
    corpus_body: "打开公开项目即可免登录提问，在完整语料中检查检索覆盖与引用出处。",
    corpus_projects: &[
        ("官方公开示例项目", PUBLIC_DEMO, "浏览资料，现场提问"),
        ("工程实践深库", ENGINEERING_CORPUS, "全量勾选 285 篇语料"),
    ],
    ways_title: "三种方式，使用同一项目",
    ways_lead: "资料只入库一次，个人研究、公开访客与外部 Agent 共用同一份内容。",
    ways: &[
        (
            "个人研究",
            "上传 PDF、Office 文档或网页，在项目中持续提问。",
            "查看文档问答场景",
            "/scenarios/pdf-qa",
        ),
        (
            "公开分享",
            "生成免登录链接，由项目所有者承担访客问答费用。",
            "了解所有者付费",
            "/help/sharing/owner-pays",
        ),
        (
            "Agent 检索",
            "让 Cursor、Claude 等 Agent 使用同一项目工具目录。",
            "阅读 Agent 工具目录",
            "/help/api-access/agents",
        ),
    ],
    agent_title: "资料在哪里，接入就走哪一轨",
    agent_lead: "云端 API 与本地 MCP 共用项目工具目录，资料位置、凭证和调用路径保持清楚。",
    location_label: "资料位置",
    credential_label: "凭证",
    path_label: "调用路径",
    agent_tracks: &[
        TrackCopy {
            name: "云端 API",
            location: "项目托管在云端",
            credential: "云端密钥，由分享中心签发",
            path: "Agent 经标准 MCP 端点入库与检索",
            endpoint: "/api/v1/mcp",
            guide_label: "云端 API 接入指南",
            guide_href: "/help/api-access",
        },
        TrackCopy {
            name: "本地 MCP",
            location: "资料留在个人设备",
            credential: "本地密钥，由本机实例签发",
            path: "stdio 连接本机网关，向 Agent 开放项目",
            endpoint: "context-os-mcp",
            guide_label: "本地 MCP 接入指南",
            guide_href: "/integrations/mcp",
        },
    ],
    agent_reference: "完整 Agent API 参考",
    agent_reference_href: "/help/api-access/agents",
    directory_title: "看见真实用法，再决定下一步",
    directory_lead: "公开示例、场景方案与选型文档，都指向可以现场核对的内容。",
    directory_links: &[
        (
            "场景方案",
            "/scenarios",
            "按资料形态与任务查找可现场验证的方案",
        ),
        ("选型对比", "/compare", "用固定维度比较检索方式与产品边界"),
        ("帮助中心", "/help", "查阅入库、分享、接入与账户说明"),
        (
            "所有者付费",
            "/help/sharing/owner-pays",
            "了解公开访客如何免登录提问",
        ),
        (
            "发行说明",
            "/help/release-notes",
            "查看已经发布的功能与修复",
        ),
    ],
    closing_title: "从一份资料开始，核对下一个答案",
    closing_body: "免费创建项目，或先打开公开示例，看看回答怎样回到原文。",
    pricing: "查看定价",
    enter_app: "进入应用",
    updated: "页面说明更新日期：2026-11-10",
    canonical: "/",
};

const HOME_EN: HomeCopy = HomeCopy {
    seo_title: "Context OS by ContextLM — your all-in-one personal AI knowledge base",
    seo_description: "An all-in-one personal AI knowledge base: Chat / RAG / WebSearch, MCP / Cloud API, Local MCP or cloud hosting, public sharing, and pay-as-you-go pricing.",
    h1_lines: ["One project", "for all your knowledge work"],
    subtitle: "The all-in-one personal AI knowledge base: Chat / RAG / WebSearch, MCP / Cloud API, Local MCP or cloud hosting. Share publicly and pay as you go.",
    register: "Sign up free",
    open_demo: "Open public demo",
    hero_facts: ["Chat / RAG / WebSearch", "Local MCP / cloud hosting", "MCP / Cloud API"],
    answer_alt: "A real answer with citation numbers from the public demo",
    answer_caption: "Public demo: answer and citations",
    answer_excerpt: "Q: What are the core building blocks of an ontology?\nA: In this corpus ontology has three uses; the building blocks vary by vantage point, and the three vocabularies can be aligned without collapsing into one word.",
    source_alt: "The real source passage corresponding to the public demo answer",
    source_caption: "Corresponding source passage",
    source_excerpt: "A blueprint of which kinds of things exist in a domain and how they connect — the shape of the data, not the data itself. Three building blocks: entity types, properties, relations.",
    chain_title: "Every answer has a way back",
    chain_lead: "Citations are not ornaments at the end of an answer. They form an evidence chain you can check, from question to source.",
    chain_steps: &[
        (
            "Ask",
            "Scope the question to a project and selected sources.",
        ),
        (
            "Answer",
            "The model builds an answer from retrieved material.",
        ),
        (
            "Cite",
            "Open the source-passage citations attached to the answer.",
        ),
        (
            "Check",
            "Read the original context instead of stopping at a summary.",
        ),
    ],
    corpus_unit: "engineering sources",
    corpus_title: "A corpus you can check on the spot",
    corpus_body: "Open a public project and ask a question without signing in. Inspect retrieval coverage and citations across the full corpus.",
    corpus_projects: &[
        (
            "Official public demo",
            PUBLIC_DEMO,
            "Browse the sources and ask a question",
        ),
        (
            "Engineering deep corpus",
            ENGINEERING_CORPUS,
            "Select all 285 sources",
        ),
    ],
    ways_title: "Three ways to use one project",
    ways_lead: "Ingest material once, then use it for personal research, public readers, and external agents.",
    ways: &[
        (
            "Personal research",
            "Upload PDFs, Office documents, or webpages and keep asking questions in a project.",
            "Explore document Q&A",
            "/en/scenarios/pdf-qa",
        ),
        (
            "Public sharing",
            "Create a sign-in-free link; the project owner covers guest model usage.",
            "How owner payment works",
            "/en/help/sharing/owner-pays",
        ),
        (
            "Agent retrieval",
            "Let agents such as Cursor and Claude use the same project tool catalog.",
            "Read the agent tool catalog",
            "/en/help/api-access/agents",
        ),
    ],
    agent_title: "Choose the track by content location",
    agent_lead: "Cloud API and Local MCP share the project tool catalog while keeping content, credentials, and invocation paths explicit.",
    location_label: "Content",
    credential_label: "Credential",
    path_label: "Invocation",
    agent_tracks: &[
        TrackCopy {
            name: "Cloud API",
            location: "Projects hosted in the cloud",
            credential: "Cloud key issued in the share center",
            path: "Agents ingest and query through the standard MCP endpoint",
            endpoint: "/api/v1/mcp",
            guide_label: "Cloud API guide",
            guide_href: "/en/help/api-access",
        },
        TrackCopy {
            name: "Local MCP",
            location: "Content stays on your device",
            credential: "Local key issued by your local instance",
            path: "stdio connects the local gateway and exposes projects to agents",
            endpoint: "context-os-mcp",
            guide_label: "Local MCP guide",
            guide_href: "/en/integrations/mcp",
        },
    ],
    agent_reference: "Full Agent API reference",
    agent_reference_href: "/en/help/api-access/agents",
    directory_title: "See how it works before choosing a next step",
    directory_lead: "Public demos, scenario guides, comparisons, and documentation all lead to something you can verify.",
    directory_links: &[
        (
            "Scenarios",
            "/en/scenarios",
            "Find live, verifiable guides by material and task",
        ),
        (
            "Comparisons",
            "/en/compare",
            "Compare retrieval approaches and product boundaries",
        ),
        (
            "Help center",
            "/en/help",
            "Read about ingestion, sharing, integrations, and accounts",
        ),
        (
            "Owner payment",
            "/en/help/sharing/owner-pays",
            "See how guests ask questions without signing in",
        ),
        (
            "Release notes",
            "/en/help/release-notes",
            "Review shipped features and fixes",
        ),
    ],
    closing_title: "Start with one source. Check the next answer.",
    closing_body: "Create a project for free, or open the public demo to see how an answer returns to its source.",
    pricing: "View pricing",
    enter_app: "Open the app",
    updated: "Page copy last updated: 2026-11-10",
    canonical: "/en",
};

/// `/`（zh）与 `/en`（en）产品站公开层首页：Evidence Studio 校样首页。
/// 登录态经会话 cookie 跳 `/chat`，匿名访问保留完整 SSR 内容与公开行动。
#[component]
pub fn ProductHomePage(locale: &'static str) -> impl IntoView {
    let t = if locale == "en" { &HOME_EN } else { &HOME_ZH };
    #[cfg(target_arch = "wasm32")]
    let navigate = use_navigate();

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

    let pricing_href = if locale == "en" {
        "/en/pricing"
    } else {
        "/pricing"
    };

    view! {
        <Title text=t.seo_title/>
        <Meta name="description" content=t.seo_description/>
        <Link rel="canonical" href=t.canonical/>
        <Link rel="alternate" hreflang="zh-CN" href="/"/>
        <Link rel="alternate" hreflang="en" href="/en"/>
        <Link rel="alternate" hreflang="x-default" href="/"/>
        <OrganizationJsonLd locale=locale/>
        <SoftwareApplicationJsonLd locale=locale/>
        <main class="home-page" data-testid="home-page">
            <section class="home-hero" aria-labelledby="home-hero-title">
                <div class="home-container home-hero-grid">
                    <div class="home-hero-copy">
                        <h1 class="home-hero-title" id="home-hero-title">
                            <span>{t.h1_lines[0]}</span>
                            <span>{t.h1_lines[1]}</span>
                        </h1>
                        <p class="home-hero-subtitle">{t.subtitle}</p>
                        <div class="home-hero-actions">
                            <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg href=REGISTER  test_id="home-primary-cta">
                                {t.register}
                            </CosButton>
                            <CosButton size=CosButtonSize::Lg href=PUBLIC_DEMO  test_id="home-demo-cta">
                                {t.open_demo}
                            </CosButton>
                        </div>
                        <ul class="home-hero-facts" aria-label=if locale == "en" { "Product facts" } else { "产品事实" }>
                            {t.hero_facts.iter().map(|fact| view! { <li>{*fact}</li> }).collect_view()}
                        </ul>
                    </div>

                    <div class="home-proof" role="group" aria-label=if locale == "en" { "Answer and source proof" } else { "回答与原文校样" }>
                        <figure class="home-proof-sheet home-proof-answer">
                            <img src="/marketing/evidence-answer.png" alt=t.answer_alt fetchpriority="high" decoding="async"/>
                            <p class="home-proof-excerpt">{t.answer_excerpt}</p>
                            <figcaption>{t.answer_caption}</figcaption>
                        </figure>
                        <figure class="home-proof-sheet home-proof-source">
                            <img src="/marketing/evidence-source.png" alt=t.source_alt decoding="async"/>
                            <p class="home-proof-excerpt">{t.source_excerpt}</p>
                            <figcaption>{t.source_caption}</figcaption>
                        </figure>
                    </div>
                </div>
            </section>

            <section class="home-section home-evidence" data-testid="home-evidence-chain" aria-labelledby="home-chain-title">
                <div class="home-container">
                    <div class="home-section-intro">
                        <h2 id="home-chain-title">{t.chain_title}</h2>
                        <p>{t.chain_lead}</p>
                    </div>
                    <ol class="home-chain">
                        {t.chain_steps.iter().enumerate().map(|(index, (title, body))| view! {
                            <li>
                                <span class="home-chain-number" aria-hidden="true">{format!("{:02}", index + 1)}</span>
                                <h3>{*title}</h3>
                                <p>{*body}</p>
                            </li>
                        }).collect_view()}
                    </ol>
                </div>
            </section>

            <section class="home-corpus-band" aria-labelledby="home-corpus-title">
                <div class="home-container home-corpus-grid">
                    <div class="home-corpus-figure">
                        <span class="home-corpus-number">"285"</span>
                        <span class="home-corpus-unit">{t.corpus_unit}</span>
                    </div>
                    <div class="home-corpus-content">
                        <h2 id="home-corpus-title">{t.corpus_title}</h2>
                        <p>{t.corpus_body}</p>
                        <div class="home-corpus-projects">
                            {t.corpus_projects.iter().map(|(label, href, description)| view! {
                                <a href=*href>
                                    <span>{*label}</span>
                                    <span>{*description}</span>
                                </a>
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </section>

            <section class="home-section home-ways" data-testid="home-capabilities" aria-labelledby="home-ways-title">
                <div class="home-container">
                    <div class="home-section-intro">
                        <h2 id="home-ways-title">{t.ways_title}</h2>
                        <p>{t.ways_lead}</p>
                    </div>
                    <ol class="home-index home-ways-index">
                        {t.ways.iter().enumerate().map(|(index, (title, body, link_label, href))| view! {
                            <li>
                                <span class="home-index-number" aria-hidden="true">{format!("{:02}", index + 1)}</span>
                                <h3>{*title}</h3>
                                <p>{*body}</p>
                                <a class="home-index-link" href=*href>{*link_label}</a>
                            </li>
                        }).collect_view()}
                    </ol>
                </div>
            </section>

            <section class="home-section home-agent" data-testid="home-agent-tracks" aria-labelledby="home-agent-title">
                <div class="home-container">
                    <div class="home-section-intro">
                        <h2 id="home-agent-title">{t.agent_title}</h2>
                        <p>{t.agent_lead}</p>
                    </div>
                    <div class="home-track-diagram">
                        {t.agent_tracks.iter().map(|track| view! {
                            <article class="home-track">
                                <h3>{track.name}</h3>
                                <dl>
                                    <div>
                                        <dt>{t.location_label}</dt>
                                        <dd>{track.location}</dd>
                                    </div>
                                    <div>
                                        <dt>{t.credential_label}</dt>
                                        <dd>{track.credential}</dd>
                                    </div>
                                    <div>
                                        <dt>{t.path_label}</dt>
                                        <dd>
                                            <span>{track.path}</span>
                                            <code>{track.endpoint}</code>
                                        </dd>
                                    </div>
                                </dl>
                                <a class="home-track-guide" href=track.guide_href>{track.guide_label}</a>
                            </article>
                        }).collect_view()}
                    </div>
                    <a class="home-agent-reference" href=t.agent_reference_href>{t.agent_reference}</a>
                </div>
            </section>

            <section class="home-section home-directory" data-testid="home-live" aria-labelledby="home-directory-title">
                <div class="home-container">
                    <div class="home-section-intro">
                        <h2 id="home-directory-title">{t.directory_title}</h2>
                        <p>{t.directory_lead}</p>
                    </div>
                    <ol class="home-directory-list">
                        {t.directory_links.iter().enumerate().map(|(index, (label, href, description))| view! {
                            <li>
                                <span class="home-index-number" aria-hidden="true">{format!("{:02}", index + 1)}</span>
                                <a class="home-directory-title" href=*href>{*label}</a>
                                <p>{*description}</p>
                            </li>
                        }).collect_view()}
                    </ol>
                </div>
            </section>

            <section class="home-closing home-container" aria-labelledby="home-closing-title">
                <div class="home-closing-proof">
                    <div>
                        <h2 id="home-closing-title">{t.closing_title}</h2>
                        <p>{t.closing_body}</p>
                    </div>
                    <div class="home-closing-actions">
                        <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg href=REGISTER  test_id="home-final-primary-cta">
                            {t.register}
                        </CosButton>
                        <CosButton size=CosButtonSize::Lg href=PUBLIC_DEMO  test_id="home-final-demo-cta">
                            {t.open_demo}
                        </CosButton>
                    </div>
                </div>
            </section>

            <footer class="home-footer">
                <div class="home-container home-footer-inner">
                    <div class="home-footer-mast">
                        <span class="home-footer-brand">"Context OS"</span>
                        <span class="home-footer-updated">{t.updated}</span>
                    </div>
                    <nav class="home-footer-actions" aria-label=if locale == "en" { "Product links" } else { "产品入口" }>
                        <a href="/chat">{t.enter_app}</a>
                        <a href=pricing_href>{t.pricing}</a>
                    </nav>
                    <LegalFooterLinks locale=locale/>
                </div>
            </footer>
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
