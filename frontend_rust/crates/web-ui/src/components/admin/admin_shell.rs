use crate::api_base::poc_api_base;
use crate::components::ui::{CosButton, CosButtonSize};
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;
use web_sdk::{BrowserRestClient, TransportError};

/// 管理后台子导航：第三段是 i18n catalog key（不再是字面文案）。
pub const ADMIN_NAV_ITEMS: &[(&str, &str, &str)] = &[
    ("overview", "/admin", "admin.nav.overview"),
    ("accounts", "/admin/accounts", "admin.nav.accounts"),
    ("users", "/admin/users", "admin.nav.users"),
    ("usage", "/admin/usage", "admin.nav.usage"),
    ("billing", "/admin/billing", "admin.nav.billing"),
    ("health", "/admin/health", "admin.nav.health"),
    ("rag-health", "/admin/rag-health", "admin.nav.ragHealth"),
    ("workers", "/admin/system/workers", "admin.nav.workers"),
    ("degradation", "/admin/system/degradation", "admin.nav.degradation"),
    ("broadcast", "/admin/broadcast", "admin.nav.broadcast"),
    ("feedback", "/admin/feedback", "admin.nav.feedback"),
    ("audit-logs", "/admin/audit-logs", "admin.nav.auditLogs"),
    ("feature-flags", "/admin/feature-flags", "admin.nav.featureFlags"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminGateState {
    Loading,
    Ready,
    LoginRequired,
    Forbidden,
}

/// 每个管理页面共享的门禁与错误状态；页面自身创建并 provide，AdminShell 集中渲染。
#[derive(Clone, Copy)]
pub struct AdminPageState {
    pub gate: RwSignal<AdminGateState>,
    pub error: RwSignal<Option<String>>,
    /// 页面 Effect 订阅它即可支持错误态重试。
    pub refresh: RwSignal<u32>,
}

impl AdminPageState {
    pub fn new() -> Self {
        Self {
            gate: RwSignal::new(AdminGateState::Loading),
            error: RwSignal::new(None),
            refresh: RwSignal::new(0),
        }
    }

    pub fn set_loading(&self) {
        self.gate.set(AdminGateState::Loading);
        self.error.set(None);
    }

    pub fn set_ready(&self) {
        self.gate.set(AdminGateState::Ready);
        self.error.set(None);
    }

    pub fn set_error(&self, message: impl Into<String>) {
        self.gate.set(AdminGateState::Ready);
        self.error.set(Some(message.into()));
    }

    /// 401 → 登录跳转；403 → 无权访问面板；其余 → 页面内错误提示。
    pub fn report_error(&self, err: &TransportError) {
        match err {
            TransportError::Unauthorized => self.gate.set(AdminGateState::LoginRequired),
            TransportError::Forbidden(_) => self.gate.set(AdminGateState::Forbidden),
            other => self.set_error(crate::i18n::tf_now("admin.loadFailedDetail", &[("error", &other.to_string())])),
        }
    }
}

pub fn resolve_admin_token(token: &RwSignal<String>) -> String {
    let tok = token.get_untracked();
    if !tok.is_empty() {
        return tok;
    }
    web_sdk::read_browser_auth()
        .map(|auth| {
            token.set(auth.token.clone());
            auth.token
        })
        .unwrap_or_default()
}

pub fn admin_client(token: &str) -> BrowserRestClient {
    BrowserRestClient::new(&poc_api_base(), Some(token.to_string()))
}

fn admin_path_is_active(pathname: &str, href: &str) -> bool {
    if href == "/admin" {
        pathname == href
    } else {
        pathname == href || pathname.starts_with(&format!("{href}/"))
    }
}

#[component]
pub fn AdminShell(
    /// i18n catalog key（非字面文案）。
    title: &'static str,
    test_id: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let i18n = crate::i18n::use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let navigate = use_navigate();
    let location = use_location();
    let pathname = location.pathname;
    let state = expect_context::<AdminPageState>();

    let shell_state = state.clone();
    Effect::new(move |_| {
        let mut tok = token.get();
        if tok.is_empty() {
            if let Some(auth) = web_sdk::read_browser_auth() {
                tok = auth.token.clone();
                token.set(auth.token);
            }
        }
        if tok.is_empty() {
            shell_state.gate.set(AdminGateState::LoginRequired);
        }
    });

    let redirect_state = state.clone();
    Effect::new(move |_| {
        if redirect_state.gate.get() == AdminGateState::LoginRequired {
            let next = pathname.get_untracked();
            navigate(&format!("/login?next={next}"), NavigateOptions::default());
        }
    });

    let login_href = Signal::derive(move || format!("/login?next={}", pathname.get()));

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.admin")/>
        <crate::components::shell::AppShell title=Signal::derive(move || i18n.t(title))>
        <div class="admin-shell" data-testid=test_id>
            <header class="admin-header">
                <div class="admin-header-left">
                    <a href="/chat" class="admin-back-link">{move || i18n.t("admin.backToDashboard")}</a>
                    <h1 class="admin-title">{move || i18n.t(title)}</h1>
                </div>
            </header>

            <nav class="admin-nav" aria-label=move || i18n.t("admin.navLabel")>
                {ADMIN_NAV_ITEMS
                    .iter()
                    .map(|(id, href, label)| {
                        let href = *href;
                        view! {
                            <a
                                href=href
                                class=move || {
                                    if admin_path_is_active(&pathname.get(), href) {
                                        "admin-nav-item is-active"
                                    } else {
                                        "admin-nav-item"
                                    }
                                }
                                aria-current=move || admin_path_is_active(&pathname.get(), href).then_some("page")
                                data-testid=format!("admin-nav-{id}")
                            >
                                {move || i18n.t(*label)}
                            </a>
                        }
                    })
                    .collect_view()}
            </nav>

            <main class="admin-content">
                {move || {
                    state.error.get().map(|msg| {
                        view! { <div class="admin-error" data-testid="admin-error"><p role="alert">{msg}</p>
                            <CosButton size=CosButtonSize::Sm test_id="admin-retry"
                                on_click=Callback::new(move |_| state.refresh.update(|n| *n += 1))>
                                {move || i18n.t("common.retry")}
                            </CosButton></div> }
                    })
                }}
                {move || match state.gate.get() {
                    AdminGateState::Ready => children().into_any(),
                    AdminGateState::Loading => {
                        view! {
                            <p class="admin-loading" data-testid="admin-loading">
                                {move || i18n.t("admin.gate.checking")}
                            </p>
                        }
                            .into_any()
                    }
                    AdminGateState::LoginRequired => {
                        view! {
                            <section class="admin-panel" data-testid="admin-login-required">
                                <p class="admin-empty-text">{move || i18n.t("admin.gate.loginRequired")}</p>
                                <CosButton size=CosButtonSize::Sm href=login_href test_id="admin-login-link">
                                    {move || i18n.t("admin.goLogin")}
                                </CosButton>
                            </section>
                        }
                            .into_any()
                    }
                    AdminGateState::Forbidden => {
                        view! {
                            <section
                                class="admin-panel admin-forbidden"
                                role="alert"
                                data-testid="admin-forbidden"
                            >
                                <p class="admin-empty-text">
                                    {move || i18n.t("admin.gate.forbidden")}
                                </p>
                                <CosButton size=CosButtonSize::Sm href="/chat">{move || i18n.t("admin.backToDashboard")}</CosButton>
                            </section>
                        }
                            .into_any()
                    }
                }}
            </main>
        </div>
        </crate::components::shell::AppShell>
    }
}
