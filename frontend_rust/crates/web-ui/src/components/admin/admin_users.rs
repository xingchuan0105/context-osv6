use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use super::admin_accounts::fmt_epoch_date;
use super::admin_shell::{
    admin_client, resolve_admin_token, AdminGateState, AdminPageState, AdminShell,
};
use leptos::prelude::*;
use leptos_router::hooks::query_signal;
use web_sdk::AdminUserInfo;

fn role_label(i18n: crate::i18n::I18n, role: &str) -> String {
    match role {
        "super_admin" => i18n.t("admin.role.superAdmin"),
        "ops_admin" => i18n.t("admin.role.opsAdmin"),
        "finance_admin" => i18n.t("admin.role.financeAdmin"),
        other => other.to_string(),
    }
}

#[component]
pub fn AdminUsersPage() -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let state = AdminPageState::new();
    provide_context(state);
    let (owner_query, set_owner_query) = query_signal::<String>("owner");

    let users = RwSignal::new(Vec::<AdminUserInfo>::new());
    let owner_input = RwSignal::new(String::new());
    let confirm_id = RwSignal::new(None::<String>);
    let delete_busy = RwSignal::new(None::<String>);

    let fetch_users = move |owner: String| {
        let tok = resolve_admin_token(&token);
        if tok.is_empty() || owner.is_empty() {
            return;
        }
        state.set_loading();
        let state = state;
        leptos::task::spawn_local(async move {
            match admin_client(&tok).list_admin_users(&owner).await {
                Ok(list) => {
                    users.set(list);
                    state.set_ready();
                }
                Err(err) => state.report_error(&err),
            }
        });
    };

    Effect::new(move |_| {
        let _ = state.refresh.get();
        if let Some(owner) = owner_query.get().filter(|o| !o.is_empty()) {
            owner_input.set(owner.clone());
            fetch_users(owner);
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
        set_owner_query.set(Some(owner));
    };

    let on_delete = move |user_id: String| {
        if confirm_id.get_untracked().as_deref() != Some(user_id.as_str()) {
            confirm_id.set(Some(user_id));
            return;
        }
        if delete_busy.get_untracked().is_some() {
            return;
        }
        let tok = resolve_admin_token(&token);
        if tok.is_empty() {
            return;
        }
        let owner = owner_input.get_untracked().trim().to_string();
        confirm_id.set(None);
        delete_busy.set(Some(user_id.clone()));
        let state = state;
        leptos::task::spawn_local(async move {
            if let Err(err) = admin_client(&tok).delete_admin_user(&user_id).await {
                delete_busy.set(None);
                state.report_error(&err);
                return;
            }
            if owner.is_empty() {
                delete_busy.set(None);
                return;
            }
            match admin_client(&tok).list_admin_users(&owner).await {
                Ok(list) => users.set(list),
                Err(err) => state.report_error(&err),
            }
            delete_busy.set(None);
        });
    };

    view! {
        <AdminShell title="admin.title.users" test_id="admin-users-page">
            <section class="admin-panel">
                <header class="admin-panel-header">
                    <h2 class="admin-panel-title">{move || i18n.t("admin.users.listTitle")}</h2>
                </header>
                <form class="admin-filter-form" on:submit=on_submit>
                    <input
                        type="text"
                        class="admin-filter-input"
                        data-testid="admin-owner-input"
                        placeholder=move || i18n.t("admin.users.ownerPlaceholder")
                        prop:value=move || owner_input.get()
                        on:input=move |ev| owner_input.set(event_target_value(&ev))
                    />
                    <CosButton size=CosButtonSize::Sm button_type="submit" test_id="admin-owner-submit">
                        {move || i18n.t("admin.users.query")}
                    </CosButton>
                </form>
                <Show
                    when=move || {
                        state.gate.get() == AdminGateState::Ready
                            && !owner_input.get().is_empty()
                            && users.get().is_empty()
                    }
                >
                    <p class="admin-empty" data-testid="admin-users-empty">
                        {move || i18n.t("admin.users.empty")}
                    </p>
                </Show>
                <Show when=move || owner_input.get().is_empty()>
                    <p class="admin-empty" data-testid="admin-users-no-owner">
                        {move || i18n.t("admin.users.ownerHint")}
                    </p>
                </Show>
                <div class="admin-table-wrap" data-testid="admin-users-table">
                    <table class="admin-table">
                        <thead>
                            <tr>
                                <th>{move || i18n.t("admin.table.email")}</th>
                                <th>{move || i18n.t("admin.filter.roleLabel")}</th>
                                <th>{move || i18n.t("admin.table.userId")}</th>
                                <th>{move || i18n.t("admin.table.createdAt")}</th>
                                <th>{move || i18n.t("admin.action.operations")}</th>
                            </tr>
                        </thead>
                        <tbody>
                            <For
                                each=move || users.get()
                                key=|user| user.id.clone()
                                children=move |user| {
                                    let user_id = user.id.clone();
                                    let user_id2 = user.id.clone();
                                    let user_id_label = user.id.clone();
                                    view! {
                                        <tr class="admin-table-row" data-testid="admin-user-row">
                                            <td>{user.email}</td>
                                            <td>{role_label(i18n, &user.role)}</td>
                                            <td class="admin-table-mono">{user_id}</td>
                                            <td>{fmt_epoch_date(user.created_at)}</td>
                                            <td>
                                                <CosButton size=CosButtonSize::Sm kind=CosButtonKind::Danger test_id=format!("admin-user-delete-{}", user_id2) disabled=move || delete_busy.get().is_some() on_click=Callback::new(move |_| on_delete(user_id2.clone()))>
                                                    {move || {
                                                        if confirm_id.get().as_deref() == Some(user_id_label.as_str()) {
                                                            i18n.t("admin.action.deleteConfirm")
                                                        } else {
                                                            i18n.t("admin.action.delete")
                                                        }
                                                    }}
                                                </CosButton>
                                            </td>
                                        </tr>
                                    }
                                }
                            />
                        </tbody>
                    </table>
                </div>
            </section>
        </AdminShell>
    }
}
