use super::{app_context, ContextTopBar, NavigationRail, NavigationState, SearchPalette};
use crate::components::icons::{Icon, IconView};
use crate::components::ui::{CosButton, CosButtonSize};
use crate::api_base::poc_api_base;
use crate::i18n::{t_now, use_i18n};
use crate::routes::dest;
use contracts::workspaces::{ChatSession, Workspace};
use leptos::prelude::*;
use web_sdk::BrowserRestClient;

/// AppShell：登录后唯一应用外框。rail 承载内容变体（默认会话导航，
/// 分享壳在 B8 以 sidebar 传入）。搜索面板挂在本层：rail 头部图标
/// 与 Cmd/Ctrl+K 在所有登录页（含分享壳深层页）一致可用。
#[component]
pub fn AppShell(
    #[prop(default = Signal::derive(|| t_now("chat.pageTitle")))] title: Signal<String>,
    #[prop(optional)] sidebar: Option<Children>,
    #[prop(optional)] actions: Option<Children>,
    children: Children,
) -> impl IntoView {
    let navigation = NavigationState::new();
    let location = leptos_router::hooks::use_location();
    Effect::new(move |_| {
        let _ = (location.pathname.get(), location.search.get());
        navigation.open.set(false);
    });

    // rail 数据与搜索面板共享一份：项目 + 会话列表。
    let token = expect_context::<RwSignal<String>>();
    let palette_open = RwSignal::new(false);
    let rail_workspaces = RwSignal::new(Vec::<Workspace>::new());
    let rail_sessions = RwSignal::new(Vec::<ChatSession>::new());
    let rail_error = RwSignal::new(false);
    let rail_refresh = RwSignal::new(0_u64);
    Effect::new(move |_| {
        let current = token.get();
        let generation = rail_refresh.get();
        if current.is_empty() {
            rail_sessions.set(Vec::new());
            rail_workspaces.set(Vec::new());
            return;
        }
        rail_error.set(false);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(current.clone()));
            let ws_result = client.list_workspaces().await;
            let sess_result = client.list_sessions().await;
            if token.try_get_untracked().as_deref() != Some(current.as_str())
                || rail_refresh.try_get_untracked() != Some(generation)
            {
                return;
            }
            match (ws_result, sess_result) {
                (Ok(ws), Ok(sess)) => {
                    rail_workspaces.set(ws.workspaces);
                    rail_sessions.set(sess.sessions);
                }
                _ => rail_error.set(true),
            }
        });
    });

    view! {
        <div class="app-layout"
            data-navigation-open=move || navigation.open.get().to_string()
            data-navigation-collapsed=move || navigation.collapsed.get().to_string()>
            <NavigationRail state=navigation on_search=Callback::new(move |_| palette_open.set(true))>
                {match sidebar {
                    Some(render) => render(),
                    None => view! {
                        <AppRailContent
                            workspaces=rail_workspaces
                            sessions=rail_sessions
                            error=rail_error
                            refresh=rail_refresh
                        />
                    }.into_any(),
                }}
            </NavigationRail>
            <div class="app-layout-main" inert=move || navigation.open.get()>
                <ContextTopBar state=navigation title=title>{actions.map(|render| render())}</ContextTopBar>
                <div class="application-page">{children()}</div>
            </div>
            <SearchPalette
                open=palette_open
                projects=Signal::derive(move || rail_workspaces.get())
                sessions=Signal::derive(move || rail_sessions.get())
            />
        </div>
    }
}

/// 深层页页首的「← 回到 {最近上下文}」链接。
/// SSR 首帧渲染缺省文案，水合后替换为实际上下文。
#[component]
pub fn BackToContext() -> impl IntoView {
    let i18n = use_i18n();
    let target = RwSignal::new(app_context::default_context());
    Effect::new(move |_| target.set(app_context::last_app_context()));
    view! {
        <a class="app-back-context" data-testid="back-to-context"
            href=move || target.get().path>
            {move || i18n.t("nav.backToContext").replace("{label}", &target.get().label)}
        </a>
    }
}

