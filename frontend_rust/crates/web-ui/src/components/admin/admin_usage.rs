use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonSize};
use super::admin_shell::{admin_client, resolve_admin_token, AdminPageState, AdminShell};
use leptos::prelude::*;
use leptos_router::hooks::query_signal;
use web_sdk::AdminUsageStats;

fn period_label(i18n: crate::i18n::I18n, period: &str) -> String {
    match period {
        "7d" => i18n.t("admin.period.7d"),
        "90d" => i18n.t("admin.period.90d"),
        _ => i18n.t("admin.period.30d"),
    }
}

#[component]
pub fn AdminUsagePage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let (owner_query, set_owner_query) = query_signal::<String>("owner");
    let (period_query, set_period_query) = query_signal::<String>("period");

    let stats = RwSignal::new(None::<AdminUsageStats>);
    let owner_input = RwSignal::new(String::new());

    let fetch_usage = move |owner: String, period: String| {
        let tok = resolve_admin_token(&token);
        if tok.is_empty() || owner.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_usage(&owner, &period).await {
                Ok(usage) => {
                    stats.set(Some(usage));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    };

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let owner = owner_query.get().filter(|o| !o.is_empty());
        let period = period_query.get().unwrap_or_else(|| "30d".to_string());
        if let Some(owner) = owner {
            owner_input.set(owner.clone());
            fetch_usage(owner, period);
        } else {
            state.set_ready();
        }
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let owner = owner_input.get_untracked().trim().to_string();
        if owner.is_empty() {
            state.set_error(i18n.t("admin.users.ownerRequired"));
            return;
        }
        let period = period_query.get_untracked().unwrap_or_else(|| "30d".to_string());
        set_owner_query.set(Some(owner));
        set_period_query.set(Some(period));
    };

    view! {
        <AdminShell title="admin.title.usage" test_id="admin-usage-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.usage.modelTitle")}</h2>
                </header>
                <form class="admin-filter-form" on:submit=on_submit>
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-usage-owner"
                        placeholder=move || i18n.t("admin.usage.ownerPlaceholder")
                        prop:value=move || owner_input.get()
                        on:input=move |ev| owner_input.set(event_target_value(&ev))
                    />
                    <select
                        class="admin-filter-input"
                        data-testid="admin-usage-period"
                        prop:value=move || period_query.get().unwrap_or_else(|| "30d".to_string())
                        on:change=move |ev| set_period_query.set(Some(event_target_value(&ev)))
                    >
                        <option value="7d">{move || i18n.t("admin.period.7d")}</option>
                        <option value="30d">{move || i18n.t("admin.period.30d")}</option>
                        <option value="90d">{move || i18n.t("admin.period.90d")}</option>
                    </select>
                    <CosButton size=CosButtonSize::Sm button_type="submit" test_id="admin-usage-submit">
                        {move || i18n.t("admin.action.viewUsage")}
                    </CosButton>
                </form>
                <Show when=move || owner_input.get().is_empty()>
                    <p class="admin-empty" data-testid="admin-usage-empty">
                        {move || i18n.t("admin.usage.ownerHint")}
                    </p>
                </Show>
                <Show when=move || stats.get().is_some()>
                    <div class="admin-stat-list" data-testid="admin-usage-stats">
                        <div class="admin-stat-row">
                            <span class="admin-stat-label">{move || i18n.t("admin.usage.statPeriod")}</span>
                            <span class="admin-stat-value">
                                {move || {
                                    stats.get()
                                        .map(|s| period_label(i18n, &s.period))
                                        .unwrap_or_default()
                                }}
                            </span>
                        </div>
                        <div class="admin-stat-row">
                            <span class="admin-stat-label">{move || i18n.t("admin.table.queries")}</span>
                            <span class="admin-stat-value">
                                {move || stats.get().map(|s| s.query_count).unwrap_or(0)}
                            </span>
                        </div>
                        <div class="admin-stat-row">
                            <span class="admin-stat-label">{move || i18n.t("admin.table.documents")}</span>
                            <span class="admin-stat-value">
                                {move || stats.get().map(|s| s.document_count).unwrap_or(0)}
                            </span>
                        </div>
                        <div class="admin-stat-row">
                            <span class="admin-stat-label">{move || i18n.t("admin.usage.statChunks")}</span>
                            <span class="admin-stat-value">
                                {move || stats.get().map(|s| s.chunk_count).unwrap_or(0)}
                            </span>
                        </div>
                        <div class="admin-stat-row">
                            <span class="admin-stat-label">{move || i18n.t("admin.usage.statStorageBytes")}</span>
                            <span class="admin-stat-value">
                                {move || stats.get().map(|s| s.storage_bytes).unwrap_or(0)}
                            </span>
                        </div>
                    </div>
                </Show>
            </section>
        </AdminShell>
    }
}
