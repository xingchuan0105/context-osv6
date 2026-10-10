use crate::api_base::poc_api_base;
use crate::components::shell::focus_shell::FocusShell;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::{lookup, use_i18n};
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use web_sdk::{BillingPlan, BrowserRestClient, CheckoutRequest};

/// B9 订阅收银台：左深色订单摘要 / 右浅色支付区。
/// CNY↔支付宝、USD↔Creem 联动；支付宝原位二维码 + 轮询订单，Creem 跳托管页。
#[component]
pub fn CheckoutPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let query = use_query_map();
    let navigate = leptos_router::hooks::use_navigate();
    let loc = move || i18n.locale.get();
    let t = move |key: &'static str| lookup(loc(), key);

    let plan_param = Signal::derive(move || query.with(|q| q.get("plan").unwrap_or_default()));
    let plans = RwSignal::new(Vec::<BillingPlan>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let currency = RwSignal::new("cny".to_string());
    let interval_sel = RwSignal::new("month".to_string());
    let submitting = RwSignal::new(false);
    let order_pending = RwSignal::new(None::<String>); // order_id 已创建，等待支付
    let pay_url = RwSignal::new(None::<String>);
    let pay_state = RwSignal::new("idle".to_string()); // idle|waiting|paid|failed|timeout

    let authed = move || !token.get().is_empty() || web_sdk::read_browser_auth().is_some();
    // 邮箱写在取数 Effect 里：浏览器存储只能在水合后读，SSR/水合期保持空串。
    let email = RwSignal::new(String::new());

    // 未登录直接跳登录；登录后回跳到本页。
    let nav_login = navigate.clone();
    Effect::new(move |_| {
        if !authed() {
            let next = format!("/checkout?plan={}", plan_param.get_untracked());
            nav_login(&format!("/login?next={}", urlencoding(&next)), Default::default());
        }
    });

    Effect::new(move |_| {
        if !authed() {
            return;
        }
        if let Some(auth) = web_sdk::read_browser_auth() {
            email.set(auth.user.email);
        }
        let tok = token.get_untracked().non_empty_or_browser();
        loading.set(true);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), tok);
            match client.get_billing_plans().await {
                Ok(resp) => plans.set(resp.plans),
                Err(err) => error.set(Some(crate::errors::describe_transport(&err))),
            }
            loading.set(false);
        });
    });

    // 选中套餐：query plan 优先，interval 切换找同档位另一周期档。
    let selected_plan = Signal::derive(move || {
        let id = plan_param.get();
        let live = plans.get();
        live.iter().find(|p| p.plan_id == id).cloned().or_else(|| {
            let base = id.strip_suffix("-year").unwrap_or(&id);
            live.iter()
                .find(|p| {
                    (p.plan_id == base || p.plan_id == format!("{base}-year"))
                        && p.interval == interval_sel.get()
                })
                .cloned()
        })
    });
    Effect::new(move |_| {
        if let Some(p) = selected_plan.get() {
            interval_sel.set(p.interval.clone());
        }
    });

    let provider = move || if currency.get() == "usd" { "creem" } else { "alipay" };

    let submit = move |_| {
        if submitting.get_untracked() || pay_state.get_untracked() == "waiting" { return; }
        let Some(plan) = selected_plan.get_untracked() else { return; };
        let tok = token.get_untracked().non_empty_or_browser();
        let Some(tok) = tok else { return; };
        submitting.set(true);
        error.set(None);
        let provider = provider();
        let nav = navigate.clone();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()));
            let req = CheckoutRequest {
                plan_id: Some(plan.plan_id.clone()),
                provider: Some(provider.to_string()),
                kind: Some("subscription".into()),
                topup_pack_id: None,
            };
            match client.create_checkout_session(&req).await {
                Ok(resp) => {
                    pay_url.set(Some(resp.url.clone()));
                    if provider == "creem" {
                        // Creem 托管页：整页跳转，回跳到 /upgrade/success。
                        #[cfg(target_arch = "wasm32")]
                        if let Some(w) = web_sys::window() {
                            let _ = w.location().assign(&resp.url);
                        }
                        submitting.set(false);
                        return;
                    }
                    if let Some(oid) = resp.order_id.clone() {
                        order_pending.set(Some(oid.clone()));
                        pay_state.set("waiting".into());
                        // 支付宝：原位二维码 + 轮询订单状态。
                        poll_order_until(tok, oid, pay_state, move |p: &str| nav(p, Default::default())).await;
                    }
                }
                Err(err) => {
                    error.set(Some(crate::errors::describe_transport(&err)));
                    pay_state.set("failed".into());
                }
            }
            submitting.set(false);
        });
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.checkout")/>
        <FocusShell>
        <div class="checkout-shell" data-testid="checkout-page">
            <main class="checkout-grid">
                <aside class="checkout-summary">
                    <h1 class="checkout-summary-title">{move || t("checkout.summaryTitle")}</h1>
                    {move || selected_plan.get().map(|p| {
                        let name = p.name.clone();
                        let cny = p.price_label_cny.clone();
                        let usd = p.price_label_usd.clone();
                        view! {
                            <div class="checkout-plan" data-testid="checkout-plan-name">{name}</div>
                            <div class="checkout-price" data-testid="checkout-price">
                                {move || if currency.get() == "usd" { usd.clone() } else { cny.clone() }}
                            </div>
                        }.into_any()
                    })}
                    <div class="checkout-controls">
                        <div class="checkout-toggle" data-testid="checkout-currency-toggle">
                            <CosButton size=CosButtonSize::Sm test_id="currency-cny" active=move || currency.get() == "cny" pressed=Signal::derive(move || currency.get() == "cny") on_click=Callback::new(move |_| currency.set("cny".into()))>"CNY"</CosButton>
                            <CosButton size=CosButtonSize::Sm test_id="currency-usd" active=move || currency.get() == "usd" pressed=Signal::derive(move || currency.get() == "usd") on_click=Callback::new(move |_| currency.set("usd".into()))>"USD"</CosButton>
                        </div>
                        <div class="checkout-toggle" data-testid="checkout-interval-toggle">
                            <CosButton size=CosButtonSize::Sm test_id="checkout-month" active=move || interval_sel.get() == "month" pressed=Signal::derive(move || interval_sel.get() == "month") on_click=Callback::new(move |_| interval_sel.set("month".into()))>{move || t("pricingMonthly")}</CosButton>
                            <CosButton size=CosButtonSize::Sm test_id="checkout-year" active=move || interval_sel.get() == "year" pressed=Signal::derive(move || interval_sel.get() == "year") on_click=Callback::new(move |_| interval_sel.set("year".into()))>{move || t("pricingYearly")}</CosButton>
                        </div>
                        <Show when=move || interval_sel.get() == "year">
                            <p class="checkout-saving" data-testid="checkout-saving">{move || t("checkout.yearlySaving")}</p>
                        </Show>
                    </div>
                    <dl class="checkout-totals">
                        <div><dt>{move || t("checkout.subtotal")}</dt><dd data-testid="checkout-subtotal">{move || selected_plan.get().map(|p| if currency.get() == "usd" { p.price_label_usd } else { p.price_label_cny }).unwrap_or_default()}</dd></div>
                        <div class="checkout-total"><dt>{move || t("checkout.dueToday")}</dt><dd data-testid="checkout-due">{move || selected_plan.get().map(|p| if currency.get() == "usd" { p.price_label_usd } else { p.price_label_cny }).unwrap_or_default()}</dd></div>
                    </dl>
                </aside>
                <section class="checkout-pay">
                    <h2 class="checkout-pay-title">{move || t("checkout.payTitle")}</h2>
                    <label class="settings-field-label">{move || t("checkout.emailLabel")}</label>
                    <p class="checkout-email" data-testid="checkout-email">{move || email.get()}</p>
                    <label class="settings-field-label">{move || t("checkout.methodLabel")}</label>
                    <div class="checkout-methods" role="radiogroup" data-testid="checkout-methods">
                        <CosButton size=CosButtonSize::Sm test_id="method-alipay" active=move || currency.get() == "cny" pressed=Signal::derive(move || currency.get() == "cny") on_click=Callback::new(move |_| currency.set("cny".into()))>{move || t("pricing.alipayButton")}</CosButton>
                        <CosButton size=CosButtonSize::Sm test_id="method-creem" active=move || currency.get() == "usd" pressed=Signal::derive(move || currency.get() == "usd") on_click=Callback::new(move |_| currency.set("usd".into()))>{move || t("pricing.creemButton")}</CosButton>
                    </div>
                    <p class="checkout-terms">{move || t("checkout.termsNote")}</p>
                    {move || error.get().map(|e| view! { <p role="alert" class="chat-error" data-testid="checkout-error">{e}</p> })}
                    {move || (pay_state.get() == "waiting").then(|| view! {
                        <div class="checkout-qr" data-testid="checkout-qr">
                            <p role="status">{move || t("checkout.waitingPayment")}</p>
                            {move || pay_url.get().map(|u| view! { <a href=u class="dashboard-chat-link" data-testid="checkout-pay-link">{move || t("checkout.openPayPage")}</a> })}
                        </div>
                    })}
                    {move || (pay_state.get() == "failed").then(|| view! {
                        <p role="alert" class="chat-error" data-testid="checkout-failed">{move || t("checkout.paymentFailed")}</p>
                    })}
                    {move || (pay_state.get() == "timeout").then(|| view! {
                        <p role="alert" class="chat-error" data-testid="checkout-timeout">{move || t("checkout.timeout")}</p>
                    })}
                    <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg block=true test_id="checkout-submit"
                        disabled=move || submitting.get() || selected_plan.get().is_none() || pay_state.get() == "waiting"
                        loading=move || submitting.get() || pay_state.get() == "waiting"
                        on_click=Callback::new(submit)>
                        {move || t("checkout.payAction")}
                    </CosButton>
                </section>
            </main>
            <p role="status" hidden=move || !loading.get()>{move || i18n.t("common.loading")}</p>
        </div>
        </FocusShell>
    }
}