/// AppShell 缺省 rail：项目（嵌套会话入口）+ 个人会话，只读导航。
/// 深层页不复用 chat 页的交互 rail（置顶/删除/改名属会话上下文行为）。
/// 列表数据由 AppShell 拉取并与搜索面板共享。
#[component]
fn AppRailContent(
    workspaces: RwSignal<Vec<Workspace>>,
    sessions: RwSignal<Vec<ChatSession>>,
    error: RwSignal<bool>,
    refresh: RwSignal<u64>,
) -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let creating = RwSignal::new(false);
    let rail_error = RwSignal::new(None::<String>);
    let navigate = leptos_router::hooks::use_navigate();
    view! {
        <CosButton icon=Icon::Plus block=true test_id="rail-new-chat" href=dest::CHAT>
            {move || i18n.t("chat.newConversation")}
        </CosButton>
        <section class="rail-nav-section">
            <div class="rail-nav-head">
                <span class="rail-nav-toggle" aria-hidden="true">
                    <IconView kind=Icon::ChevronDown size=12/>
                    <span>{move || i18n.t("nav.projects")}</span>
                </span>
            </div>
            {move || rail_error.get().map(|message| view! {
                <p class="chat-error" role="alert" data-testid="rail-project-error">{message}</p>
            })}
            <a class="rail-nav-link rail-new-project" data-testid="rail-new-project" href="#"
                on:click=move |ev| {
                    ev.prevent_default();
                    let tok = token.get_untracked();
                    if tok.is_empty() || creating.get_untracked() { return; }
                    creating.set(true);
                    rail_error.set(None);
                    let navigate = navigate.clone();
                    leptos::task::spawn_local(async move {
                        let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                            .create_workspace("", "")
                            .await;
                        creating.set(false);
                        match result {
                            Ok(resp) => {
                                navigate(&format!("/chat/p/{}?panel=sources", resp.workspace.id), Default::default());
                            }
                            Err(err) => rail_error.set(Some(crate::errors::describe_transport(&err))),
                        }
                    });
                }>
                <IconView kind=Icon::Plus size=14/>
                {move || i18n.t("nav.newProject")}
            </a>
            <ul class="rail-project-items">
                <For each=move || workspaces.get() key=|ws| ws.id.clone() children=move |ws| {
                    let href = format!("/chat/p/{}", ws.id);
                    let name = crate::components::project::project_display_name(&i18n, &ws);
                    view! {
                        <li class="rail-project">
                            <a class="rail-project-name rail-nav-link" href=href>{name}</a>
                        </li>
                    }
                }/>
            </ul>
        </section>
        <section class="rail-nav-section">
            <div class="rail-nav-head">
                <span class="rail-nav-toggle" aria-hidden="true">
                    <IconView kind=Icon::ChevronDown size=12/>
                    <span>{move || i18n.t("navigation.chat")}</span>
                </span>
            </div>
            <Show when=move || error.get()>
                <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| refresh.update(|n| *n += 1))>{move || i18n.t("chat.retry")}</CosButton>
            </Show>
            <ul class="chat-session-items">
                <For each=move || sessions.get() key=|session| session.id.clone() children=move |session| {
                    let href = session.workspace_id.as_ref()
                        .map(|wid| format!("/chat/p/{wid}/{}", session.id))
                        .unwrap_or_else(|| format!("/chat/{}", session.id));
                    let title = session.title.unwrap_or_else(|| i18n.t("chat.untitled"));
                    view! {
                        <li class="rail-session-item">
                            <a class="rail-session-open rail-nav-link" href=href>
                                <span class="rail-session-title">{title}</span>
                            </a>
                        </li>
                    }
                }/>
            </ul>
        </section>
    }
}
