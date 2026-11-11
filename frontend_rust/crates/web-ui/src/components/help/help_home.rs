//! 帮助首页 /help：搜索 + 「从这里开始」+ 分区卡片 + 「仍需帮助」。
//! 公开可索引；卡片与链接全部来自清单，不旁路维护 URL。

use crate::components::help::help_shell::HelpShell;
use crate::components::shell::feedback_dialog::FeedbackDialog;
use crate::components::ui::{CosButton, CosButtonSize};
use crate::docs::{self, DocEntry, DocSection};
use crate::i18n::{UiLocale, lookup};
use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::hooks::use_navigate;

#[component]
pub fn HelpHomePage(locale: UiLocale) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let query = RwSignal::new(String::new());
    let feedback_open = RwSignal::new(false);
    let navigate = use_navigate();
    let home = if locale == UiLocale::En { "/en/help" } else { "/help" };

    let results = Memo::new(move |_| docs::search(locale, &query.get()));
    let searching = Memo::new(move |_| !query.get().trim().is_empty());

    // 「从这里开始」：开始分区的全部文章（顺序即 nav_order）。
    let starter: Vec<&'static DocEntry> = docs::DOCS
        .iter()
        .filter(|d| d.section == DocSection::Start)
        .collect();

    view! {
        <HelpShell locale=locale show_search=false>
            // 帮助首页是文档族枢纽，此前没有任何 head 元数据：
            // GSC 只能拿到兜底标题，且无 canonical/hreflang。
            <Title text=move || t("pageTitle.help")/>
            <Meta name="description" content=t("docsHelp.homeSubtitle")/>
            <Link rel="canonical" href=home/>
            <Link rel="alternate" hreflang="zh-CN" href="/help"/>
            <Link rel="alternate" hreflang="en" href="/en/help"/>
            <Link rel="alternate" hreflang="x-default" href="/help"/>
            <div class="help-home" data-testid="help-home">
                <section class="help-hero">
                    <h1>{t("docsHelp.homeTitle")}</h1>
                    <p class="help-hero-sub">{t("docsHelp.homeSubtitle")}</p>
                    <div class="help-hero-search" data-testid="help-home-search">
                        <input
                            class="help-search-input help-hero-input"
                            data-testid="help-home-search-input"
                            type="search"
                            placeholder=t("docsHelp.searchPlaceholder")
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                                if ev.key() == "Enter" {
                                    if let Some(hit) = results.get_untracked().first() {
                                        navigate(&hit.entry.locale_path(locale), Default::default());
                                    }
                                }
                            }
                        />
                    </div>
                </section>

                <Show when=move || searching.get()>
                    <section class="help-home-results" data-testid="help-home-results">
                        <Show when=move || results.get().is_empty()>
                            <p class="help-search-empty">{t("docsHelp.searchEmpty")}</p>
                        </Show>
                        <ul>
                            {move || results.get().into_iter().map(|hit| {
                                let href = hit.entry.locale_path(locale);
                                view! {
                                    <li><a class="help-home-hit" href=href>
                                        <strong>{hit.title.clone()}</strong>
                                        <span>{hit.description.clone()}</span>
                                    </a></li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    </section>
                </Show>

                <Show when=move || !searching.get()>
                    <section class="help-start" data-testid="help-start">
                        <h2>{t("docsHelp.startHere")}</h2>
                        <ul class="help-start-list">
                            {starter.iter().map(|d| {
                                let href = d.locale_path(locale);
                                let title = d.nav_title(locale);
                                let desc = docs::resolve(d, locale).map(|r| r.meta.description).unwrap_or_default();
                                view! {
                                    <li><a class="help-start-item" href=href>
                                        <strong>{title}</strong>
                                        <span>{desc}</span>
                                    </a></li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    </section>

                    <section class="help-sections" data-testid="help-sections">
                        {DocSection::ALL.iter().filter(|s| **s != DocSection::Start).map(|section| {
                            let items: Vec<&'static DocEntry> = docs::DOCS.iter()
                                .filter(|d| d.section == *section)
                                .take(4)
                                .collect();
                            if items.is_empty() {
                                return view! { <></> }.into_any();
                            }
                            view! {
                                <div class="help-section-card">
                                    <h3>{t(section.i18n_key())}</h3>
                                    <ul>
                                        {items.into_iter().map(|d| {
                                            let href = d.locale_path(locale);
                                            let title = d.nav_title(locale);
                                            view! { <li><a href=href>{title}</a></li> }
                                        }).collect::<Vec<_>>()}
                                    </ul>
                                </div>
                            }.into_any()
                        }).collect::<Vec<_>>()}
                    </section>

                    <section class="help-more" data-testid="help-more">
                        <h2>{t("docsHelp.stillNeedHelp")}</h2>
                        <div class="help-more-links">
                            <a href=move || docs::find_by_id("faq").map(|d| d.locale_path(locale)).unwrap_or_else(|| home.to_string())>
                                {t("docsHelp.faqLink")}
                            </a>
                            <CosButton size=CosButtonSize::Sm test_id="help-home-feedback"
                                on_click=Callback::new(move |_| feedback_open.set(true))>
                                {t("docsHelp.feedbackAction")}
                            </CosButton>
                        </div>
                    </section>
                </Show>
            </div>
        </HelpShell>
        <FeedbackDialog open=feedback_open/>
    }
}
