use crate::api_base::poc_api_base;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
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

/// 分享中心标签：link=链接与权限 / members=成员 / insights=访问洞察 / activity=活动 / api=云端 API。
/// 未知或缺失 tab 回落 link（拓扑 §3.6）。
#[derive(Clone, Copy, PartialEq, Eq)]
enum ShareTab {
    Link,
    Members,
    Insights,
    Activity,
    Api,
}

fn parse_share_tab(raw: Option<&str>) -> ShareTab {
    match raw {
        Some("members") => ShareTab::Members,
        Some("insights") => ShareTab::Insights,
        Some("activity") => ShareTab::Activity,
        Some("api") => ShareTab::Api,
        _ => ShareTab::Link,
    }
}

#[component]
pub fn WorkspaceSharePage() -> impl IntoView {
    let i18n = crate::i18n::use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let params = use_params::<ShareParams>();
    let query = leptos_router::hooks::use_query_map();
    let navigate = leptos_router::hooks::use_navigate();
    let workspace_id = Signal::derive(move || {
        params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.workspace_id.clone())
            .unwrap_or_default()
    });
    let active_tab = Signal::derive(move || {
        parse_share_tab(query.read().get("tab").as_deref())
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
    let members_loading = RwSignal::new(false);
    let members_started = RwSignal::new(false);
    let analytics = RwSignal::new(None::<ShareAnalyticsResponse>);
    let analytics_error = RwSignal::new(None::<String>);
    let analytics_loading = RwSignal::new(false);
    let analytics_started = RwSignal::new(false);
    let logs = RwSignal::new(None::<Vec<AccessLogEntry>>);
    let logs_error = RwSignal::new(false);
    let logs_loading = RwSignal::new(false);
    let logs_started = RwSignal::new(false);

    let validity = RwSignal::new(Validity::D30);
    let validity_touched = RwSignal::new(false);
    let pending_validity = RwSignal::new(None::<Validity>);
    // 访客问答意图：access_level 第三档 public=匿名可问；主开关重开时按它恢复。
    let guest_qa = RwSignal::new(false);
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
    let members_retry = RwSignal::new(0_u64);
    let analytics_retry = RwSignal::new(0_u64);
    let logs_retry = RwSignal::new(0_u64);

    let wid_signal = workspace_id;
    // 分享设置挂载即取（link 标签的开关/链接/状态徽标都依赖它）。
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
            if tok.is_empty() {
                settings_error.set(Some(i18n.t("shareCenter.loginRequired")));
            }
            return;
        }
        settings_loading.set(true);
        settings_error.set(None);
        let wid2 = wid.clone();
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .get_share_settings(&wid2)
                .await;
            if wid_signal.try_get_untracked().as_deref() != Some(wid2.as_str()) { return; }
            match result {
                Ok(s) => settings.set(Some(s)),
                Err(err) => settings_error.set(Some(crate::errors::describe_transport(&err))),
            }
            settings_loading.set(false);
        });
    });

    // 成员/洞察/活动数据按标签首次激活懒加载；已加载数据切回不重取。
    Effect::new(move |_| {
        let _ = members_retry.get();
        if active_tab.get() != ShareTab::Members || members_started.get() {
            return;
        }
        let wid = wid_signal.get();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() {
            members_started.set(true);
            return;
        }
        members_started.set(true);
        members_loading.set(true);
        members_error.set(false);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .list_members(&wid)
                .await;
            match result {
                Ok(resp) => members.set(Some(resp.members)),
                Err(_) => members_error.set(true),
            }
            members_loading.set(false);
        });
    });

    Effect::new(move |_| {
        let _ = analytics_retry.get();
        if active_tab.get() != ShareTab::Insights || analytics_started.get() {
            return;
        }
        let wid = wid_signal.get();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() {
            analytics_started.set(true);
            return;
        }
        analytics_started.set(true);
        analytics_loading.set(true);
        analytics_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .get_share_analytics(&wid)
                .await;
            match result {
                Ok(resp) => analytics.set(Some(resp)),
                Err(err) => analytics_error.set(Some(crate::errors::describe_transport(&err))),
            }
            analytics_loading.set(false);
        });
    });

    Effect::new(move |_| {
        let _ = logs_retry.get();
        if active_tab.get() != ShareTab::Activity || logs_started.get() {
            return;
        }
        let wid = wid_signal.get();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() {
            logs_started.set(true);
            return;
        }
        logs_started.set(true);
        logs_loading.set(true);
        logs_error.set(false);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .get_share_access_logs(&wid)
                .await;
            match result {
                Ok(resp) => logs.set(Some(resp.logs)),
                Err(_) => logs_error.set(true),
            }
            logs_loading.set(false);
        });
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

    // 服务端档位回填意图（refresh 与挂载加载都走这里同步）；private 不回写，
    // 否则分享关→开会丢掉用户此前的访客问答选择。
    Effect::new(move |_| {
        if let Some(s) = settings.get() {
            match s.access_level.as_str() {
                "public" => guest_qa.set(true),
                "link" => guest_qa.set(false),
                _ => {}
            }
        }
    });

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
        let visibility = if guest_qa.get_untracked() { "public" } else { "link" };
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
                        .update_share_settings(&wid, "private", false, None)
                        .await?;
                } else {
                    client
                        .create_share(&wid, validity_choice.days().map(iso_plus_days).as_deref())
                        .await?;
                    client.update_share_settings(&wid, visibility, false, None).await?;
                }
                Ok::<(), web_sdk::TransportError>(())
            };
            match run.await {
                Ok(()) => refresh_settings(wid),
                Err(err) => action_error.set(Some(crate::errors::describe_transport(&err))),
            }
            busy.set(false);
        });
    };

    // 重新生成链接：撤销旧 token 并按当前有效期档位重建。
    let regenerate_link = move || {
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
        let visibility = if guest_qa.get_untracked() { "public" } else { "link" };
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let run = async {
                if !current_token_value.is_empty() {
                    client.revoke_share(&wid, &current_token_value).await?;
                }
                client
                    .create_share(&wid, validity_choice.days().map(iso_plus_days).as_deref())
                    .await?;
                client.update_share_settings(&wid, visibility, false, None).await
            };
            match run.await {
                Ok(_) => {
                    action_msg.set(Some(crate::i18n::t_now("shareCenter.regenerateSuccess")));
                    refresh_settings(wid);
                }
                Err(err) => action_error.set(Some(crate::errors::describe_transport(&err))),
            }
            busy.set(false);
        });
    };

    // 访客问答开关：access_level 第三档——link=登录访客可问，public=匿名可问。
    let on_guest_qa = move |enabled: bool| {
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        action_error.set(None);
        action_msg.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let level = if enabled { "public" } else { "link" };
            match client.update_share_settings(&wid, level, false, None).await {
                Ok(_) => {
                    guest_qa.set(enabled);
                    action_msg.set(Some(crate::i18n::t_now("shareCenter.guestQaSaved")));
                    refresh_settings(wid);
                }
                Err(err) => action_error.set(Some(crate::errors::describe_transport(&err))),
            }
            busy.set(false);
        });
    };

    // 匿名访客每日问题上限（0=不限）；access_level 维持现状不动。
    let on_guest_cap = move |raw: String| {
        let wid = wid_signal.get_untracked();
        let tok = current_token();
        let Some(cap) = raw.trim().parse::<i32>().ok().filter(|v| *v >= 0) else {
            action_error.set(Some(i18n.t("shareCenter.guestQaCapInvalid")));
            return;
        };
        if wid.is_empty() || tok.is_empty() || busy.get_untracked() {
            return;
        }
        busy.set(true);
        action_error.set(None);
        action_msg.set(None);
        let level = settings
            .get_untracked()
            .map(|s| s.access_level)
            .unwrap_or_else(|| "public".to_string());
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client
                .update_share_settings(&wid, &level, false, Some(cap))
                .await
            {
                Ok(_) => {
                    action_msg.set(Some(crate::i18n::t_now("shareCenter.guestQaSaved")));
                    refresh_settings(wid);
                }
                Err(err) => action_error.set(Some(crate::errors::describe_transport(&err))),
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
                Err(err) => invite_error.set(Some(crate::errors::describe_transport(&err))),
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
                Err(err) => action_error.set(Some(crate::errors::describe_transport(&err))),
            }
            busy.set(false);
        });
    };

    let members_section = move || {
        if !members_started.get() || members_loading.get() {
            return view! { <p role="status">{move || i18n.t("shareCenter.loading")}</p> }.into_any();
        }
        if members_error.get() {
            return view! {
                <p role="alert" class="chat-error">{move || i18n.t("shareCenter.membersLoadError")}</p>
                <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| { members_started.set(false); members_retry.update(|n| *n += 1) })>{move || i18n.t("common.retry")}</CosButton>
            }
            .into_any();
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

    let tab_items = move || {
        let wid = workspace_id.get();
        [
            ("link", "shareCenter.tabs.link", ShareTab::Link),
            ("members", "shareCenter.tabs.members", ShareTab::Members),
            ("insights", "shareCenter.tabs.insights", ShareTab::Insights),
            ("activity", "shareCenter.tabs.activity", ShareTab::Activity),
            ("api", "shareCenter.tabs.api", ShareTab::Api),
        ]
        .into_iter()
        .map(|(slug, key, tab)| {
            let href = format!("/dashboard/{wid}/share?tab={slug}");
            let selected = active_tab.get() == tab;
            view! {
                <a
                    class=if selected { "share-tab-link is-active" } else { "share-tab-link" }
                    data-testid=format!("share-tab-{slug}")
                    aria-current=if selected { "page" } else { "false" }
                    href=href
                >
                    {i18n.t(key)}
                </a>
            }
        })
        .collect::<Vec<_>>()
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.share")/>
        <crate::components::shell::AppShell
            title=Signal::derive(move || i18n.t("shareCenter.pageTitle"))
            sidebar=Box::new(move || view! { <crate::components::share::ShareRail current_workspace_id=workspace_id/> }.into_any()) as leptos::prelude::Children
        >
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

            <nav class="share-tabs" aria-label=move || i18n.t("shareCenter.tabsLabel")>
                {tab_items}
            </nav>
            // 窄屏以下拉替代横向标签。
            <select class="share-tab-select" aria-label=move || i18n.t("shareCenter.tabsLabel")
                prop:value=move || match active_tab.get() {
                    ShareTab::Members => "members".to_string(),
                    ShareTab::Insights => "insights".to_string(),
                    ShareTab::Activity => "activity".to_string(),
                    ShareTab::Api => "api".to_string(),
                    ShareTab::Link => "link".to_string(),
                }
                on:change=move |ev| {
                    let slug = event_target_value(&ev);
                    let wid = workspace_id.get_untracked();
                    navigate(&format!("/dashboard/{wid}/share?tab={slug}"), Default::default());
                }>
                <option value="link">{move || i18n.t("shareCenter.tabs.link")}</option>
                <option value="members">{move || i18n.t("shareCenter.tabs.members")}</option>
                <option value="insights">{move || i18n.t("shareCenter.tabs.insights")}</option>
                <option value="activity">{move || i18n.t("shareCenter.tabs.activity")}</option>
                <option value="api">{move || i18n.t("shareCenter.tabs.api")}</option>
            </select>

            <main class="settings-content">
                <p role="alert" data-testid="share-action-error" hidden=move || action_error.get().is_none()>{move || action_error.get()}</p>
                <p role="status" class="share-action-msg" hidden=move || action_msg.get().is_none()>{move || action_msg.get()}</p>

                <Show when=move || active_tab.get() == ShareTab::Link>
                <section class="settings-panel" data-testid="share-active-box">
                    <p role="status" hidden=move || !settings_loading.get()>{move || i18n.t("common.loading")}</p>
                    <div hidden=move || settings_error.get().is_none()>
                        <p role="alert" data-testid="share-error">{move || settings_error.get()}</p>
                        <Show when=move || token.get().is_empty()>
                            <a href="/login?next=/chat" class="dashboard-chat-link" data-testid="share-login-required">{move || i18n.t("share.signIn")}</a>
                        </Show>
                        <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| retry.update(|n| *n += 1))>{move || i18n.t("common.retry")}</CosButton>
                    </div>
                    <Show when=move || !settings_loading.get() && settings_error.get().is_none()>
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
                            aria-label=move || i18n.t("shareCenter.shareSwitchLabel")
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
                                let next = match event_target_value(&ev).as_str() {
                                    "7d" => Validity::D7,
                                    "90d" => Validity::D90,
                                    "never" => Validity::Never,
                                    _ => Validity::D30,
                                };
                                if share_active.get_untracked() {
                                    pending_validity.set(Some(next));
                                } else {
                                    validity_touched.set(true);
                                    validity.set(next);
                                }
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

                    <div class="share-guest-qa">
                        <label class="share-guest-qa-row">
                            <input type="checkbox" data-testid="share-guest-qa"
                                prop:checked=move || settings.get().map(|s| s.access_level == "public").unwrap_or(false)
                                disabled=move || busy.get() || !share_active.get()
                                on:change=move |ev| on_guest_qa(event_target_checked(&ev))/>
                            <span>{move || i18n.t("shareCenter.guestQaLabel")}</span>
                        </label>
                        <p class="settings-field-hint">{move || i18n.t("shareCenter.guestQaHint")}</p>
                        <Show when=move || settings.get().map(|s| s.access_level == "public").unwrap_or(false) && share_active.get()>
                            <div class="share-guest-qa-row">
                                <label class="settings-field-label" for="share-guest-cap">{move || i18n.t("shareCenter.guestQaCapLabel")}</label>
                                <input id="share-guest-cap" type="number" min="0" class="share-input share-guest-cap-input" data-testid="share-guest-cap"
                                    prop:value=move || settings.get().map(|s| s.anon_question_limit.to_string()).unwrap_or_default()
                                    disabled=move || busy.get()
                                    on:change=move |ev| on_guest_cap(event_target_value(&ev))/>
                            </div>
                        </Show>
                    </div>

                    <div class="share-action-row">
                        <CosButton kind=CosButtonKind::Primary test_id="copy-share-btn" disabled=move || !share_active.get() on_click=Callback::new(on_copy)>
                            {move || i18n.t(if copied.get() { "share.copied" } else { "shareCenter.copyLinkAction" })}
                        </CosButton>
                        <CosButton test_id="open-share-btn" disabled=move || !share_active.get() on_click=Callback::new(on_open_share)>
                            {move || i18n.t("shareCenter.openShareAction")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Danger test_id="update-share-btn"
                            disabled=move || busy.get() || settings_loading.get() || settings.get().map(|s| s.share_token.is_empty()).unwrap_or(true)
                            on_click=Callback::new(move |_| regenerate_link())>
                            {move || i18n.t(if busy.get() { "shareCenter.saving" } else { "shareCenter.updateShareAction" })}
                        </CosButton>
                    </div>
                    </Show>
                </section>
                </Show>

                <Show when=move || active_tab.get() == ShareTab::Members>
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
                </Show>

                <Show when=move || active_tab.get() == ShareTab::Insights>
                <section class="settings-panel" data-testid="share-insights-section">
                    <h2>{move || i18n.t("shareCenter.overviewSectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.overviewSectionSubtitle")}</p>
                    {move || analytics_error.get().map(|err| view! {
                        <p role="alert" class="chat-error">{err}</p>
                        <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| { analytics_started.set(false); analytics_retry.update(|n| *n += 1) })>{move || i18n.t("common.retry")}</CosButton>
                    })}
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
                        if !analytics_started.get() || analytics_loading.get() {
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
                </Show>

                <Show when=move || active_tab.get() == ShareTab::Activity>
                <section class="settings-panel" data-testid="share-activity-section">
                    <h2>{move || i18n.t("shareCenter.activitySectionTitle")}</h2>
                    <p class="settings-panel-desc">{move || i18n.t("shareCenter.activitySectionSubtitle")}</p>
                    {move || {
                        if !logs_started.get() || logs_loading.get() {
                            return view! { <p role="status">{move || i18n.t("shareCenter.accessLogsLoading")}</p> }.into_any();
                        }
                        if logs_error.get() {
                            return view! {
                                <p role="alert" class="chat-error">{move || i18n.t("shareCenter.accessLogsLoadError")}</p>
                                <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| { logs_started.set(false); logs_retry.update(|n| *n += 1) })>{move || i18n.t("common.retry")}</CosButton>
                            }
                            .into_any();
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
                </Show>

                <Show when=move || active_tab.get() == ShareTab::Api>
                    <crate::components::share::api_access_panel::ApiAccessPanel workspace_id=workspace_id/>
                </Show>
            </main>
        </div>
        </crate::components::shell::AppShell>

        <crate::components::ui::AppDialog
            open=Signal::derive(move || pending_validity.get().is_some())
            title_key="shareCenter.validityConfirmTitle"
            test_id="share-validity-confirm"
            on_close=Callback::new(move |_| pending_validity.set(None))
        >
            <p class="settings-panel-desc">{move || i18n.t("shareCenter.validityConfirmBody")}</p>
            <div class="share-action-row">
                <CosButton kind=CosButtonKind::Primary test_id="confirm-validity-btn"
                    on_click=Callback::new(move |_| {
                        if let Some(v) = pending_validity.get_untracked() {
                            validity_touched.set(true);
                            validity.set(v);
                        }
                        pending_validity.set(None);
                        regenerate_link();
                    })>
                    {move || i18n.t("shareCenter.validityConfirmAction")}
                </CosButton>
                <CosButton test_id="cancel-validity-btn" on_click=Callback::new(move |_| pending_validity.set(None))>
                    {move || i18n.t("commonCancel")}
                </CosButton>
            </div>
        </crate::components::ui::AppDialog>
    }
}

#[component]
pub fn WorkspaceShareLogsPage() -> impl IntoView {
    redirect_to_share_center(ShareTab::Activity)
}

#[component]
pub fn WorkspaceShareAnalyticsPage() -> impl IntoView {
    redirect_to_share_center(ShareTab::Insights)
}

/// `/share/analytics` 与 `/share/access-logs` 是旧链：重定向到分享中心对应标签。
fn redirect_to_share_center(tab: ShareTab) -> impl IntoView {
    let params = use_params::<ShareParams>();
    let navigate = leptos_router::hooks::use_navigate();
    let slug = match tab {
        ShareTab::Activity => "activity",
        ShareTab::Insights => "insights",
        ShareTab::Members => "members",
        ShareTab::Api => "api",
        ShareTab::Link => "link",
    };
    Effect::new(move |_| {
        let wid = params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.workspace_id.clone())
            .unwrap_or_default();
        if !wid.is_empty() {
            navigate(&format!("/dashboard/{wid}/share?tab={slug}"), Default::default());
        }
    });
    view! { <p role="status">{move || crate::i18n::t_now("common.loading")}</p> }
}
