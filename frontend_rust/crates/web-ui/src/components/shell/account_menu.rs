use crate::components::icons::{Icon, IconView};
use crate::components::ui::{CosMenuItem};
use crate::i18n::{UiLocale, UiTheme, use_i18n};
use crate::routes::dest;
use leptos::prelude::*;
use web_sdk::{clear_browser_auth, read_browser_auth};

#[component]
pub fn AccountMenu() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    let trigger = NodeRef::<leptos::html::Button>::new();
    let menu_panel = NodeRef::<leptos::html::Div>::new();
    let flyout = RwSignal::new(None::<&'static str>);
    let feedback_open = RwSignal::new(false);

    view! {
        <div class="app-menu" on:keydown=move |event: leptos::ev::KeyboardEvent| {
            if event.key() == "Escape" && open.get_untracked() {
                event.prevent_default(); open.set(false);
                #[cfg(target_arch = "wasm32")]
                if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
            }
        }>
            <button
                type="button"
                class="app-top-bar-capsule"
                node_ref=trigger
                aria-haspopup="menu"
                aria-expanded=move || open.get()
                aria-label=move || i18n.t("dashboardAccountLink")
                data-testid="dashboard-account-menu-trigger"
                on:click=move |_| {
                    let next = !open.get();
                    open.set(next);
                    flyout.set(None);
                }
            >
                <IconView kind=Icon::User size=16/>
                {move || i18n.t("dashboardAccountLink")}
            </button>
            <Show when=move || open.get()>
                <button
                    type="button"
                    class="app-menu-dismiss"
                    tabindex="-1"
                    aria-label=move || i18n.t("commonMenuClose")
                    on:click=move |_| {
                        open.set(false);
                        flyout.set(None);
                        request_animation_frame(move || {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                        });
                    }
                />
                <div class="app-menu-panel" role="menu" node_ref=menu_panel data-testid="dashboard-account-menu"
                on:keydown=move |event: leptos::ev::KeyboardEvent| {
                let key = event.key();
                #[cfg(target_arch = "wasm32")]
                {
                    use wasm_bindgen::JsCast;
                    let panel = menu_panel.get().map(|el| el.unchecked_into::<web_sys::Element>());
                    let active = panel.as_ref().and_then(|p| p.owner_document()).and_then(|d| d.active_element());
                    match key.as_str() {
                        "ArrowRight" => {
                            let Some(active) = active else { return };
                            if active.get_attribute("aria-haspopup").as_deref() != Some("menu") { return; }
                            event.prevent_default();
                            let id = active.get_attribute("data-testid").unwrap_or_default();
                            let which = if id.contains("theme") {
                                "theme"
                            } else if id.contains("locale") {
                                "locale"
                            } else {
                                "help"
                            };
                            flyout.set(Some(which));
                            request_animation_frame(move || {
                                if let Some(item) = panel.and_then(|p| p.query_selector(".app-menu-flyout [role='menuitem']").ok().flatten()) {
                                    let _ = item.dyn_into::<web_sys::HtmlElement>().map(|el| el.focus());
                                }
                            });
                            return;
                        }
                        "ArrowLeft" => {
                            let Some(fly) = active.and_then(|a| a.closest(".app-menu-flyout").ok().flatten()) else { return };
                            event.prevent_default();
                            flyout.set(None);
                            if let Some(prev) = fly.previous_element_sibling() {
                                let _ = prev.dyn_into::<web_sys::HtmlElement>().map(|el| el.focus());
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                if !matches!(key.as_str(), "ArrowDown" | "ArrowUp" | "Home" | "End") { return; }
                event.prevent_default();
                #[cfg(target_arch = "wasm32")]
                focus_menu_item(menu_panel.get().map(|el| wasm_bindgen::JsCast::unchecked_into(el)), &key);
                }>
                    {move || {
                        let signed_in = !token.get().is_empty() || read_browser_auth().is_some();
                        let auth = read_browser_auth();
                        let fallback = i18n.t("dashboardAccountLink");
                        let name = auth
                            .as_ref()
                            .map(|a| {
                                let n = a.user.full_name.trim();
                                if n.is_empty() {
                                    a.user.email.split('@').next().unwrap_or(fallback.as_str()).to_string()
                                } else {
                                    n.to_string()
                                }
                            })
                            .unwrap_or_else(|| fallback.clone());
                        let email = auth.map(|a| a.user.email).unwrap_or_default();
                        let initial = name.chars().next().unwrap_or('U').to_uppercase().to_string();
                        view! {
                            <Show when=move || signed_in>
                                <div class="app-account-card" data-testid="account-user-card">
                                    <span class="app-account-avatar" aria-hidden="true">{initial.clone()}</span>
                                    <div class="app-account-meta">
                                        <strong class="app-account-name">{name.clone()}</strong>
                                        <span class="app-account-email">{email.clone()}</span>
                                    </div>
                                </div>
                            </Show>
                            <CosMenuItem href=dest::PRICING test_id="account-membership-cta" on_click=Callback::new(move |_| open.set(false))>
                                {move || i18n.t("upgradeModal.title")}
                            </CosMenuItem>
                            <CosMenuItem href=dest::SETTINGS test_id="account-settings-link" on_click=Callback::new(move |_| open.set(false))>
                                {move || i18n.t("appPrimaryNav.settings")}
                            </CosMenuItem>
                            <CosMenuItem test_id="account-help-toggle" haspopup_menu=true aria_expanded=Signal::derive(move || flyout.get() == Some("help")) on_click=Callback::new(move |_| {
                                    flyout.update(|current| {
                                        *current = if *current == Some("help") { None } else { Some("help") };
                                    });
                                })>
                                {move || format!("{} ▸", i18n.t("accountMenu.help"))}
                            </CosMenuItem>
                            <Show when=move || flyout.get() == Some("help")>
                                <div class="app-menu-flyout" role="menu" data-testid="account-help-menu">
                                    <CosMenuItem href=dest::HELP test_id="account-help-link" on_click=Callback::new(move |_| {
                                            flyout.set(None);
                                            open.set(false);
                                        })>
                                        {move || i18n.t("accountMenu.helpCenter")}
                                    </CosMenuItem>
                                    <CosMenuItem href=dest::RELEASE_NOTES test_id="account-release-notes-link" on_click=Callback::new(move |_| {
                                            flyout.set(None);
                                            open.set(false);
                                        })>
                                        {move || i18n.t("accountMenu.releaseNotes")}
                                    </CosMenuItem>
                                    <CosMenuItem test_id="account-feedback-item" on_click=Callback::new(move |_| {
                                            flyout.set(None);
                                            open.set(false);
                                            feedback_open.set(true);
                                        })>
                                        {move || i18n.t("accountMenu.feedback")}
                                    </CosMenuItem>
                                </div>
                            </Show>
                            <CosMenuItem href=dest::LEGAL test_id="account-legal-link" on_click=Callback::new(move |_| open.set(false))>
                                {move || i18n.t("productChrome.legalCenter")}
                            </CosMenuItem>
                            <CosMenuItem test_id="account-theme-toggle" haspopup_menu=true aria_expanded=Signal::derive(move || flyout.get() == Some("theme")) on_click=Callback::new(move |_| {
                                    flyout.update(|current| {
                                        *current = if *current == Some("theme") { None } else { Some("theme") };
                                    });
                                })>
                                {move || format!("{} ▸", i18n.t("settings.appearance.themeLabel"))}
                            </CosMenuItem>
                            <Show when=move || flyout.get() == Some("theme")>
                                <div class="app-menu-flyout" role="menu" data-testid="account-theme-menu">
                                    <CosMenuItem test_id="account-theme-system" on_click=Callback::new(move |_| {
                                            i18n.set_theme(UiTheme::System);
                                            flyout.set(None);
                                            open.set(false);
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                                        })>
                                        {move || theme_item(i18n, UiTheme::System, "settings.appearance.theme.system")}
                                    </CosMenuItem>
                                    <CosMenuItem test_id="account-theme-light" on_click=Callback::new(move |_| {
                                            i18n.set_theme(UiTheme::Light);
                                            flyout.set(None);
                                            open.set(false);
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                                        })>
                                        {move || theme_item(i18n, UiTheme::Light, "settings.appearance.theme.light")}
                                    </CosMenuItem>
                                    <CosMenuItem test_id="account-theme-dark" on_click=Callback::new(move |_| {
                                            i18n.set_theme(UiTheme::Dark);
                                            flyout.set(None);
                                            open.set(false);
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                                        })>
                                        {move || theme_item(i18n, UiTheme::Dark, "settings.appearance.theme.dark")}
                                    </CosMenuItem>
                                </div>
                            </Show>
                            <CosMenuItem test_id="account-locale-toggle" haspopup_menu=true aria_expanded=Signal::derive(move || flyout.get() == Some("locale")) on_click=Callback::new(move |_| {
                                    flyout.update(|current| {
                                        *current = if *current == Some("locale") { None } else { Some("locale") };
                                    });
                                })>
                                {move || format!("{} ▸", i18n.t("settings.appearance.localeLabel"))}
                            </CosMenuItem>
                            <Show when=move || flyout.get() == Some("locale")>
                                <div class="app-menu-flyout" role="menu" data-testid="account-locale-menu">
                                    <CosMenuItem test_id="account-locale-zh-CN" on_click=Callback::new(move |_| {
                                            i18n.set_locale(UiLocale::ZhCn);
                                            flyout.set(None);
                                            open.set(false);
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                                        })>
                                        {move || locale_item(i18n, UiLocale::ZhCn, "workspaceLanguageChinese")}
                                    </CosMenuItem>
                                    <CosMenuItem test_id="account-locale-en" on_click=Callback::new(move |_| {
                                            i18n.set_locale(UiLocale::En);
                                            flyout.set(None);
                                            open.set(false);
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                                        })>
                                        {move || locale_item(i18n, UiLocale::En, "workspaceLanguageEnglish")}
                                    </CosMenuItem>
                                </div>
                            </Show>
                            <Show when=move || signed_in>
                                <CosMenuItem test_id="account-logout" on_click=Callback::new(move |_| {
                                        clear_browser_auth();
                                        token.set(String::new());
                                        open.set(false);
                                        #[cfg(target_arch = "wasm32")]
                                        {
                                            let _ = web_sys::window()
                                                .and_then(|window| window.location().set_href("/login").ok());
                                        }
                                    })>
                                    {move || i18n.t("dashboardLogout")}
                                </CosMenuItem>
                            </Show>
                            <Show when=move || !signed_in>
                                <CosMenuItem href="/login" test_id="account-login-link" on_click=Callback::new(move |_| open.set(false))>
                                    {move || i18n.t("marketingChrome.login")}
                                </CosMenuItem>
                            </Show>
                        }
                    }}
                </div>
            </Show>
            <crate::components::shell::feedback_dialog::FeedbackDialog open=feedback_open/>
        </div>
        }
        }
        
        /// APG menu-button 模式：方向键在 menuitem 间移动焦点。
        #[cfg(target_arch = "wasm32")]
        fn focus_menu_item(panel: Option<web_sys::Element>, key: &str) {
            use wasm_bindgen::JsCast;
            let Some(panel) = panel else { return };
            let Ok(list) = panel.query_selector_all("[role='menuitem']") else { return };
            let items: Vec<web_sys::Element> = (0..list.length())
            .filter_map(|i| list.item(i).and_then(|n| n.dyn_into::<web_sys::Element>().ok()))
            .collect();
            if items.is_empty() { return }
            let active = panel.owner_document().and_then(|doc| doc.active_element());
            let cur = active.and_then(|a| items.iter().position(|el| *el == a));
            let next = match (key, cur) {
                ("Home", _) => 0,
                ("End", _) => items.len() - 1,
                ("ArrowDown", Some(i)) => (i + 1) % items.len(),
                ("ArrowDown", None) => 0,
                ("ArrowUp", Some(0)) | ("ArrowUp", None) => items.len() - 1,
                ("ArrowUp", Some(i)) => i - 1,
                _ => return,
                };
                if let Ok(el) = items[next].clone().dyn_into::<web_sys::HtmlElement>() {
                    let _ = el.focus();
    }
}

fn theme_item(i18n: crate::i18n::I18n, value: UiTheme, key: &'static str) -> String {
    let mark = if i18n.theme.get() == value { "✓ " } else { "" };
    format!("{mark}{}", i18n.t(key))
}

fn locale_item(i18n: crate::i18n::I18n, value: UiLocale, key: &'static str) -> String {
    let mark = if i18n.locale.get() == value { "✓ " } else { "" };
    format!("{mark}{}", i18n.t(key))
}
