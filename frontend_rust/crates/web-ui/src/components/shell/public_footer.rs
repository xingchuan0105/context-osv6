use crate::i18n::{UiLocale, use_i18n};
use crate::routes::dest;
use leptos::prelude::*;

/// 有 /en/* 镜像的公开路由；/chat、/topup 等应用内路径不做英文镜像。
const EN_MIRROR: &[&str] = &[
    "/help",
    "/pricing",
    "/legal",
    "/legal/terms",
    "/legal/privacy",
    "/legal/licenses",
];

#[component]
pub fn PublicFooter(#[prop(optional)] locale_override: Option<UiLocale>) -> impl IntoView {
    let i18n = use_i18n();
    // en 页脚指向 /en 镜像路由；无镜像的目标（/chat、/topup）保持原路径。
    let l = move |href: &'static str| {
        let en = locale_override.unwrap_or_else(|| i18n.locale.get()) == UiLocale::En;
        if en && EN_MIRROR.contains(&href) {
            format!("/en{href}")
        } else {
            href.to_string()
        }
    };
    view! {
        <footer class="product-chrome-footer" data-testid="product-chrome-footer">
            <nav
                class="product-chrome-footer-nav"
                aria-label=move || i18n.t("productChrome.footerNavLabel")
            >
                <a href="https://www.contextlm.top" rel="noopener noreferrer">
                    {move || i18n.t("productChrome.brandHomeShort")}
                </a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::CHAT)>{move || i18n.t("productChrome.productHome")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::HELP)>{move || i18n.t("productChrome.help")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::PRICING)>{move || i18n.t("productChrome.pricing")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::TOPUP)>{move || i18n.t("productChrome.topup")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::LEGAL)>{move || i18n.t("productChrome.legalCenter")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::LEGAL_TERMS)>{move || i18n.t("productChrome.terms")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::LEGAL_PRIVACY)>{move || i18n.t("productChrome.privacy")}</a>
                <span aria-hidden="true">"·"</span>
                <a href=move || l(dest::LEGAL_LICENSES)>{move || i18n.t("productChrome.licenses")}</a>
            </nav>
            <div>"© 2026 Context OS"</div>
        </footer>
    }
}
