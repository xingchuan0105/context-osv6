use crate::components::auth::email_looks_valid;
use crate::i18n::{t_now, use_i18n};
use leptos::prelude::*;

/// 邮箱字段：失焦校验格式（非空且不合法时提示 auth.emailInvalid），输入时清错。
#[component]
pub fn AuthEmailField(
    id: &'static str,
    label_key: &'static str,
    test_id: &'static str,
    value: RwSignal<String>,
    field_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let error_id = format!("{id}-error");
    let error_id_desc = error_id.clone();
    view! {
        <div class="auth-field">
            <label for=id>{move || i18n.t(label_key)}</label>
            <input
                id=id
                type="email"
                data-testid=test_id
                placeholder="you@example.com"
                aria-invalid=move || field_error.get().is_some().to_string()
                aria-describedby=move || field_error.get().map(|_| error_id_desc.clone())
                prop:value=move || value.get()
                on:input=move |ev| {
                    value.set(event_target_value(&ev));
                    field_error.set(None);
                }
                on:blur=move |_| {
                    let v = value.get_untracked().trim().to_string();
                    field_error.set((!v.is_empty() && !email_looks_valid(&v)).then(|| t_now("auth.emailInvalid")));
                }
                required
            />
            {move || {
                field_error.get().map(|msg| {
                    let error_id = error_id.clone();
                    view! { <p class="auth-field-error" id=error_id role="alert" data-testid=format!("{test_id}-error")>{msg}</p> }
                })
            }}
        </div>
    }
}
