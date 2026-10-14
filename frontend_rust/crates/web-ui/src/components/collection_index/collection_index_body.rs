//! 集合索引正文：卡片自动派生自清单中 `path` 以 `{entry.path}/` 开头的文章。
//! `/compare`、`/scenarios` 等下钻族共用——新增子页只需清单条目与 md 文件，
//! 索引页无需改动。空集合渲染为空网格（子页未注册前索引页不挂）。

use crate::docs::{self, DocEntry};
use crate::i18n::{UiLocale, lookup};
use leptos::prelude::*;

#[component]
pub fn CollectionIndexBody(locale: UiLocale, entry: &'static DocEntry) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let prefix = format!("{}/", entry.path);
    let cards: Vec<(String, String, String)> = docs::DOCS
        .iter()
        .filter(|d| d.path.starts_with(prefix.as_str()))
        .map(|d| {
            let desc = docs::resolve(d, locale)
                .map(|r| r.meta.description)
                .unwrap_or_default();
            (d.locale_path(locale), d.nav_title(locale), desc)
        })
        .collect();
    let title = entry.nav_title(locale);
    // 副标题键按索引入口 id 显式映射；新增族时在 messages.json 与这里各加一行。
    let sub_key = match entry.id {
        "compare-index" => "docsHelp.compareSub",
        "scenarios-index" => "docsHelp.scenariosSub",
        _ => "",
    };

    view! {
        <leptos_meta::Title text=title.clone()/>
        <article class="help-doc collection-index" data-testid="collection-index-page">
            <header class="help-doc-head">
                <h1>{title}</h1>
                <p class="help-doc-lede">{t(sub_key)}</p>
            </header>
            <div class="help-card-grid">
                {cards.into_iter().map(|(href, title, desc)| view! {
                    <a href=href class="pub-card pub-card-link">
                        <strong>{title}</strong>
                        <span class="pub-card-desc">{desc}</span>
                    </a>
                }).collect::<Vec<_>>()}
            </div>
        </article>
    }
}