fn urlencoding(s: &str) -> String {
    s.replace('?', "%3F").replace('&', "%26").replace('=', "%3D")
}

trait TokenOrBrowser {
    fn non_empty_or_browser(&self) -> Option<String>;
}
impl TokenOrBrowser for String {
    fn non_empty_or_browser(&self) -> Option<String> {
        if self.is_empty() { web_sdk::read_browser_auth().map(|a| a.token) } else { Some(self.clone()) }
    }
}

/// 轮询订单直到 paid；超时或失败写入 pay_state。约 24 次 × 2.5s。
#[cfg(target_arch = "wasm32")]
async fn poll_order_until(
    tok: String,
    order_id: String,
    pay_state: RwSignal<String>,
    navigate: impl Fn(&str),
) {
    use wasm_bindgen_futures::JsFuture;
    let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
    for _ in 0..24 {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            if let Some(w) = web_sys::window() {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 2500);
            }
        });
        let _ = JsFuture::from(promise).await;
        match client.get_order_status(&order_id).await {
            Ok(resp) if resp.status == "paid" => {
                pay_state.set("paid".into());
                navigate(&format!("/upgrade/success?order_id={order_id}"));
                return;
            }
            Ok(resp) if matches!(resp.status.as_str(), "failed" | "cancelled" | "canceled" | "expired") => {
                pay_state.set("failed".into());
                return;
            }
            _ => {}
        }
    }
    pay_state.set("timeout".into());
}

#[cfg(not(target_arch = "wasm32"))]
async fn poll_order_until(
    _tok: String,
    _order_id: String,
    _pay_state: RwSignal<String>,
    _navigate: impl Fn(&str),
) {
}
