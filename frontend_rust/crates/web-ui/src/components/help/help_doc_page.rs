//! 帮助文章页：面包屑 / 标题 / 导语 / 更新日期 / 缺译提示 / 正文 /
//! 相关文档 / 上一篇·下一篇 / 反馈。内容由清单解析 + Markdown 渲染。

use crate::components::help::help_shell::HelpShell;
use crate::components::help::json_ld::{FaqPageJsonLd, TechArticleJsonLd, parse_faq_items};
use crate::components::shell::feedback_dialog::FeedbackDialog;
use crate::components::ui::{CosButton, CosButtonSize};
use crate::docs::markdown::{TocEntry, render_doc_markdown_for};
use crate::docs::{self, DocEntry, DocKind};
use crate::i18n::{UiLocale, lookup};
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// 双语路由共用的文章页：locale 由路由包装层指定（/en/* → En）。
#[component]
pub fn HelpDocPage(locale: UiLocale) -> impl IntoView {
    let location = use_location();
    let feedback_open = RwSignal::new(false);

    // 清单解析：未知路径 → None → 帮助壳内 404 态。
    let page = Memo::new(move |_| {
        let pathname = location.pathname.get();
        let pathname = pathname.trim_end_matches('/');
        let (entry, wanted) = docs::resolve_request_path(pathname)?;
        if entry.kind != DocKind::Article {
            return Some(DocPageModel {
                entry,
                requested: wanted,
                resolved: None,
                html: String::new(),
                toc: Vec::new(),
                faq_items: Vec::new(),
                seo: Some(DocSeo::new(
                    entry,
                    wanted,
                    entry.seo_title(wanted),
                    page_lede(entry, wanted),
                )),
            });
        }
        let resolved = docs::resolve(entry, wanted)?;
        let faq_items = if entry.id == "faq" {
            parse_faq_items(resolved.body)
        } else {
            Vec::new()
        };
        let seo = Some(DocSeo::new(
            entry,
            wanted,
            resolved.meta.title.clone(),
            Some(resolved.meta.description.clone()),
        ));
        let (mut html, toc) = render_doc_markdown_for(resolved.body, resolved.served_locale);
        if resolved.served_locale == UiLocale::En {
            html = rewrite_links_en(&html);
        }
        Some(DocPageModel {
            entry,
            requested: wanted,
            resolved: Some(resolved),
            html,
            toc,
            faq_items,
            seo,
        })
    });

    // leptos_meta 组件只在主渲染通道注册——包在 AnyView/条件子树里到不了 head。
    // Title 走响应式闭包（客户端换文档也更新）；Link/Meta 的 href/content 非响应式，
    // 取挂载时快照（SEO 消费 SSR HTML，客户端留旧值无影响）。
    let seo_head = page.get_untracked().and_then(|m| m.seo.clone());
    let seo_title = move || {
        page.get()
            .and_then(|m| m.seo.as_ref().map(|s| s.title.clone()))
            .unwrap_or_else(|| "Context OS".to_string())
    };

    view! {
        <leptos_meta::Title text=seo_title/>
        {seo_head.as_ref().and_then(|s| s.description.clone()).map(|d| {
            view! { <leptos_meta::Meta name="description" content=d/> }
        })}
        {seo_head.map(|DocSeo { canonical, zh_href, en_href, .. }| {
            view! {
                <leptos_meta::Link rel="canonical" href=canonical/>
                <leptos_meta::Link rel="alternate" hreflang="zh-CN" href=zh_href.clone()/>
                {en_href.map(|h| view! { <leptos_meta::Link rel="alternate" hreflang="en" href=h/> })}
                <leptos_meta::Link rel="alternate" hreflang="x-default" href=zh_href/>
            }
        })}
        {move || match page.get() {
            None => view! { <HelpDocMissing locale=locale/> }.into_any(),
            Some(model) => {
                let DocPageModel { entry, requested, resolved, html, toc, faq_items, .. } = model;
                match entry.kind {
                    DocKind::Article => match resolved {
                        Some(r) => view! {
                            <ArticleView
                                locale=requested
                                entry=entry
                                title=r.meta.title
                                description=r.meta.description
                                updated=r.meta.updated
                                missing_translation=r.missing_translation
                                stale_translation=r.stale_translation
                                served=r.served_locale
                                html=html
                                toc=toc
                                faq_items=faq_items
                                feedback_open=feedback_open
                            />
                        }.into_any(),
                        None => view! { <HelpDocMissing locale=requested/> }.into_any(),
                    },
                    // Page-kind 条目由组件双语言渲染（en 无源文件但页面可用）——
                    // 不传 doc，让语言切换走机械 /en 前缀规则。
                    DocKind::ReleaseNotes => view! {
                        <HelpShell locale=requested>
                            <PageChrome locale=requested entry=entry>
                                <crate::components::help::release_notes_page::ReleaseNotesBody locale=requested/>
                            </PageChrome>
                        </HelpShell>
                    }.into_any(),
                    DocKind::IntegrationsIndex => view! {
                        <HelpShell locale=requested>
                            <PageChrome locale=requested entry=entry>
                                <crate::components::integrations::integrations_index_body::IntegrationsIndexBody locale=requested/>
                            </PageChrome>
                        </HelpShell>
                    }.into_any(),
                    DocKind::CollectionIndex => view! {
                        <HelpShell locale=requested>
                            <PageChrome locale=requested entry=entry>
                                <crate::components::collection_index::collection_index_body::CollectionIndexBody locale=requested entry=entry/>
                            </PageChrome>
                        </HelpShell>
                    }.into_any(),
                }
            }
        }}
        <FeedbackDialog open=feedback_open default_kind="docs"/>
    }
}

