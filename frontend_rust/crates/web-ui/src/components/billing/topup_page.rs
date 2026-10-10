use crate::api_base::poc_api_base;
use crate::components::shell::focus_shell::FocusShell;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::{lookup, use_i18n};
use leptos::prelude::*;
use web_sdk::{BrowserRestClient, CheckoutRequest, TopupPack, WalletBalanceResponse};

/// B9 钱包充值：左余额+金额包+币种+合计，右支付区。与订阅结账共用分栏布局，
/// 请求体用 topup_pack_id（kind=wallet_topup），与订阅的 plan_id 区分。
#[component]
pub fn TopupPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let navigate = leptos_router::hooks::use_navigate();
    let loc = move || i18n.locale.get();
    let t = move |key: &'static str| lookup(loc(), key);

    let wallet = RwSignal::new(None::<WalletBalanceResponse>);
    let packs = RwSignal::new(Vec::<TopupPack>::new());
    let selected_pack = RwSignal::new(String::new());
    let currency = RwSignal::new("cny".to_string());
    let loading = RwSignal::new(true);
    let load_error = RwSignal::new(None::<String>);
    let submit_error = RwSignal::new(None::<String>);
    let submitting = RwSignal::new(false);
    let pay_state = RwSignal::new("idle".to_string());
    let pay_url = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    let authed = move || !token.get().is_empty() || web_sdk::read_browser_auth().is_some();
    // 邮箱写在取数 Effect 里：浏览器存储只能在水合后读，SSR/水合期保持空串。
    let email = RwSignal::new(String::new());
    let current_token = move || {
        let t = token.get_untracked();
        if t.is_empty() { web_sdk::read_browser_auth().map(|a| a.token) } else { Some(t) }
    };

    Effect::new(move |_| {
        if !authed() {
            navigate("/login?next=/topup", Default::default());
        }
    });

    Effect::new(move |_| {
        let _ = refresh.get();
        let Some(tok) = current_token() else { return; };
        if let Some(auth) = web_sdk::read_browser_auth() {
            email.set(auth.user.email);
        }
        loading.set(true);
        load_error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.get_wallet_balance().await {
                Ok(w) => wallet.set(Some(w)),
                Err(err) => load_error.set(Some(crate::errors::describe_transport(&err))),
            }
            match client.list_topup_packs().await {
                Ok(list) => {
                    if selected_pack.get_untracked().is_empty() {
                        selected_pack.set(list.first().map(|p| p.pack_id.clone()).unwrap_or_default());
                    }
                    packs.set(list);
                }
                Err(err) => load_error.set(Some(crate::errors::describe_transport(&err))),
            }
            loading.set(false);
        });
    });

    let provider = move || if currency.get() == "usd" { "creem" } else { "alipay" };
    let selected = move || packs.get().into_iter().find(|p| p.pack_id == selected_pack.get());
    let total_label = move || {
        selected().map(|p| {
            if currency.get() == "usd" { format!("${:.2}", p.amount_yuan as f64 / 6.9) } else { format!("¥{}", p.amount_yuan) }
        }).unwrap_or_default()
    };

    let submit = move |_| {
        if submitting.get_untracked() || pay_state.get_untracked() == "waiting" { return; }
        let Some(tok) = current_token() else { return; };
        let pack_id = selected_pack.get_untracked();
        if pack_id.is_empty() { return; }
        submitting.set(true);
        submit_error.set(None);
        let provider = provider();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()));
            let req = CheckoutRequest {
                plan_id: None,
                provider: Some(provider.to_string()),
                kind: Some("wallet_topup".into()),
                topup_pack_id: Some(pack_id),
            };
            match client.create_checkout_session(&req).await {
                Ok(resp) => {
                    pay_url.set(Some(resp.url.clone()));
                    if provider == "creem" {
                        #[cfg(target_arch = "wasm32")]
                        if let Some(w) = web_sys::window() {
                            let _ = w.location().assign(&resp.url);
                        }
                        submitting.set(false);
                        return;
                    }
                    if let Some(oid) = resp.order_id {
                        pay_state.set("waiting".into());
                        poll_topup_until(tok, oid, pay_state, wallet, refresh).await;
                    }
                }
                Err(err) => {
                    submit_error.set(Some(crate::errors::describe_transport(&err)));
                    pay_state.set("failed".into());
                }
            }
            submitting.set(false);
        });
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.topup")/>
        <FocusShell>
        <div class="checkout-shell" data-testid="topup-page">
            <main class="checkout-grid">
                <aside class="checkout-summary">
                    <h1 class="checkout-summary-title">{move || t("topup.title")}</h1>
                    {move || load_error.get().map(|e| view! {
                        <p role="alert" class="chat-error">{e}</p>
                        <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>{move || i18n.t("common.retry")}</CosButton>
                    })}
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || t("topup.balanceLabel")}</span>
                        <span class="settings-usage-value" data-testid="topup-balance">
                            {move || wallet.get().map(|w| format!("¥{:.2}", w.balance_fen as f64 / 100.0)).unwrap_or_else(|| "—".to_string())}
                        </span>
                    </div>
                    <div class="topup-pack-selector" data-testid="topup-packs">
                        <label class="topup-label">{move || t("topup.packsLabel")}</label>
                        <div class="topup-packs-row">
                            {move || packs.get().into_iter().map(|p| {
                                let id = p.pack_id.clone();
                                let id_active = p.pack_id.clone();
                                let id_pressed = p.pack_id.clone();
                                let yuan = p.amount_yuan;
                                let test_id = format!("pack-{yuan}");
                                view! {
                                    <CosButton size=CosButtonSize::Sm test_id=test_id
                                        active=move || selected_pack.get() == id_active
                                        pressed=Signal::derive(move || selected_pack.get() == id_pressed)
                                        on_click=Callback::new(move |_| selected_pack.set(id.clone()))>
                                        {format!("¥{yuan}")}
                                    </CosButton>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                    <div class="checkout-toggle" data-testid="topup-currency-toggle">
                        <CosButton size=CosButtonSize::Sm test_id="currency-cny" active=move || currency.get() == "cny" pressed=Signal::derive(move || currency.get() == "cny") on_click=Callback::new(move |_| currency.set("cny".into()))>"CNY"</CosButton>
                        <CosButton size=CosButtonSize::Sm test_id="currency-usd" active=move || currency.get() == "usd" pressed=Signal::derive(move || currency.get() == "usd") on_click=Callback::new(move |_| currency.set("usd".into()))>"USD"</CosButton>
                    </div>
                    <dl class="checkout-totals">
                        <div class="checkout-total"><dt>{move || t("topup.total")}</dt><dd data-testid="topup-total">{total_label}</dd></div>
                    </dl>
                </aside>
                <section class="checkout-pay">
                    <h2 class="checkout-pay-title">{move || t("topup.payTitle")}</h2>
                    <label class="settings-field-label">{move || t("checkout.emailLabel")}</label>
                    <p class="checkout-email" data-testid="topup-email">{move || email.get()}</p>
                    <label class="settings-field-label">{move || t("checkout.methodLabel")}</label>
                    <div class="checkout-methods" role="radiogroup">
                        <CosButton size=CosButtonSize::Sm test_id="method-alipay" active=move || currency.get() == "cny" pressed=Signal::derive(move || currency.get() == "cny") on_click=Callback::new(move |_| currency.set("cny".into()))>{move || t("pricing.alipayButton")}</CosButton>
                        <CosButton size=CosButtonSize::Sm test_id="method-creem" active=move || currency.get() == "usd" pressed=Signal::derive(move || currency.get() == "usd") on_click=Callback::new(move |_| currency.set("usd".into()))>{move || t("pricing.creemButton")}</CosButton>
                    </div>
                    {move || submit_error.get().map(|e| view! { <p role="alert" class="chat-error" data-testid="topup-error">{e}</p> })}
                    {move || (pay_state.get() == "waiting").then(|| view! {
                        <div class="checkout-qr" data-testid="topup-qr">
                            <p role="status">{move || t("checkout.waitingPayment")}</p>
                            {move || pay_url.get().map(|u| view! { <a href=u class="dashboard-chat-link" data-testid="topup-pay-link">{move || t("checkout.openPayPage")}</a> })}
                        </div>
                    })}
                    {move || (pay_state.get() == "paid").then(|| view! {
                        <p role="status" class="topup-paid" data-testid="topup-paid">{move || t("topup.paid")}</p>
                    })}
                    {move || (pay_state.get() == "failed" && submit_error.get().is_none()).then(|| view! {
                        <p role="alert" class="chat-error" data-testid="topup-failed">{move || t("checkout.paymentFailed")}</p>
                    })}
                    {move || (pay_state.get() == "timeout").then(|| view! {
                        <p role="alert" class="chat-error" data-testid="topup-timeout">{move || t("checkout.timeout")}</p>
                    })}
                    <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg block=true test_id="topup-submit"
                        disabled=move || submitting.get() || selected_pack.get().is_empty() || pay_state.get() == "waiting"
                        loading=move || submitting.get() || pay_state.get() == "waiting"
                        on_click=Callback::new(submit)>
                        {move || t("topup.payAction")}
                    </CosButton>
                </section>
            </main>
            <p role="status" hidden=move || !loading.get()>{move || i18n.t("common.loading")}</p>
        </div>
        </FocusShell>
    }
}

/// 充值成功后刷新余额；付费状态回写 pay_state。
#[cfg(target_arch = "wasm32")]
async fn poll_topup_until(
    tok: String,
    order_id: String,
    pay_state: RwSignal<String>,
    wallet: RwSignal<Option<WalletBalanceResponse>>,
    refresh: RwSignal<u32>,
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
                let _ = wallet;
                refresh.update(|n| *n += 1);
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
async fn poll_topup_until(
    _tok: String,
    _order_id: String,
    _pay_state: RwSignal<String>,
    _wallet: RwSignal<Option<WalletBalanceResponse>>,
    _refresh: RwSignal<u32>,
) {
}
