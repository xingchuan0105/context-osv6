use crate::components::icons::{Icon, IconView};
use crate::i18n::use_i18n;
use leptos::prelude::*;

/// 密码字段：显示/隐藏切换替代确认密码栏（切换钮可键盘操作，aria-pressed 表态）。
/// `field_error` 承接失焦校验结果，渲染为字段级 role=alert。
/// `min_length` 挂默认失焦校验：非空但短于该值时提示 authPasswordMinLengthRequired；
/// `on_blur` 在默认校验之后追加场景化处理。
#[component]
pub fn AuthPasswordField(
    id: &'static str,
    label_key: &'static str,
    test_id: &'static str,
    value: RwSignal<String>,
    /// 新建密码场景传 "new-password"，登录场景用默认 "current-password"。
    #[prop(default = "current-password")] autocomplete: &'static str,
    #[prop(optional)] min_length: Option<usize>,
    #[prop(optional)] on_blur: Option<Callback<()>>,
    #[prop(optional)] field_error: Option<RwSignal<Option<String>>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let visible = RwSignal::new(false);
    let error_id = format!("{id}-error");
    let error_id_desc = error_id.clone();
    view! {
        <div class="auth-field">
            <label for=id>{move || i18n.t(label_key)}</label>
            <div class="auth-password-wrap">
                <input
                    id=id
                    type=move || if visible.get() { "text" } else { "password" }
                    data-testid=test_id
                    placeholder="••••••••"
                    autocomplete=autocomplete
                    aria-invalid=move || field_error.map(|e| e.get().is_some()).unwrap_or(false).to_string()
                    aria-describedby=move || field_error.and_then(|e| e.get()).map(|_| error_id_desc.clone())
                    prop:value=move || value.get()
                    on:input=move |ev| {
                        value.set(event_target_value(&ev));
                        if let Some(e) = field_error { e.set(None); }
                    }
                    on:blur=move |_| {
                        if let (Some(min), Some(err)) = (min_length, field_error) {
                            let v = value.get_untracked();
                            err.set((!v.is_empty() && v.len() < min).then(|| crate::i18n::t_now("authPasswordMinLengthRequired")));
                        }
                        if let Some(cb) = on_blur { cb.run(()); }
                    }
                    required
                />
                <button
                    type="button"
                    class="auth-password-toggle"
                    data-testid=format!("{test_id}-toggle")
                    aria-label=move || i18n.t(if visible.get() { "auth.hidePassword" } else { "auth.showPassword" })
                    aria-pressed=move || visible.get().to_string()
                    on:click=move |_| visible.update(|v| *v = !*v)
                >
                    {move || if visible.get() {
                        view! { <IconView kind=Icon::EyeOff size=16/> }.into_any()
                    } else {
                        view! { <IconView kind=Icon::Eye size=16/> }.into_any()
                    }}
                </button>
            </div>
            {move || {
                field_error.and_then(|e| e.get()).map(|msg| {
                    let error_id = error_id.clone();
                    view! { <p class="auth-field-error" id=error_id role="alert" data-testid=format!("{test_id}-error")>{msg}</p> }
                })
            }}
        </div>
    }
}
