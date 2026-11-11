use crate::api_base::poc_api_base;
use crate::components::shell::AppShell;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize, PageStatus};
use crate::i18n::{tf_now, t_now, use_i18n};
use leptos::prelude::*;
use web_sdk::{BrowserRestClient, DailyModelUsage, UsageSummaryResponse};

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

fn fmt_tokens(n: i64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1e6)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1e3)
    } else {
        n.to_string()
    }
}

/// 时段预设：今天 / 近 7 天 / 近 30 天。
const PERIODS: &[(u32, &str)] = &[
    (1, "usage.period.today"),
    (7, "usage.period.7d"),
    (30, "usage.period.30d"),
];

/// 堆叠图配色（CSS 变量，主题感知）；模型超过调色板时循环取色。
/// 图表分类序列：颜色由 settings.css 的 .usage-series-* 提供，组件不写内联样式。
const MODEL_SERIES: &[&str] = &["usage-series-1", "usage-series-2", "usage-series-3", "usage-series-4"];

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
            </Show>
            // 升级入口是导航件：套餐读取中/失败也不能让它消失（与充值入口同规）。
            <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg href=crate::routes::dest::PRICING test_id="usage-upgrade">
                {move || i18n.t("usage.upgradeAction")}
            </CosButton>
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
            <CosButton size=CosButtonSize::Lg href=crate::routes::dest::TOPUP test_id="usage-topup">
                {move || i18n.t("usage.topupAction")}
            </CosButton>
        </section>
    }
}

