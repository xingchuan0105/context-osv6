use crate::api_base::poc_api_base;
use crate::components::icons::ContextOsMark;
use crate::components::shell::{AccountMenu, NotificationBell};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::routes::dest;
use contracts::share::{AccessLogEntry, MemberRow, ShareAnalyticsResponse, ShareSettings};
use leptos::prelude::*;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;
use web_sdk::BrowserRestClient;

#[derive(Params, PartialEq, Clone, Debug)]
struct ShareParams {
    workspace_id: Option<String>,
}

/// 分享有效期档位（对齐生产前端 7d/30d/90d/never）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Validity {
    D7,
    D30,
    D90,
    Never,
}

impl Validity {
    fn days(self) -> Option<i64> {
        match self {
            Self::D7 => Some(7),
            Self::D30 => Some(30),
            Self::D90 => Some(90),
            Self::Never => None,
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn iso_millis(value: &str) -> Option<f64> {
    let parsed = js_sys::Date::parse(value);
    (!parsed.is_nan()).then_some(parsed)
}

#[cfg(not(target_arch = "wasm32"))]
fn iso_millis(_value: &str) -> Option<f64> {
    None
}

#[cfg(target_arch = "wasm32")]
fn now_millis() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
fn now_millis() -> f64 {
    0.0
}

#[cfg(target_arch = "wasm32")]
fn iso_plus_days(days: i64) -> String {
    js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
        now_millis() + days as f64 * 86_400_000.0,
    ))
    .to_iso_string()
    .as_string()
    .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn iso_plus_days(_days: i64) -> String {
    String::new()
}

#[cfg(target_arch = "wasm32")]
fn fmt_timestamp(value: &str) -> String {
    // access log 可能为 epoch 秒/毫秒或 ISO；与生产 parseAccessedAt 同规则。
    let millis = value
        .parse::<f64>()
        .ok()
        .map(|n| if n > 1_000_000_000_000.0 { n } else { n * 1000.0 })
        .or_else(|| iso_millis(value));
    match millis {
        Some(ms) => js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms))
            .to_locale_string("zh-CN", &wasm_bindgen::JsValue::UNDEFINED)
            .into(),
        None => value.to_string(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn fmt_timestamp(value: &str) -> String {
    value.to_string()
}

fn validity_for(expires_at: Option<&str>) -> Validity {
    let Some(raw) = expires_at else { return Validity::Never };
    match iso_millis(raw) {
        None => Validity::D30,
        Some(ms) => {
            let delta_days = (ms - now_millis()) / 86_400_000.0;
            if delta_days <= 10.0 {
                Validity::D7
            } else if delta_days <= 45.0 {
                Validity::D30
            } else {
                Validity::D90
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShareStatus {
    Inactive,
    Active,
    Expired,
}

fn share_status(settings: Option<&ShareSettings>) -> ShareStatus {
    let Some(settings) = settings else { return ShareStatus::Inactive };
    if settings.share_token.is_empty() || settings.access_level == "private" {
        return ShareStatus::Inactive;
    }
    if let Some(expires) = settings.expires_at.as_deref() {
        if let Some(ms) = iso_millis(expires) {
            if ms <= now_millis() {
                return ShareStatus::Expired;
            }
        }
    }
    ShareStatus::Active
}

fn share_status_key(status: ShareStatus) -> &'static str {
    match status {
        ShareStatus::Inactive => "shareCenter.statusInactive",
        ShareStatus::Active => "shareCenter.statusActive",
        ShareStatus::Expired => "shareCenter.statusExpired",
    }
}

/// 后端 member.role 是 access_level 的小写 Debug 值（none/read/write/admin），
/// 映射到 i18n 的 viewer/editor/owner 档。
fn member_role_key(role: &str) -> &'static str {
    match role {
        "write" | "editor" => "shareCenter.memberRole.editor",
        "admin" | "owner" => "shareCenter.memberRole.owner",
        _ => "shareCenter.memberRole.viewer",
    }
}

fn member_status_key(status: &str) -> &'static str {
    match status {
        "accepted" => "shareCenter.memberStatus.accepted",
        "revoked" => "shareCenter.memberStatus.revoked",
        _ => "shareCenter.memberStatus.pending",
    }
}

fn timestamp_millis(value: &str) -> f64 {
    value
        .parse::<f64>()
        .ok()
        .map(|n| if n > 1_000_000_000_000.0 { n } else { n * 1000.0 })
        .or_else(|| iso_millis(value))
        .unwrap_or(0.0)
}

fn trend_series(analytics: &ShareAnalyticsResponse, days: i64) -> Vec<(String, i64)> {
    let mut series = Vec::new();
    #[cfg(target_arch = "wasm32")]
    {
        let today = js_sys::Date::new_0();
        today.set_utc_hours(0);
        today.set_utc_minutes(0);
        today.set_utc_seconds(0);
        today.set_utc_milliseconds(0);
        for offset in (0..days).rev() {
            let day = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
                today.get_time() - offset as f64 * 86_400_000.0,
            ));
            let key = day.to_iso_string().as_string().unwrap_or_default();
            let key = key.get(..10).unwrap_or(&key).to_string();
            series.push((key.clone(), analytics.views_by_day.get(&key).copied().unwrap_or(0)));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = analytics;
        let _ = days;
        let _ = &mut series;
    }
    series
}

#[component]
pub fn WorkspaceSharePage() -> impl IntoView {
    let i18n = crate::i18n::use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let params = use_params::<ShareParams>();
    let workspace_id = Signal::derive(move || {
        params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.workspace_id.clone())
            .unwrap_or_default()
    });
    let current_token = move || {
        let ctx = token.get_untracked();
        if ctx.is_empty() {
            web_sdk::read_browser_auth().map(|a| a.token).unwrap_or_default()
        } else {
            ctx
        }
    };

    let settings = RwSignal::new(None::<ShareSettings>);
    let settings_error = RwSignal::new(None::<String>);
    let settings_loading = RwSignal::new(true);
    let members = RwSignal::new(None::<Vec<MemberRow>>);
    let members_error = RwSignal::new(false);
    let members_loading = RwSignal::new(true);
    let analytics = RwSignal::new(None::<ShareAnalyticsResponse>);
    let analytics_error = RwSignal::new(None::<String>);
    let analytics_loading = RwSignal::new(true);
    let logs = RwSignal::new(None::<Vec<AccessLogEntry>>);
    let logs_error = RwSignal::new(false);
    let logs_loading = RwSignal::new(true);

    let validity = RwSignal::new(Validity::D30);
    let validity_touched = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let copied = RwSignal::new(false);
    let action_error = RwSignal::new(None::<String>);
    let action_msg = RwSignal::new(None::<String>);
    let invite_email = RwSignal::new(String::new());
    let invite_role = RwSignal::new("viewer".to_string());
    let invite_error = RwSignal::new(None::<String>);
    let pending_remove = RwSignal::new(None::<String>);
    let trend_days = RwSignal::new(7_i64);
    let origin = RwSignal::new(String::new());
    let retry = RwSignal::new(0_u64);

    let wid_signal = workspace_id;
    Effect::new(move |_| {
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            if let Ok(value) = window.location().origin() {
                origin.set(value);
            }
        }
        let _ = retry.get();
        let wid = wid_signal.get();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() {
            settings_loading.set(false);
            members_loading.set(false);
            analytics_loading.set(false);
            logs_loading.set(false);
            if tok.is_empty() {
                settings_error.set(Some(i18n.t("shareCenter.loginRequired")));
            }
            return;
        }
        let base = poc_api_base();
        settings_loading.set(true);
        settings_error.set(None);
        members_loading.set(true);
        members_error.set(false);
        analytics_loading.set(true);
        analytics_error.set(None);
        logs_loading.set(true);
        logs_error.set(false);
        let wid2 = wid.clone();
        {
            let tok = tok.clone();
            let base = base.clone();
            leptos::task::spawn_local(async move {
                let result = BrowserRestClient::new(&base, Some(tok))
                    .get_share_settings(&wid2)
                    .await;
                if wid_signal.try_get_untracked().as_deref() != Some(wid2.as_str()) { return; }
                match result {
                    Ok(s) => settings.set(Some(s)),
                    Err(err) => settings_error.set(Some(err.to_string())),
                }
                settings_loading.set(false);
            });
        }
        {
            let tok = tok.clone();
            let base = base.clone();
            let wid = wid.clone();
            leptos::task::spawn_local(async move {
                let result = BrowserRestClient::new(&base, Some(tok))
                    .list_members(&wid)
                    .await;
                match result {
                    Ok(resp) => members.set(Some(resp.members)),
                    Err(_) => members_error.set(true),
                }
                members_loading.set(false);
            });
        }
        {
            let tok = tok.clone();
            let base = base.clone();
            let wid = wid.clone();
            leptos::task::spawn_local(async move {
                let result = BrowserRestClient::new(&base, Some(tok))
                    .get_share_analytics(&wid)
                    .await;
                match result {
                    Ok(resp) => analytics.set(Some(resp)),
                    Err(err) => analytics_error.set(Some(err.to_string())),
                }
                analytics_loading.set(false);
            });
        }
        {
            let wid = wid.clone();
            leptos::task::spawn_local(async move {
                let result = BrowserRestClient::new(&base, Some(tok))
                    .get_share_access_logs(&wid)
                    .await;
                match result {
                    Ok(resp) => logs.set(Some(resp.logs)),
                    Err(_) => logs_error.set(true),
                }
                logs_loading.set(false);
            });
        }
    });

    // 服务端有效期回填档位草稿（仅当用户未手动改过）。
    Effect::new(move |_| {
        if let Some(s) = settings.get() {
            if !validity_touched.get_untracked() {
                validity.set(validity_for(s.expires_at.as_deref()));
            }
        }
    });

    let share_url = Signal::derive(move || {
        settings
            .get()
            .map(|s| s.share_token)
            .filter(|t| !t.is_empty())
            .map(|t| format!("{}/shared/kb/{t}", origin.get()))
            .unwrap_or_default()
    });
    let status = Signal::derive(move || share_status(settings.get().as_ref()));
    let share_active = Signal::derive(move || status.get() == ShareStatus::Active);

    let refresh_settings = move |wid: String| {
        let tok = current_token();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            if let Ok(s) = client.get_share_settings(&wid).await {
                settings.set(Some(s));
            }
        });
    };

    let on_toggle = move |_| {
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        action_error.set(None);
        action_msg.set(None);
        let was_active = share_active.get_untracked();
        let current_token_value = settings.get_untracked().map(|s| s.share_token).unwrap_or_default();
        let validity_choice = validity.get_untracked();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let run = async {
                if !current_token_value.is_empty() {
                    client.revoke_share(&wid, &current_token_value).await?;
                }
                if was_active {
                    client
                        .update_share_settings(&wid, "private", false)
                        .await?;
                } else {
                    client
                        .create_share(&wid, validity_choice.days().map(iso_plus_days).as_deref())
                        .await?;
                    client.update_share_settings(&wid, "link", false).await?;
                }
                Ok::<(), web_sdk::TransportError>(())
            };
            match run.await {
                Ok(()) => refresh_settings(wid),
                Err(err) => action_error.set(Some(err.to_string())),
            }
            busy.set(false);
        });
    };

    let on_refresh_link = move |_| {
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        action_error.set(None);
        action_msg.set(None);
        let current_token_value = settings.get_untracked().map(|s| s.share_token).unwrap_or_default();
        let validity_choice = validity.get_untracked();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let run = async {
                if !current_token_value.is_empty() {
                    client.revoke_share(&wid, &current_token_value).await?;
                }
                client
                    .create_share(&wid, validity_choice.days().map(iso_plus_days).as_deref())
                    .await?;
                client.update_share_settings(&wid, "link", false).await
            };
            match run.await {
                Ok(_) => {
                    action_msg.set(Some(crate::i18n::t_now("shareCenter.updateShareSuccess")));
                    refresh_settings(wid);
                }
                Err(err) => action_error.set(Some(err.to_string())),
            }
            busy.set(false);
        });
    };

    let on_copy = move |_| {
        let link = share_url.get_untracked();
        if link.is_empty() {
            return;
        }
        copied.set(false);
        action_error.set(None);
        action_msg.set(None);
        #[cfg(target_arch = "wasm32")]
        if let Some(w) = web_sys::window() {
            let promise = w.navigator().clipboard().write_text(&link);
            leptos::task::spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(promise).await {
                    Ok(_) => {
                        copied.set(true);
                        action_msg.set(Some(crate::i18n::t_now("shareCenter.copyLinkSuccess")));
                    }
                    Err(_) => action_error.set(Some(crate::i18n::t_now("shareCenter.copyLinkError"))),
                }
            });
        }
    };

    let on_open_share = move |_| {
        let link = share_url.get_untracked();
        #[cfg(target_arch = "wasm32")]
        if !link.is_empty() {
            if let Some(w) = web_sys::window() {
                let _ = w.open_with_url_and_target(&link, "_blank");
            }
        }
        let _ = link;
    };

    let on_invite = move |_| {
        let email = invite_email.get().trim().to_string();
        invite_error.set(None);
        if email.is_empty() {
            invite_error.set(Some(i18n.t("shareCenter.inviteEmailRequired")));
            return;
        }
        if !email.contains('@') {
            invite_error.set(Some(i18n.t("shareCenter.inviteEmailInvalid")));
            return;
        }
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        let role = invite_role.get();
        busy.set(true);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.invite_member(&wid, &email, &role).await {
                Ok(()) => {
                    invite_email.set(String::new());
                    if let Ok(resp) = client.list_members(&wid).await {
                        members.set(Some(resp.members));
                    }
                }
                Err(err) => invite_error.set(Some(err.to_string())),
            }
            busy.set(false);
        });
    };

    let on_remove_member = move |member_id: String| {
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        busy.set(true);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.remove_member(&wid, &member_id).await {
                Ok(()) => {
                    pending_remove.set(None);
                    if let Ok(resp) = client.list_members(&wid).await {
                        members.set(Some(resp.members));
                    }
                }
                Err(err) => action_error.set(Some(err.to_string())),
            }
            busy.set(false);
        });
    };

    let members_section = move || {
        if members_loading.get() {
            return view! { <p role="status">{move || i18n.t("shareCenter.loading")}</p> }.into_any();
        }
        if members_error.get() {
            return view! { <p role="alert" class="chat-error">{move || i18n.t("shareCenter.membersLoadError")}</p> }.into_any();
        }
        match members.get() {
            None => view! { <p role="status">{move || i18n.t("shareCenter.loading")}</p> }.into_any(),
            Some(list) if list.is_empty() => view! {
                <div class="share-empty-block">
                    <strong>{move || i18n.t("shareCenter.membersEmptyTitle")}</strong>
                    <p>{move || i18n.t("shareCenter.membersEmptyBody")}</p>
                </div>
            }
            .into_any(),
            Some(list) => view! {
                <ul class="share-member-list">
                    {list.into_iter().map(|member| {
                        // StoredValue 是 Copy：嵌套 move 闭包不会把 String 移出外层 Fn。
                        let mid = StoredValue::new_local(member.member_id.clone());
                        let name = if member.email.trim().is_empty() { member.user_id.clone() } else { member.email.clone() };
                        view! {
                            <li class="share-member-item" data-testid="share-member-item">
                                <div class="share-member-meta">
                                    <strong>{name}</strong>
                                    <span class="share-member-sub">
                                        {i18n.t(member_role_key(&member.role))}
                                        {" · "}
                                        {i18n.t(member_status_key(&member.status))}
                                    </span>
                                    <span class="share-member-sub">
                                        {i18n.tf("shareCenter.memberInvitedAt", &[("value", fmt_timestamp(&member.invited_at).as_str())])}
                                    </span>
                                </div>
                                <Show when=move || pending_remove.get().as_deref() == Some(mid.get_value().as_str())>
                                    <span class="share-member-confirm" data-testid="share-member-confirm">
                                        <CosButton kind=CosButtonKind::Danger size=CosButtonSize::Sm test_id="confirm-remove-btn"
                                            disabled=move || busy.get()
                                            on_click=Callback::new(move |_| on_remove_member(mid.get_value()))>
                                            {move || i18n.t("shareCenter.confirmRemoveAction")}
                                        </CosButton>
                                        <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| pending_remove.set(None))>
                                            {move || i18n.t("commonCancel")}
                                        </CosButton>
                                    </span>
                                </Show>
                                <Show when=move || pending_remove.get().as_deref() != Some(mid.get_value().as_str())>
                                    <CosButton size=CosButtonSize::Sm test_id="remove-member-btn"
                                        on_click=Callback::new(move |_| pending_remove.set(Some(mid.get_value())))>
                                        {move || i18n.t("shareCenter.removeAction")}
                                    </CosButton>
                                </Show>
                            </li>
                        }
                    }).collect::<Vec<_>>()}
                </ul>
            }
            .into_any(),
        }
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.share")/>
        <div class="share-manage-shell">
        // 独立页也要有应用顶栏（品牌+通知+账户），只是不带会话历史 rail。
        <header class="app-context-bar share-top-bar" data-testid="app-top-bar">
            <a class="app-top-bar-brand" href=dest::CHAT>
                <ContextOsMark size=20/><span class="app-top-bar-wordmark">"Context OS"</span>
            </a>
            <span class="app-context-title">{move || i18n.t("shareCenter.pageTitle")}</span>
            <div class="app-context-actions"><NotificationBell/><AccountMenu/></div>
        </header>
        <div class="settings-shell share-center" data-testid="workspace-share-page">
            <header class="settings-header">
                <div class="settings-header-left">
                    <a href=Signal::derive(move || format!("/chat/p/{}", workspace_id.get())) class="settings-back-link">
                        {move || i18n.t("shareCenter.backToWorkspace")}
                    </a>
                    <h1 class="settings-title">{move || i18n.t("shareCenter.pageTitle")}</h1>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.pageSubtitle")}</p>
                </div>
            </header>

            // 登录引导只读 token 信号：SSR 与客户端首帧一致，read_browser_auth() 直读 localStorage 会造成水合失配。
            <main class="settings-content">
                <p role="status" hidden=move || !settings_loading.get()>{move || i18n.t("common.loading")}</p>
                <div hidden=move || settings_error.get().is_none()>
                    <p role="alert" data-testid="share-error">{move || settings_error.get()}</p>
                    <Show when=move || token.get().is_empty()>
                        <a href="/login?next=/chat" data-testid="share-login-required">{move || i18n.t("share.signIn")}</a>
                    </Show>
                    <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| retry.update(|n| *n += 1))>{move || i18n.t("common.retry")}</CosButton>
                </div>
                <p role="alert" data-testid="share-action-error" hidden=move || action_error.get().is_none()>{move || action_error.get()}</p>
                <p role="status" class="share-action-msg" hidden=move || action_msg.get().is_none()>{move || action_msg.get()}</p>

                <section class="settings-panel" data-testid="share-active-box">
                    <div class="share-control-head">
                        <h2>{move || i18n.t("shareCenter.controlBarTitle")}</h2>
                        <span class="share-status-badge" data-status=move || match status.get() {
                            ShareStatus::Active => "active",
                            ShareStatus::Expired => "expired",
                            ShareStatus::Inactive => "inactive",
                        }>{move || i18n.t(share_status_key(status.get()))}</span>
                    </div>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.controlBarSubtitle")}</p>

                    <div class="share-switch-row">
                        <div class="share-switch-labels">
                            <span class="share-switch-label">{move || i18n.t("shareCenter.shareSwitchLabel")}</span>
                            <strong>{move || i18n.t(if share_active.get() { "shareCenter.statusActive" } else { "shareCenter.statusInactive" })}</strong>
                        </div>
                        <button
                            type="button"
                            role="switch"
                            class="share-switch"
                            data-testid="share-switch"
                            aria-checked=move || share_active.get().to_string()
                            disabled=move || busy.get() || settings_loading.get()
                            on:click=on_toggle
                        >
                            <span class="share-switch-thumb" aria-hidden="true"></span>
                        </button>
                    </div>

                    <div class="share-validity">
                        <label class="settings-field-label" for="share-validity">{move || i18n.t("shareCenter.validityLabel")}</label>
                        <select id="share-validity" class="share-select" data-testid="share-validity"
                            prop:value=move || match validity.get() {
                                Validity::D7 => "7d".to_string(),
                                Validity::D30 => "30d".to_string(),
                                Validity::D90 => "90d".to_string(),
                                Validity::Never => "never".to_string(),
                            }
                            on:change=move |ev| {
                                validity_touched.set(true);
                                validity.set(match event_target_value(&ev).as_str() {
                                    "7d" => Validity::D7,
                                    "90d" => Validity::D90,
                                    "never" => Validity::Never,
                                    _ => Validity::D30,
                                });
                            }
                        >
                            <option value="7d">{move || i18n.t("shareCenter.validityOption7d")}</option>
                            <option value="30d">{move || i18n.t("shareCenter.validityOption30d")}</option>
                            <option value="90d">{move || i18n.t("shareCenter.validityOption90d")}</option>
                            <option value="never">{move || i18n.t("shareCenter.validityOptionNever")}</option>
                        </select>
                        <p class="settings-field-hint">{move || i18n.t("shareCenter.validityHint")}</p>
                    </div>

                    <div class="share-url-block">
                        <span class="share-switch-label">{move || i18n.t("shareCenter.shareUrlLabel")}</span>
                        <span class="share-link-text" data-testid="share-url">
                            {move || if share_url.get().is_empty() { i18n.t("shareCenter.controlBarNoLink") } else { share_url.get() }}
                        </span>
                    </div>

                    <div class="share-action-row">
                        <CosButton test_id="copy-share-btn" disabled=move || !share_active.get() on_click=Callback::new(on_copy)>
                            {move || i18n.t(if copied.get() { "share.copied" } else { "shareCenter.copyLinkAction" })}
                        </CosButton>
                        <CosButton test_id="open-share-btn" disabled=move || !share_active.get() on_click=Callback::new(on_open_share)>
                            {move || i18n.t("shareCenter.openShareAction")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Primary test_id="update-share-btn"
                            disabled=move || busy.get() || settings_loading.get() || settings.get().map(|s| s.share_token.is_empty()).unwrap_or(true)
                            on_click=Callback::new(on_refresh_link)>
                            {move || i18n.t(if busy.get() { "shareCenter.saving" } else { "shareCenter.updateShareAction" })}
                        </CosButton>
                    </div>
                </section>

                <section class="settings-panel" data-testid="share-invite-section">
                    <h2>{move || i18n.t("shareCenter.inviteSectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.inviteSectionSubtitle")}</p>
                    <div class="share-invite-form">
                        <label class="settings-field-label" for="share-invite-email">{move || i18n.t("shareCenter.inviteEmailLabel")}</label>
                        <input id="share-invite-email" type="email" class="share-input" data-testid="invite-email-input"
                            prop:value=move || invite_email.get()
                            on:input=move |ev| invite_email.set(event_target_value(&ev))/>
                        <label class="settings-field-label" for="share-invite-role">{move || i18n.t("shareCenter.inviteRoleLabel")}</label>
                        <select id="share-invite-role" class="share-select" data-testid="invite-role-select"
                            prop:value=move || invite_role.get()
                            on:change=move |ev| invite_role.set(event_target_value(&ev))>
                            <option value="viewer">{move || i18n.t("shareCenter.inviteRole.viewer")}</option>
                            <option value="editor">{move || i18n.t("shareCenter.inviteRole.editor")}</option>
                        </select>
                        <CosButton kind=CosButtonKind::Primary test_id="invite-send-btn" disabled=move || busy.get() on_click=Callback::new(on_invite)>
                            {move || i18n.t("shareCenter.inviteAction")}
                        </CosButton>
                        <p role="alert" class="chat-error" data-testid="invite-error" hidden=move || invite_error.get().is_none()>{move || invite_error.get()}</p>
                    </div>
                    <h3 class="share-subhead">{move || i18n.t("shareCenter.membersSectionTitle")}</h3>
                    {move || members_section()}
                </section>

                <section class="settings-panel" data-testid="share-insights-section">
                    <h2>{move || i18n.t("shareCenter.overviewSectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.overviewSectionSubtitle")}</p>
                    {move || analytics_error.get().map(|err| view! { <p role="alert" class="chat-error">{err}</p> })}
                    <div class="settings-usage-cards">
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || i18n.t("shareCenter.overviewCurrentStatus")}</span>
                            <span class="settings-usage-value">{move || i18n.t(share_status_key(status.get()))}</span>
                        </div>
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || i18n.t("shareCenter.overviewTotalViews")}</span>
                            <span class="settings-usage-value" data-testid="share-total-views">
                                {move || analytics.get().map(|a| a.total_views.to_string()).unwrap_or_else(|| i18n.t("shareCenter.metricUnavailable"))}
                            </span>
                        </div>
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || i18n.t("shareCenter.overviewRecentViews")}</span>
                            <span class="settings-usage-value">
                                {move || analytics.get()
                                    .map(|a| trend_series(&a, 7).iter().map(|(_, v)| *v).sum::<i64>().to_string())
                                    .unwrap_or_else(|| i18n.t("shareCenter.metricUnavailable"))}
                            </span>
                        </div>
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || i18n.t("shareCenter.overviewActiveDays")}</span>
                            <span class="settings-usage-value">
                                {move || analytics.get()
                                    .map(|a| trend_series(&a, 30).iter().filter(|(_, v)| *v > 0).count().to_string())
                                    .unwrap_or_else(|| i18n.t("shareCenter.metricUnavailable"))}
                            </span>
                        </div>
                        <div class="settings-usage-card">
                            <span class="settings-usage-label">{move || i18n.t("shareCenter.overviewLastAccess")}</span>
                            <span class="settings-usage-value share-usage-compact">
                                {move || logs.get()
                                    .and_then(|list| list.iter()
                                        .max_by(|a, b| timestamp_millis(&a.accessed_at).total_cmp(&timestamp_millis(&b.accessed_at)))
                                        .map(|l| fmt_timestamp(&l.accessed_at)))
                                    .unwrap_or_else(|| i18n.t("shareCenter.notSet"))}
                            </span>
                        </div>
                    </div>
                </section>

                <section class="settings-panel" data-testid="share-trend-section">
                    <h2>{move || i18n.t("shareCenter.trendSectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.trendSectionSubtitle")}</p>
                    <div class="share-trend-toggle">
                        <CosButton size=CosButtonSize::Sm test_id="trend-7d" active=move || trend_days.get() == 7
                            on_click=Callback::new(move |_| trend_days.set(7))>
                            {move || i18n.t("shareCenter.trendRange7")}
                        </CosButton>
                        <CosButton size=CosButtonSize::Sm test_id="trend-30d" active=move || trend_days.get() == 30
                            on_click=Callback::new(move |_| trend_days.set(30))>
                            {move || i18n.t("shareCenter.trendRange30")}
                        </CosButton>
                    </div>
                    {move || {
                        if analytics_loading.get() {
                            return view! { <p role="status">{move || i18n.t("shareCenter.analyticsLoading")}</p> }.into_any();
                        }
                        let Some(data) = analytics.get() else {
                            return view! {
                                <div class="share-empty-block">
                                    <strong>{move || i18n.t("shareCenter.trendEmptyTitle")}</strong>
                                    <p>{move || i18n.t("shareCenter.trendEmptyBody")}</p>
                                </div>
                            }
                            .into_any();
                        };
                        let series = trend_series(&data, trend_days.get());
                        let max_views = series.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
                        if !series.iter().any(|(_, v)| *v > 0) {
                            return view! {
                                <div class="share-empty-block">
                                    <strong>{move || i18n.t("shareCenter.trendEmptyTitle")}</strong>
                                    <p>{move || i18n.t("shareCenter.trendEmptyBody")}</p>
                                </div>
                            }
                            .into_any();
                        }
                        view! {
                            <ul class="share-trend-list">
                                {series.into_iter().map(|(day, views)| {
                                    let width = if views == 0 { 0.0 } else { (views as f64 / max_views as f64 * 100.0).max(8.0) };
                                    view! {
                                        <li class="share-trend-row">
                                            <span class="share-trend-day">{day}</span>
                                            <svg class="share-trend-bar" viewBox="0 0 100 6" preserveAspectRatio="none" aria-hidden="true">
                                                <rect class="share-trend-fill" x="0" y="0" width=format!("{width}") height="6" rx="1.5"/>
                                            </svg>
                                            <strong>{views}</strong>
                                        </li>
                                    }
                                }).collect::<Vec<_>>()}
                            </ul>
                        }
                        .into_any()
                    }}
                </section>

                <section class="settings-panel" data-testid="share-activity-section">
                    <h2>{move || i18n.t("shareCenter.activitySectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.activitySectionSubtitle")}</p>
                    {move || {
                        if logs_loading.get() {
                            return view! { <p role="status">{move || i18n.t("shareCenter.accessLogsLoading")}</p> }.into_any();
                        }
                        if logs_error.get() {
                            return view! { <p role="alert" class="chat-error">{move || i18n.t("shareCenter.accessLogsLoadError")}</p> }.into_any();
                        }
                        match logs.get() {
                            Some(list) if !list.is_empty() => {
                                let mut sorted = list;
                                sorted.sort_by(|a, b| {
                                    timestamp_millis(&b.accessed_at)
                                        .total_cmp(&timestamp_millis(&a.accessed_at))
                                });
                                view! {
                                    <ul class="share-log-list" data-testid="share-activity-list">
                                        {sorted.into_iter().take(10).map(|log| {
                                            view! {
                                                <li class="share-log-item share-activity-item">
                                                    <span class="share-activity-label">{move || i18n.t("shareCenter.activityActionLabel")}</span>
                                                    <strong>{log.action}</strong>
                                                    <span class="share-activity-label">{move || i18n.t("shareCenter.activityTimeLabel")}</span>
                                                    <span>{fmt_timestamp(&log.accessed_at)}</span>
                                                </li>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </ul>
                                }
                                .into_any()
                            }
                            _ => view! {
                                <div class="share-empty-block">
                                    <strong>{move || i18n.t("shareCenter.activityEmptyTitle")}</strong>
                                    <p>{move || i18n.t("shareCenter.activityEmptyBody")}</p>
                                </div>
                            }
                            .into_any(),
                        }
                    }}
                </section>
            </main>
        </div>
        </div>
    }
}

#[component]
pub fn WorkspaceShareLogsPage() -> impl IntoView {
    redirect_to_share_center()
}

#[component]
pub fn WorkspaceShareAnalyticsPage() -> impl IntoView {
    redirect_to_share_center()
}

/// `/share/analytics` 与 `/share/access-logs` 是旧链：重定向到单页分享中心。
fn redirect_to_share_center() -> impl IntoView {
    let params = use_params::<ShareParams>();
    let navigate = leptos_router::hooks::use_navigate();
    Effect::new(move |_| {
        let wid = params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.workspace_id.clone())
            .unwrap_or_default();
        if !wid.is_empty() {
            navigate(&format!("/dashboard/{wid}/share"), Default::default());
        }
    });
    view! { <p role="status">{move || crate::i18n::t_now("common.loading")}</p> }
}
