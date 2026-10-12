//! `/integrations` 帮助壳内正文：客户端集成卡片区。
//! 卡片全部来自清单中 path 以 `/integrations/` 开头的文章——
//! 新客户端接入页只需加清单条目与 md 文件，此处自动出现。

use crate::docs::{self, DocSection};
use crate::i18n::{UiLocale, lookup};
use leptos::prelude::*;

#[component]
pub fn IntegrationsIndexBody(locale: UiLocale) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let cards: Vec<(String, String, String)> = docs::DOCS
        .iter()
        .filter(|d| {
            d.section == DocSection::Api && d.path.starts_with("/integrations/")
        })
        .map(|d| {
            let desc = docs::resolve(d, locale)
                .map(|r| r.meta.description)
                .unwrap_or_default();
            (d.locale_path(locale), d.nav_title(locale), desc)
        })
        .collect();

    view! {
        <leptos_meta::Title text=move || t("docsHelp.integrationsIndex")/>
        <article class="help-doc integrations-index" data-testid="integrations-page">
            <header class="help-doc-head">
                <h1>{t("docsHelp.integrationsIndex")}</h1>
                <p class="help-doc-lede">{t("docsHelp.integrationsSub")}</p>
            </header>
            <div class="help-card-grid">
                {cards.into_iter().map(|(href, title, desc)| view! {
                    <a href=href class="pub-card pub-card-link">
                        <strong>{title}</strong>
                        <span class="pub-card-desc">{desc}</span>
                    </a>
                }).collect::<Vec<_>>()}
            </div>
            <p class="help-doc-lede">
                <a href=move || docs::find_by_id("api-access").map(|d| d.locale_path(locale)).unwrap_or_else(|| "/help/api-access".to_string())>
                    {t("docsHelp.apiAccessLink")}
                </a>
            </p>
        </article>
    }
}