/// 清单查无此路 / Page 条目未接入时的帮助壳内 404。
#[component]
fn HelpDocMissing(locale: UiLocale) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    view! {
        <HelpShell locale=locale>
            <div class="help-doc-missing" data-testid="help-doc-404">
                <h1>{t("docsHelp.notFoundTitle")}</h1>
                <p>{t("docsHelp.notFoundBody")}</p>
                <a href=move || if locale == UiLocale::En { "/en/help".to_string() } else { "/help".to_string() }>
                    {t("docsHelp.backToHelp")}
                </a>
            </div>
        </HelpShell>
    }
}

#[derive(Clone, PartialEq)]
struct DocPageModel {
    entry: &'static DocEntry,
    requested: UiLocale,
    resolved: Option<docs::ResolvedDoc>,
    html: String,
    toc: Vec<TocEntry>,
    faq_items: Vec<(String, String)>,
    seo: Option<DocSeo>,
}

/// 组件型 Page 条目的导语：与页面正文共用同一 i18n 键，不再维护第二份描述。
fn page_lede(entry: &'static docs::DocEntry, locale: UiLocale) -> Option<String> {
    let key = match entry.id {
        "integrations-index" => "docsHelp.integrationsSub",
        "compare-index" => "docsHelp.compareSub",
        "scenarios-index" => "docsHelp.scenariosSub",
        "release-notes" => "releaseNotes.subtitle",
        _ => return None,
    };
    Some(lookup(locale, key))
}

/// 文档页 SEO 头内容：canonical 指当前 locale 路径，hreflang 双语互指
/// （en 仅在译文存在时声明）。
#[derive(Clone, PartialEq)]
struct DocSeo {
    title: String,
    description: Option<String>,
    canonical: String,
    zh_href: String,
    en_href: Option<String>,
}

impl DocSeo {
    fn new(
        entry: &'static DocEntry,
        locale: UiLocale,
        title: String,
        description: Option<String>,
    ) -> Self {
        Self {
            title: format!("{title} · Context OS"),
            description,
            canonical: entry.locale_path(locale),
            zh_href: entry.path.to_string(),
            en_href: docs::has_en_surface(entry).then(|| format!("/en{}", entry.path)),
        }
    }
}

/// Page 类条目的轻量 chrome：面包屑（复用文章页形态），正文由专用组件渲染。
#[component]
fn PageChrome(
    locale: UiLocale,
    entry: &'static DocEntry,
    children: Children,
) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let home_href = if locale == UiLocale::En { "/en/help" } else { "/help" };
    view! {
        <nav class="help-breadcrumb" aria-label="Breadcrumb">
            <a href=home_href>{t("docsHelp.brand")}</a>
            <span class="help-breadcrumb-sep">"/"</span>
            <span>{t(entry.section.i18n_key())}</span>
        </nav>
        {children()}
    }
}

