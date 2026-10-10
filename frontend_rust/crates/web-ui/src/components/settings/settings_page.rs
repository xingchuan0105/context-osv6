use crate::components::shell::AppShell;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::components::ui::Toaster;
use crate::i18n::{UiLocale, UiTheme, t_now, use_i18n};
use leptos::prelude::*;
use leptos_router::hooks::{query_signal, use_navigate};
use leptos_router::NavigateOptions;
use web_sdk::clear_browser_auth;

/// D-SETTINGS (design 2026-09-28): Grok-style settings modal.
/// `/settings` stays the canonical URL; the surface renders as a modal card —
/// left group nav, right row-style controls, Esc/backdrop returns to /chat.
const SETTINGS_TABS: &[(&str, &str)] = &[
    ("profile", "settings.tabs.profile"),
    ("preferences", "settings.tabs.preferences"),
    ("security", "settings.tabs.security"),
    ("data", "settings.tabs.data"),
    ("legal", "settings.tabs.legal"),
];

#[component]
pub fn SettingsPage() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let navigate = use_navigate();
    // Esc 关闭走 window 级监听：焦点在弹层外（如地址栏返回后的 body）同样生效。
    #[cfg(target_arch = "wasm32")]
    {
        let navigate_esc = navigate.clone();
        let listener = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.key() == "Escape" {
                ev.prevent_default();
                crate::components::shell::app_context::request_return_focus("dashboard-account-menu-trigger");
                let target = crate::components::shell::app_context::last_app_context();
                navigate_esc(&target.path, NavigateOptions::default());
            }
        });
        on_cleanup(move || listener.remove());
    }
    let (tab_query, _) = query_signal::<String>("tab");

    let current_tab = Signal::derive(move || {
        tab_query
            .get()
            .filter(|tab| {
                SETTINGS_TABS.iter().any(|(id, _)| *id == tab.as_str())
            })
            .unwrap_or_else(|| "profile".to_string())
    });

    let navigate_close = navigate.clone();
    let close_to_chat = Callback::new(move |_| {
        // 回到来源页（缺省 /chat）；焦点归还账户菜单触发器。
        crate::components::shell::app_context::request_return_focus("dashboard-account-menu-trigger");
        let target = crate::components::shell::app_context::last_app_context();
        navigate_close(&target.path, NavigateOptions::default());
    });

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.settings")/>
        <AppShell title=Signal::derive(move || i18n.t("settings.pageHeading"))>
        <div class="settings-modal-layer" data-testid="settings-page">
            <button
                type="button"
                class="settings-modal-backdrop"
                aria-label=move || i18n.t("settings.close")
                data-testid="settings-backdrop"
                on:click=move |_| close_to_chat.run(())
            ></button>
            <div class="settings-modal" role="dialog" aria-modal="true" aria-label=move || i18n.t("settings.pageHeading")>
                <aside class="settings-modal-nav">
                    <h1 class="settings-modal-title">{move || i18n.t("settings.pageHeading")}</h1>
                    <nav aria-label=move || i18n.t("settings.navAria")>
                        {SETTINGS_TABS.iter().map(|(id, label)| {
                            let id = *id;
                            view! {
                                <a
                                    class=move || if current_tab.get() == id { "settings-modal-nav-item is-active" } else { "settings-modal-nav-item" }
                                    aria-current=move || (current_tab.get() == id).then_some("page")
                                    data-testid=format!("tab-{id}")
                                    href=format!("/settings?tab={id}")
                                >
                                    {move || i18n.t(*label)}
                                </a>
                            }
                        }).collect_view()}
                    </nav>
                    <div class="settings-modal-nav-footer">
                        // 用量/计费移出设置后，模态页脚保留指向独立页的出口。
                        <a class="settings-modal-nav-item" href="/usage" data-testid="settings-usage-link">{move || i18n.t("accountMenu.usage")}</a>
                        <a class="settings-modal-nav-item" href="/help" data-testid="settings-help-link">{move || i18n.t("productChrome.help")}</a>
                        <CosButton kind=CosButtonKind::Danger size=CosButtonSize::Sm test_id="settings-logout" hidden=move || token.get().is_empty() on_click=Callback::new(move |_| {
                            clear_browser_auth();
                            token.set(String::new());
                            navigate("/login", NavigateOptions::default());
                        })>
                            {move || i18n.t("dashboardLogout")}
                        </CosButton>
                    </div>
                </aside>
                <main class="settings-modal-content">
                    <button
                        type="button"
                        class="settings-modal-close"
                        aria-label=move || i18n.t("settings.close")
                        data-testid="settings-close"
                        on:click=move |_| close_to_chat.run(())
                    >
                        "×"
                    </button>
                    <Show when=move || token.get().is_empty()>
                        <a href="/login?next=/settings" data-testid="settings-login-required">{move || i18n.t("settings.loginRequired")}</a>
                    </Show>
                    {move || {
                        match current_tab.get().as_str() {
                            "profile" => view! { <ProfilePanel/> }.into_any(),
                            "preferences" => view! { <PreferencesPanel/> }.into_any(),
                            "security" => view! { <SecurityPanel/> }.into_any(),
                            "data" => view! { <DataPanel/> }.into_any(),
                            "legal" => view! { <LegalPanel/> }.into_any(),
                            _ => view! { <ProfilePanel/> }.into_any(),
                        }
                    }}
                </main>
            </div>
        </div>
        </AppShell>
    }
}

