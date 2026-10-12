use crate::components::icons::{Icon, IconView};
use crate::components::ui::CosMenuItem;
use crate::i18n::use_i18n;
use crate::routes::dest;
use leptos::prelude::*;
use web_sdk::{clear_browser_auth, read_browser_auth};

use super::notification_drawer::{NotificationDrawer, Notifications};

/// §3.2 底部用户菜单：头像+姓名触发器（未读圆点），
/// 菜单 = 通知 · 用量查询 · 分享管理 · 帮助 ▸ · 设置 · 退出登录。
/// 主题/语言/法律/订阅入口已分别移到设置与深层页。
#[component]
pub fn AccountMenu() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let open = RwSignal::new(false);
    let trigger = NodeRef::<leptos::html::Button>::new();
    let menu_panel = NodeRef::<leptos::html::Div>::new();
    let help_flyout = RwSignal::new(false);
    let feedback_open = RwSignal::new(false);
    let guide_open = RwSignal::new(false);
    let notify_open = RwSignal::new(false);
    let notifications = Notifications::new();

    // 未读数是常驻信号（头像圆点+菜单徽标），登录后挂载即拉一次。
    Effect::new(move |_| {
        if token.get().is_empty() && read_browser_auth().is_none() {
            return;
        }
        notifications.reload();
    });

    let close_menu: Callback<Option<()>> = Callback::new(move |_| {
        open.set(false);
        help_flyout.set(false);
    });
    let refocus_trigger = move || {
        request_animation_frame(move || {
            #[cfg(target_arch = "wasm32")]
            if let Some(button) = trigger.get_untracked() {
                let _ = button.focus();
            }
        });
    };

    view! {
        <div class="app-menu" on:keydown=move |event: leptos::ev::KeyboardEvent| {
            if event.key() == "Escape" && open.get_untracked() {
                event.prevent_default(); open.set(false); help_flyout.set(false);
                #[cfg(target_arch = "wasm32")]
                if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
            }
        }>
            {move || {
                let auth = read_browser_auth();
                let signed_in = !token.get().is_empty() || auth.is_some();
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
                let email = auth.as_ref().map(|a| a.user.email.clone()).unwrap_or_default();
                let avatar_url = auth.as_ref().and_then(|a| a.user.avatar_url.clone());
                let user_id = auth.as_ref().map(|a| a.user.id.clone()).unwrap_or_default();
                let initial = name.chars().next().unwrap_or('U').to_uppercase().to_string();
                let unread = notifications.unread();
                let label = name.clone();
                let name_text = name.clone();
                let email_text = email.clone();
                let has_email = !email.is_empty();
                let avatar_href = avatar_url.clone();
                let has_avatar = avatar_url.is_some();
                let hue_class = avatar_hue_class(&user_id);
                view! {
                    <button
                        type="button"
                        class="app-account-trigger"
                        node_ref=trigger
                        aria-haspopup="menu"
                        aria-expanded=move || open.get()
                        aria-label=label
                        data-testid="dashboard-account-menu-trigger"
                        on:click=move |_| {
                            let next = !open.get();
                            open.set(next);
                            if !next { help_flyout.set(false); }
                        }
                    >
                        <span class=format!("app-account-avatar {hue_class}")>
                            {avatar_href.map(|url| view! { <img src=url alt="" class="app-account-avatar-img"/> })}
                            {(!has_avatar).then(|| initial.clone())}
                        </span>
                        <span class="app-account-name">{name_text}</span>
                        {(unread > 0).then(|| view! { <span class="app-account-dot" data-testid="account-unread-dot" aria-hidden="true"/> })}
                    </button>
                    <Show when=move || open.get()>
                        <button
                            type="button"
                            class="app-menu-dismiss"
                            tabindex="-1"
                            aria-label=move || i18n.t("commonMenuClose")
                            on:click=move |_| { close_menu.run(Some(())); refocus_trigger(); }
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
                                        if active.get_attribute("data-testid").as_deref() != Some("account-help-toggle") { return; }
                                        event.prevent_default();
                                        help_flyout.set(true);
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
                                        help_flyout.set(false);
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
                            <p class="app-menu-email" data-testid="account-menu-email" hidden=!has_email>{email_text.clone()}</p>
                            <Show when=move || signed_in>
                                <CosMenuItem icon=Icon::Bell test_id="account-notifications" on_click=Callback::new(move |_| {
                                        open.set(false);
                                        help_flyout.set(false);
                                        notify_open.set(true);
                                    })>
                                    {move || i18n.t("notifications.trigger")}
                                    {(notifications.unread() > 0).then(|| view! {
                                        <span class="app-menu-badge" data-testid="notification-menu-unread">
                                            {if notifications.unread() > 99 { "99+".to_string() } else { notifications.unread().to_string() }}
                                        </span>
                                    })}
                                </CosMenuItem>
                                <CosMenuItem icon=Icon::Chart href=dest::USAGE test_id="account-usage-link" on_click=Callback::new(move |_| open.set(false))>
                                    {move || i18n.t("accountMenu.usage")}
                                </CosMenuItem>
                                <CosMenuItem icon=Icon::Link href=dest::SHARES test_id="account-shares-link" on_click=Callback::new(move |_| open.set(false))>
                                    {move || i18n.t("accountMenu.shares")}
                                </CosMenuItem>
                            </Show>
                            <CosMenuItem icon=Icon::Help test_id="account-help-toggle" haspopup_menu=true aria_expanded=Signal::derive(move || help_flyout.get()) on_click=Callback::new(move |_| {
                                    help_flyout.update(|v| *v = !*v);
                                })>
                                {move || i18n.t("accountMenu.help")}
                                <span class="app-menu-caret" aria-hidden="true"><IconView kind=Icon::ChevronRight size=12/></span>
                            </CosMenuItem>
                            <Show when=move || help_flyout.get()>
                                <div class="app-menu-flyout" role="menu" data-testid="account-help-menu">
                                    // 帮助族按界面语言走 /en 镜像（PRODUCT_IA §5.5）。
                                    <CosMenuItem icon=Icon::Help href=Signal::derive(move || if i18n.locale.get() == crate::i18n::UiLocale::En { "/en/help".to_string() } else { dest::HELP.to_string() }) test_id="account-help-link" on_click=Callback::new(move |_| close_menu.run(Some(())))>
                                        {move || i18n.t("accountMenu.helpCenter")}
                                    </CosMenuItem>
                                    <CosMenuItem icon=Icon::Globe href=Signal::derive(move || if i18n.locale.get() == crate::i18n::UiLocale::En { "/en/integrations/mcp".to_string() } else { dest::MCP.to_string() }) test_id="account-mcp-link" on_click=Callback::new(move |_| close_menu.run(Some(())))>
                                        {move || i18n.t("accountMenu.mcp")}
                                    </CosMenuItem>
                                    <CosMenuItem icon=Icon::File href=Signal::derive(move || if i18n.locale.get() == crate::i18n::UiLocale::En { "/en/help/release-notes".to_string() } else { dest::RELEASE_NOTES.to_string() }) test_id="account-release-notes-link" on_click=Callback::new(move |_| close_menu.run(Some(())))>
                                        {move || i18n.t("accountMenu.releaseNotes")}
                                    </CosMenuItem>
                                    <CosMenuItem icon=Icon::Compass test_id="account-guide-item" on_click=Callback::new(move |_| {
                                            close_menu.run(Some(()));
                                            guide_open.set(true);
                                        })>
                                        {move || i18n.t("accountMenu.guide")}
                                    </CosMenuItem>
                                    <CosMenuItem icon=Icon::Chat test_id="account-feedback-item" on_click=Callback::new(move |_| {
                                            close_menu.run(Some(()));
                                            feedback_open.set(true);
                                        })>
                                        {move || i18n.t("accountMenu.feedback")}
                                    </CosMenuItem>
                                </div>
                            </Show>
                            <CosMenuItem icon=Icon::Settings href=dest::SETTINGS test_id="account-settings-link" on_click=Callback::new(move |_| close_menu.run(Some(())))>
                                {move || i18n.t("appPrimaryNav.settings")}
                            </CosMenuItem>
                            <Show when=move || signed_in>
                                <div class="app-menu-sep" role="separator"/>
                                <CosMenuItem icon=Icon::Logout test_id="account-logout" on_click=Callback::new(move |_| {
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
                                <CosMenuItem icon=Icon::User href="/login" test_id="account-login-link" on_click=Callback::new(move |_| open.set(false))>
                                    {move || i18n.t("marketingChrome.login")}
                                </CosMenuItem>
                            </Show>
                        </div>
                    </Show>
                }
            }}
            <NotificationDrawer open=notify_open state=notifications trigger=trigger/>
            <crate::components::shell::product_guide_dialog::ProductGuideDialog open=guide_open/>
            <crate::components::shell::feedback_dialog::FeedbackDialog open=feedback_open/>
        </div>
    }
}

/// 头像底色类：由用户 id 确定性映射到 8 档色相板（同一用户恒定）。
fn avatar_hue_class(user_id: &str) -> &'static str {
    let sum = user_id.bytes().fold(0u32, |acc, b| acc.wrapping_add(b as u32));
    match sum % 8 {
        1 => "avatar-hue-1",
        2 => "avatar-hue-2",
        3 => "avatar-hue-3",
        4 => "avatar-hue-4",
        5 => "avatar-hue-5",
        6 => "avatar-hue-6",
        7 => "avatar-hue-7",
        _ => "avatar-hue-0",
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
