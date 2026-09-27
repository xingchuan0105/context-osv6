// Adapted from Rust/UI; provenance and MIT license: frontend_rust/THIRD_PARTY.md.
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use leptos::prelude::*;

#[derive(Clone, Copy, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
}

#[component]
pub fn Button(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(default = "button")] button_type: &'static str,
    #[prop(default = Signal::derive(|| false))] disabled: Signal<bool>,
    #[prop(optional)] test_id: &'static str,
    #[prop(optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let kind = match variant {
        ButtonVariant::Primary => CosButtonKind::Primary,
        ButtonVariant::Secondary => CosButtonKind::Default,
    };
    view! {
        <CosButton
            kind=kind
            size=CosButtonSize::Lg
            button_type=button_type
            disabled=disabled
            test_id=(!test_id.is_empty()).then(|| test_id.to_string())
                on_click=on_click.unwrap_or_else(|| Callback::new(|_| ()))
                    >
                        {children()}
                        </CosButton>
                    }
                }