/// Grok 行式控件：左标题+说明，右控件。
#[component]
fn SettingsRow(
    title_key: &'static str,
    #[prop(default = "")] desc_key: &'static str,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="settings-row">
            <div class="settings-row-text">
                <span class="settings-row-title">{move || i18n.t(title_key)}</span>
                {if desc_key.is_empty() {
                    None
                } else {
                    Some(view! { <span class="settings-row-desc">{move || i18n.t(desc_key)}</span> })
                }}
            </div>
            <div class="settings-row-control">{children()}</div>
        </div>
    }
}

#[component]
fn ProfilePanel() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let toaster = expect_context::<Toaster>();
    let i18n = use_i18n();
    let name = RwSignal::new(String::new());
    let initialized = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        if let Some(auth) = web_sdk::read_browser_auth() {
            name.set(auth.user.full_name);
        }
        initialized.set(true);
    });
    view! {
        <section class="settings-panel" data-testid="profile-panel">
            <h2 class="settings-panel-title">{move || i18n.t("settings.profile.sectionTitle")}</h2>
            <Show when=move || initialized.get()>
            <form
                class="settings-form"
                on:submit=move |ev| {
                    ev.prevent_default();
                    if busy.get_untracked() { return; }
                    let tok = token.get_untracked();
                    let submitted_name = name.get_untracked().trim().to_string();
                    busy.set(true);
                    error.set(None);
                    leptos::task::spawn_local(async move {
                        let client = web_sdk::BrowserRestClient::new(&crate::api_base::poc_api_base(), Some(tok.clone()));
                        // The endpoint replaces profile fields; read current values so a name edit
                        // does not erase the user's biography or public-profile preferences.
                        let result = async {
                            let mut profile = client.get_profile().await?;
                            profile.full_name = submitted_name;
                            client.update_profile(&profile).await
                        }.await;
                        match result {
                            Ok(user) => {
                                name.set(user.full_name.clone());
                                web_sdk::write_browser_auth(&web_sdk::PersistedAuth { token: tok, user });
                                toaster.push(t_now("settings.profileSaved"));
                            }
                            Err(err) => error.set(Some(i18n.tf("settings.profileSaveFailed", &[("error", &crate::errors::describe_transport(&err))]))),
                        }
                        busy.set(false);
                    });
                }
            >
                <div class="settings-row">
                    <div class="settings-row-text">
                        <label for="settings-profile-name" class="settings-row-title">{move || i18n.t("settings.profile.nameLabel")}</label>
                    </div>
                    <div class="settings-row-control">
                        <input
                            id="settings-profile-name"
                            type="text"
                            maxlength="120"
                            disabled=move || busy.get()
                            data-testid="profile-name"
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(event_target_value(&ev))
                        />
                        <CosButton button_type="submit" kind=CosButtonKind::Primary size=CosButtonSize::Sm loading=move || busy.get() test_id="profile-save">{move || i18n.t("settings.profile.saveAction")}</CosButton>
                    </div>
                </div>
                {move || error.get().map(|message| view! { <p role="alert" class="settings-error">{message}</p> })}
            </form>
            </Show>
        </section>
    }
}

