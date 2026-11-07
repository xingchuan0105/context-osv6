use crate::api_base::poc_api_base;
use crate::components::ui::{CosButton, CosButtonSize};
use leptos::prelude::*;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;
use web_sdk::{BrowserRestClient, TransportError};

#[derive(Params, PartialEq, Clone, Debug)]
struct SharedUserParams {
    user_id: Option<String>,
}

#[component]
pub fn SharedUserPage() -> impl IntoView {
    let i18n = crate::i18n::use_i18n();
    let retry = RwSignal::new(0_u64);
    let params = use_params::<SharedUserParams>();
    let user_id = Signal::derive(move || {
        params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.user_id.clone())
            .unwrap_or_default()
    });

    // 后端对"用户不存在"和"未开启公开主页"统一回 404，两者都落到私密视图。
    #[derive(Clone)]
    enum PageState {
        Loading,
        Private,
        Error(String),
        Ready(contracts::share::PublicUserShares),
    }
    let state = RwSignal::new(PageState::Loading);

    Effect::new(move |_| {
        let _ = retry.get();
        let uid = user_id.get();
        if uid.is_empty() {
            return;
        }

        state.set(PageState::Loading);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), None);
            let result = client.get_public_user_shares(&uid).await;
            if user_id.try_get_untracked().as_deref() != Some(uid.as_str()) { return; }
            state.set(match result {
                Ok(data) => PageState::Ready(data),
                Err(TransportError::HttpStatus { status: 404, .. }) => PageState::Private,
                Err(err) => PageState::Error(format!("{err}")),
            });
        });
    });

    view! {
        <crate::components::shell::public_layout::PublicLayout>
        // 用户公开主页随分享者开关出现/消失，不参与索引。
        <leptos_meta::Meta name="robots" content="noindex, follow"/>
        <div class="shared-user-shell" data-testid="shared-user-page">
            {move || match state.get() {
                PageState::Loading => view! {
                    <p role="status">{i18n.t("common.loading")}</p>
                }.into_any(),
                PageState::Private => view! {
                    <div class="shared-user-disabled" role="alert" data-testid="profile-disabled">
                        <h2>{i18n.t("share.profilePrivate")}</h2>
                        <p>{i18n.t("share.profilePrivateBody")}</p>
                    </div>
                }.into_any(),
                PageState::Error(message) => view! {
                    <div>
                        <p role="alert">{message}</p>
                        <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| retry.update(|n| *n += 1))>
                            {i18n.t("common.retry")}
                        </CosButton>
                    </div>
                }.into_any(),
                PageState::Ready(data) => {
                    let owner = data.owner.clone();
                    let shares = data.shares.clone();
                    view! {
                        <main class="shared-user-card" data-testid="user-profile-card">
                            <header class="shared-user-header">
                                {owner.avatar_url.clone().map(|url| view! {
                                    <img class="shared-user-avatar" src=url alt=""/>
                                })}
                                <h1 class="shared-user-name">
                                    {if owner.display_name.is_empty() {
                                        i18n.t("share.publicUser")
                                    } else {
                                        owner.display_name.clone()
                                    }}
                                </h1>
                                <p class="shared-user-bio">
                                    {owner.bio.clone().unwrap_or_else(|| i18n.t("share.noBio"))}
                                </p>
                            </header>
                            <section>
                                <h2>{i18n.t("share.workspaceShares")}</h2>
                                <ul class="shared-user-shares" data-testid="shared-user-shares">
                                    <For
                                        each=move || shares.clone()
                                        key=|item| item.workspace_id.clone()
                                        children=move |item| {
                                            view! {
                                                <li>
                                                    <a href=format!("/shared/kb/{}", item.share_token)>
                                                        {item.title.clone()}
                                                    </a>
                                                    {item.description.clone().map(|d| view! {
                                                        <p class="shared-user-share-desc">{d}</p>
                                                    })}
                                                    <span class="shared-user-share-meta">
                                                        {i18n.tf("share.sourceCount", &[("count", &item.source_count.to_string())])}
                                                    </span>
                                                </li>
                                            }
                                        }
                                    />
                                </ul>
                            </section>
                        </main>
                    }.into_any()
                }
            }}
        </div>
        </crate::components::shell::public_layout::PublicLayout>
    }
}
