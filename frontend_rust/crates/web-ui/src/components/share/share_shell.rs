use crate::api_base::poc_api_base;
use crate::i18n::use_i18n;
use crate::routes::dest;
use contracts::workspaces::Workspace;
use leptos::prelude::*;
use web_sdk::BrowserRestClient;

/// §3.6 分享壳 rail 变体：← 回到聊天、分享总览、已分享/未分享项目分组、
/// 当前项目的四个管理标签。供 /shares 与 /dashboard/:id/share 共用。
#[component]
pub fn ShareRail(#[prop(default = Signal::derive(String::new))] current_workspace_id: Signal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let workspaces = RwSignal::new(Vec::<Workspace>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(false);
    let refresh = RwSignal::new(0_u64);

    Effect::new(move |_| {
        let _ = refresh.get();
        let tok = {
            let ctx = token.get();
            if ctx.is_empty() {
                web_sdk::read_browser_auth().map(|a| a.token).unwrap_or_default()
            } else {
                ctx
            }
        };
        if tok.is_empty() {
            workspaces.set(Vec::new());
            loading.set(false);
            return;
        }
        loading.set(true);
        error.set(false);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.list_workspaces().await {
                Ok(resp) => workspaces.set(resp.workspaces),
                Err(_) => error.set(true),
            }
            loading.set(false);
        });
    });

    let shared_items = move || {
        workspaces.get().into_iter().filter(|w| w.shared).collect::<Vec<_>>()
    };
    let unshared_items = move || {
        workspaces.get().into_iter().filter(|w| !w.shared).collect::<Vec<_>>()
    };

    view! {
        <a class="rail-nav-link rail-back-link" data-testid="share-rail-back" href=dest::CHAT>
            {move || i18n.t("shares.backToChat")}
        </a>
        <a class="rail-nav-link rail-nav-head-link" data-testid="share-rail-overview" href="/shares">
            {move || i18n.t("shares.pageTitle")}
        </a>
        {move || {
            let wid = current_workspace_id.get();
            (!wid.is_empty()).then(|| view! {
                <section class="rail-nav-section" data-testid="share-rail-tabs">
                    <div class="rail-nav-head">
                        <span class="rail-nav-toggle" aria-hidden="true"><span>{move || i18n.t("shareCenter.tabsLabel")}</span></span>
                    </div>
                    <ul class="rail-project-items">
                        {["link", "members", "insights", "activity"].into_iter().map(|tab| {
                            let href = format!("/dashboard/{wid}/share?tab={tab}");
                            let key = match tab {
                                "members" => "shareCenter.tabs.members",
                                "insights" => "shareCenter.tabs.insights",
                                "activity" => "shareCenter.tabs.activity",
                                _ => "shareCenter.tabs.link",
                            };
                            view! {
                                <li class="rail-project">
                                    <a class="rail-nav-link" data-testid=format!("share-tab-{tab}") href=href>{i18n.t(key)}</a>
                                </li>
                            }
                        }).collect::<Vec<_>>()}
                    </ul>
                </section>
            })
        }}
        <section class="rail-nav-section">
            <div class="rail-nav-head">
                <span class="rail-nav-toggle" aria-hidden="true"><span>{move || i18n.t("shares.sharedSection")}</span></span>
            </div>
            <ul class="rail-project-items" data-testid="share-rail-shared">
                <For each=shared_items key=|ws| ws.id.clone() children=move |ws| {
                    let href = format!("/dashboard/{}/share", ws.id);
                    let name = crate::components::project::project_display_name(&i18n, &ws);
                    view! { <li class="rail-project"><a class="rail-nav-link" href=href>{name}</a></li> }
                }/>
            </ul>
        </section>
        <section class="rail-nav-section">
            <div class="rail-nav-head">
                <span class="rail-nav-toggle" aria-hidden="true"><span>{move || i18n.t("shares.unsharedSection")}</span></span>
            </div>
            <ul class="rail-project-items" data-testid="share-rail-unshared">
                <For each=unshared_items key=|ws| ws.id.clone() children=move |ws| {
                    let href = format!("/dashboard/{}/share", ws.id);
                    let name = crate::components::project::project_display_name(&i18n, &ws);
                    view! { <li class="rail-project"><a class="rail-nav-link" href=href>{name}</a></li> }
                }/>
            </ul>
            {move || {
                if loading.get() {
                    Some(view! { <p role="status" class="rail-nav-loading">{i18n.t("common.loading")}</p> }.into_any())
                } else if error.get() {
                    Some(view! {
                        <button type="button" class="rail-nav-link" data-testid="share-rail-retry"
                            on:click=move |_| refresh.update(|n| *n += 1)>{i18n.t("common.retry")}</button>
                    }.into_any())
                } else {
                    None
                }
            }}
        </section>
    }
}
