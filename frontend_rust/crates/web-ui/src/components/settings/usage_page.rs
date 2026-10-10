use crate::api_base::poc_api_base;
use crate::components::shell::AppShell;
use crate::components::ui::{CosButton, CosButtonSize, PageStatus};
use crate::i18n::{tf_now, t_now, use_i18n};
use leptos::prelude::*;
use web_sdk::{
    BrowserRestClient, DailyUsage, UsageForecastResponse, UsageWindowResponse,
};

fn current_token() -> String {
    let token = expect_context::<RwSignal<String>>();
    let ctx = token.get_untracked();
    if ctx.is_empty() {
        web_sdk::read_browser_auth().map(|a| a.token).unwrap_or_default()
    } else {
        ctx
    }
}

fn fmt_yuan(fen: i64) -> String {
    format!("¥{:.2}", fen as f64 / 100.0)
}

#[component]
pub fn UsagePage() -> impl IntoView {
    let i18n = use_i18n();

    view! {
        <AppShell title=Signal::derive(move || i18n.t("settings.usageLink"))>
        <leptos_meta::Title text=move || i18n.t("pageTitle.usage")/>
        <div class="settings-shell usage-page" data-testid="usage-page">
            <header class="settings-header">
                <div class="settings-header-left">
                    <crate::components::shell::BackToContext/>
                    <h1 class="settings-title">{move || i18n.t("usage.overviewTitle")}</h1>
                </div>
            </header>
            <main class="settings-content">
                <SubscriptionCard/>
                <WalletCard/>
                <UsageSection/>
            </main>
        </div>
        </AppShell>
    }
}

/// §3.5 订阅卡：套餐名、计费周期、可分享项目名额、升级入口。
/// 独立加载/重试——失败不影响钱包卡与用量区。
#[component]
fn SubscriptionCard() -> impl IntoView {
    let i18n = use_i18n();
    let plan_name = RwSignal::new(String::new());
    let plan_interval = RwSignal::new(String::new());
    let quota = RwSignal::new(None::<contracts::share::ShareQuotaSummary>);
    let quota_failed = RwSignal::new(false);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = current_token();
        if tok.is_empty() {
            loading.set(false);
            error.set(Some(t_now("usage.loginRequired")));
            return;
        }
        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()));
            match client.get_billing_plans().await {
                Ok(resp) => {
                    let current = resp
                        .plans
                        .iter()
                        .find(|p| p.plan_id == resp.current_plan_id || p.current);
                    plan_name.set(current.map(|p| p.name.clone()).unwrap_or_else(|| resp.current_plan_id.clone()));
                    plan_interval.set(current.map(|p| p.interval.clone()).unwrap_or_default());
                    loading.set(false);
                }
                Err(err) => {
                    error.set(Some(tf_now("usage.loadFailed", &[("error", &crate::errors::describe_transport(&err))])));
                    loading.set(false);
                }
            }
            match client.get_share_quota().await {
                Ok(q) => {
                    quota.set(Some(q));
                    quota_failed.set(false);
                }
                Err(_) => {
                    quota.set(None);
                    quota_failed.set(true);
                }
            }
        });
    });

    view! {
        <section class="settings-panel" data-testid="usage-subscription-card">
            <h2>{move || i18n.t("usage.subscriptionTitle")}</h2>
            <Show when=move || loading.get()>
                <p role="status">{move || i18n.t("common.loading")}</p>
            </Show>
            {move || error.get().map(|err| view! {
                <p role="alert" class="chat-error">{err}</p>
                <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>
                    {move || i18n.t("common.retry")}
                </CosButton>
            })}
            <Show when=move || !loading.get() && error.get().is_none()>
                <p class="settings-panel-desc" data-testid="usage-plan">
                    {move || {
                        let interval = plan_interval.get();
                        let period = if interval == "year" {
                            i18n.t("usage.intervalYearly")
                        } else {
                            i18n.t("usage.intervalMonthly")
                        };
                        i18n.tf("usage.planLine", &[("plan", plan_name.get().as_str())]) + " · " + &period
                    }}
                </p>
                <div class="settings-usage-cards">
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.shareableProjects")}</span>
                        <span class="settings-usage-value" data-testid="usage-share-quota">
                            {move || match quota.get() {
                                Some(q) => i18n.tf("usage.shareQuotaValue", &[("used", q.used.to_string().as_str()), ("max", q.max.to_string().as_str())]),
                                None if quota_failed.get() => i18n.t("shareCenter.metricUnavailable"),
                                None => "—".to_string(),
                            }}
                        </span>
                    </div>
                </div>
                <CosButton size=CosButtonSize::Sm href=crate::routes::dest::PRICING test_id="usage-upgrade">
                    {move || i18n.t("usage.upgradeAction")}
                </CosButton>
            </Show>
        </section>
    }
}

