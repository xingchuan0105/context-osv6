use crate::auth::AuthBootstrap;
use crate::components::admin::{
    AdminAccountDetailPage, AdminAccountsPage, AdminAuditLogsPage, AdminBillingPage,
    AdminBroadcastPage, AdminDegradationPage, AdminFeatureFlagsPage, AdminFeedbackPage, AdminHealthPage,
    AdminOverviewPage, AdminRagHealthPage, AdminUsagePage, AdminUsersPage, AdminWorkersPage,
};
use crate::components::auth::{
    LoginPage, RegisterPage, ResetPasswordConfirmPage, ResetPasswordRequestPage,
    ResetPasswordVerifyPage,
};
use crate::components::billing::{
    EnPricingPage, PaywallPage, UpgradeSuccessPage, ZhPricingPage,
};
use crate::components::chat::ChatCanvasModel;
use crate::components::chat::chat_page::ChatPage;
use crate::components::help::{
    EnHelpApiAccessPage, EnHelpAgentApiPage, EnHelpComparePage, EnHelpFaqPage, HelpApiAccessPage,
    HelpAgentApiPage, HelpComparePage, HelpFaqPage, HelpPage, HelpWritePage, ReleaseNotesPage,
};
use crate::components::integrations::{
    IntegrationClaudeDesktopPage, IntegrationCursorPage, IntegrationIndexPage, IntegrationMcpPage,
};
use crate::components::legal::{
    EnLegalCenterPage, EnLegalLicensesPage, EnLegalPrivacyPage, EnLegalProjectLicensePage,
    EnLegalTermsPage, EnLegalThirdPartyPage, LegalCenterPage, LegalLicensesPage, LegalPrivacyPage,
    LegalProjectLicensePage, LegalTermsPage, LegalThirdPartyPage,
};
use crate::components::marketing::{
    EnHomePage, HomePage,
};
use crate::components::settings::{SettingsPage, UsagePage};
use crate::components::share::{
    InvitePage, SharedKbPage, SharedUserPage, SharesPage, WorkspaceShareAnalyticsPage,
    WorkspaceShareLogsPage, WorkspaceSharePage,
};
use crate::components::ui::{ToastHost, provide_toaster};
use crate::i18n::{Tx, provide_i18n};
use leptos::prelude::*;
use leptos_config::LeptosOptions;
use leptos_meta::{HashedStylesheet, Html, MetaTags, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::params::Params;
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_i18n();
    // 启动即消费 ?api_base= 参数并落 localStorage——懒读的话，入口页若不发
    // 请求就永远不持久化，跳转后 api_base 丢失、请求回落同源 404。
    let _ = crate::api_base::poc_api_base();
    provide_context(RwSignal::new(ChatCanvasModel::new()));
    provide_context(crate::components::chat::chat_page::SharedChatModel(RwSignal::new(ChatCanvasModel::new())));
    provide_context(RwSignal::new(String::new()));
    provide_toaster();

    view! {
        <leptos_meta::Title text="Context OS"/>
        <AuthBootstrap/>
        <ToastHost/>
        <Router>
            <Html {..} lang=move || {
                if use_location().pathname.get().starts_with("/en") { "en" } else { "zh-CN" }
            }/>
            <Routes fallback=|| {
                view! { <NotFoundPage/> }
            }>
                <Route path=path!("/") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><HomePage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/chat/:session_id?") view=move || { (|| view! { <ChatPage/> })().into_any() }/>
                <Route path=path!("/chat/p/:workspace_id/:session_id?") view=move || { (|| view! { <ChatPage/> })().into_any() }/>
                // 旧 dashboard 壳已并入 chat 侧栏；对象页（分享）保持 canonical。
                // 全局/项目分析页随 dashboard 退役（无入口），旧链重定向回 chat。
                <Route path=path!("/dashboard") view=move || view!{<DashboardRedirect/>}.into_any()/>
                <Route path=path!("/dashboard/analytics") view=move || view!{<DashboardRedirect/>}.into_any()/>
                <Route path=path!("/dashboard/:workspace_id/analyze") view=move || view!{<DashboardRedirect/>}.into_any()/>
                <Route path=path!("/dashboard/:workspace_id/share/access-logs") view=move || view!{<WorkspaceShareLogsPage/>}.into_any()/>
                <Route path=path!("/dashboard/:workspace_id/share/analytics") view=move || view!{<WorkspaceShareAnalyticsPage/>}.into_any()/>
                <Route path=path!("/dashboard/:workspace_id/share") view=move || view!{<WorkspaceSharePage/>}.into_any()/>
                <Route path=path!("/dashboard/:workspace_id") view=move || view!{<DashboardRedirect/>}.into_any()/>
                <Route path=path!("/shared/kb/:token") view=move || view!{<SharedKbPage/>}.into_any()/>
                <Route path=path!("/shared/u/:user_id") view=move || view!{<SharedUserPage/>}.into_any()/>
                <Route path=path!("/invite/:workspace_id/:member_id") view=move || view!{<InvitePage/>}.into_any()/>
                <Route path=path!("/login") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><LoginPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/register") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><RegisterPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/reset-password") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><ResetPasswordRequestPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/reset-password/verify") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><ResetPasswordVerifyPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/reset-password/confirm") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><ResetPasswordConfirmPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/settings") view=move || view!{<SettingsPage/>}.into_any()/>
                // 用量查询提升为顶层页（§3.5）；旧 /settings/usage 重定向。
                <Route path=path!("/usage") view=move || view!{<UsagePage/>}.into_any()/>
                <Route path=path!("/settings/usage") view=move || view!{<leptos_router::components::Redirect path="/usage"/>}.into_any()/>
                // §3.6 分享总览（分享壳在 B8 接入；先保证路由与列表可用）。
                <Route path=path!("/shares") view=move || view!{<SharesPage/>}.into_any()/>
                <Route path=path!("/admin") view=move || view!{<AdminOverviewPage/>}.into_any()/>
                <Route path=path!("/admin/accounts") view=move || view!{<AdminAccountsPage/>}.into_any()/>
                <Route path=path!("/admin/accounts/:owner_user_id") view=move || view!{<AdminAccountDetailPage/>}.into_any()/>
                <Route path=path!("/admin/users") view=move || view!{<AdminUsersPage/>}.into_any()/>
                <Route path=path!("/admin/usage") view=move || view!{<AdminUsagePage/>}.into_any()/>
                <Route path=path!("/admin/billing") view=move || view!{<AdminBillingPage/>}.into_any()/>
                <Route path=path!("/admin/health") view=move || view!{<AdminHealthPage/>}.into_any()/>
                <Route path=path!("/admin/rag-health") view=move || view!{<AdminRagHealthPage/>}.into_any()/>
                <Route path=path!("/admin/system/workers") view=move || view!{<AdminWorkersPage/>}.into_any()/>
                <Route path=path!("/admin/system/degradation") view=move || view!{<AdminDegradationPage/>}.into_any()/>
                <Route path=path!("/admin/broadcast") view=move || view!{<AdminBroadcastPage/>}.into_any()/>
                <Route path=path!("/admin/feedback") view=move || view!{<AdminFeedbackPage/>}.into_any()/>
                <Route path=path!("/admin/audit-logs") view=move || view!{<AdminAuditLogsPage/>}.into_any()/>
                <Route path=path!("/admin/feature-flags") view=move || view!{<AdminFeatureFlagsPage/>}.into_any()/>
                <Route path=path!("/help") view=move || view!{<HelpPage/>}.into_any()/>
                <Route path=path!("/help/write") view=move || view!{<HelpWritePage/>}.into_any()/>
                <Route path=path!("/help/release-notes") view=move || view!{<ReleaseNotesPage/>}.into_any()/>
                <Route path=path!("/help/faq") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><HelpFaqPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/help/compare") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><HelpComparePage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/help/api-access") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><HelpApiAccessPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/help/api-access/agents") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><HelpAgentApiPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/integrations") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><IntegrationIndexPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/integrations/mcp") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><IntegrationMcpPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/integrations/claude-desktop") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><IntegrationClaudeDesktopPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/integrations/cursor") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><IntegrationCursorPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                // ADR-0013：桌面公开面已下线；这两条曾被搜索引擎收录，保留跳转首页。
                <Route path=path!("/desktop") view=move || view!{<leptos_router::components::Redirect path="/"/>}.into_any()/>
                <Route path=path!("/en/desktop") view=move || view!{<leptos_router::components::Redirect path="/en"/>}.into_any()/>
                <Route path=path!("/legal") view=move || view!{<LegalCenterPage/>}.into_any()/>
                <Route path=path!("/legal/terms") view=move || view!{<LegalTermsPage/>}.into_any()/>
                <Route path=path!("/legal/privacy") view=move || view!{<LegalPrivacyPage/>}.into_any()/>
                <Route path=path!("/legal/licenses") view=move || view!{<LegalLicensesPage/>}.into_any()/>
                <Route path=path!("/legal/licenses/project") view=move || view!{<LegalProjectLicensePage/>}.into_any()/>
                <Route path=path!("/legal/licenses/third-party") view=move || view!{<LegalThirdPartyPage/>}.into_any()/>
                <Route path=path!("/en") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout locale="en"><EnHomePage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/en/pricing") view=move || view!{<EnPricingPage/>}.into_any()/>

                <Route path=path!("/en/help/faq") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout locale="en"><EnHelpFaqPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/en/help/compare") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout locale="en"><EnHelpComparePage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/en/help/api-access") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout locale="en"><EnHelpApiAccessPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/en/help/api-access/agents") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout locale="en"><EnHelpAgentApiPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>
                <Route path=path!("/en/legal") view=move || view!{<EnLegalCenterPage/>}.into_any()/>
                <Route path=path!("/en/legal/terms") view=move || view!{<EnLegalTermsPage/>}.into_any()/>
                <Route path=path!("/en/legal/privacy") view=move || view!{<EnLegalPrivacyPage/>}.into_any()/>
                <Route path=path!("/en/legal/licenses") view=move || view!{<EnLegalLicensesPage/>}.into_any()/>
                <Route path=path!("/en/legal/licenses/project") view=move || view!{<EnLegalProjectLicensePage/>}.into_any()/>
                <Route path=path!("/en/legal/licenses/third-party") view=move || view!{<EnLegalThirdPartyPage/>}.into_any()/>
                <Route path=path!("/pricing") view=move || view!{<ZhPricingPage/>}.into_any()/>
                <Route path=path!("/checkout") view=move || view!{<crate::components::billing::CheckoutPage/>}.into_any()/>
                <Route path=path!("/topup") view=move || view!{<crate::components::billing::TopupPage/>}.into_any()/>
                <Route path=path!("/upgrade/paywall") view=move || { (|| view! { <crate::components::shell::focus_shell::FocusShell><PaywallPage/></crate::components::shell::focus_shell::FocusShell> })().into_any() }/>
                <Route path=path!("/upgrade/success") view=move || { (|| view! { <crate::components::shell::public_layout::PublicLayout><UpgradeSuccessPage/></crate::components::shell::public_layout::PublicLayout> })().into_any() }/>

            </Routes>
        </Router>
    }
}

