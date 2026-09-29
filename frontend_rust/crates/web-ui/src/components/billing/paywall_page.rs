use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use leptos::prelude::*;

#[component]
pub fn PaywallPage() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.paywall")/>
        <div class="auth-page-container" data-testid="paywall-page">
            <main class="auth-card" aria-label=move || i18n.t("paywall.title")>
                <header class="auth-header">
                    <h1 class="auth-title">{move || i18n.t("paywall.title")}</h1>
                    <p class="auth-subtitle">{move || i18n.t("paywall.subtitle")}</p>
                </header>
                <div class="paywall-body">
                    <p class="paywall-desc">
                        {move || i18n.t("paywall.body")}
                    </p>
                    <div class="paywall-actions">
                        <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg block=true href="/pricing" test_id="goto-pricing-btn">
                            {move || i18n.t("paywall.pricingCta")}
                        </CosButton>
                        <a href=crate::routes::dest::TOPUP class="dashboard-chat-link" data-testid="goto-topup-btn">
                            {move || i18n.t("paywall.topupCta")}
                        </a>
                    </div>
                </div>
            </main>
        </div>
    }
}