/// §3.5 钱包卡：余额 + 充值入口，独立加载/重试。
#[component]
fn WalletCard() -> impl IntoView {
    let i18n = use_i18n();
    let balance = RwSignal::new(None::<i64>);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = current_token();
        if tok.is_empty() {
            loading.set(false);
            error.set(Some(t_now("usage.loginRequired")));
            return;
        }
        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.get_wallet_balance().await {
                Ok(resp) => {
                    balance.set(Some(resp.balance_fen));
                    loading.set(false);
                }
                Err(err) => {
                    error.set(Some(tf_now("usage.loadFailed", &[("error", &crate::errors::describe_transport(&err))])));
                    loading.set(false);
                }
            }
        });
    });

    view! {
        <section class="settings-panel" data-testid="usage-wallet-card">
            <h2>{move || i18n.t("usage.walletTitle")}</h2>
            <Show when=move || loading.get()>
                <p role="status">{move || i18n.t("common.loading")}</p>
            </Show>
            {move || error.get().map(|err| view! {
                <p role="alert" class="chat-error">{err}</p>
                <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>
                    {move || i18n.t("common.retry")}
                </CosButton>
            })}
            <Show when=move || !loading.get() && error.get().is_none()>
                <div class="settings-usage-cards">
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.walletBalance")}</span>
                        <span class="settings-usage-value" data-testid="usage-wallet-balance">
                            {move || balance.get().map(fmt_yuan).unwrap_or_else(|| "—".to_string())}
                        </span>
                    </div>
                </div>
            </Show>
            // 充值入口是导航件：余额读取失败也不能让它消失。
            <CosButton size=CosButtonSize::Sm href=crate::routes::dest::TOPUP test_id="usage-topup">
                {move || i18n.t("usage.topupAction")}
            </CosButton>
        </section>
    }
}

/// §3.5 用量窗口 + 趋势图：5h/7d 窗口与近 7 日用量折线。
#[component]
fn UsageSection() -> impl IntoView {
    let i18n = use_i18n();
    let window = RwSignal::new(None::<UsageWindowResponse>);
    let history = RwSignal::new(Vec::<DailyUsage>::new());
    let forecast = RwSignal::new(None::<UsageForecastResponse>);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = current_token();
        if tok.is_empty() {
            loading.set(false);
            error.set(Some(t_now("usage.loginRequired")));
            return;
        }
        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let window_res = client.get_usage_window().await;
            let history_res = client.get_usage_history(7).await;
            let forecast_res = client.get_usage_forecast().await;
            match (window_res, history_res, forecast_res) {
                (Ok(w), Ok(h), Ok(f)) => {
                    window.set(Some(w));
                    history.set(h.daily);
                    forecast.set(Some(f));
                    loading.set(false);
                }
                (Err(err), _, _) | (_, Err(err), _) | (_, _, Err(err)) => {
                    error.set(Some(tf_now("usage.loadFailed", &[("error", &crate::errors::describe_transport(&err))])));
                    loading.set(false);
                }
            }
        });
    });

    view! {
        <PageStatus
            loading=Signal::derive(move || loading.get())
            error=Signal::derive(move || error.get())
            empty=Signal::derive(move || window.get().is_none() && !loading.get())
            empty_key="usage.empty"
            on_retry=Callback::new(move |_| refresh.update(|n| *n += 1))
        >
            <section class="settings-panel" data-testid="usage-window-card">
                <h2>{move || i18n.t("usage.windowTitle")}</h2>
                <p class="settings-panel-desc" data-testid="usage-plan-suggestion">
                    {move || {
                        forecast
                            .get()
                            .map(|f| {
                                let suggestion = if matches!(i18n.locale.get(), crate::i18n::UiLocale::En) {
                                    f.suggestion_en
                                } else {
                                    f.suggestion_zh
                                };
                                if suggestion.is_empty() {
                                    i18n.t("usage.forecastEmpty")
                                } else {
                                    suggestion
                                }
                            })
                            .unwrap_or_default()
                    }}
                </p>
                <div class="settings-usage-cards">
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.tokens5h")}</span>
                        <span class="settings-usage-value" data-testid="usage-5h">
                            {move || {
                                window
                                    .get()
                                    .map(|w| {
                                        let b = &w.rolling_5h;
                                        format!(
                                            "{:.0} / {:.0}",
                                            b.used_tokens_approx.unwrap_or(b.used),
                                            b.limit_tokens_approx.unwrap_or(b.limit)
                                        )
                                    })
                                    .unwrap_or_else(|| "—".to_string())
                            }}
                        </span>
                    </div>
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.tokens7d")}</span>
                        <span class="settings-usage-value" data-testid="usage-7d">
                            {move || {
                                window
                                    .get()
                                    .map(|w| {
                                        let b = &w.rolling_7d;
                                        format!(
                                            "{:.0} / {:.0}",
                                            b.used_tokens_approx.unwrap_or(b.used),
                                            b.limit_tokens_approx.unwrap_or(b.limit)
                                        )
                                    })
                                    .unwrap_or_else(|| "—".to_string())
                            }}
                        </span>
                    </div>
                </div>
            </section>
            <section class="settings-panel">
                <h2>{move || i18n.t("usageTrendTitle")}</h2>
                {move || view! { <UsageTrendChart daily=history.get()/> }}
            </section>
        </PageStatus>
    }
}