#[derive(Params, PartialEq, Clone, Debug)]
struct DashboardParams {
    workspace_id: Option<String>,
}

/// /dashboard → /chat；/dashboard/:id → /chat/p/:id。
/// 旧查询语义平移：?session=sid → /chat/p/:id/:sid；?source=did → ?panel=sources&source=did。
#[component]
fn DashboardRedirect() -> impl IntoView {
    let params = leptos_router::hooks::use_params::<DashboardParams>();
    let navigate = leptos_router::hooks::use_navigate();
    let location = use_location();
    Effect::new(move |_| {
        let _ = location.pathname.get();
        let _ = location.search.get();
        let wid = params.read().as_ref().ok().and_then(|p| p.workspace_id.clone());
        let search = location.search.get_untracked();
        let get_q = |key: &str| -> Option<String> {
            #[cfg(target_arch = "wasm32")]
            {
                web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(key)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (key, &search);
                None
            }
        };
        let session = get_q("session");
        let source = get_q("source");
        let target = match wid {
            None => "/chat".to_string(),
            Some(id) => {
                let mut url = match session {
                    Some(sid) => format!("/chat/p/{id}/{sid}"),
                    None => format!("/chat/p/{id}"),
                };
                if let Some(source_id) = source {
                    url.push_str(&format!("?panel=sources&source={source_id}"));
                }
                url
            }
        };
        navigate(&target, leptos_router::NavigateOptions { replace: true, ..Default::default() });
    });
    view! { <main class="chat-canvas"><p class="chat-sessions-hint">"…"</p></main> }
}

