use crate::i18n::use_i18n;
use super::admin_shell::{admin_client, resolve_admin_token, AdminPageState, AdminShell};
use leptos::prelude::*;
use web_sdk::feedback_api::FeedbackRow;

/// D-FB admin inbox: feedback rows submitted from the in-app dialog.
#[component]
pub fn AdminFeedbackPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let rows = RwSignal::new(Vec::<FeedbackRow>::new());

    Effect::new(move |_| {
        let _ = state.refresh.get();
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        state.set_loading();
        leptos::task::spawn_local(async move {
            match admin_client(&tok).list_admin_feedback().await {
                Ok(list) => {
                    rows.set(list.feedback);
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    });

    view! {
        <AdminShell title="admin.title.feedback" test_id="admin-feedback-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.feedback.heading")}</h2>
                </header>
                <Show when=move || rows.get().is_empty()>
                    <p class="admin-empty" data-testid="admin-feedback-empty">
                        {move || i18n.t("admin.feedback.empty")}
                    </p>
                </Show>
                <table class="admin-table" data-testid="admin-feedback-table">
                    <thead>
                        <tr>
                            <th>{move || i18n.t("admin.feedback.col.kind")}</th>
                            <th>{move || i18n.t("admin.feedback.col.message")}</th>
                            <th>{move || i18n.t("admin.feedback.col.user")}</th>
                            <th>{move || i18n.t("admin.feedback.col.page")}</th>
                            <th>{move || i18n.t("admin.feedback.col.time")}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            rows.get()
                                .into_iter()
                                .map(|row| {
                                    view! {
                                        <tr data-testid="admin-feedback-row">
                                            <td>{row.kind}</td>
                                            <td class="admin-feedback-message">{row.message}</td>
                                            <td class="admin-table-mono">{row.owner_user_id}</td>
                                            <td class="admin-table-mono">{row.page_url}</td>
                                            <td>{row.created_at}</td>
                                        </tr>
                                    }
                                })
                                .collect::<Vec<_>>()
                        }}
                    </tbody>
                </table>
            </section>
        </AdminShell>
    }
}
