use crate::i18n::use_i18n;
use leptos::prelude::*;
use leptos_meta::Html;

#[component]
pub fn PublicLayout(#[prop(default = "")] locale: &'static str, children: Children) -> impl IntoView {
    let i18n = use_i18n();
    // SSR 外壳固定 zh-CN；/en/* 子树经此 prop 让首屏 HTML 带上正确 lang。
    let html_lang = if locale == "en" { "en" } else { "zh-CN" };
    view! {
        <Html {..} lang=html_lang/>
        <div class="public-layout">
            <header class="public-layout-header">
                <a href="/chat" class="app-navigation-brand">"Context-OS"</a>
                <a href="/chat">{move || if locale == "en" { crate::i18n::lookup(crate::i18n::UiLocale::En, "navigation.chat") } else { i18n.t("navigation.chat") }}</a>
            </header>
            <div class="public-layout-content">{children()}</div>
        </div>
    }
}
