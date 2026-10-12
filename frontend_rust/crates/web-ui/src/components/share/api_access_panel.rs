//! 分享中心「API 访问」页签（PRODUCT_IA §3.3）：项目级 API 密钥的创建/撤销，
//! 与一键复制 Agent 接入包。明文密钥只在创建响应里出现一次。
//! i18n 词条为 Next 时代 `apiAccess.*` 复用。

use crate::api_base::poc_api_base;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::use_i18n;
use leptos::prelude::*;
use web_sdk::BrowserRestClient;

#[component]
pub fn ApiAccessPanel(workspace_id: Signal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();

    let keys = RwSignal::new(None::<Vec<contracts::ApiKeyRow>>);
    let loading = RwSignal::new(true);
    let load_error = RwSignal::new(None::<String>);
    let action_error = RwSignal::new(None::<String>);
    let action_msg = RwSignal::new(None::<String>);

    let name = RwSignal::new(String::new());
    let perm_index = RwSignal::new(true);
    let perm_query = RwSignal::new(true);
    let rpm = RwSignal::new(String::new());
    let expires = RwSignal::new(String::new());
    let creating = RwSignal::new(false);
    // 刚创建的 (row, plaintext)：明文只出现这一次。
    let created = RwSignal::new(None::<(contracts::ApiKeyRow, String)>);
    let pending_revoke = RwSignal::new(None::<String>);
    let revoking = RwSignal::new(false);
    let minted = RwSignal::new(None::<contracts::AgentTokenPayload>);
    let minting = RwSignal::new(false);
    let copied_label = RwSignal::new(None::<String>);

    let current_token = move || token.get();

    // 密钥列表挂载即取。
    let keys_signal = keys;
    let wid_for_load = workspace_id;
    Effect::new(move |_| {
        let wid = wid_for_load.get();
        let tok = current_token();
        if wid.is_empty() || tok.is_empty() {
            loading.set(false);
            return;
        }
        loading.set(true);
        load_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .list_api_keys(&wid)
                .await;
            match result {
                Ok(resp) => keys_signal.set(Some(resp.api_keys)),
                Err(err) => load_error.set(Some(crate::errors::describe_transport(&err))),
            }
            loading.set(false);
        });
    });

    let api_origin = move || {
        let base = poc_api_base();
        if base.is_empty() {
            browser_origin()
        } else {
            base
        }
    };

    let agent_pack = move |key: &str| {
        let wid = workspace_id.get_untracked();
        let origin = api_origin();
        serde_json::json!({
            "workspace_id": wid,
            "api_base": origin,
            "mcp_http": format!("{origin}/api/v1/mcp"),
            "api_key": key,
            "docs_human": format!("{origin}/help/api-access"),
            "docs_agent": format!("{origin}/help/api-access/agents"),
        })
        .to_string()
    };

    let on_copy = move |label: &'static str, text: String| {
        copy_to_clipboard(text);
        copied_label.set(Some(label.to_string()));
        leptos::task::spawn_local(async move {
            sleep_ms(1600).await;
            copied_label.set(None);
        });
    };

    let on_create = move |_| {
        let wid = workspace_id.get_untracked();
        let tok = current_token();
        let name_v = name.get_untracked().trim().to_string();
        let mut perms = Vec::new();
        if perm_index.get_untracked() {
            perms.push("index".to_string());
        }
        if perm_query.get_untracked() {
            perms.push("query".to_string());
        }
        if name_v.is_empty() {
            action_error.set(Some(i18n.t("apiAccess.errNameRequired")));
            return;
        }
        if perms.is_empty() {
            action_error.set(Some(i18n.t("apiAccess.errPermissions")));
            return;
        }
        let rpm_v = rpm.get_untracked();
        let rpm_parsed = if rpm_v.trim().is_empty() {
            None
        } else {
            match rpm_v.trim().parse::<u32>() {
                Ok(v) if v > 0 => Some(v),
                _ => {
                    action_error.set(Some(i18n.t("apiAccess.errRateLimit")));
                    return;
                }
            }
        };
        let expires_v = expires.get_untracked();
        let expires_v = (!expires_v.trim().is_empty()).then(|| expires_v.trim().to_string());
        creating.set(true);
        action_error.set(None);
        action_msg.set(None);
        let keys2 = keys;
        leptos::task::spawn_local(async move {
            let req = contracts::CreateApiKeyRequest {
                name: name_v,
                permissions: perms,
                rate_limit_rpm: rpm_parsed,
                expires_at: expires_v,
            };
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .create_api_key(&wid, &req)
                .await;
            match result {
                Ok(resp) => {
                    created.set(Some((resp.api_key.clone(), resp.plaintext_key)));
                    keys2.update(|list| {
                        list.get_or_insert_with(Vec::new).insert(0, resp.api_key)
                    });
                    name.set(String::new());
                    rpm.set(String::new());
                    expires.set(String::new());
                }
                Err(err) => {
                    action_error.set(Some(format!(
                        "{}：{}",
                        i18n.t("apiAccess.errCreateKey"),
                        crate::errors::describe_transport(&err)
                    )))
                }
            }
            creating.set(false);
        });
    };

    let on_revoke = move |key_id: String| {
        let wid = workspace_id.get_untracked();
        let tok = current_token();
        revoking.set(true);
        action_error.set(None);
        let keys2 = keys;
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .revoke_api_key(&wid, &key_id)
                .await;
            match result {
                Ok(_) => {
                    keys2.update(|list| {
                        if let Some(list) = list {
                            list.retain(|k| k.id != key_id);
                        }
                    });
                    pending_revoke.set(None);
                }
                Err(err) => {
                    action_error.set(Some(format!(
                        "{}：{}",
                        i18n.t("apiAccess.errRevokeKey"),
                        crate::errors::describe_transport(&err)
                    )))
                }
            }
            revoking.set(false);
        });
    };

    let on_mint = move |_| {
        let tok = current_token();
        minting.set(true);
        action_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .mint_agent_token(Some(120))
                .await;
            match result {
                Ok(payload) => minted.set(Some(payload)),
                Err(err) => {
                    action_error.set(Some(format!(
                        "{}：{}",
                        i18n.t("apiAccess.errMintToken"),
                        crate::errors::describe_transport(&err)
                    )))
                }
            }
            minting.set(false);
        });
    };

    let copied = move |label: &'static str| copied_label.get().as_deref() == Some(label);

    view! {
        <section class="settings-panel" data-testid="api-access-panel">
            <h2>{move || i18n.t("apiAccess.agentTitle")}</h2>
            <p class="settings-panel-desc">{move || i18n.t("apiAccess.agentSubtitle")}</p>

            // 刚创建的明文密钥 + 一键接入包（明文只在此时可得）。
            <Show when=move || created.get().is_some()>
                {move || created.get().map(|(_row, plaintext)| {
                    let pack = agent_pack(&plaintext);
                    view! {
                        <div class="api-new-key" data-testid="api-new-key">
                            <strong>{move || i18n.t("apiAccess.newKeyTitle")}</strong>
                            <p class="settings-field-hint">{move || i18n.t("apiAccess.newKeyOnce")}</p>
                            <code class="api-key-plain" data-testid="api-key-plain">{plaintext.clone()}</code>
                            <div class="share-action-row">
                                <CosButton size=CosButtonSize::Sm test_id="api-copy-key"
                                    on_click=Callback::new({
                                        let on_copy = on_copy;
                                        let text = plaintext.clone();
                                        move |_| on_copy("key", text.clone())
                                    })>
                                    {move || i18n.t(if copied("key") { "apiAccess.copied" } else { "apiAccess.copy" })}
                                </CosButton>
                                <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Sm test_id="api-copy-pack"
                                    on_click=Callback::new({
                                        let on_copy = on_copy;
                                        let text = pack.clone();
                                        move |_| on_copy("pack", text.clone())
                                    })>
                                    {move || i18n.t(if copied("pack") { "apiAccess.packCopied" } else { "apiAccess.copyPack" })}
                                </CosButton>
                            </div>
                            <details class="api-pack-preview">
                                <summary>{move || i18n.t("apiAccess.packPreviewTitle")}</summary>
                                <pre data-testid="api-pack-preview">{pack}</pre>
                            </details>
                        </div>
                    }
                })}
            </Show>
            <Show when=move || created.get().is_none()>
                <p class="settings-field-hint">{move || i18n.t("apiAccess.packNeedKey")}</p>
            </Show>

            <h3 class="share-subhead">{move || i18n.t("apiAccess.createTitle")}</h3>
            <p class="settings-panel-desc">{move || i18n.t("apiAccess.createSubtitle")}</p>
            <div class="share-invite-form api-create-form">
                <label class="settings-field-label" for="api-key-name">{move || i18n.t("apiAccess.nameLabel")}</label>
                <input id="api-key-name" type="text" class="share-input" data-testid="api-key-name"
                    prop:value=move || name.get()
                    on:input=move |ev| name.set(event_target_value(&ev))/>
                <span class="settings-field-label">{move || i18n.t("apiAccess.permissionsLabel")}</span>
                <label class="api-perm"><input type="checkbox" prop:checked=move || perm_index.get()
                    on:change=move |ev| perm_index.set(event_target_checked(&ev))/>{move || i18n.t("apiAccess.permIndex")}</label>
                <label class="api-perm"><input type="checkbox" prop:checked=move || perm_query.get()
                    on:change=move |ev| perm_query.set(event_target_checked(&ev))/>{move || i18n.t("apiAccess.permQuery")}</label>
                <p class="settings-field-hint">{move || i18n.t("apiAccess.permNote")}</p>
                <label class="settings-field-label" for="api-key-rpm">{move || i18n.t("apiAccess.rateLimitLabel")}</label>
                <input id="api-key-rpm" type="text" class="share-input" data-testid="api-key-rpm"
                    prop:value=move || rpm.get()
                    on:input=move |ev| rpm.set(event_target_value(&ev))/>
                <label class="settings-field-label" for="api-key-expires">{move || i18n.t("apiAccess.expiresLabel")}</label>
                <input id="api-key-expires" type="text" class="share-input" data-testid="api-key-expires"
                    placeholder="2027-01-01T00:00:00Z"
                    prop:value=move || expires.get()
                    on:input=move |ev| expires.set(event_target_value(&ev))/>
                <CosButton kind=CosButtonKind::Primary test_id="api-create-btn"
                    disabled=move || creating.get()
                    on_click=Callback::new(on_create)>
                    {move || i18n.t(if creating.get() { "apiAccess.creating" } else { "apiAccess.createAction" })}
                </CosButton>
            </div>

            <h3 class="share-subhead">{move || i18n.t("apiAccess.listTitle")}</h3>
            <p class="settings-panel-desc">{move || i18n.t("apiAccess.listSubtitle")}</p>
            <p role="status" hidden=move || !loading.get()>{move || i18n.t("apiAccess.loading")}</p>
            <p role="alert" class="chat-error" hidden=move || load_error.get().is_none()>{move || load_error.get().unwrap_or_default()}</p>
            {move || match keys.get() {
                None => None,
                Some(list) if list.is_empty() => Some(view! {
                    <p class="settings-panel-desc" data-testid="api-keys-empty">{move || i18n.t("apiAccess.empty")}</p>
                }.into_any()),
                Some(list) => Some(view! {
                    <ul class="api-key-list" data-testid="api-key-list">
                        {list.into_iter().map(|key| {
                            // 每个闭包站点一个副本；块内再克隆，外层闭包保持 Fn。
                            let key_id_when_armed = key.id.clone();
                            let key_id_confirm = key.id.clone();
                            let key_id_when_idle = key.id.clone();
                            let key_id_arm = key.id.clone();
                            let perms = key.permissions.join(", ");
                            let meta = if let Some(exp) = key.expires_at.as_deref().filter(|e| !e.is_empty()) {
                                i18n.tf("apiAccess.metaExpires", &[("value", exp)])
                            } else if let Some(used) = key.last_used_at.as_deref().filter(|u| !u.is_empty()) {
                                i18n.tf("apiAccess.metaLastUsed", &[("value", used)])
                            } else {
                                i18n.t("apiAccess.neverUsed")
                            };
                            view! {
                                <li class="share-member-row api-key-row">
                                    <div class="share-member-info">
                                        <strong>{key.name.clone()}</strong>
                                        <span class="share-member-sub">
                                            <code>{format!("{}…", key.key_prefix)}</code>
                                            {" · "}{perms}{" · "}{meta}
                                        </span>
                                    </div>
                                    <Show when={
                                        let kid = key_id_when_armed.clone();
                                        move || pending_revoke.get().as_deref() == Some(kid.as_str())
                                    }>
                                        <span class="share-member-confirm">
                                            <CosButton kind=CosButtonKind::Danger size=CosButtonSize::Sm
                                                disabled=move || revoking.get()
                                                on_click=Callback::new({
                                                    let on_revoke = on_revoke;
                                                    let kid = key_id_confirm.clone();
                                                    move |_| on_revoke(kid.clone())
                                                })>
                                                {move || i18n.t(if revoking.get() { "apiAccess.revoking" } else { "apiAccess.revoke" })}
                                            </CosButton>
                                            <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| pending_revoke.set(None))>
                                                {move || i18n.t("commonCancel")}
                                            </CosButton>
                                        </span>
                                    </Show>
                                    <Show when={
                                        let kid = key_id_when_idle.clone();
                                        move || pending_revoke.get().as_deref() != Some(kid.as_str())
                                    }>
                                        <CosButton size=CosButtonSize::Sm
                                            on_click=Callback::new({
                                                let kid = key_id_arm.clone();
                                                move |_| pending_revoke.set(Some(kid.clone()))
                                            })>
                                            {move || i18n.t("apiAccess.revoke")}
                                        </CosButton>
                                    </Show>
                                </li>
                            }
                        }).collect::<Vec<_>>()}
                    </ul>
                }.into_any()),
            }}

            <h3 class="share-subhead">{move || i18n.t("apiAccess.advancedTitle")}</h3>
            <p class="settings-panel-desc">{move || i18n.t("apiAccess.advancedHint")}</p>
            <div class="api-advanced">
                <p class="settings-field-label">{move || i18n.t("apiAccess.agentTokenTitle")}</p>
                <p class="settings-field-hint">{move || i18n.t("apiAccess.agentTokenHint")}</p>
                <CosButton size=CosButtonSize::Sm test_id="api-mint-btn"
                    disabled=move || minting.get()
                    on_click=Callback::new(on_mint)>
                    {move || i18n.t(if minting.get() { "apiAccess.minting" } else { "apiAccess.mintToken" })}
                </CosButton>
                <Show when=move || minted.get().is_some()>
                    {move || minted.get().map(|p| view! {
                        <div class="api-new-key">
                            <code class="api-key-plain" data-testid="api-token-plain">{p.token.clone()}</code>
                            <CosButton size=CosButtonSize::Sm
                                on_click=Callback::new({
                                    let on_copy = on_copy;
                                    move |_| on_copy("token", p.token.clone())
                                })>
                                {move || i18n.t(if copied("token") { "apiAccess.copied" } else { "apiAccess.copyToken" })}
                            </CosButton>
                        </div>
                    })}
                </Show>
            </div>

            <p class="api-docs-links">
                <a href="/help/api-access">{move || i18n.t("apiAccess.docsHumanLabel")}</a>
                {" · "}
                <a href="/help/api-access/agents">{move || i18n.t("apiAccess.docsAgentLabel")}</a>
            </p>
            <p role="alert" class="chat-error" data-testid="api-action-error" hidden=move || action_error.get().is_none()>{move || action_error.get()}</p>
            <p role="status" class="share-action-msg" hidden=move || action_msg.get().is_none()>{move || action_msg.get()}</p>
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn browser_origin() -> String {
    String::new()
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard(text: String) {
    if let Some(clipboard) = web_sys::window().map(|w| w.navigator().clipboard()) {
        let _ = clipboard.write_text(&text);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_to_clipboard(_text: String) {}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: u64) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                resolve.unchecked_ref(),
                ms as i32,
            );
        }
    });
    let _ = JsFuture::from(promise).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(_ms: u64) {}
