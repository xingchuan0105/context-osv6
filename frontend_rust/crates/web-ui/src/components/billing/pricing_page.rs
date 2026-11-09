use crate::api_base::poc_api_base;
use crate::components::shell::focus_shell::FocusShell;
use crate::components::shell::{PublicSiteHeader, PublicFooter};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::{UiLocale, interpolate, lookup, use_i18n};
use leptos::prelude::*;
use web_sdk::{BillingPlan, BrowserRestClient};

/// B9 定价页：登录态 FocusShell（专注页），匿名态公开页头。
/// 页内不再承担支付——套餐卡 CTA 直达 /checkout，钱包充值走 /topup。
#[component]
pub fn PricingPage(#[prop(optional)] locale_override: Option<UiLocale>) -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let loc = move || locale_override.unwrap_or_else(|| i18n.locale.get());
    let t = move |key: &'static str| lookup(loc(), key);
    let plans = RwSignal::new(Vec::<BillingPlan>::new());
    let catalog_loading = RwSignal::new(true);
    let plans_failed = RwSignal::new(false);
    let interval = RwSignal::new("month".to_string());
    let refresh = RwSignal::new(0_u64);

    // 套餐目录是公开数据：匿名也要拉取（鉴权仅影响外壳与 CTA 去向）。
    Effect::new(move |_| {
        let generation = refresh.get();
        catalog_loading.set(true);
        let tok = {
            let t = token.get_untracked();
            if t.is_empty() { web_sdk::read_browser_auth().map(|a| a.token) } else { Some(t) }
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
            if refresh.try_get_untracked() == Some(generation) { catalog_loading.set(false); }
        });
    });

    let authed = move || {
        !token.get().is_empty() || web_sdk::read_browser_auth().is_some()
    };
    // 外壳分支必须等水合完成：服务端读不到浏览器凭据，SSR 恒渲染公开壳；
    // 若首帧就按登录态渲染，SSR/客户端分支错位会触发 hydration panic。
    let mounted = RwSignal::new(false);
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let cb = wasm_bindgen::closure::Closure::once(move || mounted.set(true));
        if let Some(w) = web_sys::window() {
            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
        }
        cb.forget();
    }
    let plan_rank = |plan_id: &str| -> u8 {
        match plan_id {
            "free" => 0,
            "plus" | "plus-year" => 1,
            "pro" | "pro-year" => 2,
            _ => 1,
        }
    };

    let content = move || {
        view! {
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
                        // 只在真失败时出文字：SSR 首帧没有套餐数据，常驻的错误文案会被
                        // 抓取器读成「这个页面加载失败」，比不放更强。
                        {move || plans_failed.get().then(|| t("pricing.catalogFailed"))}
                    </p>
                    <p role="status" hidden=move || !catalog_loading.get()>{move || catalog_loading.get().then(|| t("common.loading"))}</p>
                    <Show when=move || plans_failed.get()>
                        <CosButton size=CosButtonSize::Sm test_id="pricing-retry" loading=move || catalog_loading.get() on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>{move || t("common.retry")}</CosButton>
                    </Show>

                    <section class="pricing-plans-section">
                        <div class="pricing-plans-grid" data-testid="plans-grid">
                            {move || {
                                let live = plans.get();
                                let selected = interval.get();
                                let current_rank = live.iter().find(|p| p.current).map(|p| plan_rank(&p.plan_id)).unwrap_or(0);
                                let live_lookup = live.clone();
                                let month_price_of = move |year_id: &str| -> Option<String> {
                                    let base = year_id.strip_suffix("-year")?;
                                    live_lookup.iter().find(|p| p.plan_id == base).map(|p| p.price_label_cny.clone())
                                };
                                let cards: Vec<_> = live.into_iter()
                                    .filter(|plan| plan.interval == selected || plan.plan_id == "free")
                                    .collect();
                                cards
                                    .into_iter()
                                    .map(|plan| {
                                        let popular = plan.plan_id == "plus" || plan.plan_id == "plus-year";
                                        let free = plan.plan_id == "free";
                                        let purchase_id = plan.plan_id.clone();
                                        let test_id = format!("plan-{}", plan.plan_id);
                                        let purchasable = plan.checkout_available;
                                        // 「当前计划」只对登录用户成立；匿名态不出现已购标识。
                                        let current = plan.current && authed();
                                        let lower_tier = !current && plan_rank(&plan.plan_id) < current_rank;
                                        let name = plan.name;
                                        let price_cny = plan.price_label_cny;
                                        let price_usd = plan.price_label_usd;
                                        let desc = plan.description;
                                        let limits = plan_rolling_limits(&purchase_id);
                                        let margin = plan_margin(&purchase_id);
                                        let period_key = if selected == "year" { "pricingYearlyInterval" } else { "pricingMonthlyInterval" };
                                        let month_equiv = if selected == "year" { month_price_of(&purchase_id) } else { None };
                                        let checkout_href = Signal::derive(move || format!("/checkout?plan={}", purchase_id));
                                        let login_href = Signal::derive(|| "/login?next=/pricing".to_string());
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
                                                {month_equiv.map(|m| view! {
                                                    <div class="pricing-plan-price-alt" data-testid="plan-month-equiv">
                                                        {interpolate(&lookup(loc(), "pricing.yearlyEquiv"), &[("price", m.as_str())])}
                                                    </div>
                                                })}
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
                                                {move || {
                                                    if current {
                                                        view! { <CosButton kind=CosButtonKind::Primary block=true test_id="subscribe-plan" disabled=true>{move || t("pricing.currentPlan")}</CosButton> }.into_any()
                                                    } else if free || lower_tier {
                                                        view! { <></> }.into_any()
                                                    } else if !authed() {
                                                        view! { <CosButton kind=CosButtonKind::Primary block=true href=login_href test_id="subscribe-plan">{move || t("pricing.subscribe")}</CosButton> }.into_any()
                                                    } else if !purchasable {
                                                        view! {
                                                            <div>
                                                                <CosButton kind=CosButtonKind::Primary block=true test_id="subscribe-plan" disabled=true>{move || t("pricing.subscribe")}</CosButton>
                                                                <p class="pricing-plan-note" data-testid="plan-unavailable-note">{move || t("pricing.checkoutUnavailable")}</p>
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        view! { <CosButton kind=CosButtonKind::Primary block=true href=checkout_href test_id="subscribe-plan">{move || t("pricing.subscribe")}</CosButton> }.into_any()
                                                    }
                                                }}
                                            </div>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </section>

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
                </main>
            </div>
        }.into_any()
    };

    view! {
        <leptos_meta::Title text=move || t("pageTitle.pricing")/>
        <leptos_meta::Meta name="description" content=move || t("pricing.seoDescription")/>
        {move || if mounted.get() && authed() {
            view! { <FocusShell>{content()}</FocusShell> }.into_any()
        } else {
            view! {
                <PublicSiteHeader locale=if locale_override == Some(UiLocale::En) { "en" } else { "zh" } active="pricing"/>
                {content()}
                <PublicFooter locale_override=locale_override.unwrap_or_else(|| i18n.locale.get())/>
            }.into_any()
        }}
    }
}

/// 产品面约 tokens 限额（对齐生产前端 planLimits 表；API 未下发限额字段时的呈现口径）。
fn plan_rolling_limits(plan_id: &str) -> Option<(u64, u64)> {
    match plan_id {
        "free" => Some((100_000, 400_000)),
        "plus" | "plus-year" => Some((600_000, 4_000_000)),
        "pro" | "pro-year" => Some((2_500_000, 15_000_000)),
        _ => None,
    }
}

/// 方案折算乘数 M（free 2.0 / plus 1.5 / pro 1.3）。
fn plan_margin(plan_id: &str) -> f64 {
    match plan_id {
        "plus" | "plus-year" => 1.5,
        "pro" | "pro-year" => 1.3,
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
    // `/pricing` 之前只有 Title，缺 canonical/hreflang（GSC 里该页无声明规范网址）。
    // 只在 zh 入口补，`/en/pricing` 由 EnPricingPage 自己声明，否则会重复。
    view! {
        <leptos_meta::Link rel="canonical" href="/pricing"/>
        <leptos_meta::Link rel="alternate" hreflang="zh-CN" href="/pricing"/>
        <leptos_meta::Link rel="alternate" hreflang="en" href="/en/pricing"/>
        <leptos_meta::Link rel="alternate" hreflang="x-default" href="/pricing"/>
        <PricingPage/>
    }
}
