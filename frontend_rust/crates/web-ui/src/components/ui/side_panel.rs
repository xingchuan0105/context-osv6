use crate::i18n::use_i18n;
use crate::components::icons::Icon;
use crate::components::ui::{CosIconButton};
use leptos::prelude::*;

/// One persistent content tree: a nonmodal desktop panel and a native modal drawer on narrow screens.
/// `on_close` 接管四条关闭路径；缺省时直接写 `open`。
#[component]
pub fn SidePanel(
    open: RwSignal<bool>,
    title: Signal<String>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    let host = NodeRef::<leptos::html::Dialog>::new();
    let request_close = move || {
        if let Some(cb) = on_close {
            cb.run(());
        } else {
            open.set(false);
        }
    };
    let narrow = RwSignal::new(false);
    #[cfg(target_arch = "wasm32")]
    {
        let measure = move || narrow.set(crate::narrow_viewport());
        Effect::new(move |_| measure());
        let listener = window_event_listener(leptos::ev::resize, move |_| measure());
        on_cleanup(move || listener.remove());
    }
    let modal = RwSignal::new(false);
    Effect::new(move |_| {
        let visible = open.get();
        let small = narrow.get();
        #[cfg(target_arch = "wasm32")]
        if let Some(dialog) = host.get() {
            if dialog.open() && (!visible || small != modal.get_untracked()) { dialog.close(); }
            if visible && !dialog.open() {
                if small { let _ = dialog.show_modal(); } else { let _ = dialog.show(); }
                modal.set(small);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (visible, small, modal);
    });
    view! {
        <dialog class="app-side-panel" node_ref=host data-testid="workspace-side-rail" aria-label=move || title.get()
            on:cancel=move |ev: leptos::ev::Event| { ev.prevent_default(); request_close(); }
            on:keydown=move |ev| { if ev.key() == "Escape" && !ev.default_prevented() { ev.prevent_default(); request_close(); } }
            on:click=move |ev| {
                // 只响应 modal 模式下的 backdrop 命中（事件目标即 dialog 自身）。
                // 不能按坐标对 rect 判定：内容在 target 阶段被移除会让 rect 收缩，
                // 把面板内部点击误判为外部点击。
                #[cfg(target_arch = "wasm32")]
                {
                    use wasm_bindgen::JsCast;
                    if modal.get_untracked() {
                        let on_self = ev
                            .target()
                            .map(|t| t.unchecked_into::<web_sys::HtmlDialogElement>())
                            .as_deref()
                            == host.get_untracked().as_deref();
                        if on_self { request_close(); }
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = ev;
            }>
            <header class="app-side-panel-header"><h2>{move || title.get()}</h2><CosIconButton icon=Icon::Close test_id="workspace-panel-close" aria_label=move || i18n.t("appModal.close") on_click=Callback::new(move |_| request_close())/></header>
            {children()}
        </dialog>
    }
}