#[component]
fn PreferencesPanel() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="settings-panel" data-testid="preferences-panel">
            <h2 class="settings-panel-title">{move || i18n.t("settings.tabs.preferences")}</h2>
            <SettingsRow title_key="settings.appearance.themeLabel">
                <select
                    data-testid="pref-theme"
                    prop:value=move || i18n.theme.get().as_str().to_string()
                    on:change=move |ev| i18n.set_theme(UiTheme::parse(&event_target_value(&ev)))
                >
                    <option value="system">{move || i18n.t("settings.appearance.theme.system")}</option>
                    <option value="light">{move || i18n.t("settings.appearance.theme.light")}</option>
                    <option value="dark">{move || i18n.t("settings.appearance.theme.dark")}</option>
                </select>
            </SettingsRow>
            <SettingsRow title_key="settings.appearance.localeLabel">
                <select
                    data-testid="pref-locale"
                    prop:value=move || i18n.locale.get().as_str().to_string()
                    on:change=move |ev| i18n.set_locale(UiLocale::parse(&event_target_value(&ev)))
                >
                    <option value="zh-CN">{move || i18n.t("workspaceLanguageChinese")}</option>
                    <option value="en">{move || i18n.t("workspaceLanguageEnglish")}</option>
                </select>
            </SettingsRow>
        </section>
    }
}

/// 法律与条款分区：文档为独立公开路由，统一新标签页打开。
#[component]
fn LegalPanel() -> impl IntoView {
    let i18n = use_i18n();
    let links: &[(&str, &str)] = &[
        ("/legal", "productChrome.legalCenter"),
        ("/legal/terms", "productChrome.terms"),
        ("/legal/privacy", "productChrome.privacy"),
        ("/legal/licenses", "productChrome.licenses"),
    ];
    view! {
        <section class="settings-panel" data-testid="legal-panel">
            <h2 class="settings-panel-title">{move || i18n.t("settings.tabs.legal")}</h2>
            <nav class="settings-legal-links" aria-label=move || i18n.t("settings.tabs.legal")>
                {links.iter().map(|(href, key)| {
                    let href = *href;
                    let key = *key;
                    view! {
                        <a class="settings-legal-link" href=href target="_blank" rel="noopener noreferrer"
                            data-testid=format!("legal-link-{}", href.rsplit('/').next().unwrap_or("index"))>
                            {move || i18n.t(key)}
                        </a>
                    }
                }).collect_view()}
            </nav>
        </section>
    }
}

/// 数据管理分区：只呈现真实能力——本地草稿/缓存清理、分享中心入口。
/// 后端尚无自助导出/销户接口，不渲染虚假按钮。
#[component]
fn DataPanel() -> impl IntoView {
    let i18n = use_i18n();
    let cleared = RwSignal::new(false);
    view! {
        <section class="settings-panel" data-testid="data-panel">
            <h2 class="settings-panel-title">{move || i18n.t("settings.tabs.data")}</h2>
            <SettingsRow title_key="settings.data.localCacheTitle" desc_key="settings.data.localCacheDesc">
                <CosButton size=CosButtonSize::Sm test_id="data-clear-local" on_click=Callback::new(move |_| {
                    clear_local_caches();
                    cleared.set(true);
                })>
                    {move || i18n.t("settings.data.localCacheAction")}
                </CosButton>
            </SettingsRow>
            <Show when=move || cleared.get()>
                <p class="settings-data-note" role="status" data-testid="data-cleared">{move || i18n.t("settings.data.localCacheDone")}</p>
            </Show>
            <SettingsRow title_key="settings.data.sharesTitle" desc_key="settings.data.sharesDesc">
                <CosButton size=CosButtonSize::Sm href="/shares" test_id="data-goto-shares">{move || i18n.t("settings.data.sharesAction")}</CosButton>
            </SettingsRow>
        </section>
    }
}

#[component]
fn SecurityPanel() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <section class="settings-panel" data-testid="security-panel">
            <h2 class="settings-panel-title">{move || i18n.t("settings.tabs.security")}</h2>
            <SettingsRow title_key="settings.changePassword" desc_key="settings.securityHint">
                <CosButton size=CosButtonSize::Sm href="/reset-password" test_id="security-change-password">{move || i18n.t("settings.changePassword")}</CosButton>
            </SettingsRow>
        </section>
    }
}

/// 清除本端草稿与缓存键（对话/笔记草稿、面板状态）；账户态与偏好不动。
#[cfg(target_arch = "wasm32")]
fn clear_local_caches() {
    let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return;
    };
    let Ok(len) = storage.length() else { return };
    let mut remove: Vec<String> = Vec::new();
    for i in 0..len {
        if let Ok(Some(key)) = storage.key(i) {
            if key.contains("draft") || key.contains("cache") || key.contains("panel") {
                remove.push(key);
            }
        }
    }
    for key in remove {
        let _ = storage.remove_item(&key);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn clear_local_caches() {}
