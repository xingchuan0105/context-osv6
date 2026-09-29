use crate::i18n::use_i18n;
use crate::components::ui::{CosButton, CosButtonSize};
use leptos::prelude::*;

#[component]
pub fn AppDialog(
    open: Signal<bool>,
    title_key: &'static str,
    test_id: &'static str,
    on_close: Callback<()>,
    #[prop(default = false)] wide: bool,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    // 弹窗内嵌富文本编辑器会吞掉 Escape（preventDefault → 不触发 cancel）。
    // capture 阶段监听保证弹窗打开期间 Escape 恒可关闭。
    #[cfg(target_arch = "wasm32")]
    let escape_listener = StoredValue::new_local(
        None::<wasm_bindgen::closure::Closure<dyn FnMut(web_sys::KeyboardEvent)>>,
    );
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        use wasm_bindgen::JsCast;
        let on_escape = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                if event.key() == "Escape" {
                    event.prevent_default();
                    event.stop_propagation();
                    on_close.run(());
                }
            },
        );
        if let Some(window) = web_sys::window() {
            let _ = window.add_event_listener_with_callback_and_bool(
                "keydown",
                on_escape.as_ref().unchecked_ref(),
                true,
            );
        }
        escape_listener.set_value(Some(on_escape));
        on_cleanup(move || {
            escape_listener.try_with_value(|listener| {
                if let (Some(window), Some(listener)) = (web_sys::window(), listener) {
                    let _ = window.remove_event_listener_with_callback_and_bool(
                        "keydown",
                        listener.as_ref().unchecked_ref(),
                        true,
                    );
                }
            });
        });
    });
    Effect::new(move |_| {
        let visible = open.get();
        #[cfg(target_arch = "wasm32")]
        if let Some(element) = dialog.get() {
            if visible && !element.open() { let _ = element.show_modal(); }
            if !visible && element.open() { element.close(); }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = visible;
    });
    view! {
            <dialog
                node_ref=dialog
                class=move || if wide { "app-dialog app-dialog-wide" } else { "app-dialog" }
                aria-label=move || i18n.t(title_key)
                data-testid=test_id
                on:cancel=move |event: leptos::ev::Event| { event.prevent_default(); on_close.run(()); }
            >
                <header class="app-dialog-header">
                    <h2>{move || i18n.t(title_key)}</h2>
                    <CosButton
                        size=CosButtonSize::Sm
                        test_id="dialog-close"
                        on_click=Callback::new(move |_| on_close.run(()))
                    >
                        {move || i18n.t("appModal.close")}
                    </CosButton>
                </header>
                <div class="app-dialog-body">{children()}</div>
            </dialog>
    }
}