#[component]
fn UsageTrendChart(daily: Vec<DailyUsage>) -> impl IntoView {
    if daily.is_empty() {
        return view! {
            <p class="page-status-empty" data-testid="usage-trend-chart">{use_i18n().t("usage.trendEmpty")}</p>
        }
        .into_any();
    }
    let max = daily.iter().map(|d| d.tokens).max().unwrap_or(1).max(1) as f64;
    let width = 600.0;
    let height = 180.0;
    let pad = (36.0, 16.0, 28.0, 16.0);
    let inner_w = width - pad.0 - pad.3;
    let inner_h = height - pad.1 - pad.2;
    let n = daily.len();
    let points: String = daily
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let x = pad.0
                + if n > 1 {
                    i as f64 * inner_w / (n - 1) as f64
                } else {
                    inner_w / 2.0
                };
            let y = pad.1 + inner_h - (d.tokens as f64 / max) * inner_h;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    // 坐标轴：y 轴顶/底刻度线 + x 轴日期标签，柱子悬停显示当日 token 数。
    let x_labels: Vec<(f64, String)> = daily
        .iter()
        .enumerate()
        .filter(|(i, _)| n <= 8 || *i == 0 || *i == n - 1 || i % 2 == 0)
        .map(|(i, d)| {
            let x = pad.0
                + if n > 1 {
                    i as f64 * inner_w / (n - 1) as f64
                } else {
                    inner_w / 2.0
                };
            (x, d.date.get(5..).unwrap_or(&d.date).to_string())
        })
        .collect();
    view! {
        <svg
            class="usage-trend-chart"
            viewBox="0 0 600 180"
            role="img"
            aria-label=move || use_i18n().t("usage.trendAria")
            data-testid="usage-trend-chart"
        >
            <line class="usage-trend-axis" x1=pad.0 y1=pad.1 x2=pad.0 y2=format!("{:.1}", pad.1 + inner_h)/>
            <line class="usage-trend-axis" x1=pad.0 y1=format!("{:.1}", pad.1 + inner_h) x2=format!("{:.1}", pad.0 + inner_w) y2=format!("{:.1}", pad.1 + inner_h)/>
            <text class="usage-trend-tick" x=format!("{:.1}", pad.0 - 6.0) y=format!("{:.1}", pad.1 + 4.0) text-anchor="end">{format!("{max:.0}")}</text>
            <text class="usage-trend-tick" x=format!("{:.1}", pad.0 - 6.0) y=format!("{:.1}", pad.1 + inner_h) text-anchor="end">"0"</text>
            <polyline points=points class="usage-trend-line" fill="none"/>
            {daily.iter().enumerate().map(|(i, d)| {
                let x = pad.0
                    + if n > 1 {
                        i as f64 * inner_w / (n - 1) as f64
                    } else {
                        inner_w / 2.0
                    };
                let y = pad.1 + inner_h - (d.tokens as f64 / max) * inner_h;
                view! {
                    <circle class="usage-trend-dot" cx=format!("{x:.1}") cy=format!("{y:.1}") r="3">
                        <title>{format!("{}: {}", d.date, d.tokens)}</title>
                    </circle>
                }
            }).collect::<Vec<_>>()}
            {x_labels.into_iter().map(|(x, label)| view! {
                <text class="usage-trend-tick" x=format!("{x:.1}") y=format!("{:.1}", pad.1 + inner_h + 16.0) text-anchor="middle">{label}</text>
            }).collect::<Vec<_>>()}
        </svg>
    }
    .into_any()
}
