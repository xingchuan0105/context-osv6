use crate::api_base::poc_api_base;
use crate::components::ui::{CosButton, CosButtonSize};
use crate::components::chat::chat_page::ChatPage;
use contracts::share::SharedWorkspacePayload;
use leptos::prelude::*;
use leptos_router::hooks::use_params;
use leptos_router::params::Params;
use web_sdk::BrowserRestClient;

#[derive(Params, PartialEq, Clone, Debug)]
struct SharedKbParams {
    token: Option<String>,
}

#[component]
pub fn SharedKbPage() -> impl IntoView {
    let i18n = crate::i18n::use_i18n();
    let retry = RwSignal::new(0_u64);
    let params = use_params::<SharedKbParams>();
    let token = Signal::derive(move || {
        params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.token.clone())
            .unwrap_or_default()
    });

    let payload = RwSignal::new(None::<SharedWorkspacePayload>);
    let error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let load_gen = RwSignal::new(0_u64);
    let challenge = super::turnstile::ShareChallenge::new();
    // 外置输入草稿：资料标题芯片点击后填入「概括《标题》的要点」。
    let composer_draft = RwSignal::new(String::new());
    // 访客可勾选的检索范围：载入时默认全选（= 分享可见的全部 completed 语料）。
    let checked = RwSignal::new(Vec::<String>::new());
    let completed_ids = Signal::derive(move || {
        payload
            .get()
            .map(|p| {
                p.sources
                    .iter()
                    .filter(|s| s.status == "completed")
                    .map(|s| s.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });

    Effect::new(move |_| {
        let _ = retry.get();
        load_gen.update(|n| *n += 1);
        let generation = load_gen.get_untracked();
        loading.set(true);
        payload.set(None);
        error.set(None);
        let tok = token.get();
        if tok.is_empty() {
            loading.set(false);
            return;
        }
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), None);
            let result = client.get_shared_workspace(&tok).await;
            if load_gen.get_untracked() != generation { return; }
            match result {
                Ok(data) => {
                    checked.set(
                        data.sources
                            .iter()
                            .filter(|s| s.status == "completed")
                            .map(|s| s.id.clone())
                            .collect(),
                    );
                    payload.set(Some(data));
                }
                Err(err) => {
                    error.set(Some(format!("{err}")));
                }
            }
            loading.set(false);
        });
    });

    view! {
        <crate::components::shell::public_layout::PublicLayout>
        <leptos_meta::Title text=move || {
            let label = payload.get()
                .map(|p| p.knowledge_base.title.clone())
                .unwrap_or_else(|| i18n.t("sharedPublic.pageTitle"));
            format!("{label} · Context OS")
        }/>
        <div class="shared-kb-shell" data-testid="shared-kb-page">
            <p role="status" hidden=move || !loading.get()>{move || i18n.t("common.loading")}</p>
            <Show when=move || error.get().is_some()>
                <div class="shared-kb-error-box" role="alert" data-testid="share-expired">
                    <h2>{move || i18n.t("share.unavailable")}</h2>
                    <p>{move || i18n.t("share.unavailableBody")}</p><p>{move || error.get()}</p>
                    <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| retry.update(|n| *n += 1))>{move || i18n.t("common.retry")}</CosButton>
                    <a href="/login" class="dashboard-chat-link">{move || i18n.t("share.signIn")}</a>
                </div>
            </Show>

            <Show when=move || payload.get().is_some()>
                {move || {
                    payload.get().map(|data| {
                        let kb = data.knowledge_base;
                        let owner = data.owner;
                        let sources = data.sources;
                        view! {
                            <header class="shared-kb-header" data-testid="shared-kb-header">
                                <div class="shared-kb-meta">
                                    <span class="shared-kb-badge">{move || i18n.t("share.publicKnowledge")}</span>
                                    <h1 class="shared-kb-title">{kb.title}</h1>
                                    <p class="shared-kb-desc">{kb.description.unwrap_or_default()}</p>
                                </div>
                                {owner.map(|o| {
                                    view! {
                                        <div class="shared-owner-card" data-testid="owner-card">
                                            <span class="shared-owner-label">{move || i18n.t("share.owner")}</span>
                                            <span class="shared-owner-name">{o.display_name}</span>
                                            {o.bio.map(|bio| view! { <p class="shared-owner-bio">{bio}</p> })}
                                        </div>
                                    }
                                })}
                            </header>

                            <div class="shared-kb-body">
                                <aside class="shared-kb-sources">
                                    <div class="shared-sources-head">
                                        <h3>{move || i18n.t("share.sources")}</h3>
                                        <label class="shared-select-all">
                                            <input type="checkbox" data-testid="shared-select-all"
                                                checked=move || {
                                                    let ids = completed_ids.get();
                                                    !ids.is_empty() && ids.iter().all(|id| checked.get().contains(id))
                                                }
                                                on:change=move |ev| {
                                                    let on = event_target_checked(&ev);
                                                    checked.set(if on { completed_ids.get_untracked() } else { Vec::new() });
                                                }
                                            />
                                            {move || i18n.t("share.selectAll")}
                                        </label>
                                        <span class="shared-selected-count">{move || i18n.tf("share.selectedCount", &[("count", checked.get().len().to_string().as_str())])}</span>
                                    </div>
                                    <ul class="shared-source-list">
                                        {sources.into_iter().map(|s| {
                                            let title = s.file_name;
                                            let ask = title.clone();
                                            let sid = s.id.clone();
                                            let sid_for_checked = s.id.clone();
                                            let done = s.status == "completed";
                                            view! {
                                                <li class="shared-source-item" data-testid="shared-source-item">
                                                    <label class="shared-source-check">
                                                        <input type="checkbox" class="shared-source-checkbox"
                                                            disabled=!done
                                                            checked=move || checked.get().contains(&sid_for_checked)
                                                            on:change=move |ev| {
                                                                let on = event_target_checked(&ev);
                                                                let id = sid.clone();
                                                                checked.update(|v| {
                                                                    if on {
                                                                        if !v.contains(&id) { v.push(id); }
                                                                    } else {
                                                                        v.retain(|x| *x != id);
                                                                    }
                                                                });
                                                            }
                                                        />
                                                    </label>
                                                    <button type="button" class="shared-source-chip" data-testid="shared-source-chip"
                                                        title=move || i18n.t("sharedPublic.sourceAskAction")
                                                        on:click=move |_| {
                                                            composer_draft.set(i18n.tf("sharedPublic.sourceAskTemplate", &[("name", ask.as_str())]));
                                                        }>
                                                        {title}
                                                    </button>
                                                </li>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </ul>
                                </aside>

                                <div class="shared-kb-chat">
                                    <super::turnstile::Turnstile challenge=challenge/>
                                    <ChatPage
                                        hero_title=Signal::derive(move || {
                                            payload.get()
                                                .map(|p| i18n.tf("sharedPublic.askKbTitle", &[("name", p.knowledge_base.title.as_str())]))
                                                .unwrap_or_default()
                                        })
                                        composer_draft=composer_draft
                                        share_challenge=challenge
                                        knowledge_scope=Signal::derive(move || payload.get().map(|p| p.sources.into_iter().filter(|s| s.status == "completed").map(|s| s.id).collect::<Vec<_>>()).unwrap_or_default())
                                        selected_scope=Signal::derive(move || checked.get())
                                        share_source=Signal::derive(move || (token.get(), payload.get().map(|p| p.knowledge_base.id).unwrap_or_default()))
                                    />
                                </div>
                            </div>
                        }
                    })
                }}
            </Show>
        </div>
        </crate::components::shell::public_layout::PublicLayout>
    }
}
