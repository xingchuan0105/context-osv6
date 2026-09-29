use crate::i18n::use_i18n;
use super::admin_shell::{admin_client, resolve_admin_token, AdminPageState, AdminShell};
use leptos::prelude::*;
use web_sdk::{AdminDegradationStatus, AdminHealthStatus, AdminRagHealthStatus, AdminWorkerStatus};

/// 只读状态行的统一渲染：`(标签, 值)` 列表。
#[component]
pub fn AdminStatList(
    rows: Signal<Vec<(String, String)>>,
    list_test_id: &'static str,
    empty_test_id: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <Show when=move || rows.get().is_empty()>
            <p class="admin-empty" data-testid=empty_test_id>{move || i18n.t("admin.noData")}</p>
        </Show>
        <div class="admin-stat-list" data-testid=list_test_id>
            <For
                each=move || rows.get()
                key=|row| row.0.clone()
                children=move |row| {
                    view! {
                        <div class="admin-stat-row" data-testid="admin-stat-row">
                            <span class="admin-stat-label">{row.0}</span>
                            <span class="admin-stat-value">{row.1}</span>
                        </div>
                    }
                }
            />
        </div>
    }
}

#[component]
pub fn AdminHealthPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let health = RwSignal::new(None::<AdminHealthStatus>);

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_health().await {
                Ok(value) => {
                    health.set(Some(value));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    let rows = Signal::derive(move || {
        health.get()
            .map(|h| {
                vec![
                    (i18n.t("admin.health.statStatus"), h.status),
                    (i18n.t("admin.health.statVersion"), h.version),
                    (i18n.t("admin.health.statUptime"), h.uptime_secs.to_string()),
                ]
            })
            .unwrap_or_default()
    });

    view! {
        <AdminShell title="admin.title.health" test_id="admin-health-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.health.panelTitle")}</h2>
                </header>
                <AdminStatList rows=rows list_test_id="admin-health-stats" empty_test_id="admin-health-empty"/>
            </section>
        </AdminShell>
    }
}

#[component]
pub fn AdminRagHealthPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let rag = RwSignal::new(None::<AdminRagHealthStatus>);

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_rag_health().await {
                Ok(value) => {
                    rag.set(Some(value));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    let rows = Signal::derive(move || {
        rag.get()
            .map(|r| {
                vec![
                    (i18n.t("admin.stats.failedDocuments"), r.failed_documents.to_string()),
                    (i18n.t("admin.stats.queuedTasks"), r.queued_tasks.to_string()),
                    (i18n.t("admin.stats.processingTasks"), r.processing_tasks.to_string()),
                    (i18n.t("admin.stats.deadLetterTasks"), r.dead_letter_tasks.to_string()),
                    (i18n.t("admin.stats.recentGuardEvents"), r.recent_guard_events.to_string()),
                ]
            })
            .unwrap_or_default()
    });

    view! {
        <AdminShell title="admin.title.ragHealth" test_id="admin-rag-health-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.ragHealth.panelTitle")}</h2>
                </header>
                <AdminStatList rows=rows list_test_id="admin-rag-health-stats" empty_test_id="admin-rag-health-empty"/>
            </section>
        </AdminShell>
    }
}

#[component]
pub fn AdminWorkersPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let workers = RwSignal::new(None::<AdminWorkerStatus>);

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_worker_status().await {
                Ok(value) => {
                    workers.set(Some(value));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    let rows = Signal::derive(move || {
        workers.get()
            .map(|w| {
                vec![
                    (i18n.t("admin.stats.runtimeMode"), w.runtime_mode),
                    (i18n.t("admin.stats.queuedTasks"), w.queued_tasks.to_string()),
                    (i18n.t("admin.stats.processingTasks"), w.processing_tasks.to_string()),
                    (i18n.t("admin.stats.deadLetterTasks"), w.dead_letter_tasks.to_string()),
                    (i18n.t("admin.stats.failedDocuments"), w.failed_documents.to_string()),
                ]
            })
            .unwrap_or_default()
    });

    view! {
        <AdminShell title="admin.title.workers" test_id="admin-workers-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.workers.panelTitle")}</h2>
                </header>
                <AdminStatList rows=rows list_test_id="admin-workers-stats" empty_test_id="admin-workers-empty"/>
            </section>
        </AdminShell>
    }
}

#[component]
pub fn AdminDegradationPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let degradation = RwSignal::new(None::<AdminDegradationStatus>);

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_degradation_status().await {
                Ok(value) => {
                    degradation.set(Some(value));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    let rows = Signal::derive(move || {
        degradation.get()
            .map(|d| {
                vec![
                    (i18n.t("admin.stats.failedDocuments"), d.failed_documents.to_string()),
                    (i18n.t("admin.stats.recentGuardEvents"), d.recent_guard_events.to_string()),
                    (i18n.t("admin.stats.shareAccessEvents"), d.share_access_events.to_string()),
                ]
            })
            .unwrap_or_default()
    });

    view! {
        <AdminShell title="admin.title.degradation" test_id="admin-degradation-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.degradation.panelTitle")}</h2>
                </header>
                <AdminStatList rows=rows list_test_id="admin-degradation-stats" empty_test_id="admin-degradation-empty"/>
            </section>
        </AdminShell>
    }
}
