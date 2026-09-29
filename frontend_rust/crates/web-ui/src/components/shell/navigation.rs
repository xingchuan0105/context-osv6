use super::AccountMenu;
use crate::components::icons::{ContextOsMark, Icon};
use crate::components::ui::{CosButtonSize, CosIconButton};
use crate::i18n::use_i18n;
use crate::routes::dest;
use leptos::prelude::*;

/// Layout state only; page owners retain conversation data and navigation actions.
#[derive(Clone, Copy)]
pub struct NavigationState {
    pub open: RwSignal<bool>,
    pub collapsed: RwSignal<bool>,
}

impl NavigationState {
    pub fn new() -> Self {
        let state = Self { open: RwSignal::new(false), collapsed: RwSignal::new(false) };
        Effect::new(move |_| {
            #[cfg(target_arch = "wasm32")]
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
                state.collapsed.set(storage.get_item("context-os.navigation.collapsed").ok().flatten().as_deref() == Some("true"));
            }
        });
        #[cfg(target_arch = "wasm32")]
        {
            let listener = window_event_listener(leptos::ev::resize, move |_| state.open.set(false));
            on_cleanup(move || listener.remove());
        }
        state
    }

    pub fn close(self) {
        self.open.set(false);
        // 项目页顶栏开关与个人页浮动开关二选一存在；焦点归还可见的那个。
        request_animation_frame(move || {
            focus_id("navigation-toggle");
            focus_id("navigation-toggle-fab");
        });
    }

    pub(crate) fn toggle(self) {
        #[cfg(target_arch = "wasm32")]
        {
            if crate::narrow_viewport() {
                if self.open.get_untracked() { self.close(); }
                else { self.open.set(true); request_animation_frame(move || focus_id("navigation-collapse")); }
                return;
            }
        }
        self.collapsed.update(|value| *value = !*value);
        #[cfg(target_arch = "wasm32")]
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.set_item("context-os.navigation.collapsed", &self.collapsed.get_untracked().to_string());
        }
    }
}

fn focus_id(id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id)).and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = el.focus(); }
    }
    let _ = id;
}

fn trap_navigation(event: leptos::ev::KeyboardEvent, state: NavigationState) {
    if !state.open.get_untracked() || event.default_prevented() { return; }
    if event.key() == "Escape" { event.prevent_default(); state.close(); return; }
    #[cfg(target_arch = "wasm32")]
    if event.key() == "Tab" {
        use wasm_bindgen::JsCast;
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return; };
        let Some(rail) = doc.get_element_by_id("chat-session-drawer") else { return; };
        let Ok(nodes) = rail.query_selector_all("button:not([disabled]), a[href], input:not([disabled])") else { return; };
        let items: Vec<web_sys::HtmlElement> = (0..nodes.length()).filter_map(|i| nodes.item(i)).filter_map(|node| node.dyn_into().ok()).filter(|el: &web_sys::HtmlElement| el.offset_width() > 0).collect();
        let (Some(first), Some(last)) = (items.first(), items.last()) else { return; };
        if let Some(active) = doc.active_element() {
            if event.shift_key() && active == **first { event.prevent_default(); let _ = last.focus(); }
            else if !event.shift_key() && active == **last { event.prevent_default(); let _ = first.focus(); }
        }
    }
}

#[component]
pub fn NavigationRail(
    state: NavigationState,
    #[prop(optional)] on_search: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    // 挂载后归还设置模态回跳所请求的焦点（见 app_context::request_return_focus）。
    Effect::new(move |_| super::app_context::restore_return_focus());
    view! {
        <button class="app-navigation-dismiss" data-testid="chat-rail-dismiss" hidden=move || !state.open.get()
            aria-label=move || i18n.t("chat.sessionsDismiss") tabindex="-1" on:click=move |_| state.close()/>
        <nav class="app-navigation" id="chat-session-drawer" data-testid="session-list"
            aria-label=move || i18n.t("chat.sessionsListLabel") on:keydown=move |ev| trap_navigation(ev, state)>
            <div class="app-navigation-head">
                <a href=dest::CHAT class="app-navigation-brand" data-testid="app-topbar-brand" aria-label="Context OS">
                    <ContextOsMark size=20/>
                </a>
                {on_search.map(|open_search| view! {
                    <CosIconButton icon=Icon::Search id="navigation-search" test_id="navigation-search" aria_label=move || i18n.t("nav.search") title=move || i18n.t("nav.search") on_click=Callback::new(move |_| open_search.run(()))/>
                })}
                <CosIconButton icon=Icon::Sidebar id="navigation-collapse" test_id="navigation-collapse"
                    aria_label=move || i18n.t("chat.sessionsToggle") on_click=Callback::new(move |_| state.toggle())/>
            </div>
            <div class="app-navigation-content">{children()}</div>
            <div class="app-navigation-account"><AccountMenu/></div>
        </nav>
    }
}

#[component]
pub fn ContextTopBar(state: NavigationState, title: Signal<String>, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <header class="app-context-bar" data-testid="app-top-bar">
            <CosIconButton icon=Icon::Sidebar size=CosButtonSize::Lg class="app-navigation-toggle" id="navigation-toggle" test_id="chat-rail-toggle"
                aria_controls="chat-session-drawer" aria_expanded=Signal::derive(move || state.open.get())
                aria_label=move || i18n.t("chat.sessionsToggle") on_click=Callback::new(move |_| state.toggle())/>
            <span class="app-context-title">{move || title.get()}</span>
            <div class="app-context-actions">{children.map(|render| render())}</div>
        </header>
    }
}
