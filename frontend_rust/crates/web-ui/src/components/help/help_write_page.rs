use crate::components::shell::AppShell;
use crate::i18n::use_i18n;
use leptos::prelude::*;

/// 长文与提示词编写建议（应用内静态长文）。
#[component]
pub fn HelpWritePage() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <AppShell title=Signal::derive(move || i18n.t("helpWrite.title"))>
        <leptos_meta::Title text=move || i18n.t("helpWrite.pageTitle")/>
        <div class="help-shell" data-testid="help-write-page">
            <header class="help-header">
                <crate::components::shell::BackToContext/>
                <a href="/help" class="settings-back-link">{move || i18n.t("helpWrite.back")}</a>
                <h1 class="help-title">{move || i18n.t("helpWrite.title")}</h1>
            </header>
            <main class="help-content help-article">
                <section class="help-article-section">
                    <h2>{move || i18n.t("helpWrite.s1h")}</h2>
                    <p>{move || i18n.t("helpWrite.s1p")}</p>
                    <ul>
                        <li>{move || i18n.t("helpWrite.s1l1")}</li>
                        <li>{move || i18n.t("helpWrite.s1l2")}</li>
                        <li>{move || i18n.t("helpWrite.s1l3")}</li>
                    </ul>
                </section>
                <section class="help-article-section">
                    <h2>{move || i18n.t("helpWrite.s2h")}</h2>
                    <p>{move || i18n.t("helpWrite.s2p")}</p>
                    <ul>
                        <li>{move || i18n.t("helpWrite.s2l1")}</li>
                        <li>{move || i18n.t("helpWrite.s2l2")}</li>
                    </ul>
                </section>
                <section class="help-article-section">
                    <h2>{move || i18n.t("helpWrite.s3h")}</h2>
                    <p>{move || i18n.t("helpWrite.s3p")}</p>
                    <ul>
                        <li>{move || i18n.t("helpWrite.s3l1")}</li>
                        <li>{move || i18n.t("helpWrite.s3l2")}</li>
                        <li>{move || i18n.t("helpWrite.s3l3")}</li>
                        <li>{move || i18n.t("helpWrite.s3l4")}</li>
                    </ul>
                    <p>{move || i18n.t("helpWrite.s3p2")}</p>
                </section>
                <section class="help-article-section">
                    <h2>{move || i18n.t("helpWrite.s4h")}</h2>
                    <ul>
                        <li>{move || i18n.t("helpWrite.s4l1")}</li>
                        <li>{move || i18n.t("helpWrite.s4l2")}</li>
                        <li>{move || i18n.t("helpWrite.s4l3")}</li>
                    </ul>
                </section>
            </main>
        </div>
        </AppShell>
    }
}
