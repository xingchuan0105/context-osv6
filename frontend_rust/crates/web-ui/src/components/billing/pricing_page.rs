use crate::api_base::poc_api_base;
use crate::components::shell::{PublicSiteHeader, PublicFooter};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::components::ui::AppDialog;
use crate::i18n::{UiLocale, interpolate, lookup, use_i18n};
use leptos::prelude::*;
use web_sdk::{
    BillingPlan, BrowserRestClient, CheckoutRequest, TopupPack, WalletBalanceResponse,
};

#[component]
pub fn PricingPage(#[prop(optional)] locale_override: Option<UiLocale>) -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let loc = move || locale_override.unwrap_or_else(|| i18n.locale.get());
    let t = move |key: &'static str| lookup(loc(), key);
    let plans = RwSignal::new(Vec::<BillingPlan>::new());
    let wallet = RwSignal::new(None::<WalletBalanceResponse>);
    let topup_packs = RwSignal::new(Vec::<TopupPack>::new());
    let selected_pack = RwSignal::new(String::new());
    let selected_provider = RwSignal::new("alipay".to_string());
    let checkout_url = RwSignal::new(None::<String>);
    let error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let refresh = RwSignal::new(0_u64);
    let catalog_loading = RwSignal::new(true);
    let plans_failed = RwSignal::new(false);
    let interval = RwSignal::new("month".to_string());
    let agreed = RwSignal::new(false);
    let show_pay = RwSignal::new(false);

    Effect::new(move |_| {
        let generation = refresh.get();
        catalog_loading.set(true);
        error.set(None);
        let tok = if token.get_untracked().is_empty() {
            web_sdk::read_browser_auth().map(|a| a.token)
        } else {
            Some(token.get_untracked())
        };

        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), tok.clone());
            match client.get_billing_plans().await {
                Ok(resp) => {
                    plans.set(resp.plans.into_iter().map(|mut plan| { plan.current |= resp.current_plan_id == plan.plan_id; plan }).collect());
                    plans_failed.set(false);
                }
                Err(_) => { plans.set(Vec::new()); plans_failed.set(true); },
            }
            if tok.is_some() {
                match client.get_wallet_balance().await {
                    Ok(w) => wallet.set(Some(w)),
                    Err(err) => { wallet.set(None); error.set(Some(err.to_string())); }
                }
                match client.list_topup_packs().await {
                    Ok(packs) => { selected_pack.set(packs.first().map(|p| p.pack_id.clone()).unwrap_or_default()); topup_packs.set(packs); },
                    Err(err) => { topup_packs.set(Vec::new()); error.set(Some(err.to_string())); }
                }
            }
            if refresh.try_get_untracked() == Some(generation) { catalog_loading.set(false); }
        });
    });

    let checkout = move |plan_id: Option<String>| {
        if loading.get_untracked() { return; }
        let tok = if token.get_untracked().is_empty() {
            web_sdk::read_browser_auth().map(|a| a.token).unwrap_or_default()
        } else {
            token.get_untracked()
        };
        if tok.is_empty() {
            error.set(Some(t("pricing.loginRequired")));
            return;
        }
        if !agreed.get_untracked() {
            error.set(Some(t("pricing.agreeRequired")));
            return;
        }

        loading.set(true);
        error.set(None);
        let pack_id = selected_pack.get();
        let provider = selected_provider.get();
        let checkout_locale = loc();

        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let membership = plan_id.is_some();
            let req = CheckoutRequest {
                plan_id,
                provider: Some(provider),
                kind: Some(if membership { "subscription" } else { "wallet_topup" }.into()),
                topup_pack_id: if membership { None } else { Some(pack_id) },
            };
            match client.create_checkout_session(&req).await {
                Ok(resp) => {
                    checkout_url.set(Some(resp.url));
                    show_pay.set(true);
                }
                Err(err) => {
                    let msg = err.to_string();
                    error.set(Some(interpolate(
                        &lookup(checkout_locale, "pricing.checkoutFailed"),
                        &[("error", msg.as_str())],
                    )));
                }
            }
            loading.set(false);
        });
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.pricing")/>
        <div class="pricing-shell" data-testid="pricing-page">
            <header class="pricing-header">
                <div class="pricing-header-left">
                    <h1 class="pricing-title">{move || t("pricingTitle")}</h1>
                    <p class="pricing-subtitle">{move || t("pricingSubtitle")}</p>
                </div>
            </header>

            <main class="pricing-content">
                <div class="pricing-interval" data-testid="interval-toggle">
                    <CosButton size=CosButtonSize::Sm test_id="interval-month" on_click=Callback::new(move |_| interval.set("month".to_string())) active=move || interval.get() == "month" pressed=Signal::derive(move || interval.get() == "month")>
                        {move || t("pricingMonthly")}
                    </CosButton>
                    <CosButton size=CosButtonSize::Sm test_id="interval-year" on_click=Callback::new(move |_| interval.set("year".to_string())) active=move || interval.get() == "year" pressed=Signal::derive(move || interval.get() == "year")>
                        {move || t("pricingYearly")}
                    </CosButton>
                </div>
                <p class="settings-error" role="status" hidden=move || !plans_failed.get() data-testid="plans-fallback">
                    {move || t("pricing.catalogFailed")}
                </p>
                <p role="status" hidden=move || !catalog_loading.get()>{move || t("common.loading")}</p>
                <Show when=move || plans_failed.get()>
                    <CosButton size=CosButtonSize::Sm test_id="pricing-retry" loading=move || catalog_loading.get() on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>{move || t("common.retry")}</CosButton>
                </Show>
                    <div class="topup-provider-selector">
                        <label class="topup-label">{move || t("pricingPayMethodLabel")}</label>
                        <div class="topup-providers-row">
                            <CosButton size=CosButtonSize::Sm test_id="provider-alipay" on_click=Callback::new(move |_| selected_provider.set("alipay".to_string())) active=move || selected_provider.get() == "alipay" pressed=Signal::derive(move || selected_provider.get() == "alipay")>
                                {move || t("pricing.alipayButton")}
                            </CosButton>
                            <CosButton size=CosButtonSize::Sm test_id="provider-creem" on_click=Callback::new(move |_| selected_provider.set("creem".to_string())) active=move || selected_provider.get() == "creem" pressed=Signal::derive(move || selected_provider.get() == "creem")>
                                {move || t("pricing.creemButton")}
                            </CosButton>
                        </div>
                    </div>

                    {move || {
                        error.get().map(|msg| {
                            view! {
                                <p class="settings-error" role="alert" data-testid="topup-error">
                                    {msg}
                                </p>
                            }
                        })
                    }}

                    <label class="pricing-agree">
                        <input
                            type="checkbox"
                            data-testid="pricing-agree"
                            prop:checked=move || agreed.get()
                            on:change=move |ev| {
                                let checked = event_target_checked(&ev);
                                agreed.set(checked);
                            }
                        />
                        {move || t("pricing.agreeLabel")}
                    </label>


                <section class="pricing-plans-section">
                    <div class="pricing-plans-grid" data-testid="plans-grid">
                        {move || {
                            let live = plans.get();
                            let selected = interval.get();
                            let cards: Vec<_> = live.into_iter()
                                .filter(|plan| plan.interval == selected || plan.plan_id == "free")
                                .collect();
                            cards
                                .into_iter()
                                .map(|plan| {
                                    let popular = plan.plan_id == "plus";
                                    let free = plan.plan_id == "free";
                                    let purchase_id = plan.plan_id.clone();
                                    let test_id = format!("plan-{}", plan.plan_id);
                                    let purchasable = plan.checkout_available;
                                    let current = plan.current;
                                    let name = plan.name;
                                    let price_cny = plan.price_label_cny;
                                    let price_usd = plan.price_label_usd;
                                    let desc = plan.description;
                                    let limits = plan_rolling_limits(&purchase_id);
                                    let margin = plan_margin(&purchase_id);
                                    let period_key = if selected == "year" { "pricingYearlyInterval" } else { "pricingMonthlyInterval" };
                                    view! {
                                        <div
                                            class=if popular { "pricing-plan-card is-popular" } else { "pricing-plan-card" }
                                            data-testid=test_id
                                        >
                                            {popular.then(|| view! {
                                                <span class="pricing-popular-badge" data-testid="plan-popular-badge">{t("pricingTierPlusBadge")}</span>
                                            })}
                                            <h2 class="pricing-plan-name">{name}</h2>
                                            <div class="pricing-plan-price">
                                                {price_cny}
                                                <span class="pricing-plan-period">
                                                    {move || t(period_key)}
                                                </span>
                                            </div>
                                            {(!price_usd.is_empty()).then(|| {
                                                view! { <div class="pricing-plan-price-alt">{price_usd}</div> }
                                            })}
                                            {limits.map(|(h5, d7)| {
                                                view! {
                                                    <ul class="pricing-plan-features">
                                                        <li>{interpolate(&lookup(loc(), "pricing.limitApprox5h"), &[("tokens", format_compact_token(h5).as_str())])}</li>
                                                        <li>{interpolate(&lookup(loc(), "pricing.limitApprox7d"), &[("tokens", format_compact_token(d7).as_str())])}</li>
                                                        <li>{interpolate(&lookup(loc(), "pricing.marginLabel"), &[("m", format!("{margin}").as_str())])}</li>
                                                    </ul>
                                                }
                                            })}
                                            <p class="pricing-plan-desc">{desc}</p>
                                            <CosButton kind=CosButtonKind::Primary block=true test_id="subscribe-plan" disabled=move || current || free || !purchasable || catalog_loading.get() on_click=Callback::new(move |_| checkout(Some(purchase_id.clone())))>{move || t(if current { "pricing.currentPlan" } else if free { "pricing.freePlan" } else if loading.get() { "common.saving" } else { "pricing.subscribe" })}</CosButton>
                                        </div>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                </section>

                <section id="topup" class="settings-panel pricing-topup-section" data-testid="topup-panel">
                    <header class="settings-panel-header">
                        <h2 class="settings-panel-title">{move || t("pricingTopupTitle")}</h2>
                        <p class="settings-panel-desc">
                            {move || t("pricingTopupBody")}
                        </p>
                    </header>

                    <div class="settings-usage-cards">
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || t("pricingWalletBalance").replace("{balance}", "")}</span>
                            <span class="settings-usage-value" data-testid="wallet-balance">
                                {move || {
                                    wallet
                                        .get()
                                        .map(|w| format!("¥{:.2}", (w.balance_fen as f64) / 100.0))
                                        .unwrap_or_else(|| t("common.unknown"))
                                }}
                            </span>
                        </div>
                    </div>

                    <div class="topup-pack-selector">
                        <label class="topup-label">{move || t("pricingTopupPacksLabel")}</label>
                        <div class="topup-packs-row">
                            {move || {
                                let packs = topup_packs.get();
                                let items: Vec<_> = packs.into_iter().map(|pack| (pack.pack_id, pack.amount_yuan)).collect();
                                items
                                    .into_iter()
                                    .map(|(id, yuan)| {
                                        let id_click = id.clone();
                                        let id_pressed = id.clone();
                                        let test_id = format!("pack-{yuan}");
                                        view! {
                                            <CosButton
                                                size=CosButtonSize::Sm
                                                active=move || selected_pack.get() == id
                                                    pressed=Signal::derive(move || selected_pack.get() == id_pressed)
                                                    test_id=test_id
                                                        on_click=Callback::new(move |_| selected_pack.set(id_click.clone()))
                                            >
                                                {format!("¥{yuan}")}
                                            </CosButton>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </div>

                    <div class="topup-action-row">
                        <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg block=true test_id="btn-start-topup" disabled=move || catalog_loading.get() || selected_pack.get().is_empty() on_click=Callback::new(move |_| checkout(None))>
                            {move || if loading.get() { t("pricingTopupLoading") } else { t("pricing.topupNow") }}
                        </CosButton>
                    </div>

                    <section class="pricing-faq" data-testid="pricing-faq">
                        <h2>{move || t("pricingFaqTitle")}</h2>
                        <details>
                            <summary>{move || t("pricing.faqBalance")}</summary>
                            <p>{move || t("pricing.faqBalanceAnswer")}</p>
                        </details>
                        <details>
                            <summary>{move || t("pricing.faqAnytime")}</summary>
                            <p>{move || t("pricing.faqAnytimeAnswer")}</p>
                        </details>
                    </section>

                    <AppDialog open=Signal::derive(move || show_pay.get()) title_key="pricing.payDialog" test_id="pay-qr-dialog" on_close=Callback::new(move |_| show_pay.set(false))>
                            {move || {
                                checkout_url.get().map(|url| {
                                    view! {
                                        <div class="topup-success-redirect" data-testid="checkout-redirect-box">
                                            <p data-testid="pay-qr">{t("pricing.payHint")}</p>
                                            <a href=url.clone() class="dashboard-chat-link" target="_blank" rel="noreferrer" data-testid="pay-link">
                                                {t("pricing.payLink")}
                                            </a>
                                        </div>
                                    }
                                })
                            }}
                    </AppDialog>
                </section>
            </main>
        </div>
    }
}

/// 产品面约 tokens 限额（对齐生产前端 planLimits 表；API 未下发限额字段时的呈现口径）。
fn plan_rolling_limits(plan_id: &str) -> Option<(u64, u64)> {
    match plan_id {
        "free" => Some((100_000, 400_000)),
        "plus" => Some((600_000, 4_000_000)),
        "pro" => Some((2_500_000, 15_000_000)),
        _ => None,
    }
}

/// 方案折算乘数 M（free 2.0 / plus 1.5 / pro 1.3）。
fn plan_margin(plan_id: &str) -> f64 {
    match plan_id {
        "plus" => 1.5,
        "pro" => 1.3,
        _ => 2.0,
    }
}

fn format_compact_token(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{}M", n / 1_000_000)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

#[component]
pub fn ZhPricingPage() -> impl IntoView {
    view! {
        <PublicSiteHeader locale="zh" active="pricing"/>
        <PricingPage/>
        <PublicFooter/>
    }
}
