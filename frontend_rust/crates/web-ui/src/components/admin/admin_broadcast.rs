use crate::i18n::use_i18n;
use super::admin_shell::{admin_client, resolve_admin_token, AdminPageState, AdminShell};
use crate::components::ui::{CosButton, CosButtonSize};
use leptos::prelude::*;
use web_sdk::AdminBroadcastRequest;

#[component]
pub fn AdminBroadcastPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);

    let title = RwSignal::new(String::new());
    let body = RwSignal::new(String::new());
    let event_type = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let created = RwSignal::new(None::<i64>);

    // 首次 token 校验后即可显示表单（无初始拉取）。
    Effect::new(move |_| {
        let _ = state.refresh.get();
        if resolve_admin_token(&token).is_empty() {
            return;
        }
        state.set_ready();
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let title_val = title.get_untracked().trim().to_string();
        let body_val = body.get_untracked().trim().to_string();
        let event_val = event_type.get_untracked().trim().to_string();
        if title_val.is_empty() || body_val.is_empty() {
            state.set_error(i18n.t("admin.broadcast.requiredFields"));
            return;
        }
        let tok = resolve_admin_token(&token);
        if tok.is_empty() || busy.get_untracked() {
            return;
        }
        let req = AdminBroadcastRequest {
            event_type: if event_val.is_empty() { None } else { Some(event_val) },
            title: title_val,
            body: body_val,
            data: None,
        };
        busy.set(true);
        created.set(None);
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).broadcast_admin_notification(&req).await {
                Ok(result) => {
                    created.set(Some(result.created));
                    title.set(String::new());
                    body.set(String::new());
                    event_type.set(String::new());
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
            busy.set(false);
        });
    };

    view! {
        <AdminShell title="admin.title.broadcast" test_id="admin-broadcast-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.broadcast.panelTitle")}</h2>
                    <p class="admin-panel-desc">
                        {move || i18n.t("admin.broadcast.panelDesc")}
                    </p>
                </header>
                <form class="admin-form" on:submit=on_submit>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.broadcast.titleLabel")}</span>
                        <input
                            type="text"
                            data-testid="admin-broadcast-title"
                            placeholder=move || i18n.t("admin.broadcast.titlePlaceholder")
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.broadcast.bodyLabel")}</span>
                        <textarea
                            rows="4"
                            data-testid="admin-broadcast-body"
                            placeholder=move || i18n.t("admin.broadcast.bodyPlaceholder")
                            prop:value=move || body.get()
                            on:input=move |ev| body.set(event_target_value(&ev))
                        ></textarea>
                    </label>
                    <label class="admin-field">
                        <span class="admin-field-label">{move || i18n.t("admin.broadcast.eventTypeLabel")}</span>
                        <input
                            type="text"
                            data-testid="admin-broadcast-event-type"
                            placeholder="admin.broadcast"
                            prop:value=move || event_type.get()
                            on:input=move |ev| event_type.set(event_target_value(&ev))
                        />
                    </label>
                    <CosButton size=CosButtonSize::Sm button_type="submit" test_id="admin-broadcast-submit" disabled=move || busy.get()>
                        {move || if busy.get() { i18n.t("admin.broadcast.sending") } else { i18n.t("admin.broadcast.submit") }}
                    </CosButton>
                </form>
                {move || {
                    created.get().map(|count| {
                        view! {
                            <p class="admin-success" data-testid="admin-broadcast-result">
                                {i18n.tf("admin.broadcast.success", &[("count", &count.to_string())])}
                            </p>
                        }
                    })
                }}
            </section>
        </AdminShell>
    }
}
