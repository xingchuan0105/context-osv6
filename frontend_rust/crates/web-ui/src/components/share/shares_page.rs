use crate::api_base::poc_api_base;
use crate::components::shell::{AppShell, BackToContext};
use crate::components::ui::PageStatus;
use crate::i18n::use_i18n;
use contracts::workspaces::Workspace;
use leptos::prelude::*;
use web_sdk::{read_browser_auth, BrowserRestClient};

/// §3.6 分享总览 /shares：跨项目的已分享一览，B8 再并入分享壳 rail 变体。
/// 不批量拉取分析接口，避免 N 次请求。
#[component]
pub fn SharesPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let shared = RwSignal::new(Vec::<Workspace>::new());
    let quota = RwSignal::new(None::<contracts::share::ShareQuotaSummary>);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);

    // B8：配额与列表独立加载——配额失败不阻断列表。
    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = if token.get().is_empty() {
            read_browser_auth().map(|a| a.token).unwrap_or_default()
        } else {
            token.get()
        };
        if tok.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            if let Ok(q) = client.get_share_quota().await {
                quota.set(Some(q));
            }
        });
    });

    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = if token.get().is_empty() {
            read_browser_auth().map(|a| a.token).unwrap_or_default()
        } else {
            token.get()
        };
        if tok.is_empty() {
            loading.set(false);
            error.set(Some(crate::i18n::t_now("shares.loginRequired")));
            return;
        }
        loading.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.list_workspaces().await {
                Ok(resp) => {
                    shared.set(resp.workspaces.into_iter().filter(|w| w.shared).collect());
                    loading.set(false);
                }
                Err(err) => {
                    error.set(Some(crate::errors::describe_transport(&err)));
                    loading.set(false);
                }
            }
        });
    });

    view! {
        <AppShell
            title=Signal::derive(move || i18n.t("shares.pageTitle"))
            sidebar=Box::new(move || view! { <crate::components::share::ShareRail/> }.into_any()) as leptos::prelude::Children
        >
        <leptos_meta::Title text=move || i18n.t("pageTitle.shares")/>
        <div class="settings-shell usage-page" data-testid="shares-page">
            <header class="settings-header">
                <div class="settings-header-left">
                    <BackToContext/>
                    <h1 class="settings-title">{move || i18n.t("shares.pageTitle")}</h1>
                </div>
            </header>
            <PageStatus
                loading=Signal::derive(move || loading.get())
                error=Signal::derive(move || error.get())
                empty=Signal::derive(move || shared.get().is_empty())
                empty_key="shares.empty"
                on_retry=Callback::new(move |_| refresh.update(|n| *n += 1))
            >
                <main class="settings-content">
                    {move || quota.get().map(|q| {
                        let used = q.used.to_string();
                        let max = q.max.to_string();
                        let plan = q.plan_id.clone();
                        view! {
                            <p class="settings-panel-desc" data-testid="shares-quota">
                                <span class="settings-panel-label">{i18n.t("shareCenter.quotaLabel")}</span>
                                {" "}
                                {i18n.tf("shareCenter.quotaValue", &[("used", used.as_str()), ("max", max.as_str()), ("plan", plan.as_str())])}
                            </p>
                        }.into_any()
                    })}
                    <ul class="shares-list">
                        <For each=move || shared.get() key=|w| w.id.clone() children=move |w| {
                            let name = crate::components::project::project_display_name(&i18n, &w);
                            let href = format!("/dashboard/{}/share", w.id);
                            view! {
                                <li class="shares-item" data-testid="shares-item">
                                    <a class="shares-item-link" href=href>{name}</a>
                                </li>
                            }
                        }/>
                    </ul>
                    <p class="settings-panel-desc">{move || i18n.t("shares.hint")}</p>
                </main>
            </PageStatus>
        </div>
        </AppShell>
    }
}
