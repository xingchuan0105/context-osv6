use crate::components::help::public_common::PublicSeoHead;
use crate::components::icons::Icon;
use crate::components::ui::{CosButton, CosButtonSize};
use crate::components::help::public_content::{doc_to_markdown, integration_doc, INTEGRATIONS_SHARED};
use leptos::prelude::*;

/// `/integrations/{slug}` 集成文档页：只做接入引导 + 锚链，
/// 接入事实源是 /help/api-access/agents（api-access-for-agents.md）。
#[component]
pub fn IntegrationDocPage(slug: &'static str) -> impl IntoView {
    match integration_doc(slug) {
        Some(doc) => render_doc(doc).into_any(),
        None => view! {
            <main class="pub-shell" data-testid="integrations-unknown">
                <p class="pub-muted">"未找到该集成页。"</p>
                <CosButton href="/integrations">"返回全部集成"</CosButton>
            </main>
        }
        .into_any(),
    }
}

fn doc_seo_title(slug: &str) -> &'static str {
    match slug {
        "mcp" => "Context OS MCP 接入：把项目资料暴露给任意 MCP 客户端",
        "cursor" => "把 Context OS 知识库接进 Cursor（MCP）",
        "claude-desktop" => "把 Context OS 知识库接进 Claude Desktop（MCP）",
        _ => "Context OS 集成",
    }
}

fn doc_canonical(slug: &str) -> &'static str {
    match slug {
        "mcp" => "/integrations/mcp",
        "cursor" => "/integrations/cursor",
        "claude-desktop" => "/integrations/claude-desktop",
        _ => "/integrations",
    }
}

fn doc_seo_description(slug: &str) -> &'static str {
    match slug {
        "mcp" => "Context OS MCP 接入：统一 MCP HTTP 端点、项目工具目录、鉴权边界与调用示例，任意 MCP 客户端从这里开始。",
        "cursor" => "把 Context OS 项目知识库接进 Cursor：本地 stdio（context-os-mcp）与云端 MCP HTTP 两条路径的可复现步骤。",
        "claude-desktop" => "把 Context OS 项目知识库接进 Claude Desktop：stdio 配置或远程 MCP 连接器均可，回答可溯源到库内文档。",
        _ => "Context OS 集成页。",
    }
}

fn render_doc(doc: &'static crate::components::help::public_content::IntegrationDoc) -> impl IntoView {
    let shared = &INTEGRATIONS_SHARED;
    let canonical = doc_canonical(doc.slug);
    let title = doc_seo_title(doc.slug);
    let description = doc_seo_description(doc.slug);
    let md_href = format!("{}.md", canonical);
    let copied = RwSignal::new(false);
    let on_copy_md = move |_| {
        copy_to_clipboard(doc_to_markdown(doc));
        copied.set(true);
        leptos::task::spawn_local(async move {
            sleep_ms(2000).await;
            copied.set(false);
        });
    };

    view! {
        <PublicSeoHead
            locale="zh"
            title=title
            description=description
            canonical=canonical
            zh_href=canonical
            en_href=None
        />
        <leptos_meta::Link rel="alternate" type_="text/markdown" href=md_href.clone()/>
        <main class="pub-shell" data-testid="integrations-doc-page">
            <div class="pub-center">
                <header class="pub-header">
                    <p class="pub-subtitle">{doc.subtitle}</p>
                    <h1 class="pub-title">{doc.h1}</h1>
                    <div class="cos-btn-row">
                        <CosButton href="/help/api-access/agents">{shared.button_agents}</CosButton>
                        <CosButton href="/pricing">{shared.button_pricing}</CosButton>
                        <CosButton href="/integrations">{shared.back_label}</CosButton>
                        <CosButton
                            icon=Signal::derive(move || if copied.get() { Icon::Check } else { Icon::Copy })
                            size=CosButtonSize::Sm
                            test_id="integrations-copy-md"
                            on_click=Callback::new(on_copy_md)
                        >
                            {move || if copied.get() { shared.copied_label } else { shared.copy_md_label }}
                        </CosButton>
                        <CosButton href=md_href size=CosButtonSize::Sm test_id="integrations-view-md">{shared.view_md_label}</CosButton>
                    </div>
                </header>

                <article class="pub-card" data-testid="integrations-doc-body">
                    {doc.intro
                        .iter()
                        .map(|text| view! { <p class="pub-p">{*text}</p> })
                        .collect_view()}
                    {doc.sections
                        .iter()
                        .map(|section| {
                            view! {
                                <section>
                                    <h2 class="pub-h2">{section.h2}</h2>
                                    {section.paragraphs
                                        .iter()
                                        .map(|text| view! { <p class="pub-p">{*text}</p> })
                                        .collect_view()}
                                    {section.table.as_ref().map(|table| {
                                        view! {
                                            <div class="pub-table-wrap">
                                                <table class="pub-table">
                                                    <thead>
                                                        <tr>
                                                            {table.headers
                                                                .iter()
                                                                .map(|header| {
                                                                    view! { <th class="pub-th">{*header}</th> }
                                                                })
                                                                .collect_view()}
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {table.rows
                                                            .iter()
                                                            .map(|row| {
                                                                view! {
                                                                    <tr>
                                                                        {row.iter()
                                                                            .map(|cell| {
                                                                                view! { <td class="pub-td">{*cell}</td> }
                                                                            })
                                                                            .collect_view()}
                                                                    </tr>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        }
                                    })}
                                    {section.code.as_ref().map(|(label, text)| {
                                        view! {
                                            <div class="pub-code-block">
                                                <span class="pub-code-label">{*label}</span>
                                                <pre class="pub-code"><code>{*text}</code></pre>
                                            </div>
                                        }
                                    })}
                                    {(!section.bullets.is_empty()).then(|| {
                                        view! {
                                            <ul class="pub-list">
                                                {section.bullets
                                                    .iter()
                                                    .map(|item| view! { <li>{*item}</li> })
                                                    .collect_view()}
                                            </ul>
                                        }
                                    })}
                                </section>
                            }
                        })
                        .collect_view()}
                    <p class="pub-muted">
                        "接入协议的单一事实源："
                        <a href="/help/api-access/agents">"Agent API 文档"</a>
                        "；若页面与文档不一致，以文档为准。"
                    </p>
                </article>
            </div>
        </main>
    }
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard(text: String) {
    if let Some(window) = web_sys::window() {
        let promise = window.navigator().clipboard().write_text(&text);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_to_clipboard(_text: String) {}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: i32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(_ms: i32) {}

#[component]
pub fn IntegrationMcpPage() -> impl IntoView {
    view! { <IntegrationDocPage slug="mcp"/> }
}

#[component]
pub fn IntegrationCursorPage() -> impl IntoView {
    view! { <IntegrationDocPage slug="cursor"/> }
}

#[component]
pub fn IntegrationClaudeDesktopPage() -> impl IntoView {
    view! { <IntegrationDocPage slug="claude-desktop"/> }
}
