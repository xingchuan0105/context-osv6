use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use super::admin_shell::{
    admin_client, resolve_admin_token, AdminGateState, AdminPageState, AdminShell,
};
use leptos::prelude::*;
use web_sdk::{AdminFeatureFlagChangeRequest, AdminFeatureFlagEntry};

#[component]
pub fn AdminFeatureFlagsPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);

    let flags = RwSignal::new(Vec::<AdminFeatureFlagEntry>::new());
    let requests = RwSignal::new(Vec::<AdminFeatureFlagChangeRequest>::new());

    let req_key = RwSignal::new(String::new());
    let req_enabled = RwSignal::new(true);
    let req_reason = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let result = RwSignal::new(None::<String>);

    let refresh = move || {
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        let state = state;
        leptos::task::spawn_local(async move {
            let client = admin_client(&tok);
            match client.list_admin_feature_flags().await {
                Ok(list) => flags.set(list),
                Err(err) => {
                    state.report_error(&err);
                    return;
                }
            }
            match client.list_admin_feature_flag_change_requests(None).await {
                Ok(list) => requests.set(list),
                Err(err) => {
                    state.report_error(&err);
                    return;
                }
            }
            state.set_ready();
        });
    };

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        refresh();
    });

    let on_create_request = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let key = req_key.get_untracked().trim().to_string();
        let reason = req_reason.get_untracked().trim().to_string();
        let enabled = req_enabled.get_untracked();
        if key.is_empty() || reason.is_empty() {
            state.set_error(i18n.t("admin.featureFlags.requiredFields"));
            return;
        }
        let tok = resolve_admin_token(&token);
        if tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        result.set(None);
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok)
                .create_admin_feature_flag_change_request(&key, enabled, &reason)
                .await
            {
                Ok(request) => {
                    result.set(Some(i18n.tf(
                        "admin.featureFlags.requestSubmitted",
                        &[("id", &request.id)],
                    )));
                    req_key.set(String::new());
                    req_reason.set(String::new());
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
            busy.set(false);
            refresh();
        });
    };

    let on_review = move |request_id: String, approved: bool| {
        let tok = resolve_admin_token(&token);
        if tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        let state = state;
        leptos::task::spawn_local(async move {
            if let Err(err) = admin_client(&tok)
                .review_admin_feature_flag_change_request(&request_id, approved, None)
                .await
            {
                state.report_error(&err);
            }
            busy.set(false);
            refresh();
        });
    };

    view! {
        <AdminShell title="admin.title.featureFlags" test_id="admin-flags-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.featureFlags.panelTitle")}</h2>
                    <span class="admin-panel-meta" data-testid="admin-flags-total">
                        {move || i18n.tf("admin.featureFlags.flagCount", &[("count", &flags.get().len().to_string())])}
                    </span>
                </header>
                <Show
                    when=move || state.gate.get() == AdminGateState::Ready && flags.get().is_empty()
                >
                    <p class="admin-empty" data-testid="admin-flags-empty">
                        {move || i18n.t("admin.featureFlags.empty")}
                    </p>
                </Show>
                <div class="admin-table-wrap" data-testid="admin-flags-table">
                    <table class="admin-table">
                        <thead>
                            <tr>
                                <th>"Key"</th>
                                <th>{move || i18n.t("admin.featureFlags.colCategory")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colDescription")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colEnabled")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colEffective")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colPending")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || flags.get()
                                key=|flag| flag.key.clone()
                                children=move |flag| {
                                    let enabled = if flag.enabled { i18n.t("admin.yes") } else { i18n.t("admin.no") };
                                    let effective = if flag.effective_enabled { i18n.t("admin.yes") } else { i18n.t("admin.no") };
                                    let pending = if flag.has_pending_request { i18n.t("admin.yes") } else { i18n.t("admin.no") };
                                    view! {
                                        <tr class="admin-table-row" data-testid="admin-flag-row">
                                            <td class="admin-table-mono">{flag.key}</td>
                                            <td>{flag.category}</td>
                                            <td>{flag.description}</td>
                                            <td>{enabled}</td>
                                            <td>{effective}</td>
                                            <td>{pending}</td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.featureFlags.requestsTitle")}</h2>
                </header>
                <Show
                    when=move || state.gate.get() == AdminGateState::Ready && requests.get().is_empty()
                >
                    <p class="admin-empty" data-testid="admin-flag-requests-empty">
                        {move || i18n.t("admin.featureFlags.requestsEmpty")}
                    </p>
                </Show>
                <div class="admin-table-wrap" data-testid="admin-flag-requests">
                    <table class="admin-table">
                        <thead>
                            <tr>
                                <th>{move || i18n.t("admin.featureFlags.colFlag")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colCurrent")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colRequested")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colReason")}</th>
                                <th>{move || i18n.t("admin.filter.statusLabel")}</th>
                                <th>{move || i18n.t("admin.featureFlags.colReview")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || requests.get()
                                key=|req| req.id.clone()
                                children=move |req| {
                                    let req_id = req.id.clone();
                                    let req_id_reject = req.id.clone();
                                    let review_cell = if req.status == "pending" {
                                        view! {
                                            <span class="admin-actions">
                                                <CosButton size=CosButtonSize::Sm test_id=format!("admin-flag-approve-{}", req.id) on_click=Callback::new(move |_| on_review(req_id.clone(), true))>
                                                    {move || i18n.t("admin.action.approve")}
                                                </CosButton>
                                                <CosButton size=CosButtonSize::Sm kind=CosButtonKind::Danger test_id=format!("admin-flag-reject-{}", req.id) on_click=Callback::new(move |_| on_review(req_id_reject.clone(), false))>
                                                    {move || i18n.t("admin.action.reject")}
                                                </CosButton>
                                            </span>
                                        }
                                            .into_any()
                                    } else {
                                        view! { <span>{req.status.clone()}</span> }.into_any()
                                    };
                                    view! {
                                        <tr class="admin-table-row" data-testid="admin-flag-request-row">
                                            <td class="admin-table-mono">{req.flag_key}</td>
                                            <td>{move || if req.current_enabled { i18n.t("admin.state.on") } else { i18n.t("admin.state.off") }}</td>
                                            <td>{move || if req.requested_enabled { i18n.t("admin.state.on") } else { i18n.t("admin.state.off") }}</td>
                                            <td>{req.reason}</td>
                                            <td>{req.status}</td>
                                            <td>{review_cell}</td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>

            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.featureFlags.submitTitle")}</h2>
                    <p class="admin-panel-desc">
                        {move || i18n.t("admin.featureFlags.submitDesc")}
                    </p>
                </header>
                <form class="admin-form" on:submit=on_create_request>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.featureFlags.fieldKey")}</span>
                        <input
                            type="text"
                            data-testid="admin-flag-req-key"
                            placeholder=move || i18n.t("admin.featureFlags.keyPlaceholder")
                            prop:value=move || req_key.get()
                            on:input=move |ev| req_key.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.featureFlags.fieldTarget")}</span>
                        <select
                            data-testid="admin-flag-req-enabled"
                            prop:value=move || {
                                if req_enabled.get() { "on".to_string() } else { "off".to_string() }
                            }
                            on:change=move |ev| req_enabled.set(event_target_value(&ev) == "on")
                        >
                            <option value="on">{move || i18n.t("admin.state.on")}</option>
                            <option value="off">{move || i18n.t("admin.state.off")}</option>
                        </select>
                    </label>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.featureFlags.fieldReason")}</span>
                        <input
                            type="text"
                            data-testid="admin-flag-req-reason"
                            placeholder=move || i18n.t("admin.featureFlags.reasonPlaceholder")
                            prop:value=move || req_reason.get()
                            on:input=move |ev| req_reason.set(event_target_value(&ev))
                        />
                    </label>
                    <CosButton size=CosButtonSize::Sm button_type="submit" test_id="admin-flag-req-submit" disabled=move || busy.get()>
                        {move || i18n.t("admin.featureFlags.submitBtn")}
                    </CosButton>
                </form>
                {move || {
                    result.get().map(|msg| {
                        view! {
                            <p class="admin-success" data-testid="admin-flag-req-result">{msg}</p>
                        }
                    })
                }}
            </section>
        </AdminShell>
    }
}