/// SSR HTML 外壳：包含可读的页面骨架与表单语义（由 App SSR 输出），
/// 以及 hydration 脚本与样式链接。
pub fn shell(options: LeptosOptions) -> impl IntoView {
    let turnstile_site_key = std::env::var("TURNSTILE_SITE_KEY").unwrap_or_default();
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" href="/brand/context-os-mark.svg" type="image/svg+xml"/>
                <meta name="turnstile-site-key" content=turnstile_site_key/>
                <HashedStylesheet id="leptos" options=options.clone()/>
                <link rel="stylesheet" href="/style/app.css"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

/// 404：按登录态套 AppShell / PublicLayout，保证外框与返回入口。
#[component]
fn NotFoundPage() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    view! {
        <leptos_meta::Title text=move || crate::i18n::t_now("pageTitle.notFound")/>
        <Show
            when=move || !token.get().is_empty()
            fallback=move || view! {
                <crate::components::shell::public_layout::PublicLayout>
                    <div class="chat-not-found" data-testid="not-found-page">
                        <h1><Tx k="notFound.title"/></h1>
                        <a href="/chat"><Tx k="notFound.backToChat"/></a>
                    </div>
                </crate::components::shell::public_layout::PublicLayout>
            }
        >
            <crate::components::shell::AppShell
                title=Signal::derive(|| crate::i18n::t_now("notFound.title"))>
                <div class="chat-not-found" data-testid="not-found-page">
                    <h1><Tx k="notFound.title"/></h1>
                    <crate::components::shell::BackToContext/>
                </div>
            </crate::components::shell::AppShell>
        </Show>
    }
}
