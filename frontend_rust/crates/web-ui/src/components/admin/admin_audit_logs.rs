use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonSize};
use super::admin_shell::{
    admin_client, resolve_admin_token, AdminGateState, AdminPageState, AdminShell,
};
use leptos::prelude::*;
use web_sdk::{AdminAuditLogEntry, AdminAuditLogPage, AdminAuditLogQuery};

const AUDIT_PAGE_SIZE: usize = 20;

fn window_options() -> &'static [(&'static str, &'static str)] {
    &[("24h", "admin.period.24h"), ("7d", "admin.period.7d"), ("30d", "admin.period.30d"), ("90d", "admin.period.90d")]
}

#[cfg(target_arch = "wasm32")]
fn trigger_csv_download(bytes: &[u8], filename: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let anchor = match document.create_element("a") {
        Ok(element) => match element.dyn_into::<web_sys::HtmlElement>() {
            Ok(anchor) => anchor,
            Err(_) => {
                let _ = web_sys::Url::revoke_object_url(&url);
                return;
            }
        },
        Err(_) => {
            let _ = web_sys::Url::revoke_object_url(&url);
            return;
        }
    };
    let _ = anchor.set_attribute("href", &url);
    let _ = anchor.set_attribute("download", filename);
    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

#[cfg(not(target_arch = "wasm32"))]
fn trigger_csv_download(_bytes: &[u8], _filename: &str) {}

#[component]
pub fn AdminAuditLogsPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);

    let filter_query = RwSignal::new(String::new());
    let filter_action = RwSignal::new(String::new());
    let filter_resource = RwSignal::new(String::new());
    let filter_actor = RwSignal::new(String::new());
    let filter_window = RwSignal::new(String::new());
    let applied = RwSignal::new(AdminAuditLogQuery {
        page: Some(1),
        per_page: Some(AUDIT_PAGE_SIZE),
        ..AdminAuditLogQuery::default()
    });
    let logs = RwSignal::new(AdminAuditLogPage {
        items: Vec::new(),
        total: 0,
        page: 1,
        per_page: AUDIT_PAGE_SIZE,
    });

    let fetch_logs = move |query: AdminAuditLogQuery| {
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).list_admin_audit_logs(&query).await {
                Ok(page) => {
                    logs.set(page);
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    };

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let query = applied.get();
        fetch_logs(query);
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let opt = |sig: RwSignal<String>| {
            let value = sig.get_untracked().trim().to_string();
            if value.is_empty() { None } else { Some(value) }
        };
        applied.set(AdminAuditLogQuery {
            query: opt(filter_query),
            action: opt(filter_action),
            resource_type: opt(filter_resource),
            actor: opt(filter_actor),
            window: opt(filter_window),
            page: Some(1),
            per_page: Some(AUDIT_PAGE_SIZE),
        });
    };

    let on_prev = move |_| {
        applied.update(|q| q.page = Some(q.page.unwrap_or(1).saturating_sub(1).max(1)));
    };
    let prev_disabled = Signal::derive(move || applied.get().page.unwrap_or(1) <= 1);
    let next_disabled = Signal::derive(move || {
        let q = applied.get();
        let total = logs.get().total;
        let max_page = total.div_ceil(q.per_page.unwrap_or(AUDIT_PAGE_SIZE).max(1)).max(1);
        q.page.unwrap_or(1) >= max_page
    });
    let on_next = move |_| {
        applied.update(|q| {
            let total = logs.get_untracked().total;
            let max_page = total.div_ceil(q.per_page.unwrap_or(AUDIT_PAGE_SIZE).max(1)).max(1);
            let current = q.page.unwrap_or(1);
            if current < max_page {
                q.page = Some(current + 1);
            }
        });
    };

    let on_export = move |_| {
        let query = applied.get_untracked();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_audit_logs_csv(&query).await {
                Ok(bytes) => trigger_csv_download(&bytes, "audit-logs.csv"),
                Err(err) => state.set_error(i18n.tf("admin.auditLogs.exportFailed", &[("error", &crate::errors::describe_transport(&err))])),
            }
        });
    };

    view! {
        <AdminShell title="admin.title.auditLogs" test_id="admin-audit-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.auditLogs.panelTitle")}</h2>
                    <span class="admin-panel-meta" data-testid="admin-audit-total">
                        {move || {
                            let q = applied.get();
                            let total = logs.get().total;
                            let max_page = total.div_ceil(q.per_page.unwrap_or(AUDIT_PAGE_SIZE).max(1)).max(1);
                            i18n.tf("admin.auditLogs.meta", &[
                                ("total", &total.to_string()),
                                ("page", &q.page.unwrap_or(1).to_string()),
                                ("pages", &max_page.to_string()),
                            ])
                        }}
                    </span>
                </header>
                <form class="admin-filter-form" on:submit=on_submit>
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-audit-filter-query"
                        placeholder=move || i18n.t("admin.auditLogs.phQuery")
                        prop:value=move || filter_query.get()
                        on:input=move |ev| filter_query.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-audit-filter-action"
                        placeholder=move || i18n.t("admin.auditLogs.phAction")
                        prop:value=move || filter_action.get()
                        on:input=move |ev| filter_action.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-audit-filter-resource"
                        placeholder=move || i18n.t("admin.auditLogs.phResource")
                        prop:value=move || filter_resource.get()
                        on:input=move |ev| filter_resource.set(event_target_value(&ev))
                    />
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-audit-filter-actor"
                        placeholder=move || i18n.t("admin.auditLogs.phActor")
                        prop:value=move || filter_actor.get()
                        on:input=move |ev| filter_actor.set(event_target_value(&ev))
                    />
                    <select
                        class="admin-filter-input"
                        data-testid="admin-audit-filter-window"
                        prop:value=move || filter_window.get()
                        on:change=move |ev| filter_window.set(event_target_value(&ev))
                    >
                        <option value="">{move || i18n.t("admin.auditLogs.allTime")}</option>
                        {window_options()
                            .iter()
                            .map(|(value, label)| {
                                view! { <option value=*value>{move || i18n.t(*label)}</option> }
                            })
                            .collect_view()}
                    </select>
                    <CosButton size=CosButtonSize::Sm button_type="submit" test_id="admin-audit-submit">
                        {move || i18n.t("admin.action.query")}
                    </CosButton>
                    <CosButton size=CosButtonSize::Sm test_id="admin-audit-csv" on_click=Callback::new(on_export)>
                        {move || i18n.t("admin.auditLogs.exportCsv")}
                    </CosButton>
                </form>
                <Show
                    when=move || {
                        state.gate.get() == AdminGateState::Ready && logs.get().items.is_empty()
                    }
                >
                    <p class="admin-empty" data-testid="admin-audit-empty">
                        {move || i18n.t("admin.auditLogs.empty")}
                    </p>
                </Show>
                <div class="admin-table-wrap" data-testid="admin-audit-table">
                    <table class="admin-table">
                        <thead>
                            <tr>
                                <th>"ID"</th>
                                <th>{move || i18n.t("admin.action.operations")}</th>
                                <th>{move || i18n.t("admin.auditLogs.colResource")}</th>
                                <th>{move || i18n.t("admin.auditLogs.colResourceId")}</th>
                                <th>{move || i18n.t("admin.auditLogs.colActor")}</th>
                                <th>{move || i18n.t("admin.auditLogs.colOwner")}</th>
                                <th>{move || i18n.t("admin.auditLogs.colTime")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || logs.get().items
                                key=|entry: &AdminAuditLogEntry| entry.id
                                children=move |entry| {
                                    view! {
                                        <tr class="admin-table-row" data-testid="admin-audit-row">
                                            <td>{entry.id}</td>
                                            <td>{entry.action}</td>
                                            <td>{entry.resource_type}</td>
                                            <td class="admin-table-mono">{entry.resource_id}</td>
                                            <td class="admin-table-mono">
                                                {entry.actor_id.unwrap_or_else(|| "-".to_string())}
                                            </td>
                                            <td class="admin-table-mono">
                                                {entry.owner_user_id.unwrap_or_else(|| "-".to_string())}
                                            </td>
                                            <td>{entry.created_at}</td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
                <div class="admin-pager" data-testid="admin-audit-pager">
                    <CosButton size=CosButtonSize::Sm test_id="admin-audit-prev" disabled=move || prev_disabled.get() on_click=Callback::new(on_prev)>
                        {move || i18n.t("admin.pager.prev")}
                    </CosButton>
                    <span class="admin-pager-label" data-testid="admin-audit-page-label">
                        {move || i18n.tf("admin.pager.pageOnly", &[("page", &applied.get().page.unwrap_or(1).to_string())])}
                    </span>
                    <CosButton size=CosButtonSize::Sm test_id="admin-audit-next" disabled=move || next_disabled.get() on_click=Callback::new(on_next)>
                        {move || i18n.t("admin.pager.next")}
                    </CosButton>
                </div>
            </section>
        </AdminShell>
    }
}