/// 用量面板：时段 chips 联动（合计条 → 按模型表 → 按日堆叠图）。
/// PAYG 视角——花费来自钱包扣费流水，token/请求来自计量事件。
#[component]
fn UsageSection() -> impl IntoView {
    let i18n = use_i18n();
    let days = RwSignal::new(30u32);
    let summary = RwSignal::new(None::<UsageSummaryResponse>);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    Effect::new(move |_| {
        let _ = refresh.get();
        let period_days = days.get();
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
            match client.get_usage_summary(period_days).await {
                Ok(resp) => {
                    summary.set(Some(resp));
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
        <section class="settings-panel" data-testid="usage-summary-card">
            <div class="usage-panel-head">
                <h2>{move || i18n.t("usage.summaryTitle")}</h2>
                <div class="chat-scope-chips" role="group" aria-label=move || i18n.t("usage.periodLabel")>
                    {PERIODS
                        .iter()
                        .map(|(d, key)| {
                            let d = *d;
                            let key = *key;
                            view! {
                                <button
                                    type="button"
                                    class="chat-scope-chip"
                                    class:is-pressed=move || days.get() == d
                                    data-testid=move || format!("usage-period-{d}")
                                    on:click=move |_| {
                                        if days.get_untracked() != d {
                                            summary.set(None);
                                            loading.set(true);
                                            days.set(d);
                                        }
                                    }
                                >
                                    {move || use_i18n().t(key)}
                                </button>
                            }
                        })
                        .collect::<Vec<_>>()}
                </div>
            </div>
            <PageStatus
                loading=Signal::derive(move || loading.get())
                error=Signal::derive(move || error.get())
                empty=Signal::derive(move || {
                    !loading.get()
                        && summary
                            .get()
                            .map(|s| s.by_model.is_empty() && s.daily.is_empty())
                            .unwrap_or(true)
                })
                empty_key="usage.empty"
                on_retry=Callback::new(move |_| refresh.update(|n| *n += 1))
            >
                <div class="settings-usage-cards">
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.periodCost")}</span>
                        <span class="settings-usage-value" data-testid="usage-period-cost">
                            {move || summary.get().map(|s| fmt_yuan(s.total_cost_fen)).unwrap_or_else(|| "—".to_string())}
                        </span>
                    </div>
                    <div class="settings-usage-card">
                        <span class="settings-usage-label">{move || i18n.t("usage.periodTokens")}</span>
                        <span class="settings-usage-value" data-testid="usage-period-tokens">
                            {move || summary.get().map(|s| fmt_tokens(s.total_tokens)).unwrap_or_else(|| "—".to_string())}
                        </span>
                    </div>
                </div>
                <ModelUsageTable summary=summary.read_only()/>
                <DailyUsageChart summary=summary.read_only()/>
            </PageStatus>
        </section>
    }
}

/// 按模型表：请求数 / 输入 / 输出 / 花费。
#[component]
fn ModelUsageTable(summary: ReadSignal<Option<UsageSummaryResponse>>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="admin-table-wrap usage-model-table">
            <table class="admin-table" data-testid="usage-model-table">
                <thead>
                    <tr>
                        <th>{move || i18n.t("usage.col.model")}</th>
                        <th class="usage-col-num">{move || i18n.t("usage.col.requests")}</th>
                        <th class="usage-col-num">{move || i18n.t("usage.col.input")}</th>
                        <th class="usage-col-num">{move || i18n.t("usage.col.output")}</th>
                        <th class="usage-col-num">{move || i18n.t("usage.col.cost")}</th>
                    </tr>
                </thead>
                <tbody>
                    {move || {
                        summary
                            .get()
                            .map(|s| {
                                s.by_model
                                    .iter()
                                    .enumerate()
                                    .map(|(i, row)| {
                                        let series = MODEL_SERIES[i % MODEL_SERIES.len()];
                                        view! {
                                            <tr>
                                                <td>
                                                    <span class=format!("usage-model-swatch {series}")></span>
                                                    <span class="admin-table-mono">{row.model.clone()}</span>
                                                </td>
                                                <td class="usage-col-num">{row.requests}</td>
                                                <td class="usage-col-num">{fmt_tokens(row.prompt_tokens)}</td>
                                                <td class="usage-col-num">{fmt_tokens(row.completion_tokens)}</td>
                                                <td class="usage-col-num">{fmt_yuan(row.cost_fen)}</td>
                                            </tr>
                                        }
                                    })
                                    .collect::<Vec<_>>()
                            })
                            .unwrap_or_default()
                    }}
                </tbody>
            </table>
        </div>
    }
}

/// 按日堆叠柱：x=日、堆叠=模型（与表格行同色系），值=当天 tokens。
/// 只画有数据的日期——用量天然稀疏，与旧折线一致。
#[component]
fn DailyUsageChart(summary: ReadSignal<Option<UsageSummaryResponse>>) -> impl IntoView {
    let i18n = use_i18n();
    move || {
        let Some(s) = summary.get() else {
            return ().into_any();
        };
        if s.daily.is_empty() {
            return view! { <p class="page-status-empty" data-testid="usage-trend-chart">{i18n.t("usage.trendEmpty")}</p> }
                .into_any();
        }
        let models = s.by_model.iter().map(|m| m.model.clone()).collect::<Vec<_>>();
        let daily = s.daily.clone();
        view! { <DailyStackedChart daily=daily models=models/> }.into_any()
    }
}

#[component]
fn DailyStackedChart(daily: Vec<DailyModelUsage>, models: Vec<String>) -> impl IntoView {
    use std::collections::BTreeMap;

    // 日期升序去重
    let mut days: Vec<String> = daily.iter().map(|d| d.date.clone()).collect();
    days.sort();
    days.dedup();

    // (day, model) → tokens
    let mut cells: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    let model_index: std::collections::HashMap<&str, usize> = models
        .iter()
        .enumerate()
        .map(|(i, m)| (m.as_str(), i))
        .collect();
    for d in &daily {
        let Some(di) = days.iter().position(|x| x == &d.date) else {
            continue;
        };
        let mi = model_index.get(d.model.as_str()).copied().unwrap_or(models.len());
        *cells.entry((di, mi)).or_default() += d.tokens;
    }
    // 日合计（堆高基准）
    let day_totals: Vec<i64> = (0..days.len())
        .map(|di| {
            cells
                .iter()
                .filter(|((d, _), _)| *d == di)
                .map(|(_, v)| *v)
                .sum()
        })
        .collect();
    let max_total = day_totals.iter().copied().max().unwrap_or(1).max(1) as f64;

    let width = 600.0f64;
    let height = 180.0f64;
    let pad = (40.0, 16.0, 26.0, 16.0); // left, top, bottom, right
    let inner_w = width - pad.0 - pad.3;
    let inner_h = height - pad.1 - pad.2;
    let n = days.len();
    let slot = inner_w / n.max(1) as f64;
    let bar_w = (slot * 0.62).min(28.0);

    let label_step = if n <= 7 { 1 } else if n <= 14 { 2 } else { 5 };

    view! {
        <div class="usage-trend-wrap">
            <svg
                class="usage-trend-chart"
                viewBox=format!("0 0 {width} {height}")
                role="img"
                aria-label=move || use_i18n().t("usage.trendAria")
                data-testid="usage-trend-chart"
            >
                <line class="usage-trend-axis" x1=pad.0 y1=pad.1 x2=pad.0 y2=format!("{:.1}", pad.1 + inner_h)/>
                <line class="usage-trend-axis" x1=pad.0 y1=format!("{:.1}", pad.1 + inner_h) x2=format!("{:.1}", pad.0 + inner_w) y2=format!("{:.1}", pad.1 + inner_h)/>
                <text class="usage-trend-tick" x=format!("{:.1}", pad.0 - 6.0) y=format!("{:.1}", pad.1 + 4.0) text-anchor="end">{fmt_tokens(max_total as i64)}</text>
                <text class="usage-trend-tick" x=format!("{:.1}", pad.0 - 6.0) y=format!("{:.1}", pad.1 + inner_h) text-anchor="end">"0"</text>
                {days
                    .iter()
                    .enumerate()
                    .map(|(di, day)| {
                        let x_center = pad.0 + slot * di as f64 + slot / 2.0;
                        let x = x_center - bar_w / 2.0;
                        let mut y_cursor = pad.1 + inner_h;
                        let label = (di % label_step == 0 || di + 1 == n).then(|| {
                            view! {
                                <text class="usage-trend-tick" x=format!("{x_center:.1}") y=format!("{:.1}", pad.1 + inner_h + 15.0) text-anchor="middle">
                                    {day.get(5..).unwrap_or(day).to_string()}
                                </text>
                            }
                        });
                        let bars = (0..models.len())
                            .map(|mi| {
                                let v = cells.get(&(di, mi)).copied().unwrap_or(0);
                                if v <= 0 {
                                    return ().into_any();
                                }
                                let h = (v as f64 / max_total) * inner_h;
                                y_cursor -= h;
                                let series = MODEL_SERIES[mi % MODEL_SERIES.len()];
                                let title = format!("{} · {}: {}", day, models[mi], fmt_tokens(v));
                                view! {
                                    <rect
                                        x=format!("{x:.1}")
                                        y=format!("{:.1}", y_cursor)
                                        width=format!("{bar_w:.1}")
                                        height=format!("{h:.1}")
                                        class=format!("usage-bar {series}")
                                        data-model=models[mi].clone()
                                    >
                                        <title>{title}</title>
                                    </rect>
                                }
                                .into_any()
                            })
                            .collect::<Vec<_>>();
                        view! {
                            <>
                                {bars}
                                {label}
                            </>
                        }
                    })
                    .collect::<Vec<_>>()}
            </svg>
        </div>
    }
}