#[component]
fn ArticleView(
    locale: UiLocale,
    entry: &'static DocEntry,
    title: String,
    description: String,
    updated: String,
    missing_translation: bool,
    stale_translation: bool,
    served: UiLocale,
    html: String,
    toc: Vec<TocEntry>,
    faq_items: Vec<(String, String)>,
    feedback_open: RwSignal<bool>,
) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let copied = RwSignal::new(false);
    let home_href = if locale == UiLocale::En { "/en/help" } else { "/help" };
    let md_href = format!("{}.md", entry.locale_path(locale));

    let on_copy_page = move |_| {
        let Some(source) = (match served {
            UiLocale::En => entry.en.or(entry.zh),
            UiLocale::ZhCn => entry.zh.or(entry.en),
        }) else {
            return;
        };
        copy_to_clipboard(source.to_string());
        copied.set(true);
        leptos::task::spawn_local(async move {
            sleep_ms(1600).await;
            copied.set(false);
        });
    };

    let (prev, next) = docs::neighbors(entry);
    let section_label = t(entry.section.i18n_key());

    view! {
        <HelpShell locale=locale doc=entry toc=toc>
            <TechArticleJsonLd
                title=title.clone()
                description=description.clone()
                date_modified=updated.clone()
                canonical_path=entry.locale_path(locale)
                locale=if served == UiLocale::En { "en" } else { "zh-CN" }
            />
            {(!faq_items.is_empty()).then(|| {
                view! {
                    <FaqPageJsonLd
                        items=faq_items.clone()
                        locale=if served == UiLocale::En { "en" } else { "zh-CN" }
                    />
                }
            })}
            <nav class="help-breadcrumb" data-testid="help-breadcrumb" aria-label="Breadcrumb">
                <a href=home_href>{t("docsHelp.brand")}</a>
                <span class="help-breadcrumb-sep">"/"</span>
                <span>{section_label}</span>
            </nav>
            <article class="help-doc" data-testid="help-doc">
                <header class="help-doc-head">
                    <h1 data-testid="help-doc-title">{title}</h1>
                    <p class="help-doc-lede">{description}</p>
                    <div class="help-doc-meta">
                        <span class="help-doc-updated">
                            {t("docsHelp.updatedAt")}{" "}{updated}
                        </span>
                        <span class="help-doc-actions">
                            <CosButton size=CosButtonSize::Sm test_id="help-copy-page"
                                on_click=Callback::new(on_copy_page)>
                                {move || i18n_label(locale, if copied.get() { "docsHelp.copied" } else { "docsHelp.copyPage" })}
                            </CosButton>
                            <CosButton size=CosButtonSize::Sm href=md_href target="_blank" rel="noopener"
                                test_id="help-view-md">
                                {t("docsHelp.viewMarkdown")}
                            </CosButton>
                        </span>
                    </div>
                    <Show when=move || missing_translation>
                        <p class="help-doc-notice" data-testid="help-doc-untranslated" role="status">
                            {t("docsHelp.untranslatedNotice")}
                        </p>
                    </Show>
                    <Show when=move || stale_translation && !missing_translation>
                        <p class="help-doc-notice" data-testid="help-doc-stale" role="status">
                            {t("docsHelp.staleNotice")}
                        </p>
                    </Show>
                </header>
                <div class="help-doc-body chat-md legal-document" data-testid="help-doc-body"
                    inner_html=html>
                </div>
                <footer class="help-doc-foot">
                    {move || {
                        let related: Vec<&'static DocEntry> = entry.related.iter()
                            .filter_map(|id| docs::find_by_id(id))
                            .collect();
                        (!related.is_empty()).then(|| view! {
                            <section class="help-related" data-testid="help-related">
                                <h2>{t("docsHelp.relatedTitle")}</h2>
                                <ul>
                                    {related.into_iter().map(|d| {
                                        let href = d.locale_path(locale);
                                        let title = d.nav_title(locale);
                                        view! { <li><a href=href>{title}</a></li> }
                                    }).collect::<Vec<_>>()}
                                </ul>
                            </section>
                        })
                    }}
                    <nav class="help-pager" data-testid="help-pager">
                        {prev.map(|d| view! {
                            <a class="help-pager-link help-pager-prev" href=d.locale_path(locale)>
                                <span class="help-pager-dir">{"← "}{t("docsHelp.prevLabel")}</span>
                                <span class="help-pager-title">{d.nav_title(locale)}</span>
                            </a>
                        })}
                        <span class="help-pager-gap"></span>
                        {next.map(|d| view! {
                            <a class="help-pager-link help-pager-next" href=d.locale_path(locale)>
                                <span class="help-pager-dir">{t("docsHelp.nextLabel")}{" →"}</span>
                                <span class="help-pager-title">{d.nav_title(locale)}</span>
                            </a>
                        })}
                    </nav>
                    <div class="help-doc-feedback" data-testid="help-doc-feedback">
                        <span>{t("docsHelp.feedbackPrompt")}</span>
                        <CosButton size=CosButtonSize::Sm test_id="help-feedback-btn"
                            on_click=Callback::new(move |_| feedback_open.set(true))>
                            {t("docsHelp.feedbackAction")}
                        </CosButton>
                    </div>
                </footer>
            </article>
        </HelpShell>
    }
}

/// en 页把同源站内链改指 /en 镜像——无译文的目标走缺译回退页而非静默跳中文。
/// 只改路由白名单；应用内路径（/chat、/usage…）无 /en 版，不动。
fn rewrite_links_en(html: &str) -> String {
    let mut out = html.to_string();
    for prefix in ["/help", "/integrations", "/legal", "/pricing", "/compare", "/scenarios"] {
        out = out.replace(
            &format!("href=\"{prefix}"),
            &format!("href=\"/en{prefix}"),
        );
    }
    out
}

fn i18n_label(locale: UiLocale, key: &'static str) -> String {
    lookup(locale, key)
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard(text: String) {
    if let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) {
        let _ = clipboard.write_text(&text);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_to_clipboard(_text: String) {}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: u64) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                resolve.unchecked_ref(),
                ms as i32,
            );
        }
    });
    let _ = JsFuture::from(promise).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(_ms: u64) {}
