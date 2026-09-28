use crate::components::ui::{CosButton, CosButtonSize};
use crate::i18n::use_i18n;
use leptos::prelude::*;

#[component]
pub fn PageStatus(
    loading: Signal<bool>,
    error: Signal<Option<String>>,
    empty: Signal<bool>,
    empty_key: &'static str,
    /// 传了就在错误态下方给重试钮。
    #[prop(optional)] on_retry: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <p class="page-status-loading" role="status" data-testid="page-loading" hidden=move || !loading.get()>
            {move || i18n.t("common.loading")}
        </p>
        <div
            class="page-status-error"
            data-testid="page-error"
            hidden=move || error.get().is_none()
        >
            <p role="alert">{move || error.get().unwrap_or_default()}</p>
            {on_retry.map(|cb| view! {
                <CosButton size=CosButtonSize::Sm test_id="page-retry" on_click=cb>
                    {move || i18n.t("common.retry")}
                </CosButton>
            })}
        </div>
        <p
            class="page-status-empty"
            data-testid="page-empty"
            hidden=move || loading.get() || error.get().is_some() || !empty.get()
        >
            {move || i18n.t(empty_key)}
        </p>
        <div hidden=move || loading.get() || error.get().is_some() || empty.get()>
            {children()}
        </div>
    }
}
