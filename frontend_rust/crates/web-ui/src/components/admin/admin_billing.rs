use crate::i18n::use_i18n;
use super::admin_shell::{admin_client, resolve_admin_token, AdminPageState, AdminShell};
use super::admin_status_pages::AdminStatList;
use leptos::prelude::*;
use web_sdk::AdminBillingOverview;

#[component]
pub fn AdminBillingPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let billing = RwSignal::new(None::<AdminBillingOverview>);

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).get_admin_billing_overview().await {
                Ok(value) => {
                    billing.set(Some(value));
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    let rows = Signal::derive(move || {
        billing.get()
            .map(|b| {
                vec![
                    (i18n.t("admin.billing.statActive"), b.active_subscriptions.to_string()),
                    (i18n.t("admin.billing.statPastDue"), b.past_due_subscriptions.to_string()),
                    (i18n.t("admin.billing.statUnpaid"), b.unpaid_subscriptions.to_string()),
                    (i18n.t("admin.billing.statCanceled"), b.canceled_subscriptions.to_string()),
                ]
            })
            .unwrap_or_default()
    });

    view! {
        <AdminShell title="admin.title.billing" test_id="admin-billing-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.billing.panelTitle")}</h2>
                </header>
                <AdminStatList rows=rows list_test_id="admin-billing-stats" empty_test_id="admin-billing-empty"/>
            </section>
        </AdminShell>
    }
}
